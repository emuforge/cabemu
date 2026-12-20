//! Taito Qix arcade board driver (`qix`, `slither`, `zookeep`, `sdungeon`,
//! `elecyoyo`, `kram`, `complexx`, and clones).
//!
//! Hardware overview (from audited MAME `mame0289` BSD-3-Clause `src/mame/taito/qix.cpp`,
//! `qix.h`, `qix_m.cpp`, `qix_v.cpp`, `qix_a.cpp`):
//! - Dual Motorola MC6809E CPUs (`forge-m6809`): Data CPU and Video CPU running at
//!   1.25 MHz (1.33125 MHz on Slither), communicating via 1 KiB shared dual-port RAM
//!   and cross-CPU FIRQ strobes.
//! - Audio subsystem: Motorola MC6802 (`forge-m6800`, 0.9216 MHz E-clock) driving an
//!   8-bit stereo-attenuated DAC through dual MC6821 PIAs, or dual TI SN76489 PSGs
//!   (`forge-sn76489`) driven through PIA ports on Slither.
//! - Optional coin/protection microcontroller: Motorola MC68705P3 (`forge-m6805`,
//!   1.0 MHz E-clock) on Space Dungeon, Electric Yo-Yo, Kram, and Zoo Keeper.
//! - Video: 256x256 8bpp linear bitmap framebuffer (256x240 visible), 1 KiB palette RAM
//!   (4 banks of 256 R2G2B2I2 entries), 1 KiB battery-backed CMOS NVRAM, and MC6845 CRTC
//!   generating VSYNC interrupts and scanline readback.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{SN76489, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m6800::{Bus as Bus6800, Cpu as Cpu6800, Variant as Variant6800};
use forge_m6805::{Bus as Bus6805, Cpu as Cpu6805, Model as Model6805, port as port6805};
use forge_m6809::{Bus as Bus6809, Cpu as Cpu6809};
use forge_sn76489::{Kind as SnKind, Psg as Sn76489};
use forge_state::{StateIo, Stateful};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Taito Qix hardware.
pub const DRIVER_ID: &str = "qix";

/// Native unrotated framebuffer width in pixels.
pub const SCREEN_WIDTH: usize = 256;
/// Native unrotated framebuffer height in pixels.
pub const SCREEN_HEIGHT: usize = 240;

/// Total scanlines per 60 Hz video frame (matches CRTC 0x111 = 273 lines).
const TOTAL_SCANLINES: usize = 273;
/// Sub-slices per scanline to keep Data, Video, Audio, and MCU CPUs tightly synchronized.
const SLICES_PER_LINE: usize = 4;
/// Standard 6809E E-cycles per frame (20 MHz / 16 / 60 = 20,833).
const MAIN_CYCLES_STD: u32 = 20_833;
/// Slither 6809E E-cycles per frame (21.3 MHz / 16 / 60 = 22,188).
const MAIN_CYCLES_SLITHER: u32 = 22_188;
/// MC6802 audio E-cycles per frame (7.3728 MHz / 8 / 60 = 15,360).
const AUDIO_CYCLES_PER_FRAME: u32 = 15_360;
/// MC68705P3 MCU E-cycles per frame (4 MHz / 4 / 60 = 16,667).
const MCU_CYCLES_PER_FRAME: u32 = 16_667;
/// Stereo PCM output frames per 60 Hz video frame (44,100 / 60 = 735).
const SAMPLES_PER_FRAME: usize = 735;

/// Hardware sub-variant within the Qix board family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum QixVariant {
    /// Standard Qix / Complex X board (MC6802 + DAC, no coin MCU).
    Standard,
    /// MCU-equipped standard board (Space Dungeon, Electric Yo-Yo, Kram).
    Mcu,
    /// Zoo Keeper with inverted Data CPU address map, video ROM banking, and coin MCU.
    ZookeepMcu,
    /// Zoo Keeper bootleg with inverted Data CPU address map and no MCU.
    ZookeepNoMcu,
    /// Slither with video RAM write mask, trackball, and dual SN76489 sound.
    Slither,
}

impl QixVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "zookeep" | "zookeep2" | "zookeep3" => Self::ZookeepMcu,
            "zookeepbl" => Self::ZookeepNoMcu,
            "slither" | "slithera" => Self::Slither,
            "sdungeon" | "sdungeona" | "elecyoyo" | "elecyoyoa" | "kram" | "krama" => Self::Mcu,
            _ => Self::Standard,
        }
    }

    const fn is_zookeep(self) -> bool {
        matches!(self, Self::ZookeepMcu | Self::ZookeepNoMcu)
    }

    const fn uses_mcu(self) -> bool {
        matches!(self, Self::Mcu | Self::ZookeepMcu)
    }

    const fn is_slither(self) -> bool {
        matches!(self, Self::Slither)
    }
}

/// Output line transition emitted by PIA CA2 / CB2 control logic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PiaEdge {
    None,
    Set(bool),
    PulseLow,
}

/// Motorola MC6821 Peripheral Interface Adapter (PIA) state.
#[derive(Clone, Debug)]
struct Pia6821 {
    in_a: u8,
    out_a: u8,
    ddr_a: u8,
    ctl_a: u8,
    in_b: u8,
    out_b: u8,
    ddr_b: u8,
    ctl_b: u8,
    ca1: bool,
    ca2_in: bool,
    ca2_out: bool,
    cb1: bool,
    cb2_in: bool,
    cb2_out: bool,
    irq_a1: bool,
    irq_a2: bool,
    irq_b1: bool,
    irq_b2: bool,
    /// When true, Port A reads ignore output latch and return external pins (Qix schematic pull-ups).
    pa_input_overrides: bool,
    /// Tri-state pull-up mask applied to Port B outputs when DDR bits are inputs.
    ts_pb: u8,
}

impl Default for Pia6821 {
    fn default() -> Self {
        Self::new(false, 0x00)
    }
}

impl Pia6821 {
    const fn new(pa_input_overrides: bool, ts_pb: u8) -> Self {
        Self {
            in_a: 0xFF,
            out_a: 0,
            ddr_a: 0,
            ctl_a: 0,
            in_b: 0xFF,
            out_b: 0,
            ddr_b: 0,
            ctl_b: 0,
            ca1: false,
            ca2_in: false,
            ca2_out: true,
            cb1: false,
            cb2_in: false,
            cb2_out: true,
            irq_a1: false,
            irq_a2: false,
            irq_b1: false,
            irq_b2: false,
            pa_input_overrides,
            ts_pb,
        }
    }

    fn reset(&mut self) {
        self.out_a = 0;
        self.ddr_a = 0;
        self.ctl_a = 0;
        self.out_b = 0;
        self.ddr_b = 0;
        self.ctl_b = 0;
        self.ca2_out = true;
        self.cb2_out = true;
        self.irq_a1 = false;
        self.irq_a2 = false;
        self.irq_b1 = false;
        self.irq_b2 = false;
    }

    #[inline]
    fn irqa_active(&self) -> bool {
        (self.irq_a1 && (self.ctl_a & 0x01) != 0)
            || (self.irq_a2 && (self.ctl_a & 0x20) == 0 && (self.ctl_a & 0x08) != 0)
    }

    #[inline]
    fn irqb_active(&self) -> bool {
        (self.irq_b1 && (self.ctl_b & 0x01) != 0)
            || (self.irq_b2 && (self.ctl_b & 0x20) == 0 && (self.ctl_b & 0x08) != 0)
    }

    #[inline]
    fn irq_any(&self) -> bool {
        self.irqa_active() || self.irqb_active()
    }

    #[inline]
    fn a_output(&self) -> u8 {
        (self.out_a & self.ddr_a) | !self.ddr_a
    }

    #[inline]
    fn b_output(&self) -> u8 {
        (self.out_b & self.ddr_b) | (self.ts_pb & !self.ddr_b)
    }

