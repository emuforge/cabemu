//! Resistor-network colour outputs, ported from MAME's `src/emu/video/resnet.cpp`
//! (`compute_res_net`) and `src/lib/util/palette.cpp` (`normalize_range`), both
//! BSD-3-Clause.

/// The output stage after a channel's resistors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Amp {
    /// No amplifier.
    None,
    /// A Darlington pair: at least 0.7 V out.
    Darlington,
    /// An emitter follower: 0.7 V lower.
    Emitter,
}

/// What drives the resistors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// Open-collector outputs.
    OpenCollector,
    /// TTL totem-pole outputs, such as MB7052 or 82S129 PROMs.
    Ttl,
}

/// The monitor's input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Monitor {
    /// Takes the voltage as it is.
    Normal,
    /// A Sanyo EZV20, which inverts its inputs.
    SanyoEzv20,
}

/// One colour channel: its output stage, bias resistor and input resistors.
#[derive(Clone, Copy, Debug)]
pub struct Channel {
    /// The output stage.
    pub amp: Amp,
    /// The resistor to the bias voltage (0 for none).
    pub r_bias: f64,
    /// The resistor to ground (0 for none).
    pub r_gnd: f64,
    /// The input resistors, bit 0 first (0 for none).
    pub r: [f64; 3],
}

/// A board's colour network.
#[derive(Clone, Copy, Debug)]
pub struct Net {
    /// What drives the resistors.
    pub input: Input,
    /// The bias voltage.
    pub v_bias: f64,
    /// The monitor's input.
    pub monitor: Monitor,
    /// Red, green and blue.
    pub channels: [Channel; 3],
}

const VCC: f64 = 5.0;
const TTL_VOL: f64 = 0.05;
const TTL_VOH: f64 = 4.0;

/// The level, 0 to 255, of `channel` (0 red, 1 green, 2 blue) for the input bits `inputs`.
#[must_use]
pub fn level(net: &Net, channel: usize, inputs: u8) -> u8 {
    let ch = &net.channels[channel];
    let (minout, cut) = match ch.amp {
        Amp::None => (0.0, 0.0),
        Amp::Darlington => (0.7, 0.0),
        Amp::Emitter => (0.0, 0.7),
    };
    let (vol, voh, ttl_h_res, mut open_col) = match net.input {
        Input::OpenCollector => (TTL_VOL, 0.0, 0.0, true),
        Input::Ttl => (TTL_VOL, TTL_VOH, 50.0, false),
    };
    let mut r_total = 0.0;
    let mut v = 0.0;
    for (i, &r) in ch.r.iter().enumerate() {
        if r != 0.0 && (inputs >> i) & 1 == 0 {
            r_total += 1.0 / r;
            v += vol / r;
        }
    }
    if ch.r_bias != 0.0 {
        r_total += 1.0 / ch.r_bias;
        v += net.v_bias / ch.r_bias;
    }
    if ch.r_gnd != 0.0 {
        r_total += 1.0 / ch.r_gnd;
    }
    if net.input == Input::Ttl && v / r_total > voh {
        open_col = true;
    }
    for (i, &r) in ch.r.iter().enumerate() {
        if r != 0.0 && (inputs >> i) & 1 == 1 && !open_col {
            r_total += 1.0 / (r + ttl_h_res);
            v += voh / (r + ttl_h_res);
        }
    }
    let mut v = (v / r_total - cut).max(minout);
    if net.monitor == Monitor::SanyoEzv20 {
        v = (VCC - v - 0.7).clamp(0.0, VCC - 1.4) / (VCC - 1.4) * VCC;
    }
    (v * 255.0 / VCC + 0.4) as u8
}

/// Scales `colors` so that their luminance spans 0 to 255, keeping each colour's
/// chrominance.
pub fn normalize(colors: &mut [[u8; 3]]) {
    let luma = |c: &[u8; 3]| 299 * i32::from(c[0]) + 587 * i32::from(c[1]) + 114 * i32::from(c[2]);
    let ymin = colors.iter().map(luma).min().unwrap_or(0);
    let ymax = colors.iter().map(luma).max().unwrap_or(0);
    if ymax == ymin {
        return;
    }
    let (tmin, tmax) = (0, 255);
    for c in colors.iter_mut() {
        let y = luma(c);
        let u = (i32::from(c[2]) - y / 1000) * 492 / 1000;
        let v = (i32::from(c[0]) - y / 1000) * 877 / 1000;
        let target = tmin + ((y - ymin) * (tmax - tmin + 1)) / (ymax - ymin);
        let clamp = |x: i32| x.clamp(0, 255) as u8;
        *c = [
            clamp(target + 1140 * v / 1000),
            clamp(target - 395 * u / 1000 - 581 * v / 1000),
            clamp(target + 2032 * u / 1000),
        ];
    }
}
