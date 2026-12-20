//! Atari's Sprint 4 of 1977: a 6502 at 756 kHz, a playfield of 1-bit characters, four cars, and the
//! cars' motors, tyres and crashes from discrete circuits. From MAME 0.289's `atari/sprint4.cpp`
//! (BSD-3-Clause, Stefan Jokisch) and `sprint4_a.cpp` (BSD-3-Clause, Derrick Renaud); the circuits
//! are `cab-golden2`'s parts.

use cab_board::ControlHint;
use cab_board::drive::{self, Drive, Shifter};
use cab_golden2::kit::discrete::{
    CurrentAstable, CurrentParts, Ladder, Mixer, MixerParts, Noise, RATE, Schmitt, TTL, k, m, u,
};
use cab_golden2::kit::mos6502::{self, START, Side};
use cab_rom::LoadedRomSet;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_6502::{Bus, Cpu, Variant};
use forge_state::{StateIo, Stateful};

use super::machine::{Board, Frame, Machine};
use super::roms::take;
pub use super::sprint4_roms::ROM_SETS as SETS;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput};

/// The board's name.
pub const DRIVER_ID: &str = "sprint4";
/// 12.096 MHz over 16.
const CLOCK: u64 = 756_000;
/// 384 by 262 pixels of 6.048 MHz, 16 pixels to a cycle.
const RATE_HZ: (u64, u64) = (6_048_000, 384 * 262);
const LINES: u64 = 262;

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Atari Sprint 4", create };

/// The four motors, the tyres, the crash and the two mixers, a side for each pair of cars.
struct Sound {
    /// Each car's speed, inverted, and its tyres.
    motor: [u8; 4],
    screech: [bool; 4],
    bang: u8,
    /// The game is in attract mode: the motors and the noise stand still.
    quiet: bool,
    speeds: [Ladder; 4],
    vcos: [CurrentAstable; 4],
    /// Each motor's counter: six states and a halver.
    counts: [(u8, bool); 4],
    outs: [Ladder; 4],
    noise: Noise,
    bangs: Ladder,
    tyres: [Schmitt; 4],
    mixers: [Mixer; 2],
    made: u64,
    streams: [Stream; 2],
    out: [Vec<i16>; 2],
}

impl Sound {
    fn new() -> Self {
        // The motors' adjusters, at 35 and 40 of 100 on a logarithmic 250k.
        let r = |at: f64| k(260.0) * (10.0f64 / 260.0).powf(at / 100.0);
        let vco = |at: f64| {
            CurrentAstable::new(CurrentParts {
                v: (5.0, 5.0),
                junction: 0.7,
                r: r(at),
                c: u(0.01),
                r_bias: m(3.3),
                r_gnd: 0.0,
                r_dis: 0.0,
            })
        };
        let motor_res = 1.0 / (3.0 / k(10.0));
        let bang_res = 1.0 / (1.0 / k(8.2) + 1.0 / k(3.9) + 1.0 / k(2.2) + 1.0 / k(1.0));
        let mixer = || {
            Mixer::new(&MixerParts {
                inputs: &[
                    (k(10.0) + motor_res, 0.0),
                    (k(10.0) + motor_res, 0.0),
                    (k(10.0) + bang_res, 0.0),
                    (k(47.0), 0.0),
                    (k(47.0), 0.0),
                ],
                r_f: k(5.0),
                c_amp: u(0.1),
                gain: 30_000.0,
                ..MixerParts::NONE
            })
        };
        let stream = Stream::new(u64::from(RATE), DEFAULT_SAMPLE_RATE);
        Self {
            motor: [15; 4],
            screech: [false; 4],
            bang: 0,
            quiet: true,
            speeds: [0; 4].map(|_| {
                Ladder::new(TTL, &[m(2.2), m(1.0), k(470.0), k(220.0)], (k(68.0), 4.4), 0.0, u(2.2))
            }),
            vcos: [vco(35.0), vco(40.0), vco(35.0), vco(40.0)],
            counts: [(0, false); 4],
            outs: [0; 4].map(|_| {
                Ladder::new(TTL, &[k(10.0), 0.0, k(10.0), k(10.0)], (0.0, 0.0), 0.0, u(0.1))
            }),
            noise: Noise::new(15_750.0 / 4.0, 16, (0, 14), true, 15),
            bangs: Ladder::new(TTL, &[k(8.2), k(3.9), k(2.2), k(1.0)], (0.0, 0.0), 0.0, u(0.1)),
            tyres: [0, 1, 2, 3].map(|n| {
                Schmitt::new(
                    k(1.0),
                    100.0,
                    u(10.0) + u(0.2) * (f64::from(n) - 1.0),
                    (0.9, 1.7, TTL),
                )
            }),
            mixers: [mixer(), mixer()],
            made: 0,
            streams: [stream.clone(), stream],
            out: [Vec::with_capacity(1024), Vec::with_capacity(1024)],
        }
    }

