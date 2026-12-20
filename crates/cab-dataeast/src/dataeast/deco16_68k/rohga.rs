//! Data East Rohga / Wizard Fire / Nitro Ball / Schmeiser Robo / Hangzo 68000 board driver (16 sets).
//!
//! Hardware architecture, memory maps, DECO 104/146 protection wiring, buffered 24-bit
//! palette DMA, 6bpp/4bpp dual-chip sprite mixing, alpha blending, and HuC6280/YM2151/2x OKI6295
//! sound subsystem are derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! `src/mame/dataeast/rohga.cpp` and `src/mame/shared/decospr.cpp`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Palette};
use forge_huc6280::irq as huc_irq;
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use super::cninja::{
    deco_ioprot_addr, decode_deco_byte_8x8_4bpp, decode_deco_byte_16x16_4bpp,
    draw_alt_format_to_raw_bitmap,
};
use super::common::{
    decode_planar_gfx, frame_grid, optional_region, read_rom_u8, read_rom_u16, read_word_ram,
    require_region, stereo_frames_per_video_frame, vblank_span, write_word_ram,
};
use crate::dataeast::shared::{
    Deco16Ic, Deco16Size, DecoHucSoundBoard, DecoHucSoundConfig, DecoMix, DecoProtChip, DecoScreen,
    DecoSpr, DecodedGfx, DrawFlags, alpha_blend_rgba, deco56_decrypt_gfx, deco74_decrypt_gfx,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "deco_rohga";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Data East Rohga / Wizard Fire / Nitro Ball / Schmeiser Robo 68000";

const ROHGA_CPU_HZ: u32 = 14_000_000;
const ROHGA_REFRESH_HZ: f64 = 58.0;
const ROHGA_TOTAL_LINES: u16 = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RohgaVariant {
    Rohga,
    Wizdfire,
    Nitrobal,
    Schmeisr,
    Hangzo,
}

impl RohgaVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "wizdfire" | "wizdfirea" | "wizdfireu" | "darkseal2" => Self::Wizdfire,
            "nitrobal" | "nitrobala" | "nitrobalb" | "gunball" => Self::Nitrobal,
            "schmeisr" => Self::Schmeisr,
            "hangzo" => Self::Hangzo,
            _ => Self::Rohga,
        }
    }
}

/// Decodes Rohga 16x16 6bpp sprites (`tilelayout_6bpp` in `rohga.cpp`).
fn decode_rohga_6bpp_16x16(rom: &[u8]) -> DecodedGfx {
    let third = (rom.len() * 8) / 3;
    let count = third / (64 * 8);
    let planes = [2 * third + 8, 2 * third, third + 8, third, 8, 0];
    let xoff = [256, 257, 258, 259, 260, 261, 262, 263, 0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240];
    decode_planar_gfx(rom, 16, 16, count, &planes, &xoff, &yoff, 64 * 8)
}

/// Double-buffered 24-bit xBGR888 palette RAM with DMA trigger (2048 entries).
#[derive(Clone, Debug)]
struct BufferedRohgaPalette {
    ram: Vec<u16>,
    latched: Vec<u16>,
    dirty: Vec<u8>,
    palette: Palette,
}

impl BufferedRohgaPalette {
    fn new() -> Self {
        Self {
            ram: vec![0u16; 4096],
            latched: vec![0u16; 4096],
            dirty: vec![0u8; 2048],
            palette: Palette::new(2048),
        }
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.latched.fill(0);
        self.dirty.fill(0);
        self.refresh_from_latched();
    }

    fn read(&self, word_offset: usize) -> u16 {
        self.ram[word_offset & 0x0FFF]
    }

    fn write(&mut self, word_offset: usize, data: u16, mem_mask: u16) {
        let off = word_offset & 0x0FFF;
        self.ram[off] = (self.ram[off] & !mem_mask) | (data & mem_mask);
        self.dirty[off >> 1] = 1;
    }

    fn dma(&mut self) {
        for i in 0..2048 {
            if self.dirty[i] != 0 {
                self.dirty[i] = 0;
                let hi = self.ram[i * 2];
                let lo = self.ram[i * 2 + 1];
                self.latched[i * 2] = hi;
                self.latched[i * 2 + 1] = lo;
                let b = (hi & 0xFF) as u8;
                let g = (lo >> 8) as u8;
                let r = (lo & 0xFF) as u8;
                self.palette.set_rgb(i, r, g, b);
            }
        }
    }

    fn refresh_from_latched(&mut self) {
        for i in 0..2048 {
            let hi = self.latched[i * 2];
            let lo = self.latched[i * 2 + 1];
            let b = (hi & 0xFF) as u8;
            let g = (lo >> 8) as u8;
            let r = (lo & 0xFF) as u8;
            self.palette.set_rgb(i, r, g, b);
        }
    }
}

impl Stateful for BufferedRohgaPalette {
    fn state(&mut self, io: &mut StateIo) {
        self.ram.state(io);
        self.latched.state(io);
        self.dirty.state(io);
        if io.loading() {
            self.refresh_from_latched();
        }
    }
}

/// Complete emulated board state for the Data East `rohga` hardware family.
struct RohgaBoard {
    desc: &'static RomSetDesc,
    variant: RohgaVariant,
    config: DriverConfig,
    cpu: M68kCpu,
    main_rom: Vec<u8>,
    main_ram: Vec<u16>,
    extra_ram: Vec<u16>,
    tilegen: [Deco16Ic; 2],
    rowscroll: [Vec<u16>; 4],
    spriteram: [Vec<u16>; 2],
    spriteram_buf: [Vec<u16>; 2],
    sprgen: [DecoSpr; 2],
    raw_spr_buf: [Vec<u16>; 2],
    alpha_layer_screen: DecoScreen,
    palette: BufferedRohgaPalette,
    ioprot: DecoProtChip,
    priority: u16,
    vbl_irq: bool,
    in_vblank: bool,
    input: FrameInput,
    chars: DecodedGfx,
    tiles1: DecodedGfx,
    tiles2: DecodedGfx,
    sprites1: DecodedGfx,
    sprites2: DecodedGfx,
    audio: DecoHucSoundBoard,
    mixer: AudioMixer,
    screen: DecoScreen,
    frame_count: u64,
}

