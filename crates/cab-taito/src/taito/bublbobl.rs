//! Taito Bubble Bobble and Tokio arcade board driver (`bublbobl`, `tokio`, and clones).
//!
//! Hardware overview (from audited MAME `mame0289` BSD-3-Clause sources
//! `src/mame/taito/bublbobl.cpp`, `bublbobl.h`, `bublbobl_m.cpp`, `bublbobl_v.cpp`,
//! and `src/mame/shared/taito68705.cpp`):
//! - Main CPU: Zilog Z80 @ 6 MHz (`24 MHz / 4`) with 8x 16 KiB ROM banks at `$8000..=$BFFF`.
//! - Sub CPU: Zilog Z80 @ 6 MHz (`24 MHz / 4`) sharing 6 KiB work RAM (`$E000..=$F7FF` on
//!   Bubble Bobble, `$8000..=$97FF` on Tokio).
//! - Audio CPU: Zilog Z80 @ 3 MHz (`24 MHz / 8`) with dual-latch bidirectional main/sound
//!   communication, maskable NMI, and sound-chip timer IRQs.
//! - Security / Input MCU:
//!   - `tokio` / `tokioo` / `tokiou`: Motorola MC68705P5 @ 3 MHz XTAL (750 kHz E-clock)
//!     via the standard Taito 68705 Port B semaphore/latch interface (`$FE00`).
//!   - `bublbobl` / `bublbobl1` / `bublboblr` / `bublboblr1` / `bublcave*`: Motorola
//!     MC6801U4 (`forge-m6800` `Variant::M6801`) @ 4 MHz XTAL (1 MHz E-clock) accessing
//!     shared `$FC00..=$FFFF` RAM and input ports via Ports 1-4 and driving Main Z80 IM 2
//!     interrupts with vector `mcu_sharedram[0]`.
//!   - `bub68705`: Bootleg MC68705P3 @ 4 MHz XTAL (1 MHz E-clock) accessing `$FC00..=$FFFF`
//!     and input ports via Port A/B latches and driving Main Z80 IM 2 interrupts.
//!   - `boblbobl` / `sboblbobl*` / `dland` / `bbredux` / `bublboblb` / `boblcave`: Bootleg
//!     MCU-less board with direct I/O at `$FF00..=$FF03`, IC43 PAL simulation at
//!     `$FE00..=$FE03` / `$FE80..=$FE83`, and IM 1 VBlank interrupts.
//!   - `tokiob` / `bublboblp`: Tokio hardware without MCU (`$FE00` reads `0xBF` on `tokiob`).
//! - Audio: Yamaha YM2203 (OPN) @ 3 MHz (all sets) plus Yamaha YM3526 (OPL) @ 3 MHz
//!   (Bubble Bobble boards).
//! - Video: 256x224 visible (`y = 16..240` of 384x264 raster at 59.1856 Hz), unified
//!   object-column renderer driven by `$DD00..=$DFFF` object RAM, `$C000..=$DCFF` tile RAM,
//!   timing PROM `a71-25`, 4bpp inverted GFX ROMs (`0x80000` bytes), and 256-entry 12-bit
//!   big-endian `RGBx_444` palette RAM (`$F800..=$F9FF`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, OPL, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_m6800::{Bus as M6800Bus, Cpu as M6800Cpu, Variant as M6800Variant};
use forge_m6805::{Bus as M6805Bus, Cpu as M6805Cpu, Model as M6805Model, port as m6805_port};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Taito Bubble Bobble / Tokio hardware.
pub const DRIVER_ID: &str = "bublbobl";

/// Native unrotated framebuffer width in pixels.
pub const SCREEN_WIDTH: usize = 256;
/// Native unrotated framebuffer height in pixels.
pub const SCREEN_HEIGHT: usize = 224;

/// Total scanlines per frame (`264`, visible `y = 16..240`, refresh `59.185606 Hz`).
const VTOTAL: u32 = 264;
/// Main and Sub Z80 T-states per scanline (`6_000_000 / (59.185606 * 264) = 384` exact).
const MAIN_CYCLES_PER_LINE: u64 = 384;
/// Audio Z80 T-states per scanline (`3_000_000 / (59.185606 * 264) = 192` exact).
const AUDIO_CYCLES_PER_LINE: u64 = 192;
/// Audio / FM chip clock in Hz (`24 MHz / 8`).
const SOUND_CLOCK_HZ: u64 = 3_000_000;
/// Interleaved CPU sub-slices per scanline (`384 / 8 = 48` main Z80 cycles each).
const SLICES_PER_LINE: u64 = 8;

/// Hardware variant within the Bubble Bobble / Tokio family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum HardwareVariant {
    /// Original Tokio PCB with `TAITO68705_MCU` and YM2203 only.
    TokioMcu = 0,
    /// Bootleg Tokio PCB without MCU (`$FE00` reads `0xBF`) and YM2203 only.
    TokioBootleg = 1,
    /// Bubble Bobble prototype on Tokio PCB without MCU and YM2203 only.
    BublboblProto = 2,
    /// Original Bubble Bobble PCB with MC6801U4 MCU, YM2203 + YM3526.
    Bublbobl6801 = 3,
    /// Bootleg Bubble Bobble PCB with MC68705P3 MCU, YM2203 + YM3526.
    Bub68705 = 4,
    /// Bootleg Bobble Bobble PCB with IC43 PAL, direct inputs, YM2203 + YM3526.
    Boblbobl = 5,
}

impl HardwareVariant {
    fn from_shortname(name: &str, has_bmcu: bool, has_mcu_6801: bool, has_mcu_68705: bool) -> Self {
        match name {
            "tokio" | "tokioo" | "tokiou" => {
                if has_bmcu {
                    Self::TokioMcu
                } else {
                    Self::TokioBootleg
                }
            }
            "tokiob" => Self::TokioBootleg,
            "bublboblp" => Self::BublboblProto,
            "bub68705" => {
                if has_mcu_68705 {
                    Self::Bub68705
                } else {
                    Self::Boblbobl
                }
            }
            "bublbobl" | "bublbobl1" | "bublboblr" | "bublboblr1" | "bublcave" | "bublcave11"
            | "bublcave10" => {
                if has_mcu_6801 {
                    Self::Bublbobl6801
                } else {
                    Self::Boblbobl
                }
            }
            _ => Self::Boblbobl,
        }
    }

    #[inline]
    fn is_tokio_layout(self) -> bool {
        matches!(self, Self::TokioMcu | Self::TokioBootleg | Self::BublboblProto)
    }

    #[inline]
    fn has_ym3526(self) -> bool {
        !self.is_tokio_layout()
    }

    #[inline]
    fn uses_mcram_vector(self) -> bool {
        matches!(self, Self::Bublbobl6801 | Self::Bub68705)
    }
}

/// Standard Taito 68705P5 MCU latch interface used by `tokio` (`taito68705.cpp`).
#[derive(Clone, Debug)]
struct TokioMcu {
    cpu: M6805Cpu,
    rom: [u8; 0x800],
    enabled: bool,
    reset_input: bool,
    latch_driven: bool,
    host_flag: bool,
    mcu_flag: bool,
    host_latch: u8,
    mcu_latch: u8,
    pa_output: u8,
    pb_output: u8,
    last_z80_sync: u64,
}

impl TokioMcu {
    fn new(rom_opt: Option<&[u8]>) -> Self {
        let mut rom = [0xFFu8; 0x800];
        let enabled = if let Some(src) = rom_opt {
            let len = src.len().min(0x800);
            rom[..len].copy_from_slice(&src[..len]);
            src.iter().any(|&b| b != 0x00 && b != 0xFF)
        } else {
            false
        };
        let mut m = Self {
            cpu: M6805Cpu::new(M6805Model::Mc68705P3),
            rom,
            enabled,
            reset_input: false,
            latch_driven: false,
            host_flag: false,
            mcu_flag: false,
            host_latch: 0xFF,
            mcu_latch: 0xFF,
            pa_output: 0xFF,
            pb_output: 0xFF,
            last_z80_sync: 0,
        };
        m.hard_reset();
        m
    }

    fn hard_reset(&mut self) {
        self.reset_input = false;
        self.latch_driven = false;
        self.host_flag = false;
        self.mcu_flag = false;
        self.host_latch = 0xFF;
        self.mcu_latch = 0xFF;
        self.pa_output = 0xFF;
        self.pb_output = 0xFF;
        self.last_z80_sync = 0;
        self.cpu = M6805Cpu::new(M6805Model::Mc68705P3);
        if self.enabled {
            let mut cpu = std::mem::replace(&mut self.cpu, M6805Cpu::new(M6805Model::Mc68705P3));
            let mut bus = TokioMcuBus { mcu: self };
            cpu.reset(&mut bus);
            self.cpu = cpu;
        }
    }

    fn set_reset_line(&mut self, asserted: bool) {
        let was_reset = self.reset_input;
        self.reset_input = asserted;
        if asserted {
            self.host_flag = false;
            self.mcu_flag = false;
            self.cpu.set_irq(false);
        } else if was_reset && self.enabled {
            let mut cpu = std::mem::replace(&mut self.cpu, M6805Cpu::new(M6805Model::Mc68705P3));
            let mut bus = TokioMcuBus { mcu: self };
            cpu.reset(&mut bus);
            self.cpu = cpu;
        }
    }

    #[inline]
    fn pa_value(&self) -> u8 {
        self.pa_output & if self.latch_driven { self.host_latch } else { 0xFF }
    }

    fn host_write(&mut self, data: u8) {
        if !self.reset_input {
            self.host_flag = true;
        }
        self.host_latch = data;
    }

    fn host_read(&mut self) -> u8 {
        let res = self.mcu_latch;
        self.mcu_flag = false;
        res
    }

