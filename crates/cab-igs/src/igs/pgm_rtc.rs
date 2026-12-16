//! EM Microelectronic-Marin V3021 32.768 kHz serial real-time clock.
//!
//! Derived from audited MAME `mame0289` (`src/devices/machine/v3021.cpp`,
//! `src/devices/machine/v3021.h`, BSD-3-Clause).
//!
//! Operates 100% deterministically (starts from a fixed BCD calendar baseline
//! `2000-01-01 12:00:00` and advances via emulated frame ticks, never reading
//! the host wall clock).

use forge_state::{StateIo, Stateful};

/// Deterministic V3021 serial RTC state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct V3021Rtc {
    cs: bool,
    io_bit: u8,
    addr: u8,
    data: u8,
    ram: [u8; 16],
    cnt: u8,
    mode: u8,
    // Binary calendar counters for deterministic ticking.
    sec: u8,
    min: u8,
    hour: u8,
    day: u8,
    month: u8,
    year: u8,
    wday: u8,
    /// Sub-second frame accumulator (ticks every 60 frames = ~1 second).
    frame_acc: u16,
}

impl Default for V3021Rtc {
    fn default() -> Self {
        Self::new()
    }
}

impl V3021Rtc {
    /// Creates a new V3021 RTC initialized deterministically to `2000-01-01 12:00:00` (Saturday).
    #[must_use]
    pub fn new() -> Self {
        let mut rtc = Self {
            cs: false,
            io_bit: 0,
            addr: 0,
            data: 0,
            ram: [0; 16],
            cnt: 0,
            mode: 0,
            sec: 0,
            min: 0,
            hour: 12,
            day: 1,
            month: 1,
            year: 0,
            wday: 6,
            frame_acc: 0,
        };
        rtc.copy_clock_to_ram();
        rtc
    }

    /// Resets serial shift state while preserving the current RTC calendar registers.
    pub fn reset(&mut self) {
        self.cs = false;
        self.io_bit = 0;
        self.addr = 0;
        self.data = 0;
        self.ram[0] = 0;
        self.ram[1] = 0;
        self.cnt = 0;
        self.mode = 0;
    }

    /// Advances the deterministic calendar clock by one emulated video frame (~1/59.19 s).
    pub fn tick_frame(&mut self) {
        self.frame_acc += 1;
        if self.frame_acc >= 59 {
            self.frame_acc = 0;
            self.advance_second();
        }
    }

    /// Parallel read (`0xC00007` on PGM): returns bit 0 of shift register and pulses CS.
    pub fn read(&mut self) -> u8 {
        let ret = self.data & 1;
        self.pulse_cs();
        ret
    }

    /// Parallel write (`0xC00007` on PGM): latches bit 0 into I/O pin and pulses CS.
    pub fn write(&mut self, value: u8) {
        self.io_bit = value & 1;
        self.pulse_cs();
    }

    fn pulse_cs(&mut self) {
        self.cs_w(true);
        self.cs_w(false);
    }

    fn cs_w(&mut self, state: bool) {
        if self.cs == state {
            return;
        }
        self.cs = state;
        if !self.cs {
            return;
        }
        if self.mode == 0 {
            self.addr = ((self.addr >> 1) | (self.io_bit << 3)) & 0x0F;
            self.cnt += 1;
            if self.cnt >= 4 {
                match self.addr {
                    0x0E => {
                        if (self.ram[0] & 0x10) == 0 {
                            self.copy_ram_to_clock();
                        }
                    }
                    0x0F => {
                        self.copy_clock_to_ram();
                    }
                    _ => {
                        self.data = self.ram[usize::from(self.addr & 0x0F)];
                        self.mode = 1;
                    }
                }
                self.cnt = 0;
            }
        } else {
            self.data = (self.data >> 1) | (self.io_bit << 7);
            self.cnt += 1;
            if self.cnt >= 8 {
                if self.addr != 1 && self.addr <= 9 {
                    self.ram[usize::from(self.addr & 0x0F)] = self.data;
                }
                self.mode = 0;
                self.cnt = 0;
            }
        }
    }

