//! Konami TMNT / M.I.A. / Cue Brick arcade board driver (`tmnt.cpp`, `BSD-3-Clause`).
//!
//! Hardware summary:
//! - Main CPU: Motorola 68000 @ 8 MHz (`24 MHz / 3`)
//! - Sound CPU: Z80 @ `3.579545` MHz (`tmnt`, `mia`; `cuebrick` drives `YM2151` directly on 68000)
//! - Video: `K052109` 3-layer scrolling tilemap + `K051960` 128-sprite generator (`K051960_PLANEORDER_MIA`)
//!   + 1024-entry xBGR555 big-endian palette (odd-byte mapped)
//! - Audio: `YM2151` + `K007232` (`mia`, `tmnt`) + `uPD7759` speech + YM3014 title theme DAC (`tmnt`)
//! - Inputs: Full 4-player arcade controls (`tmnt`), 2-player variants (`tmht2p`, `tmnt2pj`, `mia`, `cuebrick`)

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use cab_sched::levels::{K007232, UPD7759, YM2151, route};
use forge_konami_snd::K007232;
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};
use forge_upd7759::{Mode as UpdMode, Upd7759};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    K052109_AUDIO_FRAMES, K052109_TOTAL_LINES, K052109_VBLANK_LINE, new_k052109, new_mixer,
    pack_konami_player,
};
use crate::konami::chips::k051960::K051960Sprite;
use crate::konami::chips::k052109::K052109Tile;
use crate::konami::chips::{
    GfxBank, K051960, K052109, KonamiPalFormat, KonamiPalette, KonamiSurface,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "konami_tmnt";

const M68K_CLOCK_HZ: f64 = 24_000_000.0 / 3.0;
const Z80_CLOCK_HZ: f64 = 3_579_545.0;
const M68K_CYCLES_PER_LINE: u64 =
    ((M68K_CLOCK_HZ / (6_000_000.0 / (384.0 * 264.0))) / 264.0) as u64;
const Z80_CYCLES_PER_LINE: u64 = ((Z80_CLOCK_HZ / (6_000_000.0 / (384.0 * 264.0))) / 264.0) as u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TmntVariant {
    Tmnt,
    Mia,
    Cuebrick,
}

/// Converts Konami Twin16/MIA/TMNT chunky 4bpp graphics ROMs into `K052109`/`K051960` planar layout.
fn chunky_to_planar(rom: &mut [u8]) {
    for chunk in rom.as_chunks_mut::<4>().0 {
        let data = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        let mut out = 0u32;
        const BITS: [u32; 32] = [
            31, 27, 23, 19, 15, 11, 7, 3, 30, 26, 22, 18, 14, 10, 6, 2, 29, 25, 21, 17, 13, 9, 5,
            1, 28, 24, 20, 16, 12, 8, 4, 0,
        ];
        for (dst_idx, &src_bit) in BITS.iter().enumerate() {
            if ((data >> src_bit) & 1) != 0 {
                out |= 1u32 << (31 - dst_idx);
            }
        }
        chunk.copy_from_slice(&out.to_le_bytes());
    }
}

/// Unscrambles MIA `K051960` sprite ROM address lines (derived from MAME `tmnt.cpp`, `BSD-3-Clause`).
fn unscramble_mia_sprites(rom: &mut [u8]) {
    let len = rom.len() / 4;
    if len == 0 {
        return;
    }
    let orig = rom.to_vec();
    for a in 0..len {
        let mut b = a & 0x3FF00;
        let bits = |n: usize| (a >> n) & 1;
        let low = if (a & 0x3C000) == 0x3C000 {
            (bits(7) << 7)
                | (bits(6) << 6)
                | (bits(4) << 5)
                | (bits(2) << 4)
                | (bits(1) << 3)
                | (bits(0) << 2)
                | (bits(5) << 1)
                | bits(3)
        } else {
            (bits(6) << 7)
                | (bits(4) << 6)
                | (bits(2) << 5)
                | (bits(1) << 4)
                | (bits(0) << 3)
                | (bits(7) << 2)
                | (bits(5) << 1)
                | bits(3)
        };
        b |= low;
        if b < len {
            rom[a * 4..a * 4 + 4].copy_from_slice(&orig[b * 4..b * 4 + 4]);
        }
    }
}

/// Unscrambles TMNT `K051960` sprite ROM address lines via PROM `963a30.g7`
/// (derived from MAME `tmnt.cpp`, `BSD-3-Clause`).
fn unscramble_tmnt_sprites(rom: &mut [u8], prom: &[u8]) {
    const BIT_PICK: [[usize; 8]; 10] = [
        [3, 3, 3, 3, 3, 3, 3, 3],
        [0, 0, 5, 5, 5, 5, 5, 5],
        [1, 1, 0, 0, 0, 7, 7, 7],
        [2, 2, 1, 1, 1, 0, 0, 9],
        [4, 4, 2, 2, 2, 1, 1, 0],
        [5, 6, 4, 4, 4, 2, 2, 1],
        [6, 5, 6, 6, 6, 4, 4, 2],
        [7, 7, 7, 7, 8, 6, 6, 4],
        [8, 8, 8, 8, 7, 8, 8, 6],
        [9, 9, 9, 9, 9, 9, 9, 8],
    ];
    let len = rom.len() / 4;
    if len == 0 || prom.is_empty() {
        return;
    }
    let orig = rom.to_vec();
    for a in 0..len {
        let entry = usize::from(prom[((a & 0x7F800) >> 11) % prom.len()] & 7);
        let mut b = a & 0x7FC00;
        for (i, row) in BIT_PICK.iter().enumerate() {
            let src_bit = row[entry];
            if ((a >> src_bit) & 1) != 0 {
                b |= 1usize << i;
            }
        }
        if b < len {
            rom[a * 4..a * 4 + 4].copy_from_slice(&orig[b * 4..b * 4 + 4]);
        }
    }
}

/// Decodes a 13-bit Yamaha YM3014 floating-point PCM sample (`val >> 3`) to signed 16-bit PCM.
#[inline]
fn decode_ym3014_fp(raw16: u16) -> i16 {
    let fp = (raw16 >> 3) & 0x1FFF;
    let exp = ((fp >> 10) & 7) as u32;
    let mant = i32::from(fp & 0x3FF) - 0x200;
    let shifted = if exp == 0 { mant } else { mant << (exp - 1) };
    (shifted << 1).clamp(-32768, 32767) as i16
}

struct TmntState {
    variant: TmntVariant,
    is_2p: bool,
    // ROMs & decoded graphics
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    k052109_rom: Vec<u8>,
    k051960_rom: Vec<u8>,
    k007232_rom: Vec<u8>,
    upd_rom: Vec<u8>,
    title_pcm: Vec<i16>,
    tiles_gfx: GfxBank,
    sprites_gfx: GfxBank,
    // RAM
    ram_low: Vec<u8>,  // 0x040000..0x043fff (mia, cuebrick)
    ram_main: Vec<u8>, // 0x060000..0x063fff
    z80_ram: Vec<u8>,  // 0x8000..0x87ff
    cuebrick_nvram: Vec<u8>,
    cuebrick_nvbank: u8,
    // Custom ASICs & audio
    k052109: K052109,
    k051960: K051960,
    palette: KonamiPalette,
    ym2151: Ym2151,
    k007232: K007232,
    upd7759: Upd7759,
    // Control & latches
    priority: u8,
    soundlatch: u8,
    tmnt_sres: u8,
    last_0a0000: u8,
    irq5_mask: bool,
    irq5_pending: bool,
    z80_irq_pending: bool,
    // Title music player state (20 kHz sample index, fixed-point phase)
    title_playing: bool,
    title_pos_q16: u64,
    // Config / live input
    input: FrameInput,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
    cpu_speed_pct: u32,
}

impl TmntState {
    fn tile_cb(&self, layer: usize, bank: u8, raw_code: usize, color: u8) -> K052109Tile {
        let base = match layer {
            0 => 0usize,
            1 => 32usize,
            _ => 40usize,
        };
        let c = usize::from(color);
        let b = usize::from(bank);
        match self.variant {
            TmntVariant::Tmnt => {
                let code = raw_code
                    | ((c & 0x03) << 8)
                    | ((c & 0x10) << 6)
                    | ((c & 0x0C) << 9)
                    | (b << 13);
                K052109Tile { code, color: base + ((c & 0xE0) >> 5), flip_x: false, category: 0 }
            }
            TmntVariant::Mia => {
                let flip_x = (color & 0x04) != 0;
                if layer == 0 {
                    let code = raw_code | ((c & 0x01) << 8);
                    let col = base + ((c & 0x80) >> 5) + ((c & 0x10) >> 1);
                    K052109Tile { code, color: col, flip_x, category: 0 }
                } else {
                    let code = raw_code | ((c & 0x01) << 8) | ((c & 0x18) << 6) | (b << 11);
                    let col = base + ((c & 0xE0) >> 5);
                    K052109Tile { code, color: col, flip_x, category: 0 }
                }
            }
            TmntVariant::Cuebrick => {
                if !self.k052109.rmrd_line && layer == 0 {
                    let code = raw_code | ((c & 0x01) << 8);
                    let col = base + ((c & 0x0E) >> 1);
                    K052109Tile { code, color: col, flip_x: false, category: 0 }
                } else {
                    let code = raw_code | ((c & 0x0F) << 8);
                    let col = base + ((c & 0xE0) >> 5);
                    K052109Tile { code, color: col, flip_x: false, category: 0 }
                }
            }
        }
    }

    fn sprite_cb(&self, raw_code: usize, raw_color: u8, default_shadow: bool) -> K051960Sprite {
        let code = match self.variant {
            TmntVariant::Tmnt => raw_code | (usize::from(raw_color & 0x10) << 9),
            TmntVariant::Mia | TmntVariant::Cuebrick => raw_code,
        };
        K051960Sprite {
            code,
            color: 16 + usize::from(raw_color & 0x0F),
            priority: 0,
            shadow: default_shadow,
        }
    }

    fn read_coins(&self) -> u8 {
        let mut v = 0xFFu8;
        match self.variant {
            TmntVariant::Tmnt => {
                if self.is_2p {
                    if self.input.pads[0].has(ArcadePad::COIN) {
                        v &= !0x01;
                    }
                    if self.input.pads[1].has(ArcadePad::COIN) {
                        v &= !0x02;
                    }
                    if self.input.pads[0].has(ArcadePad::SERVICE) {
                        v &= !0x10;
                    }
                    if self.input.pads[1].has(ArcadePad::SERVICE) {
                        v &= !0x20;
                    }
                } else {
                    for (p, pad) in self.input.pads.iter().enumerate() {
                        // In 4-player TMNT, coin chutes 1..4 start/credit each turtle directly;
                        // also accept START as coin+start convenience when single-player probing.
                        if pad.has(ArcadePad::COIN) {
                            v &= !(1u8 << p);
                        }
                        if pad.has(ArcadePad::SERVICE) {
                            v &= !(1u8 << (p + 4));
                        }
                    }
                }
            }
            TmntVariant::Mia | TmntVariant::Cuebrick => {
                if self.input.pads[0].has(ArcadePad::COIN) {
                    v &= !0x01;
                }
                if self.input.pads[1].has(ArcadePad::COIN) {
                    v &= !0x02;
                }
                if self.input.pads[0].has(ArcadePad::START) {
                    v &= !0x08;
                }
                if self.input.pads[1].has(ArcadePad::START) {
                    v &= !0x10;
                }
                if self.input.pads[0].has(ArcadePad::SERVICE) {
                    v &= !0x40;
                }
            }
        }
        v
    }

    fn read_player(&self, idx: usize) -> u8 {
        match self.variant {
            TmntVariant::Tmnt => {
                if self.is_2p {
                    if idx >= 2 {
                        return 0xFF;
                    }
                    pack_konami_player(self.input.pads[idx], false, true)
                } else {
                    // 4P TMNT starts gameplay via Attack/Jump (BTN1/BTN2) or Start after inserting coin.
                    let mut pad = self.input.pads[idx];
                    if pad.has(ArcadePad::START) {
                        pad.0 |= ArcadePad::BTN1;
                    }
                    pack_konami_player(pad, false, false)
                }
            }
            TmntVariant::Mia | TmntVariant::Cuebrick => {
                pack_konami_player(self.input.pads[idx], true, false)
            }
        }
    }

    fn read_dsw3(&self) -> u8 {
        let mut v = self.dsw3;
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x04;
        }
        v
    }

    fn k052109_no_a12_read_byte(&self, addr: u32) -> u8 {
        let wo = ((addr - 0x100000) >> 1) as usize;
        let off = ((wo & 0x3000) >> 1) | (wo & 0x07FF);
        let k_off = if (addr & 1) == 0 { off } else { off + 0x2000 };
        self.k052109.read(k_off, &self.k052109_rom, |l, b, c, col| self.tile_cb(l, b, c, col))
    }

    fn k052109_no_a12_write_byte(&mut self, addr: u32, val: u8) {
        let wo = ((addr - 0x100000) >> 1) as usize;
        let off = ((wo & 0x3000) >> 1) | (wo & 0x07FF);
        let k_off = if (addr & 1) == 0 { off } else { off + 0x2000 };
        let _ = self.k052109.write(k_off, val);
    }

    fn write_0a0000(&mut self, data: u16) {
        let d = (data & 0xFF) as u8;
        // Bit 3 high-to-low triggers Z80 IRQ (IM 1)
        if self.last_0a0000 == 0x08 && (d & 0x08) == 0 && self.variant != TmntVariant::Cuebrick {
            self.z80_irq_pending = true;
        }
        self.last_0a0000 = d & 0x08;

        // Bit 5 enables M68K IRQ 5
        self.irq5_mask = (d & 0x20) != 0;
        if !self.irq5_mask {
            self.irq5_pending = false;
        }

        // Bit 7 enables K052109 char ROM readback
        self.k052109.set_rmrd((d & 0x80) != 0);
    }
}

