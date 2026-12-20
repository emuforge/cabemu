//! Taito L-System arcade board driver (`taito_l`).
//!
//! Supports the Taito `TC0090LVC` (Z80 core + banked VRAM + dual scrolling BG +
//! RAM-tile TX + 125 sprites + 8bpp bitmap mode + 256-entry 15-bit palette)
//! hardware family across single-CPU, dual-CPU, and triple-CPU configurations:
//! - Single-CPU YM2203 + LS157 mux boards: `plotting`, `flipull`, `puzznic`
//!   (with MC68705P3 MCU), `puzznici` / `puzznicb` / `puzznicba` (MCU-less),
//!   and `horshoes` (with uPD4701A trackball counter and GFX banking).
//! - Single-CPU YM2203 + i8255 PPI boards: `palamed`, `cachat`, `tubeit`,
//!   `cubybop`, `plgirls`, `lagirl`, `plgirls2`.
//! - Dual-CPU MB8421 DPRAM + YM2203 boards: `kurikint` (TC0040IOC) and
//!   `evilston` (TC0510NIO + DPRAM NMI mailbox).
//! - Triple-CPU boards: `raimais` (MB8421 + TC0040IOC + TC0140SYT + YM2610),
//!   `fhawk` (shared RAM + TC0220IOC + PC060HA + YM2203), and
//!   `champwr` (shared RAM + TC0220IOC + PC060HA + YM2203 + MSM5205 ADPCM).
//!
//! Hardware details verified against audited MAME `mame0289` (`BSD-3-Clause` /
//! `LGPL-2.1+`) sources (`src/mame/taito/taito_l.cpp`,
//! `src/devices/machine/tc009xlvc.cpp`, `src/mame/shared/taito68705.cpp`,
//! `src/devices/machine/upd4701.cpp`, `src/devices/machine/mb8421.h`,
//! `src/mame/taito/taitoio.cpp`, `src/mame/shared/taitosnd.cpp`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, MSM5205, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m6805::{Bus as M6805Bus, Cpu as M6805Cpu, Model as M6805Model, port as m6805_port};
use forge_msm5205::{BitWidth, ChipVariant, Msm5205};
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;
use forge_ym2610::Ym2610;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::taito::chips::{Tc0140Syt, Tc0220Ioc, opnb};
use crate::taito::ports::Ports;

/// The input ports `taito_l_input_ports.tsv` lists, in its column order.
const TL_PORT_TAGS: [&str; 5] = ["DSWA", "DSWB", "IN0", "IN1", "IN2"];
const TL_PORTS: &str = include_str!("taito_l_input_ports.tsv");
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Taito L-System hardware.
pub const DRIVER_ID: &str = "taito_l";

/// Native unrotated screen width in pixels (40 tiles x 8 px).
const SCREEN_W: u32 = 320;
/// Native unrotated screen height in pixels (28 visible tiles x 8 px, y = 16..240).
const SCREEN_H: u32 = 224;
/// Total scanlines per frame (32 tiles x 8 px).
const TOTAL_LINES: u32 = 256;
/// First visible scanline (`2 * 8`).
const VIS_Y_START: i32 = 16;

/// TC0090LVC main CPU clock (`13.33056 MHz / 2`).
const MAIN_CLOCK_HZ: f64 = 13_330_560.0 / 2.0;
/// Secondary (slave and audio) Z80 clock on multi-CPU boards (`12 MHz / 3`).
const SUB_CLOCK_HZ: f64 = 4_000_000.0;
/// MC68705P3 MCU E-clock on `puzznic` (`3.579545 MHz / 4`).
const MCU_E_CLOCK_HZ: f64 = 3_579_545.0 / 4.0;
/// YM2203 clock on single-CPU boards (`13.33056 MHz / 4`).
const YM2203_1CPU_CLOCK_HZ: f64 = 13_330_560.0 / 4.0;
/// YM2203 clock on multi-CPU boards (`12 MHz / 4`).
const YM2203_MULTI_CLOCK_HZ: f64 = 3_000_000.0;
/// YM2610 clock on `raimais` (`8 MHz`).
const YM2610_CLOCK_HZ: f64 = 8_000_000.0;
/// MSM5205 clock on `champwr` (`384 kHz`, `/48` = `8 kHz`).
const MSM5205_CLOCK_HZ: f64 = 384_000.0;

/// Hardware board layout variant for Taito L-System games.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoardVariant {
    /// Single-CPU TC0090LVC + LS157 muxed YM2203 (`plotting`, `flipull`).
    Plotting,
    /// Single-CPU TC0090LVC + LS157 muxed YM2203 + MC68705P3 MCU (`puzznic`).
    Puzznic,
    /// Single-CPU TC0090LVC + LS157 muxed YM2203 without MCU (`puzznici`/`b`/`ba`).
    Puzznici,
    /// Single-CPU TC0090LVC + LS157 muxed YM2203 + uPD4701A + GFX bank (`horshoes`).
    Horshoes,
    /// Single-CPU TC0090LVC + YM2203 + i8255 PPI (`palamed`, `cachat`, `plgirls`, `cubybop`).
    Palamed,
    /// Dual-CPU TC0090LVC + Audio Z80 + MB8421 DPRAM + TC0040IOC + YM2203 (`kurikint`).
    Kurikint,
    /// Dual-CPU TC0090LVC + Audio Z80 + MB8421 DPRAM (with NMI) + TC0510NIO + YM2203 (`evilston`).
    Evilston,
    /// Triple-CPU TC0090LVC + Slave Z80 + Audio Z80 + MB8421 + TC0040IOC + TC0140SYT + YM2610 (`raimais`).
    Raimais,
    /// Triple-CPU TC0090LVC + Slave Z80 + Audio Z80 + Shared RAM + TC0220IOC + PC060HA + YM2203 (`fhawk`).
    Fhawk,
    /// Triple-CPU TC0090LVC + Slave Z80 + Audio Z80 + Shared RAM + TC0220IOC + PC060HA + YM2203 + MSM5205 (`champwr`).
    Champwr,
}

impl BoardVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "raimais" | "raimaisj" | "raimaisjo" => Self::Raimais,
            "fhawk" | "fhawkj" => Self::Fhawk,
            "champwr" | "champwru" | "champwrj" => Self::Champwr,
            "kurikint" | "kurikintw" | "kurikintu" | "kurikintj" | "kurikinta" => Self::Kurikint,
            "evilston" => Self::Evilston,
            "plotting" | "plottinga" | "plottingb" | "plottingu" | "flipull" => Self::Plotting,
            "puzznic" | "puzznicu" | "puzznicj" => Self::Puzznic,
            "puzznici" | "puzznicb" | "puzznicba" => Self::Puzznici,
            "horshoes" => Self::Horshoes,
            _ => Self::Palamed,
        }
    }

    const fn has_slave(self) -> bool {
        matches!(self, Self::Raimais | Self::Fhawk | Self::Champwr)
    }

    const fn has_audio_cpu(self) -> bool {
        matches!(
            self,
            Self::Kurikint | Self::Evilston | Self::Raimais | Self::Fhawk | Self::Champwr
        )
    }

    const fn uses_ym2610(self) -> bool {
        matches!(self, Self::Raimais)
    }

    const fn uses_msm5205(self) -> bool {
        matches!(self, Self::Champwr)
    }

    const fn ym2203_clock_hz(self) -> f64 {
        if self.has_audio_cpu() { YM2203_MULTI_CLOCK_HZ } else { YM2203_1CPU_CLOCK_HZ }
    }
}

/// Input port wiring layout for Taito L-System games.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InputLayout {
    /// Standard 2-button UDLR (`fhawk` active-low coins, `raimais`/`kurikint` active-high coins).
    StandardTaito { coins_active_high: bool },
    /// Champion Wrestler custom port layout.
    Champwr,
    /// Plotting / Flipull muxed IN0/IN1 layout.
    Plotting,
    /// Puzznic muxed IN0/IN1 layout.
    Puzznic,
    /// American Horseshoes muxed IN0/IN1 + uPD4701A trackball layout.
    Horshoes,
    /// Palamedes / Cachat / Play Girls / Cuby Bop i8255 PPI layout.
    Palamed,
    /// Evil Stone TC0510NIO custom layout.
    Evilston,
}

impl InputLayout {
    fn from_shortname(name: &str) -> Self {
        match name {
            "fhawk" | "fhawkj" => Self::StandardTaito { coins_active_high: false },
            "raimais" | "raimaisj" | "raimaisjo" | "kurikint" | "kurikintw" | "kurikintu"
            | "kurikintj" | "kurikinta" => Self::StandardTaito { coins_active_high: true },
            "champwr" | "champwru" | "champwrj" => Self::Champwr,
            "plotting" | "plottinga" | "plottingb" | "plottingu" | "flipull" => Self::Plotting,
            "puzznic" | "puzznicu" | "puzznicj" | "puzznici" | "puzznicb" | "puzznicba" => {
                Self::Puzznic
            }
            "horshoes" => Self::Horshoes,
            "evilston" => Self::Evilston,
            _ => Self::Palamed,
        }
    }
}

/// Decodes a 16-bit `xBGRBBBBGGGGRRRR_bit0` Taito L-System palette word to RGBA8888.
#[inline]
const fn decode_l_palette(raw: u16) -> [u8; 4] {
    let r5 = (((raw << 1) & 0x1E) | ((raw >> 12) & 0x01)) as u8;
    let g5 = (((raw >> 3) & 0x1E) | ((raw >> 13) & 0x01)) as u8;
    let b5 = (((raw >> 7) & 0x1E) | ((raw >> 14) & 0x01)) as u8;
    [(r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2), 0xFF]
}

/// Decodes one 8x8 4bpp tile from 32 raw TC0090LVC GFX bytes into 64 palette pen indices.
#[inline]
fn decode_tc0090lvc_tile_8x8(src: &[u8], dst: &mut [u8]) {
    for y in 0..8 {
        let base = y * 4;
        let b0 = src[base];
        let b1 = src[base + 1];
        let b2 = src[base + 2];
        let b3 = src[base + 3];
        let row = y * 8;
        for x in 0..4 {
            let p3 = (b1 >> (4 + x)) & 1;
            let p2 = (b1 >> x) & 1;
            let p1 = (b0 >> (4 + x)) & 1;
            let p0 = (b0 >> x) & 1;
            dst[row + x] = (p3 << 3) | (p2 << 2) | (p1 << 1) | p0;
        }
        for x in 0..4 {
            let p3 = (b3 >> (4 + x)) & 1;
            let p2 = (b3 >> x) & 1;
            let p1 = (b2 >> (4 + x)) & 1;
            let p0 = (b2 >> x) & 1;
            dst[row + 4 + x] = (p3 << 3) | (p2 << 2) | (p1 << 1) | p0;
        }
    }
}

/// Pre-decodes all 8x8 4bpp ROM tiles (`32` raw bytes -> `64` pixel bytes per tile).
fn decode_rom_tiles(raw: &[u8]) -> Vec<u8> {
    let num_tiles = raw.len() / 32;
    let mut out = vec![0u8; num_tiles * 64];
    for t in 0..num_tiles {
        decode_tc0090lvc_tile_8x8(&raw[t * 32..(t + 1) * 32], &mut out[t * 64..(t + 1) * 64]);
    }
    out
}

/// Reconstructs the 512 KiB interleaved `maincpu:gfx` region for `horshoes` from `gfx_raw`.
///
/// Layout matches MAME `ROM_START(horshoes)`:
/// - `c47-02` (`0x00000..0x20000` in `gfx_raw`): even bytes at `0x00000` and `0x40000`
/// - `c47-01` (`0x20000..0x40000` in `gfx_raw`): even bytes at `0x20000` and `0x60000`
/// - `c47-04` (`0x40000..0x60000` in `gfx_raw`): odd bytes at `0x00001` and `0x40001`
/// - `c47-05` (`0x60000..0x80000` in `gfx_raw`): odd bytes at `0x20001` and `0x60001`
fn reconstruct_horshoes_gfx(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; 0x80000];
    if raw.len() < 0x80000 {
        let copy = raw.len().min(out.len());
        out[..copy].copy_from_slice(&raw[..copy]);
        return out;
    }
    let halves: [(usize, usize); 8] = [
        (0x00000, 0x00000), // c47-02 low half -> 0x00000 even
        (0x10000, 0x40000), // c47-02 high half -> 0x40000 even
        (0x20000, 0x20000), // c47-01 low half -> 0x20000 even
        (0x30000, 0x60000), // c47-01 high half -> 0x60000 even
        (0x40000, 0x00001), // c47-04 low half -> 0x00001 odd
        (0x50000, 0x40001), // c47-04 high half -> 0x40001 odd
        (0x60000, 0x20001), // c47-05 low half -> 0x20001 odd
        (0x70000, 0x60001), // c47-05 high half -> 0x60001 odd
    ];
    for (src_off, dst_off) in halves {
        for i in 0..0x10000 {
            out[dst_off + i * 2] = raw[src_off + i];
        }
    }
    out
}