    fn run_to_z80(&mut self, z80_at: u64) {
        let delta_z80 = z80_at.saturating_sub(self.last_z80_sync);
        let mcu_delta = delta_z80 / 8;
        if mcu_delta == 0 {
            return;
        }
        self.last_z80_sync += mcu_delta * 8;
        if !self.enabled || self.reset_input {
            return;
        }
        let target = self.cpu.cycles() + mcu_delta;
        let mut cpu = std::mem::replace(&mut self.cpu, M6805Cpu::new(M6805Model::Mc68705P3));
        {
            let mut bus = TokioMcuBus { mcu: self };
            cpu.run(&mut bus, target);
        }
        self.cpu = cpu;
    }
}

impl Stateful for TokioMcu {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.enabled.state(io);
        self.reset_input.state(io);
        self.latch_driven.state(io);
        self.host_flag.state(io);
        self.mcu_flag.state(io);
        self.host_latch.state(io);
        self.mcu_latch.state(io);
        self.pa_output.state(io);
        self.pb_output.state(io);
        self.last_z80_sync.state(io);
    }
}

struct TokioMcuBus<'a> {
    mcu: &'a mut TokioMcu,
}

impl M6805Bus for TokioMcuBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.mcu.rom[usize::from(address & 0x07FF)]
    }

    fn read_port(&mut self, port: u8, _at: u64) -> u8 {
        match port {
            m6805_port::A => {
                if self.mcu.latch_driven {
                    self.mcu.host_latch
                } else {
                    0xFF
                }
            }
            m6805_port::C => {
                let host = if self.mcu.host_flag { 0x01 } else { 0x00 };
                let mcu = if self.mcu.mcu_flag { 0x00 } else { 0x02 };
                host | mcu | 0xFC
            }
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _ddr: u8, _at: u64) {
        match port {
            m6805_port::A => self.mcu.pa_output = value,
            m6805_port::B => {
                let old_pa = self.mcu.pa_value();
                let old_pb = self.mcu.pb_output;
                // PB1: host latch enable (low) and rising-edge host semaphore clear.
                if (value & 0x02) != 0 {
                    self.mcu.latch_driven = false;
                    if (old_pb & 0x02) == 0 {
                        self.mcu.host_flag = false;
                    }
                } else {
                    self.mcu.latch_driven = true;
                }
                // PB2: low sets MCU semaphore; falling edge latches Port A into mcu_latch.
                if (value & 0x04) == 0 {
                    if !self.mcu.reset_input {
                        self.mcu.mcu_flag = true;
                    }
                    if (old_pb & 0x04) != 0 {
                        self.mcu.mcu_latch = old_pa;
                    }
                }
                self.mcu.pb_output = value;
            }
            _ => {}
        }
    }

    fn irq(&mut self, _at: u64) -> bool {
        self.mcu.host_flag
    }
}

/// Authentic MC6801U4 MCU state for original Bubble Bobble boards (`bublbobl_m.cpp`).
#[derive(Clone, Debug)]
struct Bub6801Mcu {
    cpu: M6800Cpu,
    rom: [u8; 0x1000],
    /// Extra 64 bytes of MC6801U4 internal RAM (`$0040..=$007F`, extending `$0080..=$00FF`).
    u4_ram: [u8; 0x40],
    enabled: bool,
    reset_input: bool,
    port1_out: u8,
    port2_out: u8,
    port3_in: u8,
    port3_out: u8,
    port4_out: u8,
    is3_strobe_pending: bool,
    is3_clear_pending: bool,
}

impl Bub6801Mcu {
    fn new(rom_opt: Option<&[u8]>) -> Self {
        let mut rom = [0xFFu8; 0x1000];
        let enabled = if let Some(src) = rom_opt {
            let len = src.len().min(0x1000);
            rom[..len].copy_from_slice(&src[..len]);
            src.iter().any(|&b| b != 0x00 && b != 0xFF)
        } else {
            false
        };
        Self {
            cpu: M6800Cpu::new(M6800Variant::M6801),
            rom,
            u4_ram: [0; 0x40],
            enabled,
            reset_input: false,
            port1_out: 0,
            port2_out: 0,
            port3_in: 0,
            port3_out: 0,
            port4_out: 0,
            is3_strobe_pending: false,
            is3_clear_pending: false,
        }
    }
}

impl Stateful for Bub6801Mcu {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.u4_ram.state(io);
        self.enabled.state(io);
        self.reset_input.state(io);
        self.port1_out.state(io);
        self.port2_out.state(io);
        self.port3_in.state(io);
        self.port3_out.state(io);
        self.port4_out.state(io);
        self.is3_strobe_pending.state(io);
        self.is3_clear_pending.state(io);
    }
}

/// Bootleg MC68705P3 MCU state for `bub68705` (`bublbobl_m.cpp`).
#[derive(Clone, Debug)]
struct Bub68705Mcu {
    cpu: M6805Cpu,
    rom: [u8; 0x800],
    enabled: bool,
    reset_input: bool,
    port_a_out: u8,
    port_b_out: u8,
    address: u16,
    latch: u8,
    irq_active: bool,
    prng_state: u32,
}

impl Bub68705Mcu {
    fn new(rom_opt: Option<&[u8]>) -> Self {
        let mut rom = [0xFFu8; 0x800];
        let enabled = if let Some(src) = rom_opt {
            let len = src.len().min(0x800);
            rom[..len].copy_from_slice(&src[..len]);
            src.iter().any(|&b| b != 0x00 && b != 0xFF)
        } else {
            false
        };
        Self {
            cpu: M6805Cpu::new(M6805Model::Mc68705P3),
            rom,
            enabled,
            reset_input: false,
            port_a_out: 0xFF,
            port_b_out: 0xFF,
            address: 0,
            latch: 0,
            irq_active: false,
            prng_state: 0x1234_5678,
        }
    }

    fn next_extend_letter(&mut self) -> u8 {
        self.prng_state = self.prng_state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((self.prng_state >> 16) % 6) as u8
    }
}

impl Stateful for Bub68705Mcu {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.enabled.state(io);
        self.reset_input.state(io);
        self.port_a_out.state(io);
        self.port_b_out.state(io);
        self.address.state(io);
        self.latch.state(io);
        self.irq_active.state(io);
        self.prng_state.state(io);
    }
}

/// Complete Taito Bubble Bobble / Tokio arcade board state.
pub struct BublboblBoard {
    rom_set: &'static RomSetDesc,
    variant: HardwareVariant,
    config: DriverConfig,
    input: FrameInput,

    /// Main Z80 program ROM (192 KiB: `$0000..$7FFF` fixed + `$10000..$2FFFF` 8 banks of 16 KiB).
    main_rom: Vec<u8>,
    /// Sub Z80 program ROM (64 KiB).
    sub_rom: Vec<u8>,
    /// Audio Z80 program ROM (64 KiB).
    audio_rom: Vec<u8>,
    /// Pre-decoded 8x8 4bpp tiles (16,384 tiles * 64 chunky pixels = 1 MiB).
    tiles: Vec<u8>,
    /// Video timing PROM (`a71-25`, 256 bytes).
    timing_prom: [u8; 0x100],

    /// Three Z80 CPUs: Main (6 MHz), Sub (6 MHz), Audio (3 MHz).
    main_cpu: Z80Cpu,
    sub_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,

    /// Optional MCUs (only one active according to `variant`).
    tokio_mcu: TokioMcu,
    mcu_6801: Bub6801Mcu,
    mcu_68705: Bub68705Mcu,

    /// FM/SSG sound chips: YM2203 (all sets) and YM3526 (Bubble Bobble boards).
    ym2203: Ym2203,
    ym3526: Opl,

    /// Video tile RAM (`$C000..=$DCFF`, 7,424 bytes).
    video_ram: [u8; 0x1D00],
    /// Object / sprite-column RAM (`$DD00..=$DFFF`, 768 bytes).
    object_ram: [u8; 0x300],
    /// Main/Sub shared work RAM (`$E000..=$F7FF` on Bubble Bobble, `$8000..=$97FF` on Tokio).
    shared_ram: [u8; 0x1800],
    /// Palette RAM (`$F800..=$F9FF`, 512 bytes, 256 big-endian `RGBx_444` entries).
    palette_ram: [u8; 0x200],
    /// Main/MCU shared RAM (`$FC00..=$FFFF`, 1 KiB).
    mcu_shared_ram: [u8; 0x400],
    /// Audio Z80 work RAM (`$8000..=$8FFF`, 4 KiB).
    audio_ram: [u8; 0x1000],

    /// Banking, reset, and video control state.
    rom_bank: u8,
    video_enable: bool,
    flip_screen: bool,
    sub_reset: bool,
    audio_reset: bool,

    /// Inter-CPU sound latches and NMI gate.
    main_to_sound: u8,
    main_to_sound_pending: bool,
    sound_to_main: u8,
    sound_to_main_pending: bool,
    sound_nmi_enable: bool,
    sound_nmi_prev: bool,
    sound_nmi_pending: bool,

    /// Bootleg IC43 PAL state (`boblbobl` and clones).
    ic43_a: u8,
    ic43_b: u8,
    ic43_prng: u32,

    /// Interrupt lines.
    main_irq_pending: bool,
    sub_irq_pending: bool,

    /// Native FM audio synthesis and resampling state.
    fm_clock_accum: u64,
    opl_clock_accum: u64,
    audio_sample_accum: u64,
    ym2203_buf: Vec<i16>,
    ym3526_buf: Vec<i16>,
    audio_mixer: AudioMixer,

    /// Decoded 256-entry palette and 256x224 RGBA8888 framebuffer.
    palette: Palette,
    framebuffer: Framebuffer,
    frame_count: u64,
}