    fn set_ca1(&mut self, state: bool) -> PiaEdge {
        let mut ca2_evt = PiaEdge::None;
        if self.ca1 != state {
            let rising = (self.ctl_a & 0x02) != 0;
            if (rising && state) || (!rising && !state) {
                self.irq_a1 = true;
                if (self.ctl_a & 0x38) == 0x20 && !self.ca2_out {
                    self.ca2_out = true;
                    ca2_evt = PiaEdge::Set(true);
                }
            }
            self.ca1 = state;
        }
        ca2_evt
    }

    fn set_cb1(&mut self, state: bool) -> PiaEdge {
        let mut cb2_evt = PiaEdge::None;
        if self.cb1 != state {
            let rising = (self.ctl_b & 0x02) != 0;
            if (rising && state) || (!rising && !state) {
                self.irq_b1 = true;
                if (self.ctl_b & 0x38) == 0x20 && !self.cb2_out {
                    self.cb2_out = true;
                    cb2_evt = PiaEdge::Set(true);
                }
            }
            self.cb1 = state;
        }
        cb2_evt
    }

    /// Reads register `offset & 3`. Returns `(value, ca2_event)`.
    fn read(&mut self, offset: u16, ext_a: u8, ext_b: u8) -> (u8, PiaEdge) {
        match offset & 3 {
            0 => {
                if (self.ctl_a & 0x04) != 0 {
                    self.irq_a1 = false;
                    self.irq_a2 = false;
                    let mut ca2_evt = PiaEdge::None;
                    if (self.ctl_a & 0x30) == 0x20 {
                        // Handshake (0x20) or pulse (0x28) strobe on Port A read.
                        let old = self.ca2_out;
                        if (self.ctl_a & 0x08) != 0 {
                            self.ca2_out = true;
                            ca2_evt = PiaEdge::PulseLow;
                        } else {
                            self.ca2_out = false;
                            if old {
                                ca2_evt = PiaEdge::Set(false);
                            }
                        }
                    }
                    let val = if self.pa_input_overrides {
                        ext_a
                    } else {
                        (self.out_a & self.ddr_a) | (ext_a & !self.ddr_a)
                    };
                    (val, ca2_evt)
                } else {
                    (self.ddr_a, PiaEdge::None)
                }
            }
            1 => {
                let mut val = self.ctl_a & 0x3F;
                if self.irq_a1 {
                    val |= 0x80;
                }
                if self.irq_a2 && (self.ctl_a & 0x20) == 0 {
                    val |= 0x40;
                }
                (val, PiaEdge::None)
            }
            2 => {
                if (self.ctl_b & 0x04) != 0 {
                    self.irq_b1 = false;
                    self.irq_b2 = false;
                    let val = (self.out_b & self.ddr_b) | (ext_b & !self.ddr_b);
                    (val, PiaEdge::None)
                } else {
                    (self.ddr_b, PiaEdge::None)
                }
            }
            _ => {
                let mut val = self.ctl_b & 0x3F;
                if self.irq_b1 {
                    val |= 0x80;
                }
                if self.irq_b2 && (self.ctl_b & 0x20) == 0 {
                    val |= 0x40;
                }
                (val, PiaEdge::None)
            }
        }
    }

    /// Writes register `offset & 3`.
    /// Returns `(wrote_a, wrote_b, ca2_event, cb2_event)`.
    fn write(&mut self, offset: u16, data: u8) -> (bool, bool, PiaEdge, PiaEdge) {
        match offset & 3 {
            0 => {
                if (self.ctl_a & 0x04) != 0 {
                    self.out_a = data;
                    (true, false, PiaEdge::None, PiaEdge::None)
                } else {
                    self.ddr_a = data;
                    (true, false, PiaEdge::None, PiaEdge::None)
                }
            }
            1 => {
                let old_ca2 = self.ca2_out;
                self.ctl_a = data & 0x3F;
                if (self.ctl_a & 0x30) == 0x30 {
                    self.ca2_out = (self.ctl_a & 0x08) != 0;
                } else if (self.ctl_a & 0x20) == 0 {
                    self.ca2_out = true;
                }
                let ca2_evt = if self.ca2_out != old_ca2 {
                    PiaEdge::Set(self.ca2_out)
                } else {
                    PiaEdge::None
                };
                (false, false, ca2_evt, PiaEdge::None)
            }
            2 => {
                if (self.ctl_b & 0x04) != 0 {
                    self.out_b = data;
                    let mut cb2_evt = PiaEdge::None;
                    if (self.ctl_b & 0x30) == 0x20 {
                        let old = self.cb2_out;
                        if (self.ctl_b & 0x08) != 0 {
                            self.cb2_out = true;
                            cb2_evt = PiaEdge::PulseLow;
                        } else {
                            self.cb2_out = false;
                            if old {
                                cb2_evt = PiaEdge::Set(false);
                            }
                        }
                    }
                    (false, true, PiaEdge::None, cb2_evt)
                } else {
                    self.ddr_b = data;
                    (false, true, PiaEdge::None, PiaEdge::None)
                }
            }
            _ => {
                let old_cb2 = self.cb2_out;
                self.ctl_b = data & 0x3F;
                if (self.ctl_b & 0x30) == 0x30 {
                    self.cb2_out = (self.ctl_b & 0x08) != 0;
                } else if (self.ctl_b & 0x20) == 0 {
                    self.cb2_out = true;
                }
                let cb2_evt = if self.cb2_out != old_cb2 {
                    PiaEdge::Set(self.cb2_out)
                } else {
                    PiaEdge::None
                };
                (false, false, PiaEdge::None, cb2_evt)
            }
        }
    }
}

impl Stateful for Pia6821 {
    fn state(&mut self, io: &mut StateIo) {
        self.in_a.state(io);
        self.out_a.state(io);
        self.ddr_a.state(io);
        self.ctl_a.state(io);
        self.in_b.state(io);
        self.out_b.state(io);
        self.ddr_b.state(io);
        self.ctl_b.state(io);
        self.ca1.state(io);
        self.ca2_in.state(io);
        self.ca2_out.state(io);
        self.cb1.state(io);
        self.cb2_in.state(io);
        self.cb2_out.state(io);
        self.irq_a1.state(io);
        self.irq_a2.state(io);
        self.irq_b1.state(io);
        self.irq_b2.state(io);
    }
}

/// Converts a Qix 8-bit `R2G2B2I2` palette byte into `[r, g, b, 255]`.
#[inline]
fn qix_r2g2b2i2_to_rgba(raw: u8) -> [u8; 4] {
    const TABLE: [u8; 16] = [
        0x00, 0x12, 0x24, 0x49, 0x12, 0x24, 0x49, 0x92, 0x5B, 0x6D, 0x92, 0xDB, 0x7F, 0x91, 0xB6,
        0xFF,
    ];
    let intensity = usize::from(raw & 0x03);
    let r = TABLE[(usize::from((raw >> 6) & 0x03) << 2) | intensity];
    let g = TABLE[(usize::from((raw >> 4) & 0x03) << 2) | intensity];
    let b = TABLE[(usize::from((raw >> 2) & 0x03) << 2) | intensity];
    [r, g, b, 0xFF]
}

/// Shared mutable board hardware accessed by the Data, Video, Audio, and MCU CPUs.
struct QixHw {
    variant: QixVariant,
    shortname: &'static str,

    // Static ROMs
    main_rom: Vec<u8>,
    video_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    has_mcu_rom: bool,

    // RAM / NVRAM / Video RAM / Palette RAM
    shared_ram: [u8; 0x0400],
    main_ram: [u8; 0x0400],
    nvram: [u8; 0x0400],
    video_ram: Vec<u8>, // 64 KiB
    palette_ram: [u8; 0x0400],
    palette_rgba: [[u8; 4]; 0x0400],

    // Video control registers
    videoram_addr: [u8; 2],
    videoram_mask: u8,
    scanline_latch: u8,
    palette_bank: u8,
    video_bank: u8,
    flip_screen: bool,
    crtc_addr: u8,
    crtc_regs: [u8; 18],

    // Cross-CPU interrupt lines
    data_firq: bool,
    video_firq: bool,

