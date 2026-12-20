//! The boards of Battlezone, Bradley Trainer and Red Baron: the one-colour generator, the mathbox,
//! a POKEY, and sound circuits of their own.
//!
//! Ported from MAME's `src/mame/atari/bzone.cpp` (`BSD-3-Clause`, Brad Oliver and Nicola
//! Salmoria), `bzone_a.cpp` (`BSD-3-Clause`, Couriersud) and `redbaron.cpp` (`BSD-3-Clause`, Brad
//! Oliver and Nicola Salmoria).

use cab_board::beam::Sheet;
use cab_board::{ArcadePad, ControlHint, DriverConfig, FrameInput};
use forge_pokey::Load;
use forge_state::{StateIo, Stateful};

use super::avg_board::{Game, Hw, Sound};
use super::discrete::{Noise, NoiseTaps, RATE, Rc, STEP, parallel};
use super::pad::{bit, held, ways};

/// Battlezone's sheets, red above and green below, as in MAME's `src/mame/layout/bzone.lay`
/// (`CC0-1.0`).
pub static SHEETS: [Sheet; 2] =
    [Sheet { bottom: 200, rgb: [255, 32, 32] }, Sheet { bottom: 1000, rgb: [32, 255, 32] }];
/// Red Baron's blue sheet, as in `src/mame/layout/redbaron.lay` (`CC0-1.0`).
pub static BLUE: [Sheet; 1] = [Sheet { bottom: 1000, rgb: [136, 255, 255] }];

/// The resistors that mix Battlezone's shell, explosion, engine and POKEY, and the one to ground.
const MIX: [f64; 4] = [100e3, 100e3, 33e3 + 33e3 / 4.0, 330e3];
const MIX_GROUND: f64 = 22e3;
/// The mixer's level for a volt, 1.0 for full scale.
const VOLT: f64 = 48_000.0 / 32_768.0;

/// The resistance the mixer's output sees.
const fn mix_total() -> f64 {
    1.0 / (1.0 / MIX[0] + 1.0 / MIX[1] + 1.0 / MIX[2] + 1.0 / MIX[3] + 1.0 / MIX_GROUND)
}

/// Battlezone's POKEY, as loud as the mixer leaves it.
pub const LOAD: Load = Load::PullUp {
    ohms: 10_000,
    picofarads: 15_000,
    full: (5.0 * mix_total() / MIX[3] * VOLT * 32_768.0) as i32,
};

const COINS: usize = 0;
const DSW0: usize = 1;
const DSW1: usize = 2;
const STICKS: usize = 3;
const EXTRA: usize = 4;
const EXTRA2: usize = 5;

/// A read of Battlezone's input and chip addresses.
pub fn read_tank(hw: &mut Hw, a: u16) -> u8 {
    match a {
        0x0800 => hw.ports[COINS] | hw.halt_and_clock(),
        0x0A00 => hw.ports[DSW0],
        0x0C00 => hw.ports[DSW1],
        0x1808 if hw.game == Game::Bradley => hw.ports[EXTRA],
        0x1809 if hw.game == Game::Bradley => hw.ports[EXTRA2],
        0x180A if hw.game == Game::Bradley => hw.select,
        0x1810 => hw.math.low(),
        0x1818 => hw.math.high(),
        0x1820..=0x182F => hw.read_switched(0, a, hw.ports[STICKS]),
        _ => 0,
    }
}

/// A write to them.
pub fn write_tank(hw: &mut Hw, a: u16, v: u8) {
    match a {
        0x1840 => {
            hw.play();
            if let Sound::Tank(s) = &mut hw.sound {
                s.controls = v;
            }
        }
        0x1820..=0x182F => hw.pokey(0).write(a, v),
        0x1848..=0x184A if hw.game == Game::Bradley => {
            hw.select = hw.stick[usize::from(a - 0x1848)];
        }
        _ => write_common(hw, a, v),
    }
}

fn write_common(hw: &mut Hw, a: u16, v: u8) {
    match a {
        0x1200 => hw.go(),
        0x1400 => hw.kicked = hw.cycle,
        0x1600 => hw.halt(),
        0x1860..=0x187F => hw.math.go(a, v),
        _ => {}
    }
}