/// Pads a ROM slice up to the next power-of-two size (minimum `0x10000`) for masked addressing.
fn pad_pow2(src: &[u8], min_size: usize) -> Vec<u8> {
    let target = src.len().max(min_size).next_power_of_two();
    let mut out = vec![0xFFu8; target];
    if !src.is_empty() {
        out[..src.len()].copy_from_slice(src);
    }
    out
}

/// Minimal NEC uPD4701A 2-axis 12-bit incremental encoder counter (for `horshoes`).
#[derive(Clone, Debug, Default)]
struct Upd4701 {
    x: i32,
    y: i32,
    start_x: i32,
    start_y: i32,
    latch_x: u16,
    latch_y: u16,
    switches: u8,
}

impl Upd4701 {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn add_xy(&mut self, dx: i32, dy: i32) {
        self.x = self.x.wrapping_add(dx);
        self.y = self.y.wrapping_add(dy);
    }

    fn reset_x(&mut self) {
        self.start_x = self.x;
    }

    fn reset_y(&mut self) {
        self.start_y = self.y;
    }

    fn read_xy(&mut self, offset: u8) -> u8 {
        self.latch_x = (self.x.wrapping_sub(self.start_x) & 0x0FFF) as u16;
        self.latch_y = (self.y.wrapping_sub(self.start_y) & 0x0FFF) as u16;
        let sw = if self.switches != 0 { self.switches | 0x08 } else { 0 };
        let val =
            if (offset & 2) != 0 { self.latch_y } else { self.latch_x } | (u16::from(sw) << 12);
        if (offset & 1) != 0 { (val >> 8) as u8 } else { (val & 0xFF) as u8 }
    }
}

impl Stateful for Upd4701 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"4701", 1, |io, _| {
            self.x.state(io);
            self.y.state(io);
            self.start_x.state(io);
            self.start_y.state(io);
            self.latch_x.state(io);
            self.latch_y.state(io);
            self.switches.state(io);
        });
    }
}

/// Fujitsu MB8421 2 KiB dual-port RAM with left/right interrupt mailbox.
#[derive(Clone, Debug)]
struct Mb8421 {
    ram: [u8; 0x800],
    int_left: bool,
    int_right: bool,
}

impl Default for Mb8421 {
    fn default() -> Self {
        Self { ram: [0; 0x800], int_left: false, int_right: false }
    }
}

impl Mb8421 {
    fn reset(&mut self) {
        self.ram.fill(0);
        self.int_left = false;
        self.int_right = false;
    }

    #[inline]
    fn left_r(&mut self, off: usize) -> u8 {
        let a = off & 0x7FF;
        if a == 0x7FE {
            self.int_left = false;
        }
        self.ram[a]
    }

    #[inline]
    fn left_w(&mut self, off: usize, val: u8) {
        let a = off & 0x7FF;
        self.ram[a] = val;
        if a == 0x7FF {
            self.int_right = true;
        }
    }

    #[inline]
    fn right_r(&mut self, off: usize) -> u8 {
        let a = off & 0x7FF;
        if a == 0x7FF {
            self.int_right = false;
        }
        self.ram[a]
    }

    #[inline]
    fn right_w(&mut self, off: usize, val: u8) {
        let a = off & 0x7FF;
        self.ram[a] = val;
        if a == 0x7FE {
            self.int_left = true;
        }
    }
}

impl Stateful for Mb8421 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"8421", 1, |io, _| {
            io.bytes(&mut self.ram);
            self.int_left.state(io);
            self.int_right.state(io);
        });
    }
}

/// `ARKANOID_68705P3` protection MCU wrapper used by `puzznic`.
#[derive(Clone)]
struct PuzznicMcu {
    cpu: M6805Cpu,
    rom: [u8; 0x800],
    enabled: bool,
    host_flag: bool,
    mcu_flag: bool,
    latch_driven: bool,
    host_latch: u8,
    mcu_latch: u8,
    pa_output: u8,
    pc_output: u8,
}

impl PuzznicMcu {
    fn new(rom_opt: Option<&[u8]>) -> Self {
        let mut rom = [0u8; 0x800];
        let mut enabled = false;
        if let Some(src) = rom_opt {
            let n = src.len().min(0x800);
            rom[..n].copy_from_slice(&src[..n]);
            enabled = src.iter().any(|&b| b != 0 && b != 0xFF);
        }
        let mut mcu = Self {
            cpu: M6805Cpu::new(M6805Model::Mc68705P3),
            rom,
            enabled,
            host_flag: false,
            mcu_flag: false,
            latch_driven: false,
            host_latch: 0xFF,
            mcu_latch: 0xFF,
            pa_output: 0xFF,
            pc_output: 0xFF,
        };
        mcu.reset();
        mcu
    }

    fn reset(&mut self) {
        self.host_flag = false;
        self.mcu_flag = false;
        self.latch_driven = false;
        self.host_latch = 0xFF;
        self.mcu_latch = 0xFF;
        self.pa_output = 0xFF;
        self.pc_output = 0xFF;
        if self.enabled {
            let mut bus = PuzznicMcuBus {
                rom: &self.rom,
                host_flag: &mut self.host_flag,
                mcu_flag: &mut self.mcu_flag,
                latch_driven: &mut self.latch_driven,
                host_latch: self.host_latch,
                mcu_latch: &mut self.mcu_latch,
                pa_output: &mut self.pa_output,
                pc_output: &mut self.pc_output,
            };
            self.cpu.reset(&mut bus);
        }
    }

    fn step_cycles(&mut self, cycles: u64) {
        if !self.enabled || cycles == 0 {
            return;
        }
        let target = self.cpu.cycles().saturating_add(cycles);
        let mut bus = PuzznicMcuBus {
            rom: &self.rom,
            host_flag: &mut self.host_flag,
            mcu_flag: &mut self.mcu_flag,
            latch_driven: &mut self.latch_driven,
            host_latch: self.host_latch,
            mcu_latch: &mut self.mcu_latch,
            pa_output: &mut self.pa_output,
            pc_output: &mut self.pc_output,
        };
        self.cpu.run(&mut bus, target);
    }

    fn data_r(&mut self) -> u8 {
        if !self.enabled {
            return 0xFF;
        }
        let result = self.mcu_latch;
        self.mcu_flag = false;
        result
    }

    fn data_w(&mut self, data: u8) {
        if !self.enabled {
            return;
        }
        self.host_flag = true;
        self.host_latch = data;
        // Let the 68705P3 service the IRQ promptly so main Z80 polling succeeds.
        self.step_cycles(400);
    }
}

impl Stateful for PuzznicMcu {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PZMC", 1, |io, _| {
            self.cpu.state(io);
            self.enabled.state(io);
            self.host_flag.state(io);
            self.mcu_flag.state(io);
            self.latch_driven.state(io);
            self.host_latch.state(io);
            self.mcu_latch.state(io);
            self.pa_output.state(io);
            self.pc_output.state(io);
        });
    }
}

struct PuzznicMcuBus<'a> {
    rom: &'a [u8; 0x800],
    host_flag: &'a mut bool,
    mcu_flag: &'a mut bool,
    latch_driven: &'a mut bool,
    host_latch: u8,
    mcu_latch: &'a mut u8,
    pa_output: &'a mut u8,
    pc_output: &'a mut u8,
}

impl M6805Bus for PuzznicMcuBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.rom[usize::from(address & 0x07FF)]
    }

    fn read_port(&mut self, port: u8, _at: u64) -> u8 {
        match port {
            m6805_port::A => {
                if *self.latch_driven {
                    self.host_latch
                } else {
                    0xFF
                }
            }
            m6805_port::C => {
                let mut v = 0xFC;
                if *self.host_flag {
                    v |= 0x01;
                }
                if !*self.mcu_flag {
                    v |= 0x02;
                }
                v
            }
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _ddr: u8, _at: u64) {
        match port {
            m6805_port::A => {
                *self.pa_output = value;
            }
            m6805_port::C => {
                let old_pa = if *self.latch_driven {
                    *self.pa_output & self.host_latch
                } else {
                    *self.pa_output
                };
                // PC2 rising edge clears host semaphore; low enables host latch onto Port A.
                if (value & 0x04) != 0 {
                    *self.latch_driven = false;
                    if (*self.pc_output & 0x04) == 0 {
                        *self.host_flag = false;
                    }
                } else {
                    *self.latch_driven = true;
                }
                // PC3 falling edge latches PA to MCU latch; low sets MCU semaphore.
                if (value & 0x08) == 0 {
                    *self.mcu_flag = true;
                    if (*self.pc_output & 0x08) != 0 {
                        *self.mcu_latch = old_pa;
                    }
                }
                *self.pc_output = value;
            }
            _ => {}
        }
    }

    fn irq(&mut self, _at: u64) -> bool {
        *self.host_flag
    }
}

/// Shared board state accessed by the main TC0090LVC, optional slave Z80, and optional audio Z80.
struct BoardState {
    variant: BoardVariant,
    input_layout: InputLayout,
    shortname: &'static str,
    /// The game's input ports as MAME defines them (`taito_l_input_ports.tsv`), when listed.
    ports: Option<Ports>,

    // Immutable ROMs
    main_rom: Vec<u8>,
    slave_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    adpcm_rom: Vec<u8>,
    gfx_tiles: Vec<u8>,
    num_gfx_tiles: usize,

    // TC0090LVC internal state
    vram: Vec<u8>,          // 64 KiB (0x010000..=0x01FFFF in VRAM space)
    bitmap_ram: Vec<u8>,    // 128 KiB (0x040000..=0x05FFFF in VRAM space)
    palette_ram: [u8; 512], // 256 x 16-bit entries (0x080000..=0x0801FF)
    palette_rgba: [[u8; 4]; 256],
    vregs: [u8; 256],
    sprram_buffer: [u8; 0x400],
    irq_vector: [u8; 3],
    irq_enable: u8,
    ram_bank: [u8; 4],
    rom_bank: u8,
    last_irq_level: u8,
    main_irq_line: bool,

    // Board RAMs & banking
    main_ram: [u8; 0x2000],
    shared_ram: [u8; 0x2000],
    slave_ram: [u8; 0x2000],
    audio_ram: [u8; 0x2000],
    dpram: Mb8421,
    slave_rombank: u8,
    audio_rombank: u8,
    horshoes_gfxbank: u8,

    // Interrupt lines for slave/audio CPUs
    slave_irq_line: bool,
    audio_irq_line: bool,
    audio_nmi_pending: bool,
    audio_prev_nmi: bool,
    /// Audio Z80 cycle until which the YM2203 reports busy after a data write.
    ym_busy_until: u64,
    audio_reset_requested: bool,

    // I/O & protection devices
    ioc: Tc0220Ioc,
    syt: Tc0140Syt,
    ppi_ctrl: u8,
    mux_select: u8,
    upd4701: Upd4701,
    mcu: PuzznicMcu,

    // Sound chips
    ym2203: Ym2203,
    ym2610: Ym2610,
    msm: Msm5205,
    adpcm_pos: u32,
    adpcm_data: i16,
    msm_volume: u8,

    // Current frame input snapshot
    dsw_a: u8,
    dsw_b: u8,
    in0: u8,
    in1: u8,
    in2: u8,
    coin_pulse_counter: [u8; 2],
    prev_coin: [bool; 2],
}

impl BoardState {
    fn reset(&mut self) {
        self.vram.fill(0);
        self.bitmap_ram.fill(0);
        self.palette_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.vregs.fill(0);
        self.sprram_buffer.fill(0);
        self.irq_vector = [0; 3];
        self.irq_enable = 0;
        self.ram_bank = [0x80; 4];
        self.rom_bank = 0;
        self.last_irq_level = 0;
        self.main_irq_line = false;

        self.main_ram.fill(0);
        self.shared_ram.fill(0);
        self.slave_ram.fill(0);
        self.audio_ram.fill(0);
        self.dpram.reset();
        self.slave_rombank = 0;
        self.audio_rombank =
            if matches!(self.variant, BoardVariant::Fhawk | BoardVariant::Champwr) { 1 } else { 0 };
        self.horshoes_gfxbank = 0;

        self.slave_irq_line = false;
        self.audio_irq_line = false;
        self.audio_nmi_pending = false;
        self.audio_prev_nmi = false;
        self.ym_busy_until = 0;
        self.audio_reset_requested = false;

        self.ioc.reset();
        self.syt.reset();
        self.ppi_ctrl = 0x9B;
        self.mux_select = 0;
        self.upd4701.reset();
        self.mcu.reset();

        self.ym2203.reset();
        self.ym2610.reset();
        self.msm.reset();
        self.msm.set_bit_width(BitWidth::Bit4);
        // S1=true, S2=false -> MSM5205 /48 (384 kHz / 48 = 8 kHz)
        self.msm.set_s1_s2(true, false);
        self.msm.set_reset(true);
        self.adpcm_pos = 0;
        self.adpcm_data = -1;
        self.msm_volume = 0xFF;

        self.coin_pulse_counter = [0; 2];
        self.prev_coin = [false; 2];
    }

