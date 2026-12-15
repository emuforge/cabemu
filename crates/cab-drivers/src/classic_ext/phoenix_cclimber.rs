//! Phoenix / Pleiads, Naughty Boy / Pop Flamer, and Nichibutsu Crazy Climber
//! arcade board drivers.
//!
//! Hardware and discrete audio implementations derived from audited MAME `mame0289`
//! sources:
//! - `phoenix/phoenix.cpp`, `phoenix/phoenix_v.cpp`, `phoenix/phoenix_a.cpp` (`BSD-3-Clause`)
//! - `phoenix/naughtyb.cpp`, `phoenix/naughtyb_v.cpp` (`BSD-3-Clause`)
//! - `phoenix/pleiads.cpp` (`GPL-2.0+`)
//! - `devices/sound/tms36xx.cpp` (`BSD-3-Clause`)
//! - `nichibutsu/cclimber.cpp`, `shared/cclimber_a.cpp` (`BSD-3-Clause`)

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_i8080::{Bus as I8080Bus, Cpu as I8080Cpu};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::phoenix_cclimber_roms::{
    CcDecrypt, PhxCcVariant, cc_decrypt_for, rom_chunk_map, variant_for,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Phoenix / Pleiads / Survival.
pub const PHOENIX_DRIVER_ID: &str = "phoenix";
/// Board driver identifier for Naughty Boy / Pop Flamer.
pub const NAUGHTYB_DRIVER_ID: &str = "naughtyb";
/// Board driver identifier for Crazy Climber / Crazy Kong / River Patrol / Swimmer.
pub const CCLIMBER_DRIVER_ID: &str = "cclimber";

const AUDIO_SR: f64 = DEFAULT_SAMPLE_RATE as f64;
const AUDIO_DT: f64 = 1.0 / AUDIO_SR;

fn load_unpacked_region(rom_set: &LoadedRomSet, region: &str, min_size: usize) -> Vec<u8> {
    let raw = rom_set.region(region).unwrap_or(&[]);
    if let Some(chunks) = rom_chunk_map(rom_set.desc.shortname, region) {
        let mut max_end = min_size;
        for &(_, dst, len) in chunks {
            max_end = max_end.max(dst + len);
        }
        let mut out = vec![0u8; max_end];
        for &(src, dst, len) in chunks {
            if src + len <= raw.len() && dst + len <= out.len() {
                out[dst..dst + len].copy_from_slice(&raw[src..src + len]);
            }
        }
        out
    } else {
        let mut out = vec![0u8; raw.len().max(min_size)];
        out[..raw.len()].copy_from_slice(raw);
        out
    }
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn bitswap8(v: u8, b7: u8, b6: u8, b5: u8, b4: u8, b3: u8, b2: u8, b1: u8, b0: u8) -> u8 {
    (((v >> b7) & 1) << 7)
        | (((v >> b6) & 1) << 6)
        | (((v >> b5) & 1) << 5)
        | (((v >> b4) & 1) << 4)
        | (((v >> b3) & 1) << 3)
        | (((v >> b2) & 1) << 2)
        | (((v >> b1) & 1) << 1)
        | ((v >> b0) & 1)
}

// ============================================================================
// Audited MM6221AA / TMS3615 Melody & Organ Synthesizer (MAME `tms36xx.cpp`)
// ============================================================================

/// Semi-tone frequency ratios relative to A (`FSCALE = 1024`, `tms36xx.cpp`).
const NOTE_FREQS_HZ: [f64; 16] = [
    0.0, 261.63, 277.18, 293.66, 311.13, 329.63, 349.23, 369.99, 392.00, 415.30, 440.00, 466.16,
    493.88, 523.25, 554.37, 587.33,
];

/// Phoenix MM6221AA melody 2 (Beethoven Fur Elise motif, opening notes in Hz).
const FUR_ELISE_NOTES: &[f64] = &[
    659.25, 622.25, 659.25, 622.25, 659.25, 493.88, 587.33, 523.25, 440.00, 261.63, 329.63, 440.00,
    493.88, 329.63, 415.30, 493.88, 523.25, 329.63, 659.25, 622.25, 659.25, 622.25, 659.25, 493.88,
    587.33, 523.25, 440.00, 0.0, 329.63, 440.00, 493.88, 329.63,
];

/// Phoenix MM6221AA melody 3 (Romance de Amor motif, opening notes in Hz).
const ROMANCE_NOTES: &[f64] = &[
    329.63, 329.63, 329.63, 329.63, 293.66, 261.63, 261.63, 246.94, 220.00, 220.00, 261.63, 329.63,
    440.00, 440.00, 440.00, 392.00, 349.23, 329.63, 329.63, 349.23, 392.00, 349.23, 329.63, 293.66,
];

/// MM6221AA / TMS3615 multi-harmonic sound generator (`devices/sound/tms36xx.cpp`).
#[derive(Clone, Debug, Default)]
struct Tms36xxSynth {
    is_mm6221: bool,
    tune_num: u8,
    tune_ofs: usize,
    tune_timer: f64,
    voice_freq: [f64; 4],
    voice_phase: [f64; 4],
    voice_env: [f64; 4],
    decay_tau: f64,
}

impl Tms36xxSynth {
    fn new(is_mm6221: bool, decay_tau: f64) -> Self {
        Self { is_mm6221, decay_tau: decay_tau.max(0.05), ..Self::default() }
    }

    fn mm6221_tune_w(&mut self, tune: u8) {
        let t = tune & 3;
        if t == self.tune_num {
            return;
        }
        self.tune_num = t;
        self.tune_ofs = 0;
        self.tune_timer = 0.0;
        if t == 0 {
            self.voice_env = [0.0; 4];
        }
    }

    fn tms3615_note_w(&mut self, octave_pitch: usize, note: u8) {
        let n = usize::from(note & 0x0F);
        let slot = octave_pitch.min(3);
        if n == 0 {
            self.voice_freq[slot] = 0.0;
        } else {
            let mult = match slot {
                0 => 0.5,
                1 => 1.0,
                _ => 2.0,
            };
            self.voice_freq[slot] = NOTE_FREQS_HZ[n] * mult;
            self.voice_env[slot] = 1.0;
        }
    }

    fn step_sample(&mut self) -> f64 {
        if self.is_mm6221 && self.tune_num != 0 {
            self.tune_timer -= AUDIO_DT;
            if self.tune_timer <= 0.0 {
                self.tune_timer = 0.19;
                let note_hz = match self.tune_num {
                    1 => {
                        if (self.tune_ofs & 1) == 0 {
                            523.25
                        } else {
                            783.99
                        }
                    }
                    2 => FUR_ELISE_NOTES[self.tune_ofs % FUR_ELISE_NOTES.len()],
                    _ => ROMANCE_NOTES[self.tune_ofs % ROMANCE_NOTES.len()],
                };
                self.tune_ofs = self.tune_ofs.wrapping_add(1);
                if note_hz > 0.0 {
                    self.voice_freq[0] = note_hz;
                    self.voice_freq[1] = note_hz * 0.5;
                    self.voice_env[0] = 1.0;
                    self.voice_env[1] = 0.55;
                }
            }
        }

        let decay = (-AUDIO_DT / self.decay_tau).exp();
        let mut out = 0.0f64;
        for i in 0..4 {
            if self.voice_env[i] > 0.001 && self.voice_freq[i] > 1.0 {
                self.voice_phase[i] = (self.voice_phase[i] + self.voice_freq[i] * AUDIO_DT) % 1.0;
                let sq = if self.voice_phase[i] < 0.5 { 1.0 } else { -1.0 };
                out += sq * self.voice_env[i];
                self.voice_env[i] *= decay;
            }
        }
        out * 0.28
    }
}

impl Stateful for Tms36xxSynth {
    fn state(&mut self, io: &mut StateIo) {
        self.is_mm6221.state(io);
        self.tune_num.state(io);
        let mut ofs = self.tune_ofs as u32;
        ofs.state(io);
        if io.loading() {
            self.tune_ofs = ofs as usize;
        }
        self.tune_timer.state(io);
        self.voice_freq.state(io);
        self.voice_phase.state(io);
        self.voice_env.state(io);
        self.decay_tau.state(io);
    }
}

/// Phoenix / Pleiads / Naughty Boy 18-bit polynomial noise & dual-oscillator discrete audio
/// (ported from audited MAME `phoenix_a.cpp` and `pleiads.cpp`).
#[derive(Clone, Debug)]
struct PhoenixDiscreteAudio {
    latch_a: u8,
    latch_b: u8,
    latch_c: u8,
    // C24 / C25 RC capacitor levels (0.0..=1.0)
    c24_level: f64,
    c25_level: f64,
    // 18-bit polynomial shift register (CD4006 EXNOR taps 16 & 17)
    poly_reg: u32,
    poly_phase: f64,
    poly_bit: bool,
    lp_phase: f64,
    lp_bit: bool,
    // Effect 1 & Effect 2 555 oscillators
    eff1_phase: f64,
    eff1_sweep: f64,
    eff2_phase: f64,
    eff2_sweep: f64,
    tms: Tms36xxSynth,
}

impl PhoenixDiscreteAudio {
    fn new(is_mm6221: bool, decay_tau: f64) -> Self {
        Self {
            latch_a: 0,
            latch_b: 0,
            latch_c: 0,
            c24_level: 0.0,
            c25_level: 0.0,
            poly_reg: 0,
            poly_phase: 0.0,
            poly_bit: false,
            lp_phase: 0.0,
            lp_bit: false,
            eff1_phase: 0.0,
            eff1_sweep: 0.0,
            eff2_phase: 0.0,
            eff2_sweep: 0.0,
            tms: Tms36xxSynth::new(is_mm6221, decay_tau),
        }
    }

    fn control_a_w(&mut self, data: u8) {
        self.latch_a = data;
    }

    fn control_b_w(&mut self, data: u8) {
        self.latch_b = data;
        if self.tms.is_mm6221 {
            self.tms.mm6221_tune_w(data >> 6);
        } else {
            let note = data & 0x0F;
            let mut pitch = usize::from((data >> 6) & 3);
            if pitch == 3 {
                pitch = 2;
            }
            self.tms.tms3615_note_w(pitch, note);
        }
    }

    fn control_c_w(&mut self, data: u8) {
        self.latch_c = data;
    }

    fn step_sample(&mut self) -> i16 {
        // C24 RC charge/discharge (6.8uF, R51+R49=1.33k charge, R52=20k discharge).
        if (self.latch_a & 0x40) != 0 {
            self.c24_level *= (-AUDIO_DT / (20_000.0 * 6.8e-6)).exp();
        } else {
            self.c24_level +=
                (1.0 - self.c24_level) * (1.0 - (-AUDIO_DT / (1330.0 * 6.8e-6)).exp());
        }
        // C25 explosion RC charge/discharge (47uF, R50=470 charge, R53=10k discharge).
        if (self.latch_a & 0x80) != 0 {
            self.c25_level +=
                (1.0 - self.c25_level) * (1.0 - (-AUDIO_DT / (470.0 * 47.0e-6)).exp());
        } else {
            self.c25_level *= (-AUDIO_DT / (10_000.0 * 47.0e-6)).exp();
        }

        // Advance 18-bit CD4006 EXNOR shift register at C24-modulated frequency (1000..16000 Hz).
        let noise_hz = 800.0 + 14_000.0 * self.c24_level;
        self.poly_phase += noise_hz * AUDIO_DT;
        while self.poly_phase >= 1.0 {
            self.poly_phase -= 1.0;
            let b16 = (self.poly_reg >> 16) & 1;
            let b17 = (self.poly_reg >> 17) & 1;
            let fb = u32::from(b16 == b17);
            self.poly_reg = ((self.poly_reg << 1) | fb) & 0x3_FFFF;
            self.poly_bit = (self.poly_reg & 1) != 0;
        }
        self.lp_phase += 400.0 * AUDIO_DT;
        if self.lp_phase >= 1.0 {
            self.lp_phase -= 1.0;
            self.lp_bit = self.poly_bit;
        }

        let mut noise_out = 0.0;
        if !self.poly_bit {
            noise_out += self.c24_level * 0.25;
        }
        if !self.lp_bit {
            noise_out += self.c25_level * 0.35;
        }
        noise_out -= (self.c24_level * 0.125) + (self.c25_level * 0.175);

        // Effect 1 (control_b bits 0..3 = divider, bit 4 = freq mod, bit 5 = filter).
        let eff1_data = self.latch_b & 0x0F;
        let eff1_out = if eff1_data != 0x0F {
            let sweep_hz = if (self.latch_b & 0x10) != 0 { 6.5 } else { 2.2 };
            self.eff1_sweep = (self.eff1_sweep + sweep_hz * AUDIO_DT) % 1.0;
            let tri = if self.eff1_sweep < 0.5 {
                self.eff1_sweep * 2.0
            } else {
                2.0 - self.eff1_sweep * 2.0
            };
            let base_hz = 12_000.0 / f64::from(16 - eff1_data);
            let freq = base_hz * (0.55 + 0.45 * tri);
            self.eff1_phase = (self.eff1_phase + freq * AUDIO_DT) % 1.0;
            let sq = if self.eff1_phase < 0.5 { 1.0 } else { -1.0 };
            sq * if (self.latch_b & 0x20) != 0 { 0.16 } else { 0.24 }
        } else {
            0.0
        };

        // Effect 2 (control_a bits 0..3 = divider, bits 4..5 = sweep cap select).
        let eff2_data = self.latch_a & 0x0F;
        let eff2_out = if eff2_data != 0x0F {
            let cap_sel = (self.latch_a >> 4) & 3;
            let sweep_hz = match cap_sel {
                0 => 18.0,
                1 => 8.0,
                2 => 4.5,
                _ => 2.5,
            };
            self.eff2_sweep = (self.eff2_sweep + sweep_hz * AUDIO_DT) % 1.0;
            let base_hz = 10_000.0 / f64::from(16 - eff2_data);
            let freq = base_hz * (0.5 + 0.6 * self.eff2_sweep);
            self.eff2_phase = (self.eff2_phase + freq * AUDIO_DT) % 1.0;
            let sq = if self.eff2_phase < 0.5 { 1.0 } else { -1.0 };
            sq * 0.22
        } else {
            0.0
        };

        let tms_out = self.tms.step_sample();
        let total = (noise_out + eff1_out + eff2_out + tms_out) * 24000.0;
        total.clamp(-32768.0, 32767.0) as i16
    }
}

impl Stateful for PhoenixDiscreteAudio {
    fn state(&mut self, io: &mut StateIo) {
        self.latch_a.state(io);
        self.latch_b.state(io);
        self.latch_c.state(io);
        self.c24_level.state(io);
        self.c25_level.state(io);
        self.poly_reg.state(io);
        self.poly_phase.state(io);
        self.poly_bit.state(io);
        self.lp_phase.state(io);
        self.lp_bit.state(io);
        self.eff1_phase.state(io);
        self.eff1_sweep.state(io);
        self.eff2_phase.state(io);
        self.eff2_sweep.state(io);
        self.tms.state(io);
    }
}

// ============================================================================
// Driver 1: Phoenix / Pleiads / Survival (`phoenix/phoenix.cpp`)
// ============================================================================

struct PhoenixBoard {
    desc: &'static RomSetDesc,
    variant: PhxCcVariant,
    cpu: I8080Cpu,
    main_rom: Vec<u8>,
    bgtiles: Vec<u8>,
    fgtiles: Vec<u8>,
    palette: Palette,
    vram_pg: [Vec<u8>; 2],
    vram_pg_idx: usize,
    palette_bank: u8,
    scroll_x: u8,
    in_vblank: bool,
    in0_low: u8,
    ctrl_p1: u8,
    ctrl_p2: u8,
    dsw0: u8,
    pleiads_prot: u8,
    discrete: PhoenixDiscreteAudio,
    ay: Ym2149,
    ay_addr: u8,
    config: DriverConfig,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_buf: Vec<i16>,
}

impl PhoenixBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = variant_for(rom_set.desc.shortname);
        let main_rom = load_unpacked_region(rom_set, "maincpu", 0x4000);
        let bgtiles = load_unpacked_region(rom_set, "bgtiles", 0x1000);
        let fgtiles = load_unpacked_region(rom_set, "fgtiles", 0x1000);
        let proms = rom_set.region("proms").unwrap_or(&[]);

        // Decode Phoenix / Pleiads 256-entry resistor palette PROM (`phoenix_v.cpp`).
        let mut palette = Palette::new(256);
        let mut raw_rgb = [[0u8; 3]; 256];
        for (i, slot) in raw_rgb.iter_mut().enumerate() {
            let p0 = proms.get(i).copied().unwrap_or(0);
            let p1 = proms.get(0x100 + i).copied().unwrap_or(0);
            // Phoenix decode: bit 0=B, bit 1=R, bit 2=G across PROM 0 (high) & PROM 1 (low).
            let r = (u16::from((p0 >> 1) & 1) * 170 + u16::from((p1 >> 1) & 1) * 85).min(255) as u8;
            let g = (u16::from((p0 >> 2) & 1) * 170 + u16::from((p1 >> 2) & 1) * 85).min(255) as u8;
            let b = (u16::from(p0 & 1) * 170 + u16::from(p1 & 1) * 85).min(255) as u8;
            *slot = [r, g, b];
        }
        for i in 0..256usize {
            let col = if variant == PhxCcVariant::Pleiads {
                usize::from(bitswap8(i as u8, 7, 6, 5, 1, 0, 4, 3, 2))
            } else {
                usize::from(bitswap8(i as u8, 7, 6, 5, 1, 0, 4, 3, 2) & 0x7F)
            };
            let [r, g, b] = raw_rgb[col];
            palette.set_rgb(i, r, g, b);
        }

        let is_mm6221 = variant == PhxCcVariant::Phoenix;
        let mut board = Self {
            desc: rom_set.desc,
            variant,
            cpu: I8080Cpu::new(),
            main_rom,
            bgtiles,
            fgtiles,
            palette,
            vram_pg: [vec![0u8; 0x1000], vec![0u8; 0x1000]],
            vram_pg_idx: 0,
            palette_bank: 0,
            scroll_x: 0,
            in_vblank: false,
            in0_low: 0x0F,
            ctrl_p1: 0x0F,
            ctrl_p2: 0x0F,
            dsw0: 0x00,
            pleiads_prot: 0,
            discrete: PhoenixDiscreteAudio::new(is_mm6221, if is_mm6221 { 0.50 } else { 0.33 }),
            ay: Ym2149::ay38910(),
            ay_addr: 0,
            config: *config,
            fb: Framebuffer::new(256, 208),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_buf: Vec::with_capacity(1024),
        };
        board.apply_config(config);
        board.reset();
        Ok(board)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut lo = 0x0Fu8; // active low
        if p1.has(ArcadePad::COIN) || p2.has(ArcadePad::COIN) {
            lo &= !0x01;
        }
        if p1.has(ArcadePad::START) {
            lo &= !0x02;
        }
        if p2.has(ArcadePad::START) {
            lo &= !0x04;
        }
        let mut c1 = 0x0Fu8;
        if p1.has(ArcadePad::BTN1) {
            c1 &= !0x01;
        }
        if p1.has(ArcadePad::RIGHT) {
            c1 &= !0x02;
        }
        if p1.has(ArcadePad::LEFT) {
            c1 &= !0x04;
        }
        if p1.has(ArcadePad::BTN2) || p1.has(ArcadePad::DOWN) {
            c1 &= !0x08;
        }
        let mut c2 = 0x0Fu8;
        if p2.has(ArcadePad::BTN1) {
            c2 &= !0x01;
        }
        if p2.has(ArcadePad::RIGHT) {
            c2 &= !0x02;
        }
        if p2.has(ArcadePad::LEFT) {
            c2 &= !0x04;
        }
        if p2.has(ArcadePad::BTN2) || p2.has(ArcadePad::DOWN) {
            c2 &= !0x08;
        }
        self.in0_low = lo;
        self.ctrl_p1 = c1;
        self.ctrl_p2 = c2;
    }

    fn render_frame(&mut self) {
        self.fb.clear(self.palette.get(0));
        let vram = &self.vram_pg[self.vram_pg_idx];
        let pal_hi = usize::from(self.palette_bank) << 4;

        // 1. Background 32x32 2bpp tilemap scrolled horizontally by scroll_x (rows 0..26 = 208px).
        for sy in 0..208usize {
            let ty = sy >> 3;
            let py = sy & 7;
            for sx in 0..256usize {
                let mx = (sx + usize::from(self.scroll_x)) & 0xFF;
                let tx = mx >> 3;
                let px = mx & 7;
                let code = usize::from(vram[0x800 + ty * 32 + tx]);
                let col = (code >> 5) | pal_hi;
                // charlayout: planes { 0x800, 0 }, X bits { 7..0 } (LSB = px 0).
                let b_hi = self.bgtiles.get(0x800 + code * 8 + py).copied().unwrap_or(0);
                let b_lo = self.bgtiles.get(code * 8 + py).copied().unwrap_or(0);
                let pix = ((b_lo >> px) & 1) | (((b_hi >> px) & 1) << 1);
                let pen = (col * 4 + usize::from(pix)) & 0xFF;
                self.fb.put_pixel_prio(sx as i32, sy as i32, self.palette.get(pen), 0);
            }
        }

        // 2. Foreground 32x32 2bpp tilemap (pen 0 transparent).
        for ty in 0..26usize {
            for tx in 0..32usize {
                let code = usize::from(vram[ty * 32 + tx]);
                let col = (code >> 5) | 0x08 | pal_hi;
                for py in 0..8usize {
                    let b_hi = self.fgtiles.get(0x800 + code * 8 + py).copied().unwrap_or(0);
                    let b_lo = self.fgtiles.get(code * 8 + py).copied().unwrap_or(0);
                    if (b_hi | b_lo) == 0 {
                        continue;
                    }
                    let sy = (ty * 8 + py) as i32;
                    for px in 0..8usize {
                        let pix = ((b_lo >> px) & 1) | (((b_hi >> px) & 1) << 1);
                        if pix == 0 {
                            continue;
                        }
                        let pen = (col * 4 + usize::from(pix)) & 0xFF;
                        self.fb.put_pixel_prio((tx * 8 + px) as i32, sy, self.palette.get(pen), 1);
                    }
                }
            }
        }
    }
}

