//! Bally Midway MCR 1/2/3/Mono/Scrolling, MCR-68k / Zwackery, and Bally Astrocade
//! arcade board drivers and sound boards.
//!
//! Hardware families included:
//! - `bally_mcr`: Midway MCR-I (`90009`), MCR-II (`90010`), MCR-II/III (`91475`, `91490`),
//!   MCR-III Monoboard (`rampage`, `sarge`, `maxrpm`, `powerdrv`, `stargrds`, `demoderm`),
//!   and MCR-III Scrolling (`spyhunt`, `crater`, `turbotag`)
//! - `bally_mcr68`: Midway MCR-68k (`xenophob`, `spyhunt2`, `blasted`, `archrivl`, `trisport`,
//!   `pigskin`) and Zwackery (`zwackery`)
//! - `bally_astrocde`: Bally Astrocade (`seawolf2`, `ebases`, `spacezap`, `wow`, `gorf`,
//!   `robby`, `profpac`, `demndrgn`, `tenpindx`)

pub mod astrocde;
pub mod astrocde_roms;
pub mod astrocde_sound;
pub mod mcr;
pub mod mcr68;
pub mod mcr68_roms;
pub mod mcr_common;
pub mod mcr_roms;
pub mod sound;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// All arcade board driver factories provided by the Bally Midway module.
static BALLY_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: mcr::DRIVER_ID,
        family_name: "Bally Midway MCR 1/2/3/Mono/Scrolling (Z80 + SSIO/SG/TCS/CSD/SNT)",
        create: mcr::create_driver,
    },
    DriverFactory {
        driver_id: mcr68::DRIVER_ID,
        family_name: "Bally Midway MCR-68k & Zwackery (M68000 + MC6840 + SG/TCS/S11BG/CSD)",
        create: mcr68::create_driver,
    },
    DriverFactory {
        driver_id: astrocde::DRIVER_ID,
        family_name: "Bally Astrocade (Z80 + Magic/Pattern Blitter + Astrocade Sound + Votrax)",
        create: astrocde::create_driver,
    },
];

/// Returns all board driver factories provided by the Bally Midway module.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    BALLY_DRIVERS
}

