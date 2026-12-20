//! Cave 1st-Gen 68000 arcade board family driver (60 ROM sets across 18 machine variants).
//!
//! Hardware architecture, memory maps, interrupt handling, EEPROM wiring, NMK112
//! banking, and Z80 sound communication are derived from audited MAME `mame0289`
//! (`src/mame/atlus/cave.cpp`, `src/mame/atlus/cave.h`, `src/mame/atlus/cave_v.cpp`,
//! `src/mame/atlus/sprite013.cpp`, `src/devices/video/tmap038.cpp`, and
//! `src/devices/machine/nmk112.cpp`, `BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, MSM6295, YM2151, YM2203_FM, YM2203_SSG, YMZ280B, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_ym2203::Ym2203;
use forge_ymz280b::Ymz280b;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::shmup16::cave::cave_roms::{CaveMachine, cave_machine_for};
use crate::shmup16::cave::eeprom93c46::Eeprom93c46;
use crate::shmup16::cave::video::{
    Sprite013, SpriteDecrypt, SpriteFormat, TileFormat, Tilemap038, blit_cave_palette,
    decode_sprites, decode_tiles, decrypt_sprite_rom, unpack_sailormn_layer2, xgrb555_to_rgba,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "cave68k";

const CAVE_REFRESH_HZ: f64 = 15_625.0 / 271.5;

/// Constructs a Cave 1st-Gen 68000 board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions (`maincpu`, `sprites0`) are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(CaveBoard::new(rom_set, config)?))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SoundKind {
    Ymz280b { clock_hz: u32 },
    DonPachiOki,
    TJumpManOki,
    Z80Ym2203Oki { z80_hz: u32, ym_hz: u32, oki_hz: u32, dual_oki: bool, nmk112: bool },
    Z80Ym2151DualOki { z80_hz: u32, ym_hz: u32, oki_hz: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MemMapKind {
    DonPachi,
    DoDonPachi,
    DFeveron,
    Esprade,
    Guwange,
    UoPoko,
    Gaia,
    HotdogSt,
    Mazinger,
    Metmqstr,
    PwrInst2,
    SailorMn,
    KoroKoro,
    CrusherM,
    TJumpMan,
}

/// NMK112 4-bank OKI6295 sample ROM mapper (supports 2 OKI chips).
#[derive(Clone)]
struct Nmk112 {
    banks: [[u8; 4]; 2],
    page_mask: u8,
}

impl Nmk112 {
    fn new(page_mask: u8) -> Self {
        Self { banks: [[0; 4]; 2], page_mask }
    }

    fn reset(&mut self) {
        self.banks = [[0; 4]; 2];
    }

    fn rebuild_view(&self, chip: usize, raw: &[u8], view: &mut [u8]) {
        view.fill(0);
        if raw.is_empty() || view.len() < 0x4_0000 {
            return;
        }
        let num_banks = (raw.len() / 0x1_0000).max(1);
        for slot in 0..4usize {
            let bank = usize::from(self.banks[chip][slot]) % num_banks;
            let src_off = bank * 0x1_0000;
            let copy_len = 0x1_0000.min(raw.len().saturating_sub(src_off));
            view[slot * 0x1_0000..slot * 0x1_0000 + copy_len]
                .copy_from_slice(&raw[src_off..src_off + copy_len]);
        }
        // When paged (bit `chip` clear in `page_mask`), each 256-byte phrase table page
        // tracks its bank's header.
        if (self.page_mask & (1 << chip)) == 0 {
            for slot in 0..4usize {
                let bank = usize::from(self.banks[chip][slot]) % num_banks;
                let src_off = bank * 0x1_0000 + slot * 0x100;
                if src_off + 0x100 <= raw.len() {
                    view[slot * 0x100..slot * 0x100 + 0x100]
                        .copy_from_slice(&raw[src_off..src_off + 0x100]);
                }
            }
        }
    }
}

impl Stateful for Nmk112 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"N112", 1, |io, _| {
            self.banks[0].state(io);
            self.banks[1].state(io);
            self.page_mask.state(io);
        });
    }
}

/// Simple 2-bank (lo 128K + hi 128K) OKI6295 ROM view used on Z80 Cave boards.
#[derive(Clone)]
struct OkiBanked {
    lo: u8,
    hi: u8,
}

impl OkiBanked {
    fn new() -> Self {
        Self { lo: 0, hi: 0 }
    }

    fn reset(&mut self) {
        self.lo = 0;
        self.hi = 0;
    }

    fn rebuild_view(&self, raw: &[u8], view: &mut [u8]) {
        view.fill(0);
        if raw.is_empty() || view.len() < 0x4_0000 {
            return;
        }
        let num_banks = (raw.len() / 0x2_0000).max(1);
        let lo_off = (usize::from(self.lo) % num_banks) * 0x2_0000;
        let lo_len = 0x2_0000.min(raw.len().saturating_sub(lo_off));
        view[..lo_len].copy_from_slice(&raw[lo_off..lo_off + lo_len]);

        let hi_off = (usize::from(self.hi) % num_banks) * 0x2_0000;
        let hi_len = 0x2_0000.min(raw.len().saturating_sub(hi_off));
        view[0x2_0000..0x2_0000 + hi_len].copy_from_slice(&raw[hi_off..hi_off + hi_len]);
    }
}

impl Stateful for OkiBanked {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"OKBK", 1, |io, _| {
            self.lo.state(io);
            self.hi.state(io);
        });
    }
}

/// Audio subsystem state for Cave boards.
struct CaveAudio {
    kind: SoundKind,
    ymz: Ymz280b,
    ymz_rom: Vec<u8>,
    ymz_phase: f64,
    ymz_buf: Vec<i16>,

    oki: [Oki6295; 2],
    oki_raw: [Vec<u8>; 2],
    oki_view: [Vec<u8>; 2],
    oki_phase: [f64; 2],
    oki_buf: [Vec<i16>; 2],
    oki_rate_hz: [f64; 2],
    oki_gain_q8: [i32; 2],
    /// Of the YM2151, or of the YM2203's FM and SSG.
    fm_gain: (i32, i32),
    nmk112: Nmk112,
    oki_banked: [OkiBanked; 2],

    z80: Option<Z80Cpu>,
    z80_rom: Vec<u8>,
    z80_ram: Vec<u8>,
    z80_bank: u8,
    z80_bank_mask: u8,
    ym2203: Ym2203,
    ym2151: Ym2151,
    fm_phase: f64,
    fm_mono_buf: Vec<i16>,
    fm_stereo_buf: Vec<i16>,

    sound_latch: u16,
    soundbuf_data: [u8; 32],
    soundbuf_wptr: u8,
    soundbuf_rptr: u8,
    soundbuf_empty: bool,
}

impl CaveAudio {
    fn new(kind: SoundKind, rom_set: &LoadedRomSet, machine: CaveMachine) -> Self {
        let ymz_rom = rom_set.region("ymz").map(<[u8]>::to_vec).unwrap_or_default();
        let mut oki0_raw = rom_set.region("oki1").map(<[u8]>::to_vec).unwrap_or_default();
        let mut oki1_raw = rom_set.region("oki2").map(<[u8]>::to_vec).unwrap_or_default();
        // Metamoqester OKI ROMs are 2MB overdumped (first & second 1MB halves identical).
        if machine == CaveMachine::Metmqstr {
            if oki0_raw.len() == 0x20_0000 {
                oki0_raw.truncate(0x10_0000);
            }
            if oki1_raw.len() == 0x20_0000 {
                oki1_raw.truncate(0x10_0000);
            }
        }
        let z80_rom = rom_set.region("audiocpu").map(<[u8]>::to_vec).unwrap_or_default();

        let (oki_pin7, oki_rates, oki_gains, nmk_page_mask, has_z80, z80_bank_mask) = match kind {
            SoundKind::Ymz280b { .. } => ([true, true], [8000.0, 8000.0], [256, 256], 0, false, 0),
            SoundKind::DonPachiOki => (
                [true, true],
                [4_220_000.0 / 4.0 / 132.0, 4_220_000.0 / 2.0 / 132.0],
                [route(1.60, MSM6295), route(1.0, MSM6295)],
                1, // chip 0 (music) is not paged
                false,
                0,
            ),
            SoundKind::TJumpManOki => {
                ([true, true], [1_000_000.0 / 132.0, 0.0], [route(1.0, MSM6295), 0], 0, false, 0)
            }
            SoundKind::Z80Ym2203Oki { oki_hz, dual_oki, nmk112, .. } => {
                let pin7 = !nmk112; // pwrinst2 uses PIN7_LOW (/165), mazinger/hotdogst PIN7_HIGH (/132)
                let div = if pin7 { 132.0 } else { 165.0 };
                let r = f64::from(oki_hz) / div;
                let mask = match machine {
                    CaveMachine::HotdogSt => 0x0F,
                    _ => 0x07,
                };
                (
                    [pin7, pin7],
                    [r, if dual_oki { r } else { 0.0 }],
                    match machine {
                        CaveMachine::HotdogSt => [route(1.0, MSM6295), 0],
                        CaveMachine::Mazinger => [route(2.0, MSM6295), 0],
                        _ => [route(0.80, MSM6295), route(1.0, MSM6295)],
                    },
                    0,
                    true,
                    mask,
                )
            }
            SoundKind::Z80Ym2151DualOki { oki_hz, .. } => {
                let r = f64::from(oki_hz) / 132.0;
                let mask = match machine {
                    CaveMachine::SailorMn | CaveMachine::Agallet => 0x1F,
                    _ => 0x0F,
                };
                let gain =
                    route(if machine == CaveMachine::Metmqstr { 0.50 } else { 1.0 }, MSM6295);
                ([true, true], [r, r], [gain, gain], 0, true, mask)
            }
        };

        let mut audio = Self {
            kind,
            ymz: Ymz280b::new(),
            ymz_rom,
            ymz_phase: 0.0,
            ymz_buf: Vec::with_capacity(2048),
            oki: [Oki6295::new(oki_pin7[0]), Oki6295::new(oki_pin7[1])],
            oki_raw: [oki0_raw, oki1_raw],
            oki_view: [vec![0u8; 0x4_0000], vec![0u8; 0x4_0000]],
            oki_phase: [0.0; 2],
            oki_buf: [Vec::with_capacity(512), Vec::with_capacity(512)],
            oki_rate_hz: oki_rates,
            oki_gain_q8: oki_gains,
            fm_gain: match machine {
                CaveMachine::Metmqstr => (route(0.60, YM2151), 0),
                CaveMachine::SailorMn | CaveMachine::Agallet => (route(0.30, YM2151), 0),
                CaveMachine::HotdogSt => (route(0.80, YM2203_FM), route(0.20, YM2203_SSG)),
                CaveMachine::Mazinger => (route(0.60, YM2203_FM), route(0.20, YM2203_SSG)),
                _ => (route(0.80, YM2203_FM), route(0.40, YM2203_SSG)),
            },
            nmk112: Nmk112::new(nmk_page_mask),
            oki_banked: [OkiBanked::new(), OkiBanked::new()],
            z80: if has_z80 { Some(crate::z80::power_on()) } else { None },
            z80_rom,
            z80_ram: vec![0u8; 0x4000],
            z80_bank: 0,
            z80_bank_mask,
            ym2203: Ym2203::new(),
            ym2151: Ym2151::new(),
            fm_phase: 0.0,
            fm_mono_buf: Vec::with_capacity(2048),
            fm_stereo_buf: Vec::with_capacity(4096),
            sound_latch: 0,
            soundbuf_data: [0; 32],
            soundbuf_wptr: 0,
            soundbuf_rptr: 0,
            soundbuf_empty: true,
        };
        audio.rebuild_all_oki_views();
        audio
    }

    fn reset(&mut self) {
        self.ymz.reset();
        self.ymz_phase = 0.0;
        self.oki[0].reset();
        self.oki[1].reset();
        self.oki_phase = [0.0; 2];
        self.nmk112.reset();
        self.oki_banked[0].reset();
        self.oki_banked[1].reset();
        self.rebuild_all_oki_views();
        if let Some(z80) = &mut self.z80 {
            z80.reset();
        }
        self.z80_ram.fill(0);
        self.z80_bank = 0;
        self.ym2203.reset();
        self.ym2151.reset();
        self.fm_phase = 0.0;
        self.sound_latch = 0;
        self.soundbuf_data.fill(0);
        self.soundbuf_wptr = 0;
        self.soundbuf_rptr = 0;
        self.soundbuf_empty = true;
    }

    fn uses_nmk112(&self) -> bool {
        matches!(self.kind, SoundKind::DonPachiOki | SoundKind::Z80Ym2203Oki { nmk112: true, .. })
    }

    fn rebuild_oki_view(&mut self, chip: usize) {
        if self.uses_nmk112() {
            self.nmk112.rebuild_view(chip, &self.oki_raw[chip], &mut self.oki_view[chip]);
        } else if self.z80.is_some() {
            self.oki_banked[chip].rebuild_view(&self.oki_raw[chip], &mut self.oki_view[chip]);
        } else {
            self.oki_view[chip].fill(0);
            let len = self.oki_raw[chip].len().min(0x4_0000);
            self.oki_view[chip][..len].copy_from_slice(&self.oki_raw[chip][..len]);
        }
    }

    fn rebuild_all_oki_views(&mut self) {
        self.rebuild_oki_view(0);
        self.rebuild_oki_view(1);
    }

    fn nmk112_write(&mut self, offset: usize, data: u8) {
        let chip = (offset >> 2) & 1;
        let bank = offset & 3;
        if self.nmk112.banks[chip][bank] != data {
            self.nmk112.banks[chip][bank] = data;
            self.rebuild_oki_view(chip);
        }
    }

    fn oki_bank_write(&mut self, chip: usize, mask: u8, data: u8) {
        let lo = data & mask;
        let hi = (data >> 4) & mask;
        if self.oki_banked[chip].lo != lo || self.oki_banked[chip].hi != hi {
            self.oki_banked[chip].lo = lo;
            self.oki_banked[chip].hi = hi;
            self.rebuild_oki_view(chip);
        }
    }

    fn sound_ack_read(&mut self) -> u16 {
        if !self.soundbuf_empty {
            let val = self.soundbuf_data[usize::from(self.soundbuf_rptr)];
            self.soundbuf_rptr = (self.soundbuf_rptr + 1) & 0x1F;
            self.soundbuf_empty = self.soundbuf_rptr == self.soundbuf_wptr;
            u16::from(val)
        } else {
            0x00FF
        }
    }

    fn sound_ack_write(&mut self, data: u8) {
        if self.soundbuf_empty || self.soundbuf_wptr != self.soundbuf_rptr {
            self.soundbuf_data[usize::from(self.soundbuf_wptr)] = data;
            self.soundbuf_wptr = (self.soundbuf_wptr + 1) & 0x1F;
            self.soundbuf_empty = false;
        }
    }

    fn sound_flags_ack_read(&self) -> u16 {
        if self.soundbuf_empty { 2 } else { 0 }
    }

    fn run_z80_cycles(&mut self, cycles: u64, machine: CaveMachine) {
        let Some(mut z80) = self.z80.take() else {
            return;
        };
        let target = z80.cycles().saturating_add(cycles);
        {
            let mut zbus = CaveZ80Bus { audio: self, machine };
            z80.run(&mut zbus, target);
        }
        self.z80 = Some(z80);
    }

