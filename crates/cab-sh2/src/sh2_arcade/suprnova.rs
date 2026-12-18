//! Super Kaneko Nova System (`suprnova.cpp`) SH-2 arcade board driver.
//!
//! Hardware architecture (audited MAME `mame0289` `src/mame/kaneko/suprnova.cpp`,
//! `suprnova.h`, `suprnova_v.cpp`, `kaneko_rlespr.cpp`, `kaneko_rlespr.h`, BSD-3-Clause):
//! - Main CPU: Hitachi SH7604 (SH-2) @ 28.636 MHz (`forge-sh2`)
//! - BIOS: Clean-room built-in SKNS BIOS HLE bootstrap (no `skns.zip` required),
//!   with automatic use of an authentic `skns.zip` BIOS or firmware override when supplied
//! - Sound chip: Yamaha YMZ280B @ 16.666666 MHz (`33.333333 MHz / 2`, `forge-ymz280b`)
//! - Video: Kaneko RLE compressed sprites (`SPCII-A`/`SPCII-B`, double-buffered
//!   zoom/flip blitter) + dual 64x64 ROZ/rowscroll/colscroll tilemaps (`VIEWIII-A`,
//!   4bpp/8bpp, RAM tiles in `tiles1`) + 32,768-entry RGB555 palette with separate
//!   sprite/background RGB brightness and additive sprite transparency
//! - Coprocessors: HIT 3D bounding-box collision / deterministic RNG ASIC,
//!   deterministic MSM6242 BCD RTC, 8 KiB battery-backed NVRAM

use cab_board::{ArcadeDriver, ArcadePad, CpuMode, DriverConfig, FrameInput, VideoFrame, frame};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_sh2::{Bus as Sh2Bus, Plain, Sh2};
use forge_state::{StateIo, Stateful};
use forge_ymz280b::{CLOCKS_PER_SAMPLE as YMZ_CLOCKS_PER_SAMPLE, Ymz280b};

use crate::sh2_arcade::common::{effective_pad, frame_audio_samples, pal5bit};
use crate::sh2_arcade::suprnova_manifest::{SknsInputKind, SknsMeta, meta_for};

const CPU_CLOCK_HZ: u64 = 28_636_000;
const YMZ_CLOCK_HZ: u64 = 33_333_333 / 2;
/// Exact refresh rate `59.5971 Hz = 595_971 / 10_000`.
const FPS_NUM: u64 = 595_971;
const FPS_DEN: u64 = 10_000;

const SCREEN_W: usize = 320;
const SCREEN_H: usize = 240;
const SCANLINES: u32 = 262;

const BIOS_SIZE: usize = 0x08_0000;
const MAIN_RAM_SIZE: usize = 0x10_0000;
const NVRAM_SIZE: usize = 0x2000;
const SPRITE_RAM_SIZE: usize = 0x4000;
const TILEMAP_WORDS: usize = 0x1000; // 64 * 64
const V3SLC_WORDS: usize = 0x2000; // 0x8000 bytes
const V3T_RAM_SIZE: usize = 0x04_0000; // 256 KiB RAM tiles in tiles1
const PALETTE_ENTRIES: usize = 0x8000; // 32,768 entries (0x20000 bytes)
const RLE_DECODE_BUF_SIZE: usize = 0x10000;
const RLE_DECODE_BUF_MASK: usize = RLE_DECODE_BUF_SIZE - 1;
const RLE_ROM_ADDR_MASK: usize = 0x07FF_FFFF;

const STATE_TAG: [u8; 4] = *b"SKNS";
const STATE_VERSION: u32 = 2;

/// Returns the 9-byte ASCII region string placed at BIOS offset `0x420` (`suprnova.cpp:321`).
#[must_use]
pub(crate) const fn region_banner(region: u8) -> &'static [u8; 9] {
    match region {
        b'E' => b"FOR EURO ",
        b'U' => b"FOR USA  ",
        b'A' => b"FOR ASIA ",
        b'K' => b"FOR KOREA",
        _ => b"FOR JAPAN",
    }
}

/// Returns the `hit2_w` unlock byte (in bits 31..24) for `region`.
#[must_use]
pub(crate) const fn hit_unlock_code(region: u8) -> u8 {
    match region {
        b'U' => 1,
        b'K' => 2,
        b'E' => 3,
        _ => 0, // 'J' and 'A' accept 0
    }
}

/// Builds a clean-room 512 KiB SKNS BIOS HLE SH-2 ROM image for `region` and `game_rom`.
///
/// Initializes the exception vector table with safe `RTE; NOP` handlers, writes the
/// expected `"FOR xxxxx"` region identifier at `0x420`, unlocks the HIT collision
/// ASIC, initializes full-brightness palette registers, sets up the initial SH-2
/// stack pointer, and jumps cleanly to the cartridge entry point at `0x0400_0000`.
#[must_use]
pub(crate) fn build_hle_bios(region: u8, game_rom: &[u8]) -> Vec<u8> {
    let mut rom = vec![0u8; BIOS_SIZE];

    // Inspect cart header at 0x0400_0000: if the first longword is an even address in
    // cart ROM or main RAM, treat it as an SH-2 [entry_pc, initial_sp] vector pair;
    // otherwise treat 0x0400_0000 as direct SH-2 entry code.
    let (cart_entry, cart_sp) = if game_rom.len() >= 8 {
        let w0 = u32::from_be_bytes([game_rom[0], game_rom[1], game_rom[2], game_rom[3]]);
        let w1 = u32::from_be_bytes([game_rom[4], game_rom[5], game_rom[6], game_rom[7]]);
        let w0_is_entry = (w0 & 1) == 0
            && ((0x0400_0000..0x0420_0000).contains(&w0)
                || (0x0600_0000..0x0610_0000).contains(&w0));
        if w0_is_entry {
            let sp = if (w1 & 3) == 0 && (0x0600_0100..=0x0610_0000).contains(&w1) {
                w1
            } else {
                0x060F_FF00
            };
            (w0, sp)
        } else {
            (0x0400_0000, 0x060F_FF00)
        }
    } else {
        (0x0400_0000, 0x060F_FF00)
    };

    // Vector table (0x0000..0x01FF): reset PC = 0x0500, reset SP = 0x060F_FF00,
    // all other vectors -> 0x0400 (RTE; NOP).
    rom[0..4].copy_from_slice(&0x0000_0500u32.to_be_bytes());
    rom[4..8].copy_from_slice(&0x060F_FF00u32.to_be_bytes());
    for vec_idx in 2..128usize {
        let off = vec_idx * 4;
        rom[off..off + 4].copy_from_slice(&0x0000_0400u32.to_be_bytes());
    }

    // 0x0400: Default exception handler (RTE; NOP).
    rom[0x0400..0x0402].copy_from_slice(&0x002Bu16.to_be_bytes());
    rom[0x0402..0x0404].copy_from_slice(&0x0009u16.to_be_bytes());

    // 0x0420: Region string expected by SKNS cartridges ("FOR JAPAN", etc.).
    let banner = region_banner(region);
    rom[0x0420..0x0429].copy_from_slice(banner);

    // 0x0500: Clean-room SH-2 bootstrap program.
    // Literal pool placed at 0x0580 (32-bit aligned, reachable via MOV.L @(disp, PC), Rn).
    let pool_base: u32 = 0x0580;
    let literals: [u32; 10] = [
        0x0180_0000,                              // [0] HIT2 unlock port
        u32::from(hit_unlock_code(region)) << 24, // [1] Region unlock word
        0x02A0_0000,                              // [2] Palette registers base
        0x0000_0101,                              // [3] RWRA0 / RWRB0 enable + bright
        0x0000_00FF,                              // [4] Full RGB brightness (0xFF)
        0x00C0_0000,                              // [5] YMZ280B port base
        0x0000_00FF,                              // [6] YMZ280B reg 0xFF (key-on ctrl)
        cart_sp,                                  // [7] Initial cartridge SP
        cart_entry,                               // [8] Cartridge entry PC
        0x0000_0000,                              // [9] Zero
    ];
    for (i, &val) in literals.iter().enumerate() {
        let off = pool_base as usize + i * 4;
        rom[off..off + 4].copy_from_slice(&val.to_be_bytes());
    }

    let mut pc: u32 = 0x0500;
    let emit_op = |rom: &mut [u8], pc: &mut u32, opcode: u16| {
        let off = *pc as usize;
        rom[off..off + 2].copy_from_slice(&opcode.to_be_bytes());
        *pc += 2;
    };
    let emit_mov_lit = |rom: &mut [u8], pc: &mut u32, reg: u16, lit_idx: u32| {
        let target = pool_base + lit_idx * 4;
        let base = (*pc + 4) & !3;
        let disp = (target - base) / 4;
        let opcode = 0xD000 | (reg << 8) | (disp as u16 & 0xFF);
        let off = *pc as usize;
        rom[off..off + 2].copy_from_slice(&opcode.to_be_bytes());
        *pc += 2;
    };

    // Unlock HIT ASIC: *(u32 *)0x0180_0000 = unlock_word
    emit_mov_lit(&mut rom, &mut pc, 1, 0); // MOV.L @(pool[0]), R1
    emit_mov_lit(&mut rom, &mut pc, 2, 1); // MOV.L @(pool[1]), R2
    emit_op(&mut rom, &mut pc, 0x2122); // MOV.L R2, @R1

    // Init palette brightness registers (0x02A0_0000..0x02A0_001C).
    emit_mov_lit(&mut rom, &mut pc, 1, 2); // R1 = 0x02A0_0000
    emit_mov_lit(&mut rom, &mut pc, 2, 3); // R2 = 0x0000_0101
    emit_mov_lit(&mut rom, &mut pc, 3, 4); // R3 = 0x0000_00FF
    emit_op(&mut rom, &mut pc, 0x1120); // MOV.L R2, @(0, R1)   RWRA0
    emit_op(&mut rom, &mut pc, 0x1131); // MOV.L R3, @(4, R1)   RWRA1
    emit_op(&mut rom, &mut pc, 0x1132); // MOV.L R3, @(8, R1)   RWRA2
    emit_op(&mut rom, &mut pc, 0x1133); // MOV.L R3, @(12, R1)  RWRA3
    emit_op(&mut rom, &mut pc, 0x1124); // MOV.L R2, @(16, R1)  RWRB0
    emit_op(&mut rom, &mut pc, 0x1135); // MOV.L R3, @(20, R1)  RWRB1
    emit_op(&mut rom, &mut pc, 0x1136); // MOV.L R3, @(24, R1)  RWRB2
    emit_op(&mut rom, &mut pc, 0x1137); // MOV.L R3, @(28, R1)  RWRB3

    // Load cartridge SP into R15 and entry PC into R0, clear R1..R3, JMP @R0; NOP.
    emit_mov_lit(&mut rom, &mut pc, 15, 7); // MOV.L @(pool[7]), R15
    emit_mov_lit(&mut rom, &mut pc, 0, 8); // MOV.L @(pool[8]), R0
    emit_mov_lit(&mut rom, &mut pc, 1, 9); // R1 = 0
    emit_op(&mut rom, &mut pc, 0x6213); // MOV R1, R2
    emit_op(&mut rom, &mut pc, 0x6313); // MOV R1, R3
    emit_op(&mut rom, &mut pc, 0x402B); // JMP @R0
    emit_op(&mut rom, &mut pc, 0x0009); // NOP (delay slot)

    rom
}

