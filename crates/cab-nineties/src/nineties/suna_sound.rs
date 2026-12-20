//! The sound of SunA's 68000 boards: a Z80 for the music, and one or two more that do nothing but send samples from
//! their ROM to DACs of 4 bits.
//!
//! A port of MAME 0.289's `src/mame/suna/suna16.cpp` (BSD-3-Clause, Luca Elia).

use cab_sched::AudioMixer;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_ym2151::Ym2151;
use forge_z80::{Bus, Cpu};

use super::kit::{Clocked, Level};

/// Clocks of a sample of the DACs and the AY-3-8910.
const BIN: u64 = 64;

/// A Z80 that plays samples. It has no RAM.
struct PlayerParts {
    rom: Vec<u8>,
    /// Where the bank begins in the Z80's space.
    window: usize,
    bank: u8,
    command: u8,
    dacs: [Level; 4],
}

impl Bus for PlayerParts {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        let place = if a < self.window { a } else { usize::from(self.bank) << 16 | a };
        self.rom.get(place).copied().unwrap_or(0xFF)
    }

    fn write(&mut self, _address: u16, _value: u8, _at: u64) {}

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if port & 0xFF == 0 { self.command } else { 0xFF }
    }

    #[inline(always)]
    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let port = usize::from(port & 0xFF);
        if port == 3 && self.window < 0x1_0000 {
            self.bank = value & 7 & ((self.rom.len() >> 16).next_power_of_two() - 1) as u8;
        } else if let Some(dac) = self.dacs.get_mut(port) {
            dac.run_to(at);
            dac.now = i32::from(value & 15) * 4096 - 0x8000;
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }
}

struct Player {
    cpu: Cpu,
    parts: PlayerParts,
}

impl Player {
    fn new(rom: &[u8], window: usize) -> Self {
        let dacs = std::array::from_fn(|_| Level::new(BIN));
        let parts = PlayerParts { rom: rom.to_vec(), window, bank: 0, command: 0, dacs };
        Self { cpu: cab_board::z80::power_on(), parts }
    }

    fn run_to(&mut self, until: u64) {
        if self.cpu.cycles() < until {
            crate::trace::run_z80_as("pcm1", &mut self.cpu, &mut self.parts, until);
        }
    }
}

/// What makes the music.
enum Chips {
    Opm(Box<Clocked<Ym2151>>),
    /// Best of Best's YM3526 and AY-3-8910, with the register that is addressed, its channels on the left
    /// and the right, and the clock up to which they are made.
    Opl(Box<Clocked<Opl>>, Box<Ym2149>, u8, [Vec<i16>; 2], u64),
}

struct Parts {
    rom: Vec<u8>,
    ram: Box<[u8; 0x800]>,
    chips: Chips,
    command: u8,
    players: Vec<Player>,
    /// The players' clock in this Z80's: numerator and denominator.
    ratio: (u64, u64),
}

/// What a channel of the AY gives at each of its sixteen levels, of the loudest: voltages that Matthew
/// Westcott measured on an AY-3-8910 and published in 2001.
const AY: [f32; 16] = [
    0.0, 0.0137, 0.0205, 0.0291, 0.0423, 0.0618, 0.0847, 0.1369, 0.1691, 0.2647, 0.3527, 0.4499,
    0.5704, 0.6873, 0.8482, 1.0,
];
/// The loudest level of one channel.
const AY_LEVEL: f32 = 9_000.0;

impl Parts {
    /// A byte for player `n`, after it has caught up.
    fn tell(&mut self, n: usize, value: u8, at: u64) {
        if let Some(player) = self.players.get_mut(n) {
            player.run_to(at * self.ratio.0 / self.ratio.1);
            player.parts.command = value;
        }
    }

    /// Makes the AY's samples up to `at`.
    fn run_ay(&mut self, at: u64) {
        if let Chips::Opl(_, ay, _, out, made) = &mut self.chips {
            while *made + BIN <= at {
                for (side, out) in out.iter_mut().enumerate() {
                    out.push((AY[usize::from(ay.channel(side) & 15)] * AY_LEVEL) as i16);
                }
                // A quarter of the Z80's clock.
                ay.clock_many(BIN as u32 / 4);
                *made += BIN;
            }
        }
    }
}

