//! Data East / Wood Place / Cream The Deep and Run Deep (`deco_thedeep`)
//! arcade board family driver.
//!
//! Hardware (PCB `DE-0298-1`):
//! - Main CPU: Zilog Z80 @ 6 MHz (`12 MHz / 2`) with 4-bank 16 KiB ROM switching
//! - Protection/Coin MCU: Intel i8751 (`C8751H-88`) @ 8 MHz (`forge-mcs51`)
//! - Sound CPU: Rockwell 65C02 (`R65C02`) @ 1.5 MHz (`12 MHz / 8`)
//! - Sound Chip: Yamaha YM2203C @ 3.0 MHz (`12 MHz / 4`)
//! - Video: [`DecoBac06`] 16x16 4bpp scrolling background (`thedeep_kludge = true`,
//!   column scroll), [`DecoMxc06`] 16x16 4bpp sprite generator, fixed 32x32 8x8 2bpp
//!   text layer, and 512-entry PROM palette (`256x248`, `Rotate270` @ 60 Hz).
//!
//! Covers 2 ROM sets (1 parent, 1 clone) derived from audited MAME `mame0289`
//! (`src/mame/dataeast/thedeep.cpp`, `decbac06.h`, `BSD-3-Clause`):
//! - `thedeep` (The Deep, Japan 1987)
//! - `rundeep` (Run Deep, 1988)

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{DOUBLE, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Palette};
use forge_6502::{Bus as Bus6502, Cpu as Cpu6502, Variant as Cpu6502Variant};
use forge_mcs51::{Bus as Mcs51Bus, Cpu as Mcs51Cpu, Model as Mcs51Model};
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::dataeast::shared::{DecoBac06, DecoMxc06, DecoScreen, DecodedGfx, DrawFlags};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "deco_thedeep";

/// Static driver factory for the Data East The Deep / Run Deep family.
pub const FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Data East The Deep / Run Deep (Z80 + i8751 + BAC06 + MXC06)",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 248;
const Y_CLIP_TOP: i32 = 0;
const REFRESH_HZ: f64 = 60.0;
const REFRESH_HZ_INT: u64 = 60;

const Z80_HZ: u64 = 6_000_000; // 12 MHz / 2
const MCU_OSC_HZ: u64 = 8_000_000; // 8 MHz (/12 machine cycles)
const AUDIO_HZ: u64 = 1_500_000; // 12 MHz / 8
const YM2203_HZ: u64 = 3_000_000; // 12 MHz / 4

const SCANLINES_PER_FRAME: u32 = 248;
const SUB_SLICES_PER_LINE: u32 = 4;
const TOTAL_SLICES: u32 = SCANLINES_PER_FRAME * SUB_SLICES_PER_LINE;

const THEDEEP_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

// ============================================================================
// ROM Set Manifests (2 sets)
// ============================================================================

static THEDEEP_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "dp-10.rom",
        size: 0x08000,
        crc32: 0x7480_b7a5,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dp-09.rom",
        size: 0x10000,
        crc32: 0xc630_aece,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static RUNDEEP_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "3",
        size: 0x08000,
        crc32: 0xc9c9_e194,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9",
        size: 0x10000,
        crc32: 0x931f_4e67,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static THEDEEP_AUDIO: &[RomEntry] = &[RomEntry {
    name: "dp-12.rom",
    size: 0x08000,
    crc32: 0xc4e8_48c4,
    offset: 0x08000,
    flags: RomFlags::NONE,
}];

