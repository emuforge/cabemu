//! Data East Dark Seal / Gate of Doom (`darkseal.cpp`, PCB DE-0332-2) arcade driver.
//!
//! Supports all 5 sets: `darkseal`, `darkseal1`, `darksealj`, `gatedoom`, and `gatedoom1`.
//!
//! Hardware:
//! - Main CPU: Data East 59 (Motorola 68000) @ 12 MHz (bit 1 / bit 6 swapped program ROM)
//! - Sound CPU: Data East 45 (HuC6280) @ 8.055 MHz
//! - Sound chips: YM2203 @ 4.0275 MHz, YM2151 @ 3.58 MHz, 2x OKI MSM6295 @ 1.0068 / 2.01375 MHz
//! - Video: Dual DECO 55 tilemap generators (`Deco16Ic`, 64x64 + 64x32), DECO 52 sprite generator
//!   (`DecoSpr`), 2048-entry split 24-bit xBGR888 palette
//!
//! Derived from audited MAME `mame0289` (`src/mame/dataeast/darkseal.cpp`, `BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_huc6280::irq as huc_irq;
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use crate::dataeast::shared::{
    Deco16Ic, Deco16Size, DecoHucSoundBoard, DecoHucSoundConfig, DecoMix, DecoScreen, DecoSpr,
    DecodedGfx, DrawFlags,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    Deco16Palette, frame_grid, optional_region, read_rom_u8, read_rom_u16, read_word_ram,
    read_word_ram_u8, require_region, stereo_frames_per_video_frame, vblank_span, write_word_ram,
    write_word_ram_u8,
};

/// Registered driver ID for the Dark Seal / Gate of Doom board family.
pub const DRIVER_ID: &str = "deco_darkseal";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Data East Dark Seal / Gate of Doom";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 240;
const VIS_Y_TOP: i32 = 8;
const REFRESH_HZ: f64 = 58.0;
const MAIN_CLOCK_HZ: u32 = 12_000_000;
const SCANLINES_PER_FRAME: u32 = 256;

/// Decrypts the Dark Seal / Gate of Doom M68000 program ROM (swaps bit 1 and bit 6 in every byte).
fn decrypt_darkseal_main_rom(rom: &mut [u8]) {
    for b in rom.iter_mut() {
        *b = (*b & 0xBD) | ((*b & 0x02) << 5) | ((*b & 0x40) >> 5);
    }
}

/// Decodes planar ROM tiles with an explicit tile count (avoids fractional plane ambiguity).
#[allow(clippy::too_many_arguments)]
fn decode_planar_exact(
    rom: &[u8],
    width: usize,
    height: usize,
    count: usize,
    plane_offsets: &[usize],
    x_offsets: &[usize],
    y_offsets: &[usize],
    char_inc: usize,
) -> DecodedGfx {
    if rom.is_empty() || count == 0 || plane_offsets.is_empty() {
        return DecodedGfx { width, height, count: 0, pixels: Vec::new() };
    }
    let tile_pixels = width * height;
    let mut pixels = vec![0u8; count * tile_pixels];
    let planes = plane_offsets.len();

    for tile in 0..count {
        let tile_base = tile * char_inc;
        let dst_base = tile * tile_pixels;
        for (y, &yoff) in y_offsets.iter().take(height).enumerate() {
            let row_dst = dst_base + y * width;
            for (x, &xoff) in x_offsets.iter().take(width).enumerate() {
                let mut pix = 0u8;
                for (p, &poff) in plane_offsets.iter().enumerate() {
                    let bit_pos = tile_base + poff + yoff + xoff;
                    let byte_idx = bit_pos >> 3;
                    if byte_idx < rom.len() {
                        let shift = 7 - (bit_pos & 7);
                        let bit = (rom[byte_idx] >> shift) & 1;
                        pix |= bit << (planes - 1 - p);
                    }
                }
                pixels[row_dst + x] = pix;
            }
        }
    }
    DecodedGfx { width, height, count, pixels }
}

