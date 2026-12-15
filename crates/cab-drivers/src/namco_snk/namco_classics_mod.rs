//! Namco Classic 6809 / Z80 / 8080 board drivers (Mappy, Rally-X, Gaplus,
//! Pac-Land, Sky Kid, Baraduke, and Warp & Warp) plus shared Namco 56XX / 58XX / 59XX
//! custom I/O chip emulation and resistor-weighted PROM color helpers.

#[path = "baraduke.rs"]
pub mod baraduke;
#[path = "baraduke_roms.rs"]
pub mod baraduke_roms;
#[path = "gaplus.rs"]
pub mod gaplus;
#[path = "gaplus_roms.rs"]
pub mod gaplus_roms;
#[path = "mappy.rs"]
pub mod mappy;
#[path = "mappy_roms.rs"]
pub mod mappy_roms;
#[path = "pacland.rs"]
pub mod pacland;
#[path = "pacland_roms.rs"]
pub mod pacland_roms;
#[path = "rallyx.rs"]
pub mod rallyx;
#[path = "rallyx_roms.rs"]
pub mod rallyx_roms;
#[path = "skykid.rs"]
pub mod skykid;
#[path = "skykid_roms.rs"]
pub mod skykid_roms;
#[path = "warpwarp.rs"]
pub mod warpwarp;
#[path = "warpwarp_roms.rs"]
pub mod warpwarp_roms;

use cab_rom::RomSetDesc;
use forge_state::{StateIo, Stateful};

use crate::registry::DriverFactory;

/// All Namco Classic board driver factories.
static NAMCO_CLASSIC_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: mappy::DRIVER_ID,
        family_name: "Namco Mappy / Super Pac-Man / Druaga / Dig Dug II / Phozon",
        create: mappy::create_driver,
    },
    DriverFactory {
        driver_id: rallyx::DRIVER_ID,
        family_name: "Namco Rally-X / New Rally-X / Jungler / Loco-Motion",
        create: rallyx::create_driver,
    },
    DriverFactory {
        driver_id: gaplus::DRIVER_ID,
        family_name: "Namco Gaplus / Galaga 3",
        create: gaplus::create_driver,
    },
    DriverFactory {
        driver_id: pacland::DRIVER_ID,
        family_name: "Namco Pac-Land",
        create: pacland::create_driver,
    },
    DriverFactory {
        driver_id: skykid::DRIVER_ID,
        family_name: "Namco Sky Kid / Dragon Buster",
        create: skykid::create_driver,
    },
    DriverFactory {
        driver_id: baraduke::DRIVER_ID,
        family_name: "Namco Baraduke / Alien Sector / Metro-Cross",
        create: baraduke::create_driver,
    },
    DriverFactory {
        driver_id: warpwarp::DRIVER_ID,
        family_name: "Namco Warp & Warp / Gee Bee / Bomb Bee / Cutie Q",
        create: warpwarp::create_driver,
    },
];

/// Returns Namco Classic board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    NAMCO_CLASSIC_DRIVERS
}

/// Returns static ROM set descriptors for all 7 Namco Classic board families.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::with_capacity(
        mappy_roms::ROM_SETS.len()
            + rallyx_roms::ROM_SETS.len()
            + gaplus_roms::ROM_SETS.len()
            + pacland_roms::ROM_SETS.len()
            + skykid_roms::ROM_SETS.len()
            + baraduke_roms::ROM_SETS.len()
            + warpwarp_roms::ROM_SETS.len(),
    );
    out.extend_from_slice(mappy_roms::ROM_SETS);
    out.extend_from_slice(rallyx_roms::ROM_SETS);
    out.extend_from_slice(gaplus_roms::ROM_SETS);
    out.extend_from_slice(pacland_roms::ROM_SETS);
    out.extend_from_slice(skykid_roms::ROM_SETS);
    out.extend_from_slice(baraduke_roms::ROM_SETS);
    out.extend_from_slice(warpwarp_roms::ROM_SETS);
    out
}

/// Converts a standard Namco 8-bit 3R-3G-2B resistor-weighted palette PROM byte
/// (`[1000, 470, 220]` ohm for R/G and `[470, 220]` ohm for B) into RGBA8888.
#[inline]
#[must_use]
pub const fn namco_rgb332_prom(v: u8) -> [u8; 4] {
    let r = (v & 1) * 0x21 + ((v >> 1) & 1) * 0x47 + ((v >> 2) & 1) * 0x97;
    let g = ((v >> 3) & 1) * 0x21 + ((v >> 4) & 1) * 0x47 + ((v >> 5) & 1) * 0x97;
    let b = ((v >> 6) & 1) * 0x51 + ((v >> 7) & 1) * 0xAE;
    [r, g, b, 0xFF]
}

