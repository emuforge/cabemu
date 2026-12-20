//! Konami Nemesis, Salamander, GX400, and Bubble System (`GX400` / `GX587` / `GX604` /
//! `GX787` / `GX712` / `GX790`, 1985-1988) arcade board driver.
//!
//! Supported boards and 20 ROM sets (10 parents):
//! - `nemesis`, `nemesisuk`: M68000 @ 9.216 MHz, Z80 @ 1.7897725 MHz, 2x AY-3-8910, K005289
//! - `konamigt`: Nemesis board + GX561 steering/pedal input addon
//! - `gradius`, `twinbee`, `rf2`, `gwarrior`: GX400 ROM board with optional `400-a04`/`400-a06`
//!   bootloader, clean-room Bubble System HLE fallback (zero `bubsys.zip` required), 16 KiB
//!   68000/Z80 shared sound RAM, 2 KiB VLM5030 voice RAM, 2x AY-3-8910, K005289, VLM5030
//! - `salamand`, `salamandj`, `salamandt`, `lifefrce`, `lifefrcej`: GX587 bottom board,
//!   Z80 @ 3.579545 MHz, YM2151, K007232, VLM5030
//! - `blkpnthr`: GX604 board, swapped VRAM/CRAM & IRQ1/IRQ2, YM2151, K007232
//! - `citybomb`, `citybombj`: GX787 board, ADC0804, YM3812, K051649 SCC, K007232 (banked)
//! - `hcrash`, `hcrashc`: GX790 board, M68000 @ 6.144 MHz, ADC0804, YM2151, K007232, VLM5030
//! - `kittenk`, `nyanpani`: GX712 board, YM3812, K051649 SCC, K007232 (banked)
//! - `bubsys`: Bubble System BIOS standalone (clean-room HLE status screen when BIOS/cart absent)
//!
//! Hardware register maps, video tilemap/sprite/zoom/priority rules, resistor-network palette
//! curve, sound routing, and input layouts are derived from audited MAME `mame0289`
//! `src/mame/konami/nemesis.cpp`, `nemesis.h`, `nemesis_v.cpp`, `konamipt.h`,
//! `src/devices/sound/k005289.cpp`, `k007232.cpp`, `k051649.cpp`, and
//! `src/devices/machine/adc0804.cpp`, `74259.cpp` (`BSD-3-Clause`).

#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{K005289, K007232, K051649, OPL, VLM5030, YM2151, route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::drive::{Drive, LowHigh, Shifter};
use crate::konami::chips::{KonamiPalFormat, KonamiPalette, KonamiSurface};
use crate::konami::kmid8::common::{
    AyRunner, K005289Runner, K007232Runner, K051649Runner, OplRunner, Vlm5030Runner, Ym2151Runner,
    frame_audio_samples, read_pad_with_stick, scale_cycles,
};
use crate::{
    ArcadeDriver, ArcadePad, ControlHint, Difficulty, DriverConfig, FrameInput, VideoFrame,
};

/// Static driver family identifier for Konami Nemesis / Salamander / Bubble System boards.
pub const DRIVER_ID: &str = "nemesis";

const SCREEN_WIDTH: u32 = 256;
const SCREEN_HEIGHT: u32 = 224;
const VIS_MIN_Y: usize = 16;
const VIS_MAX_Y: usize = 240;
const TOTAL_SCANLINES: usize = 264;
const PIXEL_CLOCK_HZ: f64 = 18_432_000.0 / 3.0;
const REFRESH_HZ: f64 = PIXEL_CLOCK_HZ / (384.0 * 264.0);

const M68K_CLOCK_FAST: f64 = 18_432_000.0 / 2.0; // 9.216 MHz
const M68K_CLOCK_HCRASH: f64 = 18_432_000.0 / 3.0; // 6.144 MHz
const Z80_CLOCK_NEMESIS: f64 = 14_318_180.0 / 8.0; // 1.7897725 MHz
const Z80_CLOCK_SALAMAND: f64 = 3_579_545.0; // 3.579545 MHz
const AY_CLOCK_HZ: u32 = 1_789_772;
const SND_358_CLOCK_HZ: u32 = 3_579_545;

/// Sprite dimensions lookup indexed by `((size_word >> 3) & 7)`.
const SPRITE_SIZES: [(usize, usize); 8] =
    [(32, 32), (16, 32), (32, 16), (64, 64), (8, 8), (16, 8), (8, 16), (16, 16)];

/// Main CPU memory map & interrupt topology variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoardKind {
    Nemesis,
    KonamiGt,
    Gx400,
    Gx400Gradius,
    Gx400Rf2,
    Salamand,
    BlkPnthr,
    CityBomb,
    NyanPani,
    HCrash,
    BubSys,
}

/// Sound subsystem architecture variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SoundKind {
    Nemesis { boost_k005289: bool },
    Gx400 { boost_k005289: bool },
    Salamand { has_vlm: bool, low_ym_gain: bool },
    CityBomb,
}

/// Per-game input port polarity and DIP switch configuration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InputKind {
    Nemesis,
    NemesisUk,
    KonamiGt,
    Rf2,
    TwinBee,
    Gradius,
    GWarrior,
    Salamand,
    LifefrceJ,
    BlkPnthr,
    CityBomb,
    NyanPani,
    HCrash,
    BubSys,
}

/// Complete static profile for one of the 20 Nemesis/Salamander/Bubble System sets.
#[derive(Clone, Copy, Debug)]
struct GameProfile {
    board: BoardKind,
    sound: SoundKind,
    input: InputKind,
    m68k_clock_hz: f64,
    z80_clock_hz: f64,
    swap_layers: bool,
    use_res_net_palette: bool,
    swap_hcrash_vlm: bool,
    has_free_play_dip: bool,
}

fn profile_for_set(shortname: &str) -> GameProfile {
    match shortname {
        "nemesis" => GameProfile {
            board: BoardKind::Nemesis,
            sound: SoundKind::Nemesis { boost_k005289: false },
            input: InputKind::Nemesis,
            m68k_clock_hz: M68K_CLOCK_FAST,
            z80_clock_hz: Z80_CLOCK_NEMESIS,
            swap_layers: false,
            use_res_net_palette: true,
            swap_hcrash_vlm: false,
            has_free_play_dip: true,
        },
        "nemesisuk" => GameProfile {
            board: BoardKind::Nemesis,
            sound: SoundKind::Nemesis { boost_k005289: false },
            input: InputKind::NemesisUk,
            m68k_clock_hz: M68K_CLOCK_FAST,
            z80_clock_hz: Z80_CLOCK_NEMESIS,
            swap_layers: false,
            use_res_net_palette: true,
            swap_hcrash_vlm: false,
            has_free_play_dip: true,
        },
        "konamigt" => GameProfile {
            board: BoardKind::KonamiGt,
            sound: SoundKind::Nemesis { boost_k005289: true },
            input: InputKind::KonamiGt,
            m68k_clock_hz: M68K_CLOCK_FAST,
            z80_clock_hz: Z80_CLOCK_NEMESIS,
            swap_layers: false,
            use_res_net_palette: true,
            swap_hcrash_vlm: false,
            has_free_play_dip: true,
        },
        "rf2" => GameProfile {
            board: BoardKind::Gx400Rf2,
            sound: SoundKind::Gx400 { boost_k005289: true },
            input: InputKind::Rf2,
            m68k_clock_hz: M68K_CLOCK_FAST,
            z80_clock_hz: Z80_CLOCK_NEMESIS,
            swap_layers: false,
            use_res_net_palette: true,
            swap_hcrash_vlm: false,
            has_free_play_dip: true,
        },
        "twinbee" => GameProfile {
            board: BoardKind::Gx400,
            sound: SoundKind::Gx400 { boost_k005289: false },
            input: InputKind::TwinBee,
            m68k_clock_hz: M68K_CLOCK_FAST,
            z80_clock_hz: Z80_CLOCK_NEMESIS,
            swap_layers: false,
            use_res_net_palette: true,
            swap_hcrash_vlm: false,
            has_free_play_dip: true,
        },
        "gradius" => GameProfile {
            board: BoardKind::Gx400Gradius,
            sound: SoundKind::Gx400 { boost_k005289: false },
            input: InputKind::Gradius,
            m68k_clock_hz: M68K_CLOCK_FAST,
            z80_clock_hz: Z80_CLOCK_NEMESIS,
            swap_layers: false,
            use_res_net_palette: true,
            swap_hcrash_vlm: false,
            has_free_play_dip: true,
        },
        "gwarrior" => GameProfile {
            board: BoardKind::Gx400,
            sound: SoundKind::Gx400 { boost_k005289: false },
            input: InputKind::GWarrior,
            m68k_clock_hz: M68K_CLOCK_FAST,
            z80_clock_hz: Z80_CLOCK_NEMESIS,
            swap_layers: false,
            use_res_net_palette: true,
            swap_hcrash_vlm: false,
            has_free_play_dip: true,
        },
        "salamand" | "salamandj" | "salamandt" | "lifefrce" => GameProfile {
            board: BoardKind::Salamand,
            sound: SoundKind::Salamand { has_vlm: true, low_ym_gain: false },
            input: InputKind::Salamand,
            m68k_clock_hz: M68K_CLOCK_FAST,
            z80_clock_hz: Z80_CLOCK_SALAMAND,
            swap_layers: true,
            use_res_net_palette: false,
            swap_hcrash_vlm: false,
            has_free_play_dip: false,
        },
        "lifefrcej" => GameProfile {
            board: BoardKind::Salamand,
            sound: SoundKind::Salamand { has_vlm: true, low_ym_gain: false },
            input: InputKind::LifefrceJ,
            m68k_clock_hz: M68K_CLOCK_FAST,
            z80_clock_hz: Z80_CLOCK_SALAMAND,
            swap_layers: true,
            use_res_net_palette: false,
            swap_hcrash_vlm: false,
            has_free_play_dip: false,
        },
        "blkpnthr" => GameProfile {
            board: BoardKind::BlkPnthr,
            sound: SoundKind::Salamand { has_vlm: false, low_ym_gain: false },
            input: InputKind::BlkPnthr,
            m68k_clock_hz: M68K_CLOCK_FAST,
            z80_clock_hz: Z80_CLOCK_SALAMAND,
            swap_layers: false,
            use_res_net_palette: false,
            swap_hcrash_vlm: false,
            has_free_play_dip: true,
        },
        "citybomb" | "citybombj" => GameProfile {
            board: BoardKind::CityBomb,
            sound: SoundKind::CityBomb,
            input: InputKind::CityBomb,
            m68k_clock_hz: M68K_CLOCK_FAST,
            z80_clock_hz: Z80_CLOCK_SALAMAND,
            swap_layers: false,
            use_res_net_palette: false,
            swap_hcrash_vlm: false,
            has_free_play_dip: true,
        },
        "kittenk" | "nyanpani" => GameProfile {
            board: BoardKind::NyanPani,
            sound: SoundKind::CityBomb,
            input: InputKind::NyanPani,
            m68k_clock_hz: M68K_CLOCK_FAST,
            z80_clock_hz: Z80_CLOCK_SALAMAND,
            swap_layers: false,
            use_res_net_palette: false,
            swap_hcrash_vlm: false,
            has_free_play_dip: true,
        },
        "hcrash" | "hcrashc" => GameProfile {
            board: BoardKind::HCrash,
            sound: SoundKind::Salamand { has_vlm: true, low_ym_gain: true },
            input: InputKind::HCrash,
            m68k_clock_hz: M68K_CLOCK_HCRASH,
            z80_clock_hz: Z80_CLOCK_SALAMAND,
            swap_layers: true,
            use_res_net_palette: false,
            swap_hcrash_vlm: true,
            has_free_play_dip: true,
        },
        "bubsys" => GameProfile {
            board: BoardKind::BubSys,
            sound: SoundKind::Gx400 { boost_k005289: false },
            input: InputKind::BubSys,
            m68k_clock_hz: M68K_CLOCK_FAST,
            z80_clock_hz: Z80_CLOCK_NEMESIS,
            swap_layers: false,
            use_res_net_palette: true,
            swap_hcrash_vlm: false,
            has_free_play_dip: true,
        },
        _ => GameProfile {
            board: BoardKind::Nemesis,
            sound: SoundKind::Nemesis { boost_k005289: false },
            input: InputKind::Nemesis,
            m68k_clock_hz: M68K_CLOCK_FAST,
            z80_clock_hz: Z80_CLOCK_NEMESIS,
            swap_layers: false,
            use_res_net_palette: true,
            swap_hcrash_vlm: false,
            has_free_play_dip: true,
        },
    }
}

/// Computes the 32-entry normalized GX400 resistor-network DAC lookup table
/// (`74LS09` open-collector pullup 1k ohm, ladder `{4700, 2400, 1200, 620, 300}`).
fn build_gx400_resnet_lut() -> [u8; 32] {
    const R_BITS: [f64; 5] = [4700.0, 2400.0, 1200.0, 620.0, 300.0];
    const R_PULL: f64 = 1000.0;
    let mut raw = [0.0f64; 32];
    for (i, slot) in raw.iter_mut().enumerate() {
        // Open-collector: a logic-0 bit pulls its resistor to ~0.1 V (sinks current);
        // a logic-1 bit floats high toward 5 V via the 1 kOhm pullup + emitter follower.
        let mut g_low = 0.0;
        let g_high = 1.0 / R_PULL;
        for (b, &r) in R_BITS.iter().enumerate() {
            if ((i >> b) & 1) == 0 {
                g_low += 1.0 / r;
            }
        }
        *slot = g_high / (g_high + g_low);
    }
    let black = raw[0];
    let scale = 255.0 / (raw[31] - black).max(1e-9);
    let mut lut = [0u8; 32];
    for (i, &v) in raw.iter().enumerate() {
        lut[i] = ((v - black) * scale + 0.5).clamp(0.0, 255.0) as u8;
    }
    lut
}

/// Shared hardware bus state for the 68000 main CPU, Z80 sound CPU, video, and audio chips.
struct NemesisState {
    profile: GameProfile,
    res_net_lut: [u8; 32],

    // Immutable ROM images.
    main_rom: Vec<u8>,
    main_data: Vec<u8>,
    diagnostic_rom: Vec<u8>,
    bubble_memory: Vec<u8>,
    audio_rom: Vec<u8>,
    k005289_prom0: [u8; 0x100],
    k005289_prom1: [u8; 0x100],
    k007232_rom: Vec<u8>,
    vlm_rom_view: Vec<u8>,

    // Whether maincpu bootloader was absent on GX400/BubSys and HLE mode is active.
    gx400_hle_boot: bool,
    bubsys_standalone_hle: bool,
    hle_boot_rom: Vec<u8>,

    // Main RAMs and video RAMs.
    work_ram: Vec<u8>,
    prog_ram: Vec<u8>,
    addon_ram: Vec<u8>,
    char_ram: Vec<u8>,
    vram: [Vec<u8>; 2],
    cram: [Vec<u8>; 2],
    spriteram: Vec<u8>,
    spriteram_extra: Vec<u8>,
    scroll_ram: Vec<u8>,
    palette: KonamiPalette,

    // Bubble System shared/control RAM.
    bubsys_shared_ram: Vec<u8>,
    bubsys_control_ram: [u16; 4],

    // Sound CPU RAMs.
    z80_ram: Vec<u8>,
    sound_shared_ram: Vec<u8>,
    voiceram: Vec<u8>,
    voiceram_dirty: bool,

    // Interrupt enables, pending lines, and latches.
    irq1_on: bool,
    irq2_on: bool,
    irq4_on: bool,
    irq1_pending: bool,
    irq2_pending: bool,
    irq4_pending: bool,
    irq5_pending: bool,
    flipx: bool,
    flipy: bool,
    flipscreen: bool,