/// A read of Red Baron's input and chip addresses.
pub fn read_plane(hw: &mut Hw, a: u16) -> u8 {
    match a {
        0x0800 => hw.ports[COINS] | hw.halt_and_clock(),
        0x0A00 => hw.ports[DSW0],
        0x0C00 => hw.ports[DSW1],
        0x1802 => hw.ports[EXTRA],
        0x1804 => hw.math.low(),
        0x1806 => hw.math.high(),
        // The stick's two potentiometers share the POKEY's inputs. MAME gives $FF for them in the
        // init mode of attract, and the program learns their range wrong.
        0x1810..=0x181F if cab_board::trace::comparing() && hw.pokey(0).init_mode() => {
            hw.read_pokey(0, a)
        }
        0x1810..=0x181F => hw.read_switched(0, a, hw.stick[usize::from(hw.select & 1 ^ 1)]),
        0x1820..=0x185F => hw.earom.read(),
        _ => 0,
    }
}

/// A write to them.
pub fn write_plane(hw: &mut Hw, a: u16, v: u8) {
    match a {
        0x1808 => {
            hw.select = v & 1;
            hw.play();
            if let Sound::Plane(s) = &mut hw.sound {
                s.controls = v;
            }
        }
        0x180C => hw.earom.control(v),
        0x1810..=0x181F => hw.pokey(0).write(a, v),
        0x1820..=0x185F => hw.earom.write((a - 0x1820) ^ 0x20, v),
        _ => write_common(hw, a, v),
    }
}

/// The two treads of a tank: forward, back, or still, for the left and the right one.
///
/// Two sticks work them as the cabinet's two did. One stick, or the D-pad, drives the tank: up and
/// down work both, left and right turn it on the spot, and the corners work one. The left stick
/// is a tread's once the right one was pushed, and drives again when it is pushed sideways.
fn treads(input: &FrameInput, twin: &mut bool) -> [i8; 2] {
    let [x, y, _, ry] = input.axes[0];
    let pushed = |up: bool, down: bool| i8::from(up) - i8::from(down);
    let right = ways(0, ry);
    let left = ways(x, y);
    if right[0] || right[1] {
        *twin = true;
    } else if (left[2] || left[3]) && x.unsigned_abs() > y.unsigned_abs() {
        *twin = false;
    }
    let analog = x.unsigned_abs() > 8_000 || y.unsigned_abs() > 8_000;
    if *twin && (analog || right[0] || right[1]) {
        return [pushed(left[0], left[1]), pushed(right[0], right[1])];
    }
    let pad = |b: u16| held(input, 0, b);
    let (drive, turn) = if analog {
        (pushed(left[0], left[1]), pushed(left[3], left[2]))
    } else {
        *twin &= input.pads[0].0 & 0xF == 0;
        (
            pushed(pad(ArcadePad::UP), pad(ArcadePad::DOWN)),
            pushed(pad(ArcadePad::RIGHT), pad(ArcadePad::LEFT)),
        )
    };
    [(drive + turn).signum(), (drive - turn).signum()]
}

/// A potentiometer where the stick is, or at rest. The D-pad moves it at a hand's speed.
fn follow(at: u8, stick: i16, pad: i32, rest: i32, reach: i32) -> u8 {
    let dead = i32::from(stick.unsigned_abs()) < 2_500;
    if !dead {
        let push = (i32::from(stick).abs() - 2_500) * reach / (32_767 - 2_500);
        return (rest + push * i32::from(stick.signum())) as u8;
    }
    if pad == 0 {
        return rest as u8;
    }
    let goal = rest + pad * reach;
    (i32::from(at) + (goal - i32::from(at)).clamp(-10, 10)) as u8
}

/// Red Baron's stick as its operator would move it after power on. The program learns how far the
/// potentiometers go from what it has seen, and until then a first push to the left or up does
/// nothing for a second.
fn tried(cycle: u64) -> u8 {
    const SECOND: u64 = 1_512_000;
    if cycle < SECOND * 9 / 2 {
        0x40
    } else if cycle < 7 * SECOND {
        0xC0
    } else {
        0x80
    }
}

