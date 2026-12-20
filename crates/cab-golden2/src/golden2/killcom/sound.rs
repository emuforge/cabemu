//! The sound board: a 6502 with a 6532 and an AY-3-8910.

use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_riot::Riot;
use forge_state::{StateIo, Stateful};

use crate::kit::chips::Ay;
use crate::kit::mos6502::{self, START, Side};
use crate::state_all;

struct Board {
    rom: Box<[u8; 0x800]>,
    riot: Riot,
    riot_at: u64,
    riot_due: u64,
    ay: Ay,
    now: u64,
}

impl Board {
    fn sync(&mut self) {
        self.riot.tick((self.now - self.riot_at) as u32);
        self.riot_at = self.now;
    }

    fn plan(&mut self) {
        self.riot_due = self.now + u64::from(self.riot.clocks_to_underflow());
    }

    /// Where the RAM is, and the registers of the 6532.
    const fn ram(address: u16) -> bool {
        address & 0xE800 == 0
    }

    const fn registers(address: u16) -> bool {
        address & 0xE800 == 0x0800
    }
}

impl Bus for Board {
    fn read(&mut self, address: u16) -> u8 {
        self.now += 1;
        match address {
            0xE000.. => self.rom[usize::from(address & 0x7FF)],
            _ if Self::ram(address) => self.riot.read_ram(address & 0x7F),
            _ if Self::registers(address) => {
                self.sync();
                let value = self.riot.read_reg(address & 0x1F);
                self.plan();
                value
            }
            0xA000..0xC000 if address & 3 == 1 => self.ay.read(),
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        self.now += 1;
        match address {
            0xE000.. => {}
            _ if Self::ram(address) => self.riot.write_ram(address & 0x7F, value),
            _ if Self::registers(address) => {
                self.sync();
                self.riot.write_reg(address & 0x1F, value);
                self.plan();
            }
            0xA000..0xC000 if address & 3 == 0 => self.ay.address(value),
            0xA000..0xC000 if address & 3 == 2 => self.ay.write(value, self.now * 2),
            _ => {}
        }
    }

    fn irq(&mut self) -> bool {
        if self.now >= self.riot_due {
            self.sync();
            self.plan();
        }
        self.riot.irq()
    }
}

impl Side for Board {
    fn now(&self) -> u64 {
        self.now
    }

    fn quiet_until(&self, until: u64) -> u64 {
        until.min(self.riot_due)
    }

    fn peek(&self, address: u16) -> Option<u8> {
        match address {
            0xE000.. => Some(self.rom[usize::from(address & 0x7FF)]),
            _ if Self::ram(address) => Some(self.riot.read_ram(address & 0x7F)),
            _ => None,
        }
    }

    fn pass(&mut self, cycles: u64) {
        self.now += cycles;
    }
}

/// The board.
pub struct Sound {
    cpu: Cpu,
    board: Board,
    /// The command with its strobe in bit 7.
    command: u8,
    held: bool,
}

impl Sound {
    /// The board with its program and the two banks of switches on the AY's ports.
    pub fn new(rom: Box<[u8; 0x800]>) -> Self {
        let mut board = Board {
            rom,
            riot: Riot::new(),
            riot_at: 0,
            riot_due: 0,
            ay: Ay::ay38910(),
            now: START,
        };
        board.plan();
        Self { cpu: Cpu::new(Variant::Nmos), board, command: 0xFF, held: false }
    }

    /// The switches.
    pub fn switches(&mut self, a: u8, b: u8) {
        self.board.ay.chip.set_port_a(a);
        self.board.ay.chip.set_port_b(b);
    }

    /// Runs to the cycle `at`, which both boards count alike.
    pub fn run_to(&mut self, at: u64) {
        if self.held {
            self.board.now = self.board.now.max(at);
        } else {
            mos6502::run("audiocpu", &mut self.cpu, &mut self.board, at);
        }
    }

    /// The command's seven lines and its strobe.
    pub fn command(&mut self, value: u8, at: u64) {
        if value != self.command {
            self.run_to(at);
            self.command = value;
            self.board.sync();
            self.board.riot.set_port_a_in(value);
            self.board.plan();
        }
    }

    /// The line that holds the board in reset while it is low.
    pub fn run(&mut self, on: bool, at: u64) {
        if on != self.held {
            return;
        }
        self.run_to(at);
        self.held = !on;
        if on {
            let b = &mut self.board;
            self.cpu.reset();
            b.sync();
            b.ay.run_to(b.now * 2);
            b.ay.reset();
            b.riot.reset();
            b.now += START;
            b.riot_at = b.now;
            b.plan();
        }
    }

    /// What the board answers on the 6532's port B.
    pub fn answer(&mut self, at: u64) -> u8 {
        self.run_to(at);
        self.board.riot.port_b_pins()
    }

    /// Adds the frame's sound.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        self.board.ay.run_to(self.board.now * 2);
        self.board.ay.mix(mixer, 125);
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        let b = &mut self.board;
        state_all!(io, self.cpu, b.riot, b.riot_at, b.riot_due, b.ay, b.now);
        state_all!(io, self.command, self.held);
        b.riot_at = b.riot_at.min(b.now);
    }
}
