//! Sega System 1 and System 2 arcade board driver.
//!
//! Hardware architecture:
//! - Main CPU: Zilog Z80A at ~4.0 MHz (`20 MHz / 5`, with M1 wait-state
//!   stretching), optionally replaced by a Sega `315-50xx`/`315-51xx`/`317-000x`
//!   encrypted Z80 or NEC MC-8123 module.
//! - Sound CPU: Zilog Z80A at 4.0 MHz (`8 MHz / 2`; 2.5 MHz on *Star Jacker*
//!   and *Up'n Down*) driving dual Texas Instruments SN76489A PSGs.
//! - Optional MCU: Intel i8751 at 8.0 MHz on System 2 MCU boards (*Choplifter*,
//!   *Shooting Master*) and Data East's *Noboranka* (`nob`).
//! - Video: 256x224 visible raster (512-dot internal sprite/mixer collision grid),
//!   3bpp planar tiles (`tiles` region), fixed foreground and scrolling
//!   background tilemaps (2 pages on System 1; 8 banked pages with 4-page BG
//!   composition and optional rowscroll on System 2), up to 32 hardware sprites
//!   with end-of-list marker `0xFF` and `0x0F` nibble terminator, lookup PROM
//!   priority/collision mixer (`lookup_proms`), 2 KiB palette RAM (`BBGGGRRR`
//!   resistor-weighted on System 1; 3x 256x4 `color_proms` on System 2), and
//!   hardware sprite-sprite / mixer collision RAM.
//!
//! Reference: MAME `src/mame/sega/system1.cpp`, `system1.h`, `system1_v.cpp`,
//! and `src/devices/machine/z80pio.cpp` (BSD-3-Clause).

use std::collections::BTreeMap;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_mcs51::{Bus as Mcs51Bus, Cpu as Mcs51, Model as Mcs51Model};
use forge_sn76489::{Kind as PsgKind, Psg};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

use crate::sega16::crypt315::{decode_sega_z80, mc8123_decode_rom};
use crate::sega16::manifests_s1c2::{find_game_meta, find_rom_layout};
use crate::sega16::rom_layout::unpack_set_roms;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The picture is 512 dots wide, two for each tile pixel, as sprites are placed by the half
/// pixel (MAME system1.cpp: 640 x 260 at 10 MHz, 512 visible).
const SCREEN_W: usize = 512;
const SCREEN_H: usize = 224;
const INTERNAL_W: usize = SCREEN_W;
const SCANLINES_PER_FRAME: u16 = 260;
const MAIN_Z80_CYCLES_PER_LINE: u64 = 256; // 4 MHz / (60.096 Hz * 260)
const AUDIO_FRAMES_PER_VIDEO_FRAME: usize = 735;

/// Main CPU I/O peripheral chip type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IoChipKind {
    /// Intel 8255 PPI mapped at I/O `0x14..=0x17`.
    Ppi,
    /// Zilog Z80 PIO mapped at I/O `0x18..=0x1B`.
    Pio,
}

/// System 1 / System 2 video tilemap architecture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VideoVariant {
    /// System 1: 2 tilemap pages (page 0 = scrolling BG, page 1 = fixed FG).
    Sys1,
    /// System 2: 8 tilemap pages (page 0 = fixed FG, 4 selectable BG pages).
    Sys2,
    /// System 2 with per-8px-row horizontal scroll table (`choplift`, `ufosensi`).
    Sys2RowScroll,
}

/// ROM banking bit extraction mode in `videomode_w`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BankMode {
    None,
    /// Bits 6 and 2 (`init_bank44`, `nob`, `nobb`).
    Bank44,
    /// Bits 3 and 2 (`init_bank0c`, `init_wbml`, `init_bootsys2*`).
    Bank0c,
}

/// Optional i8751 MCU wiring mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum McuKind {
    None,
    /// Sega System 2 bus-mastering i8751 MCU (`choplift`, `shtngmst`).
    Sys2BusMaster,
    /// Data East Noboranka latch-coupled i8751 MCU (`nob`).
    NobLatch,
}

/// Special cabinet / bootleg I/O quirk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SpecialIo {
    None,
    /// `blockgal`: SWA mapped at port `0x0D`, dial inputs on P1/P2.
    BlockGal,
    /// `shtngmst`: lightgun trigger/X/Y ports at `0x10..=0x1F`.
    ShootingMaster,
    /// `nob`: M1 start-address read hook and MCU latch ports `0x18`/`0x1C`.
    Nob,
    /// `nobb`: bootleg protection ports `0x1C`, `0x02`, `0x03`, `0x04`.
    Nobb,
    /// `wmatch`: twin-stick + turn buttons on SYSTEM bits 6..7.
    WaterMatch,
    /// `mrviking`: swapped BTN1/BTN2 bits.
    MrViking,
    /// `ufosensi`: BTN3 on bit 0.
    UfoSensi,
}

/// Hardware configuration derived from MAME machine/init metadata.
#[derive(Clone, Copy, Debug)]
struct Sys1Profile {
    io_chip: IoChipKind,
    video: VideoVariant,
    bank_mode: BankMode,
    mcu_kind: McuKind,
    special_io: SpecialIo,
    nobo_map: bool,
    sound_cpu_cycles_per_line: u64,
    sn0_cycles_per_line: u64,
    sn1_cycles_per_line: u64,
    default_sw_b: u8,
    sw_ab_swapped: bool,
    /// MAME's SWA and SWB with nothing set (its DIP switch defaults), from `sys1_dips.tsv`.
    mame_dips: Option<(u8, u8)>,
    /// The visible dots: from `vis_x0`, `vis_w` of them (480 from dot 16 on the boards whose
    /// monitor shows less, MAME system1.cpp `sys1ppis`, `sys1pios`).
    vis_x0: usize,
    vis_w: usize,
}

