//! Cinematronics' and Leland's boards of 1985 to 1991: Super Off Road, Quarterback, Pig Out, Danger Zone,
//! Ataxx, Indy Heat and others. Two Z80s at 6 MHz share a bitmap: the master runs the game and the slave
//! draws. From MAME 0.289's `cinematronics/leland.cpp` and `leland_m.cpp` (BSD-3-Clause, Aaron Giles
//! and Paul Leaman).
//!
//! The boards differ in where the master's ports are, in its banks, and in their sound
//! ([`super::leland_sound`], or an AY-3-8910 and two DACs that the picture's blank feeds).

use cab_board::ControlHint;
use cab_rom::LoadedRomSet;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_eeprom::{microwire::Eeprom93c66, microwire16::Eeprom93c46};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;

use super::leland_inputs::{Controls, Ports};
pub use super::leland_roms::ROM_SETS as SETS;
use super::leland_roms::SPLITS;
use super::leland_sound::{self as sound, Kind, Sound};
use super::leland_video::{HEIGHT, Video};
use super::machine::{Board, Frame, Machine};
use super::roms::{name_in, take};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput};

/// The board's name.
pub const DRIVER_ID: &str = "leland";
/// The Z80s' clock.
const CLOCK: u64 = 6_000_000;
/// Lines of a picture with its blank, and the pixels of one; twice the pixel clock.
const LINES: u64 = 256;
const RATE: (u64, u64) = (14_318_181, 2 * 424 * LINES);
/// Turns of the Z80s in a line.
const TURNS: u64 = 4;
/// The AY-3-8910's clock, and the samples a second made of it.
const AY_CLOCK: u64 = 1_666_667;
const AY_RATE: u64 = 96_000;

/// What an AY-3-8910's output has at each volume, in ohms, as MAME 0.289's `ay8910.cpp` (BSD-3-Clause,
/// Couriersud) gives it.
const AY_OHMS: [f32; 16] = [
    15_950.0, 15_350.0, 15_090.0, 14_760.0, 14_275.0, 13_620.0, 12_890.0, 11_370.0, 10_600.0,
    8_590.0, 7_190.0, 5_985.0, 4_820.0, 3_945.0, 3_017.0, 2_345.0,
];

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Cinematronics and Leland", create };

/// How the master Z80's banks are chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Banks {
    None,
    /// By the AY-3-8910's port: Mayhem 2002, World Series, Alley Master.
    Port,
    DangerZone,
    /// By the port and the board on top: the later baseball games.
    Top,
    Redline,
    /// Quarterback and Viper.
    Viper,
    Offroad,
    Ataxx,
}

/// What sets a game's board apart.
#[derive(Clone, Copy, Debug)]
struct Spec {
    name: &'static str,
    /// Where the master's ports to the bitmap and to the inputs begin.
    bitmap: u8,
    ports: u8,
    banks: Banks,
    sound: Option<Kind>,
    /// How often the slave's banks are turned by 8 KiB.
    turned: usize,
    controls: Controls,
}

const fn spec(
    name: &'static str,
    (bitmap, ports): (u8, u8),
    banks: Banks,
    sound: Option<Kind>,
    turned: usize,
    controls: Controls,
) -> Spec {
    Spec { name, bitmap, ports, banks, sound, turned, controls }
}

static SPECS: &[Spec] = &[
    spec("offroad", (0x40, 0x80), Banks::Offroad, Some(Kind::Leland), 2, Controls::Offroad),
    spec("offroadt", (0x80, 0x40), Banks::Offroad, Some(Kind::Leland), 2, Controls::Offroad),
    spec("pigout", (0x00, 0x40), Banks::Offroad, Some(Kind::Leland), 2, Controls::PigOut),
    spec("quarterb", (0x40, 0x80), Banks::Viper, Some(Kind::Leland), 0, Controls::Quarterback),
    spec("teamqb", (0x40, 0x80), Banks::Viper, Some(Kind::Leland), 2, Controls::Football),
    spec("aafb", (0x00, 0xC0), Banks::Viper, Some(Kind::Leland), 2, Controls::Football),
    spec("viper", (0x00, 0xC0), Banks::Viper, Some(Kind::Leland), 2, Controls::Sight),
    spec("redlin2p", (0x00, 0xC0), Banks::Redline, Some(Kind::Redline), 0, Controls::Redline),
    spec("dangerz", (0x40, 0x80), Banks::DangerZone, None, 0, Controls::Sight),
    spec("wseries", (0x40, 0x80), Banks::Port, None, 0, Controls::Baseball),
    spec("basebal2", (0x00, 0xC0), Banks::Top, None, 0, Controls::Baseball),
    spec("dblplay", (0x80, 0x40), Banks::Top, None, 0, Controls::Baseball),
    spec("strkzone", (0x00, 0x40), Banks::Top, None, 0, Controls::Baseball),
    spec("alleymas", (0x00, 0xC0), Banks::Port, None, 0, Controls::Bowling),
    spec("powrplay", (0x40, 0x80), Banks::Port, None, 0, Controls::Mayhem),
    spec("mayhem", (0x00, 0xC0), Banks::Port, None, 0, Controls::Mayhem),
    spec("cerberus", (0x40, 0x80), Banks::None, None, 0, Controls::Cerberus),
    spec("ataxx", (0xD0, 0xF0), Banks::Ataxx, Some(Kind::Ataxx), 1, Controls::Ataxx),
    spec("wsf", (0xD0, 0xF0), Banks::Ataxx, Some(Kind::Wsf), 1, Controls::Soccer),
    spec("indyheat", (0xD0, 0xF0), Banks::Ataxx, Some(Kind::Wsf), 1, Controls::IndyHeat),
    spec("brutforc", (0xD0, 0xF0), Banks::Ataxx, Some(Kind::Wsf), 1, Controls::Brawl),
    spec("asylum", (0xD0, 0xF0), Banks::Ataxx, Some(Kind::Wsf), 1, Controls::Brawl),
];