    #[inline]
    fn main_rom_r(&self, addr: usize) -> u8 {
        self.main_rom[addr & (self.main_rom.len() - 1)]
    }

    #[inline]
    fn vram_space_r(&self, vaddr: usize) -> u8 {
        match vaddr {
            0x01_0000..=0x01_FFFF => self.vram[vaddr - 0x01_0000],
            0x04_0000..=0x05_FFFF => self.bitmap_ram[vaddr - 0x04_0000],
            0x08_0000..=0x08_0FFF => self.palette_ram[vaddr & 0x1FF],
            _ => 0xFF,
        }
    }

    #[inline]
    fn vram_space_w(&mut self, vaddr: usize, data: u8) {
        match vaddr {
            // 0x010000..0x013FFF is read-only / unmapped for writes in MAME tc009xlvc.
            0x01_4000..=0x01_FFFF => {
                self.vram[vaddr - 0x01_0000] = data;
            }
            0x04_0000..=0x05_FFFF => {
                self.bitmap_ram[vaddr - 0x04_0000] = data;
            }
            0x08_0000..=0x08_0FFF => {
                let off = vaddr & 0x1FF;
                self.palette_ram[off] = data;
                let idx = off >> 1;
                let lo = self.palette_ram[idx * 2];
                let hi = self.palette_ram[idx * 2 + 1];
                self.palette_rgba[idx] = decode_l_palette(u16::from_le_bytes([lo, hi]));
            }
            _ => {}
        }
    }

    #[inline]
    fn update_ym2203_ports(&mut self) {
        match self.variant {
            BoardVariant::Plotting
            | BoardVariant::Puzznic
            | BoardVariant::Puzznici
            | BoardVariant::Horshoes => {
                if self.mux_select == 0 {
                    self.ym2203.set_port_a(self.dsw_a);
                    self.ym2203.set_port_b(self.in0);
                } else {
                    self.ym2203.set_port_a(self.dsw_b);
                    self.ym2203.set_port_b(self.in1);
                }
            }
            BoardVariant::Palamed => {
                self.ym2203.set_port_a(self.dsw_a);
                self.ym2203.set_port_b(self.dsw_b);
            }
            _ => {}
        }
    }

    fn update_syt_nmi(&mut self) {
        let now = self.syt.nmi_asserted();
        if now && !self.audio_prev_nmi {
            self.audio_nmi_pending = true;
        }
        self.audio_prev_nmi = now;
    }

    fn update_dpram_nmi(&mut self) {
        if self.variant == BoardVariant::Evilston {
            let now = self.dpram.int_left;
            if now && !self.audio_prev_nmi {
                self.audio_nmi_pending = true;
            }
            self.audio_prev_nmi = now;
        }
    }

    /// The YM2203 status or data as the audio Z80 reads it at cycle `at`: bit 7 of the status is
    /// busy for 32 prescaled clocks after a data write (MAME's ymfm `set_busy_end`).
    fn ym2203_read_at(&self, at: u64, port: u8) -> u8 {
        let v = self.ym2203.read_port(port);
        if port & 1 == 0 && at < self.ym_busy_until { v | 0x80 } else { v }
    }

    /// A write from the audio Z80 at cycle `at`; a data write makes the chip busy.
    fn ym2203_write_at(&mut self, at: u64, port: u8, val: u8) {
        self.ym2203_write_with_side_effects(port, val);
        if port & 1 == 1 {
            let ym_clocks = f64::from(self.ym2203.prescaler.clocks_per_sample()) * 32.0 / 12.0;
            let z80 = ym_clocks * SUB_CLOCK_HZ / self.variant.ym2203_clock_hz();
            self.ym_busy_until = at + z80.round() as u64;
        }
    }

    /// The YM2610 status or data as the audio Z80 reads it at cycle `at` (`raimais`).
    fn ym2610_read_at(&self, at: u64, port: u8) -> u8 {
        let v = self.ym2610.read_port(port);
        if port == 0 && at < self.ym_busy_until { v | 0x80 } else { v }
    }

    /// A YM2610 write from the audio Z80 at cycle `at` (`raimais`).
    fn ym2610_write_at(&mut self, at: u64, port: u8, val: u8) {
        self.ym2610.write_port(port, val);
        if port & 1 == 1 {
            // YM2610 (OPNB): 32 * 6 = 192 master clocks at 8 MHz = 96 Z80 cycles at 4 MHz.
            self.ym_busy_until = at + 96;
        }
    }

    fn ym2203_write_with_side_effects(&mut self, port: u8, val: u8) {
        let prev_a = self.ym2203.port_a_out();
        let prev_b = self.ym2203.port_b_out();
        self.ym2203.write_port(port, val);
        if matches!(self.variant, BoardVariant::Fhawk | BoardVariant::Champwr) {
            let new_a = self.ym2203.port_a_out();
            if new_a != prev_a || (port & 1 == 1 && self.ym2203.addr == 0x0E) {
                self.audio_rombank = new_a & 0x03;
            }
            if self.variant == BoardVariant::Champwr {
                let new_b = self.ym2203.port_b_out();
                if new_b != prev_b || (port & 1 == 1 && self.ym2203.addr == 0x0F) {
                    self.msm_volume = new_b;
                }
            }
        }
    }

    fn step_msm5205_vck(&mut self) {
        if self.msm.is_reset() || self.adpcm_rom.is_empty() {
            return;
        }
        if self.adpcm_data != -1 {
            self.msm.write_data((self.adpcm_data & 0x0F) as u8);
            self.adpcm_data = -1;
        } else {
            let idx = (self.adpcm_pos as usize) % self.adpcm_rom.len();
            let byte = self.adpcm_rom[idx];
            self.adpcm_data = i16::from(byte);
            self.adpcm_pos = (self.adpcm_pos + 1) & 0x1FFFF;
            self.msm.write_data(byte >> 4);
        }
        let _ = self.msm.step_vck();
    }

    fn update_inputs(&mut self, input: &FrameInput, config: &DriverConfig) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let service = p1.has(ArcadePad::SERVICE) || input.service_active;
        let test_sw = p1.has(ArcadePad::TEST);
        let coin1_now = p1.has(ArcadePad::COIN);
        let coin2_now = p2.has(ArcadePad::COIN);

        // Edge-triggered impulse for boards that check coin edge duration.
        for (idx, now) in [coin1_now, coin2_now].into_iter().enumerate() {
            if now && !self.prev_coin[idx] {
                self.coin_pulse_counter[idx] = 4;
            } else if self.coin_pulse_counter[idx] > 0 {
                self.coin_pulse_counter[idx] -= 1;
            }
            self.prev_coin[idx] = now;
        }
        let coin1_imp = self.coin_pulse_counter[0] > 0;
        let coin2_imp = self.coin_pulse_counter[1] > 0;

        // Default DIPs matching MAME factory defaults for each game.
        let mut dsw_a: u8 = match self.shortname {
            "plotting" | "plottinga" | "plottingb" | "plottingu" | "flipull" | "horshoes"
            | "palamed" | "palamedj" | "champwr" | "champwru" | "champwrj" | "plgirls"
            | "lagirl" | "plgirls2" | "plgirls2j" | "plgirls2b" | "cubybop" => 0xFF,
            "cachat" | "tubeit" => 0xFD, // bit 1 Flip Screen = 0 (Off)
            "kurikinta" => 0xFC,         // bit 0 Upright=0, bit 1 Flip=0
            _ => 0xFE,                   // bit 0 Cabinet=Upright(0), rest high
        };
        let mut dsw_b: u8 = match self.shortname {
            "raimais" | "raimaisj" | "raimaisjo" => 0x7F, // bit 7 Allow Continue=0 (On)
            "evilston" => 0x3F,                           // bits 6..7 English=0
            _ => 0xFF,
        };

        if config.dip_a != 0 {
            dsw_a = config.dip_a;
        }
        if config.dip_b != 0 {
            dsw_b = config.dip_b;
        }
        if input.dip_a != 0 {
            dsw_a = input.dip_a;
        }
        if input.dip_b != 0 {
            dsw_b = input.dip_b;
        }

        // Apply difficulty override on standard TAITO_DIFFICULTY_LOC (SW2 bits 0..1).
        if self.shortname != "kurikinta" {
            let diff_bits = match config.difficulty {
                Difficulty::Default => None,
                Difficulty::Easiest | Difficulty::Easy => Some(0x02),
                Difficulty::Normal => Some(0x03),
                Difficulty::Hard => Some(0x01),
                Difficulty::Hardest => Some(0x00),
            };
            if let Some(bits) = diff_bits {
                dsw_b = (dsw_b & !0x03) | bits;
            }
        }

        // Service/Test DIP (SW1:3 = bit 2 active low).
        if test_sw {
            dsw_a &= !0x04;
        }

        self.dsw_a = dsw_a;
        self.dsw_b = dsw_b;

