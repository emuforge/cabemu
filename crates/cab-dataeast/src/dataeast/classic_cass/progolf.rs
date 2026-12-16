//! Data East 18 Holes Pro Golf (`progolf`) arcade board family driver.
//!
//! Covers both sets from audited MAME `mame0289` (`src/mame/dataeast/progolf.cpp`,
//! `deco222.cpp`, `decocpu6.cpp`, `BSD-3-Clause`):
//! - `progolf`: DECO 222 @ 1.324 MHz + MOS 6502 @ 441.5 kHz + 2x AY-3-8910 @ 1.324 MHz.
//! - `progolfa`: DECO CPU-6 @ 1.324 MHz + MOS 6502 @ 441.5 kHz + 2x AY-3-8910 @ 1.324 MHz.

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::Framebuffer;
use forge_6502::{Bus as Bus6502, Cpu as Cpu6502, Variant as Cpu6502Variant};
use forge_deco16::{Bus as Deco16Bus, Config as Deco16Config, Cpu as Deco16Cpu, DecryptorConfig};
use forge_state::{StateIo, Stateful};

use super::sound::DualAySynth;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Data East 18 Holes Pro Golf hardware.
pub const DRIVER_ID: &str = "progolf";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 256;
const REFRESH_HZ: f64 = 57.0;
const REFRESH_HZ_MILLI: u64 = 57_000;
const MAIN_HZ: u64 = 10_595_000 / 8; // 1_324_375 Hz
const AUDIO_HZ: u64 = 10_595_000 / 24; // 441_458 Hz
const SLICES_PER_FRAME: u32 = 256;

const PROGOLF_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

static PROGOLF_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "g4-m.2a",
        size: 0x1000,
        crc32: 0x8f06_ebc0,
        offset: 0xb000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g3-m.4a",
        size: 0x1000,
        crc32: 0x8101_b231,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g2-m.6a",
        size: 0x1000,
        crc32: 0xa4a0_d8dc,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g1-m.8a",
        size: 0x1000,
        crc32: 0x7490_32eb,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g0-m.9a",
        size: 0x1000,
        crc32: 0x8f8b_1e8e,
        offset: 0xf000,
        flags: RomFlags::NONE,
    },
];

static PROGOLF_AUDIO: &[RomEntry] = &[RomEntry {
    name: "g6-m.1b",
    size: 0x1000,
    crc32: 0x0c6f_adf5,
    offset: 0xf000,
    flags: RomFlags::NONE,
}];

static PROGOLF_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "g7-m.7a",
        size: 0x1000,
        crc32: 0x16b4_2975,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g8-m.9a",
        size: 0x1000,
        crc32: 0xcf3f_35da,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g9-m.10a",
        size: 0x1000,
        crc32: 0x7712_e248,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static PROGOLF_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "gcm.a14",
        size: 0x0020,
        crc32: 0x8259_e7db,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gbm.k4",
        size: 0x0020,
        crc32: 0x1ea3_319f,
        offset: 0x0020,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gam.k11",
        size: 0x0020,
        crc32: 0xb966_5de3,
        offset: 0x0040,
        flags: RomFlags::NONE,
    },
];

static PROGOLF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: PROGOLF_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: PROGOLF_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x3000, fill_byte: 0x00, entries: PROGOLF_GFX1 },
    RomRegionDesc { name: "proms", total_size: 0x0060, fill_byte: 0x00, entries: PROGOLF_PROMS },
];

static PROGOLF_DESC: RomSetDesc = RomSetDesc {
    shortname: "progolf",
    parent: None,
    bios: None,
    description: "18 Holes Pro Golf (set 1)",
    year: "1981",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: PROGOLF_SCREEN,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PROGOLF_REGIONS,
};

