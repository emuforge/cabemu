//! Data East Pinball's sound board 520-5077, in Tattoo Assassins: a 6809 and a BSMT2000.
//!
//! The board's parts and addresses are from MAME 0.289's `decobsmt.cpp` (BSD-3-Clause, R. Belmont)
//! and the chip's pins from its `bsmt2000.cpp` (BSD-3-Clause, Aaron Giles). The BSMT2000 is a
//! TMS320C15 with a program of its own in its ROM, which is not used: see [`cab_board::bsmt`].

use cab_board::bsmt::Bsmt;
use cab_sched::AudioMixer;
use forge_m6809::{Bus, Cpu};
use forge_state::{StateIo, Stateful};

/// The board's crystal in Hz: the ticks of this module.
pub const CRYSTAL: u64 = 24_000_000;
/// Ticks of a 6809 cycle.
const CYCLE: u64 = 12;
/// Ticks of a sample: the chip's loop takes 250.5 of its 4-clock cycles on average, 23,952 Hz.
const SAMPLE: u64 = 1002;
/// Ticks from a reset until the chip looks at its first write, about 5 ms.
const BOOT: u64 = 120_000;
/// The voices of the mode that the game chooses.
const VOICES: usize = 11;
/// FIRQs a second, as MAME has them measured on a pinball machine.
const FIRQ_HZ: u64 = 489;

/// What the 6809 sees.
struct Board {
    rom: Box<[u8; 0x10000]>,
    ram: Box<[u8; 0x2000]>,
    samples: Vec<u8>,
    chip: Bsmt,
    /// High byte of the next write to the chip, and the chip's reset line.
    latch: u8,
    reset_line: u8,
    /// The command from the main board.
    command: u8,
    /// The chip took a write: the 6809's IRQ.
    ready: bool,
    now: u64,
    /// When the chip runs its next sample, and when it has started after a reset.
    due: u64,
    boot: u64,
    out: Vec<i16>,
    render: bool,
}

impl Bus for Board {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0..=0x1FFF => self.ram[usize::from(addr)],
            0x2002 | 0x2003 => self.command,
            0x2006 | 0x2007 => u8::from(self.chip.pending.is_none()) << 7,
            _ => self.rom[usize::from(addr)],
        }
    }

    #[inline]
    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0..=0x1FFF => self.ram[usize::from(addr)] = val,
            0x2000 | 0x2001 => {
                if self.reset_line & 0x80 != 0 && val & 0x80 == 0 {
                    self.chip.reset();
                    self.boot = self.now + BOOT;
                }
                self.reset_line = val;
            }
            0x6000 => self.latch = val,
            0xA000..=0xA0FF => {
                let word = u16::from_be_bytes([self.latch, val]);
                self.chip.pending = Some((!addr as u8, word));
                self.ready = false;
            }
            _ => {}
        }
    }

    #[inline]
    fn read_is_pure(&self, addr: u16) -> bool {
        !(0x2002..0x2008).contains(&addr)
    }
}

/// The sound board.
pub struct SoundBoard {
    cpu: Cpu,
    board: Board,
    /// FIRQs so far, and the line.
    firqs: u64,
    firq: bool,
    /// The main board holds the 6809 in reset.
    held: bool,
}

impl SoundBoard {
    /// A board with its program `rom` and `samples`.
    #[must_use]
    pub fn new(rom: &[u8], samples: &[u8]) -> Self {
        let mut program = vec![0xFF; 0x10000];
        let len = rom.len().min(program.len());
        program[..len].copy_from_slice(&rom[..len]);
        let mut board = Self {
            cpu: Cpu::new(),
            board: Board {
                rom: program.into_boxed_slice().try_into().expect("64 KiB"),
                ram: super::arm::ram(),
                samples: samples.to_vec(),
                chip: Bsmt::new(VOICES),
                latch: 0,
                reset_line: 0,
                command: 0,
                ready: false,
                now: 0,
                due: SAMPLE,
                boot: BOOT,
                out: Vec::with_capacity(1024),
                render: true,
            },
            firqs: 0,
            firq: false,
            held: false,
        };
        board.reset();
        board
    }

    /// Back to power on.
    pub fn reset(&mut self) {
        let b = &mut self.board;
        b.ram.fill(0);
        b.chip = Bsmt::new(VOICES);
        (b.latch, b.reset_line, b.command, b.ready) = (0, 0, 0, false);
        (b.now, b.due, b.boot) = (0, SAMPLE, BOOT);
        b.out.clear();
        (self.firqs, self.firq, self.held) = (0, false, false);
        self.cpu = Cpu::new();
        self.cpu.reset(b);
    }

    /// Runs the board up to time `to` (in ticks of [`CRYSTAL`]).
    pub fn run_to(&mut self, to: u64) {
        while self.board.now < to {
            let b = &mut self.board;
            if b.now >= b.due {
                b.due += SAMPLE;
                let (mut l, mut r) = (0, 0);
                if b.now >= b.boot {
                    b.ready |= b.chip.take();
                    (l, r) = b.chip.sample(&b.samples);
                }
                if b.render {
                    b.out.extend([l, r]);
                }
            }
            let firq_at = (self.firqs + 1) * CRYSTAL / FIRQ_HZ;
            if b.now >= firq_at {
                self.firqs += 1;
                self.firq = true;
            }
            let next = to.min(b.due).min(firq_at.max(b.now + 1));
            if self.held {
                b.now = next.max(b.now + 1);
                continue;
            }
            self.cpu.set_irq(b.ready);
            self.cpu.set_firq(self.firq);
            // The line is held until it is answered: this step takes it when it is not masked.
            if self.firq && self.cpu.cc & 0x40 == 0 {
                self.firq = false;
            }
            let from = self.cpu.pc;
            let mut ran = self.cpu.step(b);
            if self.cpu.branched_back(from) {
                let left = next.saturating_sub(b.now) / CYCLE;
                ran += self.cpu.pass_wait(b, (left as u32).saturating_sub(ran));
            }
            b.now += u64::from(ran) * CYCLE;
        }
    }