    // Sound communication & control state.
    sound_latch: u8,
    sound_irq_clk: bool,
    sound_nmi_line: bool,
    z80_irq_pending: bool,
    z80_nmi_requested: bool,
    speech_offset: u32,
    ay1_addr: u8,
    ay2_addr: u8,

    // ADC0804 state (`citybomb` / `hcrash`).
    selected_ip: u8,
    adc_converting: bool,
    adc_complete_at: u64,
    adc_intr: bool,
    adc_result: u8,

    // Counters & audio catch-up state.
    scanline_counter: u16,
    frame_count: u64,
    z80_audio_cursor: u64,
    render_audio_now: bool,

    // Sound chip runners.
    ay1: AyRunner,
    ay2: AyRunner,
    k005289_ch0: K005289Runner,
    k005289_ch1: K005289Runner,
    ym2151: Ym2151Runner,
    opl: OplRunner,
    k007232: K007232Runner,
    k051649: K051649Runner,
    vlm: Vlm5030Runner,

    // Live input snapshot & racing control accumulators.
    in0: u8,
    in1: u8,
    in2: u8,
    in3: u8,
    dsw0: u8,
    dsw1: u8,
    test_port: u8,
    wheel_pos: u8,
    accel_val: u8,
    /// The two-position Gear Shift lever of the racers.
    gear: LowHigh,
    prev_coin1: bool,
    prev_coin2: bool,
    coin1_pulse: u8,
    coin2_pulse: u8,
    config: DriverConfig,
}

impl NemesisState {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let profile = profile_for_set(rom_set.desc.shortname);

        let main_rom = rom_set.region("maincpu").map(<[u8]>::to_vec).unwrap_or_default();
        let main_data = rom_set.region("maindata").map(<[u8]>::to_vec).unwrap_or_default();
        let diagnostic_rom = rom_set.region("diagnostic").map(<[u8]>::to_vec).unwrap_or_default();
        let bubble_memory = rom_set.region("bubblememory").map(<[u8]>::to_vec).unwrap_or_default();
        let audio_rom = rom_set.region("audiocpu").map(<[u8]>::to_vec).unwrap_or_default();
        let k007232_rom = rom_set.region("k007232").map(<[u8]>::to_vec).unwrap_or_default();

        let mut k005289_prom0 = [0u8; 0x100];
        let mut k005289_prom1 = [0u8; 0x100];
        if let Some(prom) = rom_set.region("k005289") {
            let n0 = prom.len().min(0x100);
            k005289_prom0[..n0].copy_from_slice(&prom[..n0]);
            if prom.len() > 0x100 {
                let n1 = (prom.len() - 0x100).min(0x100);
                k005289_prom1[..n1].copy_from_slice(&prom[0x100..0x100 + n1]);
            } else {
                k005289_prom1.copy_from_slice(&k005289_prom0);
            }
        }

        // Prepare VLM5030 ROM (with 0x4000 half-swap for hcrash/hcrashc to match MAME ROM_CONTINUE).
        let mut vlm_rom = rom_set.region("vlm").map(<[u8]>::to_vec).unwrap_or_default();
        if profile.swap_hcrash_vlm && vlm_rom.len() >= 0x8000 {
            let mut swapped = vec![0u8; 0x8000];
            swapped[..0x4000].copy_from_slice(&vlm_rom[0x4000..0x8000]);
            swapped[0x4000..0x8000].copy_from_slice(&vlm_rom[..0x4000]);
            vlm_rom = swapped;
        }

        // Build 64 KiB mirrored VLM5030 address space matching hardware address masking
        // (0x3FFF for Salamander/Hyper Crash ROM; 0x07FF for GX400 voice RAM).
        let mut vlm_rom_view = vec![0u8; 0x10000];
        if !vlm_rom.is_empty() {
            let mask_len = vlm_rom.len().min(0x4000);
            for chunk in vlm_rom_view.chunks_mut(mask_len) {
                let n = chunk.len();
                chunk.copy_from_slice(&vlm_rom[..n]);
            }
        }

        let maincpu_loaded = main_rom.iter().any(|&b| b != 0);
        let bubble_loaded = bubble_memory.iter().any(|&b| b != 0);
        let is_gx400_rom = matches!(
            profile.board,
            BoardKind::Gx400 | BoardKind::Gx400Gradius | BoardKind::Gx400Rf2
        );
        let gx400_hle_boot = is_gx400_rom && !maincpu_loaded;
        let bubsys_standalone_hle =
            profile.board == BoardKind::BubSys && (!maincpu_loaded || !bubble_loaded);

        let work_ram_size = match profile.board {
            BoardKind::HCrash => 0x4000,
            BoardKind::Nemesis
            | BoardKind::KonamiGt
            | BoardKind::Salamand
            | BoardKind::BlkPnthr
            | BoardKind::CityBomb
            | BoardKind::NyanPani => 0x8000,
            BoardKind::Gx400
            | BoardKind::Gx400Gradius
            | BoardKind::Gx400Rf2
            | BoardKind::BubSys => 0x4000,
        };

