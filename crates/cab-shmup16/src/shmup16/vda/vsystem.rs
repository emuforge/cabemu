//! Video System 68000 arcade board drivers (`pspikes`, `aerofgt`, `rpunch`,
//! `f1gp`, `crshrace`, `taotaido`, `welltris`, `inufuku`).
//!
//! Covers 17 parents / 35 clones (52 ROM sets) across 8 MAME `mame0289` drivers
//! (`src/mame/vsystem/{pspikes,aerofgt,rpunch,f1gp,crshrace,taotaido,welltris,
//! inufuku}.cpp`, all `BSD-3-Clause`).

#[path = "vsystem_roms.rs"]
mod vsystem_roms;
#[path = "vsystem_video.rs"]
mod vsystem_video;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, OPL, UPD7759, YM2151, YM2610_ADPCM_A, YM2610_SSG, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_upd7759::{Mode as UpdMode, Upd7759};
use forge_ym2151::Ym2151;
use forge_ym2610::Ym2610;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::drive::{Drive, Shifter};
use crate::registry::DriverFactory;
use crate::{
    ArcadeDriver, ArcadePad, ControlHint, Difficulty, DriverConfig, FrameInput, Region, VideoFrame,
};

use self::vsystem_roms::{VSYSTEM_ROM_SETS, VSystemMachine, machine_for};
use self::vsystem_video::{
    K053936, Vs9209, VsPalFormat, VsSpr2Config, VsSprConfig, blit_16x16_zoom, blit_tile_4bpp,
    blit_visarea_to_fb, decode_8x8_4bpp_lsb, decode_8x8_4bpp_msb, decode_16x16_4bpp_lsb,
    decode_16x16_4bpp_msb, decode_16x16_4bpp_planar_quarters, decode_aerfboo2_8x8,
    decode_aerfboo2_16x16, decode_aerfboot_8x8, decode_aerfboot_16x16, decode_kickball_16x16,
    decode_pspikesb_8x8, decode_pspikesb_16x16, decode_rpunch_16x32, decode_single_16x16_4bpp_msb,
    decode_vs_color, draw_vsystem_spr, draw_vsystem_spr2, pal5bit, state_u16_slice,
};

/// Registered driver factories for Video System 68000 boards.
static VSYSTEM_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: "vsystem_pspikes",
        family_name: "Video System Power Spikes / Aero Fighters (Old) 68k",
        create: create_driver,
    },
    DriverFactory {
        driver_id: "vsystem_aerofgt",
        family_name: "Video System Aero Fighters (New) 68k",
        create: create_driver,
    },
    DriverFactory {
        driver_id: "vsystem_rpunch",
        family_name: "Video System Rabbit Punch / Super Volleyball 68k",
        create: create_driver,
    },
    DriverFactory {
        driver_id: "vsystem_f1gp",
        family_name: "Video System F-1 Grand Prix 1 & 2 Dual-68k",
        create: create_driver,
    },
    DriverFactory {
        driver_id: "vsystem_crshrace",
        family_name: "Video System Lethal Crash Race 68k",
        create: create_driver,
    },
    DriverFactory {
        driver_id: "vsystem_taotaido",
        family_name: "Video System Tao Taido 68k",
        create: create_driver,
    },
    DriverFactory {
        driver_id: "vsystem_welltris",
        family_name: "Video System Welltris / Quiz 18-Kin 68k",
        create: create_driver,
    },
    DriverFactory {
        driver_id: "vsystem_inufuku",
        family_name: "Video System Inufuku / 3 On 3 Dunk Madness 68k",
        create: create_driver,
    },
];

/// Returns all registered Video System 68000 driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    VSYSTEM_DRIVERS
}

/// Returns all static ROM set descriptors for Video System 68000 boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    VSYSTEM_ROM_SETS.iter().collect()
}

/// Registry constructor for [`VSystemBoard`].
///
/// # Errors
/// Returns an error if the required `maincpu` ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(VSystemBoard::new(rom_set, config)?))
}

// ---------------------------------------------------------------------------
// 93C46 x16 serial EEPROM (inufuku / 3on3dunk)
// ---------------------------------------------------------------------------

/// Minimal 93C46 16-bit Microwire serial EEPROM (64 x 16-bit = 128 bytes).
#[derive(Clone, Debug)]
struct Eeprom93c46x16 {
    data: Vec<u8>,
    cs: bool,
    clk: bool,
    phase: u8,
    bits: u32,
    count: u8,
    opcode: u8,
    addr: u8,
    shift_out: u16,
    out_bits: u8,
    out: bool,
    writable: bool,
}

impl Eeprom93c46x16 {
    fn new() -> Self {
        Self {
            data: vec![0xFF; 128],
            cs: false,
            clk: false,
            phase: 0,
            bits: 0,
            count: 0,
            opcode: 0,
            addr: 0,
            shift_out: 0,
            out_bits: 0,
            out: true,
            writable: false,
        }
    }

    fn wire(&mut self, cs: bool, clk: bool, di: bool) {
        let rise = clk && !self.clk;
        self.clk = clk;
        if !cs {
            self.cs = false;
            self.phase = 0;
            self.bits = 0;
            self.count = 0;
            self.out = true;
            return;
        }
        self.cs = true;
        if !rise {
            return;
        }
        match self.phase {
            0 => {
                if di {
                    self.phase = 1;
                    self.bits = 0;
                    self.count = 0;
                }
            }
            1 => {
                // 2-bit opcode + 6-bit address = 8 bits
                self.bits = (self.bits << 1) | u32::from(di);
                self.count += 1;
                if self.count == 8 {
                    self.opcode = ((self.bits >> 6) & 3) as u8;
                    self.addr = (self.bits & 0x3F) as u8;
                    match self.opcode {
                        0 => {
                            match (self.addr >> 4) & 3 {
                                0 => self.writable = false, // EWDS
                                1 => {
                                    // WRAL
                                    self.phase = 2;
                                    self.bits = 0;
                                    self.count = 0;
                                }
                                2 => {
                                    // ERAL
                                    if self.writable {
                                        self.data.fill(0xFF);
                                    }
                                    self.phase = 4;
                                }
                                _ => self.writable = true, // EWEN
                            }
                        }
                        1 => {
                            // WRITE
                            self.phase = 2;
                            self.bits = 0;
                            self.count = 0;
                        }
                        2 => {
                            // READ: dummy 0 then 16 data bits MSB-first
                            let i = usize::from(self.addr) * 2;
                            self.shift_out = u16::from_be_bytes([self.data[i], self.data[i + 1]]);
                            self.out_bits = 16;
                            self.out = false;
                            self.phase = 3;
                        }
                        _ => {
                            // ERASE
                            if self.writable {
                                let i = usize::from(self.addr) * 2;
                                self.data[i] = 0xFF;
                                self.data[i + 1] = 0xFF;
                            }
                            self.phase = 4;
                        }
                    }
                }
            }
            2 => {
                self.bits = (self.bits << 1) | u32::from(di);
                self.count += 1;
                if self.count == 16 {
                    let word = (self.bits & 0xFFFF) as u16;
                    if self.writable {
                        if self.opcode == 1 {
                            let i = usize::from(self.addr) * 2;
                            let bytes = word.to_be_bytes();
                            self.data[i] = bytes[0];
                            self.data[i + 1] = bytes[1];
                        } else {
                            let bytes = word.to_be_bytes();
                            for chunk in self.data.as_chunks_mut::<2>().0 {
                                *chunk = bytes;
                            }
                        }
                    }
                    self.out = true;
                    self.phase = 4;
                }
            }
            3 => {
                if self.out_bits > 0 {
                    self.out_bits -= 1;
                    self.out = ((self.shift_out >> self.out_bits) & 1) != 0;
                    if self.out_bits == 0 {
                        self.addr = (self.addr + 1) & 0x3F;
                        let i = usize::from(self.addr) * 2;
                        self.shift_out = u16::from_be_bytes([self.data[i], self.data[i + 1]]);
                        self.out_bits = 16;
                    }
                }
            }
            _ => {
                self.out = true;
            }
        }
    }

    fn output(&self) -> bool {
        self.out
    }

    fn load(&mut self, bytes: &[u8]) {
        let len = bytes.len().min(self.data.len());
        self.data[..len].copy_from_slice(&bytes[..len]);
    }
}

impl Stateful for Eeprom93c46x16 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"E946", 1, |io, _| {
            self.data.state(io);
            self.cs.state(io);
            self.clk.state(io);
            self.phase.state(io);
            self.bits.state(io);
            self.count.state(io);
            self.opcode.state(io);
            self.addr.state(io);
            self.shift_out.state(io);
            self.out_bits.state(io);
            self.out.state(io);
            self.writable.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// Sound hardware variants
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VsSoundType {
    /// Z80 + YM2610 (8 MHz) with `spinlbrk` I/O map (port 00 bank, 14 latch/ack, 18..1B YM2610).
    Ym2610Spinlbrk,
    /// Z80 + YM2610 (8 MHz) with `pspikes`/`aerofgt`/`taotaido` I/O map (00..03 YM, 04 bank, 08 ack, 0C latch).
    Ym2610Aerofgt,
    /// Z80 + YM2610 (8 MHz) with `f1gp`/`f1gp2` I/O map (00/0C bank +0x8000, 14 latch/ack, 18..1B YM).
    Ym2610F1Gp,
    /// Z80 + YM2610 (8 MHz) with `crshrace`/`inufuku` I/O map (00 bank, 04 latch/ack, 08..0B YM).
    Ym2610Crshrace,
    /// Z80 + YM2610 (8 MHz) with `welltris` I/O map (00 bank, 08..0B YM, 10 latch, 18 ack).
    Ym2610Welltris,
    /// Z80 + YM2151 + uPD7759 (`rpunch`, `svolley`).
    Ym2151UpdRpunch,
    /// Z80 + YM2151 (`spikes91`).
    Ym2151Spikes91,
    /// Z80 + YM3812 + OKI6295 (`kickball`).
    Ym3812OkiKickball,
    /// Z80 + YM3812 + OKI6295 memory-mapped (`wbbc97`).
    Ym3812OkiWbbc97,
    /// Z80 + YM3812 + uPD7759 (`karatblzbl`).
    Ym3812UpdKaratblzBl,
    /// Z80 + banked OKI6295 (`aerfboot`).
    Z80OkiAerfboot,
    /// Direct 68000-driven OKI6295 (`pspikesb`, `pspikesc`, `aerfboo2`, `f1gpbl`).
    DirectOki,
}

#[derive(Clone, Copy)]
struct VsProfile {
    m68k_clock_hz: u64,
    z80_clock_hz: u64,
    refresh_hz: f64,
    has_sub_m68k: bool,
    sound_type: VsSoundType,
    synth_clock_hz: u64,
    oki_clock_hz: u64,
    oki_pin7_high: bool,
    oki_bank_base: usize,
    pal_format: VsPalFormat,
    pal_entries: usize,
    /// MAME's routes of the YM2610's SSG and its other two outputs to one speaker.
    opnb_mono: Option<(f64, f64)>,
    vis_x: usize,
    vis_y: usize,
    addr_mask: u32,
}

impl VsProfile {
    fn for_machine(m: VSystemMachine) -> Self {
        let mut p = Self {
            m68k_clock_hz: 10_000_000,
            z80_clock_hz: 5_000_000,
            refresh_hz: 60.0,
            has_sub_m68k: false,
            sound_type: VsSoundType::Ym2610Spinlbrk,
            synth_clock_hz: 8_000_000,
            oki_clock_hz: 1_056_000,
            oki_pin7_high: true,
            oki_bank_base: 0,
            pal_format: VsPalFormat::Xrgb555,
            pal_entries: 1024,
            opnb_mono: None,
            vis_x: 0,
            vis_y: 0,
            addr_mask: 0x00FF_FFFF,
        };
        match m {
            VSystemMachine::Pspikes => {
                p.refresh_hz = 61.31;
                p.pal_entries = 2048;
                p.vis_x = 4;
            }
            VSystemMachine::PspikesB => {
                p.z80_clock_hz = 0;
                p.sound_type = VsSoundType::DirectOki;
                p.oki_pin7_high = false;
                p.pal_entries = 2048;
                p.vis_x = 4;
            }
            VSystemMachine::PspikesC => {
                p.z80_clock_hz = 0;
                p.sound_type = VsSoundType::DirectOki;
                p.oki_pin7_high = true;
                p.pal_entries = 2048;
                p.vis_x = 4;
            }
            VSystemMachine::Spikes91 => {
                p.z80_clock_hz = 3_000_000;
                p.sound_type = VsSoundType::Ym2151Spikes91;
                p.synth_clock_hz = 3_000_000;
                p.pal_entries = 2048;
                p.vis_y = 4;
            }
            VSystemMachine::Wbbc97 => {
                p.z80_clock_hz = 4_000_000;
                p.sound_type = VsSoundType::Ym3812OkiWbbc97;
                p.synth_clock_hz = 3_579_545;
                p.pal_entries = 2048;
                p.vis_x = 14;
            }
            VSystemMachine::Kickball => {
                p.z80_clock_hz = 4_000_000;
                p.sound_type = VsSoundType::Ym3812OkiKickball;
                p.synth_clock_hz = 4_000_000;
                p.oki_clock_hz = 1_000_000;
                p.oki_pin7_high = false;
                p.pal_entries = 2048;
                p.vis_x = 4;
            }
            VSystemMachine::Karatblz => {
                p.z80_clock_hz = 4_000_000;
                p.vis_x = 8;
                p.addr_mask = 0x000F_FFFF;
            }
            VSystemMachine::KaratblzBl => {
                p.z80_clock_hz = 4_000_000;
                p.sound_type = VsSoundType::Ym3812UpdKaratblzBl;
                p.synth_clock_hz = 4_000_000;
                p.vis_x = 8;
                p.addr_mask = 0x000F_FFFF;
            }
            VSystemMachine::Spinlbrk => {
                p.vis_x = 8;
            }
            VSystemMachine::Turbofrc => {
                p.refresh_hz = 61.31;
                p.addr_mask = 0x000F_FFFF;
            }
            VSystemMachine::AerofgtB => {
                p.z80_clock_hz = 4_000_000;
                p.sound_type = VsSoundType::Ym2610Aerofgt;
                p.vis_x = 12;
            }
            VSystemMachine::Aerfboot => {
                p.z80_clock_hz = 4_000_000;
                p.sound_type = VsSoundType::Z80OkiAerfboot;
                p.oki_bank_base = 0x20000;
                p.vis_x = 12;
            }
            VSystemMachine::Aerfboo2 => {
                p.z80_clock_hz = 0;
                p.sound_type = VsSoundType::DirectOki;
                p.vis_x = 12;
            }
            VSystemMachine::Aerofgt => {
                p.refresh_hz = 61.31;
                p.sound_type = VsSoundType::Ym2610Aerofgt;
            }
            VSystemMachine::Rpunch | VSystemMachine::Svolley => {
                p.m68k_clock_hz = 8_000_000;
                p.z80_clock_hz = 4_000_000;
                p.sound_type = VsSoundType::Ym2151UpdRpunch;
                p.synth_clock_hz = 4_000_000;
                p.vis_x = 8;
                p.addr_mask = 0x000F_FFFF;
            }
            VSystemMachine::F1Gp => {
                p.has_sub_m68k = true;
                p.sound_type = VsSoundType::Ym2610F1Gp;
                p.pal_entries = 2048;
                p.vis_y = 8;
            }
            VSystemMachine::F1GpBl => {
                p.has_sub_m68k = true;
                p.z80_clock_hz = 0;
                p.sound_type = VsSoundType::DirectOki;
                p.oki_clock_hz = 1_000_000;
                p.pal_entries = 2048;
                p.vis_y = 8;
            }
            VSystemMachine::F1Gp2 => {
                p.has_sub_m68k = true;
                p.sound_type = VsSoundType::Ym2610F1Gp;
                p.pal_entries = 2048;
            }
            VSystemMachine::Crshrace => {
                p.m68k_clock_hz = 16_000_000;
                p.z80_clock_hz = 4_000_000;
                p.sound_type = VsSoundType::Ym2610Crshrace;
                p.pal_format = VsPalFormat::Xgbr555;
                p.pal_entries = 2048;
            }
            VSystemMachine::Taotaido => {
                p.m68k_clock_hz = 16_000_000;
                p.z80_clock_hz = 5_000_000;
                p.sound_type = VsSoundType::Ym2610Aerofgt;
                p.pal_entries = 2048;
            }
            VSystemMachine::Welltris => {
                p.z80_clock_hz = 4_000_000;
                p.sound_type = VsSoundType::Ym2610Welltris;
                p.opnb_mono = Some((0.75, 0.75));
                p.pal_entries = 2048;
                p.vis_x = 15;
                p.vis_y = 8;
            }
            VSystemMachine::Quiz18k => {
                p.z80_clock_hz = 4_000_000;
                p.sound_type = VsSoundType::Ym2610Welltris;
                p.opnb_mono = Some((0.75, 0.75));
                p.pal_entries = 2048;
                p.vis_x = 15;
            }
            VSystemMachine::Inufuku | VSystemMachine::Dunk3On3 => {
                p.m68k_clock_hz = 16_000_000;
                p.z80_clock_hz = 8_000_000;
                p.sound_type = VsSoundType::Ym2610Crshrace;
                p.pal_format = VsPalFormat::Xgbr555;
                p.pal_entries = 4096;
                p.opnb_mono = Some((0.50, 0.25));
            }
        }
        p
    }
}

// ---------------------------------------------------------------------------
// Z80 sound subsystem + bus
// ---------------------------------------------------------------------------

struct VsAudioState {
    sound_type: VsSoundType,
    z80_rom: Vec<u8>,
    sound_bank_rom: Vec<u8>,
    z80_ram: Vec<u8>,
    z80_bank: u8,
    latch: u8,
    latch_pending: bool,
    nmi_edge: bool,
    ym2610: Ym2610,
    /// The YM2610's gain on a board with one speaker.
    opnb_gain: Option<i32>,
    ym2151: Ym2151,
    ym3812: Opl,
    oki: Oki6295,
    upd: Upd7759,
    upd_bank: u8,
    adpcm_a: Vec<u8>,
    adpcm_b: Vec<u8>,
    oki_rom: Vec<u8>,
    oki_bank: u8,
    oki_bank_base: usize,
    upd_rom: Vec<u8>,
    // Pre-allocated native sample scratch buffers (zero per-frame alloc once warm)
    ym_stereo_buf: Vec<i16>,
    opl_mono_buf: Vec<i16>,
    oki_mono_buf: Vec<i16>,
    upd_mono_buf: Vec<i16>,
    // Fractional sample accumulators (fixed-point 32.32 via u64 numerator/denominator)
    synth_clk_acc: u64,
    oki_clk_acc: u64,
    upd_clk_acc: u64,
    synth_clock_hz: u64,
    oki_clock_hz: u64,
}

impl VsAudioState {
    fn new(rom_set: &LoadedRomSet, profile: &VsProfile) -> Self {
        let z80_rom = rom_set
            .region("audiocpu")
            .or_else(|| rom_set.region("soundbank"))
            .map(<[u8]>::to_vec)
            .unwrap_or_default();
        let sound_bank_rom =
            rom_set.region("soundbank").map(<[u8]>::to_vec).unwrap_or_else(|| z80_rom.clone());
        let adpcm_a = rom_set.region("ymsnd:adpcma").map(<[u8]>::to_vec).unwrap_or_default();
        let adpcm_b = rom_set.region("ymsnd:adpcmb").map(<[u8]>::to_vec).unwrap_or_default();
        let mut oki_rom = rom_set.region("oki").map(<[u8]>::to_vec).unwrap_or_default();
        let upd_rom = rom_set.region("upd").map(<[u8]>::to_vec).unwrap_or_default();

        // f1gpbl ROM_CONTINUE rearrangement: [0x30000..0x80000] moves to [0x40000..0x90000].
        if rom_set.desc.shortname == "f1gpbl" && oki_rom.len() >= 0x90000 {
            oki_rom.copy_within(0x30000..0x80000, 0x40000);
            oki_rom[0x30000..0x40000].fill(0);
        }

        let mut oki = Oki6295::new(profile.oki_pin7_high);
        oki.reset();
        let mut upd = Upd7759::new(UpdMode::Standalone);
        upd.reset();

        // Each side has the SSG, so on one speaker it comes twice.
        let ssg = profile.opnb_mono.map_or(0.75, |(ssg, fm)| ssg / (2.0 * fm));
        let mut ym2610 = Ym2610::new();
        ym2610.set_ssg_level(route(ssg, YM2610_SSG));
        ym2610.set_adpcm_a_level(route(1.0, YM2610_ADPCM_A));
        let opnb_gain = profile.opnb_mono.map(|(_, fm)| route(fm, 1.0));

        Self {
            sound_type: profile.sound_type,
            z80_rom,
            sound_bank_rom,
            z80_ram: vec![0; 0x800],
            z80_bank: 0,
            latch: 0,
            latch_pending: false,
            nmi_edge: false,
            ym2610,
            opnb_gain,
            ym2151: Ym2151::new(),
            ym3812: Opl::ym3812(),
            oki,
            upd,
            upd_bank: 0,
            adpcm_a,
            adpcm_b,
            oki_rom,
            oki_bank: 0,
            oki_bank_base: profile.oki_bank_base,
            upd_rom,
            ym_stereo_buf: Vec::with_capacity(2048),
            opl_mono_buf: Vec::with_capacity(1024),
            oki_mono_buf: Vec::with_capacity(512),
            upd_mono_buf: Vec::with_capacity(512),
            synth_clk_acc: 0,
            oki_clk_acc: 0,
            upd_clk_acc: 0,
            synth_clock_hz: profile.synth_clock_hz,
            oki_clock_hz: profile.oki_clock_hz,
        }
    }

    fn reset(&mut self) {
        self.z80_ram.fill(0);
        self.z80_bank = 0;
        self.latch = 0;
        self.latch_pending = false;
        self.nmi_edge = false;
        self.ym2610.reset();
        self.ym2151.reset();
        self.ym3812.reset();
        self.oki.reset();
        self.upd.reset();
        self.upd_bank = 0;
        self.oki_bank = 0;
        self.synth_clk_acc = 0;
        self.oki_clk_acc = 0;
        self.upd_clk_acc = 0;
    }

    fn write_latch(&mut self, val: u8) {
        self.latch = val;
        let was_pending = self.latch_pending;
        self.latch_pending = true;
        match self.sound_type {
            VsSoundType::Ym2610Spinlbrk
            | VsSoundType::Ym2610Aerofgt
            | VsSoundType::Ym2610F1Gp
            | VsSoundType::Ym2610Crshrace
            | VsSoundType::Ym2610Welltris
            | VsSoundType::Ym3812OkiKickball
            | VsSoundType::Ym3812OkiWbbc97
            | VsSoundType::Z80OkiAerfboot => {
                if !was_pending {
                    self.nmi_edge = true;
                }
            }
            VsSoundType::Ym3812UpdKaratblzBl => {
                self.nmi_edge = true;
            }
            VsSoundType::Ym2151UpdRpunch | VsSoundType::Ym2151Spikes91 | VsSoundType::DirectOki => {
                // Uses /INT line (level-driven) or no Z80.
            }
        }
    }

    fn oki_banked_view(&self, scratch: &mut Vec<u8>) -> bool {
        let needs_bank =
            matches!(self.sound_type, VsSoundType::DirectOki | VsSoundType::Z80OkiAerfboot)
                && self.oki_rom.len() > 0x40000;
        if !needs_bank {
            return false;
        }
        scratch.resize(0x40000, 0);
        let lo_len = self.oki_rom.len().min(0x20000);
        scratch[..lo_len].copy_from_slice(&self.oki_rom[..lo_len]);
        let bank_off = self.oki_bank_base + usize::from(self.oki_bank & 3) * 0x20000;
        if bank_off < self.oki_rom.len() {
            let hi_len = (self.oki_rom.len() - bank_off).min(0x20000);
            scratch[0x20000..0x20000 + hi_len]
                .copy_from_slice(&self.oki_rom[bank_off..bank_off + hi_len]);
        }
        true
    }

    fn oki_write(&mut self, data: u8) {
        let mut banked = Vec::new();
        if self.oki_banked_view(&mut banked) {
            self.oki.write(data, &banked);
        } else {
            let rom = &self.oki_rom;
            self.oki.write(data, rom);
        }
    }

    fn begin_frame(&mut self) {
        self.ym_stereo_buf.clear();
        self.opl_mono_buf.clear();
        self.oki_mono_buf.clear();
        self.upd_mono_buf.clear();
    }

