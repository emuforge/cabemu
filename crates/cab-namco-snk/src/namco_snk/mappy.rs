//! Namco Mappy / Super Pac-Man / Pac & Pal / Grobda / Phozon / Tower of Druaga /
//! Dig Dug II / Motos arcade board driver (`namco/mappy.cpp`).
//!
//! Hardware architecture:
//! - Main CPU: Motorola MC6809E at `1.536 MHz` (`18.432 MHz / 12`);
//! - Sub/Sound CPU: Motorola MC6809E at `1.536 MHz`;
//! - Sub2 CPU (Phozon only): third Motorola MC6809E at `1.536 MHz`;
//! - Sound: Namco 15XX 8-voice wavetable sound generator (`24,000 Hz`, `forge-namco-wsg`);
//! - Custom I/O: dual Namco 56XX / 58XX / 59XX MB8843 MCUs behind the 16XX interface;
//! - Video: `288x224` (`60.606 Hz`, vertical `Rotate90`), 2bpp tilemap (static `36x28`
//!   on Super Pac-Man/Phozon, scrolling `36x60` on Mappy family) + 2bpp/4bpp sprites
//!   with resistor-weighted PROM color palette and per-tile priority.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{NAMCO_15XX, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809};
use forge_namco_wsg::NamcoWsg;
use forge_state::{StateIo, Stateful};

use crate::namco_snk::namco_classics_mod::{
    NamcoIoChip, NamcoIoType, namco_rgb332_prom, namco_rgb444_prom,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for the Namco Mappy / Super Pac-Man family.
pub const DRIVER_ID: &str = "mappy";

const SCREEN_W: usize = 288;
const SCREEN_H: usize = 224;
const CPU_CYCLES_PER_FRAME: u32 = 25_344; // 1.536 MHz / 60.606060 Hz
const SLICES_PER_FRAME: usize = 64;
const CYCLES_PER_SLICE: u32 = CPU_CYCLES_PER_FRAME / SLICES_PER_FRAME as u32;
const WSG_RATE_HZ: u64 = 24_000;
const REFRESH_HZ_NUM: u64 = 18_432_000 / 3;
const REFRESH_HZ_DEN: u64 = 384 * 264;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MappyVariant {
    SuperPac,
    PacNPal,
    Grobda,
    Phozon,
    Mappy,
    ToDruaga,
    DigDug2,
    Motos,
}

impl MappyVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "superpac" | "superpacm" => Self::SuperPac,
            "pacnpal" | "pacnpal2" | "pacnchmp" => Self::PacNPal,
            "grobda" | "grobda2" | "grobda3" => Self::Grobda,
            "phozon" | "phozons" => Self::Phozon,
            "todruaga" | "todruagao" | "todruagas" => Self::ToDruaga,
            "digdug2" | "digdug2o" => Self::DigDug2,
            "motos" => Self::Motos,
            _ => Self::Mappy,
        }
    }

    const fn is_mappy_family(self) -> bool {
        matches!(self, Self::Mappy | Self::ToDruaga | Self::DigDug2 | Self::Motos)
    }

    const fn is_superpac_family(self) -> bool {
        matches!(self, Self::SuperPac | Self::PacNPal | Self::Grobda)
    }

    const fn io_types(self) -> (NamcoIoType, NamcoIoType) {
        match self {
            Self::SuperPac | Self::Motos => (NamcoIoType::Io56xx, NamcoIoType::Io56xx),
            Self::PacNPal => (NamcoIoType::Io56xx, NamcoIoType::Io59xx),
            Self::Grobda | Self::Phozon | Self::ToDruaga | Self::DigDug2 => {
                (NamcoIoType::Io58xx, NamcoIoType::Io56xx)
            }
            Self::Mappy => (NamcoIoType::Io58xx, NamcoIoType::Io58xx),
        }
    }

    const fn default_dsw(self) -> (u8, u8) {
        // Active-low hardware DIP defaults from MAME mappy.cpp
        match self {
            Self::SuperPac => (0xFF, 0xFF),
            Self::PacNPal => (0x77, 0xFF),
            Self::Grobda => (0xC9, 0xFF),
            Self::Phozon => (0xFF, 0xFF),
            Self::Mappy => (0xFF, 0xFF),
            Self::ToDruaga => (0xFF, 0xFF),
            Self::DigDug2 => (0xFF, 0xFF),
            Self::Motos => (0xFF, 0xFF),
        }
    }

    const fn has_btn2(self) -> bool {
        matches!(self, Self::Grobda | Self::DigDug2 | Self::Motos)
    }
}

struct MappyShared {
    variant: MappyVariant,
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    sub2_rom: Vec<u8>,
    videoram: Vec<u8>,
    spriteram: Vec<u8>, // 0x1800 bytes (main work RAM + sprite RAM)
    sub2_ram: Vec<u8>,  // 0x800 bytes (Phozon sub2 private RAM)
    sound_ram: [u8; 0x400],
    wsg: NamcoWsg,
    io: [NamcoIoChip; 2],
    dipmux_sel: u8,
    main_irq_mask: bool,
    sub_irq_mask: bool,
    sub2_irq_mask: bool,
    sub_reset: bool,
    sub2_reset: bool,
    sub_reset_edge: bool,
    sub2_reset_edge: bool,
    flip_screen: bool,
    scroll: u8,
    dsw1: u8,
    dsw2: u8,
    input_coins: u8,
    input_p1: u8,
    input_p2: u8,
    input_buttons: u8,
    input_dsw0: u8,
    // Grobda 15xx reg 0x02 counter direct-load shadow is handled via WSG
}

impl MappyShared {
    fn write_latch(
        &mut self,
        offset: u16,
        main_cpu: &mut M6809,
        sub_cpu: &mut M6809,
        sub2_cpu: &mut M6809,
    ) {
        let bit = (offset >> 1) & 7;
        let val = (offset & 1) != 0;
        match bit {
            0 => {
                self.sub_irq_mask = val;
                if !val {
                    sub_cpu.set_irq(false);
                }
            }
            1 => {
                self.main_irq_mask = val;
                if !val {
                    main_cpu.set_irq(false);
                }
            }
            2 => {
                if self.variant == MappyVariant::Phozon {
                    self.sub2_irq_mask = val;
                    if !val {
                        sub2_cpu.set_irq(false);
                    }
                } else if self.variant.is_mappy_family() {
                    self.flip_screen = val;
                }
            }
            3 => {
                self.wsg.set_enabled(val);
            }
            4 => {
                let in_reset = !val;
                self.io[0].set_reset(in_reset);
                self.io[1].set_reset(in_reset);
            }
            5 => {
                let in_reset = !val;
                if self.sub_reset && !in_reset {
                    self.sub_reset_edge = true;
                }
                self.sub_reset = in_reset;
            }
            6 if self.variant == MappyVariant::Phozon => {
                let in_reset = !val;
                if self.sub2_reset && !in_reset {
                    self.sub2_reset_edge = true;
                }
                self.sub2_reset = in_reset;
            }
            _ => {}
        }
    }

