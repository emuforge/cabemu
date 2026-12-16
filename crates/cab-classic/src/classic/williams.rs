//! Williams 1st-Generation 6809 arcade board driver (`defender`, `stargate`,
//! `joust`, `robotron`, `bubbles`, and clones).
//!
//! Hardware overview (based on Williams 1st-Gen schematics and audited MAME `mame0289`
//! `src/mame/williams/williams.cpp`, `williams_m.cpp`, `williams_v.cpp`, `williamsblitter.cpp`):
//! - Main CPU: Motorola MC6809E @ 1.000 MHz (12 MHz XTAL / 3 / 4), 260 scanlines/frame
//!   at 60.096 Hz (64 E-cycles per scanline, 16,640 E-cycles per frame).
//! - Sound Board: Motorola MC6808 @ 894.886 kHz + MC6821 PIA2 + 8-bit MC1408 DAC
//!   (see [`crate::classic::williams_sound`]).
//! - Video: 48 KiB VRAM (`$0000..=$BFFF`), 304x256 column-major 4bpp framebuffer
//!   (`$0000..=$97FF`), cropped to 292x240 visible pixels (`x0 = 12` on Defender,
//!   `x0 = 6` on standard boards; `y0 = 7`), 16-entry resistor-weighted `BBGGGRRR`
//!   palette rendered scanline-by-scanline.
//! - Blitter: Williams Special Chip 1 (SC1, VL2001) on `joust`, `robotron`, and
//!   `bubbles` (`$CA00..=$CA07`, width/height XOR 4 quirk).
//! - NVRAM: Battery-backed CMOS SRAM (256x4 on Defender, 1024x4 on Stargate/Joust/
//!   Robotron, 1024x8 on Bubbles).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m6809::{Bus as Bus6809, Cpu as Cpu6809};
use forge_state::{StateIo, Stateful};

use crate::classic::williams_sound::{Pia6821, SOUND_CLOCK_HZ, WilliamsSoundBoard};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Williams 1st-Generation hardware.
pub const DRIVER_ID: &str = "williams";

/// Visible cropped framebuffer width in pixels.
pub const SCREEN_WIDTH: usize = 292;
/// Visible cropped framebuffer height in pixels.
pub const SCREEN_HEIGHT: usize = 240;
/// Total scanlines per frame.
const TOTAL_SCANLINES: u16 = 260;
/// The first line of vertical blank (`williams.cpp` set_raw: VBSTART 247), where a frame starts.
const VBLANK_START: u16 = 247;
/// Main MC6809E clock frequency in Hz (`12_000_000 / 3 / 4`).
const MAIN_CLOCK_HZ: u64 = 1_000_000;
/// Exact 6809 E-cycles per scanline (`512 / 8 = 64`).
const CYCLES_PER_SCANLINE: u32 = 64;
/// Exact 6809 E-cycles per frame (`260 * 64 = 16_640`).
const MAIN_CYCLES_PER_FRAME: u32 = (TOTAL_SCANLINES as u32) * CYCLES_PER_SCANLINE;
/// Exact sound CPU cycles per frame (`SOUND_CLOCK_HZ * MAIN_CYCLES_PER_FRAME / MAIN_CLOCK_HZ`).
const SOUND_CYCLES_PER_FRAME: u32 =
    ((SOUND_CLOCK_HZ * MAIN_CYCLES_PER_FRAME as u64) / MAIN_CLOCK_HZ) as u32;
/// VRAM / Work RAM size (48 KiB at `$0000..=$BFFF`).
const VRAM_SIZE: usize = 0xC000;
/// Defender CMOS NVRAM size (256 bytes, 4-bit).
const DEFENDER_CMOS_SIZE: usize = 0x0100;
/// Standard Williams CMOS NVRAM size (1 KiB).
const STANDARD_CMOS_SIZE: usize = 0x0400;

/// Hardware sub-variant within the Williams 1st-Generation board family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WilliamsVariant {
    /// Defender (1980): banked `$C000..=$CFFF` view, no blitter, 256x4 CMOS, `x0 = 12`.
    Defender,
    /// Stargate (1981): `$0000..=$8FFF` ROM overlay, no blitter, 1024x4 CMOS, `x0 = 6`.
    Stargate,
    /// Joust (1982): SC1 blitter, CB2-muxed P1/P2 controls, 1024x4 CMOS, `x0 = 6`.
    Joust,
    /// Robotron: 2084 (1982): SC1 blitter, twin-stick controls, 1024x4 CMOS, `x0 = 6`.
    Robotron,
    /// Bubbles (1982): SC1 blitter, 8-way stick, full 1024x8 CMOS, `x0 = 6`.
    Bubbles,
}