struct PhoenixBus<'a> {
    board: &'a mut PhoenixBoard,
}

impl I8080Bus for PhoenixBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => {
                self.board.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x4000..=0x4FFF => {
                self.board.vram_pg[self.board.vram_pg_idx][usize::from(address - 0x4000)]
            }
            0x6900..=0x69FF if self.board.variant == PhxCcVariant::Survival => {
                self.board.ay.read(self.board.ay_addr)
            }
            0x7000..=0x73FF => {
                let hi = (self.board.ctrl_p1 & 0x0F) << 4;
                let mut val = (self.board.in0_low & 0x0F) | hi;
                if self.board.variant == PhxCcVariant::Pleiads {
                    // Pleiads protection bit 3 response (`phoenix.cpp`).
                    let ans = match self.board.pleiads_prot {
                        0x00 | 0x04 | 0x20 | 0x24 | 0x40 | 0x44 => 0,
                        _ => 1,
                    };
                    val = (val & !0x08) | (ans << 3);
                }
                val
            }
            0x7800..=0x7BFF => {
                // Bit 7 active-low VBlank (`0` during VBlank, `1` during active display).
                let vb = if self.board.in_vblank { 0x00 } else { 0x80 };
                (self.board.dsw0 & 0x7F) | vb
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x4000..=0x4FFF => {
                self.board.vram_pg[self.board.vram_pg_idx][usize::from(address - 0x4000)] = value;
            }
            0x5000..=0x53FF => {
                self.board.vram_pg_idx = usize::from(value & 1);
                if self.board.variant == PhxCcVariant::Pleiads {
                    self.board.palette_bank = (value >> 1) & 3;
                    self.board.pleiads_prot = value & 0xFC;
                    self.board.discrete.control_c_w(value);
                } else {
                    self.board.palette_bank = (value >> 1) & 1;
                }
            }
            0x5800..=0x5BFF => self.board.scroll_x = value,
            0x6000..=0x63FF => self.board.discrete.control_a_w(value),
            0x6800..=0x68FF if self.board.variant == PhxCcVariant::Survival => {
                self.board.ay_addr = value & 0x0F;
            }
            0x6900..=0x69FF if self.board.variant == PhxCcVariant::Survival => {
                self.board.ay.write(self.board.ay_addr, value);
            }
            0x6800..=0x6BFF => self.board.discrete.control_b_w(value),
            _ => {}
        }
    }
}

