//! Yamaha's AMM sound format, the one the YMZ770 plays: blocks of MPEG audio layer II with a shorter
//! header of their own.
//!
//! Follows MAME 0.289 `src/devices/sound/mpeg_audio.cpp` (Olivier Galibert, BSD-3-Clause), the AMM
//! part only. Yamaha published no description of the format.

/// Samples a whole block decodes to, for each channel.
pub const BLOCK: usize = 1152;

/// What a decoder keeps from a block to the next: the synthesis filter's memory.
#[derive(Clone, Debug)]
pub struct Decoder {
    history: Box<[f64; HISTORY]>,
    pos: usize,
}

const HISTORY: usize = 32 * 32;

/// A decoded block.
#[derive(Clone, Copy, Debug)]
pub struct Info {
    /// The bit after it.
    pub end: usize,
    /// Samples written.
    pub samples: usize,
    /// Its sample rate.
    pub rate: u32,
}

/// Reads bits, most significant first.
struct Bits<'a> {
    rom: &'a [u8],
    pos: usize,
}

impl Bits<'_> {
    /// The next `n` bits (up to 24), or `None` past the end.
    fn get(&mut self, n: u32) -> Option<u32> {
        let end = self.pos + n as usize;
        if end > self.rom.len() * 8 {
            return None;
        }
        let at = self.pos / 8;
        let mut v = 0u32;
        for i in 0..4 {
            v = v << 8 | u32::from(self.rom.get(at + i).copied().unwrap_or(0));
        }
        let shifted = u64::from(v) << (self.pos % 8) & 0xFFFF_FFFF;
        self.pos = end;
        Some(if n == 0 { 0 } else { (shifted >> (32 - n)) as u32 })
    }
}

/// A block's bands: how many it has, and how many are kept apart for two channels.
struct Layout {
    table: usize,
    channels: usize,
    bands: usize,
    joint: usize,
    steps: usize,
}

impl Default for Decoder {
    fn default() -> Self {
        Self::new()
    }
}

impl Decoder {
    /// A decoder that has played nothing.
    #[must_use]
    pub fn new() -> Self {
        Self { history: Box::new([0.0; HISTORY]), pos: 16 * 32 }
    }

    /// Forgets what was played.
    pub fn clear(&mut self) {
        self.history.fill(0.0);
        self.pos = 16 * 32;
    }

    /// The filter's memory and place in it, for savestates.
    pub fn parts(&mut self) -> (&mut [f64; HISTORY], &mut usize) {
        (&mut self.history, &mut self.pos)
    }

    /// Decodes the block at bit `pos` of `rom` into `out` (the first channel of it); `cbr` is the
    /// band table for blocks of the older kind, which do not name it. `None` when there is none.
    pub fn decode(
        &mut self,
        rom: &[u8],
        pos: usize,
        cbr: usize,
        out: &mut [i16; BLOCK],
    ) -> Option<Info> {
        let mut b = Bits { rom, pos };
        let low = sync(&mut b)?;
        let older = b.get(1)? != 0;
        let packets = b.get(4)? as usize;
        let rate = b.get(2)? as usize + if low { 4 } else { 0 };
        let last = b.get(2)? as usize;
        let mode = b.get(2)?;
        let ext = b.get(2)? as usize;
        let named = b.get(3)? as usize;
        b.get(1)?;
        let table = if older { cbr } else { named }.min(4);
        let bands = BANDS[table];
        let joint = if mode == 1 { [4, 8, 12, 16][ext].min(bands) } else { bands };
        let l = Layout {
            table,
            channels: if mode == 3 { 1 } else { 2 },
            bands,
            joint,
            steps: if older { 36 } else { 3 * packets + last }.min(36),
        };
        let samples = self.samples(&mut b, &l, out)?;
        Some(Info { end: b.pos, samples, rate: RATES[rate] })
    }

