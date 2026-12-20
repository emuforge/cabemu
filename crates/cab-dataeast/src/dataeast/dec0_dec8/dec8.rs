//! Data East DEC8 arcade board family driver.
//!
//! Emulates all 10 hardware variants (30 sets: 10 parents, 20 clones) derived from audited
//! MAME `mame0289` (`BSD-3-Clause`): `src/mame/dataeast/dec8.cpp`, `dec8_v.cpp`, `dec8.h`,
//! `deco222.cpp`, `deco222.h`, `decbac06.cpp`, `decbac06.h`, `decrmc3.cpp`, `decrmc3.h`.
//!
//! Hardware configurations covered:
//! - `lastmisn` (+ `lastmisnu6`, `lastmisnu5`, `lastmisnj`): 2x MC6809E @ 1.5 MHz + R65C02 @ 1.5 MHz
//!   + I8751 MCU @ 8 MHz + YM2203 + YM3526 + Karnov sprites + custom 16x16 playfield.
//! - `shackled` (+ `breywood`): 2x MC6809E @ 1.5 MHz + R65C02 @ 1.5 MHz + I8751 MCU @ 8 MHz
//!   + YM2203 + YM3526 + Karnov sprites + priority playfield.
//! - `gondo` (+ `gondou`, `makyosen`): HD6309E @ 3 MHz + R65C02 @ 1.5 MHz + I8751 MCU @ 8 MHz
//!   + YM2203 + YM3526 + Karnov sprites + 12-way rotary sticks.
//! - `garyoret`: HD6309E @ 3 MHz + R65C02 @ 1.5 MHz + I8751 MCU @ 8 MHz + YM2203 + YM3526
//!   + Karnov sprites + category-priority playfield.
//! - `ghostb` (+ `ghostb2a`, `ghostb3`, `ghostb3a`): HD6309E @ 3 MHz + DECO 222 @ 1.5 MHz
//!   + I8751 MCU @ 8 MHz + YM2203 + YM3812 + 1x BAC06 + Karnov sprites + RM-C3 color PROMs.
//! - `meikyuh` (+ `meikyuhbl`): HD6309E @ 3 MHz + R65C02 @ 1.5 MHz + I8751 MCU @ 8 MHz
//!   + YM2203 + YM3812 + 1x BAC06 + Karnov sprites + RM-C3 color PROMs.
//! - `csilver` (+ `csilverj`, `csilverja`): 2x MC6809E @ 1.5 MHz + R65C02 @ 1.5 MHz
//!   + I8751 MCU @ 8 MHz + YM2203 + YM3526 + MSM5205 ADPCM + Karnov sprites.
//! - `oscar` (+ `oscaru`, `oscarj1`, `oscarj2`): 2x MC6809E @ 1.5 MHz + DECO 222 @ 1.5 MHz
//!   + YM2203 + YM3526 + 1x BAC06 + MXC06 sprites.
//! - `srdarwin` (+ `srdarwinj`): MC6809E @ 1.5 MHz + DECO 222 @ 1.5 MHz + I8751 MCU @ 8 MHz
//!   + YM2203 + YM3812 + custom 3bpp sprites + 4-bank playfield.
//! - `cobracom` (+ `cobracoma`, `cobracomb`, `cobracomj`, `cobracomjb`): MC6809E @ 1.5 MHz
//!   + R65C02 @ 1.5 MHz + YM2203 + YM3812 + 2x BAC06 + MXC06 sprites.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, MSM5205, OPL, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Palette};
use forge_6502::{Bus as Bus6502, Cpu as Cpu6502, Variant as Cpu6502Variant};
use forge_deco16::{Bus as Deco16Bus, Config as Deco16Config, Cpu as Deco16Cpu, DecryptorConfig};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309Cpu};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_mcs51::{Bus as Mcs51Bus, Cpu as Mcs51Cpu, Model as Mcs51Model};
use forge_msm5205::{BitWidth, Msm5205};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;

use crate::dataeast::shared::{
    DecoBac06, DecoKarnSprites, DecoMxc06, DecoScreen, DecodedGfx, DrawFlags, bitswap8,
    deco_rmc3_rgba, init_rmc3_palette_from_prom,
};
use crate::registry::DriverFactory;
use crate::rotary::{Facing, Rotary};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Where Gondomania and its Japanese version keep the way each player's gun points, in the work RAM.
const GONDO_FACING: Facing = Facing::new([0x7D, 0x7F], 0);

/// Board driver identifier for the Data East DEC8 arcade family.
pub const DRIVER_ID: &str = "deco_dec8";

/// Static driver factory registered in `cab-drivers`.
pub const FACTORY: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Data East DEC8", create: create_driver };

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 240;
const Y_CLIP_TOP: i32 = 8;

/// Total scanlines per video frame (visible `8..248`, VBlank `0..8` and `248..272`).
const TOTAL_SCANLINES: u32 = 272;
const VBLANK_END_LINE: u32 = 8;
const VBLANK_START_LINE: u32 = 248;

/// Master crystal ticks (`12 MHz`) per scanline: `384 pixels * 2 = 768`.
const MASTER_TICKS_PER_LINE: u32 = 768;
/// Sub-scanline synchronization slices per scanline (`768 / 16 = 48` master ticks per slice).
const SLICES_PER_LINE: u32 = 16;
const MASTER_TICKS_PER_SLICE: u32 = MASTER_TICKS_PER_LINE / SLICES_PER_LINE; // 48

/// Master ticks (`12 MHz`) per CPU/chip cycle.
const TICKS_PER_1_5MHZ: u32 = 8; // 12 MHz / 1.5 MHz
const TICKS_PER_3MHZ: u32 = 4; // 12 MHz / 3.0 MHz
const TICKS_PER_MCU_MCYCLE: u32 = 18; // 12 MHz / (8 MHz / 12) = 18 exact
const TICKS_PER_MSM_VCK: u32 = 1_500; // 12 MHz / (384 kHz / 48) = 1500 exact

/// Numerator/denominator for exact `44_100 Hz` output frames at `6_000_000 / (384 * 272) Hz`.
const FRAME_AUDIO_NUM: u64 = (DEFAULT_SAMPLE_RATE as u64) * 384 * 272;
const FRAME_AUDIO_DEN: u64 = 6_000_000;

/// Hardware sub-family variant within the Data East DEC8 board lineage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Dec8Variant {
    Lastmisn,
    Shackled,
    Gondo,
    Garyoret,
    Ghostb,
    Meikyuh,
    Csilver,
    Oscar,
    Srdarwin,
    Cobracom,
}

impl Dec8Variant {
    fn from_shortname(name: &str) -> Result<Self, String> {
        match name {
            "lastmisn" | "lastmisnu6" | "lastmisnu5" | "lastmisnj" => Ok(Self::Lastmisn),
            "shackled" | "breywood" => Ok(Self::Shackled),
            "gondo" | "gondou" | "makyosen" => Ok(Self::Gondo),
            "garyoret" => Ok(Self::Garyoret),
            "ghostb" | "ghostb2a" | "ghostb3" | "ghostb3a" => Ok(Self::Ghostb),
            "meikyuh" | "meikyuhbl" => Ok(Self::Meikyuh),
            "csilver" | "csilverj" | "csilverja" => Ok(Self::Csilver),
            "oscar" | "oscaru" | "oscarj1" | "oscarj2" => Ok(Self::Oscar),
            "srdarwin" | "srdarwinj" => Ok(Self::Srdarwin),
            "cobracom" | "cobracoma" | "cobracomb" | "cobracomj" | "cobracomjb" => {
                Ok(Self::Cobracom)
            }
            other => Err(format!("unsupported DEC8 ROM set '{other}'")),
        }
    }

    const fn uses_hd6309(self) -> bool {
        matches!(self, Self::Gondo | Self::Garyoret | Self::Ghostb | Self::Meikyuh)
    }

    const fn has_subcpu(self) -> bool {
        matches!(self, Self::Lastmisn | Self::Shackled | Self::Csilver | Self::Oscar)
    }

    const fn has_mcu(self) -> bool {
        !matches!(self, Self::Oscar | Self::Cobracom)
    }

    const fn uses_deco222_audio(self) -> bool {
        matches!(self, Self::Ghostb | Self::Oscar | Self::Srdarwin)
    }

    const fn uses_ym3812(self) -> bool {
        matches!(self, Self::Ghostb | Self::Meikyuh | Self::Srdarwin | Self::Cobracom)
    }

    const fn uses_ghostb_timing(self) -> bool {
        matches!(self, Self::Gondo | Self::Garyoret | Self::Ghostb | Self::Meikyuh)
    }

    const fn main_ticks_per_cycle(self) -> u32 {
        if self.uses_hd6309() { TICKS_PER_3MHZ } else { TICKS_PER_1_5MHZ }
    }
}

/// Main CPU wrapper supporting both MC6809E and HD6309E boards.
enum MainCpu {
    M6809(M6809Cpu),
    Hd6309(Hd6309Cpu),
}

impl MainCpu {
    fn new(use_hd6309: bool) -> Self {
        if use_hd6309 { Self::Hd6309(Hd6309Cpu::new()) } else { Self::M6809(M6809Cpu::new()) }
    }

    fn reset(&mut self, hw: &mut Dec8Hw) {
        let mut bus = MainBus(hw);
        match self {
            Self::M6809(cpu) => cpu.reset(&mut bus),
            Self::Hd6309(cpu) => cpu.reset(&mut bus),
        }
    }

    fn set_irq(&mut self, asserted: bool) {
        match self {
            Self::M6809(cpu) => cpu.set_irq(asserted),
            Self::Hd6309(cpu) => cpu.set_irq(asserted),
        }
    }

    fn set_firq(&mut self, asserted: bool) {
        match self {
            Self::M6809(cpu) => cpu.set_firq(asserted),
            Self::Hd6309(cpu) => cpu.set_firq(asserted),
        }
    }

    fn set_nmi(&mut self, asserted: bool) {
        match self {
            Self::M6809(cpu) => cpu.set_nmi(asserted),
            Self::Hd6309(cpu) => cpu.set_nmi(asserted),
        }
    }

    /// The developer trace line before an instruction: `PC AB X Y U S CC DP cycles`, the layout
    /// of MAME's 6809 trace (`cabemu-dev reference trace`).
    fn trace_line(&self, cycles: u64) -> String {
        let (pc, a, b, x, y, u, s, cc, dp) = match self {
            Self::M6809(c) => (c.pc, c.a, c.b, c.x, c.y, c.u, c.s, c.cc, c.dp),
            Self::Hd6309(c) => (c.pc, c.a, c.b, c.x, c.y, c.u, c.s, c.cc, c.dp),
        };
        format!(
            "{pc:04X} {a:02X}{b:02X} {x:04X} {y:04X} {u:04X} {s:04X} {cc:02X} {dp:02X} {cycles}\n"
        )
    }

    fn step(&mut self, hw: &mut Dec8Hw) -> u32 {
        let mut bus = MainBus(hw);
        match self {
            Self::M6809(cpu) => cpu.step(&mut bus),
            Self::Hd6309(cpu) => cpu.step(&mut bus),
        }
    }
}

impl Stateful for MainCpu {
    fn state(&mut self, io: &mut StateIo) {
        match self {
            Self::M6809(cpu) => cpu.state(io),
            Self::Hd6309(cpu) => cpu.state(io),
        }
    }
}

/// Audio CPU wrapper supporting both R65C02 and encrypted DECO 222 boards.
enum AudioCpu {
    R65c02(Cpu6502),
    Deco222(Deco16Cpu),
}

impl AudioCpu {
    fn new(use_deco222: bool) -> Self {
        if use_deco222 {
            Self::Deco222(Deco16Cpu::with_config(Deco16Config::encrypted_6502(
                DecryptorConfig::deco222(),
            )))
        } else {
            Self::R65c02(Cpu6502::new(Cpu6502Variant::Cmos65sc02))
        }
    }

    fn reset(&mut self) {
        match self {
            Self::R65c02(cpu) => cpu.reset(),
            Self::Deco222(cpu) => cpu.reset(),
        }
    }

    fn step(&mut self, hw: &mut Dec8Hw) -> u32 {
        let mut bus = AudioBus(hw);
        match self {
            Self::R65c02(cpu) => {
                let before = cpu.cycles();
                cpu.step(&mut bus);
                (cpu.cycles() - before).max(1) as u32
            }
            Self::Deco222(cpu) => cpu.step(&mut bus).max(1),
        }
    }
}

impl Stateful for AudioCpu {
    fn state(&mut self, io: &mut StateIo) {
        match self {
            Self::R65c02(cpu) => cpu.state(io),
            Self::Deco222(cpu) => cpu.state(io),
        }
    }
}

/// Decodes planar ROM data into a [`DecodedGfx`] with an explicit MAME tile `count`.
#[allow(clippy::too_many_arguments)]
fn decode_gfx_exact(
    rom: &[u8],
    width: usize,
    height: usize,
    count: usize,
    plane_offsets: &[usize],
    x_offsets: &[usize],
    y_offsets: &[usize],
    char_inc: usize,
) -> DecodedGfx {
    let tile_pixels = width * height;
    let mut pixels = vec![0u8; count * tile_pixels];
    let planes = plane_offsets.len();

    for tile in 0..count {
        let tile_base = tile * char_inc;
        let dst_base = tile * tile_pixels;
        for (y, &yoff) in y_offsets.iter().take(height).enumerate() {
            let row_dst = dst_base + y * width;
            for (x, &xoff) in x_offsets.iter().take(width).enumerate() {
                let mut pix = 0u8;
                for (p, &poff) in plane_offsets.iter().enumerate() {
                    let bit_pos = tile_base + poff + yoff + xoff;
                    let byte_idx = bit_pos >> 3;
                    if byte_idx < rom.len() {
                        let shift = 7 - (bit_pos & 7);
                        let bit = (rom[byte_idx] >> shift) & 1;
                        pix |= bit << (planes - 1 - p);
                    }
                }
                pixels[row_dst + x] = pix;
            }
        }
    }

    DecodedGfx { width, height, count, pixels }
}

fn decode_char_32k(rom: &[u8]) -> DecodedGfx {
    let planes = [0x4000 * 8, 0];
    let xoff = [0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56];
    decode_gfx_exact(rom, 8, 8, 1024, &planes, &xoff, &yoff, 64)
}

fn decode_char_3bpp(rom: &[u8]) -> DecodedGfx {
    let planes = [0x6000 * 8, 0x4000 * 8, 0x2000 * 8];
    let xoff = [0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56];
    decode_gfx_exact(rom, 8, 8, 1024, &planes, &xoff, &yoff, 64)
}

fn decode_char_srdarwin(rom: &[u8]) -> DecodedGfx {
    let planes = [0, 4];
    let xoff = [0x2000 * 8, 0x2000 * 8 + 1, 0x2000 * 8 + 2, 0x2000 * 8 + 3, 0, 1, 2, 3];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56];
    decode_gfx_exact(rom, 8, 8, 1024, &planes, &xoff, &yoff, 64)
}

fn decode_char_oscar(rom: &[u8]) -> DecodedGfx {
    let planes = [0x3000 * 8, 0x2000 * 8, 0x1000 * 8];
    let xoff = [0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56];
    decode_gfx_exact(rom, 8, 8, 1024, &planes, &xoff, &yoff, 64)
}

fn decode_tiles_standard(rom: &[u8]) -> DecodedGfx {
    let planes = [0x60000 * 8, 0x40000 * 8, 0x20000 * 8, 0];
    let xoff = [
        16 * 8,
        16 * 8 + 1,
        16 * 8 + 2,
        16 * 8 + 3,
        16 * 8 + 4,
        16 * 8 + 5,
        16 * 8 + 6,
        16 * 8 + 7,
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        7,
    ];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    decode_gfx_exact(rom, 16, 16, 4096, &planes, &xoff, &yoff, 256)
}

