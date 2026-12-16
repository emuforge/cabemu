//! Early 8-bit Konami arcade board drivers (1982-1986: 24 boards, 34 parents, 92 ROM sets).
//!
//! Organized into four chronological driver modules and their static ROM manifests, backed by
//! self-contained shared hardware helpers in [`shared`]:
//! - [`drv_82`] + [`roms_82`]: `timeplt`, `pooyan`, `tutankhm`, `junofrst`, `rocnrope`, `gyruss`
//! - [`drv_83`] + [`roms_83`]: `megazone`, `pandoras`, `tp84`, `circusc`, `mikie`, `sbasketb`
//! - [`drv_sports`] + [`roms_sports`]: `trackfld`, `hyperspt`, `yiear`, `pingpong`, `shaolins`
//! - [`drv_85`] + [`roms_85`]: `gberet`, `jailbrek`, `finalizr`, `ironhors`, `scotrsht`,
//!   `kontest`, `mogura`

pub mod drv_82;
pub mod drv_83;
pub mod drv_85;
pub mod drv_sports;
pub mod roms_82;
pub mod roms_83;
pub mod roms_85;
pub mod roms_sports;
pub mod shared;

use std::sync::OnceLock;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static KEARLY_DRIVERS: OnceLock<Vec<DriverFactory>> = OnceLock::new();

/// Returns all 24 early 8-bit Konami driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    KEARLY_DRIVERS
        .get_or_init(|| {
            let mut out = Vec::with_capacity(24);
            out.extend_from_slice(drv_82::DRIVERS);
            out.extend_from_slice(drv_83::DRIVERS);
            out.extend_from_slice(drv_sports::DRIVERS);
            out.extend_from_slice(drv_85::DRIVERS);
            out
        })
        .as_slice()
}

/// Returns all 92 static ROM set descriptors for early 8-bit Konami boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::with_capacity(
        roms_82::ROM_SETS.len()
            + roms_83::ROM_SETS.len()
            + roms_sports::ROM_SETS.len()
            + roms_85::ROM_SETS.len(),
    );
    out.extend_from_slice(roms_82::ROM_SETS);
    out.extend_from_slice(roms_83::ROM_SETS);
    out.extend_from_slice(roms_sports::ROM_SETS);
    out.extend_from_slice(roms_85::ROM_SETS);
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use forge_state::{StateIo, Stateful};

    use super::*;
    use crate::konami::kearly::shared::{K005849, Konami1Cpu, konami1_decrypt_byte};

    #[test]
    fn kearly_registers_all_24_drivers_34_parents_and_92_unique_sets() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 24, "expected 24 early Konami drivers");
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), 24, "duplicate driver_id in kearly");

        let sets = rom_sets();
        assert_eq!(sets.len(), 92, "expected 92 early Konami ROM sets");

        let mut seen = HashSet::new();
        let mut parents = 0usize;
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate kearly shortname '{}'", s.shortname);
            assert!(
                drv_ids.contains(s.driver_id),
                "ROM set '{}' references unknown kearly driver '{}'",
                s.shortname,
                s.driver_id
            );
            if s.parent.is_none() {
                parents += 1;
            }
        }
        assert_eq!(parents, 34, "expected 34 parent sets in kearly");
        for s in &sets {
            if let Some(parent) = s.parent {
                assert!(
                    seen.contains(parent),
                    "clone '{}' references unknown parent '{}'",
                    s.shortname,
                    parent
                );
            }
        }
    }

    #[test]
    fn konami1_opcode_decryption_matches_hardware_xor_table() {
        assert_eq!(konami1_decrypt_byte(0x8000, 0x00), 0x22);
        assert_eq!(konami1_decrypt_byte(0x8002, 0x00), 0x82);
        assert_eq!(konami1_decrypt_byte(0x8008, 0x00), 0x28);
        assert_eq!(konami1_decrypt_byte(0x800A, 0x00), 0x88);
        // Decryption is an involution
        for addr in 0x8000u16..0x8010 {
            for val in 0u8..=255 {
                assert_eq!(konami1_decrypt_byte(addr, konami1_decrypt_byte(addr, val)), val);
            }
        }
        let mut cpu = Konami1Cpu::new(true, 0x6000);
        let mut save = StateIo::save();
        cpu.state(&mut save);
        let bytes = save.into_bytes();
        let mut loaded = Konami1Cpu::new(false, 0);
        let mut load = StateIo::load(bytes);
        loaded.state(&mut load);
        assert!(loaded.encrypted);
        assert_eq!(loaded.boundary, 0x6000);
    }

    #[test]
    fn k005849_emits_8_nmis_vblank_irq_and_alternating_firq() {
        let mut chip = K005849::new();
        chip.ctrl_w(4, 0x07); // enable NMI + IRQ + FIRQ
        let mut nmis = 0usize;
        let mut irqs = 0usize;
        let mut firqs_frame0 = 0usize;
        for line in 0..264u16 {
            let ev = chip.step_scanline(line);
            if ev.nmi {
                nmis += 1;
            }
            if ev.irq {
                irqs += 1;
            }
            if ev.firq {
                firqs_frame0 += 1;
            }
        }
        assert_eq!(nmis, 8);
        assert_eq!(irqs, 1);
        assert_eq!(firqs_frame0, 0);
        chip.end_frame();
        let ev_odd = chip.step_scanline(240);
        assert!(ev_odd.firq);
        assert!(ev_odd.irq);
    }
}
