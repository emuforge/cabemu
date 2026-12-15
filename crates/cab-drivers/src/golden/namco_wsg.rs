//! Shared Namco 3-voice Wavetable Sound Generator (WSG) and resistor-weighted
//! 32-color PROM palette decoder used by Pac-Man / Ms. Pac-Man and Galaga.

use forge_state::{StateIo, Stateful};

/// Native clock rate of the Namco 3-voice WSG (`18.432 MHz / 6 / 32 = 96,000 Hz`).
pub const NAMCO_WSG_CLOCK_HZ: u32 = 96_000;

/// Computes exact resistor-weighted Namco 32-color PROM palette entries
/// (`1000 / 470 / 220` ohm on R and G, `470 / 220` ohm on B).
///
/// Matches the 82S123 color PROM resistor ladder used on Pac-Man and Galaga:
/// - bits 0..=2 -> Red (1000, 470, 220 ohm)
/// - bits 3..=5 -> Green (1000, 470, 220 ohm)
/// - bits 6..=7 -> Blue (470, 220 ohm)
#[must_use]
pub fn decode_namco_32_color_prom(prom: &[u8]) -> [[u8; 4]; 32] {
    // Conductances: 1/1000 = 0.001, 1/470 = 0.00212766, 1/220 = 0.00454545.
    // Normalized to 255:
    //   3-bit (R, G): weights [33.23, 70.71, 151.06] -> sums to 255.0
    //   2-bit (B):    weights [81.29, 173.71]        -> sums to 255.0
    const W3: [u32; 3] = [33, 71, 151];
    const W2: [u32; 2] = [81, 174];

    let mut out = [[0, 0, 0, 0xFF]; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        let byte = prom.get(i).copied().unwrap_or(0);
        let r = ((u32::from(byte & 1) * W3[0])
            + (u32::from((byte >> 1) & 1) * W3[1])
            + (u32::from((byte >> 2) & 1) * W3[2]))
            .min(255) as u8;
        let g = ((u32::from((byte >> 3) & 1) * W3[0])
            + (u32::from((byte >> 4) & 1) * W3[1])
            + (u32::from((byte >> 5) & 1) * W3[2]))
            .min(255) as u8;
        let b = ((u32::from((byte >> 6) & 1) * W2[0]) + (u32::from((byte >> 7) & 1) * W2[1]))
            .min(255) as u8;
        *slot = [r, g, b, 0xFF];
    }
    out
}

/// 3-voice Namco WSG wavetable sound generator backed by a 256-byte waveform PROM
/// (8 waveforms of 32 signed 4-bit samples).
#[derive(Clone, Debug)]
pub struct NamcoWsg {
    /// 256-byte waveform PROM (8 waveforms x 32 samples, low nibble used).
    wave_prom: [u8; 256],
    /// 32 sound register nibbles written at `0x5040..=0x505F` (Pac-Man) or `0x6800..=0x681F` (Galaga).
    regs: [u8; 32],
    /// 20-bit phase accumulators for voices 0..=2.
    counter: [u32; 3],
    /// Master sound output enable latch (Pac-Man `0x5001`; always `true` on Galaga).
    enabled: bool,
    /// Fractional accumulator for clocking `96,000 Hz` ticks per `44,100 Hz` output sample.
    step_accum: u32,
}

impl NamcoWsg {
    /// Creates a new Namco WSG initialized from the 256-byte waveform PROM (`82s126.1m` / `prom-1.1d`).
    #[must_use]
    pub fn new(wave_prom_slice: &[u8]) -> Self {
        let mut wave_prom = [0u8; 256];
        let n = wave_prom_slice.len().min(256);
        wave_prom[..n].copy_from_slice(&wave_prom_slice[..n]);
        Self { wave_prom, regs: [0; 32], counter: [0; 3], enabled: true, step_accum: 0 }
    }

    /// Resets dynamic WSG registers and phase counters while retaining the waveform PROM.
    pub fn reset(&mut self, enabled_by_default: bool) {
        self.regs = [0; 32];
        self.counter = [0; 3];
        self.enabled = enabled_by_default;
        self.step_accum = 0;
    }