/// Sign-extends an `n`-bit value in `val` to `i32`.
#[inline]
const fn sext(val: u32, bits: u32) -> i32 {
    let shift = 32 - bits;
    ((val << shift) as i32) >> shift
}

/// Kaneko HIT 3D bounding-box collision and RNG ASIC (`suprnova.cpp:175-437`).
#[derive(Clone, Debug)]
pub(crate) struct HitAsic {
    pub x1p: u16,
    pub y1p: u16,
    pub z1p: u16,
    pub x1s: u16,
    pub y1s: u16,
    pub z1s: u16,
    pub x2p: u16,
    pub y2p: u16,
    pub z2p: u16,
    pub x2s: u16,
    pub y2s: u16,
    pub z2s: u16,
    pub org: u16,

    pub x1_p1: u16,
    pub x1_p2: u16,
    pub y1_p1: u16,
    pub y1_p2: u16,
    pub z1_p1: u16,
    pub z1_p2: u16,
    pub x2_p1: u16,
    pub x2_p2: u16,
    pub y2_p1: u16,
    pub y2_p2: u16,
    pub z2_p1: u16,
    pub z2_p2: u16,
    pub x1tox2: u16,
    pub y1toy2: u16,
    pub z1toz2: u16,
    pub x_in: i16,
    pub y_in: i16,
    pub z_in: i16,
    pub flag: u16,
    pub disconnect: u8,
    pub rng_state: u32,
}

impl Default for HitAsic {
    fn default() -> Self {
        Self::new(b'J')
    }
}

impl HitAsic {
    pub(crate) fn new(region: u8) -> Self {
        Self {
            x1p: 0,
            y1p: 0,
            z1p: 0,
            x1s: 0,
            y1s: 0,
            z1s: 0,
            x2p: 0,
            y2p: 0,
            z2p: 0,
            x2s: 0,
            y2s: 0,
            z2s: 0,
            org: 0,
            x1_p1: 0,
            x1_p2: 0,
            y1_p1: 0,
            y1_p2: 0,
            z1_p1: 0,
            z1_p2: 0,
            x2_p1: 0,
            x2_p2: 0,
            y2_p1: 0,
            y2_p2: 0,
            z2_p1: 0,
            z2_p2: 0,
            x1tox2: 0,
            y1toy2: 0,
            z1toz2: 0,
            x_in: 0,
            y_in: 0,
            z_in: 0,
            flag: 0,
            disconnect: if region == b'A' { 0 } else { 1 },
            rng_state: 0x5EED_CAFE,
        }
    }

    #[inline]
    fn calc_orig(p: u16, s: u16, org: u16) -> (u16, u16) {
        match org & 3 {
            0 => (p, p.wrapping_add(s)),
            1 => {
                let l = p.wrapping_sub(s / 2);
                (l, l.wrapping_add(s))
            }
            2 => (p.wrapping_sub(s), p),
            _ => (p.wrapping_sub(s), p.wrapping_add(s)),
        }
    }

    #[inline]
    fn calc_axis(p1: u16, s1: u16, p2: u16, s2: u16, org: u16) -> (u16, u16, u16, u16, i16, u16) {
        let (_x1l, x1r) = Self::calc_orig(p1, s1, org);
        let (x2l, _x2r) = Self::calc_orig(p2, s2, org >> 8);
        let x1tox2 = p2.wrapping_sub(p1);
        let x_in = x1r.wrapping_sub(x2l) as i16;
        (p1, x1r, p2, x2l, x_in, x1tox2)
    }

    pub(crate) fn recalc(&mut self) {
        let (x1_p1, x1_p2, x2_p1, x2_p2, x_in, x1tox2) =
            Self::calc_axis(self.x1p, self.x1s, self.x2p, self.x2s, self.org);
        self.x1_p1 = x1_p1;
        self.x1_p2 = x1_p2;
        self.x2_p1 = x2_p1;
        self.x2_p2 = x2_p2;
        self.x_in = x_in;
        self.x1tox2 = x1tox2;

        let (y1_p1, y1_p2, y2_p1, y2_p2, y_in, y1toy2) =
            Self::calc_axis(self.y1p, self.y1s, self.y2p, self.y2s, self.org);
        self.y1_p1 = y1_p1;
        self.y1_p2 = y1_p2;
        self.y2_p1 = y2_p1;
        self.y2_p2 = y2_p2;
        self.y_in = y_in;
        self.y1toy2 = y1toy2;

        let (z1_p1, z1_p2, z2_p1, z2_p2, z_in, z1toz2) =
            Self::calc_axis(self.z1p, self.z1s, self.z2p, self.z2s, self.org);
        self.z1_p1 = z1_p1;
        self.z1_p2 = z1_p2;
        self.z2_p1 = z2_p1;
        self.z2_p2 = z2_p2;
        self.z_in = z_in;
        self.z1toz2 = z1toz2;

        let x_hit = self.x_in >= 0;
        let y_hit = self.y_in >= 0;
        let z_hit = self.z_in >= 0;

        let mut flag = 0u16;
        flag |= if self.y2p > self.y1p {
            0x8000
        } else if self.y2p == self.y1p {
            0x4000
        } else {
            0x2000
        };
        if !y_hit {
            flag |= 0x1000;
        }
        flag |= if self.x2p > self.x1p {
            0x0800
        } else if self.x2p == self.x1p {
            0x0400
        } else {
            0x0200
        };
        if !x_hit {
            flag |= 0x0100;
        }
        flag |= if self.z2p > self.z1p {
            0x0080
        } else if self.z2p == self.z1p {
            0x0040
        } else {
            0x0020
        };
        if !z_hit {
            flag |= 0x0010;
        }
        if x_hit && y_hit && z_hit {
            flag |= 8;
        }
        if z_hit && x_hit {
            flag |= 4;
        }
        if y_hit && z_hit {
            flag |= 2;
        }
        if x_hit && y_hit {
            flag |= 1;
        }
        self.flag = flag;
    }

    pub(crate) fn write_unlock(&mut self, region: u8, data: u32) {
        let code = (data >> 24) as u8;
        self.disconnect = 1;
        match region {
            b'J' if code == 0 => self.disconnect = 0,
            b'U' if code == 1 => self.disconnect = 0,
            b'K' if code == 2 => self.disconnect = 0,
            b'E' if code == 3 => self.disconnect = 0,
            b'A' if code < 2 => self.disconnect = 0,
            b'J' | b'U' | b'K' | b'E' | b'A' => {}
            _ => self.disconnect = 0,
        }
    }

    pub(crate) fn write(&mut self, adr: u32, data: u32) {
        let v = data as u16;
        match adr & 0xFC {
            0x00 | 0x28 => self.x1p = v,
            0x08 | 0x30 => self.y1p = v,
            0x38 | 0x50 => self.z1p = v,
            0x04 | 0x2C => self.x1s = v,
            0x0C | 0x34 => self.y1s = v,
            0x3C | 0x54 => self.z1s = v,
            0x10 | 0x58 => self.x2p = v,
            0x18 | 0x60 => self.y2p = v,
            0x20 | 0x68 => self.z2p = v,
            0x14 | 0x5C => self.x2s = v,
            0x1C | 0x64 => self.y2s = v,
            0x24 | 0x6C => self.z2s = v,
            0x70 => self.org = v,
            _ => return,
        }
        self.recalc();
    }

    #[inline]
    fn next_rng(&mut self) -> u16 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        (x >> 16) as u16
    }

    pub(crate) fn read(&mut self, adr: u32) -> u32 {
        if self.disconnect != 0 {
            return 0;
        }
        let val: u16 = match adr & 0xFC {
            0x28 => self.next_rng(),
            0x00 | 0x10 => self.x_in as u16,
            0x04 | 0x14 => self.y_in as u16,
            0x18 => self.z_in as u16,
            0x08 | 0x1C => self.flag,
            0x40 => self.x1p,
            0x48 => self.y1p,
            0x50 => self.z1p,
            0x44 => self.x1s,
            0x4C => self.y1s,
            0x54 => self.z1s,
            0x58 => self.x2p,
            0x60 => self.y2p,
            0x68 => self.z2p,
            0x5C => self.x2s,
            0x64 => self.y2s,
            0x6C => self.z2s,
            0x70 => self.org,
            0x80 => self.x1tox2,
            0x84 => self.y1toy2,
            0x88 => self.z1toz2,
            0x90 => self.x1_p1,
            0xA0 => self.y1_p1,
            0xB0 => self.z1_p1,
            0x98 => self.x1_p2,
            0xA8 => self.y1_p2,
            0xB8 => self.z1_p2,
            0x94 => self.x2_p1,
            0xA4 => self.y2_p1,
            0xB4 => self.z2_p1,
            0x9C => self.x2_p2,
            0xAC => self.y2_p2,
            0xBC => self.z2_p2,
            _ => 0,
        };
        u32::from(val)
    }
}

impl Stateful for HitAsic {
    fn state(&mut self, io: &mut StateIo) {
        self.x1p.state(io);
        self.y1p.state(io);
        self.z1p.state(io);
        self.x1s.state(io);
        self.y1s.state(io);
        self.z1s.state(io);
        self.x2p.state(io);
        self.y2p.state(io);
        self.z2p.state(io);
        self.x2s.state(io);
        self.y2s.state(io);
        self.z2s.state(io);
        self.org.state(io);
        self.x1_p1.state(io);
        self.x1_p2.state(io);
        self.y1_p1.state(io);
        self.y1_p2.state(io);
        self.z1_p1.state(io);
        self.z1_p2.state(io);
        self.x2_p1.state(io);
        self.x2_p2.state(io);
        self.y2_p1.state(io);
        self.y2_p2.state(io);
        self.z2_p1.state(io);
        self.z2_p2.state(io);
        self.x1tox2.state(io);
        self.y1toy2.state(io);
        self.z1toz2.state(io);
        self.x_in.state(io);
        self.y_in.state(io);
        self.z_in.state(io);
        self.flag.state(io);
        self.disconnect.state(io);
        self.rng_state.state(io);
    }
}

