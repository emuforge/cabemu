//! Incredible Technologies 32-bit arcade hardware driver (`itech32`).
//!
//! Covers all 87 sets across the 1992-2002 hardware generations audited against
//! MAME `mame0289` `src/mame/itech/itech32.cpp`, `itech32.h`, and `itech32_v.cpp`
//! (BSD-3-Clause):
//!
//! - **Rev 1 (`timekill_map`)**: MC68000 @ 12 MHz, 512x512 dual-plane VRAM,
//!   8192-entry `GRBx_888` palette, MOS 6522 VIA + MC6809E @ 2 MHz + Ensoniq
//!   ES5506 OTTO @ 16 MHz (`timekill*`).
//! - **Rev 1.5 (`bloodstm_map`)**: MC68000 @ 12 MHz, 512x1024 single-plane VRAM,
//!   32768-entry `xBGR_888` little-endian palette, VIA + MC6809E + ES5506
//!   (`hardyard*`, `bloodstm*`, `pairs*`, `hotmemry*`, `pairsred`, `wcbowl10..15`).
//! - **Rev 2 (`itech020_map` / `shoottv_map` / `pubball_map` / `drivedge`)**:
//!   MC68EC020 @ 16.667 MHz (25 MHz on `drivedge`), 512x1024 1- or 2-plane VRAM,
//!   32768-entry `xRGB_888` palette, periodic 240 Hz FIRQ + dual soundlatch
//!   MC6809E @ 2 MHz + ES5506, ST M48T02 2 KiB timekeeper NVRAM on tournament
//!   boards (`sftm*`, `shufshot*`, `wcbowl` rev2, `gt3d*`, `gt97*`, `gt98*`,
//!   `gt99*`, `gt2k*`, `gtclassc*`, `shoottv`, `pubball`, `drivedge`).
//!
//! Trackball titles (`gt*`, `shufshot*`, `wcbowl*`, `pubball`) accept both
//! host pointer motion (`input.pointer.dx`/`dy`) and gamepad stick/d-pad input.
//! Light-gun title `shoottv` accepts normalized pointer coordinates (`x`/`y`)
//! plus gamepad cursor steering.

use cab_board::frame;
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_es5505::{Es5505, SampleEndian};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_m68000::{Bus as M68000Bus, Cpu as M68000Cpu};
use forge_m68020::{Bus as M68020Bus, Cpu as M68020Cpu, Model};
use forge_state::{StateIo, Stateful};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

use super::itech32_manifests::ROM_SETS;
use super::shared::{
    M48t02, Via6522, read_be16, read_be32, read_u8_from_u16, read_u8_from_u32, read_u16_from_u16,
    read_u16_from_u32, read_u32_from_u32, write_be16, write_be32, write_u8_to_u16, write_u8_to_u32,
    write_u16_to_u16, write_u16_to_u32, write_u32_to_u32,
};

// ---------------------------------------------------------------------------
// Hardware constants
// ---------------------------------------------------------------------------

const VIDEO_CLOCK_HZ: f64 = 8_000_000.0;
const TOTAL_HTOTAL: usize = 508;
const TOTAL_VTOTAL: usize = 262;
const VISIBLE_W: usize = 384;
const VISIBLE_H: usize = 240;
const REFRESH_HZ: f64 = VIDEO_CLOCK_HZ / (TOTAL_HTOTAL as f64 * TOTAL_VTOTAL as f64);

const M68000_HZ: u64 = 12_000_000;
const M68020_HZ: u64 = 16_666_667;
const DRIVEDGE_HZ: u64 = 25_000_000;
const M6809_HZ: u64 = 2_000_000;
const ES5506_HZ: u64 = 16_000_000;
const ES5506_SAMPLE_HZ: u64 = ES5506_HZ / (16 * 32); // 31,250 Hz
const FRAME_HZ_NUM: u64 = 8_000_000;
const FRAME_HZ_DEN: u64 = (TOTAL_HTOTAL * TOTAL_VTOTAL) as u64;
const AUDIO_FRAMES_PER_VIDEO_FRAME: usize =
    ((DEFAULT_SAMPLE_RATE as u64) * FRAME_HZ_DEN / FRAME_HZ_NUM) as usize;

// Video register word indices (MAME itech32_v.cpp)
const VIDEO_INTSTATE: usize = 0;
const VIDEO_INTACK: usize = 1;
const VIDEO_TRANSFER: usize = 0x04 / 2;
const VIDEO_TRANSFER_FLAGS: usize = 0x06 / 2;
const VIDEO_COMMAND: usize = 0x08 / 2;
const VIDEO_INTENABLE: usize = 0x0a / 2;
const VIDEO_TRANSFER_HEIGHT: usize = 0x0c / 2;
const VIDEO_TRANSFER_WIDTH: usize = 0x0e / 2;
const VIDEO_TRANSFER_ADDRLO: usize = 0x10 / 2;
const VIDEO_TRANSFER_X: usize = 0x12 / 2;
const VIDEO_TRANSFER_Y: usize = 0x14 / 2;
const VIDEO_SRC_YSTEP: usize = 0x16 / 2;
const VIDEO_SRC_XSTEP: usize = 0x18 / 2;
const VIDEO_DST_XSCALE: usize = 0x1a / 2;
const VIDEO_DST_YSCALE: usize = 0x1c / 2;
const VIDEO_LEFTCLIP: usize = 0x1e / 2;
const VIDEO_RIGHTCLIP: usize = 0x20 / 2;
const VIDEO_TOPCLIP: usize = 0x22 / 2;
const VIDEO_BOTTOMCLIP: usize = 0x24 / 2;
const VIDEO_INTSCANLINE: usize = 0x26 / 2;
const VIDEO_TRANSFER_ADDRHI: usize = 0x28 / 2;
const VIDEO_UNKNOWN1: usize = 0x2a / 2;
const VIDEO_DISPLAY_YORIGIN1: usize = 0x2c / 2;
const VIDEO_DISPLAY_YSCROLL2: usize = 0x2e / 2;
const VIDEO_DISPLAY_YORIGIN2: usize = 0x32 / 2;
const VIDEO_DISPLAY_YSCROLL1: usize = 0x34 / 2;
const VIDEO_DISPLAY_XSCROLL1: usize = 0x36 / 2;
const VIDEO_DISPLAY_XSCROLL2: usize = 0x38 / 2;
const VIDEO_COLOR: usize = 0x3a / 2;
const VIDEO_DISPLAY_FLAGS: usize = 0x3c / 2;

const VIDEOINT_SCANLINE: u16 = 0x0004;
const VIDEOINT_BLITTER: u16 = 0x0040;

const XFERFLAG_TRANSPARENT: u16 = 0x0001;
const XFERFLAG_XFLIP: u16 = 0x0002;
const XFERFLAG_YFLIP: u16 = 0x0004;
const XFERFLAG_DSTXSCALE: u16 = 0x0008;
const XFERFLAG_DYDXSIGN: u16 = 0x0010;
const XFERFLAG_DXDYSIGN: u16 = 0x0020;
const XFERFLAG_CLIP: u16 = 0x0080;
const XFERFLAG_WIDTHPIX: u16 = 0x0100;

const VRAM_WIDTH: usize = 512;

/// Main memory map generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoardMap {
    /// Rev 1 68000 (`timekill*`): 512-line VRAM, 2 planes, `GRBx_888` palette.
    Timekill,
    /// Rev 1.5 68000 (`hardyard*`, `bloodstm*`, `pairs*`, `wcbowl10..15`): 1024-line VRAM, 1 plane, `xBGR_888` LE palette.
    Bloodstm,
    /// Rev 2 68EC020 (`sftm*`, `shufshot*`, `wcbowl` rev2, `gt*`): 1024-line VRAM, 1 or 2 planes, `xRGB_888` palette.
    Itech020,
    /// `shoottv` prototype 68EC020 map (2 planes, lightgun).
    Shoottv,
    /// `pubball` prototype 68EC020 map (2 planes, trackball).
    Pubball,
    /// `drivedge` 68EC020 @ 25 MHz map (1 plane, steering/pedals).
    Drivedge,
}

/// Security / protection response variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProtMode {
    None,
    /// Rev 1.5 `wcbowl10..15` (`wcbowl_prot_result_r` at `0x680080`).
    Wcbowl68k,
    /// Rev 2 `itech020_prot_result_r` reading RAM byte at `prot_addr`.
    Itech020(usize),
    /// `gt2kp100` extra `0x680000` protection (`gt2kp_prot_result_r` returns `0x01` in byte 2).
    Gt2kp(usize),
    /// `gtclasscp` extra `0x680000` protection (`gtclass_prot_result_r` returns `0x80` in byte 2).
    Gtclasscp(usize),
}

/// Trackball / analog hardware readback routing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TrackballMode {
    None,
    /// `wcbowl10..15`: 8-bit counter at `0x680000` (and `0x680040` for `wcbowl13j`).
    Wcbowl68k {
        dual: bool,
    },
    /// `gt3ds192`, `gt3dv14..18`: 8-bit X/Y at `0x200000..=0x200003`.
    Gt3d8Bit,
    /// `gt3dl19`, `gt3dl191`, `gt3dl192`: combined 4-bit P1/P2 at `0x200000..=0x200003`.
    Gt3dlCombined,
    /// `gt97s121`, `gt98s100`, `gt99s100`, `gt2ks100`, `gtclasscs`: 4-bit at `0x200200..=0x200203`.
    SVer200200,
    /// Standard AAMA / Shuffle / Bowling / Pubball: 4-bit P1 at `0x180800`, P2 at `0x181000`.
    AamaDual,
    /// `shoottv`: lightgun X/Y coordinates at `0x200000..=0x20000F`.
    Lightgun,
}

/// Per-set hardware configuration derived from `RomSetDesc::shortname`.
#[derive(Clone, Copy, Debug)]
struct ItechProfile {
    map: BoardMap,
    planes: u8,
    vram_height: usize,
    prot: ProtMode,
    trackball: TrackballMode,
    install_color_w: bool,
    has_timekeeper: bool,
}