    fn send_sound_cmd(&mut self, data: u16, machine: CaveMachine) {
        self.sound_latch = data;
        if let Some(z80) = &mut self.z80 {
            z80.nmi();
        }
        // Let Z80 process NMI and queue any reply (~50us, matching MAME spin_until_time).
        let catchup = match self.kind {
            SoundKind::Z80Ym2203Oki { z80_hz, .. } | SoundKind::Z80Ym2151DualOki { z80_hz, .. } => {
                u64::from(z80_hz) / 20_000
            }
            _ => 0,
        };
        if catchup > 0 {
            self.run_z80_cycles(catchup, machine);
        }
    }

    /// Steps audio chips for `fraction` of a frame (allows mid-frame YMZ/FM IRQ synchronization).
    fn step_slice(&mut self, fraction: f64, render_audio: bool, machine: CaveMachine) -> bool {
        match self.kind {
            SoundKind::Ymz280b { clock_hz } => {
                let native_rate = f64::from(clock_hz) / 384.0;
                self.ymz_phase += (native_rate / CAVE_REFRESH_HZ) * fraction;
                let count = self.ymz_phase as usize;
                self.ymz_phase -= count as f64;
                for _ in 0..count {
                    let (l, r) = self.ymz.step_sample_stereo(&self.ymz_rom);
                    if render_audio {
                        self.ymz_buf.push(l);
                        self.ymz_buf.push(r);
                    }
                }
                self.ymz.irq()
            }
            SoundKind::DonPachiOki | SoundKind::TJumpManOki => {
                for chip in 0..2 {
                    if self.oki_rate_hz[chip] <= 0.0 {
                        continue;
                    }
                    self.oki_phase[chip] += (self.oki_rate_hz[chip] / CAVE_REFRESH_HZ) * fraction;
                    let count = self.oki_phase[chip] as usize;
                    self.oki_phase[chip] -= count as f64;
                    for _ in 0..count {
                        let s = self.oki[chip].step_sample(&self.oki_view[chip]);
                        if render_audio {
                            self.oki_buf[chip].push(s);
                        }
                    }
                }
                false
            }
            SoundKind::Z80Ym2203Oki { z80_hz, ym_hz, .. } => {
                let z_cycles = ((f64::from(z80_hz) / CAVE_REFRESH_HZ) * fraction) as u64;
                self.run_z80_cycles(z_cycles, machine);

                let fm_rate =
                    f64::from(ym_hz) / f64::from(self.ym2203.prescaler.clocks_per_sample());
                self.fm_phase += (fm_rate / CAVE_REFRESH_HZ) * fraction;
                let fm_count = self.fm_phase as usize;
                self.fm_phase -= fm_count as f64;
                for _ in 0..fm_count {
                    let s = self.ym2203.step_sample_mixed(self.fm_gain.0, self.fm_gain.1);
                    if render_audio {
                        self.fm_mono_buf.push(half(s));
                    }
                }
                for chip in 0..2 {
                    if self.oki_rate_hz[chip] <= 0.0 {
                        continue;
                    }
                    self.oki_phase[chip] += (self.oki_rate_hz[chip] / CAVE_REFRESH_HZ) * fraction;
                    let count = self.oki_phase[chip] as usize;
                    self.oki_phase[chip] -= count as f64;
                    for _ in 0..count {
                        let s = self.oki[chip].step_sample(&self.oki_view[chip]);
                        if render_audio {
                            self.oki_buf[chip].push(s);
                        }
                    }
                }
                false
            }
            SoundKind::Z80Ym2151DualOki { z80_hz, ym_hz, .. } => {
                let z_cycles = ((f64::from(z80_hz) / CAVE_REFRESH_HZ) * fraction) as u64;
                self.run_z80_cycles(z_cycles, machine);

                let fm_rate = f64::from(ym_hz) / 64.0;
                self.fm_phase += (fm_rate / CAVE_REFRESH_HZ) * fraction;
                let fm_count = self.fm_phase as usize;
                self.fm_phase -= fm_count as f64;
                for _ in 0..fm_count {
                    let (l, r) = self.ym2151.step_sample();
                    if render_audio {
                        self.fm_stereo_buf.push(l);
                        self.fm_stereo_buf.push(r);
                    }
                }
                for chip in 0..2 {
                    self.oki_phase[chip] += (self.oki_rate_hz[chip] / CAVE_REFRESH_HZ) * fraction;
                    let count = self.oki_phase[chip] as usize;
                    self.oki_phase[chip] -= count as f64;
                    for _ in 0..count {
                        let s = self.oki[chip].step_sample(&self.oki_view[chip]);
                        if render_audio {
                            self.oki_buf[chip].push(s);
                        }
                    }
                }
                false
            }
        }
    }

    fn clear_frame_buffers(&mut self) {
        self.ymz_buf.clear();
        self.oki_buf[0].clear();
        self.oki_buf[1].clear();
        self.fm_mono_buf.clear();
        self.fm_stereo_buf.clear();
    }

    fn mix_into(&self, mixer: &mut AudioMixer) {
        match self.kind {
            SoundKind::Ymz280b { .. } => {
                mixer.mix_resampled_sum(&self.ymz_buf, route(1.0, YMZ280B));
            }
            SoundKind::DonPachiOki | SoundKind::TJumpManOki => {
                if !self.oki_buf[0].is_empty() {
                    mixer.mix_resampled_mono(&self.oki_buf[0], self.oki_gain_q8[0]);
                }
                if !self.oki_buf[1].is_empty() {
                    mixer.mix_resampled_mono(&self.oki_buf[1], self.oki_gain_q8[1]);
                }
            }
            SoundKind::Z80Ym2203Oki { .. } => {
                if !self.fm_mono_buf.is_empty() {
                    mixer.mix_resampled_mono(&self.fm_mono_buf, DOUBLE);
                }
                for chip in 0..2 {
                    if !self.oki_buf[chip].is_empty() {
                        mixer.mix_resampled_mono(&self.oki_buf[chip], self.oki_gain_q8[chip]);
                    }
                }
            }
            SoundKind::Z80Ym2151DualOki { .. } => {
                if !self.fm_stereo_buf.is_empty() {
                    mixer.mix_resampled_sum(&self.fm_stereo_buf, self.fm_gain.0);
                }
                for chip in 0..2 {
                    if !self.oki_buf[chip].is_empty() {
                        mixer.mix_resampled_mono(&self.oki_buf[chip], self.oki_gain_q8[chip]);
                    }
                }
            }
        }
    }
}

impl Stateful for CaveAudio {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CAUD", 1, |io, _| {
            self.ymz.state(io);
            self.ymz_phase.state(io);
            self.oki[0].state(io);
            self.oki[1].state(io);
            self.oki_phase[0].state(io);
            self.oki_phase[1].state(io);
            self.nmk112.state(io);
            self.oki_banked[0].state(io);
            self.oki_banked[1].state(io);
            if let Some(z80) = &mut self.z80 {
                z80.state(io);
            }
            io.bytes(&mut self.z80_ram);
            self.z80_bank.state(io);
            self.ym2203.state(io);
            self.ym2151.state(io);
            self.fm_phase.state(io);
            self.sound_latch.state(io);
            io.bytes(&mut self.soundbuf_data);
            self.soundbuf_wptr.state(io);
            self.soundbuf_rptr.state(io);
            self.soundbuf_empty.state(io);
        });
        if io.loading() {
            self.rebuild_all_oki_views();
        }
    }
}

struct CaveZ80Bus<'a> {
    audio: &'a mut CaveAudio,
    machine: CaveMachine,
}