/// Decodes `size` pixels of Kaneko RLE sprite data from `rom` starting at `romoffset`
/// into `decode_buf`, returning the next ROM address (`kaneko_rlespr.cpp:60-87`).
pub(crate) fn kaneko_rle_decode(
    rom: &[u8],
    mut romoffset: usize,
    mut size: i32,
    decode_buf: &mut [u8],
) -> usize {
    let rom_len = rom.len();
    let buf_len = decode_buf.len();
    if buf_len == 0 {
        return romoffset & RLE_ROM_ADDR_MASK;
    }
    let buf_mask =
        if buf_len.is_power_of_two() { Some((buf_len - 1).min(RLE_DECODE_BUF_MASK)) } else { None };
    let mut decodeoffset = 0usize;
    let read_rom = |off: usize| -> u8 {
        if rom_len == 0 { 0 } else { rom[(off & RLE_ROM_ADDR_MASK) % rom_len] }
    };

    while size > 0 {
        let code = read_rom(romoffset);
        romoffset = romoffset.wrapping_add(1);
        let run = usize::from(code & 0x7F) + 1;
        size -= run as i32;
        if (code & 0x80) != 0 {
            for _ in 0..run {
                let dst = match buf_mask {
                    Some(m) => decodeoffset & m,
                    None => (decodeoffset & RLE_DECODE_BUF_MASK) % buf_len,
                };
                decode_buf[dst] = read_rom(romoffset);
                romoffset = romoffset.wrapping_add(1);
                decodeoffset = decodeoffset.wrapping_add(1);
            }
        } else {
            let val = read_rom(romoffset);
            romoffset = romoffset.wrapping_add(1);
            for _ in 0..run {
                let dst = match buf_mask {
                    Some(m) => decodeoffset & m,
                    None => (decodeoffset & RLE_DECODE_BUF_MASK) % buf_len,
                };
                decode_buf[dst] = val;
                decodeoffset = decodeoffset.wrapping_add(1);
            }
        }
    }
    romoffset & RLE_ROM_ADDR_MASK
}

/// Zoomed RLE sprite blitter into a `SCREEN_W x SCREEN_H` 16-bit indexed buffer
/// (`kaneko_rlespr.cpp:98-275`).
#[allow(clippy::too_many_arguments)]
fn blit_rle_zoom(
    bitmap: &mut [u16],
    src: &[u8],
    x_fp6: i32,
    y_fp6: i32,
    sx_px: i32,
    sy_px: i32,
    zx_m: u16,
    zx_s: u16,
    zy_m: u16,
    zy_s: u16,
    flipx: bool,
    flipy: bool,
    colour: u16,
) {
    let zxs = 0x10000u32 - u32::from(zx_m);
    let zxd = (0x10000i32) - i32::from(zx_s);
    let zys = 0x10000u32 - u32::from(zy_m);
    let zyd = (0x10000i32) - i32::from(zy_s);
    if zxd <= 0 || zyd <= 0 {
        return;
    }

    let clip_min_x = 0i32;
    let clip_max_x = (SCREEN_W as i32) << 16;
    let clip_min_y = 0i32;
    let clip_max_y = (SCREEN_H as i32) << 16;

    let sx_lim = (sx_px as u32) << 16;
    let sy_lim = (sy_px as u32) << 16;
    let mut x = x_fp6 << 10;
    let mut y = y_fp6 << 10;
    let mut bxs = 0u32;
    let mut bys = 0u32;
    let step_spr = sx_px as usize;

    if !flipx {
        while x < clip_min_x && bxs < sx_lim {
            bxs = bxs.wrapping_add(zxs);
            x = x.wrapping_add(zxd);
        }
    } else {
        while x >= clip_max_x && bxs < sx_lim {
            bxs = bxs.wrapping_add(zxs);
            x = x.wrapping_sub(zxd);
        }
    }

    let mut src_row_off;
    if !flipy {
        while y < clip_min_y && bys < sy_lim {
            bys = bys.wrapping_add(zys);
            y = y.wrapping_add(zyd);
        }
        src_row_off = ((bys >> 16) as usize) * step_spr;
    } else {
        while y >= clip_max_y && bys < sy_lim {
            bys = bys.wrapping_add(zys);
            y = y.wrapping_sub(zyd);
        }
        src_row_off = ((bys >> 16) as usize) * step_spr;
    }

    let mut ys = bys;
    let mut yd = y;
    while ys < sy_lim && if !flipy { yd < clip_max_y } else { yd >= clip_min_y } {
        let dy = (yd >> 16) as usize;
        if dy < SCREEN_H {
            let dst_row = &mut bitmap[dy * SCREEN_W..(dy + 1) * SCREEN_W];
            let mut xs = bxs;
            let mut xd = x;
            while xs < sx_lim && if !flipx { xd < clip_max_x } else { xd >= clip_min_x } {
                let src_idx = src_row_off + (((xs >> 16) as usize) & 0x3F);
                let val = src[src_idx & RLE_DECODE_BUF_MASK];
                if val != 0 {
                    let dx = (xd >> 16) as usize;
                    if dx < SCREEN_W {
                        dst_row[dx] = u16::from(val) + colour;
                    }
                }
                let old_x = xd;
                loop {
                    xs = xs.wrapping_add(zxs);
                    xd = if !flipx { xd.wrapping_add(zxd) } else { xd.wrapping_sub(zxd) };
                    if ((xd ^ old_x) & !0xFFFF) != 0 || xs >= sx_lim {
                        break;
                    }
                }
            }
        }
        let old_y = yd;
        let mut old_ys = ys;
        loop {
            ys = ys.wrapping_add(zys);
            yd = if !flipy { yd.wrapping_add(zyd) } else { yd.wrapping_sub(zyd) };
            if ((yd ^ old_y) & !0xFFFF) != 0 || ys >= sy_lim {
                break;
            }
        }
        while ((ys ^ old_ys) & !0xFFFF) != 0 {
            src_row_off += step_spr;
            old_ys = old_ys.wrapping_add(0x10000);
        }
    }
}

/// Deterministic MSM6242 BCD RTC (`0x0100_0000..=0x0100_000F`).
#[derive(Clone, Debug, Default)]
struct Msm6242Rtc {
    regs: [u8; 3], // Control regs D, E, F
    seconds_elapsed: u64,
}

impl Msm6242Rtc {
    #[inline]
    fn read(&self, reg: u8) -> u8 {
        let total = self.seconds_elapsed;
        let sec = (total % 60) as u8;
        let min = ((total / 60) % 60) as u8;
        let hour = ((total / 3600) % 24) as u8;
        let day = (((total / 86400) % 28) + 1) as u8;
        match reg & 0x0F {
            0x0 => sec % 10,
            0x1 => sec / 10,
            0x2 => min % 10,
            0x3 => min / 10,
            0x4 => hour % 10,
            0x5 => hour / 10,
            0x6 => day % 10,
            0x7 => day / 10,
            0x8 => 1, // January
            0x9 => 0,
            0xA => 0, // Year 00 (2000)
            0xB => 0,
            0xC => ((total / 86400) % 7) as u8,
            0xD => self.regs[0] & 0x0F,
            0xE => self.regs[1] & 0x0F,
            _ => self.regs[2] & 0x0F,
        }
    }

    #[inline]
    fn write(&mut self, reg: u8, val: u8) {
        match reg & 0x0F {
            0xD => self.regs[0] = val & 0x0F,
            0xE => self.regs[1] = val & 0x0F,
            0xF => self.regs[2] = val & 0x0F,
            _ => {}
        }
    }
}

impl Stateful for Msm6242Rtc {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.regs);
        self.seconds_elapsed.state(io);
    }
}

/// Mutable board hardware state exposed to the SH-2 CPU bus.
struct SknsHardware {
    meta: SknsMeta,
    config: DriverConfig,
    region: u8,
    using_hle_bios: bool,

    // ROMs
    bios_rom: Vec<u8>,
    game_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    tiles0_rom: Vec<u8>,
    tiles1_rom: Vec<u8>, // First 0x04_0000 bytes mirrored from v3t_ram
    ymz_rom: Vec<u8>,

    // RAMs & video registers
    main_ram: Vec<u8>,
    nvram: Vec<u8>,
    spriteram: Vec<u32>,
    spc_regs: [u32; 16],
    v3_regs: [u32; 32],
    tilemap_ram: [Vec<u32>; 2],
    v3slc_ram: Vec<u32>,
    pal_regs: [u32; 8],
    pal_ram: Vec<u32>,
    v3t_ram: Vec<u32>,

    // Palette brightness / alpha cache (`pal_rgba[i][3]` == 0x80 when bit 15 is set)
    pal_rgba: Vec<[u8; 4]>,
    use_spc_bright: bool,
    use_v3_bright: bool,
    bright_spc_r: u8,
    bright_spc_g: u8,
    bright_spc_b: u8,
    bright_spc_r_trans: u8,
    bright_spc_g_trans: u8,
    bright_spc_b_trans: u8,
    bright_v3_r: u8,
    bright_v3_g: u8,
    bright_v3_b: u8,
    bright_v3_r_trans: u8,
    bright_v3_g_trans: u8,
    bright_v3_b_trans: u8,
    spc_changed: bool,
    v3_changed: bool,
    alt_enable_bg: bool,
    alt_enable_sprites: bool,

    // RLE sprite double-buffer
    sprite_bitmaps: [Vec<u16>; 2],
    sprite_buf_idx: usize,
    decode_buf: Vec<u8>,

    // Peripherals & IRQs
    hit: HitAsic,
    rtc: Msm6242Rtc,
    ymz: Ymz280b,
    pending_irqs: u16,
    input: FrameInput,
    paddle_pos: [i32; 2],
}

impl SknsHardware {
    fn new(rom_set: &LoadedRomSet, config: DriverConfig) -> Result<Self, String> {
        let meta = meta_for(rom_set.desc.shortname);
        let region = meta.region;

        let game_rom = rom_set
            .region("game")
            .ok_or_else(|| "suprnova: missing game ROM region".to_string())?
            .to_vec();
        let sprite_rom = rom_set.region("spritegen").unwrap_or(&[]).to_vec();
        let tiles0_rom = rom_set.region("tiles0").unwrap_or(&[]).to_vec();
        let mut tiles1_rom = rom_set.region("tiles1").unwrap_or(&[]).to_vec();
        if tiles1_rom.len() < V3T_RAM_SIZE {
            tiles1_rom.resize(V3T_RAM_SIZE, 0);
        }
        let ymz_rom = rom_set.region("ymz").unwrap_or(&[]).to_vec();

        // Check if an authentic BIOS ROM was loaded into "maincpu"; if empty/all-zero,
        // synthesize our clean-room built-in SKNS BIOS HLE image.
        let loaded_bios = rom_set.region("maincpu").unwrap_or(&[]);
        let has_real_bios = loaded_bios.len() >= 8 && loaded_bios[..8].iter().any(|&b| b != 0);
        let (bios_rom, using_hle_bios) = if has_real_bios {
            let mut b = loaded_bios.to_vec();
            if b.len() < BIOS_SIZE {
                b.resize(BIOS_SIZE, 0);
            }
            (b, false)
        } else {
            (build_hle_bios(region, &game_rom), true)
        };

        let mut hw = Self {
            meta,
            config,
            region,
            using_hle_bios,
            bios_rom,
            game_rom,
            sprite_rom,
            tiles0_rom,
            tiles1_rom,
            ymz_rom,
            main_ram: vec![0u8; MAIN_RAM_SIZE],
            nvram: vec![0xFFu8; NVRAM_SIZE],
            spriteram: vec![0u32; SPRITE_RAM_SIZE / 4],
            spc_regs: [0u32; 16],
            v3_regs: [0u32; 32],
            tilemap_ram: [vec![0u32; TILEMAP_WORDS], vec![0u32; TILEMAP_WORDS]],
            v3slc_ram: vec![0u32; V3SLC_WORDS],
            pal_regs: [0u32; 8],
            pal_ram: vec![0u32; PALETTE_ENTRIES],
            v3t_ram: vec![0u32; V3T_RAM_SIZE / 4],
            pal_rgba: vec![[0, 0, 0, 0]; PALETTE_ENTRIES],
            use_spc_bright: true,
            use_v3_bright: true,
            bright_spc_r: 0,
            bright_spc_g: 0,
            bright_spc_b: 0,
            bright_spc_r_trans: 0,
            bright_spc_g_trans: 0,
            bright_spc_b_trans: 0,
            bright_v3_r: 0,
            bright_v3_g: 0,
            bright_v3_b: 0,
            bright_v3_r_trans: 0,
            bright_v3_g_trans: 0,
            bright_v3_b_trans: 0,
            spc_changed: false,
            v3_changed: false,
            alt_enable_bg: true,
            alt_enable_sprites: true,
            sprite_bitmaps: [vec![0u16; SCREEN_W * SCREEN_H], vec![0u16; SCREEN_W * SCREEN_H]],
            sprite_buf_idx: 0,
            decode_buf: vec![0u8; RLE_DECODE_BUF_SIZE],
            hit: HitAsic::new(region),
            rtc: Msm6242Rtc::default(),
            ymz: Ymz280b::new(),
            pending_irqs: 0,
            input: FrameInput::default(),
            paddle_pos: [0; 2],
        };
        hw.reset_volatile();
        Ok(hw)
    }