impl ArcadeDriver for PhoenixBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }
    fn hardware_summary(&self) -> String {
        match self.variant {
            PhxCcVariant::Pleiads => {
                "Tehkan Pleiads (I8085A 2.75 MHz + TMS3615 + Discrete Sound)".to_owned()
            }
            PhxCcVariant::Survival => "Survival (Phoenix Board + AY-3-8910)".to_owned(),
            _ => {
                "Amstar / Centuri Phoenix (I8085A 2.75 MHz + MM6221AA + Discrete Sound)".to_owned()
            }
        }
    }
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let cycles_per_line = (176 * speed_pct) / 100; // 2.75 MHz / 60 Hz / 260 lines
        let out_samples = ((f64::from(DEFAULT_SAMPLE_RATE) / self.desc.screen.refresh_hz).round()
            as usize)
            .max(1);
        self.audio_buf.clear();

        for line in 0..260usize {
            self.in_vblank = line >= 208;
            let target = self.cpu.cycles() + cycles_per_line;
            let mut cpu = self.cpu;
            let mut bus = PhoenixBus { board: self };
            cpu.run(&mut bus, target);
            self.cpu = cpu;

            if render_audio {
                let s_start = (line * out_samples) / 260;
                let s_end = ((line + 1) * out_samples) / 260;
                for _ in s_start..s_end {
                    let s = if self.variant == PhxCcVariant::Survival {
                        self.ay.clock_many(34);
                        (self.ay.output() * 26000.0).clamp(-32768.0, 32767.0) as i16
                    } else {
                        self.discrete.step_sample()
                    };
                    self.audio_buf.push(s);
                }
            }
        }

        if render_video {
            self.render_frame();
        }
        if render_audio {
            self.mixer.begin_frame(out_samples);
            self.mixer.mix_mono(&self.audio_buf, 256);
            let _ = self.mixer.finish_frame(false);
        }
    }
    fn reset(&mut self) {
        self.cpu = I8080Cpu::new();
        self.vram_pg[0].fill(0);
        self.vram_pg[1].fill(0);
        self.vram_pg_idx = 0;
        self.palette_bank = 0;
        self.scroll_x = 0;
        self.in_vblank = false;
        self.pleiads_prot = 0;
        let is_mm6221 = self.variant == PhxCcVariant::Phoenix;
        self.discrete = PhoenixDiscreteAudio::new(is_mm6221, if is_mm6221 { 0.50 } else { 0.33 });
        self.ay = Ym2149::ay38910();
        self.ay_addr = 0;
        self.mixer.reset();
    }
    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: 256, height: 208, rgba: self.fb.rgba() }
    }
    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }
    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.dsw0 = 0x00;
    }
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PHNX", 1, |io, _| {
            self.cpu.state(io);
            self.vram_pg[0].state(io);
            self.vram_pg[1].state(io);
            let mut idx = self.vram_pg_idx as u8;
            idx.state(io);
            if io.loading() {
                self.vram_pg_idx = usize::from(idx & 1);
            }
            self.palette_bank.state(io);
            self.scroll_x.state(io);
            self.in_vblank.state(io);
            self.pleiads_prot.state(io);
            self.discrete.state(io);
            self.ay.state(io);
            self.ay_addr.state(io);
            self.mixer.state(io);
        });
    }
    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.vram_pg[0])
    }
}