impl M68kBus for TmntState {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        match a {
            0x000000..=0x05FFFF => {
                if self.variant != TmntVariant::Tmnt && (0x040000..=0x043FFF).contains(&a) {
                    return self.ram_low[(a - 0x040000) as usize];
                }
                self.main_rom.get(a as usize).copied().unwrap_or(0)
            }
            0x060000..=0x063FFF => self.ram_main[(a - 0x060000) as usize],
            0x080000..=0x080FFF => {
                if (a & 1) != 0 {
                    self.palette.read_u8(((a - 0x080000) >> 1) as usize)
                } else {
                    0
                }
            }
            0x0A0000..=0x0A001F => match a & 0x1E {
                0x00 => self.read_coins(),
                0x02 => self.read_player(0),
                0x04 => self.read_player(1),
                0x06 => {
                    if self.variant == TmntVariant::Tmnt {
                        self.read_player(2)
                    } else {
                        0xFF
                    }
                }
                0x10 => {
                    if self.variant == TmntVariant::Cuebrick {
                        self.dsw2
                    } else {
                        self.dsw1
                    }
                }
                0x12 => {
                    if self.variant == TmntVariant::Cuebrick {
                        self.dsw1
                    } else {
                        self.dsw2
                    }
                }
                0x14 => {
                    if self.variant == TmntVariant::Tmnt {
                        self.read_player(3)
                    } else {
                        0xFF
                    }
                }
                0x18 => self.read_dsw3(),
                _ => 0xFF,
            },
            0x0B0000..=0x0B03FF if self.variant == TmntVariant::Cuebrick => {
                let bank = usize::from(self.cuebrick_nvbank & 0x1F) * 0x400;
                self.cuebrick_nvram[bank + ((a - 0x0B0000) as usize)]
            }
            0x0C0000..=0x0C0003 if self.variant == TmntVariant::Cuebrick => {
                if (a & 1) == 0 {
                    self.ym2151.read_status()
                } else {
                    0xFF
                }
            }
            0x100000..=0x107FFF => self.k052109_no_a12_read_byte(a),
            0x140000..=0x140007 => {
                let off = (a - 0x140000) as usize;
                let rom = &self.k051960_rom;
                let variant = self.variant;
                self.k051960.read_1937(off, rom, |code, color, sh| {
                    let c = if variant == TmntVariant::Tmnt {
                        code | (usize::from(color & 0x10) << 9)
                    } else {
                        code
                    };
                    K051960Sprite {
                        code: c,
                        color: 16 + usize::from(color & 0x0F),
                        priority: 0,
                        shadow: sh,
                    }
                })
            }
            0x140400..=0x1407FF => {
                let off = (a - 0x140400) as usize;
                let rom = &self.k051960_rom;
                let variant = self.variant;
                self.k051960.read(off, rom, |code, color, sh| {
                    let c = if variant == TmntVariant::Tmnt {
                        code | (usize::from(color & 0x10) << 9)
                    } else {
                        code
                    };
                    K051960Sprite {
                        code: c,
                        color: 16 + usize::from(color & 0x0F),
                        priority: 0,
                        shadow: sh,
                    }
                })
            }
            _ => 0,
        }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x000000..=0x05FFFF => {
                if self.variant != TmntVariant::Tmnt && (0x040000..=0x043FFF).contains(&a) {
                    let i = (a - 0x040000) as usize;
                    return u16::from_be_bytes([self.ram_low[i], self.ram_low[i + 1]]);
                }
                let i = a as usize;
                let hi = self.main_rom.get(i).copied().unwrap_or(0);
                let lo = self.main_rom.get(i + 1).copied().unwrap_or(0);
                u16::from_be_bytes([hi, lo])
            }
            0x060000..=0x063FFF => {
                let i = (a - 0x060000) as usize;
                u16::from_be_bytes([self.ram_main[i], self.ram_main[i + 1]])
            }
            0x080000..=0x080FFF => u16::from(self.palette.read_u8(((a - 0x080000) >> 1) as usize)),
            0x0A0000..=0x0A001F => u16::from(self.read_byte(a + 1, at)),
            0x100000..=0x107FFF => {
                // MAME k052109_word_noA12_r with full 16-bit mask reads high byte at `off`
                u16::from(self.k052109_no_a12_read_byte(a)) << 8
            }
            _ => {
                let hi = self.read_byte(a, at);
                let lo = self.read_byte(a + 1, at);
                u16::from_be_bytes([hi, lo])
            }
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        match a {
            0x040000..=0x043FFF if self.variant != TmntVariant::Tmnt => {
                self.ram_low[(a - 0x040000) as usize] = val;
            }
            0x060000..=0x063FFF => {
                self.ram_main[(a - 0x060000) as usize] = val;
            }
            0x080000..=0x080FFF => {
                if (a & 1) != 0 {
                    self.palette.write_u8(((a - 0x080000) >> 1) as usize, val);
                }
            }
            0x0A0000..=0x0A0001 => self.write_0a0000(u16::from(val)),
            0x0A0009 if self.variant != TmntVariant::Cuebrick => {
                self.soundlatch = val;
            }
            0x0B0000..=0x0B03FF if self.variant == TmntVariant::Cuebrick => {
                let bank = usize::from(self.cuebrick_nvbank & 0x1F) * 0x400;
                self.cuebrick_nvram[bank + ((a - 0x0B0000) as usize)] = val;
            }
            0x0B0400 if self.variant == TmntVariant::Cuebrick => {
                self.cuebrick_nvbank = val & 0x1F;
            }
            0x0C0000..=0x0C0003 => {
                if self.variant == TmntVariant::Cuebrick {
                    if a == 0x0C0000 {
                        self.ym2151.write_address(val);
                    } else if a == 0x0C0002 {
                        self.ym2151.write_data(val);
                    }
                } else if self.variant == TmntVariant::Tmnt && a <= 0x0C0001 {
                    self.priority = (val & 0x0C) >> 2;
                }
            }
            0x100000..=0x107FFF => self.k052109_no_a12_write_byte(a, val),
            0x140000..=0x140007 => {
                let _ = self.k051960.write_1937((a - 0x140000) as usize, val);
            }
            0x140400..=0x1407FF => {
                self.k051960.write((a - 0x140400) as usize, val);
            }
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        let a = addr & 0xFF_FFFE;
        match a {
            0x040000..=0x043FFF if self.variant != TmntVariant::Tmnt => {
                let i = (a - 0x040000) as usize;
                let [hi, lo] = val.to_be_bytes();
                self.ram_low[i] = hi;
                self.ram_low[i + 1] = lo;
            }
            0x060000..=0x063FFF => {
                let i = (a - 0x060000) as usize;
                let [hi, lo] = val.to_be_bytes();
                self.ram_main[i] = hi;
                self.ram_main[i + 1] = lo;
            }
            0x080000..=0x080FFF => {
                self.palette.write_u8(((a - 0x080000) >> 1) as usize, (val & 0xFF) as u8);
            }
            0x0A0000 => self.write_0a0000(val),
            0x0A0008 if self.variant != TmntVariant::Cuebrick => {
                self.soundlatch = (val & 0xFF) as u8;
            }
            0x0C0000 if self.variant == TmntVariant::Tmnt => {
                self.priority = ((val & 0x0C) >> 2) as u8;
            }
            0x100000..=0x107FFF => {
                // MAME k052109_word_noA12_w: full-word write writes high byte to `off`
                self.k052109_no_a12_write_byte(a, (val >> 8) as u8);
            }
            _ => {
                self.write_byte(a, (val >> 8) as u8, at);
                self.write_byte(a + 1, (val & 0xFF) as u8, at);
            }
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.variant == TmntVariant::Cuebrick && self.ym2151.irq() {
            return 6;
        }
        if self.irq5_pending && self.irq5_mask {
            return 5;
        }
        0
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 5 {
            self.irq5_pending = false;
        }
        None
    }
}

struct TmntZ80Bus<'a> {
    st: &'a mut TmntState,
}