    /// The main board sends command `val` at time `at`. Two of its lines are crossed on the board.
    pub fn command(&mut self, val: u8, at: u64) {
        self.run_to(at);
        self.board.command = val & 0xF6 | val >> 3 & 1 | (val & 1) << 3;
    }

    /// The main board holds (`held`) or lets go the 6809's reset line at time `at`.
    pub fn hold(&mut self, held: bool, at: u64) {
        if held != self.held {
            self.run_to(at);
            self.held = held;
            if held {
                self.cpu.reset(&mut self.board);
            }
        }
    }

    /// Whether the next frame's samples are kept.
    pub fn set_render(&mut self, render: bool) {
        self.board.render = render;
    }

    /// Ends a frame at time `at`: runs up to it and mixes what it made into `mixer`.
    pub fn end_frame(&mut self, at: u64, mixer: &mut AudioMixer) {
        self.run_to(at);
        mixer.mix_resampled_stereo(&self.board.out, 256);
        self.board.out.clear();
    }
}

impl Stateful for SoundBoard {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        let b = &mut self.board;
        io.bytes(&mut b.ram[..]);
        b.chip.state(io);
        b.latch.state(io);
        b.reset_line.state(io);
        b.command.state(io);
        b.ready.state(io);
        b.now.state(io);
        b.due.state(io);
        b.boot.state(io);
        self.firqs.state(io);
        self.firq.state(io);
        self.held.state(io);
    }
}

/// Tattoo Assassins' serial memory: 1,024 bytes, read as bits from any byte on.
///
/// From MAME 0.289's `fghthist.cpp`, whose notes give the commands: 24 bits with CS high, `11` to
/// read or `00` to write and the address in bits 20..19 and 7..0, then the data.
#[derive(Clone, Debug)]
pub struct SerialRam {
    data: Vec<u8>,
    /// What the data line gives.
    pub out: bool,
    clock: bool,
    bits: u32,
    count: u32,
    /// 1 while reading and 2 while writing.
    command: u8,
    read: u32,
    address: u32,
}

impl SerialRam {
    /// The size in bytes.
    pub const SIZE: usize = 1024;

    /// A memory holding `data`, or ones.
    #[must_use]
    pub fn new(data: Option<&[u8]>) -> Self {
        let mut ram = Self {
            data: vec![0xFF; Self::SIZE],
            out: false,
            clock: false,
            bits: 0,
            count: 0,
            command: 0,
            read: 0,
            address: 0,
        };
        ram.load(data.unwrap_or(&[]));
        ram
    }

    /// Back to power on, which keeps the data.
    pub fn power_on(&mut self) {
        let data = std::mem::take(&mut self.data);
        *self = Self { data: Vec::new(), ..Self::new(None) };
        self.data = data;
    }

    /// The bytes.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Puts back what was kept, when it is the memory's size.
    pub fn load(&mut self, kept: &[u8]) {
        if kept.len() == Self::SIZE {
            self.data.copy_from_slice(kept);
        }
    }

    /// The board drives CS, CLK and DI.
    pub fn wire(&mut self, cs: bool, clk: bool, di: bool) {
        if !cs {
            (self.count, self.command, self.read) = (0, 0, 0);
        } else if clk && !self.clock {
            self.take(di);
        }
        self.clock = clk;
    }

    fn take(&mut self, di: bool) {
        if self.count >= 32 {
            self.count = 0;
        }
        if self.command == 1 {
            let at = (self.address + self.read / 8) as usize % Self::SIZE;
            self.out = self.data[at] >> (7 - self.read % 8) & 1 != 0;
            self.read += 1;
            return;
        }
        self.bits = self.bits << 1 | u32::from(di);
        self.count += 1;
        if self.command == 2 {
            if self.count == 32 {
                self.data[self.address as usize] = self.bits as u8;
            }
        } else if self.count == 24 {
            self.address = (self.bits & 0x18_0000) >> 11 | self.bits & 0xFF;
            match self.bits >> 22 & 3 {
                3 => {
                    self.out = self.data[self.address as usize] & 0x80 != 0;
                    (self.read, self.command) = (1, 1);
                }
                0 => self.command = 2,
                _ => {}
            }
        }
    }
}

impl Stateful for SerialRam {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.data);
        self.out.state(io);
        self.clock.state(io);
        self.bits.state(io);
        self.count.state(io);
        self.command.state(io);
        self.read.state(io);
        self.address.state(io);
        self.address %= Self::SIZE as u32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_serial_memory_writes_a_byte_and_reads_on_across_bytes() {
        let mut ram = SerialRam::new(None);
        let send = |ram: &mut SerialRam, word: u32, bits: u32| {
            for i in (0..bits).rev() {
                let di = word >> i & 1 != 0;
                ram.wire(true, false, di);
                ram.wire(true, true, di);
            }
        };
        send(&mut ram, 0x08_0002 << 8 | 0x5A, 32);
        ram.wire(false, false, false);
        assert_eq!(ram.data()[0x102], 0x5A);
        send(&mut ram, 0xC8_0002, 24);
        let mut got = u32::from(ram.out);
        for _ in 1..12 {
            ram.wire(true, false, false);
            ram.wire(true, true, false);
            got = got << 1 | u32::from(ram.out);
        }
        assert_eq!(got, 0x5AF);
    }
}