    fn samples(&mut self, b: &mut Bits, l: &Layout, out: &mut [i16; BLOCK]) -> Option<usize> {
        // How finely each band is stored.
        let mut step = [[0usize; 32]; 2];
        for band in 0..l.bands {
            let row = steps_of(l.table, band);
            let own = if band < l.joint { l.channels } else { 1 };
            for step in step.iter_mut().take(own) {
                step[band] = usize::from(row[b.get(row.len().ilog2())? as usize]);
            }
            if band >= l.joint {
                step[1][band] = step[0][band];
            }
        }
        // Which of the three parts of the block share a scale factor, then the factors.
        let mut share = [[0u32; 32]; 2];
        for band in 0..l.bands {
            for ch in 0..l.channels {
                if step[ch][band] != 0 {
                    share[ch][band] = b.get(2)?;
                }
            }
        }
        let mut amp = [[[0.0f64; 32]; 3]; 2];
        for band in 0..l.bands {
            for ch in 0..l.channels {
                if step[ch][band] == 0 {
                    continue;
                }
                let a = b.get(6)? as usize;
                let (x, y, z) = match share[ch][band] {
                    0 => (a, b.get(6)? as usize, b.get(6)? as usize),
                    1 => (a, a, b.get(6)? as usize),
                    2 => (a, a, a),
                    _ => {
                        let c = b.get(6)? as usize;
                        (a, c, c)
                    }
                };
                for (part, f) in [x, y, z].into_iter().enumerate() {
                    amp[ch][part][band] = SCALE[f];
                }
            }
        }
        let mut done = 0;
        for group in 0..12 {
            if done == l.steps {
                break;
            }
            let part = group / 4;
            let mut data = [[[0.0f64; 32]; 3]; 2];
            for band in 0..l.bands {
                let own = if band < l.joint { l.channels } else { 1 };
                let mut v = [0.0; 3];
                for ch in 0..own {
                    v = triplet(b, step[ch][band])?;
                    for (t, v) in v.into_iter().enumerate() {
                        data[ch][t][band] = v * amp[ch][part][band];
                    }
                }
                if own < l.channels {
                    for (t, v) in v.into_iter().enumerate() {
                        data[1][t][band] = v * amp[1][part][band];
                    }
                }
            }
            for t in &data[0] {
                if done == l.steps {
                    break;
                }
                self.synthesize(t, l.bands, &mut out[done * 32..done * 32 + 32]);
                done += 1;
            }
        }
        Some(done * 32)
    }

    /// Turns one value for each band into 32 samples.
    fn synthesize(&mut self, input: &[f64; 32], bands: usize, out: &mut [i16]) {
        let mut v = [0.0f64; 32];
        for (band, &x) in input.iter().enumerate().take(bands) {
            for (v, c) in v.iter_mut().zip(&COS[band]) {
                *v += x * c;
            }
        }
        self.history[self.pos..self.pos + 32].copy_from_slice(&v);
        let h = &self.history[self.pos + 16..];
        let mut sum = [0.0f64; 32];
        for j in (0..512).step_by(64) {
            let (h, f) = (&h[j..j + 48], &FILTER[j..j + 64]);
            for i in 0..16 {
                sum[i] += h[i] * f[i] - h[32 - i] * f[32 + i];
            }
            sum[16] -= h[16] * f[48];
            for i in 17..32 {
                sum[i] -= h[32 - i] * f[i] + h[i] * f[32 + i];
            }
        }
        for (o, s) in out.iter_mut().zip(sum) {
            *o = (s * 32768.0 + 0.5) as i16;
        }
        if self.pos == 0 {
            self.history.copy_within(0..15 * 32, 17 * 32);
            self.pos = 16 * 32;
        } else {
            self.pos -= 32;
        }
    }
}

/// Goes past the next block's sync word; whether it is one of the lower sample rates.
fn sync(b: &mut Bits) -> Option<bool> {
    let mut word = b.get(12)?;
    loop {
        while word != 0xFFF {
            word = (word << 1 | b.get(1)?) & 0xFFF;
        }
        match b.get(3)? {
            2 => return Some(true),
            6 => return Some(false),
            _ => {
                b.pos -= 3;
                word = (word << 1 | b.get(1)?) & 0xFFF;
            }
        }
    }
}

