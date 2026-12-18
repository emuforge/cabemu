//! Seibu Kaihatsu *Metal Freezer* (`metlfrzr`) arcade board driver.
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/seibu/metlfrzr.cpp` [BSD-3-Clause]):
//! - Main CPU: Zilog Z80 at 6.0 MHz (`12 MHz / 2`) with address-dependent
//!   opcode/data bit-swap encryption on `0x0000..=0x7FFF` and 4x 16 KiB banked
//!   ROM at `0x8000..=0xBFFF`.
//! - Sound subsystem: Toshiba T5182 sound MCU + Yamaha YM2151 OPM at
//!   `14.318181 MHz / 4` (`3.579545 MHz`), communicating through 128-byte
//!   shared RAM (`0xD400..=0xD47F`) and hardware semaphores (`0xD710..=0xD713`).
//! - Video: `256x224` visible (`256x256` total, `visarea 0..256 x 16..240`,
//!   `Rotate270`) at `60.0 Hz`; 2-bank 8x8 4bpp scrollable background tilemap
//!   with optional row-0..7 fixed HUD split; 2-bank 16x16 4bpp sprites from
//!   `0xFE00..=0xFFFF`; 512-entry `xBGR_444` palette RAM (`0xD000..=0xD3FF`).

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{bitswap8, blit_tile, decode_gfx_layout, xbgr444_to_rgba};
use super::t5182::{T5182, T5182_BIOS_NAME, T5182_CPU_REGION, T5182_GAIN_ROUTE_HALF};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier for Seibu *Metal Freezer* hardware.
pub const DRIVER_ID: &str = "seibu_metlfrzr";

/// Driver factory registered in the static `cab-drivers` catalog.
pub const DRIVER_FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Seibu Kaihatsu Metal Freezer (Z80 + T5182)",
    create: create_driver,
};

/// Visible framebuffer width.
const SCREEN_W: u32 = 256;
/// Visible framebuffer height (`visarea 16..240`).
const SCREEN_H: u32 = 224;
/// Vertical visible-area start offset in hardware pixels.
const VIS_Y0: i32 = 16;
/// Vertical refresh rate in Hz.
const REFRESH_HZ: f64 = 60.0;
/// Main Z80 clock frequency in Hz (`12 MHz / 2`).
const MAIN_CLOCK_HZ: u64 = 6_000_000;
/// Toshiba T5182 / YM2151 clock frequency in Hz (`14.318181 MHz / 4`).
const SOUND_CLOCK_HZ: u32 = 3_579_545;
/// Total scanlines per video frame.
const TOTAL_SCANLINES: usize = 256;

const SCREEN_SPEC: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

// ---------------------------------------------------------------------------
// ROM set descriptors (exact MAME mame0289 CRCs, sizes, and offsets)
// ---------------------------------------------------------------------------

static METLFRZR_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "1.15j",
        size: 0x08000,
        crc32: 0xF59B_5FA2,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.14j",
        size: 0x10000,
        crc32: 0x21EC_C248,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static METLFRZR_T5182_EXT: &[RomEntry] = &[RomEntry {
    name: "3.4h",
    size: 0x8000,
    crc32: 0x36F8_8E54,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static METLFRZR_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "10.5a",
        size: 0x10000,
        crc32: 0x3313_E74A,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "12.7a",
        size: 0x10000,
        crc32: 0x6DA5_FDA9,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
];

static METLFRZR_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "11.6a",
        size: 0x10000,
        crc32: 0xFA64_90B8,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "13.9a",
        size: 0x10000,
        crc32: 0xA4F6_89EC,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
];

static METLFRZR_SPRITES1: &[RomEntry] = &[
    RomEntry {
        name: "14.13a",
        size: 0x10000,
        crc32: 0xA9CD_5225,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "16.11a",
        size: 0x10000,
        crc32: 0x92F2_CB49,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
];

static METLFRZR_SPRITES2: &[RomEntry] = &[
    RomEntry {
        name: "15.12a",
        size: 0x10000,
        crc32: 0xCE5C_4C8B,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "17.10a",
        size: 0x10000,
        crc32: 0x3FEC_33F7,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
];

static METLFRZR_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "n8s129a.7f",
        size: 0x0100,
        crc32: 0xC849_D60B,
        offset: 0x0000,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "n82s135n.9c",
        size: 0x0100,
        crc32: 0x7BBD_52DB,
        offset: 0x0100,
        flags: RomFlags::OPTIONAL,
    },
];

static METLFRZR_PLDS: &[RomEntry] = &[
    RomEntry {
        name: "pld3.14h.bin",
        size: 0x0149,
        crc32: 0x8183_F7F0,
        offset: 0x0000,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "pld8.4d.bin",
        size: 0x0149,
        crc32: 0xF1E3_5034,
        offset: 0x0180,
        flags: RomFlags::OPTIONAL,
    },
];

static METLFRZR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: METLFRZR_MAINCPU,
    },
    T5182_CPU_REGION,
    RomRegionDesc {
        name: "t5182:external",
        total_size: 0x8000,
        fill_byte: 0xFF,
        entries: METLFRZR_T5182_EXT,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: METLFRZR_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: METLFRZR_TILES2,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: METLFRZR_SPRITES1,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: METLFRZR_SPRITES2,
    },
    RomRegionDesc { name: "proms", total_size: 0x0200, fill_byte: 0x00, entries: METLFRZR_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x0300, fill_byte: 0x00, entries: METLFRZR_PLDS },
];

static ROM_METLFRZR: RomSetDesc = RomSetDesc {
    shortname: "metlfrzr",
    parent: None,
    bios: Some(T5182_BIOS_NAME),
    description: "Metal Freezer (Japan)",
    year: "1989",
    manufacturer: "Seibu Kaihatsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: METLFRZR_REGIONS,
};

/// All supported *Metal Freezer* ROM sets (1 parent, 0 clones).
pub const ROM_SETS: &[&RomSetDesc] = &[&ROM_METLFRZR];

// ---------------------------------------------------------------------------
// ROM decryption and graphics decoding
// ---------------------------------------------------------------------------

fn decrypt_main_rom(raw: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut data = vec![0xFFu8; 0x8000];
    let mut opcodes = vec![0xFFu8; 0x8000];
    let len = raw.len().min(0x8000);

    for a in 0..len {
        let mut op = raw[a];
        if ((a >> 5) & 1) != 0 && ((a >> 3) & 1) == 0 {
            op ^= 0x40;
        }
        if ((a >> 10) & 1) != 0 && ((a >> 9) & 1) == 0 && ((a >> 3) & 1) != 0 {
            op ^= 0x20;
        }
        if (((a >> 10) ^ (a >> 9)) & 1) != 0 && ((a >> 1) & 1) != 0 {
            op ^= 0x02;
        }
        if ((a >> 9) & 1) != 0 || ((a >> 5) & 1) == 0 || ((a >> 3) & 1) != 0 {
            op = bitswap8(op, 7, 6, 1, 4, 3, 2, 5, 0);
        }
        opcodes[a] = op;

        let mut d = raw[a];
        if ((a >> 5) & 1) != 0 {
            d ^= 0x40;
        }
        if ((a >> 9) & 1) != 0 || ((a >> 5) & 1) == 0 {
            d = bitswap8(d, 7, 6, 1, 4, 3, 2, 5, 0);
        }
        data[a] = d;
    }

    (data, opcodes)
}

fn decode_tiles(raw: &[u8]) -> Vec<u8> {
    let count = raw.len() / 32;
    decode_gfx_layout(
        raw,
        8,
        8,
        count,
        &[0, 4, 8, 12],
        &[19, 18, 17, 16, 3, 2, 1, 0],
        &[0, 32, 64, 96, 128, 160, 192, 224],
        32 * 8,
    )
}

fn decode_sprites(raw: &[u8]) -> Vec<u8> {
    let count = raw.len() / 128;
    decode_gfx_layout(
        raw,
        16,
        16,
        count,
        &[0, 4, 8, 12],
        &[0, 1, 2, 3, 16, 17, 18, 19, 512, 513, 514, 515, 528, 529, 530, 531],
        &[0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480],
        128 * 8,
    )
}

// ---------------------------------------------------------------------------
// Driver state and bus
// ---------------------------------------------------------------------------

struct MetlfrzrBus {
    decrypted_data: Vec<u8>,
    decrypted_opcodes: Vec<u8>,
    bank_rom: Vec<u8>,
    rom_bank: u8,
    vram: [u8; 0x1000],
    pal_lo: [u8; 0x200],
    pal_hi: [u8; 0x200],
    palette: [[u8; 4]; 0x200],
    video_regs: [u8; 0x20],
    ext_ram: [u8; 0x1800],
    work_ram: [u8; 0x1000],
    t5182: T5182,
    fg_tilebank: u8,
    rowscroll_enable: bool,
    p1: u8,
    p2: u8,
    start: u8,
    dsw1: u8,
    dsw2: u8,
    irq_pending: bool,
    irq_vector: u8,
}

impl MetlfrzrBus {
    #[inline]
    fn update_palette_entry(&mut self, idx: usize) {
        let raw = u16::from(self.pal_lo[idx]) | (u16::from(self.pal_hi[idx]) << 8);
        self.palette[idx] = xbgr444_to_rgba(raw);
    }

    fn rebuild_palette(&mut self) {
        for i in 0..0x200 {
            self.update_palette_entry(i);
        }
    }

    #[inline]
    fn read_banked(&self, address: u16) -> u8 {
        let off = usize::from(self.rom_bank & 3) * 0x4000 + usize::from(address - 0x8000);
        self.bank_rom.get(off).copied().unwrap_or(0xFF)
    }
}

impl Z80Bus for MetlfrzrBus {
    fn fetch(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => {
                self.decrypted_opcodes.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x8000..=0xBFFF => self.read_banked(address),
            0xF000..=0xFFFF => self.work_ram[usize::from(address - 0xF000)],
            _ => self.read(address, _at),
        }
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => {
                self.decrypted_data.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x8000..=0xBFFF => self.read_banked(address),
            0xC000..=0xCFFF => self.vram[usize::from(address - 0xC000)],
            0xD000..=0xD1FF => self.pal_lo[usize::from(address - 0xD000)],
            0xD200..=0xD3FF => self.pal_hi[usize::from(address - 0xD200)],
            0xD400..=0xD47F => self.t5182.sharedram_r((address & 0x7F) as u8),
            0xD600 => self.p1,
            0xD601 => self.p2,
            0xD602 => self.start,
            0xD603 => self.dsw1,
            0xD604 => self.dsw2,
            0xD711 => self.t5182.semaphore_snd_r(),
            0xD800..=0xEFFF => self.ext_ram[usize::from(address - 0xD800)],
            0xF000..=0xFFFF => self.work_ram[usize::from(address - 0xF000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xC000..=0xCFFF => self.vram[usize::from(address - 0xC000)] = value,
            0xD000..=0xD1FF => {
                let idx = usize::from(address - 0xD000);
                self.pal_lo[idx] = value;
                self.update_palette_entry(idx);
            }
            0xD200..=0xD3FF => {
                let idx = usize::from(address - 0xD200);
                self.pal_hi[idx] = value;
                self.update_palette_entry(idx);
            }
            0xD400..=0xD47F => self.t5182.sharedram_w((address & 0x7F) as u8, value),
            0xD600..=0xD61F => self.video_regs[usize::from(address - 0xD600)] = value,
            0xD700 => {
                self.fg_tilebank = (value & 0x10) >> 4;
                self.rom_bank = (value & 0x0C) >> 2;
                self.rowscroll_enable = (value & 0x02) != 0;
            }
            0xD710 => self.t5182.sound_irq_w(),
            0xD712 => self.t5182.semaphore_main_release_w(),
            0xD713 => self.t5182.semaphore_main_acquire_w(),
            0xD800..=0xEFFF => self.ext_ram[usize::from(address - 0xD800)] = value,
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
        self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq_pending = false;
        self.irq_vector
    }
}

struct MetlfrzrDriver {
    desc: &'static RomSetDesc,
    cpu: Z80Cpu,
    bus: MetlfrzrBus,
    tiles: [Vec<u8>; 2],
    sprites: [Vec<u8>; 2],
    fb: Framebuffer,
    mixer: AudioMixer,
    config: DriverConfig,
    cpu_cycle_rem: f64,
    snd_cycle_rem: f64,
    audio_sample_rem: f64,
}

impl MetlfrzrDriver {
    fn compute_dsw(&self, service_active: bool) -> (u8, u8) {
        // DSW1 factory default: Upright (0x00) | Service Off (0x02) | Flip Off (0x04) | 1C_1C Coin A (0x38) | 1C_1C Coin B (0xC0) = 0xFE
        let mut dsw1 = if self.config.dip_a != 0 { self.config.dip_a } else { 0xFE };
        if service_active {
            dsw1 &= !0x02;
        }
        // DSW2 factory default: Diff B (0x03) | Bonus 30k (0x0C) | 3 Lives (0x30) | Level Select Off (0x40) | Demo Sounds On (0x00) = 0x7F
        let mut dsw2 = if self.config.dip_b != 0 { self.config.dip_b } else { 0x7F };
        match self.config.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => dsw2 = (dsw2 & !0x03) | 0x02,
            Difficulty::Normal => dsw2 = (dsw2 & !0x03) | 0x03,
            Difficulty::Hard => dsw2 = (dsw2 & !0x03) | 0x01,
            Difficulty::Hardest => dsw2 &= !0x03,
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

        // Bits 4 and 5 (START1, START2) are active HIGH; unknown DIP bits default HIGH.
        let mut start_byte = 0xCFu8;
        if p1.has(ArcadePad::START) {
            start_byte |= 0x10;
        }
        if p2.has(ArcadePad::START) {
            start_byte |= 0x20;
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
        self.fb.clear([0, 0, 0, 0xFF]);

        // Background tilemap (legacy_bg_draw from MAME metlfrzr.cpp)
        let tile_bank = usize::from(self.bus.fg_tilebank & 1);
        let tiles = &self.tiles[tile_bank];
        let vram_mask = (self.bus.vram.len() - 1) >> 1;
        let x_scroll_value = usize::from(self.bus.video_regs[0x17])
            + (usize::from(self.bus.video_regs[0x06] & 1) << 8);
        let x_scroll_base = (x_scroll_value >> 3) * 32;

        for count in 0..(32 * 33) {
            let y = count & 0x1F;
            let (mut tile_base, x_scroll_shift) = if y > 7 || !self.bus.rowscroll_enable {
                (count + x_scroll_base, (x_scroll_value & 7) as i32)
            } else {
                (count, 0)
            };
            tile_base &= vram_mask;
            let x = (count >> 5) as i32;

            let lo = usize::from(self.bus.vram[tile_base * 2]);
            let hi = self.bus.vram[tile_base * 2 + 1];
            let code = lo + (usize::from(hi & 0xF0) << 4);
            let color = usize::from(hi & 0x0F);

            blit_tile(
                &mut self.fb,
                tiles,
                8,
                8,
                code,
                x * 8 - x_scroll_shift,
                (y as i32) * 8 - VIS_Y0,
                false,
                false,
                0x100 + color * 16,
                &self.bus.palette,
                0x0F,
            );
        }

        // Sprites from work_ram[0xE00..0x1000] (top to bottom priority)
        let spr_base = &self.bus.work_ram[0xE00..0x1000];
        for count in (0..0x200).step_by(4).rev() {
            let attr = spr_base[count + 1];
            let spr_gfx = if (attr & 0x40) != 0 { &self.sprites[1] } else { &self.sprites[0] };
            let tile_bank = usize::from((attr & 0x30) >> 4);
            let code = usize::from(spr_base[count]) | (tile_bank << 8);
            let color = usize::from(attr & 0x0F);
            let y = i32::from(spr_base[count + 2]);
            let mut x = i32::from(spr_base[count + 3]);
            if (attr & 0x80) != 0 {
                x -= 256;
            }

            blit_tile(
                &mut self.fb,
                spr_gfx,
                16,
                16,
                code,
                x,
                y - VIS_Y0,
                false,
                false,
                color * 16,
                &self.bus.palette,
                0x0F,
            );
        }
    }
}

impl ArcadeDriver for MetlfrzrDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Z80 @ 6.0 MHz, Toshiba T5182 + YM2151 @ 3.58 MHz, 256x224 @ 60 Hz".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.bus.t5182.begin_frame();

        let speed_scale = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        // 60 Hz frames of 256 lines start at VBLANK (line 240, `vblank_time` 0); the scanline
        // timer first fires at line 0, so line 240 raises nothing at power on.
        let frame_cycles = (MAIN_CLOCK_HZ as f64 * speed_scale / REFRESH_HZ).round() as i64;
        let (start, _) = crate::frame::bounds(self.cpu.cycles(), frame_cycles as u64);
        let snd_per_line = f64::from(SOUND_CLOCK_HZ) / (REFRESH_HZ * TOTAL_SCANLINES as f64);

        for l in 0..TOTAL_SCANLINES {
            let line = (240 + l) % TOTAL_SCANLINES;
            if line == 0 {
                self.bus.irq_pending = true;
                self.bus.irq_vector = 0xCF; // RST 08h (vblank-in)
            } else if line == 240 && start >= 0 {
                self.bus.irq_pending = true;
                self.bus.irq_vector = 0xD7; // RST 10h (vblank-out)
            }

            let target = (start + frame_cycles * (l as i64 + 1) / TOTAL_SCANLINES as i64) as u64;
            crate::trace::run_z80(&mut self.cpu, &mut self.bus, target);

            self.snd_cycle_rem += snd_per_line;
            let snd_steps = self.snd_cycle_rem as u32;
            self.snd_cycle_rem -= f64::from(snd_steps);
            if snd_steps > 0 {
                self.bus.t5182.step_cycles(snd_steps, render_audio);
            }
        }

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
        self.bus.rom_bank = 0;
        self.bus.vram.fill(0);
        self.bus.pal_lo.fill(0);
        self.bus.pal_hi.fill(0);
        self.bus.rebuild_palette();
        self.bus.video_regs.fill(0);
        self.bus.ext_ram.fill(0);
        self.bus.work_ram.fill(0);
        self.bus.t5182.reset();
        self.bus.fg_tilebank = 0;
        self.bus.rowscroll_enable = false;
        self.bus.irq_pending = false;
        self.bus.irq_vector = 0xCF;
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
        io.section(*b"MFRZ", 1, |io, _| {
            self.cpu.state(io);
            self.bus.rom_bank.state(io);
            self.bus.vram.state(io);
            self.bus.pal_lo.state(io);
            self.bus.pal_hi.state(io);
            self.bus.video_regs.state(io);
            self.bus.ext_ram.state(io);
            self.bus.work_ram.state(io);
            self.bus.t5182.state(io);
            self.bus.fg_tilebank.state(io);
            self.bus.rowscroll_enable.state(io);
            self.bus.p1.state(io);
            self.bus.p2.state(io);
            self.bus.start.state(io);
            self.bus.dsw1.state(io);
            self.bus.dsw2.state(io);
            self.bus.irq_pending.state(io);
            self.bus.irq_vector.state(io);
            self.cpu_cycle_rem.state(io);
            self.snd_cycle_rem.state(io);
            self.audio_sample_rem.state(io);
            self.mixer.state(io);
            if io.loading() {
                self.bus.rebuild_palette();
            }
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
    let main_rom = rom_set.require_region("maincpu")?;
    let t5182_cpu = rom_set.region("t5182:cpu").unwrap_or(&[]).to_vec();
    let t5182_ext = rom_set.require_region("t5182:external")?.to_vec();
    let tiles1_raw = rom_set.require_region("tiles1")?;
    let tiles2_raw = rom_set.require_region("tiles2")?;
    let sprites1_raw = rom_set.require_region("sprites1")?;
    let sprites2_raw = rom_set.require_region("sprites2")?;

    let (decrypted_data, decrypted_opcodes) = decrypt_main_rom(main_rom);
    let bank_rom =
        if main_rom.len() > 0x10000 { main_rom[0x10000..].to_vec() } else { vec![0xFF; 0x10000] };

    let tiles = [decode_tiles(tiles1_raw), decode_tiles(tiles2_raw)];
    let sprites = [decode_sprites(sprites1_raw), decode_sprites(sprites2_raw)];
    let t5182 = T5182::new(SOUND_CLOCK_HZ, t5182_cpu, t5182_ext);

    let mut driver = MetlfrzrDriver {
        desc: rom_set.desc,
        cpu: crate::z80::power_on(),
        bus: MetlfrzrBus {
            decrypted_data,
            decrypted_opcodes,
            bank_rom,
            rom_bank: 0,
            vram: [0; 0x1000],
            pal_lo: [0; 0x200],
            pal_hi: [0; 0x200],
            palette: [[0, 0, 0, 0xFF]; 0x200],
            video_regs: [0; 0x20],
            ext_ram: [0; 0x1800],
            work_ram: [0; 0x1000],
            t5182,
            fg_tilebank: 0,
            rowscroll_enable: false,
            p1: 0xFF,
            p2: 0xFF,
            start: 0xCF,
            dsw1: 0xFE,
            dsw2: 0x7F,
            irq_pending: false,
            irq_vector: 0xCF,
        },
        tiles,
        sprites,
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