// ============================================================================
// Driver 2: Naughty Boy / Pop Flamer (`phoenix/naughtyb.cpp`)
// ============================================================================

struct NaughtyBoyBoard {
    desc: &'static RomSetDesc,
    is_popflame: bool,
    z80: Z80Cpu,
    main_rom: Vec<u8>,
    gfx1: Vec<u8>,
    gfx2: Vec<u8>,
    palette: Palette,
    ram: Vec<u8>,
    vram: Vec<u8>,
    vram2: Vec<u8>,
    scroll_reg: u8,
    pal_reg: u8,
    bank_reg: u8,
    in_vblank: bool,
    prev_coin: bool,
    nmi_pending: bool,
    prot_count: u8,
    prot_seed: u8,
    in0: u8,
    dsw0: u8,
    discrete: PhoenixDiscreteAudio,
    config: DriverConfig,
    tmp_buf: Vec<[u8; 4]>,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_buf: Vec<i16>,
}

impl NaughtyBoyBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let is_popflame = variant_for(rom_set.desc.shortname) == PhxCcVariant::PopFlame;
        let main_rom = load_unpacked_region(rom_set, "maincpu", 0x4000);
        let gfx1 = load_unpacked_region(rom_set, "gfx1", 0x2000);
        let gfx2 = load_unpacked_region(rom_set, "gfx2", 0x2000);
        let proms = rom_set.region("proms").unwrap_or(&[]);

        let mut palette = Palette::new(256);
        for i in 0..256usize {
            let p0 = proms.get(i).copied().unwrap_or(0);
            let p1 = proms.get(0x100 + i).copied().unwrap_or(0);
            let r = (u16::from(p0 & 1) * 85 + u16::from(p1 & 1) * 170).min(255) as u8;
            let g = (u16::from((p0 >> 2) & 1) * 85 + u16::from((p1 >> 2) & 1) * 170).min(255) as u8;
            let b = (u16::from((p0 >> 1) & 1) * 85 + u16::from((p1 >> 1) & 1) * 170).min(255) as u8;
            let dst = usize::from(bitswap8(i as u8, 5, 7, 6, 2, 1, 0, 4, 3));
            palette.set_rgb(dst, r, g, b);
        }

        let mut board = Self {
            desc: rom_set.desc,
            is_popflame,
            z80: Z80Cpu::new(),
            main_rom,
            gfx1,
            gfx2,
            palette,
            ram: vec![0u8; 0x4000],
            vram: vec![0u8; 0x800],
            vram2: vec![0u8; 0x800],
            scroll_reg: 0,
            pal_reg: 0,
            bank_reg: 0,
            in_vblank: false,
            prev_coin: false,
            nmi_pending: false,
            prot_count: 0,
            prot_seed: 0,
            in0: 0xFF,
            dsw0: 0x15,
            discrete: PhoenixDiscreteAudio::new(false, 0.20),
            config: *config,
            tmp_buf: vec![[0, 0, 0, 255]; 68 * 8 * 28 * 8],
            fb: Framebuffer::new(288, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_buf: Vec::with_capacity(1024),
        };
        board.apply_config(config);
        board.reset();
        Ok(board)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let coin = p1.has(ArcadePad::COIN) || p2.has(ArcadePad::COIN);
        if coin && !self.prev_coin {
            self.nmi_pending = true;
        }
        self.prev_coin = coin;

        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::START) {
            in0 &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            in0 &= !0x02;
        }
        if p1.has(ArcadePad::BTN1) {
            in0 &= !0x08;
        }
        if p1.has(ArcadePad::UP) {
            in0 &= !0x10;
        }
        if p1.has(ArcadePad::DOWN) {
            in0 &= !0x20;
        }
        if p1.has(ArcadePad::RIGHT) {
            in0 &= !0x40;
        }
        if p1.has(ArcadePad::LEFT) {
            in0 &= !0x80;
        }
        self.in0 = in0;
    }

    fn render_frame(&mut self) {
        let tmp_w = 68 * 8;
        let bank = usize::from(self.bank_reg) * 256;
        let pal_off = usize::from(self.pal_reg) * 8;

        // Draw 68x28 virtual bitmap (0..0x700 = 64x28 scrollable, 0x700..0x770 = 4x28 fixed bars).
        for offs in 0..0x770usize {
            let (tx, ty) = if offs < 0x700 {
                (offs % 64, offs / 64)
            } else {
                (64 + (offs - 0x700) % 4, (offs - 0x700) / 4)
            };
            let bg_code = usize::from(self.vram2[offs]) + bank;
            let bg_col = usize::from(self.vram2[offs] >> 5) + pal_off;
            let fg_code = usize::from(self.vram[offs]) + bank;
            let fg_col = usize::from(self.vram[offs] >> 5) + pal_off;
            for py in 0..8usize {
                let y = ty * 8 + py;
                let bg_hi = self.gfx1.get(0x1000 + bg_code * 8 + py).copied().unwrap_or(0);
                let bg_lo = self.gfx1.get(bg_code * 8 + py).copied().unwrap_or(0);
                let fg_hi = self.gfx2.get(0x1000 + fg_code * 8 + py).copied().unwrap_or(0);
                let fg_lo = self.gfx2.get(fg_code * 8 + py).copied().unwrap_or(0);
                for px in 0..8usize {
                    let bg_pix = ((bg_lo >> px) & 1) | (((bg_hi >> px) & 1) << 1);
                    let fg_pix = ((fg_lo >> px) & 1) | (((fg_hi >> px) & 1) << 1);
                    let rgba = if fg_pix != 0 {
                        self.palette.get((128 + fg_col * 4 + usize::from(fg_pix)) & 0xFF)
                    } else {
                        self.palette.get((bg_col * 4 + usize::from(bg_pix)) & 0xFF)
                    };
                    self.tmp_buf[y * tmp_w + tx * 8 + px] = rgba;
                }
            }
        }

        self.fb.clear([0, 0, 0, 255]);
        let scrollx = i32::from(self.scroll_reg);
        for y in 0..224usize {
            // Left fixed strip (x = 0..16 -> tmp x = 66*8 .. 68*8)
            for x in 0..16usize {
                self.fb.put_pixel_prio(x as i32, y as i32, self.tmp_buf[y * tmp_w + 66 * 8 + x], 0);
            }
            // Middle scrolled strip (x = 16..272 -> tmp x = ((x - 16 + scrollx) & 511))
            for x in 16..272usize {
                let sx = ((x as i32 - 16 + scrollx) & 0x1FF) as usize;
                self.fb.put_pixel_prio(x as i32, y as i32, self.tmp_buf[y * tmp_w + sx], 0);
            }
            // Right fixed strip (x = 272..288 -> tmp x = 64*8 .. 66*8)
            for x in 272..288usize {
                self.fb.put_pixel_prio(
                    x as i32,
                    y as i32,
                    self.tmp_buf[y * tmp_w + 64 * 8 + (x - 272)],
                    0,
                );
            }
        }
    }
}