    fn copy_clock_to_ram(&mut self) {
        let sec = to_bcd(self.sec);
        let min = to_bcd(self.min);
        let hour = to_bcd(self.hour);
        let day = to_bcd(self.day);
        let month = to_bcd(self.month);
        let year = to_bcd(self.year);
        let wday = to_bcd(self.wday);
        let wnum = to_bcd((self.day % 7) + 1);

        let mut status = 0u8;
        if self.ram[2] != sec {
            status |= 1 << 0;
        }
        if self.ram[3] != min {
            status |= 1 << 1;
        }
        if self.ram[4] != hour {
            status |= 1 << 2;
        }
        if self.ram[5] != day {
            status |= 1 << 3;
        }
        if self.ram[6] != month {
            status |= 1 << 4;
        }
        if self.ram[7] != year {
            status |= 1 << 5;
        }
        if self.ram[8] != wday {
            status |= 1 << 6;
        }
        if self.ram[9] != wnum {
            status |= 1 << 7;
        }
        self.ram[1] = status;
        self.ram[2] = sec;
        self.ram[3] = min;
        self.ram[4] = hour;
        self.ram[5] = day;
        self.ram[6] = month;
        self.ram[7] = year;
        self.ram[8] = wday;
        self.ram[9] = wnum;
    }

    fn copy_ram_to_clock(&mut self) {
        self.ram[1] = 0;
        self.sec = from_bcd(self.ram[2]).min(59);
        self.min = from_bcd(self.ram[3]).min(59);
        self.hour = from_bcd(self.ram[4]).min(23);
        self.day = from_bcd(self.ram[5]).clamp(1, 31);
        self.month = from_bcd(self.ram[6]).clamp(1, 12);
        self.year = from_bcd(self.ram[7]).min(99);
        self.wday = from_bcd(self.ram[8]).clamp(1, 7);
    }

    fn advance_second(&mut self) {
        self.sec += 1;
        if self.sec < 60 {
            return;
        }
        self.sec = 0;
        self.min += 1;
        if self.min < 60 {
            return;
        }
        self.min = 0;
        self.hour += 1;
        if self.hour < 24 {
            return;
        }
        self.hour = 0;
        self.wday = (self.wday % 7) + 1;
        let dim = days_in_month(self.year, self.month);
        self.day += 1;
        if self.day <= dim {
            return;
        }
        self.day = 1;
        self.month += 1;
        if self.month <= 12 {
            return;
        }
        self.month = 1;
        self.year = (self.year + 1) % 100;
    }
}

#[inline]
const fn to_bcd(v: u8) -> u8 {
    let c = if v > 99 { 99 } else { v };
    ((c / 10) << 4) | (c % 10)
}

#[inline]
const fn from_bcd(b: u8) -> u8 {
    ((b >> 4) & 0x0F).saturating_mul(10).saturating_add(b & 0x0F)
}

const fn days_in_month(year: u8, month: u8) -> u8 {
    match month {
        2 => {
            if year.is_multiple_of(4) {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Stateful for V3021Rtc {
    /// Section `V302`, version 1.
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"V302", 1, |io, _| {
            self.cs.state(io);
            self.io_bit.state(io);
            self.addr.state(io);
            self.data.state(io);
            for b in &mut self.ram {
                b.state(io);
            }
            self.cnt.state(io);
            self.mode.state(io);
            self.sec.state(io);
            self.min.state(io);
            self.hour.state(io);
            self.day.state(io);
            self.month.state(io);
            self.year.state(io);
            self.wday.state(io);
            self.frame_acc.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn send_cmd_4(rtc: &mut V3021Rtc, addr: u8) {
        for bit in 0..4 {
            rtc.write((addr >> bit) & 1);
        }
    }

    fn read_byte_8(rtc: &mut V3021Rtc) -> u8 {
        let mut out = 0u8;
        for bit in 0..8 {
            out |= (rtc.read() & 1) << bit;
        }
        out
    }

    #[test]
    fn serial_command_and_calendar_read_work() {
        let mut rtc = V3021Rtc::new();
        // Command 0xF copies clock to RAM, then read reg 4 (hours = BCD 0x12).
        send_cmd_4(&mut rtc, 0x0F);
        send_cmd_4(&mut rtc, 0x04);
        assert_eq!(read_byte_8(&mut rtc), 0x12);

        // Advance 60 frames (~1 second), re-latch, and read reg 2 (seconds = BCD 0x01).
        for _ in 0..60 {
            rtc.tick_frame();
        }
        send_cmd_4(&mut rtc, 0x0F);
        send_cmd_4(&mut rtc, 0x02);
        assert_eq!(read_byte_8(&mut rtc), 0x01);
    }
}