impl WilliamsVariant {
    /// Detects the hardware sub-variant from the ROM set's shortname and parent.
    #[must_use]
    pub fn from_rom_set(desc: &RomSetDesc) -> Self {
        let key = desc.parent.unwrap_or(desc.shortname);
        match key {
            "stargate" => Self::Stargate,
            "joust" => Self::Joust,
            "robotron" => Self::Robotron,
            "bubbles" => Self::Bubbles,
            _ => Self::Defender,
        }
    }

    #[inline]
    const fn has_blitter(self) -> bool {
        matches!(self, Self::Joust | Self::Robotron | Self::Bubbles)
    }

    #[inline]
    const fn cmos_size(self) -> usize {
        match self {
            Self::Defender => DEFENDER_CMOS_SIZE,
            _ => STANDARD_CMOS_SIZE,
        }
    }

    #[inline]
    const fn cmos_is_8bit(self) -> bool {
        matches!(self, Self::Bubbles)
    }

    #[inline]
    const fn crop_x(self) -> usize {
        match self {
            Self::Defender => 12,
            _ => 6,
        }
    }

    #[inline]
    const fn sound_extended_ram(self) -> bool {
        !matches!(self, Self::Defender)
    }
}

/// Williams Special Chip 1 (SC1) register state (`$CA00..=$CA07`).
#[derive(Clone, Debug, Default)]
pub struct Sc1Blitter {
    control: u8,
    solid_color: u8,
    sstart: u16,
    dstart: u16,
    width: u8,
    height: u8,
}

/// Memory bus callbacks used by [`Sc1Blitter::execute`].
pub trait Sc1Bus {
    /// Reads from the main CPU address space (respecting ROM overlay).
    fn read_cpu(&mut self, addr: u16) -> u8;
    /// Reads directly from VRAM (`addr < 0xC000`), bypassing ROM overlay.
    fn read_vram(&self, addr: u16) -> u8;
    /// Writes to the main CPU address space (targets VRAM below `$C000`).
    fn write_cpu(&mut self, addr: u16, val: u8);
}

impl Sc1Blitter {
    const CTRL_SRC_STRIDE_256: u8 = 1 << 0;
    const CTRL_DST_STRIDE_256: u8 = 1 << 1;
    const CTRL_SLOW: u8 = 1 << 2;
    const CTRL_FG_ONLY: u8 = 1 << 3;
    const CTRL_SOLID: u8 = 1 << 4;
    const CTRL_SHIFT: u8 = 1 << 5;
    const CTRL_NO_ODD: u8 = 1 << 6;
    const CTRL_NO_EVEN: u8 = 1 << 7;

    /// Resets blitter registers.
    pub fn reset(&mut self) {
        self.control = 0;
        self.solid_color = 0;
        self.sstart = 0;
        self.dstart = 0;
        self.width = 0;
        self.height = 0;
    }

    /// Writes a non-trigger register (`1..=7`).
    #[inline]
    pub fn write_reg(&mut self, reg: u8, val: u8) {
        match reg & 7 {
            1 => self.solid_color = val,
            2 => self.sstart = (self.sstart & 0x00FF) | (u16::from(val) << 8),
            3 => self.sstart = (self.sstart & 0xFF00) | u16::from(val),
            4 => self.dstart = (self.dstart & 0x00FF) | (u16::from(val) << 8),
            5 => self.dstart = (self.dstart & 0xFF00) | u16::from(val),
            6 => self.width = val,
            7 => self.height = val,
            _ => {}
        }
    }

