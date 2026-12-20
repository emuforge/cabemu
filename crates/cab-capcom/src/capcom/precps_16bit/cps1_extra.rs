//! Remaining Capcom CPS-1 / CPS Changer sets (`cps1.cpp`: `sf2stt`, `sf2amf`, `wofch`,
//! `sfach`, `sfzch`, `sfzbch`) and Ken Sei Mogura (`kenseim.cpp`: `kenseim`).
//!
//! Reuses `crate::cps1::{video, config, kabuki, qsound, eeprom}` cleanly while
//! adding the CPS Changer controller mapping, the `SFZ63B` and `KNM10B` B-board
//! GFX mappers, and the Toshiba TMPZ84C011 + Fujitsu MB89363B whack-a-mole drive
//! board for *Ken Sei Mogura*.
//!
//! Derived from audited MAME `mame0289` (`src/mame/capcom/cps1.cpp`, `cps1_v.cpp`,
//! `kenseim.cpp`, `src/devices/cpu/z80/tmpz84c011.cpp`, BSD-3-Clause).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::cps1::config::{
    BoardVariant, CpsBProfile, GameConfig, GfxMapper, GfxRange, InputLayout, KabukiKey,
    SpecialInit, find_game_config, gfx_type,
};
use crate::cps1::eeprom::Eeprom93c46;
use crate::cps1::kabuki::KabukiTables;
use crate::cps1::qsound::{QSOUND_CLOCKS_PER_SAMPLE, QSOUND_MASTER_CLOCK_HZ, QSoundHle};
use crate::cps1::video::{Cps1Video, SCREEN_HEIGHT, SCREEN_WIDTH, decode_gfx_chunky};

use super::manifests::find_rom_layout;
use super::rom_unpack::{require_unpacked, unpack_named, unpack_named_with};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver ID for the 6 remaining CPS-1 / CPS Changer sets.
pub const EXTRA_DRIVER_ID: &str = "cps1_extra";
/// Driver ID for Ken Sei Mogura (`kenseim`).
pub const KENSEIM_DRIVER_ID: &str = "kenseim";

const MASTER_CLOCK_HZ: u64 = 16_000_000;
const SCANLINES_PER_FRAME: u32 = 262;
const VBLANK_SCANLINE: u32 = 240;
const MASTER_CYCLES_PER_LINE: u64 = 1024;
const MASTER_CYCLES_PER_FRAME: u64 = (SCANLINES_PER_FRAME as u64) * MASTER_CYCLES_PER_LINE;
const STD_Z80_CLOCK_HZ: u64 = 3_579_545;
const QSOUND_Z80_CLOCK_HZ: u64 = 8_000_000;
const QSOUND_IRQ_PERIOD: u64 = 32_000;
const OKI_CLOCK_HZ: u64 = 1_000_000;
const KENSEIM_Z80_CLOCK_HZ: u64 = 8_000_000;

/// Registry constructor for the 6 remaining CPS-1 / CPS Changer sets.
///
/// # Errors
/// Returns an error if required ROM regions cannot be unpacked.
pub fn create_extra_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Cps1ExtraBoard::new(rom_set, config)?))
}

/// Registry constructor for Ken Sei Mogura (`kenseim`).
///
/// # Errors
/// Returns an error if required ROM regions cannot be unpacked.
pub fn create_kenseim_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Cps1ExtraBoard::new(rom_set, config)?))
}

const CPS_B_21_DEF: CpsBProfile = CpsBProfile {
    cpsb_addr: 0x32,
    cpsb_value: -1,
    mult_factor1: 0x00,
    mult_factor2: 0x02,
    mult_result_lo: 0x04,
    mult_result_hi: 0x06,
    layer_control: 0x26,
    priority: [0x28, 0x2A, 0x2C, 0x2E],
    palette_control: 0x30,
    layer_enable_mask: [0x02, 0x04, 0x08, 0x30, 0x30],
};

const ALL_LAYERS: u8 =
    gfx_type::SPRITES | gfx_type::SCROLL1 | gfx_type::SCROLL2 | gfx_type::SCROLL3;

static SFZ63B_RANGES: &[GfxRange] = &[
    GfxRange { layer_mask: ALL_LAYERS, start: 0x00000, end: 0x07FFF, bank: 0 },
    GfxRange { layer_mask: ALL_LAYERS, start: 0x08000, end: 0x0FFFF, bank: 1 },
    GfxRange { layer_mask: ALL_LAYERS, start: 0x10000, end: 0x17FFF, bank: 2 },
    GfxRange { layer_mask: ALL_LAYERS, start: 0x18000, end: 0x1FFFF, bank: 3 },
];

const MAPPER_SFZ63B: GfxMapper =
    GfxMapper { bank_sizes: [0x8000, 0x8000, 0x8000, 0x8000], ranges: SFZ63B_RANGES };

static KNM10B_RANGES: &[GfxRange] = &[
    GfxRange { layer_mask: gfx_type::SPRITES, start: 0x00000, end: 0x07FFF, bank: 0 },
    GfxRange { layer_mask: gfx_type::SPRITES, start: 0x08000, end: 0x0FFFF, bank: 1 },
    GfxRange { layer_mask: gfx_type::SPRITES, start: 0x10000, end: 0x10FFF, bank: 2 },
    GfxRange { layer_mask: gfx_type::SCROLL2, start: 0x04000, end: 0x07FFF, bank: 2 },
    GfxRange { layer_mask: gfx_type::SCROLL1, start: 0x01000, end: 0x01FFF, bank: 2 },
    GfxRange { layer_mask: gfx_type::SCROLL3, start: 0x02000, end: 0x03FFF, bank: 2 },
];

const MAPPER_KNM10B: GfxMapper =
    GfxMapper { bank_sizes: [0x8000, 0x8000, 0x8000, 0], ranges: KNM10B_RANGES };