fn decode_tiles_ghostb(rom: &[u8]) -> DecodedGfx {
    let planes = [0x20000 * 8, 0, 0x30000 * 8, 0x10000 * 8];
    let xoff = [
        7,
        6,
        5,
        4,
        3,
        2,
        1,
        0,
        7 + 16 * 8,
        6 + 16 * 8,
        5 + 16 * 8,
        4 + 16 * 8,
        3 + 16 * 8,
        2 + 16 * 8,
        1 + 16 * 8,
        16 * 8,
    ];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    decode_gfx_exact(rom, 16, 16, 2048, &planes, &xoff, &yoff, 256)
}

fn decode_sprites_srdarwin(rom: &[u8]) -> DecodedGfx {
    let planes = [0x10000 * 8, 0x20000 * 8, 0];
    let xoff = [
        16 * 8,
        16 * 8 + 1,
        16 * 8 + 2,
        16 * 8 + 3,
        16 * 8 + 4,
        16 * 8 + 5,
        16 * 8 + 6,
        16 * 8 + 7,
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        7,
    ];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    decode_gfx_exact(rom, 16, 16, 2048, &planes, &xoff, &yoff, 256)
}

fn decode_tiles_srdarwin(rom: &[u8]) -> DecodedGfx {
    // 4 banks of 256 tiles at 0x00000, 0x10000, 0x20000, 0x30000 concatenated into 1024 tiles.
    let planes = [0x8000 * 8, 0x8000 * 8 + 4, 0, 4];
    let xoff = [
        0,
        1,
        2,
        3,
        0x2000 * 8,
        0x2000 * 8 + 1,
        0x2000 * 8 + 2,
        0x2000 * 8 + 3,
        16 * 8,
        16 * 8 + 1,
        16 * 8 + 2,
        16 * 8 + 3,
        16 * 8 + 0x2000 * 8,
        16 * 8 + 0x2000 * 8 + 1,
        16 * 8 + 0x2000 * 8 + 2,
        16 * 8 + 0x2000 * 8 + 3,
    ];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    let mut pixels = Vec::with_capacity(1024 * 256);
    for bank in 0..4usize {
        let start = bank * 0x10000;
        let end = (start + 0x10000).min(rom.len());
        let slice = if start < end { &rom[start..end] } else { &[] };
        let decoded = decode_gfx_exact(slice, 16, 16, 256, &planes, &xoff, &yoff, 256);
        pixels.extend_from_slice(&decoded.pixels);
    }
    DecodedGfx { width: 16, height: 16, count: 1024, pixels }
}

/// Inner board hardware state borrowed by CPU and MCU bus adapters.
struct Dec8Hw {
    desc: &'static RomSetDesc,
    variant: Dec8Variant,
    is_lastmisnj: bool,
    is_ghostb_3p: bool,
    is_ghostb_no_start: bool,

    // Immutable ROMs and decoded graphics
    main_rom: Vec<u8>,
    main_bank_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    char_gfx: DecodedGfx,
    tile1_gfx: DecodedGfx,
    tile2_gfx: DecodedGfx,
    sprite_gfx: DecodedGfx,
    prom_palette_bytes: Vec<u8>,

    // RAMs and video buffers
    ram: Vec<u8>,
    ram2: Vec<u8>,
    sub_private_ram: Vec<u8>,
    videoram: Vec<u8>,
    bg_ram: Vec<u8>,
    spriteram: Vec<u8>,
    buffered_spriteram16: Vec<u16>,
    buffered_spriteram8: Vec<u8>,
    pal_ram: Vec<u8>,
    pal_ram_ext: Vec<u8>,
    audio_ram: Vec<u8>,
    palette: Palette,

    // Custom video chips
    tilegen: [DecoBac06; 2],
    spritegen_krn: DecoKarnSprites,
    spritegen_mxc: DecoMxc06,
    scroll: [u8; 4],

    // Banking, reset, and control state
    main_bank: u8,
    main_bank_mask: u8,
    sound_bank: u8,
    flip_screen: bool,
    sub_in_reset: bool,
    sub_reset_pending: bool,

    // Interrupt and handshake state
    main_irq: bool,
    main_firq: bool,
    main_nmi: bool,
    sub_irq: bool,
    sub_firq: bool,
    sub_nmi: bool,
    coin_state: bool,
    bank_data: u8,
    secclr: bool,
    buffer_strobe: bool,
    nmigate_in0: bool,
    pending_nmigate_in0: Option<bool>,
    nmigate_delay_insns: u8,
    in_vblank: bool,

    // Sound latch and audio interrupt state
    sound_latch: u8,
    sound_latch_pending: bool,
    audio_nmi_pulse: bool,
    audio_nmi_clear_cycles: i32,
    csilver_audio_irq: bool,

    // I8751 MCU communication latches
    i8751_p2: u8,
    i8751_port0: u8,
    i8751_port1: u8,
    i8751_return: u16,
    i8751_value: u16,
    mcu_int0: bool,
    mcu_int1: bool,
    mcu_int1_clear_mcycles: i32,

    // Sound chips and resampling buffers
    ym2203: Ym2203,
    opl: Opl,
    msm: Msm5205,
    msm_toggle: u8,
    msm_next: u8,
    msm_tick_acc: u32,
    ym2203_clk_acc: u32,
    opl_clk_acc: u32,
    out_frames_rem: u64,
    mixer: AudioMixer,
    ym2203_buf: Vec<i16>,
    opl_buf: Vec<i16>,
    msm_buf: Vec<i16>,

    // Input, DIP configuration, and framebuffer
    rotary: [Rotary; 2],
    frame_number: u64,
    dsw0_base: u8,
    dsw1_base: u8,
    cpu_speed_percent: u32,
    input: FrameInput,
    screen: DecoScreen,
}

impl Dec8Hw {
    fn default_dips(&self) -> (u8, u8) {
        match self.variant {
            Dec8Variant::Lastmisn => (0xCF, if self.is_lastmisnj { 0xFF } else { 0x7F }),
            Dec8Variant::Shackled => (0xFF, 0x7F),
            Dec8Variant::Gondo => (0xFF, 0xEF),
            Dec8Variant::Garyoret => (0xFF, 0xFF),
            Dec8Variant::Ghostb | Dec8Variant::Meikyuh => (0xFF, 0xBF),
            Dec8Variant::Csilver
            | Dec8Variant::Oscar
            | Dec8Variant::Srdarwin
            | Dec8Variant::Cobracom => (0x7F, 0xFF),
        }
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        let (mut dsw0, mut dsw1) = self.default_dips();

        if config.dip_a != 0 {
            dsw0 = config.dip_a;
        }
        if config.dip_b != 0 {
            dsw1 = config.dip_b;
        }

        // Apply difficulty override unless a raw DIP bank B override was explicitly set.
        if config.dip_b == 0 && config.difficulty != Difficulty::Default {
            match self.variant {
                Dec8Variant::Lastmisn => {
                    let bits = match config.difficulty {
                        Difficulty::Easiest | Difficulty::Easy => 0x18,
                        Difficulty::Normal => 0x10,
                        Difficulty::Hard => 0x08,
                        Difficulty::Hardest => 0x00,
                        Difficulty::Default => dsw1 & 0x18,
                    };
                    dsw1 = (dsw1 & !0x18) | bits;
                }
                Dec8Variant::Shackled => {
                    let bits = match config.difficulty {
                        Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => 0x30,
                        Difficulty::Hard => 0x20,
                        Difficulty::Hardest => 0x00,
                        Difficulty::Default => dsw1 & 0x30,
                    };
                    dsw1 = (dsw1 & !0x30) | bits;
                }
                _ => {
                    let bits = match config.difficulty {
                        Difficulty::Easiest | Difficulty::Easy => 0x08,
                        Difficulty::Normal => 0x0C,
                        Difficulty::Hard => 0x04,
                        Difficulty::Hardest => 0x00,
                        Difficulty::Default => dsw1 & 0x0C,
                    };
                    dsw1 = (dsw1 & !0x0C) | bits;
                }
            }
        }

        // Preserve mandatory "Leave Off" hardware boot bits.
        if self.variant == Dec8Variant::Shackled {
            dsw0 |= 0x10;
        }
        if self.variant == Dec8Variant::Garyoret {
            dsw1 |= 0x40;
        }

        self.dsw0_base = dsw0;
        self.dsw1_base = dsw1;
    }

    #[inline]
    fn effective_dsw0(&self) -> u8 {
        if self.input.dip_a != 0 { self.input.dip_a } else { self.dsw0_base }
    }

    #[inline]
    fn effective_dsw1(&self) -> u8 {
        if self.input.dip_b != 0 { self.input.dip_b } else { self.dsw1_base }
    }

    // ---- Palette helpers ----

    fn rebuild_palette(&mut self) {
        for i in 0..self.palette.len() {
            self.palette.set_rgb(i, 0, 0, 0);
        }
        if !self.prom_palette_bytes.is_empty() {
            init_rmc3_palette_from_prom(&mut self.palette, &self.prom_palette_bytes);
            return;
        }
        match self.variant {
            Dec8Variant::Oscar | Dec8Variant::Cobracom => {
                let count = (self.pal_ram.len() / 2).min(self.palette.len());
                for idx in 0..count {
                    let raw =
                        u16::from_be_bytes([self.pal_ram[idx * 2], self.pal_ram[idx * 2 + 1]]);
                    let [r, g, b, _] = deco_rmc3_rgba(raw);
                    self.palette.set_rgb(idx, r, g, b);
                }
            }
            _ => {
                let count = self.pal_ram.len().min(self.pal_ram_ext.len()).min(self.palette.len());
                for idx in 0..count {
                    self.update_split_palette(idx);
                }
            }
        }
    }

    #[inline]
    fn update_split_palette(&mut self, index: usize) {
        if index < self.palette.len() {
            let raw = u16::from(self.pal_ram[index]) | (u16::from(self.pal_ram_ext[index]) << 8);
            let [r, g, b, _] = deco_rmc3_rgba(raw);
            self.palette.set_rgb(index, r, g, b);
        }
    }

    #[inline]
    fn pal_split_lo_w(&mut self, offset: usize, data: u8) {
        if offset < self.pal_ram.len() {
            self.pal_ram[offset] = data;
            self.update_split_palette(offset);
        }
    }

    #[inline]
    fn pal_split_hi_w(&mut self, offset: usize, data: u8) {
        if offset < self.pal_ram_ext.len() {
            self.pal_ram_ext[offset] = data;
            self.update_split_palette(offset);
        }
    }

    #[inline]
    fn pal_be16_w(&mut self, offset: usize, data: u8) {
        if offset < self.pal_ram.len() {
            self.pal_ram[offset] = data;
            let idx = offset >> 1;
            if idx < self.palette.len() && (idx * 2 + 1) < self.pal_ram.len() {
                let raw = u16::from_be_bytes([self.pal_ram[idx * 2], self.pal_ram[idx * 2 + 1]]);
                let [r, g, b, _] = deco_rmc3_rgba(raw);
                self.palette.set_rgb(idx, r, g, b);
            }
        }
    }

    // ---- 8-bit big-endian BAC06 helpers (matching MAME decbac06.h <false>) ----

    #[inline]
    fn bac_vram8_r(&self, chip: usize, offset: usize) -> u8 {
        let shift = ((!offset) & 1) << 3;
        (self.tilegen[chip].vram_r(offset >> 1) >> shift) as u8
    }

    #[inline]
    fn bac_vram8_w(&mut self, chip: usize, offset: usize, data: u8) {
        let shift = ((!offset) & 1) << 3;
        self.tilegen[chip].vram_w(offset >> 1, u16::from(data) << shift, 0x00FF << shift);
    }

    #[inline]
    fn bac_rowscroll8_r(&self, chip: usize, offset: usize) -> u8 {
        let shift = ((!offset) & 1) << 3;
        (self.tilegen[chip].rowscroll_r(offset >> 1) >> shift) as u8
    }

    #[inline]
    fn bac_rowscroll8_w(&mut self, chip: usize, offset: usize, data: u8) {
        let shift = ((!offset) & 1) << 3;
        self.tilegen[chip].rowscroll_w(offset >> 1, u16::from(data) << shift, 0x00FF << shift);
    }

    #[inline]
    fn bac_ctrlreg8_w(&mut self, chip: usize, offset: usize, data: u8) {
        self.tilegen[chip].ctrlreg_w(offset >> 1, u16::from(data), 0x00FF);
    }

    #[inline]
    fn bac_scrollreg8_r(&self, chip: usize, offset: usize) -> u8 {
        let shift = ((!offset) & 1) << 3;
        (self.tilegen[chip].scrollreg_r(offset >> 1) >> shift) as u8
    }

    #[inline]
    fn bac_scrollreg8_w(&mut self, chip: usize, offset: usize, data: u8) {
        let shift = if offset < 4 { ((!offset) & 1) << 3 } else { 0 };
        self.tilegen[chip].scrollreg_w(offset >> 1, u16::from(data) << shift, 0x00FF << shift);
    }

    // ---- Shared control and DMA handlers ----

    fn buffer_spriteram16_w(&mut self) {
        for i in 0..(0x800 / 2) {
            self.buffered_spriteram16[i] =
                u16::from(self.spriteram[i * 2 + 1]) | (u16::from(self.spriteram[i * 2]) << 8);
        }
    }

    fn buffer_spriteram_strobe(&mut self, state: bool) {
        if !self.buffer_strobe && state {
            self.buffer_spriteram16_w();
        }
        self.buffer_strobe = state;
    }

    fn write_soundlatch(&mut self, data: u8) {
        self.sound_latch = data;
        if self.variant.uses_ghostb_timing() {
            self.audio_nmi_pulse = true;
            self.audio_nmi_clear_cycles = 4;
        } else {
            self.sound_latch_pending = true;
        }
    }

    fn read_soundlatch(&mut self) -> u8 {
        self.sound_latch_pending = false;
        self.sound_latch
    }

    fn gondo_bank_w(&mut self, data: u8) {
        self.main_bank = (data >> 4) & self.main_bank_mask;
        self.secclr = (data & 0x01) != 0;
        if !self.secclr {
            self.main_irq = false;
        }
        if ((self.bank_data ^ data) & 0x02) != 0 {
            self.pending_nmigate_in0 = Some((data & 0x02) != 0);
            self.nmigate_delay_insns = 1;
        }
        self.flip_screen = (data & 0x08) != 0;
        self.bank_data = data;
    }

    fn ghostb_bank_w(&mut self, data: u8) {
        self.gondo_bank_w(data);
        self.buffer_spriteram_strobe((data & 0x04) != 0);
    }

    fn gondo_scroll_w(&mut self, offset: usize, data: u8) {
        match offset {
            0x00 => self.scroll[1] = data,
            0x08 => self.scroll[3] = data,
            0x10 => {
                self.scroll[0] = data & 1;
                self.scroll[2] = (data >> 1) & 1;
                self.buffer_spriteram_strobe((data & 4) != 0);
            }
            _ => {}
        }
    }

    fn lastmisn_control_w(&mut self, data: u8) {
        self.main_bank = data & self.main_bank_mask;
        self.scroll[0] = (data >> 5) & 1;
        self.scroll[2] = (data >> 6) & 1;
        let hold_reset = (data & 0x80) == 0;
        if self.sub_in_reset && !hold_reset {
            self.sub_reset_pending = true;
        }
        self.sub_in_reset = hold_reset;
    }

    fn shackled_control_w(&mut self, data: u8) {
        self.main_bank = data & self.main_bank_mask;
        self.scroll[0] = (data >> 5) & 1;
        self.scroll[2] = (data >> 6) & 1;
    }

    // ---- I8751 MCU interface ----

    #[inline]
    fn i8751_hi_r(&self) -> u8 {
        (self.i8751_return >> 8) as u8
    }

    #[inline]
    fn i8751_lo_r(&self) -> u8 {
        (self.i8751_return & 0xFF) as u8
    }