/// Three values of a band stored with step `k`.
fn triplet(b: &mut Bits, k: usize) -> Option<[f64; 3]> {
    if k == 0 {
        return Some([0.0; 3]);
    }
    let s = &STEPS[k];
    let raw = if s.modulo != 0 {
        let v = b.get(s.cube)?;
        [v % s.modulo, v / s.modulo % s.modulo, v / s.modulo / s.modulo % s.modulo]
    } else {
        [b.get(s.bits)?, b.get(s.bits)?, b.get(s.bits)?]
    };
    let half = f64::from(1u32 << (s.bits - 1));
    Some(raw.map(|v| ((f64::from(v) - half) / half + s.offset) * s.scale))
}

/// The steps that a band's bits choose from.
fn steps_of(table: usize, band: usize) -> &'static [u8] {
    const FINE: &[u8] = &[0, 1, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17];
    const WIDE: &[u8] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 17];
    const EIGHT: &[u8] = &[0, 1, 2, 3, 4, 5, 6, 17];
    const FOUR: &[u8] = &[0, 1, 2, 17];
    const LOW_FINE: &[u8] = &[0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
    const LOW_EIGHT: &[u8] = &[0, 1, 2, 4, 5, 6, 7, 8];
    const LOW_WIDE: &[u8] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
    const LOW_FOUR: &[u8] = &[0, 1, 2, 4];
    match (table, band) {
        (0 | 1, 0..=2) => FINE,
        (0 | 1, 3..=10) => WIDE,
        (0 | 1, 11..=22) => EIGHT,
        (0 | 1, _) => FOUR,
        (2 | 3, 0..=1) => LOW_FINE,
        (2 | 3, _) => LOW_EIGHT,
        (4.., 0..=3) => LOW_WIDE,
        (4.., 4..=10) => LOW_EIGHT,
        _ => LOW_FOUR,
    }
}

const RATES: [u32; 8] = [44_100, 48_000, 32_000, 44_100, 22_050, 24_000, 16_000, 22_050];
const BANDS: [usize; 5] = [27, 30, 8, 12, 30];

/// How the values of a band are stored.
struct Step {
    /// Three values packed in one number of this base, or 0.
    modulo: u32,
    bits: u32,
    cube: u32,
    scale: f64,
    offset: f64,
}

/// One value in `bits` bits.
const fn plain(bits: u32) -> Step {
    let n = (1u32 << bits) as f64;
    Step { modulo: 0, bits, cube: 0, scale: n / (n - 1.0), offset: 2.0 / n }
}

const STEPS: [Step; 18] = [
    Step { modulo: 0, bits: 1, cube: 0, scale: 0.0, offset: 0.0 },
    Step { modulo: 3, bits: 2, cube: 5, scale: 1.0 / (1.0 - 1.0 / 4.0), offset: 0.5 },
    Step { modulo: 5, bits: 3, cube: 7, scale: 1.0 / (1.0 - 3.0 / 8.0), offset: 0.5 },
    plain(3),
    Step { modulo: 9, bits: 4, cube: 10, scale: 1.0 / (1.0 - 7.0 / 16.0), offset: 0.5 },
    plain(4),
    plain(5),
    plain(6),
    plain(7),
    plain(8),
    plain(9),
    plain(10),
    plain(11),
    plain(12),
    plain(13),
    plain(14),
    plain(15),
    plain(16),
];

/// `COS[band][i]` is the cosine of `i * (2 * band + 1) * pi / 64`.
static COS: [[f64; 32]; 32] = cosines();

