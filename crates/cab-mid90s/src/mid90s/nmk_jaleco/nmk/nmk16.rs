//! NMK16, UPL, Power Instinct, and Afega 68000 arcade board family driver (101 ROM sets).
//!
//! Hardware architecture, memory maps, NMK004 TLCS-90 sound MCU, NMK110/113/215 protection MCUs,
//! NMK214 GFX descramblers, NMK112 OKI6295 bank switcher, NMK_IRQ PROM timing, and 16-bit sprite
//! rendering are derived from audited MAME `mame0289` (`src/mame/nmk/nmk16.cpp`,
//! `src/mame/nmk/nmk16.h`, `src/mame/nmk/nmk16_v.cpp`, `src/mame/nmk/nmk16spr.cpp`,
//! `src/mame/nmk/nmk004.cpp`, `src/mame/nmk/nmk214.cpp`, `src/mame/nmk/nmk_irq.cpp`,
//! `src/mame/shared/seibusound.cpp`, and `src/devices/machine/nmk112.cpp`, `BSD-3-Clause`).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, MSM6295, OPL, YM2151, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m6805::{Bus as M6805Bus, Cpu as M6805Cpu, Model as M6805Model, port as m6805_port};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_tlcs90::{Bus as TlcsBus, Cpu as TlcsCpu, Model as TlcsModel};
use forge_ym2151::Ym2151;
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