    // PIAs: pia[0..3] = P1/COIN, SPARE/IN0, P2/COINCTRL; sndpia[0..3] = Data, Audio, Speech
    pia: [Pia6821; 3],
    sndpia: [Pia6821; 3],

    // MCU handshake latches
    mcu_porta_in: u8,
    mcu_porta_out: u8,
    coinctrl: u8,
    mcu_irq: bool,

    // Input ports snapshot for current frame
    port_p1: u8,
    port_coin: u8,
    port_spare: u8,
    port_in0: u8,
    port_p2: u8,
    trak_x: u8,
    trak_y: u8,

    // Audio hardware state
    dac_value: u8,
    vol_left: u8,
    vol_right: u8,
    dc_filter_l: i32,
    dc_filter_r: i32,
    sn: [Sn76489; 2],
    sn_ctrl: [bool; 2],
    sn_clock: u64,
}

impl QixHw {
    fn new(rom_set: &LoadedRomSet) -> Result<Self, String> {
        let variant = QixVariant::from_shortname(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let video_rom = rom_set.require_region("videocpu")?.to_vec();
        let audio_rom = rom_set.region("audiocpu").map_or_else(Vec::new, <[u8]>::to_vec);
        let mcu_rom = rom_set.region("mcu").map_or_else(Vec::new, <[u8]>::to_vec);
        let has_mcu_rom = variant.uses_mcu()
            && mcu_rom.len() >= 0x800
            && mcu_rom.iter().any(|&b| b != 0 && b != 0xFF);

        let palette_rgba = [[0, 0, 0, 0xFF]; 0x0400];

        let sndpia0_ts = if variant.is_slither() { 0x0F } else { 0xFF };
        let mut hw = Self {
            variant,
            shortname: rom_set.desc.shortname,
            main_rom,
            video_rom,
            audio_rom,
            mcu_rom,
            has_mcu_rom,
            shared_ram: [0; 0x0400],
            main_ram: [0; 0x0400],
            nvram: [0; 0x0400],
            video_ram: vec![0; 0x10000],
            palette_ram: [0; 0x0400],
            palette_rgba,
            videoram_addr: [0; 2],
            videoram_mask: 0xFF,
            scanline_latch: 0,
            palette_bank: 0,
            video_bank: 0,
            flip_screen: false,
            crtc_addr: 0,
            crtc_regs: [0; 18],
            data_firq: false,
            video_firq: false,
            pia: [Pia6821::new(true, 0xFF), Pia6821::new(true, 0xFF), Pia6821::new(true, 0x00)],
            sndpia: [
                Pia6821::new(false, sndpia0_ts),
                Pia6821::new(false, 0x00),
                Pia6821::new(false, 0x00),
            ],
            mcu_porta_in: 0xFF,
            mcu_porta_out: 0xFF,
            coinctrl: 0,
            mcu_irq: false,
            port_p1: 0xFF,
            port_coin: 0xFF,
            port_spare: 0xFF,
            port_in0: 0xFF,
            port_p2: 0xFF,
            trak_x: 0,
            trak_y: 0,
            dac_value: 0x80,
            vol_left: 0,
            vol_right: 0,
            dc_filter_l: 0,
            dc_filter_r: 0,
            sn: [Sn76489::new(SnKind::Ti), Sn76489::new(SnKind::Ti)],
            sn_ctrl: [false; 2],
            sn_clock: 0,
        };
        hw.reset_volatile();
        Ok(hw)
    }

    fn reset_volatile(&mut self) {
        self.shared_ram.fill(0);
        self.main_ram.fill(0);
        self.video_ram.fill(0);
        self.palette_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.videoram_addr = [0; 2];
        self.videoram_mask = 0xFF;
        self.scanline_latch = 0;
        self.palette_bank = 0;
        self.video_bank = 0;
        self.flip_screen = false;
        self.crtc_addr = 0;
        self.crtc_regs = [0; 18];
        self.data_firq = false;
        self.video_firq = false;
        for p in &mut self.pia {
            p.reset();
        }
        for p in &mut self.sndpia {
            p.reset();
        }
        if self.variant.is_slither() {
            // SN76489 READY outputs idle high into PIA1/PIA2 CB1; CB2 outputs start high.
            self.pia[1].cb1 = true;
            self.pia[2].cb1 = true;
        } else {
            // Sound PIAs cross-couple CA2 -> CA1; both CA2 outputs idle high on reset.
            self.sndpia[0].ca1 = true;
            self.sndpia[1].ca1 = true;
        }
        self.mcu_porta_in = 0xFF;
        self.mcu_porta_out = 0xFF;
        self.coinctrl = 0;
        self.mcu_irq = false;
        self.dac_value = 0x80;
        self.vol_left = 0;
        self.vol_right = 0;
        self.dc_filter_l = 0;
        self.dc_filter_r = 0;
        self.sn = [Sn76489::new(SnKind::Ti), Sn76489::new(SnKind::Ti)];
        self.sn_ctrl = [true; 2];
        self.sn_clock = 0;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut p1_byte = 0xFFu8;
        if self.shortname.starts_with("sdungeon") {
            // Twin-stick mapping: left stick on D-pad, right stick on BTN1..4 (U/R/D/L).
            if p1.has(ArcadePad::UP) {
                p1_byte &= !0x01;
            }
            if p1.has(ArcadePad::RIGHT) {
                p1_byte &= !0x02;
            }
            if p1.has(ArcadePad::DOWN) {
                p1_byte &= !0x04;
            }
            if p1.has(ArcadePad::LEFT) {
                p1_byte &= !0x08;
            }
            if p1.has(ArcadePad::BTN1) {
                p1_byte &= !0x10;
            }
            if p1.has(ArcadePad::BTN2) {
                p1_byte &= !0x20;
            }
            if p1.has(ArcadePad::BTN3) {
                p1_byte &= !0x40;
            }
            if p1.has(ArcadePad::BTN4) {
                p1_byte &= !0x80;
            }
        } else if self.variant.is_zookeep() {
            // Zoo Keeper PIA0 Port A (audited MAME qix.cpp): 0x10=START1, 0x20=START2, 0x40=BTN1.
            if p1.has(ArcadePad::UP) {
                p1_byte &= !0x01;
            }
            if p1.has(ArcadePad::RIGHT) {
                p1_byte &= !0x02;
            }
            if p1.has(ArcadePad::DOWN) {
                p1_byte &= !0x04;
            }
            if p1.has(ArcadePad::LEFT) {
                p1_byte &= !0x08;
            }
            if p1.has(ArcadePad::START) {
                p1_byte &= !0x10;
            }
            if p2.has(ArcadePad::START) {
                p1_byte &= !0x20;
            }
            if p1.has(ArcadePad::BTN1) {
                p1_byte &= !0x40;
            }
        } else {
            if p1.has(ArcadePad::UP) {
                p1_byte &= !0x01;
            }
            if p1.has(ArcadePad::RIGHT) {
                p1_byte &= !0x02;
            }
            if p1.has(ArcadePad::DOWN) {
                p1_byte &= !0x04;
            }
            if p1.has(ArcadePad::LEFT) {
                p1_byte &= !0x08;
            }
            if p1.has(ArcadePad::BTN2) {
                p1_byte &= !0x10;
            }
            if p2.has(ArcadePad::START) {
                p1_byte &= !0x20;
            }
            if p1.has(ArcadePad::START) {
                p1_byte &= !0x40;
            }
            if p1.has(ArcadePad::BTN1) {
                p1_byte &= !0x80;
            }
        }
        self.port_p1 = p1_byte;

        let mut coin = 0xFFu8;
        if input.service_active || p1.has(ArcadePad::TEST) {
            coin &= !0x01;
        }
        if p1.has(ArcadePad::COIN) || p1.has(ArcadePad::SERVICE) {
            coin &= !0x10;
        }
        if p2.has(ArcadePad::COIN) {
            coin &= !0x20;
        }
        self.port_coin = coin;

        let mut in0 = 0xFFu8;
        if self.shortname.starts_with("sdungeon") {
            if p1.has(ArcadePad::START) {
                in0 &= !0x01;
            }
            if p2.has(ArcadePad::START) {
                in0 &= !0x02;
            }
        }
        self.port_in0 = in0;

        let mut p2_byte = 0xFFu8;
        if p2.has(ArcadePad::UP) {
            p2_byte &= !0x01;
        }
        if p2.has(ArcadePad::RIGHT) {
            p2_byte &= !0x02;
        }
        if p2.has(ArcadePad::DOWN) {
            p2_byte &= !0x04;
        }
        if p2.has(ArcadePad::LEFT) {
            p2_byte &= !0x08;
        }
        if self.variant.is_zookeep() {
            if p2.has(ArcadePad::BTN1) {
                p2_byte &= !0x40;
            }
        } else {
            if p2.has(ArcadePad::BTN2) {
                p2_byte &= !0x10;
            }
            if p2.has(ArcadePad::BTN1) {
                p2_byte &= !0x80;
            }
        }
        self.port_p2 = p2_byte;

        if self.variant.is_slither() {
            // Slither trackball: combine pointer delta with digital stick fallback.
            let mut dx = input.pointer.dx as i32;
            let mut dy = input.pointer.dy as i32;
            if p1.has(ArcadePad::LEFT) {
                dx -= 4;
            }
            if p1.has(ArcadePad::RIGHT) {
                dx += 4;
            }
            if p1.has(ArcadePad::UP) {
                dy -= 4;
            }
            if p1.has(ArcadePad::DOWN) {
                dy += 4;
            }
            self.trak_x = self.trak_x.wrapping_add(dx as u8);
            self.trak_y = self.trak_y.wrapping_add(dy as u8);
        }
    }

    fn read_pia(&mut self, idx: usize, offset: u16) -> u8 {
        let (ext_a, ext_b) = match idx {
            0 => {
                let pb = if self.has_mcu_rom { self.mcu_porta_out } else { self.port_coin };
                (self.port_p1, pb)
            }
            1 => {
                if self.variant.is_slither() {
                    (self.trak_y, 0x00)
                } else {
                    (self.port_spare, self.port_in0)
                }
            }
            _ => {
                if self.variant.is_slither() {
                    (self.trak_x, 0x00)
                } else {
                    (self.port_p2, 0xFF)
                }
            }
        };
        let (val, _) = self.pia[idx].read(offset, ext_a, ext_b);
        val
    }

    fn write_pia(&mut self, idx: usize, offset: u16, data: u8) {
        let (_wa, wb, _ca2, cb2) = self.pia[idx].write(offset, data);
        if idx == 0 && wb && self.has_mcu_rom {
            self.mcu_porta_in = self.pia[0].b_output();
        }
        if idx == 2 && wb && self.has_mcu_rom {
            let val = self.pia[2].b_output();
            self.coinctrl = val;
            self.mcu_irq = (val & 0x04) != 0;
        }
        if self.variant.is_slither() && (idx == 1 || idx == 2) {
            let which = idx - 1;
            match cb2 {
                PiaEdge::Set(level) => {
                    if !level && self.sn_ctrl[which] {
                        let val = self.pia[idx].b_output();
                        self.sn[which].write(val, self.sn_clock);
                        let _ = self.pia[idx].set_cb1(false);
                        let _ = self.pia[idx].set_cb1(true);
                    }
                    self.sn_ctrl[which] = self.pia[idx].cb2_out;
                }
                PiaEdge::PulseLow => {
                    let val = self.pia[idx].b_output();
                    self.sn[which].write(val, self.sn_clock);
                    let _ = self.pia[idx].set_cb1(false);
                    let _ = self.pia[idx].set_cb1(true);
                    self.sn_ctrl[which] = self.pia[idx].cb2_out;
                }
                PiaEdge::None => {}
            }
        }
    }

    fn apply_ca1_edge(&mut self, target_idx: usize, evt: PiaEdge) {
        let mut idx = target_idx;
        let mut cur = evt;
        for _ in 0..4 {
            let next = match cur {
                PiaEdge::None => break,
                PiaEdge::Set(level) => self.sndpia[idx].set_ca1(level),
                PiaEdge::PulseLow => {
                    let e1 = self.sndpia[idx].set_ca1(false);
                    let e2 = self.sndpia[idx].set_ca1(true);
                    if e2 != PiaEdge::None { e2 } else { e1 }
                }
            };
            if next == PiaEdge::None || idx > 1 {
                break;
            }
            idx ^= 1;
            cur = next;
        }
    }

    fn read_sndpia(&mut self, idx: usize, offset: u16) -> u8 {
        let (ext_a, ext_b) = match idx {
            0 => {
                if self.variant.is_slither() {
                    (self.port_p2, 0xFF)
                } else {
                    (self.sndpia[1].a_output(), 0xFF)
                }
            }
            1 => (self.sndpia[0].a_output(), 0xFF),
            _ => (0xFF, 0xFF),
        };
        let (val, ca2) = self.sndpia[idx].read(offset, ext_a, ext_b);
        if !self.variant.is_slither() {
            if idx == 0 {
                self.apply_ca1_edge(1, ca2);
            } else if idx == 1 {
                self.apply_ca1_edge(0, ca2);
            }
        }
        val
    }

    fn write_sndpia(&mut self, idx: usize, offset: u16, data: u8) {
        let (wa, wb, ca2, cb2) = self.sndpia[idx].write(offset, data);
        if idx == 0 {
            if wa && !self.variant.is_slither() {
                let out_a = self.sndpia[0].a_output();
                self.sndpia[1].in_a = out_a;
            }
            if wb && !self.variant.is_slither() {
                let vol = self.sndpia[0].b_output();
                // Audited MAME qix_a.cpp: high nibble = left channel, low nibble = right channel.
                self.vol_left = (vol >> 4) & 0x0F;
                self.vol_right = vol & 0x0F;
            }
            if !self.variant.is_slither() {
                self.apply_ca1_edge(1, ca2);
            }
            match cb2 {
                PiaEdge::Set(level) => self.flip_screen = level,
                PiaEdge::PulseLow => self.flip_screen = true,
                PiaEdge::None => {}
            }
        } else if idx == 1 {
            if wa {
                let out_a = self.sndpia[1].a_output();
                self.sndpia[0].in_a = out_a;
            }
            if wb {
                self.dac_value = self.sndpia[1].b_output();
            }
            self.apply_ca1_edge(0, ca2);
        }
    }

    fn data_read(&mut self, addr: u16) -> u8 {
        if self.variant.is_zookeep() {
            match addr {
                0x0000..=0x03FF => self.shared_ram[usize::from(addr & 0x03FF)],
                0x0400..=0x07FF => self.main_ram[usize::from(addr & 0x03FF)],
                0x0800..=0x0BFF => 0x00, // 6850 ACIA unused
                0x0C00..=0x0FFF => {
                    if (addr & 1) == 0 {
                        self.video_firq = true;
                    } else {
                        self.data_firq = false;
                    }
                    0xFF
                }
                0x1000..=0x13FF => self.read_sndpia(0, addr),
                0x1400..=0x17FF => self.read_pia(0, addr),
                0x1800..=0x1BFF => self.read_pia(1, addr),
                0x1C00..=0x1FFF => self.read_pia(2, addr),
                0x8000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                _ => 0xFF,
            }
        } else {
            match addr {
                0x8000..=0x83FF => self.shared_ram[usize::from(addr & 0x03FF)],
                0x8400..=0x87FF => self.main_ram[usize::from(addr & 0x03FF)],
                0x8800..=0x8BFF => 0x00, // 6850 ACIA unused
                0x8C00..=0x8FFF => {
                    if (addr & 1) == 0 {
                        self.video_firq = true;
                    } else {
                        self.data_firq = false;
                    }
                    0xFF
                }
                0x9000..=0x93FF => self.read_sndpia(0, addr),
                0x9400..=0x97FF => self.read_pia(0, addr),
                0x9800..=0x9BFF => self.read_pia(1, addr),
                0x9C00..=0x9FFF => self.read_pia(2, addr),
                0xA000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                _ => 0xFF,
            }
        }
    }

    fn data_write(&mut self, addr: u16, val: u8) {
        if self.variant.is_zookeep() {
            match addr {
                0x0000..=0x03FF => self.shared_ram[usize::from(addr & 0x03FF)] = val,
                0x0400..=0x07FF => self.main_ram[usize::from(addr & 0x03FF)] = val,
                0x0C00..=0x0FFF => {
                    if (addr & 1) == 0 {
                        self.video_firq = true;
                    } else {
                        self.data_firq = false;
                    }
                }
                0x1000..=0x13FF => self.write_sndpia(0, addr, val),
                0x1400..=0x17FF => self.write_pia(0, addr, val),
                0x1800..=0x1BFF => self.write_pia(1, addr, val),
                0x1C00..=0x1FFF => self.write_pia(2, addr, val),
                _ => {}
            }
        } else {
            match addr {
                0x8000..=0x83FF => self.shared_ram[usize::from(addr & 0x03FF)] = val,
                0x8400..=0x87FF => self.main_ram[usize::from(addr & 0x03FF)] = val,
                0x8C00..=0x8FFF => {
                    if (addr & 1) == 0 {
                        self.video_firq = true;
                    } else {
                        self.data_firq = false;
                    }
                }
                0x9000..=0x93FF => self.write_sndpia(0, addr, val),
                0x9400..=0x97FF => self.write_pia(0, addr, val),
                0x9800..=0x9BFF => self.write_pia(1, addr, val),
                0x9C00..=0x9FFF => self.write_pia(2, addr, val),
                _ => {}
            }
        }
    }

    fn video_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => {
                let off = usize::from(addr) + (usize::from(self.videoram_addr[0] & 0x80) << 8);
                self.video_ram[off]
            }
            0x8000..=0x83FF => self.shared_ram[usize::from(addr & 0x03FF)],
            0x8400..=0x87FF => self.nvram[usize::from(addr & 0x03FF)],
            0x8C00..=0x8FFF => {
                if (addr & 1) == 0 {
                    self.data_firq = true;
                } else {
                    self.video_firq = false;
                }
                0xFF
            }
            0x9000..=0x93FF => self.palette_ram[usize::from(addr & 0x03FF)],
            0x9400..=0x97FF => {
                if (addr & 3) == 0 {
                    let off = (usize::from(self.videoram_addr[0]) << 8)
                        | usize::from(self.videoram_addr[1]);
                    self.video_ram[off]
                } else {
                    0xFF
                }
            }
            0x9800..=0x9BFF => self.scanline_latch,
            0x9C00..=0x9FFF => {
                if (addr & 1) == 1 {
                    let idx = usize::from(self.crtc_addr);
                    self.crtc_regs.get(idx).copied().unwrap_or(0)
                } else {
                    0xFF
                }
            }
            0xA000..=0xBFFF if self.variant.is_zookeep() => {
                let base = if self.video_bank != 0 { 0x10000 } else { 0x0A000 };
                let off = base + usize::from(addr - 0xA000);
                self.video_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xA000..=0xFFFF => self.video_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn video_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x7FFF => {
                let off = usize::from(addr) + (usize::from(self.videoram_addr[0] & 0x80) << 8);
                if self.variant.is_slither() {
                    self.video_ram[off] =
                        (self.video_ram[off] & !self.videoram_mask) | (val & self.videoram_mask);
                } else {
                    self.video_ram[off] = val;
                }
            }
            0x8000..=0x83FF => self.shared_ram[usize::from(addr & 0x03FF)] = val,
            0x8400..=0x87FF => self.nvram[usize::from(addr & 0x03FF)] = val,
            0x8800..=0x8BFF => {
                if self.variant.is_zookeep() && (addr & 1) == 1 {
                    self.video_bank = (val >> 2) & 1;
                }
                self.palette_bank = val & 3;
            }
            0x8C00..=0x8FFF => {
                if (addr & 1) == 0 {
                    self.data_firq = true;
                } else {
                    self.video_firq = false;
                }
            }
            0x9000..=0x93FF => {
                let idx = usize::from(addr & 0x03FF);
                self.palette_ram[idx] = val;
                self.palette_rgba[idx] = qix_r2g2b2i2_to_rgba(val);
            }
            0x9400..=0x97FF => match addr & 3 {
                0 => {
                    let off = (usize::from(self.videoram_addr[0]) << 8)
                        | usize::from(self.videoram_addr[1]);
                    if self.variant.is_slither() {
                        self.video_ram[off] = (self.video_ram[off] & !self.videoram_mask)
                            | (val & self.videoram_mask);
                    } else {
                        self.video_ram[off] = val;
                    }
                }
                1 if self.variant.is_slither() => self.videoram_mask = val,
                2 => self.videoram_addr[0] = val,
                3 => self.videoram_addr[1] = val,
                _ => {}
            },
            0x9C00..=0x9FFF => {
                if (addr & 1) == 0 {
                    self.crtc_addr = val & 0x1F;
                } else {
                    let idx = usize::from(self.crtc_addr);
                    if let Some(slot) = self.crtc_regs.get_mut(idx) {
                        *slot = val;
                    }
                }
            }
            _ => {}
        }
    }

