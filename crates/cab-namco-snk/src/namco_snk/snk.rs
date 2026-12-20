//! SNK Pre-NeoGeo Triple-Z80 arcade board driver (`snk`).
//!
//! Covers all 55 sets (20 parent families + 35 clones) across the SNK pre-NeoGeo
//! triple-Z80 hardware generations:
//! - Early 3-layer boards (`marvins`, `vangrd2`, `madcrash`, `madcrush`) with dual
//!   AY-3-8910 + SNK Wave programmable waveform synthesizer;
//! - Mid-generation boards (`jcross`, `sgladiat`, `hal21`, `aso`, `tnk3`, `athena`,
//!   `fitegolf`, `countryc`) with AY-3-8910, YM3526, dual YM3526, or YM3812;
//! - Hard Flags boards (`ikari`, `victroad`) with 16x16 + 32x32 sprites and dual
//!   YM3526 or YM3526 + Y8950 ADPCM;
//! - High-resolution 400x224 Turbo Front / 4bpp boards (`bermudat`, `worldwar`,
//!   `psychos`, `gwar`, `chopper`, `tdfever`, `tdfever2`, `fsoccer`) with
//!   YM3526/YM3812 + Y8950 ADPCM.
//!
//! Hardware architecture derived from audited MAME `mame0289` sources:
//! - `src/mame/snk/snk.cpp` (`BSD-3-Clause`)
//! - `src/mame/snk/snk.h` (`BSD-3-Clause`)
//! - `src/mame/snk/snk_v.cpp` (`BSD-3-Clause`)
//! - `src/devices/sound/snkwave.cpp` & `src/devices/sound/snkwave.h` (`BSD-3-Clause`)

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{OPL, route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_opl::{OPL_CLOCKS_PER_SAMPLE, Opl};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::rotary::{Facing, NOTCHES, Rotary};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for SNK Pre-NeoGeo hardware.
pub const DRIVER_ID: &str = "snk";

const AUDIO_CPU_HZ: u64 = 4_000_000;
const OPL_CLOCK_HZ: f64 = 4_000_000.0;
const OPL_NATIVE_HZ: f64 = OPL_CLOCK_HZ / (OPL_CLOCKS_PER_SAMPLE as f64);
const AY_CLOCK_HZ: u32 = 2_000_000;
const AY_SAMPLE_HZ: f64 = (AY_CLOCK_HZ as f64) / 32.0; // 4 native /8 steps averaged = 62.5 kHz
const SNKWAVE_CLOCK_HZ: u32 = 8_000_000;
const SNKWAVE_CLOCK_SHIFT: u32 = 8;
const SNKWAVE_NATIVE_HZ: f64 = (SNKWAVE_CLOCK_HZ >> SNKWAVE_CLOCK_SHIFT) as f64; // 31,250 Hz

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MemMapKind {
    Marvins,
    Madcrash,
    Madcrush,
    Jcross,
    Sgladiat,
    Hal21,
    Aso,
    Tnk3,
    Countryc,
    Ikari,
    Bermudat,
    Gwar,
    Gwara,
    Chopper1,
    Tdfever,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SoundKind {
    MarvinsAyWave,
    JcrossAy,
    Hal21Ay,
    Tnk3Ym3526,
    AsoYm3526,
    DualYm3526,
    Ym3812Only,
    Ym3526Y8950,
    Ym3812Y8950,
    Y8950Only,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VideoKind {
    Marvins,
    Jcross,
    Sgladiat,
    Hal21,
    Aso,
    Tnk3,
    Fitegolf2,
    Ikari,
    Gwar,
    Psychos,
    Tdfever,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InputKind {
    Marvins,
    Vangrd2,
    Madcrash,
    Jcross,
    Sgladiat,
    Hal21,
    Aso,
    Alphamis,
    Tnk3,
    Tnk3b,
    Athena,
    Fitegolf,
    Countryc,
    Ikari,
    Ikaria,
    Ikarinc,
    Ikarijpb,
    Victroad,
    Dogosokb,
    Bermudat,
    Worldwar,
    Psychos,
    Gwar,
    Gwarb,
    Chopper,
    Choppera,
    Tdfever,
    Fsoccer,
    Fsoccerb,
}

#[derive(Clone, Copy, Debug)]
struct SnkSpec {
    mem_map: MemMapKind,
    sound: SoundKind,
    video: VideoKind,
    input: InputKind,
    main_hz: u64,
    slices_per_frame: usize,
    aso_sp16_swap: bool,
    rgb444_proms: bool,
    dsw1_default: u8,
    dsw2_default: u8,
}

fn spec_for(shortname: &str) -> SnkSpec {
    match shortname {
        "marvins" => SnkSpec {
            mem_map: MemMapKind::Marvins,
            sound: SoundKind::MarvinsAyWave,
            video: VideoKind::Marvins,
            input: InputKind::Marvins,
            main_hz: 3_360_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: false,
            dsw1_default: 0xC6,
            dsw2_default: 0xA8,
        },
        "vangrd2" => SnkSpec {
            mem_map: MemMapKind::Madcrash,
            sound: SoundKind::MarvinsAyWave,
            video: VideoKind::Marvins,
            input: InputKind::Vangrd2,
            main_hz: 3_360_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: false,
            dsw1_default: 0xBF,
            dsw2_default: 0xEE,
        },
        "madcrash" => SnkSpec {
            mem_map: MemMapKind::Madcrash,
            sound: SoundKind::MarvinsAyWave,
            video: VideoKind::Marvins,
            input: InputKind::Madcrash,
            main_hz: 3_360_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: false,
            dsw1_default: 0xFD,
            dsw2_default: 0xF4,
        },
        "madcrush" => SnkSpec {
            mem_map: MemMapKind::Madcrush,
            sound: SoundKind::MarvinsAyWave,
            video: VideoKind::Marvins,
            input: InputKind::Madcrash,
            main_hz: 3_360_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: false,
            dsw1_default: 0xFD,
            dsw2_default: 0xF4,
        },
        "jcross" | "jcrossa" => SnkSpec {
            mem_map: MemMapKind::Jcross,
            sound: SoundKind::JcrossAy,
            video: VideoKind::Jcross,
            input: InputKind::Jcross,
            main_hz: 3_350_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: false,
            dsw1_default: 0xFD,
            dsw2_default: 0xF7,
        },
        "sgladiat" => SnkSpec {
            mem_map: MemMapKind::Sgladiat,
            sound: SoundKind::JcrossAy,
            video: VideoKind::Sgladiat,
            input: InputKind::Sgladiat,
            main_hz: 3_350_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: false,
            dsw1_default: 0xFD,
            dsw2_default: 0xF7,
        },
        "hal21" | "hal21j" => SnkSpec {
            mem_map: MemMapKind::Hal21,
            sound: SoundKind::Hal21Ay,
            video: VideoKind::Hal21,
            input: InputKind::Hal21,
            main_hz: 3_350_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: false,
            dsw1_default: 0xFF,
            dsw2_default: 0x77,
        },
        "aso" => SnkSpec {
            mem_map: MemMapKind::Aso,
            sound: SoundKind::AsoYm3526,
            video: VideoKind::Aso,
            input: InputKind::Aso,
            main_hz: 3_350_000,
            slices_per_frame: 100,
            aso_sp16_swap: true,
            rgb444_proms: false,
            dsw1_default: 0xFC,
            dsw2_default: 0xF7,
        },
        "alphamis" | "arian" => SnkSpec {
            mem_map: MemMapKind::Aso,
            sound: SoundKind::AsoYm3526,
            video: VideoKind::Aso,
            input: InputKind::Alphamis,
            main_hz: 3_350_000,
            slices_per_frame: 100,
            aso_sp16_swap: true,
            rgb444_proms: false,
            dsw1_default: 0x9C,
            dsw2_default: 0xF7,
        },
        "tnk3" | "tnk3j" => SnkSpec {
            mem_map: MemMapKind::Tnk3,
            sound: SoundKind::Tnk3Ym3526,
            video: VideoKind::Tnk3,
            input: InputKind::Tnk3,
            main_hz: 3_350_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: false,
            dsw1_default: 0xFD,
            dsw2_default: 0x77,
        },
        "tnk3b" => SnkSpec {
            mem_map: MemMapKind::Tnk3,
            sound: SoundKind::Tnk3Ym3526,
            video: VideoKind::Tnk3,
            input: InputKind::Tnk3b,
            main_hz: 3_350_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: false,
            dsw1_default: 0xFD,
            dsw2_default: 0x77,
        },
        "athena" | "athenab" | "sathena" => SnkSpec {
            mem_map: MemMapKind::Tnk3,
            sound: SoundKind::DualYm3526,
            video: VideoKind::Tnk3,
            input: InputKind::Athena,
            main_hz: 3_350_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: false,
            dsw1_default: 0x3D,
            dsw2_default: 0xFB,
        },
        "fitegolf" | "fitegolfu" => SnkSpec {
            mem_map: MemMapKind::Tnk3,
            sound: SoundKind::Ym3812Only,
            video: VideoKind::Tnk3,
            input: InputKind::Fitegolf,
            main_hz: 3_350_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: false,
            dsw1_default: 0x37,
            dsw2_default: 0xFF,
        },
        "fitegolfua" => SnkSpec {
            mem_map: MemMapKind::Tnk3,
            sound: SoundKind::Ym3812Only,
            video: VideoKind::Fitegolf2,
            input: InputKind::Fitegolf,
            main_hz: 3_350_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: false,
            dsw1_default: 0x37,
            dsw2_default: 0xFF,
        },
        "countryc" => SnkSpec {
            mem_map: MemMapKind::Countryc,
            sound: SoundKind::Ym3812Only,
            video: VideoKind::Tnk3,
            input: InputKind::Countryc,
            main_hz: 3_350_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: false,
            dsw1_default: 0xFB,
            dsw2_default: 0xFF,
        },
        "ikari" => SnkSpec {
            mem_map: MemMapKind::Ikari,
            sound: SoundKind::DualYm3526,
            video: VideoKind::Ikari,
            input: InputKind::Ikari,
            main_hz: 3_350_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: true,
            dsw1_default: 0x3F,
            dsw2_default: 0x7B,
        },
        "ikaria" | "ikaria2" => SnkSpec {
            mem_map: MemMapKind::Ikari,
            sound: SoundKind::DualYm3526,
            video: VideoKind::Ikari,
            input: InputKind::Ikaria,
            main_hz: 3_350_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: true,
            dsw1_default: 0x3F,
            dsw2_default: 0x7B,
        },
        "ikarinc" | "ikarijp" => SnkSpec {
            mem_map: MemMapKind::Ikari,
            sound: SoundKind::DualYm3526,
            video: VideoKind::Ikari,
            input: InputKind::Ikarinc,
            main_hz: 3_350_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: true,
            dsw1_default: 0x3F,
            dsw2_default: 0xFB,
        },
        "ikarijpb" | "ikariram" => SnkSpec {
            mem_map: MemMapKind::Ikari,
            sound: SoundKind::DualYm3526,
            video: VideoKind::Ikari,
            input: InputKind::Ikarijpb,
            main_hz: 3_350_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: true,
            dsw1_default: 0x3F,
            dsw2_default: 0xFB,
        },
        "victroad" | "dogosoke" => SnkSpec {
            mem_map: MemMapKind::Ikari,
            sound: SoundKind::Ym3526Y8950,
            video: VideoKind::Ikari,
            input: InputKind::Victroad,
            main_hz: 3_350_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: true,
            dsw1_default: 0x3F,
            dsw2_default: 0xBB,
        },
        "dogosokb" => SnkSpec {
            mem_map: MemMapKind::Ikari,
            sound: SoundKind::Ym3526Y8950,
            video: VideoKind::Ikari,
            input: InputKind::Dogosokb,
            main_hz: 3_350_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: true,
            dsw1_default: 0x3F,
            dsw2_default: 0xBB,
        },
        "bermudat" | "bermudatj" => SnkSpec {
            mem_map: MemMapKind::Bermudat,
            sound: SoundKind::Ym3526Y8950,
            video: VideoKind::Gwar,
            input: InputKind::Bermudat,
            main_hz: 4_000_000,
            slices_per_frame: 200,
            aso_sp16_swap: false,
            rgb444_proms: true,
            dsw1_default: 0x3F,
            dsw2_default: 0xBB,
        },
        "worldwar" | "bermudata" => SnkSpec {
            mem_map: MemMapKind::Bermudat,
            sound: SoundKind::Ym3526Y8950,
            video: VideoKind::Gwar,
            input: InputKind::Worldwar,
            main_hz: 4_000_000,
            slices_per_frame: 200,
            aso_sp16_swap: false,
            rgb444_proms: true,
            dsw1_default: 0x3E,
            dsw2_default: 0xFB,
        },
        "psychos" | "psychosj" => SnkSpec {
            mem_map: MemMapKind::Bermudat,
            sound: SoundKind::Ym3526Y8950,
            video: VideoKind::Psychos,
            input: InputKind::Psychos,
            main_hz: 4_000_000,
            slices_per_frame: 200,
            aso_sp16_swap: false,
            rgb444_proms: true,
            dsw1_default: 0x3B,
            dsw2_default: 0xBF,
        },
        "gwar" | "gwarj" => SnkSpec {
            mem_map: MemMapKind::Gwar,
            sound: SoundKind::Ym3526Y8950,
            video: VideoKind::Gwar,
            input: InputKind::Gwar,
            main_hz: 4_000_000,
            slices_per_frame: 200,
            aso_sp16_swap: false,
            rgb444_proms: true,
            dsw1_default: 0x3B,
            dsw2_default: 0xFB,
        },
        "gwara" | "gwarab" => SnkSpec {
            mem_map: MemMapKind::Gwara,
            sound: SoundKind::Ym3526Y8950,
            video: VideoKind::Gwar,
            input: InputKind::Gwar,
            main_hz: 4_000_000,
            slices_per_frame: 200,
            aso_sp16_swap: false,
            rgb444_proms: true,
            dsw1_default: 0x3B,
            dsw2_default: 0xFB,
        },
        "gwarb" => SnkSpec {
            mem_map: MemMapKind::Gwar,
            sound: SoundKind::Ym3526Y8950,
            video: VideoKind::Gwar,
            input: InputKind::Gwarb,
            main_hz: 4_000_000,
            slices_per_frame: 200,
            aso_sp16_swap: false,
            rgb444_proms: true,
            dsw1_default: 0x3B,
            dsw2_default: 0xFB,
        },
        "chopper" => SnkSpec {
            mem_map: MemMapKind::Gwar,
            sound: SoundKind::Ym3812Y8950,
            video: VideoKind::Gwar,
            input: InputKind::Choppera,
            main_hz: 4_000_000,
            slices_per_frame: 200,
            aso_sp16_swap: false,
            rgb444_proms: true,
            dsw1_default: 0x3B,
            dsw2_default: 0xFF,
        },
        "choppera" | "chopperb" | "legofair" => SnkSpec {
            mem_map: MemMapKind::Chopper1,
            sound: SoundKind::Ym3812Y8950,
            video: VideoKind::Gwar,
            input: InputKind::Chopper,
            main_hz: 4_000_000,
            slices_per_frame: 200,
            aso_sp16_swap: false,
            rgb444_proms: true,
            dsw1_default: 0x3B,
            dsw2_default: 0xFF,
        },
        "tdfever" | "tdfeverj" => SnkSpec {
            mem_map: MemMapKind::Tdfever,
            sound: SoundKind::Ym3526Y8950,
            video: VideoKind::Tdfever,
            input: InputKind::Tdfever,
            main_hz: 4_000_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: true,
            dsw1_default: 0x33,
            dsw2_default: 0xFB,
        },
        "tdfever2" | "tdfever2b" => SnkSpec {
            mem_map: MemMapKind::Tdfever,
            sound: SoundKind::Y8950Only,
            video: VideoKind::Tdfever,
            input: InputKind::Tdfever,
            main_hz: 4_000_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: true,
            dsw1_default: 0x33,
            dsw2_default: 0xFB,
        },
        "fsoccer" | "fsoccerj" => SnkSpec {
            mem_map: MemMapKind::Tdfever,
            sound: SoundKind::Y8950Only,
            video: VideoKind::Tdfever,
            input: InputKind::Fsoccer,
            main_hz: 4_000_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: true,
            dsw1_default: 0x37,
            dsw2_default: 0xFF,
        },
        "fsoccerb" | "fsoccerba" => SnkSpec {
            mem_map: MemMapKind::Tdfever,
            sound: SoundKind::Y8950Only,
            video: VideoKind::Tdfever,
            input: InputKind::Fsoccerb,
            main_hz: 4_000_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: true,
            dsw1_default: 0x37,
            dsw2_default: 0xFF,
        },
        _ => SnkSpec {
            mem_map: MemMapKind::Tnk3,
            sound: SoundKind::Tnk3Ym3526,
            video: VideoKind::Tnk3,
            input: InputKind::Tnk3,
            main_hz: 3_350_000,
            slices_per_frame: 100,
            aso_sp16_swap: false,
            rgb444_proms: false,
            dsw1_default: 0xFD,
            dsw2_default: 0x77,
        },
    }
}

/// Where a game with rotary joysticks keeps the way each player faces (CPU addresses). Every set of a
/// game has it in the same place; the bootlegs for a plain joystick are not here.
fn facing_of(shortname: &str) -> Option<Facing> {
    match shortname {
        "tnk3" | "tnk3j" => Some(Facing::new([0xFD47, 0xFD8D], 1)),
        "ikari" | "ikaria" | "ikaria2" | "ikarinc" | "ikarijp" | "victroad" | "dogosoke" => {
            Some(Facing::new([0xFDB6, 0xFE06], 1))
        }
        "gwar" | "gwarj" | "gwara" | "gwarab" => Some(Facing::new([0xE3D3, 0xE437], 1)),
        "bermudat" | "bermudatj" => Some(Facing::new([0xF408, 0xF4A8], 0)),
        "worldwar" | "bermudata" => Some(Facing::new([0xF408, 0xF448], 1)),
        _ => None,
    }
}

/// SNK Wave programmable single-voice waveform synthesizer (used on `marvins`,
/// `vangrd2`, `madcrash`). Ported from MAME `src/devices/sound/snkwave.cpp`
/// (`BSD-3-Clause`).
#[derive(Clone, Debug)]
struct SnkWave {
    frequency: u32,
    counter: u32,
    waveform_position: usize,
    waveform: [i16; 16],
}

impl SnkWave {
    const fn new() -> Self {
        Self { frequency: 0, counter: 0, waveform_position: 0, waveform: [0; 16] }
    }

    fn reset(&mut self) {
        self.frequency = 0;
        self.counter = 0;
        self.waveform_position = 0;
        self.waveform = [0; 16];
    }

    fn write(&mut self, offset: u16, data: u8) {
        if offset == 0 {
            self.frequency = (self.frequency & 0x03F) | ((u32::from(data) & 0xFC) << 4);
        } else if offset == 1 {
            self.frequency = (self.frequency & 0xFC0) | (u32::from(data) & 0x3F);
        } else if offset <= 5 {
            let idx = (offset - 2) as usize;
            let shift = 12 - SNKWAVE_CLOCK_SHIFT;
            let hi = (i16::from((data & 0x70) >> 4)) << shift;
            let lo = (i16::from(data & 0x07)) << shift;
            self.waveform[idx * 2] = hi;
            self.waveform[idx * 2 + 1] = lo;
            self.waveform[16 - 2 - idx * 2] = !lo;
            self.waveform[16 - 1 - idx * 2] = !hi;
        }
    }

    fn step_sample(&mut self) -> i16 {
        if self.frequency == 0xFFF {
            return 0;
        }
        let mut loops = 1i32 << SNKWAVE_CLOCK_SHIFT;
        let mut out = 0i32;
        while loops > 0 {
            let steps = (0x1000i32 - (self.counter as i32)).max(1);
            if steps <= loops {
                out += i32::from(self.waveform[self.waveform_position]) * steps;
                self.counter = self.frequency;
                self.waveform_position = (self.waveform_position + 1) & 0x0F;
                loops -= steps;
            } else {
                out += i32::from(self.waveform[self.waveform_position]) * loops;
                self.counter = self.counter.saturating_add(loops as u32) & 0x0FFF;
                loops = 0;
            }
        }
        out.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
    }
}

impl Stateful for SnkWave {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SNKW", 1, |io, _| {
            self.frequency.state(io);
            self.counter.state(io);
            let mut pos = self.waveform_position as u8;
            pos.state(io);
            if io.loading() {
                self.waveform_position = usize::from(pos & 0x0F);
                self.frequency &= 0x0FFF;
                self.counter &= 0x0FFF;
            }
            self.waveform.state(io);
        });
    }
}

/// Pre-decoded planar/packed tile bank (`pixels[tile * w * h + y * w + x]`).
#[derive(Clone)]
struct GfxBank {
    width: usize,
    height: usize,
    count: usize,
    pixels: Vec<u8>,
}

impl GfxBank {
    fn empty(width: usize, height: usize) -> Self {
        Self { width, height, count: 0, pixels: Vec::new() }
    }

    fn decode_packed_lsb(data: &[u8], width: usize, height: usize) -> Self {
        let bytes_per_row = width / 2;
        let bytes_per_tile = bytes_per_row * height;
        let count = data.len().checked_div(bytes_per_tile).unwrap_or(0);
        let mut pixels = vec![0u8; count * width * height];
        for t in 0..count {
            let src = &data[t * bytes_per_tile..(t + 1) * bytes_per_tile];
            let dst = &mut pixels[t * width * height..(t + 1) * width * height];
            for y in 0..height {
                for bx in 0..bytes_per_row {
                    let b = src[y * bytes_per_row + bx];
                    dst[y * width + bx * 2] = b & 0x0F;
                    dst[y * width + bx * 2 + 1] = b >> 4;
                }
            }
        }
        Self { width, height, count, pixels }
    }

    fn decode_sprites_3bpp(data: &[u8], size: usize) -> Self {
        let plane_len = data.len() / 3;
        let bytes_per_row = size / 8;
        let bytes_per_tile = bytes_per_row * size;
        let count = plane_len.checked_div(bytes_per_tile).unwrap_or(0);
        let mut pixels = vec![0u8; count * size * size];
        let p0 = &data[..plane_len];
        let p1 = &data[plane_len..plane_len * 2];
        let p2 = &data[plane_len * 2..plane_len * 3];
        for t in 0..count {
            let base = t * bytes_per_tile;
            let dst = &mut pixels[t * size * size..(t + 1) * size * size];
            for y in 0..size {
                for bx in 0..bytes_per_row {
                    let b0 = p0[base + y * bytes_per_row + bx];
                    let b1 = p1[base + y * bytes_per_row + bx];
                    let b2 = p2[base + y * bytes_per_row + bx];
                    // MAME STEP8(8*bx+7, -1): pixel 0 = bit 0 (LSB), pixel 7 = bit 7 (MSB).
                    for bit in 0..8 {
                        let c0 = (b0 >> bit) & 1;
                        let c1 = (b1 >> bit) & 1;
                        let c2 = (b2 >> bit) & 1;
                        dst[y * size + bx * 8 + bit] = (c2 << 2) | (c1 << 1) | c0;
                    }
                }
            }
        }
        Self { width: size, height: size, count, pixels }
    }

    fn decode_sprites_4bpp(data: &[u8], size: usize) -> Self {
        let plane_len = data.len() / 4;
        let bytes_per_row = size / 8;
        let bytes_per_tile = bytes_per_row * size;
        let count = plane_len.checked_div(bytes_per_tile).unwrap_or(0);
        let mut pixels = vec![0u8; count * size * size];
        let p0 = &data[..plane_len];
        let p1 = &data[plane_len..plane_len * 2];
        let p2 = &data[plane_len * 2..plane_len * 3];
        let p3 = &data[plane_len * 3..plane_len * 4];
        for t in 0..count {
            let base = t * bytes_per_tile;
            let dst = &mut pixels[t * size * size..(t + 1) * size * size];
            for y in 0..size {
                for bx in 0..bytes_per_row {
                    // MAME STEP8(8*(bytes_per_row-1-bx), 1): reversed byte order, MSB first.
                    let src_bx = bytes_per_row - 1 - bx;
                    let b0 = p0[base + y * bytes_per_row + src_bx];
                    let b1 = p1[base + y * bytes_per_row + src_bx];
                    let b2 = p2[base + y * bytes_per_row + src_bx];
                    let b3 = p3[base + y * bytes_per_row + src_bx];
                    for bit in 0..8 {
                        let shift = 7 - bit;
                        let c0 = (b0 >> shift) & 1;
                        let c1 = (b1 >> shift) & 1;
                        let c2 = (b2 >> shift) & 1;
                        let c3 = (b3 >> shift) & 1;
                        dst[y * size + bx * 8 + bit] = (c3 << 3) | (c2 << 2) | (c1 << 1) | c0;
                    }
                }
            }
        }
        Self { width: size, height: size, count, pixels }
    }

    #[inline]
    fn tile_pixels(&self, code: usize) -> Option<&[u8]> {
        if self.count == 0 {
            return None;
        }
        let idx = code % self.count;
        let stride = self.width * self.height;
        Some(&self.pixels[idx * stride..(idx + 1) * stride])
    }
}

fn build_palette(proms: &[u8], rgb444: bool) -> [[u8; 4]; 0x400] {
    let mut pal = [[0, 0, 0, 0xFF]; 0x400];
    if proms.len() < 0xC00 {
        return pal;
    }
    if rgb444 {
        for i in 0..0x400 {
            let r4 = proms[i] & 0x0F;
            let g4 = proms[i + 0x400] & 0x0F;
            let b4 = proms[i + 0x800] & 0x0F;
            pal[i] = [(r4 << 4) | r4, (g4 << 4) | g4, (b4 << 4) | b4, 0xFF];
        }
    } else {
        for i in 0..0x400 {
            let p0 = proms[i];
            let p1 = proms[i + 0x400];
            let p2 = proms[i + 0x800];
            let r = 0x0E * ((p2 >> 3) & 1)
                + 0x1F * ((p0 >> 1) & 1)
                + 0x43 * ((p0 >> 2) & 1)
                + 0x8F * ((p0 >> 3) & 1);
            let g = 0x0E * ((p2 >> 2) & 1)
                + 0x1F * ((p1 >> 2) & 1)
                + 0x43 * ((p1 >> 3) & 1)
                + 0x8F * (p0 & 1);
            let b =
                0x0E * (p2 & 1) + 0x1F * ((p2 >> 1) & 1) + 0x43 * (p1 & 1) + 0x8F * ((p1 >> 1) & 1);
            pal[i] = [r, g, b, 0xFF];
        }
    }
    pal
}

/// Shared hardware state accessed by Main, Sub, and Audio Z80 buses.
struct SnkHw {
    spec: SnkSpec,
    config: DriverConfig,
    input: FrameInput,

    // Immutable ROM regions.
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    adpcm_rom: Vec<u8>,

    // Shared & local RAM.
    spriteram: Vec<u8>,
    bg_videoram: Vec<u8>,
    fg_videoram: Vec<u8>,
    tx_videoram: Vec<u8>,
    sharedram: Vec<u8>,
    sharedram2: Vec<u8>,
    extra_ram: Vec<u8>,
    audio_ram: Vec<u8>,

    // Interrupt & latch lines.
    main_irq_pending: bool,
    sub_irq_pending: bool,
    main_nmi_line: bool,
    main_nmi_edge: bool,
    sub_nmi_line: bool,
    sub_nmi_edge: bool,

    audio_irq_line: bool,
    audio_irq_hold: bool,
    audio_nmi_line: bool,
    audio_nmi_edge: bool,

    soundlatch: u8,
    soundlatch_pending: bool,
    sound_status: u8,
    prev_ym1_irq: bool,
    prev_ym2_irq: bool,

    // Sound chips.
    ay1: Ym2149,
    ay2: Ym2149,
    ay1_addr: u8,
    ay2_addr: u8,
    snkwave: SnkWave,
    ym1: Option<Opl>,
    ym2: Option<Opl>,

    // Video registers.
    flip_screen: bool,
    bg_scrollx: i32,
    bg_scrolly: i32,
    fg_scrollx: i32,
    fg_scrolly: i32,
    sp16_scrollx: i32,
    sp16_scrolly: i32,
    sp32_scrollx: i32,
    sp32_scrolly: i32,
    sprite_split_point: u8,
    tx_tile_offset: usize,
    bg_tile_offset: usize,
    tx_pal_offset: u16,
    fg_pal_offset: u16,
    bg_pal_offset: u16,

    // Hard Flags (`ikari`/`victroad`) and Turbo Front (`bermudat`) bounds checkers.
    hf_posx: i32,
    hf_posy: i32,
    tc16_posx: i32,
    tc16_posy: i32,
    tc32_posx: i32,
    tc32_posy: i32,

    // Input controllers (rotary sticks, dials, trackball, gwar protection).
    rotary: [Rotary; 2],
    /// Where the game keeps the way each player faces, as CPU addresses.
    facing: Option<Facing>,
    gwar_last_val: [u8; 2],
    gwar_cp_count: [u8; 2],
    dial_pos: [u8; 4],
    countryc_tb_sel: u8,
    tb_x: [i32; 2],
    tb_y: [i32; 2],
}

impl SnkHw {
    fn reset(&mut self) {
        self.spriteram.fill(0);
        self.bg_videoram.fill(0);
        self.fg_videoram.fill(0);
        self.tx_videoram.fill(0);
        self.sharedram.fill(0);
        self.sharedram2.fill(0);
        self.extra_ram.fill(0);
        self.audio_ram.fill(0);

        self.main_irq_pending = false;
        self.sub_irq_pending = false;
        self.main_nmi_line = false;
        self.main_nmi_edge = false;
        self.sub_nmi_line = false;
        self.sub_nmi_edge = false;
        self.audio_irq_line = false;
        self.audio_irq_hold = false;
        self.audio_nmi_line = false;
        self.audio_nmi_edge = false;

        self.soundlatch = 0;
        self.soundlatch_pending = false;
        self.sound_status = 0;
        self.prev_ym1_irq = false;
        self.prev_ym2_irq = false;

        self.ay1 = Ym2149::ay38910();
        self.ay2 = Ym2149::ay38910();
        self.ay1_addr = 0;
        self.ay2_addr = 0;
        self.snkwave.reset();
        if let Some(ref mut ym) = self.ym1 {
            ym.reset();
        }
        if let Some(ref mut ym) = self.ym2 {
            ym.reset();
        }

        self.flip_screen = false;
        self.bg_scrollx = 0;
        self.bg_scrolly = 0;
        self.fg_scrollx = 0;
        self.fg_scrolly = 0;
        self.sp16_scrollx = 0;
        self.sp16_scrolly = 0;
        self.sp32_scrollx = 0;
        self.sp32_scrolly = 0;
        self.sprite_split_point = 0;
        self.tx_tile_offset = 0;
        self.bg_tile_offset = 0;
        self.tx_pal_offset = 0;
        self.fg_pal_offset = 0;
        self.bg_pal_offset = 0;

        self.hf_posx = 0;
        self.hf_posy = 0;
        self.tc16_posx = 0;
        self.tc16_posy = 0;
        self.tc32_posx = 0;
        self.tc32_posy = 0;

        self.rotary = [Rotary::default(); 2];
        self.gwar_last_val = [0; 2];
        self.gwar_cp_count = [0; 2];
        self.dial_pos = [0; 4];
        self.countryc_tb_sel = 0;
        self.tb_x = [0; 2];
        self.tb_y = [0; 2];
    }

    #[inline]
    fn set_main_nmi(&mut self, asserted: bool) {
        if asserted && !self.main_nmi_line {
            self.main_nmi_edge = true;
        }
        self.main_nmi_line = asserted;
    }

    #[inline]
    fn set_sub_nmi(&mut self, asserted: bool) {
        if asserted && !self.sub_nmi_line {
            self.sub_nmi_edge = true;
        }
        self.sub_nmi_line = asserted;
    }

    #[inline]
    fn set_audio_nmi(&mut self, asserted: bool) {
        if asserted && !self.audio_nmi_line {
            self.audio_nmi_edge = true;
        }
        self.audio_nmi_line = asserted;
    }

    #[inline]
    fn refresh_opl_audio_irq(&mut self) {
        self.audio_irq_line = (self.sound_status & 0x0B) != 0;
    }

    fn poll_opl_irqs(&mut self) {
        if let Some(ref ym1) = self.ym1 {
            let cur = ym1.irq();
            if cur && !self.prev_ym1_irq {
                self.sound_status |= 1;
                self.refresh_opl_audio_irq();
            }
            self.prev_ym1_irq = cur;
        }
        if let Some(ref ym2) = self.ym2 {
            let cur = ym2.irq();
            if cur && !self.prev_ym2_irq {
                self.sound_status |= 2;
                self.refresh_opl_audio_irq();
            }
            self.prev_ym2_irq = cur;
        }
    }

    fn marvins_soundlatch_w(&mut self, data: u8) {
        self.soundlatch = data;
        self.soundlatch_pending = true;
        self.audio_irq_hold = true;
    }

    fn sgladiat_soundlatch_w(&mut self, data: u8) {
        self.soundlatch = data;
        self.sound_status |= 8 | 4;
        self.set_audio_nmi((self.sound_status & 8) != 0);
    }

    fn sgladiat_soundlatch_r(&mut self) -> u8 {
        self.sound_status &= !4;
        self.soundlatch
    }

    fn sgladiat_sound_nmi_ack_r(&mut self) -> u8 {
        self.sound_status &= !8;
        self.set_audio_nmi(false);
        0xFF
    }

    fn opl_soundlatch_w(&mut self, data: u8) {
        self.soundlatch = data;
        self.sound_status |= 8 | 4;
        self.refresh_opl_audio_irq();
    }

    fn sound_status_w(&mut self, data: u8) {
        if (data & 0x10) == 0 {
            self.sound_status &= !1;
        }
        if (data & 0x20) == 0 {
            self.sound_status &= !2;
        }
        if (data & 0x40) == 0 {
            self.sound_status &= !4;
        }
        if (data & 0x80) == 0 {
            self.sound_status &= !8;
        }
        self.refresh_opl_audio_irq();
    }

    /// Updates modern-gamepad rotary sticks, dials, and trackball once per frame.
    fn update_analog_controls(&mut self) {
        for p in 0..2 {
            let facing = self.player_facing(p);
            self.rotary[p].turn(&self.input, p, [ArcadePad::BTN5, ArcadePad::BTN6], 8, facing);
        }

        // 7-bit spinner dials for `tdfever` / `fsoccer` (P1..P4).
        for p in 0..4 {
            let pad = self.input.pads[p];
            let mut delta: i32 = 0;
            if pad.has(ArcadePad::BTN5) {
                delta -= 4;
            }
            if pad.has(ArcadePad::BTN6) {
                delta += 4;
            }
            let rx = i32::from(self.input.axes[p][2]);
            if rx.abs() > 4000 {
                delta += rx / 4096;
            }
            self.dial_pos[p] = (i32::from(self.dial_pos[p]).wrapping_add(delta) & 0x7F) as u8;
        }

        // Trackball for `countryc` (Pointer + Left/Right Stick + D-pad).
        if self.spec.input == InputKind::Countryc {
            let sens = f32::from(self.config.analog_sensitivity_pct.clamp(25, 300)) / 100.0;
            for p in 0..2 {
                let mut dx = 0i32;
                let mut dy = 0i32;
                if p == 0 && (self.input.pointer.dx != 0.0 || self.input.pointer.dy != 0.0) {
                    dx += (self.input.pointer.dx * 120.0 * sens).round() as i32;
                    dy += (self.input.pointer.dy * 120.0 * sens).round() as i32;
                }
                let pad = self.input.pads[p];
                if pad.has(ArcadePad::LEFT) {
                    dx -= 4;
                }
                if pad.has(ArcadePad::RIGHT) {
                    dx += 4;
                }
                if pad.has(ArcadePad::UP) {
                    dy -= 4;
                }
                if pad.has(ArcadePad::DOWN) {
                    dy += 4;
                }
                let lx = i32::from(self.input.axes[p][0]);
                let ly = i32::from(self.input.axes[p][1]);
                let rx = i32::from(self.input.axes[p][2]);
                let ry = i32::from(self.input.axes[p][3]);
                if lx.abs() > 4000 {
                    dx += lx / 4096;
                }
                if ly.abs() > 4000 {
                    dy -= ly / 4096;
                }
                if rx.abs() > 4000 {
                    dx += rx / 4096;
                }
                if ry.abs() > 4000 {
                    dy -= ry / 4096;
                }
                // MAME TRACKBALL_X has PORT_REVERSE.
                self.tb_x[p] = self.tb_x[p].wrapping_sub(dx) & 0x7F;
                self.tb_y[p] = self.tb_y[p].wrapping_add(dy) & 0x7F;
            }
        }
    }

    /// The way faced by the player whom the joystick of player `p` moves, as the game keeps it. In TNK III they
    /// take turns, on one joystick where the cabinet is upright: bit 4 of $FC58 says whose turn it is.
    fn player_facing(&self, p: usize) -> Option<u8> {
        let facing = self.facing?;
        let player = match self.spec.input {
            InputKind::Tnk3 => usize::from(self.work_ram_at(0xFC58) >> 4 & 1),
            _ => p,
        };
        facing.read(self.work_ram_at(facing.at[player]))
    }

    /// A byte of work RAM by its address in the maps of the games in [`facing_of`].
    fn work_ram_at(&self, addr: usize) -> u8 {
        if addr >= 0xF800 { self.tx_videoram[addr - 0xF800] } else { self.spriteram[addr - 0xE000] }
    }

    fn read_gwar_rotary(&mut self, p: usize) -> u8 {
        let mut value = self.rotary[p].anticlockwise();
        let last = self.gwar_last_val[p];
        if (last == 0x5 && value == 0x6) || (last == 0x6 && value == 0x5) {
            if self.gwar_cp_count[p] == 0 {
                value = 0x0F;
            }
            self.gwar_cp_count[p] = (self.gwar_cp_count[p] + 1) & 0x07;
        }
        self.gwar_last_val[p] = value;
        value
    }

    #[inline]
    fn pad_udlr_low(&self, p: usize) -> u8 {
        let pad = self.input.pads[p];
        let mut v = 0x0F;
        let lx = self.input.axes[p][0];
        let ly = self.input.axes[p][1];
        if pad.has(ArcadePad::UP) || ly > 12_000 {
            v &= !0x01;
        }
        if pad.has(ArcadePad::DOWN) || ly < -12_000 {
            v &= !0x02;
        }
        if pad.has(ArcadePad::LEFT) || lx < -12_000 {
            v &= !0x04;
        }
        if pad.has(ArcadePad::RIGHT) || lx > 12_000 {
            v &= !0x08;
        }
        v
    }

    #[inline]
    fn pad_udlr_hack(&self, p: usize) -> u8 {
        // Bootleg joystick hack (`tnk3b`, `ikarijpb`, `ikariram`):
        // lower nibble active-low U/D/L/R, upper nibble active-high R/U/D/L.
        let low = self.pad_udlr_low(p);
        let mut hi = 0x00u8;
        if (low & 0x01) == 0 {
            hi |= 0x20;
        }
        if (low & 0x02) == 0 {
            hi |= 0x40;
        }
        if (low & 0x04) == 0 {
            hi |= 0x80;
        }
        if (low & 0x08) == 0 {
            hi |= 0x10;
        }
        low | hi
    }

    fn sound_busy_bit(&self) -> bool {
        (self.sound_status & 4) != 0
    }

    fn read_dsw1(&self) -> u8 {
        let mut v = if self.input.dip_a != 0 {
            self.input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            self.spec.dsw1_default
        };
        if self.config.free_play {
            match self.spec.input {
                InputKind::Marvins => v &= !0x40,
                InputKind::Madcrash
                | InputKind::Jcross
                | InputKind::Sgladiat
                | InputKind::Hal21
                | InputKind::Tnk3
                | InputKind::Tnk3b => v &= !0x38,
                _ => {}
            }
        }
        if self.input.service_active && self.spec.input == InputKind::Psychos {
            v &= !0x01;
        }
        v
    }

    fn read_dsw2(&self) -> u8 {
        let mut v = if self.input.dip_b != 0 {
            self.input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            self.spec.dsw2_default
        };
        if self.config.free_play && self.spec.input == InputKind::Vangrd2 {
            v &= !0x40;
        }
        if self.input.service_active
            && matches!(
                self.spec.input,
                InputKind::Fitegolf
                    | InputKind::Countryc
                    | InputKind::Fsoccer
                    | InputKind::Fsoccerb
            )
        {
            v &= !0x80;
        }
        v
    }

    fn read_port(&mut self, port_idx: u8) -> u8 {
        let p0 = self.input.pads[0];
        let p1 = self.input.pads[1];
        let svc_active = self.input.service_active || p0.has(ArcadePad::TEST);

        match self.spec.input {
            InputKind::Marvins => match port_idx {
                0 => {
                    let mut v = 0xBF;
                    if p0.has(ArcadePad::COIN) {
                        v &= !0x01;
                    }
                    if p1.has(ArcadePad::COIN) {
                        v &= !0x02;
                    }
                    if p0.has(ArcadePad::SERVICE) {
                        v &= !0x04;
                    }
                    if p0.has(ArcadePad::START) {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x10;
                    }
                    if self.soundlatch_pending {
                        v |= 0x40;
                    }
                    v
                }
                1 => {
                    let mut v = 0xF0 | self.pad_udlr_low(0);
                    if p0.has(ArcadePad::BTN1) {
                        v &= !0x10;
                    }
                    v
                }
                2 => {
                    let mut v = 0xF0 | self.pad_udlr_low(1);
                    if p1.has(ArcadePad::BTN1) {
                        v &= !0x10;
                    }
                    v
                }
                _ => 0xFF,
            },
            InputKind::Vangrd2 => match port_idx {
                0 => {
                    let mut v = 0xDF;
                    if p0.has(ArcadePad::COIN) || p1.has(ArcadePad::COIN) {
                        v &= !0x01;
                    }
                    if p0.has(ArcadePad::START) {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x10;
                    }
                    if self.soundlatch_pending {
                        v |= 0x20;
                    }
                    v
                }
                1 => {
                    let mut v = 0xF0 | self.pad_udlr_low(0);
                    if p0.has(ArcadePad::BTN2) {
                        v &= !0x10;
                    }
                    if p0.has(ArcadePad::BTN1) {
                        v &= !0x20;
                    }
                    v
                }
                2 => {
                    let mut v = 0xF0 | self.pad_udlr_low(1);
                    if p1.has(ArcadePad::BTN2) {
                        v &= !0x10;
                    }
                    if p1.has(ArcadePad::BTN1) {
                        v &= !0x20;
                    }
                    v
                }
                _ => 0xFF,
            },
            InputKind::Madcrash => match port_idx {
                0 => {
                    let mut v = 0x9F;
                    if p0.has(ArcadePad::COIN) {
                        v &= !0x01;
                    }
                    if p1.has(ArcadePad::COIN) {
                        v &= !0x02;
                    }
                    if p0.has(ArcadePad::SERVICE) {
                        v &= !0x04;
                    }
                    if p0.has(ArcadePad::START) {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x10;
                    }
                    if self.soundlatch_pending {
                        v |= 0x60;
                    }
                    if svc_active {
                        v &= !0x80;
                    }
                    v
                }
                1 => {
                    let mut v = 0xF0 | self.pad_udlr_low(0);
                    if p0.has(ArcadePad::BTN2) {
                        v &= !0x10;
                    }
                    if p0.has(ArcadePad::BTN1) {
                        v &= !0x20;
                    }
                    v
                }
                2 => {
                    let mut v = 0xF0 | self.pad_udlr_low(1);
                    if p1.has(ArcadePad::BTN2) {
                        v &= !0x10;
                    }
                    if p1.has(ArcadePad::BTN1) {
                        v &= !0x20;
                    }
                    v
                }
                _ => 0xFF,
            },
            InputKind::Jcross | InputKind::Sgladiat => match port_idx {
                0 => {
                    let mut v = 0xDF;
                    if p0.has(ArcadePad::COIN) || p1.has(ArcadePad::COIN) {
                        v &= !0x01;
                    }
                    if self.spec.input == InputKind::Sgladiat && p0.has(ArcadePad::SERVICE) {
                        v &= !0x04;
                    }
                    if p0.has(ArcadePad::START) {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x10;
                    }
                    if self.sound_busy_bit() {
                        v |= 0x20;
                    }
                    if self.spec.input == InputKind::Sgladiat && svc_active {
                        v &= !0x80;
                    }
                    v
                }
                1 => {
                    let mut v = 0xF0 | self.pad_udlr_low(0);
                    if p0.has(ArcadePad::BTN2) {
                        v &= !0x10;
                    }
                    if p0.has(ArcadePad::BTN1) {
                        v &= !0x20;
                    }
                    v
                }
                2 => {
                    let mut v = 0xF0 | self.pad_udlr_low(1);
                    if p1.has(ArcadePad::BTN2) {
                        v &= !0x10;
                    }
                    if p1.has(ArcadePad::BTN1) {
                        v &= !0x20;
                    }
                    v
                }
                _ => 0xFF,
            },
            InputKind::Hal21 => match port_idx {
                0 => {
                    let mut v = 0xDF;
                    if p0.has(ArcadePad::COIN) || p1.has(ArcadePad::COIN) {
                        v &= !0x01;
                    }
                    if p0.has(ArcadePad::SERVICE) {
                        v &= !0x04;
                    }
                    if p0.has(ArcadePad::START) {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x10;
                    }
                    if self.sound_busy_bit() {
                        v |= 0x20;
                    }
                    v
                }
                1 => {
                    let mut v = 0xF0 | self.pad_udlr_low(0);
                    if p0.has(ArcadePad::BTN1) {
                        v &= !0x10;
                    }
                    if p0.has(ArcadePad::BTN2) {
                        v &= !0x20;
                    }
                    v
                }
                2 => {
                    let mut v = 0xF0 | self.pad_udlr_low(1);
                    if p1.has(ArcadePad::BTN1) {
                        v &= !0x10;
                    }
                    if p1.has(ArcadePad::BTN2) {
                        v &= !0x20;
                    }
                    v
                }
                _ => 0xFF,
            },
            InputKind::Aso | InputKind::Alphamis => match port_idx {
                0 => {
                    let mut v = 0xDF;
                    if p0.has(ArcadePad::COIN) {
                        v &= !0x01;
                    }
                    if self.spec.input == InputKind::Alphamis && p1.has(ArcadePad::COIN) {
                        v &= !0x02;
                    }
                    if p0.has(ArcadePad::SERVICE) {
                        v &= !0x04;
                    }
                    if p0.has(ArcadePad::START) {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x10;
                    }
                    if self.sound_busy_bit() {
                        v |= 0x20;
                    }
                    v
                }
                1 => {
                    let mut v = 0xF0 | self.pad_udlr_low(0);
                    if p0.has(ArcadePad::BTN3) {
                        v &= !0x10;
                    }
                    if p0.has(ArcadePad::BTN1) {
                        v &= !0x20;
                    }
                    if p0.has(ArcadePad::BTN2) {
                        v &= !0x40;
                    }
                    v
                }
                2 => {
                    let mut v = 0xF0 | self.pad_udlr_low(1);
                    if p1.has(ArcadePad::BTN3) {
                        v &= !0x10;
                    }
                    if p1.has(ArcadePad::BTN1) {
                        v &= !0x20;
                    }
                    if p1.has(ArcadePad::BTN2) {
                        v &= !0x40;
                    }
                    v
                }
                _ => 0xFF,
            },
            InputKind::Tnk3 | InputKind::Tnk3b => match port_idx {
                0 => {
                    let mut v = 0xDF;
                    if p0.has(ArcadePad::COIN) || p1.has(ArcadePad::COIN) {
                        v &= !0x01;
                    }
                    if p0.has(ArcadePad::SERVICE) {
                        v &= !0x04;
                    }
                    if p0.has(ArcadePad::START) {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x10;
                    }
                    if self.sound_busy_bit() {
                        v |= 0x20;
                    }
                    v
                }
                1 => {
                    if self.spec.input == InputKind::Tnk3b {
                        self.pad_udlr_hack(0)
                    } else {
                        self.pad_udlr_low(0) | ((self.rotary[0].anticlockwise()) << 4)
                    }
                }
                2 => {
                    if self.spec.input == InputKind::Tnk3b {
                        self.pad_udlr_hack(1)
                    } else {
                        self.pad_udlr_low(1) | ((self.rotary[1].anticlockwise()) << 4)
                    }
                }
                3 => {
                    let mut v = 0xFF;
                    if p0.has(ArcadePad::BTN1) {
                        v &= !0x01;
                    }
                    if p0.has(ArcadePad::BTN2) {
                        v &= !0x02;
                    }
                    if p1.has(ArcadePad::BTN1) {
                        v &= !0x04;
                    }
                    if p1.has(ArcadePad::BTN2) {
                        v &= !0x08;
                    }
                    v
                }
                _ => 0xFF,
            },
            InputKind::Athena | InputKind::Fitegolf => match port_idx {
                0 => {
                    let mut v = 0xFE;
                    if self.sound_busy_bit() {
                        v |= 0x01;
                    }
                    if p0.has(ArcadePad::SERVICE) {
                        v &= !0x02;
                    }
                    if self.spec.input == InputKind::Fitegolf && svc_active {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::COIN) {
                        v &= !0x10;
                    }
                    if p0.has(ArcadePad::COIN) {
                        v &= !0x20;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x40;
                    }
                    if p0.has(ArcadePad::START) {
                        v &= !0x80;
                    }
                    v
                }
                1 => {
                    let mut v = 0xF0 | self.pad_udlr_low(0);
                    if p0.has(ArcadePad::BTN1) {
                        v &= !0x10;
                    }
                    if p0.has(ArcadePad::BTN2) {
                        v &= !0x20;
                    }
                    v
                }
                2 => {
                    let mut v = 0xF0 | self.pad_udlr_low(1);
                    if p1.has(ArcadePad::BTN1) {
                        v &= !0x10;
                    }
                    if p1.has(ArcadePad::BTN2) {
                        v &= !0x20;
                    }
                    v
                }
                _ => 0xFF,
            },
            InputKind::Countryc => match port_idx {
                0 => {
                    let mut v = 0xFE;
                    if self.sound_busy_bit() {
                        v |= 0x01;
                    }
                    if p0.has(ArcadePad::SERVICE) {
                        v &= !0x02;
                    }
                    if svc_active {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::COIN) {
                        v &= !0x10;
                    }
                    if p0.has(ArcadePad::COIN) {
                        v &= !0x20;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x40;
                    }
                    if p0.has(ArcadePad::START) {
                        v &= !0x80;
                    }
                    v
                }
                1 => {
                    let sel = usize::from(self.countryc_tb_sel & 1);
                    let mut v = (self.tb_x[sel] as u8 & 0x7F) | 0x80;
                    let fire = self.input.pads[sel].has(ArcadePad::BTN1)
                        || (sel == 0 && self.input.pointer.left);
                    if fire {
                        v &= !0x80;
                    }
                    v
                }
                2 => {
                    let sel = usize::from(self.countryc_tb_sel & 1);
                    let mut v = (self.tb_y[sel] as u8 & 0x7F) | 0x80;
                    let b2 = self.input.pads[sel].has(ArcadePad::BTN2)
                        || (sel == 0 && self.input.pointer.right);
                    if b2 {
                        v &= !0x80;
                    }
                    v
                }
                _ => 0xFF,
            },
            InputKind::Ikari
            | InputKind::Victroad
            | InputKind::Dogosokb
            | InputKind::Bermudat
            | InputKind::Worldwar
            | InputKind::Gwar
            | InputKind::Gwarb
            | InputKind::Choppera => match port_idx {
                0 => {
                    let mut v = 0xFE;
                    if self.sound_busy_bit() {
                        v |= 0x01;
                    }
                    if p0.has(ArcadePad::SERVICE) {
                        v &= !0x02;
                    }
                    if matches!(
                        self.spec.input,
                        InputKind::Worldwar
                            | InputKind::Gwar
                            | InputKind::Gwarb
                            | InputKind::Choppera
                    ) && svc_active
                    {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::COIN) {
                        v &= !0x10;
                    }
                    if p0.has(ArcadePad::COIN) {
                        v &= !0x20;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x40;
                    }
                    if p0.has(ArcadePad::START) {
                        v &= !0x80;
                    }
                    v
                }
                1 => match self.spec.input {
                    InputKind::Dogosokb | InputKind::Choppera | InputKind::Gwarb => {
                        0xF0 | self.pad_udlr_low(0)
                    }
                    InputKind::Gwar => {
                        let rot = self.read_gwar_rotary(0);
                        self.pad_udlr_low(0) | ((rot & 0x0F) << 4)
                    }
                    _ => self.pad_udlr_low(0) | ((self.rotary[0].anticlockwise()) << 4),
                },
                2 => match self.spec.input {
                    InputKind::Dogosokb | InputKind::Choppera | InputKind::Gwarb => {
                        0xF0 | self.pad_udlr_low(1)
                    }
                    InputKind::Gwar => {
                        let rot = self.read_gwar_rotary(1);
                        self.pad_udlr_low(1) | ((rot & 0x0F) << 4)
                    }
                    _ => self.pad_udlr_low(1) | ((self.rotary[1].anticlockwise()) << 4),
                },
                3 => {
                    let mut v = 0xFF;
                    if p0.has(ArcadePad::BTN1) {
                        v &= !0x01;
                    }
                    if p0.has(ArcadePad::BTN2) {
                        v &= !0x02;
                    }
                    if p1.has(ArcadePad::BTN1) {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::BTN2) {
                        v &= !0x10;
                    }
                    v
                }
                _ => 0xFF,
            },
            InputKind::Ikaria | InputKind::Ikarinc | InputKind::Ikarijpb => match port_idx {
                0 => {
                    let mut v = 0xDF;
                    if p0.has(ArcadePad::COIN) {
                        v &= !0x01;
                    }
                    if p1.has(ArcadePad::COIN) {
                        v &= !0x02;
                    }
                    if p0.has(ArcadePad::SERVICE) {
                        v &= !0x04;
                    }
                    if p0.has(ArcadePad::START) {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x10;
                    }
                    if self.sound_busy_bit() {
                        v |= 0x20;
                    }
                    v
                }
                1 => {
                    if self.spec.input == InputKind::Ikarijpb {
                        self.pad_udlr_hack(0)
                    } else {
                        self.pad_udlr_low(0) | ((self.rotary[0].anticlockwise()) << 4)
                    }
                }
                2 => {
                    if self.spec.input == InputKind::Ikarijpb {
                        self.pad_udlr_hack(1)
                    } else {
                        self.pad_udlr_low(1) | ((self.rotary[1].anticlockwise()) << 4)
                    }
                }
                3 => {
                    let mut v = 0xFF;
                    if p0.has(ArcadePad::BTN1) {
                        v &= !0x01;
                    }
                    if p0.has(ArcadePad::BTN2) {
                        v &= !0x02;
                    }
                    if p1.has(ArcadePad::BTN1) {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::BTN2) {
                        v &= !0x10;
                    }
                    v
                }
                _ => 0xFF,
            },
            InputKind::Psychos | InputKind::Chopper => match port_idx {
                0 => {
                    let mut v = 0xFE;
                    if self.sound_busy_bit() {
                        v |= 0x01;
                    }
                    if self.spec.input == InputKind::Chopper {
                        if p0.has(ArcadePad::SERVICE) {
                            v &= !0x02;
                        }
                        if svc_active {
                            v &= !0x08;
                        }
                    }
                    if p1.has(ArcadePad::COIN) {
                        v &= !0x10;
                    }
                    if p0.has(ArcadePad::COIN) {
                        v &= !0x20;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x40;
                    }
                    if p0.has(ArcadePad::START) {
                        v &= !0x80;
                    }
                    v
                }
                1 => self.pad_udlr_low(1) | (self.pad_udlr_low(0) << 4),
                2 => {
                    let mut v = 0xFF;
                    if p0.has(ArcadePad::BTN1) {
                        v &= !0x01;
                    }
                    if p0.has(ArcadePad::BTN2) {
                        v &= !0x02;
                    }
                    if p1.has(ArcadePad::BTN1) {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::BTN2) {
                        v &= !0x10;
                    }
                    v
                }
                _ => 0xFF,
            },
            InputKind::Tdfever | InputKind::Fsoccer | InputKind::Fsoccerb => match port_idx {
                0 => {
                    let mut v = 0xF7;
                    if svc_active {
                        v &= !0x02;
                    }
                    if p0.has(ArcadePad::SERVICE) {
                        v &= !0x04;
                    }
                    if self.sound_busy_bit() {
                        v |= 0x08;
                    }
                    if p0.has(ArcadePad::COIN) {
                        v &= !0x10;
                    }
                    if p1.has(ArcadePad::COIN) {
                        v &= !0x20;
                    }
                    if p0.has(ArcadePad::START) {
                        v &= !0x40;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x80;
                    }
                    v
                }
                1 => {
                    let mut v = 0xFF;
                    if self.input.pads[2].has(ArcadePad::START) {
                        v &= !0x40;
                    }
                    if self.input.pads[3].has(ArcadePad::START) {
                        v &= !0x80;
                    }
                    v
                }
                2..=5 => {
                    let p = usize::from(port_idx - 2);
                    let pad = self.input.pads[p];
                    let lx = self.input.axes[p][0];
                    let ly = self.input.axes[p][1];
                    let mut v = 0xFF;
                    if pad.has(ArcadePad::BTN1) {
                        v &= !0x01;
                    }
                    if pad.has(ArcadePad::BTN2) {
                        v &= !0x02;
                    }
                    if pad.has(ArcadePad::RIGHT) || lx > 12_000 {
                        v &= !0x10;
                    }
                    if pad.has(ArcadePad::LEFT) || lx < -12_000 {
                        v &= !0x20;
                    }
                    if pad.has(ArcadePad::DOWN) || ly < -12_000 {
                        v &= !0x40;
                    }
                    if pad.has(ArcadePad::UP) || ly > 12_000 {
                        v &= !0x80;
                    }
                    v
                }
                6..=9 => {
                    if self.spec.input == InputKind::Fsoccerb {
                        0xFF
                    } else {
                        let p = usize::from(port_idx - 6);
                        0x80 | (self.dial_pos[p] & 0x7F)
                    }
                }
                _ => 0xFF,
            },
        }
    }

    // Hard Flags bounds check (`ikari`/`victroad`).
    fn hardflags_check(&self, num: usize) -> u8 {
        let base = 0x800 + 4 * num;
        let x =
            i32::from(self.spriteram[base + 2]) + (i32::from(self.spriteram[base + 3] & 0x80) << 1);
        let y = i32::from(self.spriteram[base]) + (i32::from(self.spriteram[base + 3] & 0x10) << 4);
        let dx = (x - self.hf_posx) & 0x1FF;
        let dy = (y - self.hf_posy) & 0x1FF;
        if dx > 0x20 && dx <= 0x1E0 && dy > 0x20 && dy <= 0x1E0 { 0 } else { 1 }
    }

    fn hardflags_check8(&self, group: usize) -> u8 {
        let mut out = 0u8;
        for bit in 0..8 {
            out |= self.hardflags_check(group * 8 + bit) << bit;
        }
        out
    }

    fn hardflags7_r(&self) -> u8 {
        let c0 = self.hardflags_check(6 * 8);
        let c1 = self.hardflags_check(6 * 8 + 1);
        c0 | (c1 << 1) | (c0 << 4) | (c1 << 5)
    }

    // Turbo Front bounds check (`bermudat`/`bermudatj`).
    fn turbofront_check(&self, small: bool, num: usize) -> u8 {
        let base = if small { 0x800 } else { 0 } + 4 * num;
        let x =
            i32::from(self.spriteram[base + 2]) + (i32::from(self.spriteram[base + 3] & 0x80) << 1);
        let y = i32::from(self.spriteram[base]) + (i32::from(self.spriteram[base + 3] & 0x10) << 4);
        let (px, py) =
            if small { (self.tc16_posx, self.tc16_posy) } else { (self.tc32_posx, self.tc32_posy) };
        let dx = (x - px) & 0x1FF;
        let dy = (y - py) & 0x1FF;
        if dx > 0x20 && dx <= 0x1E0 && dy > 0x20 && dy <= 0x1E0 { 0 } else { 1 }
    }

    fn turbofront_check8(&self, small: bool, group: usize) -> u8 {
        let mut out = 0u8;
        for bit in 0..8 {
            out |= self.turbofront_check(small, group * 8 + bit) << bit;
        }
        out
    }

    // Video register writers matching `snk_v.cpp`.
    fn marvins_palette_bank_w(&mut self, data: u8) {
        self.bg_pal_offset = u16::from(data & 0x70);
        self.fg_pal_offset = u16::from(data & 0x07) << 4;
    }

    fn marvins_scroll_msb_w(&mut self, data: u8) {
        self.bg_scrollx = (self.bg_scrollx & 0xFF) | ((i32::from(data) & 0x04) << 6);
        self.fg_scrollx = (self.fg_scrollx & 0xFF) | ((i32::from(data) & 0x02) << 7);
        self.sp16_scrollx = (self.sp16_scrollx & 0xFF) | ((i32::from(data) & 0x01) << 8);
    }

    fn jcross_scroll_msb_w(&mut self, data: u8) {
        self.bg_scrolly = (self.bg_scrolly & 0xFF) | ((i32::from(data) & 0x10) << 4);
        self.sp16_scrolly = (self.sp16_scrolly & 0xFF) | ((i32::from(data) & 0x08) << 5);
        self.bg_scrollx = (self.bg_scrollx & 0xFF) | ((i32::from(data) & 0x02) << 7);
        self.sp16_scrollx = (self.sp16_scrollx & 0xFF) | ((i32::from(data) & 0x01) << 8);
    }

    fn sgladiat_scroll_msb_w(&mut self, data: u8) {
        self.bg_scrollx = (self.bg_scrollx & 0xFF) | ((i32::from(data) & 0x02) << 7);
        self.sp16_scrollx = (self.sp16_scrollx & 0xFF) | ((i32::from(data) & 0x01) << 8);
    }

    fn sgladiat_flipscreen_w(&mut self, data: u8) {
        self.flip_screen = (data & 0x80) != 0;
        self.bg_pal_offset = u16::from((data & 0x0F) ^ 8) << 4;
    }

    fn hal21_flipscreen_w(&mut self, data: u8) {
        self.flip_screen = (data & 0x80) != 0;
        self.bg_pal_offset = u16::from((data & 0x0F) ^ 8) << 4;
        self.bg_tile_offset = usize::from(data & 0x20) << 3;
    }

    fn aso_videoattrs_w(&mut self, data: u8) {
        self.flip_screen = (data & 0x20) != 0;
        self.jcross_scroll_msb_w(data);
    }

    fn tnk3_videoattrs_w(&mut self, data: u8) {
        self.flip_screen = (data & 0x80) != 0;
        self.tx_tile_offset = usize::from(data & 0x40) << 2;
        self.jcross_scroll_msb_w(data);
    }

    fn aso_bg_bank_w(&mut self, data: u8) {
        self.bg_pal_offset = u16::from((data & 0x0F) ^ 8) << 4;
        self.bg_tile_offset = usize::from(data & 0x30) << 4;
    }

    fn ikari_bg_scroll_msb_w(&mut self, data: u8) {
        self.bg_scrollx = (self.bg_scrollx & 0xFF) | ((i32::from(data) & 0x02) << 7);
        self.bg_scrolly = (self.bg_scrolly & 0xFF) | ((i32::from(data) & 0x01) << 8);
    }

    fn ikari_sp_scroll_msb_w(&mut self, data: u8) {
        self.sp32_scrollx = (self.sp32_scrollx & 0xFF) | ((i32::from(data) & 0x20) << 3);
        self.sp16_scrollx = (self.sp16_scrollx & 0xFF) | ((i32::from(data) & 0x10) << 4);
        self.sp32_scrolly = (self.sp32_scrolly & 0xFF) | ((i32::from(data) & 0x08) << 5);
        self.sp16_scrolly = (self.sp16_scrolly & 0xFF) | ((i32::from(data) & 0x04) << 6);
    }

    fn ikari_unknown_video_w(&mut self, data: u8) {
        self.tx_pal_offset = u16::from(data & 0x01) << 4;
        self.tx_tile_offset = usize::from(data & 0x10) << 4;
    }

    fn gwar_tx_bank_w(&mut self, data: u8) {
        self.tx_pal_offset = u16::from(data & 0x0F) << 4;
        self.tx_tile_offset = usize::from(data & 0x30) << 4;
        if self.spec.video == VideoKind::Psychos {
            self.bg_pal_offset = u16::from(data & 0x80);
        }
    }

    fn gwar_videoattrs_w(&mut self, data: u8) {
        self.flip_screen = (data & 0x04) != 0;
        self.sp32_scrollx = (self.sp32_scrollx & 0xFF) | ((i32::from(data) & 0x80) << 1);
        self.sp16_scrollx = (self.sp16_scrollx & 0xFF) | ((i32::from(data) & 0x40) << 2);
        self.sp32_scrolly = (self.sp32_scrolly & 0xFF) | ((i32::from(data) & 0x20) << 3);
        self.sp16_scrolly = (self.sp16_scrolly & 0xFF) | ((i32::from(data) & 0x10) << 4);
        self.bg_scrollx = (self.bg_scrollx & 0xFF) | ((i32::from(data) & 0x02) << 7);
        self.bg_scrolly = (self.bg_scrolly & 0xFF) | ((i32::from(data) & 0x01) << 8);
    }

    fn gwara_videoattrs_w(&mut self, data: u8) {
        self.flip_screen = (data & 0x10) != 0;
        self.bg_scrollx = (self.bg_scrollx & 0xFF) | ((i32::from(data) & 0x02) << 7);
        self.bg_scrolly = (self.bg_scrolly & 0xFF) | ((i32::from(data) & 0x01) << 8);
    }

    fn tdfever_sp_scroll_msb_w(&mut self, data: u8) {
        self.sp32_scrolly = (self.sp32_scrolly & 0xFF) | ((i32::from(data) & 0x80) << 1);
        self.sp32_scrollx = (self.sp32_scrollx & 0xFF) | ((i32::from(data) & 0x40) << 2);
    }

    // Main CPU (CPU A) memory read/write across all 15 memory maps.
    fn main_read(&mut self, addr: u16) -> u8 {
        match self.spec.mem_map {
            MemMapKind::Marvins => match addr {
                0x0000..=0x5FFF => self.main_rom[usize::from(addr)],
                0x8000 => self.read_port(0),
                0x8100 => self.read_port(1),
                0x8200 => self.read_port(2),
                0x8400 => self.read_dsw1(),
                0x8500 => self.read_dsw2(),
                0x8700 => {
                    self.set_sub_nmi(true);
                    0xFF
                }
                0xC000..=0xCFFF => self.spriteram[usize::from(addr - 0xC000)],
                0xD000..=0xD7FF => self.fg_videoram[usize::from(addr - 0xD000)],
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)],
                0xE000..=0xE7FF => self.bg_videoram[usize::from(addr - 0xE000)],
                0xE800..=0xEFFF => self.sharedram2[usize::from(addr - 0xE800)],
                0xF000..=0xF7FF => self.tx_videoram[usize::from(addr - 0xF000)],
                _ => 0xFF,
            },
            MemMapKind::Madcrash => match addr {
                0x0000..=0x7FFF => self.main_rom[usize::from(addr)],
                0x8000 => self.read_port(0),
                0x8100 => self.read_port(1),
                0x8200 => self.read_port(2),
                0x8400 => self.read_dsw1(),
                0x8500 => self.read_dsw2(),
                0x8700 => {
                    self.set_sub_nmi(true);
                    0xFF
                }
                0xC000..=0xC7FF => self.spriteram[usize::from(addr - 0xC000)],
                0xD000..=0xD7FF => self.bg_videoram[usize::from(addr - 0xD000)],
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)],
                0xE000..=0xE7FF => self.fg_videoram[usize::from(addr - 0xE000)],
                0xE800..=0xEFFF => self.sharedram2[usize::from(addr - 0xE800)],
                0xF000..=0xF7FF => self.tx_videoram[usize::from(addr - 0xF000)],
                _ => 0xFF,
            },
            MemMapKind::Madcrush => match addr {
                0x0000..=0x7FFF => self.main_rom[usize::from(addr)],
                0x8000 => self.read_port(0),
                0x8100 => self.read_port(1),
                0x8200 => self.read_port(2),
                0x8400 => self.read_dsw1(),
                0x8500 => self.read_dsw2(),
                0x8700 => {
                    self.set_sub_nmi(true);
                    0xFF
                }
                0xC000..=0xC7FF => self.spriteram[usize::from(addr - 0xC000)],
                0xD000..=0xD7FF => self.fg_videoram[usize::from(addr - 0xD000)],
                0xD800..=0xDFFF => self.sharedram2[usize::from(addr - 0xD800)],
                0xE000..=0xE7FF => self.bg_videoram[usize::from(addr - 0xE000)],
                0xE800..=0xEFFF => self.sharedram[usize::from(addr - 0xE800)],
                0xF000..=0xF7FF => self.tx_videoram[usize::from(addr - 0xF000)],
                _ => 0xFF,
            },
            MemMapKind::Jcross => match addr {
                0x0000..=0x9FFF => self.main_rom[usize::from(addr)],
                0xA000 => self.read_port(0),
                0xA100 => self.read_port(1),
                0xA200 => self.read_port(2),
                0xA400 => self.read_dsw1(),
                0xA500 => self.read_dsw2(),
                0xA700 => {
                    self.set_sub_nmi(true);
                    0xFF
                }
                0xD800..=0xDFFF => self.spriteram[usize::from(addr - 0xD800)],
                0xE000..=0xEFFF => self.bg_videoram[usize::from(addr - 0xE000)],
                0xF000..=0xF7FF => self.tx_videoram[usize::from(addr - 0xF000)],
                _ => 0xFF,
            },
            MemMapKind::Sgladiat => match addr {
                0x0000..=0x9FFF => self.main_rom[usize::from(addr)],
                0xA000 => self.read_port(0),
                0xA100 => self.read_port(1),
                0xA200 => self.read_port(2),
                0xA400 => self.read_dsw1(),
                0xA500 => self.read_dsw2(),
                0xA700 => {
                    self.set_sub_nmi(true);
                    0xFF
                }
                0xD800..=0xDFFF => self.spriteram[usize::from(addr - 0xD800)],
                0xE000..=0xE7FF => self.bg_videoram[usize::from(addr - 0xE000)],
                0xE800..=0xEFFF => self.extra_ram[usize::from(addr - 0xE800)],
                0xF000..=0xF7FF => self.tx_videoram[usize::from(addr - 0xF000)],
                _ => 0xFF,
            },
            MemMapKind::Hal21 => match addr {
                0x0000..=0x7FFF => self.main_rom[usize::from(addr)],
                0xC000 => self.read_port(0),
                0xC100 => self.read_port(1),
                0xC200 => self.read_port(2),
                0xC400 => self.read_dsw1(),
                0xC500 => self.read_dsw2(),
                0xC700 => {
                    self.set_sub_nmi(true);
                    0xFF
                }
                0xE000..=0xE7FF => self.spriteram[usize::from(addr - 0xE000)],
                0xE800..=0xF7FF => self.bg_videoram[usize::from(addr - 0xE800)],
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)],
                _ => 0xFF,
            },
            MemMapKind::Aso => match addr {
                0x0000..=0xBFFF => self.main_rom[usize::from(addr)],
                0xC000 => self.read_port(0),
                0xC100 => self.read_port(1),
                0xC200 => self.read_port(2),
                0xC500 => self.read_dsw1(),
                0xC600 => self.read_dsw2(),
                0xC700 => {
                    self.set_sub_nmi(true);
                    0xFF
                }
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)],
                0xE000..=0xE7FF => self.spriteram[usize::from(addr - 0xE000)],
                0xE800..=0xF7FF => self.bg_videoram[usize::from(addr - 0xE800)],
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)],
                _ => 0xFF,
            },
            MemMapKind::Tnk3 | MemMapKind::Countryc => match addr {
                0x0000..=0xBFFF => self.main_rom[usize::from(addr)],
                0xC000 => self.read_port(0),
                0xC100 => self.read_port(1),
                0xC200 => self.read_port(2),
                0xC300 => self.read_port(3),
                0xC500 => self.read_dsw1(),
                0xC600 => self.read_dsw2(),
                0xC700 => {
                    self.set_sub_nmi(true);
                    0xFF
                }
                0xD000..=0xD7FF => self.spriteram[usize::from(addr - 0xD000)],
                0xD800..=0xF7FF => self.bg_videoram[usize::from(addr - 0xD800)],
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)],
                _ => 0xFF,
            },
            MemMapKind::Ikari => match addr {
                0x0000..=0xBFFF => self.main_rom[usize::from(addr)],
                0xC000 => self.read_port(0),
                0xC100 => self.read_port(1),
                0xC200 => self.read_port(2),
                0xC300 => self.read_port(3),
                0xC500 => self.read_dsw1(),
                0xC600 => self.read_dsw2(),
                0xC700 => {
                    self.set_sub_nmi(true);
                    0xFF
                }
                0xCE00 => self.hardflags_check8(0),
                0xCE20 => self.hardflags_check8(1),
                0xCE40 => self.hardflags_check8(2),
                0xCE60 => self.hardflags_check8(3),
                0xCE80 => self.hardflags_check8(4),
                0xCEA0 => self.hardflags_check8(5),
                0xCEE0 => self.hardflags7_r(),
                0xD000..=0xDFFF => self.bg_videoram[usize::from(addr & 0x07FF)],
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)],
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)],
                _ => 0xFF,
            },
            MemMapKind::Bermudat | MemMapKind::Chopper1 => match addr {
                0x0000..=0xBFFF => self.main_rom[usize::from(addr)],
                0xC000 => self.read_port(0),
                0xC100 => self.read_port(1),
                0xC200 => self.read_port(2),
                0xC300 => self.read_port(3),
                0xC500 => self.read_dsw1(),
                0xC600 => self.read_dsw2(),
                0xC700 => {
                    self.set_sub_nmi(true);
                    0xFF
                }
                0xCB00 => self.turbofront_check8(true, 0),
                0xCB10 => self.turbofront_check8(true, 1),
                0xCB20 => self.turbofront_check8(true, 2),
                0xCB30 => self.turbofront_check8(true, 3),
                0xCB40 => self.turbofront_check8(true, 4),
                0xCB50 => self.turbofront_check8(true, 5),
                0xCB60 => self.turbofront_check8(true, 6),
                0xCB70 => self.turbofront_check8(true, 7),
                0xCCC0 => self.turbofront_check8(false, 0),
                0xCCD0 => self.turbofront_check8(false, 1),
                0xCCE0 => self.turbofront_check8(false, 2),
                0xCCF0 => self.turbofront_check8(false, 3),
                0xD000..=0xD7FF => self.bg_videoram[usize::from(addr - 0xD000)],
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)],
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)],
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)],
                _ => 0xFF,
            },
            MemMapKind::Gwar => match addr {
                0x0000..=0xBFFF => self.main_rom[usize::from(addr)],
                0xC000 => self.read_port(0),
                0xC100 => self.read_port(1),
                0xC200 => self.read_port(2),
                0xC300 => self.read_port(3),
                0xC500 => self.read_dsw1(),
                0xC600 => self.read_dsw2(),
                0xC700 => {
                    self.set_sub_nmi(true);
                    0xFF
                }
                0xD000..=0xD7FF => self.bg_videoram[usize::from(addr - 0xD000)],
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)],
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)],
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)],
                _ => 0xFF,
            },
            MemMapKind::Gwara => match addr {
                0x0000..=0xBFFF => self.main_rom[usize::from(addr)],
                0xC000 => self.read_port(0),
                0xC100 => self.read_port(1),
                0xC200 => self.read_port(2),
                0xC300 => self.read_port(3),
                0xC500 => self.read_dsw1(),
                0xC600 => self.read_dsw2(),
                0xC700 => {
                    self.set_sub_nmi(true);
                    0xFF
                }
                0xC800..=0xCFFF => self.tx_videoram[usize::from(addr - 0xC800)],
                0xD000..=0xD7FF => self.bg_videoram[usize::from(addr - 0xD000)],
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)],
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)],
                _ => 0xFF,
            },
            MemMapKind::Tdfever => match addr {
                0x0000..=0xBFFF => self.main_rom[usize::from(addr)],
                0xC000 => self.read_port(0),
                0xC080 => self.read_port(1),
                0xC100 => self.read_port(2),
                0xC180 => self.read_port(3),
                0xC200 => self.read_port(4),
                0xC280 => self.read_port(5),
                0xC300 => self.read_port(6),
                0xC380 => self.read_port(7),
                0xC400 => self.read_port(8),
                0xC480 => self.read_port(9),
                0xC580 => self.read_dsw1(),
                0xC600 => self.read_dsw2(),
                0xC700 => {
                    self.set_sub_nmi(true);
                    0xFF
                }
                0xD000..=0xD7FF => self.bg_videoram[usize::from(addr - 0xD000)],
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)],
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)],
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)],
                _ => 0xFF,
            },
        }
    }

    fn main_write(&mut self, addr: u16, val: u8) {
        match self.spec.mem_map {
            MemMapKind::Marvins => match addr {
                0x6000 => self.marvins_palette_bank_w(val),
                0x8300 => self.marvins_soundlatch_w(val),
                0x8600 => self.flip_screen = (val & 0x80) != 0,
                0x8700 => self.set_main_nmi(false),
                0xC000..=0xCFFF => self.spriteram[usize::from(addr - 0xC000)] = val,
                0xD000..=0xD7FF => self.fg_videoram[usize::from(addr - 0xD000)] = val,
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)] = val,
                0xE000..=0xE7FF => self.bg_videoram[usize::from(addr - 0xE000)] = val,
                0xE800..=0xEFFF => self.sharedram2[usize::from(addr - 0xE800)] = val,
                0xF000..=0xF7FF => self.tx_videoram[usize::from(addr - 0xF000)] = val,
                0xF800 => self.sp16_scrolly = (self.sp16_scrolly & !0xFF) | i32::from(val),
                0xF900 => self.sp16_scrollx = (self.sp16_scrollx & !0xFF) | i32::from(val),
                0xFA00 => self.fg_scrolly = (self.fg_scrolly & !0xFF) | i32::from(val),
                0xFB00 => self.fg_scrollx = (self.fg_scrollx & !0xFF) | i32::from(val),
                0xFC00 => self.bg_scrolly = (self.bg_scrolly & !0xFF) | i32::from(val),
                0xFD00 => self.bg_scrollx = (self.bg_scrollx & !0xFF) | i32::from(val),
                0xFE00 => self.sprite_split_point = val,
                0xFF00 => self.marvins_scroll_msb_w(val),
                _ => {}
            },
            MemMapKind::Madcrash => match addr {
                0x8300 => self.marvins_soundlatch_w(val),
                0x8600..=0x86FF => self.flip_screen = (val & 0x80) != 0,
                0x8700 => self.set_main_nmi(false),
                0xC000..=0xC7FF => self.spriteram[usize::from(addr - 0xC000)] = val,
                0xC800..=0xC8FF => self.marvins_palette_bank_w(val),
                0xD000..=0xD7FF => self.bg_videoram[usize::from(addr - 0xD000)] = val,
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)] = val,
                0xE000..=0xE7FF => self.fg_videoram[usize::from(addr - 0xE000)] = val,
                0xE800..=0xEFFF => self.sharedram2[usize::from(addr - 0xE800)] = val,
                0xF000..=0xF7FF => self.tx_videoram[usize::from(addr - 0xF000)] = val,
                0xF800..=0xF8FF => self.bg_scrolly = (self.bg_scrolly & !0xFF) | i32::from(val),
                0xF900..=0xF9FF => self.bg_scrollx = (self.bg_scrollx & !0xFF) | i32::from(val),
                0xFA00..=0xFAFF => self.sprite_split_point = val,
                0xFB00..=0xFBFF => self.marvins_scroll_msb_w(val),
                0xFC00..=0xFCFF => self.sp16_scrolly = (self.sp16_scrolly & !0xFF) | i32::from(val),
                0xFD00..=0xFDFF => self.sp16_scrollx = (self.sp16_scrollx & !0xFF) | i32::from(val),
                0xFE00..=0xFEFF => self.fg_scrolly = (self.fg_scrolly & !0xFF) | i32::from(val),
                0xFF00..=0xFFFF => self.fg_scrollx = (self.fg_scrollx & !0xFF) | i32::from(val),
                _ => {}
            },
            MemMapKind::Madcrush => match addr {
                0x8300 => self.marvins_soundlatch_w(val),
                0x8600..=0x86FF => self.flip_screen = (val & 0x80) != 0,
                0x8700 => self.set_main_nmi(false),
                0xC000..=0xC7FF => self.spriteram[usize::from(addr - 0xC000)] = val,
                0xC800..=0xC8FF => self.marvins_palette_bank_w(val),
                0xD000..=0xD7FF => self.fg_videoram[usize::from(addr - 0xD000)] = val,
                0xD800..=0xDFFF => self.sharedram2[usize::from(addr - 0xD800)] = val,
                0xE000..=0xE7FF => self.bg_videoram[usize::from(addr - 0xE000)] = val,
                0xE800..=0xEFFF => self.sharedram[usize::from(addr - 0xE800)] = val,
                0xF000..=0xF7FF => self.tx_videoram[usize::from(addr - 0xF000)] = val,
                0xF800 => self.sp16_scrolly = (self.sp16_scrolly & !0xFF) | i32::from(val),
                0xF900 => self.sp16_scrollx = (self.sp16_scrollx & !0xFF) | i32::from(val),
                0xFA00 => self.fg_scrolly = (self.fg_scrolly & !0xFF) | i32::from(val),
                0xFB00 => self.fg_scrollx = (self.fg_scrollx & !0xFF) | i32::from(val),
                0xFC00 => self.bg_scrolly = (self.bg_scrolly & !0xFF) | i32::from(val),
                0xFD00 => self.bg_scrollx = (self.bg_scrollx & !0xFF) | i32::from(val),
                0xFE00 => self.sprite_split_point = val,
                0xFF00 => self.marvins_scroll_msb_w(val),
                _ => {}
            },
            MemMapKind::Jcross => match addr {
                0xA300 => self.sgladiat_soundlatch_w(val),
                0xA600 => self.sgladiat_flipscreen_w(val),
                0xA700 => self.set_main_nmi(false),
                0xD300 => self.jcross_scroll_msb_w(val),
                0xD400 => self.sp16_scrolly = (self.sp16_scrolly & !0xFF) | i32::from(val),
                0xD500 => self.sp16_scrollx = (self.sp16_scrollx & !0xFF) | i32::from(val),
                0xD600 => self.bg_scrolly = (self.bg_scrolly & !0xFF) | i32::from(val),
                0xD700 => self.bg_scrollx = (self.bg_scrollx & !0xFF) | i32::from(val),
                0xD800..=0xDFFF => self.spriteram[usize::from(addr - 0xD800)] = val,
                0xE000..=0xEFFF => self.bg_videoram[usize::from(addr - 0xE000)] = val,
                0xF000..=0xF7FF => self.tx_videoram[usize::from(addr - 0xF000)] = val,
                _ => {}
            },
            MemMapKind::Sgladiat => match addr {
                0xA300 => self.sgladiat_soundlatch_w(val),
                0xA600 => self.sgladiat_flipscreen_w(val),
                0xA700 => self.set_main_nmi(false),
                0xD300 => self.sgladiat_scroll_msb_w(val),
                0xD400 => self.sp16_scrolly = (self.sp16_scrolly & !0xFF) | i32::from(val),
                0xD500 => self.sp16_scrollx = (self.sp16_scrollx & !0xFF) | i32::from(val),
                0xD600 => self.bg_scrolly = (self.bg_scrolly & !0xFF) | i32::from(val),
                0xD700 => self.bg_scrollx = (self.bg_scrollx & !0xFF) | i32::from(val),
                0xD800..=0xDFFF => self.spriteram[usize::from(addr - 0xD800)] = val,
                0xE000..=0xE7FF => self.bg_videoram[usize::from(addr - 0xE000)] = val,
                0xE800..=0xEFFF => self.extra_ram[usize::from(addr - 0xE800)] = val,
                0xF000..=0xF7FF => self.tx_videoram[usize::from(addr - 0xF000)] = val,
                _ => {}
            },
            MemMapKind::Hal21 => match addr {
                0xC300 => self.sgladiat_soundlatch_w(val),
                0xC600 => self.hal21_flipscreen_w(val),
                0xC700 => self.set_main_nmi(false),
                0xD300 => self.jcross_scroll_msb_w(val),
                0xD400 => self.sp16_scrolly = (self.sp16_scrolly & !0xFF) | i32::from(val),
                0xD500 => self.sp16_scrollx = (self.sp16_scrollx & !0xFF) | i32::from(val),
                0xD600 => self.bg_scrolly = (self.bg_scrolly & !0xFF) | i32::from(val),
                0xD700 => self.bg_scrollx = (self.bg_scrollx & !0xFF) | i32::from(val),
                0xE000..=0xE7FF => self.spriteram[usize::from(addr - 0xE000)] = val,
                0xE800..=0xF7FF => self.bg_videoram[usize::from(addr - 0xE800)] = val,
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)] = val,
                _ => {}
            },
            MemMapKind::Aso => match addr {
                0xC400 => self.opl_soundlatch_w(val),
                0xC700 => self.set_main_nmi(false),
                0xC800 => self.aso_videoattrs_w(val),
                0xC900 => self.sp16_scrolly = (self.sp16_scrolly & !0xFF) | i32::from(val),
                0xCA00 => self.sp16_scrollx = (self.sp16_scrollx & !0xFF) | i32::from(val),
                0xCB00 => self.bg_scrolly = (self.bg_scrolly & !0xFF) | i32::from(val),
                0xCC00 => self.bg_scrollx = (self.bg_scrollx & !0xFF) | i32::from(val),
                0xCF00 => self.aso_bg_bank_w(val),
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)] = val,
                0xE000..=0xE7FF => self.spriteram[usize::from(addr - 0xE000)] = val,
                0xE800..=0xF7FF => self.bg_videoram[usize::from(addr - 0xE800)] = val,
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)] = val,
                _ => {}
            },
            MemMapKind::Tnk3 | MemMapKind::Countryc => match addr {
                0xC300 if self.spec.mem_map == MemMapKind::Countryc => {
                    self.countryc_tb_sel = val & 1;
                }
                0xC400 => self.opl_soundlatch_w(val),
                0xC700 => self.set_main_nmi(false),
                0xC800 => self.tnk3_videoattrs_w(val),
                0xC900 => self.sp16_scrolly = (self.sp16_scrolly & !0xFF) | i32::from(val),
                0xCA00 => self.sp16_scrollx = (self.sp16_scrollx & !0xFF) | i32::from(val),
                0xCB00 => self.bg_scrolly = (self.bg_scrolly & !0xFF) | i32::from(val),
                0xCC00 => self.bg_scrollx = (self.bg_scrollx & !0xFF) | i32::from(val),
                0xD000..=0xD7FF => self.spriteram[usize::from(addr - 0xD000)] = val,
                0xD800..=0xF7FF => self.bg_videoram[usize::from(addr - 0xD800)] = val,
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)] = val,
                _ => {}
            },
            MemMapKind::Ikari => match addr {
                0xC400 => self.opl_soundlatch_w(val),
                0xC700 => self.set_main_nmi(false),
                0xC800 => self.bg_scrolly = (self.bg_scrolly & !0xFF) | i32::from(val),
                0xC880 => self.bg_scrollx = (self.bg_scrollx & !0xFF) | i32::from(val),
                0xC900 => self.ikari_bg_scroll_msb_w(val),
                0xC980 => self.ikari_unknown_video_w(val),
                0xCA00 => self.sp16_scrolly = (self.sp16_scrolly & !0xFF) | i32::from(val),
                0xCA80 => self.sp16_scrollx = (self.sp16_scrollx & !0xFF) | i32::from(val),
                0xCB00 => self.sp32_scrolly = (self.sp32_scrolly & !0xFF) | i32::from(val),
                0xCB80 => self.sp32_scrollx = (self.sp32_scrollx & !0xFF) | i32::from(val),
                0xCC00 => self.hf_posy = (self.hf_posy & !0xFF) | i32::from(val),
                0xCC80 => self.hf_posx = (self.hf_posx & !0xFF) | i32::from(val),
                0xCD00 => self.ikari_sp_scroll_msb_w(val),
                0xCD80 => {
                    self.hf_posx = (self.hf_posx & 0xFF) | ((i32::from(val) & 0x80) << 1);
                    self.hf_posy = (self.hf_posy & 0xFF) | ((i32::from(val) & 0x40) << 2);
                }
                0xD000..=0xDFFF => self.bg_videoram[usize::from(addr & 0x07FF)] = val,
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)] = val,
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)] = val,
                _ => {}
            },
            MemMapKind::Bermudat | MemMapKind::Chopper1 => match addr {
                0xC400 => self.opl_soundlatch_w(val),
                0xC700 => self.set_main_nmi(false),
                0xC800 => self.bg_scrolly = (self.bg_scrolly & !0xFF) | i32::from(val),
                0xC840 => self.bg_scrollx = (self.bg_scrollx & !0xFF) | i32::from(val),
                0xC880 => self.gwara_videoattrs_w(val),
                0xC8C0 => self.gwar_tx_bank_w(val),
                0xC900 => self.sp16_scrolly = (self.sp16_scrolly & !0xFF) | i32::from(val),
                0xC940 => self.sp16_scrollx = (self.sp16_scrollx & !0xFF) | i32::from(val),
                0xC980 => self.sp32_scrolly = (self.sp32_scrolly & !0xFF) | i32::from(val),
                0xC9C0 => self.sp32_scrollx = (self.sp32_scrollx & !0xFF) | i32::from(val),
                0xCA00 => self.tc16_posy = (self.tc16_posy & !0xFF) | i32::from(val),
                0xCA40 => self.tc16_posx = (self.tc16_posx & !0xFF) | i32::from(val),
                0xCA80 => self.ikari_sp_scroll_msb_w(val),
                0xCAC0 => self.sprite_split_point = val,
                0xCC00 => self.tc32_posy = (self.tc32_posy & !0xFF) | i32::from(val),
                0xCC40 => self.tc32_posx = (self.tc32_posx & !0xFF) | i32::from(val),
                0xCC80 => {
                    let xhi = (i32::from(val) & 0x80) << 1;
                    let yhi = (i32::from(val) & 0x40) << 2;
                    self.tc16_posx = (self.tc16_posx & 0xFF) | xhi;
                    self.tc16_posy = (self.tc16_posy & 0xFF) | yhi;
                    self.tc32_posx = (self.tc32_posx & 0xFF) | xhi;
                    self.tc32_posy = (self.tc32_posy & 0xFF) | yhi;
                }
                0xD000..=0xD7FF => self.bg_videoram[usize::from(addr - 0xD000)] = val,
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)] = val,
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)] = val,
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)] = val,
                _ => {}
            },
            MemMapKind::Gwar => match addr {
                0xC400 => self.opl_soundlatch_w(val),
                0xC700 => self.set_main_nmi(false),
                0xC800 => self.bg_scrolly = (self.bg_scrolly & !0xFF) | i32::from(val),
                0xC840 => self.bg_scrollx = (self.bg_scrollx & !0xFF) | i32::from(val),
                0xC880 => self.gwar_videoattrs_w(val),
                0xC8C0 => self.gwar_tx_bank_w(val),
                0xC900 => self.sp16_scrolly = (self.sp16_scrolly & !0xFF) | i32::from(val),
                0xC940 => self.sp16_scrollx = (self.sp16_scrollx & !0xFF) | i32::from(val),
                0xC980 => self.sp32_scrolly = (self.sp32_scrolly & !0xFF) | i32::from(val),
                0xC9C0 => self.sp32_scrollx = (self.sp32_scrollx & !0xFF) | i32::from(val),
                0xCAC0 => self.sprite_split_point = val,
                0xD000..=0xD7FF => self.bg_videoram[usize::from(addr - 0xD000)] = val,
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)] = val,
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)] = val,
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)] = val,
                _ => {}
            },
            MemMapKind::Gwara => match addr {
                0xC400 => self.opl_soundlatch_w(val),
                0xC700 => self.set_main_nmi(false),
                0xC800..=0xCFFF => self.tx_videoram[usize::from(addr - 0xC800)] = val,
                0xD000..=0xD7FF => self.bg_videoram[usize::from(addr - 0xD000)] = val,
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)] = val,
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)] = val,
                0xF800 => self.bg_scrolly = (self.bg_scrolly & !0xFF) | i32::from(val),
                0xF840 => self.bg_scrollx = (self.bg_scrollx & !0xFF) | i32::from(val),
                0xF880 => self.gwara_videoattrs_w(val),
                0xF8C0 => self.gwar_tx_bank_w(val),
                0xF900 => self.sp16_scrolly = (self.sp16_scrolly & !0xFF) | i32::from(val),
                0xF940 => self.sp16_scrollx = (self.sp16_scrollx & !0xFF) | i32::from(val),
                0xF980 => self.sp32_scrolly = (self.sp32_scrolly & !0xFF) | i32::from(val),
                0xF9C0 => self.sp32_scrollx = (self.sp32_scrollx & !0xFF) | i32::from(val),
                0xFA80 => self.ikari_sp_scroll_msb_w(val),
                0xFAC0 => self.sprite_split_point = val,
                _ => {}
            },
            MemMapKind::Tdfever => match addr {
                0xC500 => self.opl_soundlatch_w(val),
                0xC700 => self.set_main_nmi(false),
                0xC800 => self.bg_scrolly = (self.bg_scrolly & !0xFF) | i32::from(val),
                0xC840 => self.bg_scrollx = (self.bg_scrollx & !0xFF) | i32::from(val),
                0xC880 => self.gwara_videoattrs_w(val),
                0xC8C0 => self.gwar_tx_bank_w(val),
                0xC900 => self.tdfever_sp_scroll_msb_w(val),
                0xC980 => self.sp32_scrolly = (self.sp32_scrolly & !0xFF) | i32::from(val),
                0xC9C0 => self.sp32_scrollx = (self.sp32_scrollx & !0xFF) | i32::from(val),
                0xD000..=0xD7FF => self.bg_videoram[usize::from(addr - 0xD000)] = val,
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)] = val,
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)] = val,
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)] = val,
                _ => {}
            },
        }
    }

    // Sub CPU (CPU B) memory read/write.
    fn sub_read(&mut self, addr: u16) -> u8 {
        match self.spec.mem_map {
            MemMapKind::Marvins => match addr {
                0x0000..=0x5FFF => self.sub_rom[usize::from(addr)],
                0x8700 => {
                    self.set_main_nmi(true);
                    0xFF
                }
                0xC000..=0xCFFF => self.spriteram[usize::from(addr - 0xC000)],
                0xD000..=0xD7FF => self.fg_videoram[usize::from(addr - 0xD000)],
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)],
                0xE000..=0xE7FF => self.bg_videoram[usize::from(addr - 0xE000)],
                0xE800..=0xEFFF => self.sharedram2[usize::from(addr - 0xE800)],
                0xF000..=0xF7FF => self.tx_videoram[usize::from(addr - 0xF000)],
                _ => 0xFF,
            },
            MemMapKind::Madcrash => match addr {
                0x0000..=0x9FFF => self.sub_rom[usize::from(addr)],
                0xC000..=0xC7FF => self.fg_videoram[usize::from(addr - 0xC000)],
                0xC800..=0xCFFF => self.sharedram2[usize::from(addr - 0xC800)],
                0xD000..=0xD7FF => self.tx_videoram[usize::from(addr - 0xD000)],
                0xE000..=0xE7FF => self.spriteram[usize::from(addr - 0xE000)],
                0xF000..=0xF7FF => self.bg_videoram[usize::from(addr - 0xF000)],
                0xF800..=0xFFFF => self.sharedram[usize::from(addr - 0xF800)],
                _ => 0xFF,
            },
            MemMapKind::Madcrush => match addr {
                0x0000..=0x9FFF => self.sub_rom[usize::from(addr)],
                0xC000..=0xC7FF => self.spriteram[usize::from(addr - 0xC000)],
                0xC800..=0xCFFF => self.sharedram2[usize::from(addr - 0xC800)],
                0xD000..=0xD7FF => self.fg_videoram[usize::from(addr - 0xD000)],
                0xE000..=0xE7FF => self.bg_videoram[usize::from(addr - 0xE000)],
                0xE800..=0xEFFF => self.sharedram[usize::from(addr - 0xE800)],
                0xF000..=0xF7FF => self.tx_videoram[usize::from(addr - 0xF000)],
                _ => 0xFF,
            },
            MemMapKind::Jcross => match addr {
                0x0000..=0x7FFF => self.sub_rom[usize::from(addr)],
                0xA700 => {
                    self.set_main_nmi(true);
                    0xFF
                }
                0xC000..=0xC7FF => self.spriteram[usize::from(addr - 0xC000)],
                0xC800..=0xD7FF => self.bg_videoram[usize::from(addr - 0xC800)],
                0xE000..=0xE7FF => self.tx_videoram[usize::from(addr - 0xE000)],
                _ => 0xFF,
            },
            MemMapKind::Sgladiat => match addr {
                0x0000..=0x7FFF => self.sub_rom[usize::from(addr)],
                0xA000 => {
                    self.set_main_nmi(true);
                    0xFF
                }
                0xC000..=0xC7FF => self.spriteram[usize::from(addr - 0xC000)],
                0xC800..=0xCFFF => self.bg_videoram[usize::from(addr - 0xC800)],
                0xE000..=0xE7FF => self.tx_videoram[usize::from(addr - 0xE000)],
                _ => 0xFF,
            },
            MemMapKind::Hal21 => match addr {
                0x0000..=0x9FFF => self.sub_rom[usize::from(addr)],
                0xC000..=0xC7FF => self.spriteram[usize::from(addr - 0xC000)],
                0xD000..=0xDFFF => self.bg_videoram[usize::from(addr - 0xD000)],
                0xE800..=0xEFFF => self.tx_videoram[usize::from(addr - 0xE800)],
                _ => 0xFF,
            },
            MemMapKind::Aso => match addr {
                0x0000..=0xBFFF => self.sub_rom[usize::from(addr)],
                0xC000 => {
                    self.set_main_nmi(true);
                    0xFF
                }
                0xC800..=0xCFFF => self.sharedram[usize::from(addr - 0xC800)],
                0xD000..=0xD7FF => self.spriteram[usize::from(addr - 0xD000)],
                0xD800..=0xE7FF => self.bg_videoram[usize::from(addr - 0xD800)],
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)],
                _ => 0xFF,
            },
            MemMapKind::Tnk3 | MemMapKind::Countryc => match addr {
                0x0000..=0xBFFF => self.sub_rom[usize::from(addr)],
                0xC000 | 0xC700 => {
                    self.set_main_nmi(true);
                    0xFF
                }
                0xC800..=0xCFFF => self.spriteram[usize::from(addr - 0xC800)],
                0xD000..=0xEFFF => self.bg_videoram[usize::from(addr - 0xD000)],
                0xF000..=0xF7FF => self.extra_ram[usize::from(addr - 0xF000)],
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)],
                _ => 0xFF,
            },
            MemMapKind::Ikari => match addr {
                0x0000..=0xBFFF => self.sub_rom[usize::from(addr)],
                0xC000 => {
                    self.set_main_nmi(true);
                    0xFF
                }
                0xCE00 => self.hardflags_check8(0),
                0xCE20 => self.hardflags_check8(1),
                0xCE40 => self.hardflags_check8(2),
                0xCE60 => self.hardflags_check8(3),
                0xCE80 => self.hardflags_check8(4),
                0xCEA0 => self.hardflags_check8(5),
                0xCEE0 => self.hardflags7_r(),
                0xD000..=0xDFFF => self.bg_videoram[usize::from(addr & 0x07FF)],
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)],
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)],
                _ => 0xFF,
            },
            MemMapKind::Bermudat => match addr {
                0x0000..=0xBFFF => self.sub_rom[usize::from(addr)],
                0xC700 => {
                    self.set_main_nmi(true);
                    0xFF
                }
                0xD000..=0xD7FF => self.bg_videoram[usize::from(addr - 0xD000)],
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)],
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)],
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)],
                _ => 0xFF,
            },
            MemMapKind::Gwar | MemMapKind::Chopper1 => match addr {
                0x0000..=0xBFFF => self.sub_rom[usize::from(addr)],
                0xC000 => {
                    self.set_main_nmi(true);
                    0xFF
                }
                0xD000..=0xD7FF => self.bg_videoram[usize::from(addr - 0xD000)],
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)],
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)],
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)],
                _ => 0xFF,
            },
            MemMapKind::Gwara => match addr {
                0x0000..=0xBFFF => self.sub_rom[usize::from(addr)],
                0xC000 => {
                    self.set_main_nmi(true);
                    0xFF
                }
                0xC800..=0xCFFF => self.tx_videoram[usize::from(addr - 0xC800)],
                0xD000..=0xD7FF => self.bg_videoram[usize::from(addr - 0xD000)],
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)],
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)],
                _ => 0xFF,
            },
            MemMapKind::Tdfever => match addr {
                0x0000..=0xBFFF => self.sub_rom[usize::from(addr)],
                0xC000 | 0xC700 => {
                    self.set_main_nmi(true);
                    0xFF
                }
                0xD000..=0xD7FF => self.bg_videoram[usize::from(addr - 0xD000)],
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)],
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)],
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)],
                _ => 0xFF,
            },
        }
    }

    fn sub_write(&mut self, addr: u16, val: u8) {
        match self.spec.mem_map {
            MemMapKind::Marvins => match addr {
                0x8700 => self.set_sub_nmi(false),
                0xC000..=0xCFFF => self.spriteram[usize::from(addr - 0xC000)] = val,
                0xD000..=0xD7FF => self.fg_videoram[usize::from(addr - 0xD000)] = val,
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)] = val,
                0xE000..=0xE7FF => self.bg_videoram[usize::from(addr - 0xE000)] = val,
                0xE800..=0xEFFF => self.sharedram2[usize::from(addr - 0xE800)] = val,
                0xF000..=0xF7FF => self.tx_videoram[usize::from(addr - 0xF000)] = val,
                0xF800 => self.sp16_scrolly = (self.sp16_scrolly & !0xFF) | i32::from(val),
                0xF900 => self.sp16_scrollx = (self.sp16_scrollx & !0xFF) | i32::from(val),
                0xFA00 => self.fg_scrolly = (self.fg_scrolly & !0xFF) | i32::from(val),
                0xFB00 => self.fg_scrollx = (self.fg_scrollx & !0xFF) | i32::from(val),
                0xFC00 => self.bg_scrolly = (self.bg_scrolly & !0xFF) | i32::from(val),
                0xFD00 => self.bg_scrollx = (self.bg_scrollx & !0xFF) | i32::from(val),
                0xFE00 => self.sprite_split_point = val,
                0xFF00 => self.marvins_scroll_msb_w(val),
                _ => {}
            },
            MemMapKind::Madcrash => match addr {
                0x8700 | 0xA000 => self.set_sub_nmi(false),
                0xC000..=0xC7FF => self.fg_videoram[usize::from(addr - 0xC000)] = val,
                0xC800..=0xCFFF => self.sharedram2[usize::from(addr - 0xC800)] = val,
                0xD000..=0xD7FF => self.tx_videoram[usize::from(addr - 0xD000)] = val,
                0xD800 => self.bg_scrolly = (self.bg_scrolly & !0xFF) | i32::from(val),
                0xD900 => self.bg_scrollx = (self.bg_scrollx & !0xFF) | i32::from(val),
                0xDA00 => self.sprite_split_point = val,
                0xDB00 => self.marvins_scroll_msb_w(val),
                0xDC00 => self.sp16_scrolly = (self.sp16_scrolly & !0xFF) | i32::from(val),
                0xDD00 => self.sp16_scrollx = (self.sp16_scrollx & !0xFF) | i32::from(val),
                0xDE00 => self.fg_scrolly = (self.fg_scrolly & !0xFF) | i32::from(val),
                0xDF00 => self.fg_scrollx = (self.fg_scrollx & !0xFF) | i32::from(val),
                0xE000..=0xE7FF => self.spriteram[usize::from(addr - 0xE000)] = val,
                0xF000..=0xF7FF => self.bg_videoram[usize::from(addr - 0xF000)] = val,
                0xF800..=0xFFFF => self.sharedram[usize::from(addr - 0xF800)] = val,
                _ => {}
            },
            MemMapKind::Madcrush => match addr {
                0xA000 => self.set_sub_nmi(false),
                0xC000..=0xC7FF => self.spriteram[usize::from(addr - 0xC000)] = val,
                0xC800..=0xC8FF => self.marvins_palette_bank_w(val),
                0xC900..=0xCFFF => self.sharedram2[usize::from(addr - 0xC800)] = val,
                0xD000..=0xD7FF => self.fg_videoram[usize::from(addr - 0xD000)] = val,
                0xE000..=0xE7FF => self.bg_videoram[usize::from(addr - 0xE000)] = val,
                0xE800..=0xEFFF => self.sharedram[usize::from(addr - 0xE800)] = val,
                0xF000..=0xF7FF => self.tx_videoram[usize::from(addr - 0xF000)] = val,
                0xF800 => self.sp16_scrolly = (self.sp16_scrolly & !0xFF) | i32::from(val),
                0xF900 => self.sp16_scrollx = (self.sp16_scrollx & !0xFF) | i32::from(val),
                0xFA00 => self.fg_scrolly = (self.fg_scrolly & !0xFF) | i32::from(val),
                0xFB00 => self.fg_scrollx = (self.fg_scrollx & !0xFF) | i32::from(val),
                0xFC00 => self.bg_scrolly = (self.bg_scrolly & !0xFF) | i32::from(val),
                0xFD00 => self.bg_scrollx = (self.bg_scrollx & !0xFF) | i32::from(val),
                0xFE00 => self.sprite_split_point = val,
                0xFF00 => self.marvins_scroll_msb_w(val),
                _ => {}
            },
            MemMapKind::Jcross => match addr {
                0xA700 => self.set_sub_nmi(false),
                0xC000..=0xC7FF => self.spriteram[usize::from(addr - 0xC000)] = val,
                0xC800..=0xD7FF => self.bg_videoram[usize::from(addr - 0xC800)] = val,
                0xE000..=0xE7FF => self.tx_videoram[usize::from(addr - 0xE000)] = val,
                _ => {}
            },
            MemMapKind::Sgladiat => match addr {
                0xA000 => self.set_sub_nmi(false),
                0xA600 => self.sgladiat_flipscreen_w(val),
                0xC000..=0xC7FF => self.spriteram[usize::from(addr - 0xC000)] = val,
                0xC800..=0xCFFF => self.bg_videoram[usize::from(addr - 0xC800)] = val,
                0xDB00 => self.sgladiat_scroll_msb_w(val),
                0xDC00 => self.sp16_scrolly = (self.sp16_scrolly & !0xFF) | i32::from(val),
                0xDD00 => self.sp16_scrollx = (self.sp16_scrollx & !0xFF) | i32::from(val),
                0xDE00 => self.bg_scrolly = (self.bg_scrolly & !0xFF) | i32::from(val),
                0xDF00 => self.bg_scrollx = (self.bg_scrollx & !0xFF) | i32::from(val),
                0xE000..=0xE7FF => self.tx_videoram[usize::from(addr - 0xE000)] = val,
                _ => {}
            },
            MemMapKind::Hal21 => match addr {
                0xA000 => self.set_sub_nmi(false),
                0xC000..=0xC7FF => self.spriteram[usize::from(addr - 0xC000)] = val,
                0xD000..=0xDFFF => self.bg_videoram[usize::from(addr - 0xD000)] = val,
                0xE800..=0xEFFF => self.tx_videoram[usize::from(addr - 0xE800)] = val,
                _ => {}
            },
            MemMapKind::Aso => match addr {
                0xC000 => self.set_sub_nmi(false),
                0xC800..=0xCFFF => self.sharedram[usize::from(addr - 0xC800)] = val,
                0xD000..=0xD7FF => self.spriteram[usize::from(addr - 0xD000)] = val,
                0xD800..=0xE7FF => self.bg_videoram[usize::from(addr - 0xD800)] = val,
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)] = val,
                _ => {}
            },
            MemMapKind::Tnk3 | MemMapKind::Countryc => match addr {
                0xC000 | 0xC700 => self.set_sub_nmi(false),
                0xC800..=0xCFFF => self.spriteram[usize::from(addr - 0xC800)] = val,
                0xD000..=0xEFFF => self.bg_videoram[usize::from(addr - 0xD000)] = val,
                0xF000..=0xF7FF => self.extra_ram[usize::from(addr - 0xF000)] = val,
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)] = val,
                _ => {}
            },
            MemMapKind::Ikari => match addr {
                0xC000 => self.set_sub_nmi(false),
                0xC980 => self.ikari_unknown_video_w(val),
                0xCC00 => self.hf_posy = (self.hf_posy & !0xFF) | i32::from(val),
                0xCC80 => self.hf_posx = (self.hf_posx & !0xFF) | i32::from(val),
                0xCD80 => {
                    self.hf_posx = (self.hf_posx & 0xFF) | ((i32::from(val) & 0x80) << 1);
                    self.hf_posy = (self.hf_posy & 0xFF) | ((i32::from(val) & 0x40) << 2);
                }
                0xD000..=0xDFFF => self.bg_videoram[usize::from(addr & 0x07FF)] = val,
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)] = val,
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)] = val,
                _ => {}
            },
            MemMapKind::Bermudat => match addr {
                0xC700 => self.set_sub_nmi(false),
                0xC800 => self.bg_scrolly = (self.bg_scrolly & !0xFF) | i32::from(val),
                0xC840 => self.bg_scrollx = (self.bg_scrollx & !0xFF) | i32::from(val),
                0xC880 => self.gwara_videoattrs_w(val),
                0xC8C0 => self.gwar_tx_bank_w(val),
                0xC900 => self.sp16_scrolly = (self.sp16_scrolly & !0xFF) | i32::from(val),
                0xC940 => self.sp16_scrollx = (self.sp16_scrollx & !0xFF) | i32::from(val),
                0xC980 => self.sp32_scrolly = (self.sp32_scrolly & !0xFF) | i32::from(val),
                0xC9C0 => self.sp32_scrollx = (self.sp32_scrollx & !0xFF) | i32::from(val),
                0xCA80 => self.ikari_sp_scroll_msb_w(val),
                0xD000..=0xD7FF => self.bg_videoram[usize::from(addr - 0xD000)] = val,
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)] = val,
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)] = val,
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)] = val,
                _ => {}
            },
            MemMapKind::Gwar | MemMapKind::Chopper1 => match addr {
                0xC000 => self.set_sub_nmi(false),
                0xC8C0 => self.gwar_tx_bank_w(val),
                0xD000..=0xD7FF => self.bg_videoram[usize::from(addr - 0xD000)] = val,
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)] = val,
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)] = val,
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)] = val,
                _ => {}
            },
            MemMapKind::Gwara => match addr {
                0xC000 => self.set_sub_nmi(false),
                0xC800..=0xCFFF => self.tx_videoram[usize::from(addr - 0xC800)] = val,
                0xD000..=0xD7FF => self.bg_videoram[usize::from(addr - 0xD000)] = val,
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)] = val,
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)] = val,
                0xF8C0 => self.gwar_tx_bank_w(val),
                _ => {}
            },
            MemMapKind::Tdfever => match addr {
                0xC000 | 0xC700 => self.set_sub_nmi(false),
                0xC8C0 => self.gwar_tx_bank_w(val),
                0xD000..=0xD7FF => self.bg_videoram[usize::from(addr - 0xD000)] = val,
                0xD800..=0xDFFF => self.sharedram[usize::from(addr - 0xD800)] = val,
                0xE000..=0xF7FF => self.spriteram[usize::from(addr - 0xE000)] = val,
                0xF800..=0xFFFF => self.tx_videoram[usize::from(addr - 0xF800)] = val,
                _ => {}
            },
        }
    }

    // Audio Z80 memory & port access.
    fn audio_read(&mut self, addr: u16) -> u8 {
        match self.spec.sound {
            SoundKind::MarvinsAyWave => match addr {
                0x0000..=0x3FFF => self.audio_rom[usize::from(addr)],
                0x4000 => {
                    self.soundlatch_pending = false;
                    self.soundlatch
                }
                0xA000 => {
                    self.set_audio_nmi(false);
                    0xFF
                }
                0xE000..=0xE7FF => self.audio_ram[usize::from(addr - 0xE000)],
                _ => 0xFF,
            },
            SoundKind::JcrossAy | SoundKind::Hal21Ay => match addr {
                0x0000..=0x3FFF => self.audio_rom[usize::from(addr)],
                0x8000..=0x87FF => self.audio_ram[usize::from(addr - 0x8000)],
                0xA000 => self.sgladiat_soundlatch_r(),
                0xC000 => self.sgladiat_sound_nmi_ack_r(),
                _ => 0xFF,
            },
            SoundKind::Tnk3Ym3526 => match addr {
                0x0000..=0x7FFF => self.audio_rom[usize::from(addr)],
                0x8000..=0x87FF => self.audio_ram[usize::from(addr - 0x8000)],
                0xA000 => self.soundlatch,
                0xC000 => {
                    self.soundlatch = 0;
                    self.sound_status &= !4;
                    self.refresh_opl_audio_irq();
                    0xFF
                }
                0xE000..=0xE001 => {
                    self.ym1.as_ref().map_or(0xFF, |ym| ym.read_port((addr & 1) as u8))
                }
                0xE004 => {
                    self.sound_status &= !8;
                    self.refresh_opl_audio_irq();
                    0xFF
                }
                0xE006 => {
                    self.sound_status &= !1;
                    self.refresh_opl_audio_irq();
                    0xFF
                }
                _ => 0xFF,
            },
            SoundKind::AsoYm3526 => match addr {
                0x0000..=0xBFFF => self.audio_rom[usize::from(addr)],
                0xC000..=0xC7FF => self.audio_ram[usize::from(addr - 0xC000)],
                0xD000 => self.soundlatch,
                0xE000 => {
                    self.soundlatch = 0;
                    self.sound_status &= !4;
                    self.refresh_opl_audio_irq();
                    0xFF
                }
                0xF000..=0xF001 => {
                    self.ym1.as_ref().map_or(0xFF, |ym| ym.read_port((addr & 1) as u8))
                }
                0xF004 => {
                    self.sound_status &= !8;
                    self.refresh_opl_audio_irq();
                    0xFF
                }
                0xF006 => {
                    self.sound_status &= !1;
                    self.refresh_opl_audio_irq();
                    0xFF
                }
                _ => 0xFF,
            },
            SoundKind::DualYm3526
            | SoundKind::Ym3812Only
            | SoundKind::Ym3526Y8950
            | SoundKind::Ym3812Y8950
            | SoundKind::Y8950Only => match addr {
                0x0000..=0xBFFF => self.audio_rom[usize::from(addr)],
                0xC000..=0xCFFF => self.audio_ram[usize::from(addr - 0xC000)],
                0xE000 => self.soundlatch,
                0xE800 => self.ym1.as_ref().map_or(0xFF, Opl::read_status),
                0xF000 => self.ym2.as_ref().map_or(0xFF, Opl::read_status),
                0xF800 => self.sound_status,
                _ => 0xFF,
            },
        }
    }

    fn audio_write(&mut self, addr: u16, val: u8) {
        match self.spec.sound {
            SoundKind::MarvinsAyWave => match addr {
                0x8000 => self.ay1_addr = val,
                0x8001 => self.ay1.write(self.ay1_addr, val),
                0x8002..=0x8007 => self.snkwave.write(addr - 0x8002, val),
                0x8008 => self.ay2_addr = val,
                0x8009 => self.ay2.write(self.ay2_addr, val),
                0xE000..=0xE7FF => self.audio_ram[usize::from(addr - 0xE000)] = val,
                _ => {}
            },
            SoundKind::JcrossAy => match addr {
                0x8000..=0x87FF => self.audio_ram[usize::from(addr - 0x8000)] = val,
                0xE000 => self.ay1_addr = val,
                0xE001 => self.ay1.write(self.ay1_addr, val),
                0xE004 => self.ay2_addr = val,
                0xE005 => self.ay2.write(self.ay2_addr, val),
                _ => {}
            },
            SoundKind::Hal21Ay => match addr {
                0x8000..=0x87FF => self.audio_ram[usize::from(addr - 0x8000)] = val,
                0xE000 => self.ay1_addr = val,
                0xE001 => self.ay1.write(self.ay1_addr, val),
                0xE008 => self.ay2_addr = val,
                0xE009 => self.ay2.write(self.ay2_addr, val),
                _ => {}
            },
            SoundKind::Tnk3Ym3526 => match addr {
                0x8000..=0x87FF => self.audio_ram[usize::from(addr - 0x8000)] = val,
                0xE000..=0xE001 => {
                    if let Some(ref mut ym) = self.ym1 {
                        ym.write_port((addr & 1) as u8, val);
                    }
                    self.poll_opl_irqs();
                }
                _ => {}
            },
            SoundKind::AsoYm3526 => match addr {
                0xC000..=0xC7FF => self.audio_ram[usize::from(addr - 0xC000)] = val,
                0xF000..=0xF001 => {
                    if let Some(ref mut ym) = self.ym1 {
                        ym.write_port((addr & 1) as u8, val);
                    }
                    self.poll_opl_irqs();
                }
                _ => {}
            },
            SoundKind::DualYm3526
            | SoundKind::Ym3812Only
            | SoundKind::Ym3526Y8950
            | SoundKind::Ym3812Y8950
            | SoundKind::Y8950Only => match addr {
                0xC000..=0xCFFF => self.audio_ram[usize::from(addr - 0xC000)] = val,
                0xE800 => {
                    if let Some(ref mut ym) = self.ym1 {
                        ym.write_port(0, val);
                    }
                }
                0xEC00 => {
                    if let Some(ref mut ym) = self.ym1 {
                        ym.write_port(1, val);
                    }
                    self.poll_opl_irqs();
                }
                0xF000 => {
                    if let Some(ref mut ym) = self.ym2 {
                        ym.write_port(0, val);
                    }
                }
                0xF400 => {
                    if let Some(ref mut ym) = self.ym2 {
                        ym.write_port(1, val);
                    }
                    self.poll_opl_irqs();
                }
                0xF800 => self.sound_status_w(val),
                _ => {}
            },
        }
    }

    fn audio_io_read(&mut self, port: u16) -> u8 {
        if self.spec.sound == SoundKind::JcrossAy && (port & 0xFF) == 0 {
            self.audio_irq_line = false;
        }
        0xFF
    }
}

