//! The SAC, the sound board of the first Cyberball: a 6502 with a YM2151, and a 68000 that plays
//! samples on two converters, 10,000 a second.
//!
//! Follows MAME 0.289's `atari/atarisac.cpp` (BSD-3-Clause, Aaron Giles). Time is the 6502's
//! clock; the 68000's is four times as fast.

use cab_board::m68k;
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;

use super::common::merge;
use super::sound::{YM_CYCLES, YM_LEVEL};

/// 6502 cycles between its timed interrupts, as on the JSA boards.
const TIMER: u64 = 7168;

/// The 68000 cycle of sample interrupt `n`.
const fn sample(n: u64) -> u64 {
    n * 14_318_181 / 20_000
}

/// A byte on its way from one processor to the other.
#[derive(Clone, Copy, Debug, Default)]
struct Latch {
    value: u8,
    waits: bool,
}

impl Latch {
    fn put(&mut self, v: u8) {
        *self = Self { value: v, waits: true };
    }

    fn take(&mut self) -> u8 {
        self.waits = false;
        self.value
    }
}

impl Stateful for Latch {
    fn state(&mut self, io: &mut StateIo) {
        self.value.state(io);
        self.waits.state(io);
    }
}

/// What both processors are connected to.
struct Parts {
    program: Vec<u8>,
    ram: Box<[u8; 0x2000]>,
    bank: u8,
    ym: Ym2151,
    /// The YM2151's timers may have changed.
    ym_written: bool,
    /// From and to the board's main 68000.
    command: Latch,
    answer: Latch,
    /// To the 68000 here, and from it.
    data_in: Latch,
    data_out: Latch,
    timed: bool,
    /// The coin switches.
    switches: u8,
    player_held: bool,
    /// The 68000's program with its samples, and its RAM.
    samples: Vec<u16>,
    work: Box<[u16; 0x2000]>,
    sampled: bool,
    /// The converters, left and right.
    levels: [i16; 2],
    ym_at: u64,
    out: Vec<i16>,
    now: u64,
}

impl Parts {
    fn listen(&mut self) {
        let gain = (0.60 * YM_LEVEL * 65536.0) as i64;
        while self.ym_at <= self.now {
            self.ym_at += YM_CYCLES;
            let (l, r) = self.ym.step_sample();
            let [left, right] = self.levels;
            let mix = |v: i16, sample: i16| {
                let v = ((i64::from(v) * gain) >> 16) + i64::from(sample);
                v.clamp(-32768, 32767) as i16
            };
            self.out.extend([mix(l, left), mix(r, right)]);
        }
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u16) -> u8 {
        match a & 0x0C06 {
            0x0000..=0x0406 => {
                self.listen();
                self.ym.read_port(a as u8 & 1)
            }
            0x0802 => {
                self.timed = false;
                0
            }
            0x0C00 => self.command.take(),
            0x0C02 => {
                self.switches
                    | u8::from(self.answer.waits) << 5
                    | u8::from(!self.command.waits) << 6
            }
            0x0C04 => self.data_out.take(),
            0x0C06 => {
                !(u8::from(self.data_in.waits) << 7
                    | u8::from(self.data_out.waits) << 6
                    | u8::from(self.player_held) << 5)
            }
            _ => 0xFF,
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u16, v: u8) {
        self.listen();
        match a & 0x0C06 {
            0x0000..=0x0406 => {
                self.ym.write_port(a as u8 & 1, v);
                self.ym_written = true;
            }
            0x0800 => self.data_in.put(v),
            0x0802 => self.timed = false,
            0x0804 => self.answer.put(v),
            0x0806 => {
                self.bank = v >> 6;
                self.player_held = v & 8 == 0;
                if v & 1 == 0 {
                    self.ym.reset();
                }
            }
            _ => {}
        }
    }

    #[inline(always)]
    fn rom(&self, a: u16) -> usize {
        if a >= 0x4000 {
            usize::from(a)
        } else {
            usize::from(self.bank) << 12 | usize::from(a & 0xFFF)
        }
    }
}

impl Bus for Parts {
    #[inline(always)]
    fn read(&mut self, a: u16) -> u8 {
        self.now += 1;
        if a >= 0x3000 {
            self.program[self.rom(a)]
        } else if a < 0x2000 {
            self.ram[usize::from(a)]
        } else {
            self.io_read(a)
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u16, v: u8) {
        self.now += 1;
        if a < 0x2000 {
            self.ram[usize::from(a)] = v;
        } else if a < 0x3000 {
            self.io_write(a, v);
        }
    }

    #[inline(always)]
    fn nmi(&mut self) -> bool {
        self.command.waits
    }

    #[inline(always)]
    fn irq(&mut self) -> bool {
        self.timed || self.ym.irq()
    }
}

/// The parts as the 68000 sees them.
struct Player<'a>(&'a mut Parts);

impl Player<'_> {
    #[inline(always)]
    fn word(&mut self, a: u32) -> u16 {
        let p = &mut *self.0;
        if a & 0x80_0000 == 0 {
            p.samples[(a >> 1) as usize & 0x1_FFFF]
        } else if a & 0x4000 != 0 {
            p.work[(a >> 1) as usize & 0x1FFF]
        } else if a & 0x1800 == 0 {
            let flags = u16::from(p.data_in.waits) << 3 | u16::from(p.data_out.waits) << 2;
            (u16::from(p.data_in.value) << 8 | 0xFF) ^ flags
        } else {
            0
        }
    }