    #[inline]
    fn i8751_lo_w(&mut self, data: u8) {
        self.i8751_value = (self.i8751_value & 0xFF00) | u16::from(data);
    }

    fn i8751_hi_w(&mut self, data: u8) {
        self.i8751_value = (self.i8751_value & 0x00FF) | (u16::from(data) << 8);
        match self.variant {
            Dec8Variant::Gondo | Dec8Variant::Garyoret => {
                self.mcu_int1 = true;
                self.mcu_int1_clear_mcycles = 3;
            }
            Dec8Variant::Ghostb | Dec8Variant::Meikyuh => {
                self.mcu_int1 = true;
                self.mcu_int1_clear_mcycles = 29;
            }
            Dec8Variant::Lastmisn
            | Dec8Variant::Shackled
            | Dec8Variant::Csilver
            | Dec8Variant::Srdarwin => {
                if (self.i8751_p2 & 2) != 0 {
                    self.mcu_int1 = true;
                }
            }
            Dec8Variant::Oscar | Dec8Variant::Cobracom => {}
        }
    }

    fn mcu_p2_w(&mut self, data: u8) {
        let fall = !data & self.i8751_p2;
        let rise = data & !self.i8751_p2;
        self.i8751_p2 = data;

        match self.variant {
            Dec8Variant::Srdarwin => {
                if (fall & 0x10) != 0 {
                    self.i8751_port0 = (self.i8751_value >> 8) as u8;
                }
                if (fall & 0x20) != 0 {
                    self.i8751_port0 = (self.i8751_value & 0xFF) as u8;
                }
                if (fall & 0x40) != 0 {
                    self.i8751_return =
                        (self.i8751_return & 0x00FF) | (u16::from(self.i8751_port0) << 8);
                }
                if (fall & 0x80) != 0 {
                    self.i8751_return = (self.i8751_return & 0xFF00) | u16::from(self.i8751_port0);
                }
                if (data & 0x02) == 0 {
                    self.mcu_int1 = false;
                }
            }
            Dec8Variant::Gondo
            | Dec8Variant::Garyoret
            | Dec8Variant::Ghostb
            | Dec8Variant::Meikyuh => {
                if (fall & 0x10) != 0 {
                    self.i8751_port0 = (self.i8751_value >> 8) as u8;
                }
                if (fall & 0x20) != 0 {
                    self.i8751_port1 = (self.i8751_value & 0xFF) as u8;
                }
                if (fall & 0x40) != 0 {
                    self.i8751_return =
                        (self.i8751_return & 0x00FF) | (u16::from(self.i8751_port0) << 8);
                }
                if (fall & 0x80) != 0 {
                    self.i8751_return = (self.i8751_return & 0xFF00) | u16::from(self.i8751_port1);
                }
                if (rise & 0x04) != 0 && self.secclr {
                    self.main_irq = true;
                }
            }
            Dec8Variant::Lastmisn | Dec8Variant::Shackled => {
                if (fall & 0x10) != 0 {
                    self.i8751_port0 = (self.i8751_value >> 8) as u8;
                }
                if (fall & 0x20) != 0 {
                    self.i8751_port1 = (self.i8751_value & 0xFF) as u8;
                }
                if (fall & 0x40) != 0 {
                    self.i8751_return =
                        (self.i8751_return & 0x00FF) | (u16::from(self.i8751_port0) << 8);
                }
                if (fall & 0x80) != 0 {
                    self.i8751_return = (self.i8751_return & 0xFF00) | u16::from(self.i8751_port1);
                }
                if (rise & 0x04) != 0 {
                    self.main_firq = true;
                    self.sub_firq = true;
                }
                if (data & 0x01) == 0 {
                    self.mcu_int0 = false;
                }
                if (data & 0x02) == 0 {
                    self.mcu_int1 = false;
                }
            }
            Dec8Variant::Csilver => {
                if (fall & 0x10) != 0 {
                    self.i8751_port0 = (self.i8751_value >> 8) as u8;
                }
                if (fall & 0x20) != 0 {
                    self.i8751_port1 = (self.i8751_value & 0xFF) as u8;
                }
                if (fall & 0x40) != 0 {
                    self.i8751_return =
                        (self.i8751_return & 0x00FF) | (u16::from(self.i8751_port0) << 8);
                }
                if (fall & 0x80) != 0 {
                    self.i8751_return = (self.i8751_return & 0xFF00) | u16::from(self.i8751_port1);
                }
                if (rise & 0x04) != 0 {
                    self.main_firq = true;
                    self.sub_firq = true;
                }
                if (data & 0x02) == 0 {
                    self.mcu_int1 = false;
                }
            }
            Dec8Variant::Oscar | Dec8Variant::Cobracom => {}
        }
    }

    // ---- Input port builders ----

    #[inline]
    fn coin1_pressed(&self) -> bool {
        self.input.pads[0].has(ArcadePad::COIN)
    }

    #[inline]
    fn coin2_pressed(&self) -> bool {
        self.input.pads[1].has(ArcadePad::COIN)
    }

    #[inline]
    fn coin3_pressed(&self) -> bool {
        self.input.pads[2].has(ArcadePad::COIN)
    }

    #[inline]
    fn service_pressed(&self) -> bool {
        self.input.service_active
            || self.input.pads[0].has(ArcadePad::SERVICE)
            || self.input.pads[1].has(ArcadePad::SERVICE)
    }

    fn update_coin_edge_irq(&mut self) {
        let active = self.coin1_pressed() || self.coin2_pressed() || self.service_pressed();
        match self.variant {
            Dec8Variant::Lastmisn | Dec8Variant::Shackled => {
                if active && !self.coin_state {
                    self.mcu_int0 = true;
                }
                self.coin_state = active;
            }
            Dec8Variant::Oscar => {
                if active && !self.coin_state {
                    self.main_nmi = true;
                }
                self.coin_state = active;
            }
            _ => {}
        }
    }

    fn read_coin_port(&self) -> u8 {
        let mut v = 0xFFu8;
        match self.variant {
            Dec8Variant::Lastmisn | Dec8Variant::Srdarwin => {
                if self.coin2_pressed() {
                    v &= !0x20;
                }
                if self.coin1_pressed() {
                    v &= !0x40;
                }
                if self.service_pressed() {
                    v &= !0x80;
                }
            }
            Dec8Variant::Shackled => {
                if self.coin1_pressed() {
                    v &= !0x20;
                }
                if self.coin2_pressed() {
                    v &= !0x40;
                }
                if self.service_pressed() {
                    v &= !0x80;
                }
            }
            Dec8Variant::Gondo | Dec8Variant::Garyoret => {
                if self.service_pressed() {
                    v &= !0x10;
                }
                if self.coin1_pressed() {
                    v &= !0x20;
                }
                if self.coin2_pressed() {
                    v &= !0x40;
                }
            }
            Dec8Variant::Ghostb => {
                if self.service_pressed() {
                    v &= !0x10;
                }
                if self.coin1_pressed() {
                    v &= !0x20;
                }
                if self.coin2_pressed() {
                    v &= !0x40;
                }
                if self.is_ghostb_3p && self.coin3_pressed() {
                    v &= !0x80;
                }
            }
            Dec8Variant::Meikyuh => {
                if self.service_pressed() {
                    v &= !0x10;
                }
                if self.coin2_pressed() {
                    v &= !0x40;
                }
                if self.coin1_pressed() {
                    v &= !0x80;
                }
            }
            Dec8Variant::Csilver => {
                if self.service_pressed() {
                    v &= !0x10;
                }
                if self.coin2_pressed() {
                    v &= !0x20;
                }
                if self.coin1_pressed() {
                    v &= !0x40;
                }
            }
            Dec8Variant::Oscar | Dec8Variant::Cobracom => {}
        }
        v
    }

