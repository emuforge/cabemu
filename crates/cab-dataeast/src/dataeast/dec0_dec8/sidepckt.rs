//! Data East Side Pocket (`sidepckt`, `sidepcktj`, `sidepcktb`) arcade board family driver.
//!
//! Hardware overview derived from audited MAME `mame0289` (`src/mame/dataeast/sidepckt.cpp`,
//! `BSD-3-Clause`, copyright Ernesto Corvi):
//! - Main CPU: Motorola MC6809E @ 2.000 MHz E-clock (`12 MHz / 6`), VBlank NMI, protection MCU FIRQ.
//! - Protection MCU (`sidepckt`, `sidepcktj`): Intel i8751 @ 8.000 MHz oscillator (`666.67 kHz`
//!   machine clock, tightly synchronized 1:3 with the main 6809), communicating via Port 1 (MCU ->
//!   main `$3014`), Port 2 (main `$3018` -> MCU + `/INT0`), and Port 3 (bit 0 -> main FIRQ, bit 1 ->
//!   `/INT0` acknowledge). `sidepcktb` omits the MCU.
//! - Audio CPU: MOS 6502 @ 1.500 MHz (`12 MHz / 8`), soundlatch NMI, YM3526 IRQ.
//! - Audio chips: Yamaha YM2203 (OPN) @ 1.500 MHz (`$1000..=$1001`) + Yamaha YM3526 (OPL)
//!   @ 3.000 MHz (`$2000..=$2001`), mixed mono via native-rate resampling.
//! - Video: 256x224 visible (`0..256`, `16..240` of 256x256 @ 58.0 Hz), 256-entry DECO RM-C3
//!   resistor-weighted PROM palette (`R` in high nibble, `G` in low nibble, `B` in second PROM),
//!   split-priority vertically scrolling 32x32 8x8x3bpp tilemap (`TILEMAP_FLIPX` with per-tile
//!   `TILE_FLIPX`), and 64 16x16x3bpp sprites with horizontal wraparound.

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{DOUBLE, OPL, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Palette};
use forge_6502::{Bus as Bus6502, Cpu as Cpu6502, Variant as Cpu6502Variant};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_mcs51::{Bus as Mcs51Bus, Cpu as Mcs51Cpu, Model as Mcs51Model};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;

use crate::dataeast::shared::{DecoScreen, DecodedGfx, deco_rmc3_channel};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Data East Side Pocket hardware.
pub const DRIVER_ID: &str = "deco_sidepckt";

/// Static driver factory registered in `cab-drivers`.
pub const FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Data East Side Pocket",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y0: i32 = 16;
const TOTAL_SCANLINES: usize = 256;
const REFRESH_HZ: f64 = 58.0;
const MAIN_E_HZ: u64 = 2_000_000;
const AUDIO_HZ: u64 = 1_500_000;
const YM1_CLK_HZ: u64 = 1_500_000;
const YM2_CLK_HZ: u64 = 3_000_000;

const SIDEPCKT_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

// ---------------------------------------------------------------------------
// ROM Set Descriptors (3 sets: sidepckt, sidepcktj, sidepcktb)
// ---------------------------------------------------------------------------

