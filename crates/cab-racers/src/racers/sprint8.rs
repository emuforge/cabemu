//! Atari's Sprint 8 of 1977: a 6800 at 1 MHz, a playfield of 16 by 8 characters with a second map that
//! says where cars collide, sixteen cars (eight driven, eight drones), and discrete motors, crashes and
//! tyres. From MAME 0.289's `atari/sprint8.cpp` (BSD-3-Clause, Stefan Jokisch) and `sprint8_a.cpp`
//! (BSD-3-Clause, Derrick Renaud); the circuits are `cab-golden2`'s parts.

use cab_board::ControlHint;
use cab_board::drive::{self, Drive, Shifter};
use cab_golden2::kit::discrete::{Astable, Mixer, MixerParts, Monostable, Noise, RATE, Rc, k, u};
use cab_rom::LoadedRomSet;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_m6800::{Bus, Cpu, Variant};
use forge_state::{StateIo, Stateful};

use super::machine::{Board, Frame, Machine};
use super::roms::take;
pub use super::sprint8_roms::ROM_SETS as SETS;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput};

/// The board's name.
pub const DRIVER_ID: &str = "sprint8";
/// 11.055 MHz over 11.
const CLOCK: u64 = 1_005_000;
const RATE_HZ: (u64, u64) = (60, 1);
const LINES: u64 = 261;
const WIDTH: usize = 496;
const HEIGHT: usize = 232;

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Atari Sprint 8", create };

/// The first two cars' motors with the crash and tyres, as MAME plays the first of the cabinet's four
/// pairs of speakers.
struct Sound {
    motors: [bool; 2],
    crash: bool,
    screech: bool,
    quiet: bool,
    /// Each motor's speed, its 555s and its filter.
    speeds: [Rc; 2],
    clocks: [Astable; 2],
    pulses: [Monostable; 2],
    filters: [Rc; 2],
    smooth: [Rc; 2],
    noise: Noise,
    squeal: Astable,
    /// The crash's level, which an integrator raises when it starts, and the crash line last sample.
    bang: Rc,
    crashed: bool,
    mixer: Mixer,
    made: u64,
    stream: Stream,
    samples: Vec<i16>,
}

impl Sound {
    fn new() -> Self {
        Self {
            motors: [false; 2],
            crash: false,
            screech: false,
            quiet: true,
            speeds: [Rc::new(k(22.0), u(100.0)), Rc::new(k(22.0), u(100.0))],
            clocks: [
                Astable::new(5.0, k(120.0), 1.0, u(0.22)),
                Astable::new(5.0, k(120.0), 1.0, u(0.22)),
            ],
            pulses: [
                Monostable::new(5.0, k(150.0), u(0.1)),
                Monostable::new(5.0, k(150.0), u(0.1)),
            ],
            filters: [Rc::new(k(330.0), u(0.047)), Rc::new(k(330.0), u(0.047))],
            smooth: [Rc::new(k(18.0), u(0.047)), Rc::new(k(18.0), u(0.047))],
            noise: Noise::new(15_750.0 / 4.0, 16, (10, 15), true, 12),
            squeal: Astable::new(5.0, k(3.3), k(7.5), u(0.1)),
            bang: Rc::new(k(2_700.0), u(0.1)),
            crashed: false,
            mixer: Mixer::new(&MixerParts {
                inputs: &[(k(48.0), 0.0), (k(47.0), 0.0), (k(47.0), 0.0)],
                c_amp: u(0.01),
                gain: 65_500.0 / 8.0,
                ..MixerParts::NONE
            }),
            made: 0,
            stream: Stream::new(u64::from(RATE), DEFAULT_SAMPLE_RATE),
            samples: Vec::with_capacity(1024),
        }
    }

    fn run_to(&mut self, at: u64, speed: u64) {
        let until = (u128::from(at) * 100 / u128::from(speed) * u128::from(RATE)
            / u128::from(CLOCK)) as u64;
        while self.made < until {
            self.made += 1;
            let v = self.step();
            self.samples.push(v.clamp(-32_768.0, 32_767.0) as i16);
        }
    }

    fn step(&mut self) -> f64 {
        let mut motors = [0.0; 2];
        for n in 0..2 {
            // The motor's line, slowly filtered, raises the 555's control voltage.
            let cv = self.speeds[n].low(if self.motors[n] { 3.4 } else { 0.0 }) + 0.7;
            let wave = self.clocks[n].step(true, Some(cv));
            let high = self.pulses[n].step(true, wave.falls().0 > 0);
            // The band-pass after the one-shot.
            let passed = self.filters[n].high(if high { 1.0 } else { 0.0 });
            motors[n] = self.smooth[n].low(passed);
        }
        let noise = self.noise.step(false) && !self.quiet;
        let cv = 3.33 + if noise { 0.5 } else { -0.5 };
        let squeal = self.squeal.step(self.screech, Some(cv));
        let squeal = if self.screech && squeal.high { 2.5 } else { 0.0 };
        // The integrator charges when a crash starts and then falls back.
        if self.crash && !self.crashed {
            self.bang.v = 5.0;
        }
        self.crashed = self.crash;
        let level = self.bang.low(0.0) / 2.0;
        let crash = if noise { level } else { 0.0 };
        if self.quiet {
            return 0.0;
        }
        self.mixer.step(&[(squeal + crash).min(13.5), motors[0], motors[1]])
    }