    #[inline]
    fn standard_stick_buttons(&self, player: usize, has_btn3: bool) -> u8 {
        let pad = self.input.pads[player];
        let mut v = 0xFFu8;
        if pad.has(ArcadePad::UP) {
            v &= !0x01;
        }
        if pad.has(ArcadePad::DOWN) {
            v &= !0x02;
        }
        if pad.has(ArcadePad::LEFT) {
            v &= !0x04;
        }
        if pad.has(ArcadePad::RIGHT) {
            v &= !0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        if has_btn3 && pad.has(ArcadePad::BTN3) {
            v &= !0x40;
        }
        v
    }

    fn gondo_player_io_r(&self, player: usize, offset: usize) -> u8 {
        let bit = self.rotary[player].anticlockwise();
        let mask = !(1u16 << bit) & 0x0FFF;
        match offset {
            0 => (mask & 0xFF) as u8,
            1 => {
                let joy = self.standard_stick_buttons(player, false) & 0x0F;
                (((mask >> 4) & 0xF0) as u8) | joy
            }
            _ => 0xFF,
        }
    }

    // ---- Main & Sub CPU memory maps ----

    fn read_main_banked(&self, addr: u16) -> u8 {
        let off = (usize::from(self.main_bank) << 14) + usize::from(addr - 0x4000);
        self.main_bank_rom.get(off).copied().unwrap_or(0xFF)
    }

    fn read_main(&mut self, addr: u16) -> u8 {
        if addr >= 0x8000 {
            return self.main_rom[usize::from(addr)];
        }
        if addr >= 0x4000 {
            return self.read_main_banked(addr);
        }

        match self.variant {
            Dec8Variant::Lastmisn | Dec8Variant::Shackled => match addr {
                0x0000..=0x0FFF => self.ram[usize::from(addr)],
                0x1000..=0x13FF => self.pal_ram[usize::from(addr - 0x1000)],
                0x1400..=0x17FF => self.pal_ram_ext[usize::from(addr - 0x1400)],
                0x1800 => self.standard_stick_buttons(0, self.variant == Dec8Variant::Lastmisn),
                0x1801 => self.standard_stick_buttons(1, self.variant == Dec8Variant::Lastmisn),
                0x1802 => {
                    let mut v = 0x7Fu8;
                    if self.input.pads[0].has(ArcadePad::START) {
                        v &= !0x04;
                    }
                    if self.input.pads[1].has(ArcadePad::START) {
                        v &= !0x08;
                    }
                    if self.in_vblank {
                        v |= 0x80;
                    }
                    v
                }
                0x1803 => self.effective_dsw0(),
                0x1804 => self.effective_dsw1(),
                0x1806 if self.variant == Dec8Variant::Lastmisn => self.i8751_hi_r(),
                0x1807 if self.variant == Dec8Variant::Lastmisn => self.i8751_lo_r(),
                0x2000..=0x27FF => self.videoram[usize::from(addr - 0x2000)],
                0x2800..=0x2FFF => self.spriteram[usize::from(addr - 0x2800)],
                0x3000..=0x37FF => self.ram2[usize::from(addr - 0x3000)],
                0x3800..=0x3FFF => self.bg_ram[usize::from(addr - 0x3800)],
                _ => 0xFF,
            },
            Dec8Variant::Csilver => match addr {
                0x0000..=0x0FFF => self.ram[usize::from(addr)],
                0x1000..=0x13FF => self.pal_ram[usize::from(addr - 0x1000)],
                0x1400..=0x17FF => self.pal_ram_ext[usize::from(addr - 0x1400)],
                0x1800 => self.standard_stick_buttons(1, false),
                0x1801 => self.standard_stick_buttons(0, false),
                0x1803 => {
                    let mut v = 0x7Fu8;
                    if self.input.pads[0].has(ArcadePad::START) {
                        v &= !0x04;
                    }
                    if self.input.pads[1].has(ArcadePad::START) {
                        v &= !0x08;
                    }
                    if self.in_vblank {
                        v |= 0x80;
                    }
                    v
                }
                0x1804 => self.effective_dsw1(),
                0x1805 => self.effective_dsw0(),
                0x1C00 => self.i8751_hi_r(),
                0x1E00 => self.i8751_lo_r(),
                0x2000..=0x27FF => self.videoram[usize::from(addr - 0x2000)],
                0x2800..=0x2FFF => self.spriteram[usize::from(addr - 0x2800)],
                0x3000..=0x37FF => self.ram2[usize::from(addr - 0x3000)],
                0x3800..=0x3FFF => self.bg_ram[usize::from(addr - 0x3800)],
                _ => 0xFF,
            },
            Dec8Variant::Gondo => match addr {
                0x0000..=0x17FF => self.ram[usize::from(addr)],
                0x1800..=0x1FFF => self.videoram[usize::from(addr - 0x1800)],
                0x2000..=0x27FF => self.bg_ram[usize::from(addr - 0x2000)],
                0x2800..=0x2BFF => self.pal_ram[usize::from(addr - 0x2800)],
                0x2C00..=0x2FFF => self.pal_ram_ext[usize::from(addr - 0x2C00)],
                0x3000..=0x37FF => self.spriteram[usize::from(addr - 0x3000)],
                0x3800 => self.effective_dsw0(),
                0x3801 => self.effective_dsw1(),
                0x380A..=0x380B => self.gondo_player_io_r(0, usize::from(addr - 0x380A)),
                0x380C..=0x380D => self.gondo_player_io_r(1, usize::from(addr - 0x380C)),
                0x380E => {
                    let mut v = 0xFFu8;
                    if self.input.pads[0].has(ArcadePad::START) {
                        v &= !0x01;
                    }
                    if self.input.pads[1].has(ArcadePad::START) {
                        v &= !0x02;
                    }
                    if self.in_vblank {
                        v &= !0x08;
                    }
                    v
                }
                0x380F => {
                    let mut v = 0xFFu8;
                    if self.input.pads[0].has(ArcadePad::BTN1) {
                        v &= !0x01;
                    }
                    if self.input.pads[0].has(ArcadePad::BTN2) {
                        v &= !0x02;
                    }
                    if self.input.pads[1].has(ArcadePad::BTN1) {
                        v &= !0x04;
                    }
                    if self.input.pads[1].has(ArcadePad::BTN2) {
                        v &= !0x08;
                    }
                    v
                }
                0x3838 => self.i8751_hi_r(),
                0x3839 => self.i8751_lo_r(),
                _ => 0xFF,
            },
            Dec8Variant::Garyoret => match addr {
                0x0000..=0x17FF => self.ram[usize::from(addr)],
                0x1800..=0x1FFF => self.videoram[usize::from(addr - 0x1800)],
                0x2000..=0x27FF => self.bg_ram[usize::from(addr - 0x2000)],
                0x2800..=0x2BFF => self.pal_ram[usize::from(addr - 0x2800)],
                0x2C00..=0x2FFF => self.pal_ram_ext[usize::from(addr - 0x2C00)],
                0x3000..=0x37FF => self.spriteram[usize::from(addr - 0x3000)],
                0x3800 => self.effective_dsw0(),
                0x3801 => self.effective_dsw1(),
                0x380A => {
                    let mut v = self.standard_stick_buttons(1, false) & 0x7F;
                    if self.in_vblank {
                        v |= 0x80;
                    }
                    v
                }
                0x380B => {
                    let mut v = self.standard_stick_buttons(0, false);
                    if self.input.pads[0].has(ArcadePad::START) {
                        v &= !0x40;
                    }
                    if self.input.pads[1].has(ArcadePad::START) {
                        v &= !0x80;
                    }
                    v
                }
                0x383A => self.i8751_hi_r(),
                0x383B => self.i8751_lo_r(),
                _ => 0xFF,
            },
            Dec8Variant::Ghostb | Dec8Variant::Meikyuh => match addr {
                0x0000..=0x17FF => self.ram[usize::from(addr)],
                0x1800..=0x1FFF => self.videoram[usize::from(addr - 0x1800)],
                0x2000..=0x27FF => self.bac_vram8_r(0, usize::from(addr - 0x2000)),
                0x2800..=0x2BFF => self.ram2[usize::from(addr - 0x2800)],
                0x2C00..=0x2FFF => self.bac_rowscroll8_r(0, usize::from(addr - 0x2C00)),
                0x3000..=0x37FF => self.spriteram[usize::from(addr - 0x3000)],
                0x3800 => self.standard_stick_buttons(0, false),
                0x3801 => self.standard_stick_buttons(1, false),
                0x3802 => {
                    if self.is_ghostb_3p {
                        self.standard_stick_buttons(2, false)
                    } else {
                        0xFF
                    }
                }
                0x3803 => {
                    let mut v = self.effective_dsw0() | 0x0B;
                    if !self.is_ghostb_no_start {
                        if self.input.pads[0].has(ArcadePad::START) {
                            v &= !0x01;
                        }
                        if self.input.pads[1].has(ArcadePad::START) {
                            v &= !0x02;
                        }
                    }
                    if self.in_vblank {
                        v &= !0x08;
                    }
                    v
                }
                0x3820 => self.effective_dsw1(),
                0x3830..=0x383F => self.bac_scrollreg8_r(0, usize::from(addr - 0x3830)),
                0x3840 => self.i8751_hi_r(),
                0x3860 => self.i8751_lo_r(),
                _ => 0xFF,
            },
            Dec8Variant::Oscar => match addr {
                0x0000..=0x1FFF => self.ram[usize::from(addr)],
                0x2000..=0x27FF => self.videoram[usize::from(addr - 0x2000)],
                0x2800..=0x2FFF => self.bac_vram8_r(0, usize::from(addr - 0x2800)),
                0x3000..=0x37FF => self.spriteram[usize::from(addr - 0x3000)],
                0x3800..=0x3BFF => self.pal_ram[usize::from(addr - 0x3800)],
                0x3C00 => {
                    let mut v = self.standard_stick_buttons(0, true);
                    if self.input.pads[0].has(ArcadePad::START) {
                        v &= !0x80;
                    }
                    v
                }
                0x3C01 => {
                    let mut v = self.standard_stick_buttons(1, true);
                    if self.input.pads[1].has(ArcadePad::START) {
                        v &= !0x80;
                    }
                    v
                }
                0x3C02 => {
                    let mut v = 0x7Fu8;
                    if self.coin2_pressed() {
                        v &= !0x01;
                    }
                    if self.coin1_pressed() {
                        v &= !0x02;
                    }
                    if self.service_pressed() {
                        v &= !0x04;
                    }
                    if self.in_vblank {
                        v |= 0x80;
                    }
                    v
                }
                0x3C03 => self.effective_dsw0(),
                0x3C04 => self.effective_dsw1(),
                _ => 0xFF,
            },
            Dec8Variant::Srdarwin => match addr {
                0x0000..=0x05FF => self.ram[usize::from(addr)],
                0x0600..=0x07FF => self.spriteram[usize::from(addr - 0x0600)],
                0x0800..=0x0FFF => self.videoram[usize::from(addr - 0x0800)],
                0x1000..=0x13FF => self.ram2[usize::from(addr - 0x1000)],
                0x1400..=0x17FF => self.bg_ram[usize::from(addr - 0x1400)],
                0x2000 => self.i8751_hi_r(),
                0x2001 => self.i8751_lo_r(),
                0x2800..=0x288F => self.pal_ram[usize::from(addr - 0x2800)],
                0x3000..=0x308F => self.pal_ram_ext[usize::from(addr - 0x3000)],
                0x3800 => self.effective_dsw0(),
                0x3801 => {
                    let pad = self.input.pads[0];
                    let mut v = 0xFFu8;
                    if pad.has(ArcadePad::RIGHT) {
                        v &= !0x01;
                    }
                    if pad.has(ArcadePad::LEFT) {
                        v &= !0x02;
                    }
                    if pad.has(ArcadePad::UP) {
                        v &= !0x04;
                    }
                    if pad.has(ArcadePad::DOWN) {
                        v &= !0x08;
                    }
                    if pad.has(ArcadePad::BTN1) {
                        v &= !0x10;
                    }
                    if pad.has(ArcadePad::BTN2) {
                        v &= !0x20;
                    }
                    if pad.has(ArcadePad::START) {
                        v &= !0x40;
                    }
                    if self.input.pads[1].has(ArcadePad::START) {
                        v &= !0x80;
                    }
                    v
                }
                0x3802 => {
                    let pad = self.input.pads[1];
                    let mut v = 0xBFu8;
                    if pad.has(ArcadePad::RIGHT) {
                        v &= !0x01;
                    }
                    if pad.has(ArcadePad::LEFT) {
                        v &= !0x02;
                    }
                    if pad.has(ArcadePad::UP) {
                        v &= !0x04;
                    }
                    if pad.has(ArcadePad::DOWN) {
                        v &= !0x08;
                    }
                    if pad.has(ArcadePad::BTN1) {
                        v &= !0x10;
                    }
                    if pad.has(ArcadePad::BTN2) {
                        v &= !0x20;
                    }
                    if self.in_vblank {
                        v |= 0x40;
                    }
                    v
                }
                0x3803 => self.effective_dsw1(),
                _ => 0xFF,
            },
            Dec8Variant::Cobracom => match addr {
                0x0000..=0x07FF => self.ram[usize::from(addr)],
                0x0800..=0x0FFF => self.bac_vram8_r(0, usize::from(addr - 0x0800)),
                0x1000..=0x17FF => self.bac_vram8_r(1, usize::from(addr - 0x1000)),
                0x1800..=0x1FFF => self.ram[usize::from(addr)],
                0x2000..=0x27FF => self.videoram[usize::from(addr - 0x2000)],
                0x2800..=0x2FFF => self.spriteram[usize::from(addr - 0x2800)],
                0x3000..=0x31FF => self.pal_ram[usize::from(addr - 0x3000)],
                0x3800 => {
                    let mut v = self.standard_stick_buttons(0, false);
                    if self.input.pads[0].has(ArcadePad::START) {
                        v &= !0x80;
                    }
                    v
                }
                0x3801 => {
                    let mut v = self.standard_stick_buttons(1, false);
                    if self.input.pads[1].has(ArcadePad::START) {
                        v &= !0x80;
                    }
                    v
                }
                0x3802 => self.effective_dsw0(),
                0x3803 => self.effective_dsw1(),
                0x3A00 => {
                    let mut v = 0xFFu8;
                    if self.coin1_pressed() {
                        v &= !0x01;
                    }
                    if self.coin2_pressed() {
                        v &= !0x02;
                    }
                    if self.service_pressed() {
                        v &= !0x04;
                    }
                    if self.in_vblank {
                        v &= !0x80;
                    }
                    v
                }
                _ => 0xFF,
            },
        }
    }

    fn write_main(&mut self, addr: u16, val: u8) {
        if addr >= 0x4000 {
            return;
        }
        match self.variant {
            Dec8Variant::Lastmisn | Dec8Variant::Shackled => match addr {
                0x0000..=0x0FFF => self.ram[usize::from(addr)] = val,
                0x1000..=0x13FF => self.pal_split_lo_w(usize::from(addr - 0x1000), val),
                0x1400..=0x17FF => self.pal_split_hi_w(usize::from(addr - 0x1400), val),
                0x1800 => self.sub_irq = false,
                0x1801 => self.main_irq = false,
                0x1802 => {
                    self.main_firq = false;
                    self.sub_firq = false;
                }
                0x1803 => self.main_irq = true,
                0x1804 => self.sub_irq = true,
                0x1805 => self.buffer_spriteram16_w(),
                0x1807 => self.flip_screen = val != 0,
                0x1809 => self.scroll[1] = val,
                0x180B => self.scroll[3] = val,
                0x180C => self.write_soundlatch(val),
                0x180D => {
                    if self.variant == Dec8Variant::Lastmisn {
                        self.lastmisn_control_w(val);
                    } else {
                        self.shackled_control_w(val);
                    }
                }
                0x180E if self.variant == Dec8Variant::Lastmisn => self.i8751_hi_w(val),
                0x180F if self.variant == Dec8Variant::Lastmisn => self.i8751_lo_w(val),
                0x2000..=0x27FF => self.videoram[usize::from(addr - 0x2000)] = val,
                0x2800..=0x2FFF => self.spriteram[usize::from(addr - 0x2800)] = val,
                0x3000..=0x37FF => self.ram2[usize::from(addr - 0x3000)] = val,
                0x3800..=0x3FFF => self.bg_ram[usize::from(addr - 0x3800)] = val,
                _ => {}
            },
            Dec8Variant::Csilver => match addr {
                0x0000..=0x0FFF => self.ram[usize::from(addr)] = val,
                0x1000..=0x13FF => self.pal_split_lo_w(usize::from(addr - 0x1000), val),
                0x1400..=0x17FF => self.pal_split_hi_w(usize::from(addr - 0x1400), val),
                0x1800 => self.sub_irq = false,
                0x1801 => self.main_irq = false,
                0x1802 => {
                    self.main_firq = false;
                    self.sub_firq = false;
                }
                0x1803 => self.main_irq = true,
                0x1804 => self.sub_irq = true,
                0x1805 => self.buffer_spriteram16_w(),
                0x1807 => self.flip_screen = val != 0,
                0x1808..=0x180B => self.scroll[usize::from(addr - 0x1808)] = val,
                0x180C => self.write_soundlatch(val),
                0x180D => self.main_bank = val & self.main_bank_mask,
                0x180E => self.i8751_hi_w(val),
                0x180F => self.i8751_lo_w(val),
                0x2000..=0x27FF => self.videoram[usize::from(addr - 0x2000)] = val,
                0x2800..=0x2FFF => self.spriteram[usize::from(addr - 0x2800)] = val,
                0x3000..=0x37FF => self.ram2[usize::from(addr - 0x3000)] = val,
                0x3800..=0x3FFF => self.bg_ram[usize::from(addr - 0x3800)] = val,
                _ => {}
            },
            Dec8Variant::Gondo => match addr {
                0x0000..=0x17FF => self.ram[usize::from(addr)] = val,
                0x1800..=0x1FFF => self.videoram[usize::from(addr - 0x1800)] = val,
                0x2000..=0x27FF => self.bg_ram[usize::from(addr - 0x2000)] = val,
                0x2800..=0x2BFF => self.pal_split_lo_w(usize::from(addr - 0x2800), val),
                0x2C00..=0x2FFF => self.pal_split_hi_w(usize::from(addr - 0x2C00), val),
                0x3000..=0x37FF => self.spriteram[usize::from(addr - 0x3000)] = val,
                0x3810 => self.write_soundlatch(val),
                0x3818..=0x382F => self.gondo_scroll_w(usize::from(addr - 0x3818), val),
                0x3830 => self.gondo_bank_w(val),
                0x383A => self.i8751_hi_w(val),
                0x383B => self.i8751_lo_w(val),
                _ => {}
            },
            Dec8Variant::Garyoret => match addr {
                0x0000..=0x17FF => self.ram[usize::from(addr)] = val,
                0x1800..=0x1FFF => self.videoram[usize::from(addr - 0x1800)] = val,
                0x2000..=0x27FF => self.bg_ram[usize::from(addr - 0x2000)] = val,
                0x2800..=0x2BFF => self.pal_split_lo_w(usize::from(addr - 0x2800), val),
                0x2C00..=0x2FFF => self.pal_split_hi_w(usize::from(addr - 0x2C00), val),
                0x3000..=0x37FF => self.spriteram[usize::from(addr - 0x3000)] = val,
                0x3810 => self.write_soundlatch(val),
                0x3818..=0x382F => self.gondo_scroll_w(usize::from(addr - 0x3818), val),
                0x3830 => self.gondo_bank_w(val),
                0x3838 => self.i8751_hi_w(val),
                0x3839 => self.i8751_lo_w(val),
                _ => {}
            },
            Dec8Variant::Ghostb | Dec8Variant::Meikyuh => match addr {
                0x0000..=0x17FF => self.ram[usize::from(addr)] = val,
                0x1800..=0x1FFF => self.videoram[usize::from(addr - 0x1800)] = val,
                0x2000..=0x27FF => self.bac_vram8_w(0, usize::from(addr - 0x2000), val),
                0x2800..=0x2BFF => self.ram2[usize::from(addr - 0x2800)] = val,
                0x2C00..=0x2FFF => self.bac_rowscroll8_w(0, usize::from(addr - 0x2C00), val),
                0x3000..=0x37FF => self.spriteram[usize::from(addr - 0x3000)] = val,
                0x3800 => self.write_soundlatch(val),
                0x3820..=0x3827 => self.bac_ctrlreg8_w(0, usize::from(addr - 0x3820), val),
                0x3830..=0x383F => self.bac_scrollreg8_w(0, usize::from(addr - 0x3830), val),
                0x3840 => self.ghostb_bank_w(val),
                0x3860 => self.i8751_hi_w(val),
                0x3861 => self.i8751_lo_w(val),
                _ => {}
            },
            Dec8Variant::Oscar => match addr {
                0x0000..=0x1FFF => self.ram[usize::from(addr)] = val,
                0x2000..=0x27FF => self.videoram[usize::from(addr - 0x2000)] = val,
                0x2800..=0x2FFF => self.bac_vram8_w(0, usize::from(addr - 0x2800), val),
                0x3000..=0x37FF => self.spriteram[usize::from(addr - 0x3000)] = val,
                0x3800..=0x3BFF => self.pal_be16_w(usize::from(addr - 0x3800), val),
                0x3C00..=0x3C07 => self.bac_ctrlreg8_w(0, usize::from(addr - 0x3C00), val),
                0x3C10..=0x3C1F => self.bac_scrollreg8_w(0, usize::from(addr - 0x3C10), val),
                0x3C80 => self.buffer_spriteram16_w(),
                0x3D00 => self.main_bank = val & self.main_bank_mask,
                0x3D80 => self.write_soundlatch(val),
                0x3E00 => self.main_nmi = false,
                0x3E80 => self.sub_irq = true,
                0x3E81 => self.main_irq = false,
                0x3E82 => self.main_irq = true,
                0x3E83 => self.sub_irq = false,
                _ => {}
            },
            Dec8Variant::Srdarwin => match addr {
                0x0000..=0x05FF => self.ram[usize::from(addr)] = val,
                0x0600..=0x07FF => self.spriteram[usize::from(addr - 0x0600)] = val,
                0x0800..=0x0FFF => self.videoram[usize::from(addr - 0x0800)] = val,
                0x1000..=0x13FF => self.ram2[usize::from(addr - 0x1000)] = val,
                0x1400..=0x17FF => self.bg_ram[usize::from(addr - 0x1400)] = val,
                0x1800 => self.i8751_hi_w(val),
                0x1801 => self.i8751_lo_w(val),
                0x1804 => {
                    self.buffered_spriteram8[..0x200].copy_from_slice(&self.spriteram[..0x200]);
                }
                0x1805 => {
                    self.main_bank = (val >> 5) & self.main_bank_mask;
                    self.scroll[0] = val & 0x0F;
                }
                0x1806 => self.scroll[1] = val,
                0x2000 => self.write_soundlatch(val),
                0x2001 => self.flip_screen = val != 0,
                0x2800..=0x288F => self.pal_split_lo_w(usize::from(addr - 0x2800), val),
                0x3000..=0x308F => self.pal_split_hi_w(usize::from(addr - 0x3000), val),
                _ => {}
            },
            Dec8Variant::Cobracom => match addr {
                0x0000..=0x07FF => self.ram[usize::from(addr)] = val,
                0x0800..=0x0FFF => self.bac_vram8_w(0, usize::from(addr - 0x0800), val),
                0x1000..=0x17FF => self.bac_vram8_w(1, usize::from(addr - 0x1000), val),
                0x1800..=0x1FFF => self.ram[usize::from(addr)] = val,
                0x2000..=0x27FF => self.videoram[usize::from(addr - 0x2000)] = val,
                0x2800..=0x2FFF => self.spriteram[usize::from(addr - 0x2800)] = val,
                0x3000..=0x31FF => self.pal_be16_w(usize::from(addr - 0x3000), val),
                0x3800..=0x3807 => self.bac_ctrlreg8_w(0, usize::from(addr - 0x3800), val),
                0x3810..=0x381F => self.bac_scrollreg8_w(0, usize::from(addr - 0x3810), val),
                0x3A00..=0x3A07 => self.bac_ctrlreg8_w(1, usize::from(addr - 0x3A00), val),
                0x3A10..=0x3A1F => self.bac_scrollreg8_w(1, usize::from(addr - 0x3A10), val),
                0x3C00 => self.main_bank = val & self.main_bank_mask,
                0x3C02 => self.buffer_spriteram16_w(),
                0x3E00 => self.write_soundlatch(val),
                _ => {}
            },
        }
    }

    fn read_sub(&mut self, addr: u16) -> u8 {
        if addr >= 0x4000 {
            return self.sub_rom.get(usize::from(addr)).copied().unwrap_or(0xFF);
        }
        match self.variant {
            Dec8Variant::Lastmisn | Dec8Variant::Shackled => match addr {
                0x0000..=0x0FFF => self.ram[usize::from(addr)],
                0x1000..=0x13FF => self.pal_ram[usize::from(addr - 0x1000)],
                0x1400..=0x17FF => self.pal_ram_ext[usize::from(addr - 0x1400)],
                0x1800 => self.standard_stick_buttons(0, self.variant == Dec8Variant::Lastmisn),
                0x1801 => self.standard_stick_buttons(1, self.variant == Dec8Variant::Lastmisn),
                0x1802 => {
                    let mut v = 0x7Fu8;
                    if self.input.pads[0].has(ArcadePad::START) {
                        v &= !0x04;
                    }
                    if self.input.pads[1].has(ArcadePad::START) {
                        v &= !0x08;
                    }
                    if self.in_vblank {
                        v |= 0x80;
                    }
                    v
                }
                0x1803 => self.effective_dsw0(),
                0x1804 => self.effective_dsw1(),
                0x1806 => self.i8751_hi_r(),
                0x1807 => self.i8751_lo_r(),
                0x2000..=0x27FF => self.videoram[usize::from(addr - 0x2000)],
                0x2800..=0x2FFF if self.variant == Dec8Variant::Shackled => {
                    self.spriteram[usize::from(addr - 0x2800)]
                }
                0x3000..=0x37FF => self.ram2[usize::from(addr - 0x3000)],
                0x3800..=0x3FFF => self.bg_ram[usize::from(addr - 0x3800)],
                _ => 0xFF,
            },
            Dec8Variant::Csilver => match addr {
                0x0000..=0x0FFF => self.ram[usize::from(addr)],
                0x1000..=0x13FF => self.pal_ram[usize::from(addr - 0x1000)],
                0x1400..=0x17FF => self.pal_ram_ext[usize::from(addr - 0x1400)],
                0x1803 => {
                    let mut v = 0x7Fu8;
                    if self.input.pads[0].has(ArcadePad::START) {
                        v &= !0x04;
                    }
                    if self.input.pads[1].has(ArcadePad::START) {
                        v &= !0x08;
                    }
                    if self.in_vblank {
                        v |= 0x80;
                    }
                    v
                }
                0x1804 => self.effective_dsw1(),
                0x1805 => self.effective_dsw0(),
                0x2000..=0x27FF => self.videoram[usize::from(addr - 0x2000)],
                0x2800..=0x2FFF => self.spriteram[usize::from(addr - 0x2800)],
                0x3000..=0x37FF => self.ram2[usize::from(addr - 0x3000)],
                0x3800..=0x3FFF => self.bg_ram[usize::from(addr - 0x3800)],
                _ => 0xFF,
            },
            Dec8Variant::Oscar => match addr {
                0x0000..=0x0EFF => self.ram[usize::from(addr)],
                0x0F00..=0x0FFF => self.sub_private_ram[usize::from(addr - 0x0F00)],
                0x1000..=0x1FFF => self.ram[usize::from(addr)],
                _ => 0xFF,
            },
            _ => 0xFF,
        }
    }

    fn write_sub(&mut self, addr: u16, val: u8) {
        if addr >= 0x4000 {
            return;
        }
        match self.variant {
            Dec8Variant::Lastmisn | Dec8Variant::Shackled => match addr {
                0x0000..=0x0FFF => self.ram[usize::from(addr)] = val,
                0x1000..=0x13FF => self.pal_split_lo_w(usize::from(addr - 0x1000), val),
                0x1400..=0x17FF => self.pal_split_hi_w(usize::from(addr - 0x1400), val),
                0x1800 => self.sub_irq = false,
                0x1801 => self.main_irq = false,
                0x1802 => {
                    self.main_firq = false;
                    self.sub_firq = false;
                }
                0x1803 => self.main_irq = true,
                0x1804 => self.sub_irq = true,
                0x1805 => self.buffer_spriteram16_w(),
                0x1807 => self.flip_screen = val != 0,
                0x1809 if self.variant == Dec8Variant::Shackled => self.scroll[1] = val,
                0x180B if self.variant == Dec8Variant::Shackled => self.scroll[3] = val,
                0x180C => self.write_soundlatch(val),
                0x180D if self.variant == Dec8Variant::Shackled => self.shackled_control_w(val),
                0x180E => self.i8751_hi_w(val),
                0x180F => self.i8751_lo_w(val),
                0x2000..=0x27FF => self.videoram[usize::from(addr - 0x2000)] = val,
                0x2800..=0x2FFF => self.spriteram[usize::from(addr - 0x2800)] = val,
                0x3000..=0x37FF => self.ram2[usize::from(addr - 0x3000)] = val,
                0x3800..=0x3FFF => self.bg_ram[usize::from(addr - 0x3800)] = val,
                _ => {}
            },
            Dec8Variant::Csilver => match addr {
                0x0000..=0x0FFF => self.ram[usize::from(addr)] = val,
                0x1000..=0x13FF => self.pal_split_lo_w(usize::from(addr - 0x1000), val),
                0x1400..=0x17FF => self.pal_split_hi_w(usize::from(addr - 0x1400), val),
                0x1800 => self.sub_irq = false,
                0x1801 => self.main_irq = false,
                0x1802 => {
                    self.main_firq = false;
                    self.sub_firq = false;
                }
                0x1803 => self.main_irq = true,
                0x1804 => self.sub_irq = true,
                0x1805 => self.buffer_spriteram16_w(),
                0x180C => self.write_soundlatch(val),
                0x2000..=0x27FF => self.videoram[usize::from(addr - 0x2000)] = val,
                0x2800..=0x2FFF => self.spriteram[usize::from(addr - 0x2800)] = val,
                0x3000..=0x37FF => self.ram2[usize::from(addr - 0x3000)] = val,
                0x3800..=0x3FFF => self.bg_ram[usize::from(addr - 0x3800)] = val,
                _ => {}
            },
            Dec8Variant::Oscar => match addr {
                0x0000..=0x0EFF => self.ram[usize::from(addr)] = val,
                0x0F00..=0x0FFF => self.sub_private_ram[usize::from(addr - 0x0F00)] = val,
                0x1000..=0x1FFF => self.ram[usize::from(addr)] = val,
                0x3E80 => self.sub_irq = true,
                0x3E81 => self.main_irq = false,
                0x3E82 => self.main_irq = true,
                0x3E83 => self.sub_irq = false,
                _ => {}
            },
            _ => {}
        }
    }

    // ---- Audio CPU memory map ----

    fn read_audio(&mut self, addr: u16) -> u8 {
        if addr >= 0x8000 {
            return self.audio_rom[usize::from(addr)];
        }
        match self.variant {
            Dec8Variant::Csilver => match addr {
                0x0000..=0x07FF => self.audio_ram[usize::from(addr)],
                0x3000 => self.read_soundlatch(),
                0x3400 => {
                    self.msm.set_reset(false);
                    0
                }
                0x4000..=0x7FFF => {
                    let off = (usize::from(self.sound_bank & 1) << 14) + usize::from(addr - 0x4000);
                    self.audio_rom[off]
                }
                _ => 0xFF,
            },
            Dec8Variant::Lastmisn | Dec8Variant::Shackled => match addr {
                0x0000..=0x05FF => self.audio_ram[usize::from(addr)],
                0x3000 => self.read_soundlatch(),
                _ => 0xFF,
            },
            _ => match addr {
                0x0000..=0x05FF => self.audio_ram[usize::from(addr)],
                0x6000 => self.read_soundlatch(),
                _ => 0xFF,
            },
        }
    }

    fn write_audio(&mut self, addr: u16, val: u8) {
        match self.variant {
            Dec8Variant::Csilver => match addr {
                0x0000..=0x07FF => self.audio_ram[usize::from(addr)] = val,
                0x0800..=0x0801 => self.ym2203.write_port((addr & 1) as u8, val),
                0x1000..=0x1001 => self.opl.write_port((addr & 1) as u8, val),
                0x1800 => {
                    self.msm_next = val;
                    self.csilver_audio_irq = false;
                }
                0x2000 => self.sound_bank = (val >> 3) & 1,
                _ => {}
            },
            Dec8Variant::Lastmisn | Dec8Variant::Shackled => match addr {
                0x0000..=0x05FF => self.audio_ram[usize::from(addr)] = val,
                0x0800..=0x0801 => self.ym2203.write_port((addr & 1) as u8, val),
                0x1000..=0x1001 => self.opl.write_port((addr & 1) as u8, val),
                _ => {}
            },
            _ => match addr {
                0x0000..=0x05FF => self.audio_ram[usize::from(addr)] = val,
                0x2000..=0x2001 => self.ym2203.write_port((addr & 1) as u8, val),
                0x4000..=0x4001 => self.opl.write_port((addr & 1) as u8, val),
                _ => {}
            },
        }
    }

    #[inline]
    fn audio_nmi_line(&self) -> bool {
        if self.variant.uses_ghostb_timing() {
            self.audio_nmi_pulse
        } else {
            self.sound_latch_pending
        }
    }

    #[inline]
    fn audio_irq_line(&self) -> bool {
        if self.variant == Dec8Variant::Csilver {
            self.csilver_audio_irq
        } else {
            self.ym2203.irq() || self.opl.irq()
        }
    }

    // ---- Sound chip stepping ----

    fn step_sound_chips(&mut self, master_ticks: u32, render_audio: bool) {
        let routes = if self.variant == Dec8Variant::Csilver { (0.20, 0.10) } else { (0.40, 0.20) };
        let (fm, ssg) = (route(routes.0, YM2203_FM), route(routes.1, YM2203_SSG));
        self.ym2203_clk_acc += master_ticks / TICKS_PER_1_5MHZ;
        let ym_div = self.ym2203.clocks_per_sample().max(1);
        while self.ym2203_clk_acc >= ym_div {
            self.ym2203_clk_acc -= ym_div;
            if render_audio {
                self.ym2203_buf.push(half(self.ym2203.step_sample_mixed(fm, ssg)));
            } else {
                self.ym2203.step_timers_only(1);
            }
        }

        self.opl_clk_acc += master_ticks / TICKS_PER_3MHZ;
        let opl_div = self.opl.clocks_per_sample().max(1);
        while self.opl_clk_acc >= opl_div {
            self.opl_clk_acc -= opl_div;
            if render_audio {
                self.opl_buf.push(self.opl.step_sample());
            } else {
                self.opl.step_timers_only(1);
            }
        }

        if self.variant == Dec8Variant::Csilver {
            self.msm_tick_acc += master_ticks;
            while self.msm_tick_acc >= TICKS_PER_MSM_VCK {
                self.msm_tick_acc -= TICKS_PER_MSM_VCK;
                self.msm_toggle ^= 1;
                if self.msm_toggle != 0 {
                    self.csilver_audio_irq = true;
                }
                self.msm.write_data(self.msm_next >> 4);
                self.msm_next = self.msm_next.wrapping_shl(4);
                let sample = self.msm.step_vck();
                if render_audio {
                    self.msm_buf.push(sample);
                }
            }
        }
    }

    // ---- Video rendering ----

    fn draw_fix_layer(&mut self, flip: bool) {
        if self.char_gfx.count == 0 {
            return;
        }
        let w = self.screen.width() as usize;
        let h = self.screen.height() as usize;

        for sy in 0..h {
            let screen_y = sy + Y_CLIP_TOP as usize;
            let map_y = if flip { 255 - screen_y } else { screen_y };
            let row = map_y >> 3;
            let py = map_y & 7;
            for sx in 0..w {
                let map_x = if flip { 255 - sx } else { sx };
                let col = map_x >> 3;
                let px = map_x & 7;
                let tile_idx = row * 32 + col;

                let (code, pal_base) = match self.variant {
                    Dec8Variant::Cobracom => {
                        let offs = tile_idx << 1;
                        let word =
                            u16::from_be_bytes([self.videoram[offs], self.videoram[offs + 1]]);
                        let color = usize::from((word & 0xE000) >> 13);
                        (usize::from(word & 0x0FFF), color << 2)
                    }
                    Dec8Variant::Ghostb | Dec8Variant::Meikyuh => {
                        let offs = tile_idx << 1;
                        let word =
                            u16::from_be_bytes([self.videoram[offs], self.videoram[offs + 1]]);
                        let color = usize::from((word & 0x0C00) >> 10);
                        (usize::from(word & 0x03FF), color << 3)
                    }
                    Dec8Variant::Oscar => {
                        let offs = tile_idx << 1;
                        let word =
                            u16::from_be_bytes([self.videoram[offs], self.videoram[offs + 1]]);
                        let color = usize::from((word & 0xF000) >> 14);
                        (usize::from(word & 0x0FFF), 256 + (color << 3))
                    }
                    Dec8Variant::Lastmisn | Dec8Variant::Shackled | Dec8Variant::Csilver => {
                        let offs = tile_idx << 1;
                        let word =
                            u16::from_be_bytes([self.videoram[offs], self.videoram[offs + 1]]);
                        let color = usize::from((word & 0xC000) >> 14);
                        (usize::from(word & 0x0FFF), color << 3)
                    }
                    Dec8Variant::Gondo | Dec8Variant::Garyoret => {
                        let offs = tile_idx << 1;
                        let word =
                            u16::from_be_bytes([self.videoram[offs], self.videoram[offs + 1]]);
                        let color = usize::from((word & 0x7000) >> 12);
                        (usize::from(word & 0x0FFF), color << 3)
                    }
                    Dec8Variant::Srdarwin => {
                        let code = usize::from(self.videoram[tile_idx]);
                        (code, 128)
                    }
                };

                let pen = self.char_gfx.tile(code)[py * 8 + px];
                if pen != 0 {
                    let rgba = self.palette.get(pal_base + usize::from(pen));
                    self.screen.set_pixel(sx as u32, sy as u32, rgba);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_custom_bg_32x32(
        &mut self,
        lastmisn_scan: bool,
        flip: bool,
        col_base: usize,
        category_filter: Option<u8>,
        pen_mask: u16,
        priority: u8,
        pmask: u8,
    ) {
        if self.tile1_gfx.count == 0 {
            return;
        }
        let scrollx = ((usize::from(self.scroll[0]) << 8) + usize::from(self.scroll[1])) & 0x1FF;
        let scrolly = ((usize::from(self.scroll[2]) << 8) + usize::from(self.scroll[3])) & 0x1FF;
        let w = self.screen.width() as usize;
        let h = self.screen.height() as usize;

        for sy in 0..h {
            let screen_y = sy + Y_CLIP_TOP as usize;
            let base_y = if flip { 255 - screen_y } else { screen_y };
            let map_y = (base_y + scrolly) & 0x1FF;
            let row = map_y >> 4;
            let py = map_y & 15;

            for sx in 0..w {
                let base_x = if flip { 255 - sx } else { sx };
                let map_x = (base_x + scrollx) & 0x1FF;
                let col = map_x >> 4;
                let px = map_x & 15;

                let tile_idx = if lastmisn_scan {
                    (col & 0x0F) + ((row & 0x0F) << 4) + ((col & 0x10) << 4) + ((row & 0x10) << 5)
                } else {
                    row * 32 + col
                };

                let offs = tile_idx << 1;
                let word = u16::from_be_bytes([self.bg_ram[offs], self.bg_ram[offs + 1]]);
                let color = usize::from(word >> 12);
                if let Some(wanted_cat) = category_filter {
                    let cat = u8::from((color & 8) != 0);
                    if cat != wanted_cat {
                        continue;
                    }
                }

                let code = usize::from(word & 0x0FFF);
                let pen = self.tile1_gfx.tile(code)[py * 16 + px];
                if (pen_mask & (1u16 << (pen & 0x0F))) == 0 {
                    continue;
                }

                let rgba = self.palette.get(col_base + (color << 4) + usize::from(pen));
                if priority != 0 {
                    self.screen.set_pixel_with_prio(sx as u32, sy as u32, rgba, priority, pmask);
                } else {
                    self.screen.set_pixel(sx as u32, sy as u32, rgba);
                }
            }
        }
    }

    fn draw_srdarwin_bg(&mut self, flip: bool, layer0: bool, priority: u8) {
        if self.tile1_gfx.count == 0 {
            return;
        }
        let scrollx = ((usize::from(self.scroll[0]) << 8) + usize::from(self.scroll[1])) & 0x1FF;
        let w = self.screen.width() as usize;
        let h = self.screen.height() as usize;

        for sy in 0..h {
            let screen_y = sy + Y_CLIP_TOP as usize;
            let map_y = if flip { 255 - screen_y } else { screen_y } & 0xFF;
            let row = map_y >> 4;
            let py = map_y & 15;

            for sx in 0..w {
                let base_x = if flip { 255 - sx } else { sx };
                let map_x = (base_x + scrollx) & 0x1FF;
                let col = map_x >> 4;
                let px = map_x & 15;

                let tile_idx = row * 32 + col;
                let offs = tile_idx << 1;
                let word = u16::from_be_bytes([self.bg_ram[offs], self.bg_ram[offs + 1]]);
                let color = usize::from((word >> 12) & 3);
                let code = usize::from(word & 0x03FF);
                let pen = self.tile1_gfx.tile(code)[py * 16 + px];
                let bit = 1u16 << (pen & 0x0F);

                // MAME set_transmask (1 = transparent):
                // group 0: fg=0xffff, bg=0x0000
                // group 1/2: fg=0x00ff, bg=0xff00
                // group 3: fg=0x0000, bg=0xffff
                let trans_mask = match (color, layer0) {
                    (0, true) | (3, false) => 0xFFFFu16,
                    (0, false) | (3, true) => 0x0000u16,
                    (_, true) => 0x00FFu16,
                    (_, false) => 0xFF00u16,
                };
                if (trans_mask & bit) != 0 {
                    continue;
                }

                let rgba = self.palette.get((color << 4) + usize::from(pen));
                self.screen.set_pixel_with_prio(sx as u32, sy as u32, rgba, priority, 0xFF);
            }
        }
    }

    fn draw_srdarwin_sprites(&mut self, flip: bool) {
        if self.sprite_gfx.count == 0 {
            return;
        }
        let w = self.screen.width() as i32;
        let h = self.screen.height() as i32;

        let mut offs = 0x200isize - 4;
        while offs >= 0 {
            let o = offs as usize;
            let b0 = self.buffered_spriteram8[o];
            let b1 = self.buffered_spriteram8[o + 1];
            let b2 = self.buffered_spriteram8[o + 2];
            let b3 = self.buffered_spriteram8[o + 3];
            offs -= 4;

            let color = usize::from((b1 & 0x03) + ((b1 & 0x08) >> 1));
            let pri_mask = if color == 0 { 0x02u8 } else { 0x00u8 };
            let code = usize::from(b3) + (usize::from(b1 & 0xE0) << 3);
            if code == 0 || b0 == 0xF8 {
                continue;
            }

            let mut sy = i32::from(b0);
            let mut sx = 241 - i32::from(b2);
            let mut fx = (b1 & 0x04) != 0;
            let multi = (b1 & 0x10) != 0;
            let sy2;

            if flip {
                sy = 240 - sy;
                sx = 240 - sx;
                fx = !fx;
                sy2 = sy - 16;
            } else {
                sy2 = sy + 16;
            }

            let pal_base = 64 + (color << 3);
            let draws = if multi { [(code, sy), (code + 1, sy2)] } else { [(code, sy), (0, 0)] };
            let count = if multi { 2 } else { 1 };

            for &(tile_code, draw_y) in &draws[..count] {
                let y0 = draw_y - Y_CLIP_TOP;
                if sx >= w || sx + 16 <= 0 || y0 >= h || y0 + 16 <= 0 {
                    continue;
                }
                let tile = self.sprite_gfx.tile(tile_code);
                for py in 0..16i32 {
                    let dy = y0 + py;
                    if dy < 0 || dy >= h {
                        continue;
                    }
                    let src_y = if flip { 15 - py } else { py } as usize;
                    let row = src_y * 16;
                    for px in 0..16i32 {
                        let dx = sx + px;
                        if dx < 0 || dx >= w {
                            continue;
                        }
                        let src_x = if fx { 15 - px } else { px } as usize;
                        let pen = tile[row + src_x];
                        if pen == 0 {
                            continue;
                        }
                        if pri_mask != 0
                            && (self.screen.priority_at(dx as u32, dy as u32) & pri_mask) != 0
                        {
                            continue;
                        }
                        let rgba = self.palette.get(pal_base + usize::from(pen));
                        self.screen.set_pixel_with_prio(dx as u32, dy as u32, rgba, 0x80, 0xFF);
                    }
                }
            }
        }
    }

    fn draw_oscar_bac06(&mut self, layer0: bool) {
        if self.tile1_gfx.count == 0 {
            return;
        }
        let bac = &self.tilegen[0];
        let mut shape = (bac.ctrlreg[3] & 3) as usize;
        if shape == 3 {
            shape = 1;
        }
        let (num_cols, num_rows) = match shape {
            0 => (64usize, 16usize),
            1 => (32, 32),
            _ => (16, 64),
        };
        let map_w = num_cols * 16;
        let map_h = num_rows * 16;
        let w_mask = map_w - 1;
        let h_mask = map_h - 1;
        let row_major = (bac.ctrlreg[0] & 2) != 0;
        let scrollx = if !row_major {
            -i32::from(bac.scrollreg[0]) - 0x100
        } else {
            i32::from(bac.scrollreg[0])
        };
        let scrolly = i32::from(bac.scrollreg[1]);
        let row_en = (bac.ctrlreg[0] & 4) != 0;
        let col_en = (bac.ctrlreg[0] & 8) != 0;
        let col_shift = usize::from(bac.scrollreg[2] & 0x0F);
        let row_shift = usize::from(bac.scrollreg[3] & 0x0F);
        let flip = bac.flip_screen;

        let base_sy =
            if flip { (map_h as i32 - 256) - scrolly + Y_CLIP_TOP } else { scrolly + Y_CLIP_TOP };

        let screen_w = self.screen.width() as usize;
        let screen_h = self.screen.height() as usize;

        for sy in 0..screen_h {
            let src_y_raw = base_sy + sy as i32;
            let row_off = if row_en {
                let r_idx = ((src_y_raw as usize) >> row_shift) & (0x1FF >> row_shift);
                i32::from(bac.rowscroll[r_idx & 0x0FFF])
            } else {
                0
            };
            let mut src_x_raw = scrollx + row_off;
            if flip {
                src_x_raw = (map_w as i32 - 256) - src_x_raw;
            }

            for sx in 0..screen_w {
                let cur_x = src_x_raw + sx as i32;
                let col_off = if col_en {
                    let c_idx = (((cur_x as usize) >> 3) >> col_shift) & (0x3F >> col_shift);
                    i32::from(bac.colscroll[c_idx & 0x0FFF])
                } else {
                    0
                };

                let eff_y = (src_y_raw + col_off) as usize & h_mask;
                let eff_x = cur_x as usize & w_mask;
                let map_y = if flip { h_mask - eff_y } else { eff_y };
                let map_x = if flip { w_mask - eff_x } else { eff_x };

                let col = map_x >> 4;
                let row = map_y >> 4;
                let tile_idx = match shape {
                    0 => {
                        if !row_major {
                            let col_mask = num_cols - 1;
                            (row & 0x0F) + ((col_mask - (col & col_mask)) << 4)
                        } else {
                            (col & 0x0F) + ((row & 0x0F) << 4) + ((col & 0x1F0) << 4)
                        }
                    }
                    1 => (col & 0x0F) + ((row & 0x1F) << 4) + ((col & 0xF0) << 5),
                    _ => (col & 0x0F) + ((row & 0x3F) << 4) + ((col & 0x70) << 6),
                };

                let raw = bac.vram[tile_idx & 0x0FFF];
                let raw_col = usize::from(raw >> 12);
                let group = (raw_col >> 3) & 1;
                let colour = raw_col & 7;
                let code = usize::from(raw & 0x0FFF);

                let mut px = map_x & 15;
                let py = map_y & 15;
                if !row_major {
                    px = 15 - px;
                }
                let pen = self.tile1_gfx.tile(code)[py * 16 + px];

                // Group 0: LAYER1 draws all pens, LAYER0 draws none.
                // Group 1: LAYER1 draws pens 0..7, LAYER0 draws pens 8..15.
                let visible = if group == 0 {
                    !layer0
                } else if layer0 {
                    pen >= 8
                } else {
                    pen < 8
                };

                if visible {
                    let rgba = self.palette.get(384 + (colour << 4) + usize::from(pen));
                    self.screen.set_pixel(sx as u32, sy as u32, rgba);
                }
            }
        }
    }

    fn render_frame(&mut self) {
        self.screen.clear([0, 0, 0, 0xFF]);

        match self.variant {
            Dec8Variant::Lastmisn | Dec8Variant::Csilver => {
                let flip = self.flip_screen;
                self.spritegen_krn.flip_screen = flip;
                self.draw_custom_bg_32x32(true, flip, 768, None, 0xFFFF, 0, 0xFF);
                self.spritegen_krn.draw_sprites::<fn(&mut u32, &mut u8)>(
                    &mut self.screen,
                    &self.palette,
                    &self.sprite_gfx,
                    &self.buffered_spriteram16,
                    256,
                    Y_CLIP_TOP,
                    None,
                );
                self.draw_fix_layer(flip);
            }
            Dec8Variant::Shackled => {
                let flip = self.flip_screen;
                self.spritegen_krn.flip_screen = flip;
                // transmask(0, 0x000f, 0xfff0): LAYER1 = pens 0..3 (0x000F), LAYER0 = pens 4..15 (0xFFF0)
                self.draw_custom_bg_32x32(true, flip, 768, Some(0), 0x000F, 0, 0xFF);
                self.draw_custom_bg_32x32(true, flip, 768, Some(1), 0x000F, 0, 0xFF);
                self.draw_custom_bg_32x32(true, flip, 768, Some(0), 0xFFF0, 0, 0xFF);
                self.spritegen_krn.draw_sprites::<fn(&mut u32, &mut u8)>(
                    &mut self.screen,
                    &self.palette,
                    &self.sprite_gfx,
                    &self.buffered_spriteram16,
                    256,
                    Y_CLIP_TOP,
                    None,
                );
                self.draw_custom_bg_32x32(true, flip, 768, Some(1), 0xFFF0, 0, 0xFF);
                self.draw_fix_layer(flip);
            }
            Dec8Variant::Gondo => {
                let flip = self.flip_screen;
                self.spritegen_krn.flip_screen = flip;
                // transmask(0, 0x00ff, 0xff00): LAYER1 = pens 0..7 (prio 1), LAYER0 = pens 8..15 (prio 2)
                self.draw_custom_bg_32x32(false, flip, 768, None, 0x00FF, 0x01, 0xFF);
                self.draw_custom_bg_32x32(false, flip, 768, None, 0xFF00, 0x02, 0xFF);
                self.spritegen_krn.draw_sprites(
                    &mut self.screen,
                    &self.palette,
                    &self.sprite_gfx,
                    &self.buffered_spriteram16,
                    256,
                    Y_CLIP_TOP,
                    Some(|colour: &mut u32, pri_mask: &mut u8| {
                        *pri_mask = if (*colour & 8) != 0 { 0x02 } else { 0x00 };
                    }),
                );
                self.draw_fix_layer(flip);
            }
            Dec8Variant::Garyoret => {
                let flip = self.flip_screen;
                self.spritegen_krn.flip_screen = flip;
                self.draw_custom_bg_32x32(false, flip, 768, Some(0), 0xFFFF, 0, 0xFF);
                self.spritegen_krn.draw_sprites::<fn(&mut u32, &mut u8)>(
                    &mut self.screen,
                    &self.palette,
                    &self.sprite_gfx,
                    &self.buffered_spriteram16,
                    256,
                    Y_CLIP_TOP,
                    None,
                );
                self.draw_custom_bg_32x32(false, flip, 768, Some(1), 0xFFFF, 0, 0xFF);
                self.draw_fix_layer(flip);
            }
            Dec8Variant::Ghostb | Dec8Variant::Meikyuh => {
                let flip = self.flip_screen;
                self.tilegen[0].flip_screen = flip;
                self.spritegen_krn.flip_screen = flip;
                self.tilegen[0].draw(
                    &mut self.screen,
                    &self.palette,
                    &self.tile1_gfx,
                    &self.tile1_gfx,
                    512,
                    Y_CLIP_TOP,
                    DrawFlags::OPAQUE,
                    0,
                    0xFF,
                    |_, _, _| {},
                );
                self.spritegen_krn.draw_sprites::<fn(&mut u32, &mut u8)>(
                    &mut self.screen,
                    &self.palette,
                    &self.sprite_gfx,
                    &self.buffered_spriteram16,
                    256,
                    Y_CLIP_TOP,
                    None,
                );
                self.draw_fix_layer(flip);
            }
            Dec8Variant::Oscar => {
                let flip = (self.tilegen[0].ctrlreg[0] & 0x80) != 0;
                self.tilegen[0].flip_screen = flip;
                self.spritegen_mxc.flip_screen = flip;
                self.draw_oscar_bac06(false);
                self.spritegen_mxc.draw_sprites::<fn(&mut u32, &mut u8)>(
                    &mut self.screen,
                    &self.palette,
                    &self.sprite_gfx,
                    &self.buffered_spriteram16,
                    self.frame_number,
                    0,
                    Y_CLIP_TOP,
                    None,
                );
                self.draw_oscar_bac06(true);
                self.draw_fix_layer(flip);
            }
            Dec8Variant::Srdarwin => {
                let flip = self.flip_screen;
                self.draw_srdarwin_bg(flip, false, 0x01);
                self.draw_srdarwin_bg(flip, true, 0x02);
                self.draw_srdarwin_sprites(flip);
                self.draw_fix_layer(flip);
            }
            Dec8Variant::Cobracom => {
                let flip = (self.tilegen[0].ctrlreg[0] & 0x80) != 0;
                self.tilegen[0].flip_screen = flip;
                self.tilegen[1].flip_screen = flip;
                self.spritegen_mxc.flip_screen = flip;
                self.tilegen[0].draw(
                    &mut self.screen,
                    &self.palette,
                    &self.tile2_gfx,
                    &self.tile2_gfx,
                    128,
                    Y_CLIP_TOP,
                    DrawFlags::OPAQUE,
                    0x01,
                    0xFF,
                    |_, colour, _| *colour &= 3,
                );
                self.tilegen[1].draw(
                    &mut self.screen,
                    &self.palette,
                    &self.tile1_gfx,
                    &self.tile1_gfx,
                    192,
                    Y_CLIP_TOP,
                    DrawFlags::TRANSPARENT,
                    0x02,
                    0xFF,
                    |_, colour, _| *colour &= 3,
                );
                self.spritegen_mxc.draw_sprites(
                    &mut self.screen,
                    &self.palette,
                    &self.sprite_gfx,
                    &self.buffered_spriteram16,
                    self.frame_number,
                    64,
                    Y_CLIP_TOP,
                    Some(|colour: &mut u32, pri_mask: &mut u8| {
                        *pri_mask = if (*colour & 4) == 0 { 0x02 } else { 0x00 };
                        *colour &= 3;
                    }),
                );
                self.draw_fix_layer(flip);
            }
        }
    }
}

// ============================================================================
// CPU and MCU bus adapters
// ============================================================================

struct MainBus<'a>(&'a mut Dec8Hw);

impl M6809Bus for MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.read_main(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.0.write_main(addr, val);
    }
}

impl Hd6309Bus for MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.read_main(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.0.write_main(addr, val);
    }
}

struct SubBus<'a>(&'a mut Dec8Hw);

impl M6809Bus for SubBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.read_sub(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.0.write_sub(addr, val);
    }
}