    #[inline(always)]
    fn put(&mut self, a: u32, v: u16, mask: u16) {
        let p = &mut *self.0;
        if a & 0x80_0000 == 0 {
            return;
        }
        if a & 0x4000 != 0 {
            let w = &mut p.work[(a >> 1) as usize & 0x1FFF];
            *w = merge(*w, v, mask);
            return;
        }
        match a >> 11 & 3 {
            1 if mask >> 8 != 0 => p.data_out.put((v >> 8) as u8),
            2 => p.data_in.waits = false,
            3 => {
                // Twelve bits, the middle of which is silence.
                let level = (v >> 3 & 0x800 | v >> 2 & 0x7FF) as i16 - 0x800;
                p.levels[usize::from(a & 0x10 == 0)] = level * 8;
                p.sampled = false;
            }
            _ => {}
        }
    }

    #[inline(always)]
    const fn level(&self) -> u8 {
        if self.0.sampled {
            6
        } else if self.0.data_in.waits {
            2
        } else {
            0
        }
    }
}

impl forge_m68000::Bus for Player<'_> {
    #[inline(always)]
    fn read_byte(&mut self, a: u32, _at: u64) -> u8 {
        let v = self.word(a);
        if a & 1 == 0 { (v >> 8) as u8 } else { v as u8 }
    }

    #[inline(always)]
    fn read_word(&mut self, a: u32, _at: u64) -> u16 {
        self.word(a)
    }

    #[inline(always)]
    fn write_byte(&mut self, a: u32, v: u8, _at: u64) {
        let mask = if a & 1 == 0 { 0xFF00 } else { 0x00FF };
        self.put(a, u16::from(v) * 0x101, mask);
    }

    #[inline(always)]
    fn write_word(&mut self, a: u32, v: u16, _at: u64) {
        self.put(a, v, 0xFFFF);
    }

    #[inline(always)]
    fn ipl(&mut self, _at: u64) -> u8 {
        self.level()
    }
}

/// The board.
pub struct Sac {
    cpu: Cpu,
    player: forge_m68000::Cpu,
    parts: Parts,
    timer_at: u64,
    /// The number of the 68000's next sample interrupt.
    next_sample: u64,
    /// Whether the 68000 was held when it was last looked at.
    was_held: bool,
}

impl Sac {
    /// The board after power on, with the 6502's 64 KiB and the 68000's 256 KiB.
    #[must_use]
    pub fn new(mut program: Vec<u8>, mut samples: Vec<u16>) -> Self {
        program.resize(0x1_0000, 0xFF);
        samples.resize(0x2_0000, 0);
        let parts = Parts {
            program,
            ram: Box::new([0; 0x2000]),
            bank: 0,
            ym: Ym2151::new(),
            ym_written: false,
            command: Latch::default(),
            answer: Latch::default(),
            data_in: Latch::default(),
            data_out: Latch::default(),
            timed: false,
            switches: 0,
            player_held: true,
            samples,
            work: Box::new([0; 0x2000]),
            sampled: false,
            levels: [0; 2],
            ym_at: YM_CYCLES,
            out: Vec::with_capacity(2048),
            now: 0,
        };
        Self {
            cpu: Cpu::new(Variant::Nmos),
            player: forge_m68000::Cpu::new(),
            parts,
            timer_at: TIMER,
            next_sample: 1,
            was_held: true,
        }
    }

    /// The main 68000's write to the reset address.
    pub fn pulse_reset(&mut self) {
        self.parts.answer.waits = false;
        self.cpu.reset();
    }

    /// Puts the board in its power-on state; its clock goes on.
    pub fn reset(&mut self) {
        let p = &mut self.parts;
        p.ram.fill(0);
        p.ym.reset();
        p.bank = 0;
        for l in [&mut p.command, &mut p.answer, &mut p.data_in, &mut p.data_out] {
            *l = Latch::default();
        }
        p.timed = false;
        p.player_held = true;
        self.was_held = true;
        self.cpu.reset();
    }