static THEDEEP_MCU: &[RomEntry] = &[RomEntry {
    name: "dp-14",
    size: 0x01000,
    crc32: 0x0b88_6dad,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static THEDEEP_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "dp-08.rom",
        size: 0x10000,
        crc32: 0xc562_4f6b,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dp-07.rom",
        size: 0x10000,
        crc32: 0xc767_68c1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dp-06.rom",
        size: 0x10000,
        crc32: 0x98ad_ea78,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dp-05.rom",
        size: 0x10000,
        crc32: 0x76ea_7dd1,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static THEDEEP_BG: &[RomEntry] = &[
    RomEntry {
        name: "dp-03.rom",
        size: 0x10000,
        crc32: 0x6bf5_d819,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dp-01.rom",
        size: 0x10000,
        crc32: 0xe56b_e2fe,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dp-04.rom",
        size: 0x10000,
        crc32: 0x4db0_2c3c,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dp-02.rom",
        size: 0x10000,
        crc32: 0x1add_423b,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static THEDEEP_TEXT: &[RomEntry] = &[RomEntry {
    name: "dp-11.rom",
    size: 0x04000,
    crc32: 0x196e_23d1,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static RUNDEEP_TEXT: &[RomEntry] = &[RomEntry {
    name: "11",
    size: 0x04000,
    crc32: 0x5d29_e4b9,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static THEDEEP_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "fi-1",
        size: 0x0200,
        crc32: 0xf31e_fe09,
        offset: 0x000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-2",
        size: 0x0200,
        crc32: 0xf305_c8d5,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-3",
        size: 0x0200,
        crc32: 0xf61a_9686,
        offset: 0x400,
        flags: RomFlags::NONE,
    },
];

static THEDEEP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0xFF, entries: THEDEEP_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: THEDEEP_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x01000, fill_byte: 0xFF, entries: THEDEEP_MCU },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: THEDEEP_SPRITES,
    },
    RomRegionDesc { name: "bg_gfx", total_size: 0x40000, fill_byte: 0x00, entries: THEDEEP_BG },
    RomRegionDesc { name: "text", total_size: 0x04000, fill_byte: 0x00, entries: THEDEEP_TEXT },
    RomRegionDesc { name: "proms", total_size: 0x00600, fill_byte: 0x00, entries: THEDEEP_PROMS },
];

static RUNDEEP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0xFF, entries: RUNDEEP_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: THEDEEP_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x01000, fill_byte: 0xFF, entries: THEDEEP_MCU },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: THEDEEP_SPRITES,
    },
    RomRegionDesc { name: "bg_gfx", total_size: 0x40000, fill_byte: 0x00, entries: THEDEEP_BG },
    RomRegionDesc { name: "text", total_size: 0x04000, fill_byte: 0x00, entries: RUNDEEP_TEXT },
    RomRegionDesc { name: "proms", total_size: 0x00600, fill_byte: 0x00, entries: THEDEEP_PROMS },
];

static THEDEEP_DESC: RomSetDesc = RomSetDesc {
    shortname: "thedeep",
    parent: None,
    bios: None,
    description: "The Deep (Japan)",
    year: "1987",
    manufacturer: "Wood Place",
    driver_id: DRIVER_ID,
    screen: THEDEEP_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: THEDEEP_REGIONS,
};

static RUNDEEP_DESC: RomSetDesc = RomSetDesc {
    shortname: "rundeep",
    parent: Some("thedeep"),
    bios: None,
    description: "Run Deep",
    year: "1988",
    manufacturer: "Cream",
    driver_id: DRIVER_ID,
    screen: THEDEEP_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: RUNDEEP_REGIONS,
};

/// All ROM set descriptors belonging to the Data East The Deep / Run Deep family.
pub static ROM_SETS: &[&RomSetDesc] = &[&THEDEEP_DESC, &RUNDEEP_DESC];

// ============================================================================
// Helpers
// ============================================================================

#[inline]
const fn pal4bit(v: u8) -> u8 {
    let c = v & 0x0F;
    (c << 4) | c
}

fn read_pad_with_stick(input: &FrameInput, player: usize) -> u16 {
    let mut bits = input.pads[player].0;
    let lx = input.axes[player][0];
    let ly = input.axes[player][1];
    const DEADZONE: i16 = 8_192;
    if lx < -DEADZONE {
        bits |= ArcadePad::LEFT;
    } else if lx > DEADZONE {
        bits |= ArcadePad::RIGHT;
    }
    if ly > DEADZONE {
        bits |= ArcadePad::UP;
    } else if ly < -DEADZONE {
        bits |= ArcadePad::DOWN;
    }
    bits
}