    /// Executes an SC1 blit (`size_xor = 4`) and returns the number of 6809 halt cycles.
    pub fn execute(&mut self, control: u8, bus: &mut impl Sc1Bus) -> u32 {
        self.control = control;
        let src_stride_256 = (control & Self::CTRL_SRC_STRIDE_256) != 0;
        let dst_stride_256 = (control & Self::CTRL_DST_STRIDE_256) != 0;
        let slow = (control & Self::CTRL_SLOW) != 0;
        let fg_only = (control & Self::CTRL_FG_ONLY) != 0;
        let solid = (control & Self::CTRL_SOLID) != 0;
        let shift = (control & Self::CTRL_SHIFT) != 0;
        let no_odd = (control & Self::CTRL_NO_ODD) != 0;
        let no_even = (control & Self::CTRL_NO_EVEN) != 0;

        // SC1 hardware bug: width and height are XORed with 4.
        let mut w = usize::from(self.width ^ 4);
        let mut h = usize::from(self.height ^ 4);
        if w == 0 {
            w = 1;
        }
        if h == 0 {
            h = 1;
        }

        let sxadv: u16 = if src_stride_256 { 0x0100 } else { 1 };
        let syadv: u16 = if src_stride_256 { 1 } else { w as u16 };
        let dxadv: u16 = if dst_stride_256 { 0x0100 } else { 1 };
        let dyadv: u16 = if dst_stride_256 { 1 } else { w as u16 };

        let mut accesses = 0u32;
        let mut pixdata = 0u16;
        let mut sstart = self.sstart;
        let mut dstart = self.dstart;

        for _y in 0..h {
            let mut src = sstart;
            let mut dst = dstart;

            for _x in 0..w {
                let raw = bus.read_cpu(src);
                let srcdata = if shift {
                    pixdata = (pixdata << 8) | u16::from(raw);
                    ((pixdata >> 4) & 0xFF) as u8
                } else {
                    raw
                };

                // Destination read always comes from VRAM when dst < 0xC000,
                // regardless of whether ROM banking is enabled.
                let mut curpix = if dst < 0xC000 { bus.read_vram(dst) } else { bus.read_cpu(dst) };

                let mut keepmask = 0xFFu8;

                // Even pixel (D7..D4)
                if fg_only && (srcdata & 0xF0) == 0 {
                    if no_even {
                        keepmask &= 0x0F;
                    }
                } else if !no_even {
                    keepmask &= 0x0F;
                }

                // Odd pixel (D3..D0)
                if fg_only && (srcdata & 0x0F) == 0 {
                    if no_odd {
                        keepmask &= 0xF0;
                    }
                } else if !no_odd {
                    keepmask &= 0xF0;
                }

                curpix &= keepmask;
                if solid {
                    curpix |= self.solid_color & !keepmask;
                } else {
                    curpix |= srcdata & !keepmask;
                }

                bus.write_cpu(dst, curpix);
                accesses += 2;

                src = src.wrapping_add(sxadv);
                dst = dst.wrapping_add(dxadv);
            }

            if dst_stride_256 {
                dstart = (dstart & 0xFF00) | (dstart.wrapping_add(dyadv) & 0x00FF);
            } else {
                dstart = dstart.wrapping_add(dyadv);
            }

            if src_stride_256 {
                sstart = (sstart & 0xFF00) | (sstart.wrapping_add(syadv) & 0x00FF);
            } else {
                sstart = sstart.wrapping_add(syadv);
            }
        }

        let est_4mhz = if slow { 4 + 4 * (accesses + 2) } else { 4 + 2 * (accesses + 3) };
        est_4mhz.div_ceil(4)
    }
}

impl Stateful for Sc1Blitter {
    fn state(&mut self, io: &mut StateIo) {
        self.control.state(io);
        self.solid_color.state(io);
        self.sstart.state(io);
        self.dstart.state(io);
        self.width.state(io);
        self.height.state(io);
    }
}

/// Builds the 256-entry Williams resistor-weighted `BBGGGRRR` RGBA8888 LUT.
fn build_palette_lut() -> [[u8; 4]; 256] {
    // Exact schematic resistor network from williams_v.cpp:
    // R and G: 1200, 560, 330 ohms; B: 560, 330 ohms.
    let rg_cond = [1.0 / 1200.0_f64, 1.0 / 560.0_f64, 1.0 / 330.0_f64];
    let rg_sum = rg_cond[0] + rg_cond[1] + rg_cond[2];
    let rg_w = [
        (rg_cond[0] / rg_sum) * 255.0,
        (rg_cond[1] / rg_sum) * 255.0,
        (rg_cond[2] / rg_sum) * 255.0,
    ];

    let b_cond = [1.0 / 560.0_f64, 1.0 / 330.0_f64];
    let b_sum = b_cond[0] + b_cond[1];
    let b_w = [(b_cond[0] / b_sum) * 255.0, (b_cond[1] / b_sum) * 255.0];

    let mut lut = [[0, 0, 0, 0xFF]; 256];
    for (i, slot) in lut.iter_mut().enumerate() {
        let mut r = 0.0;
        let mut g = 0.0;
        let mut b = 0.0;
        if (i & 0x01) != 0 {
            r += rg_w[0];
        }
        if (i & 0x02) != 0 {
            r += rg_w[1];
        }
        if (i & 0x04) != 0 {
            r += rg_w[2];
        }
        if (i & 0x08) != 0 {
            g += rg_w[0];
        }
        if (i & 0x10) != 0 {
            g += rg_w[1];
        }
        if (i & 0x20) != 0 {
            g += rg_w[2];
        }
        if (i & 0x40) != 0 {
            b += b_w[0];
        }
        if (i & 0x80) != 0 {
            b += b_w[1];
        }
        let ru = (r.round() as u32).min(255) as u8;
        let gu = (g.round() as u32).min(255) as u8;
        let bu = (b.round() as u32).min(255) as u8;
        *slot = [ru, gu, bu, 0xFF];
    }
    lut
}

/// Swaps bits 0 and 7 of every byte in `buf` (Jeutel Defender bootlegs `zero`/`zero2`).
fn decrypt_defndjeu(buf: &mut [u8]) {
    for b in buf.iter_mut() {
        let v = *b;
        *b = ((v & 0x01) << 7) | (v & 0x7E) | ((v & 0x80) >> 7);
    }
}