/// Decodes Dark Seal 8x8 4bpp characters (`planes = [8, 0, half+8, half]`).
fn decode_darkseal_8x8(rom: &[u8]) -> DecodedGfx {
    let half = (rom.len() * 8) / 2;
    let count = half / (16 * 8);
    let planes = [8, 0, half + 8, half];
    let xoff = [0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 16, 32, 48, 64, 80, 96, 112];
    decode_planar_exact(rom, 8, 8, count, &planes, &xoff, &yoff, 16 * 8)
}

/// Decodes Dark Seal 16x16 4bpp tiles and sprites (`planes = [8, 0, half+8, half]`).
fn decode_darkseal_16x16(rom: &[u8]) -> DecodedGfx {
    let half = (rom.len() * 8) / 2;
    let count = half / (64 * 8);
    let planes = [8, 0, half + 8, half];
    let xoff = [256, 257, 258, 259, 260, 261, 262, 263, 0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240];
    decode_planar_exact(rom, 16, 16, count, &planes, &xoff, &yoff, 64 * 8)
}

struct DarksealBoard {
    main_rom: Vec<u8>,
    main_ram: Vec<u8>,
    tilegen: [Deco16Ic; 2],
    rowscroll_1: Vec<u16>,
    rowscroll_3: Vec<u16>,
    spriteram: Vec<u16>,
    spriteram_buf: Vec<u16>,
    sprgen: DecoSpr,
    palette: Deco16Palette,
    sound: DecoHucSoundBoard,
    vbl_irq: bool,
    /// The cycle `vbl_irq` was raised at (`crate::m68k::Irqs` timing; not saved: a loaded state
    /// sees it at once).
    vbl_at: u64,
    /// The cycle this frame's VBLANK ends at.
    vblank_until: u64,
    /// The cycle this frame ends at.
    frame_until: u64,
    in_vblank: bool,
    p1_p2: u16,
    system: u8,
    dsw: u16,
    frame_count: u64,
}

impl DarksealBoard {
    /// VBLANK at the cycle `at` of a read: MAME's screen answers for the time of the read.
    fn vblank_at(&mut self, at: u64) {
        self.in_vblank = at < self.vblank_until || at >= self.frame_until;
    }

    /// The held VBL interrupt, as the 68000 latches it.
    fn irqs(&self) -> crate::m68k::Irqs {
        let mut irqs = crate::m68k::Irqs::default();
        if self.vbl_irq {
            irqs.raise(6, self.vbl_at);
        }
        irqs
    }