    fn sound_read(&self, offset: u16) -> u8 {
        let idx = usize::from(offset & 0x3FF);
        if idx < 0x40 { self.wsg.read_reg(idx) } else { self.sound_ram[idx] }
    }

    fn sound_write(&mut self, offset: u16, val: u8) {
        let idx = usize::from(offset & 0x3FF);
        self.sound_ram[idx] = val;
        if idx < 0x40 {
            self.wsg.write_reg(idx, val);
        }
    }

    fn run_custom_io(&mut self) {
        // Chip 0: coins, P1, P2, buttons
        if !self.io[0].in_reset() {
            let in_ports = [self.input_coins, self.input_p1, self.input_p2, self.input_buttons];
            self.io[0].run(|port, _sel| in_ports[port & 3], |_port, _val| {});
        }
        // Chip 1: dipmux (DSW2 lo/hi), DSW1 lo, DSW1 hi, DSW0
        if !self.io[1].in_reset() {
            let dsw1 = self.dsw1;
            let dsw2 = self.dsw2;
            let dsw0 = self.input_dsw0;
            let mut sel = self.dipmux_sel;
            self.io[1].run(
                |port, cur_sel| match port {
                    0 => {
                        if (cur_sel & 1) != 0 {
                            (dsw2 >> 4) & 0x0F
                        } else {
                            dsw2 & 0x0F
                        }
                    }
                    1 => dsw1 & 0x0F,
                    2 => (dsw1 >> 4) & 0x0F,
                    _ => dsw0 & 0x0F,
                },
                |port, val| {
                    if port == 0 {
                        sel = val & 1;
                    }
                },
            );
            self.dipmux_sel = sel;
        }
    }
}

struct MainBus<'a> {
    shared: &'a mut MappyShared,
    sub_cpu: &'a mut M6809,
    sub2_cpu: &'a mut M6809,
    clear_main_irq: bool,
}

impl M6809Bus for MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match self.shared.variant {
            MappyVariant::SuperPac | MappyVariant::PacNPal | MappyVariant::Grobda => match addr {
                0x0000..=0x07FF => self.shared.videoram[usize::from(addr)],
                0x0800..=0x1FFF => self.shared.spriteram[usize::from(addr - 0x0800)],
                0x2000 => {
                    self.shared.flip_screen = true;
                    0xFF
                }
                0x4000..=0x43FF => self.shared.sound_read(addr - 0x4000),
                0x4800..=0x480F => self.shared.io[0].read(addr - 0x4800),
                0x4810..=0x481F => self.shared.io[1].read(addr - 0x4810),
                0xA000..=0xFFFF => {
                    self.shared.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
                }
                _ => 0xFF,
            },
            MappyVariant::Phozon => match addr {
                0x0000..=0x07FF => self.shared.videoram[usize::from(addr)],
                0x0800..=0x1FFF => self.shared.spriteram[usize::from(addr - 0x0800)],
                0x4000..=0x43FF => self.shared.sound_read(addr - 0x4000),
                0x4800..=0x480F => self.shared.io[0].read(addr - 0x4800),
                0x4810..=0x481F => self.shared.io[1].read(addr - 0x4810),
                0x8000..=0xFFFF => {
                    self.shared.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
                }
                _ => 0xFF,
            },
            MappyVariant::Mappy
            | MappyVariant::ToDruaga
            | MappyVariant::DigDug2
            | MappyVariant::Motos => match addr {
                0x0000..=0x0FFF => self.shared.videoram[usize::from(addr)],
                0x1000..=0x27FF => self.shared.spriteram[usize::from(addr - 0x1000)],
                0x4000..=0x43FF => self.shared.sound_read(addr - 0x4000),
                0x4800..=0x480F => self.shared.io[0].read(addr - 0x4800),
                0x4810..=0x481F => self.shared.io[1].read(addr - 0x4810),
                0x8000..=0xFFFF => {
                    self.shared.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
                }
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match self.shared.variant {
            MappyVariant::SuperPac | MappyVariant::PacNPal | MappyVariant::Grobda => match addr {
                0x0000..=0x07FF => self.shared.videoram[usize::from(addr)] = val,
                0x0800..=0x1FFF => self.shared.spriteram[usize::from(addr - 0x0800)] = val,
                0x2000 => self.shared.flip_screen = (val & 1) != 0,
                0x4000..=0x43FF => self.shared.sound_write(addr - 0x4000, val),
                0x4800..=0x480F => self.shared.io[0].write(addr - 0x4800, val),
                0x4810..=0x481F => self.shared.io[1].write(addr - 0x4810, val),
                0x5000..=0x500F => {
                    let bit = ((addr - 0x5000) >> 1) & 7;
                    let bit_val = (addr & 1) != 0;
                    if bit == 1 && !bit_val {
                        self.clear_main_irq = true;
                    }
                    let mut dummy = M6809::new();
                    self.shared.write_latch(addr - 0x5000, &mut dummy, self.sub_cpu, self.sub2_cpu);
                }
                _ => {}
            },
            MappyVariant::Phozon => match addr {
                0x0000..=0x07FF => self.shared.videoram[usize::from(addr)] = val,
                0x0800..=0x1FFF => self.shared.spriteram[usize::from(addr - 0x0800)] = val,
                0x4000..=0x43FF => self.shared.sound_write(addr - 0x4000, val),
                0x4800..=0x480F => self.shared.io[0].write(addr - 0x4800, val),
                0x4810..=0x481F => self.shared.io[1].write(addr - 0x4810, val),
                0x5000..=0x500F => {
                    let bit = ((addr - 0x5000) >> 1) & 7;
                    let bit_val = (addr & 1) != 0;
                    if bit == 1 && !bit_val {
                        self.clear_main_irq = true;
                    }
                    let mut dummy = M6809::new();
                    self.shared.write_latch(addr - 0x5000, &mut dummy, self.sub_cpu, self.sub2_cpu);
                }
                _ => {}
            },
            MappyVariant::Mappy
            | MappyVariant::ToDruaga
            | MappyVariant::DigDug2
            | MappyVariant::Motos => match addr {
                0x0000..=0x0FFF => self.shared.videoram[usize::from(addr)] = val,
                0x1000..=0x27FF => self.shared.spriteram[usize::from(addr - 0x1000)] = val,
                0x3800..=0x3FFF => self.shared.scroll = ((addr - 0x3800) >> 3) as u8,
                0x4000..=0x43FF => self.shared.sound_write(addr - 0x4000, val),
                0x4800..=0x480F => self.shared.io[0].write(addr - 0x4800, val),
                0x4810..=0x481F => self.shared.io[1].write(addr - 0x4810, val),
                0x5000..=0x500F => {
                    let bit = ((addr - 0x5000) >> 1) & 7;
                    let bit_val = (addr & 1) != 0;
                    if bit == 1 && !bit_val {
                        self.clear_main_irq = true;
                    }
                    let mut dummy = M6809::new();
                    self.shared.write_latch(addr - 0x5000, &mut dummy, self.sub_cpu, self.sub2_cpu);
                }
                _ => {}
            },
        }
    }
}

