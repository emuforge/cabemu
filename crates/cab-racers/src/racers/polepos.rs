//! Namco's Pole Position board: a Z80 and two Z8002 at 3.072 MHz on shared video RAM, with the
//! [I/O chips](super::namco_io) behind the Namco 06XX. From MAME 0.289's `namco/polepos.cpp`
//! (BSD-3-Clause, Ernesto Corvi, Juergen Buchmueller, Alex Pasadyn, Aaron Giles and Nicola
//! Salmoria) and `devices/machine/adc0804.cpp` (BSD-3-Clause, AJR).

use cab_board::ControlHint;
use cab_board::drive::{self, Drive, LowHigh, Shifter};
use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};

use super::machine::{Board, Frame, Machine};
use super::namco_io::{NamcoIo, Pins};
use super::polepos_sound::{RATE as SOUND, Sound};
use super::polepos_video::{RAM, Registers, Video};
use super::roms::{name_in, take, words};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput};

/// The board's identifier.
pub const DRIVER_ID: &str = "namco_polepos";
/// The three CPUs' clock: 24.576 MHz / 8.
const CLOCK: u64 = 3_072_000;
/// Pixels a second over those of a frame.
const RATE: (u64, u64) = (6_144_000, 384 * 264);
const LINES: u64 = 264;
/// The line at which a frame starts, with its vertical blank.
const BLANK: u64 = 240;
/// The first visible line, where the blank ends.
const TOP: u64 = 16;

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Namco Pole Position", create };

/// The board's sets.
pub use super::polepos_roms::ROM_SETS as SETS;

/// Battery-backed RAM at the start of the Z80's own, and all of it.
const KEPT: usize = 0x800;
const OWN: usize = 0xC00;

/// What the CPUs share.
struct Shared {
    ram: Box<[u16; RAM]>,
    regs: Registers,
    /// The vertical blank interrupts the Z8002s.
    blank_irq: bool,
}

/// The pedals' converter, an ADC0804.
#[derive(Clone, Copy, Debug, Default)]
struct Adc {
    /// When the conversion ends, 0 for none, and whether its end was not read yet.
    ends: u64,
    ready: bool,
    value: u8,
    /// The accelerator and not the brake is connected.
    gas: bool,
    pedals: [u8; 2],
}

forge_state::state_struct!(Adc { ends, ready, value, gas, pedals });

impl Adc {
    /// 74 cycles of the converter, whose clock is an eighth of the CPU's.
    const TAKES: u64 = 74 * 8;

    fn look(&mut self, at: u64) {
        if self.ends != 0 && self.ends <= at {
            self.ends = 0;
            self.ready = true;
            self.value = self.pedals[usize::from(self.gas)];
        }
    }
}

/// The Z80's side of the board.
struct Main {
    ram: Box<[u8; OWN]>,
    adc: Adc,
    io: NamcoIo,
    /// The interrupt from the beam, and its enable.
    irq: bool,
    irq_on: bool,
    /// The Z8002s run.
    running: [bool; 2],
    /// Frames since the watchdog was fed.
    hungry: u8,
}

struct MainBus<'a> {
    rom: &'a [u8],
    main: &'a mut Main,
    shared: &'a mut Shared,
    sound: &'a mut Sound,
    subs: &'a mut [Sub; 2],
    frame: Frame,
    /// The cycles at which the frame's line 0 and line 128 start: the beam is in the upper half
    /// between them.
    half: (u64, u64),
}

impl MainBus<'_> {
    /// Makes the sound up to cycle `at`, before something of it changes.
    fn sound_to(&mut self, at: u64) {
        let until = self.frame.on_chip(at, CLOCK, u64::from(SOUND));
        self.sound.run(until, &mut self.main.io);
    }

    fn set_latch(&mut self, bit: u16, on: bool, at: u64) {
        match bit {
            0 => {
                self.main.irq_on = on;
                self.main.irq &= on;
            }
            1 => {
                self.sound_to(at);
                self.main.io.set_running(on);
            }
            2 => {
                self.sound_to(at);
                self.sound.set_on(on);
            }
            3 => {
                self.main.adc.look(at);
                self.main.adc.gas = on;
            }
            4 | 5 => {
                let n = usize::from(bit - 4);
                if on && !self.main.running[n] {
                    self.subs[n].start(self.shared, at);
                }
                self.main.running[n] = on;
            }
            6 => {
                let sw = &mut self.main.io.pins.switches;
                *sw = *sw & !4 | u8::from(on) << 2;
            }
            _ => self.shared.regs.color = on,
        }
    }
}

