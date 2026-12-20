//! The CAGE, Atari's sound board of 1994: a TMS320C31 with 64K words of RAM that sends samples
//! for four channels to its converters by DMA.
//!
//! Follows MAME 0.289's `shared/cage.cpp` (BSD-3-Clause, Aaron Giles). Time is the DSP's
//! instruction cycle, half of its 33.8688 MHz clock.

use std::collections::VecDeque;

use cab_board::trace;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_tms320c3x::{Bus, Tms320c31, line, reg};

/// The DSP's cycles in a second.
pub const CLOCK: u64 = 33_868_800 / 2;

/// Where the boot table is.
const BOOT: u32 = 0x40_0000;

/// The chip's own registers that matter, by their place from `$808000` on.
mod at {
    pub const DMA_CONTROL: usize = 0x00;
    pub const DMA_SOURCE: usize = 0x04;
    pub const DMA_COUNT: usize = 0x08;
    pub const TIMER: usize = 0x20;
    pub const PERIOD: usize = 0x28;
    pub const SERIAL_CONTROL: usize = 0x40;
    pub const RECEIVER: usize = 0x43;
    pub const SERIAL_PERIOD: usize = 0x46;
}

/// Converter samples that wait before the first one is heard, so that the DMA's next start may
/// come a little late.
const LEAD: usize = 16;

/// What the DSP is connected to.
struct Parts {
    ram: Vec<u32>,
    boot: Vec<u32>,
    rom: Vec<u32>,
    registers: [u32; 0x100],
    /// A command from the main processor, and an answer for it.
    command: u16,
    command_waits: bool,
    answer: u16,
    answer_waits: bool,
    /// The main processor's control register.
    control: u16,
    /// The cycle of the access.
    now: u64,
    /// The DMA runs; the cycle it ends at, and the cycles from one end to the next.
    dma: bool,
    /// Its registers were written.
    dma_set: bool,
    dma_ends: Option<(u64, u64)>,
    /// The cycle each timer ends at.
    timers: [Option<u64>; 2],
    /// Cycles in one word of the serial port.
    word: u64,
    /// Interrupts that came or went away since the DSP looked: a bit each.
    raised: u32,
    cleared: u32,
    /// What the program writes to in each turn of its main loop, and whether it did.
    turn: u32,
    turned: bool,
    /// Samples for the converters, left and right.
    samples: VecDeque<[i16; 2]>,
}

impl Parts {
    fn io_read(&self, i: usize) -> u32 {
        let v = self.registers[i] & 0xFFFF;
        if i == at::DMA_CONTROL { v & !0xC | if self.dma { 0xC } else { 0 } } else { v }
    }

    fn io_write(&mut self, i: usize, v: u32) {
        self.registers[i] = v;
        match i {
            0x00 | 0x04 | 0x06 | 0x08 => self.dma_set = true,
            0x20 | 0x24 | 0x28 => self.start_timer(0),
            0x30 | 0x34 | 0x38 => self.start_timer(1),
            0x40 | 0x44 | 0x46 => self.set_serial(),
            // The program sends words and looks at the receiver's frame signal, which the
            // converter for four channels answers.
            0x48 if self.word != 0
                && CLOCK / self.word == 22_050 * 4
                && self.registers[at::RECEIVER] & 0xFF == 0x62 =>
            {
                self.registers[at::RECEIVER] ^= 0x800;
            }
            _ => {}
        }
    }

    /// The DMA sends words to the serial port, one for each channel in turn. `inside` is the
    /// DSP's own RAM.
    fn start_dma(&mut self, inside: &[u32; 0x800]) {
        self.dma_set = false;
        let count = self.registers[at::DMA_COUNT] & 0xFF_FFFF;
        let on = self.registers[at::DMA_CONTROL] & 3 == 3 && count != 0;
        if on && !self.dma {
            let step = self.registers[at::DMA_CONTROL] >> 4 & 1;
            let from = self.registers[at::DMA_SOURCE];
            for n in (0..count / 4).take(0x4000) {
                let channel = |c: u32| {
                    let a = from + (n * 4 + c) * step;
                    let v = match a.checked_sub(0x80_9800) {
                        Some(i @ 0..0x800) => inside[i as usize],
                        _ => self.word_at(a),
                    };
                    i32::from(v as i16)
                };
                let left = (channel(1) + channel(2)) / 2;
                let right = (channel(0) + channel(3)) / 2;
                self.samples.push_back([left as i16, right as i16]);
            }
            if self.dma_ends.is_none() && self.word != 0 {
                let period = self.word * u64::from(count);
                self.dma_ends = Some((self.now + period, period));
            }
        } else if !on && self.dma {
            self.dma_ends = None;
        }
        self.dma = on;
    }