/// A region with the ROMs whose halves lie apart put in place.
fn region(set: &LoadedRomSet, game: &str, name: &str) -> Result<Vec<u8>, String> {
    let mut rom = take(set, name)?;
    if let Some((_, _, size, parts)) = SPLITS.iter().find(|s| s.0 == game && s.1 == name) {
        for &[from, to, length] in *parts {
            rom.copy_within(from..from + length, to);
        }
        rom.truncate(*size);
    }
    Ok(rom)
}

/// Turns each bank of 32 KiB from 64 KiB on by 8 KiB, as the address lines are wired.
fn turn(rom: &mut [u8]) {
    if let Some(banks) = rom.get_mut(0x1_0000..) {
        for bank in banks.as_chunks_mut::<0x8000>().0 {
            bank.rotate_left(0x2000);
        }
    }
}

/// The AY-3-8910 and the two DACs that take their samples from the bitmap's blank. Next to an 80186 only
/// the AY-3-8910's port is in use, and it makes no sound.
struct Music {
    chip: Ym2149,
    register: u8,
    /// Port A, which also chooses banks and turns the DACs off.
    port: u8,
    /// Port A is an output.
    outward: bool,
    dacs: [u8; 2],
    /// What each of the 16 volumes conducts.
    levels: [f32; 16],
    part: u64,
    made: u64,
    rest: f32,
    out: Vec<i16>,
    stream: Stream,
}

impl Music {
    fn new() -> Self {
        Self {
            chip: Ym2149::ay38910(),
            register: 0,
            port: 0xFF,
            outward: false,
            dacs: [0; 2],
            levels: AY_OHMS.map(|r| 1.0 / r),
            part: 0,
            made: 0,
            rest: 0.0,
            out: Vec::with_capacity(2048),
            stream: Stream::new(AY_RATE, DEFAULT_SAMPLE_RATE),
        }
    }

    /// Makes the sound up to sample `until`.
    fn hear(&mut self, until: u64) {
        let dacs = self.dacs.iter().map(|&d| f32::from(d)).sum::<f32>() * (0.25 / 256.0);
        while self.made < until {
            self.made += 1;
            let mut level = 0.0;
            for _ in 0..2 {
                self.part += AY_CLOCK;
                self.chip.clock_many((self.part / (2 * AY_RATE)) as u32);
                self.part %= 2 * AY_RATE;
                level += (0..3)
                    .map(|c| self.levels[usize::from(self.chip.channel(c) & 15)])
                    .sum::<f32>();
            }
            // The three channels meet at a resistor of 1k.
            let v = level * 0.5;
            let v = v / (v + 1.0 / 1_000.0) * 0.25 + dacs;
            let v = v - self.rest;
            // The output's capacitor, at about 10 Hz: a guess.
            self.rest += v * (std::f32::consts::TAU * 10.0 / AY_RATE as f32);
            self.out.push((v * 32_767.0) as i16);
        }
    }
}

impl Stateful for Music {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.register.state(io);
        self.port.state(io);
        self.outward.state(io);
        self.dacs.state(io);
        self.part.state(io);
        self.made.state(io);
        let mut bits = self.rest.to_bits();
        bits.state(io);
        self.rest = f32::from_bits(bits);
        self.out.state(io);
        self.stream.state(io);
    }
}