    /// Makes the sound up to cycle `at` of the processor.
    fn run_to(&mut self, at: u64, speed: u64) {
        let until = (u128::from(at) * 100 / u128::from(speed) * u128::from(RATE)
            / u128::from(CLOCK)) as u64;
        while self.made < until {
            self.made += 1;
            self.step();
        }
    }

    fn step(&mut self) {
        let mut motors = [0.0; 4];
        for n in 0..4 {
            let base = self.speeds[n].step(usize::from(15 - self.motor[n]), 0.0);
            let wave = self.vcos[n].step(true, base);
            let (six, half) = &mut self.counts[n];
            for _ in 0..wave.falls().0 {
                // The 7492 counts 0, 1, 2, 4, 5, 6; the halver turns when its first and third
                // outputs stop differing.
                let mixed = |s: u8| (s % 3 == 1) != (s >= 3);
                let was = mixed(*six);
                *six = (*six + 1) % 6;
                *half ^= was && !mixed(*six);
            }
            if self.quiet {
                (*six, *half) = (0, false);
            }
            let count = [0, 1, 2, 4, 5, 6][usize::from(*six)];
            motors[n] = self.outs[n].step(count | usize::from(*half) << 3, 0.0);
        }
        let noise = self.noise.step(false) && !self.quiet;
        let bang = self.bangs.step(if noise { usize::from(self.bang) } else { 0 }, 0.0);
        let mut tyres = [0.0; 4];
        for (n, t) in tyres.iter_mut().enumerate() {
            let squeal = self.tyres[n].step(noise);
            *t = if self.screech[n] && !squeal { TTL } else { 0.0 };
        }
        for (side, out) in self.out.iter_mut().enumerate() {
            let (a, b) = (side * 2, side * 2 + 1);
            let v = self.mixers[side].step(&[motors[a], motors[b], bang, tyres[a], tyres[b]]);
            out.push(v.clamp(-32_768.0, 32_767.0) as i16);
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        self.motor.state(io);
        self.screech.state(io);
        self.bang.state(io);
        self.quiet.state(io);
        for n in 0..4 {
            self.speeds[n].state(io);
            self.vcos[n].state(io);
            self.counts[n].0.state(io);
            self.counts[n].1.state(io);
            self.outs[n].state(io);
            self.tyres[n].state(io);
        }
        self.noise.state(io);
        self.bangs.state(io);
        self.mixers[0].state(io);
        self.mixers[1].state(io);
        self.made.state(io);
        self.streams.state(io);
        self.out.state(io);
        for c in &mut self.counts {
            c.0 %= 6;
        }
    }
}

/// What the 6502 reaches.
struct Main {
    rom: Vec<u8>,
    /// The playfield's codes, with the cars' places and the work RAM at its end.
    video: [u8; 0x400],
    da: u8,
    /// Each wheel's two flip-flops, each lever's gear, and the collisions.
    steer: [(bool, bool); 4],
    gears: [u8; 4],
    collision: [bool; 4],
    ports: Ports,
    /// The blank, as a cycle range of the frame, and an NMI's end.
    blank_from: u64,
    blank_to: u64,
    nmi_until: u64,
    now: u64,
    sound: Sound,
    speed: u64,
}

/// The switches and buttons, active low as the board reads them.
#[derive(Clone, Copy, Debug, Default)]
struct Ports {
    service: bool,
    track: bool,
    gas: [bool; 4],
    coins: u8,
    dip: u8,
}

impl Main {
    fn analog(&self, n: usize) -> bool {
        let car = n / 2;
        if n & 1 == 0 {
            let (a, b) = self.steer[car];
            8 * u8::from(a) + 8 * u8::from(b) > self.da
        } else {
            4 * self.gears[car] > self.da
        }
    }
}

impl Bus for Main {
    fn read(&mut self, address: u16) -> u8 {
        let at = self.now;
        self.now += 1;
        let a = usize::from(address & 0x3FFF);
        let bit = |on: bool| u8::from(on) << 7;
        match a {
            0x2800.. => self.rom[a],
            0x0800..0x1000 => self.video[a & 0x3FF],
            0x1000..0x1800 => {
                let blank = (self.blank_from..self.blank_to).contains(&(at % self.frame_cycles()));
                0x3F | u8::from(!self.ports.service) << 6 | u8::from(!blank) << 7
            }
            0x1800..0x2000 => 0x7F | u8::from(!self.ports.track) << 7,
            _ if a & 0xFF >= 0x80 => self.video[0x380 + (a & 0x7F)],
            _ => match a & 0xE0 {
                0x00 => bit(self.analog(a & 7)),
                0x20 => bit(self.ports.coins >> (a & 7) & 1 != 0),
                0x40 => {
                    let n = a & 7;
                    bit(if n & 1 == 0 { !self.ports.gas[n / 2] } else { self.collision[n / 2] })
                }
                _ => self.ports.dip >> (2 * (a & 3)) & 3,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        let at = self.now;
        self.now += 1;
        let a = usize::from(address & 0x3FFF);
        match a {
            0x0800..0x1000 => self.video[a & 0x3FF] = value,
            _ if a < 0x800 && a & 0xFF >= 0x80 => self.video[0x380 + (a & 0x7F)] = value,
            _ if a < 0x800 => match a & 0xE0 {
                0x00 => {
                    self.sound.run_to(at, self.speed);
                    self.sound.quiet = value & 1 == 0;
                }
                0x20 => self.collision[(a >> 1) & 3] = false,
                0x40 => match a & 6 {
                    0 => self.da = value & 15,
                    2 => {
                        self.sound.run_to(at, self.speed);
                        self.sound.bang = value & 15;
                    }
                    _ => {}
                },
                0x60 => {
                    // The F9334 latch: the start lamps and the tyres.
                    let n = (a >> 1) & 7;
                    if n >= 4 {
                        self.sound.run_to(at, self.speed);
                        self.sound.screech[n - 4] = value & 1 != 0;
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        self.now < self.nmi_until
    }
}

impl Main {
    fn frame_cycles(&self) -> u64 {
        CLOCK * RATE_HZ.1 / RATE_HZ.0
    }
}

impl Side for Main {
    fn now(&self) -> u64 {
        self.now
    }

    fn quiet_until(&self, until: u64) -> u64 {
        until
    }

    fn peek(&self, address: u16) -> Option<u8> {
        let a = usize::from(address & 0x3FFF);
        (a >= 0x2800).then(|| self.rom[a])
    }

    fn pass(&mut self, cycles: u64) {
        self.now += cycles;
    }

    fn set_now(&mut self, at: u64) {
        self.now = at;
    }
}

struct Sprint4 {
    cpu: Cpu,
    main: Main,
    /// The playfield's 256 characters and the 64 cars of 12 by 16, a byte a pixel.
    characters: Vec<u8>,
    cars: Vec<u8>,
    wheels: [u8; 4],
    /// What of a step each wheel has turned, and the gears' buttons last frame.
    parts: [i32; 4],
    shifted: [(bool, bool); 4],
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let nibbles = |name: &str| -> Result<Vec<u8>, String> {
        let r = take(set, name)?;
        let half = r.len() / 2;
        Ok((0..half).map(|i| r[i] & 15 | r[half + i] << 4).collect())
    };
    let rom = nibbles("maincpu")?;
    let pf = nibbles("gfx1")?;
    let characters = (0..pf.len() * 8).map(|i| pf[i / 8] >> (7 - i % 8) & 1).collect();
    let motion = take(set, "gfx2")?;
    let third = motion.len() / 3;
    let mut cars = vec![0; third / 16 * 12 * 16];
    for tile in 0..third / 16 {
        for y in 0..16 {
            for x in 0..12 {
                let byte = motion[(x / 4) * third + tile * 16 + y];
                // The low nibble, its lowest bit leftmost.
                cars[(tile * 16 + y) * 12 + x] = byte >> (x % 4) & 1;
            }
        }
    }
    let mut b = Sprint4 {
        cpu: Cpu::new(Variant::Nmos),
        main: Main {
            rom,
            video: [0; 0x400],
            da: 0,
            steer: [(false, false); 4],
            gears: [1; 4],
            collision: [false; 4],
            ports: Ports::default(),
            blank_from: 0,
            blank_to: 0,
            nmi_until: 0,
            now: START,
            sound: Sound::new(),
            speed: 100,
        },
        characters,
        cars,
        wheels: [0; 4],
        parts: [0; 4],
        shifted: [(false, false); 4],
    };
    b.reset();
    Ok(Box::new(Machine::new(set.desc, b, config, RATE_HZ, *b"SPR4")))
}

/// The palette: black, peach, violet, green, blue and white.
const COLORS: [[u8; 4]; 5] = [
    [0xFC, 0xDF, 0x80, 0xFF],
    [0xF0, 0x00, 0xF0, 0xFF],
    [0x00, 0xF0, 0x0F, 0xFF],
    [0x30, 0x4F, 0xFF, 0xFF],
    [0xFF, 0xFF, 0xFF, 0xFF],
];

impl Sprint4 {
    fn controls(&mut self, input: &FrameInput, config: &DriverConfig) {
        let m = &mut self.main;
        let mut coins = 0xFF;
        for p in 0..4 {
            let d = Drive::read(input, p);
            // Up to two steps a frame of the wheel at full lock.
            self.parts[p] += i32::from(d.steer) * 2;
            let steps = self.parts[p] / 32_767;
            self.parts[p] %= 32_767;
            self.wheels[p] = self.wheels[p].wrapping_add(steps as u8);
            let wheel = self.wheels[p];
            if steps != 0 {
                m.steer[p].1 = steps > 0;
            }
            m.steer[p].0 = wheel >> 4 & 1 != 0;
            let (up, down) = (d.gear_up, d.gear_down);
            if up && !self.shifted[p].0 {
                m.gears[p] = (m.gears[p] + 1).min(4);
            }
            if down && !self.shifted[p].1 {
                m.gears[p] = m.gears[p].saturating_sub(1).max(1);
            }
            self.shifted[p] = (up, down);
            m.ports.gas[p] = d.gas_on();
            let pad = input.pads[p];
            if pad.has(ArcadePad::COIN) {
                coins &= !(1 << (p * 2));
            }
            if pad.has(ArcadePad::START) {
                coins &= !(2 << (p * 2));
            }
        }
        m.ports.coins = coins;
        m.ports.service = input.service_active || input.pads[0].has(ArcadePad::TEST);
        m.ports.track = input.pads[0].has(ArcadePad::BTN3);
        m.ports.dip = if config.dip_a != 0 { config.dip_a } else { 0xBF };
    }

    fn collisions(&mut self) {
        for car in 0..4 {
            let m = &self.main;
            let (x, y) = (
                i32::from(m.video[0x390 + car * 2]) - 15,
                i32::from(m.video[0x398 + car * 2]) - 15,
            );
            let code =
                usize::from(m.video[0x399 + car * 2] >> 3) | if car & 1 != 0 { 32 } else { 0 };
            'car: for row in 0..16 {
                for col in 0..12 {
                    let (px, py) = (x + col, y + row);
                    if !(0..256).contains(&px) || !(0..224).contains(&py) {
                        continue;
                    }
                    if self.cars[(code * 16 + row as usize) * 12 + col as usize] == 0 {
                        continue;
                    }
                    if self.playfield(px as usize, py as usize).is_some() {
                        self.main.collision[car] = true;
                        break 'car;
                    }
                }
            }
        }
    }

    /// The playfield's colour at a pixel, or `None` for black.
    fn playfield(&self, x: usize, y: usize) -> Option<usize> {
        let code = self.main.video[y / 8 * 32 + x / 8];
        let (tile, color) = if code & 0x30 == 0x30 {
            (code & !0x40, usize::from(code >> 6 ^ 3))
        } else {
            (code, 4)
        };
        (self.characters[usize::from(tile) * 64 + y % 8 * 8 + x % 8] != 0).then_some(color)
    }
}

impl Board for Sprint4 {
    fn summary(&self) -> String {
        "Atari Sprint 4: 6502 at 756 kHz, discrete sound".to_string()
    }

    fn run(&mut self, frame: Frame, input: &FrameInput, config: &DriverConfig) {
        self.controls(input, config);
        let start = frame.part(CLOCK, 0, 1);
        let line = |n: u64| frame.part(CLOCK, n, LINES);
        // The frame starts at the blank, line 224; the NMIs come at lines 32, 96, 160 and 224.
        let per = self.main.frame_cycles();
        self.main.blank_from = 0;
        self.main.blank_to = (line(LINES - 224) - start) % per;
        self.collisions();
        for (n, &pos) in [0u64, 64, 128, 192].iter().enumerate() {
            let _ = n;
            let at = line(pos);
            mos6502::run(crate::trace::MAIN, &mut self.cpu, &mut self.main, at);
            if !self.main.ports.service {
                self.main.nmi_until = self.main.now + 4;
            }
        }
        mos6502::run(crate::trace::MAIN, &mut self.cpu, &mut self.main, line(LINES));
        let m = &mut self.main;
        m.sound.run_to(m.now, m.speed);
        for car in 0..4 {
            m.sound.motor[car] = m.video[0x391 + car * 2] & 15;
        }
    }

    fn mix(&mut self, _frame: Frame, mixer: &mut AudioMixer) {
        let s = &mut self.main.sound;
        for (stream, out) in s.streams.iter_mut().zip(&mut s.out) {
            stream.push(out.drain(..));
        }
        mixer.mix_stereo_streams(&mut s.streams, 1 << 16);
    }

    fn draw(&mut self, rgba: &mut [[u8; 4]]) {
        for (n, px) in rgba.iter_mut().enumerate() {
            let (x, y) = (n % 256, n / 256);
            *px = self.playfield(x, y).map_or([0, 0, 0, 0xFF], |c| COLORS[c]);
        }
        let m = &self.main;
        for car in 0..4 {
            let (x, y) = (
                i32::from(m.video[0x390 + car * 2]) - 15,
                i32::from(m.video[0x398 + car * 2]) - 15,
            );
            let color = if m.video[0x391 + car * 2] & 0x80 != 0 { 4 } else { car };
            let code =
                usize::from(m.video[0x399 + car * 2] >> 3) | if car & 1 != 0 { 32 } else { 0 };
            for row in 0..16 {
                for col in 0..12 {
                    let (px, py) = (x + col, y + row);
                    if (0..256).contains(&px)
                        && (0..224).contains(&py)
                        && self.cars[(code * 16 + row as usize) * 12 + col as usize] != 0
                    {
                        rgba[py as usize * 256 + px as usize] = COLORS[color];
                    }
                }
            }
        }
    }

    fn reset(&mut self) {
        let m = &mut self.main;
        m.video = [0; 0x400];
        (m.da, m.steer, m.gears, m.collision) = (0, [(false, false); 4], [1; 4], [false; 4]);
        m.nmi_until = 0;
        m.sound = Sound::new();
        self.cpu = Cpu::new(Variant::Nmos);
        self.cpu.reset();
    }

    fn set_speed(&mut self, frame: Frame) {
        self.main.now = frame.part(CLOCK, 0, 1).max(START);
        self.main.speed = frame.speed;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        let m = &mut self.main;
        io.bytes(&mut m.video);
        m.da.state(io);
        for (a, b) in &mut m.steer {
            a.state(io);
            b.state(io);
        }
        m.gears.state(io);
        m.collision.state(io);
        m.nmi_until.state(io);
        m.now.state(io);
        m.sound.state(io);
        self.wheels.state(io);
        self.parts.state(io);
        for (a, b) in &mut self.shifted {
            a.state(io);
            b.state(io);
        }
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.video[0x380..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        let mut h = drive::hints(Shifter::UpDown, false, &["track select"]);
        h.retain(|&(k, _)| k != "X");
        h.push(("X", "track select"));
        h
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_motors_are_silent_in_attract_mode_and_hum_when_a_game_runs() {
        let mut s = Sound::new();
        s.motor = [8; 4];
        for _ in 0..4_800 {
            s.step();
        }
        let quiet = s.out[0].iter().map(|&v| i32::from(v).abs()).max().unwrap_or(0);
        s.quiet = false;
        s.out[0].clear();
        for _ in 0..4_800 {
            s.step();
        }
        let loud = s.out[0].iter().map(|&v| i32::from(v).abs()).max().unwrap_or(0);
        assert!(loud > quiet * 4 + 100, "{quiet} {loud}");
    }
}