static SIDEPCKT_MAIN: &[RomEntry] = &[RomEntry {
    name: "dh00-e.3c",
    size: 0x10000,
    crc32: 0x251b_316e,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static SIDEPCKT_AUDIO: &[RomEntry] = &[RomEntry {
    name: "dh04.3h",
    size: 0x8000,
    crc32: 0xd076_e62e,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];
static SIDEPCKT_MCU: &[RomEntry] = &[RomEntry {
    name: "dh-e.6d",
    size: 0x1000,
    crc32: 0x0065_4574,
    offset: 0x0000,
    flags: RomFlags::BAD_DUMP,
}];
static SIDEPCKT_CHARS: &[RomEntry] = &[
    RomEntry {
        name: "dh07-e.13k",
        size: 0x8000,
        crc32: 0x9d6f_7969,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dh06-e.13j",
        size: 0x8000,
        crc32: 0x580e_4e43,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dh05-e.13h",
        size: 0x8000,
        crc32: 0x05ab_71d2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static SIDEPCKT_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "dh01.14a",
        size: 0x8000,
        crc32: 0xa2cd_fbea,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dh02.15a",
        size: 0x8000,
        crc32: 0xeeb5_c3e7,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dh03.17a",
        size: 0x8000,
        crc32: 0x8e18_d21d,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static SIDEPCKT_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "dh-09.16l",
        size: 0x0100,
        crc32: 0xce04_9b4f,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dh-08.15l",
        size: 0x0100,
        crc32: 0xcdf2_180f,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
];
static SIDEPCKT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: SIDEPCKT_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: SIDEPCKT_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x01000, fill_byte: 0xFF, entries: SIDEPCKT_MCU },
    RomRegionDesc { name: "chars", total_size: 0x18000, fill_byte: 0x00, entries: SIDEPCKT_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: SIDEPCKT_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00200, fill_byte: 0x00, entries: SIDEPCKT_PROMS },
];
static SIDEPCKT_DESC: RomSetDesc = RomSetDesc {
    shortname: "sidepckt",
    parent: None,
    bios: None,
    description: "Side Pocket (World)",
    year: "1986",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SIDEPCKT_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SIDEPCKT_REGIONS,
};

static SIDEPCKTJ_MAIN: &[RomEntry] = &[RomEntry {
    name: "dh00-1.3c",
    size: 0x10000,
    crc32: 0xa66b_c28d,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static SIDEPCKTJ_AUDIO: &[RomEntry] = &[RomEntry {
    name: "dh04_6-19.3h",
    size: 0x8000,
    crc32: 0x053f_f83a,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];
static SIDEPCKTJ_MCU: &[RomEntry] = &[RomEntry {
    name: "dh.6d",
    size: 0x1000,
    crc32: 0xf7e0_99b6,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static SIDEPCKTJ_CHARS: &[RomEntry] = &[
    RomEntry {
        name: "dh07.13k",
        size: 0x8000,
        crc32: 0x7d0c_e858,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dh06.13j",
        size: 0x8000,
        crc32: 0xb86d_df72,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dh05.13h",
        size: 0x8000,
        crc32: 0xdf6f_94f2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static SIDEPCKTJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: SIDEPCKTJ_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: SIDEPCKTJ_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x01000, fill_byte: 0xFF, entries: SIDEPCKTJ_MCU },
    RomRegionDesc { name: "chars", total_size: 0x18000, fill_byte: 0x00, entries: SIDEPCKTJ_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: SIDEPCKT_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00200, fill_byte: 0x00, entries: SIDEPCKT_PROMS },
];
static SIDEPCKTJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "sidepcktj",
    parent: Some("sidepckt"),
    bios: None,
    description: "Side Pocket (Japan, Cocktail)",
    year: "1986",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SIDEPCKT_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SIDEPCKTJ_REGIONS,
};

static SIDEPCKTB_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "sp_09.bin",
        size: 0x4000,
        crc32: 0x3c6f_e54b,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sp_08.bin",
        size: 0x8000,
        crc32: 0x347f_81cd,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static SIDEPCKTB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: SIDEPCKTB_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: SIDEPCKT_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x18000, fill_byte: 0x00, entries: SIDEPCKT_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: SIDEPCKT_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00200, fill_byte: 0x00, entries: SIDEPCKT_PROMS },
];
static SIDEPCKTB_DESC: RomSetDesc = RomSetDesc {
    shortname: "sidepcktb",
    parent: Some("sidepckt"),
    bios: None,
    description: "Side Pocket (bootleg)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SIDEPCKT_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SIDEPCKTB_REGIONS,
};

/// All static ROM set descriptors for the `sidepckt` board family.
pub static ROM_SETS: &[&RomSetDesc] = &[&SIDEPCKT_DESC, &SIDEPCKTJ_DESC, &SIDEPCKTB_DESC];

// ---------------------------------------------------------------------------
// Palette & Graphics Decoding
// ---------------------------------------------------------------------------

fn build_sidepckt_palette(proms: &[u8]) -> Palette {
    let mut pal = Palette::new(256);
    for i in 0..256usize {
        let rg = proms.get(i).copied().unwrap_or(0);
        let b_raw = proms.get(i + 0x100).copied().unwrap_or(0);
        // Side Pocket PROM layout: bits 4..7 = R, bits 0..3 = G, second PROM bits 0..3 = B.
        let r = deco_rmc3_channel((rg >> 4) & 0x0F);
        let g = deco_rmc3_channel(rg & 0x0F);
        let b = deco_rmc3_channel(b_raw & 0x0F);
        pal.set_rgb(i, r, g, b);
    }
    pal
}

#[allow(clippy::too_many_arguments)]
fn decode_gfx_count(
    rom: &[u8],
    width: usize,
    height: usize,
    count: usize,
    plane_offsets: &[usize],
    x_offsets: &[usize],
    y_offsets: &[usize],
    char_inc: usize,
) -> DecodedGfx {
    let planes = plane_offsets.len();
    let tile_pixels = width * height;
    let mut pixels = vec![0u8; count * tile_pixels];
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

fn decode_chars(rom: &[u8]) -> DecodedGfx {
    let planes = [0, 0x8000 * 8, 0x10000 * 8];
    let xoff = [0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56];
    decode_gfx_count(rom, 8, 8, 2048, &planes, &xoff, &yoff, 8 * 8)
}

fn decode_sprites(rom: &[u8]) -> DecodedGfx {
    let planes = [0, 0x8000 * 8, 0x10000 * 8];
    let xoff = [128, 129, 130, 131, 132, 133, 134, 135, 0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    decode_gfx_count(rom, 16, 16, 1024, &planes, &xoff, &yoff, 32 * 8)
}

#[inline]
fn pad_with_stick(input: &FrameInput, player: usize) -> u16 {
    let mut bits = input.pads[player].0;
    let lx = input.axes[player][0];
    let ly = input.axes[player][1];
    const DEADZONE: i16 = 8192;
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

#[inline]
fn frame_audio_samples(sample_rate: u32, refresh_hz: f64, frac_num: &mut u64) -> usize {
    let denom = (refresh_hz * 1_000_000.0).round().max(1.0) as u64;
    let total = u64::from(sample_rate) * 1_000_000 + *frac_num;
    let count = total / denom;
    *frac_num = total % denom;
    count as usize
}

// ---------------------------------------------------------------------------
// Hardware State & Bus Adapters
// ---------------------------------------------------------------------------

struct SidepcktHw {
    desc: &'static RomSetDesc,
    has_mcu: bool,

    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    chars: DecodedGfx,
    sprites: DecodedGfx,
    palette: Palette,

    main_ram: [u8; 0x1000],
    videoram: [u8; 0x400],
    colorram: [u8; 0x400],
    spriteram: [u8; 0x100],
    audio_ram: [u8; 0x1000],

    scroll_y: u8,
    sound_latch: u8,
    sound_nmi_pending: bool,

    // Protection i8751 MCU bridge latches
    mcu_p1: u8,
    mcu_p2: u8,
    mcu_p3: u8,
    mcu_int0: bool,
    main_firq: bool,
    mcu_cyc_rem: u32,

    ym1: Ym2203,
    ym2: Opl,
    ym1_clk_acc: u64,
    ym2_clk_acc: u64,
    ym1_buf: Vec<i16>,
    ym2_buf: Vec<i16>,
    mixer: AudioMixer,
    audio_frac: u64,

    input: FrameInput,
    dsw1_base: u8,
    dsw2_base: u8,
    cpu_speed_percent: u32,
    screen: DecoScreen,
}

impl SidepcktHw {
    fn read_p1(&self) -> u8 {
        let p1 = pad_with_stick(&self.input, 0);
        let p2 = self.input.pads[1].0;
        let mut v = 0xFFu8;
        if (p1 & ArcadePad::RIGHT) != 0 {
            v &= !0x01;
        }
        if (p1 & ArcadePad::LEFT) != 0 {
            v &= !0x02;
        }
        if (p1 & ArcadePad::UP) != 0 {
            v &= !0x04;
        }
        if (p1 & ArcadePad::DOWN) != 0 {
            v &= !0x08;
        }
        if (p1 & ArcadePad::BTN1) != 0 {
            v &= !0x10;
        }
        if (p1 & ArcadePad::BTN2) != 0 {
            v &= !0x20;
        }
        if (p1 & ArcadePad::START) != 0 {
            v &= !0x40;
        }
        if (p2 & ArcadePad::START) != 0 {
            v &= !0x80;
        }
        v
    }

    fn read_p2(&self) -> u8 {
        let p2 = pad_with_stick(&self.input, 1);
        let p1_raw = self.input.pads[0].0;
        let p2_raw = self.input.pads[1].0;
        let mut v = 0xFFu8;
        if (p2 & ArcadePad::RIGHT) != 0 {
            v &= !0x01;
        }
        if (p2 & ArcadePad::LEFT) != 0 {
            v &= !0x02;
        }
        if (p2 & ArcadePad::UP) != 0 {
            v &= !0x04;
        }
        if (p2 & ArcadePad::DOWN) != 0 {
            v &= !0x08;
        }
        if (p2 & ArcadePad::BTN1) != 0 {
            v &= !0x10;
        }
        if (p2 & ArcadePad::BTN2) != 0 {
            v &= !0x20;
        }
        if (p2_raw & ArcadePad::COIN) != 0 {
            v &= !0x40;
        }
        if (p1_raw & ArcadePad::COIN) != 0 {
            v &= !0x80;
        }
        v
    }

    fn read_dsw1(&self) -> u8 {
        if self.input.dip_a != 0 { self.input.dip_a } else { self.dsw1_base }
    }

    fn read_dsw2(&self) -> u8 {
        let mut v = if self.input.dip_b != 0 { self.input.dip_b } else { self.dsw2_base };
        if self.input.pads[0].has(ArcadePad::SERVICE) || self.input.service_active {
            v &= !0x40;
        }
        v
    }

    fn main_read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.main_ram[usize::from(addr)],
            0x1000..=0x17FF => self.videoram[usize::from(addr & 0x3FF)],
            0x1800..=0x1FFF => self.colorram[usize::from(addr & 0x3FF)],
            0x2000..=0x20FF => self.spriteram[usize::from(addr - 0x2000)],
            0x3000 => self.read_p1(),
            0x3001 => self.read_p2(),
            0x3002 => self.read_dsw1(),
            0x3003 => self.read_dsw2(),
            0x300C => self.scroll_y,
            0x3014 if self.has_mcu => self.mcu_p1,
            0x4000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x0FFF => self.main_ram[usize::from(addr)] = val,
            0x1000..=0x17FF => self.videoram[usize::from(addr & 0x3FF)] = val,
            0x1800..=0x1FFF => self.colorram[usize::from(addr & 0x3FF)] = val,
            0x2000..=0x20FF => self.spriteram[usize::from(addr - 0x2000)] = val,
            0x2100..=0x24FF => {} // unused spriteram area written at boot
            0x3004 => {
                self.sound_latch = val;
                self.sound_nmi_pending = true;
            }
            0x300C => self.scroll_y = val & 0x3F,
            0x3018 if self.has_mcu => {
                self.mcu_p2 = val;
                self.mcu_int0 = true;
            }
            _ => {}
        }
    }

    fn audio_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.audio_ram[usize::from(addr)],
            0x3000 => {
                self.sound_nmi_pending = false;
                self.sound_latch
            }
            0x8000..=0xFFFF => self.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn audio_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x0FFF => self.audio_ram[usize::from(addr)] = val,
            0x1000..=0x1001 => self.ym1.write_port((addr & 1) as u8, val),
            0x2000..=0x2001 => self.ym2.write_port((addr & 1) as u8, val),
            _ => {}
        }
    }

    fn step_sound_chips(&mut self, ym1_clks: u64, ym2_clks: u64, render_audio: bool) {
        self.ym1_clk_acc += ym1_clks;
        loop {
            let cps = u64::from(self.ym1.clocks_per_sample());
            if self.ym1_clk_acc < cps {
                break;
            }
            self.ym1_clk_acc -= cps;
            if render_audio {
                self.ym1_buf.push(half(
                    self.ym1.step_sample_mixed(route(0.25, YM2203_FM), route(0.25, YM2203_SSG)),
                ));
            } else {
                self.ym1.step_timers_only(1);
            }
        }

        self.ym2_clk_acc += ym2_clks;
        let opl_cps = u64::from(self.ym2.clocks_per_sample());
        while self.ym2_clk_acc >= opl_cps {
            self.ym2_clk_acc -= opl_cps;
            if render_audio {
                self.ym2_buf.push(self.ym2.step_sample());
            } else {
                self.ym2.step_timers_only(1);
            }
        }
    }

    fn draw_bg_layer(&mut self, front_layer: bool) {
        let scrolly = i32::from(self.scroll_y & 0x3F);
        for sy in 0..SCREEN_H as i32 {
            let map_y = ((sy + VIS_Y0 + scrolly) & 0xFF) as usize;
            let row = (map_y >> 3) & 0x1F;
            let py = map_y & 7;
            for sx in 0..SCREEN_W as i32 {
                // TILEMAP_FLIPX + per-tile TILE_FLIPX mirrors columns (`31 - col`) while keeping px unflipped.
                let col = 31 - ((sx as usize) >> 3);
                let px = (sx as usize) & 7;
                let ti = row * 32 + col;
                let attr = self.colorram[ti];
                let group = (attr & 0x80) != 0;
                let code = usize::from(self.videoram[ti]) | (usize::from(attr & 0x07) << 8);
                let color = usize::from(((attr & 0x10) >> 3) | ((attr & 0x20) >> 5));
                let pen = self.chars.tile(code)[py * 8 + px];

                let visible = if front_layer {
                    // Layer 0: group 0 completely transparent, group 1 draws pens 1..7
                    group && pen != 0
                } else {
                    // Layer 1: group 0 draws all pens 0..7, group 1 draws pen 0 only
                    !group || pen == 0
                };
                if visible {
                    let pal_idx = 128 + (color << 3) + usize::from(pen);
                    self.screen.set_pixel(sx as u32, sy as u32, self.palette.get(pal_idx));
                }
            }
        }
    }

    fn draw_sprites(&mut self) {
        for offs in (0..0x100usize).step_by(4) {
            let attr = self.spriteram[offs | 1];
            let code = (usize::from(attr & 0x03) << 8) | usize::from(self.spriteram[offs | 3]);
            let color = usize::from((attr & 0xF0) >> 4);
            let sx = i32::from(self.spriteram[offs | 2]) - 2;
            let sy = i32::from(self.spriteram[offs]);
            let fx = (attr & 0x08) != 0;
            let fy = (attr & 0x04) != 0;
            self.blit_sprite(code, color, fx, fy, sx, sy);
            self.blit_sprite(code, color, fx, fy, sx - 256, sy);
        }
    }

    fn blit_sprite(&mut self, code: usize, color: usize, fx: bool, fy: bool, sx: i32, sy: i32) {
        let tile = self.sprites.tile(code);
        if tile.is_empty() {
            return;
        }
        let pal_base = (color & 0x0F) << 3;
        for py in 0..16i32 {
            let screen_y = sy + py - VIS_Y0;
            if !(0..SCREEN_H as i32).contains(&screen_y) {
                continue;
            }
            let src_y = if fy { (15 - py) as usize } else { py as usize };
            let src_row = src_y * 16;
            for px in 0..16i32 {
                let screen_x = sx + px;
                if !(0..SCREEN_W as i32).contains(&screen_x) {
                    continue;
                }
                let src_x = if fx { (15 - px) as usize } else { px as usize };
                let pen = tile[src_row + src_x];
                if pen != 0 {
                    self.screen.set_pixel(
                        screen_x as u32,
                        screen_y as u32,
                        self.palette.get(pal_base + usize::from(pen)),
                    );
                }
            }
        }
    }

    fn render_frame(&mut self) {
        self.screen.clear([0, 0, 0, 0xFF]);
        self.draw_bg_layer(false);
        self.draw_sprites();
        self.draw_bg_layer(true);
    }
}

struct MainBus<'a>(&'a mut SidepcktHw);

impl M6809Bus for MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.main_read(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.0.main_write(addr, val);
    }
}

struct AudioBus<'a>(&'a mut SidepcktHw);

