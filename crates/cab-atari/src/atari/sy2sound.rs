//! System 2's sound computer: a 6502 with a YM2151, two POKEYs, one for each side, and on some
//! games a TMS5220C. It also reads the coin switches and the wheels, and keeps the EEPROM.
//!
//! The map and the mixer follow MAME 0.289's `atari/atarisy2.cpp` (BSD-3-Clause, Aaron Giles).
//! Time is the 6502's clock, 1.789772 MHz.

use cab_board::trace;
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_pokey::Pokey;
use forge_state::{StateIo, Stateful};
use forge_tms5220::{NoVsm, Tms5220, Variant as Speech};
use forge_ym2151::Ym2151;

use super::sound::{LowPass, YM_CYCLES, YM_LEVEL, YM_RATE, pokey};

/// The speech chip's clocks in a sample of the YM2151 are this by [`SPEECH_UNIT`] and its
/// divider: the 20 MHz crystal's eighth, against a 64th of 3.58 MHz.
const SPEECH_STEP: u64 = 640_000_000;
const SPEECH_UNIT: u64 = 14_318_181;

/// The 6502's cycles to its timed interrupt number `n`: 244.14 a second, from the 20 MHz crystal.
/// They are counted from the 6502's start; which phase the board's counter has then is not known.
const fn timer(n: u64) -> u64 {
    n * 14_318_181 * 512 / 1_000_000
}

/// What a volume switch leaves of a sound, in 1/65536ths: the resistors (in kilohms) of the bits
/// that are clear pull it down.
fn volume(bits: u8, resistors: &[f64]) -> i32 {
    let pull: f64 = resistors
        .iter()
        .enumerate()
        .filter(|(i, _)| bits >> i & 1 == 0)
        .map(|(_, r)| 1.0 / r)
        .sum();
    (65536.0 / (1.0 + 50.0 * pull)).round() as i32
}

struct Board {
    program: Vec<u8>,
    ram: Box<[u8; 0x1000]>,
    eeprom: Vec<u8>,
    ym: Ym2151,
    pokeys: [Pokey; 2],
    tms: Option<Tms5220>,
    /// The DIP switches, on the POKEYs' pot inputs.
    dips: [u8; 2],
    /// The coin switches, as the port has them.
    switches: u8,
    /// The four counters of the wheels.
    wheels: [u8; 4],
    command: u8,
    command_waits: bool,
    answer: u8,
    answer_waits: bool,
    /// Since the T-11 last asked: a command was taken, and an answer given.
    took: bool,
    gave: bool,
    irq: bool,
    speech: u8,
    speech_fast: bool,
    running: bool,
    volumes: [i32; 3],
    ym_at: u64,
    pokey_at: u64,
    speech_rest: u64,
    filter: LowPass,
    stereo: Vec<i16>,
    sides: [Vec<i16>; 2],
    now: u64,
}

impl Board {
    fn listen(&mut self) {
        let gain = |level: f64, v: i32| (level * f64::from(v)) as i64;
        let [ym, pokeys, voice] = self.volumes;
        let (ym, voice) = (gain(0.60 * YM_LEVEL, ym), gain(0.75, voice));
        while self.ym_at <= self.now {
            self.ym_at += YM_CYCLES;
            let (l, r) = self.ym.step_sample();
            let mut said = 0;
            if let Some(tms) = &mut self.tms {
                let unit = SPEECH_UNIT * if self.speech_fast { 3 } else { 4 };
                self.speech_rest += SPEECH_STEP;
                tms.run((self.speech_rest / unit) as u32, &mut NoVsm, |_| {});
                self.speech_rest %= unit;
                said = i64::from(self.filter.run(i32::from(tms.level()))) * voice;
            }
            let mix = |v: i16| ((i64::from(v) * ym + said) >> 16).clamp(-32768, 32767) as i16;
            self.stereo.extend([mix(l), mix(r)]);
        }
        let cycles = (self.now - self.pokey_at) as u32;
        if cycles > 0 {
            self.pokey_at = self.now;
            let gain = gain(1.35, pokeys);
            for (p, side) in self.pokeys.iter_mut().zip(&mut self.sides) {
                p.tick(cycles);
                side.extend(p.audio().iter().map(|&s| ((i64::from(s) * gain) >> 16) as i16));
                p.clear_audio();
            }
        }
    }

