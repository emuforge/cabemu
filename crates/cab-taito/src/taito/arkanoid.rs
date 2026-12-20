//! Taito Arkanoid arcade board driver (`arkanoid`, `arkatour`, `tetrsark`, `hexa`, and clones).
//!
//! Hardware overview (from audited MAME `mame0289` BSD-3-Clause sources
//! `src/mame/taito/arkanoid.cpp`, `arkanoid.h`, `arkanoid_m.cpp`, `arkanoid_v.cpp`,
//! and `src/mame/shared/taito68705.cpp`):
//! - Main CPU: Zilog Z80 @ 6 MHz (`12 MHz / 2`).
//! - Security / Input MCU: Motorola MC68705P5 / MC68705P3 @ 3 MHz XTAL (750 kHz E-clock)
//!   bridged via bidirectional 8-bit latches and Port C handshaking (`PC0`/`PC1` semaphore
//!   inputs, `PC2`/`PC3` latch control outputs), with Port B reading the multiplexed spinner.
//! - Audio: Yamaha YM2149F (pin 26 low) or General Instrument AY-3-8910A @ 3 MHz, with I/O
//!   Port B reading DIP switches (and Port A reading inputs on `tetrsark` / `hexa`).
//! - Video: 256x224 visible (`y = 16..240` of 384x264 raster at 59.1856 Hz), 32x32 8x8 3bpp
//!   planar background tilemap, 16 hardware 8x16 sprites (each composed of two 8x8 tiles),
//!   and 3-PROM 12-bit RGB444 palette (512 entries on Arkanoid, 256 entries on Hexa).
//! - Controls: Vaus spinner / dial driven by `FrameInput.pointer` deltas, digital
//!   `LEFT`/`RIGHT` buttons, and analog stick X axis, plus `BTN1` (or left mouse button),
//!   `START`, and `COIN`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_m6805::{Bus as M6805Bus, Cpu as M6805Cpu, Model as M6805Model, port as m6805_port};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Taito Arkanoid hardware.
pub const DRIVER_ID: &str = "arkanoid";

/// Native unrotated framebuffer width in pixels.
pub const SCREEN_WIDTH: usize = 256;
/// Native unrotated framebuffer height in pixels.
pub const SCREEN_HEIGHT: usize = 224;

/// Total horizontal pixels per scanline (`384` at 6 MHz pixel clock).
const HTOTAL: u32 = 384;
/// Total scanlines per frame (`264`, visible `y = 16..240`).
const VTOTAL: u32 = 264;
/// Exact Z80 T-states per video frame (`384 * 264 = 101,376` at 6 MHz = `59.185606 Hz`).
const Z80_CYCLES_PER_FRAME: u32 = HTOTAL * VTOTAL;
/// Master Z80 clock in Hz (`12 MHz / 2`).
const Z80_CLOCK_HZ: u64 = 6_000_000;
/// PSG clock in Hz (`12 MHz / 4`).
const PSG_CLOCK_HZ: u64 = 3_000_000;
/// Ratio of Z80 T-states to MC68705 internal E-clock cycles (`6 MHz / (3 MHz / 4) = 8`).
const Z80_TO_MCU_DIV: u64 = 8;

/// Hardware board sub-variant determined from the loaded ROM set shortname.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum BoardVariant {
    /// Original Taito PCB with MC68705P5/P3 MCU and YM2149F.
    StandardMcu = 0,
    /// Bootleg PCB with MC68705P3 MCU and AY-3-8910A (`ark1ball`).
    McuAy8910 = 1,
    /// Bootleg PCB without MCU (`arkangc`, `arkblock`, `arkaboot`, `arkatayt`, `arktayt2`).
    Bootleg = 2,
    /// Bootleg PCB with `arkangc2` `$D008` read kludge.
    BootlegGc2 = 3,
    /// Bootleg PCB with `arkbloc2` `$D008` paddle bit 5 kludge.
    BootlegBloc2 = 4,
    /// Bootleg PCB with `arkgcbl` / `arkgcbla` protection kludge and AY-3-8910A.
    BootlegGcbl = 5,
    /// Bootleg PCB with `paddle2` protection kludge.
    BootlegPaddle2 = 6,
    /// Tetris on Arkanoid hardware (`tetrsark`, `tetrsark2`).
    Tetrsark = 7,
    /// Hexa on Arkanoid-derived hardware (`hexa`).
    Hexa = 8,
}

impl BoardVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "ark1ball" => Self::McuAy8910,
            "arkangc" | "arkblock" | "arkaboot" | "arkatayt" | "arktayt2" => Self::Bootleg,
            "arkangc2" => Self::BootlegGc2,
            "arkbloc2" => Self::BootlegBloc2,
            "arkgcbl" | "arkgcbla" => Self::BootlegGcbl,
            "paddle2" => Self::BootlegPaddle2,
            "tetrsark" | "tetrsark2" => Self::Tetrsark,
            "hexa" => Self::Hexa,
            _ => Self::StandardMcu,
        }
    }

    fn uses_ay38910(self, shortname: &str) -> bool {
        matches!(self, Self::McuAy8910 | Self::BootlegGcbl | Self::Hexa)
            || matches!(shortname, "arkatayt" | "arktayt2")
    }

    fn is_japan_dsw(shortname: &str) -> bool {
        matches!(
            shortname,
            "arkanoidj"
                | "arkanoidja"
                | "arkanoidjb"
                | "arkanoidjbl"
                | "arkanoidjbl2"
                | "ark1ball"
                | "arkatayt"
                | "arktayt2"
                | "arkangc"
                | "arkangc2"
                | "arkblock"
                | "arkbloc2"
                | "arkgcbl"
                | "arkgcbla"
                | "paddle2"
                | "arkaboot"
        )
    }

    fn has_bootleg_kludge(self) -> bool {
        matches!(
            self,
            Self::BootlegGc2 | Self::BootlegBloc2 | Self::BootlegGcbl | Self::BootlegPaddle2
        )
    }
}

