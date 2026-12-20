//! Seibu Kaihatsu *Good E Jong* / *Tottemo E Jong* (1991) arcade board driver.
//!
//! Hardware:
//! - Main CPU: NEC V30 @ 8.000 MHz (`16 MHz / 2`)
//! - Sound CPU: Z80 @ 3.579545 MHz (`7.15909 MHz / 2`) via Seibu Sound System v1.02
//! - Sound chips: Yamaha YM3812 (OPL2) @ 3.579545 MHz + OKI MSM6295 @ 1.000 MHz (Pin 7 HIGH)
//! - Video: 256x224 visible (`390x258` @ 6 MHz pixel clock, ~59.63 Hz), Seibu CRTC,
//!   4 tilemap layers (BG/MD/FG 16x16 + TX 8x8), SEI0210 (`totmejan`) / SEI0211 (`goodejan`)
//!   sprites, and 2048-entry `xBGR_444` palette RAM.
//! - Input: Multiplexed 5-row mahjong matrix mapped cleanly to modern arcade gamepad controls
//!   (Left/Right tile selector + BTN1 discard/confirm, BTN2-6 Reach/Ron/Pon/Chi/Kan,
//!   Up Bet/Double-Up, Down Take Score/Last Chance, Start, Coin).
//!
//! Hardware architecture and ROM manifests derived from audited MAME `mame0289`
//! (`src/mame/seibu/goodejan.cpp`, `src/mame/seibu/sei021x_sei0220_spr.cpp`,
//! `src/mame/seibu/seibu_crtc.cpp`, `src/mame/shared/mahjong.cpp` [BSD-3-Clause / LGPL-2.1+]).

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_v30::{Bus as V30Bus, Model as V30Model, V30};

use super::common::{decode_gfx_layout, state_u16_slice, xbgr444_to_rgba};
use super::seibu_sound::{SeibuFm, SeibuSample, SeibuSound};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "seibu_goodejan";

/// Static driver factory for *Good E Jong* / *Tottemo E Jong*.
pub const DRIVER_FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Seibu Kaihatsu Good E Jong / Tottemo E Jong (V30)",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y0: i32 = 16;
const PIXEL_CLOCK_HZ: f64 = 6_000_000.0;
const HTOTAL: f64 = 390.0;
const VTOTAL: u32 = 258;
const REFRESH_HZ: f64 = PIXEL_CLOCK_HZ / (HTOTAL * VTOTAL as f64);

const MAIN_CLOCK_HZ: u32 = 8_000_000;
const SOUND_CLOCK_HZ: u32 = 3_579_545;
const OKI_CLOCK_HZ: u32 = 1_000_000;
const V30_VBLANK_VECTOR: u8 = (0x208u16 / 4) as u8; // 0x82

const SCREEN_SPEC: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const SHARED_PROM_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "fmj08.083",
    size: 0x0100,
    crc32: 0x9657_B7AD,
    offset: 0x0000,
    flags: RomFlags::OPTIONAL,
}];

static TOTMEJAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1.022",
                size: 0x2_0000,
                crc32: 0x63C3_C54F,
                offset: 0xC_0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "2.023",
                size: 0x2_0000,
                crc32: 0xC0B9_892F,
                offset: 0xC_0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "5.1016",
            size: 0x1_0000,
            crc32: 0x8BFD_B304,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "spr_gfx",
        total_size: 0x8_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "e-jan.078",
            size: 0x8_0000,
            crc32: 0xFF9E_E9D8,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "bg_gfx",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "e-jan.064",
            size: 0x10_0000,
            crc32: 0x5F61_85EE,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tx_gfx",
        total_size: 0x2_0000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "3.063",
                size: 0x1_0000,
                crc32: 0x61B5_AE88,
                offset: 0x0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4.061",
                size: 0x1_0000,
                crc32: 0x29FB_6AD2,
                offset: 0x0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x8_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "e-jan.0911",
            size: 0x8_0000,
            crc32: 0xA7FB_93C2,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: SHARED_PROM_ENTRIES,
    },
];

const GOODEJAN_AUDIO_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "5.1016",
    size: 0x1_0000,
    crc32: 0x732E_9EAE,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const GOODEJAN_SPR_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "e_jan2obj.078",
    size: 0x8_0000,
    crc32: 0x0F89_2EF2,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const GOODEJAN_BG_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "e_jan2scr.064",
    size: 0x10_0000,
    crc32: 0x7165_4822,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const GOODEJAN_TX_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "3.063",
        size: 0x1_0000,
        crc32: 0xF355_564A,
        offset: 0x0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "4.061",
        size: 0x1_0000,
        crc32: 0x5BDF_7225,
        offset: 0x0001,
        flags: RomFlags::SKIP_1,
    },
];

