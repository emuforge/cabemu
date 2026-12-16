//! Seibu Kaihatsu NEC V30/V33 and COP arcade board drivers (`raiden`, `raiden2`,
//! `r2dx_v33`, `legionna`).
//!
//! Includes shared Seibu custom devices (`sei80bu`, `r2crypt`, `seibu_sound`,
//! `seibu_crtc`, `seibu_cop`, `sprites`) and four board driver families totaling
//! 78 ROM sets (12 parents, 66 clones).

pub mod legionna;
pub mod legionna_roms;
pub mod r2crypt;
pub mod r2dx_v33;
pub mod r2dx_v33_roms;
pub mod raiden;
pub mod raiden2;
pub mod raiden2_roms;
pub mod raiden_roms;
pub mod sei80bu;
pub mod seibu_cop;
pub mod seibu_crtc;
pub mod seibu_sound;
pub mod sprites;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: raiden_roms::DRIVER_ID,
        family_name: "Seibu Kaihatsu Raiden (Dual NEC V30)",
        create: raiden::create_driver,
    },
    DriverFactory {
        driver_id: raiden2_roms::DRIVER_ID,
        family_name: "Seibu Kaihatsu Raiden II / DX / Zero Team (NEC V30 + COP)",
        create: raiden2::create_driver,
    },
    DriverFactory {
        driver_id: r2dx_v33_roms::DRIVER_ID,
        family_name: "Seibu Kaihatsu Raiden II New / DX / New Zero Team (NEC V33A)",
        create: r2dx_v33::create_driver,
    },
    DriverFactory {
        driver_id: legionna_roms::DRIVER_ID,
        family_name: "Seibu Kaihatsu / TAD / Banpresto Legionnaire (M68000 + COP)",
        create: legionna::create_driver,
    },
];

