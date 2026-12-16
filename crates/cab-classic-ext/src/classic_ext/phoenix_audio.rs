//! Authentic Phoenix, Pleiads, Naughty Boy, and Pop Flamer audio emulation.
//!
//! Ported from audited MAME `mame0289` sources:
//! - `src/mame/phoenix/phoenix_a.h`, `phoenix_a.cpp` (`BSD-3-Clause`)
//! - `src/mame/phoenix/pleiads.h`, `pleiads.cpp` (`GPL-2.0+`)
//! - `src/devices/sound/tms36xx.h`, `tms36xx.cpp` (`BSD-3-Clause`)
//! - `src/devices/sound/discrete.h`, `disc_dev.hxx`, `disc_flt.hxx`,
//!   `disc_wav.hxx`, `disc_mth.hxx` (`BSD-3-Clause`)
//! - `src/devices/machine/rescap.h` (`BSD-3-Clause`)

use std::sync::OnceLock;

use forge_state::{StateIo, Stateful};

const VMIN: i32 = 0;
const VMAX: i32 = 32_767;

// ============================================================================
// Shared 18-bit CD4006 EXNOR Polynomial Table (`phoenix_a.cpp` / `pleiads.cpp`)
// ============================================================================

/// Returns the precomputed 18-bit CD4006 EXNOR shift-register bitstream
/// (`1 << 13` 32-bit words = 262,144 bits).
fn poly18_table() -> &'static [u32] {
    static TABLE: OnceLock<Vec<u32>> = OnceLock::new();
    TABLE
        .get_or_init(|| {
            let len = 1usize << (18 - 5);
            let mut out = vec![0u32; len];
            let mut shiftreg = 0u32;
            for word in &mut out {
                let mut bits = 0u32;
                for _ in 0..32 {
                    bits = (bits >> 1) | (shiftreg << 31);
                    if ((shiftreg >> 16) & 1) == ((shiftreg >> 17) & 1) {
                        shiftreg = (shiftreg << 1) | 1;
                    } else {
                        shiftreg <<= 1;
                    }
                }
                *word = bits;
            }
            out
        })
        .as_slice()
}

// ============================================================================
// MM6221AA / TMS3615 Sound Generator (`devices/sound/tms36xx.cpp`)
// ============================================================================

const FSCALE: f64 = 1024.0;
const TMS36XX_VMIN: i32 = 0x0000;
const TMS36XX_VMAX: i32 = 0x7FFF;

const fn note_c(n: u32) -> i32 {
    (((1024u32 << (n - 1)) as f64) * 1.18921) as i32
}
const fn note_cx(n: u32) -> i32 {
    (((1024u32 << (n - 1)) as f64) * 1.25992) as i32
}
const fn note_d(n: u32) -> i32 {
    (((1024u32 << (n - 1)) as f64) * 1.33484) as i32
}
#[allow(clippy::approx_constant)] // Matches MAME `tms36xx.cpp` `Dx(n)` 5-decimal constant `1.41421`.
const fn note_dx(n: u32) -> i32 {
    (((1024u32 << (n - 1)) as f64) * 1.41421) as i32
}
const fn note_e(n: u32) -> i32 {
    (((1024u32 << (n - 1)) as f64) * 1.49831) as i32
}
const fn note_f(n: u32) -> i32 {
    (((1024u32 << (n - 1)) as f64) * 1.58740) as i32
}
const fn note_fx(n: u32) -> i32 {
    (((1024u32 << (n - 1)) as f64) * 1.68179) as i32
}
const fn note_g(n: u32) -> i32 {
    (((1024u32 << (n - 1)) as f64) * 1.78180) as i32
}
const fn note_gx(n: u32) -> i32 {
    (((1024u32 << (n - 1)) as f64) * 1.88775) as i32
}
const fn note_a(n: u32) -> i32 {
    (1024u32 << n) as i32
}
const fn note_ax(n: u32) -> i32 {
    (((1024u32 << n) as f64) * 1.05946) as i32
}
const fn note_b(n: u32) -> i32 {
    (((1024u32 << n) as f64) * 1.12246) as i32
}

/// MM6221AA tune 1 (alarm, 32 active rows zero-padded to 96 rows of 6 harmonics).
const TUNE1_HEAD: &[[i32; 6]] = &[
    [note_c(3), 0, 0, note_c(2), 0, 0],
    [note_g(3), 0, 0, 0, 0, 0],
    [note_c(3), 0, 0, 0, 0, 0],
    [note_g(3), 0, 0, 0, 0, 0],
    [note_c(3), 0, 0, 0, 0, 0],
    [note_g(3), 0, 0, 0, 0, 0],
    [note_c(3), 0, 0, 0, 0, 0],
    [note_g(3), 0, 0, 0, 0, 0],
    [note_c(3), 0, 0, note_c(4), 0, 0],
    [note_g(3), 0, 0, 0, 0, 0],
    [note_c(3), 0, 0, 0, 0, 0],
    [note_g(3), 0, 0, 0, 0, 0],
    [note_c(3), 0, 0, 0, 0, 0],
    [note_g(3), 0, 0, 0, 0, 0],
    [note_c(3), 0, 0, 0, 0, 0],
    [note_g(3), 0, 0, 0, 0, 0],
    [note_c(3), 0, 0, note_c(2), 0, 0],
    [note_g(3), 0, 0, 0, 0, 0],
    [note_c(3), 0, 0, 0, 0, 0],
    [note_g(3), 0, 0, 0, 0, 0],
    [note_c(3), 0, 0, 0, 0, 0],
    [note_g(3), 0, 0, 0, 0, 0],
    [note_c(3), 0, 0, 0, 0, 0],
    [note_g(3), 0, 0, 0, 0, 0],
    [note_c(3), 0, 0, note_c(4), 0, 0],
    [note_g(3), 0, 0, 0, 0, 0],
    [note_c(3), 0, 0, 0, 0, 0],
    [note_g(3), 0, 0, 0, 0, 0],
    [note_c(3), 0, 0, 0, 0, 0],
    [note_g(3), 0, 0, 0, 0, 0],
    [note_c(3), 0, 0, 0, 0, 0],
    [note_g(3), 0, 0, 0, 0, 0],
];

