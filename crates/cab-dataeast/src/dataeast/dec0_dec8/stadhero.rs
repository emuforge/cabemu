//! Data East Stadium Hero (`deco_stadhero`) arcade board driver.
//!
//! Hardware (Main board `DE-0303-3`, Video board `DE-0304-3`):
//! - Main CPU: Motorola MC68000 @ 10 MHz (`20 MHz / 2`)
//! - Sound CPU: MOS 6502 @ 1.5 MHz (`24 MHz / 16`)
//! - Sound Chips: Yamaha YM2203 @ 1.5 MHz + Yamaha YM3812 (OPL2) @ 3.0 MHz +
//!   OKI MSM6295 @ 1.056 MHz (`pin7 = HIGH`)
//! - Video: [`DecoBac06`] wide 16x16 3bpp playfield with `rambank` switching,
//!   [`DecoMxc06`] 16x16 4bpp sprite generator, fixed 32x32 8x8 3bpp foreground
//!   tilemap, and 1024-entry `xBGR_444` RAM palette (`256x240` @ 58 Hz).
//!
//! Covers 1 ROM set (`stadhero`, Japan 1988) derived from audited MAME `mame0289`
//! (`src/mame/dataeast/stadhero.cpp`, `decbac06.h`, `BSD-3-Clause`).

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{DOUBLE, MSM6295, OPL, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Palette};
use forge_6502::{Bus as Bus6502, Cpu as Cpu6502, Variant as Cpu6502Variant};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_opl::{OPL_CLOCKS_PER_SAMPLE, Opl};
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;

use crate::dataeast::shared::{DecoBac06, DecoMxc06, DecoScreen, DecodedGfx, DrawFlags};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "deco_stadhero";

/// Static driver factory for Data East Stadium Hero hardware.
pub const FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Data East Stadium Hero (68000 + BAC06 + MXC06)",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 240;
const Y_CLIP_TOP: i32 = 8;
const REFRESH_HZ: f64 = 58.0;
const REFRESH_HZ_INT: u64 = 58;

const M68K_HZ: u64 = 10_000_000; // 20 MHz / 2
const AUDIO_HZ: u64 = 1_500_000; // 24 MHz / 16
const YM2203_HZ: u64 = 1_500_000; // 24 MHz / 16
const YM3812_HZ: u64 = 3_000_000; // 24 MHz / 8
const OKI_HZ: u64 = 1_056_000;

const SCANLINES_PER_FRAME: u32 = 262;

const STADHERO_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

// ============================================================================
// ROM Set Manifest (1 set)
// ============================================================================

static STADHERO_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "ef15.9a",
        size: 0x10000,
        crc32: 0xbbba_364e,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ef13.4e",
        size: 0x10000,
        crc32: 0x97c6_717a,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
];

static STADHERO_AUDIO: &[RomEntry] = &[RomEntry {
    name: "ef18.7f",
    size: 0x08000,
    crc32: 0x20fd_9668,
    offset: 0x08000,
    flags: RomFlags::NONE,
}];