impl BublboblBoard {
    /// Constructs a new [`BublboblBoard`] from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`, `subcpu`, `audiocpu`, `gfx1`) are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let shortname = rom_set.desc.shortname;
        let main_src = rom_set.region("maincpu").ok_or_else(|| {
            format!("bublbobl: missing required 'maincpu' region for {shortname}")
        })?;
        let sub_src = rom_set
            .region("subcpu")
            .ok_or_else(|| format!("bublbobl: missing required 'subcpu' region for {shortname}"))?;
        let audio_src = rom_set.region("audiocpu").ok_or_else(|| {
            format!("bublbobl: missing required 'audiocpu' region for {shortname}")
        })?;
        let gfx_src = rom_set
            .region("gfx1")
            .ok_or_else(|| format!("bublbobl: missing required 'gfx1' region for {shortname}"))?;

        let mut main_rom = vec![0u8; main_src.len().max(0x30000)];
        main_rom[..main_src.len()].copy_from_slice(main_src);

        let mut sub_rom = vec![0u8; sub_src.len().max(0x10000)];
        sub_rom[..sub_src.len()].copy_from_slice(sub_src);

        let mut audio_rom = vec![0u8; audio_src.len().max(0x10000)];
        audio_rom[..audio_src.len()].copy_from_slice(audio_src);

        let tiles = decode_gfx_tiles(gfx_src, shortname == "dland");

        let mut timing_prom = default_timing_prom();
        if let Some(prom) = rom_set.region("proms")
            && prom.len() >= 0x100
            && prom.iter().any(|&b| b != 0)
        {
            timing_prom.copy_from_slice(&prom[..0x100]);
        }

        let bmcu_opt = rom_set.region("bmcu:mcu");
        let mcu_opt = rom_set.region("mcu");
        let has_mcu_6801 = mcu_opt.is_some_and(|r| r.len() >= 0x1000);
        let has_mcu_68705 = mcu_opt.is_some_and(|r| r.len() == 0x800);
        let variant = HardwareVariant::from_shortname(
            shortname,
            bmcu_opt.is_some(),
            has_mcu_6801,
            has_mcu_68705,
        );

        let tokio_mcu = if variant == HardwareVariant::TokioMcu {
            TokioMcu::new(bmcu_opt)
        } else {
            TokioMcu::new(None)
        };
        let mcu_6801 = if variant == HardwareVariant::Bublbobl6801 {
            Bub6801Mcu::new(mcu_opt)
        } else {
            Bub6801Mcu::new(None)
        };
        let mcu_68705 = if variant == HardwareVariant::Bub68705 {
            Bub68705Mcu::new(mcu_opt)
        } else {
            Bub68705Mcu::new(None)
        };

        let mut board = Self {
            rom_set: rom_set.desc,
            variant,
            config: *config,
            input: FrameInput::default(),
            main_rom,
            sub_rom,
            audio_rom,
            tiles,
            timing_prom,
            main_cpu: crate::z80::power_on(),
            sub_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            tokio_mcu,
            mcu_6801,
            mcu_68705,
            ym2203: Ym2203::new(),
            ym3526: Opl::ym3526(),
            video_ram: [0; 0x1D00],
            object_ram: [0; 0x300],
            shared_ram: [0; 0x1800],
            palette_ram: [0; 0x200],
            mcu_shared_ram: [0; 0x400],
            audio_ram: [0; 0x1000],
            rom_bank: 0,
            video_enable: false,
            flip_screen: false,
            sub_reset: false,
            audio_reset: false,
            main_to_sound: 0,
            main_to_sound_pending: false,
            sound_to_main: 0,
            sound_to_main_pending: false,
            sound_nmi_enable: false,
            sound_nmi_prev: false,
            sound_nmi_pending: false,
            ic43_a: 0,
            ic43_b: 0,
            ic43_prng: 0x9E37_79B9,
            main_irq_pending: false,
            sub_irq_pending: false,
            fm_clock_accum: 0,
            opl_clock_accum: 0,
            audio_sample_accum: 0,
            ym2203_buf: Vec::with_capacity(1024),
            ym3526_buf: Vec::with_capacity(1024),
            audio_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            palette: Palette::new(256),
            framebuffer: Framebuffer::new(SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
            frame_count: 0,
        };
        board.reset();
        Ok(board)
    }

    fn reset_6801(&mut self) {
        self.mcu_6801.u4_ram.fill(0);
        self.mcu_6801.port1_out = 0;
        self.mcu_6801.port2_out = 0;
        self.mcu_6801.port3_in = 0;
        self.mcu_6801.port3_out = 0;
        self.mcu_6801.port4_out = 0;
        self.mcu_6801.is3_strobe_pending = false;
        self.mcu_6801.is3_clear_pending = false;
        self.mcu_6801.cpu = M6800Cpu::new(M6800Variant::M6801);
        if self.mcu_6801.enabled {
            let mut cpu =
                std::mem::replace(&mut self.mcu_6801.cpu, M6800Cpu::new(M6800Variant::M6801));
            {
                let mut bus = Bub6801Bus { board: self };
                cpu.reset(&mut bus);
            }
            self.mcu_6801.cpu = cpu;
        }
    }

    fn reset_bub68705(&mut self) {
        self.mcu_68705.port_a_out = 0xFF;
        self.mcu_68705.port_b_out = 0xFF;
        self.mcu_68705.address = 0;
        self.mcu_68705.latch = 0;
        self.mcu_68705.irq_active = false;
        self.mcu_68705.cpu = M6805Cpu::new(M6805Model::Mc68705P3);
        if self.mcu_68705.enabled {
            let mut cpu =
                std::mem::replace(&mut self.mcu_68705.cpu, M6805Cpu::new(M6805Model::Mc68705P3));
            {
                let mut bus = Bub68705Bus { board: self };
                cpu.reset(&mut bus);
            }
            self.mcu_68705.cpu = cpu;
        }
    }

    fn update_sound_nmi(&mut self) {
        let level = self.sound_nmi_enable && self.main_to_sound_pending;
        if level && !self.sound_nmi_prev && !self.audio_reset {
            self.sound_nmi_pending = true;
        }
        self.sound_nmi_prev = level;
    }

    fn set_sound_reset(&mut self, asserted: bool) {
        let was_reset = self.audio_reset;
        if asserted && !was_reset {
            self.ym2203.reset();
            self.ym3526.reset();
            self.sound_to_main_pending = false;
            self.sound_nmi_enable = false;
            self.sound_nmi_prev = false;
            self.sound_nmi_pending = false;
        }
        self.audio_reset = asserted;
        if !asserted && was_reset {
            self.audio_cpu = crate::z80::power_on();
        }
    }

    fn bublbobl_bankswitch_w(&mut self, data: u8) {
        self.rom_bank = (data ^ 4) & 0x07;

        let sub_rst = (data & 0x10) == 0;
        if !sub_rst && self.sub_reset {
            self.sub_cpu = crate::z80::power_on();
            self.sub_irq_pending = false;
        }
        self.sub_reset = sub_rst;

        let mcu_rst = (data & 0x20) == 0;
        match self.variant {
            HardwareVariant::Bublbobl6801 => {
                let was = self.mcu_6801.reset_input;
                self.mcu_6801.reset_input = mcu_rst;
                if !mcu_rst && was {
                    self.reset_6801();
                }
            }
            HardwareVariant::Bub68705 => {
                let was = self.mcu_68705.reset_input;
                self.mcu_68705.reset_input = mcu_rst;
                if !mcu_rst && was {
                    self.reset_bub68705();
                }
            }
            _ => {}
        }

        self.video_enable = (data & 0x40) != 0;
        self.flip_screen = (data & 0x80) != 0;
    }

    fn tokio_bankswitch_w(&mut self, data: u8) {
        self.rom_bank = data & 0x07;
        if self.variant == HardwareVariant::TokioMcu {
            self.tokio_mcu.set_reset_line((data & 0x08) == 0);
        }
        self.video_enable = (data & 0x40) != 0;
    }

    fn tokio_videoctrl_w(&mut self, data: u8) {
        self.flip_screen = (data & 0x80) != 0;
    }

