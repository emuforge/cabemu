//! 93C46 16-bit Microwire serial EEPROM (64 x 16-bit words = 128 bytes).
//!
//! Used on Toaplan TP-026 (`fixeight`) to store regional license and game
//! settings, wired directly to the NEC V25 sound MCU's Port 0 lines.
//! Protocol matches the Microchip 93C46 x16 organization specification
//! (1 start bit, 2 opcode bits, 6 address bits, 16-bit data words).

use forge_state::{StateIo, Stateful};

const PHASE_IDLE: u8 = 0;
const PHASE_CMD: u8 = 1;
const PHASE_DATA_IN: u8 = 2;
const PHASE_READ_OUT: u8 = 3;
const PHASE_DONE: u8 = 4;

/// 93C46 serial EEPROM organized as 64 big-endian 16-bit words (128 bytes).
#[derive(Clone, Debug)]
pub struct Eeprom93c46x16 {
    /// Raw 128-byte backing store (big-endian 16-bit words matching MAME `ROM_REGION16_BE`).
    data: [u8; 128],
    cs: bool,
    clk: bool,
    phase: u8,
    shift: u16,
    count: u8,
    opcode: u8,
    addr: u8,
    read_word: u16,
    read_bit: u8,
    out: bool,
    writable: bool,
}

impl Default for Eeprom93c46x16 {
    fn default() -> Self {
        Self::new()
    }
}

impl Eeprom93c46x16 {
    /// Creates an erased 93C46 x16 EEPROM (`0xFF` filled).
    #[must_use]
    pub fn new() -> Self {
        Self {
            data: [0xFF; 128],
            cs: false,
            clk: false,
            phase: PHASE_IDLE,
            shift: 0,
            count: 0,
            opcode: 0,
            addr: 0,
            read_word: 0,
            read_bit: 0,
            out: true,
            writable: false,
        }
    }

    /// Loads initial or persisted EEPROM bytes (up to 128 bytes).
    pub fn load(&mut self, bytes: &[u8]) {
        let len = bytes.len().min(self.data.len());
        self.data[..len].copy_from_slice(&bytes[..len]);
    }

    /// Returns the raw 128-byte backing store for NVRAM persistence.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Returns the current state of the DO (data out / ready) pin.
    #[must_use]
    pub const fn output(&self) -> bool {
        self.out
    }

    /// Updates CS, CLK, and DI pins. Rising edges of CLK while CS is high clock the state machine.
    pub fn wire(&mut self, cs: bool, clk: bool, di: bool) {
        let rising = clk && !self.clk;
        self.clk = clk;
        if !cs {
            self.cs = false;
            self.phase = PHASE_IDLE;
            self.out = true;
            return;
        }
        self.cs = true;
        if rising {
            self.clock_bit(di);
        }
    }

    fn read_word_at(&self, word_addr: u8) -> u16 {
        let idx = usize::from(word_addr & 0x3F) * 2;
        u16::from_be_bytes([self.data[idx], self.data[idx + 1]])
    }

    fn write_word_at(&mut self, word_addr: u8, word: u16) {
        let idx = usize::from(word_addr & 0x3F) * 2;
        let [hi, lo] = word.to_be_bytes();
        self.data[idx] = hi;
        self.data[idx + 1] = lo;
    }

    fn clock_bit(&mut self, di: bool) {
        match self.phase {
            PHASE_IDLE => {
                if di {
                    self.phase = PHASE_CMD;
                    self.shift = 0;
                    self.count = 0;
                }
            }
            PHASE_CMD => {
                self.shift = (self.shift << 1) | u16::from(di);
                self.count += 1;
                if self.count == 8 {
                    // 2 opcode bits + 6 address bits
                    self.opcode = ((self.shift >> 6) & 0x03) as u8;
                    self.addr = (self.shift & 0x3F) as u8;
                    match self.opcode {
                        0b00 => match (self.addr >> 4) & 0x03 {
                            0b00 => {
                                // EWDS
                                self.writable = false;
                                self.phase = PHASE_DONE;
                                self.out = true;
                            }
                            0b01 => {
                                // WRAL
                                self.phase = PHASE_DATA_IN;
                                self.shift = 0;
                                self.count = 0;
                            }
                            0b10 => {
                                // ERAL
                                if self.writable {
                                    self.data.fill(0xFF);
                                }
                                self.phase = PHASE_DONE;
                                self.out = true;
                            }
                            _ => {
                                // EWEN
                                self.writable = true;
                                self.phase = PHASE_DONE;
                                self.out = true;
                            }
                        },
                        0b01 => {
                            // WRITE
                            self.phase = PHASE_DATA_IN;
                            self.shift = 0;
                            self.count = 0;
                        }
                        0b10 => {
                            // READ: dummy 0 on DO immediately after address bit 0
                            self.read_word = self.read_word_at(self.addr);
                            self.read_bit = 0;
                            self.out = false;
                            self.phase = PHASE_READ_OUT;
                        }
                        _ => {
                            // ERASE
                            if self.writable {
                                self.write_word_at(self.addr, 0xFFFF);
                            }
                            self.phase = PHASE_DONE;
                            self.out = true;
                        }
                    }
                }
            }
            PHASE_DATA_IN => {
                self.shift = (self.shift << 1) | u16::from(di);
                self.count += 1;
                if self.count == 16 {
                    if self.writable {
                        if self.opcode == 0b01 {
                            self.write_word_at(self.addr, self.shift);
                        } else {
                            for a in 0..64u8 {
                                self.write_word_at(a, self.shift);
                            }
                        }
                    }
                    self.phase = PHASE_DONE;
                    self.out = true;
                }
            }
            PHASE_READ_OUT => {
                let bit_idx = 15 - self.read_bit;
                self.out = ((self.read_word >> bit_idx) & 1) != 0;
                self.read_bit += 1;
                if self.read_bit >= 16 {
                    self.addr = (self.addr + 1) & 0x3F;
                    self.read_word = self.read_word_at(self.addr);
                    self.read_bit = 0;
                }
            }
            _ => {
                self.out = true;
            }
        }
    }
}

impl Stateful for Eeprom93c46x16 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"E946", 1, |io, _| {
            io.bytes(&mut self.data);
            self.cs.state(io);
            self.clk.state(io);
            self.phase.state(io);
            self.shift.state(io);
            self.count.state(io);
            self.opcode.state(io);
            self.addr.state(io);
            self.read_word.state(io);
            self.read_bit.state(io);
            self.out.state(io);
            self.writable.state(io);
        });
    }
}