/// All that the two Z80s reach.
struct Shared {
    spec: &'static Spec,
    master_rom: Vec<u8>,
    slave_rom: Vec<u8>,
    xrom: Vec<u8>,
    ram: Box<[u8; 0x2000]>,
    slave_ram: Box<[u8; 0x2000]>,
    battery: Box<[u8; 0x4000]>,
    video: Video,
    music: Music,
    sound: Option<Sound>,
    /// The first boards' 93C46, and the 93C56 of those from Ataxx on.
    eeprom: Eeprom93c46,
    large_eeprom: Eeprom93c66,
    inputs: Ports,
    frame: Frame,
    /// The line that the beam is on.
    beam: u8,
    /// Bits of the banks: the port `F0`, the top board's (`FE`), and Ataxx's bank port.
    alternate: u8,
    top: u8,
    bank: u8,
    /// Where the master's and the slave's banks begin in their ROMs.
    master_base: usize,
    slave_base: usize,
    battery_on: bool,
    palette_on: bool,
    analog: u8,
    /// The last address in the RAM that was written.
    wrote: u16,
    xrom_at: [u16; 2],
    /// The master's interrupt, its line from Ataxx on, and its `NMI`.
    irq: bool,
    irq_line: u8,
    nmi: bool,
    /// The slave's pins, and whether it is halted.
    slave_runs: bool,
    slave_irq: bool,
    slave_nmi: bool,
    slave_nmi_edge: bool,
    /// It was reset since it last ran.
    slave_reset: bool,
    halted: bool,
    select: bool,
}

impl Shared {
    fn later(&self) -> bool {
        self.spec.banks == Banks::Ataxx
    }

    fn sound_time(&self, at: u64) -> u64 {
        self.frame.on_chip(at, CLOCK, sound::CLOCK)
    }

    /// Works out the master's bank.
    fn rebank(&mut self) {
        let alternate = usize::from(self.alternate);
        let port = self.music.port;
        let (base, battery) = match self.spec.banks {
            Banks::None => (0x2000, false),
            Banks::Port => (if port & 4 == 0 { 0x1_0000 } else { 0x1_C000 }, port & 0x24 == 0),
            Banks::DangerZone => {
                (if alternate & 1 == 0 { 0x2000 } else { 0x1_2000 }, self.top & 0x80 != 0)
            }
            Banks::Top => {
                let battery = self.top & 0x80 != 0;
                let base = match (battery, port & 4 != 0, self.top & 0x40 != 0) {
                    (false, false, _) => 0x1_0000,
                    (false, true, _) => 0x1_C000,
                    (true, _, false) => 0x2_8000,
                    (true, _, true) => 0x3_0000,
                };
                (base, battery)
            }
            Banks::Redline => {
                ([0x1_0000, 0x1_8000, 0x2000, 0x2000][alternate & 3], alternate & 3 == 1)
            }
            Banks::Viper => {
                ([0x2000, 0x1_0000, 0x1_8000, 0x2000][alternate & 3], alternate & 4 != 0)
            }
            Banks::Offroad => {
                let n = alternate & 7;
                (if n < 2 { 0x2000 } else { 0x8000 * n }, n == 1)
            }
            Banks::Ataxx => {
                let n = usize::from(self.bank & 15);
                (if n == 0 { 0x2000 } else { 0x1_0000 + 0x8000 * n }, self.bank & 0x30 == 0x10)
            }
        };
        self.master_base = if base < self.master_rom.len() { base } else { 0x2000 };
        self.battery_on = battery;
        if self.later() {
            self.palette_on = self.bank & 0x30 == 0x30;
        }
    }

    /// The bits of the latch that resets and interrupts the slave: run, `NMI` and `INT`.
    fn set_slave(&mut self, runs: bool, nmi: bool, irq: bool) {
        self.slave_nmi_edge |= nmi && !self.slave_nmi;
        if !runs {
            (self.slave_reset, self.slave_nmi_edge) = (true, false);
        }
        (self.slave_runs, self.slave_nmi, self.slave_irq) = (runs, nmi, irq);
    }

    fn set_eeprom(&mut self, data: u8) {
        let (cs, clk, di) = (data & 0x40 != 0, data & 0x20 != 0, data & 0x10 != 0);
        if self.later() {
            self.large_eeprom.wire(cs, clk, di);
        } else {
            self.eeprom.wire(cs, clk, di);
        }
    }

    /// Ports of the first board's controller.
    fn input(&mut self, n: u8) -> u8 {
        let s = &self.inputs.switches;
        match n {
            0x00 => match self.spec.controls {
                Controls::Cerberus => self.ship(0),
                Controls::Redline => self.inputs.pedal(0),
                _ => s[0],
            },
            0x01 => s[1] & !u8::from(self.halted),
            0x02 | 0x12 => {
                self.nmi = false;
                0xFF
            }
            0x03 | 0x13 => {
                self.music.chip.set_port_a(self.music.port);
                self.music.chip.read(self.music.register)
            }
            0x10 => match self.spec.controls {
                Controls::Cerberus => self.ship(1),
                Controls::Redline => self.inputs.pedal(1),
                _ => s[2],
            },
            0x11 => {
                let blank = u8::from(usize::from(self.beam) >= HEIGHT);
                s[3] & 0xFC | (blank ^ 1) << 1 | u8::from(self.eeprom.output())
            }
            _ => 0xFF,
        }
    }

