//! Midway serial security PIC16C57 subsystem (`midwunit` and `midxunit`).
//!
//! Hardware reference: audited MAME `mame0289` (`src/mame/williams/midwayic.cpp`,
//! `src/mame/williams/midwayic.h`, `src/mame/williams/midxunit.cpp`, all `BSD-3-Clause`).
//!
//! Supports two authentic modes:
//! 1. **Emulated PIC16C57 (`PicMode::Emulated`)**: runs the actual 12-bit PIC16C57 firmware ROM
//!    on `forge-pic16c5x` (`Variant::Pic16c57`), wired to Port A (4-bit command in), Port B
//!    (8-bit data out), and Port C (clock in and status out, with board-specific bit positions
//!    for Wolf-Unit vs X-Unit).
//! 2. **Serial-shift security (`PicMode::SerialSim`)**: deterministic BCD serial-number encoder
//!    and byte shifter matching `midway_serial_pic_device` for Wolf-Unit sets without a dumped
//!    PIC16C57 ROM (using development prefix `528` and deterministic seed bytes).

use forge_pic16c5x::{Bus as PicBus, Cpu as PicCpu, Variant as PicVariant};
use forge_state::{StateIo, Stateful};

/// Wiring layout of the PIC16C57 Port C clock/status lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PicWiring {
    /// Wolf-Unit (`midway_serial_pic_emu_device`): Port C bit 7 = clock in, bit 6 = status out.
    WolfUnit,
    /// X-Unit (`midxunit.cpp`): Port C bit 0 = inverted clock in (`clk ^ 1`), bit 1 = status out.
    XUnit,
}

/// Bus adapter connecting a `forge-pic16c5x` PIC16C57 core to the host security latches.
struct MidwayPicBus<'a> {
    rom: &'a [u16; 2048],
    wiring: PicWiring,
    command: u8,
    clk: u8,
    data_out: &'a mut u8,
    status_out: &'a mut u8,
}

impl PicBus for MidwayPicBus<'_> {
    #[inline(always)]
    fn read_rom(&mut self, addr: u16) -> u16 {
        self.rom[usize::from(addr & 0x07FF)]
    }

    #[inline(always)]
    fn read_port_a(&mut self) -> u8 {
        self.command & 0x0F
    }

    #[inline(always)]
    fn write_port_b(&mut self, value: u8) {
        *self.data_out = value;
    }

    #[inline(always)]
    fn read_port_c(&mut self) -> u8 {
        match self.wiring {
            PicWiring::WolfUnit => (self.clk & 1) << 7,
            PicWiring::XUnit => (self.clk & 1) ^ 1,
        }
    }

    #[inline(always)]
    fn write_port_c(&mut self, value: u8) {
        *self.status_out = match self.wiring {
            PicWiring::WolfUnit => (value >> 6) & 1,
            PicWiring::XUnit => (value >> 1) & 1,
        };
    }
}

/// Midway serial security PIC16C57 device (emulated MCU or deterministic serial shift).
#[derive(Clone, Debug)]
pub struct MidwaySerialPic {
    /// Whether authentic PIC16C57 ROM execution is active.
    emulated: bool,
    /// Board-specific Port C wiring for emulated mode.
    wiring: PicWiring,
    /// Decoded 2048 x 12-bit PIC16C57 program ROM (only populated in emulated mode).
    rom: [u16; 2048],
    /// PIC16C57 MCU core (used in emulated mode).
    pic: PicCpu,
    /// 4-bit command nibble latched by the host.
    command: u8,
    /// Current clock line level driven by the host (`0` or `1`).
    clk: u8,
    /// 8-bit data output latched from PIC Port B (or serial shifter).
    data_out: u8,
    /// 1-bit status flag driven by PIC Port C (or serial shifter).
    status_out: u8,
    /// Deterministic 16-byte encoded serial packet (used in serial-shift mode).
    serial_data: [u8; 16],
    /// Current read index into `serial_data`.
    serial_idx: u8,
    /// Serial number upper 3-digit prefix (e.g. `528` for Wolf-Unit development/all-game PIC).
    upper: u32,
    /// Release year encoded into the serial packet.
    year: u32,
}