static STADHERO_CHARS: &[RomEntry] = &[
    RomEntry {
        name: "ef08.2j",
        size: 0x10000,
        crc32: 0xe847_52fe,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ef09.4j",
        size: 0x08000,
        crc32: 0x2ade_874d,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static STADHERO_TILES: &[RomEntry] = &[
    RomEntry {
        name: "ef11.13j",
        size: 0x10000,
        crc32: 0xaf56_3e96,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ef10.11j",
        size: 0x10000,
        crc32: 0xdca3_d599,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ef12.14j",
        size: 0x10000,
        crc32: 0x9a1b_f51c,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static STADHERO_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "ef00.2a",
        size: 0x10000,
        crc32: 0x94ed_257c,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ef01.4a",
        size: 0x10000,
        crc32: 0x6eb9_a721,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ef02.5a",
        size: 0x10000,
        crc32: 0x850c_b771,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ef03.7a",
        size: 0x10000,
        crc32: 0x2433_8b96,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ef04.8a",
        size: 0x10000,
        crc32: 0x9e3d_97a7,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ef05.9a",
        size: 0x10000,
        crc32: 0x8863_1005,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ef06.11a",
        size: 0x10000,
        crc32: 0x9f47_848f,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ef07.12a",
        size: 0x10000,
        crc32: 0x8859_f655,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static STADHERO_OKI: &[RomEntry] = &[RomEntry {
    name: "ef17.1e",
    size: 0x10000,
    crc32: 0x07c7_8358,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static STADHERO_PROMS: &[RomEntry] = &[RomEntry {
    name: "ef19.3d",
    size: 0x00200,
    crc32: 0x852f_f668,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static STADHERO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0xFF, entries: STADHERO_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: STADHERO_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x18000, fill_byte: 0x00, entries: STADHERO_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: STADHERO_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: STADHERO_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: STADHERO_OKI },
    RomRegionDesc { name: "proms", total_size: 0x00200, fill_byte: 0x00, entries: STADHERO_PROMS },
];

static STADHERO_DESC: RomSetDesc = RomSetDesc {
    shortname: "stadhero",
    parent: None,
    bios: None,
    description: "Stadium Hero (Japan)",
    year: "1988",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: STADHERO_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: STADHERO_REGIONS,
};

/// All ROM set descriptors belonging to the Data East Stadium Hero family.
pub static ROM_SETS: &[&RomSetDesc] = &[&STADHERO_DESC];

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

fn decode_stadhero_chars(rom: &[u8]) -> DecodedGfx {
    let t = (rom.len() * 8) / 3;
    let planes = [0, t, 2 * t];
    let xoff = [0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56];
    DecodedGfx::decode_layout(rom, 8, 8, &planes, &xoff, &yoff, 64)
}

fn decode_stadhero_tiles(rom: &[u8]) -> DecodedGfx {
    let t = (rom.len() * 8) / 3;
    let planes = [2 * t, t, 0];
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

// ============================================================================
// Board State & Buses
// ============================================================================

struct StadheroState {
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    oki_rom: Vec<u8>,
    char_gfx: DecodedGfx,
    tile_gfx: DecodedGfx,
    spr_gfx: DecodedGfx,

    // Main 68000 RAM & video state.
    main_ram: Vec<u8>,   // 0xFF8000..=0xFFBFFF (16 KiB)
    spriteram: Vec<u16>, // 0xFFC000..=0xFFC7FF (0x400 words)
    pf1_data: Vec<u16>,  // 0x200000..=0x2007FF (0x400 words)
    pal_ram: Vec<u16>,   // 0x310000..=0x3107FF (1024 words, xBGR_444)
    palette: Palette,
    // Shadow 16-entry-stride palette mapping 3bpp tile banks (palette 512 + c*8 + p)
    // onto DecoBac06's 4bpp-stride lookup ((c << 4) + p).
    tile_palette: Palette,
    tilegen: DecoBac06,
    spritegen: DecoMxc06,

    // Timing & IRQ state.
    in_vblank: bool,
    irq5: bool,
    frame_number: u64,
    line_start_cycle: u64,
    cycles_per_line: u64,

    // 6502 audio subsystem.
    audio_ram: Vec<u8>, // 0x0000..=0x05FF (1536 bytes)
    soundlatch: u8,
    soundlatch_nmi: bool,
    ym1: Ym2203,
    ym2: Opl,
    oki: Oki6295,
    ym1_rem: u64,
    ym2_rem: u64,
    oki_rem: u64,
    ym1_buf: Vec<i16>,
    ym2_buf: Vec<i16>,
    oki_buf: Vec<i16>,

    // Host inputs & config.
    input: FrameInput,
    cfg: DriverConfig,
}

impl StadheroState {
    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.spriteram.fill(0);
        self.pf1_data.fill(0);
        self.pal_ram.fill(0);
        self.rebuild_palette();
        self.tilegen.reset();
        self.spritegen.reset();

        self.in_vblank = false;
        self.irq5 = false;
        self.frame_number = 0;
        self.line_start_cycle = 0;

        self.audio_ram.fill(0);
        self.soundlatch = 0;
        self.soundlatch_nmi = false;
        self.ym1.reset();
        self.ym2.reset();
        self.oki.reset();
        self.ym1_rem = 0;
        self.ym2_rem = 0;
        self.oki_rem = 0;
        self.ym1_buf.clear();
        self.ym2_buf.clear();
        self.oki_buf.clear();
    }

    fn update_palette_entry(&mut self, idx: usize) {
        let raw = self.pal_ram[idx];
        let r = pal4bit((raw & 0x0F) as u8);
        let g = pal4bit(((raw >> 4) & 0x0F) as u8);
        let b = pal4bit(((raw >> 8) & 0x0F) as u8);
        self.palette.set_rgb(idx, r, g, b);
        if (512..640).contains(&idx) {
            let rel = idx - 512;
            let colour = rel >> 3;
            let pen = rel & 7;
            self.tile_palette.set_rgb((colour << 4) + pen, r, g, b);
        }
    }

    fn rebuild_palette(&mut self) {
        for idx in 0..self.pal_ram.len() {
            self.update_palette_entry(idx);
        }
    }

    fn read_inputs(&self) -> u16 {
        let p1 = read_pad_with_stick(&self.input, 0);
        let p2 = read_pad_with_stick(&self.input, 1);
        let mut v = 0xFFFFu16;
        if (p1 & ArcadePad::UP) != 0 {
            v &= !0x0001;
        }
        if (p1 & ArcadePad::DOWN) != 0 {
            v &= !0x0002;
        }
        if (p1 & ArcadePad::LEFT) != 0 {
            v &= !0x0004;
        }
        if (p1 & ArcadePad::RIGHT) != 0 {
            v &= !0x0008;
        }
        if (p1 & ArcadePad::BTN1) != 0 {
            v &= !0x0010;
        }
        if (p1 & ArcadePad::BTN2) != 0 {
            v &= !0x0020;
        }
        if (p1 & ArcadePad::BTN3) != 0 {
            v &= !0x0040;
        }
        if (p1 & ArcadePad::START) != 0 {
            v &= !0x0080;
        }
        if (p2 & ArcadePad::UP) != 0 {
            v &= !0x0100;
        }
        if (p2 & ArcadePad::DOWN) != 0 {
            v &= !0x0200;
        }
        if (p2 & ArcadePad::LEFT) != 0 {
            v &= !0x0400;
        }
        if (p2 & ArcadePad::RIGHT) != 0 {
            v &= !0x0800;
        }
        if (p2 & ArcadePad::BTN1) != 0 {
            v &= !0x1000;
        }
        if (p2 & ArcadePad::BTN2) != 0 {
            v &= !0x2000;
        }
        if (p2 & ArcadePad::BTN3) != 0 {
            v &= !0x4000;
        }
        if (p2 & ArcadePad::START) != 0 {
            v &= !0x8000;
        }
        v
    }

    fn read_coin(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0x7Fu8; // bits 0..6 active low, bit 7 = vblank active high
        if p1.has(ArcadePad::COIN) {
            v &= !0x10;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x20;
        }
        if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) || self.input.service_active {
            v &= !0x40;
        }
        if self.in_vblank {
            v |= 0x80;
        }
        v
    }

    fn read_mystery(&self, at: u64) -> u8 {
        let elapsed = at.saturating_sub(self.line_start_cycle);
        let hpos = ((elapsed * 256) / self.cycles_per_line.max(1)) & 0xFF;
        (hpos >> 1) as u8
    }

    fn read_dsw(&self) -> u16 {
        let sw1 = if self.input.dip_a != 0 {
            self.input.dip_a
        } else if self.cfg.dip_a != 0 {
            self.cfg.dip_a
        } else {
            0xFF // 1C_1C, Demo Sounds On, Flip Off
        };
        let sw2 = if self.input.dip_b != 0 {
            self.input.dip_b
        } else if self.cfg.dip_b != 0 {
            self.cfg.dip_b
        } else {
            0xFF // 500s 1P, 210s 2P, 4 Credits Final Set
        };
        (u16::from(sw2) << 8) | u16::from(sw1)
    }

    fn read_m68k_word(&self, addr: u32, at: u64) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x000000..=0x01FFFE => {
                let off = a as usize;
                if off + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[off], self.main_rom[off + 1]])
                } else {
                    0xFFFF
                }
            }
            0x200000..=0x2007FE => {
                let idx = ((a - 0x200000) >> 1) as usize;
                self.pf1_data[idx]
            }
            0x260000..=0x261FFE => {
                let idx = ((a - 0x260000) >> 1) as usize;
                self.tilegen.vram_r(idx)
            }
            0x30C000 => self.read_inputs(),
            0x30C002 => (u16::from(self.read_coin()) << 8) | u16::from(self.read_mystery(at)),
            0x30C004 => self.read_dsw(),
            0x310000..=0x3107FE => {
                let idx = ((a - 0x310000) >> 1) as usize;
                self.pal_ram[idx]
            }
            0xFF8000..=0xFFBFFE => {
                let off = (a - 0xFF8000) as usize;
                u16::from_be_bytes([self.main_ram[off], self.main_ram[off + 1]])
            }
            0xFFC000..=0xFFCFFE => {
                let idx = ((a & 0x07FE) >> 1) as usize;
                self.spriteram[idx]
            }
            _ => 0xFFFF,
        }
    }

    fn write_m68k_masked(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0xFF_FFFE;
        match a {
            0x200000..=0x2007FE => {
                let idx = ((a - 0x200000) >> 1) as usize;
                self.pf1_data[idx] = (self.pf1_data[idx] & !mask) | (val & mask);
            }
            0x240000..=0x240006 => {
                let off = ((a - 0x240000) >> 1) as usize;
                self.tilegen.ctrlreg_w(off, val, mask);
            }
            0x240010..=0x240016 => {
                let off = ((a - 0x240010) >> 1) as usize;
                self.tilegen.scrollreg_w(off, val, mask);
            }
            0x260000..=0x261FFE => {
                let off = ((a - 0x260000) >> 1) as usize;
                self.tilegen.vram_w(off, val, mask);
            }
            0x30C004 => {
                self.irq5 = false;
            }
            0x30C006 => {
                if (mask & 0x00FF) != 0 {
                    self.soundlatch = val as u8;
                    self.soundlatch_nmi = true;
                }
            }
            0x310000..=0x3107FE => {
                let idx = ((a - 0x310000) >> 1) as usize;
                self.pal_ram[idx] = (self.pal_ram[idx] & !mask) | (val & mask);
                self.update_palette_entry(idx);
            }
            0xFF8000..=0xFFBFFE => {
                let off = (a - 0xFF8000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.main_ram[off] = (val >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.main_ram[off + 1] = val as u8;
                }
            }
            0xFFC000..=0xFFCFFE => {
                let idx = ((a & 0x07FE) >> 1) as usize;
                self.spriteram[idx] = (self.spriteram[idx] & !mask) | (val & mask);
            }
            _ => {}
        }
    }

    fn step_sound_chips(&mut self, elapsed_audio_cycles: u64, render_audio: bool) {
        // YM2203 @ 1.5 MHz (1:1 with 6502).
        let div1 = u64::from(self.ym1.clocks_per_sample().max(1));
        let total1 = self.ym1_rem + elapsed_audio_cycles * (YM2203_HZ / AUDIO_HZ);
        let n1 = total1 / div1;
        self.ym1_rem = total1 % div1;
        if n1 > 0 {
            if render_audio {
                for _ in 0..n1 {
                    self.ym1_buf.push(half(
                        self.ym1.step_sample_mixed(route(0.40, YM2203_FM), route(0.95, YM2203_SSG)),
                    ));
                }
            } else {
                self.ym1.step_timers_only(n1 as u32);
            }
        }

        // YM3812 @ 3.0 MHz (2x 6502).
        let div2 = u64::from(OPL_CLOCKS_PER_SAMPLE);
        let total2 = self.ym2_rem + elapsed_audio_cycles * (YM3812_HZ / AUDIO_HZ);
        let n2 = total2 / div2;
        self.ym2_rem = total2 % div2;
        if n2 > 0 {
            if render_audio {
                for _ in 0..n2 {
                    self.ym2_buf.push(self.ym2.step_sample());
                }
            } else {
                self.ym2.step_timers_only(n2 as u32);
            }
        }

        // OKI6295 @ 1.056 MHz.
        let oki_denom = AUDIO_HZ * u64::from(self.oki.clocks_per_sample());
        let oki_total = self.oki_rem + elapsed_audio_cycles * OKI_HZ;
        let n_oki = oki_total / oki_denom;
        self.oki_rem = oki_total % oki_denom;
        for _ in 0..n_oki {
            let s = self.oki.step_sample(&self.oki_rom);
            if render_audio {
                self.oki_buf.push(s);
            }
        }
    }

    fn render(&mut self, screen: &mut DecoScreen) {
        let flip = (self.tilegen.ctrlreg[0] & 0x80) != 0;
        self.tilegen.flip_screen = flip;
        self.spritegen.flip_screen = flip;

        // 1. BAC06 16x16 3bpp playfield (opaque, using 3bpp-mapped tile_palette).
        self.tilegen.draw(
            screen,
            &self.tile_palette,
            &self.tile_gfx,
            &self.tile_gfx,
            0,
            Y_CLIP_TOP,
            DrawFlags::OPAQUE,
            0,
            0xFF,
            |_, _, _| {},
        );

        // 2. MXC06 16x16 4bpp sprites (palette 256..511).
        self.spritegen.draw_sprites::<fn(&mut u32, &mut u8)>(
            screen,
            &self.palette,
            &self.spr_gfx,
            &self.spriteram,
            self.frame_number,
            256,
            Y_CLIP_TOP,
            None,
        );

        // 3. Fixed 32x32 8x8 3bpp foreground tilemap (transparent pen 0, palette 0..127).
        for sy in 0..SCREEN_H as i32 {
            let sy_full = sy + Y_CLIP_TOP;
            let map_y = if flip { 255 - sy_full } else { sy_full } as usize;
            let row = map_y >> 3;
            let py = map_y & 7;

            for sx in 0..SCREEN_W as i32 {
                let map_x = if flip { 255 - sx } else { sx } as usize;
                let col = map_x >> 3;
                let px = map_x & 7;

                let raw = self.pf1_data[(row * 32 + col) & 0x3FF];
                let code = usize::from(raw & 0x0FFF);
                let colour = usize::from(raw >> 12);
                let pen = self.char_gfx.tile(code)[py * 8 + px];
                if pen != 0 {
                    let pal_idx = (colour << 3) + usize::from(pen);
                    screen.set_pixel(sx as u32, sy as u32, self.palette.get(pal_idx));
                }
            }
        }
    }
}

struct StadheroM68kBus<'a>(&'a mut StadheroState);