impl Z80Bus for TmntZ80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.st.audio_rom.get(usize::from(addr)).copied().unwrap_or(0),
            0x8000..=0x87FF => self.st.z80_ram[usize::from(addr - 0x8000)],
            0x9000 if self.st.variant == TmntVariant::Tmnt => self.st.tmnt_sres,
            0xA000 => self.st.soundlatch,
            0xB000..=0xB00D => {
                self.st.k007232.read((addr - 0xB000) as u8, Some(&self.st.k007232_rom))
            }
            0xC000..=0xC001 => self.st.ym2151.read_status(),
            0xF000 if self.st.variant == TmntVariant::Tmnt => {
                // Active-low /BUSY pin: 1 when idle, 0 when playing
                u8::from(!self.st.upd7759.busy())
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x87FF => self.st.z80_ram[usize::from(addr - 0x8000)] = val,
            0x9000 if self.st.variant == TmntVariant::Tmnt => {
                self.st.tmnt_sres = val;
                // Bit 1 is active-low /RESET on uPD7759
                self.st.upd7759.set_reset((val & 0x02) == 0);
                // Bit 2 plays title theme DAC
                if (val & 0x04) != 0 {
                    if !self.st.title_playing {
                        self.st.title_playing = true;
                        self.st.title_pos_q16 = 0;
                    }
                } else {
                    self.st.title_playing = false;
                }
            }
            0xB000..=0xB00D => {
                let off = (addr - 0xB000) as u8;
                self.st.k007232.write(off, val, Some(&self.st.k007232_rom));
                if off == 0x0C {
                    // volume_callback: ch0 left = (val >> 4), ch1 right = (val & 0x0F)
                    let v0 = val >> 4;
                    let v1 = val & 0x0F;
                    self.st.k007232.set_volume(0, v0, v0);
                    self.st.k007232.set_volume(1, v1, v1);
                }
            }
            0xC000 => self.st.ym2151.write_address(val),
            0xC001 => self.st.ym2151.write_data(val),
            0xD000 if self.st.variant == TmntVariant::Tmnt => {
                self.st.upd7759.write_port(val);
            }
            0xE000 if self.st.variant == TmntVariant::Tmnt => {
                self.st.upd7759.set_start((val & 1) != 0, &self.st.upd_rom);
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _val: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.st.z80_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.st.z80_irq_pending = false;
        0xFF
    }
}