impl Bus for Parts {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match &mut self.chips {
            Chips::Opm(opm) => match address {
                0xF000..=0xF7FF => self.ram[a & 0x7FF],
                0xF800 | 0xF801 => opm.read(address as u8 & 1, at),
                0xFC00 => self.command,
                _ => self.rom[a],
            },
            Chips::Opl(..) => match address {
                0..=0xBFFF => self.rom[a],
                0xE000..=0xE7FF => self.ram[a & 0x7FF],
                0xF800 => self.command,
                _ => 0xFF,
            },
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        if let Chips::Opm(opm) = &mut self.chips {
            match address {
                0xF000..=0xF7FF => self.ram[a & 0x7FF] = value,
                0xF800 | 0xF801 => opm.write(address as u8 & 1, value, at),
                // A board with one player has its latch where the other has the command.
                0xFC00 if self.players.len() == 1 => self.tell(0, value, at),
                0xFD00 => self.tell(0, value, at),
                0xFE00 => self.tell(1, value, at),
                _ => {}
            }
            return;
        }
        match address {
            0xE000..=0xE7FF => self.ram[a & 0x7FF] = value,
            0xF000 => self.tell(0, value, at),
            0xC000..=0xC003 => {
                self.run_ay(at);
                if let Chips::Opl(opl, ay, register, ..) = &mut self.chips {
                    match address & 3 {
                        2 => *register = value,
                        3 if *register < 16 => ay.write(*register, value),
                        3 => {}
                        port => opl.write(port as u8, value, at),
                    }
                }
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        match &mut self.chips {
            Chips::Opm(_) => false,
            Chips::Opl(opl, ..) => opl.irq(at),
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        match &self.chips {
            Chips::Opm(_) => u64::MAX,
            Chips::Opl(opl, ..) => opl.next_irq(at),
        }
    }
}

/// The sound board.
pub struct Sound {
    cpu: Cpu,
    parts: Parts,
    /// The Z80's clock in Hz.
    clock: u64,
    /// The DACs' level, of 256.
    dacs: i32,
}

/// The clock of the YM2151 and of its Z80 in Hz.
const FM: u64 = 14_318_181 / 4;

impl Sound {
    /// With a YM2151 at `levels.0` of 1,024 and the DACs at `levels.1` of 256: the Z80s' programs, and where the
    /// players' bank begins.
    #[must_use]
    pub fn fm(program: &[u8], players: &[&[u8]], window: usize, levels: (i32, i32)) -> Self {
        let opm = Clocked::new(Ym2151::new(), FM, 64, FM, levels.0);
        let players = players.iter().map(|rom| Player::new(rom, window)).collect();
        // The players run at a sixth of 32 MHz.
        Self::new(program, Chips::Opm(Box::new(opm)), players, FM, (16_000_000, 3 * FM), levels.1)
    }

    /// Best of Best's, with its Z80s at 6 MHz.
    #[must_use]
    pub fn best(program: &[u8], player: &[u8]) -> Self {
        const CLOCK: u64 = 6_000_000;
        let opl = Clocked::new(Opl::ym3526(), 3_000_000, 72, CLOCK, 256);
        let ay = Box::new(Ym2149::ay38910());
        let chips = Chips::Opl(Box::new(opl), ay, 0, [Vec::new(), Vec::new()], 0);
        let players = vec![Player::new(player, 0x1_0000)];
        Self::new(program, chips, players, CLOCK, (1, 1), 51)
    }

    fn new(
        program: &[u8],
        chips: Chips,
        players: Vec<Player>,
        clock: u64,
        ratio: (u64, u64),
        dacs: i32,
    ) -> Self {
        let mut rom = program.to_vec();
        rom.resize(0x1_0000, 0xFF);
        let ram = Box::new([0; 0x800]);
        let parts = Parts { rom, ram, chips, command: 0, players, ratio };
        Self { cpu: cab_board::z80::power_on(), parts, clock, dacs }
    }

    /// Power on. The board's time goes on.
    pub fn reset(&mut self) {
        let restart = |cpu: &mut Cpu| {
            let now = cpu.cycles();
            *cpu = cab_board::z80::power_on();
            cpu.reset();
            cpu.set_cycles(now);
            now
        };
        let now = restart(&mut self.cpu);
        let p = &mut self.parts;
        p.ram.fill(0);
        p.command = 0;
        match &mut p.chips {
            Chips::Opm(opm) => opm.reset(now),
            Chips::Opl(opl, ay, register, out, made) => {
                opl.reset(now);
                **ay = Ym2149::ay38910();
                *register = 0;
                out.iter_mut().for_each(Vec::clear);
                *made = now;
            }
        }
        for player in &mut p.players {
            let now = restart(&mut player.cpu);
            (player.parts.bank, player.parts.command) = (0, 0);
            for dac in &mut player.parts.dacs {
                dac.run_to(now);
                dac.now = 0;
            }
        }
    }

    /// Runs the music's Z80 up to the main processor's cycle `cycles` at `clock` Hz.
    pub fn run_to(&mut self, cycles: u64, clock: u64) {
        let until = (u128::from(cycles) * u128::from(self.clock) / u128::from(clock)) as u64;
        if self.cpu.cycles() < until {
            crate::trace::run_z80_as("audiocpu", &mut self.cpu, &mut self.parts, until);
        }
    }

    /// A command from the main processor.
    pub fn send(&mut self, value: u8) {
        self.parts.command = value;
    }

    /// Adds this frame's sound to `mixer`.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        let now = self.cpu.cycles();
        self.parts.run_ay(now);
        let p = &mut self.parts;
        let both = |left: &[i16], right: &[i16]| -> Vec<i16> {
            left.iter().zip(right).flat_map(|(&l, &r)| [l, r]).collect()
        };
        match &mut p.chips {
            Chips::Opm(opm) => opm.mix(mixer, now),
            Chips::Opl(opl, _, _, out, _) => {
                opl.mix(mixer, now);
                mixer.mix_resampled_stereo(&both(&out[0], &out[1]), 256);
                out.iter_mut().for_each(Vec::clear);
            }
        }
        for player in &mut p.players {
            player.run_to(now * p.ratio.0 / p.ratio.1);
            let now = player.cpu.cycles();
            let dacs = &mut player.parts.dacs;
            dacs.iter_mut().for_each(|dac| dac.run_to(now));
            for pair in dacs.as_chunks::<2>().0 {
                mixer.mix_resampled_stereo(&both(&pair[0].out, &pair[1].out), self.dacs);
            }
            dacs.iter_mut().for_each(|dac| dac.out.clear());
        }
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        let p = &mut self.parts;
        io.bytes(&mut p.ram[..]);
        p.command.state(io);
        match &mut p.chips {
            Chips::Opm(opm) => opm.state(io),
            Chips::Opl(opl, ay, register, out, made) => {
                opl.state(io);
                ay.state(io);
                register.state(io);
                made.state(io);
                if io.loading() {
                    out.iter_mut().for_each(Vec::clear);
                }
            }
        }
        for player in &mut p.players {
            player.cpu.state(io);
            player.parts.bank.state(io);
            player.parts.command.state(io);
            for dac in &mut player.parts.dacs {
                dac.state(io);
            }
        }
    }
}