impl ItechProfile {
    fn from_shortname(name: &str) -> Self {
        if name.starts_with("timekill") {
            return Self {
                map: BoardMap::Timekill,
                planes: 2,
                vram_height: 512,
                prot: ProtMode::None,
                trackball: TrackballMode::None,
                install_color_w: false,
                has_timekeeper: false,
            };
        }
        if name.starts_with("hardyard")
            || name.starts_with("bloodstm")
            || name.starts_with("pairs")
            || name.starts_with("hotmemry")
        {
            return Self {
                map: BoardMap::Bloodstm,
                planes: 1,
                vram_height: 1024,
                prot: ProtMode::None,
                trackball: TrackballMode::None,
                install_color_w: false,
                has_timekeeper: false,
            };
        }
        if name == "drivedge" {
            return Self {
                map: BoardMap::Drivedge,
                planes: 1,
                vram_height: 1024,
                prot: ProtMode::None,
                trackball: TrackballMode::None,
                install_color_w: false,
                has_timekeeper: false,
            };
        }
        if name == "shoottv" {
            return Self {
                map: BoardMap::Shoottv,
                planes: 2,
                vram_height: 1024,
                prot: ProtMode::None,
                trackball: TrackballMode::Lightgun,
                install_color_w: false,
                has_timekeeper: false,
            };
        }
        if name == "pubball" {
            return Self {
                map: BoardMap::Pubball,
                planes: 2,
                vram_height: 1024,
                prot: ProtMode::None,
                trackball: TrackballMode::AamaDual,
                install_color_w: true,
                has_timekeeper: false,
            };
        }
        // Rev 1.5 World Class Bowling (v1.0..v1.5)
        if matches!(
            name,
            "wcbowl15"
                | "wcbowl14"
                | "wcbowl13"
                | "wcbowl13j"
                | "wcbowl12"
                | "wcbowl11"
                | "wcbowl10"
        ) {
            return Self {
                map: BoardMap::Bloodstm,
                planes: 1,
                vram_height: 1024,
                prot: ProtMode::Wcbowl68k,
                trackball: TrackballMode::Wcbowl68k { dual: name == "wcbowl13j" },
                install_color_w: false,
                has_timekeeper: false,
            };
        }
        // Rev 2 Street Fighter: The Movie
        if name.starts_with("sftm") {
            let prot_addr = if matches!(name, "sftm111" | "sftm110") { 0x7a66 } else { 0x7a6a };
            return Self {
                map: BoardMap::Itech020,
                planes: 1,
                vram_height: 1024,
                prot: ProtMode::Itech020(prot_addr),
                trackball: TrackballMode::None,
                install_color_w: true,
                has_timekeeper: false,
            };
        }
        // Rev 2 Shuffleshot / WCBowl rev2 / WCBowl Deluxe / WCBowl Tournament
        if name.starts_with("shufshot") || name.starts_with("wcbowl") {
            let is_tourny = matches!(name, "wcbowl140" | "wcbowl130");
            let prot_addr = if matches!(name, "wcbowl" | "wcbowl165" | "wcbowl161" | "wcbowl16") {
                0x1116
            } else {
                0x111a
            };
            return Self {
                map: BoardMap::Itech020,
                planes: 1,
                vram_height: 1024,
                prot: ProtMode::Itech020(prot_addr),
                trackball: TrackballMode::AamaDual,
                install_color_w: true,
                has_timekeeper: is_tourny,
            };
        }
        // Golden Tee series (2 planes, 1024 height, prot_addr 0x112f)
        let is_tourny = matches!(
            name,
            "gt3dt231"
                | "gt3dt230"
                | "gt3dt211"
                | "gt97t243"
                | "gt97t240"
                | "gt98t303"
                | "gt98t302"
                | "gtdiamond"
                | "gt99t400"
                | "gtroyal"
                | "gt2kt500"
                | "gtsupreme"
        );
        let trackball = if matches!(
            name,
            "gt3ds192" | "gt3dv18" | "gt3dv17" | "gt3dv16" | "gt3dv15" | "gt3dv14"
        ) {
            TrackballMode::Gt3d8Bit
        } else if matches!(name, "gt3dl192" | "gt3dl191" | "gt3dl19") {
            TrackballMode::Gt3dlCombined
        } else if matches!(name, "gt97s121" | "gt98s100" | "gt99s100" | "gt2ks100" | "gtclasscs") {
            TrackballMode::SVer200200
        } else {
            TrackballMode::AamaDual
        };
        let prot = if name == "gt2kp100" {
            ProtMode::Gt2kp(0x112f)
        } else if name == "gtclasscp" {
            ProtMode::Gtclasscp(0x112f)
        } else {
            ProtMode::Itech020(0x112f)
        };
        Self {
            map: BoardMap::Itech020,
            planes: 2,
            vram_height: 1024,
            prot,
            trackball,
            install_color_w: false,
            has_timekeeper: is_tourny,
        }
    }

    const fn is_68000(self) -> bool {
        matches!(self.map, BoardMap::Timekill | BoardMap::Bloodstm)
    }

    const fn main_clock_hz(self) -> u64 {
        match self.map {
            BoardMap::Timekill | BoardMap::Bloodstm => M68000_HZ,
            BoardMap::Drivedge => DRIVEDGE_HZ,
            BoardMap::Itech020 | BoardMap::Shoottv | BoardMap::Pubball => M68020_HZ,
        }
    }
}

/// Main CPU wrapper selecting MC68000 (Rev 1/1.5) or MC68EC020 (Rev 2).
enum MainCpu {
    M68000(M68000Cpu),
    M68020(M68020Cpu),
}

impl MainCpu {
    fn new(is_68000: bool) -> Self {
        if is_68000 {
            Self::M68000(M68000Cpu::new())
        } else {
            Self::M68020(M68020Cpu::new(Model::Mc68ec020))
        }
    }

    fn cycles(&self) -> u64 {
        match self {
            Self::M68000(c) => c.cycles(),
            Self::M68020(c) => c.cycles(),
        }
    }

    fn invalidate_irq_cache(&mut self) {
        match self {
            Self::M68000(c) => c.invalidate_irq_cache(),
            Self::M68020(c) => c.invalidate_irq_cache(),
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        match self {
            Self::M68000(c) => c.state(io),
            Self::M68020(c) => c.state(io),
        }
    }
}

/// Shared hardware state accessed by both main CPU and MC6809E sound CPU.
struct Itech32Board {
    profile: ItechProfile,

    // ROM regions
    main_rom: Vec<u8>,
    grom: Vec<u8>,
    sound_rom_banked: Vec<u8>,
    sound_rom_fixed: [u8; 0x8000],
    ensoniq_roms: [Vec<u8>; 4],

    // RAM / NVRAM
    /// Main RAM (Rev 1: 64 KiB `0x040000..=0x04FFFF`; Rev 2: 32 KiB `0x000000..=0x007FFF`).
    main_ram: Vec<u8>,
    /// Battery-backed NVRAM (Rev 1.5 `bloodstm`: 64 KiB at `0x000000..=0x00FFFF`;
    /// Rev 2 `itech020`: 128 KiB at `0x600000..=0x61FFFF`).
    nvram: Vec<u8>,
    /// 6809 sound RAM (`0x2000..=0x3FFF`, 8 KiB).
    sound_ram: [u8; 0x2000],

    // Video hardware
    /// Raw palette RAM (up to 32768 x 32-bit entries = 128 KiB).
    palette_ram: Vec<u32>,
    /// Pre-decoded RGBA8888 palette cache (32768 entries).
    palette_rgba: Vec<[u8; 4]>,
    /// Video registers (0x40 bytes = 32 words).
    video_regs: [u16; 0x20],
    /// VRAM pixel storage: `planes * VRAM_WIDTH * vram_height` entries of `u16` (`color_latch | pixel`).
    vram: Vec<u16>,
    /// Current GROM byte offset for CPU-driven transfers (`VIDEO_TRANSFER` command 3).
    xfer_addr: u32,
    xfer_x: i32,
    xfer_y: i32,
    xfer_w: i32,
    xfer_h: i32,
    xfer_active: bool,
    /// Latched color upper bits for plane 0 and plane 1 (`color_w<0>` / `color_w<1>`).
    color_latch: [u16; 2],
    /// Blitter / scanline / VBlank interrupt lines.
    int1_pending: bool,
    video_int_state: u16,
    current_scanline: u16,

    // Sound subsystem
    sound_latch: [u8; 2],
    sound_irq: bool,
    sound_firq: bool,
    sound_bank: u8,
    via: Via6522,
    es5506: Es5505,
    firq_accum: u64,