    /// A dial of Cerberus beside its buttons.
    fn ship(&mut self, player: usize) -> u8 {
        let d = self.inputs.dial(player, player);
        self.inputs.switches[player * 2] & 0xC0 | (d & 0x80) >> 2 | d & 0x1F
    }

    /// The AY-3-8910's port A.
    fn set_port(&mut self, data: u8) {
        self.music.port = data;
        self.video.set_bank(data);
        self.rebank();
    }

    fn output(&mut self, n: u8, data: u8, at: u64) {
        match n {
            0x09 => {
                self.set_slave(data & 1 != 0, data & 4 == 0, data & 8 == 0);
                self.palette_on = data & 2 != 0;
                self.set_eeprom(data);
            }
            0x0A => self.music.register = data & 15,
            0x0B => {
                if self.sound.is_none() {
                    let until = self.frame.on_chip(at, CLOCK, AY_RATE);
                    self.music.hear(until);
                }
                let register = self.music.register;
                self.music.chip.write(register, data);
                let outward = self.music.chip.read(7) & 0x40 != 0;
                match (register, outward) {
                    (14, true) => self.set_port(data),
                    (7, true) if !self.music.outward => {
                        let latch = self.music.chip.port_a_out();
                        self.set_port(latch);
                    }
                    (7, false) if self.music.outward => self.set_port(0xFF),
                    _ => {}
                }
                self.music.outward = outward;
            }
            0x0C..=0x0F => self.video.set_scroll(usize::from(n - 0x0C), data),
            _ => {}
        }
    }