        let mut st = Self {
            profile,
            res_net_lut: build_gx400_resnet_lut(),
            main_rom,
            main_data,
            diagnostic_rom,
            bubble_memory,
            audio_rom,
            k005289_prom0,
            k005289_prom1,
            k007232_rom,
            vlm_rom_view,
            gx400_hle_boot,
            bubsys_standalone_hle,
            hle_boot_rom: vec![0u8; 0x1000],
            work_ram: vec![0u8; work_ram_size],
            prog_ram: vec![0u8; 0x10000],
            addon_ram: vec![0u8; 0x4000],
            char_ram: vec![0u8; 0x10000],
            vram: [vec![0u8; 0x1000], vec![0u8; 0x1000]],
            cram: [vec![0u8; 0x1000], vec![0u8; 0x1000]],
            spriteram: vec![0u8; 0x1000],
            spriteram_extra: vec![0u8; 0x1000],
            scroll_ram: vec![0u8; 0x2000],
            palette: KonamiPalette::new(2048, KonamiPalFormat::Xbgr555Be),
            bubsys_shared_ram: vec![0u8; 0x1000],
            bubsys_control_ram: [0; 4],
            z80_ram: vec![0u8; 0x800],
            sound_shared_ram: vec![0u8; 0x4000],
            voiceram: vec![0u8; 0x800],
            voiceram_dirty: true,
            irq1_on: false,
            irq2_on: false,
            irq4_on: false,
            irq1_pending: false,
            irq2_pending: false,
            irq4_pending: false,
            irq5_pending: false,
            flipx: false,
            flipy: false,
            flipscreen: false,
            sound_latch: 0,
            sound_irq_clk: false,
            sound_nmi_line: false,
            z80_irq_pending: false,
            z80_nmi_requested: false,
            speech_offset: 0,
            ay1_addr: 0,
            ay2_addr: 0,
            selected_ip: 0,
            adc_converting: false,
            adc_complete_at: 0,
            adc_intr: false,
            adc_result: 0x80,
            scanline_counter: 0,
            frame_count: 0,
            z80_audio_cursor: 0,
            render_audio_now: true,
            ay1: AyRunner::ay38910(AY_CLOCK_HZ),
            ay2: AyRunner::ay38910(AY_CLOCK_HZ),
            k005289_ch0: K005289Runner::new(SND_358_CLOCK_HZ),
            k005289_ch1: K005289Runner::new(SND_358_CLOCK_HZ),
            ym2151: Ym2151Runner::new(SND_358_CLOCK_HZ),
            opl: OplRunner::ym3812(SND_358_CLOCK_HZ),
            k007232: K007232Runner::new(SND_358_CLOCK_HZ),
            k051649: K051649Runner::new(SND_358_CLOCK_HZ),
            vlm: Vlm5030Runner::new(SND_358_CLOCK_HZ),
            in0: 0,
            in1: 0,
            in2: 0,
            in3: 0,
            dsw0: 0xFF,
            dsw1: 0xFF,
            test_port: 0xFF,
            wheel_pos: 0x80,
            accel_val: 0x00,
            gear: LowHigh::default(),
            prev_coin1: false,
            prev_coin2: false,
            coin1_pulse: 0,
            coin2_pulse: 0,
            config: *config,
        };
        st.update_dips();
        st.reset_memory_and_chips();
        Ok(st)
    }

    /// Resets volatile RAMs, latches, sound chips, and performs Bubble System HLE setup if active.
    fn reset_memory_and_chips(&mut self) {
        self.work_ram.fill(0);
        self.prog_ram.fill(0);
        self.addon_ram.fill(0);
        self.char_ram.fill(0);
        self.vram[0].fill(0);
        self.vram[1].fill(0);
        self.cram[0].fill(0);
        self.cram[1].fill(0);
        self.spriteram.fill(0);
        self.spriteram_extra.fill(0);
        self.scroll_ram.fill(0);
        self.palette.reset();
        self.bubsys_shared_ram.fill(0);
        self.bubsys_control_ram = [0; 4];
        self.z80_ram.fill(0);
        self.sound_shared_ram.fill(0);
        self.voiceram.fill(0);
        self.voiceram_dirty = true;

        self.irq1_on = false;
        self.irq2_on = false;
        self.irq4_on = false;
        self.irq1_pending = false;
        self.irq2_pending = false;
        self.irq4_pending = false;
        self.irq5_pending = false;
        self.flipx = false;
        self.flipy = false;
        self.flipscreen = false;

        self.sound_latch = 0;
        self.sound_irq_clk = false;
        self.sound_nmi_line = false;
        self.z80_irq_pending = false;
        self.z80_nmi_requested = false;
        self.speech_offset = 0;
        self.ay1_addr = 0;
        self.ay2_addr = 0;

        self.selected_ip = 0;
        self.adc_converting = false;
        self.adc_complete_at = 0;
        self.adc_intr = false;
        self.adc_result = 0x80;

        self.scanline_counter = 0;
        self.frame_count = 0;
        self.z80_audio_cursor = 0;

        self.ay1.reset();
        self.ay2.reset();
        self.k005289_ch0.reset();
        self.k005289_ch1.reset();
        self.ym2151.reset();
        self.opl.reset();
        self.k007232.reset();
        self.k051649.reset();
        self.vlm.reset();

        self.wheel_pos = match self.profile.input {
            InputKind::KonamiGt | InputKind::Rf2 => 0x00,
            _ => 0x80,
        };
        self.accel_val = 0;
        self.gear.reset();
        self.prev_coin1 = false;
        self.prev_coin2 = false;
        self.coin1_pulse = 0;
        self.coin2_pulse = 0;

        // Bubble System hardware init when boot.bin is present.
        if self.profile.board == BoardKind::BubSys && !self.bubsys_standalone_hle {
            let n = self.main_rom.len().min(0x1E0);
            self.bubsys_shared_ram[..n].copy_from_slice(&self.main_rom[..n]);
            self.bubsys_control_ram[3] = 0x0240;
        }

        // Clean-room GX400 Bubble System HLE upload when 400-a04/400-a06 bootloader is absent.
        if self.gx400_hle_boot {
            self.init_gx400_hle_boot();
        }
    }

    /// Clean-room Bubble System / GX400 HLE bootstrap when the optional `400-a04`/`400-a06`
    /// bootloader ROM is omitted.
    ///
    /// Uploads the program, graphics, and sound segments from `maindata` (`0x80000`) into
    /// Program RAM (`0x10000..=0x1FFFF`), Char RAM (`0x30000..=0x3FFFF`), and shared sound RAM
    /// (`0x20000..=0x27FFF` low bytes), and synthesizes a clean-room 68000 exception vector
    /// trampoline table at `0x000000..=0x0003FF`.
    fn init_gx400_hle_boot(&mut self) {
        self.hle_boot_rom.fill(0);

        if self.main_data.is_empty() {
            // Minimal safe STOP loop if maindata is also empty.
            let ssp = 0x0001_FF00u32;
            let pc = 0x0000_0200u32;
            self.hle_boot_rom[0..4].copy_from_slice(&ssp.to_be_bytes());
            self.hle_boot_rom[4..8].copy_from_slice(&pc.to_be_bytes());
            // 0x0200: BRA.S -2 (0x60FE)
            self.hle_boot_rom[0x200] = 0x60;
            self.hle_boot_rom[0x201] = 0xFE;
            return;
        }

        // Copy primary program segment into Program RAM (0x10000..=0x1FFFF).
        let prog_len = self.main_data.len().min(0x10000);
        self.prog_ram[..prog_len].copy_from_slice(&self.main_data[..prog_len]);

        // Copy character graphics segment into Char RAM (0x30000..=0x3FFFF).
        if self.main_data.len() > 0x10000 {
            let chr_len = (self.main_data.len() - 0x10000).min(0x10000);
            self.char_ram[..chr_len].copy_from_slice(&self.main_data[0x10000..0x10000 + chr_len]);
        }

        // Copy audio segment into shared sound RAM (0x20000..=0x27FFF low bytes / Z80 0x4000..0x7FFF).
        if self.main_data.len() > 0x20000 {
            let snd_len = (self.main_data.len() - 0x20000).min(0x4000);
            self.sound_shared_ram[..snd_len]
                .copy_from_slice(&self.main_data[0x20000..0x20000 + snd_len]);
        }

        // Inspect maindata header for embedded 68000 reset SSP/PC vectors, or fall back to
        // standard GX400 Program RAM entry (0x010000).
        let (ssp, entry_pc) = if self.main_data.len() >= 8 {
            let cand_ssp = u32::from_be_bytes([
                self.main_data[0],
                self.main_data[1],
                self.main_data[2],
                self.main_data[3],
            ]);
            let cand_pc = u32::from_be_bytes([
                self.main_data[4],
                self.main_data[5],
                self.main_data[6],
                self.main_data[7],
            ]);
            let ssp_ok = (0x010000..=0x074000).contains(&cand_ssp) && (cand_ssp & 1) == 0;
            let pc_ok = (0x010000..=0x0BFFFF).contains(&cand_pc) && (cand_pc & 1) == 0;
            if ssp_ok && pc_ok {
                (cand_ssp, cand_pc)
            } else {
                let default_ssp =
                    if self.profile.board == BoardKind::Gx400Gradius { 0x073FF0 } else { 0x01FF00 };
                (default_ssp, 0x010000)
            }
        } else {
            (0x01FF00, 0x010000)
        };

        // Populate 68000 vectors: reset SSP/PC plus safe RTE stub at 0x000200 for all exceptions,
        // and forward autovectors 25/26/28 (IPL 1/2/4) if maindata provided valid handlers.
        self.hle_boot_rom[0..4].copy_from_slice(&ssp.to_be_bytes());
        self.hle_boot_rom[4..8].copy_from_slice(&entry_pc.to_be_bytes());
        let rte_stub: u32 = 0x0000_0200;
        for vec_idx in 2..64usize {
            let off = vec_idx * 4;
            let mut target = rte_stub;
            if self.main_data.len() >= off + 4 {
                let cand = u32::from_be_bytes([
                    self.main_data[off],
                    self.main_data[off + 1],
                    self.main_data[off + 2],
                    self.main_data[off + 3],
                ]);
                if (0x010000..=0x0BFFFF).contains(&cand) && (cand & 1) == 0 {
                    target = cand;
                }
            }
            self.hle_boot_rom[off..off + 4].copy_from_slice(&target.to_be_bytes());
        }
        // 0x0200: RTE (0x4E73)
        self.hle_boot_rom[0x200] = 0x4E;
        self.hle_boot_rom[0x201] = 0x73;
    }

    /// Rebuilds the 2048-entry GX400 resistor-network RGBA table from raw palette RAM.
    fn rebuild_gx400_palette(&mut self) {
        let lut = self.res_net_lut;
        for idx in 0..self.palette.rgba.len() {
            let base = idx * 2;
            let word = u16::from_be_bytes([self.palette.ram[base], self.palette.ram[base + 1]]);
            let r = lut[(word & 0x1F) as usize];
            let g = lut[((word >> 5) & 0x1F) as usize];
            let b = lut[((word >> 10) & 0x1F) as usize];
            self.palette.rgba[idx] = [r, g, b, 0xFF];
        }
    }

    /// Writes one byte to the 16-bit big-endian GX400 palette RAM (`0x05A000..=0x05AFFF`).
    #[inline]
    fn write_gx400_palette_u8(&mut self, offset: usize, val: u8) {
        if offset >= self.palette.ram.len() {
            return;
        }
        self.palette.ram[offset] = val;
        let idx = offset >> 1;
        let base = idx << 1;
        let word = u16::from_be_bytes([self.palette.ram[base], self.palette.ram[base + 1]]);
        let r = self.res_net_lut[(word & 0x1F) as usize];
        let g = self.res_net_lut[((word >> 5) & 0x1F) as usize];
        let b = self.res_net_lut[((word >> 10) & 0x1F) as usize];
        self.palette.rgba[idx] = [r, g, b, 0xFF];
    }

    /// Recomputes `dsw0`, `dsw1`, and base `test_port` from `self.config`.
    fn update_dips(&mut self) {
        let diff_60 = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Default | Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        let diff_30 = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x30,
            Difficulty::Default | Difficulty::Normal => 0x20,
            Difficulty::Hard => 0x10,
            Difficulty::Hardest => 0x00,
        };

        self.dsw0 =
            if self.config.free_play && self.profile.has_free_play_dip { 0xF0 } else { 0xFF };

        self.dsw1 = match self.profile.input {
            InputKind::Nemesis => 0x1B | diff_60,
            InputKind::NemesisUk => 0x1A | diff_60,
            InputKind::KonamiGt | InputKind::Rf2 => 0x4F | diff_30,
            InputKind::TwinBee => 0x16 | diff_60,
            InputKind::Gradius => 0x13 | diff_60,
            InputKind::GWarrior => 0x1D | diff_60,
            InputKind::Salamand => 0x02 | diff_60,
            InputKind::LifefrceJ => 0x1B | diff_60,
            InputKind::BlkPnthr => 0x13 | diff_60,
            InputKind::CityBomb => 0x13 | diff_60,
            InputKind::NyanPani => 0x02 | diff_60,
            InputKind::HCrash => 0x1E | diff_60,
            InputKind::BubSys => 0x1F | diff_60,
        };

        self.test_port = match self.profile.input {
            InputKind::TwinBee | InputKind::GWarrior | InputKind::BubSys => 0xFD,
            InputKind::HCrash => 0x0F,
            _ => 0xFF,
        };
    }

    /// Samples all digital, analog, and DIP input ports for the current frame.
    fn sample_inputs(&mut self, input: &FrameInput) {
        let p1 = read_pad_with_stick(input, 0);
        let p2 = read_pad_with_stick(input, 1);
        let service_mode = input.service_active || p1.has(ArcadePad::TEST);

        // Edge-triggered coin impulse (2 frames) for boards with PORT_IMPULSE(1).
        let c1 = p1.has(ArcadePad::COIN);
        let c2 = p2.has(ArcadePad::COIN);
        if c1 && !self.prev_coin1 {
            self.coin1_pulse = 2;
        }
        if c2 && !self.prev_coin2 {
            self.coin2_pulse = 2;
        }
        self.prev_coin1 = c1;
        self.prev_coin2 = c2;
        let c1_imp = self.coin1_pulse > 0;
        let c2_imp = self.coin2_pulse > 0;
        if self.coin1_pulse > 0 {
            self.coin1_pulse -= 1;
        }
        if self.coin2_pulse > 0 {
            self.coin2_pulse -= 1;
        }

        // The driving layout for the racers: Konami GT's 360-degree wheel turns as far as the
        // stick is pushed; the Gear Shift is a Low/High lever.
        let drive = Drive::read(input, 0);
        self.gear.step(drive);
        let axis_x = input.drive.steer(input.axes[0][0]);
        match self.profile.input {
            InputKind::KonamiGt | InputKind::Rf2 => {
                if axis_x != 0 {
                    let delta = (i32::from(axis_x) * 5) / 32767;
                    self.wheel_pos = (i32::from(self.wheel_pos) + delta) as u8;
                } else if p1.has(ArcadePad::LEFT) {
                    self.wheel_pos = self.wheel_pos.wrapping_sub(3);
                } else if p1.has(ArcadePad::RIGHT) {
                    self.wheel_pos = self.wheel_pos.wrapping_add(3);
                }
                self.in3 = (if drive.brake_on() { 0x20 } else { 0 })
                    | (if drive.gas_on() { 0x40 } else { 0 });
            }
            InputKind::CityBomb => {
                if axis_x != 0 {
                    let mapped = ((i32::from(axis_x) + 32768) >> 8).clamp(0, 255) as u8;
                    self.wheel_pos = mapped;
                } else if p1.has(ArcadePad::LEFT) {
                    self.wheel_pos = self.wheel_pos.saturating_sub(6);
                } else if p1.has(ArcadePad::RIGHT) {
                    self.wheel_pos = self.wheel_pos.saturating_add(6);
                } else if self.wheel_pos < 0x80 {
                    self.wheel_pos = (self.wheel_pos + 4).min(0x80);
                } else if self.wheel_pos > 0x80 {
                    self.wheel_pos = self.wheel_pos.saturating_sub(4).max(0x80);
                }
                self.accel_val = if p1.has(ArcadePad::BTN1) { 0xFF } else { 0x00 };
            }
            InputKind::HCrash => {
                if axis_x != 0 {
                    let mapped = ((i32::from(axis_x) + 32768) >> 8).clamp(0, 255) as u8;
                    self.wheel_pos = mapped;
                } else if p1.has(ArcadePad::LEFT) {
                    self.wheel_pos = self.wheel_pos.saturating_sub(5);
                } else if p1.has(ArcadePad::RIGHT) {
                    self.wheel_pos = self.wheel_pos.saturating_add(5);
                } else if self.wheel_pos < 0x80 {
                    self.wheel_pos = (self.wheel_pos + 4).min(0x80);
                } else if self.wheel_pos > 0x80 {
                    self.wheel_pos = self.wheel_pos.saturating_sub(4).max(0x80);
                }
                self.accel_val = drive.gas_in(0x00, 0x80);
                self.in3 = 0;
            }
            _ => {}
        }

        self.update_dips();
        if service_mode
            && matches!(
                self.profile.input,
                InputKind::Nemesis
                    | InputKind::NemesisUk
                    | InputKind::KonamiGt
                    | InputKind::Rf2
                    | InputKind::TwinBee
                    | InputKind::Gradius
                    | InputKind::GWarrior
                    | InputKind::HCrash
                    | InputKind::BubSys
            )
        {
            self.test_port &= !0x04;
        }

        match self.profile.input {
            InputKind::Nemesis | InputKind::NemesisUk => {
                self.in0 = (if c1 { 0x01 } else { 0 })
                    | (if c2 { 0x02 } else { 0 })
                    | (if p1.has(ArcadePad::SERVICE) { 0x04 } else { 0 })
                    | (if p1.has(ArcadePad::START) { 0x08 } else { 0 })
                    | (if p2.has(ArcadePad::START) { 0x10 } else { 0 });
                self.in1 = Self::pack_pad_active_high_b132(p1);
                self.in2 = Self::pack_pad_active_high_b132(p2);
            }
            InputKind::KonamiGt => {
                self.in0 = (if c1_imp { 0x01 } else { 0 })
                    | (if c2_imp { 0x02 } else { 0 })
                    | (if p1.has(ArcadePad::SERVICE) { 0x04 } else { 0 });
                self.in1 = if self.gear.high() { 0x10 } else { 0x00 };
                self.in2 = 0x00;
            }
            InputKind::Rf2 => {
                // Bit 5 is IP_ACTIVE_HIGH unknown (must stay 0); coin/service active-low.
                let mut v = 0xDFu8;
                if c1_imp {
                    v &= !0x01;
                }
                if c2_imp {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::SERVICE) {
                    v &= !0x04;
                }
                self.in0 = v;
                self.in1 = if p1.has(ArcadePad::BTN3) { 0x8F } else { 0xFF };
                self.in2 = 0xFF;
            }
            InputKind::Gradius | InputKind::BubSys => {
                self.in0 = Self::pack_sys_active_low(p1, p2, c1, c2);
                self.in1 = Self::pack_pad_active_low_b132(p1);
                self.in2 = Self::pack_pad_active_low_b132(p2);
            }
            InputKind::TwinBee => {
                self.in0 = Self::pack_sys_active_low(p1, p2, c1, c2);
                self.in1 = Self::pack_pad_active_low_b12(p1);
                self.in2 = Self::pack_pad_active_low_b12(p2);
            }
            InputKind::GWarrior => {
                self.in0 = Self::pack_sys_active_low(p1, p2, c1, c2);
                self.in1 = Self::pack_pad_active_low_b123(p1);
                self.in2 = Self::pack_pad_active_low_b123(p2);
            }
            InputKind::Salamand => {
                let mut v0 = 0xE0u8; // Flip Off (0x20), unused (0x40), Service Off (0x80)
                if service_mode {
                    v0 &= !0x80;
                }
                if c1_imp {
                    v0 |= 0x01;
                }
                if c2_imp {
                    v0 |= 0x02;
                }
                if p1.has(ArcadePad::SERVICE) {
                    v0 |= 0x04;
                }
                if p1.has(ArcadePad::START) {
                    v0 |= 0x08;
                }
                if p2.has(ArcadePad::START) {
                    v0 |= 0x10;
                }
                self.in0 = v0;
                self.in1 = Self::pack_pad_active_high_b12(p1); // bit 7 = 0 (Upright)
                self.in2 = Self::pack_pad_active_high_b12(p2);
            }
            InputKind::LifefrceJ => {
                let mut v0 = 0xE0u8;
                if service_mode {
                    v0 &= !0x80;
                }
                if c1_imp {
                    v0 |= 0x01;
                }
                if c2_imp {
                    v0 |= 0x02;
                }
                if p1.has(ArcadePad::SERVICE) {
                    v0 |= 0x04;
                }
                if p1.has(ArcadePad::START) {
                    v0 |= 0x08;
                }
                if p2.has(ArcadePad::START) {
                    v0 |= 0x10;
                }
                self.in0 = v0;
                self.in1 = Self::pack_pad_active_high_b123(p1);
                self.in2 = Self::pack_pad_active_high_b123(p2);
            }
            InputKind::BlkPnthr => {
                let mut v0 = 0xA0u8; // Flip Off (0x20), Continue 2 Areas (0x80)
                if c1_imp {
                    v0 |= 0x01;
                }
                if c2_imp {
                    v0 |= 0x02;
                }
                if p1.has(ArcadePad::SERVICE) {
                    v0 |= 0x04;
                }
                if p1.has(ArcadePad::START) {
                    v0 |= 0x08;
                }
                if p2.has(ArcadePad::START) {
                    v0 |= 0x10;
                }
                self.in0 = v0;
                let mut v1 = Self::pack_pad_active_high_b12(p1) | 0x80; // bit 7 = Service active-low
                if service_mode {
                    v1 &= !0x80;
                }
                self.in1 = v1;
                self.in2 = Self::pack_pad_active_high_b12(p2);
            }
            InputKind::CityBomb => {
                // IN0: bits 0..4 active-low sys, bit 5 = 0 (Flip Off), bit 6 = 1 (Single), bit 7 = Service active-low.
                let mut v0 = (Self::pack_sys_active_low(p1, p2, c1, c2) & 0x1F) | 0xC0;
                if service_mode {
                    v0 &= !0x80;
                }
                self.in0 = v0;
                // IN1: bits 0..6 active-low P1, bit 7 = 1 (Joystick).
                self.in1 = Self::pack_pad_active_low_b123(p1) | 0x80;
                // IN2: bits 0..6 active-low P2, bit 7 = ADC INTR (merged on read).
                self.in2 = Self::pack_pad_active_low_b123(p2) & 0x7F;
            }
            InputKind::NyanPani => {
                let mut v0 = Self::pack_sys_active_low(p1, p2, c1, c2);
                if service_mode {
                    v0 &= !0x80;
                }
                self.in0 = v0;
                self.in1 = Self::pack_pad_active_low_b123(p1);
                self.in2 = Self::pack_pad_active_low_b123(p2);
            }
            InputKind::HCrash => {
                let mut v0 = 0x00u8;
                if p1.has(ArcadePad::SERVICE) {
                    v0 |= 0x04;
                }
                if p1.has(ArcadePad::START) {
                    v0 |= 0x08;
                }
                if c1_imp {
                    v0 |= 0x10;
                }
                if c2_imp {
                    v0 |= 0x20;
                }
                self.in0 = v0;
                // IN1: bit 3 = Brake, bit 4 = Gear (the WEC Le Mans 24 cabinet's Low/High lever),
                // bit 5 MUST be 0, bit 6 = ADC INTR (merged on read).
                let mut v1 = 0x00u8;
                if drive.brake_on() {
                    v1 |= 0x08;
                }
                if self.gear.high() {
                    v1 |= 0x10;
                }
                self.in1 = v1;
                self.in2 = 0xFF;
            }
        }
    }

    #[inline]
    fn pack_sys_active_low(p1: ArcadePad, p2: ArcadePad, c1: bool, c2: bool) -> u8 {
        let mut v = 0xFFu8;
        if c1 {
            v &= !0x01;
        }
        if c2 {
            v &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x08;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x10;
        }
        v
    }

    #[inline]
    fn pack_pad_active_high_b12(p: ArcadePad) -> u8 {
        (if p.has(ArcadePad::LEFT) { 0x01 } else { 0 })
            | (if p.has(ArcadePad::RIGHT) { 0x02 } else { 0 })
            | (if p.has(ArcadePad::UP) { 0x04 } else { 0 })
            | (if p.has(ArcadePad::DOWN) { 0x08 } else { 0 })
            | (if p.has(ArcadePad::BTN1) { 0x10 } else { 0 })
            | (if p.has(ArcadePad::BTN2) { 0x20 } else { 0 })
    }

    #[inline]
    fn pack_pad_active_high_b123(p: ArcadePad) -> u8 {
        Self::pack_pad_active_high_b12(p) | (if p.has(ArcadePad::BTN3) { 0x40 } else { 0 })
    }

    #[inline]
    fn pack_pad_active_high_b132(p: ArcadePad) -> u8 {
        (if p.has(ArcadePad::LEFT) { 0x01 } else { 0 })
            | (if p.has(ArcadePad::RIGHT) { 0x02 } else { 0 })
            | (if p.has(ArcadePad::UP) { 0x04 } else { 0 })
            | (if p.has(ArcadePad::DOWN) { 0x08 } else { 0 })
            | (if p.has(ArcadePad::BTN1) { 0x10 } else { 0 })
            | (if p.has(ArcadePad::BTN3) { 0x20 } else { 0 })
            | (if p.has(ArcadePad::BTN2) { 0x40 } else { 0 })
    }

    #[inline]
    fn pack_pad_active_low_b12(p: ArcadePad) -> u8 {
        !Self::pack_pad_active_high_b12(p)
    }

    #[inline]
    fn pack_pad_active_low_b123(p: ArcadePad) -> u8 {
        !Self::pack_pad_active_high_b123(p)
    }

    #[inline]
    fn pack_pad_active_low_b132(p: ArcadePad) -> u8 {
        !Self::pack_pad_active_high_b132(p)
    }

    #[inline]
    fn konamigt_input_word(&self) -> u16 {
        let mut ret = u16::from(self.wheel_pos & 0x7F);
        if (self.in3 & 0x20) != 0 {
            ret |= 0x0300;
        }
        if (self.in3 & 0x40) != 0 {
            ret |= 0xF000;
        }
        ret
    }

    #[inline]
    fn selected_ip_read(&self) -> u8 {
        match self.selected_ip & 0x0F {
            0x00 | 0x0C => self.accel_val,
            0x01 | 0x0D => self.wheel_pos,
            _ => 0xFF,
        }
    }

    #[inline]
    fn poll_adc(&mut self, at: u64) {
        if self.adc_converting && at >= self.adc_complete_at {
            self.adc_converting = false;
            self.adc_result = self.selected_ip_read();
            self.adc_intr = true;
        }
    }

    #[inline]
    fn adc_read(&mut self, at: u64) -> u8 {
        self.poll_adc(at);
        self.adc_intr = false;
        self.adc_result
    }

    #[inline]
    fn adc_write(&mut self, at: u64) {
        self.adc_intr = false;
        self.adc_converting = true;
        // ~74 ADC cycles (~115 us), ~710-1060 68000 cycles.
        let delay = if self.profile.board == BoardKind::HCrash { 710 } else { 1000 };
        self.adc_complete_at = at.saturating_add(delay);
    }

    #[inline]
    fn irq1_enable_w(&mut self, on: bool) {
        self.irq1_on = on;
        if !on {
            self.irq1_pending = false;
        }
    }

    #[inline]
    fn irq2_enable_w(&mut self, on: bool) {
        self.irq2_on = on;
        if !on {
            self.irq2_pending = false;
        }
    }

    #[inline]
    fn irq4_enable_w(&mut self, on: bool) {
        self.irq4_on = on;
        if !on {
            self.irq4_pending = false;
        }
    }

    #[inline]
    fn gfx_flipx_w(&mut self, on: bool) {
        self.flipx = on;
        self.flipscreen = on;
    }

    #[inline]
    fn gfx_flipy_w(&mut self, on: bool) {
        self.flipy = on;
    }

    #[inline]
    fn sound_irq_w(&mut self, state: bool) {
        if state && !self.sound_irq_clk {
            self.z80_irq_pending = true;
        }
        self.sound_irq_clk = state;
    }

    #[inline]
    fn sound_nmi_w(&mut self, state: bool) {
        if state && !self.sound_nmi_line {
            self.z80_nmi_requested = true;
        }
        self.sound_nmi_line = state;
    }

    /// Writes one bit to the 74LS259 `outlatch` (even bytes at `0x05E000..=0x05E00F`).
    fn write_ls259_outlatch(&mut self, bit: usize, state: bool) {
        match (self.profile.board, bit) {
            (_, 2) => self.sound_irq_w(state),
            (BoardKind::BubSys, 4) => self.sound_nmi_w(state),
            (
                BoardKind::Gx400
                | BoardKind::Gx400Gradius
                | BoardKind::Gx400Rf2
                | BoardKind::BubSys,
                7,
            ) => self.irq4_enable_w(state),
            _ => {}
        }
    }

    /// Writes one bit to the 74LS259 `intlatch` (odd bytes at `0x05E000..=0x05E00F`).
    fn write_ls259_intlatch(&mut self, bit: usize, state: bool) {
        match (self.profile.board, bit) {
            (BoardKind::Nemesis, 0) => self.irq1_enable_w(state),
            (
                BoardKind::KonamiGt
                | BoardKind::Gx400
                | BoardKind::Gx400Gradius
                | BoardKind::Gx400Rf2
                | BoardKind::BubSys,
                0,
            ) => self.irq2_enable_w(state),
            (
                BoardKind::KonamiGt
                | BoardKind::Gx400
                | BoardKind::Gx400Gradius
                | BoardKind::Gx400Rf2
                | BoardKind::BubSys,
                1,
            ) => self.irq1_enable_w(state),
            (_, 2) => self.gfx_flipx_w(state),
            (_, 3) => self.gfx_flipy_w(state),
            _ => {}
        }
    }

    #[inline]
    fn salamand_intlatch_w(&mut self, data: u8) {
        self.irq1_enable_w((data & 0x01) != 0);
        self.irq2_enable_w((data & 0x02) != 0);
        self.gfx_flipx_w((data & 0x04) != 0);
        self.gfx_flipy_w((data & 0x08) != 0);
    }

    #[inline]
    fn blkpnthr_intlatch_w(&mut self, data: u8) {
        // IRQ1 and IRQ2 bits are swapped on Black Panther and Hyper Crash.
        self.irq2_enable_w((data & 0x01) != 0);
        self.irq1_enable_w((data & 0x02) != 0);
        self.gfx_flipx_w((data & 0x04) != 0);
        self.gfx_flipy_w((data & 0x08) != 0);
    }

    #[inline]
    fn salamand_outlatch_w(&mut self, data: u8) {
        self.sound_irq_w((data & 0x08) != 0);
    }

    #[inline]
    fn citybomb_outlatch_w(&mut self, data: u8) {
        self.salamand_outlatch_w(data);
        self.selected_ip = ((!data) >> 4) & 0x01;
    }

    /// Handles Bubble System `005297` controller register writes (`0x040000..=0x040007`).
    fn bubsys_005297_write_word(&mut self, word_off: usize, val: u16, mask: u16) {
        if word_off >= 4 {
            return;
        }
        self.bubsys_control_ram[word_off] =
            (self.bubsys_control_ram[word_off] & !mask) | (val & mask);
        if word_off == 1 {
            if self.bubsys_control_ram[1] == 1 {
                let page = usize::from(self.bubsys_control_ram[0] & 0x07FF);
                let src_base = page * 0x90;
                if src_base + 0x82 <= self.bubble_memory.len() {
                    self.bubsys_shared_ram[0xF00..0xF80]
                        .copy_from_slice(&self.bubble_memory[src_base..src_base + 0x80]);
                    let lo = u16::from(self.bubble_memory[src_base + 0x80]);
                    let hi = u16::from(self.bubble_memory[src_base + 0x81]);
                    self.bubsys_control_ram[0] = lo | (hi << 8);
                    self.irq5_pending = true;
                }
            }
        } else {
            self.irq5_pending = false;
        }
    }

    #[inline]
    fn pending_ipl(&self) -> u8 {
        if self.irq5_pending {
            5
        } else if self.irq4_pending {
            4
        } else if self.irq2_pending {
            2
        } else if self.irq1_pending {
            1
        } else {
            0
        }
    }

    /// Rebuilds the mirrored 64 KiB VLM5030 voice RAM view when `voiceram` has changed.
    fn sync_gx400_voiceram_view(&mut self) {
        if !self.voiceram_dirty {
            return;
        }
        self.voiceram_dirty = false;
        for chunk in self.vlm_rom_view.chunks_mut(0x800) {
            chunk.copy_from_slice(&self.voiceram);
        }
    }

    /// Advances active sound chips up to Z80 cycle `target_z80_cycle`.
    fn catch_up_audio(&mut self, target_z80_cycle: u64) {
        if target_z80_cycle <= self.z80_audio_cursor {
            return;
        }
        let delta_z80 = (target_z80_cycle - self.z80_audio_cursor) as f64;
        self.z80_audio_cursor = target_z80_cycle;
        let render = self.render_audio_now;

        match self.profile.sound {
            SoundKind::Nemesis { .. } => {
                // Z80 = 14.31818/8 MHz, AY = Z80 clock, K005289 = 2x Z80 clock.
                self.ay1.advance(delta_z80, render);
                self.ay2.advance(delta_z80, render);
                let k_clks = delta_z80 * 2.0;
                self.k005289_ch0.advance(k_clks, &self.k005289_prom0, render);
                self.k005289_ch1.advance(k_clks, &self.k005289_prom1, render);
            }
            SoundKind::Gx400 { .. } => {
                self.ay1.advance(delta_z80, render);
                self.ay2.advance(delta_z80, render);
                let k_clks = delta_z80 * 2.0;
                self.k005289_ch0.advance(k_clks, &self.k005289_prom0, render);
                self.k005289_ch1.advance(k_clks, &self.k005289_prom1, render);
                self.sync_gx400_voiceram_view();
                let elapsed_sec = delta_z80 / self.profile.z80_clock_hz;
                self.vlm.advance_seconds(elapsed_sec, &self.vlm_rom_view, render);
            }
            SoundKind::Salamand { has_vlm, .. } => {
                // Z80, YM2151, K007232, VLM5030 all run at 3.579545 MHz.
                self.ym2151.advance(delta_z80, render);
                self.k007232.advance(delta_z80, &self.k007232_rom, render);
                if has_vlm {
                    let elapsed_sec = delta_z80 / self.profile.z80_clock_hz;
                    self.vlm.advance_seconds(elapsed_sec, &self.vlm_rom_view, render);
                }
            }
            SoundKind::CityBomb => {
                self.opl.advance(delta_z80, render);
                self.k051649.advance(delta_z80, render);
                self.k007232.advance(delta_z80, &self.k007232_rom, render);
            }
        }
    }

    // -----------------------------------------------------------------------
    // 68000 bus helpers
    // -----------------------------------------------------------------------

    #[inline]
    fn read_gx400_video_u8(&self, off: usize) -> u8 {
        match off {
            0x0000..=0x1FFF => self.scroll_ram[off],
            0x2000..=0x2FFF => self.vram[0][off - 0x2000],
            0x3000..=0x3FFF => self.vram[1][off - 0x3000],
            0x4000..=0x4FFF => self.cram[0][off - 0x4000],
            0x5000..=0x5FFF => self.cram[1][off - 0x5000],
            0x6000..=0x6FFF => self.spriteram[off - 0x6000],
            0x7000..=0x7FFF => self.spriteram_extra[off - 0x7000],
            0xA000..=0xAFFF => self.palette.read_u8(off - 0xA000),
            _ => 0x00,
        }
    }

    #[inline]
    fn write_gx400_video_u8(&mut self, off: usize, val: u8) {
        match off {
            0x0000..=0x1FFF => self.scroll_ram[off] = val,
            0x2000..=0x2FFF => self.vram[0][off - 0x2000] = val,
            0x3000..=0x3FFF => self.vram[1][off - 0x3000] = val,
            0x4000..=0x4FFF => self.cram[0][off - 0x4000] = val,
            0x5000..=0x5FFF => self.cram[1][off - 0x5000] = val,
            0x6000..=0x6FFF => self.spriteram[off - 0x6000] = val,
            0x7000..=0x7FFF => self.spriteram_extra[off - 0x7000] = val,
            0xA000..=0xAFFF => self.write_gx400_palette_u8(off - 0xA000, val),
            _ => {}
        }
    }

    #[inline]
    fn read_port_u8(port_val: u8, addr: u32) -> u8 {
        if (addr & 1) == 1 { port_val } else { 0x00 }
    }

    fn m68k_read_u8(&mut self, addr: u32, at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        match self.profile.board {
            BoardKind::Nemesis | BoardKind::KonamiGt => match a {
                0x000000..=0x03FFFF => self.main_rom.get(a as usize).copied().unwrap_or(0xFF),
                0x040000..=0x04FFFF => self.char_ram[(a - 0x040000) as usize],
                0x050000..=0x05AFFF => self.read_gx400_video_u8((a - 0x050000) as usize),
                0x05C400..=0x05C401 => Self::read_port_u8(self.dsw0, a),
                0x05C402..=0x05C403 => Self::read_port_u8(self.dsw1, a),
                0x05CC00..=0x05CC01 => Self::read_port_u8(self.in0, a),
                0x05CC02..=0x05CC03 => Self::read_port_u8(self.in1, a),
                0x05CC04..=0x05CC05 => Self::read_port_u8(self.in2, a),
                0x05CC06..=0x05CC07 => Self::read_port_u8(self.test_port, a),
                0x060000..=0x067FFF => self.work_ram[(a - 0x060000) as usize],
                0x070000..=0x070001 if self.profile.board == BoardKind::KonamiGt => {
                    let w = self.konamigt_input_word();
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                _ => 0x00,
            },
            BoardKind::Gx400 | BoardKind::Gx400Gradius | BoardKind::Gx400Rf2 => match a {
                0x000000..=0x00FFFF => {
                    if self.gx400_hle_boot {
                        self.hle_boot_rom.get(a as usize).copied().unwrap_or(0x00)
                    } else {
                        self.main_rom.get(a as usize).copied().unwrap_or(0xFF)
                    }
                }
                0x010000..=0x01FFFF => self.prog_ram[(a - 0x010000) as usize],
                0x020000..=0x027FFF => {
                    if (a & 1) == 1 {
                        self.sound_shared_ram[((a - 0x020000) >> 1) as usize]
                    } else {
                        0x00
                    }
                }
                0x030000..=0x03FFFF => self.char_ram[(a - 0x030000) as usize],
                0x050000..=0x05AFFF => self.read_gx400_video_u8((a - 0x050000) as usize),
                0x05C402..=0x05C403 => Self::read_port_u8(self.dsw0, a),
                0x05C404..=0x05C405 => Self::read_port_u8(self.dsw1, a),
                0x05C406..=0x05C407 => Self::read_port_u8(self.test_port, a),
                0x05CC00..=0x05CC01 => Self::read_port_u8(self.in0, a),
                0x05CC02..=0x05CC03 => Self::read_port_u8(self.in1, a),
                0x05CC04..=0x05CC05 => Self::read_port_u8(self.in2, a),
                0x070000..=0x073FFF if self.profile.board == BoardKind::Gx400Gradius => {
                    self.addon_ram[(a - 0x070000) as usize]
                }
                0x070000..=0x070001 if self.profile.board == BoardKind::Gx400Rf2 => {
                    let w = self.konamigt_input_word();
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x080000..=0x0BFFFF => {
                    self.main_data.get((a - 0x080000) as usize).copied().unwrap_or(0xFF)
                }
                _ => 0x00,
            },
            BoardKind::BubSys => match a {
                0x000000..=0x000FFF => self.bubsys_shared_ram[a as usize],
                0x010000..=0x01FFFF => self.prog_ram[(a - 0x010000) as usize],
                0x020000..=0x027FFF => {
                    if (a & 1) == 1 {
                        self.sound_shared_ram[((a - 0x020000) >> 1) as usize]
                    } else {
                        0x00
                    }
                }
                0x030000..=0x03FFFF => self.char_ram[(a - 0x030000) as usize],
                0x040000..=0x040007 => {
                    let w = self.bubsys_control_ram[((a - 0x040000) >> 1) as usize];
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x050000..=0x05AFFF => self.read_gx400_video_u8((a - 0x050000) as usize),
                0x05C402..=0x05C403 => Self::read_port_u8(self.dsw0, a),
                0x05C404..=0x05C405 => Self::read_port_u8(self.dsw1, a),
                0x05C406..=0x05C407 => Self::read_port_u8(self.test_port, a),
                0x05CC00..=0x05CC01 => Self::read_port_u8(self.in0, a),
                0x05CC02..=0x05CC03 => Self::read_port_u8(self.in1, a),
                0x05CC04..=0x05CC05 => Self::read_port_u8(self.in2, a),
                0x078000..=0x07FFFF => {
                    self.diagnostic_rom.get((a - 0x078000) as usize).copied().unwrap_or(0xFF)
                }
                _ => 0x00,
            },
            BoardKind::Salamand => match a {
                0x000000..=0x07FFFF => self.main_rom.get(a as usize).copied().unwrap_or(0xFF),
                0x080000..=0x087FFF => self.work_ram[(a - 0x080000) as usize],
                0x090000..=0x091FFF => {
                    if (a & 1) == 1 {
                        self.palette.read_u8(((a - 0x090000) >> 1) as usize)
                    } else {
                        0x00
                    }
                }
                0x0C0002..=0x0C0003 => Self::read_port_u8(self.dsw0, a),
                0x0C2000..=0x0C2001 => Self::read_port_u8(self.in0, a),
                0x0C2002..=0x0C2003 => Self::read_port_u8(self.in1, a),
                0x0C2004..=0x0C2005 => Self::read_port_u8(self.in2, a),
                0x0C2006..=0x0C2007 => Self::read_port_u8(self.dsw1, a),
                0x100000..=0x100FFF => self.vram[1][(a - 0x100000) as usize],
                0x101000..=0x101FFF => self.vram[0][(a - 0x101000) as usize],
                0x102000..=0x102FFF => self.cram[1][(a - 0x102000) as usize],
                0x103000..=0x103FFF => self.cram[0][(a - 0x103000) as usize],
                0x120000..=0x12FFFF => self.char_ram[(a - 0x120000) as usize],
                0x180000..=0x180FFF => self.spriteram[(a - 0x180000) as usize],
                0x190000..=0x191FFF => self.scroll_ram[(a - 0x190000) as usize],
                _ => 0x00,
            },
            BoardKind::BlkPnthr => match a {
                0x000000..=0x07FFFF => self.main_rom.get(a as usize).copied().unwrap_or(0xFF),
                0x080000..=0x081FFF => {
                    if (a & 1) == 1 {
                        self.palette.read_u8(((a - 0x080000) >> 1) as usize)
                    } else {
                        0x00
                    }
                }
                0x090000..=0x097FFF => self.work_ram[(a - 0x090000) as usize],
                0x0C0002..=0x0C0003 => Self::read_port_u8(self.dsw0, a),
                0x0C2000..=0x0C2001 => Self::read_port_u8(self.in0, a),
                0x0C2002..=0x0C2003 => Self::read_port_u8(self.in1, a),
                0x0C2004..=0x0C2005 => Self::read_port_u8(self.in2, a),
                0x0C2006..=0x0C2007 => Self::read_port_u8(self.dsw1, a),
                0x100000..=0x100FFF | 0x104000..=0x104FFF => self.cram[0][(a & 0x0FFF) as usize],
                0x101000..=0x101FFF | 0x105000..=0x105FFF => self.cram[1][(a & 0x0FFF) as usize],
                0x102000..=0x102FFF => self.vram[0][(a - 0x102000) as usize],
                0x103000..=0x103FFF => self.vram[1][(a - 0x103000) as usize],
                0x120000..=0x12FFFF => self.char_ram[(a - 0x120000) as usize],
                0x180000..=0x181FFF => self.scroll_ram[(a - 0x180000) as usize],
                0x190000..=0x190FFF => self.spriteram[(a - 0x190000) as usize],
                _ => 0x00,
            },
            BoardKind::CityBomb => match a {
                0x000000..=0x01FFFF => self.main_rom.get(a as usize).copied().unwrap_or(0xFF),
                0x080000..=0x087FFF => self.work_ram[(a - 0x080000) as usize],
                0x0E0000..=0x0E1FFF => {
                    if (a & 1) == 1 {
                        self.palette.read_u8(((a - 0x0E0000) >> 1) as usize)
                    } else {
                        0x00
                    }
                }
                0x0F0000..=0x0F0001 => Self::read_port_u8(self.dsw1, a),
                0x0F0002..=0x0F0003 => {
                    self.poll_adc(at);
                    // ADC0804 INTR is low once a result is ready (`adc0804.h` intr_r).
                    let v = self.in2 | if self.adc_intr { 0x00 } else { 0x80 };
                    Self::read_port_u8(v, a)
                }
                0x0F0004..=0x0F0005 => Self::read_port_u8(self.in1, a),
                0x0F0006..=0x0F0007 => Self::read_port_u8(self.in0, a),
                0x0F0008..=0x0F0009 => Self::read_port_u8(self.dsw0, a),
                0x0F0021 => self.adc_read(at),
                0x100000..=0x1BFFFF => {
                    self.main_data.get((a - 0x100000) as usize).copied().unwrap_or(0xFF)
                }
                0x200000..=0x20FFFF => self.char_ram[(a - 0x200000) as usize],
                0x210000..=0x210FFF => self.vram[0][(a - 0x210000) as usize],
                0x211000..=0x211FFF => self.vram[1][(a - 0x211000) as usize],
                0x212000..=0x212FFF => self.cram[0][(a - 0x212000) as usize],
                0x213000..=0x213FFF => self.cram[1][(a - 0x213000) as usize],
                0x300000..=0x301FFF => self.scroll_ram[(a - 0x300000) as usize],
                0x310000..=0x310FFF => self.spriteram[(a - 0x310000) as usize],
                _ => 0x00,
            },
            BoardKind::NyanPani => match a {
                0x000000..=0x01FFFF => self.main_rom.get(a as usize).copied().unwrap_or(0xFF),
                0x040000..=0x047FFF => self.work_ram[(a - 0x040000) as usize],
                0x060000..=0x061FFF => {
                    if (a & 1) == 1 {
                        self.palette.read_u8(((a - 0x060000) >> 1) as usize)
                    } else {
                        0x00
                    }
                }
                0x070000..=0x070001 => Self::read_port_u8(self.dsw1, a),
                0x070002..=0x070003 => Self::read_port_u8(self.in2, a),
                0x070004..=0x070005 => Self::read_port_u8(self.in1, a),
                0x070006..=0x070007 => Self::read_port_u8(self.in0, a),
                0x070008..=0x070009 => Self::read_port_u8(self.dsw0, a),
                0x100000..=0x13FFFF => {
                    self.main_data.get((a - 0x100000) as usize).copied().unwrap_or(0xFF)
                }
                0x200000..=0x200FFF => self.vram[0][(a - 0x200000) as usize],
                0x201000..=0x201FFF => self.vram[1][(a - 0x201000) as usize],
                0x202000..=0x202FFF => self.cram[0][(a - 0x202000) as usize],
                0x203000..=0x203FFF => self.cram[1][(a - 0x203000) as usize],
                0x210000..=0x21FFFF => self.char_ram[(a - 0x210000) as usize],
                0x300000..=0x300FFF => self.spriteram[(a - 0x300000) as usize],
                0x310000..=0x311FFF => self.scroll_ram[(a - 0x310000) as usize],
                _ => 0x00,
            },
            BoardKind::HCrash => match a {
                0x000000..=0x00FFFF => self.main_rom.get(a as usize).copied().unwrap_or(0xFF),
                0x040000..=0x05FFFF => {
                    self.main_data.get((a - 0x040000) as usize).copied().unwrap_or(0xFF)
                }
                0x080000..=0x083FFF => self.work_ram[(a - 0x080000) as usize],
                0x090000..=0x091FFF => {
                    if (a & 1) == 1 {
                        self.palette.read_u8(((a - 0x090000) >> 1) as usize)
                    } else {
                        0x00
                    }
                }
                0x0C0002..=0x0C0003 => Self::read_port_u8(self.dsw0, a),
                0x0C0004..=0x0C0005 => Self::read_port_u8(self.dsw1, a),
                0x0C0006..=0x0C0007 => Self::read_port_u8(self.test_port, a),
                0x0C000A..=0x0C000B => Self::read_port_u8(self.in0, a),
                0x0C2000..=0x0C2001 => {
                    let w = self.konamigt_input_word();
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x0C4000..=0x0C4001 => {
                    self.poll_adc(at);
                    // ADC0804 INTR is low once a result is ready (`adc0804.h` intr_r).
                    let v = self.in1 | if self.adc_intr { 0x00 } else { 0x40 };
                    Self::read_port_u8(v, a)
                }
                0x0C4003 => self.adc_read(at),
                0x100000..=0x100FFF => self.vram[1][(a - 0x100000) as usize],
                0x101000..=0x101FFF => self.vram[0][(a - 0x101000) as usize],
                0x102000..=0x102FFF => self.cram[1][(a - 0x102000) as usize],
                0x103000..=0x103FFF => self.cram[0][(a - 0x103000) as usize],
                0x120000..=0x12FFFF => self.char_ram[(a - 0x120000) as usize],
                0x180000..=0x180FFF => self.spriteram[(a - 0x180000) as usize],
                0x190000..=0x191FFF => self.scroll_ram[(a - 0x190000) as usize],
                _ => 0x00,
            },
        }
    }

    fn m68k_write_u8(&mut self, addr: u32, val: u8, at: u64) {
        let a = addr & 0x00FF_FFFF;
        match self.profile.board {
            BoardKind::Nemesis | BoardKind::KonamiGt => match a {
                0x040000..=0x04FFFF => self.char_ram[(a - 0x040000) as usize] = val,
                0x050000..=0x05AFFF => self.write_gx400_video_u8((a - 0x050000) as usize, val),
                0x05C001 => self.sound_latch = val,
                0x05C800..=0x05C801 => {} // watchdog
                0x05E000..=0x05E00F => {
                    let bit = ((a >> 1) & 7) as usize;
                    if (a & 1) == 0 {
                        self.write_ls259_outlatch(bit, (val & 1) != 0);
                    } else {
                        self.write_ls259_intlatch(bit, (val & 1) != 0);
                    }
                }
                0x060000..=0x067FFF => self.work_ram[(a - 0x060000) as usize] = val,
                _ => {}
            },
            BoardKind::Gx400 | BoardKind::Gx400Gradius | BoardKind::Gx400Rf2 => match a {
                0x010000..=0x01FFFF => self.prog_ram[(a - 0x010000) as usize] = val,
                0x020000..=0x027FFF => {
                    if (a & 1) == 1 {
                        self.sound_shared_ram[((a - 0x020000) >> 1) as usize] = val;
                    }
                }
                0x030000..=0x03FFFF => self.char_ram[(a - 0x030000) as usize] = val,
                0x050000..=0x05AFFF => self.write_gx400_video_u8((a - 0x050000) as usize, val),
                0x05C001 => self.sound_latch = val,
                0x05C800..=0x05C801 => {} // watchdog
                0x05E000..=0x05E00F => {
                    let bit = ((a >> 1) & 7) as usize;
                    if (a & 1) == 0 {
                        self.write_ls259_outlatch(bit, (val & 1) != 0);
                    } else {
                        self.write_ls259_intlatch(bit, (val & 1) != 0);
                    }
                }
                0x070000..=0x073FFF if self.profile.board == BoardKind::Gx400Gradius => {
                    self.addon_ram[(a - 0x070000) as usize] = val;
                }
                _ => {}
            },
            BoardKind::BubSys => match a {
                0x000000..=0x000FFF => self.bubsys_shared_ram[a as usize] = val,
                0x010000..=0x01FFFF => self.prog_ram[(a - 0x010000) as usize] = val,
                0x020000..=0x027FFF => {
                    if (a & 1) == 1 {
                        self.sound_shared_ram[((a - 0x020000) >> 1) as usize] = val;
                    }
                }
                0x030000..=0x03FFFF => self.char_ram[(a - 0x030000) as usize] = val,
                0x040000..=0x040007 => {
                    let word_off = ((a - 0x040000) >> 1) as usize;
                    if (a & 1) == 0 {
                        self.bubsys_005297_write_word(word_off, u16::from(val) << 8, 0xFF00);
                    } else {
                        self.bubsys_005297_write_word(word_off, u16::from(val), 0x00FF);
                    }
                }
                0x050000..=0x05AFFF => self.write_gx400_video_u8((a - 0x050000) as usize, val),
                0x05C001 => self.sound_latch = val,
                0x05C800..=0x05C801 => {}
                0x05E000..=0x05E00F => {
                    let bit = ((a >> 1) & 7) as usize;
                    if (a & 1) == 0 {
                        self.write_ls259_outlatch(bit, (val & 1) != 0);
                    } else {
                        self.write_ls259_intlatch(bit, (val & 1) != 0);
                    }
                }
                _ => {}
            },
            BoardKind::Salamand => match a {
                0x080000..=0x087FFF => self.work_ram[(a - 0x080000) as usize] = val,
                0x090000..=0x091FFF => {
                    if (a & 1) == 1 {
                        self.palette.write_u8(((a - 0x090000) >> 1) as usize, val);
                    }
                }
                0x0A0000 => self.salamand_outlatch_w(val),
                0x0A0001 => self.salamand_intlatch_w(val),
                0x0C0001 => self.sound_latch = val,
                0x0C0004..=0x0C0005 => {}
                0x100000..=0x100FFF => self.vram[1][(a - 0x100000) as usize] = val,
                0x101000..=0x101FFF => self.vram[0][(a - 0x101000) as usize] = val,
                0x102000..=0x102FFF => self.cram[1][(a - 0x102000) as usize] = val,
                0x103000..=0x103FFF => self.cram[0][(a - 0x103000) as usize] = val,
                0x120000..=0x12FFFF => self.char_ram[(a - 0x120000) as usize] = val,
                0x180000..=0x180FFF => self.spriteram[(a - 0x180000) as usize] = val,
                0x190000..=0x191FFF => self.scroll_ram[(a - 0x190000) as usize] = val,
                _ => {}
            },
            BoardKind::BlkPnthr => match a {
                0x080000..=0x081FFF => {
                    if (a & 1) == 1 {
                        self.palette.write_u8(((a - 0x080000) >> 1) as usize, val);
                    }
                }
                0x090000..=0x097FFF => self.work_ram[(a - 0x090000) as usize] = val,
                0x0A0000 => self.salamand_outlatch_w(val),
                0x0A0001 => self.blkpnthr_intlatch_w(val),
                0x0C0001 => self.sound_latch = val,
                0x0C0004..=0x0C0005 => {}
                0x100000..=0x100FFF | 0x104000..=0x104FFF => {
                    self.cram[0][(a & 0x0FFF) as usize] = val;
                }
                0x101000..=0x101FFF | 0x105000..=0x105FFF => {
                    self.cram[1][(a & 0x0FFF) as usize] = val;
                }
                0x102000..=0x102FFF => self.vram[0][(a - 0x102000) as usize] = val,
                0x103000..=0x103FFF => self.vram[1][(a - 0x103000) as usize] = val,
                0x120000..=0x12FFFF => self.char_ram[(a - 0x120000) as usize] = val,
                0x180000..=0x181FFF => self.scroll_ram[(a - 0x180000) as usize] = val,
                0x190000..=0x190FFF => self.spriteram[(a - 0x190000) as usize] = val,
                _ => {}
            },
            BoardKind::CityBomb => match a {
                0x080000..=0x087FFF => self.work_ram[(a - 0x080000) as usize] = val,
                0x0E0000..=0x0E1FFF => {
                    if (a & 1) == 1 {
                        self.palette.write_u8(((a - 0x0E0000) >> 1) as usize, val);
                    }
                }
                0x0F0011 => self.sound_latch = val,
                0x0F0018..=0x0F0019 => {}
                0x0F0021 => self.adc_write(at),
                0x0F8000 => self.citybomb_outlatch_w(val),
                0x0F8001 => self.salamand_intlatch_w(val),
                0x200000..=0x20FFFF => self.char_ram[(a - 0x200000) as usize] = val,
                0x210000..=0x210FFF => self.vram[0][(a - 0x210000) as usize] = val,
                0x211000..=0x211FFF => self.vram[1][(a - 0x211000) as usize] = val,
                0x212000..=0x212FFF => self.cram[0][(a - 0x212000) as usize] = val,
                0x213000..=0x213FFF => self.cram[1][(a - 0x213000) as usize] = val,
                0x300000..=0x301FFF => self.scroll_ram[(a - 0x300000) as usize] = val,
                0x310000..=0x310FFF => self.spriteram[(a - 0x310000) as usize] = val,
                _ => {}
            },
            BoardKind::NyanPani => match a {
                0x040000..=0x047FFF => self.work_ram[(a - 0x040000) as usize] = val,
                0x060000..=0x061FFF => {
                    if (a & 1) == 1 {
                        self.palette.write_u8(((a - 0x060000) >> 1) as usize, val);
                    }
                }
                0x070011 => self.sound_latch = val,
                0x070018..=0x070019 => {}
                0x078000 => self.salamand_outlatch_w(val),
                0x078001 => self.salamand_intlatch_w(val),
                0x200000..=0x200FFF => self.vram[0][(a - 0x200000) as usize] = val,
                0x201000..=0x201FFF => self.vram[1][(a - 0x201000) as usize] = val,
                0x202000..=0x202FFF => self.cram[0][(a - 0x202000) as usize] = val,
                0x203000..=0x203FFF => self.cram[1][(a - 0x203000) as usize] = val,
                0x210000..=0x21FFFF => self.char_ram[(a - 0x210000) as usize] = val,
                0x300000..=0x300FFF => self.spriteram[(a - 0x300000) as usize] = val,
                0x310000..=0x311FFF => self.scroll_ram[(a - 0x310000) as usize] = val,
                _ => {}
            },
            BoardKind::HCrash => match a {
                0x080000..=0x083FFF => self.work_ram[(a - 0x080000) as usize] = val,
                0x090000..=0x091FFF => {
                    if (a & 1) == 1 {
                        self.palette.write_u8(((a - 0x090000) >> 1) as usize, val);
                    }
                }
                0x0A0000 => self.salamand_outlatch_w(val),
                0x0A0001 => self.blkpnthr_intlatch_w(val),
                0x0C0001 => self.sound_latch = val,
                0x0C0008..=0x0C0009 | 0x0C2800..=0x0C280F => {}
                0x0C4001 => self.selected_ip = val,
                0x0C4003 => self.adc_write(at),
                0x100000..=0x100FFF => self.vram[1][(a - 0x100000) as usize] = val,
                0x101000..=0x101FFF => self.vram[0][(a - 0x101000) as usize] = val,
                0x102000..=0x102FFF => self.cram[1][(a - 0x102000) as usize] = val,
                0x103000..=0x103FFF => self.cram[0][(a - 0x103000) as usize] = val,
                0x120000..=0x12FFFF => self.char_ram[(a - 0x120000) as usize] = val,
                0x180000..=0x180FFF => self.spriteram[(a - 0x180000) as usize] = val,
                0x190000..=0x191FFF => self.scroll_ram[(a - 0x190000) as usize] = val,
                _ => {}
            },
        }
    }

    // -----------------------------------------------------------------------
    // Video rendering (`nemesis_v.cpp`)
    // -----------------------------------------------------------------------

    #[inline]
    fn scroll_word(&self, byte_off: usize) -> u16 {
        u16::from_be_bytes([self.scroll_ram[byte_off], self.scroll_ram[byte_off + 1]])
    }

    #[inline]
    fn xscroll_val(&self, layer: usize, idx: usize) -> u16 {
        let phys_layer = if self.profile.swap_layers { 1 - layer } else { layer };
        let base = phys_layer * 0x400;
        self.scroll_word(base + idx * 2)
    }

    #[inline]
    fn yscroll_val(&self, layer: usize, col: usize) -> u16 {
        // On GX400/Nemesis/BlkPnthr/CityBomb/NyanPani: 0x0F00 = yscroll[1], 0x0F80 = yscroll[0].
        // On Salamand/HCrash (swap_layers): 0x0F00 = yscroll[0], 0x0F80 = yscroll[1].
        let base = if self.profile.swap_layers {
            if layer == 0 { 0x0F00 } else { 0x0F80 }
        } else if layer == 0 {
            0x0F80
        } else {
            0x0F00
        };
        self.scroll_word(base + (col & 0x3F) * 2)
    }

    #[inline]
    fn tile_words(&self, layer: usize, tile_index: usize) -> (u16, u16) {
        let off = tile_index * 2;
        let code = u16::from_be_bytes([self.vram[layer][off], self.vram[layer][off + 1]]);
        let color = u16::from_be_bytes([self.cram[layer][off], self.cram[layer][off + 1]]);
        (code, color)
    }

    /// Renders one scanline of one tilemap layer for a tile layer half (`0` = categories 0..=1,
    /// `1` = categories 2..=3) in 8-pixel tile spans with MAME-compatible `prio |= pri_val` semantics.
    #[allow(clippy::too_many_arguments)]
    fn draw_tilemap_line_half(
        &self,
        surface: &mut KonamiSurface,
        layer: usize,
        screen_y: usize,
        fb_y: usize,
        scrollx: i32,
        yscrolls: &[u16; 64],
        wanted_half: u8,
    ) {
        let flipx = self.flipx;
        let flipy = self.flipy;
        let row_start = fb_y * (surface.width as usize);
        let rgba_row = &mut surface.fb.rgba_mut()[row_start * 4..(row_start + 256) * 4];
        let prio_row = &mut surface.prio[row_start..row_start + 256];

        let mut sx = 0usize;
        while sx < 256 {
            let pixmap_x =
                if flipx { ((sx as i32) - scrollx) & 511 } else { ((sx as i32) + scrollx) & 511 }
                    as usize;
            let span = (8 - (pixmap_x & 7)).min(256 - sx);
            let col_scroll_idx = (pixmap_x >> 3) & 0x3F;
            let scrolly = i32::from(yscrolls[col_scroll_idx] & 0xFF);

            let map_x = if flipx { 511 - pixmap_x } else { pixmap_x };
            let pixmap_y = if flipy {
                ((screen_y as i32) - scrolly) & 255
            } else {
                ((screen_y as i32) + scrolly) & 255
            } as usize;
            let map_y = if flipy { 255 - pixmap_y } else { pixmap_y };

            let tile_col = (map_x >> 3) & 0x3F;
            let tile_row = (map_y >> 3) & 0x1F;
            let tile_idx = (tile_row << 6) | tile_col;
            let (code, color) = self.tile_words(layer, tile_idx);

            // Tiles with (code & 0xF800) == 0 use the blank transparent pen_data.
            if (code & 0xF800) == 0 {
                sx += span;
                continue;
            }

            let mask = ((code >> 12) & 1) as u8;
            let mut tile_layer = ((code >> 14) & 1) as u8;
            if mask != 0 && tile_layer == 0 {
                tile_layer = 1;
            }
            if tile_layer != wanted_half {
                sx += span;
                continue;
            }

            let prio_val = if mask == 0 { 1u8 } else { 2u8 };
            let tile_flipx = (color & 0x0080) != 0;
            let tile_flipy = (code & 0x0800) != 0;
            let py = if tile_flipy { 7 - (map_y & 7) } else { map_y & 7 };

            let char_code = usize::from(code & 0x07FF);
            let row_off = ((char_code << 5) + (py << 2)) & 0xFFFC;
            let b0 = self.char_ram[row_off];
            let b1 = self.char_ram[row_off + 1];
            let b2 = self.char_ram[row_off + 2];
            let b3 = self.char_ram[row_off + 3];
            let opaque = (code & 0x2000) == 0 || (code & 0xC000) == 0x4000;

            if !opaque && (b0 | b1 | b2 | b3) == 0 {
                sx += span;
                continue;
            }

            let pal_base = usize::from(color & 0x007F) << 4;
            let mfx0 = map_x & 7;
            let px0 = if tile_flipx { 7 - mfx0 } else { mfx0 };
            let step_rev = flipx ^ tile_flipx;
            let row_bytes = [b0, b1, b2, b3];

            for k in 0..span {
                let px = if step_rev { px0 - k } else { px0 + k };
                let byte = row_bytes[px >> 1];
                let pen = if (px & 1) == 0 { (byte >> 4) & 0x0F } else { byte & 0x0F };
                if pen != 0 || opaque {
                    let rgba = self.palette.get(pal_base | usize::from(pen));
                    let dst = sx + k;
                    let off = dst * 4;
                    rgba_row[off..off + 4].copy_from_slice(&rgba);
                    prio_row[dst] |= prio_val;
                }
            }
            sx += span;
        }
    }

    /// Renders all sprites in priority order (`255` down to `0`, high address to low)
    /// with 16.16 fixed-point zoom and MAME `prio_zoom_transpen` (`0xFFCC`) priority masking.
    fn draw_sprites(&self, surface: &mut KonamiSurface) {
        let num_words = self.spriteram.len() / 2;
        if num_words < 8 {
            return;
        }

        // Bucket active sprites by priority byte (0..=255) in one pass (256 slots max).
        let mut counts = [0u16; 256];
        let mut head = [u16::MAX; 256];
        let mut next = [u16::MAX; 256];
        let num_sprites = (num_words / 8).min(256);

        // Insert from address 0 up to num_sprites-1 so iterating the linked list walks
        // from highest address down to 0 (matching MAME's descending address loop).
        for (slot, next_slot) in next.iter_mut().enumerate().take(num_sprites) {
            let base = slot * 16;
            let prio = usize::from(self.spriteram[base + 1]);
            *next_slot = head[prio];
            head[prio] = slot as u16;
            counts[prio] += 1;
        }

        for prio in (0..256).rev() {
            if counts[prio] == 0 {
                continue;
            }
            let mut cur = head[prio];
            while cur != u16::MAX {
                let slot = usize::from(cur);
                cur = next[slot];
                let base = slot * 16;

                let w1 = u16::from_be_bytes([self.spriteram[base + 2], self.spriteram[base + 3]]);
                let w2 = u16::from_be_bytes([self.spriteram[base + 4], self.spriteram[base + 5]]);
                let w3 = u16::from_be_bytes([self.spriteram[base + 6], self.spriteram[base + 7]]);
                let w4 = u16::from_be_bytes([self.spriteram[base + 8], self.spriteram[base + 9]]);
                let w5 = u16::from_be_bytes([self.spriteram[base + 10], self.spriteram[base + 11]]);
                let w6 = u16::from_be_bytes([self.spriteram[base + 12], self.spriteram[base + 13]]);

                let zoom_lo = u32::from(w2 & 0x00FF);
                let code_raw = if (w2 & 0xFF00) == 0 && (w3 & 0xFF00) != 0xFF00 {
                    usize::from(w3) + (usize::from(w4 & 0x00C0) << 2)
                } else {
                    usize::from(w3 & 0x00FF) + (usize::from(w4 & 0x00C0) << 2)
                };

                if zoom_lo == 0xFF && code_raw == 0 {
                    continue;
                }

                let zoom_in = zoom_lo + (u32::from(w1 & 0x00C0) << 2);
                if zoom_in == 0 {
                    continue;
                }

                let mut sx = i32::from(w5 & 0x00FF);
                let mut sy = i32::from(w6 & 0x00FF);
                if (w4 & 0x0001) != 0 {
                    sx -= 0x100;
                }

                let color = usize::from((w4 & 0x001E) >> 1);
                let mut flipx = (w1 & 0x0001) != 0;
                let mut flipy = (w4 & 0x0020) != 0;

                let idx = usize::from((w1 >> 3) & 0x07);
                let (w, h) = SPRITE_SIZES[idx];
                let code = (code_raw * 8 * 16) / (w * h);
                let elem_bytes = (w * h) / 2;
                let base_byte = (code * elem_bytes) & 0xFFFF;
                let row_bytes = w / 2;

                let zoom = ((1u32 << 16) * 0x80 / zoom_in) + 0x02AB;
                if self.flipscreen {
                    sx = 256 - (((zoom as u64 * w as u64) >> 16) as i32) - sx;
                    sy = 256 - (((zoom as u64 * h as u64) >> 16) as i32) - sy;
                    flipx = !flipx;
                    flipy = !flipy;
                }

                let dst_w = (((zoom as u64) * (w as u64) + 0x8000) >> 16) as i32;
                let dst_h = (((zoom as u64) * (h as u64) + 0x8000) >> 16) as i32;
                if dst_w <= 0 || dst_h <= 0 {
                    continue;
                }

                let dx = ((w as i32) << 16) / dst_w;
                let dy = ((h as i32) << 16) / dst_h;
                let mut ex = sx + dst_w;
                let mut ey = sy + dst_h;
                let mut x_index_base = if flipx { ((w as i32) << 16) - 1 } else { 0 };
                let mut y_index = if flipy { ((h as i32) << 16) - 1 } else { 0 };
                let dx_step = if flipx { -dx } else { dx };
                let dy_step = if flipy { -dy } else { dy };

                if sx < 0 {
                    x_index_base += (-sx) * dx_step;
                    sx = 0;
                }
                if sy < VIS_MIN_Y as i32 {
                    y_index += (VIS_MIN_Y as i32 - sy) * dy_step;
                    sy = VIS_MIN_Y as i32;
                }
                if ex > SCREEN_WIDTH as i32 {
                    ex = SCREEN_WIDTH as i32;
                }
                if ey > VIS_MAX_Y as i32 {
                    ey = VIS_MAX_Y as i32;
                }
                if sx >= ex || sy >= ey {
                    continue;
                }

                let pal_base = color << 4;
                for screen_y in sy..ey {
                    let src_y = ((y_index >> 16) as usize).min(h - 1);
                    let fb_y = (screen_y - VIS_MIN_Y as i32) as usize;
                    let row_off = (base_byte + src_y * row_bytes) & 0xFFFF;
                    let mut x_index = x_index_base;
                    for screen_x in sx..ex {
                        let src_x = ((x_index >> 16) as usize).min(w - 1);
                        let byte = self.char_ram[(row_off + (src_x >> 1)) & 0xFFFF];
                        let pen = if (src_x & 1) == 0 { (byte >> 4) & 0x0F } else { byte & 0x0F };
                        if pen != 0 {
                            let rgba = self.palette.get(pal_base | usize::from(pen));
                            surface.put_sprite_pixel(screen_x as usize, fb_y, rgba, 0xFFCC, true);
                        }
                        x_index += dx_step;
                    }
                    y_index += dy_step;
                }
            }
        }
    }

    /// Renders the complete 256x224 frame (or clean-room Bubble System HLE status screen).
    fn render_video(&self, surface: &mut KonamiSurface) {
        if self.bubsys_standalone_hle {
            self.render_bubsys_hle_screen(surface);
            return;
        }

        let bg = self.palette.get(0);
        surface.clear(bg);

        let mut yscroll0 = [0u16; 64];
        let mut yscroll1 = [0u16; 64];
        for col in 0..64 {
            let offset_x = if self.flipscreen { (col + 0x20) & 0x3F } else { col };
            yscroll0[col] = self.yscroll_val(0, offset_x);
            yscroll1[col] = self.yscroll_val(1, offset_x);
        }

        for screen_y in VIS_MIN_Y..VIS_MAX_Y {
            let fb_y = screen_y - VIS_MIN_Y;
            let offset_y = if self.flipscreen { 255 - screen_y } else { screen_y };
            let flip_adj = if self.flipscreen { 0x107 } else { 0 };

            let sx0 = (i32::from(self.xscroll_val(0, offset_y) & 0x00FF)
                + (i32::from(self.xscroll_val(0, 0x100 + offset_y) & 0x0001) << 8))
                - flip_adj;
            let sx1 = (i32::from(self.xscroll_val(1, offset_y) & 0x00FF)
                + (i32::from(self.xscroll_val(1, 0x100 + offset_y) & 0x0001) << 8))
                - flip_adj;

            // Categories 0..=1 (half 0) then 2..=3 (half 1), tilemap 1 before tilemap 0.
            self.draw_tilemap_line_half(surface, 1, screen_y, fb_y, sx1, &yscroll1, 0);
            self.draw_tilemap_line_half(surface, 0, screen_y, fb_y, sx0, &yscroll0, 0);
            self.draw_tilemap_line_half(surface, 1, screen_y, fb_y, sx1, &yscroll1, 1);
            self.draw_tilemap_line_half(surface, 0, screen_y, fb_y, sx0, &yscroll0, 1);
        }

        self.draw_sprites(surface);
    }

    /// Renders a clean-room Bubble System HLE status screen when `bubsys` is launched
    /// standalone without a bubble memory cartridge or BIOS ROM.
    fn render_bubsys_hle_screen(&self, surface: &mut KonamiSurface) {
        surface.clear([12, 22, 56, 0xFF]);
        let rgba = surface.fb.rgba_mut();

        // Draw subtle top/bottom border stripes.
        for x in 16..240 {
            for &y in &[28usize, 29, 194, 195] {
                let off = (y * SCREEN_WIDTH as usize + x) * 4;
                rgba[off..off + 4].copy_from_slice(&[240, 152, 32, 0xFF]);
            }
        }

        Self::draw_text(rgba, 28, 52, "KONAMI BUBBLE SYSTEM", [255, 196, 64, 0xFF]);
        Self::draw_text(rgba, 44, 72, "CLEAN-ROOM HLE BIOS", [128, 220, 255, 0xFF]);
        Self::draw_text(rgba, 36, 108, "NO CARTRIDGE LOADED", [240, 240, 240, 0xFF]);
        Self::draw_text(rgba, 24, 132, "LAUNCH GRADIUS TWINBEE", [180, 200, 230, 0xFF]);
        Self::draw_text(rgba, 44, 148, "RF2 OR GWARRIOR", [180, 200, 230, 0xFF]);
        let blink = ((self.frame_count / 30) & 1) == 0;
        if blink {
            Self::draw_text(rgba, 76, 174, "SYSTEM READY", [112, 248, 144, 0xFF]);
        }
    }

    /// Draws minimal 5x7 uppercase ASCII bitmap text onto a 256x224 RGBA framebuffer.
    fn draw_text(rgba: &mut [u8], x0: usize, y0: usize, text: &str, color: [u8; 4]) {
        for (idx, ch) in text.bytes().enumerate() {
            let glyph = mini_font_glyph(ch);
            let gx = x0 + idx * 8;
            for (row, &bits) in glyph.iter().enumerate() {
                let py = y0 + row;
                if py >= SCREEN_HEIGHT as usize {
                    continue;
                }
                for col in 0..5usize {
                    if ((bits >> (4 - col)) & 1) != 0 {
                        let px = gx + col;
                        if px < SCREEN_WIDTH as usize {
                            let off = (py * SCREEN_WIDTH as usize + px) * 4;
                            rgba[off..off + 4].copy_from_slice(&color);
                        }
                    }
                }
            }
        }
    }
}

/// Minimal 5x7 bitmap glyphs for the clean-room Bubble System HLE status screen.
const fn mini_font_glyph(ch: u8) -> [u8; 7] {
    match ch {
        b'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        b'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        b'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        b'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        b'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        b'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        b'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0E],
        b'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        b'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        b'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        b'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        b'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        b'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        b'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        b'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        b'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        b'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        b'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        b'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        b'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        b'2' => [0x0E, 0x11, 0x01, 0x06, 0x08, 0x10, 0x1F],
        b'-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        _ => [0x00; 7],
    }
}

impl M68kBus for NemesisState {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        self.m68k_read_u8(addr, at)
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x00FF_FFFF;
        // Fast path for ROM, RAM, VRAM, CRAM, char RAM, sprite RAM.
        match self.profile.board {
            BoardKind::Nemesis | BoardKind::KonamiGt if a < 0x03FFFF => {
                let i = a as usize;
                if i + 1 < self.main_rom.len() {
                    return u16::from_be_bytes([self.main_rom[i], self.main_rom[i + 1]]);
                }
            }
            BoardKind::Salamand | BoardKind::BlkPnthr if a < 0x07FFFF => {
                let i = a as usize;
                if i + 1 < self.main_rom.len() {
                    return u16::from_be_bytes([self.main_rom[i], self.main_rom[i + 1]]);
                }
            }
            _ => {}
        }
        let hi = self.m68k_read_u8(a, at);
        let lo = self.m68k_read_u8(a.wrapping_add(1), at);
        u16::from_be_bytes([hi, lo])
    }

    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        self.m68k_write_u8(addr, val, at);
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        let a = addr & 0x00FF_FFFF;
        if self.profile.board == BoardKind::BubSys && (0x040000..=0x040007).contains(&a) {
            let word_off = ((a - 0x040000) >> 1) as usize;
            self.bubsys_005297_write_word(word_off, val, 0xFFFF);
            return;
        }
        self.m68k_write_u8(a, (val >> 8) as u8, at);
        self.m68k_write_u8(a.wrapping_add(1), val as u8, at);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        self.pending_ipl()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.pending_ipl() != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        // Bubble System 005297 uses HOLD_LINE on IPL 5; IPL 1/2/4 are cleared via intlatch.
        if level == 5 {
            self.irq5_pending = false;
        }
        None
    }

    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        matches!(
            a,
            0x040000..=0x040007
                | 0x05E000..=0x05E00F
                | 0x078000..=0x078001
                | 0x0A0000..=0x0A0001
                | 0x0F8000..=0x0F8001
        )
    }
}