impl M68kBus for StadheroM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let word = self.0.read_m68k_word(addr, at);
        if (addr & 1) == 0 { (word >> 8) as u8 } else { word as u8 }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        self.0.read_m68k_word(addr, at)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.0.write_m68k_masked(addr, u16::from(val) << 8, 0xFF00);
        } else {
            self.0.write_m68k_masked(addr, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_m68k_masked(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.irq5 { 5 } else { 0 }
    }
}

struct StadheroAudioBus<'a>(&'a mut StadheroState);

impl Bus6502 for StadheroAudioBus<'_> {
    fn read(&mut self, address: u16) -> u8 {
        match address {
            0x0000..=0x05FF => self.0.audio_ram[usize::from(address)],
            0x0800..=0x0801 => self.0.ym1.read_port((address & 1) as u8),
            0x1000..=0x1001 => self.0.ym2.read_port((address & 1) as u8),
            0x3000 => {
                self.0.soundlatch_nmi = false;
                self.0.soundlatch
            }
            0x3800 => self.0.oki.read_status(),
            0x8000..=0xFFFF => {
                let idx = usize::from(address);
                self.0.audio_rom.get(idx).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        match address {
            0x0000..=0x05FF => self.0.audio_ram[usize::from(address)] = value,
            0x0800..=0x0801 => self.0.ym1.write_port((address & 1) as u8, value),
            0x1000..=0x1001 => self.0.ym2.write_port((address & 1) as u8, value),
            0x3800 => self.0.oki.write(value, &self.0.oki_rom),
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        self.0.soundlatch_nmi
    }

    fn irq(&mut self) -> bool {
        self.0.ym2.irq()
    }
}

// ============================================================================
// Driver Implementation
// ============================================================================

/// Data East Stadium Hero arcade board driver.
pub struct StadheroBoard {
    desc: &'static RomSetDesc,
    main_cpu: M68kCpu,
    audio_cpu: Cpu6502,
    state: StadheroState,
    screen: DecoScreen,
    mixer: AudioMixer,
    audio_sample_frac: u64,
    m68k_rem: u64,
    audio_rem: u64,
}

impl StadheroBoard {
    /// Creates a new Stadium Hero board instance from `rom_set` and `config`.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let oki_rom = rom_set.require_region("oki")?.to_vec();
        let char_rom = rom_set.require_region("chars")?;
        let tile_rom = rom_set.require_region("tiles")?;
        let spr_rom = rom_set.require_region("sprites")?;

        let char_gfx = decode_stadhero_chars(char_rom);
        let tile_gfx = decode_stadhero_tiles(tile_rom);
        let spr_gfx = DecodedGfx::decode_deco_16x16_4bpp(spr_rom);

        let mut tilegen = DecoBac06::new();
        tilegen.wide = 2;
        tilegen.supports_8x8 = false;

        let state = StadheroState {
            main_rom,
            audio_rom,
            oki_rom,
            char_gfx,
            tile_gfx,
            spr_gfx,
            main_ram: vec![0; 0x4000],
            spriteram: vec![0; 0x400],
            pf1_data: vec![0; 0x400],
            pal_ram: vec![0; 1024],
            palette: Palette::new(1024),
            tile_palette: Palette::new(256),
            tilegen,
            spritegen: DecoMxc06::new(),
            in_vblank: false,
            irq5: false,
            frame_number: 0,
            line_start_cycle: 0,
            cycles_per_line: (M68K_HZ / (REFRESH_HZ_INT * u64::from(SCANLINES_PER_FRAME))).max(1),
            audio_ram: vec![0; 0x600],
            soundlatch: 0,
            soundlatch_nmi: false,
            ym1: Ym2203::new(),
            ym2: Opl::ym3812(),
            oki: Oki6295::new(true),
            ym1_rem: 0,
            ym2_rem: 0,
            oki_rem: 0,
            ym1_buf: Vec::with_capacity(1024),
            ym2_buf: Vec::with_capacity(1024),
            oki_buf: Vec::with_capacity(512),
            input: FrameInput::default(),
            cfg: *config,
        };

        let mut board = Self {
            desc: rom_set.desc,
            main_cpu: M68kCpu::new(),
            audio_cpu: Cpu6502::new(Cpu6502Variant::Nmos),
            state,
            screen: DecoScreen::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_sample_frac: 0,
            m68k_rem: 0,
            audio_rem: 0,
        };
        board.reset();
        Ok(board)
    }
}

/// Registry constructor for [`StadheroBoard`].
///
/// # Errors
/// Returns an error if required ROM regions cannot be loaded.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(StadheroBoard::new(rom_set, config)?))
}

