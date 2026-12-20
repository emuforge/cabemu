//! What is between the two Z80s: in Gladiator four UPI-41s, two of which talk to each other over
//! wires, and in Ping-Pong King the same chips, whose programs nobody has read out of them.

use forge_mcs48::{Bus, Cpu, Model};
use forge_state::{StateIo, Stateful};

use crate::eighties::common::step_mcs48;

/// The UPI-41s' cycles a second: their 6 MHz over 15.
pub const CYCLES: u64 = 400_000;

/// The two for the controls, for traces.
const CONTROLS: [&str; 2] = ["cctl", "ccpu"];

/// One UPI-41 with its reset line.
#[derive(Clone, Debug)]
pub struct Upi {
    cpu: Cpu,
    rom: Vec<u8>,
    held: bool,
    /// The cycles that passed in reset.
    lost: u64,
}

impl Upi {
    fn new(model: Model, rom: &[u8]) -> Self {
        let mut rom = rom.to_vec();
        rom.resize(rom.len().next_power_of_two(), 0);
        Self { cpu: Cpu::new(model), rom, held: false, lost: 0 }
    }

    fn now(&self) -> u64 {
        self.cpu.cycles() + self.lost
    }

    fn hold(&mut self, on: bool) {
        if on {
            self.cpu.reset();
        }
        self.held = on;
    }

    /// Runs it to `until` with the pins `pins`: ports 1 and 2, `T0` and `T1`.
    fn run(&mut self, tag: &str, pins: (u8, u8, bool, bool), until: u64) {
        if self.held {
            self.lost += until.saturating_sub(self.now());
            return;
        }
        let mut bus = Still { rom: &self.rom, pins };
        while self.cpu.cycles() + self.lost < until {
            step_mcs48(tag, &mut self.cpu, &mut bus);
        }
    }
}

impl Stateful for Upi {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.held.state(io);
        self.lost.state(io);
    }
}

/// The bus of a UPI-41 whose pins stay as they are.
struct Still<'a> {
    rom: &'a [u8],
    pins: (u8, u8, bool, bool),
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

/// The bus of one of the two UPI-41s that are wired to each other: port 1 of one is port 1 and `T1`
/// of the other.
struct Wired<'a> {
    rom: &'a [u8],
    mine: &'a mut u8,
    other: &'a mut u8,
    switches: u8,
}

impl Bus for Wired<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.rom[usize::from(address) & (self.rom.len() - 1)]
    }

    fn input(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        if port == 2 {
            return latch & self.switches;
        }
        *self.other |= 0xFE;
        latch & *self.other
    }

    fn output(&mut self, port: u8, value: u8, _at: u64) {
        if port == 1 {
            *self.mine = value;
        }
    }

    /// The bits' clock: 12 MHz over 2,048.
    fn t0(&mut self, at: u64) -> bool {
        (at + 1) * 30 / 1024 & 1 != 0
    }

    fn t1(&mut self, _at: u64) -> bool {
        *self.other & 2 != 0
    }
}

/// Gladiator's four.
#[derive(Clone, Debug)]
pub struct Four {
    /// The main Z80's, and the sound Z80's that it talks to.
    pair: [Upi; 2],
    wires: [u8; 2],
    /// The sound Z80's two for the controls.
    controls: [Upi; 2],
    /// The controls' ports: what is on each of their pins.
    pins: [(u8, u8, bool, bool); 2],
    /// The DIP switches as they are on the pair's port 2.
    switches: [u8; 2],
    /// The order in which each player's two buttons were pressed.
    order: [u8; 2],
    buttons: [u8; 2],
}

impl Four {
    /// The chips with their programs: the main Z80's, the one it talks to, and the two for the
    /// controls.
    pub fn new([main, sound, coins, sticks]: [&[u8]; 4]) -> Self {
        // The programs of the last two were read badly: their first byte has to be `IN A,DBB`.
        let mend = |rom: &[u8]| {
            let mut rom = rom.to_vec();
            rom[0] = 0x22;
            Upi::new(Model::I8741, &rom)
        };
        Self {
            pair: [Upi::new(Model::I8741, main), Upi::new(Model::I8742, sound)],
            wires: [0xFF; 2],
            controls: [mend(coins), mend(sticks)],
            pins: [(0xFF, 0xFF, true, true); 2],
            switches: [0xFF; 2],
            order: [0xFF; 2],
            buttons: [0x30; 2],
        }
    }

    /// The controls for the next frame: `IN0`, `IN1`, `IN2`, `COINS`, and the two banks of switches.
    pub fn set_ports(&mut self, [in0, in1, in2, coins, dsw1, dsw2]: [u8; 6]) {
        for (n, v) in [in0, in1].into_iter().enumerate() {
            let order = &mut self.order[n];
            let changed = self.buttons[n] ^ v;
            if changed & !v & 0x10 != 0 {
                *order = *order & !2 | (*order & 1) << 1;
            }
            if changed & 0x20 != 0 {
                *order = *order & !1 | u8::from(v & 0x20 == 0);
            }
            self.buttons[n] = v & 0x30;
        }
        let coin = |bit: u8| coins >> bit & 1 != 0;
        self.pins =
            [(self.order[0] & in2, self.order[1], coin(3), coin(2)), (in0, in1, coin(1), coin(0))];
        let swap = [2, 3, 4, 5, 6, 7, 1, 0].iter().fold(0, |v, b| v << 1 | dsw2 >> b & 1);
        self.switches = [dsw1.reverse_bits(), swap];
    }