        match self.input_layout {
            InputLayout::StandardTaito { coins_active_high } => {
                let mut in0 = 0xFFu8;
                if p1.has(ArcadePad::UP) {
                    in0 &= !0x01;
                }
                if p1.has(ArcadePad::DOWN) {
                    in0 &= !0x02;
                }
                if p1.has(ArcadePad::LEFT) {
                    in0 &= !0x04;
                }
                if p1.has(ArcadePad::RIGHT) {
                    in0 &= !0x08;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 &= !0x10;
                }
                if p1.has(ArcadePad::BTN2) {
                    in0 &= !0x20;
                }
                let mut in1 = 0xFFu8;
                if p2.has(ArcadePad::UP) {
                    in1 &= !0x01;
                }
                if p2.has(ArcadePad::DOWN) {
                    in1 &= !0x02;
                }
                if p2.has(ArcadePad::LEFT) {
                    in1 &= !0x04;
                }
                if p2.has(ArcadePad::RIGHT) {
                    in1 &= !0x08;
                }
                if p2.has(ArcadePad::BTN1) {
                    in1 &= !0x10;
                }
                if p2.has(ArcadePad::BTN2) {
                    in1 &= !0x20;
                }
                let mut in2 = if coins_active_high { 0xF3u8 } else { 0xFFu8 };
                if service {
                    in2 &= !0x02;
                }
                if coin1_imp {
                    if coins_active_high {
                        in2 |= 0x04;
                    } else {
                        in2 &= !0x04;
                    }
                }
                if coin2_imp {
                    if coins_active_high {
                        in2 |= 0x08;
                    } else {
                        in2 &= !0x08;
                    }
                }
                if p1.has(ArcadePad::START) {
                    in2 &= !0x40;
                }
                if p2.has(ArcadePad::START) {
                    in2 &= !0x80;
                }
                self.in0 = in0;
                self.in1 = in1;
                self.in2 = in2;
            }
            InputLayout::Champwr => {
                let mut in0 = 0xFFu8;
                if p1.has(ArcadePad::BTN2) {
                    in0 &= !0x01;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 &= !0x02;
                }
                if p1.has(ArcadePad::START) {
                    in0 &= !0x04;
                }
                if p2.has(ArcadePad::START) {
                    in0 &= !0x08;
                }
                if p2.has(ArcadePad::BTN2) {
                    in0 &= !0x10;
                }
                if p2.has(ArcadePad::BTN1) {
                    in0 &= !0x20;
                }
                if service {
                    in0 &= !0x80;
                }
                let mut in1 = 0xFFu8;
                if coin2_imp {
                    in1 &= !0x01;
                }
                if coin1_imp {
                    in1 &= !0x02;
                }
                let mut in2 = 0xFFu8;
                if p2.has(ArcadePad::RIGHT) {
                    in2 &= !0x01;
                }
                if p2.has(ArcadePad::LEFT) {
                    in2 &= !0x02;
                }
                if p2.has(ArcadePad::DOWN) {
                    in2 &= !0x04;
                }
                if p2.has(ArcadePad::UP) {
                    in2 &= !0x08;
                }
                if p1.has(ArcadePad::RIGHT) {
                    in2 &= !0x10;
                }
                if p1.has(ArcadePad::LEFT) {
                    in2 &= !0x20;
                }
                if p1.has(ArcadePad::DOWN) {
                    in2 &= !0x40;
                }
                if p1.has(ArcadePad::UP) {
                    in2 &= !0x80;
                }
                self.in0 = in0;
                self.in1 = in1;
                self.in2 = in2;
            }
            InputLayout::Plotting => {
                let mut in0 = 0xFFu8;
                if service {
                    in0 &= !0x01;
                }
                if coin1_now {
                    in0 &= !0x02;
                }
                if p1.has(ArcadePad::START) {
                    in0 &= !0x04;
                }
                if p1.has(ArcadePad::UP) {
                    in0 &= !0x08;
                }
                if p1.has(ArcadePad::DOWN) {
                    in0 &= !0x10;
                }
                if p1.has(ArcadePad::LEFT) {
                    in0 &= !0x20;
                }
                if p1.has(ArcadePad::RIGHT) {
                    in0 &= !0x40;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 &= !0x80;
                }
                let mut in1 = 0xFFu8;
                if coin2_now {
                    in1 &= !0x02;
                }
                if p2.has(ArcadePad::START) {
                    in1 &= !0x04;
                }
                if p2.has(ArcadePad::UP) {
                    in1 &= !0x08;
                }
                if p2.has(ArcadePad::DOWN) {
                    in1 &= !0x10;
                }
                if p2.has(ArcadePad::LEFT) {
                    in1 &= !0x20;
                }
                if p2.has(ArcadePad::RIGHT) {
                    in1 &= !0x40;
                }
                if p2.has(ArcadePad::BTN1) {
                    in1 &= !0x80;
                }
                self.in0 = in0;
                self.in1 = in1;
                self.in2 = 0xFF;
            }
            InputLayout::Puzznic => {
                let mut in0 = 0xFFu8;
                if service {
                    in0 &= !0x01;
                }
                if coin1_now {
                    in0 &= !0x02;
                }
                if p1.has(ArcadePad::START) {
                    in0 &= !0x04;
                }
                if p1.has(ArcadePad::UP) {
                    in0 &= !0x08;
                }
                if p1.has(ArcadePad::DOWN) {
                    in0 &= !0x10;
                }
                if p1.has(ArcadePad::LEFT) {
                    in0 &= !0x20;
                }
                if p1.has(ArcadePad::RIGHT) {
                    in0 &= !0x40;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 &= !0x80;
                }
                let mut in1 = 0xFFu8;
                if p1.has(ArcadePad::BTN2) {
                    in1 &= !0x01;
                }
                if p2.has(ArcadePad::BTN2) {
                    in1 &= !0x02;
                }
                if p2.has(ArcadePad::START) {
                    in1 &= !0x04;
                }
                if p2.has(ArcadePad::UP) {
                    in1 &= !0x08;
                }
                if p2.has(ArcadePad::DOWN) {
                    in1 &= !0x10;
                }
                if p2.has(ArcadePad::LEFT) {
                    in1 &= !0x20;
                }
                if p2.has(ArcadePad::RIGHT) {
                    in1 &= !0x40;
                }
                if p2.has(ArcadePad::BTN1) {
                    in1 &= !0x80;
                }
                self.in0 = in0;
                self.in1 = in1;
                self.in2 = 0xFF;
            }
            InputLayout::Horshoes => {
                let mut in0 = 0xFFu8;
                if service {
                    in0 &= !0x01;
                }
                if coin1_now {
                    in0 &= !0x02;
                }
                if p1.has(ArcadePad::BTN1) || p1.has(ArcadePad::START) || input.pointer.left {
                    in0 &= !0x80;
                }
                let mut in1 = 0xFFu8;
                if coin2_now {
                    in1 &= !0x02;
                }
                if p1.has(ArcadePad::BTN2) || input.pointer.right {
                    in1 &= !0x80;
                }
                self.in0 = in0;
                self.in1 = in1;
                self.in2 = 0xFF;

                // Trackball delta from pointer + digital stick fallback.
                let sens = f32::from(config.analog_sensitivity_pct.clamp(25, 300)) / 100.0;
                let mut tb_x = (input.pointer.dx * 180.0 * sens).round() as i32
                    + input.axis_turn(0, 0, (20.0 * sens) as i32);
                let mut tb_y = (input.pointer.dy * 180.0 * sens).round() as i32
                    - input.axis_turn(0, 1, (20.0 * sens) as i32);
                if p1.has(ArcadePad::LEFT) {
                    tb_x -= 16;
                }
                if p1.has(ArcadePad::RIGHT) {
                    tb_x += 16;
                }
                if p1.has(ArcadePad::UP) {
                    tb_y -= 16;
                }
                if p1.has(ArcadePad::DOWN) {
                    tb_y += 16;
                }
                // MAME AN0 = TRACKBALL_Y reversed (port X), AN1 = TRACKBALL_X (port Y).
                self.upd4701.add_xy(-tb_y, tb_x);
            }
            InputLayout::Palamed => {
                let mut in0 = 0xFFu8;
                if service {
                    in0 &= !0x01;
                }
                if coin1_imp {
                    in0 &= !0x04;
                }
                if coin2_imp {
                    in0 &= !0x08;
                }
                if p1.has(ArcadePad::START) {
                    in0 &= !0x10;
                }
                if p2.has(ArcadePad::START) {
                    in0 &= !0x20;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 &= !0x40;
                }
                if p1.has(ArcadePad::BTN2) {
                    in0 &= !0x80;
                }
                let mut in1 = 0xFFu8;
                if p1.has(ArcadePad::UP) {
                    in1 &= !0x01;
                }
                if p1.has(ArcadePad::DOWN) {
                    in1 &= !0x02;
                }
                if p1.has(ArcadePad::LEFT) {
                    in1 &= !0x04;
                }
                if p1.has(ArcadePad::RIGHT) {
                    in1 &= !0x08;
                }
                if p2.has(ArcadePad::UP) {
                    in1 &= !0x10;
                }
                if p2.has(ArcadePad::DOWN) {
                    in1 &= !0x20;
                }
                if p2.has(ArcadePad::LEFT) {
                    in1 &= !0x40;
                }
                if p2.has(ArcadePad::RIGHT) {
                    in1 &= !0x80;
                }
                let mut in2 = 0xFFu8;
                if p2.has(ArcadePad::BTN1) {
                    in2 &= !0x01;
                }
                if p2.has(ArcadePad::BTN2) {
                    in2 &= !0x02;
                }
                self.in0 = in0;
                self.in1 = in1;
                self.in2 = in2;
            }
            InputLayout::Evilston => {
                let mut in0 = 0xFFu8;
                if p1.has(ArcadePad::BTN1) {
                    in0 &= !0x01;
                }
                if p1.has(ArcadePad::BTN2) {
                    in0 &= !0x02;
                }
                if p1.has(ArcadePad::START) {
                    in0 &= !0x08;
                }
                if p2.has(ArcadePad::BTN1) {
                    in0 &= !0x10;
                }
                if p2.has(ArcadePad::BTN2) {
                    in0 &= !0x20;
                }
                if p2.has(ArcadePad::START) {
                    in0 &= !0x80;
                }
                let mut in1 = 0xFFu8;
                if service {
                    in1 &= !0x02;
                }
                if coin1_imp {
                    in1 &= !0x04;
                }
                if coin2_imp {
                    in1 &= !0x08;
                }
                let mut in2 = 0xFFu8;
                if p1.has(ArcadePad::UP) {
                    in2 &= !0x01;
                }
                if p1.has(ArcadePad::DOWN) {
                    in2 &= !0x02;
                }
                if p1.has(ArcadePad::LEFT) {
                    in2 &= !0x04;
                }
                if p1.has(ArcadePad::RIGHT) {
                    in2 &= !0x08;
                }
                if p2.has(ArcadePad::UP) {
                    in2 &= !0x10;
                }
                if p2.has(ArcadePad::DOWN) {
                    in2 &= !0x20;
                }
                if p2.has(ArcadePad::LEFT) {
                    in2 &= !0x40;
                }
                if p2.has(ArcadePad::RIGHT) {
                    in2 &= !0x80;
                }
                self.in0 = in0;
                self.in1 = in1;
                self.in2 = in2;
            }
        }
        // The game's ports as MAME defines them, where listed.
        if let Some(p) = &self.ports {
            if config.dip_a == 0 && input.dip_a == 0 && p.has(0) {
                self.dsw_a = p.read(0, input) & if test_sw { !0x04 } else { 0xFF };
            }
            if config.dip_b == 0
                && input.dip_b == 0
                && config.difficulty == Difficulty::Default
                && p.has(1)
            {
                self.dsw_b = p.read(1, input);
            }
            for (port, v) in [(2, &mut self.in0), (3, &mut self.in1), (4, &mut self.in2)] {
                if p.has(port) {
                    *v = p.read(port, input);
                }
            }
        }
        self.update_ym2203_ports();
    }

    fn render_video(&self, fb: &mut Framebuffer) {
        let w = SCREEN_W as usize;
        let h = SCREEN_H as usize;
        let screen_enable = (self.vregs[4] & 0x20) != 0;
        let flip = (self.vregs[4] & 0x10) != 0;
        let bg0_pri = (self.vregs[4] & 0x08) != 0;
        let bitmap_mode = (self.vregs[4] & 0x07) == 7;

        let rgba = fb.rgba_mut();
        if !screen_enable {
            for px in rgba.as_chunks_mut::<4>().0 {
                *px = [0, 0, 0, 0xFF];
            }
            return;
        }

        if bitmap_mode {
            for fb_y in 0..h {
                let y = fb_y as i32 + VIS_Y_START;
                let res_y = (if flip { 256 - y } else { y } & 0xFF) as usize;
                let row_base = res_y * 512;
                let dst_row = fb_y * w * 4;
                for x in 0..w {
                    let res_x = (if flip { 320 - x as i32 } else { x as i32 } & 0x1FF) as usize;
                    let pen = self.bitmap_ram[row_base + res_x] as usize;
                    rgba[dst_row + x * 4..dst_row + x * 4 + 4]
                        .copy_from_slice(&self.palette_rgba[pen]);
                }
            }
            return;
        }

        // Scroll registers live at VRAM 0xB3F4..0xB3FF.
        let mut bg0_dx = i32::from(self.vram[0xB3F4]) | (i32::from(self.vram[0xB3F5]) << 8);
        let bg0_dy = i32::from(self.vram[0xB3F6]);
        let mut bg1_dx = i32::from(self.vram[0xB3FC]) | (i32::from(self.vram[0xB3FD]) << 8);
        let bg1_dy = i32::from(self.vram[0xB3FE]);

        if flip {
            bg0_dx = ((bg0_dx & 0xFFFC) | ((bg0_dx - 3) & 0x0003)) ^ 0x0F;
            bg1_dx = ((bg1_dx & 0xFFFC) | ((bg1_dx - 3) & 0x0003)) ^ 0x0F;
        }

        let mut prio = [0u8; (SCREEN_W * SCREEN_H) as usize];

        // 1. BG1 (0x9000..0x9FFF), drawn opaque.
        let bg1_xoffs = if flip { -21 } else { 38 };
        self.draw_bg_layer(0x9000, bg1_dx, bg1_dy, bg1_xoffs, flip, true, false, rgba, &mut prio);

        // 2. BG0 (0x8000..0x8FFF), transparent pen 0; marks prio=1 when !bg0_pri.
        let bg0_xoffs = if flip { -11 } else { 28 };
        self.draw_bg_layer(
            0x8000, bg0_dx, bg0_dy, bg0_xoffs, flip, false, !bg0_pri, rgba, &mut prio,
        );

        // 3. Sprites (125 entries in sprram_buffer, 0x000..0x3E7).
        self.draw_sprites(flip, rgba, &prio);

        // 4. TX fixed layer (0xA000..0xAFFF, RAM tiles from vram[0..0x10000]).
        self.draw_tx_layer(flip, rgba);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_bg_layer(
        &self,
        vram_base: usize,
        dx: i32,
        dy: i32,
        scrolldx: i32,
        flip: bool,
        opaque: bool,
        mark_prio: bool,
        rgba: &mut [u8],
        prio: &mut [u8],
    ) {
        if self.num_gfx_tiles == 0 {
            if opaque {
                for px in rgba.as_chunks_mut::<4>().0 {
                    *px = self.palette_rgba[0];
                }
            }
            return;
        }
        let w = SCREEN_W as usize;
        let h = SCREEN_H as usize;
        let bank_hi = if self.variant == BoardVariant::Horshoes {
            usize::from(self.horshoes_gfxbank) << 12
        } else {
            0
        };
        let tile_banks = [
            usize::from(self.vregs[0]) << 10,
            usize::from(self.vregs[1]) << 10,
            usize::from(self.vregs[2]) << 10,
            usize::from(self.vregs[3]) << 10,
        ];

        for fb_y in 0..h {
            let screen_y = fb_y as i32 + VIS_Y_START;
            let map_y =
                if flip { (255 - screen_y - dy) & 0xFF } else { (screen_y - dy) & 0xFF } as usize;
            let tile_y = map_y >> 3;
            let fine_y = map_y & 7;
            let row_entry_base = vram_base + tile_y * 64 * 2;
            let dst_row = fb_y * w;

            for x in 0..w {
                let map_x = if flip {
                    (319 - x as i32 - dx - scrolldx) & 0x1FF
                } else {
                    (x as i32 - dx - scrolldx) & 0x1FF
                } as usize;
                let tile_x = map_x >> 3;
                let fine_x = map_x & 7;
                let entry_off = row_entry_base + tile_x * 2;
                let lo = usize::from(self.vram[entry_off]);
                let attr = self.vram[entry_off + 1];
                let code = (lo
                    | (usize::from(attr & 0x03) << 8)
                    | tile_banks[usize::from((attr >> 2) & 0x03)]
                    | bank_hi)
                    % self.num_gfx_tiles;
                let pen = self.gfx_tiles[code * 64 + fine_y * 8 + fine_x];
                if opaque || pen != 0 {
                    let pal_idx = usize::from(attr & 0xF0) | usize::from(pen);
                    let p = dst_row + x;
                    rgba[p * 4..p * 4 + 4].copy_from_slice(&self.palette_rgba[pal_idx]);
                    if mark_prio && pen != 0 {
                        prio[p] = 1;
                    }
                }
            }
        }
    }

    fn draw_sprites(&self, global_flip: bool, rgba: &mut [u8], prio: &[u8]) {
        if self.num_gfx_tiles < 4 {
            return;
        }
        let num_16x16 = self.num_gfx_tiles / 4;
        let w = SCREEN_W as i32;
        let h = SCREEN_H as i32;
        let bank_hi = if self.variant == BoardVariant::Horshoes {
            usize::from(self.horshoes_gfxbank) << 12
        } else {
            0
        };

        let mut count = 0usize;
        while count < 0x3E7 {
            let raw_code = usize::from(self.sprram_buffer[count])
                | (usize::from(self.sprram_buffer[count + 1]) << 8);
            let mut x = i32::from(self.sprram_buffer[count + 4])
                | (i32::from(self.sprram_buffer[count + 5] & 1) << 8);
            if x >= 319 {
                x -= 512;
            }
            let mut y = i32::from(self.sprram_buffer[count + 6]);
            if y >= 239 {
                y -= 256;
            }
            let col = usize::from(self.sprram_buffer[count + 2] & 0x0F);
            let behind_bg0 = (col & 0x08) != 0;
            let mut fx = (self.sprram_buffer[count + 3] & 0x01) != 0;
            let mut fy = (self.sprram_buffer[count + 3] & 0x02) != 0;

            let code_16 = (((raw_code << 2) | bank_hi) >> 2) % num_16x16;

            if global_flip {
                x = 304 - x;
                y = 240 - y;
                fx = !fx;
                fy = !fy;
            }

            let base_tile = code_16 * 4;
            let pal_base = col << 4;

            for py in 0..16i32 {
                let sy = y + py - VIS_Y_START;
                if sy < 0 || sy >= h {
                    continue;
                }
                let src_y = if fy { 15 - py } else { py } as usize;
                let sub_y = src_y >> 3;
                let fine_y = src_y & 7;
                let row_off = (sy as usize) * (SCREEN_W as usize);

                for px in 0..16i32 {
                    let sx = x + px;
                    if sx < 0 || sx >= w {
                        continue;
                    }
                    let src_x = if fx { 15 - px } else { px } as usize;
                    let sub_x = src_x >> 3;
                    let fine_x = src_x & 7;
                    let tile_idx = base_tile + sub_y * 2 + sub_x;
                    let pen = self.gfx_tiles[tile_idx * 64 + fine_y * 8 + fine_x];
                    if pen == 0 {
                        continue;
                    }
                    let p = row_off + (sx as usize);
                    if behind_bg0 && prio[p] != 0 {
                        continue;
                    }
                    rgba[p * 4..p * 4 + 4]
                        .copy_from_slice(&self.palette_rgba[pal_base | usize::from(pen)]);
                }
            }

            count += 8;
        }
    }

    fn draw_tx_layer(&self, flip: bool, rgba: &mut [u8]) {
        let w = SCREEN_W as usize;
        let h = SCREEN_H as usize;
        let scrolldx = -8i32;

        // Decode RAM tiles on demand into a small per-row cache or directly per pixel.
        for fb_y in 0..h {
            let screen_y = fb_y as i32 + VIS_Y_START;
            let map_y = (if flip { 255 - screen_y } else { screen_y } & 0xFF) as usize;
            let tile_y = map_y >> 3;
            let fine_y = map_y & 7;
            let row_entry_base = 0xA000 + tile_y * 64 * 2;
            let dst_row = fb_y * w;

            for x in 0..w {
                let map_x = if flip {
                    (319 - x as i32 - scrolldx) & 0x1FF
                } else {
                    (x as i32 - scrolldx) & 0x1FF
                } as usize;
                let tile_x = map_x >> 3;
                let fine_x = map_x & 7;
                let entry_off = row_entry_base + tile_x * 2;
                let lo = usize::from(self.vram[entry_off]);
                let attr = self.vram[entry_off + 1];
                let code = lo | (usize::from(attr & 0x07) << 8);
                let tile_off = code * 32 + fine_y * 4;
                let (b_lo, b_hi, bit) = if fine_x < 4 {
                    (self.vram[tile_off], self.vram[tile_off + 1], fine_x)
                } else {
                    (self.vram[tile_off + 2], self.vram[tile_off + 3], fine_x - 4)
                };
                let pen = (((b_hi >> (4 + bit)) & 1) << 3)
                    | (((b_hi >> bit) & 1) << 2)
                    | (((b_lo >> (4 + bit)) & 1) << 1)
                    | ((b_lo >> bit) & 1);
                if pen != 0 {
                    let pal_idx = usize::from(attr & 0xF0) | usize::from(pen);
                    let p = dst_row + x;
                    rgba[p * 4..p * 4 + 4].copy_from_slice(&self.palette_rgba[pal_idx]);
                }
            }
        }
    }
}