fn build_game_config(shortname: &str) -> GameConfig {
    match shortname {
        "sf2stt" => {
            let base = find_game_config("sf2").expect("sf2 config");
            GameConfig {
                shortname: "sf2stt",
                variant: BoardVariant::Std10MHz,
                cpsb: base.cpsb,
                mapper: base.mapper,
                in2_addr: 0x36,
                in3_addr: 0,
                out2_addr: 0,
                bootleg_kludge: 0x41,
                kabuki: KabukiKey::None,
                input_layout: InputLayout::Fight6B,
                default_dsw: [0xFF, 0xFC, 0xDF],
                special: SpecialInit::None,
            }
        }
        "sf2amf" => {
            let base = find_game_config("sf2ce").expect("sf2ce config");
            GameConfig {
                shortname: "sf2amf",
                variant: BoardVariant::Std12MHz,
                cpsb: &CPS_B_21_DEF,
                mapper: base.mapper,
                in2_addr: 0x36,
                in3_addr: 0,
                out2_addr: 0,
                bootleg_kludge: 0x41,
                kabuki: KabukiKey::None,
                input_layout: InputLayout::Fight6B,
                default_dsw: [0xFF, 0xFC, 0xDF],
                special: SpecialInit::None,
            }
        }
        "wofch" => {
            let base = find_game_config("wof").expect("wof config");
            GameConfig {
                shortname: "wofch",
                variant: BoardVariant::QSound,
                cpsb: &CPS_B_21_DEF,
                mapper: base.mapper,
                in2_addr: 0,
                in3_addr: 0,
                out2_addr: 0,
                bootleg_kludge: 0,
                kabuki: KabukiKey::Wof,
                input_layout: InputLayout::Std2P,
                default_dsw: [0xFF, 0xFF, 0xFF],
                special: SpecialInit::None,
            }
        }
        "sfzch" | "sfach" | "sfzbch" => GameConfig {
            shortname: "sfzch",
            variant: BoardVariant::Std12MHz,
            cpsb: &CPS_B_21_DEF,
            mapper: &MAPPER_SFZ63B,
            in2_addr: 0,
            in3_addr: 0,
            out2_addr: 0,
            bootleg_kludge: 0,
            kabuki: KabukiKey::None,
            input_layout: InputLayout::Std2P,
            default_dsw: [0xFF, 0xFF, 0xFF],
            special: SpecialInit::None,
        },
        _ => GameConfig {
            shortname: "kenseim",
            variant: BoardVariant::Std12MHz,
            cpsb: &CPS_B_21_DEF,
            mapper: &MAPPER_KNM10B,
            in2_addr: 0,
            in3_addr: 0,
            out2_addr: 0,
            bootleg_kludge: 0,
            kabuki: KabukiKey::None,
            input_layout: InputLayout::Std2P,
            default_dsw: [0xFF, 0xFF, 0xDF],
            special: SpecialInit::None,
        },
    }
}

/// Minimal 4-channel Z80 CTC timer for TMPZ84C011 (`kenseim` drive board).
#[derive(Clone, Debug, Default)]
struct SimpleZ80Ctc {
    vector_base: u8,
    ctrl: [u8; 4],
    reload: [u8; 4],
    counter: [u8; 4],
    prescale: [u16; 4],
    await_tc: [bool; 4],
    irq_pending: [bool; 4],
}

impl SimpleZ80Ctc {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn write(&mut self, ch: usize, val: u8) {
        if self.await_tc[ch] {
            self.reload[ch] = val;
            self.counter[ch] = val;
            self.prescale[ch] = 0;
            self.await_tc[ch] = false;
            return;
        }
        if (val & 0x01) == 0 {
            if ch == 0 {
                self.vector_base = val & 0xF8;
            }
            return;
        }
        self.ctrl[ch] = val;
        if (val & 0x02) != 0 {
            self.irq_pending[ch] = false;
        }
        if (val & 0x04) != 0 {
            self.await_tc[ch] = true;
        }
    }

    fn read(&self, ch: usize) -> u8 {
        self.counter[ch]
    }

    fn step_clocks(&mut self, clocks: u32) {
        for ch in 0..4 {
            // Only advance timer mode channels that have been configured and not held in reset.
            let c = self.ctrl[ch];
            if (c & 0x01) == 0 || (c & 0x40) != 0 || self.await_tc[ch] {
                continue;
            }
            if (c & 0x02) != 0 && self.reload[ch] == 0 && self.counter[ch] == 0 {
                continue;
            }
            let presc_div: u32 = if (c & 0x20) != 0 { 256 } else { 16 };
            let total = u32::from(self.prescale[ch]) + clocks;
            let ticks = total / presc_div;
            self.prescale[ch] = (total % presc_div) as u16;
            for _ in 0..ticks {
                self.counter[ch] = self.counter[ch].wrapping_sub(1);
                if self.counter[ch] == 0 {
                    self.counter[ch] = self.reload[ch];
                    if (c & 0x80) != 0 {
                        self.irq_pending[ch] = true;
                    }
                }
            }
        }
    }

    fn any_irq(&self) -> bool {
        self.irq_pending.iter().any(|&p| p)
    }

    fn ack_vector(&mut self) -> u8 {
        for ch in 0..4 {
            if self.irq_pending[ch] {
                self.irq_pending[ch] = false;
                return self.vector_base | ((ch as u8) << 1);
            }
        }
        self.vector_base
    }
}

impl Stateful for SimpleZ80Ctc {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ZCTC", 1, |io, _| {
            self.vector_base.state(io);
            self.ctrl.state(io);
            self.reload.state(io);
            self.counter.state(io);
            self.prescale.state(io);
            self.await_tc.state(io);
            self.irq_pending.state(io);
        });
    }
}

/// Ken Sei Mogura TMPZ84C011 + MB89363B drive board state.
struct KenseimDriveState {
    rom: Vec<u8>,
    ram: Vec<u8>,
    ctc: SimpleZ80Ctc,
    pio_dir: [u8; 5],
    pio_latch: [u8; 5],
    ppi_out: [u8; 6],
    to_68k_cmd_low: u8,
    to_68k_cmd_d9: u8,
    to_68k_cmd_req: u8,
    to_68k_cmd_lvm: u8,
    from68k_ack: u8,
    from68k_st4: u8,
    from68k_st3: u8,
    from68k_st2: u8,
}