    // Tournament timekeeper & misc
    timekeeper: M48t02,
    special_result: u8,
    input: FrameInput,
    config: DriverConfig,
    /// Trackball cumulative 16-bit signed position counters `(p1_x, p1_y, p2_x, p2_y)`.
    tb_pos: [i16; 4],
    /// Trackball last-read snapshots for 4-bit/8-bit delta readback.
    tb_last: [i16; 4],
    /// Fractional pointer delta accumulators for smooth trackball response.
    tb_frac: [f32; 4],
    /// Lightgun normalized coordinates `(x, y)` in `0..=255` for `shoottv`.
    gun_xy: [u8; 2],
    /// `shoottv` lightgun scanline latch.
    gun_latch: u16,
    /// Output RGBA framebuffer (`384 * 240 * 4`).
    fb: Vec<u8>,
}

impl Itech32Board {
    fn new(desc: &'static RomSetDesc, roms: &LoadedRomSet, config: DriverConfig) -> Self {
        let profile = ItechProfile::from_shortname(desc.shortname);
        let main_rom = roms.region("maindata").map(|r| r.to_vec()).unwrap_or_default();
        let grom = roms.region("grom").map(|r| r.to_vec()).unwrap_or_default();

        // Remap contiguous `soundcpu` file into banked (`0x4000..=0x7FFF`) and fixed (`0x8000..=0xFFFF`).
        // MAME does: ROM_LOAD(0x10000, len - 0x8000) + ROM_CONTINUE(0x08000, 0x08000).
        let raw_snd = roms.region("soundcpu").map(|r| r.to_vec()).unwrap_or_default();
        let mut sound_rom_fixed = [0xFFu8; 0x8000];
        let sound_rom_banked = if raw_snd.len() >= 0x8000 {
            let split = raw_snd.len() - 0x8000;
            sound_rom_fixed.copy_from_slice(&raw_snd[split..]);
            raw_snd[..split].to_vec()
        } else {
            sound_rom_fixed[..raw_snd.len()].copy_from_slice(&raw_snd);
            Vec::new()
        };

        let ensoniq_roms = [
            roms.region("ensoniq.0").map(|r| r.to_vec()).unwrap_or_default(),
            roms.region("ensoniq.1").map(|r| r.to_vec()).unwrap_or_default(),
            roms.region("ensoniq.2").map(|r| r.to_vec()).unwrap_or_default(),
            roms.region("ensoniq.3").map(|r| r.to_vec()).unwrap_or_default(),
        ];

        let main_ram_len = match profile.map {
            BoardMap::Timekill => 0x10000,
            BoardMap::Bloodstm => 0x10000,
            BoardMap::Itech020 | BoardMap::Shoottv | BoardMap::Pubball | BoardMap::Drivedge => {
                0x8000
            }
        };
        let nvram_len = match profile.map {
            BoardMap::Timekill => 0x8000,
            BoardMap::Bloodstm => 0x10000,
            BoardMap::Itech020 | BoardMap::Shoottv | BoardMap::Pubball | BoardMap::Drivedge => {
                0x20000
            }
        };
        let vram_entries = usize::from(profile.planes) * VRAM_WIDTH * profile.vram_height;

        let mut es5506 = Es5505::new_es5506();
        es5506.set_sample_endian(SampleEndian::Big);

        let mut board = Self {
            profile,
            main_rom,
            grom,
            sound_rom_banked,
            sound_rom_fixed,
            ensoniq_roms,
            main_ram: vec![0u8; main_ram_len],
            nvram: vec![0u8; nvram_len],
            sound_ram: [0u8; 0x2000],
            palette_ram: vec![0u32; 32768],
            palette_rgba: vec![[0, 0, 0, 0xFF]; 32768],
            video_regs: [0u16; 0x20],
            vram: vec![0x00FFu16; vram_entries],
            xfer_addr: 0,
            xfer_x: 0,
            xfer_y: 0,
            xfer_w: 0,
            xfer_h: 0,
            xfer_active: false,
            color_latch: [0; 2],
            int1_pending: false,
            video_int_state: 0,
            current_scanline: 0,
            sound_latch: [0; 2],
            sound_irq: false,
            sound_firq: false,
            sound_bank: 0,
            via: Via6522::new(),
            es5506,
            firq_accum: 0,
            timekeeper: M48t02::new(),
            special_result: 0,
            input: FrameInput::default(),
            config,
            tb_pos: [0; 4],
            tb_last: [0; 4],
            tb_frac: [0.0; 4],
            gun_xy: [128, 128],
            gun_latch: 0,
            fb: vec![0u8; VISIBLE_W * VISIBLE_H * 4],
        };
        board.copy_boot_vectors();
        board
    }

    /// MAME `init_program_rom`: copies the initial 68k/68020 vector table (`0x80` bytes)
    /// from `maindata` ROM into base RAM/NVRAM (`0x000000..=0x00007F`).
    fn copy_boot_vectors(&mut self) {
        let len = self.main_rom.len().min(0x80);
        if len == 0 {
            return;
        }
        match self.profile.map {
            BoardMap::Timekill => {
                // On timekill_map, 0x000000..=0x03FFFF is ROM directly (no RAM at 0).
            }
            BoardMap::Bloodstm => {
                self.nvram[..len].copy_from_slice(&self.main_rom[..len]);
            }
            BoardMap::Itech020 | BoardMap::Shoottv | BoardMap::Pubball | BoardMap::Drivedge => {
                self.main_ram[..len].copy_from_slice(&self.main_rom[..len]);
            }
        }
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.sound_ram.fill(0);
        self.video_regs.fill(0);
        self.vram.fill(0x00FF);
        self.xfer_active = false;
        self.color_latch = [0; 2];
        self.int1_pending = false;
        self.video_int_state = 0;
        self.current_scanline = 0;
        self.sound_latch = [0; 2];
        self.sound_irq = false;
        self.sound_firq = false;
        self.sound_bank = 0;
        self.via.reset();
        self.es5506.reset();
        self.firq_accum = 0;
        self.special_result = 0;
        self.tb_pos = [0; 4];
        self.tb_last = [0; 4];
        self.tb_frac = [0.0; 4];
        self.copy_boot_vectors();
    }

    /// Computes effective 68000 / 68EC020 IPL level from VBlank INT1 and video IRQ.
    #[inline]
    fn effective_ipl(&self) -> u8 {
        let video_irq = (self.video_int_state & self.video_regs[VIDEO_INTENABLE]) != 0;
        if video_irq {
            if self.profile.is_68000() { 2 } else { 4 }
        } else if self.int1_pending {
            1
        } else {
            0
        }
    }

    /// Updates trackball / lightgun accumulators once per frame from pointer + gamepad input.
    fn update_analog_inputs(&mut self) {
        let sens = (f32::from(self.config.analog_sensitivity_pct.max(25)) / 100.0).clamp(0.25, 3.0);

        // P1 trackball: combine mouse/pointer delta + P1 left stick + P1 d-pad
        let p1 = self.input.pads[0];
        let p1_ax = f32::from(self.input.axes[0][0]) / 32767.0;
        let p1_ay = -f32::from(self.input.axes[0][1]) / 32767.0;
        let p1_dx = self.input.pointer.dx * 1.5 * sens
            + p1_ax * 14.0 * sens
            + (if p1.has(ArcadePad::RIGHT) { 8.0 * sens } else { 0.0 })
            - (if p1.has(ArcadePad::LEFT) { 8.0 * sens } else { 0.0 });
        let p1_dy = self.input.pointer.dy * 1.5 * sens
            + p1_ay * 14.0 * sens
            + (if p1.has(ArcadePad::DOWN) { 8.0 * sens } else { 0.0 })
            - (if p1.has(ArcadePad::UP) { 8.0 * sens } else { 0.0 });

        // P2 trackball: P2 left stick + P2 d-pad
        let p2 = self.input.pads[1];
        let p2_ax = f32::from(self.input.axes[1][0]) / 32767.0;
        let p2_ay = -f32::from(self.input.axes[1][1]) / 32767.0;
        let p2_dx = p2_ax * 14.0 * sens + (if p2.has(ArcadePad::RIGHT) { 8.0 * sens } else { 0.0 })
            - (if p2.has(ArcadePad::LEFT) { 8.0 * sens } else { 0.0 });
        let p2_dy = p2_ay * 14.0 * sens + (if p2.has(ArcadePad::DOWN) { 8.0 * sens } else { 0.0 })
            - (if p2.has(ArcadePad::UP) { 8.0 * sens } else { 0.0 });

        let deltas = [p1_dx, p1_dy, p2_dx, p2_dy];
        for i in 0..4 {
            let v = self.tb_frac[i] + deltas[i];
            let step = v.trunc() as i16;
            self.tb_frac[i] = v - f32::from(step);
            self.tb_pos[i] = self.tb_pos[i].wrapping_add(step);
        }

        // Lightgun update for `shoottv`
        if self.input.pointer.on_screen {
            self.gun_xy[0] = (self.input.pointer.x.clamp(0.0, 1.0) * 255.0) as u8;
            self.gun_xy[1] = (self.input.pointer.y.clamp(0.0, 1.0) * 255.0) as u8;
        } else {
            let gx = i32::from(self.gun_xy[0]) + (p1_dx * 0.5) as i32;
            let gy = i32::from(self.gun_xy[1]) + (p1_dy * 0.5) as i32;
            self.gun_xy[0] = gx.clamp(0, 255) as u8;
            self.gun_xy[1] = gy.clamp(0, 255) as u8;
        }
    }

    // -----------------------------------------------------------------------
    // Palette decoding (3 hardware formats)
    // -----------------------------------------------------------------------

    fn update_palette_entry(&mut self, index: usize) {
        if index >= self.palette_rgba.len() {
            return;
        }
        let raw = self.palette_ram[index];
        let rgba = match self.profile.map {
            BoardMap::Timekill => {
                // GRBx_888: byte 0 = G, byte 1 = R, byte 2 = B (big-endian 32-bit word)
                let g = ((raw >> 24) & 0xFF) as u8;
                let r = ((raw >> 16) & 0xFF) as u8;
                let b = ((raw >> 8) & 0xFF) as u8;
                [r, g, b, 0xFF]
            }
            BoardMap::Bloodstm => {
                // xBGR_888 written in little-endian halfwords (bloodstm_paletteram_w)
                let b = ((raw >> 16) & 0xFF) as u8;
                let g = ((raw >> 8) & 0xFF) as u8;
                let r = (raw & 0xFF) as u8;
                [r, g, b, 0xFF]
            }
            BoardMap::Itech020 | BoardMap::Shoottv | BoardMap::Pubball | BoardMap::Drivedge => {
                // xRGB_888 big-endian 32-bit word
                let r = ((raw >> 16) & 0xFF) as u8;
                let g = ((raw >> 8) & 0xFF) as u8;
                let b = (raw & 0xFF) as u8;
                [r, g, b, 0xFF]
            }
        };
        self.palette_rgba[index] = rgba;
    }

    // -----------------------------------------------------------------------
    // Input port helpers (active low)
    // -----------------------------------------------------------------------

    fn read_p1_byte(&self) -> u8 {
        let p = self.input.pads[0];
        let mut v = 0xFFu8;
        if p.has(ArcadePad::UP) {
            v &= !0x01;
        }
        if p.has(ArcadePad::DOWN) {
            v &= !0x02;
        }
        if p.has(ArcadePad::LEFT) {
            v &= !0x04;
        }
        if p.has(ArcadePad::RIGHT) {
            v &= !0x08;
        }
        if p.has(ArcadePad::BTN1) || self.input.pointer.left {
            v &= !0x10;
        }
        if p.has(ArcadePad::BTN2) || self.input.pointer.right {
            v &= !0x20;
        }
        if p.has(ArcadePad::BTN3) {
            v &= !0x40;
        }
        if p.has(ArcadePad::BTN4) {
            v &= !0x80;
        }
        v
    }