/// Main TC0090LVC Z80 bus adapter.
struct MainBus<'a> {
    st: &'a mut BoardState,
}

impl Z80Bus for MainBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x5FFF => self.st.main_rom_r(usize::from(address)),
            0x6000..=0x7FFF => {
                let addr = (usize::from(self.st.rom_bank) << 13) | usize::from(address & 0x1FFF);
                self.st.main_rom_r(addr)
            }
            0x8000..=0xBFFF => match self.st.variant {
                BoardVariant::Fhawk => match address {
                    0x8000..=0x9FFF => self.st.shared_ram[usize::from(address - 0x8000)],
                    0xA000..=0xBFFF => self.st.main_ram[usize::from(address - 0xA000)],
                    _ => 0xFF,
                },
                BoardVariant::Champwr => match address {
                    0x8000..=0x9FFF => self.st.main_ram[usize::from(address - 0x8000)],
                    0xA000..=0xBFFF => self.st.shared_ram[usize::from(address - 0xA000)],
                    _ => 0xFF,
                },
                BoardVariant::Raimais => match address {
                    0x8000..=0x87FF => self.st.dpram.right_r(usize::from(address - 0x8000)),
                    0x8800..=0x8801 => self.st.ioc.read_tc0040(
                        usize::from(address & 1),
                        self.st.dsw_a,
                        self.st.dsw_b,
                        self.st.in0,
                        self.st.in1,
                        self.st.in2,
                    ),
                    0x8C00 => 0x00,
                    0x8C01 => self.st.syt.master_comm_r(),
                    0xA000..=0xBFFF => self.st.main_ram[usize::from(address - 0xA000)],
                    _ => 0xFF,
                },
                BoardVariant::Kurikint => match address {
                    0x8000..=0x9FFF => self.st.main_ram[usize::from(address - 0x8000)],
                    0xA000..=0xA7FF => self.st.dpram.right_r(usize::from(address - 0xA000)),
                    0xA800..=0xA801 => self.st.ioc.read_tc0040(
                        usize::from(address & 1),
                        self.st.dsw_a,
                        self.st.dsw_b,
                        self.st.in0,
                        self.st.in1,
                        self.st.in2,
                    ),
                    _ => 0xFF,
                },
                BoardVariant::Evilston => match address {
                    0x8000..=0x9FFF => self.st.main_ram[usize::from(address - 0x8000)],
                    0xA000..=0xA7FF => self.st.dpram.right_r(usize::from(address - 0xA000)),
                    0xA800..=0xA807 => self.st.ioc.read(
                        usize::from(address & 7),
                        self.st.dsw_a,
                        self.st.dsw_b,
                        self.st.in0,
                        self.st.in1,
                        self.st.in2,
                    ),
                    _ => 0xFF,
                },
                BoardVariant::Plotting => match address {
                    0x8000..=0x9FFF => self.st.main_ram[usize::from(address - 0x8000)],
                    0xA000..=0xA003 => {
                        self.st.mux_select = ((address >> 1) & 1) as u8;
                        self.st.update_ym2203_ports();
                        self.st.ym2203.read_port((address & 1) as u8)
                    }
                    _ => 0xFF,
                },
                BoardVariant::Puzznic => match address {
                    0x8000..=0x9FFF => self.st.main_ram[usize::from(address - 0x8000)],
                    0xA000..=0xA003 => {
                        self.st.mux_select = ((address >> 1) & 1) as u8;
                        self.st.update_ym2203_ports();
                        self.st.ym2203.read_port((address & 1) as u8)
                    }
                    0xA800 => 0xFF,
                    0xB800 => self.st.mcu.data_r(),
                    0xB801 => 0x01,
                    _ => 0xFF,
                },
                BoardVariant::Puzznici => match address {
                    0x8000..=0x9FFF => self.st.main_ram[usize::from(address - 0x8000)],
                    0xA000..=0xA003 => {
                        self.st.mux_select = ((address >> 1) & 1) as u8;
                        self.st.update_ym2203_ports();
                        self.st.ym2203.read_port((address & 1) as u8)
                    }
                    0xA800 => 0xFF,
                    0xB801 => 0x01,
                    _ => 0xFF,
                },
                BoardVariant::Horshoes => match address {
                    0x8000..=0x9FFF => self.st.main_ram[usize::from(address - 0x8000)],
                    0xA000..=0xA003 => {
                        self.st.mux_select = ((address >> 1) & 1) as u8;
                        self.st.update_ym2203_ports();
                        self.st.ym2203.read_port((address & 1) as u8)
                    }
                    0xA800..=0xA80F if (address & 0x0003) == 0 => {
                        self.st.upd4701.read_xy(((address >> 2) & 3) as u8)
                    }
                    0xA802 => {
                        self.st.upd4701.reset_x();
                        0xFF
                    }
                    0xA803 => {
                        self.st.upd4701.reset_y();
                        0xFF
                    }
                    0xB801 => 0xFF,
                    _ => 0xFF,
                },
                BoardVariant::Palamed => match address {
                    0x8000..=0x9FFF => self.st.main_ram[usize::from(address - 0x8000)],
                    0xA000..=0xA003 => {
                        self.st.update_ym2203_ports();
                        self.st.ym2203.read_port((address & 1) as u8)
                    }
                    0xA800 => self.st.in0,
                    0xA801 => self.st.in1,
                    0xA802 => self.st.in2,
                    0xA803 => self.st.ppi_ctrl,
                    0xB001 => 0xFF,
                    _ => 0xFF,
                },
            },
            0xC000..=0xFDFF => {
                let off = usize::from(address - 0xC000);
                let bank = usize::from(self.st.ram_bank[(off >> 12) & 3]);
                let vaddr = (bank << 12) | (off & 0x0FFF);
                self.st.vram_space_r(vaddr)
            }
            0xFE00..=0xFEFF => self.st.vregs[usize::from(address & 0xFF)],
            0xFF00..=0xFFFF => match address & 0x0F {
                0..=2 => self.st.irq_vector[usize::from(address & 0x0F)],
                3 => self.st.irq_enable,
                4..=7 => self.st.ram_bank[usize::from((address & 0x0F) - 4)],
                8 => self.st.rom_bank,
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x0000..=0x7FFF => {}
            0x8000..=0xBFFF => match self.st.variant {
                BoardVariant::Fhawk => match address {
                    0x8000..=0x9FFF => self.st.shared_ram[usize::from(address - 0x8000)] = value,
                    0xA000..=0xBFFF => self.st.main_ram[usize::from(address - 0xA000)] = value,
                    _ => {}
                },
                BoardVariant::Champwr => match address {
                    0x8000..=0x9FFF => self.st.main_ram[usize::from(address - 0x8000)] = value,
                    0xA000..=0xBFFF => self.st.shared_ram[usize::from(address - 0xA000)] = value,
                    _ => {}
                },
                BoardVariant::Raimais => match address {
                    0x8000..=0x87FF => self.st.dpram.right_w(usize::from(address - 0x8000), value),
                    0x8800..=0x8801 => self.st.ioc.write_tc0040(usize::from(address & 1), value),
                    0x8C00 => self.st.syt.master_port_w(value),
                    0x8C01 => {
                        if self.st.syt.master_comm_w(value) {
                            self.st.audio_reset_requested = true;
                        }
                        self.st.update_syt_nmi();
                    }
                    0xA000..=0xBFFF => self.st.main_ram[usize::from(address - 0xA000)] = value,
                    _ => {}
                },
                BoardVariant::Kurikint => match address {
                    0x8000..=0x9FFF => self.st.main_ram[usize::from(address - 0x8000)] = value,
                    0xA000..=0xA7FF => self.st.dpram.right_w(usize::from(address - 0xA000), value),
                    0xA800..=0xA801 => self.st.ioc.write_tc0040(usize::from(address & 1), value),
                    _ => {}
                },
                BoardVariant::Evilston => match address {
                    0x8000..=0x9FFF => self.st.main_ram[usize::from(address - 0x8000)] = value,
                    0xA000..=0xA7FF => {
                        self.st.dpram.right_w(usize::from(address - 0xA000), value);
                        self.st.update_dpram_nmi();
                    }
                    0xA800..=0xA807 => self.st.ioc.write(usize::from(address & 7), value),
                    _ => {}
                },
                BoardVariant::Plotting => match address {
                    0x8000..=0x9FFF => self.st.main_ram[usize::from(address - 0x8000)] = value,
                    0xA000..=0xA003 => self.st.ym2203.write_port((address & 1) as u8, value),
                    _ => {}
                },
                BoardVariant::Puzznic => match address {
                    0x8000..=0x9FFF => self.st.main_ram[usize::from(address - 0x8000)] = value,
                    0xA000..=0xA003 => self.st.ym2203.write_port((address & 1) as u8, value),
                    0xB800 => self.st.mcu.data_w(value),
                    _ => {}
                },
                BoardVariant::Puzznici => match address {
                    0x8000..=0x9FFF => self.st.main_ram[usize::from(address - 0x8000)] = value,
                    0xA000..=0xA003 => self.st.ym2203.write_port((address & 1) as u8, value),
                    _ => {}
                },
                BoardVariant::Horshoes => match address {
                    0x8000..=0x9FFF => self.st.main_ram[usize::from(address - 0x8000)] = value,
                    0xA000..=0xA003 => self.st.ym2203.write_port((address & 1) as u8, value),
                    0xB802 => self.st.horshoes_gfxbank = value,
                    _ => {}
                },
                BoardVariant::Palamed => match address {
                    0x8000..=0x9FFF => self.st.main_ram[usize::from(address - 0x8000)] = value,
                    0xA000..=0xA003 => self.st.ym2203.write_port((address & 1) as u8, value),
                    0xA803 => self.st.ppi_ctrl = value,
                    _ => {}
                },
            },
            0xC000..=0xFDFF => {
                let off = usize::from(address - 0xC000);
                let bank = usize::from(self.st.ram_bank[(off >> 12) & 3]);
                let vaddr = (bank << 12) | (off & 0x0FFF);
                self.st.vram_space_w(vaddr, value);
            }
            0xFE00..=0xFEFF => {
                self.st.vregs[usize::from(address & 0xFF)] = value;
            }
            0xFF00..=0xFFFF => match address & 0x0F {
                0..=2 => self.st.irq_vector[usize::from(address & 0x0F)] = value,
                3 => {
                    self.st.irq_enable = value;
                    if (self.st.irq_enable & (1 << self.st.last_irq_level)) == 0 {
                        self.st.main_irq_line = false;
                    }
                }
                4..=7 => self.st.ram_bank[usize::from((address & 0x0F) - 4)] = value,
                8 => self.st.rom_bank = value,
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
        self.st.main_irq_line
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.st.main_irq_line = false;
        self.st.irq_vector[usize::from(self.st.last_irq_level.min(2))]
    }
}