fn build_indirect_palette(color_proms: Option<&[u8]>) -> [[u8; 4]; 256] {
    let mut lut = [[0u8; 4]; 256];
    if let Some(prom) = color_proms
        && prom.len() >= 768
    {
        for pal in 0..256usize {
            let decode = |v: u8| -> u8 {
                let b0 = u16::from(v & 1);
                let b1 = u16::from((v >> 1) & 1);
                let b2 = u16::from((v >> 2) & 1);
                let b3 = u16::from((v >> 3) & 1);
                (0x0E * b0 + 0x1F * b1 + 0x43 * b2 + 0x8F * b3).min(255) as u8
            };
            lut[pal] = [decode(prom[pal]), decode(prom[pal + 256]), decode(prom[pal + 512]), 255];
        }
        return lut;
    }

    // System 1 resistor-weighted BBGGGRRR palette (995 / 495 / 250 ohms).
    let w_rg = [1.0 / 995.0_f64, 1.0 / 495.0_f64, 1.0 / 250.0_f64];
    let sum_rg = w_rg[0] + w_rg[1] + w_rg[2];
    let w_b = [1.0 / 495.0_f64, 1.0 / 250.0_f64];
    let sum_b = w_b[0] + w_b[1];

    for (i, entry) in lut.iter_mut().enumerate() {
        let r_sum = w_rg[0] * f64::from((i & 1) as u8)
            + w_rg[1] * f64::from(((i >> 1) & 1) as u8)
            + w_rg[2] * f64::from(((i >> 2) & 1) as u8);
        let g_sum = w_rg[0] * f64::from(((i >> 3) & 1) as u8)
            + w_rg[1] * f64::from(((i >> 4) & 1) as u8)
            + w_rg[2] * f64::from(((i >> 5) & 1) as u8);
        let b_sum =
            w_b[0] * f64::from(((i >> 6) & 1) as u8) + w_b[1] * f64::from(((i >> 7) & 1) as u8);
        let r = ((r_sum / sum_rg) * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
        let g = ((g_sum / sum_rg) * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
        let b = ((b_sum / sum_b) * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
        *entry = [r, g, b, 255];
    }
    lut
}

/// Pre-decodes 3bpp planar `tiles` ROM into chunky 8x8 tiles (1 byte per pixel, `0..=7`).
fn decode_tiles_3bpp(tiles_rom: &[u8]) -> Vec<u8> {
    let plane_size = tiles_rom.len() / 3;
    let num_tiles = plane_size / 8;
    let mut out = vec![0u8; num_tiles * 64];
    for tile in 0..num_tiles {
        let base = tile * 8;
        for row in 0..8usize {
            let p0 = tiles_rom[base + row];
            let p1 = tiles_rom[plane_size + base + row];
            let p2 = tiles_rom[plane_size * 2 + base + row];
            let dst = tile * 64 + row * 8;
            for px in 0..8usize {
                let shift = 7 - px;
                let pix =
                    (((p0 >> shift) & 1) << 2) | (((p1 >> shift) & 1) << 1) | ((p2 >> shift) & 1);
                out[dst + px] = pix;
            }
        }
    }
    out
}

/// Shared board state accessed by Main Z80, Sound Z80, and optional i8751 MCU.
struct Sys1State {
    profile: Sys1Profile,
    /// Fixed + banked main CPU opcode bytes (M1 fetches).
    main_opcodes: Vec<u8>,
    /// Fixed + banked main CPU data bytes.
    main_data: Vec<u8>,
    /// Original raw `maincpu` ROM (for MCU mode 1 reads at `+0x10000`).
    main_raw: Vec<u8>,
    /// Whether banked `0x8000..=0xBFFF` fetches use `main_opcodes` at `bank_base_op`.
    banked_opcodes: bool,
    /// Byte base of banked data (`0x10000` when >64 KiB, else `0x8000`).
    bank_data_base: usize,
    /// Byte base of banked opcodes (`0x30000` for `bootsys2`, `0x10000` for MC-8123, else `0x8000`).
    bank_op_base: usize,
    /// Byte base of fixed `0x0000..=0x7FFF` opcodes (`0x20000` for `bootsys2`, else `0`).
    fixed_op_base: usize,
    num_rom_banks: usize,

    sound_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    tiles_chunky: Vec<u8>,
    num_tiles: usize,
    sprites_rom: Vec<u8>,
    lookup_prom: [u8; 256],
    indirect_palette: [[u8; 4]; 256],

    /// 4 KiB main work RAM (`0xC000..=0xCFFF`, or `0xF000..=0xFFFF` on `nobo_map`).
    ram: Vec<u8>,
    /// 2 KiB sprite attribute RAM (`0xD000..=0xD7FF`).
    spriteram: Vec<u8>,
    /// 2 KiB palette RAM (`0xD800..=0xDFFF`).
    paletteram: Vec<u8>,
    /// Tilemap video RAM (`2 * 2 KiB` on System 1, `8 * 2 KiB` on System 2).
    videoram: Vec<u8>,
    tilemap_pages: usize,
    /// 2 KiB sound Z80 work RAM (`0x8000..=0x87FF`).
    sound_ram: Vec<u8>,

    /// Hardware collision arrays and summaries.
    mix_collide: [u8; 64],
    mix_collide_summary: u8,
    sprite_collide: [u8; 1024],
    sprite_collide_summary: u8,

    /// Control / banking registers.
    video_mode: u8,
    videoram_bank: u8,
    rom_bank: u8,
    sound_muted: bool,

    /// Main <-> Sound communication latches & IRQ/NMI flags.
    sound_latch: u8,
    sound_nmi_line_low: bool,
    sound_nmi_pending: bool,
    sound_irq_pending: bool,
    main_irq_pending: bool,
    /// The main Z80's clock divider phase: each M1 cycle adds 2/5 of a cycle (`refresh`).
    m1_phase: u8,
    /// Wait states of the video RAM access just made, for the main Z80 to take.
    vram_waits: u32,

    /// PPI (8255) & PIO (Z80 PIO) register state.
    ppi_out: [u8; 3],
    ppi_ctrl: u8,
    ppi_pc6_ack: bool,
    pio_out: [u8; 2],
    pio_mode: [u8; 2],
    pio_ardy: bool,

    /// MCU state (`choplift`, `shtngmst`, `nob`).
    mcu_control: u8,
    z80_busreq: bool,
    mcu_z80_int: bool,
    mcu_vblank_int0: bool,
    mcu_t0_pulses: u8,
    nob_maincpu_latch: u8,
    nob_mcu_latch: u8,
    nob_mcu_status: u8,
    nob_mcu_int0: bool,
    nobb_inport23_step: u8,
    /// Last Main Z80 PC (used for `nob` reset-vector read hook).
    main_pc_shadow: u16,

    /// Shooting Master lightgun state.
    gun_output: u8,
    gun_trigger: bool,

    /// Block Gal dial counters.
    dial_p1: u8,
    dial_p2: u8,

    /// Dual SN76489A sound chips and scanline cycle anchors.
    sn0: Psg,
    sn1: Psg,
    sound_line_z80_start: u64,
    sound_line_sn0_start: u64,
    sound_line_sn1_start: u64,

    /// Configuration & inputs.
    config: DriverConfig,
    input: FrameInput,
    sw_a: u8,
    sw_b: u8,

    /// Scratch 512-dot sprite line buffer (avoids heap allocations per line).
    sprite_line_buf: [u16; INTERNAL_W],
}

impl Sys1State {
    fn compute_dips(&mut self) {
        if self.config.dip_a == 0
            && self.config.dip_b == 0
            && let Some((sw_a, sw_b)) = self.profile.mame_dips
        {
            self.sw_a = sw_a;
            self.sw_b = sw_b;
            if self.config.free_play {
                // Coinage is SWA on System 1 and SWB on System 2.
                if self.profile.sw_ab_swapped {
                    self.sw_b = 0x00;
                } else {
                    self.sw_a = 0x00;
                }
            }
            return;
        }
        let mut coinage = if self.config.dip_a != 0 { !self.config.dip_a } else { 0xFF };
        if self.config.free_play {
            coinage = 0x00;
        }
        let opts =
            if self.config.dip_b != 0 { !self.config.dip_b } else { self.profile.default_sw_b };
        if self.profile.sw_ab_swapped {
            // System 2 games (choplift, wbml, etc.) swap SWA (options) and SWB (coinage).
            self.sw_a = opts;
            self.sw_b = coinage;
        } else {
            self.sw_a = coinage;
            self.sw_b = opts;
        }
    }

    fn read_player_input(&self, player: usize) -> u8 {
        if self.profile.special_io == SpecialIo::BlockGal {
            return if player == 0 { self.dial_p1 } else { self.dial_p2 };
        }
        let pad = self.input.pads[player];
        if self.profile.special_io == SpecialIo::WaterMatch {
            let mut v = 0xFFu8;
            if pad.has(ArcadePad::DOWN) {
                v &= !0x10;
            }
            if pad.has(ArcadePad::UP) {
                v &= !0x20;
            }
            if pad.has(ArcadePad::RIGHT) {
                v &= !0x40;
            }
            if pad.has(ArcadePad::LEFT) {
                v &= !0x80;
            }
            if pad.has(ArcadePad::BTN2) {
                v &= !0x01;
            }
            if pad.has(ArcadePad::BTN3) {
                v &= !0x02;
            }
            return v;
        }

        let mut v = 0xFFu8;
        if self.profile.special_io == SpecialIo::UfoSensi && pad.has(ArcadePad::BTN3) {
            v &= !0x01;
        }
        if self.profile.special_io == SpecialIo::MrViking {
            if pad.has(ArcadePad::BTN1) {
                v &= !0x02;
            }
            if pad.has(ArcadePad::BTN2) {
                v &= !0x04;
            }
        } else {
            if pad.has(ArcadePad::BTN2) {
                v &= !0x02;
            }
            if pad.has(ArcadePad::BTN1) {
                v &= !0x04;
            }
        }
        if pad.has(ArcadePad::DOWN) {
            v &= !0x10;
        }
        if pad.has(ArcadePad::UP) {
            v &= !0x20;
        }
        if pad.has(ArcadePad::RIGHT) {
            v &= !0x40;
        }
        if pad.has(ArcadePad::LEFT) {
            v &= !0x80;
        }
        v
    }

    fn read_system_input(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::TEST) || self.input.service_active {
            v &= !0x04;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x08;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x10;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x20;
        }
        if matches!(self.profile.special_io, SpecialIo::BlockGal | SpecialIo::WaterMatch) {
            if p1.has(ArcadePad::BTN1) || self.input.pointer.left {
                v &= !0x40;
            }
            if p2.has(ArcadePad::BTN1) {
                v &= !0x80;
            }
        }
        v
    }

    fn write_videomode(&mut self, data: u8) {
        self.video_mode = data;
        match self.profile.bank_mode {
            BankMode::None => {}
            BankMode::Bank44 => {
                let bank = ((data & 0x40) >> 5) | ((data & 0x04) >> 2);
                if self.num_rom_banks > 0 {
                    self.rom_bank = bank % (self.num_rom_banks as u8);
                }
            }
            BankMode::Bank0c => {
                let bank = (data & 0x0C) >> 2;
                if self.num_rom_banks > 0 {
                    self.rom_bank = bank % (self.num_rom_banks as u8);
                }
            }
        }
    }

    fn write_sound_control(&mut self, mut data: u8) {
        if self.profile.video != VideoVariant::Sys1 {
            data ^= 0x01;
        }
        self.sound_muted = (data & 0x01) != 0;
        let new_nmi_low = (data & 0x80) == 0;
        if new_nmi_low && !self.sound_nmi_line_low {
            self.sound_nmi_pending = true;
        }
        self.sound_nmi_line_low = new_nmi_low;
        self.videoram_bank = data;
    }

    /// Whether the 8255's port A is a strobed output (group A mode 1 with port A out, or mode
    /// 2), as on the first PPI boards (MAME system1.cpp `sound_data_r` strobes PC6).
    fn ppi_port_a_strobed(&self) -> bool {
        let mode = (self.ppi_ctrl >> 5) & 3;
        mode >= 2 || (mode == 1 && (self.ppi_ctrl & 0x10) == 0)
    }

    fn write_sound_port(&mut self, data: u8) {
        self.sound_latch = data;
        self.ppi_pc6_ack = false;
    }

    fn read_sound_data(&mut self) -> u8 {
        match self.profile.io_chip {
            IoChipKind::Ppi => {
                self.ppi_pc6_ack = true;
                if self.ppi_port_a_strobed() {
                    // The sound board's read strobes /ACK (PC6), which sets /OBF high again.
                    self.ppi_out[2] |= 0x80;
                    self.write_sound_control(self.ppi_out[2]);
                }
                self.sound_latch
            }
            IoChipKind::Pio => {
                self.pio_ardy = false;
                self.pio_out[0]
            }
        }
    }

    fn read_ppi(&self, off: u8) -> u8 {
        match off & 3 {
            0 => self.ppi_out[0],
            1 => self.ppi_out[1],
            2 => {
                let mut v = self.ppi_out[2] & !0x40;
                if self.ppi_pc6_ack {
                    v |= 0x40;
                }
                v
            }
            _ => self.ppi_ctrl,
        }
    }

    fn write_ppi(&mut self, off: u8, val: u8) {
        match off & 3 {
            0 => {
                self.ppi_out[0] = val;
                self.write_sound_port(val);
                if self.ppi_port_a_strobed() {
                    // Writing port A in mode 1 or 2 takes /OBF (PC7) low: the sound Z80's NMI.
                    self.ppi_out[2] &= !0x80;
                    self.write_sound_control(self.ppi_out[2]);
                }
            }
            1 => {
                self.ppi_out[1] = val;
                self.write_videomode(val);
            }
            2 => {
                if self.ppi_port_a_strobed() {
                    // In i8255 Mode 1/2 Group A output, PC7 (/OBF) is hardware-owned and
                    // cannot be overwritten by a Port C write (e.g. System 2 VRAM bank switch).
                    self.ppi_out[2] = (self.ppi_out[2] & 0x80) | (val & 0x7F);
                } else {
                    self.ppi_out[2] = val;
                }
                let pc = self.ppi_out[2];
                self.write_sound_control(pc);
            }
            _ => {
                if (val & 0x80) == 0 {
                    // i8255 BSR single-bit set/reset on Port C
                    let bit = (val >> 1) & 7;
                    if !(bit == 7 && self.ppi_port_a_strobed()) {
                        if (val & 1) != 0 {
                            self.ppi_out[2] |= 1 << bit;
                        } else {
                            self.ppi_out[2] &= !(1 << bit);
                        }
                    }
                    let pc = self.ppi_out[2];
                    self.write_sound_control(pc);
                } else {
                    self.ppi_ctrl = val;
                    if self.ppi_port_a_strobed() {
                        self.ppi_out[2] |= 0x80;
                        self.sound_nmi_line_low = false;
                    }
                }
            }
        }
    }

    fn read_pio(&self, off: u8) -> u8 {
        match off & 3 {
            0 => self.pio_out[0],
            1 => self.pio_out[1],
            _ => 0xFF,
        }
    }

    fn write_pio(&mut self, off: u8, val: u8) {
        let port = usize::from(off & 1);
        if (off & 2) == 0 {
            // Data register
            self.pio_out[port] = val;
            if port == 0 {
                self.write_sound_port(val);
                // Both Mode 0 (Output) and Mode 2 (Bidirectional, used by wboy/flicky)
                // assert ARDY on Port A data write, triggering the sound Z80 NMI.
                if self.pio_mode[0] == 0 || self.pio_mode[0] == 2 {
                    self.pio_ardy = true;
                    self.sound_nmi_pending = true;
                }
            } else {
                self.write_videomode(val);
            }
        } else {
            // Control register
            if (val & 0x0F) == 0x0F {
                let mode = (val >> 6) & 3;
                self.pio_mode[port] = mode;
            }
        }
    }

    #[inline]
    fn vram_offset(&self, offset: u16) -> usize {
        let bank_pairs = (self.tilemap_pages / 2).max(1);
        let bank = usize::from(self.videoram_bank >> 1) % bank_pairs;
        (bank * 0x1000) | usize::from(offset & 0x0FFF)
    }

    /// A main Z80 access to video RAM stops its clock until the next FIXST, every 3.2 CPU
    /// cycles (four 5 MHz pixel clocks), half a period from cycle 0 (MAME system1_v.cpp, from a
    /// dump of the 315-5137 PAL). `at` is the cycle's second T-state.
    fn vram_wait(&mut self, addr: u16, at: u64) {
        if (0xE000..=0xEFFF).contains(&addr) {
            let tenths = (at - 1) * 10;
            let until_fixst = 32 - ((tenths + 16) % 32);
            self.vram_waits = ((until_fixst + 5) / 10) as u32;
        }
    }

    fn main_read_mem(&mut self, addr: u16, is_fetch: bool) -> u8 {
        if is_fetch {
            self.main_pc_shadow = addr;
        }
        if self.profile.special_io == SpecialIo::Nob && addr == 0x0001 && self.main_pc_shadow <= 3 {
            return 0x80;
        }
        match addr {
            0x0000..=0x7FFF => {
                if is_fetch {
                    let off = self.fixed_op_base + usize::from(addr);
                    self.main_opcodes.get(off).copied().unwrap_or(0xFF)
                } else {
                    self.main_data.get(usize::from(addr)).copied().unwrap_or(0xFF)
                }
            }
            0x8000..=0xBFFF => {
                let off_in_bank = usize::from(addr & 0x3FFF);
                let bank_off = usize::from(self.rom_bank) * 0x4000;
                if is_fetch && self.banked_opcodes {
                    let off = self.bank_op_base + bank_off + off_in_bank;
                    self.main_opcodes.get(off).copied().unwrap_or(0xFF)
                } else {
                    let off = self.bank_data_base + bank_off + off_in_bank;
                    self.main_data.get(off).copied().unwrap_or(0xFF)
                }
            }
            0xC000..=0xCFFF => {
                if self.profile.nobo_map {
                    self.read_collision(addr & 0x0FFF)
                } else {
                    self.ram[usize::from(addr & 0x0FFF)]
                }
            }
            0xD000..=0xD7FF => self.spriteram[usize::from(addr & 0x07FF)],
            0xD800..=0xDFFF => self.paletteram[usize::from(addr & 0x07FF)],
            0xE000..=0xEFFF => {
                let off = self.vram_offset(addr);
                self.videoram[off]
            }
            0xF000..=0xFFFF => {
                if self.profile.nobo_map {
                    self.ram[usize::from(addr & 0x0FFF)]
                } else {
                    self.read_collision(addr & 0x0FFF)
                }
            }
        }
    }

    fn main_write_mem(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0xBFFF => {}
            0xC000..=0xCFFF => {
                if self.profile.nobo_map {
                    self.write_collision(addr & 0x0FFF, val);
                } else {
                    self.ram[usize::from(addr & 0x0FFF)] = val;
                }
            }
            0xD000..=0xD7FF => self.spriteram[usize::from(addr & 0x07FF)] = val,
            0xD800..=0xDFFF => self.paletteram[usize::from(addr & 0x07FF)] = val,
            0xE000..=0xEFFF => {
                let off = self.vram_offset(addr);
                self.videoram[off] = val;
            }
            0xF000..=0xFFFF => {
                if self.profile.nobo_map {
                    self.ram[usize::from(addr & 0x0FFF)] = val;
                } else {
                    self.write_collision(addr & 0x0FFF, val);
                }
            }
        }
    }

    fn read_collision(&self, off: u16) -> u8 {
        match off {
            0x0000..=0x03FF => {
                self.mix_collide[usize::from(off & 0x3F)] | 0x7E | (self.mix_collide_summary << 7)
            }
            0x0800..=0x0BFF => {
                self.sprite_collide[usize::from(off & 0x3FF)]
                    | 0x7E
                    | (self.sprite_collide_summary << 7)
            }
            _ => 0xFF,
        }
    }

    fn write_collision(&mut self, off: u16, _val: u8) {
        match off {
            0x0000..=0x03FF => self.mix_collide[usize::from(off & 0x3F)] = 0,
            0x0400..=0x07FF => self.mix_collide_summary = 0,
            0x0800..=0x0BFF => self.sprite_collide[usize::from(off & 0x3FF)] = 0,
            0x0C00..=0x0FFF => self.sprite_collide_summary = 0,
            _ => {}
        }
    }

    fn main_read_io(&mut self, port: u16) -> u8 {
        let p = (port & 0x1F) as u8;
        match self.profile.special_io {
            SpecialIo::Nob => {
                if p == 0x18 {
                    return self.nob_maincpu_latch;
                }
                if p == 0x1C {
                    return self.nob_mcu_status;
                }
            }
            SpecialIo::Nobb => {
                if p == 0x1C {
                    return 0x80;
                }
                if p == 0x02 {
                    return 0x00;
                }
                if p == 0x03 {
                    return self.nobb_inport23_step;
                }
            }
            SpecialIo::ShootingMaster => match p {
                0x10 | 0x11 => return self.gun_output,
                0x12 | 0x13 => return if self.gun_trigger { !0x40 } else { 0xFF },
                0x18..=0x1B => return self.sw_b,
                // The gun from the shared aim: X over 0x00..=0xFE, Y from 0xF0 at the top to 0x10 at
                // the bottom (`PORT_MINMAX`, `PORT_REVERSE` in MAME `system1.cpp`), moved 17 left and
                // 12 up: the game's bullet marks then land under the sight (measured in play).
                0x1C | 0x1E => {
                    return self.input.guns[0].scale_x(-17, 0xFE - 17).clamp(0, 0xFE) as u8;
                }
                0x1D | 0x1F => {
                    return self.input.guns[0].scale_y(0xF0 + 12, 0x10 + 12).clamp(0, 0xFF) as u8;
                }
                _ => {}
            },
            SpecialIo::BlockGal => match p {
                0x0C | 0x0E => return 0xFF,
                0x0D | 0x0F => return self.sw_a,
                _ => {}
            },
            _ => {}
        }

        match p {
            0x00..=0x03 => self.read_player_input(0),
            0x04..=0x07 => self.read_player_input(1),
            0x08..=0x0B => self.read_system_input(),
            0x0C | 0x0E => self.sw_a,
            0x0D | 0x0F | 0x10..=0x13 => self.sw_b,
            0x14..=0x17 if self.profile.io_chip == IoChipKind::Ppi => self.read_ppi(p - 0x14),
            0x18..=0x1B if self.profile.io_chip == IoChipKind::Pio => self.read_pio(p - 0x18),
            _ => 0xFF,
        }
    }

    fn main_write_io(&mut self, port: u16, val: u8) {
        let p = (port & 0x1F) as u8;
        match self.profile.special_io {
            SpecialIo::Nob if p == 0x18 => {
                self.nob_maincpu_latch = val;
                self.nob_mcu_int0 = true;
                return;
            }
            SpecialIo::Nobb if p == 0x04 => {
                self.nobb_inport23_step = val;
                return;
            }
            SpecialIo::ShootingMaster if matches!(p, 0x10 | 0x11) => {
                if (val & 0x01) == 0 {
                    self.gun_trigger = false;
                }
                self.gun_output = val;
                return;
            }
            _ => {}
        }
        match p {
            0x14..=0x17 if self.profile.io_chip == IoChipKind::Ppi => self.write_ppi(p - 0x14, val),
            0x18..=0x1B if self.profile.io_chip == IoChipKind::Pio => self.write_pio(p - 0x18, val),
            _ => {}
        }
    }

    fn update_frame_inputs(&mut self) {
        if self.profile.special_io == SpecialIo::BlockGal {
            let mut d1 = self.input.pointer.dx.round() as i32;
            if d1 == 0 {
                if self.input.pads[0].has(ArcadePad::LEFT) {
                    d1 = 4;
                } else if self.input.pads[0].has(ArcadePad::RIGHT) {
                    d1 = -4;
                }
            }
            self.dial_p1 = self.dial_p1.wrapping_add(d1 as u8);
            let mut d2 = 0i32;
            if self.input.pads[1].has(ArcadePad::LEFT) {
                d2 = 4;
            } else if self.input.pads[1].has(ArcadePad::RIGHT) {
                d2 = -4;
            }
            self.dial_p2 = self.dial_p2.wrapping_add(d2 as u8);
        } else if self.profile.special_io == SpecialIo::ShootingMaster
            && (self.gun_output & 0x01) != 0
            && self.input.guns[0].fire
        {
            self.gun_trigger = true;
        }
    }

    /// Samples one 11-bit tilemap pixel `(color << 3) | pix` from page `page` at `(tx_px, ty_px)`.
    #[inline]
    fn sample_tilemap_page(&self, page: usize, px: usize, py: usize) -> u16 {
        let p = page % self.tilemap_pages;
        let tx = (px >> 3) & 31;
        let ty = (py >> 3) & 31;
        let voff = p * 0x800 + (ty * 32 + tx) * 2;
        let tiledata = u16::from_le_bytes([self.videoram[voff], self.videoram[voff + 1]]);
        let code = usize::from(((tiledata >> 4) & 0x800) | (tiledata & 0x7FF));
        let color = (tiledata >> 5) & 0xFF;
        let pix = if self.num_tiles > 0 {
            let t = code % self.num_tiles;
            u16::from(self.tiles_chunky[t * 64 + (py & 7) * 8 + (px & 7)])
        } else {
            0
        };
        (color << 3) | pix
    }

    /// Draws all active sprites intersecting scanline `y` (`0..224`) into `self.sprite_line_buf`
    /// and updates `self.sprite_collide` / `self.sprite_collide_summary`.
    fn draw_sprites_line(&mut self, y: usize, xoffset: i32) {
        self.sprite_line_buf.fill(0);
        let gfxbanks = (self.sprites_rom.len() / 0x8000).max(1);
        let flip = (self.video_mode & 0x80) != 0;
        let yi = y as i32;

        for spritenum in 0..32usize {
            let sbase = spritenum * 0x10;
            let s0 = self.spriteram[sbase];
            if s0 == 0xFF {
                break;
            }
            let mut top = i32::from(s0) + 1;
            let mut bottom = i32::from(self.spriteram[sbase + 1]) + 1;
            let mut srcaddr =
                u16::from_le_bytes([self.spriteram[sbase + 6], self.spriteram[sbase + 7]]);
            let stride = u16::from_le_bytes([self.spriteram[sbase + 4], self.spriteram[sbase + 5]]);
            let s3 = self.spriteram[sbase + 3];
            let bank = usize::from(((s3 & 0x80) >> 7) | ((s3 & 0x40) >> 5) | ((s3 & 0x20) >> 3))
                % gfxbanks;
            let xstart =
                i32::from(u16::from_le_bytes([self.spriteram[sbase + 2], s3]) & 0x1FF) + xoffset;
            let palbase = (spritenum as u16) * 0x10;

            if flip {
                let tmp = top;
                top = 256 - bottom;
                bottom = 256 - tmp;
            }

            if yi < top || yi >= bottom {
                continue;
            }
            // Advance srcaddr to row `yi` (hardware adds `stride` at the start of every row).
            let rows_elapsed = (yi - top + 1) as u16;
            srcaddr = srcaddr.wrapping_add(stride.wrapping_mul(rows_elapsed));

            let bank_base = bank * 0x8000;
            let reverse = (srcaddr & 0x8000) != 0;
            let addr_delta: i32 = if reverse { -1 } else { 1 };
            let mut x = xstart;
            let mut curaddr = i32::from(srcaddr);

            // Guard against malformed sprite data lacking 0x0F terminator.
            for _ in 0..256 {
                let data = self.sprites_rom[bank_base + ((curaddr as usize) & 0x7FFF)];
                let (c1, c2) =
                    if !reverse { (data >> 4, data & 0x0F) } else { (data & 0x0F, data >> 4) };
                if c1 == 0x0F {
                    break;
                }
                if c1 != 0 {
                    for i in 0..2i32 {
                        let effx = if flip { 0x1FE - (x + i) } else { x + i };
                        if (0..INTERNAL_W as i32).contains(&effx) {
                            let ux = effx as usize;
                            let prev = self.sprite_line_buf[ux];
                            if (prev & 0x0F) != 0 {
                                let cidx = usize::from((prev >> 4) & 0x1F) + 32 * spritenum;
                                self.sprite_collide[cidx] = 1;
                                self.sprite_collide_summary = 1;
                            }
                            self.sprite_line_buf[ux] = u16::from(c1) | palbase;
                        }
                    }
                }
                if c2 == 0x0F {
                    break;
                }
                if c2 != 0 {
                    for i in 0..2i32 {
                        let effx = if flip { 0x1FE - (x + 2 + i) } else { x + 2 + i };
                        if (0..INTERNAL_W as i32).contains(&effx) {
                            let ux = effx as usize;
                            let prev = self.sprite_line_buf[ux];
                            if (prev & 0x0F) != 0 {
                                let cidx = usize::from((prev >> 4) & 0x1F) + 32 * spritenum;
                                self.sprite_collide[cidx] = 1;
                                self.sprite_collide_summary = 1;
                            }
                            self.sprite_line_buf[ux] = u16::from(c2) | palbase;
                        }
                    }
                }
                x += 4;
                curaddr += addr_delta;
            }
        }
    }

    /// Renders scanline `y` (`0..224`) and updates hardware collision flags.
    fn render_scanline(&mut self, y: usize, out_row: Option<&mut [u8]>) {
        if (self.video_mode & 0x10) != 0 {
            if let Some(row) = out_row {
                let c0 = self.indirect_palette[usize::from(self.paletteram[0])];
                for px in row.as_chunks_mut::<4>().0 {
                    px.copy_from_slice(&c0);
                }
            }
            return;
        }

        let flip = (self.video_mode & 0x80) != 0;
        let (fg_page, bg_pages, bgxscroll, bgyscroll, sprxoffset) = match self.profile.video {
            VideoVariant::Sys1 => {
                let raw_x = i32::from(
                    u16::from_le_bytes([self.videoram[0xFFC], self.videoram[0xFFD]])
                        .wrapping_add(28) as i16,
                );
                let raw_y = i32::from(self.videoram[0xFBD]);
                let (xs, ys) = if flip {
                    (640 - (raw_x & 0x1FF), 764 - (raw_y & 0x1FF))
                } else {
                    (raw_x, raw_y)
                };
                (1usize, [0usize, 0, 0, 0], xs, ys, 0i32)
            }
            VideoVariant::Sys2 => {
                let pages = [
                    usize::from(self.videoram[0x740] & 7),
                    usize::from(self.videoram[0x742] & 7),
                    usize::from(self.videoram[0x744] & 7),
                    usize::from(self.videoram[0x746] & 7),
                ];
                let (xs, ys, sxo) = if !flip {
                    let x = i32::from(
                        u16::from_le_bytes([self.videoram[0x7C0], self.videoram[0x7C1]]) & 0x1FF,
                    ) - 512
                        + 10;
                    (x, i32::from(self.videoram[0x7BA]), 14)
                } else {
                    let x = 512 + 512 + 10
                        - (i32::from(
                            u16::from_le_bytes([self.videoram[0x7F6], self.videoram[0x7F7]])
                                & 0x1FF,
                        ) - 512
                            + 10);
                    (x, 1024 - i32::from(self.videoram[0x784]), -14)
                };
                (0usize, pages, xs, ys, sxo)
            }
            VideoVariant::Sys2RowScroll => {
                let pages = [
                    usize::from(self.videoram[0x740] & 7),
                    usize::from(self.videoram[0x742] & 7),
                    usize::from(self.videoram[0x744] & 7),
                    usize::from(self.videoram[0x746] & 7),
                ];
                let row_idx = (y >> 3) & 0x1F;
                let (xs, ys, sxo) = if !flip {
                    let off = 0x7C0 + row_idx * 2;
                    let x = i32::from(
                        u16::from_le_bytes([self.videoram[off], self.videoram[off + 1]]) & 0x1FF,
                    ) - 512
                        + 10;
                    (x, i32::from(self.videoram[0x7BA]), 14)
                } else {
                    let off = 0x7FE - row_idx * 2;
                    let x = 512 + 512 + 10
                        - (i32::from(
                            u16::from_le_bytes([self.videoram[off], self.videoram[off + 1]])
                                & 0x1FF,
                        ) - 512
                            + 10);
                    (x, 1024 - i32::from(self.videoram[0x784]), -14)
                };
                (0usize, pages, xs, ys, sxo)
            }
        };

        self.draw_sprites_line(y, sprxoffset);

        let bgy = (y as i32 + bgyscroll) & 0x1FF;
        let bg_row_quad = ((bgy >> 8) as usize) * 2;
        let bg_py = (bgy & 0xFF) as usize;
        let fg_py = y & 0xFF;

        let mut row_rgba = out_row;

        for x in 0..INTERNAL_W {
            let fg_x = (x >> 1) & 0xFF;
            // Division truncates toward zero, as MAME system1_v.cpp computes it.
            let bgx = ((x as i32 - bgxscroll) / 2) & 0x1FF;
            let bg_page = bg_pages[bg_row_quad + ((bgx >> 8) as usize)];
            let fgpix = self.sample_tilemap_page(fg_page, fg_x, fg_py);
            let bgpix = self.sample_tilemap_page(bg_page, (bgx & 0xFF) as usize, bg_py);
            let sprpix = self.sprite_line_buf[x];

            let lookup_idx = usize::from((sprpix & 0x0F) == 0)
                | (usize::from((fgpix & 7) == 0) << 1)
                | (usize::from((fgpix >> 9) & 3) << 2)
                | (usize::from((bgpix & 7) == 0) << 4)
                | (usize::from((bgpix >> 9) & 3) << 5);
            let lookup_val = self.lookup_prom[lookup_idx];

            if (lookup_val & 4) == 0 {
                let midx = (usize::from(lookup_val & 8) << 2) | usize::from((sprpix >> 4) & 0x1F);
                self.mix_collide[midx] = 1;
                self.mix_collide_summary = 1;
            }

            if let Some(row) = row_rgba.as_deref_mut()
                && x >= self.profile.vis_x0
                && x < self.profile.vis_x0 + self.profile.vis_w
            {
                let pal_idx = match lookup_val & 3 {
                    0 => usize::from(sprpix & 0x1FF),
                    1 => 0x200 | usize::from(fgpix & 0x1FF),
                    _ => 0x400 | usize::from(bgpix & 0x1FF),
                };
                let color = self.indirect_palette[usize::from(self.paletteram[pal_idx])];
                let o = (x - self.profile.vis_x0) * 4;
                row[o..o + 4].copy_from_slice(&color);
            }
        }
    }
}

/// Main Z80 bus wrapper.
struct MainZ80Bus<'a>(&'a mut Sys1State);