impl Z80Bus for CaveZ80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let rom_len = self.audio.z80_rom.len();
        match self.machine {
            CaveMachine::PwrInst2 | CaveMachine::PwrInst2a => match addr {
                0x0000..=0x7FFF => {
                    if rom_len > 0 {
                        self.audio.z80_rom[usize::from(addr) % rom_len]
                    } else {
                        0xFF
                    }
                }
                0x8000..=0xBFFF => {
                    if rom_len > 0 {
                        let off =
                            usize::from(self.audio.z80_bank) * 0x4000 + usize::from(addr - 0x8000);
                        self.audio.z80_rom[off % rom_len]
                    } else {
                        0xFF
                    }
                }
                0xE000..=0xFFFF => self.audio.z80_ram[usize::from(addr - 0xE000)],
                _ => 0xFF,
            },
            CaveMachine::SailorMn | CaveMachine::Agallet => match addr {
                0x0000..=0x3FFF => {
                    if rom_len > 0 {
                        self.audio.z80_rom[usize::from(addr) % rom_len]
                    } else {
                        0xFF
                    }
                }
                0x4000..=0x7FFF => {
                    if rom_len > 0 {
                        let off =
                            usize::from(self.audio.z80_bank) * 0x4000 + usize::from(addr - 0x4000);
                        self.audio.z80_rom[off % rom_len]
                    } else {
                        0xFF
                    }
                }
                0xC000..=0xFFFF => self.audio.z80_ram[usize::from(addr & 0x1FFF)],
                _ => 0xFF,
            },
            CaveMachine::Mazinger => match addr {
                0x0000..=0x3FFF => {
                    if rom_len > 0 {
                        self.audio.z80_rom[usize::from(addr) % rom_len]
                    } else {
                        0xFF
                    }
                }
                0x4000..=0x7FFF => {
                    if rom_len > 0 {
                        let off =
                            usize::from(self.audio.z80_bank) * 0x4000 + usize::from(addr - 0x4000);
                        self.audio.z80_rom[off % rom_len]
                    } else {
                        0xFF
                    }
                }
                0xC000..=0xC7FF => self.audio.z80_ram[usize::from(addr - 0xC000)],
                0xF800..=0xFFFF => self.audio.z80_ram[0x0800 + usize::from(addr - 0xF800)],
                _ => 0xFF,
            },
            _ => {
                // hotdogst, metmqstr
                match addr {
                    0x0000..=0x3FFF => {
                        if rom_len > 0 {
                            self.audio.z80_rom[usize::from(addr) % rom_len]
                        } else {
                            0xFF
                        }
                    }
                    0x4000..=0x7FFF => {
                        if rom_len > 0 {
                            let off = usize::from(self.audio.z80_bank) * 0x4000
                                + usize::from(addr - 0x4000);
                            self.audio.z80_rom[off % rom_len]
                        } else {
                            0xFF
                        }
                    }
                    0xE000..=0xFFFF => self.audio.z80_ram[usize::from(addr - 0xE000)],
                    _ => 0xFF,
                }
            }
        }
    }

    fn write(&mut self, addr: u16, value: u8, _at: u64) {
        match self.machine {
            CaveMachine::PwrInst2 | CaveMachine::PwrInst2a => {
                if addr >= 0xE000 {
                    self.audio.z80_ram[usize::from(addr - 0xE000)] = value;
                }
            }
            CaveMachine::SailorMn | CaveMachine::Agallet => {
                if addr >= 0xC000 {
                    self.audio.z80_ram[usize::from(addr & 0x1FFF)] = value;
                }
            }
            CaveMachine::Mazinger => match addr {
                0xC000..=0xC7FF => self.audio.z80_ram[usize::from(addr - 0xC000)] = value,
                0xF800..=0xFFFF => {
                    self.audio.z80_ram[0x0800 + usize::from(addr - 0xF800)] = value;
                }
                _ => {}
            },
            _ => {
                if addr >= 0xE000 {
                    self.audio.z80_ram[usize::from(addr - 0xE000)] = value;
                }
            }
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        match self.machine {
            CaveMachine::HotdogSt => match p {
                0x30 => (self.audio.sound_latch & 0xFF) as u8,
                0x40 => (self.audio.sound_latch >> 8) as u8,
                0x50..=0x51 => self.audio.ym2203.read_port(p & 1),
                0x60 => self.audio.oki[0].read_status(),
                _ => 0xFF,
            },
            CaveMachine::Mazinger => match p {
                0x30 => (self.audio.sound_latch & 0xFF) as u8,
                0x52..=0x53 => self.audio.ym2203.read_port(p & 1),
                _ => 0xFF,
            },
            CaveMachine::Metmqstr => match p {
                0x20 => 0x00, // soundflags_r
                0x30 => (self.audio.sound_latch & 0xFF) as u8,
                0x40 => (self.audio.sound_latch >> 8) as u8,
                0x50..=0x51 => self.audio.ym2151.status,
                _ => 0xFF,
            },
            CaveMachine::PwrInst2 | CaveMachine::PwrInst2a => match p {
                0x00 => self.audio.oki[0].read_status(),
                0x08 => self.audio.oki[1].read_status(),
                0x40..=0x41 => self.audio.ym2203.read_port(p & 1),
                0x60 => (self.audio.sound_latch >> 8) as u8,
                0x70 => (self.audio.sound_latch & 0xFF) as u8,
                _ => 0xFF,
            },
            CaveMachine::SailorMn | CaveMachine::Agallet => match p {
                0x20 => 0x00,
                0x30 => (self.audio.sound_latch & 0xFF) as u8,
                0x40 => (self.audio.sound_latch >> 8) as u8,
                0x50..=0x51 => self.audio.ym2151.status,
                0x60 => self.audio.oki[0].read_status(),
                0x80 => self.audio.oki[1].read_status(),
                _ => 0xFF,
            },
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        match self.machine {
            CaveMachine::HotdogSt => match p {
                0x00 => self.audio.z80_bank = value & self.audio.z80_bank_mask,
                0x50..=0x51 => self.audio.ym2203.write_port(p & 1, value),
                0x60 => self.audio.oki[0].write(value, &self.audio.oki_view[0]),
                0x70 => self.audio.oki_bank_write(0, 0x03, value),
                _ => {}
            },
            CaveMachine::Mazinger => match p {
                0x00 => self.audio.z80_bank = value & self.audio.z80_bank_mask,
                0x10 => self.audio.sound_ack_write(value),
                0x50..=0x51 => self.audio.ym2203.write_port(p & 1, value),
                0x70 => self.audio.oki[0].write(value, &self.audio.oki_view[0]),
                0x74 => self.audio.oki_bank_write(0, 0x03, value),
                _ => {}
            },
            CaveMachine::Metmqstr => match p {
                0x00 => self.audio.z80_bank = value & self.audio.z80_bank_mask,
                0x50..=0x51 => self.audio.ym2151.write_port(p & 1, value),
                0x60 => self.audio.oki[0].write(value, &self.audio.oki_view[0]),
                0x70 => self.audio.oki_bank_write(0, 0x07, value),
                0x80 => self.audio.oki[1].write(value, &self.audio.oki_view[1]),
                0x90 => self.audio.oki_bank_write(1, 0x07, value),
                _ => {}
            },
            CaveMachine::PwrInst2 | CaveMachine::PwrInst2a => match p {
                0x00 => self.audio.oki[0].write(value, &self.audio.oki_view[0]),
                0x08 => self.audio.oki[1].write(value, &self.audio.oki_view[1]),
                0x10..=0x17 => self.audio.nmk112_write(usize::from(p - 0x10), value),
                0x40..=0x41 => self.audio.ym2203.write_port(p & 1, value),
                0x50 => self.audio.sound_ack_write(value),
                0x80 => self.audio.z80_bank = value & self.audio.z80_bank_mask,
                _ => {}
            },
            CaveMachine::SailorMn | CaveMachine::Agallet => match p {
                0x00 => self.audio.z80_bank = value & self.audio.z80_bank_mask,
                0x10 => self.audio.sound_ack_write(value),
                0x50..=0x51 => self.audio.ym2151.write_port(p & 1, value),
                0x60 => self.audio.oki[0].write(value, &self.audio.oki_view[0]),
                0x70 => self.audio.oki_bank_write(0, 0x0F, value),
                0x80 => self.audio.oki[1].write(value, &self.audio.oki_view[1]),
                0xC0 => self.audio.oki_bank_write(1, 0x0F, value),
                _ => {}
            },
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        match self.audio.kind {
            SoundKind::Z80Ym2203Oki { .. } => self.audio.ym2203.irq(),
            SoundKind::Z80Ym2151DualOki { .. } => self.audio.ym2151.irq(),
            _ => false,
        }
    }
}

/// Complete Cave 1st-Gen 68000 arcade board instance.
pub struct CaveBoard {
    desc: &'static RomSetDesc,
    machine: CaveMachine,
    mem_map: MemMapKind,
    m68k: M68kCpu,
    m68k_clock_hz: u64,
    cpu_speed_percent: u32,

    main_rom: Vec<u8>,
    user1_rom: Vec<u8>,
    work_ram: Vec<u16>,
    extra_ram: Vec<u16>,
    pal_ram: Vec<u16>,
    pal_rgba: Vec<[u8; 4]>,

    tilemaps: Vec<Tilemap038>,
    spritegen: Sprite013,
    vis_x: i32,
    vis_y: i32,
    vis_w: usize,
    vis_h: usize,
    layers_offs_x: i32,
    layers_offs_y: i32,
    row_offs_n: i32,
    row_offs_f: i32,
    bg_pen: u16,
    kludge: u8,
    time_vblank_irq_us: u32,

    irq_level: u8,
    vblank_irq: bool,
    sound_irq: bool,
    unknown_irq: bool,
    agallet_vblank_irq: bool,
    sailormn_tilebank: u8,
    startup_reset_pending: bool,
    watchdog_cycles: u64,
    watchdog_limit: u64,

    eeprom: Eeprom93c46,
    default_eeprom: Vec<u8>,
    audio: CaveAudio,
    mixer: AudioMixer,
    audio_phase: f64,

    input: FrameInput,
    free_play: bool,
    difficulty: Difficulty,
    frame_count: u64,

    indexed_fb: Vec<u16>,
    primap: Vec<u8>,
    fb: Framebuffer,
}

impl CaveBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let machine = cave_machine_for(rom_set.desc.shortname);
        let mut main_rom =
            rom_set.region("maincpu").ok_or("missing Cave 'maincpu' ROM region")?.to_vec();
        if machine == CaveMachine::PwrInst2a && main_rom.len() > 0xD46D {
            // Kurara dash fix matching MAME init_pwrinst2a.
            main_rom[0xD46C] = 0xD4;
            main_rom[0xD46D] = 0x82;
        }
        let user1_rom = rom_set.region("user1").map(<[u8]>::to_vec).unwrap_or_default();
        let mut spr_raw =
            rom_set.region("sprites0").ok_or("missing Cave 'sprites0' ROM region")?.to_vec();

        let (
            mem_map,
            sound_kind,
            m68k_hz,
            vis_x,
            vis_y,
            vis_w,
            vis_h,
            full_w,
            full_h,
            pal_entries,
            spr_fmt,
            spr_dec,
            spr_alt,
            spr_delay,
            spr_pwr2_colpri,
            spr_cbase,
            spr_ncols,
            spr_gran,
            spr_yoff,
            spr_ram_bytes,
            kludge,
            time_vblank_us,
            irq_level,
            eeprom_streaming,
        ) = match machine {
            CaveMachine::DonPachi => (
                MemMapKind::DonPachi,
                SoundKind::DonPachiOki,
                16_000_000,
                0,
                0,
                320,
                240,
                320,
                240,
                0x0800,
                SpriteFormat::Bpp4MsbNib,
                SpriteDecrypt::None,
                true,
                false,
                false,
                0x0000,
                0x40,
                16,
                0,
                0x1_0000,
                0,
                90,
                1,
                false,
            ),
            CaveMachine::DoDonPachi => (
                MemMapKind::DoDonPachi,
                SoundKind::Ymz280b { clock_hz: 16_934_400 },
                16_000_000,
                0,
                0,
                320,
                240,
                320,
                240,
                0x8000,
                SpriteFormat::Bpp4MsbNib,
                SpriteDecrypt::None,
                true,
                false,
                false,
                0x0000,
                0x40,
                256,
                0,
                0x1_0000,
                0,
                90,
                1,
                false,
            ),
            CaveMachine::DFeveron => (
                MemMapKind::DFeveron,
                SoundKind::Ymz280b { clock_hz: 16_934_400 },
                16_000_000,
                0,
                0,
                320,
                240,
                320,
                240,
                0x0800,
                SpriteFormat::Bpp4LsbNib,
                SpriteDecrypt::None,
                false,
                false,
                false,
                0x0000,
                0x40,
                16,
                0,
                0x1_0000,
                2,
                100,
                1,
                false,
            ),
            CaveMachine::Esprade => (
                MemMapKind::Esprade,
                SoundKind::Ymz280b { clock_hz: 16_934_400 },
                16_000_000,
                0,
                0,
                320,
                240,
                320,
                240,
                0x8000,
                SpriteFormat::Bpp8Cave,
                SpriteDecrypt::None,
                false,
                false,
                false,
                0x0000,
                0x40,
                256,
                0,
                0x1_0000,
                0,
                2000,
                1,
                false,
            ),
            CaveMachine::Guwange => (
                MemMapKind::Guwange,
                SoundKind::Ymz280b { clock_hz: 16_934_400 },
                16_000_000,
                0,
                0,
                320,
                240,
                320,
                240,
                0x8000,
                SpriteFormat::Bpp8Cave,
                SpriteDecrypt::None,
                false,
                false,
                false,
                0x0000,
                0x40,
                256,
                0,
                0x1_0000,
                0,
                2000,
                1,
                false,
            ),
            CaveMachine::UoPoko => (
                MemMapKind::UoPoko,
                SoundKind::Ymz280b { clock_hz: 16_934_400 },
                16_000_000,
                0,
                0,
                320,
                240,
                320,
                240,
                0x8000,
                SpriteFormat::Bpp4LsbNib,
                SpriteDecrypt::None,
                false,
                false,
                false,
                0x0000,
                0x40,
                256,
                0,
                0x1_0000,
                2,
                2000,
                1,
                false,
            ),
            CaveMachine::Gaia | CaveMachine::Theroes => (
                MemMapKind::Gaia,
                SoundKind::Ymz280b { clock_hz: 16_000_000 },
                16_000_000,
                0,
                0,
                320,
                224,
                320,
                240,
                0x8000,
                SpriteFormat::Bpp4LsbNib,
                SpriteDecrypt::None,
                false,
                false,
                false,
                0x0000,
                0x40,
                256,
                0,
                0x1_0000,
                0,
                2000,
                1,
                false,
            ),
            CaveMachine::HotdogSt => (
                MemMapKind::HotdogSt,
                SoundKind::Z80Ym2203Oki {
                    z80_hz: 4_000_000,
                    ym_hz: 4_000_000,
                    oki_hz: 2_000_000,
                    dual_oki: false,
                    nmk112: false,
                },
                16_000_000,
                0,
                0,
                384,
                240,
                384,
                240,
                0x0800,
                SpriteFormat::Bpp4LsbNib,
                SpriteDecrypt::None,
                false,
                false,
                false,
                0x0000,
                0x40,
                16,
                0,
                0x1_0000,
                0,
                2000,
                1,
                false,
            ),
            CaveMachine::Mazinger => (
                MemMapKind::Mazinger,
                SoundKind::Z80Ym2203Oki {
                    z80_hz: 4_000_000,
                    ym_hz: 4_000_000,
                    oki_hz: 1_056_000,
                    dual_oki: false,
                    nmk112: false,
                },
                16_000_000,
                0,
                0,
                384,
                240,
                384,
                240,
                0x4000,
                SpriteFormat::Bpp4LsbNib,
                SpriteDecrypt::Mazinger,
                false,
                true,
                false,
                0x0000,
                0x40,
                16,
                0,
                0x1_0000,
                3,
                2100,
                1,
                false,
            ),
            CaveMachine::Metmqstr => (
                MemMapKind::Metmqstr,
                SoundKind::Z80Ym2151DualOki {
                    z80_hz: 8_000_000,
                    ym_hz: 4_000_000,
                    oki_hz: 2_000_000,
                },
                16_000_000,
                0x7D,
                0,
                384,
                240,
                0x200,
                240,
                0x0800,
                SpriteFormat::Bpp4LsbNib,
                SpriteDecrypt::None,
                false,
                true,
                false,
                0x0000,
                0x40,
                16,
                0,
                0x1_0000,
                3,
                17376,
                1,
                false,
            ),
            CaveMachine::PwrInst2 | CaveMachine::PwrInst2a => (
                MemMapKind::PwrInst2,
                SoundKind::Z80Ym2203Oki {
                    z80_hz: 8_000_000,
                    ym_hz: 4_000_000,
                    oki_hz: 3_000_000,
                    dual_oki: true,
                    nmk112: true,
                },
                16_000_000,
                0x70,
                0,
                320,
                240,
                0x200,
                240,
                0x2800,
                SpriteFormat::Bpp4MsbNib,
                SpriteDecrypt::PwrInst2,
                true,
                false,
                true,
                0x0000,
                0x80,
                16,
                1,
                0x1_0000,
                4,
                2000,
                1,
                false,
            ),
            CaveMachine::SailorMn | CaveMachine::Agallet => (
                MemMapKind::SailorMn,
                SoundKind::Z80Ym2151DualOki {
                    z80_hz: 8_000_000,
                    ym_hz: 4_000_000,
                    oki_hz: 2_112_000,
                },
                16_000_000,
                1,
                0,
                320,
                240,
                321,
                240,
                0x2000,
                SpriteFormat::Bpp4LsbNib,
                if machine == CaveMachine::SailorMn {
                    SpriteDecrypt::SailorMn
                } else {
                    SpriteDecrypt::None
                },
                false,
                false,
                false,
                0x0000,
                0x40,
                16,
                0,
                0x1_0000,
                if machine == CaveMachine::SailorMn { 1 } else { 0 },
                if machine == CaveMachine::SailorMn { 2000 } else { 100 },
                1,
                false,
            ),
            CaveMachine::KoroKoro | CaveMachine::CrusherM => (
                if machine == CaveMachine::KoroKoro {
                    MemMapKind::KoroKoro
                } else {
                    MemMapKind::CrusherM
                },
                SoundKind::Ymz280b { clock_hz: 16_934_400 },
                16_000_000,
                0,
                0,
                320,
                240,
                320,
                240,
                0x4000,
                SpriteFormat::Bpp4LsbNib,
                SpriteDecrypt::None,
                false,
                false,
                false,
                0x3C00,
                0x40,
                16,
                0,
                0x8000,
                0,
                2000,
                2,
                false,
            ),
            CaveMachine::TJumpMan => (
                MemMapKind::TJumpMan,
                SoundKind::TJumpManOki,
                14_000_000,
                0x80,
                0,
                320,
                240,
                0x200,
                240,
                0x8000,
                SpriteFormat::Bpp4LsbNib,
                SpriteDecrypt::None,
                false,
                true,
                false,
                0x0000,
                0x40,
                256,
                0,
                0x1_0000,
                3,
                17376,
                1,
                true,
            ),
        };

        decrypt_sprite_rom(&mut spr_raw, spr_dec);
        let (spr_gfx, spr_mask) = decode_sprites(&spr_raw, spr_fmt);
        let spritegen = Sprite013::new(
            spr_gfx,
            spr_mask,
            spr_ram_bytes,
            spr_alt,
            spr_delay,
            spr_pwr2_colpri,
            spr_cbase,
            spr_ncols,
            spr_gran,
            0,
            spr_yoff,
            full_w,
            full_h,
            vis_w as i32,
        );

        let tilemaps = Self::build_tilemaps(machine, rom_set);

        let (l0_cbase, l0_ncols, l0_gran) = tilemaps
            .first()
            .map_or((0x0400, 0x40, 16), |t| (t.color_base, t.num_colors, t.granularity));
        let bg_pen = match kludge {
            2 | 4 => l0_cbase.wrapping_sub(l0_gran),
            _ => l0_cbase.wrapping_add((l0_ncols - 1).wrapping_mul(l0_gran)),
        };

        let layers_offs_x = 0x13;
        let layers_offs_y = if kludge == 4 { -0x11 } else { -0x12 };
        let row_offs_n = -1;
        let row_offs_f = if kludge == 1 { -1 } else { 1 };

        // Round palette size up to power of two for fast indexed masking.
        let pal_entries: usize = pal_entries;
        let pal_pow2 = pal_entries.next_power_of_two().max(0x800);
        let default_eeprom = rom_set.region("eeprom").map(<[u8]>::to_vec).unwrap_or_default();
        let mut eeprom = Eeprom93c46::new(eeprom_streaming);
        if !default_eeprom.is_empty() {
            eeprom.load_bytes(&default_eeprom);
        }

        let audio = CaveAudio::new(sound_kind, rom_set, machine);

        let mut board = Self {
            desc: rom_set.desc,
            machine,
            mem_map,
            m68k: M68kCpu::new(),
            m68k_clock_hz: m68k_hz,
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
            main_rom,
            user1_rom,
            work_ram: vec![0u16; 0x8000],
            extra_ram: vec![0u16; if machine == CaveMachine::Metmqstr { 0xC000 } else { 0x8000 }],
            pal_ram: vec![0u16; pal_pow2],
            pal_rgba: vec![[0, 0, 0, 0xFF]; pal_pow2],
            tilemaps,
            spritegen,
            vis_x,
            vis_y,
            vis_w,
            vis_h,
            layers_offs_x,
            layers_offs_y,
            row_offs_n,
            row_offs_f,
            bg_pen,
            kludge,
            time_vblank_irq_us: time_vblank_us,
            irq_level,
            vblank_irq: false,
            sound_irq: false,
            unknown_irq: false,
            agallet_vblank_irq: false,
            sailormn_tilebank: 0,
            startup_reset_pending: matches!(machine, CaveMachine::SailorMn | CaveMachine::Agallet),
            watchdog_cycles: 0,
            watchdog_limit: if matches!(machine, CaveMachine::Mazinger | CaveMachine::Metmqstr) {
                m68k_hz * 3
            } else {
                0
            },
            eeprom,
            default_eeprom,
            audio,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_phase: 0.0,
            input: FrameInput::default(),
            free_play: config.free_play,
            difficulty: config.difficulty,
            frame_count: 0,
            indexed_fb: vec![0u16; vis_w * vis_h],
            primap: vec![0u8; vis_w * vis_h],
            fb: Framebuffer::new(vis_w as u32, vis_h as u32),
        };
        board.reset();
        Ok(board)
    }

    fn build_tilemaps(machine: CaveMachine, rom_set: &LoadedRomSet) -> Vec<Tilemap038> {
        let load_layer = |idx: usize, fmt: TileFormat, overdump_half: bool| -> Vec<u8> {
            let name = format!("layer{idx}");
            let mut raw = rom_set.region(&name).map(<[u8]>::to_vec).unwrap_or_default();
            if overdump_half && raw.len() == 0x20_0000 {
                // MAME ROM_LOAD(0, 0x100000) + ROM_CONTINUE(0, 0x100000): use 2nd half.
                raw.copy_within(0x10_0000..0x20_0000, 0);
                raw.truncate(0x10_0000);
            }
            decode_tiles(&raw, fmt)
        };

        match machine {
            CaveMachine::DonPachi => vec![
                Tilemap038::new(load_layer(0, TileFormat::Bpp4Msb, false), 0x0400, 0x40, 16, false),
                Tilemap038::new(load_layer(1, TileFormat::Bpp4Msb, false), 0x0400, 0x40, 16, false),
                Tilemap038::new(load_layer(2, TileFormat::Bpp4Msb, false), 0x0400, 0x40, 16, true),
            ],
            CaveMachine::DoDonPachi => vec![
                Tilemap038::new(
                    load_layer(0, TileFormat::Bpp4Msb, false),
                    0x4000,
                    0x40,
                    256,
                    false,
                ),
                Tilemap038::new(
                    load_layer(1, TileFormat::Bpp4Msb, false),
                    0x4000,
                    0x40,
                    256,
                    false,
                ),
                Tilemap038::new(
                    load_layer(2, TileFormat::Bpp8Pair, false),
                    0x4000,
                    0x40,
                    256,
                    true,
                ),
            ],
            CaveMachine::DFeveron => vec![
                Tilemap038::new(load_layer(0, TileFormat::Bpp4Msb, false), 0x0400, 0x40, 16, false),
                Tilemap038::new(load_layer(1, TileFormat::Bpp4Msb, false), 0x0400, 0x40, 16, false),
            ],
            CaveMachine::Esprade
            | CaveMachine::Guwange
            | CaveMachine::Gaia
            | CaveMachine::Theroes => vec![
                Tilemap038::new(
                    load_layer(0, TileFormat::Bpp8Pair, false),
                    0x4000,
                    0x40,
                    256,
                    false,
                ),
                Tilemap038::new(
                    load_layer(1, TileFormat::Bpp8Pair, false),
                    0x4000,
                    0x40,
                    256,
                    false,
                ),
                Tilemap038::new(
                    load_layer(2, TileFormat::Bpp8Pair, false),
                    0x4000,
                    0x40,
                    256,
                    false,
                ),
            ],
            CaveMachine::UoPoko | CaveMachine::TJumpMan => vec![Tilemap038::new(
                load_layer(0, TileFormat::Bpp8Pair, false),
                0x4000,
                0x40,
                256,
                false,
            )],
            CaveMachine::KoroKoro | CaveMachine::CrusherM => vec![Tilemap038::new(
                load_layer(0, TileFormat::Bpp4Msb, false),
                0x0400,
                0x40,
                16,
                false,
            )],
            CaveMachine::HotdogSt => vec![
                Tilemap038::new(load_layer(0, TileFormat::Bpp4Msb, false), 0x0000, 0x40, 16, false),
                Tilemap038::new(load_layer(1, TileFormat::Bpp4Msb, false), 0x0000, 0x40, 16, false),
                Tilemap038::new(load_layer(2, TileFormat::Bpp4Msb, false), 0x0000, 0x40, 16, false),
            ],
            CaveMachine::Mazinger => vec![
                Tilemap038::new(load_layer(0, TileFormat::Bpp4Msb, false), 0x0000, 0x40, 16, true),
                Tilemap038::new(load_layer(1, TileFormat::Bpp6In8, false), 0x0400, 0x10, 64, true),
            ],
            CaveMachine::Metmqstr => vec![
                Tilemap038::new(load_layer(0, TileFormat::Bpp4Msb, true), 0x0400, 0x40, 16, false),
                Tilemap038::new(load_layer(1, TileFormat::Bpp4Msb, true), 0x0400, 0x40, 16, false),
                Tilemap038::new(load_layer(2, TileFormat::Bpp4Msb, true), 0x0400, 0x40, 16, false),
            ],
            CaveMachine::PwrInst2 | CaveMachine::PwrInst2a => vec![
                Tilemap038::new(load_layer(0, TileFormat::Bpp4Msb, false), 0x0800, 0x40, 16, false),
                Tilemap038::new(load_layer(1, TileFormat::Bpp4Msb, false), 0x1000, 0x40, 16, false),
                Tilemap038::new(load_layer(2, TileFormat::Bpp4Msb, false), 0x1800, 0x40, 16, false),
                Tilemap038::new(load_layer(3, TileFormat::Bpp4Msb, false), 0x2000, 0x40, 16, true),
            ],
            CaveMachine::SailorMn | CaveMachine::Agallet => {
                let is_agallet = machine == CaveMachine::Agallet;
                let mut l2_raw = rom_set.region("layer2").map(<[u8]>::to_vec).unwrap_or_default();
                let over_off = if is_agallet { 0x20_0000 } else { 0xE0_0000 };
                unpack_sailormn_layer2(&mut l2_raw, true, over_off);
                vec![
                    Tilemap038::new(
                        load_layer(0, TileFormat::Bpp4Msb, is_agallet),
                        0x0400,
                        0x40,
                        16,
                        false,
                    ),
                    Tilemap038::new(
                        load_layer(1, TileFormat::Bpp4Msb, false),
                        0x0800,
                        0x40,
                        16,
                        false,
                    ),
                    Tilemap038::new(
                        decode_tiles(&l2_raw, TileFormat::Bpp6Split),
                        0x0C00,
                        0x10,
                        64,
                        false,
                    ),
                ]
            }
        }
    }

    fn current_ipl(&self) -> u8 {
        if self.vblank_irq || self.sound_irq || self.unknown_irq { self.irq_level } else { 0 }
    }

    fn read_pad_dirs(input: &FrameInput, p: usize) -> (bool, bool, bool, bool) {
        let pad = input.pads[p];
        let ax = input.axes[p][0];
        let ay = input.axes[p][1];
        let up = pad.has(ArcadePad::UP) || ay > 10_000;
        let down = pad.has(ArcadePad::DOWN) || ay < -10_000;
        let left = pad.has(ArcadePad::LEFT) || ax < -10_000;
        let right = pad.has(ArcadePad::RIGHT) || ax > 10_000;
        (up, down, left, right)
    }

    fn read_in0(&self) -> u16 {
        let (u1, d1, l1, r1) = Self::read_pad_dirs(&self.input, 0);
        let p1 = self.input.pads[0];
        let (u2, d2, l2, r2) = Self::read_pad_dirs(&self.input, 1);
        let p2 = self.input.pads[1];
        let svc = self.input.service_active || p1.has(ArcadePad::TEST);
        let coin1 = p1.has(ArcadePad::COIN);
        let coin2 = p2.has(ArcadePad::COIN);

        match self.machine {
            CaveMachine::Guwange => {
                let mut v = 0xFFFFu16;
                if p1.has(ArcadePad::START) {
                    v &= !0x0001;
                }
                if u1 {
                    v &= !0x0002;
                }
                if d1 {
                    v &= !0x0004;
                }
                if l1 {
                    v &= !0x0008;
                }
                if r1 {
                    v &= !0x0010;
                }
                if p1.has(ArcadePad::BTN1) {
                    v &= !0x0020;
                }
                if p1.has(ArcadePad::BTN2) || p1.has(ArcadePad::BTN6) {
                    v &= !0x0040;
                }
                if p1.has(ArcadePad::BTN3) || p1.has(ArcadePad::BTN5) {
                    v &= !0x0080;
                }
                if p2.has(ArcadePad::START) {
                    v &= !0x0100;
                }
                if u2 {
                    v &= !0x0200;
                }
                if d2 {
                    v &= !0x0400;
                }
                if l2 {
                    v &= !0x0800;
                }
                if r2 {
                    v &= !0x1000;
                }
                if p2.has(ArcadePad::BTN1) {
                    v &= !0x2000;
                }
                if p2.has(ArcadePad::BTN2) || p2.has(ArcadePad::BTN6) {
                    v &= !0x4000;
                }
                if p2.has(ArcadePad::BTN3) || p2.has(ArcadePad::BTN5) {
                    v &= !0x8000;
                }
                v
            }
            CaveMachine::Gaia | CaveMachine::Theroes => {
                let mut v = 0xFFFFu16;
                if u1 {
                    v &= !0x0001;
                }
                if d1 {
                    v &= !0x0002;
                }
                if l1 {
                    v &= !0x0004;
                }
                if r1 {
                    v &= !0x0008;
                }
                if p1.has(ArcadePad::BTN1) {
                    v &= !0x0010;
                }
                if p1.has(ArcadePad::BTN2) {
                    v &= !0x0020;
                }
                if p1.has(ArcadePad::BTN3) {
                    v &= !0x0040;
                }
                if p1.has(ArcadePad::BTN4) {
                    v &= !0x0080;
                }
                if u2 {
                    v &= !0x0100;
                }
                if d2 {
                    v &= !0x0200;
                }
                if l2 {
                    v &= !0x0400;
                }
                if r2 {
                    v &= !0x0800;
                }
                if p2.has(ArcadePad::BTN1) {
                    v &= !0x1000;
                }
                if p2.has(ArcadePad::BTN2) {
                    v &= !0x2000;
                }
                if p2.has(ArcadePad::BTN3) {
                    v &= !0x4000;
                }
                if p2.has(ArcadePad::BTN4) {
                    v &= !0x8000;
                }
                v
            }
            CaveMachine::KoroKoro | CaveMachine::CrusherM => {
                let mut v = 0xFFFFu16;
                if coin1 {
                    v &= !0x0001;
                }
                if coin2 {
                    v &= !0x0002;
                }
                if p1.has(ArcadePad::BTN1) || p1.has(ArcadePad::START) {
                    v &= !0x0008;
                }
                if p1.has(ArcadePad::BTN2) {
                    v &= !0x0010;
                }
                if svc {
                    v &= !0x2000;
                }
                if p1.has(ArcadePad::SERVICE) {
                    v &= !0x4000;
                }
                v
            }
            CaveMachine::TJumpMan => {
                let mut v = 0xFFFFu16;
                if svc {
                    v &= !0x0001;
                }
                v = (v & !0x0008) | if self.eeprom.do_read() { 0x0008 } else { 0 };
                if p1.has(ArcadePad::BTN1) {
                    v &= !0x0040;
                }
                v
            }
            _ => {
                // Standard Cave IN0 (plus BTN4 on bit 10 for metmqstr/pwrinst2/plegends).
                let mut v = 0xFFFFu16;
                if u1 {
                    v &= !0x0001;
                }
                if d1 {
                    v &= !0x0002;
                }
                if l1 {
                    v &= !0x0004;
                }
                if r1 {
                    v &= !0x0008;
                }
                if p1.has(ArcadePad::BTN1) {
                    v &= !0x0010;
                }
                if p1.has(ArcadePad::BTN2) || p1.has(ArcadePad::BTN6) {
                    v &= !0x0020;
                }
                if p1.has(ArcadePad::BTN3) || p1.has(ArcadePad::BTN5) {
                    v &= !0x0040;
                }
                if p1.has(ArcadePad::START) {
                    v &= !0x0080;
                }
                if coin1 {
                    v &= !0x0100;
                }
                if svc {
                    v &= !0x0200;
                }
                if matches!(
                    self.machine,
                    CaveMachine::Metmqstr | CaveMachine::PwrInst2 | CaveMachine::PwrInst2a
                ) && p1.has(ArcadePad::BTN4)
                {
                    v &= !0x0400;
                }
                v
            }
        }
    }

    fn read_in1(&self) -> u16 {
        let (u2, d2, l2, r2) = Self::read_pad_dirs(&self.input, 1);
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let ee_bit = self.eeprom.do_read();
        let svc = self.input.service_active || p1.has(ArcadePad::TEST);

        match self.machine {
            CaveMachine::Guwange => {
                let mut v = 0xFF7Fu16;
                if p1.has(ArcadePad::COIN) {
                    v &= !0x0001;
                }
                if p2.has(ArcadePad::COIN) {
                    v &= !0x0002;
                }
                if svc {
                    v &= !0x0004;
                }
                if p1.has(ArcadePad::SERVICE) {
                    v &= !0x0008;
                }
                if ee_bit {
                    v |= 0x0080;
                }
                v
            }
            // Coins at bits 0-1, the test switch at 2, SERVICE 1 at 3, starts at 4-5 (MAME
            // `cave.cpp` `gaia` IN1).
            CaveMachine::Gaia | CaveMachine::Theroes => {
                let mut v = 0xFFFFu16;
                if p1.has(ArcadePad::COIN) {
                    v &= !0x0001;
                }
                if p2.has(ArcadePad::COIN) {
                    v &= !0x0002;
                }
                if svc {
                    v &= !0x0004;
                }
                if p1.has(ArcadePad::SERVICE) {
                    v &= !0x0008;
                }
                if p1.has(ArcadePad::START) {
                    v &= !0x0010;
                }
                if p2.has(ArcadePad::START) {
                    v &= !0x0020;
                }
                v
            }
            CaveMachine::KoroKoro | CaveMachine::CrusherM => {
                if ee_bit {
                    0xFFFF
                } else {
                    0xEFFF
                }
            }
            CaveMachine::TJumpMan => {
                let mut v = 0xFFFFu16;
                if p1.has(ArcadePad::START) || p1.has(ArcadePad::BTN3) {
                    v &= !0x0020;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x0040;
                }
                if p1.has(ArcadePad::BTN2) {
                    v &= !0x0080;
                }
                v
            }
            _ => {
                let mut v = 0xF7FFu16; // bit 11 is EEPROM DO (active high)
                if u2 {
                    v &= !0x0001;
                }
                if d2 {
                    v &= !0x0002;
                }
                if l2 {
                    v &= !0x0004;
                }
                if r2 {
                    v &= !0x0008;
                }
                if p2.has(ArcadePad::BTN1) {
                    v &= !0x0010;
                }
                if p2.has(ArcadePad::BTN2) || p2.has(ArcadePad::BTN6) {
                    v &= !0x0020;
                }
                if p2.has(ArcadePad::BTN3) || p2.has(ArcadePad::BTN5) {
                    v &= !0x0040;
                }
                if p2.has(ArcadePad::START) {
                    v &= !0x0080;
                }
                if p2.has(ArcadePad::COIN) {
                    v &= !0x0100;
                }
                if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                    v &= !0x0200;
                }
                if matches!(
                    self.machine,
                    CaveMachine::Metmqstr | CaveMachine::PwrInst2 | CaveMachine::PwrInst2a
                ) && p2.has(ArcadePad::BTN4)
                {
                    v &= !0x0400;
                }
                if ee_bit {
                    v |= 0x0800;
                }
                v
            }
        }
    }

    fn read_gaia_dsw(&self) -> u16 {
        // Language (bit 2) defaults to English on both sets; Free Play is bit 6 alone (MAME
        // `cave.cpp` `gaia` DSW).
        let mut v = 0xFFFBu16;
        if self.free_play {
            v &= !0x0040;
        }
        let diff_bits: u16 = match self.difficulty {
            Difficulty::Default | Difficulty::Normal => 0xC000,
            Difficulty::Easiest | Difficulty::Easy => 0x8000,
            Difficulty::Hard => 0x4000,
            Difficulty::Hardest => 0x0000,
        };
        v = (v & !0xC000) | diff_bits;
        v
    }

    fn write_pal_word(&mut self, word_idx: usize, data: u16, mask: u16) {
        if word_idx < self.pal_ram.len() {
            let val = (self.pal_ram[word_idx] & !mask) | (data & mask);
            self.pal_ram[word_idx] = val;
            self.pal_rgba[word_idx] = xgrb555_to_rgba(val);
        }
    }

    fn write_eeprom_std(&mut self, data: u8) {
        self.eeprom.set_di((data & 0x08) != 0);
        self.eeprom.set_cs((data & 0x02) != 0);
        self.eeprom.set_clk((data & 0x04) != 0);
    }

    fn write_eeprom_guwange(&mut self, data: u8) {
        self.eeprom.set_di((data & 0x80) != 0);
        self.eeprom.set_cs((data & 0x20) != 0);
        self.eeprom.set_clk((data & 0x40) != 0);
    }

    fn write_eeprom_korokoro(&mut self, data: u16, mask: u16) {
        if (mask & 0xFF00) != 0 {
            self.eeprom.set_di((data & 0x4000) != 0);
            self.eeprom.set_cs((data & 0x1000) != 0);
            self.eeprom.set_clk((data & 0x2000) != 0);
        }
    }

    fn write_eeprom_tjumpman(&mut self, data: u8) {
        self.eeprom.set_di((data & 0x20) != 0);
        self.eeprom.set_cs((data & 0x08) != 0);
        self.eeprom.set_clk((data & 0x10) != 0);
    }

    fn irq_cause_read(&mut self, word_off: usize) -> u16 {
        let mut res = 0x0003u16;
        if self.vblank_irq {
            res ^= 0x01;
        }
        if self.unknown_irq {
            res ^= 0x02;
        }
        if word_off == 2 {
            self.vblank_irq = false;
        }
        if word_off == 3 {
            self.unknown_irq = false;
        }
        if word_off == 0 {
            res &= !0x04;
            if !self.agallet_vblank_irq {
                res |= 0x04;
            }
        }
        res
    }

    fn pwrinst2_vctrl_write(&mut self, layer: usize, reg: usize, mut data: u16, mask: u16) {
        if reg == 2 {
            let pri = match data & 0x000F {
                1 => 0,
                2 => 1,
                4 => 2,
                _ => 3,
            };
            data = (data & !0x000F) | pri;
        }
        if let Some(tm) = self.tilemaps.get_mut(layer) {
            tm.vreg_write(reg, data, mask);
        }
    }

    fn read_word_bus(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match self.mem_map {
            MemMapKind::DonPachi => match a {
                0x00_0000..=0x07_FFFF => Self::read_rom_u16(&self.main_rom, a),
                0x10_0000..=0x10_FFFF => self.work_ram[((a - 0x10_0000) >> 1) as usize],
                0x20_0000..=0x20_7FFF => self.tilemaps[1].vram_read(a - 0x20_0000),
                0x30_0000..=0x30_7FFF => self.tilemaps[0].vram_read(a - 0x30_0000),
                0x40_0000..=0x40_7FFF => self.tilemaps[2].vram_read(a - 0x40_0000),
                0x50_0000..=0x50_FFFF => self.spritegen.spriteram[((a - 0x50_0000) >> 1) as usize],
                0x60_0000..=0x60_0005 => {
                    self.tilemaps[1].vreg_read(((a - 0x60_0000) >> 1) as usize)
                }
                0x70_0000..=0x70_0005 => {
                    self.tilemaps[0].vreg_read(((a - 0x70_0000) >> 1) as usize)
                }
                0x80_0000..=0x80_0005 => {
                    self.tilemaps[2].vreg_read(((a - 0x80_0000) >> 1) as usize)
                }
                0x90_0000..=0x90_0007 => self.irq_cause_read(((a - 0x90_0000) >> 1) as usize),
                0x90_0008..=0x90_007F => 0x0000,
                0xA0_8000..=0xA0_8FFF => self.pal_ram[((a - 0xA0_8000) >> 1) as usize],
                0xB0_0000..=0xB0_0003 => u16::from(self.audio.oki[0].read_status()),
                0xB0_0010..=0xB0_0013 => u16::from(self.audio.oki[1].read_status()),
                0xC0_0000 => self.read_in0(),
                0xC0_0002 => self.read_in1(),
                _ => 0xFFFF,
            },
            MemMapKind::DoDonPachi | MemMapKind::Esprade => match a {
                0x00_0000..=0x0F_FFFF => Self::read_rom_u16(&self.main_rom, a),
                0x10_0000..=0x10_FFFF => self.work_ram[((a - 0x10_0000) >> 1) as usize],
                0x30_0000..=0x30_0003 => {
                    let port = ((a >> 1) & 1) as u8;
                    u16::from(self.audio.ymz.read_port(port, &self.audio.ymz_rom))
                }
                0x40_0000..=0x40_FFFF => self.spritegen.spriteram[((a - 0x40_0000) >> 1) as usize],
                0x50_0000..=0x50_7FFF => self.tilemaps[0].vram_read(a - 0x50_0000),
                0x60_0000..=0x60_7FFF => self.tilemaps[1].vram_read(a - 0x60_0000),
                0x70_0000..=0x70_FFFF => self.tilemaps[2].vram_read(a - 0x70_0000),
                0x80_0000..=0x80_0007 => self.irq_cause_read(((a - 0x80_0000) >> 1) as usize),
                0x90_0000..=0x90_0005 => {
                    self.tilemaps[0].vreg_read(((a - 0x90_0000) >> 1) as usize)
                }
                0xA0_0000..=0xA0_0005 => {
                    self.tilemaps[1].vreg_read(((a - 0xA0_0000) >> 1) as usize)
                }
                0xB0_0000..=0xB0_0005 => {
                    self.tilemaps[2].vreg_read(((a - 0xB0_0000) >> 1) as usize)
                }
                0xC0_0000..=0xC0_FFFF => self.pal_ram[((a - 0xC0_0000) >> 1) as usize],
                0xD0_0000 => self.read_in0(),
                0xD0_0002 => self.read_in1(),
                _ => 0xFFFF,
            },
            MemMapKind::DFeveron => match a {
                0x00_0000..=0x0F_FFFF => Self::read_rom_u16(&self.main_rom, a),
                0x10_0000..=0x10_FFFF => self.work_ram[((a - 0x10_0000) >> 1) as usize],
                0x30_0000..=0x30_0003 => {
                    let port = ((a >> 1) & 1) as u8;
                    u16::from(self.audio.ymz.read_port(port, &self.audio.ymz_rom))
                }
                0x40_0000..=0x40_FFFF => self.spritegen.spriteram[((a - 0x40_0000) >> 1) as usize],
                0x50_0000..=0x50_7FFF => self.tilemaps[0].vram_read(a - 0x50_0000),
                0x60_0000..=0x60_7FFF => self.tilemaps[1].vram_read(a - 0x60_0000),
                0x70_8000..=0x70_8FFF => self.pal_ram[((a - 0x70_8000) >> 1) as usize],
                0x71_0C00..=0x71_0FFF => self.extra_ram[((a - 0x71_0C00) >> 1) as usize],
                0x80_0000..=0x80_0007 => self.irq_cause_read(((a - 0x80_0000) >> 1) as usize),
                0x90_0000..=0x90_0005 => {
                    self.tilemaps[0].vreg_read(((a - 0x90_0000) >> 1) as usize)
                }
                0xA0_0000..=0xA0_0005 => {
                    self.tilemaps[1].vreg_read(((a - 0xA0_0000) >> 1) as usize)
                }
                0xB0_0000 => self.read_in0(),
                0xB0_0002 => self.read_in1(),
                _ => 0xFFFF,
            },
            MemMapKind::Guwange => match a {
                0x00_0000..=0x0F_FFFF => Self::read_rom_u16(&self.main_rom, a),
                0x20_0000..=0x20_FFFF => self.work_ram[((a - 0x20_0000) >> 1) as usize],
                0x30_0000..=0x30_0007 => self.irq_cause_read(((a - 0x30_0000) >> 1) as usize),
                0x40_0000..=0x40_FFFF => self.spritegen.spriteram[((a - 0x40_0000) >> 1) as usize],
                0x50_0000..=0x50_7FFF => self.tilemaps[0].vram_read(a - 0x50_0000),
                0x60_0000..=0x60_7FFF => self.tilemaps[1].vram_read(a - 0x60_0000),
                0x70_0000..=0x70_7FFF => self.tilemaps[2].vram_read(a - 0x70_0000),
                0x80_0000..=0x80_0003 => {
                    let port = ((a >> 1) & 1) as u8;
                    u16::from(self.audio.ymz.read_port(port, &self.audio.ymz_rom))
                }
                0x90_0000..=0x90_0005 => {
                    self.tilemaps[0].vreg_read(((a - 0x90_0000) >> 1) as usize)
                }
                0xA0_0000..=0xA0_0005 => {
                    self.tilemaps[1].vreg_read(((a - 0xA0_0000) >> 1) as usize)
                }
                0xB0_0000..=0xB0_0005 => {
                    self.tilemaps[2].vreg_read(((a - 0xB0_0000) >> 1) as usize)
                }
                0xC0_0000..=0xC0_FFFF => self.pal_ram[((a - 0xC0_0000) >> 1) as usize],
                0xD0_0010 => self.read_in0(),
                0xD0_0012 => self.read_in1(),
                _ => 0xFFFF,
            },
            MemMapKind::UoPoko => match a {
                0x00_0000..=0x0F_FFFF => Self::read_rom_u16(&self.main_rom, a),
                0x10_0000..=0x10_FFFF => self.work_ram[((a - 0x10_0000) >> 1) as usize],
                0x30_0000..=0x30_0003 => {
                    let port = ((a >> 1) & 1) as u8;
                    u16::from(self.audio.ymz.read_port(port, &self.audio.ymz_rom))
                }
                0x40_0000..=0x40_FFFF => self.spritegen.spriteram[((a - 0x40_0000) >> 1) as usize],
                0x50_0000..=0x50_7FFF => self.tilemaps[0].vram_read(a - 0x50_0000),
                0x60_0000..=0x60_0007 => self.irq_cause_read(((a - 0x60_0000) >> 1) as usize),
                0x70_0000..=0x70_0005 => {
                    self.tilemaps[0].vreg_read(((a - 0x70_0000) >> 1) as usize)
                }
                0x80_0000..=0x80_FFFF => self.pal_ram[((a - 0x80_0000) >> 1) as usize],
                0x90_0000 => self.read_in0(),
                0x90_0002 => self.read_in1(),
                _ => 0xFFFF,
            },
            MemMapKind::Gaia => match a {
                0x00_0000..=0x0F_FFFF => Self::read_rom_u16(&self.main_rom, a),
                0x10_0000..=0x10_FFFF => self.work_ram[((a - 0x10_0000) >> 1) as usize],
                0x30_0000..=0x30_0003 => {
                    let port = ((a >> 1) & 1) as u8;
                    u16::from(self.audio.ymz.read_port(port, &self.audio.ymz_rom))
                }
                0x40_0000..=0x40_FFFF => self.spritegen.spriteram[((a - 0x40_0000) >> 1) as usize],
                0x50_0000..=0x50_7FFF => self.tilemaps[0].vram_read(a - 0x50_0000),
                0x50_8000..=0x50_FFFF => self.extra_ram[((a - 0x50_8000) >> 1) as usize & 0x3FFF],
                0x60_0000..=0x60_7FFF => self.tilemaps[1].vram_read(a - 0x60_0000),
                0x60_8000..=0x60_FFFF => self.extra_ram[((a - 0x60_8000) >> 1) as usize & 0x3FFF],
                0x70_0000..=0x70_7FFF => self.tilemaps[2].vram_read(a - 0x70_0000),
                0x70_8000..=0x70_FFFF => self.extra_ram[((a - 0x70_8000) >> 1) as usize & 0x3FFF],
                0x80_0000..=0x80_0007 => self.irq_cause_read(((a - 0x80_0000) >> 1) as usize),
                0x90_0000..=0x90_0005 => {
                    self.tilemaps[0].vreg_read(((a - 0x90_0000) >> 1) as usize)
                }
                0xA0_0000..=0xA0_0005 => {
                    self.tilemaps[1].vreg_read(((a - 0xA0_0000) >> 1) as usize)
                }
                0xB0_0000..=0xB0_0005 => {
                    self.tilemaps[2].vreg_read(((a - 0xB0_0000) >> 1) as usize)
                }
                0xC0_0000..=0xC0_FFFF => self.pal_ram[((a - 0xC0_0000) >> 1) as usize],
                0xD0_0010 => self.read_in0(),
                0xD0_0012 => self.read_in1(),
                0xD0_0014 => self.read_gaia_dsw(),
                _ => 0xFFFF,
            },
            MemMapKind::HotdogSt => match a {
                0x00_0000..=0x0F_FFFF => Self::read_rom_u16(&self.main_rom, a),
                0x30_0000..=0x30_FFFF => self.work_ram[((a - 0x30_0000) >> 1) as usize],
                0x40_8000..=0x40_8FFF => self.pal_ram[((a - 0x40_8000) >> 1) as usize],
                0x88_0000..=0x88_7FFF => self.tilemaps[0].vram_read(a - 0x88_0000),
                0x90_0000..=0x90_7FFF => self.tilemaps[1].vram_read(a - 0x90_0000),
                0x98_0000..=0x98_7FFF => self.tilemaps[2].vram_read(a - 0x98_0000),
                0xA8_0000..=0xA8_0007 => self.irq_cause_read(((a - 0xA8_0000) >> 1) as usize),
                0xB0_0000..=0xB0_0005 => {
                    self.tilemaps[0].vreg_read(((a - 0xB0_0000) >> 1) as usize)
                }
                0xB8_0000..=0xB8_0005 => {
                    self.tilemaps[1].vreg_read(((a - 0xB8_0000) >> 1) as usize)
                }
                0xC0_0000..=0xC0_0005 => {
                    self.tilemaps[2].vreg_read(((a - 0xC0_0000) >> 1) as usize)
                }
                0xC8_0000 => self.read_in0(),
                0xC8_0002 => self.read_in1(),
                0xF0_0000..=0xF0_FFFF => self.spritegen.spriteram[((a - 0xF0_0000) >> 1) as usize],
                _ => 0xFFFF,
            },
            MemMapKind::Mazinger => match a {
                0x00_0000..=0x07_FFFF => Self::read_rom_u16(&self.main_rom, a),
                0x10_0000..=0x10_FFFF => self.work_ram[((a - 0x10_0000) >> 1) as usize],
                0x20_0000..=0x20_FFFF => self.spritegen.spriteram[((a - 0x20_0000) >> 1) as usize],
                0x30_0000..=0x30_0007 => self.irq_cause_read(((a - 0x30_0000) >> 1) as usize),
                0x30_006E => self.audio.sound_ack_read(),
                0x40_0000..=0x40_7FFF => self.tilemaps[1].vram_read(a - 0x40_0000),
                0x50_0000..=0x50_7FFF => self.tilemaps[0].vram_read(a - 0x50_0000),
                0x60_0000..=0x60_0005 => {
                    self.tilemaps[1].vreg_read(((a - 0x60_0000) >> 1) as usize)
                }
                0x70_0000..=0x70_0005 => {
                    self.tilemaps[0].vreg_read(((a - 0x70_0000) >> 1) as usize)
                }
                0x80_0000 => self.read_in0(),
                0x80_0002 => self.read_in1(),
                0xC0_8000..=0xC0_FFFF => self.pal_ram[((a - 0xC0_8000) >> 1) as usize],
                0xD0_0000..=0xD7_FFFF => Self::read_rom_u16(&self.user1_rom, a - 0xD0_0000),
                _ => 0xFFFF,
            },
            MemMapKind::Metmqstr => match a {
                0x00_0000..=0x27_FFFF => Self::read_rom_u16(&self.main_rom, a),
                0x40_8000..=0x40_8FFF => self.pal_ram[((a - 0x40_8000) >> 1) as usize],
                0x60_0000 => {
                    self.watchdog_cycles = 0;
                    0xFFFF
                }
                0x88_0000..=0x88_7FFF => self.tilemaps[2].vram_read(a - 0x88_0000),
                0x88_8000..=0x88_FFFF => self.extra_ram[((a - 0x88_8000) >> 1) as usize & 0x3FFF],
                0x90_0000..=0x90_7FFF => self.tilemaps[1].vram_read(a - 0x90_0000),
                0x90_8000..=0x90_FFFF => {
                    self.extra_ram[0x4000 + (((a - 0x90_8000) >> 1) as usize & 0x3FFF)]
                }
                0x98_0000..=0x98_7FFF => self.tilemaps[0].vram_read(a - 0x98_0000),
                0x98_8000..=0x98_FFFF => {
                    self.extra_ram[0x8000 + (((a - 0x98_8000) >> 1) as usize & 0x3FFF)]
                }
                0xA8_0000..=0xA8_0007 => self.irq_cause_read(((a - 0xA8_0000) >> 1) as usize),
                0xA8_006C => self.audio.sound_flags_ack_read(),
                0xA8_006E => self.audio.sound_ack_read(),
                0xB0_0000..=0xB0_0005 => {
                    self.tilemaps[2].vreg_read(((a - 0xB0_0000) >> 1) as usize)
                }
                0xB8_0000..=0xB8_0005 => {
                    self.tilemaps[1].vreg_read(((a - 0xB8_0000) >> 1) as usize)
                }
                0xC0_0000..=0xC0_0005 => {
                    self.tilemaps[0].vreg_read(((a - 0xC0_0000) >> 1) as usize)
                }
                0xC8_0000 => self.read_in0(),
                0xC8_0002 => self.read_in1(),
                0xF0_0000..=0xF0_FFFF => self.spritegen.spriteram[((a - 0xF0_0000) >> 1) as usize],
                _ => 0xFFFF,
            },
            MemMapKind::PwrInst2 => match a {
                0x00_0000..=0x1F_FFFF => Self::read_rom_u16(&self.main_rom, a),
                0x40_0000..=0x40_FFFF => self.work_ram[((a - 0x40_0000) >> 1) as usize],
                0x50_0000 => self.read_in0(),
                0x50_0002 => self.read_in1(),
                0x60_0000..=0x6F_FFFF => Self::read_rom_u16(&self.user1_rom, a - 0x60_0000),
                0x80_0000..=0x80_7FFF => self.tilemaps[2].vram_read(a - 0x80_0000),
                0x88_0000..=0x88_7FFF => self.tilemaps[0].vram_read(a - 0x88_0000),
                0x90_0000..=0x90_7FFF => self.tilemaps[1].vram_read(a - 0x90_0000),
                0x98_0000..=0x98_7FFF => self.tilemaps[3].vram_read(a - 0x98_0000),
                0xA0_0000..=0xA0_FFFF => self.spritegen.spriteram[((a - 0xA0_0000) >> 1) as usize],
                0xA1_0000..=0xA1_FFFF => self.extra_ram[((a - 0xA1_0000) >> 1) as usize],
                0xA8_0000..=0xA8_0007 => self.irq_cause_read(((a - 0xA8_0000) >> 1) as usize),
                0xA8_0008..=0xA8_007F => 0x0000,
                0xB0_0000..=0xB0_0005 => {
                    self.tilemaps[2].vreg_read(((a - 0xB0_0000) >> 1) as usize)
                }
                0xB8_0000..=0xB8_0005 => {
                    self.tilemaps[0].vreg_read(((a - 0xB8_0000) >> 1) as usize)
                }
                0xC0_0000..=0xC0_0005 => {
                    self.tilemaps[1].vreg_read(((a - 0xC0_0000) >> 1) as usize)
                }
                0xC8_0000..=0xC8_0005 => {
                    self.tilemaps[3].vreg_read(((a - 0xC8_0000) >> 1) as usize)
                }
                0xD8_0000 => self.audio.sound_ack_read(),
                0xE8_0000 => {
                    if self.eeprom.do_read() {
                        0xFFFF
                    } else {
                        0xFFF7
                    }
                }
                0xF0_0000..=0xF0_4FFF => self.pal_ram[((a - 0xF0_0000) >> 1) as usize],
                _ => 0xFFFF,
            },
            MemMapKind::SailorMn => match a {
                0x00_0000..=0x07_FFFF => Self::read_rom_u16(&self.main_rom, a),
                0x10_0000..=0x10_FFFF => self.work_ram[((a - 0x10_0000) >> 1) as usize],
                0x11_0000 => self.extra_ram[0],
                0x20_0000..=0x3F_FFFF => Self::read_rom_u16(&self.main_rom, a),
                0x40_0000..=0x40_7FFF => self.extra_ram[((a - 0x40_0000) >> 1) as usize & 0x3FFF],
                0x40_8000..=0x40_BFFF => self.pal_ram[((a - 0x40_8000) >> 1) as usize],
                0x40_C000..=0x40_FFFF => self.extra_ram[((a - 0x40_C000) >> 1) as usize & 0x3FFF],
                0x41_0000 => self.extra_ram[1],
                0x50_0000..=0x50_FFFF => self.spritegen.spriteram[((a - 0x50_0000) >> 1) as usize],
                0x51_0000 => self.extra_ram[2],
                0x60_0000 => self.read_in0(),
                0x60_0002 => self.read_in1(),
                0x80_0000..=0x80_7FFF => self.tilemaps[0].vram_read(a - 0x80_0000),
                0x88_0000..=0x88_7FFF => self.tilemaps[1].vram_read(a - 0x88_0000),
                0x90_0000..=0x90_7FFF => self.tilemaps[2].vram_read(a - 0x90_0000),
                0x90_8000 => self.extra_ram[3],
                0xA0_0000..=0xA0_0005 => {
                    self.tilemaps[0].vreg_read(((a - 0xA0_0000) >> 1) as usize)
                }
                0xA8_0000..=0xA8_0005 => {
                    self.tilemaps[1].vreg_read(((a - 0xA8_0000) >> 1) as usize)
                }
                0xB0_0000..=0xB0_0005 => {
                    self.tilemaps[2].vreg_read(((a - 0xB0_0000) >> 1) as usize)
                }
                0xB8_0000..=0xB8_0007 => self.irq_cause_read(((a - 0xB8_0000) >> 1) as usize),
                0xB8_006C => self.audio.sound_flags_ack_read(),
                0xB8_006E => self.audio.sound_ack_read(),
                _ => 0xFFFF,
            },
            MemMapKind::KoroKoro => match a {
                0x00_0000..=0x07_FFFF => Self::read_rom_u16(&self.main_rom, a),
                0x1C_0000..=0x1C_0007 => self.irq_cause_read(((a - 0x1C_0000) >> 1) as usize),
                0x24_0000..=0x24_0003 => {
                    let port = ((a >> 1) & 1) as u8;
                    u16::from(self.audio.ymz.read_port(port, &self.audio.ymz_rom))
                }
                0x28_0000 => self.read_in0(),
                0x28_0002 => self.read_in1(),
                0x30_0000..=0x30_FFFF => self.work_ram[((a - 0x30_0000) >> 1) as usize],
                _ => 0xFFFF,
            },
            MemMapKind::CrusherM => match a {
                0x00_0000..=0x07_FFFF => Self::read_rom_u16(&self.main_rom, a),
                0x24_0000..=0x24_0003 => {
                    let port = ((a >> 1) & 1) as u8;
                    u16::from(self.audio.ymz.read_port(port, &self.audio.ymz_rom))
                }
                0x28_0000 => self.read_in0(),
                0x28_0002 => self.read_in1(),
                0x30_0000..=0x30_0007 => self.irq_cause_read(((a - 0x30_0000) >> 1) as usize),
                0x34_0000..=0x34_FFFF => self.work_ram[((a - 0x34_0000) >> 1) as usize],
                _ => 0xFFFF,
            },
            MemMapKind::TJumpMan => match a {
                0x00_0000..=0x07_FFFF => Self::read_rom_u16(&self.main_rom, a),
                0x10_0000..=0x10_FFFF => self.work_ram[((a - 0x10_0000) >> 1) as usize],
                0x20_0000..=0x20_FFFF => self.spritegen.spriteram[((a - 0x20_0000) >> 1) as usize],
                0x30_0000..=0x30_7FFF => self.tilemaps[0].vram_read(a - 0x30_0000),
                0x50_0000..=0x50_FFFF => self.pal_ram[((a - 0x50_0000) >> 1) as usize],
                0x60_0000 => self.read_in0(),
                0x60_0002 => self.read_in1(),
                0x70_0000..=0x70_0007 => self.irq_cause_read(((a - 0x70_0000) >> 1) as usize),
                0x80_0000 => u16::from(self.audio.oki[0].read_status()),
                _ => 0xFFFF,
            },
        }
    }

    fn write_word_bus(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        let write_u16 = |slot: &mut u16| {
            *slot = (*slot & !mask) | (data & mask);
        };
        let hi_byte = (data >> 8) as u8;
        let lo_byte = (data & 0xFF) as u8;

        match self.mem_map {
            MemMapKind::DonPachi => match a {
                0x10_0000..=0x10_FFFF => {
                    write_u16(&mut self.work_ram[((a - 0x10_0000) >> 1) as usize])
                }
                0x20_0000..=0x20_7FFF => self.tilemaps[1].vram_write(a - 0x20_0000, data, mask),
                0x30_0000..=0x30_7FFF => self.tilemaps[0].vram_write(a - 0x30_0000, data, mask),
                0x40_0000..=0x40_7FFF => self.tilemaps[2].vram_write(a - 0x40_0000, data, mask),
                0x50_0000..=0x50_FFFF => {
                    write_u16(&mut self.spritegen.spriteram[((a - 0x50_0000) >> 1) as usize]);
                }
                0x60_0000..=0x60_0005 => {
                    self.tilemaps[1].vreg_write(((a - 0x60_0000) >> 1) as usize, data, mask);
                }
                0x70_0000..=0x70_0005 => {
                    self.tilemaps[0].vreg_write(((a - 0x70_0000) >> 1) as usize, data, mask);
                }
                0x80_0000..=0x80_0005 => {
                    self.tilemaps[2].vreg_write(((a - 0x80_0000) >> 1) as usize, data, mask);
                }
                0x90_0000..=0x90_007F => {
                    write_u16(&mut self.spritegen.videoregs[((a - 0x90_0000) >> 1) as usize]);
                }
                0xA0_8000..=0xA0_8FFF => {
                    self.write_pal_word(((a - 0xA0_8000) >> 1) as usize, data, mask);
                }
                0xB0_0000..=0xB0_0003 if (mask & 0x00FF) != 0 => {
                    self.audio.oki[0].write(lo_byte, &self.audio.oki_view[0]);
                }
                0xB0_0010..=0xB0_0013 if (mask & 0x00FF) != 0 => {
                    self.audio.oki[1].write(lo_byte, &self.audio.oki_view[1]);
                }
                0xB0_0020..=0xB0_002F if (mask & 0x00FF) != 0 => {
                    self.audio.nmk112_write(((a - 0xB0_0020) >> 1) as usize, lo_byte);
                }
                0xD0_0000 if (mask & 0xFF00) != 0 => self.write_eeprom_std(hi_byte),
                _ => {}
            },
            MemMapKind::DoDonPachi | MemMapKind::Esprade => match a {
                0x10_0000..=0x10_FFFF => {
                    write_u16(&mut self.work_ram[((a - 0x10_0000) >> 1) as usize])
                }
                0x30_0000..=0x30_0003 if (mask & 0x00FF) != 0 => {
                    self.audio.ymz.write_port(((a >> 1) & 1) as u8, lo_byte);
                }
                0x40_0000..=0x40_FFFF => {
                    write_u16(&mut self.spritegen.spriteram[((a - 0x40_0000) >> 1) as usize]);
                }
                0x50_0000..=0x50_7FFF => self.tilemaps[0].vram_write(a - 0x50_0000, data, mask),
                0x60_0000..=0x60_7FFF => self.tilemaps[1].vram_write(a - 0x60_0000, data, mask),
                0x70_0000..=0x70_FFFF => self.tilemaps[2].vram_write(a - 0x70_0000, data, mask),
                0x80_0000..=0x80_007F => {
                    write_u16(&mut self.spritegen.videoregs[((a - 0x80_0000) >> 1) as usize]);
                }
                0x90_0000..=0x90_0005 => {
                    self.tilemaps[0].vreg_write(((a - 0x90_0000) >> 1) as usize, data, mask);
                }
                0xA0_0000..=0xA0_0005 => {
                    self.tilemaps[1].vreg_write(((a - 0xA0_0000) >> 1) as usize, data, mask);
                }
                0xB0_0000..=0xB0_0005 => {
                    self.tilemaps[2].vreg_write(((a - 0xB0_0000) >> 1) as usize, data, mask);
                }
                0xC0_0000..=0xC0_FFFF => {
                    self.write_pal_word(((a - 0xC0_0000) >> 1) as usize, data, mask);
                }
                0xE0_0000 if (mask & 0xFF00) != 0 => self.write_eeprom_std(hi_byte),
                _ => {}
            },
            MemMapKind::DFeveron => match a {
                0x10_0000..=0x10_FFFF => {
                    write_u16(&mut self.work_ram[((a - 0x10_0000) >> 1) as usize])
                }
                0x30_0000..=0x30_0003 if (mask & 0x00FF) != 0 => {
                    self.audio.ymz.write_port(((a >> 1) & 1) as u8, lo_byte);
                }
                0x40_0000..=0x40_FFFF => {
                    write_u16(&mut self.spritegen.spriteram[((a - 0x40_0000) >> 1) as usize]);
                }
                0x50_0000..=0x50_7FFF => self.tilemaps[0].vram_write(a - 0x50_0000, data, mask),
                0x60_0000..=0x60_7FFF => self.tilemaps[1].vram_write(a - 0x60_0000, data, mask),
                0x70_8000..=0x70_8FFF => {
                    self.write_pal_word(((a - 0x70_8000) >> 1) as usize, data, mask);
                }
                0x71_0C00..=0x71_0FFF => {
                    write_u16(&mut self.extra_ram[((a - 0x71_0C00) >> 1) as usize]);
                }
                0x80_0000..=0x80_007F => {
                    write_u16(&mut self.spritegen.videoregs[((a - 0x80_0000) >> 1) as usize]);
                }
                0x90_0000..=0x90_0005 => {
                    self.tilemaps[0].vreg_write(((a - 0x90_0000) >> 1) as usize, data, mask);
                }
                0xA0_0000..=0xA0_0005 => {
                    self.tilemaps[1].vreg_write(((a - 0xA0_0000) >> 1) as usize, data, mask);
                }
                0xC0_0000 if (mask & 0xFF00) != 0 => self.write_eeprom_std(hi_byte),
                _ => {}
            },
            MemMapKind::Guwange => match a {
                0x20_0000..=0x20_FFFF => {
                    write_u16(&mut self.work_ram[((a - 0x20_0000) >> 1) as usize])
                }
                0x30_0000..=0x30_007F => {
                    write_u16(&mut self.spritegen.videoregs[((a - 0x30_0000) >> 1) as usize]);
                }
                0x40_0000..=0x40_FFFF => {
                    write_u16(&mut self.spritegen.spriteram[((a - 0x40_0000) >> 1) as usize]);
                }
                0x50_0000..=0x50_7FFF => self.tilemaps[0].vram_write(a - 0x50_0000, data, mask),
                0x60_0000..=0x60_7FFF => self.tilemaps[1].vram_write(a - 0x60_0000, data, mask),
                0x70_0000..=0x70_7FFF => self.tilemaps[2].vram_write(a - 0x70_0000, data, mask),
                0x80_0000..=0x80_0003 if (mask & 0x00FF) != 0 => {
                    self.audio.ymz.write_port(((a >> 1) & 1) as u8, lo_byte);
                }
                0x90_0000..=0x90_0005 => {
                    self.tilemaps[0].vreg_write(((a - 0x90_0000) >> 1) as usize, data, mask);
                }
                0xA0_0000..=0xA0_0005 => {
                    self.tilemaps[1].vreg_write(((a - 0xA0_0000) >> 1) as usize, data, mask);
                }
                0xB0_0000..=0xB0_0005 => {
                    self.tilemaps[2].vreg_write(((a - 0xB0_0000) >> 1) as usize, data, mask);
                }
                0xC0_0000..=0xC0_FFFF => {
                    self.write_pal_word(((a - 0xC0_0000) >> 1) as usize, data, mask);
                }
                0xD0_0010 if (mask & 0x00FF) != 0 => self.write_eeprom_guwange(lo_byte),
                _ => {}
            },
            MemMapKind::UoPoko => match a {
                0x10_0000..=0x10_FFFF => {
                    write_u16(&mut self.work_ram[((a - 0x10_0000) >> 1) as usize])
                }
                0x30_0000..=0x30_0003 if (mask & 0x00FF) != 0 => {
                    self.audio.ymz.write_port(((a >> 1) & 1) as u8, lo_byte);
                }
                0x40_0000..=0x40_FFFF => {
                    write_u16(&mut self.spritegen.spriteram[((a - 0x40_0000) >> 1) as usize]);
                }
                0x50_0000..=0x50_7FFF => self.tilemaps[0].vram_write(a - 0x50_0000, data, mask),
                0x60_0000..=0x60_007F => {
                    write_u16(&mut self.spritegen.videoregs[((a - 0x60_0000) >> 1) as usize]);
                }
                0x70_0000..=0x70_0005 => {
                    self.tilemaps[0].vreg_write(((a - 0x70_0000) >> 1) as usize, data, mask);
                }
                0x80_0000..=0x80_FFFF => {
                    self.write_pal_word(((a - 0x80_0000) >> 1) as usize, data, mask);
                }
                0xA0_0000 if (mask & 0xFF00) != 0 => self.write_eeprom_std(hi_byte),
                _ => {}
            },
            MemMapKind::Gaia => match a {
                0x10_0000..=0x10_FFFF => {
                    write_u16(&mut self.work_ram[((a - 0x10_0000) >> 1) as usize])
                }
                0x30_0000..=0x30_0003 if (mask & 0x00FF) != 0 => {
                    self.audio.ymz.write_port(((a >> 1) & 1) as u8, lo_byte);
                }
                0x40_0000..=0x40_FFFF => {
                    write_u16(&mut self.spritegen.spriteram[((a - 0x40_0000) >> 1) as usize]);
                }
                0x50_0000..=0x50_7FFF => self.tilemaps[0].vram_write(a - 0x50_0000, data, mask),
                0x50_8000..=0x50_FFFF => {
                    write_u16(&mut self.extra_ram[((a - 0x50_8000) >> 1) as usize & 0x3FFF]);
                }
                0x60_0000..=0x60_7FFF => self.tilemaps[1].vram_write(a - 0x60_0000, data, mask),
                0x60_8000..=0x60_FFFF => {
                    write_u16(&mut self.extra_ram[((a - 0x60_8000) >> 1) as usize & 0x3FFF]);
                }
                0x70_0000..=0x70_7FFF => self.tilemaps[2].vram_write(a - 0x70_0000, data, mask),
                0x70_8000..=0x70_FFFF => {
                    write_u16(&mut self.extra_ram[((a - 0x70_8000) >> 1) as usize & 0x3FFF]);
                }
                0x80_0000..=0x80_007F => {
                    write_u16(&mut self.spritegen.videoregs[((a - 0x80_0000) >> 1) as usize]);
                }
                0x90_0000..=0x90_0005 => {
                    self.tilemaps[0].vreg_write(((a - 0x90_0000) >> 1) as usize, data, mask);
                }
                0xA0_0000..=0xA0_0005 => {
                    self.tilemaps[1].vreg_write(((a - 0xA0_0000) >> 1) as usize, data, mask);
                }
                0xB0_0000..=0xB0_0005 => {
                    self.tilemaps[2].vreg_write(((a - 0xB0_0000) >> 1) as usize, data, mask);
                }
                0xC0_0000..=0xC0_FFFF => {
                    self.write_pal_word(((a - 0xC0_0000) >> 1) as usize, data, mask);
                }
                _ => {}
            },
            MemMapKind::HotdogSt => match a {
                0x30_0000..=0x30_FFFF => {
                    write_u16(&mut self.work_ram[((a - 0x30_0000) >> 1) as usize])
                }
                0x40_8000..=0x40_8FFF => {
                    self.write_pal_word(((a - 0x40_8000) >> 1) as usize, data, mask);
                }
                0x88_0000..=0x88_7FFF => self.tilemaps[0].vram_write(a - 0x88_0000, data, mask),
                0x90_0000..=0x90_7FFF => self.tilemaps[1].vram_write(a - 0x90_0000, data, mask),
                0x98_0000..=0x98_7FFF => self.tilemaps[2].vram_write(a - 0x98_0000, data, mask),
                0xA8_006E => self.audio.send_sound_cmd(data, self.machine),
                0xA8_0000..=0xA8_007F => {
                    write_u16(&mut self.spritegen.videoregs[((a - 0xA8_0000) >> 1) as usize]);
                }
                0xB0_0000..=0xB0_0005 => {
                    self.tilemaps[0].vreg_write(((a - 0xB0_0000) >> 1) as usize, data, mask);
                }
                0xB8_0000..=0xB8_0005 => {
                    self.tilemaps[1].vreg_write(((a - 0xB8_0000) >> 1) as usize, data, mask);
                }
                0xC0_0000..=0xC0_0005 => {
                    self.tilemaps[2].vreg_write(((a - 0xC0_0000) >> 1) as usize, data, mask);
                }
                0xD0_0000 if (mask & 0xFF00) != 0 => self.write_eeprom_std(hi_byte),
                0xF0_0000..=0xF0_FFFF => {
                    write_u16(&mut self.spritegen.spriteram[((a - 0xF0_0000) >> 1) as usize]);
                }
                _ => {}
            },
            MemMapKind::Mazinger => match a {
                0x10_0000..=0x10_FFFF => {
                    write_u16(&mut self.work_ram[((a - 0x10_0000) >> 1) as usize])
                }
                0x20_0000..=0x20_FFFF => {
                    write_u16(&mut self.spritegen.spriteram[((a - 0x20_0000) >> 1) as usize]);
                }
                0x30_0068 => self.watchdog_cycles = 0,
                0x30_006E => self.audio.send_sound_cmd(data, self.machine),
                0x30_0000..=0x30_007F => {
                    write_u16(&mut self.spritegen.videoregs[((a - 0x30_0000) >> 1) as usize]);
                }
                0x40_0000..=0x40_7FFF => self.tilemaps[1].vram_write(a - 0x40_0000, data, mask),
                0x50_0000..=0x50_7FFF => self.tilemaps[0].vram_write(a - 0x50_0000, data, mask),
                0x60_0000..=0x60_0005 => {
                    self.tilemaps[1].vreg_write(((a - 0x60_0000) >> 1) as usize, data, mask);
                }
                0x70_0000..=0x70_0005 => {
                    self.tilemaps[0].vreg_write(((a - 0x70_0000) >> 1) as usize, data, mask);
                }
                0x90_0000 if (mask & 0xFF00) != 0 => self.write_eeprom_std(hi_byte),
                0xC0_8000..=0xC0_FFFF => {
                    self.write_pal_word(((a - 0xC0_8000) >> 1) as usize, data, mask);
                }
                _ => {}
            },
            MemMapKind::Metmqstr => match a {
                0x40_8000..=0x40_8FFF => {
                    self.write_pal_word(((a - 0x40_8000) >> 1) as usize, data, mask);
                }
                0x88_0000..=0x88_7FFF => self.tilemaps[2].vram_write(a - 0x88_0000, data, mask),
                0x88_8000..=0x88_FFFF => {
                    write_u16(&mut self.extra_ram[((a - 0x88_8000) >> 1) as usize & 0x3FFF]);
                }
                0x90_0000..=0x90_7FFF => self.tilemaps[1].vram_write(a - 0x90_0000, data, mask),
                0x90_8000..=0x90_FFFF => {
                    write_u16(
                        &mut self.extra_ram[0x4000 + (((a - 0x90_8000) >> 1) as usize & 0x3FFF)],
                    );
                }
                0x98_0000..=0x98_7FFF => self.tilemaps[0].vram_write(a - 0x98_0000, data, mask),
                0x98_8000..=0x98_FFFF => {
                    write_u16(
                        &mut self.extra_ram[0x8000 + (((a - 0x98_8000) >> 1) as usize & 0x3FFF)],
                    );
                }
                0xA8_0068 => self.watchdog_cycles = 0,
                0xA8_006E => self.audio.send_sound_cmd(data, self.machine),
                0xA8_0000..=0xA8_007F => {
                    write_u16(&mut self.spritegen.videoregs[((a - 0xA8_0000) >> 1) as usize]);
                }
                0xB0_0000..=0xB0_0005 => {
                    self.tilemaps[2].vreg_write(((a - 0xB0_0000) >> 1) as usize, data, mask);
                }
                0xB8_0000..=0xB8_0005 => {
                    self.tilemaps[1].vreg_write(((a - 0xB8_0000) >> 1) as usize, data, mask);
                }
                0xC0_0000..=0xC0_0005 => {
                    self.tilemaps[0].vreg_write(((a - 0xC0_0000) >> 1) as usize, data, mask);
                }
                0xD0_0000 if (mask & 0xFF00) != 0 && (hi_byte & 1) == 0 => {
                    self.write_eeprom_std(hi_byte);
                }
                0xF0_0000..=0xF0_FFFF => {
                    write_u16(&mut self.spritegen.spriteram[((a - 0xF0_0000) >> 1) as usize]);
                }
                _ => {}
            },
            MemMapKind::PwrInst2 => match a {
                0x40_0000..=0x40_FFFF => {
                    write_u16(&mut self.work_ram[((a - 0x40_0000) >> 1) as usize])
                }
                0x70_0000 if (mask & 0xFF00) != 0 => self.write_eeprom_std(hi_byte),
                0x80_0000..=0x80_7FFF => self.tilemaps[2].vram_write(a - 0x80_0000, data, mask),
                0x88_0000..=0x88_7FFF => self.tilemaps[0].vram_write(a - 0x88_0000, data, mask),
                0x90_0000..=0x90_7FFF => self.tilemaps[1].vram_write(a - 0x90_0000, data, mask),
                0x98_0000..=0x98_7FFF => self.tilemaps[3].vram_write(a - 0x98_0000, data, mask),
                0xA0_0000..=0xA0_FFFF => {
                    write_u16(&mut self.spritegen.spriteram[((a - 0xA0_0000) >> 1) as usize]);
                }
                0xA1_0000..=0xA1_FFFF => {
                    write_u16(&mut self.extra_ram[((a - 0xA1_0000) >> 1) as usize]);
                }
                0xA8_0000..=0xA8_007F => {
                    write_u16(&mut self.spritegen.videoregs[((a - 0xA8_0000) >> 1) as usize]);
                }
                0xB0_0000..=0xB0_0005 => {
                    self.pwrinst2_vctrl_write(2, ((a - 0xB0_0000) >> 1) as usize, data, mask);
                }
                0xB8_0000..=0xB8_0005 => {
                    self.pwrinst2_vctrl_write(0, ((a - 0xB8_0000) >> 1) as usize, data, mask);
                }
                0xC0_0000..=0xC0_0005 => {
                    self.pwrinst2_vctrl_write(1, ((a - 0xC0_0000) >> 1) as usize, data, mask);
                }
                0xC8_0000..=0xC8_0005 => {
                    self.pwrinst2_vctrl_write(3, ((a - 0xC8_0000) >> 1) as usize, data, mask);
                }
                0xE0_0000 => self.audio.send_sound_cmd(data, self.machine),
                0xF0_0000..=0xF0_4FFF => {
                    self.write_pal_word(((a - 0xF0_0000) >> 1) as usize, data, mask);
                }
                _ => {}
            },
            MemMapKind::SailorMn => match a {
                0x10_0000..=0x10_FFFF => {
                    write_u16(&mut self.work_ram[((a - 0x10_0000) >> 1) as usize])
                }
                0x11_0000 => write_u16(&mut self.extra_ram[0]),
                0x40_0000..=0x40_7FFF => {
                    write_u16(&mut self.extra_ram[((a - 0x40_0000) >> 1) as usize & 0x3FFF]);
                }
                0x40_8000..=0x40_BFFF => {
                    self.write_pal_word(((a - 0x40_8000) >> 1) as usize, data, mask);
                }
                0x40_C000..=0x40_FFFF => {
                    write_u16(&mut self.extra_ram[((a - 0x40_C000) >> 1) as usize & 0x3FFF]);
                }
                0x41_0000 => write_u16(&mut self.extra_ram[1]),
                0x50_0000..=0x50_FFFF => {
                    write_u16(&mut self.spritegen.spriteram[((a - 0x50_0000) >> 1) as usize]);
                }
                0x51_0000 => write_u16(&mut self.extra_ram[2]),
                0x70_0000 if (mask & 0xFF00) != 0 => {
                    self.sailormn_tilebank = hi_byte & 1;
                    self.write_eeprom_std(hi_byte & !1);
                }
                0x80_0000..=0x80_7FFF => self.tilemaps[0].vram_write(a - 0x80_0000, data, mask),
                0x88_0000..=0x88_7FFF => self.tilemaps[1].vram_write(a - 0x88_0000, data, mask),
                0x90_0000..=0x90_7FFF => self.tilemaps[2].vram_write(a - 0x90_0000, data, mask),
                0x90_8000 => write_u16(&mut self.extra_ram[3]),
                0xA0_0000..=0xA0_0005 => {
                    self.tilemaps[0].vreg_write(((a - 0xA0_0000) >> 1) as usize, data, mask);
                }
                0xA8_0000..=0xA8_0005 => {
                    self.tilemaps[1].vreg_write(((a - 0xA8_0000) >> 1) as usize, data, mask);
                }
                0xB0_0000..=0xB0_0005 => {
                    self.tilemaps[2].vreg_write(((a - 0xB0_0000) >> 1) as usize, data, mask);
                }
                0xB8_006E => self.audio.send_sound_cmd(data, self.machine),
                0xB8_0000..=0xB8_007F => {
                    write_u16(&mut self.spritegen.videoregs[((a - 0xB8_0000) >> 1) as usize]);
                }
                _ => {}
            },
            MemMapKind::KoroKoro => match a {
                0x10_0000..=0x10_7FFF => self.tilemaps[0].vram_write(a - 0x10_0000, data, mask),
                0x14_0000..=0x14_0005 => {
                    self.tilemaps[0].vreg_write(((a - 0x14_0000) >> 1) as usize, data, mask);
                }
                0x18_0000..=0x18_7FFF => {
                    write_u16(&mut self.spritegen.spriteram[((a - 0x18_0000) >> 1) as usize]);
                }
                0x1C_0000..=0x1C_007F => {
                    write_u16(&mut self.spritegen.videoregs[((a - 0x1C_0000) >> 1) as usize]);
                }
                0x20_0000..=0x20_7FFF => {
                    self.write_pal_word(((a - 0x20_0000) >> 1) as usize, data, mask);
                }
                0x24_0000..=0x24_0003 if (mask & 0x00FF) != 0 => {
                    self.audio.ymz.write_port(((a >> 1) & 1) as u8, lo_byte);
                }
                0x28_000A => self.write_eeprom_korokoro(data, mask),
                0x30_0000..=0x30_FFFF => {
                    write_u16(&mut self.work_ram[((a - 0x30_0000) >> 1) as usize])
                }
                _ => {}
            },
            MemMapKind::CrusherM => match a {
                0x10_0000..=0x10_7FFF => self.tilemaps[0].vram_write(a - 0x10_0000, data, mask),
                0x14_0000..=0x14_0005 => {
                    self.tilemaps[0].vreg_write(((a - 0x14_0000) >> 1) as usize, data, mask);
                }
                0x18_0000..=0x18_7FFF => {
                    write_u16(&mut self.spritegen.spriteram[((a - 0x18_0000) >> 1) as usize]);
                }
                0x20_0000..=0x20_7FFF => {
                    self.write_pal_word(((a - 0x20_0000) >> 1) as usize, data, mask);
                }
                0x24_0000..=0x24_0003 if (mask & 0x00FF) != 0 => {
                    self.audio.ymz.write_port(((a >> 1) & 1) as u8, lo_byte);
                }
                0x28_000A => self.write_eeprom_korokoro(data, mask),
                0x30_0000..=0x30_007F => {
                    write_u16(&mut self.spritegen.videoregs[((a - 0x30_0000) >> 1) as usize]);
                }
                0x34_0000..=0x34_FFFF => {
                    write_u16(&mut self.work_ram[((a - 0x34_0000) >> 1) as usize])
                }
                _ => {}
            },
            MemMapKind::TJumpMan => match a {
                0x10_0000..=0x10_FFFF => {
                    write_u16(&mut self.work_ram[((a - 0x10_0000) >> 1) as usize])
                }
                0x20_0000..=0x20_FFFF => {
                    write_u16(&mut self.spritegen.spriteram[((a - 0x20_0000) >> 1) as usize]);
                }
                0x30_0000..=0x30_3FFF => self.tilemaps[0].vram_write(a - 0x30_0000, data, mask),
                0x30_4000..=0x30_7FFF => {
                    self.tilemaps[0].vram_16x16_write(a - 0x30_4000, data, mask)
                }
                0x40_0000..=0x40_0005 => {
                    self.tilemaps[0].vreg_write(((a - 0x40_0000) >> 1) as usize, data, mask);
                }
                0x50_0000..=0x50_FFFF => {
                    self.write_pal_word(((a - 0x50_0000) >> 1) as usize, data, mask);
                }
                0x70_0000..=0x70_007F => {
                    write_u16(&mut self.spritegen.videoregs[((a - 0x70_0000) >> 1) as usize]);
                }
                0x80_0000 if (mask & 0x00FF) != 0 => {
                    self.audio.oki[0].write(lo_byte, &self.audio.oki_view[0]);
                }
                0xE0_0000 if (mask & 0x00FF) != 0 => self.write_eeprom_tjumpman(lo_byte),
                _ => {}
            },
        }
    }

    #[inline]
    fn read_rom_u16(rom: &[u8], addr: u32) -> u16 {
        let off = addr as usize;
        if off + 1 < rom.len() { u16::from_be_bytes([rom[off], rom[off + 1]]) } else { 0xFFFF }
    }

    fn render_frame(&mut self) {
        self.indexed_fb.fill(self.bg_pen);
        self.primap.fill(0);

        for pri in 0..=3u8 {
            for layer_pri in 0..=3u8 {
                for (layer_idx, tm) in self.tilemaps.iter().enumerate() {
                    let bank = if layer_idx == 2 { self.sailormn_tilebank } else { 0 };
                    tm.draw_priority(
                        &mut self.indexed_fb,
                        &mut self.primap,
                        self.vis_x,
                        self.vis_y,
                        self.vis_w,
                        self.vis_h,
                        layer_idx,
                        pri,
                        layer_pri,
                        &self.spritegen.videoregs,
                        self.layers_offs_x,
                        self.layers_offs_y,
                        self.row_offs_n,
                        self.row_offs_f,
                        bank,
                    );
                }
            }
        }
        self.spritegen.composite(
            &mut self.indexed_fb,
            &mut self.primap,
            self.vis_x,
            self.vis_y,
            self.vis_w,
            self.vis_h,
        );
        blit_cave_palette(&mut self.fb, &self.indexed_fb, &self.pal_rgba);
    }

    fn watchdog_reset(&mut self) {
        self.watchdog_cycles = 0;
        self.vblank_irq = false;
        self.sound_irq = false;
        self.unknown_irq = false;
        self.agallet_vblank_irq = false;
        self.sailormn_tilebank = 0;
        self.eeprom.reset_lines();
        self.audio.reset();
        let mut cpu = std::mem::take(&mut self.m68k);
        {
            let mut bus = CaveM68kBus { board: self };
            cpu.reset(&mut bus);
        }
        self.m68k = cpu;
    }

    fn run_m68k_cycles(&mut self, cycles: u64) {
        let mut cpu = std::mem::take(&mut self.m68k);
        let start = cpu.cycles();
        let target = start.saturating_add(cycles);
        {
            let mut bus = CaveM68kBus { board: self };
            crate::trace::run_m68k(&mut cpu, &mut bus, target, |_| true);
        }
        let elapsed = cpu.cycles().saturating_sub(start);
        self.m68k = cpu;
        if self.watchdog_limit > 0 {
            self.watchdog_cycles = self.watchdog_cycles.saturating_add(elapsed);
            if self.watchdog_cycles >= self.watchdog_limit {
                self.watchdog_reset();
            }
        }
    }
}

