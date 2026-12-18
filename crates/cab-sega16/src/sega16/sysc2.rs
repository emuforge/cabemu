//! Sega System C and System C2 arcade board driver.
//!
//! Hardware architecture:
//! - Main CPU: Motorola MC68000 at 8.948863 MHz (`53.693175 MHz / 6`).
//! - Video: Sega 315-5313 (YM7101) Mode 5 VDP driving an external 2048-entry
//!   15-bit palette RAM (`$8C0000`, 4 banks of 512 words in `sBGR BBBB GGGG RRRR`
//!   format) with separate background (`$000..$0FF`) and sprite (`$100..$1FF`)
//!   palette windows and optional EPM5032 alternate palette swizzling.
//! - Audio: Yamaha YM3438 (OPN2) at 7.670454 MHz (`53.693175 MHz / 7`, driving
//!   MC68000 IPL 2 on timer overflow), Sega SN76489 PSG integrated in the VDP
//!   at 3.579545 MHz (`53.693175 MHz / 15`), and NEC uPD7759 ADPCM speech synth
//!   at 640 kHz on System C2 boards.
//! - I/O & Protection: Sega 315-5296 8-port I/O controller (`'SEGA'` ID) and
//!   per-game Altera EPM5032 (`317-xxxx`) protection and palette-base ASIC.
//!
//! Reference: MAME `src/mame/sega/segac2.cpp` and `src/mame/sega/315_5296.cpp`
//! (BSD-3-Clause).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68k};
use forge_sn76489::{Kind as PsgKind, Psg};
use forge_state::{StateIo, Stateful};
use forge_upd7759::{Mode as UpdMode, Upd7759};
use forge_ym2612::{ChipVariant, Ym2612};

use crate::sega16::crypt315::Io315_5296;
use crate::sega16::manifests_s1c2::{find_game_meta, find_rom_layout};
use crate::sega16::rom_layout::unpack_set_roms;
use crate::sega16::vdp315_5313::Vdp315_5313;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

const XL2_HZ: u64 = 53_693_175;
const XL1_UPD_HZ: u64 = 640_000;
const XL2_TICKS_PER_LINE: u64 = 3_420;
const M68K_CYCLES_PER_LINE: u64 = 570; // 3420 / 6
const PSG_CYCLES_PER_LINE: u64 = 228; // 3420 / 15
const YM_XL2_PER_SAMPLE: u64 = 1_008; // 144 * 7
const SCANLINES_PER_FRAME: u16 = 262;
const SCREEN_H: usize = 224;
const MAX_SCREEN_W: usize = 320;
const AUDIO_FRAMES_PER_VIDEO_FRAME: usize = 735;

/// Per-game EPM5032 (`317-xxxx`) protection chip variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProtKind {
    None,
    Columns,
    Columns2,
    Tfrceac,
    TfrceacBootleg,
    Borench,
    Twinsqua,
    Ribbit,
    Puyo,
    Tantr,
    TantrKor,
    PotoPoto,
    StkClmns,
    StkClmnJ,
    Ichir,
    IchirK,
    IchirJ,
    IchirJBootleg,
    PuyoPuy2,
    Zunkyou,
}

/// Per-game cabinet input layout variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InputKind {
    Standard,
    Twinsqua,
    Ooparts,
    WwMarine,
    SonicCar,
    SonicFgt,
}

#[inline]
const fn bit(v: u8, n: u8) -> u8 {
    (v >> n) & 1
}

#[inline]
const fn nbit(v: u8, n: u8) -> u8 {
    ((!v) >> n) & 1
}

#[inline]
const fn pal5bit(v: u16) -> u8 {
    let c = (v & 0x1F) as u8;
    (c << 3) | (c >> 2)
}