impl Z80Bus for MainZ80Bus<'_> {
    /// The 20 MHz clock is divided by 6 instead of 5 while /M1 is low: two 20 MHz clocks more
    /// for each M1 cycle, a whole CPU cycle on two fetches of five (MAME system1.cpp).
    fn refresh(&mut self, _at: u64) -> u32 {
        self.0.m1_phase = (self.0.m1_phase + 2) % 5;
        u32::from(self.0.m1_phase <= 1)
    }

    fn memory_waits(&mut self) -> u32 {
        std::mem::take(&mut self.0.vram_waits)
    }

    fn has_waits(&self) -> bool {
        true
    }

    fn fetch(&mut self, address: u16, _at: u64) -> u8 {
        self.0.main_read_mem(address, true)
    }

    fn read(&mut self, address: u16, at: u64) -> u8 {
        self.0.vram_wait(address, at);
        self.0.main_read_mem(address, false)
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        self.0.vram_wait(address, at);
        self.0.main_write_mem(address, value);
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        self.0.main_read_io(port)
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        self.0.main_write_io(port, value);
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        if self.0.profile.mcu_kind == McuKind::Sys2BusMaster {
            self.0.mcu_z80_int
        } else {
            self.0.main_irq_pending
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.int(at) { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        if self.0.profile.mcu_kind == McuKind::Sys2BusMaster {
            self.0.mcu_t0_pulses = self.0.mcu_t0_pulses.saturating_add(1);
        } else {
            self.0.main_irq_pending = false;
        }
        0xFF
    }
}

/// Sound Z80 bus wrapper.
struct SoundZ80Bus<'a>(&'a mut Sys1State);

