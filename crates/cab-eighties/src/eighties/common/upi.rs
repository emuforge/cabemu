//! UPI-41s (8041, 8741 and 8742) as several of Taito's boards have them: chips that read the
//! controls for a Z80, and pairs wired to each other that carry bytes between two.

use forge_mcs48::{Bus, Cpu, Model};
use forge_state::{StateIo, Stateful};

use super::step_mcs48;

/// Their cycles a second: 6 MHz over 15.
pub const CYCLES: u64 = 400_000;

/// What is on a chip's pins: ports 1 and 2, `T0` and `T1`.
pub type Pins = (u8, u8, bool, bool);

/// One chip with its reset line.
#[derive(Clone, Debug)]
pub struct Upi {
    cpu: Cpu,
    rom: Vec<u8>,
    tag: &'static str,
    held: bool,
    /// The cycles that passed in reset.
    lost: u64,
}

impl Upi {
    /// The chip that MAME calls `tag`, with its program.
    #[must_use]
    pub fn new(model: Model, rom: &[u8], tag: &'static str) -> Self {
        let mut rom = rom.to_vec();
        rom.resize(rom.len().next_power_of_two(), 0);
        Self { cpu: Cpu::new(model), rom, tag, held: false, lost: 0 }
    }

    /// Its reset line.
    pub fn hold(&mut self, on: bool) {
        if on && !self.held {
            self.cpu.reset();
        }
        self.held = on;
    }

    /// Runs it to `until` with the pins as they are in `pins`.
    pub fn run(&mut self, pins: Pins, until: u64) {
        if self.held {
            self.lost += until.saturating_sub(self.cpu.cycles() + self.lost);
            return;
        }
        let mut bus = Still { rom: &self.rom, pins };
        while self.cpu.cycles() + self.lost < until {
            step_mcs48(self.tag, &mut self.cpu, &mut bus);
        }
    }

    /// Its master reads data, or the status.
    pub fn read(&mut self, status: bool) -> u8 {
        self.cpu.master_read(status)
    }

    /// Its master writes data, or a command.
    pub fn write(&mut self, command: bool, value: u8) {
        self.cpu.master_write(command, value);
    }
}

impl Stateful for Upi {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.held.state(io);
        self.lost.state(io);
    }
}

/// The bus of a chip whose pins stay as they are.
struct Still<'a> {
    rom: &'a [u8],
    pins: Pins,
}

impl Bus for Still<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.rom[usize::from(address) & (self.rom.len() - 1)]
    }

    fn input(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        latch & if port == 1 { self.pins.0 } else { self.pins.1 }
    }

    fn t0(&mut self, _at: u64) -> bool {
        self.pins.2
    }

    fn t1(&mut self, _at: u64) -> bool {
        self.pins.3
    }
}

/// The bus of one of a [`Pair`].
struct Wired<'a> {
    rom: &'a [u8],
    out: &'a mut u8,
    other: u8,
    ports: [u8; 2],
}

impl Bus for Wired<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.rom[usize::from(address) & (self.rom.len() - 1)]
    }

    fn input(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        latch & if port == 1 { self.ports[0] & 0xFE | self.other & 1 } else { self.ports[1] }
    }

    fn output(&mut self, port: u8, value: u8, _at: u64) {
        if port == 1 {
            *self.out = value;
        }
    }

    /// The bits' clock, 12 MHz over 2,048, at the test's second cycle.
    fn t0(&mut self, at: u64) -> bool {
        ((at + 1) * 30 / 1024) & 1 != 0
    }

    fn t1(&mut self, _at: u64) -> bool {
        self.other & 2 != 0
    }
}

/// Two chips wired to each other, each with a Z80 as its master: the low bit of port 1 goes to the
/// same pin of the other, and the next to its `T1`.
#[derive(Clone, Debug)]
pub struct Pair {
    chips: [Upi; 2],
    wires: [u8; 2],
    /// What is on ports 1 and 2 of each besides.
    pub ports: [[u8; 2]; 2],
}

impl Pair {
    /// The two with nothing on their ports.
    #[must_use]
    pub const fn new(chips: [Upi; 2]) -> Self {
        Self { chips, wires: [0xFF; 2], ports: [[0xFF; 2]; 2] }
    }

    /// Runs both to `until`, one instruction at a time.
    pub fn run(&mut self, until: u64) {
        let [a, b] = &self.chips;
        let mut times = [a.cpu.cycles(), b.cpu.cycles()];
        loop {
            let n = usize::from(times[1] < times[0]);
            if times[n] >= until {
                break;
            }
            let c = &mut self.chips[n];
            let other = self.wires[1 - n];
            let out = &mut self.wires[n];
            let mut bus = Wired { rom: &c.rom, out, other, ports: self.ports[n] };
            step_mcs48(c.tag, &mut c.cpu, &mut bus);
            times[n] = c.cpu.cycles();
        }
    }

    /// Chip `n` at `at`, for its master.
    pub fn at(&mut self, n: usize, at: u64) -> &mut Upi {
        self.run(at);
        &mut self.chips[n]
    }
}

impl Stateful for Pair {
    fn state(&mut self, io: &mut StateIo) {
        for c in &mut self.chips {
            c.state(io);
        }
        self.wires.state(io);
    }
}