    fn audio_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x2000..=0x3FFF => self.read_sndpia(2, addr),
            0x4000..=0x7FFF => self.read_sndpia(1, addr),
            0xD000..=0xFFFF => self.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn audio_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x2000..=0x3FFF => self.write_sndpia(2, addr, val),
            0x4000..=0x7FFF => self.write_sndpia(1, addr, val),
            _ => {}
        }
    }

    /// Computes one stereo PCM sample from the MC6802 8-bit DAC and stereo volume attenuator.
    fn dac_stereo_sample(&mut self) -> (i16, i16) {
        // Exact 4-bit parallel resistor divider gains from audited MAME qix_a.cpp:
        // R_top = 10 kOhm, R_shunt = {22.25k, 10.25k, 5.85k, 3.55k} in parallel; 0 = full scale.
        const VOL_GAIN: [i32; 16] =
            [256, 177, 130, 105, 95, 81, 69, 62, 67, 60, 53, 49, 46, 43, 39, 37];
        // MAME qix_a.cpp: the DAC enters the mix as `data * 128 - 16384`.
        let centered = (i32::from(self.dac_value) - 128) * 128;
        let raw_l = (centered * VOL_GAIN[usize::from(self.vol_left & 0x0F)]) >> 8;
        let raw_r = (centered * VOL_GAIN[usize::from(self.vol_right & 0x0F)]) >> 8;
        // High-pass DC blocker matching the 1.5 kOhm / 1 uF output capacitor.
        self.dc_filter_l += (raw_l - self.dc_filter_l) >> 7;
        self.dc_filter_r += (raw_r - self.dc_filter_r) >> 7;
        let out_l =
            (raw_l - self.dc_filter_l).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
        let out_r =
            (raw_r - self.dc_filter_r).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
        (out_l, out_r)
    }

    fn render_scanline(&self, y: usize, fb: &mut Framebuffer) {
        if y >= SCREEN_HEIGHT {
            return;
        }
        let pal_base = usize::from(self.palette_bank & 3) << 8;
        let flip_xor = if self.flip_screen { 0xFFFFusize } else { 0 };
        let row_off = y << 8;
        let dst = fb.rgba_mut();
        let line_start = y * SCREEN_WIDTH * 4;
        for x in 0..SCREEN_WIDTH {
            let vram_idx = (row_off + x) ^ flip_xor;
            let pen = usize::from(self.video_ram[vram_idx]);
            let rgba = self.palette_rgba[pal_base + pen];
            let p = line_start + x * 4;
            dst[p..p + 4].copy_from_slice(&rgba);
        }
    }
}