impl Z80Bus for NemesisState {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match self.profile.sound {
            SoundKind::Nemesis { .. } => match address {
                0x0000..=0x3FFF => self.audio_rom.get(a).copied().unwrap_or(0xFF),
                0x4000..=0x47FF => self.z80_ram[a - 0x4000],
                0xE001 => self.sound_latch,
                0xE086 => {
                    let port_a = (((at / 512) & 0x0F) as u8) | 0xD0;
                    self.ay1.chip.set_port_a(port_a);
                    self.ay1.chip.read(self.ay1_addr)
                }
                0xE205 => self.ay2.chip.read(self.ay2_addr),
                _ => 0xFF,
            },
            SoundKind::Gx400 { .. } => match address {
                0x0000..=0x1FFF => self.audio_rom.get(a).copied().unwrap_or(0xFF),
                0x4000..=0x7FFF => self.sound_shared_ram[a - 0x4000],
                0x8000..=0x87FF => self.voiceram[a - 0x8000],
                0xE001 => self.sound_latch,
                0xE086 => {
                    self.catch_up_audio(at);
                    let mut port_a = (((at / 512) & 0x0F) as u8) | 0xD0;
                    if self.vlm.chip.bsy() {
                        port_a |= 0x20;
                    }
                    self.ay1.chip.set_port_a(port_a);
                    self.ay1.chip.read(self.ay1_addr)
                }
                0xE205 => self.ay2.chip.read(self.ay2_addr),
                _ => 0xFF,
            },
            SoundKind::Salamand { has_vlm, .. } => match address {
                0x0000..=0x7FFF => self.audio_rom.get(a).copied().unwrap_or(0xFF),
                0x8000..=0x87FF => self.z80_ram[a - 0x8000],
                0xA000 => self.sound_latch,
                0xB000..=0xB00D => {
                    self.catch_up_audio(at);
                    self.k007232.chip.read((address - 0xB000) as u8, Some(&self.k007232_rom))
                }
                0xC000..=0xC001 => {
                    self.catch_up_audio(at);
                    self.ym2151.chip.read_port((address & 1) as u8)
                }
                0xE000 if has_vlm => {
                    self.catch_up_audio(at);
                    u8::from(self.vlm.chip.bsy())
                }
                _ => 0xFF,
            },
            SoundKind::CityBomb => match address {
                0x0000..=0x7FFF => self.audio_rom.get(a).copied().unwrap_or(0xFF),
                0x8000..=0x87FF => self.z80_ram[a - 0x8000],
                0x9800..=0x98FF => {
                    let mut reg = (address & 0xFF) as u8;
                    if (0x90..=0x9F).contains(&reg) {
                        reg &= !0x10;
                    }
                    self.k051649.chip.read(reg)
                }
                0xA000..=0xA001 => {
                    self.catch_up_audio(at);
                    self.opl.chip.read_port((address & 1) as u8)
                }
                0xB000..=0xB00D => {
                    self.catch_up_audio(at);
                    self.k007232.chip.read((address - 0xB000) as u8, Some(&self.k007232_rom))
                }
                0xD000 => self.sound_latch,
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match self.profile.sound {
            SoundKind::Nemesis { .. } => match address {
                0x4000..=0x47FF => self.z80_ram[a - 0x4000] = value,
                0xA000..=0xAFFF => {
                    self.catch_up_audio(at);
                    self.k005289_ch0.chip.ld1(address & 0x0FFF);
                }
                0xC000..=0xCFFF => {
                    self.catch_up_audio(at);
                    self.k005289_ch1.chip.ld1(address & 0x0FFF);
                }
                0xE003 => {
                    self.catch_up_audio(at);
                    self.k005289_ch0.chip.tg1();
                }
                0xE004 => {
                    self.catch_up_audio(at);
                    self.k005289_ch1.chip.tg1();
                }
                0xE005 => self.ay2_addr = value & 0x0F,
                0xE006 => self.ay1_addr = value & 0x0F,
                0xE007 => {}
                0xE106 => {
                    self.catch_up_audio(at);
                    self.ay1.chip.write(self.ay1_addr, value);
                }
                0xE405 => {
                    self.catch_up_audio(at);
                    self.ay2.chip.write(self.ay2_addr, value);
                    if self.ay2_addr == 14 {
                        self.k005289_ch0.chip.write_control_port(0, value);
                    } else if self.ay2_addr == 15 {
                        self.k005289_ch1.chip.write_control_port(0, value);
                    } else if self.ay2_addr == 7 {
                        if (value & 0x40) != 0 {
                            self.k005289_ch0.chip.write_control_port(0, self.ay2.chip.port_a_out());
                        }
                        if (value & 0x80) != 0 {
                            self.k005289_ch1.chip.write_control_port(0, self.ay2.chip.port_b_out());
                        }
                    }
                }
                _ => {}
            },
            SoundKind::Gx400 { .. } => {
                if (address & !0x0078) == 0xE000 {
                    self.catch_up_audio(at);
                    let off = u32::from(address & 0x0078);
                    if (off & 0x08) == 0 && (self.speech_offset & 0x08) != 0 {
                        self.vlm.chip.write_data(value);
                    }
                    self.sync_gx400_voiceram_view();
                    self.vlm.chip.set_st((off & 0x20) != 0, &self.vlm_rom_view);
                    self.vlm.chip.set_rst((off & 0x40) != 0);
                    self.speech_offset = off;
                    return;
                }
                if (address & !0x1FF8) == 0xE007 {
                    return;
                }
                match address {
                    0x4000..=0x7FFF => self.sound_shared_ram[a - 0x4000] = value,
                    0x8000..=0x87FF => {
                        self.voiceram[a - 0x8000] = value;
                        self.voiceram_dirty = true;
                    }
                    0xA000..=0xAFFF => {
                        self.catch_up_audio(at);
                        self.k005289_ch0.chip.ld1(address & 0x0FFF);
                    }
                    0xC000..=0xCFFF => {
                        self.catch_up_audio(at);
                        self.k005289_ch1.chip.ld1(address & 0x0FFF);
                    }
                    0xE003 => {
                        self.catch_up_audio(at);
                        self.k005289_ch0.chip.tg1();
                    }
                    0xE004 => {
                        self.catch_up_audio(at);
                        self.k005289_ch1.chip.tg1();
                    }
                    0xE005 => self.ay2_addr = value & 0x0F,
                    0xE006 => self.ay1_addr = value & 0x0F,
                    0xE106 => {
                        self.catch_up_audio(at);
                        self.ay1.chip.write(self.ay1_addr, value);
                    }
                    0xE405 => {
                        self.catch_up_audio(at);
                        self.ay2.chip.write(self.ay2_addr, value);
                        if self.ay2_addr == 14 {
                            self.k005289_ch0.chip.write_control_port(0, value);
                        } else if self.ay2_addr == 15 {
                            self.k005289_ch1.chip.write_control_port(0, value);
                        } else if self.ay2_addr == 7 {
                            if (value & 0x40) != 0 {
                                self.k005289_ch0
                                    .chip
                                    .write_control_port(0, self.ay2.chip.port_a_out());
                            }
                            if (value & 0x80) != 0 {
                                self.k005289_ch1
                                    .chip
                                    .write_control_port(0, self.ay2.chip.port_b_out());
                            }
                        }
                    }
                    _ => {}
                }
            }
            SoundKind::Salamand { has_vlm, .. } => match address {
                0x8000..=0x87FF => self.z80_ram[a - 0x8000] = value,
                0xB000..=0xB00D => {
                    self.catch_up_audio(at);
                    let reg = (address - 0xB000) as u8;
                    self.k007232.chip.write(reg, value, Some(&self.k007232_rom));
                    if reg == 0x0C {
                        // Salamander/Black Panther/Hyper Crash volume_callback:
                        // ch0 = high nibble, ch1 = low nibble, centered to both outputs.
                        let v0 = (value >> 4) & 0x0F;
                        let v1 = value & 0x0F;
                        self.k007232.chip.set_volume(0, v0, v0);
                        self.k007232.chip.set_volume(1, v1, v1);
                    }
                }
                0xC000..=0xC001 => {
                    self.catch_up_audio(at);
                    self.ym2151.chip.write_port((address & 1) as u8, value);
                }
                0xD000 if has_vlm => {
                    self.catch_up_audio(at);
                    self.vlm.chip.write_data(value);
                }
                0xF000 if has_vlm => {
                    self.catch_up_audio(at);
                    self.vlm.chip.set_rst((value & 0x01) != 0);
                    self.vlm.chip.set_st((value & 0x02) != 0, &self.vlm_rom_view);
                }
                _ => {}
            },
            SoundKind::CityBomb => match address {
                0x8000..=0x87FF => self.z80_ram[a - 0x8000] = value,
                0x9800..=0x98FF => {
                    self.catch_up_audio(at);
                    let mut reg = (address & 0xFF) as u8;
                    if (0x90..=0x9F).contains(&reg) {
                        reg &= !0x10;
                    }
                    self.k051649.chip.write(reg, value);
                }
                0xA000..=0xA001 => {
                    self.catch_up_audio(at);
                    self.opl.chip.write_port((address & 1) as u8, value);
                }
                0xB000..=0xB00D => {
                    self.catch_up_audio(at);
                    let reg = (address - 0xB000) as u8;
                    self.k007232.chip.write(reg, value, Some(&self.k007232_rom));
                    if reg == 0x0C {
                        let v0 = (value >> 4) & 0x0F;
                        let v1 = value & 0x0F;
                        self.k007232.chip.set_volume(0, v0, v0);
                        self.k007232.chip.set_volume(1, v1, v1);
                    }
                }
                0xC000 => {
                    self.catch_up_audio(at);
                    let bank_a = u32::from(value & 0x03) << 17;
                    let bank_b = u32::from((value >> 2) & 0x03) << 17;
                    self.k007232.chip.set_bank(bank_a, bank_b);
                }
                _ => {}
            },
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.z80_irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.z80_irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.z80_irq_pending = false;
        0xFF
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.z80_nmi_requested {
            self.z80_nmi_requested = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.z80_nmi_requested { at } else { u64::MAX }
    }
}

/// Konami Nemesis / Salamander / GX400 / Bubble System board driver implementing [`ArcadeDriver`].
pub struct NemesisDriver {
    rom_set: &'static RomSetDesc,
    m68k: M68kCpu,
    z80: Z80Cpu,
    state: NemesisState,
    surface: KonamiSurface,
    mixer: AudioMixer,
    audio_out: Vec<i16>,
    m68k_frac: f64,
    z80_frac: f64,
}

impl NemesisDriver {
    /// Creates and resets a new [`NemesisDriver`] for `rom_set`.
    ///
    /// # Errors
    /// Returns an error if initialization fails.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let mut state = NemesisState::new(rom_set, config)?;
        let mut m68k = M68kCpu::new();
        let mut z80 = crate::z80::power_on();
        if !state.bubsys_standalone_hle {
            m68k.reset(&mut state);
            z80.reset();
        }
        Ok(Self {
            rom_set: rom_set.desc,
            m68k,
            z80,
            state,
            surface: KonamiSurface::new(SCREEN_WIDTH, SCREEN_HEIGHT, 0, 0),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_out: Vec::with_capacity(2048),
            m68k_frac: 0.0,
            z80_frac: 0.0,
        })
    }

    /// Triggers scanline-timed 68000 and Z80 interrupts for scanline `line` (`0..264`).
    fn trigger_scanline_irqs(&mut self, line: usize) {
        let frame_even = (self.state.frame_count & 1) == 0;
        match self.state.profile.board {
            BoardKind::Nemesis
            | BoardKind::Salamand
            | BoardKind::CityBomb
            | BoardKind::NyanPani => {
                if line == VIS_MAX_Y && self.state.irq1_on {
                    self.state.irq1_pending = true;
                    self.m68k.invalidate_irq_cache();
                }
            }
            BoardKind::BlkPnthr => {
                if line == VIS_MAX_Y && self.state.irq2_on {
                    self.state.irq2_pending = true;
                    self.m68k.invalidate_irq_cache();
                }
            }
            BoardKind::KonamiGt => {
                if line == 0 && self.state.irq2_on {
                    self.state.irq2_pending = true;
                    self.m68k.invalidate_irq_cache();
                }
                if line == VIS_MAX_Y && self.state.irq1_on && frame_even {
                    self.state.irq1_pending = true;
                    self.m68k.invalidate_irq_cache();
                }
            }
            BoardKind::Gx400 | BoardKind::Gx400Gradius | BoardKind::Gx400Rf2 => {
                if line == 0 && self.state.irq2_on {
                    self.state.irq2_pending = true;
                    self.m68k.invalidate_irq_cache();
                }
                if line == 120 && self.state.irq4_on {
                    self.state.irq4_pending = true;
                    self.m68k.invalidate_irq_cache();
                }
                if line == VIS_MAX_Y {
                    if self.state.irq1_on && frame_even {
                        self.state.irq1_pending = true;
                        self.m68k.invalidate_irq_cache();
                    }
                    // GX400 VBlank drives Z80 NMI for music/sound ticks.
                    self.z80.nmi();
                }
            }
            BoardKind::HCrash => {
                if line == 0 && self.state.irq2_on {
                    self.state.irq2_pending = true;
                    self.m68k.invalidate_irq_cache();
                }
                if line == VIS_MAX_Y && self.state.irq1_on {
                    self.state.irq1_pending = true;
                    self.m68k.invalidate_irq_cache();
                }
            }
            BoardKind::BubSys => {
                self.state.scanline_counter = self.state.scanline_counter.wrapping_add(1);
                if self.state.scanline_counter >= 72 {
                    self.state.scanline_counter = 0;
                    if self.state.irq4_on {
                        self.state.irq4_pending = true;
                        self.m68k.invalidate_irq_cache();
                    }
                }
                if line == 0 {
                    if self.state.irq2_on {
                        self.state.irq2_pending = true;
                        self.m68k.invalidate_irq_cache();
                    }
                    if self.state.irq1_on && frame_even {
                        self.state.irq1_pending = true;
                        self.m68k.invalidate_irq_cache();
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for NemesisDriver {
    fn control_hints(&self) -> Vec<ControlHint> {
        match self.state.profile.input {
            InputKind::KonamiGt | InputKind::Rf2 | InputKind::HCrash => {
                crate::drive::hints(Shifter::LowHigh, true, &[])
            }
            _ => Vec::new(),
        }
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        match self.state.profile.board {
            BoardKind::Nemesis => {
                "M68000 @ 9.216 MHz | Z80 @ 1.79 MHz | 2x AY-3-8910 + K005289".to_string()
            }
            BoardKind::KonamiGt => {
                "M68000 @ 9.216 MHz | Z80 @ 1.79 MHz | GX561 | 2x AY-3-8910 + K005289".to_string()
            }
            BoardKind::Gx400 | BoardKind::Gx400Gradius | BoardKind::Gx400Rf2 => {
                if self.state.gx400_hle_boot {
                    "GX400 Bubble HLE | M68000 @ 9.216 MHz | Z80 + 2x AY + K005289 + VLM5030"
                        .to_string()
                } else {
                    "GX400 ROM | M68000 @ 9.216 MHz | Z80 + 2x AY-3-8910 + K005289 + VLM5030"
                        .to_string()
                }
            }
            BoardKind::Salamand => {
                "GX587 | M68000 @ 9.216 MHz | Z80 @ 3.58 MHz | YM2151 + K007232 + VLM5030"
                    .to_string()
            }
            BoardKind::BlkPnthr => {
                "GX604 | M68000 @ 9.216 MHz | Z80 @ 3.58 MHz | YM2151 + K007232".to_string()
            }
            BoardKind::CityBomb => {
                "GX787 | M68000 @ 9.216 MHz | Z80 @ 3.58 MHz | YM3812 + K051649 + K007232"
                    .to_string()
            }
            BoardKind::NyanPani => {
                "GX712 | M68000 @ 9.216 MHz | Z80 @ 3.58 MHz | YM3812 + K051649 + K007232"
                    .to_string()
            }
            BoardKind::HCrash => {
                "GX790 | M68000 @ 6.144 MHz | Z80 @ 3.58 MHz | YM2151 + K007232 + VLM5030"
                    .to_string()
            }
            BoardKind::BubSys => {
                "Konami Bubble System (Clean-Room HLE BIOS) | M68000 @ 9.216 MHz".to_string()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.sample_inputs(input);
        self.state.render_audio_now = render_audio;

        let out_samples = frame_audio_samples(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        if render_audio {
            self.mixer.begin_frame(out_samples);
        }

        if self.state.bubsys_standalone_hle {
            if render_video {
                self.state.render_video(&mut self.surface);
            }
            if render_audio {
                let pcm = self.mixer.finish_frame(false);
                self.audio_out.clear();
                self.audio_out.extend_from_slice(pcm);
            } else {
                self.audio_out.clear();
            }
            self.state.frame_count = self.state.frame_count.wrapping_add(1);
            return;
        }

        // Prepare per-frame sound chip scratch buffers.
        match self.state.profile.sound {
            SoundKind::Nemesis { .. } => {
                self.state.ay1.begin_frame();
                self.state.ay2.begin_frame();
                self.state.k005289_ch0.begin_frame();
                self.state.k005289_ch1.begin_frame();
            }
            SoundKind::Gx400 { .. } => {
                self.state.ay1.begin_frame();
                self.state.ay2.begin_frame();
                self.state.k005289_ch0.begin_frame();
                self.state.k005289_ch1.begin_frame();
                self.state.vlm.begin_frame();
            }
            SoundKind::Salamand { has_vlm, .. } => {
                self.state.ym2151.begin_frame();
                self.state.k007232.begin_frame();
                if has_vlm {
                    self.state.vlm.begin_frame();
                }
            }
            SoundKind::CityBomb => {
                self.state.opl.begin_frame();
                self.state.k051649.begin_frame();
                self.state.k007232.begin_frame();
            }
        }

        let base_m68k_frame = (self.state.profile.m68k_clock_hz / REFRESH_HZ).round() as u64;
        let scaled_m68k_frame = scale_cycles(base_m68k_frame, self.state.config.cpu_speed_percent);
        let m68k_per_line = (scaled_m68k_frame as f64) / (TOTAL_SCANLINES as f64);
        let z80_per_line =
            (self.state.profile.z80_clock_hz / REFRESH_HZ) / (TOTAL_SCANLINES as f64);
        let run_z80 = !self.state.audio_rom.is_empty();

        for line in 0..TOTAL_SCANLINES {
            self.trigger_scanline_irqs(line);

            self.m68k_frac += m68k_per_line;
            let m68k_step = self.m68k_frac as u64;
            self.m68k_frac -= m68k_step as f64;
            if m68k_step > 0 {
                let target = self.m68k.cycles().wrapping_add(m68k_step);
                self.m68k.run(&mut self.state, target);
            }

            self.z80_frac += z80_per_line;
            let z80_step = self.z80_frac as u64;
            self.z80_frac -= z80_step as f64;
            if z80_step > 0 {
                if run_z80 {
                    let target = self.z80.cycles().wrapping_add(z80_step);
                    self.z80.run(&mut self.state, target);
                    self.state.catch_up_audio(self.z80.cycles());
                } else {
                    let target = self.state.z80_audio_cursor.wrapping_add(z80_step);
                    self.state.catch_up_audio(target);
                }
            }
        }

        if render_video {
            self.state.render_video(&mut self.surface);
        }

        if render_audio {
            match self.state.profile.sound {
                SoundKind::Nemesis { boost_k005289 } => {
                    let k_gain = route(if boost_k005289 { 0.60 } else { 0.35 }, K005289);
                    self.state.ay1.mix_into(&mut self.mixer, route(0.20, ssg(10_000.0)));
                    self.state.ay2.mix_into(&mut self.mixer, route(1.0, ssg(10_000.0)));
                    self.state.k005289_ch0.mix_into(&mut self.mixer, k_gain);
                    self.state.k005289_ch1.mix_into(&mut self.mixer, k_gain);
                }
                SoundKind::Gx400 { boost_k005289 } => {
                    let k_gain = route(if boost_k005289 { 0.60 } else { 0.35 }, K005289);
                    self.state.ay1.mix_into(&mut self.mixer, route(0.20, ssg(10_000.0)));
                    self.state.ay2.mix_into(&mut self.mixer, route(1.0, ssg(10_000.0)));
                    self.state.k005289_ch0.mix_into(&mut self.mixer, k_gain);
                    self.state.k005289_ch1.mix_into(&mut self.mixer, k_gain);
                    self.state.vlm.mix_into(&mut self.mixer, route(0.70, VLM5030));
                }
                SoundKind::Salamand { has_vlm, low_ym_gain } => {
                    let (ym_gain, k7232_gain, vlm_gain) = if low_ym_gain {
                        (0.50, 0.10, 2.0)
                    } else if has_vlm {
                        (1.2, 0.08, 2.5)
                    } else {
                        (1.0, 0.10, 0.0)
                    };
                    self.state.ym2151.mix_into(&mut self.mixer, route(ym_gain, YM2151));
                    self.state.k007232.mix_sum_into(&mut self.mixer, route(k7232_gain, K007232));
                    if has_vlm {
                        self.state.vlm.mix_into(&mut self.mixer, route(vlm_gain, VLM5030));
                    }
                }
                SoundKind::CityBomb => {
                    self.state.opl.mix_into(&mut self.mixer, route(1.0, OPL));
                    self.state.k051649.mix_into(&mut self.mixer, route(0.38, K051649));
                    self.state.k007232.mix_sum_into(&mut self.mixer, route(0.30, K007232));
                }
            }
            let pcm = self.mixer.finish_frame(false);
            self.audio_out.clear();
            self.audio_out.extend_from_slice(pcm);
        } else {
            self.audio_out.clear();
        }

        self.state.frame_count = self.state.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.state.reset_memory_and_chips();
        self.m68k = M68kCpu::new();
        self.z80 = crate::z80::power_on();
        if !self.state.bubsys_standalone_hle {
            self.m68k.reset(&mut self.state);
            self.z80.reset();
        }
        self.mixer.reset();
        self.audio_out.clear();
        self.m68k_frac = 0.0;
        self.z80_frac = 0.0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio_out
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.config = *config;
        self.state.update_dips();
    }

    fn fast_boot_frames(&self) -> usize {
        if self.state.bubsys_standalone_hle {
            0
        } else if matches!(
            self.state.profile.board,
            BoardKind::Gx400 | BoardKind::Gx400Gradius | BoardKind::Gx400Rf2
        ) && !self.state.gx400_hle_boot
        {
            1800
        } else {
            180
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"NEMS", 1, |io, _| {
            self.m68k.state(io);
            self.z80.state(io);
            self.mixer.state(io);
            self.m68k_frac.state(io);
            self.z80_frac.state(io);

            io.bytes(&mut self.state.work_ram);
            io.bytes(&mut self.state.prog_ram);
            io.bytes(&mut self.state.addon_ram);
            io.bytes(&mut self.state.char_ram);
            io.bytes(&mut self.state.vram[0]);
            io.bytes(&mut self.state.vram[1]);
            io.bytes(&mut self.state.cram[0]);
            io.bytes(&mut self.state.cram[1]);
            io.bytes(&mut self.state.spriteram);
            io.bytes(&mut self.state.spriteram_extra);
            io.bytes(&mut self.state.scroll_ram);
            self.state.palette.state(io);

            io.bytes(&mut self.state.bubsys_shared_ram);
            for w in &mut self.state.bubsys_control_ram {
                w.state(io);
            }

            io.bytes(&mut self.state.z80_ram);
            io.bytes(&mut self.state.sound_shared_ram);
            io.bytes(&mut self.state.voiceram);

            self.state.irq1_on.state(io);
            self.state.irq2_on.state(io);
            self.state.irq4_on.state(io);
            self.state.irq1_pending.state(io);
            self.state.irq2_pending.state(io);
            self.state.irq4_pending.state(io);
            self.state.irq5_pending.state(io);
            self.state.flipx.state(io);
            self.state.flipy.state(io);
            self.state.flipscreen.state(io);

            self.state.sound_latch.state(io);
            self.state.sound_irq_clk.state(io);
            self.state.sound_nmi_line.state(io);
            self.state.z80_irq_pending.state(io);
            self.state.z80_nmi_requested.state(io);
            self.state.speech_offset.state(io);
            self.state.ay1_addr.state(io);
            self.state.ay2_addr.state(io);

            self.state.selected_ip.state(io);
            self.state.adc_converting.state(io);
            self.state.adc_complete_at.state(io);
            self.state.adc_intr.state(io);
            self.state.adc_result.state(io);

            self.state.scanline_counter.state(io);
            self.state.frame_count.state(io);
            self.state.z80_audio_cursor.state(io);

            self.state.wheel_pos.state(io);
            self.state.accel_val.state(io);
            self.state.gear.state(io);
            self.state.prev_coin1.state(io);
            self.state.prev_coin2.state(io);
            self.state.coin1_pulse.state(io);
            self.state.coin2_pulse.state(io);

            self.state.ay1.state(io);
            self.state.ay2.state(io);
            self.state.k005289_ch0.state(io);
            self.state.k005289_ch1.state(io);
            self.state.ym2151.state(io);
            self.state.opl.state(io);
            self.state.k007232.state(io);
            self.state.k051649.state(io);
            self.state.vlm.state(io);

            if io.loading() {
                self.state.voiceram_dirty = true;
                if self.state.profile.use_res_net_palette {
                    self.state.rebuild_gx400_palette();
                }
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        match self.state.profile.board {
            BoardKind::Gx400
            | BoardKind::Gx400Gradius
            | BoardKind::Gx400Rf2
            | BoardKind::BubSys => Some(&mut self.state.prog_ram),
            _ => Some(&mut self.state.work_ram),
        }
    }
}

/// Constructs a Konami Nemesis / Salamander / GX400 / Bubble System board driver instance.
///
/// # Errors
/// Returns an error if the ROM set cannot be initialized.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(NemesisDriver::new(rom_set, config)?))
}