    fn new(
        main_rom: Vec<u8>,
        audio_rom: Vec<u8>,
        oki1_rom: Vec<u8>,
        oki2_rom: Vec<u8>,
        config: &DriverConfig,
    ) -> Self {
        let sound_cfg = DecoHucSoundConfig {
            huc_clock_hz: 32_220_000 / 12,
            ym2151_clock_hz: 3_580_000,
            ym2203_clock_hz: 4_027_500,
            oki1_clock_hz: 1_006_875,
            oki1_pin7: true,
            oki2_clock_hz: 2_013_750,
            oki2_pin7: true,
            ym2151_irq_mask: huc_irq::IRQ2,
            ym2203_irq_mask: 0,
            soundlatch_irq_mask: huc_irq::IRQ1,
            soundlatch_triggers_nmi: false,
            enable_psg: false,
            mix: DecoMix { mono: true, ym2203: 0.45, ym2151: 0.55, oki: [1.00, 0.60] },
            ym2203_base: 0x10_0000,
            ym2151_base: 0x11_0000,
            oki1_base: 0x12_0000,
            oki2_base: 0x13_0000,
            latch_base: 0x14_0000,
            ram_base: 0x1F_0000,
            ct2_switches_oki1_bank: false,
            ct1_switches_oki2_bank: false,
        };

        let mut board = Self {
            main_rom,
            main_ram: vec![0u8; 0x4000],
            tilegen: [
                Deco16Ic::new(Deco16Size::Size64x64, Deco16Size::Size64x64, 0x00, 0x00),
                Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0x00, 0x00),
            ],
            rowscroll_1: vec![0u16; 0x800],
            rowscroll_3: vec![0u16; 0x800],
            spriteram: vec![0u16; 0x400],
            spriteram_buf: vec![0u16; 0x400],
            sprgen: DecoSpr::new(),
            palette: Deco16Palette::new(2048),
            sound: DecoHucSoundBoard::new(sound_cfg, audio_rom, oki1_rom, oki2_rom),
            vbl_irq: false,
            vbl_at: 0,
            vblank_until: 0,
            frame_until: 0,
            in_vblank: false,
            p1_p2: 0xFFFF,
            system: 0xF7,
            dsw: 0x7FFF,
            frame_count: 0,
        };
        board.apply_config(config);
        board
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.tilegen[0].reset();
        self.tilegen[1].reset();
        self.rowscroll_1.fill(0);
        self.rowscroll_3.fill(0);
        self.spriteram.fill(0);
        self.spriteram_buf.fill(0);
        self.sprgen.reset();
        self.palette.reset();
        self.sound.reset();
        self.vbl_irq = false;
        self.in_vblank = false;
        self.frame_count = 0;
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        // Default SW1 = 0xFF (1C/1C, Flip Off), SW2 = 0x7F (3 lives, Normal, Energy 3, Continue Yes, Demo Sound On).
        let mut dsw: u16 = 0x7FFF;
        let diff_bits: u16 = match config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x0800,
            Difficulty::Default | Difficulty::Normal => 0x0C00,
            Difficulty::Hard => 0x0400,
            Difficulty::Hardest => 0x0000,
        };
        dsw = (dsw & !0x0C00) | diff_bits;
        self.dsw = dsw;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let mut p = 0xFFFFu16;
        let p1 = input.pads[0];
        if p1.has(ArcadePad::UP) {
            p &= !0x0001;
        }
        if p1.has(ArcadePad::DOWN) {
            p &= !0x0002;
        }
        if p1.has(ArcadePad::LEFT) {
            p &= !0x0004;
        }
        if p1.has(ArcadePad::RIGHT) {
            p &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            p &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            p &= !0x0020;
        }
        if p1.has(ArcadePad::START) {
            p &= !0x0080;
        }

        let p2 = input.pads[1];
        if p2.has(ArcadePad::UP) {
            p &= !0x0100;
        }
        if p2.has(ArcadePad::DOWN) {
            p &= !0x0200;
        }
        if p2.has(ArcadePad::LEFT) {
            p &= !0x0400;
        }
        if p2.has(ArcadePad::RIGHT) {
            p &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            p &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            p &= !0x2000;
        }
        if p2.has(ArcadePad::START) {
            p &= !0x8000;
        }
        self.p1_p2 = p;

        let mut sys = 0xF7u8;
        if p1.has(ArcadePad::COIN) {
            sys &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            sys &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) || input.service_active {
            sys &= !0x04;
        }
        self.system = sys;
    }

    fn read_word(&self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x000000..=0x07FFFF => read_rom_u16(&self.main_rom, a as usize),
            0x100000..=0x103FFF => {
                let off = (a - 0x100000) as usize;
                u16::from_be_bytes([self.main_ram[off], self.main_ram[off + 1]])
            }
            0x120000..=0x1207FF => read_word_ram(&self.spriteram, ((a - 0x120000) >> 1) as usize),
            0x140000..=0x140FFF => self.palette.read_lo(((a - 0x140000) >> 1) as usize),
            0x141000..=0x141FFF => self.palette.read_hi(((a - 0x141000) >> 1) as usize),
            0x180000 => self.dsw,
            0x180002 => self.p1_p2,
            0x180004 => u16::from(self.system | if self.in_vblank { 0x08 } else { 0x00 }),
            0x180006 | 0x18000A => 0,
            0x200000..=0x201FFF => self.tilegen[1].vram_r(0, ((a - 0x200000) >> 1) as usize),
            0x202000..=0x203FFF => self.tilegen[1].vram_r(1, ((a - 0x202000) >> 1) as usize),
            0x220000..=0x220FFF => read_word_ram(&self.rowscroll_1, ((a - 0x220000) >> 1) as usize),
            0x222000..=0x222FFF => read_word_ram(&self.rowscroll_3, ((a - 0x222000) >> 1) as usize),
            0x260000..=0x261FFF => self.tilegen[0].vram_r(0, ((a - 0x260000) >> 1) as usize),
            0x262000..=0x263FFF => self.tilegen[0].vram_r(1, ((a - 0x262000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn read_byte(&self, addr: u32) -> u8 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x000000..=0x07FFFF => read_rom_u8(&self.main_rom, a as usize),
            0x100000..=0x103FFF => self.main_ram[(a - 0x100000) as usize],
            0x120000..=0x1207FF => read_word_ram_u8(&self.spriteram, (a - 0x120000) as usize),
            0x220000..=0x220FFF => read_word_ram_u8(&self.rowscroll_1, (a - 0x220000) as usize),
            0x222000..=0x222FFF => read_word_ram_u8(&self.rowscroll_3, (a - 0x222000) as usize),
            _ => {
                let w = self.read_word(a & !1);
                if (a & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
            }
        }
    }

    fn write_word_masked(&mut self, addr: u32, val: u16, mem_mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x100000..=0x103FFF => {
                let off = (a - 0x100000) as usize;
                if (mem_mask & 0xFF00) != 0 {
                    self.main_ram[off] = (val >> 8) as u8;
                }
                if (mem_mask & 0x00FF) != 0 {
                    self.main_ram[off + 1] = (val & 0xFF) as u8;
                }
            }
            0x120000..=0x1207FF => {
                write_word_ram(&mut self.spriteram, ((a - 0x120000) >> 1) as usize, val, mem_mask);
            }
            0x140000..=0x140FFF => {
                self.palette.write_lo(((a - 0x140000) >> 1) as usize, val, mem_mask);
            }
            0x141000..=0x141FFF => {
                self.palette.write_hi(((a - 0x141000) >> 1) as usize, val, mem_mask);
            }
            0x180006 => {
                self.spriteram_buf.copy_from_slice(&self.spriteram);
            }
            0x180008 => {
                if (mem_mask & 0x00FF) != 0 {
                    self.sound.write_soundlatch((val & 0xFF) as u8);
                }
            }
            0x18000A => {
                self.vbl_irq = false;
            }
            0x200000..=0x201FFF => {
                self.tilegen[1].vram_w(0, ((a - 0x200000) >> 1) as usize, val, mem_mask);
            }
            0x202000..=0x203FFF => {
                self.tilegen[1].vram_w(1, ((a - 0x202000) >> 1) as usize, val, mem_mask);
            }
            0x220000..=0x220FFF => {
                write_word_ram(
                    &mut self.rowscroll_1,
                    ((a - 0x220000) >> 1) as usize,
                    val,
                    mem_mask,
                );
            }
            0x222000..=0x222FFF => {
                write_word_ram(
                    &mut self.rowscroll_3,
                    ((a - 0x222000) >> 1) as usize,
                    val,
                    mem_mask,
                );
            }
            0x240000..=0x24000F => {
                self.tilegen[1].control_w(((a - 0x240000) >> 1) as usize, val, mem_mask);
            }
            0x260000..=0x261FFF => {
                self.tilegen[0].vram_w(0, ((a - 0x260000) >> 1) as usize, val, mem_mask);
            }
            0x262000..=0x263FFF => {
                self.tilegen[0].vram_w(1, ((a - 0x262000) >> 1) as usize, val, mem_mask);
            }
            0x2A0000..=0x2A000F => {
                self.tilegen[0].control_w(((a - 0x2A0000) >> 1) as usize, val, mem_mask);
            }
            _ => {}
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8) {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x100000..=0x103FFF => self.main_ram[(a - 0x100000) as usize] = val,
            0x120000..=0x1207FF => {
                write_word_ram_u8(&mut self.spriteram, (a - 0x120000) as usize, val);
            }
            0x220000..=0x220FFF => {
                write_word_ram_u8(&mut self.rowscroll_1, (a - 0x220000) as usize, val);
            }
            0x222000..=0x222FFF => {
                write_word_ram_u8(&mut self.rowscroll_3, (a - 0x222000) as usize, val);
            }
            _ => {
                if (a & 1) == 0 {
                    self.write_word_masked(a, u16::from(val) << 8, 0xFF00);
                } else {
                    self.write_word_masked(a & !1, u16::from(val), 0x00FF);
                }
            }
        }
    }
}

impl Stateful for DarksealBoard {
    fn state(&mut self, io: &mut StateIo) {
        self.main_ram.state(io);
        self.tilegen[0].state(io);
        self.tilegen[1].state(io);
        self.rowscroll_1.state(io);
        self.rowscroll_3.state(io);
        self.spriteram.state(io);
        self.spriteram_buf.state(io);
        self.sprgen.state(io);
        self.palette.state(io);
        self.sound.state(io);
        self.vbl_irq.state(io);
        self.in_vblank.state(io);
        self.frame_count.state(io);
    }
}

struct DarksealBus<'a>(&'a mut DarksealBoard);