struct NaughtyBoyBus<'a> {
    board: &'a mut NaughtyBoyBoard,
}

impl Z80Bus for NaughtyBoyBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => {
                self.board.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x4000..=0x7FFF => self.board.ram[usize::from(address - 0x4000)],
            0x8000..=0x87FF => self.board.vram[usize::from(address - 0x8000)],
            0x8800..=0x8FFF => self.board.vram2[usize::from(address - 0x8800)],
            0x9000..=0x97FF if self.board.is_popflame => {
                const SEED00: [u8; 4] = [0x78, 0x68, 0x48, 0xB8];
                const SEED10: [u8; 4] = [0x68, 0x60, 0x68, 0xE0];
                self.board.prot_count = (self.board.prot_count + 1) & 3;
                let base = if self.board.prot_seed == 0x10 {
                    SEED10[usize::from(self.board.prot_count)]
                } else {
                    SEED00[usize::from(self.board.prot_count)]
                };
                base | 1
            }
            0x9800..=0x9FFF => self.board.scroll_reg,
            0xB000..=0xB7FF => self.board.in0,
            0xB800..=0xBFFF => {
                let vb = if self.board.in_vblank { 0x00 } else { 0x80 };
                (self.board.dsw0 & 0x7F) | vb
            }
            _ => 0xFF,
        }
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x4000..=0x7FFF => self.board.ram[usize::from(address - 0x4000)] = value,
            0x8000..=0x87FF => self.board.vram[usize::from(address - 0x8000)] = value,
            0x8800..=0x8FFF => self.board.vram2[usize::from(address - 0x8800)] = value,
            0x9000..=0x97FF => {
                self.board.discrete.control_c_w(value);
                self.board.pal_reg = (value >> 1) & 3;
                self.board.bank_reg =
                    if self.board.is_popflame { (value >> 3) & 1 } else { (value >> 2) & 1 };
            }
            0x9800..=0x9FFF => self.board.scroll_reg = value,
            0xA000..=0xA7FF => self.board.discrete.control_a_w(value),
            0xA800..=0xAFFF => self.board.discrete.control_b_w(value),
            0xB000..=0xB7FF if self.board.is_popflame => {
                self.board.prot_seed = value;
                self.board.prot_count = 0;
            }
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
        false
    }
    fn nmi(&mut self, _at: u64) -> bool {
        let p = self.board.nmi_pending;
        self.board.nmi_pending = false;
        p
    }
}

impl ArcadeDriver for NaughtyBoyBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }
    fn hardware_summary(&self) -> String {
        if self.is_popflame {
            "Jaleco Pop Flamer (Z80 3 MHz + TMS3615 + Discrete Sound)".to_owned()
        } else {
            "Jaleco Naughty Boy (Z80 3 MHz + TMS3615 + Discrete Sound)".to_owned()
        }
    }
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let cycles_per_line = (195 * speed_pct) / 100; // 3 MHz / 60 Hz / 256 lines
        let out_samples = ((f64::from(DEFAULT_SAMPLE_RATE) / self.desc.screen.refresh_hz).round()
            as usize)
            .max(1);
        self.audio_buf.clear();

        for line in 0..256usize {
            self.in_vblank = line >= 224;
            let target = self.z80.cycles() + cycles_per_line;
            let mut z80 = self.z80;
            let mut bus = NaughtyBoyBus { board: self };
            z80.run(&mut bus, target);
            self.z80 = z80;

            if render_audio {
                let s_start = (line * out_samples) / 256;
                let s_end = ((line + 1) * out_samples) / 256;
                for _ in s_start..s_end {
                    self.audio_buf.push(self.discrete.step_sample());
                }
            }
        }

        if render_video {
            self.render_frame();
        }
        if render_audio {
            self.mixer.begin_frame(out_samples);
            self.mixer.mix_mono(&self.audio_buf, 256);
            let _ = self.mixer.finish_frame(false);
        }
    }
    fn reset(&mut self) {
        self.z80 = Z80Cpu::new();
        self.ram.fill(0);
        self.vram.fill(0);
        self.vram2.fill(0);
        self.scroll_reg = 0;
        self.pal_reg = 0;
        self.bank_reg = 0;
        self.in_vblank = false;
        self.prev_coin = false;
        self.nmi_pending = false;
        self.prot_count = 0;
        self.prot_seed = 0;
        self.discrete = PhoenixDiscreteAudio::new(false, 0.20);
        self.mixer.reset();
    }
    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: 288, height: 224, rgba: self.fb.rgba() }
    }
    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }
    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.dsw0 = 0x15; // 3 lives, 30k bonus, 1C/1C, easy, upright
    }
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"NBOY", 1, |io, _| {
            self.z80.state(io);
            self.ram.state(io);
            self.vram.state(io);
            self.vram2.state(io);
            self.scroll_reg.state(io);
            self.pal_reg.state(io);
            self.bank_reg.state(io);
            self.in_vblank.state(io);
            self.prev_coin.state(io);
            self.nmi_pending.state(io);
            self.prot_count.state(io);
            self.prot_seed.state(io);
            self.discrete.state(io);
            self.mixer.state(io);
        });
    }
    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}

// ============================================================================
// Driver 3: Nichibutsu Crazy Climber / Crazy Kong / River Patrol (`cclimber.cpp`)
// ============================================================================

/// Crazy Climber TTL 4-bit voice sample ROM playback (`shared/cclimber_a.cpp`).
#[derive(Clone, Debug, Default)]
struct CClimberSamplePlayer {
    address: u32,
    start_address: u8,
    loop_address: u8,
    sample_rate: u8,
    sample_volume: u8,
    trigger: bool,
    tick_accum: f64,
    dac_nibble: u8,
}