    fn reset_volatile(&mut self) {
        self.main_ram.fill(0);
        self.spriteram.fill(0);
        self.spc_regs = [0; 16];
        self.v3_regs = [0; 32];
        self.tilemap_ram[0].fill(0);
        self.tilemap_ram[1].fill(0);
        self.v3slc_ram.fill(0);
        self.pal_regs = [0; 8];
        self.pal_ram.fill(0);
        self.v3t_ram.fill(0);
        self.tiles1_rom[..V3T_RAM_SIZE].fill(0);
        self.pal_rgba.fill([0, 0, 0, 0]);
        self.use_spc_bright = true;
        self.use_v3_bright = true;
        self.bright_spc_r = 0;
        self.bright_spc_g = 0;
        self.bright_spc_b = 0;
        self.bright_spc_r_trans = 0;
        self.bright_spc_g_trans = 0;
        self.bright_spc_b_trans = 0;
        self.bright_v3_r = 0;
        self.bright_v3_g = 0;
        self.bright_v3_b = 0;
        self.bright_v3_r_trans = 0;
        self.bright_v3_g_trans = 0;
        self.bright_v3_b_trans = 0;
        self.spc_changed = false;
        self.v3_changed = false;
        self.alt_enable_bg = true;
        self.alt_enable_sprites = true;
        self.sprite_bitmaps[0].fill(0);
        self.sprite_bitmaps[1].fill(0);
        self.sprite_buf_idx = 0;
        self.hit = HitAsic::new(self.region);
        self.ymz.reset();
        self.pending_irqs = 0;
    }

    #[inline]
    fn raise_irq(&mut self, level: u8) {
        if (1..=15).contains(&level) {
            self.pending_irqs |= 1u16 << level;
        }
    }

    #[inline]
    fn update_palette_entry(&mut self, idx: usize) {
        let raw = self.pal_ram[idx];
        let mut b = u32::from(pal5bit(raw));
        let mut g = u32::from(pal5bit(raw >> 5));
        let mut r = u32::from(pal5bit(raw >> 10));
        let alpha_flag = if (raw & 0x8000) != 0 { 0x80u8 } else { 0x00u8 };

        let (use_b, br, bg, bb) = if idx < 0x4000 {
            (self.use_spc_bright, self.bright_spc_r, self.bright_spc_g, self.bright_spc_b)
        } else {
            (self.use_v3_bright, self.bright_v3_r, self.bright_v3_g, self.bright_v3_b)
        };
        if use_b {
            r = if br != 0 { (r * (u32::from(br) + 1)) >> 8 } else { 0 };
            g = if bg != 0 { (g * (u32::from(bg) + 1)) >> 8 } else { 0 };
            b = if bb != 0 { (b * (u32::from(bb) + 1)) >> 8 } else { 0 };
        }
        self.pal_rgba[idx] = [r as u8, g as u8, b as u8, alpha_flag];
    }

    fn flush_palette_updates(&mut self) {
        if self.spc_changed {
            for i in 0..0x4000 {
                self.update_palette_entry(i);
            }
            self.spc_changed = false;
        }
        if self.v3_changed {
            for i in 0x4000..0x8000 {
                self.update_palette_entry(i);
            }
            self.v3_changed = false;
        }
    }

    fn write_pal_reg(&mut self, reg: usize, data: u32) {
        self.pal_regs[reg] = data;
        match reg {
            0 => {
                let u = (data & 1) != 0;
                if self.use_spc_bright != u {
                    self.use_spc_bright = u;
                    self.spc_changed = true;
                }
                self.alt_enable_sprites = (data & 0x100) != 0;
            }
            1 => {
                let v = (data & 0xFF) as u8;
                if self.bright_spc_g != v {
                    self.bright_spc_g = v;
                    self.spc_changed = true;
                }
                self.bright_spc_g_trans = ((data >> 8) & 0xFF) as u8;
            }
            2 => {
                let v = (data & 0xFF) as u8;
                if self.bright_spc_r != v {
                    self.bright_spc_r = v;
                    self.spc_changed = true;
                }
                self.bright_spc_r_trans = ((data >> 8) & 0xFF) as u8;
            }
            3 => {
                let v = (data & 0xFF) as u8;
                if self.bright_spc_b != v {
                    self.bright_spc_b = v;
                    self.spc_changed = true;
                }
                self.bright_spc_b_trans = ((data >> 8) & 0xFF) as u8;
            }
            4 => {
                let u = (data & 1) != 0;
                if self.use_v3_bright != u {
                    self.use_v3_bright = u;
                    self.v3_changed = true;
                }
                self.alt_enable_bg = (data & 0x100) != 0;
            }
            5 => {
                let v = (data & 0xFF) as u8;
                if self.bright_v3_g != v {
                    self.bright_v3_g = v;
                    self.v3_changed = true;
                }
                self.bright_v3_g_trans = ((data >> 8) & 0xFF) as u8;
            }
            6 => {
                let v = (data & 0xFF) as u8;
                if self.bright_v3_r != v {
                    self.bright_v3_r = v;
                    self.v3_changed = true;
                }
                self.bright_v3_r_trans = ((data >> 8) & 0xFF) as u8;
            }
            7 => {
                let v = (data & 0xFF) as u8;
                if self.bright_v3_b != v {
                    self.bright_v3_b = v;
                    self.v3_changed = true;
                }
                self.bright_v3_b_trans = ((data >> 8) & 0xFF) as u8;
            }
            _ => {}
        }
    }

    fn update_paddles(&mut self) {
        if !matches!(self.meta.input_kind, SknsInputKind::Puzzloop | SknsInputKind::Vblokbrk) {
            return;
        }
        // Pointer delta + analog X + D-pad left/right fallback (PORT_REVERSE on SKNS paddles).
        let p1 = self.input.pads[0];
        let mut d1 = (self.input.pointer.dx as i32) / 2;
        let ax1 = i32::from(self.input.axes[0][0]);
        if ax1.abs() >= 4096 {
            d1 += ax1 / 2048;
        } else {
            if p1.has(ArcadePad::LEFT) {
                d1 -= 6;
            }
            if p1.has(ArcadePad::RIGHT) {
                d1 += 6;
            }
        }
        self.paddle_pos[0] = self.paddle_pos[0].wrapping_sub(d1) & 0xFF;

        let p2 = self.input.pads[1];
        let mut d2 = 0i32;
        let ax2 = i32::from(self.input.axes[1][0]);
        if ax2.abs() >= 4096 {
            d2 += ax2 / 2048;
        } else {
            if p2.has(ArcadePad::LEFT) {
                d2 -= 6;
            }
            if p2.has(ArcadePad::RIGHT) {
                d2 += 6;
            }
        }
        self.paddle_pos[1] = self.paddle_pos[1].wrapping_sub(d2) & 0xFF;
    }

    #[inline]
    fn read_port_400000(&self) -> u32 {
        let p1 = effective_pad(&self.input, 0);
        let p2 = effective_pad(&self.input, 1);
        let mut val = 0xFFFF_FFFFu32;

        if p1.has(ArcadePad::START) {
            val &= !0x0000_0100;
        }
        if p1.has(ArcadePad::COIN) {
            val &= !0x0000_0400;
        }
        if p1.has(ArcadePad::TEST) || p2.has(ArcadePad::TEST) || self.input.service_active {
            val &= !0x0000_1000;
        }
        if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
            val &= !0x0000_4000;
        }

        if p1.has(ArcadePad::UP) {
            val &= !0x0100_0000;
        }
        if p1.has(ArcadePad::DOWN) {
            val &= !0x0200_0000;
        }
        if p1.has(ArcadePad::LEFT) {
            val &= !0x0400_0000;
        }
        if p1.has(ArcadePad::RIGHT) {
            val &= !0x0800_0000;
        }
        if p1.has(ArcadePad::BTN1) {
            val &= !0x1000_0000;
        }
        if self.meta.input_kind != SknsInputKind::Galpanis && p1.has(ArcadePad::BTN2) {
            val &= !0x2000_0000;
        }
        if matches!(
            self.meta.input_kind,
            SknsInputKind::Standard | SknsInputKind::Cyvern | SknsInputKind::Vblokbrk
        ) && p1.has(ArcadePad::BTN3)
        {
            val &= !0x4000_0000;
        }

        if self.meta.input_kind != SknsInputKind::OnePlayer {
            if p2.has(ArcadePad::START) {
                val &= !0x0000_0200;
            }
            if p2.has(ArcadePad::COIN) {
                val &= !0x0000_0800;
            }
            if p2.has(ArcadePad::UP) {
                val &= !0x0001_0000;
            }
            if p2.has(ArcadePad::DOWN) {
                val &= !0x0002_0000;
            }
            if p2.has(ArcadePad::LEFT) {
                val &= !0x0004_0000;
            }
            if p2.has(ArcadePad::RIGHT) {
                val &= !0x0008_0000;
            }
            if p2.has(ArcadePad::BTN1) {
                val &= !0x0010_0000;
            }
            if self.meta.input_kind != SknsInputKind::Galpanis && p2.has(ArcadePad::BTN2) {
                val &= !0x0020_0000;
            }
            if matches!(
                self.meta.input_kind,
                SknsInputKind::Standard | SknsInputKind::Cyvern | SknsInputKind::Vblokbrk
            ) && p2.has(ArcadePad::BTN3)
            {
                val &= !0x0040_0000;
            }
        }

