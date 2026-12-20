//! Irem M72 / M81 / M82 / M84 / M85 arcade board family driver.
//!
//! Supports all 51 sets from MAME `src/mame/irem/m72.cpp` (BSD-3-Clause):
//! - M72 base (`rtype` + clones, Z80 sound program uploaded to shared RAM by V30)
//! - M72 + i8751 / i80C31 protection & sample MCU (`bchopper`, `nspirit`, `imgfight`,
//!   `loht`, `xmultiplm72`, `dbreedjm72`, `gallopm72`, `airduelm72` + clones)
//! - M72 protection simulation for undumped MCU sets (`dbreedm72`, `dkgensanm72`)
//! - M81 (`xmultipl`, `dbreed`, `hharry`)
//! - M82 (`majtitle`, `airduel` + clones, with large BG tilemap, rowscroll, and 2nd sprite layer)
//! - M84 (`rtype2`, `hharryu`, `dkgensan` + clones; V35-based `cosmccop`/`gallop`/`ltswords`/`kengo`)
//! - M85 (`poundfor` + clones, with dual uPD4701A trackballs + modern gamepad/pointer support)

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_mcs51::{Bus as Mcs51Bus, Cpu as Mcs51Cpu, Model as Mcs51Model};
use forge_state::{StateIo, Stateful};
use forge_v30::{Bus as V30Bus, Model as V30Model, V30};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::irem_seibu::irem_v30::common::{
    DAC, M72Audio, Mb8421Dpram, Pic8259, RstNegBuffer, SoundLatch8, Upd4701, decode_8x8_planar4,
    decode_16x16_planar4_split, pal5bit, run_v30,
};
use crate::irem_seibu::irem_v30::irem_cpu::GUNFORCE_DECRYPT;
use crate::irem_seibu::irem_v30::m72_roms;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Driver identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "m72";

/// Native visible width in pixels (`448 - 64`).
const SCREEN_W: usize = 384;
/// Native visible height in pixels (`256 - 0`).
const SCREEN_H: usize = 256;
/// Horizontal visible start offset in MAME screen coordinates.
const VIS_MIN_X: i32 = 64;
/// Total scanlines per frame (256 visible + 28 vblank).
const VTOTAL: usize = 284;

/// Master crystal frequency (32 MHz).
const MASTER_CLOCK_HZ: f64 = 32_000_000.0;
/// Main V30 CPU clock (8 MHz).
const V30_CLOCK_HZ: f64 = MASTER_CLOCK_HZ / 4.0;
/// Main V35 CPU clock (16 MHz, for `cosmccop`/`kengo`).
const V35_CLOCK_HZ: f64 = MASTER_CLOCK_HZ / 2.0;
/// Sound Z80 and YM2151 clock (3.579545 MHz).
const SOUND_CLOCK_HZ: f64 = 3_579_545.0;
/// Sample playback NMI / DAC rate (`MASTER_CLOCK / 8 / 512 = 7812.5 Hz`).
const SAMPLE_NMI_HZ: f64 = MASTER_CLOCK_HZ / 8.0 / 512.0;
/// Exact vertical refresh rate (`8 MHz / (512 * 284) = 55.0176... Hz`).
const REFRESH_HZ: f64 = (MASTER_CLOCK_HZ / 4.0) / (512.0 * VTOTAL as f64);

/// Simulated startup code for `dbreedm72` (missing i8751 dump).
const DBREEDM72_CODE: [u8; 5] = [0xEA, 0x6C, 0x00, 0x00, 0x00];
/// Simulated ROM CRC table for `dbreedm72`.
const DBREEDM72_CRC: [u8; 14] =
    [0xA4, 0x96, 0x5F, 0xC0, 0xAB, 0x49, 0x9F, 0x19, 0x84, 0xE6, 0xD6, 0xCA, 0x00, 0x00];

/// Simulated startup code for `dkgensanm72` (missing i8751 dump).
const DKGENM72_CODE: [u8; 5] = [0xEA, 0x3D, 0x00, 0x00, 0x10];
/// Simulated ROM CRC table for `dkgensanm72`.
const DKGENM72_CRC: [u8; 14] =
    [0xC8, 0xB4, 0xDC, 0xF8, 0xD3, 0xBA, 0x48, 0xED, 0x79, 0x08, 0x1C, 0xB3, 0x00, 0x00];

/// Sample start offsets for `dbreedm72`.
const DBREEDM72_SAMPLES: [u32; 9] =
    [0x00000, 0x00020, 0x02C40, 0x08160, 0x0C8C0, 0x0FFE0, 0x13000, 0x15820, 0x15F40];

/// Sample start offsets for `dkgensanm72`.
const DKGENM72_SAMPLES: [u32; 28] = [
    0x00000, 0x00020, 0x01800, 0x02DA0, 0x03BE0, 0x05AE0, 0x06100, 0x06DE0, 0x07260, 0x07A60,
    0x08720, 0x0A5C0, 0x0C3C0, 0x0C7A0, 0x0E140, 0x0FB00, 0x10FA0, 0x10FC0, 0x10FE0, 0x11F40,
    0x12B20, 0x130A0, 0x13C60, 0x14740, 0x153C0, 0x197E0, 0x1AF40, 0x1C080,
];

/// Hardware PCB variant within the M72 family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoardVariant {
    /// Original M72 R-Type (no MCU, no samples, Z80 runs from shared RAM).
    Rtype,
    /// M72 with i8751 / i80C31 MCU + dual-port RAM + Z80 shared RAM.
    M72Mcu,
    /// M72 with i8751 MCU where port `0xC0` writes `mculatch` directly (`airduelm72`/`gallopm72`).
    M72McuAirduel,
    /// M72 with simulated protection (`dbreedm72`, real Z80 NMI for samples).
    M72ProtDbreed,
    /// M72 with simulated protection (`dkgensanm72`, fake NMI for samples).
    M72ProtDkgen,
    /// M81 board (`xmultipl`, `dbreed`, `hharry`, Z80 ROM + Jumper J3).
    M81,
    /// M82 board (`majtitle`, `airduel` + conversions; rowscroll + large BG + 2nd sprite layer).
    M82,
    /// M84 board (`rtype2`, `hharryu`, `dkgensan`, Z80 ROM + unified tile ROM).
    M84,
    /// M84 V35 board (`cosmccop`, `gallop`, `ltswords`, `kengo`).
    M84V35,
    /// M85 board (`poundfor` + clones, trackball + fake NMI).
    M85,
    /// Unprotected bootleg (`lohtb`, `loht_ms`).
    Lohtb,
}

/// Memory map sub-variant controlling work RAM, VRAM, and palette base addresses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MemLayout {
    /// `rtype`: ROM `0x00000..0x3FFFF`, WRAM `0x40000..0x43FFF`, common video at `0xC0000..0xDBFFF`.
    Rtype,
    /// Standard M72/M81: ROM `0x00000..0x7FFFF`, WRAM at `wram_base`, video at `0xC0000..0xDBFFF`.
    M72Common { wram_base: u32 },
    /// M84 `rtype2` / `poundfor`: VRAM at `0xD0000`/`0xD4000`, pal at `0xC8000`/`0xD8000`, WRAM `0xE0000`.
    M84Rtype2,
    /// M84 `hharryu`/`dkgensan`: VRAM at `0xD0000`/`0xD4000`, pal at `0xA0000`/`0xA8000`, WRAM `0xE0000`.
    M84Hharryu,
    /// M84 V35 `cosmccop`/`kengo`: VRAM at `0x80000`/`0x84000`, pal at `0xA0000`/`0xA8000`, WRAM `0xE0000`.
    M84Kengo,
    /// M82 `majtitle`/`airduel`: rowscroll `0xA0000`, pal1 `0xA4000`, VRAM0 `0xAC000`, VRAM1 `0xB0000..0xBFFFF`, spr1 `0xC0000`, spr2 `0xC8000`, pal0 `0xCC000`, WRAM `0xD0000`.
    M82,
    /// `lohtb` bootleg.
    Lohtb,
}

/// Sound CPU port map variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SoundPortKind {
    /// `rtype` / `m72_airduel`: YM2151 `0x00..0x01`, latch read `0x02`, ack `0x06`.
    Rtype,
    /// `m72_prot`: `Rtype` + sample_w `0x82` + sample_r `0x84`.
    M72Sample,
    /// `m72_8751`: `Rtype` + mculatch write `0x82` + soundlatch2 read `0x84`.
    M72Mcu,
    /// `rtype2` / `m81` / `m82` / `m84`: YM2151 `0x00..0x01`, latch read `0x80`, addr `0x80..0x81`, sample_w `0x82`, ack `0x83`, sample_r `0x84`.
    Rtype2,
    /// `poundfor` (M85): addr `0x10..0x13`, YM2151 `0x40..0x41`, latch read/ack `0x42`.
    Poundfor,
}

/// Per-set hardware descriptor table entry.
#[derive(Clone, Copy, Debug)]
struct M72Profile {
    variant: BoardVariant,
    mem: MemLayout,
    sound_ports: SoundPortKind,
    /// True if tilemaps use the newer M82/M84/M85 format (16-bit code, flips in attr word).
    rtype2_tiles: bool,
    /// True if Z80 executes from 64 KiB shared RAM (`0xE0000..0xEFFFF`), starting held in reset.
    has_soundram: bool,
    /// True if M81 Jumper J3 is set to `W` (use `tiles1` for BG); false uses `tiles0`.
    bg_uses_tiles1: bool,
    /// Foreground/background scroll deltas `(fg_dx, fg_dy, bg_dx, bg_dy)`.
    scroll_deltas: (i32, i32, i32, i32),
    /// True when Z80 receives real 7812.5 Hz NMI pulses for sample playback.
    real_sample_nmi: bool,
    /// True when `fake_nmi` pushes samples directly to the DAC at 7812.5 Hz.
    fake_sample_nmi: bool,
    /// True when main CPU is V35 with `GUNFORCE_DECRYPT` opcode decryption.
    v35_encrypted: bool,
    /// True for `imgfightjb` (80C31 MCU with 8 KiB ROM).
    mcu_is_8031: bool,
    /// Default 16-bit DIP switch word (Demo Sounds ON, Service OFF, Upright, Flip OFF).
    default_dsw: u16,
    /// True if Coinage/Free Play is in SW2 high nibble (`0xF000`) and Service is in SW1 bit 7 (`0x0080`).
    new_dsw_layout: bool,
}