use super::chips::{
    Nmk004, Nmk112, NmkIrq, NmkProtMcu, NmkSpriteConfig, OkiBankMode, OkiBanked, ProtHost,
    ProtMcuKind, SeibuAudio, SpriteExtMode, draw_nmk_sprites, nmk_palette_rgba, tile_8x8_4bpp_lsb,
    tile_8x8_4bpp_msb, tile_16x16_4bpp_lsb, tile_16x16_4bpp_msb, tile_16x16_8bpp_afega,
};
use super::nmk16_roms::{Nmk16Init, Nmk16InputKind, Nmk16Machine, Nmk16Spec, nmk16_spec_for};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Instantiates an NMK16 / UPL / Power Instinct / Afega driver for `rom_set`.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Nmk16Driver::new(rom_set, config)?))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MemLayout {
    Standard08,
    Acrobatm,
    Tdragon,
    Macross2,
    Powerins,
    Afega,
    Firehawk,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VideoMode {
    Macross,
    Bioship,
    Strahl,
    Macross2,
    Gunnail,
    Bjtwin,
    Powerins,
    Powerinsc,
    Manybloc,
    Tharrier,
    Afega,
    Redhawki,
    Redhawkb,
    Grdnstrm,
    Popspops,
    Firehawk,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AudioArch {
    Nmk004 {
        mcu_hz: u32,
        ym_hz: u32,
        oki_hz: u32,
        invert_nmi: bool,
    },
    Z80Macross2 {
        z80_hz: u32,
        ym_hz: u32,
        oki_hz: u32,
        has_ym: bool,
        has_oki0: bool,
        fake_ym_irq_hz: u32,
        banked_rom: bool,
    },
    TlcsRaphero,
    DirectDualOkiNmk112 {
        oki_hz: u32,
    },
    DirectSingleOki {
        oki_hz: u32,
        mode: OkiBankMode,
    },
    Z80Tharrier {
        z80_hz: u32,
        ym_hz: u32,
        oki_hz: u32,
        banked_oki: bool,
    },
    Z80Ssmissin {
        z80_hz: u32,
        oki_hz: u32,
        oki_base_offset: usize,
    },
    Z80Gunnailb {
        z80_hz: u32,
        ym_hz: u32,
        oki_hz: u32,
        opl2: bool,
    },
    Seibu {
        z80_hz: u32,
        ym_hz: u32,
        oki_hz: u32,
    },
    Z80AfegaYm2151,
    Z80AfegaDualOki,
}

struct BoardParams {
    m68k_hz: u32,
    mem: MemLayout,
    video: VideoMode,
    audio: AudioArch,
    prot: ProtMcuKind,
    total_lines: u32,
    vis_min_x: i32,
    vis_min_y: i32,
    vis_width: i32,
    vis_height: i32,
    flip_screen_w: i32,
    flip_screen_h: i32,
    scrolldx: i32,
    videoshift: i32,
    spr_xmask: i32,
    spr_ymask: i32,
    spr_max_clock: u32,
    spr_color_mask: usize,
    spr_color_base: usize,
    spr_ext: SpriteExtMode,
    spr_lsb: bool,
    fg_color_base: usize,
    bg_color_base: usize,
    bg2_color_base: usize,
    pal_entries: usize,
    sprdma_base: usize,
    single_spr_buf: bool,
    strange_mainram: bool,
    swapped_mainram: bool,
    use_prom_irq: bool,
    vandyke_flip_inv: bool,
    has_68705: bool,
}

fn params_for(machine: Nmk16Machine) -> BoardParams {
    let mut p = BoardParams {
        m68k_hz: 10_000_000,
        mem: MemLayout::Standard08,
        video: VideoMode::Macross,
        audio: AudioArch::Nmk004 {
            mcu_hz: 8_000_000,
            ym_hz: 1_500_000,
            oki_hz: 4_000_000,
            invert_nmi: false,
        },
        prot: ProtMcuKind::None,
        total_lines: 278,
        vis_min_x: 92,
        vis_min_y: 16,
        vis_width: 256,
        vis_height: 224,
        flip_screen_w: 92 + 348,
        flip_screen_h: 16 + 240,
        scrolldx: 92,
        videoshift: 92,
        spr_xmask: 0x1FF,
        spr_ymask: 0x1FF,
        spr_max_clock: 384 * 263,
        spr_color_mask: 0x0F,
        spr_color_base: 0x100,
        spr_ext: SpriteExtMode::None,
        spr_lsb: false,
        fg_color_base: 0x200,
        bg_color_base: 0x000,
        bg2_color_base: 0x000,
        pal_entries: 1024,
        sprdma_base: 0x8000,
        single_spr_buf: false,
        strange_mainram: false,
        swapped_mainram: false,
        use_prom_irq: true,
        vandyke_flip_inv: false,
        has_68705: false,
    };

    let set_hires = |p: &mut BoardParams| {
        p.vis_min_x = 28;
        p.vis_width = 384;
        p.flip_screen_w = 28 + 412;
        p.scrolldx = 28 + 64;
        p.videoshift = 28 + 64;
        p.spr_max_clock = 512 * 263;
    };
    let set_midres = |p: &mut BoardParams| {
        p.vis_min_x = 60;
        p.vis_width = 320;
        p.flip_screen_w = 60 + 380;
        p.scrolldx = 60 + 32;
        p.videoshift = 60 + 32;
        p.spr_xmask = 0x3FF;
        p.spr_ymask = 0x3FF;
        p.spr_max_clock = 448 * 263;
    };

    match machine {
        Nmk16Machine::MacrossProt => {
            p.prot = ProtMcuKind::Nmk215;
            p.strange_mainram = true;
        }
        Nmk16Machine::Blkheart => {
            p.m68k_hz = 8_000_000;
            p.strange_mainram = true;
        }
        Nmk16Machine::Macrossbl => {
            p.m68k_hz = 8_000_000;
            p.use_prom_irq = false;
            p.pal_entries = 768;
            p.audio = AudioArch::Seibu { z80_hz: 4_000_000, ym_hz: 4_000_000, oki_hz: 1_000_000 };
        }
        Nmk16Machine::GunnailProt => {
            set_hires(&mut p);
            p.video = VideoMode::Gunnail;
            p.prot = ProtMcuKind::Nmk215;
        }
        Nmk16Machine::Gunnailb => {
            set_hires(&mut p);
            p.video = VideoMode::Gunnail;
            p.use_prom_irq = false;
            p.audio = AudioArch::Z80Gunnailb {
                z80_hz: 6_000_000,
                ym_hz: 1_500_000,
                oki_hz: 3_000_000,
                opl2: false,
            };
        }
        Nmk16Machine::Tomagic => {
            set_hires(&mut p);
            p.m68k_hz = 12_000_000;
            p.video = VideoMode::Gunnail;
            p.use_prom_irq = false;
            p.audio = AudioArch::Z80Gunnailb {
                z80_hz: 3_000_000,
                ym_hz: 3_000_000,
                oki_hz: 3_000_000,
                opl2: true,
            };
        }
        Nmk16Machine::Bjtwin | Nmk16Machine::BjtwinProt | Nmk16Machine::Cactus => {
            set_hires(&mut p);
            p.video = VideoMode::Bjtwin;
            p.fg_color_base = 0x000;
            p.bg_color_base = 0x000;
            p.single_spr_buf = true;
            p.audio = AudioArch::DirectDualOkiNmk112 { oki_hz: 4_000_000 };
            if machine == Nmk16Machine::BjtwinProt {
                p.prot = ProtMcuKind::Nmk215;
            } else if machine == Nmk16Machine::Cactus {
                p.use_prom_irq = false;
            }
        }
        Nmk16Machine::Macross2 => {
            set_hires(&mut p);
            p.mem = MemLayout::Macross2;
            p.video = VideoMode::Macross2;
            p.fg_color_base = 0x300;
            p.spr_color_mask = 0x1F;
            p.audio = AudioArch::Z80Macross2 {
                z80_hz: 4_000_000,
                ym_hz: 1_500_000,
                oki_hz: 4_000_000,
                has_ym: true,
                has_oki0: true,
                fake_ym_irq_hz: 0,
                banked_rom: true,
            };
        }
        Nmk16Machine::Tdragon2 => {
            set_hires(&mut p);
            p.mem = MemLayout::Macross2;
            p.video = VideoMode::Macross2;
            p.fg_color_base = 0x300;
            p.spr_color_mask = 0x1F;
            p.swapped_mainram = true;
            p.audio = AudioArch::Z80Macross2 {
                z80_hz: 4_000_000,
                ym_hz: 1_500_000,
                oki_hz: 4_000_000,
                has_ym: true,
                has_oki0: true,
                fake_ym_irq_hz: 0,
                banked_rom: true,
            };
        }
        Nmk16Machine::Tdragon3h => {
            set_hires(&mut p);
            p.m68k_hz = 12_000_000;
            p.mem = MemLayout::Macross2;
            p.video = VideoMode::Macross2;
            p.fg_color_base = 0x300;
            p.spr_color_mask = 0x1F;
            p.swapped_mainram = true;
            p.audio = AudioArch::Z80Macross2 {
                z80_hz: 4_000_000,
                ym_hz: 1_500_000,
                oki_hz: 4_000_000,
                has_ym: false,
                has_oki0: false,
                fake_ym_irq_hz: 0,
                banked_rom: true,
            };
        }
        Nmk16Machine::Raphero => {
            set_hires(&mut p);
            p.m68k_hz = 14_000_000;
            p.mem = MemLayout::Macross2;
            p.video = VideoMode::Gunnail;
            p.fg_color_base = 0x300;
            p.spr_color_mask = 0x1F;
            p.swapped_mainram = true;
            p.audio = AudioArch::TlcsRaphero;
        }
        Nmk16Machine::Hachamf | Nmk16Machine::HachamfProt => {
            if machine == Nmk16Machine::HachamfProt {
                p.prot = ProtMcuKind::Tmp91640 { port7_val: 0x0C };
            }
        }
        Nmk16Machine::Hachamfb2 => {
            p.m68k_hz = 8_000_000;
            p.use_prom_irq = false;
            p.pal_entries = 768;
            p.audio = AudioArch::Seibu { z80_hz: 4_000_000, ym_hz: 4_000_000, oki_hz: 1_000_000 };
        }
        Nmk16Machine::Tdragon | Nmk16Machine::TdragonProt => {
            p.m68k_hz = 8_000_000;
            p.mem = MemLayout::Tdragon;
            if machine == Nmk16Machine::TdragonProt {
                p.prot = ProtMcuKind::Tmp91640 { port7_val: 0xFF };
            }
        }
        Nmk16Machine::Tdragonb | Nmk16Machine::Tdragonb3 => {
            p.mem = MemLayout::Tdragon;
            p.use_prom_irq = false;
            p.audio = AudioArch::Seibu { z80_hz: 3_579_545, ym_hz: 3_579_545, oki_hz: 1_320_000 };
        }
        Nmk16Machine::Tdragonb2 => {
            p.mem = MemLayout::Tdragon;
            p.use_prom_irq = false;
            p.audio = AudioArch::DirectSingleOki {
                oki_hz: 1_320_000,
                mode: OkiBankMode::Upper128k { base_offset: 0, bank_mask: 0x03 },
            };
        }
        Nmk16Machine::Ssmissin => {
            p.m68k_hz = 8_000_000;
            p.mem = MemLayout::Tdragon;
            p.audio = AudioArch::Z80Ssmissin {
                z80_hz: 4_000_000,
                oki_hz: 1_000_000,
                oki_base_offset: 0x8_0000,
            };
        }
        Nmk16Machine::Twinactn => {
            p.m68k_hz = 12_000_000;
            p.use_prom_irq = false;
            p.strange_mainram = true;
            p.audio =
                AudioArch::Z80Ssmissin { z80_hz: 4_000_000, oki_hz: 1_000_000, oki_base_offset: 0 };
        }
        Nmk16Machine::Mustang => {
            p.m68k_hz = 8_000_000;
            p.strange_mainram = true;
        }
        Nmk16Machine::Mustangb => {
            p.m68k_hz = 8_000_000;
            p.strange_mainram = true;
            p.use_prom_irq = false;
            p.audio = AudioArch::Seibu { z80_hz: 3_579_545, ym_hz: 3_579_545, oki_hz: 1_320_000 };
        }
        Nmk16Machine::Mustangb3 => {
            p.m68k_hz = 8_000_000;
            p.strange_mainram = true;
            p.use_prom_irq = false;
            p.audio = AudioArch::Z80Tharrier {
                z80_hz: 3_579_545,
                ym_hz: 1_500_000,
                oki_hz: 4_000_000,
                banked_oki: false,
            };
        }
        Nmk16Machine::Bioship => {
            p.video = VideoMode::Bioship;
            p.fg_color_base = 0x300;
            p.bg_color_base = 0x100;
            p.spr_color_base = 0x200;
            p.bg2_color_base = 0x000;
            p.strange_mainram = true;
            p.audio = AudioArch::Nmk004 {
                mcu_hz: 8_000_000,
                ym_hz: 1_500_000,
                oki_hz: 4_000_000,
                invert_nmi: true,
            };
        }
        Nmk16Machine::Vandyke => {
            p.strange_mainram = true;
            p.vandyke_flip_inv = true;
        }
        Nmk16Machine::Vandykeb => {
            p.strange_mainram = true;
            p.vandyke_flip_inv = true;
            p.use_prom_irq = false;
            p.audio = AudioArch::DirectSingleOki {
                oki_hz: 1_000_000,
                mode: OkiBankMode::Upper128k { base_offset: 0x2_0000, bank_mask: 0x03 },
            };
        }
        Nmk16Machine::Acrobatm => {
            p.mem = MemLayout::Acrobatm;
            p.pal_entries = 768;
        }
        Nmk16Machine::Acrobatmbl => {
            p.m68k_hz = 8_000_000;
            p.mem = MemLayout::Acrobatm;
            p.pal_entries = 768;
            p.use_prom_irq = false;
            p.audio = AudioArch::Seibu { z80_hz: 4_000_000, ym_hz: 4_000_000, oki_hz: 1_000_000 };
        }
        Nmk16Machine::Strahl => {
            p.m68k_hz = 12_000_000;
            p.video = VideoMode::Strahl;
            p.fg_color_base = 0x000;
            p.bg_color_base = 0x300;
            p.spr_color_base = 0x100;
            p.bg2_color_base = 0x200;
            p.sprdma_base = 0xF000;
            p.use_prom_irq = false;
        }
        Nmk16Machine::Strahljbl => {
            p.m68k_hz = 12_000_000;
            p.video = VideoMode::Strahl;
            p.fg_color_base = 0x000;
            p.bg_color_base = 0x300;
            p.spr_color_base = 0x100;
            p.bg2_color_base = 0x200;
            p.sprdma_base = 0xF000;
            p.use_prom_irq = false;
            p.audio = AudioArch::Seibu { z80_hz: 3_000_000, ym_hz: 3_000_000, oki_hz: 1_000_000 };
        }
        Nmk16Machine::Tharrier | Nmk16Machine::Tharrierb => {
            p.video = VideoMode::Tharrier;
            p.fg_color_base = 0x000;
            p.bg_color_base = 0x000;
            p.pal_entries = 512;
            p.spr_ext = SpriteExtMode::FlipXY;
            p.strange_mainram = true;
            p.has_68705 = machine == Nmk16Machine::Tharrierb;
            p.audio = AudioArch::Z80Tharrier {
                z80_hz: 4_915_200,
                ym_hz: 1_500_000,
                oki_hz: 4_000_000,
                banked_oki: true,
            };
        }
        Nmk16Machine::Manybloc => {
            p.video = VideoMode::Manybloc;
            p.total_lines = 256;
            p.vis_min_x = 0;
            p.vis_min_y = 8;
            p.vis_width = 256;
            p.vis_height = 240;
            p.flip_screen_w = 256;
            p.flip_screen_h = 256;
            p.scrolldx = 0;
            p.videoshift = 0;
            p.fg_color_base = 0x000;
            p.bg_color_base = 0x000;
            p.pal_entries = 512;
            p.spr_ext = SpriteExtMode::FlipXY;
            p.use_prom_irq = false;
            p.audio = AudioArch::Z80Tharrier {
                z80_hz: 3_000_000,
                ym_hz: 1_500_000,
                oki_hz: 4_000_000,
                banked_oki: true,
            };
        }
        Nmk16Machine::Powerins => {
            set_midres(&mut p);
            p.m68k_hz = 12_000_000;
            p.mem = MemLayout::Powerins;
            p.video = VideoMode::Powerins;
            p.pal_entries = 2048;
            p.fg_color_base = 0x200;
            p.bg_color_base = 0x000;
            p.spr_color_base = 0x400;
            p.spr_color_mask = 0x3F;
            p.spr_ext = SpriteExtMode::Powerins;
            p.audio = AudioArch::Z80Macross2 {
                z80_hz: 6_000_000,
                ym_hz: 1_500_000,
                oki_hz: 4_000_000,
                has_ym: true,
                has_oki0: true,
                fake_ym_irq_hz: 0,
                banked_rom: false,
            };
        }
        Nmk16Machine::Powerinsa => {
            set_midres(&mut p);
            p.m68k_hz = 12_000_000;
            p.total_lines = 262;
            p.mem = MemLayout::Powerins;
            p.video = VideoMode::Powerins;
            p.pal_entries = 2048;
            p.fg_color_base = 0x200;
            p.bg_color_base = 0x000;
            p.spr_color_base = 0x400;
            p.spr_color_mask = 0x3F;
            p.spr_ext = SpriteExtMode::Powerins;
            p.use_prom_irq = false;
            p.audio =
                AudioArch::DirectSingleOki { oki_hz: 990_000, mode: OkiBankMode::Upper64kPowerins };
        }
        Nmk16Machine::Powerinsb | Nmk16Machine::Powerinsc => {
            set_midres(&mut p);
            p.m68k_hz = 12_000_000;
            p.total_lines = 262;
            p.mem = MemLayout::Powerins;
            p.video = if machine == Nmk16Machine::Powerinsc {
                VideoMode::Powerinsc
            } else {
                VideoMode::Powerins
            };
            p.spr_lsb = machine == Nmk16Machine::Powerinsc;
            p.pal_entries = 2048;
            p.fg_color_base = 0x200;
            p.bg_color_base = 0x000;
            p.spr_color_base = 0x400;
            p.spr_color_mask = 0x3F;
            p.spr_ext = SpriteExtMode::Powerins;
            p.use_prom_irq = false;
            p.audio = AudioArch::Z80Macross2 {
                z80_hz: 6_000_000,
                ym_hz: 1_500_000,
                oki_hz: 4_000_000,
                has_ym: false,
                has_oki0: true,
                fake_ym_irq_hz: 120,
                banked_rom: false,
            };
        }
        Nmk16Machine::Stagger1
        | Nmk16Machine::Redhawki
        | Nmk16Machine::Redhawkb
        | Nmk16Machine::Grdnstrm
        | Nmk16Machine::Grdnstrmk
        | Nmk16Machine::Popspops
        | Nmk16Machine::Spec2k
        | Nmk16Machine::Firehawk => {
            p.m68k_hz = 12_000_000;
            p.mem = if machine == Nmk16Machine::Firehawk {
                MemLayout::Firehawk
            } else {
                MemLayout::Afega
            };
            p.pal_entries = 768;
            p.spr_ext = SpriteExtMode::FlipXY;
            p.strange_mainram = true;
            p.use_prom_irq = false;
            p.spr_lsb = machine == Nmk16Machine::Redhawkb;
            p.video = match machine {
                Nmk16Machine::Stagger1 => VideoMode::Afega,
                Nmk16Machine::Redhawki => VideoMode::Redhawki,
                Nmk16Machine::Redhawkb => VideoMode::Redhawkb,
                Nmk16Machine::Grdnstrm => VideoMode::Firehawk,
                Nmk16Machine::Grdnstrmk => VideoMode::Grdnstrm,
                Nmk16Machine::Popspops => VideoMode::Popspops,
                Nmk16Machine::Spec2k | Nmk16Machine::Firehawk => VideoMode::Firehawk,
                _ => VideoMode::Afega,
            };
            p.audio = if matches!(machine, Nmk16Machine::Spec2k | Nmk16Machine::Firehawk) {
                AudioArch::Z80AfegaDualOki
            } else {
                AudioArch::Z80AfegaYm2151
            };
        }
    }
    p
}

fn bitswap24(v: usize, map: [u8; 24]) -> usize {
    let mut out = 0usize;
    for (i, &src) in map.iter().enumerate() {
        out |= ((v >> src) & 1) << (23 - i);
    }
    out
}

fn decrypt_afega_code(rom: &mut [u8], map: [u8; 24]) {
    let orig = rom.to_vec();
    for (i, dst) in rom.iter_mut().enumerate() {
        let idx = bitswap24(i, map);
        if idx < orig.len() {
            *dst = orig[idx];
        }
    }
}

fn decode_byte_table(src: u8, bitp: &[u8; 8]) -> u8 {
    let mut ret = 0u8;
    for (i, &bit) in bitp.iter().enumerate() {
        ret |= ((src >> bit) & 1) << (7 - i);
    }
    ret
}

fn decode_word_table(src: u16, bitp: &[u8; 16]) -> u16 {
    let mut ret = 0u16;
    for (i, &bit) in bitp.iter().enumerate() {
        ret |= ((src >> bit) & 1) << (15 - i);
    }
    ret
}

fn decode_nmk_gfx_static(bgtile: &mut [u8], sprites: &mut [u8]) {
    const BG_TBL: [[u8; 8]; 8] = [
        [0x3, 0x0, 0x7, 0x2, 0x5, 0x1, 0x4, 0x6],
        [0x1, 0x2, 0x6, 0x5, 0x4, 0x0, 0x3, 0x7],
        [0x7, 0x6, 0x5, 0x4, 0x3, 0x2, 0x1, 0x0],
        [0x7, 0x6, 0x5, 0x0, 0x1, 0x4, 0x3, 0x2],
        [0x2, 0x0, 0x1, 0x4, 0x3, 0x5, 0x7, 0x6],
        [0x5, 0x3, 0x7, 0x0, 0x4, 0x6, 0x2, 0x1],
        [0x2, 0x7, 0x0, 0x6, 0x5, 0x3, 0x1, 0x4],
        [0x3, 0x4, 0x7, 0x6, 0x2, 0x0, 0x5, 0x1],
    ];
    const SPR_TBL: [[u8; 16]; 8] = [
        [0x9, 0x3, 0x4, 0x5, 0x7, 0x1, 0xB, 0x8, 0x0, 0xD, 0x2, 0xC, 0xE, 0x6, 0xF, 0xA],
        [0x1, 0x3, 0xC, 0x4, 0x0, 0xF, 0xB, 0xA, 0x8, 0x5, 0xE, 0x6, 0xD, 0x2, 0x7, 0x9],
        [0xF, 0xE, 0xD, 0xC, 0xB, 0xA, 0x9, 0x8, 0x7, 0x6, 0x5, 0x4, 0x3, 0x2, 0x1, 0x0],
        [0xF, 0xE, 0xC, 0x6, 0xA, 0xB, 0x7, 0x8, 0x9, 0x2, 0x3, 0x4, 0x5, 0xD, 0x1, 0x0],
        [0x1, 0x6, 0x2, 0x5, 0xF, 0x7, 0xB, 0x9, 0xA, 0x3, 0xD, 0xE, 0xC, 0x4, 0x0, 0x8],
        [0x7, 0x5, 0xD, 0xE, 0xB, 0xA, 0x0, 0x1, 0x9, 0x6, 0xC, 0x2, 0x3, 0x4, 0x8, 0xF],
        [0x0, 0x5, 0x6, 0x3, 0x9, 0xB, 0xA, 0x7, 0x1, 0xD, 0x2, 0xE, 0x4, 0xC, 0x8, 0xF],
        [0x9, 0xC, 0x4, 0x2, 0xF, 0x0, 0xB, 0x8, 0xA, 0xD, 0x3, 0x6, 0x5, 0xE, 0x1, 0x7],
    ];
    for (a, b) in bgtile.iter_mut().enumerate() {
        let sel = ((a & 0x00004) >> 2) | ((a & 0x00800) >> 10) | ((a & 0x40000) >> 16);
        *b = decode_byte_table(*b, &BG_TBL[sel]);
    }
    let mut a = 0usize;
    while a + 1 < sprites.len() {
        let sel = ((a & 0x00010) >> 4) | ((a & 0x20000) >> 16) | ((a & 0x100000) >> 18);
        // Little-endian word order matches MAME decode_gfx (rom[A+1]*256 + rom[A]).
        let w = u16::from_le_bytes([sprites[a], sprites[a + 1]]);
        let dec = decode_word_table(w, &SPR_TBL[sel]);
        let [lo, hi] = dec.to_le_bytes();
        sprites[a] = lo;
        sprites[a + 1] = hi;
        a += 2;
    }
}

fn rearrange_strahl_oki(raw: &mut [u8]) {
    if raw.len() >= 0x8_0000 {
        let orig = raw.to_vec();
        raw[0x0_0000..0x2_0000].copy_from_slice(&orig[0x0_0000..0x2_0000]);
        raw[0x6_0000..0x8_0000].copy_from_slice(&orig[0x2_0000..0x4_0000]);
        raw[0x4_0000..0x6_0000].copy_from_slice(&orig[0x4_0000..0x6_0000]);
        raw[0x2_0000..0x4_0000].copy_from_slice(&orig[0x6_0000..0x8_0000]);
    }
}

fn rearrange_seibu_z80(raw: &[u8]) -> Vec<u8> {
    if raw.len() >= 0x1_0000 {
        let mut out = vec![0u8; 0x2_0000];
        out[0x0_0000..0x0_8000].copy_from_slice(&raw[0x0_0000..0x0_8000]);
        out[0x1_0000..0x1_8000].copy_from_slice(&raw[0x0_8000..0x1_0000]);
        out[0x1_8000..0x2_0000].copy_from_slice(&raw[0x0_0000..0x0_8000]);
        out
    } else {
        raw.to_vec()
    }
}

#[inline]
/// `game`'s ports IN0, IN1, DSW1, DSW2 with nothing pressed, from `input_ports.tsv`.
fn mame_ports(game: &str) -> [Option<u16>; 4] {
    let mut out = [None; 4];
    if let Some(l) =
        include_str!("input_ports.tsv").lines().find(|l| l.split('\t').next() == Some(game))
    {
        for (o, v) in out.iter_mut().zip(l.split('\t').skip(1)) {
            *o = u16::from_str_radix(v, 16).ok();
        }
    }
    out
}

fn swap_mainram_word_off(word_off: usize) -> usize {
    let b10 = (word_off >> 10) & 1;
    let b7 = (word_off >> 7) & 1;
    (word_off & !((1 << 10) | (1 << 7))) | (b7 << 10) | (b10 << 7)
}

/// Complete state for the NMK16 / UPL / Power Instinct / Afega board family.
pub struct Nmk16Driver {
    desc: &'static RomSetDesc,
    /// IN0, IN1, DSW1, DSW2 with nothing pressed, as MAME reads them (`input_ports.tsv`).
    mame_ports: [Option<u16>; 4],
    spec: Nmk16Spec,
    params: BoardParams,
    config: DriverConfig,

    // Main 68000 CPU & IRQ
    m68k: M68kCpu,
    /// The 68000's interrupt lines, each held until acknowledged (MAME `HOLD_LINE`).
    irqs: crate::m68k::Irqs,
    nmk_irq: NmkIrq,
    m68k_cycle_rem: f64,
    manybloc_irq1_rem: f64,

    // Protection MCU (NMK-110 / NMK-113 / NMK-215)
    prot_mcu: NmkProtMcu,
    prot_count: u8,

    // tharrierb MC68705R3 MCU
    mcu68705: Option<M6805Cpu>,
    mcu68705_rom: Vec<u8>,
    mcu68705_out_msb: u8,
    mcu68705_out_lsb: u8,
    mcu68705_in_latch: u8,
    mcu68705_portc: u8,
    mcu68705_irq: bool,

    // ROMs
    main_rom: Vec<u8>,
    fgtile_rom: Vec<u8>,
    bgtile_rom_orig: Vec<u8>,
    bgtile_rom: Vec<u8>,
    bg2tile_rom: Vec<u8>,
    sprites_rom_orig: Vec<u8>,
    sprites_rom: Vec<u8>,
    tilerom: Vec<u16>,

    // RAMs (stored as big-endian u16 words)
    mainram: Vec<u16>,
    bgvideoram: [Vec<u16>; 2],
    txvideoram: Vec<u16>,
    palette_ram: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,
    gunnail_scrollram: Vec<u16>,
    gunnail_scrollramy: Vec<u16>,
    afega_scroll: [[u16; 2]; 2],
    spriteram_old: Vec<u16>,
    spriteram_old2: Vec<u16>,
    extra_ram: Vec<u16>,

    // Video registers
    scroll: [[u8; 4]; 2],
    vscroll: [u16; 4],
    mustang_bg_xscroll: i32,
    bjtwin_scrolly: i32,
    bgbank: u8,
    tilerambank: usize,
    bioship_bg_bank: u8,
    flip_screen_x: bool,
    flip_screen_y: bool,

    // Audio subsystems
    nmk004: Option<Nmk004>,
    seibu_audio: Option<SeibuAudio>,
    audio_z80: Option<Z80>,
    audio_tlcs: Option<TlcsCpu>,
    audio_rom: Vec<u8>,
    audio_ram: Vec<u8>,
    audio_bank: u8,
    audio_reset: bool,
    soundlatch_main_to_sub: u8,
    soundlatch_sub_to_main: u8,
    soundlatch_pending: bool,
    soundlatch_nmi_pending: bool,
    audio_cpu_rem: f64,
    fake_ym_irq_rem: f64,
    fake_ym_irq_pending: bool,
    ym2203: Ym2203,
    ym2151: Ym2151,
    ym3812: Opl,
    oki: [Oki6295; 2],
    oki_rom: [OkiBanked; 2],
    nmk112: Nmk112,
    ym_phase: f64,
    oki_phase: [f64; 2],
    ym_buf: Vec<i16>,
    ym2151_buf: Vec<i16>,
    oki_buf: [Vec<i16>; 2],

    // Cached per-frame inputs
    in0: u16,
    in1: u16,
    in2: u16,
    dsw1: u16,
    dsw2: u16,

    // Output buffers
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl Nmk16Driver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let spec = nmk16_spec_for(desc.shortname);
        let params = params_for(spec.machine);

        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        let fgtile_rom = rom_set.region("fgtile").unwrap_or(&[]).to_vec();
        let mut bgtile_rom = rom_set.region("bgtile").unwrap_or(&[]).to_vec();
        let bg2tile_rom = rom_set.region("bg2tile").unwrap_or(&[]).to_vec();
        let mut sprites_rom = rom_set.region("sprites").unwrap_or(&[]).to_vec();
        let tilerom_bytes = rom_set.region("tilerom").unwrap_or(&[]);
        let tilerom: Vec<u16> =
            tilerom_bytes.as_chunks::<2>().0.iter().map(|&c| u16::from_be_bytes(c)).collect();

        // Apply ROM init / decryption hooks from nmk16.cpp.
        let mut vtiming_prom = rom_set.region("nmk_irq:vtiming").unwrap_or(&[]).to_vec();
        match spec.init {
            Nmk16Init::EmptyInit
            | Nmk16Init::InitBankedAudiocpu
            | Nmk16Init::InitTharrier
            | Nmk16Init::InitTdragonb2
            | Nmk16Init::InitTwinactn
            | Nmk16Init::InitPowerinsa
            | Nmk16Init::InitVandykeb => {}
            Nmk16Init::InitNmk => decode_nmk_gfx_static(&mut bgtile_rom, &mut sprites_rom),
            Nmk16Init::InitGunnailb => decode_nmk_gfx_static(&mut bgtile_rom, &mut sprites_rom),
            Nmk16Init::InitTdragonb => {
                const CODE_TBL: [u8; 16] = [
                    0xE, 0xC, 0xA, 0x8, 0x7, 0x5, 0x3, 0x1, 0xF, 0xD, 0xB, 0x9, 0x6, 0x4, 0x2, 0x0,
                ];
                const GFX_TBL: [u8; 8] = [0x7, 0x6, 0x5, 0x3, 0x4, 0x2, 0x1, 0x0];
                let mut i = 0usize;
                while i + 1 < main_rom.len() {
                    // Big-endian 68000 word (MAME NATIVE_ENDIAN_VALUE_LE_BE on host -> BE word in our main_rom)
                    let w = u16::from_be_bytes([main_rom[i], main_rom[i + 1]]);
                    let dec = decode_word_table(w, &CODE_TBL);
                    let [hi, lo] = dec.to_be_bytes();
                    main_rom[i] = hi;
                    main_rom[i + 1] = lo;
                    i += 2;
                }
                for b in &mut bgtile_rom {
                    *b = decode_byte_table(*b, &GFX_TBL);
                }
                for b in &mut sprites_rom {
                    *b = decode_byte_table(*b, &GFX_TBL);
                }
            }
            Nmk16Init::InitSsmissin => {
                const GFX_TBL: [u8; 8] = [0x7, 0x6, 0x5, 0x3, 0x4, 0x2, 0x1, 0x0];
                for b in &mut bgtile_rom {
                    *b = decode_byte_table(*b, &GFX_TBL);
                }
                for b in &mut sprites_rom {
                    *b = decode_byte_table(*b, &GFX_TBL);
                }
                if vtiming_prom.len() == 0x200 {
                    let orig = vtiming_prom.clone();
                    for a in 0..0x200 {
                        vtiming_prom[a] =
                            if a < 0x100 { orig[(a & 0x1F) | ((a << 1) & 0x1C0)] } else { 0 };
                    }
                }
            }
            Nmk16Init::InitAcrobatmbl => {
                if main_rom.len() >= 0x6D8 {
                    main_rom[0x6C8..0x6CC].copy_from_slice(&[0x00, 0x00, 0x2D, 0x84]);
                    main_rom[0x6D4..0x6D8].copy_from_slice(&[0x00, 0x00, 0x35, 0x10]);
                }
            }
            Nmk16Init::InitMacrossbl => {
                if main_rom.len() >= 0x1C6 {
                    main_rom[0x1C4] = 0x00;
                    main_rom[0x1C5] = 0x00;
                }
            }
            Nmk16Init::InitTomagic => {
                for b in &mut sprites_rom {
                    *b = b.reverse_bits();
                }
            }
            Nmk16Init::InitRedhawk => {
                decrypt_afega_code(
                    &mut main_rom,
                    [
                        23, 22, 21, 20, 19, 18, 16, 15, 14, 17, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4,
                        3, 2, 1, 0,
                    ],
                );
            }
            Nmk16Init::InitRedhawki => {
                decrypt_afega_code(
                    &mut main_rom,
                    [
                        23, 22, 21, 20, 19, 18, 15, 16, 17, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4,
                        3, 2, 1, 0,
                    ],
                );
            }
            Nmk16Init::InitRedhawksa => {
                decrypt_afega_code(
                    &mut main_rom,
                    [
                        23, 22, 21, 20, 19, 18, 16, 17, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4,
                        3, 2, 1, 0,
                    ],
                );
            }
            Nmk16Init::InitRedhawkg => {
                decrypt_afega_code(
                    &mut main_rom,
                    [
                        23, 22, 21, 20, 19, 18, 15, 14, 16, 17, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4,
                        3, 2, 1, 0,
                    ],
                );
            }
            Nmk16Init::InitGrdnstrm => {
                decrypt_afega_code(
                    &mut main_rom,
                    [
                        23, 22, 21, 20, 19, 18, 16, 17, 14, 15, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4,
                        3, 2, 1, 0,
                    ],
                );
            }
            Nmk16Init::InitGrdnstrmg => {
                decrypt_afega_code(
                    &mut main_rom,
                    [
                        23, 22, 21, 20, 19, 18, 13, 16, 15, 14, 17, 12, 11, 10, 9, 8, 7, 6, 5, 4,
                        3, 2, 1, 0,
                    ],
                );
            }
            Nmk16Init::InitGrdnstrmau => {
                decrypt_afega_code(
                    &mut main_rom,
                    [
                        23, 22, 21, 20, 19, 18, 13, 16, 14, 15, 17, 12, 11, 10, 9, 8, 7, 6, 5, 4,
                        3, 2, 1, 0,
                    ],
                );
            }
            Nmk16Init::InitRedfoxwp2a => {
                decrypt_afega_code(
                    &mut main_rom,
                    [
                        23, 22, 21, 20, 19, 18, 16, 17, 13, 14, 15, 12, 11, 10, 9, 8, 7, 6, 5, 4,
                        3, 2, 1, 0,
                    ],
                );
            }
            Nmk16Init::InitBubl2000 => {
                decrypt_afega_code(
                    &mut main_rom,
                    [
                        23, 22, 21, 20, 19, 18, 13, 14, 15, 16, 17, 12, 11, 10, 9, 8, 7, 6, 5, 4,
                        3, 2, 1, 0,
                    ],
                );
            }
            Nmk16Init::InitSpec2k => {
                decrypt_afega_code(
                    &mut main_rom,
                    [
                        23, 22, 21, 20, 19, 18, 17, 13, 14, 15, 16, 12, 11, 10, 9, 8, 7, 6, 5, 4,
                        3, 2, 1, 0,
                    ],
                );
            }
        }

        let bgtile_rom_orig = bgtile_rom.clone();
        let sprites_rom_orig = sprites_rom.clone();

        let nmk_irq = NmkIrq::new(if params.use_prom_irq { vtiming_prom } else { Vec::new() });
        let prot_rom = rom_set.region("protcpu").unwrap_or(&[]).to_vec();
        let prot_mcu = NmkProtMcu::new(params.prot, prot_rom);

        let mcu68705_rom = rom_set.region("mcu").unwrap_or(&[]).to_vec();
        let mcu68705 = if params.has_68705 && !mcu68705_rom.is_empty() {
            Some(M6805Cpu::new(M6805Model::Mc68705R3))
        } else {
            None
        };

        // Load OKI sample ROMs (rearranging strahl banks if needed).
        let mut oki1_raw =
            rom_set.region("oki1").or_else(|| rom_set.region("oki")).unwrap_or(&[]).to_vec();
        let mut oki2_raw = rom_set.region("oki2").unwrap_or(&[]).to_vec();
        if spec.machine == Nmk16Machine::Strahl {
            rearrange_strahl_oki(&mut oki1_raw);
            rearrange_strahl_oki(&mut oki2_raw);
        }

        // Initialize audio hardware according to board architecture.
        let nmk112 = Nmk112::new(0xFF);
        let mut nmk004 = None;
        let mut seibu_audio = None;
        let mut audio_z80 = None;
        let mut audio_tlcs = None;
        let mut audio_rom = Vec::new();
        let mut oki0 = Oki6295::new(false);
        let mut oki1 = Oki6295::new(false);
        let mut oki0_mode = OkiBankMode::Fixed;
        let mut oki1_mode = OkiBankMode::Fixed;

        match params.audio {
            AudioArch::Nmk004 { mcu_hz, ym_hz, oki_hz, .. } => {
                let mcu_rom = rom_set.region("nmk004_mcu").unwrap_or(&[]).to_vec();
                let ext_rom = rom_set.region("nmk004").unwrap_or(&[]).to_vec();
                nmk004 = Some(Nmk004::new(
                    mcu_rom,
                    ext_rom,
                    oki1_raw.clone(),
                    oki2_raw.clone(),
                    mcu_hz,
                    ym_hz,
                    oki_hz,
                ));
            }
            AudioArch::Seibu { z80_hz, ym_hz, oki_hz } => {
                let raw_z80 = rom_set.region("audiocpu").unwrap_or(&[]);
                let z80_rom = rearrange_seibu_z80(raw_z80);
                seibu_audio =
                    Some(SeibuAudio::new(z80_rom, oki1_raw.clone(), z80_hz, ym_hz, oki_hz));
            }
            AudioArch::Z80Macross2 { .. } => {
                audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
                audio_z80 = Some(crate::z80::power_on());
                oki0.set_pin7(false);
                oki1.set_pin7(false);
                oki0_mode = OkiBankMode::Nmk112 { chip: 0 };
                oki1_mode = OkiBankMode::Nmk112 { chip: 1 };
            }
            AudioArch::TlcsRaphero => {
                audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
                let mut t = TlcsCpu::with_model(TlcsModel::Tmp90841);
                t.set_int0_level_triggered(true);
                audio_tlcs = Some(t);
                oki0.set_pin7(false);
                oki1.set_pin7(false);
                oki0_mode = OkiBankMode::Nmk112 { chip: 0 };
                oki1_mode = OkiBankMode::Nmk112 { chip: 1 };
            }
            AudioArch::DirectDualOkiNmk112 { .. } => {
                oki0.set_pin7(false);
                oki1.set_pin7(false);
                oki0_mode = OkiBankMode::Nmk112 { chip: 0 };
                oki1_mode = OkiBankMode::Nmk112 { chip: 1 };
            }
            AudioArch::DirectSingleOki { mode, .. } => {
                oki0.set_pin7(false);
                oki0_mode = mode;
            }
            AudioArch::Z80Tharrier { banked_oki, .. } => {
                audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
                audio_z80 = Some(crate::z80::power_on());
                oki0.set_pin7(false);
                oki1.set_pin7(false);
                if banked_oki {
                    oki0_mode = OkiBankMode::Upper128k { base_offset: 0x2_0000, bank_mask: 0x03 };
                    oki1_mode = OkiBankMode::Upper128k { base_offset: 0x2_0000, bank_mask: 0x03 };
                }
            }
            AudioArch::Z80Ssmissin { oki_base_offset, .. } => {
                audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
                audio_z80 = Some(crate::z80::power_on());
                oki0.set_pin7(true);
                oki0_mode =
                    OkiBankMode::Upper128k { base_offset: oki_base_offset, bank_mask: 0x03 };
            }
            AudioArch::Z80Gunnailb { .. } => {
                audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
                audio_z80 = Some(crate::z80::power_on());
                oki0.set_pin7(false);
            }
            AudioArch::Z80AfegaYm2151 => {
                audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
                audio_z80 = Some(crate::z80::power_on());
                oki0.set_pin7(true);
            }
            AudioArch::Z80AfegaDualOki => {
                audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
                audio_z80 = Some(crate::z80::power_on());
                oki0.set_pin7(true);
                oki1.set_pin7(true);
                oki1_mode = OkiBankMode::Full256k;
            }
        }

        let bg0_words = if params.mem == MemLayout::Macross2 { 0x8000 } else { 0x2000 };
        let tx_words = if matches!(
            params.video,
            VideoMode::Macross2 | VideoMode::Gunnail | VideoMode::Powerins | VideoMode::Powerinsc
        ) {
            0x800
        } else {
            0x400
        };
        let oki_banked = [
            OkiBanked::new(oki1_raw, oki0_mode, Some(&nmk112)),
            OkiBanked::new(oki2_raw, oki1_mode, Some(&nmk112)),
        ];

        let mut drv = Self {
            desc,
            mame_ports: mame_ports(desc.shortname),
            spec,
            params,
            config: *config,
            m68k: M68kCpu::new(),
            irqs: crate::m68k::Irqs::default(),
            nmk_irq,
            m68k_cycle_rem: 0.0,
            manybloc_irq1_rem: 0.0,
            prot_mcu,
            prot_count: 0,
            mcu68705,
            mcu68705_rom,
            mcu68705_out_msb: 0,
            mcu68705_out_lsb: 0,
            mcu68705_in_latch: 0,
            mcu68705_portc: 0,
            mcu68705_irq: false,
            main_rom,
            fgtile_rom,
            bgtile_rom_orig,
            bgtile_rom,
            bg2tile_rom,
            sprites_rom_orig,
            sprites_rom,
            tilerom,
            mainram: vec![0u16; 0x8000],
            bgvideoram: [vec![0u16; bg0_words], vec![0u16; 0x2000]],
            txvideoram: vec![0u16; tx_words],
            palette_ram: vec![0u16; 2048],
            palette_rgba: vec![[0, 0, 0, 0xFF]; 2048],
            gunnail_scrollram: vec![0u16; 0x800],
            gunnail_scrollramy: vec![0u16; 0x100],
            afega_scroll: [[0; 2]; 2],
            spriteram_old: vec![0u16; 0x800],
            spriteram_old2: vec![0u16; 0x800],
            extra_ram: vec![0u16; 0x2000],
            scroll: [[0; 4]; 2],
            vscroll: [0; 4],
            mustang_bg_xscroll: 0,
            bjtwin_scrolly: 0,
            bgbank: 0,
            tilerambank: 0,
            bioship_bg_bank: 0,
            flip_screen_x: false,
            flip_screen_y: spec.flip_y,
            nmk004,
            seibu_audio,
            audio_z80,
            audio_tlcs,
            audio_rom,
            audio_ram: vec![0u8; 0x2000],
            audio_bank: 0,
            audio_reset: false,
            soundlatch_main_to_sub: 0xFF,
            soundlatch_sub_to_main: 0xFF,
            soundlatch_pending: false,
            soundlatch_nmi_pending: false,
            audio_cpu_rem: 0.0,
            fake_ym_irq_rem: 0.0,
            fake_ym_irq_pending: false,
            ym2203: Ym2203::new(),
            ym2151: Ym2151::new(),
            ym3812: Opl::ym3812(),
            oki: [oki0, oki1],
            oki_rom: oki_banked,
            nmk112,
            ym_phase: 0.0,
            oki_phase: [0.0; 2],
            ym_buf: Vec::with_capacity(1024),
            ym2151_buf: Vec::with_capacity(2048),
            oki_buf: [Vec::with_capacity(512), Vec::with_capacity(512)],
            in0: 0xFFFF,
            in1: 0xFFFF,
            in2: 0x0000,
            dsw1: 0xFFFF,
            dsw2: 0xFFFF,
            fb: Framebuffer::new(desc.screen.width, desc.screen.height),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        drv.reset();
        Ok(drv)
    }

    fn apply_nmk214_decode(&mut self) {
        if !self.prot_mcu.gfx_unscramble_enabled || self.prot_mcu.gfx_decoded_local {
            return;
        }
        self.bgtile_rom.copy_from_slice(&self.bgtile_rom_orig);
        self.sprites_rom.copy_from_slice(&self.sprites_rom_orig);
        let bg_dev = &self.prot_mcu.nmk214[1];
        for (a, b) in self.bgtile_rom.iter_mut().enumerate() {
            *b = bg_dev.decode_byte(a as u32, *b);
        }
        let spr_dev = &self.prot_mcu.nmk214[0];
        let mut a = 0usize;
        while a + 1 < self.sprites_rom.len() {
            let w = u16::from_be_bytes([self.sprites_rom[a], self.sprites_rom[a + 1]]);
            let dec = spr_dev.decode_word((a / 2) as u32, w);
            let [hi, lo] = dec.to_be_bytes();
            self.sprites_rom[a] = hi;
            self.sprites_rom[a + 1] = lo;
            a += 2;
        }
        self.prot_mcu.gfx_decoded_local = true;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let svc = input.service_active || p1.has(ArcadePad::SERVICE);
        let test = p1.has(ArcadePad::TEST);

        // Default DIPs: Normal difficulty, 1C/1C, Demo Sounds ON, Flip OFF, Service OFF.
        let mut dsw1 = self.mame_ports[2]
            .unwrap_or(if self.spec.machine == Nmk16Machine::Manybloc { 0x0008 } else { 0xFFFF });
        let mut dsw2 = self.mame_ports[3].unwrap_or(0xFFFF);
        if self.config.free_play {
            // Most NMK16 games use DSW2 low/high bits = 0x00 for Free Play, powerins uses DSW1 bit 0 = 0.
            if self.spec.input == Nmk16InputKind::Powerins {
                dsw1 &= !0x0001;
            } else if matches!(self.params.mem, MemLayout::Afega | MemLayout::Firehawk) {
                dsw1 &= !0x00FF;
            } else {
                dsw2 &= !0x00FC;
            }
        }
        if test && matches!(self.spec.machine, Nmk16Machine::MacrossProt | Nmk16Machine::Raphero) {
            dsw1 &= !0x0001;
        }
        self.dsw1 = dsw1;
        self.dsw2 = dsw2;

        if self.spec.machine == Nmk16Machine::Manybloc {
            self.in0 = 0x8000;
            let mut i1 = 0x0000u16;
            if p1.has(ArcadePad::START) {
                i1 |= 0x0001;
            }
            if p1.has(ArcadePad::BTN1) {
                i1 |= 0x0002;
            }
            if p1.has(ArcadePad::BTN2) {
                i1 |= 0x0004;
            }
            if p1.has(ArcadePad::RIGHT) {
                i1 |= 0x0008;
            }
            if p1.has(ArcadePad::LEFT) {
                i1 |= 0x0010;
            }
            if p1.has(ArcadePad::DOWN) {
                i1 |= 0x0020;
            }
            if p1.has(ArcadePad::UP) {
                i1 |= 0x0040;
            }
            if p1.has(ArcadePad::COIN) {
                i1 |= 0x0080;
            }
            if p2.has(ArcadePad::START) {
                i1 |= 0x0100;
            }
            if p2.has(ArcadePad::BTN1) {
                i1 |= 0x0200;
            }
            if p2.has(ArcadePad::BTN2) {
                i1 |= 0x0400;
            }
            if p2.has(ArcadePad::RIGHT) {
                i1 |= 0x0800;
            }
            if p2.has(ArcadePad::LEFT) {
                i1 |= 0x1000;
            }
            if p2.has(ArcadePad::DOWN) {
                i1 |= 0x2000;
            }
            if p2.has(ArcadePad::UP) {
                i1 |= 0x4000;
            }
            if p2.has(ArcadePad::COIN) {
                i1 |= 0x8000;
            }
            self.in1 = i1;
            self.in2 = 0x0000;
            return;
        }

        match self.spec.input {
            Nmk16InputKind::Tharrier => {
                let mut i0 = 0x8000u16; // bit 15 active-low MCU status
                if p1.has(ArcadePad::COIN) {
                    i0 |= 0x0001;
                }
                if p2.has(ArcadePad::COIN) {
                    i0 |= 0x0002;
                }
                if svc {
                    i0 |= 0x0004;
                }
                if p1.has(ArcadePad::START) {
                    i0 |= 0x0008;
                }
                if p2.has(ArcadePad::START) {
                    i0 |= 0x0010;
                }
                self.in0 = i0;

                let mut i1 = 0xFFFFu16;
                if p1.has(ArcadePad::START) {
                    i1 &= !0x0001;
                }
                if p2.has(ArcadePad::START) {
                    i1 &= !0x0102;
                }
                if p2.has(ArcadePad::COIN) {
                    i1 &= !0x0020;
                }
                if p1.has(ArcadePad::COIN) {
                    i1 &= !0x0080;
                }
                self.in1 = i1;

                let mut i2 = 0x0000u16;
                if p1.has(ArcadePad::BTN1) {
                    i2 |= 0x0002;
                }
                if p1.has(ArcadePad::BTN2) {
                    i2 |= 0x0004;
                }
                if p1.has(ArcadePad::RIGHT) {
                    i2 |= 0x0008;
                }
                if p1.has(ArcadePad::LEFT) {
                    i2 |= 0x0010;
                }
                if p1.has(ArcadePad::DOWN) {
                    i2 |= 0x0020;
                }
                if p1.has(ArcadePad::UP) {
                    i2 |= 0x0040;
                }
                if p1.has(ArcadePad::BTN3) {
                    i2 |= 0x0080;
                }
                if p2.has(ArcadePad::BTN1) {
                    i2 |= 0x0200;
                }
                if p2.has(ArcadePad::BTN2) {
                    i2 |= 0x0400;
                }
                if p2.has(ArcadePad::RIGHT) {
                    i2 |= 0x0800;
                }
                if p2.has(ArcadePad::LEFT) {
                    i2 |= 0x1000;
                }
                if p2.has(ArcadePad::DOWN) {
                    i2 |= 0x2000;
                }
                if p2.has(ArcadePad::UP) {
                    i2 |= 0x4000;
                }
                self.in2 = i2;
            }
            Nmk16InputKind::Standard | Nmk16InputKind::Powerins | Nmk16InputKind::Dolmenk => {
                let mut i0 = 0xFFFFu16;
                if p1.has(ArcadePad::COIN) {
                    i0 &= !0x0001;
                }
                if p2.has(ArcadePad::COIN) {
                    i0 &= !0x0002;
                }
                if svc {
                    i0 &= !0x0004;
                }
                if p1.has(ArcadePad::START) {
                    i0 &= !0x0008;
                }
                if p2.has(ArcadePad::START) {
                    i0 &= !0x0010;
                }
                if test {
                    i0 &= !0x0020;
                }
                self.in0 = i0;

                let mut i1 = 0xFFFFu16;
                if p1.has(ArcadePad::RIGHT) {
                    i1 &= !0x0001;
                }
                if p1.has(ArcadePad::LEFT) {
                    i1 &= !0x0002;
                }
                if p1.has(ArcadePad::DOWN) {
                    i1 &= !0x0004;
                }
                if p1.has(ArcadePad::UP) {
                    i1 &= !0x0008;
                }
                if p1.has(ArcadePad::BTN1) {
                    i1 &= !0x0010;
                }
                if p1.has(ArcadePad::BTN2) {
                    i1 &= !0x0020;
                }
                if p1.has(ArcadePad::BTN3) {
                    i1 &= !0x0040;
                }
                if p1.has(ArcadePad::BTN4) && self.spec.input == Nmk16InputKind::Powerins {
                    i1 &= !0x0080;
                }
                if p2.has(ArcadePad::RIGHT) {
                    i1 &= !0x0100;
                }
                if p2.has(ArcadePad::LEFT) {
                    i1 &= !0x0200;
                }
                if p2.has(ArcadePad::DOWN) {
                    i1 &= !0x0400;
                }
                if p2.has(ArcadePad::UP) {
                    i1 &= !0x0800;
                }
                if p2.has(ArcadePad::BTN1) {
                    i1 &= !0x1000;
                }
                if p2.has(ArcadePad::BTN2) {
                    i1 &= !0x2000;
                }
                if p2.has(ArcadePad::BTN3) {
                    i1 &= !0x4000;
                }
                if p2.has(ArcadePad::BTN4) && self.spec.input == Nmk16InputKind::Powerins {
                    i1 &= !0x8000;
                }
                if self.spec.input == Nmk16InputKind::Dolmenk {
                    i1 &= !0x8080;
                }
                self.in1 = i1;
                // Bits that are no button read as MAME has them.
                let buttons1 =
                    if self.spec.input == Nmk16InputKind::Powerins { 0xFFFF } else { 0x7F7F };
                if let Some(idle) = self.mame_ports[0] {
                    self.in0 = (self.in0 & 0x003F) | (idle & !0x003F);
                }
                if let Some(idle) = self.mame_ports[1] {
                    self.in1 = (self.in1 & buttons1) | (idle & !buttons1);
                }
            }
        }
    }

    fn sprite_dma(&mut self) {
        let base_w = self.params.sprdma_base / 2;
        if self.params.swapped_mainram {
            self.spriteram_old2.copy_from_slice(&self.spriteram_old);
            for i in 0..0x800 {
                // Sprite DMA reads mainram linearly (non-swapped physical RAM words).
                self.spriteram_old[i] = self.mainram[base_w + i];
            }
        } else {
            self.spriteram_old2.copy_from_slice(&self.spriteram_old);
            self.spriteram_old.copy_from_slice(&self.mainram[base_w..base_w + 0x800]);
        }
    }

    fn write_palette_word(&mut self, idx: usize, val: u16) {
        if idx < self.palette_ram.len() {
            self.palette_ram[idx] = val;
            self.palette_rgba[idx] = nmk_palette_rgba(val);
        }
    }

    fn write_scroll_byte(&mut self, layer: usize, offset: usize, val: u8) {
        let idx = offset & 3;
        self.scroll[layer][idx] = val;
        if idx == 0 && self.bgvideoram[layer].len() > 0x2000 {
            let banks = self.bgvideoram[layer].len() / 0x2000;
            self.tilerambank = usize::from(val >> 4) & (banks - 1);
        }
    }

    fn read_mainram_word(&self, word_off: usize) -> u16 {
        let idx = if self.params.swapped_mainram {
            swap_mainram_word_off(word_off & 0x7FFF)
        } else {
            word_off & 0x7FFF
        };
        self.mainram[idx]
    }

    fn write_mainram_word(&mut self, word_off: usize, val: u16) {
        let idx = if self.params.swapped_mainram {
            swap_mainram_word_off(word_off & 0x7FFF)
        } else {
            word_off & 0x7FFF
        };
        self.mainram[idx] = val;
    }

    fn write_mainram_byte(&mut self, byte_off: usize, val: u8) {
        let word_off = (byte_off >> 1) & 0x7FFF;
        let idx =
            if self.params.swapped_mainram { swap_mainram_word_off(word_off) } else { word_off };
        if self.params.strange_mainram {
            let v16 = u16::from(val);
            self.mainram[idx] = (v16 << 8) | v16;
        } else if (byte_off & 1) == 0 {
            self.mainram[idx] = (self.mainram[idx] & 0x00FF) | (u16::from(val) << 8);
        } else {
            self.mainram[idx] = (self.mainram[idx] & 0xFF00) | u16::from(val);
        }
    }

    fn bus_read_word(&mut self, addr: u32, m68k_pc: u32) -> u16 {
        let addr = match self.params.mem {
            MemLayout::Afega => addr & 0x0F_FFFF,
            MemLayout::Firehawk => addr & 0x3F_FFFF,
            _ => addr & 0xFF_FFFF,
        };
        match self.params.mem {
            MemLayout::Standard08 => self.bus_read_word_std08(addr, m68k_pc),
            MemLayout::Acrobatm => self.bus_read_word_acrobatm(addr),
            MemLayout::Tdragon => self.bus_read_word_tdragon(addr),
            MemLayout::Macross2 => self.bus_read_word_macross2(addr),
            MemLayout::Powerins => self.bus_read_word_powerins(addr),
            MemLayout::Afega => self.bus_read_word_afega(addr),
            MemLayout::Firehawk => self.bus_read_word_firehawk(addr),
        }
    }

    fn bus_read_byte(&mut self, addr: u32, m68k_pc: u32) -> u8 {
        // Special byte-only read for tharrier_mcu_r at 0x080002 (high byte = MCU sequence).
        if self.spec.machine == Nmk16Machine::Tharrier && (addr & 0xFF_FFFF) == 0x08_0002 {
            const TO_MAIN: [u8; 15] = [
                0x82, 0xC7, 0x00, 0x2C, 0x6C, 0x00, 0x9F, 0xC7, 0x00, 0x29, 0x69, 0x00, 0x8B, 0xC7,
                0x00,
            ];
            // MAME tests its 68000's pc(), which is past the prefetch: the reading move.b $80002.l
            // (6 bytes) shows its own address + 6.
            let res = if m68k_pc + 6 == 0x08AA {
                (self.mainram[0x9064 / 2] as u8) | 0x20
            } else if m68k_pc + 6 == 0x08CE {
                (self.mainram[0x9064 / 2] as u8) | 0x60
            } else {
                let v = TO_MAIN[usize::from(self.prot_count)];
                self.prot_count = (self.prot_count + 1) % (TO_MAIN.len() as u8);
                v
            };
            return res;
        }
        let w = self.bus_read_word(addr & !1, m68k_pc);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn bus_write_word(&mut self, addr: u32, val: u16) {
        let addr = match self.params.mem {
            MemLayout::Afega => addr & 0x0F_FFFF,
            MemLayout::Firehawk => addr & 0x3F_FFFF,
            _ => addr & 0xFF_FFFF,
        };
        match self.params.mem {
            MemLayout::Standard08 => self.bus_write_word_std08(addr, val, true, true),
            MemLayout::Acrobatm => self.bus_write_word_acrobatm(addr, val, true, true),
            MemLayout::Tdragon => self.bus_write_word_tdragon(addr, val, true, true),
            MemLayout::Macross2 => self.bus_write_word_macross2(addr, val, true, true),
            MemLayout::Powerins => self.bus_write_word_powerins(addr, val, true, true),
            MemLayout::Afega => self.bus_write_word_afega(addr, val, true, true),
            MemLayout::Firehawk => self.bus_write_word_firehawk(addr, val, true, true),
        }
    }

    fn bus_write_byte(&mut self, addr: u32, val: u8) {
        let addr = match self.params.mem {
            MemLayout::Afega => addr & 0x0F_FFFF,
            MemLayout::Firehawk => addr & 0x3F_FFFF,
            _ => addr & 0xFF_FFFF,
        };
        let even = (addr & 1) == 0;
        let word_addr = addr & !1;
        let w = if even { u16::from(val) << 8 } else { u16::from(val) };
        match self.params.mem {
            MemLayout::Standard08 => {
                if (0x0F_0000..=0x0F_FFFF).contains(&addr) {
                    self.write_mainram_byte((addr - 0x0F_0000) as usize, val);
                    return;
                }
                self.bus_write_word_std08(word_addr, w, even, !even);
            }
            MemLayout::Acrobatm => {
                if (0x08_0000..=0x08_FFFF).contains(&addr) {
                    self.write_mainram_byte((addr - 0x08_0000) as usize, val);
                    return;
                }
                self.bus_write_word_acrobatm(word_addr, w, even, !even);
            }
            MemLayout::Tdragon => {
                if (0x08_0000..=0x0B_FFFF).contains(&addr) {
                    self.write_mainram_byte((addr & 0xFFFF) as usize, val);
                    return;
                }
                self.bus_write_word_tdragon(word_addr, w, even, !even);
            }
            MemLayout::Macross2 => {
                if (0x1F_0000..=0x1F_FFFF).contains(&addr) {
                    self.write_mainram_byte((addr - 0x1F_0000) as usize, val);
                    return;
                }
                self.bus_write_word_macross2(word_addr, w, even, !even);
            }
            MemLayout::Powerins => {
                if (0x18_0000..=0x18_FFFF).contains(&addr) {
                    self.write_mainram_byte((addr - 0x18_0000) as usize, val);
                    return;
                }
                self.bus_write_word_powerins(word_addr, w, even, !even);
            }
            MemLayout::Afega => {
                if (0x0C_0000..=0x0C_FFFF).contains(&addr)
                    || (0x0F_0000..=0x0F_FFFF).contains(&addr)
                {
                    self.write_mainram_byte((addr & 0xFFFF) as usize, val);
                    return;
                }
                self.bus_write_word_afega(word_addr, w, even, !even);
            }
            MemLayout::Firehawk => {
                if (0x3C_0000..=0x3C_FFFF).contains(&addr)
                    || (0x3F_0000..=0x3F_FFFF).contains(&addr)
                {
                    self.write_mainram_byte((addr & 0xFFFF) as usize, val);
                    return;
                }
                self.bus_write_word_firehawk(word_addr, w, even, !even);
            }
        }
    }

    fn read_rom_word(&self, addr: u32) -> u16 {
        let a = addr as usize;
        if a + 1 < self.main_rom.len() {
            u16::from_be_bytes([self.main_rom[a], self.main_rom[a + 1]])
        } else {
            0xFFFF
        }
    }

    fn combine_word(old: u16, val: u16, hi: bool, lo: bool) -> u16 {
        let mut out = old;
        if hi {
            out = (out & 0x00FF) | (val & 0xFF00);
        }
        if lo {
            out = (out & 0xFF00) | (val & 0x00FF);
        }
        out
    }

    fn read_sound_reply(&self) -> u8 {
        if let Some(ref n) = self.nmk004 {
            n.read_to_main()
        } else if self.spec.machine == Nmk16Machine::Vandykeb {
            0x00
        } else {
            self.soundlatch_sub_to_main
        }
    }

    fn write_sound_cmd(&mut self, val: u8) {
        if let Some(ref mut n) = self.nmk004 {
            n.write_from_main(val);
        } else {
            self.soundlatch_main_to_sub = val;
            self.soundlatch_pending = true;
            if matches!(self.params.audio, AudioArch::Z80Gunnailb { .. }) {
                self.soundlatch_nmi_pending = true;
            }
        }
    }

    fn write_nmk004_watchdog(&mut self, val: u16) {
        if let AudioArch::Nmk004 { invert_nmi, .. } = self.params.audio
            && let Some(ref mut n) = self.nmk004
        {
            let bit = (val & 1) != 0;
            n.set_nmi(if invert_nmi { !bit } else { bit });
        }
    }

    fn write_flip(&mut self, val: u8) {
        let f = if self.params.vandyke_flip_inv { (val & 1) == 0 } else { (val & 1) != 0 };
        self.flip_screen_x = f;
        self.flip_screen_y = f ^ self.spec.flip_y;
    }

    fn bus_read_word_std08(&mut self, addr: u32, m68k_pc: u32) -> u16 {
        match addr {
            0x00_0000..=0x07_FFFF => self.read_rom_word(addr),
            0x08_0000 => {
                if self.spec.machine == Nmk16Machine::Tharrierb {
                    0x8000
                } else {
                    self.in0
                }
            }
            0x08_0002 => {
                if self.spec.machine == Nmk16Machine::Tharrierb {
                    (u16::from(self.mcu68705_out_msb) << 8) | u16::from(self.mcu68705_out_lsb)
                } else if self.spec.machine == Nmk16Machine::Tharrier {
                    !self.in1
                } else {
                    self.in1
                }
            }
            0x08_0004 => self.dsw1,
            0x08_0006 => {
                if self.spec.machine == Nmk16Machine::Mustangb3 {
                    if m68k_pc == 0x416 {
                        0x9000
                    } else if m68k_pc == 0x64E {
                        0x548D
                    } else {
                        0x0000
                    }
                } else {
                    0xFFFF
                }
            }
            0x08_0008 => self.dsw1,
            0x08_000A => self.dsw2,
            0x08_000E => u16::from(self.read_sound_reply()),
            0x08_001E => u16::from(self.read_sound_reply()),
            0x08_0202 => self.in2,
            0x08_4000 => u16::from(self.oki[0].read_status()),
            0x08_4010 => u16::from(self.oki[1].read_status()),
            0x08_8000..=0x08_87FF
                if !matches!(self.spec.machine, Nmk16Machine::Strahl | Nmk16Machine::Strahljbl) =>
            {
                self.palette_ram[((addr - 0x08_8000) >> 1) as usize]
            }
            0x08_C000..=0x08_C7FF
                if matches!(self.spec.machine, Nmk16Machine::Strahl | Nmk16Machine::Strahljbl) =>
            {
                self.palette_ram[((addr - 0x08_C000) >> 1) as usize]
            }
            0x09_0000..=0x09_3FFF => {
                let layer = usize::from(self.spec.machine == Nmk16Machine::Bioship);
                self.bgvideoram[layer][((addr - 0x09_0000) >> 1) as usize]
            }
            0x09_4000..=0x09_7FFF => {
                if self.spec.machine == Nmk16Machine::Tomagic && addr == 0x09_4002 {
                    u16::from(self.oki[0].read_status())
                } else if matches!(
                    self.spec.machine,
                    Nmk16Machine::Strahl | Nmk16Machine::Strahljbl
                ) {
                    self.bgvideoram[1][((addr - 0x09_4000) >> 1) as usize]
                } else {
                    self.extra_ram[((addr - 0x09_4000) >> 1) as usize]
                }
            }
            0x09_8000..=0x09_BFFF => self.extra_ram[((addr - 0x09_8000) >> 1) as usize],
            0x09_C000..=0x09_DFFF => {
                if matches!(self.params.video, VideoMode::Bjtwin) {
                    self.bgvideoram[0][(((addr - 0x09_C000) & 0x0FFF) >> 1) as usize]
                } else if matches!(
                    self.spec.machine,
                    Nmk16Machine::Vandyke
                        | Nmk16Machine::Vandykeb
                        | Nmk16Machine::Tharrier
                        | Nmk16Machine::Tharrierb
                        | Nmk16Machine::Manybloc
                ) {
                    if (0x09_D000..0x09_D800).contains(&addr) {
                        self.txvideoram[((addr - 0x09_D000) >> 1) as usize]
                    } else if self.spec.machine == Nmk16Machine::Manybloc && addr < 0x09_D000 {
                        self.gunnail_scrollram[((addr - 0x09_C000) >> 1) as usize]
                    } else {
                        self.extra_ram[(((addr - 0x09_C000) >> 1) as usize) & 0x1FFF]
                    }
                } else {
                    let mask = self.txvideoram.len() - 1;
                    self.txvideoram[(((addr - 0x09_C000) >> 1) as usize) & mask]
                }
            }
            0x0F_0000..=0x0F_FFFF => self.read_mainram_word(((addr - 0x0F_0000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn bus_write_word_std08(&mut self, addr: u32, val: u16, hi: bool, lo: bool) {
        match addr {
            0x08_0010..=0x08_001D if self.spec.machine == Nmk16Machine::Vandykeb => {
                if addr == 0x08_0014 && lo {
                    self.write_flip(val as u8);
                } else if addr == 0x08_0018 && lo {
                    self.bgbank = val as u8;
                } else {
                    let off = ((addr - 0x08_0010) >> 1) as usize;
                    let slot = match off {
                        0 => Some(3),
                        1 => Some(2),
                        5 => Some(1),
                        6 => Some(0),
                        _ => None,
                    };
                    if let Some(s) = slot {
                        self.vscroll[s] = Self::combine_word(self.vscroll[s], val, hi, lo);
                    }
                }
            }
            0x08_0010 if self.spec.machine == Nmk16Machine::Tharrierb => {
                if lo {
                    self.mcu68705_irq = (val & 1) == 0;
                }
            }
            0x08_0012 if self.spec.machine == Nmk16Machine::Tharrierb => {
                if lo {
                    self.mcu68705_in_latch = val as u8;
                }
            }
            0x08_0014 => {
                if lo {
                    self.write_flip(val as u8);
                }
            }
            0x08_0016 => self.write_nmk004_watchdog(val),
            0x08_0018 => {
                if lo {
                    self.bgbank = val as u8;
                }
            }
            0x08_001E => {
                if let Some(ref mut seibu) = self.seibu_audio {
                    seibu.main_mustb_w(val, lo, hi);
                } else if lo {
                    self.write_sound_cmd(val as u8);
                }
            }
            0x08_4000..=0x08_4007
                if matches!(self.spec.machine, Nmk16Machine::Strahl | Nmk16Machine::Strahljbl) =>
            {
                if lo {
                    self.write_scroll_byte(0, ((addr - 0x08_4000) >> 1) as usize, val as u8);
                }
            }
            0x08_4000 => {
                if lo {
                    if self.spec.machine == Nmk16Machine::Bioship {
                        self.bioship_bg_bank = val as u8;
                    } else if matches!(self.params.audio, AudioArch::DirectDualOkiNmk112 { .. }) {
                        self.oki[0].write(val as u8, &self.oki_rom[0].view);
                    }
                }
            }
            0x08_4010 => {
                if lo && matches!(self.params.audio, AudioArch::DirectDualOkiNmk112 { .. }) {
                    self.oki[1].write(val as u8, &self.oki_rom[1].view);
                }
            }
            0x08_4020..=0x08_402F => {
                if lo && matches!(self.params.audio, AudioArch::DirectDualOkiNmk112 { .. }) {
                    let chip = self.nmk112.write(((addr - 0x08_4020) >> 1) as usize, val as u8);
                    self.oki_rom[chip].rebuild(Some(&self.nmk112));
                }
            }
            0x08_8000..=0x08_8007
                if matches!(self.spec.machine, Nmk16Machine::Strahl | Nmk16Machine::Strahljbl) =>
            {
                if lo {
                    self.write_scroll_byte(1, ((addr - 0x08_8000) >> 1) as usize, val as u8);
                }
            }
            0x08_8000..=0x08_87FF
                if !matches!(self.spec.machine, Nmk16Machine::Strahl | Nmk16Machine::Strahljbl) =>
            {
                let idx = ((addr - 0x08_8000) >> 1) as usize;
                let nv = Self::combine_word(self.palette_ram[idx], val, hi, lo);
                self.write_palette_word(idx, nv);
            }
            0x08_C000..=0x08_C7FF => {
                if matches!(self.spec.machine, Nmk16Machine::Strahl | Nmk16Machine::Strahljbl) {
                    let idx = ((addr - 0x08_C000) >> 1) as usize;
                    let nv = Self::combine_word(self.palette_ram[idx], val, hi, lo);
                    self.write_palette_word(idx, nv);
                } else if matches!(
                    self.spec.machine,
                    Nmk16Machine::Mustang
                        | Nmk16Machine::Mustangb
                        | Nmk16Machine::Mustangb3
                        | Nmk16Machine::Twinactn
                ) {
                    if addr == 0x08_C000 {
                        match val & 0xFF00 {
                            0x0000 => {
                                self.mustang_bg_xscroll = (self.mustang_bg_xscroll & 0x00FF)
                                    | (i32::from(val & 0xFF) << 8);
                            }
                            0x0100 => {
                                self.mustang_bg_xscroll =
                                    (self.mustang_bg_xscroll & 0xFF00) | i32::from(val & 0xFF);
                            }
                            _ => {}
                        }
                    }
                } else if self.spec.machine == Nmk16Machine::Vandyke {
                    if addr < 0x08_C008 {
                        let idx = ((addr - 0x08_C000) >> 1) as usize;
                        self.vscroll[idx] = Self::combine_word(self.vscroll[idx], val, hi, lo);
                    }
                } else if self.spec.machine == Nmk16Machine::Bioship {
                    if addr < 0x08_C008 && hi {
                        self.write_scroll_byte(
                            1,
                            ((addr - 0x08_C000) >> 1) as usize,
                            (val >> 8) as u8,
                        );
                    } else if (0x08_C010..0x08_C018).contains(&addr) && hi {
                        self.write_scroll_byte(
                            0,
                            ((addr - 0x08_C010) >> 1) as usize,
                            (val >> 8) as u8,
                        );
                    }
                } else if matches!(self.params.video, VideoMode::Gunnail) {
                    if addr < 0x08_C200 {
                        let idx = ((addr - 0x08_C000) >> 1) as usize;
                        self.gunnail_scrollram[idx] =
                            Self::combine_word(self.gunnail_scrollram[idx], val, hi, lo);
                    } else if addr < 0x08_C400 {
                        let idx = ((addr - 0x08_C200) >> 1) as usize;
                        self.gunnail_scrollramy[idx] =
                            Self::combine_word(self.gunnail_scrollramy[idx], val, hi, lo);
                    }
                } else if addr < 0x08_C008 && lo {
                    self.write_scroll_byte(0, ((addr - 0x08_C000) >> 1) as usize, val as u8);
                }
            }
            0x09_0000..=0x09_3FFF => {
                let layer = usize::from(self.spec.machine == Nmk16Machine::Bioship);
                let idx = ((addr - 0x09_0000) >> 1) as usize;
                self.bgvideoram[layer][idx] =
                    Self::combine_word(self.bgvideoram[layer][idx], val, hi, lo);
            }
            0x09_4000..=0x09_7FFF => {
                if self.spec.machine == Nmk16Machine::Tomagic && addr == 0x09_4000 && lo {
                    self.oki[0].write(val as u8, &self.oki_rom[0].view);
                } else if matches!(self.params.video, VideoMode::Bjtwin) {
                    if addr == 0x09_4000 && lo {
                        self.bgbank = val as u8;
                    } else if addr == 0x09_4002 && lo {
                        self.bjtwin_scrolly = -i32::from(val as u8);
                    }
                } else if matches!(
                    self.spec.machine,
                    Nmk16Machine::Strahl | Nmk16Machine::Strahljbl
                ) {
                    let idx = ((addr - 0x09_4000) >> 1) as usize;
                    self.bgvideoram[1][idx] =
                        Self::combine_word(self.bgvideoram[1][idx], val, hi, lo);
                } else {
                    let idx = ((addr - 0x09_4000) >> 1) as usize;
                    self.extra_ram[idx] = Self::combine_word(self.extra_ram[idx], val, hi, lo);
                }
            }
            0x09_8000..=0x09_BFFF => {
                let idx = ((addr - 0x09_8000) >> 1) as usize;
                self.extra_ram[idx] = Self::combine_word(self.extra_ram[idx], val, hi, lo);
            }
            0x09_C000..=0x09_DFFF => {
                if matches!(self.params.video, VideoMode::Bjtwin) {
                    let idx = (((addr - 0x09_C000) & 0x0FFF) >> 1) as usize;
                    self.bgvideoram[0][idx] =
                        Self::combine_word(self.bgvideoram[0][idx], val, hi, lo);
                } else if matches!(
                    self.spec.machine,
                    Nmk16Machine::Vandyke
                        | Nmk16Machine::Vandykeb
                        | Nmk16Machine::Tharrier
                        | Nmk16Machine::Tharrierb
                        | Nmk16Machine::Manybloc
                ) {
                    if (0x09_D000..0x09_D800).contains(&addr) {
                        let idx = ((addr - 0x09_D000) >> 1) as usize;
                        self.txvideoram[idx] =
                            Self::combine_word(self.txvideoram[idx], val, hi, lo);
                    } else if self.spec.machine == Nmk16Machine::Manybloc && addr < 0x09_D000 {
                        let idx = ((addr - 0x09_C000) >> 1) as usize;
                        self.gunnail_scrollram[idx] =
                            Self::combine_word(self.gunnail_scrollram[idx], val, hi, lo);
                    } else {
                        let idx = (((addr - 0x09_C000) >> 1) as usize) & 0x1FFF;
                        self.extra_ram[idx] = Self::combine_word(self.extra_ram[idx], val, hi, lo);
                    }
                } else {
                    let mask = self.txvideoram.len() - 1;
                    let idx = (((addr - 0x09_C000) >> 1) as usize) & mask;
                    self.txvideoram[idx] = Self::combine_word(self.txvideoram[idx], val, hi, lo);
                }
            }
            0x0F_0000..=0x0F_FFFF => {
                let idx = ((addr - 0x0F_0000) >> 1) as usize;
                let nv = Self::combine_word(self.read_mainram_word(idx), val, hi, lo);
                self.write_mainram_word(idx, nv);
            }
            0x19_4000 if self.spec.machine == Nmk16Machine::Gunnailb && lo => {
                self.oki[0].write(val as u8, &self.oki_rom[0].view);
            }
            _ => {}
        }
    }

    fn bus_read_word_acrobatm(&mut self, addr: u32) -> u16 {
        match addr {
            0x00_0000..=0x03_FFFF => self.read_rom_word(addr),
            0x08_0000..=0x08_FFFF => self.read_mainram_word(((addr - 0x08_0000) >> 1) as usize),
            0x0C_0000 => self.in0,
            0x0C_0002 => self.in1,
            0x0C_0008 => self.dsw1,
            0x0C_000A => self.dsw2,
            0x0C_000E => u16::from(self.read_sound_reply()),
            0x0C_4000..=0x0C_45FF => self.palette_ram[((addr - 0x0C_4000) >> 1) as usize],
            0x0C_C000..=0x0C_FFFF => self.bgvideoram[0][((addr - 0x0C_C000) >> 1) as usize],
            0x0D_4000..=0x0D_47FF => self.txvideoram[((addr - 0x0D_4000) >> 1) as usize],
            _ => 0xFFFF,
        }
    }

    fn bus_write_word_acrobatm(&mut self, addr: u32, val: u16, hi: bool, lo: bool) {
        match addr {
            0x08_0000..=0x08_FFFF => {
                let idx = ((addr - 0x08_0000) >> 1) as usize;
                let nv = Self::combine_word(self.read_mainram_word(idx), val, hi, lo);
                self.write_mainram_word(idx, nv);
            }
            0x0C_0014 if lo => self.write_flip(val as u8),
            0x0C_0016 => self.write_nmk004_watchdog(val),
            0x0C_0018 if lo => self.bgbank = val as u8,
            0x0C_001E => {
                if let Some(ref mut seibu) = self.seibu_audio {
                    seibu.main_mustb_w(val, lo, hi);
                } else if lo {
                    self.write_sound_cmd(val as u8);
                }
            }
            0x0C_4000..=0x0C_45FF => {
                let idx = ((addr - 0x0C_4000) >> 1) as usize;
                let nv = Self::combine_word(self.palette_ram[idx], val, hi, lo);
                self.write_palette_word(idx, nv);
            }
            0x0C_8000..=0x0C_8007 if lo => {
                self.write_scroll_byte(0, ((addr - 0x0C_8000) >> 1) as usize, val as u8);
            }
            0x0C_C000..=0x0C_FFFF => {
                let idx = ((addr - 0x0C_C000) >> 1) as usize;
                self.bgvideoram[0][idx] = Self::combine_word(self.bgvideoram[0][idx], val, hi, lo);
            }
            0x0D_4000..=0x0D_47FF => {
                let idx = ((addr - 0x0D_4000) >> 1) as usize;
                self.txvideoram[idx] = Self::combine_word(self.txvideoram[idx], val, hi, lo);
            }
            _ => {}
        }
    }

    fn bus_read_word_tdragon(&mut self, addr: u32) -> u16 {
        match addr {
            0x00_0000..=0x03_FFFF => self.read_rom_word(addr),
            0x04_4022 => {
                if self.spec.machine == Nmk16Machine::Tdragonb {
                    0x0003
                } else {
                    0x0000
                }
            }
            0x06_0000..=0x06_0021 if self.spec.machine == Nmk16Machine::Tdragonb3 => 0x00EE,
            0x08_0000..=0x0B_FFFF => {
                if self.spec.machine == Nmk16Machine::Tdragonb2
                    && (0x08_E294..=0x08_E925).contains(&addr)
                {
                    self.in1
                } else {
                    self.read_mainram_word(((addr & 0xFFFF) >> 1) as usize)
                }
            }
            0x0C_0000..=0x0C_001F | 0x0E_0000..=0x0E_001F => match addr & 0x1F {
                0x00 => self.in0,
                0x02 => {
                    if self.spec.machine == Nmk16Machine::Tdragonb2 {
                        0xFFFF
                    } else {
                        self.in1
                    }
                }
                0x04 => self.in1,
                0x06 => self.dsw1,
                0x08 => self.dsw1,
                0x0A => self.dsw2,
                // Unmapped on S.S. Mission's board (MAME `ssmissin_map`): 0.
                0x0E if self.spec.machine == Nmk16Machine::Ssmissin => 0,
                0x0E => u16::from(self.read_sound_reply()),
                _ => 0xFFFF,
            },
            0x0C_8000..=0x0C_87FF => self.palette_ram[((addr - 0x0C_8000) >> 1) as usize],
            0x0C_C000..=0x0C_FFFF => self.bgvideoram[0][((addr - 0x0C_C000) >> 1) as usize],
            0x0D_0000..=0x0D_1FFF => self.txvideoram[(((addr - 0x0D_0000) & 0x07FF) >> 1) as usize],
            _ => 0xFFFF,
        }
    }

    fn bus_write_word_tdragon(&mut self, addr: u32, val: u16, hi: bool, lo: bool) {
        match addr {
            0x08_0000..=0x0B_FFFF => {
                let idx = ((addr & 0xFFFF) >> 1) as usize;
                let nv = Self::combine_word(self.read_mainram_word(idx), val, hi, lo);
                self.write_mainram_word(idx, nv);
            }
            0x0C_0000..=0x0C_001F | 0x0E_0000..=0x0E_001F => match addr & 0x1F {
                0x08 if lo && self.spec.machine == Nmk16Machine::Tdragonb2 => {
                    self.oki_rom[0].set_bank((val & 3) as u8, None);
                }
                0x14 if lo => self.write_flip(val as u8),
                0x16 => self.write_nmk004_watchdog(val),
                0x18 if lo => self.bgbank = val as u8,
                0x1E => {
                    if self.spec.machine == Nmk16Machine::Tdragonb2 {
                        if lo {
                            self.oki[0].write(val as u8, &self.oki_rom[0].view);
                        }
                    } else if let Some(ref mut seibu) = self.seibu_audio {
                        seibu.main_mustb_w(val, lo, hi);
                    } else if lo {
                        self.write_sound_cmd(val as u8);
                    }
                }
                _ => {}
            },
            0x0C_4000..=0x0C_4007 => {
                if self.spec.machine == Nmk16Machine::Tdragonb2 {
                    if addr == 0x0C_4000 {
                        self.scroll[0][0] = (val >> 8) as u8;
                        self.scroll[0][1] = val as u8;
                    } else if addr == 0x0C_4004 {
                        self.scroll[0][2] = (val >> 8) as u8;
                        self.scroll[0][3] = val as u8;
                    }
                } else if lo {
                    self.write_scroll_byte(0, ((addr - 0x0C_4000) >> 1) as usize, val as u8);
                }
            }
            0x0C_8000..=0x0C_87FF => {
                let idx = ((addr - 0x0C_8000) >> 1) as usize;
                let nv = Self::combine_word(self.palette_ram[idx], val, hi, lo);
                self.write_palette_word(idx, nv);
            }
            0x0C_C000..=0x0C_FFFF => {
                let idx = ((addr - 0x0C_C000) >> 1) as usize;
                self.bgvideoram[0][idx] = Self::combine_word(self.bgvideoram[0][idx], val, hi, lo);
            }
            0x0D_0000..=0x0D_1FFF => {
                let idx = (((addr - 0x0D_0000) & 0x07FF) >> 1) as usize;
                self.txvideoram[idx] = Self::combine_word(self.txvideoram[idx], val, hi, lo);
            }
            _ => {}
        }
    }

    fn bus_read_word_macross2(&mut self, addr: u32) -> u16 {
        match addr {
            0x00_0000..=0x07_FFFF => self.read_rom_word(addr),
            0x10_0000 => self.in0,
            0x10_0002 => self.in1,
            0x10_0008 => self.dsw1,
            0x10_000A => {
                if self.spec.machine == Nmk16Machine::Tdragon3h {
                    u16::from(self.soundlatch_sub_to_main)
                } else {
                    self.dsw2
                }
            }
            0x10_000E => {
                if self.spec.machine == Nmk16Machine::Tdragon3h {
                    self.dsw2
                } else {
                    u16::from(self.soundlatch_sub_to_main)
                }
            }
            0x12_0000..=0x12_07FF => self.palette_ram[((addr - 0x12_0000) >> 1) as usize],
            0x13_0000..=0x13_01FF if self.spec.machine == Nmk16Machine::Raphero => {
                self.gunnail_scrollram[((addr - 0x13_0000) >> 1) as usize]
            }
            0x13_0200..=0x13_03FF if self.spec.machine == Nmk16Machine::Raphero => {
                self.gunnail_scrollramy[((addr - 0x13_0200) >> 1) as usize]
            }
            0x14_0000..=0x14_FFFF => self.bgvideoram[0][((addr - 0x14_0000) >> 1) as usize],
            0x17_0000..=0x17_1FFF => self.txvideoram[(((addr - 0x17_0000) & 0x0FFF) >> 1) as usize],
            0x1F_0000..=0x1F_FFFF => self.read_mainram_word(((addr - 0x1F_0000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn bus_write_word_macross2(&mut self, addr: u32, val: u16, hi: bool, lo: bool) {
        match addr {
            0x10_0014 if lo => self.write_flip(val as u8),
            0x10_0016 => {
                if self.spec.machine != Nmk16Machine::Raphero {
                    let hold_reset = val == 0;
                    if hold_reset
                        && !self.audio_reset
                        && let Some(ref mut z) = self.audio_z80
                    {
                        z.reset();
                    }
                    self.audio_reset = hold_reset;
                }
            }
            0x10_0018 if lo => self.bgbank = val as u8,
            0x10_001E if lo => self.write_sound_cmd(val as u8),
            0x12_0000..=0x12_07FF => {
                let idx = ((addr - 0x12_0000) >> 1) as usize;
                let nv = Self::combine_word(self.palette_ram[idx], val, hi, lo);
                self.write_palette_word(idx, nv);
            }
            0x13_0000..=0x13_03FF => {
                if self.spec.machine == Nmk16Machine::Raphero {
                    if addr < 0x13_0200 {
                        let idx = ((addr - 0x13_0000) >> 1) as usize;
                        self.gunnail_scrollram[idx] =
                            Self::combine_word(self.gunnail_scrollram[idx], val, hi, lo);
                        if idx == 0 {
                            let banks = (self.bgvideoram[0].len() / 0x2000).max(1);
                            self.tilerambank =
                                usize::from(self.gunnail_scrollram[0] >> 12) & (banks - 1);
                        }
                    } else {
                        let idx = ((addr - 0x13_0200) >> 1) as usize;
                        self.gunnail_scrollramy[idx] =
                            Self::combine_word(self.gunnail_scrollramy[idx], val, hi, lo);
                    }
                } else if addr < 0x13_0008 && lo {
                    self.write_scroll_byte(0, ((addr - 0x13_0000) >> 1) as usize, val as u8);
                }
            }
            0x14_0000..=0x14_FFFF => {
                let idx = ((addr - 0x14_0000) >> 1) as usize;
                self.bgvideoram[0][idx] = Self::combine_word(self.bgvideoram[0][idx], val, hi, lo);
            }
            0x17_0000..=0x17_1FFF => {
                let idx = (((addr - 0x17_0000) & 0x0FFF) >> 1) as usize;
                self.txvideoram[idx] = Self::combine_word(self.txvideoram[idx], val, hi, lo);
            }
            0x1F_0000..=0x1F_FFFF => {
                let idx = ((addr - 0x1F_0000) >> 1) as usize;
                let nv = Self::combine_word(self.read_mainram_word(idx), val, hi, lo);
                self.write_mainram_word(idx, nv);
            }
            _ => {}
        }
    }

    fn bus_read_word_powerins(&mut self, addr: u32) -> u16 {
        match addr {
            0x00_0000..=0x0F_FFFF => self.read_rom_word(addr),
            0x10_0000 => self.in0,
            0x10_0002 => self.in1,
            0x10_0008 => self.dsw1,
            0x10_000A => self.dsw2,
            0x10_003E if self.spec.machine == Nmk16Machine::Powerinsa => {
                u16::from(self.oki[0].read_status())
            }
            0x12_0000..=0x12_0FFF => self.palette_ram[((addr - 0x12_0000) >> 1) as usize],
            0x14_0000..=0x14_3FFF => self.bgvideoram[0][((addr - 0x14_0000) >> 1) as usize],
            0x17_0000..=0x17_1FFF => self.txvideoram[(((addr - 0x17_0000) & 0x0FFF) >> 1) as usize],
            0x18_0000..=0x18_FFFF => self.read_mainram_word(((addr - 0x18_0000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn bus_write_word_powerins(&mut self, addr: u32, val: u16, hi: bool, lo: bool) {
        match addr {
            0x10_0014 if lo => self.write_flip(val as u8),
            0x10_0018 if lo => self.bgbank = val as u8,
            0x10_001E if lo => self.write_sound_cmd(val as u8),
            0x10_0030 if lo && self.spec.machine == Nmk16Machine::Powerinsa => {
                self.oki_rom[0].set_bank((val & 7) as u8, None);
            }
            0x10_003E if lo && self.spec.machine == Nmk16Machine::Powerinsa => {
                self.oki[0].write(val as u8, &self.oki_rom[0].view);
            }
            0x12_0000..=0x12_0FFF => {
                let idx = ((addr - 0x12_0000) >> 1) as usize;
                let nv = Self::combine_word(self.palette_ram[idx], val, hi, lo);
                self.write_palette_word(idx, nv);
            }
            0x13_0000..=0x13_0007 if lo => {
                self.write_scroll_byte(0, ((addr - 0x13_0000) >> 1) as usize, val as u8);
            }
            0x14_0000..=0x14_3FFF => {
                let idx = ((addr - 0x14_0000) >> 1) as usize;
                self.bgvideoram[0][idx] = Self::combine_word(self.bgvideoram[0][idx], val, hi, lo);
            }
            0x17_0000..=0x17_1FFF => {
                let idx = (((addr - 0x17_0000) & 0x0FFF) >> 1) as usize;
                self.txvideoram[idx] = Self::combine_word(self.txvideoram[idx], val, hi, lo);
            }
            0x18_0000..=0x18_FFFF => {
                let idx = ((addr - 0x18_0000) >> 1) as usize;
                let nv = Self::combine_word(self.read_mainram_word(idx), val, hi, lo);
                self.write_mainram_word(idx, nv);
            }
            _ => {}
        }
    }

    fn bus_read_word_afega(&mut self, addr: u32) -> u16 {
        match addr {
            0x00_0000..=0x07_FFFF => self.read_rom_word(addr),
            0x08_0000 => self.in0,
            0x08_0002 => self.in1,
            0x08_0004 => self.dsw1,
            0x08_0012 => 0x0100,
            0x08_8000..=0x08_85FF => self.palette_ram[((addr - 0x08_8000) >> 1) as usize],
            0x08_C000..=0x08_C003 => self.afega_scroll[0][((addr - 0x08_C000) >> 1) as usize],
            0x08_C004..=0x08_C007 => self.afega_scroll[1][((addr - 0x08_C004) >> 1) as usize],
            0x09_0000..=0x09_3FFF => self.bgvideoram[0][((addr - 0x09_0000) >> 1) as usize],
            0x09_C000..=0x09_C7FF => self.txvideoram[((addr - 0x09_C000) >> 1) as usize],
            0x0C_0000..=0x0C_FFFF | 0x0F_0000..=0x0F_FFFF => {
                self.read_mainram_word(((addr & 0xFFFF) >> 1) as usize)
            }
            _ => 0xFFFF,
        }
    }

    fn bus_write_word_afega(&mut self, addr: u32, val: u16, hi: bool, lo: bool) {
        match addr {
            0x08_001E if lo => self.write_sound_cmd(val as u8),
            0x08_4000..=0x08_4003 | 0x08_C000..=0x08_C003 => {
                let idx = ((addr & 2) >> 1) as usize;
                self.afega_scroll[0][idx] =
                    Self::combine_word(self.afega_scroll[0][idx], val, hi, lo);
            }
            0x08_4004..=0x08_4007 | 0x08_C004..=0x08_C007 => {
                let idx = ((addr & 2) >> 1) as usize;
                self.afega_scroll[1][idx] =
                    Self::combine_word(self.afega_scroll[1][idx], val, hi, lo);
            }
            0x08_8000..=0x08_85FF => {
                let idx = ((addr - 0x08_8000) >> 1) as usize;
                let nv = Self::combine_word(self.palette_ram[idx], val, hi, lo);
                self.write_palette_word(idx, nv);
            }
            0x09_0000..=0x09_3FFF => {
                let idx = ((addr - 0x09_0000) >> 1) as usize;
                self.bgvideoram[0][idx] = Self::combine_word(self.bgvideoram[0][idx], val, hi, lo);
            }
            0x09_C000..=0x09_C7FF => {
                let idx = ((addr - 0x09_C000) >> 1) as usize;
                self.txvideoram[idx] = Self::combine_word(self.txvideoram[idx], val, hi, lo);
            }
            0x0C_0000..=0x0C_FFFF | 0x0F_0000..=0x0F_FFFF => {
                let idx = ((addr & 0xFFFF) >> 1) as usize;
                let nv = Self::combine_word(self.read_mainram_word(idx), val, hi, lo);
                self.write_mainram_word(idx, nv);
            }
            _ => {}
        }
    }

    fn bus_read_word_firehawk(&mut self, addr: u32) -> u16 {
        match addr {
            0x00_0000..=0x0F_FFFF => self.read_rom_word(addr),
            0x28_0000..=0x2F_FFFF => self.bus_read_word_afega(addr - 0x20_0000),
            0x3C_0000..=0x3C_FFFF | 0x3F_0000..=0x3F_FFFF => {
                self.read_mainram_word(((addr & 0xFFFF) >> 1) as usize)
            }
            _ => 0xFFFF,
        }
    }

    fn bus_write_word_firehawk(&mut self, addr: u32, val: u16, hi: bool, lo: bool) {
        match addr {
            0x28_0000..=0x2F_FFFF => self.bus_write_word_afega(addr - 0x20_0000, val, hi, lo),
            0x3C_0000..=0x3C_FFFF | 0x3F_0000..=0x3F_FFFF => {
                let idx = ((addr & 0xFFFF) >> 1) as usize;
                let nv = Self::combine_word(self.read_mainram_word(idx), val, hi, lo);
                self.write_mainram_word(idx, nv);
            }
            _ => {}
        }
    }

    /// Gains of the YM2203's FM and SSG: 1.2 and 0.5 but for Power Instinct's 2.0.
    fn opn_gains(&self) -> (i32, i32) {
        let (fm, ssg) =
            if self.params.mem == MemLayout::Powerins { (2.0, 2.0) } else { (1.20, 0.50) };
        (route(fm, YM2203_FM), route(ssg, YM2203_SSG))
    }

    fn step_audio_scanline(&mut self, dur_secs: f64, render_audio: bool) {
        match self.params.audio {
            AudioArch::Nmk004 { .. } => {
                if let Some(ref mut n) = self.nmk004 {
                    n.step_time(dur_secs, render_audio);
                }
            }
            AudioArch::Seibu { .. } => {
                if let Some(ref mut s) = self.seibu_audio {
                    s.step_time(dur_secs, render_audio);
                }
            }
            AudioArch::DirectDualOkiNmk112 { oki_hz } => {
                let rate = f64::from(oki_hz) / 165.0;
                for ch in 0..2 {
                    self.oki_phase[ch] += dur_secs * rate;
                    let n = self.oki_phase[ch] as u32;
                    self.oki_phase[ch] -= f64::from(n);
                    for _ in 0..n {
                        let s = self.oki[ch].step_sample(&self.oki_rom[ch].view);
                        if render_audio {
                            self.oki_buf[ch].push(s);
                        }
                    }
                }
            }
            AudioArch::DirectSingleOki { oki_hz, .. } => {
                let rate = f64::from(oki_hz) / 165.0;
                self.oki_phase[0] += dur_secs * rate;
                let n = self.oki_phase[0] as u32;
                self.oki_phase[0] -= f64::from(n);
                for _ in 0..n {
                    let s = self.oki[0].step_sample(&self.oki_rom[0].view);
                    if render_audio {
                        self.oki_buf[0].push(s);
                    }
                }
            }
            AudioArch::Z80Macross2 {
                z80_hz,
                ym_hz,
                oki_hz,
                has_ym,
                has_oki0,
                fake_ym_irq_hz,
                banked_rom,
            } => {
                if has_ym {
                    let ym_rate =
                        f64::from(ym_hz) / f64::from(self.ym2203.prescaler.clocks_per_sample());
                    self.ym_phase += dur_secs * ym_rate;
                    let ym_n = self.ym_phase as u32;
                    self.ym_phase -= f64::from(ym_n);
                    if render_audio {
                        let (fm, ssg) = self.opn_gains();
                        for _ in 0..ym_n {
                            self.ym_buf.push(half(self.ym2203.step_sample_mixed(fm, ssg)));
                        }
                    } else if ym_n > 0 {
                        self.ym2203.step_timers_only(ym_n);
                    }
                } else if fake_ym_irq_hz > 0 {
                    self.fake_ym_irq_rem += dur_secs * f64::from(fake_ym_irq_hz);
                    if self.fake_ym_irq_rem >= 1.0 {
                        self.fake_ym_irq_rem -= 1.0;
                        self.fake_ym_irq_pending = true;
                    }
                }

                if !self.audio_reset && !self.audio_rom.is_empty() {
                    let cyc_f = dur_secs * f64::from(z80_hz) + self.audio_cpu_rem;
                    let cyc = cyc_f as u64;
                    self.audio_cpu_rem = cyc_f - (cyc as f64);
                    if let Some(mut z80) = self.audio_z80.take() {
                        let until = z80.cycles().wrapping_add(cyc);
                        let mut bus = Macross2AudioBus {
                            drv: self,
                            has_ym,
                            has_oki0,
                            banked_rom,
                            powerins_bootleg: fake_ym_irq_hz > 0,
                        };
                        z80.run(&mut bus, until);
                        self.audio_z80 = Some(z80);
                    }
                }

                let oki_rate = f64::from(oki_hz) / 165.0;
                for ch in 0..2 {
                    if ch == 0 && !has_oki0 {
                        continue;
                    }
                    self.oki_phase[ch] += dur_secs * oki_rate;
                    let n = self.oki_phase[ch] as u32;
                    self.oki_phase[ch] -= f64::from(n);
                    for _ in 0..n {
                        let s = self.oki[ch].step_sample(&self.oki_rom[ch].view);
                        if render_audio {
                            self.oki_buf[ch].push(s);
                        }
                    }
                }
            }
            AudioArch::TlcsRaphero => {
                let ym_rate = 1_500_000.0 / f64::from(self.ym2203.prescaler.clocks_per_sample());
                self.ym_phase += dur_secs * ym_rate;
                let ym_n = self.ym_phase as u32;
                self.ym_phase -= f64::from(ym_n);
                if render_audio {
                    let (fm, ssg) = self.opn_gains();
                    for _ in 0..ym_n {
                        self.ym_buf.push(half(self.ym2203.step_sample_mixed(fm, ssg)));
                    }
                } else if ym_n > 0 {
                    self.ym2203.step_timers_only(ym_n);
                }

                let states_f = dur_secs * 4_000_000.0 + self.audio_cpu_rem;
                let states = states_f as u32;
                self.audio_cpu_rem = states_f - f64::from(states);
                if states > 0
                    && !self.audio_rom.is_empty()
                    && let Some(mut tlcs) = self.audio_tlcs.take()
                {
                    tlcs.set_int0(self.ym2203.irq());
                    let mut bus = RapheroAudioBus { drv: self };
                    tlcs.run(&mut bus, states);
                    tlcs.set_int0(self.ym2203.irq());
                    self.audio_tlcs = Some(tlcs);
                }

                let oki_rate = 4_000_000.0 / 165.0;
                for ch in 0..2 {
                    self.oki_phase[ch] += dur_secs * oki_rate;
                    let n = self.oki_phase[ch] as u32;
                    self.oki_phase[ch] -= f64::from(n);
                    for _ in 0..n {
                        let s = self.oki[ch].step_sample(&self.oki_rom[ch].view);
                        if render_audio {
                            self.oki_buf[ch].push(s);
                        }
                    }
                }
            }
            AudioArch::Z80Tharrier { z80_hz, ym_hz, oki_hz, banked_oki } => {
                let ym_rate =
                    f64::from(ym_hz) / f64::from(self.ym2203.prescaler.clocks_per_sample());
                self.ym_phase += dur_secs * ym_rate;
                let ym_n = self.ym_phase as u32;
                self.ym_phase -= f64::from(ym_n);
                if render_audio {
                    let (fm, ssg) = self.opn_gains();
                    for _ in 0..ym_n {
                        self.ym_buf.push(half(self.ym2203.step_sample_mixed(fm, ssg)));
                    }
                } else if ym_n > 0 {
                    self.ym2203.step_timers_only(ym_n);
                }

                let cyc_f = dur_secs * f64::from(z80_hz) + self.audio_cpu_rem;
                let cyc = cyc_f as u64;
                self.audio_cpu_rem = cyc_f - (cyc as f64);
                if cyc > 0
                    && !self.audio_rom.is_empty()
                    && let Some(mut z80) = self.audio_z80.take()
                {
                    let until = z80.cycles().wrapping_add(cyc);
                    let mut bus = TharrierAudioBus { drv: self, banked_oki };
                    z80.run(&mut bus, until);
                    self.audio_z80 = Some(z80);
                }

                let oki_rate = f64::from(oki_hz) / 165.0;
                for ch in 0..2 {
                    self.oki_phase[ch] += dur_secs * oki_rate;
                    let n = self.oki_phase[ch] as u32;
                    self.oki_phase[ch] -= f64::from(n);
                    for _ in 0..n {
                        let s = self.oki[ch].step_sample(&self.oki_rom[ch].view);
                        if render_audio {
                            self.oki_buf[ch].push(s);
                        }
                    }
                }
            }
            AudioArch::Z80Ssmissin { z80_hz, oki_hz, .. } => {
                let cyc_f = dur_secs * f64::from(z80_hz) + self.audio_cpu_rem;
                let cyc = cyc_f as u64;
                self.audio_cpu_rem = cyc_f - (cyc as f64);
                if cyc > 0
                    && !self.audio_rom.is_empty()
                    && let Some(mut z80) = self.audio_z80.take()
                {
                    let until = z80.cycles().wrapping_add(cyc);
                    let mut bus = SsmissinAudioBus { drv: self };
                    z80.run(&mut bus, until);
                    self.audio_z80 = Some(z80);
                }
                let oki_rate = f64::from(oki_hz) / 132.0;
                self.oki_phase[0] += dur_secs * oki_rate;
                let n = self.oki_phase[0] as u32;
                self.oki_phase[0] -= f64::from(n);
                for _ in 0..n {
                    let s = self.oki[0].step_sample(&self.oki_rom[0].view);
                    if render_audio {
                        self.oki_buf[0].push(s);
                    }
                }
            }
            AudioArch::Z80Gunnailb { z80_hz, ym_hz, oki_hz, opl2 } => {
                if opl2 {
                    let ym_rate = f64::from(ym_hz) / 72.0;
                    self.ym_phase += dur_secs * ym_rate;
                    let ym_n = self.ym_phase as u32;
                    self.ym_phase -= f64::from(ym_n);
                    if render_audio {
                        for _ in 0..ym_n {
                            self.ym_buf.push(self.ym3812.step_sample());
                        }
                    } else if ym_n > 0 {
                        self.ym3812.step_timers_only(ym_n);
                    }
                } else {
                    let ym_rate =
                        f64::from(ym_hz) / f64::from(self.ym2203.prescaler.clocks_per_sample());
                    self.ym_phase += dur_secs * ym_rate;
                    let ym_n = self.ym_phase as u32;
                    self.ym_phase -= f64::from(ym_n);
                    if render_audio {
                        let (fm, ssg) = self.opn_gains();
                        for _ in 0..ym_n {
                            self.ym_buf.push(half(self.ym2203.step_sample_mixed(fm, ssg)));
                        }
                    } else if ym_n > 0 {
                        self.ym2203.step_timers_only(ym_n);
                    }
                }
                let cyc_f = dur_secs * f64::from(z80_hz) + self.audio_cpu_rem;
                let cyc = cyc_f as u64;
                self.audio_cpu_rem = cyc_f - (cyc as f64);
                if cyc > 0
                    && !self.audio_rom.is_empty()
                    && let Some(mut z80) = self.audio_z80.take()
                {
                    let until = z80.cycles().wrapping_add(cyc);
                    let mut bus = GunnailbAudioBus { drv: self, opl2 };
                    z80.run(&mut bus, until);
                    self.audio_z80 = Some(z80);
                }
                let oki_rate = f64::from(oki_hz) / 165.0;
                self.oki_phase[0] += dur_secs * oki_rate;
                let n = self.oki_phase[0] as u32;
                self.oki_phase[0] -= f64::from(n);
                for _ in 0..n {
                    let s = self.oki[0].step_sample(&self.oki_rom[0].view);
                    if render_audio {
                        self.oki_buf[0].push(s);
                    }
                }
            }
            AudioArch::Z80AfegaYm2151 => {
                let ym_rate = 4_000_000.0 / 64.0;
                self.ym_phase += dur_secs * ym_rate;
                let ym_n = self.ym_phase as u32;
                self.ym_phase -= f64::from(ym_n);
                if render_audio {
                    for _ in 0..ym_n {
                        let (l, r) = self.ym2151.step_sample();
                        self.ym2151_buf.push(l);
                        self.ym2151_buf.push(r);
                    }
                } else if ym_n > 0 {
                    self.ym2151.step_timers_only(ym_n);
                }
                let cyc_f = dur_secs * 4_000_000.0 + self.audio_cpu_rem;
                let cyc = cyc_f as u64;
                self.audio_cpu_rem = cyc_f - (cyc as f64);
                if cyc > 0
                    && !self.audio_rom.is_empty()
                    && let Some(mut z80) = self.audio_z80.take()
                {
                    let until = z80.cycles().wrapping_add(cyc);
                    let mut bus = AfegaAudioBus { drv: self, dual_oki: false };
                    z80.run(&mut bus, until);
                    self.audio_z80 = Some(z80);
                }
                let oki_rate = 1_000_000.0 / 132.0;
                self.oki_phase[0] += dur_secs * oki_rate;
                let n = self.oki_phase[0] as u32;
                self.oki_phase[0] -= f64::from(n);
                for _ in 0..n {
                    let s = self.oki[0].step_sample(&self.oki_rom[0].view);
                    if render_audio {
                        self.oki_buf[0].push(s);
                    }
                }
            }
            AudioArch::Z80AfegaDualOki => {
                let cyc_f = dur_secs * 4_000_000.0 + self.audio_cpu_rem;
                let cyc = cyc_f as u64;
                self.audio_cpu_rem = cyc_f - (cyc as f64);
                if cyc > 0
                    && !self.audio_rom.is_empty()
                    && let Some(mut z80) = self.audio_z80.take()
                {
                    let until = z80.cycles().wrapping_add(cyc);
                    let mut bus = AfegaAudioBus { drv: self, dual_oki: true };
                    z80.run(&mut bus, until);
                    self.audio_z80 = Some(z80);
                }
                let oki_rate = 1_000_000.0 / 132.0;
                for ch in 0..2 {
                    self.oki_phase[ch] += dur_secs * oki_rate;
                    let n = self.oki_phase[ch] as u32;
                    self.oki_phase[ch] -= f64::from(n);
                    for _ in 0..n {
                        let s = self.oki[ch].step_sample(&self.oki_rom[ch].view);
                        if render_audio {
                            self.oki_buf[ch].push(s);
                        }
                    }
                }
            }
        }
    }

    fn finish_audio_frame(&mut self) {
        let out_frames = ((f64::from(DEFAULT_SAMPLE_RATE) / self.desc.screen.refresh_hz).round()
            as usize)
            .max(1);
        self.mixer.begin_frame(out_frames);
        match self.params.audio {
            AudioArch::Nmk004 { .. } => {
                if let Some(ref n) = self.nmk004 {
                    self.mixer.mix_resampled_mono(&n.ym_buf, DOUBLE);
                    self.mixer.mix_resampled_mono(&n.oki_buf[0], route(0.10, MSM6295));
                    self.mixer.mix_resampled_mono(&n.oki_buf[1], route(0.10, MSM6295));
                }
            }
            AudioArch::Seibu { .. } => {
                if let Some(ref s) = self.seibu_audio {
                    self.mixer.mix_resampled_mono(&s.ym_buf, route(1.0, OPL));
                    self.mixer.mix_resampled_mono(&s.oki_buf, route(0.40, MSM6295));
                }
            }
            AudioArch::Z80AfegaYm2151 => {
                self.mixer.mix_resampled_sum(&self.ym2151_buf, route(0.15, YM2151));
                self.mixer.mix_resampled_mono(&self.oki_buf[0], route(0.70, MSM6295));
            }
            AudioArch::Z80AfegaDualOki => {
                self.mixer.mix_resampled_mono(&self.oki_buf[0], route(1.0, MSM6295));
                self.mixer.mix_resampled_mono(&self.oki_buf[1], route(1.0, MSM6295));
            }
            AudioArch::DirectDualOkiNmk112 { .. } => {
                self.mixer.mix_resampled_mono(&self.oki_buf[0], route(0.20, MSM6295));
                self.mixer.mix_resampled_mono(&self.oki_buf[1], route(0.20, MSM6295));
            }
            AudioArch::DirectSingleOki { .. } | AudioArch::Z80Ssmissin { .. } => {
                self.mixer.mix_resampled_mono(&self.oki_buf[0], route(1.0, MSM6295));
            }
            _ => {
                let (ym, oki) = match self.params.audio {
                    AudioArch::Z80Gunnailb { opl2: true, .. } => (route(0.50, OPL), 0.50),
                    AudioArch::Z80Gunnailb { .. } => (DOUBLE, 0.80),
                    _ if matches!(self.params.mem, MemLayout::Powerins) => (DOUBLE, 0.15),
                    _ => (DOUBLE, 0.10),
                };
                self.mixer.mix_resampled_mono(&self.ym_buf, ym);
                self.mixer.mix_resampled_mono(&self.oki_buf[0], route(oki, MSM6295));
                self.mixer.mix_resampled_mono(&self.oki_buf[1], route(oki, MSM6295));
            }
        }
        let _ = self.mixer.finish_frame(false);
    }

    /// Maps logical `(col, row)` in a `256 x 32` 16x16 NMK tilemap to RAM word index
    /// (`tilemap_scan_pages` in `nmk16_v.cpp`).
    #[inline]
    const fn scan_pages(col: usize, row: usize) -> usize {
        (row & 0x0F) | ((col & 0xFF) << 4) | ((row & 0x10) << 8)
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_bg_16x16(
        &mut self,
        layer: usize,
        transparent: bool,
        use_tilerom: bool,
        use_bg2_rom: bool,
        is_8bpp: bool,
        is_powerins: bool,
        lsb_nibbles: bool,
        scrollx: i32,
        scrolly: i32,
        linescroll: bool,
    ) {
        let w = self.params.vis_width as usize;
        let h = self.params.vis_height as usize;
        let vis_min_x = self.params.vis_min_x;
        let vis_min_y = self.params.vis_min_y;
        let scrolldx = self.params.scrolldx;
        let flip_x = self.flip_screen_x;
        let flip_y = self.flip_screen_y;
        let flip_w = self.params.flip_screen_w;
        let flip_h = self.params.flip_screen_h;
        let color_base =
            if use_bg2_rom { self.params.bg2_color_base } else { self.params.bg_color_base };
        let rom = if use_bg2_rom { &self.bg2tile_rom } else { &self.bgtile_rom };
        if rom.is_empty() {
            return;
        }
        let bank_off = self.tilerambank << 13;
        let bgbank = usize::from(self.bgbank);
        let bioship_bank = usize::from(self.bioship_bg_bank) << 13;
        let vram = &self.bgvideoram[layer];
        let pal_len = self.palette_rgba.len();
        let fb = self.fb.rgba_mut();

        for fy in 0..h {
            let screen_y = vis_min_y + fy as i32;
            let eff_y = if flip_y { flip_h - 1 - screen_y } else { screen_y };

            let (line_sx, line_sy) = if linescroll {
                let y_idx = screen_y as usize;
                let yscr = i32::from(self.gunnail_scrollramy[0])
                    + i32::from(self.gunnail_scrollramy[y_idx & 0xFF]);
                let x_idx = (16 + fy) & 0x1FF;
                let xscr =
                    i32::from(self.gunnail_scrollram[0]) + i32::from(self.gunnail_scrollram[x_idx]);
                (xscr, yscr)
            } else {
                (scrollx, scrolly)
            };

            let map_y = (eff_y.wrapping_add(line_sy) as usize) & 0x1FF;
            let tile_row = map_y >> 4;
            let py = map_y & 15;
            let row_off = fy * w;

            for fx in 0..w {
                let screen_x = vis_min_x + fx as i32;
                let eff_x = if flip_x { flip_w - 1 - screen_x } else { screen_x };
                let map_x = (eff_x.wrapping_sub(scrolldx).wrapping_add(line_sx) as usize) & 0xFFF;
                let tile_col = map_x >> 4;
                let px = map_x & 15;

                let tile_idx = Self::scan_pages(tile_col, tile_row);
                let raw = if use_tilerom {
                    self.tilerom.get(bioship_bank | tile_idx).copied().unwrap_or(0)
                } else {
                    vram.get(bank_off | tile_idx).copied().unwrap_or(0)
                };

                let (pen, p_idx) = if is_8bpp {
                    let pen = tile_16x16_8bpp_afega(rom, usize::from(raw), px, py);
                    (pen, color_base + usize::from(pen))
                } else {
                    let (code, color) = if is_powerins {
                        let code = (usize::from(raw) & 0x7FF) | (bgbank << 11);
                        let color = (usize::from(raw) >> 12) | ((usize::from(raw) & 0x800) >> 7);
                        (code, color)
                    } else if use_tilerom {
                        (usize::from(raw) & 0xFFF, usize::from(raw >> 12))
                    } else {
                        ((usize::from(raw) & 0xFFF) | (bgbank << 12), usize::from(raw >> 12))
                    };
                    let pen = if lsb_nibbles {
                        tile_16x16_4bpp_lsb(rom, code, px, py)
                    } else {
                        tile_16x16_4bpp_msb(rom, code, px, py)
                    };
                    (pen, color_base + color * 16 + usize::from(pen))
                };

                if transparent && pen == 15 {
                    continue;
                }
                if p_idx < pal_len {
                    let dst = (row_off + fx) * 4;
                    fb[dst..dst + 4].copy_from_slice(&self.palette_rgba[p_idx]);
                }
            }
        }
    }

    fn draw_bjtwin_bg(&mut self) {
        let w = self.params.vis_width as usize;
        let h = self.params.vis_height as usize;
        let vis_min_x = self.params.vis_min_x;
        let vis_min_y = self.params.vis_min_y;
        let scrolldx = self.params.scrolldx;
        let flip_x = self.flip_screen_x;
        let flip_y = self.flip_screen_y;
        let flip_w = self.params.flip_screen_w;
        let flip_h = self.params.flip_screen_h;
        let bgbank = usize::from(self.bgbank);
        let scrolly = self.bjtwin_scrolly;
        let pal_len = self.palette_rgba.len();
        let fb = self.fb.rgba_mut();

        for fy in 0..h {
            let screen_y = vis_min_y + fy as i32;
            let eff_y = if flip_y { flip_h - 1 - screen_y } else { screen_y };
            let map_y = (eff_y.wrapping_add(scrolly) as usize) & 0xFF;
            let tile_row = map_y >> 3;
            let py = map_y & 7;
            let row_off = fy * w;

            for fx in 0..w {
                let screen_x = vis_min_x + fx as i32;
                let eff_x = if flip_x { flip_w - 1 - screen_x } else { screen_x };
                let map_x = (eff_x.wrapping_sub(scrolldx) as usize) & 0x1FF;
                let tile_col = map_x >> 3;
                let px = map_x & 7;
                // TILEMAP_SCAN_COLS 64x32 -> col * 32 + row
                let idx = (tile_col << 5) | tile_row;
                let raw = self.bgvideoram[0].get(idx).copied().unwrap_or(0);
                let bank = (raw >> 11) & 1;
                let color = usize::from(raw >> 12);
                let pen = if bank == 0 {
                    tile_8x8_4bpp_msb(&self.fgtile_rom, usize::from(raw & 0x7FF), px, py)
                } else {
                    tile_8x8_4bpp_msb(
                        &self.bgtile_rom,
                        usize::from(raw & 0x7FF) + (bgbank << 11),
                        px,
                        py,
                    )
                };
                let p_idx = color * 16 + usize::from(pen);
                if p_idx < pal_len {
                    let dst = (row_off + fx) * 4;
                    fb[dst..dst + 4].copy_from_slice(&self.palette_rgba[p_idx]);
                }
            }
        }
    }

    fn draw_tx_8x8(&mut self, scrollx: i32, scrolly: i32) {
        let is_powerinsc = self.params.video == VideoMode::Powerinsc;
        let rom: &[u8] = if is_powerinsc {
            if self.bgtile_rom.len() > 0x28_0000 { &self.bgtile_rom[0x28_0000..] } else { &[] }
        } else {
            &self.fgtile_rom
        };
        if rom.is_empty() {
            return;
        }
        let cols: usize = if self.txvideoram.len() >= 0x800 { 64 } else { 32 };
        let map_w_mask = cols * 8 - 1;
        let w = self.params.vis_width as usize;
        let h = self.params.vis_height as usize;
        let vis_min_x = self.params.vis_min_x;
        let vis_min_y = self.params.vis_min_y;
        let scrolldx = self.params.scrolldx;
        let flip_x = self.flip_screen_x;
        let flip_y = self.flip_screen_y;
        let flip_w = self.params.flip_screen_w;
        let flip_h = self.params.flip_screen_h;
        let color_base = self.params.fg_color_base;
        let pal_len = self.palette_rgba.len();
        let fb = self.fb.rgba_mut();

        for fy in 0..h {
            let screen_y = vis_min_y + fy as i32;
            let eff_y = if flip_y { flip_h - 1 - screen_y } else { screen_y };
            let map_y = (eff_y.wrapping_add(scrolly) as usize) & 0xFF;
            let tile_row = map_y >> 3;
            let py = map_y & 7;
            let row_off = fy * w;

            for fx in 0..w {
                let screen_x = vis_min_x + fx as i32;
                let eff_x = if flip_x { flip_w - 1 - screen_x } else { screen_x };
                let map_x =
                    (eff_x.wrapping_sub(scrolldx).wrapping_add(scrollx) as usize) & map_w_mask;
                let tile_col = map_x >> 3;
                let px = map_x & 7;
                let idx = (tile_col << 5) | tile_row;
                let raw = self.txvideoram.get(idx).copied().unwrap_or(0);
                let code = usize::from(raw & 0xFFF);
                let color = usize::from(raw >> 12);
                let pen = if is_powerinsc {
                    tile_8x8_4bpp_lsb(rom, code, px, py)
                } else {
                    tile_8x8_4bpp_msb(rom, code, px, py)
                };
                if pen == 15 {
                    continue;
                }
                let p_idx = color_base + color * 16 + usize::from(pen);
                if p_idx < pal_len {
                    let dst = (row_off + fx) * 4;
                    fb[dst..dst + 4].copy_from_slice(&self.palette_rgba[p_idx]);
                }
            }
        }
    }

    fn render_video(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        let bg0_sx = |s: &Self| -> i32 {
            match s.spec.machine {
                Nmk16Machine::Mustang
                | Nmk16Machine::Mustangb
                | Nmk16Machine::Mustangb3
                | Nmk16Machine::Twinactn => s.mustang_bg_xscroll,
                Nmk16Machine::Vandyke | Nmk16Machine::Vandykeb => {
                    i32::from(s.vscroll[0]) * 256 + i32::from(s.vscroll[1] >> 8)
                }
                Nmk16Machine::Tharrier | Nmk16Machine::Tharrierb => {
                    i32::from(s.mainram[0x9F00 / 2])
                }
                Nmk16Machine::Manybloc => i32::from(s.gunnail_scrollram[0x82 / 2]),
                _ => (i32::from(s.scroll[0][0]) << 8) | i32::from(s.scroll[0][1]),
            }
        };
        let bg0_sy = |s: &Self| -> i32 {
            match s.spec.machine {
                Nmk16Machine::Vandyke | Nmk16Machine::Vandykeb => {
                    i32::from(s.vscroll[2]) * 256 + i32::from(s.vscroll[3] >> 8)
                }
                Nmk16Machine::Manybloc => i32::from(s.gunnail_scrollram[0xC2 / 2]),
                _ => (i32::from(s.scroll[0][2]) << 8) | i32::from(s.scroll[0][3]),
            }
        };

        let spr_cfg = NmkSpriteConfig {
            vis_min_x: self.params.vis_min_x,
            vis_min_y: self.params.vis_min_y,
            vis_width: self.params.vis_width,
            vis_height: self.params.vis_height,
            flip_screen_w: self.params.flip_screen_w,
            flip_screen_h: self.params.flip_screen_h,
            videoshift: self.params.videoshift,
            xmask: self.params.spr_xmask,
            ymask: self.params.spr_ymask,
            max_clock: self.params.spr_max_clock,
            color_mask: self.params.spr_color_mask,
            color_base: self.params.spr_color_base,
            ext_mode: self.params.spr_ext,
            lsb_nibbles: self.params.spr_lsb,
            flip_x: self.flip_screen_x,
            flip_y: self.flip_screen_y,
        };

        let spr_src = if self.params.single_spr_buf {
            self.spriteram_old.clone()
        } else {
            self.spriteram_old2.clone()
        };

        match self.params.video {
            VideoMode::Bjtwin => {
                self.draw_bjtwin_bg();
                draw_nmk_sprites(
                    self.fb.rgba_mut(),
                    &spr_src,
                    &self.sprites_rom,
                    &self.palette_rgba,
                    &spr_cfg,
                );
            }
            VideoMode::Bioship => {
                let sx0 = (i32::from(self.scroll[0][0]) << 8) | i32::from(self.scroll[0][1]);
                let sy0 = (i32::from(self.scroll[0][2]) << 8) | i32::from(self.scroll[0][3]);
                let sx1 = (i32::from(self.scroll[1][0]) << 8) | i32::from(self.scroll[1][1]);
                let sy1 = (i32::from(self.scroll[1][2]) << 8) | i32::from(self.scroll[1][3]);
                self.draw_bg_16x16(0, false, true, true, false, false, false, sx0, sy0, false);
                self.draw_bg_16x16(1, true, false, false, false, false, false, sx1, sy1, false);
                draw_nmk_sprites(
                    self.fb.rgba_mut(),
                    &spr_src,
                    &self.sprites_rom,
                    &self.palette_rgba,
                    &spr_cfg,
                );
                self.draw_tx_8x8(0, 0);
            }
            VideoMode::Strahl => {
                let sx0 = (i32::from(self.scroll[0][0]) << 8) | i32::from(self.scroll[0][1]);
                let sy0 = (i32::from(self.scroll[0][2]) << 8) | i32::from(self.scroll[0][3]);
                let sx1 = (i32::from(self.scroll[1][0]) << 8) | i32::from(self.scroll[1][1]);
                let sy1 = (i32::from(self.scroll[1][2]) << 8) | i32::from(self.scroll[1][3]);
                self.draw_bg_16x16(0, false, false, false, false, false, false, sx0, sy0, false);
                self.draw_bg_16x16(1, true, false, true, false, false, false, sx1, sy1, false);
                draw_nmk_sprites(
                    self.fb.rgba_mut(),
                    &spr_src,
                    &self.sprites_rom,
                    &self.palette_rgba,
                    &spr_cfg,
                );
                self.draw_tx_8x8(0, 0);
            }
            VideoMode::Gunnail => {
                self.draw_bg_16x16(0, false, false, false, false, false, false, 0, 0, true);
                draw_nmk_sprites(
                    self.fb.rgba_mut(),
                    &spr_src,
                    &self.sprites_rom,
                    &self.palette_rgba,
                    &spr_cfg,
                );
                self.draw_tx_8x8(0, 0);
            }
            VideoMode::Powerins | VideoMode::Powerinsc => {
                let sx = bg0_sx(self);
                let sy = bg0_sy(self);
                let lsb = self.params.video == VideoMode::Powerinsc;
                self.draw_bg_16x16(0, false, false, false, false, true, lsb, sx, sy, false);
                draw_nmk_sprites(
                    self.fb.rgba_mut(),
                    &spr_src,
                    &self.sprites_rom,
                    &self.palette_rgba,
                    &spr_cfg,
                );
                self.draw_tx_8x8(0, 0);
            }
            VideoMode::Afega
            | VideoMode::Redhawki
            | VideoMode::Redhawkb
            | VideoMode::Grdnstrm
            | VideoMode::Popspops
            | VideoMode::Firehawk => {
                let is_8bpp = matches!(
                    self.params.video,
                    VideoMode::Grdnstrm | VideoMode::Popspops | VideoMode::Firehawk
                );
                let lsb = self.params.video == VideoMode::Redhawkb;
                let (bg_sx, bg_sy, tx_sx, tx_sy, draw_tx) = match self.params.video {
                    VideoMode::Redhawki => (
                        i32::from(self.afega_scroll[1][0] & 0xFF),
                        i32::from(self.afega_scroll[1][1] & 0xFF),
                        0,
                        0,
                        false,
                    ),
                    VideoMode::Redhawkb => (
                        i32::from(self.afega_scroll[0][1]),
                        i32::from(self.afega_scroll[0][0]) + 0x100,
                        i32::from(self.afega_scroll[1][1]),
                        i32::from(self.afega_scroll[1][0]),
                        true,
                    ),
                    VideoMode::Firehawk => (
                        i32::from(self.afega_scroll[0][1]) - 0x100,
                        i32::from(self.afega_scroll[1][1]) + 0x100,
                        0,
                        0,
                        true,
                    ),
                    _ => (
                        i32::from(self.afega_scroll[0][1]) - 0x100,
                        i32::from(self.afega_scroll[0][0]),
                        i32::from(self.afega_scroll[1][1]),
                        i32::from(self.afega_scroll[1][0]),
                        true,
                    ),
                };
                self.draw_bg_16x16(
                    0, false, false, false, is_8bpp, false, lsb, bg_sx, bg_sy, false,
                );
                draw_nmk_sprites(
                    self.fb.rgba_mut(),
                    &spr_src,
                    &self.sprites_rom,
                    &self.palette_rgba,
                    &spr_cfg,
                );
                if draw_tx {
                    self.draw_tx_8x8(tx_sx, tx_sy);
                }
            }
            VideoMode::Macross
            | VideoMode::Macross2
            | VideoMode::Manybloc
            | VideoMode::Tharrier => {
                let sx = bg0_sx(self);
                let sy = bg0_sy(self);
                self.draw_bg_16x16(0, false, false, false, false, false, false, sx, sy, false);
                draw_nmk_sprites(
                    self.fb.rgba_mut(),
                    &spr_src,
                    &self.sprites_rom,
                    &self.palette_rgba,
                    &spr_cfg,
                );
                self.draw_tx_8x8(0, 0);
            }
        }
    }
}

/// Safe 68000 bus wrapper borrowing `Nmk16Driver` via split fields.
struct Nmk16M68kBus<'a> {
    drv: &'a mut Nmk16Driver,
    pc_hint: u32,
}

impl M68kBus for Nmk16M68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.drv.bus_read_byte(addr, self.pc_hint)
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.drv.bus_read_word(addr, self.pc_hint)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        self.drv.bus_write_byte(addr, val);
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.drv.bus_write_word(addr, val);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.drv.irqs.ipl(at.saturating_sub(4))
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.drv.irqs.ipl(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.drv.irqs.next(at)
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.drv.irqs.clear(level);
        None // autovector
    }
}

impl ProtHost for Nmk16Driver {
    fn read_main(&mut self, addr: u32) -> u8 {
        self.bus_read_byte(addr, 0)
    }

    fn write_main(&mut self, addr: u32, val: u8) {
        self.bus_write_byte(addr, val);
    }
}

struct Macross2AudioBus<'a> {
    drv: &'a mut Nmk16Driver,
    has_ym: bool,
    has_oki0: bool,
    banked_rom: bool,
    powerins_bootleg: bool,
}

impl Z80Bus for Macross2AudioBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        if self.banked_rom {
            match addr {
                0x0000..=0x7FFF => {
                    self.drv.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
                }
                0x8000..=0xBFFF => {
                    let off =
                        usize::from(self.drv.audio_bank & 7) * 0x4000 + usize::from(addr - 0x8000);
                    self.drv.audio_rom.get(off).copied().unwrap_or(0xFF)
                }
                0xC000..=0xDFFF => self.drv.audio_ram[usize::from(addr - 0xC000)],
                0xF000 => self.drv.soundlatch_main_to_sub,
                _ => 0xFF,
            }
        } else {
            // powerins_sound_map: 0000-bfff ROM, c000-dfff RAM, e000 soundlatch
            match addr {
                0x0000..=0xBFFF => {
                    self.drv.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
                }
                0xC000..=0xDFFF => self.drv.audio_ram[usize::from(addr - 0xC000)],
                0xE000 => self.drv.soundlatch_main_to_sub,
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        if self.banked_rom {
            match addr {
                0xC000..=0xDFFF => self.drv.audio_ram[usize::from(addr - 0xC000)] = val,
                0xE001 => self.drv.audio_bank = val & 7,
                0xF000 => self.drv.soundlatch_sub_to_main = val,
                _ => {}
            }
        } else if (0xC000..=0xDFFF).contains(&addr) {
            self.drv.audio_ram[usize::from(addr - 0xC000)] = val;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x00..=0x01 => {
                if self.has_ym {
                    self.drv.ym2203.read_port((port & 1) as u8)
                } else if self.powerins_bootleg && (port & 1) == 0 {
                    0x01
                } else {
                    0xFF
                }
            }
            0x80 if self.has_oki0 => self.drv.oki[0].read_status(),
            0x88 => self.drv.oki[1].read_status(),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x00..=0x01 if self.has_ym => self.drv.ym2203.write_port((port & 1) as u8, val),
            0x80 if self.has_oki0 => self.drv.oki[0].write(val, &self.drv.oki_rom[0].view),
            0x88 => self.drv.oki[1].write(val, &self.drv.oki_rom[1].view),
            0x90..=0x97 => {
                let chip = self.drv.nmk112.write(usize::from(port & 7), val);
                self.drv.oki_rom[chip].rebuild(Some(&self.drv.nmk112));
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        if self.has_ym { self.drv.ym2203.irq() } else { self.drv.fake_ym_irq_pending }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.drv.fake_ym_irq_pending = false;
        0xFF
    }
}

struct RapheroAudioBus<'a> {
    drv: &'a mut Nmk16Driver,
}

impl TlcsBus for RapheroAudioBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.drv.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let off =
                    usize::from(self.drv.audio_bank & 7) * 0x4000 + usize::from(addr - 0x8000);
                self.drv.audio_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xC000..=0xC001 => self.drv.ym2203.read_port((addr & 1) as u8),
            0xC800 => self.drv.oki[0].read_status(),
            0xC808 => self.drv.oki[1].read_status(),
            0xD800 => self.drv.soundlatch_main_to_sub,
            0xE000..=0xFFFF => self.drv.audio_ram[usize::from(addr - 0xE000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0xC000..=0xC001 => self.drv.ym2203.write_port((addr & 1) as u8, val),
            0xC800 => self.drv.oki[0].write(val, &self.drv.oki_rom[0].view),
            0xC808 => self.drv.oki[1].write(val, &self.drv.oki_rom[1].view),
            0xC810..=0xC817 => {
                let chip = self.drv.nmk112.write(usize::from(addr & 7), val);
                self.drv.oki_rom[chip].rebuild(Some(&self.drv.nmk112));
            }
            0xD000 => self.drv.audio_bank = val & 7,
            0xD800 => self.drv.soundlatch_sub_to_main = val,
            0xE000..=0xFFFF => self.drv.audio_ram[usize::from(addr - 0xE000)] = val,
            _ => {}
        }
    }
}

struct TharrierAudioBus<'a> {
    drv: &'a mut Nmk16Driver,
    banked_oki: bool,
}

impl Z80Bus for TharrierAudioBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0xBFFF => self.drv.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0xC000..=0xC7FF => self.drv.audio_ram[usize::from(addr - 0xC000)],
            0xF000 => self.drv.soundlatch_main_to_sub,
            0xF400 => self.drv.oki[0].read_status(),
            0xF500 => self.drv.oki[1].read_status(),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC000..=0xC7FF => self.drv.audio_ram[usize::from(addr - 0xC000)] = val,
            0xF000 => self.drv.soundlatch_sub_to_main = val,
            0xF400 => self.drv.oki[0].write(val, &self.drv.oki_rom[0].view),
            0xF500 => self.drv.oki[1].write(val, &self.drv.oki_rom[1].view),
            0xF600 if self.banked_oki && (val & 3) != 3 => {
                self.drv.oki_rom[0].set_bank(val & 3, None);
            }
            0xF700 if self.banked_oki && (val & 3) != 3 => {
                self.drv.oki_rom[1].set_bank(val & 3, None);
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x00..=0x01 => self.drv.ym2203.read_port((port & 1) as u8),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        if (port & 0xFF) <= 1 {
            self.drv.ym2203.write_port((port & 1) as u8, val);
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.drv.ym2203.irq()
    }
}

struct SsmissinAudioBus<'a> {
    drv: &'a mut Nmk16Driver,
}

impl Z80Bus for SsmissinAudioBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.drv.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.drv.audio_ram[usize::from(addr - 0x8000)],
            0x9800 => self.drv.oki[0].read_status(),
            0xA000 => {
                self.drv.soundlatch_pending = false;
                self.drv.soundlatch_main_to_sub
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x87FF => self.drv.audio_ram[usize::from(addr - 0x8000)] = val,
            0x9000 => self.drv.oki_rom[0].set_bank(val & 3, None),
            0x9800 => self.drv.oki[0].write(val, &self.drv.oki_rom[0].view),
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _val: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.drv.soundlatch_pending
    }
}

struct GunnailbAudioBus<'a> {
    drv: &'a mut Nmk16Driver,
    opl2: bool,
}

impl Z80Bus for GunnailbAudioBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.drv.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let off =
                    usize::from(self.drv.audio_bank & 7) * 0x4000 + usize::from(addr - 0x8000);
                self.drv.audio_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xC000..=0xDFFF => self.drv.audio_ram[usize::from(addr - 0xC000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        if (0xC000..=0xDFFF).contains(&addr) {
            self.drv.audio_ram[usize::from(addr - 0xC000)] = val;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x02..=0x03 => {
                if self.opl2 {
                    if (port & 1) == 0 { self.drv.ym3812.read_status() } else { 0xFF }
                } else {
                    self.drv.ym2203.read_port((port & 1) as u8)
                }
            }
            0x06 => self.drv.soundlatch_main_to_sub,
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x00 => self.drv.audio_bank = val & 7,
            0x02..=0x03 => {
                if self.opl2 {
                    self.drv.ym3812.write_port((port & 1) as u8, val);
                } else {
                    self.drv.ym2203.write_port((port & 1) as u8, val);
                }
            }
            0x06 => self.drv.soundlatch_sub_to_main = val,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        if self.opl2 { self.drv.ym3812.irq() } else { self.drv.ym2203.irq() }
    }

    fn nmi(&mut self, _at: u64) -> bool {
        let p = self.drv.soundlatch_nmi_pending;
        self.drv.soundlatch_nmi_pending = false;
        p
    }
}

struct AfegaAudioBus<'a> {
    drv: &'a mut Nmk16Driver,
    dual_oki: bool,
}

impl Z80Bus for AfegaAudioBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        if self.dual_oki {
            match addr {
                0x0000..=0xEFFF => {
                    self.drv.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
                }
                0xF000..=0xFFEF => self.drv.audio_ram[usize::from(addr - 0xF000)],
                0xFFF0 => {
                    self.drv.soundlatch_pending = false;
                    self.drv.soundlatch_main_to_sub
                }
                0xFFF8 => self.drv.oki[1].read_status(),
                0xFFFA => self.drv.oki[0].read_status(),
                _ => 0xFF,
            }
        } else {
            match addr {
                0x0000..=0xEFFF => {
                    self.drv.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
                }
                0xF000..=0xF7FF => self.drv.audio_ram[usize::from(addr - 0xF000)],
                0xF800 => {
                    self.drv.soundlatch_pending = false;
                    self.drv.soundlatch_main_to_sub
                }
                0xF808..=0xF809 => self.drv.ym2151.read_status(),
                0xF80A => self.drv.oki[0].read_status(),
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        if self.dual_oki {
            match addr {
                0xF000..=0xFFEF => self.drv.audio_ram[usize::from(addr - 0xF000)] = val,
                0xFFF2 => {
                    if val == 0xFE {
                        self.drv.oki_rom[1].set_bank(0, None);
                    } else if val == 0xFF {
                        self.drv.oki_rom[1].set_bank(1, None);
                    }
                }
                0xFFF8 => self.drv.oki[1].write(val, &self.drv.oki_rom[1].view),
                0xFFFA => self.drv.oki[0].write(val, &self.drv.oki_rom[0].view),
                _ => {}
            }
        } else {
            match addr {
                0xF000..=0xF7FF => self.drv.audio_ram[usize::from(addr - 0xF000)] = val,
                0xF808..=0xF809 => self.drv.ym2151.write_port((addr & 1) as u8, val),
                0xF80A => self.drv.oki[0].write(val, &self.drv.oki_rom[0].view),
                _ => {}
            }
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _val: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        if self.dual_oki {
            self.drv.soundlatch_pending
        } else {
            self.drv.soundlatch_pending || self.drv.ym2151.irq()
        }
    }
}

struct TharrierbMcuBus<'a> {
    drv: &'a mut Nmk16Driver,
}

impl M6805Bus for TharrierbMcuBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        self.drv.mcu68705_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
    }

    fn read_port(&mut self, port: u8, _at: u64) -> u8 {
        match port {
            m6805_port::B => self.drv.mcu68705_in_latch,
            m6805_port::D => match self.drv.mcu68705_portc & 7 {
                0 => (self.drv.dsw1 & 0xFF) as u8,
                1 => (self.drv.dsw1 >> 8) as u8,
                2 => (self.drv.in1 & 0xFF) as u8,
                3 => (self.drv.in2 & 0xFF) as u8,
                4 => (self.drv.in2 >> 8) as u8,
                _ => 0,
            },
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, val: u8, _ddr: u8, _at: u64) {
        match port {
            m6805_port::A => self.drv.mcu68705_out_msb = val,
            m6805_port::B => self.drv.mcu68705_out_lsb = val,
            m6805_port::C => self.drv.mcu68705_portc = val,
            _ => {}
        }
    }

    fn irq(&mut self, _at: u64) -> bool {
        self.drv.mcu68705_irq
    }
}

impl ArcadeDriver for Nmk16Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "NMK16 ({:?}): 68000 @ {:.1} MHz, {}x{}",
            self.spec.machine,
            f64::from(self.params.m68k_hz) / 1_000_000.0,
            self.desc.screen.width,
            self.desc.screen.height
        )
    }

    fn reset(&mut self) {
        self.irqs = crate::m68k::Irqs::default();
        self.nmk_irq.reset();
        self.m68k_cycle_rem = 0.0;
        self.manybloc_irq1_rem = 0.0;
        self.prot_mcu.reset();
        self.prot_count = 0;
        self.bgtile_rom.copy_from_slice(&self.bgtile_rom_orig);
        self.sprites_rom.copy_from_slice(&self.sprites_rom_orig);

        self.mainram.fill(0);
        self.bgvideoram[0].fill(0);
        self.bgvideoram[1].fill(0);
        self.txvideoram.fill(0);
        self.palette_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.gunnail_scrollram.fill(0);
        self.gunnail_scrollramy.fill(0);
        self.afega_scroll = [[0; 2]; 2];
        self.spriteram_old.fill(0);
        self.spriteram_old2.fill(0);
        self.extra_ram.fill(0);
        self.scroll = [[0; 4]; 2];
        self.vscroll = [0; 4];
        self.mustang_bg_xscroll = 0;
        self.bjtwin_scrolly = 0;
        self.bgbank = 0;
        self.tilerambank = 0;
        self.bioship_bg_bank = 0;
        self.flip_screen_x = false;
        self.flip_screen_y = self.spec.flip_y;

        if let Some(ref mut n) = self.nmk004 {
            n.reset();
        }
        if let Some(ref mut s) = self.seibu_audio {
            s.reset();
        }
        if let Some(ref mut z) = self.audio_z80 {
            z.reset();
        }
        if let Some(ref mut t) = self.audio_tlcs {
            t.reset();
            t.set_int0_level_triggered(true);
        }
        self.audio_ram.fill(0);
        self.audio_bank = 0;
        self.audio_reset = false;
        self.soundlatch_main_to_sub = 0xFF;
        self.soundlatch_sub_to_main = 0xFF;
        self.soundlatch_pending = false;
        self.soundlatch_nmi_pending = false;
        self.audio_cpu_rem = 0.0;
        self.fake_ym_irq_rem = 0.0;
        self.fake_ym_irq_pending = false;
        self.ym2203.reset();
        self.ym2151.reset();
        self.ym3812.reset();
        self.oki[0].reset();
        self.oki[1].reset();
        self.nmk112.reset();
        let pin7_0 = matches!(
            self.params.audio,
            AudioArch::Z80Ssmissin { .. } | AudioArch::Z80AfegaYm2151 | AudioArch::Z80AfegaDualOki
        );
        self.oki[0].set_pin7(pin7_0);
        self.oki[1].set_pin7(matches!(self.params.audio, AudioArch::Z80AfegaDualOki));
        self.oki_rom[0].reset(Some(&self.nmk112));
        self.oki_rom[1].reset(Some(&self.nmk112));
        self.ym_phase = 0.0;
        self.oki_phase = [0.0; 2];
        self.mixer.reset();

        // Reset 68000 from ROM vectors.
        let mut m68k = std::mem::take(&mut self.m68k);
        {
            let mut bus = Nmk16M68kBus { drv: self, pc_hint: 0 };
            crate::m68k::reset(&mut m68k, &mut bus);
        }
        self.m68k = m68k;

        if let Some(mut mcu) = self.mcu68705.take() {
            self.mcu68705_out_msb = 0;
            self.mcu68705_out_lsb = 0;
            self.mcu68705_in_latch = 0;
            self.mcu68705_portc = 0;
            self.mcu68705_irq = false;
            let mut bus = TharrierbMcuBus { drv: self };
            mcu.reset(&mut bus);
            self.mcu68705 = Some(mcu);
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.ym_buf.clear();
        self.ym2151_buf.clear();
        self.oki_buf[0].clear();
        self.oki_buf[1].clear();
        if let Some(ref mut n) = self.nmk004 {
            n.begin_frame();
        }
        if let Some(ref mut s) = self.seibu_audio {
            s.begin_frame();
        }

        let speed_scale = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let total_lines = self.params.total_lines;
        let frame_secs = 1.0 / self.desc.screen.refresh_hz;
        let line_secs = frame_secs / f64::from(total_lines);
        let is_manybloc = self.spec.machine == Nmk16Machine::Manybloc;
        let is_powerins_bl = matches!(
            self.spec.machine,
            Nmk16Machine::Powerinsa | Nmk16Machine::Powerinsb | Nmk16Machine::Powerinsc
        );
        // Lines a second as MAME's screens (`nmk16.cpp`): `set_raw` pixel clock / line length, or
        // Many Block's 56 Hz of 256 lines.
        let (line_num, line_den) = if is_powerins_bl {
            (7_159_090, 456)
        } else if is_manybloc {
            (56 * 256, 1)
        } else {
            (15_625, 1)
        };
        // Frames and lines on the 68000's clock from VBLANK, as MAME's screen and scanline timers
        // (`crate::frame`); the interrupt PROM is first read at line 0 after power on
        // (`nmk_irq.cpp`).
        let clock = (f64::from(self.params.m68k_hz) * speed_scale).round() as u64;
        let frame_den = line_den * u64::from(total_lines);
        let (start, end) =
            crate::frame::bounds_rate(self.m68k.cycles(), clock, line_num, frame_den);
        let first_line = (crate::frame::index_rate(end, clock, line_num, frame_den) - 1)
            * u64::from(total_lines);
        let vblank = (self.params.vis_min_y + self.params.vis_height) as u32;

        for i in 0..total_lines {
            let y = (vblank + i) % total_lines;
            let line = first_line + u64::from(i);
            let target = crate::frame::line_end(line + 1, clock, line_num, line_den);
            // An event of this line is due at its start, raised a cycle before (`crate::frame`).
            let line_at =
                if line == 0 { 0 } else { crate::frame::line_end(line, clock, line_num, line_den) };
            // 1. Scanline IRQ & Sprite DMA timing
            if start < 0 && y >= vblank {
                // Before line 0 at power on: no scanline timer yet.
            } else if is_manybloc {
                if y == 248 {
                    let base_w = self.params.sprdma_base / 2;
                    self.spriteram_old2.copy_from_slice(&self.mainram[base_w..base_w + 0x800]);
                    self.irqs.raise(4, line_at);
                } else if y == 0 {
                    self.irqs.raise(2, line_at);
                } else if y == 128 {
                    self.irqs.raise(1, line_at);
                }
            } else if is_powerins_bl {
                if y == 240 {
                    self.irqs.raise(4, line_at);
                    self.sprite_dma();
                }
            } else {
                let (irq, dma) = self.nmk_irq.step_scanline(y);
                if irq != 0 {
                    self.irqs.raise(irq, line_at);
                }
                if dma {
                    self.sprite_dma();
                }
            }

            // 2. Step 68000 (unless held in reset by NMK004 or halted by prot MCU)
            let nmk004_reset_held = self.nmk004.as_ref().is_some_and(|n| n.main_reset_line);
            if let Some(ref mut n) = self.nmk004
                && n.main_reset_pulse
            {
                n.main_reset_pulse = false;
                let mut m68k = std::mem::take(&mut self.m68k);
                {
                    let mut bus = Nmk16M68kBus { drv: self, pc_hint: 0 };
                    crate::m68k::reset(&mut m68k, &mut bus);
                }
                self.m68k = m68k;
                self.irqs = crate::m68k::Irqs::default();
            }

            if nmk004_reset_held || self.prot_mcu.main_halted {
                if self.m68k.cycles() < target {
                    self.m68k.set_cycles(target);
                }
            } else {
                let mut m68k = std::mem::take(&mut self.m68k);
                if self.irqs.held != 0 {
                    m68k.invalidate_irq_cache();
                }
                // Run in small steps when tharrier PC-sensitive MCU reads are needed.
                if matches!(self.spec.machine, Nmk16Machine::Tharrier | Nmk16Machine::Mustangb3) {
                    while m68k.cycles() < target {
                        let pc = m68k.pc;
                        let mut bus = Nmk16M68kBus { drv: self, pc_hint: pc };
                        let next = m68k.cycles() + 1;
                        crate::trace::run_m68k(&mut m68k, &mut bus, next, |_| true);
                    }
                } else {
                    let mut bus = Nmk16M68kBus { drv: self, pc_hint: 0 };
                    crate::trace::run_m68k(&mut m68k, &mut bus, target, |_| true);
                }
                self.m68k = m68k;
            }

            // 3. Step protection MCU (NMK-110 / NMK-113 / NMK-215) at 4 MHz (2M states/sec)
            if self.prot_mcu.is_present() {
                let st_f = line_secs * 2_000_000.0 + self.prot_mcu.state_rem;
                let states = st_f as u32;
                self.prot_mcu.state_rem = st_f - f64::from(states);
                if states > 0 {
                    let mut prot = std::mem::replace(
                        &mut self.prot_mcu,
                        NmkProtMcu::new(ProtMcuKind::None, Vec::new()),
                    );
                    prot.step(states, y, self);
                    self.prot_mcu = prot;
                    if self.prot_mcu.gfx_unscramble_enabled && !self.prot_mcu.gfx_decoded_local {
                        self.apply_nmk214_decode();
                    }
                }
            }

            // 4. Step tharrierb MC68705R3 MCU if present
            if let Some(mut mcu) = self.mcu68705.take() {
                let cyc_mcu = (line_secs * (4_915_200.0 / 8.0)).round() as u64;
                let target = mcu.cycles().wrapping_add(cyc_mcu.max(1));
                let mut bus = TharrierbMcuBus { drv: self };
                mcu.run(&mut bus, target);
                self.mcu68705 = Some(mcu);
            }

            // 5. Step audio subsystem for this scanline
            self.step_audio_scanline(line_secs, render_audio);
        }

        if render_audio {
            self.finish_audio_frame();
        }
        if render_video {
            self.render_video();
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.m68k.state(io);
        self.irqs.held.state(io);
        for t in &mut self.irqs.at {
            t.state(io);
        }
        self.nmk_irq.state(io);
        self.m68k_cycle_rem.state(io);
        self.manybloc_irq1_rem.state(io);
        self.prot_mcu.state(io);
        self.prot_count.state(io);
        if let Some(ref mut mcu) = self.mcu68705 {
            mcu.state(io);
        }
        self.mcu68705_out_msb.state(io);
        self.mcu68705_out_lsb.state(io);
        self.mcu68705_in_latch.state(io);
        self.mcu68705_portc.state(io);
        self.mcu68705_irq.state(io);

        self.mainram.state(io);
        self.bgvideoram[0].state(io);
        self.bgvideoram[1].state(io);
        self.txvideoram.state(io);
        self.palette_ram.state(io);
        self.gunnail_scrollram.state(io);
        self.gunnail_scrollramy.state(io);
        self.afega_scroll.state(io);
        self.spriteram_old.state(io);
        self.spriteram_old2.state(io);
        self.extra_ram.state(io);

        self.scroll.state(io);
        self.vscroll.state(io);
        self.mustang_bg_xscroll.state(io);
        self.bjtwin_scrolly.state(io);
        self.bgbank.state(io);
        self.tilerambank.state(io);
        self.bioship_bg_bank.state(io);
        self.flip_screen_x.state(io);
        self.flip_screen_y.state(io);

        if let Some(ref mut n) = self.nmk004 {
            n.state(io);
        }
        if let Some(ref mut s) = self.seibu_audio {
            s.state(io);
        }
        if let Some(ref mut z) = self.audio_z80 {
            z.state(io);
        }
        if let Some(ref mut t) = self.audio_tlcs {
            t.state(io);
        }
        self.audio_ram.state(io);
        self.audio_bank.state(io);
        self.audio_reset.state(io);
        self.soundlatch_main_to_sub.state(io);
        self.soundlatch_sub_to_main.state(io);
        self.soundlatch_pending.state(io);
        self.soundlatch_nmi_pending.state(io);
        self.audio_cpu_rem.state(io);
        self.fake_ym_irq_rem.state(io);
        self.fake_ym_irq_pending.state(io);
        self.ym2203.state(io);
        self.ym2151.state(io);
        self.ym3812.state(io);
        self.oki[0].state(io);
        self.oki[1].state(io);
        self.oki_rom[0].bank.state(io);
        self.oki_rom[1].bank.state(io);
        self.nmk112.state(io);
        self.ym_phase.state(io);
        self.oki_phase.state(io);
        self.mixer.state(io);

        if io.loading() {
            for (dst, &raw) in self.palette_rgba.iter_mut().zip(self.palette_ram.iter()) {
                *dst = nmk_palette_rgba(raw);
            }
            self.oki_rom[0].rebuild(Some(&self.nmk112));
            self.oki_rom[1].rebuild(Some(&self.nmk112));
            if self.prot_mcu.gfx_unscramble_enabled {
                self.prot_mcu.gfx_decoded_local = false;
                self.apply_nmk214_decode();
            } else {
                self.bgtile_rom.copy_from_slice(&self.bgtile_rom_orig);
                self.sprites_rom.copy_from_slice(&self.sprites_rom_orig);
                self.prot_mcu.gfx_decoded_local = false;
            }
        }
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.mainram)
    }
}