impl CClimberSamplePlayer {
    fn set_trigger(&mut self, high: bool) {
        if high && !self.trigger {
            self.address = u32::from(self.start_address) * 64;
        }
        self.trigger = high;
    }

    fn step_sample(&mut self, rom: &[u8]) -> f32 {
        if rom.is_empty() {
            return 0.0;
        }
        // Sample clock = 18.432 MHz / 12 / 2 = 768_000 Hz, divider = (256 - sample_rate).
        let div = f64::from(256u32.saturating_sub(u32::from(self.sample_rate)).max(1));
        let rate_hz = 768_000.0 / div;
        self.tick_accum += rate_hz * AUDIO_DT;
        while self.tick_accum >= 1.0 {
            self.tick_accum -= 1.0;
            let byte = rom[((self.address >> 1) as usize) % rom.len()];
            self.dac_nibble = if (self.address & 1) != 0 { byte & 0x0F } else { byte >> 4 };
            if self.trigger {
                self.address = self.address.wrapping_add(1);
            }
            if byte == 0x70 {
                self.address = u32::from(self.loop_address) * 64;
            }
        }
        let gain = f32::from(self.sample_volume & 0x1F) / 31.0;
        ((f32::from(self.dac_nibble) - 8.0) / 8.0) * gain
    }
}

impl Stateful for CClimberSamplePlayer {
    fn state(&mut self, io: &mut StateIo) {
        self.address.state(io);
        self.start_address.state(io);
        self.loop_address.state(io);
        self.sample_rate.state(io);
        self.sample_volume.state(io);
        self.trigger.state(io);
        self.tick_accum.state(io);
        self.dac_nibble.state(io);
    }
}

struct CClimberBoard {
    desc: &'static RomSetDesc,
    variant: PhxCcVariant,
    z80: Z80Cpu,
    ay: Ym2149,
    ay_addr: u8,
    sampler: CClimberSamplePlayer,
    main_rom: Vec<u8>,
    decrypted_opcodes: Option<Vec<u8>>,
    samples_rom: Vec<u8>,
    gfx1: Vec<u8>,
    gfx2: Vec<u8>,
    palette: Palette,
    ckong_ram: Vec<u8>,
    ram: Vec<u8>,
    bigsprite_ram: Vec<u8>,
    video_ram: Vec<u8>,
    column_scroll: [u8; 32],
    sprite_ram: [u8; 32],
    bigsprite_ctrl: [u8; 4],
    color_ram: Vec<u8>,
    nmi_mask: bool,
    nmi_pending: bool,
    flip_x: bool,
    flip_y: bool,
    in_p1: u8,
    in_p2: u8,
    in_sys: u8,
    dsw: u8,
    config: DriverConfig,
    fb: Framebuffer,
    mixer: AudioMixer,
    ay_buf: Vec<i16>,
    sample_buf: Vec<i16>,
}