/// MC68705P3/P5 MCU and Taito Arkanoid semaphore/latch interface state.
#[derive(Clone, Debug)]
struct ArkanoidMcu {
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
    pc_output: u8,
    /// Pending external Port B input byte (selected player's spinner value).
    port_b_input: u8,
    /// Last Main Z80 cycle synced with the MCU (prevents catch-up bursts after MCU reset).
    last_z80_sync: u64,
}

impl ArkanoidMcu {
    fn new(rom_opt: Option<&[u8]>) -> Self {
        let mut rom = [0xFFu8; 0x800];
        let enabled = if let Some(src) = rom_opt {
            let len = src.len().min(0x800);
            rom[..len].copy_from_slice(&src[..len]);
            // Verify the MCU image is actually programmed (not all 0x00 or 0xFF).
            src.iter().any(|&b| b != 0x00 && b != 0xFF)
        } else {
            false
        };
        let mut mcu = Self {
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
            pc_output: 0xFF,
            port_b_input: 0x00,
            last_z80_sync: 0,
        };
        mcu.hard_reset();
        mcu
    }

    fn hard_reset(&mut self) {
        self.reset_input = false;
        self.latch_driven = false;
        self.host_flag = false;
        self.mcu_flag = false;
        self.host_latch = 0xFF;
        self.mcu_latch = 0xFF;
        self.pa_output = 0xFF;
        self.pc_output = 0xFF;
        self.last_z80_sync = 0;
        self.cpu = M6805Cpu::new(M6805Model::Mc68705P3);
        if self.enabled {
            let mut cpu = std::mem::replace(&mut self.cpu, M6805Cpu::new(M6805Model::Mc68705P3));
            let mut bus = ArkanoidMcuBus { mcu: self };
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
            let mut bus = ArkanoidMcuBus { mcu: self };
            cpu.reset(&mut bus);
            self.cpu = cpu;
        }
    }

    fn host_write(&mut self, data: u8) {
        if !self.reset_input {
            self.host_flag = true;
        }
        self.host_latch = data;
    }

    fn host_read(&mut self) -> u8 {
        let result = self.mcu_latch;
        self.mcu_flag = false;
        result
    }

    /// Returns bits 6..7 of `$D00C` (`SYSTEM`): bit 6 = `!host_flag`, bit 7 = `!mcu_flag`.
    #[inline]
    fn semaphore_bits(&self) -> u8 {
        let host_bit = if self.host_flag { 0x00 } else { 0x40 };
        let mcu_bit = if self.mcu_flag { 0x00 } else { 0x80 };
        host_bit | mcu_bit
    }

    #[inline]
    fn pa_value(&self) -> u8 {
        self.pa_output & if self.latch_driven { self.host_latch } else { 0xFF }
    }

    fn run_to_z80(&mut self, z80_at: u64, port_b_input: u8) {
        let delta_z80 = z80_at.saturating_sub(self.last_z80_sync);
        let mcu_delta = delta_z80 / Z80_TO_MCU_DIV;
        if mcu_delta == 0 {
            return;
        }
        self.last_z80_sync += mcu_delta * Z80_TO_MCU_DIV;
        if !self.enabled || self.reset_input {
            return;
        }
        self.port_b_input = port_b_input;
        let target_cycles = self.cpu.cycles() + mcu_delta;
        let mut cpu = std::mem::replace(&mut self.cpu, M6805Cpu::new(M6805Model::Mc68705P3));
        {
            let mut bus = ArkanoidMcuBus { mcu: self };
            cpu.run(&mut bus, target_cycles);
        }
        self.cpu = cpu;
    }
}

impl Stateful for ArkanoidMcu {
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
        self.pc_output.state(io);
        self.port_b_input.state(io);
        self.last_z80_sync.state(io);
    }
}

struct ArkanoidMcuBus<'a> {
    mcu: &'a mut ArkanoidMcu,
}

impl M6805Bus for ArkanoidMcuBus<'_> {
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
            m6805_port::B => self.mcu.port_b_input,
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
            m6805_port::A => {
                self.mcu.pa_output = value;
            }
            m6805_port::C => {
                let old_pa = self.mcu.pa_value();
                let old_pc = self.mcu.pc_output;
                // Bit 2: host latch enable (low) and rising-edge host semaphore clear.
                if (value & 0x04) != 0 {
                    self.mcu.latch_driven = false;
                    if (old_pc & 0x04) == 0 {
                        self.mcu.host_flag = false;
                    }
                } else {
                    self.mcu.latch_driven = true;
                }
                // Bit 3: low sets MCU semaphore; falling edge latches Port A into mcu_latch.
                if (value & 0x08) == 0 {
                    if !self.mcu.reset_input {
                        self.mcu.mcu_flag = true;
                    }
                    if (old_pc & 0x08) != 0 {
                        self.mcu.mcu_latch = old_pa;
                    }
                }
                self.mcu.pc_output = value;
            }
            _ => {}
        }
    }

    fn irq(&mut self, _at: u64) -> bool {
        self.mcu.host_flag
    }
}

/// Complete Taito Arkanoid arcade board state.
pub struct ArkanoidBoard {
    rom_set: &'static RomSetDesc,
    variant: BoardVariant,
    config: DriverConfig,
    input: FrameInput,

    /// Main Z80 program ROM (64 KiB on Arkanoid, 96 KiB on Hexa/Tetrsark).
    prg_rom: Vec<u8>,
    /// Pre-decoded 8x8 3bpp tiles (4096 tiles * 64 chunky pixels = 256 KiB).
    tiles: Vec<u8>,
    /// Static RGB444 palette decoded from the 3 color PROMs (512 entries, or 256 for Hexa).
    palette: Palette,
    palette_entries: usize,