    fn read_dsw0(&self) -> u8 {
        if self.input.dip_a != 0 {
            return self.input.dip_a;
        }
        if self.config.dip_a != 0 {
            return self.config.dip_a;
        }
        // Default: English/Upright, Flip Off (bit1=1), Service Off (bit2=1), Demo Sounds On (bit3=1),
        // Coin A/B 1C/1C (0x30 | 0xC0 = 0xF0) -> 0xFE.
        let mut v = match self.rom_set.shortname {
            "dland" => 0xFFu8, // Dream Land (bit 0 = 1)
            _ => 0xFEu8,
        };
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x04;
        }
        v
    }

    fn read_dsw1(&self) -> u8 {
        if self.input.dip_b != 0 {
            return self.input.dip_b;
        }
        if self.config.dip_b != 0 {
            return self.config.dip_b;
        }
        if self.variant.is_tokio_layout() && self.rom_set.shortname != "bublboblp" {
            // Tokio DSW1: Few/Normal enemies, 100K/400K bonus (0x0C), 3 lives (0x30), English (0x00).
            let mut v = 0x7Eu8;
            match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => v |= 0x03,
                Difficulty::Hard | Difficulty::Hardest => v &= !0x03,
                _ => {}
            }
            return v;
        }

        // Bubble Bobble DSW1:
        // bits 0..1: Difficulty (0x03=Normal, 0x02=Easy, 0x01=Hard, 0x00=Very Hard)
        // bits 2..3: Bonus Life (0x0C=30K/100K/400K)
        // bits 4..5: Lives (0x30=3)
        // bits 6..7: MUST be 0xC0 on bublbobl / bublcave / boblcave / bublboblb (ROM Type = 512kb, bit6=Off)
        //            and 0x00 (Normal Monster Speed) on boblbobl / sboblbobl* / dland / bbredux!
        let high_bits = match self.rom_set.shortname {
            "boblbobl" | "sboblbobl" | "sboblbobla" | "sboblboblb" | "sboblbobld"
            | "sboblboble" | "sboblboblf" | "sboblboblc" | "dland" | "bbredux" => 0x00u8,
            _ => 0xC0u8,
        };
        let diff = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x02u8,
            Difficulty::Hard => 0x01,
            Difficulty::Hardest => 0x00,
            Difficulty::Default | Difficulty::Normal => 0x03,
        };
        high_bits | 0x3C | diff
    }

    fn read_bub_in0(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        // Bubble Bobble / Tokio IN0 (MCU Port 1 / $FA05):
        // bit 0: TILT (active low), bit 1: SERVICE1 (active low),
        // bit 2: COIN1 (active high), bit 3: COIN2 (active high).
        let mut v = 0xF3u8;
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::COIN) {
            v |= 0x04;
        }
        if p2.has(ArcadePad::COIN) {
            v |= 0x08;
        }
        if self.variant == HardwareVariant::TokioMcu {
            // Tokio IN0 bits 4..5 are active-low host/MCU semaphores.
            v &= !0x30;
            if !self.tokio_mcu.host_flag {
                v |= 0x10;
            }
            if !self.tokio_mcu.mcu_flag {
                v |= 0x20;
            }
        }
        v
    }

    fn read_bub_in1(&self) -> u8 {
        Self::pack_player_port(self.input.pads[0], self.variant.is_tokio_layout())
    }

    fn read_bub_in2(&self) -> u8 {
        Self::pack_player_port(self.input.pads[1], self.variant.is_tokio_layout())
    }

    fn pack_player_port(pad: ArcadePad, eight_way: bool) -> u8 {
        let mut v = 0xFFu8;
        if pad.has(ArcadePad::LEFT) {
            v &= !0x01;
        }
        if pad.has(ArcadePad::RIGHT) {
            v &= !0x02;
        }
        if eight_way {
            if pad.has(ArcadePad::DOWN) {
                v &= !0x04;
            }
            if pad.has(ArcadePad::UP) {
                v &= !0x08;
            }
        }
        if pad.has(ArcadePad::BTN2) {
            v &= !0x10;
        }
        if pad.has(ArcadePad::BTN1) {
            v &= !0x20;
        }
        if pad.has(ArcadePad::START) {
            v &= !0x40;
        }
        v
    }

    fn read_bobl_in0(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let is_sbobl = self.rom_set.shortname == "sboblbobl";
        let mut v = if is_sbobl { 0x7Fu8 } else { 0xF3u8 };
        if p1.has(ArcadePad::LEFT) {
            v &= !0x01;
        }
        if p1.has(ArcadePad::RIGHT) {
            v &= !0x02;
        }
        if is_sbobl {
            if p2.has(ArcadePad::COIN) {
                v &= !0x04;
            }
            if p1.has(ArcadePad::COIN) {
                v &= !0x08;
            }
        } else {
            if p2.has(ArcadePad::COIN) {
                v |= 0x04;
            }
            if p1.has(ArcadePad::COIN) {
                v |= 0x08;
            }
        }
        if p1.has(ArcadePad::BTN2) {
            v &= !0x10;
        }
        if p1.has(ArcadePad::BTN1) {
            v &= !0x20;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x40;
        }
        v
    }

    fn read_bobl_in1(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p2.has(ArcadePad::LEFT) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::RIGHT) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x08;
        }
        if p2.has(ArcadePad::BTN2) {
            v &= !0x10;
        }
        if p2.has(ArcadePad::BTN1) {
            v &= !0x20;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x40;
        }
        v
    }

    fn read_mux_port(&self, idx: usize) -> u8 {
        match idx & 3 {
            0 => self.read_dsw0(),
            1 => self.read_dsw1(),
            2 => self.read_bub_in1(),
            _ => self.read_bub_in2(),
        }
    }

    fn read_sound_semaphores(&self) -> u8 {
        0xFC | if self.main_to_sound_pending { 0x02 } else { 0x00 }
            | if self.sound_to_main_pending { 0x01 } else { 0x00 }
    }

    fn bobl_ic43_a_r(&mut self, offset: u16) -> u8 {
        if offset == 0 {
            self.ic43_a << 4
        } else {
            self.ic43_prng = self.ic43_prng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (self.ic43_prng >> 16) as u8
        }
    }

    fn bobl_ic43_a_w(&mut self, offset: u16) {
        let a = self.ic43_a;
        let mut res = 0u8;
        match offset & 3 {
            0 => {
                if (a & 8) == 0 {
                    res ^= 1;
                }
                if (a & 1) == 0 {
                    res ^= 2;
                    res ^= 4;
                }
                if (a & 2) == 0 {
                    res ^= 4;
                }
                if (a & 4) == 0 {
                    res ^= 8;
                }
            }
            1 => {
                if (a & 8) == 0 {
                    res ^= 1;
                    res ^= 2;
                }
                if (a & 2) == 0 {
                    res ^= 1;
                }
                if (a & 1) == 0 {
                    res ^= 4;
                }
                if (a & 4) == 0 {
                    res ^= 8;
                }
            }
            2 => {
                if (a & 4) == 0 {
                    res ^= 1;
                    res ^= 8;
                }
                if (a & 8) == 0 {
                    res ^= 2;
                }
                if (a & 2) == 0 {
                    res ^= 4;
                }
                if (a & 1) == 0 {
                    res ^= 8;
                }
            }
            _ => {
                if (a & 2) == 0 {
                    res ^= 1;
                }
                if (a & 4) == 0 {
                    res ^= 2;
                }
                if (a & 8) == 0 {
                    res ^= 2;
                    res ^= 4;
                }
                if (a & 1) == 0 {
                    res ^= 8;
                }
            }
        }
        self.ic43_a = res;
    }

    fn bobl_ic43_b_w(&mut self, offset: u16, data: u8) {
        const XORVAL: [u8; 4] = [4, 1, 8, 2];
        self.ic43_b = (data >> 4) ^ XORVAL[usize::from(offset & 3)];
    }

    fn write_palette_byte(&mut self, offset: usize, val: u8) {
        self.palette_ram[offset] = val;
        let idx = offset >> 1;
        let word = u16::from_be_bytes([self.palette_ram[idx * 2], self.palette_ram[idx * 2 + 1]]);
        let r4 = ((word >> 12) & 0x0F) as u8;
        let g4 = ((word >> 8) & 0x0F) as u8;
        let b4 = ((word >> 4) & 0x0F) as u8;
        self.palette.set_rgb(idx, (r4 << 4) | r4, (g4 << 4) | g4, (b4 << 4) | b4);
    }

    fn rebuild_palette(&mut self) {
        for idx in 0..256 {
            let word =
                u16::from_be_bytes([self.palette_ram[idx * 2], self.palette_ram[idx * 2 + 1]]);
            let r4 = ((word >> 12) & 0x0F) as u8;
            let g4 = ((word >> 8) & 0x0F) as u8;
            let b4 = ((word >> 4) & 0x0F) as u8;
            self.palette.set_rgb(idx, (r4 << 4) | r4, (g4 << 4) | g4, (b4 << 4) | b4);
        }
    }

    fn sync_tokio_mcu(&mut self, main_at: u64) {
        if self.variant == HardwareVariant::TokioMcu {
            // Main Z80 = 6 MHz, Tokio MC68705P5 E-clock = 750 kHz -> ratio 1 / 8.
            self.tokio_mcu.run_to_z80(main_at);
        }
    }

    fn main_read(&mut self, addr: u16, at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.main_rom[usize::from(addr)],
            0x8000..=0xBFFF => {
                let off =
                    0x10000 + usize::from(self.rom_bank) * 0x4000 + usize::from(addr - 0x8000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xC000..=0xDCFF => self.video_ram[usize::from(addr - 0xC000)],
            0xDD00..=0xDFFF => self.object_ram[usize::from(addr - 0xDD00)],
            0xE000..=0xF7FF => self.shared_ram[usize::from(addr - 0xE000)],
            0xF800..=0xF9FF => self.palette_ram[usize::from(addr - 0xF800)],
            _ => {
                if self.variant.is_tokio_layout() {
                    match addr {
                        0xFA03 => self.read_dsw0(),
                        0xFA04 => self.read_dsw1(),
                        0xFA05 => {
                            self.sync_tokio_mcu(at);
                            self.read_bub_in0()
                        }
                        0xFA06 => self.read_bub_in1(),
                        0xFA07 => self.read_bub_in2(),
                        0xFC00 => {
                            self.sound_to_main_pending = false;
                            self.sound_to_main
                        }
                        0xFE00 => match self.variant {
                            HardwareVariant::TokioMcu => {
                                self.sync_tokio_mcu(at);
                                self.tokio_mcu.host_read()
                            }
                            HardwareVariant::TokioBootleg => 0xBF,
                            _ => 0xFF,
                        },
                        _ => 0xFF,
                    }
                } else {
                    match addr {
                        0xFA00..=0xFA7F => match addr & 3 {
                            0 => {
                                self.sound_to_main_pending = false;
                                self.sound_to_main
                            }
                            1 => self.read_sound_semaphores(),
                            _ => 0xFF,
                        },
                        0xFC00..=0xFFFF => {
                            if self.variant == HardwareVariant::Boblbobl {
                                match addr {
                                    0xFC00..=0xFDFF => {
                                        self.mcu_shared_ram[usize::from(addr - 0xFC00)]
                                    }
                                    0xFE00..=0xFE03 => self.bobl_ic43_a_r(addr - 0xFE00),
                                    0xFE80 => self.ic43_b << 4,
                                    0xFF00 => self.read_dsw0(),
                                    0xFF01 => self.read_dsw1(),
                                    0xFF02 => self.read_bobl_in0(),
                                    0xFF03 => self.read_bobl_in1(),
                                    _ => 0xFF,
                                }
                            } else {
                                self.mcu_shared_ram[usize::from(addr - 0xFC00)]
                            }
                        }
                        _ => 0xFF,
                    }
                }
            }
        }
    }

    fn main_write(&mut self, addr: u16, val: u8, at: u64) {
        match addr {
            0xC000..=0xDCFF => self.video_ram[usize::from(addr - 0xC000)] = val,
            0xDD00..=0xDFFF => self.object_ram[usize::from(addr - 0xDD00)] = val,
            0xE000..=0xF7FF => self.shared_ram[usize::from(addr - 0xE000)] = val,
            0xF800..=0xF9FF => self.write_palette_byte(usize::from(addr - 0xF800), val),
            _ => {
                if self.variant.is_tokio_layout() {
                    match addr {
                        0xFA00 => {
                            // Watchdog reset.
                        }
                        0xFA80 => {
                            self.sync_tokio_mcu(at);
                            self.tokio_bankswitch_w(val);
                        }
                        0xFB00 => self.tokio_videoctrl_w(val),
                        0xFB80 => {
                            if !self.sub_reset {
                                self.sub_cpu.nmi();
                            }
                        }
                        0xFC00 => {
                            self.main_to_sound = val;
                            self.main_to_sound_pending = true;
                            self.update_sound_nmi();
                        }
                        0xFE00 if self.variant == HardwareVariant::TokioMcu => {
                            self.sync_tokio_mcu(at);
                            self.tokio_mcu.host_write(val);
                        }
                        _ => {}
                    }
                } else {
                    match addr {
                        0xFA00..=0xFA7F => match addr & 3 {
                            0 => {
                                self.main_to_sound = val;
                                self.main_to_sound_pending = true;
                                self.update_sound_nmi();
                            }
                            3 => self.set_sound_reset(val != 0),
                            _ => {}
                        },
                        0xFA80..=0xFAFF => {
                            // Watchdog reset.
                        }
                        0xFB00..=0xFB3F => {
                            if !self.sub_reset {
                                self.sub_cpu.nmi();
                            }
                        }
                        0xFB40..=0xFB7F => self.bublbobl_bankswitch_w(val),
                        0xFC00..=0xFFFF => {
                            if self.variant == HardwareVariant::Boblbobl {
                                match addr {
                                    0xFC00..=0xFDFF => {
                                        self.mcu_shared_ram[usize::from(addr - 0xFC00)] = val;
                                    }
                                    0xFE00..=0xFE03 => self.bobl_ic43_a_w(addr - 0xFE00),
                                    0xFE80..=0xFE83 => self.bobl_ic43_b_w(addr - 0xFE80, val),
                                    _ => {}
                                }
                            } else {
                                self.mcu_shared_ram[usize::from(addr - 0xFC00)] = val;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    fn sub_read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.sub_rom[usize::from(addr)],
            0x8000..=0x97FF if self.variant.is_tokio_layout() => {
                self.shared_ram[usize::from(addr - 0x8000)]
            }
            0xE000..=0xF7FF if !self.variant.is_tokio_layout() => {
                self.shared_ram[usize::from(addr - 0xE000)]
            }
            _ => 0xFF,
        }
    }

    fn sub_write(&mut self, addr: u16, val: u8) {
        if self.variant.is_tokio_layout() {
            if (0x8000..=0x97FF).contains(&addr) {
                self.shared_ram[usize::from(addr - 0x8000)] = val;
            }
        } else if (0xE000..=0xF7FF).contains(&addr) {
            self.shared_ram[usize::from(addr - 0xE000)] = val;
        }
    }

    fn audio_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.audio_rom[usize::from(addr)],
            0x8000..=0x8FFF => self.audio_ram[usize::from(addr - 0x8000)],
            0xE000..=0xFFFF => self.audio_rom[usize::from(addr)],
            _ => {
                if self.variant.is_tokio_layout() {
                    match addr {
                        0x9000 => {
                            self.main_to_sound_pending = false;
                            self.update_sound_nmi();
                            self.main_to_sound
                        }
                        0x9800 => self.read_sound_semaphores(),
                        0xB000..=0xB001 => self.ym2203.read_port((addr & 1) as u8),
                        _ => 0xFF,
                    }
                } else {
                    match addr {
                        0x9000..=0x9FFF => self.ym2203.read_port((addr & 1) as u8),
                        0xA000..=0xAFFF => self.ym3526.read_port((addr & 1) as u8),
                        0xB000..=0xBFFF => match addr & 3 {
                            0 => {
                                self.main_to_sound_pending = false;
                                self.update_sound_nmi();
                                self.main_to_sound
                            }
                            1 => self.read_sound_semaphores(),
                            _ => 0xFF,
                        },
                        _ => 0xFF,
                    }
                }
            }
        }
    }

    fn audio_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x8000..=0x8FFF => self.audio_ram[usize::from(addr - 0x8000)] = val,
            _ => {
                if self.variant.is_tokio_layout() {
                    match addr {
                        0x9000 => {
                            self.sound_to_main = val;
                            self.sound_to_main_pending = true;
                        }
                        0xA000 => {
                            self.sound_nmi_enable = false;
                            self.update_sound_nmi();
                        }
                        0xA800 => {
                            self.sound_nmi_enable = true;
                            self.update_sound_nmi();
                        }
                        0xB000..=0xB001 => self.ym2203.write_port((addr & 1) as u8, val),
                        _ => {}
                    }
                } else {
                    match addr {
                        0x9000..=0x9FFF => self.ym2203.write_port((addr & 1) as u8, val),
                        0xA000..=0xAFFF => self.ym3526.write_port((addr & 1) as u8, val),
                        0xB000..=0xBFFF => match addr & 3 {
                            0 => {
                                self.sound_to_main = val;
                                self.sound_to_main_pending = true;
                            }
                            1 => {
                                self.sound_nmi_enable = true;
                                self.update_sound_nmi();
                            }
                            2 => {
                                self.sound_nmi_enable = false;
                                self.update_sound_nmi();
                            }
                            _ => {}
                        },
                        _ => {}
                    }
                }
            }
        }
    }

    #[inline]
    fn audio_irq_active(&self) -> bool {
        self.ym2203.irq() || (self.variant.has_ym3526() && self.ym3526.irq())
    }

    fn render_frame(&mut self) {
        let bg = self.palette.get(255);
        self.framebuffer.clear(bg);
        if !self.video_enable {
            return;
        }

        let tile_count = self.tiles.len() / 64;
        if tile_count == 0 {
            return;
        }
        let tile_mask = tile_count - 1;
        let rgba = self.framebuffer.rgba_mut();
        let mut sx: i32 = 0;

        for offs in (0..0x300).step_by(4) {
            let b0 = self.object_ram[offs];
            let b1 = self.object_ram[offs + 1];
            let b2 = self.object_ram[offs + 2];
            let b3 = self.object_ram[offs + 3];
            if (b0 | b1 | b2 | b3) == 0 {
                continue;
            }

            let gfx_num = usize::from(b1);
            let gfx_attr = usize::from(b3);
            let prom_base = 0x80 + ((gfx_num & 0xE0) >> 1);
            let mut gfx_offs = (gfx_num & 0x1F) * 0x80;
            if (gfx_num & 0xA0) == 0xA0 {
                gfx_offs |= 0x1000;
            }
            let sy = -i32::from(b0);

            for yc in 0..32usize {
                let p = self.timing_prom[(prom_base + (yc >> 1)) & 0xFF];
                if (p & 0x08) != 0 {
                    continue;
                }
                if (p & 0x04) == 0 {
                    sx = i32::from(b2);
                    if (gfx_attr & 0x40) != 0 {
                        sx -= 256;
                    }
                }

                for xc in 0..2usize {
                    let goffs = gfx_offs + xc * 0x40 + (yc & 7) * 2 + usize::from(p & 0x03) * 0x10;
                    if goffs + 1 >= self.video_ram.len() {
                        continue;
                    }
                    let v0 = self.video_ram[goffs];
                    let v1 = self.video_ram[goffs + 1];
                    let code =
                        (usize::from(v0) + 256 * usize::from(v1 & 0x03) + 1024 * (gfx_attr & 0x0F))
                            & tile_mask;
                    let color_base = usize::from((v1 & 0x3C) >> 2) * 16;
                    let mut flip_x = (v1 & 0x40) != 0;
                    let mut flip_y = (v1 & 0x80) != 0;
                    let mut x = sx + (xc as i32) * 8;
                    let mut y = (sy + (yc as i32) * 8) & 0xFF;

                    if self.flip_screen {
                        x = 248 - x;
                        y = 248 - y;
                        flip_x = !flip_x;
                        flip_y = !flip_y;
                    }

                    let tile_off = code * 64;
                    for ty in 0..8i32 {
                        let screen_y = y + ty - 16;
                        if !(0..SCREEN_HEIGHT as i32).contains(&screen_y) {
                            continue;
                        }
                        let src_y = if flip_y { 7 - ty } else { ty } as usize;
                        let dst_row = (screen_y as usize) * SCREEN_WIDTH * 4;
                        for tx in 0..8i32 {
                            let screen_x = x + tx;
                            if !(0..SCREEN_WIDTH as i32).contains(&screen_x) {
                                continue;
                            }
                            let src_x = if flip_x { 7 - tx } else { tx } as usize;
                            let pen = usize::from(self.tiles[tile_off + src_y * 8 + src_x]);
                            if pen == 15 {
                                continue;
                            }
                            let c = self.palette.get((color_base + pen) & 0xFF);
                            let dst = dst_row + (screen_x as usize) * 4;
                            rgba[dst..dst + 4].copy_from_slice(&c);
                        }
                    }
                }
            }

            sx += 16;
        }
    }

    fn advance_sound_chips(&mut self, audio_cycles: u64, render_audio: bool) {
        if audio_cycles == 0 {
            return;
        }
        // Step YM2203 at its native sample rate (`3_000_000 / ym2203.clocks_per_sample()` Hz).
        let fm_cps = u64::from(self.ym2203.clocks_per_sample());
        self.fm_clock_accum += audio_cycles;
        let fm_steps = (self.fm_clock_accum / fm_cps) as u32;
        self.fm_clock_accum %= fm_cps;
        if fm_steps > 0 {
            if render_audio {
                let (fm, ssg) = if self.variant.has_ym3526() { (0.25, 0.25) } else { (1.0, 0.08) };
                let (fm, ssg) = (route(fm, YM2203_FM), route(ssg, YM2203_SSG));
                for _ in 0..fm_steps {
                    self.ym2203_buf.push(half(self.ym2203.step_sample_mixed(fm, ssg)));
                }
            } else {
                self.ym2203.step_timers_only(fm_steps);
            }
        }

        // Step YM3526 at its native sample rate (`3_000_000 / 72` Hz on Bubble Bobble boards).
        if self.variant.has_ym3526() {
            let opl_cps = u64::from(self.ym3526.clocks_per_sample());
            self.opl_clock_accum += audio_cycles;
            let opl_steps = (self.opl_clock_accum / opl_cps) as u32;
            self.opl_clock_accum %= opl_cps;
            if opl_steps > 0 {
                if render_audio {
                    for _ in 0..opl_steps {
                        self.ym3526_buf.push(self.ym3526.step_sample());
                    }
                } else {
                    self.ym3526.step_timers_only(opl_steps);
                }
            }
        }
    }
}

struct BubMainBus<'a> {
    board: &'a mut BublboblBoard,
}