impl Stateful for QixHw {
    fn state(&mut self, io: &mut StateIo) {
        self.shared_ram.state(io);
        self.main_ram.state(io);
        self.nvram.state(io);
        self.video_ram.state(io);
        self.palette_ram.state(io);
        if io.loading() {
            for i in 0..0x0400 {
                self.palette_rgba[i] = qix_r2g2b2i2_to_rgba(self.palette_ram[i]);
            }
        }
        self.videoram_addr.state(io);
        self.videoram_mask.state(io);
        self.scanline_latch.state(io);
        self.palette_bank.state(io);
        self.video_bank.state(io);
        self.flip_screen.state(io);
        self.crtc_addr.state(io);
        self.crtc_regs.state(io);
        self.data_firq.state(io);
        self.video_firq.state(io);
        for p in &mut self.pia {
            p.state(io);
        }
        for p in &mut self.sndpia {
            p.state(io);
        }
        self.mcu_porta_in.state(io);
        self.mcu_porta_out.state(io);
        self.coinctrl.state(io);
        self.mcu_irq.state(io);
        self.trak_x.state(io);
        self.trak_y.state(io);
        self.dac_value.state(io);
        self.vol_left.state(io);
        self.vol_right.state(io);
        self.dc_filter_l.state(io);
        self.dc_filter_r.state(io);
        self.sn[0].state(io);
        self.sn[1].state(io);
        self.sn_ctrl.state(io);
        self.sn_clock.state(io);
    }
}

