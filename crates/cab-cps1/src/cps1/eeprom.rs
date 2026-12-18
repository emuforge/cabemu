//! 93C46 Microwire serial EEPROM (8-bit and 16-bit organizations) and M48T35
//! battery-backed NVRAM/timekeeper for CPS-1 QSound, Pang! 3, and Ganbare boards.
//!
//! Protocol follows the Microchip *93AA46A/B/C, 93LC46A/B/C, 93C46A/B/C*
//! datasheet (DS20001749) and STMicroelectronics *M48T35* datasheet.

use forge_state::{StateIo, Stateful};

const PHASE_IDLE: u8 = 0;
const PHASE_CMD: u8 = 1;
const PHASE_DATA: u8 = 2;
const PHASE_READ: u8 = 3;
const PHASE_DONE: u8 = 4;

/// 128-byte 93C46 Microwire serial EEPROM supporting both `x8` (QSound) and `x16` (Pang! 3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Eeprom93c46 {
    /// True for 64x16-bit organization (6-bit address, 16-bit data), false for 128x8-bit (7-bit address).
    pub is_16bit: bool,
    /// Persistent 128-byte storage (big-endian word order in 16-bit mode).
    pub data: [u8; 128],
    cs: bool,
    clk: bool,
    phase: u8,
    bits: u16,
    count: u8,
    opcode: u8,
    address: u8,
    read_bit: u8,
    out: bool,
    writable: bool,
    /// Time (in the board's clock) until which a programming cycle keeps the chip busy.
    busy_until: u64,
    /// Duration of a WRITE and an ERASE in the board's clock; 0 completes them at once.
    write_time: u64,
    erase_time: u64,
    /// Duration of an ERAL or WRAL.
    all_time: u64,
}

impl Eeprom93c46 {
    /// Creates an erased (`0xFF`) 93C46 EEPROM in `x8` (`is_16bit = false`) or `x16` mode.
    #[must_use]
    pub const fn new(is_16bit: bool) -> Self {
        Self {
            is_16bit,
            data: [0xFF; 128],
            cs: false,
            clk: false,
            phase: PHASE_IDLE,
            bits: 0,
            count: 0,
            opcode: 0,
            address: 0,
            read_bit: 0,
            out: true,
            writable: false,
            busy_until: 0,
            write_time: 0,
            erase_time: 0,
            all_time: 0,
        }
    }

    /// Sets how long programming cycles keep the chip busy, in the clock the board passes to
    /// [`Self::wire_at`] and [`Self::output_at`]: while busy, `DO` reads low with `CS` high
    /// and a start bit is ignored (93C46 data sheet READY/BUSY status).
    pub fn set_timing(&mut self, write: u64, erase: u64, all: u64) {
        self.write_time = write;
        self.erase_time = erase;
        self.all_time = all;
    }

    /// Resets serial bus pins and command state while preserving EEPROM contents.
    pub fn reset_bus(&mut self) {
        self.cs = false;
        self.clk = false;
        self.phase = PHASE_IDLE;
        self.bits = 0;
        self.count = 0;
        self.opcode = 0;
        self.address = 0;
        self.read_bit = 0;
        self.out = true;
        self.writable = false;
    }

    /// Updates the Microwire `CS`, `CLK`, and `DI` pins.
    pub fn wire(&mut self, cs: bool, clk: bool, di: bool) {
        self.wire_at(cs, clk, di, 0);
    }

    /// [`Self::wire`] at time `now` in the clock of [`Self::set_timing`].
    pub fn wire_at(&mut self, cs: bool, clk: bool, di: bool, now: u64) {
        let rise = clk && !self.clk;
        self.clk = clk;
        if !cs {
            self.cs = false;
            self.phase = PHASE_IDLE;
            self.out = true;
            return;
        }
        self.cs = true;
        if rise {
            self.clock(di, now);
        }
    }