/// Constructs a Data East `rohga` family board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let variant = RohgaVariant::from_shortname(rom_set.desc.shortname);
    let main_rom = require_region(rom_set, "maincpu")?;
    let audio_rom = require_region(rom_set, "audiocpu")?;
    let oki1_rom = if let Some(raw) = rom_set.region("oki1_swapped") {
        let mut out = vec![0u8; raw.len()];
        let half = raw.len() / 2;
        out[..half].copy_from_slice(&raw[half..]);
        out[half..].copy_from_slice(&raw[..half]);
        out
    } else {
        optional_region(rom_set, "oki1")
    };
    let oki2_rom = optional_region(rom_set, "oki2");

    let mut tiles1_rom = require_region(rom_set, "tiles1")?;
    let mut tiles2_rom = require_region(rom_set, "tiles2")?;
    let mut chars_rom = match variant {
        RohgaVariant::Schmeisr | RohgaVariant::Hangzo => {
            let mut ch = vec![0u8; 0x4_0000];
            if tiles1_rom.len() >= 0xA_0000 {
                ch[0x0_0000..0x2_0000].copy_from_slice(&tiles1_rom[0x0_0000..0x2_0000]);
                ch[0x2_0000..0x4_0000].copy_from_slice(&tiles1_rom[0x8_0000..0xA_0000]);
            }
            ch
        }
        _ => require_region(rom_set, "chars")?,
    };

    match variant {
        RohgaVariant::Rohga => {
            deco56_decrypt_gfx(&mut chars_rom);
            deco56_decrypt_gfx(&mut tiles1_rom);
        }
        RohgaVariant::Wizdfire => {
            deco74_decrypt_gfx(&mut chars_rom);
            deco74_decrypt_gfx(&mut tiles1_rom);
            deco74_decrypt_gfx(&mut tiles2_rom);
        }
        RohgaVariant::Nitrobal => {
            deco56_decrypt_gfx(&mut chars_rom);
            deco56_decrypt_gfx(&mut tiles1_rom);
            deco74_decrypt_gfx(&mut tiles2_rom);
        }
        RohgaVariant::Schmeisr => {
            deco74_decrypt_gfx(&mut chars_rom);
            deco74_decrypt_gfx(&mut tiles1_rom);
        }
        RohgaVariant::Hangzo => {}
    }

    let sprites1_rom = require_region(rom_set, "sprites1")?;
    let sprites2_rom = optional_region(rom_set, "sprites2");

    let chars = decode_deco_byte_8x8_4bpp(&chars_rom);
    let tiles1 = decode_deco_byte_16x16_4bpp(&tiles1_rom);
    let tiles2 = decode_deco_byte_16x16_4bpp(&tiles2_rom);
    let sprites1 = if variant == RohgaVariant::Rohga {
        decode_rohga_6bpp_16x16(&sprites1_rom)
    } else {
        decode_deco_byte_16x16_4bpp(&sprites1_rom)
    };
    let sprites2 = decode_deco_byte_16x16_4bpp(&sprites2_rom);

    // gfx_rohga puts tiles2 at colorbase 512 (0x20 << 4).
    let tilegen = match variant {
        RohgaVariant::Nitrobal => {
            let mut tg0 = Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size32x32, 0x00, 0x10);
            let mut tg1 = Deco16Ic::new(Deco16Size::Size32x32, Deco16Size::Size32x32, 0x20, 0x20);
            tg1.layers[0].colour_mask = 0x00;
            tg1.layers[1].colour_mask = 0x00;
            tg0.layers[0].colour_mask = 0x0F;
            tg0.layers[1].colour_mask = 0x0F;
            [tg0, tg1]
        }
        RohgaVariant::Wizdfire => [
            Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0x00, 0x10),
            Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0x20, 0x30),
        ],
        _ => [
            Deco16Ic::new(Deco16Size::Size64x64, Deco16Size::Size64x32, 0x00, 0x10),
            Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0x20, 0x30),
        ],
    };

    let mut sprgen = [DecoSpr::new(), DecoSpr::new()];
    match variant {
        RohgaVariant::Rohga => {
            sprgen[0].raw_shift = 6;
            sprgen[0].pixmask = 0x3F;
        }
        RohgaVariant::Nitrobal => {
            sprgen[0].alt_format = true;
            sprgen[1].alt_format = true;
        }
        _ => {}
    }

    let mut ioprot = match variant {
        RohgaVariant::Nitrobal => {
            let mut p = DecoProtChip::new_deco146();
            p.set_interface_scramble_reverse();
            p.set_use_magic_read_address_xor(true);
            p
        }
        RohgaVariant::Wizdfire => {
            let mut p = DecoProtChip::new_deco104();
            p.set_interface_scramble_reverse();
            p
        }
        _ => DecoProtChip::new_deco104(),
    };
    ioprot.reset();

    let snd_cfg = DecoHucSoundConfig {
        huc_clock_hz: 32_220_000 / 12,
        ym2151_clock_hz: 32_220_000 / 9,
        ym2203_clock_hz: 0,
        oki1_clock_hz: 32_220_000 / 32,
        oki1_pin7: true,
        oki2_clock_hz: 32_220_000 / 16,
        oki2_pin7: true,
        ym2151_irq_mask: huc_irq::IRQ2,
        ym2203_irq_mask: 0,
        soundlatch_irq_mask: huc_irq::IRQ1,
        soundlatch_triggers_nmi: false,
        enable_psg: false,
        mix: DecoMix { mono: false, ym2203: 0.00, ym2151: 0.36, oki: [0.46, 0.18] },
        ym2203_base: 0,
        ym2151_base: 0x11_0000,
        oki1_base: 0x12_0000,
        oki2_base: 0x13_0000,
        latch_base: 0x14_0000,
        ram_base: 0x1F_0000,
        ct2_switches_oki1_bank: false,
        ct1_switches_oki2_bank: false,
    };
    let mut audio = DecoHucSoundBoard::new(snd_cfg, audio_rom, oki1_rom, oki2_rom);
    audio.set_ct1_ct2_oki_banking(true);

    let (main_ram_words, extra_ram_words) = match variant {
        RohgaVariant::Wizdfire => (0x4000, 0xC000), // 0xfdc000..=0xfe3fff (32K) + 0xfe8000..=0xffffff (96K)
        RohgaVariant::Nitrobal => (0x4000, 0x4000), // 0xfec000..=0xff3fff (32K) + 0xff8000..=0xffffff (32K)
        RohgaVariant::Schmeisr => (0x4000, 0),      // 0xff0000..=0xff7fff (32K)
        _ => (0x2000, 0),                           // 0x3f0000..=0x3f3fff (16K)
    };

    let width = rom_set.desc.screen.width;
    let height = rom_set.desc.screen.height;
    let px_count = (width as usize) * (height as usize);

    let mut board = RohgaBoard {
        desc: rom_set.desc,
        variant,
        config: *config,
        cpu: M68kCpu::new(),
        main_rom,
        main_ram: vec![0u16; main_ram_words],
        extra_ram: vec![0u16; extra_ram_words],
        tilegen,
        rowscroll: [vec![0u16; 0x1000], vec![0u16; 0x800], vec![0u16; 0x800], vec![0u16; 0x800]],
        spriteram: [vec![0u16; 0x400], vec![0u16; 0x400]],
        spriteram_buf: [vec![0u16; 0x400], vec![0u16; 0x400]],
        sprgen,
        raw_spr_buf: [vec![0u16; px_count], vec![0u16; px_count]],
        alpha_layer_screen: DecoScreen::new(width, height),
        palette: BufferedRohgaPalette::new(),
        ioprot,
        priority: 0,
        vbl_irq: false,
        in_vblank: false,
        input: FrameInput::default(),
        chars,
        tiles1,
        tiles2,
        sprites1,
        sprites2,
        audio,
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        screen: DecoScreen::new(width, height),
        frame_count: 0,
    };
    board.reset();
    Ok(Box::new(board))
}