    /// Advances active audio chips by `slice_num / slice_den` of one second.
    fn step_slice(&mut self, slice_hz_num: u64, slice_hz_den: u64, render_audio: bool) {
        // 1. Primary FM/PSG synth
        match self.sound_type {
            VsSoundType::Ym2610Spinlbrk
            | VsSoundType::Ym2610Aerofgt
            | VsSoundType::Ym2610F1Gp
            | VsSoundType::Ym2610Crshrace
            | VsSoundType::Ym2610Welltris => {
                let cps = u64::from(forge_ym2610::CLOCKS_PER_SAMPLE);
                self.synth_clk_acc += self.synth_clock_hz * slice_hz_num;
                let step_denom = slice_hz_den * cps;
                let samples = (self.synth_clk_acc / step_denom) as u32;
                self.synth_clk_acc %= step_denom;
                if render_audio {
                    for _ in 0..samples {
                        let (l, r) = self.ym2610.step_sample(&self.adpcm_a, &self.adpcm_b);
                        self.ym_stereo_buf.push(l);
                        self.ym_stereo_buf.push(r);
                    }
                } else if samples > 0 {
                    self.ym2610.step_timers_only(samples);
                }
            }
            VsSoundType::Ym2151UpdRpunch | VsSoundType::Ym2151Spikes91 => {
                let cps = u64::from(forge_ym2151::CLOCKS_PER_SAMPLE);
                self.synth_clk_acc += self.synth_clock_hz * slice_hz_num;
                let step_denom = slice_hz_den * cps;
                let samples = (self.synth_clk_acc / step_denom) as u32;
                self.synth_clk_acc %= step_denom;
                if render_audio {
                    for _ in 0..samples {
                        let (l, r) = self.ym2151.step_sample();
                        self.ym_stereo_buf.push(l);
                        self.ym_stereo_buf.push(r);
                    }
                } else if samples > 0 {
                    self.ym2151.step_timers_only(samples);
                }
            }
            VsSoundType::Ym3812OkiKickball
            | VsSoundType::Ym3812OkiWbbc97
            | VsSoundType::Ym3812UpdKaratblzBl => {
                let cps = u64::from(forge_opl::OPL_CLOCKS_PER_SAMPLE);
                self.synth_clk_acc += self.synth_clock_hz * slice_hz_num;
                let step_denom = slice_hz_den * cps;
                let samples = (self.synth_clk_acc / step_denom) as u32;
                self.synth_clk_acc %= step_denom;
                if render_audio {
                    for _ in 0..samples {
                        let s = self.ym3812.step_sample();
                        self.opl_mono_buf.push(s);
                    }
                } else if samples > 0 {
                    self.ym3812.step_timers_only(samples);
                }
            }
            VsSoundType::Z80OkiAerfboot | VsSoundType::DirectOki => {}
        }

        // 2. OKI6295 ADPCM where present
        if matches!(
            self.sound_type,
            VsSoundType::Ym3812OkiKickball
                | VsSoundType::Ym3812OkiWbbc97
                | VsSoundType::Z80OkiAerfboot
                | VsSoundType::DirectOki
        ) {
            let cps = u64::from(self.oki.clocks_per_sample());
            self.oki_clk_acc += self.oki_clock_hz * slice_hz_num;
            let step_denom = slice_hz_den * cps;
            let samples = (self.oki_clk_acc / step_denom) as u32;
            self.oki_clk_acc %= step_denom;
            if samples > 0 {
                let mut banked = Vec::new();
                let use_banked = self.oki_banked_view(&mut banked);
                let rom = if use_banked { banked.as_slice() } else { self.oki_rom.as_slice() };
                for _ in 0..samples {
                    let s = self.oki.step_sample(rom);
                    if render_audio {
                        self.oki_mono_buf.push(s);
                    }
                }
            }
        }

        // 3. NEC uPD7759 speech ADPCM where present (640 kHz default clock, 160 kHz / 4 = 40 kHz native step)
        if matches!(
            self.sound_type,
            VsSoundType::Ym2151UpdRpunch | VsSoundType::Ym3812UpdKaratblzBl
        ) {
            const UPD_CLOCK_HZ: u64 = 640_000;
            let cps = u64::from(self.upd.clocks_per_sample().max(1));
            self.upd_clk_acc += UPD_CLOCK_HZ * slice_hz_num;
            let step_denom = slice_hz_den * cps;
            let samples = (self.upd_clk_acc / step_denom) as u32;
            self.upd_clk_acc %= step_denom;
            if samples > 0 {
                let rom_off = usize::from(self.upd_bank & 1) * 0x20000;
                let rom = if rom_off < self.upd_rom.len() {
                    &self.upd_rom[rom_off..]
                } else {
                    &self.upd_rom
                };
                for _ in 0..samples {
                    let s = self.upd.step_sample(rom);
                    if render_audio {
                        self.upd_mono_buf.push(s);
                    }
                }
            }
        }
    }

    fn mix_into(&self, mixer: &mut AudioMixer) {
        if !self.ym_stereo_buf.is_empty() {
            match (self.sound_type, self.opnb_gain) {
                (VsSoundType::Ym2151UpdRpunch | VsSoundType::Ym2151Spikes91, _) => {
                    mixer.mix_resampled_sum(&self.ym_stereo_buf, route(0.50, YM2151));
                }
                (_, Some(gain)) => mixer.mix_resampled_sum(&self.ym_stereo_buf, gain),
                _ => mixer.mix_resampled_stereo(&self.ym_stereo_buf, 256),
            }
        }
        if !self.opl_mono_buf.is_empty() {
            mixer.mix_resampled_mono(&self.opl_mono_buf, route(1.0, OPL));
        }
        if !self.oki_mono_buf.is_empty() {
            let gain = if self.sound_type == VsSoundType::Ym3812OkiWbbc97 { 0.50 } else { 1.0 };
            mixer.mix_resampled_mono(&self.oki_mono_buf, route(gain, MSM6295));
        }
        if !self.upd_mono_buf.is_empty() {
            let rpunch = self.sound_type == VsSoundType::Ym2151UpdRpunch;
            let gain = if rpunch { 0.50 } else { 1.0 };
            mixer.mix_resampled_mono(&self.upd_mono_buf, route(gain, UPD7759));
        }
    }
}

impl Stateful for VsAudioState {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"VSAU", 1, |io, _| {
            self.z80_ram.state(io);
            self.z80_bank.state(io);
            self.latch.state(io);
            self.latch_pending.state(io);
            self.nmi_edge.state(io);
            self.ym2610.state(io);
            self.ym2151.state(io);
            self.ym3812.state(io);
            self.oki.state(io);
            self.upd.state(io);
            self.upd_bank.state(io);
            self.oki_bank.state(io);
            self.synth_clk_acc.state(io);
            self.oki_clk_acc.state(io);
            self.upd_clk_acc.state(io);
        });
    }
}