impl M68kBus for DarksealBus<'_> {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        self.0.vblank_at(at);
        self.0.read_byte(addr)
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        self.0.vblank_at(at);
        self.0.read_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        self.0.write_byte(addr, val);
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_word_masked(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.0.irqs().ipl(at.saturating_sub(4))
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.0.irqs().ipl(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.0.irqs().next(at)
    }

    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        (addr & 0x00FF_FFFE) == 0x18000A
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        a <= 0x07FFFF || (0x100000..=0x103FFF).contains(&a)
    }
}

struct DarksealDriver {
    desc: &'static RomSetDesc,
    cpu: M68kCpu,
    board: DarksealBoard,
    gfx_chars: DecodedGfx,
    gfx_tiles1: DecodedGfx,
    gfx_tiles2: DecodedGfx,
    gfx_sprites: DecodedGfx,
    screen: DecoScreen,
    mixer: AudioMixer,
    cpu_speed_percent: u32,
}

impl DarksealDriver {
    fn render_video(&mut self) {
        let flip = (self.board.tilegen[1].control_r(0) & 0x0080) == 0;
        self.board.sprgen.flip_screen = flip;

        let saved_ctrl0 = [self.board.tilegen[0].control[0], self.board.tilegen[1].control[0]];
        let flip_bit = if flip { 0x0080 } else { 0x0000 };
        self.board.tilegen[0].control[0] = (saved_ctrl0[0] & !0x0080) | flip_bit;
        self.board.tilegen[1].control[0] = (saved_ctrl0[1] & !0x0080) | flip_bit;

        // Effective palette bases: chars = 0x00, tiles1 (16x16) = 0x30 (768), tiles2 (16x16) = 0x40 (1024).
        for layer_idx in 0..2 {
            self.board.tilegen[0].layers[layer_idx].colour_bank =
                if self.board.tilegen[0].layers[layer_idx].is_8x8() { 0x00 } else { 0x30 };
            self.board.tilegen[1].layers[layer_idx].colour_bank =
                if self.board.tilegen[1].layers[layer_idx].is_8x8() { 0x00 } else { 0x40 };
        }

        self.screen.clear([0, 0, 0, 0xFF]);

        self.board.tilegen[1].draw_playfield(
            0,
            &mut self.screen,
            &self.board.palette.palette,
            &self.gfx_chars,
            &self.gfx_tiles2,
            Some(&self.board.rowscroll_3),
            0,
            VIS_Y_TOP,
            DrawFlags::TRANSPARENT,
            0,
            0xFF,
            |_, _, _, _| {},
        );
        self.board.tilegen[1].draw_playfield(
            1,
            &mut self.screen,
            &self.board.palette.palette,
            &self.gfx_chars,
            &self.gfx_tiles2,
            Some(&self.board.rowscroll_3),
            0,
            VIS_Y_TOP,
            DrawFlags::TRANSPARENT,
            0,
            0xFF,
            |_, _, _, _| {},
        );
        self.board.tilegen[0].draw_playfield(
            0,
            &mut self.screen,
            &self.board.palette.palette,
            &self.gfx_chars,
            &self.gfx_tiles1,
            Some(&self.board.rowscroll_1),
            0,
            VIS_Y_TOP,
            DrawFlags::TRANSPARENT,
            0,
            0xFF,
            |_, _, _, _| {},
        );

        self.board.sprgen.draw_sprites(
            &mut self.screen,
            &self.board.palette.palette,
            &self.gfx_sprites,
            &self.board.spriteram_buf,
            self.board.frame_count,
            VIS_Y_TOP,
            0x100,
            |raw_x, _| (raw_x >> 9) & 0x1F,
            None::<fn(u16, bool) -> u8>,
        );

        self.board.tilegen[0].draw_playfield(
            1,
            &mut self.screen,
            &self.board.palette.palette,
            &self.gfx_chars,
            &self.gfx_tiles1,
            Some(&self.board.rowscroll_1),
            0,
            VIS_Y_TOP,
            DrawFlags::TRANSPARENT,
            0,
            0xFF,
            |_, _, _, _| {},
        );

        self.board.tilegen[0].control[0] = saved_ctrl0[0];
        self.board.tilegen[1].control[0] = saved_ctrl0[1];
    }
}