    /// Returns the `DO` pin state (`true` = high / ready, `false` = low).
    #[inline]
    #[must_use]
    pub const fn output(&self) -> bool {
        self.out
    }

    /// The `DO` pin at time `now`: low while a programming cycle runs and `CS` is high.
    #[inline]
    #[must_use]
    pub const fn output_at(&self, now: u64) -> bool {
        if now < self.busy_until && self.cs && self.phase == PHASE_IDLE { false } else { self.out }
    }

    /// Loads saved EEPROM bytes.
    pub fn load(&mut self, src: &[u8]) {
        let n = src.len().min(self.data.len());
        self.data[..n].copy_from_slice(&src[..n]);
    }

    fn cmd_bits(&self) -> u8 {
        if self.is_16bit { 8 } else { 9 }
    }

    fn data_bits(&self) -> u8 {
        if self.is_16bit { 16 } else { 8 }
    }

    fn read_cell(&self, addr: u8) -> u16 {
        if self.is_16bit {
            let i = usize::from(addr & 0x3F) * 2;
            u16::from_be_bytes([self.data[i], self.data[i + 1]])
        } else {
            u16::from(self.data[usize::from(addr & 0x7F)])
        }
    }

    fn write_cell(&mut self, addr: u8, val: u16) {
        if self.is_16bit {
            let i = usize::from(addr & 0x3F) * 2;
            let [hi, lo] = val.to_be_bytes();
            self.data[i] = hi;
            self.data[i + 1] = lo;
        } else {
            self.data[usize::from(addr & 0x7F)] = val as u8;
        }
    }

    fn clock(&mut self, di: bool, now: u64) {
        match self.phase {
            PHASE_IDLE => {
                if di && now >= self.busy_until {
                    self.phase = PHASE_CMD;
                    self.bits = 0;
                    self.count = 0;
                }
            }
            PHASE_CMD => {
                self.bits = (self.bits << 1) | u16::from(di);
                self.count += 1;
                if self.count == self.cmd_bits() {
                    self.dispatch_command(now);
                }
            }
            PHASE_DATA => {
                self.bits = (self.bits << 1) | u16::from(di);
                self.count += 1;
                if self.count == self.data_bits() {
                    if self.writable {
                        if self.opcode == 1 {
                            self.write_cell(self.address, self.bits);
                            self.busy_until = now + self.write_time;
                        } else {
                            if self.is_16bit {
                                let [hi, lo] = self.bits.to_be_bytes();
                                for chunk in self.data.as_chunks_mut::<2>().0 {
                                    chunk[0] = hi;
                                    chunk[1] = lo;
                                }
                            } else {
                                self.data.fill(self.bits as u8);
                            }
                            self.busy_until = now + self.all_time;
                        }
                    }
                    self.phase = PHASE_DONE;
                    self.out = true;
                }
            }
            PHASE_READ => {
                let word = self.read_cell(self.address);
                let top = self.data_bits() - 1;
                self.out = ((word >> (top - self.read_bit)) & 1) != 0;
                self.read_bit += 1;
                if self.read_bit == self.data_bits() {
                    self.read_bit = 0;
                    let mask = if self.is_16bit { 0x3F } else { 0x7F };
                    self.address = self.address.wrapping_add(1) & mask;
                }
            }
            _ => {}
        }
    }

