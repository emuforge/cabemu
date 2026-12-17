//! Video System Pipe Dream and Hatris (`vsystem_pipedrm`) arcade board driver.
//!
//! Hardware summary (from audited MAME `mame0289`: `src/mame/vsystem/pipedrm.cpp`,
//! `src/mame/vsystem/fromance_v.cpp`, `src/mame/vsystem/vsystem_spr2.cpp`, all `BSD-3-Clause`):
//! - Main CPU: Zilog Z80 @ 6 MHz (`12 MHz / 2`), VBlank IRQ.
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz (`14.318181 MHz / 4`), YM timer IRQ (+ NMI on Pipe Dream).
//! - Audio:
//!   - Hatris: Yamaha YM2608 (OPNA) @ 8 MHz with 128 KiB ADPCM-B ROM (`forge-ym2608`, zero `ym2608.zip`).
//!   - Pipe Dream: Yamaha YM2610 @ 8 MHz (4 FM + 3 SSG + ADPCM-B routed through `forge-ym2608` plus
//!     6-channel ADPCM-A decoder reading `ymsnd:adpcma`).
//! - Video: `352 x 240` @ 60 Hz, dual `64 x 64` 8x4 4bpp scrolling tilemaps (fromance GGA),
//!   2048-entry `xRGB_555` palette, and VS8904/VS8905 zoomed sprites on Pipe Dream (`0xCC00..=0xCFFF`).

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_ym2608::Ym2608;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{
    ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame, frame, z80,
};

/// Board driver identifier for Pipe Dream / Hatris hardware.
pub const DRIVER_ID: &str = "vsystem_pipedrm";

const SCREEN_W: u32 = 352;
const SCREEN_H: u32 = 240;
const MAIN_CLOCK_HZ: u64 = 6_000_000;
const SUB_CLOCK_HZ: u64 = 3_579_545;
const REFRESH_HZ: u64 = 60;
const MAIN_CYCLES_PER_FRAME: u64 = MAIN_CLOCK_HZ / REFRESH_HZ; // 100_000
const MAIN_CYCLES_PER_SLICE: u64 = 1_000; // 100 slices/frame
const YM_CLOCK_HZ: u64 = 8_000_000;
const YM_DIVIDER: u64 = 144; // 55,555.56 Hz native rate
const SAMPLES_PER_FRAME: usize = (DEFAULT_SAMPLE_RATE / REFRESH_HZ as u32) as usize; // 735

const STATE_TAG: [u8; 4] = *b"PDRM";
const STATE_VERSION: u32 = 1;

// ---------------------------------------------------------------------------
// ROM manifests (audited MAME mame0289 src/mame/vsystem/pipedrm.cpp)
// ---------------------------------------------------------------------------

const PIPEDRM_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: 60.0,
    orientation: Orientation::Horizontal,
};