impl Z80Bus for BubMainBus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        self.board.main_read(address, at)
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        self.board.main_write(address, value, at);
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.board.main_irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.main_irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.board.main_irq_pending = false;
        if self.board.variant.uses_mcram_vector() { self.board.mcu_shared_ram[0] } else { 0xFF }
    }
}

struct BubSubBus<'a> {
    board: &'a mut BublboblBoard,
}

impl Z80Bus for BubSubBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.board.sub_read(address)
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.board.sub_write(address, value);
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.board.sub_irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.sub_irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.board.sub_irq_pending = false;
        0xFF
    }
}

struct BubAudioBus<'a> {
    board: &'a mut BublboblBoard,
}

impl Z80Bus for BubAudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.board.audio_read(address)
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.board.audio_write(address, value);
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.board.audio_irq_active()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.audio_irq_active() { at } else { u64::MAX }
    }

    fn nmi(&mut self, _at: u64) -> bool {
        std::mem::take(&mut self.board.sound_nmi_pending)
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.board.sound_nmi_pending { at } else { u64::MAX }
    }
}

struct Bub6801Bus<'a> {
    board: &'a mut BublboblBoard,
}

impl M6800Bus for Bub6801Bus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0040..=0x007F => self.board.mcu_6801.u4_ram[usize::from(addr - 0x0040)],
            0xF000..=0xFFFF => self.board.mcu_6801.rom[usize::from(addr - 0xF000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        if (0x0040..=0x007F).contains(&addr) {
            self.board.mcu_6801.u4_ram[usize::from(addr - 0x0040)] = val;
        }
    }

    fn read_port(&mut self, port: u8) -> u8 {
        match port {
            1 => self.board.read_bub_in0(),
            3 => {
                self.board.mcu_6801.is3_clear_pending = true;
                self.board.mcu_6801.port3_in
            }
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, val: u8) {
        match port {
            1 => {
                // Bit 6 falling edge triggers Main Z80 IM 2 IRQ.
                if (self.board.mcu_6801.port1_out & 0x40) != 0 && (val & 0x40) == 0 {
                    self.board.main_irq_pending = true;
                }
                self.board.mcu_6801.port1_out = val;
            }
            2 => {
                // Bit 4 rising edge clocks PAL A78-04 to access shared RAM or input ports.
                if (self.board.mcu_6801.port2_out & 0x10) == 0 && (val & 0x10) != 0 {
                    let address =
                        usize::from(self.board.mcu_6801.port4_out) | (usize::from(val & 0x0F) << 8);
                    if (self.board.mcu_6801.port1_out & 0x80) != 0 {
                        // Read
                        if (address & 0x0800) == 0 {
                            self.board.mcu_6801.port3_in = self.board.read_mux_port(address & 3);
                        } else if (address & 0x0C00) == 0x0C00 {
                            self.board.mcu_6801.port3_in =
                                self.board.mcu_shared_ram[address & 0x03FF];
                        }
                        self.board.mcu_6801.is3_strobe_pending = true;
                    } else if (address & 0x0C00) == 0x0C00 {
                        // Write
                        self.board.mcu_shared_ram[address & 0x03FF] = self.board.mcu_6801.port3_out;
                    }
                }
                self.board.mcu_6801.port2_out = val;
            }
            3 => self.board.mcu_6801.port3_out = val,
            4 => self.board.mcu_6801.port4_out = val,
            _ => {}
        }
    }
}

struct Bub68705Bus<'a> {
    board: &'a mut BublboblBoard,
}