struct AudioBus<'a>(&'a mut Dec8Hw);

impl Bus6502 for AudioBus<'_> {
    fn read(&mut self, address: u16) -> u8 {
        self.0.read_audio(address)
    }

    fn write(&mut self, address: u16, value: u8) {
        self.0.write_audio(address, value);
    }

    fn nmi(&mut self) -> bool {
        self.0.audio_nmi_line()
    }

    fn irq(&mut self) -> bool {
        self.0.audio_irq_line()
    }
}

impl Deco16Bus for AudioBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.read_audio(addr)
    }

    fn write(&mut self, addr: u16, value: u8) {
        self.0.write_audio(addr, value);
    }

    fn nmi(&mut self) -> bool {
        self.0.audio_nmi_line()
    }

    fn irq(&mut self) -> bool {
        self.0.audio_irq_line()
    }
}

struct McuBus<'a>(&'a mut Dec8Hw);

impl Mcs51Bus for McuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.mcu_rom.is_empty() {
            0x00
        } else {
            self.0.mcu_rom[usize::from(address) & (self.0.mcu_rom.len() - 1)]
        }
    }

    fn read_port(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        match port {
            0 => self.0.i8751_port0,
            1 => self.0.i8751_port1,
            2 => latch,
            3 => {
                let mut v = self.0.read_coin_port() & latch;
                if self.0.mcu_int0 {
                    v &= !0x04;
                }
                if self.0.mcu_int1 {
                    v &= !0x08;
                }
                v
            }
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        match port {
            0 => self.0.i8751_port0 = value,
            1 => self.0.i8751_port1 = value,
            2 => self.0.mcu_p2_w(value),
            _ => {}
        }
    }

    fn int0(&mut self, _at: u64) -> bool {
        self.0.mcu_int0
    }

    fn int1(&mut self, _at: u64) -> bool {
        self.0.mcu_int1
    }
}