/// Converts three 4-bit resistor-weighted (`[2200, 1000, 470, 220]` ohm) RGB PROM nibbles
/// into RGBA8888 (`0x0E`, `0x1F`, `0x43`, `0x8F`).
#[inline]
#[must_use]
pub const fn namco_rgb444_prom(r4: u8, g4: u8, b4: u8) -> [u8; 4] {
    let r =
        (r4 & 1) * 0x0E + ((r4 >> 1) & 1) * 0x1F + ((r4 >> 2) & 1) * 0x43 + ((r4 >> 3) & 1) * 0x8F;
    let g =
        (g4 & 1) * 0x0E + ((g4 >> 1) & 1) * 0x1F + ((g4 >> 2) & 1) * 0x43 + ((g4 >> 3) & 1) * 0x8F;
    let b =
        (b4 & 1) * 0x0E + ((b4 >> 1) & 1) * 0x1F + ((b4 >> 2) & 1) * 0x43 + ((b4 >> 3) & 1) * 0x8F;
    [r, g, b, 0xFF]
}

/// Namco 16XX-interfaced MB8843 custom I/O chip variant (`namco/namcoio.cpp`, BSD-3-Clause).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NamcoIoType {
    /// Namco 56XX custom I/O MCU.
    Io56xx,
    /// Namco 58XX custom I/O MCU.
    Io58xx,
    /// Namco 59XX custom I/O MCU (Pac & Pal).
    Io59xx,
}

/// Namco 56XX / 58XX / 59XX 4-bit custom I/O controller state (`namco/namcoio.cpp`).
#[derive(Clone, Debug)]
pub struct NamcoIoChip {
    chip_type: NamcoIoType,
    ram: [u8; 16],
    reset_line: bool,
    last_coins: u8,
    last_buttons: u8,
    credits: i32,
    coins: [i32; 2],
    coins_per_cred: [i32; 2],
    creds_per_coin: [i32; 2],
}

impl NamcoIoChip {
    /// Creates a new Namco custom I/O chip in reset state.
    #[must_use]
    pub const fn new(chip_type: NamcoIoType) -> Self {
        Self {
            chip_type,
            ram: [0; 16],
            reset_line: true,
            last_coins: 0,
            last_buttons: 0,
            credits: 0,
            coins: [0; 2],
            coins_per_cred: [1, 1],
            creds_per_coin: [1, 1],
        }
    }

    /// Resets the chip RAM and coinage state.
    pub fn reset(&mut self) {
        self.ram = [0; 16];
        self.set_reset(true);
    }

    /// Sets the reset line (`true` = held in reset).
    pub fn set_reset(&mut self, in_reset: bool) {
        self.reset_line = in_reset;
        if in_reset {
            self.credits = 0;
            self.coins = [0; 2];
            self.coins_per_cred = [1, 1];
            self.creds_per_coin = [1, 1];
            self.last_coins = 0;
            self.last_buttons = 0;
        }
    }

    /// Returns `true` while the chip is held in reset.
    #[inline]
    #[must_use]
    pub const fn in_reset(&self) -> bool {
        self.reset_line
    }

    /// Reads one 4-bit I/O RAM nibble with upper nibble pulled high (`0xF0 | nibble`).
    #[inline]
    #[must_use]
    pub fn read(&self, offset: u16) -> u8 {
        0xF0 | (self.ram[usize::from(offset & 0x0F)] & 0x0F)
    }

    /// Writes one 4-bit I/O RAM nibble.
    #[inline]
    pub fn write(&mut self, offset: u16, data: u8) {
        self.ram[usize::from(offset & 0x0F)] = data & 0x0F;
    }