    fn state(&mut self, io: &mut StateIo) {
        self.motors.state(io);
        self.crash.state(io);
        self.screech.state(io);
        self.quiet.state(io);
        for n in 0..2 {
            self.speeds[n].state(io);
            self.pulses[n].state(io);
            self.filters[n].state(io);
            self.smooth[n].state(io);
        }
        self.noise.state(io);
        self.bang.state(io);
        self.crashed.state(io);
        self.mixer.state(io);
        self.made.state(io);
        self.stream.state(io);
        self.samples.state(io);
    }
}

/// What the 6800 reaches.
struct Main {
    rom: Vec<u8>,
    ram: [u8; 0x100],
    video: [u8; 0x400],
    /// The cars' places across and down, and their codes.
    pos_h: [u8; 16],
    pos_v: [u8; 16],
    pos_d: [u8; 16],
    /// The players' switches as the board reads them, with the wheels' bits.
    players: [u8; 8],
    steering: [u8; 8],
    dips: u8,
    track: bool,
    blank: bool,
    /// The output latch: bit 0 lets the collision interrupt through, bit 5 chooses teams.
    latch: u8,
    collision: u8,
    irq: bool,
    sound: Sound,
    speed: u64,
    now: u64,
}

impl Bus for Main {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x00FF => self.ram[a],
            0x1800..=0x1BFF => self.video[a & 0x3FF],
            0x1C00 => self.collision,
            0x1C01..=0x1C08 => self.players[a - 0x1C01] | self.steering[a - 0x1C01],
            0x1C09 => self.dips,
            0x1C0A => {
                if self.track {
                    0
                } else {
                    2
                }
            }
            0x1C0F => {
                if self.blank {
                    0
                } else {
                    0x80
                }
            }
            0x2000..=0x3FFF | 0xF800..=0xFFFF => self.rom.get(a).copied().unwrap_or(0xFF),
            _ => 0,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x00FF => self.ram[a] = val,
            0x1800..=0x1BFF => self.video[a & 0x3FF] = val,
            0x1C00..=0x1C0F => self.pos_h[a & 15] = val,
            0x1C10..=0x1C1F => self.pos_v[a & 15] = val,
            0x1C20..=0x1C2F => self.pos_d[a & 15] = val,
            0x1D00..=0x1D07 => {
                self.sound.run_to(self.now, self.speed);
                let n = a & 7;
                self.latch = self.latch & !(1 << n) | (val & 1) << n;
                if self.latch & 1 == 0 {
                    self.irq = false;
                }
                let s = &mut self.sound;
                (s.crash, s.screech, s.quiet) =
                    (self.latch & 2 != 0, self.latch & 4 == 0, self.latch & 0x40 != 0);
            }
            0x1E00..=0x1E07 => {
                self.sound.run_to(self.now, self.speed);
                if a & 7 < 2 {
                    self.sound.motors[a & 1] = val & 1 != 0;
                }
            }
            _ => {}
        }
    }
}

struct Sprint8 {
    cpu: Cpu,
    main: Main,
    tiles: Vec<u8>,
    cars: Vec<u8>,
    /// The wheels' counts, what of a step each has turned, and the gear buttons last frame.
    dials: [u8; 8],
    parts: [i32; 8],
    shifted: [bool; 8],
    /// The collision found at the blank, to come as an interrupt at its place in the next frame.
    hit: Option<(u64, u8)>,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut rom = take(set, "maincpu")?;
    rom.resize(0x10000, 0xFF);
    let mut b = Sprint8 {
        cpu: Cpu::new(Variant::M6800),
        main: Main {
            rom,
            ram: [0; 0x100],
            video: [0; 0x400],
            pos_h: [0; 16],
            pos_v: [0; 16],
            pos_d: [0; 16],
            players: [0xE9; 8],
            steering: [0; 8],
            dips: 0xF8,
            track: false,
            blank: false,
            latch: 0,
            collision: 0,
            irq: false,
            sound: Sound::new(),
            speed: 100,
            now: 0,
        },
        tiles: take(set, "tiles")?,
        cars: take(set, "cars")?,
        dials: [0; 8],
        parts: [0; 8],
        shifted: [false; 8],
        hit: None,
    };
    b.reset();
    Ok(Box::new(Machine::new(set.desc, b, config, RATE_HZ, *b"SPR8")))
}