fn decode_thedeep_text(rom: &[u8]) -> DecodedGfx {
    let half = rom.len() / 2;
    let count = half / 8;
    let mut pixels = vec![0u8; count * 64];
    for tile in 0..count {
        let base = tile * 8;
        let dst_tile = tile * 64;
        for y in 0..8 {
            let b_left = rom[half + base + y];
            let b_right = rom[base + y];
            let row = dst_tile + y * 8;
            for x in 0..4 {
                let hi = (b_left >> (7 - x)) & 1;
                let lo = (b_left >> (3 - x)) & 1;
                pixels[row + x] = (hi << 1) | lo;

                let rhi = (b_right >> (7 - x)) & 1;
                let rlo = (b_right >> (3 - x)) & 1;
                pixels[row + 4 + x] = (rhi << 1) | rlo;
            }
        }
    }
    DecodedGfx { width: 8, height: 8, count, pixels }
}

fn decode_thedeep_16x16(rom: &[u8]) -> DecodedGfx {
    let q = (rom.len() * 8) / 4;
    let planes = [0, q, 2 * q, 3 * q];
    let xoff = [
        16 * 8,
        16 * 8 + 1,
        16 * 8 + 2,
        16 * 8 + 3,
        16 * 8 + 4,
        16 * 8 + 5,
        16 * 8 + 6,
        16 * 8 + 7,
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        7,
    ];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    DecodedGfx::decode_layout(rom, 16, 16, &planes, &xoff, &yoff, 256)
}

fn init_thedeep_palettes(proms: &[u8]) -> (Palette, Palette) {
    let mut palette = Palette::new(512);
    let mut spr_palette = Palette::new(256);
    if proms.len() >= 0x600 {
        for i in 0..512 {
            let r = pal4bit(proms[0x400 + i] & 0x0F);
            let g = pal4bit((proms[0x400 + i] >> 4) & 0x0F);
            let b = pal4bit(proms[0x200 + i] & 0x0F);
            palette.set_rgb(i, r, g, b);
            if (0x080..0x100).contains(&i) {
                let s = i - 0x080;
                // Mirror the 8 sprite color banks across 0..16 so DecoMxc06 wraps mod 8.
                spr_palette.set_rgb(s, r, g, b);
                spr_palette.set_rgb(s + 128, r, g, b);
            }
        }
    }
    (palette, spr_palette)
}

#[inline]
fn bac_ctrlreg8_w(bac: &mut DecoBac06, off: usize, data: u8) {
    bac.ctrlreg_w(off >> 1, u16::from(data), 0x00FF);
}

#[inline]
fn bac_scrollreg8_w(bac: &mut DecoBac06, off: usize, data: u8) {
    let shift = if off < 4 { (off & 1) << 3 } else { 0 };
    bac.scrollreg_w(off >> 1, u16::from(data) << shift, 0xFF << shift);
}

#[inline]
fn bac_vram8_r(bac: &DecoBac06, off: usize) -> u8 {
    let shift = (off & 1) << 3;
    (bac.vram_r(off >> 1) >> shift) as u8
}

#[inline]
fn bac_vram8_w(bac: &mut DecoBac06, off: usize, data: u8) {
    let shift = (off & 1) << 3;
    bac.vram_w(off >> 1, u16::from(data) << shift, 0xFF << shift);
}

#[inline]
fn bac_colscroll8_r(bac: &DecoBac06, off: usize) -> u8 {
    let shift = (off & 1) << 3;
    (bac.colscroll_r(off >> 1) >> shift) as u8
}

#[inline]
fn bac_colscroll8_w(bac: &mut DecoBac06, off: usize, data: u8) {
    let shift = (off & 1) << 3;
    bac.colscroll_w(off >> 1, u16::from(data) << shift, 0xFF << shift);
}

// ============================================================================
// Board State & Buses
// ============================================================================

struct ThedeepState {
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    text_gfx: DecodedGfx,
    bg_gfx: DecodedGfx,
    spr_gfx: DecodedGfx,
    palette: Palette,
    spr_palette: Palette,

    // Main Z80 RAM & video state.
    main_ram: Vec<u8>,  // 0xC000..=0xDFFF (8 KiB)
    high_ram: Vec<u8>,  // 0xF840..=0xFFFF (0x7C0 bytes)
    spriteram: Vec<u8>, // 0xE400..=0xE7FF (0x400 bytes)
    spriteram16: Vec<u16>,
    textram: Vec<u8>, // 0xE800..=0xEFFF (0x800 bytes)
    tilegen: DecoBac06,
    spritegen: DecoMxc06,
    flip_screen: bool,
    mainbank: u8,
    frame_number: u64,