impl SoundZ80Bus<'_> {
    #[inline]
    fn sn0_cycle_at(&self, z80_at: u64) -> u64 {
        let delta = z80_at.saturating_sub(self.0.sound_line_z80_start);
        let scaled = (delta * self.0.profile.sn0_cycles_per_line)
            / self.0.profile.sound_cpu_cycles_per_line.max(1);
        self.0.sound_line_sn0_start + scaled
    }

    #[inline]
    fn sn1_cycle_at(&self, z80_at: u64) -> u64 {
        let delta = z80_at.saturating_sub(self.0.sound_line_z80_start);
        let scaled = (delta * self.0.profile.sn1_cycles_per_line)
            / self.0.profile.sound_cpu_cycles_per_line.max(1);
        self.0.sound_line_sn1_start + scaled
    }
}

impl Z80Bus for SoundZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.0.sound_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x9FFF => self.0.sound_ram[usize::from(address & 0x07FF)],
            0xE000..=0xFFFF => self.0.read_sound_data(),
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x8000..=0x9FFF => self.0.sound_ram[usize::from(address & 0x07FF)] = value,
            0xA000..=0xBFFF => {
                let t = self.sn0_cycle_at(at);
                let _ = self.0.sn0.write(value, t);
            }
            0xC000..=0xDFFF => {
                let t = self.sn1_cycle_at(at);
                let _ = self.0.sn1.write(value, t);
            }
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
        self.0.sound_irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.sound_irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.sound_irq_pending = false;
        0xFF
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.0.sound_nmi_pending {
            self.0.sound_nmi_pending = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.sound_nmi_pending { at } else { u64::MAX }
    }
}