// ============================================================================
// Top-level DEC8 ArcadeDriver
// ============================================================================

/// Complete Data East DEC8 arcade board emulator implementing [`ArcadeDriver`].
pub struct Dec8Driver {
    main_cpu: MainCpu,
    sub_cpu: Option<M6809Cpu>,
    audio_cpu: AudioCpu,
    mcu: Option<Mcs51Cpu>,
    main_debt: i32,
    /// Main CPU cycles since power on, for the developer trace only; not saved.
    main_cycles: u64,
    sub_debt: i32,
    audio_debt: i32,
    mcu_debt: i32,
    hw: Dec8Hw,
}

impl Dec8Driver {
    /// Constructs a new DEC8 driver instance from a validated ROM set and config.
    ///
    /// # Errors
    /// Returns an error if the ROM set is unsupported or any required region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let variant = Dec8Variant::from_shortname(desc.shortname)?;

        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        if main_rom.len() < 0x10000 {
            main_rom.resize(0x10000, 0xFF);
        }

        let mut main_bank_rom = rom_set.require_region("mainbank")?.to_vec();
        if main_bank_rom.len() < 0x4000 {
            main_bank_rom.resize(0x4000, 0xFF);
        }
        // Mirror dk-03.11h / dj03-2.11h (ROM_RELOAD at 0x38000) for shackled / breywood.
        if variant == Dec8Variant::Shackled && main_bank_rom.len() >= 0x40000 {
            main_bank_rom.copy_within(0x30000..0x38000, 0x38000);
        }