/// Evaluates the System C/C2 EPM5032 (`317-xxxx`) protection macrocell equations.
#[must_use]
fn eval_protection(kind: ProtKind, input: u8) -> u8 {
    let (b0, b1, b2, b3) = match kind {
        ProtKind::None | ProtKind::TfrceacBootleg | ProtKind::IchirJBootleg => return 0,
        ProtKind::Columns => (
            bit(input, 2) ^ ((nbit(input, 0) & bit(input, 7)) | (bit(input, 4) & bit(input, 6))),
            nbit(input, 0) ^ (bit(input, 2) | (bit(input, 5) & nbit(input, 6) & bit(input, 7))),
            bit(input, 3) ^ ((bit(input, 0) & bit(input, 1)) | (bit(input, 4) & bit(input, 6))),
            bit(input, 1)
                ^ ((bit(input, 0) & bit(input, 1))
                    | (bit(input, 4) & bit(input, 5))
                    | (nbit(input, 6) & bit(input, 7))),
        ),
        ProtKind::Columns2 => (
            bit(input, 2) ^ (bit(input, 1) | (bit(input, 4) & bit(input, 5))),
            (bit(input, 0) & bit(input, 3) & bit(input, 4))
                ^ (bit(input, 6) | (bit(input, 5) & bit(input, 7))),
            (bit(input, 3) & nbit(input, 2) & bit(input, 4))
                ^ (bit(input, 5)
                    | (bit(input, 0) & bit(input, 1))
                    | (bit(input, 4) & bit(input, 6))),
            (bit(input, 1) & bit(input, 0) & bit(input, 2))
                ^ ((bit(input, 4) & nbit(input, 6)) | (bit(input, 6) & bit(input, 7))),
        ),
        ProtKind::Tfrceac => (
            nbit(input, 2) ^ ((bit(input, 0) & nbit(input, 7)) | (bit(input, 3) & bit(input, 4))),
            (bit(input, 4) & nbit(input, 5) & bit(input, 7))
                ^ ((nbit(input, 0) | nbit(input, 3)) & (nbit(input, 6) | nbit(input, 7))),
            bit(input, 2)
                ^ ((bit(input, 4) & nbit(input, 5) & bit(input, 7))
                    | (nbit(input, 1) & bit(input, 6))),
            bit(input, 0)
                ^ ((bit(input, 1) & bit(input, 4) & bit(input, 6))
                    | (bit(input, 1) & bit(input, 4) & bit(input, 7))),
        ),
        ProtKind::Borench => (
            (bit(input, 1) & bit(input, 2) & bit(input, 3) & bit(input, 7))
                ^ (bit(input, 5) | (nbit(input, 0) & nbit(input, 4))),
            (nbit(input, 2) & bit(input, 3) & bit(input, 5))
                ^ (bit(input, 1) | (bit(input, 0) & nbit(input, 4))),
            (bit(input, 1) & nbit(input, 4) & nbit(input, 6))
                ^ (bit(input, 2) | bit(input, 3) | (bit(input, 5) & bit(input, 7))),
            (nbit(input, 0) & bit(input, 5) & (bit(input, 6) | bit(input, 7)))
                ^ (bit(input, 1) | (bit(input, 3) & bit(input, 4))),
        ),
        ProtKind::Ribbit => (
            (bit(input, 0) & bit(input, 4))
                ^ ((bit(input, 1) & bit(input, 2)) | bit(input, 3) | nbit(input, 5)),
            (bit(input, 1) & bit(input, 5))
                ^ ((bit(input, 2) & bit(input, 3)) | bit(input, 0) | nbit(input, 6)),
            (bit(input, 2) & bit(input, 7))
                ^ ((bit(input, 3) & bit(input, 0)) | nbit(input, 1) | bit(input, 7)),
            (bit(input, 3) & bit(input, 6))
                ^ ((bit(input, 0) & bit(input, 1)) | nbit(input, 2) | bit(input, 4)),
        ),
        ProtKind::Twinsqua => (
            (bit(input, 2) & nbit(input, 5)) ^ (bit(input, 3) | nbit(input, 4)),
            (bit(input, 0) & nbit(input, 2) & bit(input, 4))
                ^ (nbit(input, 0) | nbit(input, 4) | nbit(input, 6)),
            (bit(input, 3) & nbit(input, 5)) ^ (bit(input, 4) & bit(input, 7)),
            bit(input, 1)
                ^ ((nbit(input, 3) & nbit(input, 6))
                    | (bit(input, 4) & nbit(input, 6))
                    | (nbit(input, 1) & bit(input, 3) & nbit(input, 4))),
        ),
        ProtKind::Puyo => (
            (nbit(input, 3) & bit(input, 7))
                ^ ((nbit(input, 0) & nbit(input, 1)) | (nbit(input, 1) & nbit(input, 4))),
            (bit(input, 3) & bit(input, 5)) ^ (nbit(input, 2) | bit(input, 4) | bit(input, 6)),
            (nbit(input, 2) & nbit(input, 5)) ^ (bit(input, 1) | nbit(input, 3) | nbit(input, 6)),
            bit(input, 1) ^ ((bit(input, 0) & bit(input, 3) & bit(input, 7)) | bit(input, 4)),
        ),
        ProtKind::Tantr => (
            (bit(input, 0) & bit(input, 4))
                ^ (bit(input, 5) | nbit(input, 6) | (nbit(input, 3) & bit(input, 7))),
            (bit(input, 2) & bit(input, 6))
                ^ ((bit(input, 1) & bit(input, 5)) | (bit(input, 3) & bit(input, 4))),
            (nbit(input, 0) & bit(input, 2))
                ^ (bit(input, 4) | bit(input, 7) | (bit(input, 1) & nbit(input, 5))),
            (nbit(input, 2) & bit(input, 7))
                ^ (nbit(input, 0) | bit(input, 1) | (bit(input, 3) & bit(input, 6))),
        ),
        ProtKind::TantrKor => (
            (nbit(input, 1) & nbit(input, 7)) ^ (nbit(input, 2) & nbit(input, 4)),
            (bit(input, 2) & bit(input, 6)) ^ (bit(input, 0) & bit(input, 1)),
            (nbit(input, 3) & nbit(input, 6)) ^ (bit(input, 1) | nbit(input, 4)),
            (nbit(input, 0) & nbit(input, 2)) ^ (bit(input, 5) & nbit(input, 6)),
        ),
        ProtKind::PotoPoto => (
            (nbit(input, 2) & nbit(input, 4)) ^ (nbit(input, 1) & bit(input, 3)),
            (bit(input, 0) & bit(input, 5)) ^ (bit(input, 2) | nbit(input, 7)),
            (bit(input, 0) & bit(input, 6)) ^ (nbit(input, 1) & bit(input, 7)),
            (bit(input, 0) & nbit(input, 7)) ^ (nbit(input, 1) & nbit(input, 6)),
        ),
        ProtKind::StkClmnJ => (
            (bit(input, 1) & bit(input, 4)) ^ (bit(input, 5) & bit(input, 2)),
            (nbit(input, 2) & bit(input, 6)) ^ (nbit(input, 5) & bit(input, 7)),
            (nbit(input, 3) & bit(input, 6)) ^ (nbit(input, 5) & nbit(input, 1)),
            (nbit(input, 3) & bit(input, 5)) ^ (nbit(input, 6) | nbit(input, 7)),
        ),
        ProtKind::StkClmns => (
            (bit(input, 2) & bit(input, 4)) ^ (bit(input, 1) | nbit(input, 3)),
            (bit(input, 0) & bit(input, 5)) ^ (bit(input, 2) & bit(input, 7)),
            (bit(input, 0) & nbit(input, 6)) ^ (bit(input, 1) & nbit(input, 7)),
            (bit(input, 0) & nbit(input, 7)) ^ (nbit(input, 1) & bit(input, 6)),
        ),
        ProtKind::IchirJ => (
            (bit(input, 2) & bit(input, 4)) ^ (nbit(input, 5) & nbit(input, 2)),
            (bit(input, 2) & nbit(input, 6)) ^ (bit(input, 5) & bit(input, 7)),
            (nbit(input, 3) & bit(input, 6)) ^ (nbit(input, 5) & nbit(input, 1)),
            (nbit(input, 1) & bit(input, 5)) ^ (nbit(input, 5) & bit(input, 7)),
        ),
        ProtKind::Ichir => (
            (nbit(input, 2) & bit(input, 4)) ^ (bit(input, 5) & nbit(input, 2)),
            (bit(input, 1) & bit(input, 6)) ^ (bit(input, 5) | bit(input, 7)),
            (nbit(input, 3) & bit(input, 6)) ^ (nbit(input, 5) & nbit(input, 3)),
            (bit(input, 0) & nbit(input, 5)) ^ (bit(input, 5) & bit(input, 7)),
        ),
        ProtKind::IchirK => (
            (nbit(input, 2) & bit(input, 4)) ^ (bit(input, 5) & nbit(input, 1)),
            (bit(input, 0) & bit(input, 6)) ^ (bit(input, 5) & bit(input, 4)),
            (nbit(input, 1) & nbit(input, 6)) ^ (nbit(input, 5) & bit(input, 3)),
            (bit(input, 1) & bit(input, 5)) ^ (bit(input, 6) & bit(input, 7)),
        ),
        ProtKind::PuyoPuy2 => (
            (nbit(input, 0) & nbit(input, 7)) ^ (bit(input, 1) | nbit(input, 4) | nbit(input, 6)),
            (bit(input, 0) & nbit(input, 6)) ^ (bit(input, 3) & bit(input, 5)),
            (nbit(input, 4) & nbit(input, 7)) ^ (bit(input, 0) | nbit(input, 6)),
            (nbit(input, 1) & bit(input, 4)) ^ (bit(input, 2) & nbit(input, 3)),
        ),
        ProtKind::Zunkyou => (
            (nbit(input, 1) & bit(input, 6)) ^ (nbit(input, 5) & bit(input, 7)),
            (bit(input, 0) & nbit(input, 5)) ^ (nbit(input, 3) | bit(input, 4)),
            (bit(input, 2) & nbit(input, 3)) ^ (bit(input, 4) & nbit(input, 5)),
            (bit(input, 0) & nbit(input, 4)) ^ (nbit(input, 2) & nbit(input, 6)),
        ),
    };
    (b3 << 3) | (b2 << 2) | (b1 << 1) | b0
}

/// System C / C2 board state implementing [`M68kBus`].
struct SysC2Board {
    rom: Vec<u8>,
    upd_rom: Vec<u8>,
    has_upd: bool,
    sound_banks: u8,
    prot_kind: ProtKind,
    input_kind: InputKind,
    default_dsw_b: u8,

    /// 64 KiB battery-backed 68000 work RAM / NVRAM (`0xE00000..=0xE0FFFF`, mirrored).
    ram: Vec<u8>,
    /// External 2048-word 15-bit palette RAM (`4 banks * 512 entries`).
    palette_ram: Vec<u16>,
    /// Precomputed normal/shadow/highlight RGBA8888 tables (`[normal, shadow, highlight]`).
    palette_rgba: Vec<[u8; 4]>,

    /// Sega 315-5313 Mode 5 VDP.
    vdp: Vdp315_5313,
    /// Sega 315-5296 8-port I/O chip.
    io: Io315_5296,
    /// Yamaha YM3438 FM synthesizer.
    ym: Ym2612,
    /// Sega SN76489 PSG (integrated inside 315-5313).
    psg: Psg,
    /// NEC uPD7759 ADPCM speech synthesizer (System C2 boards).
    upd: Upd7759,

    /// Global display enable latch (`control_w` bit 0 inverted).
    enable_display: bool,
    /// Alternate palette address swizzle mode (`control_w` bit 2 inverted).
    alt_palette_mode: bool,
    /// Active 512-entry palette bank (`0..4`, from I/O port H bits 1..0).
    palbank: u8,
    /// Active background 64-entry palette base (`0..4`, from `prot_w` bits 1..0).
    bg_palbase: u8,
    /// Active sprite 64-entry palette base (`0..4`, from `prot_w` bits 3..2).
    sp_palbase: u8,
    /// Precomputed external palette indices for VDP BG palettes `0..4`.
    bg_pal_lookup: [usize; 4],
    /// Precomputed external palette indices for VDP Sprite palettes `0..4`.
    sp_pal_lookup: [usize; 4],

    /// Active uPD7759 128 KiB ROM bank (`0..sound_banks`).
    upd_bank: u8,
    /// Protection FIFO latches.
    prot_write_buf: u8,
    prot_read_buf: u8,