        val
    }

    #[inline]
    fn read_port_400004(&self) -> u32 {
        // DIP switches: all high (service off, flip off, backup RAM yes, freeze off).
        let mut val = 0x0000_00FFu32;
        if self.input.pads[0].has(ArcadePad::TEST)
            || self.input.pads[1].has(ArcadePad::TEST)
            || self.input.service_active
        {
            val &= !0x0000_0001;
        }
        if matches!(self.meta.input_kind, SknsInputKind::Puzzloop | SknsInputKind::Vblokbrk) {
            val |= ((self.paddle_pos[0] as u32) & 0xFF) << 24;
            val |= ((self.paddle_pos[1] as u32) & 0xFF) << 16;
            val |= 0x0000_FF00;
        } else {
            val |= 0xFFFF_FF00;
        }
        val
    }

    #[inline]
    fn write_v3t_word(&mut self, word_idx: usize, data: u32) {
        self.v3t_ram[word_idx] = data;
        let off = word_idx * 4;
        self.tiles1_rom[off..off + 4].copy_from_slice(&data.to_be_bytes());
    }

    /// Renders RLE sprites into the back double-buffer at VBLANK start (`kaneko_rlespr.cpp`).
    fn render_sprites_vblank(&mut self) {
        self.sprite_buf_idx ^= 1;
        let clear_bitmap = (self.spc_regs[1] & 4) == 0;
        let disabled = (self.spc_regs[1] & 8) != 0;
        let bitmap = &mut self.sprite_bitmaps[self.sprite_buf_idx];
        if clear_bitmap {
            bitmap.fill(0);
        }
        if disabled || self.sprite_rom.is_empty() {
            return;
        }

        let group_enable = (self.spc_regs[0] & 0x40) != 0;
        let sprite_flip = (self.spc_regs[1] & 3) as u8;
        let mut sprite_y_scroll = (((self.spc_regs[2] & 0x7FFF) << 1) as i16) >> 1;
        let mut sprite_x_scroll = (((self.spc_regs[4] & 0x7FFF) << 1) as i16) >> 1;
        sprite_x_scroll = sprite_x_scroll.wrapping_add((self.meta.sprite_kludge_x << 6) as i16);
        sprite_y_scroll = sprite_y_scroll.wrapping_add((self.meta.sprite_kludge_y << 6) as i16);

        let group_x = [
            self.spc_regs[6] as i16,
            self.spc_regs[8] as i16,
            self.spc_regs[10] as i16,
            self.spc_regs[12] as i16,
        ];
        let group_y = [
            self.spc_regs[7] as i16,
            self.spc_regs[9] as i16,
            self.spc_regs[11] as i16,
            self.spc_regs[13] as i16,
        ];

        let mut pri = 0u16;
        let mut colour = 0u16;
        let mut endromoffs = 0usize;
        let mut xpos = 0i16;
        let mut ypos = 0i16;

        let sprite_count = self.spriteram.len() / 4;
        for idx in 0..sprite_count {
            let base = idx * 4;
            let s0 = self.spriteram[base];
            let s1 = self.spriteram[base + 1];
            let s2 = self.spriteram[base + 2];
            let s3 = self.spriteram[base + 3];

            let mut xflip = (s0 & 0x0200) != 0;
            let mut yflip = (s0 & 0x0100) != 0;
            let ysize = ((((s0 >> 28) & 3) + 1) * 16) as i32;
            let xsize = ((((s0 >> 24) & 3) + 1) * 16) as i32;
            let size = xsize * ysize;
            let joint = (s0 >> 13) & 7;

            if (joint & 1) == 0 {
                xpos = (s2 as i16).wrapping_add(sprite_x_scroll);
                ypos = (s3 as i16).wrapping_add(sprite_y_scroll);
                if group_enable {
                    let g = ((s0 >> 11) & 3) as usize;
                    xpos = xpos.wrapping_add(group_x[g]);
                    ypos = ypos.wrapping_add(group_y[g]);
                }
            } else {
                xpos = xpos.wrapping_add(s2 as i16);
                ypos = ypos.wrapping_add(s3 as i16);
            }

            let mut sx = i32::from(xpos);
            let mut sy = i32::from(ypos);
            if (sprite_flip & 2) != 0 {
                xflip = !xflip;
                sx = ((SCREEN_W as i32) << 6) - sx;
            }
            if (sprite_flip & 1) != 0 {
                yflip = !yflip;
                sy = ((SCREEN_H as i32) << 6) - sy;
            }

            if (joint & 2) == 0 {
                colour = (s0 & 0x3F) as u16;
            }
            let romoffset = if (joint & 4) == 0 {
                pri = ((s0 >> 6) & 3) as u16;
                (s1 & 0x07FF_FFFF) as usize
            } else {
                endromoffs
            };

            let grow = (s0 & 0x0080_0000) != 0;
            let (zoomx_m, zoomx_s, zoomy_m, zoomy_s) = if !grow {
                (
                    ((s2 & 0xFF00_0000) >> 16) as u16,
                    ((s2 & 0x00FF_0000) >> 8) as u16,
                    ((s3 & 0xFF00_0000) >> 16) as u16,
                    ((s3 & 0x00FF_0000) >> 8) as u16,
                )
            } else {
                (0u16, (s2 >> 16) as u16, 0u16, (s3 >> 16) as u16)
            };

            endromoffs = kaneko_rle_decode(&self.sprite_rom, romoffset, size, &mut self.decode_buf);

            let out_colour = (colour << 8) | (pri << 14);
            if zoomx_m != 0 || zoomx_s != 0 || zoomy_m != 0 || zoomy_s != 0 {
                blit_rle_zoom(
                    bitmap,
                    &self.decode_buf,
                    sx,
                    sy,
                    xsize,
                    ysize,
                    zoomx_m,
                    zoomx_s,
                    zoomy_m,
                    zoomy_s,
                    xflip,
                    yflip,
                    out_colour,
                );
            } else {
                let mut px = sx >> 6;
                let mut py = sy >> 6;
                if xflip {
                    px -= xsize;
                }
                if yflip {
                    py -= ysize;
                }
                if px >= SCREEN_W as i32
                    || py >= SCREEN_H as i32
                    || px + xsize <= 0
                    || py + ysize <= 0
                {
                    continue;
                }
                let y0 = py.max(0);
                let y1 = (py + ysize).min(SCREEN_H as i32);
                let x0 = px.max(0);
                let x1 = (px + xsize).min(SCREEN_W as i32);

                for dy in y0..y1 {
                    let local_y = (dy - py) as usize;
                    let src_y = if yflip { (ysize as usize - 1) - local_y } else { local_y };
                    let src_row = src_y * (xsize as usize);
                    let dst_row = &mut bitmap[(dy as usize) * SCREEN_W..];
                    for dx in x0..x1 {
                        let local_x = (dx - px) as usize;
                        let src_x = if xflip { (xsize as usize - 1) - local_x } else { local_x };
                        let pix = self.decode_buf[src_row + src_x];
                        if pix != 0 {
                            dst_row[dx as usize] = u16::from(pix) + out_colour;
                        }
                    }
                }
            }
        }
    }

    #[inline]
    fn sample_tile_pixel(rom: &[u8], code: u32, px: usize, py: usize, depth_4bpp: bool) -> u8 {
        if rom.is_empty() {
            return 0;
        }
        if depth_4bpp {
            let count = rom.len() >> 7;
            if count == 0 {
                return 0;
            }
            let base = ((code as usize % count) << 7) + (py << 3) + (px >> 1);
            let b = rom[base];
            if (px & 1) == 0 { b & 0x0F } else { b >> 4 }
        } else {
            let count = rom.len() >> 8;
            if count == 0 {
                return 0;
            }
            let base = ((code as usize % count) << 8) + (py << 4) + px;
            rom[base]
        }
    }

    /// Renders tilemap `which` (`0` = A, `1` = B) into `out_pix` (15-bit palette index)
    /// and `out_flags` (3-bit tile priority).
    fn draw_tilemap(&self, which: usize, out_pix: &mut [u16], out_flags: &mut [u8]) {
        let reg_offs = if which != 0 { 0x34 / 4 } else { 0x10 / 4 };
        if (self.v3_regs[reg_offs] & 1) == 0 {
            return;
        }
        let rom = if which != 0 { &self.tiles1_rom } else { &self.tiles0_rom };
        if rom.is_empty() {
            return;
        }

        let nowrap = (self.v3_regs[reg_offs] & 4) != 0;
        let startx = self.v3_regs[reg_offs + 3] << 8;
        let starty = self.v3_regs[reg_offs + 4] << 8;
        let incxx = sext(self.v3_regs[reg_offs + 5] & 0x7FFFF, 19) << 8;
        let incxy = (self.v3_regs[reg_offs + 6] as i32) << 8;
        let incyx = (self.v3_regs[reg_offs + 7] as i32) << 8;
        let incyy = sext(self.v3_regs[reg_offs + 8] & 0x7FFFF, 19) << 8;
        let depth_4bpp = ((self.v3_regs[3] >> (which << 3)) & 1) != 0;
        let columnscroll = ((self.v3_regs[3] >> if which != 0 { 9 } else { 1 }) & 1) != 0;
        let scrollram = &self.v3slc_ram[which << 10..(which + 1) << 10];
        let tmap = &self.tilemap_ram[which];

        // Fast axis-aligned 1:1 rowscroll span path.
        if !nowrap
            && !columnscroll
            && incxx == 0x1_0000
            && incxy == 0
            && incyx == 0
            && incyy == 0x1_0000
        {
            let base_x = startx >> 16;
            let base_y = starty >> 16;
            let mut row_pix = [0u8; 16];

            for y in 0..SCREEN_H {
                let sy = base_y.wrapping_add(y as u32) & 0x3FF;
                let scroll_x = scrollram[sy as usize];
                let tile_row = (sy as usize) >> 4;
                let fine_y = (sy as usize) & 0x0F;
                let dst_off = y * SCREEN_W;

                let mut x = 0usize;
                while x < SCREEN_W {
                    let sx = base_x.wrapping_add(x as u32).wrapping_sub(scroll_x) & 0x3FF;
                    let tile_col = (sx as usize) >> 4;
                    let fine_x = (sx as usize) & 0x0F;
                    let span = (16 - fine_x).min(SCREEN_W - x);

                    let word = tmap[(tile_row << 6) | tile_col];
                    let code = word & 0x001F_FFFF;
                    let colr = ((word >> 24) & 0x3F) as u16;
                    let pri = ((word >> 21) & 0x07) as u8;
                    let flipx = (word & 0x4000_0000) != 0;
                    let flipy = (word & 0x8000_0000) != 0;
                    let src_y = if flipy { 15 - fine_y } else { fine_y };

                    if depth_4bpp {
                        let count = rom.len() >> 7;
                        if count != 0 {
                            let base = ((code as usize % count) << 7) + (src_y << 3);
                            let src = &rom[base..base + 8];
                            for (i, &b) in src.iter().enumerate() {
                                row_pix[i * 2] = b & 0x0F;
                                row_pix[i * 2 + 1] = b >> 4;
                            }
                        } else {
                            row_pix.fill(0);
                        }
                    } else {
                        let count = rom.len() >> 8;
                        if count != 0 {
                            let base = ((code as usize % count) << 8) + (src_y << 4);
                            row_pix.copy_from_slice(&rom[base..base + 16]);
                        } else {
                            row_pix.fill(0);
                        }
                    }

                    let pal_base = 0x4000u16 | (colr << 8);
                    for i in 0..span {
                        let lx = fine_x + i;
                        let pix = row_pix[if flipx { 15 - lx } else { lx }];
                        out_pix[dst_off + x + i] = pal_base | u16::from(pix);
                        out_flags[dst_off + x + i] = pri;
                    }
                    x += span;
                }
            }
            return;
        }

        // General ROZ / columnscroll path with per-tile caching.
        let mut row_sx = startx;
        let mut row_sy = starty;
        const SIZE_SHIFTED: u32 = 1024 << 16;

        for y in 0..SCREEN_H {
            let mut cx = row_sx;
            let mut cy = row_sy;
            let dst_off = y * SCREEN_W;
            let mut cached_idx = usize::MAX;
            let mut cached_word = 0u32;

            for x in 0..SCREEN_W {
                if !nowrap || (cx < SIZE_SHIFTED && cy < SIZE_SHIFTED) {
                    let sx_raw = cx >> 16;
                    let sy_raw = cy >> 16;
                    let (tx, ty) = if columnscroll {
                        (
                            (sx_raw & 0x3FF) as usize,
                            (sy_raw.wrapping_sub(scrollram[(sx_raw & 0x3FF) as usize]) & 0x3FF)
                                as usize,
                        )
                    } else {
                        (
                            (sx_raw.wrapping_sub(scrollram[(sy_raw & 0x3FF) as usize]) & 0x3FF)
                                as usize,
                            (sy_raw & 0x3FF) as usize,
                        )
                    };
                    let tile_idx = ((ty >> 4) << 6) | (tx >> 4);
                    if tile_idx != cached_idx {
                        cached_idx = tile_idx;
                        cached_word = tmap[tile_idx];
                    }
                    let code = cached_word & 0x001F_FFFF;
                    let colr = ((cached_word >> 24) & 0x3F) as u16;
                    let pri = ((cached_word >> 21) & 0x07) as u8;
                    let flipx = (cached_word & 0x4000_0000) != 0;
                    let flipy = (cached_word & 0x8000_0000) != 0;
                    let lx = if flipx { 15 - (tx & 15) } else { tx & 15 };
                    let ly = if flipy { 15 - (ty & 15) } else { ty & 15 };
                    let pix = Self::sample_tile_pixel(rom, code, lx, ly, depth_4bpp);
                    out_pix[dst_off + x] = 0x4000 | (colr << 8) | u16::from(pix);
                    out_flags[dst_off + x] = pri;
                }
                cx = cx.wrapping_add(incxx as u32);
                cy = cy.wrapping_add(incxy as u32);
            }
            row_sx = row_sx.wrapping_add(incyx as u32);
            row_sy = row_sy.wrapping_add(incyy as u32);
        }
    }
}