    /// Executes one VBlank custom I/O command cycle.
    pub fn run<R, W>(&mut self, mut read_in: R, mut write_out: W)
    where
        R: FnMut(usize, u8) -> u8,
        W: FnMut(usize, u8),
    {
        let mode = self.ram[8] & 0x0F;
        match self.chip_type {
            NamcoIoType::Io56xx => match mode {
                0 => {}
                1 => {
                    self.ram[0] = (!read_in(0, 0)) & 0x0F;
                    self.ram[1] = (!read_in(1, 0)) & 0x0F;
                    self.ram[2] = (!read_in(2, 0)) & 0x0F;
                    self.ram[3] = (!read_in(3, 0)) & 0x0F;
                    write_out(0, self.ram[9] & 0x0F);
                    write_out(1, self.ram[10] & 0x0F);
                }
                2 => {
                    self.coins_per_cred[0] = i32::from(self.ram[9] & 0x0F);
                    self.creds_per_coin[0] = i32::from(self.ram[10] & 0x0F);
                    self.coins_per_cred[1] = i32::from(self.ram[11] & 0x0F);
                    self.creds_per_coin[1] = i32::from(self.ram[12] & 0x0F);
                }
                4 => self.handle_coins(0, &mut read_in),
                7 => {
                    self.ram[2] = 0x0E;
                    self.ram[7] = 0x06;
                }
                8 => {
                    let sum: u8 = self.ram[9..16].iter().map(|&v| v & 0x0F).sum();
                    self.ram[0] = (sum >> 4) & 0x0F;
                    self.ram[1] = sum & 0x0F;
                }
                9 => {
                    write_out(0, 0);
                    self.ram[0] = (!read_in(0, 0)) & 0x0F;
                    self.ram[2] = (!read_in(1, 0)) & 0x0F;
                    self.ram[4] = (!read_in(2, 0)) & 0x0F;
                    self.ram[6] = (!read_in(3, 0)) & 0x0F;
                    write_out(0, 1);
                    self.ram[1] = (!read_in(0, 1)) & 0x0F;
                    self.ram[3] = (!read_in(1, 1)) & 0x0F;
                    self.ram[5] = (!read_in(2, 1)) & 0x0F;
                    self.ram[7] = (!read_in(3, 1)) & 0x0F;
                }
                _ => {}
            },
            NamcoIoType::Io59xx => {
                if mode == 3 {
                    self.ram[4] = (!read_in(0, 0)) & 0x0F;
                    self.ram[5] = (!read_in(2, 0)) & 0x0F;
                    self.ram[6] = (!read_in(1, 0)) & 0x0F;
                    self.ram[7] = (!read_in(3, 0)) & 0x0F;
                }
            }
            NamcoIoType::Io58xx => match mode {
                0 => {}
                1 => {
                    self.ram[4] = (!read_in(0, 0)) & 0x0F;
                    self.ram[5] = (!read_in(1, 0)) & 0x0F;
                    self.ram[6] = (!read_in(2, 0)) & 0x0F;
                    self.ram[7] = (!read_in(3, 0)) & 0x0F;
                    write_out(0, self.ram[9] & 0x0F);
                    write_out(1, self.ram[10] & 0x0F);
                }
                2 => {
                    self.coins_per_cred[0] = i32::from(self.ram[9] & 0x0F);
                    self.creds_per_coin[0] = i32::from(self.ram[10] & 0x0F);
                    self.coins_per_cred[1] = i32::from(self.ram[11] & 0x0F);
                    self.creds_per_coin[1] = i32::from(self.ram[12] & 0x0F);
                }
                3 => self.handle_coins(2, &mut read_in),
                4 => {
                    write_out(0, 0);
                    self.ram[0] = (!read_in(0, 0)) & 0x0F;
                    self.ram[2] = (!read_in(1, 0)) & 0x0F;
                    self.ram[4] = (!read_in(2, 0)) & 0x0F;
                    self.ram[6] = (!read_in(3, 0)) & 0x0F;
                    write_out(0, 1);
                    self.ram[1] = (!read_in(0, 1)) & 0x0F;
                    self.ram[3] = (!read_in(1, 1)) & 0x0F;
                    self.ram[5] = (!read_in(2, 1)) & 0x0F;
                    self.ram[7] = (!read_in(3, 1)) & 0x0F;
                }
                5 => {
                    let next_lfsr =
                        |v: u8| -> u8 { (if (v & 1) != 0 { v ^ 0x90 } else { v }) >> 1 };
                    let steps = ((self.ram[9] & 0x0F) * 16 + (self.ram[10] & 0x0F)) & 0x7F;
                    let mut seed = 0x22u8;
                    for _ in 0..steps {
                        seed = next_lfsr(seed);
                    }
                    for i in 1..8usize {
                        let mut n = 0u8;
                        let mut rng = seed;
                        if (rng & 1) != 0 {
                            n ^= !(self.ram[11] & 0x0F);
                        }
                        rng = next_lfsr(rng);
                        seed = rng;
                        if (rng & 1) != 0 {
                            n ^= !(self.ram[10] & 0x0F);
                        }
                        rng = next_lfsr(rng);
                        if (rng & 1) != 0 {
                            n ^= !(self.ram[9] & 0x0F);
                        }
                        rng = next_lfsr(rng);
                        if (rng & 1) != 0 {
                            n ^= !(self.ram[15] & 0x0F);
                        }
                        rng = next_lfsr(rng);
                        if (rng & 1) != 0 {
                            n ^= !(self.ram[14] & 0x0F);
                        }
                        rng = next_lfsr(rng);
                        if (rng & 1) != 0 {
                            n ^= !(self.ram[13] & 0x0F);
                        }
                        rng = next_lfsr(rng);
                        if (rng & 1) != 0 {
                            n ^= !(self.ram[12] & 0x0F);
                        }
                        self.ram[i] = (!n) & 0x0F;
                    }
                    self.ram[0] = if (self.ram[9] & 0x0F) == 0x0F { 0x0F } else { 0x00 };
                }
                _ => {}
            },
        }
    }