const GOODEJAN_OKI_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "e-jan.911",
    size: 0x8_0000,
    crc32: 0x6D2C_BC35,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static GOODEJAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1.022",
                size: 0x2_0000,
                crc32: 0x8555_122F,
                offset: 0xC_0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "2.023",
                size: 0x2_0000,
                crc32: 0x3270_4D74,
                offset: 0xC_0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: GOODEJAN_AUDIO_ENTRIES,
    },
    RomRegionDesc {
        name: "spr_gfx",
        total_size: 0x8_0000,
        fill_byte: 0x00,
        entries: GOODEJAN_SPR_ENTRIES,
    },
    RomRegionDesc {
        name: "bg_gfx",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: GOODEJAN_BG_ENTRIES,
    },
    RomRegionDesc {
        name: "tx_gfx",
        total_size: 0x2_0000,
        fill_byte: 0xFF,
        entries: GOODEJAN_TX_ENTRIES,
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x8_0000,
        fill_byte: 0x00,
        entries: GOODEJAN_OKI_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: SHARED_PROM_ENTRIES,
    },
];

static GOODEJANA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1.u022",
                size: 0x2_0000,
                crc32: 0xD496_CDD1,
                offset: 0xC_0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "2.u023",
                size: 0x2_0000,
                crc32: 0x5EDA_77BB,
                offset: 0xC_0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: GOODEJAN_AUDIO_ENTRIES,
    },
    RomRegionDesc {
        name: "spr_gfx",
        total_size: 0x8_0000,
        fill_byte: 0x00,
        entries: GOODEJAN_SPR_ENTRIES,
    },
    RomRegionDesc {
        name: "bg_gfx",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: GOODEJAN_BG_ENTRIES,
    },
    RomRegionDesc {
        name: "tx_gfx",
        total_size: 0x2_0000,
        fill_byte: 0xFF,
        entries: GOODEJAN_TX_ENTRIES,
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x8_0000,
        fill_byte: 0x00,
        entries: GOODEJAN_OKI_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: SHARED_PROM_ENTRIES,
    },
];

static ROM_TOTMEJAN: RomSetDesc = RomSetDesc {
    shortname: "totmejan",
    parent: None,
    bios: None,
    description: "Tottemo E Jong",
    year: "1991",
    manufacturer: "Seibu Kaihatsu (Tecmo license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 1,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: TOTMEJAN_REGIONS,
};

static ROM_GOODEJAN: RomSetDesc = RomSetDesc {
    shortname: "goodejan",
    parent: None,
    bios: None,
    description: "Good E Jong -Kachinuki Mahjong Syoukin Oh!!- (set 1)",
    year: "1991",
    manufacturer: "Seibu Kaihatsu (Tecmo license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 1,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: GOODEJAN_REGIONS,
};

static ROM_GOODEJANA: RomSetDesc = RomSetDesc {
    shortname: "goodejana",
    parent: Some("goodejan"),
    bios: None,
    description: "Good E Jong -Kachinuki Mahjong Syoukin Oh!!- (set 2)",
    year: "1991",
    manufacturer: "Seibu Kaihatsu (Tecmo license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 1,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: GOODEJANA_REGIONS,
};

/// All static ROM set manifests supported by the *Good E Jong* / *Tottemo E Jong* driver.
pub const ROM_SETS: &[&RomSetDesc] = &[&ROM_TOTMEJAN, &ROM_GOODEJAN, &ROM_GOODEJANA];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HardwareRev {
    Totmejan,
    Goodejan,
}

struct GoodejanBus {
    rev: HardwareRev,
    main_rom: Vec<u8>,

    wram: Vec<u8>,      // 0x00000..=0x0AFFF (44 KiB)
    sc0_vram: Vec<u16>, // 0x0C000..=0x0C7FF (1024 words)
    sc3_vram: Vec<u16>, // 0x0C800..=0x0CFFF (1024 words)
    pal_raw: Vec<u16>,  // 0x0D000..=0x0DFFF (2048 words)
    palette: Vec<[u8; 4]>,
    sc1_vram: Vec<u16>,   // 0x0E000..=0x0E7FF (1024 words)
    sc2_vram: Vec<u16>,   // 0x0E800..=0x0EFFF (1024 words)
    sprite_ram: Vec<u16>, // 0x0F800..=0x0FFFF (1024 words)

    crtc_regs: [u16; 0x28],
    layer_en: u16,
    scrollram: [u16; 6],
    sc0_bank: u8,
    mux_data: u16,