/// Optional i8751 MCU bus wrapper (System 2 bus-mastering MCU or `nob` latch MCU).
struct McuBus<'a>(&'a mut Sys1State);

impl Mcs51Bus for McuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.mcu_rom.is_empty() {
            0x00
        } else {
            self.0.mcu_rom[usize::from(address) % self.0.mcu_rom.len()]
        }
    }

    fn read_external(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.profile.mcu_kind != McuKind::Sys2BusMaster {
            return 0xFF;
        }
        match (self.0.mcu_control >> 3) & 3 {
            0 => self.0.main_read_mem(address, false),
            1 => self.0.main_raw.get(0x10000 + usize::from(address)).copied().unwrap_or(0xFF),
            2 => self.0.main_read_io(address),
            _ => 0xFF,
        }
    }

    fn write_external(&mut self, address: u16, value: u8, _at: u64) {
        if self.0.profile.mcu_kind != McuKind::Sys2BusMaster {
            return;
        }
        match (self.0.mcu_control >> 3) & 3 {
            0 => self.0.main_write_mem(address, value),
            2 => self.0.main_write_io(address, value),
            _ => {}
        }
    }

    fn read_port(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        if self.0.profile.mcu_kind == McuKind::NobLatch && port == 0 {
            return self.0.nob_mcu_latch;
        }
        latch
    }

    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        match self.0.profile.mcu_kind {
            McuKind::Sys2BusMaster => {
                if port == 1 {
                    self.0.mcu_control = value;
                    self.0.z80_busreq = (value & 0x40) != 0;
                    self.0.mcu_z80_int = (value & 0x01) == 0;
                }
            }
            McuKind::NobLatch => match port {
                0 => self.0.nob_mcu_latch = value,
                1 => self.0.nob_mcu_status = value,
                2 => {
                    let prev = self.0.mcu_control;
                    if ((prev ^ value) & 0x01) != 0 && (value & 0x01) == 0 {
                        self.0.nob_mcu_latch = self.0.nob_maincpu_latch;
                    }
                    if ((prev ^ value) & 0x02) != 0 && (value & 0x02) == 0 {
                        self.0.nob_maincpu_latch = self.0.nob_mcu_latch;
                    }
                    if ((prev ^ value) & 0x04) != 0 && (value & 0x04) == 0 {
                        self.0.nob_mcu_int0 = false;
                    }
                    self.0.mcu_control = value;
                }
                _ => {}
            },
            McuKind::None => {}
        }
    }

    fn int0(&mut self, _at: u64) -> bool {
        match self.0.profile.mcu_kind {
            McuKind::Sys2BusMaster => self.0.mcu_vblank_int0,
            McuKind::NobLatch => self.0.nob_mcu_int0,
            McuKind::None => false,
        }
    }

    fn int1(&mut self, _at: u64) -> bool {
        match self.0.profile.mcu_kind {
            McuKind::Sys2BusMaster => (self.0.video_mode & 0x40) == 0,
            _ => false,
        }
    }

    fn t0(&mut self, _at: u64) -> bool {
        if self.0.mcu_t0_pulses > 0 {
            self.0.mcu_t0_pulses -= 1;
            false
        } else {
            true
        }
    }
}

/// Sega System 1 / System 2 arcade driver.
pub struct Sys1Driver {
    rom_desc: &'static RomSetDesc,
    main_cpu: Z80,
    sound_cpu: Z80,
    mcu_cpu: Option<Mcs51>,
    state: Sys1State,
    framebuffer: Vec<u8>,
    mixer: AudioMixer,
    sn0_total_cycles: u64,
    sn1_total_cycles: u64,
}

impl Sys1Driver {
    fn reset_inner(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.sound_cpu = crate::z80::power_on();
        if let Some(mcu) = &mut self.mcu_cpu {
            *mcu = Mcs51::new(Mcs51Model::I8051);
        }
        self.state.ram.fill(0);
        self.state.spriteram.fill(0);
        self.state.paletteram.fill(0);
        self.state.videoram.fill(0);
        self.state.sound_ram.fill(0);
        self.state.mix_collide = [0; 64];
        self.state.mix_collide_summary = 0;
        self.state.sprite_collide = [0; 1024];
        self.state.sprite_collide_summary = 0;
        self.state.video_mode = 0;
        self.state.videoram_bank = 0;
        self.state.rom_bank = 0;
        self.state.sound_muted = false;
        self.state.sound_latch = 0;
        self.state.sound_nmi_line_low = false;
        self.state.sound_nmi_pending = false;
        self.state.sound_irq_pending = false;
        self.state.main_irq_pending = false;
        self.state.m1_phase = 0;
        self.state.ppi_out = [0x00, 0x40, 0x80];
        self.state.ppi_ctrl = 0;
        self.state.ppi_pc6_ack = true;
        self.state.pio_out = [0; 2];
        self.state.pio_mode = [1; 2];
        self.state.pio_ardy = false;
        self.state.mcu_control = 0xFF;
        // The i8751's port 1 comes out of reset high: on the bus-master boards bit 6 holds the
        // Z80's /BUSREQ from power on until the MCU lets it go (MAME system1.cpp `mcu_control_w`).
        self.state.z80_busreq = self.state.profile.mcu_kind == McuKind::Sys2BusMaster;
        self.state.mcu_z80_int = false;
        self.state.mcu_vblank_int0 = false;
        self.state.mcu_t0_pulses = 0;
        self.state.nob_maincpu_latch = 0;
        self.state.nob_mcu_latch = 0;
        self.state.nob_mcu_status = 0;
        self.state.nob_mcu_int0 = false;
        self.state.nobb_inport23_step = 0;
        self.state.main_pc_shadow = 0;
        self.state.gun_output = 0;
        self.state.gun_trigger = false;
        self.state.dial_p1 = 0;
        self.state.dial_p2 = 0;
        self.state.sn0 = Psg::new(PsgKind::Ti);
        self.state.sn1 = Psg::new(PsgKind::Ti);
        self.state.sound_line_z80_start = 0;
        self.state.sound_line_sn0_start = 0;
        self.state.sound_line_sn1_start = 0;
        self.state.compute_dips();

        self.framebuffer.fill(0);
        self.mixer.reset();
        self.sn0_total_cycles = 0;
        self.sn1_total_cycles = 0;
    }
}