impl MidwaySerialPic {
    /// Creates an emulated PIC16C57 security chip from raw little-endian 16-bit PIC ROM bytes.
    ///
    /// In MAME, PIC16C57 ROM regions are stored as 2048 little-endian 16-bit words (`0x1000`
    /// bytes, or `0x2000` bytes with the low 12 bits per 16-bit word).
    #[must_use]
    pub fn new_emulated(rom_bytes: &[u8], wiring: PicWiring) -> Self {
        let mut rom = [0u16; 2048];
        for (dst, &[lo, hi]) in rom.iter_mut().zip(rom_bytes.as_chunks::<2>().0) {
            *dst = u16::from_le_bytes([lo, hi]) & 0x0FFF;
        }
        let mut dev = Self {
            emulated: true,
            wiring,
            rom,
            pic: PicCpu::new(PicVariant::Pic16c57),
            command: 0,
            clk: 0,
            data_out: 0,
            status_out: 0,
            serial_data: [0; 16],
            serial_idx: 0,
            upper: 528,
            year: 1995,
        };
        dev.reset();
        dev
    }

    /// Creates a deterministic serial-shift security device (`midway_serial_pic_device`) for
    /// Wolf-Unit sets without a dumped PIC16C57 ROM.
    #[must_use]
    pub fn new_serial_sim(upper: u32, year: u32) -> Self {
        let mut dev = Self {
            emulated: false,
            wiring: PicWiring::WolfUnit,
            rom: [0; 2048],
            pic: PicCpu::new(PicVariant::Pic16c57),
            command: 0,
            clk: 0,
            data_out: 0,
            status_out: 0,
            serial_data: [0; 16],
            serial_idx: 0,
            upper,
            year,
        };
        dev.generate_serial_data();
        dev
    }

    /// Returns `true` if authentic `forge-pic16c5x` ROM execution is enabled.
    #[inline]
    #[must_use]
    pub const fn is_emulated(&self) -> bool {
        self.emulated
    }

    /// Resets the PIC16C57 or serial shifter to power-on state.
    pub fn reset(&mut self) {
        self.command = 0;
        self.clk = 0;
        self.data_out = 0;
        self.status_out = 0;
        self.serial_idx = 0;
        if self.emulated {
            self.pic.power_on_reset();
        } else {
            self.generate_serial_data();
        }
    }

    /// Handles the Wolf-Unit active-high/low PIC reset control line (`midwayic.cpp`).
    pub fn reset_line_w(&mut self, state: bool) {
        if self.emulated {
            if !state {
                self.pic.reset();
            }
        } else if state {
            self.serial_idx = 0;
            self.status_out = 0;
            self.data_out = 0;
        }
    }

    /// Reads the 1-bit security status line.
    #[inline]
    #[must_use]
    pub const fn status_r(&self) -> u8 {
        self.status_out
    }

    /// Reads the 8-bit security data register (side-effect sets status = 1 in sim mode).
    #[inline]
    pub fn read(&mut self) -> u8 {
        if !self.emulated {
            self.status_out = 1;
        }
        self.data_out
    }

    /// Wolf-Unit combined command + clock write (`data[3:0]` = command, `data[4]` = clock).
    pub fn write(&mut self, data: u8) {
        if self.emulated {
            self.command = data & 0x0F;
            self.clk = (data >> 4) & 1;
            // Advance the PIC enough instruction cycles to sample the new command/clock edge.
            self.step_cycles(64);
        } else {
            self.status_out = (data >> 4) & 1;
            if self.status_out == 0 {
                if (data & 0x0F) != 0 {
                    self.data_out = data & 0x0F;
                } else {
                    self.data_out = self.serial_data[usize::from(self.serial_idx) & 0x0F];
                    self.serial_idx = self.serial_idx.wrapping_add(1);
                }
            }
        }
    }