    fn read_p2_byte(&self) -> u8 {
        let p = self.input.pads[1];
        let mut v = 0xFFu8;
        if p.has(ArcadePad::UP) {
            v &= !0x01;
        }
        if p.has(ArcadePad::DOWN) {
            v &= !0x02;
        }
        if p.has(ArcadePad::LEFT) {
            v &= !0x04;
        }
        if p.has(ArcadePad::RIGHT) {
            v &= !0x08;
        }
        if p.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if p.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        if p.has(ArcadePad::BTN3) {
            v &= !0x40;
        }
        if p.has(ArcadePad::BTN4) {
            v &= !0x80;
        }
        v
    }

    fn read_extra_buttons(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::BTN5) {
            v &= !0x01;
        }
        if p1.has(ArcadePad::BTN6) {
            v &= !0x02;
        }
        if p2.has(ArcadePad::BTN5) {
            v &= !0x04;
        }
        if p2.has(ArcadePad::BTN6) {
            v &= !0x08;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x10;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x20;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x40;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x80;
        }
        v
    }

    fn read_system_byte(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x04;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x08;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x10;
        }
        if p1.has(ArcadePad::TEST) || self.input.service_active {
            v &= !0x20;
        }
        v
    }

    fn read_trackball_4bit(&mut self, player: usize) -> u32 {
        let idx_x = player * 2;
        let idx_y = idx_x + 1;
        let dx = self.tb_pos[idx_x].wrapping_sub(self.tb_last[idx_x]).clamp(-7, 7);
        let dy = self.tb_pos[idx_y].wrapping_sub(self.tb_last[idx_y]).clamp(-7, 7);
        self.tb_last[idx_x] = self.tb_last[idx_x].wrapping_add(dx);
        self.tb_last[idx_y] = self.tb_last[idx_y].wrapping_add(dy);
        let x4 = (dx as u8) & 0x0F;
        let y4 = (dy as u8) & 0x0F;
        let byte = (y4 << 4) | x4;
        u32::from(byte)
    }

    fn read_trackball_8bit(&mut self) -> u16 {
        let dx = self.tb_pos[0].wrapping_sub(self.tb_last[0]).clamp(-127, 127);
        let dy = self.tb_pos[1].wrapping_sub(self.tb_last[1]).clamp(-127, 127);
        self.tb_last[0] = self.tb_last[0].wrapping_add(dx);
        self.tb_last[1] = self.tb_last[1].wrapping_add(dy);
        ((dy as u16 & 0xFF) << 8) | (dx as u16 & 0xFF)
    }

    fn read_trackball_wcbowl(&mut self, axis: usize) -> u8 {
        let d = self.tb_pos[axis].wrapping_sub(self.tb_last[axis]).clamp(-127, 127);
        self.tb_last[axis] = self.tb_last[axis].wrapping_add(d);
        (d as u8) ^ 0x80
    }

    // -----------------------------------------------------------------------
    // Protection handlers (audited against MAME itech32.cpp)
    // -----------------------------------------------------------------------

    fn read_itech020_prot(&self, addr: usize) -> u8 {
        if addr < self.main_ram.len() { self.main_ram[addr] } else { 0 }
    }

    // -----------------------------------------------------------------------
    // Video register & IT42 blitter (audited against MAME itech32_v.cpp)
    // -----------------------------------------------------------------------

    fn read_video_reg(&mut self, reg: usize) -> u16 {
        match reg {
            VIDEO_INTSTATE => self.video_int_state,
            VIDEO_TRANSFER => {
                // Return next byte from GROM if in CPU read mode.
                let b = self.grom.get(self.xfer_addr as usize).copied().unwrap_or(0);
                self.xfer_addr = self.xfer_addr.wrapping_add(1);
                u16::from(b)
            }
            _ if reg < self.video_regs.len() => self.video_regs[reg],
            _ => 0,
        }
    }

    fn write_video_reg(&mut self, reg: usize, val: u16) {
        if reg >= self.video_regs.len() {
            return;
        }
        self.video_regs[reg] = val;
        match reg {
            VIDEO_INTACK => {
                self.video_int_state &= !val;
            }
            VIDEO_TRANSFER => {
                if self.xfer_active {
                    self.write_cpu_transfer_byte((val & 0xFF) as u8);
                }
            }
            VIDEO_COMMAND => {
                self.execute_blitter_command(val);
            }
            VIDEO_COLOR if !self.profile.install_color_w => {
                let plane = usize::from((self.video_regs[VIDEO_DISPLAY_FLAGS] >> 12) & 1)
                    .min(usize::from(self.profile.planes.saturating_sub(1)));
                self.color_latch[plane] = (val & 0x7F) << 8;
            }
            _ => {}
        }
    }

    #[inline]
    fn active_blitter_plane(&self) -> usize {
        if self.profile.planes <= 1 {
            0
        } else {
            usize::from((self.video_regs[VIDEO_TRANSFER_FLAGS] >> 12) & 1)
        }
    }

    #[inline]
    fn plot_vram_pixel(&mut self, plane: usize, x: i32, y: i32, pix: u8, transparent: bool) {
        if transparent && pix == 0xFF {
            return;
        }
        let flags = self.video_regs[VIDEO_TRANSFER_FLAGS];
        if (flags & XFERFLAG_CLIP) != 0 {
            let left = i32::from(self.video_regs[VIDEO_LEFTCLIP] as i16);
            let right = i32::from(self.video_regs[VIDEO_RIGHTCLIP] as i16);
            let top = i32::from(self.video_regs[VIDEO_TOPCLIP] as i16);
            let bottom = i32::from(self.video_regs[VIDEO_BOTTOMCLIP] as i16);
            if x < left || x > right || y < top || y > bottom {
                return;
            }
        }
        let h_mask = self.profile.vram_height - 1;
        let vx = (x as usize) & (VRAM_WIDTH - 1);
        let vy = (y as usize) & h_mask;
        let plane_base = plane * VRAM_WIDTH * self.profile.vram_height;
        let color = self.color_latch[plane];
        self.vram[plane_base + vy * VRAM_WIDTH + vx] = color | u16::from(pix);
    }

    fn write_cpu_transfer_byte(&mut self, pix: u8) {
        let plane = self.active_blitter_plane();
        let transparent = (self.video_regs[VIDEO_TRANSFER_FLAGS] & XFERFLAG_TRANSPARENT) != 0;
        self.plot_vram_pixel(plane, self.xfer_x, self.xfer_y, pix, transparent);
        self.xfer_x += 1;
        self.xfer_w -= 1;
        if self.xfer_w <= 0 {
            self.xfer_x = i32::from(self.video_regs[VIDEO_TRANSFER_X] as i16);
            self.xfer_y += 1;
            self.xfer_w = i32::from(self.video_regs[VIDEO_TRANSFER_WIDTH]).max(1);
            self.xfer_h -= 1;
            if self.xfer_h <= 0 {
                self.xfer_active = false;
                self.video_int_state |= VIDEOINT_BLITTER;
            }
        }
    }

    fn execute_blitter_command(&mut self, cmd: u16) {
        let flags = self.video_regs[VIDEO_TRANSFER_FLAGS];
        let src_addr = ((u32::from(self.video_regs[VIDEO_TRANSFER_ADDRHI]) & 0x00FF) << 16)
            | u32::from(self.video_regs[VIDEO_TRANSFER_ADDRLO]);
        let dst_x0 = i32::from(self.video_regs[VIDEO_TRANSFER_X] as i16);
        let dst_y0 = i32::from(self.video_regs[VIDEO_TRANSFER_Y] as i16);
        let width = i32::from(self.video_regs[VIDEO_TRANSFER_WIDTH]);
        let height = i32::from(self.video_regs[VIDEO_TRANSFER_HEIGHT]);
        let plane = self.active_blitter_plane();
        let transparent = (flags & XFERFLAG_TRANSPARENT) != 0;
        let xflip = (flags & XFERFLAG_XFLIP) != 0;
        let yflip = (flags & XFERFLAG_YFLIP) != 0;
        let scaled = (flags & XFERFLAG_DSTXSCALE) != 0;

        match cmd & 0x07 {
            // Command 1: Raw GROM -> VRAM blit (supports flipping, clipping, widthpix, scaling)
            1 => {
                self.blit_raw(
                    plane,
                    src_addr as usize,
                    dst_x0,
                    dst_y0,
                    width,
                    height,
                    flags,
                    transparent,
                    xflip,
                    yflip,
                    scaled,
                );
                self.video_int_state |= VIDEOINT_BLITTER;
            }
            // Command 2: RLE-compressed GROM -> VRAM blit
            2 => {
                self.blit_rle(
                    plane,
                    src_addr as usize,
                    dst_x0,
                    dst_y0,
                    width,
                    height,
                    transparent,
                    xflip,
                    yflip,
                );
                self.video_int_state |= VIDEOINT_BLITTER;
            }
            // Command 3: CPU-driven pixel transfer via VIDEO_TRANSFER writes
            3 => {
                self.xfer_addr = src_addr;
                self.xfer_x = dst_x0;
                self.xfer_y = dst_y0;
                self.xfer_w = width.max(1);
                self.xfer_h = height.max(1);
                self.xfer_active = true;
            }
            // Command 4/5: Blitter flush / NOP
            4 | 5 => {
                self.xfer_active = false;
                self.video_int_state |= VIDEOINT_BLITTER;
            }
            // Command 6: Shift-register fast VRAM row clear/copy
            6 => {
                self.blit_shiftreg(plane, dst_y0, height.max(1));
                self.video_int_state |= VIDEOINT_BLITTER;
            }
            _ => {
                self.video_int_state |= VIDEOINT_BLITTER;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn blit_raw(
        &mut self,
        plane: usize,
        src_base: usize,
        dst_x0: i32,
        dst_y0: i32,
        width: i32,
        height: i32,
        flags: u16,
        transparent: bool,
        xflip: bool,
        yflip: bool,
        scaled: bool,
    ) {
        if width <= 0 || height <= 0 || self.grom.is_empty() {
            return;
        }
        let grom_len = self.grom.len();
        let xstep_fp = if scaled {
            let s = i32::from(self.video_regs[VIDEO_DST_XSCALE]);
            if s > 0 { s } else { 0x100 }
        } else {
            0x100
        };
        let ystep_fp = if scaled {
            let s = i32::from(self.video_regs[VIDEO_DST_YSCALE]);
            if s > 0 { s } else { 0x100 }
        } else {
            0x100
        };
        let dx_dir = if xflip { -1 } else { 1 };
        let dy_dir = if yflip { -1 } else { 1 };
        let skew_dx = i32::from(self.video_regs[VIDEO_SRC_XSTEP] as i8)
            * if (flags & XFERFLAG_DXDYSIGN) != 0 { -1 } else { 1 };
        let skew_dy = i32::from(self.video_regs[VIDEO_SRC_YSTEP] as i8)
            * if (flags & XFERFLAG_DYDXSIGN) != 0 { -1 } else { 1 };
        let widthpix = (flags & XFERFLAG_WIDTHPIX) != 0;
        let row_stride = if widthpix { width as usize } else { ((width + 3) & !3) as usize };

        let dst_w = ((width * xstep_fp) >> 8).clamp(1, 512);
        let dst_h = ((height * ystep_fp) >> 8).clamp(1, 1024);

        let inv_x = ((width << 8) / dst_w.max(1)).max(1);
        let inv_y = ((height << 8) / dst_h.max(1)).max(1);

        for sy_out in 0..dst_h {
            let src_y = ((sy_out * inv_y) >> 8).min(height - 1) as usize;
            let row_off = src_base.wrapping_add(src_y * row_stride);
            let dy_base = dst_y0 + sy_out * dy_dir;
            for sx_out in 0..dst_w {
                let src_x = ((sx_out * inv_x) >> 8).min(width - 1) as usize;
                let idx = row_off.wrapping_add(src_x);
                let pix = if idx < grom_len { self.grom[idx] } else { 0xFF };
                let px = dst_x0 + sx_out * dx_dir + ((sy_out * skew_dx) >> 8);
                let py = dy_base + ((sx_out * skew_dy) >> 8);
                self.plot_vram_pixel(plane, px, py, pix, transparent);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn blit_rle(
        &mut self,
        plane: usize,
        src_base: usize,
        dst_x0: i32,
        dst_y0: i32,
        width: i32,
        height: i32,
        transparent: bool,
        xflip: bool,
        yflip: bool,
    ) {
        if width <= 0 || height <= 0 || self.grom.is_empty() {
            return;
        }
        let grom_len = self.grom.len();
        let dx_dir = if xflip { -1 } else { 1 };
        let dy_dir = if yflip { -1 } else { 1 };
        let mut src = src_base;
        let mut x = 0i32;
        let mut y = 0i32;
        let max_pixels = (width * height).min(512 * 1024);
        let mut emitted = 0i32;

        while y < height && emitted < max_pixels && src < grom_len {
            let ctrl = self.grom[src];
            src += 1;
            if ctrl == 0 {
                // End-of-row / end-of-stream marker.
                if x > 0 {
                    x = 0;
                    y += 1;
                } else {
                    break;
                }
                continue;
            }
            if (ctrl & 0x80) != 0 {
                // Literal run of (ctrl & 0x7F) bytes.
                let count = i32::from(ctrl & 0x7F);
                for _ in 0..count {
                    if src >= grom_len || y >= height {
                        break;
                    }
                    let pix = self.grom[src];
                    src += 1;
                    self.plot_vram_pixel(
                        plane,
                        dst_x0 + x * dx_dir,
                        dst_y0 + y * dy_dir,
                        pix,
                        transparent,
                    );
                    x += 1;
                    emitted += 1;
                    if x >= width {
                        x = 0;
                        y += 1;
                    }
                }
            } else {
                // Repeated run of `ctrl` copies of next byte.
                if src >= grom_len {
                    break;
                }
                let pix = self.grom[src];
                src += 1;
                let count = i32::from(ctrl);
                for _ in 0..count {
                    if y >= height {
                        break;
                    }
                    self.plot_vram_pixel(
                        plane,
                        dst_x0 + x * dx_dir,
                        dst_y0 + y * dy_dir,
                        pix,
                        transparent,
                    );
                    x += 1;
                    emitted += 1;
                    if x >= width {
                        x = 0;
                        y += 1;
                    }
                }
            }
        }
    }

    fn blit_shiftreg(&mut self, plane: usize, dst_y0: i32, height: i32) {
        let h_mask = self.profile.vram_height - 1;
        let src_y = usize::from(self.video_regs[VIDEO_UNKNOWN1]) & h_mask;
        let plane_base = plane * VRAM_WIDTH * self.profile.vram_height;
        let src_row_start = plane_base + src_y * VRAM_WIDTH;
        let mut src_line = [0x00FFu16; VRAM_WIDTH];
        src_line.copy_from_slice(&self.vram[src_row_start..src_row_start + VRAM_WIDTH]);
        for dy in 0..height.min(self.profile.vram_height as i32) {
            let vy = ((dst_y0 + dy) as usize) & h_mask;
            let dst_start = plane_base + vy * VRAM_WIDTH;
            self.vram[dst_start..dst_start + VRAM_WIDTH].copy_from_slice(&src_line);
        }
    }

    // -----------------------------------------------------------------------
    // Scanline compositor (fast chunked RGBA writes)
    // -----------------------------------------------------------------------

    fn render_scanline(&mut self, y: usize) {
        if y >= VISIBLE_H {
            return;
        }
        let h_mask = self.profile.vram_height - 1;
        let pal_mask = self.palette_rgba.len() - 1;

        let xscroll1 = usize::from(self.video_regs[VIDEO_DISPLAY_XSCROLL1]);
        let yscroll1 = usize::from(self.video_regs[VIDEO_DISPLAY_YORIGIN1])
            .wrapping_add(usize::from(self.video_regs[VIDEO_DISPLAY_YSCROLL1]));
        let row1 = (yscroll1.wrapping_add(y)) & h_mask;
        let row1_base = row1 * VRAM_WIDTH;

        let dst_row = &mut self.fb[y * VISIBLE_W * 4..(y + 1) * VISIBLE_W * 4];
        let dst_px = dst_row.as_chunks_mut::<4>().0;

        if self.profile.planes == 1 {
            let vram_row = &self.vram[row1_base..row1_base + VRAM_WIDTH];
            for (x, out) in dst_px.iter_mut().enumerate() {
                let raw = vram_row[(xscroll1 + x) & (VRAM_WIDTH - 1)];
                *out = self.palette_rgba[usize::from(raw) & pal_mask];
            }
        } else {
            let xscroll2 = usize::from(self.video_regs[VIDEO_DISPLAY_XSCROLL2]);
            let yscroll2 = usize::from(self.video_regs[VIDEO_DISPLAY_YORIGIN2])
                .wrapping_add(usize::from(self.video_regs[VIDEO_DISPLAY_YSCROLL2]));
            let row2 = (yscroll2.wrapping_add(y)) & h_mask;
            let plane_stride = VRAM_WIDTH * self.profile.vram_height;
            let vram_row1 = &self.vram[row1_base..row1_base + VRAM_WIDTH];
            let vram_row2 = &self.vram
                [plane_stride + row2 * VRAM_WIDTH..plane_stride + (row2 + 1) * VRAM_WIDTH];
            for (x, out) in dst_px.iter_mut().enumerate() {
                let top = vram_row2[(xscroll2 + x) & (VRAM_WIDTH - 1)];
                let pix = if (top & 0x00FF) != 0x00FF {
                    top
                } else {
                    vram_row1[(xscroll1 + x) & (VRAM_WIDTH - 1)]
                };
                *out = self.palette_rgba[usize::from(pix) & pal_mask];
            }
        }
    }

    // -----------------------------------------------------------------------
    // Main bus read/write dispatch (unified byte/word/long across generations)
    // -----------------------------------------------------------------------

    fn main_read_u8(&mut self, addr: u32) -> u8 {
        let a = (addr & 0x00FF_FFFF) as usize;
        match self.profile.map {
            BoardMap::Timekill => self.timekill_read_u8(a),
            BoardMap::Bloodstm => self.bloodstm_read_u8(a),
            BoardMap::Itech020 | BoardMap::Shoottv | BoardMap::Pubball | BoardMap::Drivedge => {
                self.itech020_read_u8(a)
            }
        }
    }

    fn main_write_u8(&mut self, addr: u32, val: u8) {
        let a = (addr & 0x00FF_FFFF) as usize;
        match self.profile.map {
            BoardMap::Timekill => self.timekill_write_u8(a, val),
            BoardMap::Bloodstm => self.bloodstm_write_u8(a, val),
            BoardMap::Itech020 | BoardMap::Shoottv | BoardMap::Pubball | BoardMap::Drivedge => {
                self.itech020_write_u8(a, val);
            }
        }
    }

    // --- Rev 1: timekill_map (68000) ---

    fn timekill_read_u8(&mut self, a: usize) -> u8 {
        match a {
            0x000000..=0x03FFFF | 0x800000..=0x87FFFF => {
                let off = a & 0x7FFFF;
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x040000..=0x04FFFF => self.main_ram[a - 0x040000],
            0x060000..=0x067FFF => self.nvram[a - 0x060000],
            0x080000..=0x08007F => {
                let reg = (a - 0x080000) >> 1;
                let w = self.read_video_reg(reg);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0C0000..=0x0C7FFF => read_u8_from_u32(&self.palette_ram, a - 0x0C0000),
            0x100000..=0x10007F => match a & 0x0F {
                0x01 => self.read_p1_byte(),
                0x03 => self.read_p2_byte(),
                0x05 => self.read_system_byte(),
                0x07 => self.read_extra_buttons(),
                0x09 => !self.input.dip_a,
                0x0B => !self.input.dip_b,
                _ => 0xFF,
            },
            0x240000..=0x240003 => self.special_result,
            _ => 0xFF,
        }
    }

    fn timekill_write_u8(&mut self, a: usize, val: u8) {
        match a {
            0x040000..=0x04FFFF => self.main_ram[a - 0x040000] = val,
            0x060000..=0x067FFF => self.nvram[a - 0x060000] = val,
            0x080000..=0x08007F => {
                let reg = (a - 0x080000) >> 1;
                if reg < self.video_regs.len() {
                    let cur = self.video_regs[reg];
                    let next = if (a & 1) == 0 {
                        (cur & 0x00FF) | (u16::from(val) << 8)
                    } else {
                        (cur & 0xFF00) | u16::from(val)
                    };
                    self.write_video_reg(reg, next);
                }
            }
            0x0C0000..=0x0C7FFF => {
                let off = a - 0x0C0000;
                write_u8_to_u32(&mut self.palette_ram, off, val);
                self.update_palette_entry(off >> 2);
            }
            0x100000..=0x10007F => {
                if (a & 0x0F) == 0x01 {
                    self.sound_latch[0] = val;
                    self.sound_irq = true;
                }
            }
            0x200000..=0x200003 => {
                self.int1_pending = false;
            }
            0x240000..=0x240003 => {
                self.special_result = val;
            }
            _ => {}
        }
    }

    // --- Rev 1.5: bloodstm_map (68000) ---

    fn bloodstm_read_u8(&mut self, a: usize) -> u8 {
        match a {
            0x000000..=0x00FFFF => self.nvram[a],
            0x040000..=0x04FFFF => self.main_ram[a - 0x040000],
            0x500000..=0x5000FF => {
                let reg = (a - 0x500000) >> 2;
                let w = self.read_video_reg(reg);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x580000..=0x59FFFF => read_u8_from_u32(&self.palette_ram, a - 0x580000),
            0x600000..=0x60007F => match a & 0x0F {
                0x01 => self.read_p1_byte(),
                0x03 => self.read_p2_byte(),
                0x05 => self.read_system_byte(),
                0x07 => self.read_extra_buttons(),
                0x09 => !self.input.dip_a,
                0x0B => !self.input.dip_b,
                _ => 0xFF,
            },
            0x680000..=0x680001 => {
                if matches!(self.profile.trackball, TrackballMode::Wcbowl68k { .. }) {
                    self.read_trackball_wcbowl(0)
                } else {
                    0xFF
                }
            }
            0x680040..=0x680041 => {
                if matches!(self.profile.trackball, TrackballMode::Wcbowl68k { dual: true }) {
                    self.read_trackball_wcbowl(1)
                } else {
                    0xFF
                }
            }
            0x680080..=0x680081 => {
                if matches!(self.profile.prot, ProtMode::Wcbowl68k) {
                    // MAME wcbowl_prot_result_r returns 0x0000 (bit 0 clear = pass).
                    0x00
                } else {
                    0xFF
                }
            }
            0x800000..=0xBFFFFF => {
                let off = a - 0x800000;
                if self.main_rom.is_empty() {
                    0xFF
                } else {
                    self.main_rom[off % self.main_rom.len()]
                }
            }
            _ => 0xFF,
        }
    }

    fn bloodstm_write_u8(&mut self, a: usize, val: u8) {
        match a {
            0x000000..=0x00FFFF => self.nvram[a] = val,
            0x040000..=0x04FFFF => self.main_ram[a - 0x040000] = val,
            0x500000..=0x5000FF => {
                let reg = (a - 0x500000) >> 2;
                if reg < self.video_regs.len() {
                    let cur = self.video_regs[reg];
                    let next = if (a & 1) == 0 {
                        (cur & 0x00FF) | (u16::from(val) << 8)
                    } else {
                        (cur & 0xFF00) | u16::from(val)
                    };
                    self.write_video_reg(reg, next);
                }
            }
            0x580000..=0x59FFFF => {
                let off = a - 0x580000;
                write_u8_to_u32(&mut self.palette_ram, off, val);
                self.update_palette_entry(off >> 2);
            }
            0x600000..=0x60007F => {
                if (a & 0x0F) == 0x01 {
                    self.sound_latch[0] = val;
                    self.sound_irq = true;
                }
            }
            0x700000..=0x700003 => {
                self.int1_pending = false;
            }
            _ => {}
        }
    }

    // --- Rev 2: itech020_map / shoottv / pubball / drivedge (68EC020) ---

    fn itech020_read_u8(&mut self, a: usize) -> u8 {
        match a {
            0x000000..=0x007FFF => self.main_ram[a],
            0x180000..=0x180003 => self.read_p1_byte(),
            0x180004..=0x180007 => self.read_p2_byte(),
            0x180008..=0x18000B => self.read_system_byte(),
            0x18000C..=0x18000F => self.read_extra_buttons(),
            0x180010..=0x180013 => !self.input.dip_a,
            0x180014..=0x180017 => !self.input.dip_b,
            0x180800..=0x180803 if self.profile.trackball == TrackballMode::AamaDual => {
                let w = self.read_trackball_4bit(0);
                (w >> ((3 - (a & 3)) * 8)) as u8
            }
            0x181000..=0x181003 if self.profile.trackball == TrackballMode::AamaDual => {
                let w = self.read_trackball_4bit(1);
                (w >> ((3 - (a & 3)) * 8)) as u8
            }
            0x200000..=0x200003 => match self.profile.trackball {
                TrackballMode::Gt3d8Bit => {
                    let w = self.read_trackball_8bit();
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                TrackballMode::Gt3dlCombined => {
                    let p1 = self.read_trackball_4bit(0) & 0xFF;
                    let p2 = self.read_trackball_4bit(1) & 0xFF;
                    let w = (p2 << 8) | p1;
                    (w >> ((3 - (a & 3)) * 8)) as u8
                }
                TrackballMode::Lightgun => {
                    if (a & 3) == 3 {
                        self.gun_xy[0]
                    } else if (a & 3) == 2 {
                        self.gun_xy[1]
                    } else {
                        0xFF
                    }
                }
                _ => 0xFF,
            },
            0x200200..=0x200203 if self.profile.trackball == TrackballMode::SVer200200 => {
                let w = self.read_trackball_4bit(0);
                (w >> ((3 - (a & 3)) * 8)) as u8
            }
            0x280000..=0x280003 => match self.profile.prot {
                ProtMode::Itech020(paddr) | ProtMode::Gt2kp(paddr) | ProtMode::Gtclasscp(paddr)
                    if (a & 3) == 3 =>
                {
                    self.read_itech020_prot(paddr)
                }
                _ => 0,
            },
            0x500000..=0x5000FF => {
                let reg = (a - 0x500000) >> 2;
                let w = self.read_video_reg(reg);
                match a & 3 {
                    2 => (w >> 8) as u8,
                    3 => w as u8,
                    _ => 0,
                }
            }
            0x580000..=0x59FFFF => read_u8_from_u32(&self.palette_ram, a - 0x580000),
            0x600000..=0x61FFFF => self.nvram[a - 0x600000],
            0x680000..=0x680003 => match self.profile.prot {
                ProtMode::Gt2kp(_) => {
                    if (a & 3) == 2 {
                        0x01
                    } else {
                        0x00
                    }
                }
                ProtMode::Gtclasscp(_) => {
                    if (a & 3) == 2 {
                        0x80
                    } else {
                        0x00
                    }
                }
                _ => 0xFF,
            },
            0x681000..=0x6817FF if self.profile.has_timekeeper => {
                self.timekeeper.read(a - 0x681000)
            }
            0x800000..=0xBFFFFF => {
                let off = a - 0x800000;
                if self.main_rom.is_empty() {
                    0xFF
                } else {
                    self.main_rom[off % self.main_rom.len()]
                }
            }
            _ => 0xFF,
        }
    }

    fn itech020_write_u8(&mut self, a: usize, val: u8) {
        match a {
            0x000000..=0x007FFF => self.main_ram[a] = val,
            0x100000..=0x100003 => {
                // Sound latch 0 write
                if (a & 3) == 3 {
                    self.sound_latch[0] = val;
                    self.sound_irq = true;
                }
            }
            0x100004..=0x100007 => {
                // Sound latch 1 write
                if (a & 3) == 3 {
                    self.sound_latch[1] = val;
                    self.sound_irq = true;
                }
            }
            0x140000..=0x140003 => {
                self.int1_pending = false;
            }
            0x300000..=0x300003 if self.profile.install_color_w => {
                if (a & 3) == 3 {
                    self.color_latch[0] = u16::from(val & 0x7F) << 8;
                }
            }
            0x380000..=0x380003 if self.profile.install_color_w => {
                if (a & 3) == 3 {
                    let idx = usize::from(self.profile.planes > 1);
                    self.color_latch[idx] = u16::from(val & 0x7F) << 8;
                }
            }
            0x500000..=0x5000FF => {
                let reg = (a - 0x500000) >> 2;
                if reg < self.video_regs.len() {
                    let cur = self.video_regs[reg];
                    let next = match a & 3 {
                        2 => (cur & 0x00FF) | (u16::from(val) << 8),
                        3 => (cur & 0xFF00) | u16::from(val),
                        _ => cur,
                    };
                    if (a & 3) >= 2 {
                        self.write_video_reg(reg, next);
                    }
                }
            }
            0x580000..=0x59FFFF => {
                let off = a - 0x580000;
                write_u8_to_u32(&mut self.palette_ram, off, val);
                self.update_palette_entry(off >> 2);
            }
            0x600000..=0x61FFFF => self.nvram[a - 0x600000] = val,
            0x681000..=0x6817FF if self.profile.has_timekeeper => {
                self.timekeeper.write(a - 0x681000, val);
            }
            _ => {}
        }
    }

    // --- Fast-path 16-bit and 32-bit main bus helpers ---

    #[inline]
    fn main_read_u16(&mut self, addr: u32) -> u16 {
        let a = (addr & 0x00FF_FFFF) as usize;
        if (a & 1) == 0 {
            match self.profile.map {
                BoardMap::Timekill => match a {
                    0x000000..=0x03FFFE | 0x800000..=0x87FFFE => {
                        return read_be16(&self.main_rom, a & 0x7FFFF);
                    }
                    0x040000..=0x04FFFE => return read_be16(&self.main_ram, a - 0x040000),
                    0x060000..=0x067FFE => return read_be16(&self.nvram, a - 0x060000),
                    0x080000..=0x08007E => return self.read_video_reg((a - 0x080000) >> 1),
                    _ => {}
                },
                BoardMap::Bloodstm => match a {
                    0x000000..=0x00FFFE => return read_be16(&self.nvram, a),
                    0x040000..=0x04FFFE => return read_be16(&self.main_ram, a - 0x040000),
                    0x500000..=0x5000FE => return self.read_video_reg((a - 0x500000) >> 2),
                    0x800000..=0xBFFFFE if !self.main_rom.is_empty() => {
                        let off = (a - 0x800000) % self.main_rom.len();
                        return read_be16(&self.main_rom, off);
                    }
                    _ => {}
                },
                BoardMap::Itech020 | BoardMap::Shoottv | BoardMap::Pubball | BoardMap::Drivedge => {
                    match a {
                        0x000000..=0x007FFE => return read_be16(&self.main_ram, a),
                        0x600000..=0x61FFFE => return read_be16(&self.nvram, a - 0x600000),
                        0x500000..=0x5000FE if (a & 2) != 0 => {
                            return self.read_video_reg((a - 0x500000) >> 2);
                        }
                        0x800000..=0xBFFFFE if !self.main_rom.is_empty() => {
                            let off = (a - 0x800000) % self.main_rom.len();
                            return read_be16(&self.main_rom, off);
                        }
                        _ => {}
                    }
                }
            }
        }
        let hi = self.main_read_u8(addr);
        let lo = self.main_read_u8(addr.wrapping_add(1));
        u16::from_be_bytes([hi, lo])
    }

    #[inline]
    fn main_write_u16(&mut self, addr: u32, val: u16) {
        let a = (addr & 0x00FF_FFFF) as usize;
        if (a & 1) == 0 {
            match self.profile.map {
                BoardMap::Timekill => match a {
                    0x040000..=0x04FFFE => {
                        write_be16(&mut self.main_ram, a - 0x040000, val);
                        return;
                    }
                    0x060000..=0x067FFE => {
                        write_be16(&mut self.nvram, a - 0x060000, val);
                        return;
                    }
                    0x080000..=0x08007E => {
                        self.write_video_reg((a - 0x080000) >> 1, val);
                        return;
                    }
                    0x0C0000..=0x0C7FFE => {
                        let off = a - 0x0C0000;
                        write_u16_to_u32(&mut self.palette_ram, off, val);
                        self.update_palette_entry(off >> 2);
                        return;
                    }
                    _ => {}
                },
                BoardMap::Bloodstm => match a {
                    0x000000..=0x00FFFE => {
                        write_be16(&mut self.nvram, a, val);
                        return;
                    }
                    0x040000..=0x04FFFE => {
                        write_be16(&mut self.main_ram, a - 0x040000, val);
                        return;
                    }
                    0x500000..=0x5000FE => {
                        self.write_video_reg((a - 0x500000) >> 2, val);
                        return;
                    }
                    0x580000..=0x59FFFE => {
                        let off = a - 0x580000;
                        write_u16_to_u32(&mut self.palette_ram, off, val);
                        self.update_palette_entry(off >> 2);
                        return;
                    }
                    _ => {}
                },
                BoardMap::Itech020 | BoardMap::Shoottv | BoardMap::Pubball | BoardMap::Drivedge => {
                    match a {
                        0x000000..=0x007FFE => {
                            write_be16(&mut self.main_ram, a, val);
                            return;
                        }
                        0x600000..=0x61FFFE => {
                            write_be16(&mut self.nvram, a - 0x600000, val);
                            return;
                        }
                        0x500000..=0x5000FE if (a & 2) != 0 => {
                            self.write_video_reg((a - 0x500000) >> 2, val);
                            return;
                        }
                        0x580000..=0x59FFFE => {
                            let off = a - 0x580000;
                            write_u16_to_u32(&mut self.palette_ram, off, val);
                            self.update_palette_entry(off >> 2);
                            return;
                        }
                        _ => {}
                    }
                }
            }
        }
        let [hi, lo] = val.to_be_bytes();
        self.main_write_u8(addr, hi);
        self.main_write_u8(addr.wrapping_add(1), lo);
    }

    #[inline]
    fn main_read_u32(&mut self, addr: u32) -> u32 {
        let a = (addr & 0x00FF_FFFF) as usize;
        if (a & 3) == 0 && !self.profile.is_68000() {
            match a {
                0x000000..=0x007FFC => return read_be32(&self.main_ram, a),
                0x600000..=0x61FFFC => return read_be32(&self.nvram, a - 0x600000),
                0x580000..=0x59FFFC => return read_u32_from_u32(&self.palette_ram, a - 0x580000),
                0x800000..=0xBFFFFC if !self.main_rom.is_empty() => {
                    let off = (a - 0x800000) % self.main_rom.len();
                    return read_be32(&self.main_rom, off);
                }
                _ => {}
            }
        }
        let hi = self.main_read_u16(addr);
        let lo = self.main_read_u16(addr.wrapping_add(2));
        (u32::from(hi) << 16) | u32::from(lo)
    }

    #[inline]
    fn main_write_u32(&mut self, addr: u32, val: u32) {
        let a = (addr & 0x00FF_FFFF) as usize;
        if (a & 3) == 0 && !self.profile.is_68000() {
            match a {
                0x000000..=0x007FFC => {
                    write_be32(&mut self.main_ram, a, val);
                    return;
                }
                0x600000..=0x61FFFC => {
                    write_be32(&mut self.nvram, a - 0x600000, val);
                    return;
                }
                0x580000..=0x59FFFC => {
                    let off = a - 0x580000;
                    write_u32_to_u32(&mut self.palette_ram, off, val);
                    self.update_palette_entry(off >> 2);
                    return;
                }
                0x500000..=0x5000FC => {
                    self.write_video_reg((a - 0x500000) >> 2, val as u16);
                    return;
                }
                _ => {}
            }
        }
        self.main_write_u16(addr, (val >> 16) as u16);
        self.main_write_u16(addr.wrapping_add(2), val as u16);
    }

    // -----------------------------------------------------------------------
    // Sound MC6809E bus (Rev 1 VIA map vs Rev 2 periodic FIRQ map)
    // -----------------------------------------------------------------------

    fn sound_read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x03FF => {
                self.sound_irq = false;
                self.sound_latch[0]
            }
            0x0400..=0x07FF => {
                if !self.profile.is_68000() {
                    self.sound_irq = false;
                    self.sound_latch[1]
                } else {
                    0xFF
                }
            }
            0x0800..=0x08FF => self.es5506.read_u8((addr & 0x3F) as u8),
            0x1400..=0x140F => {
                if self.profile.is_68000() {
                    self.via.read((addr & 0x0F) as u8)
                } else {
                    0xFF
                }
            }
            0x2000..=0x3FFF => self.sound_ram[a - 0x2000],
            0x4000..=0x7FFF => {
                if self.sound_rom_banked.is_empty() {
                    0xFF
                } else {
                    let bank_base = usize::from(self.sound_bank) * 0x4000;
                    let off = (bank_base + (a - 0x4000)) % self.sound_rom_banked.len();
                    self.sound_rom_banked[off]
                }
            }
            0x8000..=0xFFFF => self.sound_rom_fixed[a - 0x8000],
            _ => 0xFF,
        }
    }

    fn sound_write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x0800..=0x08FF => self.es5506.write_u8((addr & 0x3F) as u8, val),
            0x1000..=0x10FF => {
                self.sound_bank = val & 0x07;
            }
            0x1400..=0x140F => {
                if self.profile.is_68000() {
                    if self.via.write((addr & 0x0F) as u8, val) {
                        self.sound_bank = self.via.port_b_out() & 0x07;
                    }
                } else {
                    // Rev 2 sound_020_map: write to 0x1400 clears periodic 240 Hz FIRQ.
                    self.sound_firq = false;
                }
            }
            0x2000..=0x3FFF => self.sound_ram[a - 0x2000] = val,
            _ => {}
        }
    }
}

/// Bus adapter exposing `Itech32Board` to MC68000.
struct ItechM68kBus<'a>(&'a mut Itech32Board);

impl M68000Bus for ItechM68kBus<'_> {
    #[inline]
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.0.main_read_u8(addr)
    }
    #[inline]
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.main_read_u16(addr)
    }
    #[inline]
    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        self.0.main_write_u8(addr, val);
    }
    #[inline]
    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.main_write_u16(addr, val);
    }
    #[inline]
    fn fetch_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.main_read_u16(addr)
    }
    #[inline]
    fn ipl(&mut self, _at: u64) -> u8 {
        self.0.effective_ipl()
    }
    #[inline]
    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        None
    }
    #[inline]
    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        matches!(
            a,
            0x080000..=0x08007F
                | 0x200000..=0x200003
                | 0x500000..=0x5000FF
                | 0x700000..=0x700003
        )
    }
}