        let max_bank = (main_bank_rom.len() / 0x4000).max(1);
        let main_bank_mask = ((max_bank - 1) & 0x0F) as u8;

        let sub_rom = if variant.has_subcpu() {
            let mut r = rom_set.require_region("sub")?.to_vec();
            if r.len() < 0x10000 {
                r.resize(0x10000, 0xFF);
            }
            r
        } else {
            Vec::new()
        };

        let mut audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        if audio_rom.len() < 0x10000 {
            audio_rom.resize(0x10000, 0xFF);
        }

        let mcu_rom = if variant.has_mcu() {
            let mut r = rom_set.require_region("mcu")?.to_vec();
            if r.len() < 0x1000 {
                r.resize(0x1000, 0xFF);
            }
            r
        } else {
            Vec::new()
        };

        // Rearrange char ROM for lastmisn (MAME ROM_CONTINUE 0x0000, 0x6000, 0x4000, 0x2000).
        let mut char_raw = rom_set.require_region("char")?.to_vec();
        if char_raw.len() < 0x8000 {
            char_raw.resize(0x8000, 0x00);
        }
        if variant == Dec8Variant::Lastmisn {
            let src = char_raw.clone();
            char_raw[0x0000..0x2000].copy_from_slice(&src[0x0000..0x2000]);
            char_raw[0x6000..0x8000].copy_from_slice(&src[0x2000..0x4000]);
            char_raw[0x4000..0x6000].copy_from_slice(&src[0x4000..0x6000]);
            char_raw[0x2000..0x4000].copy_from_slice(&src[0x6000..0x8000]);
        }

        let char_gfx = match variant {
            Dec8Variant::Cobracom => decode_char_32k(&char_raw),
            Dec8Variant::Srdarwin => decode_char_srdarwin(&char_raw),
            Dec8Variant::Oscar => decode_char_oscar(&char_raw),
            _ => decode_char_3bpp(&char_raw),
        };

        let sprites_raw = rom_set.require_region("sprites")?;
        let sprite_gfx = if variant == Dec8Variant::Srdarwin {
            decode_sprites_srdarwin(sprites_raw)
        } else {
            decode_tiles_standard(sprites_raw)
        };

        // Rearrange tiles1 ROM for gondo / garyoret / srdarwin to match MAME ROM_CONTINUE.
        let mut tiles1_raw = rom_set.require_region("tiles1")?.to_vec();
        if matches!(variant, Dec8Variant::Gondo | Dec8Variant::Garyoret) {
            if tiles1_raw.len() < 0x80000 {
                tiles1_raw.resize(0x80000, 0x00);
            }
            for plane in 0..4usize {
                let base = plane * 0x20000;
                let (left, right) = tiles1_raw[base + 0x08000..base + 0x18000].split_at_mut(0x8000);
                left.swap_with_slice(right);
            }
        } else if variant == Dec8Variant::Srdarwin {
            let src = tiles1_raw.clone();
            tiles1_raw.clear();
            tiles1_raw.resize(0x40000, 0x00);
            for bank in 0..4usize {
                let s0 = bank * 0x4000;
                let s1 = 0x10000 + bank * 0x4000;
                if s0 + 0x4000 <= src.len() {
                    tiles1_raw[bank * 0x10000..bank * 0x10000 + 0x4000]
                        .copy_from_slice(&src[s0..s0 + 0x4000]);
                }
                if s1 + 0x4000 <= src.len() {
                    tiles1_raw[bank * 0x10000 + 0x8000..bank * 0x10000 + 0xC000]
                        .copy_from_slice(&src[s1..s1 + 0x4000]);
                }
            }
        }

        let tile1_gfx = match variant {
            Dec8Variant::Ghostb | Dec8Variant::Meikyuh => decode_tiles_ghostb(&tiles1_raw),
            Dec8Variant::Srdarwin => decode_tiles_srdarwin(&tiles1_raw),
            _ => decode_tiles_standard(&tiles1_raw),
        };

        let tile2_gfx = if variant == Dec8Variant::Cobracom {
            let mut tiles2_raw = rom_set.require_region("tiles2")?.to_vec();
            if tiles2_raw.len() < 0x80000 {
                tiles2_raw.resize(0x80000, 0x00);
            }
            if desc.shortname != "cobracomjb" {
                let half0 = tiles2_raw[0x08000..0x10000].to_vec();
                let half1 = tiles2_raw[0x28000..0x30000].to_vec();
                tiles2_raw[0x08000..0x10000].fill(0);
                tiles2_raw[0x28000..0x30000].fill(0);
                tiles2_raw[0x40000..0x48000].copy_from_slice(&half0);
                tiles2_raw[0x60000..0x68000].copy_from_slice(&half1);
            }
            decode_tiles_standard(&tiles2_raw)
        } else {
            DecodedGfx::default()
        };

        let mut prom_palette_bytes = Vec::new();
        if matches!(variant, Dec8Variant::Ghostb | Dec8Variant::Meikyuh) {
            let raw_proms = rom_set.require_region("proms")?;
            if desc.shortname == "meikyuhbl" {
                prom_palette_bytes = vec![0u8; 0x0800];
                for i in 0..0x0400 {
                    let lo = raw_proms.get(i).copied().unwrap_or(0) & 0x0F;
                    let hi = raw_proms.get(0x0800 + i).copied().unwrap_or(0) & 0x0F;
                    let merged = lo | (hi << 4);
                    prom_palette_bytes[i] = bitswap8(merged, &[4, 5, 6, 7, 3, 2, 1, 0]);
                    prom_palette_bytes[0x0400 + i] =
                        raw_proms.get(0x0400 + i).copied().unwrap_or(0);
                }
            } else {
                prom_palette_bytes = raw_proms.to_vec();
                if prom_palette_bytes.len() < 0x0800 {
                    prom_palette_bytes.resize(0x0800, 0x00);
                }
            }
        }

        let mut bac0 = DecoBac06::new();
        bac0.supports_8x8 = false;
        let mut bac1 = DecoBac06::new();
        bac1.supports_8x8 = false;

        let opl = if variant.uses_ym3812() { Opl::ym3812() } else { Opl::ym3526() };
        let mut msm = Msm5205::new();
        msm.set_bit_width(BitWidth::Bit4);
        msm.set_s1_s2(true, false); // S48_4B: 384 kHz / 48 = 8 kHz

        let mut drv = Self {
            main_cpu: MainCpu::new(variant.uses_hd6309()),
            sub_cpu: variant.has_subcpu().then(M6809Cpu::new),
            audio_cpu: AudioCpu::new(variant.uses_deco222_audio()),
            mcu: variant.has_mcu().then(|| Mcs51Cpu::new(Mcs51Model::I8751)),
            main_debt: 0,
            main_cycles: 0,
            sub_debt: 0,
            audio_debt: 0,
            mcu_debt: 0,
            hw: Dec8Hw {
                desc,
                variant,
                is_lastmisnj: desc.shortname == "lastmisnj",
                is_ghostb_3p: matches!(desc.shortname, "ghostb3" | "ghostb3a"),
                is_ghostb_no_start: matches!(desc.shortname, "ghostb2a" | "ghostb3" | "ghostb3a"),
                main_rom,
                main_bank_rom,
                sub_rom,
                audio_rom,
                mcu_rom,
                char_gfx,
                tile1_gfx,
                tile2_gfx,
                sprite_gfx,
                prom_palette_bytes,
                ram: vec![0; 0x2000],
                ram2: vec![0; 0x0800],
                sub_private_ram: vec![0; 0x0100],
                videoram: vec![0; 0x0800],
                bg_ram: vec![0; 0x0800],
                spriteram: vec![0; 0x0800],
                buffered_spriteram16: vec![0; 0x0400],
                buffered_spriteram8: vec![0; 0x0200],
                pal_ram: vec![0; 0x0400],
                pal_ram_ext: vec![0; 0x0400],
                audio_ram: vec![0; 0x0800],
                palette: Palette::new(1024),
                tilegen: [bac0, bac1],
                spritegen_krn: DecoKarnSprites::new(),
                spritegen_mxc: DecoMxc06::new(),
                scroll: [0; 4],
                main_bank: 0,
                main_bank_mask,
                sound_bank: 0,
                flip_screen: false,
                sub_in_reset: false,
                sub_reset_pending: false,
                main_irq: false,
                main_firq: false,
                main_nmi: false,
                sub_irq: false,
                sub_firq: false,
                sub_nmi: false,
                coin_state: false,
                bank_data: 0,
                secclr: false,
                buffer_strobe: false,
                nmigate_in0: false,
                pending_nmigate_in0: None,
                nmigate_delay_insns: 0,
                in_vblank: false,
                sound_latch: 0,
                sound_latch_pending: false,
                audio_nmi_pulse: false,
                audio_nmi_clear_cycles: 0,
                csilver_audio_irq: false,
                i8751_p2: 0xFF,
                i8751_port0: 0,
                i8751_port1: 0,
                i8751_return: 0,
                i8751_value: 0,
                mcu_int0: false,
                mcu_int1: false,
                mcu_int1_clear_mcycles: 0,
                ym2203: Ym2203::new(),
                opl,
                msm,
                msm_toggle: 0,
                msm_next: 0,
                msm_tick_acc: 0,
                ym2203_clk_acc: 0,
                opl_clk_acc: 0,
                out_frames_rem: 0,
                mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
                ym2203_buf: Vec::with_capacity(512),
                opl_buf: Vec::with_capacity(1024),
                msm_buf: Vec::with_capacity(256),
                rotary: [Rotary::default(); 2],
                frame_number: 0,
                dsw0_base: 0xFF,
                dsw1_base: 0xFF,
                cpu_speed_percent: 100,
                input: FrameInput::default(),
                screen: DecoScreen::new(SCREEN_W, SCREEN_H),
            },
        };
        drv.hw.apply_config(config);
        drv.reset();
        Ok(drv)
    }

    #[inline]
    fn sync_cpu_irqs(&mut self) {
        self.main_cpu.set_irq(self.hw.main_irq);
        self.main_cpu.set_firq(self.hw.main_firq);
        self.main_cpu.set_nmi(self.hw.main_nmi);
        if let Some(ref mut sub) = self.sub_cpu {
            sub.set_irq(self.hw.sub_irq);
            sub.set_firq(self.hw.sub_firq);
            sub.set_nmi(self.hw.sub_nmi);
        }
    }

    fn set_vblank(&mut self, vblank: bool) {
        if self.hw.in_vblank == vblank {
            return;
        }
        self.hw.in_vblank = vblank;
        match self.hw.variant {
            Dec8Variant::Gondo
            | Dec8Variant::Garyoret
            | Dec8Variant::Ghostb
            | Dec8Variant::Meikyuh => {
                // The VBLANK flag reads at once; the NMI it gates is taken one instruction
                // later (MAME `dec8.cpp`: Ghostbusters reads the flag in its wait loop at
                // 88D5 before the NMI comes, or it never leaves the loop).
                if vblank {
                    let gate = self.hw.pending_nmigate_in0.unwrap_or(self.hw.nmigate_in0);
                    self.hw.pending_nmigate_in0 = Some(gate);
                } else {
                    self.hw.main_nmi = false;
                }
                self.hw.mcu_int0 = vblank;
            }
            Dec8Variant::Csilver => {
                self.hw.sub_nmi = vblank;
            }
            Dec8Variant::Srdarwin | Dec8Variant::Cobracom => {
                self.hw.main_nmi = vblank;
            }
            Dec8Variant::Lastmisn | Dec8Variant::Shackled | Dec8Variant::Oscar => {}
        }
        self.sync_cpu_irqs();
    }

    fn step_slice(&mut self, master_ticks: u32, render_audio: bool) {
        let main_budget = (master_ticks * self.hw.cpu_speed_percent / 100).max(1) as i32;
        let main_tpc = self.hw.variant.main_ticks_per_cycle() as i32;
        self.main_debt += main_budget;
        while self.main_debt > 0 {
            self.sync_cpu_irqs();
            if crate::trace::active() {
                crate::trace::write_lines(&self.main_cpu.trace_line(self.main_cycles));
            }
            let cycles = self.main_cpu.step(&mut self.hw) as i32;
            self.main_cycles += cycles as u64;
            self.main_debt -= cycles * main_tpc;

            // Honor the 1-instruction NMI gate delay on ghostb/gondo/garyoret/meikyuh.
            if let Some(next_gate) = self.hw.pending_nmigate_in0 {
                if self.hw.nmigate_delay_insns == 0 {
                    self.hw.nmigate_in0 = next_gate;
                    self.hw.pending_nmigate_in0 = None;
                    self.hw.main_nmi = self.hw.nmigate_in0 && self.hw.in_vblank;
                } else {
                    self.hw.nmigate_delay_insns -= 1;
                }
            }
        }

        if let Some(ref mut sub) = self.sub_cpu
            && !self.hw.sub_in_reset
        {
            if self.hw.sub_reset_pending {
                self.hw.sub_reset_pending = false;
                let mut bus = SubBus(&mut self.hw);
                sub.reset(&mut bus);
            }
            self.sub_debt += master_ticks as i32;
            while self.sub_debt > 0 {
                sub.set_irq(self.hw.sub_irq);
                sub.set_firq(self.hw.sub_firq);
                sub.set_nmi(self.hw.sub_nmi);
                let cycles = {
                    let mut bus = SubBus(&mut self.hw);
                    sub.step(&mut bus) as i32
                };
                self.sub_debt -= cycles * TICKS_PER_1_5MHZ as i32;
            }
        }

        if let Some(ref mut mcu) = self.mcu {
            self.mcu_debt += master_ticks as i32;
            while self.mcu_debt > 0 {
                let mcycles = {
                    let mut bus = McuBus(&mut self.hw);
                    mcu.step(&mut bus) as i32
                };
                self.mcu_debt -= mcycles * TICKS_PER_MCU_MCYCLE as i32;
                if self.hw.mcu_int1_clear_mcycles > 0 {
                    self.hw.mcu_int1_clear_mcycles -= mcycles;
                    if self.hw.mcu_int1_clear_mcycles <= 0 {
                        self.hw.mcu_int1_clear_mcycles = 0;
                        self.hw.mcu_int1 = false;
                    }
                }
            }
        }

        self.audio_debt += master_ticks as i32;
        while self.audio_debt > 0 {
            let cycles = self.audio_cpu.step(&mut self.hw) as i32;
            self.audio_debt -= cycles * TICKS_PER_1_5MHZ as i32;
            if self.hw.audio_nmi_clear_cycles > 0 {
                self.hw.audio_nmi_clear_cycles -= cycles;
                if self.hw.audio_nmi_clear_cycles <= 0 {
                    self.hw.audio_nmi_clear_cycles = 0;
                    self.hw.audio_nmi_pulse = false;
                }
            }
        }

        self.hw.step_sound_chips(master_ticks, render_audio);
    }
}