struct SubBus<'a> {
    shared: &'a mut MappyShared,
    main_cpu: &'a mut M6809,
    sub2_cpu: &'a mut M6809,
    clear_sub_irq: bool,
}

impl M6809Bus for SubBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x03FF => self.shared.sound_read(addr),
            0xE000..=0xFFFF => self.shared.sub_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x03FF => self.shared.sound_write(addr, val),
            0x2000..=0x200F if self.shared.variant != MappyVariant::Phozon => {
                let bit = ((addr - 0x2000) >> 1) & 7;
                let bit_val = (addr & 1) != 0;
                if bit == 0 && !bit_val {
                    self.clear_sub_irq = true;
                }
                let mut dummy = M6809::new();
                self.shared.write_latch(addr - 0x2000, self.main_cpu, &mut dummy, self.sub2_cpu);
            }
            _ => {}
        }
    }
}

struct Sub2Bus<'a> {
    shared: &'a mut MappyShared,
}

impl M6809Bus for Sub2Bus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x07FF => self.shared.videoram[usize::from(addr)],
            0x0800..=0x1FFF => self.shared.spriteram[usize::from(addr - 0x0800)],
            0x4000..=0x43FF => self.shared.sound_read(addr - 0x4000),
            0xA000..=0xA7FF => self.shared.sub2_ram[usize::from(addr - 0xA000)],
            0xE000..=0xFFFF => self.shared.sub2_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x07FF => self.shared.videoram[usize::from(addr)] = val,
            0x0800..=0x1FFF => self.shared.spriteram[usize::from(addr - 0x0800)] = val,
            0x4000..=0x43FF => self.shared.sound_write(addr - 0x4000, val),
            0xA000..=0xA7FF => self.shared.sub2_ram[usize::from(addr - 0xA000)] = val,
            _ => {}
        }
    }
}

/// Namco Mappy / Super Pac-Man / Tower of Druaga / Dig Dug II / Motos / Phozon / Grobda driver.
pub struct MappyDriver {
    desc: &'static RomSetDesc,
    main_cpu: M6809,
    sub_cpu: M6809,
    sub2_cpu: M6809,
    shared: MappyShared,
    tiles_decoded: Vec<u8>,   // N * 64 (8x8, 2bpp)
    sprites_decoded: Vec<u8>, // N * 256 (16x16) or N * 64 (8x8 Phozon)
    num_tiles: usize,
    num_sprites: usize,
    palette_rgb: [[u8; 4]; 32],
    tile_lut: [u8; 256], // 64 colors * 4 pens -> indirect color 0..31
    sprite_lut: Vec<u8>, // 256 or 1024 entries -> indirect color 0..31
    sprite_colors: usize,
    sprite_bpp: u8,
    rgba: Vec<u8>,
    sprite_buf: Vec<u8>, // indirect color buffer for SuperPac ghost-eye priority
    mixer: AudioMixer,
    wsg_buf: Vec<i16>,
    wsg_phase_accum: u64,
    audio_frame_accum: u64,
    cpu_speed_percent: u32,
}