/// Konami TMNT / M.I.A. / Cue Brick arcade board driver.
pub struct TmntDriver {
    desc: &'static RomSetDesc,
    m68k: M68kCpu,
    z80: Z80Cpu,
    state: TmntState,
    surface: KonamiSurface,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    k7232_buf: Vec<i16>,
    upd_buf: Vec<i16>,
    title_buf: Vec<i16>,
    ym_acc: f64,
    k7232_acc: f64,
    upd_clk_acc: f64,
}

impl TmntDriver {
    fn render_screen(&mut self) {
        // Note from tmnt.cpp: background color when all layers are 0 comes from layer 1 palette (32*16).
        let bg = self.state.palette.get(32 * 16);
        self.surface.clear(bg);

        let st = &self.state;
        let tile_cb = |l, b, c, col| st.tile_cb(l, b, c, col);
        let sprite_cb = |c, col, sh| st.sprite_cb(c, col, sh);

        st.k052109.draw_layer(
            &mut self.surface,
            K052109::LAYER_B,
            &st.tiles_gfx,
            &st.palette,
            true,
            None,
            0,
            0,
            tile_cb,
        );
        if (st.priority & 1) == 1 {
            st.k051960.draw_sprites(
                &mut self.surface,
                &st.sprites_gfx,
                &st.palette,
                0,
                0,
                sprite_cb,
            );
        }
        st.k052109.draw_layer(
            &mut self.surface,
            K052109::LAYER_A,
            &st.tiles_gfx,
            &st.palette,
            false,
            None,
            0,
            0,
            tile_cb,
        );
        if (st.priority & 1) == 0 {
            st.k051960.draw_sprites(
                &mut self.surface,
                &st.sprites_gfx,
                &st.palette,
                0,
                0,
                sprite_cb,
            );
        }
        st.k052109.draw_layer(
            &mut self.surface,
            K052109::LAYER_FIX,
            &st.tiles_gfx,
            &st.palette,
            false,
            None,
            0,
            0,
            tile_cb,
        );
    }