    fn start_timer(&mut self, n: usize) {
        let on = self.registers[at::TIMER + n * 16] & 0xC0 == 0xC0;
        match self.timers[n] {
            None if on => {
                let period = u64::from(self.registers[at::PERIOD + n * 16]).max(1) * 2;
                self.timers[n] = Some(self.now + period);
            }
            Some(_) if !on => self.timers[n] = None,
            _ => {}
        }
    }

    fn set_serial(&mut self) {
        let control = self.registers[at::SERIAL_CONTROL];
        let clock = if control & 4 != 0 { 4 } else { 2 };
        let period = u64::from(self.registers[at::SERIAL_PERIOD] & 0xFFFF);
        let bit = match period {
            0 if control & 4 != 0 => clock,
            0 => 0,
            p => clock * p,
        };
        self.word = bit * 8 * u64::from((control >> 18 & 3) + 1);
    }

    #[inline(always)]
    fn word_at(&self, a: u32) -> u32 {
        match a >> 22 & 3 {
            0 if a < 0x1_0000 => self.ram[a as usize],
            1 => self.boot.get((a & 0x3F_FFFF) as usize).copied().unwrap_or(0),
            3 => self.rom[(a & 0x3F_FFFF) as usize],
            _ => 0,
        }
    }

    /// The earliest cycle at which something ends.
    fn next(&self) -> u64 {
        let dma = self.dma_ends.map_or(u64::MAX, |(at, _)| at);
        self.timers.iter().flatten().fold(dma, |next, &at| next.min(at))
    }

    /// Ends what is due at cycle `now`.
    fn due(&mut self, now: u64) {
        self.now = now;
        if let Some((at, period)) = self.dma_ends
            && at <= now
        {
            if self.dma {
                self.dma_ends = Some((at + period, period));
                let count = self.registers[at::DMA_COUNT];
                let step = self.registers[at::DMA_CONTROL] >> 4 & 1;
                self.registers[at::DMA_SOURCE] += count * step;
                self.registers[at::DMA_COUNT] = 0;
                self.raised |= 1 << line::DINT;
                self.dma = false;
            } else {
                self.dma_ends = None;
            }
        }
        for n in 0..2 {
            if self.timers[n].is_some_and(|at| at <= now) {
                self.raised |= 1 << (line::TINT0 + n as u32);
                self.timers[n] = None;
                self.start_timer(n);
            }
        }
    }
}

impl Bus for Parts {
    #[inline(always)]
    fn read(&mut self, a: u32) -> u32 {
        if a < 0x1_0000 {
            return self.ram[a as usize];
        }
        match a {
            0x80_8000..=0x80_80FF => self.io_read((a & 0xFF) as usize),
            0xA0_0000 => {
                self.command_waits = false;
                self.cleared |= 1 << line::INT0;
                u32::from(self.command)
            }
            _ => self.word_at(a),
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u32, v: u32) {
        if a < 0x1_0000 {
            self.ram[a as usize] = v;
            self.turned |= a == self.turn;
            return;
        }
        match a {
            0x80_8000..=0x80_80FF => self.io_write((a & 0xFF) as usize, v),
            0xA0_0000 => {
                self.answer = v as u16;
                self.answer_waits = true;
            }
            _ => {}
        }
    }
}

/// The board.
pub struct Cage {
    dsp: Tms320c31,
    parts: Parts,
    held: bool,
    /// The converters' next sample, in DSP cycles, and whether they have begun.
    sample_at: u64,
    sounds: bool,
    out: Vec<i16>,
    last: [i16; 2],
}

impl Cage {
    /// The board with its boot table and its samples, both as words. `turn` is the RAM word that
    /// the program writes in each turn of its main loop: the DSP then waits 100 cycles.
    #[must_use]
    pub fn new(boot: Vec<u32>, mut rom: Vec<u32>, turn: u32) -> Self {
        rom.resize(0x40_0000, 0);
        let parts = Parts {
            ram: vec![0; 0x1_0000],
            boot,
            rom,
            registers: [0; 0x100],
            command: 0,
            command_waits: false,
            answer: 0,
            answer_waits: false,
            control: 0,
            now: 0,
            dma: false,
            dma_set: false,
            dma_ends: None,
            timers: [None; 2],
            word: 0,
            raised: 0,
            cleared: 0,
            turn,
            turned: false,
            samples: VecDeque::new(),
        };
        Self {
            dsp: Tms320c31::new(),
            parts,
            held: true,
            sample_at: 0,
            sounds: false,
            out: Vec::with_capacity(2048),
            last: [0; 2],
        }
    }