/// MM6221AA tune 2 (Fur Elise, 48 active rows zero-padded to 96 rows).
const TUNE2_HEAD: &[[i32; 6]] = &[
    [note_d(3), note_d(4), note_d(5), 0, 0, 0],
    [note_cx(3), note_cx(4), note_cx(5), 0, 0, 0],
    [note_d(3), note_d(4), note_d(5), 0, 0, 0],
    [note_cx(3), note_cx(4), note_cx(5), 0, 0, 0],
    [note_d(3), note_d(4), note_d(5), 0, 0, 0],
    [note_a(2), note_a(3), note_a(4), 0, 0, 0],
    [note_c(3), note_c(4), note_c(5), 0, 0, 0],
    [note_ax(2), note_ax(3), note_ax(4), 0, 0, 0],
    [note_g(2), note_g(3), note_g(4), 0, 0, 0],
    [note_d(1), note_d(2), note_d(3), 0, 0, 0],
    [note_g(1), note_g(2), note_g(3), 0, 0, 0],
    [note_ax(1), note_ax(2), note_ax(3), 0, 0, 0],
    [note_d(2), note_d(3), note_d(4), 0, 0, 0],
    [note_g(2), note_g(3), note_g(4), 0, 0, 0],
    [note_a(2), note_a(3), note_a(4), 0, 0, 0],
    [note_d(1), note_d(2), note_d(3), 0, 0, 0],
    [note_a(1), note_a(2), note_a(3), 0, 0, 0],
    [note_d(2), note_d(3), note_d(4), 0, 0, 0],
    [note_fx(2), note_fx(3), note_fx(4), 0, 0, 0],
    [note_a(2), note_a(3), note_a(4), 0, 0, 0],
    [note_ax(2), note_ax(3), note_ax(4), 0, 0, 0],
    [note_d(1), note_d(2), note_d(3), 0, 0, 0],
    [note_g(1), note_g(2), note_g(3), 0, 0, 0],
    [note_ax(1), note_ax(2), note_ax(3), 0, 0, 0],
    [note_d(3), note_d(4), note_d(5), 0, 0, 0],
    [note_cx(3), note_cx(4), note_cx(5), 0, 0, 0],
    [note_d(3), note_d(4), note_d(5), 0, 0, 0],
    [note_cx(3), note_cx(4), note_cx(5), 0, 0, 0],
    [note_d(3), note_d(4), note_d(5), 0, 0, 0],
    [note_a(2), note_a(3), note_a(4), 0, 0, 0],
    [note_c(3), note_c(4), note_c(5), 0, 0, 0],
    [note_ax(2), note_ax(3), note_ax(4), 0, 0, 0],
    [note_g(2), note_g(3), note_g(4), 0, 0, 0],
    [note_d(1), note_d(2), note_d(3), 0, 0, 0],
    [note_g(1), note_g(2), note_g(3), 0, 0, 0],
    [note_ax(1), note_ax(2), note_ax(3), 0, 0, 0],
    [note_d(2), note_d(3), note_d(4), 0, 0, 0],
    [note_g(2), note_g(3), note_g(4), 0, 0, 0],
    [note_a(2), note_a(3), note_a(4), 0, 0, 0],
    [note_d(1), note_d(2), note_d(3), 0, 0, 0],
    [note_a(1), note_a(2), note_a(3), 0, 0, 0],
    [note_d(2), note_d(3), note_d(4), 0, 0, 0],
    [note_ax(2), note_ax(3), note_ax(4), 0, 0, 0],
    [note_a(2), note_a(3), note_a(4), 0, 0, 0],
    [0, 0, 0, note_g(2), note_g(3), note_g(4)],
    [note_d(1), note_d(2), note_d(3), 0, 0, 0],
    [note_g(1), note_g(2), note_g(3), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
];

/// MM6221AA tune 3 (Romance de Amor / Jeux Interdits, 96 rows).
const TUNE3: &[[i32; 6]] = &[
    [note_a(2), note_a(3), note_a(4), note_d(1), note_d(2), note_d(3)],
    [0, 0, 0, 0, 0, 0],
    [note_a(2), note_a(3), note_a(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_a(2), note_a(3), note_a(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_a(2), note_a(3), note_a(4), note_a(1), note_a(2), note_a(3)],
    [0, 0, 0, 0, 0, 0],
    [note_g(2), note_g(3), note_g(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_f(2), note_f(3), note_f(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_f(2), note_f(3), note_f(4), note_f(1), note_f(2), note_f(3)],
    [0, 0, 0, 0, 0, 0],
    [note_e(2), note_e(3), note_e(4), note_f(1), note_f(2), note_f(3)],
    [0, 0, 0, 0, 0, 0],
    [note_d(2), note_d(3), note_d(4), note_f(1), note_f(2), note_f(3)],
    [0, 0, 0, 0, 0, 0],
    [note_d(2), note_d(3), note_d(4), note_a(1), note_a(2), note_a(3)],
    [0, 0, 0, 0, 0, 0],
    [note_f(2), note_f(3), note_f(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_a(2), note_a(3), note_a(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_d(3), note_d(4), note_d(5), note_d(1), note_d(2), note_d(3)],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, note_d(1), note_d(2), note_d(3)],
    [0, 0, 0, note_f(1), note_f(2), note_f(3)],
    [0, 0, 0, note_a(1), note_a(2), note_a(3)],
    [0, 0, 0, note_d(2), note_d(2), note_d(2)],
    [note_d(3), note_d(4), note_d(5), note_d(1), note_d(2), note_d(3)],
    [0, 0, 0, 0, 0, 0],
    [note_c(3), note_c(4), note_c(5), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_ax(2), note_ax(3), note_ax(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_ax(2), note_ax(3), note_ax(4), note_ax(1), note_ax(2), note_ax(3)],
    [0, 0, 0, 0, 0, 0],
    [note_a(2), note_a(3), note_a(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_g(2), note_g(3), note_g(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_g(2), note_g(3), note_g(4), note_g(1), note_g(2), note_g(3)],
    [0, 0, 0, 0, 0, 0],
    [note_a(2), note_a(3), note_a(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_ax(2), note_ax(3), note_ax(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_a(2), note_a(3), note_a(4), note_a(1), note_a(2), note_a(3)],
    [0, 0, 0, 0, 0, 0],
    [note_ax(2), note_ax(3), note_ax(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_a(2), note_a(3), note_a(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_cx(3), note_cx(4), note_cx(5), note_a(1), note_a(2), note_a(3)],
    [0, 0, 0, 0, 0, 0],
    [note_ax(2), note_ax(3), note_ax(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_a(2), note_a(3), note_a(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_a(2), note_a(3), note_a(4), note_f(1), note_f(2), note_f(3)],
    [0, 0, 0, 0, 0, 0],
    [note_g(2), note_g(3), note_g(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_f(2), note_f(3), note_f(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_f(2), note_f(3), note_f(4), note_d(1), note_d(2), note_d(3)],
    [0, 0, 0, 0, 0, 0],
    [note_e(2), note_e(3), note_e(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_d(2), note_d(3), note_d(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_e(2), note_e(3), note_e(4), note_e(1), note_e(2), note_e(3)],
    [0, 0, 0, 0, 0, 0],
    [note_e(2), note_e(3), note_e(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_e(2), note_e(3), note_e(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_e(2), note_e(3), note_e(4), note_ax(1), note_ax(2), note_ax(3)],
    [0, 0, 0, 0, 0, 0],
    [note_f(2), note_f(3), note_f(4), 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [note_e(2), note_e(3), note_e(4), note_f(1), note_f(2), note_f(3)],
    [0, 0, 0, 0, 0, 0],
    [note_d(2), note_d(3), note_d(4), note_d(1), note_d(2), note_d(3)],
    [0, 0, 0, 0, 0, 0],
    [note_f(2), note_f(3), note_f(4), note_a(1), note_a(2), note_a(3)],
    [0, 0, 0, 0, 0, 0],
    [note_a(2), note_a(3), note_a(4), note_f(1), note_f(2), note_f(3)],
    [0, 0, 0, 0, 0, 0],
    [note_d(3), note_d(4), note_d(5), note_d(1), note_d(2), note_d(3)],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
];

/// TMS3615 / TMS3617 13 single notes across 6 harmonic footages
/// (`16', 8', 5 1/3', 4', 2 2/3', 2'`).
const TUNE4: &[[i32; 6]] = &[
    [note_b(0), note_b(1), note_dx(2), note_b(2), note_dx(3), note_b(3)],
    [note_c(1), note_c(2), note_e(2), note_c(3), note_e(3), note_c(4)],
    [note_cx(1), note_cx(2), note_f(2), note_cx(3), note_f(3), note_cx(4)],
    [note_d(1), note_d(2), note_fx(2), note_d(3), note_fx(3), note_d(4)],
    [note_dx(1), note_dx(2), note_g(2), note_dx(3), note_g(3), note_dx(4)],
    [note_e(1), note_e(2), note_gx(2), note_e(3), note_gx(3), note_e(4)],
    [note_f(1), note_f(2), note_a(2), note_f(3), note_a(3), note_f(4)],
    [note_fx(1), note_fx(2), note_ax(2), note_fx(3), note_ax(3), note_fx(4)],
    [note_g(1), note_g(2), note_b(2), note_g(3), note_b(3), note_g(4)],
    [note_gx(1), note_gx(2), note_c(3), note_gx(3), note_c(4), note_gx(4)],
    [note_a(1), note_a(2), note_cx(3), note_a(3), note_cx(4), note_a(4)],
    [note_ax(1), note_ax(2), note_d(3), note_ax(3), note_d(4), note_ax(4)],
    [note_b(1), note_b(2), note_dx(3), note_b(3), note_dx(4), note_b(4)],
];

#[inline]
fn tune_note(tune_num: i32, ofs: usize, voice: usize) -> i32 {
    match tune_num {
        1 => TUNE1_HEAD.get(ofs).map_or(0, |r| r[voice]),
        2 => TUNE2_HEAD.get(ofs).map_or(0, |r| r[voice]),
        3 => TUNE3.get(ofs).map_or(0, |r| r[voice]),
        4 => TUNE4.get(ofs).map_or(0, |r| r[voice]),
        _ => 0,
    }
}

/// MM6221AA / TMS3615 multi-harmonic sound generator (`devices/sound/tms36xx.cpp`).
#[derive(Clone, Debug)]
pub struct Tms36xx {
    samplerate: i32,
    basefreq: i32,
    octave: i32,
    speed: i32,
    tune_counter: i32,
    note_counter: i32,
    voices: i32,
    shift: usize,
    vol: [i32; 12],
    vol_counter: [i32; 12],
    decay: [i32; 12],
    counter: [i32; 12],
    frequency: [i32; 12],
    output: u32,
    enable: u32,
    tune_num: i32,
    tune_ofs: i32,
    tune_max: i32,
}

impl Tms36xx {
    /// Creates a new `Tms36xx` configured with clock frequency, 6 harmonic decay times
    /// (in seconds, `0.0` disables that harmonic), and optional MM6221AA tune speed.
    #[must_use]
    pub fn new(clock_hz: i32, decay_times: [f64; 6], tune_speed: f64) -> Self {
        let samplerate = clock_hz * 64;
        let speed =
            if tune_speed > 0.0 { (f64::from(TMS36XX_VMAX) / tune_speed) as i32 } else { 0 };
        let mut decay = [0i32; 12];
        let mut enable_mask = 0u32;
        for (j, &dt) in decay_times.iter().enumerate() {
            if dt > 0.0 {
                let d = (f64::from(TMS36XX_VMAX) / dt) as i32;
                decay[j] = d;
                decay[j + 6] = d;
                enable_mask |= 0x41u32 << j;
            }
        }
        let enable = (enable_mask & 0x3F) | ((enable_mask & 0x3F) << 6);
        let mut voices = 0i32;
        for i in 0..6 {
            if (enable & (1 << i)) != 0 {
                voices += 2;
            }
        }
        Self {
            samplerate,
            basefreq: clock_hz,
            octave: 0,
            speed,
            tune_counter: 0,
            note_counter: 0,
            voices,
            shift: 0,
            vol: [0; 12],
            vol_counter: [0; 12],
            decay,
            counter: [0; 12],
            frequency: [0; 12],
            output: 0,
            enable,
            tune_num: 0,
            tune_ofs: 0,
            tune_max: 0,
        }
    }

    /// Native sample rate (`clock * 64`) in Hz.
    #[inline]
    #[must_use]
    pub const fn sample_rate(&self) -> u32 {
        self.samplerate as u32
    }

    /// Selects a fixed melody (`0` = off, `1..=3` = tune 1..3) on MM6221AA.
    pub fn mm6221aa_tune_w(&mut self, tune: u8) {
        let t = i32::from(tune & 3);
        if t == self.tune_num {
            return;
        }
        self.tune_num = t;
        self.tune_ofs = 0;
        self.tune_max = 96;
    }

    /// Triggers a single note (`0..=12`, ignored for `> 12`) at `octave` (`0..=3`) on TMS3615.
    pub fn tms36xx_note_w(&mut self, octave: u8, note: u8) {
        let oct = i32::from(octave & 3);
        let n = i32::from(note & 15);
        if n > 12 {
            return;
        }
        self.tune_counter = 0;
        self.note_counter = 0;
        self.vol_counter = [0; 12];
        self.counter = [0; 12];
        self.octave = oct;
        self.tune_num = 4;
        self.tune_ofs = n;
        self.tune_max = n + 1;
    }

    /// Generates one native-rate (`clock * 64`) mono sample.
    #[inline]
    pub fn step_sample(&mut self) -> i16 {
        if !(1..=4).contains(&self.tune_num) || self.voices == 0 {
            return 0;
        }
        let sr = self.samplerate;

        for v in 0..12 {
            if self.vol[v] > TMS36XX_VMIN {
                self.vol_counter[v] -= self.decay[v];
                while self.vol_counter[v] <= 0 {
                    self.vol_counter[v] += sr;
                    let prev = self.vol[v];
                    self.vol[v] -= 1;
                    if prev <= TMS36XX_VMIN {
                        self.frequency[v] = 0;
                        self.vol[v] = TMS36XX_VMIN;
                        break;
                    }
                }
            }
        }

        self.tune_counter -= self.speed;
        if self.tune_counter <= 0 {
            let n = (-self.tune_counter / sr) + 1;
            self.tune_counter += n * sr;
            self.note_counter -= n;
            if self.note_counter <= 0 {
                self.note_counter += TMS36XX_VMAX;
                if self.tune_ofs < self.tune_max {
                    self.shift ^= 6;
                    let ofs = self.tune_ofs as usize;
                    let scale = self.basefreq << self.octave;
                    for voice in 0..6 {
                        let raw = tune_note(self.tune_num, ofs, voice);
                        if raw != 0 {
                            self.frequency[self.shift + voice] =
                                ((i64::from(raw) * i64::from(scale)) / (FSCALE as i64)) as i32;
                            self.vol[self.shift + voice] = TMS36XX_VMAX;
                        }
                    }
                    self.tune_ofs += 1;
                }
            }
        }

        let mut sum = 0i32;
        for v in 0..12 {
            let bit = 1u32 << v;
            if (self.enable & bit) != 0 && self.frequency[v] != 0 {
                self.counter[v] -= self.frequency[v];
                while self.counter[v] <= 0 {
                    self.counter[v] += sr;
                    self.output ^= bit;
                }
                if (self.output & self.enable & bit) != 0 {
                    sum += self.vol[v];
                }
            }
        }

        (sum / self.voices).clamp(-32_768, 32_767) as i16
    }
}

impl Stateful for Tms36xx {
    fn state(&mut self, io: &mut StateIo) {
        self.samplerate.state(io);
        self.basefreq.state(io);
        self.octave.state(io);
        self.speed.state(io);
        self.tune_counter.state(io);
        self.note_counter.state(io);
        self.voices.state(io);
        let mut sh = self.shift as u8;
        sh.state(io);
        if io.loading() {
            self.shift = usize::from(sh % 12);
        }
        self.vol.state(io);
        self.vol_counter.state(io);
        self.decay.state(io);
        self.counter.state(io);
        self.frequency.state(io);
        self.output.state(io);
        self.enable.state(io);
        self.tune_num.state(io);
        self.tune_ofs.state(io);
        self.tune_max.state(io);
    }
}

// ============================================================================
// Phoenix Discrete Sound Netlist (`phoenix_a.cpp`, 120 kHz native simulation)
// ============================================================================

const DISCRETE_SR: u32 = 120_000;
const DISCRETE_DT: f64 = 1.0 / (DISCRETE_SR as f64);
const DEFAULT_TTL_V_LOGIC_1: f64 = 3.4;

#[inline]
fn rc_charge_exp(rc: f64) -> f64 {
    1.0 - (-DISCRETE_DT / rc).exp()
}

#[inline]
fn rc_charge_exp_dt(rc: f64, dt: f64) -> f64 {
    1.0 - (-dt / rc).exp()
}

#[inline]
fn res_2_parallel(r1: f64, r2: f64) -> f64 {
    (r1 * r2) / (r1 + r2)
}

/// `DISCRETE_555_ASTABLE` / `DISCRETE_555_ASTABLE_CV` (`disc_dev.hxx`).
#[derive(Clone, Debug)]
struct Ne555Astable {
    flip_flop: bool,
    cap_voltage: f64,
    v_charge: f64,
    v_out_high: f64,
    threshold: f64,
    trigger: f64,
    t_rc_charge: f64,
    t_rc_discharge: f64,
    exp_charge: f64,
    exp_discharge: f64,
    last_c: f64,
    last_out: f64,
}

impl Ne555Astable {
    fn new(v_pos: f64, v_out_high: f64, r1: f64, r2: f64, c: f64) -> Self {
        let t_rc_charge = (r1 + r2) * c;
        let t_rc_discharge = r2 * c;
        Self {
            flip_flop: true,
            cap_voltage: 0.0,
            v_charge: v_pos,
            v_out_high,
            threshold: v_pos * 2.0 / 3.0,
            trigger: v_pos / 3.0,
            t_rc_charge,
            t_rc_discharge,
            exp_charge: rc_charge_exp(t_rc_charge),
            exp_discharge: rc_charge_exp(t_rc_discharge),
            last_c: c,
            last_out: 0.0,
        }
    }

    fn update_c(&mut self, r1: f64, r2: f64, c: f64) {
        if (c - self.last_c).abs() > 1e-15 {
            self.last_c = c;
            self.t_rc_charge = (r1 + r2) * c;
            self.t_rc_discharge = r2 * c;
            self.exp_charge = rc_charge_exp(self.t_rc_charge);
            self.exp_discharge = rc_charge_exp(self.t_rc_discharge);
        }
    }

    /// Steps the 555 and returns `(count_f, x_time_ratio, energy_voltage)`.
    fn step_internal(&mut self, ctrlv: Option<f64>) -> (i32, f64) {
        let mut count_f = 0i32;
        let mut x_time = 0.0f64;
        let mut v_cap = self.cap_voltage;
        let mut flip_flop = self.flip_flop;

        let (threshold, trigger) = if let Some(cv) = ctrlv {
            if cv < 0.25 {
                return (-1, 0.0);
            }
            let thr = cv;
            let trg = cv * 0.5;
            if v_cap >= thr {
                flip_flop = false;
                count_f += 1;
            } else if v_cap <= trg {
                flip_flop = true;
            }
            (thr, trg)
        } else {
            (self.threshold, self.trigger)
        };

        let mut dt = DISCRETE_DT;
        let mut update_exp = false;
        for _ in 0..32 {
            if dt <= 1e-15 {
                break;
            }
            let v_cap_next;
            if flip_flop {
                let exp = if update_exp {
                    rc_charge_exp_dt(self.t_rc_charge, dt)
                } else {
                    self.exp_charge
                };
                let next = v_cap + (self.v_charge - v_cap) * exp;
                let prev_dt = dt;
                dt = 0.0;
                if next >= threshold && self.v_charge > v_cap {
                    let denom = (self.v_charge - v_cap).max(1e-12);
                    let ratio = ((next - threshold) / denom).clamp(0.0, 1.0 - 1e-12);
                    dt = (self.t_rc_charge * (1.0 / (1.0 - ratio)).ln()).clamp(0.0, prev_dt);
                    x_time = dt;
                    v_cap_next = threshold;
                    flip_flop = false;
                    count_f += 1;
                    update_exp = true;
                } else {
                    v_cap_next = next;
                }
            } else {
                let exp = if update_exp {
                    rc_charge_exp_dt(self.t_rc_discharge, dt)
                } else {
                    self.exp_discharge
                };
                let next = v_cap - v_cap * exp;
                let prev_dt = dt;
                dt = 0.0;
                if next <= trigger {
                    if next < trigger && v_cap > 1e-12 {
                        let ratio = ((trigger - next) / v_cap).clamp(0.0, 1.0 - 1e-12);
                        dt = (self.t_rc_discharge * (1.0 / (1.0 - ratio)).ln()).clamp(0.0, prev_dt);
                    }
                    x_time = dt;
                    v_cap_next = trigger;
                    flip_flop = true;
                    update_exp = true;
                } else {
                    v_cap_next = next;
                }
            }
            v_cap = v_cap_next;
        }

        self.cap_voltage = v_cap;
        self.flip_flop = flip_flop;
        (count_f, x_time / DISCRETE_DT)
    }

    /// Steps in `DISC_555_OUT_COUNT_F_X` mode with CV input.
    #[inline]
    fn step_count_f_x(&mut self, ctrlv: f64) -> f64 {
        let (count_f, x_time) = self.step_internal(Some(ctrlv));
        if count_f < 0 {
            return self.last_out;
        }
        let out = if count_f > 0 { f64::from(count_f) + x_time } else { 0.0 };
        self.last_out = out;
        out
    }

    /// Steps in `DISC_555_OUT_ENERGY` mode (no CV input).
    #[inline]
    fn step_energy(&mut self) -> f64 {
        let (_, mut x_time) = self.step_internal(None);
        if x_time == 0.0 {
            x_time = 1.0;
        }
        let out = self.v_out_high * if self.flip_flop { x_time } else { 1.0 - x_time };
        self.last_out = out;
        out
    }
}

impl Stateful for Ne555Astable {
    fn state(&mut self, io: &mut StateIo) {
        self.flip_flop.state(io);
        self.cap_voltage.state(io);
        self.t_rc_charge.state(io);
        self.t_rc_discharge.state(io);
        self.exp_charge.state(io);
        self.exp_discharge.state(io);
        self.last_c.state(io);
        self.last_out.state(io);
    }
}

/// `DISCRETE_NOTE` (`disc_wav.hxx`, `DISC_CLK_BY_COUNT | DISC_OUT_IS_ENERGY`, `max1=15, max2=1`).
#[derive(Clone, Debug, Default)]
struct DiscreteNote {
    count1: u8,
    count2: u8,
}

impl DiscreteNote {
    #[inline]
    fn step(&mut self, clk_f_x: f64, data: u8) -> f64 {
        let inc = clk_f_x as i32;
        let x_time = clk_f_x - f64::from(inc);
        let last_count2 = self.count2;
        if data != 0x0F {
            for _ in 0..inc {
                self.count1 = self.count1.wrapping_add(1);
                if self.count1 > 0x0F {
                    self.count1 = data;
                    self.count2 ^= 1;
                }
            }
        }
        if self.count2 != last_count2 {
            let xt = if x_time == 0.0 { 1.0 } else { x_time };
            if self.count2 > last_count2 { xt } else { 1.0 - xt }
        } else {
            f64::from(self.count2)
        }
    }
}

impl Stateful for DiscreteNote {
    fn state(&mut self, io: &mut StateIo) {
        self.count1.state(io);
        self.count2.state(io);
    }
}

/// Authentic `phoenix_discrete` analog netlist (`phoenix_a.cpp` lines 251-495)
/// simulated at native 120 kHz and box-decimated to the host sample rate.
#[derive(Clone, Debug)]
struct PhoenixDiscreteNetlist {
    // Inputs
    eff1_data: u8,
    eff1_freq: bool,
    eff1_filt: bool,
    eff2_data: u8,
    eff2_freq: u8,

    // Effect 1 state
    rcdisc4_vc1: f64,
    rcdisc4_v: [f64; 2],
    rcdisc4_exp: [f64; 2],
    rcdisc4_max: f64,
    eff1_555: Ne555Astable,
    eff1_note: DiscreteNote,
    eff1_rc_vout: f64,
    eff1_rc_exp: f64,

    // Effect 2 state
    eff2_555_ic44: Ne555Astable,
    eff2_555_ic51: Ne555Astable,
    eff2_rc_vout: f64,
    eff2_rc_exp: f64,
    eff2_555_ic50: Ne555Astable,
    eff2_note: DiscreteNote,

    // Final resistor mixer (`phoenix_mixer`) AC-coupling caps
    mix_vcap: [f64; 2],
    mix_exp_rc: [f64; 2],
    mix_r_total: f64,
    mix_vcap_amp: f64,
    mix_exp_amp: f64,

    // Exact rational resampler accumulator (120 kHz -> output sample rate)
    decim_accum: u32,
}

impl PhoenixDiscreteNetlist {
    fn new() -> Self {
        // NODE_20: DISCRETE_RCDISC4(type 1, R1=470, R2=100k, R3=33k, C1=6.8uF, vP=12V)
        let r1 = 470.0;
        let r2 = 100_000.0;
        let r3 = 33_000.0;
        let c1 = 6.8e-6;
        let vp = 12.0;
        let v_diode = vp - 0.5;
        let r_par = res_2_parallel(r1, r3);
        let v1 = (v_diode / (r2 + r_par)) * r_par + 0.5;
        let exp1 = rc_charge_exp(res_2_parallel(r2, r_par) * c1);
        let v0 = (v_diode / (r2 + r3)) * r3 + 0.5;
        let exp0 = rc_charge_exp(res_2_parallel(r2, r3) * c1);

        // NODE_25: DISCRETE_RCFILTER(R19||R20, C5=0.047uF)
        let eff1_rc_r = res_2_parallel(10_000.0, 100_000.0);
        let eff1_rc_exp = rc_charge_exp(eff1_rc_r * 0.047e-6);

        // NODE_37: DISCRETE_RCFILTER(R_eq, C22=100uF)
        let r_int = 1.0 / (1.0 / 10_000.0 + 1.0 / 5_000.0 + 1.0 / 10_000.0);
        let eff2_rc_r = 1.0 / (1.0 / 5_100.0 + 1.0 / (5_100.0 + r_int));
        let eff2_rc_exp = rc_charge_exp(eff2_rc_r * 100.0e-6);

        // phoenix_mixer: R=[57k, 30k, 20k, 20k], C=[10uF, 10uF, 0.1uF, 10uF], rF=10k, cAmp=10uF
        let rf = 10_000.0;
        let mix_r_total =
            1.0 / (1.0 / 57_000.0 + 1.0 / 30_000.0 + 1.0 / 20_000.0 + 1.0 / 20_000.0 + 1.0 / rf);
        let mix_exp_rc = [
            rc_charge_exp(res_2_parallel(57_000.0, rf) * 10.0e-6),
            rc_charge_exp(res_2_parallel(30_000.0, rf) * 10.0e-6),
        ];
        let mix_exp_amp = rc_charge_exp(100_000.0 * 10.0e-6);

        let mut net = Self {
            eff1_data: 0,
            eff1_freq: false,
            eff1_filt: false,
            eff2_data: 0,
            eff2_freq: 0,
            rcdisc4_vc1: 0.0,
            rcdisc4_v: [v0, v1],
            rcdisc4_exp: [exp0, exp1],
            rcdisc4_max: vp - 1.5,
            eff1_555: Ne555Astable::new(5.0, 3.8, 47_000.0, 47_000.0, 0.001e-6),
            eff1_note: DiscreteNote::default(),
            eff1_rc_vout: 0.0,
            eff1_rc_exp,
            eff2_555_ic44: Ne555Astable::new(5.0, 4.0, 47_000.0, 100_000.0, 0.01e-6),
            eff2_555_ic51: Ne555Astable::new(5.0, 4.0, 510_000.0, 510_000.0, 1.0e-6),
            eff2_rc_vout: 0.0,
            eff2_rc_exp,
            eff2_555_ic50: Ne555Astable::new(5.0, 3.8, 20_000.0, 20_000.0, 0.001e-6),
            eff2_note: DiscreteNote::default(),
            mix_vcap: [0.0; 2],
            mix_exp_rc,
            mix_r_total,
            mix_vcap_amp: 0.0,
            mix_exp_amp,
            decim_accum: 0,
        };
        // Initial reset step matching MAME `DISCRETE_RESET(dsd_555_astbl)`.
        let _ = net.eff2_555_ic44.step_energy();
        let _ = net.eff2_555_ic51.step_energy();
        net
    }

    #[inline]
    fn step_120k(&mut self) -> f64 {
        // ---- Effect 1 ----
        let idx = usize::from(self.eff1_freq);
        self.rcdisc4_vc1 += (self.rcdisc4_v[idx] - self.rcdisc4_vc1) * self.rcdisc4_exp[idx];
        let node20 = self.rcdisc4_vc1.clamp(0.0, self.rcdisc4_max);
        let node21 = self.eff1_555.step_count_f_x(node20);
        let node22 = self.eff1_note.step(node21, self.eff1_data);
        let node23 = if self.eff1_filt {
            DEFAULT_TTL_V_LOGIC_1 * (100_000.0 / 110_000.0)
        } else {
            DEFAULT_TTL_V_LOGIC_1
        };
        let node24 = node22 * node23;
        self.eff1_rc_vout += (node24 - self.eff1_rc_vout) * self.eff1_rc_exp;
        let eff1_snd = if self.eff1_filt { self.eff1_rc_vout } else { node24 };

        // ---- Effect 2 ----
        let mut cap_ic44 = 0.01e-6;
        if (self.eff2_freq & 1) != 0 {
            cap_ic44 += 0.47e-6;
        }
        if (self.eff2_freq & 2) != 0 {
            cap_ic44 += 1.0e-6;
        }
        self.eff2_555_ic44.update_c(47_000.0, 100_000.0, cap_ic44);
        let node32 = if (self.eff2_freq & 2) != 0 {
            DEFAULT_TTL_V_LOGIC_1 * 0.5
        } else {
            DEFAULT_TTL_V_LOGIC_1
        };
        let node33 = self.eff2_555_ic44.step_energy();
        let node34 = self.eff2_555_ic51.step_energy();

        // phoenix_effect2_mixer1: R=[10k, 10.2k, 5k], rF=10k
        const MIX1_R_TOTAL: f64 =
            1.0 / (1.0 / 10_000.0 + 1.0 / 10_200.0 + 1.0 / 5_000.0 + 1.0 / 10_000.0);
        let node35 = (node33 / 10_000.0 + node34 / 10_200.0 + 5.0 / 5_000.0) * MIX1_R_TOTAL;

        // phoenix_effect2_mixer2: R=[5.1k, 5.1k], rF=0 -> average
        let node36 = 0.5 * (node34 + node35);

        // NODE_37: RCFILTER(NODE_36, R_eq, C22=100uF)
        self.eff2_rc_vout += (node36 - self.eff2_rc_vout) * self.eff2_rc_exp;
        let node37 = self.eff2_rc_vout;

        // phoenix_effect2_mixer3: R=[10k, 5.1k, 5k], rF=10k
        const MIX3_R_TOTAL: f64 =
            1.0 / (1.0 / 10_000.0 + 1.0 / 5_100.0 + 1.0 / 5_000.0 + 1.0 / 10_000.0);
        let node38 = (node33 / 10_000.0 + node37 / 5_100.0 + 5.0 / 5_000.0) * MIX3_R_TOTAL;

        let node39 = self.eff2_555_ic50.step_count_f_x(node38);
        let node40 = self.eff2_note.step(node39, self.eff2_data);
        let eff2_snd = node40 * node32;

        // ---- Final Resistor Mixer (`phoenix_mixer`) ----
        self.mix_vcap[0] += (eff1_snd - self.mix_vcap[0]) * self.mix_exp_rc[0];
        let v_hp0 = eff1_snd - self.mix_vcap[0];
        self.mix_vcap[1] += (eff2_snd - self.mix_vcap[1]) * self.mix_exp_rc[1];
        let v_hp1 = eff2_snd - self.mix_vcap[1];

        let mut v = (v_hp0 / 57_000.0 + v_hp1 / 30_000.0) * self.mix_r_total;
        self.mix_vcap_amp += (v - self.mix_vcap_amp) * self.mix_exp_amp;
        v -= self.mix_vcap_amp;

        v * 40_000.0
    }

    /// Steps enough 120 kHz ticks to produce one box-averaged output sample at `out_sr` Hz.
    #[inline]
    fn step_decimated(&mut self, out_sr: u32) -> i16 {
        self.decim_accum += DISCRETE_SR;
        let mut sum = 0.0f64;
        let mut count = 0u32;
        while self.decim_accum >= out_sr {
            self.decim_accum -= out_sr;
            sum += self.step_120k();
            count += 1;
        }
        let avg = if count > 0 { sum / f64::from(count) } else { 0.0 };
        avg.clamp(-32_768.0, 32_767.0) as i16
    }
}

impl Stateful for PhoenixDiscreteNetlist {
    fn state(&mut self, io: &mut StateIo) {
        self.eff1_data.state(io);
        self.eff1_freq.state(io);
        self.eff1_filt.state(io);
        self.eff2_data.state(io);
        self.eff2_freq.state(io);
        self.rcdisc4_vc1.state(io);
        self.eff1_555.state(io);
        self.eff1_note.state(io);
        self.eff1_rc_vout.state(io);
        self.eff2_555_ic44.state(io);
        self.eff2_555_ic51.state(io);
        self.eff2_rc_vout.state(io);
        self.eff2_555_ic50.state(io);
        self.eff2_note.state(io);
        self.mix_vcap.state(io);
        self.mix_vcap_amp.state(io);
        self.decim_accum.state(io);
    }
}

// ============================================================================
// Phoenix Complete Sound Subsystem (`phoenix_a.cpp` + `tms36xx.cpp`)
// ============================================================================

/// Complete Amstar Phoenix audio subsystem:
/// - `PHOENIX_SOUND` 18-bit polynomial noise + C24/C25 RC envelopes (gain 0.4)
/// - `phoenix_discrete` 120 kHz Effect 1 + Effect 2 analog circuit (gain 0.6)
/// - `MM6221AA` (`TMS36XX`) melody IC at 372 Hz clock / 23,808 Hz native rate (gain 0.5)
#[derive(Clone, Debug)]
pub struct PhoenixSound {
    latch_a: u8,
    c24_counter: i32,
    c24_level: i32,
    c25_counter: i32,
    c25_level: i32,
    noise_counter: i32,
    polyoffs: u32,
    polybit: u8,
    lowpass_counter: i32,
    lowpass_polybit: u8,
    discrete: PhoenixDiscreteNetlist,
    tms: Tms36xx,
}

impl PhoenixSound {
    /// Creates a new Phoenix sound subsystem initialized to power-on state.
    #[must_use]
    pub fn new() -> Self {
        let _ = poly18_table();
        Self {
            latch_a: 0,
            c24_counter: 0,
            c24_level: 0,
            c25_counter: 0,
            c25_level: 0,
            noise_counter: 0,
            polyoffs: 0,
            polybit: 0,
            lowpass_counter: 0,
            lowpass_polybit: 0,
            discrete: PhoenixDiscreteNetlist::new(),
            tms: Tms36xx::new(372, [0.50, 0.0, 0.0, 1.05, 0.0, 0.0], 0.21),
        }
    }

    /// Writes Phoenix sound control latch A (`0x6000..=0x63FF`).
    pub fn control_a_w(&mut self, data: u8) {
        self.discrete.eff2_data = data & 0x0F;
        self.discrete.eff2_freq = (data & 0x30) >> 4;
        self.latch_a = data;
    }

    /// Writes Phoenix sound control latch B (`0x6800..=0x6BFF`).
    pub fn control_b_w(&mut self, data: u8) {
        self.discrete.eff1_data = data & 0x0F;
        self.discrete.eff1_freq = (data & 0x10) != 0;
        self.discrete.eff1_filt = (data & 0x20) != 0;
        self.tms.mm6221aa_tune_w(data >> 6);
    }

    /// Native sample rate of the MM6221AA melody stream (`23_808 Hz`).
    #[inline]
    #[must_use]
    pub const fn tms_sample_rate(&self) -> u32 {
        self.tms.sample_rate()
    }

    /// Steps one native-rate MM6221AA sample.
    #[inline]
    pub fn step_tms_sample(&mut self) -> i16 {
        self.tms.step_sample()
    }

    #[inline]
    fn update_c24(&mut self, samplerate: i32) -> i32 {
        // C24 = 6.8uF, R49 = 1k, R51 = 330, R52 = 20k (`phoenix_a.cpp`).
        const C24: f64 = 6.8e-6;
        const R52_C24: f64 = 20_000.0 * C24;
        const R51_49_C24: f64 = 1_330.0 * C24;

        if (self.latch_a & 0x40) != 0 {
            if self.c24_level > VMIN {
                self.c24_counter -= (f64::from(self.c24_level - VMIN) / R52_C24) as i32;
                if self.c24_counter <= 0 {
                    let n = -self.c24_counter / samplerate + 1;
                    self.c24_counter += n * samplerate;
                    self.c24_level = (self.c24_level - n).max(VMIN);
                }
            }
        } else if self.c24_level < VMAX {
            self.c24_counter -= (f64::from(VMAX - self.c24_level) / R51_49_C24) as i32;
            if self.c24_counter <= 0 {
                let n = -self.c24_counter / samplerate + 1;
                self.c24_counter += n * samplerate;
                self.c24_level = (self.c24_level + n).min(VMAX);
            }
        }
        // Output voltage is inverted (`VMAX - level`): silent when idle (bit 6 = 0, cap charged).
        VMAX - self.c24_level
    }

    #[inline]
    fn update_c25(&mut self, samplerate: i32) -> i32 {
        // C25 = 6.8uF, R50 = 1k, R53 = 330, R54 = 47k (`phoenix_a.cpp`).
        const C25: f64 = 6.8e-6;
        const R50_53_C25: f64 = 1_330.0 * C25;
        const R54_C25: f64 = 47_000.0 * C25;

        if (self.latch_a & 0x80) != 0 {
            if self.c25_level < VMAX {
                self.c25_counter -= (f64::from(VMAX - self.c25_level) / R50_53_C25) as i32;
                if self.c25_counter <= 0 {
                    let n = -self.c25_counter / samplerate + 1;
                    self.c25_counter += n * samplerate;
                    self.c25_level = (self.c25_level + n).min(VMAX);
                }
            }
        } else if self.c25_level > VMIN {
            self.c25_counter -= (f64::from(self.c25_level - VMIN) / R54_C25) as i32;
            if self.c25_counter <= 0 {
                let n = -self.c25_counter / samplerate + 1;
                self.c25_counter += n * samplerate;
                self.c25_level = (self.c25_level - n).max(VMIN);
            }
        }
        self.c25_level
    }

    #[inline]
    fn step_noise_sample(&mut self, samplerate: i32) -> i16 {
        let vc24 = self.update_c24(samplerate);
        let vc25 = self.update_c25(samplerate);
        let level = if vc24 < vc25 { vc24 + (vc25 - vc24) / 2 } else { vc25 + (vc24 - vc25) / 2 };
        let frequency = 588 + (6325 * level) / 32_768;

        self.noise_counter -= frequency;
        if self.noise_counter <= 0 {
            let n = (-self.noise_counter / samplerate) + 1;
            self.noise_counter += n * samplerate;
            self.polyoffs = self.polyoffs.wrapping_add(n as u32) & 0x3_FFFF;
            let poly = poly18_table();
            self.polybit =
                ((poly[(self.polyoffs >> 5) as usize] >> (self.polyoffs & 31)) & 1) as u8;
        }

        let mut sum = 0i32;
        if self.polybit == 0 {
            sum += vc24;
        }

        self.lowpass_counter -= 400;
        if self.lowpass_counter <= 0 {
            self.lowpass_counter += samplerate;
            self.lowpass_polybit = self.polybit;
        }
        if self.lowpass_polybit == 0 {
            sum += vc25;
        }

        (sum / 2).clamp(-32_768, 32_767) as i16
    }

    /// Generates one `(noise_sample, discrete_sample)` pair at `out_sr` Hz.
    #[inline]
    pub fn step_analog_samples(&mut self, out_sr: u32) -> (i16, i16) {
        let noise = self.step_noise_sample(out_sr as i32);
        let disc = self.discrete.step_decimated(out_sr);
        (noise, disc)
    }
}

impl Default for PhoenixSound {
    fn default() -> Self {
        Self::new()
    }
}

impl Stateful for PhoenixSound {
    fn state(&mut self, io: &mut StateIo) {
        self.latch_a.state(io);
        self.c24_counter.state(io);
        self.c24_level.state(io);
        self.c25_counter.state(io);
        self.c25_level.state(io);
        self.noise_counter.state(io);
        self.polyoffs.state(io);
        self.polybit.state(io);
        self.lowpass_counter.state(io);
        self.lowpass_polybit.state(io);
        self.discrete.state(io);
        self.tms.state(io);
    }
}

// ============================================================================
// Pleiads / Naughty Boy / Pop Flamer Custom Sound (`phoenix/pleiads.cpp`)
// ============================================================================

const PC4_MIN: i32 = (VMAX * 7) / 50;
const TONE1_CLOCK: i32 = 8_000;

/// Hardware variant selecting RC component values and TMS3615 tuning for `pleiads.cpp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PleiadsAudioVariant {
    /// Tehkan Pleiads (`pleiads_sound_device`, TMS3615 247 Hz).
    Pleiads,
    /// Jaleco Naughty Boy (`naughtyb_sound_device`, TMS3615 350 Hz).
    NaughtyBoy,
    /// Jaleco Pop Flamer (`popflame_sound_device`, TMS3615 350 Hz).
    PopFlamer,
}

#[derive(Clone, Debug, Default)]
struct PlToneState {
    counter: i32,
    output: u8,
    max_freq: i32,
}

impl Stateful for PlToneState {
    fn state(&mut self, io: &mut StateIo) {
        self.counter.state(io);
        self.output.state(io);
        self.max_freq.state(io);
    }
}

#[derive(Clone, Debug, Default)]
struct PlCapState {
    counter: i32,
    level: i32,
    charge_time: f64,
    discharge_time: f64,
}

impl Stateful for PlCapState {
    fn state(&mut self, io: &mut StateIo) {
        self.counter.state(io);
        self.level.state(io);
        self.charge_time.state(io);
        self.discharge_time.state(io);
    }
}

/// Complete Pleiads / Naughty Boy / Pop Flamer sound subsystem (`pleiads.cpp` + `tms36xx.cpp`).
#[derive(Clone, Debug)]
pub struct PleiadsSound {
    latch_a: u8,
    latch_b: u8,
    latch_c: u8,
    polybit: u8,
    tone1: PlToneState,
    tone2: PlToneState,
    tone3: PlToneState,
    tone4: PlToneState,
    pa5: PlCapState,
    pa6: PlCapState,
    pb4: PlCapState,
    pc4: PlCapState,
    pc5: PlCapState,
    noise_counter: i32,
    noise_polyoffs: u32,
    noise_freq: i32,
    pa5_resistor: i32,
    pc5_resistor: i32,
    polybit_resistor: i32,
    opamp_resistor: i32,
    // AC-coupling DC blocker removing `tone1` idle rail bias (`+/-VMAX` when stopped).
    dc_prev_in: f64,
    dc_prev_out: f64,
    tms: Tms36xx,
    custom_gain_q8: i32,
    tms_gain_q8: i32,
}

impl PleiadsSound {
    /// Creates a new `PleiadsSound` configured for `variant`.
    #[must_use]
    pub fn new(variant: PleiadsAudioVariant) -> Self {
        let _ = poly18_table();
        let (
            pa5_t,
            pa6_t,
            pb4_t,
            pc4_t,
            pc5_t,
            pa5_r,
            pc5_r,
            t2_f,
            t3_f,
            t4_f,
            poly_r,
            opamp_r,
            noise_f,
            tms,
            custom_gain_q8,
            tms_gain_q8,
        ) = match variant {
            PleiadsAudioVariant::Pleiads => (
                (3.3, 2.2),
                (0.000726, 0.022),
                (0.1, 0.1),
                (0.066, 0.022),
                (0.0033, 0.1),
                33,
                47,
                351,
                582,
                1315,
                47,
                20,
                1412,
                Tms36xx::new(247, [0.33, 0.33, 0.0, 0.33, 0.0, 0.33], 0.0),
                102, // 0.40
                192, // 0.75
            ),
            PleiadsAudioVariant::NaughtyBoy => (
                (3.3, 2.2),
                (0.000726, 0.022),
                (0.1, 0.1),
                (0.05 * 10.0, 0.02 * 10.0),
                (0.0033, 0.1),
                100,
                78,
                351,
                322,
                1315,
                47,
                20,
                713,
                Tms36xx::new(350, [0.15, 0.20, 0.0, 0.0, 0.0, 0.0], 0.0),
                102, // 0.40
                154, // 0.60
            ),
            PleiadsAudioVariant::PopFlamer => (
                (3.3, 2.2),
                (0.000726, 0.022),
                (0.02, 0.02),
                (0.000242, 0.00022),
                (0.22, 0.1),
                33,
                47,
                1309,
                1108,
                1315,
                20,
                20,
                713,
                Tms36xx::new(350, [0.15, 0.20, 0.0, 0.0, 0.0, 0.0], 0.0),
                256, // 1.00
                154, // 0.60
            ),
        };

        Self {
            latch_a: 0,
            latch_b: 0,
            latch_c: 0,
            polybit: 0,
            tone1: PlToneState::default(),
            tone2: PlToneState { counter: 0, output: 0, max_freq: t2_f },
            tone3: PlToneState { counter: 0, output: 0, max_freq: t3_f },
            tone4: PlToneState { counter: 0, output: 0, max_freq: t4_f },
            pa5: PlCapState { counter: 0, level: 0, charge_time: pa5_t.0, discharge_time: pa5_t.1 },
            pa6: PlCapState { counter: 0, level: 0, charge_time: pa6_t.0, discharge_time: pa6_t.1 },
            pb4: PlCapState { counter: 0, level: 0, charge_time: pb4_t.0, discharge_time: pb4_t.1 },
            pc4: PlCapState {
                counter: 0,
                level: PC4_MIN,
                charge_time: pc4_t.0,
                discharge_time: pc4_t.1,
            },
            pc5: PlCapState { counter: 0, level: 0, charge_time: pc5_t.0, discharge_time: pc5_t.1 },
            noise_counter: 0,
            noise_polyoffs: 0,
            noise_freq: noise_f,
            pa5_resistor: pa5_r,
            pc5_resistor: pc5_r,
            polybit_resistor: poly_r,
            opamp_resistor: opamp_r,
            dc_prev_in: 0.0,
            dc_prev_out: 0.0,
            tms,
            custom_gain_q8,
            tms_gain_q8,
        }
    }

    /// Writes sound control latch A.
    pub fn control_a_w(&mut self, data: u8) {
        self.latch_a = data;
    }

    /// Writes sound control latch B and triggers the TMS3615 note when changed.
    pub fn control_b_w(&mut self, data: u8) {
        if data == self.latch_b {
            return;
        }
        let note = data & 0x0F;
        let mut pitch = (data >> 6) & 3;
        if pitch == 3 {
            pitch = 2;
        }
        self.tms.tms36xx_note_w(pitch, note);
        self.latch_b = data;
    }

    /// Writes sound control latch C (bits 4 and 5 of videoreg).
    pub fn control_c_w(&mut self, data: u8) {
        self.latch_c = data;
    }

    /// Native sample rate of the TMS3615 stream (`clock * 64`).
    #[inline]
    #[must_use]
    pub const fn tms_sample_rate(&self) -> u32 {
        self.tms.sample_rate()
    }

    /// Output mixer gain (`Q8`, `256 = 1.0`) for the custom discrete stream.
    #[inline]
    #[must_use]
    pub const fn custom_gain_q8(&self) -> i32 {
        self.custom_gain_q8
    }

    /// Output mixer gain (`Q8`, `256 = 1.0`) for the TMS3615 stream.
    #[inline]
    #[must_use]
    pub const fn tms_gain_q8(&self) -> i32 {
        self.tms_gain_q8
    }

    /// Generates one native-rate TMS3615 sample.
    #[inline]
    pub fn step_tms_sample(&mut self) -> i16 {
        self.tms.step_sample()
    }

    #[inline]
    fn tone1(&mut self, samplerate: i32) -> i32 {
        if (self.latch_a & 15) != 15 {
            self.tone1.counter -= TONE1_CLOCK;
            while self.tone1.counter <= 0 {
                self.tone1.counter += samplerate;
                self.tone1.max_freq += 1;
                if self.tone1.max_freq == 16 {
                    self.tone1.max_freq = i32::from(self.latch_a & 15);
                    self.tone1.output ^= 1;
                }
            }
        }
        if self.tone1.output != 0 { VMAX } else { -VMAX }
    }

    #[inline]
    fn update_cap(
        cap: &mut PlCapState,
        charging: bool,
        min_level: i32,
        samplerate: i32,
        discharge_override: Option<f64>,
    ) -> i32 {
        if charging {
            if cap.level < VMAX {
                cap.counter -= (f64::from(VMAX - cap.level) / cap.charge_time) as i32;
                if cap.counter <= 0 {
                    let n = (-cap.counter / samplerate) + 1;
                    cap.counter += n * samplerate;
                    cap.level = (cap.level + n).min(VMAX);
                }
            }
        } else if cap.level > min_level {
            let dt = discharge_override.unwrap_or(cap.discharge_time);
            cap.counter -= (f64::from(cap.level - min_level) / dt) as i32;
            if cap.counter <= 0 {
                let n = (-cap.counter / samplerate) + 1;
                cap.counter += n * samplerate;
                cap.level = (cap.level - n).max(min_level);
            }
        }
        cap.level
    }

    #[inline]
    fn tone23(&mut self, samplerate: i32) -> i32 {
        let pb4 =
            Self::update_cap(&mut self.pb4, (self.latch_b & 0x10) != 0, VMIN, samplerate, None);
        let level = VMAX - pb4;
        if (self.latch_b & 0x20) == 0 {
            return 0;
        }
        if level < VMAX {
            self.tone2.counter -= (self.tone2.max_freq * level) / 32_768;
            if self.tone2.counter <= 0 {
                let n = (-self.tone2.counter / samplerate) + 1;
                self.tone2.counter += n * samplerate;
                self.tone2.output = (self.tone2.output.wrapping_add(n as u8)) & 1;
            }
            let t3_step = self.tone3.max_freq / 3 + (self.tone3.max_freq * 2 / 3) * level / 33_768;
            self.tone3.counter -= t3_step;
            if self.tone3.counter <= 0 {
                let n = (-self.tone3.counter / samplerate) + 1;
                self.tone3.counter += n * samplerate;
                self.tone3.output = (self.tone3.output.wrapping_add(n as u8)) & 1;
            }
        }
        let mut sum = 0i32;
        sum += if self.tone2.output != 0 { VMAX } else { -VMAX };
        sum += if self.tone3.output != 0 { VMAX } else { -VMAX };
        sum / 2
    }

    #[inline]
    fn tone4(&mut self, samplerate: i32) -> i32 {
        let mut level =
            Self::update_cap(&mut self.pc4, (self.latch_c & 0x10) != 0, PC4_MIN, samplerate, None);
        let vpc5 =
            Self::update_cap(&mut self.pc5, (self.latch_c & 0x20) != 0, VMIN, samplerate, None);
        let vpa5 =
            Self::update_cap(&mut self.pa5, (self.latch_a & 0x20) != 0, VMIN, samplerate, None);

        let r_sum = self.opamp_resistor + self.polybit_resistor;
        if self.polybit != 0 {
            level += (VMAX - level) * self.opamp_resistor / r_sum;
        } else {
            level = level * self.polybit_resistor / r_sum;
        }

        self.tone4.counter -= (self.tone4.max_freq * level) / 32_768;
        if self.tone4.counter <= 0 {
            let n = (-self.tone4.counter / samplerate) + 1;
            self.tone4.counter += n * samplerate;
            self.tone4.output = (self.tone4.output.wrapping_add(n as u8)) & 1;
        }

        let r_mix = self.pa5_resistor + self.pc5_resistor;
        let sum = vpc5 * self.pa5_resistor / r_mix + vpa5 * self.pc5_resistor / r_mix;
        if self.tone4.output != 0 { sum } else { -sum }
    }

    #[inline]
    fn noise(&mut self, samplerate: i32) -> i32 {
        let c_pa6_level = if (self.latch_a & 0x40) != 0 {
            Self::update_cap(&mut self.pa6, true, VMIN, samplerate, None)
        } else if self.polybit != 0 {
            Self::update_cap(&mut self.pa6, false, VMIN, samplerate, Some(0.1))
        } else {
            self.pa6.level
        };

        if (self.latch_a & 0x10) != 0 {
            self.noise_counter -= (self.noise_freq * 2) / 3;
        } else {
            self.noise_counter -= self.noise_freq / 3;
        }

        if self.noise_counter <= 0 {
            let n = (-self.noise_counter / samplerate) + 1;
            self.noise_counter += n * samplerate;
            self.noise_polyoffs = self.noise_polyoffs.wrapping_add(n as u32) & 0x3_FFFF;
            let poly = poly18_table();
            self.polybit = ((poly[(self.noise_polyoffs >> 5) as usize]
                >> (self.noise_polyoffs & 31))
                & 1) as u8;
        }

        let mut sum = 0i32;
        if self.polybit != 0 {
            sum += c_pa6_level;
            if (self.latch_a & 0x80) != 0 {
                sum += VMAX;
            }
        } else {
            sum -= c_pa6_level;
            if (self.latch_a & 0x80) != 0 {
                sum -= VMAX;
            }
        }
        sum / 2
    }

    /// Generates one AC-coupled custom discrete sample at `out_sr` Hz.
    #[inline]
    pub fn step_custom_sample(&mut self, out_sr: u32) -> i16 {
        let sr = out_sr as i32;
        let raw =
            f64::from(self.tone1(sr) / 2 + self.tone23(sr) / 2 + self.tone4(sr) + self.noise(sr));
        // Single-pole AC-coupling high-pass (~14 Hz at 44.1 kHz) matching speaker coupling cap.
        let out = raw - self.dc_prev_in + 0.998 * self.dc_prev_out;
        self.dc_prev_in = raw;
        self.dc_prev_out = out;
        out.clamp(-32_768.0, 32_767.0) as i16
    }
}

impl Stateful for PleiadsSound {
    fn state(&mut self, io: &mut StateIo) {
        self.latch_a.state(io);
        self.latch_b.state(io);
        self.latch_c.state(io);
        self.polybit.state(io);
        self.tone1.state(io);
        self.tone2.state(io);
        self.tone3.state(io);
        self.tone4.state(io);
        self.pa5.state(io);
        self.pa6.state(io);
        self.pb4.state(io);
        self.pc4.state(io);
        self.pc5.state(io);
        self.noise_counter.state(io);
        self.noise_polyoffs.state(io);
        self.noise_freq.state(io);
        self.dc_prev_in.state(io);
        self.dc_prev_out.state(io);
        self.tms.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phoenix_sound_is_silent_when_idle_after_settling() {
        let mut snd = PhoenixSound::new();
        // Idle state written by Phoenix ROM: eff1_data=0x0F, eff2_data=0x0F, noise bits=0, tune=0.
        snd.control_a_w(0x0F);
        snd.control_b_w(0x0F);
        // Settle for 1.5 seconds (C24 charges in ~9ms, C32 AC cap settles).
        for _ in 0..(44_100 * 3 / 2) {
            let _ = snd.step_analog_samples(44_100);
            let _ = snd.step_tms_sample();
        }
        // Subsequent second must be completely silent (noise == 0, discrete near 0, tms == 0).
        let mut max_noise = 0i32;
        let mut max_disc = 0i32;
        let mut max_tms = 0i32;
        for _ in 0..44_100 {
            let (n, d) = snd.step_analog_samples(44_100);
            let t = snd.step_tms_sample();
            max_noise = max_noise.max(i32::from(n).abs());
            max_disc = max_disc.max(i32::from(d).abs());
            max_tms = max_tms.max(i32::from(t).abs());
        }
        assert_eq!(max_noise, 0, "Phoenix C24/C25 noise must be 0 when idle");
        assert!(
            max_disc <= 10,
            "Phoenix discrete netlist must settle silent when idle, got {max_disc}"
        );
        assert_eq!(max_tms, 0, "MM6221AA must be 0 when tune=0");
    }

    #[test]
    fn phoenix_sound_generates_active_noise_discrete_and_melody_when_triggered() {
        let mut snd = PhoenixSound::new();
        // Trigger noise bit 6 + bit 7, Effect 2 divider 4, Effect 1 divider 5, and Fur Elise (tune 2).
        snd.control_a_w(0xC4);
        snd.control_b_w(0x85);
        let mut peak_noise = 0i32;
        let mut peak_disc = 0i32;
        let mut peak_tms = 0i32;
        for _ in 0..8_000 {
            let (n, d) = snd.step_analog_samples(44_100);
            let t = snd.step_tms_sample();
            peak_noise = peak_noise.max(i32::from(n).abs());
            peak_disc = peak_disc.max(i32::from(d).abs());
            peak_tms = peak_tms.max(i32::from(t).abs());
        }
        assert!(peak_noise > 5_000, "expected active noise burst, got {peak_noise}");
        assert!(peak_disc > 5_000, "expected active discrete tones, got {peak_disc}");
        assert!(peak_tms > 2_000, "expected active MM6221AA melody, got {peak_tms}");
    }

    #[test]
    fn pleiads_and_naughtyb_audio_are_silent_when_idle_and_audible_when_triggered() {
        for variant in [
            PleiadsAudioVariant::Pleiads,
            PleiadsAudioVariant::NaughtyBoy,
            PleiadsAudioVariant::PopFlamer,
        ] {
            let mut snd = PleiadsSound::new(variant);
            snd.control_a_w(0x0F);
            snd.control_b_w(0x0F);
            snd.control_c_w(0x00);
            // Settle DC blocker
            for _ in 0..44_100 {
                let _ = snd.step_custom_sample(44_100);
            }
            let mut idle_peak = 0i32;
            for _ in 0..4_410 {
                idle_peak = idle_peak.max(i32::from(snd.step_custom_sample(44_100)).abs());
            }
            assert!(idle_peak <= 2, "{variant:?} should be silent when idle, got {idle_peak}");

            // Trigger tone1 + noise + TMS3615 note
            snd.control_a_w(0xC4);
            snd.control_b_w(0x63);
            let mut active_custom = 0i32;
            let mut active_tms = 0i32;
            for _ in 0..4_410 {
                active_custom = active_custom.max(i32::from(snd.step_custom_sample(44_100)).abs());
                active_tms = active_tms.max(i32::from(snd.step_tms_sample()).abs());
            }
            assert!(
                active_custom > 5_000,
                "{variant:?} custom audio should sound, got {active_custom}"
            );
            assert!(active_tms > 2_000, "{variant:?} TMS3615 should sound, got {active_tms}");
        }
    }
}