/// Sets the switches for a frame.
pub fn set_inputs(hw: &mut Hw, input: &FrameInput, config: &DriverConfig) {
    let pad = &input.pads[0];
    let over = |chosen: u8, set: u8| if chosen != 0 { chosen } else { set };
    let start = pad.has(ArcadePad::START);
    let pulled = |t: usize| input.triggers[0][t] > 40;
    hw.ports[COINS] = 0x2C
        | bit(0x01, !pad.has(ArcadePad::COIN))
        | bit(0x02, !input.pads[1].has(ArcadePad::COIN))
        | bit(0x10, !input.service_active);
    let cross = |less: u16, more: u16| i32::from(pad.has(more)) - i32::from(pad.has(less));
    let [x, y, _, ry] = input.axes[0];
    let fire = pad.has(ArcadePad::BTN1) || pulled(1);
    match hw.game {
        Game::RedBaron => {
            hw.ports[DSW0] = over(input.dip_a, 0xFD);
            hw.ports[DSW1] = over(input.dip_b, 0xE7);
            hw.ports[EXTRA] = bit(0x40, start) | bit(0x80, fire || pulled(0));
            let (across, down) =
                (cross(ArcadePad::LEFT, ArcadePad::RIGHT), cross(ArcadePad::UP, ArcadePad::DOWN));
            hw.stick[0] = follow(hw.stick[0], x, across, 0x80, 64);
            hw.stick[1] = follow(hw.stick[1], y.saturating_neg(), down, 0x80, 64);
            hw.latched.1 |= hw.stick != [0x80; 3] || cab_board::trace::comparing();
            if !hw.latched.1 {
                hw.stick[..2].fill(tried(hw.cycle));
            }
        }
        Game::Bradley => {
            tank_switches(hw, input, config);
            hw.ports[STICKS] = bit(0x20, start);
            let on = |b: u16| pad.has(b);
            hw.ports[EXTRA] = !(bit(0x02, fire)
                | bit(0x04, on(ArcadePad::BTN3))
                | bit(0x08, on(ArcadePad::BTN4))
                | bit(0x40, on(ArcadePad::LEFT))
                | bit(0x80, on(ArcadePad::RIGHT)));
            // The magnification is a switch that stays where it is put.
            let press = on(ArcadePad::BTN6);
            if press && !hw.latched.0 {
                hw.latched.1 = !hw.latched.1;
            }
            hw.latched.0 = press;
            hw.ports[EXTRA2] = 0x1C
                & !(bit(0x04, on(ArcadePad::BTN5))
                    | bit(0x08, on(ArcadePad::BTN2))
                    | bit(0x10, hw.latched.1));
            hw.stick[0] = follow(hw.stick[0], x, 0, 0x88, 64);
            hw.stick[1] = follow(hw.stick[1], y.saturating_neg(), 0, 0x86, 64);
            hw.stick[2] = follow(hw.stick[2], ry.saturating_neg(), 0, 0x80, 112);
        }
        _ => {
            tank_switches(hw, input, config);
            let mut twin = hw.latched.0;
            let [l, r] = treads(input, &mut twin);
            hw.latched.0 = twin;
            let any = fire
                || pulled(0)
                || [ArcadePad::BTN2, ArcadePad::BTN3, ArcadePad::BTN5, ArcadePad::BTN6]
                    .iter()
                    .any(|b| pad.has(*b));
            hw.ports[STICKS] = bit(0x01, r < 0)
                | bit(0x02, r > 0)
                | bit(0x04, l < 0)
                | bit(0x08, l > 0)
                | bit(0x10, any)
                | bit(0x20, start)
                | bit(0x40, input.pads[1].has(ArcadePad::START));
        }
    }
}

fn tank_switches(hw: &mut Hw, input: &FrameInput, config: &DriverConfig) {
    hw.ports[DSW0] = if input.dip_a != 0 { input.dip_a } else { 0x15 };
    hw.ports[DSW1] = match input.dip_b {
        0 => bit(0x03, !config.free_play),
        v => v,
    };
}

/// The controls.
pub fn hints(game: Game) -> Vec<ControlHint> {
    match game {
        Game::RedBaron => vec![("Left stick, D-pad", "fly"), ("A or R2", "machine gun")],
        Game::Bradley => vec![
            ("Left stick", "turret"),
            ("Right stick", "range"),
            ("A or R2", "fire"),
            ("X, Y", "armor piercing, high explosive"),
            ("B", "machine gun"),
            ("L1", "TOW missile"),
            ("R1", "magnify"),
        ],
        _ => vec![
            ("Left stick, D-pad", "drive and turn"),
            ("Both sticks", "left and right tread"),
            ("A or R2", "fire"),
        ],
    }
}