/// Williams 1st-Generation arcade board implementation.
pub struct WilliamsBoard {
    rom_set: &'static RomSetDesc,
    variant: WilliamsVariant,
    config: DriverConfig,

    // Immutable ROM images and palette LUT
    main_rom: Vec<u8>,
    banked_rom: Vec<u8>,
    palette_lut: [[u8; 4]; 256],

    // Main CPU, PIAs, blitter, and sound board
    cpu: Cpu6809,
    pia0: Pia6821,
    pia1: Pia6821,
    blitter: Sc1Blitter,
    sound: WilliamsSoundBoard,

    // Memory and video registers
    vram: Vec<u8>,
    cmos: Vec<u8>,
    palette_ram: [u8; 16],
    defender_bank: u8,
    rom_enable: bool,
    cocktail: bool,
    scanline: u16,

    // Per-frame synchronization state
    main_cycles_in_frame: u32,
    sound_cycles_in_frame: u32,
    blitter_halt_cycles: u32,
    main_cycle_debt: i32,
    audio_sample_frac: u64,
    /// The 6809's E-cycles since power on, for the frame grid.
    total_cycles: u64,

    // Cached input snapshot
    input: FrameInput,

    // Video and audio outputs
    framebuffer: Framebuffer,
    audio_mixer: AudioMixer,
    frame_count: u64,
}

impl WilliamsBoard {
    /// Creates a new Williams 1st-Generation board from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error string if required ROM regions are missing.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = WilliamsVariant::from_rom_set(roms.desc);
        let main_slice = roms.require_region("maincpu")?;
        let sound_slice = roms.require_region("soundcpu")?;

        let mut main_rom = main_slice.to_vec();
        let mut banked_rom = if matches!(variant, WilliamsVariant::Defender) {
            roms.require_region("banked")?.to_vec()
        } else {
            Vec::new()
        };

        // Jeutel bootleg clones `zero` and `zero2` swap bits 0 and 7 on program ROMs.
        if matches!(roms.desc.shortname, "zero" | "zero2") {
            decrypt_defndjeu(&mut main_rom);
            decrypt_defndjeu(&mut banked_rom);
        }

        let cmos_len = variant.cmos_size();
        let sound = WilliamsSoundBoard::new(sound_slice, variant.sound_extended_ram());

        let mut board = Self {
            rom_set: roms.desc,
            variant,
            config: *config,
            main_rom,
            banked_rom,
            palette_lut: build_palette_lut(),
            cpu: Cpu6809::new(),
            pia0: Pia6821::new(),
            pia1: Pia6821::new(),
            blitter: Sc1Blitter::default(),
            sound,
            vram: vec![0u8; VRAM_SIZE],
            cmos: vec![0u8; cmos_len],
            palette_ram: [0u8; 16],
            defender_bank: 0,
            rom_enable: false,
            cocktail: false,
            scanline: 0,
            main_cycles_in_frame: 0,
            sound_cycles_in_frame: 0,
            blitter_halt_cycles: 0,
            main_cycle_debt: 0,
            total_cycles: 0,
            audio_sample_frac: 0,
            input: FrameInput::default(),
            framebuffer: Framebuffer::new(SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
            audio_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
        };
        board.reset();
        board.init_factory_cmos();
        Ok(board)
    }

    /// Runs a one-time deterministic headless power-on cycle when CMOS is blank so
    /// the game's own ROM writes authentic factory settings, then power-cycles
    /// (`reset()`) while retaining the initialized CMOS.
    ///
    /// Without this initial power cycle, real Williams 1st-Gen ROMs halt on
    /// "FACTORY SETTINGS RESTORED" (or enter Bookkeeping on Defender) until the
    /// operator resets the cabinet.
    fn init_factory_cmos(&mut self) {
        let blank = FrameInput::default();
        // Quick probe: synthetic test ROMs do not touch VRAM in the first 16 frames.
        for _ in 0..16 {
            self.step_frame(&blank, false, false);
        }
        if self.vram.iter().all(|&b| b == 0) {
            self.reset();
            return;
        }

        // Let the ROM finish its power-on rug test and write factory defaults to CMOS.
        let mut cmos_written = false;
        let mut settle_frames = 0u32;
        for _ in 16..900 {
            self.step_frame(&blank, false, false);
            if !cmos_written {
                let any_cmos = if self.variant.cmos_is_8bit() {
                    self.cmos.iter().any(|&b| b != 0)
                } else {
                    self.cmos.iter().any(|&b| (b & 0x0F) != 0)
                };
                if any_cmos {
                    cmos_written = true;
                }
            } else {
                settle_frames += 1;
                if settle_frames >= 60 {
                    break;
                }
            }
        }
        // Power-cycle the board while preserving the newly initialized CMOS NVRAM.
        self.reset();
    }

