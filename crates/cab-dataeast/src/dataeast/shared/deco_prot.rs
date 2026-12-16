//! Data East 104 and 146 protection, address-mapping, I/O, and sound-latch ASICs.
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `deco146.cpp`, `deco146.h`,
//! `deco104.cpp`, `deco104.h`.

use forge_state::{StateIo, Stateful};

const BLK: u8 = 0xFF;
const INPUT_PORT_A: i16 = -1;
const INPUT_PORT_B: i16 = -2;
const INPUT_PORT_C: i16 = -3;

#[derive(Clone, Copy)]
struct PortEntry {
    write_offset: i16,
    mapping: [u8; 16],
    flags: u8,
}

/// Data East protection chip variant (`DECO 104` or `DECO 146`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecoProtVariant {
    /// Data East custom chip 104 (`cninja`, `rohga`, `wizdfire`, `dietgo`, `boogwing`, `dblewing`, `pktgaldx`).
    Deco104,
    /// Data East custom chip 146 (`funkyjet`, `nitrobal`, `sotsugyo`, `sshangha`).
    Deco146,
}

/// Emulated DECO 104 / DECO 146 protection and I/O mapper ASIC.
#[derive(Clone, Debug)]
pub struct DecoProtChip {
    variant: DecoProtVariant,
    bankswitch_swap_read_address: i16,
    magic_read_address_xor: u16,
    magic_read_address_xor_enabled: bool,
    xor_port: u8,
    mask_port: u8,
    soundlatch_port: u8,
    external_addrswap: [u8; 10],
    rambank: [[u16; 0x80]; 2],
    current_rambank: u8,
    nand: u16,
    xor: u16,
    latchaddr: u16,
    latchdata: u16,
    latchflag: u8,
    region_selects: [u8; 6],
    soundlatch: u8,
    soundlatch_pending: bool,
}

impl DecoProtChip {
    /// Creates a new DECO 104 protection chip.
    #[must_use]
    pub fn new_deco104() -> Self {
        Self::new(DecoProtVariant::Deco104)
    }

    /// Creates a new DECO 146 protection chip.
    #[must_use]
    pub fn new_deco146() -> Self {
        Self::new(DecoProtVariant::Deco146)
    }

    /// Creates a new protection chip for the given variant.
    #[must_use]
    pub fn new(variant: DecoProtVariant) -> Self {
        let (bankswap, magic_xor, xor_p, mask_p, snd_p) = match variant {
            DecoProtVariant::Deco104 => (0x66, 0x2A4, 0x42, 0xEE, 0xA8),
            DecoProtVariant::Deco146 => (0x78, 0x44A, 0x2C, 0x36, 0x64),
        };
        let mut chip = Self {
            variant,
            bankswitch_swap_read_address: bankswap,
            magic_read_address_xor: magic_xor,
            magic_read_address_xor_enabled: false,
            xor_port: xor_p,
            mask_port: mask_p,
            soundlatch_port: snd_p,
            external_addrswap: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
            rambank: [[0xFFFF; 0x80]; 2],
            current_rambank: 0,
            nand: 0,
            xor: 0,
            latchaddr: 0xFFFF,
            latchdata: 0,
            latchflag: 0,
            region_selects: [0; 6],
            soundlatch: 0,
            soundlatch_pending: false,
        };
        chip.reset();
        chip
    }

    /// Resets internal registers to power-on state while preserving PCB wiring configuration.
    pub fn reset(&mut self) {
        self.rambank = [[0xFFFF; 0x80]; 2];
        self.region_selects = [0; 6];
        self.current_rambank = 0;
        self.latchaddr = 0xFFFF;
        self.latchdata = 0;
        self.latchflag = 0;
        self.soundlatch = 0;
        self.soundlatch_pending = false;
        self.xor = 0;
        self.nand = 0;
    }

    /// Sets custom external address-line scrambling `[a9, a8, a7, a6, a5, a4, a3, a2, a1, a0]`.
    pub fn set_interface_scramble(&mut self, a9_to_a0: [u8; 10]) {
        for i in 0..10 {
            self.external_addrswap[9 - i] = a9_to_a0[i];
        }
    }