/// The CD4066 switches' resistance.
const SWITCH: f64 = 270.0;

/// A gated noise: a switch charges a capacitor, and the noise lets it out through a divider.
#[derive(Clone, Debug)]
struct Burst {
    cap: f64,
    /// The share of the capacitor's voltage that comes out.
    share: f64,
    charge: f64,
    both: f64,
    discharge: f64,
}

impl Burst {
    fn new(r: f64, c: f64) -> Self {
        let speed = |r: f64| 1.0 - (-STEP / (r * c)).exp();
        Self {
            cap: 0.0,
            share: (SWITCH + r) / (SWITCH + SWITCH + r),
            charge: speed(SWITCH),
            both: speed(parallel(SWITCH, SWITCH + r)),
            discharge: speed(SWITCH + r),
        }
    }

    #[inline(always)]
    fn step(&mut self, on: bool, noise: bool) -> f64 {
        let (goal, speed) = match (on, noise) {
            (false, false) => return 0.0,
            (false, true) => (0.0, self.discharge),
            (true, false) => (5.0, self.charge),
            (true, true) => (5.0 * self.share, self.both),
        };
        self.cap += (goal - self.cap) * speed;
        if noise { self.cap * self.share } else { 0.0 }
    }
}

/// An op-amp whose gain a switch raises, on a 22 volt supply.
#[derive(Clone, Debug)]
struct Amp {
    gain: [f64; 2],
    out: Rc,
}

impl Amp {
    fn new() -> Self {
        let input = 1e3 / (22e3 + 1e3);
        let gain = |r: f64| (330e3 / (r + 10e3) + 1.0) * input;
        Self { gain: [gain(33e3), gain(parallel(SWITCH, 33e3))], out: Rc::new(330e3, 0.0047e-6) }
    }

    #[inline(always)]
    fn step(&mut self, loud: bool, v: f64) -> f64 {
        self.out.low((v * self.gain[usize::from(loud)]).min(22.0 - 1.5))
    }
}

/// Battlezone's engine, shots and explosions.
#[derive(Clone, Debug)]
pub struct TankSound {
    /// The sound register: motor, start lamp, sound on, engine speed, then shell and explosion,
    /// each with its loudness.
    pub controls: u8,
    noise: Noise,
    /// Two flip-flops that the noise clocks, and what clocked them last.
    halves: (bool, bool),
    last: (bool, bool),
    shell: Burst,
    shell_amp: Amp,
    boom: Burst,
    boom_amp: Amp,
    /// The voltage that sets the engine's speed, and the 555's capacitor and output.
    speed: f64,
    cap: f64,
    high: bool,
    /// The two counters that make the engine's note.
    counts: (u8, u8),
    engine: Rc,
    rest: Rc,
}

impl TankSound {
    /// The engine's trimmer at MAME's setting, 40% of the way from 75 to 10 kOhm.
    const TRIM: f64 = 49e3;
    const TIMER_C: f64 = 0.015e-6;

    /// Silence.
    pub fn new() -> Self {
        Self {
            controls: 0,
            noise: Noise::new(12_096_000.0 / 2048.0, NoiseTaps { taps: (3, 14), out: 15 }),
            halves: (false, false),
            last: (false, true),
            shell: Burst::new(22e3 + 1e3, 4.7e-6),
            shell_amp: Amp::new(),
            boom: Burst::new(22e3 + 1e3, 10e-6),
            boom_amp: Amp::new(),
            speed: 0.0,
            cap: 0.0,
            high: true,
            counts: (0, 0),
            engine: Rc::new(33e3 / 4.0, 0.47e-6),
            rest: Rc::new(100e3, 0.1e-6),
        }
    }

    /// Whether the board's sound is on, the POKEY's too.
    pub fn heard(&self) -> bool {
        self.controls & 0x20 != 0
    }