impl MappyDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = MappyVariant::from_shortname(rom_set.desc.shortname);
        let main_rom = rom_set.region("maincpu").ok_or("missing maincpu region")?.to_vec();
        let sub_rom = rom_set.region("sub").ok_or("missing sub region")?.to_vec();
        let sub2_rom = rom_set.region("sub2").map(|r| r.to_vec()).unwrap_or_default();
        let mut tiles_rom = rom_set.region("tiles").ok_or("missing tiles region")?.to_vec();
        if variant.is_mappy_family() {
            for b in &mut tiles_rom {
                *b = !*b;
            }
        }
        let sprites_rom = rom_set.region("sprites").ok_or("missing sprites region")?.to_vec();
        let proms = rom_set.region("proms").ok_or("missing proms region")?;
        let sound_prom = rom_set.region("namco").ok_or("missing namco sound prom")?;

        let (palette_rgb, tile_lut, sprite_lut, sprite_colors, sprite_bpp) =
            decode_palettes(variant, proms);

        let (tiles_decoded, num_tiles) = decode_tiles_2bpp(&tiles_rom);
        let (sprites_decoded, num_sprites) = if variant == MappyVariant::Phozon {
            decode_sprites_8x8_2bpp(&sprites_rom)
        } else if variant.is_mappy_family() {
            decode_sprites_16x16_4bpp(&sprites_rom)
        } else {
            decode_sprites_16x16_2bpp(&sprites_rom)
        };

        let (io0_ty, io1_ty) = variant.io_types();
        let (dsw1, dsw2) = variant.default_dsw();
        let vram_len = if variant.is_mappy_family() { 0x1000 } else { 0x800 };

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: M6809::new(),
            sub_cpu: M6809::new(),
            sub2_cpu: M6809::new(),
            shared: MappyShared {
                variant,
                main_rom,
                sub_rom,
                sub2_rom,
                videoram: vec![0; vram_len],
                spriteram: vec![0; 0x1800],
                sub2_ram: vec![0; 0x800],
                sound_ram: [0; 0x400],
                wsg: NamcoWsg::new_15xx(sound_prom),
                io: [NamcoIoChip::new(io0_ty), NamcoIoChip::new(io1_ty)],
                dipmux_sel: 0,
                main_irq_mask: false,
                sub_irq_mask: false,
                sub2_irq_mask: false,
                sub_reset: true,
                sub2_reset: true,
                sub_reset_edge: false,
                sub2_reset_edge: false,
                flip_screen: false,
                scroll: 0,
                dsw1,
                dsw2,
                input_coins: 0x0F,
                input_p1: 0x0F,
                input_p2: 0x0F,
                input_buttons: 0x0F,
                input_dsw0: 0x0F,
            },
            tiles_decoded,
            sprites_decoded,
            num_tiles,
            num_sprites,
            palette_rgb,
            tile_lut,
            sprite_lut,
            sprite_colors,
            sprite_bpp,
            rgba: vec![0; SCREEN_W * SCREEN_H * 4],
            sprite_buf: vec![15; SCREEN_W * SCREEN_H],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            wsg_buf: Vec::with_capacity(512),
            wsg_phase_accum: 0,
            audio_frame_accum: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(50, 200),
        };
        drv.reset();
        Ok(drv)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut coins = 0x0Fu8;
        if p1.has(ArcadePad::COIN) {
            coins &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            coins &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            coins &= !0x08;
        }
        self.shared.input_coins = coins;

        let mut dir1 = 0x0Fu8;
        if p1.has(ArcadePad::UP) {
            dir1 &= !0x01;
        }
        if p1.has(ArcadePad::RIGHT) {
            dir1 &= !0x02;
        }
        if p1.has(ArcadePad::DOWN) {
            dir1 &= !0x04;
        }
        if p1.has(ArcadePad::LEFT) {
            dir1 &= !0x08;
        }
        self.shared.input_p1 = dir1;

        let mut dir2 = 0x0Fu8;
        if p2.has(ArcadePad::UP) {
            dir2 &= !0x01;
        }
        if p2.has(ArcadePad::RIGHT) {
            dir2 &= !0x02;
        }
        if p2.has(ArcadePad::DOWN) {
            dir2 &= !0x04;
        }
        if p2.has(ArcadePad::LEFT) {
            dir2 &= !0x08;
        }
        self.shared.input_p2 = dir2;

        let mut btns = 0x0Fu8;
        if p1.has(ArcadePad::BTN1) {
            btns &= !0x01;
        }
        if p2.has(ArcadePad::BTN1) {
            btns &= !0x02;
        }
        if p1.has(ArcadePad::START) {
            btns &= !0x04;
        }
        if p2.has(ArcadePad::START) {
            btns &= !0x08;
        }
        self.shared.input_buttons = btns;

        let mut dsw0 = 0x0Fu8;
        if self.shared.variant.has_btn2() {
            if p1.has(ArcadePad::BTN2) {
                dsw0 &= !0x01;
            }
            if p2.has(ArcadePad::BTN2) {
                dsw0 &= !0x02;
            }
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            dsw0 &= !0x08;
        }
        self.shared.input_dsw0 = dsw0;
    }

    fn render_video(&mut self) {
        let variant = self.shared.variant;
        let flip = if variant == MappyVariant::Phozon {
            (self.shared.spriteram[0x1F7F - 0x800] & 1) != 0
        } else {
            self.shared.flip_screen
        };
        let bg_trans_indirect: u8 = if variant == MappyVariant::Phozon { 15 } else { 31 };

        // 1. Background tilemap (all categories, opaque)
        self.draw_tilemap(flip, false, bg_trans_indirect);

        // 2. Sprites
        if variant.is_superpac_family() {
            self.sprite_buf.fill(15);
            self.draw_sprites_into_indirect(flip);
            for idx in 0..SCREEN_W * SCREEN_H {
                let ind = self.sprite_buf[idx];
                if ind != 15 {
                    let c = self.palette_rgb[usize::from(ind & 31)];
                    self.rgba[idx * 4..idx * 4 + 4].copy_from_slice(&c);
                }
            }
        } else if variant == MappyVariant::Phozon {
            self.draw_sprites_phozon(flip);
        } else {
            self.draw_sprites_mappy(flip);
        }

        // 3. High-priority tiles (category 1)
        self.draw_tilemap(flip, true, bg_trans_indirect);

        // 4. Super Pac-Man / Pac & Pal / Grobda super-priority sprite pens 0 & 1
        if variant.is_superpac_family() {
            for idx in 0..SCREEN_W * SCREEN_H {
                let ind = self.sprite_buf[idx];
                if ind == 0 || ind == 1 {
                    let c = self.palette_rgb[usize::from(ind)];
                    self.rgba[idx * 4..idx * 4 + 4].copy_from_slice(&c);
                }
            }
        }
    }

    fn draw_tilemap(&mut self, flip: bool, high_pri_only: bool, trans_indirect: u8) {
        let is_mappy = self.shared.variant.is_mappy_family();
        let is_phozon = self.shared.variant == MappyVariant::Phozon;
        let scroll = usize::from(self.shared.scroll);

        for sy in 0..SCREEN_H {
            let py = if flip { SCREEN_H - 1 - sy } else { sy };
            let dst_row = sy * SCREEN_W;
            for sx in 0..SCREEN_W {
                let px = if flip { SCREEN_W - 1 - sx } else { sx };
                let col = px >> 3;
                let tile_x = px & 7;

                let (tile_idx, tile_y) = if is_mappy {
                    let scrolled_y = if (2..34).contains(&col) { (py + scroll) % 480 } else { py };
                    let row = scrolled_y >> 3;
                    (mappy_tilemap_scan(col, row), scrolled_y & 7)
                } else {
                    let row = py >> 3;
                    (superpac_tilemap_scan(col, row), py & 7)
                };

                let attr_off = if is_mappy { tile_idx + 0x800 } else { tile_idx + 0x400 };
                let attr = self.shared.videoram[attr_off];
                let pri = (attr & 0x40) != 0;
                if high_pri_only && !pri {
                    continue;
                }

                let mut code = usize::from(self.shared.videoram[tile_idx]);
                if is_phozon {
                    code |= usize::from(attr & 0x80) << 1;
                }
                let tile_base = (code % self.num_tiles.max(1)) * 64;
                let pen = self.tiles_decoded[tile_base + tile_y * 8 + tile_x];
                let color = usize::from(attr & 0x3F);
                let indirect = self.tile_lut[(color << 2) | usize::from(pen & 3)];
                if high_pri_only && indirect == trans_indirect {
                    continue;
                }
                let rgb = self.palette_rgb[usize::from(indirect & 31)];
                let out = (dst_row + sx) * 4;
                self.rgba[out..out + 4].copy_from_slice(&rgb);
            }
        }
    }

    fn draw_sprites_into_indirect(&mut self, flip: bool) {
        let base = 0x780usize;
        let spr2 = base + 0x800;
        let spr3 = spr2 + 0x800;
        let bpp_shift = 2usize;

        for offs in (0..0x80).step_by(2) {
            if (self.shared.spriteram[spr3 + offs + 1] & 0x02) != 0 {
                continue;
            }
            let mut sprite = usize::from(self.shared.spriteram[base + offs]);
            let color = usize::from(self.shared.spriteram[base + offs + 1]) % self.sprite_colors;
            let sx = i32::from(self.shared.spriteram[spr2 + offs + 1])
                + 0x100 * i32::from(self.shared.spriteram[spr3 + offs + 1] & 1)
                - 40;
            let mut sy = 256 - i32::from(self.shared.spriteram[spr2 + offs]) + 1;
            let mut flipx = (self.shared.spriteram[spr3 + offs] & 0x01) != 0;
            let mut flipy = (self.shared.spriteram[spr3 + offs] & 0x02) != 0;
            let sizex = usize::from((self.shared.spriteram[spr3 + offs] & 0x04) >> 2);
            let sizey = usize::from((self.shared.spriteram[spr3 + offs] & 0x08) >> 3);

            sprite &= !sizex;
            sprite &= !(sizey << 1);
            sy -= 16 * sizey as i32;
            sy = (sy & 0xFF) - 32;

            if flip {
                flipx = !flipx;
                flipy = !flipy;
            }

            let gfx_offs = [[0usize, 1], [2, 3]];
            for ty in 0..=sizey {
                for tx in 0..=sizex {
                    let sub_y = ty ^ (sizey * usize::from(flipy));
                    let sub_x = tx ^ (sizex * usize::from(flipx));
                    let code = (sprite + gfx_offs[sub_y][sub_x]) % self.num_sprites.max(1);
                    let gx = sx + (tx as i32) * 16;
                    let gy = sy + (ty as i32) * 16;
                    let spr_off = code * 256;
                    for py in 0..16i32 {
                        let dy = gy + py;
                        if dy < 0 || dy >= SCREEN_H as i32 {
                            continue;
                        }
                        let src_y = if flipy { 15 - py } else { py } as usize;
                        let draw_y = if flip { SCREEN_H - 1 - dy as usize } else { dy as usize };
                        for px in 0..16i32 {
                            let dx = gx + px;
                            if dx < 0 || dx >= SCREEN_W as i32 {
                                continue;
                            }
                            let src_x = if flipx { 15 - px } else { px } as usize;
                            let pen = self.sprites_decoded[spr_off + src_y * 16 + src_x];
                            let ind = self.sprite_lut[(color << bpp_shift) | usize::from(pen)];
                            if ind != 15 {
                                let draw_x =
                                    if flip { SCREEN_W - 1 - dx as usize } else { dx as usize };
                                self.sprite_buf[draw_y * SCREEN_W + draw_x] = ind;
                            }
                        }
                    }
                }
            }
        }
    }

    fn draw_sprites_mappy(&mut self, flip: bool) {
        let base = 0x780usize;
        let spr2 = base + 0x800;
        let spr3 = spr2 + 0x800;
        let bpp_shift = usize::from(self.sprite_bpp);

        for offs in (0..0x80).step_by(2) {
            if (self.shared.spriteram[spr3 + offs + 1] & 0x02) != 0 {
                continue;
            }
            let mut sprite = usize::from(self.shared.spriteram[base + offs]);
            let color = usize::from(self.shared.spriteram[base + offs + 1]) % self.sprite_colors;
            let sx = i32::from(self.shared.spriteram[spr2 + offs + 1])
                + 0x100 * i32::from(self.shared.spriteram[spr3 + offs + 1] & 1)
                - 40;
            let mut sy = 256 - i32::from(self.shared.spriteram[spr2 + offs]) + 1;
            let mut flipx = (self.shared.spriteram[spr3 + offs] & 0x01) != 0;
            let mut flipy = (self.shared.spriteram[spr3 + offs] & 0x02) != 0;
            let sizex = usize::from((self.shared.spriteram[spr3 + offs] & 0x04) >> 2);
            let sizey = usize::from((self.shared.spriteram[spr3 + offs] & 0x08) >> 3);

            sprite &= !sizex;
            sprite &= !(sizey << 1);
            sy -= 16 * sizey as i32;
            sy = (sy & 0xFF) - 32;

            if flip {
                flipx = !flipx;
                flipy = !flipy;
            }

            let gfx_offs = [[0usize, 1], [2, 3]];
            for ty in 0..=sizey {
                for tx in 0..=sizex {
                    let sub_y = ty ^ (sizey * usize::from(flipy));
                    let sub_x = tx ^ (sizex * usize::from(flipx));
                    let code = (sprite + gfx_offs[sub_y][sub_x]) % self.num_sprites.max(1);
                    let gx = sx + (tx as i32) * 16;
                    let gy = sy + (ty as i32) * 16;
                    let spr_off = code * 256;
                    for py in 0..16i32 {
                        let dy = gy + py;
                        if dy < 0 || dy >= SCREEN_H as i32 {
                            continue;
                        }
                        let src_y = if flipy { 15 - py } else { py } as usize;
                        let draw_y = if flip { SCREEN_H - 1 - dy as usize } else { dy as usize };
                        for px in 0..16i32 {
                            let dx = gx + px;
                            if dx < 0 || dx >= SCREEN_W as i32 {
                                continue;
                            }
                            let src_x = if flipx { 15 - px } else { px } as usize;
                            let pen = self.sprites_decoded[spr_off + src_y * 16 + src_x];
                            let ind = self.sprite_lut[(color << bpp_shift) | usize::from(pen)];
                            if ind != 15 {
                                let draw_x =
                                    if flip { SCREEN_W - 1 - dx as usize } else { dx as usize };
                                let out = (draw_y * SCREEN_W + draw_x) * 4;
                                self.rgba[out..out + 4]
                                    .copy_from_slice(&self.palette_rgb[usize::from(ind & 31)]);
                            }
                        }
                    }
                }
            }
        }
    }

    fn draw_sprites_phozon(&mut self, flip: bool) {
        let base = 0x780usize;
        let spr2 = base + 0x800;
        let spr3 = spr2 + 0x800;
        let size_lut = [1usize, 0, 3, 0];
        let gfx_offs = [[0usize, 1, 4, 5], [2, 3, 6, 7], [8, 9, 12, 13], [10, 11, 14, 15]];

        for offs in (0..0x80).step_by(2) {
            if (self.shared.spriteram[spr3 + offs + 1] & 0x02) != 0 {
                continue;
            }
            let sprite = (usize::from(self.shared.spriteram[base + offs]) << 2)
                | usize::from((self.shared.spriteram[spr3 + offs] & 0xC0) >> 6);
            let color = usize::from(self.shared.spriteram[base + offs + 1] & 0x3F);
            let sx = i32::from(self.shared.spriteram[spr2 + offs + 1])
                + 0x100 * i32::from(self.shared.spriteram[spr3 + offs + 1] & 1)
                - 69;
            let mut sy = 256 - i32::from(self.shared.spriteram[spr2 + offs]);
            let mut flipx = (self.shared.spriteram[spr3 + offs] & 0x01) != 0;
            let mut flipy = (self.shared.spriteram[spr3 + offs] & 0x02) != 0;
            let sizex = size_lut[usize::from((self.shared.spriteram[spr3 + offs] & 0x0C) >> 2)];
            let sizey = size_lut[usize::from((self.shared.spriteram[spr3 + offs] & 0x30) >> 4)];

            sy -= 8 * sizey as i32;
            sy = (sy & 0xFF) - 32;
            if flip {
                flipx = !flipx;
                flipy = !flipy;
            }

            for ty in 0..=sizey {
                for tx in 0..=sizex {
                    let sub_y = ty ^ (sizey * usize::from(flipy));
                    let sub_x = tx ^ (sizex * usize::from(flipx));
                    let code = (sprite + gfx_offs[sub_y][sub_x]) % self.num_sprites.max(1);
                    let gx = sx + (tx as i32) * 8;
                    let gy = sy + (ty as i32) * 8;
                    let spr_off = code * 64;
                    for py in 0..8i32 {
                        let dy = gy + py;
                        if dy < 0 || dy >= SCREEN_H as i32 {
                            continue;
                        }
                        let src_y = if flipy { 7 - py } else { py } as usize;
                        let draw_y = if flip { SCREEN_H - 1 - dy as usize } else { dy as usize };
                        for px in 0..8i32 {
                            let dx = gx + px;
                            if dx < 0 || dx >= SCREEN_W as i32 {
                                continue;
                            }
                            let src_x = if flipx { 7 - px } else { px } as usize;
                            let pen = self.sprites_decoded[spr_off + src_y * 8 + src_x];
                            let ind = self.sprite_lut[(color << 2) | usize::from(pen & 3)];
                            if ind != 31 {
                                let draw_x =
                                    if flip { SCREEN_W - 1 - dx as usize } else { dx as usize };
                                let out = (draw_y * SCREEN_W + draw_x) * 4;
                                self.rgba[out..out + 4]
                                    .copy_from_slice(&self.palette_rgb[usize::from(ind & 31)]);
                            }
                        }
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for MappyDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let cpus =
            if self.shared.variant == MappyVariant::Phozon { "3x MC6809E" } else { "2x MC6809E" };
        format!("Namco {:?} ({cpus} 1.536 MHz + Namco 15XX WSG)", self.shared.variant)
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let scale = u64::from(self.cpu_speed_percent);
        let slice_cycles = ((u64::from(CYCLES_PER_SLICE) * scale) / 100).max(16) as u32;

        // Native 24 kHz WSG sample count for this frame
        self.wsg_phase_accum += WSG_RATE_HZ * REFRESH_HZ_DEN;
        let wsg_samples_frame = (self.wsg_phase_accum / REFRESH_HZ_NUM) as usize;
        self.wsg_phase_accum %= REFRESH_HZ_NUM;

        self.wsg_buf.clear();
        let mut wsg_done = 0usize;

        for slice in 0..SLICES_PER_FRAME {
            // Handle pending CPU reset edges from mainlatch
            if self.shared.sub_reset_edge {
                self.shared.sub_reset_edge = false;
                let mut bus = SubBus {
                    shared: &mut self.shared,
                    main_cpu: &mut self.main_cpu,
                    sub2_cpu: &mut self.sub2_cpu,
                    clear_sub_irq: false,
                };
                self.sub_cpu.reset(&mut bus);
            }
            if self.shared.sub2_reset_edge {
                self.shared.sub2_reset_edge = false;
                let mut bus = Sub2Bus { shared: &mut self.shared };
                self.sub2_cpu.reset(&mut bus);
            }

            // VBlank IRQ at slice 56 (matching ~224/264 active display)
            if slice == 56 {
                if self.shared.main_irq_mask {
                    self.main_cpu.set_irq(true);
                }
                if self.shared.sub_irq_mask && !self.shared.sub_reset {
                    self.sub_cpu.set_irq(true);
                }
                if self.shared.variant == MappyVariant::Phozon
                    && self.shared.sub2_irq_mask
                    && !self.shared.sub2_reset
                {
                    self.sub2_cpu.set_irq(true);
                }
            }
            // Custom I/O chips process commands ~50 us after VBlank start
            if slice == 57 {
                self.shared.run_custom_io();
            }

            if slice == 56 || slice == 57 {
                // Fine-grained lockstep around VBlank so main CPU latch writes
                // (e.g. Phozon clearing sub/sub2 IRQ masks in its VBlank ISR)
                // happen at the right cycle relative to sub/sub2 IRQ entry.
                let is_phozon = self.shared.variant == MappyVariant::Phozon;
                let mut ran_main = 0u32;
                let mut ran_sub = 0u32;
                let mut ran_sub2 = 0u32;
                loop {
                    let sub_active = !self.shared.sub_reset && ran_sub < slice_cycles;
                    let sub2_active =
                        is_phozon && !self.shared.sub2_reset && ran_sub2 < slice_cycles;
                    let main_active = ran_main < slice_cycles;
                    if !main_active && !sub_active && !sub2_active {
                        break;
                    }
                    let c_main = if main_active { ran_main } else { u32::MAX };
                    let c_sub = if sub_active { ran_sub } else { u32::MAX };
                    let c_sub2 = if sub2_active { ran_sub2 } else { u32::MAX };
                    if c_main <= c_sub && c_main <= c_sub2 {
                        let mut bus = MainBus {
                            shared: &mut self.shared,
                            sub_cpu: &mut self.sub_cpu,
                            sub2_cpu: &mut self.sub2_cpu,
                            clear_main_irq: false,
                        };
                        ran_main += self.main_cpu.step(&mut bus);
                        if bus.clear_main_irq {
                            self.main_cpu.set_irq(false);
                        }
                    } else if c_sub <= c_sub2 {
                        if self.shared.sub_reset_edge {
                            self.shared.sub_reset_edge = false;
                            let mut bus = SubBus {
                                shared: &mut self.shared,
                                main_cpu: &mut self.main_cpu,
                                sub2_cpu: &mut self.sub2_cpu,
                                clear_sub_irq: false,
                            };
                            self.sub_cpu.reset(&mut bus);
                        }
                        let mut bus = SubBus {
                            shared: &mut self.shared,
                            main_cpu: &mut self.main_cpu,
                            sub2_cpu: &mut self.sub2_cpu,
                            clear_sub_irq: false,
                        };
                        ran_sub += self.sub_cpu.step(&mut bus);
                        if bus.clear_sub_irq {
                            self.sub_cpu.set_irq(false);
                        }
                    } else {
                        if self.shared.sub2_reset_edge {
                            self.shared.sub2_reset_edge = false;
                            let mut bus = Sub2Bus { shared: &mut self.shared };
                            self.sub2_cpu.reset(&mut bus);
                        }
                        let mut bus = Sub2Bus { shared: &mut self.shared };
                        ran_sub2 += self.sub2_cpu.step(&mut bus);
                    }
                }
            } else {
                // Step main 6809
                {
                    let mut bus = MainBus {
                        shared: &mut self.shared,
                        sub_cpu: &mut self.sub_cpu,
                        sub2_cpu: &mut self.sub2_cpu,
                        clear_main_irq: false,
                    };
                    let mut ran = 0u32;
                    while ran < slice_cycles {
                        ran += self.main_cpu.step(&mut bus);
                        if bus.clear_main_irq {
                            self.main_cpu.set_irq(false);
                            bus.clear_main_irq = false;
                        }
                    }
                }

                // Handle pending sub CPU reset edge before stepping it
                if self.shared.sub_reset_edge {
                    self.shared.sub_reset_edge = false;
                    let mut bus = SubBus {
                        shared: &mut self.shared,
                        main_cpu: &mut self.main_cpu,
                        sub2_cpu: &mut self.sub2_cpu,
                        clear_sub_irq: false,
                    };
                    self.sub_cpu.reset(&mut bus);
                }

                // Step sub/sound 6809 if not held in reset
                if !self.shared.sub_reset {
                    let mut bus = SubBus {
                        shared: &mut self.shared,
                        main_cpu: &mut self.main_cpu,
                        sub2_cpu: &mut self.sub2_cpu,
                        clear_sub_irq: false,
                    };
                    let mut ran = 0u32;
                    while ran < slice_cycles {
                        ran += self.sub_cpu.step(&mut bus);
                        if bus.clear_sub_irq {
                            self.sub_cpu.set_irq(false);
                            bus.clear_sub_irq = false;
                        }
                    }
                }

                // Handle pending sub2 CPU reset edge before stepping it
                if self.shared.sub2_reset_edge {
                    self.shared.sub2_reset_edge = false;
                    let mut bus = Sub2Bus { shared: &mut self.shared };
                    self.sub2_cpu.reset(&mut bus);
                }

                // Step sub2 6809 on Phozon
                if self.shared.variant == MappyVariant::Phozon && !self.shared.sub2_reset {
                    let mut bus = Sub2Bus { shared: &mut self.shared };
                    let mut ran = 0u32;
                    while ran < slice_cycles {
                        ran += self.sub2_cpu.step(&mut bus);
                    }
                }
            }

            // Advance Namco 15XX WSG at its true native 24 kHz rate per slice
            let target = ((slice + 1) * wsg_samples_frame) / SLICES_PER_FRAME;
            while wsg_done < target {
                let raw = self.shared.wsg.tick_mono();
                if render_audio {
                    let s = (raw * 28).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
                    self.wsg_buf.push(s);
                }
                wsg_done += 1;
            }
        }

        if render_video {
            self.render_video();
        }

        // Exact frame output sample count at 44,100 Hz
        self.audio_frame_accum += u64::from(DEFAULT_SAMPLE_RATE) * REFRESH_HZ_DEN;
        let out_frames = (self.audio_frame_accum / REFRESH_HZ_NUM) as usize;
        self.audio_frame_accum %= REFRESH_HZ_NUM;

        if render_audio {
            self.mixer.begin_frame(out_frames);
            self.mixer.mix_resampled_mono(&self.wsg_buf, route(1.0, NAMCO_15XX));
            self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.shared.videoram.fill(0);
        self.shared.spriteram.fill(0);
        self.shared.sub2_ram.fill(0);
        self.shared.sound_ram.fill(0);
        self.shared.wsg.reset(false);
        self.shared.io[0].reset();
        self.shared.io[1].reset();
        self.shared.dipmux_sel = 0;
        self.shared.main_irq_mask = false;
        self.shared.sub_irq_mask = false;
        self.shared.sub2_irq_mask = false;
        self.shared.sub_reset = true;
        self.shared.sub2_reset = true;
        self.shared.sub_reset_edge = false;
        self.shared.sub2_reset_edge = false;
        self.shared.flip_screen = false;
        self.shared.scroll = 0;
        self.mixer.reset();
        self.wsg_phase_accum = 0;
        self.audio_frame_accum = 0;

        {
            let mut bus = MainBus {
                shared: &mut self.shared,
                sub_cpu: &mut self.sub_cpu,
                sub2_cpu: &mut self.sub2_cpu,
                clear_main_irq: false,
            };
            self.main_cpu.reset(&mut bus);
        }
        {
            let mut bus = SubBus {
                shared: &mut self.shared,
                main_cpu: &mut self.main_cpu,
                sub2_cpu: &mut self.sub2_cpu,
                clear_sub_irq: false,
            };
            self.sub_cpu.reset(&mut bus);
        }
        if self.shared.variant == MappyVariant::Phozon {
            let mut bus = Sub2Bus { shared: &mut self.shared };
            self.sub2_cpu.reset(&mut bus);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.rgba }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(50, 200);
    }

    fn fast_boot_frames(&self) -> usize {
        if self.shared.variant == MappyVariant::Mappy { 780 } else { 120 }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MPPY", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.sub2_cpu.state(io);
            self.shared.videoram.state(io);
            self.shared.spriteram.state(io);
            self.shared.sub2_ram.state(io);
            self.shared.sound_ram.state(io);
            self.shared.wsg.state(io);
            self.shared.io[0].state(io);
            self.shared.io[1].state(io);
            self.shared.dipmux_sel.state(io);
            self.shared.main_irq_mask.state(io);
            self.shared.sub_irq_mask.state(io);
            self.shared.sub2_irq_mask.state(io);
            self.shared.sub_reset.state(io);
            self.shared.sub2_reset.state(io);
            self.shared.sub_reset_edge.state(io);
            self.shared.sub2_reset_edge.state(io);
            self.shared.flip_screen.state(io);
            self.shared.scroll.state(io);
            self.wsg_phase_accum.state(io);
            self.audio_frame_accum.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.spriteram)
    }
}

/// Constructs a Namco Mappy / Super Pac-Man family board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(MappyDriver::new(rom_set, config)?))
}

fn superpac_tilemap_scan(col: usize, row: usize) -> usize {
    let r = row + 2;
    let c = col.wrapping_sub(2);
    if (c & 0x20) != 0 { r + ((c & 0x1F) << 5) } else { c + (r << 5) }
}

fn mappy_tilemap_scan(col: usize, row: usize) -> usize {
    let c = col.wrapping_sub(2);
    if (c & 0x20) != 0 {
        if (row & 0x20) != 0 {
            0x7FF
        } else {
            ((row + 2) & 0x0F) + (row & 0x10) + ((c & 3) << 5) + 0x780
        }
    } else {
        c + (row << 5)
    }
}

fn decode_palettes(
    variant: MappyVariant,
    proms: &[u8],
) -> ([[u8; 4]; 32], [u8; 256], Vec<u8>, usize, u8) {
    let mut palette_rgb = [[0u8; 4]; 32];
    let mut tile_lut = [0u8; 256];

    if variant == MappyVariant::Phozon {
        for (i, slot) in palette_rgb.iter_mut().enumerate() {
            let r = proms.get(i).copied().unwrap_or(0);
            let g = proms.get(i | 0x100).copied().unwrap_or(0);
            let b = proms.get(i | 0x200).copied().unwrap_or(0);
            *slot = namco_rgb444_prom(r, g, b);
        }
        for (i, slot) in tile_lut.iter_mut().enumerate() {
            *slot = proms.get(0x300 + i).copied().unwrap_or(0) & 0x0F;
        }
        let mut sprite_lut = vec![0u8; 256];
        for (i, slot) in sprite_lut.iter_mut().enumerate() {
            *slot = (proms.get(0x400 + i).copied().unwrap_or(0) & 0x0F) + 0x10;
        }
        return (palette_rgb, tile_lut, sprite_lut, 64, 2);
    }

    for (i, slot) in palette_rgb.iter_mut().enumerate() {
        *slot = namco_rgb332_prom(proms.get(i).copied().unwrap_or(0));
    }

    let invert_tile = variant.is_superpac_family();
    for (i, slot) in tile_lut.iter_mut().enumerate() {
        let entry = proms.get(32 + i).copied().unwrap_or(0) & 0x0F;
        *slot = if invert_tile { (entry ^ 15) + 0x10 } else { entry + 0x10 };
    }

    let (sprite_entries, sprite_colors, sprite_bpp) = match variant {
        MappyVariant::ToDruaga => (1024usize, 64usize, 4u8),
        MappyVariant::Mappy | MappyVariant::DigDug2 | MappyVariant::Motos => (256, 16, 4),
        _ => (256, 64, 2),
    };
    let mut sprite_lut = vec![0u8; sprite_entries];
    for (i, slot) in sprite_lut.iter_mut().enumerate() {
        *slot = proms.get(32 + 256 + i).copied().unwrap_or(0) & 0x0F;
    }
    (palette_rgb, tile_lut, sprite_lut, sprite_colors, sprite_bpp)
}

fn decode_tiles_2bpp(rom: &[u8]) -> (Vec<u8>, usize) {
    let count = (rom.len() / 16).max(1);
    let mut out = vec![0u8; count * 64];
    for t in 0..count {
        let src = t * 16;
        let dst = t * 64;
        for y in 0..8 {
            for x in 0..8 {
                let byte = rom.get(src + y + if x < 4 { 8 } else { 0 }).copied().unwrap_or(0);
                let shift = 3 - (x & 3);
                let p0 = (byte >> (4 + shift)) & 1;
                let p1 = (byte >> shift) & 1;
                out[dst + y * 8 + x] = (p0 << 1) | p1;
            }
        }
    }
    (out, count)
}

fn decode_sprites_8x8_2bpp(rom: &[u8]) -> (Vec<u8>, usize) {
    let count = (rom.len() / 16).max(1);
    let mut out = vec![0u8; count * 64];
    for s in 0..count {
        let src = s * 16;
        let dst = s * 64;
        for y in 0..8 {
            for x in 0..8 {
                let byte = rom.get(src + y + (x >> 2) * 8).copied().unwrap_or(0);
                let shift = 3 - (x & 3);
                let p0 = (byte >> (4 + shift)) & 1;
                let p1 = (byte >> shift) & 1;
                out[dst + y * 8 + x] = (p0 << 1) | p1;
            }
        }
    }
    (out, count)
}

fn decode_sprites_16x16_2bpp(rom: &[u8]) -> (Vec<u8>, usize) {
    let count = (rom.len() / 64).max(1);
    let mut out = vec![0u8; count * 256];
    for s in 0..count {
        let src = s * 64;
        let dst = s * 256;
        for y in 0..16 {
            let y_off = if y >= 8 { 32 } else { 0 } + (y & 7);
            for x in 0..16 {
                let byte = rom.get(src + y_off + (x >> 2) * 8).copied().unwrap_or(0);
                let shift = 3 - (x & 3);
                let p0 = (byte >> (4 + shift)) & 1;
                let p1 = (byte >> shift) & 1;
                out[dst + y * 16 + x] = (p0 << 1) | p1;
            }
        }
    }
    (out, count)
}

fn decode_sprites_16x16_4bpp(rom: &[u8]) -> (Vec<u8>, usize) {
    let count = (rom.len() / 128).max(1);
    let mut out = vec![0u8; count * 256];
    for s in 0..count {
        let src = s * 128;
        let dst = s * 256;
        for y in 0..16 {
            let y_off = if y >= 8 { 64 } else { 0 } + (y & 7) * 2;
            for x in 0..16 {
                let off = src + y_off + (x >> 2) * 16;
                let b0 = rom.get(off).copied().unwrap_or(0);
                let b1 = rom.get(off + 1).copied().unwrap_or(0);
                let shift = 3 - (x & 3);
                let p0 = (b0 >> (4 + shift)) & 1;
                let p1 = (b0 >> shift) & 1;
                let p2 = (b1 >> (4 + shift)) & 1;
                let p3 = (b1 >> shift) & 1;
                out[dst + y * 16 + x] = (p0 << 3) | (p1 << 2) | (p2 << 1) | p3;
            }
        }
    }
    (out, count)
}