impl Bus6502 for AudioBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.audio_read(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.0.audio_write(addr, val);
    }

    fn nmi(&mut self) -> bool {
        self.0.sound_nmi_pending
    }

    fn irq(&mut self) -> bool {
        self.0.ym2.irq()
    }
}

struct McuBus<'a>(&'a mut SidepcktHw);

impl Mcs51Bus for McuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.0.mcu_rom.get(usize::from(address & 0x0FFF)).copied().unwrap_or(0xFF)
    }

    fn read_port(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        match port {
            2 => self.0.mcu_p2,
            _ => latch,
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        match port {
            1 => self.0.mcu_p1 = value,
            3 => {
                let prev = self.0.mcu_p3;
                if (value & 0x01) == 0 && (prev & 0x01) != 0 {
                    self.0.main_firq = true;
                }
                if (value & 0x01) != 0 && (prev & 0x01) == 0 {
                    self.0.main_firq = false;
                }
                if (value & 0x02) == 0 && (prev & 0x02) != 0 {
                    self.0.mcu_int0 = false;
                }
                self.0.mcu_p3 = value;
            }
            _ => {}
        }
    }

    fn int0(&mut self, _at: u64) -> bool {
        self.0.mcu_int0
    }
}

// ---------------------------------------------------------------------------
// Driver Struct & Trait Implementation
// ---------------------------------------------------------------------------

