//! Wave 4 Midway TMS34010/34020 (Y/T/W/X-Unit), Exidy 440, and ArtMagic arcade boards.
//!
//! All hardware models and ROM manifests in this module are derived exclusively from
//! audited MAME `mame0289` (`BSD-3-Clause`) sources:
//! - `midyunit` (`williams/midyunit.cpp`, 54 sets: 9 parents + 45 clones)
//! - `midtunit` (`williams/midtunit.cpp`, 29 sets: 5 parents + 24 clones)
//! - `midwunit` (`williams/midwunit.cpp`, 25 sets: 6 parents + 19 clones)
//! - `midxunit` (`williams/midxunit.cpp`, 3 sets: 1 parent + 2 clones)
//! - `exidy440` (`exidy/exidy440.cpp`, 15 sets: 11 parents + 4 clones)
//! - `artmagic` (`misc/artmagic.cpp`, 6 sets: 3 parents + 3 clones)
//! - `kinst` (`rare/kinst.cpp`, 11 sets: 2 parents + 9 clones, one per boot ROM revision)

#![forbid(unsafe_code)]

use cab_rom::{RomSetDesc, SetDisks};

use crate::registry::DriverFactory;

pub mod artmagic;
pub mod dcs;
pub mod dma2;
pub mod exidy440;
mod exidy440_manifest;
pub mod kinst;
mod kinst_manifest;
pub mod midtunit;
mod midtunit_manifest;
pub mod midway_pic;
pub mod midwunit;
mod midwunit_manifest;
pub mod midxunit;
pub mod midyunit;
mod midyunit_manifest;
pub mod williams_sound;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: midyunit::DRIVER_ID,
        family_name: "Williams / Midway Y-Unit & Z-Unit",
        create: midyunit::create_driver,
    },
    DriverFactory {
        driver_id: midtunit::DRIVER_ID,
        family_name: "Midway T-Unit",
        create: midtunit::create_driver,
    },
    DriverFactory {
        driver_id: midwunit::DRIVER_ID,
        family_name: "Midway Wolf-Unit",
        create: midwunit::create_driver,
    },
    DriverFactory {
        driver_id: midxunit::DRIVER_ID,
        family_name: "Midway X-Unit",
        create: midxunit::create_driver,
    },
    DriverFactory {
        driver_id: exidy440::EXIDY_ID,
        family_name: "Exidy 440 System",
        create: exidy440::create_driver,
    },
    DriverFactory {
        driver_id: artmagic::DRIVER_ID,
        family_name: "Art & Magic 68000 + TMS34010",
        create: artmagic::create_driver,
    },
    DriverFactory {
        driver_id: kinst::DRIVER_ID,
        family_name: kinst::FAMILY_NAME,
        create: kinst::create_driver,
    },
];

/// Returns all registered board driver factories in this family.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// The disks (CHDs) of this family's sets.
#[must_use]
pub fn disk_sets() -> Vec<&'static SetDisks> {
    kinst_manifest::DISK_SETS.iter().collect()
}