static PROGOLFA_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "g4-m.a3",
        size: 0x1000,
        crc32: 0x015a_08d9,
        offset: 0xb000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g3-m.a4",
        size: 0x1000,
        crc32: 0xc133_9da5,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g2-m.a6",
        size: 0x1000,
        crc32: 0xfafe_c36e,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g1-m.a8",
        size: 0x1000,
        crc32: 0x7490_32eb,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g0-m.a9",
        size: 0x1000,
        crc32: 0xa03c_533f,
        offset: 0xf000,
        flags: RomFlags::NONE,
    },
];

static PROGOLFA_AUDIO: &[RomEntry] = &[RomEntry {
    name: "g6-m.b1",
    size: 0x1000,
    crc32: 0x0c6f_adf5,
    offset: 0xf000,
    flags: RomFlags::NONE,
}];

static PROGOLFA_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "g7-m.a8",
        size: 0x1000,
        crc32: 0x16b4_2975,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g8-m.a9",
        size: 0x1000,
        crc32: 0xcf3f_35da,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g9-m.a10",
        size: 0x1000,
        crc32: 0x7712_e248,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static PROGOLFA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: PROGOLFA_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: PROGOLFA_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x3000, fill_byte: 0x00, entries: PROGOLFA_GFX1 },
    RomRegionDesc { name: "proms", total_size: 0x0060, fill_byte: 0x00, entries: PROGOLF_PROMS },
];

static PROGOLFA_DESC: RomSetDesc = RomSetDesc {
    shortname: "progolfa",
    parent: Some("progolf"),
    bios: None,
    description: "18 Holes Pro Golf (set 2)",
    year: "1981",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: PROGOLF_SCREEN,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PROGOLFA_REGIONS,
};

/// All ROM set descriptors for the `progolf` board family.
pub static ROM_SETS: &[&RomSetDesc] = &[&PROGOLF_DESC, &PROGOLFA_DESC];

/// Decodes 8x8 3bpp planar tiles for Pro Golf (`gfx_8x8x3_planar`).
fn decode_gfx1(raw: &[u8]) -> Vec<u8> {
    let plane_len = raw.len() / 3;
    let num_tiles = plane_len / 8;
    let mut out = vec![0u8; num_tiles * 64];
    for t in 0..num_tiles {
        for y in 0..8 {
            let b2 = raw[2 * plane_len + t * 8 + y];
            let b1 = raw[plane_len + t * 8 + y];
            let b0 = raw[t * 8 + y];
            let dst = t * 64 + y * 8;
            for x in 0..8 {
                let s = 7 - x;
                out[dst + x] = (((b2 >> s) & 1) << 2) | (((b1 >> s) & 1) << 1) | ((b0 >> s) & 1);
            }
        }
    }
    out
}

/// Decodes a Pro Golf color PROM byte into RGBA8888.
const fn decode_progolf_prom(byte: u8) -> [u8; 4] {
    let r = 0x21 * (byte & 1) + 0x47 * ((byte >> 1) & 1) + 0x97 * ((byte >> 2) & 1);
    let g = 0x21 * ((byte >> 3) & 1) + 0x47 * ((byte >> 4) & 1) + 0x97 * ((byte >> 5) & 1);
    let b = 0x47 * ((byte >> 6) & 1) + 0x97 * ((byte >> 7) & 1);
    [r, g, b, 0xFF]
}

/// Inner board hardware state borrowed by CPU bus adapters.
struct ProgolfHw {
    desc: &'static RomSetDesc,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    gfx1_raw: Vec<u8>,
    chars: Vec<u8>,
    num_chars: usize,
    palette: [[u8; 4]; 96],

    main_ram: Vec<u8>,  // 0x6000 bytes (0x0000..=0x5FFF)
    fbram: Vec<u8>,     // 0x6000 bytes (3 planes x 0x2000)
    videoram: Vec<u8>,  // 0x1000 bytes (0x8000..=0x8FFF)
    audio_ram: Vec<u8>, // 0x1000 bytes (0x0000..=0x0FFF)

    plane_select: u8,
    view0: u8,
    view1: u8,
    scrollx_lo: u8,
    scrollx_hi: u8,
    flip_screen: bool,
    sound_latch: u8,
    audio_irq: bool,
    main_nmi: bool,
    vblank: bool,