    /// Latched V-Int IPL 6 request (from 315-5313 Z80 IRQ pin, cleared on IPL 6 ack).
    vint_irq_latch: bool,
    /// The cycles the VDP last raised IPL 6 and IPL 4 at; the CPU latches each from the next
    /// cycle on (`crate::m68k::Irqs`).
    vint_at: u64,
    hint_at: u64,
    /// The 68000 cycle the YM3438's BUSY flag ends at.
    ym_busy_until: u64,

    /// Cycle anchors for PSG timing and HV counter reads.
    line_m68k_start: u64,
    line_psg_start: u64,

    /// Dial counters for Twin Squash.
    dial_p1: u8,
    dial_p2: u8,
    frame_counter: u64,

    /// Configuration and live inputs.
    config: DriverConfig,
    input: FrameInput,
    dsw_coinage: u8,
    dsw_options: u8,
}

impl SysC2Board {
    fn recompute_palette_tables(&mut self) {
        let bank_off = usize::from(self.palbank & 3) * 0x200;
        for i in 0..4usize {
            let bgpal = usize::from(self.bg_palbase & 3) * 0x40 + i * 0x10;
            let sppal = 0x100 + usize::from(self.sp_palbase & 3) * 0x40 + i * 0x10;
            if !self.alt_palette_mode {
                self.bg_pal_lookup[i] = bank_off + bgpal;
                self.sp_pal_lookup[i] = bank_off + sppal;
            } else {
                self.bg_pal_lookup[i] =
                    bank_off + ((bgpal << 1) & 0x180) + (((!bgpal) >> 2) & 0x40) + (bgpal & 0x30);
                self.sp_pal_lookup[i] = bank_off
                    + (((!sppal) << 2) & 0x100)
                    + ((sppal << 2) & 0x80)
                    + (((!sppal) >> 2) & 0x40)
                    + ((sppal >> 2) & 0x20)
                    + (sppal & 0x10);
            }
        }
    }

    fn update_palette_entry(&mut self, idx: usize) {
        let w = self.palette_ram[idx];
        let r = ((w << 1) & 0x1E) | ((w >> 12) & 0x01);
        let g = ((w >> 3) & 0x1E) | ((w >> 13) & 0x01);
        let b = ((w >> 7) & 0x1E) | ((w >> 14) & 0x01);

        self.palette_rgba[idx] = [pal5bit(r), pal5bit(g), pal5bit(b), 255];
        let sr = r >> 1;
        let sg = g >> 1;
        let sb = b >> 1;
        self.palette_rgba[idx + 0x800] = [pal5bit(sr), pal5bit(sg), pal5bit(sb), 255];
        self.palette_rgba[idx + 0x1000] =
            [pal5bit(sr | 0x10), pal5bit(sg | 0x10), pal5bit(sb | 0x10), 255];
    }

    fn rebuild_all_palette_rgba(&mut self) {
        for i in 0..0x800 {
            self.update_palette_entry(i);
        }
    }

    #[inline]
    fn palette_addr(&self, word_offset: usize) -> usize {
        let mut off = word_offset & 0x1FF;
        if self.alt_palette_mode {
            off = ((off << 1) & 0x100)
                | ((off << 2) & 0x80)
                | (((!off) >> 2) & 0x40)
                | ((off >> 1) & 0x20)
                | (off & 0x1F);
        }
        off + usize::from(self.palbank & 3) * 0x200
    }

    fn compute_dips(&mut self) {
        let mut coinage = if self.config.dip_a != 0 { !self.config.dip_a } else { 0xFF };
        if self.config.free_play {
            // Standard Sega coinage Free Play = 0x00 / 0x0F nibble -> 0x00 sets both chutes to Free Play.
            coinage = 0x00;
        }
        let opts = if self.config.dip_b != 0 { !self.config.dip_b } else { self.default_dsw_b };
        self.dsw_coinage = coinage;
        self.dsw_options = opts;
    }