    fn dispatch_command(&mut self, now: u64) {
        let addr_bits = if self.is_16bit { 6 } else { 7 };
        let opcode = ((self.bits >> addr_bits) & 3) as u8;
        let addr_mask = (1u16 << addr_bits) - 1;
        self.address = (self.bits & addr_mask) as u8;
        match opcode {
            2 => {
                // READ: dummy 0 on DO, then MSB-first data bits.
                self.phase = PHASE_READ;
                self.read_bit = 0;
                self.out = false;
            }
            1 => {
                // WRITE
                self.opcode = 1;
                self.phase = PHASE_DATA;
                self.bits = 0;
                self.count = 0;
            }
            3 => {
                // ERASE
                if self.writable {
                    self.write_cell(self.address, 0xFFFF);
                    self.busy_until = now + self.erase_time;
                }
                self.phase = PHASE_DONE;
                self.out = true;
            }
            _ => {
                let sub = self.address >> (addr_bits - 2);
                match sub {
                    3 => {
                        self.writable = true;
                        self.phase = PHASE_DONE;
                    }
                    0 => {
                        self.writable = false;
                        self.phase = PHASE_DONE;
                    }
                    2 => {
                        if self.writable {
                            self.data.fill(0xFF);
                            self.busy_until = now + self.all_time;
                        }
                        self.phase = PHASE_DONE;
                        self.out = true;
                    }
                    _ => {
                        // WRAL
                        self.opcode = 0;
                        self.phase = PHASE_DATA;
                        self.bits = 0;
                        self.count = 0;
                    }
                }
            }
        }
    }
}

impl Stateful for Eeprom93c46 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"E93C", 2, |io, v| {
            self.is_16bit.state(io);
            io.bytes(&mut self.data);
            self.cs.state(io);
            self.clk.state(io);
            self.phase.state(io);
            self.bits.state(io);
            self.count.state(io);
            self.opcode.state(io);
            self.address.state(io);
            self.read_bit.state(io);
            self.out.state(io);
            self.writable.state(io);
            if v >= 2 {
                self.busy_until.state(io);
            } else if io.loading() {
                self.busy_until = 0;
            }
        });
    }
}

/// Deterministic 32 KiB M48T35 battery-backed RAM/timekeeper used by `ganbare`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct M48t35 {
    /// 32 KiB RAM (`0x0000..=0x7FF7` general NVRAM, `0x7FF8..=0x7FFF` RTC registers).
    pub ram: Vec<u8>,
    frame_ticks: u64,
}

impl Default for M48t35 {
    fn default() -> Self {
        Self::new()
    }
}

impl M48t35 {
    /// Storage size in bytes (32 KiB).
    pub const SIZE: usize = 0x8000;

    /// Creates a zero-initialized M48T35 with deterministic RTC epoch (`2000-01-01 00:00:00`).
    #[must_use]
    pub fn new() -> Self {
        let mut ram = vec![0u8; Self::SIZE];
        ram[0x7FFB] = 0x01; // day of week
        ram[0x7FFC] = 0x01; // date
        ram[0x7FFD] = 0x01; // month
        ram[0x7FFE] = 0x00; // year 2000
        Self { ram, frame_ticks: 0 }
    }

    /// Advances the deterministic RTC by one video frame (`~1/60 s`).
    pub fn tick_frame(&mut self) {
        self.frame_ticks = self.frame_ticks.wrapping_add(1);
        if self.frame_ticks.is_multiple_of(60) && (self.ram[0x7FF8] & 0xC0) == 0 {
            let secs = (self.frame_ticks / 60) % 60;
            let mins = (self.frame_ticks / 3600) % 60;
            let hrs = (self.frame_ticks / 216_000) % 24;
            self.ram[0x7FF9] = to_bcd(secs as u8);
            self.ram[0x7FFA] = to_bcd(mins as u8);
            self.ram[0x7FFB] = to_bcd(hrs as u8);
        }
    }

    /// Reads one byte from `0x0000..=0x7FFF`.
    #[inline]
    #[must_use]
    pub fn read(&self, offset: usize) -> u8 {
        self.ram[offset & 0x7FFF]
    }

    /// Writes one byte to `0x0000..=0x7FFF`.
    #[inline]
    pub fn write(&mut self, offset: usize, val: u8) {
        self.ram[offset & 0x7FFF] = val;
    }

    /// Loads saved NVRAM bytes.
    pub fn load(&mut self, src: &[u8]) {
        let n = src.len().min(self.ram.len());
        self.ram[..n].copy_from_slice(&src[..n]);
    }
}

#[inline]
const fn to_bcd(v: u8) -> u8 {
    ((v / 10) << 4) | (v % 10)
}

