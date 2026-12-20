//! Gottlieb's second video sound board: a 6502 for a DAC whose volume is a second DAC, a 6502
//! for two AY-3-8913 and the SP0250 speech chip, and a timer that interrupts the latter.
//!
//! From MAME 0.289's `src/mame/shared/gottlieb_a.cpp` by Aaron Giles (BSD-3-Clause).

use forge_6502::{Bus, Cpu, Variant};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;

use super::bins::Bins;
use cab_board::sp0250::{CLOCKS_PER_SAMPLE, Sp0250};

/// Both 6502s' clock.
pub const CLOCK: u64 = 1_000_000;
/// The 6502's clocks for one speech sample: the chip runs at 3.12 MHz.
const SPEECH_SAMPLE: u64 = CLOCKS_PER_SAMPLE as u64 * CLOCK / 3_120_000;
/// Clocks for which the timer holds its interrupt line.
const NMI_WIDTH: u64 = 4;
/// Clocks between two of an AY's steps, at twice the 6502's clock.
const PSG_STEP: u32 = 4;

/// The 6502 with the DACs.
#[derive(Clone, Debug)]
struct DacSide {
    rom: Box<[u8; 0x2000]>,
    ram: Box<[u8; 0x400]>,
    now: u64,
    latch: u8,
    irq: bool,
    nmi: bool,
    volume: u8,
    value: u8,
    at: u64,
    out: Bins,
}

impl DacSide {
    fn flush(&mut self) {
        let level =
            (i32::from(self.value) * 2 - 255) * i32::from(self.volume) * 32767 / (255 * 255);
        self.out.hold(level, (self.now - self.at) as u32);
        self.at = self.now;
    }

    fn peek(&self, address: u16) -> Option<u8> {
        match address >> 14 {
            0 => Some(self.ram[usize::from(address & 0x3FF)]),
            3 => Some(self.rom[usize::from(address & 0x1FFF)]),
            _ => None,
        }
    }
}

impl Bus for DacSide {
    fn read(&mut self, address: u16) -> u8 {
        self.now += 1;
        if address >> 14 == 2 {
            self.irq = false;
            return self.latch;
        }
        self.peek(address).unwrap_or(0xFF)
    }

    fn write(&mut self, address: u16, value: u8) {
        self.now += 1;
        match address >> 14 {
            0 => self.ram[usize::from(address & 0x3FF)] = value,
            1 => {
                self.flush();
                if address & 1 == 0 {
                    self.volume = value;
                } else {
                    self.value = value;
                }
            }
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        std::mem::take(&mut self.nmi)
    }

    fn irq(&mut self) -> bool {
        self.irq
    }
}

/// The 6502 with the sound generators and the speech.
#[derive(Clone, Debug)]
struct PsgSide {
    rom: Box<[u8; 0x4000]>,
    ram: Box<[u8; 0x400]>,
    now: u64,
    latch: u8,
    irq: bool,
    /// The timer's next interrupt, and the end of the last one.
    timer_at: u64,
    timer_off: u64,
    rate: u8,
    control: u8,
    /// Set when this side signals the DAC side.
    signal: bool,
    psg: [Ym2149; 2],
    address: [u8; 2],
    psg_latch: u8,
    psg_at: u64,
    psg_out: Bins,
    speech: Sp0250,
    speech_latch: u8,
    speech_at: u64,
    /// The speech at its own 10 kHz: the mixer filters it, as the board's amplifier does.
    speech_out: Vec<i16>,
}

impl PsgSide {
    fn timer_level(&self) -> bool {
        self.now < self.timer_off && self.control & 1 != 0
    }

    #[inline(always)]
    fn tick(&mut self) {
        self.now += 1;
        if self.now >= self.timer_at {
            self.timer_off = self.timer_at + NMI_WIDTH;
            self.timer_at += 4 * 256 * (256 - u64::from(self.rate));
        }
    }

    fn flush_psg(&mut self) {
        while self.psg_at + u64::from(PSG_STEP) <= self.now {
            let [a, b] = &mut self.psg;
            let level = ((psg_level(a) + psg_level(b)) * PSG_LEVEL) as i32;
            self.psg_out.hold(level, PSG_STEP);
            a.clock_many(2 * PSG_STEP);
            b.clock_many(2 * PSG_STEP);
            self.psg_at += u64::from(PSG_STEP);
        }
    }