const PIPEDRM_SUB: &[RomEntry] = &[
    RomEntry {
        name: "u4.u86",
        size: 0x08000,
        crc32: 0x497fad4c,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u3.u99",
        size: 0x10000,
        crc32: 0x4800322a,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
const PIPEDRM_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "s73",
        size: 0x80000,
        crc32: 0x63f4e10c,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s72",
        size: 0x80000,
        crc32: 0x4e669e97,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
const PIPEDRM_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "s71",
        size: 0x80000,
        crc32: 0x431485ee,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    // MAME: ROM_COPY("gfx1", 0x080000, 0x080000, 0x80000) -> s72
    RomEntry {
        name: "s72",
        size: 0x80000,
        crc32: 0x4e669e97,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
const PIPEDRM_GFX3: &[RomEntry] = &[
    RomEntry {
        name: "a30.u12",
        size: 0x40000,
        crc32: 0x50bc5e98,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a29.u2",
        size: 0x40000,
        crc32: 0xa240a448,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
];
const PIPEDRM_ADPCMA: &[RomEntry] = &[RomEntry {
    name: "g71.u118",
    size: 0x80000,
    crc32: 0x488e2fd1,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];
const PIPEDRM_ADPCMB: &[RomEntry] = &[RomEntry {
    name: "g72.u83",
    size: 0x80000,
    crc32: 0xdc3d14be,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

macro_rules! pipedrm_regions {
    ($name:ident, $r0_name:expr, $r0_crc:expr, $r1_name:expr, $r1_crc:expr) => {
        static $name: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x20000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: $r0_name,
                        size: 0x08000,
                        crc32: $r0_crc,
                        offset: 0x00000,
                        flags: RomFlags::NONE,
                    },
                    RomEntry {
                        name: $r1_name,
                        size: 0x10000,
                        crc32: $r1_crc,
                        offset: 0x10000,
                        flags: RomFlags::NONE,
                    },
                ],
            },
            RomRegionDesc { name: "sub", total_size: 0x20000, fill_byte: 0, entries: PIPEDRM_SUB },
            RomRegionDesc {
                name: "gfx1",
                total_size: 0x100000,
                fill_byte: 0,
                entries: PIPEDRM_GFX1,
            },
            RomRegionDesc {
                name: "gfx2",
                total_size: 0x100000,
                fill_byte: 0,
                entries: PIPEDRM_GFX2,
            },
            RomRegionDesc {
                name: "gfx3",
                total_size: 0x080000,
                fill_byte: 0,
                entries: PIPEDRM_GFX3,
            },
            RomRegionDesc {
                name: "ymsnd:adpcma",
                total_size: 0x80000,
                fill_byte: 0,
                entries: PIPEDRM_ADPCMA,
            },
            RomRegionDesc {
                name: "ymsnd:adpcmb",
                total_size: 0x80000,
                fill_byte: 0,
                entries: PIPEDRM_ADPCMB,
            },
        ];
    };
}

pipedrm_regions!(REGIONS_PIPEDRM, "ya.u129", 0x9b4d84a2, "yb.u110", 0x7416554a);
pipedrm_regions!(REGIONS_PIPEDRMU, "01.u129", 0x9fe261fb, "02.u110", 0xc8209b67);
pipedrm_regions!(REGIONS_PIPEDRMJ, "1.u129", 0xdbfac46b, "2.u110", 0xb7adb99a);
pipedrm_regions!(REGIONS_PIPEDRMT, "t1.u129", 0x335401a4, "t2.u110", 0xc8209b67);

const HATRIS_SUB: &[RomEntry] = &[RomEntry {
    name: "1.ic81",
    size: 0x08000,
    crc32: 0xdb25e166,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];
const HATRIS_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "b0.ic56",
        size: 0x20000,
        crc32: 0x34f337a4,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b1.ic73",
        size: 0x08000,
        crc32: 0x6351d0ba,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
const HATRIS_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "a0.ic55",
        size: 0x20000,
        crc32: 0x7b7bc619,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a1.ic60",
        size: 0x20000,
        crc32: 0xf74d4168,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
const HATRIS_YMSND: &[RomEntry] = &[RomEntry {
    name: "pc.ic53",
    size: 0x20000,
    crc32: 0x07147712,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static REGIONS_HATRIS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0,
        entries: &[RomEntry {
            name: "2.ic79",
            size: 0x08000,
            crc32: 0x4ab50b54,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0, entries: HATRIS_SUB },
    RomRegionDesc { name: "gfx1", total_size: 0x80000, fill_byte: 0, entries: HATRIS_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x40000, fill_byte: 0, entries: HATRIS_GFX2 },
    RomRegionDesc { name: "ymsnd", total_size: 0x20000, fill_byte: 0, entries: HATRIS_YMSND },
];

static REGIONS_HATRISJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0,
        entries: &[RomEntry {
            name: "2-ic79.bin",
            size: 0x08000,
            crc32: 0xbbcaddbf,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0, entries: HATRIS_SUB },
    RomRegionDesc { name: "gfx1", total_size: 0x80000, fill_byte: 0, entries: HATRIS_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x40000, fill_byte: 0, entries: HATRIS_GFX2 },
    RomRegionDesc { name: "ymsnd", total_size: 0x20000, fill_byte: 0, entries: HATRIS_YMSND },
];

static REGIONS_HATRISP: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0,
        entries: &[RomEntry {
            name: "3-6show.ic8",
            size: 0x08000,
            crc32: 0xe1cf7403,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0,
        entries: &[RomEntry {
            name: "3-6.ic94",
            size: 0x08000,
            crc32: 0xe0b05b71,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x80000,
        fill_byte: 0,
        entries: &[
            RomEntry {
                name: "b0.ic76+",
                size: 0x20000,
                crc32: 0x60346041,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b1.ic76",
                size: 0x20000,
                crc32: 0xe8e2db07,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x40000,
        fill_byte: 0,
        entries: &[
            RomEntry {
                name: "a0.ic51+",
                size: 0x20000,
                crc32: 0x7b7bc619,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a1.ic51",
                size: 0x20000,
                crc32: 0xf74d4168,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "ymsnd",
        total_size: 0x20000,
        fill_byte: 0,
        entries: &[RomEntry {
            name: "pc.ic107",
            size: 0x20000,
            crc32: 0x07147712,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptors for Pipe Dream and Hatris (`vsystem_pipedrm`).
pub static ROM_SETS: &[&RomSetDesc] = &[
    &RomSetDesc {
        shortname: "pipedrm",
        parent: None,
        bios: None,
        description: "Pipe Dream (World)",
        year: "1990",
        manufacturer: "Video System Co.",
        driver_id: DRIVER_ID,
        screen: PIPEDRM_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REGIONS_PIPEDRM,
    },
    &RomSetDesc {
        shortname: "pipedrmu",
        parent: Some("pipedrm"),
        bios: None,
        description: "Pipe Dream (US)",
        year: "1990",
        manufacturer: "Video System Co.",
        driver_id: DRIVER_ID,
        screen: PIPEDRM_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REGIONS_PIPEDRMU,
    },
    &RomSetDesc {
        shortname: "pipedrmj",
        parent: Some("pipedrm"),
        bios: None,
        description: "Pipe Dream (Japan)",
        year: "1990",
        manufacturer: "Video System Co.",
        driver_id: DRIVER_ID,
        screen: PIPEDRM_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REGIONS_PIPEDRMJ,
    },
    &RomSetDesc {
        shortname: "pipedrmt",
        parent: Some("pipedrm"),
        bios: None,
        description: "Pipe Dream (Taiwan)",
        year: "1990",
        manufacturer: "Video System Co.",
        driver_id: DRIVER_ID,
        screen: PIPEDRM_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REGIONS_PIPEDRMT,
    },
    &RomSetDesc {
        shortname: "hatris",
        parent: None,
        bios: None,
        description: "Hatris (US)",
        year: "1990",
        manufacturer: "Video System Co.",
        driver_id: DRIVER_ID,
        screen: PIPEDRM_SCREEN,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REGIONS_HATRIS,
    },
    &RomSetDesc {
        shortname: "hatrisj",
        parent: Some("hatris"),
        bios: None,
        description: "Hatris (Japan)",
        year: "1990",
        manufacturer: "Video System Co.",
        driver_id: DRIVER_ID,
        screen: PIPEDRM_SCREEN,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REGIONS_HATRISJ,
    },
    &RomSetDesc {
        shortname: "hatrisp",
        parent: Some("hatris"),
        bios: None,
        description: "Hatris (show version)",
        year: "1990",
        manufacturer: "Video System Co.",
        driver_id: DRIVER_ID,
        screen: PIPEDRM_SCREEN,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REGIONS_HATRISP,
    },
];

// ---------------------------------------------------------------------------
// Tile decoding
// ---------------------------------------------------------------------------

/// Decodes 8x4 4bpp packed-LSB background tiles (`bglayout`, 16 bytes -> 32 pixels).
fn decode_bg_tiles(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 16;
    let mut out = vec![0u8; tiles * 32];
    for (i, &b) in rom[..tiles * 16].iter().enumerate() {
        out[i * 2] = b & 0x0F;
        out[i * 2 + 1] = (b >> 4) & 0x0F;
    }
    out
}

/// Decodes 16x16 4bpp VS8904/VS8905 sprite tiles (`splayout`, 128 bytes -> 256 pixels).
fn decode_spr_tiles(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 128;
    let mut out = vec![0u8; tiles * 256];
    for t in 0..tiles {
        let sbase = t * 128;
        let dbase = t * 256;
        for y in 0..16 {
            let sr = sbase + y * 8;
            let dr = dbase + y * 16;
            let b = &rom[sr..sr + 8];
            out[dr] = b[1] & 0x0F;
            out[dr + 1] = b[1] >> 4;
            out[dr + 2] = b[3] & 0x0F;
            out[dr + 3] = b[3] >> 4;
            out[dr + 4] = b[0] & 0x0F;
            out[dr + 5] = b[0] >> 4;
            out[dr + 6] = b[2] & 0x0F;
            out[dr + 7] = b[2] >> 4;
            out[dr + 8] = b[5] & 0x0F;
            out[dr + 9] = b[5] >> 4;
            out[dr + 10] = b[7] & 0x0F;
            out[dr + 11] = b[7] >> 4;
            out[dr + 12] = b[4] & 0x0F;
            out[dr + 13] = b[4] >> 4;
            out[dr + 14] = b[6] & 0x0F;
            out[dr + 15] = b[6] >> 4;
        }
    }
    out
}

#[inline]
fn xrgb555_to_rgba(raw: u16) -> [u8; 4] {
    let r5 = ((raw >> 10) & 0x1F) as u8;
    let g5 = ((raw >> 5) & 0x1F) as u8;
    let b5 = (raw & 0x1F) as u8;
    [(r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2), 0xFF]
}

// ---------------------------------------------------------------------------
// Pipe Dream 6-channel YM2610 ADPCM-A decoder
// ---------------------------------------------------------------------------

const ADPCMA_STEPS: [i32; 49] = [
    16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130,
    143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796,
    876, 963, 1060, 1166, 1282, 1411, 1552,
];
const ADPCMA_STEP_ADJ: [i8; 8] = [-1, -1, -1, -1, 2, 5, 7, 9];

#[derive(Clone, Debug, Default)]
struct AdpcmAChannel {
    playing: bool,
    start: u32,
    end: u32,
    addr: u32,
    nibble_hi: bool,
    acc: i32,
    step_idx: i32,
    vol: u8,
    pan: u8,
}

impl Stateful for AdpcmAChannel {
    fn state(&mut self, io: &mut StateIo) {
        self.playing.state(io);
        self.start.state(io);
        self.end.state(io);
        self.addr.state(io);
        self.nibble_hi.state(io);
        self.acc.state(io);
        self.step_idx.state(io);
        self.vol.state(io);
        self.pan.state(io);
    }
}

#[derive(Clone, Debug, Default)]
struct AdpcmAUnit {
    total_level: u8,
    eos_flags: u8,
    div_cnt: u8,
    last_out: (i32, i32),
    ch: [AdpcmAChannel; 6],
}

impl AdpcmAUnit {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn write_reg(&mut self, reg: u8, val: u8) {
        match reg {
            0x00 => {
                let dump = (val & 0x80) != 0;
                for (i, ch) in self.ch.iter_mut().enumerate() {
                    if (val & (1 << i)) != 0 {
                        if dump {
                            ch.playing = false;
                        } else {
                            ch.playing = true;
                            ch.addr = ch.start;
                            ch.nibble_hi = true;
                            ch.acc = 0;
                            ch.step_idx = 0;
                            self.eos_flags &= !(1 << i);
                        }
                    }
                }
            }
            0x01 => self.total_level = val & 0x3F,
            0x08..=0x0D => {
                let c = &mut self.ch[usize::from(reg - 0x08)];
                c.pan = val >> 6;
                c.vol = val & 0x1F;
            }
            0x10..=0x15 => {
                let c = &mut self.ch[usize::from(reg - 0x10)];
                c.start = (c.start & 0xFF0000) | (u32::from(val) << 8);
            }
            0x18..=0x1D => {
                let c = &mut self.ch[usize::from(reg - 0x18)];
                c.start = (c.start & 0x00FF00) | (u32::from(val) << 16);
            }
            0x20..=0x25 => {
                let c = &mut self.ch[usize::from(reg - 0x20)];
                c.end = (c.end & 0xFF0000) | (u32::from(val) << 8) | 0xFF;
            }
            0x28..=0x2D => {
                let c = &mut self.ch[usize::from(reg - 0x28)];
                c.end = (c.end & 0x00FFFF) | (u32::from(val) << 16);
            }
            _ => {}
        }
    }

    fn step_sample(&mut self, rom: &[u8]) -> (i32, i32) {
        self.div_cnt += 1;
        if self.div_cnt < 3 {
            return self.last_out;
        }
        self.div_cnt = 0;
        if rom.is_empty() {
            self.last_out = (0, 0);
            return (0, 0);
        }
        let len = rom.len();
        let mut l = 0i32;
        let mut r = 0i32;
        for (i, ch) in self.ch.iter_mut().enumerate() {
            if !ch.playing {
                continue;
            }
            if ch.addr > ch.end {
                ch.playing = false;
                self.eos_flags |= 1 << i;
                continue;
            }
            let byte = rom[(ch.addr as usize) % len];
            let nib = if ch.nibble_hi {
                ch.nibble_hi = false;
                byte >> 4
            } else {
                ch.nibble_hi = true;
                ch.addr = ch.addr.wrapping_add(1);
                byte & 0x0F
            };
            let step = ADPCMA_STEPS[ch.step_idx.clamp(0, 48) as usize];
            let mut delta = ((2 * i32::from(nib & 7) + 1) * step) / 8;
            if (nib & 8) != 0 {
                delta = -delta;
            }
            ch.acc = (ch.acc + delta).clamp(-2048, 2047);
            ch.step_idx =
                (ch.step_idx + i32::from(ADPCMA_STEP_ADJ[usize::from(nib & 7)])).clamp(0, 48);

            let att = (63 - i32::from(self.total_level)) + (31 - i32::from(ch.vol));
            let shift = (att / 4).min(12) as u32;
            let sample = (ch.acc << 2) >> shift;
            if (ch.pan & 2) != 0 {
                l += sample;
            }
            if (ch.pan & 1) != 0 {
                r += sample;
            }
        }
        self.last_out = (l, r);
        self.last_out
    }
}

impl Stateful for AdpcmAUnit {
    fn state(&mut self, io: &mut StateIo) {
        self.total_level.state(io);
        self.eos_flags.state(io);
        self.div_cnt.state(io);
        self.last_out.0.state(io);
        self.last_out.1.state(io);
        for c in &mut self.ch {
            c.state(io);
        }
    }
}

// ---------------------------------------------------------------------------
// Hardware state
// ---------------------------------------------------------------------------

struct PipedrmState {
    rom_set: &'static RomSetDesc,
    is_hatris: bool,
    config: DriverConfig,

    // ROMs
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    bg_tiles: Vec<u8>,  // 8x4 decoded (32 px/tile)
    fg_tiles: Vec<u8>,  // 8x4 decoded (32 px/tile)
    spr_tiles: Vec<u8>, // 16x16 decoded (256 px/tile)
    adpcm_a_rom: Vec<u8>,
    adpcm_b_ram: Vec<u8>, // Mutable copy of ADPCM-B ROM for Ym2608::step_sample

    // Main Z80 memory & video RAM
    main_ram: Vec<u8>,      // 0x8000..=0x9FFF (8 KiB)
    pal_ram: Vec<u8>,       // 0xC000..=0xCFFF (4 KiB; 0xCC00..=0xCFFF is spriteram on pipedrm)
    pal_rgba: Vec<[u8; 4]>, // 2048 entries
    vram: [Vec<u8>; 2],     // 2 banks of 0x3000 bytes (color, tile_hi, tile_lo)
    rom_bank: u8,
    selected_vram: u8,
    gfxreg: u8,
    flipscreen: bool,
    scrollx: [i32; 2],
    scrolly: [i32; 2],
    scrollx_ofs: i32,
    scrolly_ofs: i32,
    gga_addr: u8,
    gga_regs: [u8; 16],

    // Sub Z80 memory & audio
    sub_ram: Vec<u8>, // 0x7800..=0x7FFF (2 KiB)
    sound_bank: u8,
    sound_latch: u8,
    sound_latch_pending: bool,
    sub_nmi_pending: bool,
    main_irq_pending: bool,
    ym2608: Ym2608,
    adpcm_a: AdpcmAUnit,
    ym2610_addr_a: u8,
    ym2610_addr_b: u8,
    ym2610_flag_mask: u8,
    ym_cycle_rem: u64,
    ym_stereo_buf: Vec<i16>,
    render_audio: bool,

    input: FrameInput,
    frame_count: u64,
}

impl PipedrmState {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let is_hatris = rom_set.desc.shortname.starts_with("hatris");
        let main_rom = rom_set.region("maincpu").unwrap_or(&[]).to_vec();
        let sub_rom = rom_set.region("sub").unwrap_or(&[]).to_vec();
        let bg_tiles = decode_bg_tiles(rom_set.region("gfx1").unwrap_or(&[]));
        let fg_tiles = decode_bg_tiles(rom_set.region("gfx2").unwrap_or(&[]));
        let spr_tiles = if is_hatris {
            Vec::new()
        } else {
            decode_spr_tiles(rom_set.region("gfx3").unwrap_or(&[]))
        };
        let adpcm_a_rom = rom_set.region("ymsnd:adpcma").unwrap_or(&[]).to_vec();
        let adpcm_b_src = if is_hatris {
            rom_set.region("ymsnd").unwrap_or(&[])
        } else {
            rom_set.region("ymsnd:adpcmb").unwrap_or(&[])
        };
        let adpcm_b_ram =
            if adpcm_b_src.is_empty() { vec![0; 0x20000] } else { adpcm_b_src.to_vec() };

        let mut ym2608 = Ym2608::new();
        if !is_hatris {
            ym2608.sch_mode = true;
        }

        let mut st = Self {
            rom_set: rom_set.desc,
            is_hatris,
            config: *config,
            main_rom,
            sub_rom,
            bg_tiles,
            fg_tiles,
            spr_tiles,
            adpcm_a_rom,
            adpcm_b_ram,
            main_ram: vec![0; 0x2000],
            pal_ram: vec![0; 0x1000],
            pal_rgba: vec![[0, 0, 0, 0xFF]; 2048],
            vram: [vec![0; 0x3000], vec![0; 0x3000]],
            rom_bank: 0,
            selected_vram: 0,
            gfxreg: 0,
            flipscreen: false,
            scrollx: [0; 2],
            scrolly: [0; 2],
            scrollx_ofs: if is_hatris { 0xB9 } else { 0x159 },
            scrolly_ofs: 0x00,
            gga_addr: 0,
            gga_regs: [0; 16],
            sub_ram: vec![0; 0x800],
            sound_bank: 0,
            sound_latch: 0,
            sound_latch_pending: false,
            sub_nmi_pending: false,
            main_irq_pending: false,
            ym2608,
            adpcm_a: AdpcmAUnit::default(),
            ym2610_addr_a: 0,
            ym2610_addr_b: 0,
            ym2610_flag_mask: 0,
            ym_cycle_rem: 0,
            ym_stereo_buf: Vec::with_capacity(2048),
            render_audio: true,
            input: FrameInput::default(),
            frame_count: 0,
        };
        st.rebuild_palette();
        st
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.pal_ram.fill(0);
        self.vram[0].fill(0);
        self.vram[1].fill(0);
        self.rom_bank = 0;
        self.selected_vram = 0;
        self.gfxreg = 0;
        self.flipscreen = false;
        self.scrollx = [0; 2];
        self.scrolly = [0; 2];
        self.gga_addr = 0;
        self.gga_regs = [0; 16];
        self.sub_ram.fill(0);
        self.sound_bank = 0;
        self.sound_latch = 0;
        self.sound_latch_pending = false;
        self.sub_nmi_pending = false;
        self.main_irq_pending = false;
        self.ym2608.reset();
        if !self.is_hatris {
            self.ym2608.sch_mode = true;
        }
        self.adpcm_a.reset();
        self.ym2610_addr_a = 0;
        self.ym2610_addr_b = 0;
        self.ym2610_flag_mask = 0;
        self.ym_cycle_rem = 0;
        self.frame_count = 0;
        self.rebuild_palette();
    }

    fn rebuild_palette(&mut self) {
        for i in 0..2048 {
            let off = i * 2;
            let raw = u16::from_le_bytes([self.pal_ram[off], self.pal_ram[off + 1]]);
            self.pal_rgba[i] = xrgb555_to_rgba(raw);
        }
    }

    #[inline]
    fn write_pal(&mut self, offset: usize, val: u8) {
        self.pal_ram[offset] = val;
        let idx = offset >> 1;
        let base = idx << 1;
        let raw = u16::from_le_bytes([self.pal_ram[base], self.pal_ram[base + 1]]);
        self.pal_rgba[idx] = xrgb555_to_rgba(raw);
    }

    fn write_gfxreg(&mut self, data: u8) {
        self.gfxreg = data;
        self.flipscreen = (data & 0x01) != 0;
        self.selected_vram = ((!data) >> 1) & 1;
    }

    fn write_scroll(&mut self, offset: u8, data: u8) {
        let d = i32::from(data);
        if self.flipscreen {
            match offset & 3 {
                0 => {
                    self.scrollx[1] =
                        d + i32::from((self.gfxreg >> 3) & 1) * 0x100 - self.scrollx_ofs
                }
                1 => {
                    self.scrolly[1] =
                        d + i32::from((self.gfxreg >> 2) & 1) * 0x100 - self.scrolly_ofs
                }
                2 => {
                    self.scrollx[0] =
                        d + i32::from((self.gfxreg >> 5) & 1) * 0x100 - self.scrollx_ofs
                }
                _ => {
                    self.scrolly[0] =
                        d + i32::from((self.gfxreg >> 4) & 1) * 0x100 - self.scrolly_ofs
                }
            }
        } else {
            match offset & 3 {
                0 => self.scrollx[1] = d + i32::from((self.gfxreg >> 3) & 1) * 0x100 - 0x1F7,
                1 => self.scrolly[1] = d + i32::from((self.gfxreg >> 2) & 1) * 0x100 - 0xF9,
                2 => self.scrollx[0] = d + i32::from((self.gfxreg >> 5) & 1) * 0x100 - 0x1F7,
                _ => self.scrolly[0] = d + i32::from((self.gfxreg >> 4) & 1) * 0x100 - 0xF9,
            }
        }
    }

    fn read_player(&self, idx: usize) -> u8 {
        let p = self.input.pads[idx];
        let mut v = 0xFFu8;
        if p.has(ArcadePad::UP) {
            v &= !0x01;
        }
        if p.has(ArcadePad::DOWN) {
            v &= !0x02;
        }
        if p.has(ArcadePad::LEFT) {
            v &= !0x04;
        }
        if p.has(ArcadePad::RIGHT) {
            v &= !0x08;
        }
        if p.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if p.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        if self.is_hatris && p.has(ArcadePad::BTN3) {
            v &= !0x40;
        }
        v
    }

    fn read_system(&self) -> u8 {
        let mut v = 0xFFu8;
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if self.input.pads[0].has(ArcadePad::START) {
            v &= !0x04;
        }
        if self.input.pads[1].has(ArcadePad::START) {
            v &= !0x08;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) {
            v &= !0x40;
        }
        v
    }

    fn read_dsw1(&self) -> u8 {
        if self.is_hatris { self.input.dip_a } else { 0xFF ^ self.input.dip_a }
    }

    fn read_dsw2(&self) -> u8 {
        if self.is_hatris {
            let mut v = self.input.dip_b;
            let diff = match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x01,
                Difficulty::Hard => 0x02,
                Difficulty::Hardest => 0x03,
                Difficulty::Default | Difficulty::Normal => 0x00,
            };
            v = (v & !0x03) | diff;
            if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
                v |= 0x10;
            }
            v
        } else {
            let mut v = 0xFF ^ self.input.dip_b;
            let diff = match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x02,
                Difficulty::Hard => 0x01,
                Difficulty::Hardest => 0x00,
                Difficulty::Default | Difficulty::Normal => 0x03,
            };
            v = (v & !0x03) | diff;
            if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
                v &= !0x80;
            }
            v
        }
    }

    fn ym2610_write(&mut self, port: u8, val: u8) {
        match port & 3 {
            0 => {
                self.ym2610_addr_a = val;
                self.ym2608.write(0, val);
            }
            1 => {
                let r = self.ym2610_addr_a;
                match r {
                    0x10..=0x1B => {
                        // Translate YM2610 ADPCM-B regs (Port A 0x10..0x1B) to YM2608 Port B 0x00..0x0B.
                        let b_reg = match r {
                            0x10 => 0x00,
                            0x11 => 0x01,
                            0x12 => 0x02,
                            0x13 => 0x03,
                            0x14 => 0x04,
                            0x15 => 0x05,
                            0x19 => 0x09,
                            0x1A => 0x0A,
                            0x1B => 0x0B,
                            _ => return,
                        };
                        self.ym2608.write(2, b_reg);
                        self.ym2608.write_with_ram(3, val, &mut self.adpcm_b_ram);
                    }
                    0x1C => {
                        self.ym2610_flag_mask = val;
                        if (val & 0x80) != 0 {
                            self.adpcm_a.eos_flags = 0;
                        }
                        self.ym2608.write(2, 0x10);
                        self.ym2608.write(3, val);
                    }
                    0x28 => {
                        // YM2610 FM channels 1,2,5,6 map onto YM2608 channels 1,2,4,5 (bits 2..0: 1,2,5,6).
                        self.ym2608.sch_mode = true;
                        self.ym2608.write(0, 0x28);
                        self.ym2608.write(1, val);
                    }
                    _ => {
                        self.ym2608.write(0, r);
                        self.ym2608.write(1, val);
                    }
                }
            }
            2 => {
                self.ym2610_addr_b = val;
                if val >= 0x30 {
                    self.ym2608.write(2, val);
                }
            }
            3 => {
                let r = self.ym2610_addr_b;
                if r < 0x30 {
                    self.adpcm_a.write_reg(r, val);
                } else {
                    self.ym2608.write(2, r);
                    self.ym2608.write(3, val);
                }
            }
            _ => {}
        }
    }

    fn ym2610_read(&self, port: u8) -> u8 {
        match port & 3 {
            0 => self.ym2608.read(0),
            1 => self.ym2608.read(1),
            2 => (self.adpcm_a.eos_flags & 0x3F) & !self.ym2610_flag_mask,
            _ => 0,
        }
    }

    fn advance_audio_main_cycles(&mut self, main_cycles: u64) {
        // Native YM sample rate = 8 MHz / 144 = 55,555.56 Hz.
        // In main Z80 cycles (6 MHz): 6_000_000 / (8_000_000 / 144) = 108 main cycles/sample.
        const MAIN_PER_SAMPLE: u64 = (MAIN_CLOCK_HZ * YM_DIVIDER) / YM_CLOCK_HZ; // 108 exact!
        self.ym_cycle_rem += main_cycles;
        while self.ym_cycle_rem >= MAIN_PER_SAMPLE {
            self.ym_cycle_rem -= MAIN_PER_SAMPLE;
            let (mut l, mut r) = self.ym2608.step_sample(&mut self.adpcm_b_ram);
            if !self.is_hatris {
                let (al, ar) = self.adpcm_a.step_sample(&self.adpcm_a_rom);
                l = (i32::from(l) + al).clamp(-32768, 32767) as i16;
                r = (i32::from(r) + ar).clamp(-32768, 32767) as i16;
            }
            if self.render_audio {
                self.ym_stereo_buf.push(l);
                self.ym_stereo_buf.push(r);
            }
        }
    }

    fn render_tilemap(
        &self,
        fb: &mut Framebuffer,
        layer: usize,
        scroll_x: i32,
        scroll_y: i32,
        opaque: bool,
    ) {
        let tiles = if layer == 0 { &self.bg_tiles } else { &self.fg_tiles };
        let num_tiles = tiles.len() / 32;
        if num_tiles == 0 {
            return;
        }
        let tile_mask = if num_tiles.is_power_of_two() { Some(num_tiles - 1) } else { None };
        let vram = &self.vram[layer];
        let w = SCREEN_W as usize;
        let h = SCREEN_H as usize;
        let pixels = fb.rgba_mut().as_chunks_mut::<4>().0;
        let flip = self.flipscreen;

        for sy in 0..h {
            let map_y = if flip {
                (256 - 1 - (sy as i32) - scroll_y) & 255
            } else {
                (sy as i32 + scroll_y) & 255
            } as usize;
            let ty = map_y >> 2; // 8x4 tiles -> 4 px tall
            let fy = map_y & 3;
            let row_base = ty * 64;
            let dst_row = &mut pixels[sy * w..(sy + 1) * w];

            let mut sx = 0usize;
            while sx < w {
                let map_x = if flip {
                    (512 - 1 - (sx as i32) - scroll_x) & 511
                } else {
                    (sx as i32 + scroll_x) & 511
                } as usize;
                let tx = map_x >> 3;
                let fx = map_x & 7;
                let run = if flip { (fx + 1).min(w - sx) } else { (8 - fx).min(w - sx) };

                let ti = row_base + tx;
                let attr = vram[ti];
                let raw_code = ((usize::from(attr & 0x80)) << 9)
                    | (usize::from(vram[0x1000 + ti]) << 8)
                    | usize::from(vram[0x2000 + ti]);
                let code = match tile_mask {
                    Some(m) => raw_code & m,
                    None => raw_code % num_tiles,
                };
                let color_base = usize::from(attr & 0x7F) << 4;
                let pal = &self.pal_rgba[color_base..color_base + 16];
                let tile_row = &tiles[code * 32 + fy * 8..code * 32 + fy * 8 + 8];

                if opaque {
                    if flip {
                        for k in 0..run {
                            let pen = usize::from(tile_row[fx - k]);
                            dst_row[sx + k] = pal[pen];
                        }
                    } else {
                        for k in 0..run {
                            let pen = usize::from(tile_row[fx + k]);
                            dst_row[sx + k] = pal[pen];
                        }
                    }
                } else if flip {
                    for k in 0..run {
                        let pen = usize::from(tile_row[fx - k]);
                        if pen != 15 {
                            dst_row[sx + k] = pal[pen];
                        }
                    }
                } else {
                    for k in 0..run {
                        let pen = usize::from(tile_row[fx + k]);
                        if pen != 15 {
                            dst_row[sx + k] = pal[pen];
                        }
                    }
                }
                sx += run;
            }
        }
    }

    fn render_sprites(&self, fb: &mut Framebuffer, pri_param: u8) {
        let num_tiles = self.spr_tiles.len() / 256;
        if num_tiles == 0 {
            return;
        }
        let tile_mask = if num_tiles.is_power_of_two() { Some(num_tiles - 1) } else { None };
        let sram = &self.pal_ram[0xC00..0x1000];
        let read_word = |w_idx: usize| -> u16 {
            let b = w_idx * 2;
            u16::from_le_bytes([sram[b], sram[b + 1]])
        };

        let first = (4 * usize::from(read_word(0x1FE))) & 0x1FF;
        let first = first.min(0x200 - 4);
        let w = SCREEN_W as i32;
        let h = SCREEN_H as i32;
        let pixels = fb.rgba_mut().as_chunks_mut::<4>().0;
        let flip_screen = self.flipscreen;

        let mut attr_start = first;
        while attr_start < 0x200 - 4 {
            let w0 = read_word(attr_start);
            let w1 = read_word(attr_start + 1);
            let w2 = read_word(attr_start + 2);
            let w3 = read_word(attr_start + 3);
            attr_start += 4;

            if (w2 & 0x0080) == 0 {
                continue;
            }
            let pri = ((w2 & 0x0010) >> 4) as u8;
            if pri != pri_param {
                continue;
            }

            let mut oy = i32::from(w0 & 0x01FF) - 6;
            let zoomy = 32 - i32::from((w0 >> 12) & 0x0F);
            let mut ox = i32::from(w1 & 0x01FF) - 13;
            let zoomx = 32 - i32::from((w1 >> 12) & 0x0F);
            let xsize = usize::from((w2 >> 8) & 7);
            let ysize = usize::from((w2 >> 12) & 7);
            let flipx_orig = (w2 & 0x0800) != 0;
            let flipy_orig = (w2 & 0x8000) != 0;
            let mut fx = flipx_orig;
            let mut fy = flipy_orig;
            let color = usize::from(w2 & 0x000F);
            let mut map = u32::from(w3);

            if flip_screen {
                ox = 308 - ox;
                oy = 208 - oy;
                fx = !fx;
                fy = !fy;
            }

            let pal_base = 1024 + color * 16;
            let pal = &self.pal_rgba[pal_base..pal_base + 16];
            let dst_w = ((zoomx * 16 + 16) >> 5).max(1);
            let dst_h = ((zoomy * 16 + 16) >> 5).max(1);
            let mut tx_lut = [0u8; 32];
            for (dx, slot) in tx_lut.iter_mut().enumerate().take((dst_w as usize).min(32)) {
                let src_x = ((dx * 16) / (dst_w as usize)).min(15);
                *slot = if fx { (15 - src_x) as u8 } else { src_x as u8 };
            }

            for y in 0..=ysize {
                let cy = if flipy_orig { ysize - y } else { y } as i32;
                let sy =
                    ((oy + zoomy * (if flip_screen { -cy } else { cy }) / 2 + 16) & 0x1FF) - 16;

                for x in 0..=xsize {
                    let cx = if flipx_orig { xsize - x } else { x } as i32;
                    let sx =
                        ((ox + zoomx * (if flip_screen { -cx } else { cx }) / 2 + 16) & 0x1FF) - 16;
                    let curr = map as usize;
                    map = map.wrapping_add(1);

                    // Check screen visibility with 512x512 wrap.
                    let draw_x = if sx >= w && sx - 512 + dst_w > 0 { sx - 512 } else { sx };
                    let draw_y = if sy >= h && sy - 512 + dst_h > 0 { sy - 512 } else { sy };
                    if draw_x + dst_w <= 0 || draw_x >= w || draw_y + dst_h <= 0 || draw_y >= h {
                        continue;
                    }
                    let code = match tile_mask {
                        Some(m) => curr & m,
                        None => curr % num_tiles,
                    };
                    let tile = &self.spr_tiles[code * 256..code * 256 + 256];
                    let y0 = (-draw_y).max(0);
                    let y1 = (h - draw_y).min(dst_h);
                    let x0 = (-draw_x).max(0);
                    let x1 = (w - draw_x).min(dst_w).min(32);

                    for dy in y0..y1 {
                        let raw_ty = (((dy as usize) * 16) / (dst_h as usize)).min(15);
                        let ty = if fy { 15 - raw_ty } else { raw_ty };
                        let src_row = &tile[ty * 16..ty * 16 + 16];
                        let dst_row = &mut pixels[((draw_y + dy) as usize) * (w as usize)..];
                        for dx in x0..x1 {
                            let pen = usize::from(src_row[usize::from(tx_lut[dx as usize])]);
                            if pen != 15 {
                                dst_row[(draw_x + dx) as usize] = pal[pen];
                            }
                        }
                    }
                }
                match xsize {
                    2 => map = map.wrapping_add(1),
                    4 => map = map.wrapping_add(3),
                    5 => map = map.wrapping_add(2),
                    6 => map = map.wrapping_add(1),
                    _ => {}
                }
            }
        }
    }

    fn render_frame(&self, fb: &mut Framebuffer) {
        if self.is_hatris {
            self.render_tilemap(fb, 0, self.scrollx[0], self.scrolly[0], true);
            self.render_tilemap(fb, 1, self.scrollx[1], self.scrolly[1], false);
        } else {
            // Pipe Dream: MAME ignores X scroll, uses scrolly[1] for BG and scrolly[0] for FG.
            self.render_tilemap(fb, 0, 0, self.scrolly[1], true);
            self.render_tilemap(fb, 1, 0, self.scrolly[0], false);
            self.render_sprites(fb, 0);
            self.render_sprites(fb, 1);
        }
    }
}

struct MainZ80Bus<'a>(&'a mut PipedrmState);

impl Z80Bus for MainZ80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.0.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x9FFF => self.0.main_ram[usize::from(addr - 0x8000)],
            0xA000..=0xBFFF => {
                let off = 0x10000
                    + (usize::from(self.0.rom_bank & 7) * 0x2000)
                    + usize::from(addr - 0xA000);
                self.0.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xC000..=0xCFFF => self.0.pal_ram[usize::from(addr - 0xC000)],
            0xD000..=0xFFFF => {
                self.0.vram[usize::from(self.0.selected_vram)][usize::from(addr - 0xD000)]
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x9FFF => self.0.main_ram[usize::from(addr - 0x8000)] = val,
            0xC000..=0xCFFF => {
                let off = usize::from(addr - 0xC000);
                if !self.0.is_hatris && off >= 0xC00 {
                    self.0.pal_ram[off] = val;
                } else {
                    self.0.write_pal(off, val);
                }
            }
            0xD000..=0xFFFF => {
                self.0.vram[usize::from(self.0.selected_vram)][usize::from(addr - 0xD000)] = val;
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x20 => self.0.read_player(0),
            0x21 => self.0.read_player(1),
            0x22 => self.0.read_dsw1(),
            0x23 => self.0.read_dsw2(),
            0x24 => self.0.read_system(),
            0x25 => u8::from(self.0.sound_latch_pending),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x10 => self.0.gga_addr = val & 0x0F,
            0x11 => self.0.gga_regs[usize::from(self.0.gga_addr & 0x0F)] = val,
            0x20 => {
                self.0.sound_latch = val;
                self.0.sound_latch_pending = true;
                if !self.0.is_hatris {
                    self.0.sub_nmi_pending = true;
                }
            }
            0x21 => {
                if self.0.is_hatris {
                    self.0.write_gfxreg(val);
                } else {
                    self.0.rom_bank = val & 0x07;
                    let mapped = ((val >> 6) & 0x01) | (((!val) >> 2) & 0x02);
                    self.0.write_gfxreg(mapped);
                }
            }
            0x22..=0x25 => self.0.write_scroll((port & 0xFF) as u8 - 0x22, val),
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.main_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.main_irq_pending = false;
        0xFF
    }
}

struct SubZ80Bus<'a>(&'a mut PipedrmState);

impl Z80Bus for SubZ80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x77FF => self.0.sub_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x7800..=0x7FFF => self.0.sub_ram[usize::from(addr - 0x7800)],
            0x8000..=0xFFFF => {
                let off = 0x10000
                    + usize::from(self.0.sound_bank & 1) * 0x8000
                    + usize::from(addr - 0x8000);
                self.0.sub_rom.get(off).copied().unwrap_or(0xFF)
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        if (0x7800..=0x7FFF).contains(&addr) {
            self.0.sub_ram[usize::from(addr - 0x7800)] = val;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        if self.0.is_hatris {
            match p {
                0x00..=0x03 | 0x08..=0x0B => {
                    self.0.ym2608.read_with_ram(p & 3, &self.0.adpcm_b_ram)
                }
                0x04 => self.0.sound_latch,
                0x05 => u8::from(self.0.sound_latch_pending),
                _ => 0xFF,
            }
        } else {
            match p {
                0x16 => self.0.sound_latch,
                0x18..=0x1B => self.0.ym2610_read(p - 0x18),
                _ => 0xFF,
            }
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        if self.0.is_hatris {
            match p {
                0x00..=0x03 | 0x08..=0x0B => {
                    self.0.ym2608.write_with_ram(p & 3, val, &mut self.0.adpcm_b_ram)
                }
                0x05 => self.0.sound_latch_pending = false,
                _ => {}
            }
        } else {
            match p {
                0x04 => self.0.sound_bank = val & 1,
                0x17 => self.0.sound_latch_pending = false,
                0x18..=0x1B => self.0.ym2610_write(p - 0x18, val),
                _ => {}
            }
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.ym2608.irq()
    }
}

/// Pipe Dream / Hatris arcade driver.
pub struct PipedrmDriver {
    main_cpu: Z80Cpu,
    sub_cpu: Z80Cpu,
    sub_cycle_rem: u64,
    state: PipedrmState,
    fb: Framebuffer,
    mixer: AudioMixer,
}

/// Constructs a [`PipedrmDriver`] for any Pipe Dream or Hatris ROM set.
///
/// # Errors
/// Returns an error if the ROM set has no `"maincpu"` region.
pub fn create(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    if rom_set.region("maincpu").is_none() {
        return Err(format!("'{}' missing 'maincpu' region", rom_set.desc.shortname));
    }
    Ok(Box::new(PipedrmDriver {
        main_cpu: z80::power_on(),
        sub_cpu: z80::power_on(),
        sub_cycle_rem: 0,
        state: PipedrmState::new(rom_set, config),
        fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    }))
}

impl ArcadeDriver for PipedrmDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.state.rom_set
    }

    fn hardware_summary(&self) -> String {
        if self.state.is_hatris {
            "Dual Z80 (6 / 3.58 MHz) + YM2608 (OPNA) + Video System GGA".to_owned()
        } else {
            "Dual Z80 (6 / 3.58 MHz) + YM2610 (OPNB) + Video System GGA / VS8904".to_owned()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio = render_audio;
        self.state.ym_stereo_buf.clear();

        let (start, end) = frame::bounds(self.main_cpu.cycles(), MAIN_CYCLES_PER_FRAME);
        if start >= 0 {
            self.state.main_irq_pending = true;
        }

        while self.main_cpu.cycles() < end {
            let target = (self.main_cpu.cycles() + MAIN_CYCLES_PER_SLICE).min(end);
            let before = self.main_cpu.cycles();
            {
                let mut bus = MainZ80Bus(&mut self.state);
                while self.main_cpu.cycles() < target {
                    self.main_cpu.step(&mut bus);
                }
            }
            let ran_main = self.main_cpu.cycles() - before;

            // Advance sub Z80 proportionally (`SUB_CLOCK_HZ / MAIN_CLOCK_HZ`).
            let sub_num = ran_main * SUB_CLOCK_HZ + self.sub_cycle_rem;
            let sub_budget = sub_num / MAIN_CLOCK_HZ;
            self.sub_cycle_rem = sub_num % MAIN_CLOCK_HZ;
            if sub_budget > 0 {
                let sub_target = self.sub_cpu.cycles() + sub_budget;
                if self.state.sub_nmi_pending {
                    self.state.sub_nmi_pending = false;
                    self.sub_cpu.nmi();
                }
                let mut sbus = SubZ80Bus(&mut self.state);
                while self.sub_cpu.cycles() < sub_target {
                    self.sub_cpu.step(&mut sbus);
                }
            }

            self.state.advance_audio_main_cycles(ran_main);
        }

        if render_video {
            self.state.render_frame(&mut self.fb);
        }

        self.mixer.begin_frame(SAMPLES_PER_FRAME);
        if render_audio && !self.state.ym_stereo_buf.is_empty() {
            self.mixer.mix_resampled_stereo(&self.state.ym_stereo_buf, 256);
        }
        self.mixer.finish_frame(false);
        self.state.frame_count = self.state.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main_cpu = z80::power_on();
        self.sub_cpu = z80::power_on();
        self.sub_cycle_rem = 0;
        self.state.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.config = *config;
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(STATE_TAG, STATE_VERSION, |io, _v| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.sub_cycle_rem.state(io);
            self.state.main_ram.state(io);
            self.state.pal_ram.state(io);
            self.state.vram[0].state(io);
            self.state.vram[1].state(io);
            self.state.rom_bank.state(io);
            self.state.selected_vram.state(io);
            self.state.gfxreg.state(io);
            self.state.flipscreen.state(io);
            self.state.scrollx.state(io);
            self.state.scrolly.state(io);
            self.state.gga_addr.state(io);
            self.state.gga_regs.state(io);
            self.state.sub_ram.state(io);
            self.state.sound_bank.state(io);
            self.state.sound_latch.state(io);
            self.state.sound_latch_pending.state(io);
            self.state.sub_nmi_pending.state(io);
            self.state.main_irq_pending.state(io);
            self.state.ym2608.state(io);
            self.state.adpcm_a.state(io);
            self.state.ym2610_addr_a.state(io);
            self.state.ym2610_addr_b.state(io);
            self.state.ym2610_flag_mask.state(io);
            self.state.ym_cycle_rem.state(io);
            self.state.frame_count.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            self.state.rebuild_palette();
        }
    }
}
