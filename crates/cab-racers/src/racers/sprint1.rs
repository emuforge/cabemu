//! Atari's Sprint 1 of 1978 (Kee Games): a 6502 at 756 kHz, a playfield of 16 by 8 characters, four cars
//! (one driven, three drones), and the motor, tyres and crashes from discrete circuits. From MAME 0.289's
//! `atari/sprint2.cpp` (BSD-3-Clause, Mike Balfour) and `sprint2_a.cpp` (BSD-3-Clause, Hans
//! Andersson); the circuits are `cab-golden2`'s parts.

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
pub use super::sprint1_roms::ROM_SETS as SETS;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput};

/// The board's name.
pub const DRIVER_ID: &str = "sprint1";
/// 12.096 MHz over 16.
const CLOCK: u64 = 756_000;
/// 768 by 262 pixels of 12.096 MHz.
const RATE_HZ: (u64, u64) = (12_096_000, 768 * 262);
const LINES: u64 = 262;
const WIDTH: usize = 512;

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Atari Sprint 1", create };

/// The motor, the tyres and the crash.
struct Sound {
    /// The motor's speed, inverted, the crash's volume and the tyres.
    motor: u8,
    crash: u8,
    skid: bool,
    /// The attract mode holds the motor's counters.
    quiet: bool,
    speed: Ladder,
    vco: CurrentAstable,
    /// The 7492's last three outputs, counting 0, 1, 2, 4, 5, 6, and its first.
    count: u8,
    first: bool,
    out: Ladder,
    noise: Noise,
    bang: Ladder,
    tyres: Schmitt,
    mixer: Mixer,
    made: u64,
    stream: Stream,
    samples: Vec<i16>,
}

impl Sound {
    fn new() -> Self {
        // The motor's adjuster at 30 of 100 on a logarithmic 250k.
        let r = k(260.0) * (10.0f64 / 260.0).powf(0.3);
        Self {
            motor: 15,
            crash: 0,
            skid: false,
            quiet: true,
            speed: Ladder::new(
                TTL,
                &[m(2.2), m(1.0), k(470.0), k(220.0)],
                (k(68.0), 4.4),
                0.0,
                u(10.0),
            ),
            vco: CurrentAstable::new(CurrentParts {
                v: (5.0, 5.0),
                junction: 0.7,
                r,
                c: u(0.01),
                r_bias: m(3.3),
                r_gnd: 0.0,
                r_dis: 0.0,
            }),
            count: 0,
            first: false,
            out: Ladder::new(TTL, &[k(10.0), k(10.0), 0.0, k(10.0)], (0.0, 0.0), 0.0, u(0.1)),
            noise: Noise::new(15_750.0 / 4.0, 16, (0, 14), true, 15),
            bang: Ladder::new(TTL, &[k(8.2), k(3.9), k(2.2), k(1.0)], (0.0, 0.0), 0.0, u(0.1)),
            tyres: Schmitt::new(k(1.0), 100.0, u(10.0), (0.9, 1.7, TTL)),
            mixer: Mixer::new(&MixerParts {
                inputs: &[(k(13.3333), 0.0), (k(10.5456), 0.0), (k(33.0), 0.0)],
                r_f: k(5.0),
                c_amp: u(0.1),
                gain: 30_000.0,
                ..MixerParts::NONE
            }),
            made: 0,
            stream: Stream::new(u64::from(RATE), DEFAULT_SAMPLE_RATE),
            samples: Vec::with_capacity(1024),
        }
    }