/// Complete Data East Side Pocket arcade board driver.
pub struct SidepcktDriver {
    main_cpu: M6809Cpu,
    audio_cpu: Cpu6502,
    mcu_cpu: Mcs51Cpu,
    hw: SidepcktHw,
}

impl SidepcktDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let mcu_rom = rom_set.region("mcu").map(ToOwned::to_owned).unwrap_or_default();
        let has_mcu = !mcu_rom.is_empty();
        let chars = decode_chars(rom_set.require_region("chars")?);
        let sprites = decode_sprites(rom_set.require_region("sprites")?);
        let palette = build_sidepckt_palette(rom_set.require_region("proms")?);

        let hw = SidepcktHw {
            desc,
            has_mcu,
            main_rom,
            audio_rom,
            mcu_rom,
            chars,
            sprites,
            palette,
            main_ram: [0; 0x1000],
            videoram: [0; 0x400],
            colorram: [0; 0x400],
            spriteram: [0; 0x100],
            audio_ram: [0; 0x1000],
            scroll_y: 0,
            sound_latch: 0,
            sound_nmi_pending: false,
            mcu_p1: 0,
            mcu_p2: 0,
            mcu_p3: 0xFF,
            mcu_int0: false,
            main_firq: false,
            mcu_cyc_rem: 0,
            ym1: Ym2203::new(),
            ym2: Opl::ym3526(),
            ym1_clk_acc: 0,
            ym2_clk_acc: 0,
            ym1_buf: Vec::with_capacity(512),
            ym2_buf: Vec::with_capacity(1024),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_frac: 0,
            input: FrameInput::default(),
            dsw1_base: 0,
            dsw2_base: 0,
            cpu_speed_percent: config.cpu_speed_percent,
            screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        };

        let mut driver = Self {
            main_cpu: M6809Cpu::new(),
            audio_cpu: Cpu6502::new(Cpu6502Variant::Nmos),
            mcu_cpu: Mcs51Cpu::new(Mcs51Model::I8751),
            hw,
        };
        driver.apply_config(config);
        driver.reset();
        Ok(driver)
    }

    fn advance_mcu(&mut self, main_cycles: u32) {
        if !self.hw.has_mcu {
            return;
        }
        // 8 MHz osc / 12 = 666.67 kHz machine cycles = exact 1/3 of 2 MHz main 6809 E-clock.
        let total = self.hw.mcu_cyc_rem + main_cycles;
        let mcu_cycles = total / 3;
        self.hw.mcu_cyc_rem = total % 3;
        if mcu_cycles > 0 {
            let target = self.mcu_cpu.cycles().wrapping_add(u64::from(mcu_cycles));
            let mut bus = McuBus(&mut self.hw);
            self.mcu_cpu.run(&mut bus, target);
        }
    }
}