/// Bus adapter exposing `Itech32Board` to MC68EC020.
struct ItechM68020Bus<'a>(&'a mut Itech32Board);

impl M68020Bus for ItechM68020Bus<'_> {
    #[inline]
    fn read_u8(&mut self, addr: u32, _at: u64) -> u8 {
        self.0.main_read_u8(addr)
    }
    #[inline]
    fn read_u16(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.main_read_u16(addr)
    }
    #[inline]
    fn read_u32(&mut self, addr: u32, _at: u64) -> u32 {
        self.0.main_read_u32(addr)
    }
    #[inline]
    fn write_u8(&mut self, addr: u32, val: u8, _at: u64) {
        self.0.main_write_u8(addr, val);
    }
    #[inline]
    fn write_u16(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.main_write_u16(addr, val);
    }
    #[inline]
    fn write_u32(&mut self, addr: u32, val: u32, _at: u64) {
        self.0.main_write_u32(addr, val);
    }
    #[inline]
    fn fetch_u16(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.main_read_u16(addr)
    }
    #[inline]
    fn fetch_u32(&mut self, addr: u32, _at: u64) -> u32 {
        self.0.main_read_u32(addr)
    }
    #[inline]
    fn ipl(&mut self, _at: u64) -> u8 {
        self.0.effective_ipl()
    }
    #[inline]
    fn acknowledge_irq(&mut self, _level: u8, _at: u64) -> Option<u8> {
        None
    }
    #[inline]
    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        matches!(a, 0x140000..=0x140003 | 0x500000..=0x5000FF)
    }
}

