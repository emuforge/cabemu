//! Seibu Kaihatsu *Knuckle Joe* (`kncljoe`, `kncljoea`, `bcrusher`) arcade board driver.
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/seibu/kncljoe.cpp` [BSD-3-Clause]):
//! - Main CPU: Zilog Z80 at 6.0 MHz (`6 MHz XTAL`), VBlank IRQ.
//! - Sound CPU: Motorola MC6803 at `3.579545 MHz` (`E = 894,886.25 Hz`) with
//!   periodic 4 kHz NMI, driving a General Instrument AY-3-8910 PSG at
//!   `3.579545 MHz / 4` via MC6803 Ports 1 and 2.
//! - Music PSGs: Two TI SN76489 chips at `3.579545 MHz` mapped directly onto
//!   the main Z80 bus (`0xD802`, `0xD803`).
//! - Video: `240x256` visible (`384x282` total at `18.432 MHz / 3`,
//!   `56.7376 Hz`, `Horizontal`); 64x32 3bpp scrollable background tilemap
//!   (vertically flipped in upright mode, 4 horizontal scroll bands); 2 banks
//!   of 16x16 3bpp sprites divided into four 64-pixel vertical strips; 128
//!   direct RGB444 tile palette PROM entries + 16 resistor-weighted sprite
//!   colors indexed through a 128-entry sprite CLUT PROM.

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m6800::{Bus as M6800Bus, Cpu as M6800Cpu, Variant as M6800Variant};
use forge_sn76489::{Kind as SnKind, Psg as SnPsg};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{blit_tile_clipped, decode_gfx_layout, pal4bit};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier for Seibu *Knuckle Joe* hardware.
pub const DRIVER_ID: &str = "seibu_kncljoe";

/// Driver factory registered in the static `cab-drivers` catalog.
pub const DRIVER_FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Seibu Kaihatsu Knuckle Joe (Z80 + M6803 + AY-3-8910 + 2x SN76489)",
    create: create_driver,
};

/// Visible framebuffer width (`visarea 8..248`).
const SCREEN_W: u32 = 240;
/// Visible framebuffer height (`visarea 0..256`).
const SCREEN_H: u32 = 256;
/// Horizontal visible-area start offset in hardware pixels.
const VIS_X0: i32 = 8;
/// Total scanlines per video frame.
const TOTAL_SCANLINES: usize = 282;
/// Exact vertical refresh rate (`(18.432 MHz / 3) / (384 * 282)`).
const REFRESH_HZ: f64 = 6_144_000.0 / (384.0 * 282.0);
/// Main Z80 clock frequency in Hz.
const MAIN_CLOCK_HZ: u64 = 6_000_000;
/// Master sound crystal frequency in Hz (also SN76489 clock).
const SOUND_XTAL_HZ: f64 = 3_579_545.0;
/// MC6803 E-clock and AY-3-8910 input clock in Hz (`SOUND_XTAL_HZ / 4`).
const SOUND_E_CLOCK_HZ: f64 = SOUND_XTAL_HZ / 4.0;
/// Periodic MC6803 NMI frequency in Hz (`4000 Hz`, every ~4 scanlines).
const SOUND_NMI_HZ: f64 = 4_000.0;
/// E-clock cycles between AY-3-8910 audio samples (`~55.9 kHz` native sampling).
const AY_SAMPLE_STEP_E: u32 = 16;

const SCREEN_SPEC: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

// ---------------------------------------------------------------------------
// ROM set descriptors (exact MAME mame0289 CRCs, sizes, and offsets)
// ---------------------------------------------------------------------------

static KNCLJOE_SOUNDCPU: &[RomEntry] = &[RomEntry {
    name: "kj-13.bin",
    size: 0x2000,
    crc32: 0x0A0B_E3F5,
    offset: 0x6000,
    flags: RomFlags::NONE,
}];

static KNCLJOE_SPRITES1: &[RomEntry] = &[
    RomEntry {
        name: "kj-4.bin",
        size: 0x8000,
        crc32: 0xA499_EA10,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kj-6.bin",
        size: 0x8000,
        crc32: 0x815F_5C0A,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kj-5.bin",
        size: 0x8000,
        crc32: 0x1111_1759,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static KNCLJOE_SPRITES2: &[RomEntry] = &[
    RomEntry {
        name: "kj-7.bin",
        size: 0x4000,
        crc32: 0x121F_CCCB,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kj-9.bin",
        size: 0x4000,
        crc32: 0xAFFB_E3EB,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kj-8.bin",
        size: 0x4000,
        crc32: 0xE057_E72A,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static KNCLJOE_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "kjclr1.bin",
        size: 0x0100,
        crc32: 0xC337_8AC2,
        offset: 0x000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kjclr2.bin",
        size: 0x0100,
        crc32: 0x2126_DA97,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kjclr3.bin",
        size: 0x0100,
        crc32: 0xFDE6_2164,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kjprom5.bin",
        size: 0x0020,
        crc32: 0x5A81_DD9F,
        offset: 0x300,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kjprom4.bin",
        size: 0x0100,
        crc32: 0x48DC_2066,
        offset: 0x320,
        flags: RomFlags::NONE,
    },
];

static KNCLJOE_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "kj-1.bin",
        size: 0x4000,
        crc32: 0x4E4F_5FF2,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kj-2.bin",
        size: 0x4000,
        crc32: 0xCB11_514B,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kj-3.bin",
        size: 0x4000,
        crc32: 0x0F50_697B,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static KNCLJOE_TILES: &[RomEntry] = &[
    RomEntry {
        name: "kj-10.bin",
        size: 0x4000,
        crc32: 0x74D3_BA33,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kj-11.bin",
        size: 0x4000,
        crc32: 0x8EA0_1455,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kj-12.bin",
        size: 0x4000,
        crc32: 0x3336_7C41,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static KNCLJOE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KNCLJOE_MAINCPU,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x08000,
        fill_byte: 0xFF,
        entries: KNCLJOE_SOUNDCPU,
    },
    RomRegionDesc { name: "tiles", total_size: 0x0C000, fill_byte: 0x00, entries: KNCLJOE_TILES },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: KNCLJOE_SPRITES1,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x0C000,
        fill_byte: 0x00,
        entries: KNCLJOE_SPRITES2,
    },
    RomRegionDesc { name: "proms", total_size: 0x00420, fill_byte: 0x00, entries: KNCLJOE_PROMS },
];

static KNCLJOEA_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "kj01.bin",
        size: 0x4000,
        crc32: 0xF251_019E,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kj-2.bin",
        size: 0x4000,
        crc32: 0xCB11_514B,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kj-3.bin",
        size: 0x4000,
        crc32: 0x0F50_697B,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static KNCLJOEA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KNCLJOEA_MAINCPU,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x08000,
        fill_byte: 0xFF,
        entries: KNCLJOE_SOUNDCPU,
    },
    RomRegionDesc { name: "tiles", total_size: 0x0C000, fill_byte: 0x00, entries: KNCLJOE_TILES },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: KNCLJOE_SPRITES1,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x0C000,
        fill_byte: 0x00,
        entries: KNCLJOE_SPRITES2,
    },
    RomRegionDesc { name: "proms", total_size: 0x00420, fill_byte: 0x00, entries: KNCLJOE_PROMS },
];

static BCRUSHER_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "bcrush1.bin",
        size: 0x4000,
        crc32: 0xE897_9196,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bcrush2.bin",
        size: 0x4000,
        crc32: 0x1BE4_C731,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bcrush3.bin",
        size: 0x4000,
        crc32: 0x0772_D993,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static BCRUSHER_TILES: &[RomEntry] = &[
    RomEntry {
        name: "bcrush10.bin",
        size: 0x4000,
        crc32: 0xA62F_4572,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bcrush11.bin",
        size: 0x4000,
        crc32: 0x79CC_5644,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bcrush12.bin",
        size: 0x4000,
        crc32: 0x8F09_641D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static BCRUSHER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BCRUSHER_MAINCPU,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x08000,
        fill_byte: 0xFF,
        entries: KNCLJOE_SOUNDCPU,
    },
    RomRegionDesc { name: "tiles", total_size: 0x0C000, fill_byte: 0x00, entries: BCRUSHER_TILES },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: KNCLJOE_SPRITES1,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x0C000,
        fill_byte: 0x00,
        entries: KNCLJOE_SPRITES2,
    },
    RomRegionDesc { name: "proms", total_size: 0x00420, fill_byte: 0x00, entries: KNCLJOE_PROMS },
];

static ROM_KNCLJOE: RomSetDesc = RomSetDesc {
    shortname: "kncljoe",
    parent: None,
    bios: None,
    description: "Knuckle Joe (set 1)",
    year: "1985",
    manufacturer: "Seibu Kaihatsu (Taito license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: KNCLJOE_REGIONS,
};

static ROM_KNCLJOEA: RomSetDesc = RomSetDesc {
    shortname: "kncljoea",
    parent: Some("kncljoe"),
    bios: None,
    description: "Knuckle Joe (set 2)",
    year: "1985",
    manufacturer: "Seibu Kaihatsu (Taito license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: KNCLJOEA_REGIONS,
};

static ROM_BCRUSHER: RomSetDesc = RomSetDesc {
    shortname: "bcrusher",
    parent: Some("kncljoe"),
    bios: None,
    description: "Bone Crusher",
    year: "1985",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BCRUSHER_REGIONS,
};

/// All supported *Knuckle Joe* ROM sets (1 parent, 2 clones).
pub const ROM_SETS: &[&RomSetDesc] = &[&ROM_KNCLJOE, &ROM_KNCLJOEA, &ROM_BCRUSHER];

// ---------------------------------------------------------------------------
// Palette and tile decoding
// ---------------------------------------------------------------------------

fn build_palette(proms: &[u8]) -> [[u8; 4]; 256] {
    let mut indirect = [[0u8, 0, 0, 0xFF]; 0x90];

    for (i, slot) in indirect.iter_mut().enumerate().take(0x80) {
        let r = pal4bit(proms.get(i).copied().unwrap_or(0));
        let g = pal4bit(proms.get(i + 0x100).copied().unwrap_or(0));
        let b = pal4bit(proms.get(i + 0x200).copied().unwrap_or(0));
        *slot = [r, g, b, 0xFF];
    }

    for i in 0..0x10 {
        let v = proms.get(i + 0x300).copied().unwrap_or(0);
        let r = 0x52 * ((v >> 6) & 1) + 0xAD * ((v >> 7) & 1);
        let g = 0x21 * ((v >> 3) & 1) + 0x47 * ((v >> 4) & 1) + 0x97 * ((v >> 5) & 1);
        let b = 0x21 * (v & 1) + 0x47 * ((v >> 1) & 1) + 0x97 * ((v >> 2) & 1);
        indirect[i + 0x80] = [r, g, b, 0xFF];
    }

    let mut pal = [[0u8, 0, 0, 0xFF]; 256];
    pal[..0x80].copy_from_slice(&indirect[..0x80]);
    for i in 0..0x80 {
        let clut = proms.get(0x320 + i).copied().unwrap_or(0);
        let entry = usize::from((clut & 0x0F) | 0x80);
        pal[0x80 + i] = indirect[entry];
    }
    pal
}

fn decode_tiles(raw: &[u8]) -> Vec<u8> {
    let third_bytes = raw.len() / 3;
    let third_bits = third_bytes * 8;
    let count = third_bytes / 8;
    decode_gfx_layout(
        raw,
        8,
        8,
        count,
        &[third_bits * 2, third_bits, 0],
        &[0, 1, 2, 3, 4, 5, 6, 7],
        &[0, 8, 16, 24, 32, 40, 48, 56],
        8 * 8,
    )
}

fn decode_sprites(raw: &[u8]) -> Vec<u8> {
    let third_bytes = raw.len() / 3;
    let third_bits = third_bytes * 8;
    let count = third_bytes / 32;
    decode_gfx_layout(
        raw,
        16,
        16,
        count,
        &[third_bits * 2, third_bits, 0],
        &[0, 1, 2, 3, 4, 5, 6, 7, 64, 65, 66, 67, 68, 69, 70, 71],
        &[0, 8, 16, 24, 32, 40, 48, 56, 128, 136, 144, 152, 160, 168, 176, 184],
        32 * 8,
    )
}

// ---------------------------------------------------------------------------
// MC6803 sound subsystem (M6803 + AY-3-8910)
// ---------------------------------------------------------------------------

struct KncljoeSound {
    cpu: M6800Cpu,
    rom: Vec<u8>,
    ay: Ym2149,
    ay_addr: u8,
    port1: u8,
    port2: u8,
    soundlatch: u8,
    irq_clear_pending: bool,
    e_cycle_rem: f64,
    nmi_cycle_rem: f64,
    ay_sample_accum: u32,
    dc_prev_in: f32,
    dc_prev_out: f32,
    ay_buf: Vec<i16>,
}

struct SoundBus<'a> {
    rom: &'a [u8],
    ay: &'a mut Ym2149,
    ay_addr: &'a mut u8,
    port1: &'a mut u8,
    port2: &'a mut u8,
    soundlatch: u8,
    irq_clear_pending: &'a mut bool,
}

impl M6800Bus for SoundBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let masked = usize::from(addr & 0x7FFF);
        if masked >= 0x2000 && masked < self.rom.len() { self.rom[masked] } else { 0xFF }
    }

    fn write(&mut self, addr: u16, _val: u8) {
        let masked = addr & 0x7FFF;
        if (0x1000..=0x1FFF).contains(&masked) {
            *self.irq_clear_pending = true;
        }
    }

    fn read_port(&mut self, port: u8) -> u8 {
        match port {
            1 => {
                if (*self.port2 & 0x08) != 0 {
                    self.ay.set_port_a(self.soundlatch);
                    self.ay.read(*self.ay_addr)
                } else {
                    0xFF
                }
            }
            2 => 0x00,
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, val: u8) {
        match port {
            1 => {
                *self.port1 = val;
            }
            2 => {
                if (*self.port2 & 0x01) != 0 && (val & 0x01) == 0 && (*self.port2 & 0x08) != 0 {
                    if (*self.port2 & 0x04) != 0 {
                        *self.ay_addr = *self.port1 & 0x0F;
                    } else {
                        self.ay.write(*self.ay_addr, *self.port1);
                    }
                }
                *self.port2 = val;
            }
            _ => {}
        }
    }
}

impl KncljoeSound {
    fn new(rom: Vec<u8>) -> Self {
        let mut s = Self {
            cpu: M6800Cpu::new(M6800Variant::M6803),
            rom,
            ay: Ym2149::ay38910(),
            ay_addr: 0,
            port1: 0,
            port2: 0,
            soundlatch: 0,
            irq_clear_pending: false,
            e_cycle_rem: 0.0,
            nmi_cycle_rem: 0.0,
            ay_sample_accum: 0,
            dc_prev_in: 0.0,
            dc_prev_out: 0.0,
            ay_buf: Vec::with_capacity(1200),
        };
        s.reset();
        s
    }

    fn reset(&mut self) {
        self.ay = Ym2149::ay38910();
        self.ay_addr = 0;
        self.port1 = 0;
        self.port2 = 0;
        self.soundlatch = 0;
        self.irq_clear_pending = false;
        self.e_cycle_rem = 0.0;
        self.nmi_cycle_rem = 0.0;
        self.ay_sample_accum = 0;
        self.dc_prev_in = 0.0;
        self.dc_prev_out = 0.0;
        self.ay_buf.clear();

        let mut bus = SoundBus {
            rom: &self.rom,
            ay: &mut self.ay,
            ay_addr: &mut self.ay_addr,
            port1: &mut self.port1,
            port2: &mut self.port2,
            soundlatch: self.soundlatch,
            irq_clear_pending: &mut self.irq_clear_pending,
        };
        self.cpu.reset(&mut bus);
    }

    fn write_cmd(&mut self, data: u8) {
        if (data & 0x80) == 0 {
            self.soundlatch = data & 0x7F;
        } else {
            self.cpu.set_irq(true);
        }
    }

    fn begin_frame(&mut self) {
        self.ay_buf.clear();
    }

    fn step_e_cycles(&mut self, mut remaining: u32, render_audio: bool) {
        let nmi_period = SOUND_E_CLOCK_HZ / SOUND_NMI_HZ;
        while remaining > 0 {
            let slice = remaining.min(AY_SAMPLE_STEP_E);
            remaining -= slice;

            let target = self.cpu.cycles.saturating_add(u64::from(slice));
            let mut executed = 0u32;
            while self.cpu.cycles < target {
                let mut bus = SoundBus {
                    rom: &self.rom,
                    ay: &mut self.ay,
                    ay_addr: &mut self.ay_addr,
                    port1: &mut self.port1,
                    port2: &mut self.port2,
                    soundlatch: self.soundlatch,
                    irq_clear_pending: &mut self.irq_clear_pending,
                };
                let cyc = self.cpu.step(&mut bus);
                if self.irq_clear_pending {
                    self.irq_clear_pending = false;
                    self.cpu.set_irq(false);
                }
                executed += cyc;

                self.nmi_cycle_rem += f64::from(cyc);
                if self.nmi_cycle_rem >= nmi_period {
                    self.nmi_cycle_rem -= nmi_period;
                    self.cpu.set_nmi(true);
                    self.cpu.set_nmi(false);
                }
            }

            self.ay.clock_many(executed);
            self.ay_sample_accum += executed;
            while self.ay_sample_accum >= AY_SAMPLE_STEP_E {
                self.ay_sample_accum -= AY_SAMPLE_STEP_E;
                if render_audio {
                    let raw = self.ay.output();
                    let filtered = raw - self.dc_prev_in + 0.996 * self.dc_prev_out;
                    self.dc_prev_in = raw;
                    self.dc_prev_out = filtered;
                    let sample = (filtered * 7500.0).clamp(-32768.0, 32767.0) as i16;
                    self.ay_buf.push(sample);
                }
            }
        }
    }
}

impl Stateful for KncljoeSound {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ay.state(io);
        self.ay_addr.state(io);
        self.port1.state(io);
        self.port2.state(io);
        self.soundlatch.state(io);
        self.irq_clear_pending.state(io);
        self.e_cycle_rem.state(io);
        self.nmi_cycle_rem.state(io);
        self.ay_sample_accum.state(io);
        self.dc_prev_in.state(io);
        self.dc_prev_out.state(io);
    }
}

// ---------------------------------------------------------------------------
// Main Z80 bus and driver
// ---------------------------------------------------------------------------

struct KncljoeBus {
    main_rom: Vec<u8>,
    videoram: [u8; 0x1000],
    spriteram: [u8; 0x800],
    work_ram: [u8; 0x1000],
    scrollregs: [u8; 2],
    tile_bank: u8,
    sprite_bank: u8,
    flipscreen: u8,
    system: u8,
    p1: u8,
    p2: u8,
    dswa: u8,
    dswb: u8,
    irq_pending: bool,
    sound: KncljoeSound,
    sn1: SnPsg,
    sn2: SnPsg,
    sn_line_start: u64,
    sn_line_span: u64,
    z80_line_start: u64,
    z80_line_span: u64,
}

impl KncljoeBus {
    #[inline]
    fn sn_clock_at(&self, z80_at: u64) -> u64 {
        if self.z80_line_span == 0 {
            return self.sn_line_start;
        }
        let rel = z80_at.saturating_sub(self.z80_line_start).min(self.z80_line_span);
        self.sn_line_start
            + ((u128::from(rel) * u128::from(self.sn_line_span)) / u128::from(self.z80_line_span))
                as u64
    }
}

impl Z80Bus for KncljoeBus {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0xBFFF => self.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xC000..=0xCFFF => self.videoram[usize::from(address - 0xC000)],
            0xD800 => self.system,
            0xD801 => self.p1,
            0xD802 => self.p2,
            0xD803 => self.dswa,
            0xD804 => self.dswb,
            0xD807 | 0xD817 => 0xFF,
            0xE800..=0xEFFF => self.spriteram[usize::from(address - 0xE800)],
            0xF000..=0xFFFF => self.work_ram[usize::from(address - 0xF000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0xC000..=0xCFFF => self.videoram[usize::from(address - 0xC000)] = value,
            0xD000..=0xD001 => self.scrollregs[usize::from(address & 1)] = value,
            0xD800 => self.sound.write_cmd(value),
            0xD801 => {
                self.flipscreen = value & 0x01;
                self.sprite_bank = (value >> 2) & 0x01;
                self.tile_bank = (value >> 4) & 0x01;
            }
            0xD802 => {
                let t = self.sn_clock_at(at);
                self.sn1.write(value, t);
            }
            0xD803 => {
                let t = self.sn_clock_at(at);
                self.sn2.write(value, t);
            }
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
        self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq_pending = false;
        0xFF
    }
}

struct KncljoeDriver {
    desc: &'static RomSetDesc,
    cpu: Z80Cpu,
    bus: KncljoeBus,
    tiles: Vec<u8>,
    sprites1: Vec<u8>,
    sprites2: Vec<u8>,
    palette: [[u8; 4]; 256],
    fb: Framebuffer,
    mixer: AudioMixer,
    config: DriverConfig,
    cpu_cycle_rem: f64,
    sn_clock: u64,
    sn_clock_rem: f64,
    audio_sample_rem: f64,
}

impl KncljoeDriver {
    fn compute_dsw(&self, service_active: bool) -> (u8, u8) {
        // DSWA default: 1C_1C Coin A (0x07) | 1C_1C Coin B (0x18) | Inf Energy Off (0x20) | Free Play Off (0x40) | Service Off (0x80) = 0xFF
        let mut dswa = if self.config.dip_a != 0 { self.config.dip_a } else { 0xFF };
        if self.config.free_play {
            dswa &= !0x40;
        }
        if service_active {
            dswa &= !0x80;
        }
        // DSWB default: Unused Off (0x01) | Upright (0x02) | 3 Lives (0x04) | Bonus 10k/20k (0x18) | Easy (0x60) | Demo Sounds On (0x00) = 0x7F
        let mut dswb = if self.config.dip_b != 0 { self.config.dip_b } else { 0x7F };
        match self.config.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => dswb = (dswb & !0x60) | 0x60,
            Difficulty::Normal => dswb = (dswb & !0x60) | 0x40,
            Difficulty::Hard => dswb = (dswb & !0x60) | 0x20,
            Difficulty::Hardest => dswb &= !0x60,
        }
        (dswa, dswb)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut sys = 0xFFu8;
        if p1.has(ArcadePad::START) {
            sys &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            sys &= !0x02;
        }
        if p1.has(ArcadePad::COIN) {
            sys &= !0x04;
        }
        if p2.has(ArcadePad::COIN) {
            sys &= !0x08;
        }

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

        let service = input.service_active || p1.has(ArcadePad::TEST) || p1.has(ArcadePad::SERVICE);
        let (dswa, dswb) = self.compute_dsw(service);

        self.bus.system = sys;
        self.bus.p1 = p1_byte;
        self.bus.p2 = p2_byte;
        self.bus.dswa = dswa;
        self.bus.dswb = dswb;
    }

    fn render_video(&mut self) {
        let flip = self.bus.flipscreen != 0;
        let tile_bank = usize::from(self.bus.tile_bank) << 10;
        let scrollx = (usize::from(self.bus.scrollregs[0])
            | (usize::from(self.bus.scrollregs[1]) << 8))
            & 511;
        let scroll_rows = [scrollx, scrollx, scrollx, 0];
        let num_tiles = (self.tiles.len() / 64).max(1);

        let fb_w = SCREEN_W as usize;
        let fb_h = SCREEN_H as usize;
        let rgba = self.fb.rgba_mut();

        // Upright mode flips tilemap Y (TILEMAP_FLIPY); cocktail mode flips X (TILEMAP_FLIPX).
        for fb_y in 0..fb_h {
            let map_y = if flip { fb_y } else { 255 - fb_y };
            let band = (map_y >> 6).min(3);
            let row = (map_y >> 3) & 31;
            let ty_base = map_y & 7;
            let sx_row = scroll_rows[band];
            let dst_row = fb_y * fb_w;

            for fb_x in 0..fb_w {
                let hw_x = fb_x + VIS_X0 as usize;
                let map_x = if flip { (255 - hw_x + sx_row) & 511 } else { (hw_x + sx_row) & 511 };
                let col = map_x >> 3;
                let tx_base = map_x & 7;
                let tile_index = row * 64 + col;

                let lo = usize::from(self.bus.videoram[2 * tile_index]);
                let attr = self.bus.videoram[2 * tile_index + 1];
                let code = (lo + (usize::from(attr & 0xC0) << 2) + tile_bank) % num_tiles;
                let color = usize::from(attr & 0x0F);
                // TILE_FLIPXY((attr & 0x30) >> 4): bit 5 flips X, bit 4 flips Y (`kncljoe.cpp`).
                let fx = (attr & 0x20) != 0;
                let fy = (attr & 0x10) != 0;
                let tx = if fx { 7 - tx_base } else { tx_base };
                let ty = if fy { 7 - ty_base } else { ty_base };
                let pen = usize::from(self.tiles[code * 64 + ty * 8 + tx]);
                let idx = (color * 8 + pen) & 0x7F;
                let off = (dst_row + fb_x) * 4;
                rgba[off..off + 4].copy_from_slice(&self.palette[idx]);
            }
        }

        // Sprites in 4 vertical 64-pixel strips.
        let spr_gfx = if self.bus.sprite_bank != 0 { &self.sprites2 } else { &self.sprites1 };

        for i in 0..4usize {
            let clip_y0 = if flip { 191 - (i as i32) * 64 } else { (i as i32) * 64 + 1 };
            let clip_y1 = clip_y0 + 64;
            let inv_i = (!i) & 3;
            let strip_bank = (((inv_i & 1) << 1) | ((inv_i >> 1) & 1)) << 7;

            for j in (0..0x80).step_by(4).rev() {
                let offs = strip_bank | j;
                let mut sy = i32::from(self.bus.spriteram[offs]) + 1;
                let mut sx = i32::from(self.bus.spriteram[offs + 3]);
                let attr = self.bus.spriteram[offs + 1];
                let code = usize::from(self.bus.spriteram[offs + 2])
                    | (usize::from(attr & 0x10) << 5)
                    | (usize::from(attr & 0x20) << 3);
                let mut flipx = (attr & 0x40) != 0;
                let mut flipy = (attr & 0x80) == 0;
                let color = usize::from(attr & 0x0F);

                if flip {
                    flipx = !flipx;
                    flipy = !flipy;
                    sx = 240 - sx;
                    sy = 240 - sy;
                }
                if sx >= 256 - 8 {
                    sx -= 256;
                }

                blit_tile_clipped(
                    &mut self.fb,
                    spr_gfx,
                    16,
                    16,
                    code,
                    sx - VIS_X0,
                    sy,
                    flipx,
                    flipy,
                    0x80 + color * 8,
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
}

impl ArcadeDriver for KncljoeDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Z80 @ 6.0 MHz, MC6803 + AY-3-8910 + 2x SN76489 @ 3.58 MHz, 240x256 @ 56.74 Hz".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.bus.sound.begin_frame();
        self.bus.sn1.clear();
        self.bus.sn2.clear();

        let speed_scale = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        // 384x282 at 6.144 MHz on a 6 MHz Z80: 105,750 cycles a frame (`kncljoe.cpp` `set_raw`).
        // Frames start at VBLANK (line 256) with the held `/INT`; none at power on.
        let frame_cycles = (MAIN_CLOCK_HZ as f64 * speed_scale / REFRESH_HZ).round() as i64;
        let (start, _) = crate::frame::bounds(self.cpu.cycles(), frame_cycles as u64);
        let e_per_line = SOUND_E_CLOCK_HZ / (REFRESH_HZ * TOTAL_SCANLINES as f64);
        let sn_per_line = SOUND_XTAL_HZ / (REFRESH_HZ * TOTAL_SCANLINES as f64);

        if start >= 0 {
            self.bus.irq_pending = true;
        }
        for line in 0..TOTAL_SCANLINES {
            let target = (start + frame_cycles * (line as i64 + 1) / TOTAL_SCANLINES as i64) as u64;
            let main_steps = target.saturating_sub(self.cpu.cycles());

            self.sn_clock_rem += sn_per_line;
            let sn_steps = self.sn_clock_rem as u64;
            self.sn_clock_rem -= sn_steps as f64;

            self.bus.z80_line_start = self.cpu.cycles();
            self.bus.z80_line_span = main_steps;
            self.bus.sn_line_start = self.sn_clock;
            self.bus.sn_line_span = sn_steps;

            crate::trace::run_z80(&mut self.cpu, &mut self.bus, target);

            self.sn_clock = self.sn_clock.saturating_add(sn_steps);

            self.bus.sound.e_cycle_rem += e_per_line;
            let e_steps = self.bus.sound.e_cycle_rem as u32;
            self.bus.sound.e_cycle_rem -= f64::from(e_steps);
            if e_steps > 0 {
                self.bus.sound.step_e_cycles(e_steps, render_audio);
            }
        }

        self.bus.sn1.run_to(self.sn_clock);
        self.bus.sn2.run_to(self.sn_clock);

        // VIDEO_UPDATE_AFTER_VBLANK: render at end of frame after VBlank processing.
        if render_video {
            self.render_video();
        }

        self.audio_sample_rem += f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ;
        let out_frames = self.audio_sample_rem as usize;
        self.audio_sample_rem -= out_frames as f64;
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.bus.sound.ay_buf, 180);
            self.mixer.mix_resampled_stereo(self.bus.sn1.samples(), 140);
            self.mixer.mix_resampled_stereo(self.bus.sn2.samples(), 140);
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.bus.videoram.fill(0);
        self.bus.spriteram.fill(0);
        self.bus.work_ram.fill(0);
        self.bus.scrollregs = [0; 2];
        self.bus.tile_bank = 0;
        self.bus.sprite_bank = 0;
        self.bus.flipscreen = 0;
        self.bus.irq_pending = false;
        self.bus.sound.reset();
        self.bus.sn1 = SnPsg::new(SnKind::Ti);
        self.bus.sn2 = SnPsg::new(SnKind::Ti);
        self.bus.sn_line_start = 0;
        self.bus.sn_line_span = 0;
        self.bus.z80_line_start = 0;
        self.bus.z80_line_span = 0;
        self.cpu_cycle_rem = 0.0;
        self.sn_clock = 0;
        self.sn_clock_rem = 0.0;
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
        io.section(*b"KNCL", 1, |io, _| {
            self.cpu.state(io);
            self.bus.videoram.state(io);
            self.bus.spriteram.state(io);
            self.bus.work_ram.state(io);
            self.bus.scrollregs.state(io);
            self.bus.tile_bank.state(io);
            self.bus.sprite_bank.state(io);
            self.bus.flipscreen.state(io);
            self.bus.system.state(io);
            self.bus.p1.state(io);
            self.bus.p2.state(io);
            self.bus.dswa.state(io);
            self.bus.dswb.state(io);
            self.bus.irq_pending.state(io);
            self.bus.sound.state(io);
            self.bus.sn1.state(io);
            self.bus.sn2.state(io);
            self.bus.sn_line_start.state(io);
            self.bus.sn_line_span.state(io);
            self.bus.z80_line_start.state(io);
            self.bus.z80_line_span.state(io);
            self.cpu_cycle_rem.state(io);
            self.sn_clock.state(io);
            self.sn_clock_rem.state(io);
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
    let sound_rom = rom_set.require_region("soundcpu")?.to_vec();
    let tiles_raw = rom_set.require_region("tiles")?;
    let sprites1_raw = rom_set.require_region("sprites1")?;
    let sprites2_raw = rom_set.require_region("sprites2")?;
    let proms = rom_set.require_region("proms")?;

    let tiles = decode_tiles(tiles_raw);
    let sprites1 = decode_sprites(sprites1_raw);
    let sprites2 = decode_sprites(sprites2_raw);
    let palette = build_palette(proms);
    let sound = KncljoeSound::new(sound_rom);

    let mut driver = KncljoeDriver {
        desc: rom_set.desc,
        cpu: crate::z80::power_on(),
        bus: KncljoeBus {
            main_rom,
            videoram: [0; 0x1000],
            spriteram: [0; 0x800],
            work_ram: [0; 0x1000],
            scrollregs: [0; 2],
            tile_bank: 0,
            sprite_bank: 0,
            flipscreen: 0,
            system: 0xFF,
            p1: 0xFF,
            p2: 0xFF,
            dswa: 0xFF,
            dswb: 0x7F,
            irq_pending: false,
            sound,
            sn1: SnPsg::new(SnKind::Ti),
            sn2: SnPsg::new(SnKind::Ti),
            sn_line_start: 0,
            sn_line_span: 0,
            z80_line_start: 0,
            z80_line_span: 0,
        },
        tiles,
        sprites1,
        sprites2,
        palette,
        fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        config: *config,
        cpu_cycle_rem: 0.0,
        sn_clock: 0,
        sn_clock_rem: 0.0,
        audio_sample_rem: 0.0,
    };
    driver.reset();
    Ok(Box::new(driver))
}