    /// Main Z80 CPU.
    cpu: Z80Cpu,
    /// Optional MC68705P3/P5 security and spinner MCU.
    mcu: ArkanoidMcu,
    /// YM2149F or AY-3-8910A PSG.
    psg: Ym2149,
    psg_addr: u8,
    uses_ay38910: bool,

    /// Work RAM (`$C000..=$C7FF`, 2 KiB).
    work_ram: [u8; 0x800],
    /// Video tilemap RAM (`$E000..=$E7FF`, 2 KiB = 32x32 * 2 bytes).
    video_ram: [u8; 0x800],
    /// Sprite and scratch RAM (`$E800..=$EFFF`, 2 KiB; sprites at `$E800..=$E83F`).
    sprite_ram: [u8; 0x800],

    /// Control latch state from `$D008`.
    flip_x: bool,
    flip_y: bool,
    paddle_select: bool,
    gfx_bank: u8,
    palette_bank: u8,
    rom_bank: u8,

    /// Bootleg protection command latch.
    bootleg_cmd: u8,
    /// Latched PC of the Z80 instruction currently executing (for bootleg PC-checked kludges).
    last_fetch_pc: u16,

    /// VBlank IRQ line state (`HOLD_LINE` cleared on Z80 interrupt acknowledge).
    irq_pending: bool,
    /// Accumulated Vaus spinner / dial positions for P1 and P2 (`0..=255` wrapping counter).
    paddle_pos: [u8; 2],
    /// Fractional spinner accumulators in 1/256 count units.
    paddle_frac: [i32; 2],

    /// Audio clock/sample resampler state.
    psg_cycle_accum: u64,
    audio_sample_accum: u64,
    mono_scratch: Vec<i16>,
    audio_mixer: AudioMixer,

    /// Native 256x224 RGBA8888 framebuffer.
    framebuffer: Framebuffer,
    frame_count: u64,
}

impl ArkanoidBoard {
    /// Constructs a new [`ArkanoidBoard`] from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`, `gfx1`) are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let shortname = rom_set.desc.shortname;
        let variant = BoardVariant::from_shortname(shortname);
        let uses_ay38910 = variant.uses_ay38910(shortname);

        let main_src = rom_set.region("maincpu").ok_or_else(|| {
            format!("arkanoid: missing required 'maincpu' region for {shortname}")
        })?;
        let mut prg_rom = vec![0u8; main_src.len().max(0x10000)];
        prg_rom[..main_src.len()].copy_from_slice(main_src);
        if shortname == "tetrsark" {
            for byte in prg_rom.iter_mut().take(0x8000) {
                *byte ^= 0x94;
            }
        }

        let gfx_src = rom_set
            .region("gfx1")
            .ok_or_else(|| format!("arkanoid: missing required 'gfx1' region for {shortname}"))?;
        let tiles = decode_tiles(gfx_src);

        let proms = rom_set.region("proms").unwrap_or(&[]);
        let (palette, palette_entries) = decode_palette(proms, variant == BoardVariant::Hexa);

        // Only mount the MC68705 MCU when the descriptor provides the authentic "mcu:mcu" region
        // (tetrsark has an unprogrammed "mcu" placeholder and uses the bootleg memory map).
        let mcu_rom = if matches!(variant, BoardVariant::StandardMcu | BoardVariant::McuAy8910) {
            rom_set.region("mcu:mcu")
        } else {
            None
        };
        let mcu = ArkanoidMcu::new(mcu_rom);

        let psg = if uses_ay38910 { Ym2149::ay38910() } else { Ym2149::new() };

        let mut board = Self {
            rom_set: rom_set.desc,
            variant,
            config: *config,
            input: FrameInput::default(),
            prg_rom,
            tiles,
            palette,
            palette_entries,
            cpu: crate::z80::power_on(),
            mcu,
            psg,
            psg_addr: 0,
            uses_ay38910,
            work_ram: [0; 0x800],
            video_ram: [0; 0x800],
            sprite_ram: [0; 0x800],
            flip_x: false,
            flip_y: false,
            paddle_select: false,
            gfx_bank: 0,
            palette_bank: 0,
            rom_bank: 0,
            bootleg_cmd: 0,
            last_fetch_pc: 0,
            irq_pending: false,
            paddle_pos: [0x80; 2],
            paddle_frac: [0; 2],
            psg_cycle_accum: 0,
            audio_sample_accum: 0,
            mono_scratch: Vec::with_capacity(1024),
            audio_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            framebuffer: Framebuffer::new(SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
            frame_count: 0,
        };
        board.reset();
        Ok(board)
    }

    fn update_paddles(&mut self) {
        let sens = i32::from(self.config.analog_sensitivity_pct.clamp(25, 300));

        // Player 1: pointer delta + analog stick X + digital LEFT/RIGHT.
        let mut delta_p1_q8 = 0i32;
        if self.input.pointer.dx.abs() > f32::EPSILON {
            // Pointer deltas are normalized screen units; scale into spinner counts.
            delta_p1_q8 += (self.input.pointer.dx * 160.0 * (sens as f32 / 100.0) * 256.0) as i32;
        }
        let axis_x0 = i32::from(self.input.axes[0][0]);
        if axis_x0.abs() > 4096 {
            delta_p1_q8 += (axis_x0 * 5 * sens) / (32767 * 100) * 256
                + ((axis_x0 * 5 * sens * 256) / (32767 * 100)) % 256;
        }
        let p1 = self.input.pads[0];
        if p1.has(ArcadePad::LEFT) {
            delta_p1_q8 -= (4 * 256 * sens) / 100;
        }
        if p1.has(ArcadePad::RIGHT) {
            delta_p1_q8 += (4 * 256 * sens) / 100;
        }
        self.paddle_frac[0] += delta_p1_q8;
        let step0 = self.paddle_frac[0] / 256;
        self.paddle_frac[0] -= step0 * 256;
        self.paddle_pos[0] = self.paddle_pos[0].wrapping_add(step0 as u8);

        // Player 2: analog stick X + digital LEFT/RIGHT.
        let mut delta_p2_q8 = 0i32;
        let axis_x1 = i32::from(self.input.axes[1][0]);
        if axis_x1.abs() > 4096 {
            delta_p2_q8 += (axis_x1 * 5 * sens * 256) / (32767 * 100);
        }
        let p2 = self.input.pads[1];
        if p2.has(ArcadePad::LEFT) {
            delta_p2_q8 -= (4 * 256 * sens) / 100;
        }
        if p2.has(ArcadePad::RIGHT) {
            delta_p2_q8 += (4 * 256 * sens) / 100;
        }
        self.paddle_frac[1] += delta_p2_q8;
        let step1 = self.paddle_frac[1] / 256;
        self.paddle_frac[1] -= step1 * 256;
        self.paddle_pos[1] = self.paddle_pos[1].wrapping_add(step1 as u8);
    }