    /// Runs the wired pair to `until`, one instruction at a time.
    fn run_pair(&mut self, until: u64) {
        let [a, b] = &mut self.pair;
        let [wa, wb] = &mut self.wires;
        loop {
            let (ta, tb) = (a.cpu.cycles(), b.cpu.cycles());
            if ta.min(tb) >= until {
                break;
            }
            if ta <= tb {
                let switches = self.switches[0];
                let mut bus = Wired { rom: &a.rom, mine: wa, other: wb, switches };
                step_mcs48("ucpu", &mut a.cpu, &mut bus);
            } else {
                let switches = self.switches[1];
                let mut bus = Wired { rom: &b.rom, mine: wb, other: wa, switches };
                step_mcs48("csnd", &mut b.cpu, &mut bus);
            }
        }
    }

    /// Runs all to `until`.
    pub fn run(&mut self, until: u64) {
        self.run_pair(until);
        for ((c, pins), tag) in self.controls.iter_mut().zip(self.pins).zip(CONTROLS) {
            c.run(tag, pins, until);
        }
    }

    /// The main Z80's side of chip 0, and the sound Z80's of chips 1 to 3, after the instruction that
    /// is under way at `at`.
    fn chip(&mut self, n: usize, at: u64) -> &mut Upi {
        let at = at + u64::from(n == 0);
        if n < 2 {
            self.run_pair(at);
            &mut self.pair[n]
        } else {
            let c = &mut self.controls[n - 2];
            c.run(CONTROLS[n - 2], self.pins[n - 2], at);
            c
        }
    }

    /// A Z80 reads chip `n`'s data, or its status.
    pub fn read(&mut self, n: usize, status: bool, at: u64) -> u8 {
        self.chip(n, at).cpu.master_read(status)
    }

    /// A Z80 writes data or a command to chip `n`.
    pub fn write(&mut self, n: usize, command: bool, value: u8, at: u64) {
        self.chip(n, at).cpu.master_write(command, value);
    }

    /// The reset line of the two for the controls.
    pub fn hold_controls(&mut self, on: bool, at: u64) {
        for n in 2..4 {
            let c = self.chip(n, at);
            if c.held != on {
                c.hold(on);
            }
        }
    }
}

impl Stateful for Four {
    fn state(&mut self, io: &mut StateIo) {
        for c in self.pair.iter_mut().chain(&mut self.controls) {
            c.state(io);
        }
        self.wires.state(io);
        self.order.state(io);
        self.buttons.state(io);
    }
}

/// Ping-Pong King's link, as its two programs expect it.
#[derive(Clone, Debug, Default)]
pub struct Told {
    answer: u8,
    asked: u8,
    running: bool,
    /// Which of three questions it answers: the coins, player 1's controls or player 2's.
    state: u8,
    second: bool,
    /// The sound Z80's side: a byte has come.
    came: bool,
    latch: u8,
    /// `P1`, `P2`, `SYSTEM`, `DSW1`, `DSW2` and `DSW3`.
    pub ports: [u8; 6],
}

impl Told {
    /// At reset.
    pub fn new(ports: [u8; 6]) -> Self {
        Self { answer: (ports[3] & 0x1F) << 2, ports, ..Self::default() }
    }

    fn question(&mut self) {
        match self.asked {
            0x41 => self.state = 1,
            0x42 => self.state = 2,
            0x44 => self.state = 3,
            _ => {}
        }
    }

    /// The main Z80 reads.
    pub fn main_read(&mut self, status: bool) -> u8 {
        if status {
            return 1;
        }
        if self.running {
            let [p1, p2, system, _, _, dsw3] = self.ports;
            if self.state != 0 {
                self.second = !self.second;
                self.answer = match (self.state, self.second) {
                    (1, true) => dsw3 & 0x9F | 0x20,
                    (1, false) => system & 0x9F,
                    (_, true) => 0x17,
                    (2, false) => p1 & 0x3F | system & 0x80,
                    _ => p2 & 0x3F | system & 0x80,
                };
            }
            if self.answer.count_ones() % 2 != 0 {
                self.answer |= 0x40;
            }
        }
        self.answer
    }

    /// The main Z80 writes.
    pub fn main_write(&mut self, command: bool, value: u8) {
        if !command {
            self.asked = value;
            self.came = true;
            self.latch = value;
            return self.question();
        }
        match value {
            0 | 1 => {
                self.answer = 0x40;
                if value == 0 {
                    self.state = 0;
                }
            }
            2 => self.answer = (self.ports[4] & 0x1F) << 2,
            3 => self.question(),
            _ => return,
        }
        self.running = value == 3;
    }

    /// The sound Z80 reads.
    pub const fn sound_read(&self, status: bool) -> u8 {
        match (status, self.came) {
            (true, _) => 1,
            (_, true) => self.latch,
            _ => 0x40,
        }
    }

    /// The sound Z80 has taken the byte.
    pub const fn taken(&mut self) {
        self.came = false;
    }
}

impl Stateful for Told {
    fn state(&mut self, io: &mut StateIo) {
        self.answer.state(io);
        self.asked.state(io);
        self.running.state(io);
        self.state.state(io);
        self.second.state(io);
        self.came.state(io);
        self.latch.state(io);
    }
}
