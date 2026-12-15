//! Clean-room 93C46 16-bit Microwire serial EEPROM (64 x 16-bit words = 128 bytes).
//!
//! Derived from the public Microchip 93C46/93LC46B 1K Microwire Serial EEPROM
//! datasheet (x16 organization: 1 start bit, 2 opcode bits, 6 address bits,
//! 16 data bits). Used by Cave 1st-Gen 68000 and Kaneko 16 arcade boards.

use forge_state::{StateIo, Stateful};

const PHASE_IDLE: u8 = 0;
const PHASE_CMD: u8 = 1;
const PHASE_WRITE_DATA: u8 = 2;
const PHASE_READ: u8 = 3;
const PHASE_DONE: u8 = 4;

/// 93C46 Microwire serial EEPROM organized as 64 big-endian 16-bit words (128 bytes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Eeprom93c46 {
    /// Stored memory bytes in big-endian word order (64 words = 128 bytes).
    data: [u8; 128],
    cs: bool,
    clk: bool,
    di: bool,
    do_bit: bool,
    phase: u8,
    bits: u32,
    bit_count: u8,
    opcode: u8,
    addr: u8,
    read_word: u16,
    read_bit: u8,
    write_enabled: bool,
    streaming: bool,
}

impl Default for Eeprom93c46 {
    fn default() -> Self {
        Self::new(false)
    }
}

impl Eeprom93c46 {
    /// Total EEPROM capacity in bytes (64 x 16-bit words).
    pub const SIZE: usize = 128;

    /// Creates a freshly erased (`0xFF`) 93C46 EEPROM.
    ///
    /// When `streaming` is `true`, consecutive READ clocks automatically advance
    /// through subsequent 16-bit addresses while CS stays high.
    #[must_use]
    pub const fn new(streaming: bool) -> Self {
        Self {
            data: [0xFF; Self::SIZE],
            cs: false,
            clk: false,
            di: false,
            do_bit: true,
            phase: PHASE_IDLE,
            bits: 0,
            bit_count: 0,
            opcode: 0,
            addr: 0,
            read_word: 0xFFFF,
            read_bit: 0,
            write_enabled: false,
            streaming,
        }
    }

    /// Resets serial protocol state while preserving stored EEPROM contents.
    pub fn reset_lines(&mut self) {
        self.cs = false;
        self.clk = false;
        self.di = false;
        self.do_bit = true;
        self.phase = PHASE_IDLE;
        self.bits = 0;
        self.bit_count = 0;
        self.opcode = 0;
        self.addr = 0;
        self.read_word = 0xFFFF;
        self.read_bit = 0;
    }

    /// Returns the raw 128-byte backing buffer (big-endian 16-bit words).
    #[must_use]
    pub const fn data(&self) -> &[u8] {
        &self.data
    }

    /// Replaces the backing memory with `bytes` (up to 128 bytes).
    pub fn load_bytes(&mut self, bytes: &[u8]) {
        let len = bytes.len().min(Self::SIZE);
        self.data[..len].copy_from_slice(&bytes[..len]);
    }

    /// Replaces the backing memory with big-endian 16-bit `words` (up to 64 words).
    pub fn load_words(&mut self, words: &[u16]) {
        for (i, &w) in words.iter().enumerate().take(64) {
            self.write_word(i, w);
        }
    }

    /// Reads the big-endian 16-bit word at `word_index` (`0..64`).
    #[must_use]
    #[inline]
    pub fn read_word(&self, word_index: usize) -> u16 {
        let off = (word_index & 0x3f) * 2;
        u16::from_be_bytes([self.data[off], self.data[off + 1]])
    }

    /// Writes a big-endian 16-bit word at `word_index` (`0..64`).
    #[inline]
    pub fn write_word(&mut self, word_index: usize, value: u16) {
        let off = (word_index & 0x3f) * 2;
        let b = value.to_be_bytes();
        self.data[off] = b[0];
        self.data[off + 1] = b[1];
    }