    synth: DualAySynth,
    input: FrameInput,
    dsw1_base: u8,
    dsw2_base: u8,
    cpu_speed_percent: u32,
    fb: Framebuffer,
}

impl ProgolfHw {
    fn charram_r(&self, off: usize) -> u8 {
        let mut res = 0u8;
        for plane in 0..3usize {
            if ((self.plane_select >> plane) & 1) != 0 {
                res |= self.fbram[off | (plane * 0x2000)];
            }
        }
        res
    }

    fn charram_w(&mut self, off: usize, data: u8) {
        for plane in 0..3usize {
            let idx = off | (plane * 0x2000);
            if self.plane_select == 0 {
                self.fbram[idx] = 0;
            } else if ((self.plane_select >> plane) & 1) != 0 {
                self.fbram[idx] = data;
            }
        }
    }

    fn video_bank_w(&mut self, data: u8) {
        self.plane_select = data & 0x07;
        let bank_select = (data & 0x40) != 0;
        let bank_number = (data >> 4) & 3;
        self.view0 = if bank_select { 0 } else { bank_number };
        self.view1 = if bank_select { bank_number } else { 0 };
    }

    fn read_p1(&self) -> u8 {
        let p = self.input.pads[0];
        let mut v = 0u8;
        if p.has(ArcadePad::LEFT) {
            v |= 0x01;
        }
        if p.has(ArcadePad::RIGHT) {
            v |= 0x02;
        }
        if p.has(ArcadePad::UP) {
            v |= 0x04;
        }
        if p.has(ArcadePad::DOWN) {
            v |= 0x08;
        }
        if p.has(ArcadePad::BTN1) {
            v |= 0x10;
        }
        if p.has(ArcadePad::START) {
            v |= 0x80;
        }
        v
    }

    fn read_p2(&self) -> u8 {
        let p = self.input.pads[1];
        let mut v = 0u8;
        if p.has(ArcadePad::RIGHT) {
            v |= 0x01;
        }
        if p.has(ArcadePad::LEFT) {
            v |= 0x02;
        }
        if p.has(ArcadePad::DOWN) {
            v |= 0x04;
        }
        if p.has(ArcadePad::UP) {
            v |= 0x08;
        }
        if p.has(ArcadePad::BTN1) {
            v |= 0x10;
        }
        if p.has(ArcadePad::START) {
            v |= 0x80;
        }
        v
    }

