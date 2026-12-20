//! Orca's sound board: a Z80 that answers the game's commands, and an AY-3-8910 whose port A sets how
//! often the Z80 is interrupted.

use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use crate::kit::chips::Ay;
use crate::state_all;

struct Player {
    rom: Box<[u8; 0x2000]>,
    ram: Box<[u8; 0x400]>,
    /// The game's command, whether it waits, and the answer.
    command: u8,
    waits: bool,
    answer: u8,
    ay: Ay,
    /// Interrupts: allowed, port A's last value, how many a frame, since when, and the next one.
    on: bool,
    chosen: u8,
    often: u64,
    since: u64,
    count: u64,
    /// The values of port A that count, with their interrupts a frame.
    choices: [(u8, u64); 2],
    /// Cycles in a frame, over 1,000.
    frame: u64,
}

impl Player {
    fn due(&self) -> u64 {
        if self.often == 0 {
            return u64::MAX;
        }
        self.since + (self.count * self.frame).div_ceil(1_000 * self.often)
    }
}

impl Bus for Player {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0..0x2000 => self.rom[usize::from(address)],
            0x2000..0x2400 => self.ram[usize::from(address & 0x3FF)],
            0x6000 => {
                self.waits = false;
                self.command
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x2000..0x2400 => self.ram[usize::from(address & 0x3FF)] = value,
            0x4000 => self.on = value & 1 != 0,
            0x6000 => self.answer = value,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port & 0xFF {
            0 => self.ay.address(value),
            1 => {
                self.ay.write(value, at / 2);
                if self.ay.latched() == 14 && value != self.chosen {
                    self.chosen = value;
                    if value == 0 {
                        self.often = 0;
                    } else if let Some(&(_, often)) = self.choices.iter().find(|c| c.0 == value) {
                        (self.often, self.since, self.count) = (often, at, 1);
                    }
                }
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.waits
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }

    fn nmi(&mut self, at: u64) -> bool {
        let mut falls = false;
        while self.due() <= at {
            self.count += 1;
            falls = self.on;
        }
        falls
    }

    fn next_nmi(&mut self, _at: u64) -> u64 {
        self.due()
    }
}

/// The board. Its clock is the game's.
pub struct Sound {
    cpu: Cpu,
    player: Player,
}

impl Sound {
    /// The board with its program, the cycles in 1,000 frames, and what port A can ask for.
    pub fn new(rom: Box<[u8; 0x2000]>, frame: u64, choices: [(u8, u64); 2]) -> Self {
        Self {
            cpu: crate::z80::power_on(),
            player: Player {
                rom,
                ram: Box::new([0; 0x400]),
                command: 0,
                waits: false,
                answer: 0,
                ay: Ay::ay38910(),
                on: false,
                chosen: 0,
                often: 0,
                since: 0,
                count: 1,
                choices,
                frame,
            },
        }
    }

    /// Runs to the cycle `at`.
    pub fn run_to(&mut self, at: u64) {
        crate::kit::run_z80("audiocpu", &mut self.cpu, &mut self.player, at, 100);
        self.player.ay.run_to(at / 2);
    }

    /// The game's command.
    pub fn command(&mut self, value: u8, at: u64) {
        self.run_to(at);
        (self.player.command, self.player.waits) = (value, true);
    }

    /// The answer.
    pub fn answer(&mut self, at: u64) -> u8 {
        self.run_to(at);
        self.player.answer
    }

    /// Adds the frame's sound.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        self.player.ay.mix(mixer, 183);
    }

    /// The reset pin.
    pub fn reset(&mut self) {
        self.cpu.reset();
        self.player.ay.reset();
        (self.player.waits, self.player.on) = (false, false);
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        let p = &mut self.player;
        state_all!(io, self.cpu, p.ram, p.command, p.waits, p.answer, p.ay, p.on, p.chosen);
        state_all!(io, p.often, p.since, p.count);
        p.often = p.often.min(64);
        p.count = p.count.max(1);
    }
}