    fn mix(&mut self, v: u8) {
        self.volumes = [
            volume(v, &[100.0, 47.0, 22.0]),
            volume(v >> 3, &[47.0, 22.0]),
            volume(v >> 5, &[100.0, 47.0, 22.0]),
        ];
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u16) -> u8 {
        match a >> 4 & 7 {
            n @ (0 | 3) => {
                let i = usize::from(n == 3);
                if a & 15 == 8 {
                    return self.dips[i];
                }
                self.listen();
                self.pokeys[i].read(a & 15)
            }
            1 => self.wheels[usize::from(a & 3)],
            4 => {
                let mut v = self.switches;
                v |= u8::from(self.command_waits) | u8::from(self.answer_waits) << 1;
                self.listen();
                if self.tms.as_ref().is_none_or(|t| !t.ready()) {
                    v |= 4;
                }
                v
            }
            5 => {
                self.listen();
                self.ym.read_port(a as u8 & 1)
            }
            6 => {
                self.command_waits = false;
                self.took = true;
                self.command
            }
            _ => 0xFF,
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u16, v: u8) {
        self.listen();
        match a >> 4 & 7 {
            0 => self.pokeys[0].write(a & 15, v),
            3 => self.pokeys[1].write(a & 15, v),
            5 => self.ym.write_port(a as u8 & 1, v),
            7 => match a & 14 {
                0 => self.speech = v,
                2 if a & 1 != 0 => {
                    if let Some(t) = &mut self.tms {
                        t.write(self.speech);
                    }
                }
                4 => {
                    self.answer = v;
                    self.answer_waits = true;
                    self.gave = true;
                }
                8 => self.irq = false,
                10 => self.mix(v),
                12 => self.speech_fast = v & 0x20 != 0,
                14 => self.set_running(v & 1 != 0),
                _ => {}
            },
            _ => {}
        }
    }

    /// The line that holds the chips in reset, which the 6502 sets.
    fn set_running(&mut self, run: bool) {
        if run == self.running {
            return;
        }
        self.running = run;
        self.ym.reset();
        if run {
            if let Some(t) = &mut self.tms {
                t.reset();
            }
            self.mix(0);
        }
    }
}

impl Bus for Board {
    #[inline(always)]
    fn read(&mut self, a: u16) -> u8 {
        self.now += 1;
        if a >= 0x4000 {
            return self.program[usize::from(a)];
        }
        match a & 0x1800 {
            0x1000 => self.eeprom[usize::from(a & 0x1FF)],
            0x1800 => self.io_read(a),
            _ => self.ram[usize::from(a & 0xFFF)],
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u16, v: u8) {
        self.now += 1;
        if a >= 0x4000 {
            return;
        }
        match a & 0x1800 {
            0x1000 => self.eeprom[usize::from(a & 0x1FF)] = v,
            0x1800 => self.io_write(a, v),
            _ => self.ram[usize::from(a & 0xFFF)] = v,
        }
    }

    #[inline(always)]
    fn nmi(&mut self) -> bool {
        self.command_waits
    }

    #[inline(always)]
    fn irq(&mut self) -> bool {
        self.irq
    }
}

/// The sound computer.
pub struct SoundBoard {
    cpu: Cpu,
    board: Board,
    /// The T-11 holds the 6502 in reset.
    held: bool,
    /// The number of the next timed interrupt, and the cycle they are counted from.
    timer: u64,
    started: u64,
}

impl SoundBoard {
    /// The computer after power on, with its 64 KiB program and what its EEPROM holds.
    #[must_use]
    pub fn new(mut program: Vec<u8>, mut eeprom: Vec<u8>, speech: bool) -> Self {
        program.resize(0x1_0000, 0xFF);
        eeprom.resize(0x200, 0xFF);
        let mut board = Board {
            program,
            ram: Box::new([0; 0x1000]),
            eeprom,
            ym: Ym2151::new(),
            pokeys: [pokey(), pokey()],
            tms: speech.then(|| Tms5220::new(Speech::Tms5220C)),
            dips: [0; 2],
            switches: 0xF0,
            wheels: [0xFF; 4],
            command: 0,
            command_waits: false,
            answer: 0,
            answer_waits: false,
            took: false,
            gave: false,
            irq: false,
            speech: 0,
            speech_fast: false,
            running: false,
            volumes: [0; 3],
            ym_at: YM_CYCLES,
            pokey_at: 0,
            speech_rest: 0,
            filter: LowPass::new(4000.0 / YM_RATE),
            stereo: Vec::with_capacity(2048),
            sides: [Vec::with_capacity(1024), Vec::with_capacity(1024)],
            now: 0,
        };
        board.mix(0);
        Self { cpu: Cpu::new(Variant::Nmos), board, held: true, timer: 1, started: 0 }
    }