/// Returns all static ROM set descriptors provided by the Bally Midway module.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut sets = Vec::with_capacity(
        mcr_roms::ROM_SETS.len() + mcr68_roms::ROM_SETS.len() + astrocde_roms::ROM_SETS.len(),
    );
    sets.extend_from_slice(mcr_roms::ROM_SETS);
    sets.extend_from_slice(mcr68_roms::ROM_SETS);
    sets.extend_from_slice(astrocde_roms::ROM_SETS);
    sets
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cab_sched::AudioMixer;

    use super::*;
    use crate::classic_ext::bally::astrocde_sound::{AstrocadeSound, VotraxSc01};
    use crate::classic_ext::bally::mcr_common::{Z80Ctc, encode_49way_axis};
    use crate::classic_ext::bally::mcr68::Ptm6840;
    use crate::classic_ext::bally::sound::{Pia6821, SSIO_DUTY_VOL_Q8, SsioBoard};
    use crate::registry::all_rom_sets;

    #[test]
    fn bally_manifests_have_zero_duplicates_and_zero_external_bios_deps() {
        let bally_drvs = drivers();
        assert_eq!(bally_drvs.len(), 3);
        let drv_ids: HashSet<&str> = bally_drvs.iter().map(|d| d.driver_id).collect();
        assert!(drv_ids.contains(mcr::DRIVER_ID));
        assert!(drv_ids.contains(mcr68::DRIVER_ID));
        assert!(drv_ids.contains(astrocde::DRIVER_ID));

        let bally_sets = rom_sets();
        assert_eq!(bally_sets.len(), 73);

        let mut bally_names = HashSet::new();
        for s in &bally_sets {
            assert!(
                bally_names.insert(s.shortname),
                "duplicate shortname inside bally module: '{}'",
                s.shortname
            );
            assert!(
                drv_ids.contains(s.driver_id),
                "set '{}' references unknown bally driver '{}'",
                s.shortname,
                s.driver_id
            );
            assert!(
                s.bios.is_none(),
                "set '{}' must not require external BIOS '{:?}' (no midssio.zip/votrax.zip)",
                s.shortname,
                s.bios
            );
            for reg in s.regions {
                for entry in reg.entries {
                    assert_ne!(
                        entry.name, "82s123.12d",
                        "set '{}' must not require midssio PROM 82s123.12d",
                        s.shortname
                    );
                }
            }
        }

        for s in &bally_sets {
            if let Some(parent) = s.parent {
                assert!(
                    bally_names.contains(parent),
                    "clone '{}' references unknown parent '{}'",
                    s.shortname,
                    parent
                );
            }
        }

        // Verify zero duplicate shortnames across the entire cab-drivers crate.
        let mut global_names = HashSet::new();
        for s in all_rom_sets() {
            assert!(
                global_names.insert(s.shortname.to_ascii_lowercase()),
                "global duplicate shortname detected: '{}'",
                s.shortname
            );
        }
    }

    #[test]
    fn ssio_duty_volume_table_is_monotonic_with_zero_loudest_and_fifteen_muted() {
        assert_eq!(SSIO_DUTY_VOL_Q8[0], 256);
        assert_eq!(SSIO_DUTY_VOL_Q8[15], 0);
        for w in SSIO_DUTY_VOL_Q8.windows(2) {
            assert!(w[0] > w[1], "duty curve must strictly decrease from 0 to 15");
        }
        // Suspended SSIO board safely steps with zero panic.
        let mut ssio = SsioBoard::new(Vec::new(), true);
        ssio.step_cycles(1000, true);
        assert_eq!(ssio.read_status(), 0);
    }

    #[test]
    fn pia6821_alt_register_mapping_and_ca1_irq_edge_latch_work() {
        let mut pia = Pia6821::new();
        // Configure CRA via write_alt(2) (swaps to reg 1): bit 2 = ORA, bit 1 = rising, bit 0 = IRQ enable.
        pia.write_alt(2, 0x07);
        assert!(!pia.irq_a());
        pia.set_ca1(true);
        assert!(pia.irq_a());
        assert_eq!(pia.read_alt(2) & 0x80, 0x80);
        // Reading Port A clears IRQA1.
        let _ = pia.read_alt(0);
        assert!(!pia.irq_a());
    }

    #[test]
    fn z80_ctc_cascades_channel_zero_to_one_and_vectors_im2() {
        let mut ctc = Z80Ctc::new(true);
        ctc.write(0, 0xE0); // vector base 0xE0
        // Ch 0: timer mode, prescale 16, TC follows, reset
        ctc.write(0, 0x07);
        ctc.write(0, 2);
        // Ch 1: counter mode, IE enabled, rising edge, TC follows, reset
        ctc.write(1, 0xD7);
        ctc.write(1, 1);
        assert!(!ctc.irq_pending());
        ctc.step(32); // 2 * 16 = 32 cycles -> ch 0 expires -> triggers ch 1 -> IRQ
        assert!(ctc.irq_pending());
        assert_eq!(ctc.acknowledge(), 0xE2); // ch 1 vector = 0xE0 | (1 << 1)
        assert!(!ctc.irq_pending());
    }

    #[test]
    fn ptm6840_e_clock_timeout_sets_irq_and_clears_after_status_and_counter_read() {
        let mut ptm = Ptm6840::new();
        // Select CR1 via CR2 bit 0 = 1.
        ptm.write(1, 0x01);
        // Load Timer 1 latch = 5.
        ptm.write(2, 0x00);
        ptm.write(3, 0x05);
        // Enable Timer 1 internal E-clock + IRQ, release global reset (bit 0 = 0).
        ptm.write(0, 0x42);
        assert!(!ptm.irq());
        // 6 E-clocks = 60 M68k cycles causes underflow from 5 -> 0xFFFF.
        ptm.step_m68k_cycles(60);
        assert!(ptm.irq());
        let st = ptm.read(1);
        assert_eq!(st & 0x81, 0x81);
        let _ = ptm.read(2);
        assert!(!ptm.irq());
    }

    #[test]
    fn astrocade_sound_and_votrax_generate_nonzero_audio_and_ar_timing() {
        let mut snd = AstrocadeSound::new();
        snd.begin_frame();
        snd.write(0, 0x20); // master osc
        snd.write(1, 0x10); // tone A
        snd.write(6, 0x0F); // tone A max vol
        snd.step_cycles(30_000, true);
        let mut mixer = AudioMixer::new(44_100);
        mixer.begin_frame(735);
        snd.mix_into(&mut mixer, 256);
        let pcm = mixer.finish_frame(false);
        assert!(pcm.iter().any(|&s| s != 0), "Astrocade sound must produce non-zero PCM");

        let mut votrax = VotraxSc01::new();
        assert!(votrax.request(), "Votrax AR must start HIGH (ready)");
        votrax.begin_frame();
        votrax.write_astrocade(0x20); // phoneme 'A'
        assert!(!votrax.request(), "Votrax AR must drop LOW while speaking");
        votrax.step_cpu_cycles(400_000, true);
        assert!(votrax.request(), "Votrax AR must return HIGH after phoneme completes");
        mixer.begin_frame(735);
        votrax.mix_into(&mut mixer, 256);
        let v_pcm = mixer.finish_frame(false);
        assert!(v_pcm.iter().any(|&s| s != 0), "Votrax SC-01 must synthesize non-zero speech PCM");
    }

    #[test]
    fn williams_49way_encoder_maps_full_range_correctly() {
        assert_eq!(encode_49way_axis(-1.0), 0x7);
        assert_eq!(encode_49way_axis(0.0), 0x0);
        assert_eq!(encode_49way_axis(1.0), 0xF);
    }
}