impl KenseimDriveState {
    fn new(rom: Vec<u8>) -> Self {
        Self {
            rom,
            ram: vec![0; 0x8000],
            ctc: SimpleZ80Ctc::default(),
            pio_dir: [0; 5],
            pio_latch: [0; 5],
            ppi_out: [0; 6],
            to_68k_cmd_low: 0,
            to_68k_cmd_d9: 0,
            to_68k_cmd_req: 0,
            to_68k_cmd_lvm: 0,
            from68k_ack: 0,
            from68k_st4: 0,
            from68k_st3: 0,
            from68k_st2: 0,
        }
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.ctc.reset();
        self.pio_dir = [0; 5];
        self.pio_latch = [0; 5];
        self.ppi_out = [0; 6];
        self.to_68k_cmd_low = 0;
        self.to_68k_cmd_d9 = 0;
        self.to_68k_cmd_req = 0;
        self.to_68k_cmd_lvm = 0;
        self.from68k_ack = 0;
        self.from68k_st4 = 0;
        self.from68k_st3 = 0;
        self.from68k_st2 = 0;
    }

    fn read_in0(&self) -> u8 {
        let mut v = 0xFFu8;
        if self.to_68k_cmd_d9 != 0 {
            v &= !0x04;
        }
        if self.to_68k_cmd_req != 0 {
            v &= !0x10;
        }
        if self.to_68k_cmd_lvm != 0 {
            v &= !0x20;
        }
        v
    }

    fn read_in1(&self) -> u16 {
        let lo = (self.to_68k_cmd_low & 0xF0) >> 4;
        let hi = self.to_68k_cmd_low & 0x0F;
        let mut v = 0xFFFFu16;
        v &= !u16::from(lo);
        v &= !(u16::from(hi) << 8);
        v
    }
}

impl Stateful for KenseimDriveState {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KDRV", 1, |io, _| {
            self.ram.state(io);
            self.ctc.state(io);
            self.pio_dir.state(io);
            self.pio_latch.state(io);
            self.ppi_out.state(io);
            self.to_68k_cmd_low.state(io);
            self.to_68k_cmd_d9.state(io);
            self.to_68k_cmd_req.state(io);
            self.to_68k_cmd_lvm.state(io);
            self.from68k_ack.state(io);
            self.from68k_st4.state(io);
            self.from68k_st3.state(io);
            self.from68k_st2.state(io);
        });
    }
}

struct KenseimDriveBus<'a> {
    drv: &'a mut KenseimDriveState,
    input: &'a FrameInput,
}

impl Z80Bus for KenseimDriveBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if address < 0x8000 {
            self.drv.rom.get(usize::from(address)).copied().unwrap_or(0xFF)
        } else {
            self.drv.ram[usize::from(address - 0x8000)]
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if address >= 0x8000 {
            self.drv.ram[usize::from(address - 0x8000)] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        match p {
            0x10..=0x13 => self.drv.ctc.read((p - 0x10) as usize),
            0x20..=0x22 => self.drv.ppi_out[(p - 0x20) as usize],
            0x24 => {
                // MOLEA: P1 buttons 1..6 active-high, bits 6..7 active-low (1).
                let p1 = self.input.pads[0];
                let mut v = 0xC0u8;
                if p1.has(ArcadePad::BTN1) {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::BTN2) {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::BTN3) {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::BTN4) {
                    v |= 0x08;
                }
                if p1.has(ArcadePad::BTN5) {
                    v |= 0x10;
                }
                if p1.has(ArcadePad::BTN6) {
                    v |= 0x20;
                }
                v
            }
            0x25 => {
                // MOLEB: P2 buttons 1..6 active-high, bits 6..7 active-low (1).
                let p2 = self.input.pads[1];
                let mut v = 0xC0u8;
                if p2.has(ArcadePad::BTN1) {
                    v |= 0x01;
                }
                if p2.has(ArcadePad::BTN2) {
                    v |= 0x02;
                }
                if p2.has(ArcadePad::BTN3) {
                    v |= 0x04;
                }
                if p2.has(ArcadePad::BTN4) {
                    v |= 0x08;
                }
                if p2.has(ArcadePad::BTN5) {
                    v |= 0x10;
                }
                if p2.has(ArcadePad::BTN6) {
                    v |= 0x20;
                }
                v
            }
            0x26 => self.drv.ppi_out[5],
            0x30 => {
                // Port D: bits 4..7 = ack, st2, st3, st4 from 68k.
                let ext = (self.drv.from68k_ack << 4)
                    | (self.drv.from68k_st2 << 5)
                    | (self.drv.from68k_st3 << 6)
                    | (self.drv.from68k_st4 << 7);
                (self.drv.pio_latch[3] & self.drv.pio_dir[3]) | (ext & !self.drv.pio_dir[3])
            }
            0x34 => self.drv.pio_dir[3],
            0x40 => self.drv.pio_latch[4],
            0x44 => self.drv.pio_dir[4],
            0x50 => 0xFF, // DSW1
            0x51 => {
                // DSW2 (bit 7 = service)
                if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
                    0x7F
                } else {
                    0xFF
                }
            }
            0x52 => {
                // CAB-IN: low nibble coin/start1/start2/service active-low.
                let p1 = self.input.pads[0];
                let p2 = self.input.pads[1];
                let mut ext = 0x0Fu8;
                if p1.has(ArcadePad::COIN) || p2.has(ArcadePad::COIN) {
                    ext &= !0x01;
                }
                if p1.has(ArcadePad::START) {
                    ext &= !0x02;
                }
                if p2.has(ArcadePad::START) {
                    ext &= !0x04;
                }
                if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                    ext &= !0x08;
                }
                (self.drv.pio_latch[2] & self.drv.pio_dir[2]) | (ext & !self.drv.pio_dir[2])
            }
            0x54 => self.drv.pio_dir[0],
            0x55 => self.drv.pio_dir[1],
            0x56 => self.drv.pio_dir[2],
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        match p {
            0x10..=0x13 => self.drv.ctc.write((p - 0x10) as usize, value),
            0x20..=0x22 => self.drv.ppi_out[(p - 0x20) as usize] = value,
            0x26 => self.drv.ppi_out[5] = value,
            0x30 => {
                self.drv.pio_latch[3] = value;
                self.drv.to_68k_cmd_d9 = value & 1;
                self.drv.to_68k_cmd_req = (value >> 1) & 1;
                self.drv.to_68k_cmd_lvm = (value >> 2) & 1;
            }
            0x34 => self.drv.pio_dir[3] = value,
            0x40 => {
                self.drv.pio_latch[4] = value;
                self.drv.to_68k_cmd_low = value;
            }
            0x44 => self.drv.pio_dir[4] = value,
            0x50 => self.drv.pio_latch[0] = value,
            0x51 => self.drv.pio_latch[1] = value,
            0x52 => self.drv.pio_latch[2] = value,
            0x54 => self.drv.pio_dir[0] = value,
            0x55 => self.drv.pio_dir[1] = value,
            0x56 => self.drv.pio_dir[2] = value,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.drv.ctc.any_irq()
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.drv.ctc.ack_vector()
    }
}