impl RohgaBoard {
    fn port_inputs(&self) -> u16 {
        let mut v = 0xFFFFu16;
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let three_btn = matches!(
            self.variant,
            RohgaVariant::Rohga | RohgaVariant::Schmeisr | RohgaVariant::Hangzo
        );
        if p1.has(ArcadePad::UP) {
            v &= !0x0001;
        }
        if p1.has(ArcadePad::DOWN) {
            v &= !0x0002;
        }
        if p1.has(ArcadePad::LEFT) {
            v &= !0x0004;
        }
        if p1.has(ArcadePad::RIGHT) {
            v &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            v &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            v &= !0x0020;
        }
        if three_btn && p1.has(ArcadePad::BTN3) {
            v &= !0x0040;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x0080;
        }

        if p2.has(ArcadePad::UP) {
            v &= !0x0100;
        }
        if p2.has(ArcadePad::DOWN) {
            v &= !0x0200;
        }
        if p2.has(ArcadePad::LEFT) {
            v &= !0x0400;
        }
        if p2.has(ArcadePad::RIGHT) {
            v &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            v &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            v &= !0x2000;
        }
        if three_btn && p2.has(ArcadePad::BTN3) {
            v &= !0x4000;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x8000;
        }
        v
    }

    fn port_system(&self) -> u16 {
        let mut v = 0xFFF7u16;
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x0001;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x0002;
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::SERVICE) {
            v &= !0x0004;
        }
        if self.in_vblank {
            v |= 0x0008;
        }
        v
    }

    fn port_dsw(&self) -> u16 {
        match self.variant {
            RohgaVariant::Schmeisr => {
                // Demo sounds ON = bit 10 set; Service active low = bit 7.
                let mut dsw = 0xFFFFu16;
                let diff = match self.config.difficulty {
                    Difficulty::Default | Difficulty::Normal => 0x0300,
                    Difficulty::Easiest | Difficulty::Easy => 0x0200,
                    Difficulty::Hard => 0x0100,
                    Difficulty::Hardest => 0x0000,
                };
                dsw = (dsw & !0x0300) | diff;
                if self.input.pads[0].has(ArcadePad::TEST) {
                    dsw &= !0x0080;
                }
                dsw
            }
            _ => {
                // Demo sounds ON = bit 15 clear (0x7FFF).
                let mut dsw = 0x7FFFu16;
                if matches!(self.variant, RohgaVariant::Wizdfire | RohgaVariant::Nitrobal) {
                    let diff = match self.config.difficulty {
                        Difficulty::Default | Difficulty::Normal => 0x0C00,
                        Difficulty::Easiest | Difficulty::Easy => 0x0800,
                        Difficulty::Hard => 0x0400,
                        Difficulty::Hardest => 0x0000,
                    };
                    dsw = (dsw & !0x0C00) | diff;
                }
                dsw
            }
        }
    }

    fn port_dsw3(&self) -> u16 {
        if self.variant == RohgaVariant::Nitrobal {
            let p3 = self.input.pads[2];
            let mut v = 0xFFFFu16;
            if p3.has(ArcadePad::UP) {
                v &= !0x0001;
            }
            if p3.has(ArcadePad::DOWN) {
                v &= !0x0002;
            }
            if p3.has(ArcadePad::LEFT) {
                v &= !0x0004;
            }
            if p3.has(ArcadePad::RIGHT) {
                v &= !0x0008;
            }
            if p3.has(ArcadePad::BTN1) {
                v &= !0x0010;
            }
            if p3.has(ArcadePad::BTN2) {
                v &= !0x0020;
            }
            if p3.has(ArcadePad::COIN) {
                v &= !0x0080;
            }
            v
        } else {
            let mut dsw3 = 0x00FFu16;
            if self.variant == RohgaVariant::Rohga {
                let diff = match self.config.difficulty {
                    Difficulty::Default | Difficulty::Normal => 0x000C,
                    Difficulty::Easiest | Difficulty::Easy => 0x0008,
                    Difficulty::Hard => 0x0004,
                    Difficulty::Hardest => 0x0000,
                };
                dsw3 = (dsw3 & !0x000C) | diff;
            }
            dsw3
        }
    }

    fn read_ioprot(&mut self, byte_offset: u32) -> u16 {
        let pa = self.port_inputs();
        let pb = self.port_system();
        let pc = self.port_dsw();
        let addr = deco_ioprot_addr(0, byte_offset);
        let (val, _) = self.ioprot.read_data(addr, pa, pb, pc);
        val
    }

    fn write_ioprot(&mut self, byte_offset: u32, data: u16, mem_mask: u16) {
        let addr = deco_ioprot_addr(0, byte_offset);
        let (_, snd) = self.ioprot.write_data(addr, data, mem_mask);
        if let Some(cmd) = snd {
            self.audio.write_soundlatch(cmd);
        }
    }

    fn read_word_hw(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match self.variant {
            RohgaVariant::Rohga => match a {
                0x00_0000..=0x1F_FFFF => read_rom_u16(&self.main_rom, a as usize),
                0x28_0000..=0x28_3FFF => self.read_ioprot(a - 0x28_0000),
                0x2C_0000 => self.port_dsw3(),
                0x32_1100 => {
                    self.vbl_irq = false;
                    0
                }
                0x3C_0000..=0x3C_1FFF => self.tilegen[0].vram_r(0, ((a - 0x3C_0000) >> 1) as usize),
                0x3C_2000..=0x3C_2FFF => self.tilegen[0].vram_r(1, ((a - 0x3C_2000) >> 1) as usize),
                0x3C_4000..=0x3C_4FFF => self.tilegen[1].vram_r(0, ((a - 0x3C_4000) >> 1) as usize),
                0x3C_6000..=0x3C_6FFF => self.tilegen[1].vram_r(1, ((a - 0x3C_6000) >> 1) as usize),
                0x3C_8000..=0x3C_9FFF => {
                    read_word_ram(&self.rowscroll[0], ((a - 0x3C_8000) >> 1) as usize)
                }
                0x3C_A000..=0x3C_BFFF => {
                    read_word_ram(&self.rowscroll[1], (((a - 0x3C_A000) & 0x0FFF) >> 1) as usize)
                }
                0x3C_C000..=0x3C_DFFF => {
                    read_word_ram(&self.rowscroll[2], (((a - 0x3C_C000) & 0x0FFF) >> 1) as usize)
                }
                0x3C_E000..=0x3C_FFFF => {
                    read_word_ram(&self.rowscroll[3], (((a - 0x3C_E000) & 0x0FFF) >> 1) as usize)
                }
                0x3D_0000..=0x3D_07FF => {
                    read_word_ram(&self.spriteram[0], ((a - 0x3D_0000) >> 1) as usize)
                }
                0x3E_0000..=0x3E_1FFF => self.palette.read(((a - 0x3E_0000) >> 1) as usize),
                0x3F_0000..=0x3F_3FFF => {
                    read_word_ram(&self.main_ram, ((a - 0x3F_0000) >> 1) as usize)
                }
                _ => 0,
            },
            RohgaVariant::Wizdfire => match a {
                0x00_0000..=0x1F_FFFF => read_rom_u16(&self.main_rom, a as usize),
                0x20_0000..=0x20_0FFF => self.tilegen[0].vram_r(0, ((a - 0x20_0000) >> 1) as usize),
                0x20_2000..=0x20_2FFF => self.tilegen[0].vram_r(1, ((a - 0x20_2000) >> 1) as usize),
                0x20_8000..=0x20_8FFF => self.tilegen[1].vram_r(0, ((a - 0x20_8000) >> 1) as usize),
                0x20_A000..=0x20_AFFF => self.tilegen[1].vram_r(1, ((a - 0x20_A000) >> 1) as usize),
                0x20_C000..=0x20_C7FF => {
                    read_word_ram(&self.rowscroll[2], ((a - 0x20_C000) >> 1) as usize)
                }
                0x20_E000..=0x20_E7FF => {
                    read_word_ram(&self.rowscroll[3], ((a - 0x20_E000) >> 1) as usize)
                }
                0x34_0000..=0x34_07FF => {
                    read_word_ram(&self.spriteram[0], ((a - 0x34_0000) >> 1) as usize)
                }
                0x36_0000..=0x36_07FF => {
                    read_word_ram(&self.spriteram[1], ((a - 0x36_0000) >> 1) as usize)
                }
                0x38_0000..=0x38_1FFF => self.palette.read(((a - 0x38_0000) >> 1) as usize),
                0xFD_C000..=0xFE_3FFF => {
                    read_word_ram(&self.main_ram, ((a - 0xFD_C000) >> 1) as usize)
                }
                0xFE_4000..=0xFE_7FFF => self.read_ioprot(a - 0xFE_4000),
                0xFE_8000..=0xFF_FFFF => {
                    read_word_ram(&self.extra_ram, ((a - 0xFE_8000) >> 1) as usize)
                }
                _ => 0,
            },
            RohgaVariant::Nitrobal => match a {
                0x00_0000..=0x1F_FFFF => read_rom_u16(&self.main_rom, a as usize),
                0x20_0000..=0x20_1FFF => {
                    self.tilegen[0].vram_r(0, (((a - 0x20_0000) & 0x0FFF) >> 1) as usize)
                }
                0x20_2000..=0x20_2FFF => {
                    self.tilegen[0].vram_r(1, (((a - 0x20_2000) & 0x07FF) >> 1) as usize)
                }
                0x20_4000..=0x20_47FF => {
                    read_word_ram(&self.rowscroll[0], ((a - 0x20_4000) >> 1) as usize)
                }
                0x20_6000..=0x20_67FF => {
                    read_word_ram(&self.rowscroll[1], ((a - 0x20_6000) >> 1) as usize)
                }
                0x20_8000..=0x20_8FFF => {
                    self.tilegen[1].vram_r(0, (((a - 0x20_8000) & 0x07FF) >> 1) as usize)
                }
                0x20_A000..=0x20_AFFF => {
                    self.tilegen[1].vram_r(1, (((a - 0x20_A000) & 0x07FF) >> 1) as usize)
                }
                0x20_C000..=0x20_C7FF => {
                    read_word_ram(&self.rowscroll[2], ((a - 0x20_C000) >> 1) as usize)
                }
                0x20_E000..=0x20_E7FF => {
                    read_word_ram(&self.rowscroll[3], ((a - 0x20_E000) >> 1) as usize)
                }
                0x32_0000 => self.port_dsw3(),
                0x34_0000..=0x34_07FF => {
                    read_word_ram(&self.spriteram[0], ((a - 0x34_0000) >> 1) as usize)
                }
                0x36_0000..=0x36_07FF => {
                    read_word_ram(&self.spriteram[1], ((a - 0x36_0000) >> 1) as usize)
                }
                0x38_0000..=0x38_1FFF => self.palette.read(((a - 0x38_0000) >> 1) as usize),
                0xFE_C000..=0xFF_3FFF => {
                    read_word_ram(&self.main_ram, ((a - 0xFE_C000) >> 1) as usize)
                }
                0xFF_4000..=0xFF_7FFF => self.read_ioprot(a - 0xFF_4000),
                0xFF_8000..=0xFF_FFFF => {
                    read_word_ram(&self.extra_ram, ((a - 0xFF_8000) >> 1) as usize)
                }
                _ => 0,
            },
            RohgaVariant::Schmeisr | RohgaVariant::Hangzo => match a {
                0x00_0000..=0x0F_FFFF => read_rom_u16(&self.main_rom, a as usize),
                0x28_0000..=0x28_3FFF => self.read_ioprot(a - 0x28_0000),
                0x2C_0000 | 0x30_0000 => self.port_dsw3(),
                0x31_0002 => self.port_system(),
                0x3C_0000..=0x3C_1FFF => self.tilegen[0].vram_r(0, ((a - 0x3C_0000) >> 1) as usize),
                0x3C_2000..=0x3C_2FFF => self.tilegen[0].vram_r(1, ((a - 0x3C_2000) >> 1) as usize),
                0x3C_4000..=0x3C_4FFF => self.tilegen[1].vram_r(0, ((a - 0x3C_4000) >> 1) as usize),
                0x3C_6000..=0x3C_6FFF => self.tilegen[1].vram_r(1, ((a - 0x3C_6000) >> 1) as usize),
                0x3C_8000..=0x3C_9FFF => {
                    read_word_ram(&self.rowscroll[0], ((a - 0x3C_8000) >> 1) as usize)
                }
                0x3C_A000..=0x3C_BFFF => {
                    read_word_ram(&self.rowscroll[1], (((a - 0x3C_A000) & 0x0FFF) >> 1) as usize)
                }
                0x3C_C000..=0x3C_DFFF => {
                    read_word_ram(&self.rowscroll[2], (((a - 0x3C_C000) & 0x0FFF) >> 1) as usize)
                }
                0x3C_E000..=0x3C_FFFF => {
                    read_word_ram(&self.rowscroll[3], (((a - 0x3C_E000) & 0x0FFF) >> 1) as usize)
                }
                0x3D_0000..=0x3D_07FF => {
                    read_word_ram(&self.spriteram[0], ((a - 0x3D_0000) >> 1) as usize)
                }
                0x3E_0000..=0x3E_3FFF => {
                    self.palette.read((((a - 0x3E_0000) & 0x1FFF) >> 1) as usize)
                }
                0x3F_0000..=0x3F_3FFF if self.variant == RohgaVariant::Hangzo => {
                    read_word_ram(&self.main_ram, ((a - 0x3F_0000) >> 1) as usize)
                }
                0xFF_0000..=0xFF_7FFF if self.variant == RohgaVariant::Schmeisr => {
                    read_word_ram(&self.main_ram, ((a - 0xFF_0000) >> 1) as usize)
                }
                _ => 0,
            },
        }
    }

    fn write_word_hw(&mut self, addr: u32, data: u16, mem_mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match self.variant {
            RohgaVariant::Rohga => match a {
                0x20_0000..=0x20_000F => {
                    self.tilegen[0].control_w(((a - 0x20_0000) >> 1) as usize, data, mem_mask);
                }
                0x24_0000..=0x24_000F => {
                    self.tilegen[1].control_w(((a - 0x24_0000) >> 1) as usize, data, mem_mask);
                }
                0x28_0000..=0x28_3FFF => self.write_ioprot(a - 0x28_0000, data, mem_mask),
                0x30_0000 => self.spriteram_buf[0].copy_from_slice(&self.spriteram[0]),
                0x31_000A => self.palette.dma(),
                0x32_2000 => self.priority = data,
                0x3C_0000..=0x3C_1FFF => {
                    self.tilegen[0].vram_w(0, ((a - 0x3C_0000) >> 1) as usize, data, mem_mask);
                }
                0x3C_2000..=0x3C_2FFF => {
                    self.tilegen[0].vram_w(1, ((a - 0x3C_2000) >> 1) as usize, data, mem_mask);
                }
                0x3C_4000..=0x3C_4FFF => {
                    self.tilegen[1].vram_w(0, ((a - 0x3C_4000) >> 1) as usize, data, mem_mask);
                }
                0x3C_6000..=0x3C_6FFF => {
                    self.tilegen[1].vram_w(1, ((a - 0x3C_6000) >> 1) as usize, data, mem_mask);
                }
                0x3C_8000..=0x3C_9FFF => {
                    write_word_ram(
                        &mut self.rowscroll[0],
                        ((a - 0x3C_8000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x3C_A000..=0x3C_BFFF => {
                    write_word_ram(
                        &mut self.rowscroll[1],
                        (((a - 0x3C_A000) & 0x0FFF) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x3C_C000..=0x3C_DFFF => {
                    write_word_ram(
                        &mut self.rowscroll[2],
                        (((a - 0x3C_C000) & 0x0FFF) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x3C_E000..=0x3C_FFFF => {
                    write_word_ram(
                        &mut self.rowscroll[3],
                        (((a - 0x3C_E000) & 0x0FFF) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x3D_0000..=0x3D_07FF => {
                    write_word_ram(
                        &mut self.spriteram[0],
                        ((a - 0x3D_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x3E_0000..=0x3E_1FFF => {
                    self.palette.write(((a - 0x3E_0000) >> 1) as usize, data, mem_mask);
                }
                0x3F_0000..=0x3F_3FFF => {
                    write_word_ram(
                        &mut self.main_ram,
                        ((a - 0x3F_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                _ => {}
            },
            RohgaVariant::Wizdfire => match a {
                0x20_0000..=0x20_0FFF => {
                    self.tilegen[0].vram_w(0, ((a - 0x20_0000) >> 1) as usize, data, mem_mask);
                }
                0x20_2000..=0x20_2FFF => {
                    self.tilegen[0].vram_w(1, ((a - 0x20_2000) >> 1) as usize, data, mem_mask);
                }
                0x20_8000..=0x20_8FFF => {
                    self.tilegen[1].vram_w(0, ((a - 0x20_8000) >> 1) as usize, data, mem_mask);
                }
                0x20_A000..=0x20_AFFF => {
                    self.tilegen[1].vram_w(1, ((a - 0x20_A000) >> 1) as usize, data, mem_mask);
                }
                0x20_C000..=0x20_C7FF => {
                    write_word_ram(
                        &mut self.rowscroll[2],
                        ((a - 0x20_C000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x20_E000..=0x20_E7FF => {
                    write_word_ram(
                        &mut self.rowscroll[3],
                        ((a - 0x20_E000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x30_0000..=0x30_000F => {
                    self.tilegen[0].control_w(((a - 0x30_0000) >> 1) as usize, data, mem_mask);
                }
                0x31_0000..=0x31_000F => {
                    self.tilegen[1].control_w(((a - 0x31_0000) >> 1) as usize, data, mem_mask);
                }
                0x32_0000 => self.priority = data,
                0x32_0004 => self.vbl_irq = false,
                0x34_0000..=0x34_07FF => {
                    write_word_ram(
                        &mut self.spriteram[0],
                        ((a - 0x34_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x35_0000 => self.spriteram_buf[0].copy_from_slice(&self.spriteram[0]),
                0x36_0000..=0x36_07FF => {
                    write_word_ram(
                        &mut self.spriteram[1],
                        ((a - 0x36_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x37_0000 => self.spriteram_buf[1].copy_from_slice(&self.spriteram[1]),
                0x38_0000..=0x38_1FFF => {
                    self.palette.write(((a - 0x38_0000) >> 1) as usize, data, mem_mask);
                }
                0x39_0008 => self.palette.dma(),
                0xFD_C000..=0xFE_3FFF => {
                    write_word_ram(
                        &mut self.main_ram,
                        ((a - 0xFD_C000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0xFE_4000..=0xFE_7FFF => self.write_ioprot(a - 0xFE_4000, data, mem_mask),
                0xFE_8000..=0xFF_FFFF => {
                    write_word_ram(
                        &mut self.extra_ram,
                        ((a - 0xFE_8000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                _ => {}
            },
            RohgaVariant::Nitrobal => match a {
                0x20_0000..=0x20_1FFF => {
                    self.tilegen[0].vram_w(
                        0,
                        (((a - 0x20_0000) & 0x0FFF) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x20_2000..=0x20_2FFF => {
                    self.tilegen[0].vram_w(
                        1,
                        (((a - 0x20_2000) & 0x07FF) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x20_4000..=0x20_47FF => {
                    write_word_ram(
                        &mut self.rowscroll[0],
                        ((a - 0x20_4000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x20_6000..=0x20_67FF => {
                    write_word_ram(
                        &mut self.rowscroll[1],
                        ((a - 0x20_6000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x20_8000..=0x20_8FFF => {
                    self.tilegen[1].vram_w(
                        0,
                        (((a - 0x20_8000) & 0x07FF) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x20_A000..=0x20_AFFF => {
                    self.tilegen[1].vram_w(
                        1,
                        (((a - 0x20_A000) & 0x07FF) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x20_C000..=0x20_C7FF => {
                    write_word_ram(
                        &mut self.rowscroll[2],
                        ((a - 0x20_C000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x20_E000..=0x20_E7FF => {
                    write_word_ram(
                        &mut self.rowscroll[3],
                        ((a - 0x20_E000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x30_0000..=0x30_000F => {
                    self.tilegen[0].control_w(((a - 0x30_0000) >> 1) as usize, data, mem_mask);
                }
                0x31_0000..=0x31_000F => {
                    self.tilegen[1].control_w(((a - 0x31_0000) >> 1) as usize, data, mem_mask);
                }
                0x32_0000 => self.priority = data,
                0x32_0004 => self.vbl_irq = false,
                0x34_0000..=0x34_07FF => {
                    write_word_ram(
                        &mut self.spriteram[0],
                        ((a - 0x34_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x35_0000 => self.spriteram_buf[0].copy_from_slice(&self.spriteram[0]),
                0x36_0000..=0x36_07FF => {
                    write_word_ram(
                        &mut self.spriteram[1],
                        ((a - 0x36_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x37_0000 => self.spriteram_buf[1].copy_from_slice(&self.spriteram[1]),
                0x38_0000..=0x38_1FFF => {
                    self.palette.write(((a - 0x38_0000) >> 1) as usize, data, mem_mask);
                }
                0x39_0008 => self.palette.dma(),
                0xFE_C000..=0xFF_3FFF => {
                    write_word_ram(
                        &mut self.main_ram,
                        ((a - 0xFE_C000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0xFF_4000..=0xFF_7FFF => self.write_ioprot(a - 0xFF_4000, data, mem_mask),
                0xFF_8000..=0xFF_FFFF => {
                    write_word_ram(
                        &mut self.extra_ram,
                        ((a - 0xFF_8000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                _ => {}
            },
            RohgaVariant::Schmeisr | RohgaVariant::Hangzo => match a {
                0x20_0000..=0x20_000F => {
                    self.tilegen[0].control_w(((a - 0x20_0000) >> 1) as usize, data, mem_mask);
                }
                0x24_0000..=0x24_000F => {
                    self.tilegen[1].control_w(((a - 0x24_0000) >> 1) as usize, data, mem_mask);
                }
                0x28_0000..=0x28_3FFF => self.write_ioprot(a - 0x28_0000, data, mem_mask),
                0x30_0000 => self.spriteram_buf[0].copy_from_slice(&self.spriteram[0]),
                0x31_000A => self.palette.dma(),
                0x32_1100 => self.vbl_irq = false,
                0x32_2000 => self.priority = data,
                0x3C_0000..=0x3C_1FFF => {
                    self.tilegen[0].vram_w(0, ((a - 0x3C_0000) >> 1) as usize, data, mem_mask);
                }
                0x3C_2000..=0x3C_2FFF => {
                    self.tilegen[0].vram_w(1, ((a - 0x3C_2000) >> 1) as usize, data, mem_mask);
                }
                0x3C_4000..=0x3C_4FFF => {
                    self.tilegen[1].vram_w(0, ((a - 0x3C_4000) >> 1) as usize, data, mem_mask);
                }
                0x3C_6000..=0x3C_6FFF => {
                    self.tilegen[1].vram_w(1, ((a - 0x3C_6000) >> 1) as usize, data, mem_mask);
                }
                0x3C_8000..=0x3C_9FFF => {
                    write_word_ram(
                        &mut self.rowscroll[0],
                        ((a - 0x3C_8000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x3C_A000..=0x3C_BFFF => {
                    write_word_ram(
                        &mut self.rowscroll[1],
                        (((a - 0x3C_A000) & 0x0FFF) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x3C_C000..=0x3C_DFFF => {
                    write_word_ram(
                        &mut self.rowscroll[2],
                        (((a - 0x3C_C000) & 0x0FFF) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x3C_E000..=0x3C_FFFF => {
                    write_word_ram(
                        &mut self.rowscroll[3],
                        (((a - 0x3C_E000) & 0x0FFF) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x3D_0000..=0x3D_07FF => {
                    write_word_ram(
                        &mut self.spriteram[0],
                        ((a - 0x3D_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x3E_0000..=0x3E_3FFF => {
                    self.palette.write((((a - 0x3E_0000) & 0x1FFF) >> 1) as usize, data, mem_mask);
                }
                0x3F_0000..=0x3F_3FFF if self.variant == RohgaVariant::Hangzo => {
                    write_word_ram(
                        &mut self.main_ram,
                        ((a - 0x3F_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0xFF_0000..=0xFF_7FFF if self.variant == RohgaVariant::Schmeisr => {
                    write_word_ram(
                        &mut self.main_ram,
                        ((a - 0xFF_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                _ => {}
            },
        }
    }

    #[inline]
    fn bank_offset(&self, chip: usize, layer: usize) -> u32 {
        (u32::from(self.tilegen[chip].layers[layer].bankval) & 0x30) << 8
    }

    fn render_frame(&mut self) {
        let flip = self.tilegen[0].flip_screen();
        let no_cb = |_: &mut u32, _: &mut u32, _: usize, _: bool| {};
        let default_mix = |p0: u16, p1: u16| p0 | ((p1 & 0x000F) << 4);
        let b0_0 = self.bank_offset(0, 0);
        let b0_1 = self.bank_offset(0, 1);
        let b1_0 = self.bank_offset(1, 0);
        let b1_1 = self.bank_offset(1, 1);

        match self.variant {
            RohgaVariant::Rohga | RohgaVariant::Schmeisr | RohgaVariant::Hangzo => {
                self.sprgen[0].flip_screen = !flip;
                self.screen.clear(self.palette.palette.get(768));

                match self.priority & 3 {
                    0 => {
                        if (self.priority & 4) != 0 {
                            self.tilegen[1].draw_combine_12(
                                &mut self.screen,
                                &self.palette.palette,
                                &self.tiles2,
                                Some(&self.rowscroll[2]),
                                b1_0,
                                b1_1,
                                8,
                                true,
                                3,
                                0xFF,
                                no_cb,
                                default_mix,
                            );
                        } else {
                            self.tilegen[1].draw_playfield(
                                1,
                                &mut self.screen,
                                &self.palette.palette,
                                &self.chars,
                                &self.tiles2,
                                Some(&self.rowscroll[3]),
                                b1_1,
                                8,
                                DrawFlags::OPAQUE,
                                1,
                                0xFF,
                                no_cb,
                            );
                            self.tilegen[1].draw_playfield(
                                0,
                                &mut self.screen,
                                &self.palette.palette,
                                &self.chars,
                                &self.tiles2,
                                Some(&self.rowscroll[2]),
                                b1_0,
                                8,
                                DrawFlags::TRANSPARENT,
                                2,
                                0xFF,
                                no_cb,
                            );
                        }
                        self.tilegen[0].draw_playfield(
                            1,
                            &mut self.screen,
                            &self.palette.palette,
                            &self.chars,
                            &self.tiles1,
                            Some(&self.rowscroll[1]),
                            b0_1,
                            8,
                            DrawFlags::TRANSPARENT,
                            4,
                            0xFF,
                            no_cb,
                        );
                    }
                    1 => {
                        self.tilegen[1].draw_playfield(
                            1,
                            &mut self.screen,
                            &self.palette.palette,
                            &self.chars,
                            &self.tiles2,
                            Some(&self.rowscroll[3]),
                            b1_1,
                            8,
                            DrawFlags::OPAQUE,
                            1,
                            0xFF,
                            no_cb,
                        );
                        self.tilegen[0].draw_playfield(
                            1,
                            &mut self.screen,
                            &self.palette.palette,
                            &self.chars,
                            &self.tiles1,
                            Some(&self.rowscroll[1]),
                            b0_1,
                            8,
                            DrawFlags::TRANSPARENT,
                            2,
                            0xFF,
                            no_cb,
                        );
                        self.tilegen[1].draw_playfield(
                            0,
                            &mut self.screen,
                            &self.palette.palette,
                            &self.chars,
                            &self.tiles2,
                            Some(&self.rowscroll[2]),
                            b1_0,
                            8,
                            DrawFlags::TRANSPARENT,
                            4,
                            0xFF,
                            no_cb,
                        );
                    }
                    2 => {
                        self.tilegen[0].draw_playfield(
                            1,
                            &mut self.screen,
                            &self.palette.palette,
                            &self.chars,
                            &self.tiles1,
                            Some(&self.rowscroll[1]),
                            b0_1,
                            8,
                            DrawFlags::TRANSPARENT,
                            1,
                            0xFF,
                            no_cb,
                        );
                        self.tilegen[1].draw_playfield(
                            1,
                            &mut self.screen,
                            &self.palette.palette,
                            &self.chars,
                            &self.tiles2,
                            Some(&self.rowscroll[3]),
                            b1_1,
                            8,
                            DrawFlags::TRANSPARENT,
                            2,
                            0xFF,
                            no_cb,
                        );
                        self.tilegen[1].draw_playfield(
                            0,
                            &mut self.screen,
                            &self.palette.palette,
                            &self.chars,
                            &self.tiles2,
                            Some(&self.rowscroll[2]),
                            b1_0,
                            8,
                            DrawFlags::TRANSPARENT,
                            4,
                            0xFF,
                            no_cb,
                        );
                    }
                    _ => {}
                }

                let is_rohga = self.variant == RohgaVariant::Rohga;
                let col_cb = move |col: u16, _ext: bool| -> u16 {
                    if is_rohga {
                        (col >> 9) & 0xF
                    } else {
                        let mut c = ((col >> 9) & 0xF) << 2;
                        if (col & 0x8000) != 0 {
                            c += 1;
                        }
                        c
                    }
                };
                let pri_cb = |pri: u16, _ext: bool| -> u8 {
                    match pri & 0x6000 {
                        0x4000 => 0xF0,
                        0x6000 => 0xF0 | 0xCC,
                        _ => 0,
                    }
                };
                self.sprgen[0].draw_sprites(
                    &mut self.screen,
                    &self.palette.palette,
                    &self.sprites1,
                    &self.spriteram_buf[0],
                    self.frame_count,
                    8,
                    1024,
                    col_cb,
                    Some(pri_cb),
                );
                self.tilegen[0].draw_playfield(
                    0,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles1,
                    Some(&self.rowscroll[0]),
                    b0_0,
                    8,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    no_cb,
                );
            }
            RohgaVariant::Wizdfire => {
                let spr_flip = !flip;
                self.sprgen[0].flip_screen = spr_flip;
                self.sprgen[1].flip_screen = spr_flip;
                let w = self.screen.width() as usize;
                let h = self.screen.height() as usize;

                self.sprgen[1].draw_to_raw_bitmap(
                    &mut self.raw_spr_buf[1],
                    w,
                    h,
                    &self.sprites2,
                    &self.spriteram_buf[1],
                    self.frame_count,
                    8,
                );
                self.sprgen[0].draw_to_raw_bitmap(
                    &mut self.raw_spr_buf[0],
                    w,
                    h,
                    &self.sprites1,
                    &self.spriteram_buf[0],
                    self.frame_count,
                    8,
                );

                self.screen.clear(self.palette.palette.get(512));
                self.tilegen[1].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles2,
                    Some(&self.rowscroll[3]),
                    b1_1,
                    8,
                    DrawFlags::OPAQUE,
                    0,
                    0xFF,
                    no_cb,
                );
                self.sprgen[0].copy_sprite_bitmap(
                    &mut self.screen,
                    &self.palette.palette,
                    &self.raw_spr_buf[0],
                    0x0600,
                    0x0600,
                    0x400,
                    0x1FF,
                    0xFF,
                );
                self.tilegen[0].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles1,
                    None,
                    b0_1,
                    8,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    no_cb,
                );
                self.sprgen[0].copy_sprite_bitmap(
                    &mut self.screen,
                    &self.palette.palette,
                    &self.raw_spr_buf[0],
                    0x0400,
                    0x0600,
                    0x400,
                    0x1FF,
                    0xFF,
                );

                if (self.priority & 0x1F) == 0x1F {
                    // Alpha-blend tilegen[1] layer 0 at 50% opacity.
                    self.alpha_layer_screen.clear([0, 0, 0, 0]);
                    self.tilegen[1].draw_playfield(
                        0,
                        &mut self.alpha_layer_screen,
                        &self.palette.palette,
                        &self.chars,
                        &self.tiles2,
                        Some(&self.rowscroll[2]),
                        b1_0,
                        8,
                        DrawFlags::TRANSPARENT,
                        1,
                        0xFF,
                        no_cb,
                    );
                    for y in 0..h as u32 {
                        for x in 0..w as u32 {
                            if self.alpha_layer_screen.priority_at(x, y) != 0 {
                                let src = self.alpha_layer_screen.pixel_at(x, y);
                                let dst = self.screen.pixel_at(x, y);
                                self.screen.set_pixel(x, y, alpha_blend_rgba(dst, src, 0x80));
                            }
                        }
                    }
                } else {
                    self.tilegen[1].draw_playfield(
                        0,
                        &mut self.screen,
                        &self.palette.palette,
                        &self.chars,
                        &self.tiles2,
                        Some(&self.rowscroll[2]),
                        b1_0,
                        8,
                        DrawFlags::TRANSPARENT,
                        0,
                        0xFF,
                        no_cb,
                    );
                }

                self.sprgen[0].copy_sprite_bitmap(
                    &mut self.screen,
                    &self.palette.palette,
                    &self.raw_spr_buf[0],
                    0x0000,
                    0x0400,
                    0x400,
                    0x1FF,
                    0xFF,
                );

                // mixwizdfirelayer(0, 0): sprite chip 2 with per-color alpha (bit 0x100).
                for y in 0..h {
                    let row = y * w;
                    for x in 0..w {
                        let pix = self.raw_spr_buf[1][row + x];
                        if (pix & 0x0F) != 0 {
                            let pen = pix & 0x1FF;
                            if (pen & 0x100) != 0 {
                                let src = self.palette.palette.get(usize::from(pen & 0xFF) + 0x600);
                                let dst = self.screen.pixel_at(x as u32, y as u32);
                                self.screen.set_pixel(
                                    x as u32,
                                    y as u32,
                                    alpha_blend_rgba(dst, src, 0x80),
                                );
                            } else {
                                let src = self.palette.palette.get(usize::from(pen) + 0x600);
                                self.screen.set_pixel(x as u32, y as u32, src);
                            }
                        }
                    }
                }

                self.tilegen[0].draw_playfield(
                    0,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles1,
                    None,
                    b0_0,
                    8,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    no_cb,
                );
            }
            RohgaVariant::Nitrobal => {
                let w = self.screen.width() as usize;
                let h = self.screen.height() as usize;
                draw_alt_format_to_raw_bitmap(
                    &mut self.raw_spr_buf[1],
                    w,
                    h,
                    &self.sprites2,
                    &self.spriteram_buf[1],
                    self.frame_count,
                    8,
                    flip,
                );
                draw_alt_format_to_raw_bitmap(
                    &mut self.raw_spr_buf[0],
                    w,
                    h,
                    &self.sprites1,
                    &self.spriteram_buf[0],
                    self.frame_count,
                    8,
                    flip,
                );

                self.screen.clear(self.palette.palette.get(512));
                self.tilegen[1].draw_combine_12(
                    &mut self.screen,
                    &self.palette.palette,
                    &self.tiles2,
                    Some(&self.rowscroll[2]),
                    b1_0,
                    b1_1,
                    8,
                    true,
                    0,
                    0xFF,
                    no_cb,
                    default_mix,
                );
                let pf2_pri: u8 = if self.priority == 0x20 { 0x40 } else { 0x08 };
                self.tilegen[0].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles1,
                    Some(&self.rowscroll[1]),
                    b0_1,
                    8,
                    DrawFlags::TRANSPARENT,
                    pf2_pri,
                    0xFF,
                    no_cb,
                );

                // mixnitroballlayer
                let pri_mode_20 = self.priority == 0x20;
                let pri2: u16 = if pri_mode_20 { 0x010 } else { 0x080 };
                for y in 0..h {
                    let row = y * w;
                    for x in 0..w {
                        let pix1 = self.raw_spr_buf[0][row + x];
                        let pix2 = self.raw_spr_buf[1][row + x];
                        let pri1: u16 = if pri_mode_20 {
                            match pix1 & 0xE00 {
                                0x000 => 0x080,
                                0x200 => 0x004,
                                0x400 => 0x002,
                                0x600 => 0x001,
                                0x800 => 0x100,
                                0xA00 => 0x020,
                                0xC00 => 0x008,
                                _ => 0x200,
                            }
                        } else {
                            match pix1 & 0xE00 {
                                0x000 => 0x200,
                                0x200 => 0x020,
                                0x400 => 0x008,
                                0x600 => 0x002,
                                0x800 => 0x100,
                                0xA00 => 0x040,
                                0xC00 => 0x004,
                                _ => 0x001,
                            }
                        };
                        let bgpri = u16::from(self.screen.priority_at(x as u32, y as u32));
                        let mut drawn1 = false;
                        if (pix1 & 0x0F) != 0 && pri1 > bgpri {
                            let src = self.palette.palette.get(usize::from(pix1 & 0x1FF) + 0x400);
                            self.screen.set_pixel(x as u32, y as u32, src);
                            drawn1 = true;
                        }
                        if (pix2 & 0x0F) != 0 && pri2 > bgpri && (!drawn1 || pri2 > pri1) {
                            let src = self.palette.palette.get(usize::from(pix2 & 0xFF) + 0x600);
                            if (pix2 & 0x100) != 0 {
                                let dst = self.screen.pixel_at(x as u32, y as u32);
                                self.screen.set_pixel(
                                    x as u32,
                                    y as u32,
                                    alpha_blend_rgba(dst, src, 0x80),
                                );
                            } else {
                                self.screen.set_pixel(x as u32, y as u32, src);
                            }
                        }
                    }
                }

                self.tilegen[0].draw_playfield(
                    0,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles1,
                    Some(&self.rowscroll[0]),
                    b0_0,
                    8,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    no_cb,
                );
            }
        }
    }
}

impl M68kBus for RohgaBoard {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if a < self.main_rom.len() as u32 {
            return read_rom_u8(&self.main_rom, a as usize);
        }
        let w = self.read_word_hw(a);
        if (a & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_word_hw(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x00FF_FFFF;
        if (a & 1) == 0 {
            self.write_word_hw(a, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_word_hw(a, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_word_hw(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.vbl_irq { 6 } else { 0 }
    }
}

impl ArcadeDriver for RohgaBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.variant {
            RohgaVariant::Rohga => {
                "M68000 @ 14 MHz + HuC6280 + YM2151 + 2x OKI6295, dual DECO16IC + 6bpp DECO52".to_owned()
            }
            RohgaVariant::Wizdfire => {
                "M68000 @ 14 MHz + HuC6280 + YM2151 + 2x OKI6295, dual DECO16IC + dual DECO52 (alpha)".to_owned()
            }
            RohgaVariant::Nitrobal => {
                "M68000 @ 14 MHz + HuC6280 + YM2151 + 2x OKI6295, dual DECO16IC (8bpp) + dual DECO52 (alt/alpha)".to_owned()
            }
            RohgaVariant::Schmeisr | RohgaVariant::Hangzo => {
                "M68000 @ 14 MHz + HuC6280 + YM2151 + 2x OKI6295, dual DECO16IC + DECO52".to_owned()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.input = *input;
        // 58 Hz frames start at VBLANK, which lasts 529 us (`rohga.cpp`), with the VBL interrupt;
        // none at power on. The 68000 runs on the frame grid.
        let (start, span) =
            frame_grid(self.cpu.cycles(), ROHGA_CPU_HZ, self.config.cpu_speed_percent, 58, 1);
        let vblank = vblank_span(span, 529, 58, 1);
        let lines = i64::from(ROHGA_TOTAL_LINES);

        let stereo_frames = stereo_frames_per_video_frame(DEFAULT_SAMPLE_RATE, ROHGA_REFRESH_HZ);
        self.mixer.begin_frame(stereo_frames);

        let mut cpu = core::mem::take(&mut self.cpu);
        if start >= 0 {
            self.vbl_irq = true;
            cpu.invalidate_irq_cache();
        }
        for l in 0..lines {
            self.in_vblank = span * l / lines < vblank;
            let target = (start + span * (l + 1) / lines) as u64;
            cpu.run(self, target);
        }
        self.cpu = cpu;

        self.audio.step_frame(ROHGA_REFRESH_HZ, render_audio, &mut self.mixer);
        self.mixer.finish_frame(false);

        if render_video {
            self.render_frame();
        }
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.extra_ram.fill(0);
        for tg in &mut self.tilegen {
            tg.reset();
        }
        for rs in &mut self.rowscroll {
            rs.fill(0);
        }
        for sr in &mut self.spriteram {
            sr.fill(0);
        }
        for sb in &mut self.spriteram_buf {
            sb.fill(0);
        }
        for sp in &mut self.sprgen {
            sp.reset();
        }
        self.palette.reset();
        self.ioprot.reset();
        self.priority = 0;
        self.vbl_irq = false;
        self.in_vblank = false;
        self.audio.reset();
        self.mixer.reset();
        self.frame_count = 0;

        let mut cpu = core::mem::take(&mut self.cpu);
        cpu.reset(self);
        self.cpu = cpu;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ROHG", 1, |io, _| {
            self.cpu.state(io);
            self.main_ram.state(io);
            self.extra_ram.state(io);
            self.tilegen[0].state(io);
            self.tilegen[1].state(io);
            for rs in &mut self.rowscroll {
                rs.state(io);
            }
            for sr in &mut self.spriteram {
                sr.state(io);
            }
            for sb in &mut self.spriteram_buf {
                sb.state(io);
            }
            self.sprgen[0].state(io);
            self.sprgen[1].state(io);
            self.palette.state(io);
            self.ioprot.state(io);
            self.priority.state(io);
            self.vbl_irq.state(io);
            self.in_vblank.state(io);
            self.audio.state(io);
            self.frame_count.state(io);
        });
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.main_ram)
    }
}