    #[inline]
    fn active_paddle(&self) -> u8 {
        self.paddle_pos[usize::from(self.paddle_select)]
    }

    fn read_dsw(&self) -> u8 {
        if self.input.dip_a != 0 {
            return self.input.dip_a;
        }
        if self.config.dip_a != 0 {
            return self.config.dip_a;
        }
        match self.variant {
            BoardVariant::Tetrsark => {
                // Port B: P2 controls in bits 0..3 (active low) + DSW in bits 4..7.
                let p2 = self.input.pads[1];
                let mut v = 0xDFu8; // Upright (0x10), Demo sound ON (0x00), 1C/1C (0xC0)
                if p2.has(ArcadePad::DOWN) {
                    v &= !0x01;
                }
                if p2.has(ArcadePad::LEFT) {
                    v &= !0x02;
                }
                if p2.has(ArcadePad::RIGHT) {
                    v &= !0x04;
                }
                if p2.has(ArcadePad::BTN1) {
                    v &= !0x08;
                }
                v
            }
            BoardVariant::Hexa => {
                // Default Hexa DIPs: 1C/1C (0x03), flip off (0x08), Easy (0x30), 2 (0x40), Demo ON (0x80).
                let mut v = 0xFBu8;
                match self.config.difficulty {
                    Difficulty::Hard => v = (v & !0x30) | 0x10,
                    Difficulty::Hardest => v &= !0x30,
                    Difficulty::Normal => v = (v & !0x30) | 0x20,
                    _ => {}
                }
                v
            }
            _ => {
                // Standard Arkanoid DIP bank:
                // bit 0: Continue (0=Yes), bit 1: Flip (1=Off), bit 2: Service (1=Off),
                // bit 3: Difficulty (1=Easy, 0=Hard), bit 4: Bonus 20K/60K+ (1),
                // bit 5: Lives 3 (1), bits 6..7: Coinage / Cabinet.
                let mut v = if BoardVariant::is_japan_dsw(self.rom_set.shortname) {
                    0x7Eu8 // Upright (bit 7 = 0), 1C/1C (bit 6 = 1)
                } else {
                    0xFEu8 // World/US 1C/1C (bits 6..7 = 0xC0)
                };
                if matches!(self.config.difficulty, Difficulty::Hard | Difficulty::Hardest) {
                    v &= !0x08;
                }
                if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
                    v &= !0x04;
                }
                v
            }
        }
    }

    fn read_psg_port_a(&self) -> u8 {
        match self.variant {
            BoardVariant::Tetrsark => {
                let p1 = self.input.pads[0];
                let p2 = self.input.pads[1];
                let mut v = 0xFFu8;
                if p1.has(ArcadePad::DOWN) {
                    v &= !0x01;
                }
                if p1.has(ArcadePad::LEFT) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::RIGHT) {
                    v &= !0x04;
                }
                if p1.has(ArcadePad::BTN1) {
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
            BoardVariant::Hexa => {
                let p1 = self.input.pads[0];
                let mut v = 0xFFu8;
                if p1.has(ArcadePad::UP) {
                    v &= !0x01;
                }
                if p1.has(ArcadePad::DOWN) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::LEFT) {
                    v &= !0x04;
                }
                if p1.has(ArcadePad::RIGHT) {
                    v &= !0x08;
                }
                if p1.has(ArcadePad::BTN1) {
                    v &= !0x10;
                }
                if p1.has(ArcadePad::START) {
                    v &= !0x20;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x40;
                }
                if p1.has(ArcadePad::BTN2) {
                    v &= !0x80;
                }
                v
            }
            _ => 0xFF,
        }
    }

    fn read_system(&self) -> u8 {
        if self.variant == BoardVariant::Tetrsark {
            return 0xFF;
        }
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        // Bits 0..3 active low, bits 4..5 active high (COIN1/COIN2), bits 6..7 MCU semaphores.
        let mut v = 0x0Fu8;
        if p1.has(ArcadePad::START) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x04;
        }
        if p1.has(ArcadePad::COIN) {
            v |= 0x10;
        }
        if p2.has(ArcadePad::COIN) {
            v |= 0x20;
        }
        if self.mcu.enabled {
            v |= self.mcu.semaphore_bits();
        } else {
            v |= 0xC0;
        }
        v
    }

    fn read_buttons(&self) -> u8 {
        if self.variant == BoardVariant::Tetrsark {
            return 0xFF;
        }
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::BTN1) || self.input.pointer.left {
            v &= !0x01;
        }
        if p2.has(ArcadePad::BTN1) {
            v &= !0x04;
        }
        v
    }

    fn read_psg_data(&self) -> u8 {
        let reg = self.psg_addr & 0x0F;
        let mixer = self.psg.read(7);
        match reg {
            14 => {
                let port_a = self.read_psg_port_a();
                if (mixer & 0x40) != 0 { self.psg.port_a_out() & port_a } else { port_a }
            }
            15 => {
                let port_b = self.read_dsw();
                if (mixer & 0x80) != 0 { self.psg.port_b_out() & port_b } else { port_b }
            }
            _ => self.psg.read(reg),
        }
    }

    fn sync_mcu(&mut self, z80_at: u64) {
        if self.mcu.enabled {
            let paddle = self.active_paddle();
            self.mcu.run_to_z80(z80_at, paddle);
        }
    }

    fn write_d008(&mut self, data: u8, z80_at: u64) {
        self.flip_x = (data & 0x01) != 0;
        self.flip_y = (data & 0x02) != 0;
        match self.variant {
            BoardVariant::Hexa => {
                self.rom_bank = (data >> 4) & 0x01;
                self.gfx_bank = (data >> 5) & 0x01;
            }
            BoardVariant::Tetrsark => {
                self.paddle_select = (data & 0x04) != 0;
                self.gfx_bank = (data >> 5) & 0x01;
                self.palette_bank = (data >> 6) & 0x01;
            }
            _ => {
                self.paddle_select = (data & 0x04) != 0;
                self.gfx_bank = (data >> 5) & 0x01;
                self.palette_bank = (data >> 6) & 0x01;
                if self.mcu.enabled {
                    self.sync_mcu(z80_at);
                    // Bit 7 active-low MCU reset line (0 = reset asserted, 1 = running).
                    self.mcu.set_reset_line((data & 0x80) == 0);
                }
            }
        }
    }

    fn bootleg_d008_r(&self) -> u8 {
        let paddle = self.active_paddle();
        let bit5 = u8::from(paddle < 0x40) << 5;
        match self.variant {
            BoardVariant::BootlegGc2 => 0x02,
            BoardVariant::BootlegBloc2 => bit5,
            BoardVariant::BootlegGcbl => 0x02 | bit5,
            BoardVariant::BootlegPaddle2 => 0x0F | bit5,
            _ => 0xFF,
        }
    }

    fn bootleg_d018_w(&mut self, data: u8) {
        self.bootleg_cmd = 0x00;
        match self.variant {
            BoardVariant::BootlegGcbl => {
                if (data == 0x8A && self.last_fetch_pc == 0x9661)
                    || (data == 0xFF && self.last_fetch_pc == 0x9670)
                {
                    self.bootleg_cmd = data;
                }
            }
            BoardVariant::BootlegPaddle2 => {
                let keep = matches!(
                    (data, self.last_fetch_pc),
                    (0x24, 0xBD7A)
                        | (0x36, 0x7C4C)
                        | (0x38, 0x7B87)
                        | (0x8A, 0x9661)
                        | (0xC3, 0xBD8A)
                        | (0xE3, 0x67E9)
                        | (0xF7, 0x0349)
                        | (0xFF, 0x9670)
                );
                if keep {
                    self.bootleg_cmd = data;
                }
            }
            _ => {}
        }
    }

    fn bootleg_f002_r(&self) -> u8 {
        match self.variant {
            BoardVariant::BootlegGcbl => match self.bootleg_cmd {
                0x8A => 0xA5,
                0xFF => 0xE2,
                _ => 0x00,
            },
            BoardVariant::BootlegPaddle2 => match self.bootleg_cmd {
                0x24 => 0x9B,
                0x36 => 0x2D,
                0x38 => 0xF3,
                0x8A => 0xA5,
                0xC3 => 0x1D,
                0xE3 => 0x61,
                0xF7 => 0x00,
                0xFF => 0xE2,
                _ => 0x00,
            },
            _ => 0x00,
        }
    }

    fn z80_read(&mut self, addr: u16, at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.prg_rom[usize::from(addr)],
            0x8000..=0xBFFF => {
                if self.variant == BoardVariant::Hexa {
                    let off =
                        0x10000 + usize::from(self.rom_bank) * 0x4000 + usize::from(addr - 0x8000);
                    self.prg_rom.get(off).copied().unwrap_or(0xFF)
                } else {
                    self.prg_rom[usize::from(addr)]
                }
            }
            0xC000..=0xCFFF => self.work_ram[usize::from(addr & 0x07FF)],
            0xD000..=0xDFFF => match addr & 0x001C {
                0x0000 => {
                    if (addr & 1) == 1 {
                        self.read_psg_data()
                    } else {
                        0xFF
                    }
                }
                0x0008 => {
                    if self.variant.has_bootleg_kludge() {
                        self.bootleg_d008_r()
                    } else {
                        0xFF
                    }
                }
                0x000C => {
                    self.sync_mcu(at);
                    self.read_system()
                }
                0x0010 => self.read_buttons(),
                0x0018 => {
                    if self.mcu.enabled {
                        self.sync_mcu(at);
                        self.mcu.host_read()
                    } else {
                        self.active_paddle()
                    }
                }
                _ => 0xFF,
            },
            0xE000..=0xE7FF => self.video_ram[usize::from(addr - 0xE000)],
            0xE800..=0xEFFF => self.sprite_ram[usize::from(addr - 0xE800)],
            0xF002 if self.variant.has_bootleg_kludge() => self.bootleg_f002_r(),
            // Unmapped $F000-$FFFF must return 0x00 (avoids original Arkanoid final-boss collision bug).
            0xF000..=0xFFFF => 0x00,
        }
    }

    fn z80_write(&mut self, addr: u16, val: u8, at: u64) {
        match addr {
            0xC000..=0xCFFF => self.work_ram[usize::from(addr & 0x07FF)] = val,
            0xD000..=0xDFFF => match addr & 0x0018 {
                0x0000 => {
                    if (addr & 1) == 0 {
                        self.psg_addr = val & 0x0F;
                    } else {
                        self.psg.write(self.psg_addr, val);
                    }
                }
                0x0008 => self.write_d008(val, at),
                0x0010 => {
                    // Watchdog reset.
                }
                0x0018 => {
                    if self.mcu.enabled {
                        self.sync_mcu(at);
                        self.mcu.host_write(val);
                    } else if self.variant.has_bootleg_kludge() {
                        self.bootleg_d018_w(val);
                    }
                }
                _ => {}
            },
            0xE000..=0xE7FF => self.video_ram[usize::from(addr - 0xE000)] = val,
            0xE800..=0xEFFF => self.sprite_ram[usize::from(addr - 0xE800)] = val,
            _ => {}
        }
    }

    fn render_frame(&mut self) {
        let rgba = self.framebuffer.rgba_mut();
        let tile_count = self.tiles.len() / 64;
        if tile_count == 0 {
            self.framebuffer.clear([0, 0, 0, 0xFF]);
            return;
        }
        let tile_mask = tile_count - 1;
        let pal_mask = self.palette_entries.saturating_sub(1);
        let gfx_bank = usize::from(self.gfx_bank);
        let pal_bank = usize::from(self.palette_bank);

        // 1. Render 32x32 8x8 background tilemap, cropped to visible y = 16..240.
        for vis_y in 0..SCREEN_HEIGHT {
            let full_y = vis_y + 16;
            let src_y = if self.flip_y { 255 - full_y } else { full_y };
            let tile_row = src_y >> 3;
            let py = src_y & 7;
            let dst_row = vis_y * SCREEN_WIDTH * 4;

            for vis_x in 0..SCREEN_WIDTH {
                let src_x = if self.flip_x { 255 - vis_x } else { vis_x };
                let tile_col = src_x >> 3;
                let px = src_x & 7;

                let offs = (tile_row * 32 + tile_col) * 2;
                let attr = self.video_ram[offs];
                let code_lo = self.video_ram[offs + 1];
                let code =
                    (usize::from(code_lo) | (usize::from(attr & 0x07) << 8) | (gfx_bank << 11))
                        & tile_mask;
                let color_base = (usize::from(attr >> 3) + pal_bank * 32) * 8;
                let pen = usize::from(self.tiles[code * 64 + py * 8 + px]);
                let c = self.palette.get((color_base + pen) & pal_mask);
                let dst = dst_row + vis_x * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }

        // Hexa has no hardware sprites.
        if self.variant == BoardVariant::Hexa {
            return;
        }

        // 2. Render 16 hardware sprites ($E800..=$E83F, 4 bytes each, 8x16 = two 8x8 tiles).
        for offs in (0..0x40).step_by(4) {
            let mut sx = i32::from(self.sprite_ram[offs]);
            let mut sy = 248 - i32::from(self.sprite_ram[offs + 1]);
            if self.flip_x {
                sx = 248 - sx;
            }
            if self.flip_y {
                sy = 248 - sy;
            }
            let attr = self.sprite_ram[offs + 2];
            let code_lo = self.sprite_ram[offs + 3];
            let code = usize::from(code_lo) | (usize::from(attr & 0x03) << 8) | (gfx_bank << 10);
            let color_base = (usize::from(attr >> 3) + pal_bank * 32) * 8;

            let y_top = sy + if self.flip_y { 8 } else { -8 };
            let halves = [(code * 2, y_top), (code * 2 + 1, sy)];
            for (tile_code, base_y) in halves {
                let tc = tile_code & tile_mask;
                let tile_off = tc * 64;
                for ty in 0..8i32 {
                    let screen_y = base_y + ty - 16;
                    if !(0..SCREEN_HEIGHT as i32).contains(&screen_y) {
                        continue;
                    }
                    let src_y = if self.flip_y { 7 - ty } else { ty } as usize;
                    let dst_row = (screen_y as usize) * SCREEN_WIDTH * 4;
                    for tx in 0..8i32 {
                        let screen_x = sx + tx;
                        if !(0..SCREEN_WIDTH as i32).contains(&screen_x) {
                            continue;
                        }
                        let src_x = if self.flip_x { 7 - tx } else { tx } as usize;
                        let pen = usize::from(self.tiles[tile_off + src_y * 8 + src_x]);
                        if pen == 0 {
                            continue;
                        }
                        let c = self.palette.get((color_base + pen) & pal_mask);
                        let dst = dst_row + (screen_x as usize) * 4;
                        rgba[dst..dst + 4].copy_from_slice(&c);
                    }
                }
            }
        }
    }

    fn advance_audio_for_z80_cycles(&mut self, z80_cycles: u64, render_audio: bool) {
        if z80_cycles == 0 {
            return;
        }
        // Emit samples at exact DEFAULT_SAMPLE_RATE synchronized to Z80_CLOCK_HZ.
        let sample_rate = u64::from(DEFAULT_SAMPLE_RATE);
        self.audio_sample_accum += z80_cycles * sample_rate;
        let samples = (self.audio_sample_accum / Z80_CLOCK_HZ) as usize;
        self.audio_sample_accum %= Z80_CLOCK_HZ;

        if samples == 0 {
            let psg_ticks = (z80_cycles * PSG_CLOCK_HZ + self.psg_cycle_accum) / Z80_CLOCK_HZ;
            self.psg_cycle_accum =
                (z80_cycles * PSG_CLOCK_HZ + self.psg_cycle_accum) % Z80_CLOCK_HZ;
            if psg_ticks > 0 {
                self.psg.clock_many(psg_ticks as u32);
            }
            return;
        }

        let total_psg_num = z80_cycles * PSG_CLOCK_HZ + self.psg_cycle_accum;
        let total_psg = total_psg_num / Z80_CLOCK_HZ;
        self.psg_cycle_accum = total_psg_num % Z80_CLOCK_HZ;

        if !render_audio {
            if total_psg > 0 {
                self.psg.clock_many(total_psg as u32);
            }
            return;
        }

        let per_sample = total_psg / (samples as u64);
        let mut rem = total_psg % (samples as u64);
        for _ in 0..samples {
            let step = per_sample + u64::from(rem > 0);
            rem = rem.saturating_sub(1);
            if step > 0 {
                self.psg.clock_many(step as u32);
            }
            // Three channels of 10,000 each.
            let level = if self.variant == BoardVariant::Hexa {
                self.psg.output()
            } else {
                self.psg.output_tied()
            };
            let sample = (level * 10_000.0) as i16;
            self.mono_scratch.push(sample);
        }
    }
}