/// Slave Z80 bus adapter (`fhawk`, `champwr`, `raimais`).
struct SlaveBus<'a> {
    st: &'a mut BoardState,
}

impl Z80Bus for SlaveBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match self.st.variant {
            BoardVariant::Raimais => match address {
                0x0000..=0xBFFF => {
                    self.st.slave_rom[usize::from(address) % self.st.slave_rom.len()]
                }
                0xC000..=0xDFFF => self.st.slave_ram[usize::from(address - 0xC000)],
                0xE000..=0xE7FF => self.st.dpram.left_r(usize::from(address - 0xE000)),
                _ => 0xFF,
            },
            BoardVariant::Fhawk => match address {
                0x0000..=0x7FFF => {
                    self.st.slave_rom[usize::from(address) % self.st.slave_rom.len()]
                }
                0x8000..=0xBFFF => {
                    let off = (usize::from(self.st.slave_rombank & 0x0F) << 14)
                        | usize::from(address & 0x3FFF);
                    self.st.slave_rom[off % self.st.slave_rom.len()]
                }
                0xC800 => 0x00,
                0xC801 => self.st.syt.master_comm_r(),
                0xD000..=0xD007 => self.st.ioc.read(
                    usize::from(address & 7),
                    self.st.dsw_a,
                    self.st.dsw_b,
                    self.st.in0,
                    self.st.in1,
                    self.st.in2,
                ),
                0xE000..=0xFFFF => self.st.shared_ram[usize::from(address - 0xE000)],
                _ => 0xFF,
            },
            BoardVariant::Champwr => match address {
                0x0000..=0x7FFF => {
                    self.st.slave_rom[usize::from(address) % self.st.slave_rom.len()]
                }
                0x8000..=0xBFFF => {
                    let off = (usize::from(self.st.slave_rombank & 0x0F) << 14)
                        | usize::from(address & 0x3FFF);
                    self.st.slave_rom[off % self.st.slave_rom.len()]
                }
                0xC000..=0xDFFF => self.st.shared_ram[usize::from(address - 0xC000)],
                0xE000..=0xE007 => self.st.ioc.read(
                    usize::from(address & 7),
                    self.st.dsw_a,
                    self.st.dsw_b,
                    self.st.in0,
                    self.st.in1,
                    self.st.in2,
                ),
                0xE008..=0xE00F | 0xE800 => 0x00,
                0xE801 => self.st.syt.master_comm_r(),
                0xF000 => self.st.slave_rombank,
                _ => 0xFF,
            },
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match self.st.variant {
            BoardVariant::Raimais => match address {
                0xC000..=0xDFFF => self.st.slave_ram[usize::from(address - 0xC000)] = value,
                0xE000..=0xE7FF => self.st.dpram.left_w(usize::from(address - 0xE000), value),
                _ => {}
            },
            BoardVariant::Fhawk => match address {
                0xC000 => self.st.slave_rombank = value & 0x0F,
                0xC800 => self.st.syt.master_port_w(value),
                0xC801 => {
                    if self.st.syt.master_comm_w(value) {
                        self.st.audio_reset_requested = true;
                    }
                    self.st.update_syt_nmi();
                }
                0xD000..=0xD007 => self.st.ioc.write(usize::from(address & 7), value),
                0xE000..=0xFFFF => self.st.shared_ram[usize::from(address - 0xE000)] = value,
                _ => {}
            },
            BoardVariant::Champwr => match address {
                0xC000..=0xDFFF => self.st.shared_ram[usize::from(address - 0xC000)] = value,
                0xE000..=0xE007 => self.st.ioc.write(usize::from(address & 7), value),
                0xE800 => self.st.syt.master_port_w(value),
                0xE801 => {
                    if self.st.syt.master_comm_w(value) {
                        self.st.audio_reset_requested = true;
                    }
                    self.st.update_syt_nmi();
                }
                0xF000 => self.st.slave_rombank = value & 0x0F,
                _ => {}
            },
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.st.slave_irq_line
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.st.slave_irq_line = false;
        0xFF
    }
}

/// Audio Z80 bus adapter (`kurikint`, `evilston`, `raimais`, `fhawk`, `champwr`).
struct AudioBus<'a> {
    st: &'a mut BoardState,
}