/// Bus adapter exposing `Itech32Board` to MC6809E sound CPU.
struct ItechSoundBus<'a>(&'a mut Itech32Board);

impl M6809Bus for ItechSoundBus<'_> {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        self.0.sound_read(addr)
    }
    #[inline]
    fn write(&mut self, addr: u16, val: u8) {
        self.0.sound_write(addr, val);
    }
}

/// Incredible Technologies 32-bit arcade driver (`itech32`).
pub struct Itech32Driver {
    desc: &'static RomSetDesc,
    main_cpu: MainCpu,
    sound_cpu: M6809Cpu,
    board: Itech32Board,
    mixer: AudioMixer,
    raw_audio: Vec<i16>,
    sound_cycle_frac: u64,
    audio_sample_frac: u64,
}

impl Itech32Driver {
    /// Constructs a new `itech32` driver instance for the requested ROM set.
    ///
    /// # Errors
    /// Returns an error if the required `"maindata"` ROM region is missing.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let _ = roms.require_region("maindata")?;
        let board = Itech32Board::new(roms.desc, roms, *config);
        let main_cpu = MainCpu::new(board.profile.is_68000());
        let sound_cpu = M6809Cpu::new();

        let _ = (read_u8_from_u16, write_u8_to_u16, read_u16_from_u16, write_u16_to_u16);
        let _ = (read_u16_from_u32, write_u16_to_u32);
        let _ = REFRESH_HZ;