/// Instantiates a Data East Side Pocket board driver.
///
/// # Errors
/// Returns an error if required ROM regions are missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SidepcktDriver::new(rom_set, config)?))
}

impl ArcadeDriver for SidepcktDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.hw.desc
    }

    fn hardware_summary(&self) -> String {
        if self.hw.has_mcu {
            "MC6809E @ 2.00 MHz + i8751 MCU + 6502 @ 1.50 MHz, YM2203 + YM3526, 256x224".to_string()
        } else {
            "MC6809E @ 2.00 MHz + 6502 @ 1.50 MHz, YM2203 + YM3526, 256x224".to_string()
        }
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.cpu_speed_percent = config.cpu_speed_percent;
        // DSW1 default: 0xFF (1C/1C Coin A, 1C/2C Coin B, demo sounds on)
        let dsw1 = 0xFFu8;
        // DSW2 default: 0xFB (Slow timer = 3, 3 lives = 0x08, 10k bonus = 0x30, service inactive = 0x40, unused = 0x80)
        let timer_bits: u8 = match config.difficulty {
            Difficulty::Easiest | Difficulty::Easy | Difficulty::Default => 0x03,
            Difficulty::Normal => 0x02,
            Difficulty::Hard | Difficulty::Hardest => 0x01,
        };
        let dsw2 = 0xF8 | timer_bits;
        self.hw.dsw1_base = if config.dip_a != 0 { config.dip_a } else { dsw1 };
        self.hw.dsw2_base = if config.dip_b != 0 { config.dip_b } else { dsw2 };
    }

    fn reset(&mut self) {
        self.hw.main_ram.fill(0);
        self.hw.videoram.fill(0);
        self.hw.colorram.fill(0);
        self.hw.spriteram.fill(0);
        self.hw.audio_ram.fill(0);
        self.hw.scroll_y = 0;
        self.hw.sound_latch = 0;
        self.hw.sound_nmi_pending = false;
        self.hw.mcu_p1 = 0;
        self.hw.mcu_p2 = 0;
        self.hw.mcu_p3 = 0xFF;
        self.hw.mcu_int0 = false;
        self.hw.main_firq = false;
        self.hw.mcu_cyc_rem = 0;
        self.hw.ym1.reset();
        self.hw.ym2.reset();
        self.hw.ym1_clk_acc = 0;
        self.hw.ym2_clk_acc = 0;
        self.hw.ym1_buf.clear();
        self.hw.ym2_buf.clear();
        self.hw.mixer.reset();
        self.hw.audio_frac = 0;

        self.main_cpu.set_irq(false);
        self.main_cpu.set_firq(false);
        self.main_cpu.set_nmi(false);
        {
            let mut bus = MainBus(&mut self.hw);
            self.main_cpu.reset(&mut bus);
        }
        self.audio_cpu.reset();
        self.mcu_cpu.reset();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.input = *input;
        self.hw.ym1_buf.clear();
        self.hw.ym2_buf.clear();

        let ym1_frame_clk = (YM1_CLK_HZ as f64 / REFRESH_HZ).round() as u64;
        let ym2_frame_clk = (YM2_CLK_HZ as f64 / REFRESH_HZ).round() as u64;

        // 58 Hz frames start at VBLANK, which drives `/NMI` for 2500 us (`sidepckt.cpp`); at power on
        // the line is not yet driven. Each CPU runs on its own clock.
        let main_clock = MAIN_E_HZ * u64::from(self.hw.cpu_speed_percent.clamp(25, 400)) / 100;
        let (main_start, main_end) =
            crate::frame::bounds_rate(self.main_cpu.cycles(), main_clock, 58, 1);
        let (audio_start, audio_end) =
            crate::frame::bounds_rate(self.audio_cpu.cycles(), AUDIO_HZ, 58, 1);
        let lines = TOTAL_SCANLINES as i64;
        let vblank_lines = lines * 2500 * 58 / 1_000_000;
        let mut ym1_done = 0u64;
        let mut ym2_done = 0u64;

        for line in 0..TOTAL_SCANLINES {
            let l = line as i64;
            self.main_cpu.set_nmi(main_start >= 0 && l < vblank_lines);

            let step_idx = (line + 1) as u64;
            let main_target =
                (main_start + (main_end as i64 - main_start) * (l + 1) / lines) as u64;
            let audio_target =
                (audio_start + (audio_end as i64 - audio_start) * (l + 1) / lines) as u64;
            let ym1_target = (ym1_frame_clk * step_idx) / (TOTAL_SCANLINES as u64);
            let ym2_target = (ym2_frame_clk * step_idx) / (TOTAL_SCANLINES as u64);

            while self.main_cpu.cycles() < main_target {
                self.main_cpu.set_firq(self.hw.main_firq);
                let c = {
                    let mut bus = MainBus(&mut self.hw);
                    self.main_cpu.step(&mut bus)
                };
                // Keep i8751 MCU tightly synchronized with main 6809.
                self.advance_mcu(c);
            }

            self.hw.step_sound_chips(ym1_target - ym1_done, ym2_target - ym2_done, render_audio);
            ym1_done = ym1_target;
            ym2_done = ym2_target;

            while self.audio_cpu.cycles() < audio_target {
                let mut bus = AudioBus(&mut self.hw);
                self.audio_cpu.step(&mut bus);
            }
        }

        if render_video {
            self.hw.render_frame();
        }

        let out_frames =
            frame_audio_samples(self.hw.mixer.sample_rate(), REFRESH_HZ, &mut self.hw.audio_frac);
        self.hw.mixer.begin_frame(out_frames);
        if render_audio {
            self.hw.mixer.mix_resampled_mono(&self.hw.ym1_buf, DOUBLE);
            self.hw.mixer.mix_resampled_mono(&self.hw.ym2_buf, route(1.0, OPL));
        }
        self.hw.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.hw.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.hw.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }

    fn set_firmware_override(&mut self, bytes: Vec<u8>) {
        if !bytes.is_empty() {
            self.hw.mcu_rom = bytes;
            self.hw.has_mcu = true;
            self.mcu_cpu.reset();
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SDPK", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.mcu_cpu.state(io);
            self.hw.main_ram.state(io);
            self.hw.videoram.state(io);
            self.hw.colorram.state(io);
            self.hw.spriteram.state(io);
            self.hw.audio_ram.state(io);
            self.hw.scroll_y.state(io);
            self.hw.sound_latch.state(io);
            self.hw.sound_nmi_pending.state(io);
            self.hw.mcu_p1.state(io);
            self.hw.mcu_p2.state(io);
            self.hw.mcu_p3.state(io);
            self.hw.mcu_int0.state(io);
            self.hw.main_firq.state(io);
            self.hw.mcu_cyc_rem.state(io);
            self.hw.ym1.state(io);
            self.hw.ym2.state(io);
            self.hw.ym1_clk_acc.state(io);
            self.hw.ym2_clk_acc.state(io);
            self.hw.mixer.state(io);
            self.hw.audio_frac.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rom_sets_count_and_mcu_presence() {
        assert_eq!(ROM_SETS.len(), 3);
        for desc in ROM_SETS {
            assert_eq!(desc.driver_id, DRIVER_ID);
        }
        assert!(SIDEPCKT_DESC.regions.iter().any(|r| r.name == "mcu"));
        assert!(SIDEPCKTJ_DESC.regions.iter().any(|r| r.name == "mcu"));
        assert!(!SIDEPCKTB_DESC.regions.iter().any(|r| r.name == "mcu"));
    }

    #[test]
    fn palette_uses_high_nibble_red_and_low_nibble_green() {
        let mut prom = vec![0u8; 0x200];
        prom[0] = 0xF0; // R = 0xF, G = 0x0
        prom[0x100] = 0x00; // B = 0x0
        let pal = build_sidepckt_palette(&prom);
        assert_eq!(pal.get(0), [0xFF, 0x00, 0x00, 0xFF]);
    }
}