    // Z80 & i8751 protection MCU communication.
    nmi_enable: u8,
    z80_irq: bool,
    maincpu_to_mcu: u8,
    mcu_to_maincpu: u8,
    mcu_p2: u8,
    mcu_p3: u8,
    mcu_int0: bool,
    mcu_int1: bool,
    coin_result: u8,

    // 65C02 audio subsystem.
    audio_ram: Vec<u8>, // 0x0000..=0x07FF (2 KiB)
    soundlatch: u8,
    soundlatch_nmi: bool,
    ym: Ym2203,
    ym_rem: u64,
    ym_buf: Vec<i16>,

    // Host inputs & config.
    input: FrameInput,
    cfg: DriverConfig,
}

impl ThedeepState {
    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.high_ram.fill(0);
        self.spriteram.fill(0);
        self.spriteram16.fill(0);
        self.textram.fill(0);
        self.tilegen.reset();
        self.spritegen.reset();
        self.flip_screen = false;
        self.mainbank = 0;
        self.frame_number = 0;

        self.nmi_enable = 0;
        self.z80_irq = false;
        self.maincpu_to_mcu = 0;
        self.mcu_to_maincpu = 0;
        self.mcu_p2 = 0xFF;
        self.mcu_p3 = 0xFF;
        self.mcu_int0 = false;
        self.mcu_int1 = false;
        self.coin_result = 0;