    /// Makes the sound up to cycle `at` of the processor.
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
        const COUNTS: [u8; 6] = [0, 1, 2, 4, 5, 6];
        let base = self.speed.step(usize::from(15 - self.motor), 0.0);
        let wave = self.vco.step(true, base);
        for _ in 0..wave.falls().0 {
            // The first output turns when the xor of the second and fourth falls.
            let edge = |c: u8| (c & 1 != 0) != (c & 4 != 0);
            let i = COUNTS.iter().position(|&c| c == self.count).unwrap_or(0);
            let next = COUNTS[(i + 1) % 6];
            if edge(self.count) && !edge(next) {
                self.first = !self.first;
            }
            self.count = next;
        }
        if self.quiet {
            (self.count, self.first) = (0, false);
        }
        let motor = self.out.step(usize::from(self.count) << 1 | usize::from(self.first), 0.0);
        let noise = self.noise.step(false);
        let crash = self.bang.step(if noise { usize::from(self.crash) } else { 0 }, 0.0);
        let squeal = self.tyres.step(noise);
        let tyres = if self.skid && !squeal { TTL } else { 0.0 };
        self.mixer.step(&[motor, crash, tyres])
    }

    fn state(&mut self, io: &mut StateIo) {
        self.motor.state(io);
        self.crash.state(io);
        self.skid.state(io);
        self.quiet.state(io);
        self.speed.state(io);
        self.vco.state(io);
        self.count.state(io);
        self.first.state(io);
        self.out.state(io);
        self.noise.state(io);
        self.bang.state(io);
        self.tyres.state(io);
        self.mixer.state(io);
        self.made.state(io);
        self.stream.state(io);
        self.samples.state(io);
    }
}

/// What the 6502 reaches.
struct Main {
    rom: Vec<u8>,
    video: [u8; 0x400],
    /// The output latch's eight bits.
    latch: u8,
    steering: [u8; 2],
    gear: u8,
    collision: [u8; 2],
    /// Active low: gas 0x08, service 0x10, start 0x20; the coins at 0x40 and 0x80.
    buttons: u8,
    coins: u8,
    dip: u8,
    /// The cycle at which the frame, which starts at line 224, began, and the NMI's end.
    frame_start: u64,
    nmi_until: u64,
    now: u64,
    speed: u64,
    sound: Sound,
}

impl Main {
    fn line(&self, at: u64) -> u64 {
        let per = CLOCK * RATE_HZ.1 / RATE_HZ.0;
        ((at.saturating_sub(self.frame_start)) * LINES / per + 224) % LINES
    }
}