impl Stateful for M48t35 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"M48T", 1, |io, _| {
            io.bytes(&mut self.ram);
            self.frame_ticks.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn send_bits(ee: &mut Eeprom93c46, bits: u32, n: u8) {
        for i in (0..n).rev() {
            let di = ((bits >> i) & 1) != 0;
            ee.wire(true, false, di);
            ee.wire(true, true, di);
        }
    }

    fn read_bits(ee: &mut Eeprom93c46, n: u8) -> u16 {
        let mut out = 0u16;
        for _ in 0..n {
            ee.wire(true, false, false);
            ee.wire(true, true, false);
            out = (out << 1) | u16::from(ee.output());
        }
        out
    }

    #[test]
    fn eeprom_93c46_supports_x8_and_x16_write_and_read_roundtrip() {
        // x8 mode (QSound): 1 start + 2 op + 7 addr = 10 bits, 8 data bits.
        let mut ee8 = Eeprom93c46::new(false);
        // EWEN: start=1, op=00, addr=1100000
        send_bits(&mut ee8, 0b10_0110_0000, 10);
        ee8.wire(false, false, false);
        // WRITE addr 0x15 = 0xA7: start=1, op=01, addr=0010101 + 0xA7
        send_bits(&mut ee8, (0b10_1001_0101 << 8) | 0xA7, 18);
        ee8.wire(false, false, false);
        // READ addr 0x15: start=1, op=10, addr=0010101
        send_bits(&mut ee8, 0b11_0001_0101, 10);
        assert!(!ee8.output(), "dummy zero bit must precede read data");
        assert_eq!(read_bits(&mut ee8, 8), 0xA7);
        ee8.wire(false, false, false);

        // x16 mode (Pang! 3): 1 start + 2 op + 6 addr = 9 bits, 16 data bits.
        let mut ee16 = Eeprom93c46::new(true);
        send_bits(&mut ee16, 0b1_0011_0000, 9);
        ee16.wire(false, false, false);
        send_bits(&mut ee16, (0b1_0100_0111 << 16) | 0xBEEF, 25);
        ee16.wire(false, false, false);
        send_bits(&mut ee16, 0b1_1000_0111, 9);
        assert!(!ee16.output());
        assert_eq!(read_bits(&mut ee16, 16), 0xBEEF);
    }

    fn send_bits_at(ee: &mut Eeprom93c46, bits: u32, n: u8, now: u64) {
        for i in (0..n).rev() {
            let di = ((bits >> i) & 1) != 0;
            ee.wire_at(true, false, di, now);
            ee.wire_at(true, true, di, now);
        }
    }

    #[test]
    fn eeprom_93c46_write_is_busy_for_its_programming_time() {
        let mut ee = Eeprom93c46::new(true);
        ee.set_timing(100, 50, 400);
        send_bits_at(&mut ee, 0b1_0011_0000, 9, 0);
        ee.wire_at(false, false, false, 0);
        send_bits_at(&mut ee, (0b1_0100_0111 << 16) | 0xBEEF, 25, 10);
        ee.wire_at(false, false, false, 10);

        // CS high after the WRITE shows BUSY until 10 + 100, and an ERASE sent then is ignored.
        ee.wire_at(true, false, true, 20);
        assert!(!ee.output_at(20));
        send_bits_at(&mut ee, 0b1_1100_0111, 9, 20);
        ee.wire_at(false, false, false, 20);
        assert_eq!(ee.data[14..16], [0xBE, 0xEF]);
        ee.wire_at(true, false, false, 110);
        assert!(ee.output_at(110));
    }

    #[test]
    fn eeprom_93c46_state_layout() {
        let mut ee = Eeprom93c46::new(true);
        let mut probe = StateIo::probe();
        ee.state(&mut probe);
        assert_eq!(probe.shape(), "E93Cv2{1,128,1,1,1,2,1,1,1,1,1,1,8,}");
    }
}