impl forge_z80::Bus for MainBus<'_> {
    #[inline]
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        match self.rom.get(usize::from(address)) {
            Some(&v) => v,
            None => self.read(address, at),
        }
    }

    #[inline]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0x0000..=0x2FFF => self.rom[a],
            0x3000..=0x3FFF => self.main.ram[a & 0x7FF],
            0x4000..=0x57FF => self.shared.ram[a - 0x4000] as u8,
            0x8000..=0x8FFF if a & 0x3FF >= 0x3C0 => self.sound.register(a),
            0x8000..=0x8FFF => self.main.ram[KEPT | a & 0x3FF],
            0x9000..=0x9FFF if a & 0x100 == 0 => self.main.io.data(),
            0x9000..=0x9FFF => self.main.io.control(),
            0xA000..=0xAFFF if a & 0x300 == 0 => {
                self.main.adc.look(at);
                let upper = (self.half.0..self.half.1).contains(&at);
                0xFF ^ u8::from(!upper) << 1 ^ u8::from(self.main.adc.ready) << 3
            }
            _ => 0,
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0x3000..=0x3FFF => self.main.ram[a & 0x7FF] = value,
            0x4000..=0x57FF => {
                let word = &mut self.shared.ram[a - 0x4000];
                *word = *word & 0xFF00 | u16::from(value);
            }
            0x8000..=0x8FFF if a & 0x3FF >= 0x3C0 => {
                if self.sound.register(a) != value {
                    self.sound_to(at);
                    self.sound.set_register(a, value);
                }
            }
            0x8000..=0x8FFF => self.main.ram[KEPT | a & 0x3FF] = value,
            0x9000..=0x9FFF if a & 0x100 == 0 => {
                self.sound_to(at);
                self.main.io.set_data(value);
            }
            0x9000..=0x9FFF => self.main.io.set_control(value, at),
            0xA000..=0xAFFF => match a >> 8 & 3 {
                0 => self.set_latch(address & 7, value & 1 != 0, at),
                1 => self.main.hungry = 0,
                2 => {
                    self.sound_to(at);
                    self.sound.set_engine_fine(value);
                }
                _ => {
                    self.sound_to(at);
                    self.sound.set_engine_coarse(value);
                }
            },
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, at: u64) -> u8 {
        self.main.adc.look(at);
        self.main.adc.ready = false;
        self.main.adc.value
    }

    fn output(&mut self, _port: u16, _value: u8, at: u64) -> u32 {
        let adc = &mut self.main.adc;
        adc.look(at);
        adc.ready = false;
        if adc.ends == 0 {
            adc.ends = at + Adc::TAKES;
        }
        0
    }

    #[inline]
    fn int(&mut self, _at: u64) -> bool {
        self.main.irq
    }

    #[inline]
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.main.irq { at } else { u64::MAX }
    }

    #[inline]
    fn nmi(&mut self, at: u64) -> bool {
        self.main.io.take_nmi(at)
    }

    #[inline]
    fn next_nmi(&mut self, at: u64) -> u64 {
        self.main.io.next().max(at)
    }
}

/// Pole Position II's multiplier, which the first Z8002 reads a step behind.
#[derive(Clone, Copy, Debug, Default)]
struct Multiplier {
    signed: i8,
    unsigned: u8,
    product: i16,
}

forge_state::state_struct!(Multiplier { signed, unsigned, product });

impl Multiplier {
    fn read(&mut self, address: u16) -> u16 {
        let word = address >> 1;
        let half = if word & 0x100 == 0 {
            self.signed = word as i8;
            self.product as u8
        } else {
            self.unsigned = word as u8;
            let half = (self.product >> 8) as u8;
            self.product = i16::from(self.signed).wrapping_mul(i16::from(self.unsigned));
            half
        };
        u16::from(half) * 0x0101
    }
}

/// A Z8002 with its program.
struct Sub {
    cpu: forge_z8000::Cpu,
    rom: Vec<u16>,
    multiplier: Option<Multiplier>,
}