impl Z80Bus for AudioBus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let rom_len = self.st.audio_rom.len().max(1);
        match self.st.variant {
            BoardVariant::Kurikint => match address {
                0x0000..=0x7FFF => self.st.audio_rom[usize::from(address) % rom_len],
                0xC000..=0xDFFF => self.st.audio_ram[usize::from(address - 0xC000)],
                0xE000..=0xE7FF => self.st.dpram.left_r(usize::from(address - 0xE000)),
                0xE800..=0xE801 => self.st.ym2203_read_at(at, (address & 1) as u8),
                _ => 0xFF,
            },
            BoardVariant::Evilston => match address {
                0x0000..=0xBFFF => self.st.audio_rom[usize::from(address) % rom_len],
                0xC000..=0xDFFF => self.st.audio_ram[usize::from(address - 0xC000)],
                0xE000..=0xE7FF => {
                    let v = self.st.dpram.left_r(usize::from(address - 0xE000));
                    self.st.update_dpram_nmi();
                    v
                }
                0xE800..=0xE801 => self.st.ym2203_read_at(at, (address & 1) as u8),
                0xF000..=0xF7FF => {
                    let off =
                        (usize::from(self.st.audio_rombank) << 14) | usize::from(address - 0xF000);
                    self.st.audio_rom[off % rom_len]
                }
                _ => 0xFF,
            },
            BoardVariant::Raimais => match address {
                0x0000..=0x3FFF => self.st.audio_rom[usize::from(address) % rom_len],
                0x4000..=0x7FFF => {
                    let off = (usize::from(self.st.audio_rombank & 3) << 14)
                        | usize::from(address & 0x3FFF);
                    self.st.audio_rom[off % rom_len]
                }
                0xC000..=0xDFFF => self.st.audio_ram[usize::from(address - 0xC000)],
                0xE000..=0xE003 => self.st.ym2610_read_at(at, (address & 3) as u8),
                0xE200 => 0x00,
                0xE201 => {
                    let v = self.st.syt.slave_comm_r();
                    self.st.update_syt_nmi();
                    v
                }
                _ => 0xFF,
            },
            BoardVariant::Fhawk => match address {
                0x0000..=0x3FFF => self.st.audio_rom[usize::from(address) % rom_len],
                0x4000..=0x7FFF => {
                    let off = (usize::from(self.st.audio_rombank & 3) << 14)
                        | usize::from(address & 0x3FFF);
                    self.st.audio_rom[off % rom_len]
                }
                0x8000..=0x9FFF => self.st.audio_ram[usize::from(address - 0x8000)],
                0xE000 => 0x00,
                0xE001 => {
                    let v = self.st.syt.slave_comm_r();
                    self.st.update_syt_nmi();
                    v
                }
                0xF000..=0xF001 => self.st.ym2203_read_at(at, (address & 1) as u8),
                _ => 0xFF,
            },
            BoardVariant::Champwr => match address {
                0x0000..=0x3FFF => self.st.audio_rom[usize::from(address) % rom_len],
                0x4000..=0x7FFF => {
                    let off = (usize::from(self.st.audio_rombank & 3) << 14)
                        | usize::from(address & 0x3FFF);
                    self.st.audio_rom[off % rom_len]
                }
                0x8000..=0x8FFF => self.st.audio_ram[usize::from(address - 0x8000)],
                0x9000..=0x9001 => self.st.ym2203_read_at(at, (address & 1) as u8),
                0xA000 => 0x00,
                0xA001 => {
                    let v = self.st.syt.slave_comm_r();
                    self.st.update_syt_nmi();
                    v
                }
                _ => 0xFF,
            },
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match self.st.variant {
            BoardVariant::Kurikint => match address {
                0xC000..=0xDFFF => self.st.audio_ram[usize::from(address - 0xC000)] = value,
                0xE000..=0xE7FF => self.st.dpram.left_w(usize::from(address - 0xE000), value),
                0xE800..=0xE801 => self.st.ym2203_write_at(at, (address & 1) as u8, value),
                _ => {}
            },
            BoardVariant::Evilston => match address {
                0xC000..=0xDFFF => self.st.audio_ram[usize::from(address - 0xC000)] = value,
                0xE000..=0xE7FF => self.st.dpram.left_w(usize::from(address - 0xE000), value),
                0xE800..=0xE801 => self.st.ym2203_write_at(at, (address & 1) as u8, value),
                _ => {}
            },
            BoardVariant::Raimais => match address {
                0xC000..=0xDFFF => self.st.audio_ram[usize::from(address - 0xC000)] = value,
                0xE000..=0xE003 => self.st.ym2610_write_at(at, (address & 3) as u8, value),
                0xE200 => self.st.syt.slave_port_w(value),
                0xE201 => {
                    self.st.syt.slave_comm_w(value);
                    self.st.update_syt_nmi();
                }
                0xF200 => self.st.audio_rombank = value & 0x03,
                _ => {}
            },
            BoardVariant::Fhawk => match address {
                0x8000..=0x9FFF => self.st.audio_ram[usize::from(address - 0x8000)] = value,
                0xE000 => self.st.syt.slave_port_w(value),
                0xE001 => {
                    self.st.syt.slave_comm_w(value);
                    self.st.update_syt_nmi();
                }
                0xF000..=0xF001 => self.st.ym2203_write_at(at, (address & 1) as u8, value),
                _ => {}
            },
            BoardVariant::Champwr => match address {
                0x8000..=0x8FFF => self.st.audio_ram[usize::from(address - 0x8000)] = value,
                0x9000..=0x9001 => self.st.ym2203_write_at(at, (address & 1) as u8, value),
                0xA000 => self.st.syt.slave_port_w(value),
                0xA001 => {
                    self.st.syt.slave_comm_w(value);
                    self.st.update_syt_nmi();
                }
                0xB000 => {
                    self.st.adpcm_pos =
                        ((self.st.adpcm_pos & 0x00FFFF) | (u32::from(value) << 16)) & 0x1FFFF;
                }
                0xC000 => {
                    self.st.adpcm_pos = (self.st.adpcm_pos & 0xFF00FF) | (u32::from(value) << 8);
                }
                0xD000 => {
                    self.st.msm.set_reset(false);
                }
                0xE000 => {
                    self.st.msm.set_reset(true);
                    self.st.adpcm_pos &= 0x1FF00;
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        match self.st.variant {
            BoardVariant::Raimais => self.st.ym2610.irq(),
            BoardVariant::Fhawk | BoardVariant::Champwr => self.st.ym2203.irq(),
            BoardVariant::Kurikint | BoardVariant::Evilston => self.st.audio_irq_line,
            _ => false,
        }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        if matches!(self.st.variant, BoardVariant::Kurikint | BoardVariant::Evilston) {
            self.st.audio_irq_line = false;
        }
        0xFF
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.st.audio_nmi_pending {
            self.st.audio_nmi_pending = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.st.audio_nmi_pending { at } else { u64::MAX }
    }
}

/// Complete Taito L-System arcade board driver.
struct TaitoLDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: Z80Cpu,
    slave_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    state: BoardState,
    fb: Framebuffer,
    mixer: AudioMixer,
    ym_buf_mono: Vec<i16>,
    ym2610_buf_stereo: Vec<i16>,
    msm_buf_mono: Vec<i16>,
    main_cycle_rem: f64,
    sub_cycle_rem: f64,
    mcu_cycle_rem: f64,
    ym_sample_rem: f64,
    msm_sample_rem: f64,
    audio_frame_rem: f64,
}

impl TaitoLDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let variant = BoardVariant::from_shortname(desc.shortname);
        let input_layout = InputLayout::from_shortname(desc.shortname);

        let mut main_rom = pad_pow2(rom_set.require_region("maincpu")?, 0x10000);
        if desc.shortname == "plottinga" {
            for b in &mut main_rom {
                *b = b.reverse_bits();
            }
        }

        let slave_rom = if variant.has_slave() {
            rom_set.require_region("slave")?.to_vec()
        } else {
            Vec::new()
        };
        let audio_rom = if variant.has_audio_cpu() {
            rom_set.require_region("audiocpu")?.to_vec()
        } else {
            Vec::new()
        };

        let gfx_raw = if let Some(gfx) = rom_set.region("maincpu:gfx") {
            gfx.to_vec()
        } else if let Some(raw) = rom_set.region("gfx_raw") {
            reconstruct_horshoes_gfx(raw)
        } else {
            return Err(format!(
                "ROM set '{}' is missing 'maincpu:gfx' or 'gfx_raw'",
                desc.shortname
            ));
        };
        let gfx_tiles = decode_rom_tiles(&gfx_raw);
        let num_gfx_tiles = gfx_tiles.len() / 64;

        let adpcm_rom = if variant.uses_ym2610() {
            rom_set.region("ymsnd:adpcma").unwrap_or(&[]).to_vec()
        } else if variant.uses_msm5205() {
            rom_set.region("adpcm").unwrap_or(&[]).to_vec()
        } else {
            Vec::new()
        };

        let mcu = if variant == BoardVariant::Puzznic {
            PuzznicMcu::new(rom_set.region("mcu:mcu"))
        } else {
            PuzznicMcu::new(None)
        };

        let mut state = BoardState {
            variant,
            input_layout,
            shortname: desc.shortname,
            ports: Ports::find(TL_PORTS, &TL_PORT_TAGS, desc.shortname)
                .or_else(|| Ports::find(TL_PORTS, &TL_PORT_TAGS, desc.parent?)),
            main_rom,
            slave_rom,
            audio_rom,
            adpcm_rom,
            gfx_tiles,
            num_gfx_tiles,
            vram: vec![0; 0x10000],
            bitmap_ram: vec![0; 0x20000],
            palette_ram: [0; 512],
            palette_rgba: [[0, 0, 0, 0xFF]; 256],
            vregs: [0; 256],
            sprram_buffer: [0; 0x400],
            irq_vector: [0; 3],
            irq_enable: 0,
            ram_bank: [0x80; 4],
            rom_bank: 0,
            last_irq_level: 0,
            main_irq_line: false,
            main_ram: [0; 0x2000],
            shared_ram: [0; 0x2000],
            slave_ram: [0; 0x2000],
            audio_ram: [0; 0x2000],
            dpram: Mb8421::default(),
            slave_rombank: 0,
            audio_rombank: 0,
            horshoes_gfxbank: 0,
            slave_irq_line: false,
            audio_irq_line: false,
            audio_nmi_pending: false,
            audio_prev_nmi: false,
            ym_busy_until: 0,
            audio_reset_requested: false,
            ioc: Tc0220Ioc::new(),
            syt: Tc0140Syt::new(),
            ppi_ctrl: 0x9B,
            mux_select: 0,
            upd4701: Upd4701::default(),
            mcu,
            ym2203: Ym2203::new(),
            ym2610: opnb(0.375),
            msm: Msm5205::with_variant(ChipVariant::Msm5205),
            adpcm_pos: 0,
            adpcm_data: -1,
            msm_volume: 0xFF,
            dsw_a: 0xFF,
            dsw_b: 0xFF,
            in0: 0xFF,
            in1: 0xFF,
            in2: 0xFF,
            coin_pulse_counter: [0; 2],
            prev_coin: [false; 2],
        };
        state.reset();

        Ok(Self {
            desc,
            config: *config,
            main_cpu: crate::z80::power_on(),
            slave_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            state,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ym_buf_mono: Vec::with_capacity(1200),
            ym2610_buf_stereo: Vec::with_capacity(2400),
            msm_buf_mono: Vec::with_capacity(256),
            main_cycle_rem: 0.0,
            sub_cycle_rem: 0.0,
            mcu_cycle_rem: 0.0,
            ym_sample_rem: 0.0,
            msm_sample_rem: 0.0,
            audio_frame_rem: 0.0,
        })
    }

    fn step_sound_for_line(&mut self, line_hz: f64, render_audio: bool) {
        if self.state.variant.uses_ym2610() {
            let native_hz = YM2610_CLOCK_HZ / f64::from(forge_ym2610::CLOCKS_PER_SAMPLE);
            self.ym_sample_rem += native_hz / line_hz;
            let count = self.ym_sample_rem.floor() as usize;
            self.ym_sample_rem -= count as f64;
            if render_audio {
                for _ in 0..count {
                    let (l, r) =
                        self.state.ym2610.step_sample(&self.state.adpcm_rom, &self.state.adpcm_rom);
                    self.ym2610_buf_stereo.push(l);
                    self.ym2610_buf_stereo.push(r);
                }
            } else {
                self.state.ym2610.step_timers_only(count as u32);
            }
        } else {
            let clk = self.state.variant.ym2203_clock_hz();
            let native_hz = clk / f64::from(self.state.ym2203.clocks_per_sample());
            self.ym_sample_rem += native_hz / line_hz;
            let count = self.ym_sample_rem.floor() as u32;
            self.ym_sample_rem -= f64::from(count);
            if render_audio {
                let ssg = if self.state.variant == BoardVariant::Evilston { 0.25 } else { 0.20 };
                let (fm, ssg) = (route(0.80, YM2203_FM), route(ssg, YM2203_SSG));
                for _ in 0..count {
                    let s = self.state.ym2203.step_sample_mixed(fm, ssg);
                    self.ym_buf_mono.push(half(s));
                }
            } else {
                self.state.ym2203.step_timers_only(count);
            }
        }

        if self.state.variant.uses_msm5205() {
            // 384 kHz / 48 = 8 kHz VCK sample rate.
            let msm_hz = MSM5205_CLOCK_HZ / 48.0;
            self.msm_sample_rem += msm_hz / line_hz;
            let count = self.msm_sample_rem.floor() as usize;
            self.msm_sample_rem -= count as f64;
            for _ in 0..count {
                self.state.step_msm5205_vck();
                if render_audio {
                    let s = (i32::from(self.state.msm.output()) * i32::from(self.state.msm_volume))
                        / 255;
                    self.msm_buf_mono.push(s.clamp(-32768, 32767) as i16);
                }
            }
        }
    }
}

impl ArcadeDriver for TaitoLDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.state.variant {
            BoardVariant::Raimais => {
                "Taito L-System (TC0090LVC + 2x Z80, YM2610, TC0140SYT)".to_owned()
            }
            BoardVariant::Champwr => {
                "Taito L-System (TC0090LVC + 2x Z80, YM2203 + MSM5205)".to_owned()
            }
            BoardVariant::Fhawk => {
                "Taito L-System (TC0090LVC + 2x Z80, YM2203, PC060HA)".to_owned()
            }
            BoardVariant::Kurikint | BoardVariant::Evilston => {
                "Taito L-System (TC0090LVC + Z80, YM2203, MB8421)".to_owned()
            }
            BoardVariant::Puzznic => {
                "Taito L-System (TC0090LVC + MC68705P3 MCU, YM2203)".to_owned()
            }
            BoardVariant::Horshoes => {
                "Taito L-System (TC0090LVC, YM2203, uPD4701A Trackball)".to_owned()
            }
            _ => "Taito L-System (TC0090LVC, YM2203)".to_owned(),
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.update_inputs(input, &self.config);

        let refresh_hz = self.desc.screen.refresh_hz.max(30.0);
        let speed_scale = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let line_hz = refresh_hz * f64::from(TOTAL_LINES);
        let main_per_line = (MAIN_CLOCK_HZ * speed_scale) / line_hz;
        let sub_per_line = SUB_CLOCK_HZ / line_hz;
        let mcu_per_line = MCU_E_CLOCK_HZ / line_hz;

        self.ym_buf_mono.clear();
        self.ym2610_buf_stereo.clear();
        self.msm_buf_mono.clear();

        let has_slave = self.state.variant.has_slave();
        let has_audio = self.state.variant.has_audio_cpu();
        let has_mcu = self.state.mcu.enabled;