    /// Synchronizes the 6808 sound board up to the current main 6809 cycle within the frame.
    fn sync_sound(&mut self) {
        let target = ((u64::from(self.main_cycles_in_frame) * u64::from(SOUND_CYCLES_PER_FRAME))
            / u64::from(MAIN_CYCLES_PER_FRAME)) as u32;
        if target > self.sound_cycles_in_frame {
            let delta = target - self.sound_cycles_in_frame;
            self.sound_cycles_in_frame = target;
            self.sound.run_cycles(delta);
        }
    }

    /// Reads PIA0 Port A (`IN0`) for the active Williams game variant.
    fn read_in0(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0u8;

        match self.variant {
            WilliamsVariant::Defender => {
                if p1.has(ArcadePad::BTN1) {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::BTN2) || p1.has(ArcadePad::RIGHT) {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::BTN3) {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::BTN4) {
                    v |= 0x08;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x10;
                }
                if p1.has(ArcadePad::START) {
                    v |= 0x20;
                }
                if p1.has(ArcadePad::BTN5) || p1.has(ArcadePad::LEFT) {
                    v |= 0x40;
                }
                if p1.has(ArcadePad::DOWN) {
                    v |= 0x80;
                }
            }
            WilliamsVariant::Stargate => {
                if p1.has(ArcadePad::BTN1) {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::BTN2) || p1.has(ArcadePad::RIGHT) {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::BTN3) {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::BTN6) {
                    v |= 0x08;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x10;
                }
                if p1.has(ArcadePad::START) {
                    v |= 0x20;
                }
                if p1.has(ArcadePad::BTN4) || p1.has(ArcadePad::LEFT) {
                    v |= 0x40;
                }
                if p1.has(ArcadePad::DOWN) {
                    v |= 0x80;
                }
            }
            WilliamsVariant::Joust => {
                // Low 4 bits muxed via PIA0 CB2 (true = P1, false = P2).
                let pad = if self.pia0.cb2_out() { p1 } else { p2 };
                if pad.has(ArcadePad::LEFT) {
                    v |= 0x01;
                }
                if pad.has(ArcadePad::RIGHT) {
                    v |= 0x02;
                }
                if pad.has(ArcadePad::BTN1) || pad.has(ArcadePad::UP) {
                    v |= 0x04;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x10;
                }
                if p1.has(ArcadePad::START) {
                    v |= 0x20;
                }
            }
            WilliamsVariant::Robotron => {
                let lx = i32::from(self.input.axes[0][0]);
                let ly = i32::from(self.input.axes[0][1]);
                let ry = i32::from(self.input.axes[0][3]);

                // Host analog stick axes use +X = right, +Y = up.
                if p1.has(ArcadePad::UP) || ly > 8000 {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::DOWN) || ly < -8000 {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::LEFT) || lx < -8000 {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::RIGHT) || lx > 8000 {
                    v |= 0x08;
                }
                if p1.has(ArcadePad::START) {
                    v |= 0x10;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x20;
                }
                // Face button diamond (North/BTN4=Up, South/BTN1=Down, West/BTN3=Left, East/BTN2=Right)
                // plus Right Stick and P2 stick fallback.
                if p1.has(ArcadePad::BTN4) || p2.has(ArcadePad::UP) || ry > 8000 {
                    v |= 0x40;
                }
                if p1.has(ArcadePad::BTN1) || p2.has(ArcadePad::DOWN) || ry < -8000 {
                    v |= 0x80;
                }
            }
            WilliamsVariant::Bubbles => {
                if p1.has(ArcadePad::UP) {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::DOWN) {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::LEFT) {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::RIGHT) {
                    v |= 0x08;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x10;
                }
                if p1.has(ArcadePad::START) {
                    v |= 0x20;
                }
            }
        }
        v
    }

    /// Reads PIA0 Port B (`IN1`) for the active Williams game variant.
    fn read_in1(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0u8;

        match self.variant {
            WilliamsVariant::Defender => {
                if p1.has(ArcadePad::UP) {
                    v |= 0x01;
                }
            }
            WilliamsVariant::Stargate => {
                if p1.has(ArcadePad::UP) {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::BTN5) {
                    v |= 0x02;
                }
            }
            WilliamsVariant::Robotron => {
                let rx = i32::from(self.input.axes[0][2]);
                if p1.has(ArcadePad::BTN3) || p2.has(ArcadePad::LEFT) || rx < -8000 {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::BTN2) || p2.has(ArcadePad::RIGHT) || rx > 8000 {
                    v |= 0x02;
                }
            }
            WilliamsVariant::Joust | WilliamsVariant::Bubbles => {}
        }
        v
    }