        let mut drv = Self {
            desc: roms.desc,
            main_cpu,
            sound_cpu,
            board,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            raw_audio: Vec::with_capacity(2048),
            sound_cycle_frac: 0,
            audio_sample_frac: 0,
        };
        drv.reset();
        Ok(drv)
    }

    /// Returns all 87 `itech32` ROM set descriptors.
    #[must_use]
    pub fn rom_sets() -> &'static [RomSetDesc] {
        ROM_SETS
    }

    fn run_main_to(&mut self, end_cycle: u64) {
        self.main_cpu.invalidate_irq_cache();
        match &mut self.main_cpu {
            MainCpu::M68000(cpu) => {
                let mut bus = ItechM68kBus(&mut self.board);
                cpu.run(&mut bus, end_cycle);
            }
            MainCpu::M68020(cpu) => {
                let mut bus = ItechM68020Bus(&mut self.board);
                cpu.run(&mut bus, end_cycle);
            }
        }
    }

    fn step_sound_cycles(&mut self, budget: u32) {
        let is_rev1 = self.board.profile.is_68000();
        let mut ran = 0u32;
        while ran < budget {
            let firq = if is_rev1 {
                self.board.via.irq()
            } else {
                self.board.sound_firq || self.board.es5506.irq_pending()
            };
            self.sound_cpu.set_irq(self.board.sound_irq);
            self.sound_cpu.set_firq(firq);
            let mut bus = ItechSoundBus(&mut self.board);
            let cyc = self.sound_cpu.step(&mut bus).max(1);
            if is_rev1 {
                self.board.via.step(cyc);
            } else {
                // Periodic 240 Hz FIRQ on Rev 2 sound_020_map (2 MHz / 240 Hz = 8333 cycles)
                self.board.firq_accum += u64::from(cyc);
                if self.board.firq_accum >= 8333 {
                    self.board.firq_accum -= 8333;
                    self.board.sound_firq = true;
                }
            }
            ran = ran.saturating_add(cyc);
        }
    }

    fn step_audio_samples(&mut self, count: usize, render_audio: bool) {
        let regions: [&[u8]; 4] = [
            &self.board.ensoniq_roms[0],
            &self.board.ensoniq_roms[1],
            &self.board.ensoniq_roms[2],
            &self.board.ensoniq_roms[3],
        ];
        if render_audio {
            for _ in 0..count {
                let (r, l) = self.board.es5506.step_sample(&regions);
                // MAME routes ES5506 stereo swapped on itech32 (channel 0 -> right, 1 -> left).
                self.raw_audio.push(l);
                self.raw_audio.push(r);
            }
        } else {
            for _ in 0..count {
                let _ = self.board.es5506.step_sample(&regions);
            }
        }
    }
}