impl CClimberBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = variant_for(rom_set.desc.shortname);
        let decrypt = cc_decrypt_for(rom_set.desc.shortname);
        let mut main_rom = load_unpacked_region(rom_set, "maincpu", 0x8000);
        let mut decrypted_opcodes = None;

        match decrypt {
            CcDecrypt::CClimberProm => {
                if let Some(prom) = rom_set.region("decryption_prom")
                    && prom.len() >= 128
                {
                    let mut dec = main_rom.clone();
                    for a in 0..0x6000.min(main_rom.len()) {
                        let src = main_rom[a];
                        let j = usize::from(src & 0x01)
                            | usize::from((src & 0x04) >> 1)
                            | usize::from((src & 0x10) >> 1)
                            | usize::from((src & 0x40) >> 4)
                            | ((a & 1) << 6)
                            | usize::from((src & 0x02) << 3)
                            | usize::from((src & 0x80) >> 2);
                        let prm = prom[j & 0x7F];
                        dec[a] = (src & 0xAA)
                            | (prm & 0x01)
                            | ((prm & 0x02) << 1)
                            | ((prm & 0x04) << 4)
                            | ((prm & 0x08) << 1);
                    }
                    decrypted_opcodes = Some(dec);
                }
            }
            CcDecrypt::CKongXorF0 => {
                for b in main_rom.iter_mut().take(0x6000) {
                    *b ^= 0xF0;
                }
            }
            CcDecrypt::DKing => {
                for base in (0..0x5000.min(main_rom.len())).step_by(0x1000) {
                    for i in 0x0500..0x0800 {
                        if base + i < main_rom.len() {
                            main_rom[base + i] ^= 0xFF;
                        }
                    }
                    for i in 0x0D00..0x1000 {
                        if base + i < main_rom.len() {
                            main_rom[base + i] ^= 0xFF;
                        }
                    }
                }
            }
            CcDecrypt::RPatrol => {
                for (i, b) in main_rom.iter_mut().take(0x5000).enumerate() {
                    *b ^= if (i & 1) == 0 { 0x79 } else { 0x5B };
                }
            }
            CcDecrypt::None => {}
        }

        let samples_rom = rom_set.region("cclimber_audio:samples").unwrap_or(&[]).to_vec();
        let gfx1 = if rom_set.region("tile").is_some() {
            load_unpacked_region(rom_set, "tile", 0x4000)
        } else {
            load_unpacked_region(rom_set, "gfx1", 0x4000)
        };
        let gfx2 = if rom_set.region("bigsprite").is_some() {
            load_unpacked_region(rom_set, "bigsprite", 0x1000)
        } else {
            load_unpacked_region(rom_set, "gfx2", 0x1000)
        };
        let proms = rom_set.region("proms").unwrap_or(&[]);

        let mut palette = Palette::new(256);
        for (i, &v) in proms.iter().take(256).enumerate() {
            let r = (u16::from(v & 1) * 0x21
                + u16::from((v >> 1) & 1) * 0x47
                + u16::from((v >> 2) & 1) * 0x97)
                .min(255) as u8;
            let g = (u16::from((v >> 3) & 1) * 0x21
                + u16::from((v >> 4) & 1) * 0x47
                + u16::from((v >> 5) & 1) * 0x97)
                .min(255) as u8;
            let b =
                (u16::from((v >> 6) & 1) * 0x47 + u16::from((v >> 7) & 1) * 0x97).min(255) as u8;
            palette.set_rgb(i, r, g, b);
        }

        let mut board = Self {
            desc: rom_set.desc,
            variant,
            z80: Z80Cpu::new(),
            ay: Ym2149::ay38910(),
            ay_addr: 0,
            sampler: CClimberSamplePlayer::default(),
            main_rom,
            decrypted_opcodes,
            samples_rom,
            gfx1,
            gfx2,
            palette,
            ckong_ram: vec![0u8; 0xC00],
            ram: vec![0u8; 0x800],
            bigsprite_ram: vec![0u8; 0x100],
            video_ram: vec![0u8; 0x400],
            column_scroll: [0; 32],
            sprite_ram: [0; 32],
            bigsprite_ctrl: [0; 4],
            color_ram: vec![0u8; 0x400],
            nmi_mask: false,
            nmi_pending: false,
            flip_x: false,
            flip_y: false,
            in_p1: 0,
            in_p2: 0,
            in_sys: 0x10,
            dsw: 0x00,
            config: *config,
            fb: Framebuffer::new(256, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ay_buf: Vec::with_capacity(4096),
            sample_buf: Vec::with_capacity(1024),
        };
        board.apply_config(config);
        board.reset();
        Ok(board)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let ax = input.axes[0];

        if self.variant == PhxCcVariant::CClimber {
            // Twin-stick arcade layout: Left Stick/D-pad = bits 0..3, Right Stick/face diamond = bits 4..7.
            let mut r1 = 0u8;
            if p1.has(ArcadePad::UP) || ax[1] > 10_000 {
                r1 |= 0x01;
            }
            if p1.has(ArcadePad::DOWN) || ax[1] < -10_000 {
                r1 |= 0x02;
            }
            if p1.has(ArcadePad::LEFT) || ax[0] < -10_000 {
                r1 |= 0x04;
            }
            if p1.has(ArcadePad::RIGHT) || ax[0] > 10_000 {
                r1 |= 0x08;
            }
            // Right stick + face diamond (BTN4=Up, BTN1=Down, BTN3=Left, BTN2=Right)
            if p1.has(ArcadePad::BTN4) || ax[3] > 10_000 {
                r1 |= 0x10;
            }
            if p1.has(ArcadePad::BTN1) || ax[3] < -10_000 {
                r1 |= 0x20;
            }
            if p1.has(ArcadePad::BTN3) || ax[2] < -10_000 {
                r1 |= 0x40;
            }
            if p1.has(ArcadePad::BTN2) || ax[2] > 10_000 {
                r1 |= 0x80;
            }
            self.in_p1 = r1;
            self.in_p2 = r1;
        } else {
            // Crazy Kong / River Patrol / Swimmer: P1/P2 bits 3=BTN1, 4=UP, 5=DOWN, 6=LEFT, 7=RIGHT.
            let mut r1 = 0u8;
            if p1.has(ArcadePad::BTN1) {
                r1 |= 0x08;
            }
            if p1.has(ArcadePad::UP) {
                r1 |= 0x10;
            }
            if p1.has(ArcadePad::DOWN) {
                r1 |= 0x20;
            }
            if p1.has(ArcadePad::LEFT) {
                r1 |= 0x40;
            }
            if p1.has(ArcadePad::RIGHT) {
                r1 |= 0x80;
            }
            let mut r2 = 0u8;
            if p2.has(ArcadePad::BTN1) {
                r2 |= 0x08;
            }
            if p2.has(ArcadePad::UP) {
                r2 |= 0x10;
            }
            if p2.has(ArcadePad::DOWN) {
                r2 |= 0x20;
            }
            if p2.has(ArcadePad::LEFT) {
                r2 |= 0x40;
            }
            if p2.has(ArcadePad::RIGHT) {
                r2 |= 0x80;
            }
            self.in_p1 = r1;
            self.in_p2 = r2;
        }

        if self.variant == PhxCcVariant::CKong {
            // Crazy Kong SYSTEM bits 0..3 are active-low.
            let mut sys = 0x0Fu8;
            if p1.has(ArcadePad::COIN) {
                sys &= !0x01;
            }
            if p2.has(ArcadePad::COIN) {
                sys &= !0x02;
            }
            if p1.has(ArcadePad::START) {
                sys &= !0x04;
            }
            if p2.has(ArcadePad::START) {
                sys &= !0x08;
            }
            self.in_sys = sys;
        } else {
            let mut sys = 0x10u8; // Upright cabinet
            if p1.has(ArcadePad::COIN) {
                sys |= 0x01;
            }
            if p2.has(ArcadePad::COIN) {
                sys |= 0x02;
            }
            if p1.has(ArcadePad::START) {
                sys |= 0x04;
            }
            if p2.has(ArcadePad::START) {
                sys |= 0x08;
            }
            self.in_sys = sys;
        }
    }

    fn render_frame(&mut self) {
        self.fb.clear(self.palette.get(0));
        let half1 = self.gfx1.len() / 2;
        let num_chars = (half1 / 8).max(1);

        // 1. 32x32 2bpp column-scrolled playfield (visible rows y = 16..240 -> fy = 0..224).
        for tx in 0..32usize {
            let col_scroll = usize::from(self.column_scroll[tx]);
            for fy in 0..224usize {
                let my = (fy + 16 + col_scroll) & 0xFF;
                let ty = my >> 3;
                let py = my & 7;
                let raw_idx = ty * 32 + tx;
                let attr0 = self.color_ram[raw_idx];
                let flip_x = (attr0 & 0x40) != 0;
                let flip_y = (attr0 & 0x80) != 0;
                let idx = if flip_y { raw_idx ^ 0x20 } else { raw_idx };
                let attr = self.color_ram[idx];
                let code = ((usize::from(attr & 0x10) << 5)
                    | (usize::from(attr & 0x20) << 3)
                    | usize::from(self.video_ram[idx]))
                    % num_chars;
                let color = usize::from(attr & 0x0F);
                let row = if flip_y { 7 - py } else { py };
                let b0 = self.gfx1.get(code * 8 + row).copied().unwrap_or(0);
                let b1 = self.gfx1.get(half1 + code * 8 + row).copied().unwrap_or(0);
                for px in 0..8usize {
                    let bit = if flip_x { px } else { 7 - px };
                    let pix = ((b0 >> bit) & 1) | (((b1 >> bit) & 1) << 1);
                    let pen = (color * 4 + usize::from(pix)) & 0xFF;
                    self.fb.put_pixel_prio(
                        (tx * 8 + px) as i32,
                        fy as i32,
                        self.palette.get(pen),
                        0,
                    );
                }
            }
        }

        // 2. Big sprite (16x16 tiles = 128x128px, priority determined by bigsprite_ctrl[0] bit 0).
        let bs_prio = if (self.bigsprite_ctrl[0] & 1) != 0 { 1u8 } else { 2u8 };
        let half2 = self.gfx2.len() / 2;
        let num_bs = (half2 / 8).max(1);
        let bs_sx_off = i32::from(self.bigsprite_ctrl[3].wrapping_sub(8));
        let bs_sy_off = i32::from(self.bigsprite_ctrl[2]);
        let bs_color = usize::from(self.bigsprite_ctrl[1] & 0x07);
        let bs_bank = usize::from(self.bigsprite_ctrl[1] & 0x08) << 5;
        for by in 0..16usize {
            for bx in 0..16usize {
                let code = (bs_bank | usize::from(self.bigsprite_ram[by * 16 + bx])) % num_bs;
                for py in 0..8usize {
                    let b0 = self.gfx2.get(code * 8 + py).copied().unwrap_or(0);
                    let b1 = self.gfx2.get(half2 + code * 8 + py).copied().unwrap_or(0);
                    if (b0 | b1) == 0 {
                        continue;
                    }
                    let y = ((by * 8 + py) as i32 - bs_sy_off).rem_euclid(256) - 16;
                    if !(0..224).contains(&y) {
                        continue;
                    }
                    for px in 0..8usize {
                        let bit = 7 - px;
                        let pix = ((b0 >> bit) & 1) | (((b1 >> bit) & 1) << 1);
                        if pix == 0 {
                            continue;
                        }
                        let x = ((bx * 8 + px) as i32 - bs_sx_off).rem_euclid(256);
                        let pen = (64 + bs_color * 4 + usize::from(pix)) & 0xFF;
                        self.fb.put_pixel_prio(x, y, self.palette.get(pen), bs_prio);
                    }
                }
            }
        }

        // 3. Normal 16x16 sprites (8 sprites at 0x9880..0x989F, drawn back-to-front).
        let num_spr = (half1 / 32).max(1);
        for offs in (0..32usize).step_by(4).rev() {
            let b0 = self.sprite_ram[offs];
            let b1 = self.sprite_ram[offs + 1];
            let sy = i32::from(self.sprite_ram[offs + 2]) - 16;
            let sx = i32::from(self.sprite_ram[offs + 3]) + 1;
            let code = ((usize::from(b1 & 0x10) << 3)
                | (usize::from(b1 & 0x20) << 1)
                | usize::from(b0 & 0x3F))
                % num_spr;
            let color = usize::from(b1 & 0x0F);
            let flipx = (b0 & 0x40) != 0;
            let flipy = (b0 & 0x80) != 0;
            for py in 0..16usize {
                let row = if flipy { 15 - py } else { py };
                let dy = sy + py as i32;
                if !(0..224).contains(&dy) {
                    continue;
                }
                let qy = if row < 8 { row } else { 16 + (row - 8) };
                let p0_l = self.gfx1.get(code * 32 + qy).copied().unwrap_or(0);
                let p0_r = self.gfx1.get(code * 32 + qy + 8).copied().unwrap_or(0);
                let p1_l = self.gfx1.get(half1 + code * 32 + qy).copied().unwrap_or(0);
                let p1_r = self.gfx1.get(half1 + code * 32 + qy + 8).copied().unwrap_or(0);
                for px in 0..16usize {
                    let col = if flipx { 15 - px } else { px };
                    let (s0, s1, bit) =
                        if col < 8 { (p0_l, p1_l, 7 - col) } else { (p0_r, p1_r, 15 - col) };
                    let pix = ((s0 >> bit) & 1) | (((s1 >> bit) & 1) << 1);
                    if pix == 0 {
                        continue;
                    }
                    let dx = (sx + px as i32) & 0xFF;
                    let pen = (color * 4 + usize::from(pix)) & 0xFF;
                    self.fb.put_pixel_prio(dx, dy, self.palette.get(pen), 2);
                }
            }
        }
    }
}

