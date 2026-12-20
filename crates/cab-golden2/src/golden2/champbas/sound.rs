//! The boards' second Z80: speech and drums through DACs, and the soccer games' music.

use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use crate::kit::chips::{Ay, Level};
use crate::state_all;

/// The soccer board's crystal over 4.
const SOCCER: u64 = 14_318_181;
/// Its interrupts a second: the DACs' and the music's.
const DACS: u64 = 4_000;
const MUSIC: u64 = 75;

struct Player {
    rom: Box<[u8; 0x10000]>,
    ram: Box<[u8; 0x800]>,
    command: u8,
    soccer: bool,
    /// The next interrupt of each kind, counted from power on, and whether the music's waits.
    dacs: u64,
    music: u64,
    irq: bool,
    levels: [Level; 2],
    ays: Vec<(Ay, u64)>,
}

/// The processor and its board.
pub struct Sound {
    cpu: Cpu,
    player: Player,
}

/// The processor's cycle at which the `n`th of `hz` events a second comes.
fn event(n: u64, hz: u64) -> u64 {
    (n * SOCCER).div_ceil(4 * hz)
}

impl Player {
    fn music_due(&mut self, at: u64) {
        while event(self.music, MUSIC) <= at {
            self.music += 1;
            self.irq = true;
        }
    }
}

impl Bus for Player {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        if self.soccer {
            return match a {
                0..0x9000 => self.rom[a],
                0xA000..0xA800 => self.ram[a & 0x7FF],
                0xC00D => self.command,
                _ => 0,
            };
        }
        match a >> 13 {
            0..=2 => self.rom[a],
            3 => self.command,
            7 => self.ram[a & 0x3FF],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        let level = (i32::from(value & 0x3F) - 0x20) << 8;
        if self.soccer {
            match a {
                0xA000..0xA800 => self.ram[a & 0x7FF] = value,
                0xC008..=0xC009 => self.levels[a & 1].set(level, at),
                0xC00C => self.command = 0,
                _ => {}
            }
            return;
        }
        match a >> 13 {
            5 => self.command = 0,
            6 => self.levels[0].set(level, at),
            7 => self.ram[a & 0x3FF] = value,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let port = port & 0xFF;
        let n = if self.ays.len() == 2 { port.wrapping_sub(0x8A) } else { port.wrapping_sub(0x82) };
        if let Some((ay, hz)) = self.ays.get_mut(usize::from(n / 4)).filter(|_| n & 2 == 0) {
            if n & 1 == 0 { ay.write(value, at * 4 * *hz / SOCCER) } else { ay.address(value) }
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        if self.soccer {
            self.music_due(at);
        }
        self.irq
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        if self.soccer { event(self.music, MUSIC) } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq = false;
        0xFF
    }

    fn nmi(&mut self, at: u64) -> bool {
        let due = self.soccer && event(self.dacs, DACS) <= at;
        self.dacs += u64::from(due);
        due
    }

    fn next_nmi(&mut self, _at: u64) -> u64 {
        if self.soccer { event(self.dacs, DACS) } else { u64::MAX }
    }
}

impl Sound {
    fn new(rom: Box<[u8; 0x10000]>, bin: u32, ays: Vec<(Ay, u64)>) -> Self {
        Self {
            cpu: crate::z80::power_on(),
            player: Player {
                rom,
                ram: Box::new([0; 0x800]),
                command: 0,
                soccer: !ays.is_empty(),
                dacs: 1,
                music: 1,
                irq: false,
                levels: [Level::new(bin), Level::new(bin)],
                ays,
            },
        }
    }

    /// Champion Base Ball's, which runs at the main processor's clock.
    pub fn base_ball(rom: Box<[u8; 0x10000]>) -> Self {
        Self::new(rom, 64, Vec::new())
    }

    /// The soccer games', with two music chips or four.
    pub fn soccer(rom: Box<[u8; 0x10000]>, second: bool) -> Self {
        let hz = SOCCER / 8;
        let clocks = if second { vec![hz; 2] } else { vec![1_940_000, hz, hz, hz] };
        Self::new(rom, 75, clocks.into_iter().map(|hz| (Ay::ay38910(), hz)).collect())
    }

    /// Runs to the cycle `at` of a clock of `clock` Hz.
    pub fn run_to(&mut self, at: u64, clock: u64) {
        let p = &mut self.player;
        let until = if p.soccer { at * SOCCER / (clock * 4) } else { at };
        crate::kit::run_z80("audiocpu", &mut self.cpu, p, until, 100);
        p.levels.iter_mut().for_each(|l| l.run_to(until));
        for (ay, hz) in &mut p.ays {
            ay.run_to(until * 4 * *hz / SOCCER);
        }
    }

    /// The game's command.
    pub fn command(&mut self, value: u8, at: u64, clock: u64) {
        self.run_to(at, clock);
        self.player.command = value;
    }

    /// Adds the frame's sound.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        let gain = if self.player.soccer { 307 } else { 717 };
        self.player.levels.iter_mut().for_each(|l| l.mix(mixer, gain));
        self.player.ays.iter_mut().for_each(|(ay, _)| ay.mix(mixer, 29));
    }

    /// The reset pin.
    pub fn reset(&mut self) {
        self.cpu.reset();
        (self.player.command, self.player.irq) = (0, false);
        self.player.ays.iter_mut().for_each(|(ay, _)| ay.reset());
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        let p = &mut self.player;
        state_all!(io, self.cpu, p.ram, p.command, p.dacs, p.music, p.irq);
        p.levels.iter_mut().for_each(|l| l.state(io));
        p.ays.iter_mut().for_each(|(ay, _)| ay.state(io));
    }
}