impl Sh2Bus for SknsHardware {
    /// Main RAM, and the game and boot ROMs, which nothing writes.
    #[inline]
    fn plain(&self, addr: u32) -> Plain {
        let a = (addr & 0x1FFF_FFFF) as usize;
        if (0x0600_0000..=0x060F_FFFF).contains(&a) {
            Plain::ReadWrite
        } else if (0x0400_0000..=0x041F_FFFF).contains(&a) || a < self.bios_rom.len() {
            Plain::Read
        } else {
            Plain::No
        }
    }

    #[inline(always)]
    fn fetch_u16(&mut self, addr: u32, at: u64) -> u16 {
        let a = (addr & 0x1FFF_FFFF) as usize;
        if (0x0400_0000..=0x041F_FFFE).contains(&a) {
            let off = a - 0x0400_0000;
            if off + 1 < self.game_rom.len() {
                return u16::from_be_bytes([self.game_rom[off], self.game_rom[off + 1]]);
            }
            return 0;
        }
        if (0x0600_0000..=0x060F_FFFE).contains(&a) {
            let off = a & 0x0F_FFFE;
            return u16::from_be_bytes([self.main_ram[off], self.main_ram[off + 1]]);
        }
        if a + 1 < self.bios_rom.len() {
            return u16::from_be_bytes([self.bios_rom[a], self.bios_rom[a + 1]]);
        }
        self.read_u16(addr, at)
    }

    #[inline(always)]
    fn read_u32(&mut self, addr: u32, at: u64) -> u32 {
        let a = (addr & 0x1FFF_FFFC) as usize;
        if (0x0600_0000..=0x060F_FFFC).contains(&a) {
            let off = a & 0x0F_FFFC;
            return u32::from_be_bytes([
                self.main_ram[off],
                self.main_ram[off + 1],
                self.main_ram[off + 2],
                self.main_ram[off + 3],
            ]);
        }
        if (0x0400_0000..=0x041F_FFFC).contains(&a) {
            let off = a - 0x0400_0000;
            if off + 3 < self.game_rom.len() {
                return u32::from_be_bytes([
                    self.game_rom[off],
                    self.game_rom[off + 1],
                    self.game_rom[off + 2],
                    self.game_rom[off + 3],
                ]);
            }
            return 0;
        }
        if a + 3 < self.bios_rom.len() {
            return u32::from_be_bytes([
                self.bios_rom[a],
                self.bios_rom[a + 1],
                self.bios_rom[a + 2],
                self.bios_rom[a + 3],
            ]);
        }
        match a {
            0x0040_0000 => self.read_port_400000(),
            0x0040_0004 => self.read_port_400004(),
            0x0040_000C => 0xFFFF_FFFF,
            0x0080_0000..=0x0080_1FFC => {
                let off = a - 0x0080_0000;
                u32::from_be_bytes([
                    self.nvram[off],
                    self.nvram[off + 1],
                    self.nvram[off + 2],
                    self.nvram[off + 3],
                ])
            }
            0x0200_0000..=0x0200_3FFC => self.spriteram[(a - 0x0200_0000) >> 2],
            0x0210_0000..=0x0210_003C => self.spc_regs[(a - 0x0210_0000) >> 2],
            0x0240_0000..=0x0240_007C => self.v3_regs[(a - 0x0240_0000) >> 2],
            0x0250_0000..=0x0250_3FFC => self.tilemap_ram[0][(a - 0x0250_0000) >> 2],
            0x0250_4000..=0x0250_7FFC => self.tilemap_ram[1][(a - 0x0250_4000) >> 2],
            0x0260_0000..=0x0260_7FFC => self.v3slc_ram[(a - 0x0260_0000) >> 2],
            0x02A0_0000..=0x02A0_001C => self.pal_regs[(a - 0x02A0_0000) >> 2],
            0x02A4_0000..=0x02A5_FFFC => self.pal_ram[(a - 0x02A4_0000) >> 2],
            0x02F0_0000..=0x02F0_00FC => self.hit.read((a - 0x02F0_0000) as u32),
            0x0480_0000..=0x0483_FFFC => self.v3t_ram[(a - 0x0480_0000) >> 2],
            _ => {
                let b0 = self.read_u8(a as u32, at);
                let b1 = self.read_u8((a + 1) as u32, at);
                let b2 = self.read_u8((a + 2) as u32, at);
                let b3 = self.read_u8((a + 3) as u32, at);
                u32::from_be_bytes([b0, b1, b2, b3])
            }
        }
    }

    #[inline(always)]
    fn read_u16(&mut self, addr: u32, at: u64) -> u16 {
        let a = (addr & 0x1FFF_FFFE) as usize;
        if (0x0600_0000..=0x060F_FFFE).contains(&a) {
            let off = a & 0x0F_FFFE;
            return u16::from_be_bytes([self.main_ram[off], self.main_ram[off + 1]]);
        }
        if (0x0400_0000..=0x041F_FFFE).contains(&a) {
            let off = a - 0x0400_0000;
            if off + 1 < self.game_rom.len() {
                return u16::from_be_bytes([self.game_rom[off], self.game_rom[off + 1]]);
            }
            return 0;
        }
        if a + 1 < self.bios_rom.len() {
            return u16::from_be_bytes([self.bios_rom[a], self.bios_rom[a + 1]]);
        }
        let hi = self.read_u8(a as u32, at);
        let lo = self.read_u8((a + 1) as u32, at);
        u16::from_be_bytes([hi, lo])
    }