impl M6805Bus for Bub68705Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.board.mcu_68705.rom[usize::from(address & 0x07FF)]
    }

    fn read_port(&mut self, port: u8, _at: u64) -> u8 {
        match port {
            m6805_port::A => {
                if (self.board.mcu_68705.port_b_out & 0x01) == 0 {
                    self.board.mcu_68705.latch
                } else {
                    0xFF
                }
            }
            m6805_port::C => self.board.read_bub_in0(),
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _ddr: u8, _at: u64) {
        match port {
            m6805_port::A => self.board.mcu_68705.port_a_out = value,
            m6805_port::B => {
                let prev = self.board.mcu_68705.port_b_out;
                // PB1 rising edge loads address low byte.
                if (value & 0x02) != 0 && (prev & 0x02) == 0 {
                    self.board.mcu_68705.address = (self.board.mcu_68705.address & 0xFF00)
                        | u16::from(self.board.mcu_68705.port_a_out);
                }
                // PB2 rising edge loads address high 4 bits.
                if (value & 0x04) != 0 && (prev & 0x04) == 0 {
                    self.board.mcu_68705.address = (self.board.mcu_68705.address & 0x00FF)
                        | (u16::from(self.board.mcu_68705.port_a_out & 0x0F) << 8);
                }
                // PB4 falling edge clocks shared RAM / input port access.
                if (value & 0x10) == 0 && (prev & 0x10) != 0 {
                    let addr = usize::from(self.board.mcu_68705.address);
                    if (value & 0x08) != 0 {
                        if (addr & 0x0800) == 0 {
                            self.board.mcu_68705.latch = self.board.read_mux_port(addr & 3);
                        } else if (addr & 0x0C00) == 0x0C00 {
                            self.board.mcu_68705.latch = self.board.mcu_shared_ram[addr & 0x03FF];
                        }
                    } else if (addr & 0x0C00) == 0x0C00 {
                        self.board.mcu_shared_ram[addr & 0x03FF] = self.board.mcu_68705.port_a_out;
                    }
                }
                // PB5 falling edge triggers Main Z80 IRQ and updates EXTEND letter seed.
                if (value & 0x20) == 0 && (prev & 0x20) != 0 {
                    let letter = self.board.mcu_68705.next_extend_letter();
                    self.board.mcu_shared_ram[0x7C] = letter;
                    self.board.main_irq_pending = true;
                }
                self.board.mcu_68705.port_b_out = value;
            }
            _ => {}
        }
    }

    fn irq(&mut self, _at: u64) -> bool {
        self.board.mcu_68705.irq_active
    }
}