        self.audio_ram.fill(0);
        self.soundlatch = 0;
        self.soundlatch_nmi = false;
        self.ym.reset();
        self.ym_rem = 0;
        self.ym_buf.clear();
    }

    fn read_player(&self, player: usize) -> u8 {
        let bits = read_pad_with_stick(&self.input, player);
        let mut v = 0xFFu8;
        if (bits & ArcadePad::UP) != 0 {
            v &= !0x01;
        }
        if (bits & ArcadePad::DOWN) != 0 {
            v &= !0x02;
        }
        if (bits & ArcadePad::LEFT) != 0 {
            v &= !0x04;
        }
        if (bits & ArcadePad::RIGHT) != 0 {
            v &= !0x08;
        }
        if (bits & ArcadePad::BTN1) != 0 {
            v &= !0x10;
        }
        if (bits & ArcadePad::BTN2) != 0 {
            v &= !0x20;
        }
        if (bits & ArcadePad::START) != 0 {
            v &= !0x80;
        }
        v
    }

    fn read_dsw1(&self) -> u8 {
        if self.input.dip_a != 0 {
            self.input.dip_a
        } else if self.cfg.dip_a != 0 {
            self.cfg.dip_a
        } else {
            0xBF // 1C_1C, Demo Sounds On (bit 6 = 0), Flip Off (bit 7 = 1)
        }
    }

    fn read_dsw2(&self) -> u8 {
        let mut v = if self.input.dip_b != 0 {
            self.input.dip_b
        } else if self.cfg.dip_b != 0 {
            self.cfg.dip_b
        } else {
            0xFF // Normal, 3 lives, 50k/70k, Service Off
        };

        let diff_bits = match self.cfg.difficulty {
            Difficulty::Default | Difficulty::Normal => Some(0x03),
            Difficulty::Easiest | Difficulty::Easy => Some(0x02),
            Difficulty::Hard => Some(0x01),
            Difficulty::Hardest => Some(0x00),
        };
        if let Some(bits) = diff_bits {
            v = (v & !0x03) | bits;
        }
        if self.input.service_active {
            v &= !0x80;
        }
        v
    }

    fn read_mcu_coins(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut coins = 0x0Eu8;
        if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
            coins &= !0x02;
        }
        if p1.has(ArcadePad::COIN) {
            coins &= !0x04;
        }
        if p2.has(ArcadePad::COIN) {
            coins &= !0x08;
        }
        let coin_inserted = u8::from(coins == 0x0E);
        coins | coin_inserted
    }

    fn step_sound_chips(&mut self, elapsed_audio_cycles: u64, render_audio: bool) {
        // YM2203 clocked at 3.0 MHz (2x 65C02 audio clock).
        let div = u64::from(self.ym.clocks_per_sample().max(1));
        let total = self.ym_rem + elapsed_audio_cycles * (YM2203_HZ / AUDIO_HZ);
        let n = total / div;
        self.ym_rem = total % div;
        if n > 0 {
            if render_audio {
                for _ in 0..n {
                    self.ym_buf.push(half(
                        self.ym.step_sample_mixed(route(1.0, YM2203_FM), route(1.0, YM2203_SSG)),
                    ));
                }
            } else {
                self.ym.step_timers_only(n as u32);
            }
        }
    }

    fn render(&mut self, screen: &mut DecoScreen) {
        screen.clear([0, 0, 0, 0xFF]);

        // 1. BAC06 16x16 4bpp scrolling background (opaque, palette 0x100..0x1FF).
        self.tilegen.draw(
            screen,
            &self.palette,
            &self.bg_gfx,
            &self.bg_gfx,
            0x100,
            Y_CLIP_TOP,
            DrawFlags::OPAQUE,
            0,
            0xFF,
            |_, _, _| {},
        );

        // 2. MXC06 16x16 4bpp sprites (palette 0x080..0x0FF, 8 banks wrapped via spr_palette).
        for (dst, pair) in self.spriteram16.iter_mut().zip(self.spriteram.as_chunks::<2>().0) {
            *dst = u16::from_le_bytes(*pair);
        }
        self.spritegen.draw_sprites::<fn(&mut u32, &mut u8)>(
            screen,
            &self.spr_palette,
            &self.spr_gfx,
            &self.spriteram16,
            self.frame_number,
            0,
            Y_CLIP_TOP,
            None,
        );

        // 3. Fixed 32x32 8x8 2bpp text foreground (transparent pen 0, palette 0x000..0x03F).
        let flip = self.flip_screen;
        for sy in 0..SCREEN_H as i32 {
            let map_y = if flip { 255 - sy } else { sy } as usize;
            let row = map_y >> 3;
            let py = map_y & 7;

            for sx in 0..SCREEN_W as i32 {
                let map_x = if flip { 255 - sx } else { sx } as usize;
                let col = map_x >> 3;
                let px = map_x & 7;

                let tile_idx = (row * 32 + col) & 0x3FF;
                let lo = self.textram[tile_idx * 2];
                let hi = self.textram[tile_idx * 2 + 1];
                let code = usize::from(lo) | (usize::from(hi) << 8);
                let color = usize::from(hi >> 4);
                let pen = self.text_gfx.tile(code)[py * 8 + px];
                if pen != 0 {
                    let pal_idx = (color << 2) + usize::from(pen);
                    screen.set_pixel(sx as u32, sy as u32, self.palette.get(pal_idx));
                }
            }
        }
    }
}

struct ThedeepZ80Bus<'a>(&'a mut ThedeepState);