struct ArkanoidZ80Bus<'a> {
    board: &'a mut ArkanoidBoard,
}

impl Z80Bus for ArkanoidZ80Bus<'_> {
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        self.board.last_fetch_pc = address;
        self.board.z80_read(address, at)
    }

    fn read(&mut self, address: u16, at: u64) -> u8 {
        self.board.z80_read(address, at)
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        self.board.z80_write(address, value, at);
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.board.irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.board.irq_pending = false;
        0xFF
    }
}

impl ArcadeDriver for ArkanoidBoard {
    /// Tetris and Hexa have a joystick in place of the dial.
    fn left_stick_is_pad(&self) -> bool {
        matches!(self.rom_set().canonical_parent(), "tetrsark" | "hexa")
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        let mcu_str = if self.mcu.enabled { " + MC68705 MCU" } else { "" };
        let psg_str = if self.uses_ay38910 { "AY-3-8910A" } else { "YM2149F" };
        format!("Taito Arkanoid: Z80 @ 6 MHz{mcu_str} + {psg_str} (256x224)")
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.video_ram.fill(0);
        self.sprite_ram.fill(0);
        self.flip_x = false;
        self.flip_y = false;
        self.paddle_select = false;
        self.gfx_bank = 0;
        self.palette_bank = 0;
        self.rom_bank = 0;
        self.bootleg_cmd = 0;
        self.last_fetch_pc = 0;
        self.irq_pending = false;
        self.paddle_pos = [0x80; 2];
        self.paddle_frac = [0; 2];
        self.psg = if self.uses_ay38910 { Ym2149::ay38910() } else { Ym2149::new() };
        self.psg_addr = 0;
        self.psg_cycle_accum = 0;
        self.audio_sample_accum = 0;
        self.cpu = crate::z80::power_on();
        self.mcu.hard_reset();
        self.framebuffer.clear([0, 0, 0, 0xFF]);
        self.audio_mixer.reset();
        self.frame_count = 0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.input = *input;
        self.update_paddles();
        self.mono_scratch.clear();

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(50, 400));
        let frame_cycles = (u64::from(Z80_CYCLES_PER_FRAME) * speed_pct) / 100;
        let frame_start = self.cpu.cycles();