    /// The engine's 555 for a sample: whether its output rose.
    fn timer(&mut self) -> bool {
        let top = self.speed;
        if top < 0.25 {
            return false;
        }
        let bottom = top / 2.0;
        let was = self.high;
        if self.cap >= top {
            self.high = false;
        } else if self.cap <= bottom {
            self.high = true;
        }
        let (up, down) = ((100e3 + Self::TRIM) * Self::TIMER_C, Self::TRIM * Self::TIMER_C);
        let mut left = STEP;
        // A sample holds a few edges at the very most.
        for _ in 0..8 {
            if self.high {
                let next = self.cap + (5.0 - self.cap) * (1.0 - (-left / up).exp());
                if next < top {
                    self.cap = next;
                    break;
                }
                left = up * (1.0 / (1.0 - (next - top) / (5.0 - self.cap))).ln();
                (self.cap, self.high) = (top, false);
            } else {
                let next = self.cap * (-left / down).exp();
                if next > bottom {
                    self.cap = next;
                    break;
                }
                left = down * (1.0 / (1.0 - (bottom - next) / self.cap)).ln();
                (self.cap, self.high) = (bottom, true);
            }
        }
        self.high && !was
    }

    /// The next sample, 1.0 for full scale.
    pub fn step(&mut self) -> f64 {
        let on = |b: u8| self.controls >> b & 1 != 0;
        let (boom, boom_loud, shell, shell_loud) = (on(0), on(1), on(2), on(3));
        let (revs, motor) = (on(4), on(7));
        if self.noise.due() {
            self.noise.clock();
            let out = self.noise.level > 0.0;
            let gate = self.noise.register >> 11 & 15 != 15;
            self.halves.0 ^= out && !self.last.0;
            self.halves.1 ^= gate && !self.last.1;
            self.last = (out, gate);
        }
        let shot = self.shell.step(shell, self.halves.0);
        let shot = self.shell_amp.step(shell_loud, shot);
        let blast = self.boom.step(boom, self.halves.1);
        let blast = self.boom_amp.step(boom_loud, blast);

        // Revving charges a capacitor slowly; it slows down through a diode, faster.
        let goal = 5.0
            * if revs {
                let r = parallel(SWITCH + 1e3, 4.7e3);
                r / (1e3 + r)
            } else {
                4.7e3 / 5.7e3
            };
        let way = goal - self.speed;
        let r = if way > 0.5 { parallel(100e3, 22e3) } else { 100e3 };
        self.speed += way * (STEP / (r * 10e-6));
        let rose = self.timer();
        if motor {
            if rose {
                let next = |c: u8, first: u8| if c >= 15 { first } else { c + 1 };
                self.counts = (next(self.counts.0, 4), next(self.counts.1, 6));
            }
        } else {
            self.counts = (0, 0);
        }
        let level = |c: u8| f64::from(u8::from(c > 7) + u8::from(c == 15));
        let hum = self.engine.low((level(self.counts.0) + level(self.counts.1)) / 4.0 * 3.4);

        let mixed = (shot / MIX[0] + blast / MIX[1] + hum / MIX[2]) * mix_total();
        let v = self.rest.high(mixed) * VOLT;
        if self.heard() { v } else { 0.0 }
    }
}

impl Stateful for TankSound {
    fn state(&mut self, io: &mut StateIo) {
        self.controls.state(io);
        self.noise.state(io);
        self.halves.state(io);
        self.last.state(io);
        self.shell.cap.state(io);
        self.shell_amp.out.state(io);
        self.boom.cap.state(io);
        self.boom_amp.out.state(io);
        self.speed.state(io);
        self.cap.state(io);
        self.high.state(io);
        self.counts.state(io);
        self.engine.state(io);
        self.rest.state(io);
    }
}

/// Red Baron's crash, machine gun and the squeal of a dive.
#[derive(Clone, Debug)]
pub struct PlaneSound {
    /// The sound register: crash volume on bits 4 to 7, gun on bit 2, squeal on bit 1.
    pub controls: u8,
    noise: Noise,
    crash_clock: i32,
    crash: u8,
    crash_levels: [f64; 16],
    /// The gun's capacitor, 1.0 when charged.
    gun: f64,
    /// The squeal's: it bends the pitch as it charges.
    squeal: f64,
    squeal_high: bool,
    squeal_left: f64,
    rest: Rc,
}

impl PlaneSound {
    /// Silence.
    pub fn new() -> Self {
        // A resistor ladder of the four volume bits.
        let crash_levels = std::array::from_fn(|v| {
            let (mut off, mut on) = (1.0 / (5600.0 + 680.0), 0.0);
            for (b, r) in [8200.0, 3900.0, 2200.0, 1000.0].iter().enumerate() {
                *(if v >> b & 1 != 0 { &mut on } else { &mut off }) += 1.0 / r;
            }
            on / (on + off)
        });
        Self {
            controls: 0,
            noise: Noise::new(12_096_000.0 / 1024.0, NoiseTaps { taps: (0, 14), out: 15 }),
            crash_clock: 0,
            crash: 0,
            crash_levels,
            gun: 1.0,
            squeal: 0.0,
            squeal_high: false,
            squeal_left: 0.0,
            rest: Rc::new(100e3, 0.1e-6),
        }
    }