    // Modern gamepad to mahjong matrix helper state.
    mahjong_cursor: u8,
    prev_left: bool,
    prev_right: bool,

    pending_irq: bool,
    sound: SeibuSound,
    input: FrameInput,
    cfg: DriverConfig,
}

impl GoodejanBus {
    fn reset(&mut self) {
        self.wram.fill(0);
        self.sc0_vram.fill(0);
        self.sc1_vram.fill(0);
        self.sc2_vram.fill(0);
        self.sc3_vram.fill(0);
        self.pal_raw.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.sprite_ram.fill(0);
        self.crtc_regs.fill(0);
        self.layer_en = 0;
        self.scrollram.fill(0);
        self.sc0_bank = 0;
        self.mux_data = 0;
        self.mahjong_cursor = 0;
        self.prev_left = false;
        self.prev_right = false;
        self.pending_irq = false;
        self.sound.reset();
    }

    fn rebuild_palette(&mut self) {
        for (i, &w) in self.pal_raw.iter().enumerate() {
            self.palette[i] = xbgr444_to_rgba(w);
        }
    }

    fn update_mahjong_cursor(&mut self) {
        let pad = self.input.pads[0];
        let left = pad.has(ArcadePad::LEFT);
        let right = pad.has(ArcadePad::RIGHT);
        if left && !self.prev_left {
            self.mahjong_cursor =
                if self.mahjong_cursor == 0 { 13 } else { self.mahjong_cursor - 1 };
        }
        if right && !self.prev_right {
            self.mahjong_cursor = (self.mahjong_cursor + 1) % 14;
        }
        self.prev_left = left;
        self.prev_right = right;
    }

    fn mahjong_key_rows(&self) -> [u8; 5] {
        let pad = self.input.pads[0];
        let mut rows = [0x3Fu8; 5];

        // BTN1 presses the currently selected mahjong tile A..N (cursor 0..=13).
        if pad.has(ArcadePad::BTN1) {
            let (row, bit) = match self.mahjong_cursor {
                0 => (0, 0x01),  // A
                1 => (1, 0x01),  // B
                2 => (2, 0x01),  // C
                3 => (3, 0x01),  // D
                4 => (0, 0x02),  // E
                5 => (1, 0x02),  // F
                6 => (2, 0x02),  // G
                7 => (3, 0x02),  // H
                8 => (0, 0x04),  // I
                9 => (1, 0x04),  // J
                10 => (2, 0x04), // K
                11 => (3, 0x04), // L
                12 => (0, 0x08), // M
                _ => (1, 0x08),  // N
            };
            rows[row] &= !bit;
        }

        if pad.has(ArcadePad::START) {
            rows[0] &= !0x20; // START1
        }
        if pad.has(ArcadePad::BTN2) {
            rows[1] &= !0x10; // REACH
            rows[4] &= !0x10; // BIG
        }
        if pad.has(ArcadePad::BTN3) {
            rows[2] &= !0x10; // RON
            rows[4] &= !0x20; // SMALL
        }
        if pad.has(ArcadePad::BTN4) {
            rows[3] &= !0x08; // PON
        }
        if pad.has(ArcadePad::BTN5) {
            rows[2] &= !0x08; // CHI
        }
        if pad.has(ArcadePad::BTN6) {
            rows[0] &= !0x10; // KAN
        }
        if pad.has(ArcadePad::UP) {
            rows[1] &= !0x20; // BET
            rows[4] &= !0x04; // DOUBLE UP
        }
        if pad.has(ArcadePad::DOWN) {
            rows[4] &= !0x02; // TAKE SCORE
            rows[4] &= !0x01; // LAST CHANCE
        }
        rows
    }

    fn read_mahjong_panel(&self) -> u16 {
        let rows = self.mahjong_key_rows();
        let mut ret = 0x003Fu16;
        for (i, &row) in rows.iter().enumerate() {
            if ((self.mux_data >> i) & 1) != 0 {
                ret &= u16::from(row);
            }
        }
        0xFFC0 | ret
    }