fn profile_for(shortname: &str) -> M72Profile {
    match shortname {
        "rtype" | "rtypej" | "rtypeu" | "rtypeb" => M72Profile {
            variant: BoardVariant::Rtype,
            mem: MemLayout::Rtype,
            sound_ports: SoundPortKind::Rtype,
            rtype2_tiles: false,
            has_soundram: true,
            bg_uses_tiles1: true,
            scroll_deltas: (0, -128, 0, -128),
            real_sample_nmi: false,
            fake_sample_nmi: false,
            v35_encrypted: false,
            mcu_is_8031: false,
            default_dsw: 0xFDFB,
            new_dsw_layout: false,
        },
        "rtypejp" => M72Profile { default_dsw: 0xFDFF, ..profile_for("rtype") },
        "bchopper" | "mrheli" => M72Profile {
            variant: BoardVariant::M72Mcu,
            mem: MemLayout::M72Common { wram_base: 0xA0000 },
            sound_ports: SoundPortKind::M72Mcu,
            rtype2_tiles: false,
            has_soundram: true,
            bg_uses_tiles1: true,
            scroll_deltas: (0, -128, 0, -128),
            real_sample_nmi: false,
            fake_sample_nmi: false,
            v35_encrypted: false,
            mcu_is_8031: false,
            default_dsw: 0xFDFF,
            new_dsw_layout: false,
        },
        "nspirit" | "nspiritj" => M72Profile { default_dsw: 0xF5FF, ..profile_for("bchopper") },
        "imgfight" | "imgfightj" => M72Profile { default_dsw: 0xF5FF, ..profile_for("bchopper") },
        "imgfightjb" => M72Profile { mcu_is_8031: true, ..profile_for("imgfight") },
        "loht" | "lohtj" | "lohtb2" | "lohtb3" => {
            M72Profile { default_dsw: 0xFDFB, ..profile_for("bchopper") }
        }
        "xmultiplm72" => M72Profile {
            mem: MemLayout::M72Common { wram_base: 0x80000 },
            default_dsw: 0xFDFF,
            ..profile_for("bchopper")
        },
        "dbreedjm72" => M72Profile {
            mem: MemLayout::M72Common { wram_base: 0x90000 },
            default_dsw: 0xF5FF,
            ..profile_for("bchopper")
        },
        "gallopm72" => M72Profile {
            variant: BoardVariant::M72McuAirduel,
            sound_ports: SoundPortKind::Rtype,
            default_dsw: 0xF9BF,
            new_dsw_layout: true,
            ..profile_for("bchopper")
        },
        "airduelm72" | "airdueljm72" => M72Profile {
            variant: BoardVariant::M72McuAirduel,
            sound_ports: SoundPortKind::Rtype,
            default_dsw: 0xFFBF,
            new_dsw_layout: true,
            ..profile_for("bchopper")
        },
        "dbreedm72" => M72Profile {
            variant: BoardVariant::M72ProtDbreed,
            mem: MemLayout::M72Common { wram_base: 0x90000 },
            sound_ports: SoundPortKind::M72Sample,
            rtype2_tiles: false,
            has_soundram: true,
            bg_uses_tiles1: true,
            scroll_deltas: (0, -128, 0, -128),
            real_sample_nmi: true,
            fake_sample_nmi: false,
            v35_encrypted: false,
            mcu_is_8031: false,
            default_dsw: 0xF5FF,
            new_dsw_layout: false,
        },
        "dkgensanm72" => M72Profile {
            variant: BoardVariant::M72ProtDkgen,
            mem: MemLayout::M72Common { wram_base: 0xA0000 },
            sound_ports: SoundPortKind::M72Sample,
            rtype2_tiles: false,
            has_soundram: true,
            bg_uses_tiles1: true,
            scroll_deltas: (0, -128, 0, -128),
            real_sample_nmi: false,
            fake_sample_nmi: true,
            v35_encrypted: false,
            mcu_is_8031: false,
            default_dsw: 0xFDBF,
            new_dsw_layout: true,
        },
        "xmultipl" => M72Profile {
            variant: BoardVariant::M81,
            mem: MemLayout::M72Common { wram_base: 0x9C000 },
            sound_ports: SoundPortKind::Rtype2,
            rtype2_tiles: false,
            has_soundram: false,
            bg_uses_tiles1: true,
            scroll_deltas: (4, -128, 6, -128),
            real_sample_nmi: true,
            fake_sample_nmi: false,
            v35_encrypted: false,
            mcu_is_8031: false,
            default_dsw: 0xFDFF,
            new_dsw_layout: false,
        },
        "dbreed" => M72Profile {
            variant: BoardVariant::M81,
            mem: MemLayout::M72Common { wram_base: 0x88000 },
            sound_ports: SoundPortKind::Rtype2,
            rtype2_tiles: false,
            has_soundram: false,
            bg_uses_tiles1: false,
            scroll_deltas: (4, -128, 6, -128),
            real_sample_nmi: true,
            fake_sample_nmi: false,
            v35_encrypted: false,
            mcu_is_8031: false,
            default_dsw: 0xF5FF,
            new_dsw_layout: false,
        },
        "hharry" => M72Profile {
            variant: BoardVariant::M81,
            mem: MemLayout::M72Common { wram_base: 0xA0000 },
            sound_ports: SoundPortKind::Rtype2,
            rtype2_tiles: false,
            has_soundram: false,
            bg_uses_tiles1: false,
            scroll_deltas: (4, -128, 6, -128),
            real_sample_nmi: true,
            fake_sample_nmi: false,
            v35_encrypted: false,
            mcu_is_8031: false,
            default_dsw: 0xFDBF,
            new_dsw_layout: true,
        },
        "majtitle" | "majtitlej" | "rtypem82b" | "rtype2m82b" => M72Profile {
            variant: BoardVariant::M82,
            mem: MemLayout::M82,
            sound_ports: SoundPortKind::Rtype2,
            rtype2_tiles: true,
            has_soundram: false,
            bg_uses_tiles1: false,
            scroll_deltas: (4, -128, 6 - 256, -128),
            real_sample_nmi: true,
            fake_sample_nmi: false,
            v35_encrypted: false,
            mcu_is_8031: false,
            default_dsw: 0xF7FF,
            new_dsw_layout: false,
        },
        "airduel" | "airduelu" => {
            M72Profile { default_dsw: 0xFFBF, new_dsw_layout: true, ..profile_for("majtitle") }
        }
        "rtype2" | "rtype2j" | "rtype2jc" => M72Profile {
            variant: BoardVariant::M84,
            mem: MemLayout::M84Rtype2,
            sound_ports: SoundPortKind::Rtype2,
            rtype2_tiles: true,
            has_soundram: false,
            bg_uses_tiles1: false,
            scroll_deltas: (4, -128, 4, -128),
            real_sample_nmi: true,
            fake_sample_nmi: false,
            v35_encrypted: false,
            mcu_is_8031: false,
            default_dsw: 0xF7FF,
            new_dsw_layout: false,
        },
        "hharryu" | "dkgensan" | "dkgensana" | "dkgensanm82" | "hharryb" | "hharryb2" => {
            M72Profile {
                variant: BoardVariant::M84,
                mem: MemLayout::M84Hharryu,
                sound_ports: SoundPortKind::Rtype2,
                rtype2_tiles: true,
                has_soundram: false,
                bg_uses_tiles1: false,
                scroll_deltas: (4, -128, 6, -128),
                real_sample_nmi: true,
                fake_sample_nmi: false,
                v35_encrypted: false,
                mcu_is_8031: false,
                default_dsw: 0xFDBF,
                new_dsw_layout: true,
            }
        }
        "cosmccop" | "gallop" => M72Profile {
            variant: BoardVariant::M84V35,
            mem: MemLayout::M84Kengo,
            sound_ports: SoundPortKind::Rtype2,
            rtype2_tiles: true,
            has_soundram: false,
            bg_uses_tiles1: false,
            scroll_deltas: (4, -128, 6, -128),
            real_sample_nmi: true,
            fake_sample_nmi: false,
            v35_encrypted: false,
            mcu_is_8031: false,
            default_dsw: 0xF9BF,
            new_dsw_layout: true,
        },
        "ltswords" | "kengo" | "kengoj" => M72Profile {
            variant: BoardVariant::M84V35,
            mem: MemLayout::M84Kengo,
            sound_ports: SoundPortKind::Rtype2,
            rtype2_tiles: true,
            has_soundram: false,
            bg_uses_tiles1: false,
            scroll_deltas: (4, -128, 6, -128),
            real_sample_nmi: true,
            fake_sample_nmi: false,
            v35_encrypted: true,
            mcu_is_8031: false,
            default_dsw: 0xFFBF,
            new_dsw_layout: true,
        },
        "poundfor" | "poundforj" | "poundforu" => M72Profile {
            variant: BoardVariant::M85,
            mem: MemLayout::M84Rtype2,
            sound_ports: SoundPortKind::Poundfor,
            rtype2_tiles: true,
            has_soundram: false,
            bg_uses_tiles1: false,
            scroll_deltas: (6, -128, 6, -128),
            real_sample_nmi: false,
            fake_sample_nmi: true,
            v35_encrypted: false,
            mcu_is_8031: false,
            default_dsw: 0xFDBF,
            new_dsw_layout: true,
        },
        "lohtb" | "loht_ms" => M72Profile {
            variant: BoardVariant::Lohtb,
            mem: MemLayout::Lohtb,
            sound_ports: SoundPortKind::M72Sample,
            rtype2_tiles: false,
            has_soundram: false,
            bg_uses_tiles1: true,
            scroll_deltas: (0, -128, 0, -128),
            real_sample_nmi: false,
            fake_sample_nmi: false,
            v35_encrypted: false,
            mcu_is_8031: false,
            default_dsw: 0xFDFB,
            new_dsw_layout: false,
        },
        _ => profile_for("rtype"),
    }
}

/// Shared board state accessed by the main V30/V35, sound Z80, and optional i8751 MCU buses.
struct M72State {
    profile: M72Profile,
    /// Main program ROM (1 MiB address image).
    main_rom: Vec<u8>,
    /// Sound CPU ROM (64 KiB, used when `!has_soundram`).
    sound_rom: Vec<u8>,
    /// MCU program ROM (4 KiB or 8 KiB, empty when no MCU).
    mcu_rom: Vec<u8>,
    /// Sample ROM bytes.
    samples_rom: Vec<u8>,
    /// Pre-decoded 8x8 foreground/unified tiles (`tiles0`).
    tiles0: Vec<u8>,
    num_tiles0: usize,
    /// Pre-decoded 8x8 background tiles (`tiles1`, empty if single tile ROM).
    tiles1: Vec<u8>,
    num_tiles1: usize,
    /// Pre-decoded 16x16 sprites (`sprites`).
    sprites: Vec<u8>,
    num_sprites: usize,
    /// Pre-decoded 16x16 secondary sprites (`sprites2` on M82).
    sprites2: Vec<u8>,
    num_sprites2: usize,

    /// Main work RAM (16 KiB).
    work_ram: Vec<u8>,
    /// Extra RAM at `0xAA800..0xAAFFF` on `lohtb` (2 KiB).
    lohtb_ram: Vec<u8>,
    /// Shared 64 KiB sound RAM (for `has_soundram`) or 4 KiB Z80 RAM (`0xF000..0xFFFF`).
    sound_ram: Vec<u8>,
    /// Live sprite RAM (1 KiB = 512 words).
    sprite_ram: [u8; 0x400],
    /// Buffered sprite RAM copied on `dmaon_w` (1 KiB = 512 words).
    sprite_buf: [u8; 0x400],
    /// Secondary sprite RAM for M82 `majtitle` (1 KiB = 512 words).
    sprite_ram2: [u8; 0x400],
    /// M82 rowscroll RAM (1 KiB = 512 words).
    rowscroll_ram: [u8; 0x400],
    /// Foreground tilemap RAM (16 KiB).
    vram0: Vec<u8>,
    /// Background tilemap RAM (16 KiB, or 64 KiB on M82).
    vram1: Vec<u8>,
    /// Palette RAM bank 0 (sprites, 1536 words) and bank 1 (tiles, 1536 words).
    pal_ram: [[u16; 0x600]; 2],
    /// Expanded 512-entry RGBA8888 palette (0..255 sprites, 256..511 tiles).
    palette_rgba: [[u8; 4]; 512],

    /// Simulated protection RAM (4 KiB, for `dbreedm72`/`dkgensanm72`).
    prot_ram: Vec<u8>,
    /// Fujitsu MB8421/MB8431 dual-port RAM (4 KiB, for `M72Mcu`).
    dpram: Mb8421Dpram,

