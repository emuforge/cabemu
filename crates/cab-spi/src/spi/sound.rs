//! The sound side: a Z80 whose 256 KiB of program are RAM that the 386 fills (ROM on the single
//! boards), the YMF271, and the two byte FIFOs between the processors.

use forge_state::{StateIo, Stateful};
use forge_ymf271::Ymf271;
use forge_z80::{Bus, Cpu};

use super::flash::Flash;
use crate::{trace, z80};

/// Bytes of the Z80's program.
const PROGRAM: usize = 0x4_0000;
/// Master clocks of the YMF271 for a sample.
const CLOCKS_PER_SAMPLE: u64 = 384;

/// One direction between the processors: an IDT7201 or LH5496, 512 bytes deep.
#[derive(Clone, Debug)]
pub struct Fifo {
    data: [u8; 512],
    read: u16,
    len: u16,
}

impl Default for Fifo {
    fn default() -> Self {
        Self { data: [0; 512], read: 0, len: 0 }
    }
}

impl Fifo {
    /// Puts in a byte; a full chip ignores it.
    pub fn push(&mut self, val: u8) {
        if !self.full() {
            self.data[usize::from(self.read + self.len) % 512] = val;
            self.len += 1;
        }
    }

    /// Takes a byte; an empty chip gives none.
    pub fn pop(&mut self) -> u8 {
        if self.len == 0 {
            return 0;
        }
        let val = self.data[usize::from(self.read) % 512];
        self.read = (self.read + 1) % 512;
        self.len -= 1;
        val
    }

    /// Whether there is nothing to take.
    #[must_use]
    pub fn empty(&self) -> bool {
        self.len == 0
    }

    /// Whether there is no room.
    #[must_use]
    pub fn full(&self) -> bool {
        self.len == 512
    }
}

impl Stateful for Fifo {
    fn state(&mut self, io: &mut StateIo) {
        self.data.state(io);
        self.read.state(io);
        self.len.state(io);
        self.read %= 512;
        self.len = self.len.min(512);
    }
}

/// What the sound chip plays from.
pub enum SampleMemory {
    /// The main board's flash.
    Flash(Flash),
    /// A single board's mask ROM.
    Rom(Vec<u8>),
}

impl SampleMemory {
    fn cells(&self) -> &[u8] {
        match self {
            Self::Flash(f) => f.cells(),
            Self::Rom(r) => r,
        }
    }
}

/// The sound board without its processor.
pub struct SoundBoard {
    /// The Z80's program.
    pub program: Vec<u8>,
    ram: Vec<u8>,
    bank: u8,
    /// From the 386 to the Z80.
    pub to_sound: Fifo,
    /// From the Z80 to the 386; only a cartridge board has it.
    pub to_main: Fifo,
    two_way: bool,
    /// The coin switches (0 when closed).
    pub coins: u8,
    /// A single board's coins for the 386.
    pub coin_latch: u8,
    ymf: Ymf271,
    samples: SampleMemory,
}

impl Bus for SoundBoard {
    #[inline]
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let at = usize::from(addr);
        match addr {
            0x0000..=0x1fff => self.program[at],
            0x2000..=0x3fff => self.ram[at - 0x2000],
            0x8000..=0xffff => {
                self.program[(usize::from(self.bank) << 15 | at & 0x7fff) & (PROGRAM - 1)]
            }
            0x4008 => self.to_sound.pop(),
            0x4009 => {
                let room = !self.two_way || !self.to_main.full();
                u8::from(room && self.two_way) | u8::from(!self.to_sound.empty()) << 1
            }
            // JP1, "used when the game board is changed": both bits low where it stays in play.
            0x400a => 0xfc,
            0x4013 => self.coins,
            0x6000..=0x600f => {
                self.ymf.sync(self.samples.cells());
                match &self.samples {
                    SampleMemory::Flash(f) => self.ymf.read_with(addr as u8, |at| f.read(at)),
                    SampleMemory::Rom(r) => self.ymf.read(addr as u8, r),
                }
            }
            _ => 0,
        }
    }

    #[inline]
    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x2000..=0x3fff => self.ram[usize::from(addr) - 0x2000] = val,
            0x4004 => self.coin_latch = if val == 0 { 0 } else { 0xa0 | val },
            0x4008 if self.two_way => self.to_main.push(val),
            0x401b => self.bank = val & 7,
            0x6000..=0x600f => {
                self.ymf.sync(self.samples.cells());
                if let Some((at, val)) = self.ymf.write_memory(addr as u8, val)
                    && let SampleMemory::Flash(f) = &mut self.samples
                {
                    f.write(at, val);
                }
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xff
    }

    fn output(&mut self, _port: u16, _val: u8, _at: u64) -> u32 {
        0
    }

    #[inline]
    fn int(&mut self, _at: u64) -> bool {
        self.ymf.irq_pending()
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        // The chip's timers move between runs only.
        if self.ymf.irq_pending() { 0 } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        // RST 10h on the bus.
        0xd7
    }
}

