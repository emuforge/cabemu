//! Irem NEC V30/V33/V35 arcade board drivers (`m72`, `m90`, `m92`, `m107`).

pub(crate) mod common;
mod irem_cpu;
pub mod m107;
mod m107_roms;
pub mod m72;
mod m72_roms;
pub mod m90;
mod m90_roms;
pub mod m92;
mod m92_roms;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: m72::DRIVER_ID,
        family_name: "Irem M72 / M81 / M82 / M84 / M85",
        create: m72::create_driver,
    },
    DriverFactory {
        driver_id: m90::DRIVER_ID,
        family_name: "Irem M90 / M97 / M99",
        create: m90::create_driver,
    },
    DriverFactory {
        driver_id: m92::DRIVER_ID,
        family_name: "Irem M92",
        create: m92::create_driver,
    },
    DriverFactory {
        driver_id: m107::DRIVER_ID,
        family_name: "Irem M107",
        create: m107::create_driver,
    },
];

/// Returns all registered Irem V30/V33/V35 arcade board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors for Irem V30/V33/V35 arcade boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend_from_slice(m72::rom_sets());
    out.extend_from_slice(m90::rom_sets());
    out.extend_from_slice(m92::rom_sets());
    out.extend_from_slice(m107::rom_sets());
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::common::{M72Audio, Mb8421Dpram, Pic8259, RstNegBuffer};
    use super::*;

    #[test]
    fn irem_v30_catalog_counts_and_uniqueness() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 4);
        let sets = rom_sets();
        assert_eq!(sets.len(), 118);

        let mut seen = HashSet::new();
        let mut parents = 0usize;
        let mut clones = 0usize;
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate shortname {}", s.shortname);
            if s.parent.is_none() {
                parents += 1;
            } else {
                clones += 1;
            }
        }
        assert_eq!(parents, 36);
        assert_eq!(clones, 82);
    }

    #[test]
    fn pic8259_basic_init_priority_and_eoi() {
        let mut pic = Pic8259::new();
        // ICW1 (edge, single, ICW4), ICW2 (base 0x20), ICW4 (8086 mode)
        pic.write(0, 0x13);
        pic.write(1, 0x20);
        pic.write(1, 0x01);
        pic.write(1, 0x00); // unmask all

        pic.set_ir(2, true);
        pic.set_ir(0, true);
        assert_eq!(pic.poll_irq(), Some(0x20));
        assert_eq!(pic.acknowledge(), 0x20);
        // IR0 in service blocks lower-priority IR2 until EOI
        assert_eq!(pic.poll_irq(), None);
        pic.write(0, 0x20); // non-specific EOI
        assert_eq!(pic.poll_irq(), Some(0x22));
    }

    #[test]
    fn rst_neg_buffer_combines_active_low_lines() {
        let mut buf = RstNegBuffer::new();
        assert!(!buf.int_active());
        assert_eq!(buf.vector(), 0xFF);
        buf.set_rst18(true);
        assert!(buf.int_active());
        assert_eq!(buf.vector(), 0xDF);
        buf.set_rst28(true);
        assert_eq!(buf.vector(), 0xCF);
        buf.set_rst18(false);
        assert_eq!(buf.vector(), 0xEF);
    }

    #[test]
    fn mb8421_dpram_mailbox_interrupts() {
        let mut dp = Mb8421Dpram::new();
        dp.left_write_u8(0xFFF, 0x42);
        assert!(dp.intr);
        assert_eq!(dp.right_read_u8(0xFFF), 0x42);
        assert!(!dp.intr);
        dp.right_write_u8(0xFFC, 0x99);
        assert!(dp.intl);
        assert_eq!(dp.left_read_u8(0xFFD), 0x00);
        assert!(!dp.intl);
    }

    #[test]
    fn m72_audio_sample_address_and_dac() {
        let mut aud = M72Audio::new();
        let rom = [0x80u8, 0x90, 0xA0, 0xB0];
        aud.rtype2_sample_addr_w(0, 0x00);
        aud.rtype2_sample_addr_w(1, 0x00);
        assert_eq!(aud.sample_r(&rom), 0x80);
        aud.sample_w(0x80);
        assert_eq!(aud.dac_i16(), 0);
        assert_eq!(aud.sample_r(&rom), 0x90);
    }
}