struct Cps1ExtraState {
    cfg: GameConfig,
    is_qsound: bool,
    is_changer: bool,
    is_kenseim: bool,
    has_eeprom: bool,

    main_rom: Vec<u8>,
    gfx_chunky: Vec<u8>,
    stars_rom: Option<Vec<u8>>,
    audio_rom: Vec<u8>,
    kabuki: Option<KabukiTables>,
    oki_rom: Vec<u8>,
    qsound_rom: Vec<u8>,

    main_ram: Vec<u8>,
    z80_ram: Vec<u8>,
    qsound_ram0: Vec<u8>,
    qsound_ram1: Vec<u8>,
    audio_bank: u8,
    sound_latch: [u8; 2],

    video: Cps1Video,
    ym2151: Ym2151,
    oki: Oki6295,
    qsound: QSoundHle,
    eeprom: Eeprom93c46,

    kenseim: Option<KenseimDriveState>,

    irq_ipl1: bool,
    master_cycle: u64,
    ym_cycle: u64,
    oki_master_cycle: u64,
    qsound_sample_count: u64,
    qsound_next_irq: u64,
    qsound_irq_pending: bool,
    render_audio_now: bool,
    ym_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    qsound_buf: Vec<i16>,

    input: FrameInput,
    driver_cfg: DriverConfig,
}

