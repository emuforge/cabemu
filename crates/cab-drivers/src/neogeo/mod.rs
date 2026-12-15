//! SNK Neo Geo MVS arcade board driver (68000 + Z80 + YM2610 + LSPC2 + built-in
//! `forge-ng-bios` + audited encrypted cartridge ciphers and protections).

mod board;
mod cmc;
mod crypto;
mod manifest;
mod prot;
mod rtc;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

pub use board::NeoGeoBoard;

static NEOGEO_DRIVERS: &[DriverFactory] = &[DriverFactory {
    driver_id: manifest::DRIVER_ID,
    family_name: "SNK Neo Geo MVS",
    create: board::create_driver,
}];

/// Returns all board driver factories provided by the SNK Neo Geo MVS family.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    NEOGEO_DRIVERS
}

/// Returns all parent and clone ROM set manifests provided by the SNK Neo Geo MVS family.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    manifest::ROM_SETS.to_vec()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use forge_state::{StateIo, Stateful};

    use super::*;
    use crate::neogeo::crypto::{DecryptSideData, pcm2_decrypt};
    use crate::neogeo::manifest::{CartScheme, SmaVariant};
    use crate::neogeo::prot::{CartProt, sma_bank_base};
    use crate::neogeo::rtc::Upd4990a;
    use crate::{ArcadeDriver, DriverConfig, FrameInput};

    #[test]
    fn catalog_counts_and_integrity() {
        let sets = rom_sets();
        assert_eq!(sets.len(), 283, "expected 283 Neo Geo MVS ROM sets");

        let parents: HashSet<&str> =
            sets.iter().filter(|s| s.parent.is_none()).map(|s| s.shortname).collect();
        let clones: Vec<&RomSetDesc> =
            sets.iter().filter(|s| s.parent.is_some()).copied().collect();
        assert_eq!(parents.len(), 163, "expected 163 parent sets");
        assert_eq!(clones.len(), 120, "expected 120 clone sets");

        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate shortname: {}", s.shortname);
            assert_eq!(s.driver_id, manifest::DRIVER_ID);
            assert!(s.bios.is_none(), "{} should not require external BIOS", s.shortname);
            if let Some(p) = s.parent {
                assert!(
                    parents.contains(p),
                    "clone {} references unknown parent {}",
                    s.shortname,
                    p
                );
            }
        }
    }

    #[test]
    fn pvc_color_pack_unpack_and_bankswitch() {
        let mut prot = CartProt::from_scheme(
            CartScheme::Pvc(manifest::PvcVariant::Mslug5),
            &DecryptSideData::default(),
        );
        let mut s_rom = Vec::new();
        // Write a 16-bit Neo Geo color ($9ABC) to $2FFFE0 (word offset $FF0).
        assert_eq!(prot.write_word(0x2F_FFE0, 0x9ABC, 0xFFFF, &mut s_rom), None);
        let gb = prot.read_bank_word(0x2F_FFE2, |_| 0, |_| 0).unwrap();
        let sr = prot.read_bank_word(0x2F_FFE4, |_| 0, |_| 0).unwrap();
        // Feed unpacked channels back into pack registers ($2FFFE8 / $2FFFEA).
        prot.write_word(0x2F_FFE8, gb, 0xFFFF, &mut s_rom);
        prot.write_word(0x2F_FFEA, sr, 0xFFFF, &mut s_rom);
        let repacked = prot.read_bank_word(0x2F_FFEC, |_| 0, |_| 0).unwrap();
        assert_eq!(repacked, 0x9ABC);

        // Bankswitch registers at $2FFFF0..$2FFFF3.
        prot.write_word(0x2F_FFF0, 0x2000, 0xFFFF, &mut s_rom);
        let bank = prot.write_word(0x2F_FFF2, 0x8010, 0xFFFF, &mut s_rom);
        assert_eq!(bank, Some(0x10_0000 + ((0x2000u32 >> 8) | (0x8010u32 << 8))));
        // Verify hardware post-masking of $2FFFF0 and $2FFFF2.
        assert_eq!(prot.read_bank_word(0x2F_FFF0, |_| 0, |_| 0), Some(0x20A0));
        assert_eq!(prot.read_bank_word(0x2F_FFF2, |_| 0, |_| 0), Some(0x0010));
    }

    #[test]
    fn sma_rng_and_bankswitch() {
        let mut prot =
            CartProt::from_scheme(CartScheme::Sma(SmaVariant::Kof99), &DecryptSideData::default());
        assert_eq!(prot.read_bank_word(0x2F_E446, |_| 0, |_| 0), Some(0x9A37));
        let r0 = prot.read_bank_word(0x2F_FFF8, |_| 0, |_| 0).unwrap();
        let r1 = prot.read_bank_word(0x2F_FFF8, |_| 0, |_| 0).unwrap();
        assert_eq!(r0, 0x2345);
        assert_ne!(r1, r0);
        assert_eq!(sma_bank_base(SmaVariant::Kof99, 0), 0x10_0000);
        assert_eq!(sma_bank_base(SmaVariant::Garou, 0), 0x10_0000);
        assert_eq!(sma_bank_base(SmaVariant::Mslug3, 0), 0x10_0000);
        assert_eq!(sma_bank_base(SmaVariant::Kof2000, 0), 0x10_0000);
    }

    #[test]
    fn kof98_and_mslugx_protections() {
        let side =
            DecryptSideData { kof98_default: [0x1111, 0x2222], ..DecryptSideData::default() };
        let mut kof98 = CartProt::from_scheme(CartScheme::Kof98, &side);
        let mut s_rom = Vec::new();
        assert_eq!(kof98.read_lo_rom_word(0x00_0100, &[]), Some(0x1111));
        kof98.write_word(0x20_AAAA, 0x0090, 0xFFFF, &mut s_rom);
        assert_eq!(kof98.read_lo_rom_word(0x00_0100, &[]), Some(0x00C2));
        assert_eq!(kof98.read_lo_rom_word(0x00_0102, &[]), Some(0x00FD));
        kof98.write_word(0x20_AAAA, 0x00F0, 0xFFFF, &mut s_rom);
        assert_eq!(kof98.read_lo_rom_word(0x00_0100, &[]), Some(0x4E45));
        assert_eq!(kof98.read_lo_rom_word(0x00_0102, &[]), Some(0x4F2D));

        let mut msx = CartProt::from_scheme(CartScheme::MslugX, &DecryptSideData::default());
        msx.write_word(0x2F_FFEA, 0, 0xFFFF, &mut s_rom);
        msx.write_word(0x2F_FFE2, 0x0001, 0xFFFF, &mut s_rom);
        let b0 = msx.read_bank_word(0x2F_FFE0, |_| 0xA5, |_| 0).unwrap();
        let b1 = msx.read_bank_word(0x2F_FFE0, |_| 0xA5, |_| 0).unwrap();
        assert_eq!((b0, b1), (1, 0));
    }

    #[test]
    fn fatfury2_alpha8921_roundtrip_state() {
        let mut prot = CartProt::from_scheme(CartScheme::FatFury2, &DecryptSideData::default());
        let mut s_rom = Vec::new();
        prot.write_word(0x20_0002, 0x5A3C, 0xFFFF, &mut s_rom);
        let v1 = prot.read_bank_word(0x20_0000, |_| 0, |_| 0).unwrap();
        let mut io = StateIo::save();
        prot.state(&mut io);
        let saved = io.into_bytes();
        prot.write_word(0x20_0000, 0x1234, 0xFFFF, &mut s_rom);
        let mut io = StateIo::load(saved);
        prot.state(&mut io);
        assert!(io.failed().is_none());
        let v2 = prot.read_bank_word(0x20_0000, |_| 0, |_| 0).unwrap();
        assert_eq!(v1, v2);
    }

    #[test]
    fn pcm2_decrypt_is_involution() {
        let orig: Vec<u8> = (0..64u8).collect();
        let mut buf = orig.clone();
        pcm2_decrypt(&mut buf, 8);
        assert_ne!(buf, orig);
        pcm2_decrypt(&mut buf, 8);
        assert_eq!(buf, orig);
    }

    #[test]
    fn rtc_advances_deterministically() {
        let mut rtc = Upd4990a::new();
        for _ in 0..60 {
            rtc.step_frame();
        }
        assert_eq!(rtc.bcd_calendar()[6], 0x01);
    }

    #[test]
    fn synthetic_mvs_boot_and_savestate_determinism() {
        // Minimal valid Neo Geo MVS P-ROM header (1 MiB) that idles in VBlank wait.
        let mut p_rom = vec![0u8; 0x10_0000];
        p_rom[0x100..0x108].copy_from_slice(b"NEO-GEO\0");
        // NGH number $0001
        p_rom[0x108] = 0x00;
        p_rom[0x109] = 0x01;
        // Eyecatcher flag = 1 (skip BIOS eyecatcher), jump straight to USER ($000122)
        p_rom[0x114] = 0x01;
        // USER entry at $000122: kick watchdog and jump back to BIOS_SYSTEM_RETURN ($C00444)
        //   4A 39 00 30 00 01   TST.B $300001 (or write $300001)
        //   4E F9 00 C0 04 44   JMP $00C00444
        let stub: [u8; 12] = [
            0x42, 0x39, 0x00, 0x30, 0x00, 0x01, // CLR.B $00300001 (watchdog kick)
            0x4E, 0xF9, 0x00, 0xC0, 0x04, 0x44, // JMP $00C00444 (SYSTEM_RETURN)
        ];
        p_rom[0x122..0x12E].copy_from_slice(&stub);
        // VBlank handler at $000068: ack VBlank IRQ ($3C000C = $0004) + RTE
        let vbl: [u8; 10] = [
            0x33, 0xFC, 0x00, 0x04, 0x00, 0x3C, 0x00, 0x0C, // MOVE.W #4,$003C000C
            0x4E, 0x73, // RTE
        ];
        p_rom[0x200..0x20A].copy_from_slice(&vbl);
        p_rom[0x68..0x6C].copy_from_slice(&0x0000_0200u32.to_be_bytes());
        // Dummy pointers for Soft DIPs at $0116/$011A/$011E -> $000300
        for &ptr_off in &[0x116usize, 0x11A, 0x11E] {
            p_rom[ptr_off..ptr_off + 4].copy_from_slice(&0x0000_0300u32.to_be_bytes());
        }

        static SYNTH_REGIONS: [cab_rom::RomRegionDesc; 1] = [cab_rom::RomRegionDesc {
            name: "maincpu",
            total_size: 0x10_0000,
            fill_byte: 0,
            entries: &[cab_rom::RomEntry {
                name: "synth.p1",
                size: 0x10_0000,
                crc32: 0,
                offset: 0,
                flags: cab_rom::RomFlags::NONE,
            }],
        }];
        static SYNTH_DESC: RomSetDesc = RomSetDesc {
            shortname: "ngsynth",
            parent: None,
            bios: None,
            description: "Synthetic Neo Geo MVS Test",
            year: "2026",
            manufacturer: "emuforge",
            driver_id: manifest::DRIVER_ID,
            screen: manifest::MVS_SCREEN,
            players: 2,
            buttons: 4,
            uses_pointer: false,
            uses_analog: false,
            regions: &SYNTH_REGIONS,
        };
        let zip = cab_rom::build_stored_zip(&[("synth.p1", &p_rom)]);
        let loaded = cab_rom::load_rom_set(&SYNTH_DESC, &zip, &cab_rom::EmptyRomSource).unwrap();

        let mut board = NeoGeoBoard::new(&loaded, &DriverConfig::default()).unwrap();
        let input = FrameInput::default();
        for _ in 0..10 {
            board.step_frame(&input, true, true);
        }

        let mut io = StateIo::save();
        board.state(&mut io);
        let snapshot = io.into_bytes();

        for _ in 0..5 {
            board.step_frame(&input, true, true);
        }
        let fb_a = board.video_frame().rgba.to_vec();
        let audio_a = board.audio_samples().to_vec();
        let ram_a = board.system_ram().unwrap().to_vec();

        let mut io = StateIo::load(snapshot);
        board.state(&mut io);
        assert!(io.failed().is_none());

        for _ in 0..5 {
            board.step_frame(&input, true, true);
        }
        let fb_b = board.video_frame().rgba.to_vec();
        let audio_b = board.audio_samples().to_vec();
        let ram_b = board.system_ram().unwrap().to_vec();

        assert_eq!(fb_a, fb_b, "framebuffer diverged after savestate reload");
        assert_eq!(audio_a, audio_b, "audio diverged after savestate reload");
        assert_eq!(ram_a, ram_b, "work RAM diverged after savestate reload");
        assert!(!audio_a.is_empty(), "expected non-empty YM2610 audio buffer");
    }
}