    /// Puts the board in its power-on state; its clock goes on.
    pub fn reset(&mut self) {
        self.parts.ram.fill(0);
        self.set_control(0);
    }

    /// The main board's reset line, which clears the control register too.
    pub fn hold(&mut self, held: bool) {
        if held {
            self.set_control(0);
        }
        self.set_held(held);
    }

    fn set_held(&mut self, held: bool) {
        if self.held && !held {
            self.parts.now = self.dsp.cycles();
            self.dsp.boot(&mut self.parts, BOOT);
        }
        self.held = held;
    }

    /// The main processor writes the control register: 0 in both low bits stops the DSP.
    pub fn set_control(&mut self, v: u16) {
        let p = &mut self.parts;
        p.control = v;
        let held = v & 3 == 0;
        if held {
            p.dma = false;
            p.dma_ends = None;
            p.timers = [None; 2];
            p.registers.fill(0);
            p.command_waits = false;
            p.answer_waits = false;
            (p.raised, p.cleared) = (0, 0);
        }
        self.set_held(held);
    }

    /// The main processor reads the control register.
    #[must_use]
    pub const fn control(&self) -> u16 {
        (self.parts.command_waits as u16) << 1 | self.parts.answer_waits as u16
    }

    /// The main processor gives a command.
    pub fn command(&mut self, v: u16) {
        self.parts.command = v;
        self.parts.command_waits = true;
        self.parts.raised |= 1 << line::INT0;
        self.parts.cleared &= !(1 << line::INT0);
    }

    /// The main processor takes the answer.
    pub const fn take_answer(&mut self) -> u16 {
        self.parts.answer_waits = false;
        self.parts.answer
    }

    /// Whether the board interrupts the main processor.
    #[must_use]
    pub const fn interrupts(&self) -> bool {
        let p = &self.parts;
        p.control & 3 == 3 && !p.command_waits || p.control & 2 != 0 && p.answer_waits
    }

    /// Runs the board to DSP cycle `until`.
    pub fn run(&mut self, until: u64) {
        while self.dsp.cycles() < until {
            if self.held {
                self.dsp.set_cycles(until);
                return;
            }
            let now = self.dsp.cycles();
            if self.parts.dma_set {
                self.parts.start_dma(self.dsp.inside());
            }
            if self.parts.next() <= now {
                self.parts.due(now);
            }
            self.tell();
            let stop = until.min(self.parts.next());
            if self.dsp.waits() {
                self.dsp.set_cycles(stop.max(now + 1));
                continue;
            }
            let tracing = trace::active_for("cage:cpu") || trace::active_for("cpu");
            // A few instructions between two looks at what they did to the interrupts.
            while self.dsp.cycles() < stop {
                self.parts.now = self.dsp.cycles();
                if tracing {
                    self.trace();
                }
                self.dsp.step(&mut self.parts);
                if self.parts.turned {
                    self.parts.turned = false;
                    self.dsp.set_cycles(self.dsp.cycles() + 100);
                }
                let p = &self.parts;
                if p.dma_set || p.raised | p.cleared != 0 || p.next() < stop {
                    break;
                }
            }
        }
    }

    /// Tells the DSP about its interrupts and the two flags.
    fn tell(&mut self) {
        let p = &mut self.parts;
        let (raised, cleared) = (std::mem::take(&mut p.raised), std::mem::take(&mut p.cleared));
        for n in 0..11 {
            if cleared >> n & 1 != 0 {
                self.dsp.clear_interrupt(n);
            }
            if raised >> n & 1 != 0 {
                self.dsp.interrupt(n);
            }
        }
        let flags = u32::from(p.command_waits) << 3 | u32::from(p.answer_waits) << 7;
        self.dsp.set_register(reg::IOF, self.dsp.register(reg::IOF) & !0x88 | flags);
    }