    #[inline(always)]
    fn read_u8(&mut self, addr: u32, _at: u64) -> u8 {
        let a = (addr & 0x1FFF_FFFF) as usize;
        if (0x0600_0000..=0x060F_FFFF).contains(&a) {
            return self.main_ram[a & 0x0F_FFFF];
        }
        if (0x0400_0000..=0x041F_FFFF).contains(&a) {
            return self.game_rom.get(a - 0x0400_0000).copied().unwrap_or(0);
        }
        if a < self.bios_rom.len() {
            return self.bios_rom[a];
        }
        match a {
            0x0040_0000..=0x0040_0003 => (self.read_port_400000() >> ((3 - (a & 3)) * 8)) as u8,
            0x0040_0004..=0x0040_0007 => (self.read_port_400004() >> ((3 - (a & 3)) * 8)) as u8,
            0x0040_000C..=0x0040_000F => 0xFF,
            0x0080_0000..=0x0080_1FFF => self.nvram[a - 0x0080_0000],
            0x00C0_0000..=0x00C0_0001 => self.ymz.read_port((a & 1) as u8, &self.ymz_rom),
            0x0100_0000..=0x0100_000F => self.rtc.read((a & 0x0F) as u8),
            0x0200_0000..=0x0200_3FFF => {
                let w = self.spriteram[(a - 0x0200_0000) >> 2];
                (w >> ((3 - (a & 3)) * 8)) as u8
            }
            0x0210_0000..=0x0210_003F => {
                let w = self.spc_regs[(a - 0x0210_0000) >> 2];
                (w >> ((3 - (a & 3)) * 8)) as u8
            }
            0x0240_0000..=0x0240_007F => {
                let w = self.v3_regs[(a - 0x0240_0000) >> 2];
                (w >> ((3 - (a & 3)) * 8)) as u8
            }
            0x0250_0000..=0x0250_3FFF => {
                let w = self.tilemap_ram[0][(a - 0x0250_0000) >> 2];
                (w >> ((3 - (a & 3)) * 8)) as u8
            }
            0x0250_4000..=0x0250_7FFF => {
                let w = self.tilemap_ram[1][(a - 0x0250_4000) >> 2];
                (w >> ((3 - (a & 3)) * 8)) as u8
            }
            0x0260_0000..=0x0260_7FFF => {
                let w = self.v3slc_ram[(a - 0x0260_0000) >> 2];
                (w >> ((3 - (a & 3)) * 8)) as u8
            }
            0x02A0_0000..=0x02A0_001F => {
                let w = self.pal_regs[(a - 0x02A0_0000) >> 2];
                (w >> ((3 - (a & 3)) * 8)) as u8
            }
            0x02A4_0000..=0x02A5_FFFF => {
                let w = self.pal_ram[(a - 0x02A4_0000) >> 2];
                (w >> ((3 - (a & 3)) * 8)) as u8
            }
            0x02F0_0000..=0x02F0_00FF => {
                let w = self.hit.read((a - 0x02F0_0000) as u32);
                (w >> ((3 - (a & 3)) * 8)) as u8
            }
            0x0480_0000..=0x0483_FFFF => {
                let w = self.v3t_ram[(a - 0x0480_0000) >> 2];
                (w >> ((3 - (a & 3)) * 8)) as u8
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write_u32(&mut self, addr: u32, val: u32, at: u64) {
        let a = (addr & 0x1FFF_FFFC) as usize;
        if (0x0600_0000..=0x060F_FFFC).contains(&a) {
            let off = a & 0x0F_FFFC;
            self.main_ram[off..off + 4].copy_from_slice(&val.to_be_bytes());
            return;
        }
        match a {
            0x0040_0000..=0x0040_000C => {}
            0x0080_0000..=0x0080_1FFC => {
                let off = a - 0x0080_0000;
                self.nvram[off..off + 4].copy_from_slice(&val.to_be_bytes());
            }
            0x0180_0000 => self.hit.write_unlock(self.region, val),
            0x0200_0000..=0x0200_3FFC => self.spriteram[(a - 0x0200_0000) >> 2] = val,
            0x0210_0000..=0x0210_003C => self.spc_regs[(a - 0x0210_0000) >> 2] = val,
            0x0240_0000..=0x0240_007C => self.v3_regs[(a - 0x0240_0000) >> 2] = val,
            0x0250_0000..=0x0250_3FFC => self.tilemap_ram[0][(a - 0x0250_0000) >> 2] = val,
            0x0250_4000..=0x0250_7FFC => self.tilemap_ram[1][(a - 0x0250_4000) >> 2] = val,
            0x0260_0000..=0x0260_7FFC => self.v3slc_ram[(a - 0x0260_0000) >> 2] = val,
            0x02A0_0000..=0x02A0_001C => self.write_pal_reg((a - 0x02A0_0000) >> 2, val),
            0x02A4_0000..=0x02A5_FFFC => {
                let idx = (a - 0x02A4_0000) >> 2;
                self.pal_ram[idx] = val;
                self.update_palette_entry(idx);
            }
            0x02F0_0000..=0x02F0_00FC => self.hit.write((a - 0x02F0_0000) as u32, val),
            0x0480_0000..=0x0483_FFFC => self.write_v3t_word((a - 0x0480_0000) >> 2, val),
            0x0500_0000 => {} // watchdog
            _ => {
                let bytes = val.to_be_bytes();
                self.write_u8(a as u32, bytes[0], at);
                self.write_u8((a + 1) as u32, bytes[1], at);
                self.write_u8((a + 2) as u32, bytes[2], at);
                self.write_u8((a + 3) as u32, bytes[3], at);
            }
        }
    }

    #[inline(always)]
    fn write_u16(&mut self, addr: u32, val: u16, at: u64) {
        let a = (addr & 0x1FFF_FFFE) as usize;
        if (0x0600_0000..=0x060F_FFFE).contains(&a) {
            let off = a & 0x0F_FFFE;
            let bytes = val.to_be_bytes();
            self.main_ram[off] = bytes[0];
            self.main_ram[off + 1] = bytes[1];
            return;
        }
        let shift = if (a & 2) == 0 { 16 } else { 0 };
        let mask = 0xFFFFu32 << shift;
        let shifted = u32::from(val) << shift;
        match a & !3 {
            0x0200_0000..=0x0200_3FFC => {
                let idx = (a - 0x0200_0000) >> 2;
                self.spriteram[idx] = (self.spriteram[idx] & !mask) | shifted;
            }
            0x0210_0000..=0x0210_003C => {
                let idx = (a - 0x0210_0000) >> 2;
                self.spc_regs[idx] = (self.spc_regs[idx] & !mask) | shifted;
            }
            0x0240_0000..=0x0240_007C => {
                let idx = (a - 0x0240_0000) >> 2;
                self.v3_regs[idx] = (self.v3_regs[idx] & !mask) | shifted;
            }
            0x0250_0000..=0x0250_3FFC => {
                let idx = (a - 0x0250_0000) >> 2;
                self.tilemap_ram[0][idx] = (self.tilemap_ram[0][idx] & !mask) | shifted;
            }
            0x0250_4000..=0x0250_7FFC => {
                let idx = (a - 0x0250_4000) >> 2;
                self.tilemap_ram[1][idx] = (self.tilemap_ram[1][idx] & !mask) | shifted;
            }
            0x0260_0000..=0x0260_7FFC => {
                let idx = (a - 0x0260_0000) >> 2;
                self.v3slc_ram[idx] = (self.v3slc_ram[idx] & !mask) | shifted;
            }
            0x02A0_0000..=0x02A0_001C => {
                let idx = (a - 0x02A0_0000) >> 2;
                let nv = (self.pal_regs[idx] & !mask) | shifted;
                self.write_pal_reg(idx, nv);
            }
            0x02A4_0000..=0x02A5_FFFC => {
                let idx = (a - 0x02A4_0000) >> 2;
                self.pal_ram[idx] = (self.pal_ram[idx] & !mask) | shifted;
                self.update_palette_entry(idx);
            }
            0x02F0_0000..=0x02F0_00FC => {
                self.hit.write((a - 0x02F0_0000) as u32, u32::from(val));
            }
            0x0480_0000..=0x0483_FFFC => {
                let idx = (a - 0x0480_0000) >> 2;
                let nv = (self.v3t_ram[idx] & !mask) | shifted;
                self.write_v3t_word(idx, nv);
            }
            _ => {
                let bytes = val.to_be_bytes();
                self.write_u8(a as u32, bytes[0], at);
                self.write_u8((a + 1) as u32, bytes[1], at);
            }
        }
    }

    #[inline(always)]
    fn write_u8(&mut self, addr: u32, val: u8, _at: u64) {
        let a = (addr & 0x1FFF_FFFF) as usize;
        if (0x0600_0000..=0x060F_FFFF).contains(&a) {
            self.main_ram[a & 0x0F_FFFF] = val;
            return;
        }
        let shift = (3 - (a & 3)) * 8;
        let mask = 0xFFu32 << shift;
        let shifted = u32::from(val) << shift;
        match a {
            0x0080_0000..=0x0080_1FFF => self.nvram[a - 0x0080_0000] = val,
            0x00C0_0000..=0x00C0_0001 => self.ymz.write_port((a & 1) as u8, val),
            0x0100_0000..=0x0100_000F => self.rtc.write((a & 0x0F) as u8, val),
            0x0180_0000 => self.hit.write_unlock(self.region, u32::from(val) << 24),
            0x0200_0000..=0x0200_3FFF => {
                let idx = (a - 0x0200_0000) >> 2;
                self.spriteram[idx] = (self.spriteram[idx] & !mask) | shifted;
            }
            0x0210_0000..=0x0210_003F => {
                let idx = (a - 0x0210_0000) >> 2;
                self.spc_regs[idx] = (self.spc_regs[idx] & !mask) | shifted;
            }
            0x0240_0000..=0x0240_007F => {
                let idx = (a - 0x0240_0000) >> 2;
                self.v3_regs[idx] = (self.v3_regs[idx] & !mask) | shifted;
            }
            0x0250_0000..=0x0250_3FFF => {
                let idx = (a - 0x0250_0000) >> 2;
                self.tilemap_ram[0][idx] = (self.tilemap_ram[0][idx] & !mask) | shifted;
            }
            0x0250_4000..=0x0250_7FFF => {
                let idx = (a - 0x0250_4000) >> 2;
                self.tilemap_ram[1][idx] = (self.tilemap_ram[1][idx] & !mask) | shifted;
            }
            0x0260_0000..=0x0260_7FFF => {
                let idx = (a - 0x0260_0000) >> 2;
                self.v3slc_ram[idx] = (self.v3slc_ram[idx] & !mask) | shifted;
            }
            0x02A0_0000..=0x02A0_001F => {
                let idx = (a - 0x02A0_0000) >> 2;
                let nv = (self.pal_regs[idx] & !mask) | shifted;
                self.write_pal_reg(idx, nv);
            }
            0x02A4_0000..=0x02A5_FFFF => {
                let idx = (a - 0x02A4_0000) >> 2;
                self.pal_ram[idx] = (self.pal_ram[idx] & !mask) | shifted;
                self.update_palette_entry(idx);
            }
            0x0480_0000..=0x0483_FFFF => {
                let idx = (a - 0x0480_0000) >> 2;
                let nv = (self.v3t_ram[idx] & !mask) | shifted;
                self.write_v3t_word(idx, nv);
            }
            _ => {}
        }
    }

    #[inline(always)]
    fn irq_level(&self) -> u8 {
        if self.pending_irqs == 0 { 0 } else { (15 - self.pending_irqs.leading_zeros()) as u8 }
    }

    #[inline(always)]
    fn ack_irq(&mut self, level: u8, _vector: u8, _at: u64) {
        if (1..=15).contains(&level) {
            self.pending_irqs &= !(1u16 << level);
        }
    }
}

/// Super Kaneko Nova System (`suprnova.cpp`) arcade board driver.
pub struct SuprnovaDriver {
    desc: &'static RomSetDesc,
    cpu: Sh2,
    hw: SknsHardware,

    // Pre-allocated video scratch buffers
    bg_lower_pix: Vec<u16>,
    bg_lower_flags: Vec<u8>,
    bg_higher_pix: Vec<u16>,
    bg_higher_flags: Vec<u8>,
    fb: Vec<u8>,

    // Audio & periodic timer accumulators
    mixer: AudioMixer,
    ymz_buf: Vec<i16>,
    ymz_frac: u64,
    out_frac: u64,
    t15_acc: u64,
    t11_acc: u64,
    t9_acc: u64,
    rtc_frame_acc: u32,
    frame_count: u64,
}

impl SuprnovaDriver {
    /// Creates a new Super Kaneko Nova System driver instance from `rom_set`.
    ///
    /// # Errors
    /// Returns an error if the required `game` ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let hw = SknsHardware::new(rom_set, *config)?;
        let mut drv = Self {
            desc: rom_set.desc,
            cpu: Sh2::new(),
            hw,
            bg_lower_pix: vec![0u16; SCREEN_W * SCREEN_H],
            bg_lower_flags: vec![0u8; SCREEN_W * SCREEN_H],
            bg_higher_pix: vec![0u16; SCREEN_W * SCREEN_H],
            bg_higher_flags: vec![0u8; SCREEN_W * SCREEN_H],
            fb: vec![0u8; SCREEN_W * SCREEN_H * 4],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ymz_buf: Vec::with_capacity(1600),
            ymz_frac: 0,
            out_frac: 0,
            t15_acc: 0,
            t11_acc: 0,
            t9_acc: 0,
            rtc_frame_acc: 0,
            frame_count: 0,
        };
        drv.cpu.reset(&mut drv.hw);
        Ok(drv)
    }

    fn effective_cpu_clock(&self) -> u64 {
        let pct = u64::from(self.hw.config.cpu_speed_percent.clamp(25, 400));
        (CPU_CLOCK_HZ * pct) / 100
    }

    fn render_frame(&mut self) {
        self.hw.flush_palette_updates();

        self.bg_lower_pix.fill(0);
        self.bg_lower_flags.fill(0);
        self.bg_higher_pix.fill(0);
        self.bg_higher_flags.fill(0);

        if self.hw.alt_enable_bg {
            self.hw.draw_tilemap(1, &mut self.bg_lower_pix, &mut self.bg_lower_flags);
            self.hw.draw_tilemap(0, &mut self.bg_higher_pix, &mut self.bg_higher_flags);
        }

        let tilemap_pri_a = ((self.hw.v3_regs[0x10 / 4] >> 1) & 1) as u16;
        let tilemap_pri_b = ((self.hw.v3_regs[0x34 / 4] >> 1) & 1) as u16;
        let spr_enabled = self.hw.alt_enable_sprites;
        let spr_buf = &self.hw.sprite_bitmaps[self.hw.sprite_buf_idx];
        let pal = &self.hw.pal_rgba;
        let tr = u32::from(self.hw.bright_spc_r_trans);
        let tg = u32::from(self.hw.bright_spc_g_trans);
        let tb = u32::from(self.hw.bright_spc_b_trans);

        let dst_pixels = self.fb.as_chunks_mut::<4>().0;
        for idx in 0..(SCREEN_W * SCREEN_H) {
            let pendata = self.bg_lower_pix[idx] & 0x7FFF;
            let pendata2 = self.bg_higher_pix[idx] & 0x7FFF;
            let raw_spr = spr_buf[idx];
            let pendata3 = if spr_enabled { raw_spr & 0x3FFF } else { 0 };

            let pri = (u16::from(self.bg_lower_flags[idx] & 7) << 1) | tilemap_pri_b;
            let pri2 = (u16::from(self.bg_higher_flags[idx] & 7) << 1) | tilemap_pri_a;
            let pri3 = ((raw_spr & 0xC000) >> 12) + 3;

            let pendraw = (pendata & 0xFF) != 0;
            let pen2draw = (pendata2 & 0xFF) != 0;
            let pen3draw = (pendata3 & 0xFF) != 0;

            let (bgpendata, bgpri) = if pri <= pri2 {
                if pen2draw {
                    (pendata2, pri2)
                } else if pendraw {
                    (pendata, pri)
                } else {
                    (pendata2, 0)
                }
            } else if pendraw {
                (pendata, pri)
            } else if pen2draw {
                (pendata2, pri2)
            } else {
                (0, 0)
            };

            let out = if pri3 > bgpri && pen3draw {
                let dst_c = pal[usize::from(pendata3)];
                if (dst_c[3] & 0x80) != 0 {
                    let src_c = pal[usize::from(bgpendata)];
                    let r =
                        (u32::from(src_c[0]) + ((u32::from(dst_c[0]) * tr) >> 8)).min(255) as u8;
                    let g =
                        (u32::from(src_c[1]) + ((u32::from(dst_c[1]) * tg) >> 8)).min(255) as u8;
                    let b =
                        (u32::from(src_c[2]) + ((u32::from(dst_c[2]) * tb) >> 8)).min(255) as u8;
                    [r, g, b, 0xFF]
                } else {
                    [dst_c[0], dst_c[1], dst_c[2], 0xFF]
                }
            } else {
                let bg_c = pal[usize::from(bgpendata)];
                [bg_c[0], bg_c[1], bg_c[2], 0xFF]
            };

            dst_pixels[idx] = out;
        }
    }
}

impl ArcadeDriver for SuprnovaDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let bios = if self.hw.using_hle_bios { "SKNS BIOS HLE" } else { "SKNS BIOS ROM" };
        format!(
            "SH7604 @ 28.64 MHz, YMZ280B, Kaneko RLE Sprites + Dual ROZ ({bios}, {SCREEN_W}x{SCREEN_H})"
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.cpu.set_idle_skip(self.hw.config.cpu != CpuMode::Plain);
        self.hw.input = *input;
        self.hw.update_paddles();

        let cpu_clock = self.effective_cpu_clock();
        let (_frame_start, frame_end) =
            frame::bounds_rate(self.cpu.cycles(), cpu_clock, FPS_NUM, FPS_DEN);
        let start_cyc = self.cpu.cycles();
        let span_cyc = frame_end.saturating_sub(start_cyc);

        let ymz_samples = frame_audio_samples(
            YMZ_CLOCK_HZ,
            u64::from(YMZ_CLOCKS_PER_SAMPLE),
            FPS_NUM,
            FPS_DEN,
            &mut self.ymz_frac,
        );
        self.ymz_buf.clear();
        if render_audio {
            self.ymz_buf.reserve(ymz_samples * 2);
        }

        // Periodic timer periods in CPU cycles: 2ms (IRL 15), 8ms (IRL 11), 1824 cyc (IRL 9).
        let period_15 = (cpu_clock / 500).max(1);
        let period_11 = (cpu_clock / 125).max(1);
        let period_9 = 1824u64;

        let mut produced = 0usize;
        let mut prev_cyc = start_cyc;

        for line in 0..SCANLINES {
            if line == 0 {
                self.hw.raise_irq(1); // SPC
            } else if line == SCREEN_H as u32 {
                self.hw.render_sprites_vblank();
                self.hw.raise_irq(5); // VBLANK
            }

            let target_cyc = if line + 1 == SCANLINES {
                frame_end
            } else {
                start_cyc + (span_cyc * u64::from(line + 1)) / u64::from(SCANLINES)
            };
            let delta = target_cyc.saturating_sub(prev_cyc);
            prev_cyc = target_cyc;

            self.t15_acc += delta;
            if self.t15_acc >= period_15 {
                self.t15_acc %= period_15;
                self.hw.raise_irq(15);
            }
            self.t11_acc += delta;
            if self.t11_acc >= period_11 {
                self.t11_acc %= period_11;
                self.hw.raise_irq(11);
            }
            self.t9_acc += delta;
            if self.t9_acc >= period_9 {
                self.t9_acc %= period_9;
                self.hw.raise_irq(9);
            }

            self.cpu.run(&mut self.hw, target_cyc);

            let target_samples = (ymz_samples * (line as usize + 1)) / (SCANLINES as usize);
            let count = target_samples.saturating_sub(produced);
            produced = target_samples;
            for _ in 0..count {
                let (l, r) = self.hw.ymz.step_sample_stereo(&self.hw.ymz_rom);
                if render_audio {
                    self.ymz_buf.push(l);
                    self.ymz_buf.push(r);
                }
            }
        }

        // Advance deterministic RTC (~1 second every 60 frames).
        self.rtc_frame_acc += 1;
        if self.rtc_frame_acc >= 60 {
            self.rtc_frame_acc = 0;
            self.hw.rtc.seconds_elapsed = self.hw.rtc.seconds_elapsed.wrapping_add(1);
        }

        let out_frames = frame_audio_samples(
            u64::from(DEFAULT_SAMPLE_RATE),
            1,
            FPS_NUM,
            FPS_DEN,
            &mut self.out_frac,
        );
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_stereo(&self.ymz_buf, 256);
        }
        self.mixer.finish_frame(false);

        if render_video {
            self.render_frame();
        }
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.hw.reset_volatile();
        self.cpu = Sh2::new();
        self.cpu.reset(&mut self.hw);
        self.mixer.reset();
        self.ymz_frac = 0;
        self.out_frac = 0;
        self.t15_acc = 0;
        self.t11_acc = 0;
        self.t9_acc = 0;
        self.frame_count = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.fb }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.config = *config;
    }

    fn set_firmware_override(&mut self, bytes: Vec<u8>) {
        if bytes.len() < 8 {
            return;
        }
        self.hw.bios_rom.fill(0);
        let n = bytes.len().min(BIOS_SIZE);
        self.hw.bios_rom[..n].copy_from_slice(&bytes[..n]);
        self.hw.using_hle_bios = false;
        self.reset();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(STATE_TAG, STATE_VERSION, |io, _ver| {
            self.cpu.state(io);
            io.bytes(&mut self.hw.main_ram);
            io.bytes(&mut self.hw.nvram);
            for w in &mut self.hw.spriteram {
                w.state(io);
            }
            for w in &mut self.hw.spc_regs {
                w.state(io);
            }
            for w in &mut self.hw.v3_regs {
                w.state(io);
            }
            for plane in &mut self.hw.tilemap_ram {
                for w in plane.iter_mut() {
                    w.state(io);
                }
            }
            for w in &mut self.hw.v3slc_ram {
                w.state(io);
            }
            for w in &mut self.hw.pal_regs {
                w.state(io);
            }
            for w in &mut self.hw.pal_ram {
                w.state(io);
            }
            for w in &mut self.hw.v3t_ram {
                w.state(io);
            }
            let mut spr_idx = self.hw.sprite_buf_idx as u8;
            spr_idx.state(io);
            if io.loading() {
                self.hw.sprite_buf_idx = usize::from(spr_idx & 1);
            }
            for buf in &mut self.hw.sprite_bitmaps {
                for p in buf.iter_mut() {
                    p.state(io);
                }
            }
            self.hw.hit.state(io);
            self.hw.rtc.state(io);
            self.hw.ymz.state(io);
            self.hw.pending_irqs.state(io);
            for p in &mut self.hw.paddle_pos {
                p.state(io);
            }
            self.hw.use_spc_bright.state(io);
            self.hw.use_v3_bright.state(io);
            self.hw.bright_spc_r.state(io);
            self.hw.bright_spc_g.state(io);
            self.hw.bright_spc_b.state(io);
            self.hw.bright_spc_r_trans.state(io);
            self.hw.bright_spc_g_trans.state(io);
            self.hw.bright_spc_b_trans.state(io);
            self.hw.bright_v3_r.state(io);
            self.hw.bright_v3_g.state(io);
            self.hw.bright_v3_b.state(io);
            self.hw.bright_v3_r_trans.state(io);
            self.hw.bright_v3_g_trans.state(io);
            self.hw.bright_v3_b_trans.state(io);
            self.hw.alt_enable_bg.state(io);
            self.hw.alt_enable_sprites.state(io);
            self.ymz_frac.state(io);
            self.out_frac.state(io);
            self.t15_acc.state(io);
            self.t11_acc.state(io);
            self.t9_acc.state(io);
            self.rtc_frame_acc.state(io);
            self.frame_count.state(io);
            self.mixer.state(io);

            if io.loading() {
                // Reconstruct cached derived state from serialized registers/RAM.
                self.hw.spc_changed = true;
                self.hw.v3_changed = true;
                self.hw.flush_palette_updates();
                for (i, &w) in self.hw.v3t_ram.iter().enumerate() {
                    let off = i * 4;
                    self.hw.tiles1_rom[off..off + 4].copy_from_slice(&w.to_be_bytes());
                }
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.hw.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(NVRAM_SIZE);
        self.hw.nvram[..n].copy_from_slice(&data[..n]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }
}

/// Factory function registered in `sh2_arcade::drivers()`.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SuprnovaDriver::new(rom_set, config)?))
}