    fn step_audio_line(&mut self, render_audio: bool) {
        let ym_per_line = (Z80_CLOCK_HZ / 64.0) / (6_000_000.0 / 384.0);
        self.ym_acc += ym_per_line;
        let ym_steps = self.ym_acc as u32;
        self.ym_acc -= f64::from(ym_steps);
        if render_audio {
            let cuebrick_mono = self.state.variant == TmntVariant::Cuebrick;
            for _ in 0..ym_steps {
                let (l, r) = self.state.ym2151.step_sample();
                if cuebrick_mono {
                    let mono = (i32::from(l) + i32::from(r)).clamp(-32768, 32767) as i16;
                    self.ym_buf.push(mono);
                } else {
                    self.ym_buf.push(l);
                    self.ym_buf.push(r);
                }
            }
        } else {
            self.state.ym2151.step_timers_only(ym_steps);
        }

        if self.state.variant != TmntVariant::Cuebrick {
            let k_per_line = self.state.k007232.sample_rate() / (6_000_000.0 / 384.0);
            self.k7232_acc += k_per_line;
            let k_steps = self.k7232_acc as u32;
            self.k7232_acc -= f64::from(k_steps);
            for _ in 0..k_steps {
                let (l, r) = self.state.k007232.step_sample_stereo(&self.state.k007232_rom);
                if render_audio {
                    self.k7232_buf.push(l);
                    self.k7232_buf.push(r);
                }
            }
        }

        if self.state.variant == TmntVariant::Tmnt {
            // Advance uPD7759 at 640 kHz (~42.77 master clocks per scanline) in ~20 kHz chunks (32 clocks)
            let upd_clocks_line = 640_000.0 / (6_000_000.0 / 384.0);
            self.upd_clk_acc += upd_clocks_line;
            while self.upd_clk_acc >= 32.0 {
                self.upd_clk_acc -= 32.0;
                let s = self.state.upd7759.step_clocks(32, &self.state.upd_rom);
                if render_audio {
                    self.upd_buf.push(s);
                }
            }
        }
    }
}