impl ArcadeDriver for Itech32Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.board.profile.is_68000() {
            "MC68000 @ 12 MHz, MC6809E @ 2 MHz + MOS 6522 VIA, ES5506 @ 16 MHz, IT42 Blitter, 384x240 @ 60.1 Hz"
                .to_string()
        } else {
            let mhz = if self.board.profile.map == BoardMap::Drivedge { "25" } else { "16.67" };
            format!(
                "MC68EC020 @ {mhz} MHz, MC6809E @ 2 MHz, ES5506 @ 16 MHz, IT42 Blitter, 384x240 @ 60.1 Hz"
            )
        }
    }

    fn reset(&mut self) {
        self.board.reset();
        self.mixer.reset();
        self.sound_cycle_frac = 0;
        self.audio_sample_frac = 0;
        match &mut self.main_cpu {
            MainCpu::M68000(cpu) => {
                let mut bus = ItechM68kBus(&mut self.board);
                cpu.reset(&mut bus);
            }
            MainCpu::M68020(cpu) => {
                let mut bus = ItechM68020Bus(&mut self.board);
                cpu.reset(&mut bus);
            }
        }
        let mut sbus = ItechSoundBus(&mut self.board);
        self.sound_cpu.reset(&mut sbus);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.input = *input;
        self.board.update_analog_inputs();
        if self.board.profile.has_timekeeper {
            self.board.timekeeper.tick_frame();
        }
        if render_audio {
            self.raw_audio.clear();
        }

        let base_hz = self.board.profile.main_clock_hz();
        let speed_pct = self.board.config.cpu_speed_percent.clamp(25, 400);
        let eff_hz = (base_hz * u64::from(speed_pct)) / 100;
        let (_start, frame_end) =
            frame::bounds_rate(self.main_cpu.cycles(), eff_hz, FRAME_HZ_NUM, FRAME_HZ_DEN);
        let frame_start = self.main_cpu.cycles();
        let frame_span = frame_end.saturating_sub(frame_start);

        for line in 0..TOTAL_VTOTAL {
            self.board.current_scanline = line as u16;
            if self.board.video_regs[VIDEO_INTSCANLINE] == line as u16 {
                self.board.video_int_state |= VIDEOINT_SCANLINE;
            }
            if line == VISIBLE_H {
                self.board.int1_pending = true;
            }

            let line_end = frame_start + (frame_span * ((line + 1) as u64)) / (TOTAL_VTOTAL as u64);
            let before = self.main_cpu.cycles();
            self.run_main_to(line_end);
            let ran = self.main_cpu.cycles().saturating_sub(before).max(1);

            let snd_num = ran * M6809_HZ + self.sound_cycle_frac;
            let snd_cyc = (snd_num / eff_hz.max(1)) as u32;
            self.sound_cycle_frac = snd_num % eff_hz.max(1);
            if snd_cyc > 0 {
                self.step_sound_cycles(snd_cyc);
            }

            let aud_num = ran * ES5506_SAMPLE_HZ + self.audio_sample_frac;
            let aud_cnt = (aud_num / eff_hz.max(1)) as usize;
            self.audio_sample_frac = aud_num % eff_hz.max(1);
            if aud_cnt > 0 {
                self.step_audio_samples(aud_cnt, render_audio);
            }

            if render_video && line < VISIBLE_H {
                self.board.render_scanline(line);
            }
        }

        if render_audio {
            self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO_FRAME);
            self.mixer.mix_resampled_stereo(&self.raw_audio, 320);
            self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: VISIBLE_W as u32, height: VISIBLE_H as u32, rgba: &self.board.fb }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.board.config = *config;
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.board.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let len = data.len().min(self.board.nvram.len());
        self.board.nvram[..len].copy_from_slice(&data[..len]);
        if self.board.profile.map == BoardMap::Bloodstm {
            self.board.copy_boot_vectors();
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"IT32", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.board.main_ram);
            io.bytes(&mut self.board.nvram);
            io.bytes(&mut self.board.sound_ram);
            self.board.palette_ram.state(io);
            for r in &mut self.board.video_regs {
                r.state(io);
            }
            self.board.vram.state(io);
            self.board.xfer_addr.state(io);
            self.board.xfer_x.state(io);
            self.board.xfer_y.state(io);
            self.board.xfer_w.state(io);
            self.board.xfer_h.state(io);
            self.board.xfer_active.state(io);
            self.board.color_latch[0].state(io);
            self.board.color_latch[1].state(io);
            self.board.int1_pending.state(io);
            self.board.video_int_state.state(io);
            self.board.current_scanline.state(io);
            self.board.sound_latch[0].state(io);
            self.board.sound_latch[1].state(io);
            self.board.sound_irq.state(io);
            self.board.sound_firq.state(io);
            self.board.sound_bank.state(io);
            self.board.via.state(io);
            self.board.es5506.state(io);
            self.board.firq_accum.state(io);
            self.board.timekeeper.state(io);
            self.board.special_result.state(io);
            for p in &mut self.board.tb_pos {
                p.state(io);
            }
            for l in &mut self.board.tb_last {
                l.state(io);
            }
            self.board.gun_xy[0].state(io);
            self.board.gun_xy[1].state(io);
            self.board.gun_latch.state(io);
            self.sound_cycle_frac.state(io);
            self.audio_sample_frac.state(io);

            if io.loading() {
                for i in 0..self.board.palette_ram.len() {
                    self.board.update_palette_entry(i);
                }
                self.board.tb_frac = [0.0; 4];
            }
        });
    }
}
