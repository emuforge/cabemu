//! Taito Z-System dual-68000 arcade board driver (`taito_z`).
//!
//! Covers all 10 Taito Z-System hardware layouts (`contcirc`, `chasehq`, `enforce`,
//! `bshark`, `sci`, `nightstr`, `aquajack`, `spacegun`, `dblaxle`, and `racingb`)
//! featuring dual Motorola 68000 CPUs, `TC0100SCN` or `TC0480SCP` tilemaps,
//! `TC0150ROD` dual-road generator, `TC0110PCR` / direct palette RAM, zooming
//! chunked spritemap sprites, Z80 + `YM2610` (or Sub-68000 direct `YM2610`) audio,
//! 93C46 EEPROM, ADC0809 analog/light-gun input, and steering wheel / pedal I/O.
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/taito/taito_z.cpp`, `taito_z.h`, `taito_z_v.cpp` [BSD-3-Clause]).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, YM2610_SSG, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};
use forge_ym2610::Ym2610;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::cps1::eeprom::Eeprom93c46;
use crate::drive::{Drive, LowHigh, Shifter};
use crate::taito::chips::{
    OpnbGains, PaletteFormat, Tc0100Scn, Tc0110Pcr, Tc0140Syt, Tc0150Rod, Tc0220Ioc, Tc0480Scp,
    blit_indexed_to_fb, combine_64bit_words, decode_8x8_4bpp_packed_msb,
    decode_16x16_4bpp_packed_lsb, state_u16_slice,
};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Taito Z-System hardware.
pub const DRIVER_ID: &str = "taito_z";

const SCREEN_WIDTH: usize = 320;
/// Visible lines: 224 on Continental Circus and Enforce (lines 24..248), 240 on the others
/// (16..256), from `screen_config` in MAME `taito_z.cpp`.
const fn screen_height(vis_y: i32) -> usize {
    if vis_y == 24 { 224 } else { 240 }
}
const SCANLINES_PER_FRAME: u32 = 262;
const VBLANK_LINE: u32 = 240;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ZVariant {
    Contcirc,
    Enforce,
    Chasehq,
    Bshark,
    Sci,
    Nightstr,
    Aquajack,
    Spacegun,
    Dblaxle,
    Racingb,
}

#[derive(Clone, Copy)]
struct ZBoardSpec {
    variant: ZVariant,
    m68k_clock_hz: u64,
    has_z80: bool,
    uses_tc0480scp: bool,
    has_road: bool,
    sprites_16x16: bool,
    vblank_irq_a: u8,
    vblank_irq_b: u8,
    sci_alt_irq6: bool,
    pal_format: PaletteFormat,
    vis_y: i32,
    scn_xoffs: i32,
    scp_xoffs: i32,
    scp_yoffs: i32,
    has_eeprom: bool,
    default_dsw_a: u8,
    default_dsw_b: u8,
    pan_gain: i32,
    sub_slices: u32,
}

fn spec_for(shortname: &str) -> ZBoardSpec {
    match shortname {
        "contcirc" | "contcircu" | "contcircua" | "contcircj" => ZBoardSpec {
            variant: ZVariant::Contcirc,
            m68k_clock_hz: 12_000_000,
            has_z80: true,
            uses_tc0480scp: false,
            has_road: true,
            sprites_16x16: false,
            vblank_irq_a: 6,
            vblank_irq_b: 6,
            sci_alt_irq6: false,
            pal_format: PaletteFormat::Xrgb555,
            vis_y: 24,
            scn_xoffs: 0,
            scp_xoffs: 0,
            scp_yoffs: 0,
            has_eeprom: false,
            default_dsw_a: 0xFF,
            default_dsw_b: if shortname == "contcircj" { 0xEF } else { 0xCF },
            pan_gain: 2,
            sub_slices: 1,
        },
        "enforce" | "enforcej" | "enforceja" => ZBoardSpec {
            variant: ZVariant::Enforce,
            m68k_clock_hz: 12_000_000,
            has_z80: true,
            uses_tc0480scp: false,
            has_road: true,
            sprites_16x16: false,
            vblank_irq_a: 6,
            vblank_irq_b: 6,
            sci_alt_irq6: false,
            pal_format: PaletteFormat::Xrgb555,
            vis_y: 24,
            scn_xoffs: 0,
            scp_xoffs: 0,
            scp_yoffs: 0,
            has_eeprom: false,
            default_dsw_a: 0xFF,
            default_dsw_b: if shortname == "enforceja" { 0xFF } else { 0xEF },
            pan_gain: 20,
            sub_slices: 1,
        },
        "chasehq" | "chasehqj" | "chasehqju" | "chasehqu" => ZBoardSpec {
            variant: ZVariant::Chasehq,
            m68k_clock_hz: 12_000_000,
            has_z80: true,
            uses_tc0480scp: false,
            has_road: true,
            sprites_16x16: true,
            vblank_irq_a: 4,
            vblank_irq_b: 4,
            sci_alt_irq6: false,
            pal_format: PaletteFormat::Xbgr555,
            vis_y: 16,
            scn_xoffs: 0,
            scp_xoffs: 0,
            scp_yoffs: 0,
            has_eeprom: false,
            default_dsw_a: 0xFF,
            default_dsw_b: 0xFF,
            pan_gain: 1,
            sub_slices: 1,
        },
        "bshark" | "bsharku" | "bsharkuo" | "bsharkj" | "bsharkjjs" => ZBoardSpec {
            variant: ZVariant::Bshark,
            m68k_clock_hz: 12_000_000,
            has_z80: false,
            uses_tc0480scp: false,
            has_road: true,
            sprites_16x16: false,
            vblank_irq_a: 4,
            vblank_irq_b: 4,
            sci_alt_irq6: false,
            pal_format: PaletteFormat::Xbgr555,
            vis_y: 16,
            scn_xoffs: 0,
            scp_xoffs: 0,
            scp_yoffs: 0,
            has_eeprom: false,
            default_dsw_a: 0xFF,
            default_dsw_b: 0xF7,
            pan_gain: 28,
            sub_slices: 1,
        },
        "sci" | "scia" | "scij" | "sciu" | "scin" => ZBoardSpec {
            variant: ZVariant::Sci,
            m68k_clock_hz: 16_000_000,
            has_z80: true,
            uses_tc0480scp: false,
            has_road: true,
            sprites_16x16: false,
            vblank_irq_a: 4,
            vblank_irq_b: 4,
            sci_alt_irq6: true,
            pal_format: PaletteFormat::Xbgr555,
            vis_y: 16,
            scn_xoffs: 0,
            scp_xoffs: 0,
            scp_yoffs: 0,
            has_eeprom: false,
            default_dsw_a: 0xFE,
            default_dsw_b: 0xFF,
            pan_gain: 2,
            sub_slices: 1,
        },
        "nightstr" | "nightstrj" | "nightstru" => ZBoardSpec {
            variant: ZVariant::Nightstr,
            m68k_clock_hz: 12_000_000,
            has_z80: true,
            uses_tc0480scp: false,
            has_road: true,
            sprites_16x16: true,
            vblank_irq_a: 4,
            vblank_irq_b: 4,
            sci_alt_irq6: false,
            pal_format: PaletteFormat::Xbgr555,
            vis_y: 16,
            scn_xoffs: 0,
            scp_xoffs: 0,
            scp_yoffs: 0,
            has_eeprom: false,
            default_dsw_a: 0xFE,
            default_dsw_b: 0xFF,
            pan_gain: 2,
            sub_slices: 1,
        },
        "aquajack" | "aquajacku" | "aquajackj" => ZBoardSpec {
            variant: ZVariant::Aquajack,
            m68k_clock_hz: 12_000_000,
            has_z80: true,
            uses_tc0480scp: false,
            has_road: true,
            sprites_16x16: false,
            vblank_irq_a: 4,
            vblank_irq_b: 4,
            sci_alt_irq6: false,
            pal_format: PaletteFormat::Xbgr555,
            vis_y: 16,
            scn_xoffs: 0,
            scp_xoffs: 0,
            scp_yoffs: 0,
            has_eeprom: false,
            default_dsw_a: 0x7F,
            default_dsw_b: 0xFF,
            pan_gain: 2,
            sub_slices: 4,
        },
        "spacegun" | "spacegunj" | "spacegunu" => ZBoardSpec {
            variant: ZVariant::Spacegun,
            m68k_clock_hz: 12_000_000,
            has_z80: false,
            uses_tc0480scp: false,
            has_road: false,
            sprites_16x16: false,
            vblank_irq_a: 4,
            vblank_irq_b: 4,
            sci_alt_irq6: false,
            pal_format: PaletteFormat::Xrgb555,
            vis_y: 16,
            scn_xoffs: 4,
            scp_xoffs: 0,
            scp_yoffs: 0,
            has_eeprom: true,
            default_dsw_a: 0xFF,
            default_dsw_b: 0xFF,
            pan_gain: 8,
            sub_slices: 1,
        },
        "dblaxle" | "dblaxleua" | "dblaxleu" | "dblaxleul" | "pwheelsj" => ZBoardSpec {
            variant: ZVariant::Dblaxle,
            m68k_clock_hz: 16_000_000,
            has_z80: true,
            uses_tc0480scp: true,
            has_road: true,
            sprites_16x16: false,
            vblank_irq_a: 4,
            vblank_irq_b: 4,
            sci_alt_irq6: false,
            pal_format: PaletteFormat::Xbgr555,
            vis_y: 16,
            scn_xoffs: 0,
            scp_xoffs: 0x1F,
            scp_yoffs: 0x08,
            has_eeprom: false,
            default_dsw_a: 0xFF,
            default_dsw_b: if matches!(shortname, "pwheelsj" | "dblaxleul") { 0xFB } else { 0x7B },
            pan_gain: 8,
            sub_slices: 2,
        },
        _ => ZBoardSpec {
            variant: ZVariant::Racingb,
            m68k_clock_hz: 16_000_000,
            has_z80: true,
            uses_tc0480scp: true,
            has_road: true,
            sprites_16x16: false,
            vblank_irq_a: 4,
            vblank_irq_b: 4,
            sci_alt_irq6: true,
            pal_format: PaletteFormat::Xbgr555,
            vis_y: 16,
            scn_xoffs: 0,
            scp_xoffs: 0x1F,
            scp_yoffs: 0x08,
            has_eeprom: false,
            default_dsw_a: 0xFF,
            default_dsw_b: 0xFF,
            pan_gain: 8,
            sub_slices: 1,
        },
    }
}

/// Decodes Taito Z 4-plane planar 16xH (`H = 8` or `16`) sprite tiles (`STEP4(0,16)`, 8 bytes/row).
pub(crate) fn decode_taito_z_sprites(rom: &[u8], tile_h: usize) -> Vec<u8> {
    let bytes_per_tile = tile_h * 8;
    if bytes_per_tile == 0 || rom.len() < bytes_per_tile {
        return vec![0; 16 * tile_h];
    }
    let tiles = rom.len() / bytes_per_tile;
    let mut out = vec![0u8; tiles * 16 * tile_h];
    for t in 0..tiles {
        for y in 0..tile_h {
            let src = t * bytes_per_tile + y * 8;
            let p0 = u16::from_be_bytes([rom[src], rom[src + 1]]);
            let p1 = u16::from_be_bytes([rom[src + 2], rom[src + 3]]);
            let p2 = u16::from_be_bytes([rom[src + 4], rom[src + 5]]);
            let p3 = u16::from_be_bytes([rom[src + 6], rom[src + 7]]);
            let dst = t * 16 * tile_h + y * 16;
            for x in 0..16 {
                let s = 15 - x;
                out[dst + x] = (((p0 >> s) & 1) as u8) << 3
                    | (((p1 >> s) & 1) as u8) << 2
                    | (((p2 >> s) & 1) as u8) << 1
                    | (((p3 >> s) & 1) as u8);
            }
        }
    }
    out
}

/// Assembles a 64-bit word-interleaved ROM region (`<prefix>_w0..w3`) into a flat stream.
pub(crate) fn assemble_64bit_words_region(rom_set: &LoadedRomSet, prefix: &str) -> Vec<u8> {
    let w0 = rom_set.region(&format!("{prefix}_w0")).unwrap_or(&[]);
    let w1 = rom_set.region(&format!("{prefix}_w1")).unwrap_or(&[]);
    let w2 = rom_set.region(&format!("{prefix}_w2")).unwrap_or(&[]);
    let w3 = rom_set.region(&format!("{prefix}_w3")).unwrap_or(&[]);
    if w0.is_empty() && w1.is_empty() && w2.is_empty() && w3.is_empty() {
        return rom_set.region(prefix).unwrap_or(&[]).to_vec();
    }
    combine_64bit_words([w0, w1, w2, w3], false)
}

fn decode_spritemap_le(raw: &[u8]) -> Vec<u16> {
    let words = raw.len() / 2;
    let mut out = Vec::with_capacity(words);
    for i in 0..words {
        out.push(u16::from_le_bytes([raw[i * 2], raw[i * 2 + 1]]));
    }
    out
}

struct TaitoZState {
    spec: ZBoardSpec,
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    main_ram: Vec<u8>,
    sub_ram: Vec<u8>,
    shared_ram: Vec<u8>,
    net_ram: Vec<u8>,
    spriteram: Vec<u16>,
    spritemap: Vec<u16>,
    gfx_spr0: Vec<u8>,
    gfx_spr1: Vec<u8>,
    spr0_count: usize,
    spr1_count: usize,

    scn: Option<Tc0100Scn>,
    scp: Option<Tc0480Scp>,
    rod: Option<Tc0150Rod>,
    palette: Tc0110Pcr,
    syt: Tc0140Syt,
    ioc: Tc0220Ioc,
    eeprom: Eeprom93c46,

    // Control latches.
    cpua_ctrl: u8,
    sub_in_reset: bool,
    z80_in_reset: bool,
    road_palbank: u8,
    sci_spriteframe: u8,
    sci_int6_toggle: bool,
    adc_channel: u8,
    adc_latch: u8,
    adc_irq_a: bool,
    adc_irq_b: bool,

    // Sound subsystem.
    z80_rom: Vec<u8>,
    z80_ram: Vec<u8>,
    z80_bank: u8,
    ym2610: Ym2610,
    ym_busy_until: u64,
    pan: [u8; 4],
    adpcm_a: Vec<u8>,
    adpcm_b: Vec<u8>,
    synth_cycle_rem: u64,
    last_audio_cycle: u64,
    audio_clock_hz: u64,
    render_audio: bool,
    stereo_buf: Vec<i16>,

    // Pending interrupts and live inputs.
    irq_a_vbl: bool,
    irq_a_int6: bool,
    irq_b_vbl: bool,
    sub_reset_requested: bool,
    z80_reset_requested: bool,
    syt_prev_nmi: bool,
    /// The two-position Shifter (`PORT_TOGGLE`).
    gear: LowHigh,
    input: FrameInput,
    dsw_a: u8,
    dsw_b: u8,
}

impl TaitoZState {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let spec = spec_for(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let sub_rom = rom_set.region("sub").unwrap_or(&[]).to_vec();
        let z80_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
        let adpcm_a = rom_set.region("ymsnd:adpcma").unwrap_or(&[]).to_vec();
        let adpcm_b = rom_set.region("ymsnd:adpcmb").unwrap_or(&[]).to_vec();
        let spritemap = decode_spritemap_le(rom_set.region("spritemap").unwrap_or(&[]));

        let tile_h = if spec.sprites_16x16 { 16 } else { 8 };
        let spr0_raw = assemble_64bit_words_region(rom_set, "sprites");
        let gfx_spr0 = decode_taito_z_sprites(&spr0_raw, tile_h);
        let spr0_count = (gfx_spr0.len() / (16 * tile_h)).max(1);

        let spr1_raw = assemble_64bit_words_region(rom_set, "sprites2");
        let gfx_spr1 = if spr1_raw.is_empty() {
            Vec::new()
        } else {
            decode_taito_z_sprites(&spr1_raw, tile_h)
        };
        let spr1_count = (gfx_spr1.len() / (16 * tile_h)).max(1);

        let scn = if !spec.uses_tc0480scp {
            let raw = rom_set.region("tc0100scn").unwrap_or(&[]);
            let mut s = Tc0100Scn::new(decode_8x8_4bpp_packed_msb(raw));
            s.x_offset = spec.scn_xoffs;
            Some(s)
        } else {
            None
        };
        let scp = if spec.uses_tc0480scp {
            let raw = rom_set.region("tc0480scp").unwrap_or(&[]);
            let mut s = Tc0480Scp::new(decode_16x16_4bpp_packed_lsb(raw));
            s.x_offset = spec.scp_xoffs;
            s.y_offset = spec.scp_yoffs;
            Some(s)
        } else {
            None
        };
        let rod = if spec.has_road {
            Some(Tc0150Rod::new(rom_set.region("tc0150rod").unwrap_or(&[]).to_vec()))
        } else {
            None
        };

        let audio_clock_hz = if spec.has_z80 { 4_000_000 } else { spec.m68k_clock_hz };
        let mut eeprom = Eeprom93c46::new(true);
        if let Some(eep_init) = rom_set.region("eeprom") {
            eeprom.load(eep_init);
        }

        let mut st = Self {
            spec,
            main_rom,
            sub_rom,
            main_ram: vec![0u8; 0x1_0000],
            sub_ram: vec![0u8; 0x0_8000],
            shared_ram: vec![0u8; 0x1_0000],
            net_ram: vec![0u8; 0x0_4000],
            spriteram: vec![0u16; 0x2000],
            spritemap,
            gfx_spr0,
            gfx_spr1,
            spr0_count,
            spr1_count,
            scn,
            scp,
            rod,
            palette: Tc0110Pcr::new(0, spec.pal_format),
            syt: Tc0140Syt::new(),
            ioc: Tc0220Ioc::new(),
            eeprom,
            cpua_ctrl: 0xFF,
            sub_in_reset: false,
            z80_in_reset: matches!(spec.variant, ZVariant::Contcirc | ZVariant::Enforce),
            road_palbank: if spec.variant == ZVariant::Contcirc { 3 } else { 0 },
            sci_spriteframe: 0,
            sci_int6_toggle: false,
            adc_channel: 0,
            adc_latch: 0x80,
            adc_irq_a: false,
            adc_irq_b: false,
            z80_rom,
            z80_ram: vec![0u8; 0x2000],
            z80_bank: 0,
            ym2610: Ym2610::new(),
            ym_busy_until: 0,
            pan: [0xFF; 4],
            adpcm_a,
            adpcm_b,
            synth_cycle_rem: 0,
            last_audio_cycle: 0,
            audio_clock_hz,
            render_audio: false,
            stereo_buf: Vec::with_capacity(2048),
            irq_a_vbl: false,
            irq_a_int6: false,
            irq_b_vbl: false,
            sub_reset_requested: false,
            z80_reset_requested: false,
            syt_prev_nmi: false,
            gear: LowHigh::default(),
            input: FrameInput::default(),
            dsw_a: spec.default_dsw_a,
            dsw_b: spec.default_dsw_b,
        };
        st.apply_config(config);
        Ok(st)
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.dsw_a = if config.dip_a != 0 { config.dip_a } else { self.spec.default_dsw_a };
        self.dsw_b = if config.dip_b != 0 { config.dip_b } else { self.spec.default_dsw_b };
        if config.free_play {
            self.dsw_a &= !0x30;
        }
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.sub_ram.fill(0);
        self.shared_ram.fill(0);
        self.net_ram.fill(0);
        self.spriteram.fill(0);
        if let Some(ref mut scn) = self.scn {
            scn.reset();
        }
        if let Some(ref mut scp) = self.scp {
            scp.reset();
        }
        if let Some(ref mut rod) = self.rod {
            rod.reset();
        }
        self.palette.reset();
        self.syt.reset();
        self.ioc.reset();
        self.eeprom.reset_bus();
        self.cpua_ctrl = 0xFF;
        self.sub_in_reset = false;
        self.z80_in_reset = matches!(self.spec.variant, ZVariant::Contcirc | ZVariant::Enforce);
        self.road_palbank = if self.spec.variant == ZVariant::Contcirc { 3 } else { 0 };
        self.sci_spriteframe = 0;
        self.sci_int6_toggle = false;
        self.adc_channel = 0;
        self.adc_latch = 0x80;
        self.adc_irq_a = false;
        self.adc_irq_b = false;
        self.z80_ram.fill(0);
        self.z80_bank = 0;
        self.ym2610.reset();
        self.ym_busy_until = 0;
        self.pan = [0xFF; 4];
        self.synth_cycle_rem = 0;
        self.last_audio_cycle = 0;
        self.stereo_buf.clear();
        self.irq_a_vbl = false;
        self.irq_a_int6 = false;
        self.irq_b_vbl = false;
        self.sub_reset_requested = false;
        self.z80_reset_requested = false;
        self.syt_prev_nmi = false;
        self.gear.reset();
    }

    /// The wheel on the driving layout over each game's range (`taito_z.cpp` STEER: 0x20-0xE0
    /// reversed on Continental Circus, 0x20-0xE0 on Chase H.Q. and S.C.I., 0x40-0xC0 on Double
    /// Axle, the whole byte on Racing Beat); the mouse steers while the stick rests.
    fn steer_word(&self) -> u16 {
        let (left, right) = match self.spec.variant {
            ZVariant::Contcirc => (0xE0u8, 0x20u8),
            ZVariant::Chasehq | ZVariant::Sci => (0x20, 0xE0),
            ZVariant::Dblaxle => (0x40, 0xC0),
            _ => (0x00, 0xFF),
        };
        let drive = Drive::read(&self.input, 0);
        let steer_byte = if self.input.pointer.on_screen && drive.steer == 0 {
            let x = f32::from(left) + (f32::from(right) - f32::from(left)) * self.input.pointer.x;
            x.clamp(0.0, 255.0) as u16
        } else {
            u16::from(drive.steer_in(left, right))
        };
        0xFF80u16.wrapping_add(steer_byte)
    }

    fn sample_adc(&self, ch: u8) -> u8 {
        if self.spec.variant == ZVariant::Spacegun {
            // Potentiometer guns, P1 on channels 0/1 and P2 on 2/3; X falls to the right
            // (`PORT_REVERSE` in MAME `taito_z.cpp`).
            let g = self.input.guns[usize::from((ch >> 1) & 1)];
            return if ch & 1 == 0 { g.scale_x(255, 0) as u8 } else { g.scale_y(0, 255) as u8 };
        }
        let p1 = self.input.pads[0];
        let ax = self.input.axes[0];
        let x_axis = if ax[0].abs() > 512 { ax[0] } else { ax[2] };
        let y_axis = if ax[1].abs() > 512 { ax[1] } else { ax[3] };
        let x1 = if self.input.pointer.on_screen {
            (self.input.pointer.x.clamp(0.0, 1.0) * 255.0) as u8
        } else if x_axis.abs() > 512 {
            ((i32::from(x_axis) + 32768) >> 8).clamp(0, 255) as u8
        } else if p1.has(ArcadePad::LEFT) {
            0x28
        } else if p1.has(ArcadePad::RIGHT) {
            0xD8
        } else {
            0x80
        };
        let y1 = if self.input.pointer.on_screen {
            (self.input.pointer.y.clamp(0.0, 1.0) * 255.0) as u8
        } else if y_axis.abs() > 512 {
            // Host Y axis is positive-up; screen Y is 0 at top.
            ((32767 - i32::from(y_axis)) >> 8).clamp(0, 255) as u8
        } else if p1.has(ArcadePad::UP) {
            0x28
        } else if p1.has(ArcadePad::DOWN) {
            0xD8
        } else {
            0x80
        };
        match (self.spec.variant, ch & 3) {
            (ZVariant::Bshark, 0) => x1,
            (ZVariant::Bshark, 2) => y1,
            (ZVariant::Nightstr, 0) => x1,
            (ZVariant::Nightstr, 1) => y1,
            (ZVariant::Spacegun, 0) => x1,
            (ZVariant::Spacegun, 1) => y1,
            (ZVariant::Spacegun, 2) => 0x80,
            (ZVariant::Spacegun, 3) => 0x80,
            _ => 0x80,
        }
    }

    fn in0_byte(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let drive = Drive::read(&self.input, 0);
        let (gas_held, brake_held) = (drive.gas_on(), drive.brake_on());
        match self.spec.variant {
            ZVariant::Chasehq => {
                // TC0040IOC port 2: bits 2,3 = COIN1/COIN2 (ACTIVE_HIGH), bit 4 = SERVICE1 (LOW),
                // bit 5 = Brake switch (LOW when DSWA bit 1 == 1, default Upright cabinet).
                let mut v = 0x33u8;
                if p1.has(ArcadePad::COIN) {
                    v |= 0x04;
                }
                if p2.has(ArcadePad::COIN) {
                    v |= 0x08;
                }
                if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                    v &= !0x10;
                }
                if brake_held {
                    v &= !0x20;
                }
                v
            }
            ZVariant::Contcirc => {
                // TC0040IOC port 2: bits 2,3 = COIN2/COIN1 (ACTIVE_HIGH), bit 4 = SERVICE1 (LOW),
                // bits 5..7 = analog gas pedal (ACTIVE_HIGH, 0 at rest) when DSWA bit 0 == 1.
                let mut v = 0x13u8;
                if p2.has(ArcadePad::COIN) {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::COIN) {
                    v |= 0x08;
                }
                if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                    v &= !0x10;
                }
                if (self.dsw_a & 0x01) != 0 {
                    v |= pedal_gray(drive.gas) << 5;
                } else {
                    v |= 0xE0;
                    if gas_held {
                        v &= !0xE0;
                    }
                }
                v
            }
            ZVariant::Enforce => {
                // TC0040IOC port 2: bits 2,3 = COIN2/COIN1 (HIGH), bit 4 = SERVICE1 (LOW),
                // bits 5..7 = P1 UP/DOWN/LEFT (LOW).
                let mut v = 0xF3u8;
                if p2.has(ArcadePad::COIN) {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::COIN) {
                    v |= 0x08;
                }
                if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                    v &= !0x10;
                }
                if p1.has(ArcadePad::UP) {
                    v &= !0x20;
                }
                if p1.has(ArcadePad::DOWN) {
                    v &= !0x40;
                }
                if p1.has(ArcadePad::LEFT) {
                    v &= !0x80;
                }
                v
            }
            ZVariant::Bshark => {
                // TC0220IOC port 2: bit 0 = COIN2, bit 1 = COIN1, bit 2 = SERVICE1, bit 3 = TILT.
                let mut v = 0xFFu8;
                if p2.has(ArcadePad::COIN) {
                    v &= !0x01;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                    v &= !0x04;
                }
                v
            }
            ZVariant::Sci => {
                // bit 1 = Gun Trigger, bit 2 = COIN1, bit 3 = COIN2, bit 4 = SERVICE1, bit 5 = Brake.
                let mut v = 0xFFu8;
                if drive.extra[0] {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x04;
                }
                if p2.has(ArcadePad::COIN) {
                    v &= !0x08;
                }
                if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                    v &= !0x10;
                }
                if brake_held {
                    v &= !0x20;
                }
                v
            }
            ZVariant::Nightstr => {
                // bit 4 = COIN2, bit 5 = COIN1, bit 6 = SERVICE1, bit 7 = TILT (all ACTIVE_LOW).
                let mut v = 0xFFu8;
                if p2.has(ArcadePad::COIN) {
                    v &= !0x10;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x20;
                }
                if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                    v &= !0x40;
                }
                v
            }
            ZVariant::Aquajack => {
                // bit 1 = P1 BTN4, bit 2 = COIN1, bit 3 = COIN2, bit 4 = SERVICE1, bit 5 = TILT.
                let mut v = 0xFFu8;
                if p1.has(ArcadePad::BTN4) || p1.has(ArcadePad::START) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x04;
                }
                if p2.has(ArcadePad::COIN) {
                    v &= !0x08;
                }
                if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                    v &= !0x10;
                }
                v
            }
            ZVariant::Spacegun => {
                // bit 0/1 = P1/P2 BTN3, bit 2 = COIN2, bit 3 = COIN1, bit 4 = SERVICE1,
                // bit 6 = START1, bit 7 = START2.
                let mut v = 0xFFu8;
                if p1.has(ArcadePad::BTN3) {
                    v &= !0x01;
                }
                if p2.has(ArcadePad::BTN3) {
                    v &= !0x02;
                }
                if p2.has(ArcadePad::COIN) {
                    v &= !0x04;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x08;
                }
                if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                    v &= !0x10;
                }
                if p1.has(ArcadePad::START) {
                    v &= !0x40;
                }
                if p2.has(ArcadePad::START) {
                    v &= !0x80;
                }
                v
            }
            ZVariant::Dblaxle | ZVariant::Racingb => {
                // bit 1 = Shifter, bit 2 = COIN1, bit 3 = COIN2, bit 4 = SERVICE1,
                // bit 5 = Brake, bit 7 = Reverse (dblaxle).
                let mut v = 0xFFu8;
                if self.gear.high() {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x04;
                }
                if p2.has(ArcadePad::COIN) {
                    v &= !0x08;
                }
                if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                    v &= !0x10;
                }
                if brake_held {
                    v &= !0x20;
                }
                if self.spec.variant == ZVariant::Dblaxle && drive.extra[1] {
                    v &= !0x80;
                }
                v
            }
        }
    }

    fn in1_byte(&self) -> u8 {
        let p1 = self.input.pads[0];
        let drive = Drive::read(&self.input, 0);
        let (gas_held, brake_held) = (drive.gas_on(), drive.brake_on());
        match self.spec.variant {
            ZVariant::Chasehq => {
                // TC0040IOC port 3: bit 0 = Turbo, bit 1 = Tilt, bit 2 = Calibrate, bit 3 = START1,
                // bit 4 = Shifter (Low/High toggle), bit 5 = Gas switch (all ACTIVE_LOW).
                let mut v = 0x3Fu8;
                if drive.extra[0] {
                    v &= !0x01;
                }
                if p1.has(ArcadePad::START) {
                    v &= !0x08;
                }
                if self.gear.high() {
                    v &= !0x10;
                }
                if gas_held {
                    v &= !0x20;
                }
                v
            }
            ZVariant::Contcirc => {
                // bit 2 = TILT, bit 3 = START1, bit 4 = Shifter, bits 5..7 = analog brake pedal (0 at rest).
                let mut v = 0x1Fu8;
                if p1.has(ArcadePad::START) {
                    v &= !0x08;
                }
                if self.gear.high() {
                    v &= !0x10;
                }
                if (self.dsw_a & 0x01) != 0 {
                    v |= pedal_gray(drive.brake) << 5;
                } else {
                    v |= 0xE0;
                    if brake_held {
                        v &= !0xE0;
                    }
                }
                v
            }
            ZVariant::Enforce => {
                // bit 0 = BTN2, bit 1 = BTN1, bit 2 = TILT, bit 3 = START1, bit 7 = RIGHT.
                let mut v = 0xFFu8;
                if p1.has(ArcadePad::BTN2) {
                    v &= !0x01;
                }
                if p1.has(ArcadePad::BTN1) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::START) {
                    v &= !0x08;
                }
                if p1.has(ArcadePad::RIGHT) {
                    v &= !0x80;
                }
                v
            }
            ZVariant::Sci => {
                // bit 0 = Turbo, bit 3 = START1, bit 4 = Shifter, bit 5 = Gas.
                let mut v = 0xFFu8;
                if drive.extra[1] {
                    v &= !0x01;
                }
                if p1.has(ArcadePad::START) {
                    v &= !0x08;
                }
                if self.gear.high() {
                    v &= !0x10;
                }
                if gas_held {
                    v &= !0x20;
                }
                v
            }
            ZVariant::Dblaxle | ZVariant::Racingb => {
                // bit 0 = Nitro / Pit In, bit 3 = START1, bit 5 = Gas.
                let mut v = 0xFFu8;
                if drive.extra[0] {
                    v &= !0x01;
                }
                if p1.has(ArcadePad::START) {
                    v &= !0x08;
                }
                if gas_held {
                    v &= !0x20;
                }
                v
            }
            ZVariant::Aquajack => {
                // bit 0 = UP, bit 1 = LEFT, bit 2 = RIGHT, bit 3 = DOWN,
                // bit 4 = BTN3, bit 5 = BTN2, bit 6 = BTN1.
                let mut v = 0xFFu8;
                if p1.has(ArcadePad::UP) {
                    v &= !0x01;
                }
                if p1.has(ArcadePad::LEFT) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::RIGHT) {
                    v &= !0x04;
                }
                if p1.has(ArcadePad::DOWN) {
                    v &= !0x08;
                }
                if p1.has(ArcadePad::BTN3) {
                    v &= !0x10;
                }
                if p1.has(ArcadePad::BTN2) || self.input.pointer.right {
                    v &= !0x20;
                }
                if p1.has(ArcadePad::BTN1) || self.input.pointer.left {
                    v &= !0x40;
                }
                v
            }
            ZVariant::Bshark | ZVariant::Nightstr | ZVariant::Spacegun => 0xFF,
        }
    }

    fn in2_byte(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        match self.spec.variant {
            ZVariant::Bshark => {
                // bit 0 = START1, bit 1 = START2, bit 2 = BTN2, bit 3 = BTN3, bit 6 = Fire (BTN1).
                let mut v = 0xFFu8;
                if p1.has(ArcadePad::START) {
                    v &= !0x01;
                }
                if p2.has(ArcadePad::START) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::BTN2) || self.input.pointer.right {
                    v &= !0x04;
                }
                if p1.has(ArcadePad::BTN3) {
                    v &= !0x08;
                }
                if p1.has(ArcadePad::BTN1) || self.input.pointer.left {
                    v &= !0x40;
                }
                v
            }
            ZVariant::Nightstr => {
                // bit 0 = START1, bit 1 = START2, bits 2..5 = U/D/L/R, bit 6 = BTN1, bit 7 = BTN2.
                let mut v = 0xFFu8;
                if p1.has(ArcadePad::START) {
                    v &= !0x01;
                }
                if p2.has(ArcadePad::START) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::UP) {
                    v &= !0x04;
                }
                if p1.has(ArcadePad::DOWN) {
                    v &= !0x08;
                }
                if p1.has(ArcadePad::LEFT) {
                    v &= !0x10;
                }
                if p1.has(ArcadePad::RIGHT) {
                    v &= !0x20;
                }
                if p1.has(ArcadePad::BTN1) || self.input.pointer.left {
                    v &= !0x40;
                }
                if p1.has(ArcadePad::BTN2) || self.input.pointer.right {
                    v &= !0x80;
                }
                v
            }
            ZVariant::Spacegun => {
                // bit 0/1 = P1/P2 trigger, bit 2/3 = P1/P2 second button.
                let mut v = 0xFFu8;
                for (p, g) in self.input.guns[..2].iter().enumerate() {
                    if g.fire {
                        v &= !(0x01 << p);
                    }
                    if g.second {
                        v &= !(0x04 << p);
                    }
                }
                v
            }
            _ => 0xFF,
        }
    }

    fn read_ioc(&self, offset: usize) -> u8 {
        let mut dswa = self.dsw_a;
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            if self.spec.variant == ZVariant::Aquajack {
                dswa &= !0x20;
            } else {
                dswa &= !0x04;
            }
        }
        let p2_or_eep = if self.spec.variant == ZVariant::Spacegun {
            if self.eeprom.output() { 0x80 } else { 0x00 }
        } else {
            self.in1_byte()
        };
        self.ioc.read(offset, dswa, self.dsw_b, self.in0_byte(), p2_or_eep, self.in2_byte())
    }

    fn read_tc0040_bypass(&self, is_chasehq: bool) -> u8 {
        let port = self.ioc.port;
        let steer = self.steer_word();
        if is_chasehq {
            match port {
                0x08..=0x0B => 0xFF,
                0x0C => (steer & 0xFF) as u8,
                0x0D => (steer >> 8) as u8,
                _ => self.read_ioc(usize::from(port)),
            }
        } else {
            match port {
                0x08 => (steer & 0xFF) as u8,
                0x09 => (steer >> 8) as u8,
                _ => self.read_ioc(usize::from(port)),
            }
        }
    }

    fn write_cpua_ctrl(&mut self, data: u16, mask: u16) {
        let b = if mask == 0xFF00 { (data >> 8) as u8 } else { (data & 0xFF) as u8 };
        let was_reset = self.sub_in_reset;
        self.cpua_ctrl = b;
        self.sub_in_reset = (b & 0x01) == 0;
        if was_reset && !self.sub_in_reset {
            self.sub_reset_requested = true;
        }
    }

    #[inline]
    fn ym_read_port(&mut self, port: u8, at: u64) -> u8 {
        self.catch_up_audio(at);
        let mut v = self.ym2610.read_port(port & 3);
        if (port & 3) == 0 && at < self.ym_busy_until {
            v |= 0x80;
        }
        v
    }

    #[inline]
    fn ym_write_port(&mut self, port: u8, val: u8, at: u64) {
        self.catch_up_audio(at);
        let p = port & 3;
        self.ym2610.write_port(p, val);
        if (p & 1) == 1 {
            // YM2610 (8 MHz, prescaler 6, 32 FM clocks = 192 master clocks).
            let busy_cycles = (192u64 * self.audio_clock_hz) / 8_000_000;
            self.ym_busy_until = at.saturating_add(busy_cycles);
        }
    }

    #[inline]
    fn pancontrol_w(&mut self, offset: usize, val: u8, at: u64) {
        self.catch_up_audio(at);
        self.pan[offset & 3] = val;
    }

    fn write_contcirc_out(&mut self, data: u8) {
        let was_reset = self.z80_in_reset;
        self.z80_in_reset = (data & 0x01) == 0;
        if was_reset && !self.z80_in_reset {
            self.z80_reset_requested = true;
        }
        self.road_palbank = (data >> 6) & 3;
    }

    fn write_syt(&mut self, byte_off: u32, data: u16, mask: u16) {
        if (mask & 0x00FF) == 0 {
            return;
        }
        let b = (data & 0xFF) as u8;
        if (byte_off & 2) == 0 {
            self.syt.master_port_w(b);
        } else if self.syt.master_comm_w(b) {
            self.z80_reset_requested = true;
        }
    }

    fn read_syt(&mut self, byte_off: u32) -> u16 {
        if (byte_off & 2) != 0 { u16::from(self.syt.master_comm_r()) } else { 0xFFFF }
    }

    #[inline]
    fn read_be(mem: &[u8], off: usize) -> u16 {
        let i = off % mem.len().max(2);
        u16::from_be_bytes([
            mem.get(i).copied().unwrap_or(0xFF),
            mem.get(i + 1).copied().unwrap_or(0xFF),
        ])
    }

    #[inline]
    fn write_be(mem: &mut [u8], off: usize, data: u16, mask: u16) {
        if off + 1 >= mem.len() {
            return;
        }
        if (mask & 0xFF00) != 0 {
            mem[off] = (data >> 8) as u8;
        }
        if (mask & 0x00FF) != 0 {
            mem[off + 1] = data as u8;
        }
    }

    fn read_cpua_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if a < self.main_rom.len() as u32 {
            return Self::read_be(&self.main_rom, a as usize);
        }
        match self.spec.variant {
            ZVariant::Contcirc => match a {
                0x08_0000..=0x08_3FFE => Self::read_be(&self.main_ram, (a - 0x08_0000) as usize),
                0x08_4000..=0x08_7FFE => Self::read_be(&self.shared_ram, (a - 0x08_4000) as usize),
                0x10_0000..=0x10_0006 => self.palette.word_r(((a - 0x10_0000) >> 1) as usize),
                0x20_0000..=0x20_FFFE => {
                    self.scn.as_ref().map_or(0, |s| s.ram_r(((a - 0x20_0000) >> 1) as usize))
                }
                0x22_0000..=0x22_000E => {
                    self.scn.as_ref().map_or(0, |s| s.ctrl_r(((a - 0x22_0000) >> 1) as usize))
                }
                0x30_0000..=0x30_1FFE => {
                    self.rod.as_ref().map_or(0, |r| r.word_r(((a - 0x30_0000) >> 1) as usize))
                }
                0x40_0000..=0x40_06FE => {
                    self.spriteram.get(((a - 0x40_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                _ => 0xFFFF,
            },
            ZVariant::Enforce => match a {
                0x10_0000..=0x10_3FFE => Self::read_be(&self.main_ram, (a - 0x10_0000) as usize),
                0x10_4000..=0x10_7FFE => Self::read_be(&self.shared_ram, (a - 0x10_4000) as usize),
                0x30_0000..=0x30_06FE => {
                    self.spriteram.get(((a - 0x30_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                0x40_0000..=0x40_1FFE => {
                    self.rod.as_ref().map_or(0, |r| r.word_r(((a - 0x40_0000) >> 1) as usize))
                }
                0x50_0000..=0x50_0006 => self.palette.word_r(((a - 0x50_0000) >> 1) as usize),
                0x60_0000..=0x60_FFFE => {
                    self.scn.as_ref().map_or(0, |s| s.ram_r(((a - 0x60_0000) >> 1) as usize))
                }
                0x62_0000..=0x62_000E => {
                    self.scn.as_ref().map_or(0, |s| s.ctrl_r(((a - 0x62_0000) >> 1) as usize))
                }
                _ => 0xFFFF,
            },
            ZVariant::Chasehq => match a {
                0x10_0000..=0x10_7FFE => Self::read_be(&self.main_ram, (a - 0x10_0000) as usize),
                0x10_8000..=0x10_BFFE => Self::read_be(&self.shared_ram, (a - 0x10_8000) as usize),
                0x10_C000..=0x10_FFFE => Self::read_be(&self.main_ram, (a - 0x10_0000) as usize),
                0x40_0000 => u16::from(self.read_tc0040_bypass(true)),
                0x40_0002 => 0,
                0x82_0000..=0x82_0002 => self.read_syt(a - 0x82_0000),
                0xA0_0000..=0xA0_0006 => self.palette.word_r(((a - 0xA0_0000) >> 1) as usize),
                0xC0_0000..=0xC0_FFFE => {
                    self.scn.as_ref().map_or(0, |s| s.ram_r(((a - 0xC0_0000) >> 1) as usize))
                }
                0xC2_0000..=0xC2_000E => {
                    self.scn.as_ref().map_or(0, |s| s.ctrl_r(((a - 0xC2_0000) >> 1) as usize))
                }
                0xD0_0000..=0xD0_07FE => {
                    self.spriteram.get(((a - 0xD0_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                0xE0_0000..=0xE0_03FE => {
                    let off = (a - 0xE0_0000) >> 1;
                    if off == 0x101 { 0x55 } else { 0 }
                }
                _ => 0xFFFF,
            },
            ZVariant::Bshark => match a {
                0x10_0000..=0x10_FFFE => Self::read_be(&self.main_ram, (a - 0x10_0000) as usize),
                0x11_0000..=0x11_3FFE => Self::read_be(&self.shared_ram, (a - 0x11_0000) as usize),
                0x40_0000..=0x40_000E => u16::from(self.read_ioc(((a - 0x40_0000) >> 1) as usize)),
                0x80_0000..=0x80_000E => {
                    self.adc_irq_a = false;
                    u16::from(self.adc_latch)
                }
                0xA0_0000..=0xA0_1FFE => self.palette.direct_r(((a - 0xA0_0000) >> 1) as usize),
                0xC0_0000..=0xC0_0FFE => {
                    self.spriteram.get(((a - 0xC0_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                0xD0_0000..=0xD0_FFFE => {
                    self.scn.as_ref().map_or(0, |s| s.ram_r(((a - 0xD0_0000) >> 1) as usize))
                }
                0xD2_0000..=0xD2_000E => {
                    self.scn.as_ref().map_or(0, |s| s.ctrl_r(((a - 0xD2_0000) >> 1) as usize))
                }
                _ => 0xFFFF,
            },
            ZVariant::Sci => match a {
                0x10_0000..=0x10_7FFE => Self::read_be(&self.main_ram, (a - 0x10_0000) as usize),
                0x10_8000..=0x10_BFFE => Self::read_be(&self.shared_ram, (a - 0x10_8000) as usize),
                0x10_C000..=0x10_FFFE => Self::read_be(&self.main_ram, (a - 0x10_0000) as usize),
                0x20_0000..=0x20_000E => u16::from(self.read_ioc(((a - 0x20_0000) >> 1) as usize)),
                0x20_0010..=0x20_001E => {
                    let off = (a - 0x20_0010) >> 1;
                    let steer = self.steer_word();
                    match off {
                        4 => steer & 0xFF,
                        5 => steer >> 8,
                        _ => 0xFF,
                    }
                }
                0x42_0000..=0x42_0002 => self.read_syt(a - 0x42_0000),
                0x80_0000..=0x80_1FFE => self.palette.direct_r(((a - 0x80_0000) >> 1) as usize),
                0xA0_0000..=0xA0_FFFE => {
                    self.scn.as_ref().map_or(0, |s| s.ram_r(((a - 0xA0_0000) >> 1) as usize))
                }
                0xA2_0000..=0xA2_000E => {
                    self.scn.as_ref().map_or(0, |s| s.ctrl_r(((a - 0xA2_0000) >> 1) as usize))
                }
                0xC0_0000..=0xC0_3FFE => {
                    self.spriteram.get(((a - 0xC0_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                0xC0_8000 => u16::from(self.sci_spriteframe) << 8,
                _ => 0xFFFF,
            },
            ZVariant::Nightstr => match a {
                0x10_0000..=0x10_FFFE => Self::read_be(&self.main_ram, (a - 0x10_0000) as usize),
                0x11_0000..=0x11_3FFE => Self::read_be(&self.shared_ram, (a - 0x11_0000) as usize),
                0x40_0000..=0x40_000E => u16::from(self.read_ioc(((a - 0x40_0000) >> 1) as usize)),
                0x82_0000..=0x82_0002 => self.read_syt(a - 0x82_0000),
                0xA0_0000..=0xA0_0006 => self.palette.word_r(((a - 0xA0_0000) >> 1) as usize),
                0xC0_0000..=0xC0_FFFE => {
                    self.scn.as_ref().map_or(0, |s| s.ram_r(((a - 0xC0_0000) >> 1) as usize))
                }
                0xC2_0000..=0xC2_000E => {
                    self.scn.as_ref().map_or(0, |s| s.ctrl_r(((a - 0xC2_0000) >> 1) as usize))
                }
                0xD0_0000..=0xD0_07FE => {
                    self.spriteram.get(((a - 0xD0_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                0xE4_0000..=0xE4_000E => {
                    self.adc_irq_a = false;
                    u16::from(self.adc_latch)
                }
                _ => 0xFFFF,
            },
            ZVariant::Aquajack => match a {
                0x10_0000..=0x10_3FFE => Self::read_be(&self.main_ram, (a - 0x10_0000) as usize),
                0x10_4000..=0x10_7FFE => Self::read_be(&self.shared_ram, (a - 0x10_4000) as usize),
                0x30_0000..=0x30_0006 => self.palette.word_r(((a - 0x30_0000) >> 1) as usize),
                0x80_0000..=0x80_1FFE => {
                    self.rod.as_ref().map_or(0, |r| r.word_r(((a - 0x80_0000) >> 1) as usize))
                }
                0xA0_0000..=0xA0_FFFE => {
                    self.scn.as_ref().map_or(0, |s| s.ram_r(((a - 0xA0_0000) >> 1) as usize))
                }
                0xA2_0000..=0xA2_000E => {
                    self.scn.as_ref().map_or(0, |s| s.ctrl_r(((a - 0xA2_0000) >> 1) as usize))
                }
                0xC4_0000..=0xC4_03FE => {
                    self.spriteram.get(((a - 0xC4_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                _ => 0xFFFF,
            },
            ZVariant::Spacegun => match a {
                0x30_C000..=0x30_FFFE => Self::read_be(&self.main_ram, (a - 0x30_C000) as usize),
                0x31_0000..=0x31_FFFE => Self::read_be(&self.shared_ram, (a - 0x31_0000) as usize),
                0x50_0000..=0x50_05FE => {
                    self.spriteram.get(((a - 0x50_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                0x90_0000..=0x90_FFFE => {
                    self.scn.as_ref().map_or(0, |s| s.ram_r(((a - 0x90_0000) >> 1) as usize))
                }
                0x92_0000..=0x92_000E => {
                    self.scn.as_ref().map_or(0, |s| s.ctrl_r(((a - 0x92_0000) >> 1) as usize))
                }
                0xB0_0000..=0xB0_0006 => self.palette.word_r(((a - 0xB0_0000) >> 1) as usize),
                _ => 0xFFFF,
            },
            ZVariant::Dblaxle => match a {
                0x20_0000..=0x20_3FFE => Self::read_be(&self.main_ram, (a - 0x20_0000) as usize),
                0x21_0000..=0x21_FFFE => Self::read_be(&self.shared_ram, (a - 0x21_0000) as usize),
                0x40_0000..=0x40_000E => {
                    u16::from(self.read_ioc((((a - 0x40_0000) >> 1) as usize) ^ 1))
                }
                0x40_0010..=0x40_001E => {
                    let off = (a - 0x40_0010) >> 1;
                    let steer = self.steer_word();
                    match off {
                        4 => steer >> 8,
                        5 => steer & 0xFF,
                        _ => 0,
                    }
                }
                0x62_0000..=0x62_0002 => self.read_syt(a - 0x62_0000),
                0x80_0000..=0x80_1FFE => self.palette.direct_r(((a - 0x80_0000) >> 1) as usize),
                0x90_0000..=0x90_FFFE => {
                    self.scp.as_ref().map_or(0, |s| s.ram_r(((a - 0x90_0000) >> 1) as usize))
                }
                0xA0_0000..=0xA0_FFFE => {
                    self.scp.as_ref().map_or(0, |s| s.ram_r(((a - 0xA0_0000) >> 1) as usize))
                }
                0xA3_0000..=0xA3_002E => {
                    self.scp.as_ref().map_or(0, |s| s.ctrl_r(((a - 0xA3_0000) >> 1) as usize))
                }
                0xC0_0000..=0xC0_3FFE => {
                    self.spriteram.get(((a - 0xC0_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                _ => 0xFFFF,
            },
            ZVariant::Racingb => match a {
                0x10_0000..=0x10_3FFE => Self::read_be(&self.main_ram, (a - 0x10_0000) as usize),
                0x11_0000..=0x11_FFFE => Self::read_be(&self.shared_ram, (a - 0x11_0000) as usize),
                0x30_0000..=0x30_000E => {
                    u16::from(self.read_ioc((((a - 0x30_0000) >> 1) as usize) ^ 1))
                }
                0x30_0010..=0x30_001E => {
                    let off = (a - 0x30_0010) >> 1;
                    let steer = self.steer_word();
                    match off {
                        4 => steer >> 8,
                        5 => steer & 0xFF,
                        _ => 0,
                    }
                }
                0x52_0000..=0x52_0002 => self.read_syt(a - 0x52_0000),
                0x70_0000..=0x70_1FFE => self.palette.direct_r(((a - 0x70_0000) >> 1) as usize),
                0x90_0000..=0x90_FFFE => {
                    self.scp.as_ref().map_or(0, |s| s.ram_r(((a - 0x90_0000) >> 1) as usize))
                }
                0x93_0000..=0x93_002E => {
                    self.scp.as_ref().map_or(0, |s| s.ctrl_r(((a - 0x93_0000) >> 1) as usize))
                }
                0xB0_0000..=0xB0_3FFE => {
                    self.spriteram.get(((a - 0xB0_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                0xB0_8000 => u16::from(self.sci_spriteframe) << 8,
                _ => 0xFFFF,
            },
        }
    }

    fn write_cpua_word(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match self.spec.variant {
            ZVariant::Contcirc => match a {
                0x08_0000..=0x08_3FFE => {
                    Self::write_be(&mut self.main_ram, (a - 0x08_0000) as usize, data, mask);
                }
                0x08_4000..=0x08_7FFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x08_4000) as usize, data, mask);
                }
                0x09_0000 if (mask & 0x00FF) != 0 => self.write_contcirc_out(data as u8),
                0x10_0000..=0x10_0006 => self.palette.word_w(((a - 0x10_0000) >> 1) as usize, data),
                0x20_0000..=0x20_FFFE => {
                    if let Some(ref mut s) = self.scn {
                        s.ram_w(((a - 0x20_0000) >> 1) as usize, data, mask);
                    }
                }
                0x22_0000..=0x22_000E => {
                    if let Some(ref mut s) = self.scn {
                        s.ctrl_w(((a - 0x22_0000) >> 1) as usize, data, mask);
                    }
                }
                0x30_0000..=0x30_1FFE => {
                    if let Some(ref mut r) = self.rod {
                        r.word_w(((a - 0x30_0000) >> 1) as usize, data, mask);
                    }
                }
                0x40_0000..=0x40_06FE => {
                    let idx = ((a - 0x40_0000) >> 1) as usize;
                    self.spriteram[idx] = (self.spriteram[idx] & !mask) | (data & mask);
                }
                _ => {}
            },
            ZVariant::Enforce => match a {
                0x10_0000..=0x10_3FFE => {
                    Self::write_be(&mut self.main_ram, (a - 0x10_0000) as usize, data, mask);
                }
                0x10_4000..=0x10_7FFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x10_4000) as usize, data, mask);
                }
                0x20_0000 if (mask & 0x00FF) != 0 => self.write_contcirc_out(data as u8),
                0x30_0000..=0x30_06FE => {
                    let idx = ((a - 0x30_0000) >> 1) as usize;
                    self.spriteram[idx] = (self.spriteram[idx] & !mask) | (data & mask);
                }
                0x40_0000..=0x40_1FFE => {
                    if let Some(ref mut r) = self.rod {
                        r.word_w(((a - 0x40_0000) >> 1) as usize, data, mask);
                    }
                }
                0x50_0000..=0x50_0006 => self.palette.word_w(((a - 0x50_0000) >> 1) as usize, data),
                0x60_0000..=0x60_FFFE => {
                    if let Some(ref mut s) = self.scn {
                        s.ram_w(((a - 0x60_0000) >> 1) as usize, data, mask);
                    }
                }
                0x62_0000..=0x62_000E => {
                    if let Some(ref mut s) = self.scn {
                        s.ctrl_w(((a - 0x62_0000) >> 1) as usize, data, mask);
                    }
                }
                _ => {}
            },
            ZVariant::Chasehq => match a {
                0x10_0000..=0x10_7FFE => {
                    Self::write_be(&mut self.main_ram, (a - 0x10_0000) as usize, data, mask);
                }
                0x10_8000..=0x10_BFFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x10_8000) as usize, data, mask);
                }
                0x10_C000..=0x10_FFFE => {
                    Self::write_be(&mut self.main_ram, (a - 0x10_0000) as usize, data, mask);
                }
                0x40_0000..=0x40_0002 if (mask & 0x00FF) != 0 => {
                    self.ioc.write_tc0040(((a - 0x40_0000) >> 1) as usize, data as u8);
                }
                0x80_0000 => self.write_cpua_ctrl(data, mask),
                0x82_0000..=0x82_0002 => self.write_syt(a - 0x82_0000, data, mask),
                0xA0_0000..=0xA0_0006 => self.palette.word_w(((a - 0xA0_0000) >> 1) as usize, data),
                0xC0_0000..=0xC0_FFFE => {
                    if let Some(ref mut s) = self.scn {
                        s.ram_w(((a - 0xC0_0000) >> 1) as usize, data, mask);
                    }
                }
                0xC2_0000..=0xC2_000E => {
                    if let Some(ref mut s) = self.scn {
                        s.ctrl_w(((a - 0xC2_0000) >> 1) as usize, data, mask);
                    }
                }
                0xD0_0000..=0xD0_07FE => {
                    let idx = ((a - 0xD0_0000) >> 1) as usize;
                    self.spriteram[idx] = (self.spriteram[idx] & !mask) | (data & mask);
                }
                _ => {}
            },
            ZVariant::Bshark => match a {
                0x10_0000..=0x10_FFFE => {
                    Self::write_be(&mut self.main_ram, (a - 0x10_0000) as usize, data, mask);
                }
                0x11_0000..=0x11_3FFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x11_0000) as usize, data, mask);
                }
                0x40_0000..=0x40_000E if (mask & 0x00FF) != 0 => {
                    self.ioc.write(((a - 0x40_0000) >> 1) as usize, data as u8);
                }
                0x60_0000 => self.write_cpua_ctrl(data, mask),
                0x80_0000..=0x80_000E if (mask & 0x00FF) != 0 => {
                    self.adc_channel = ((a - 0x80_0000) >> 1) as u8 & 7;
                    self.adc_latch = self.sample_adc(self.adc_channel);
                    self.adc_irq_a = true;
                }
                0xA0_0000..=0xA0_1FFE => {
                    self.palette.direct_w(((a - 0xA0_0000) >> 1) as usize, data, mask);
                }
                0xC0_0000..=0xC0_0FFE => {
                    let idx = ((a - 0xC0_0000) >> 1) as usize;
                    self.spriteram[idx] = (self.spriteram[idx] & !mask) | (data & mask);
                }
                0xD0_0000..=0xD0_FFFE => {
                    if let Some(ref mut s) = self.scn {
                        s.ram_w(((a - 0xD0_0000) >> 1) as usize, data, mask);
                    }
                }
                0xD2_0000..=0xD2_000E => {
                    if let Some(ref mut s) = self.scn {
                        s.ctrl_w(((a - 0xD2_0000) >> 1) as usize, data, mask);
                    }
                }
                _ => {}
            },
            ZVariant::Sci => match a {
                0x10_0000..=0x10_7FFE => {
                    Self::write_be(&mut self.main_ram, (a - 0x10_0000) as usize, data, mask);
                }
                0x10_8000..=0x10_BFFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x10_8000) as usize, data, mask);
                }
                0x10_C000..=0x10_FFFE => {
                    Self::write_be(&mut self.main_ram, (a - 0x10_0000) as usize, data, mask);
                }
                0x20_0000..=0x20_000E if (mask & 0x00FF) != 0 => {
                    self.ioc.write(((a - 0x20_0000) >> 1) as usize, data as u8);
                }
                0x40_0000 => self.write_cpua_ctrl(data, mask),
                0x42_0000..=0x42_0002 => self.write_syt(a - 0x42_0000, data, mask),
                0x80_0000..=0x80_1FFE => {
                    self.palette.direct_w(((a - 0x80_0000) >> 1) as usize, data, mask);
                }
                0xA0_0000..=0xA0_FFFE => {
                    if let Some(ref mut s) = self.scn {
                        s.ram_w(((a - 0xA0_0000) >> 1) as usize, data, mask);
                    }
                }
                0xA2_0000..=0xA2_000E => {
                    if let Some(ref mut s) = self.scn {
                        s.ctrl_w(((a - 0xA2_0000) >> 1) as usize, data, mask);
                    }
                }
                0xC0_0000..=0xC0_3FFE => {
                    let idx = ((a - 0xC0_0000) >> 1) as usize;
                    self.spriteram[idx] = (self.spriteram[idx] & !mask) | (data & mask);
                }
                0xC0_8000 => self.sci_spriteframe = (data >> 8) as u8,
                _ => {}
            },
            ZVariant::Nightstr => match a {
                0x10_0000..=0x10_FFFE => {
                    Self::write_be(&mut self.main_ram, (a - 0x10_0000) as usize, data, mask);
                }
                0x11_0000..=0x11_3FFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x11_0000) as usize, data, mask);
                }
                0x40_0000..=0x40_000E if (mask & 0x00FF) != 0 => {
                    self.ioc.write(((a - 0x40_0000) >> 1) as usize, data as u8);
                }
                0x80_0000 => self.write_cpua_ctrl(data, mask),
                0x82_0000..=0x82_0002 => self.write_syt(a - 0x82_0000, data, mask),
                0xA0_0000..=0xA0_0006 => self.palette.word_w(((a - 0xA0_0000) >> 1) as usize, data),
                0xC0_0000..=0xC0_FFFE => {
                    if let Some(ref mut s) = self.scn {
                        s.ram_w(((a - 0xC0_0000) >> 1) as usize, data, mask);
                    }
                }
                0xC2_0000..=0xC2_000E => {
                    if let Some(ref mut s) = self.scn {
                        s.ctrl_w(((a - 0xC2_0000) >> 1) as usize, data, mask);
                    }
                }
                0xD0_0000..=0xD0_07FE => {
                    let idx = ((a - 0xD0_0000) >> 1) as usize;
                    self.spriteram[idx] = (self.spriteram[idx] & !mask) | (data & mask);
                }
                0xE4_0000..=0xE4_000E if (mask & 0x00FF) != 0 => {
                    self.adc_channel = ((a - 0xE4_0000) >> 1) as u8 & 7;
                    self.adc_latch = self.sample_adc(self.adc_channel);
                    self.adc_irq_a = true;
                }
                _ => {}
            },
            ZVariant::Aquajack => match a {
                0x10_0000..=0x10_3FFE => {
                    Self::write_be(&mut self.main_ram, (a - 0x10_0000) as usize, data, mask);
                }
                0x10_4000..=0x10_7FFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x10_4000) as usize, data, mask);
                }
                0x20_0000 => self.write_cpua_ctrl(data, mask),
                0x30_0000..=0x30_0006 => self.palette.word_w(((a - 0x30_0000) >> 1) as usize, data),
                0x80_0000..=0x80_1FFE => {
                    if let Some(ref mut r) = self.rod {
                        r.word_w(((a - 0x80_0000) >> 1) as usize, data, mask);
                    }
                }
                0xA0_0000..=0xA0_FFFE => {
                    if let Some(ref mut s) = self.scn {
                        s.ram_w(((a - 0xA0_0000) >> 1) as usize, data, mask);
                    }
                }
                0xA2_0000..=0xA2_000E => {
                    if let Some(ref mut s) = self.scn {
                        s.ctrl_w(((a - 0xA2_0000) >> 1) as usize, data, mask);
                    }
                }
                0xC4_0000..=0xC4_03FE => {
                    let idx = ((a - 0xC4_0000) >> 1) as usize;
                    self.spriteram[idx] = (self.spriteram[idx] & !mask) | (data & mask);
                }
                _ => {}
            },
            ZVariant::Spacegun => match a {
                0x30_C000..=0x30_FFFE => {
                    Self::write_be(&mut self.main_ram, (a - 0x30_C000) as usize, data, mask);
                }
                0x31_0000..=0x31_FFFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x31_0000) as usize, data, mask);
                }
                0x50_0000..=0x50_05FE => {
                    let idx = ((a - 0x50_0000) >> 1) as usize;
                    self.spriteram[idx] = (self.spriteram[idx] & !mask) | (data & mask);
                }
                0x90_0000..=0x90_FFFE => {
                    if let Some(ref mut s) = self.scn {
                        s.ram_w(((a - 0x90_0000) >> 1) as usize, data, mask);
                    }
                }
                0x92_0000..=0x92_000E => {
                    if let Some(ref mut s) = self.scn {
                        s.ctrl_w(((a - 0x92_0000) >> 1) as usize, data, mask);
                    }
                }
                0xB0_0000..=0xB0_0006 => self.palette.word_w(((a - 0xB0_0000) >> 1) as usize, data),
                _ => {}
            },
            ZVariant::Dblaxle => match a {
                0x20_0000..=0x20_3FFE => {
                    Self::write_be(&mut self.main_ram, (a - 0x20_0000) as usize, data, mask);
                }
                0x21_0000..=0x21_FFFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x21_0000) as usize, data, mask);
                }
                0x40_0000..=0x40_000E if (mask & 0x00FF) != 0 => {
                    self.ioc.write((((a - 0x40_0000) >> 1) as usize) ^ 1, data as u8);
                }
                0x60_0000 => self.write_cpua_ctrl(data, mask),
                0x62_0000..=0x62_0002 => self.write_syt(a - 0x62_0000, data, mask),
                0x80_0000..=0x80_1FFE => {
                    self.palette.direct_w(((a - 0x80_0000) >> 1) as usize, data, mask);
                }
                0x90_0000..=0x90_FFFE => {
                    if let Some(ref mut s) = self.scp {
                        s.ram_w(((a - 0x90_0000) >> 1) as usize, data, mask);
                    }
                }
                0xA0_0000..=0xA0_FFFE => {
                    if let Some(ref mut s) = self.scp {
                        s.ram_w(((a - 0xA0_0000) >> 1) as usize, data, mask);
                    }
                }
                0xA3_0000..=0xA3_002E => {
                    if let Some(ref mut s) = self.scp {
                        s.ctrl_w(((a - 0xA3_0000) >> 1) as usize, data, mask);
                    }
                }
                0xC0_0000..=0xC0_3FFE => {
                    let idx = ((a - 0xC0_0000) >> 1) as usize;
                    self.spriteram[idx] = (self.spriteram[idx] & !mask) | (data & mask);
                }
                _ => {}
            },
            ZVariant::Racingb => match a {
                0x10_0000..=0x10_3FFE => {
                    Self::write_be(&mut self.main_ram, (a - 0x10_0000) as usize, data, mask);
                }
                0x11_0000..=0x11_FFFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x11_0000) as usize, data, mask);
                }
                0x30_0000..=0x30_000E if (mask & 0x00FF) != 0 => {
                    self.ioc.write((((a - 0x30_0000) >> 1) as usize) ^ 1, data as u8);
                }
                0x50_0002 => self.write_cpua_ctrl(data, mask),
                0x52_0000..=0x52_0002 => self.write_syt(a - 0x52_0000, data, mask),
                0x70_0000..=0x70_1FFE => {
                    self.palette.direct_w(((a - 0x70_0000) >> 1) as usize, data, mask);
                }
                0x90_0000..=0x90_FFFE => {
                    if let Some(ref mut s) = self.scp {
                        s.ram_w(((a - 0x90_0000) >> 1) as usize, data, mask);
                    }
                }
                0x93_0000..=0x93_002E => {
                    if let Some(ref mut s) = self.scp {
                        s.ctrl_w(((a - 0x93_0000) >> 1) as usize, data, mask);
                    }
                }
                0xB0_0000..=0xB0_3FFE => {
                    let idx = ((a - 0xB0_0000) >> 1) as usize;
                    self.spriteram[idx] = (self.spriteram[idx] & !mask) | (data & mask);
                }
                0xB0_8000 => self.sci_spriteframe = (data >> 8) as u8,
                _ => {}
            },
        }
    }

    fn read_cpub_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if a < self.sub_rom.len() as u32 {
            return Self::read_be(&self.sub_rom, a as usize);
        }
        match self.spec.variant {
            ZVariant::Contcirc => match a {
                0x08_0000..=0x08_3FFE => Self::read_be(&self.sub_ram, (a - 0x08_0000) as usize),
                0x08_4000..=0x08_7FFE => Self::read_be(&self.shared_ram, (a - 0x08_4000) as usize),
                0x10_0000 => u16::from(self.read_tc0040_bypass(false)),
                0x10_0002 => 0,
                0x20_0000..=0x20_0002 => self.read_syt(a - 0x20_0000),
                _ => 0xFFFF,
            },
            ZVariant::Enforce => match a {
                0x10_0000..=0x10_3FFE => Self::read_be(&self.sub_ram, (a - 0x10_0000) as usize),
                0x10_4000..=0x10_7FFE => Self::read_be(&self.shared_ram, (a - 0x10_4000) as usize),
                0x20_0000..=0x20_0002 => self.read_syt(a - 0x20_0000),
                0x30_0000 => u16::from(self.read_ioc(usize::from(self.ioc.port))),
                0x30_0002 => 0,
                _ => 0xFFFF,
            },
            ZVariant::Chasehq => match a {
                0x10_0000..=0x10_3FFE => Self::read_be(&self.sub_ram, (a - 0x10_0000) as usize),
                0x10_8000..=0x10_BFFE => Self::read_be(&self.shared_ram, (a - 0x10_8000) as usize),
                0x80_0000..=0x80_1FFE => {
                    self.rod.as_ref().map_or(0, |r| r.word_r(((a - 0x80_0000) >> 1) as usize))
                }
                _ => 0xFFFF,
            },
            ZVariant::Bshark => match a {
                0x10_8000..=0x10_BFFE => Self::read_be(&self.sub_ram, (a - 0x10_8000) as usize),
                0x11_0000..=0x11_3FFE => Self::read_be(&self.shared_ram, (a - 0x11_0000) as usize),
                0x60_0000..=0x60_0006 => {
                    u16::from(self.ym_read_port(((a - 0x60_0000) >> 1) as u8, at))
                }
                0x80_0000..=0x80_1FFE => {
                    self.rod.as_ref().map_or(0, |r| r.word_r(((a - 0x80_0000) >> 1) as usize))
                }
                _ => 0xFFFF,
            },
            ZVariant::Sci => match a {
                0x20_0000..=0x20_3FFE => Self::read_be(&self.sub_ram, (a - 0x20_0000) as usize),
                0x20_8000..=0x20_BFFE => Self::read_be(&self.shared_ram, (a - 0x20_8000) as usize),
                0xA0_0000..=0xA0_1FFE => {
                    self.rod.as_ref().map_or(0, |r| r.word_r(((a - 0xA0_0000) >> 1) as usize))
                }
                _ => 0xFFFF,
            },
            ZVariant::Nightstr => match a {
                0x10_0000..=0x10_3FFE => Self::read_be(&self.sub_ram, (a - 0x10_0000) as usize),
                0x10_4000..=0x10_7FFE => Self::read_be(&self.shared_ram, (a - 0x10_4000) as usize),
                0x80_0000..=0x80_1FFE => {
                    self.rod.as_ref().map_or(0, |r| r.word_r(((a - 0x80_0000) >> 1) as usize))
                }
                _ => 0xFFFF,
            },
            ZVariant::Aquajack => match a {
                0x10_0000..=0x10_3FFE => Self::read_be(&self.sub_ram, (a - 0x10_0000) as usize),
                0x10_4000..=0x10_7FFE => Self::read_be(&self.shared_ram, (a - 0x10_4000) as usize),
                0x20_0000..=0x20_000E => u16::from(self.read_ioc(((a - 0x20_0000) >> 1) as usize)),
                0x30_0000..=0x30_0002 => self.read_syt(a - 0x30_0000),
                0x80_0800..=0x80_083E => 0x00FF,
                _ => 0xFFFF,
            },
            ZVariant::Spacegun => match a {
                0x20_C000..=0x20_FFFE => Self::read_be(&self.sub_ram, (a - 0x20_C000) as usize),
                0x21_0000..=0x21_FFFE => Self::read_be(&self.shared_ram, (a - 0x21_0000) as usize),
                0x80_0000..=0x80_000E => u16::from(self.read_ioc(((a - 0x80_0000) >> 1) as usize)),
                0xC0_0000..=0xC0_0006 => {
                    u16::from(self.ym_read_port(((a - 0xC0_0000) >> 1) as u8, at))
                }
                0xF0_0000..=0xF0_000E => {
                    self.adc_irq_b = false;
                    u16::from(self.adc_latch)
                }
                _ => 0xFFFF,
            },
            ZVariant::Dblaxle => match a {
                0x10_0000..=0x10_3FFE => Self::read_be(&self.sub_ram, (a - 0x10_0000) as usize),
                0x11_0000..=0x11_FFFE => Self::read_be(&self.shared_ram, (a - 0x11_0000) as usize),
                0x30_0000..=0x30_1FFE => {
                    self.rod.as_ref().map_or(0, |r| r.word_r(((a - 0x30_0000) >> 1) as usize))
                }
                0x50_0000..=0x50_3FFE => Self::read_be(&self.net_ram, (a - 0x50_0000) as usize),
                _ => 0xFFFF,
            },
            ZVariant::Racingb => match a {
                0x40_0000..=0x40_3FFE => Self::read_be(&self.sub_ram, (a - 0x40_0000) as usize),
                0x41_0000..=0x41_FFFE => Self::read_be(&self.shared_ram, (a - 0x41_0000) as usize),
                0xA0_0000..=0xA0_1FFE => {
                    self.rod.as_ref().map_or(0, |r| r.word_r(((a - 0xA0_0000) >> 1) as usize))
                }
                0xD0_0000..=0xD0_3FFE => Self::read_be(&self.net_ram, (a - 0xD0_0000) as usize),
                _ => 0xFFFF,
            },
        }
    }

    fn write_cpub_word(&mut self, addr: u32, data: u16, mask: u16, at: u64) {
        let a = addr & 0x00FF_FFFE;
        match self.spec.variant {
            ZVariant::Contcirc => match a {
                0x08_0000..=0x08_3FFE => {
                    Self::write_be(&mut self.sub_ram, (a - 0x08_0000) as usize, data, mask);
                }
                0x08_4000..=0x08_7FFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x08_4000) as usize, data, mask);
                }
                0x10_0000..=0x10_0002 if (mask & 0x00FF) != 0 => {
                    self.ioc.write_tc0040(((a - 0x10_0000) >> 1) as usize, data as u8);
                }
                0x20_0000..=0x20_0002 => self.write_syt(a - 0x20_0000, data, mask),
                _ => {}
            },
            ZVariant::Enforce => match a {
                0x10_0000..=0x10_3FFE => {
                    Self::write_be(&mut self.sub_ram, (a - 0x10_0000) as usize, data, mask);
                }
                0x10_4000..=0x10_7FFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x10_4000) as usize, data, mask);
                }
                0x20_0000..=0x20_0002 => self.write_syt(a - 0x20_0000, data, mask),
                0x30_0000..=0x30_0002 if (mask & 0x00FF) != 0 => {
                    self.ioc.write_tc0040(((a - 0x30_0000) >> 1) as usize, data as u8);
                }
                _ => {}
            },
            ZVariant::Chasehq => match a {
                0x10_0000..=0x10_3FFE => {
                    Self::write_be(&mut self.sub_ram, (a - 0x10_0000) as usize, data, mask);
                }
                0x10_8000..=0x10_BFFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x10_8000) as usize, data, mask);
                }
                0x80_0000..=0x80_1FFE => {
                    if let Some(ref mut r) = self.rod {
                        r.word_w(((a - 0x80_0000) >> 1) as usize, data, mask);
                    }
                }
                _ => {}
            },
            ZVariant::Bshark => match a {
                0x10_8000..=0x10_BFFE => {
                    Self::write_be(&mut self.sub_ram, (a - 0x10_8000) as usize, data, mask);
                }
                0x11_0000..=0x11_3FFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x11_0000) as usize, data, mask);
                }
                0x40_0000..=0x40_0006 if (mask & 0x00FF) != 0 => {
                    self.pancontrol_w(((a - 0x40_0000) >> 1) as usize, data as u8, at);
                }
                0x60_0000..=0x60_0006 if (mask & 0x00FF) != 0 => {
                    self.ym_write_port(((a - 0x60_0000) >> 1) as u8, data as u8, at);
                }
                0x80_0000..=0x80_1FFE => {
                    if let Some(ref mut r) = self.rod {
                        r.word_w(((a - 0x80_0000) >> 1) as usize, data, mask);
                    }
                }
                _ => {}
            },
            ZVariant::Sci => match a {
                0x20_0000..=0x20_3FFE => {
                    Self::write_be(&mut self.sub_ram, (a - 0x20_0000) as usize, data, mask);
                }
                0x20_8000..=0x20_BFFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x20_8000) as usize, data, mask);
                }
                0xA0_0000..=0xA0_1FFE => {
                    if let Some(ref mut r) = self.rod {
                        r.word_w(((a - 0xA0_0000) >> 1) as usize, data, mask);
                    }
                }
                _ => {}
            },
            ZVariant::Nightstr => match a {
                0x10_0000..=0x10_3FFE => {
                    Self::write_be(&mut self.sub_ram, (a - 0x10_0000) as usize, data, mask);
                }
                0x10_4000..=0x10_7FFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x10_4000) as usize, data, mask);
                }
                0x80_0000..=0x80_1FFE => {
                    if let Some(ref mut r) = self.rod {
                        r.word_w(((a - 0x80_0000) >> 1) as usize, data, mask);
                    }
                }
                _ => {}
            },
            ZVariant::Aquajack => match a {
                0x10_0000..=0x10_3FFE => {
                    Self::write_be(&mut self.sub_ram, (a - 0x10_0000) as usize, data, mask);
                }
                0x10_4000..=0x10_7FFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x10_4000) as usize, data, mask);
                }
                0x20_0000..=0x20_000E if (mask & 0x00FF) != 0 => {
                    self.ioc.write(((a - 0x20_0000) >> 1) as usize, data as u8);
                }
                0x30_0000..=0x30_0002 => self.write_syt(a - 0x30_0000, data, mask),
                _ => {}
            },
            ZVariant::Spacegun => match a {
                0x20_C000..=0x20_FFFE => {
                    Self::write_be(&mut self.sub_ram, (a - 0x20_C000) as usize, data, mask);
                }
                0x21_0000..=0x21_FFFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x21_0000) as usize, data, mask);
                }
                0x80_0000..=0x80_000E if (mask & 0x00FF) != 0 => {
                    let off = ((a - 0x80_0000) >> 1) as usize;
                    let b = data as u8;
                    self.ioc.write(off, b);
                    if off == 3 {
                        let cs = (b & 0x10) != 0;
                        let clk = (b & 0x20) != 0;
                        let di = (b & 0x40) != 0;
                        self.eeprom.wire(cs, clk, di);
                    }
                }
                0xC0_0000..=0xC0_0006 if (mask & 0x00FF) != 0 => {
                    self.ym_write_port(((a - 0xC0_0000) >> 1) as u8, data as u8, at);
                }
                0xC2_0000..=0xC2_0006 if (mask & 0x00FF) != 0 => {
                    self.pancontrol_w(((a - 0xC2_0000) >> 1) as usize, data as u8, at);
                }
                0xF0_0000..=0xF0_000E if (mask & 0x00FF) != 0 => {
                    self.adc_channel = ((a - 0xF0_0000) >> 1) as u8 & 7;
                    self.adc_latch = self.sample_adc(self.adc_channel);
                    self.adc_irq_b = true;
                }
                _ => {}
            },
            ZVariant::Dblaxle => match a {
                0x10_0000..=0x10_3FFE => {
                    Self::write_be(&mut self.sub_ram, (a - 0x10_0000) as usize, data, mask);
                }
                0x11_0000..=0x11_FFFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x11_0000) as usize, data, mask);
                }
                0x30_0000..=0x30_1FFE => {
                    if let Some(ref mut r) = self.rod {
                        r.word_w(((a - 0x30_0000) >> 1) as usize, data, mask);
                    }
                }
                0x50_0000..=0x50_3FFE => {
                    Self::write_be(&mut self.net_ram, (a - 0x50_0000) as usize, data, mask);
                }
                _ => {}
            },
            ZVariant::Racingb => match a {
                0x40_0000..=0x40_3FFE => {
                    Self::write_be(&mut self.sub_ram, (a - 0x40_0000) as usize, data, mask);
                }
                0x41_0000..=0x41_FFFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x41_0000) as usize, data, mask);
                }
                0xA0_0000..=0xA0_1FFE => {
                    if let Some(ref mut r) = self.rod {
                        r.word_w(((a - 0xA0_0000) >> 1) as usize, data, mask);
                    }
                }
                0xD0_0000..=0xD0_3FFE => {
                    Self::write_be(&mut self.net_ram, (a - 0xD0_0000) as usize, data, mask);
                }
                _ => {}
            },
        }
    }

    fn catch_up_audio(&mut self, clock_at: u64) {
        if clock_at <= self.last_audio_cycle {
            return;
        }
        let dz = clock_at - self.last_audio_cycle;
        self.last_audio_cycle = clock_at;
        let denom = self.audio_clock_hz * 144;
        let total = u128::from(self.synth_cycle_rem) + u128::from(dz) * 8_000_000u128;
        let samples = (total / u128::from(denom)) as u32;
        self.synth_cycle_rem = (total % u128::from(denom)) as u64;
        if samples == 0 {
            return;
        }
        if !self.render_audio {
            self.ym2610.step_timers_only(samples);
            return;
        }
        let b_rom = if self.adpcm_b.is_empty() { &self.adpcm_a } else { &self.adpcm_b };
        // Taito Z 4-VCA pan matrix:
        // pan[0] = 2610.1.r (L -> R), pan[1] = 2610.1.l (L -> L),
        // pan[2] = 2610.2.r (R -> R), pan[3] = 2610.2.l (R -> L).
        // On the boards with a front and a rear speaker those are the left and the right, and the
        // subwoofer, which plays the SSG, goes to both.
        let g = |i: usize| i32::from(self.pan[i]) * self.spec.pan_gain * 256 / 255;
        let subwoofer = matches!(
            self.spec.variant,
            ZVariant::Contcirc | ZVariant::Chasehq | ZVariant::Nightstr
        );
        let ssg = if subwoofer { 0.60 } else { 0.75 };
        let gains =
            OpnbGains { left: [g(1), g(3)], right: [g(0), g(2)], ssg: [route(ssg, YM2610_SSG); 2] };
        for _ in 0..samples {
            let parts = self.ym2610.step_sample_parts(&self.adpcm_a, b_rom, true, 36);
            let (l, r) = gains.mix(&parts);
            self.stereo_buf.extend([l, r]);
        }
    }

    fn read_z80_rom(&self, addr: u16) -> u8 {
        if self.z80_rom.is_empty() {
            return 0xFF;
        }
        let idx = if addr < 0x4000 {
            usize::from(addr)
        } else {
            let bank_count = (self.z80_rom.len() / 0x4000).max(1);
            let b = usize::from(self.z80_bank) % bank_count;
            b * 0x4000 + usize::from(addr & 0x3FFF)
        };
        self.z80_rom.get(idx % self.z80_rom.len()).copied().unwrap_or(0xFF)
    }

    #[allow(clippy::too_many_arguments)]
    fn blit_zoom_tile(
        gfx: &[u8],
        tile_count: usize,
        tile_h: usize,
        dest: &mut [u16],
        pri_buf: &mut [u8],
        vis_y: i32,
        code: usize,
        color: u16,
        flipx: bool,
        flipy: bool,
        curx: i32,
        cury: i32,
        zx: i32,
        zy: i32,
        pmask: u8,
    ) {
        if zx <= 0 || zy <= 0 || code == 0xFFFF || tile_count == 0 {
            return;
        }
        let c = code % tile_count;
        let base = c * 16 * tile_h;
        let step_x = (16 << 16) / zx;
        let step_y = ((tile_h as i32) << 16) / zy;
        let mut sy_fp = if flipy { (zy - 1) * step_y } else { 0 };
        let dy_fp = if flipy { -step_y } else { step_y };

        for py in 0..zy {
            let sy = cury + py - vis_y;
            if sy >= 0 && (sy as usize) < dest.len() / SCREEN_WIDTH {
                let src_y = ((sy_fp >> 16) as usize).min(tile_h - 1);
                let dst_row = (sy as usize) * SCREEN_WIDTH;
                let mut sx_fp = if flipx { (zx - 1) * step_x } else { 0 };
                let dx_fp = if flipx { -step_x } else { step_x };
                for px in 0..zx {
                    let sx = curx + px;
                    if (0..SCREEN_WIDTH as i32).contains(&sx) {
                        let src_x = ((sx_fp >> 16) as usize).min(15);
                        let pen = gfx[base + src_y * 16 + src_x];
                        if pen != 0 {
                            let idx = dst_row + (sx as usize);
                            if (pri_buf[idx] & pmask) == 0 && (pri_buf[idx] & 0x80) == 0 {
                                dest[idx] = ((color << 4) | u16::from(pen)) & 0x0FFF;
                                pri_buf[idx] |= 0x80;
                            }
                        }
                    }
                    sx_fp += dx_fp;
                }
            }
            sy_fp += dy_fp;
        }
    }

    fn draw_sprites(&self, dest: &mut [u16], pri_buf: &mut [u8]) {
        if self.spritemap.is_empty() {
            return;
        }
        let vis_y = self.spec.vis_y;
        let primasks = [0x04u8, 0x06u8];

        match self.spec.variant {
            ZVariant::Contcirc | ZVariant::Enforce => {
                for offs in (0..0x380).step_by(4) {
                    let d0 = self.spriteram[offs];
                    let zoomy = i32::from((d0 & 0xFE00) >> 9) + 1;
                    let mut y = i32::from(d0 & 0x01FF) + 5 + (128 - zoomy);
                    let tilenum = usize::from(self.spriteram[offs + 1] & 0x07FF);
                    if tilenum == 0 {
                        continue;
                    }
                    let d2 = self.spriteram[offs + 2];
                    let pri = usize::from((d2 >> 15) & 1);
                    let flipx = (d2 & 0x4000) != 0;
                    let flipy = (d2 & 0x2000) != 0;
                    let mut x = i32::from(d2 & 0x01FF);
                    let d3 = self.spriteram[offs + 3];
                    let color = (d3 >> 8) & 0xFF;
                    let zoomx = i32::from(d3 & 0x007F) + 1;
                    if x > 0x140 {
                        x -= 0x200;
                    }
                    if y > 0x140 {
                        y -= 0x200;
                    }
                    let map_off = tilenum << 7;
                    for chunk in 0..128usize {
                        let k = (chunk & 7) as i32;
                        let j = (chunk >> 3) as i32;
                        let px = if flipx { 7 - k } else { k } as usize;
                        let py = if flipy { 15 - j } else { j } as usize;
                        let code =
                            self.spritemap.get(map_off + px + (py << 3)).copied().unwrap_or(0xFFFF);
                        let curx = x + (k * zoomx) / 8;
                        let cury = y + (j * zoomy) / 16;
                        let zx = x + ((k + 1) * zoomx) / 8 - curx;
                        let zy = y + ((j + 1) * zoomy) / 16 - cury;
                        Self::blit_zoom_tile(
                            &self.gfx_spr0,
                            self.spr0_count,
                            8,
                            dest,
                            pri_buf,
                            vis_y,
                            usize::from(code),
                            color,
                            flipx,
                            flipy,
                            curx,
                            cury,
                            zx,
                            zy,
                            primasks[pri],
                        );
                    }
                }
            }
            ZVariant::Chasehq | ZVariant::Nightstr => {
                for offs in (0..0x400).step_by(4).rev() {
                    let d0 = self.spriteram[offs];
                    let zoomy = i32::from((d0 & 0xFE00) >> 9) + 1;
                    let mut y = i32::from(d0 & 0x01FF) + 7 + (128 - zoomy);
                    let d1 = self.spriteram[offs + 1];
                    let pri = usize::from((d1 >> 15) & 1);
                    let color = (d1 & 0x7F80) >> 7;
                    let zoomx_raw = d1 & 0x007F;
                    let zoomx = i32::from(zoomx_raw) + 1;
                    let d2 = self.spriteram[offs + 2];
                    let flipy = (d2 & 0x8000) != 0;
                    let flipx = (d2 & 0x4000) != 0;
                    let mut x = i32::from(d2 & 0x01FF);
                    let tilenum = usize::from(self.spriteram[offs + 3] & 0x07FF);
                    if tilenum == 0 {
                        continue;
                    }
                    if x > 0x140 {
                        x -= 0x200;
                    }
                    if y > 0x140 {
                        y -= 0x200;
                    }
                    let (cols, rows, map_off, gfx, count) = if (zoomx_raw & 0x40) != 0 {
                        (8i32, 8i32, tilenum << 6, &self.gfx_spr0, self.spr0_count)
                    } else if (zoomx_raw & 0x20) != 0 {
                        (4i32, 8i32, (tilenum << 5) + 0x20000, &self.gfx_spr1, self.spr1_count)
                    } else {
                        (2i32, 8i32, (tilenum << 4) + 0x30000, &self.gfx_spr1, self.spr1_count)
                    };
                    let row_shift = match cols {
                        8 => 3,
                        4 => 2,
                        _ => 1,
                    };
                    for j in 0..rows {
                        for k in 0..cols {
                            let px = if flipx { cols - 1 - k } else { k } as usize;
                            let py = if flipy { rows - 1 - j } else { j } as usize;
                            let code = self
                                .spritemap
                                .get(map_off + px + (py << row_shift))
                                .copied()
                                .unwrap_or(0xFFFF);
                            let curx = x + (k * zoomx) / cols;
                            let cury = y + (j * zoomy) / rows;
                            let zx = x + ((k + 1) * zoomx) / cols - curx;
                            let zy = y + ((j + 1) * zoomy) / rows - cury;
                            Self::blit_zoom_tile(
                                gfx,
                                count,
                                16,
                                dest,
                                pri_buf,
                                vis_y,
                                usize::from(code),
                                color,
                                flipx,
                                flipy,
                                curx,
                                cury,
                                zx,
                                zy,
                                primasks[pri],
                            );
                        }
                    }
                }
            }
            ZVariant::Bshark | ZVariant::Sci | ZVariant::Dblaxle | ZVariant::Racingb => {
                let (start, end, y_offs) = match self.spec.variant {
                    ZVariant::Sci | ZVariant::Racingb => {
                        let s = 0x800 - usize::from(self.sci_spriteframe & 1) * 0x800;
                        let yo = if self.spec.variant == ZVariant::Sci { 6 } else { 7 };
                        (s, s + 0x800, yo)
                    }
                    ZVariant::Dblaxle => (0, 0x2000, 7),
                    _ => (0, 0x0800, 8),
                };
                for offs in (start..end).step_by(4).rev() {
                    let d0 = self.spriteram[offs];
                    let zoomy = i32::from((d0 & 0x7E00) >> 9) + 1;
                    let mut y = i32::from(d0 & 0x01FF) + y_offs + (64 - zoomy);
                    let d1 = self.spriteram[offs + 1];
                    let pri = usize::from((d1 >> 15) & 1);
                    let color = (d1 & 0x7F80) >> 7;
                    let zoomx = i32::from(d1 & 0x003F) + 1;
                    let d2 = self.spriteram[offs + 2];
                    let flipy = (d2 & 0x8000) != 0;
                    let flipx = (d2 & 0x4000) != 0;
                    let mut x = i32::from(d2 & 0x01FF);
                    let tilenum = usize::from(self.spriteram[offs + 3] & 0x1FFF);
                    if tilenum == 0 {
                        continue;
                    }
                    if x > 0x140 {
                        x -= 0x200;
                    }
                    if y > 0x140 {
                        y -= 0x200;
                    }
                    let map_off = tilenum << 5;
                    for j in 0..8i32 {
                        for k in 0..4i32 {
                            let px = if flipx { 3 - k } else { k } as usize;
                            let py = if flipy { 7 - j } else { j } as usize;
                            let code = self
                                .spritemap
                                .get(map_off + px + (py << 2))
                                .copied()
                                .unwrap_or(0xFFFF);
                            let curx = x + (k * zoomx) / 4;
                            let cury = y + (j * zoomy) / 8;
                            let zx = x + ((k + 1) * zoomx) / 4 - curx;
                            let zy = y + ((j + 1) * zoomy) / 8 - cury;
                            Self::blit_zoom_tile(
                                &self.gfx_spr0,
                                self.spr0_count,
                                8,
                                dest,
                                pri_buf,
                                vis_y,
                                usize::from(code),
                                color,
                                flipx,
                                flipy,
                                curx,
                                cury,
                                zx,
                                zy,
                                primasks[pri],
                            );
                        }
                    }
                }
            }
            ZVariant::Aquajack | ZVariant::Spacegun => {
                let (end, y_offs, zoomx_mask) = if self.spec.variant == ZVariant::Spacegun {
                    (0x0300, 4, 0x007F)
                } else {
                    (0x0200, 3, 0x003F)
                };
                for offs in (0..end).step_by(4) {
                    let d0 = self.spriteram[offs];
                    let zoomy = i32::from((d0 & 0xFE00) >> 9) + 1;
                    let mut y = i32::from(d0 & 0x01FF) + y_offs;
                    let d1 = self.spriteram[offs + 1];
                    let pri = usize::from((d1 >> 15) & 1);
                    let flipx = (d1 & 0x4000) != 0;
                    let mut x = i32::from(d1 & 0x01FF);
                    let d2 = self.spriteram[offs + 2];
                    let color = (d2 >> 8) & 0xFF;
                    let zoomx = i32::from(d2 & zoomx_mask) + 1;
                    let d3 = self.spriteram[offs + 3];
                    let flipy = (d3 & 0x8000) != 0;
                    let tilenum = usize::from(d3 & 0x1FFF);
                    if tilenum == 0 {
                        continue;
                    }
                    if x > 0x140 {
                        x -= 0x200;
                    }
                    if y > 0x140 {
                        y -= 0x200;
                    }
                    let map_off = tilenum << 5;
                    for j in 0..8i32 {
                        for k in 0..4i32 {
                            let px = if flipx { 3 - k } else { k } as usize;
                            let py = if flipy { 7 - j } else { j } as usize;
                            let code = self
                                .spritemap
                                .get(map_off + px + (py << 2))
                                .copied()
                                .unwrap_or(0xFFFF);
                            let curx = x + (k * zoomx) / 4;
                            let cury = y + (j * zoomy) / 8;
                            let zx = x + ((k + 1) * zoomx) / 4 - curx;
                            let zy = y + ((j + 1) * zoomy) / 8 - cury;
                            Self::blit_zoom_tile(
                                &self.gfx_spr0,
                                self.spr0_count,
                                8,
                                dest,
                                pri_buf,
                                vis_y,
                                usize::from(code),
                                color,
                                flipx,
                                flipy,
                                curx,
                                cury,
                                zx,
                                zy,
                                primasks[pri],
                            );
                        }
                    }
                }
            }
        }
    }
}

struct TaitoZCpuABus<'a>(&'a mut TaitoZState);

impl M68kBus for TaitoZCpuABus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.0.read_cpua_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_cpua_word(addr)
    }
    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.0.write_cpua_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.0.write_cpua_word(addr & !1, u16::from(val), 0x00FF);
        }
    }
    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_cpua_word(addr, val, 0xFFFF);
    }
    fn ipl(&mut self, _at: u64) -> u8 {
        let mut lvl = if self.0.irq_a_vbl { self.0.spec.vblank_irq_a } else { 0 };
        if self.0.irq_a_int6 || self.0.adc_irq_a {
            lvl = lvl.max(6);
        }
        lvl
    }
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.irq_a_vbl || self.0.irq_a_int6 || self.0.adc_irq_a { at } else { u64::MAX }
    }
    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 6 && self.0.adc_irq_a {
            self.0.adc_irq_a = false;
        } else if level == 6 && self.0.irq_a_int6 {
            self.0.irq_a_int6 = false;
        } else if level == self.0.spec.vblank_irq_a {
            self.0.irq_a_vbl = false;
        }
        None
    }
}

struct TaitoZCpuBBus<'a>(&'a mut TaitoZState);

impl M68kBus for TaitoZCpuBBus<'_> {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let w = self.0.read_cpub_word(addr & !1, at);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }
    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        self.0.read_cpub_word(addr, at)
    }
    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        if (addr & 1) == 0 {
            self.0.write_cpub_word(addr & !1, u16::from(val) << 8, 0xFF00, at);
        } else {
            self.0.write_cpub_word(addr & !1, u16::from(val), 0x00FF, at);
        }
    }
    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        self.0.write_cpub_word(addr, val, 0xFFFF, at);
    }
    fn ipl(&mut self, _at: u64) -> u8 {
        let mut lvl = if self.0.irq_b_vbl { self.0.spec.vblank_irq_b } else { 0 };
        if self.0.adc_irq_b {
            lvl = lvl.max(5);
        }
        lvl
    }
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.irq_b_vbl || self.0.adc_irq_b { at } else { u64::MAX }
    }
    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 5 && self.0.adc_irq_b {
            self.0.adc_irq_b = false;
        } else if level == self.0.spec.vblank_irq_b {
            self.0.irq_b_vbl = false;
        }
        None
    }
}

struct TaitoZZ80Bus<'a>(&'a mut TaitoZState);

impl Z80Bus for TaitoZZ80Bus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        if address < 0x8000 {
            return self.0.read_z80_rom(address);
        }
        match address {
            0xC000..=0xDFFF => self.0.z80_ram[usize::from(address - 0xC000)],
            0xE000..=0xE003 => self.0.ym_read_port((address & 3) as u8, at),
            0xE201 => {
                let v = self.0.syt.slave_comm_r();
                if !self.0.syt.nmi_asserted() {
                    self.0.syt_prev_nmi = false;
                }
                v
            }
            0xEA00 => 0x00,
            _ => 0xFF,
        }
    }
    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0xC000..=0xDFFF => self.0.z80_ram[usize::from(address - 0xC000)] = value,
            0xE000..=0xE003 => self.0.ym_write_port((address & 3) as u8, value, at),
            0xE200 => self.0.syt.slave_port_w(value),
            0xE201 => self.0.syt.slave_comm_w(value),
            0xE400..=0xE403 => self.0.pancontrol_w((address & 3) as usize, value, at),
            0xF200 => self.0.z80_bank = value & 0x0F,
            _ => {}
        }
    }
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }
    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }
    fn int(&mut self, at: u64) -> bool {
        self.0.catch_up_audio(at);
        self.0.ym2610.irq()
    }
    fn nmi(&mut self, _at: u64) -> bool {
        let cur = self.0.syt.nmi_asserted();
        let edge = cur && !self.0.syt_prev_nmi;
        self.0.syt_prev_nmi = cur;
        edge
    }
    fn next_nmi(&mut self, at: u64) -> u64 {
        let cur = self.0.syt.nmi_asserted();
        if !cur {
            self.0.syt_prev_nmi = false;
            u64::MAX
        } else if !self.0.syt_prev_nmi {
            at
        } else {
            u64::MAX
        }
    }
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.ym2610.irq() { at } else { (at / 64 + 1) * 64 }
    }
}

/// Complete Taito Z-System dual-68000 arcade board driver.
pub struct TaitoZBoard {
    desc: &'static RomSetDesc,
    state: TaitoZState,
    cpua: M68kCpu,
    cpub: M68kCpu,
    z80: Z80Cpu,
    indexed: Vec<u16>,
    pri_buf: Vec<u8>,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_sample_rem: u64,
    cpu_speed_percent: u32,
    /// Visible lines, `screen_height`.
    height: usize,
}

impl TaitoZBoard {
    /// Creates a new Taito Z-System board instance from `rom_set` and `config`.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let state = TaitoZState::new(rom_set, config)?;
        let height = screen_height(state.spec.vis_y);
        let mut board = Self {
            desc: rom_set.desc,
            state,
            cpua: M68kCpu::new(),
            cpub: M68kCpu::new(),
            z80: crate::z80::power_on(),
            indexed: vec![0u16; SCREEN_WIDTH * height],
            pri_buf: vec![0u8; SCREEN_WIDTH * height],
            fb: Framebuffer::new(SCREEN_WIDTH as u32, height as u32),
            height,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_sample_rem: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
        };
        board.reset();
        Ok(board)
    }

    fn render_video(&mut self) {
        let h = self.height;
        self.indexed.fill(0);
        self.pri_buf.fill(0);
        let vis_y = self.state.spec.vis_y;

        if let Some(ref scn) = self.state.scn {
            let l0 = scn.bottom_layer();
            let l1 = l0 ^ 1;
            scn.draw_layer(
                &mut self.indexed,
                &mut self.pri_buf,
                SCREEN_WIDTH,
                h,
                0,
                vis_y,
                l0,
                true,
                0,
                0,
            );
            scn.draw_layer(
                &mut self.indexed,
                &mut self.pri_buf,
                SCREEN_WIDTH,
                h,
                0,
                vis_y,
                l1,
                false,
                1,
                0xFF,
            );
            if let Some(ref rod) = self.state.rod {
                // `tc0150rod->draw` arguments of each `screen_update` in `taito_z_v.cpp`.
                let (y_offs, pal_offs, kind, trans) = match self.state.spec.variant {
                    ZVariant::Contcirc | ZVariant::Enforce => {
                        (-3, i32::from(self.state.road_palbank) << 6, 1, false)
                    }
                    ZVariant::Aquajack => (-1, 0, 2, true),
                    ZVariant::Bshark => (-1, 0xC0, 0, true),
                    _ => (-1, 0xC0, 0, false),
                };
                rod.draw(
                    &mut self.indexed,
                    &mut self.pri_buf,
                    SCREEN_WIDTH,
                    h,
                    vis_y,
                    y_offs,
                    pal_offs,
                    kind,
                    trans,
                    (1, 2),
                );
            }
            scn.draw_layer(
                &mut self.indexed,
                &mut self.pri_buf,
                SCREEN_WIDTH,
                h,
                0,
                vis_y,
                2,
                false,
                4,
                0xFF,
            );
            self.state.draw_sprites(&mut self.indexed, &mut self.pri_buf);
        } else if let Some(ref scp) = self.state.scp {
            let order = scp.layer_order();
            scp.draw_layer(
                &mut self.indexed,
                &mut self.pri_buf,
                SCREEN_WIDTH,
                h,
                0,
                vis_y,
                order[0],
                true,
                0,
                0,
            );
            scp.draw_layer(
                &mut self.indexed,
                &mut self.pri_buf,
                SCREEN_WIDTH,
                h,
                0,
                vis_y,
                order[1],
                false,
                0,
                0xFF,
            );
            if self.state.spec.variant == ZVariant::Racingb {
                scp.draw_layer(
                    &mut self.indexed,
                    &mut self.pri_buf,
                    SCREEN_WIDTH,
                    h,
                    0,
                    vis_y,
                    order[2],
                    false,
                    2,
                    0xFF,
                );
                scp.draw_layer(
                    &mut self.indexed,
                    &mut self.pri_buf,
                    SCREEN_WIDTH,
                    h,
                    0,
                    vis_y,
                    order[3],
                    false,
                    2,
                    0xFF,
                );
                if let Some(ref rod) = self.state.rod {
                    rod.draw(
                        &mut self.indexed,
                        &mut self.pri_buf,
                        SCREEN_WIDTH,
                        h,
                        vis_y,
                        -1,
                        0xC0,
                        0,
                        false,
                        (1, 2),
                    );
                }
                self.state.draw_sprites(&mut self.indexed, &mut self.pri_buf);
            } else {
                scp.draw_layer(
                    &mut self.indexed,
                    &mut self.pri_buf,
                    SCREEN_WIDTH,
                    h,
                    0,
                    vis_y,
                    order[2],
                    false,
                    1,
                    0xFF,
                );
                if let Some(ref rod) = self.state.rod {
                    rod.draw(
                        &mut self.indexed,
                        &mut self.pri_buf,
                        SCREEN_WIDTH,
                        h,
                        vis_y,
                        -1,
                        0xC0,
                        0,
                        false,
                        (1, 2),
                    );
                }
                self.state.draw_sprites(&mut self.indexed, &mut self.pri_buf);
                scp.draw_layer(
                    &mut self.indexed,
                    &mut self.pri_buf,
                    SCREEN_WIDTH,
                    h,
                    0,
                    vis_y,
                    order[3],
                    false,
                    4,
                    0xFF,
                );
            }
            scp.draw_layer(
                &mut self.indexed,
                &mut self.pri_buf,
                SCREEN_WIDTH,
                h,
                0,
                vis_y,
                4,
                false,
                4,
                0xFF,
            );
        }

        blit_indexed_to_fb(&self.indexed, &self.state.palette, &mut self.fb);
        if self.state.spec.variant == ZVariant::Spacegun {
            // The cabinet shows the monitor in a mirror (`ORIENTATION_FLIP_X` in MAME `taito_z.cpp`).
            for row in self.fb.rgba_mut().as_chunks_mut::<{ SCREEN_WIDTH * 4 }>().0 {
                row.as_chunks_mut::<4>().0.reverse();
            }
        }
    }
}

impl ArcadeDriver for TaitoZBoard {
    /// Enforce and Aqua Jack have a joystick.
    fn left_stick_is_pad(&self) -> bool {
        matches!(self.state.spec.variant, ZVariant::Enforce | ZVariant::Aquajack)
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        let hints = |extras: &[&'static str]| crate::drive::hints(Shifter::LowHigh, true, extras);
        match self.state.spec.variant {
            ZVariant::Contcirc => hints(&[]),
            ZVariant::Chasehq => hints(&["turbo"]),
            ZVariant::Sci => hints(&["gun", "turbo"]),
            ZVariant::Dblaxle => hints(&["nitro", "reverse"]),
            ZVariant::Racingb => hints(&["pit in"]),
            _ => Vec::new(),
        }
    }

    fn light_guns(&self) -> usize {
        if self.state.spec.variant == ZVariant::Spacegun { 2 } else { 0 }
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let vdp = if self.state.spec.uses_tc0480scp { "TC0480SCP" } else { "TC0100SCN" };
        let snd = if self.state.spec.has_z80 { "Z80 + YM2610" } else { "Direct YM2610" };
        format!(
            "Taito Z-System (Dual 68000 {} MHz + {vdp} + TC0150ROD + {snd})",
            self.state.spec.m68k_clock_hz / 1_000_000
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.gear.step(Drive::read(input, 0));
        self.state.render_audio = render_audio;
        self.state.stereo_buf.clear();

        let m68k_per_frame =
            (self.state.spec.m68k_clock_hz * u64::from(self.cpu_speed_percent)) / (60 * 100);
        let z80_per_frame = 4_000_000u64 / 60;
        let has_z80 = self.state.spec.has_z80 && !self.state.z80_rom.is_empty();
        let has_sub = !self.state.sub_rom.is_empty();

        let a_start = self.cpua.cycles();
        let mut b_acc = 0u64;
        let mut z_acc = 0u64;
        let sub_slices = self.state.spec.sub_slices.max(1);
        let total_slices = u64::from(SCANLINES_PER_FRAME) * u64::from(sub_slices);

        for line in 0..SCANLINES_PER_FRAME {
            if line == VBLANK_LINE {
                if render_video {
                    self.render_video();
                }
                self.state.irq_a_vbl = true;
                self.state.irq_b_vbl = true;
                if self.state.spec.sci_alt_irq6 {
                    self.state.sci_int6_toggle = !self.state.sci_int6_toggle;
                }
                self.cpua.invalidate_irq_cache();
                self.cpub.invalidate_irq_cache();
            } else if line == 190 && self.state.spec.sci_alt_irq6 && self.state.sci_int6_toggle {
                self.state.irq_a_int6 = true;
                self.cpua.invalidate_irq_cache();
            }

            for sub in 0..sub_slices {
                let slice_idx = u64::from(line) * u64::from(sub_slices) + u64::from(sub) + 1;
                let a_target = a_start + (m68k_per_frame * slice_idx) / total_slices;
                if self.cpua.cycles() < a_target {
                    let mut bus = TaitoZCpuABus(&mut self.state);
                    crate::trace::run_m68k(&mut self.cpua, &mut bus, a_target, |_| true);
                }

                let b_next = (m68k_per_frame * slice_idx) / total_slices;
                let b_delta = b_next - b_acc;
                b_acc = b_next;
                if self.state.sub_reset_requested && !self.state.sub_in_reset && has_sub {
                    self.state.sub_reset_requested = false;
                    let mut bus = TaitoZCpuBBus(&mut self.state);
                    self.cpub.reset(&mut bus);
                    self.cpub.set_cycles(0);
                    if !self.state.spec.has_z80 {
                        self.state.last_audio_cycle = 0;
                        self.state.synth_cycle_rem = 0;
                        self.state.ym_busy_until = 0;
                    }
                }

                if has_sub && !self.state.sub_in_reset {
                    let b_target = self.cpub.cycles() + b_delta;
                    let mut bus = TaitoZCpuBBus(&mut self.state);
                    crate::trace::run_m68k_as("sub", &mut self.cpub, &mut bus, b_target, |_| true);
                }

                if self.state.z80_reset_requested {
                    self.state.z80_reset_requested = false;
                    self.z80.reset();
                    self.state.z80_bank = 0;
                    self.state.last_audio_cycle = 0;
                    self.state.synth_cycle_rem = 0;
                    self.state.ym_busy_until = 0;
                    self.state.syt_prev_nmi = false;
                }

                let z_next = (z80_per_frame * slice_idx) / total_slices;
                let z_delta = z_next - z_acc;
                z_acc = z_next;
                if has_z80 && !self.state.z80_in_reset && !self.state.syt.sound_reset {
                    let z_target = self.z80.cycles() + z_delta;
                    let mut zbus = TaitoZZ80Bus(&mut self.state);
                    crate::trace::run_z80_as("audiocpu", &mut self.z80, &mut zbus, z_target);
                }
            }
        }

        let end_audio = if has_z80 && !self.state.z80_in_reset && !self.state.syt.sound_reset {
            self.z80.cycles()
        } else if !self.state.spec.has_z80 && !self.state.sub_in_reset {
            self.cpub.cycles()
        } else {
            self.state.last_audio_cycle + self.state.audio_clock_hz / 60
        };
        self.state.catch_up_audio(end_audio);

        self.audio_sample_rem += u64::from(DEFAULT_SAMPLE_RATE);
        let out_frames = (self.audio_sample_rem / 60) as usize;
        self.audio_sample_rem %= 60;

        if render_audio {
            self.mixer.begin_frame(out_frames);
            self.mixer.mix_resampled_stereo(&self.state.stereo_buf, DOUBLE);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.state.reset();
        self.cpua = M68kCpu::new();
        {
            let mut bus = TaitoZCpuABus(&mut self.state);
            self.cpua.reset(&mut bus);
        }
        self.cpua.set_cycles(0);
        self.cpub = M68kCpu::new();
        if !self.state.sub_rom.is_empty() {
            let mut bus = TaitoZCpuBBus(&mut self.state);
            self.cpub.reset(&mut bus);
        }
        self.cpub.set_cycles(0);
        self.z80 = crate::z80::power_on();
        self.z80.reset();
        self.mixer.reset();
        self.audio_sample_rem = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        self.state.apply_config(config);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TAIZ", 3, |io, ver| {
            self.cpua.state(io);
            self.cpub.state(io);
            self.z80.state(io);
            io.bytes(&mut self.state.main_ram);
            io.bytes(&mut self.state.sub_ram);
            io.bytes(&mut self.state.shared_ram);
            io.bytes(&mut self.state.net_ram);
            state_u16_slice(io, &mut self.state.spriteram);
            if let Some(ref mut s) = self.state.scn {
                s.state(io);
            }
            if let Some(ref mut s) = self.state.scp {
                s.state(io);
            }
            if let Some(ref mut r) = self.state.rod {
                r.state(io);
            }
            self.state.palette.state(io);
            self.state.syt.state(io);
            self.state.ioc.state(io);
            self.state.eeprom.state(io);
            self.state.cpua_ctrl.state(io);
            self.state.sub_in_reset.state(io);
            self.state.z80_in_reset.state(io);
            self.state.road_palbank.state(io);
            self.state.sci_spriteframe.state(io);
            self.state.sci_int6_toggle.state(io);
            self.state.adc_channel.state(io);
            self.state.adc_latch.state(io);
            self.state.adc_irq_a.state(io);
            self.state.adc_irq_b.state(io);
            io.bytes(&mut self.state.z80_ram);
            self.state.z80_bank.state(io);
            self.state.ym2610.state(io);
            self.state.synth_cycle_rem.state(io);
            self.state.last_audio_cycle.state(io);
            self.state.irq_a_vbl.state(io);
            self.state.irq_a_int6.state(io);
            self.state.irq_b_vbl.state(io);
            self.state.z80_reset_requested.state(io);
            self.state.syt_prev_nmi.state(io);
            if ver >= 2 {
                self.state.gear.state(io);
            } else if io.loading() {
                self.state.gear.reset();
            }
            if ver >= 3 {
                io.bytes(&mut self.state.pan);
                self.state.ym_busy_until.state(io);
                self.state.sub_reset_requested.state(io);
            } else if io.loading() {
                self.state.pan = [0xFF; 4];
                self.state.ym_busy_until = 0;
                self.state.sub_reset_requested = false;
            }
            self.audio_sample_rem.state(io);
            self.mixer.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        if self.state.spec.has_eeprom { Some(&self.state.eeprom.data) } else { None }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if self.state.spec.has_eeprom {
            self.state.eeprom.load(data);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }
}

/// Registry constructor for [`TaitoZBoard`].
///
/// # Errors
/// Returns an error if required ROM regions cannot be loaded.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(TaitoZBoard::new(rom_set, config)?))
}

/// A three-bit pedal in the Gray code that Continental Circus reads (`taito_z.cpp`
/// gas_pedal_r): eight steps from released to pressed fully.
fn pedal_gray(level: u8) -> u8 {
    const GRAY: [u8; 8] = [0, 1, 3, 2, 6, 7, 5, 4];
    GRAY[usize::from(level >> 5)]
}