impl ArcadeDriver for TmntDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.state.variant {
            TmntVariant::Tmnt => {
                "Konami TMNT (M68000 8 MHz + Z80 + K052109 + K051960 + YM2151 + K007232 + uPD7759)"
                    .to_owned()
            }
            TmntVariant::Mia => {
                "Konami M.I.A. (M68000 8 MHz + Z80 + K052109 + K051960 + YM2151 + K007232)"
                    .to_owned()
            }
            TmntVariant::Cuebrick => {
                "Konami Cue Brick (M68000 8 MHz + K052109 + K051960 + YM2151)".to_owned()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        if render_audio {
            self.ym_buf.clear();
            self.k7232_buf.clear();
            self.upd_buf.clear();
            self.title_buf.clear();
        }

        let m68k_line = (M68K_CYCLES_PER_LINE * u64::from(self.state.cpu_speed_pct)) / 100;
        let has_z80 = self.state.variant != TmntVariant::Cuebrick;

        for line in 0..K052109_TOTAL_LINES {
            if line == K052109_VBLANK_LINE {
                self.state.k051960.vblank_dma();
                if self.state.irq5_mask {
                    self.state.irq5_pending = true;
                    self.m68k.invalidate_irq_cache();
                }
            }
            self.state.k051960.tick_busy();

            let m_target = self.m68k.cycles() + m68k_line;
            self.m68k.run(&mut self.state, m_target);

            if has_z80 {
                let z_target = self.z80.cycles() + Z80_CYCLES_PER_LINE;
                let mut zbus = TmntZ80Bus { st: &mut self.state };
                self.z80.run(&mut zbus, z_target);
            }

            self.step_audio_line(render_audio);
        }

        if render_video {
            self.render_screen();
        }

        if render_audio {
            self.mixer.begin_frame(K052109_AUDIO_FRAMES);
            if self.state.variant == TmntVariant::Cuebrick {
                // Cue Brick routes both YM2151 outputs to a mono speaker.
                self.mixer.mix_resampled_mono(&self.ym_buf, route(1.0, YM2151));
            } else {
                let ym = if self.state.variant == TmntVariant::Tmnt { 0.40 } else { 0.75 };
                self.mixer.mix_resampled_sum(&self.ym_buf, route(ym, YM2151));
            }
            if has_z80 {
                self.mixer.mix_resampled_sum(&self.k7232_buf, route(0.15, K007232));
            }
            if self.state.variant == TmntVariant::Tmnt {
                self.mixer.mix_resampled_mono(&self.upd_buf, route(0.30, UPD7759));
                if self.state.title_playing && !self.state.title_pcm.is_empty() {
                    // 20 kHz title theme resampled directly into 44.1 kHz frame
                    let step_q16: u64 = (20_000u64 << 16) / 44_100;
                    for _ in 0..K052109_AUDIO_FRAMES {
                        let idx = (self.state.title_pos_q16 >> 16) as usize;
                        if idx >= self.state.title_pcm.len() {
                            self.state.title_playing = false;
                            self.title_buf.push(0);
                        } else {
                            self.title_buf.push(self.state.title_pcm[idx]);
                            self.state.title_pos_q16 += step_q16;
                        }
                    }
                    self.mixer.mix_mono(&self.title_buf, 37);
                }
            }
            self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.state.ram_low.fill(0);
        self.state.ram_main.fill(0);
        self.state.z80_ram.fill(0);
        self.state.k052109.reset();
        self.state.k051960.reset();
        self.state.palette.reset();
        self.state.ym2151.reset();
        self.state.k007232.reset();
        self.state.upd7759.reset();
        self.state.upd7759.set_reset(true);
        self.state.priority = 0;
        self.state.soundlatch = 0;
        self.state.tmnt_sres = 0;
        self.state.last_0a0000 = 0;
        self.state.irq5_mask = false;
        self.state.irq5_pending = false;
        self.state.z80_irq_pending = false;
        self.state.title_playing = false;
        self.state.title_pos_q16 = 0;
        self.ym_acc = 0.0;
        self.k7232_acc = 0.0;
        self.upd_clk_acc = 0.0;
        self.mixer.reset();
        self.m68k.reset(&mut self.state);
        self.z80.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.cpu_speed_pct = config.cpu_speed_percent.clamp(25, 400);
        let mut dsw1 = 0xFFu8;
        if config.free_play && (self.state.is_2p || self.state.variant != TmntVariant::Tmnt) {
            dsw1 = 0x00;
        }
        let mut dsw2 = match self.state.variant {
            TmntVariant::Cuebrick => 0x48,
            TmntVariant::Mia => 0x2A,
            TmntVariant::Tmnt => 0x42, // 2 lives, Normal difficulty, Demo Sounds On (bit 7 = 0)
        };
        let diff_bits = match config.difficulty {
            Difficulty::Default => dsw2 & 0x60,
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        dsw2 = (dsw2 & !0x60) | diff_bits;
        self.state.dsw1 = dsw1;
        self.state.dsw2 = dsw2;
        self.state.dsw3 = 0xFF;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TMNT", 1, |io, _| {
            self.m68k.state(io);
            self.z80.state(io);
            io.bytes(&mut self.state.ram_low);
            io.bytes(&mut self.state.ram_main);
            io.bytes(&mut self.state.z80_ram);
            io.bytes(&mut self.state.cuebrick_nvram);
            self.state.cuebrick_nvbank.state(io);
            self.state.k052109.state(io);
            self.state.k051960.state(io);
            self.state.palette.state(io);
            self.state.ym2151.state(io);
            self.state.k007232.state(io);
            self.state.upd7759.state(io);
            self.state.priority.state(io);
            self.state.soundlatch.state(io);
            self.state.tmnt_sres.state(io);
            self.state.last_0a0000.state(io);
            self.state.irq5_mask.state(io);
            self.state.irq5_pending.state(io);
            self.state.z80_irq_pending.state(io);
            self.state.title_playing.state(io);
            self.state.title_pos_q16.state(io);
            for acc in [&mut self.ym_acc, &mut self.k7232_acc, &mut self.upd_clk_acc] {
                let mut bits = acc.to_bits();
                bits.state(io);
                if io.loading() {
                    *acc = f64::from_bits(bits);
                }
            }
            self.mixer.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        if self.state.variant == TmntVariant::Cuebrick {
            Some(&self.state.cuebrick_nvram)
        } else {
            None
        }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if self.state.variant == TmntVariant::Cuebrick {
            let n = data.len().min(self.state.cuebrick_nvram.len());
            self.state.cuebrick_nvram[..n].copy_from_slice(&data[..n]);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.ram_main)
    }
}

/// Instantiates a Konami TMNT / M.I.A. / Cue Brick board driver from `rom_set`.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let parent = rom_set.desc.canonical_parent();
    let variant = match parent {
        "cuebrick" => TmntVariant::Cuebrick,
        "mia" => TmntVariant::Mia,
        _ => TmntVariant::Tmnt,
    };
    let is_2p = rom_set.desc.players <= 2;

    let main_rom = rom_set.require_region("maincpu")?.to_vec();
    let audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
    let mut k052109_rom = rom_set.require_region("k052109")?.to_vec();
    let mut k051960_rom = rom_set.require_region("k051960")?.to_vec();
    let proms = rom_set.region("proms").unwrap_or(&[]);
    let k007232_rom = rom_set.region("k007232").unwrap_or(&[]).to_vec();
    let upd_rom = rom_set.region("upd").unwrap_or(&[]).to_vec();

    match variant {
        TmntVariant::Mia => {
            chunky_to_planar(&mut k052109_rom);
            chunky_to_planar(&mut k051960_rom);
            unscramble_mia_sprites(&mut k051960_rom);
        }
        TmntVariant::Tmnt => {
            chunky_to_planar(&mut k052109_rom);
            chunky_to_planar(&mut k051960_rom);
            unscramble_tmnt_sprites(&mut k051960_rom, proms);
        }
        TmntVariant::Cuebrick => {}
    }

    let title_pcm = if let Some(title_raw) = rom_set.region("title") {
        title_raw
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| decode_ym3014_fp(u16::from_le_bytes([c[0], c[1]])))
            .collect()
    } else {
        Vec::new()
    };