    /// NEC uPD71059C / 8259A PIC.
    pic: Pic8259,
    /// Z80 IM 0 RST interrupt buffer.
    sound_irq: RstNegBuffer,
    /// Main -> Z80 command latch.
    soundlatch: SoundLatch8,
    /// Main -> Z80 sample latch (`soundlatch2`, triggers Z80 NMI on M72Mcu).
    soundlatch2: SoundLatch8,
    /// Z80/Main -> MCU sample latch (`mculatch`, drives MCU `/INT1`).
    mculatch: SoundLatch8,
    /// M72 sample pointer + 8-bit R2R DAC.
    m72_audio: M72Audio,
    /// Yamaha YM2151 FM synthesizer.
    ym2151: Ym2151,
    /// Dual uPD4701A trackball counters for M85 `poundfor`.
    trackball: [Upd4701; 2],

    /// True while Z80 sound CPU is held in reset (port 0x02 bit 4 = 0 on M72).
    sound_in_reset: bool,
    /// Pending Z80 NMI edge flag (from `soundlatch2` write).
    sound_nmi_pending: bool,
    /// MCU sample ROM pointer (24-bit byte address).
    mcu_sample_addr: u32,
    /// Raster IRQ scanline position (`(reg & 0x1FF) - 128`).
    raster_irq_pos: i32,
    /// Foreground / background scroll X and Y registers.
    scrollx: [u16; 2],
    scrolly: [u16; 2],
    /// Video blanking disable flag (port 0x02 bit 3).
    video_off: bool,
    /// Flip screen flag.
    flip_screen: bool,
    /// M82 rowscroll enable flag.
    m82_rowscroll: bool,
    /// M82 tilemap control register (`bit 6` selects 128x64 large BG tilemap).
    m82_tmcontrol: u16,

    /// Current frame input state (latched at frame start).
    in0: u16,
    in1: u16,
    dsw: u16,
    /// Live configuration overrides.
    config: DriverConfig,
}