struct DataBus<'a>(&'a mut QixHw);
impl Bus6809 for DataBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.data_read(addr)
    }
    fn write(&mut self, addr: u16, val: u8) {
        self.0.data_write(addr, val);
    }
}

struct VideoBus<'a>(&'a mut QixHw);
impl Bus6809 for VideoBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.video_read(addr)
    }
    fn write(&mut self, addr: u16, val: u8) {
        self.0.video_write(addr, val);
    }
}

struct AudioBus<'a>(&'a mut QixHw);
impl Bus6800 for AudioBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.audio_read(addr)
    }
    fn write(&mut self, addr: u16, val: u8) {
        self.0.audio_write(addr, val);
    }
}

struct McuBus<'a>(&'a mut QixHw);
impl Bus6805 for McuBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.mcu_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
    }

    fn read_port(&mut self, port: u8, _at: u64) -> u8 {
        match port {
            port6805::A => self.0.mcu_porta_in,
            port6805::B => (self.0.port_coin & 0x0F) | ((self.0.port_coin & 0x80) >> 3),
            port6805::C => (self.0.coinctrl & 0x08) | ((self.0.port_coin & 0x70) >> 4),
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _ddr: u8, _at: u64) {
        if port == port6805::A {
            self.0.mcu_porta_out = value;
        }
    }

    fn irq(&mut self, _at: u64) -> bool {
        self.0.mcu_irq
    }
}

/// Complete Taito Qix arcade board driver.
pub struct QixDriver {
    desc: &'static RomSetDesc,
    data_cpu: Cpu6809,
    video_cpu: Cpu6809,
    audio_cpu: Cpu6800,
    mcu_cpu: Cpu6805,
    hw: QixHw,
    fb: Framebuffer,
    mixer: AudioMixer,
    dac_buf: Vec<i16>,
    cpu_speed_pct: u32,
}

impl QixDriver {
    /// Creates a new Taito Qix board instance from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`, `videocpu`) are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let hw = QixHw::new(rom_set)?;
        let mut drv = Self {
            desc: rom_set.desc,
            data_cpu: Cpu6809::new(),
            video_cpu: Cpu6809::new(),
            audio_cpu: Cpu6800::new(Variant6800::M6802),
            mcu_cpu: Cpu6805::new(Model6805::Mc68705P3),
            hw,
            fb: Framebuffer::new(SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            dac_buf: Vec::with_capacity(SAMPLES_PER_FRAME * 2),
            cpu_speed_pct: config.cpu_speed_percent.clamp(25, 400),
        };
        drv.reset();
        drv.init_factory_cmos();
        Ok(drv)
    }

    /// Runs a one-time deterministic headless power-on cycle when CMOS NVRAM is blank so
    /// Qix-board ROMs (Qix, Zoo Keeper, etc.) write their own factory defaults and exit
    /// first-time operator setup screens (`LANGUAGE SELECTION`, `LOCATION NAME`), then
    /// power-cycles (`reset()`) while preserving the initialized CMOS.
    fn init_factory_cmos(&mut self) {
        if self.hw.nvram.iter().any(|&b| b != 0) {
            return;
        }
        let blank = FrameInput::default();
        // Quick probe: synthetic test ROMs do not program the MC6845 CRTC.
        // Slither programs the CRTC after initial RAM test (~30-60 frames), so wait 64 frames.
        for _ in 0..64 {
            self.step_frame(&blank, false, false);
        }
        if self.hw.crtc_regs.iter().all(|&r| r == 0) {
            self.reset();
            return;
        }

        if self.hw.variant.is_slither() {
            // Slither POST takes ~260 frames before showing the blank-CMOS menu:
            // P1 START recalls defaults, P2 START saves updates, BTN1/BTN2 exits.
            for _ in 64..300 {
                self.step_frame(&blank, false, false);
            }
            let mut p1_start = FrameInput::default();
            p1_start.pads[0] = ArcadePad(ArcadePad::START);
            let mut p2_start = FrameInput::default();
            p2_start.pads[1] = ArcadePad(ArcadePad::START);
            let mut exit_btn = FrameInput::default();
            exit_btn.pads[0] = ArcadePad(ArcadePad::BTN1 | ArcadePad::BTN2);
            for _ in 0..10 {
                self.step_frame(&p1_start, false, false);
            }
            for _ in 0..20 {
                self.step_frame(&blank, false, false);
            }
            for _ in 0..10 {
                self.step_frame(&p2_start, false, false);
            }
            for _ in 0..20 {
                self.step_frame(&blank, false, false);
            }
            for _ in 0..10 {
                self.step_frame(&exit_btn, false, false);
            }
            for _ in 0..30 {
                self.step_frame(&blank, false, false);
            }
        } else if self.hw.variant.is_zookeep() {
            // Zoo Keeper writes factory defaults ($55AA at $8645-$8646 + checksum at $8700)
            // automatically during its first blank-CMOS boot before displaying LOCATION NAME.
            for _ in 64..120 {
                self.step_frame(&blank, false, false);
                if self.hw.nvram[0x245] == 0x55 && self.hw.nvram[0x246] == 0xAA {
                    break;
                }
            }
            for _ in 0..16 {
                self.step_frame(&blank, false, false);
            }
        } else {
            // Qix / MCU boards: wait for boot POST / initial setup screen (~120 frames),
            // then pulse Test Advance (PIA0 PB0 active low) until valid CMOS is written.
            for _ in 64..120 {
                self.step_frame(&blank, false, false);
            }
            let advance = FrameInput { service_active: true, ..Default::default() };
            for _ in 0..8 {
                // Qix CMOS valid signature $55 $AA at $86A9-$86AA (nvram[0x2A9..=0x2AA]).
                if self.hw.nvram[0x2A9] == 0x55 && self.hw.nvram[0x2AA] == 0xAA {
                    break;
                }
                for _ in 0..6 {
                    self.step_frame(&advance, false, false);
                }
                for _ in 0..40 {
                    self.step_frame(&blank, false, false);
                }
            }
        }
        // Power-cycle the board while preserving the newly initialized CMOS NVRAM.
        self.reset();
    }

    fn sync_irqs(&mut self) {
        self.data_cpu.set_irq(self.hw.sndpia[0].irq_any());
        self.data_cpu.set_firq(self.hw.data_firq);
        self.video_cpu.set_firq(self.hw.video_firq);
        if !self.hw.variant.is_slither() {
            self.audio_cpu.set_irq(self.hw.sndpia[1].irq_any());
        }
        if self.hw.has_mcu_rom {
            self.mcu_cpu.set_irq(self.hw.mcu_irq);
        }
    }
}