impl Z80Bus for ThedeepZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.0.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let bank = usize::from(self.0.mainbank & 3);
                let idx = 0x10000 + bank * 0x4000 + usize::from(address - 0x8000);
                self.0.main_rom.get(idx).copied().unwrap_or(0xFF)
            }
            0xC000..=0xDFFF => self.0.main_ram[usize::from(address - 0xC000)],
            0xE000 => {
                self.0.z80_irq = false;
                self.0.mcu_to_maincpu
            }
            0xE004 => {
                let data = self.0.coin_result;
                self.0.coin_result = 0;
                data
            }
            0xE008 => self.0.read_player(0),
            0xE009 => self.0.read_player(1),
            0xE00A => self.0.read_dsw1(),
            0xE00B => self.0.read_dsw2(),
            0xE400..=0xE7FF => self.0.spriteram[usize::from(address - 0xE400)],
            0xE800..=0xEFFF => self.0.textram[usize::from(address - 0xE800)],
            0xF000..=0xF7FF => bac_vram8_r(&self.0.tilegen, usize::from(address - 0xF000)),
            0xF800..=0xF83F => bac_colscroll8_r(&self.0.tilegen, usize::from(address - 0xF800)),
            0xF840..=0xFFFF => self.0.high_ram[usize::from(address - 0xF840)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xC000..=0xDFFF => self.0.main_ram[usize::from(address - 0xC000)] = value,
            0xE000 => {
                self.0.maincpu_to_mcu = value;
                self.0.mcu_int0 = true;
            }
            0xE004 => {
                self.0.nmi_enable = value;
            }
            0xE00C => {
                self.0.soundlatch = value;
                self.0.soundlatch_nmi = true;
            }
            0xE100 => {}
            0xE200..=0xE207 => {
                bac_ctrlreg8_w(&mut self.0.tilegen, usize::from(address - 0xE200), value);
            }
            0xE210..=0xE217 => {
                bac_scrollreg8_w(&mut self.0.tilegen, usize::from(address - 0xE210), value);
            }
            0xE400..=0xE7FF => self.0.spriteram[usize::from(address - 0xE400)] = value,
            0xE800..=0xEFFF => self.0.textram[usize::from(address - 0xE800)] = value,
            0xF000..=0xF7FF => {
                bac_vram8_w(&mut self.0.tilegen, usize::from(address - 0xF000), value);
            }
            0xF800..=0xF83F => {
                bac_colscroll8_w(&mut self.0.tilegen, usize::from(address - 0xF800), value);
            }
            0xF840..=0xFFFF => self.0.high_ram[usize::from(address - 0xF840)] = value,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.z80_irq
    }
}

struct ThedeepMcuBus<'a>(&'a mut ThedeepState);

impl Mcs51Bus for ThedeepMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.mcu_rom.is_empty() {
            0x00
        } else {
            self.0.mcu_rom[usize::from(address) % self.0.mcu_rom.len()]
        }
    }

    fn read_port(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        match port {
            0 => self.0.read_mcu_coins(),
            1 => latch,
            2 => self.0.maincpu_to_mcu,
            3 => {
                let mut v = latch;
                if self.0.mcu_int0 {
                    v &= !0x04;
                }
                if self.0.mcu_int1 {
                    v &= !0x08;
                }
                v
            }
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        match port {
            1 => {
                self.0.mainbank = (value >> 1) & 0x03;
                let flip = (value & 1) == 0;
                self.0.flip_screen = flip;
                self.0.tilegen.flip_screen = flip;
                self.0.spritegen.flip_screen = flip;
            }
            2 => {
                self.0.mcu_p2 = value;
            }
            3 => {
                let fall = !value & self.0.mcu_p3;
                self.0.mcu_p3 = value;

                if (fall & 0x01) != 0 {
                    self.0.z80_irq = true;
                }
                if (fall & 0x02) != 0 {
                    self.0.mcu_int0 = false;
                }
                if (fall & 0x10) != 0 {
                    self.0.coin_result = 1;
                }
                if (fall & 0x40) != 0 {
                    self.0.mcu_to_maincpu = self.0.mcu_p2;
                }
            }
            _ => {}
        }
    }

    fn int0(&mut self, _at: u64) -> bool {
        self.0.mcu_int0
    }

    fn int1(&mut self, _at: u64) -> bool {
        self.0.mcu_int1
    }
}

struct ThedeepAudioBus<'a>(&'a mut ThedeepState);

