//! System 1's sound computer: a 6502 with a YM2151 and a POKEY and, on the cartridges that
//! speak, a TMS5220C behind a 6522. It also reads the coin switches.
//!
//! The map and the mixer follow MAME 0.289's `atari/atarisy1.cpp` (BSD-3-Clause, Aaron Giles).
//! Time is the 6502's clock, 1.789772 MHz.

use cab_board::trace;
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_pokey::Pokey;
use forge_state::{StateIo, Stateful};
use forge_tms5220::{NoVsm, Tms5220, Variant as Speech};
use forge_via6522::Via6522;
use forge_ym2151::Ym2151;

use super::sound::{LowPass, YM_CYCLES, YM_LEVEL, YM_RATE, pokey};

/// What each chip has of the mixer's full level.
const YM_GAIN: i64 = (0.48 * YM_LEVEL * 65536.0) as i64;
const POKEY_GAIN: i64 = (0.24 * 65536.0) as i64;
const SPEECH_GAIN: i64 = (0.6 * 65536.0) as i64;

/// The speech chip and the 6522 that the 6502 drives it through.
struct Voice {
    via: Via6522,
    tms: Tms5220,
    /// The cycle the 6522 has reached.
    via_at: u64,
    /// The speech chip's last status, which it drives while it is read.
    status: u8,
    /// Port B's levels: its two strobes, and the speed.
    lines: u8,
    /// What is left over of its clock.
    rest: u32,
}

impl Voice {
    /// The divider of 7.16 MHz that makes the speech chip's clock.
    const fn divider(&self) -> u32 {
        if self.lines & 0x10 != 0 { 9 } else { 11 }
    }

    /// Runs the 6522 to cycle `now`, and puts the speech chip's levels on its pins.
    fn run_via(&mut self, now: u64) {
        self.via.run((now - self.via_at) as u32);
        self.via_at = now;
        self.via.set_port_a(if self.lines & 2 == 0 { self.status } else { 0xFF });
        self.via.set_port_b(u8::from(!self.tms.ready()) << 2 | u8::from(!self.tms.irq()) << 3);
    }

    /// Takes port B's new levels: both strobes at once reset the chip.
    fn strobe(&mut self) {
        let (was, now) = (self.lines, self.via.port_b());
        self.lines = now;
        let fell = was & !now;
        if now & 3 == 0 {
            self.tms.reset();
        } else if fell & 1 != 0 {
            self.tms.write(self.via.port_a());
        } else if fell & 2 != 0 {
            self.status = self.tms.read();
        }
    }
}

struct Board {
    program: Vec<u8>,
    ram: Box<[u8; 0x1000]>,
    ym: Ym2151,
    pokey: Pokey,
    voice: Option<Voice>,
    /// The coin switches and the self-test switch, as the port has them.
    switches: u8,
    command: u8,
    command_waits: bool,
    answer: u8,
    answer_waits: bool,
    /// The YM2151 is not held in reset.
    ym_runs: bool,
    /// The YM2151 was written: its timers may have changed.
    ym_written: bool,
    ym_at: u64,
    pokey_at: u64,
    filter: LowPass,
    stereo: Vec<i16>,
    mono: Vec<i16>,
    now: u64,
}

impl Board {
    /// Runs the YM2151 and the speech chip to now.
    fn listen(&mut self) {
        while self.ym_at <= self.now {
            self.ym_at += YM_CYCLES;
            let (l, r) = self.ym.step_sample();
            let mut said = 0;
            if let Some(v) = &mut self.voice {
                v.rest += YM_CYCLES as u32 * 4;
                let divider = v.divider();
                v.tms.run(v.rest / divider, &mut NoVsm, |_| {});
                v.rest %= divider;
                said = i64::from(self.filter.run(i32::from(v.tms.level()))) * SPEECH_GAIN;
            }
            let mix = |v: i16| ((i64::from(v) * YM_GAIN + said) >> 16).clamp(-32768, 32767) as i16;
            self.stereo.extend([mix(l), mix(r)]);
        }
    }