struct CaveM68kBus<'a> {
    board: &'a mut CaveBoard,
}

impl M68kBus for CaveM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.board.read_word_bus(addr);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.board.read_word_bus(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.board.write_word_bus(addr, u16::from(val) << 8, 0xFF00);
        } else {
            self.board.write_word_bus(addr, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.board.write_word_bus(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        self.board.current_ipl()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.current_ipl() != 0 { at } else { u64::MAX }
    }
}

impl ArcadeDriver for CaveBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.audio.kind {
            SoundKind::Ymz280b { .. } => {
                "Cave 1st-Gen 68000 (MC68000 16 MHz + NEC 038/013 + YMZ280B)".to_string()
            }
            SoundKind::DonPachiOki => {
                "Cave 1st-Gen 68000 (MC68000 16 MHz + NEC 038/013 + 2x OKI6295 + NMK112)"
                    .to_string()
            }
            SoundKind::TJumpManOki => {
                "Cave / Namco EMG4 (MC68000 14 MHz + NEC 038/013 + OKI6295)".to_string()
            }
            SoundKind::Z80Ym2203Oki { .. } => {
                "Cave 1st-Gen 68000 (MC68000 + Z80 + YM2203 + OKI6295)".to_string()
            }
            SoundKind::Z80Ym2151DualOki { .. } => {
                "Cave 1st-Gen 68000 (MC68000 + Z80 + YM2151 + 2x OKI6295)".to_string()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.input = *input;
        self.audio.clear_frame_buffers();

        let eff_hz = (self.m68k_clock_hz * u64::from(self.cpu_speed_percent)) / 100;
        let frame_cycles = (eff_hz as f64 / CAVE_REFRESH_HZ) as u64;

        // Sailor Moon / Air Gallet startup watchdog-reset pulse after ~1 ms (matching MAME).
        if self.startup_reset_pending {
            self.startup_reset_pending = false;
            let pre = eff_hz / 1000;
            self.run_m68k_cycles(pre);
            let mut cpu = std::mem::take(&mut self.m68k);
            {
                let mut bus = CaveM68kBus { board: self };
                cpu.reset(&mut bus);
            }
            self.m68k = cpu;
        }

        // Split frame into 16 slices so YMZ280B EOS IRQs and Z80 sound timer IRQs fire accurately,
        // and fire vblank_start / vblank_end at their exact Cave timings (2000 us VBlank window,
        // wrapping cleanly into the next frame when `time_vblank_irq_us < 2000`, e.g. `ddonpach`).
        let slices = 16usize;
        let slice_frac = 1.0 / slices as f64;
        let slice_cycles = frame_cycles / slices as u64;
        let vblank_start_us = 17_376u32.saturating_sub(self.time_vblank_irq_us.min(17_000));
        let vblank_end_us = (vblank_start_us + 2_000) % 17_376;
        let start_slice =
            ((usize::try_from(vblank_start_us).unwrap_or(0) * slices) / 17_376).min(slices - 1);
        let mut end_slice =
            ((usize::try_from(vblank_end_us).unwrap_or(0) * slices) / 17_376).min(slices - 1);
        if end_slice == start_slice {
            end_slice = (start_slice + 1) % slices;
        }

        for s in 0..slices {
            if s == end_slice && self.agallet_vblank_irq {
                self.agallet_vblank_irq = false;
                if self.kludge == 3 {
                    self.unknown_irq = true;
                    self.m68k.invalidate_irq_cache();
                }
            }
            if s == start_slice {
                self.vblank_irq = true;
                self.agallet_vblank_irq = true;
                self.m68k.invalidate_irq_cache();
                self.spritegen.latch_and_render(
                    self.vis_x,
                    self.vis_y,
                    self.vis_w as i32,
                    self.vis_h as i32,
                );
            }
            self.run_m68k_cycles(slice_cycles);
            let snd_irq = self.audio.step_slice(slice_frac, render_audio, self.machine);
            if snd_irq != self.sound_irq {
                self.sound_irq = snd_irq;
                self.m68k.invalidate_irq_cache();
            }
        }

        if render_video {
            self.render_frame();
        }

        self.audio_phase += f64::from(DEFAULT_SAMPLE_RATE) / CAVE_REFRESH_HZ;
        let out_frames = self.audio_phase as usize;
        self.audio_phase -= out_frames as f64;
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.audio.mix_into(&mut self.mixer);
        }
        self.mixer.finish_frame(false);
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.extra_ram.fill(0);
        self.pal_ram.fill(0);
        self.pal_rgba.fill([0, 0, 0, 0xFF]);
        for tm in &mut self.tilemaps {
            tm.reset();
        }
        self.spritegen.reset();
        self.vblank_irq = false;
        self.sound_irq = false;
        self.unknown_irq = false;
        self.agallet_vblank_irq = false;
        self.sailormn_tilebank = 0;
        self.startup_reset_pending =
            matches!(self.machine, CaveMachine::SailorMn | CaveMachine::Agallet);
        self.watchdog_cycles = 0;
        self.eeprom.reset_lines();
        self.audio.reset();
        self.mixer.reset();
        self.audio_phase = 0.0;
        self.frame_count = 0;

        let mut cpu = std::mem::take(&mut self.m68k);
        {
            let mut bus = CaveM68kBus { board: self };
            cpu.reset(&mut bus);
        }
        self.m68k = cpu;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        self.free_play = config.free_play;
        self.difficulty = config.difficulty;
    }

    fn fast_boot_frames(&self) -> usize {
        match self.machine {
            CaveMachine::DoDonPachi => 1080,
            CaveMachine::DonPachi
            | CaveMachine::Esprade
            | CaveMachine::Guwange
            | CaveMachine::DFeveron => 180,
            _ => 120,
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CAVE", 1, |io, _| {
            self.m68k.state(io);
            for w in &mut self.work_ram {
                w.state(io);
            }
            for w in &mut self.extra_ram {
                w.state(io);
            }
            for w in &mut self.pal_ram {
                w.state(io);
            }
            for tm in &mut self.tilemaps {
                tm.state(io);
            }
            self.spritegen.state(io);
            self.vblank_irq.state(io);
            self.sound_irq.state(io);
            self.unknown_irq.state(io);
            self.agallet_vblank_irq.state(io);
            self.sailormn_tilebank.state(io);
            self.startup_reset_pending.state(io);
            self.watchdog_cycles.state(io);
            self.eeprom.state(io);
            self.audio.state(io);
            self.mixer.state(io);
            self.audio_phase.state(io);
            self.frame_count.state(io);
        });
        if io.loading() {
            for (dst, &w) in self.pal_rgba.iter_mut().zip(self.pal_ram.iter()) {
                *dst = xgrb555_to_rgba(w);
            }
            self.m68k.invalidate_irq_cache();
        }
    }

    fn nvram(&self) -> Option<&[u8]> {
        if matches!(self.machine, CaveMachine::Gaia | CaveMachine::Theroes) {
            None
        } else {
            Some(self.eeprom.data())
        }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if !data.is_empty() {
            self.eeprom.load_bytes(data);
        } else if !self.default_eeprom.is_empty() {
            self.eeprom.load_bytes(&self.default_eeprom);
        }
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        if self.machine == CaveMachine::Metmqstr {
            Some(&self.spritegen.spriteram)
        } else {
            Some(&self.work_ram)
        }
    }
}