    /// Returns the current `CS` pin level.
    #[must_use]
    #[inline]
    pub const fn cs(&self) -> bool {
        self.cs
    }

    /// Returns the current `DO` output pin logic level (`true` = high / ready).
    #[must_use]
    #[inline]
    pub const fn do_read(&self) -> bool {
        self.do_bit
    }

    /// Updates `DI`, `CS`, and `CLK` in one call (DI latched before CLK rising edge).
    pub fn write_lines(&mut self, cs: bool, clk: bool, di: bool) {
        self.di = di;
        if !cs {
            self.cs = false;
            self.clk = clk;
            self.phase = PHASE_IDLE;
            self.bits = 0;
            self.bit_count = 0;
            self.do_bit = true;
            return;
        }
        let rising = clk && !self.clk;
        self.cs = true;
        self.clk = clk;
        if rising {
            self.clock_rising();
        }
    }

    /// Sets the `DI` data-in line state.
    #[inline]
    pub fn set_di(&mut self, high: bool) {
        self.di = high;
    }

    /// Sets the `CS` chip-select line state.
    #[inline]
    pub fn set_cs(&mut self, high: bool) {
        if !high {
            self.cs = false;
            self.phase = PHASE_IDLE;
            self.bits = 0;
            self.bit_count = 0;
            self.do_bit = true;
        } else {
            self.cs = true;
        }
    }

    /// Sets the `CLK` serial clock line state, advancing on rising edges when `CS` is high.
    #[inline]
    pub fn set_clk(&mut self, high: bool) {
        let rising = high && !self.clk;
        self.clk = high;
        if self.cs && rising {
            self.clock_rising();
        }
    }

    fn read_word_be(&self, addr: u8) -> u16 {
        let idx = usize::from(addr & 0x3F) * 2;
        u16::from_be_bytes([self.data[idx], self.data[idx + 1]])
    }

    fn write_word_be(&mut self, addr: u8, val: u16) {
        let idx = usize::from(addr & 0x3F) * 2;
        let bytes = val.to_be_bytes();
        self.data[idx] = bytes[0];
        self.data[idx + 1] = bytes[1];
    }

    fn clock_rising(&mut self) {
        match self.phase {
            PHASE_IDLE => {
                if self.di {
                    self.phase = PHASE_CMD;
                    self.bits = 0;
                    self.bit_count = 0;
                }
            }
            PHASE_CMD => {
                self.bits = (self.bits << 1) | u32::from(self.di);
                self.bit_count += 1;
                if self.bit_count == 8 {
                    let op = ((self.bits >> 6) & 3) as u8;
                    let addr = (self.bits & 0x3F) as u8;
                    self.opcode = op;
                    self.addr = addr;
                    match op {
                        // READ (10): output dummy 0 on DO, then 16 data bits MSB first.
                        2 => {
                            self.phase = PHASE_READ;
                            self.read_word = self.read_word_be(addr);
                            self.read_bit = 0;
                            self.do_bit = false;
                        }
                        // WRITE (01): receive 16 data bits.
                        1 => {
                            self.phase = PHASE_WRITE_DATA;
                            self.bits = 0;
                            self.bit_count = 0;
                        }
                        // ERASE (11): erase single word to 0xFFFF.
                        3 => {
                            if self.write_enabled {
                                self.write_word_be(addr, 0xFFFF);
                            }
                            self.phase = PHASE_DONE;
                            self.do_bit = true;
                        }
                        // 00 group: top 2 address bits select EWDS(00), WRAL(01), ERAL(10), EWEN(11).
                        _ => match addr >> 4 {
                            3 => {
                                self.write_enabled = true;
                                self.phase = PHASE_DONE;
                                self.do_bit = true;
                            }
                            0 => {
                                self.write_enabled = false;
                                self.phase = PHASE_DONE;
                                self.do_bit = true;
                            }
                            2 => {
                                if self.write_enabled {
                                    self.data.fill(0xFF);
                                }
                                self.phase = PHASE_DONE;
                                self.do_bit = true;
                            }
                            _ => {
                                // WRAL: receive 16 data bits and fill all 64 words.
                                self.phase = PHASE_WRITE_DATA;
                                self.bits = 0;
                                self.bit_count = 0;
                            }
                        },
                    }
                }
            }
            PHASE_WRITE_DATA => {
                self.bits = (self.bits << 1) | u32::from(self.di);
                self.bit_count += 1;
                if self.bit_count == 16 {
                    let val = (self.bits & 0xFFFF) as u16;
                    if self.write_enabled {
                        if self.opcode == 1 {
                            self.write_word_be(self.addr, val);
                        } else {
                            for a in 0..64u8 {
                                self.write_word_be(a, val);
                            }
                        }
                    }
                    self.phase = PHASE_DONE;
                    self.do_bit = true;
                }
            }
            PHASE_READ => {
                if self.read_bit < 16 {
                    self.do_bit = ((self.read_word >> (15 - self.read_bit)) & 1) != 0;
                    self.read_bit += 1;
                } else if self.streaming {
                    self.addr = (self.addr + 1) & 0x3F;
                    self.read_word = self.read_word_be(self.addr);
                    self.do_bit = ((self.read_word >> 15) & 1) != 0;
                    self.read_bit = 1;
                } else {
                    self.do_bit = false;
                }
            }
            _ => {}
        }
    }
}