    /// Reads PIA1 Port A (`IN2`: service, advance, coins, high-score reset).
    fn read_in2(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0u8;

        if self.input.service_active || p1.has(ArcadePad::TEST) {
            v |= 0x03;
        }
        if p1.has(ArcadePad::SERVICE) {
            v |= 0x04;
        }
        if p1.has(ArcadePad::COIN) {
            v |= 0x10;
        }
        if p2.has(ArcadePad::COIN) {
            v |= 0x20;
        }
        v
    }

    #[inline]
    fn video_counter_r(&self) -> u8 {
        if self.scanline < 256 { (self.scanline as u8) & 0xFC } else { 0xFC }
    }

    fn read_cmos(&self, offset: usize) -> u8 {
        let idx = offset % self.cmos.len();
        if self.variant.cmos_is_8bit() { self.cmos[idx] } else { self.cmos[idx] | 0xF0 }
    }

    fn write_cmos(&mut self, offset: usize, val: u8) {
        let idx = offset % self.cmos.len();
        if self.variant.cmos_is_8bit() {
            self.cmos[idx] = val;
        } else {
            self.cmos[idx] = val | 0xF0;
        }
    }

    fn cpu_read(&mut self, addr: u16) -> u8 {
        match self.variant {
            WilliamsVariant::Defender => self.defender_read(addr),
            _ => self.standard_read(addr),
        }
    }

    fn cpu_write(&mut self, addr: u16, val: u8) {
        match self.variant {
            WilliamsVariant::Defender => self.defender_write(addr, val),
            _ => self.standard_write(addr, val),
        }
    }

    fn defender_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0xBFFF => self.vram[usize::from(addr)],
            0xC000..=0xCFFF => {
                if self.defender_bank == 0 {
                    match addr {
                        0xC400..=0xC7FF => self.read_cmos(usize::from(addr & 0x00FF)),
                        0xC800..=0xCBFF => self.video_counter_r(),
                        0xCC00..=0xCFFF => {
                            let masked = addr & 0x001F;
                            if masked < 4 {
                                let in2 = self.read_in2();
                                self.pia1.read(masked, Some(in2), None)
                            } else if masked < 8 {
                                let in0 = self.read_in0();
                                let in1 = self.read_in1();
                                self.pia0.read(masked - 4, Some(in0), Some(in1))
                            } else {
                                0xFF
                            }
                        }
                        _ => 0xFF,
                    }
                } else {
                    let bank_idx = usize::from(self.defender_bank - 1);
                    let rom_off = bank_idx * 0x1000 + usize::from(addr & 0x0FFF);
                    if bank_idx < 9 && rom_off < self.banked_rom.len() {
                        self.banked_rom[rom_off]
                    } else {
                        0xFF
                    }
                }
            }
            0xD000..=0xFFFF => {
                let off = usize::from(addr - 0xD000);
                if off < self.main_rom.len() { self.main_rom[off] } else { 0xFF }
            }
        }
    }

    fn defender_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0xBFFF => self.vram[usize::from(addr)] = val,
            0xC000..=0xCFFF => {
                if self.defender_bank == 0 {
                    match addr {
                        0xC000..=0xC3FF => {
                            if addr == 0xC3FF {
                                // Watchdog reset (0x39).
                            } else if (addr & 0x0010) == 0 {
                                self.palette_ram[usize::from(addr & 0x000F)] = val;
                            } else {
                                self.cocktail = (val & 0x01) != 0;
                            }
                        }
                        0xC400..=0xC7FF => self.write_cmos(usize::from(addr & 0x00FF), val),
                        0xCC00..=0xCFFF => {
                            let masked = addr & 0x001F;
                            if masked < 4 {
                                let ev = self.pia1.write(masked, val);
                                if let Some(cmd) = ev.port_b {
                                    self.sync_sound();
                                    self.sound.write_command(cmd);
                                }
                            } else if masked < 8 {
                                let _ = self.pia0.write(masked - 4, val);
                            }
                        }
                        _ => {}
                    }
                }
            }
            0xD000..=0xDFFF => {
                self.defender_bank = val & 0x0F;
            }
            _ => {}
        }
    }

    fn standard_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x8FFF => {
                if self.rom_enable {
                    self.main_rom[usize::from(addr)]
                } else {
                    self.vram[usize::from(addr)]
                }
            }
            0x9000..=0xBFFF => self.vram[usize::from(addr)],
            0xC800..=0xC8FF => {
                let masked = addr & 0x000F;
                if (4..=7).contains(&masked) {
                    let in0 = self.read_in0();
                    let in1 = self.read_in1();
                    self.pia0.read(masked - 4, Some(in0), Some(in1))
                } else if (12..=15).contains(&masked) {
                    let in2 = self.read_in2();
                    self.pia1.read(masked - 12, Some(in2), None)
                } else {
                    0xFF
                }
            }
            0xCB00..=0xCBFF => self.video_counter_r(),
            0xCC00..=0xCFFF => self.read_cmos(usize::from(addr - 0xCC00)),
            0xD000..=0xFFFF => self.main_rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn standard_write(&mut self, addr: u16, val: u8) {
        match addr {
            // Writes to $0000..=$BFFF ALWAYS target VRAM even when ROM read view is enabled.
            0x0000..=0xBFFF => self.vram[usize::from(addr)] = val,
            0xC000..=0xC3FF => {
                self.palette_ram[usize::from(addr & 0x000F)] = val;
            }
            0xC800..=0xC8FF => {
                let masked = addr & 0x000F;
                if (4..=7).contains(&masked) {
                    let _ = self.pia0.write(masked - 4, val);
                } else if (12..=15).contains(&masked) {
                    let ev = self.pia1.write(masked - 12, val);
                    if let Some(cmd) = ev.port_b {
                        self.sync_sound();
                        self.sound.write_command(cmd);
                    }
                }
            }
            0xC900..=0xC9FF => {
                self.rom_enable = (val & 0x01) != 0;
                self.cocktail = (val & 0x02) != 0;
            }
            0xCA00..=0xCAFF if self.variant.has_blitter() => {
                let reg = (addr & 0x07) as u8;
                if reg == 0 {
                    let mut blitter = std::mem::take(&mut self.blitter);
                    let halt = blitter.execute(val, self);
                    self.blitter = blitter;
                    self.blitter_halt_cycles = self.blitter_halt_cycles.saturating_add(halt);
                } else {
                    self.blitter.write_reg(reg, val);
                }
            }
            0xCBFF => {
                // Watchdog reset (0x39).
            }
            0xCC00..=0xCFFF => self.write_cmos(usize::from(addr - 0xCC00), val),
            _ => {}
        }
    }

    /// Renders a single visible scanline (`7..247`) into the 292x240 RGBA8888 framebuffer.
    fn render_scanline(&mut self, scanline: u16) {
        if !(7..247).contains(&scanline) {
            return;
        }
        let dst_y = usize::from(scanline - 7);
        let src_y = usize::from(scanline);
        let crop_x = self.variant.crop_x();

        let mut pens = [[0u8; 4]; 16];
        for i in 0..16 {
            pens[i] = self.palette_lut[usize::from(self.palette_ram[i])];
        }

        let rgba = self.framebuffer.rgba_mut();
        let row_base = dst_y * SCREEN_WIDTH * 4;
        let col_start = crop_x / 2;
        let pair_count = SCREEN_WIDTH / 2;

        for pair in 0..pair_count {
            let vram_off = (col_start + pair) * 256 + src_y;
            let pix = self.vram[vram_off];
            let p0 = pens[usize::from(pix >> 4)];
            let p1 = pens[usize::from(pix & 0x0F)];
            let off = row_base + pair * 8;
            rgba[off..off + 4].copy_from_slice(&p0);
            rgba[off + 4..off + 8].copy_from_slice(&p1);
        }
    }

    /// Re-renders the full visible frame from current VRAM and palette RAM.
    fn render_full_frame(&mut self) {
        for line in 7..247u16 {
            self.render_scanline(line);
        }
    }
}