impl ArcadeDriver for Dec8Driver {
    /// Every game here has a joystick.
    fn left_stick_is_pad(&self) -> bool {
        true
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.hw.desc
    }

    fn hardware_summary(&self) -> String {
        let main = if self.hw.variant.uses_hd6309() {
            "HD6309E @ 3 MHz"
        } else if self.hw.variant.has_subcpu() {
            "2x MC6809E @ 1.5 MHz"
        } else {
            "MC6809E @ 1.5 MHz"
        };
        let audio_cpu = if self.hw.variant.uses_deco222_audio() {
            "DECO 222 @ 1.5 MHz"
        } else {
            "R65C02 @ 1.5 MHz"
        };
        let opl = if self.hw.variant.uses_ym3812() { "YM3812" } else { "YM3526" };
        let mcu = if self.hw.variant.has_mcu() { " + I8751 @ 8 MHz" } else { "" };
        let adpcm = if self.hw.variant == Dec8Variant::Csilver { " + MSM5205" } else { "" };
        format!("{main}{mcu} + {audio_cpu} + YM2203 + {opl}{adpcm}")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.input = *input;
        if self.hw.variant == Dec8Variant::Gondo {
            let turn = [ArcadePad::BTN5 | ArcadePad::BTN3, ArcadePad::BTN6 | ArcadePad::BTN4];
            for p in 0..2 {
                let facing = GONDO_FACING.in_bytes(&self.hw.ram, p);
                self.hw.rotary[p].turn(input, p, turn, 8, facing);
            }
        }
        self.hw.update_coin_edge_irq();

        self.hw.ym2203_buf.clear();
        self.hw.opl_buf.clear();
        self.hw.msm_buf.clear();

        // Frames start at VBLANK (line 248). At power on the screen is in VBLANK, but no edge
        // has reached the interrupt lines yet (MAME `screen.cpp`).
        if self.hw.frame_number == 0 {
            self.hw.in_vblank = true;
        }
        for l in 0..TOTAL_SCANLINES {
            let line = (VBLANK_START_LINE + l) % TOTAL_SCANLINES;
            let vblank = !(VBLANK_END_LINE..VBLANK_START_LINE).contains(&line);
            self.set_vblank(vblank);
            for _ in 0..SLICES_PER_LINE {
                self.step_slice(MASTER_TICKS_PER_SLICE, render_audio);
            }
        }

        if render_video {
            self.hw.render_frame();
        }

        self.hw.out_frames_rem += FRAME_AUDIO_NUM;
        let out_frames = (self.hw.out_frames_rem / FRAME_AUDIO_DEN) as usize;
        self.hw.out_frames_rem %= FRAME_AUDIO_DEN;

        self.hw.mixer.begin_frame(out_frames);
        if render_audio {
            let opl = match self.hw.variant {
                Dec8Variant::Csilver => 0.40,
                Dec8Variant::Gondo => 0.50,
                _ => 0.80,
            };
            self.hw.mixer.mix_resampled_mono(&self.hw.ym2203_buf, DOUBLE);
            self.hw.mixer.mix_resampled_mono(&self.hw.opl_buf, route(opl, OPL));
            if self.hw.variant == Dec8Variant::Csilver {
                self.hw.mixer.mix_resampled_mono(&self.hw.msm_buf, route(0.80, MSM5205));
            }
        }
        let _ = self.hw.mixer.finish_frame(false);

        self.hw.frame_number = self.hw.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.hw.ram.fill(0);
        self.hw.ram2.fill(0);
        self.hw.sub_private_ram.fill(0);
        self.hw.videoram.fill(0);
        self.hw.bg_ram.fill(0);
        self.hw.spriteram.fill(0);
        self.hw.buffered_spriteram16.fill(0);
        self.hw.buffered_spriteram8.fill(0);
        self.hw.pal_ram.fill(0);
        self.hw.pal_ram_ext.fill(0);
        self.hw.audio_ram.fill(0);
        self.hw.rebuild_palette();

        self.hw.tilegen[0].reset();
        self.hw.tilegen[1].reset();
        self.hw.spritegen_krn.reset();
        self.hw.spritegen_mxc.reset();
        self.hw.scroll = [0; 4];

        self.hw.main_bank = 0;
        self.hw.sound_bank = 0;
        self.hw.flip_screen = false;
        self.hw.sub_in_reset = false;
        self.hw.sub_reset_pending = false;

        self.hw.main_irq = false;
        self.hw.main_firq = false;
        self.hw.main_nmi = false;
        self.hw.sub_irq = false;
        self.hw.sub_firq = false;
        self.hw.sub_nmi = false;
        self.hw.coin_state = false;
        self.hw.bank_data = 0;
        self.hw.secclr = false;
        self.hw.buffer_strobe = false;
        self.hw.nmigate_in0 = false;
        self.hw.pending_nmigate_in0 = None;
        self.hw.nmigate_delay_insns = 0;
        self.hw.in_vblank = false;

        self.hw.sound_latch = 0;
        self.hw.sound_latch_pending = false;
        self.hw.audio_nmi_pulse = false;
        self.hw.audio_nmi_clear_cycles = 0;
        self.hw.csilver_audio_irq = false;

        self.hw.i8751_p2 = 0xFF;
        self.hw.i8751_port0 = 0;
        self.hw.i8751_port1 = 0;
        self.hw.i8751_return = 0;
        self.hw.i8751_value = 0;
        self.hw.mcu_int0 = false;
        self.hw.mcu_int1 = false;
        self.hw.mcu_int1_clear_mcycles = 0;

        self.hw.ym2203.reset();
        self.hw.opl.reset();
        self.hw.msm.reset();
        self.hw.msm.set_reset(false);
        self.hw.msm_toggle = 0;
        self.hw.msm_next = 0;
        self.hw.msm_tick_acc = 0;
        self.hw.ym2203_clk_acc = 0;
        self.hw.opl_clk_acc = 0;
        self.hw.out_frames_rem = 0;
        self.hw.mixer.reset();

        self.hw.rotary = [Rotary::default(); 2];
        self.hw.frame_number = 0;
        self.hw.screen.clear([0, 0, 0, 0xFF]);

        self.main_debt = 0;
        self.sub_debt = 0;
        self.audio_debt = 0;
        self.mcu_debt = 0;

        self.main_cpu.reset(&mut self.hw);
        if let Some(ref mut sub) = self.sub_cpu {
            let mut bus = SubBus(&mut self.hw);
            sub.reset(&mut bus);
        }
        self.audio_cpu.reset();
        if let Some(ref mut mcu) = self.mcu {
            mcu.reset();
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.hw.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.hw.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.apply_config(config);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DEC8", 2, |io, v| {
            self.main_cpu.state(io);
            if let Some(ref mut sub) = self.sub_cpu {
                sub.state(io);
            }
            self.audio_cpu.state(io);
            if let Some(ref mut mcu) = self.mcu {
                mcu.state(io);
            }
            self.main_debt.state(io);
            self.sub_debt.state(io);
            self.audio_debt.state(io);
            self.mcu_debt.state(io);

            self.hw.ram.state(io);
            self.hw.ram2.state(io);
            self.hw.sub_private_ram.state(io);
            self.hw.videoram.state(io);
            self.hw.bg_ram.state(io);
            self.hw.spriteram.state(io);
            self.hw.buffered_spriteram16.state(io);
            self.hw.buffered_spriteram8.state(io);
            self.hw.pal_ram.state(io);
            self.hw.pal_ram_ext.state(io);
            self.hw.audio_ram.state(io);
            if io.loading() {
                self.hw.rebuild_palette();
            }

            self.hw.tilegen[0].state(io);
            self.hw.tilegen[1].state(io);
            self.hw.spritegen_krn.state(io);
            self.hw.spritegen_mxc.state(io);
            self.hw.scroll.state(io);

            self.hw.main_bank.state(io);
            self.hw.sound_bank.state(io);
            self.hw.flip_screen.state(io);
            self.hw.sub_in_reset.state(io);
            self.hw.sub_reset_pending.state(io);

            self.hw.main_irq.state(io);
            self.hw.main_firq.state(io);
            self.hw.main_nmi.state(io);
            self.hw.sub_irq.state(io);
            self.hw.sub_firq.state(io);
            self.hw.sub_nmi.state(io);
            self.hw.coin_state.state(io);
            self.hw.bank_data.state(io);
            self.hw.secclr.state(io);
            self.hw.buffer_strobe.state(io);
            self.hw.nmigate_in0.state(io);
            let mut has_pending = self.hw.pending_nmigate_in0.is_some();
            let mut pending_val = self.hw.pending_nmigate_in0.unwrap_or(false);
            has_pending.state(io);
            pending_val.state(io);
            if io.loading() {
                self.hw.pending_nmigate_in0 = has_pending.then_some(pending_val);
            }
            self.hw.nmigate_delay_insns.state(io);
            self.hw.in_vblank.state(io);

            self.hw.sound_latch.state(io);
            self.hw.sound_latch_pending.state(io);
            self.hw.audio_nmi_pulse.state(io);
            self.hw.audio_nmi_clear_cycles.state(io);
            self.hw.csilver_audio_irq.state(io);

            self.hw.i8751_p2.state(io);
            self.hw.i8751_port0.state(io);
            self.hw.i8751_port1.state(io);
            self.hw.i8751_return.state(io);
            self.hw.i8751_value.state(io);
            self.hw.mcu_int0.state(io);
            self.hw.mcu_int1.state(io);
            self.hw.mcu_int1_clear_mcycles.state(io);

            self.hw.ym2203.state(io);
            self.hw.opl.state(io);
            self.hw.msm.state(io);
            self.hw.msm_toggle.state(io);
            self.hw.msm_next.state(io);
            self.hw.msm_tick_acc.state(io);
            self.hw.ym2203_clk_acc.state(io);
            self.hw.opl_clk_acc.state(io);
            self.hw.out_frames_rem.state(io);
            self.hw.mixer.state(io);

            for r in &mut self.hw.rotary {
                r.grip_state(io);
                if v < 2 {
                    *r = Rotary::at(r.clockwise());
                } else {
                    r.answer_state(io);
                }
            }
            self.hw.frame_number.state(io);
            self.hw.dsw0_base.state(io);
            self.hw.dsw1_base.state(io);
            self.hw.cpu_speed_percent.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.ram)
    }
}

/// Constructs a Data East DEC8 arcade board driver instance.
///
/// # Errors
/// Returns an error if the ROM set is unrecognized or missing required regions.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Dec8Driver::new(rom_set, config)?))
}

/// Returns all 30 static ROM set descriptors for the Data East DEC8 family.
#[must_use]
pub fn rom_sets() -> &'static [&'static RomSetDesc] {
    super::dec8_roms::ROM_SETS
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cab_rom::Orientation;

    use super::*;

    #[test]
    fn rom_set_manifest_has_exact_30_sets_10_parents_20_clones() {
        let sets = rom_sets();
        assert_eq!(sets.len(), 30);

        let mut names = HashSet::new();
        let mut parents = 0usize;
        let mut clones = 0usize;
        for set in sets {
            assert_eq!(set.driver_id, DRIVER_ID);
            assert!(names.insert(set.shortname), "duplicate shortname {}", set.shortname);
            assert!(Dec8Variant::from_shortname(set.shortname).is_ok());
            if set.parent.is_some() {
                clones += 1;
            } else {
                parents += 1;
            }
        }
        assert_eq!(parents, 10);
        assert_eq!(clones, 20);
    }

    #[test]
    fn orientations_and_rotary_metadata_match_hardware() {
        let vertical: HashSet<&str> = [
            "lastmisn",
            "lastmisnu6",
            "lastmisnu5",
            "lastmisnj",
            "gondo",
            "gondou",
            "makyosen",
            "srdarwin",
            "srdarwinj",
        ]
        .into_iter()
        .collect();
        let rotary: HashSet<&str> = ["gondo", "gondou", "makyosen"].into_iter().collect();

        for set in rom_sets() {
            let expected_orient = if vertical.contains(set.shortname) {
                Orientation::Rotate270
            } else {
                Orientation::Horizontal
            };
            assert_eq!(
                set.screen.orientation, expected_orient,
                "orientation mismatch for {}",
                set.shortname
            );
            assert_eq!(
                set.uses_analog,
                rotary.contains(set.shortname),
                "uses_analog mismatch for {}",
                set.shortname
            );
        }
    }
}