    #[cold]
    fn trace(&self) {
        use std::fmt::Write as _;
        let mut l = format!("{:06X}", self.dsp.pc());
        for n in 0..8 {
            let _ = write!(l, " {:08X}", self.dsp.register(n));
        }
        for n in (reg::AR0..reg::AR0 + 8).chain([reg::DP, reg::IR0, reg::IR1, reg::BK, reg::SP]) {
            let _ = write!(l, " {:08X}", self.dsp.register(n));
        }
        let _ = writeln!(
            l,
            " {:08X} {:08X} {}",
            self.dsp.register(reg::ST),
            self.dsp.register(reg::RC),
            self.dsp.cycles()
        );
        trace::write_lines(&l);
    }

    /// Ends a frame at DSP cycle `now` and mixes its sound.
    pub fn end_frame(&mut self, now: u64, mixer: &mut AudioMixer, render: bool) {
        self.run(now);
        let period = self.parts.word * 4;
        if !self.sounds && self.parts.samples.len() > LEAD && period != 0 {
            self.sounds = true;
            self.sample_at = now;
        }
        if self.sounds && period != 0 {
            while self.sample_at <= now {
                self.sample_at += period;
                if let Some(s) = self.parts.samples.pop_front() {
                    self.last = s;
                }
                self.out.extend(self.last);
            }
            // A program that stops its DMA starts anew.
            if self.parts.samples.is_empty() && self.parts.dma_ends.is_none() {
                self.sounds = false;
            }
        }
        if render {
            mixer.mix_resampled_stereo(&self.out, 256);
        }
        self.out.clear();
    }
}

impl Stateful for Cage {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CAGE", 1, |io, _| {
            self.dsp.state(io);
            self.held.state(io);
            self.sample_at.state(io);
            self.sounds.state(io);
            self.last.state(io);
            let p = &mut self.parts;
            for v in p.ram.iter_mut().chain(&mut p.registers) {
                v.state(io);
            }
            p.command.state(io);
            p.command_waits.state(io);
            p.answer.state(io);
            p.answer_waits.state(io);
            p.control.state(io);
            p.now.state(io);
            p.dma.state(io);
            p.dma_set.state(io);
            p.dma_ends.state(io);
            p.timers.state(io);
            p.word.state(io);
            p.raised.state(io);
            p.cleared.state(io);
            let mut samples: Vec<i16> = p.samples.iter().flatten().copied().collect();
            samples.state(io);
            if io.loading() {
                p.samples = samples.as_chunks::<2>().0.iter().copied().collect();
                self.out.clear();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cage(program: &[u32]) -> Cage {
        // A boot table of whole words: one block at 0.
        let mut boot = vec![32, 0, program.len() as u32, 0];
        boot.extend(program);
        boot.push(0);
        Cage::new(boot, Vec::new(), u32::MAX)
    }

    #[test]
    fn the_program_starts_when_the_control_register_is_set_and_answers() {
        // LDI $5A,R0; LDP $A0; STI R0,@0; BR 3
        let mut c = cage(&[0x0860_005A, 0x0870_00A0, 0x1520_0000, 0x6000_0003]);
        c.run(1000);
        assert_eq!(c.control(), 0);
        c.set_control(3);
        c.run(2000);
        assert_eq!((c.control(), c.interrupts(), c.take_answer()), (1, true, 0x5A));
        assert_eq!(c.control(), 0);
    }

    #[test]
    fn a_dma_takes_its_words_time_and_interrupts() {
        let mut c = cage(&[0x6000_0000]);
        c.set_control(3);
        let p = &mut c.parts;
        for (i, v) in [1000i16, 3000, 5000, -1000].into_iter().enumerate() {
            p.ram[0x100 + i] = v as u32;
        }
        // Sixteen bits a word, the bit clock an eighth of the cycles.
        p.io_write(0x46, 2);
        p.io_write(0x40, 1 << 18 | 4);
        assert_eq!(p.word, 4 * 2 * 16);
        p.io_write(0x04, 0x100);
        p.io_write(0x08, 4);
        p.io_write(0x00, 0xE13);
        let start = p.now;
        c.run(start + 1);
        assert_eq!(c.parts.samples, [[4000, 0]]);
        c.run(start + 4 * 128 - 8);
        assert_eq!(c.dsp.register(reg::IF) >> line::DINT & 1, 0);
        c.run(start + 4 * 128 + 8);
        assert_eq!(c.dsp.register(reg::IF) >> line::DINT & 1, 1);
    }
}