/// Registry constructor for [`WilliamsBoard`].
///
/// # Errors
/// Returns an error if required Williams ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(WilliamsBoard::new(rom_set, config)?))
}

struct WilliamsBus<'a> {
    board: &'a mut WilliamsBoard,
}

impl Sc1Bus for WilliamsBoard {
    fn read_cpu(&mut self, addr: u16) -> u8 {
        self.standard_read(addr)
    }

    fn read_vram(&self, addr: u16) -> u8 {
        self.vram[usize::from(addr)]
    }

    fn write_cpu(&mut self, addr: u16, val: u8) {
        self.standard_write(addr, val);
    }
}

impl Bus6809 for WilliamsBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.board.cpu_read(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.board.cpu_write(addr, val);
    }

    fn idle(&mut self, _cycles: u32) {}
}

impl ArcadeDriver for WilliamsBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        let extras = if self.variant.has_blitter() { " + SC1 Blitter" } else { "" };
        format!(
            "Williams 1st-Gen: MC6809E @ 1 MHz + MC6808 @ 895 kHz + MC1408 DAC{extras} (292x240)"
        )
    }

    fn reset(&mut self) {
        self.vram.fill(0);
        self.palette_ram.fill(0);
        self.defender_bank = 0;
        self.rom_enable = false;
        self.cocktail = false;
        self.scanline = 0;
        self.main_cycles_in_frame = 0;
        self.sound_cycles_in_frame = 0;
        self.blitter_halt_cycles = 0;
        self.main_cycle_debt = 0;
        self.total_cycles = 0;
        self.audio_sample_frac = 0;
        self.pia0.reset();
        self.pia1.reset();
        self.blitter.reset();
        self.sound.reset();

        let mut cpu = std::mem::take(&mut self.cpu);
        {
            let mut bus = WilliamsBus { board: self };
            cpu.reset(&mut bus);
        }
        self.cpu = cpu;

        self.framebuffer.clear([0, 0, 0, 0xFF]);
        self.audio_mixer.reset();
        self.frame_count = 0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.input = *input;
        self.main_cycles_in_frame = 0;
        self.sound_cycles_in_frame = 0;
        self.sound.begin_frame();

        // Exact 44.1 kHz sample count for 60.0961538 Hz (`44_100 * 16_640 / 1_000_000 = 733.824`).
        self.audio_sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * u64::from(MAIN_CYCLES_PER_FRAME);
        let samples_this_frame = (self.audio_sample_frac / MAIN_CLOCK_HZ) as usize;
        self.audio_sample_frac %= MAIN_CLOCK_HZ;

        let speed_pct = u32::from(self.config.cpu_speed_percent.clamp(50, 400) as u16);
        let line_cycles = u64::from((CYCLES_PER_SCANLINE * speed_pct) / 100);
        // The frame starts as VBLANK starts, at line 247 (`williams.cpp` set_raw), on the
        // clock's grid; the scan line timers fire as the beam reaches their lines.
        let (fstart, fend) =
            crate::frame::bounds(self.total_cycles, line_cycles * u64::from(TOTAL_SCANLINES));
        for i in 0..TOTAL_SCANLINES {
            let line = (VBLANK_START + i) % TOTAL_SCANLINES;
            self.scanline = line;

            // VA11 timer fires every 32 scanlines (except 256) into PIA1 CB1.
            if (line & 31) == 0 && line != 256 {
                self.pia1.set_cb1((line & 32) != 0);
            }
            // COUNT240 timer sets PIA1 CA1 high at line 240 and clears at line 0.
            if line == 0 {
                self.pia1.set_ca1(false);
            } else if line == 240 {
                self.pia1.set_ca1(true);
            }

            let target = if i + 1 == TOTAL_SCANLINES {
                fend
            } else {
                crate::frame::at(fstart, u64::from(i + 1) * line_cycles)
            };
            let mut cpu = std::mem::take(&mut self.cpu);
            while self.total_cycles < target {
                cpu.set_irq(self.pia1.irq());
                self.blitter_halt_cycles = 0;
                let ran = {
                    let mut bus = WilliamsBus { board: self };
                    cpu.step(&mut bus)
                };
                let total_ran = ran.saturating_add(self.blitter_halt_cycles);
                self.total_cycles += u64::from(total_ran);
            }
            cpu.set_irq(self.pia1.irq());
            self.cpu = cpu;
            self.main_cycles_in_frame =
                u32::try_from(self.total_cycles as i64 - fstart - 1).unwrap_or(0);
            self.sync_sound();

            if render_video {
                self.render_scanline(line);
            }
        }

        // Flush any remaining sound CPU cycles for this frame.
        if self.sound_cycles_in_frame < SOUND_CYCLES_PER_FRAME {
            let rem = SOUND_CYCLES_PER_FRAME - self.sound_cycles_in_frame;
            self.sound_cycles_in_frame = SOUND_CYCLES_PER_FRAME;
            self.sound.run_cycles(rem);
        }

        if render_audio {
            self.audio_mixer.begin_frame(samples_this_frame);
            self.audio_mixer.mix_resampled_mono(self.sound.audio(), 256);
            let _ = self.audio_mixer.finish_frame(false);
        }
        self.frame_count += 1;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.framebuffer.width(),
            height: self.framebuffer.height(),
            rgba: self.framebuffer.rgba(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio_mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        420
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.vram)
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.cmos)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let len = data.len().min(self.cmos.len());
        self.cmos[..len].copy_from_slice(&data[..len]);
        if !self.variant.cmos_is_8bit() {
            for b in &mut self.cmos {
                *b |= 0xF0;
            }
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"WLMS", 2, |io, v| {
            self.cpu.state(io);
            self.pia0.state(io);
            self.pia1.state(io);
            self.blitter.state(io);
            self.sound.state(io);
            self.vram.state(io);
            self.cmos.state(io);
            self.palette_ram.state(io);
            self.defender_bank.state(io);
            self.rom_enable.state(io);
            self.cocktail.state(io);
            self.scanline.state(io);
            self.main_cycles_in_frame.state(io);
            self.sound_cycles_in_frame.state(io);
            self.blitter_halt_cycles.state(io);
            self.main_cycle_debt.state(io);
            self.audio_sample_frac.state(io);
            self.audio_mixer.state(io);
            self.frame_count.state(io);
            if v >= 2 {
                self.total_cycles.state(io);
            }
        });
        if io.loading() {
            self.render_full_frame();
        }
    }
}