impl ArcadeDriver for Sys1Driver {
    fn light_guns(&self) -> usize {
        usize::from(self.state.profile.special_io == SpecialIo::ShootingMaster)
    }

    /// Shooting Master checks its RAM and ROM for about a minute before its attract mode.
    fn fast_boot_frames(&self) -> usize {
        if self.state.profile.special_io == SpecialIo::ShootingMaster { 3_600 } else { 0 }
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_desc
    }

    fn hardware_summary(&self) -> String {
        let fam = if self.state.profile.video == VideoVariant::Sys1 {
            "Sega System 1"
        } else {
            "Sega System 2"
        };
        let mcu_str = if self.mcu_cpu.is_some() { " + i8751 MCU" } else { "" };
        format!("{fam} (2x Z80, 2x SN76489A{mcu_str}) - {}", self.rom_desc.shortname)
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.update_frame_inputs();
        self.state.sn0.clear();
        self.state.sn1.clear();

        let speed_pct = u64::from(self.state.config.cpu_speed_percent.clamp(25, 400));
        let lines = u64::from(SCANLINES_PER_FRAME);
        let main_frame = MAIN_Z80_CYCLES_PER_LINE * lines * speed_pct / 100;
        let sound_frame = self.state.profile.sound_cpu_cycles_per_line * lines;
        let sn0_line = self.state.profile.sn0_cycles_per_line;
        let sn1_line = self.state.profile.sn1_cycles_per_line;
        let (main_start, main_end) = crate::frame::bounds(self.main_cpu.cycles(), main_frame);
        let (snd_start, snd_end) = crate::frame::bounds(self.sound_cpu.cycles(), sound_frame);
        // The i8751 runs at 8 MHz / 12; a frame is 640 x 260 pixels at 10 MHz (MAME system1.cpp).
        let (mcu_start, mcu_end) = match &self.mcu_cpu {
            Some(mcu) => crate::frame::bounds_rate(mcu.cycles(), 8_000_000, 120_000_000, 166_400),
            None => (0, 0),
        };
        let mcu_frame = mcu_end as i64 - mcu_start;

        // A frame starts at VBLANK, line 224 (`crate::frame`).
        for i in 0..SCANLINES_PER_FRAME {
            let line = (224 + i) % SCANLINES_PER_FRAME;
            let last = i + 1 == SCANLINES_PER_FRAME;
            let part = |n: u64| n * u64::from(i + 1) / lines;
            if line == 224 {
                if self.state.profile.mcu_kind == McuKind::Sys2BusMaster {
                    self.state.mcu_vblank_int0 = true;
                } else if main_start >= 0 {
                    self.state.main_irq_pending = true;
                }
            } else if line == 0 {
                self.state.mcu_vblank_int0 = false;
            }

            // Sound IRQ at 32V, 96V, 160V and 224V, held until taken (MAME system1.cpp).
            if line >= 32 && (line - 32).is_multiple_of(64) && (line != 224 || snd_start >= 0) {
                self.state.sound_irq_pending = true;
            }

            let main_target =
                if last { main_end } else { crate::frame::at(main_start, part(main_frame)) };
            if let Some(mcu) = &mut self.mcu_cpu {
                // The i8751 pulses the Z80's /INT for 5 machine cycles (30 Z80 cycles) and the Z80 must
                // see it, so the two run in turns of 16 Z80 cycles (a line in 16).
                const SLICES: u64 = 16;
                let line_from =
                    if i == 0 { main_start.max(0) as u64 } else { self.main_cpu.cycles() };
                let mcu_line_end = if last {
                    mcu_end
                } else {
                    crate::frame::at(mcu_start, mcu_frame as u64 * u64::from(i + 1) / lines)
                };
                let mcu_from = mcu.cycles();
                for k in 1..=SLICES {
                    let main_slice = line_from + main_target.saturating_sub(line_from) * k / SLICES;
                    if self.state.z80_busreq {
                        // Held off the bus by the i8751, the Z80's clock still runs.
                        self.main_cpu.set_cycles(self.main_cpu.cycles().max(main_slice));
                    } else {
                        let mut bus = MainZ80Bus(&mut self.state);
                        crate::trace::run_z80(&mut self.main_cpu, &mut bus, main_slice);
                    }
                    let mcu_target = mcu_from + mcu_line_end.saturating_sub(mcu_from) * k / SLICES;
                    let mut mbus = McuBus(&mut self.state);
                    mcu.run(&mut mbus, mcu_target);
                }
            } else {
                let mut bus = MainZ80Bus(&mut self.state);
                crate::trace::run_z80(&mut self.main_cpu, &mut bus, main_target);
            }

            // Sound Z80 for this line; the SN76489s follow its clock.
            self.state.sound_line_z80_start = self.sound_cpu.cycles();
            self.state.sound_line_sn0_start = self.sn0_total_cycles;
            self.state.sound_line_sn1_start = self.sn1_total_cycles;
            let snd_target =
                if last { snd_end } else { crate::frame::at(snd_start, part(sound_frame)) };
            {
                let mut sbus = SoundZ80Bus(&mut self.state);
                self.sound_cpu.run(&mut sbus, snd_target);
            }
            self.sn0_total_cycles += sn0_line;
            self.sn1_total_cycles += sn1_line;

            // Visible lines are drawn as they pass: the collision latches depend on it.
            if usize::from(line) < SCREEN_H {
                let y = usize::from(line);
                if render_video {
                    let row_off = y * self.state.profile.vis_w * 4;
                    self.state.render_scanline(
                        y,
                        Some(
                            &mut self.framebuffer[row_off..row_off + self.state.profile.vis_w * 4],
                        ),
                    );
                } else {
                    self.state.render_scanline(y, None);
                }
            }
        }

        self.state.sn0.run_to(self.sn0_total_cycles);
        self.state.sn1.run_to(self.sn1_total_cycles);

        if render_audio {
            self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO_FRAME);
            if !self.state.sound_muted {
                self.mixer.mix_resampled_stereo(self.state.sn0.samples(), 102);
                self.mixer.mix_resampled_stereo(self.state.sn1.samples(), 154);
            }
            self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.reset_inner();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.state.profile.vis_w as u32,
            height: SCREEN_H as u32,
            rgba: &self.framebuffer,
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.config = *config;
        self.state.compute_dips();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SYS1", 2, |io, version| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            if let Some(mcu) = &mut self.mcu_cpu {
                mcu.state(io);
            }
            self.state.ram.state(io);
            self.state.spriteram.state(io);
            self.state.paletteram.state(io);
            self.state.videoram.state(io);
            self.state.sound_ram.state(io);
            self.state.mix_collide.state(io);
            self.state.mix_collide_summary.state(io);
            self.state.sprite_collide.state(io);
            self.state.sprite_collide_summary.state(io);
            self.state.video_mode.state(io);
            self.state.videoram_bank.state(io);
            self.state.rom_bank.state(io);
            self.state.sound_muted.state(io);
            self.state.sound_latch.state(io);
            self.state.sound_nmi_line_low.state(io);
            self.state.sound_nmi_pending.state(io);
            self.state.sound_irq_pending.state(io);
            self.state.main_irq_pending.state(io);
            self.state.ppi_out.state(io);
            self.state.ppi_ctrl.state(io);
            self.state.ppi_pc6_ack.state(io);
            self.state.pio_out.state(io);
            self.state.pio_mode.state(io);
            self.state.pio_ardy.state(io);
            self.state.mcu_control.state(io);
            self.state.z80_busreq.state(io);
            self.state.mcu_z80_int.state(io);
            self.state.mcu_vblank_int0.state(io);
            self.state.mcu_t0_pulses.state(io);
            self.state.nob_maincpu_latch.state(io);
            self.state.nob_mcu_latch.state(io);
            self.state.nob_mcu_status.state(io);
            self.state.nob_mcu_int0.state(io);
            self.state.nobb_inport23_step.state(io);
            self.state.main_pc_shadow.state(io);
            self.state.gun_output.state(io);
            self.state.gun_trigger.state(io);
            self.state.dial_p1.state(io);
            self.state.dial_p2.state(io);
            self.state.sn0.state(io);
            self.state.sn1.state(io);
            self.state.sound_line_z80_start.state(io);
            self.state.sound_line_sn0_start.state(io);
            self.state.sound_line_sn1_start.state(io);
            self.sn0_total_cycles.state(io);
            self.sn1_total_cycles.state(io);
            self.mixer.state(io);
            if version >= 2 {
                self.state.m1_phase.state(io);
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.ram)
    }
}

/// `game`'s SWA and SWB as MAME 0.289 reads them with nothing set, from `sys1_dips.tsv`.
fn mame_dips(game: &str) -> Option<(u8, u8)> {
    include_str!("sys1_dips.tsv").lines().filter(|l| !l.starts_with('#')).find_map(|l| {
        let mut f = l.split('\t');
        if f.next()? != game {
            return None;
        }
        let sw_a = u8::from_str_radix(f.next()?, 16).ok()?;
        let sw_b = u8::from_str_radix(f.next()?, 16).ok()?;
        Some((sw_a, sw_b))
    })
}