        for line in 0..VTOTAL {
            // Assert VBlank IRQ at start of vertical blank (line 240).
            if line == 240 {
                self.irq_pending = true;
            }

            let target = frame_start + ((u64::from(line) + 1) * frame_cycles) / u64::from(VTOTAL);
            let mut cpu = std::mem::replace(&mut self.cpu, crate::z80::power_on());
            let slice_start = cpu.cycles();
            {
                let mut bus = ArkanoidZ80Bus { board: self };
                cpu.run(&mut bus, target);
            }
            let ran = cpu.cycles().saturating_sub(slice_start);
            let now = cpu.cycles();
            self.cpu = cpu;

            // Keep MCU and PSG synchronized per scanline (264 slices/frame).
            self.sync_mcu(now);
            self.advance_audio_for_z80_cycles(ran, render_audio);
        }

        if render_video {
            self.render_frame();
        }
        if render_audio {
            let n = self.mono_scratch.len();
            self.audio_mixer.begin_frame(n);
            // MAME `arkanoid.cpp`: 0.66, and *Hexa*'s AY-3-8910 at 0.50.
            let r = if self.variant == BoardVariant::Hexa { 0.50 } else { 0.66 };
            self.audio_mixer.mix_mono(&self.mono_scratch, route(r, ssg(10_000.0)));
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
        60
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ARKN", 1, |io, _| {
            self.cpu.state(io);
            self.mcu.state(io);
            self.psg.state(io);
            self.psg_addr.state(io);
            self.work_ram.state(io);
            self.video_ram.state(io);
            self.sprite_ram.state(io);
            self.flip_x.state(io);
            self.flip_y.state(io);
            self.paddle_select.state(io);
            self.gfx_bank.state(io);
            self.palette_bank.state(io);
            self.rom_bank.state(io);
            self.bootleg_cmd.state(io);
            self.last_fetch_pc.state(io);
            self.irq_pending.state(io);
            self.paddle_pos.state(io);
            self.paddle_frac.state(io);
            self.psg_cycle_accum.state(io);
            self.audio_sample_accum.state(io);
            self.audio_mixer.state(io);
            self.frame_count.state(io);
        });
        if io.loading() {
            self.render_frame();
        }
    }
}

