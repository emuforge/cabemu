//! Gottlieb's first video sound board (MA-216, and MA-309 without speech): a 6502 with a 6532
//! RIOT, an 8-bit DAC and a Votrax SC-01 whose clock comes from a second DAC.
//!
//! From MAME 0.289's `src/mame/shared/gottlieb_a.cpp` by Aaron Giles (BSD-3-Clause). The speech
//! chip is `forge-votrax`, which needs no dump of it.

use forge_6502::{Bus, Cpu, Variant};
use forge_riot::Riot;
use forge_state::{StateIo, Stateful};
use forge_votrax::{CLOCKS_PER_SAMPLE, Sc01};

use super::bins::Bins;

/// Four times the 6502's clock, the board's crystal.
pub const CRYSTAL: u64 = 3_579_545;
/// The RIOT's pin A6 is not connected.
const PA6: u8 = 0x40;

/// The parts on the 6502's bus.
#[derive(Clone, Debug)]
struct Chips {
    rom: Box<[u8; 0x2000]>,
    riot: Riot,
    /// Clocks run, the 6502's own count.
    now: u64,
    dac: u8,
    dac_at: u64,
    dac_out: Bins,
    speech: Option<Speech>,
    render: bool,
}

/// The Votrax on its variable clock.
#[derive(Clone, Debug)]
struct Speech {
    chip: Sc01,
    /// The chip's clock in Hz.
    clock: u32,
    /// The 6502's clock that the chip was brought up to.
    at: u64,
    /// The chip's output and what is left of its sample: a sample is 18 of its clocks, counted in
    /// units of a [`CRYSTAL`]th of one.
    level: i32,
    left: u64,
    /// The 6502's clock at which the chip next asks for a phoneme.
    due: u64,
    /// It was given a phoneme since power on.
    spoken: bool,
    out: Bins,
}

/// Units in one of the chip's samples.
const SAMPLE: u64 = CLOCKS_PER_SAMPLE as u64 * CRYSTAL;

impl Speech {
    fn new() -> Self {
        let mut s = Self {
            chip: Sc01::new(),
            clock: clock_for(0),
            at: 0,
            level: 0,
            left: SAMPLE,
            due: u64::MAX,
            spoken: false,
            out: Bins::default(),
        };
        s.plan();
        s
    }

    /// Works out when the chip next asks for a phoneme.
    fn plan(&mut self) {
        self.due = match self.chip.samples_to_request() {
            Some(n) if n > 0 => {
                let units = self.left + u64::from(n - 1) * SAMPLE;
                self.at + units.div_ceil(4 * u64::from(self.clock))
            }
            _ => u64::MAX,
        };
    }

    fn run_to(&mut self, now: u64) {
        while self.at < now {
            let n = u64::from(self.out.left()).min(now - self.at);
            let mut units = n * 4 * u64::from(self.clock);
            let whole = units as i64;
            let mut sum = 0i64;
            while units >= self.left {
                sum += i64::from(self.level) * self.left as i64;
                units -= self.left;
                self.left = SAMPLE;
                self.level = i32::from(self.chip.sample());
            }
            sum += i64::from(self.level) * units as i64;
            self.left -= units;
            self.out.add(sum * n as i64 / whole, n as u32);
            self.at += n;
        }
        if self.due <= now {
            self.plan();
        }
    }
}

/// The speech clock that the second DAC's value gives: MAME's estimate, as nobody has published
/// a measurement of the board.
fn clock_for(dac: u8) -> u32 {
    (950_000 + (i32::from(dac.max(0x40)) - 0xA0) * 5_500) as u32
}

impl Chips {
    fn tick(&mut self) {
        self.now += 1;
        self.riot.tick_one();
        if let Some(s) = &mut self.speech
            && self.now >= s.due
        {
            s.run_to(self.now);
        }
    }

    fn set_dac(&mut self, value: u8) {
        self.flush_dac();
        self.dac = value;
    }

    fn flush_dac(&mut self) {
        let n = (self.now - self.dac_at) as u32;
        self.dac_out.hold(i32::from(self.dac) * 257 - 32768, n);
        self.dac_at = self.now;
    }