    fn read_coins(&self) -> u8 {
        let mut v = 0xC0u8;
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x40;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x80;
        }
        v
    }

    fn main_read(&self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x5FFF => self.main_ram[a],
            0x6000..=0x7FFF => self.charram_r(a - 0x6000),
            0x8000..=0x87FF => {
                let off = a - 0x8000;
                match self.view0 {
                    1 => self.gfx1_raw[off],
                    2 => self.gfx1_raw[0x1000 + off],
                    3 => self.gfx1_raw[0x2000 + off],
                    _ => self.videoram[off],
                }
            }
            0x8800..=0x8FFF => {
                let off = a - 0x8800;
                match self.view1 {
                    1 => self.gfx1_raw[0x0800 + off],
                    2 => self.gfx1_raw[0x1800 + off],
                    3 => self.gfx1_raw[0x2800 + off],
                    _ => self.videoram[0x0800 + off],
                }
            }
            0x9000 => self.read_coins(),
            0x9200 => self.read_p1(),
            0x9400 => self.read_p2(),
            0x9600 => u8::from(self.vblank) << 7,
            0x9800 => {
                let mut dsw1 =
                    if self.input.dip_a != 0 { self.input.dip_a } else { self.dsw1_base };
                if self.input.pads[0].has(ArcadePad::SERVICE) {
                    dsw1 |= 0x40;
                }
                if self.input.service_active {
                    dsw1 |= 0x80;
                }
                dsw1
            }
            0x9A00 => {
                if self.input.dip_b != 0 {
                    self.input.dip_b
                } else {
                    self.dsw2_base
                }
            }
            0xB000..=0xFFFF => self.main_rom[a],
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, data: u8) {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x5FFF => self.main_ram[a] = data,
            0x6000..=0x7FFF => self.charram_w(a - 0x6000, data),
            0x8000..=0x8FFF => self.videoram[a - 0x8000] = data,
            0x9000 => self.video_bank_w(data),
            0x9200 => self.scrollx_hi = data,
            0x9400 => self.scrollx_lo = data,
            0x9600 => self.flip_screen = (data & 1) != 0,
            0x9A00 => {
                self.sound_latch = data;
                self.audio_irq = true;
            }
            _ => {}
        }
    }

    fn audio_read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.audio_ram[usize::from(addr)],
            0x4000..=0x4FFF => self.synth.read_data(0),
            0x6000..=0x6FFF => self.synth.read_data(1),
            0x8000..=0x8FFF => self.sound_latch,
            0xF000..=0xFFFF => self.audio_rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn audio_write(&mut self, addr: u16, data: u8) {
        match addr {
            0x0000..=0x0FFF => self.audio_ram[usize::from(addr)] = data,
            0x4000..=0x4FFF => self.synth.write_data(0, data),
            0x5000..=0x5FFF => self.synth.write_address(0, data),
            0x6000..=0x6FFF => self.synth.write_data(1, data),
            0x7000..=0x7FFF => self.synth.write_address(1, data),
            0x8000..=0x8FFF => self.audio_irq = false,
            _ => {}
        }
    }

    fn render_frame(&mut self) {
        let dst = self.fb.rgba_mut();
        let scroll = i32::from(self.scrollx_lo) | (i32::from(self.scrollx_hi & 0x03) << 8);

        // Background 128 x 32 8x8 tilemap with horizontal wrap-around (palette bank 1 = pens 8..15).
        if self.num_chars > 0 {
            let mut count = 0usize;
            for tx in 0..128i32 {
                let x0 = (256 - tx * 8) + scroll;
                let x1 = x0 - 1024;
                for ty in 0..32i32 {
                    let tile = usize::from(self.videoram[count]) % self.num_chars;
                    count += 1;
                    let tile_base = tile * 64;
                    let by = ty * 8;
                    for &bx in &[x0, x1] {
                        if bx + 8 <= 0 || bx >= 256 {
                            continue;
                        }
                        for py in 0..8i32 {
                            let y = by + py;
                            let row = (y as usize) * 256;
                            let src_row = tile_base + (py as usize) * 8;
                            for px in 0..8i32 {
                                let x = bx + px;
                                if (0..256).contains(&x) {
                                    let pen = 8 + usize::from(self.chars[src_row + px as usize]);
                                    let d = (row + x as usize) * 4;
                                    dst[d..d + 4].copy_from_slice(&self.palette[pen]);
                                }
                            }
                        }
                    }
                }
            }
        }

        // 3-plane 8x8-cell foreground bitmap overlay (palette pens 1..7, pen 0 transparent).
        for y in (0..256usize).step_by(8) {
            for x in (0..256usize).step_by(8) {
                let fb_offset = ((y >> 3) + (x >> 3) * 32) << 3;
                for yi in 0..8usize {
                    let b0 = self.fbram[fb_offset + yi];
                    let b1 = self.fbram[fb_offset + yi + 0x2000];
                    let b2 = self.fbram[fb_offset + yi + 0x4000];
                    if (b0 | b1 | b2) == 0 {
                        continue;
                    }
                    let row = (y + yi) * 256;
                    for xi in 0..8usize {
                        let res_x = 256i32 - (x as i32) + (xi as i32);
                        if !(0..256).contains(&res_x) {
                            continue;
                        }
                        let shift = 7 - xi;
                        let pen = (((b0 >> shift) & 1)
                            | (((b1 >> shift) & 1) << 1)
                            | (((b2 >> shift) & 1) << 2))
                            as usize;
                        if pen != 0 {
                            let d = (row + res_x as usize) * 4;
                            dst[d..d + 4].copy_from_slice(&self.palette[pen]);
                        }
                    }
                }
            }
        }
    }
}