impl Cps1ExtraState {
    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.z80_ram.fill(0);
        self.qsound_ram0.fill(0);
        self.qsound_ram1.fill(0);
        self.audio_bank = 0;
        self.sound_latch = [0; 2];
        self.video.reset();
        self.ym2151.reset();
        self.oki.reset();
        self.oki.set_pin7(true);
        self.qsound.reset();
        self.eeprom.reset_bus();
        if let Some(ref mut k) = self.kenseim {
            k.reset();
        }
        self.irq_ipl1 = false;
        self.master_cycle = 0;
        self.ym_cycle = 0;
        self.oki_master_cycle = 0;
        self.qsound_sample_count = 0;
        self.qsound_next_irq = QSOUND_IRQ_PERIOD;
        self.qsound_irq_pending = false;
        self.ym_buf.clear();
        self.oki_buf.clear();
        self.qsound_buf.clear();
    }

    fn catch_up_ym2151(&mut self, z80_at: u64) {
        if self.is_qsound {
            return;
        }
        if self.render_audio_now {
            while self.ym_cycle + 64 <= z80_at {
                self.ym_cycle += 64;
                let (l, r) = self.ym2151.step_sample();
                let mono = ((i32::from(l) + i32::from(r)) >> 1) as i16;
                self.ym_buf.push(mono);
            }
        } else if z80_at >= self.ym_cycle + 64 {
            let steps = (z80_at - self.ym_cycle) / 64;
            self.ym_cycle += steps * 64;
            self.ym2151.step_timers_only(steps as u32);
        }
    }

    fn catch_up_oki(&mut self, target_master: u64) {
        if self.is_qsound {
            return;
        }
        let step_master =
            (MASTER_CLOCK_HZ / OKI_CLOCK_HZ) * u64::from(self.oki.clocks_per_sample());
        while self.oki_master_cycle + step_master <= target_master {
            self.oki_master_cycle += step_master;
            let sample = self.oki.step_sample(&self.oki_rom);
            if self.render_audio_now {
                self.oki_buf.push(sample);
            }
        }
    }

    fn catch_up_qsound(&mut self, z80_at: u64) {
        if !self.is_qsound {
            return;
        }
        let target = ((u128::from(z80_at) * u128::from(QSOUND_MASTER_CLOCK_HZ))
            / (u128::from(QSOUND_Z80_CLOCK_HZ) * u128::from(QSOUND_CLOCKS_PER_SAMPLE)))
            as u64;
        while self.qsound_sample_count < target {
            self.qsound_sample_count += 1;
            let (l, r) = self.qsound.step_sample(&self.qsound_rom);
            if self.render_audio_now {
                self.qsound_buf.push(l);
                self.qsound_buf.push(r);
            }
        }
    }

    fn update_qsound_irq(&mut self, z80_at: u64) {
        if self.is_qsound && z80_at >= self.qsound_next_irq {
            while self.qsound_next_irq <= z80_at {
                self.qsound_next_irq += QSOUND_IRQ_PERIOD;
            }
            self.qsound_irq_pending = true;
        }
    }

    fn read_in0(&self) -> u8 {
        if let Some(ref k) = self.kenseim {
            return k.read_in0();
        }
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if self.is_changer {
            if p1.has(ArcadePad::BTN5) {
                v &= !0x01;
            }
            if p2.has(ArcadePad::BTN5) {
                v &= !0x02;
            }
            if p1.has(ArcadePad::COIN) {
                v &= !0x04;
            }
            if p2.has(ArcadePad::COIN) {
                v &= !0x08;
            }
            if p1.has(ArcadePad::START) {
                v &= !0x10;
            }
            if p2.has(ArcadePad::START) {
                v &= !0x20;
            }
            if p1.has(ArcadePad::BTN6) {
                v &= !0x40;
            }
            if p2.has(ArcadePad::BTN6) {
                v &= !0x80;
            }
            return v;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
            v &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x10;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x20;
        }
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            v &= !0x40;
        }
        v
    }

    fn read_in1(&self) -> u16 {
        if let Some(ref k) = self.kenseim {
            return k.read_in1();
        }
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p1.has(ArcadePad::RIGHT) {
            v &= !0x0001;
        }
        if p1.has(ArcadePad::LEFT) {
            v &= !0x0002;
        }
        if p1.has(ArcadePad::DOWN) {
            v &= !0x0004;
        }
        if p1.has(ArcadePad::UP) {
            v &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            v &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            v &= !0x0020;
        }
        if p1.has(ArcadePad::BTN3) {
            v &= !0x0040;
        }
        if self.is_changer && p1.has(ArcadePad::BTN4) {
            v &= !0x0080;
        }
        if p2.has(ArcadePad::RIGHT) {
            v &= !0x0100;
        }
        if p2.has(ArcadePad::LEFT) {
            v &= !0x0200;
        }
        if p2.has(ArcadePad::DOWN) {
            v &= !0x0400;
        }
        if p2.has(ArcadePad::UP) {
            v &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            v &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            v &= !0x2000;
        }
        if p2.has(ArcadePad::BTN3) {
            v &= !0x4000;
        }
        if self.is_changer && p2.has(ArcadePad::BTN4) {
            v &= !0x8000;
        }
        v
    }

    fn read_in2(&self) -> u16 {
        if self.cfg.input_layout == InputLayout::Fight6B {
            let p1 = self.input.pads[0];
            let p2 = self.input.pads[1];
            let mut v = 0xFFu8;
            if p1.has(ArcadePad::BTN4) {
                v &= !0x01;
            }
            if p1.has(ArcadePad::BTN5) {
                v &= !0x02;
            }
            if p1.has(ArcadePad::BTN6) {
                v &= !0x04;
            }
            if p2.has(ArcadePad::BTN4) {
                v &= !0x10;
            }
            if p2.has(ArcadePad::BTN5) {
                v &= !0x20;
            }
            if p2.has(ArcadePad::BTN6) {
                v &= !0x40;
            }
            (u16::from(v) << 8) | u16::from(v)
        } else {
            0xFFFF
        }
    }

    fn read_dsw(&self, bank: usize) -> u8 {
        let mut v = self.cfg.default_dsw[bank];
        if bank == 0 && self.driver_cfg.dip_a != 0 {
            v ^= self.driver_cfg.dip_a;
        }
        if bank == 1 && self.driver_cfg.dip_b != 0 {
            v ^= self.driver_cfg.dip_b;
        }
        if bank == 1 && !self.is_qsound && !self.is_changer && !self.is_kenseim {
            let diff = match self.driver_cfg.difficulty {
                Difficulty::Default => None,
                Difficulty::Easiest => Some(0x07),
                Difficulty::Easy => Some(0x05),
                Difficulty::Normal => Some(0x04),
                Difficulty::Hard => Some(0x02),
                Difficulty::Hardest => Some(0x00),
            };
            if let Some(bits) = diff {
                v = (v & !0x07) | bits;
            }
        }
        if bank == 2 && self.driver_cfg.free_play && !self.is_qsound && !self.is_changer {
            v &= !0x04;
        }
        v
    }

    fn read_cps_b(&self, word_off: usize) -> u16 {
        let cpsb = self.cfg.cpsb;
        let byte_off = (word_off * 2) as i16;
        if cpsb.cpsb_addr >= 0 && byte_off == cpsb.cpsb_addr {
            return cpsb.cpsb_value as u16;
        }
        if cpsb.mult_result_lo >= 0 && byte_off == cpsb.mult_result_lo {
            let f1 = u32::from(self.video.cps_b_regs[(cpsb.mult_factor1 as usize) / 2]);
            let f2 = u32::from(self.video.cps_b_regs[(cpsb.mult_factor2 as usize) / 2]);
            return (f1.wrapping_mul(f2) & 0xFFFF) as u16;
        }
        if cpsb.mult_result_hi >= 0 && byte_off == cpsb.mult_result_hi {
            let f1 = u32::from(self.video.cps_b_regs[(cpsb.mult_factor1 as usize) / 2]);
            let f2 = u32::from(self.video.cps_b_regs[(cpsb.mult_factor2 as usize) / 2]);
            return (f1.wrapping_mul(f2) >> 16) as u16;
        }
        if self.cfg.in2_addr != 0 && word_off == usize::from(self.cfg.in2_addr / 2) {
            return self.read_in2();
        }
        0xFFFF
    }

    fn read_m68k_word(&self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        let rom_end = if self.is_qsound { 0x20_0000 } else { 0x40_0000 };
        if a < rom_end {
            let i = a as usize;
            if i + 1 < self.main_rom.len() {
                return u16::from_be_bytes([self.main_rom[i], self.main_rom[i + 1]]);
            }
            return 0xFFFF;
        }
        if (0x90_0000..=0x92_FFFF).contains(&a) {
            return self.video.gfxram[((a - 0x90_0000) / 2) as usize];
        }
        if a >= 0xFF_0000 {
            let i = (a - 0xFF_0000) as usize;
            return u16::from_be_bytes([self.main_ram[i], self.main_ram[i + 1]]);
        }
        if self.is_qsound {
            if (0xF1_8000..=0xF1_9FFF).contains(&a) {
                let off = ((a - 0xF1_8000) / 2) as usize;
                return 0xFF00 | u16::from(self.qsound_ram0[off & 0x0FFF]);
            }
            if a == 0xF1_C000 || a == 0xF1_C002 {
                return 0xFFFF;
            }
            if a == 0xF1_C006 {
                return u16::from(self.eeprom.output());
            }
            if (0xF1_E000..=0xF1_FFFF).contains(&a) {
                let off = ((a - 0xF1_E000) / 2) as usize;
                return 0xFF00 | u16::from(self.qsound_ram1[off & 0x0FFF]);
            }
        }
        match a {
            0x80_0000..=0x80_0006 => self.read_in1(),
            0x80_0018..=0x80_001E => {
                let off = ((a - 0x80_0018) / 2) as usize;
                let v = match off {
                    0 => self.read_in0(),
                    1..=3 => self.read_dsw(off - 1),
                    _ => 0xFF,
                };
                if (self.cfg.bootleg_kludge & 0x40) != 0 {
                    (u16::from(v) << 8) | u16::from(v)
                } else {
                    (u16::from(v) << 8) | 0x00FF
                }
            }
            0x80_0140..=0x80_017E => self.read_cps_b(((a - 0x80_0140) / 2) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_m68k_word(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        if (0x90_0000..=0x92_FFFF).contains(&a) {
            let idx = ((a - 0x90_0000) / 2) as usize;
            self.video.gfxram[idx] = (self.video.gfxram[idx] & !mask) | (val & mask);
            return;
        }
        if a >= 0xFF_0000 {
            let off = (a - 0xFF_0000) as usize;
            if (mask & 0xFF00) != 0 {
                self.main_ram[off] = (val >> 8) as u8;
            }
            if (mask & 0x00FF) != 0 {
                self.main_ram[off + 1] = val as u8;
            }
            return;
        }
        if self.is_qsound {
            if (0xF1_8000..=0xF1_9FFF).contains(&a) {
                if (mask & 0x00FF) != 0 {
                    let off = ((a - 0xF1_8000) / 2) as usize;
                    self.qsound_ram0[off & 0x0FFF] = val as u8;
                }
                return;
            }
            if a == 0xF1_C006 {
                if (mask & 0x00FF) != 0 {
                    let b = val as u8;
                    self.eeprom.wire((b & 0x80) != 0, (b & 0x40) != 0, (b & 0x01) != 0);
                }
                return;
            }
            if (0xF1_E000..=0xF1_FFFF).contains(&a) {
                if (mask & 0x00FF) != 0 {
                    let off = ((a - 0xF1_E000) / 2) as usize;
                    self.qsound_ram1[off & 0x0FFF] = val as u8;
                }
                return;
            }
        }
        match a {
            0x80_0030..=0x80_0036 => {
                if let Some(ref mut k) = self.kenseim
                    && (mask & 0xFF00) != 0
                {
                    k.from68k_ack = ((val >> 8) & 1) as u8;
                    k.from68k_st4 = ((val >> 9) & 1) as u8;
                    k.from68k_st2 = ((val >> 10) & 1) as u8;
                    k.from68k_st3 = ((val >> 11) & 1) as u8;
                }
            }
            0x80_0100..=0x80_013E => {
                let idx = ((a - 0x80_0100) / 2) as usize;
                let cur = self.video.cps_a_regs[idx];
                let merged = (cur & !mask) | (val & mask);
                let cfg = self.cfg;
                self.video.write_cps_a(idx, merged, &cfg);
            }
            0x80_0140..=0x80_017E => {
                let idx = ((a - 0x80_0140) / 2) as usize;
                let cur = self.video.cps_b_regs[idx];
                self.video.cps_b_regs[idx] = (cur & !mask) | (val & mask);
            }
            0x80_0180..=0x80_0186 if !self.is_qsound && (mask & 0x00FF) != 0 => {
                self.sound_latch[0] = val as u8;
            }
            0x80_0188..=0x80_018E if !self.is_qsound && (mask & 0x00FF) != 0 => {
                self.sound_latch[1] = val as u8;
            }
            _ => {}
        }
    }
}

struct ExtraM68kBus<'a>(&'a mut Cps1ExtraState);

impl M68kBus for ExtraM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.0.read_m68k_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_m68k_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.0.write_m68k_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.0.write_m68k_word(addr & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_m68k_word(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.irq_ipl1 { 2 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.irq_ipl1 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.0.irq_ipl1 = false;
        None
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        let rom_end = if self.0.is_qsound { 0x20_0000 } else { 0x40_0000 };
        a < rom_end || (0x90_0000..=0x92_FFFF).contains(&a) || a >= 0xFF_0000
    }
}

struct ExtraZ80Bus<'a> {
    st: &'a mut Cps1ExtraState,
    slice_master_cycle: u64,
}

impl Z80Bus for ExtraZ80Bus<'_> {
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        if address < 0x8000 {
            if let Some(ref kab) = self.st.kabuki {
                return kab.opcodes[usize::from(address)];
            }
            return self.st.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF);
        }
        self.read(address, at)
    }

    fn read(&mut self, address: u16, at: u64) -> u8 {
        if self.st.is_qsound {
            match address {
                0x0000..=0x7FFF => {
                    if let Some(ref kab) = self.st.kabuki {
                        kab.data[usize::from(address)]
                    } else {
                        self.st.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                    }
                }
                0x8000..=0xBFFF => {
                    let bank_off = 0x10000 + usize::from(self.st.audio_bank) * 0x4000;
                    let idx = bank_off + usize::from(address - 0x8000);
                    self.st.audio_rom.get(idx).copied().unwrap_or(0xFF)
                }
                0xC000..=0xCFFF => self.st.qsound_ram0[usize::from(address - 0xC000)],
                0xD007 => {
                    self.st.catch_up_qsound(at);
                    self.st.qsound.read_status()
                }
                0xF000..=0xFFFF => self.st.qsound_ram1[usize::from(address - 0xF000)],
                _ => 0xFF,
            }
        } else {
            match address {
                0x0000..=0x7FFF => {
                    self.st.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0x8000..=0xBFFF => {
                    let bank_off = 0x10000 + usize::from(self.st.audio_bank & 1) * 0x4000;
                    let idx = bank_off + usize::from(address - 0x8000);
                    self.st.audio_rom.get(idx).copied().unwrap_or(0xFF)
                }
                0xD000..=0xD7FF => self.st.z80_ram[usize::from(address - 0xD000)],
                0xF000..=0xF001 => {
                    self.st.catch_up_ym2151(at);
                    self.st.ym2151.read_port((address & 1) as u8)
                }
                0xF002 => {
                    self.st.catch_up_oki(self.slice_master_cycle);
                    self.st.oki.read_status()
                }
                0xF008 => self.st.sound_latch[0],
                0xF00A => self.st.sound_latch[1],
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        if self.st.is_qsound {
            match address {
                0xC000..=0xCFFF => self.st.qsound_ram0[usize::from(address - 0xC000)] = value,
                0xD000..=0xD002 => {
                    if address == 0xD002 {
                        self.st.catch_up_qsound(at);
                    }
                    self.st.qsound.write((address - 0xD000) as u8, value);
                }
                0xD003 => {
                    let mut bank = value & 0x0F;
                    if 0x10000 + usize::from(bank) * 0x4000 >= self.st.audio_rom.len() {
                        bank = 0;
                    }
                    self.st.audio_bank = bank;
                }
                0xF000..=0xFFFF => self.st.qsound_ram1[usize::from(address - 0xF000)] = value,
                _ => {}
            }
        } else {
            match address {
                0xD000..=0xD7FF => self.st.z80_ram[usize::from(address - 0xD000)] = value,
                0xF000..=0xF001 => {
                    self.st.catch_up_ym2151(at);
                    self.st.ym2151.write_port((address & 1) as u8, value);
                }
                0xF002 => {
                    self.st.catch_up_oki(self.slice_master_cycle);
                    self.st.oki.write(value, &self.st.oki_rom);
                }
                0xF004 => self.st.audio_bank = value & 1,
                0xF006 => {
                    self.st.catch_up_oki(self.slice_master_cycle);
                    self.st.oki.set_pin7((value & 1) != 0);
                }
                _ => {}
            }
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        if self.st.is_qsound {
            self.st.update_qsound_irq(at);
            self.st.qsound_irq_pending
        } else {
            self.st.catch_up_ym2151(at);
            self.st.ym2151.irq()
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.st.is_qsound {
            if self.st.qsound_irq_pending { at } else { self.st.qsound_next_irq }
        } else if self.st.ym2151.irq() {
            at
        } else {
            (at / 64 + 1) * 64
        }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        if self.st.is_qsound {
            self.st.qsound_irq_pending = false;
        }
        0xFF
    }
}

/// CPS-1 extended sets (`sf2stt`, `sf2amf`, `wofch`, `sfach`, `sfzch`, `sfzbch`) and `kenseim`.
pub struct Cps1ExtraBoard {
    desc: &'static RomSetDesc,
    m68k: M68kCpu,
    z80: Z80Cpu,
    gamecpu: Option<Z80Cpu>,
    state: Cps1ExtraState,
    fb: Framebuffer,
    mixer: AudioMixer,
    frame_count: u64,
    m68k_clock_hz: u64,
    z80_clock_hz: u64,
    cpu_speed_percent: u32,
    audio_sample_rem: u64,
}

impl Cps1ExtraBoard {
    /// Constructs a [`Cps1ExtraBoard`] from a validated [`LoadedRomSet`].
    ///
    /// # Errors
    /// Returns an error if required ROM regions cannot be unpacked.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let shortname = rom_set.desc.shortname;
        let cfg = build_game_config(shortname);
        let layout = find_rom_layout(shortname);

        let main_rom = require_unpacked(rom_set, layout, "maincpu")?;
        let gfx_raw = require_unpacked(rom_set, layout, "gfx")?;
        let stars_rom = unpack_named_with(rom_set, layout, "stars", |n| {
            if n == "gfx" { Some(gfx_raw.as_slice()) } else { None }
        });
        let audio_rom = unpack_named(rom_set, layout, "audiocpu").unwrap_or_default();
        let oki_rom = unpack_named(rom_set, layout, "oki").unwrap_or_default();
        let qsound_rom = unpack_named(rom_set, layout, "qsound").unwrap_or_default();
        let gamecpu_rom = unpack_named(rom_set, layout, "gamecpu");

        let is_qsound = cfg.variant == BoardVariant::QSound;
        let is_changer = matches!(shortname, "wofch" | "sfzch" | "sfach" | "sfzbch");
        let is_kenseim = shortname == "kenseim";
        let has_eeprom = is_qsound;

        let kabuki = crate::cps1::kabuki::decode_cps1(&audio_rom, cfg.kabuki);

        let m68k_clock_hz = match cfg.variant {
            BoardVariant::Std10MHz => 10_000_000,
            _ => 12_000_000,
        };
        let z80_clock_hz = if is_qsound { QSOUND_Z80_CLOCK_HZ } else { STD_Z80_CLOCK_HZ };

        let kenseim = if is_kenseim {
            Some(KenseimDriveState::new(gamecpu_rom.unwrap_or_default()))
        } else {
            None
        };
        let gamecpu = is_kenseim.then(Z80Cpu::new);

        let state = Cps1ExtraState {
            cfg,
            is_qsound,
            is_changer,
            is_kenseim,
            has_eeprom,
            main_rom,
            gfx_chunky: decode_gfx_chunky(&gfx_raw),
            stars_rom,
            audio_rom,
            kabuki,
            oki_rom,
            qsound_rom,
            main_ram: vec![0; 0x1_0000],
            z80_ram: vec![0; 0x0800],
            qsound_ram0: vec![0; 0x1000],
            qsound_ram1: vec![0; 0x1000],
            audio_bank: 0,
            sound_latch: [0; 2],
            video: Cps1Video::new(),
            ym2151: Ym2151::new(),
            oki: Oki6295::new(true),
            qsound: QSoundHle::new(),
            eeprom: Eeprom93c46::new(false),
            kenseim,
            irq_ipl1: false,
            master_cycle: 0,
            ym_cycle: 0,
            oki_master_cycle: 0,
            qsound_sample_count: 0,
            qsound_next_irq: QSOUND_IRQ_PERIOD,
            qsound_irq_pending: false,
            render_audio_now: true,
            ym_buf: Vec::with_capacity(1024),
            oki_buf: Vec::with_capacity(256),
            qsound_buf: Vec::with_capacity(1024),
            input: FrameInput::default(),
            driver_cfg: *config,
        };

        let mut board = Self {
            desc: rom_set.desc,
            m68k: M68kCpu::new(),
            z80: crate::z80::power_on(),
            gamecpu,
            state,
            fb: Framebuffer::new(SCREEN_WIDTH, SCREEN_HEIGHT),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
            m68k_clock_hz,
            z80_clock_hz,
            cpu_speed_percent: config.cpu_speed_percent.clamp(50, 400),
            audio_sample_rem: 0,
        };
        board.reset();
        Ok(board)
    }

    #[inline]
    fn target_m68k(&self, master: u64) -> u64 {
        let base =
            (u128::from(master) * u128::from(self.m68k_clock_hz)) / u128::from(MASTER_CLOCK_HZ);
        if self.cpu_speed_percent == 100 {
            base as u64
        } else {
            ((base * u128::from(self.cpu_speed_percent)) / 100) as u64
        }
    }

    #[inline]
    fn target_z80(&self, master: u64) -> u64 {
        ((u128::from(master) * u128::from(self.z80_clock_hz)) / u128::from(MASTER_CLOCK_HZ)) as u64
    }
}

impl ArcadeDriver for Cps1ExtraBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.state.is_kenseim {
            "CPS-1 12 MHz + Z80/YM2151/OKI6295 + TMPZ84C011 Drive Board (384x224)".to_owned()
        } else if self.state.is_qsound {
            "CPS Changer (MC68000 12 MHz + Kabuki Z80 8 MHz + QSound HLE, 384x224)".to_owned()
        } else if self.state.is_changer {
            "CPS Changer (MC68000 12 MHz + Z80 3.58 MHz + YM2151 + OKI6295, 384x224)".to_owned()
        } else {
            format!(
                "CPS-1 {} MHz + Z80 3.58 MHz + YM2151 + OKI6295 (384x224)",
                self.m68k_clock_hz / 1_000_000
            )
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio_now = render_audio;
        self.state.ym_buf.clear();
        self.state.oki_buf.clear();
        self.state.qsound_buf.clear();

        let sub_slices: u64 = if self.gamecpu.is_some() { 4 } else { 1 };
        let cyc_per_sub = MASTER_CYCLES_PER_LINE / sub_slices;

        for line in 0..SCANLINES_PER_FRAME {
            if line == VBLANK_SCANLINE {
                if render_video {
                    let cfg = self.state.cfg;
                    self.state.video.render_frame(
                        &mut self.fb,
                        &self.state.gfx_chunky,
                        self.state.stars_rom.as_deref(),
                        &cfg,
                        self.frame_count,
                    );
                }
                let cfg = self.state.cfg;
                self.state.video.latch_objram(&cfg);
                self.state.irq_ipl1 = true;
                self.m68k.invalidate_irq_cache();
            }

            for _ in 0..sub_slices {
                self.state.master_cycle += cyc_per_sub;
                let mc = self.state.master_cycle;
                let m68k_until = self.target_m68k(mc);
                let z80_until = self.target_z80(mc);

                {
                    let mut bus = ExtraM68kBus(&mut self.state);
                    self.m68k.run(&mut bus, m68k_until);
                }
                {
                    let mut zbus = ExtraZ80Bus { st: &mut self.state, slice_master_cycle: mc };
                    self.z80.run(&mut zbus, z80_until);
                }
                if let (Some(gcpu), Some(kdrv)) =
                    (self.gamecpu.as_mut(), self.state.kenseim.as_mut())
                {
                    let target = ((u128::from(mc) * u128::from(KENSEIM_Z80_CLOCK_HZ))
                        / u128::from(MASTER_CLOCK_HZ)) as u64;
                    let delta = target.saturating_sub(gcpu.cycles()) as u32;
                    kdrv.ctc.step_clocks(delta);
                    let mut kbus = KenseimDriveBus { drv: kdrv, input: &self.state.input };
                    gcpu.run(&mut kbus, target);
                }
            }
        }

        let z80_end = self.z80.cycles();
        let master_end = self.state.master_cycle;
        if self.state.is_qsound {
            self.state.catch_up_qsound(z80_end);
        } else {
            self.state.catch_up_ym2151(z80_end);
            self.state.catch_up_oki(master_end);
        }

        let num = u128::from(MASTER_CYCLES_PER_FRAME) * u128::from(DEFAULT_SAMPLE_RATE)
            + u128::from(self.audio_sample_rem);
        let out_frames = (num / u128::from(MASTER_CLOCK_HZ)) as usize;
        self.audio_sample_rem = (num % u128::from(MASTER_CLOCK_HZ)) as u64;

        self.mixer.begin_frame(out_frames);
        if render_audio {
            if self.state.is_qsound {
                super::gfx::mix_resampled_stereo_safe(
                    &mut self.mixer,
                    &mut self.state.qsound_buf,
                    256,
                );
            } else {
                super::gfx::mix_resampled_mono_safe(
                    &mut self.mixer,
                    &mut self.state.ym_buf,
                    route(0.35 * 2.0, YM2151),
                );
                super::gfx::mix_resampled_mono_safe(
                    &mut self.mixer,
                    &mut self.state.oki_buf,
                    route(0.30, MSM6295),
                );
            }
        }
        self.mixer.finish_frame(false);
        self.frame_count += 1;
    }

    fn reset(&mut self) {
        self.state.reset();
        self.m68k = M68kCpu::new();
        {
            let mut bus = ExtraM68kBus(&mut self.state);
            self.m68k.reset(&mut bus);
        }
        self.z80.reset();
        if let Some(ref mut gcpu) = self.gamecpu {
            gcpu.reset();
        }
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
        self.frame_count = 0;
        self.audio_sample_rem = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_WIDTH, height: SCREEN_HEIGHT, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.driver_cfg = *config;
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(50, 400);
    }

    fn nvram(&self) -> Option<&[u8]> {
        self.state.has_eeprom.then_some(&self.state.eeprom.data)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if self.state.has_eeprom {
            let n = data.len().min(self.state.eeprom.data.len());
            self.state.eeprom.data[..n].copy_from_slice(&data[..n]);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CPEX", 1, |io, _| {
            self.frame_count.state(io);
            self.audio_sample_rem.state(io);
            self.m68k.state(io);
            self.z80.state(io);
            if let Some(ref mut gcpu) = self.gamecpu {
                gcpu.state(io);
            }
            self.state.main_ram.state(io);
            self.state.z80_ram.state(io);
            self.state.qsound_ram0.state(io);
            self.state.qsound_ram1.state(io);
            self.state.audio_bank.state(io);
            self.state.sound_latch.state(io);
            self.state.video.state(io);
            self.state.ym2151.state(io);
            self.state.oki.state(io);
            self.state.qsound.state(io);
            self.state.eeprom.state(io);
            if let Some(ref mut k) = self.state.kenseim {
                k.state(io);
            }
            self.state.irq_ipl1.state(io);
            self.state.master_cycle.state(io);
            self.state.ym_cycle.state(io);
            self.state.oki_master_cycle.state(io);
            self.state.qsound_sample_count.state(io);
            self.state.qsound_next_irq.state(io);
            self.state.qsound_irq_pending.state(io);
            self.mixer.state(io);
        });
    }
}