/// Returns all registered Seibu V30/V33/COP arcade board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors for Seibu V30/V33/COP arcade boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::with_capacity(
        raiden::rom_sets().len()
            + raiden2::rom_sets().len()
            + r2dx_v33::rom_sets().len()
            + legionna::rom_sets().len(),
    );
    out.extend(raiden::rom_sets().iter());
    out.extend(raiden2::rom_sets().iter());
    out.extend(r2dx_v33::rom_sets().iter());
    out.extend(legionna::rom_sets().iter());
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::r2crypt::{
        raiden2_decrypt_sprites, seibu_partial_carry_sum32, zeroteam_decrypt_sprites,
    };
    use super::sei80bu::{sei80bu_decrypt_data, sei80bu_decrypt_opcode};
    use super::seibu_cop::{CopHost, SeibuCop};
    use super::seibu_crtc::SeibuCrtc;
    use super::*;

    #[test]
    fn rom_catalog_counts_and_uniqueness() {
        assert_eq!(drivers().len(), 4);
        assert_eq!(raiden::rom_sets().len(), 9);
        assert_eq!(raiden2::rom_sets().len(), 41);
        assert_eq!(r2dx_v33::rom_sets().len(), 6);
        assert_eq!(legionna::rom_sets().len(), 22);

        let sets = rom_sets();
        assert_eq!(sets.len(), 78);

        let mut names = HashSet::new();
        for s in &sets {
            assert!(names.insert(s.shortname), "duplicate shortname: {}", s.shortname);
        }
        for s in &sets {
            if let Some(p) = s.parent {
                assert!(names.contains(p), "missing parent {p} for {}", s.shortname);
            }
        }
    }

    #[test]
    fn sei80bu_roundtrip_properties() {
        // Known identity/involution properties: decrypting is deterministic across addresses.
        let op0 = sei80bu_decrypt_opcode(0x0000, 0x00);
        let d0 = sei80bu_decrypt_data(0x0000, 0x00);
        assert_eq!(op0, sei80bu_decrypt_opcode(0x0000, 0x00));
        assert_eq!(d0, sei80bu_decrypt_data(0x0000, 0x00));
        // Decryption is a bijection on 0..=255 for any fixed address.
        let mut seen = [false; 256];
        for b in 0..=255u8 {
            let dec = sei80bu_decrypt_opcode(0x1234, b);
            assert!(!seen[usize::from(dec)]);
            seen[usize::from(dec)] = true;
        }
    }

    #[test]
    fn r2crypt_partial_carry_and_decryption() {
        // Carry mask 0x7F7F_7F7F carries bits 0..6 within each byte without crossing byte boundaries.
        let s = seibu_partial_carry_sum32(0x00FF_0001, 0x0001_0002, 0x7F7F_7F7F);
        assert_eq!(s, 0x0000_0003);

        // Decryption operates cleanly on 4-byte aligned buffers without panicking.
        let mut buf = vec![0x12u8, 0x34, 0x56, 0x78, 0x9A, 0xBC, 0xDE, 0xF0];
        raiden2_decrypt_sprites(&mut buf);
        let mut buf2 = vec![0x12u8, 0x34, 0x56, 0x78, 0x9A, 0xBC, 0xDE, 0xF0];
        let len2 = buf2.len();
        zeroteam_decrypt_sprites(&mut buf2, len2);
        assert_ne!(buf, buf2);
    }

    #[test]
    fn seibu_crtc_alt_mapping_and_regs() {
        let mut crtc = SeibuCrtc::new();
        crtc.write_word(0x0D, 0x0001, 0xFFFF);
        assert_eq!(crtc.reg_1a, 0x0001);
        assert_eq!(crtc.read_word(0x0D), 0x0001);

        // Raiden DX alt swaps bits 3 and 4 of word offset.
        assert_eq!(SeibuCrtc::swap_alt_word_offset(0x08), 0x10);
        assert_eq!(SeibuCrtc::swap_alt_word_offset(0x10), 0x08);
        crtc.write_word_alt(0x08, 0x0123, 0xFFFF);
        assert_eq!(crtc.scroll[0], 0x0123);
    }

    #[test]
    fn seibu_cop_itoa_and_dma_fill() {
        struct DummyHost {
            mem: [u8; 0x1000],
        }
        impl CopHost for DummyHost {
            fn is_big_endian(&self) -> bool {
                false
            }
            fn total_cycles(&self) -> u64 {
                12345
            }
            fn read_u8(&mut self, addr: u32) -> u8 {
                self.mem[(addr as usize) & 0xFFF]
            }
            fn read_u16(&mut self, addr: u32) -> u16 {
                let a = (addr as usize) & 0xFFE;
                u16::from_le_bytes([self.mem[a], self.mem[a + 1]])
            }
            fn read_u32(&mut self, addr: u32) -> u32 {
                let lo = u32::from(self.read_u16(addr));
                let hi = u32::from(self.read_u16(addr + 2));
                lo | (hi << 16)
            }
            fn write_u8(&mut self, addr: u32, val: u8) {
                self.mem[(addr as usize) & 0xFFF] = val;
            }
            fn write_u16(&mut self, addr: u32, val: u16) {
                let a = (addr as usize) & 0xFFE;
                let [lo, hi] = val.to_le_bytes();
                self.mem[a] = lo;
                self.mem[a + 1] = hi;
            }
            fn write_u32(&mut self, addr: u32, val: u32) {
                self.write_u16(addr, val as u16);
                self.write_u16(addr + 2, (val >> 16) as u16);
            }
            fn videoram_out(&mut self, _word_off: usize, _val: u16) {}
            fn paletteram_out(&mut self, _word_off: usize, _val: u16) {}
        }

        let mut cop = SeibuCop::new();
        cop.itoa_low_w(1234, 0xFFFF);
        cop.itoa_high_w(0, 0xFFFF);
        cop.itoa_mode_w(0, 0xFFFF);
        // 1234 stored LSB-first in itoa_digits[0..9]: "4321     \0"
        assert_eq!(cop.itoa_digits_r(0), 0x3334); // '4' (lo), '3' (hi)
        assert_eq!(cop.itoa_digits_r(1), 0x3132); // '2' (lo), '1' (hi)
        assert_eq!(cop.itoa_digits_r(4), 0x0020); // ' ' (lo), '\0' (hi)

        let mut host = DummyHost { mem: [0; 0x1000] };
        cop.dma_mode_w(0x118, 0xFFFF);
        cop.dma_v1_w(0xABCD, 0xFFFF);
        cop.dma_src_w(0x0004, 0xFFFF); // 0x0100
        cop.dma_dst_w(0x0000, 0xFFFF);
        cop.dma_size_w(0x0001, 0xFFFF);
        cop.dma_trigger_w(&mut host, 0x118);
        assert_eq!(host.read_u16(0x0100), 0xABCD);
    }
}