impl Bus6502 for ThedeepAudioBus<'_> {
    fn read(&mut self, address: u16) -> u8 {
        match address {
            0x0000..=0x07FF => self.0.audio_ram[usize::from(address)],
            0x0800..=0x0801 => self.0.ym.read_port((address & 1) as u8),
            0x3000 => {
                self.0.soundlatch_nmi = false;
                self.0.soundlatch
            }
            0x8000..=0xFFFF => {
                let idx = usize::from(address);
                self.0.audio_rom.get(idx).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        match address {
            0x0000..=0x07FF => self.0.audio_ram[usize::from(address)] = value,
            0x0800..=0x0801 => self.0.ym.write_port((address & 1) as u8, value),
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        self.0.soundlatch_nmi
    }

    fn irq(&mut self) -> bool {
        self.0.ym.irq()
    }
}

// ============================================================================
// Driver Implementation
// ============================================================================

/// Data East The Deep / Run Deep arcade board driver.
pub struct ThedeepBoard {
    desc: &'static RomSetDesc,
    main_cpu: Z80Cpu,
    mcu: Mcs51Cpu,
    audio_cpu: Cpu6502,
    state: ThedeepState,
    screen: DecoScreen,
    mixer: AudioMixer,
    audio_sample_frac: u64,
    z80_rem: u64,
    mcu_rem: u64,
    audio_rem: u64,
}

impl ThedeepBoard {
    /// Creates a new The Deep / Run Deep board instance from `rom_set` and `config`.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let mcu_rom = rom_set.require_region("mcu")?.to_vec();
        let spr_rom = rom_set.require_region("sprites")?;
        let bg_rom = rom_set.require_region("bg_gfx")?;
        let text_rom = rom_set.require_region("text")?;
        let proms = rom_set.require_region("proms")?;

        let text_gfx = decode_thedeep_text(text_rom);
        let bg_gfx = decode_thedeep_16x16(bg_rom);
        let spr_gfx = decode_thedeep_16x16(spr_rom);
        let (palette, spr_palette) = init_thedeep_palettes(proms);

        let mut tilegen = DecoBac06::new();
        tilegen.wide = 0;
        tilegen.supports_8x8 = false;
        tilegen.thedeep_kludge = true;

        let state = ThedeepState {
            main_rom,
            audio_rom,
            mcu_rom,
            text_gfx,
            bg_gfx,
            spr_gfx,
            palette,
            spr_palette,
            main_ram: vec![0; 0x2000],
            high_ram: vec![0; 0x07C0],
            spriteram: vec![0; 0x0400],
            spriteram16: vec![0; 0x0200],
            textram: vec![0; 0x0800],
            tilegen,
            spritegen: DecoMxc06::new(),
            flip_screen: false,
            mainbank: 0,
            frame_number: 0,
            nmi_enable: 0,
            z80_irq: false,
            maincpu_to_mcu: 0,
            mcu_to_maincpu: 0,
            mcu_p2: 0xFF,
            mcu_p3: 0xFF,
            mcu_int0: false,
            mcu_int1: false,
            coin_result: 0,
            audio_ram: vec![0; 0x0800],
            soundlatch: 0,
            soundlatch_nmi: false,
            ym: Ym2203::new(),
            ym_rem: 0,
            ym_buf: Vec::with_capacity(1024),
            input: FrameInput::default(),
            cfg: *config,
        };

        let mut board = Self {
            desc: rom_set.desc,
            main_cpu: crate::z80::power_on(),
            mcu: Mcs51Cpu::new(Mcs51Model::I8751),
            audio_cpu: Cpu6502::new(Cpu6502Variant::Cmos65sc02),
            state,
            screen: DecoScreen::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_sample_frac: 0,
            z80_rem: 0,
            mcu_rem: 0,
            audio_rem: 0,
        };
        board.reset();
        Ok(board)
    }
}

/// Registry constructor for [`ThedeepBoard`].
///
/// # Errors
/// Returns an error if required ROM regions cannot be loaded.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ThedeepBoard::new(rom_set, config)?))
}