/// Decodes Arkanoid 3bpp planar 8x8 tiles (4096 tiles, planes at offsets `0x10000`, `0x8000`, `0`).
fn decode_tiles(gfx: &[u8]) -> Vec<u8> {
    let plane_size = 0x8000usize;
    let num_tiles = 4096usize;
    let mut out = vec![0u8; num_tiles * 64];
    for tile in 0..num_tiles {
        let base = tile * 8;
        let dst_tile = tile * 64;
        for row in 0..8 {
            let p0 = gfx.get(base + row).copied().unwrap_or(0);
            let p1 = gfx.get(plane_size + base + row).copied().unwrap_or(0);
            let p2 = gfx.get(plane_size * 2 + base + row).copied().unwrap_or(0);
            let dst_row = dst_tile + row * 8;
            for col in 0..8 {
                let shift = 7 - col;
                let pen =
                    (((p2 >> shift) & 1) << 2) | (((p1 >> shift) & 1) << 1) | ((p0 >> shift) & 1);
                out[dst_row + col] = pen;
            }
        }
    }
    out
}

/// Decodes 3-PROM 12-bit RGB444 palette (512 entries for Arkanoid, 256 for Hexa).
fn decode_palette(proms: &[u8], is_hexa: bool) -> (Palette, usize) {
    let count = if is_hexa { 256 } else { 512 };
    let mut pal = Palette::new(count);
    let stride = if is_hexa { 0x100 } else { 0x200 };
    if proms.len() >= stride * 3 {
        for i in 0..count {
            let r4 = proms[i] & 0x0F;
            let g4 = proms[stride + i] & 0x0F;
            let b4 = proms[stride * 2 + i] & 0x0F;
            pal.set_rgb(i, (r4 << 4) | r4, (g4 << 4) | g4, (b4 << 4) | b4);
        }
    } else {
        // Synthetic fallback palette when optional PROMs are absent in unit tests.
        for i in 0..count {
            let c = ((i & 7) * 36) as u8;
            pal.set_rgb(i, c, c, c);
        }
    }
    (pal, count)
}