const fn cosines() -> [[f64; 32]; 32] {
    /// Cosines of `k * pi / 64`.
    const QUARTER: [f64; 33] = [
        1.0,
        0.9987954562051724,
        0.9951847266721969,
        0.989176509964781,
        0.9807852804032304,
        0.970031253194544,
        0.9569403357322088,
        0.9415440651830208,
        0.9238795325112867,
        0.9039892931234433,
        0.881921264348355,
        0.8577286100002721,
        0.8314696123025452,
        0.8032075314806449,
        0.773010453362737,
        0.7409511253549591,
        std::f64::consts::FRAC_1_SQRT_2,
        0.6715589548470184,
        0.6343932841636455,
        0.5956993044924334,
        0.5555702330196022,
        0.5141027441932218,
        0.47139673682599764,
        0.4275550934302821,
        0.3826834323650898,
        0.33688985339222005,
        0.2902846772544624,
        0.2429801799032639,
        0.19509032201612828,
        0.14673047445536175,
        0.0980171403295606,
        0.049067674327418015,
        0.0,
    ];
    let mut t = [[0.0; 32]; 32];
    let mut band = 0;
    while band < 32 {
        let mut i = 0;
        while i < 32 {
            let k = i * (2 * band + 1) % 128;
            let k = if k > 64 { 128 - k } else { k };
            t[band][i] = if k > 32 { -QUARTER[64 - k] } else { QUARTER[k] };
            i += 1;
        }
        band += 1;
    }
    t
}

/// Scale factors.
#[allow(clippy::excessive_precision)]
static SCALE: [f64; 64] = [
    2.0,
    1.5874010519682,
    1.25992104989487,
    1.0,
    0.7937005259841,
    0.62996052494744,
    0.5,
    0.39685026299205,
    0.31498026247372,
    0.25,
    0.19842513149602,
    0.15749013123686,
    0.125,
    0.09921256574801,
    0.07874506561843,
    0.0625,
    0.04960628287401,
    0.03937253280921,
    0.03125,
    0.024803141437,
    0.01968626640461,
    0.015625,
    0.0124015707185,
    0.0098431332023,
    0.0078125,
    0.00620078535925,
    0.00492156660115,
    0.00390625,
    0.00310039267963,
    0.00246078330058,
    0.001953125,
    0.00155019633981,
    0.00123039165029,
    0.0009765625,
    0.00077509816991,
    0.00061519582514,
    0.00048828125,
    0.00038754908495,
    0.00030759791257,
    0.000244140625,
    0.00019377454248,
    0.00015379895629,
    0.0001220703125,
    0.000096887,
    0.000076899,
    0.000061035,
    0.000048444,
    0.000038450,
    0.000030518,
    0.000024222,
    0.000019225,
    0.000015259,
    0.000012111,
    0.000009612,
    0.000007629,
    0.000006055,
    0.000004806,
    0.000003815,
    0.000003028,
    0.000002403,
    0.000001907,
    0.000001514,
    0.000001202,
    0.0,
];