impl Z80Bus for VsAudioState {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match self.sound_type {
            VsSoundType::Ym2610Spinlbrk
            | VsSoundType::Ym2610Aerofgt
            | VsSoundType::Ym2610F1Gp
            | VsSoundType::Ym2610Crshrace
            | VsSoundType::Ym2610Welltris => match addr {
                0x0000..=0x77FF => self.z80_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0x7800..=0x7FFF => self.z80_ram[usize::from(addr - 0x7800)],
                0x8000..=0xFFFF => {
                    let bank_base = if self.sound_type == VsSoundType::Ym2610F1Gp {
                        0x8000 + usize::from(self.z80_bank & 1) * 0x8000
                    } else {
                        usize::from(self.z80_bank & 3) * 0x8000
                    };
                    let idx = bank_base + usize::from(addr - 0x8000);
                    if self.sound_bank_rom.is_empty() {
                        0xFF
                    } else {
                        self.sound_bank_rom[idx % self.sound_bank_rom.len()]
                    }
                }
            },
            VsSoundType::Ym2151UpdRpunch => match addr {
                0x0000..=0xEFFF => self.z80_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0xF000..=0xF001 => self.ym2151.read_port((addr & 1) as u8),
                0xF200 => {
                    self.latch_pending = false;
                    self.latch
                }
                0xF800..=0xFFFF => self.z80_ram[usize::from(addr - 0xF800)],
                _ => 0xFF,
            },
            VsSoundType::Ym2151Spikes91 => match addr {
                0x0000..=0xDFFF => self.z80_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0xE000..=0xE001 => self.ym2151.read_port((addr & 1) as u8),
                0xE800 => {
                    self.latch_pending = false;
                    self.latch
                }
                0xF800..=0xFFFF => self.z80_ram[usize::from(addr - 0xF800)],
                _ => 0xFF,
            },
            VsSoundType::Ym3812OkiKickball | VsSoundType::Ym3812UpdKaratblzBl => match addr {
                0x0000..=0xEFFF => self.z80_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0xF000..=0xF7FF => self.z80_ram[usize::from(addr - 0xF000)],
                0xF800 => {
                    if self.sound_type == VsSoundType::Ym3812UpdKaratblzBl {
                        self.latch_pending = false;
                    }
                    self.latch
                }
                _ => 0xFF,
            },
            VsSoundType::Ym3812OkiWbbc97 => match addr {
                0x0000..=0xEFFF => self.z80_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0xF000..=0xF7FF => self.z80_ram[usize::from(addr - 0xF000)],
                0xF800 => self.oki.read_status(),
                0xFC20 => {
                    self.latch_pending = false;
                    self.latch
                }
                _ => 0xFF,
            },
            VsSoundType::Z80OkiAerfboot => match addr {
                0x0000..=0x7FFF => self.z80_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0x8000..=0x87FF => self.z80_ram[usize::from(addr - 0x8000)],
                0x9800 => self.oki.read_status(),
                0xA000 => {
                    self.latch_pending = false;
                    self.latch
                }
                _ => 0xFF,
            },
            VsSoundType::DirectOki => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, value: u8, _at: u64) {
        match self.sound_type {
            VsSoundType::Ym2610Spinlbrk
            | VsSoundType::Ym2610Aerofgt
            | VsSoundType::Ym2610F1Gp
            | VsSoundType::Ym2610Crshrace
            | VsSoundType::Ym2610Welltris => {
                if (0x7800..=0x7FFF).contains(&addr) {
                    self.z80_ram[usize::from(addr - 0x7800)] = value;
                }
            }
            VsSoundType::Ym2151UpdRpunch => match addr {
                0xF000..=0xF001 => self.ym2151.write_port((addr & 1) as u8, value),
                0xF400 => {
                    self.upd_bank = value & 1;
                    self.upd.set_reset((value & 0x80) == 0);
                }
                0xF600 => {
                    self.upd.write_port(value);
                    let rom_off = usize::from(self.upd_bank & 1) * 0x20000;
                    let rom = if rom_off < self.upd_rom.len() {
                        &self.upd_rom[rom_off..]
                    } else {
                        &self.upd_rom
                    };
                    self.upd.set_start(false, rom);
                    self.upd.set_start(true, rom);
                }
                0xF800..=0xFFFF => self.z80_ram[usize::from(addr - 0xF800)] = value,
                _ => {}
            },
            VsSoundType::Ym2151Spikes91 => match addr {
                0xE000..=0xE001 => self.ym2151.write_port((addr & 1) as u8, value),
                0xF800..=0xFFFF => self.z80_ram[usize::from(addr - 0xF800)] = value,
                _ => {}
            },
            VsSoundType::Ym3812OkiKickball | VsSoundType::Ym3812UpdKaratblzBl => {
                if (0xF000..=0xF7FF).contains(&addr) {
                    self.z80_ram[usize::from(addr - 0xF000)] = value;
                }
            }
            VsSoundType::Ym3812OkiWbbc97 => match addr {
                0xF000..=0xF7FF => self.z80_ram[usize::from(addr - 0xF000)] = value,
                0xF800 => self.oki_write(value),
                0xF810..=0xF811 => self.ym3812.write_port((addr & 1) as u8, value),
                _ => {}
            },
            VsSoundType::Z80OkiAerfboot => match addr {
                0x8000..=0x87FF => self.z80_ram[usize::from(addr - 0x8000)] = value,
                0x9000 => {
                    if (value & 0x04) != 0 {
                        self.oki_bank = value & 0x03;
                    }
                }
                0x9800 => self.oki_write(value),
                _ => {}
            },
            VsSoundType::DirectOki => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        match self.sound_type {
            VsSoundType::Ym2610Spinlbrk | VsSoundType::Ym2610F1Gp => match p {
                0x14 => self.latch,
                0x18..=0x1B => self.ym2610.read_port(p - 0x18),
                _ => 0xFF,
            },
            VsSoundType::Ym2610Aerofgt => match p {
                0x00..=0x03 => self.ym2610.read_port(p),
                0x0C => self.latch,
                _ => 0xFF,
            },
            VsSoundType::Ym2610Crshrace => match p {
                0x04 => self.latch,
                0x08..=0x0B => self.ym2610.read_port(p - 0x08),
                _ => 0xFF,
            },
            VsSoundType::Ym2610Welltris => match p {
                0x08..=0x0B => self.ym2610.read_port(p - 0x08),
                0x10 => self.latch,
                _ => 0xFF,
            },
            VsSoundType::Ym3812OkiKickball => match p {
                0x00 => self.ym3812.read_status(),
                0x40 => self.oki.read_status(),
                _ => 0xFF,
            },
            VsSoundType::Ym3812UpdKaratblzBl => match p {
                0x00 => self.ym3812.read_status(),
                _ => 0xFF,
            },
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        match self.sound_type {
            VsSoundType::Ym2610Spinlbrk => match p {
                0x00 => self.z80_bank = value & 0x03,
                0x14 => self.latch_pending = false,
                0x18..=0x1B => self.ym2610.write_port(p - 0x18, value),
                _ => {}
            },
            VsSoundType::Ym2610F1Gp => match p {
                0x00 | 0x0C => self.z80_bank = value & 0x01,
                0x14 => self.latch_pending = false,
                0x18..=0x1B => self.ym2610.write_port(p - 0x18, value),
                _ => {}
            },
            VsSoundType::Ym2610Aerofgt => match p {
                0x00..=0x03 => self.ym2610.write_port(p, value),
                0x04 => self.z80_bank = value & 0x03,
                0x08 => self.latch_pending = false,
                _ => {}
            },
            VsSoundType::Ym2610Crshrace => match p {
                0x00 => self.z80_bank = value & 0x03,
                0x04 => self.latch_pending = false,
                0x08..=0x0B => self.ym2610.write_port(p - 0x08, value),
                _ => {}
            },
            VsSoundType::Ym2610Welltris => match p {
                0x00 => self.z80_bank = value & 0x03,
                0x08..=0x0B => self.ym2610.write_port(p - 0x08, value),
                0x18 => self.latch_pending = false,
                _ => {}
            },
            VsSoundType::Ym3812OkiKickball => match p {
                0x00 => self.ym3812.write_port(0, value),
                0x20 => self.ym3812.write_port(1, value),
                0x40 => self.oki_write(value),
                0xC0 => self.latch_pending = false,
                _ => {}
            },
            VsSoundType::Ym3812UpdKaratblzBl => match p {
                0x00 => self.ym3812.write_port(0, value),
                0x20 => self.ym3812.write_port(1, value),
                0x40 => {
                    self.upd.write_port(value);
                    let rom = self.upd_rom.clone();
                    self.upd.set_start(false, &rom);
                    self.upd.set_start(true, &rom);
                }
                0x80 => self.upd.set_reset((value & 0x80) == 0),
                _ => {}
            },
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        match self.sound_type {
            VsSoundType::Ym2610Spinlbrk
            | VsSoundType::Ym2610Aerofgt
            | VsSoundType::Ym2610F1Gp
            | VsSoundType::Ym2610Crshrace
            | VsSoundType::Ym2610Welltris => self.ym2610.irq(),
            VsSoundType::Ym2151UpdRpunch => self.ym2151.irq() || self.latch_pending,
            VsSoundType::Ym2151Spikes91 => self.latch_pending,
            VsSoundType::Ym3812OkiKickball
            | VsSoundType::Ym3812OkiWbbc97
            | VsSoundType::Ym3812UpdKaratblzBl => self.ym3812.irq(),
            VsSoundType::Z80OkiAerfboot | VsSoundType::DirectOki => false,
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.int(at) { at } else { u64::MAX }
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.nmi_edge {
            self.nmi_edge = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.nmi_edge { at } else { u64::MAX }
    }
}

// ---------------------------------------------------------------------------
// Main board state & M68k bus
// ---------------------------------------------------------------------------

struct VsHardware {
    machine: VSystemMachine,
    shortname: &'static str,
    profile: VsProfile,

    // ROMs
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    user1_rom: Vec<u8>,
    user2_rom: Vec<u8>,
    spr_lookup_rom: Vec<u16>,

    // Decoded GFX planes
    gfx_bg0: Vec<u8>,
    gfx_bg1: Vec<u8>,
    gfx_spr0: Vec<u8>,
    gfx_spr1: Vec<u8>,
    gfx_roz: Vec<u8>,

    // Work / shared / video RAMs (16-bit big-endian words)
    work_ram: Vec<u16>,
    work_ram2: Vec<u16>,
    sub_ram: Vec<u16>,
    shared_ram: Vec<u16>,
    vram0: Vec<u16>,
    vram1: Vec<u16>,
    tx_ram: Vec<u16>,
    raster_ram: Vec<u16>,
    spriteram: Vec<u16>,
    spriteram_buf: Vec<u16>,
    spriteram_buf2: Vec<u16>,
    spr_lookup0: Vec<u16>,
    spr_lookup1: Vec<u16>,
    spr_lookup_buf: Vec<u16>,
    spr_lookup_buf2: Vec<u16>,
    pixel_ram: Vec<u16>,
    roz_gfx_ram: Vec<u16>,
    f1gpbl_fgregs: [u16; 2],
    f1gpbl_rozregs: [u16; 5],
    palette_ram: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,

    // Video registers & custom chips
    gfxbank: [u8; 8],
    bank_words: [u16; 4],
    scrollx: [u16; 2],
    scrolly: [u16; 2],
    flip_screen: bool,
    char_pal_bank: u16,
    spr_pal_bank: u16,
    pixel_pal_bank: u16,
    spikes91_lookup: u16,
    bitmap_enable: u16,
    videoflags: u16,
    rpunch_spr_num: u8,
    rpunch_spr_pri: u8,
    gga_addr: u8,
    gga_reg_0b: u8,
    gfxctrl: u8,
    roz_bank: u8,
    bg_raster_en: bool,
    taotaido_sprbank: [u8; 8],
    io1: Vs9209,
    io2: Vs9209,
    k053936: K053936,
    eeprom: Eeprom93c46x16,

    // Interrupts & inputs
    main_irq: u8,
    sub_irq: u8,
    input: FrameInput,
    config: DriverConfig,
    audio: VsAudioState,
}

impl VsHardware {
    fn write_palette_word(&mut self, idx: usize, val: u16, mask: u16) {
        if idx < self.palette_ram.len() {
            let cur = (self.palette_ram[idx] & !mask) | (val & mask);
            self.palette_ram[idx] = cur;
            self.palette_rgba[idx] = decode_vs_color(cur, self.profile.pal_format);
        }
    }

    fn rebuild_palette_rgba(&mut self) {
        for (i, &w) in self.palette_ram.iter().enumerate() {
            self.palette_rgba[i] = decode_vs_color(w, self.profile.pal_format);
        }
    }

    fn rebuild_roz_gfx_from_ram(&mut self) {
        if self.roz_gfx_ram.is_empty() {
            return;
        }
        let tiles = self.roz_gfx_ram.len() / 64;
        self.gfx_roz.resize(tiles * 256, 0);
        let mut tile_bytes = [0u8; 128];
        for t in 0..tiles {
            for w in 0..64 {
                let bytes = self.roz_gfx_ram[t * 64 + w].to_be_bytes();
                tile_bytes[w * 2] = bytes[0];
                tile_bytes[w * 2 + 1] = bytes[1];
            }
            decode_single_16x16_4bpp_msb(&tile_bytes, &mut self.gfx_roz[t * 256..(t + 1) * 256]);
        }
    }

    fn write_roz_gfx_ram(&mut self, offset: usize, data: u16, mask: u16) {
        if offset >= self.roz_gfx_ram.len() {
            return;
        }
        self.roz_gfx_ram[offset] = (self.roz_gfx_ram[offset] & !mask) | (data & mask);
        let t = offset / 64;
        if (t + 1) * 256 <= self.gfx_roz.len() {
            let mut tile_bytes = [0u8; 128];
            for w in 0..64 {
                let bytes = self.roz_gfx_ram[t * 64 + w].to_be_bytes();
                tile_bytes[w * 2] = bytes[0];
                tile_bytes[w * 2 + 1] = bytes[1];
            }
            decode_single_16x16_4bpp_msb(&tile_bytes, &mut self.gfx_roz[t * 256..(t + 1) * 256]);
        }
    }

    #[inline]
    fn pad_active_low_8(pad: ArcadePad, buttons: u8) -> u8 {
        let mut v = 0xFFu8;
        if pad.has(ArcadePad::UP) {
            v &= !0x01;
        }
        if pad.has(ArcadePad::DOWN) {
            v &= !0x02;
        }
        if pad.has(ArcadePad::LEFT) {
            v &= !0x04;
        }
        if pad.has(ArcadePad::RIGHT) {
            v &= !0x08;
        }
        if buttons >= 1 && pad.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if buttons >= 2 && pad.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        if buttons >= 3 && pad.has(ArcadePad::BTN3) {
            v &= !0x40;
        }
        if buttons >= 4 && pad.has(ArcadePad::BTN4) {
            v &= !0x80;
        }
        v
    }

    /// The driving layout (`cab_board::drive`) on a joystick racer's switches: the stick or
    /// the D-pad steers, R2/A and L2/B are the gas and brake buttons, X is f1gp2's turbo or
    /// crshrace's button 3; up and down do nothing.
    #[inline]
    fn racing_pad_active_low(&self, player: usize, is_f1gp: bool) -> u8 {
        let drive = Drive::read(&self.input, player);
        let (gas, brake) = if is_f1gp { (0x20, 0x10) } else { (0x10, 0x20) };
        let mut v = 0xFFu8;
        for (held, bit) in [
            (drive.left_on(), 0x04),
            (drive.right_on(), 0x08),
            (drive.gas_on(), gas),
            (drive.brake_on(), brake),
            (drive.extra[0], 0x40),
        ] {
            if held {
                v &= !bit;
            }
        }
        v
    }

    fn system_byte_active_low(&self) -> u8 {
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
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x10;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) {
            v &= !0x40;
        }
        v
    }

    fn read_vs9209_inputs(&self, chip: u8) -> [u8; 8] {
        match self.machine {
            VSystemMachine::Aerofgt => {
                let p1 = Self::pad_active_low_8(self.input.pads[0], 2);
                let p2 = Self::pad_active_low_8(self.input.pads[1], 2);
                let mut sys = 0xFFu8;
                if self.input.pads[0].has(ArcadePad::COIN) {
                    sys &= !0x01;
                }
                if self.input.pads[1].has(ArcadePad::COIN) {
                    sys &= !0x02;
                }
                if self.input.pads[0].has(ArcadePad::START) {
                    sys &= !0x04;
                }
                if self.input.pads[1].has(ArcadePad::START) {
                    sys &= !0x08;
                }
                if self.input.pads[0].has(ArcadePad::SERVICE) {
                    sys &= !0x40;
                }
                let dsw1 = if self.config.free_play { 0x00 } else { 0xFF };
                let mut dsw2 = 0xFDu8; // Demo sounds ON (bit 1 = 0), Normal difficulty, 3 lives
                match self.config.difficulty {
                    Difficulty::Easy | Difficulty::Easiest => dsw2 = (dsw2 & !0x0C) | 0x08,
                    Difficulty::Hard => dsw2 = (dsw2 & !0x0C) | 0x04,
                    Difficulty::Hardest => dsw2 &= !0x0C,
                    Difficulty::Default | Difficulty::Normal => {}
                }
                if self.input.service_active {
                    dsw2 &= !0x80;
                }
                let pending = u8::from(self.audio.latch_pending);
                let jp = match self.config.region {
                    Region::Usa => 0x0F,
                    Region::Auto | Region::World | Region::Japan | Region::Europe => 0x00,
                };
                [p1, p2, sys, dsw1, dsw2, 0xFF, pending, jp]
            }
            VSystemMachine::Taotaido => {
                if chip == 0 {
                    let p1 = Self::pad_active_low_8(self.input.pads[0], 3);
                    let p2 = Self::pad_active_low_8(self.input.pads[1], 3);
                    let sys = self.system_byte_active_low();
                    let dsw1 = 0xFFu8;
                    let mut dsw2 = 0xFFu8;
                    if self.config.free_play {
                        dsw2 &= !0x04;
                    }
                    if self.input.service_active {
                        dsw2 &= !0x20;
                    }
                    let dsw3 = 0xFFu8;
                    let jp = match self.config.region {
                        Region::Usa => 0x00,
                        Region::Japan => 0x01,
                        Region::Auto | Region::World | Region::Europe => 0x08,
                    };
                    [p1, p2, sys, dsw1, dsw2, dsw3, 0xFF, jp]
                } else {
                    // 6-button extra inputs for taotaidoa
                    let mut p3 = 0xFFu8;
                    let mut p4 = 0xFFu8;
                    if self.shortname == "taotaidoa" {
                        if self.input.pads[0].has(ArcadePad::BTN4) {
                            p3 &= !0x01;
                        }
                        if self.input.pads[0].has(ArcadePad::BTN5) {
                            p3 &= !0x02;
                        }
                        if self.input.pads[0].has(ArcadePad::BTN6) {
                            p3 &= !0x04;
                        }
                        if self.input.pads[1].has(ArcadePad::BTN4) {
                            p4 &= !0x01;
                        }
                        if self.input.pads[1].has(ArcadePad::BTN5) {
                            p4 &= !0x02;
                        }
                        if self.input.pads[1].has(ArcadePad::BTN6) {
                            p4 &= !0x04;
                        }
                    }
                    [p3, p4, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x0F]
                }
            }
            _ => [0xFF; 8],
        }
    }

    fn read_in0_pspikes_family(&self) -> u16 {
        let mut hi = 0xFFu8;
        if self.input.pads[0].has(ArcadePad::COIN) {
            hi &= !0x01;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            hi &= !0x02;
        }
        if self.input.pads[0].has(ArcadePad::START) {
            hi &= !0x04;
        }
        if self.input.pads[1].has(ArcadePad::START) {
            hi &= !0x08;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) {
            hi &= !0x40;
        }
        if self.machine == VSystemMachine::Turbofrc {
            if self.input.service_active {
                hi &= !0x10;
            }
            if self.input.pads[2].has(ArcadePad::COIN) {
                hi &= !0x80;
            }
        }
        let lo = match self.machine {
            // pspikes/pspikesc/spikes91/wbbc97/kickball have Player 2 in IN0 and Player 1 in IN1!
            VSystemMachine::Pspikes
            | VSystemMachine::PspikesC
            | VSystemMachine::Spikes91
            | VSystemMachine::Wbbc97
            | VSystemMachine::Kickball => Self::pad_active_low_8(self.input.pads[1], 3),
            VSystemMachine::PspikesB | VSystemMachine::Spinlbrk => {
                Self::pad_active_low_8(self.input.pads[0], 3)
            }
            VSystemMachine::Karatblz | VSystemMachine::KaratblzBl => {
                Self::pad_active_low_8(self.input.pads[0], 4)
            }
            VSystemMachine::Turbofrc => Self::pad_active_low_8(self.input.pads[0], 1),
            VSystemMachine::AerofgtB | VSystemMachine::Aerfboot | VSystemMachine::Aerfboo2 => {
                Self::pad_active_low_8(self.input.pads[0], 2)
            }
            _ => 0xFF,
        };
        (u16::from(hi) << 8) | u16::from(lo)
    }

    fn read_in1_pspikes_family(&self) -> u16 {
        let lo = match self.machine {
            VSystemMachine::Pspikes
            | VSystemMachine::PspikesC
            | VSystemMachine::Spikes91
            | VSystemMachine::Wbbc97
            | VSystemMachine::Kickball => Self::pad_active_low_8(self.input.pads[0], 3),
            VSystemMachine::PspikesB | VSystemMachine::Spinlbrk => {
                Self::pad_active_low_8(self.input.pads[1], 3)
            }
            VSystemMachine::Karatblz | VSystemMachine::KaratblzBl => {
                Self::pad_active_low_8(self.input.pads[1], 4)
            }
            VSystemMachine::Turbofrc => Self::pad_active_low_8(self.input.pads[1], 1),
            VSystemMachine::AerofgtB | VSystemMachine::Aerfboot | VSystemMachine::Aerfboo2 => {
                Self::pad_active_low_8(self.input.pads[1], 2)
            }
            _ => 0xFF,
        };
        0xFF00 | u16::from(lo)
    }

    fn read_dsw_pspikes_family(&self) -> u16 {
        match self.machine {
            VSystemMachine::Pspikes
            | VSystemMachine::PspikesB
            | VSystemMachine::PspikesC
            | VSystemMachine::Spikes91
            | VSystemMachine::Wbbc97
            | VSystemMachine::Kickball => {
                // Demo sounds ON = bit 6 clear (0xFFBF)
                let mut w = 0xFFBFu16;
                if self.input.service_active {
                    w &= !0x0100;
                }
                w
            }
            VSystemMachine::Karatblz | VSystemMachine::KaratblzBl => {
                // Demo sounds ON = bit 14 clear (0xBFFF)
                let mut w = 0xBFFFu16;
                if self.input.service_active {
                    w &= !0x0100;
                }
                w
            }
            VSystemMachine::Spinlbrk => {
                let mut w = 0xFFFFu16;
                if self.input.service_active {
                    w &= !0x2000;
                }
                w
            }
            VSystemMachine::Turbofrc => {
                // Normal difficulty 0x0800, 3P/Individual, demo sounds ON (bit 6 clear)
                let mut w = 0xF98Fu16;
                if self.input.service_active {
                    w &= !0x0080;
                }
                w
            }
            VSystemMachine::AerofgtB | VSystemMachine::Aerfboot | VSystemMachine::Aerfboo2 => {
                // DSW1 (low) + DSW2 (high): demo sounds ON = bit 9 clear (0xFDFF)
                let mut w = if self.config.free_play { 0xFD00u16 } else { 0xFDFFu16 };
                if self.input.service_active {
                    w &= !0x8000;
                }
                w
            }
            _ => 0xFFFF,
        }
    }

    fn read_rpunch_port(&self, player: usize) -> u16 {
        // Active HIGH on rpunch/svolley!
        let pad = self.input.pads[player];
        let mut lo = 0u8;
        if pad.has(ArcadePad::UP) {
            lo |= 0x01;
        }
        if pad.has(ArcadePad::DOWN) {
            lo |= 0x02;
        }
        if pad.has(ArcadePad::LEFT) {
            lo |= 0x04;
        }
        if pad.has(ArcadePad::RIGHT) {
            lo |= 0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            lo |= 0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            lo |= 0x20;
        }
        let mut hi = 0u8;
        if self.input.pads[0].has(ArcadePad::SERVICE) {
            hi |= 0x01;
        }
        if self.input.service_active && self.machine == VSystemMachine::Rpunch {
            hi |= 0x02;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            hi |= 0x08;
        }
        if self.input.pads[0].has(ArcadePad::COIN) {
            hi |= 0x10;
        }
        if self.input.pads[0].has(ArcadePad::START) {
            hi |= 0x20;
        }
        if self.input.pads[1].has(ArcadePad::START) {
            hi |= 0x40;
        }
        (u16::from(hi) << 8) | u16::from(lo)
    }

    fn read_rom_word(rom: &[u8], off: usize) -> u16 {
        if off + 1 < rom.len() { u16::from_be_bytes([rom[off], rom[off + 1]]) } else { 0xFFFF }
    }

    fn read_ram_word(ram: &[u16], word_idx: usize) -> u16 {
        if ram.is_empty() { 0xFFFF } else { ram[word_idx % ram.len()] }
    }

    fn write_ram_word(ram: &mut [u16], word_idx: usize, val: u16, mask: u16) {
        if !ram.is_empty() {
            let i = word_idx % ram.len();
            ram[i] = (ram[i] & !mask) | (val & mask);
        }
    }

    fn main_read_word_masked(&mut self, addr: u32) -> u16 {
        let a = (addr & self.profile.addr_mask) & !1;
        match self.machine {
            VSystemMachine::Pspikes
            | VSystemMachine::PspikesB
            | VSystemMachine::PspikesC
            | VSystemMachine::Spikes91
            | VSystemMachine::Kickball => match a {
                0x000000..=0x07FFFF => Self::read_rom_word(&self.main_rom, a as usize),
                0x100000..=0x10FFFF => {
                    Self::read_ram_word(&self.work_ram, ((a - 0x100000) >> 1) as usize)
                }
                0x200000..=0x20FFFF => {
                    Self::read_ram_word(&self.spr_lookup0, ((a - 0x200000) >> 1) as usize)
                }
                0xFF8000..=0xFF8FFF => {
                    Self::read_ram_word(&self.vram0, ((a - 0xFF8000) >> 1) as usize)
                }
                0xFFA000..=0xFFBFFF if self.machine == VSystemMachine::Spikes91 => {
                    Self::read_ram_word(&self.tx_ram, ((a - 0xFFA000) >> 1) as usize)
                }
                0xFFC000..=0xFFCFFF => {
                    Self::read_ram_word(&self.spriteram, ((a - 0xFFC000) >> 1) as usize)
                }
                0xFFD000..=0xFFDFFF => {
                    Self::read_ram_word(&self.raster_ram, ((a - 0xFFD000) >> 1) as usize)
                }
                0xFFE000..=0xFFEFFF => {
                    Self::read_ram_word(&self.palette_ram, ((a - 0xFFE000) >> 1) as usize)
                }
                0xFFF000 => self.read_in0_pspikes_family(),
                0xFFF002 => self.read_in1_pspikes_family(),
                0xFFF004 => self.read_dsw_pspikes_family(),
                0xFFF006 => {
                    if matches!(self.machine, VSystemMachine::PspikesB | VSystemMachine::PspikesC) {
                        0xFF00 | u16::from(self.audio.oki.read_status())
                    } else {
                        u16::from(self.audio.latch_pending)
                    }
                }
                _ => 0xFFFF,
            },
            VSystemMachine::Wbbc97 => match a {
                0x000000..=0x3FFFFF => Self::read_rom_word(&self.main_rom, a as usize),
                0x500000..=0x50FFFF => {
                    Self::read_ram_word(&self.work_ram, ((a - 0x500000) >> 1) as usize)
                }
                0x600000..=0x605FFF => {
                    Self::read_ram_word(&self.spr_lookup0, ((a - 0x600000) >> 1) as usize)
                }
                0xA00000..=0xA3FFFF => {
                    Self::read_ram_word(&self.pixel_ram, ((a - 0xA00000) >> 1) as usize)
                }
                0xFF8000..=0xFF8FFF => {
                    Self::read_ram_word(&self.vram0, ((a - 0xFF8000) >> 1) as usize)
                }
                0xFFC000..=0xFFC3FF => {
                    Self::read_ram_word(&self.spriteram, ((a - 0xFFC000) >> 1) as usize)
                }
                0xFFD000..=0xFFDFFF => {
                    Self::read_ram_word(&self.raster_ram, ((a - 0xFFD000) >> 1) as usize)
                }
                0xFFE000..=0xFFEFFF => {
                    Self::read_ram_word(&self.palette_ram, ((a - 0xFFE000) >> 1) as usize)
                }
                0xFFF000 => self.read_in0_pspikes_family(),
                0xFFF002 => self.read_in1_pspikes_family(),
                0xFFF004 => self.read_dsw_pspikes_family(),
                0xFFF006 => u16::from(self.audio.latch_pending),
                _ => 0xFFFF,
            },
            VSystemMachine::Karatblz | VSystemMachine::KaratblzBl => match a {
                0x000000..=0x07FFFF => Self::read_rom_word(&self.main_rom, a as usize),
                0x080000..=0x081FFF => {
                    Self::read_ram_word(&self.vram0, ((a - 0x080000) >> 1) as usize)
                }
                0x082000..=0x083FFF => {
                    Self::read_ram_word(&self.vram1, ((a - 0x082000) >> 1) as usize)
                }
                0x0A0000..=0x0AFFFF => {
                    Self::read_ram_word(&self.spr_lookup0, ((a - 0x0A0000) >> 1) as usize)
                }
                0x0B0000..=0x0BFFFF => {
                    Self::read_ram_word(&self.spr_lookup1, ((a - 0x0B0000) >> 1) as usize)
                }
                0x0C0000..=0x0CFFFF => {
                    Self::read_ram_word(&self.work_ram, ((a - 0x0C0000) >> 1) as usize)
                }
                0x0F8000..=0x0FBFFF => {
                    Self::read_ram_word(&self.work_ram2, ((a - 0x0F8000) >> 1) as usize)
                }
                0x0FC000..=0x0FC7FF => {
                    Self::read_ram_word(&self.spriteram, ((a - 0x0FC000) >> 1) as usize)
                }
                0x0FE000..=0x0FE7FF => {
                    Self::read_ram_word(&self.palette_ram, ((a - 0x0FE000) >> 1) as usize)
                }
                0x0FF000 => self.read_in0_pspikes_family(),
                0x0FF002 => self.read_in1_pspikes_family(),
                0x0FF004 => {
                    let mut hi = 0xFFu8;
                    if self.input.pads[2].has(ArcadePad::COIN) {
                        hi &= !0x01;
                    }
                    if self.input.pads[3].has(ArcadePad::COIN) {
                        hi &= !0x02;
                    }
                    if self.input.pads[2].has(ArcadePad::START) {
                        hi &= !0x04;
                    }
                    if self.input.pads[3].has(ArcadePad::START) {
                        hi &= !0x08;
                    }
                    (u16::from(hi) << 8) | u16::from(Self::pad_active_low_8(self.input.pads[2], 4))
                }
                0x0FF006 => 0xFF00 | u16::from(Self::pad_active_low_8(self.input.pads[3], 4)),
                0x0FF008 => self.read_dsw_pspikes_family(),
                0x0FF00A => u16::from(self.audio.latch_pending),
                _ => 0xFFFF,
            },
            VSystemMachine::Spinlbrk => match a {
                0x000000..=0x05FFFF => Self::read_rom_word(&self.main_rom, a as usize),
                0x080000..=0x080FFF => {
                    Self::read_ram_word(&self.vram0, ((a - 0x080000) >> 1) as usize)
                }
                0x082000..=0x082FFF => {
                    Self::read_ram_word(&self.vram1, ((a - 0x082000) >> 1) as usize)
                }
                0xFF8000..=0xFFBFFF => {
                    Self::read_ram_word(&self.work_ram, ((a - 0xFF8000) >> 1) as usize)
                }
                0xFFC000..=0xFFC7FF => {
                    Self::read_ram_word(&self.spriteram, ((a - 0xFFC000) >> 1) as usize)
                }
                0xFFD000..=0xFFD1FF => {
                    Self::read_ram_word(&self.raster_ram, ((a - 0xFFD000) >> 1) as usize)
                }
                0xFFE000..=0xFFE7FF => {
                    Self::read_ram_word(&self.palette_ram, ((a - 0xFFE000) >> 1) as usize)
                }
                0xFFF000 => self.read_in0_pspikes_family(),
                0xFFF002 => self.read_in1_pspikes_family(),
                0xFFF004 => self.read_dsw_pspikes_family(),
                _ => 0xFFFF,
            },
            VSystemMachine::Turbofrc => match a {
                0x000000..=0x0BFFFF => Self::read_rom_word(&self.main_rom, a as usize),
                0x0C0000..=0x0CFFFF => {
                    Self::read_ram_word(&self.work_ram, ((a - 0x0C0000) >> 1) as usize)
                }
                0x0D0000..=0x0D1FFF => {
                    Self::read_ram_word(&self.vram0, ((a - 0x0D0000) >> 1) as usize)
                }
                0x0D2000..=0x0D3FFF => {
                    Self::read_ram_word(&self.vram1, ((a - 0x0D2000) >> 1) as usize)
                }
                0x0E0000..=0x0E3FFF => {
                    Self::read_ram_word(&self.spr_lookup0, ((a - 0x0E0000) >> 1) as usize)
                }
                0x0E4000..=0x0E7FFF => {
                    Self::read_ram_word(&self.spr_lookup1, ((a - 0x0E4000) >> 1) as usize)
                }
                0x0F8000..=0x0FBFFF => {
                    Self::read_ram_word(&self.work_ram2, ((a - 0x0F8000) >> 1) as usize)
                }
                0x0FC000..=0x0FC7FF => {
                    Self::read_ram_word(&self.spriteram, ((a - 0x0FC000) >> 1) as usize)
                }
                0x0FD000..=0x0FDFFF => {
                    Self::read_ram_word(&self.raster_ram, ((a - 0x0FD000) >> 1) as usize)
                }
                0x0FE000..=0x0FE7FF => {
                    Self::read_ram_word(&self.palette_ram, ((a - 0x0FE000) >> 1) as usize)
                }
                0x0FF000 => self.read_in0_pspikes_family(),
                0x0FF002 => self.read_in1_pspikes_family(),
                0x0FF004 => self.read_dsw_pspikes_family(),
                0x0FF006 => u16::from(self.audio.latch_pending),
                0x0FF008 => {
                    let mut lo = Self::pad_active_low_8(self.input.pads[2], 1);
                    if self.input.pads[2].has(ArcadePad::START) {
                        lo &= !0x80;
                    }
                    0xFF00 | u16::from(lo)
                }
                _ => 0xFFFF,
            },
            VSystemMachine::AerofgtB | VSystemMachine::Aerfboot | VSystemMachine::Aerfboo2 => {
                match a {
                    0x000000..=0x07FFFF => Self::read_rom_word(&self.main_rom, a as usize),
                    0x0C0000..=0x0CFFFF => {
                        Self::read_ram_word(&self.work_ram, ((a - 0x0C0000) >> 1) as usize)
                    }
                    0x0D0000..=0x0D1FFF => {
                        Self::read_ram_word(&self.vram0, ((a - 0x0D0000) >> 1) as usize)
                    }
                    0x0D2000..=0x0D3FFF => {
                        Self::read_ram_word(&self.vram1, ((a - 0x0D2000) >> 1) as usize)
                    }
                    0x0E0000..=0x0E3FFF => {
                        Self::read_ram_word(&self.spr_lookup0, ((a - 0x0E0000) >> 1) as usize)
                    }
                    0x0E4000..=0x0E7FFF => {
                        Self::read_ram_word(&self.spr_lookup1, ((a - 0x0E4000) >> 1) as usize)
                    }
                    0x0F8000..=0x0FBFFF => {
                        Self::read_ram_word(&self.work_ram2, ((a - 0x0F8000) >> 1) as usize)
                    }
                    0x0FC000..=0x0FC7FF => {
                        if self.machine == VSystemMachine::Aerfboot {
                            Self::read_ram_word(&self.tx_ram, ((a - 0x0FC000) >> 1) as usize)
                        } else {
                            Self::read_ram_word(&self.spriteram, ((a - 0x0FC000) >> 1) as usize)
                        }
                    }
                    0x0FD000..=0x0FD7FF => {
                        Self::read_ram_word(&self.palette_ram, ((a - 0x0FD000) >> 1) as usize)
                    }
                    0x0FE000 => self.read_in0_pspikes_family(),
                    0x0FE002 => self.read_in1_pspikes_family(),
                    0x0FE004 => self.read_dsw_pspikes_family(),
                    0x0FE006 => {
                        if self.machine == VSystemMachine::Aerfboo2 {
                            u16::from(self.audio.oki.read_status()) << 8
                        } else {
                            u16::from(self.audio.latch_pending)
                        }
                    }
                    0x0FE008 => {
                        // DSW2 region: 0 = Japan (sonicwi), 1 = Taiwan (aerofgtb/c)
                        if self.shortname == "sonicwi" { 0x0000 } else { 0x0001 }
                    }
                    0x0FF000..=0x0FFFFF => {
                        Self::read_ram_word(&self.raster_ram, ((a - 0x0FF000) >> 1) as usize)
                    }
                    0x108000..=0x10BFFF if self.machine == VSystemMachine::Aerfboot => {
                        Self::read_ram_word(&self.spriteram, ((a - 0x108000) >> 1) as usize)
                    }
                    _ => 0xFFFF,
                }
            }
            VSystemMachine::Aerofgt => match a {
                0x000000..=0x07FFFF => Self::read_rom_word(&self.main_rom, a as usize),
                0x1A0000..=0x1A07FF => {
                    Self::read_ram_word(&self.palette_ram, ((a - 0x1A0000) >> 1) as usize)
                }
                0x1B0000..=0x1B0FFF => {
                    Self::read_ram_word(&self.raster_ram, ((a - 0x1B0000) >> 1) as usize)
                }
                0x1B2000..=0x1B3FFF => {
                    Self::read_ram_word(&self.vram0, ((a - 0x1B2000) >> 1) as usize)
                }
                0x1B4000..=0x1B5FFF => {
                    Self::read_ram_word(&self.vram1, ((a - 0x1B4000) >> 1) as usize)
                }
                0x1C0000..=0x1C7FFF => {
                    Self::read_ram_word(&self.spr_lookup0, ((a - 0x1C0000) >> 1) as usize)
                }
                0x1D0000..=0x1D1FFF => {
                    Self::read_ram_word(&self.spriteram, ((a - 0x1D0000) >> 1) as usize)
                }
                0xFEF000..=0xFFEFFF => {
                    Self::read_ram_word(&self.work_ram, ((a - 0xFEF000) >> 1) as usize)
                }
                0xFFFFA0..=0xFFFFBF => {
                    let off = ((a - 0xFFFFA0) >> 1) as usize;
                    let inputs = self.read_vs9209_inputs(0);
                    0xFF00 | u16::from(self.io1.read(off, inputs))
                }
                _ => 0xFFFF,
            },
            VSystemMachine::Rpunch | VSystemMachine::Svolley => match a {
                0x000000..=0x03FFFF => Self::read_rom_word(&self.main_rom, a as usize),
                0x040000..=0x04FFFF if self.machine == VSystemMachine::Rpunch => {
                    Self::read_ram_word(&self.pixel_ram, ((a - 0x040000) >> 1) as usize)
                }
                0x060000..=0x060FFF => {
                    Self::read_ram_word(&self.spriteram, ((a - 0x060000) >> 1) as usize)
                }
                0x080000..=0x081FFF => {
                    Self::read_ram_word(&self.vram0, ((a - 0x080000) >> 1) as usize)
                }
                0x082000..=0x083FFF => {
                    Self::read_ram_word(&self.vram1, ((a - 0x082000) >> 1) as usize)
                }
                0x0A0000..=0x0A07FF => {
                    Self::read_ram_word(&self.palette_ram, ((a - 0x0A0000) >> 1) as usize)
                }
                0x0C0018 => self.read_rpunch_port(0),
                0x0C001A => self.read_rpunch_port(1),
                0x0C001C => {
                    if self.machine == VSystemMachine::Svolley {
                        let mut w = 0x4000u16; // Demo sounds ON (bit 14 high)
                        if self.input.service_active {
                            w |= 0x2000;
                        }
                        w
                    } else if self.shortname == "rabiolep" {
                        0x0000 // Demo sounds ON = bit 13 clear on rabiolep
                    } else {
                        0x2000 // Demo sounds ON = bit 13 set on rpunch
                    }
                }
                0x0C001E => u16::from(self.audio.latch_pending),
                0x0FC000..=0x0FFFFF => {
                    Self::read_ram_word(&self.work_ram, ((a - 0x0FC000) >> 1) as usize)
                }
                _ => 0xFFFF,
            },
            VSystemMachine::F1Gp | VSystemMachine::F1GpBl | VSystemMachine::F1Gp2 => match a {
                0x000000..=0x03FFFF => Self::read_rom_word(&self.main_rom, a as usize),
                0x100000..=0x2FFFFF => {
                    Self::read_rom_word(&self.user1_rom, (a - 0x100000) as usize)
                }
                0x800000..=0x801FFF if self.machine == VSystemMachine::F1GpBl => {
                    Self::read_ram_word(&self.spriteram, ((a - 0x800000) >> 1) as usize)
                }
                0xA00000..=0xA07FFF if self.machine == VSystemMachine::F1Gp2 => {
                    Self::read_ram_word(&self.spr_lookup0, ((a - 0xA00000) >> 1) as usize)
                }
                0xA00000..=0xBFFFFF if self.machine != VSystemMachine::F1Gp2 => {
                    Self::read_rom_word(&self.user2_rom, (a - 0xA00000) as usize)
                }
                0xC00000..=0xC3FFFF if self.machine != VSystemMachine::F1Gp2 => {
                    Self::read_ram_word(&self.roz_gfx_ram, ((a - 0xC00000) >> 1) as usize)
                }
                0xD00000..=0xD07FFF => {
                    Self::read_ram_word(&self.vram1, (((a - 0xD00000) & 0x1FFF) >> 1) as usize)
                }
                0xE00000..=0xE00FFF if self.machine == VSystemMachine::F1Gp2 => {
                    Self::read_ram_word(&self.spriteram, ((a - 0xE00000) >> 1) as usize)
                }
                0xE00000..=0xE03FFF => {
                    Self::read_ram_word(&self.spr_lookup0, ((a - 0xE00000) >> 1) as usize)
                }
                0xE04000..=0xE07FFF => {
                    Self::read_ram_word(&self.spr_lookup1, ((a - 0xE04000) >> 1) as usize)
                }
                0xF00000..=0xF003FF => {
                    Self::read_ram_word(&self.spriteram, ((a - 0xF00000) >> 1) as usize)
                }
                0xF10000..=0xF103FF => {
                    Self::read_ram_word(&self.spriteram, 0x200 + ((a - 0xF10000) >> 1) as usize)
                }
                0xFF8000..=0xFFBFFF => {
                    Self::read_ram_word(&self.work_ram, ((a - 0xFF8000) >> 1) as usize)
                }
                0xFFC000..=0xFFCFFF => {
                    Self::read_ram_word(&self.shared_ram, ((a - 0xFFC000) >> 1) as usize)
                }
                0xFFD000..=0xFFDFFF => {
                    Self::read_ram_word(&self.vram0, ((a - 0xFFD000) >> 1) as usize)
                }
                0xFFE000..=0xFFEFFF => {
                    Self::read_ram_word(&self.palette_ram, ((a - 0xFFE000) >> 1) as usize)
                }
                0xFFF000 => {
                    let lo = self.racing_pad_active_low(0, true);
                    let mut hi = 0xFFu8;
                    if self.input.pads[0].has(ArcadePad::COIN) {
                        hi &= !0x01;
                    }
                    if self.input.pads[1].has(ArcadePad::COIN) {
                        hi &= !0x02;
                    }
                    if self.input.pads[0].has(ArcadePad::START) {
                        hi &= !0x04;
                    }
                    if self.input.pads[0].has(ArcadePad::SERVICE) {
                        hi &= !0x40;
                    }
                    (u16::from(hi) << 8) | u16::from(lo)
                }
                0xFFF002 => {
                    // Analog wheel (0x80 centre) on the driving layout.
                    0xFF00 | u16::from(Drive::read(&self.input, 0).steer_in(0x00, 0xFF))
                }
                0xFFF004 => {
                    let mut w = 0xFFFFu16;
                    if self.config.free_play {
                        w &= !0x0100;
                    }
                    w
                }
                0xFFF006 => {
                    let mut w = 0xFBFFu16; // Demo sounds ON (bit 10 clear), Joystick mode (bit 15 set)
                    if self.input.service_active {
                        w &= !0x0100;
                    }
                    w
                }
                0xFFF008 => {
                    if self.machine == VSystemMachine::F1GpBl {
                        0xFFFF
                    } else if self.audio.latch_pending {
                        0x00FF
                    } else {
                        0x0000
                    }
                }
                0xFFF00A => {
                    if self.machine == VSystemMachine::F1GpBl {
                        self.f1gpbl_fgregs[0]
                    } else if self.machine == VSystemMachine::F1Gp2 {
                        0x0001 // World
                    } else {
                        0xFFFF
                    }
                }
                0xFFF00E if self.machine == VSystemMachine::F1GpBl => {
                    0xFF00 | u16::from(self.audio.oki.read_status())
                }
                0xFFF050 if self.machine != VSystemMachine::F1Gp2 => 0x0010, // World region
                0xFFF800..=0xFFF809 if self.machine == VSystemMachine::F1GpBl => {
                    self.f1gpbl_rozregs[((a - 0xFFF800) >> 1) as usize % 5]
                }
                _ => 0xFFFF,
            },
            VSystemMachine::Crshrace => match a {
                0x000000..=0x07FFFF => Self::read_rom_word(&self.main_rom, a as usize),
                0x300000..=0x3FFFFF => {
                    Self::read_rom_word(&self.user1_rom, (a - 0x300000) as usize)
                }
                0x400000..=0x5FFFFF => {
                    Self::read_rom_word(&self.user2_rom, ((a - 0x400000) & 0xFFFFF) as usize)
                }
                0xA00000..=0xA0FFFF => {
                    Self::read_ram_word(&self.spr_lookup0, ((a - 0xA00000) >> 1) as usize)
                }
                0xD00000..=0xD01FFF => {
                    Self::read_ram_word(&self.vram0, ((a - 0xD00000) >> 1) as usize)
                }
                0xE00000..=0xE01FFF => {
                    Self::read_ram_word(&self.spriteram, ((a - 0xE00000) >> 1) as usize)
                }
                0xFE0000..=0xFEFFFF => {
                    Self::read_ram_word(&self.work_ram, ((a - 0xFE0000) >> 1) as usize)
                }
                0xFFD000..=0xFFDFFF => {
                    Self::read_ram_word(&self.vram1, ((a - 0xFFD000) >> 1) as usize)
                }
                0xFFE000..=0xFFEFFF => {
                    Self::read_ram_word(&self.palette_ram, ((a - 0xFFE000) >> 1) as usize)
                }
                0xFFF000 => {
                    let lo = self.racing_pad_active_low(0, false);
                    let mut hi = 0xFFu8;
                    if self.input.pads[0].has(ArcadePad::COIN) {
                        hi &= !0x01;
                    }
                    if self.input.pads[1].has(ArcadePad::COIN) {
                        hi &= !0x02;
                    }
                    if self.input.pads[2].has(ArcadePad::COIN) {
                        hi &= !0x04;
                    }
                    if self.input.pads[0].has(ArcadePad::START) {
                        hi &= !0x08;
                    }
                    if self.input.pads[1].has(ArcadePad::START) {
                        hi &= !0x10;
                    }
                    if self.input.pads[0].has(ArcadePad::SERVICE) {
                        hi &= !0x80;
                    }
                    (u16::from(hi) << 8) | u16::from(lo)
                }
                0xFFF002 => 0xFF00 | u16::from(self.racing_pad_active_low(1, false)),
                0xFFF004 => {
                    let mut w = 0xFFFFu16;
                    if self.config.free_play {
                        w &= !0x0004;
                    }
                    if self.input.service_active {
                        w &= !0x0008;
                    }
                    w
                }
                0xFFF006 => {
                    let mut w = 0x01FFu16; // World region (0x0100)
                    if self.audio.latch_pending {
                        w |= 0x8000;
                    }
                    w
                }
                0xFFF00A => 0xFFFF,
                0xFFF00E => {
                    let mut lo = self.racing_pad_active_low(2, false);
                    if self.input.pads[2].has(ArcadePad::START) {
                        lo &= !0x80;
                    }
                    0xFF00 | u16::from(lo)
                }
                _ => 0xFFFF,
            },
            VSystemMachine::Taotaido => match a {
                0x000000..=0x0FFFFF => Self::read_rom_word(&self.main_rom, a as usize),
                0x800000..=0x803FFF => {
                    Self::read_ram_word(&self.vram0, ((a - 0x800000) >> 1) as usize)
                }
                0xA00000..=0xA01FFF => {
                    Self::read_ram_word(&self.spriteram, ((a - 0xA00000) >> 1) as usize)
                }
                0xC00000..=0xC0FFFF => {
                    Self::read_ram_word(&self.spr_lookup0, ((a - 0xC00000) >> 1) as usize)
                }
                0xFE0000..=0xFEFFFF => {
                    Self::read_ram_word(&self.work_ram, ((a - 0xFE0000) >> 1) as usize)
                }
                0xFFC000..=0xFFCFFF => {
                    Self::read_ram_word(&self.palette_ram, ((a - 0xFFC000) >> 1) as usize)
                }
                0xFFE000..=0xFFE3FF => {
                    Self::read_ram_word(&self.raster_ram, ((a - 0xFFE000) >> 1) as usize)
                }
                0xFFFF80..=0xFFFF9F => {
                    let off = ((a - 0xFFFF80) >> 1) as usize;
                    let inputs = self.read_vs9209_inputs(0);
                    0xFF00 | u16::from(self.io1.read(off, inputs))
                }
                0xFFFFA0..=0xFFFFBF => {
                    let off = ((a - 0xFFFFA0) >> 1) as usize;
                    let inputs = self.read_vs9209_inputs(1);
                    0xFF00 | u16::from(self.io2.read(off, inputs))
                }
                0xFFFFE0 => u16::from(self.audio.latch_pending),
                _ => 0xFFFF,
            },
            VSystemMachine::Welltris | VSystemMachine::Quiz18k => match a {
                0x000000..=0x03FFFF | 0x100000..=0x17FFFF => {
                    Self::read_rom_word(&self.main_rom, a as usize)
                }
                0x800000..=0x81FFFF => {
                    Self::read_ram_word(&self.pixel_ram, ((a - 0x800000) >> 1) as usize)
                }
                0xFF8000..=0xFFBFFF => {
                    Self::read_ram_word(&self.work_ram, ((a - 0xFF8000) >> 1) as usize)
                }
                0xFFC000..=0xFFC3FF => {
                    Self::read_ram_word(&self.spriteram, ((a - 0xFFC000) >> 1) as usize)
                }
                0xFFD000..=0xFFDFFF => {
                    Self::read_ram_word(&self.vram0, ((a - 0xFFD000) >> 1) as usize)
                }
                0xFFE000..=0xFFEFFF => {
                    Self::read_ram_word(&self.palette_ram, ((a - 0xFFE000) >> 1) as usize)
                }
                0xFFF000 => 0xFF00 | u16::from(Self::pad_active_low_8(self.input.pads[0], 3)),
                0xFFF002 => 0xFF00 | u16::from(Self::pad_active_low_8(self.input.pads[1], 3)),
                0xFFF004 | 0xFFF006 | 0xFFF00A => 0xFFFF,
                0xFFF008 => {
                    let mut lo = self.system_byte_active_low() & 0x7F;
                    if self.audio.latch_pending {
                        lo |= 0x80;
                    }
                    0xFF00 | u16::from(lo)
                }
                0xFFF00C => 0xFFFF,
                0xFFF00E => {
                    let mut w = if self.machine == VSystemMachine::Quiz18k {
                        0xFFFDu16 // Demo sounds ON = bit 1 clear
                    } else {
                        0xFFFBu16 // Many player coin mode, demo sounds ON = bit 3 set
                    };
                    if self.input.service_active {
                        w &= !0x0080;
                    }
                    w
                }
                _ => 0xFFFF,
            },
            VSystemMachine::Inufuku | VSystemMachine::Dunk3On3 => match a {
                0x000000..=0x0FFFFF => Self::read_rom_word(&self.main_rom, a as usize),
                0x180000 => 0xFF00 | u16::from(Self::pad_active_low_8(self.input.pads[0], 4)),
                0x180002 => 0xFF00 | u16::from(Self::pad_active_low_8(self.input.pads[1], 4)),
                0x180004 => 0xFF00 | u16::from(self.system_byte_active_low()),
                0x180006 => 0xFF00 | u16::from(Self::pad_active_low_8(self.input.pads[3], 4)),
                0x180008 => {
                    let mut w = 0xFF3Fu16;
                    if self.input.pads[2].has(ArcadePad::COIN) {
                        w &= !0x0001;
                    }
                    if self.input.pads[3].has(ArcadePad::COIN) {
                        w &= !0x0002;
                    }
                    if self.input.pads[2].has(ArcadePad::START) {
                        w &= !0x0004;
                    }
                    if self.input.pads[3].has(ArcadePad::START) {
                        w &= !0x0008;
                    }
                    if self.eeprom.output() {
                        w |= 0x0040;
                    }
                    // Inverted pending bit on inufuku!
                    if !self.audio.latch_pending {
                        w |= 0x0080;
                    }
                    w
                }
                0x18000A => 0xFF00 | u16::from(Self::pad_active_low_8(self.input.pads[2], 4)),
                0x300000..=0x301FFF => {
                    Self::read_ram_word(&self.palette_ram, ((a - 0x300000) >> 1) as usize)
                }
                0x400000..=0x401FFF => {
                    Self::read_ram_word(&self.vram0, ((a - 0x400000) >> 1) as usize)
                }
                0x402000..=0x403FFF => {
                    Self::read_ram_word(&self.vram1, ((a - 0x402000) >> 1) as usize)
                }
                0x404000..=0x40FFFF => {
                    Self::read_ram_word(&self.work_ram2, ((a - 0x404000) >> 1) as usize)
                }
                0x580000..=0x581FFF => {
                    Self::read_ram_word(&self.spriteram, ((a - 0x580000) >> 1) as usize)
                }
                0x600000..=0x61FFFF => {
                    Self::read_ram_word(&self.spr_lookup0, ((a - 0x600000) >> 1) as usize)
                }
                0x800000..=0xBFFFFF => {
                    Self::read_rom_word(&self.main_rom, (0x100000 + (a - 0x800000)) as usize)
                }
                0xFD0000..=0xFDFFFF => {
                    Self::read_ram_word(&self.work_ram, ((a - 0xFD0000) >> 1) as usize)
                }
                _ => 0xFFFF,
            },
        }
    }

    fn main_write_word_masked(&mut self, addr: u32, val: u16, mask: u16) {
        let a = (addr & self.profile.addr_mask) & !1;
        let lo = (val & 0xFF) as u8;
        let hi = (val >> 8) as u8;
        let has_lo = (mask & 0x00FF) != 0;
        let has_hi = (mask & 0xFF00) != 0;

        match self.machine {
            VSystemMachine::Pspikes
            | VSystemMachine::PspikesB
            | VSystemMachine::PspikesC
            | VSystemMachine::Spikes91
            | VSystemMachine::Kickball => match a {
                0x100000..=0x10FFFF => {
                    Self::write_ram_word(
                        &mut self.work_ram,
                        ((a - 0x100000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x200000..=0x20FFFF => {
                    Self::write_ram_word(
                        &mut self.spr_lookup0,
                        ((a - 0x200000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFF8000..=0xFF8FFF => {
                    Self::write_ram_word(
                        &mut self.vram0,
                        ((a - 0xFF8000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFA000..=0xFFBFFF if self.machine == VSystemMachine::Spikes91 => {
                    Self::write_ram_word(
                        &mut self.tx_ram,
                        ((a - 0xFFA000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFC000..=0xFFCFFF => {
                    Self::write_ram_word(
                        &mut self.spriteram,
                        ((a - 0xFFC000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFD200 if self.machine == VSystemMachine::PspikesB => {
                    Self::write_ram_word(&mut self.raster_ram, 0x100, val, mask);
                    self.gfxbank[0] = ((val >> 12) & 0x0F) as u8;
                    self.gfxbank[1] = ((val >> 8) & 0x0F) as u8;
                }
                0xFFD000..=0xFFDFFF => {
                    Self::write_ram_word(
                        &mut self.raster_ram,
                        ((a - 0xFFD000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFE000..=0xFFEFFF => {
                    self.write_palette_word(((a - 0xFFE000) >> 1) as usize, val, mask);
                }
                0xFFF000 if has_lo => {
                    if !matches!(self.machine, VSystemMachine::PspikesB | VSystemMachine::Spikes91)
                    {
                        self.spr_pal_bank = u16::from(lo & 0x03);
                        self.char_pal_bank = u16::from((lo & 0x1C) >> 2);
                        self.flip_screen = (lo & 0x80) != 0;
                    }
                }
                0xFFF002 if has_lo => {
                    if self.machine == VSystemMachine::Kickball {
                        self.gfxbank[0] = (lo & 0x0F) & !0x01;
                        self.gfxbank[1] = lo & 0x0F;
                    } else if self.machine != VSystemMachine::PspikesB {
                        self.gfxbank[0] = (lo >> 4) & 0x0F;
                        self.gfxbank[1] = lo & 0x0F;
                    }
                }
                0xFFF004 => {
                    self.scrolly[0] = (self.scrolly[0] & !mask) | (val & mask);
                }
                0xFFF006 if has_lo => {
                    if matches!(self.machine, VSystemMachine::PspikesB | VSystemMachine::PspikesC) {
                        self.audio.oki_write(lo);
                    } else {
                        self.audio.write_latch(lo);
                    }
                }
                0xFFF008 => {
                    if self.machine == VSystemMachine::PspikesB {
                        self.audio.oki_bank = (val & 3) as u8;
                    } else if self.machine == VSystemMachine::Spikes91 {
                        self.spikes91_lookup = val & 1;
                    }
                }
                _ => {}
            },
            VSystemMachine::Wbbc97 => match a {
                0x500000..=0x50FFFF => {
                    Self::write_ram_word(
                        &mut self.work_ram,
                        ((a - 0x500000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x600000..=0x605FFF => {
                    Self::write_ram_word(
                        &mut self.spr_lookup0,
                        ((a - 0x600000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xA00000..=0xA3FFFF => {
                    Self::write_ram_word(
                        &mut self.pixel_ram,
                        ((a - 0xA00000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFF8000..=0xFF8FFF => {
                    Self::write_ram_word(
                        &mut self.vram0,
                        ((a - 0xFF8000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFC000..=0xFFC3FF => {
                    Self::write_ram_word(
                        &mut self.spriteram,
                        ((a - 0xFFC000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFD000..=0xFFDFFF => {
                    Self::write_ram_word(
                        &mut self.raster_ram,
                        ((a - 0xFFD000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFE000..=0xFFEFFF => {
                    self.write_palette_word(((a - 0xFFE000) >> 1) as usize, val, mask);
                }
                0xFFF000 if has_lo => {
                    self.spr_pal_bank = u16::from(lo & 0x03);
                    self.char_pal_bank = u16::from((lo & 0x1C) >> 2);
                    self.flip_screen = (lo & 0x80) != 0;
                }
                0xFFF002 if has_lo => {
                    self.gfxbank[0] = (lo >> 4) & 0x0F;
                    self.gfxbank[1] = lo & 0x0F;
                }
                0xFFF004 => self.scrolly[0] = (self.scrolly[0] & !mask) | (val & mask),
                0xFFF006 if has_lo => self.audio.write_latch(lo),
                0xFFF00E => self.bitmap_enable = (self.bitmap_enable & !mask) | (val & mask),
                _ => {}
            },
            VSystemMachine::Karatblz | VSystemMachine::KaratblzBl => match a {
                0x080000..=0x081FFF => {
                    Self::write_ram_word(
                        &mut self.vram0,
                        ((a - 0x080000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x082000..=0x083FFF => {
                    Self::write_ram_word(
                        &mut self.vram1,
                        ((a - 0x082000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x0A0000..=0x0AFFFF => {
                    Self::write_ram_word(
                        &mut self.spr_lookup0,
                        ((a - 0x0A0000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x0B0000..=0x0BFFFF => {
                    Self::write_ram_word(
                        &mut self.spr_lookup1,
                        ((a - 0x0B0000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x0C0000..=0x0CFFFF => {
                    Self::write_ram_word(
                        &mut self.work_ram,
                        ((a - 0x0C0000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x0F8000..=0x0FBFFF => {
                    Self::write_ram_word(
                        &mut self.work_ram2,
                        ((a - 0x0F8000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x0FC000..=0x0FC7FF => {
                    Self::write_ram_word(
                        &mut self.spriteram,
                        ((a - 0x0FC000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x0FE000..=0x0FE7FF => {
                    self.write_palette_word(((a - 0x0FE000) >> 1) as usize, val, mask);
                }
                0x0FF000 if has_hi => self.flip_screen = (hi & 0x80) != 0,
                0x0FF002 if has_hi => {
                    self.gfxbank[0] = hi & 0x01;
                    self.gfxbank[1] = (hi & 0x08) >> 3;
                }
                0x0FF006 if has_lo => self.audio.write_latch(lo),
                0x0FF008 => self.scrollx[0] = (self.scrollx[0] & !mask) | (val & mask),
                0x0FF00A => self.scrolly[0] = (self.scrolly[0] & !mask) | (val & mask),
                0x0FF00C => self.scrollx[1] = (self.scrollx[1] & !mask) | (val & mask),
                0x0FF00E => self.scrolly[1] = (self.scrolly[1] & !mask) | (val & mask),
                _ => {}
            },
            VSystemMachine::Spinlbrk => match a {
                0x080000..=0x080FFF => {
                    Self::write_ram_word(
                        &mut self.vram0,
                        ((a - 0x080000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x082000..=0x082FFF => {
                    Self::write_ram_word(
                        &mut self.vram1,
                        ((a - 0x082000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFF8000..=0xFFBFFF => {
                    Self::write_ram_word(
                        &mut self.work_ram,
                        ((a - 0xFF8000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFC000..=0xFFC7FF => {
                    Self::write_ram_word(
                        &mut self.spriteram,
                        ((a - 0xFFC000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFD000..=0xFFD1FF => {
                    Self::write_ram_word(
                        &mut self.raster_ram,
                        ((a - 0xFFD000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFE000..=0xFFE7FF => {
                    self.write_palette_word(((a - 0xFFE000) >> 1) as usize, val, mask);
                }
                0xFFF000 => {
                    if has_hi {
                        self.flip_screen = (hi & 0x80) != 0;
                    }
                    if has_lo {
                        self.gfxbank[0] = lo & 0x07;
                        self.gfxbank[1] = (lo >> 3) & 0x07;
                    }
                }
                0xFFF002 => self.scrollx[1] = (self.scrollx[1] & !mask) | (val & mask),
                0xFFF006 if has_lo => self.audio.write_latch(lo),
                _ => {}
            },
            VSystemMachine::Turbofrc => match a {
                0x0C0000..=0x0CFFFF => {
                    Self::write_ram_word(
                        &mut self.work_ram,
                        ((a - 0x0C0000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x0D0000..=0x0D1FFF => {
                    Self::write_ram_word(
                        &mut self.vram0,
                        ((a - 0x0D0000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x0D2000..=0x0D3FFF => {
                    Self::write_ram_word(
                        &mut self.vram1,
                        ((a - 0x0D2000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x0E0000..=0x0E3FFF => {
                    Self::write_ram_word(
                        &mut self.spr_lookup0,
                        ((a - 0x0E0000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x0E4000..=0x0E7FFF => {
                    Self::write_ram_word(
                        &mut self.spr_lookup1,
                        ((a - 0x0E4000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x0F8000..=0x0FBFFF => {
                    Self::write_ram_word(
                        &mut self.work_ram2,
                        ((a - 0x0F8000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x0FC000..=0x0FC7FF => {
                    Self::write_ram_word(
                        &mut self.spriteram,
                        ((a - 0x0FC000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x0FD000..=0x0FDFFF => {
                    Self::write_ram_word(
                        &mut self.raster_ram,
                        ((a - 0x0FD000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x0FE000..=0x0FE7FF => {
                    self.write_palette_word(((a - 0x0FE000) >> 1) as usize, val, mask);
                }
                0x0FF000 if has_lo => self.flip_screen = (lo & 0x80) != 0,
                0x0FF002 => self.scrolly[0] = (self.scrolly[0] & !mask) | (val & mask),
                0x0FF004 => self.scrollx[1] = (self.scrollx[1] & !mask) | (val & mask),
                0x0FF006 => self.scrolly[1] = (self.scrolly[1] & !mask) | (val & mask),
                0x0FF008..=0x0FF00B => {
                    let off = ((a - 0x0FF008) >> 1) as usize;
                    let w = (self.bank_words[off] & !mask) | (val & mask);
                    self.bank_words[off] = w;
                    self.gfxbank[4 * off] = (w & 0x0F) as u8;
                    self.gfxbank[4 * off + 1] = ((w >> 4) & 0x0F) as u8;
                    self.gfxbank[4 * off + 2] = ((w >> 8) & 0x0F) as u8;
                    self.gfxbank[4 * off + 3] = ((w >> 12) & 0x0F) as u8;
                }
                0x0FF00E if has_hi => self.audio.write_latch(hi),
                _ => {}
            },
            VSystemMachine::AerofgtB | VSystemMachine::Aerfboot | VSystemMachine::Aerfboo2 => {
                match a {
                    0x0C0000..=0x0CFFFF => {
                        Self::write_ram_word(
                            &mut self.work_ram,
                            ((a - 0x0C0000) >> 1) as usize,
                            val,
                            mask,
                        );
                    }
                    0x0D0000..=0x0D1FFF => {
                        Self::write_ram_word(
                            &mut self.vram0,
                            ((a - 0x0D0000) >> 1) as usize,
                            val,
                            mask,
                        );
                    }
                    0x0D2000..=0x0D3FFF => {
                        Self::write_ram_word(
                            &mut self.vram1,
                            ((a - 0x0D2000) >> 1) as usize,
                            val,
                            mask,
                        );
                    }
                    0x0E0000..=0x0E3FFF => {
                        Self::write_ram_word(
                            &mut self.spr_lookup0,
                            ((a - 0x0E0000) >> 1) as usize,
                            val,
                            mask,
                        );
                    }
                    0x0E4000..=0x0E7FFF => {
                        Self::write_ram_word(
                            &mut self.spr_lookup1,
                            ((a - 0x0E4000) >> 1) as usize,
                            val,
                            mask,
                        );
                    }
                    0x0F8000..=0x0FBFFF => {
                        Self::write_ram_word(
                            &mut self.work_ram2,
                            ((a - 0x0F8000) >> 1) as usize,
                            val,
                            mask,
                        );
                    }
                    0x0FC000..=0x0FC7FF => {
                        if self.machine == VSystemMachine::Aerfboot {
                            Self::write_ram_word(
                                &mut self.tx_ram,
                                ((a - 0x0FC000) >> 1) as usize,
                                val,
                                mask,
                            );
                        } else {
                            Self::write_ram_word(
                                &mut self.spriteram,
                                ((a - 0x0FC000) >> 1) as usize,
                                val,
                                mask,
                            );
                        }
                    }
                    0x0FD000..=0x0FD7FF => {
                        self.write_palette_word(((a - 0x0FD000) >> 1) as usize, val, mask);
                    }
                    0x0FE000 if has_lo && self.machine == VSystemMachine::AerofgtB => {
                        self.flip_screen = (lo & 0x80) != 0;
                    }
                    0x0FE002 => self.scrolly[0] = (self.scrolly[0] & !mask) | (val & mask),
                    0x0FE004 => self.scrollx[1] = (self.scrollx[1] & !mask) | (val & mask),
                    0x0FE006 => self.scrolly[1] = (self.scrolly[1] & !mask) | (val & mask),
                    0x0FE008..=0x0FE00B => {
                        let off = ((a - 0x0FE008) >> 1) as usize;
                        let w = (self.bank_words[off] & !mask) | (val & mask);
                        self.bank_words[off] = w;
                        self.gfxbank[4 * off] = (w & 0x0F) as u8;
                        self.gfxbank[4 * off + 1] = ((w >> 4) & 0x0F) as u8;
                        self.gfxbank[4 * off + 2] = ((w >> 8) & 0x0F) as u8;
                        self.gfxbank[4 * off + 3] = ((w >> 12) & 0x0F) as u8;
                    }
                    0x0FE00E if has_hi => {
                        if self.machine == VSystemMachine::Aerfboo2 {
                            self.audio.oki_write(hi);
                        } else {
                            self.audio.write_latch(hi);
                        }
                    }
                    0x0FF000..=0x0FFFFF => {
                        Self::write_ram_word(
                            &mut self.raster_ram,
                            ((a - 0x0FF000) >> 1) as usize,
                            val,
                            mask,
                        );
                    }
                    0x108000..=0x10BFFF if self.machine == VSystemMachine::Aerfboot => {
                        Self::write_ram_word(
                            &mut self.spriteram,
                            ((a - 0x108000) >> 1) as usize,
                            val,
                            mask,
                        );
                    }
                    _ => {}
                }
            }
            VSystemMachine::Aerofgt => match a {
                0x1A0000..=0x1A07FF => {
                    self.write_palette_word(((a - 0x1A0000) >> 1) as usize, val, mask);
                }
                0x1B0000..=0x1B0FFF => {
                    Self::write_ram_word(
                        &mut self.raster_ram,
                        ((a - 0x1B0000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x1B2000..=0x1B3FFF => {
                    Self::write_ram_word(
                        &mut self.vram0,
                        ((a - 0x1B2000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x1B4000..=0x1B5FFF => {
                    Self::write_ram_word(
                        &mut self.vram1,
                        ((a - 0x1B4000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x1C0000..=0x1C7FFF => {
                    Self::write_ram_word(
                        &mut self.spr_lookup0,
                        ((a - 0x1C0000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x1D0000..=0x1D1FFF => {
                    Self::write_ram_word(
                        &mut self.spriteram,
                        ((a - 0x1D0000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFEF000..=0xFFEFFF => {
                    Self::write_ram_word(
                        &mut self.work_ram,
                        ((a - 0xFEF000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFFF80..=0xFFFF87 => {
                    let off = ((a - 0xFFFF80) >> 1) as usize;
                    let w = (self.bank_words[off] & !mask) | (val & mask);
                    self.bank_words[off] = w;
                    self.gfxbank[2 * off] = (w >> 8) as u8;
                    self.gfxbank[2 * off + 1] = (w & 0xFF) as u8;
                }
                0xFFFF88 => self.scrolly[0] = (self.scrolly[0] & !mask) | (val & mask),
                0xFFFF90 => self.scrolly[1] = (self.scrolly[1] & !mask) | (val & mask),
                0xFFFFA0..=0xFFFFBF if has_lo => {
                    let off = ((a - 0xFFFFA0) >> 1) as usize;
                    self.io1.write(off, lo);
                }
                0xFFFFC0 if has_lo => self.audio.write_latch(lo),
                _ => {}
            },
            VSystemMachine::Rpunch | VSystemMachine::Svolley => match a {
                0x040000..=0x04FFFF if self.machine == VSystemMachine::Rpunch => {
                    Self::write_ram_word(
                        &mut self.pixel_ram,
                        ((a - 0x040000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x060000..=0x060FFF => {
                    Self::write_ram_word(
                        &mut self.spriteram,
                        ((a - 0x060000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x080000..=0x081FFF => {
                    Self::write_ram_word(
                        &mut self.vram0,
                        ((a - 0x080000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x082000..=0x083FFF => {
                    Self::write_ram_word(
                        &mut self.vram1,
                        ((a - 0x082000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x0A0000..=0x0A07FF => {
                    self.write_palette_word(((a - 0x0A0000) >> 1) as usize, val, mask);
                }
                0x0C0000 => self.scrolly[0] = val & 0x1FF,
                0x0C0002 => self.scrollx[0] = val & 0x1FF,
                0x0C0004 => self.scrolly[1] = val & 0x1FF,
                0x0C0006 => self.scrollx[1] = val & 0x1FF,
                0x0C0008 if has_lo => {
                    if self.gga_addr == 0x0B {
                        self.gga_reg_0b = lo;
                    }
                }
                0x0C0028 if has_lo => self.gga_addr = lo & 0x0F,
                0x0C000C => self.videoflags = (self.videoflags & !mask) | (val & mask),
                0x0C000E if has_lo => self.audio.write_latch(lo),
                0x0C0010 if has_lo => self.rpunch_spr_num = lo & 0x3F,
                0x0C0012 if has_lo => self.rpunch_spr_pri = lo & 0x3F,
                0x0FC000..=0x0FFFFF => {
                    Self::write_ram_word(
                        &mut self.work_ram,
                        ((a - 0x0FC000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                _ => {}
            },
            VSystemMachine::F1Gp | VSystemMachine::F1GpBl | VSystemMachine::F1Gp2 => match a {
                0x800000..=0x801FFF if self.machine == VSystemMachine::F1GpBl => {
                    Self::write_ram_word(
                        &mut self.spriteram,
                        ((a - 0x800000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xA00000..=0xA07FFF if self.machine == VSystemMachine::F1Gp2 => {
                    Self::write_ram_word(
                        &mut self.spr_lookup0,
                        ((a - 0xA00000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xC00000..=0xC3FFFF if self.machine != VSystemMachine::F1Gp2 => {
                    self.write_roz_gfx_ram(((a - 0xC00000) >> 1) as usize, val, mask);
                }
                0xD00000..=0xD07FFF => {
                    Self::write_ram_word(
                        &mut self.vram1,
                        (((a - 0xD00000) & 0x1FFF) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xE00000..=0xE00FFF if self.machine == VSystemMachine::F1Gp2 => {
                    Self::write_ram_word(
                        &mut self.spriteram,
                        ((a - 0xE00000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xE00000..=0xE03FFF => {
                    Self::write_ram_word(
                        &mut self.spr_lookup0,
                        ((a - 0xE00000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xE04000..=0xE07FFF => {
                    Self::write_ram_word(
                        &mut self.spr_lookup1,
                        ((a - 0xE04000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xF00000..=0xF003FF => {
                    Self::write_ram_word(
                        &mut self.spriteram,
                        ((a - 0xF00000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xF10000..=0xF103FF => {
                    Self::write_ram_word(
                        &mut self.spriteram,
                        0x200 + ((a - 0xF10000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFF8000..=0xFFBFFF => {
                    Self::write_ram_word(
                        &mut self.work_ram,
                        ((a - 0xFF8000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFC000..=0xFFCFFF => {
                    Self::write_ram_word(
                        &mut self.shared_ram,
                        ((a - 0xFFC000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFD000..=0xFFDFFF => {
                    Self::write_ram_word(
                        &mut self.vram0,
                        ((a - 0xFFD000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFE000..=0xFFEFFF => {
                    self.write_palette_word(((a - 0xFFE000) >> 1) as usize, val, mask);
                }
                0xFFF000 => {
                    if has_hi && self.machine == VSystemMachine::F1Gp2 {
                        self.roz_bank = hi;
                    }
                    if has_lo && self.machine != VSystemMachine::F1GpBl {
                        self.flip_screen = (lo & 0x20) != 0;
                        self.gfxctrl = lo & 0xDF;
                    }
                }
                0xFFF002 if self.machine == VSystemMachine::F1Gp => {
                    self.scrollx[0] = (self.scrollx[0] & !mask) | (val & mask);
                }
                0xFFF004 if self.machine == VSystemMachine::F1Gp => {
                    self.scrolly[0] = (self.scrolly[0] & !mask) | (val & mask);
                }
                0xFFF008 if has_lo && self.machine != VSystemMachine::F1GpBl => {
                    self.audio.write_latch(lo);
                }
                0xFFF00A if self.machine == VSystemMachine::F1GpBl => {
                    self.f1gpbl_fgregs[0] = (self.f1gpbl_fgregs[0] & !mask) | (val & mask);
                }
                0xFFF00E if has_lo && self.machine == VSystemMachine::F1GpBl => {
                    self.audio.oki_write(lo);
                }
                0xFFF020..=0xFFF03F if self.machine == VSystemMachine::F1Gp2 => {
                    self.k053936.write_ctrl(((a - 0xFFF020) >> 1) as usize, val, mask);
                }
                0xFFF040..=0xFFF05F if self.machine == VSystemMachine::F1Gp => {
                    self.k053936.write_ctrl(((a - 0xFFF040) >> 1) as usize, val, mask);
                }
                0xFFF044 if self.machine == VSystemMachine::F1Gp2 => {
                    self.scrollx[0] = (self.scrollx[0] & !mask) | (val & mask);
                }
                0xFFF046 if self.machine == VSystemMachine::F1Gp2 => {
                    self.scrolly[0] = (self.scrolly[0] & !mask) | (val & mask);
                }
                0xFFF800..=0xFFF809 if self.machine == VSystemMachine::F1GpBl => {
                    let i = ((a - 0xFFF800) >> 1) as usize % 5;
                    self.f1gpbl_rozregs[i] = (self.f1gpbl_rozregs[i] & !mask) | (val & mask);
                }
                _ => {}
            },
            VSystemMachine::Crshrace => match a {
                0xA00000..=0xA0FFFF => {
                    Self::write_ram_word(
                        &mut self.spr_lookup0,
                        ((a - 0xA00000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xD00000..=0xD01FFF => {
                    Self::write_ram_word(
                        &mut self.vram0,
                        ((a - 0xD00000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xE00000..=0xE01FFF => {
                    Self::write_ram_word(
                        &mut self.spriteram,
                        ((a - 0xE00000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFE0000..=0xFEFFFF => {
                    Self::write_ram_word(
                        &mut self.work_ram,
                        ((a - 0xFE0000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFC000 if has_lo => self.roz_bank = lo,
                0xFFD000..=0xFFDFFF => {
                    Self::write_ram_word(
                        &mut self.vram1,
                        ((a - 0xFFD000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFE000..=0xFFEFFF => {
                    self.write_palette_word(((a - 0xFFE000) >> 1) as usize, val, mask);
                }
                0xFFF000 if has_lo => {
                    self.gfxctrl = lo;
                    self.flip_screen = (lo & 0x20) != 0;
                }
                0xFFF008 if has_lo => self.audio.write_latch(lo),
                0xFFF020..=0xFFF03F => {
                    self.k053936.write_ctrl(((a - 0xFFF020) >> 1) as usize, val, mask);
                }
                _ => {}
            },
            VSystemMachine::Taotaido => match a {
                0x800000..=0x803FFF => {
                    Self::write_ram_word(
                        &mut self.vram0,
                        ((a - 0x800000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xA00000..=0xA01FFF => {
                    Self::write_ram_word(
                        &mut self.spriteram,
                        ((a - 0xA00000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xC00000..=0xC0FFFF => {
                    Self::write_ram_word(
                        &mut self.spr_lookup0,
                        ((a - 0xC00000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFE0000..=0xFEFFFF => {
                    Self::write_ram_word(
                        &mut self.work_ram,
                        ((a - 0xFE0000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFC000..=0xFFCFFF => {
                    self.write_palette_word(((a - 0xFFC000) >> 1) as usize, val, mask);
                }
                0xFFE000..=0xFFE3FF => {
                    Self::write_ram_word(
                        &mut self.raster_ram,
                        ((a - 0xFFE000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFFF08..=0xFFFF0F => {
                    let reg = ((a - 0xFFFF08) >> 1) as usize;
                    if has_hi {
                        self.gfxbank[reg * 2] = hi;
                    }
                    if has_lo {
                        self.gfxbank[reg * 2 + 1] = lo;
                    }
                }
                0xFFFF40..=0xFFFF47 => {
                    let base = (a - 0xFFFF40) as usize;
                    if has_hi && base < 8 {
                        self.taotaido_sprbank[base] = hi;
                    }
                    if has_lo && base + 1 < 8 {
                        self.taotaido_sprbank[base + 1] = lo;
                    }
                }
                0xFFFF80..=0xFFFF9F if has_lo => {
                    self.io1.write(((a - 0xFFFF80) >> 1) as usize, lo);
                }
                0xFFFFA0..=0xFFFFBF if has_lo => {
                    self.io2.write(((a - 0xFFFFA0) >> 1) as usize, lo);
                }
                0xFFFFC0 if has_lo => self.audio.write_latch(lo),
                _ => {}
            },
            VSystemMachine::Welltris | VSystemMachine::Quiz18k => match a {
                0x800000..=0x81FFFF => {
                    Self::write_ram_word(
                        &mut self.pixel_ram,
                        ((a - 0x800000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFF8000..=0xFFBFFF => {
                    Self::write_ram_word(
                        &mut self.work_ram,
                        ((a - 0xFF8000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFC000..=0xFFC3FF => {
                    Self::write_ram_word(
                        &mut self.spriteram,
                        ((a - 0xFFC000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFD000..=0xFFDFFF => {
                    Self::write_ram_word(
                        &mut self.vram0,
                        ((a - 0xFFD000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFFE000..=0xFFEFFF => {
                    self.write_palette_word(((a - 0xFFE000) >> 1) as usize, val, mask);
                }
                0xFFF000 if has_lo => {
                    self.char_pal_bank = u16::from(lo & 0x03);
                    self.flip_screen = (lo & 0x80) != 0;
                    self.spr_pal_bank = u16::from((lo & 0x20) >> 5);
                    self.pixel_pal_bank = u16::from((lo & 0x08) >> 3);
                }
                0xFFF002 if has_lo => {
                    self.gfxbank[0] = (lo >> 4) & 0x0F;
                    self.gfxbank[1] = lo & 0x0F;
                }
                0xFFF004 => self.scrollx[0] = val.wrapping_sub(14),
                0xFFF006 => self.scrolly[0] = val,
                0xFFF008 if has_lo => self.audio.write_latch(lo),
                _ => {}
            },
            VSystemMachine::Inufuku | VSystemMachine::Dunk3On3 => match a {
                0x200000 => {
                    let di = (val & 0x0800) != 0;
                    let clk = (val & 0x1000) != 0;
                    let cs = (val & 0x2000) != 0;
                    self.eeprom.wire(cs, clk, di);
                }
                0x280000 if has_lo => self.audio.write_latch(lo),
                0x300000..=0x301FFF => {
                    self.write_palette_word(((a - 0x300000) >> 1) as usize, val, mask);
                }
                0x380000..=0x3801FF => {
                    Self::write_ram_word(
                        &mut self.raster_ram,
                        ((a - 0x380000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x400000..=0x401FFF => {
                    Self::write_ram_word(
                        &mut self.vram0,
                        ((a - 0x400000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x402000..=0x403FFF => {
                    Self::write_ram_word(
                        &mut self.vram1,
                        ((a - 0x402000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x404000..=0x40FFFF => {
                    Self::write_ram_word(
                        &mut self.work_ram2,
                        ((a - 0x404000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x580000..=0x581FFF => {
                    Self::write_ram_word(
                        &mut self.spriteram,
                        ((a - 0x580000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x600000..=0x61FFFF => {
                    Self::write_ram_word(
                        &mut self.spr_lookup0,
                        ((a - 0x600000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x780004 => self.char_pal_bank = (val & 0xF000) >> 12,
                0x780006 => self.spr_pal_bank = (val & 0xF000) >> 12,
                0x7A0000 => self.scrollx[0] = val.wrapping_add(1),
                0x7A0002 => self.scrolly[0] = val,
                0x7A0004 => self.scrollx[1] = val.wrapping_sub(3),
                0x7A0006 => self.scrolly[1] = val.wrapping_add(1),
                0x7A0008 => self.bg_raster_en = (val & 0x0200) == 0,
                0xFD0000..=0xFDFFFF => {
                    Self::write_ram_word(
                        &mut self.work_ram,
                        ((a - 0xFD0000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                _ => {}
            },
        }
    }
}

struct MainM68kBus<'a>(&'a mut VsHardware);

impl M68kBus for MainM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.0.main_read_word_masked(addr);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.main_read_word_masked(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.0.main_write_word_masked(addr, u16::from(val) << 8, 0xFF00);
        } else {
            self.0.main_write_word_masked(addr, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.main_write_word_masked(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        self.0.main_irq
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.main_irq != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.0.main_irq = 0;
        None
    }
}

struct SubM68kBus<'a>(&'a mut VsHardware);

impl M68kBus for SubM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.read_word(addr & !1, 0);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = (addr & 0x00FF_FFFF) & !1;
        match a {
            0x000000..=0x01FFFF => VsHardware::read_rom_word(&self.0.sub_rom, a as usize),
            0xFF8000..=0xFFBFFF => {
                VsHardware::read_ram_word(&self.0.sub_ram, ((a - 0xFF8000) >> 1) as usize)
            }
            0xFFC000..=0xFFCFFF => {
                VsHardware::read_ram_word(&self.0.shared_ram, ((a - 0xFFC000) >> 1) as usize)
            }
            // ACIA 6850 status (bit 1 = TDRE ready)
            0xFFF030 => 0x0002,
            0xFFF032 => 0x0000,
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = (addr & 0x00FF_FFFF) & !1;
        let (w, m) =
            if (addr & 1) == 0 { (u16::from(val) << 8, 0xFF00) } else { (u16::from(val), 0x00FF) };
        match a {
            0xFF8000..=0xFFBFFF => {
                VsHardware::write_ram_word(
                    &mut self.0.sub_ram,
                    ((a - 0xFF8000) >> 1) as usize,
                    w,
                    m,
                );
            }
            0xFFC000..=0xFFCFFF => {
                VsHardware::write_ram_word(
                    &mut self.0.shared_ram,
                    ((a - 0xFFC000) >> 1) as usize,
                    w,
                    m,
                );
            }
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = (addr & 0x00FF_FFFF) & !1;
        match a {
            0xFF8000..=0xFFBFFF => {
                VsHardware::write_ram_word(
                    &mut self.0.sub_ram,
                    ((a - 0xFF8000) >> 1) as usize,
                    val,
                    0xFFFF,
                );
            }
            0xFFC000..=0xFFCFFF => {
                VsHardware::write_ram_word(
                    &mut self.0.shared_ram,
                    ((a - 0xFFC000) >> 1) as usize,
                    val,
                    0xFFFF,
                );
            }
            _ => {}
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        self.0.sub_irq
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.sub_irq != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.0.sub_irq = 0;
        None
    }
}

// ---------------------------------------------------------------------------
// Video rendering helpers
// ---------------------------------------------------------------------------

impl VsHardware {
    #[allow(clippy::too_many_arguments)]
    fn draw_tilemap_8x8_4bpp(
        screen: &mut [u16],
        pri_buf: &mut [u8],
        vis_x: usize,
        vis_y: usize,
        vis_w: usize,
        vis_h: usize,
        map_w: usize,
        map_h: usize,
        scan_cols: bool,
        gfx: &[u8],
        pal_base: u16,
        transpen: Option<u8>,
        pri_stamp: u8,
        flip_screen: bool,
        scroll_y: i32,
        row_scroll_x: impl Fn(usize) -> i32,
        tile_info: impl Fn(usize) -> (usize, u16),
    ) {
        let num_tiles = gfx.len() / 64;
        if num_tiles == 0 {
            return;
        }
        let num_tiles_pow2 = num_tiles.is_power_of_two();
        let num_tiles_mask = num_tiles.wrapping_sub(1);
        let mask_x = map_w * 8 - 1;
        let mask_y = map_h * 8 - 1;
        let y_end = (vis_y + vis_h).min(256);
        let x_end = (vis_x + vis_w).min(512);
        if vis_y >= y_end || vis_x >= x_end {
            return;
        }
        let span_w = x_end - vis_x;
        let pri_bit = 1u8 << pri_stamp;

        for sy in vis_y..y_end {
            let eff_y = if flip_screen { (255 - sy) as i32 } else { sy as i32 };
            let map_y = (eff_y.wrapping_add(scroll_y) as usize) & mask_y;
            let row_scroll = row_scroll_x(map_y);
            let ty = map_y >> 3;
            let py = map_y & 7;
            let dst_start = sy * 512 + vis_x;
            let scr_line = &mut screen[dst_start..dst_start + span_w];
            let pri_line = &mut pri_buf[dst_start..dst_start + span_w];
            let x_base = if flip_screen {
                (511 - vis_x as i32).wrapping_add(row_scroll)
            } else {
                (vis_x as i32).wrapping_add(row_scroll)
            };

            let mut k = 0usize;
            while k < span_w {
                let map_x = if flip_screen {
                    (x_base.wrapping_sub(k as i32) as usize) & mask_x
                } else {
                    (x_base.wrapping_add(k as i32) as usize) & mask_x
                };
                let tx = map_x >> 3;
                let fine_x = map_x & 7;
                let span = if flip_screen {
                    (fine_x + 1).min(span_w - k)
                } else {
                    (8 - fine_x).min(span_w - k)
                };

                let idx = if scan_cols { tx * map_h + ty } else { ty * map_w + tx };
                let (tile, color) = tile_info(idx);
                let wrapped = if num_tiles_pow2 { tile & num_tiles_mask } else { tile % num_tiles };
                let row_base = wrapped * 64 + py * 8;
                let color_base = pal_base + (color << 4);
                let scr_span = &mut scr_line[k..k + span];
                let pri_span = &mut pri_line[k..k + span];

                if let Some(tp) = transpen {
                    if !flip_screen {
                        let src = &gfx[row_base + fine_x..row_base + fine_x + span];
                        for ((dst, pri), &pen) in
                            scr_span.iter_mut().zip(pri_span.iter_mut()).zip(src.iter())
                        {
                            if pen != tp {
                                *dst = color_base + u16::from(pen);
                                *pri = pri_bit;
                            }
                        }
                    } else {
                        let src = &gfx[row_base + fine_x + 1 - span..=row_base + fine_x];
                        for ((dst, pri), &pen) in
                            scr_span.iter_mut().zip(pri_span.iter_mut()).zip(src.iter().rev())
                        {
                            if pen != tp {
                                *dst = color_base + u16::from(pen);
                                *pri = pri_bit;
                            }
                        }
                    }
                } else {
                    if !flip_screen {
                        let src = &gfx[row_base + fine_x..row_base + fine_x + span];
                        for (dst, &pen) in scr_span.iter_mut().zip(src.iter()) {
                            *dst = color_base + u16::from(pen);
                        }
                    } else {
                        let src = &gfx[row_base + fine_x + 1 - span..=row_base + fine_x];
                        for (dst, &pen) in scr_span.iter_mut().zip(src.iter().rev()) {
                            *dst = color_base + u16::from(pen);
                        }
                    }
                    pri_span.fill(pri_bit);
                }
                k += span;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tilemap_8x8_8bpp(
        screen: &mut [u16],
        pri_buf: &mut [u8],
        vis_x: usize,
        vis_y: usize,
        vis_w: usize,
        vis_h: usize,
        map_w: usize,
        map_h: usize,
        gfx: &[u8],
        pal_base: u16,
        transpen: Option<u8>,
        pri_stamp: u8,
        scroll_y: i32,
        row_scroll_x: impl Fn(usize) -> i32,
        tile_info: impl Fn(usize) -> (usize, bool),
    ) {
        let num_tiles = gfx.len() / 64;
        if num_tiles == 0 {
            return;
        }
        let num_tiles_pow2 = num_tiles.is_power_of_two();
        let num_tiles_mask = num_tiles.wrapping_sub(1);
        let mask_x = map_w * 8 - 1;
        let mask_y = map_h * 8 - 1;
        let y_end = (vis_y + vis_h).min(256);
        let x_end = (vis_x + vis_w).min(512);
        if vis_y >= y_end || vis_x >= x_end {
            return;
        }
        let span_w = x_end - vis_x;
        let pri_bit = 1u8 << pri_stamp;

        for sy in vis_y..y_end {
            let map_y = ((sy as i32).wrapping_add(scroll_y) as usize) & mask_y;
            let row_scroll = row_scroll_x(map_y);
            let ty = map_y >> 3;
            let py = map_y & 7;
            let row_off = ty * map_w;
            let dst_start = sy * 512 + vis_x;
            let scr_line = &mut screen[dst_start..dst_start + span_w];
            let pri_line = &mut pri_buf[dst_start..dst_start + span_w];
            let x_base = (vis_x as i32).wrapping_add(row_scroll);

            let mut k = 0usize;
            while k < span_w {
                let map_x = (x_base.wrapping_add(k as i32) as usize) & mask_x;
                let tx = map_x >> 3;
                let fine_x = map_x & 7;
                let span = (8 - fine_x).min(span_w - k);

                let (tile, flipy) = tile_info(row_off + tx);
                let wrapped = if num_tiles_pow2 { tile & num_tiles_mask } else { tile % num_tiles };
                let src_y = if flipy { 7 - py } else { py };
                let src_start = wrapped * 64 + src_y * 8 + fine_x;
                let src = &gfx[src_start..src_start + span];
                let scr_span = &mut scr_line[k..k + span];
                let pri_span = &mut pri_line[k..k + span];

                if let Some(tp) = transpen {
                    for ((dst, pri), &pen) in
                        scr_span.iter_mut().zip(pri_span.iter_mut()).zip(src.iter())
                    {
                        if pen != tp {
                            *dst = pal_base + u16::from(pen);
                            *pri = pri_bit;
                        }
                    }
                } else {
                    for (dst, &pen) in scr_span.iter_mut().zip(src.iter()) {
                        *dst = pal_base + u16::from(pen);
                    }
                    pri_span.fill(pri_bit);
                }
                k += span;
            }
        }
    }

    fn render_frame(&self, screen: &mut [u16], pri_buf: &mut [u8], fb: &mut Framebuffer) {
        let vis_x = self.profile.vis_x;
        let vis_y = self.profile.vis_y;
        let vis_w = fb.width() as usize;
        let vis_h = fb.height() as usize;

        let clear_pen = if self.machine == VSystemMachine::Crshrace && (self.gfxctrl & 0x04) == 0 {
            0x1FF
        } else {
            0
        };
        screen.fill(clear_pen);
        pri_buf.fill(0);

        match self.machine {
            VSystemMachine::Pspikes | VSystemMachine::PspikesC | VSystemMachine::Kickball => {
                let scrolly = i32::from(self.scrolly[0]);
                Self::draw_tilemap_8x8_4bpp(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    64,
                    32,
                    false,
                    &self.gfx_bg0,
                    0,
                    None,
                    0,
                    self.flip_screen,
                    scrolly,
                    |my| i32::from(self.raster_ram[(my.wrapping_sub(scrolly as usize)) & 0xFF]),
                    |idx| {
                        let code = self.vram0[idx];
                        let bank = usize::from((code & 0x1000) >> 12);
                        let tile =
                            usize::from(code & 0x0FFF) | (usize::from(self.gfxbank[bank]) << 12);
                        let color = ((code & 0xE000) >> 13) + 8 * self.char_pal_bank;
                        (tile, color)
                    },
                );
                let cfg = VsSpr2Config { xoffs: 0, yoffs: 0, pal_base_entry: 1024, pritype: 0 };
                let lkp_len =
                    if self.machine == VSystemMachine::Kickball { 0x8000 } else { 0x2000 };
                let lkp = &self.spr_lookup0[..lkp_len.min(self.spr_lookup0.len())];
                draw_vsystem_spr2(
                    screen,
                    pri_buf,
                    &self.spriteram,
                    &self.gfx_spr0,
                    cfg,
                    self.spr_pal_bank,
                    1,
                    self.flip_screen,
                    |c| usize::from(lkp[(c as usize) % lkp.len()]),
                );
                draw_vsystem_spr2(
                    screen,
                    pri_buf,
                    &self.spriteram,
                    &self.gfx_spr0,
                    cfg,
                    self.spr_pal_bank,
                    0,
                    self.flip_screen,
                    |c| usize::from(lkp[(c as usize) % lkp.len()]),
                );
                blit_visarea_to_fb(fb, screen, &self.palette_rgba, vis_x, vis_y);
            }
            VSystemMachine::PspikesB => {
                let scrolly = i32::from(self.scrolly[0]);
                Self::draw_tilemap_8x8_4bpp(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    64,
                    32,
                    false,
                    &self.gfx_bg0,
                    0,
                    None,
                    0,
                    false,
                    scrolly,
                    |my| {
                        i32::from(self.raster_ram[(my.wrapping_sub(scrolly as usize)) & 0xFF]) + 22
                    },
                    |idx| {
                        let code = self.vram0[idx];
                        let bank = usize::from((code & 0x1000) >> 12);
                        let tile =
                            usize::from(code & 0x0FFF) | (usize::from(self.gfxbank[bank]) << 12);
                        let color = ((code & 0xE000) >> 13) + 8 * self.char_pal_bank;
                        (tile, color)
                    },
                );
                // Bootleg sprite list
                let mut i = 4usize;
                while i + 3 < self.spriteram.len() {
                    if (self.spriteram[i - 1] & 0x8000) != 0 {
                        break;
                    }
                    let xpos = i32::from(self.spriteram[i + 2] & 0x1FF) - 34;
                    let ypos = 256 - i32::from(self.spriteram[i - 1] & 0x1FF) - 33;
                    let code = usize::from(self.spriteram[i] & 0x1FFF);
                    let flipx = (self.spriteram[i + 1] & 0x0800) != 0;
                    let color = self.spriteram[i + 1] & 0x000F;
                    blit_tile_4bpp(
                        screen,
                        pri_buf,
                        &self.gfx_spr0,
                        16,
                        16,
                        code,
                        1024 + (color << 4),
                        flipx,
                        false,
                        xpos,
                        ypos,
                        15,
                        None,
                    );
                    blit_tile_4bpp(
                        screen,
                        pri_buf,
                        &self.gfx_spr0,
                        16,
                        16,
                        code,
                        1024 + (color << 4),
                        flipx,
                        false,
                        xpos,
                        ypos + 512,
                        15,
                        None,
                    );
                    i += 4;
                }
                blit_visarea_to_fb(fb, screen, &self.palette_rgba, vis_x, vis_y);
            }
            VSystemMachine::Spikes91 => {
                let scrolly = i32::from(self.scrolly[0]);
                Self::draw_tilemap_8x8_4bpp(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    64,
                    32,
                    false,
                    &self.gfx_bg0,
                    0,
                    None,
                    0,
                    false,
                    scrolly,
                    |my| {
                        let ridx = ((my.wrapping_sub(scrolly as usize)) & 0xFF) + 0xF8;
                        i32::from(self.raster_ram[ridx % self.raster_ram.len()]) + 0x96 + 0x16
                    },
                    |idx| {
                        let code = self.vram0[idx];
                        let bank = usize::from((code & 0x1000) >> 12);
                        let tile =
                            usize::from(code & 0x0FFF) | (usize::from(self.gfxbank[bank]) << 12);
                        let color = (code & 0xE000) >> 13;
                        (tile, color)
                    },
                );
                let lkp = &self.spr_lookup_rom;
                if !lkp.is_empty() {
                    let mut i = self.spriteram.len().saturating_sub(4);
                    while i >= 4 {
                        let mut code = usize::from(self.spriteram[i] & 0x1FFF);
                        if code != 0 {
                            code |= usize::from(self.spikes91_lookup) << 13;
                            let tile = usize::from(lkp[code % lkp.len()]);
                            let xpos = i32::from(self.spriteram[i + 2] & 0x1FF) - 16;
                            let ypos = 256 - i32::from(self.spriteram[i + 1] & 0xFF) - 26;
                            let flipx = (self.spriteram[i + 3] & 0x8000) != 0;
                            let color = (self.spriteram[i + 3] & 0x00F0) >> 4;
                            blit_tile_4bpp(
                                screen,
                                pri_buf,
                                &self.gfx_spr0,
                                16,
                                16,
                                tile,
                                1024 + (color << 4),
                                flipx,
                                false,
                                xpos,
                                ypos,
                                15,
                                None,
                            );
                            blit_tile_4bpp(
                                screen,
                                pri_buf,
                                &self.gfx_spr0,
                                16,
                                16,
                                tile,
                                1024 + (color << 4),
                                flipx,
                                false,
                                xpos,
                                ypos + 512,
                                15,
                                None,
                            );
                        }
                        if i < 4 {
                            break;
                        }
                        i -= 4;
                    }
                }
                // Text overlay
                for y in 0..32usize {
                    for x in 0..64usize {
                        let w = self.tx_ram[y * 64 + x];
                        let tileno = usize::from(w & 0x1FFF);
                        let col = (w & 0xE000) >> 13;
                        blit_tile_4bpp(
                            screen,
                            pri_buf,
                            &self.gfx_bg0,
                            8,
                            8,
                            tileno,
                            col << 4,
                            false,
                            false,
                            (x * 8 + 24) as i32,
                            (y * 8 + 8) as i32,
                            15,
                            None,
                        );
                    }
                }
                blit_visarea_to_fb(fb, screen, &self.palette_rgba, vis_x, vis_y);
            }
            VSystemMachine::Wbbc97 => {
                let scrolly = i32::from(self.scrolly[0]);
                let trans = if self.bitmap_enable != 0 { Some(15) } else { None };
                Self::draw_tilemap_8x8_4bpp(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    64,
                    32,
                    false,
                    &self.gfx_bg0,
                    0,
                    trans,
                    0,
                    self.flip_screen,
                    scrolly,
                    |my| i32::from(self.raster_ram[(my.wrapping_sub(scrolly as usize)) & 0xFF]),
                    |idx| {
                        let code = self.vram0[idx];
                        let bank = usize::from((code & 0x1000) >> 12);
                        let tile =
                            usize::from(code & 0x0FFF) | (usize::from(self.gfxbank[bank]) << 12);
                        let color = ((code & 0xE000) >> 13) + 8 * self.char_pal_bank;
                        (tile, color)
                    },
                );
                let cfg = VsSpr2Config { xoffs: 0, yoffs: 0, pal_base_entry: 1024, pritype: 0 };
                let lkp = &self.spr_lookup0[..0x3000.min(self.spr_lookup0.len())];
                draw_vsystem_spr2(
                    screen,
                    pri_buf,
                    &self.spriteram,
                    &self.gfx_spr0,
                    cfg,
                    self.spr_pal_bank,
                    1,
                    self.flip_screen,
                    |c| usize::from(lkp[(c as usize) % lkp.len()]),
                );
                draw_vsystem_spr2(
                    screen,
                    pri_buf,
                    &self.spriteram,
                    &self.gfx_spr0,
                    cfg,
                    self.spr_pal_bank,
                    0,
                    self.flip_screen,
                    |c| usize::from(lkp[(c as usize) % lkp.len()]),
                );
                if self.bitmap_enable != 0 && !self.pixel_ram.is_empty() {
                    // Direct 15-bit GRB bitmap underneath transparent tile/sprite pixels
                    let pal_mask = self.palette_rgba.len().saturating_sub(1);
                    let dst = fb.rgba_mut();
                    for y in 0..vis_h {
                        let sy = (vis_y + y) & 0xFF;
                        let rshift = i32::from(self.raster_ram[sy & 0x7F]);
                        for x in 0..vis_w {
                            let sx = (vis_x + x) & 0x1FF;
                            let pen = usize::from(screen[sy * 512 + sx]);
                            let p = (y * vis_w + x) * 4;
                            if pri_buf[sy * 512 + sx] == 0 {
                                let bx = ((sx as i32) + rshift - 10) & 0x1FF;
                                let count = (16 + sy * 512 + bx as usize) & 0x1FFFF;
                                let col = self.pixel_ram[count % self.pixel_ram.len()] >> 1;
                                dst[p] = pal5bit((col >> 5) & 0x1F);
                                dst[p + 1] = pal5bit((col >> 10) & 0x1F);
                                dst[p + 2] = pal5bit(col & 0x1F);
                                dst[p + 3] = 0xFF;
                            } else {
                                let c = self.palette_rgba[pen & pal_mask];
                                dst[p..p + 4].copy_from_slice(&c);
                            }
                        }
                    }
                } else {
                    blit_visarea_to_fb(fb, screen, &self.palette_rgba, vis_x, vis_y);
                }
            }
            VSystemMachine::Karatblz | VSystemMachine::KaratblzBl => {
                let sx0 = i32::from(self.scrollx[0]) - 8;
                let sy0 = i32::from(self.scrolly[0]);
                let sx1 = i32::from(self.scrollx[1]) - 4;
                let sy1 = i32::from(self.scrolly[1]);
                Self::draw_tilemap_8x8_4bpp(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    64,
                    64,
                    false,
                    &self.gfx_bg0,
                    0,
                    None,
                    0,
                    self.flip_screen,
                    sy0,
                    |_| sx0,
                    |idx| {
                        let code = self.vram0[idx];
                        (
                            usize::from(code & 0x1FFF) | (usize::from(self.gfxbank[0]) << 13),
                            (code & 0xE000) >> 13,
                        )
                    },
                );
                Self::draw_tilemap_8x8_4bpp(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    64,
                    64,
                    false,
                    &self.gfx_bg1,
                    256,
                    Some(15),
                    0,
                    self.flip_screen,
                    sy1,
                    |_| sx1,
                    |idx| {
                        let code = self.vram1[idx];
                        (
                            usize::from(code & 0x1FFF) | (usize::from(self.gfxbank[1]) << 13),
                            (code & 0xE000) >> 13,
                        )
                    },
                );
                let cfg0 = VsSpr2Config { xoffs: 0, yoffs: 0, pal_base_entry: 512, pritype: 0 };
                let cfg1 = VsSpr2Config { xoffs: 0, yoffs: 0, pal_base_entry: 768, pritype: 0 };
                let lkp0 = &self.spr_lookup0;
                let lkp1 = &self.spr_lookup1;
                let sram1 = &self.spriteram[0x200..];
                let sram0 = &self.spriteram[..0x200];
                draw_vsystem_spr2(
                    screen,
                    pri_buf,
                    sram1,
                    &self.gfx_spr1,
                    cfg1,
                    0,
                    1,
                    self.flip_screen,
                    |c| usize::from(lkp1[(c as usize) % lkp1.len()]),
                );
                draw_vsystem_spr2(
                    screen,
                    pri_buf,
                    sram1,
                    &self.gfx_spr1,
                    cfg1,
                    0,
                    0,
                    self.flip_screen,
                    |c| usize::from(lkp1[(c as usize) % lkp1.len()]),
                );
                draw_vsystem_spr2(
                    screen,
                    pri_buf,
                    sram0,
                    &self.gfx_spr0,
                    cfg0,
                    0,
                    1,
                    self.flip_screen,
                    |c| usize::from(lkp0[(c as usize) % lkp0.len()]),
                );
                draw_vsystem_spr2(
                    screen,
                    pri_buf,
                    sram0,
                    &self.gfx_spr0,
                    cfg0,
                    0,
                    0,
                    self.flip_screen,
                    |c| usize::from(lkp0[(c as usize) % lkp0.len()]),
                );
                blit_visarea_to_fb(fb, screen, &self.palette_rgba, vis_x, vis_y);
            }
            VSystemMachine::Spinlbrk => {
                let sx1 = i32::from(self.scrollx[1]) - 4;
                Self::draw_tilemap_8x8_4bpp(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    64,
                    64,
                    false,
                    &self.gfx_bg0,
                    0,
                    None,
                    0,
                    self.flip_screen,
                    0,
                    |my| i32::from(self.raster_ram[my & 0xFF]) - 8,
                    |idx| {
                        let code = self.vram0[idx % self.vram0.len()];
                        (
                            usize::from(code & 0x0FFF) | (usize::from(self.gfxbank[0]) << 12),
                            (code & 0xF000) >> 12,
                        )
                    },
                );
                Self::draw_tilemap_8x8_4bpp(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    64,
                    64,
                    false,
                    &self.gfx_bg1,
                    256,
                    Some(15),
                    1,
                    self.flip_screen,
                    0,
                    |_| sx1,
                    |idx| {
                        let code = self.vram1[idx % self.vram1.len()];
                        (
                            usize::from(code & 0x1FFF) | (usize::from(self.gfxbank[1]) << 13),
                            (code & 0xE000) >> 13,
                        )
                    },
                );
                let cfg0 = VsSpr2Config { xoffs: 0, yoffs: 0, pal_base_entry: 512, pritype: 1 };
                let cfg1 = VsSpr2Config { xoffs: 0, yoffs: 0, pal_base_entry: 768, pritype: 1 };
                let sram0 = &self.spriteram[..0x200];
                let sram1 = &self.spriteram[0x200..];
                let rom_lkp = &self.spr_lookup_rom;
                draw_vsystem_spr2(
                    screen,
                    pri_buf,
                    sram0,
                    &self.gfx_spr0,
                    cfg0,
                    0,
                    0,
                    self.flip_screen,
                    |c| c as usize,
                );
                draw_vsystem_spr2(
                    screen,
                    pri_buf,
                    sram0,
                    &self.gfx_spr0,
                    cfg0,
                    0,
                    1,
                    self.flip_screen,
                    |c| c as usize,
                );
                draw_vsystem_spr2(
                    screen,
                    pri_buf,
                    sram1,
                    &self.gfx_spr1,
                    cfg1,
                    0,
                    0,
                    self.flip_screen,
                    |c| {
                        if rom_lkp.is_empty() {
                            c as usize
                        } else {
                            usize::from(rom_lkp[(c as usize) % rom_lkp.len()])
                        }
                    },
                );
                draw_vsystem_spr2(
                    screen,
                    pri_buf,
                    sram1,
                    &self.gfx_spr1,
                    cfg1,
                    0,
                    1,
                    self.flip_screen,
                    |c| {
                        if rom_lkp.is_empty() {
                            c as usize
                        } else {
                            usize::from(rom_lkp[(c as usize) % rom_lkp.len()])
                        }
                    },
                );
                blit_visarea_to_fb(fb, screen, &self.palette_rgba, vis_x, vis_y);
            }
            VSystemMachine::Turbofrc
            | VSystemMachine::AerofgtB
            | VSystemMachine::Aerfboot
            | VSystemMachine::Aerfboo2 => {
                let is_b = self.machine == VSystemMachine::AerofgtB;
                let dx_fix = if is_b { 1 } else { 0 };
                let sy0 = i32::from(self.scrolly[0]) + 2 - if self.flip_screen { 2 } else { 0 };
                let sx0 = if self.machine == VSystemMachine::Aerfboot {
                    i32::from(self.raster_ram[7]) + 174
                } else {
                    i32::from(self.raster_ram[7]) - 11 - if self.flip_screen { 188 } else { 0 }
                        + dx_fix
                };
                let sx1 = if self.machine == VSystemMachine::Aerfboot {
                    i32::from(self.scrollx[1]) + 172
                } else {
                    i32::from(self.scrollx[1]) - if self.flip_screen { 185 } else { 7 } + dx_fix
                };
                let sy1 = i32::from(self.scrolly[1]) + if self.flip_screen { 0 } else { 2 };

                Self::draw_tilemap_8x8_4bpp(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    64,
                    64,
                    false,
                    &self.gfx_bg0,
                    0,
                    None,
                    0,
                    self.flip_screen,
                    sy0,
                    |_| sx0,
                    |idx| {
                        let code = self.vram0[idx];
                        let bank = usize::from((code & 0x1800) >> 11);
                        (
                            usize::from(code & 0x07FF) | (usize::from(self.gfxbank[bank]) << 11),
                            (code & 0xE000) >> 13,
                        )
                    },
                );
                Self::draw_tilemap_8x8_4bpp(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    64,
                    64,
                    false,
                    &self.gfx_bg1,
                    256,
                    Some(15),
                    1,
                    self.flip_screen,
                    sy1,
                    |_| sx1,
                    |idx| {
                        let code = self.vram1[idx];
                        let bank = 4 | usize::from((code & 0x1800) >> 11);
                        (
                            usize::from(code & 0x07FF) | (usize::from(self.gfxbank[bank]) << 11),
                            (code & 0xE000) >> 13,
                        )
                    },
                );

                match self.machine {
                    VSystemMachine::Aerfboot => {
                        self.draw_aerfboot_sprites(screen, pri_buf);
                    }
                    VSystemMachine::Aerfboo2 => {
                        self.draw_aerfboo2_sprites(screen, pri_buf, 1, true);
                        self.draw_aerfboo2_sprites(screen, pri_buf, 1, false);
                        self.draw_aerfboo2_sprites(screen, pri_buf, 0, true);
                        self.draw_aerfboo2_sprites(screen, pri_buf, 0, false);
                    }
                    _ => {
                        let (xo, yo) = if is_b { (3, -1) } else { (0, 0) };
                        let cfg0 =
                            VsSpr2Config { xoffs: xo, yoffs: yo, pal_base_entry: 512, pritype: 0 };
                        let cfg1 =
                            VsSpr2Config { xoffs: xo, yoffs: yo, pal_base_entry: 768, pritype: 0 };
                        let lkp0 = &self.spr_lookup0[..0x2000.min(self.spr_lookup0.len())];
                        let lkp1 = &self.spr_lookup1[..0x2000.min(self.spr_lookup1.len())];
                        let sram1 = &self.spriteram[0x200..];
                        let sram0 = &self.spriteram[..0x200];
                        draw_vsystem_spr2(
                            screen,
                            pri_buf,
                            sram1,
                            &self.gfx_spr1,
                            cfg1,
                            0,
                            1,
                            self.flip_screen,
                            |c| usize::from(lkp1[(c as usize) % lkp1.len()]),
                        );
                        draw_vsystem_spr2(
                            screen,
                            pri_buf,
                            sram1,
                            &self.gfx_spr1,
                            cfg1,
                            0,
                            0,
                            self.flip_screen,
                            |c| usize::from(lkp1[(c as usize) % lkp1.len()]),
                        );
                        draw_vsystem_spr2(
                            screen,
                            pri_buf,
                            sram0,
                            &self.gfx_spr0,
                            cfg0,
                            0,
                            1,
                            self.flip_screen,
                            |c| usize::from(lkp0[(c as usize) % lkp0.len()]),
                        );
                        draw_vsystem_spr2(
                            screen,
                            pri_buf,
                            sram0,
                            &self.gfx_spr0,
                            cfg0,
                            0,
                            0,
                            self.flip_screen,
                            |c| usize::from(lkp0[(c as usize) % lkp0.len()]),
                        );
                    }
                }
                blit_visarea_to_fb(fb, screen, &self.palette_rgba, vis_x, vis_y);
            }
            VSystemMachine::Aerofgt => {
                let sx0 = i32::from(self.raster_ram[0x0000]) - 18;
                let sy0 = i32::from(self.scrolly[0]);
                let sx1 = i32::from(self.raster_ram[0x0200]) - 20;
                let sy1 = i32::from(self.scrolly[1]);
                Self::draw_tilemap_8x8_4bpp(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    64,
                    64,
                    false,
                    &self.gfx_bg0,
                    0,
                    None,
                    1,
                    false,
                    sy0,
                    |_| sx0,
                    |idx| {
                        let code = self.vram0[idx];
                        let bank = usize::from((code & 0x1800) >> 11);
                        (
                            usize::from(code & 0x07FF) | (usize::from(self.gfxbank[bank]) << 11),
                            (code & 0xE000) >> 13,
                        )
                    },
                );
                Self::draw_tilemap_8x8_4bpp(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    64,
                    64,
                    false,
                    &self.gfx_bg0,
                    256,
                    Some(15),
                    2,
                    false,
                    sy1,
                    |_| sx1,
                    |idx| {
                        let code = self.vram1[idx];
                        let bank = 4 | usize::from((code & 0x1800) >> 11);
                        (
                            usize::from(code & 0x07FF) | (usize::from(self.gfxbank[bank]) << 11),
                            (code & 0xE000) >> 13,
                        )
                    },
                );
                let cfg = VsSprConfig {
                    xoffs: 0,
                    yoffs: 0,
                    pal_mask: 0x1F,
                    pal_base_entry: 512,
                    transpen: 15,
                    use_priority: true,
                };
                let lkp = &self.spr_lookup_buf;
                draw_vsystem_spr(
                    screen,
                    pri_buf,
                    &self.spriteram_buf[..0x1000],
                    &self.gfx_spr0,
                    cfg,
                    |c| usize::from(lkp[(c as usize) & 0x3FFF]),
                    |col| if (col & 0x20) != 0 { 0 } else { 0xFC },
                );
                blit_visarea_to_fb(fb, screen, &self.palette_rgba, vis_x, vis_y);
            }
            VSystemMachine::Rpunch | VSystemMachine::Svolley => {
                let bg0_dx = if self.machine == VSystemMachine::Svolley { 8 } else { 0 };
                let sx0 = i32::from(self.scrollx[0]) + bg0_dx;
                let sy0 = i32::from(self.scrolly[0]);
                let sx1 = i32::from(self.scrollx[1]);
                let sy1 = i32::from(self.scrolly[1]);
                let vf = self.videoflags;
                Self::draw_tilemap_8x8_4bpp(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    64,
                    64,
                    true,
                    &self.gfx_bg0,
                    0,
                    None,
                    1,
                    false,
                    sy0,
                    |_| sx0,
                    |idx| {
                        let data = self.vram0[idx];
                        let code = if (vf & 0x0400) != 0 {
                            usize::from(data & 0x0FFF) | 0x2000
                        } else {
                            usize::from(data & 0x1FFF)
                        };
                        let col = ((vf & 0x0010) >> 1) | ((data >> 13) & 7);
                        (code, col)
                    },
                );
                Self::draw_tilemap_8x8_4bpp(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    64,
                    64,
                    true,
                    &self.gfx_bg1,
                    256,
                    Some(15),
                    2,
                    false,
                    sy1,
                    |_| sx1,
                    |idx| {
                        let data = self.vram1[idx];
                        let code = if (vf & 0x0800) != 0 {
                            usize::from(data & 0x0FFF) | 0x2000
                        } else {
                            usize::from(data & 0x1FFF)
                        };
                        let col = ((vf & 0x0020) >> 2) | ((data >> 13) & 7);
                        (code, col)
                    },
                );
                // Sprites (16x32)
                let spr_pal = if self.machine == VSystemMachine::Svolley { 0x080 } else { 0x300 };
                let spr_xoffs = if self.machine == VSystemMachine::Svolley { -4 } else { 0 };
                let mut offs = usize::from(self.rpunch_spr_num);
                while offs > 0 {
                    offs -= 1;
                    let ram = offs << 2;
                    let pri =
                        if offs < usize::from(self.rpunch_spr_pri) { Some(0xFC) } else { Some(0) };
                    let d0 = self.spriteram[ram];
                    let d1 = self.spriteram[ram + 1];
                    let d2 = self.spriteram[ram + 2];
                    let code = usize::from(d1 & 0x7FF);
                    let mut x = i32::from(d2 & 0x1FF) + 8;
                    let mut y = 513 - i32::from(d0 & 0x1FF);
                    if x >= (vis_x + vis_w) as i32 {
                        x -= 512;
                    }
                    if y >= (vis_y + vis_h) as i32 {
                        y -= 512;
                    }
                    let xflip = (d1 & 0x1000) != 0;
                    let yflip = (d1 & 0x0800) != 0;
                    let color = ((d1 >> 13) & 7) | ((vf & 0x0040) >> 3);
                    blit_tile_4bpp(
                        screen,
                        pri_buf,
                        &self.gfx_spr0,
                        16,
                        32,
                        code,
                        spr_pal + (color << 4),
                        xflip,
                        yflip,
                        x + spr_xoffs,
                        y,
                        15,
                        pri,
                    );
                }
                // Direct-mapped 4bpp bitmap on rpunch/rabiolep
                if self.machine == VSystemMachine::Rpunch && !self.pixel_ram.is_empty() {
                    let col_base = 512 + ((vf & 0x000F) << 4);
                    for sy in vis_y..(vis_y + vis_h).min(256) {
                        for sx in vis_x..(vis_x + vis_w).min(512) {
                            let px = (sx + 4) & 0x1FF;
                            let word = self.pixel_ram[(sy * 128) + (px >> 2)];
                            let shift = 12 - (px & 3) * 4;
                            let nib = (word >> shift) & 0x0F;
                            if nib != 0x0F {
                                screen[sy * 512 + sx] = col_base + nib;
                            }
                        }
                    }
                }
                blit_visarea_to_fb(fb, screen, &self.palette_rgba, vis_x, vis_y);
            }
            VSystemMachine::F1Gp => {
                self.k053936.zoom_draw(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    &self.vram1,
                    &self.gfx_roz,
                    0x7FF,
                    0,
                    0x300,
                    None,
                    0,
                );
                let sx = i32::from(self.scrollx[0]);
                let sy = i32::from(self.scrolly[0]);
                Self::draw_tilemap_8x8_8bpp(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    64,
                    32,
                    &self.gfx_bg0,
                    0,
                    Some(0xFF),
                    1,
                    sy,
                    |_| sx,
                    |idx| {
                        let c = self.vram0[idx];
                        (usize::from(c & 0x7FFF), (c & 0x8000) != 0)
                    },
                );
                let cfg0 = VsSpr2Config { xoffs: 0, yoffs: 0, pal_base_entry: 0x100, pritype: 2 };
                let cfg1 = VsSpr2Config { xoffs: 0, yoffs: 0, pal_base_entry: 0x200, pritype: 2 };
                let p0 = if self.gfxctrl == 0 { 2 } else { 0 };
                let lkp0 = &self.spr_lookup0[..0x2000.min(self.spr_lookup0.len())];
                let lkp1 = &self.spr_lookup1[..0x2000.min(self.spr_lookup1.len())];
                draw_vsystem_spr2(
                    screen,
                    pri_buf,
                    &self.spriteram[..0x200],
                    &self.gfx_spr0,
                    cfg0,
                    0,
                    p0,
                    false,
                    |c| usize::from(lkp0[(c as usize) & (lkp0.len() - 1)]),
                );
                draw_vsystem_spr2(
                    screen,
                    pri_buf,
                    &self.spriteram[0x200..],
                    &self.gfx_spr1,
                    cfg1,
                    0,
                    2,
                    false,
                    |c| usize::from(lkp1[(c as usize) & (lkp1.len() - 1)]),
                );
                blit_visarea_to_fb(fb, screen, &self.palette_rgba, vis_x, vis_y);
            }
            VSystemMachine::F1GpBl => {
                // Simple bootleg ROZ + FG + custom sprites
                let sx = i32::from(self.f1gpbl_fgregs[0]) + 8;
                Self::draw_tilemap_8x8_8bpp(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    64,
                    32,
                    &self.gfx_bg0,
                    0,
                    Some(0xFF),
                    1,
                    sx,
                    |_| 0,
                    |idx| {
                        let c = self.vram0[idx];
                        (usize::from(c & 0x7FFF), (c & 0x8000) != 0)
                    },
                );
                blit_visarea_to_fb(fb, screen, &self.palette_rgba, vis_x, vis_y);
            }
            VSystemMachine::F1Gp2 => {
                if (self.gfxctrl & 4) == 0 {
                    let sx = i32::from(self.scrollx[0]) - 80;
                    let sy = i32::from(self.scrolly[0]) - 26;
                    let draw_roz = |scr: &mut [u16], pb: &mut [u8], trans: Option<u8>| {
                        self.k053936.zoom_draw(
                            scr,
                            pb,
                            vis_x,
                            vis_y,
                            vis_w,
                            vis_h,
                            &self.vram1,
                            &self.gfx_roz,
                            0x7FF,
                            usize::from(self.roz_bank) << 11,
                            0x100,
                            trans,
                            0,
                        );
                    };
                    let draw_fg = |scr: &mut [u16], pb: &mut [u8], trans: Option<u8>| {
                        Self::draw_tilemap_8x8_8bpp(
                            scr,
                            pb,
                            vis_x,
                            vis_y,
                            vis_w,
                            vis_h,
                            64,
                            32,
                            &self.gfx_bg0,
                            0,
                            trans,
                            0,
                            sy,
                            |_| sx,
                            |idx| {
                                let c = self.vram0[idx];
                                (usize::from(c & 0x7FFF), (c & 0x8000) != 0)
                            },
                        );
                    };
                    let spr_cfg = VsSprConfig {
                        xoffs: 0,
                        yoffs: 0,
                        pal_mask: 0x3F,
                        pal_base_entry: 0x200,
                        transpen: 15,
                        use_priority: false,
                    };
                    let lkp = &self.spr_lookup0[..0x4000.min(self.spr_lookup0.len())];
                    match self.gfxctrl & 3 {
                        0 => {
                            draw_roz(screen, pri_buf, None);
                            draw_vsystem_spr(
                                screen,
                                pri_buf,
                                &self.spriteram[..0x800],
                                &self.gfx_spr0,
                                spr_cfg,
                                |c| usize::from(lkp[(c as usize) & (lkp.len() - 1)]),
                                |_| 0,
                            );
                            draw_fg(screen, pri_buf, Some(0xFF));
                        }
                        1 => {
                            draw_roz(screen, pri_buf, None);
                            draw_fg(screen, pri_buf, Some(0xFF));
                            draw_vsystem_spr(
                                screen,
                                pri_buf,
                                &self.spriteram[..0x800],
                                &self.gfx_spr0,
                                spr_cfg,
                                |c| usize::from(lkp[(c as usize) & (lkp.len() - 1)]),
                                |_| 0,
                            );
                        }
                        _ => {
                            draw_fg(screen, pri_buf, None);
                            draw_roz(screen, pri_buf, Some(0x0F));
                            draw_vsystem_spr(
                                screen,
                                pri_buf,
                                &self.spriteram[..0x800],
                                &self.gfx_spr0,
                                spr_cfg,
                                |c| usize::from(lkp[(c as usize) & (lkp.len() - 1)]),
                                |_| 0,
                            );
                        }
                    }
                }
                blit_visarea_to_fb(fb, screen, &self.palette_rgba, vis_x, vis_y);
            }
            VSystemMachine::Crshrace => {
                if (self.gfxctrl & 0x04) == 0 {
                    let vram1_mask = self.vram1.len() - 1;
                    let draw_bg = |scr: &mut [u16], pb: &mut [u8]| {
                        Self::draw_tilemap_8x8_8bpp(
                            scr,
                            pb,
                            vis_x,
                            vis_y,
                            vis_w,
                            vis_h,
                            64,
                            64,
                            &self.gfx_bg0,
                            0,
                            Some(0xFF),
                            0,
                            0,
                            |_| 0,
                            |idx| (usize::from(self.vram1[idx & vram1_mask]), false),
                        );
                    };
                    let draw_fg = |scr: &mut [u16], pb: &mut [u8]| {
                        self.k053936.zoom_draw(
                            scr,
                            pb,
                            vis_x,
                            vis_y,
                            vis_w,
                            vis_h,
                            &self.vram0,
                            &self.gfx_roz,
                            0xFFF,
                            usize::from(self.roz_bank) << 12,
                            256,
                            Some(0x0F),
                            0,
                        );
                    };
                    let spr_cfg = VsSprConfig {
                        xoffs: 0,
                        yoffs: 0,
                        pal_mask: 0x3F,
                        pal_base_entry: 512,
                        transpen: 15,
                        use_priority: false,
                    };
                    let lkp = &self.spr_lookup_buf;
                    if (self.gfxctrl & 0xFB) == 0 {
                        draw_vsystem_spr(
                            screen,
                            pri_buf,
                            &self.spriteram_buf[..0x1000],
                            &self.gfx_spr0,
                            spr_cfg,
                            |c| usize::from(lkp[(c as usize) & 0x7FFF]),
                            |_| 0,
                        );
                        draw_bg(screen, pri_buf);
                        draw_fg(screen, pri_buf);
                    } else {
                        draw_bg(screen, pri_buf);
                        draw_fg(screen, pri_buf);
                        draw_vsystem_spr(
                            screen,
                            pri_buf,
                            &self.spriteram_buf[..0x1000],
                            &self.gfx_spr0,
                            spr_cfg,
                            |c| usize::from(lkp[(c as usize) & 0x7FFF]),
                            |_| 0,
                        );
                    }
                }
                blit_visarea_to_fb(fb, screen, &self.palette_rgba, vis_x, vis_y);
            }
            VSystemMachine::Taotaido => {
                // 128x64 16x16 tilemap with per-scanline scroll from raster_ram
                let num_tiles = self.gfx_bg0.len() / 256;
                let y_end = (vis_y + vis_h).min(256);
                let x_end = (vis_x + vis_w).min(512);
                if num_tiles > 0 && vis_y < y_end && vis_x < x_end {
                    let num_tiles_pow2 = num_tiles.is_power_of_two();
                    let num_tiles_mask = num_tiles.wrapping_sub(1);
                    let span_w = x_end - vis_x;
                    for sy in vis_y..y_end {
                        let rx = i32::from(self.raster_ram[sy * 2] >> 4) + 30;
                        let ry = i32::from(self.raster_ram[sy * 2 + 1] >> 4);
                        let map_y = (ry as usize) & 0x3FF;
                        let ty_shift = ((map_y >> 4) & 0x3F) << 6;
                        let py_off = (map_y & 15) * 16;
                        let dst_start = sy * 512 + vis_x;
                        let scr_line = &mut screen[dst_start..dst_start + span_w];
                        let x_base = (vis_x as i32).wrapping_add(rx);

                        let mut k = 0usize;
                        while k < span_w {
                            let map_x = (x_base.wrapping_add(k as i32) as usize) & 0x7FF;
                            let tx = map_x >> 4;
                            let fine_x = map_x & 15;
                            let span = (16 - fine_x).min(span_w - k);
                            let vidx = (tx & 0x3F) | ty_shift | ((tx & 0x40) << 6);
                            let w = self.vram0[vidx];
                            let bank = usize::from((w & 0x0E00) >> 9);
                            let raw_code =
                                usize::from(w & 0x01FF) | (usize::from(self.gfxbank[bank]) << 9);
                            let code = if num_tiles_pow2 {
                                raw_code & num_tiles_mask
                            } else {
                                raw_code % num_tiles
                            };
                            let color_base = 0x300 + (((w & 0xF000) >> 12) << 4);
                            let src = &self.gfx_bg0
                                [code * 256 + py_off + fine_x..code * 256 + py_off + fine_x + span];
                            for (dst, &pen) in scr_line[k..k + span].iter_mut().zip(src.iter()) {
                                *dst = color_base + u16::from(pen);
                            }
                            k += span;
                        }
                    }
                }
                let cfg = VsSprConfig {
                    xoffs: 0,
                    yoffs: 0,
                    pal_mask: 0x3F,
                    pal_base_entry: 0,
                    transpen: 15,
                    use_priority: false,
                };
                let lkp = &self.spr_lookup_buf2;
                let sbank = self.taotaido_sprbank;
                draw_vsystem_spr(
                    screen,
                    pri_buf,
                    &self.spriteram_buf2[..0x1000],
                    &self.gfx_spr0,
                    cfg,
                    |c| {
                        let mut code = usize::from(lkp[(c as usize) & 0x7FFF]);
                        if code > 0x3FFF {
                            let blk = (code & 0x3800) >> 11;
                            code = (code & 0x07FF) | (usize::from(sbank[blk]) << 11);
                        }
                        code
                    },
                    |_| 0,
                );
                blit_visarea_to_fb(fb, screen, &self.palette_rgba, vis_x, vis_y);
            }
            VSystemMachine::Welltris | VSystemMachine::Quiz18k => {
                // Pixel background layer (512x256, 2 pixels per u16)
                let base_pal = 0x400 + 0x100 * self.pixel_pal_bank;
                for y in vis_y..(vis_y + vis_h).min(256) {
                    let dst_row = y * 512;
                    for x in 0..256usize {
                        let pix = self.pixel_ram[y * 256 + x];
                        screen[dst_row + x * 2] = base_pal + (pix >> 8);
                        screen[dst_row + x * 2 + 1] = base_pal + (pix & 0xFF);
                    }
                }
                let sx = i32::from(self.scrollx[0] as i16);
                let sy = i32::from(self.scrolly[0] as i16);
                Self::draw_tilemap_8x8_4bpp(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    64,
                    32,
                    false,
                    &self.gfx_bg0,
                    0,
                    Some(15),
                    0,
                    false,
                    sy,
                    |_| sx,
                    |idx| {
                        let code = self.vram0[idx];
                        let bank = usize::from((code & 0x1000) >> 12);
                        let tile =
                            usize::from(code & 0x0FFF) + (usize::from(self.gfxbank[bank]) << 12);
                        let color = ((code & 0xE000) >> 13) + 8 * self.char_pal_bank;
                        (tile, color)
                    },
                );
                let (xo, yo) =
                    if self.machine == VSystemMachine::Quiz18k { (6, 1) } else { (0, 0) };
                let cfg =
                    VsSpr2Config { xoffs: xo, yoffs: yo, pal_base_entry: 16 * 96, pritype: -1 };
                draw_vsystem_spr2(
                    screen,
                    pri_buf,
                    &self.spriteram,
                    &self.gfx_spr0,
                    cfg,
                    self.spr_pal_bank,
                    0,
                    false,
                    |c| c as usize,
                );
                blit_visarea_to_fb(fb, screen, &self.palette_rgba, vis_x, vis_y);
            }
            VSystemMachine::Inufuku | VSystemMachine::Dunk3On3 => {
                let bg_sx = i32::from(self.scrollx[0] as i16);
                let bg_sy = i32::from(self.scrolly[0] as i16);
                let tx_sx = i32::from(self.scrollx[1] as i16);
                let tx_sy = i32::from(self.scrolly[1] as i16);
                let use_raster = self.bg_raster_en;
                Self::draw_tilemap_8x8_8bpp(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    64,
                    64,
                    &self.gfx_bg0,
                    self.char_pal_bank << 8,
                    Some(255),
                    0,
                    bg_sy,
                    |my| {
                        if use_raster {
                            let line = my.wrapping_sub(bg_sy as usize) & 0xFF;
                            bg_sx.wrapping_add(i32::from(self.raster_ram[line] as i16))
                        } else {
                            bg_sx
                        }
                    },
                    |idx| (usize::from(self.vram0[idx]), false),
                );
                Self::draw_tilemap_8x8_8bpp(
                    screen,
                    pri_buf,
                    vis_x,
                    vis_y,
                    vis_w,
                    vis_h,
                    64,
                    64,
                    &self.gfx_bg1,
                    self.spr_pal_bank << 8,
                    Some(255),
                    4,
                    tx_sy,
                    |_| tx_sx,
                    |idx| (usize::from(self.vram1[idx]), false),
                );
                let cfg = VsSprConfig {
                    xoffs: 0,
                    yoffs: 1,
                    pal_mask: 0x3F,
                    pal_base_entry: 0,
                    transpen: 15,
                    use_priority: true,
                };
                let lkp = &self.spr_lookup0;
                draw_vsystem_spr(
                    screen,
                    pri_buf,
                    &self.spriteram_buf[..0x1000],
                    &self.gfx_spr0,
                    cfg,
                    |c| {
                        let i = (c as usize) * 2;
                        if i + 1 < lkp.len() {
                            (usize::from(lkp[i] & 7) << 16) + usize::from(lkp[i + 1])
                        } else {
                            0
                        }
                    },
                    |col| match (col >> 4) & 3 {
                        3 => 0xFE,
                        2 => 0xFC,
                        1 => 0xF0,
                        _ => 0x00,
                    },
                );
                blit_visarea_to_fb(fb, screen, &self.palette_rgba, vis_x, vis_y);
            }
        }
    }

    fn draw_aerfboot_sprites(&self, screen: &mut [u16], pri_buf: &mut [u8]) {
        let passes = [
            (self.spriteram.len(), self.raster_ram[0x202]),
            (self.spriteram.len() / 2, self.raster_ram[0x201]),
        ];
        for (start_len, reg) in passes {
            let last = ((i32::from(reg) << 5) - 0x8000) / 2;
            let last = last.max(0) as usize;
            if start_len < 4 {
                continue;
            }
            let mut i = start_len - 4;
            while i >= last {
                let w0 = self.spriteram[i];
                let w1 = self.spriteram[i + 1];
                let w2 = self.spriteram[i + 2];
                let w3 = self.spriteram[i + 3];
                let oy = i32::from(w0 & 0x1FF);
                let ox = i32::from(w1 & 0x1FF);
                let flipx = (w2 & 0x0800) != 0;
                let flipy = (w2 & 0x8000) != 0;
                let color = w2 & 0x000F;
                let pri = if (w2 & 0x0010) != 0 { Some(0) } else { Some(2) };
                let zoomx = 32 + u32::from((w1 >> 12) & 0x0F);
                let zoomy = 32 + u32::from((w0 >> 12) & 0x0F);
                let mut code = usize::from(w3 & 0x1FFF);
                if (w2 & 0x0040) == 0 {
                    code |= 0x2000;
                }
                let sy = ((oy + 15) & 0x1FF) - 16;
                let sx = ((ox + 19) & 0x1FF) - 16;
                let (gfx, base) =
                    if code >= 0x1000 { (&self.gfx_spr0, 512) } else { (&self.gfx_spr1, 768) };
                blit_16x16_zoom(
                    screen,
                    pri_buf,
                    gfx,
                    code,
                    base + (color << 4),
                    flipx,
                    flipy,
                    sx,
                    sy,
                    zoomx << 11,
                    zoomy << 11,
                    15,
                    pri,
                );
                if i < 4 {
                    break;
                }
                i -= 4;
            }
        }
    }

    fn draw_aerfboo2_sprites(
        &self,
        screen: &mut [u16],
        pri_buf: &mut [u8],
        chip: usize,
        want_pri: bool,
    ) {
        let base = chip * 0x200;
        let (gfx, lkp, pal_base) = if chip == 0 {
            (&self.gfx_spr0, &self.spr_lookup0, 512u16)
        } else {
            (&self.gfx_spr1, &self.spr_lookup1, 768u16)
        };
        if base + 0x200 > self.spriteram.len() || lkp.is_empty() {
            return;
        }
        let mut attr = base + 0x200 - 4;
        loop {
            let w0 = self.spriteram[attr];
            let w1 = self.spriteram[attr + 1];
            let w2 = self.spriteram[attr + 2];
            let w3 = self.spriteram[attr + 3];
            if (w2 & 0x0080) != 0 {
                let pri = (w2 & 0x0010) != 0;
                if pri == want_pri {
                    let ox = i32::from(w1 & 0x1FF);
                    let xsize = i32::from((w2 >> 8) & 7);
                    let zoomx = 32 - i32::from((w1 >> 12) & 0xF);
                    let oy = i32::from(w0 & 0x1FF);
                    let ysize = i32::from((w2 >> 12) & 7);
                    let zoomy = 32 - i32::from((w0 >> 12) & 0xF);
                    let flipx = (w2 & 0x0800) != 0;
                    let flipy = (w2 & 0x8000) != 0;
                    let color = (w2 & 0x000F) + 16 * self.spr_pal_bank;
                    let mut map = usize::from(w3);
                    let pri_mask = Some(if pri { 0 } else { 2 });
                    for y in 0..=ysize {
                        let cy = if flipy { ysize - y } else { y };
                        let sy = ((oy + (zoomy * cy) / 2 + 16) & 0x1FF) - 16;
                        for x in 0..=xsize {
                            let cx = if flipx { xsize - x } else { x };
                            let sx = ((ox + (zoomx * cx) / 2 + 16) & 0x1FF) - 16;
                            let code = usize::from(lkp[map % lkp.len()]);
                            blit_16x16_zoom(
                                screen,
                                pri_buf,
                                gfx,
                                code,
                                pal_base + (color << 4),
                                flipx,
                                flipy,
                                sx,
                                sy,
                                (zoomx as u32) << 11,
                                (zoomy as u32) << 11,
                                15,
                                pri_mask,
                            );
                            map += 1;
                        }
                        map += match xsize {
                            2 | 6 => 1,
                            4 => 3,
                            5 => 2,
                            _ => 0,
                        };
                    }
                }
            }
            if attr < base + 4 {
                break;
            }
            attr -= 4;
        }
    }
}

// ---------------------------------------------------------------------------
// Top-level ArcadeDriver implementation
// ---------------------------------------------------------------------------

/// Video System 68000 arcade board driver covering 8 MAME hardware families (52 ROM sets).
pub struct VSystemBoard {
    desc: &'static RomSetDesc,
    main_cpu: M68kCpu,
    sub_cpu: M68kCpu,
    z80_cpu: Z80Cpu,
    hw: VsHardware,
    screen_buf: Vec<u16>,
    pri_buf: Vec<u8>,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_sample_acc: f64,
}

impl VSystemBoard {
    /// Instantiates a Video System 68000 board from `rom_set` and `config`.
    ///
    /// # Errors
    /// Returns an error if the required `maincpu` ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let machine = machine_for(desc.shortname);
        let profile = VsProfile::for_machine(machine);

        let main_rom = rom_set
            .region("maincpu")
            .ok_or_else(|| format!("missing 'maincpu' ROM region for '{}'", desc.shortname))?
            .to_vec();
        let sub_rom = rom_set.region("sub").map(<[u8]>::to_vec).unwrap_or_default();
        let mut user1_rom = rom_set.region("user1").map(<[u8]>::to_vec).unwrap_or_default();
        let user2_rom = rom_set.region("user2").map(<[u8]>::to_vec).unwrap_or_default();

        // f1gp2 ROM_CONTINUE swaps the two 0x100000 halves of user1.
        if machine == VSystemMachine::F1Gp2 && user1_rom.len() >= 0x200000 {
            let (a, b) = user1_rom.split_at_mut(0x100000);
            a.swap_with_slice(&mut b[..0x100000]);
        }

        // Sprite lookup ROM where present (spinlbrk, spikes91): big-endian words (MAME
        // `ROM_REGION16_BE`, `ROM_LOAD16_BYTE` with the even byte high).
        let spr_lookup_rom: Vec<u16> = rom_set
            .region("sprlookuprom")
            .map(|r| r.as_chunks::<2>().0.iter().map(|&c| u16::from_be_bytes(c)).collect())
            .unwrap_or_default();

        let [gfx_bg0, gfx_bg1, gfx_spr0, gfx_spr1, gfx_roz] = Self::decode_gfx(rom_set, machine);

        let mut hw = VsHardware {
            machine,
            shortname: desc.shortname,
            profile,
            main_rom,
            sub_rom,
            user1_rom,
            user2_rom,
            spr_lookup_rom,
            gfx_bg0,
            gfx_bg1,
            gfx_spr0,
            gfx_spr1,
            gfx_roz,
            work_ram: vec![0; 0x8000],
            work_ram2: vec![0; 0x6000],
            sub_ram: vec![0; 0x2000],
            shared_ram: vec![0; 0x800],
            vram0: vec![0; 0x2000],
            vram1: vec![0; 0x1000],
            tx_ram: vec![0; 0x1000],
            raster_ram: vec![0; 0x800],
            spriteram: vec![0; 0x2000],
            spriteram_buf: vec![0; 0x2000],
            spriteram_buf2: vec![0; 0x2000],
            spr_lookup0: vec![0; 0x10000],
            spr_lookup1: vec![0; 0x8000],
            spr_lookup_buf: vec![0; 0x8000],
            spr_lookup_buf2: vec![0; 0x8000],
            pixel_ram: if matches!(
                machine,
                VSystemMachine::Wbbc97 | VSystemMachine::Welltris | VSystemMachine::Quiz18k
            ) {
                vec![0; 0x20000]
            } else if machine == VSystemMachine::Rpunch {
                vec![0xFFFF; 0x8000]
            } else {
                Vec::new()
            },
            roz_gfx_ram: if matches!(machine, VSystemMachine::F1Gp | VSystemMachine::F1GpBl) {
                vec![0; 0x20000]
            } else {
                Vec::new()
            },
            f1gpbl_fgregs: [0; 2],
            f1gpbl_rozregs: [0; 5],
            palette_ram: vec![0; profile.pal_entries],
            palette_rgba: vec![[0, 0, 0, 0xFF]; profile.pal_entries],
            gfxbank: [0; 8],
            bank_words: [0; 4],
            scrollx: [0; 2],
            scrolly: [0; 2],
            flip_screen: false,
            char_pal_bank: 0,
            spr_pal_bank: 0,
            pixel_pal_bank: 0,
            spikes91_lookup: 0,
            bitmap_enable: 0,
            videoflags: 0,
            rpunch_spr_num: 0,
            rpunch_spr_pri: 0,
            gga_addr: 0,
            gga_reg_0b: 0,
            gfxctrl: 0,
            roz_bank: 0,
            bg_raster_en: false,
            taotaido_sprbank: [0; 8],
            io1: Vs9209::default(),
            io2: Vs9209::default(),
            k053936: match machine {
                VSystemMachine::F1Gp => K053936::new(-58, -2),
                VSystemMachine::F1Gp2 | VSystemMachine::Crshrace => K053936::new(-48, -21),
                _ => K053936::default(),
            },
            eeprom: Eeprom93c46x16::new(),
            main_irq: 0,
            sub_irq: 0,
            input: FrameInput::default(),
            config: *config,
            audio: VsAudioState::new(rom_set, &profile),
        };

        let mut main_cpu = M68kCpu::new();
        let mut sub_cpu = M68kCpu::new();
        let mut z80_cpu = crate::z80::power_on();
        main_cpu.reset(&mut MainM68kBus(&mut hw));
        if profile.has_sub_m68k {
            sub_cpu.reset(&mut SubM68kBus(&mut hw));
        }
        z80_cpu.reset();

        Ok(Self {
            desc,
            main_cpu,
            sub_cpu,
            z80_cpu,
            hw,
            screen_buf: vec![0; 512 * 256],
            pri_buf: vec![0; 512 * 256],
            fb: Framebuffer::new(desc.screen.width, desc.screen.height),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_sample_acc: 0.0,
        })
    }

    fn decode_gfx(rom_set: &LoadedRomSet, machine: VSystemMachine) -> [Vec<u8>; 5] {
        let reg = |name: &str| rom_set.region(name).unwrap_or(&[]);
        match machine {
            VSystemMachine::Pspikes | VSystemMachine::PspikesC | VSystemMachine::Wbbc97 => [
                decode_8x8_4bpp_lsb(reg("gfx1")),
                Vec::new(),
                decode_16x16_4bpp_lsb(reg("gfx2")),
                Vec::new(),
                Vec::new(),
            ],
            VSystemMachine::Kickball => {
                let mut g2 = reg("gfx2").to_vec();
                // init_kickball: swap bits 5 and 6 on first 0x80000 bytes
                for b in g2.iter_mut().take(0x80000) {
                    let b5 = (*b >> 5) & 1;
                    let b6 = (*b >> 6) & 1;
                    *b = (*b & !0x60) | (b5 << 6) | (b6 << 5);
                }
                [
                    decode_8x8_4bpp_lsb(reg("gfx1")),
                    Vec::new(),
                    decode_kickball_16x16(&g2),
                    Vec::new(),
                    Vec::new(),
                ]
            }
            VSystemMachine::PspikesB => {
                let mut g1 = decode_pspikesb_8x8(reg("gfx1"));
                for p in &mut g1 {
                    *p ^= 0x0F;
                }
                [g1, Vec::new(), decode_pspikesb_16x16(reg("gfx2")), Vec::new(), Vec::new()]
            }
            VSystemMachine::Spikes91 => [
                decode_pspikesb_8x8(reg("gfx1")),
                Vec::new(),
                decode_16x16_4bpp_planar_quarters(reg("gfx2")),
                Vec::new(),
                Vec::new(),
            ],
            VSystemMachine::Karatblz
            | VSystemMachine::KaratblzBl
            | VSystemMachine::Spinlbrk
            | VSystemMachine::Turbofrc
            | VSystemMachine::AerofgtB => [
                decode_8x8_4bpp_lsb(reg("gfx1")),
                decode_8x8_4bpp_lsb(reg("gfx2")),
                decode_16x16_4bpp_lsb(reg("spritegfx")),
                decode_16x16_4bpp_lsb(reg("gfx4")),
                Vec::new(),
            ],
            VSystemMachine::Aerfboot => [
                decode_aerfboot_8x8(reg("gfx1"), 0),
                decode_aerfboot_8x8(reg("gfx1"), 0x20000),
                decode_aerfboot_16x16(reg("gfx2")),
                decode_aerfboot_16x16(reg("spritegfx")),
                Vec::new(),
            ],
            VSystemMachine::Aerfboo2 => {
                let s = reg("spritegfx");
                let (s0, s1) = if s.len() >= 0x200000 {
                    (&s[..0x100000], &s[0x100000..])
                } else {
                    (s, &[][..])
                };
                [
                    decode_aerfboo2_8x8(reg("gfx1")),
                    decode_aerfboo2_8x8(reg("gfx2")),
                    decode_aerfboo2_16x16(s0),
                    decode_aerfboo2_16x16(s1),
                    Vec::new(),
                ]
            }
            VSystemMachine::Aerofgt => [
                decode_8x8_4bpp_msb(reg("tiles")),
                Vec::new(),
                decode_16x16_4bpp_msb(reg("sprites")),
                Vec::new(),
                Vec::new(),
            ],
            VSystemMachine::Rpunch | VSystemMachine::Svolley => [
                decode_8x8_4bpp_lsb(reg("tiles1")),
                decode_8x8_4bpp_lsb(reg("tiles2")),
                decode_rpunch_16x32(reg("sprites")),
                Vec::new(),
                Vec::new(),
            ],
            VSystemMachine::F1Gp => [
                reg("fgtiles").to_vec(),
                Vec::new(),
                decode_16x16_4bpp_lsb(reg("sprites1")),
                decode_16x16_4bpp_lsb(reg("sprites2")),
                vec![0; 2048 * 256],
            ],
            VSystemMachine::F1GpBl => {
                let u3 = reg("user3");
                let s1 = if u3.len() >= 0x100000 { &u3[..0x100000] } else { u3 };
                let s2 = if u3.len() >= 0x180000 { &u3[0x100000..0x180000] } else { &[] };
                [
                    reg("fgtiles").to_vec(),
                    Vec::new(),
                    decode_16x16_4bpp_lsb(s1),
                    decode_16x16_4bpp_lsb(s2),
                    vec![0; 2048 * 256],
                ]
            }
            VSystemMachine::F1Gp2 => [
                reg("fgtiles").to_vec(),
                Vec::new(),
                decode_16x16_4bpp_lsb(reg("sprites1")),
                Vec::new(),
                decode_16x16_4bpp_msb(reg("roztiles")),
            ],
            VSystemMachine::Crshrace => [
                reg("chars").to_vec(),
                Vec::new(),
                decode_16x16_4bpp_lsb(reg("sprites")),
                Vec::new(),
                decode_16x16_4bpp_msb(reg("tiles")),
            ],
            VSystemMachine::Taotaido => [
                decode_16x16_4bpp_lsb(reg("bgtiles")),
                Vec::new(),
                decode_16x16_4bpp_lsb(reg("sprites")),
                Vec::new(),
                Vec::new(),
            ],
            VSystemMachine::Welltris | VSystemMachine::Quiz18k => [
                decode_8x8_4bpp_lsb(reg("chars")),
                Vec::new(),
                decode_16x16_4bpp_lsb(reg("sprites")),
                Vec::new(),
                Vec::new(),
            ],
            VSystemMachine::Inufuku | VSystemMachine::Dunk3On3 => [
                reg("bgtile").to_vec(),
                reg("txtile").to_vec(),
                if machine == VSystemMachine::Dunk3On3 {
                    decode_16x16_4bpp_lsb(reg("sprtile"))
                } else {
                    decode_16x16_4bpp_msb(reg("sprtile"))
                },
                Vec::new(),
                Vec::new(),
            ],
        }
    }

    fn latch_vblank_buffers(&mut self) {
        match self.hw.machine {
            VSystemMachine::Aerofgt | VSystemMachine::Crshrace => {
                self.hw.spriteram_buf.copy_from_slice(&self.hw.spriteram);
                let n = self.hw.spr_lookup_buf.len().min(self.hw.spr_lookup0.len());
                self.hw.spr_lookup_buf[..n].copy_from_slice(&self.hw.spr_lookup0[..n]);
            }
            VSystemMachine::Inufuku | VSystemMachine::Dunk3On3 => {
                self.hw.spriteram_buf.copy_from_slice(&self.hw.spriteram);
            }
            VSystemMachine::Taotaido => {
                self.hw.spriteram_buf2.copy_from_slice(&self.hw.spriteram_buf);
                self.hw.spriteram_buf.copy_from_slice(&self.hw.spriteram);
                let n = self.hw.spr_lookup_buf2.len().min(self.hw.spr_lookup0.len());
                self.hw.spr_lookup_buf2[..n].copy_from_slice(&self.hw.spr_lookup_buf[..n]);
                self.hw.spr_lookup_buf[..n].copy_from_slice(&self.hw.spr_lookup0[..n]);
            }
            _ => {}
        }
    }
}

impl ArcadeDriver for VSystemBoard {
    fn control_hints(&self) -> Vec<ControlHint> {
        match self.hw.machine {
            VSystemMachine::F1Gp | VSystemMachine::F1GpBl => {
                crate::drive::hints(Shifter::None, true, &[])
            }
            VSystemMachine::F1Gp2 => crate::drive::hints(Shifter::None, true, &["turbo"]),
            VSystemMachine::Crshrace => crate::drive::hints(Shifter::None, true, &["button 3"]),
            _ => Vec::new(),
        }
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.hw.work_ram)
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Video System 68k ({:?}): M68000 @ {} MHz{}",
            self.hw.machine,
            self.hw.profile.m68k_clock_hz / 1_000_000,
            if self.hw.profile.z80_clock_hz > 0 { " + Z80" } else { "" }
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.input = *input;
        self.hw.audio.begin_frame();

        let speed_pct = u64::from(self.hw.config.cpu_speed_percent.clamp(50, 200));
        let refresh = self.hw.profile.refresh_hz;
        let m68k_cpf = ((self.hw.profile.m68k_clock_hz as f64 / refresh) as u64 * speed_pct) / 100;
        let z80_cpf = (self.hw.profile.z80_clock_hz as f64 / refresh) as u64;

        // 256 fine interleaved slices per frame with Z80 stepped first keep early
        // power-on soundlatch NMIs (kickball, turbofrc) from landing before Z80 SP setup,
        // and keep YM2610/YM2151/OPL2 timer IRQs and dual-68k F1GP IPC tight.
        const SLICES: u64 = 256;
        let m68k_per_slice = (m68k_cpf / SLICES).max(1);
        let z80_per_slice = z80_cpf / SLICES;
        let slice_hz_den = ((refresh * (SLICES as f64)) * 100.0).round() as u64;
        let slice_hz_num = 100u64;

        let vblank_irq = if self.hw.machine == VSystemMachine::Aerfboo2 { 2 } else { 1 };
        let mid_irq = matches!(self.hw.machine, VSystemMachine::Rpunch | VSystemMachine::Svolley)
            && self.hw.gga_reg_0b == 0xC0;

        for slice in 0..SLICES {
            if slice == SLICES - 1 {
                self.latch_vblank_buffers();
                self.hw.main_irq = vblank_irq;
                self.main_cpu.invalidate_irq_cache();
                if self.hw.profile.has_sub_m68k {
                    self.hw.sub_irq = 1;
                    self.sub_cpu.invalidate_irq_cache();
                }
            } else if mid_irq && slice == SLICES / 2 {
                self.hw.main_irq = 1;
                self.main_cpu.invalidate_irq_cache();
            }

            if self.hw.profile.z80_clock_hz > 0 && z80_per_slice > 0 {
                let target_z = self.z80_cpu.cycles() + z80_per_slice;
                self.z80_cpu.run(&mut self.hw.audio, target_z);
            }

            let target_m = self.main_cpu.cycles() + m68k_per_slice;
            self.main_cpu.run(&mut MainM68kBus(&mut self.hw), target_m);

            if self.hw.profile.has_sub_m68k {
                let target_s = self.sub_cpu.cycles() + m68k_per_slice;
                self.sub_cpu.run(&mut SubM68kBus(&mut self.hw), target_s);
            }

            self.hw.audio.step_slice(slice_hz_num, slice_hz_den, render_audio);
        }

        if render_video {
            self.hw.render_frame(&mut self.screen_buf, &mut self.pri_buf, &mut self.fb);
        }

        let exact_samples = f64::from(DEFAULT_SAMPLE_RATE) / refresh;
        self.audio_sample_acc += exact_samples;
        let out_frames = self.audio_sample_acc as usize;
        self.audio_sample_acc -= out_frames as f64;
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.hw.audio.mix_into(&mut self.mixer);
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.hw.work_ram.fill(0);
        self.hw.work_ram2.fill(0);
        self.hw.sub_ram.fill(0);
        self.hw.shared_ram.fill(0);
        self.hw.vram0.fill(0);
        self.hw.vram1.fill(0);
        self.hw.tx_ram.fill(0);
        self.hw.raster_ram.fill(0);
        self.hw.spriteram.fill(0);
        self.hw.spriteram_buf.fill(0);
        self.hw.spriteram_buf2.fill(0);
        self.hw.spr_lookup0.fill(0);
        self.hw.spr_lookup1.fill(0);
        self.hw.spr_lookup_buf.fill(0);
        self.hw.spr_lookup_buf2.fill(0);
        if self.hw.machine == VSystemMachine::Rpunch {
            self.hw.pixel_ram.fill(0xFFFF);
        } else {
            self.hw.pixel_ram.fill(0);
        }
        self.hw.roz_gfx_ram.fill(0);
        self.hw.f1gpbl_fgregs = [0; 2];
        self.hw.f1gpbl_rozregs = [0; 5];
        self.hw.palette_ram.fill(0);
        self.hw.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.hw.gfxbank = [0; 8];
        self.hw.bank_words = [0; 4];
        self.hw.scrollx = [0; 2];
        self.hw.scrolly = [0; 2];
        self.hw.flip_screen = false;
        self.hw.char_pal_bank = 0;
        self.hw.spr_pal_bank = 0;
        self.hw.pixel_pal_bank = 0;
        self.hw.spikes91_lookup = 0;
        self.hw.bitmap_enable = 0;
        self.hw.videoflags = 0;
        self.hw.rpunch_spr_num = 0;
        self.hw.rpunch_spr_pri = 0;
        self.hw.gga_addr = 0;
        self.hw.gga_reg_0b = 0;
        self.hw.gfxctrl = 0;
        self.hw.roz_bank = 0;
        self.hw.bg_raster_en = false;
        self.hw.taotaido_sprbank = [0; 8];
        self.hw.io1.reset();
        self.hw.io2.reset();
        self.hw.k053936.reset();
        self.hw.main_irq = 0;
        self.hw.sub_irq = 0;
        self.hw.audio.reset();
        self.audio_sample_acc = 0.0;
        self.mixer.reset();

        self.main_cpu.reset(&mut MainM68kBus(&mut self.hw));
        if self.hw.profile.has_sub_m68k {
            self.sub_cpu.reset(&mut SubM68kBus(&mut self.hw));
        }
        self.z80_cpu.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"VSYB", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.z80_cpu.state(io);
            state_u16_slice(io, &mut self.hw.work_ram);
            state_u16_slice(io, &mut self.hw.work_ram2);
            state_u16_slice(io, &mut self.hw.sub_ram);
            state_u16_slice(io, &mut self.hw.shared_ram);
            state_u16_slice(io, &mut self.hw.vram0);
            state_u16_slice(io, &mut self.hw.vram1);
            state_u16_slice(io, &mut self.hw.tx_ram);
            state_u16_slice(io, &mut self.hw.raster_ram);
            state_u16_slice(io, &mut self.hw.spriteram);
            state_u16_slice(io, &mut self.hw.spriteram_buf);
            state_u16_slice(io, &mut self.hw.spriteram_buf2);
            state_u16_slice(io, &mut self.hw.spr_lookup0);
            state_u16_slice(io, &mut self.hw.spr_lookup1);
            state_u16_slice(io, &mut self.hw.spr_lookup_buf);
            state_u16_slice(io, &mut self.hw.spr_lookup_buf2);
            state_u16_slice(io, &mut self.hw.pixel_ram);
            state_u16_slice(io, &mut self.hw.roz_gfx_ram);
            state_u16_slice(io, &mut self.hw.f1gpbl_fgregs);
            state_u16_slice(io, &mut self.hw.f1gpbl_rozregs);
            state_u16_slice(io, &mut self.hw.palette_ram);
            self.hw.gfxbank.state(io);
            state_u16_slice(io, &mut self.hw.bank_words);
            state_u16_slice(io, &mut self.hw.scrollx);
            state_u16_slice(io, &mut self.hw.scrolly);
            self.hw.flip_screen.state(io);
            self.hw.char_pal_bank.state(io);
            self.hw.spr_pal_bank.state(io);
            self.hw.pixel_pal_bank.state(io);
            self.hw.spikes91_lookup.state(io);
            self.hw.bitmap_enable.state(io);
            self.hw.videoflags.state(io);
            self.hw.rpunch_spr_num.state(io);
            self.hw.rpunch_spr_pri.state(io);
            self.hw.gga_addr.state(io);
            self.hw.gga_reg_0b.state(io);
            self.hw.gfxctrl.state(io);
            self.hw.roz_bank.state(io);
            self.hw.bg_raster_en.state(io);
            self.hw.taotaido_sprbank.state(io);
            self.hw.io1.state(io);
            self.hw.io2.state(io);
            self.hw.k053936.state(io);
            self.hw.eeprom.state(io);
            self.hw.main_irq.state(io);
            self.hw.sub_irq.state(io);
            self.hw.audio.state(io);
            self.mixer.state(io);
            let mut acc_bits = self.audio_sample_acc.to_bits();
            acc_bits.state(io);
            if io.loading() {
                self.audio_sample_acc = f64::from_bits(acc_bits);
                self.hw.rebuild_palette_rgba();
                self.hw.rebuild_roz_gfx_from_ram();
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        if matches!(self.hw.machine, VSystemMachine::Inufuku | VSystemMachine::Dunk3On3) {
            Some(&self.hw.eeprom.data)
        } else {
            None
        }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if matches!(self.hw.machine, VSystemMachine::Inufuku | VSystemMachine::Dunk3On3) {
            self.hw.eeprom.load(data);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cab_rom::{
        EmptyRomSource, LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc,
        ScreenSpec, build_stored_zip, load_rom_set,
    };
    use forge_state::StateIo;

    use super::*;

    static SYNTH_PSPIKES_DESC: RomSetDesc = RomSetDesc {
        shortname: "pspikes",
        parent: None,
        bios: None,
        description: "Synthetic Power Spikes Test",
        year: "1991",
        manufacturer: "Video System",
        driver_id: "vsystem_pspikes",
        screen: ScreenSpec {
            width: 352,
            height: 240,
            refresh_hz: 61.31,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x40000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "main.bin",
                    size: 0x1000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x20000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "aud.bin",
                    size: 0x100,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
        ],
    };

    static SYNTH_AEROFGT_DESC: RomSetDesc = RomSetDesc {
        shortname: "aerofgt",
        parent: None,
        bios: None,
        description: "Synthetic Aero Fighters Test",
        year: "1992",
        manufacturer: "Video System",
        driver_id: "vsystem_aerofgt",
        screen: ScreenSpec {
            width: 320,
            height: 224,
            refresh_hz: 61.31,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: SYNTH_PSPIKES_DESC.regions,
    };

    fn synthetic_rom_set(desc: &'static RomSetDesc) -> LoadedRomSet {
        let mut main_rom = vec![0u8; 0x1000];
        // Initial SSP = 0x101000 (pspikes) / 0xFFF000 (aerofgt) -> use safe work RAM
        let ssp: u32 = if desc.shortname == "aerofgt" { 0x00FF_0000 } else { 0x0010_1000 };
        main_rom[0..4].copy_from_slice(&ssp.to_be_bytes());
        main_rom[4..8].copy_from_slice(&0x0000_0400u32.to_be_bytes());
        main_rom[0x64..0x68].copy_from_slice(&0x0000_0404u32.to_be_bytes());
        main_rom[0x400] = 0x60;
        main_rom[0x401] = 0xFE;
        main_rom[0x404] = 0x4E;
        main_rom[0x405] = 0x73;

        let mut aud = vec![0u8; 0x100];
        aud[0] = 0x18;
        aud[1] = 0xFE;

        let zip = build_stored_zip(&[("main.bin", &main_rom), ("aud.bin", &aud)]);
        load_rom_set(desc, &zip, &EmptyRomSource).expect("load synthetic ROM set")
    }

    #[test]
    fn vsystem_catalog_registers_all_52_sets_with_valid_orientations() {
        assert_eq!(VSYSTEM_ROM_SETS.len(), 52);
        let drv_ids: HashSet<&str> = drivers().iter().map(|d| d.driver_id).collect();
        let mut seen = HashSet::new();
        for s in VSYSTEM_ROM_SETS {
            assert!(seen.insert(s.shortname), "duplicate shortname {}", s.shortname);
            assert!(drv_ids.contains(s.driver_id), "unknown driver {}", s.driver_id);
        }
        for s in VSYSTEM_ROM_SETS {
            if let Some(par) = s.parent {
                assert!(seen.contains(par), "orphan clone {} -> {}", s.shortname, par);
            }
        }
        let aerofgt = VSYSTEM_ROM_SETS.iter().find(|s| s.shortname == "aerofgt").unwrap();
        assert_eq!(aerofgt.screen.orientation, Orientation::Rotate270);
        let f1gp = VSYSTEM_ROM_SETS.iter().find(|s| s.shortname == "f1gp").unwrap();
        assert_eq!(f1gp.screen.orientation, Orientation::Rotate90);
        let pspikes = VSYSTEM_ROM_SETS.iter().find(|s| s.shortname == "pspikes").unwrap();
        assert_eq!(pspikes.screen.orientation, Orientation::Horizontal);
    }

    #[test]
    fn vsystem_savestate_roundtrip_is_deterministic() {
        for desc in [&SYNTH_PSPIKES_DESC, &SYNTH_AEROFGT_DESC] {
            let rom = synthetic_rom_set(desc);
            let cfg = DriverConfig::default();
            let mut drv = VSystemBoard::new(&rom, &cfg).expect("construct board");
            let input = FrameInput::default();
            for _ in 0..4 {
                drv.step_frame(&input, true, true);
            }
            let mut saver = StateIo::save();
            drv.state(&mut saver);
            let snap = saver.into_bytes();

            drv.step_frame(&input, true, true);
            let frame_a = drv.video_frame().rgba.to_vec();
            let audio_a = drv.audio_samples().to_vec();

            let mut loader = StateIo::load(snap);
            drv.state(&mut loader);
            assert!(loader.failed().is_none(), "savestate load succeeded for {}", desc.shortname);

            drv.step_frame(&input, true, true);
            assert_eq!(drv.video_frame().rgba, frame_a.as_slice());
            assert_eq!(drv.audio_samples(), audio_a.as_slice());
        }
    }
}