struct MainBus<'a>(&'a mut SnkHw);
impl Z80Bus for MainBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.main_read(address)
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.0.main_write(address, value);
    }
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }
    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.main_irq_pending
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.main_irq_pending = false;
        0xFF
    }
    fn nmi(&mut self, _at: u64) -> bool {
        let e = self.0.main_nmi_edge;
        self.0.main_nmi_edge = false;
        e
    }
    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.main_nmi_edge { at } else { u64::MAX }
    }
}

struct SubBus<'a>(&'a mut SnkHw);
impl Z80Bus for SubBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.sub_read(address)
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.0.sub_write(address, value);
    }
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }
    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.sub_irq_pending
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.sub_irq_pending = false;
        0xFF
    }
    fn nmi(&mut self, _at: u64) -> bool {
        let e = self.0.sub_nmi_edge;
        self.0.sub_nmi_edge = false;
        e
    }
    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.sub_nmi_edge { at } else { u64::MAX }
    }
}

struct AudioBus<'a>(&'a mut SnkHw);
impl Z80Bus for AudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.audio_read(address)
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.0.audio_write(address, value);
    }
    fn input(&mut self, port: u16, _at: u64) -> u8 {
        self.0.audio_io_read(port)
    }
    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.audio_irq_line || self.0.audio_irq_hold
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.audio_irq_hold = false;
        0xFF
    }
    fn nmi(&mut self, _at: u64) -> bool {
        let e = self.0.audio_nmi_edge;
        self.0.audio_nmi_edge = false;
        e
    }
    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.audio_nmi_edge { at } else { u64::MAX }
    }
}