    fn flush_speech(&mut self) {
        while self.speech_at + SPEECH_SAMPLE <= self.now {
            self.speech_at += SPEECH_SAMPLE;
            self.speech_out.push((self.speech.sample() * 256) as i16);
        }
    }

    fn set_control(&mut self, value: u8) {
        let was = std::mem::replace(&mut self.control, value);
        if was & 0x04 != 0 && value & 0x04 == 0 {
            // BDIR falls: bit 3 chooses the chip, bit 4 is BC1.
            let chip = usize::from(value & 0x08 == 0);
            self.flush_psg();
            if value & 0x10 != 0 {
                self.address[chip] = self.psg_latch;
            } else if self.address[chip] < 16 {
                self.psg[chip].write(self.address[chip], self.psg_latch);
            }
        }
        if was & 0x40 == 0 && value & 0x40 != 0 {
            self.flush_speech();
            self.speech.write(self.speech_latch);
        }
        if (was ^ value) & 0x80 != 0 {
            self.flush_speech();
            self.speech.reset();
        }
    }

    fn peek(&self, address: u16) -> Option<u8> {
        match address >> 13 {
            0 => Some(self.ram[usize::from(address & 0x3FF)]),
            6 | 7 => Some(self.rom[usize::from(address & 0x3FFF)]),
            _ => None,
        }
    }
}

/// What a channel of the AYs gives at each of its sixteen levels, of the loudest: voltages that
/// Matthew Westcott measured on an AY-3-8910 and published in 2001.
const PSG_CURVE: [f32; 16] = [
    0.0, 0.0137, 0.0205, 0.0291, 0.0423, 0.0618, 0.0847, 0.1369, 0.1691, 0.2647, 0.3527, 0.4499,
    0.5704, 0.6873, 0.8482, 1.0,
];
/// The loudest level of one channel.
const PSG_LEVEL: f32 = 6_900.0;

/// The three channels of `chip` together.
fn psg_level(chip: &Ym2149) -> f32 {
    (0..3).map(|ch| PSG_CURVE[usize::from(chip.channel(ch) & 15)]).sum()
}

impl Bus for PsgSide {
    fn read(&mut self, address: u16) -> u8 {
        self.tick();
        match address >> 11 {
            0x0C..=0x0F => {
                // The test switch is off and the jumpers are open.
                self.flush_speech();
                if self.speech.wants_data() { 0xFF } else { 0x7F }
            }
            0x15 => {
                self.irq = false;
                self.latch
            }
            0x16 => {
                self.signal = true;
                0xFF
            }
            _ => self.peek(address).unwrap_or(0xFF),
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        self.tick();
        match address >> 11 {
            0x00..=0x03 => self.ram[usize::from(address & 0x3FF)] = value,
            0x04..=0x07 => self.speech_latch = value,
            0x08..=0x0B => self.set_control(value),
            0x10..=0x13 => self.psg_latch = value,
            0x14 => self.rate = value,
            0x16 => self.signal = true,
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        self.timer_level()
    }

    fn irq(&mut self) -> bool {
        self.irq
    }
}

/// The board.
#[derive(Clone, Debug)]
pub struct Sound2 {
    dac_cpu: Cpu,
    dac: DacSide,
    psg_cpu: Cpu,
    psg: PsgSide,
    last_command: u8,
}

fn boxed<const N: usize>(bytes: &[u8]) -> Box<[u8; N]> {
    let mut out = Box::new([0xFF; N]);
    let n = bytes.len().min(N);
    out[..n].copy_from_slice(&bytes[..n]);
    out
}

impl Sound2 {
    /// The board with the DAC side's 8 KiB at 0xC000 and the other side's 16 KiB at 0xC000.
    #[must_use]
    pub fn new(dac_rom: &[u8], psg_rom: &[u8]) -> Self {
        Self {
            dac_cpu: Cpu::new(Variant::Nmos),
            dac: DacSide {
                rom: boxed(dac_rom),
                ram: Box::new([0; 0x400]),
                now: 0,
                latch: 0,
                irq: false,
                nmi: false,
                volume: 0,
                value: 0,
                at: 0,
                out: Bins::default(),
            },
            psg_cpu: Cpu::new(Variant::Nmos),
            psg: PsgSide {
                rom: boxed(psg_rom),
                ram: Box::new([0; 0x400]),
                now: 0,
                latch: 0,
                irq: false,
                timer_at: 4 * 256 * 256,
                timer_off: 0,
                rate: 0,
                control: 0,
                signal: false,
                psg: [Ym2149::ay38910(), Ym2149::ay38910()],
                address: [0; 2],
                psg_latch: 0,
                psg_at: 0,
                psg_out: Bins::default(),
                speech: Sp0250::new(),
                speech_latch: 0,
                speech_at: 0,
                speech_out: Vec::with_capacity(256),
            },
            last_command: 0,
        }
    }

    /// The main board's reset line.
    pub fn reset(&mut self) {
        self.dac_cpu.reset();
        self.psg_cpu.reset();
    }

    /// Starts a frame of sound.
    pub fn begin_frame(&mut self) {
        self.dac.out.begin_frame();
        self.psg.psg_out.begin_frame();
        self.psg.speech_out.clear();
    }

    /// A command from the main board at the clock `at`: 0xFF is none, and a command after it
    /// interrupts both 6502s.
    pub fn command(&mut self, value: u8, at: u64) {
        self.run_to(at);
        if value != 0xFF {
            self.dac.latch = value;
            self.psg.latch = value;
            if self.last_command == 0xFF {
                self.dac.irq = true;
                self.psg.irq = true;
            }
        }
        self.last_command = value;
    }

    /// Runs both 6502s to the clock `target`. Only the PSG side signals the other, so the DAC side
    /// follows it.
    pub fn run_to(&mut self, target: u64) {
        while self.psg_cpu.cycles() < target && !self.psg_cpu.halted() {
            let from = self.psg_cpu.pc;
            self.psg_cpu.step(&mut self.psg);
            if std::mem::take(&mut self.psg.signal) {
                self.run_dac(self.psg.now);
                self.dac.nmi = true;
            }
            if self.psg_cpu.branched_back(from) && self.psg.now >= self.psg.timer_off {
                let left = target.min(self.psg.timer_at - 1).saturating_sub(self.psg.now);
                let psg = &self.psg;
                self.psg.now += self.psg_cpu.pass_wait(left, |a| psg.peek(a));
            }
        }
        self.run_dac(target);
    }

    fn run_dac(&mut self, target: u64) {
        while self.dac_cpu.cycles() < target && !self.dac_cpu.halted() {
            let from = self.dac_cpu.pc;
            self.dac_cpu.step(&mut self.dac);
            if self.dac_cpu.branched_back(from) && !self.dac.nmi {
                let left = target.saturating_sub(self.dac.now);
                let dac = &self.dac;
                self.dac.now += self.dac_cpu.pass_wait(left, |a| dac.peek(a));
            }
        }
    }

    /// Brings the outputs up to the clock, at the end of a frame.
    pub fn end_frame(&mut self) {
        self.dac.flush();
        self.psg.flush_psg();
        self.psg.flush_speech();
    }

    /// The frame's samples: the DAC's, the two AYs' together, and the speech's.
    #[must_use]
    pub fn outputs(&self) -> [&[i16]; 3] {
        [self.dac.out.samples(), self.psg.psg_out.samples(), &self.psg.speech_out]
    }
}

impl Stateful for Sound2 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GSN2", 1, |io, _| {
            self.dac_cpu.state(io);
            self.psg_cpu.state(io);
            self.last_command.state(io);
            let d = &mut self.dac;
            d.ram.state(io);
            d.now.state(io);
            d.latch.state(io);
            d.irq.state(io);
            d.nmi.state(io);
            d.volume.state(io);
            d.value.state(io);
            d.at.state(io);
            d.out.state(io);
            let p = &mut self.psg;
            p.ram.state(io);
            p.now.state(io);
            p.latch.state(io);
            p.irq.state(io);
            p.timer_at.state(io);
            p.timer_off.state(io);
            p.rate.state(io);
            p.control.state(io);
            for chip in &mut p.psg {
                chip.state(io);
            }
            p.address.state(io);
            p.psg_latch.state(io);
            p.psg_at.state(io);
            p.psg_out.state(io);
            p.speech.state(io);
            p.speech_latch.state(io);
            p.speech_at.state(io);
        });
    }
}