/// Returns all static ROM set descriptors in this family.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::with_capacity(143);
    out.extend(midyunit::ROM_SETS.iter());
    out.extend_from_slice(midtunit::ROM_SETS);
    out.extend_from_slice(midwunit::ROM_SETS);
    out.extend_from_slice(midxunit::ROM_SETS);
    out.extend_from_slice(exidy440::EXIDY_SETS);
    out.extend_from_slice(artmagic::ROM_SETS);
    out.extend_from_slice(kinst::ROM_SETS);
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cab_rom::{
        EmptyRomSource, LoadedRomSet, RomEntry, RomFlags, RomRegionDesc, RomSetDesc,
        build_stored_zip, load_rom_set,
    };
    use forge_state::{StateIo, Stateful};

    use crate::{ArcadeDriver, DriverConfig, FrameInput};

    use super::dcs::{DcsBoard, DcsVariant};
    use super::dma2::{Dma2Variant, MidwayDma2};
    use super::midway_pic::{MidwaySerialPic, PicWiring};
    use super::williams_sound::{WilliamsSound, WilliamsSoundKind};
    use super::{drivers, rom_sets};

    fn synthetic_rom_set(desc: &'static RomSetDesc) -> LoadedRomSet {
        // Build a synthetic descriptor with identical shortname/driver_id/screen/region names
        // and compact zero-CRC entries so `load_rom_set` runs cleanly and quickly in tests.
        let mut reg_descs = Vec::new();
        let mut files: Vec<(String, Vec<u8>)> = Vec::new();
        for (i, reg) in desc.regions.iter().enumerate() {
            let fname = format!("r{i}.bin");
            let sample_len = reg.total_size.clamp(16, 0x4000);
            let mut buf = vec![reg.fill_byte; sample_len];
            for (j, b) in buf.iter_mut().take(32).enumerate() {
                *b = ((j * 17 + 3) & 0xFF) as u8;
            }
            files.push((fname.clone(), buf));
            let name_static: &'static str = Box::leak(fname.into_boxed_str());
            let entries: &'static [RomEntry] = Box::leak(
                vec![RomEntry {
                    name: name_static,
                    size: sample_len,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }]
                .into_boxed_slice(),
            );
            reg_descs.push(RomRegionDesc {
                name: reg.name,
                total_size: reg.total_size.min(0x20_0000),
                fill_byte: reg.fill_byte,
                entries,
            });
        }
        let syn_desc: &'static RomSetDesc = Box::leak(Box::new(RomSetDesc {
            regions: Box::leak(reg_descs.into_boxed_slice()),
            ..*desc
        }));
        let refs: Vec<(&str, &[u8])> =
            files.iter().map(|(n, d)| (n.as_str(), d.as_slice())).collect();
        let zip = build_stored_zip(&refs);
        load_rom_set(syn_desc, &zip, &EmptyRomSource).expect("synthetic rom set must load")
    }

    fn save_bytes(driver: &mut dyn ArcadeDriver) -> Vec<u8> {
        let mut io = StateIo::save();
        driver.state(&mut io);
        assert!(io.failed().is_none(), "savestate save failed: {:?}", io.failed());
        io.into_bytes()
    }

    fn load_bytes(driver: &mut dyn ArcadeDriver, data: &[u8]) {
        let mut io = StateIo::load(data.to_vec());
        driver.state(&mut io);
        assert!(io.failed().is_none(), "savestate load failed: {:?}", io.failed());
    }

    #[test]
    fn catalog_integrity_and_counts() {
        let drvs = drivers();
        let sets = rom_sets();
        assert_eq!(drvs.len(), 7);
        assert_eq!(sets.len(), 143);

        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), 7);

        let mut shortnames = HashSet::new();
        let mut parents = 0usize;
        let mut clones = 0usize;
        for set in &sets {
            assert!(shortnames.insert(set.shortname), "duplicate shortname '{}'", set.shortname);
            assert!(
                drv_ids.contains(set.driver_id),
                "unknown driver_id '{}' on '{}'",
                set.driver_id,
                set.shortname
            );
            assert!(set.screen.width > 0 && set.screen.height > 0);
            assert!(set.screen.refresh_hz > 30.0 && set.screen.refresh_hz < 120.0);
            if set.parent.is_some() {
                clones += 1;
            } else {
                parents += 1;
            }
            for reg in set.regions {
                assert!(reg.total_size > 0, "empty region '{}' in '{}'", reg.name, set.shortname);
                for entry in reg.entries {
                    let stride = if entry.flags.contains(RomFlags::SKIP_3) {
                        4
                    } else if entry.flags.contains(RomFlags::SKIP_1)
                        || entry.flags.contains(RomFlags::GROUP_2_SKIP_2)
                    {
                        2
                    } else {
                        1
                    };
                    let span = entry.offset + entry.size * stride;
                    // For SKIP_1 / SKIP_3 interleaved entries on odd byte offset (e.g. offset=1),
                    // the final written byte sits at `offset + (size - 1) * stride`, so check last byte.
                    let last = if entry.size == 0 {
                        entry.offset
                    } else {
                        entry.offset + (entry.size - 1) * stride
                    };
                    assert!(
                        last < reg.total_size && span <= reg.total_size + stride,
                        "ROM '{}' out of bounds in '{}::{}' (offset={:#x}, size={:#x}, total={:#x})",
                        entry.name,
                        set.shortname,
                        reg.name,
                        entry.offset,
                        entry.size,
                        reg.total_size
                    );
                }
            }
        }
        assert_eq!(parents, 37);
        assert_eq!(clones, 106);

        // Every clone's parent must exist in our catalog (including midyunit MK clones -> midtunit "mk").
        for set in &sets {
            if let Some(p) = set.parent {
                assert!(
                    shortnames.contains(p),
                    "missing parent '{}' for clone '{}'",
                    p,
                    set.shortname
                );
            }
        }
    }

    #[test]
    fn midway_pic_serial_sim_and_emulated_roundtrip() {
        let mut pic = MidwaySerialPic::new_serial_sim(528, 95);
        pic.reset();
        // Send reset command (0x00) and read serial bytes via command 0x0D..0x0F.
        pic.write(0x00);
        assert_eq!(pic.status_r() & 1, 0);
        pic.write(0x0D);
        let b0 = pic.read();
        pic.write(0x0E);
        let b1 = pic.read();
        // Serial number bytes should be deterministic across resets.
        let buf = {
            let mut io = StateIo::save();
            pic.state(&mut io);
            assert!(io.failed().is_none());
            io.into_bytes()
        };
        let mut pic2 = MidwaySerialPic::new_serial_sim(528, 95);
        {
            let mut io = StateIo::load(buf);
            pic2.state(&mut io);
            assert!(io.failed().is_none());
        }
        pic.reset();
        pic.write(0x00);
        pic.write(0x0D);
        assert_eq!(pic.read(), b0);
        pic.write(0x0E);
        assert_eq!(pic.read(), b1);

        // Emulated PIC16C57 construction & step with synthetic ROM.
        let rom = vec![0x00u8; 0x1000];
        let mut emu_pic = MidwaySerialPic::new_emulated(&rom, PicWiring::WolfUnit);
        emu_pic.reset();
        emu_pic.write(0x00);
        emu_pic.step_cycles(100);
        let _ = emu_pic.read();
    }

    #[test]
    fn dcs_board_boot_and_state_roundtrip() {
        let mut rom = vec![0u8; 0x10_0000];
        // Boot header length = 1 page (word 3 = 0 -> 1*256 instructions).
        rom[3] = 0x00;
        let mut dcs = DcsBoard::new(DcsVariant::Dcs8k, rom);
        dcs.reset_w(false);
        dcs.reset_w(true);
        dcs.data_w(0x1234);
        assert_eq!(dcs.control_r() & 0x0800, 0);
        dcs.begin_frame();
        dcs.run_cycles(20_000, true);
        let buf = {
            let mut io = StateIo::save();
            dcs.state(&mut io);
            assert!(io.failed().is_none());
            io.into_bytes()
        };
        let mut dcs2 = DcsBoard::new(DcsVariant::Dcs8k, vec![0u8; 0x10_0000]);
        {
            let mut io = StateIo::load(buf);
            dcs2.state(&mut io);
            assert!(io.failed().is_none());
        }
    }

    #[test]
    fn dcs_irq2_delivers_each_host_byte_once() {
        let mut rom = vec![0u8; 0x4000];
        // Boot header pagelen = (7 + 1) * 8 = 64 words.
        rom[3 * 2] = 7;
        let mut put_op = |idx: usize, op: u32| {
            let base = idx * 4 * 2;
            rom[base] = ((op >> 16) & 0xFF) as u8;
            rom[base + 2] = ((op >> 8) & 0xFF) as u8;
            rom[base + 4] = (op & 0xFF) as u8;
        };

        // 0x0000: JUMP 0x0020 (TRUE)
        put_op(0x00, 0x18_020F);
        // 0x0004 (IRQ2 vector):
        //   AX0 = DM(0x3400)  -> read input latch & auto-ack IRQ2
        //   AR = AY0 + 1      -> count ISR invocations
        //   AY0 = AR
        //   DM(0x3400) = AY0  -> publish count to output latch
        //   RTI
        put_op(0x04, 0x83_4000);
        put_op(0x05, 0x22_200F);
        put_op(0x06, 0x0D_004A);
        put_op(0x07, 0x93_4004);
        put_op(0x08, 0x0A_001F);

        // 0x0020 (main):
        //   AY0 = 0
        //   IMASK = IRQ2
        //   IDLE; JUMP 0x0022
        let irq2_mask = u32::from(forge_adsp21xx::imask::IRQ2);
        put_op(0x20, 0x40_0004);
        put_op(0x21, 0x3C_0003 | (irq2_mask << 4));
        put_op(0x22, 0x02_8000);
        put_op(0x23, 0x18_022F);

        let mut dcs = DcsBoard::new(DcsVariant::Dcs2k, rom);
        // Host writes while held in reset must be ignored.
        dcs.reset_w(false);
        dcs.data_w(0x00FF);
        assert!(!dcs.is_input_full());

        // Release reset and let main reach IDLE with IRQ2 enabled.
        dcs.reset_w(true);
        dcs.run_cycles(64, false);
        assert!(!dcs.is_output_full());

        // Send byte 1 and run a large 512-cycle burst: level-sensitive IRQ2 must fire ONCE.
        dcs.data_w(0x00AA);
        assert!(dcs.is_input_full());
        dcs.run_cycles(512, false);
        assert!(!dcs.is_input_full());
        assert!(dcs.is_output_full());
        assert_eq!(dcs.data_r(), 1);

        // Send byte 2: count must advance to exactly 2.
        dcs.data_w(0x00BB);
        dcs.run_cycles(512, false);
        assert!(!dcs.is_input_full());
        assert_eq!(dcs.data_r(), 2);
    }

    #[test]
    fn dma2_blitter_color_and_copy_and_palette() {
        let mut dma = MidwayDma2::new(Dma2Variant::WUnit, true, 50_000_000);
        dma.reset();
        dma.write_palette(0x0001, 0x7C00); // Pure red in xRGB555
        dma.write_control(0x8000); // Clear autoerase / enable normal mode
        // Open clip window (CONFIG bit 5 = 0 -> LEFT/RIGHT clip, bit 5 = 1 -> TOP/BOT clip).
        let gfx = vec![0x01u8; 0x1000];
        dma.write_dma(15, 0x0000, &gfx); // CONFIG: bank 0 (L/R clip)
        dma.write_dma(12, 0, &gfx); // LEFTCLIP = 0
        dma.write_dma(13, 511, &gfx); // RIGHTCLIP = 511
        dma.write_dma(15, 0x0020, &gfx); // CONFIG: bank 1 (T/B clip)
        dma.write_dma(12, 0, &gfx); // TOPCLIP = 0
        dma.write_dma(13, 511, &gfx); // BOTCLIP = 511
        // Constant fill 4x2 rectangle at (10, 20) with color 1, palette 0.
        dma.write_dma(0, 0x0000, &gfx); // LRSKIP = 0
        dma.write_dma(2, 0x0000, &gfx); // OFFSETLO = 0
        dma.write_dma(3, 0x0000, &gfx); // OFFSETHI = 0
        dma.write_dma(4, 10, &gfx); // XSTART = 10
        dma.write_dma(5, 20, &gfx); // YSTART = 20
        dma.write_dma(6, 4, &gfx); // WIDTH = 4
        dma.write_dma(7, 2, &gfx); // HEIGHT = 2
        dma.write_dma(8, 0x0000, &gfx); // PALETTE = 0
        dma.write_dma(9, 0x0001, &gfx); // COLOR = 1
        dma.write_dma(10, 0x0100, &gfx); // SCALE_X = 1.0
        dma.write_dma(11, 0x0100, &gfx); // SCALE_Y = 1.0
        dma.write_dma(1, 0x800C, &gfx); // COMMAND = trigger constant fill
        // `read_vram_data(word_off)` returns 2 pixels per 16-bit word: even X in low byte, odd X in high byte.
        assert_eq!(dma.read_vram_data((20 * 512 + 10) / 2) & 0xFF, 1);
        assert_eq!(dma.read_vram_data((21 * 512 + 13) / 2) >> 8, 1);
        assert!(dma.step_cycles(10_000));
        assert!(dma.dma_irq());
    }

    #[test]
    fn williams_sound_variants_and_hidden_ram() {
        for kind in [WilliamsSoundKind::Cvsd, WilliamsSoundKind::Narc, WilliamsSoundKind::Adpcm] {
            let rom0 = vec![0x12u8; 0x9_0000];
            let rom1 =
                if kind == WilliamsSoundKind::Narc { vec![0x12u8; 0x9_0000] } else { Vec::new() };
            let oki =
                if kind == WilliamsSoundKind::Adpcm { vec![0x00u8; 0x10_0000] } else { Vec::new() };
            let mut snd = WilliamsSound::new(kind, rom0, rom1, oki);
            snd.set_hidden_ram(0x9EAF, 0x9ED9, kind == WilliamsSoundKind::Cvsd);
            snd.write(0x0005);
            snd.step_cycles(1000, 44_100, 16);
            let buf = {
                let mut io = StateIo::save();
                snd.state(&mut io);
                assert!(io.failed().is_none());
                io.into_bytes()
            };
            let mut io = StateIo::load(buf);
            snd.state(&mut io);
            assert!(io.failed().is_none());
        }
    }

    #[test]
    fn all_six_drivers_smoke_and_savestate_determinism() {
        let representative_sets = [
            "narc",     // midyunit (Z-Unit 8bpp + NARC sound)
            "trog",     // midyunit (Y-Unit 4bpp + CVSD small)
            "term2",    // midyunit (Y-Unit 6bpp + ADPCM + light-gun)
            "mk",       // midtunit (ADPCM)
            "mk2",      // midtunit (DCS)
            "mk3",      // midwunit (Wolf-Unit + DCS + PIC)
            "revx",     // midxunit (X-Unit TMS34020 + DCS + PIC)
            "crossbow", // exidy440 (dual 6809 + 4-ch HC55516)
            "ultennis", // artmagic (68000 + TMS34010 host + OKI6295)
        ];

        let all = rom_sets();
        let cfg = DriverConfig::default();
        let input = FrameInput::default();

        for short in representative_sets {
            let desc = all
                .iter()
                .copied()
                .find(|d| d.shortname == short)
                .unwrap_or_else(|| panic!("missing set '{short}'"));
            let loaded = synthetic_rom_set(desc);
            let mut drv = crate::registry::create_driver(&loaded, &cfg)
                .unwrap_or_else(|e| panic!("failed to create '{short}': {e}"));

            // Step 2 frames, snapshot, step 2 more frames.
            drv.step_frame(&input, true, true);
            drv.step_frame(&input, true, true);
            let snap = save_bytes(drv.as_mut());

            drv.step_frame(&input, true, true);
            drv.step_frame(&input, true, true);
            let fb_a = drv.video_frame().rgba.to_vec();
            let aud_a = drv.audio_samples().to_vec();
            let ram_a = drv.system_ram_words().map(<[u16]>::to_vec);
            let nv_a = drv.nvram().map(<[u8]>::to_vec);

            // Restore snapshot and replay the exact same 2 frames: must match bit-for-bit.
            load_bytes(drv.as_mut(), &snap);
            drv.step_frame(&input, true, true);
            drv.step_frame(&input, true, true);
            let fb_b = drv.video_frame().rgba.to_vec();
            let aud_b = drv.audio_samples().to_vec();
            let ram_b = drv.system_ram_words().map(<[u16]>::to_vec);
            let nv_b = drv.nvram().map(<[u8]>::to_vec);
            let end_b = save_bytes(drv.as_mut());

            assert_eq!(fb_a, fb_b, "video mismatch after savestate restore on '{short}'");
            assert_eq!(aud_a, aud_b, "audio mismatch after savestate restore on '{short}'");
            assert_eq!(ram_a, ram_b, "RAM mismatch after savestate restore on '{short}'");
            assert_eq!(nv_a, nv_b, "NVRAM mismatch after savestate restore on '{short}'");

            // Restore snapshot a second time and verify full savestate byte-for-byte determinism.
            load_bytes(drv.as_mut(), &snap);
            drv.step_frame(&input, true, true);
            drv.step_frame(&input, true, true);
            let end_c = save_bytes(drv.as_mut());
            assert_eq!(end_b, end_c, "savestate bytes diverged on '{short}'");
        }
    }
}