struct CClimberZ80Bus<'a> {
    board: &'a mut CClimberBoard,
}

impl Z80Bus for CClimberZ80Bus<'_> {
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        if address < 0x6000
            && let Some(ref dec) = self.board.decrypted_opcodes
        {
            return dec.get(usize::from(address)).copied().unwrap_or(0xFF);
        }
        self.read(address, at)
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x5FFF => {
                self.board.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x6000..=0x6BFF => self.board.ckong_ram[usize::from(address - 0x6000)],
            0x8000..=0x87FF => self.board.ram[usize::from(address - 0x8000)],
            0x8800..=0x88FF => self.board.bigsprite_ram[usize::from(address - 0x8800)],
            0x9000..=0x97FF => self.board.video_ram[usize::from(address & 0x3FF)],
            0x9800..=0x981F => self.board.column_scroll[usize::from(address - 0x9800)],
            0x9880..=0x989F => self.board.sprite_ram[usize::from(address - 0x9880)],
            0x98DC..=0x98DF => self.board.bigsprite_ctrl[usize::from(address - 0x98DC)],
            0x9C00..=0x9FFF => self.board.color_ram[usize::from(address - 0x9C00)],
            0xA000..=0xA7FF => self.board.in_p1,
            0xA800..=0xAFFF => self.board.in_p2,
            0xB000..=0xB7FF => self.board.dsw,
            0xB800..=0xBFFF => self.board.in_sys,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x6000..=0x6BFF => self.board.ckong_ram[usize::from(address - 0x6000)] = value,
            0x8000..=0x87FF => self.board.ram[usize::from(address - 0x8000)] = value,
            0x8800..=0x88FF => self.board.bigsprite_ram[usize::from(address - 0x8800)] = value,
            0x9000..=0x97FF => self.board.video_ram[usize::from(address & 0x3FF)] = value,
            0x9800..=0x981F => self.board.column_scroll[usize::from(address - 0x9800)] = value,
            0x9880..=0x989F => self.board.sprite_ram[usize::from(address - 0x9880)] = value,
            0x98DC..=0x98DF | 0x98FC..=0x98FF => {
                self.board.bigsprite_ctrl[usize::from(address & 3)] = value;
            }
            0x9C00..=0x9FFF => {
                // A5 not connected on color RAM (`cclimber_colorram_w`).
                let off = usize::from(address - 0x9C00);
                self.board.color_ram[off & !0x20] = value;
                self.board.color_ram[off | 0x20] = value;
            }
            0xA000..=0xA007 => {
                let high = (value & 1) != 0;
                match address & 7 {
                    0 => self.board.nmi_mask = high,
                    1 => self.board.flip_x = high,
                    2 => self.board.flip_y = high,
                    4 => self.board.sampler.set_trigger(high),
                    _ => {}
                }
            }
            0xA800 => self.board.sampler.sample_rate = value,
            0xB000 => self.board.sampler.sample_volume = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if (port & 0xFF) == 0x0C { self.board.ay.read(self.board.ay_addr) } else { 0xFF }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x08 => self.board.ay_addr = value & 0x0F,
            0x09 => {
                self.board.ay.write(self.board.ay_addr, value);
                if self.board.ay_addr == 14 {
                    self.board.sampler.start_address = value;
                } else if self.board.ay_addr == 15 {
                    self.board.sampler.loop_address = value;
                }
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }

    fn nmi(&mut self, _at: u64) -> bool {
        let p = self.board.nmi_pending;
        self.board.nmi_pending = false;
        p
    }
}

impl ArcadeDriver for CClimberBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }
    fn hardware_summary(&self) -> String {
        "Nichibutsu Crazy Climber (Z80 3.072 MHz + AY-3-8910 + 4-bit Voice Samples)".to_owned()
    }
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let cycles_per_line = (194 * speed_pct) / 100; // 3.072 MHz / 60 Hz / 264 lines
        let out_samples = ((f64::from(DEFAULT_SAMPLE_RATE) / self.desc.screen.refresh_hz).round()
            as usize)
            .max(1);
        self.ay_buf.clear();
        self.sample_buf.clear();

        for line in 0..264usize {
            if line == 240 && self.nmi_mask {
                self.nmi_pending = true;
            }
            let target = self.z80.cycles() + cycles_per_line;
            let mut z80 = self.z80;
            let mut bus = CClimberZ80Bus { board: self };
            z80.run(&mut bus, target);
            self.z80 = z80;

            if render_audio {
                // AY-3-8910 at 1.536 MHz: ~97 clocks/line -> 3 averaged blocks of 4x8 clocks.
                for _ in 0..3 {
                    let mut sum = 0.0f32;
                    for _ in 0..4 {
                        self.ay.clock_many(8);
                        sum += self.ay.output();
                    }
                    self.ay_buf.push(((sum * 0.25) * 24000.0).clamp(-32768.0, 32767.0) as i16);
                }
                let s_start = (line * out_samples) / 264;
                let s_end = ((line + 1) * out_samples) / 264;
                for _ in s_start..s_end {
                    let pcm = self.sampler.step_sample(&self.samples_rom);
                    self.sample_buf.push((pcm * 18000.0).clamp(-32768.0, 32767.0) as i16);
                }
            }
        }

        if render_video {
            self.render_frame();
        }
        if render_audio {
            self.mixer.begin_frame(out_samples);
            self.mixer.mix_resampled_mono(&self.ay_buf, 220);
            self.mixer.mix_mono(&self.sample_buf, 200);
            let _ = self.mixer.finish_frame(false);
        }
    }
    fn reset(&mut self) {
        self.z80 = Z80Cpu::new();
        self.ay = Ym2149::ay38910();
        self.ay_addr = 0;
        self.sampler = CClimberSamplePlayer::default();
        self.ckong_ram.fill(0);
        self.ram.fill(0);
        self.bigsprite_ram.fill(0);
        self.video_ram.fill(0);
        self.column_scroll = [0; 32];
        self.sprite_ram = [0; 32];
        self.bigsprite_ctrl = [0; 4];
        self.color_ram.fill(0);
        self.nmi_mask = false;
        self.nmi_pending = false;
        self.flip_x = false;
        self.flip_y = false;
        self.mixer.reset();
    }
    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: 256, height: 224, rgba: self.fb.rgba() }
    }
    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }
    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.dsw = if self.variant == PhxCcVariant::CKong {
            0x80 // Upright cabinet, 3 lives, 1C/1C
        } else if config.free_play {
            0xC0
        } else {
            0x00
        };
    }
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CCLM", 1, |io, _| {
            self.z80.state(io);
            self.ay.state(io);
            self.ay_addr.state(io);
            self.sampler.state(io);
            self.ckong_ram.state(io);
            self.ram.state(io);
            self.bigsprite_ram.state(io);
            self.video_ram.state(io);
            self.column_scroll.state(io);
            self.sprite_ram.state(io);
            self.bigsprite_ctrl.state(io);
            self.color_ram.state(io);
            self.nmi_mask.state(io);
            self.nmi_pending.state(io);
            self.flip_x.state(io);
            self.flip_y.state(io);
            self.mixer.state(io);
        });
    }
    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}

/// Instantiates a Phoenix / Pleiads / Survival board driver.
pub fn create_phoenix(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(PhoenixBoard::new(rom_set, config)?))
}

/// Instantiates a Naughty Boy / Pop Flamer board driver.
pub fn create_naughtyb(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(NaughtyBoyBoard::new(rom_set, config)?))
}

/// Instantiates a Crazy Climber / Crazy Kong / River Patrol board driver.
pub fn create_cclimber(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(CClimberBoard::new(rom_set, config)?))
}