    /// Configures reversed address-line scrambling (`0,1,2,3,4,5,6,7,8,9`).
    pub fn set_interface_scramble_reverse(&mut self) {
        self.set_interface_scramble([0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    }

    /// Configures interleaved address-line scrambling (`4,5,3,6,2,7,1,8,0,9`).
    pub fn set_interface_scramble_interleave(&mut self) {
        self.set_interface_scramble([4, 5, 3, 6, 2, 7, 1, 8, 0, 9]);
    }

    /// Enables or disables the magic read-address XOR (`0x2A4` on DECO 104, `0x44A` on DECO 146).
    pub fn set_use_magic_read_address_xor(&mut self, enabled: bool) {
        self.magic_read_address_xor_enabled = enabled;
    }

    fn table(&self) -> &'static [PortEntry; 0x400] {
        match self.variant {
            DecoProtVariant::Deco104 => &PORT104_TABLE,
            DecoProtVariant::Deco146 => &PORT146_TABLE,
        }
    }

    fn scramble_address(&self, address: u16) -> u16 {
        let shifted = address >> 1;
        let mut out = shifted & 0xFC00;
        for (bit, &src) in self.external_addrswap.iter().enumerate() {
            if ((shifted >> src) & 1) != 0 {
                out |= 1u16 << bit;
            }
        }
        out << 1
    }

    /// Writes a 16-bit word to the protection chip address space (`address` is byte offset).
    ///
    /// Returns `(csflags, soundlatch_written)`. When `soundlatch_written` is `Some(val)`,
    /// the host board should assert the audio CPU's soundlatch IRQ line.
    pub fn write_data(&mut self, address: u16, data: u16, mem_mask: u16) -> (u8, Option<u8>) {
        let addr = self.scramble_address(address);
        let mut csflags = 0u8;
        let mut new_soundlatch = None;
        let upper = ((addr & 0x7800) >> 11) as u8;

        if upper == 0x8 {
            let real_address = addr & 0xF;
            if (0x2..=0xC).contains(&real_address) {
                self.region_selects[((real_address - 2) / 2) as usize] = (data & 0xF) as u8;
            }
            return (0, None);
        }

        for i in 0..6 {
            if self.region_selects[i] == upper {
                let real_address = addr & 0x7FF;
                csflags |= 1 << i;
                if i == 0
                    && let Some(val) = self.write_protport(real_address, data, mem_mask)
                {
                    new_soundlatch = Some(val);
                }
            }
        }

        (csflags, new_soundlatch)
    }

    fn write_protport(&mut self, address: u16, data: u16, mem_mask: u16) -> Option<u8> {
        self.latchaddr = address;
        self.latchdata = data;
        self.latchflag = 1;

        let mut sound_written = None;
        let low = (address & 0xFF) as u8;
        if low == self.xor_port {
            self.xor = (self.xor & !mem_mask) | (data & mem_mask);
        } else if low == self.mask_port {
            self.nand = (self.nand & !mem_mask) | (data & mem_mask);
        } else if low == self.soundlatch_port {
            let val = (data & 0xFF) as u8;
            self.soundlatch = val;
            self.soundlatch_pending = true;
            sound_written = Some(val);
        }

        let slot = usize::from((address & 0xFF) >> 1);
        let bank = usize::from(self.current_rambank & 1);
        self.rambank[bank][slot] = (self.rambank[bank][slot] & !mem_mask) | (data & mem_mask);
        sound_written
    }

    /// Reads a 16-bit word from the protection chip address space (`address` is byte offset),
    /// using the supplied live input port values `(port_a, port_b, port_c)`.
    ///
    /// Returns `(value, csflags)`.
    pub fn read_data(&mut self, address: u16, port_a: u16, port_b: u16, port_c: u16) -> (u16, u8) {
        let addr = self.scramble_address(address);
        let mut csflags = 0u8;
        let upper = ((addr & 0x7800) >> 11) as u8;

        if upper == 0x8 {
            return (0, 0);
        }

        for i in 0..6 {
            if self.region_selects[i] == upper {
                let real_address = addr & 0x7FF;
                csflags |= 1 << i;
                if i == 0 {
                    let val = self.read_protport(real_address, port_a, port_b, port_c);
                    return (val, csflags);
                }
            }
        }

        (0, csflags)
    }

    fn read_protport(&mut self, mut address: u16, port_a: u16, port_b: u16, port_c: u16) -> u16 {
        if address == self.latchaddr && self.latchflag == 1 {
            self.latchflag = 0;
            return self.latchdata;
        }
        self.latchflag = 0;

        if self.magic_read_address_xor_enabled {
            address ^= self.magic_read_address_xor;
        }

        let idx = usize::from((address >> 1) & 0x3FF);
        let entry = &self.table()[idx];
        let location = entry.write_offset;
        let raw = match location {
            INPUT_PORT_A => port_a,
            INPUT_PORT_B => port_b,
            INPUT_PORT_C => port_c,
            loc => {
                let slot = usize::from((loc as u16) >> 1) & 0x7F;
                self.rambank[usize::from(self.current_rambank & 1)][slot]
            }
        };

        let mut reordered = 0u16;
        for (bit, &dst) in entry.mapping.iter().enumerate() {
            if ((raw >> bit) & 1) != 0 && dst != BLK {
                reordered |= 1u16 << dst;
            }
        }
        if (entry.flags & 1) != 0 {
            reordered ^= self.xor;
        }
        if (entry.flags & 2) != 0 {
            reordered &= !self.nand;
        }

        if location == self.bankswitch_swap_read_address {
            self.current_rambank ^= 1;
        }

        reordered
    }

    /// Reads the sound latch byte and clears the pending flag.
    pub fn read_soundlatch(&mut self) -> u8 {
        self.soundlatch_pending = false;
        self.soundlatch
    }

    /// Returns whether an unread sound-latch command is pending.
    #[inline]
    #[must_use]
    pub const fn soundlatch_pending(&self) -> bool {
        self.soundlatch_pending
    }
}

impl Stateful for DecoProtChip {
    fn state(&mut self, io: &mut StateIo) {
        for bank in &mut self.rambank {
            for w in bank.iter_mut() {
                w.state(io);
            }
        }
        self.current_rambank.state(io);
        self.nand.state(io);
        self.xor.state(io);
        self.latchaddr.state(io);
        self.latchdata.state(io);
        self.latchflag.state(io);
        self.region_selects.state(io);
        self.soundlatch.state(io);
        self.soundlatch_pending.state(io);
    }
}

static PORT104_TABLE: [PortEntry; 0x400] = [
    PortEntry {
        write_offset: 4,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 42,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 94,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 152,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 148,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 190,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 214,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 228,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 144,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 168,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 36,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 252,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 8,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: -3,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 114,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 196,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 208,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 102,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 140,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 236,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 88,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 128,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 130,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 106,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 0,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 96,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: -2,
        mapping: [3, 0, 1, 2, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 174,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 18,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 66,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 30,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 246,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 220,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 52,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 44,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 122,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 16,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 158,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 62,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 14,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 164,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 12,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 64,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 32,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 70,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 108,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 154,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 24,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 224,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 48,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 202,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 172,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 232,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 102,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 20,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 150,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 92,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 10,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: -2,
        mapping: [1, 2, 3, 0, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: -3,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 90,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 116,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 180,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 134,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 132,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 40,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 80,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 102,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: -1,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 28,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 72,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 194,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 68,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 60,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 250,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 34,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 240,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 46,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 6,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 100,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 204,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 122,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 178,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 190,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 222,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 248,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 202,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 62,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 182,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 216,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: -3,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 192,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 162,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 230,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 26,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 176,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 76,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 86,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 238,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 212,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: -1,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 218,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 206,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 242,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 142,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 58,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 110,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 166,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 120,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 188,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 186,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 54,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 102,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 146,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 82,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 244,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: -2,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 198,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 234,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 254,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 178,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 50,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 118,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 226,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 124,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 160,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 74,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 112,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 100,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 4,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 226,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 202,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 164,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 18,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 170,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 124,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 244,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 218,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 122,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 58,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 0,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 102,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 206,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 182,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 28,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 130,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 74,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 88,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 190,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 54,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 154,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 2,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 234,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 174,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 82,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 220,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 158,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 252,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 76,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 118,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 140,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 212,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 62,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 22,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 184,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 80,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 66,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 214,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 126,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 146,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: -1,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 222,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 26,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 156,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 20,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 152,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 64,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 110,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 196,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 198,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 132,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 142,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 150,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 106,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 240,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 42,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 30,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 98,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 136,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 224,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: -1,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 204,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: -1,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 70,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 144,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 114,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 238,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 44,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 34,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 56,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 68,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 192,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 84,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 108,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 250,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 52,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 168,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 60,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 126,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 78,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 156,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 22,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 56,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 200,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 104,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 84,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 186,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 120,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 204,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 254,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 134,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 24,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 14,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 194,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: -3,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 12,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: -1,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 112,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: -1,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 92,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 172,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 72,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 10,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 148,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 102,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 248,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 104,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 36,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 102,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 166,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 116,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 208,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 94,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 230,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 102,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: -2,
        mapping: [4, 5, 6, 7, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: -2,
        mapping: [6, 7, 4, 5, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 200,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 162,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 96,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 188,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 6,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 46,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 38,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 86,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 210,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 160,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 52,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 246,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: -1,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 174,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 244,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: -3,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 78,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 14,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 110,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 74,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 10,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 130,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 102,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 108,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 184,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 18,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 6,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 0,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 114,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 228,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 144,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 196,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 8,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 152,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 218,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 58,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 204,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 124,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 134,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 86,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 138,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 160,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 4,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 50,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 72,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 140,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 162,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 250,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 70,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 98,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 224,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 126,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 206,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 248,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 106,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 88,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 192,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 226,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 48,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 136,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 232,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 172,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 230,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 194,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 168,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: -3,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 60,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 104,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 46,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 24,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 2,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 112,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 148,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 94,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 38,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 20,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 122,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 210,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 212,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 166,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 54,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 238,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: -3,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 102,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 90,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 100,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 96,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 236,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 128,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 208,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 68,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: -3,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 188,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 34,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 178,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 30,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 156,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 150,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 142,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 182,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 254,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 102,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 240,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 32,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 64,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 76,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 118,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 202,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 80,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 28,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 26,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: -2,
        mapping: [0, 1, 2, 3, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 146,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 102,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 40,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 116,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 22,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 158,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 222,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 186,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 120,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 154,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 198,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 66,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 234,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 12,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 216,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 92,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 170,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 180,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 242,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: -3,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 132,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 164,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: -3,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 252,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 16,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 164,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 36,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 226,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 50,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 42,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 102,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 134,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 170,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 102,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 78,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 132,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 150,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 38,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 100,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 172,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 120,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 254,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 46,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 6,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 146,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 52,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 192,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 138,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 70,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 216,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 196,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 48,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 26,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 208,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 96,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 246,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 0,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 144,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 252,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 8,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 168,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 68,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 4,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 60,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 222,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 114,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 98,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 58,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 186,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 104,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 118,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 158,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 198,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 228,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 2,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 108,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 236,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: -3,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: -1,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: -2,
        mapping: [0, 1, 2, 3, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 12,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 128,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 130,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 184,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 80,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 32,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 244,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 140,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 230,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 218,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 242,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 220,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 156,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: -1,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: -2,
        mapping: [4, 5, 6, 7, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 40,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 182,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 44,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 206,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 14,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 92,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 82,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 126,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 106,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 160,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 82,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 148,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 44,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 200,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 24,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 86,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 84,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 88,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: -2,
        mapping: [4, 5, 6, 7, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 20,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 56,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 248,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 180,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 214,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 92,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 28,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 34,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 102,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 142,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 240,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 174,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 30,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 238,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 234,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 232,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 136,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: -3,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 102,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: -2,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 250,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 76,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 54,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 224,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 212,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 200,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 194,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 10,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 154,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 124,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 74,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 210,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 72,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 110,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 166,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 66,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 94,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 188,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 16,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 2,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 114,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 116,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 150,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 84,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 218,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 214,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 138,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 222,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 164,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 162,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 228,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 4,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 132,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 42,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 76,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 46,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 134,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 96,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 186,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 140,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 238,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 172,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 50,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 210,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 14,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 6,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 102,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 236,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 254,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: -2,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 122,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 252,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 16,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 102,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 22,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 144,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 180,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: -2,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 68,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: -3,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 48,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 130,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 38,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 82,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 198,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 216,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 24,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 200,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 100,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 190,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 66,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 192,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 56,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 208,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 156,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 168,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 74,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 28,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 240,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 182,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 194,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 126,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: -2,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 90,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 92,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 90,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 6,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 44,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 118,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 188,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 70,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 102,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 234,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 154,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 184,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 54,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 86,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 108,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 18,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 164,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 168,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 206,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 140,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 176,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 72,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: -1,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 146,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 16,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 116,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 8,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 148,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 70,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 36,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 66,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 166,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 8,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 128,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 60,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 148,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: -1,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 32,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 246,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 102,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 226,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: -2,
        mapping: [2, 3, 0, 1, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 212,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 160,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 72,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 202,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 98,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 112,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 250,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 158,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 64,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 104,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 136,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 62,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 124,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 204,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 52,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: -1,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 40,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 230,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 106,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 170,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 80,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 166,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 240,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 136,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 92,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: -3,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: -1,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 192,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 38,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 114,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 138,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 6,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 50,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 182,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 2,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 178,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 10,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 214,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 170,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 202,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 84,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 8,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: -2,
        mapping: [8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 142,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 224,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 186,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 24,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 176,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 26,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 122,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 60,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 12,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 250,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 158,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 62,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 156,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 90,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 98,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 246,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 222,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 56,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 230,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 162,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 76,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 174,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 172,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 104,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 242,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 102,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 234,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 130,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: -2,
        mapping: [0, 1, 2, 3, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 128,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 248,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 108,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 124,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: -1,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 152,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 36,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 194,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 220,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 82,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 42,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 184,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 40,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 216,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 12,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 142,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 34,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 0,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 4,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 34,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 232,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 116,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 14,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 102,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 64,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 200,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 112,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 22,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 18,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 54,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 94,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 36,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 206,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 176,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 242,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 152,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 110,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 220,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 196,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: -2,
        mapping: [0, 1, 2, 3, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 224,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 146,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 78,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 244,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 120,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 88,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 254,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 74,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 58,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 44,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 150,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 32,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 198,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 168,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 226,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 102,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 244,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 236,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 190,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 232,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 110,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 30,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 20,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 132,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 160,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 52,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 228,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 88,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: -2,
        mapping: [8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 66,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 140,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 16,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: -3,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 4,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 78,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 210,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 126,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 204,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 198,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 32,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 54,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 252,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 28,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 202,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: -1,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 160,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 164,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 100,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 150,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 126,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 12,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 56,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 102,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 34,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 26,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 174,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 154,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 78,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 90,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 138,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: -1,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 88,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: -2,
        mapping: [0, 1, 2, 3, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 106,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 194,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 196,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 148,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 60,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 116,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 10,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 48,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 104,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 64,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 218,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 96,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 222,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 4,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 134,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 120,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 74,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 76,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 46,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 188,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 192,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 68,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 156,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 72,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 140,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 158,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 254,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 94,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 22,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 220,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 236,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 244,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 108,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: -3,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 210,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 114,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 40,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 30,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: -2,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 122,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 186,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 216,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 70,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 228,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 208,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 80,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 146,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 16,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 136,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 242,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 206,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 18,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 62,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 6,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 232,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 178,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 40,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 160,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 228,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 50,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 32,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 246,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 242,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 16,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 180,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 160,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 48,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 234,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 246,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 66,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: -1,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 8,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 84,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 102,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 204,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 82,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 212,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: -3,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 14,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 178,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 162,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 180,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: -1,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 172,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 36,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 190,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 168,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 44,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 144,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 152,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 112,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 182,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 184,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 102,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 42,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 98,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 200,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 20,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 166,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 230,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 238,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 130,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 38,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 102,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 44,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 124,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 24,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 218,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 222,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 110,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 38,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 202,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 240,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 130,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 192,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 142,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 32,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 78,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 224,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 102,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 220,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 178,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: -3,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 212,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 134,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 120,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 228,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 62,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 114,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 100,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 104,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 84,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 0,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: -1,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 174,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 106,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 46,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 246,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: -3,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 68,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 20,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 210,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: -3,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 170,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 190,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 118,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 96,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 112,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 76,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 188,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 126,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 50,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 136,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 226,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 102,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 22,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 250,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 82,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 214,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: -2,
        mapping: [4, 5, 6, 7, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 196,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 56,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 108,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 252,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 132,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 182,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 98,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 184,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 162,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 138,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 58,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 244,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 64,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 122,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 28,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 4,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 26,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 14,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 48,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 80,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 200,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 198,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 18,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 110,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 86,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 226,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 0,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 250,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 118,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 142,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 170,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 128,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 58,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 248,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 2,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 132,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 208,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 214,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 102,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 234,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 232,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 156,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 2,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 154,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 160,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 12,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 128,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 236,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 30,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 180,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 40,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 238,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 86,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: -1,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 42,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 248,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 150,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 52,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 54,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 74,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 10,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 102,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 194,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 186,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 94,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 92,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 172,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 152,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 128,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: -3,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 216,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
];

static PORT146_TABLE: [PortEntry; 0x400] = [
    PortEntry {
        write_offset: 138,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 170,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 24,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 60,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 188,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 14,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 154,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 0,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 12,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 6,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 230,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 156,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 94,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 222,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 2,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 244,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 54,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 112,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: -3,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 48,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 106,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 192,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 28,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 236,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 144,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 240,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 32,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 130,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 160,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 120,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 190,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 102,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 200,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 206,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: -2,
        mapping: [2, 3, 0, 1, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: -2,
        mapping: [0, 1, 2, 3, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 246,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 248,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 204,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 20,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: -1,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 222,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 96,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 18,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 162,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 108,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 118,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: -1,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 220,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 84,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 90,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: -1,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 224,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 212,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 84,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 252,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 126,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 62,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 198,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 120,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 124,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 14,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 156,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 116,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: -2,
        mapping: [0, 1, 2, 3, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 68,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 196,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 190,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 78,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 178,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 78,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 82,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 74,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: -2,
        mapping: [4, 5, 6, 7, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 44,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 0,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 118,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 20,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 148,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 172,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 164,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 152,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 44,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 216,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 210,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 254,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: -3,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 98,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 12,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 120,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 70,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 198,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 58,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 242,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 226,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: -2,
        mapping: [8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 150,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: -3,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 86,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 158,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 92,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 40,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 218,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 180,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 166,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 166,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 108,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 100,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: -3,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 228,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 72,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 238,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 36,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 170,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 4,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 194,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 174,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 42,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 94,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 120,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 114,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 22,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 46,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 66,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 104,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 66,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 52,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: -1,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 8,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 162,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 200,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 122,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 80,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 30,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 202,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 90,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 144,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 82,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 186,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 192,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: -3,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 42,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 50,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 38,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 224,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 214,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 168,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 208,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 128,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 120,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 110,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 146,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 64,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 234,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 134,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 28,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 16,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 56,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 142,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 76,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 132,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 40,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 184,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 34,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 70,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 140,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 250,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 180,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 240,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 24,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 136,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 88,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 50,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 160,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 232,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 76,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 58,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 178,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 134,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 120,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 230,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 40,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 38,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: -2,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 42,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 134,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 34,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 16,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 130,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 44,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 170,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 86,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 236,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 152,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 226,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 158,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 218,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 162,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 194,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 30,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 46,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 98,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 2,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 114,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 118,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 224,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 100,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: -3,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: -1,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 120,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 126,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 4,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 172,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 182,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 156,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 6,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 196,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: -1,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 192,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 54,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 60,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 178,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 36,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 8,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 48,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 154,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 22,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 186,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 106,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 206,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 236,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 20,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: -2,
        mapping: [4, 5, 6, 7, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 80,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 160,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 94,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 26,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 252,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 62,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 120,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 34,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 194,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 204,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 30,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 2,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 210,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 146,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 242,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 200,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 88,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 244,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 240,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 136,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 32,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 202,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 76,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: -3,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 78,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 24,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 100,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 74,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 128,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 52,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 148,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 138,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 122,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 248,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 112,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 202,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 120,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 228,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 254,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 176,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 124,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 180,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 92,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 226,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: -3,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 174,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 222,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 144,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 124,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 166,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 64,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 90,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 168,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 96,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 116,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 110,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 212,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 10,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 104,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 208,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 82,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: -2,
        mapping: [8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 14,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 18,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 140,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 188,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 120,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 254,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 238,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 150,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 220,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 126,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 56,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 70,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 184,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 208,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 198,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 234,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 102,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 248,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 104,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 58,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 232,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 50,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 142,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 68,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 246,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: -2,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 190,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 64,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 106,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 164,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 240,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 248,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 210,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 18,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 120,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 0,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 28,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 72,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 108,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 216,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 98,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 172,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 214,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 12,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 232,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 132,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 84,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 66,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 126,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 2,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 216,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 196,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 46,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 64,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 100,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 114,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 22,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 78,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 110,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 222,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 148,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 116,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 124,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 6,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 120,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 158,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 40,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 178,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 90,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 38,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 138,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 172,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 150,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 152,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: -3,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 42,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 254,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 180,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 50,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 242,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 84,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 162,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 80,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: -2,
        mapping: [1, 2, 3, 0, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 0,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 30,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 20,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 184,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 174,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 104,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 248,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 214,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 68,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 56,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 120,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 76,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 198,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 132,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 188,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 88,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: -2,
        mapping: [2, 3, 0, 1, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 14,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 146,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 154,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 160,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 140,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 142,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 210,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 36,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 6,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 128,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 226,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 8,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 12,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 72,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 92,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 66,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 118,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 54,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 176,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 86,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 26,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 188,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 170,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 120,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 220,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 106,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: -2,
        mapping: [3, 0, 1, 2, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 62,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 218,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 152,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 28,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 52,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 186,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 138,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 134,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 156,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 44,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 128,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 74,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 200,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 94,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 246,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 252,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 72,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 196,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 32,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 48,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 56,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: -1,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 142,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 16,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 208,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 132,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 120,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 238,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 122,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 182,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 132,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 26,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 4,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 250,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 174,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 204,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 224,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 36,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 246,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 168,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 236,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 112,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 166,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 60,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 158,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 194,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 58,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 164,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 16,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 212,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 60,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 130,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 10,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 102,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 34,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 190,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 120,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 202,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 186,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 230,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 82,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 38,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 206,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 240,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 244,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 96,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 232,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 24,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 136,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 228,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 234,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 170,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 108,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 68,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 70,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 32,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 18,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 8,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 98,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 192,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 8,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 86,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 216,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 238,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 124,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 134,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 120,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 58,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 6,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 252,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 28,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 152,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 108,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 204,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 214,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 240,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 122,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 154,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 196,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: -3,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 234,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 116,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 150,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 242,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 138,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 84,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 92,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 194,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 38,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 136,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 140,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 156,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 26,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: -2,
        mapping: [4, 5, 6, 7, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 0,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 212,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 120,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 112,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 94,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 246,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 130,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 62,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 166,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 176,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 222,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 182,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 2,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 144,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 110,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 160,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 200,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 248,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 36,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 182,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 112,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 238,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 180,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 202,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 30,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 82,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 72,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 42,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 44,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 168,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 16,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 206,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 120,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 102,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 90,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: -3,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 20,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 232,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 184,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 224,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 18,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 88,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 54,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: -1,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 122,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 114,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 198,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 188,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 250,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 244,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 70,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 178,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 4,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 126,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 78,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 226,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 148,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 174,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 168,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 146,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 218,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 128,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 120,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 190,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 76,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 50,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 254,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 48,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 220,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 48,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 46,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: -3,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 60,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 140,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 40,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 62,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 208,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 212,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 98,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 118,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 14,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 56,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 220,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 230,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 12,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 164,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 192,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: -2,
        mapping: [0, 1, 2, 3, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 186,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 234,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 236,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 34,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 120,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 162,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 104,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 80,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: -2,
        mapping: [4, 5, 6, 7, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 116,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 96,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 64,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 242,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 100,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 132,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 22,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 74,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 24,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 132,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 52,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: -2,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 142,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 10,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 172,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 210,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 106,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 176,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 170,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 158,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 68,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 228,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 66,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 32,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 86,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 120,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 234,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 4,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: -1,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 96,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 240,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 82,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 156,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 114,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 56,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 54,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 222,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 222,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 30,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 146,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 64,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 76,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 108,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 254,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 104,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 96,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 142,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 8,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 6,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 214,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 106,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 190,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: -1,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 252,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 252,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 120,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: -3,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 164,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 198,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 202,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 140,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 66,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 92,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 160,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 76,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 74,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 216,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 148,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 2,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 32,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 136,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 182,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 84,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 184,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 20,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 90,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 224,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 200,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 122,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 98,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 246,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 188,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 124,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 154,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 206,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 120,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 60,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 242,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 6,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 58,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 176,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 204,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 42,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 138,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 248,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 36,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 94,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 228,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 180,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 22,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 110,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 150,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 238,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 16,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 250,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 198,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: -2,
        mapping: [1, 2, 3, 0, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 196,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 50,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 14,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 54,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 186,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 52,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 228,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 86,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 120,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 68,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 22,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 132,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 134,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: -2,
        mapping: [2, 3, 0, 1, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 216,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 246,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 184,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 220,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 204,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 44,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 18,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 24,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 126,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 102,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 234,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 208,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 172,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 168,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 146,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 52,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 230,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 72,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 226,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 166,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 218,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 192,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 178,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 70,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 120,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 112,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 212,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 158,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 40,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: -3,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 144,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 194,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 244,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 164,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 62,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 88,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 100,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 28,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 46,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 78,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 24,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 162,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 136,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: -1,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 218,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 34,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 48,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 0,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: -1,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 10,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 116,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 174,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 92,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 26,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 120,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: -3,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 192,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 170,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: -3,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 232,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 210,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 244,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 16,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 128,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 12,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 80,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 74,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 154,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 110,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: -1,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 114,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 116,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 186,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 194,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 146,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 30,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 130,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 54,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 132,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 22,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 216,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 134,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 40,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 64,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 120,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 70,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 46,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 234,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 154,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 104,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 212,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 112,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 124,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 246,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 232,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 86,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 210,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 38,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 168,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 198,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: 190,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 98,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 148,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 174,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 6,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 164,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 80,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 242,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 122,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 108,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 14,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 84,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 126,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 24,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 120,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 26,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 222,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 74,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 140,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 20,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 204,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 10,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 2,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 90,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 170,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 144,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 60,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 128,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 68,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 114,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 152,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 56,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 76,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 34,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 0,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 250,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 12,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: -1,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 4,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 102,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 138,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 176,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 18,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 102,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 120,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 44,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 156,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 188,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 4,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 202,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: -2,
        mapping: [1, 2, 3, 0, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 10,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: -1,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 162,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 172,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 206,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 142,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 52,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: -3,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 214,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 252,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 182,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 236,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 148,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: -1,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 46,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 158,
        mapping: [13, 14, 15, 12, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 92,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 66,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 208,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 240,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 228,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 78,
        mapping: [14, 15, 12, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 204,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 120,
        mapping: [14, 15, 12, 13, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 16,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 184,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 196,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 82,
        mapping: [9, 10, 11, 8, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 106,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 100,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 218,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 118,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 62,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: -3,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 254,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 88,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 42,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 96,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 244,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 130,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 8,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: -1,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 200,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: -2,
        mapping: [0, 1, 2, 3, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 136,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 2,
    },
    PortEntry {
        write_offset: 110,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 28,
        mapping: [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 214,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 224,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 32,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 166,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 48,
        mapping: [15, 12, 13, 14, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 250,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 120,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 192,
        mapping: [255, 255, 255, 255, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 178,
        mapping: [5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 226,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 36,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: -3,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 94,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 58,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 50,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 3,
    },
    PortEntry {
        write_offset: -1,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 0,
    },
    PortEntry {
        write_offset: 230,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 150,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 238,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 248,
        mapping: [15, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 180,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 150,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 160,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 160,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 72,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 246,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 6,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 222,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 204,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 164,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 124,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 206,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 186,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 30,
        mapping: [0, 1, 2, 3, 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 2,
    },
    PortEntry {
        write_offset: 218,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 170,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 120,
        mapping: [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 118,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 182,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 88,
        mapping: [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 80,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 96,
        mapping: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 94,
        mapping: [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7],
        flags: 3,
    },
    PortEntry {
        write_offset: 148,
        mapping: [10, 11, 8, 9, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 0,
        mapping: [12, 13, 14, 15, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
        flags: 1,
    },
    PortEntry {
        write_offset: 62,
        mapping: [255, 255, 255, 255, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: -3,
        mapping: [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 208,
        mapping: [12, 13, 14, 15, 0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7],
        flags: 0,
    },
    PortEntry {
        write_offset: 190,
        mapping: [13, 14, 15, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flags: 3,
    },
    PortEntry {
        write_offset: 12,
        mapping: [6, 7, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: -1,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 26,
        mapping: [11, 8, 9, 10, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 230,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 214,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 0,
    },
    PortEntry {
        write_offset: 92,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 10,
        mapping: [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 196,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 1,
    },
    PortEntry {
        write_offset: 228,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 166,
        mapping: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
        flags: 1,
    },
    PortEntry {
        write_offset: 88,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 0,
    },
    PortEntry {
        write_offset: 64,
        mapping: [0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 0,
    },
    PortEntry {
        write_offset: 70,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 234,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 3,
    },
    PortEntry {
        write_offset: 144,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 255, 255, 255, 255, 12, 13, 14, 15],
        flags: 3,
    },
    PortEntry {
        write_offset: 142,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: -1,
        mapping: [2, 3, 0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        flags: 2,
    },
    PortEntry {
        write_offset: 120,
        mapping: [12, 13, 14, 15, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
        flags: 2,
    },
    PortEntry {
        write_offset: 4,
        mapping: [8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15, 255, 255, 255, 255],
        flags: 1,
    },
    PortEntry {
        write_offset: 46,
        mapping: [8, 9, 10, 11, 12, 13, 14, 15, 4, 5, 6, 7, 0, 1, 2, 3],
        flags: 2,
    },
    PortEntry {
        write_offset: 110,
        mapping: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11],
        flags: 1,
    },
    PortEntry {
        write_offset: 76,
        mapping: [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14, 15],
        flags: 2,
    },
];