impl ArcadeDriver for QixDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.hw.variant.is_slither() {
            "Dual MC6809E @ 1.33 MHz + 2x SN76489 + 256x240 8bpp bitmap".to_owned()
        } else if self.hw.has_mcu_rom {
            "Dual MC6809E @ 1.25 MHz + MC6802 Audio + MC68705P3 MCU + 256x240 8bpp bitmap"
                .to_owned()
        } else {
            "Dual MC6809E @ 1.25 MHz + MC6802 Audio + 8-bit Stereo DAC + 256x240 8bpp bitmap"
                .to_owned()
        }
    }

    fn reset(&mut self) {
        self.hw.reset_volatile();
        self.mixer.reset();
        self.data_cpu = Cpu6809::new();
        self.video_cpu = Cpu6809::new();
        self.audio_cpu = Cpu6800::new(Variant6800::M6802);
        self.mcu_cpu = Cpu6805::new(Model6805::Mc68705P3);
        {
            let mut bus = DataBus(&mut self.hw);
            self.data_cpu.reset(&mut bus);
        }
        {
            let mut bus = VideoBus(&mut self.hw);
            self.video_cpu.reset(&mut bus);
        }
        if !self.hw.variant.is_slither() && !self.hw.audio_rom.is_empty() {
            let mut bus = AudioBus(&mut self.hw);
            self.audio_cpu.reset(&mut bus);
        }
        if self.hw.has_mcu_rom {
            let mut bus = McuBus(&mut self.hw);
            self.mcu_cpu.reset(&mut bus);
        }
        self.sync_irqs();
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_pct = config.cpu_speed_percent.clamp(25, 400);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.update_inputs(input);
        self.dac_buf.clear();

        let base_main =
            if self.hw.variant.is_slither() { MAIN_CYCLES_SLITHER } else { MAIN_CYCLES_STD };
        let main_frame_cycles =
            ((u64::from(base_main) * u64::from(self.cpu_speed_pct)) / 100).max(1000) as u32;
        let total_slices = (TOTAL_SCANLINES * SLICES_PER_LINE) as u32;
        let mut main_acc = 0u32;
        let mut audio_acc = 0u32;
        let mut mcu_acc = 0u32;
        let mut sample_acc = 0u32;

        // Slither SN76489 clock: 21.3 MHz / 16 = 1,331,250 Hz -> 22,188 cycles per frame.
        let sn_step = MAIN_CYCLES_SLITHER as u64 / u64::from(total_slices);

        for line in 0..TOTAL_SCANLINES {
            // Update scanline latch at the start of each visible line.
            if line < 256 {
                self.hw.scanline_latch = line as u8;
            }
            // VSYNC pulse into sndpia[0] CB1 at VBlank start (line 240..256).
            let vsync = (240..256).contains(&line);
            let _ = self.hw.sndpia[0].set_cb1(vsync);

            for _ in 0..SLICES_PER_LINE {
                main_acc += main_frame_cycles;
                let m_budget = main_acc / total_slices;
                main_acc %= total_slices;

                // Interleave Data, Video, and (when present) MC68705P3 MCU closely.
                // Audited MAME qix_m.cpp boosts interleave on MCU IRQ because Data CPU
                // expects rapid port A handshake responses from the 68705.
                let mut d_spent = 0u32;
                let mut v_spent = 0u32;
                let u_budget = if self.hw.has_mcu_rom {
                    mcu_acc += MCU_CYCLES_PER_FRAME;
                    let b = mcu_acc / total_slices;
                    mcu_acc %= total_slices;
                    b
                } else {
                    0
                };
                let mut u_spent = 0u32;
                while d_spent < m_budget || v_spent < m_budget || u_spent < u_budget {
                    self.sync_irqs();
                    if d_spent <= v_spent && d_spent < m_budget {
                        let mut bus = DataBus(&mut self.hw);
                        d_spent += self.data_cpu.step(&mut bus);
                        if self.hw.has_mcu_rom && self.hw.mcu_irq && u_spent < u_budget {
                            self.sync_irqs();
                            let before = self.mcu_cpu.cycles();
                            let target = before + u64::from(u_budget - u_spent).min(8);
                            let mut mbus = McuBus(&mut self.hw);
                            self.mcu_cpu.run(&mut mbus, target);
                            u_spent += (self.mcu_cpu.cycles() - before) as u32;
                        }
                    } else if v_spent < m_budget {
                        let mut bus = VideoBus(&mut self.hw);
                        v_spent += self.video_cpu.step(&mut bus);
                    } else if u_spent < u_budget {
                        let before = self.mcu_cpu.cycles();
                        let target = before + u64::from(u_budget - u_spent);
                        let mut mbus = McuBus(&mut self.hw);
                        self.mcu_cpu.run(&mut mbus, target);
                        u_spent = u_budget;
                    }
                }

                // Step Audio MC6802 or SN76489 clock.
                if self.hw.variant.is_slither() {
                    self.hw.sn_clock = self.hw.sn_clock.wrapping_add(sn_step);
                } else if !self.hw.audio_rom.is_empty() {
                    audio_acc += AUDIO_CYCLES_PER_FRAME;
                    let a_budget = audio_acc / total_slices;
                    audio_acc %= total_slices;
                    let mut a_spent = 0u32;
                    while a_spent < a_budget {
                        self.sync_irqs();
                        let mut bus = AudioBus(&mut self.hw);
                        a_spent += self.audio_cpu.step(&mut bus);
                    }
                }

                // Sample DAC audio evenly across the frame.
                if render_audio && !self.hw.variant.is_slither() {
                    sample_acc += SAMPLES_PER_FRAME as u32;
                    while sample_acc >= total_slices {
                        sample_acc -= total_slices;
                        let (l, r) = self.hw.dac_stereo_sample();
                        self.dac_buf.push(l);
                        self.dac_buf.push(r);
                    }
                }
            }

            if render_video && line < SCREEN_HEIGHT {
                self.hw.render_scanline(line, &mut self.fb);
            }
        }

        if render_audio {
            self.mixer.begin_frame(SAMPLES_PER_FRAME);
            if self.hw.variant.is_slither() {
                self.hw.sn[0].run_to(self.hw.sn_clock);
                self.hw.sn[1].run_to(self.hw.sn_clock);
                self.mixer.mix_resampled_stereo(self.hw.sn[0].samples(), route(0.50, SN76489));
                self.mixer.mix_resampled_stereo(self.hw.sn[1].samples(), route(0.50, SN76489));
                self.hw.sn[0].clear();
                self.hw.sn[1].clear();
            } else {
                while self.dac_buf.len() < SAMPLES_PER_FRAME * 2 {
                    let (l, r) = self.hw.dac_stereo_sample();
                    self.dac_buf.push(l);
                    self.dac_buf.push(r);
                }
                self.mixer.mix_stereo(&self.dac_buf, 215);
            }
            self.mixer.finish_frame(false);
        } else if self.hw.variant.is_slither() {
            self.hw.sn[0].run_to(self.hw.sn_clock);
            self.hw.sn[1].run_to(self.hw.sn_clock);
            self.hw.sn[0].clear();
            self.hw.sn[1].clear();
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.hw.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let len = data.len().min(self.hw.nvram.len());
        self.hw.nvram[..len].copy_from_slice(&data[..len]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.shared_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"QIX!", 1, |io, _| {
            self.data_cpu.state(io);
            self.video_cpu.state(io);
            self.audio_cpu.state(io);
            self.mcu_cpu.state(io);
            self.hw.state(io);
            self.mixer.state(io);
        });
    }
}