impl Sub {
    /// The reset line goes high at cycle `at`.
    fn start(&mut self, shared: &mut Shared, at: u64) {
        self.cpu.set_cycles(at);
        let mut bus = SubBus {
            rom: &self.rom,
            shared,
            multiplier: self.multiplier.as_mut(),
            irq: false,
            until: 0,
        };
        self.cpu.reset(&mut bus);
    }
}

struct SubBus<'a> {
    rom: &'a [u16],
    shared: &'a mut Shared,
    multiplier: Option<&'a mut Multiplier>,
    irq: bool,
    until: u64,
}

impl forge_z8000::Bus for SubBus<'_> {
    #[inline(always)]
    fn fetch(&mut self, address: u16, at: u64) -> u16 {
        match self.rom.get(usize::from(address >> 1)) {
            Some(&v) => v,
            None => self.read_word(address, at),
        }
    }

    #[inline(always)]
    fn read_word(&mut self, address: u16, _at: u64) -> u16 {
        let a = usize::from(address >> 1);
        match address {
            0x8000..=0xAFFF => self.shared.ram[a - 0x4000],
            0x4000..=0x5FFF if self.multiplier.is_some() => {
                self.multiplier.as_mut().map_or(0, |m| m.read(address))
            }
            0x0000..=0x7FFF => self.rom[a],
            _ => 0,
        }
    }

    #[inline]
    fn write_word(&mut self, address: u16, value: u16, _at: u64) {
        match address {
            0x8000..=0xAFFF => self.shared.ram[usize::from(address >> 1) - 0x4000] = value,
            0xC000.. => match address >> 8 & 7 {
                0 => self.shared.regs.view = value,
                1 => self.shared.regs.road = value,
                _ => {}
            },
            0x6000..=0x7FFF => {
                self.shared.blank_irq = value & 1 != 0;
                self.irq &= self.shared.blank_irq;
            }
            _ => {}
        }
    }

    #[inline]
    fn write_byte(&mut self, address: u16, value: u8, at: u64) {
        let (keep, put) = if address & 1 == 0 {
            (0x00FF, u16::from(value) << 8)
        } else {
            (0xFF00, u16::from(value))
        };
        match address {
            0x8000..=0xAFFF => {
                let word = &mut self.shared.ram[usize::from(address >> 1) - 0x4000];
                *word = *word & keep | put;
            }
            0xC000..=0xC0FF => self.shared.regs.view = self.shared.regs.view & keep | put,
            0xC100..=0xC1FF => self.shared.regs.road = self.shared.regs.road & keep | put,
            _ => self.write_word(address & !1, u16::from(value) * 0x0101, at),
        }
    }

    #[inline(always)]
    fn plain(&self, address: u16) -> bool {
        matches!(address, 0x0000..=0x3FFF | 0x8000..=0xAFFF)
    }
}

struct PolePos {
    second: bool,
    miles: bool,
    rom: Vec<u8>,
    cpu: forge_z80::Cpu,
    main: Main,
    shared: Shared,
    subs: [Sub; 2],
    sound: Sound,
    video: Video,
    gear: LowHigh,
    /// Where the steering wheel stands, in 256ths of a step.
    wheel: u16,
}

