//! Seibu Kaihatsu *Mustache Boy* (`mustache`, `mustachei`) arcade board driver.
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/seibu/mustache.cpp` [BSD-3-Clause]):
//! - Main CPU: Zilog Z80 at 6.0 MHz (`12 MHz / 2`) with `SEI80BU` opcode/data
//!   encryption on `0x0000..=0x7FFF` and unencrypted ROM at `0x8000..=0xBFFF`.
//! - Sound subsystem: Toshiba T5182 sound MCU + Yamaha YM2151 OPM at
//!   `14.318181 MHz / 4` (`3.579545 MHz`), communicating through 256-byte
//!   shared RAM (`0xD400..=0xD4FF`) and hardware semaphores (`0xD000..=0xD003`).
//! - Video: `240x248` visible (`256x256` total, `visarea 8..248 x 0..248`,
//!   `Rotate90`) at `56.747 Hz`; 64x32 3bpp background tilemap with 4 horizontal
//!   scroll bands and tile-bank switch; 512 16x16 4bpp sprites (`0xE800..=0xEFFF`)
//!   with split-screen clip window; 256-color RGB444 palette PROMs.

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{bitswap8, blit_tile_clipped, decode_gfx_layout, pal4bit};
use super::seibu_sound::Sei80buRom;
use super::t5182::{T5182, T5182_BIOS_NAME, T5182_CPU_REGION, T5182_GAIN_ROUTE_HALF};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier for Seibu *Mustache Boy* hardware.
pub const DRIVER_ID: &str = "seibu_mustache";

/// Driver factory registered in the static `cab-drivers` catalog.
pub const DRIVER_FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Seibu Kaihatsu Mustache Boy (Z80 + SEI80BU + T5182)",
    create: create_driver,
};

/// Visible framebuffer width (`visarea 8..248`).
const SCREEN_W: u32 = 240;
/// Visible framebuffer height (`visarea 0..248`).
const SCREEN_H: u32 = 248;
/// Horizontal visible-area start offset in hardware pixels.
const VIS_X0: i32 = 8;
/// Exact vertical refresh rate measured on PCB.
const REFRESH_HZ: f64 = 56.747;
/// Main Z80 clock frequency in Hz (`12 MHz / 2`).
const MAIN_CLOCK_HZ: u64 = 6_000_000;
/// Toshiba T5182 / YM2151 clock frequency in Hz (`14.318181 MHz / 4`).
const SOUND_CLOCK_HZ: u32 = 3_579_545;
/// Total scanlines per video frame.
const TOTAL_SCANLINES: usize = 256;
/// Active scanlines before VBlank IRQ assertion (~2.5 ms VBlank on 17.62 ms frame).
const ACTIVE_SCANLINES: usize = 220;

const SCREEN_SPEC: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate90,
};

// ---------------------------------------------------------------------------
// ROM set descriptors (exact MAME mame0289 CRCs, sizes, and offsets)
// ---------------------------------------------------------------------------

static MUSTACHE_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "mustache.h18",
        size: 0x8000,
        crc32: 0x123B_D9B8,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mustache.h16",
        size: 0x4000,
        crc32: 0x6255_2BEB,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static MUSTACHE_T5182_EXT: &[RomEntry] = &[RomEntry {
    name: "mustache.e5",
    size: 0x8000,
    crc32: 0xEFBB_1943,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static MUSTACHE_TILES: &[RomEntry] = &[
    RomEntry {
        name: "mustache.a13",
        size: 0x4000,
        crc32: 0x9BAE_E4A7,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mustache.a14",
        size: 0x4000,
        crc32: 0x8155_387D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mustache.a16",
        size: 0x4000,
        crc32: 0x4DB4_448D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static MUSTACHE_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "mustache.a4",
        size: 0x8000,
        crc32: 0xD5C3_BBBF,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mustache.a7",
        size: 0x8000,
        crc32: 0xE2A6_012D,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mustache.a5",
        size: 0x8000,
        crc32: 0xC975_FB06,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mustache.a8",
        size: 0x8000,
        crc32: 0x2E18_0EE4,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static MUSTACHE_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mustache.c3",
        size: 0x0100,
        crc32: 0x6857_5300,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mustache.c2",
        size: 0x0100,
        crc32: 0xEB00_8D62,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mustache.c1",
        size: 0x0100,
        crc32: 0x65DA_3604,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mustache.b6",
        size: 0x1000,
        crc32: 0x5F83_FA35,
        offset: 0x0300,
        flags: RomFlags::OPTIONAL,
    },
];

static MUSTACHE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: MUSTACHE_MAINCPU,
    },
    T5182_CPU_REGION,
    RomRegionDesc {
        name: "t5182:external",
        total_size: 0x8000,
        fill_byte: 0xFF,
        entries: MUSTACHE_T5182_EXT,
    },
    RomRegionDesc { name: "tiles", total_size: 0x0C000, fill_byte: 0x00, entries: MUSTACHE_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: MUSTACHE_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x1300, fill_byte: 0x00, entries: MUSTACHE_PROMS },
];

static MUSTACHEI_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "1.h18",
        size: 0x8000,
        crc32: 0x2289_3FBC,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.h16",
        size: 0x4000,
        crc32: 0xEC70_CFD3,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static MUSTACHEI_T5182_EXT: &[RomEntry] = &[RomEntry {
    name: "10.e5",
    size: 0x8000,
    crc32: 0xEFBB_1943,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static MUSTACHEI_TILES: &[RomEntry] = &[
    RomEntry {
        name: "5.a13",
        size: 0x4000,
        crc32: 0x9BAE_E4A7,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.a15",
        size: 0x4000,
        crc32: 0x8155_387D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.a16",
        size: 0x4000,
        crc32: 0x4DB4_448D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static MUSTACHEI_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "6.a4",
        size: 0x8000,
        crc32: 0x4A95_A89C,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.a7",
        size: 0x8000,
        crc32: 0x3E6B_E0FB,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.a5",
        size: 0x8000,
        crc32: 0x8AD3_8884,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.a8",
        size: 0x8000,
        crc32: 0x3568_C158,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static MUSTACHEI_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "d.c3",
        size: 0x0100,
        crc32: 0x6857_5300,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c.c2",
        size: 0x0100,
        crc32: 0xEB00_8D62,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b.c1",
        size: 0x0100,
        crc32: 0x65DA_3604,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a.b6",
        size: 0x1000,
        crc32: 0x5F83_FA35,
        offset: 0x0300,
        flags: RomFlags::OPTIONAL,
    },
];

static MUSTACHEI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: MUSTACHEI_MAINCPU,
    },
    T5182_CPU_REGION,
    RomRegionDesc {
        name: "t5182:external",
        total_size: 0x8000,
        fill_byte: 0xFF,
        entries: MUSTACHEI_T5182_EXT,
    },
    RomRegionDesc { name: "tiles", total_size: 0x0C000, fill_byte: 0x00, entries: MUSTACHEI_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: MUSTACHEI_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x1300, fill_byte: 0x00, entries: MUSTACHEI_PROMS },
];

static ROM_MUSTACHE: RomSetDesc = RomSetDesc {
    shortname: "mustache",
    parent: None,
    bios: Some(T5182_BIOS_NAME),
    description: "Mustache Boy (Japan)",
    year: "1987",
    manufacturer: "Seibu Kaihatsu (March license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MUSTACHE_REGIONS,
};

static ROM_MUSTACHEI: RomSetDesc = RomSetDesc {
    shortname: "mustachei",
    parent: Some("mustache"),
    bios: Some(T5182_BIOS_NAME),
    description: "Mustache Boy (Italy)",
    year: "1987",
    manufacturer: "Seibu Kaihatsu (International Games license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MUSTACHEI_REGIONS,
};

/// All supported *Mustache Boy* ROM sets (1 parent, 1 clone).
pub const ROM_SETS: &[&RomSetDesc] = &[&ROM_MUSTACHE, &ROM_MUSTACHEI];

// ---------------------------------------------------------------------------
// Graphics descrambling and palette decoding
// ---------------------------------------------------------------------------

#[inline]
fn bitswap16(val: u16, bits: [u8; 16]) -> u16 {
    let mut out = 0u16;
    for (i, &b) in bits.iter().enumerate() {
        out |= ((val >> b) & 1) << (15 - i);
    }
    out
}

#[inline]
fn bitswap24(val: usize, bits: [u8; 24]) -> usize {
    let mut out = 0usize;
    for (i, &b) in bits.iter().enumerate() {
        out |= ((val >> b) & 1) << (23 - i);
    }
    out
}

fn descramble_and_decode_tiles(raw: &[u8]) -> Vec<u8> {
    let g1 = raw.len() / 3;
    if g1 == 0 {
        return vec![0; 64];
    }
    let mut buf = vec![0u8; 3 * g1];
    // BG data lines
    for i in 0..g1 {
        buf[i] = bitswap8(raw[i], 0, 5, 2, 6, 4, 1, 7, 3);
        let w = (u16::from(raw[i + g1]) << 8) | u16::from(raw[i + g1 * 2]);
        let w = bitswap16(w, [14, 1, 13, 5, 9, 2, 10, 6, 3, 8, 4, 15, 0, 11, 12, 7]);
        buf[i + g1] = (w >> 8) as u8;
        buf[i + g1 * 2] = w as u8;
    }
    // BG address lines
    let mut descrambled = vec![0u8; 3 * g1];
    for (i, dst) in descrambled.iter_mut().enumerate() {
        let src_idx = usize::from(bitswap16(
            i as u16,
            [15, 14, 13, 2, 1, 0, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3],
        ));
        *dst = buf.get(src_idx).copied().unwrap_or(0);
    }

    let plane_bits = g1 * 8;
    decode_gfx_layout(
        &descrambled,
        8,
        8,
        g1 / 8,
        &[0, plane_bits, plane_bits * 2],
        &[7, 6, 5, 4, 3, 2, 1, 0],
        &[0, 8, 16, 24, 32, 40, 48, 56],
        64,
    )
}

fn descramble_and_decode_sprites(raw: &[u8]) -> Vec<u8> {
    let g2 = raw.len() / 2;
    if g2 == 0 {
        return vec![0; 256];
    }
    let mut buf = vec![0u8; 2 * g2];
    // SPR data lines
    for i in 0..g2 {
        let w = (u16::from(raw[i]) << 8) | u16::from(raw[i + g2]);
        let w = bitswap16(w, [5, 7, 11, 4, 15, 10, 3, 14, 9, 2, 13, 8, 1, 12, 0, 6]);
        buf[i] = (w >> 8) as u8;
        buf[i + g2] = w as u8;
    }
    // SPR address lines
    let mut descrambled = vec![0u8; 2 * g2];
    for (i, dst) in descrambled.iter_mut().enumerate() {
        let src_idx = bitswap24(
            i,
            [23, 22, 21, 20, 19, 18, 17, 16, 15, 12, 11, 10, 9, 8, 7, 6, 5, 4, 13, 14, 3, 2, 1, 0],
        );
        *dst = buf.get(src_idx).copied().unwrap_or(0);
    }

    let quarter_bits = (descrambled.len() / 4) * 8;
    let count = (descrambled.len() / 4) / 32;
    decode_gfx_layout(
        &descrambled,
        16,
        16,
        count,
        &[quarter_bits, quarter_bits * 3, 0, quarter_bits * 2],
        &[15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0],
        &[0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240],
        256,
    )
}

fn build_palette(proms: &[u8]) -> [[u8; 4]; 256] {
    let mut pal = [[0u8, 0, 0, 0xFF]; 256];
    for (i, entry) in pal.iter_mut().enumerate() {
        let r = pal4bit(proms.get(i).copied().unwrap_or(0));
        let g = pal4bit(proms.get(i + 0x100).copied().unwrap_or(0));
        let b = pal4bit(proms.get(i + 0x200).copied().unwrap_or(0));
        *entry = [r, g, b, 0xFF];
    }
    pal
}

// ---------------------------------------------------------------------------
// Driver state and bus
// ---------------------------------------------------------------------------

struct MustacheBus {
    sei80bu: Sei80buRom,
    main_rom: Vec<u8>,
    videoram: [u8; 0x1000],
    spriteram: [u8; 0x800],
    work_ram: [u8; 0x1000],
    t5182: T5182,
    videoctrl: u8,
    scrollx: u8,
    p1: u8,
    p2: u8,
    start: u8,
    dsw1: u8,
    dsw2: u8,
    vblank_irq: bool,
}

impl MustacheBus {
    #[inline]
    fn flip_screen(&self) -> bool {
        ((self.videoctrl & 0x01) ^ ((!(self.dsw2) >> 7) & 1)) != 0
    }
}

impl Z80Bus for MustacheBus {
    fn fetch(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.sei80bu.opcode_r(address),
            0x8000..=0xBFFF => self.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            _ => self.read(address, _at),
        }
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.sei80bu.data_r(address),
            0x8000..=0xBFFF => self.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xC000..=0xCFFF => self.videoram[usize::from(address - 0xC000)],
            0xD001 => self.t5182.semaphore_snd_r(),
            0xD400..=0xD4FF => self.t5182.sharedram_r((address & 0xFF) as u8),
            0xD800 => self.p1,
            0xD801 => self.p2,
            0xD802 => self.start,
            0xD803 => self.dsw1,
            0xD804 => self.dsw2,
            0xF000..=0xFFFF => self.work_ram[usize::from(address - 0xF000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xC000..=0xCFFF => self.videoram[usize::from(address - 0xC000)] = value,
            0xD000 => self.t5182.sound_irq_w(),
            0xD002 => self.t5182.semaphore_main_acquire_w(),
            0xD003 => self.t5182.semaphore_main_release_w(),
            0xD400..=0xD4FF => self.t5182.sharedram_w((address & 0xFF) as u8, value),
            0xD806 => self.scrollx = value,
            0xD807 => self.videoctrl = value,
            0xE800..=0xEFFF => self.spriteram[usize::from(address - 0xE800)] = value,
            0xF000..=0xFFFF => self.work_ram[usize::from(address - 0xF000)] = value,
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
        self.vblank_irq
    }
}

struct MustacheDriver {
    desc: &'static RomSetDesc,
    cpu: Z80Cpu,
    bus: MustacheBus,
    tiles: Vec<u8>,
    sprites: Vec<u8>,
    palette: [[u8; 4]; 256],
    fb: Framebuffer,
    mixer: AudioMixer,
    config: DriverConfig,
    cpu_cycle_rem: f64,
    snd_cycle_rem: f64,
    audio_sample_rem: f64,
}

impl MustacheDriver {
    fn compute_dsw(&self, service_active: bool) -> (u8, u8) {
        // DSW1 factory default: Upright (0x01) | Normal (0x04) | 3 Lives (0x18) | Demo Sounds On (0x00) = 0x1D
        let mut dsw1 = if self.config.dip_a != 0 { self.config.dip_a } else { 0xDD };
        match self.config.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => dsw1 = (dsw1 & !0x06) | 0x06,
            Difficulty::Normal => dsw1 = (dsw1 & !0x06) | 0x04,
            Difficulty::Hard => dsw1 = (dsw1 & !0x06) | 0x02,
            Difficulty::Hardest => dsw1 &= !0x06,
        }
        // DSW2 factory default: 1C_1C Coin A (0x07) | 1C_1C Coin B (0x18) | Service Off (0x20) | Free Play Off (0x40) | Flip Off (0x80) = 0xFF
        let mut dsw2 = if self.config.dip_b != 0 { self.config.dip_b } else { 0xFF };
        if self.config.free_play {
            dsw2 &= !0x40;
        }
        if service_active {
            dsw2 &= !0x20;
        }
        (dsw1, dsw2)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut p1_byte = 0xFFu8;
        if p1.has(ArcadePad::UP) {
            p1_byte &= !0x01;
        }
        if p1.has(ArcadePad::DOWN) {
            p1_byte &= !0x02;
        }
        if p1.has(ArcadePad::LEFT) {
            p1_byte &= !0x04;
        }
        if p1.has(ArcadePad::RIGHT) {
            p1_byte &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            p1_byte &= !0x10;
        }
        if p1.has(ArcadePad::BTN2) {
            p1_byte &= !0x20;
        }

        let mut p2_byte = 0xFFu8;
        if p2.has(ArcadePad::UP) {
            p2_byte &= !0x01;
        }
        if p2.has(ArcadePad::DOWN) {
            p2_byte &= !0x02;
        }
        if p2.has(ArcadePad::LEFT) {
            p2_byte &= !0x04;
        }
        if p2.has(ArcadePad::RIGHT) {
            p2_byte &= !0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            p2_byte &= !0x10;
        }
        if p2.has(ArcadePad::BTN2) {
            p2_byte &= !0x20;
        }

        let mut start_byte = 0xFFu8;
        if p1.has(ArcadePad::START) {
            start_byte &= !0x02;
        }
        if p2.has(ArcadePad::START) {
            start_byte &= !0x04;
        }

        let service = input.service_active || p1.has(ArcadePad::TEST) || p1.has(ArcadePad::SERVICE);
        let (dsw1, dsw2) = self.compute_dsw(service);

        self.bus.p1 = p1_byte;
        self.bus.p2 = p2_byte;
        self.bus.start = start_byte;
        self.bus.dsw1 = dsw1;
        self.bus.dsw2 = dsw2;

        self.bus.t5182.set_coins(p1.has(ArcadePad::COIN), p2.has(ArcadePad::COIN));
    }

    fn render_video(&mut self) {
        let flip = self.bus.flip_screen();
        let tile_bank = usize::from(self.bus.videoctrl & 0x08) << 7;
        let scroll_main = (0x100usize.wrapping_sub(usize::from(self.bus.scrollx))) & 0x1FF;
        let scroll_rows = [scroll_main, scroll_main, scroll_main, 0x100];
        let num_tiles = (self.tiles.len() / 64).max(1);

        let fb_w = SCREEN_W as usize;
        let fb_h = SCREEN_H as usize;
        let rgba = self.fb.rgba_mut();

        // Render 64x32 TILEMAP_SCAN_ROWS_FLIP_X background tilemap.
        for fb_y in 0..fb_h {
            let hw_y = if flip { (fb_h - 1) - fb_y } else { fb_y };
            let band = (hw_y >> 6).min(3);
            let row = (hw_y >> 3) & 31;
            let ty_base = hw_y & 7;
            let scrollx = scroll_rows[band];
            let dst_row = fb_y * fb_w;

            for fb_x in 0..fb_w {
                let hw_x =
                    if flip { 255 - (fb_x + VIS_X0 as usize) } else { fb_x + VIS_X0 as usize };
                let map_x = (hw_x + scrollx) & 511;
                let col = map_x >> 3;
                let tx_base = map_x & 7;
                let tile_index = row * 64 + (63 - col);

                let lo = usize::from(self.bus.videoram[2 * tile_index]);
                let attr = self.bus.videoram[2 * tile_index + 1];
                let code = (lo + (usize::from(attr & 0x60) << 3) + tile_bank) % num_tiles;
                let color = usize::from(attr & 0x0F);
                let fx = (attr & 0x10) != 0;
                let fy = (attr & 0x80) != 0;
                let tx = if fx { 7 - tx_base } else { tx_base };
                let ty = if fy { 7 - ty_base } else { ty_base };
                let pen = usize::from(self.tiles[code * 64 + ty * 8 + tx]);
                let idx = (color * 8 + pen) & 0xFF;
                let off = (dst_row + fb_x) * 4;
                rgba[off..off + 4].copy_from_slice(&self.palette[idx]);
            }
        }

        // Render 16x16 sprites with optional 56-pixel HUD clip band.
        let (clip_y0, clip_y1) = if (self.bus.videoctrl & 0x0A) != 0 {
            (0i32, SCREEN_H as i32)
        } else if flip {
            (56i32, SCREEN_H as i32)
        } else {
            (0i32, (SCREEN_H as i32) - 56)
        };

        for offs in (0..self.bus.spriteram.len()).step_by(4) {
            let mut sy = 240i32 - i32::from(self.bus.spriteram[offs]);
            if sy == 240 {
                continue;
            }
            let mut sx = 240i32 - i32::from(self.bus.spriteram[offs + 3]);
            let attr = self.bus.spriteram[offs + 1];
            let code = usize::from(self.bus.spriteram[offs + 2]) + (usize::from(attr & 0x0C) << 6);
            let color = usize::from((attr & 0xE0) >> 5);

            if flip {
                sx = 240 - sx;
                sy = 232 - sy;
            }

            blit_tile_clipped(
                &mut self.fb,
                &self.sprites,
                16,
                16,
                code,
                sx - VIS_X0,
                sy,
                flip,
                flip,
                0x80 + color * 16,
                &self.palette,
                0,
                0,
                clip_y0,
                SCREEN_W as i32,
                clip_y1,
            );
        }
    }
}

impl ArcadeDriver for MustacheDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Z80 @ 6.0 MHz (SEI80BU), Toshiba T5182 + YM2151 @ 3.58 MHz, 240x248 @ 56.75 Hz".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.bus.t5182.begin_frame();

        let speed_scale = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        // 56.747 Hz frames start at VBLANK, which holds `/INT` for 2500 us (`mustache.cpp`); at
        // power on the line is not yet raised.
        let main_hz = (MAIN_CLOCK_HZ as f64 * speed_scale) as u64;
        let (start, end) = crate::frame::bounds_rate(self.cpu.cycles(), main_hz, 56_747, 1_000);
        let span = end as i64 - start;
        let snd_per_line = f64::from(SOUND_CLOCK_HZ) / (REFRESH_HZ * TOTAL_SCANLINES as f64);

        for line in 0..TOTAL_SCANLINES {
            self.bus.vblank_irq = start >= 0 && line < TOTAL_SCANLINES - ACTIVE_SCANLINES;

            let target = (start + span * (line as i64 + 1) / TOTAL_SCANLINES as i64) as u64;
            crate::trace::run_z80(&mut self.cpu, &mut self.bus, target);

            self.snd_cycle_rem += snd_per_line;
            let snd_steps = self.snd_cycle_rem as u32;
            self.snd_cycle_rem -= f64::from(snd_steps);
            if snd_steps > 0 {
                self.bus.t5182.step_cycles(snd_steps, render_audio);
            }
        }
        self.bus.vblank_irq = false;

        if render_video {
            self.render_video();
        }

        self.audio_sample_rem += f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ;
        let out_frames = self.audio_sample_rem as usize;
        self.audio_sample_rem -= out_frames as f64;
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.bus.t5182.mix_into(&mut self.mixer, T5182_GAIN_ROUTE_HALF);
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.bus.videoram.fill(0);
        self.bus.spriteram.fill(0);
        self.bus.work_ram.fill(0);
        self.bus.t5182.reset();
        self.bus.videoctrl = 0;
        self.bus.scrollx = 0;
        self.bus.vblank_irq = false;
        self.cpu_cycle_rem = 0.0;
        self.snd_cycle_rem = 0.0;
        self.audio_sample_rem = 0.0;
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MSTB", 1, |io, _| {
            self.cpu.state(io);
            self.bus.videoram.state(io);
            self.bus.spriteram.state(io);
            self.bus.work_ram.state(io);
            self.bus.t5182.state(io);
            self.bus.videoctrl.state(io);
            self.bus.scrollx.state(io);
            self.bus.p1.state(io);
            self.bus.p2.state(io);
            self.bus.start.state(io);
            self.bus.dsw1.state(io);
            self.bus.dsw2.state(io);
            self.bus.vblank_irq.state(io);
            self.cpu_cycle_rem.state(io);
            self.snd_cycle_rem.state(io);
            self.audio_sample_rem.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.bus.work_ram)
    }
}

fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = rom_set.require_region("maincpu")?.to_vec();
    let t5182_cpu = rom_set.region("t5182:cpu").unwrap_or(&[]).to_vec();
    let t5182_ext = rom_set.require_region("t5182:external")?.to_vec();
    let tiles_raw = rom_set.require_region("tiles")?;
    let sprites_raw = rom_set.require_region("sprites")?;
    let proms = rom_set.require_region("proms")?;

    let sei80bu = Sei80buRom::new(&main_rom, 0x8000);
    let tiles = descramble_and_decode_tiles(tiles_raw);
    let sprites = descramble_and_decode_sprites(sprites_raw);
    let palette = build_palette(proms);
    let t5182 = T5182::new(SOUND_CLOCK_HZ, t5182_cpu, t5182_ext);

    let mut driver = MustacheDriver {
        desc: rom_set.desc,
        cpu: crate::z80::power_on(),
        bus: MustacheBus {
            sei80bu,
            main_rom,
            videoram: [0; 0x1000],
            spriteram: [0; 0x800],
            work_ram: [0; 0x1000],
            t5182,
            videoctrl: 0,
            scrollx: 0,
            p1: 0xFF,
            p2: 0xFF,
            start: 0xFF,
            dsw1: 0xDD,
            dsw2: 0xFF,
            vblank_irq: false,
        },
        tiles,
        sprites,
        palette,
        fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        config: *config,
        cpu_cycle_rem: 0.0,
        snd_cycle_rem: 0.0,
        audio_sample_rem: 0.0,
    };
    driver.reset();
    Ok(Box::new(driver))
}