/// Constructs a Taito Arkanoid board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing or invalid.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ArkanoidBoard::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use cab_rom::{
        EmptyRomSource, LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc,
        ScreenSpec, build_stored_zip, load_rom_set,
    };
    use forge_state::StateIo;

    use super::*;
    use crate::taito::classic_mod::arkanoid_roms::{ARKANOID_DESC, HEXA_DESC, ROM_SETS};

    static SYNTH_REGIONS: &[RomRegionDesc] = &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x10000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "main.bin",
                size: 0x10000,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "mcu:mcu",
            total_size: 0x800,
            fill_byte: 0xFF,
            entries: &[RomEntry {
                name: "mcu.bin",
                size: 0x800,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "gfx1",
            total_size: 0x18000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "gfx.bin",
                size: 0x18000,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "proms",
            total_size: 0x600,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "proms.bin",
                size: 0x600,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
    ];

    static SYNTH_DESC: RomSetDesc = RomSetDesc {
        shortname: "arkanoid",
        parent: None,
        bios: None,
        description: "Synthetic Arkanoid",
        year: "1986",
        manufacturer: "Taito",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 256,
            height: 224,
            refresh_hz: 59.1856,
            orientation: Orientation::Rotate90,
        },
        players: 2,
        buttons: 1,
        uses_pointer: true,
        uses_analog: true,
        regions: SYNTH_REGIONS,
    };

    fn synthetic_arkanoid_set() -> LoadedRomSet {
        let mut maincpu = vec![0x00u8; 0x10000];
        let prog: &[u8] = &[
            0x3E, 0x01, 0x32, 0x81, 0xE0, // tile code 1 at (0, 2) -> y=16 (visible row 0)
            0x3E, 0x08, 0x32, 0x80, 0xE0, // color 1
            0x3E, 0x07, 0x32, 0x00, 0xD0, // PSG mixer reg
            0x3E, 0x3E, 0x32, 0x01, 0xD0, // enable tone A
            0x3E, 0x00, 0x32, 0x00, 0xD0, // tone A period lo
            0x3E, 0x80, 0x32, 0x01, 0xD0, // period 0x80
            0x3E, 0x08, 0x32, 0x00, 0xD0, // vol A
            0x3E, 0x0F, 0x32, 0x01, 0xD0, // max vol
            0x18, 0xFE, // JR $
        ];
        maincpu[..prog.len()].copy_from_slice(prog);

        // Minimal MC68705P3 ROM: reset vector -> $0100, BRA -2.
        let mut mcu = vec![0x9Du8; 0x800];
        mcu[0x07FE] = 0x01;
        mcu[0x07FF] = 0x00;
        mcu[0x0100] = 0x20;
        mcu[0x0101] = 0xFE;

        // Tile 1 filled with pen 1 (plane 0 = 0xFF).
        let mut gfx1 = vec![0x00u8; 0x18000];
        for r in 0..8 {
            gfx1[8 + r] = 0xFF;
        }

        // Color PROMs: palette entry 9 = bright green.
        let mut proms = vec![0x00u8; 0x600];
        proms[0x200 + 9] = 0x0F;

        let zip = build_stored_zip(&[
            ("main.bin", &maincpu),
            ("mcu.bin", &mcu),
            ("gfx.bin", &gfx1),
            ("proms.bin", &proms),
        ]);
        load_rom_set(&SYNTH_DESC, &zip, &EmptyRomSource).expect("load synthetic arkanoid")
    }

    #[test]
    fn catalog_and_synthetic_step_and_savestate_determinism() {
        assert_eq!(ROM_SETS.len(), 25);
        assert_eq!(ARKANOID_DESC.driver_id, DRIVER_ID);
        assert_eq!(HEXA_DESC.driver_id, DRIVER_ID);

        let rom_set = synthetic_arkanoid_set();
        let mut drv = create_driver(&rom_set, &DriverConfig::default()).expect("driver");
        let mut input = FrameInput::default();
        input.pads[0].0 = ArcadePad::RIGHT;
        drv.step_frame(&input, true, true);

        let vf = drv.video_frame();
        assert_eq!((vf.width, vf.height), (256, 224));
        // Pixel (0, 0) corresponds to tile row 2 (y=16), tile 1 -> bright green (0, 255, 0, 255).
        assert_eq!(&vf.rgba[0..4], &[0, 255, 0, 255]);
        assert!(!drv.audio_samples().is_empty());

        // Save state, advance 3 frames, restore, advance 3 frames -> bit-exact match.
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
}