impl ArcadeDriver for StadheroBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "MC68000 @ 10 MHz | 6502 @ 1.5 MHz | YM2203 + YM3812 + OKI6295 | BAC06 + MXC06".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.ym1_buf.clear();
        self.state.ym2_buf.clear();
        self.state.oki_buf.clear();

        let speed_pct = u64::from(self.state.cfg.cpu_speed_percent.clamp(25, 400));
        let m68k_hz = (M68K_HZ * speed_pct) / 100;
        let denom = u64::from(SCANLINES_PER_FRAME) * REFRESH_HZ_INT;
        self.state.cycles_per_line = (m68k_hz / denom).max(1);
        // 58 Hz frames start at VBLANK, which lasts 529 us (`stadhero.cpp`), with
        // `irq5_line_assert`; none at power on. The 68000 runs on the frame grid.
        let (m68k_start, m68k_end) =
            crate::frame::bounds_rate(self.main_cpu.cycles(), m68k_hz, REFRESH_HZ_INT, 1);
        let m68k_span = m68k_end as i64 - m68k_start;
        let lines = i64::from(SCANLINES_PER_FRAME);
        let vblank_lines = lines * 529 * 58 / 1_000_000;
        if m68k_start >= 0 {
            self.state.irq5 = true;
        }

        for line in 0..SCANLINES_PER_FRAME {
            self.state.in_vblank = i64::from(line) < vblank_lines;

            // Advance M68000 for one scanline.
            self.state.line_start_cycle = self.main_cpu.cycles();
            let m68k_target = (m68k_start + m68k_span * (i64::from(line) + 1) / lines) as u64;
            {
                let mut bus = StadheroM68kBus(&mut self.state);
                self.main_cpu.run(&mut bus, m68k_target);
            }

            // Advance 6502 audio CPU and sound chips.
            let aud_num = AUDIO_HZ + self.audio_rem;
            let aud_step = aud_num / denom;
            self.audio_rem = aud_num % denom;
            let aud_start = self.audio_cpu.cycles();
            let aud_target = aud_start.wrapping_add(aud_step);
            {
                let mut bus = StadheroAudioBus(&mut self.state);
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
            self.mixer.mix_resampled_mono(&self.state.ym1_buf, DOUBLE);
            self.mixer.mix_resampled_mono(&self.state.ym2_buf, route(0.80, OPL));
            self.mixer.mix_resampled_mono(&self.state.oki_buf, route(0.80, MSM6295));
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.state.reset();
        self.main_cpu = M68kCpu::new();
        {
            let mut bus = StadheroM68kBus(&mut self.state);
            self.main_cpu.reset(&mut bus);
        }
        self.audio_cpu = Cpu6502::new(Cpu6502Variant::Nmos);
        self.mixer.reset();
        self.audio_sample_frac = 0;
        self.m68k_rem = 0;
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
        io.section(*b"STDH", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.state.main_ram.state(io);
            self.state.spriteram.state(io);
            self.state.pf1_data.state(io);
            self.state.pal_ram.state(io);
            if io.loading() {
                self.state.rebuild_palette();
            }
            self.state.tilegen.state(io);
            self.state.spritegen.state(io);
            self.state.in_vblank.state(io);
            self.state.irq5.state(io);
            self.state.frame_number.state(io);
            self.state.line_start_cycle.state(io);
            self.state.audio_ram.state(io);
            self.state.soundlatch.state(io);
            self.state.soundlatch_nmi.state(io);
            self.state.ym1.state(io);
            self.state.ym2.state(io);
            self.state.oki.state(io);
            self.state.ym1_rem.state(io);
            self.state.ym2_rem.state(io);
            self.state.oki_rem.state(io);
            self.mixer.state(io);
            self.audio_sample_frac.state(io);
            self.m68k_rem.state(io);
            self.audio_rem.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }
}
