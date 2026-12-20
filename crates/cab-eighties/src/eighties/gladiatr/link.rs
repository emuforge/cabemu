//! What is between the two Z80s: in Gladiator four UPI-41s, two of which are wired to each other,
//! and in Ping-Pong King the same chips, whose programs nobody has read out of them.

use forge_mcs48::Model;
use forge_state::{StateIo, Stateful};

use crate::eighties::common::upi::{Pair, Pins, Upi};

/// Gladiator's four.
#[derive(Clone, Debug)]
pub struct Four {
    /// The main Z80's, and the sound Z80's that it talks to.
    pair: Pair,
    /// The sound Z80's two for the controls.
    controls: [Upi; 2],
    /// What is on each of their pins.
    pins: [Pins; 2],
    /// The order in which each player's two buttons were pressed.
    order: [u8; 2],
    buttons: [u8; 2],
}

impl Four {
    /// The chips with their programs: the main Z80's, the one it talks to, and the two for the
    /// controls.
    pub fn new([main, sound, coins, sticks]: [&[u8]; 4]) -> Self {
        // The programs of the last two were read badly: their first byte has to be `IN A,DBB`.
        let mend = |rom: &[u8], tag| {
            let mut rom = rom.to_vec();
            rom[0] = 0x22;
            Upi::new(Model::I8741, &rom, tag)
        };
        Self {
            pair: Pair::new([
                Upi::new(Model::I8741, main, "ucpu"),
                Upi::new(Model::I8742, sound, "csnd"),
            ]),
            controls: [mend(coins, "cctl"), mend(sticks, "ccpu")],
            pins: [(0xFF, 0xFF, true, true); 2],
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
        self.pair.ports = [[0xFF, dsw1.reverse_bits()], [0xFF, swap]];
    }

    /// Runs all to `until`.
    pub fn run(&mut self, until: u64) {
        self.pair.run(until);
        for (c, pins) in self.controls.iter_mut().zip(self.pins) {
            c.run(pins, until);
        }
    }

    /// The main Z80's side of chip 0, after the instruction that is under way at `at`, and the sound
    /// Z80's of chips 1 to 3.
    fn chip(&mut self, n: usize, at: u64) -> &mut Upi {
        if n < 2 {
            return self.pair.at(n, at + u64::from(n == 0));
        }
        let c = &mut self.controls[n - 2];
        c.run(self.pins[n - 2], at);
        c
    }

    /// A Z80 reads chip `n`'s data, or its status.
    pub fn read(&mut self, n: usize, status: bool, at: u64) -> u8 {
        self.chip(n, at).read(status)
    }

    /// A Z80 writes data or a command to chip `n`.
    pub fn write(&mut self, n: usize, command: bool, value: u8, at: u64) {
        self.chip(n, at).write(command, value);
    }

    /// The reset line of the two for the controls.
    pub fn hold_controls(&mut self, on: bool, at: u64) {
        for n in 2..4 {
            self.chip(n, at).hold(on);
        }
    }
}

impl Stateful for Four {
    fn state(&mut self, io: &mut StateIo) {
        self.pair.state(io);
        for c in &mut self.controls {
            c.state(io);
        }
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
            if !self.answer.count_ones().is_multiple_of(2) {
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