impl PolePos {
    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let name = name_in(set, SETS);
        let second = name != "polepos";
        let sub = |region: &str, multiplier| -> Result<Sub, String> {
            Ok(Sub { cpu: forge_z8000::Cpu::new(), rom: words(set, region)?, multiplier })
        };
        Ok(Self {
            second,
            miles: name == "polepos2a",
            rom: take(set, "maincpu")?,
            cpu: crate::z80::power_on(),
            main: Main {
                ram: Box::new(std::array::from_fn(|i| if i < KEPT { 0xFF } else { 0 })),
                adc: Adc::default(),
                io: NamcoIo::new(take(set, "52xx")?),
                irq: false,
                irq_on: false,
                running: [false; 2],
                hungry: 0,
            },
            shared: Shared {
                ram: Box::new([0; RAM]),
                regs: Registers::default(),
                blank_irq: false,
            },
            subs: [sub("sub1", second.then(Multiplier::default))?, sub("sub2", None)?],
            sound: Sound::new(&take(set, "namco")?, &take(set, "engine")?),
            video: Video::new(set)?,
            gear: LowHigh::default(),
            wheel: 0,
        })
    }

    /// DIP switch banks A and B: the board's defaults with the menu's settings on them.
    fn dips(&self, config: &DriverConfig) -> [u8; 2] {
        let mut dips = match (self.second, self.miles) {
            (false, _) => [0xFF, 0x74],
            (true, false) => [0xFF, 0xFF],
            (true, true) => [0xFB, 0xFF],
        };
        if config.difficulty != Difficulty::Default {
            let hard = config.difficulty.to_index() - 1;
            // The practice lap's time, ranks A to H, and the race's, A to D in the second game.
            dips[1] = if self.second {
                dips[1] & !0x78 | [0x28, 0x28, 0x78, 0x50, 0x00][hard]
            } else {
                dips[1] & !0xFC | [0xFC, 0xFC, 0x74, 0x38, 0x00][hard]
            };
        }
        if config.free_play {
            dips[0] &= 0x1F;
        }
        for (dip, set) in dips.iter_mut().zip([config.dip_a, config.dip_b]) {
            if set != 0 {
                *dip = set;
            }
        }
        dips
    }

    fn inputs(&mut self, input: &FrameInput, config: &DriverConfig) {
        let drive = Drive::read(input, 0);
        self.gear.step(drive);
        let held = |p: usize, bit| input.pads[p].has(bit);
        let mut sw = self.main.io.pins.switches | !4;
        for (bit, on) in [
            (0x02, self.gear.high()),
            (0x10, held(0, ArcadePad::COIN)),
            (0x20, held(1, ArcadePad::COIN)),
            (0x40, held(0, ArcadePad::SERVICE)),
            (0x80, input.service_active || held(0, ArcadePad::TEST)),
        ] {
            if on {
                sw &= !bit;
            }
        }
        let turn = i32::from(drive.steer) * WHEEL_SPEED / 32767;
        self.wheel = self.wheel.wrapping_add(turn as u16);
        let wheel = (self.wheel >> 8) as u8;
        self.main.io.pins = Pins { switches: sw, dips: self.dips(config), wheel };
        self.main.adc.pedals = [drive.brake_in(0, 0x90), drive.gas_in(0, 0x90)];
    }
}

/// How far the stick's end turns the wheel in a frame, in 256ths of its 256 steps.
///
/// The wheel has no middle and the game takes its turning for the car's way to the side: a car whose
/// wheel rests goes straight on, in a bend too. So the stick gives the wheel's speed, which holds the
/// car in a bend as far as it is pushed: the first bend at full speed takes about 1 step in a frame. The
/// game takes no notice of a wheel that turns by 12.
const WHEEL_SPEED: i32 = 3 * 256;

impl Board for PolePos {
    fn summary(&self) -> String {
        String::from("Namco: Z80 and 2x Z8002 at 3.072 MHz, 51XX, 52XX, 53XX, 54XX, 8-voice WSG")
    }

    fn run(&mut self, frame: Frame, input: &FrameInput, config: &DriverConfig) {
        self.inputs(input, config);
        let half = (
            frame.part(CLOCK, LINES - BLANK, LINES),
            frame.part(CLOCK, LINES - BLANK + 128, LINES),
        );
        for part in 0..LINES {
            let line = (BLANK + part) % LINES;
            if matches!(line, 64 | 192) && self.main.irq_on {
                self.main.irq = true;
            }
            if line == TOP {
                self.main.io.blank();
            }
            if line == BLANK && frame.index > 0 {
                self.main.hungry += 1;
                if self.main.hungry > 16 {
                    self.restart(frame.part(CLOCK, part, LINES));
                }
                if self.shared.blank_irq {
                    for sub in &mut self.subs {
                        sub.cpu.set_nvi(true);
                    }
                }
            }
            let end = frame.part(CLOCK, part + 1, LINES);
            let mut bus = MainBus {
                rom: &self.rom,
                main: &mut self.main,
                shared: &mut self.shared,
                sound: &mut self.sound,
                subs: &mut self.subs,
                frame,
                half,
            };
            crate::trace::run_z80(&mut self.cpu, &mut bus, end);
            for (n, sub) in self.subs.iter_mut().enumerate() {
                if !self.main.running[n] {
                    sub.cpu.set_cycles(end);
                    continue;
                }
                let mut bus = SubBus {
                    rom: &sub.rom,
                    shared: &mut self.shared,
                    multiplier: sub.multiplier.as_mut(),
                    irq: true,
                    until: end,
                };
                run_sub(["sub1", "sub2"][n], &mut sub.cpu, &mut bus);
            }
        }
    }