    fn listen_pokey(&mut self) {
        let cycles = (self.now - self.pokey_at) as u32;
        if cycles == 0 {
            return;
        }
        self.pokey_at = self.now;
        self.pokey.tick(cycles);
        let level = |&s: &i16| ((i64::from(s) * POKEY_GAIN) >> 16) as i16;
        self.mono.extend(self.pokey.audio().iter().map(level));
        self.pokey.clear_audio();
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u16) -> u8 {
        if a & 0x1800 == 0x1000 {
            self.listen();
            let Some(v) = &mut self.voice else { return 0 };
            v.run_via(self.now);
            return v.via.read(a as u8);
        }
        match a >> 4 & 7 {
            0 => {
                self.listen();
                self.ym.read_port(a as u8 & 1)
            }
            1 => {
                self.command_waits = false;
                self.command
            }
            2 => {
                self.switches | u8::from(self.command_waits) << 3 | u8::from(self.answer_waits) << 4
            }
            7 => {
                self.listen_pokey();
                self.pokey.read(a & 15)
            }
            _ => 0,
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u16, v: u8) {
        if a & 0x1800 == 0x1000 {
            self.listen();
            if let Some(voice) = &mut self.voice {
                voice.run_via(self.now);
                voice.via.write(a as u8, v);
                voice.strobe();
            }
            return;
        }
        match a >> 4 & 7 {
            0 => {
                self.listen();
                if self.ym_runs {
                    self.ym.write_port(a as u8 & 1, v);
                    self.ym_written = true;
                }
            }
            1 => {
                self.answer = v;
                self.answer_waits = true;
            }
            // The other lines of the latch are lamps and the coin counters.
            2 if a & 7 == 0 => self.run_ym(v & 1 != 0),
            7 => {
                self.listen_pokey();
                self.pokey.write(a & 15, v);
            }
            _ => {}
        }
    }

    /// The YM2151's reset line.
    fn run_ym(&mut self, run: bool) {
        if run != self.ym_runs {
            self.listen();
            self.ym_runs = run;
            self.ym.reset();
            self.ym_written = true;
        }
    }

    /// What plain memory has at `a`.
    #[inline(always)]
    fn memory(&self, a: u16) -> Option<u8> {
        if a >= 0x4000 {
            Some(self.program[usize::from(a)])
        } else {
            (a & 0x1000 == 0).then(|| self.ram[usize::from(a & 0xFFF)])
        }
    }
}

impl Bus for Board {
    #[inline(always)]
    fn read(&mut self, a: u16) -> u8 {
        self.now += 1;
        self.memory(a).unwrap_or_else(|| self.io_read(a))
    }

    #[inline(always)]
    fn write(&mut self, a: u16, v: u8) {
        self.now += 1;
        if a < 0x4000 {
            if a & 0x1000 == 0 {
                self.ram[usize::from(a & 0xFFF)] = v;
            } else {
                self.io_write(a, v);
            }
        }
    }

    #[inline(always)]
    fn nmi(&mut self) -> bool {
        self.command_waits
    }

    #[inline(always)]
    fn irq(&mut self) -> bool {
        self.ym.irq()
    }
}

/// The sound computer.
pub struct SoundBoard {
    cpu: Cpu,
    board: Board,
    /// The 68010 holds it in reset.
    held: bool,
}

impl SoundBoard {
    /// The computer after power on, with its 64 KiB program; `speech`: the cartridge speaks.
    #[must_use]
    pub fn new(mut program: Vec<u8>, speech: bool) -> Self {
        program.resize(0x1_0000, 0);
        let voice = speech.then(|| Voice {
            via: Via6522::new(),
            tms: Tms5220::new(Speech::Tms5220C),
            via_at: 0,
            status: 0xFF,
            lines: 0x0F,
            rest: 0,
        });
        let board = Board {
            program,
            ram: Box::new([0; 0x1000]),
            ym: Ym2151::new(),
            pokey: pokey(),
            voice,
            switches: 0x87,
            command: 0,
            command_waits: false,
            answer: 0,
            answer_waits: false,
            ym_runs: false,
            ym_written: false,
            ym_at: YM_CYCLES,
            pokey_at: 0,
            filter: LowPass::new(4000.0 / YM_RATE),
            stereo: Vec::with_capacity(2048),
            mono: Vec::with_capacity(1024),
            now: 0,
        };
        Self { cpu: Cpu::new(Variant::Nmos), board, held: true }
    }

    /// The coin switches and the self-test switch, without what the board adds.
    pub fn set_switches(&mut self, v: u8) {
        self.board.switches = v;
    }

    /// Clears the RAM, as at power on.
    pub fn clear(&mut self) {
        self.board.ram.fill(0);
        self.board.command_waits = false;
    }

    /// The 68010 holds the computer in reset, or lets it run.
    pub fn hold(&mut self, held: bool) {
        if held == self.held {
            return;
        }
        self.held = held;
        if !held {
            self.cpu.reset();
            return;
        }
        let b = &mut self.board;
        b.answer_waits = false;
        b.run_ym(false);
        b.listen();
        if let Some(v) = &mut b.voice {
            v.run_via(b.now);
            v.via.reset();
            v.strobe();
        }
    }

    /// The 68010 gives a command.
    pub fn command(&mut self, v: u8) {
        self.board.command = v;
        self.board.command_waits = true;
    }

    /// The 68010 takes the answer.
    pub fn take_answer(&mut self) -> u8 {
        self.board.answer_waits = false;
        self.board.answer
    }

    /// Whether the last command waits for the 6502, and an answer for the 68010.
    #[must_use]
    pub const fn waiting(&self) -> (bool, bool) {
        (self.board.command_waits, self.board.answer_waits)
    }

    /// Runs the computer to 6502 cycle `until`.
    pub fn run(&mut self, until: u64) {
        if self.held {
            self.board.now = self.board.now.max(until);
            return;
        }
        while self.board.now < until {
            let b = &mut self.board;
            b.listen();
            let mut stop = until;
            let n = b.ym.samples_to_irq();
            if n != u32::MAX {
                stop = stop.min(b.ym_at + u64::from(n - 1) * YM_CYCLES);
            }
            self.run_to(stop.max(self.board.now + 1));
        }
    }