/// Complete SNK Pre-NeoGeo Triple-Z80 arcade board driver instance.
pub struct SnkBoard {
    desc: &'static RomSetDesc,
    hw: SnkHw,
    main_cpu: Z80Cpu,
    sub_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,

    // Decoded video assets.
    palette: [[u8; 4]; 0x400],
    tx_gfx: GfxBank,
    fg_gfx: GfxBank,
    bg_gfx: GfxBank,
    sp16_gfx: GfxBank,
    sp32_gfx: GfxBank,

    // Framebuffer & indexed working buffer for hardware shadows.
    screen_w: usize,
    screen_h: usize,
    vis_y_off: i32,
    pen_fb: Vec<u16>,
    fb: Framebuffer,

    // Deterministic audio & timer fractional accumulators.
    audio_timer_acc: f64,
    opl_sample_acc: f64,
    ay_sample_acc: f64,
    wave_sample_acc: f64,
    out_sample_acc: f64,
    ym1_buf: Vec<i16>,
    ym2_buf: Vec<i16>,
    ay_buf: Vec<i16>,
    wave_buf: Vec<i16>,
    mixer: AudioMixer,
}

impl SnkBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let spec = spec_for(desc.shortname);

        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        main_rom.resize(0x10000, 0);
        let mut sub_rom = rom_set.require_region("sub")?.to_vec();
        sub_rom.resize(0x10000, 0);
        let mut audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        audio_rom.resize(0x10000, 0);
        let adpcm_rom = rom_set.region("ym2").unwrap_or(&[]).to_vec();
        let proms = rom_set.require_region("proms")?;
        let palette = build_palette(proms, spec.rgb444_proms);

        let tx_raw = rom_set.require_region("tx_tiles")?;
        let tx_gfx = GfxBank::decode_packed_lsb(tx_raw, 8, 8);

        let fg_gfx = rom_set
            .region("fg_tiles")
            .map_or_else(|| GfxBank::empty(8, 8), |r| GfxBank::decode_packed_lsb(r, 8, 8));

        let bg_raw = rom_set.require_region("bg_tiles")?;
        let bg_is_16 = matches!(
            spec.video,
            VideoKind::Ikari | VideoKind::Gwar | VideoKind::Psychos | VideoKind::Tdfever
        );
        let bg_gfx = if bg_is_16 {
            GfxBank::decode_packed_lsb(bg_raw, 16, 16)
        } else {
            GfxBank::decode_packed_lsb(bg_raw, 8, 8)
        };

        let sp_is_4bpp =
            matches!(spec.video, VideoKind::Gwar | VideoKind::Psychos | VideoKind::Tdfever);

        let sp16_gfx = if let Some(raw) = rom_set.region("sp16_tiles") {
            let mut data = raw.to_vec();
            if spec.aso_sp16_swap {
                // Swap the two 0x4000 halves in each 0x8000 chip (MAME ROM_CONTINUE).
                for chunk in data.as_chunks_mut::<0x8000>().0 {
                    let (lo, hi) = chunk.split_at_mut(0x4000);
                    lo.swap_with_slice(hi);
                }
            }
            if sp_is_4bpp {
                GfxBank::decode_sprites_4bpp(&data, 16)
            } else {
                GfxBank::decode_sprites_3bpp(&data, 16)
            }
        } else {
            GfxBank::empty(16, 16)
        };

        let sp32_gfx = if let Some(raw) = rom_set.region("sp32_tiles") {
            if sp_is_4bpp {
                GfxBank::decode_sprites_4bpp(raw, 32)
            } else {
                GfxBank::decode_sprites_3bpp(raw, 32)
            }
        } else {
            GfxBank::empty(32, 32)
        };

        let (ym1, ym2) = match spec.sound {
            SoundKind::MarvinsAyWave | SoundKind::JcrossAy | SoundKind::Hal21Ay => (None, None),
            SoundKind::Tnk3Ym3526 | SoundKind::AsoYm3526 => (Some(Opl::ym3526()), None),
            SoundKind::DualYm3526 => (Some(Opl::ym3526()), Some(Opl::ym3526())),
            SoundKind::Ym3812Only => (Some(Opl::ym3812()), None),
            SoundKind::Ym3526Y8950 => (Some(Opl::ym3526()), Some(Opl::y8950())),
            SoundKind::Ym3812Y8950 => (Some(Opl::ym3812()), Some(Opl::y8950())),
            SoundKind::Y8950Only => (None, Some(Opl::y8950())),
        };

        let screen_w = desc.screen.width as usize;
        let screen_h = desc.screen.height as usize;
        let vis_y_off = if screen_w == 288 { 8 } else { 0 };

        let hw = SnkHw {
            spec,
            config: *config,
            input: FrameInput::default(),
            main_rom,
            sub_rom,
            audio_rom,
            adpcm_rom,
            spriteram: vec![0; 0x1800],
            bg_videoram: vec![0; 0x2000],
            fg_videoram: vec![0; 0x800],
            tx_videoram: vec![0; 0x800],
            sharedram: vec![0; 0x800],
            sharedram2: vec![0; 0x800],
            extra_ram: vec![0; 0x800],
            audio_ram: vec![0; 0x1000],
            main_irq_pending: false,
            sub_irq_pending: false,
            main_nmi_line: false,
            main_nmi_edge: false,
            sub_nmi_line: false,
            sub_nmi_edge: false,
            audio_irq_line: false,
            audio_irq_hold: false,
            audio_nmi_line: false,
            audio_nmi_edge: false,
            soundlatch: 0,
            soundlatch_pending: false,
            sound_status: 0,
            prev_ym1_irq: false,
            prev_ym2_irq: false,
            ay1: Ym2149::ay38910(),
            ay2: Ym2149::ay38910(),
            ay1_addr: 0,
            ay2_addr: 0,
            snkwave: SnkWave::new(),
            ym1,
            ym2,
            flip_screen: false,
            bg_scrollx: 0,
            bg_scrolly: 0,
            fg_scrollx: 0,
            fg_scrolly: 0,
            sp16_scrollx: 0,
            sp16_scrolly: 0,
            sp32_scrollx: 0,
            sp32_scrolly: 0,
            sprite_split_point: 0,
            tx_tile_offset: 0,
            bg_tile_offset: 0,
            tx_pal_offset: 0,
            fg_pal_offset: 0,
            bg_pal_offset: 0,
            hf_posx: 0,
            hf_posy: 0,
            tc16_posx: 0,
            tc16_posy: 0,
            tc32_posx: 0,
            tc32_posy: 0,
            rotary: [Rotary::default(); 2],
            facing: facing_of(desc.shortname),
            gwar_last_val: [0; 2],
            gwar_cp_count: [0; 2],
            dial_pos: [0; 4],
            countryc_tb_sel: 0,
            tb_x: [0; 2],
            tb_y: [0; 2],
        };

        let mut board = Self {
            desc,
            hw,
            main_cpu: crate::z80::power_on(),
            sub_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            palette,
            tx_gfx,
            fg_gfx,
            bg_gfx,
            sp16_gfx,
            sp32_gfx,
            screen_w,
            screen_h,
            vis_y_off,
            pen_fb: vec![0; screen_w * screen_h],
            fb: Framebuffer::new(desc.screen.width, desc.screen.height),
            audio_timer_acc: 0.0,
            opl_sample_acc: 0.0,
            ay_sample_acc: 0.0,
            wave_sample_acc: 0.0,
            out_sample_acc: 0.0,
            ym1_buf: Vec::with_capacity(1024),
            ym2_buf: Vec::with_capacity(1024),
            ay_buf: Vec::with_capacity(1200),
            wave_buf: Vec::with_capacity(600),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        board.reset();
        Ok(board)
    }

    fn step_sound_slice(&mut self, slice_sec: f64, render_audio: bool) {
        match self.hw.spec.sound {
            SoundKind::MarvinsAyWave => {
                // Periodic NMI at 4MHz / 0x4000 (~244.140625 Hz).
                self.audio_timer_acc += slice_sec * (4_000_000.0 / 16384.0);
                while self.audio_timer_acc >= 1.0 {
                    self.audio_timer_acc -= 1.0;
                    self.hw.set_audio_nmi(true);
                }

                self.ay_sample_acc += slice_sec * AY_SAMPLE_HZ;
                let ay_n = self.ay_sample_acc as usize;
                self.ay_sample_acc -= ay_n as f64;
                for _ in 0..ay_n {
                    let mut sum = 0.0f32;
                    for _ in 0..4 {
                        self.hw.ay1.clock_many(8);
                        self.hw.ay2.clock_many(8);
                        if render_audio {
                            sum += self.hw.ay1.output() + self.hw.ay2.output();
                        }
                    }
                    if render_audio {
                        let s = (sum * 0.25 * 5_000.0) as i16;
                        self.ay_buf.push(s);
                    }
                }

                self.wave_sample_acc += slice_sec * SNKWAVE_NATIVE_HZ;
                let w_n = self.wave_sample_acc as usize;
                self.wave_sample_acc -= w_n as f64;
                for _ in 0..w_n {
                    let s = self.hw.snkwave.step_sample();
                    if render_audio {
                        self.wave_buf.push(s);
                    }
                }
            }
            SoundKind::JcrossAy | SoundKind::Hal21Ay => {
                let irq_hz = if self.hw.spec.sound == SoundKind::Hal21Ay { 220.0 } else { 244.0 };
                self.audio_timer_acc += slice_sec * irq_hz;
                while self.audio_timer_acc >= 1.0 {
                    self.audio_timer_acc -= 1.0;
                    if self.hw.spec.sound == SoundKind::Hal21Ay {
                        self.hw.audio_irq_hold = true;
                    } else {
                        self.hw.audio_irq_line = true;
                    }
                }

                self.ay_sample_acc += slice_sec * AY_SAMPLE_HZ;
                let ay_n = self.ay_sample_acc as usize;
                self.ay_sample_acc -= ay_n as f64;
                for _ in 0..ay_n {
                    let mut sum = 0.0f32;
                    for _ in 0..4 {
                        self.hw.ay1.clock_many(8);
                        self.hw.ay2.clock_many(8);
                        if render_audio {
                            sum += self.hw.ay1.output() + self.hw.ay2.output();
                        }
                    }
                    if render_audio {
                        let s = (sum * 0.25 * 5_000.0) as i16;
                        self.ay_buf.push(s);
                    }
                }
            }
            SoundKind::Tnk3Ym3526
            | SoundKind::AsoYm3526
            | SoundKind::DualYm3526
            | SoundKind::Ym3812Only
            | SoundKind::Ym3526Y8950
            | SoundKind::Ym3812Y8950
            | SoundKind::Y8950Only => {
                self.opl_sample_acc += slice_sec * OPL_NATIVE_HZ;
                let n = self.opl_sample_acc as usize;
                self.opl_sample_acc -= n as f64;
                for _ in 0..n {
                    if let Some(ref mut ym1) = self.hw.ym1 {
                        if render_audio {
                            self.ym1_buf.push(ym1.step_sample());
                        } else {
                            ym1.step_timers_only(1);
                        }
                    }
                    if let Some(ref mut ym2) = self.hw.ym2 {
                        if render_audio {
                            self.ym2_buf.push(ym2.step_sample_with_rom(&self.hw.adpcm_rom));
                        } else {
                            ym2.step_timers_only(1);
                        }
                    }
                    self.hw.poll_opl_irqs();
                }
            }
        }
    }

    // =========================================================================
    // Video Rendering (faithful port of MAME `src/mame/snk/snk_v.cpp`)
    // =========================================================================

    fn effective_scroll(
        scroll: i32,
        d: i32,
        d_flipped: i32,
        tm_size: i32,
        screen_size: i32,
        flipped: bool,
    ) -> i32 {
        let val = if !flipped { d - scroll } else { screen_size - tm_size - (d_flipped - scroll) };
        val.rem_euclid(tm_size)
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tilemap_8x8<F>(
        &mut self,
        cols: usize,
        rows: usize,
        scrollx: i32,
        scrolly: i32,
        dx: i32,
        dx_flip: i32,
        dy: i32,
        dy_flip: i32,
        transparent_pen: Option<u8>,
        gfx_is_fg: bool,
        get_tile: F,
    ) where
        F: Fn(&SnkHw, usize, usize) -> (usize, u16, bool),
    {
        let tm_w = (cols * 8) as i32;
        let tm_h = (rows * 8) as i32;
        let screen_full_h = if self.screen_w == 288 { 224 } else { self.screen_h as i32 };
        let flipped = self.hw.flip_screen;
        let xpos =
            Self::effective_scroll(scrollx, dx, dx_flip, tm_w, self.screen_w as i32, flipped);
        let ypos = Self::effective_scroll(scrolly, dy, dy_flip, tm_h, screen_full_h, flipped);
        let gfx = if gfx_is_fg { &self.fg_gfx } else { &self.bg_gfx };

        for fb_y in 0..self.screen_h {
            let sy = (fb_y as i32) + self.vis_y_off;
            let mut ty = (sy - ypos).rem_euclid(tm_h);
            if flipped {
                ty = tm_h - 1 - ty;
            }
            let row = (ty as usize) >> 3;
            let py = (ty as usize) & 7;
            let row_off = fb_y * self.screen_w;

            for fb_x in 0..self.screen_w {
                let sx = fb_x as i32;
                let mut tx = (sx - xpos).rem_euclid(tm_w);
                if flipped {
                    tx = tm_w - 1 - tx;
                }
                let col = (tx as usize) >> 3;
                let px = (tx as usize) & 7;
                let (code, pal_base, force_opaque) = get_tile(&self.hw, col, row);
                if let Some(tile) = gfx.tile_pixels(code) {
                    let pen = tile[py * 8 + px];
                    if force_opaque || transparent_pen != Some(pen) {
                        self.pen_fb[row_off + fb_x] = (pal_base + u16::from(pen)) & 0x3FF;
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tilemap_16x16_bg<F>(
        &mut self,
        scrollx: i32,
        scrolly: i32,
        dx: i32,
        dx_flip: i32,
        dy: i32,
        dy_flip: i32,
        check_empty: bool,
        get_tile: F,
    ) where
        F: Fn(&SnkHw, usize, usize) -> (usize, u16),
    {
        let tm_w = 512i32;
        let tm_h = 512i32;
        let screen_full_h = if self.screen_w == 288 { 224 } else { self.screen_h as i32 };
        let flipped = self.hw.flip_screen;
        let xpos =
            Self::effective_scroll(scrollx, dx, dx_flip, tm_w, self.screen_w as i32, flipped);
        let ypos = Self::effective_scroll(scrolly, dy, dy_flip, tm_h, screen_full_h, flipped);

        for fb_y in 0..self.screen_h {
            let sy = (fb_y as i32) + self.vis_y_off;
            let mut ty = (sy - ypos).rem_euclid(tm_h);
            if flipped {
                ty = tm_h - 1 - ty;
            }
            let row = (ty as usize) >> 4;
            let py = (ty as usize) & 15;
            let row_off = fb_y * self.screen_w;

            for fb_x in 0..self.screen_w {
                let sx = fb_x as i32;
                let mut tx = (sx - xpos).rem_euclid(tm_w);
                if flipped {
                    tx = tm_w - 1 - tx;
                }
                let col = (tx as usize) >> 4;
                let px = (tx as usize) & 15;
                let (code, pal_base) = get_tile(&self.hw, col, row);
                let pen = if check_empty && code >= self.bg_gfx.count {
                    0x0F
                } else if let Some(tile) = self.bg_gfx.tile_pixels(code) {
                    tile[py * 16 + px]
                } else {
                    0x0F
                };
                self.pen_fb[row_off + fb_x] = (pal_base + u16::from(pen)) & 0x3FF;
            }
        }
    }

    fn draw_tx_layer(&mut self) {
        let wide = self.screen_w == 400;
        let cols = if wide { 50usize } else { 36usize };
        let rows = if wide { 32usize } else { 28usize };
        let tm_w = (cols * 8) as i32;
        let tm_h = (rows * 8) as i32;
        let screen_full_h = 224;
        let dy = if wide { 0 } else { 8 };
        let dy_flip = if wide { 0 } else { 8 };
        let flipped = self.hw.flip_screen;
        let xpos = Self::effective_scroll(0, 0, 0, tm_w, self.screen_w as i32, flipped);
        let ypos = Self::effective_scroll(0, dy, dy_flip, tm_h, screen_full_h, flipped);

        for fb_y in 0..self.screen_h {
            let sy = (fb_y as i32) + self.vis_y_off;
            let mut ty = (sy - ypos).rem_euclid(tm_h);
            if flipped {
                ty = tm_h - 1 - ty;
            }
            let row = (ty as usize) >> 3;
            let py = (ty as usize) & 7;
            let row_off = fb_y * self.screen_w;

            for fb_x in 0..self.screen_w {
                let sx = fb_x as i32;
                let mut tx = (sx - xpos).rem_euclid(tm_w);
                if flipped {
                    tx = tm_w - 1 - tx;
                }
                let col = (tx as usize) >> 3;
                let px = (tx as usize) & 7;

                let (tile_index, pal_base, force_opaque) = if wide {
                    let idx = col * 32 + row;
                    (idx, self.hw.tx_pal_offset, false)
                } else {
                    let c = (col as i32) - 2;
                    let idx = if (c & 0x20) != 0 {
                        0x400 + row + (((c as usize) & 0x1F) << 5)
                    } else {
                        row + ((c as usize) << 5)
                    };
                    let force = (idx & 0x400) != 0;
                    let code_byte = self.hw.tx_videoram[idx & 0x7FF];
                    let pal = if self.hw.spec.video == VideoKind::Ikari {
                        0x180 + self.hw.tx_pal_offset
                    } else {
                        0x180 + (u16::from(code_byte >> 5) << 4)
                    };
                    (idx, pal, force)
                };

                let code =
                    self.hw.tx_tile_offset + usize::from(self.hw.tx_videoram[tile_index & 0x7FF]);
                if let Some(tile) = self.tx_gfx.tile_pixels(code) {
                    let pen = tile[py * 8 + px];
                    if force_opaque || pen != 15 {
                        self.pen_fb[row_off + fb_x] = (pal_base + u16::from(pen)) & 0x3FF;
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn blit_sprite_3bpp(
        pen_fb: &mut [u16],
        screen_w: usize,
        screen_h: usize,
        vis_y_off: i32,
        gfx: &GfxBank,
        tile_number: usize,
        color_base: u16,
        flipx: bool,
        flipy: bool,
        sx: i32,
        sy: i32,
    ) {
        let Some(tile) = gfx.tile_pixels(tile_number) else {
            return;
        };
        let size = gfx.width as i32;
        for py in 0..size {
            let dy = sy + py - vis_y_off;
            if dy < 0 || dy >= screen_h as i32 {
                continue;
            }
            let ty = if flipy { (size - 1 - py) as usize } else { py as usize };
            let dst_row = (dy as usize) * screen_w;
            let src_row = ty * (size as usize);
            for px in 0..size {
                let dx = sx + px;
                if dx < 0 || dx >= screen_w as i32 {
                    continue;
                }
                let tx = if flipx { (size - 1 - px) as usize } else { px as usize };
                let pen = tile[src_row + tx];
                if pen == 7 {
                    continue;
                }
                if pen == 6 {
                    pen_fb[dst_row + (dx as usize)] |= 0x200;
                } else {
                    pen_fb[dst_row + (dx as usize)] = (color_base + u16::from(pen)) & 0x3FF;
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn blit_sprite_4bpp(
        pen_fb: &mut [u16],
        screen_w: usize,
        screen_h: usize,
        gfx: &GfxBank,
        tile_number: usize,
        color_base: u16,
        flipx: bool,
        flipy: bool,
        sx: i32,
        sy: i32,
        shadows: bool,
    ) {
        let Some(tile) = gfx.tile_pixels(tile_number) else {
            return;
        };
        let size = gfx.width as i32;
        for py in 0..size {
            let dy = sy + py;
            if dy < 0 || dy >= screen_h as i32 {
                continue;
            }
            let ty = if flipy { (size - 1 - py) as usize } else { py as usize };
            let dst_row = (dy as usize) * screen_w;
            let src_row = ty * (size as usize);
            for px in 0..size {
                let dx = sx + px;
                if dx < 0 || dx >= screen_w as i32 {
                    continue;
                }
                let tx = if flipx { (size - 1 - px) as usize } else { px as usize };
                let pen = tile[src_row + tx];
                if pen == 15 {
                    continue;
                }
                if shadows && pen == 14 {
                    let dst = &mut pen_fb[dst_row + (dx as usize)];
                    if (0x200..0x300).contains(dst) {
                        *dst += 0x100;
                    }
                } else {
                    pen_fb[dst_row + (dx as usize)] = (color_base + u16::from(pen)) & 0x3FF;
                }
            }
        }
    }

    fn draw_marvins_sprites(&mut self, from: usize, to: usize) {
        let scrollx = self.hw.sp16_scrollx;
        let scrolly = self.hw.sp16_scrolly;
        let flipped = self.hw.flip_screen;
        for idx in from..to.min(25) {
            let o = idx * 4;
            let attr = self.hw.spriteram[o + 3];
            let tile = usize::from(self.hw.spriteram[o + 1]);
            let mut sx = scrollx + 301 - 15 - i32::from(self.hw.spriteram[o + 2])
                + if (attr & 0x80) != 0 { 256 } else { 0 };
            let mut sy = -scrolly - 8 + i32::from(self.hw.spriteram[o]);
            let color = u16::from(attr & 0x0F);
            let mut flipy = (attr & 0x20) != 0;
            let mut flipx = false;
            if flipped {
                sx = 89 - 16 - sx;
                sy = 262 - 16 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }
            sx &= 0x1FF;
            sy &= 0xFF;
            if sx > 512 - 16 {
                sx -= 512;
            }
            if sy > 256 - 16 {
                sy -= 256;
            }
            Self::blit_sprite_3bpp(
                &mut self.pen_fb,
                self.screen_w,
                self.screen_h,
                self.vis_y_off,
                &self.sp16_gfx,
                tile,
                color * 8,
                flipx,
                flipy,
                sx,
                sy,
            );
        }
    }

    fn draw_tnk3_sprites(&mut self, num_sprites: usize, yscroll_mask: i32, extra_x: i32) {
        let xscroll = self.hw.sp16_scrollx + extra_x;
        let yscroll = self.hw.sp16_scrolly;
        let flipped = self.hw.flip_screen;
        let size = 16i32;
        let count = self.sp16_gfx.count;
        for idx in 0..num_sprites {
            let o = idx * 4;
            let mut tile = usize::from(self.hw.spriteram[o + 1]);
            let attr = self.hw.spriteram[o + 3];
            let color = u16::from(attr & 0x0F);
            let mut sx = xscroll + 301 - size - i32::from(self.hw.spriteram[o + 2]);
            let mut sy = -yscroll + 7 - size + i32::from(self.hw.spriteram[o]);
            sx += (i32::from(attr) & 0x80) << 1;
            sy += (i32::from(attr) & 0x10) << 4;
            let mut xflip = false;
            let mut yflip = false;

            if count > 256 {
                tile |= usize::from(attr & 0x40) << 2;
            }
            if count > 512 {
                tile |= usize::from(attr & 0x20) << 4;
            } else {
                yflip = (attr & 0x20) != 0;
            }
            if flipped {
                sx = 89 - size - sx;
                sy = 262 - size - sy;
                xflip = !xflip;
                yflip = !yflip;
            }
            sx &= 0x1FF;
            sy &= yscroll_mask;
            if sx > 512 - size {
                sx -= 512;
            }
            if sy > (yscroll_mask + 1) - size {
                sy -= yscroll_mask + 1;
            }
            Self::blit_sprite_3bpp(
                &mut self.pen_fb,
                self.screen_w,
                self.screen_h,
                self.vis_y_off,
                &self.sp16_gfx,
                tile,
                color * 8,
                xflip,
                yflip,
                sx,
                sy,
            );
        }
    }

    fn draw_ikari_sprites(&mut self, start: usize, use_sp32: bool) {
        let (src_off, xscroll, yscroll, pal_base, size) = if use_sp32 {
            (0usize, self.hw.sp32_scrollx, self.hw.sp32_scrolly, 0x080u16, 32i32)
        } else {
            (0x800usize, self.hw.sp16_scrollx, self.hw.sp16_scrolly, 0x000u16, 16i32)
        };
        let gfx = if use_sp32 { &self.sp32_gfx } else { &self.sp16_gfx };
        for idx in start..(start + 25) {
            let o = src_off + idx * 4;
            let mut tile = usize::from(self.hw.spriteram[o + 1]);
            let attr = self.hw.spriteram[o + 3];
            let color = u16::from(attr & 0x0F);
            let mut sx = xscroll + 300 - size - i32::from(self.hw.spriteram[o + 2]);
            let mut sy = -yscroll + 7 - size + i32::from(self.hw.spriteram[o]);
            sx += (i32::from(attr) & 0x80) << 1;
            sy += (i32::from(attr) & 0x10) << 4;
            if use_sp32 {
                tile |= usize::from(attr & 0x40) << 2;
            } else {
                tile |= usize::from(attr & 0x60) << 3;
            }
            sx &= 0x1FF;
            sy &= 0x1FF;
            if sx > 512 - size {
                sx -= 512;
            }
            if sy > 512 - size {
                sy -= 512;
            }
            Self::blit_sprite_3bpp(
                &mut self.pen_fb,
                self.screen_w,
                self.screen_h,
                self.vis_y_off,
                gfx,
                tile,
                pal_base + color * 8,
                false,
                false,
                sx,
                sy,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tdfever_sprites(
        &mut self,
        use_sp32: bool,
        pal_base: u16,
        hw_xflip: bool,
        from: usize,
        to: usize,
        shadows: bool,
    ) {
        let (src_off, xscroll, yscroll, size) = if use_sp32 {
            (0usize, self.hw.sp32_scrollx, self.hw.sp32_scrolly, 32i32)
        } else {
            (0x800usize, self.hw.sp16_scrollx, self.hw.sp16_scrolly, 16i32)
        };
        let gfx = if use_sp32 { &self.sp32_gfx } else { &self.sp16_gfx };
        let flipped = self.hw.flip_screen;

        for idx in from..to.min(64) {
            let o = src_off + idx * 4;
            if o + 3 >= self.hw.spriteram.len() {
                break;
            }
            let mut tile = usize::from(self.hw.spriteram[o + 1]);
            let attr = self.hw.spriteram[o + 3];
            let mut color = u16::from(attr & 0x0F);
            let mut sx = -xscroll - 9 + i32::from(self.hw.spriteram[o + 2]);
            let mut sy = -yscroll + 1 - size + i32::from(self.hw.spriteram[o]);
            sx += (i32::from(attr) & 0x80) << 1;
            sy += (i32::from(attr) & 0x10) << 4;

            if use_sp32 {
                tile |= usize::from(attr & 0x60) << 3;
            } else {
                tile |= (usize::from(attr & 0x08) << 5) | (usize::from(attr & 0x60) << 4);
                color &= 7;
                if from == 0 {
                    color |= 8;
                }
            }

            let mut flipx = hw_xflip;
            let mut flipy = false;
            if hw_xflip {
                sx = 495 - size - sx;
            }
            if flipped {
                sx = 495 - size - sx;
                sy = 258 - size - sy;
                flipx = !flipx;
                flipy = !flipy;
            }
            sx &= 0x1FF;
            sy &= 0x1FF;
            if sx > 512 - size {
                sx -= 512;
            }
            if sy > 512 - size {
                sy -= 512;
            }
            Self::blit_sprite_4bpp(
                &mut self.pen_fb,
                self.screen_w,
                self.screen_h,
                gfx,
                tile,
                pal_base + color * 16,
                flipx,
                flipy,
                sx,
                sy,
                shadows,
            );
        }
    }

    fn render_video(&mut self) {
        self.pen_fb.fill(0);
        match self.hw.spec.video {
            VideoKind::Marvins => {
                let bgx = self.hw.bg_scrollx;
                let bgy = self.hw.bg_scrolly;
                let fgx = self.hw.fg_scrollx;
                let fgy = self.hw.fg_scrolly;
                let split = usize::from(self.hw.sprite_split_point >> 2).min(25);
                self.draw_tilemap_8x8(64, 32, bgx, bgy, 15, 31, 8, -32, None, false, |hw, c, r| {
                    let code = usize::from(hw.bg_videoram[c * 32 + r]);
                    (code, 0x100 + hw.bg_pal_offset, true)
                });
                self.draw_marvins_sprites(0, split);
                self.draw_tilemap_8x8(
                    64,
                    32,
                    fgx,
                    fgy,
                    15,
                    31,
                    8,
                    -32,
                    Some(15),
                    true,
                    |hw, c, r| {
                        let code = usize::from(hw.fg_videoram[c * 32 + r]);
                        (code, 0x080 + hw.fg_pal_offset, false)
                    },
                );
                self.draw_marvins_sprites(split, 25);
                self.draw_tx_layer();
            }
            VideoKind::Jcross => {
                let bgx = self.hw.bg_scrollx;
                let bgy = self.hw.bg_scrolly;
                self.draw_tilemap_8x8(64, 64, bgx, bgy, 15, 24, 8, -32, None, false, |hw, c, r| {
                    let code = hw.bg_tile_offset + usize::from(hw.bg_videoram[c * 64 + r]);
                    (code, 0x080 + hw.bg_pal_offset, true)
                });
                self.draw_tnk3_sprites(25, 0x1FF, 0);
                self.draw_tx_layer();
            }
            VideoKind::Sgladiat => {
                let bgx = self.hw.bg_scrollx;
                let bgy = self.hw.bg_scrolly;
                self.draw_tilemap_8x8(64, 32, bgx, bgy, 15, 24, 8, -32, None, false, |hw, c, r| {
                    let code = hw.bg_tile_offset + usize::from(hw.bg_videoram[c * 32 + r]);
                    (code, 0x080 + hw.bg_pal_offset, true)
                });
                self.draw_tnk3_sprites(25, 0x0FF, 0);
                self.draw_tx_layer();
            }
            VideoKind::Hal21 => {
                let bgx = self.hw.bg_scrollx;
                let bgy = self.hw.bg_scrolly;
                self.draw_tilemap_8x8(64, 64, bgx, bgy, 15, 24, 8, 224, None, false, |hw, c, r| {
                    let code = hw.bg_tile_offset + usize::from(hw.bg_videoram[c * 64 + r]);
                    (code, 0x080 + hw.bg_pal_offset, true)
                });
                self.draw_tnk3_sprites(50, 0x1FF, 0);
                self.draw_tx_layer();
            }
            VideoKind::Aso => {
                let bgx = self.hw.bg_scrollx;
                let bgy = self.hw.bg_scrolly;
                self.draw_tilemap_8x8(
                    64,
                    64,
                    bgx,
                    bgy,
                    15 + 256,
                    24 + 256,
                    8,
                    -32,
                    None,
                    false,
                    |hw, c, r| {
                        let code = hw.bg_tile_offset + usize::from(hw.bg_videoram[c * 64 + r]);
                        (code, 0x080 + hw.bg_pal_offset, true)
                    },
                );
                self.draw_tnk3_sprites(50, 0x1FF, 0);
                self.draw_tx_layer();
            }
            VideoKind::Tnk3 | VideoKind::Fitegolf2 => {
                let bgx = self.hw.bg_scrollx;
                let bgy = self.hw.bg_scrolly;
                self.draw_tilemap_8x8(64, 64, bgx, bgy, 15, 24, 8, -32, None, false, |hw, c, r| {
                    let idx = (c * 64 + r) * 2;
                    let lo = usize::from(hw.bg_videoram[idx]);
                    let attr = hw.bg_videoram[idx + 1];
                    let code = lo | (usize::from(attr & 0x30) << 4);
                    let color = u16::from((attr & 0x0F) ^ 8);
                    (code, 0x080 + (color << 4), true)
                });
                let extra_x = if self.hw.spec.video == VideoKind::Fitegolf2 { 1 } else { 0 };
                self.draw_tnk3_sprites(50, 0x1FF, extra_x);
                self.draw_tx_layer();
            }
            VideoKind::Ikari => {
                let bgx = self.hw.bg_scrollx;
                let bgy = self.hw.bg_scrolly;
                self.draw_tilemap_16x16_bg(bgx, bgy, 15, 24, 8, -32, false, |hw, c, r| {
                    let idx = (c * 32 + r) * 2;
                    let lo = usize::from(hw.bg_videoram[idx]);
                    let attr = hw.bg_videoram[idx + 1];
                    let code = lo | (usize::from(attr & 0x03) << 8);
                    let color = u16::from((attr & 0x70) >> 4);
                    (code, 0x100 + (color << 4))
                });
                self.draw_ikari_sprites(0, false);
                self.draw_ikari_sprites(0, true);
                self.draw_ikari_sprites(25, false);
                self.draw_tx_layer();
            }
            VideoKind::Gwar | VideoKind::Psychos => {
                let bgx = self.hw.bg_scrollx;
                let bgy = self.hw.bg_scrolly;
                let is_psychos = self.hw.spec.video == VideoKind::Psychos;
                self.draw_tilemap_16x16_bg(bgx, bgy, 16, 143, 0, -32, true, |hw, c, r| {
                    let idx = (c * 32 + r) * 2;
                    let lo = usize::from(hw.bg_videoram[idx]);
                    let attr = hw.bg_videoram[idx + 1];
                    let code = lo | (usize::from(attr & 0x0F) << 8);
                    let mut color = u16::from((attr & 0xF0) >> 4);
                    if is_psychos {
                        color &= 7;
                    }
                    let pal_off = if is_psychos { hw.bg_pal_offset } else { 0 };
                    (code, 0x300 + (color << 4) + pal_off)
                });
                let split = usize::from(self.hw.sprite_split_point).min(64);
                self.draw_tdfever_sprites(false, 0x100, false, 0, split, false);
                self.draw_tdfever_sprites(true, 0x200, false, 0, 32, false);
                self.draw_tdfever_sprites(false, 0x100, false, split, 64, false);
                self.draw_tx_layer();
            }
            VideoKind::Tdfever => {
                let bgx = self.hw.bg_scrollx;
                let bgy = self.hw.bg_scrolly;
                self.draw_tilemap_16x16_bg(bgx, bgy, 16, 143, 0, -32, true, |hw, c, r| {
                    let idx = (c * 32 + r) * 2;
                    let lo = usize::from(hw.bg_videoram[idx]);
                    let attr = hw.bg_videoram[idx + 1];
                    let code = lo | (usize::from(attr & 0x0F) << 8);
                    let color = u16::from((attr & 0xF0) >> 4);
                    (code, 0x200 + (color << 4))
                });
                self.draw_tdfever_sprites(true, 0x100, true, 0, 32, true);
                self.draw_tx_layer();
            }
        }

        let rgba = self.fb.rgba_mut();
        for (i, &pen) in self.pen_fb.iter().enumerate() {
            let c = self.palette[usize::from(pen & 0x3FF)];
            let o = i * 4;
            rgba[o..o + 4].copy_from_slice(&c);
        }
    }
}

impl ArcadeDriver for SnkBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let sound_str = match self.hw.spec.sound {
            SoundKind::MarvinsAyWave => "2x AY-3-8910 + SNK Wave",
            SoundKind::JcrossAy | SoundKind::Hal21Ay => "2x AY-3-8910",
            SoundKind::Tnk3Ym3526 | SoundKind::AsoYm3526 => "YM3526",
            SoundKind::DualYm3526 => "2x YM3526",
            SoundKind::Ym3812Only => "YM3812",
            SoundKind::Ym3526Y8950 => "YM3526 + Y8950",
            SoundKind::Ym3812Y8950 => "YM3812 + Y8950",
            SoundKind::Y8950Only => "Y8950",
        };
        format!(
            "SNK Triple-Z80 ({:.2} MHz + {:.2} MHz + 4.00 MHz, {sound_str})",
            self.hw.spec.main_hz as f64 / 1_000_000.0,
            self.hw.spec.main_hz as f64 / 1_000_000.0
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.input = *input;
        self.hw.update_analog_controls();

        self.ym1_buf.clear();
        self.ym2_buf.clear();
        self.ay_buf.clear();
        self.wave_buf.clear();

        let speed_pct = u64::from(self.hw.config.cpu_speed_percent.clamp(25, 400));
        let main_frame_cycles = (self.hw.spec.main_hz * speed_pct / 100) / 60;
        let audio_frame_cycles = AUDIO_CPU_HZ / 60;
        let slices = self.hw.spec.slices_per_frame;
        let slice_sec = 1.0 / (60.0 * slices as f64);

        let base_cpu_cycles = self.main_cpu.cycles().min(self.sub_cpu.cycles());
        let audio_start = self.audio_cpu.cycles();
        let vblank_slice = (slices * 224) / 262;

        for s in 0..slices {
            if s == vblank_slice {
                self.hw.main_irq_pending = true;
                self.hw.sub_irq_pending = true;
            }
            let target_cpu =
                base_cpu_cycles + (main_frame_cycles * (s as u64 + 1)) / (slices as u64);
            let target_audio =
                audio_start + (audio_frame_cycles * (s as u64 + 1)) / (slices as u64);

            while self.main_cpu.cycles() < target_cpu || self.sub_cpu.cycles() < target_cpu {
                if self.main_cpu.cycles() <= self.sub_cpu.cycles() {
                    let mut bus = MainBus(&mut self.hw);
                    self.main_cpu.step(&mut bus);
                } else {
                    let mut bus = SubBus(&mut self.hw);
                    self.sub_cpu.step(&mut bus);
                }
            }
            {
                let mut bus = AudioBus(&mut self.hw);
                self.audio_cpu.run(&mut bus, target_audio);
            }
            self.step_sound_slice(slice_sec, render_audio);
        }

        if render_video {
            self.render_video();
        }

        self.out_sample_acc += f64::from(DEFAULT_SAMPLE_RATE) / 60.0;
        let out_frames = self.out_sample_acc as usize;
        self.out_sample_acc -= out_frames as f64;

        if render_audio {
            self.mixer.begin_frame(out_frames);
            match self.hw.spec.sound {
                SoundKind::MarvinsAyWave => {
                    self.mixer.mix_resampled_mono(&self.ay_buf, route(0.35, ssg(5_000.0)));
                    self.mixer.mix_resampled_mono(&self.wave_buf, 64);
                }
                SoundKind::JcrossAy | SoundKind::Hal21Ay => {
                    self.mixer.mix_resampled_mono(&self.ay_buf, route(0.35, ssg(5_000.0)));
                }
                _ => {
                    let football = self.hw.spec.mem_map == MemMapKind::Tdfever;
                    let (first, second) = match self.hw.spec.sound {
                        _ if football => (1.0, 1.0),
                        SoundKind::Ym3812Y8950 => (1.0, 2.0),
                        _ => (2.0, 2.0),
                    };
                    if !self.ym1_buf.is_empty() {
                        self.mixer.mix_resampled_mono(&self.ym1_buf, route(first, OPL));
                    }
                    if !self.ym2_buf.is_empty() {
                        self.mixer.mix_resampled_mono(&self.ym2_buf, route(second, OPL));
                    }
                }
            }
            self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.hw.reset();
        self.main_cpu.reset();
        self.sub_cpu.reset();
        self.audio_cpu.reset();
        self.audio_timer_acc = 0.0;
        self.opl_sample_acc = 0.0;
        self.ay_sample_acc = 0.0;
        self.wave_sample_acc = 0.0;
        self.out_sample_acc = 0.0;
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
        self.hw.config = *config;
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.spriteram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SNKZ", 2, |io, v| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.audio_cpu.state(io);

            self.hw.spriteram.state(io);
            self.hw.bg_videoram.state(io);
            self.hw.fg_videoram.state(io);
            self.hw.tx_videoram.state(io);
            self.hw.sharedram.state(io);
            self.hw.sharedram2.state(io);
            self.hw.extra_ram.state(io);
            self.hw.audio_ram.state(io);

            self.hw.main_irq_pending.state(io);
            self.hw.sub_irq_pending.state(io);
            self.hw.main_nmi_line.state(io);
            self.hw.main_nmi_edge.state(io);
            self.hw.sub_nmi_line.state(io);
            self.hw.sub_nmi_edge.state(io);
            self.hw.audio_irq_line.state(io);
            self.hw.audio_irq_hold.state(io);
            self.hw.audio_nmi_line.state(io);
            self.hw.audio_nmi_edge.state(io);

            self.hw.soundlatch.state(io);
            self.hw.soundlatch_pending.state(io);
            self.hw.sound_status.state(io);
            self.hw.prev_ym1_irq.state(io);
            self.hw.prev_ym2_irq.state(io);

            self.hw.ay1.state(io);
            self.hw.ay2.state(io);
            self.hw.ay1_addr.state(io);
            self.hw.ay2_addr.state(io);
            self.hw.snkwave.state(io);
            if let Some(ref mut ym1) = self.hw.ym1 {
                ym1.state(io);
            }
            if let Some(ref mut ym2) = self.hw.ym2 {
                ym2.state(io);
            }

            self.hw.flip_screen.state(io);
            self.hw.bg_scrollx.state(io);
            self.hw.bg_scrolly.state(io);
            self.hw.fg_scrollx.state(io);
            self.hw.fg_scrolly.state(io);
            self.hw.sp16_scrollx.state(io);
            self.hw.sp16_scrolly.state(io);
            self.hw.sp32_scrollx.state(io);
            self.hw.sp32_scrolly.state(io);
            self.hw.sprite_split_point.state(io);
            let mut tx_off = self.hw.tx_tile_offset as u32;
            let mut bg_off = self.hw.bg_tile_offset as u32;
            tx_off.state(io);
            bg_off.state(io);
            if io.loading() {
                self.hw.tx_tile_offset = tx_off as usize;
                self.hw.bg_tile_offset = bg_off as usize;
            }
            self.hw.tx_pal_offset.state(io);
            self.hw.fg_pal_offset.state(io);
            self.hw.bg_pal_offset.state(io);

            self.hw.hf_posx.state(io);
            self.hw.hf_posy.state(io);
            self.hw.tc16_posx.state(io);
            self.hw.tc16_posy.state(io);
            self.hw.tc32_posx.state(io);
            self.hw.tc32_posy.state(io);

            if v < 2 {
                let (mut anticlockwise, mut held, mut buttons) = ([0u8; 2], [0u8; 2], [0u16; 2]);
                anticlockwise.state(io);
                held.state(io);
                buttons.state(io);
                for (grip, pos) in self.hw.rotary.iter_mut().zip(anticlockwise) {
                    *grip = Rotary::at(NOTCHES - pos % NOTCHES);
                }
            } else {
                self.hw.rotary.state(io);
            }
            self.hw.gwar_last_val.state(io);
            self.hw.gwar_cp_count.state(io);
            self.hw.dial_pos.state(io);
            self.hw.countryc_tb_sel.state(io);
            self.hw.tb_x.state(io);
            self.hw.tb_y.state(io);

            self.audio_timer_acc.state(io);
            self.opl_sample_acc.state(io);
            self.ay_sample_acc.state(io);
            self.wave_sample_acc.state(io);
            self.out_sample_acc.state(io);
            self.mixer.state(io);
        });
    }
}

/// Constructs an SNK Pre-NeoGeo board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SnkBoard::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::namco_snk::snk_mod::snk_roms;

    #[test]
    fn snk_catalog_contains_all_55_sets_with_valid_parents() {
        assert_eq!(snk_roms::ROM_SETS.len(), 55);
        let mut names = HashSet::new();
        let mut parents = 0usize;
        for set in snk_roms::ROM_SETS {
            assert_eq!(set.driver_id, DRIVER_ID);
            assert!(names.insert(set.shortname), "duplicate shortname {}", set.shortname);
            if set.parent.is_none() {
                parents += 1;
            }
        }
        assert_eq!(parents, 20);
        for set in snk_roms::ROM_SETS {
            if let Some(p) = set.parent {
                assert!(names.contains(p), "missing parent {p} for {}", set.shortname);
            }
        }
    }

    #[test]
    fn snkwave_generates_nonzero_samples_when_enabled() {
        let mut w = SnkWave::new();
        w.write(0, 0x40);
        w.write(1, 0x10);
        w.write(2, 0x71);
        w.write(3, 0x62);
        w.write(4, 0x53);
        w.write(5, 0x44);
        let mut energy = 0i64;
        for _ in 0..64 {
            energy += i64::from(w.step_sample().unsigned_abs());
        }
        assert!(energy > 0);
    }

    #[test]
    fn the_right_stick_turns_the_ikari_soldier_from_where_he_faces() {
        let spec = spec_for("ikari");
        let mut hw = SnkHw {
            spec,
            config: DriverConfig::default(),
            input: FrameInput::default(),
            main_rom: vec![0; 0x10000],
            sub_rom: vec![0; 0x10000],
            audio_rom: vec![0; 0x10000],
            adpcm_rom: Vec::new(),
            spriteram: vec![0; 0x1800],
            bg_videoram: vec![0; 0x2000],
            fg_videoram: vec![0; 0x800],
            tx_videoram: vec![0; 0x800],
            sharedram: vec![0; 0x800],
            sharedram2: vec![0; 0x800],
            extra_ram: vec![0; 0x800],
            audio_ram: vec![0; 0x1000],
            main_irq_pending: false,
            sub_irq_pending: false,
            main_nmi_line: false,
            main_nmi_edge: false,
            sub_nmi_line: false,
            sub_nmi_edge: false,
            audio_irq_line: false,
            audio_irq_hold: false,
            audio_nmi_line: false,
            audio_nmi_edge: false,
            soundlatch: 0,
            soundlatch_pending: false,
            sound_status: 0,
            prev_ym1_irq: false,
            prev_ym2_irq: false,
            ay1: Ym2149::ay38910(),
            ay2: Ym2149::ay38910(),
            ay1_addr: 0,
            ay2_addr: 0,
            snkwave: SnkWave::new(),
            ym1: None,
            ym2: None,
            flip_screen: false,
            bg_scrollx: 0,
            bg_scrolly: 0,
            fg_scrollx: 0,
            fg_scrolly: 0,
            sp16_scrollx: 0,
            sp16_scrolly: 0,
            sp32_scrollx: 0,
            sp32_scrolly: 0,
            sprite_split_point: 0,
            tx_tile_offset: 0,
            bg_tile_offset: 0,
            tx_pal_offset: 0,
            fg_pal_offset: 0,
            bg_pal_offset: 0,
            hf_posx: 0,
            hf_posy: 0,
            tc16_posx: 0,
            tc16_posy: 0,
            tc32_posx: 0,
            tc32_posy: 0,
            rotary: [Rotary::default(); 2],
            facing: facing_of("ikari"),
            gwar_last_val: [0; 2],
            gwar_cp_count: [0; 2],
            dial_pos: [0; 4],
            countryc_tb_sel: 0,
            tb_x: [0; 2],
            tb_y: [0; 2],
        };

        hw.input.pads[0] = ArcadePad(ArcadePad::BTN5);
        hw.update_analog_controls();
        assert_eq!(hw.rotary[0].anticlockwise(), 1);
        hw.input.pads[0] = ArcadePad(ArcadePad::BTN6);
        hw.update_analog_controls();

        // He faces right ($FDB6 holds eighths, times two): down is two notches further, then no more.
        hw.rotary[0] = Rotary::default();
        hw.input.pads[0] = ArcadePad(0);
        hw.input.axes[0] = [0, 0, 0, -30_000];
        hw.tx_videoram[0x5B6] = 4;
        let mut notches = vec![hw.rotary[0].clockwise()];
        for _ in 0..40 {
            hw.update_analog_controls();
            let now = hw.rotary[0].clockwise();
            if now != notches[notches.len() - 1] {
                notches.push(now);
                hw.tx_videoram[0x5B6] += 2;
            }
        }
        assert_eq!(notches, [0, 1, 2]);
        assert_eq!(hw.rotary[1].clockwise(), 0);

        // In TNK III the same joystick turns player 2's turret when it is that player's turn.
        hw.spec = spec_for("tnk3");
        hw.facing = facing_of("tnk3");
        hw.tx_videoram.fill(0);
        hw.tx_videoram[0x58D] = 6;
        assert_eq!(hw.player_facing(0), Some(0));
        hw.tx_videoram[0x458] = 0x34;
        assert_eq!(hw.player_facing(0), Some(3));
    }
}
