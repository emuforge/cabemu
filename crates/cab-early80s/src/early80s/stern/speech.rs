//! The speech half of Stern's sound board: an S14001A with its clock and volume in a latch.

use forge_s14001a::{CLOCKS_PER_SAMPLE, ROM_SIZE, S14001a};
use forge_state::{StateIo, Stateful};

/// Z80 cycles averaged into one sample. A frame is a whole number of them.
const BIN: u64 = 40;
/// One step of the 4-bit converter at full volume.
const STEP: i32 = 2048;

/// The chip and what drives it.
#[derive(Clone, Debug)]
pub struct Speech {
    chip: S14001a,
    rom: Vec<u8>,
    level: i8,
    /// 0 to 7, and Z80 cycles in one of the chip's samples.
    volume: u8,
    period: u64,
    /// The Z80's cycles so far, and the one that the chip's next sample is due at.
    now: u64,
    due: u64,
    sum: i64,
    out: Vec<i16>,
}

impl Speech {
    /// The board with its speech ROMs.
    #[must_use]
    pub fn new(rom: &[u8]) -> Self {
        let mut s = Self {
            chip: S14001a::new(),
            rom: rom[..rom.len().min(ROM_SIZE)].to_vec(),
            level: 0,
            volume: 0,
            period: 0,
            now: 0,
            due: 0,
            sum: 0,
            out: Vec::with_capacity(1100),
        };
        s.set(0);
        s
    }

    /// Back to power on, with the sound's clock going on.
    pub fn reset(&mut self) {
        self.chip = S14001a::new();
        self.level = 0;
        self.set(0);
    }

    /// Bits 0 to 2 the clock, 3 to 5 the volume. One counter divides 2.5 MHz by 16 to 9 and the
    /// next by 8.
    fn set(&mut self, value: u8) {
        self.volume = value >> 3 & 7;
        self.period = u64::from(16 - (value & 7)) * 8 * u64::from(CLOCKS_PER_SAMPLE);
    }

    /// Starts a frame of sound.
    pub fn begin_frame(&mut self) {
        self.out.clear();
    }

    /// The samples so far, each the mean of 40 cycles.
    #[must_use]
    pub fn output(&self) -> &[i16] {
        &self.out
    }

    /// Runs to the Z80's cycle `at`.
    pub fn run_to(&mut self, at: u64) {
        while self.now < at {
            let until = at.min(self.due);
            self.hold(until);
            if self.now == self.due {
                self.level = self.chip.sample(&self.rom);
                self.due = self.now + self.period;
            }
        }
    }

    fn hold(&mut self, until: u64) {
        let level = i32::from(self.level) * STEP * i32::from(self.volume) / 7;
        while self.now < until {
            let n = (until - self.now).min(BIN - self.now % BIN);
            self.now += n;
            self.sum += i64::from(level) * n as i64;
            if self.now.is_multiple_of(BIN) {
                self.out.push((self.sum / BIN as i64) as i16);
                self.sum = 0;
            }
        }
    }

    /// Port 0x44, written: a word to say, or clock and volume.
    pub fn write(&mut self, value: u8, at: u64) {
        self.run_to(at);
        match value >> 6 {
            0 => {
                // The chip takes START on its second clock from here.
                let clock = self.period / u64::from(CLOCKS_PER_SAMPLE);
                self.chip.start(value);
                self.level = 0;
                self.due = (self.now / clock + 2) * clock;
            }
            1 => self.set(value),
            _ => {}
        }
    }

    /// Whether the chip speaks.
    pub fn busy(&mut self, at: u64) -> bool {
        self.run_to(at);
        self.chip.busy()
    }
}

impl Stateful for Speech {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BZSP", 1, |io, _| {
            self.chip.state(io);
            self.level.state(io);
            self.volume.state(io);
            self.period.state(io);
            self.now.state(io);
            self.due.state(io);
            self.sum.state(io);
        });
        if io.loading() {
            self.volume &= 7;
            self.period = self.period.clamp(1, 256);
            self.due = self.due.clamp(self.now, self.now + 256);
            self.level = self.level.clamp(-7, 8);
        }
    }
}