impl ArcadeDriver for BublboblBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        let mcu_str = match self.variant {
            HardwareVariant::TokioMcu => " + MC68705P5 MCU",
            HardwareVariant::Bublbobl6801 => " + MC6801U4 MCU",
            HardwareVariant::Bub68705 => " + MC68705P3 MCU",
            _ => "",
        };
        let snd_str = if self.variant.has_ym3526() { "YM2203 + YM3526" } else { "YM2203" };
        format!("Taito Bubble Bobble/Tokio: 3x Z80 (6/6/3 MHz){mcu_str} + {snd_str} (256x224)")
    }

    fn reset(&mut self) {
        self.video_ram.fill(0);
        self.object_ram.fill(0);
        self.shared_ram.fill(0);
        self.palette_ram.fill(0);
        self.mcu_shared_ram.fill(0);
        self.audio_ram.fill(0);
        self.rebuild_palette();

        self.main_cpu = crate::z80::power_on();
        self.sub_cpu = crate::z80::power_on();
        self.audio_cpu = crate::z80::power_on();
        self.ym2203.reset();
        self.ym3526.reset();

        self.main_to_sound = 0;
        self.main_to_sound_pending = false;
        self.sound_to_main = 0;
        self.sound_to_main_pending = false;
        self.sound_nmi_enable = false;
        self.sound_nmi_prev = false;
        self.sound_nmi_pending = false;
        self.audio_reset = false;
        self.sub_reset = false;
        self.ic43_a = 0;
        self.ic43_b = 0;
        self.ic43_prng = 0x9E37_79B9;
        self.main_irq_pending = false;
        self.sub_irq_pending = false;
        self.fm_clock_accum = 0;
        self.opl_clock_accum = 0;
        self.audio_sample_accum = 0;
        self.ym2203_buf.clear();
        self.ym3526_buf.clear();

        self.tokio_mcu.hard_reset();
        self.reset_6801();
        self.reset_bub68705();

        // Hardware power-on clears the bankswitch latch to 0x00.
        if self.variant.is_tokio_layout() {
            self.tokio_bankswitch_w(0x00);
            self.tokio_videoctrl_w(0x00);
        } else {
            self.bublbobl_bankswitch_w(0x00);
        }

        self.framebuffer.clear([0, 0, 0, 0xFF]);
        self.audio_mixer.reset();
        self.frame_count = 0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.input = *input;
        self.ym2203_buf.clear();
        self.ym3526_buf.clear();

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(50, 400));
        let line_main = (MAIN_CYCLES_PER_LINE * speed_pct) / 100;
        let slice_sub = MAIN_CYCLES_PER_LINE / SLICES_PER_LINE;
        let slice_audio = AUDIO_CYCLES_PER_LINE / SLICES_PER_LINE;
        let slice_mcu_1mhz = 64 / SLICES_PER_LINE;

        for line in 0..VTOTAL {
            let in_vblank = !(16..240).contains(&line);

            // VBlank start (line 240): latch IRQs for subcpu, non-MCU maincpu, and bub68705.
            if line == 240 {
                if !self.sub_reset {
                    self.sub_irq_pending = true;
                }
                if !self.variant.uses_mcram_vector() {
                    self.main_irq_pending = true;
                }
                if self.variant == HardwareVariant::Bub68705 {
                    self.mcu_68705.cpu.trigger_irq();
                }
            }
            if self.variant == HardwareVariant::Bublbobl6801 {
                self.mcu_6801.cpu.set_irq(in_vblank);
            }

            let main_line_start = self.main_cpu.cycles();

            for slice in 0..SLICES_PER_LINE {
                let frac = slice + 1;
                let main_target = main_line_start + (line_main * frac) / SLICES_PER_LINE;

                // 1. Main Z80.
                let mut mcpu = std::mem::replace(&mut self.main_cpu, crate::z80::power_on());
                {
                    let mut bus = BubMainBus { board: self };
                    mcpu.run(&mut bus, main_target);
                }
                let main_now = mcpu.cycles();
                self.main_cpu = mcpu;

                // 2. Sub Z80 (relative slice stepping prevents burst after mid-frame reset).
                if !self.sub_reset {
                    let mut scpu = std::mem::replace(&mut self.sub_cpu, crate::z80::power_on());
                    let target = scpu.cycles() + slice_sub;
                    {
                        let mut bus = BubSubBus { board: self };
                        scpu.run(&mut bus, target);
                    }
                    self.sub_cpu = scpu;
                }

                // 3. Security / Input MCU.
                match self.variant {
                    HardwareVariant::TokioMcu => self.sync_tokio_mcu(main_now),
                    HardwareVariant::Bublbobl6801
                        if self.mcu_6801.enabled && !self.mcu_6801.reset_input =>
                    {
                        // 4 MHz XTAL / 4 = 1 MHz E-clock -> 64 cycles/scanline.
                        let mut cpu = std::mem::replace(
                            &mut self.mcu_6801.cpu,
                            M6800Cpu::new(M6800Variant::M6801),
                        );
                        let target = cpu.cycles + slice_mcu_1mhz;
                        {
                            let mut bus = Bub6801Bus { board: self };
                            while cpu.cycles < target {
                                cpu.step(&mut bus);
                                if bus.board.mcu_6801.is3_strobe_pending {
                                    bus.board.mcu_6801.is3_strobe_pending = false;
                                    cpu.p3csr |= 0x80;
                                }
                                if bus.board.mcu_6801.is3_clear_pending {
                                    bus.board.mcu_6801.is3_clear_pending = false;
                                    cpu.p3csr &= !0x80;
                                }
                            }
                        }
                        self.mcu_6801.cpu = cpu;
                    }
                    HardwareVariant::Bub68705
                        if self.mcu_68705.enabled && !self.mcu_68705.reset_input =>
                    {
                        // 4 MHz XTAL / 4 = 1 MHz E-clock -> 64 cycles/scanline.
                        let mut cpu = std::mem::replace(
                            &mut self.mcu_68705.cpu,
                            M6805Cpu::new(M6805Model::Mc68705P3),
                        );
                        let target = cpu.cycles() + slice_mcu_1mhz;
                        {
                            let mut bus = Bub68705Bus { board: self };
                            cpu.run(&mut bus, target);
                        }
                        self.mcu_68705.cpu = cpu;
                    }
                    _ => {}
                }

                // 4. Audio Z80 + FM/OPL synthesis.
                if !self.audio_reset {
                    let mut acpu = std::mem::replace(&mut self.audio_cpu, crate::z80::power_on());
                    let target = acpu.cycles() + slice_audio;
                    {
                        let mut bus = BubAudioBus { board: self };
                        acpu.run(&mut bus, target);
                    }
                    self.audio_cpu = acpu;
                }
                self.advance_sound_chips(slice_audio, render_audio);
            }
        }

        if render_video {
            self.render_frame();
        }
        // Compute exact frame output samples synchronized to SOUND_CLOCK_HZ.
        let frame_audio_cycles = AUDIO_CYCLES_PER_LINE * u64::from(VTOTAL);
        self.audio_sample_accum += frame_audio_cycles * u64::from(DEFAULT_SAMPLE_RATE);
        let out_samples = (self.audio_sample_accum / SOUND_CLOCK_HZ) as usize;
        self.audio_sample_accum %= SOUND_CLOCK_HZ;
        if render_audio {
            self.audio_mixer.begin_frame(out_samples);
            if self.variant.has_ym3526() {
                // Balanced 0.25 : 0.50 (1:2) YM2203 : YM3526 gain ratio matching MAME bublbobl.cpp.
                self.audio_mixer.mix_resampled_mono(&self.ym2203_buf, DOUBLE);
                self.audio_mixer.mix_resampled_mono(&self.ym3526_buf, route(0.50, OPL));
            } else {
                self.audio_mixer.mix_resampled_mono(&self.ym2203_buf, DOUBLE);
            }
            let _ = self.audio_mixer.finish_frame(false);
        } else {
            self.audio_mixer.begin_frame(0);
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
        90
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BUBL", 3, |io, v| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.audio_cpu.state(io);
            self.tokio_mcu.state(io);
            self.mcu_6801.state(io);
            self.mcu_68705.state(io);
            self.ym2203.state(io);
            self.ym3526.state(io);
            self.video_ram.state(io);
            self.object_ram.state(io);
            self.shared_ram.state(io);
            self.palette_ram.state(io);
            self.mcu_shared_ram.state(io);
            self.audio_ram.state(io);
            self.rom_bank.state(io);
            self.video_enable.state(io);
            self.flip_screen.state(io);
            self.sub_reset.state(io);
            self.audio_reset.state(io);
            self.main_to_sound.state(io);
            self.main_to_sound_pending.state(io);
            self.sound_to_main.state(io);
            self.sound_to_main_pending.state(io);
            self.sound_nmi_enable.state(io);
            self.sound_nmi_prev.state(io);
            self.ic43_a.state(io);
            self.ic43_b.state(io);
            self.ic43_prng.state(io);
            self.main_irq_pending.state(io);
            self.sub_irq_pending.state(io);
            self.fm_clock_accum.state(io);
            self.opl_clock_accum.state(io);
            self.audio_sample_accum.state(io);
            if v < 3 {
                let mut legacy_ym2203: i16 = 0;
                let mut legacy_ym3526: i16 = 0;
                legacy_ym2203.state(io);
                legacy_ym3526.state(io);
            }
            self.audio_mixer.state(io);
            self.frame_count.state(io);
            if v >= 2 {
                self.sound_nmi_pending.state(io);
            } else {
                self.sound_nmi_pending = false;
            }
        });
        if io.loading() {
            self.rebuild_palette();
            self.render_frame();
        }
    }
}

/// Decodes inverted 4bpp Bubble Bobble / Tokio 8x8 tiles (16,384 tiles from 512 KiB `gfx1`).
fn decode_gfx_tiles(gfx_raw: &[u8], is_dland: bool) -> Vec<u8> {
    let mut gfx = vec![0xFFu8; 0x80000];
    let len = gfx_raw.len().min(0x80000);
    for i in 0..len {
        gfx[i] = !gfx_raw[i];
    }
    if is_dland {
        for b in &mut gfx[..0x40000] {
            let v = *b;
            *b = (v & 0xF0)
                | ((v & 0x01) << 3)
                | ((v & 0x02) << 1)
                | ((v & 0x04) >> 1)
                | ((v & 0x08) >> 3);
        }
        for b in &mut gfx[0x40000..0x80000] {
            let v = *b;
            *b = (v & 0x80)
                | ((v & 0x10) << 2)
                | (v & 0x20)
                | ((v & 0x40) >> 2)
                | (v & 0x08)
                | ((v & 0x01) << 2)
                | (v & 0x02)
                | ((v & 0x04) >> 2);
        }
    }

    let num_tiles = 0x40000 / 16;
    let mut out = vec![0u8; num_tiles * 64];
    for tile in 0..num_tiles {
        let dst_tile = tile * 64;
        for row in 0..8 {
            let base = tile * 16 + row * 2;
            let dst_row = dst_tile + row * 8;
            for col in 0..8 {
                let b_idx = base + (col >> 2);
                let shift = col & 3;
                let lo_half = gfx[b_idx];
                let hi_half = gfx[0x40000 + b_idx];
                let p3 = (lo_half >> (4 + shift)) & 1;
                let p2 = (lo_half >> shift) & 1;
                let p1 = (hi_half >> (4 + shift)) & 1;
                let p0 = (hi_half >> shift) & 1;
                out[dst_row + col] = (p3 << 3) | (p2 << 2) | (p1 << 1) | p0;
            }
        }
    }
    out
}