impl ArcadeDriver for DarksealDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "M68000 @ 12 MHz + HuC6280 @ 8.055 MHz + YM2203 + YM2151 + 2x OKI6295 + 2x DECO55 + DECO52"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.update_inputs(input);

        // 58 Hz frames start at VBLANK (line 248), which lasts 529 us, with the VBL interrupt;
        // none at power on.
        let (start, span) =
            frame_grid(self.cpu.cycles(), MAIN_CLOCK_HZ, self.cpu_speed_percent, 58, 1);
        let vblank = vblank_span(span, 529, 58, 1);
        self.board.vblank_until = (start + vblank).max(0) as u64;
        self.board.frame_until = (start + span) as u64;
        let lines = i64::from(SCANLINES_PER_FRAME);
        if start >= 0 {
            self.board.vbl_irq = true;
            self.board.vbl_at = start as u64;
            self.cpu.invalidate_irq_cache();
        }

        for l in 0..lines {
            self.board.in_vblank = span * l / lines < vblank;
            let target = (start + span * (l + 1) / lines) as u64;
            let mut bus = DarksealBus(&mut self.board);
            crate::trace::run_m68k(&mut self.cpu, &mut bus, target, |_| true);
        }

        let stereo_frames = stereo_frames_per_video_frame(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        if render_audio {
            self.mixer.begin_frame(stereo_frames);
        }
        self.board.sound.step_frame(REFRESH_HZ, render_audio, &mut self.mixer);
        if render_audio {
            let _ = self.mixer.finish_frame(false);
        }

        if render_video {
            self.render_video();
        }
        self.board.frame_count = self.board.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.board.reset();
        let mut bus = DarksealBus(&mut self.board);
        crate::m68k::reset(&mut self.cpu, &mut bus);
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent;
        self.board.apply_config(config);
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.board.state(io);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.main_ram)
    }
}