    /// The DIP switches.
    pub fn set_dips(&mut self, dips: [u8; 2]) {
        self.board.dips = dips;
    }

    /// The coin and service switches, without what the board adds.
    pub fn set_switches(&mut self, v: u8) {
        self.board.switches = v;
    }

    /// The four wheel counters.
    pub fn set_wheels(&mut self, wheels: [u8; 4]) {
        self.board.wheels = wheels;
    }

    /// What the EEPROM holds.
    #[must_use]
    pub fn eeprom(&self) -> &[u8] {
        &self.board.eeprom
    }

    /// Puts back what the EEPROM held.
    pub fn load_eeprom(&mut self, data: &[u8]) {
        let n = data.len().min(self.board.eeprom.len());
        self.board.eeprom[..n].copy_from_slice(&data[..n]);
    }

    /// Clears the RAM, as at power on.
    pub fn clear(&mut self) {
        self.board.ram.fill(0);
        self.board.command_waits = false;
        self.board.answer_waits = false;
        self.board.irq = false;
    }

    /// The T-11 holds the 6502 in reset, or lets it run.
    pub fn hold(&mut self, held: bool) {
        if self.held && !held {
            self.cpu.reset();
            self.timer = 1;
            self.started = self.board.now;
        }
        self.held = held;
        self.board.listen();
        self.board.set_running(false);
        self.board.speech_fast = false;
    }

    /// The T-11 gives a command.
    pub fn command(&mut self, v: u8) {
        self.board.command = v;
        self.board.command_waits = true;
    }

    /// The T-11 takes the answer.
    pub fn take_answer(&mut self) -> u8 {
        self.board.answer_waits = false;
        self.board.answer
    }

    /// Whether the last command waits for the 6502, and an answer for the T-11.
    #[must_use]
    pub const fn waiting(&self) -> (bool, bool) {
        (self.board.command_waits, self.board.answer_waits)
    }

    /// Whether the 6502 took a command, and whether it gave an answer, since the last time this
    /// was asked.
    pub fn events(&mut self) -> (bool, bool) {
        (std::mem::take(&mut self.board.took), std::mem::take(&mut self.board.gave))
    }

    /// Runs the computer to 6502 cycle `until`.
    pub fn run(&mut self, until: u64) {
        while self.board.now < until {
            if self.board.now >= self.started + timer(self.timer) {
                self.timer += 1;
                self.board.irq = true;
            }
            let stop = until.min(self.started + timer(self.timer));
            if self.held {
                self.board.now = stop;
                continue;
            }
            let b = &mut self.board;
            if trace::active_for("audiocpu") {
                while b.now < stop {
                    let c = &self.cpu;
                    trace::write_lines(&format!(
                        "{:04X} {:02X} {:02X} {:02X} {:02X} {:02X} {}\n",
                        c.pc, c.a, c.x, c.y, c.p, c.s, b.now
                    ));
                    self.cpu.step(b);
                }
                continue;
            }
            while b.now < stop {
                let from = self.cpu.pc;
                self.cpu.step(b);
                if self.cpu.branched_back(from) && b.now < stop {
                    let board = &*b;
                    let skipped = self.cpu.pass_wait(stop - board.now, |a| {
                        if a >= 0x4000 {
                            Some(board.program[usize::from(a)])
                        } else {
                            (a & 0x1000 == 0).then(|| board.ram[usize::from(a & 0xFFF)])
                        }
                    });
                    b.now += skipped;
                }
            }
        }
    }