/// Default timing PROM layout used only when optional PROM is absent in synthetic tests.
fn default_timing_prom() -> [u8; 0x100] {
    let mut prom = [0x08u8; 0x100];
    // For gfx_num = 0x00 (prom_base = 0x80), map yc=0..31 across 4 sub-blocks with column latch on yc=0.
    for row in 0..16usize {
        let block = ((row >> 2) & 3) as u8;
        prom[0x80 + row] = if row == 0 { block } else { 0x04 | block };
    }
    prom
}

/// Constructs a Taito Bubble Bobble / Tokio board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing or invalid.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(BublboblBoard::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use cab_rom::{
        EmptyRomSource, LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc,
        ScreenSpec, build_stored_zip, load_rom_set,
    };
    use forge_state::StateIo;

    use super::*;
    use crate::taito::classic_mod::bublbobl_roms::{BUBLBOBL_DESC, ROM_SETS, TOKIO_DESC};

    static SYNTH_REGIONS: &[RomRegionDesc] = &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x30000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "main.bin",
                size: 0x8000,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "subcpu",
            total_size: 0x10000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "sub.bin",
                size: 0x8000,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "audiocpu",
            total_size: 0x10000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "audio.bin",
                size: 0x8000,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "gfx1",
            total_size: 0x80000,
            fill_byte: 0xFF,
            entries: &[RomEntry {
                name: "gfx.bin",
                size: 0x80000,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
    ];

    static SYNTH_DESC: RomSetDesc = RomSetDesc {
        shortname: "boblbobl",
        parent: Some("bublbobl"),
        bios: None,
        description: "Synthetic Bubble Bobble",
        year: "1986",
        manufacturer: "Taito",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 256,
            height: 224,
            refresh_hz: 59.1856,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: SYNTH_REGIONS,
    };

    fn synthetic_bublbobl_set() -> LoadedRomSet {
        let mut maincpu = vec![0x00u8; 0x8000];
        // Enable video + release subcpu ($FB40 = $54), set palette 255 ($F9FE/$F9FF) to bright red
        // ($F000 in big-endian RGBx_444), loop forever.
        let main_prog: &[u8] = &[
            0x3E, 0x54, 0x32, 0x40, 0xFB, // video_enable = true, sub_reset = false
            0x3E, 0xF0, 0x32, 0xFE, 0xF9, // pal 255 hi = 0xF0 (R=15, G=0)
            0x3E, 0x00, 0x32, 0xFF, 0xF9, // pal 255 lo = 0x00 (B=0)
            0x18, 0xFE, // JR $
        ];
        maincpu[..main_prog.len()].copy_from_slice(main_prog);

        let mut subcpu = vec![0x00u8; 0x8000];
        subcpu[0] = 0x18;
        subcpu[1] = 0xFE;

        // Audio CPU enables YM2203 SSG channel A tone.
        let mut audiocpu = vec![0x00u8; 0x8000];
        let audio_prog: &[u8] = &[
            0x3E, 0x07, 0x32, 0x00, 0x90, // YM2203 reg 7 (mixer)
            0x3E, 0x3E, 0x32, 0x01, 0x90, // enable tone A
            0x3E, 0x00, 0x32, 0x00, 0x90, // tone A lo
            0x3E, 0x50, 0x32, 0x01, 0x90, // period 0x50
            0x3E, 0x08, 0x32, 0x00, 0x90, // vol A
            0x3E, 0x0F, 0x32, 0x01, 0x90, // max vol
            0x18, 0xFE, // JR $
        ];
        audiocpu[..audio_prog.len()].copy_from_slice(audio_prog);

        let gfx1 = vec![0xFFu8; 0x80000];

        let zip = build_stored_zip(&[
            ("main.bin", &maincpu),
            ("sub.bin", &subcpu),
            ("audio.bin", &audiocpu),
            ("gfx.bin", &gfx1),
        ]);
        load_rom_set(&SYNTH_DESC, &zip, &EmptyRomSource).expect("load synthetic bublbobl")
    }

    #[test]
    fn catalog_and_synthetic_step_and_savestate_determinism() {
        assert_eq!(ROM_SETS.len(), 25);
        assert_eq!(BUBLBOBL_DESC.driver_id, DRIVER_ID);
        assert_eq!(TOKIO_DESC.driver_id, DRIVER_ID);

        let rom_set = synthetic_bublbobl_set();
        let mut drv = create_driver(&rom_set, &DriverConfig::default()).expect("driver");
        let input = FrameInput::default();
        drv.step_frame(&input, true, true);

        let vf = drv.video_frame();
        assert_eq!((vf.width, vf.height), (256, 224));
        // Background fill uses palette 255 -> bright red (255, 0, 0, 255).
        assert_eq!(&vf.rgba[0..4], &[255, 0, 0, 255]);
        assert!(!drv.audio_samples().is_empty());

        let mut saver = StateIo::save();
        drv.state(&mut saver);
        assert!(saver.failed().is_none());
        let blob = saver.into_bytes();

        for _ in 0..3 {
            drv.step_frame(&input, true, true);
        }
        let expected_video = drv.video_frame().rgba.to_vec();
        let expected_audio = drv.audio_samples().to_vec();

        let mut loader = StateIo::load(blob);
        drv.state(&mut loader);
        assert!(loader.failed().is_none());
        for _ in 0..3 {
            drv.step_frame(&input, true, true);
        }
        assert_eq!(drv.video_frame().rgba, expected_video.as_slice());
        assert_eq!(drv.audio_samples(), expected_audio.as_slice());
    }

    #[test]
    fn sound_nmi_re_enable_delivers_pending_latch_command() {
        let mut maincpu = vec![0x00u8; 0x8000];
        // Write 0x42 to the main->sound latch ($FA00) immediately on boot, before the audio CPU
        // has enabled sound NMI via $B001.
        let main_prog: &[u8] = &[
            0x3E, 0x42, // LD A, $42
            0x32, 0x00, 0xFA, // LD ($FA00), A
            0x18, 0xFE, // JR $
        ];
        maincpu[..main_prog.len()].copy_from_slice(main_prog);

        let mut subcpu = vec![0x00u8; 0x8000];
        subcpu[..2].copy_from_slice(&[0x18, 0xFE]);

        let mut audiocpu = vec![0x00u8; 0x8000];
        // Audio CPU enables sound NMI ($B001) while a command is already pending in the latch,
        // matching the real Bubble Bobble audio ROM ($02A3/$02B0) window.
        let audio_boot: &[u8] = &[
            0x31, 0x00, 0x8F, // LD SP, $8F00
            0x32, 0x01, 0xB0, // LD ($B001), A  (enable sound NMI)
            0x18, 0xFE, // JR $
        ];
        audiocpu[..audio_boot.len()].copy_from_slice(audio_boot);

        // NMI handler at $0066: disable NMI ($B002), read command ($B000), record command & count
        // in audio RAM ($8000/$8001), re-enable NMI ($B001), RETN.
        let audio_nmi: &[u8] = &[
            0x32, 0x02, 0xB0, // LD ($B002), A
            0x3A, 0x00, 0xB0, // LD A, ($B000)
            0x32, 0x00, 0x80, // LD ($8000), A
            0x21, 0x01, 0x80, // LD HL, $8001
            0x34, // INC (HL)
            0x32, 0x01, 0xB0, // LD ($B001), A
            0xED, 0x45, // RETN
        ];
        audiocpu[0x0066..0x0066 + audio_nmi.len()].copy_from_slice(audio_nmi);

        let gfx1 = vec![0xFFu8; 0x80000];
        let zip = build_stored_zip(&[
            ("main.bin", &maincpu),
            ("sub.bin", &subcpu),
            ("audio.bin", &audiocpu),
            ("gfx.bin", &gfx1),
        ]);
        let rom_set = load_rom_set(&SYNTH_DESC, &zip, &EmptyRomSource).expect("load synthetic");
        let mut board = BublboblBoard::new(&rom_set, &DriverConfig::default()).expect("board");

        let input = FrameInput::default();
        board.step_frame(&input, false, false);
        assert_eq!(board.audio_ram[0], 0x42, "pending command must fire NMI on $B001 enable");
        assert_eq!(board.audio_ram[1], 1, "NMI handler must execute once for first command");
        assert!(!board.main_to_sound_pending, "latch semaphore must clear after $B000 read");

        // Follow-up command written while NMI is enabled must also trigger NMI cleanly.
        board.main_write(0xFA00, 0x99, 0);
        board.step_frame(&input, false, false);
        assert_eq!(board.audio_ram[0], 0x99, "second command must be delivered via NMI");
        assert_eq!(board.audio_ram[1], 2, "NMI handler must execute for second command");
        assert!(!board.main_to_sound_pending);
    }

    #[test]
    fn native_per_chip_buffers_resample_cleanly_to_output_rate() {
        let rom_set = synthetic_bublbobl_set();
        let mut board = BublboblBoard::new(&rom_set, &DriverConfig::default()).expect("board");
        let input = FrameInput::default();
        board.step_frame(&input, false, true);

        // One frame = 264 * 192 = 50,688 audio cycles @ 3 MHz:
        // YM2203 (default prescaler 72) and YM3526 (72) each emit 50,688 / 72 = 704 native samples,
        // linearly resampled to floor(50,688 * 44,100 / 3,000,000) = 745 stereo frames (1,490 i16).
        assert_eq!(board.ym2203_buf.len(), 704);
        assert_eq!(board.ym3526_buf.len(), 704);
        assert_eq!(board.audio_samples().len(), 745 * 2);
        let peak = board.audio_samples().iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        assert!(peak > 0, "expected active resampled YM2203 SSG tone");
    }
}