/// The synthesis filter of the MPEG audio standard (ISO/IEC 11172-3, table 3-B.3).
static FILTER: [f64; 512] = [
    0.0,
    -0.000015259,
    -0.000015259,
    -0.000015259,
    -0.000015259,
    -0.000015259,
    -0.000015259,
    -0.000030518,
    -0.000030518,
    -0.000030518,
    -0.000030518,
    -0.000045776,
    -0.000045776,
    -0.000061035,
    -0.000061035,
    -0.000076294,
    -0.000076294,
    -0.000091553,
    -0.000106812,
    -0.000106812,
    -0.00012207,
    -0.000137329,
    -0.000152588,
    -0.000167847,
    -0.000198364,
    -0.000213623,
    -0.000244141,
    -0.000259399,
    -0.000289917,
    -0.000320435,
    -0.000366211,
    -0.000396729,
    -0.000442505,
    -0.000473022,
    -0.000534058,
    -0.000579834,
    -0.00062561,
    -0.000686646,
    -0.000747681,
    -0.000808716,
    -0.00088501,
    -0.000961304,
    -0.001037598,
    -0.001113892,
    -0.001205444,
    -0.001296997,
    -0.00138855,
    -0.001480103,
    -0.001586914,
    -0.001693726,
    -0.001785278,
    -0.001907349,
    -0.00201416,
    -0.002120972,
    -0.002243042,
    -0.002349854,
    -0.002456665,
    -0.002578735,
    -0.002685547,
    -0.002792358,
    -0.00289917,
    -0.002990723,
    -0.003082275,
    -0.003173828,
    0.003250122,
    0.003326416,
    0.003387451,
    0.003433228,
    0.003463745,
    0.003479004,
    0.003479004,
    0.003463745,
    0.003417969,
    0.003372192,
    0.00328064,
    0.003173828,
    0.003051758,
    0.002883911,
    0.002700806,
    0.002487183,
    0.002227783,
    0.001937866,
    0.001617432,
    0.001266479,
    0.000869751,
    0.000442505,
    -0.000030518,
    -0.000549316,
    -0.001098633,
    -0.001693726,
    -0.002334595,
    -0.003005981,
    -0.003723145,
    -0.004486084,
    -0.0052948,
    -0.006118774,
    -0.007003784,
    -0.007919312,
    -0.008865356,
    -0.009841919,
    -0.010848999,
    -0.011886597,
    -0.012939453,
    -0.014022827,
    -0.01512146,
    -0.016235352,
    -0.017349243,
    -0.018463135,
    -0.019577026,
    -0.020690918,
    -0.02178955,
    -0.022857666,
    -0.023910522,
    -0.024932861,
    -0.025909424,
    -0.02684021,
    -0.02772522,
    -0.028533936,
    -0.029281616,
    -0.029937744,
    -0.030532837,
    -0.03100586,
    -0.03138733,
    -0.031661987,
    -0.031814575,
    -0.031845093,
    -0.03173828,
    -0.03147888,
    0.031082153,
    0.030517578,
    0.029785156,
    0.028884888,
    0.027801514,
    0.026535034,
    0.02508545,
    0.023422241,
    0.021575928,
    0.01953125,
    0.01725769,
    0.014801025,
    0.012115479,
    0.009231567,
    0.006134033,
    0.002822876,
    -0.000686646,
    -0.004394531,
    -0.00831604,
    -0.012420654,
    -0.016708374,
    -0.0211792,
    -0.025817871,
    -0.03060913,
    -0.03555298,
    -0.040634155,
    -0.045837402,
    -0.051132202,
    -0.056533813,
    -0.06199646,
    -0.06752014,
    -0.07305908,
    -0.07862854,
    -0.08418274,
    -0.08970642,
    -0.09516907,
    -0.10054016,
    -0.1058197,
    -0.110946655,
    -0.11592102,
    -0.12069702,
    -0.1252594,
    -0.12956238,
    -0.1335907,
    -0.13729858,
    -0.14067078,
    -0.14367676,
    -0.1462555,
    -0.14842224,
    -0.15011597,
    -0.15130615,
    -0.15196228,
    -0.15206909,
    -0.15159607,
    -0.15049744,
    -0.1487732,
    -0.1463623,
    -0.14326477,
    -0.13945007,
    -0.1348877,
    -0.12957764,
    -0.12347412,
    -0.11657715,
    -0.1088562,
    0.10031128,
    0.090927124,
    0.08068848,
    0.06959534,
    0.057617188,
    0.044784546,
    0.031082153,
    0.01651001,
    0.001068115,
    -0.015228271,
    -0.03237915,
    -0.050354004,
    -0.06916809,
    -0.088775635,
    -0.10916138,
    -0.13031006,
    -0.15220642,
    -0.17478943,
    -0.19805908,
    -0.22198486,
    -0.24650574,
    -0.2715912,
    -0.2972107,
    -0.32331848,
    -0.34986877,
    -0.37680054,
    -0.40408325,
    -0.43165588,
    -0.45947266,
    -0.48747253,
    -0.51560974,
    -0.54382324,
    -0.57203674,
    -0.6002197,
    -0.6282959,
    -0.6562195,
    -0.6839142,
    -0.71131897,
    -0.7383728,
    -0.7650299,
    -0.791214,
    -0.816864,
    -0.84194946,
    -0.8663635,
    -0.89009094,
    -0.9130554,
    -0.9351959,
    -0.95648193,
    -0.9768524,
    -0.99624634,
    -1.0146179,
    -1.0319366,
    -1.0481567,
    -1.0632172,
    -1.0771179,
    -1.0897827,
    -1.1012115,
    -1.1113739,
    -1.120224,
    -1.1277466,
    -1.1339264,
    -1.1387634,
    -1.1422119,
    -1.1442871,
    1.144989,
    1.1442871,
    1.1422119,
    1.1387634,
    1.1339264,
    1.1277466,
    1.120224,
    1.1113739,
    1.1012115,
    1.0897827,
    1.0771179,
    1.0632172,
    1.0481567,
    1.0319366,
    1.0146179,
    0.99624634,
    0.9768524,
    0.95648193,
    0.9351959,
    0.9130554,
    0.89009094,
    0.8663635,
    0.84194946,
    0.816864,
    0.791214,
    0.7650299,
    0.7383728,
    0.71131897,
    0.6839142,
    0.6562195,
    0.6282959,
    0.6002197,
    0.57203674,
    0.54382324,
    0.51560974,
    0.48747253,
    0.45947266,
    0.43165588,
    0.40408325,
    0.37680054,
    0.34986877,
    0.32331848,
    0.2972107,
    0.2715912,
    0.24650574,
    0.22198486,
    0.19805908,
    0.17478943,
    0.15220642,
    0.13031006,
    0.10916138,
    0.088775635,
    0.06916809,
    0.050354004,
    0.03237915,
    0.015228271,
    -0.001068115,
    -0.01651001,
    -0.031082153,
    -0.044784546,
    -0.057617188,
    -0.06959534,
    -0.08068848,
    -0.090927124,
    0.10031128,
    0.1088562,
    0.11657715,
    0.12347412,
    0.12957764,
    0.1348877,
    0.13945007,
    0.14326477,
    0.1463623,
    0.1487732,
    0.15049744,
    0.15159607,
    0.15206909,
    0.15196228,
    0.15130615,
    0.15011597,
    0.14842224,
    0.1462555,
    0.14367676,
    0.14067078,
    0.13729858,
    0.1335907,
    0.12956238,
    0.1252594,
    0.12069702,
    0.11592102,
    0.110946655,
    0.1058197,
    0.10054016,
    0.09516907,
    0.08970642,
    0.08418274,
    0.07862854,
    0.07305908,
    0.06752014,
    0.06199646,
    0.056533813,
    0.051132202,
    0.045837402,
    0.040634155,
    0.03555298,
    0.03060913,
    0.025817871,
    0.0211792,
    0.016708374,
    0.012420654,
    0.00831604,
    0.004394531,
    0.000686646,
    -0.002822876,
    -0.006134033,
    -0.009231567,
    -0.012115479,
    -0.014801025,
    -0.01725769,
    -0.01953125,
    -0.021575928,
    -0.023422241,
    -0.02508545,
    -0.026535034,
    -0.027801514,
    -0.028884888,
    -0.029785156,
    -0.030517578,
    0.031082153,
    0.03147888,
    0.03173828,
    0.031845093,
    0.031814575,
    0.031661987,
    0.03138733,
    0.03100586,
    0.030532837,
    0.029937744,
    0.029281616,
    0.028533936,
    0.02772522,
    0.02684021,
    0.025909424,
    0.024932861,
    0.023910522,
    0.022857666,
    0.02178955,
    0.020690918,
    0.019577026,
    0.018463135,
    0.017349243,
    0.016235352,
    0.01512146,
    0.014022827,
    0.012939453,
    0.011886597,
    0.010848999,
    0.009841919,
    0.008865356,
    0.007919312,
    0.007003784,
    0.006118774,
    0.0052948,
    0.004486084,
    0.003723145,
    0.003005981,
    0.002334595,
    0.001693726,
    0.001098633,
    0.000549316,
    0.000030518,
    -0.000442505,
    -0.000869751,
    -0.001266479,
    -0.001617432,
    -0.001937866,
    -0.002227783,
    -0.002487183,
    -0.002700806,
    -0.002883911,
    -0.003051758,
    -0.003173828,
    -0.00328064,
    -0.003372192,
    -0.003417969,
    -0.003463745,
    -0.003479004,
    -0.003479004,
    -0.003463745,
    -0.003433228,
    -0.003387451,
    -0.003326416,
    0.003250122,
    0.003173828,
    0.003082275,
    0.002990723,
    0.00289917,
    0.002792358,
    0.002685547,
    0.002578735,
    0.002456665,
    0.002349854,
    0.002243042,
    0.002120972,
    0.00201416,
    0.001907349,
    0.001785278,
    0.001693726,
    0.001586914,
    0.001480103,
    0.00138855,
    0.001296997,
    0.001205444,
    0.001113892,
    0.001037598,
    0.000961304,
    0.00088501,
    0.000808716,
    0.000747681,
    0.000686646,
    0.00062561,
    0.000579834,
    0.000534058,
    0.000473022,
    0.000442505,
    0.000396729,
    0.000366211,
    0.000320435,
    0.000289917,
    0.000259399,
    0.000244141,
    0.000213623,
    0.000198364,
    0.000167847,
    0.000152588,
    0.000137329,
    0.00012207,
    0.000106812,
    0.000106812,
    0.000091553,
    0.000076294,
    0.000076294,
    0.000061035,
    0.000061035,
    0.000045776,
    0.000045776,
    0.000030518,
    0.000030518,
    0.000030518,
    0.000030518,
    0.000015259,
    0.000015259,
    0.000015259,
    0.000015259,
    0.000015259,
    0.000015259,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_come_most_significant_first_and_stop_at_the_end() {
        let mut b = Bits { rom: &[0b1010_0101, 0xF0], pos: 0 };
        assert_eq!(b.get(3), Some(0b101));
        assert_eq!(b.get(9), Some(0b0_0101_1111));
        assert_eq!(b.get(0), Some(0));
        assert_eq!(b.get(5), None);
    }

    #[test]
    fn a_block_with_one_band_gives_a_steady_level() {
        // Sync, 32 kHz kind, newer header: 12 packets, mono, table 2. Band 0 stored in 15 bits.
        let mut bits = String::from("111111111111110");
        bits += "0";
        bits += "1100";
        bits += "10";
        bits += "00";
        bits += "11";
        bits += "00";
        bits += "010";
        bits += "0";
        bits += "1111";
        bits += "0000";
        bits += &"000".repeat(6);
        bits += "10"; // one scale factor for all
        bits += "000110"; // 0.5
        for _ in 0..36 {
            bits += "110000000000000"; // half way up, in 15 bits
        }
        while bits.len() % 8 != 0 {
            bits += "0";
        }
        let rom: Vec<u8> = bits
            .as_bytes()
            .chunks(8)
            .map(|c| c.iter().fold(0, |v, &b| v << 1 | (b - b'0')))
            .collect();
        let mut d = Decoder::new();
        let mut out = [0; BLOCK];
        let info = d.decode(&rom, 0, 0, &mut out).unwrap();
        assert_eq!((info.samples, info.rate), (BLOCK, 32_000));
        let late = &out[700..];
        assert!(late.iter().all(|&s| s.abs_diff(late[0]) < 400), "{late:?}");
        assert!(late[0] > 6_000, "{}", late[0]);
        assert!(d.decode(&rom[..20], 0, 0, &mut out).is_none());
    }
}