impl ArcadeDriver for ThedeepBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Z80 @ 6 MHz | i8751 @ 8 MHz | R65C02 @ 1.5 MHz | YM2203 @ 3 MHz | BAC06 + MXC06"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.ym_buf.clear();

        let speed_pct = u64::from(self.state.cfg.cpu_speed_percent.clamp(25, 400));
        let z80_hz = (Z80_HZ * speed_pct) / 100;
        let denom = u64::from(TOTAL_SLICES) * REFRESH_HZ_INT;
        let mcu_denom = denom * 12;

        for slice in 0..TOTAL_SLICES {
            let line = slice / SUB_SLICES_PER_LINE;
            let sub = slice % SUB_SLICES_PER_LINE;
            if sub == 0 {
                if line == 0 && self.state.nmi_enable != 0 {
                    self.main_cpu.nmi();
                }
                if line == 127 {
                    self.state.mcu_int1 = true;
                } else if line == 128 {
                    self.state.mcu_int1 = false;
                }
            }

            // Z80 and MCU step in time order: the byte-by-byte transfer between them through
            // $E000 and the MCU ports loses bytes when one runs ahead of the other.
            let z80_num = z80_hz + self.z80_rem;
            let z80_step = z80_num / denom;
            self.z80_rem = z80_num % denom;
            let z80_target = self.main_cpu.cycles().wrapping_add(z80_step);
            let mcu_num = MCU_OSC_HZ + self.mcu_rem;
            let mcu_step = mcu_num / mcu_denom;
            self.mcu_rem = mcu_num % mcu_denom;
            let mcu_target = self.mcu.cycles().wrapping_add(mcu_step);
            let (z80_start, mcu_start) = (z80_target - z80_step, mcu_target - mcu_step);
            loop {
                let z_left = self.main_cpu.cycles() < z80_target;
                let m_left = self.mcu.cycles() < mcu_target;
                if !z_left && !m_left {
                    break;
                }
                let z_done = u128::from(self.main_cpu.cycles() - z80_start);
                let m_done = u128::from(self.mcu.cycles() - mcu_start);
                if z_left
                    && (!m_left || z_done * u128::from(mcu_step) <= m_done * u128::from(z80_step))
                {
                    let mut bus = ThedeepZ80Bus(&mut self.state);
                    self.main_cpu.step(&mut bus);
                } else {
                    let mut bus = ThedeepMcuBus(&mut self.state);
                    self.mcu.step(&mut bus);
                }
            }

            // Advance 65C02 audio CPU and YM2203.
            let aud_num = AUDIO_HZ + self.audio_rem;
            let aud_step = aud_num / denom;
            self.audio_rem = aud_num % denom;
            let aud_start = self.audio_cpu.cycles();
            let aud_target = aud_start.wrapping_add(aud_step);
            {
                let mut bus = ThedeepAudioBus(&mut self.state);
                while self.audio_cpu.cycles() < aud_target {
                    self.audio_cpu.step(&mut bus);
                }
            }
            let elapsed_audio = self.audio_cpu.cycles().wrapping_sub(aud_start);
            self.state.step_sound_chips(elapsed_audio, render_audio);
        }

        if render_video {
            self.state.render(&mut self.screen);
        }
        self.state.frame_number = self.state.frame_number.wrapping_add(1);

        let total = u64::from(self.mixer.sample_rate()) + self.audio_sample_frac;
        let out_frames = (total / REFRESH_HZ_INT) as usize;
        self.audio_sample_frac = total % REFRESH_HZ_INT;
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.state.ym_buf, DOUBLE);
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.state.reset();
        self.main_cpu = crate::z80::power_on();
        self.mcu = Mcs51Cpu::new(Mcs51Model::I8751);
        self.audio_cpu = Cpu6502::new(Cpu6502Variant::Cmos65sc02);
        self.mixer.reset();
        self.audio_sample_frac = 0;
        self.z80_rem = 0;
        self.mcu_rem = 0;
        self.audio_rem = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.cfg = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DEEP", 1, |io, _| {
            self.main_cpu.state(io);
            self.mcu.state(io);
            self.audio_cpu.state(io);
            self.state.main_ram.state(io);
            self.state.high_ram.state(io);
            self.state.spriteram.state(io);
            self.state.textram.state(io);
            self.state.tilegen.state(io);
            self.state.spritegen.state(io);
            self.state.flip_screen.state(io);
            self.state.mainbank.state(io);
            self.state.frame_number.state(io);
            self.state.nmi_enable.state(io);
            self.state.z80_irq.state(io);
            self.state.maincpu_to_mcu.state(io);
            self.state.mcu_to_maincpu.state(io);
            self.state.mcu_p2.state(io);
            self.state.mcu_p3.state(io);
            self.state.mcu_int0.state(io);
            self.state.mcu_int1.state(io);
            self.state.coin_result.state(io);
            self.state.audio_ram.state(io);
            self.state.soundlatch.state(io);
            self.state.soundlatch_nmi.state(io);
            self.state.ym.state(io);
            self.state.ym_rem.state(io);
            self.mixer.state(io);
            self.audio_sample_frac.state(io);
            self.z80_rem.state(io);
            self.mcu_rem.state(io);
            self.audio_rem.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }
}