/// The Z80 with its board, and the clocks that run them.
pub struct Sound {
    cpu: Cpu,
    /// The board around it.
    pub board: SoundBoard,
    /// Held in reset by the 386.
    stopped: bool,
    z80_hz: u64,
    ymf_hz: u64,
    /// The Z80 cycle at which the chip's next sample falls, and the fraction over `ymf_hz`.
    next_sample: u64,
    fraction: u64,
}

impl Sound {
    /// The sound side of a cartridge board (`two_way`, with the Z80 stopped until the 386 has
    /// filled its program) or of a single board.
    #[must_use]
    pub fn new(
        mut program: Vec<u8>,
        samples: SampleMemory,
        two_way: bool,
        z80_hz: u64,
        ymf_hz: u64,
    ) -> Self {
        program.resize(PROGRAM, 0);
        Self {
            cpu: z80::power_on(),
            board: SoundBoard {
                program,
                ram: vec![0; 0x2000],
                bank: 0,
                to_sound: Fifo::default(),
                to_main: Fifo::default(),
                two_way,
                coins: 0xff,
                coin_latch: 0,
                ymf: Ymf271::new(),
                samples,
            },
            stopped: two_way,
            z80_hz,
            ymf_hz,
            next_sample: 0,
            fraction: 0,
        }
    }

    /// The chip's samples a second.
    #[must_use]
    pub fn sample_rate(&self) -> u32 {
        (self.ymf_hz / CLOCKS_PER_SAMPLE) as u32
    }

    /// `RESET`: what the 386 loaded stays until it loads again.
    pub fn reset(&mut self) {
        let cycles = self.cpu.cycles();
        self.cpu = z80::power_on();
        self.cpu.set_cycles(cycles);
        let b = &mut self.board;
        b.bank = 0;
        b.to_sound = Fifo::default();
        b.to_main = Fifo::default();
        b.coin_latch = 0;
        b.ymf.reset();
        self.stopped = b.two_way;
    }

    /// The 386 holds the Z80 in reset, or lets it go.
    pub fn hold(&mut self, stopped: bool) {
        if stopped && !self.stopped {
            let cycles = self.cpu.cycles();
            self.cpu.reset();
            self.cpu.set_cycles(cycles);
        }
        self.stopped = stopped;
    }

    /// Runs the Z80 and the chip to a Z80 cycle.
    pub fn run(&mut self, until: u64) {
        while self.next_sample <= until {
            self.run_cpu(self.next_sample);
            self.fraction += self.z80_hz * CLOCKS_PER_SAMPLE;
            self.next_sample += self.fraction / self.ymf_hz;
            self.fraction %= self.ymf_hz;
            self.board.ymf.tick();
        }
        self.run_cpu(until);
    }

    /// Takes the stereo samples made since the last time: output channels 0 and 1 on a cartridge
    /// board, all four together on a single one.
    pub fn drain(&mut self, out: &mut Vec<i16>) {
        let board = &mut self.board;
        let stereo = board.two_way;
        board.ymf.drain(board.samples.cells(), |ch| {
            if stereo {
                out.extend([ch[0], ch[1]]);
            } else {
                let mixed = ch.iter().map(|&c| i32::from(c)).sum::<i32>();
                let mixed = mixed.clamp(-32768, 32767) as i16;
                out.extend([mixed, mixed]);
            }
        });
    }

    fn run_cpu(&mut self, until: u64) {
        if self.stopped {
            self.cpu.set_cycles(until.max(self.cpu.cycles()));
        } else if self.cpu.cycles() < until {
            trace::run_z80_as("audiocpu", &mut self.cpu, &mut self.board, until);
        }
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.stopped.state(io);
        self.next_sample.state(io);
        self.fraction.state(io);
        let b = &mut self.board;
        b.ram.state(io);
        b.bank.state(io);
        b.to_sound.state(io);
        b.to_main.state(io);
        b.coin_latch.state(io);
        b.ymf.state(io);
        if let SampleMemory::Flash(f) = &mut b.samples {
            b.program.state(io);
            f.state(io);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fifo_gives_its_bytes_in_order_and_ignores_more_than_512() {
        let mut f = Fifo::default();
        assert!(f.empty());
        for n in 0..600u32 {
            f.push(n as u8);
        }
        assert!(f.full());
        for n in 0..512u32 {
            assert_eq!(f.pop(), n as u8);
        }
        assert!(f.empty());
        assert_eq!(f.pop(), 0);
    }
}