    fn read_player_port(&self, player: usize) -> u8 {
        let pad = self.input.pads[player];
        match self.input_kind {
            InputKind::Twinsqua => {
                if player == 0 {
                    self.dial_p1
                } else {
                    self.dial_p2
                }
            }
            InputKind::WwMarine => {
                if player == 1 {
                    return 0xFF;
                }
                let mut v = 0x3Fu8;
                if pad.has(ArcadePad::BTN1) {
                    v &= !0x01;
                }
                if pad.has(ArcadePad::BTN2) {
                    v &= !0x02;
                }
                if pad.has(ArcadePad::BTN3) {
                    v &= !0x04;
                }
                let mut wheel = 0x03u8;
                if pad.has(ArcadePad::LEFT) {
                    wheel &= !0x01;
                }
                if pad.has(ArcadePad::RIGHT) {
                    wheel &= !0x02;
                }
                wheel |= ((self.frame_counter & 1) as u8) * 3;
                v | (wheel << 6)
            }
            InputKind::SonicCar => {
                if player == 1 {
                    return 0xFF;
                }
                let mut v = 0xFFu8;
                if pad.has(ArcadePad::BTN1) {
                    v &= !0x01;
                }
                if pad.has(ArcadePad::BTN2) {
                    v &= !0x02;
                }
                if pad.has(ArcadePad::BTN4) {
                    v &= !0x08;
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
            InputKind::SonicFgt => {
                if player == 1 {
                    return 0xFF;
                }
                let mut v = 0xFFu8;
                if pad.has(ArcadePad::BTN1) {
                    v &= !0x01;
                }
                if pad.has(ArcadePad::BTN2) {
                    v &= !0x02;
                }
                if pad.has(ArcadePad::BTN3) || pad.has(ArcadePad::UP) {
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
            InputKind::Standard | InputKind::Ooparts => {
                let mut v = 0xFFu8;
                if pad.has(ArcadePad::BTN1) {
                    v &= !0x01;
                }
                if pad.has(ArcadePad::BTN2) {
                    v &= !0x02;
                }
                if pad.has(ArcadePad::BTN3) && self.input_kind == InputKind::Standard {
                    v &= !0x04;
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
        }
    }

    fn read_service_port(&self) -> u8 {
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
        if self.input_kind == InputKind::SonicCar {
            if p1.has(ArcadePad::BTN3) || p1.has(ArcadePad::START) {
                v &= !0x10;
            }
        } else {
            if p1.has(ArcadePad::START) {
                v &= !0x10;
            }
            if p2.has(ArcadePad::START) {
                v &= !0x20;
            }
        }
        match self.input_kind {
            InputKind::Twinsqua => {
                if p1.has(ArcadePad::BTN1) || self.input.pointer.left {
                    v &= !0x40;
                }
                if p2.has(ArcadePad::BTN1) {
                    v &= !0x80;
                }
            }
            InputKind::Ooparts => {
                if p1.has(ArcadePad::BTN3) {
                    v &= !0x40;
                }
                if p2.has(ArcadePad::BTN3) {
                    v &= !0x80;
                }
            }
            _ => {}
        }
        v
    }

    fn read_io_port(&self, port: usize) -> u8 {
        match port {
            0 => self.read_player_port(0),
            1 => self.read_player_port(1),
            2 => {
                // Bit 6 = uPD7759 /BUSY (0 = busy, 1 = idle).
                let busy_pin = if self.has_upd && self.upd.busy() { 0x00 } else { 0x40 };
                0xBF | busy_pin
            }
            4 => self.read_service_port(),
            5 => self.dsw_coinage,
            6 => self.dsw_options,
            _ => 0xFF,
        }
    }

    fn write_io_reg(&mut self, reg: u32, data: u8) {
        let mut new_palbank: Option<u8> = None;
        let mut new_upd_bank: Option<u8> = None;
        let sound_banks = self.sound_banks;

        self.io.write(reg, data, |port, val| {
            if port == 7 {
                new_palbank = Some(val & 3);
                if sound_banks > 1 {
                    new_upd_bank = Some((val >> 2) & (sound_banks - 1));
                }
            }
        });

        if (reg & 0x3F) == 0x0E && self.has_upd {
            // CNT1 drives uPD7759 /RESET (active low).
            self.upd.set_reset((data & 0x02) == 0);
        }
        if let Some(pb) = new_palbank
            && pb != self.palbank
        {
            self.palbank = pb;
            self.recompute_palette_tables();
        }
        if let Some(ub) = new_upd_bank {
            self.upd_bank = ub;
        }
    }

    fn read_prot(&self) -> u8 {
        self.prot_read_buf | 0xF0
    }

    fn write_prot(&mut self, data: u8) {
        if self.prot_kind == ProtKind::TfrceacBootleg {
            return;
        }
        let table_idx = (self.prot_write_buf << 4) | (self.prot_read_buf & 0x0F);
        self.prot_write_buf = data & 0x0F;
        self.prot_read_buf = eval_protection(self.prot_kind, table_idx) & 0x0F;

        let new_sp = (data >> 2) & 3;
        let new_bg = data & 3;
        if new_sp != self.sp_palbase || new_bg != self.bg_palbase {
            self.sp_palbase = new_sp;
            self.bg_palbase = new_bg;
            self.recompute_palette_tables();
        }
    }

    fn write_control(&mut self, data: u8) {
        let d = data & 0x0F;
        self.enable_display = (d & 1) == 0;
        if (d & 2) == 0 {
            self.prot_write_buf = 0;
            self.prot_read_buf = 0;
        }
        let new_alt = (d & 4) == 0;
        if new_alt != self.alt_palette_mode {
            self.alt_palette_mode = new_alt;
            self.recompute_palette_tables();
        }
    }

    #[inline]
    fn psg_cycle_at(&self, m68k_at: u64) -> u64 {
        let delta = m68k_at.saturating_sub(self.line_m68k_start);
        self.line_psg_start + (delta * 2) / 5
    }

    #[inline]
    fn dma_read_word_from_mem(rom: &[u8], ram: &[u8], addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if a < 0x20_0000 {
            let idx = a as usize;
            let hi = rom.get(idx).copied().unwrap_or(0xFF);
            let lo = rom.get(idx + 1).copied().unwrap_or(0xFF);
            u16::from_be_bytes([hi, lo])
        } else if a >= 0xE0_0000 {
            let idx = (a & 0xFFFE) as usize;
            u16::from_be_bytes([ram[idx], ram[idx + 1]])
        } else {
            0xFFFF
        }
    }

    fn read_vdp_word(&mut self, offset: u32, at: u64) -> u16 {
        match offset & 0x1E {
            0x00 | 0x02 => self.vdp.read_data(),
            0x04 | 0x06 => {
                let h_ticks = at.saturating_sub(self.line_m68k_start).min(M68K_CYCLES_PER_LINE);
                self.vdp.read_control_at(h_ticks * 512 / M68K_CYCLES_PER_LINE)
            }
            0x08 | 0x0A | 0x0C | 0x0E => {
                let h_ticks = at.saturating_sub(self.line_m68k_start).min(M68K_CYCLES_PER_LINE);
                let h_byte = ((h_ticks * 256) / M68K_CYCLES_PER_LINE) as u8;
                self.vdp.read_hv(h_byte)
            }
            _ => 0xFFFF,
        }
    }

    fn write_vdp_word(&mut self, offset: u32, val: u16, at: u64) {
        match offset & 0x1E {
            0x00 | 0x02 => self.vdp.write_data(val),
            0x04 | 0x06 => {
                let rom = &self.rom;
                let ram = &self.ram;
                self.vdp.write_control(val, |dma_addr| {
                    Self::dma_read_word_from_mem(rom, ram, dma_addr)
                });
            }
            0x10 | 0x12 | 0x14 | 0x16 => {
                let t = self.psg_cycle_at(at);
                self.psg.write((val & 0xFF) as u8, t);
            }
            _ => {}
        }
    }

    fn update_dials(&mut self) {
        if self.input_kind != InputKind::Twinsqua {
            return;
        }
        let mut d1 = self.input.pointer.dx.round() as i32;
        if d1 == 0 {
            if self.input.pads[0].has(ArcadePad::LEFT) {
                d1 = -4;
            } else if self.input.pads[0].has(ArcadePad::RIGHT) {
                d1 = 4;
            }
        }
        self.dial_p1 = self.dial_p1.wrapping_add(d1 as u8);

        let mut d2 = 0i32;
        if self.input.pads[1].has(ArcadePad::LEFT) {
            d2 = -4;
        } else if self.input.pads[1].has(ArcadePad::RIGHT) {
            d2 = 4;
        }
        self.dial_p2 = self.dial_p2.wrapping_add(d2 as u8);
    }

    /// Renders active scanline `y` (`0..224`) using `self.vdp` and System C2's
    /// external palette RAM (distinguishing BG vs Sprite palette windows and
    /// shadow/highlight modifiers).
    fn render_c2_scanline(&mut self, y: usize, out_row: &mut [u8]) {
        let width = self.vdp.active_width();
        if !self.enable_display {
            for px in out_row[..width * 4].as_chunks_mut::<4>().0 {
                px.copy_from_slice(&[0, 0, 0, 255]);
            }
            return;
        }

        let backdrop = self.vdp.backdrop_pen();
        if !self.vdp.display_enabled() || y >= SCREEN_H {
            let bg_base = self.bg_pal_lookup[usize::from((backdrop >> 4) & 3)];
            let rgba = self.palette_rgba[bg_base | usize::from(backdrop & 0x0F)];
            for px in out_row[..width * 4].as_chunks_mut::<4>().0 {
                px.copy_from_slice(&rgba);
            }
            return;
        }

        let sh_enabled = (self.vdp.regs[12] & 0x08) != 0;
        let is_h40 = self.vdp.is_h40();

        let plane_w = match self.vdp.regs[16] & 0x03 {
            1 => 64usize,
            3 => 128,
            _ => 32,
        };
        let plane_h = match (self.vdp.regs[16] >> 4) & 0x03 {
            1 => 64usize,
            3 => 128,
            _ => 32,
        };

        let plane_a_base = usize::from(self.vdp.regs[2] & 0x38) << 10;
        let plane_b_base = usize::from(self.vdp.regs[4] & 0x07) << 13;
        let window_base = if is_h40 {
            usize::from(self.vdp.regs[3] & 0x3C) << 10
        } else {
            usize::from(self.vdp.regs[3] & 0x3E) << 10
        };
        let hscroll_base = usize::from(self.vdp.regs[13] & 0x3F) << 10;

        let hscroll_off = match self.vdp.regs[11] & 0x03 {
            0 => 0,
            2 => (y & !7) * 4,
            3 => y * 4,
            _ => (y & 7) * 4,
        };
        let hscroll_a = read_vram_u16(&self.vdp.vram, hscroll_base + hscroll_off) & 0x3FF;
        let hscroll_b = read_vram_u16(&self.vdp.vram, hscroll_base + hscroll_off + 2) & 0x3FF;
        let vscroll_2cell = (self.vdp.regs[11] & 0x04) != 0;

        let win_h_pos = usize::from(self.vdp.regs[17] & 0x1F) * 16;
        let win_h_right = (self.vdp.regs[17] & 0x80) != 0;
        let win_v_pos = usize::from(self.vdp.regs[18] & 0x1F) * 8;
        let win_v_down = (self.vdp.regs[18] & 0x80) != 0;
        let win_full_line = if win_v_down { y >= win_v_pos } else { y < win_v_pos };
        let win_cols = if is_h40 { 64usize } else { 32 };

        let mut pb_pen = [0u8; MAX_SCREEN_W];
        let mut pb_pri = [0u8; MAX_SCREEN_W];
        let mut pa_pen = [0u8; MAX_SCREEN_W];
        let mut pa_pri = [0u8; MAX_SCREEN_W];
        let mut sp_pen = [0u8; MAX_SCREEN_W];
        let mut sp_pri = [0u8; MAX_SCREEN_W];

        for x in 0..width {
            let col2 = (x >> 4).min(19);
            let vs_b = usize::from(if vscroll_2cell {
                self.vdp.vsram[col2 * 2 + 1]
            } else {
                self.vdp.vsram[1]
            });
            let vs_a = usize::from(if vscroll_2cell {
                self.vdp.vsram[col2 * 2]
            } else {
                self.vdp.vsram[0]
            });

            let bx = x.wrapping_sub(usize::from(hscroll_b)) & (plane_w * 8 - 1);
            let by = y.wrapping_add(vs_b) & (plane_h * 8 - 1);
            let (pen_b, pri_b) = sample_plane_vram(&self.vdp.vram, plane_b_base, plane_w, bx, by);
            pb_pen[x] = pen_b;
            pb_pri[x] = pri_b;

            let in_win = win_full_line || if win_h_right { x >= win_h_pos } else { x < win_h_pos };
            let (pen_a, pri_a) = if in_win {
                sample_plane_vram(&self.vdp.vram, window_base, win_cols, x, y)
            } else {
                let ax = x.wrapping_sub(usize::from(hscroll_a)) & (plane_w * 8 - 1);
                let ay = y.wrapping_add(vs_a) & (plane_h * 8 - 1);
                sample_plane_vram(&self.vdp.vram, plane_a_base, plane_w, ax, ay)
            };
            pa_pen[x] = pen_a;
            pa_pri[x] = pri_a;
        }

        // Sprites
        let sat_base = if is_h40 {
            usize::from(self.vdp.regs[5] & 0x7E) << 9
        } else {
            usize::from(self.vdp.regs[5] & 0x7F) << 9
        };
        let max_sprites = if is_h40 { 80usize } else { 64 };
        let max_per_line = if is_h40 { 20usize } else { 16 };
        let max_dots = if is_h40 { 320usize } else { 256 };

        let mut link = 0usize;
        let mut count = 0usize;
        let mut line_sprites = 0usize;
        let mut line_dots = 0usize;
        let mut masked = false;
        let mut seen_nonzero_x = false;

        while count < max_sprites {
            let entry_addr = sat_base + link * 8;
            let w0 = read_vram_u16(&self.vdp.vram, entry_addr);
            let w1 = read_vram_u16(&self.vdp.vram, entry_addr + 2);
            let w2 = read_vram_u16(&self.vdp.vram, entry_addr + 4);
            let w3 = read_vram_u16(&self.vdp.vram, entry_addr + 6);

            let sy = i32::from(w0 & 0x03FF) - 128;
            let h_cells = usize::from((w1 >> 8) & 3) + 1;
            let w_cells = usize::from((w1 >> 10) & 3) + 1;
            let next_link = usize::from(w1 & 0x7F);

            let sh = (h_cells * 8) as i32;
            let yi = y as i32;
            if yi >= sy && yi < sy + sh {
                if line_sprites >= max_per_line {
                    self.vdp.sprite_overflow = true;
                    break;
                }
                line_sprites += 1;

                let sx_raw = w3 & 0x01FF;
                if sx_raw == 0 {
                    if seen_nonzero_x {
                        masked = true;
                    }
                } else {
                    seen_nonzero_x = true;
                }

                if !masked {
                    let sx = i32::from(sx_raw) - 128;
                    let pri = ((w2 >> 15) & 1) as u8;
                    let pal = ((w2 >> 13) & 3) as u8;
                    let vflip = (w2 & 0x1000) != 0;
                    let hflip = (w2 & 0x0800) != 0;
                    let base_tile = usize::from(w2 & 0x07FF);

                    let local_y =
                        if vflip { (sh - 1 - (yi - sy)) as usize } else { (yi - sy) as usize };
                    let tile_row = local_y >> 3;
                    let py = local_y & 7;
                    let sw = w_cells * 8;

                    for lx in 0..sw {
                        if line_dots >= max_dots {
                            break;
                        }
                        line_dots += 1;
                        let screen_x = sx + lx as i32;
                        if screen_x < 0 || screen_x >= width as i32 {
                            continue;
                        }
                        let ux = screen_x as usize;
                        let fx = if hflip { sw - 1 - lx } else { lx };
                        let tile_col = fx >> 3;
                        let px = fx & 7;
                        let tile = (base_tile + tile_col * h_cells + tile_row) & 0x7FF;
                        let byte = self.vdp.vram[(tile * 32 + py * 4 + (px >> 1)) & 0xFFFF];
                        let pix = if (px & 1) == 0 { byte >> 4 } else { byte & 0x0F };
                        if pix != 0 {
                            if (sp_pen[ux] & 0x0F) != 0 {
                                self.vdp.sprite_collision = true;
                            } else {
                                sp_pen[ux] = (pal << 4) | pix;
                                sp_pri[ux] = pri;
                            }
                        }
                    }
                }
            }

            count += 1;
            if next_link == 0 || next_link >= max_sprites {
                break;
            }
            link = next_link;
        }

        // Composite BG/A/Sprite with C2 external palette bank split.
        for x in 0..width {
            let mut pen = backdrop;
            let mut is_sprite = false;
            let mut sh_state: i8 = if sh_enabled { -1 } else { 0 };

            if (pb_pen[x] & 0x0F) != 0 && pb_pri[x] == 0 {
                pen = pb_pen[x];
                is_sprite = false;
            }
            if (pa_pen[x] & 0x0F) != 0 && pa_pri[x] == 0 {
                pen = pa_pen[x];
                is_sprite = false;
            }
            if (sp_pen[x] & 0x0F) != 0 && sp_pri[x] == 0 {
                if sh_enabled && sp_pen[x] == 0x3E {
                    sh_state = (sh_state + 1).min(1);
                } else if sh_enabled && sp_pen[x] == 0x3F {
                    sh_state = (sh_state - 1).max(-1);
                } else {
                    pen = sp_pen[x];
                    is_sprite = true;
                    if sh_enabled && (sp_pen[x] & 0x0F) == 0x0E {
                        sh_state = 0;
                    }
                }
            }
            if (pb_pen[x] & 0x0F) != 0 && pb_pri[x] != 0 {
                pen = pb_pen[x];
                is_sprite = false;
                if sh_enabled {
                    sh_state = 0;
                }
            }
            if (pa_pen[x] & 0x0F) != 0 && pa_pri[x] != 0 {
                pen = pa_pen[x];
                is_sprite = false;
                if sh_enabled {
                    sh_state = 0;
                }
            }
            if (sp_pen[x] & 0x0F) != 0 && sp_pri[x] != 0 {
                if sh_enabled && sp_pen[x] == 0x3E {
                    sh_state = (sh_state + 1).min(1);
                } else if sh_enabled && sp_pen[x] == 0x3F {
                    sh_state = (sh_state - 1).max(-1);
                } else {
                    pen = sp_pen[x];
                    is_sprite = true;
                    if sh_enabled {
                        sh_state = 0;
                    }
                }
            }

            let pal_idx = usize::from((pen >> 4) & 3);
            let base =
                if is_sprite { self.sp_pal_lookup[pal_idx] } else { self.bg_pal_lookup[pal_idx] };
            let sh_off = if !is_sprite && sh_enabled {
                if sh_state < 0 {
                    0x800
                } else if sh_state > 0 {
                    0x1000
                } else {
                    0
                }
            } else {
                0
            };
            let color = self.palette_rgba[base | usize::from(pen & 0x0F) | sh_off];
            let o = x * 4;
            out_row[o..o + 4].copy_from_slice(&color);
        }
    }
}

#[inline]
fn read_vram_u16(vram: &[u8], addr: usize) -> u16 {
    let a = addr & 0xFFFE;
    u16::from_be_bytes([vram[a], vram[a + 1]])
}

#[inline]
fn sample_plane_vram(vram: &[u8], base: usize, width_tiles: usize, x: usize, y: usize) -> (u8, u8) {
    let tx = x >> 3;
    let ty = y >> 3;
    let entry = read_vram_u16(vram, base + (ty * width_tiles + tx) * 2);
    let pri = ((entry >> 15) & 1) as u8;
    let pal = ((entry >> 13) & 3) as u8;
    let vflip = (entry & 0x1000) != 0;
    let hflip = (entry & 0x0800) != 0;
    let tile = usize::from(entry & 0x07FF);
    let px = if hflip { 7 - (x & 7) } else { x & 7 };
    let py = if vflip { 7 - (y & 7) } else { y & 7 };
    let byte = vram[(tile * 32 + py * 4 + (px >> 1)) & 0xFFFF];
    let pix = if (px & 1) == 0 { byte >> 4 } else { byte & 0x0F };
    ((pal << 4) | pix, pri)
}

impl M68kBus for SysC2Board {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if a < 0x20_0000 {
            return self.rom.get(a as usize).copied().unwrap_or(0xFF);
        }
        if a >= 0xE0_0000 {
            return self.ram[(a & 0xFFFF) as usize];
        }
        if (a & 0xE7_00E0) == 0xC0_0000 {
            let w = self.read_vdp_word(a & 0x1E, at);
            return if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 };
        }
        if (a & 0xEC_0000) == 0x8C_0000 {
            let idx = self.palette_addr(((a >> 1) & 0x1FF) as usize);
            let w = self.palette_ram[idx];
            return if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 };
        }
        if (a & 0xEC_0100) == 0x84_0000 && (a & 1) != 0 {
            let reg = (a >> 1) & 0x0F;
            return self.io.read(reg, |p| self.read_io_port(p));
        }
        if (a & 0xEC_0100) == 0x84_0100 && (a & 1) != 0 {
            if self.prot_kind == ProtKind::IchirJBootleg && (a & 0x0F) == 0x09 {
                return 0xF5;
            }
            // BUSY (bit 7) holds for 32 x 6 YM clocks (XL2 / 7) after a data write, 224 68000 cycles
            // (MAME ymfm `ymfm_set_busy_end`), counted on the CPU's clock.
            let busy = if at < self.ym_busy_until { 0x80 } else { 0 };
            return (self.ym.read_port(((a >> 1) & 3) as u8) & 0x7F) | busy;
        }
        if (a & 0xEC_0200) == 0x80_0000 && (a & 1) != 0 {
            return self.read_prot();
        }
        0xFF
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if a < 0x20_0000 {
            let idx = a as usize;
            let hi = self.rom.get(idx).copied().unwrap_or(0xFF);
            let lo = self.rom.get(idx + 1).copied().unwrap_or(0xFF);
            return u16::from_be_bytes([hi, lo]);
        }
        if a >= 0xE0_0000 {
            let idx = (a & 0xFFFE) as usize;
            return u16::from_be_bytes([self.ram[idx], self.ram[idx + 1]]);
        }
        if (a & 0xE7_00E0) == 0xC0_0000 {
            return self.read_vdp_word(a & 0x1E, at);
        }
        if (a & 0xEC_0000) == 0x8C_0000 {
            let idx = self.palette_addr(((a >> 1) & 0x1FF) as usize);
            return self.palette_ram[idx];
        }
        if self.prot_kind == ProtKind::IchirJBootleg && (a & 0xEC_010E) == 0x84_0108 {
            return 0x00F5;
        }
        let lo = self.read_byte(a | 1, at);
        0xFF00 | u16::from(lo)
    }

    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        let a = addr & 0x00FF_FFFF;
        if a >= 0xE0_0000 {
            self.ram[(a & 0xFFFF) as usize] = val;
            return;
        }
        if (a & 0xE7_00E0) == 0xC0_0000 {
            let off = a & 0x1F;
            if (0x10..=0x17).contains(&off) && (off & 1) != 0 {
                let t = self.psg_cycle_at(at);
                self.psg.write(val, t);
            } else {
                let w = (u16::from(val) << 8) | u16::from(val);
                self.write_vdp_word(off & 0x1E, w, at);
            }
            return;
        }
        if (a & 0xEC_0000) == 0x8C_0000 {
            let idx = self.palette_addr(((a >> 1) & 0x1FF) as usize);
            if (a & 1) == 0 {
                self.palette_ram[idx] = (self.palette_ram[idx] & 0x00FF) | (u16::from(val) << 8);
            } else {
                self.palette_ram[idx] = (self.palette_ram[idx] & 0xFF00) | u16::from(val);
            }
            self.update_palette_entry(idx);
            return;
        }
        if (a & 1) == 0 {
            return;
        }
        if (a & 0xEC_0200) == 0x80_0000 {
            self.write_prot(val);
        } else if (a & 0xEC_0200) == 0x80_0200 {
            self.write_control(val);
        } else if (a & 0xEC_0100) == 0x84_0000 {
            let reg = (a >> 1) & 0x0F;
            self.write_io_reg(reg, val);
        } else if (a & 0xEC_0100) == 0x84_0100 {
            if a & 2 != 0 {
                self.ym_busy_until = at + 192 * 7 / 6;
            }
            self.ym.write_port(((a >> 1) & 3) as u8, val);
        } else if (a & 0xEC_0100) == 0x88_0000 && self.has_upd {
            let bank_start = usize::from(self.upd_bank) * 0x20000;
            let end = (bank_start + 0x20000).min(self.upd_rom.len());
            if bank_start < end {
                self.upd.start_phrase(val, &self.upd_rom[bank_start..end]);
            }
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        let a = addr & 0x00FF_FFFE;
        if a >= 0xE0_0000 {
            let idx = (a & 0xFFFE) as usize;
            self.ram[idx] = (val >> 8) as u8;
            self.ram[idx + 1] = val as u8;
            return;
        }
        if (a & 0xE7_00E0) == 0xC0_0000 {
            self.write_vdp_word(a & 0x1E, val, at);
            return;
        }
        if (a & 0xEC_0000) == 0x8C_0000 {
            let idx = self.palette_addr(((a >> 1) & 0x1FF) as usize);
            self.palette_ram[idx] = val;
            self.update_palette_entry(idx);
            return;
        }
        self.write_byte(a | 1, (val & 0xFF) as u8, at);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.ipl_sampled(at.saturating_sub(4), at)
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        if self.vint_irq_latch && sample > self.vint_at {
            6
        } else if self.vdp.hint_pending && self.vdp.hint_enabled() && sample > self.hint_at {
            4
        } else if self.ym.timer_flag() {
            2
        } else {
            0
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.ipl(at) != 0 {
            at
        } else if self.vint_irq_latch || self.vdp.hint_pending {
            (self.vint_at.min(self.hint_at) + 5).max(at)
        } else {
            u64::MAX
        }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        match level {
            6 => {
                self.vint_irq_latch = false;
            }
            4 => {
                self.vdp.hint_pending = false;
            }
            _ => {}
        }
        None
    }

    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        a < 0xE0_0000
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        !(0x20_0000..0xE0_0000).contains(&a)
    }
}

/// Sega System C / C2 arcade board driver.
pub struct SysC2Driver {
    rom_desc: &'static RomSetDesc,
    cpu: M68k,
    board: SysC2Board,
    framebuffer: Vec<u8>,
    last_width: usize,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    upd_buf: Vec<i16>,
    psg_total_cycles: u64,
    ym_xl2_accum: u64,
    upd_clock_accum: u64,
}

impl SysC2Driver {
    fn reset_inner(&mut self, clear_nvram: bool) {
        if clear_nvram {
            // MAME DEFAULT_ALL_1: borencha requires 0xFF initial NVRAM.
            self.board.ram.fill(0xFF);
        }
        self.board.palette_ram.fill(0);
        self.board.rebuild_all_palette_rgba();
        self.board.vdp.reset();
        self.board.io.reset();
        self.board.ym.reset();
        self.board.psg = Psg::new(PsgKind::Sega);
        self.board.upd.reset();
        self.board.upd.set_reset(false);
        self.board.enable_display = true;
        self.board.alt_palette_mode = false;
        self.board.palbank = 0;
        self.board.bg_palbase = 0;
        self.board.sp_palbase = 0;
        self.board.recompute_palette_tables();
        self.board.upd_bank = 0;
        self.board.prot_write_buf = 0;
        self.board.prot_read_buf = 0;
        self.board.vint_irq_latch = false;
        self.board.line_m68k_start = 0;
        self.board.line_psg_start = 0;
        self.board.dial_p1 = 0;
        self.board.dial_p2 = 0;
        self.board.frame_counter = 0;
        self.board.compute_dips();

        self.cpu = M68k::new();
        crate::m68k::reset(&mut self.cpu, &mut self.board);

        self.framebuffer.fill(0);
        self.last_width = MAX_SCREEN_W;
        self.mixer.reset();
        self.psg_total_cycles = 0;
        self.ym_xl2_accum = 0;
        self.upd_clock_accum = 0;
    }
}

impl ArcadeDriver for SysC2Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_desc
    }

    fn hardware_summary(&self) -> String {
        let board_name = if self.board.has_upd { "Sega System C2" } else { "Sega System C" };
        let upd_str = if self.board.has_upd { " + uPD7759" } else { "" };
        format!(
            "{board_name} (68000 @ 8.95 MHz, 315-5313 VDP, YM3438 + SN76489{upd_str}) - {}",
            self.rom_desc.shortname
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.input = *input;
        self.board.frame_counter = self.board.frame_counter.wrapping_add(1);
        self.board.update_dials();

        self.board.psg.clear();
        self.ym_buf.clear();
        self.upd_buf.clear();

        let speed_pct = u64::from(self.board.config.cpu_speed_percent.clamp(25, 400));
        let cycles_per_line = (M68K_CYCLES_PER_LINE * speed_pct / 100).max(100);
        let mut width = self.board.vdp.active_width();
        self.last_width = width;
        let expected_fb_len = width * SCREEN_H * 4;
        if self.framebuffer.len() != expected_fb_len {
            self.framebuffer.resize(expected_fb_len, 0);
        }

        let lines = u64::from(SCANLINES_PER_FRAME);
        let (start, end) = crate::frame::bounds(self.cpu.cycles(), cycles_per_line * lines);
        // The VDP raises its line interrupt 32 of its clock / 4 ticks (128 XL2 clocks, 21.3 68000
        // cycles) after the line starts (MAME 315_5313.cpp, `m_irq4_on_timer`).
        const IRQ_DELAY: u64 = 22;

        // A frame starts at VBLANK, line 224 (`crate::frame`).
        for i in 0..SCANLINES_PER_FRAME {
            let line = (224 + i) % SCANLINES_PER_FRAME;
            let base = u64::from(i) * cycles_per_line;
            let hint_before = self.board.vdp.hint_pending;
            // The VDP's scanline timer first runs at line 0: the power-on frame's blank is idle.
            if start >= 0 || line < 224 {
                self.board.vdp.begin_scanline(line);
            }
            let hint_now = self.board.vdp.hint_pending && !hint_before;
            if hint_now {
                self.board.vdp.hint_pending = false;
            }

            self.board.line_m68k_start = crate::frame::at(start, base);
            self.board.line_psg_start = self.psg_total_cycles;
            if line == 224 && start >= 0 {
                // IPL 6 is the VDP's Z80 interrupt line, which it raises as line 224 starts (MAME
                // segac2.cpp `vdp_sndirqline_callback_c2`, 315_5313.cpp `m_z80irq_scanline`).
                self.board.vint_irq_latch = true;
                self.board.vint_at = start as u64;
                self.cpu.invalidate_irq_cache();
            }
            let irq_at = crate::frame::at(start, base + IRQ_DELAY);
            crate::trace::run_m68k(&mut self.cpu, &mut self.board, irq_at, |_| true);
            if hint_now {
                self.board.vdp.hint_pending = true;
                self.board.hint_at = irq_at;
            }
            self.cpu.invalidate_irq_cache();
            let target = if i + 1 == SCANLINES_PER_FRAME {
                end
            } else {
                crate::frame::at(start, base + cycles_per_line)
            };
            crate::trace::run_m68k(&mut self.cpu, &mut self.board, target, |_| true);

            // Step YM3438 FM synth + timers (exact rational XL2 clock ratio).
            self.ym_xl2_accum += XL2_TICKS_PER_LINE;
            while self.ym_xl2_accum >= YM_XL2_PER_SAMPLE {
                self.ym_xl2_accum -= YM_XL2_PER_SAMPLE;
                let (l, _r) = self.board.ym.step_sample_stereo();
                if render_audio {
                    // System C/C2 routes YM3438 left channel to mono speaker.
                    self.ym_buf.push(l);
                }
            }

            // Step uPD7759 ADPCM synth on C2 boards (3 sub-steps/line ~= 47 kHz).
            if self.board.has_upd {
                let bank_start = usize::from(self.board.upd_bank) * 0x20000;
                let end = (bank_start + 0x20000).min(self.board.upd_rom.len());
                let slice =
                    if bank_start < end { &self.board.upd_rom[bank_start..end] } else { &[][..] };
                for _ in 0..3 {
                    self.upd_clock_accum += (XL1_UPD_HZ * XL2_TICKS_PER_LINE) / 3;
                    let clocks = (self.upd_clock_accum / XL2_HZ) as u32;
                    self.upd_clock_accum %= XL2_HZ;
                    let s = self.board.upd.step_clocks(clocks, slice);
                    if render_audio {
                        self.upd_buf.push(s);
                    }
                }
            }

            if render_video && (line as usize) < SCREEN_H {
                let cur_w = self.board.vdp.active_width();
                if cur_w != width {
                    width = cur_w;
                    self.last_width = width;
                    self.framebuffer.resize(width * SCREEN_H * 4, 0);
                }
                let row_off = (line as usize) * width * 4;
                self.board.render_c2_scanline(
                    line as usize,
                    &mut self.framebuffer[row_off..row_off + width * 4],
                );
            }

            self.psg_total_cycles += PSG_CYCLES_PER_LINE;
        }

        self.board.psg.run_to(self.psg_total_cycles);

        if render_audio {
            self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO_FRAME);
            self.mixer.mix_resampled_mono(&self.ym_buf, 160);
            self.mixer.mix_resampled_stereo(self.board.psg.samples(), 110);
            if self.board.has_upd {
                self.mixer.mix_resampled_mono(&self.upd_buf, 140);
            }
            self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.reset_inner(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.last_width as u32,
            height: SCREEN_H as u32,
            rgba: &self.framebuffer,
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.board.config = *config;
        self.board.compute_dips();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SYSC", 1, |io, _| {
            self.cpu.state(io);
            self.board.ram.state(io);
            self.board.palette_ram.state(io);
            self.board.vdp.state(io);
            self.board.io.state(io);
            self.board.ym.state(io);
            self.board.psg.state(io);
            self.board.upd.state(io);
            self.board.enable_display.state(io);
            self.board.alt_palette_mode.state(io);
            self.board.palbank.state(io);
            self.board.bg_palbase.state(io);
            self.board.sp_palbase.state(io);
            self.board.upd_bank.state(io);
            self.board.prot_write_buf.state(io);
            self.board.prot_read_buf.state(io);
            self.board.vint_irq_latch.state(io);
            self.board.line_m68k_start.state(io);
            self.board.line_psg_start.state(io);
            self.board.dial_p1.state(io);
            self.board.dial_p2.state(io);
            self.board.frame_counter.state(io);
            self.psg_total_cycles.state(io);
            self.ym_xl2_accum.state(io);
            self.upd_clock_accum.state(io);
            self.mixer.state(io);
            if io.loading() {
                self.board.recompute_palette_tables();
                self.board.rebuild_all_palette_rgba();
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.board.ram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(self.board.ram.len());
        self.board.ram[..n].copy_from_slice(&data[..n]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.ram)
    }
}

/// Creates a Sega System C / C2 board driver from pre-unpacked ROM regions.
fn create_c2_from_regions(
    desc: &'static RomSetDesc,
    regions: &std::collections::BTreeMap<String, Vec<u8>>,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let shortname = desc.shortname;
    let meta = find_game_meta(shortname);

    let rom = regions
        .get("maincpu")
        .cloned()
        .ok_or_else(|| format!("sega_c2: missing maincpu region for '{shortname}'"))?;
    let upd_rom = regions.get("upd").cloned().unwrap_or_default();

    let machine = meta.map_or("segac2", |m| m.machine);
    let input_tag = meta.map_or("columns", |m| m.input);
    let init = meta.map_or("init_noprot", |m| m.init);

    let has_upd = machine != "segac";
    let sound_banks = (upd_rom.len() / 0x20000) as u8;

    let prot_kind = match init {
        "init_columns" => ProtKind::Columns,
        "init_columns2" => ProtKind::Columns2,
        "init_tfrceac" => ProtKind::Tfrceac,
        "init_tfrceacb" => ProtKind::TfrceacBootleg,
        "init_borench" => ProtKind::Borench,
        "init_twinsqua" => ProtKind::Twinsqua,
        "init_ribbit" => ProtKind::Ribbit,
        "init_puyo" => ProtKind::Puyo,
        "init_tantr" => ProtKind::Tantr,
        "init_tantrkor" => ProtKind::TantrKor,
        "init_potopoto" => ProtKind::PotoPoto,
        "init_stkclmns" => ProtKind::StkClmns,
        "init_stkclmnj" => ProtKind::StkClmnJ,
        "init_ichir" => ProtKind::Ichir,
        "init_ichirk" => ProtKind::IchirK,
        "init_ichirj" => ProtKind::IchirJ,
        "init_ichirjbl" => ProtKind::IchirJBootleg,
        "init_puyopuy2" => ProtKind::PuyoPuy2,
        "init_zunkyou" => ProtKind::Zunkyou,
        _ => ProtKind::None,
    };

    let input_kind = match input_tag {
        "twinsqua" => InputKind::Twinsqua,
        "ooparts" => InputKind::Ooparts,
        "wwmarine" => InputKind::WwMarine,
        "soniccar" => InputKind::SonicCar,
        "sonicfgt" => InputKind::SonicFgt,
        _ => InputKind::Standard,
    };

    let default_dsw_b = match input_tag {
        "columns" | "columns2" | "borench" | "tfrceac" | "twinsqua" | "puyo" | "potopoto"
        | "puyopuy2" | "ribbitj" => 0xFD, // demo sound ON (bit 1 = 0)
        "columnsu" => 0xF9,                       // demo sound ON + BGM #2
        "ribbit" => 0xF5,                         // demo sound ON + 3 lives
        "stkclmns" => 0xFB,                       // demo sound ON (bit 2 = 0)
        "zunkyou" => 0xEF,                        // demo sound ON (bit 4 = 0)
        "ichir" | "headonch" | "ooparts" => 0xFE, // demo sound ON (bit 0 = 0)
        "bloxeedc" | "bloxeedu" => 0x77, // demo sound ON (bit 3 = 0), normal speed (bit 7 = 0)
        _ => 0xFF,
    };

    let mut io = Io315_5296::new();
    if machine == "tfrceacjpb" {
        io.dir_override = 0x0F;
    }

    let mut board = SysC2Board {
        rom,
        upd_rom,
        has_upd,
        sound_banks,
        prot_kind,
        input_kind,
        default_dsw_b,
        ram: vec![0xFF; 0x10000],
        palette_ram: vec![0; 0x800],
        palette_rgba: vec![[0, 0, 0, 255]; 0x1800],
        vdp: Vdp315_5313::new(),
        io,
        ym: Ym2612::with_variant(ChipVariant::Ym3438),
        psg: Psg::new(PsgKind::Sega),
        upd: Upd7759::new(UpdMode::Standalone),
        enable_display: true,
        alt_palette_mode: false,
        palbank: 0,
        bg_palbase: 0,
        sp_palbase: 0,
        bg_pal_lookup: [0x00, 0x10, 0x20, 0x30],
        sp_pal_lookup: [0x100, 0x110, 0x120, 0x130],
        upd_bank: 0,
        prot_write_buf: 0,
        prot_read_buf: 0,
        vint_irq_latch: false,
        vint_at: 0,
        hint_at: 0,
        ym_busy_until: 0,
        line_m68k_start: 0,
        line_psg_start: 0,
        dial_p1: 0,
        dial_p2: 0,
        frame_counter: 0,
        config: *config,
        input: FrameInput::default(),
        dsw_coinage: 0xFF,
        dsw_options: default_dsw_b,
    };
    board.recompute_palette_tables();
    board.compute_dips();

    let mut drv = SysC2Driver {
        rom_desc: desc,
        cpu: M68k::new(),
        board,
        framebuffer: vec![0; MAX_SCREEN_W * SCREEN_H * 4],
        last_width: MAX_SCREEN_W,
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        ym_buf: Vec::with_capacity(1024),
        upd_buf: Vec::with_capacity(1024),
        psg_total_cycles: 0,
        ym_xl2_accum: 0,
        upd_clock_accum: 0,
    };
    drv.reset_inner(true);
    Ok(Box::new(drv))
}

/// Creates a Sega System C / System C2 board driver for the loaded ROM set.
pub fn create_c2(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let desc = rom_set.desc;
    let layout = find_rom_layout(desc.shortname);
    let regions = unpack_set_roms(rom_set, layout);
    create_c2_from_regions(desc, &regions, config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sega16::manifests_s1c2::ROM_SETS;
    use std::collections::BTreeMap;

    fn synthetic_c2_driver(shortname: &str, code_words: &[u16]) -> Box<dyn ArcadeDriver> {
        let desc =
            ROM_SETS.iter().copied().find(|s| s.shortname == shortname).expect("manifest present");
        let mut rom = vec![0u8; 0x20000];
        // Initial SSP = 0x00E0F000, Initial PC = 0x00000200
        rom[0..4].copy_from_slice(&0x00E0_F000u32.to_be_bytes());
        rom[4..8].copy_from_slice(&0x0000_0200u32.to_be_bytes());
        // Autovector 26/28/30 -> 0x00000400 (RTE = 0x4E73)
        for vec_idx in 25..=31usize {
            rom[vec_idx * 4..vec_idx * 4 + 4].copy_from_slice(&0x0000_0400u32.to_be_bytes());
        }
        rom[0x400..0x402].copy_from_slice(&0x4E73u16.to_be_bytes());

        for (i, &w) in code_words.iter().enumerate() {
            let off = 0x200 + i * 2;
            rom[off..off + 2].copy_from_slice(&w.to_be_bytes());
        }

        let mut regions = BTreeMap::new();
        regions.insert("maincpu".to_string(), rom);
        create_c2_from_regions(desc, &regions, &DriverConfig::default()).expect("create_c2")
    }

    #[test]
    fn protection_equations_match_known_vectors() {
        // Verify distinct protection chips produce deterministic 4-bit outputs.
        assert_eq!(eval_protection(ProtKind::None, 0x5A), 0);
        let c0 = eval_protection(ProtKind::Columns, 0x00);
        let p0 = eval_protection(ProtKind::Puyo, 0x00);
        let p2 = eval_protection(ProtKind::PuyoPuy2, 0x00);
        assert!(c0 < 16 && p0 < 16 && p2 < 16);
        // 317-0221: bit 3 is (I0 & !I4) ^ (!I2 & !I6) (MAME segac2.cpp `prot_func_zunkyou`).
        assert_eq!(eval_protection(ProtKind::Zunkyou, 0x00), 0x0A);
        assert_eq!(eval_protection(ProtKind::Zunkyou, 0x04), 0x06);
        assert_ne!(
            (0..=255u8).map(|x| eval_protection(ProtKind::Columns, x)).collect::<Vec<_>>(),
            (0..=255u8).map(|x| eval_protection(ProtKind::Puyo, x)).collect::<Vec<_>>()
        );
    }

    #[test]
    fn sysc2_palette_decode_and_vdp_step_savestate() {
        // 68000 program:
        //   MOVE.W #$8140, ($C00004).L   ; enable display
        //   MOVE.W #$8701, ($C00004).L   ; backdrop pen 1
        //   MOVE.W #$8C81, ($C00004).L   ; H40 (320px)
        //   MOVE.W #$100F, ($8C0002).L   ; external palette[1] = full red (r=31, g=0, b=0)
        //   MOVE.B #$80, ($C00011).L     ; PSG tone 0 lo
        //   MOVE.B #$04, ($C00011).L     ; PSG tone 0 hi
        //   MOVE.B #$90, ($C00011).L     ; PSG ch0 vol max
        //   MOVE.W #$1234, ($E00000).L   ; write work RAM marker
        //   BRA.S -2
        let prog: &[u16] = &[
            0x33FC, 0x8140, 0x00C0, 0x0004, 0x33FC, 0x8701, 0x00C0, 0x0004, 0x33FC, 0x8C81, 0x00C0,
            0x0004, 0x33FC, 0x100F, 0x008C, 0x0002, 0x13FC, 0x0080, 0x00C0, 0x0011, 0x13FC, 0x0004,
            0x00C0, 0x0011, 0x13FC, 0x0090, 0x00C0, 0x0011, 0x33FC, 0x1234, 0x00E0, 0x0000, 0x60FE,
        ];
        let mut drv = synthetic_c2_driver("columns", prog);
        let input = FrameInput::default();
        drv.step_frame(&input, true, true);

        let ram = drv.system_ram().expect("ram");
        assert_eq!(&ram[0..2], &[0x12, 0x34]);

        let vf = drv.video_frame();
        assert_eq!((vf.width, vf.height), (320, 224));
        assert_eq!(
            &vf.rgba[0..4],
            &[255, 0, 0, 255],
            "external palette backdrop should be pure red"
        );
        assert!(drv.audio_samples().iter().any(|&s| s != 0), "PSG should produce audio");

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