    /// The coin switches.
    pub fn set_switches(&mut self, v: u8) {
        self.parts.switches = v;
    }

    /// The main 68000 gives a command.
    pub fn command(&mut self, v: u8) {
        self.parts.command.put(v);
    }

    /// The main 68000 takes the answer.
    pub fn take_answer(&mut self) -> u8 {
        self.parts.answer.take()
    }

    /// Whether the last command waits for the 6502, and an answer for the main 68000.
    #[must_use]
    pub const fn waiting(&self) -> (bool, bool) {
        (self.parts.command.waits, self.parts.answer.waits)
    }

    /// Runs the board to 6502 cycle `until`, both processors in turns of one sample.
    pub fn run(&mut self, until: u64) {
        while self.parts.now < until {
            if self.parts.now >= self.timer_at {
                self.timer_at += TIMER;
                self.parts.timed = true;
            }
            self.parts.listen();
            let stop = until.min(self.timer_at).min(self.parts.ym_at);
            while self.parts.now < stop {
                let from = self.cpu.pc;
                self.cpu.step(&mut self.parts);
                if std::mem::take(&mut self.parts.ym_written) {
                    break;
                }
                if self.cpu.branched_back(from) && self.parts.now < stop {
                    let p = &self.parts;
                    let skipped = self.cpu.pass_wait(stop - p.now, |a| match a {
                        0x3000.. => Some(p.program[p.rom(a)]),
                        0..0x2000 => Some(p.ram[usize::from(a)]),
                        _ => None,
                    });
                    self.parts.now += skipped;
                }
            }
            self.play(self.parts.now * 4);
        }
    }

    /// Runs the 68000 to its cycle `until`.
    fn play(&mut self, until: u64) {
        let held = self.parts.player_held;
        if held {
            self.was_held = true;
            while sample(self.next_sample) <= until {
                self.next_sample += 1;
                self.parts.sampled = true;
            }
            return;
        }
        if std::mem::take(&mut self.was_held) {
            self.player.set_cycles(until);
            m68k::reset(&mut self.player, &mut Player(&mut self.parts));
        }
        while self.player.cycles() < until {
            let next = sample(self.next_sample);
            if self.player.cycles() >= next {
                self.next_sample += 1;
                self.parts.sampled = true;
            }
            self.player.invalidate_irq_cache();
            let stop = until.min(sample(self.next_sample));
            self.player.run(&mut Player(&mut self.parts), stop);
        }
    }

    /// Ends a frame at 6502 cycle `now` and mixes its sound.
    pub fn end_frame(&mut self, now: u64, mixer: &mut AudioMixer, render: bool) {
        self.run(now);
        self.parts.listen();
        if render {
            mixer.mix_resampled_stereo(&self.parts.out, 256);
        }
        self.parts.out.clear();
    }
}

impl Stateful for Sac {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ASAC", 1, |io, _| {
            self.cpu.state(io);
            self.player.state(io);
            self.timer_at.state(io);
            self.next_sample.state(io);
            self.was_held.state(io);
            let p = &mut self.parts;
            p.ram.state(io);
            p.bank.state(io);
            p.ym.state(io);
            p.command.state(io);
            p.answer.state(io);
            p.data_in.state(io);
            p.data_out.state(io);
            p.timed.state(io);
            p.switches.state(io);
            p.player_held.state(io);
            p.work.state(io);
            p.sampled.state(io);
            p.levels.state(io);
            p.ym_at.state(io);
            p.now.state(io);
            if io.loading() {
                p.bank &= 3;
                p.out.clear();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_come_10000_times_a_second() {
        // The 68000 has 7,159,090.5 cycles in a second.
        assert_eq!(sample(20_000), 14_318_181);
    }

    #[test]
    fn the_converters_are_silent_in_the_middle_of_their_range() {
        let mut s = Sac::new(Vec::new(), Vec::new());
        let mut p = Player(&mut s.parts);
        p.put(0x86_1800, 0x4000, 0xFFFF);
        assert_eq!(p.0.levels, [0, 0]);
        p.put(0x86_1800, 0x5FFC, 0xFFFF);
        p.put(0x86_1810, 0, 0xFFFF);
        assert_eq!(p.0.levels, [-0x4000, 0x7FF * 8]);
    }

    #[test]
    fn a_byte_for_the_68000_waits_until_it_is_acknowledged() {
        let mut s = Sac::new(Vec::new(), Vec::new());
        s.parts.data_in.put(0x5A);
        let mut p = Player(&mut s.parts);
        assert_eq!((p.level(), p.word(0x86_0000)), (2, 0x5AF7));
        p.put(0x86_1000, 0, 0xFFFF);
        assert_eq!((p.level(), p.word(0x86_0000)), (0, 0x5AFF));
    }
}