    let tiles_gfx = GfxBank::decode_k052109(&k052109_rom);
    let sprites_gfx = GfxBank::decode_k051960_or_244(&k051960_rom, true);

    let (width, height, origin_x, origin_y) = match variant {
        TmntVariant::Tmnt => (320, 224, 0, 16),
        TmntVariant::Mia | TmntVariant::Cuebrick => (304, 224, 8, 16),
    };

    let state = TmntState {
        variant,
        is_2p,
        main_rom,
        audio_rom,
        k052109_rom,
        k051960_rom,
        k007232_rom,
        upd_rom,
        title_pcm,
        tiles_gfx,
        sprites_gfx,
        ram_low: vec![0; 0x4000],
        ram_main: vec![0; 0x4000],
        z80_ram: vec![0; 0x800],
        cuebrick_nvram: vec![0; 0x8000],
        cuebrick_nvbank: 0,
        k052109: new_k052109(),
        k051960: K051960::new(),
        palette: KonamiPalette::new(1024, KonamiPalFormat::Xbgr555Be),
        ym2151: Ym2151::new(),
        k007232: K007232::new(),
        upd7759: Upd7759::new(UpdMode::Standalone),
        priority: 0,
        soundlatch: 0,
        tmnt_sres: 0,
        last_0a0000: 0,
        irq5_mask: false,
        irq5_pending: false,
        z80_irq_pending: false,
        title_playing: false,
        title_pos_q16: 0,
        input: FrameInput::default(),
        dsw1: 0xFF,
        dsw2: 0x42,
        dsw3: 0xFF,
        cpu_speed_pct: 100,
    };

    let mut drv = TmntDriver {
        desc: rom_set.desc,
        m68k: M68kCpu::new(),
        z80: crate::z80::power_on(),
        state,
        surface: KonamiSurface::new(width, height, origin_x, origin_y),
        mixer: new_mixer(),
        ym_buf: Vec::with_capacity(2048),
        k7232_buf: Vec::with_capacity(2048),
        upd_buf: Vec::with_capacity(1024),
        title_buf: Vec::with_capacity(1024),
        ym_acc: 0.0,
        k7232_acc: 0.0,
        upd_clk_acc: 0.0,
    };
    drv.apply_config(config);
    drv.reset();
    Ok(Box::new(drv))
}