    fn mix(&mut self, frame: Frame, mixer: &mut AudioMixer) {
        let end = frame.chip_end(CLOCK);
        self.sound.run(end * u64::from(SOUND) / CLOCK, &mut self.main.io);
        self.sound.mix(mixer);
    }

    fn draw(&mut self, rgba: &mut [[u8; 4]]) {
        self.video.draw(&self.shared.ram, self.shared.regs, rgba);
    }

    fn reset(&mut self) {
        self.cpu = crate::z80::power_on();
        self.main.ram[KEPT..].fill(0);
        self.main.adc = Adc::default();
        self.main.io.reset();
        (self.main.irq, self.main.irq_on) = (false, false);
        self.main.running = [false; 2];
        self.main.hungry = 0;
        self.shared.ram.fill(0);
        self.shared.regs = Registers::default();
        self.shared.blank_irq = false;
        for sub in &mut self.subs {
            sub.cpu = forge_z8000::Cpu::new();
            sub.multiplier = sub.multiplier.map(|_| Multiplier::default());
        }
        self.sound.reset();
        self.gear.reset();
        self.wheel = 0;
    }

    fn set_speed(&mut self, frame: Frame) {
        let (from, to) = (self.cpu.cycles(), frame.part(CLOCK, 0, 1));
        self.cpu.set_cycles(to);
        self.main.io.set_cycles(from, to);
        if self.main.adc.ends != 0 {
            self.main.adc.ends = to + Adc::TAKES;
        }
        for sub in &mut self.subs {
            sub.cpu.set_cycles(to);
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.main.ram.state(io);
        self.main.adc.state(io);
        self.main.io.state(io);
        self.main.irq.state(io);
        self.main.irq_on.state(io);
        self.main.running.state(io);
        self.main.hungry.state(io);
        self.shared.ram.state(io);
        self.shared.regs.state(io);
        self.shared.blank_irq.state(io);
        for sub in &mut self.subs {
            sub.cpu.state(io);
            if let Some(m) = &mut sub.multiplier {
                m.state(io);
            }
        }
        self.sound.state(io);
        self.gear.state(io);
        self.wheel.state(io);
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.main.ram[..KEPT])
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if data.len() == KEPT {
            self.main.ram[..KEPT].copy_from_slice(data);
        }
    }

    fn hints(&self) -> Vec<ControlHint> {
        let mut hints = drive::hints(Shifter::LowHigh, true, &[]);
        hints.extend([("Select", "coin: the game starts by itself")]);
        hints
    }
}

/// Runs a Z8002 until the bus's end. A write to its interrupt enable lets its line go.
fn run_sub(tag: &str, cpu: &mut forge_z8000::Cpu, bus: &mut SubBus<'_>) {
    if crate::trace::active_for(tag) {
        let mut lines = String::new();
        while cpu.cycles() < bus.until {
            super::trace::z8002(cpu, &mut lines);
            cpu.step(bus);
            if !bus.irq {
                cpu.set_nvi(false);
            }
        }
        crate::trace::write_lines(&lines);
        return;
    }
    cpu.run_while(bus, bus.until, |bus| bus.irq);
    if !bus.irq {
        cpu.set_nvi(false);
        bus.irq = true;
        cpu.run(bus, bus.until);
    }
}

impl PolePos {
    /// The watchdog resets the board.
    fn restart(&mut self, at: u64) {
        self.cpu.reset();
        self.cpu.set_cycles(at);
        self.main.io.set_running(false);
        self.main.running = [false; 2];
        (self.main.irq, self.main.irq_on) = (false, false);
        self.sound.set_on(false);
        self.main.hungry = 0;
        self.shared.regs.color = false;
        self.main.io.pins.switches &= !4;
    }
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Machine::new(set.desc, PolePos::new(set)?, config, RATE, *b"PPOS")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_multiplier_answers_with_the_product_before() {
        let mut m = Multiplier::default();
        m.read(0x4000 | 0xFE << 1);
        m.read(0x4200 | 0x40 << 1);
        assert_eq!(m.product, -0x80);
        assert_eq!(m.read(0x4000), 0x8080);
        assert_eq!(m.read(0x4200), 0xFFFF);
    }
}