    /// Runs the 6502 while nothing outside it changes. A write to the YM2151 may bring its next
    /// interrupt nearer, so it ends the run.
    fn run_to(&mut self, stop: u64) {
        let board = &mut self.board;
        let traced = trace::active_for("audiocpu");
        while board.now < stop {
            let from = self.cpu.pc;
            if traced {
                let c = &self.cpu;
                trace::write_lines(&format!(
                    "{:04X} {:02X} {:02X} {:02X} {:02X} {:02X} {}\n",
                    c.pc, c.a, c.x, c.y, c.p, c.s, board.now
                ));
            }
            self.cpu.step(board);
            if std::mem::take(&mut board.ym_written) {
                return;
            }
            if !traced && self.cpu.branched_back(from) && board.now < stop {
                let b = &*board;
                board.now += self.cpu.pass_wait(stop - b.now, |a| b.memory(a));
            }
        }
    }

    /// Ends a frame at 6502 cycle `now` and mixes its sound.
    pub fn end_frame(&mut self, now: u64, mixer: &mut AudioMixer, render: bool) {
        self.run(now);
        let b = &mut self.board;
        b.listen();
        b.listen_pokey();
        if render {
            for (pair, &m) in b.stereo.as_chunks_mut::<2>().0.iter_mut().zip(&b.mono) {
                *pair = pair.map(|v| v.saturating_add(m));
            }
            mixer.mix_resampled_stereo(&b.stereo, 256);
        }
        b.stereo.clear();
        b.mono.clear();
    }
}

impl Stateful for SoundBoard {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"S1SN", 1, |io, _| {
            self.cpu.state(io);
            self.held.state(io);
            let b = &mut self.board;
            b.ram.state(io);
            b.ym.state(io);
            b.pokey.state(io);
            if let Some(v) = &mut b.voice {
                v.via.state(io);
                v.tms.state(io);
                v.via_at.state(io);
                v.status.state(io);
                v.lines.state(io);
                v.rest.state(io);
            }
            b.switches.state(io);
            b.command.state(io);
            b.command_waits.state(io);
            b.answer.state(io);
            b.answer_waits.state(io);
            b.ym_runs.state(io);
            b.ym_at.state(io);
            b.pokey_at.state(io);
            b.filter.state.state(io);
            b.now.state(io);
            if io.loading() {
                b.stereo.clear();
                b.mono.clear();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A computer whose program waits for ever, and whose NMI runs `nmi`.
    fn computer(nmi: &[u8], speech: bool) -> SoundBoard {
        // LDX #$FF, TXS, JMP to itself.
        let mut p = vec![0; 0x1_0000];
        p[0x8000..0x8006].copy_from_slice(&[0xA2, 0xFF, 0x9A, 0x4C, 0x03, 0x80]);
        p[0x9000..0x9000 + nmi.len()].copy_from_slice(nmi);
        p[0xFFFA..0xFFFE].copy_from_slice(&[0x00, 0x90, 0x00, 0x80]);
        SoundBoard::new(p, speech)
    }

    #[test]
    fn a_command_waits_until_the_6502_reads_it_and_a_reset_takes_the_answer_back() {
        // LDA $1810, STA $1810, RTI.
        let mut s = computer(&[0xAD, 0x10, 0x18, 0x8D, 0x10, 0x18, 0x40], false);
        s.command(0x11);
        s.run(100);
        assert_eq!(s.waiting(), (true, false), "held in reset");
        s.board.command_waits = false;
        s.hold(false);
        s.run(150);
        s.command(0x5A);
        s.run(300);
        assert_eq!(s.waiting(), (false, true));
        s.hold(true);
        assert_eq!(s.waiting(), (false, false));
        assert_eq!(s.take_answer(), 0x5A);
    }

    #[test]
    fn the_speech_chip_takes_a_byte_when_its_strobe_falls() {
        // DDRB and DDRA to outputs, the data, the strobe down and up; then port B is the answer.
        let write = |r: u8, v: u8| [0xA9, v, 0x8D, r, 0x10];
        let mut nmi: Vec<u8> = [(0, 3), (2, 0x13), (3, 0xFF), (1, 0x60), (0, 2), (0, 3)]
            .into_iter()
            .flat_map(|(r, v)| write(r, v))
            .collect();
        nmi.extend([0xAD, 0x00, 0x10, 0x8D, 0x10, 0x18, 0xAD, 0x10, 0x18, 0x40]);
        let mut s = computer(&nmi, true);
        s.hold(false);
        s.run(50);
        s.command(0);
        s.run(200);
        assert_eq!(s.take_answer() & 4, 4, "not ready for the next byte yet");
        s.run(2000);
        assert!(s.board.voice.as_ref().unwrap().tms.ready());
    }
}