    fn handle_coins<R>(&mut self, swap: usize, read_in: &mut R)
    where
        R: FnMut(usize, u8) -> u8,
    {
        let mut credit_add = 0i32;
        let mut credit_sub = 0i32;

        let cval = (!read_in(0, 0)) & 0x0F;
        let ctoggled = cval ^ self.last_coins;
        self.last_coins = cval;

        if (cval & ctoggled & 0x01) != 0 {
            self.coins[0] += 1;
            let req = self.coins_per_cred[0] & 7;
            if self.coins[0] >= req {
                credit_add = self.creds_per_coin[0] - (self.coins_per_cred[0] >> 3);
                self.coins[0] -= req;
            } else if (self.coins_per_cred[0] & 8) != 0 {
                credit_add = 1;
            }
        }
        if (cval & ctoggled & 0x02) != 0 {
            self.coins[1] += 1;
            let req = self.coins_per_cred[1] & 7;
            if self.coins[1] >= req {
                credit_add = self.creds_per_coin[1] - (self.coins_per_cred[1] >> 3);
                self.coins[1] -= req;
            } else if (self.coins_per_cred[1] & 8) != 0 {
                credit_add = 1;
            }
        }
        if (cval & ctoggled & 0x08) != 0 {
            credit_add = 1;
        }

        let bval = (!read_in(3, 0)) & 0x0F;
        let btoggled = bval ^ self.last_buttons;
        self.last_buttons = bval;

        if (self.ram[9] & 0x0F) == 0 {
            if (bval & btoggled & 0x04) != 0 {
                if self.credits >= 1 {
                    credit_sub = 1;
                }
            } else if (bval & btoggled & 0x08) != 0 && self.credits >= 2 {
                credit_sub = 2;
            }
        }

        self.credits = (self.credits + credit_add - credit_sub).clamp(0, 99);
        self.ram[swap] = ((self.credits / 10) as u8) & 0x0F;
        self.ram[1 ^ swap] = ((self.credits % 10) as u8) & 0x0F;
        if credit_add != 0 {
            self.ram[2 ^ swap] = (credit_add as u8) & 0x0F;
        }
        if credit_sub != 0 {
            self.ram[3 ^ swap] = (credit_sub as u8) & 0x0F;
        }
        self.ram[4] = (!read_in(1, 0)) & 0x0F;
        let btn1 = ((bval & 0x05) << 1) | (bval & btoggled & 0x05);
        self.ram[5] = btn1 & 0x0F;
        self.ram[6] = (!read_in(2, 0)) & 0x0F;
        let btn2 = (bval & 0x0A) | ((bval & btoggled & 0x0A) >> 1);
        self.ram[7] = btn2 & 0x0F;
    }
}

impl Stateful for NamcoIoChip {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"NCIO", 1, |io, _| {
            self.ram.state(io);
            self.reset_line.state(io);
            self.last_coins.state(io);
            self.last_buttons.state(io);
            self.credits.state(io);
            self.coins.state(io);
            self.coins_per_cred.state(io);
            self.creds_per_coin.state(io);
        });
    }
}