    fn read_dsw1(&self) -> u16 {
        let lo = if self.input.dip_a != 0 { self.input.dip_a } else { 0xFF };
        let hi = if self.input.dip_b != 0 { self.input.dip_b } else { 0xFF };
        let mut v = u16::from(lo) | (u16::from(hi) << 8);
        if self.cfg.free_play {
            v &= !0x001E;
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x0040;
        }
        match self.cfg.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => v = (v & !0x0C00) | 0x0800,
            Difficulty::Normal => v = (v & !0x0C00) | 0x0C00,
            Difficulty::Hard => v = (v & !0x0C00) | 0x0400,
            Difficulty::Hardest => v &= !0x0C00,
        }
        v
    }

    fn read_dsw2(&self) -> u16 {
        let mut v = 0xFFFFu16;
        if self.input.pads[0].has(ArcadePad::SERVICE) {
            v &= !0x0001;
        }
        v
    }

    fn crtc_read_word(&self, word_off: usize) -> u16 {
        let idx = word_off & 0x3F;
        self.crtc_regs.get(idx).copied().unwrap_or(0)
    }

    fn crtc_write_word(&mut self, word_off: usize, data: u16, mask: u16) {
        let idx = word_off & 0x3F;
        if idx < self.crtc_regs.len() {
            self.crtc_regs[idx] = (self.crtc_regs[idx] & !mask) | (data & mask);
        }
        match idx {
            0x0E => self.layer_en = (self.layer_en & !mask) | (data & mask),
            0x10..=0x15 => {
                let s = idx - 0x10;
                self.scrollram[s] = (self.scrollram[s] & !mask) | (data & mask);
            }
            _ => {}
        }
    }

    #[inline]
    fn read_u16_slice(slice: &[u16], byte_off: usize) -> u8 {
        let w = slice[byte_off >> 1];
        if (byte_off & 1) == 0 { w as u8 } else { (w >> 8) as u8 }
    }

    #[inline]
    fn write_u16_slice(slice: &mut [u16], byte_off: usize, val: u8) {
        let slot = &mut slice[byte_off >> 1];
        if (byte_off & 1) == 0 {
            *slot = (*slot & 0xFF00) | u16::from(val);
        } else {
            *slot = (*slot & 0x00FF) | (u16::from(val) << 8);
        }
    }
}