struct ProgolfMainBus<'a>(&'a mut ProgolfHw);

impl Deco16Bus for ProgolfMainBus<'_> {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        self.0.main_read(addr)
    }

    #[inline]
    fn write(&mut self, addr: u16, value: u8) {
        self.0.main_write(addr, value);
    }

    #[inline]
    fn nmi(&mut self) -> bool {
        self.0.main_nmi
    }
}

struct ProgolfAudioBus<'a>(&'a mut ProgolfHw);

impl Bus6502 for ProgolfAudioBus<'_> {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        self.0.audio_read(addr)
    }

    #[inline]
    fn write(&mut self, addr: u16, value: u8) {
        self.0.audio_write(addr, value);
    }

    #[inline]
    fn irq(&mut self) -> bool {
        self.0.audio_irq
    }
}

/// Complete `progolf` board driver holding CPUs and hardware state cleanly.
pub struct ProgolfDriver {
    main_cpu: Deco16Cpu,
    audio_cpu: Cpu6502,
    hw: ProgolfHw,
}

impl ProgolfDriver {
    /// Creates a new `progolf` driver instance from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        if main_rom.len() < 0x10000 {
            main_rom.resize(0x10000, 0xFF);
        }
        let mut audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        if audio_rom.len() < 0x10000 {
            audio_rom.resize(0x10000, 0xFF);
        }
        let gfx1_raw = rom_set.require_region("gfx1")?.to_vec();
        let chars = decode_gfx1(&gfx1_raw);
        let num_chars = chars.len() / 64;

        let prom = rom_set.require_region("proms")?;
        let mut palette = [[0u8, 0, 0, 0xFF]; 96];
        for (i, slot) in palette.iter_mut().enumerate().take(prom.len()) {
            *slot = decode_progolf_prom(prom[i]);
        }

        // progolf uses DECO 222; progolfa uses DECO CPU-6 (odd-address bitswap 6,4,7,5,3,2,1,0).
        let decryptor = if desc.shortname == "progolfa" {
            DecryptorConfig::address_bit_swap(1, 1, [0, 1, 2, 3, 5, 7, 4, 6], 0)
        } else {
            DecryptorConfig::deco222()
        };

        let mut drv = Self {
            main_cpu: Deco16Cpu::with_config(Deco16Config::encrypted_6502(decryptor)),
            audio_cpu: Cpu6502::new(Cpu6502Variant::Nmos),
            hw: ProgolfHw {
                desc,
                main_rom,
                audio_rom,
                gfx1_raw,
                chars,
                num_chars,
                palette,
                main_ram: vec![0; 0x6000],
                fbram: vec![0; 0x6000],
                videoram: vec![0; 0x1000],
                audio_ram: vec![0; 0x1000],
                plane_select: 0,
                view0: 0,
                view1: 0,
                scrollx_lo: 0,
                scrollx_hi: 0,
                flip_screen: false,
                sound_latch: 0,
                audio_irq: false,
                main_nmi: false,
                vblank: false,
                synth: DualAySynth::new(MAIN_HZ, [0.40, 0.40]),
                input: FrameInput::default(),
                dsw1_base: 0x10, // Upright, 1C/1C
                dsw2_base: 0x00,
                cpu_speed_percent: 100,
                fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            },
        };
        drv.apply_config(config);
        drv.reset();
        Ok(drv)
    }
}