/// Instantiates a Dark Seal / Gate of Doom arcade board driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if any required ROM region is missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut main_rom = require_region(rom_set, "maincpu")?;
    decrypt_darkseal_main_rom(&mut main_rom);

    let audio_rom = require_region(rom_set, "audiocpu")?;
    let chars_rom = require_region(rom_set, "chars")?;
    let tiles1_rom = require_region(rom_set, "tiles1")?;
    let tiles2_rom = require_region(rom_set, "tiles2")?;
    let sprites_rom = require_region(rom_set, "sprites")?;
    let oki1_rom = optional_region(rom_set, "oki1");
    let oki2_rom = optional_region(rom_set, "oki2");

    let gfx_chars = decode_darkseal_8x8(&chars_rom);
    let gfx_tiles1 = decode_darkseal_16x16(&tiles1_rom);
    let gfx_tiles2 = decode_darkseal_16x16(&tiles2_rom);
    let gfx_sprites = decode_darkseal_16x16(&sprites_rom);

    let mut board = DarksealBoard::new(main_rom, audio_rom, oki1_rom, oki2_rom, config);
    let mut cpu = M68kCpu::new();
    {
        let mut bus = DarksealBus(&mut board);
        crate::m68k::reset(&mut cpu, &mut bus);
    }

    Ok(Box::new(DarksealDriver {
        desc: rom_set.desc,
        cpu,
        board,
        gfx_chars,
        gfx_tiles1,
        gfx_tiles2,
        gfx_sprites,
        screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        cpu_speed_percent: config.cpu_speed_percent,
    }))
}