impl V30Bus for GoodejanBus {
    fn read_u8(&mut self, addr: u32) -> u8 {
        let a = (addr & 0xF_FFFF) as usize;
        match a {
            0x00000..=0x0AFFF => self.wram[a],
            0x0C000..=0x0C7FF => Self::read_u16_slice(&self.sc0_vram, a - 0x0C000),
            0x0C800..=0x0CFFF => Self::read_u16_slice(&self.sc3_vram, a - 0x0C800),
            0x0D000..=0x0DFFF => Self::read_u16_slice(&self.pal_raw, a - 0x0D000),
            0x0E000..=0x0E7FF => Self::read_u16_slice(&self.sc1_vram, a - 0x0E000),
            0x0E800..=0x0EFFF => Self::read_u16_slice(&self.sc2_vram, a - 0x0E800),
            0x0F800..=0x0FFFF => Self::read_u16_slice(&self.sprite_ram, a - 0x0F800),
            0xC0000..=0xFFFFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write_u8(&mut self, addr: u32, val: u8) {
        let a = (addr & 0xF_FFFF) as usize;
        match a {
            0x00000..=0x0AFFF => self.wram[a] = val,
            0x0C000..=0x0C7FF => Self::write_u16_slice(&mut self.sc0_vram, a - 0x0C000, val),
            0x0C800..=0x0CFFF => Self::write_u16_slice(&mut self.sc3_vram, a - 0x0C800, val),
            0x0D000..=0x0DFFF => {
                let off = a - 0x0D000;
                Self::write_u16_slice(&mut self.pal_raw, off, val);
                let idx = off >> 1;
                self.palette[idx] = xbgr444_to_rgba(self.pal_raw[idx]);
            }
            0x0E000..=0x0E7FF => Self::write_u16_slice(&mut self.sc1_vram, a - 0x0E000, val),
            0x0E800..=0x0EFFF => Self::write_u16_slice(&mut self.sc2_vram, a - 0x0E800, val),
            0x0F800..=0x0FFFF => Self::write_u16_slice(&mut self.sprite_ram, a - 0x0F800, val),
            _ => {}
        }
    }

    fn in_u8(&mut self, port: u16) -> u8 {
        match port {
            0x8000..=0x804F if self.rev == HardwareRev::Totmejan => {
                let off = usize::from(port - 0x8000);
                let w = self.crtc_read_word(off >> 1);
                if (off & 1) == 0 { w as u8 } else { (w >> 8) as u8 }
            }
            0x8000..=0x807F if self.rev == HardwareRev::Goodejan => {
                let off = usize::from(port - 0x8000);
                let w = self.crtc_read_word((off >> 1) ^ 0x20);
                if (off & 1) == 0 { w as u8 } else { (w >> 8) as u8 }
            }
            0xC000..=0xC001 => {
                let w = self.read_dsw1();
                if (port & 1) == 0 { w as u8 } else { (w >> 8) as u8 }
            }
            0xC002..=0xC003 => {
                let w = self.read_mahjong_panel();
                if (port & 1) == 0 { w as u8 } else { (w >> 8) as u8 }
            }
            0xC004..=0xC005 => {
                let w = self.read_dsw2();
                if (port & 1) == 0 { w as u8 } else { (w >> 8) as u8 }
            }
            0xD000..=0xD00F if (port & 1) == 0 => self.sound.main_r(((port - 0xD000) >> 1) as u8),
            _ => 0xFF,
        }
    }

    fn out_u8(&mut self, port: u16, val: u8) {
        match port {
            0x8000..=0x804F if self.rev == HardwareRev::Totmejan => {
                let off = usize::from(port - 0x8000);
                let (data, mask) = if (off & 1) == 0 {
                    (u16::from(val), 0x00FF)
                } else {
                    (u16::from(val) << 8, 0xFF00)
                };
                self.crtc_write_word(off >> 1, data, mask);
            }
            0x8000..=0x807F if self.rev == HardwareRev::Goodejan => {
                let off = usize::from(port - 0x8000);
                let (data, mask) = if (off & 1) == 0 {
                    (u16::from(val), 0x00FF)
                } else {
                    (u16::from(val) << 8, 0xFF00)
                };
                self.crtc_write_word((off >> 1) ^ 0x20, data, mask);
            }
            0x9001 => {
                self.sc0_bank = val & 1;
            }
            0xB004 => {
                self.mux_data = (self.mux_data & 0xFF00) | u16::from(val);
            }
            0xB005 => {
                self.mux_data = (self.mux_data & 0x00FF) | (u16::from(val) << 8);
            }
            0xD000..=0xD00F if (port & 1) == 0 => {
                self.sound.main_w(((port - 0xD000) >> 1) as u8, val);
            }
            _ => {}
        }
    }

    fn poll_irq(&mut self) -> Option<u8> {
        if self.pending_irq { Some(V30_VBLANK_VECTOR) } else { None }
    }

    fn ack_irq(&mut self, _vec: u8) {
        self.pending_irq = false;
    }
}

/// *Good E Jong* / *Tottemo E Jong* arcade board driver.
pub struct GoodejanBoard {
    desc: &'static RomSetDesc,
    cpu: V30,
    bus: GoodejanBus,

    bg_tiles: Vec<u8>,
    bg_count: usize,
    tx_tiles: Vec<u8>,
    tx_count: usize,
    spr_tiles: Vec<u8>,
    spr_count: usize,

    fb: Framebuffer,
    pri_buf: Vec<u8>,
    mixer: AudioMixer,
    audio_rem: f64,
    cpu_rem: f64,
    snd_rem: f64,
    audio_out: Vec<i16>,
}

impl GoodejanBoard {
    /// Creates a new *Good E Jong* / *Tottemo E Jong* board driver from `rom_set` and `config`.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let rev = if rom_set.desc.shortname == "totmejan" {
            HardwareRev::Totmejan
        } else {
            HardwareRev::Goodejan
        };

        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_raw = rom_set.require_region("audiocpu")?;
        let bg_raw = rom_set.require_region("bg_gfx")?;
        let tx_raw = rom_set.require_region("tx_gfx")?;
        let spr_raw = rom_set.require_region("spr_gfx")?;
        let oki_rom = rom_set.require_region("oki")?.to_vec();

        // Build 128 KiB banked Seibu sound ROM matching ROM_LOAD + ROM_CONTINUE + ROM_COPY:
        // [0x00000..0x08000] = raw[0x0000..0x8000]
        // [0x10000..0x18000] = raw[0x8000..0x10000]
        // [0x18000..0x20000] = raw[0x0000..0x8000]
        let mut sound_rom = vec![0u8; 0x2_0000];
        let lo_len = audio_raw.len().min(0x8000);
        sound_rom[..lo_len].copy_from_slice(&audio_raw[..lo_len]);
        sound_rom[0x1_8000..0x1_8000 + lo_len].copy_from_slice(&audio_raw[..lo_len]);
        if audio_raw.len() > 0x8000 {
            let hi_len = (audio_raw.len() - 0x8000).min(0x8000);
            sound_rom[0x1_0000..0x1_0000 + hi_len]
                .copy_from_slice(&audio_raw[0x8000..0x8000 + hi_len]);
        }

        let tile16_x = [0, 1, 2, 3, 16, 17, 18, 19, 512, 513, 514, 515, 528, 529, 530, 531];
        let tile16_y = [0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480];
        let bg_count = bg_raw.len() / 128;
        let bg_tiles = decode_gfx_layout(
            bg_raw,
            16,
            16,
            bg_count,
            &[12, 8, 4, 0],
            &tile16_x,
            &tile16_y,
            32 * 32,
        );

        let spr_count = spr_raw.len() / 128;
        let spr_tiles = decode_gfx_layout(
            spr_raw,
            16,
            16,
            spr_count,
            &[12, 8, 4, 0],
            &tile16_x,
            &tile16_y,
            32 * 32,
        );

        let tx_count = tx_raw.len() / 32;
        let tx_tiles = decode_gfx_layout(
            tx_raw,
            8,
            8,
            tx_count,
            &[12, 8, 4, 0],
            &[0, 1, 2, 3, 16, 17, 18, 19],
            &[0, 32, 64, 96, 128, 160, 192, 224],
            8 * 32,
        );

        let sound = SeibuSound::new(
            SOUND_CLOCK_HZ,
            sound_rom,
            false,
            false,
            SeibuFm::ym3812(SOUND_CLOCK_HZ),
            SeibuSample::oki6295(oki_rom, OKI_CLOCK_HZ, true),
        );

        let bus = GoodejanBus {
            rev,
            main_rom,
            wram: vec![0; 0xB000],
            sc0_vram: vec![0; 0x400],
            sc3_vram: vec![0; 0x400],
            pal_raw: vec![0; 0x800],
            palette: vec![[0, 0, 0, 0xFF]; 0x800],
            sc1_vram: vec![0; 0x400],
            sc2_vram: vec![0; 0x400],
            sprite_ram: vec![0; 0x400],
            crtc_regs: [0; 0x28],
            layer_en: 0,
            scrollram: [0; 6],
            sc0_bank: 0,
            mux_data: 0,
            mahjong_cursor: 0,
            prev_left: false,
            prev_right: false,
            pending_irq: false,
            sound,
            input: FrameInput::default(),
            cfg: *config,
        };

        let mut board = Self {
            desc: rom_set.desc,
            cpu: V30::with_model(V30Model::V30),
            bus,
            bg_tiles,
            bg_count,
            tx_tiles,
            tx_count,
            spr_tiles,
            spr_count,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            pri_buf: vec![0; (SCREEN_W * SCREEN_H) as usize],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_rem: 0.0,
            cpu_rem: 0.0,
            snd_rem: 0.0,
            audio_out: Vec::new(),
        };
        board.reset();
        Ok(board)
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tilemap_16(
        fb: &mut Framebuffer,
        pri_buf: &mut [u8],
        vram: &[u16],
        tiles: &[u8],
        tile_count: usize,
        tile_bank_offset: usize,
        pal_base: usize,
        palette: &[[u8; 4]],
        scroll_x: u16,
        scroll_y: u16,
        opaque: bool,
        pri_bit: u8,
    ) {
        if tile_count == 0 {
            return;
        }
        let fb_w = fb.width() as usize;
        let fb_h = fb.height() as usize;
        let rgba = fb.rgba_mut();
        let sx_base = usize::from(scroll_x & 0x1FF);
        let sy_base = usize::from(scroll_y & 0x1FF);

        for sy in 0..fb_h {
            let wy = (sy + VIS_Y0 as usize + sy_base) & 0x1FF;
            let ty = wy >> 4;
            let py = wy & 0x0F;
            let dst_row = sy * fb_w;
            for sx in 0..fb_w {
                let wx = (sx + sx_base) & 0x1FF;
                let tx = wx >> 4;
                let px = wx & 0x0F;
                let entry = vram[ty * 32 + tx];
                let code = (usize::from(entry & 0x0FFF) + tile_bank_offset) % tile_count;
                let color = usize::from((entry >> 12) & 0x0F);
                let pen = tiles[code * 256 + py * 16 + px];
                if !opaque && pen == 15 {
                    continue;
                }
                let p_idx = (pal_base + color * 16 + usize::from(pen)) % palette.len();
                let off = (dst_row + sx) * 4;
                rgba[off..off + 4].copy_from_slice(&palette[p_idx]);
                pri_buf[dst_row + sx] |= pri_bit;
            }
        }
    }

    fn draw_tx_layer(&mut self) {
        if self.tx_count == 0 {
            return;
        }
        let fb_w = self.fb.width() as usize;
        let fb_h = self.fb.height() as usize;
        let rgba = self.fb.rgba_mut();

        for ty in 0..32usize {
            let sy0 = (ty * 8) as i32 - VIS_Y0;
            if sy0 + 8 <= 0 || sy0 >= fb_h as i32 {
                continue;
            }
            for tx in 0..32usize {
                let entry = self.bus.sc3_vram[ty * 32 + tx];
                let code = usize::from(entry & 0x0FFF) % self.tx_count;
                let color = usize::from((entry >> 12) & 0x0F);
                let src_base = code * 64;
                let sx0 = tx * 8;
                for py in 0..8usize {
                    let dy = sy0 + py as i32;
                    if dy < 0 || dy >= fb_h as i32 {
                        continue;
                    }
                    let dst_row = (dy as usize) * fb_w;
                    let src_row = src_base + py * 8;
                    for px in 0..8usize {
                        let dx = sx0 + px;
                        if dx >= fb_w {
                            continue;
                        }
                        let pen = self.tx_tiles[src_row + px];
                        if pen == 15 {
                            continue;
                        }
                        let p_idx =
                            (0x100 + color * 16 + usize::from(pen)) % self.bus.palette.len();
                        let off = (dst_row + dx) * 4;
                        rgba[off..off + 4].copy_from_slice(&self.bus.palette[p_idx]);
                        self.pri_buf[dst_row + dx] |= 8;
                    }
                }
            }
        }
    }

    fn draw_sprites(&mut self) {
        if self.spr_count == 0 {
            return;
        }
        let fb_w = self.fb.width() as i32;
        let fb_h = self.fb.height() as i32;
        let fb_stride = self.fb.width() as usize;
        let rgba = self.fb.rgba_mut();

        let decode_coord = |raw: u16, rev: HardwareRev| -> i32 {
            match rev {
                HardwareRev::Totmejan => {
                    i32::from(raw & 0x01FF) - if (raw & 0x8000) != 0 { 0x200 } else { 0 }
                }
                HardwareRev::Goodejan => {
                    let c = i32::from(raw & 0x01FF);
                    if c >= 0x180 { c - 0x200 } else { c }
                }
            }
        };

        for chunk in self.bus.sprite_ram.as_chunks::<4>().0 {
            let w0 = chunk[0];
            if (w0 & 0x8000) == 0 {
                continue;
            }
            let w1 = chunk[1];
            let flip_x = (w0 & 0x4000) != 0;
            let flip_y = (w0 & 0x2000) != 0;
            let size_x = usize::from((w0 >> 10) & 7) + 1;
            let size_y = usize::from((w0 >> 7) & 7) + 1;
            let color = usize::from(w0 & 0x3F);
            let pri = (w1 >> 14) & 3;
            let mut code = usize::from(w1 & 0x3FFF);
            let base_x = decode_coord(chunk[2], self.bus.rev);
            let base_y = decode_coord(chunk[3], self.bus.rev) - VIS_Y0;

            let pri_mask: u8 = match pri {
                0 => 8,
                1 => 8 | 4,
                2 => 8 | 4 | 2,
                _ => 0,
            };

            for ax in 0..size_x {
                for ay in 0..size_y {
                    let tile_code = code % self.spr_count;
                    code = code.wrapping_add(1);
                    let sx = if flip_x {
                        base_x + 16 * (size_x - ax - 1) as i32
                    } else {
                        base_x + 16 * ax as i32
                    };
                    let sy = if flip_y {
                        base_y + 16 * (size_y - ay - 1) as i32
                    } else {
                        base_y + 16 * ay as i32
                    };
                    let src_base = tile_code * 256;
                    for py in 0..16usize {
                        let dy = sy + py as i32;
                        if dy < 0 || dy >= fb_h {
                            continue;
                        }
                        let ty = if flip_y { 15 - py } else { py };
                        let src_row = src_base + ty * 16;
                        let dst_row = (dy as usize) * fb_stride;
                        for px in 0..16usize {
                            let dx = sx + px as i32;
                            if dx < 0 || dx >= fb_w {
                                continue;
                            }
                            let tx = if flip_x { 15 - px } else { px };
                            let pen = self.spr_tiles[src_row + tx];
                            if pen == 15 {
                                continue;
                            }
                            let pidx = dst_row + dx as usize;
                            if (self.pri_buf[pidx] & pri_mask) != 0 {
                                continue;
                            }
                            let cidx =
                                (0x200 + color * 16 + usize::from(pen)) % self.bus.palette.len();
                            let off = pidx * 4;
                            rgba[off..off + 4].copy_from_slice(&self.bus.palette[cidx]);
                        }
                    }
                }
            }
        }
    }

    fn render_frame(&mut self) {
        let bg_color = self.bus.palette[0x7FF];
        self.fb.clear(bg_color);
        self.pri_buf.fill(0);

        if (self.bus.layer_en & 0x0001) == 0 {
            Self::draw_tilemap_16(
                &mut self.fb,
                &mut self.pri_buf,
                &self.bus.sc0_vram,
                &self.bg_tiles,
                self.bg_count,
                usize::from(self.bus.sc0_bank) << 12,
                0x000,
                &self.bus.palette,
                self.bus.scrollram[0],
                self.bus.scrollram[1],
                true,
                1,
            );
        }
        // SC2 (md_gfx) and SC1 (fg_gfx) ROM regions are unpopulated (0xFF -> pen 15 transparent)
        // on both Tottemo E Jong and Good E Jong hardware.
        if (self.bus.layer_en & 0x0008) == 0 {
            self.draw_tx_layer();
        }
        if (self.bus.layer_en & 0x0010) == 0 {
            self.draw_sprites();
        }
    }
}

impl ArcadeDriver for GoodejanBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let spr_chip = match self.bus.rev {
            HardwareRev::Totmejan => "SEI0210",
            HardwareRev::Goodejan => "SEI0211",
        };
        format!("NEC V30 @ 8 MHz + Seibu Sound (Z80 + YM3812 + OKI6295) + {spr_chip}")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.bus.input = *input;
        self.bus.update_mahjong_cursor();
        self.bus
            .sound
            .set_coins(input.pads[0].has(ArcadePad::COIN), input.pads[1].has(ArcadePad::COIN));
        self.bus.sound.begin_frame();