impl ArcadeDriver for ProgolfDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.hw.desc
    }

    fn hardware_summary(&self) -> String {
        let cpu = if self.hw.desc.shortname == "progolfa" { "DECO CPU-6" } else { "DECO 222" };
        format!("{cpu} @ 1.32 MHz + 6502 @ 441 kHz + 2x AY-3-8910")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.input = *input;
        self.hw.main_nmi = input.pads[0].has(ArcadePad::COIN)
            || input.pads[1].has(ArcadePad::COIN)
            || input.pads[0].has(ArcadePad::SERVICE);
        self.hw.synth.begin_frame();

        // 57 Hz frames start at VBLANK, which lasts 3072 us (`progolf.cpp`), on each CPU's clock.
        let main_hz = MAIN_HZ * u64::from(self.hw.cpu_speed_percent) / 100;
        let (main_start, main_end) =
            crate::frame::bounds_rate(self.main_cpu.cycles(), main_hz, 57, 1);
        let (audio_start, audio_end) =
            crate::frame::bounds_rate(self.audio_cpu.cycles(), AUDIO_HZ, 57, 1);
        let slices = i64::from(SLICES_PER_FRAME);
        let main_span = main_end as i64 - main_start;
        let audio_span = audio_end as i64 - audio_start;
        let ay_per_slice = (MAIN_HZ / 57) / u64::from(SLICES_PER_FRAME);

        for slice in 0..SLICES_PER_FRAME {
            self.hw.vblank = u64::from(slice) * 1_000_000 < 3072 * 57 * u64::from(SLICES_PER_FRAME);

            let next = i64::from(slice) + 1;
            let main_target = (main_start + main_span * next / slices) as u64;
            while self.main_cpu.cycles() < main_target {
                let mut bus = ProgolfMainBus(&mut self.hw);
                self.main_cpu.step(&mut bus);
            }

            let audio_target = (audio_start + audio_span * next / slices) as u64;
            while self.audio_cpu.cycles() < audio_target {
                let mut bus = ProgolfAudioBus(&mut self.hw);
                self.audio_cpu.step(&mut bus);
            }

            self.hw.synth.advance_ay_clocks(ay_per_slice, render_audio);
        }

        self.hw.synth.finish_frame(REFRESH_HZ_MILLI, render_audio);
        if render_video {
            self.hw.render_frame();
        }
    }

    fn reset(&mut self) {
        self.hw.main_ram.fill(0);
        self.hw.fbram.fill(0);
        self.hw.videoram.fill(0);
        self.hw.audio_ram.fill(0);
        self.hw.plane_select = 0;
        self.hw.view0 = 0;
        self.hw.view1 = 0;
        self.hw.scrollx_lo = 0;
        self.hw.scrollx_hi = 0;
        self.hw.flip_screen = false;
        self.hw.sound_latch = 0;
        self.hw.audio_irq = false;
        self.hw.main_nmi = false;
        self.hw.vblank = false;
        self.main_cpu.reset();
        self.audio_cpu.reset();
        self.hw.synth.reset();
        self.hw.fb.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.hw.fb.width(),
            height: self.hw.fb.height(),
            rgba: self.hw.fb.rgba(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.hw.synth.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        if config.dip_a != 0 {
            self.hw.dsw1_base = config.dip_a;
        }
        if config.dip_b != 0 {
            self.hw.dsw2_base = config.dip_b;
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PGLF", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.hw.synth.state(io);
            self.hw.main_ram.state(io);
            self.hw.fbram.state(io);
            self.hw.videoram.state(io);
            self.hw.audio_ram.state(io);
            self.hw.plane_select.state(io);
            self.hw.view0.state(io);
            self.hw.view1.state(io);
            self.hw.scrollx_lo.state(io);
            self.hw.scrollx_hi.state(io);
            self.hw.flip_screen.state(io);
            self.hw.sound_latch.state(io);
            self.hw.audio_irq.state(io);
            self.hw.main_nmi.state(io);
            self.hw.vblank.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }
}

/// Constructs a `progolf` board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ProgolfDriver::new(rom_set, config)?))
}

/// Returns all ROM set descriptors for the `progolf` board family.
#[must_use]
pub fn rom_sets() -> &'static [&'static RomSetDesc] {
    ROM_SETS
}