/// The cars' colours: in teams, eight of their own; else red and blue in turn. Then black and white.
const TEAM: [[u8; 3]; 8] = [
    [0xFF, 0x00, 0x00],
    [0x00, 0x00, 0xFF],
    [0xFF, 0xFF, 0x00],
    [0x00, 0xFF, 0x00],
    [0xFF, 0x00, 0xFF],
    [0xE0, 0xC0, 0x70],
    [0x00, 0xFF, 0xFF],
    [0xFF, 0xAA, 0xAA],
];

impl Sprint8 {
    /// A pixel of a character of either layout.
    fn tile_pixel(&self, code: u8, x: usize, y: usize) -> bool {
        let t = usize::from(code & 0x3F);
        let (x, y) = if code & 0x40 != 0 { (15 - x, 7 - y) } else { (x, y) };
        if code & 0x80 == 0 {
            self.tiles[y * 64 + t] >> (x / 2) & 1 != 0
        } else {
            self.tiles[x / 2 * 64 + t] >> (7 - y) & 1 != 0
        }
    }

    /// The playfield at a screen pixel: its colour (0 to 15, 16 black, 17 white) and whether the
    /// collision map is lit there.
    fn playfield(&self, x: usize, y: usize) -> (u8, bool) {
        let y = (y + 24) % 256;
        let index = y / 8 * 32 + x / 16;
        let code = self.main.video[index];
        let lit = self.tile_pixel(code, x % 16, y % 8);
        let color = if code & 0x30 != 0x30 {
            if lit { 17 } else { 16 }
        } else if lit {
            u8::from((index + 1) & 0x10 != 0)
                | u8::from(code & 0x80 != 0) << 1
                | u8::from(index & 0x200 != 0) << 2
        } else {
            16
        };
        (color, lit && code & 0x38 == 0x28)
    }

    /// Car `n`'s pixel at a screen pixel.
    fn car_pixel(&self, n: usize, x: i32, y: i32) -> bool {
        let m = &self.main;
        let code = m.pos_d[n];
        let cx = 496 - (i32::from(m.pos_h[n]) | if code & 0x80 != 0 { 0x100 } else { 0 });
        let cy = i32::from(m.pos_v[n]) - 31;
        let (mut dx, mut dy) = (x - cx, y - cy);
        if !(0..16).contains(&dx) || !(0..8).contains(&dy) {
            return false;
        }
        if code & 0x10 == 0 {
            dx = 15 - dx;
        }
        if code & 0x08 == 0 {
            dy = 7 - dy;
        }
        let tile = usize::from((code ^ 7) & 7);
        let byte = self.cars[tile * 32 + dy as usize * 4 + dx as usize / 4];
        byte >> (dx % 4) & 1 != 0
    }

    fn color(&self, c: u8) -> [u8; 4] {
        let rgb = match c {
            16 => [0, 0, 0],
            17 => [0xFF; 3],
            _ if self.main.latch & 0x20 != 0 => TEAM[usize::from(c & 7)],
            _ => TEAM[usize::from(c & 1)],
        };
        [rgb[0], rgb[1], rgb[2], 0xFF]
    }

    /// The last pixel, in the beam's order, where a car lies on the collision map.
    fn collisions(&self) -> Option<(usize, usize, u8)> {
        let mut last = None;
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                if !self.playfield(x, y).1 {
                    continue;
                }
                if let Some(n) = (0..16).rev().find(|&n| self.car_pixel(n, x as i32, y as i32)) {
                    last = Some((x, y, n as u8));
                }
            }
        }
        last
    }
}

impl Board for Sprint8 {
    fn summary(&self) -> String {
        "Atari Sprint 8: 6800 at 1 MHz, discrete sound".to_string()
    }