    /// The next sample, 1.0 for full scale.
    pub fn step(&mut self) -> f64 {
        if self.noise.due() {
            self.noise.clock();
        }
        // The crash hears the noise 330 times a second.
        self.crash_clock -= 330;
        if self.crash_clock <= 0 {
            self.crash_clock += RATE as i32;
            self.crash = if self.noise.register & 1 != 0 { self.controls >> 4 } else { 0 };
        }
        let mut sum = self.crash_levels[usize::from(self.crash)] * 0.35;

        if self.controls & 4 == 0 {
            self.gun = 1.0;
        } else if self.noise.register & 0x8000 == 0 && self.gun > 0.0 {
            self.gun = (self.gun - STEP / 0.032_64).max(0.0);
            sum += (-(1.0 - self.gun) * 8.0).exp() * 0.35;
        }

        if self.controls & 2 == 0 {
            self.squeal = 0.0;
        } else {
            self.squeal = (self.squeal + STEP / 1.017_28).min(1.0);
            // A 555 whose low time grows as the capacitor charges.
            let rate = if self.squeal_high { 2268.0 - 1134.0 * self.squeal } else { 1134.0 };
            self.squeal_left -= rate * STEP;
            if self.squeal_left <= 0.0 {
                self.squeal_left += 1.0;
                self.squeal_high = !self.squeal_high;
            }
        }
        if self.squeal_high {
            sum += 0.40;
        }
        self.rest.high(sum) * 0.5
    }
}

impl Stateful for PlaneSound {
    fn state(&mut self, io: &mut StateIo) {
        self.controls.state(io);
        self.noise.state(io);
        self.crash_clock.state(io);
        self.crash.state(io);
        self.gun.state(io);
        self.squeal.state(io);
        self.squeal_high.state(io);
        self.squeal_left.state(io);
        self.rest.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_stick_and_two_drive_the_same_treads() {
        let mut input = FrameInput::default();
        let mut twin = false;
        let full = 32_767;
        let mut at = |axes: [i16; 4], pads: u16, twin: &mut bool| {
            input.axes[0] = axes;
            input.pads[0] = ArcadePad(pads);
            treads(&input, twin)
        };
        assert_eq!(at([0; 4], 0, &mut twin), [0, 0]);
        assert_eq!(at([0, full, 0, 0], 0, &mut twin), [1, 1]);
        assert_eq!(at([full, 0, 0, 0], 0, &mut twin), [1, -1]);
        assert_eq!(at([-23_000, 23_000, 0, 0], 0, &mut twin), [0, 1]);
        assert_eq!(at([0; 4], ArcadePad::DOWN, &mut twin), [-1, -1]);
        // The right stick makes the left one a tread of its own.
        assert_eq!(at([0, full, 0, -full], 0, &mut twin), [1, -1]);
        assert_eq!(at([0, full, 0, 0], 0, &mut twin), [1, 0]);
        assert_eq!(at([0; 4], 0, &mut twin), [0, 0]);
        assert_eq!(at([0; 4], ArcadePad::UP, &mut twin), [1, 1]);
        assert_eq!(at([0, full, 0, 0], 0, &mut twin), [1, 1]);
    }

    #[test]
    fn the_engine_revs_up_and_stops() {
        let mut s = TankSound::new();
        let mut energy = |controls: u8, s: &mut TankSound| {
            s.controls = controls;
            let mut turns = 0;
            let mut last = 0.0;
            for i in 0..RATE * 3 {
                let v = s.step();
                if i > RATE * 2 && (v > 0.0) != (last > 0.0) {
                    turns += 1;
                }
                last = v;
            }
            turns
        };
        let idle = energy(0xA0, &mut s);
        let revs = energy(0xB0, &mut s);
        assert!(idle > 20 && revs > idle * 5 / 4, "{idle} {revs}");
        assert_eq!(energy(0x20, &mut s), 0);
    }
}