impl Stateful for Eeprom93c46 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"E946", 1, |io, _| {
            io.bytes(&mut self.data);
            self.cs.state(io);
            self.clk.state(io);
            self.di.state(io);
            self.do_bit.state(io);
            self.phase.state(io);
            self.bits.state(io);
            self.bit_count.state(io);
            self.opcode.state(io);
            self.addr.state(io);
            self.read_word.state(io);
            self.read_bit.state(io);
            self.write_enabled.state(io);
            self.streaming.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn send_bits(ee: &mut Eeprom93c46, val: u32, count: u32) {
        for i in (0..count).rev() {
            let bit = ((val >> i) & 1) != 0;
            ee.write_lines(true, false, bit);
            ee.write_lines(true, true, bit);
        }
    }

    fn read_word(ee: &mut Eeprom93c46, addr: u8) -> u16 {
        ee.write_lines(false, false, false);
        // Start=1, Op=10 (READ), 6-bit addr
        send_bits(ee, (0b110 << 6) | u32::from(addr & 0x3F), 9);
        assert!(!ee.do_read(), "dummy 0 bit precedes 16-bit read data");
        let mut word = 0u16;
        for _ in 0..16 {
            ee.write_lines(true, false, false);
            ee.write_lines(true, true, false);
            word = (word << 1) | u16::from(ee.do_read());
        }
        ee.write_lines(false, false, false);
        word
    }

    #[test]
    fn eeprom_93c46_write_enable_write_read_and_state_roundtrip() {
        let mut ee = Eeprom93c46::new(false);
        assert_eq!(read_word(&mut ee, 5), 0xFFFF);

        // EWEN: 1 00 11xxxx
        ee.write_lines(false, false, false);
        send_bits(&mut ee, 0b1_0011_0000, 9);
        ee.write_lines(false, false, false);

        // WRITE addr 5 = 0xA53C: 1 01 aaaaaa dddddddddddddddd
        send_bits(&mut ee, (0b101 << 6) | 5, 9);
        send_bits(&mut ee, 0xA53C, 16);
        ee.write_lines(false, false, false);

        assert_eq!(read_word(&mut ee, 5), 0xA53C);

        let mut save = StateIo::save();
        ee.state(&mut save);
        let bytes = save.into_bytes();
        let mut restored = Eeprom93c46::new(false);
        let mut load = StateIo::load(bytes);
        restored.state(&mut load);
        assert!(load.failed().is_none());
        assert_eq!(restored, ee);
        assert_eq!(read_word(&mut restored, 5), 0xA53C);
    }
}