    /// Ends a frame at 6502 cycle `now` and mixes its sound.
    pub fn end_frame(&mut self, now: u64, mixer: &mut AudioMixer, render: bool) {
        self.run(now);
        let b = &mut self.board;
        b.listen();
        if render {
            let [left, right] = &b.sides;
            let pairs = b.stereo.as_chunks_mut::<2>().0.iter_mut();
            for ([l, r], (&a, &b)) in pairs.zip(left.iter().zip(right)) {
                *l = l.saturating_add(a);
                *r = r.saturating_add(b);
            }
            mixer.mix_resampled_stereo(&b.stereo, 256);
        }
        b.stereo.clear();
        for s in &mut b.sides {
            s.clear();
        }
    }
}

impl Stateful for SoundBoard {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"S2SN", 1, |io, _| {
            self.cpu.state(io);
            self.held.state(io);
            self.timer.state(io);
            self.started.state(io);
            let b = &mut self.board;
            b.ram.state(io);
            io.bytes(&mut b.eeprom);
            b.ym.state(io);
            for p in &mut b.pokeys {
                p.state(io);
            }
            if let Some(t) = &mut b.tms {
                t.state(io);
            }
            b.switches.state(io);
            b.wheels.state(io);
            b.command.state(io);
            b.command_waits.state(io);
            b.answer.state(io);
            b.answer_waits.state(io);
            b.took.state(io);
            b.gave.state(io);
            b.irq.state(io);
            b.speech.state(io);
            b.speech_fast.state(io);
            b.running.state(io);
            b.volumes.state(io);
            b.ym_at.state(io);
            b.pokey_at.state(io);
            b.speech_rest.state(io);
            b.filter.state.state(io);
            b.now.state(io);
            if io.loading() {
                b.stereo.clear();
                for s in &mut b.sides {
                    s.clear();
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_volume_switch_divides_by_its_resistors() {
        // Nothing connected: all of it. All three: 50k against 13 k.
        assert_eq!(volume(7, &[100.0, 47.0, 22.0]), 65536);
        let all = f64::from(volume(0, &[100.0, 47.0, 22.0])) / 65536.0;
        assert!((all - 1.0 / (1.0 + 0.5 + 50.0 / 47.0 + 50.0 / 22.0)).abs() < 0.001);
    }

    #[test]
    fn the_timer_keeps_to_its_crystal() {
        // 2,500,000 interrupts are 10,240 seconds.
        assert_eq!(timer(2_500_000), 14_318_181 * 1280);
    }

    #[test]
    fn a_command_waits_until_the_6502_reads_it() {
        // NMI: LDA $1860, STA $1874, RTI; the program: LDX #$FF, TXS, JMP to itself.
        let mut p = vec![0; 0x1_0000];
        p[0x8000..0x8006].copy_from_slice(&[0xA2, 0xFF, 0x9A, 0x4C, 0x03, 0x80]);
        p[0x9000..0x9007].copy_from_slice(&[0xAD, 0x60, 0x18, 0x8D, 0x74, 0x18, 0x40]);
        p[0xFFFA..0xFFFE].copy_from_slice(&[0x00, 0x90, 0x00, 0x80]);
        let mut s = SoundBoard::new(p, Vec::new(), true);
        s.command(0x11);
        s.run(100);
        assert_eq!(s.waiting(), (true, false), "held in reset");
        s.board.command_waits = false;
        s.hold(false);
        s.run(150);
        s.command(0x5A);
        s.run(300);
        assert_eq!(s.waiting(), (false, true));
        assert_eq!(s.events(), (true, true));
        assert_eq!(s.take_answer(), 0x5A);
        assert_eq!((s.waiting(), s.events()), ((false, false), (false, false)));
    }
}