    fn run(&mut self, frame: Frame, input: &FrameInput, config: &DriverConfig) {
        let m = &mut self.main;
        for p in 0..8 {
            // The front end has four players; the other four cars are the drones' when no one drives.
            let d = if p < 4 { Drive::read(input, p) } else { Drive::default() };
            self.parts[p] += i32::from(d.steer) * 4;
            let steps = self.parts[p] / 32_767;
            self.parts[p] %= 32_767;
            // The board sees the wheel in sixteenths, the way it last turned and whether it turns.
            let before = self.dials[p] >> 4;
            self.dials[p] = self.dials[p].wrapping_add((steps * 16) as u8);
            let delta = ((self.dials[p] >> 4).wrapping_sub(before) & 15) as i8;
            let delta = (delta << 4) >> 4;
            if delta != 0 {
                m.steering[p] |= 4;
            } else {
                m.steering[p] &= !4;
            }
            if delta < 0 {
                m.steering[p] |= 2;
            } else if delta > 0 {
                m.steering[p] &= !2;
            }
            let shift = d.gear_up || d.gear_down;
            let mut v = m.players[p] & 0x10 | 0xE0;
            if shift && !self.shifted[p] {
                v ^= 0x10;
            }
            self.shifted[p] = shift;
            let coin = p < 4 && input.pads[p].has(ArcadePad::COIN);
            v |= if coin { 0 } else { 1 };
            v |= if d.gas_on() { 0 } else { 8 };
            m.players[p] = v;
        }
        m.track = input.pads[0].has(ArcadePad::BTN3);
        m.dips = if config.dip_a != 0 { config.dip_a } else { 0xF8 };
        // The frame starts at the blank, line 232; a collision found there comes at its place.
        let line = |n: u64| frame.part(CLOCK, n, LINES);
        let hit = self.hit.take();
        m.blank = true;
        let mut at = line(0);
        for n in [LINES - 232, LINES] {
            let end = line(n);
            if let Some((when, car)) = hit.filter(|&(w, _)| w >= at && w < end) {
                self.cpu.run(&mut self.main, when);
                if self.main.latch & 1 != 0 {
                    self.main.collision = car;
                    self.main.irq = true;
                }
            }
            loop {
                self.cpu.set_irq(self.main.irq);
                let before = self.cpu.cycles;
                self.cpu.step(&mut self.main);
                self.main.now = self.cpu.cycles;
                if self.cpu.cycles >= end || before == self.cpu.cycles {
                    break;
                }
            }
            at = end;
            self.main.blank = false;
        }
        let m = &mut self.main;
        m.sound.run_to(m.now, m.speed);
        if let Some((x, y, car)) = self.collisions() {
            let when = frame.part(CLOCK, LINES - 232 + (y as u64 + 24) % LINES, LINES)
                + (x as u64 * (CLOCK / 60 / LINES)) / 512;
            self.hit = Some((when + frame.part(CLOCK, 1, 1) - frame.part(CLOCK, 0, 1), car));
        }
    }

    fn mix(&mut self, _frame: Frame, mixer: &mut AudioMixer) {
        let s = &mut self.main.sound;
        s.stream.push(s.samples.drain(..));
        mixer.mix_stream(&mut s.stream, 1 << 16);
    }

    fn draw(&mut self, rgba: &mut [[u8; 4]]) {
        for (n, px) in rgba.iter_mut().enumerate() {
            let (x, y) = (n % WIDTH, n / WIDTH);
            let mut c = self.playfield(x, y).0;
            for car in 0..16 {
                if self.car_pixel(car, x as i32, y as i32) {
                    c = car as u8;
                }
            }
            *px = self.color(c);
        }
    }

    fn reset(&mut self) {
        let m = &mut self.main;
        (m.ram, m.video) = ([0; 0x100], [0; 0x400]);
        (m.pos_h, m.pos_v, m.pos_d) = ([0; 16], [0; 16], [0; 16]);
        (m.latch, m.collision, m.irq, m.steering) = (0, 0, false, [0; 8]);
        m.sound = Sound::new();
        self.cpu = Cpu::new(Variant::M6800);
        self.cpu.reset(&mut self.main);
        self.hit = None;
    }

    fn set_speed(&mut self, frame: Frame) {
        self.cpu.cycles = frame.part(CLOCK, 0, 1);
        self.main.now = self.cpu.cycles;
        self.main.speed = frame.speed;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        let m = &mut self.main;
        io.bytes(&mut m.ram);
        io.bytes(&mut m.video);
        m.pos_h.state(io);
        m.pos_v.state(io);
        m.pos_d.state(io);
        m.players.state(io);
        m.steering.state(io);
        m.latch.state(io);
        m.collision.state(io);
        m.irq.state(io);
        m.now.state(io);
        m.sound.state(io);
        self.dials.state(io);
        self.parts.state(io);
        self.shifted.state(io);
        let mut hit = self.hit.unwrap_or((u64::MAX, 0));
        hit.0.state(io);
        hit.1.state(io);
        self.hit = (hit.0 != u64::MAX).then_some(hit);
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram)
    }

    fn hints(&self) -> Vec<ControlHint> {
        drive::hints(Shifter::LowHigh, false, &["track select"])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crash_starts_loud_and_fades() {
        let mut s = Sound::new();
        s.quiet = false;
        s.crash = true;
        let loudness = |s: &mut Sound| (0..2_400).map(|_| s.step().abs()).fold(0.0, f64::max);
        let first = loudness(&mut s);
        for _ in 0..40 {
            loudness(&mut s);
        }
        assert!(first > loudness(&mut s) * 4.0 + 1.0);
    }
}