    /// Enables or mutes master WSG output.
    #[inline]
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Writes a 4-bit WSG register (`offset` in `0..32`).
    #[inline]
    pub fn write_reg(&mut self, offset: usize, data: u8) {
        if offset < 32 {
            self.regs[offset] = data & 0x0F;
        }
    }

    /// Returns the 20-bit frequency increment for voice `v` (`0..=2`).
    #[inline]
    fn voice_freq(&self, voice: usize) -> u32 {
        match voice {
            0 => {
                u32::from(self.regs[0x10])
                    | (u32::from(self.regs[0x11]) << 4)
                    | (u32::from(self.regs[0x12]) << 8)
                    | (u32::from(self.regs[0x13]) << 12)
                    | (u32::from(self.regs[0x14]) << 16)
            }
            1 => {
                (u32::from(self.regs[0x16]) << 4)
                    | (u32::from(self.regs[0x17]) << 8)
                    | (u32::from(self.regs[0x18]) << 12)
                    | (u32::from(self.regs[0x19]) << 16)
            }
            _ => {
                (u32::from(self.regs[0x1B]) << 4)
                    | (u32::from(self.regs[0x1C]) << 8)
                    | (u32::from(self.regs[0x1D]) << 12)
                    | (u32::from(self.regs[0x1E]) << 16)
            }
        }
    }

    /// Returns the 4-bit volume for voice `v` (`0..=2`).
    #[inline]
    fn voice_volume(&self, voice: usize) -> i32 {
        match voice {
            0 => i32::from(self.regs[0x15]),
            1 => i32::from(self.regs[0x1A]),
            _ => i32::from(self.regs[0x1F]),
        }
    }

    /// Returns the 3-bit waveform selector for voice `v` (`0..=2`).
    #[inline]
    fn voice_wave(&self, voice: usize) -> usize {
        match voice {
            0 => usize::from(self.regs[0x05] & 0x07),
            1 => usize::from(self.regs[0x0A] & 0x07),
            _ => usize::from(self.regs[0x0F] & 0x07),
        }
    }

    /// Advances all 3 voices by one `96,000 Hz` WSG tick and returns the signed mixed sample.
    #[inline]
    pub fn tick_96khz(&mut self) -> i32 {
        let mut sum = 0i32;
        for voice in 0..3 {
            let freq = self.voice_freq(voice);
            self.counter[voice] = (self.counter[voice].wrapping_add(freq)) & 0x000F_FFFF;
            if self.enabled {
                let vol = self.voice_volume(voice);
                if vol > 0 && freq > 0 {
                    let wave = self.voice_wave(voice);
                    let pos = ((self.counter[voice] >> 15) & 0x1F) as usize;
                    let raw = i32::from(self.wave_prom[(wave << 5) | pos] & 0x0F) - 8;
                    sum += raw * vol;
                }
            }
        }
        sum
    }

    /// Generates `sample_count` mono `i16` samples at `output_rate_hz` (typically `44,100 Hz`),
    /// box-averaging the internal `96,000 Hz` WSG ticks for clean anti-aliased audio.
    pub fn render_mono(&mut self, output_rate_hz: u32, dst: &mut [i16]) {
        let rate = output_rate_hz.max(8_000);
        for slot in dst.iter_mut() {
            self.step_accum += NAMCO_WSG_CLOCK_HZ;
            let mut ticks = 0i32;
            let mut acc = 0i32;
            while self.step_accum >= rate {
                self.step_accum -= rate;
                acc += self.tick_96khz();
                ticks += 1;
            }
            if ticks > 0 && self.enabled {
                // Max raw sum is 3 voices * 8 * 15 = 360. Scale to ~23,000 peak.
                let avg = acc / ticks;
                *slot = (avg * 64).clamp(-32_768, 32_767) as i16;
            } else {
                *slot = 0;
            }
        }
    }
}

impl Stateful for NamcoWsg {
    fn state(&mut self, io: &mut StateIo) {
        self.regs.state(io);
        self.counter.state(io);
        self.enabled.state(io);
        self.step_accum.state(io);
    }
}