/// Resolves encryption chip name for `machine`, if Sega 315/317 Z80 encryption is used.
fn sega_crypt_chip(machine: &str) -> Option<&'static str> {
    match machine {
        "upndown" | "nprinceso" => Some("sega_315_5098"),
        "regulus" => Some("sega_315_5033"),
        "mrviking" => Some("sega_315_5041"),
        "swat" => Some("sega_315_5048"),
        "flickyo" | "flicky" => Some("sega_315_5051"),
        "wmatch" => Some("sega_315_5064"),
        "bullfgt" | "thetogyu" => Some("sega_315_5065"),
        "wboy2" => Some("sega_315_5178"),
        "wboy6" => Some("sega_315_5179"),
        "spatter" => Some("sega_315_5096"),
        "spattera" => Some("sega_315_5099"),
        "pitfall2" => Some("sega_315_5093"),
        "seganinj" => Some("sega_315_5102"),
        "seganinja" => Some("sega_315_5133"),
        "imsorry" => Some("sega_315_5110"),
        "teddybb" => Some("sega_315_5155"),
        "teddybboa" => Some("sega_315_5111"),
        "myheroj" => Some("sega_315_5132"),
        "_4dwarrio" => Some("sega_315_5162"),
        "wboy" | "wboysys2" => Some("sega_315_5177"),
        "wboysys2a" => Some("sega_315_5176"),
        "wboyo" => Some("sega_315_5135"),
        "gardia" | "gardiaj" => Some("sega_317_0006"),
        "gardiab" => Some("sega_317_0007"),
        _ => None,
    }
}

fn build_profile(machine: &str, input_tag: &str, init: &str, has_mcu_region: bool) -> Sys1Profile {
    let video = match machine {
        "choplift" | "sys2row" | "ufosensi" | "ufosensib" => VideoVariant::Sys2RowScroll,
        "sys2" | "sys2x" | "shtngmst" | "gardiab" | "gardiaj" | "wboysys2" | "wboysys2a"
        | "wbmlb" | "blockgalb" => VideoVariant::Sys2,
        _ => VideoVariant::Sys1,
    };

    let io_chip = match machine {
        "sys1pio" | "flicky" | "thetogyu" | "spatter" | "spattera" | "pitfall2" | "seganinj"
        | "seganinja" | "nprinceso" | "imsorry" | "teddybb" | "teddybboa" | "myheroj"
        | "_4dwarrio" | "wboy" | "wboyo" | "blockgal" | "gardia" => IoChipKind::Pio,
        _ => IoChipKind::Ppi,
    };

    let bank_mode = match init {
        "init_bank44" | "init_nob" | "init_nobb" => BankMode::Bank44,
        "init_bank0c" | "init_wbml" | "init_bootsys2" | "init_bootsys2d" => BankMode::Bank0c,
        _ => BankMode::None,
    };

    let mcu_kind = match machine {
        "choplift" | "shtngmst" if has_mcu_region => McuKind::Sys2BusMaster,
        "nob" if has_mcu_region => McuKind::NobLatch,
        _ => McuKind::None,
    };

    let special_io = match (machine, input_tag) {
        ("nob", _) => SpecialIo::Nob,
        ("nobb", _) => SpecialIo::Nobb,
        ("shtngmst", _) => SpecialIo::ShootingMaster,
        ("blockgal", _) | (_, "blockgal") => SpecialIo::BlockGal,
        (_, "wmatch") => SpecialIo::WaterMatch,
        (_, "mrviking" | "mrvikingj") => SpecialIo::MrViking,
        (_, "ufosensi") => SpecialIo::UfoSensi,
        _ => SpecialIo::None,
    };

    let nobo_map = matches!(machine, "nob" | "nobb");

    // Sound CPU and SN76489A cycles per 64us scanline (260 lines @ 60.096 Hz).
    let (sound_cpu_cycles_per_line, sn0_cycles_per_line, sn1_cycles_per_line) = match machine {
        "starjack" => (160, 160, 80), // 2.5 MHz, 2.5 MHz, 1.25 MHz
        "upndown" => (160, 160, 160), // 2.5 MHz, 2.5 MHz, 2.5 MHz
        "nob" | "nobb" | "gardia" | "gardiab" | "gardiaj" => (256, 128, 128), // 4 MHz, 2 MHz, 2 MHz
        _ => (256, 128, 256),         // 4 MHz, 2 MHz, 4 MHz
    };

    let sw_ab_swapped = video != VideoVariant::Sys1;
    let default_sw_b = match input_tag {
        "wboy" | "wboy3" | "wboyu" | "wbdeluxe" | "wboysys2" | "pitfall2" | "pitfall2u"
        | "spatter" | "bullfgt" | "wmatch" | "flickys1" | "seganinj" | "teddybb" | "imsorry"
        | "myhero" | "4dwarrio" | "raflesia" | "hvymetal" | "gardia" | "brain" | "tokisens" => {
            0xFC // upright + demo sound ON
        }
        "wbml" | "choplift" => 0xFE, // upright
        "ufosensi" => 0xAD,
        _ => 0xFE, // upright cabinet (bit 0 = 0)
    };

    Sys1Profile {
        io_chip,
        video,
        bank_mode,
        mcu_kind,
        special_io,
        nobo_map,
        sound_cpu_cycles_per_line,
        sn0_cycles_per_line,
        sn1_cycles_per_line,
        default_sw_b,
        sw_ab_swapped,
        mame_dips: None,
        vis_x0: 0,
        vis_w: SCREEN_W,
    }
}

/// Applies `init_myherok` extra bit/address descrambling on `maincpu` and `tiles`.
fn apply_myherok_pre_descramble(maincpu: &mut [u8], tiles: &mut [u8]) {
    for b in maincpu.iter_mut().take(0xC000) {
        *b = (*b & 0xFC) | ((*b & 1) << 1) | ((*b & 2) >> 1);
    }
    for b in tiles.iter_mut().take(0x4000) {
        *b = (*b & 0xBE) | ((*b & 0x01) << 6) | ((*b & 0x40) >> 6);
    }
    if tiles.len() >= 0x8000 {
        for b in &mut tiles[0x4000..0x8000] {
            *b = (*b & 0xDD) | ((*b & 0x02) << 4) | ((*b & 0x20) >> 4);
        }
    }
    if tiles.len() >= 0xC000 {
        for b in &mut tiles[0x8000..0xC000] {
            *b = (*b & 0xBE) | ((*b & 0x01) << 6) | ((*b & 0x40) >> 6);
        }
    }
    let len = tiles.len().min(0xC000);
    for a in 0..len {
        let a1 = (a & 0xFFCF) | ((a & 0x0010) << 1) | ((a & 0x0020) >> 1);
        if a < a1 && a1 < len {
            tiles.swap(a, a1);
        }
    }
}