/// Constructs a Taito Qix board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing or invalid.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(QixDriver::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::taito::classic_mod::qix_roms;
    use cab_rom::{EmptyRomSource, build_stored_zip, load_rom_set};

    #[test]
    fn qix_rom_catalog_contains_all_parents() {
        for expected in ["qix", "slither", "zookeep", "sdungeon", "elecyoyo", "kram", "complexx"] {
            assert!(
                qix_roms::ROM_SETS.iter().any(|d| d.shortname == expected),
                "missing Qix parent {expected}"
            );
        }
        assert_eq!(qix_roms::ROM_SETS.len(), 17);
    }

    #[test]
    fn qix_synthetic_boot_and_savestate_determinism() {
        // Build a synthetic Qix ROM set whose Video CPU writes palette + video pixels and loops.
        let mut main_rom = vec![0x12u8; 0x10000]; // NOP
        // Reset vector -> $F000: BRA -2
        main_rom[0xF000] = 0x20;
        main_rom[0xF001] = 0xFE;
        main_rom[0xFFFE] = 0xF0;
        main_rom[0xFFFF] = 0x00;

        let mut video_rom = vec![0x12u8; 0x10000];
        // $F000: LDA #$FF ; STA $9001 ; LDA #$01 ; STA $0000 ; BRA -2
        video_rom[0xF000..0xF00C].copy_from_slice(&[
            0x86, 0xFF, 0xB7, 0x90, 0x01, 0x86, 0x01, 0xB7, 0x00, 0x00, 0x20, 0xFE,
        ]);
        video_rom[0xFFFE] = 0xF0;
        video_rom[0xFFFF] = 0x00;

        let mut audio_rom = vec![0x01u8; 0x10000]; // 6800 NOP
        audio_rom[0xF800] = 0x20;
        audio_rom[0xF801] = 0xFE;
        audio_rom[0xFFFE] = 0xF8;
        audio_rom[0xFFFF] = 0x00;

        let mut files: Vec<(&str, &[u8])> = Vec::new();
        for reg in qix_roms::QIX_DESC.regions {
            let src = match reg.name {
                "maincpu" => &main_rom[..],
                "videocpu" => &video_rom[..],
                "audiocpu" => &audio_rom[..],
                _ => continue,
            };
            for e in reg.entries {
                files.push((e.name, &src[e.offset..e.offset + e.size]));
            }
        }
        let zip = build_stored_zip(&files);
        let loaded = load_rom_set(&qix_roms::QIX_DESC, &zip, &EmptyRomSource).unwrap();
        let mut drv = QixDriver::new(&loaded, &DriverConfig::default()).unwrap();

        let input = FrameInput::default();
        drv.step_frame(&input, true, true);
        assert_eq!(&drv.video_frame().rgba[0..4], &[0xFF, 0xFF, 0xFF, 0xFF]);

        let mut saver = StateIo::save();
        drv.state(&mut saver);
        assert!(saver.failed().is_none());
        let saved = saver.into_bytes();
        drv.step_frame(&input, true, true);
        let after_ref = drv.video_frame().rgba.to_vec();

        let mut loader = StateIo::load(saved);
        drv.state(&mut loader);
        assert!(loader.failed().is_none());
        drv.step_frame(&input, true, true);
        assert_eq!(drv.video_frame().rgba, after_ref.as_slice());
    }

    #[test]
    fn qix_sndpia_ca2_ca1_handshake_propagates_both_edges() {
        let mut pia0 = Pia6821::new(false, 0xFF);
        let mut pia1 = Pia6821::new(false, 0x00);
        pia0.ca1 = true;
        pia1.ca1 = true;
        // Configure pia0 for manual CA2 output and pia1 for falling-edge CA1 IRQ + handshake CA2.
        let _ = pia0.write(1, 0x3C); // CA2 high, data reg selected
        let _ = pia1.write(1, 0x25); // CA1 falling edge IRQ enabled, CA2 handshake on read

        // First falling edge on pia0 CA2 -> triggers pia1 irq_a1.
        let (_, _, ca2, _) = pia0.write(1, 0x34);
        assert_eq!(ca2, PiaEdge::Set(false));
        let _ = pia1.set_ca1(false);
        assert!(pia1.irqa_active());

        // pia1 reads Port A -> clears irq_a1 and drops pia1 CA2 low -> pia0 CA1 sees falling edge.
        let _ = pia0.write(1, 0x3D); // enable pia0 CA1 falling-edge IRQ + CA2 high
        let _ = pia1.set_ca1(true);
        let (_, ca2_ack) = pia1.read(0, 0x42, 0xFF);
        assert_eq!(ca2_ack, PiaEdge::Set(false));
        let _ = pia0.set_ca1(false);
        assert!(pia0.irqa_active());

        // Second falling edge on pia0 CA2 -> restores pia1 CA2 high AND propagates to pia0 CA1!
        let _ = pia0.read(0, 0x00, 0xFF);
        let _ = pia0.write(1, 0x35);
        let back = pia1.set_ca1(false);
        assert_eq!(back, PiaEdge::Set(true));
        let _ = pia0.set_ca1(true);
        assert!(pia0.ca1);
    }

    #[test]
    fn qix_slither_sn_ctrl_accepts_first_and_subsequent_cb2_edges() {
        let mut pia = Pia6821::new(true, 0xFF);
        pia.cb1 = true;
        // Configure DDRB = 0xFF (output), then select Port B data with CB2 handshake mode (0x24).
        let _ = pia.write(3, 0x00);
        let _ = pia.write(2, 0xFF);
        let _ = pia.write(3, 0x24);
        let mut sn_ctrl = true;

        for byte in [0x9Fu8, 0xBFu8, 0xDFu8] {
            let (_, wb, _, cb2) = pia.write(2, byte);
            assert!(wb);
            assert_eq!(cb2, PiaEdge::Set(false));
            assert!(sn_ctrl, "sn_ctrl must track cb2_out high before each falling edge");
            let _ = pia.set_cb1(false);
            let _ = pia.set_cb1(true);
            sn_ctrl = pia.cb2_out;
            assert!(sn_ctrl, "CB1 active edge in handshake mode restores cb2_out high");
        }
    }

    #[test]
    fn qix_local_rom_boots_past_language_selection_with_audio() {
        let Ok(dir) = std::env::var("CABEMU_TEST_ROMS") else {
            eprintln!(
                "skipping qix_local_rom_boots_past_language_selection_with_audio: set CABEMU_TEST_ROMS"
            );
            return;
        };
        let path = std::path::Path::new(&dir).join("qix.zip");
        let Ok(bytes) = std::fs::read(&path) else {
            eprintln!("skipping qix: not found at {}", path.display());
            return;
        };
        let loaded = load_rom_set(&qix_roms::QIX_DESC, &bytes, &EmptyRomSource).unwrap();
        let mut drv = QixDriver::new(&loaded, &DriverConfig::default()).unwrap();
        assert_eq!(
            (drv.hw.nvram[0x2A9], drv.hw.nvram[0x2AA]),
            (0x55, 0xAA),
            "Qix factory CMOS signature $55AA must be initialized on blank NVRAM boot"
        );
        let blank = FrameInput::default();
        let mut coin = FrameInput::default();
        coin.pads[0] = ArcadePad(ArcadePad::COIN);
        let mut start = FrameInput::default();
        start.pads[0] = ArcadePad(ArcadePad::START);
        let mut play = FrameInput::default();
        play.pads[0] = ArcadePad(ArcadePad::RIGHT | ArcadePad::BTN1);

        let mut peak = 0i32;
        for f in 0..600 {
            let inp = if (240..248).contains(&f) {
                &coin
            } else if (280..288).contains(&f) {
                &start
            } else if f >= 320 && (f / 20) % 2 == 0 {
                &play
            } else {
                &blank
            };
            drv.step_frame(inp, f == 599, f >= 240);
            if f >= 240 {
                for &s in drv.audio_samples() {
                    peak = peak.max(i32::from(s).abs());
                }
            }
        }
        let fb_nz = drv
            .video_frame()
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[0] > 4 || p[1] > 4 || p[2] > 4)
            .count();
        assert!(fb_nz > 1000, "expected active Qix gameplay screen, got fb_nz={fb_nz}");
        assert!(peak > 1000, "expected active Qix MC6802 DAC audio, got peak={peak}");
    }
}