        for line in 0..TOTAL_LINES {
            if line == 240 {
                // Capture active display before VBlank latch and VBlank IRQ handlers run.
                if render_video {
                    self.state.render_video(&mut self.fb);
                }
                // VBlank rising edge: latch sprite RAM buffer and trigger slave/audio vblank IRQs.
                self.state.sprram_buffer.copy_from_slice(&self.state.vram[0xB000..0xB400]);
                if has_slave {
                    self.state.slave_irq_line = true;
                }
                if matches!(self.state.variant, BoardVariant::Kurikint | BoardVariant::Evilston) {
                    self.state.audio_irq_line = true;
                }
            }

            // TC0090LVC scanline interrupts (IM 2 only, matching MAME plgirls guard).
            if self.main_cpu.im == 2 {
                if line == 120 && (self.state.irq_enable & 1) != 0 {
                    self.state.last_irq_level = 0;
                    self.state.main_irq_line = true;
                } else if line == 0 && (self.state.irq_enable & 2) != 0 {
                    self.state.last_irq_level = 1;
                    self.state.main_irq_line = true;
                } else if line == 240 && (self.state.irq_enable & 4) != 0 {
                    self.state.last_irq_level = 2;
                    self.state.main_irq_line = true;
                }
            }

            // Main TC0090LVC CPU slice.
            self.main_cycle_rem += main_per_line;
            let main_ticks = self.main_cycle_rem.floor() as u64;
            self.main_cycle_rem -= main_ticks as f64;
            if main_ticks > 0 {
                let target = self.main_cpu.cycles().saturating_add(main_ticks);
                let mut bus = MainBus { st: &mut self.state };
                crate::trace::run_z80(&mut self.main_cpu, &mut bus, target);
            }

            // Optional MC68705P3 protection MCU slice (`puzznic`).
            if has_mcu {
                self.mcu_cycle_rem += mcu_per_line;
                let mcu_ticks = self.mcu_cycle_rem.floor() as u64;
                self.mcu_cycle_rem -= mcu_ticks as f64;
                self.state.mcu.step_cycles(mcu_ticks);
            }

            // Optional slave and audio Z80 slices.
            if has_slave || has_audio {
                self.sub_cycle_rem += sub_per_line;
                let sub_ticks = self.sub_cycle_rem.floor() as u64;
                self.sub_cycle_rem -= sub_ticks as f64;
                if sub_ticks > 0 {
                    if has_slave {
                        let target = self.slave_cpu.cycles().saturating_add(sub_ticks);
                        let mut bus = SlaveBus { st: &mut self.state };
                        crate::trace::run_z80_as("slave", &mut self.slave_cpu, &mut bus, target);
                    }
                    if has_audio {
                        if self.state.audio_reset_requested {
                            self.state.audio_reset_requested = false;
                            self.audio_cpu.reset();
                            self.state.audio_nmi_pending = false;
                            self.state.ym_busy_until = 0;
                        }
                        if !self.state.syt.sound_reset {
                            let target = self.audio_cpu.cycles().saturating_add(sub_ticks);
                            let mut bus = AudioBus { st: &mut self.state };
                            crate::trace::run_z80_as(
                                "audiocpu",
                                &mut self.audio_cpu,
                                &mut bus,
                                target,
                            );
                        }
                    }
                }
            }

            self.step_sound_for_line(line_hz, render_audio);
        }

        // Resample and mix audio for this frame.
        self.audio_frame_rem += f64::from(DEFAULT_SAMPLE_RATE) / refresh_hz;
        let out_frames = self.audio_frame_rem.floor() as usize;
        self.audio_frame_rem -= out_frames as f64;
        self.mixer.begin_frame(out_frames);
        if render_audio {
            if self.state.variant.uses_ym2610() {
                self.mixer.mix_resampled_sum(&self.ym2610_buf_stereo, 256);
            } else {
                self.mixer.mix_resampled_mono(&self.ym_buf_mono, DOUBLE);
            }
            if self.state.variant.uses_msm5205() {
                self.mixer.mix_resampled_mono(&self.msm_buf_mono, route(0.80, MSM5205));
            }
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.slave_cpu = crate::z80::power_on();
        self.audio_cpu = crate::z80::power_on();
        self.state.reset();
        self.mixer.reset();
        self.main_cycle_rem = 0.0;
        self.sub_cycle_rem = 0.0;
        self.mcu_cycle_rem = 0.0;
        self.ym_sample_rem = 0.0;
        self.msm_sample_rem = 0.0;
        self.audio_frame_rem = 0.0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TTOL", 1, |io, _| {
            self.main_cpu.state(io);
            self.slave_cpu.state(io);
            self.audio_cpu.state(io);
            io.bytes(&mut self.state.vram);
            io.bytes(&mut self.state.bitmap_ram);
            io.bytes(&mut self.state.palette_ram);
            io.bytes(&mut self.state.vregs);
            io.bytes(&mut self.state.sprram_buffer);
            io.bytes(&mut self.state.irq_vector);
            self.state.irq_enable.state(io);
            io.bytes(&mut self.state.ram_bank);
            self.state.rom_bank.state(io);
            self.state.last_irq_level.state(io);
            self.state.main_irq_line.state(io);
            io.bytes(&mut self.state.main_ram);
            io.bytes(&mut self.state.shared_ram);
            io.bytes(&mut self.state.slave_ram);
            io.bytes(&mut self.state.audio_ram);
            self.state.dpram.state(io);
            self.state.slave_rombank.state(io);
            self.state.audio_rombank.state(io);
            self.state.horshoes_gfxbank.state(io);
            self.state.slave_irq_line.state(io);
            self.state.audio_irq_line.state(io);
            self.state.audio_nmi_pending.state(io);
            self.state.audio_prev_nmi.state(io);
            self.state.audio_reset_requested.state(io);
            self.state.ioc.state(io);
            self.state.syt.state(io);
            self.state.ppi_ctrl.state(io);
            self.state.mux_select.state(io);
            self.state.upd4701.state(io);
            self.state.mcu.state(io);
            self.state.ym2203.state(io);
            self.state.ym2610.state(io);
            self.state.msm.state(io);
            self.state.adpcm_pos.state(io);
            self.state.adpcm_data.state(io);
            self.state.msm_volume.state(io);
            self.state.dsw_a.state(io);
            self.state.dsw_b.state(io);
            self.state.in0.state(io);
            self.state.in1.state(io);
            self.state.in2.state(io);
            io.bytes(&mut self.state.coin_pulse_counter);
            self.state.prev_coin[0].state(io);
            self.state.prev_coin[1].state(io);
            self.main_cycle_rem.state(io);
            self.sub_cycle_rem.state(io);
            self.mcu_cycle_rem.state(io);
            self.ym_sample_rem.state(io);
            self.msm_sample_rem.state(io);
            self.audio_frame_rem.state(io);
            self.mixer.state(io);

            if io.loading() {
                for idx in 0..256 {
                    let raw = u16::from_le_bytes([
                        self.state.palette_ram[idx * 2],
                        self.state.palette_ram[idx * 2 + 1],
                    ]);
                    self.state.palette_rgba[idx] = decode_l_palette(raw);
                }
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }
}

/// Constructs a Taito L-System board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing or invalid.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let driver = TaitoLDriver::new(rom_set, config)?;
    Ok(Box::new(driver))
}

#[cfg(test)]
mod tests {
    use cab_rom::{
        EmptyRomSource, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
        build_stored_zip, load_rom_set,
    };
    use forge_state::StateIo;

    use super::*;
    use crate::taito::classic_mod::taito_l_roms;

    static SYNTH_MAIN_PROGRAM: [u8; 32] = [
        // LD A, 0x20 ; LD (0xFE04), A  -> enable screen
        0x3E, 0x20, 0x32, 0x04, 0xFE,
        // LD A, 0x10 ; LD (0xFF04), A  -> ram_bank[0] = 0x10 (vram 0x10000)
        0x3E, 0x10, 0x32, 0x04, 0xFF,
        // LD A, 0x80 ; LD (0xFF05), A  -> ram_bank[1] = 0x80 (palette 0x80000)
        0x3E, 0x80, 0x32, 0x05, 0xFF,
        // LD A, 0xFF ; LD (0xD000), A ; LD (0xD001), A -> color 0 white
        0x3E, 0xFF, 0x32, 0x00, 0xD0, 0x32, 0x01, 0xD0,
        // LD A, 0x01 ; LD (0x8000), A  -> write main RAM
        0x3E, 0x01, 0x32, 0x00, 0x80, // JR -2 (idle loop)
        0x18, 0xFE, 0x00, 0x00,
    ];

    fn make_synthetic_plotting_set() -> LoadedRomSet {
        let mut main_rom = vec![0u8; 0x10000];
        main_rom[..SYNTH_MAIN_PROGRAM.len()].copy_from_slice(&SYNTH_MAIN_PROGRAM);
        let gfx_rom = vec![0xAAu8; 0x20000];
        let main_crc = cab_rom::crc32(&main_rom);
        let gfx_crc = cab_rom::crc32(&gfx_rom);

        let desc: &'static RomSetDesc = Box::leak(Box::new(RomSetDesc {
            shortname: "plotting",
            parent: None,
            bios: None,
            description: "Synthetic Plotting Test",
            year: "1989",
            manufacturer: "Taito",
            driver_id: DRIVER_ID,
            screen: ScreenSpec {
                width: SCREEN_W,
                height: SCREEN_H,
                refresh_hz: 60.0,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 2,
            uses_pointer: false,
            uses_analog: false,
            regions: Box::leak(Box::new([
                RomRegionDesc {
                    name: "maincpu",
                    total_size: 0x10000,
                    fill_byte: 0x00,
                    entries: Box::leak(Box::new([RomEntry {
                        name: "main.bin",
                        size: 0x10000,
                        crc32: main_crc,
                        offset: 0,
                        flags: RomFlags::NONE,
                    }])),
                },
                RomRegionDesc {
                    name: "maincpu:gfx",
                    total_size: 0x20000,
                    fill_byte: 0x00,
                    entries: Box::leak(Box::new([RomEntry {
                        name: "gfx.bin",
                        size: 0x20000,
                        crc32: gfx_crc,
                        offset: 0,
                        flags: RomFlags::NONE,
                    }])),
                },
            ])),
        }));

        let zip = build_stored_zip(&[("main.bin", &main_rom), ("gfx.bin", &gfx_rom)]);
        load_rom_set(desc, &zip, &EmptyRomSource).expect("synthetic plotting rom set should load")
    }

    #[test]
    fn catalog_contains_expected_taito_l_sets() {
        assert_eq!(taito_l_roms::ROM_SETS.len(), 35);
        for name in ["plotting", "puzznic", "raimais", "fhawk", "champwr", "horshoes", "evilston"] {
            assert!(
                taito_l_roms::ROM_SETS.iter().any(|s| s.shortname == name),
                "missing expected set {name}"
            );
        }
    }

    #[test]
    fn palette_and_horshoes_gfx_decode_are_exact() {
        assert_eq!(decode_l_palette(0x0000), [0, 0, 0, 0xFF]);
        assert_eq!(decode_l_palette(0x7FFF), [255, 255, 255, 0xFF]);
        let mut raw = vec![0u8; 0x80000];
        raw[0x00000] = 0x11;
        raw[0x40000] = 0x22;
        raw[0x10000] = 0x33;
        raw[0x50000] = 0x44;
        let out = reconstruct_horshoes_gfx(&raw);
        assert_eq!((out[0x00000], out[0x00001]), (0x11, 0x22));
        assert_eq!((out[0x40000], out[0x40001]), (0x33, 0x44));
    }

    #[test]
    fn synthetic_step_reset_and_savestate_determinism() {
        let rom_set = make_synthetic_plotting_set();
        let cfg = DriverConfig::default();
        let mut drv = create_driver(&rom_set, &cfg).expect("driver creation");
        let input = FrameInput::default();

        for _ in 0..5 {
            drv.step_frame(&input, true, true);
        }
        assert!(drv.video_frame().rgba.iter().any(|&b| b != 0));
        assert!(!drv.audio_samples().is_empty());

        let mut saver = StateIo::save();
        drv.state(&mut saver);
        assert!(saver.failed().is_none());
        let snap = saver.into_bytes();

        drv.step_frame(&input, true, true);
        let expected_video = drv.video_frame().rgba.to_vec();
        let expected_audio = drv.audio_samples().to_vec();

        drv.reset();
        let mut loader = StateIo::load(snap);
        drv.state(&mut loader);
        assert!(loader.failed().is_none());

        drv.step_frame(&input, true, true);
        assert_eq!(drv.video_frame().rgba, expected_video.as_slice());
        assert_eq!(drv.audio_samples(), expected_audio.as_slice());
    }

    #[test]
    fn syt_nopr_returns_zero_and_ym2610_busy_window_works() {
        let rom_set = make_synthetic_plotting_set();
        let mut drv = TaitoLDriver::new(&rom_set, &DriverConfig::default()).unwrap();

        // Fhawk slave reads $C800 before sending PC060HA commands (checks (val & 0x0F) == 0).
        drv.state.variant = BoardVariant::Fhawk;
        assert_eq!(SlaveBus { st: &mut drv.state }.read(0xC800, 0), 0x00);
        assert_eq!(AudioBus { st: &mut drv.state }.read(0xE000, 0), 0x00);

        // Raimais main reads $8C00 and audio reads $E200; YM2610 reports busy after data write.
        drv.state.variant = BoardVariant::Raimais;
        assert_eq!(MainBus { st: &mut drv.state }.read(0x8C00, 0), 0x00);
        assert_eq!(AudioBus { st: &mut drv.state }.read(0xE200, 0), 0x00);
        drv.state.ym2610_write_at(100, 0, 0x27);
        drv.state.ym2610_write_at(110, 1, 0x00);
        assert_ne!(drv.state.ym2610_read_at(150, 0) & 0x80, 0);
        assert_eq!(drv.state.ym2610_read_at(210, 0) & 0x80, 0);
    }
}