/// Creates a Sega System 1 / System 2 driver from pre-unpacked ROM regions.
fn create_sys1_from_regions(
    desc: &'static RomSetDesc,
    regions: &BTreeMap<String, Vec<u8>>,
    config: &DriverConfig,
) -> Result<Sys1Driver, String> {
    let shortname = desc.shortname;
    let meta = find_game_meta(shortname);
    let machine = meta.map_or("sys1pio", |m| m.machine);
    let input_tag = meta.map_or("wboy", |m| m.input);
    let init = meta.map_or("empty_init", |m| m.init);

    let mut raw_main = regions
        .get("maincpu")
        .cloned()
        .ok_or_else(|| format!("sega_sys1: missing maincpu region for '{shortname}'"))?;
    let sound_rom = regions.get("soundcpu").cloned().unwrap_or_default();
    let mut tiles_rom = regions.get("tiles").cloned().unwrap_or_default();
    let sprites_rom = regions.get("sprites").cloned().unwrap_or_else(|| vec![0; 0x8000]);
    let mcu_rom = regions.get("mcu").cloned().unwrap_or_default();
    let color_proms = regions.get("color_proms").map(Vec::as_slice);

    let mut lookup_prom = [0x01u8; 256];
    if let Some(lp) = regions.get("lookup_proms") {
        let n = lp.len().min(256);
        lookup_prom[..n].copy_from_slice(&lp[..n]);
    }

    if init == "init_myherok" {
        apply_myherok_pre_descramble(&mut raw_main, &mut tiles_rom);
    }

    let mut profile = build_profile(machine, input_tag, init, !mcu_rom.is_empty());
    profile.mame_dips = mame_dips(shortname);
    if matches!(machine, "starjack" | "mrviking" | "wmatch" | "spatter" | "spattera") {
        profile.vis_x0 = 16;
        profile.vis_w = 480;
    }

    let (main_opcodes, main_data, banked_opcodes, fixed_op_base, bank_op_base) =
        if let Some(chip) = sega_crypt_chip(machine) {
            let (op, dt) = decode_sega_z80(chip, &raw_main, 0x8000, 0, 0);
            (op, dt, false, 0, 0x8000)
        } else if init == "init_blockgal" {
            let key = regions.get("maincpu:key").map_or(&[][..], Vec::as_slice);
            let mut op = raw_main.clone();
            let mut dt = raw_main.clone();
            let n = raw_main.len().min(0x8000);
            let (dec_op, dec_dt) = mc8123_decode_rom(&raw_main[..n], key);
            op[..n].copy_from_slice(&dec_op);
            dt[..n].copy_from_slice(&dec_dt);
            (op, dt, false, 0, 0x8000)
        } else if init == "init_wbml" {
            let key = regions.get("maincpu:key").map_or(&[][..], Vec::as_slice);
            let (dec_op, dec_dt) = mc8123_decode_rom(&raw_main, key);
            (dec_op, dec_dt, true, 0, 0x10000)
        } else if init == "init_bootsys2" {
            (raw_main.clone(), raw_main.clone(), true, 0x20000, 0x30000)
        } else if init == "init_bootsys2d" {
            (raw_main.clone(), raw_main.clone(), true, 0, 0x10000)
        } else if init == "init_bootleg" {
            let fixed = if raw_main.len() >= 0x18000 { 0x10000 } else { 0 };
            (raw_main.clone(), raw_main.clone(), false, fixed, 0x8000)
        } else {
            (raw_main.clone(), raw_main.clone(), false, 0, 0x8000)
        };

    let (bank_data_base, num_rom_banks) = if init == "init_bootsys2" {
        (0x10000usize, 4usize)
    } else if raw_main.len() > 0x10000 {
        let banks = (raw_main.len() - 0x10000) / 0x4000;
        (0x10000usize, banks.max(1))
    } else {
        (0x8000usize, 1usize)
    };

    let tiles_chunky = decode_tiles_3bpp(&tiles_rom);
    let num_tiles = tiles_chunky.len() / 64;
    let tilemap_pages = if profile.video == VideoVariant::Sys1 { 2 } else { 8 };
    let indirect_palette = build_indirect_palette(color_proms);

    let mcu_cpu =
        if profile.mcu_kind != McuKind::None { Some(Mcs51::new(Mcs51Model::I8051)) } else { None };

    let mut state = Sys1State {
        profile,
        main_opcodes,
        main_data,
        main_raw: raw_main,
        banked_opcodes,
        bank_data_base,
        bank_op_base,
        fixed_op_base,
        num_rom_banks,
        sound_rom,
        mcu_rom,
        tiles_chunky,
        num_tiles,
        sprites_rom,
        lookup_prom,
        indirect_palette,
        ram: vec![0; 0x1000],
        spriteram: vec![0; 0x0800],
        paletteram: vec![0; 0x0800],
        videoram: vec![0; 0x800 * tilemap_pages],
        tilemap_pages,
        sound_ram: vec![0; 0x0800],
        mix_collide: [0; 64],
        mix_collide_summary: 0,
        sprite_collide: [0; 1024],
        sprite_collide_summary: 0,
        video_mode: 0,
        videoram_bank: 0,
        rom_bank: 0,
        sound_muted: false,
        sound_latch: 0,
        sound_nmi_line_low: false,
        sound_nmi_pending: false,
        sound_irq_pending: false,
        main_irq_pending: false,
        m1_phase: 0,
        vram_waits: 0,
        ppi_out: [0x00, 0x40, 0x80],
        ppi_ctrl: 0,
        ppi_pc6_ack: true,
        pio_out: [0; 2],
        pio_mode: [1; 2],
        pio_ardy: false,
        mcu_control: 0xFF,
        z80_busreq: profile.mcu_kind == McuKind::Sys2BusMaster,
        mcu_z80_int: false,
        mcu_vblank_int0: false,
        mcu_t0_pulses: 0,
        nob_maincpu_latch: 0,
        nob_mcu_latch: 0,
        nob_mcu_status: 0,
        nob_mcu_int0: false,
        nobb_inport23_step: 0,
        main_pc_shadow: 0,
        gun_output: 0,
        gun_trigger: false,
        dial_p1: 0,
        dial_p2: 0,
        sn0: Psg::new(PsgKind::Ti),
        sn1: Psg::new(PsgKind::Ti),
        sound_line_z80_start: 0,
        sound_line_sn0_start: 0,
        sound_line_sn1_start: 0,
        config: *config,
        input: FrameInput::default(),
        sw_a: 0xFF,
        sw_b: profile.default_sw_b,
        sprite_line_buf: [0; INTERNAL_W],
    };
    state.compute_dips();

    let mut drv = Sys1Driver {
        rom_desc: desc,
        main_cpu: crate::z80::power_on(),
        sound_cpu: crate::z80::power_on(),
        mcu_cpu,
        state,
        framebuffer: vec![0; profile.vis_w * SCREEN_H * 4],
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        sn0_total_cycles: 0,
        sn1_total_cycles: 0,
    };
    drv.reset_inner();
    Ok(drv)
}

/// Creates a Sega System 1 / System 2 board driver for the loaded ROM set.
pub fn create_sys1(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let desc = rom_set.desc;
    let layout = find_rom_layout(desc.shortname);
    let regions = unpack_set_roms(rom_set, layout);
    Ok(Box::new(create_sys1_from_regions(desc, &regions, config)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sega16::manifests_s1c2::ROM_SETS;

    fn synthetic_sys1_driver(main_prog: &[u8], sound_prog: &[u8]) -> Box<dyn ArcadeDriver> {
        let desc = ROM_SETS
            .iter()
            .copied()
            .find(|s| s.shortname == "wboyu") // unencrypted sys1pio
            .expect("wboyu manifest present");
        let mut maincpu = vec![0u8; 0x10000];
        maincpu[..main_prog.len()].copy_from_slice(main_prog);
        let mut soundcpu = vec![0u8; 0x10000];
        soundcpu[..sound_prog.len()].copy_from_slice(sound_prog);
        // 3bpp tiles: tile 1 = solid pen 7
        let mut tiles = vec![0u8; 0xC000];
        for plane in 0..3usize {
            for row in 0..8usize {
                tiles[plane * 0x4000 + 8 + row] = 0xFF;
            }
        }
        // Lookup PROM: select FG (1) when FG opaque, else BG (2)
        let mut lookup = vec![0x06u8; 256];
        for (i, b) in lookup.iter_mut().enumerate() {
            if (i & 1) == 0 {
                *b = 0x04; // sprite opaque -> sprite (0)
            } else if (i & 2) == 0 {
                *b = 0x05; // fg opaque -> fg (1)
            } else {
                *b = 0x06; // bg (2)
            }
        }
        let mut regions = BTreeMap::new();
        regions.insert("maincpu".to_string(), maincpu);
        regions.insert("soundcpu".to_string(), soundcpu);
        regions.insert("tiles".to_string(), tiles);
        regions.insert("sprites".to_string(), vec![0xFF; 0x8000]);
        regions.insert("lookup_proms".to_string(), lookup);
        Box::new(
            create_sys1_from_regions(desc, &regions, &DriverConfig::default())
                .expect("create_sys1"),
        )
    }

    #[test]
    fn sys1_palette_decode_and_3bpp_tile_decoding() {
        let lut = build_indirect_palette(None);
        assert_eq!(lut[0x00], [0, 0, 0, 255]);
        assert_eq!(lut[0x07], [255, 0, 0, 255]); // full red
        assert_eq!(lut[0x38], [0, 255, 0, 255]); // full green
        assert_eq!(lut[0xC0], [0, 0, 255, 255]); // full blue
        assert_eq!(lut[0xFF], [255, 255, 255, 255]);

        let mut tiles = vec![0u8; 24]; // 1 tile * 3 planes * 8 bytes
        tiles[0] = 0x80; // plane 0 -> bit 2
        tiles[8] = 0x40; // plane 1 -> bit 1
        tiles[16] = 0x20; // plane 2 -> bit 0
        let decoded = decode_tiles_3bpp(&tiles);
        assert_eq!(decoded[0], 4);
        assert_eq!(decoded[1], 2);
        assert_eq!(decoded[2], 1);
        assert_eq!(decoded[3], 0);
    }

    #[test]
    fn sys1_executes_dual_z80_renders_tiles_audio_and_savestate() {
        // Main Z80: set palette[0x207] (FG pen 7) = 0x07 (red), write tile 1 at FG (0xE800),
        // write marker 0xAB to work RAM (0xC000), loop.
        let main_prog = [
            0x3E, 0x07, // LD A, 0x07 (full red in BBGGGRRR)
            0x32, 0x07, 0xDA, // LD (0xDA07), A -> paletteram[0x207]
            0x3E, 0x01, // LD A, 0x01
            0x32, 0x00, 0xE8, // LD (0xE800), A -> FG tile (0,0) = tile 1
            0x3E, 0xAB, // LD A, 0xAB
            0x32, 0x00, 0xC0, // LD (0xC000), A
            0x18, 0xFE, // JR -2
        ];
        // Sound Z80: write tone + volume to SN2 (0xC000) and loop.
        let sound_prog = [
            0x3E, 0x80, // LD A, 0x80 (tone 0 lo)
            0x32, 0x00, 0xC0, // LD (0xC000), A
            0x3E, 0x04, // LD A, 0x04 (tone 0 hi)
            0x32, 0x00, 0xC0, // LD (0xC000), A
            0x3E, 0x90, // LD A, 0x90 (ch0 max volume)
            0x32, 0x00, 0xC0, // LD (0xC000), A
            0x18, 0xFE, // JR -2
        ];
        let mut drv = synthetic_sys1_driver(&main_prog, &sound_prog);
        let input = FrameInput::default();
        drv.step_frame(&input, true, true);

        assert_eq!(drv.system_ram().expect("ram")[0], 0xAB);
        let vf = drv.video_frame();
        assert_eq!((vf.width, vf.height), (512, 224));
        assert_eq!(&vf.rgba[0..4], &[255, 0, 0, 255], "FG tile (0,0) should render red");
        assert!(drv.audio_samples().iter().any(|&s| s != 0), "SN76489A should produce audio");

        // Savestate determinism check
        let mut saver = StateIo::save();
        drv.state(&mut saver);
        let snap = saver.into_bytes();

        drv.step_frame(&input, true, true);
        let v1 = drv.video_frame().rgba.to_vec();
        let a1 = drv.audio_samples().to_vec();

        let mut loader = StateIo::load(snap);
        drv.state(&mut loader);
        assert!(loader.failed().is_none());

        drv.step_frame(&input, true, true);
        assert_eq!(drv.video_frame().rgba, v1.as_slice());
        assert_eq!(drv.audio_samples(), a1.as_slice());
    }
}