impl Bus for Main {
    fn read(&mut self, address: u16) -> u8 {
        let at = self.now;
        self.now += 1;
        let a = usize::from(address & 0x3FFF);
        let bit = |v: u8, n: usize| (v >> (n & 7) & 1) << 7;
        match a {
            0x2000.. => self.rom[a],
            0x0000..0x0400 => self.video[0x380 + (a & 0x7F)],
            0x0400..0x0800 => self.video[a & 0x3FF],
            0x0818..0x0820 => 0,
            0x0828..0x0830 => {
                let mut v = self.buttons;
                if self.gear <= 3 {
                    v &= !(1 << (self.gear - 1));
                }
                bit(v, a)
            }
            0x0830..0x0838 => (self.dip << (2 * ((a & 3) ^ 3))) & 0xC0,
            0x0840..0x0880 => self.coins,
            0x0880..0x08C0 => self.steering[0],
            0x08C0..0x0900 => self.steering[1],
            0x0C00..0x1000 => {
                let line = self.line(at);
                u8::from(self.latch & 1 != 0) << 4
                    | u8::from(line == 261) << 5
                    | u8::from(line >= 224) << 6
                    | u8::from(line >= 131) << 7
            }
            0x1000..0x1400 => self.collision[0],
            0x1400..0x1800 => self.collision[1],
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        let at = self.now;
        self.now += 1;
        let a = usize::from(address & 0x3FFF);
        let _ = value;
        match a {
            0x0000..0x0400 => self.video[0x380 + (a & 0x7F)] = value,
            0x0400..0x0800 => self.video[a & 0x3FF] = value,
            0x0C00..0x0C80 => {
                self.sound.run_to(at, self.speed);
                let n = (a >> 4) & 7;
                self.latch = self.latch & !(1 << n) | u8::from(a & 1 != 0) << n;
                self.sound.quiet = self.latch & 1 != 0;
                self.sound.skid = self.latch & 2 != 0;
            }
            0x0D00..0x0D80 => self.collision[0] = 0,
            0x0D80..0x0E00 => self.collision[1] = 0,
            0x0E00..0x0E80 => self.steering[0] |= 0x80,
            0x0E80..0x0F00 => self.steering[1] |= 0x80,
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        self.now < self.nmi_until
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
        (a >= 0x2000).then(|| self.rom[a])
    }

    fn pass(&mut self, cycles: u64) {
        self.now += cycles;
    }

    fn set_now(&mut self, at: u64) {
        self.now = at;
    }
}

struct Sprint1 {
    cpu: Cpu,
    main: Main,
    /// The 64 characters of 8 by 8 (shown twice as wide) and the 32 cars of 16 by 8, a byte a pixel.
    characters: Vec<u8>,
    cars: Vec<u8>,
    /// The wheel's count, what of a step it has turned, and the gear buttons last frame.
    dial: u8,
    part: i32,
    shifted: (bool, bool),
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let nibbles = |name: &str| -> Result<Vec<u8>, String> {
        let r = take(set, name)?;
        let half = r.len() / 2;
        Ok((0..half).map(|i| r[i] & 15 | r[half + i] << 4).collect())
    };
    let tiles = nibbles("tiles")?;
    let characters = (0..tiles.len() * 8).map(|i| tiles[i / 8] >> (7 - i % 8) & 1).collect();
    let sprites = nibbles("sprites")?;
    // A car's row is two bytes, each with its lowest bit leftmost.
    let cars = (0..sprites.len() * 8).map(|i| sprites[i / 8] >> (i % 8) & 1).collect();
    let mut b = Sprint1 {
        cpu: Cpu::new(Variant::Nmos),
        main: Main {
            rom: take(set, "maincpu")?,
            video: [0; 0x400],
            latch: 0,
            steering: [0; 2],
            gear: 1,
            collision: [0; 2],
            buttons: 0x3F,
            coins: 0xC0,
            dip: 0,
            frame_start: 0,
            nmi_until: 0,
            now: START,
            speed: 100,
            sound: Sound::new(),
        },
        characters,
        cars,
        dial: 0,
        part: 0,
        shifted: (false, false),
    };
    b.reset();
    Ok(Box::new(Machine::new(set.desc, b, config, RATE_HZ, *b"SPR1")))
}

/// The grey levels: black, dark, light and white.
const GREYS: [u8; 4] = [0x00, 0x5B, 0xA4, 0xFF];

impl Sprint1 {
    /// The playfield's grey at a pixel of the 512-wide picture.
    fn playfield(&self, x: usize, y: usize) -> u8 {
        let code = self.main.video[y / 8 * 32 + x / 16];
        let lit = self.characters[usize::from(code & 0x3F) * 64 + y % 8 * 8 + x % 16 / 2] != 0;
        match (lit, code & 0x80 != 0) {
            (false, _) => 1,
            (true, false) => 0,
            (true, true) => 3,
        }
    }

    fn car(&self, n: usize) -> (usize, i32, i32) {
        let v = &self.main.video;
        let code = usize::from(v[0x399 + 2 * n] >> 3);
        (code, 2 * (248 - i32::from(v[0x390 + n])), 248 - i32::from(v[0x398 + 2 * n]))
    }

    fn car_pixel(&self, n: usize, x: i32, y: i32) -> bool {
        let (code, cx, cy) = self.car(n);
        let (dx, dy) = (x - cx, y - cy);
        (0..16).contains(&dx)
            && (0..8).contains(&dy)
            && self.cars[(code % 32) * 128 + dy as usize * 16 + dx as usize] != 0
    }

    /// The two driven cars' collisions: bit 6 with a black pixel or another car, bit 7 with white.
    fn collisions(&mut self) {
        for i in 0..2 {
            let (_, cx, cy) = self.car(i);
            let mut hit = 0;
            for y in cy..cy + 8 {
                for x in cx..cx + 16 {
                    if !(0..WIDTH as i32).contains(&x)
                        || !(0..224).contains(&y)
                        || !self.car_pixel(i, x, y)
                    {
                        continue;
                    }
                    let other = (0..4).any(|j| j != i && self.car_pixel(j, x, y));
                    hit |= match (other, self.playfield(x as usize, y as usize)) {
                        (true, _) | (false, 0) => 0x40,
                        (false, 3) => 0x80,
                        _ => 0,
                    };
                }
            }
            self.main.collision[i] |= hit;
        }
    }

    fn controls(&mut self, input: &FrameInput, config: &DriverConfig) {
        let d = Drive::read(input, 0);
        let m = &mut self.main;
        self.part += i32::from(d.steer) * 4;
        let steps = self.part / 32_767;
        self.part %= 32_767;
        if steps != 0 {
            self.dial = self.dial.wrapping_add(steps as u8);
            m.steering[0] = if steps > 0 { 0x40 } else { 0 };
        }
        let (up, down) = (d.gear_up, d.gear_down);
        if up && !self.shifted.0 {
            m.gear = (m.gear + 1).min(4);
        }
        if down && !self.shifted.1 {
            m.gear = m.gear.saturating_sub(1).max(1);
        }
        self.shifted = (up, down);
        let pad = input.pads[0];
        let service = input.service_active || pad.has(ArcadePad::TEST);
        let low = |on: bool, bit: u8| if on { 0 } else { bit };
        m.buttons = 0x07
            | low(d.gas_on(), 0x08)
            | low(service, 0x10)
            | low(pad.has(ArcadePad::START), 0x20);
        m.coins =
            low(pad.has(ArcadePad::COIN), 0x40) | low(input.pads[1].has(ArcadePad::COIN), 0x80);
        m.dip = config.dip_a;
    }
}

impl Board for Sprint1 {
    fn summary(&self) -> String {
        "Atari Sprint 1: 6502 at 756 kHz, discrete sound".to_string()
    }

    fn run(&mut self, frame: Frame, input: &FrameInput, config: &DriverConfig) {
        self.controls(input, config);
        // The frame starts at the blank, line 224, with the NMI unless the service switch holds it.
        self.main.frame_start = frame.part(CLOCK, 0, 1);
        self.collisions();
        let m = &mut self.main;
        m.sound.run_to(m.now, m.speed);
        m.sound.motor = m.video[0x394] & 15;
        m.sound.crash = m.video[0x396] & 15;
        if frame.index > 0 && m.buttons & 0x10 != 0 {
            m.nmi_until = m.now + 4;
        }
        mos6502::run(crate::trace::MAIN, &mut self.cpu, &mut self.main, frame.part(CLOCK, 1, 1));
        let m = &mut self.main;
        m.sound.run_to(m.now, m.speed);
    }

    fn mix(&mut self, _frame: Frame, mixer: &mut AudioMixer) {
        let s = &mut self.main.sound;
        s.stream.push(s.samples.drain(..));
        mixer.mix_stream(&mut s.stream, 1 << 16);
    }

    fn draw(&mut self, rgba: &mut [[u8; 4]]) {
        const CARS: [u8; 4] = [3, 0, 2, 2];
        for (n, px) in rgba.iter_mut().enumerate() {
            let (x, y) = (n % WIDTH, n / WIDTH);
            let mut grey = self.playfield(x, y);
            for (car, &shade) in CARS.iter().enumerate() {
                if self.car_pixel(car, x as i32, y as i32) {
                    grey = shade;
                }
            }
            let g = GREYS[usize::from(grey)];
            *px = [g, g, g, 0xFF];
        }
    }

    fn reset(&mut self) {
        let m = &mut self.main;
        m.video = [0; 0x400];
        (m.latch, m.steering, m.gear, m.collision, m.nmi_until) = (0, [0; 2], 1, [0; 2], 0);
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
        m.latch.state(io);
        m.steering.state(io);
        m.gear.state(io);
        m.gear = m.gear.clamp(1, 4);
        m.collision.state(io);
        m.nmi_until.state(io);
        m.now.state(io);
        m.sound.state(io);
        self.dial.state(io);
        self.part.state(io);
        self.shifted.0.state(io);
        self.shifted.1.state(io);
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.video[0x380..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        drive::hints(Shifter::UpDown, false, &[])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_motor_hums_only_out_of_attract_mode() {
        let mut s = Sound::new();
        s.motor = 6;
        let peak = |s: &mut Sound| (0..4_800).map(|_| s.step().abs()).fold(0.0, f64::max);
        let quiet = peak(&mut s);
        s.quiet = false;
        assert!(peak(&mut s) > quiet * 2.0 + 100.0);
    }
}