    /// The ports of one game's own inputs; `None` for the others'.
    fn own_input(&mut self, port: u8) -> Option<u8> {
        let i = &mut self.inputs;
        let sight = |base: u8, i: &Ports| match port.wrapping_sub(base) {
            0 => Some((i.sight[1] >> 2 & 0xC0) as u8 | (i.sight[0] >> 8) as u8 & 3),
            _ => None,
        };
        match (self.spec.controls, port) {
            (Controls::Offroad, 0xF8) => Some(i.dial(2, 5)),
            (Controls::Offroad, 0xF9) => Some(i.dial(0, 3)),
            (Controls::Offroad, 0xFB) => Some(i.dial(1, 4)),
            (Controls::Redline, 0xF8) => Some(i.dial(1, 1)),
            (Controls::Redline, 0xFB) => Some(i.dial(0, 0)),
            (Controls::Football, 0x7C) => Some(i.switches[4]),
            (Controls::Football, 0x7F) => Some(i.switches[5]),
            (Controls::PigOut, 0x7F) => Some(i.switches[4]),
            (Controls::Sight, _) => {
                let (upper, y, x) =
                    if self.spec.name == "viper" { (0xA4, 0xB8, 0xBC) } else { (0xF4, 0xF8, 0xFC) };
                match port {
                    p if p == upper => sight(upper, i),
                    p if p == y => Some(i.sight[1] as u8),
                    p if p == x => Some(i.sight[0] as u8),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn port_read(&mut self, port: u8, at: u64) -> u8 {
        if self.later() {
            return self.later_read(port, at);
        }
        if let Some(v) = self.own_input(port) {
            return v;
        }
        match port {
            0xF2 if self.sound.is_some() => {
                let t = self.sound_time(at);
                return self.sound.as_mut().map_or(0xFF, |s| s.response(t));
            }
            0xFD => return self.analog,
            // Nothing busy, and no card in the slot.
            0xFE | 0xFF => return 0,
            _ => {}
        }
        match (port.wrapping_sub(self.spec.ports), port.wrapping_sub(self.spec.bitmap)) {
            (n @ 0..=0x1F, _) => self.input(n),
            (_, n @ 0..=0x1F) => self.video.read(0, n),
            // The first Off Road answers at both places.
            _ if self.spec.name == "offroad" => match port {
                0x00..=0x1F => self.video.read(0, port),
                0xC0..=0xDF => self.input(port - 0xC0),
                _ => 0xFF,
            },
            _ => 0xFF,
        }
    }

    fn port_write(&mut self, port: u8, data: u8, at: u64) {
        if self.later() {
            return self.later_write(port, data, at);
        }
        match port {
            0xF0 => {
                self.alternate = data & 15;
                self.rebank();
                self.set_sound(data, at);
            }
            0xF2 | 0xF4 if self.sound.is_some() => self.tell_sound(port == 0xF4, data, at),
            0xFE => {
                self.analog = self.inputs.analog.get(usize::from(data & 15)).copied().unwrap_or(0);
                self.top = data & 0xC0;
                self.rebank();
            }
            0xFD | 0xFF => {}
            _ => match (port.wrapping_sub(self.spec.ports), port.wrapping_sub(self.spec.bitmap)) {
                (n @ 0..=0x0F, _) => self.output(n, data, at),
                (_, n @ 0..=0x1F) => self.video.write(0, n, data),
                _ if self.spec.name == "offroad" => match port {
                    0x00..=0x1F => self.video.write(0, port, data),
                    0xC0..=0xCF => self.output(port - 0xC0, data, at),
                    _ => {}
                },
                _ => {}
            },
        }
    }

    fn set_sound(&mut self, control: u8, at: u64) {
        let t = self.sound_time(at);
        if let Some(s) = &mut self.sound {
            s.set_control(control, t);
        }
    }

    fn tell_sound(&mut self, high: bool, data: u8, at: u64) {
        let t = self.sound_time(at);
        if let Some(s) = &mut self.sound {
            s.set_command(high, data, t);
        }
    }

    fn later_read(&mut self, port: u8, at: u64) -> u8 {
        let i = &mut self.inputs;
        match (self.spec.controls, port) {
            (Controls::Ataxx, 0..=3) | (Controls::IndyHeat, 0..=2) => {
                return i.dial(usize::from(port), usize::from(port));
            }
            (Controls::IndyHeat, 8 | 10) => return 0,
            (Controls::IndyHeat, 9) => return self.analog,
            (Controls::Ataxx, _) => {}
            (_, 0x0D..=0x0F) => return i.switches[usize::from(port - 0x0D) + 3],
            _ => {}
        }
        match port {
            0x04 => {
                let t = self.sound_time(at);
                self.sound.as_mut().map_or(0xFF, |s| s.response(t))
            }
            0x20 => i.switches[2] & 0xFE | u8::from(self.large_eeprom.output()),
            0xD0..=0xEF => self.video.read(0, later_port(port - 0xD0)),
            0xF6 => i.switches[0],
            0xF7 => {
                let blank = u8::from(usize::from(self.beam) >= HEIGHT);
                i.switches[1] & 0xFC | (blank ^ 1) << 1 | u8::from(self.halted)
            }
            _ => 0xFF,
        }
    }

    fn later_write(&mut self, port: u8, data: u8, at: u64) {
        match port {
            0x05 | 0x06 => self.tell_sound(port == 5, data, at),
            0x0B if self.spec.controls == Controls::IndyHeat => {
                self.analog = self.inputs.analog.get(3 + usize::from(data)).copied().unwrap_or(0);
            }
            0x0C => {
                let lines = (data & 1) << 7 | (data & 2) << 5 | (data & 4) << 3 | (data & 8) << 1;
                self.set_sound(lines, at);
            }
            0x20 => self.set_eeprom(data),
            0xD0..=0xEF => self.video.write(0, later_port(port - 0xD0), data),
            0xF0..=0xF3 => self.video.set_scroll(usize::from(port - 0xF0), data),
            0xF4 => {
                self.bank = data;
                self.rebank();
            }
            0xF5 => self.set_slave(data & 0x10 != 0, data & 4 == 0, data & 1 == 0),
            0xF8 => self.irq_line = data.wrapping_add(1),
            _ => {}
        }
    }

    /// Where Ataxx's window into the background's layout is, when it is open.
    fn layout_window(&self) -> Option<usize> {
        (self.later() && self.bank & 0x30 == 0x20).then(|| usize::from(self.bank & 0xC0) << 8)
    }
}

/// Ataxx's ports into the bitmap have their address bits elsewhere.
const fn later_port(n: u8) -> u8 {
    n >> 1 & 7 | n << 3 & 8 | n & 0x10
}

/// The master Z80's bus.
struct Master<'a>(&'a mut Shared);

impl forge_z80::Bus for Master<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let s = &mut *self.0;
        let a = usize::from(address);
        match address {
            0x0000..=0x1FFF => s.master_rom[a],
            0xA000..=0xDFFF if s.battery_on => s.battery[a - 0xA000],
            0xA000..=0xDFFF if s.select => match s.layout_window() {
                Some(base) => s.video.layout(base | (a - 0xA000)),
                None => s.master_rom[a],
            },
            0x2000..=0xDFFF => {
                s.master_rom.get(s.master_base + a - 0x2000).copied().unwrap_or(0xFF)
            }
            0xE000..=0xEFFF => s.ram[a - 0xE000],
            _ if s.later() => match address {
                0xF800.. if s.palette_on => s.video.palette[a - 0xF800],
                0xFFFC.. => {
                    let slot = a >> 1 & 1;
                    let at = (slot << 16 | usize::from(s.xrom_at[slot])) << 1 | a & 1;
                    s.xrom.get(at).copied().unwrap_or(0xFF)
                }
                _ => s.ram[a - 0xE000],
            },
            0xF000..=0xF3FF if s.palette_on => s.video.palette[a - 0xF000],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let s = &mut *self.0;
        let a = usize::from(address);
        match address {
            0xA000..=0xDFFF if s.battery_on => s.battery[a - 0xA000] = value,
            0xA000..=0xDFFF => {
                if let Some(base) = s.layout_window() {
                    s.video.set_layout(base | (a - 0xA000), value);
                }
            }
            // The joystick of Alley Master only counts when this is not 0, and nothing sets it.
            0xE0CA if s.spec.controls == Controls::Bowling => {
                // A block that passes here, as the one that clears the RAM, leaves what it brings.
                s.ram[0xCA] = if s.wrote == 0xE0C9 { value } else { value.max(1) };
                // Without a champion's name in the battery's memory a game without one entered hangs.
                if s.battery[0] == 0 {
                    s.battery[..3].copy_from_slice(b"CIN");
                }
            }
            0xE000..=0xEFFF => {
                s.ram[a - 0xE000] = value;
                s.wrote = address;
            }
            _ if s.later() => match address {
                0xF800.. if s.palette_on => s.video.palette[a - 0xF800] = value,
                0xFFF8 | 0xFFF9 => s.video.set_address(0, a & 1 != 0, value),
                0xFFFC.. => {
                    let shift = (a & 1) * 8;
                    let at = &mut s.xrom_at[a >> 1 & 1];
                    *at = *at & !(0xFF << shift) | u16::from(value) << shift;
                }
                0xF000.. => s.ram[a - 0xE000] = value,
                _ => {}
            },
            0xF000..=0xF3FF if s.palette_on => s.video.palette[a - 0xF000] = value,
            0xF800 | 0xF801 => s.video.set_address(0, a & 1 != 0, value),
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        self.0.port_read(port as u8, at)
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        self.0.port_write(port as u8, value, at);
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.irq
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.irq { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.irq = false;
        0xFF
    }
}

/// The slave Z80's bus.
struct Slave<'a>(&'a mut Shared);

impl forge_z80::Bus for Slave<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let s = &mut *self.0;
        let a = usize::from(address);
        let first = if s.slave_large() { 0x4000 } else { 0x2000 };
        let last = match (s.later(), s.slave_large()) {
            (true, _) => 0x9FFF,
            (_, true) => 0xBFFF,
            _ => 0xDFFF,
        };
        match address {
            0x0000..=0x1FFF => s.slave_rom[a],
            _ if a >= first && a <= last => {
                s.slave_rom.get(s.slave_base + a - first).copied().unwrap_or(0xFF)
            }
            0xA000..=0xDFFF if s.later() => s.slave_rom[a],
            0xE000..=0xEFFF => s.slave_ram[a - 0xE000],
            0xF802 if !s.later() => s.beam,
            0xFFFE if s.later() => s.beam,
            0xF000..=0xFFFB if s.spec.name == "asylum" => s.slave_ram[a - 0xE000],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let s = &mut *self.0;
        let a = usize::from(address);
        let n = usize::from(value);
        let to = match address {
            0xE000..=0xEFFF => {
                s.slave_ram[a - 0xE000] = value;
                return;
            }
            0xF000..=0xFFFB if s.spec.name == "asylum" => {
                s.slave_ram[a - 0xE000] = value;
                return;
            }
            0xFFFC | 0xFFFD if s.later() => {
                s.video.set_address(1, a & 1 != 0, value);
                return;
            }
            0xFFFF if s.later() => {
                let large = if s.slave_rom.len() > 0x10_0000 { n >> 5 & 1 } else { 0 };
                match n & 15 {
                    0 => 0x2000,
                    bank => 0x1_0000 * bank + 0x8000 * (n >> 4 & 1) + 0x10_0000 * large,
                }
            }
            0xF800 | 0xF801 if !s.later() => {
                s.video.set_address(1, a & 1 != 0, value);
                return;
            }
            0xF803 if !s.slave_large() && !s.later() => 0x1_0000 + 0xC000 * (n & 1),
            0xC000 if s.slave_large() => 0x1_0000 + 0x8000 * (n & 15),
            _ => return,
        };
        let fallback = if s.later() { 0x2000 } else { 0x1_0000 };
        s.slave_base = if to < s.slave_rom.len() { to } else { fallback };
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let s = &mut *self.0;
        let n = port as u8;
        match (s.later(), n) {
            (true, 0x60..=0x7F) => s.video.read(1, later_port(n - 0x60)),
            (false, _) if n & 0xA0 == 0 => s.video.read(1, n & 0x1F),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        let s = &mut *self.0;
        let n = port as u8;
        match (s.later(), n) {
            (true, 0x60..=0x7F) => s.video.write(1, later_port(n - 0x60), value),
            (false, _) if n & 0xA0 == 0 => s.video.write(1, n & 0x1F, value),
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.slave_irq
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.slave_irq { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        0xFF
    }
}

impl Shared {
    fn slave_large(&self) -> bool {
        self.spec.turned == 2
    }
}

struct Leland {
    master: forge_z80::Cpu,
    slave: forge_z80::Cpu,
    shared: Shared,
    /// The EEPROM and battery as the set has them.
    factory: Vec<u8>,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let name = name_in(set, SETS);
    let spec = SPECS
        .iter()
        .find(|s| s.name == name)
        .ok_or_else(|| format!("'{name}' is not a game of this board"))?;
    let mut master_rom = region(set, name, "master")?;
    let mut slave_rom = region(set, name, "slave")?;
    if spec.sound.is_some() {
        turn(&mut master_rom);
    }
    for _ in 0..spec.turned {
        turn(&mut slave_rom);
    }
    let later = spec.banks == Banks::Ataxx;
    let prom = if later { None } else { Some(take(set, "bg_prom")?) };
    let video = Video::new(&take(set, "bg_gfx")?, prom);
    let optional = |name: &str| set.region(name).map(<[u8]>::to_vec).unwrap_or_default();
    let sound = match spec.sound {
        Some(kind) => Some(Sound::new(kind, take(set, "custom:audiocpu")?, optional("custom:ext"))),
        None => None,
    };
    let frame = Frame { index: 0, rate: RATE, speed: 100 };
    let mut board = Leland {
        master: crate::z80::power_on(),
        slave: crate::z80::power_on(),
        shared: Shared {
            spec,
            master_rom,
            slave_rom,
            xrom: optional("xrom"),
            ram: Box::new([0; 0x2000]),
            slave_ram: Box::new([0; 0x2000]),
            battery: Box::new([0; 0x4000]),
            video,
            music: Music::new(),
            sound,
            eeprom: Eeprom93c46::new(),
            large_eeprom: Eeprom93c66::new_x16(),
            inputs: Ports::default(),
            frame,
            beam: HEIGHT as u8,
            alternate: 0,
            top: 0,
            bank: 0,
            master_base: 0x2000,
            slave_base: 0x2000,
            battery_on: false,
            palette_on: false,
            analog: 0xFF,
            wrote: 0,
            xrom_at: [0; 2],
            irq: false,
            irq_line: 8,
            nmi: false,
            slave_runs: true,
            slave_irq: false,
            slave_nmi: false,
            slave_nmi_edge: false,
            slave_reset: false,
            halted: false,
            select: later || spec.sound.is_some(),
        },
        factory: take(set, "eeprom")?,
    };
    board.fill_eeprom(&board.factory.clone());
    board.restart();
    Ok(Box::new(Machine::new(set.desc, board, config, RATE, *b"LELD")))
}

impl Leland {
    fn fill_eeprom(&mut self, data: &[u8]) {
        if self.shared.later() {
            let all: Vec<u8> = data.iter().copied().cycle().take(Eeprom93c66::SIZE).collect();
            self.shared.large_eeprom.load(&all);
        } else {
            self.shared.eeprom.load(data);
        }
    }

    /// The latches as after the reset pin.
    fn restart(&mut self) {
        let s = &mut self.shared;
        (s.alternate, s.top, s.bank, s.music.port) = (0, 0, 0, 0xFF);
        s.video.set_bank(0xFF);
        (s.palette_on, s.analog, s.xrom_at) = (false, 0xFF, [0; 2]);
        (s.irq, s.irq_line, s.nmi) = (false, 8, false);
        (s.slave_runs, s.slave_irq, s.slave_nmi, s.slave_nmi_edge) = (true, false, false, false);
        (s.halted, s.slave_reset) = (false, false);
        s.slave_base = if s.slave_rom.len() > 0x1_0000 { 0x1_0000 } else { 0x2000 };
        s.rebank();
    }

    /// Runs the slave to cycle `end`, or holds it in reset.
    fn follow(&mut self, end: u64) {
        let s = &mut self.shared;
        if std::mem::take(&mut s.slave_reset) {
            let now = self.slave.cycles();
            self.slave.reset();
            self.slave.set_cycles(now);
            s.halted = false;
        }
        if !s.slave_runs {
            self.slave.set_cycles(end);
            return;
        }
        if std::mem::take(&mut s.slave_nmi_edge) {
            self.slave.nmi();
        }
        crate::trace::run_z80_as("slave", &mut self.slave, &mut Slave(s), end);
        self.shared.halted = self.slave.halted;
    }
}

impl Board for Leland {
    fn summary(&self) -> String {
        let sound = match self.shared.spec.sound {
            None => "AY-3-8910 and two DACs",
            Some(Kind::Redline) => "80186 and eight DACs",
            Some(Kind::Leland) => "80186 and seven DACs",
            Some(Kind::Ataxx) => "80186 and four DACs",
            Some(Kind::Wsf) => "80186, YM2151 and five DACs",
        };
        format!("Leland: 2x Z80 at 6 MHz, {sound}")
    }

    fn run(&mut self, frame: Frame, input: &FrameInput, _config: &DriverConfig) {
        self.shared.frame = frame;
        self.shared.inputs.read(self.shared.spec.controls, input);
        for n in 0..LINES {
            let line = ((HEIGHT as u64 + n) % LINES) as u8;
            let s = &mut self.shared;
            s.beam = line;
            let fires = if s.later() { line == s.irq_line } else { line & 15 == 8 };
            s.irq |= fires;
            if n == 0 && !s.later() && s.inputs.switches[1] & 0x0E != 0x0E && !s.nmi {
                s.nmi = true;
                self.master.nmi();
            }
            if s.spec.sound.is_none() {
                let start = frame.part(CLOCK, n, LINES);
                let until = frame.on_chip(start, CLOCK, AY_RATE);
                let s = &mut self.shared;
                let last = usize::from(line.wrapping_sub(1)) << 8;
                for d in 0..2 {
                    if s.music.port >> d & 1 == 0 {
                        let v = s.video.ram[last | 0xA0 | d];
                        if v != s.music.dacs[d] {
                            s.music.hear(until);
                            s.music.dacs[d] = v;
                        }
                    }
                }
            }
            for turn in 0..TURNS {
                let end = frame.part(CLOCK, n * TURNS + turn + 1, LINES * TURNS);
                crate::trace::run_z80_as(
                    "master",
                    &mut self.master,
                    &mut Master(&mut self.shared),
                    end,
                );
                self.follow(end);
            }
            if usize::from(line) < HEIGHT {
                self.shared.video.line(usize::from(line));
            }
        }
    }

    fn mix(&mut self, frame: Frame, mixer: &mut AudioMixer) {
        let s = &mut self.shared;
        if let Some(sound) = &mut s.sound {
            let end = frame.chip_end(sound::CLOCK);
            sound.run(end);
            sound.mix(end, mixer);
            return;
        }
        s.music.hear(frame.chip_end(AY_RATE));
        s.music.stream.push(s.music.out.drain(..));
        mixer.mix_stream(&mut s.music.stream, 1 << 16);
    }

    fn draw(&mut self, rgba: &mut [[u8; 4]]) {
        self.shared.video.show(rgba);
    }

    fn reset(&mut self) {
        self.master = crate::z80::power_on();
        self.slave = crate::z80::power_on();
        let s = &mut self.shared;
        s.ram.fill(0);
        s.slave_ram.fill(0);
        s.video.reset();
        s.music = Music::new();
        if let Some(sound) = &mut s.sound {
            sound.power_on();
        }
        s.inputs = Ports::default();
        self.restart();
    }

    fn set_speed(&mut self, frame: Frame) {
        let to = frame.part(CLOCK, 0, 1);
        self.master.set_cycles(to);
        self.slave.set_cycles(to);
    }

    fn state(&mut self, io: &mut StateIo) {
        self.master.state(io);
        self.slave.state(io);
        let s = &mut self.shared;
        s.ram.state(io);
        s.slave_ram.state(io);
        s.battery.state(io);
        s.video.state(io);
        s.music.state(io);
        if let Some(sound) = &mut s.sound {
            sound.state(io);
        }
        s.eeprom.state(io);
        s.large_eeprom.state(io);
        s.inputs.state(io);
        s.beam.state(io);
        s.alternate.state(io);
        s.top.state(io);
        s.bank.state(io);
        let mut base = s.slave_base as u32;
        base.state(io);
        s.slave_base = (base as usize).min(s.slave_rom.len() - 1);
        s.palette_on.state(io);
        s.analog.state(io);
        s.wrote.state(io);
        s.xrom_at.state(io);
        s.irq.state(io);
        s.irq_line.state(io);
        s.nmi.state(io);
        s.slave_runs.state(io);
        s.slave_irq.state(io);
        s.slave_nmi.state(io);
        s.slave_nmi_edge.state(io);
        s.slave_reset.state(io);
        s.halted.state(io);
        if io.loading() {
            let palette = s.palette_on;
            s.rebank();
            s.palette_on = palette;
        }
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        let size = if self.shared.later() { 0x1800 } else { 0x1000 };
        Some(&mut self.shared.ram[..size])
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.shared.battery[..])
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if data.len() == self.shared.battery.len() {
            self.shared.battery.copy_from_slice(data);
        }
    }

    fn hints(&self) -> Vec<ControlHint> {
        self.shared.spec.controls.hints()
    }

    fn left_stick_is_pad(&self) -> bool {
        self.shared.spec.controls.stick_is_pad()
    }

    fn guns(&self) -> usize {
        usize::from(self.shared.spec.controls == Controls::Sight)
    }
}