impl M72State {
    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.lohtb_ram.fill(0);
        self.sound_ram.fill(0);
        self.sprite_ram.fill(0);
        self.sprite_buf.fill(0);
        self.sprite_ram2.fill(0);
        self.rowscroll_ram.fill(0);
        self.vram0.fill(0);
        self.vram1.fill(0);
        self.pal_ram = [[0; 0x600]; 2];
        self.palette_rgba = [[0, 0, 0, 0xFF]; 512];
        self.prot_ram.fill(0);
        self.dpram.reset();
        self.pic.reset();
        self.sound_irq.reset();
        self.soundlatch.reset();
        self.soundlatch2.reset();
        self.mculatch.reset();
        self.m72_audio.reset();
        self.ym2151.reset();
        self.trackball[0].reset();
        self.trackball[1].reset();
        self.sound_in_reset = self.profile.has_soundram;
        self.sound_nmi_pending = false;
        self.mcu_sample_addr = 0;
        self.raster_irq_pos = -1;
        self.scrollx = [0; 2];
        self.scrolly = [0; 2];
        self.video_off = false;
        self.flip_screen = false;
        self.m82_rowscroll = false;
        self.m82_tmcontrol = 0;
        self.in0 = 0xFFFF;
        self.in1 = 0xFFFF;
        self.dsw = self.effective_dsw(false);
    }

    fn effective_dsw(&self, service_active: bool) -> u16 {
        let mut dsw = self.profile.default_dsw;
        if self.config.free_play {
            if self.profile.new_dsw_layout {
                // Coin Mode 1 (bit 11 = 1) + Free Play (bits 12..15 = 0)
                dsw = (dsw | 0x0800) & !0xF000;
            } else {
                // Coin Mode 1 (bit 10 = 1) + Free Play (bits 4..7 = 0)
                dsw = (dsw | 0x0400) & !0x00F0;
            }
        }
        if service_active {
            if self.profile.new_dsw_layout {
                dsw &= !0x0080;
            } else {
                dsw &= !0x8000;
            }
        }
        dsw
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let mut in0 = 0xFFFFu16;
        let p1 = input.pads[0];
        if p1.has(ArcadePad::RIGHT) {
            in0 &= !0x0001;
        }
        if p1.has(ArcadePad::LEFT) {
            in0 &= !0x0002;
        }
        if p1.has(ArcadePad::DOWN) {
            in0 &= !0x0004;
        }
        if p1.has(ArcadePad::UP) {
            in0 &= !0x0008;
        }
        if p1.has(ArcadePad::BTN4) {
            in0 &= !0x0010;
        }
        if p1.has(ArcadePad::BTN3) {
            in0 &= !0x0020;
        }
        if p1.has(ArcadePad::BTN2) {
            in0 &= !0x0040;
        }
        if p1.has(ArcadePad::BTN1) {
            in0 &= !0x0080;
        }

        let p2 = input.pads[1];
        if p2.has(ArcadePad::RIGHT) {
            in0 &= !0x0100;
        }
        if p2.has(ArcadePad::LEFT) {
            in0 &= !0x0200;
        }
        if p2.has(ArcadePad::DOWN) {
            in0 &= !0x0400;
        }
        if p2.has(ArcadePad::UP) {
            in0 &= !0x0800;
        }
        if p2.has(ArcadePad::BTN4) {
            in0 &= !0x1000;
        }
        if p2.has(ArcadePad::BTN3) {
            in0 &= !0x2000;
        }
        if p2.has(ArcadePad::BTN2) {
            in0 &= !0x4000;
        }
        if p2.has(ArcadePad::BTN1) {
            in0 &= !0x8000;
        }
        self.in0 = in0;

        let mut in1 = 0xFFFFu16;
        if p1.has(ArcadePad::START) {
            in1 &= !0x0001;
        }
        if p2.has(ArcadePad::START) {
            in1 &= !0x0002;
        }
        if p1.has(ArcadePad::COIN) {
            in1 &= !0x0004;
        }
        if p2.has(ArcadePad::COIN) {
            in1 &= !0x0008;
        }
        if p1.has(ArcadePad::SERVICE) {
            in1 &= !0x0010;
        }
        if p1.has(ArcadePad::TEST) {
            in1 &= !0x0020;
        }
        self.in1 = in1;

        self.dsw = self.effective_dsw(input.service_active);

        if self.profile.variant == BoardVariant::M85 {
            // Modern gamepad + pointer trackball support for Pound for Pound.
            let mut dx0 = (input.pointer.dx * 128.0) as i16;
            let mut dy0 = -(input.pointer.dy * 128.0) as i16;
            // Analog stick fallback
            dx0 = dx0.wrapping_add(input.axes[0][0] / 2048);
            dy0 = dy0.wrapping_add(input.axes[0][1] / 2048);
            // D-pad fallback
            if p1.has(ArcadePad::RIGHT) {
                dx0 = dx0.wrapping_add(12);
            }
            if p1.has(ArcadePad::LEFT) {
                dx0 = dx0.wrapping_sub(12);
            }
            if p1.has(ArcadePad::UP) {
                dy0 = dy0.wrapping_add(12);
            }
            if p1.has(ArcadePad::DOWN) {
                dy0 = dy0.wrapping_sub(12);
            }
            let b1_0 = p1.has(ArcadePad::BTN1) || input.pointer.left;
            let b2_0 = p1.has(ArcadePad::BTN2) || input.pointer.right;
            self.trackball[0].update(dx0, dy0, b1_0, b2_0);

            let mut dx1 = -(input.axes[1][0] / 2048);
            let mut dy1 = -(input.axes[1][1] / 2048);
            if p2.has(ArcadePad::RIGHT) {
                dx1 = dx1.wrapping_sub(12);
            }
            if p2.has(ArcadePad::LEFT) {
                dx1 = dx1.wrapping_add(12);
            }
            if p2.has(ArcadePad::UP) {
                dy1 = dy1.wrapping_sub(12);
            }
            if p2.has(ArcadePad::DOWN) {
                dy1 = dy1.wrapping_add(12);
            }
            self.trackball[1].update(dx1, dy1, p2.has(ArcadePad::BTN1), p2.has(ArcadePad::BTN2));
        }
    }

    #[inline]
    fn refresh_sound_irq(&mut self) {
        self.sound_irq.set_rst18(self.soundlatch.pending);
        self.sound_irq.set_rst28(self.ym2151.irq());
    }

    fn palette_read_u8(&self, bank: usize, byte_off: usize) -> u8 {
        let word_off = (byte_off.min(0xBFF) >> 1) & !0x100;
        let val = self.pal_ram[bank][word_off] | 0xFFE0;
        if byte_off & 1 == 0 { val as u8 } else { (val >> 8) as u8 }
    }

    fn palette_write_u8(&mut self, bank: usize, byte_off: usize, val: u8) {
        let word_off = (byte_off.min(0xBFF) >> 1) & !0x100;
        if byte_off & 1 == 0 {
            self.pal_ram[bank][word_off] = (self.pal_ram[bank][word_off] & 0xFF00) | u16::from(val);
        } else {
            self.pal_ram[bank][word_off] =
                (self.pal_ram[bank][word_off] & 0x00FF) | (u16::from(val) << 8);
        }
        let color_idx = word_off & 0xFF;
        let r = (self.pal_ram[bank][color_idx] & 0x1F) as u8;
        let g = (self.pal_ram[bank][color_idx + 0x200] & 0x1F) as u8;
        let b = (self.pal_ram[bank][color_idx + 0x400] & 0x1F) as u8;
        self.palette_rgba[(bank << 8) | color_idx] = [pal5bit(r), pal5bit(g), pal5bit(b), 0xFF];
    }

    fn prot_read_u8(&mut self, off: usize) -> u8 {
        let off = off & 0xFFF;
        if off == 0xFFB {
            let code: &[u8] = match self.profile.variant {
                BoardVariant::M72ProtDbreed => &DBREEDM72_CODE,
                BoardVariant::M72ProtDkgen => &DKGENM72_CODE,
                _ => &[],
            };
            self.prot_ram[..code.len()].copy_from_slice(code);
        }
        self.prot_ram[off]
    }

    fn prot_write_u8(&mut self, off: usize, val: u8) {
        let off = off & 0xFFF;
        self.prot_ram[off] = !val;
        if off == 0xFFF && val == 0 {
            let crc: &[u8] = match self.profile.variant {
                BoardVariant::M72ProtDbreed => &DBREEDM72_CRC,
                BoardVariant::M72ProtDkgen => &DKGENM72_CRC,
                _ => &[],
            };
            // In MAME: copy_le(&m_protection_ram[0x0fe0], crc, CRC_LEN) -> word offset 0x0FE0 = byte 0x1FC0?
            // Note: 0x0FE0 in u16 array of size 0x800 wraps/clamps safely; place at byte 0xFC0 if in bounds.
            let dst = 0xFC0;
            if dst + crc.len() <= self.prot_ram.len() {
                self.prot_ram[dst..dst + crc.len()].copy_from_slice(crc);
            }
        }
    }

    fn write_irq_line(&mut self, data: u16) {
        self.raster_irq_pos = i32::from(data & 0x1FF) - 128;
        self.pic.set_ir(2, false);
    }

    fn trigger_sprite_dma(&mut self) {
        self.sprite_buf.copy_from_slice(&self.sprite_ram);
    }

    fn write_port02(&mut self, data: u8) {
        let dip_flip = ((self.dsw >> 8) & 1) == 0;
        self.flip_screen = ((data >> 2) & 1 != 0) ^ dip_flip;
        self.video_off = (data & 0x08) != 0;
        match self.profile.variant {
            BoardVariant::Rtype
            | BoardVariant::M72Mcu
            | BoardVariant::M72McuAirduel
            | BoardVariant::M72ProtDbreed
            | BoardVariant::M72ProtDkgen => {
                // Bit 4 resets sound CPU (active low).
                self.sound_in_reset = (data & 0x10) == 0;
            }
            BoardVariant::M85 => {
                let rst = (data & 0x40) != 0;
                self.trackball[0].set_reset(rst);
                self.trackball[1].set_reset(rst);
            }
            _ => {}
        }
    }

    fn main_read_u8(&mut self, addr: u32) -> u8 {
        let a = addr & 0xF_FFFF;
        if a >= 0xFFFF0 {
            return self.main_rom[a as usize];
        }
        match self.profile.mem {
            MemLayout::Rtype => match a {
                0x00000..=0x3FFFF => self.main_rom[a as usize],
                0x40000..=0x43FFF => self.work_ram[(a - 0x40000) as usize],
                0xC0000..=0xC03FF => self.sprite_ram[(a - 0xC0000) as usize],
                0xC8000..=0xC8BFF => self.palette_read_u8(0, (a - 0xC8000) as usize),
                0xCC000..=0xCCBFF => self.palette_read_u8(1, (a - 0xCC000) as usize),
                0xD0000..=0xD3FFF => self.vram0[(a - 0xD0000) as usize],
                0xD8000..=0xDBFFF => self.vram1[(a - 0xD8000) as usize],
                0xE0000..=0xEFFFF => self.sound_ram[(a - 0xE0000) as usize],
                _ => 0xFF,
            },
            MemLayout::M72Common { wram_base } => {
                if a < 0x80000 {
                    return self.main_rom[a as usize];
                }
                if a >= wram_base && a < wram_base + 0x4000 {
                    return self.work_ram[(a - wram_base) as usize];
                }
                match a {
                    0xB0000..=0xB0FFF => match self.profile.variant {
                        BoardVariant::M72Mcu | BoardVariant::M72McuAirduel => {
                            self.dpram.left_read_u8((a - 0xB0000) as usize)
                        }
                        BoardVariant::M72ProtDbreed | BoardVariant::M72ProtDkgen => {
                            self.prot_read_u8((a - 0xB0000) as usize)
                        }
                        _ => 0xFF,
                    },
                    0xC0000..=0xC03FF => self.sprite_ram[(a - 0xC0000) as usize],
                    0xC8000..=0xC8BFF => self.palette_read_u8(0, (a - 0xC8000) as usize),
                    0xCC000..=0xCCBFF => self.palette_read_u8(1, (a - 0xCC000) as usize),
                    0xD0000..=0xD3FFF => self.vram0[(a - 0xD0000) as usize],
                    0xD8000..=0xDBFFF => self.vram1[(a - 0xD8000) as usize],
                    0xE0000..=0xEFFFF if self.profile.has_soundram => {
                        self.sound_ram[(a - 0xE0000) as usize]
                    }
                    _ => 0xFF,
                }
            }
            MemLayout::M84Rtype2 => match a {
                0x00000..=0x7FFFF => self.main_rom[a as usize],
                0xC0000..=0xC03FF => self.sprite_ram[(a - 0xC0000) as usize],
                0xC8000..=0xC8BFF => self.palette_read_u8(0, (a - 0xC8000) as usize),
                0xD0000..=0xD3FFF => self.vram0[(a - 0xD0000) as usize],
                0xD4000..=0xD7FFF => self.vram1[(a - 0xD4000) as usize],
                0xD8000..=0xD8BFF => self.palette_read_u8(1, (a - 0xD8000) as usize),
                0xE0000..=0xE3FFF => self.work_ram[(a - 0xE0000) as usize],
                _ => 0xFF,
            },
            MemLayout::M84Hharryu => match a {
                0x00000..=0x7FFFF => self.main_rom[a as usize],
                0xA0000..=0xA0BFF => self.palette_read_u8(0, (a - 0xA0000) as usize),
                0xA8000..=0xA8BFF => self.palette_read_u8(1, (a - 0xA8000) as usize),
                0xC0000..=0xC03FF => self.sprite_ram[(a - 0xC0000) as usize],
                0xD0000..=0xD3FFF => self.vram0[(a - 0xD0000) as usize],
                0xD4000..=0xD7FFF => self.vram1[(a - 0xD4000) as usize],
                0xE0000..=0xE3FFF => self.work_ram[(a - 0xE0000) as usize],
                _ => 0xFF,
            },
            MemLayout::M84Kengo => match a {
                0x00000..=0x7FFFF => self.main_rom[a as usize],
                0x80000..=0x83FFF => self.vram0[(a - 0x80000) as usize],
                0x84000..=0x87FFF => self.vram1[(a - 0x84000) as usize],
                0xA0000..=0xA0BFF => self.palette_read_u8(0, (a - 0xA0000) as usize),
                0xA8000..=0xA8BFF => self.palette_read_u8(1, (a - 0xA8000) as usize),
                0xC0000..=0xC03FF => self.sprite_ram[(a - 0xC0000) as usize],
                0xE0000..=0xE3FFF => self.work_ram[(a - 0xE0000) as usize],
                _ => 0xFF,
            },
            MemLayout::M82 => match a {
                0x00000..=0x7FFFF => self.main_rom[a as usize],
                0xA0000..=0xA03FF => self.rowscroll_ram[(a - 0xA0000) as usize],
                0xA4000..=0xA4BFF => self.palette_read_u8(1, (a - 0xA4000) as usize),
                0xAC000..=0xAFFFF => self.vram0[(a - 0xAC000) as usize],
                0xB0000..=0xBFFFF => self.vram1[(a - 0xB0000) as usize],
                0xC0000..=0xC03FF => self.sprite_ram[(a - 0xC0000) as usize],
                0xC8000..=0xC83FF => self.sprite_ram2[(a - 0xC8000) as usize],
                0xCC000..=0xCCBFF => self.palette_read_u8(0, (a - 0xCC000) as usize),
                0xD0000..=0xD3FFF => self.work_ram[(a - 0xD0000) as usize],
                _ => 0xFF,
            },
            MemLayout::Lohtb => match a {
                0x00000..=0x7FFFF => self.main_rom[a as usize],
                0x80000..=0x803FF => self.sprite_ram[(a - 0x80000) as usize],
                0xA0000..=0xA3FFF => self.work_ram[(a - 0xA0000) as usize],
                0xAA800..=0xAAFFF => self.lohtb_ram[(a - 0xAA800) as usize],
                0xC8000..=0xC8BFF => self.palette_read_u8(0, (a - 0xC8000) as usize),
                0xCC000..=0xCCBFF => self.palette_read_u8(1, (a - 0xCC000) as usize),
                0xD0000..=0xD3FFF => self.vram0[(a - 0xD0000) as usize],
                0xD8000..=0xDBFFF => self.vram1[(a - 0xD8000) as usize],
                _ => 0xFF,
            },
        }
    }

    fn main_write_u8(&mut self, addr: u32, val: u8) {
        let a = addr & 0xF_FFFF;
        match self.profile.mem {
            MemLayout::Rtype => match a {
                0x40000..=0x43FFF => self.work_ram[(a - 0x40000) as usize] = val,
                0xC0000..=0xC03FF => self.sprite_ram[(a - 0xC0000) as usize] = val,
                0xC8000..=0xC8BFF => self.palette_write_u8(0, (a - 0xC8000) as usize, val),
                0xCC000..=0xCCBFF => self.palette_write_u8(1, (a - 0xCC000) as usize, val),
                0xD0000..=0xD3FFF => self.vram0[(a - 0xD0000) as usize] = val,
                0xD8000..=0xDBFFF => self.vram1[(a - 0xD8000) as usize] = val,
                0xE0000..=0xEFFFF => self.sound_ram[(a - 0xE0000) as usize] = val,
                _ => {}
            },
            MemLayout::M72Common { wram_base } => {
                if a >= wram_base && a < wram_base + 0x4000 {
                    self.work_ram[(a - wram_base) as usize] = val;
                    return;
                }
                match a {
                    0xB0000..=0xB0FFF => match self.profile.variant {
                        BoardVariant::M72Mcu | BoardVariant::M72McuAirduel => {
                            self.dpram.left_write_u8((a - 0xB0000) as usize, val);
                        }
                        BoardVariant::M72ProtDbreed | BoardVariant::M72ProtDkgen => {
                            self.prot_write_u8((a - 0xB0000) as usize, val);
                        }
                        _ => {}
                    },
                    0xC0000..=0xC03FF => self.sprite_ram[(a - 0xC0000) as usize] = val,
                    0xC8000..=0xC8BFF => self.palette_write_u8(0, (a - 0xC8000) as usize, val),
                    0xCC000..=0xCCBFF => self.palette_write_u8(1, (a - 0xCC000) as usize, val),
                    0xD0000..=0xD3FFF => self.vram0[(a - 0xD0000) as usize] = val,
                    0xD8000..=0xDBFFF => self.vram1[(a - 0xD8000) as usize] = val,
                    0xE0000..=0xEFFFF if self.profile.has_soundram => {
                        self.sound_ram[(a - 0xE0000) as usize] = val;
                    }
                    _ => {}
                }
            }
            MemLayout::M84Rtype2 => match a {
                0xB0000 => {
                    let cur = (self.raster_irq_pos + 128) as u16;
                    self.write_irq_line((cur & 0xFF00) | u16::from(val));
                }
                0xB0001 => {
                    let cur = (self.raster_irq_pos + 128) as u16;
                    self.write_irq_line((cur & 0x00FF) | (u16::from(val) << 8));
                }
                0xBC000 => self.trigger_sprite_dma(),
                0xC0000..=0xC03FF => self.sprite_ram[(a - 0xC0000) as usize] = val,
                0xC8000..=0xC8BFF => self.palette_write_u8(0, (a - 0xC8000) as usize, val),
                0xD0000..=0xD3FFF => self.vram0[(a - 0xD0000) as usize] = val,
                0xD4000..=0xD7FFF => self.vram1[(a - 0xD4000) as usize] = val,
                0xD8000..=0xD8BFF => self.palette_write_u8(1, (a - 0xD8000) as usize, val),
                0xE0000..=0xE3FFF => self.work_ram[(a - 0xE0000) as usize] = val,
                _ => {}
            },
            MemLayout::M84Hharryu => match a {
                0xA0000..=0xA0BFF => self.palette_write_u8(0, (a - 0xA0000) as usize, val),
                0xA8000..=0xA8BFF => self.palette_write_u8(1, (a - 0xA8000) as usize, val),
                0xB0000 => {
                    let cur = (self.raster_irq_pos + 128) as u16;
                    self.write_irq_line((cur & 0xFF00) | u16::from(val));
                }
                0xB0001 => {
                    let cur = (self.raster_irq_pos + 128) as u16;
                    self.write_irq_line((cur & 0x00FF) | (u16::from(val) << 8));
                }
                0xBC000 => self.trigger_sprite_dma(),
                0xC0000..=0xC03FF => self.sprite_ram[(a - 0xC0000) as usize] = val,
                0xD0000..=0xD3FFF => self.vram0[(a - 0xD0000) as usize] = val,
                0xD4000..=0xD7FFF => self.vram1[(a - 0xD4000) as usize] = val,
                0xE0000..=0xE3FFF => self.work_ram[(a - 0xE0000) as usize] = val,
                _ => {}
            },
            MemLayout::M84Kengo => match a {
                0x80000..=0x83FFF => self.vram0[(a - 0x80000) as usize] = val,
                0x84000..=0x87FFF => self.vram1[(a - 0x84000) as usize] = val,
                0xA0000..=0xA0BFF => self.palette_write_u8(0, (a - 0xA0000) as usize, val),
                0xA8000..=0xA8BFF => self.palette_write_u8(1, (a - 0xA8000) as usize, val),
                0xB0000 => {
                    let cur = (self.raster_irq_pos + 128) as u16;
                    self.write_irq_line((cur & 0xFF00) | u16::from(val));
                }
                0xB0001 => {
                    let cur = (self.raster_irq_pos + 128) as u16;
                    self.write_irq_line((cur & 0x00FF) | (u16::from(val) << 8));
                }
                0xBC000 => self.trigger_sprite_dma(),
                0xC0000..=0xC03FF => self.sprite_ram[(a - 0xC0000) as usize] = val,
                0xE0000..=0xE3FFF => self.work_ram[(a - 0xE0000) as usize] = val,
                _ => {}
            },
            MemLayout::M82 => match a {
                0xA0000..=0xA03FF => self.rowscroll_ram[(a - 0xA0000) as usize] = val,
                0xA4000..=0xA4BFF => self.palette_write_u8(1, (a - 0xA4000) as usize, val),
                0xAC000..=0xAFFFF => self.vram0[(a - 0xAC000) as usize] = val,
                0xB0000..=0xBFFFF => self.vram1[(a - 0xB0000) as usize] = val,
                0xC0000..=0xC03FF => self.sprite_ram[(a - 0xC0000) as usize] = val,
                0xC8000..=0xC83FF => self.sprite_ram2[(a - 0xC8000) as usize] = val,
                0xCC000..=0xCCBFF => self.palette_write_u8(0, (a - 0xCC000) as usize, val),
                0xD0000..=0xD3FFF => self.work_ram[(a - 0xD0000) as usize] = val,
                0xE0000 => {
                    let cur = (self.raster_irq_pos + 128) as u16;
                    self.write_irq_line((cur & 0xFF00) | u16::from(val));
                }
                0xE0001 => {
                    let cur = (self.raster_irq_pos + 128) as u16;
                    self.write_irq_line((cur & 0x00FF) | (u16::from(val) << 8));
                }
                0xEC000 => self.trigger_sprite_dma(),
                _ => {}
            },
            MemLayout::Lohtb => match a {
                0x80000..=0x803FF => self.sprite_ram[(a - 0x80000) as usize] = val,
                0xA0000..=0xA3FFF => self.work_ram[(a - 0xA0000) as usize] = val,
                0xAA800..=0xAAFFF => self.lohtb_ram[(a - 0xAA800) as usize] = val,
                0xC8000..=0xC8BFF => self.palette_write_u8(0, (a - 0xC8000) as usize, val),
                0xCC000..=0xCCBFF => self.palette_write_u8(1, (a - 0xCC000) as usize, val),
                0xD0000..=0xD3FFF => self.vram0[(a - 0xD0000) as usize] = val,
                0xD8000..=0xDBFFF => self.vram1[(a - 0xD8000) as usize] = val,
                _ => {}
            },
        }
    }

    fn main_in_u8(&mut self, port: u16) -> u8 {
        if self.profile.variant == BoardVariant::Lohtb {
            return match port {
                0x20 => self.in0 as u8,
                0x21 => (self.in0 >> 8) as u8,
                0x22 => self.in1 as u8,
                0x23 => (self.in1 >> 8) as u8,
                0x24 => self.dsw as u8,
                0x25 => (self.dsw >> 8) as u8,
                _ => 0xFF,
            };
        }
        match port {
            0x00 => self.in0 as u8,
            0x01 => (self.in0 >> 8) as u8,
            0x02 => self.in1 as u8,
            0x03 => (self.in1 >> 8) as u8,
            0x04 => self.dsw as u8,
            0x05 => (self.dsw >> 8) as u8,
            0x08..=0x0F if self.profile.variant == BoardVariant::M85 => {
                let off = ((port - 0x08) >> 1) as u8;
                if port & 1 == 0 {
                    self.trackball[0].read_xy(off)
                } else {
                    self.trackball[1].read_xy(off)
                }
            }
            0x40 => self.pic.read(0),
            0x42 => self.pic.read(1),
            _ => 0xFF,
        }
    }

    fn main_out_u8(&mut self, port: u16, val: u8) {
        if self.profile.variant == BoardVariant::Lohtb {
            return;
        }
        match port {
            0x00 => {
                self.soundlatch.write(val);
                self.refresh_sound_irq();
            }
            0x02 => self.write_port02(val),
            0x04 if matches!(
                self.profile.variant,
                BoardVariant::Rtype
                    | BoardVariant::M72Mcu
                    | BoardVariant::M72McuAirduel
                    | BoardVariant::M72ProtDbreed
                    | BoardVariant::M72ProtDkgen
                    | BoardVariant::M81
            ) =>
            {
                self.trigger_sprite_dma();
            }
            0x06 if matches!(
                self.profile.variant,
                BoardVariant::Rtype
                    | BoardVariant::M72Mcu
                    | BoardVariant::M72McuAirduel
                    | BoardVariant::M72ProtDbreed
                    | BoardVariant::M72ProtDkgen
                    | BoardVariant::M81
            ) =>
            {
                let cur = (self.raster_irq_pos + 128) as u16;
                self.write_irq_line((cur & 0xFF00) | u16::from(val));
            }
            0x07 if matches!(
                self.profile.variant,
                BoardVariant::Rtype
                    | BoardVariant::M72Mcu
                    | BoardVariant::M72McuAirduel
                    | BoardVariant::M72ProtDbreed
                    | BoardVariant::M72ProtDkgen
                    | BoardVariant::M81
            ) =>
            {
                let cur = (self.raster_irq_pos + 128) as u16;
                self.write_irq_line((cur & 0x00FF) | (u16::from(val) << 8));
            }
            0x40 => self.pic.write(0, val),
            0x42 => self.pic.write(1, val),
            0x80 => self.scrolly[0] = (self.scrolly[0] & 0xFF00) | u16::from(val),
            0x81 => self.scrolly[0] = (self.scrolly[0] & 0x00FF) | (u16::from(val) << 8),
            0x82 => self.scrollx[0] = (self.scrollx[0] & 0xFF00) | u16::from(val),
            0x83 => self.scrollx[0] = (self.scrollx[0] & 0x00FF) | (u16::from(val) << 8),
            0x84 => self.scrolly[1] = (self.scrolly[1] & 0xFF00) | u16::from(val),
            0x85 => self.scrolly[1] = (self.scrolly[1] & 0x00FF) | (u16::from(val) << 8),
            0x86 => self.scrollx[1] = (self.scrollx[1] & 0xFF00) | u16::from(val),
            0x87 => self.scrollx[1] = (self.scrollx[1] & 0x00FF) | (u16::from(val) << 8),
            0x8C if self.profile.variant == BoardVariant::M82 => {
                self.m82_tmcontrol = (self.m82_tmcontrol & 0xFF00) | u16::from(val);
            }
            0x8D if self.profile.variant == BoardVariant::M82 => {
                self.m82_tmcontrol = (self.m82_tmcontrol & 0x00FF) | (u16::from(val) << 8);
            }
            0x8F if self.profile.variant == BoardVariant::M82 => {
                self.m82_rowscroll = val != 0;
            }
            0xC0 => match self.profile.variant {
                BoardVariant::M72Mcu => {
                    self.soundlatch2.write(val);
                    self.sound_nmi_pending = true;
                }
                BoardVariant::M72McuAirduel => {
                    self.mculatch.write(val);
                }
                BoardVariant::M72ProtDbreed => {
                    if let Some(&start) = DBREEDM72_SAMPLES.get(usize::from(val)) {
                        self.m72_audio.set_sample_start(start);
                    }
                }
                BoardVariant::M72ProtDkgen => {
                    if let Some(&start) = DKGENM72_SAMPLES.get(usize::from(val)) {
                        self.m72_audio.set_sample_start(start);
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn render_scanline(&self, y: usize, fb: &mut [u8], pri_buf: &mut [u8]) {
        let row_rgba = y * SCREEN_W * 4;
        let row_pri = y * SCREEN_W;
        if self.video_off {
            for x in 0..SCREEN_W {
                let p = row_rgba + x * 4;
                fb[p..p + 4].copy_from_slice(&[0, 0, 0, 0xFF]);
                pri_buf[row_pri + x] = 0;
            }
            return;
        }

        // Clear priority buffer for this scanline.
        pri_buf[row_pri..row_pri + SCREEN_W].fill(0);

        let screen_y = if self.flip_screen { 255 - y as i32 } else { y as i32 };
        let (fg_dx, fg_dy, bg_dx, bg_dy) = self.profile.scroll_deltas;
        let is_m82 = self.profile.variant == BoardVariant::M82;
        let m82_large = is_m82 && (self.m82_tmcontrol & 0x40) != 0;

        // MAME places a tilemap at its dx/dy less its scroll (`tilemap.cpp` `effective_rowscroll`):
        // a pixel comes from screen + scroll - dx/dy.
        let fg_sx = i32::from(self.scrollx[0]) - fg_dx;
        let fg_sy = i32::from(self.scrolly[0]) - fg_dy;

        let bg_sy = i32::from(self.scrolly[1]) - bg_dy;
        let bg_sx = if is_m82 {
            let base_dx = if m82_large { 4 } else { 6 - 256 };
            if self.m82_rowscroll {
                // Tilemap row `(i + scrolly) & 0x1ff` scrolls by `256 + rowscroll[i]`.
                let row = (screen_y + bg_sy) & 0x1FF;
                let rs_idx = ((row - i32::from(self.scrolly[1])) & 0x1FF) as usize;
                let rs_val = u16::from_le_bytes([
                    self.rowscroll_ram[rs_idx * 2],
                    self.rowscroll_ram[rs_idx * 2 + 1],
                ]);
                256 + i32::from(rs_val) - base_dx
            } else {
                256 + i32::from(self.scrollx[1]) - base_dx
            }
        } else {
            i32::from(self.scrollx[1]) - bg_dx
        };

        let bg_tiles = if self.profile.bg_uses_tiles1 && self.num_tiles1 > 0 {
            (&self.tiles1, self.num_tiles1)
        } else {
            (&self.tiles0, self.num_tiles0)
        };
        let fg_tiles = (&self.tiles0, self.num_tiles0);

        let bg_map_w = if m82_large { 1024 } else { 512 };
        let bg_row_stride = if m82_large { 256 } else { 64 };
        let bg_y = (screen_y + bg_sy) & 511;
        let bg_ty = (bg_y >> 3) as usize;
        let bg_py = (bg_y & 7) as usize;

        let fg_y = (screen_y + fg_sy) & 511;
        let fg_ty = (fg_y >> 3) as usize;
        let fg_py = (fg_y & 7) as usize;

        for x_out in 0..SCREEN_W {
            let screen_x = if self.flip_screen {
                511 - (x_out as i32 + VIS_MIN_X)
            } else {
                x_out as i32 + VIS_MIN_X
            };

            // Sample BG pixel
            let (bg_pen, bg_color, bg_group) = if bg_tiles.1 > 0 {
                let bx = (screen_x + bg_sx) & (bg_map_w - 1);
                let tx = (bx >> 3) as usize;
                let px = (bx & 7) as usize;
                let tile_idx = bg_ty * bg_row_stride + tx;
                let voff = (tile_idx * 4) & (self.vram1.len() - 1);
                let code_w = u16::from_le_bytes([self.vram1[voff], self.vram1[voff + 1]]);
                let attr_w = u16::from_le_bytes([self.vram1[voff + 2], self.vram1[voff + 3]]);
                let (tile, col, fx, fy, grp) = if self.profile.rtype2_tiles {
                    (
                        usize::from(code_w),
                        usize::from(attr_w & 0x0F),
                        (attr_w & 0x20) != 0,
                        (attr_w & 0x40) != 0,
                        ((attr_w >> 7) & 3) as u8,
                    )
                } else {
                    (
                        usize::from(code_w & 0x3FFF),
                        usize::from(attr_w & 0x0F),
                        (code_w & 0x4000) != 0,
                        (code_w & 0x8000) != 0,
                        ((attr_w >> 6) & 3) as u8,
                    )
                };
                let t = tile % bg_tiles.1;
                let sx = if fx { 7 - px } else { px };
                let sy = if fy { 7 - bg_py } else { bg_py };
                let pen = bg_tiles.0[t * 64 + sy * 8 + sx];
                (pen, col, grp)
            } else {
                (0u8, 0usize, 0u8)
            };

            // Sample FG pixel
            let (fg_pen, fg_color, fg_group) = if fg_tiles.1 > 0 {
                let fx_coord = (screen_x + fg_sx) & 511;
                let tx = (fx_coord >> 3) as usize;
                let px = (fx_coord & 7) as usize;
                let tile_idx = fg_ty * 64 + tx;
                let voff = (tile_idx * 4) & (self.vram0.len() - 1);
                let code_w = u16::from_le_bytes([self.vram0[voff], self.vram0[voff + 1]]);
                let attr_w = u16::from_le_bytes([self.vram0[voff + 2], self.vram0[voff + 3]]);
                let (tile, col, fx, fy, grp) = if self.profile.rtype2_tiles {
                    (
                        usize::from(code_w),
                        usize::from(attr_w & 0x0F),
                        (attr_w & 0x20) != 0,
                        (attr_w & 0x40) != 0,
                        ((attr_w >> 7) & 3) as u8,
                    )
                } else {
                    (
                        usize::from(code_w & 0x3FFF),
                        usize::from(attr_w & 0x0F),
                        (code_w & 0x4000) != 0,
                        (code_w & 0x8000) != 0,
                        ((attr_w >> 6) & 3) as u8,
                    )
                };
                let t = tile % fg_tiles.1;
                let sx = if fx { 7 - px } else { px };
                let sy = if fy { 7 - fg_py } else { fg_py };
                let pen = fg_tiles.0[t * 64 + sy * 8 + sx];
                (pen, col, grp)
            } else {
                (0u8, 0usize, 0u8)
            };

            // Evaluate sprite priority mask (matches MAME LAYER0 priority fill).
            let bg_hi_sprite = match bg_group {
                0 => false,
                1 => bg_pen >= 8,
                _ => bg_pen != 0,
            };
            let fg_hi = match fg_group {
                0 => false,
                1 => fg_pen >= 8,
                _ => fg_pen != 0,
            };
            if bg_hi_sprite || fg_hi {
                pri_buf[row_pri + x_out] = 1;
            }

            // Tile-tile compositing (BG group 2 is low-pri against FG tiles on M72).
            let bg_hi_tile = match bg_group {
                0 => false,
                1 => bg_pen >= 8,
                2 => false,
                _ => bg_pen != 0,
            };
            let final_pal_idx = if fg_hi {
                256 + fg_color * 16 + usize::from(fg_pen)
            } else if bg_hi_tile {
                256 + bg_color * 16 + usize::from(bg_pen)
            } else if fg_pen != 0 {
                256 + fg_color * 16 + usize::from(fg_pen)
            } else {
                256 + bg_color * 16 + usize::from(bg_pen)
            };

            let dst = row_rgba + x_out * 4;
            fb[dst..dst + 4].copy_from_slice(&self.palette_rgba[final_pal_idx & 0x1FF]);
        }
    }

    fn draw_sprites(&self, fb: &mut [u8], pri_buf: &[u8]) {
        if self.video_off || self.num_sprites == 0 {
            return;
        }
        let mut i = 0usize;
        while i < 512 {
            let w0 = u16::from_le_bytes([self.sprite_buf[i * 2], self.sprite_buf[i * 2 + 1]]);
            let w1 = u16::from_le_bytes([self.sprite_buf[i * 2 + 2], self.sprite_buf[i * 2 + 3]]);
            let w2 = u16::from_le_bytes([self.sprite_buf[i * 2 + 4], self.sprite_buf[i * 2 + 5]]);
            let w3 = u16::from_le_bytes([self.sprite_buf[i * 2 + 6], self.sprite_buf[i * 2 + 7]]);

            let w = 1usize << ((w2 >> 14) & 3);
            let h = 1usize << ((w2 >> 12) & 3);
            let code = usize::from(w1);
            let color = usize::from(w2 & 0x0F);
            let mut sx = -256 + i32::from(w3 & 0x3FF);
            let mut sy = 384 - i32::from(w0 & 0x1FF) - 16 * (h as i32);
            let mut flipx = (w2 & 0x0800) != 0;
            let mut flipy = (w2 & 0x0400) != 0;

            if self.flip_screen {
                sx = 512 - 16 * (w as i32) - sx;
                sy = 284 - 16 * (h as i32) - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            for tx in 0..w {
                for ty in 0..h {
                    let c = code
                        + 8 * if flipx { w - 1 - tx } else { tx }
                        + if flipy { h - 1 - ty } else { ty };
                    let spr = c % self.num_sprites;
                    let base_x = sx + 16 * (tx as i32) - VIS_MIN_X;
                    let base_y = sy + 16 * (ty as i32);
                    if base_x + 16 <= 0
                        || base_x >= SCREEN_W as i32
                        || base_y + 16 <= 0
                        || base_y >= SCREEN_H as i32
                    {
                        continue;
                    }
                    let src_base = spr * 256;
                    for py in 0..16i32 {
                        let dy = base_y + py;
                        if !(0..SCREEN_H as i32).contains(&dy) {
                            continue;
                        }
                        let spy = if flipy { 15 - py } else { py } as usize;
                        let row_p = (dy as usize) * SCREEN_W;
                        let row_r = row_p * 4;
                        for px in 0..16i32 {
                            let dx = base_x + px;
                            if !(0..SCREEN_W as i32).contains(&dx) {
                                continue;
                            }
                            let dxu = dx as usize;
                            if pri_buf[row_p + dxu] != 0 {
                                continue;
                            }
                            let spx = if flipx { 15 - px } else { px } as usize;
                            let pen = self.sprites[src_base + spy * 16 + spx];
                            if pen != 0 {
                                let dst = row_r + dxu * 4;
                                fb[dst..dst + 4].copy_from_slice(
                                    &self.palette_rgba[color * 16 + usize::from(pen)],
                                );
                            }
                        }
                    }
                }
            }

            i += w * 4;
        }

        // Secondary sprite layer for M82 (Major Title).
        if self.profile.variant == BoardVariant::M82 && self.num_sprites2 > 0 {
            for offs in (0..512).step_by(4) {
                let w0 = u16::from_le_bytes([
                    self.sprite_ram2[offs * 2],
                    self.sprite_ram2[offs * 2 + 1],
                ]);
                let w1 = u16::from_le_bytes([
                    self.sprite_ram2[offs * 2 + 2],
                    self.sprite_ram2[offs * 2 + 3],
                ]);
                let w2 = u16::from_le_bytes([
                    self.sprite_ram2[offs * 2 + 4],
                    self.sprite_ram2[offs * 2 + 5],
                ]);
                let w3 = u16::from_le_bytes([
                    self.sprite_ram2[offs * 2 + 6],
                    self.sprite_ram2[offs * 2 + 7],
                ]);

                let h = 1usize << ((w2 >> 12) & 3);
                let code = usize::from(w1);
                let color = usize::from(w2 & 0x0F);
                let mut sx = -256 + i32::from(w3 & 0x3FF);
                let mut sy = 384 - i32::from(w0 & 0x1FF) - 16 * (h as i32);
                let mut flipx = (w2 & 0x0800) != 0;
                let mut flipy = (w2 & 0x0400) != 0;
                if self.flip_screen {
                    sx = 512 - 16 - sx;
                    sy = 256 - 16 * (h as i32) - sy;
                    flipx = !flipx;
                    flipy = !flipy;
                }
                for ty in 0..h {
                    let c = (code + if flipy { h - 1 - ty } else { ty }) % self.num_sprites2;
                    let base_x = sx - VIS_MIN_X;
                    let base_y = sy + 16 * (ty as i32);
                    if base_x + 16 <= 0
                        || base_x >= SCREEN_W as i32
                        || base_y + 16 <= 0
                        || base_y >= SCREEN_H as i32
                    {
                        continue;
                    }
                    let src_base = c * 256;
                    for py in 0..16i32 {
                        let dy = base_y + py;
                        if !(0..SCREEN_H as i32).contains(&dy) {
                            continue;
                        }
                        let spy = if flipy { 15 - py } else { py } as usize;
                        let row_r = (dy as usize) * SCREEN_W * 4;
                        for px in 0..16i32 {
                            let dx = base_x + px;
                            if !(0..SCREEN_W as i32).contains(&dx) {
                                continue;
                            }
                            let spx = if flipx { 15 - px } else { px } as usize;
                            let pen = self.sprites2[src_base + spy * 16 + spx];
                            if pen != 0 {
                                let dst = row_r + (dx as usize) * 4;
                                fb[dst..dst + 4].copy_from_slice(
                                    &self.palette_rgba[color * 16 + usize::from(pen)],
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Main V30/V35 CPU bus adapter for M72.
struct M72MainBus<'a>(&'a mut M72State);

impl V30Bus for M72MainBus<'_> {
    fn read_u8(&mut self, addr: u32) -> u8 {
        self.0.main_read_u8(addr)
    }

    fn write_u8(&mut self, addr: u32, val: u8) {
        self.0.main_write_u8(addr, val);
    }

    fn fetch_u8(&mut self, addr: u32) -> u8 {
        self.0.main_read_u8(addr)
    }

    fn fetch_op_u8(&mut self, addr: u32) -> u8 {
        let raw = self.0.main_read_u8(addr);
        if self.0.profile.v35_encrypted { GUNFORCE_DECRYPT[usize::from(raw)] } else { raw }
    }

    fn in_u8(&mut self, port: u16) -> u8 {
        self.0.main_in_u8(port)
    }

    fn out_u8(&mut self, port: u16, val: u8) {
        self.0.main_out_u8(port, val);
    }

    fn poll_irq(&mut self) -> Option<u8> {
        self.0.pic.poll_irq()
    }

    fn ack_irq(&mut self, _vec: u8) {
        let _ = self.0.pic.acknowledge();
    }

    /// The program ROM and the work RAM of each layout (MAME `m72.cpp` main maps), which only
    /// this CPU writes; its interrupts come from the PIC, set between runs.
    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0xF_FFFF;
        let wram = match self.0.profile.mem {
            MemLayout::Rtype => return !(0x44000..0xFFFF0).contains(&a),
            MemLayout::M72Common { wram_base } => wram_base,
            MemLayout::M84Rtype2 | MemLayout::M84Hharryu | MemLayout::M84Kengo => 0xE0000,
            MemLayout::M82 => 0xD0000,
            MemLayout::Lohtb => 0xA0000,
        };
        a < 0x80000 || (wram..wram + 0x4000).contains(&a) || a >= 0xFFFF0
    }
}

/// Sound Z80 CPU bus adapter for M72.
struct M72SoundBus<'a>(&'a mut M72State);

impl Z80Bus for M72SoundBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.profile.has_soundram {
            self.0.sound_ram[usize::from(address)]
        } else if address < 0xF000 {
            self.0.sound_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
        } else {
            self.0.sound_ram[usize::from(address - 0xF000)]
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if self.0.profile.has_soundram {
            self.0.sound_ram[usize::from(address)] = value;
        } else if address >= 0xF000 {
            self.0.sound_ram[usize::from(address - 0xF000)] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        match self.0.profile.sound_ports {
            SoundPortKind::Rtype => match p {
                0x00..=0x01 => self.0.ym2151.read_port(p),
                0x02 => self.0.soundlatch.read_keep(),
                _ => 0xFF,
            },
            SoundPortKind::M72Sample => match p {
                0x00..=0x01 => self.0.ym2151.read_port(p),
                0x02 => self.0.soundlatch.read_keep(),
                0x84 => self.0.m72_audio.sample_r(&self.0.samples_rom),
                _ => 0xFF,
            },
            SoundPortKind::M72Mcu => match p {
                0x00..=0x01 => self.0.ym2151.read_port(p),
                0x02 => self.0.soundlatch.read_keep(),
                0x84 => self.0.soundlatch2.read_ack(),
                _ => 0xFF,
            },
            SoundPortKind::Rtype2 => match p {
                0x00..=0x01 => self.0.ym2151.read_port(p),
                0x80 => self.0.soundlatch.read_keep(),
                0x84 => self.0.m72_audio.sample_r(&self.0.samples_rom),
                _ => 0xFF,
            },
            SoundPortKind::Poundfor => match p {
                0x40..=0x41 => self.0.ym2151.read_port(p & 1),
                0x42 => self.0.soundlatch.read_keep(),
                _ => 0xFF,
            },
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        match self.0.profile.sound_ports {
            SoundPortKind::Rtype => match p {
                0x00..=0x01 => {
                    self.0.ym2151.write_port(p, value);
                    self.0.refresh_sound_irq();
                }
                0x06 => {
                    self.0.soundlatch.acknowledge();
                    self.0.refresh_sound_irq();
                }
                _ => {}
            },
            SoundPortKind::M72Sample => match p {
                0x00..=0x01 => {
                    self.0.ym2151.write_port(p, value);
                    self.0.refresh_sound_irq();
                }
                0x06 => {
                    self.0.soundlatch.acknowledge();
                    self.0.refresh_sound_irq();
                }
                0x82 => self.0.m72_audio.sample_w(value),
                _ => {}
            },
            SoundPortKind::M72Mcu => match p {
                0x00..=0x01 => {
                    self.0.ym2151.write_port(p, value);
                    self.0.refresh_sound_irq();
                }
                0x06 => {
                    self.0.soundlatch.acknowledge();
                    self.0.refresh_sound_irq();
                }
                0x82 => self.0.mculatch.write(value),
                _ => {}
            },
            SoundPortKind::Rtype2 => match p {
                0x00..=0x01 => {
                    self.0.ym2151.write_port(p, value);
                    self.0.refresh_sound_irq();
                }
                0x80..=0x81 => self.0.m72_audio.rtype2_sample_addr_w(p & 1, value),
                0x82 => self.0.m72_audio.sample_w(value),
                0x83 => {
                    self.0.soundlatch.acknowledge();
                    self.0.refresh_sound_irq();
                }
                _ => {}
            },
            SoundPortKind::Poundfor => match p {
                0x10..=0x13 => self.0.m72_audio.poundfor_sample_addr_w(p - 0x10, value),
                0x40..=0x41 => {
                    self.0.ym2151.write_port(p & 1, value);
                    self.0.refresh_sound_irq();
                }
                0x42 => {
                    self.0.soundlatch.acknowledge();
                    self.0.refresh_sound_irq();
                }
                _ => {}
            },
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.sound_irq.int_active()
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.sound_irq.vector()
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.0.sound_nmi_pending {
            self.0.sound_nmi_pending = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.sound_nmi_pending { at } else { u64::MAX }
    }
}

/// i8751 / i80C31 MCU bus adapter for M72.
struct M72McuBus<'a>(&'a mut M72State);

impl Mcs51Bus for M72McuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.mcu_rom.is_empty() {
            return 0x00;
        }
        let idx = usize::from(address) % self.0.mcu_rom.len();
        self.0.mcu_rom[idx]
    }

    fn read_external(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000 => {
                let sample = if self.0.samples_rom.is_empty() {
                    0
                } else {
                    let idx = (self.0.mcu_sample_addr as usize) % self.0.samples_rom.len();
                    self.0.samples_rom[idx]
                };
                self.0.mcu_sample_addr = self.0.mcu_sample_addr.wrapping_add(1);
                sample
            }
            0x0002 => self.0.mculatch.read_keep(),
            0xC000..=0xCFFF => self.0.dpram.right_read_u8(usize::from(address - 0xC000)),
            _ => 0xFF,
        }
    }

    fn write_external(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x0000 => {
                self.0.mcu_sample_addr =
                    (self.0.mcu_sample_addr & 0xFFE000) | (u32::from(value) << 5);
            }
            0x0001 => {
                self.0.mcu_sample_addr =
                    (self.0.mcu_sample_addr & 0x001FFF) | (u32::from(value) << 13);
            }
            0x0002 => self.0.mculatch.acknowledge(),
            0xC000..=0xCFFF => self.0.dpram.right_write_u8(usize::from(address - 0xC000), value),
            _ => {}
        }
    }

    fn read_port(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        if port == 3 {
            let mut v = latch;
            if self.0.dpram.intr {
                v &= !0x04;
            }
            if self.0.mculatch.pending {
                v &= !0x08;
            }
            v
        } else {
            latch
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        if port == 1 {
            self.0.m72_audio.dac_write(value);
        }
    }

    fn int0(&mut self, _at: u64) -> bool {
        self.0.dpram.intr
    }

    fn int1(&mut self, _at: u64) -> bool {
        self.0.mculatch.pending
    }
}

/// Complete Irem M72 / M81 / M82 / M84 / M85 arcade board driver.
pub struct M72Driver {
    desc: &'static RomSetDesc,
    main_cpu: V30,
    sound_cpu: Z80Cpu,
    mcu: Option<Mcs51Cpu>,
    state: M72State,

    /// Native RGBA8888 framebuffer (`384 * 256 * 4` bytes).
    fb: Vec<u8>,
    /// Per-pixel high-priority tile mask (`384 * 256` bytes).
    pri_buf: Vec<u8>,
    /// Native stereo audio mixer (`44,100 Hz`).
    mixer: AudioMixer,
    /// Per-frame YM2151 stereo scratch buffer (native 55,930 Hz).
    ym_buf: Vec<i16>,
    /// Per-frame DAC mono scratch buffer (sampled alongside YM2151).
    dac_buf: Vec<i16>,

    /// Fractional cycle/sample accumulators for deterministic stepping.
    main_cyc_frac: f64,
    sound_cyc_frac: f64,
    mcu_cyc_frac: f64,
    ym_sample_frac: f64,
    nmi_frac: f64,
    out_sample_frac: f64,
}

/// Instantiates an [`M72Driver`] for a loaded ROM set and configuration.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let profile = profile_for(rom_set.desc.shortname);

    let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
    if main_rom.len() < 0x100000 {
        main_rom.resize(0x100000, 0);
    }
    // Special post-load remap for `dbreed` M81 (`ROM_CONTINUE` + `ROM_RELOAD`).
    if rom_set.desc.shortname == "dbreed" {
        let full_256k = main_rom[0x00000..0x40000].to_vec();
        main_rom[0xC0000..0x100000].copy_from_slice(&full_256k);
        main_rom[0x60000..0x80000].copy_from_slice(&full_256k[0x20000..0x40000]);
        main_rom[0x20000..0x40000].fill(0);
    }

    let sound_rom = rom_set.region("soundcpu").map(<[u8]>::to_vec).unwrap_or_default();
    let mcu_rom = rom_set.region("mcu").map(<[u8]>::to_vec).unwrap_or_default();
    let samples_rom = rom_set.region("samples").map(<[u8]>::to_vec).unwrap_or_default();

    let mut tiles0_raw = rom_set.require_region("tiles0")?.to_vec();
    let mut tiles1_raw = rom_set.region("tiles1").map(<[u8]>::to_vec).unwrap_or_default();
    if matches!(rom_set.desc.shortname, "lohtb" | "loht_ms") {
        for b in &mut tiles0_raw {
            *b = !*b;
        }
        for b in &mut tiles1_raw {
            *b = !*b;
        }
    }
    let (tiles0, num_tiles0) = decode_8x8_planar4(&tiles0_raw);
    let (tiles1, num_tiles1) =
        if !tiles1_raw.is_empty() { decode_8x8_planar4(&tiles1_raw) } else { (Vec::new(), 0) };

    let sprites_raw = rom_set.require_region("sprites")?;
    let (sprites, num_sprites) = decode_16x16_planar4_split(sprites_raw);
    let (sprites2, num_sprites2) = if let Some(s2) = rom_set.region("sprites2") {
        decode_16x16_planar4_split(s2)
    } else {
        (Vec::new(), 0)
    };

    let vram1_size = if profile.variant == BoardVariant::M82 { 0x10000 } else { 0x4000 };
    let sound_ram_size = if profile.has_soundram { 0x10000 } else { 0x1000 };

    let has_mcu = matches!(profile.variant, BoardVariant::M72Mcu | BoardVariant::M72McuAirduel)
        && !mcu_rom.is_empty();
    let mcu = if has_mcu {
        let model = if profile.mcu_is_8031 { Mcs51Model::I8031 } else { Mcs51Model::I8751 };
        Some(Mcs51Cpu::new(model))
    } else {
        None
    };

    let main_model =
        if profile.variant == BoardVariant::M84V35 { V30Model::V35 } else { V30Model::V30 };

    let mut state = M72State {
        profile,
        main_rom,
        sound_rom,
        mcu_rom,
        samples_rom,
        tiles0,
        num_tiles0,
        tiles1,
        num_tiles1,
        sprites,
        num_sprites,
        sprites2,
        num_sprites2,
        work_ram: vec![0; 0x4000],
        lohtb_ram: vec![0; 0x800],
        sound_ram: vec![0; sound_ram_size],
        sprite_ram: [0; 0x400],
        sprite_buf: [0; 0x400],
        sprite_ram2: [0; 0x400],
        rowscroll_ram: [0; 0x400],
        vram0: vec![0; 0x4000],
        vram1: vec![0; vram1_size],
        pal_ram: [[0; 0x600]; 2],
        palette_rgba: [[0, 0, 0, 0xFF]; 512],
        prot_ram: vec![0; 0x1000],
        dpram: Mb8421Dpram::new(),
        pic: Pic8259::new(),
        sound_irq: RstNegBuffer::new(),
        soundlatch: SoundLatch8::new(),
        soundlatch2: SoundLatch8::new(),
        mculatch: SoundLatch8::new(),
        m72_audio: M72Audio::new(),
        ym2151: Ym2151::new(),
        trackball: [Upd4701::new(), Upd4701::new()],
        sound_in_reset: profile.has_soundram,
        sound_nmi_pending: false,
        mcu_sample_addr: 0,
        raster_irq_pos: -1,
        scrollx: [0; 2],
        scrolly: [0; 2],
        video_off: false,
        flip_screen: false,
        m82_rowscroll: false,
        m82_tmcontrol: 0,
        in0: 0xFFFF,
        in1: 0xFFFF,
        dsw: profile.default_dsw,
        config: *config,
    };
    state.reset();

    Ok(Box::new(M72Driver {
        desc: rom_set.desc,
        main_cpu: V30::with_model(main_model),
        sound_cpu: crate::z80::power_on(),
        mcu,
        state,
        fb: vec![0; SCREEN_W * SCREEN_H * 4],
        pri_buf: vec![0; SCREEN_W * SCREEN_H],
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        ym_buf: Vec::with_capacity(2048 * 2),
        dac_buf: Vec::with_capacity(2048),
        main_cyc_frac: 0.0,
        sound_cyc_frac: 0.0,
        mcu_cyc_frac: 0.0,
        ym_sample_frac: 0.0,
        nmi_frac: 0.0,
        out_sample_frac: 0.0,
    }))
}

impl M72Driver {
    /// Steps one sub-slice of the Z80, MCU, YM2151, and sample DAC.
    /// Runs one line: each CPU from its line start to its line end (`(from, to)` on its clock).
    fn step_slice(
        &mut self,
        main: (i64, i64),
        sound: (i64, i64),
        mcu: (i64, i64),
        ym_samples: u32,
        render_audio: bool,
    ) {
        // The CPUs run side by side on the board: with an MCU on the dual-port RAM, in 32 steps a
        // line so its handshakes keep up; otherwise one step a line.
        let span = (main.1 - main.0).max(1);
        let quantum = if self.mcu.is_some() { (span / 32).max(1) } else { span };
        let mut end = main.0;
        while end < main.1 {
            end = (end + quantum).min(main.1);
            let done = end - main.0;
            let at = |(from, to): (i64, i64)| (from + (to - from) * done / span).max(0) as u64;
            let m_target = end.max(0) as u64;
            let m_budget = m_target.saturating_sub(self.main_cpu.cycles());
            if m_budget > 0 {
                let mut bus = M72MainBus(&mut self.state);
                run_v30(&mut self.main_cpu, &mut bus, m_budget as u32);
            }

            if let Some(ref mut cpu) = self.mcu {
                let target = at(mcu);
                if target > cpu.cycles() {
                    let mut mbus = M72McuBus(&mut self.state);
                    cpu.run(&mut mbus, target);
                }
            }

            let s_target = at(sound);
            if self.state.sound_in_reset {
                self.sound_cpu.reset();
            } else if s_target > self.sound_cpu.cycles() {
                let mut sbus = M72SoundBus(&mut self.state);
                self.sound_cpu.run(&mut sbus, s_target);
            }
        }

        if ym_samples > 0 {
            if render_audio {
                for _ in 0..ym_samples {
                    let (l, r) = self.state.ym2151.step_sample();
                    self.ym_buf.push(l);
                    self.ym_buf.push(r);
                    self.dac_buf.push(self.state.m72_audio.dac_i16());
                }
            } else {
                self.state.ym2151.step_timers_only(ym_samples);
            }
            self.state.refresh_sound_irq();
        }
    }
}

impl ArcadeDriver for M72Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.state.profile.variant {
            BoardVariant::Rtype => "Irem M72: NEC V30 @ 8 MHz + Z80 @ 3.58 MHz + YM2151".into(),
            BoardVariant::M72Mcu | BoardVariant::M72McuAirduel => {
                "Irem M72: NEC V30 @ 8 MHz + Z80 + i8751 MCU + YM2151 + DAC".into()
            }
            BoardVariant::M81 => "Irem M81: NEC V30 @ 8 MHz + Z80 + YM2151 + DAC".into(),
            BoardVariant::M82 => {
                "Irem M82: NEC V30 @ 8 MHz + Z80 + YM2151 + DAC (Rowscroll)".into()
            }
            BoardVariant::M84 => "Irem M84: NEC V30 @ 8 MHz + Z80 + YM2151 + DAC".into(),
            BoardVariant::M84V35 => "Irem M84: NEC V35 @ 16 MHz + Z80 + YM2151 + DAC".into(),
            BoardVariant::M85 => "Irem M85: NEC V30 @ 8 MHz + Z80 + YM2151 + Trackball".into(),
            _ => "Irem M72: NEC V30 @ 8 MHz + Z80 + YM2151 + DAC".into(),
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.update_inputs(input);
        self.ym_buf.clear();
        self.dac_buf.clear();

        let speed_pct = u64::from(self.state.config.cpu_speed_percent.clamp(25, 400));
        let main_hz = match self.state.profile.variant {
            BoardVariant::M84V35 => V35_CLOCK_HZ,
            _ => V30_CLOCK_HZ,
        };
        // Frames start at VBLANK (line 256 of 284), each CPU on its own clock: 512x284 pixels at
        // 8 MHz (`m72.cpp` `set_raw`).
        let lines = VTOTAL as i64;
        let pixel_hz = (MASTER_CLOCK_HZ / 4.0) as u64;
        let frame_den = 512 * VTOTAL as u64;
        let (main_start, main_end) = crate::frame::bounds_rate(
            self.main_cpu.cycles(),
            (main_hz as u64) * speed_pct / 100,
            pixel_hz,
            frame_den,
        );
        let (sound_start, sound_end) = crate::frame::bounds_rate(
            self.sound_cpu.cycles(),
            SOUND_CLOCK_HZ as u64,
            pixel_hz,
            frame_den,
        );
        let (mcu_start, mcu_end) = match self.mcu.as_ref() {
            Some(mcu) => {
                crate::frame::bounds_rate(mcu.cycles(), 8_000_000, pixel_hz * 12, frame_den)
            }
            None => (0, 0),
        };
        let main_span = main_end as i64 - main_start;
        let sound_span = sound_end as i64 - sound_start;
        let mcu_span = mcu_end as i64 - mcu_start;
        let line_sec = 1.0 / (REFRESH_HZ * VTOTAL as f64);
        let ym_per_line = (SOUND_CLOCK_HZ / 64.0) * line_sec;
        let nmi_per_line = SAMPLE_NMI_HZ * line_sec;

        for l in 0..VTOTAL {
            let scanline = (256 + l) % VTOTAL;
            // The scanline timer first fires at line 0, so the lines before it raise nothing at
            // power on.
            let timed = main_start >= 0 || scanline < 256;
            // Render visible scanline BEFORE firing raster IRQ for this scanline (matches update_partial).
            if render_video && scanline < SCREEN_H {
                self.state.render_scanline(scanline, &mut self.fb, &mut self.pri_buf);
            }

            // Raster IRQ (IR2 / INTP2) and VBLANK IRQ (IR0 / INTP0 at scanline 256).
            let raster_hit = timed && scanline as i32 == self.state.raster_irq_pos;
            let vblank_hit = timed && scanline == 256;
            if self.state.profile.variant == BoardVariant::M84V35 {
                self.main_cpu.set_intp(2, raster_hit);
                self.main_cpu.set_intp(0, vblank_hit);
            } else {
                self.state.pic.set_ir(2, raster_hit);
                self.state.pic.set_ir(0, vblank_hit);
            }

            // Periodic 7812.5 Hz sample NMI / fake NMI.
            if self.state.profile.real_sample_nmi || self.state.profile.fake_sample_nmi {
                self.nmi_frac += nmi_per_line;
                while self.nmi_frac >= 1.0 {
                    self.nmi_frac -= 1.0;
                    if self.state.profile.fake_sample_nmi {
                        let s = self.state.m72_audio.sample_r(&self.state.samples_rom);
                        if s != 0 {
                            self.state.m72_audio.sample_w(s);
                        }
                    } else if !self.state.sound_in_reset {
                        self.sound_cpu.nmi();
                    }
                }
            }

            let next = l as i64 + 1;
            let line_start = |start: i64, span: i64| (start + span * (next - 1) / lines, span);
            let line = |start: i64, span: i64| {
                let (from, span) = line_start(start, span);
                (from, start + span * next / lines)
            };

            self.ym_sample_frac += ym_per_line;
            let ym_n = self.ym_sample_frac as u32;
            self.ym_sample_frac -= f64::from(ym_n);

            self.step_slice(
                line(main_start, main_span),
                line(sound_start, sound_span),
                line(mcu_start, mcu_span),
                ym_n,
                render_audio,
            );
        }

        if render_video {
            self.state.draw_sprites(&mut self.fb, &self.pri_buf);
        }

        self.out_sample_frac += f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ;
        let out_frames = self.out_sample_frac as usize;
        self.out_sample_frac -= out_frames as f64;

        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_sum(&self.ym_buf, route(0.33, YM2151));
            if self.state.profile.variant != BoardVariant::Rtype {
                self.mixer.mix_resampled_mono(&self.dac_buf, route(0.33, DAC));
            }
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.sound_cpu.reset();
        if let Some(ref mut mcu) = self.mcu {
            mcu.reset();
        }
        self.state.reset();
        self.fb.fill(0);
        self.pri_buf.fill(0);
        self.mixer.reset();
        self.main_cyc_frac = 0.0;
        self.sound_cyc_frac = 0.0;
        self.mcu_cyc_frac = 0.0;
        self.ym_sample_frac = 0.0;
        self.nmi_frac = 0.0;
        self.out_sample_frac = 0.0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.fb }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"IM72", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            if let Some(ref mut mcu) = self.mcu {
                mcu.state(io);
            }
            self.state.work_ram.state(io);
            self.state.lohtb_ram.state(io);
            self.state.sound_ram.state(io);
            self.state.sprite_ram.state(io);
            self.state.sprite_buf.state(io);
            self.state.sprite_ram2.state(io);
            self.state.rowscroll_ram.state(io);
            self.state.vram0.state(io);
            self.state.vram1.state(io);
            for bank in &mut self.state.pal_ram {
                bank.state(io);
            }
            if io.loading() {
                for bank in 0..2 {
                    for c in 0..256 {
                        let r = (self.state.pal_ram[bank][c] & 0x1F) as u8;
                        let g = (self.state.pal_ram[bank][c + 0x200] & 0x1F) as u8;
                        let b = (self.state.pal_ram[bank][c + 0x400] & 0x1F) as u8;
                        self.state.palette_rgba[(bank << 8) | c] =
                            [pal5bit(r), pal5bit(g), pal5bit(b), 0xFF];
                    }
                }
            }
            self.state.prot_ram.state(io);
            self.state.dpram.state(io);
            self.state.pic.state(io);
            self.state.sound_irq.state(io);
            self.state.soundlatch.state(io);
            self.state.soundlatch2.state(io);
            self.state.mculatch.state(io);
            self.state.m72_audio.state(io);
            self.state.ym2151.state(io);
            self.state.trackball[0].state(io);
            self.state.trackball[1].state(io);
            self.state.sound_in_reset.state(io);
            self.state.sound_nmi_pending.state(io);
            self.state.mcu_sample_addr.state(io);
            self.state.raster_irq_pos.state(io);
            self.state.scrollx.state(io);
            self.state.scrolly.state(io);
            self.state.video_off.state(io);
            self.state.flip_screen.state(io);
            self.state.m82_rowscroll.state(io);
            self.state.m82_tmcontrol.state(io);
            self.mixer.state(io);
            self.main_cyc_frac.state(io);
            self.sound_cyc_frac.state(io);
            self.mcu_cyc_frac.state(io);
            self.ym_sample_frac.state(io);
            self.nmi_frac.state(io);
            self.out_sample_frac.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.work_ram)
    }
}

/// Returns all static ROM set descriptors for the M72 driver family.
#[must_use]
pub fn rom_sets() -> &'static [&'static RomSetDesc] {
    m72_roms::ROM_SETS
}