    /// X-Unit split command write (`data[3:0]` = command).
    pub fn write_command(&mut self, data: u8) {
        self.command = data & 0x0F;
        if self.emulated {
            self.step_cycles(32);
        }
    }

    /// X-Unit split clock write (`bit 1` of `data` = clock).
    pub fn write_clock(&mut self, data: u8) {
        self.clk = (data >> 1) & 1;
        if self.emulated {
            self.step_cycles(64);
        }
    }

    /// Advances the emulated PIC16C57 by `cycles` instruction cycles (`Fosc / 4`).
    pub fn step_cycles(&mut self, cycles: u64) {
        if !self.emulated || cycles == 0 {
            return;
        }
        let target = self.pic.cycles().saturating_add(cycles);
        let mut bus = MidwayPicBus {
            rom: &self.rom,
            wiring: self.wiring,
            command: self.command,
            clk: self.clk,
            data_out: &mut self.data_out,
            status_out: &mut self.status_out,
        };
        self.pic.run(&mut bus, target);
    }

    /// Generates the 16-byte Midway BCD-encoded serial number packet (`midwayic.cpp`).
    ///
    /// Uses fixed deterministic seed bytes (`0x5A`, `0xA5`) in place of `rand()` so execution
    /// and savestates remain 100% deterministic.
    fn generate_serial_data(&mut self) {
        const DEFAULT_LOW_DIGIT: u32 = 6;
        const MONTH: u32 = 12;
        const DAY: u32 = 11;

        let serial_number = 123_450u32
            .wrapping_add(self.upper.wrapping_mul(1_000_000))
            .wrapping_add(DEFAULT_LOW_DIGIT);

        let mut d = [0u32; 9];
        let mut n = serial_number;
        for i in (0..9).rev() {
            d[i] = n % 10;
            n /= 10;
        }

        // Deterministic seed bytes (arbitrary non-zero 8-bit values accepted by all games).
        let seed12: u32 = 0x5A;
        let seed13: u32 = 0xA5;
        self.serial_data[12] = seed12 as u8;
        self.serial_data[13] = seed13 as u8;
        self.serial_data[14] = 0;
        self.serial_data[15] = 0;

        let y = self.year.saturating_sub(1980);
        let date = 0x174u32.wrapping_mul(y).wrapping_add(0x1F * (MONTH - 1)).wrapping_add(DAY);
        self.serial_data[10] = (date >> 8) as u8;
        self.serial_data[11] = date as u8;

        let t1 =
            (d[4] + d[7] * 10 + d[1] * 100 + 5 * seed13).wrapping_mul(0x1BCD).wrapping_add(0x1F3F0);
        self.serial_data[7] = t1 as u8;
        self.serial_data[8] = (t1 >> 8) as u8;
        self.serial_data[9] = (t1 >> 16) as u8;

        let t2 = (d[6] + d[8] * 10 + d[0] * 100 + d[2] * 10_000 + 2 * seed13 + seed12)
            .wrapping_mul(0x107F)
            .wrapping_add(0x71_E259);
        self.serial_data[3] = t2 as u8;
        self.serial_data[4] = (t2 >> 8) as u8;
        self.serial_data[5] = (t2 >> 16) as u8;
        self.serial_data[6] = (t2 >> 24) as u8;

        let t3 = (d[5] * 10 + d[3] * 100 + seed12).wrapping_mul(0x0245).wrapping_add(0x3D74);
        self.serial_data[0] = t3 as u8;
        self.serial_data[1] = (t3 >> 8) as u8;
        self.serial_data[2] = (t3 >> 16) as u8;
    }
}

impl Stateful for MidwaySerialPic {
    /// Section `MPIC`, version 1.
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MPIC", 1, |io, _| {
            self.emulated.state(io);
            self.command.state(io);
            self.clk.state(io);
            self.data_out.state(io);
            self.status_out.state(io);
            self.serial_data.state(io);
            self.serial_idx.state(io);
            self.pic.state(io);
        });
    }
}