    /// Reads that change nothing until a write, an interrupt or the RIOT's next underflow.
    fn peek(&self, address: u16) -> Option<u8> {
        match (address >> 12) & 7 {
            0 if address & 0x200 == 0 => Some(self.riot.read_ram(address)),
            6 | 7 => Some(self.rom[usize::from(address & 0x1FFF)]),
            _ => None,
        }
    }
}

impl Bus for Chips {
    fn read(&mut self, address: u16) -> u8 {
        self.tick();
        match (address >> 12) & 7 {
            0 if address & 0x200 == 0 => self.riot.read_ram(address),
            0 => {
                // PB7 is A/R inverted: low when the chip asks for a phoneme.
                let asks = self.speech.as_ref().is_some_and(|s| s.chip.request());
                self.riot.set_port_b_in(if asks { 0x7F } else { 0xFF });
                self.riot.read_reg(address)
            }
            6 | 7 => self.rom[usize::from(address & 0x1FFF)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        self.tick();
        match (address >> 12) & 7 {
            0 if address & 0x200 == 0 => self.riot.write_ram(address, value),
            0 => self.riot.write_reg(address, value),
            1 => self.set_dac(value),
            2 => {
                if let Some(s) = &mut self.speech {
                    s.run_to(self.now);
                    s.chip.set_inflection(value >> 6);
                    s.chip.write(!value & 0x3F);
                    s.spoken = true;
                    s.plan();
                }
            }
            3 => {
                if let Some(s) = &mut self.speech {
                    s.run_to(self.now);
                    s.clock = clock_for(value);
                    s.plan();
                }
            }
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        // A/R is already high at power on: that is no edge.
        self.speech.as_ref().is_some_and(|s| s.spoken && s.chip.request())
    }

    fn irq(&mut self) -> bool {
        self.riot.irq()
    }

    fn program(&mut self, address: u16) -> Option<[u8; 3]> {
        let at = usize::from(address & 0x1FFF);
        (address & 0x6000 == 0x6000).then(|| self.rom.get(at..at + 3))?.map(|b| [b[0], b[1], b[2]])
    }

    fn read_known(&mut self, _address: u16, value: u8) -> u8 {
        self.tick();
        value
    }
}

/// The board.
#[derive(Clone, Debug)]
pub struct Sound1 {
    cpu: Cpu,
    chips: Chips,
}

impl Sound1 {
    /// The board with `rom` (its 8 KiB at 0x6000) and the speech chip if `speech`.
    #[must_use]
    pub fn new(rom: &[u8], speech: bool) -> Self {
        let mut bytes = Box::new([0xFF; 0x2000]);
        let n = rom.len().min(0x2000);
        bytes[..n].copy_from_slice(&rom[..n]);
        let mut riot = Riot::new();
        riot.set_port_a_in(0xFF);
        Self {
            cpu: Cpu::new(Variant::Nmos),
            chips: Chips {
                rom: bytes,
                riot,
                now: 0,
                dac: 0,
                dac_at: 0,
                dac_out: Bins::default(),
                speech: speech.then(Speech::new),
                render: true,
            },
        }
    }

    /// The main board's reset line.
    pub fn reset(&mut self) {
        self.cpu.reset();
        self.chips.riot.reset();
    }

    /// Starts a frame of sound.
    pub fn begin_frame(&mut self, render: bool) {
        self.chips.render = render;
        self.chips.dac_out.begin_frame();
        if let Some(s) = &mut self.chips.speech {
            s.out.begin_frame();
        }
    }

    /// A command from the main board, at the 6502's clock `at`. Its low six bits are inverted, and
    /// the low four not all being 1 gives an edge on PA7.
    pub fn command(&mut self, value: u8, at: u64) {
        self.run_to(at);
        let edge = if value & 0x0F == 0x0F { 0 } else { 0x80 };
        self.chips.riot.set_port_a_in((!value & 0x3F) | PA6 | edge);
    }

    /// Runs the 6502 to its clock `target`.
    pub fn run_to(&mut self, target: u64) {
        while self.cpu.cycles() < target && !self.cpu.halted() {
            let from = self.cpu.pc;
            self.cpu.step(&mut self.chips);
            if self.cpu.branched_back(from) {
                self.pass_wait(target);
            }
        }
    }

    /// Counts the rounds of a loop that waits, up to the next thing that can end it.
    fn pass_wait(&mut self, target: u64) {
        let chips = &self.chips;
        let until_timer = u64::from(chips.riot.clocks_to_underflow() - 1);
        let until_speech =
            chips.speech.as_ref().map_or(u64::MAX, |s| s.due.saturating_sub(chips.now + 1));
        let left = target.saturating_sub(self.cpu.cycles()).min(until_timer).min(until_speech);
        let passed = self.cpu.pass_wait(left, |a| chips.peek(a));
        self.chips.now += passed;
        self.chips.riot.tick(passed as u32);
    }

    /// Brings the outputs up to the 6502's clock, at the end of a frame.
    pub fn end_frame(&mut self) {
        self.chips.flush_dac();
        if let Some(s) = &mut self.chips.speech {
            s.run_to(self.chips.now);
        }
    }

    /// The frame's samples: the DAC's, then the speech chip's.
    #[must_use]
    pub fn outputs(&self) -> (&[i16], Option<&[i16]>) {
        (self.chips.dac_out.samples(), self.chips.speech.as_ref().map(|s| s.out.samples()))
    }
}

impl Stateful for Sound1 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GSN1", 1, |io, _| {
            self.cpu.state(io);
            let c = &mut self.chips;
            c.riot.state(io);
            c.now.state(io);
            c.dac.state(io);
            c.dac_at.state(io);
            c.dac_out.state(io);
            if let Some(s) = &mut c.speech {
                s.chip.state(io);
                s.clock.state(io);
                s.at.state(io);
                s.level.state(io);
                s.left.state(io);
                s.spoken.state(io);
                s.out.state(io);
                if io.loading() {
                    s.clock = s.clock.max(1);
                    s.left = s.left.clamp(1, SAMPLE);
                    s.plan();
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A board whose program is `code` at 0xF000 (0x7000), with the reset vector there.
    fn board(code: &[u8], speech: bool) -> Sound1 {
        let mut rom = vec![0xEA; 0x2000];
        rom[0x1000..0x1000 + code.len()].copy_from_slice(code);
        rom[0x1FFA..].copy_from_slice(&[0x00, 0xF1, 0x00, 0xF0, 0x00, 0xF2]);
        rom[0x1100] = 0x40;
        rom[0x1200] = 0x40;
        Sound1::new(&rom, speech)
    }

    #[test]
    fn a_command_reaches_port_a_inverted_with_its_edge_on_bit_7() {
        // LDA $0200; STA $10; JMP *-5
        let mut b = board(&[0xAD, 0x00, 0x02, 0x85, 0x10, 0x4C, 0x00, 0xF0], false);
        b.command(0x15, 100);
        b.run_to(200);
        assert_eq!(b.chips.riot.ram[0x10], 0x80 | 0x40 | (!0x15 & 0x3F));
        b.command(0x3F, 300);
        b.run_to(400);
        assert_eq!(b.chips.riot.ram[0x10], 0x40);
    }

    #[test]
    fn the_dac_gives_a_sample_for_each_16_clocks() {
        // LDA #$FF; STA $1000; JMP *
        let mut b = board(&[0xA9, 0xFF, 0x8D, 0x00, 0x10, 0x4C, 0x05, 0xF0], false);
        b.begin_frame(true);
        b.run_to(1600);
        b.end_frame();
        let (dac, speech) = b.outputs();
        assert!(dac.len() >= 100 && speech.is_none());
        assert_eq!(dac[99], 32767);
        assert!(dac[0] < 0);
    }

    #[test]
    fn a_waiting_board_keeps_its_clock_and_its_timer() {
        let code = [0x4C, 0x00, 0xF0];
        let mut b = board(&code, true);
        b.run_to(50_000);
        assert!(b.cpu.cycles() >= 50_000 && b.cpu.cycles() < 50_008);
        assert_eq!(b.cpu.cycles(), b.chips.now);
    }
}