        let speed_scale = f64::from(self.bus.cfg.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let cpu_per_line =
            (f64::from(MAIN_CLOCK_HZ) * speed_scale) / (REFRESH_HZ * f64::from(VTOTAL));
        let snd_per_line = f64::from(SOUND_CLOCK_HZ) / (REFRESH_HZ * f64::from(VTOTAL));

        for line in 0..VTOTAL {
            if line == 240 {
                self.bus.pending_irq = true;
            }

            self.cpu_rem += cpu_per_line;
            let cpu_cycles = self.cpu_rem as u32;
            self.cpu_rem -= f64::from(cpu_cycles);
            if cpu_cycles > 0 {
                self.cpu.run(&mut self.bus, cpu_cycles);
            }

            self.snd_rem += snd_per_line;
            let snd_cycles = self.snd_rem as u32;
            self.snd_rem -= f64::from(snd_cycles);
            if snd_cycles > 0 {
                self.bus.sound.step_cycles(snd_cycles, render_audio);
            }
        }

        if render_video {
            self.render_frame();
        }

        let exact_samples = f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ + self.audio_rem;
        let out_frames = exact_samples as usize;
        self.audio_rem = exact_samples - out_frames as f64;
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.bus.sound.mix_into(&mut self.mixer, 1.0, 0.40);
        }
        let samples = self.mixer.finish_frame(false);
        self.audio_out.clear();
        self.audio_out.extend_from_slice(samples);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.bus.reset();
        self.mixer.reset();
        self.audio_rem = 0.0;
        self.cpu_rem = 0.0;
        self.snd_rem = 0.0;
        self.audio_out.clear();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio_out
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.bus.cfg = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GJAN", 1, |io, _| {
            self.cpu.state(io);
            self.bus.wram.state(io);
            state_u16_slice(&mut self.bus.sc0_vram, io);
            state_u16_slice(&mut self.bus.sc1_vram, io);
            state_u16_slice(&mut self.bus.sc2_vram, io);
            state_u16_slice(&mut self.bus.sc3_vram, io);
            state_u16_slice(&mut self.bus.pal_raw, io);
            state_u16_slice(&mut self.bus.sprite_ram, io);
            state_u16_slice(&mut self.bus.crtc_regs, io);
            self.bus.layer_en.state(io);
            state_u16_slice(&mut self.bus.scrollram, io);
            self.bus.sc0_bank.state(io);
            self.bus.mux_data.state(io);
            self.bus.mahjong_cursor.state(io);
            self.bus.prev_left.state(io);
            self.bus.prev_right.state(io);
            self.bus.pending_irq.state(io);
            self.bus.sound.state(io);
            self.mixer.state(io);
            self.audio_rem.state(io);
            self.cpu_rem.state(io);
            self.snd_rem.state(io);
            if io.loading() {
                self.bus.rebuild_palette();
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.bus.wram)
    }
}

/// Registry constructor for [`GoodejanBoard`].
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(GoodejanBoard::new(rom_set, config)?))
}
