//! Namco Xevious / Super Xevious / Battles (`xevious`, `xeviousa`, `xeviousb`,
//! `xeviousc`, `xeviousd`, `sxevious`, `sxeviousj`, `xevios`, `battles`, `battles2`)
//! arcade board driver.
//!
//! Hardware architecture (audited BSD-3-Clause MAME `mame0289` `src/mame/namco/galaga.cpp`,
//! `src/mame/namco/xevious.cpp`, `src/mame/namco/xevious.h`, `src/mame/namco/galaga_a.cpp`):
//! - CPUs: Three Zilog Z80 processors (Main, Sub/Motion, and Sound) all clocked at
//!   `3.072 MHz` (`18.432 MHz / 6`), sharing RAM and video memory, `~60.606061 Hz` frame rate.
//! - Custom ICs: Namco 06xx bus controller (`0x7000..=0x7100`), Namco 51xx input/credit
//!   MCU HLE (`CS0`), Namco 50xx score/protection MCU HLE (`CS2`), and Namco 54xx
//!   3-channel bandpass explosion synthesizer (`CS3`).
//! - Video: `288 x 224` native (`Orientation::Rotate90`), scrolling 64x32 2bpp background
//!   tilemap (`gfx2` + `gfx4` ROM map lookup at `0xF000..=0xFFFF`), 64 3bpp 16x16/32x32
//!   sprites (`gfx3`), scrolling 64x32 1bpp foreground overlay (`gfx1`), and 128-entry
//!   12-bit RGB PROM palette (`220/470/1000/2200` ohm resistor ladder).
//! - Audio: 3-voice `forge-namco-wsg` clocked at native `96,000 Hz` (`1584` samples/frame)
//!   resampled via `AudioMixer::mix_resampled_mono`, mixed with Namco 54xx discrete output.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_namco_wsg::NamcoWsg;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::namco_common::{
    NAMCO_AUDIO_SAMPLES_PER_FRAME, NAMCO_CYCLES_PER_LINE, NAMCO_TOTAL_LINES, NAMCO_VBLANK_LINE,
    NAMCO_WSG_SAMPLES_PER_FRAME, NAMCO_WSG_TICKS_PER_LINE, Namco06xx, Namco50xxHle, Namco51xxHle,
};
use crate::golden::galaga::Namco54xxHle;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Namco Xevious hardware.
pub const DRIVER_ID: &str = "xevious";

#[inline]
fn bitswap_xevios_gfx3(b: u8) -> u8 {
    // bitswap<8>(b, 1, 3, 5, 7, 0, 2, 4, 6)
    (((b >> 1) & 1) << 7)
        | (((b >> 3) & 1) << 6)
        | (((b >> 5) & 1) << 5)
        | (((b >> 7) & 1) << 4)
        | ((b & 1) << 3)
        | (((b >> 2) & 1) << 2)
        | (((b >> 4) & 1) << 1)
        | ((b >> 6) & 1)
}

#[inline]
fn bitswap_xevios_gfx4(b: u8) -> u8 {
    // bitswap<8>(b, 3, 7, 5, 1, 2, 6, 4, 0)
    (((b >> 3) & 1) << 7)
        | (((b >> 7) & 1) << 6)
        | (((b >> 5) & 1) << 5)
        | (((b >> 1) & 1) << 4)
        | (((b >> 2) & 1) << 3)
        | (((b >> 6) & 1) << 2)
        | (((b >> 4) & 1) << 1)
        | (b & 1)
}

fn decode_xevious_fg(gfx1: &[u8]) -> Vec<[u8; 64]> {
    let count = (gfx1.len() / 8).max(512);
    let mut tiles = vec![[0u8; 64]; count];
    for (t, tile) in tiles.iter_mut().enumerate() {
        let base = t * 8;
        if base + 8 > gfx1.len() {
            break;
        }
        for y in 0..8usize {
            let b = gfx1[base + y];
            for x in 0..8usize {
                tile[y * 8 + x] = (b >> (7 - x)) & 1;
            }
        }
    }
    tiles
}

fn decode_xevious_bg(gfx2: &[u8]) -> Vec<[u8; 64]> {
    let half = gfx2.len() / 2;
    let count = (half / 8).max(512);
    let mut tiles = vec![[0u8; 64]; count];
    for (t, tile) in tiles.iter_mut().enumerate() {
        let base = t * 8;
        if base + 8 > half {
            break;
        }
        for y in 0..8usize {
            let p0_byte = gfx2[base + y];
            let p1_byte = gfx2[half + base + y];
            for x in 0..8usize {
                let shift = 7 - x;
                let p0 = (p0_byte >> shift) & 1;
                let p1 = (p1_byte >> shift) & 1;
                tile[y * 8 + x] = (p0 << 1) | p1;
            }
        }
    }
    tiles
}

fn decode_xevious_sprites(gfx3_raw: &[u8], xevios_swap: bool) -> Vec<[u8; 256]> {
    let mut gfx3 = vec![0u8; 0xA000];
    let n = gfx3_raw.len().min(0xA000);
    gfx3[..n].copy_from_slice(&gfx3_raw[..n]);

    if xevios_swap {
        for b in &mut gfx3[0x5000..0x7000] {
            *b = bitswap_xevios_gfx3(*b);
        }
    }

    // init_xevious: unpack upper nibbles of plane 2 (0x5000..0x7000 -> 0x7000..0x9000)
    for i in 0..0x2000usize {
        gfx3[0x7000 + i] = gfx3[0x5000 + i] >> 4;
    }

    let half = 0x5000usize;
    let count = half / 64; // 320 sprites
    let mut sprites = vec![[0u8; 256]; count];
    const X_OFF: [usize; 4] = [0, 8, 16, 24];
    for (s, sprite) in sprites.iter_mut().enumerate() {
        let base = s * 64;
        for y in 0..16usize {
            let row_off = if y < 8 { y } else { 32 + (y - 8) };
            for (chunk, &xo) in X_OFF.iter().enumerate() {
                let b01 = gfx3[base + row_off + xo];
                let b2 = gfx3[half + base + row_off + xo];
                for bx in 0..4usize {
                    let p0 = (b2 >> (3 - bx)) & 1; // plane 0 (bit 2, RGN_FRAC(1,2)+4)
                    let p1 = (b01 >> (7 - bx)) & 1; // plane 1 (bit 1, offset 0)
                    let p2 = (b01 >> (3 - bx)) & 1; // plane 2 (bit 0, offset 4)
                    sprite[y * 16 + chunk * 4 + bx] = (p0 << 2) | (p1 << 1) | p2;
                }
            }
        }
    }
    sprites
}

fn decode_xevious_palette(proms: &[u8]) -> ([[u8; 4]; 129], [u8; 512], [u8; 512]) {
    let mut palette = [[0, 0, 0, 0xFF]; 129];
    for (i, slot) in palette.iter_mut().take(128).enumerate() {
        let rp = proms.get(i).copied().unwrap_or(0);
        let gp = proms.get(256 + i).copied().unwrap_or(0);
        let bp = proms.get(512 + i).copied().unwrap_or(0);
        let r = 0x0E * (rp & 1)
            + 0x1F * ((rp >> 1) & 1)
            + 0x43 * ((rp >> 2) & 1)
            + 0x8F * ((rp >> 3) & 1);
        let g = 0x0E * (gp & 1)
            + 0x1F * ((gp >> 1) & 1)
            + 0x43 * ((gp >> 2) & 1)
            + 0x8F * ((gp >> 3) & 1);
        let b = 0x0E * (bp & 1)
            + 0x1F * ((bp >> 1) & 1)
            + 0x43 * ((bp >> 2) & 1)
            + 0x8F * ((bp >> 3) & 1);
        *slot = [r, g, b, 0xFF];
    }
    palette[0x80] = [0, 0, 0, 0xFF];

    // Background tile lookup table (512 entries = 128 colors x 4 pens)
    // Low nibbles at 0x300..0x500, high nibbles at 0x500..0x700
    let mut bg_lut = [0u8; 512];
    for (i, slot) in bg_lut.iter_mut().enumerate() {
        let lo = proms.get(0x300 + i).copied().unwrap_or(0) & 0x0F;
        let hi = proms.get(0x500 + i).copied().unwrap_or(0) & 0x0F;
        *slot = (lo | (hi << 4)) & 0x7F;
    }

    // Sprite lookup table (512 entries = 64 colors x 8 pens)
    // Low nibbles at 0x700..0x900, high nibbles at 0x900..0xB00; bit 7 clear => transparent (0x80)
    let mut sprite_lut = [0x80u8; 512];
    for (i, slot) in sprite_lut.iter_mut().enumerate() {
        let lo = proms.get(0x700 + i).copied().unwrap_or(0) & 0x0F;
        let hi = proms.get(0x900 + i).copied().unwrap_or(0) & 0x0F;
        let c = lo | (hi << 4);
        *slot = if (c & 0x80) != 0 { c & 0x7F } else { 0x80 };
    }

    (palette, bg_lut, sprite_lut)
}

/// Shared memory and custom-chip state accessed by all three Xevious Z80 CPUs.
struct XeviousShared {
    share1: [u8; 0x0800],
    sr1: [u8; 0x0800],
    sr2: [u8; 0x0800],
    sr3: [u8; 0x0800],
    fg_colorram: [u8; 0x0800],
    bg_colorram: [u8; 0x0800],
    fg_videoram: [u8; 0x0800],
    bg_videoram: [u8; 0x0800],
    wsg: NamcoWsg,
    n06: Namco06xx,
    n50: Namco50xxHle,
    n51: Namco51xxHle,
    n54: Namco54xxHle,
    bs: [u8; 2],
    bg_scrollx: i32,
    fg_scrollx: i32,
    bg_scrolly: i32,
    fg_scrolly: i32,
    flip_screen: bool,
    main_irq_mask: bool,
    main_irq_pending: bool,
    sub_irq_mask: bool,
    sub_irq_pending: bool,
    sub2_nmi_mask: bool,
    sub_reset_n: bool,
    sub_reset_edge: bool,
    in0: u8,
    in1: u8,
    dswa: u8,
    dswb: u8,
}

impl Stateful for XeviousShared {
    fn state(&mut self, io: &mut StateIo) {
        self.share1.state(io);
        self.sr1.state(io);
        self.sr2.state(io);
        self.sr3.state(io);
        self.fg_colorram.state(io);
        self.bg_colorram.state(io);
        self.fg_videoram.state(io);
        self.bg_videoram.state(io);
        self.wsg.state(io);
        self.n06.state(io);
        self.n50.state(io);
        self.n51.state(io);
        self.n54.state(io);
        self.bs.state(io);
        self.bg_scrollx.state(io);
        self.fg_scrollx.state(io);
        self.bg_scrolly.state(io);
        self.fg_scrolly.state(io);
        self.flip_screen.state(io);
        self.main_irq_mask.state(io);
        self.main_irq_pending.state(io);
        self.sub_irq_mask.state(io);
        self.sub_irq_pending.state(io);
        self.sub2_nmi_mask.state(io);
        self.sub_reset_n.state(io);
        self.sub_reset_edge.state(io);
    }
}

struct XeviousCpuBus<'a> {
    cpu_idx: usize,
    rom: &'a [u8],
    gfx4: &'a [u8],
    shared: &'a mut XeviousShared,
}

impl XeviousCpuBus<'_> {
    fn read_bb(&self, offset: u16) -> u8 {
        let bs0 = usize::from(self.shared.bs[0]);
        let bs1 = usize::from(self.shared.bs[1]);
        let adr_2b = ((bs1 & 0x7E) << 6) | ((bs0 & 0xFE) >> 1);

        let rom2a = self.gfx4.get(adr_2b >> 1).copied().unwrap_or(0);
        let rom2b = self.gfx4.get(0x1000 + adr_2b).copied().unwrap_or(0);
        let dat1 = if (adr_2b & 1) != 0 {
            ((usize::from(rom2a) & 0xF0) << 4) | usize::from(rom2b)
        } else {
            ((usize::from(rom2a) & 0x0F) << 8) | usize::from(rom2b)
        };

        let mut adr_2c = ((dat1 & 0x1FF) << 2) | ((bs1 & 1) << 1) | (bs0 & 1);
        if (dat1 & 0x400) != 0 {
            adr_2c ^= 1;
        }
        if (dat1 & 0x200) != 0 {
            adr_2c ^= 2;
        }

        if (offset & 1) != 0 {
            self.gfx4.get(0x3000 + (adr_2c | 0x800)).copied().unwrap_or(0)
        } else {
            let mut dat2 = self.gfx4.get(0x3000 + adr_2c).copied().unwrap_or(0);
            // Swap bits 6 and 7
            let b6 = (dat2 >> 6) & 1;
            let b7 = (dat2 >> 7) & 1;
            dat2 = (dat2 & 0x3F) | (b6 << 7) | (b7 << 6);
            if (dat1 & 0x400) != 0 {
                dat2 ^= 0x40;
            }
            if (dat1 & 0x200) != 0 {
                dat2 ^= 0x80;
            }
            dat2
        }
    }
}

impl Bus for XeviousCpuBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x6800..=0x6807 => {
                let off = address & 7;
                let bit0 = (self.shared.dswb >> off) & 1;
                let bit1 = (self.shared.dswa >> off) & 1;
                bit0 | (bit1 << 1)
            }
            0x7000..=0x70FF => {
                if !self.shared.n06.is_read() {
                    return 0x00;
                }
                let cs = self.shared.n06.cs_mask();
                let mut res = 0xFF;
                if (cs & 0x01) != 0 {
                    res &= self.shared.n51.read_next();
                }
                if (cs & 0x04) != 0 {
                    res &= self.shared.n50.read_next();
                }
                res
            }
            0x7100 => self.shared.n06.control,
            0x7800..=0x7FFF => self.shared.share1[usize::from(address - 0x7800)],
            0x8000..=0x87FF => self.shared.sr1[usize::from(address - 0x8000)],
            0x9000..=0x97FF => self.shared.sr2[usize::from(address - 0x9000)],
            0xA000..=0xA7FF => self.shared.sr3[usize::from(address - 0xA000)],
            0xB000..=0xB7FF => self.shared.fg_colorram[usize::from(address - 0xB000)],
            0xB800..=0xBFFF => self.shared.bg_colorram[usize::from(address - 0xB800)],
            0xC000..=0xC7FF => self.shared.fg_videoram[usize::from(address - 0xC000)],
            0xC800..=0xCFFF => self.shared.bg_videoram[usize::from(address - 0xC800)],
            0xF000..=0xFFFF => self.read_bb(address - 0xF000),
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x6800..=0x681F => {
                self.shared.wsg.write_reg(usize::from(address - 0x6800), value);
            }
            0x6820..=0x6827 => {
                let bit = (value & 1) != 0;
                match address & 7 {
                    0 => {
                        self.shared.main_irq_mask = bit;
                        if !bit {
                            self.shared.main_irq_pending = false;
                        }
                    }
                    1 => {
                        self.shared.sub_irq_mask = bit;
                        if !bit {
                            self.shared.sub_irq_pending = false;
                        }
                    }
                    2 => {
                        self.shared.sub2_nmi_mask = !bit;
                    }
                    3 => {
                        let prev = self.shared.sub_reset_n;
                        self.shared.sub_reset_n = bit;
                        if !bit {
                            self.shared.n50.reset();
                            self.shared.n51.reset();
                            self.shared.n54.reset();
                        } else if !prev {
                            self.shared.n51.release_reset();
                            self.shared.sub_reset_edge = true;
                        }
                    }
                    _ => {}
                }
            }
            0x6830 => {} // watchdog
            0x7000..=0x70FF => {
                if !self.shared.n06.is_read() {
                    let cs = self.shared.n06.cs_mask();
                    if (cs & 0x01) != 0 {
                        self.shared.n51.write(value & 0x07);
                    }
                    if (cs & 0x04) != 0 {
                        self.shared.n50.write(value);
                    }
                    if (cs & 0x08) != 0 {
                        self.shared.n54.write(value);
                    }
                }
            }
            0x7100 => {
                let (is_read, cs) = self.shared.n06.write_ctrl(value);
                if is_read {
                    if (cs & 0x01) != 0 {
                        self.shared.n51.begin_read(self.shared.in0, self.shared.in1);
                    }
                    if (cs & 0x04) != 0 {
                        self.shared.n50.begin_read();
                    }
                }
            }
            0x7800..=0x7FFF => self.shared.share1[usize::from(address - 0x7800)] = value,
            0x8000..=0x87FF => self.shared.sr1[usize::from(address - 0x8000)] = value,
            0x9000..=0x97FF => self.shared.sr2[usize::from(address - 0x9000)] = value,
            0xA000..=0xA7FF => self.shared.sr3[usize::from(address - 0xA000)] = value,
            0xB000..=0xB7FF => self.shared.fg_colorram[usize::from(address - 0xB000)] = value,
            0xB800..=0xBFFF => self.shared.bg_colorram[usize::from(address - 0xB800)] = value,
            0xC000..=0xC7FF => self.shared.fg_videoram[usize::from(address - 0xC000)] = value,
            0xC800..=0xCFFF => self.shared.bg_videoram[usize::from(address - 0xC800)] = value,
            0xD000..=0xD07F => {
                let off = address - 0xD000;
                let scroll = i32::from(value) + ((i32::from(off) & 1) << 8);
                match (off & 0xF0) >> 4 {
                    0 => self.shared.bg_scrollx = scroll,
                    1 => self.shared.fg_scrollx = scroll,
                    2 => self.shared.bg_scrolly = scroll,
                    3 => self.shared.fg_scrolly = scroll,
                    7 => self.shared.flip_screen = (scroll & 1) != 0,
                    _ => {}
                }
            }
            0xF000..=0xFFFF => {
                self.shared.bs[usize::from(address & 1)] = value;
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
        match self.cpu_idx {
            0 => self.shared.main_irq_pending,
            1 => self.shared.sub_irq_pending,
            _ => false,
        }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        match self.cpu_idx {
            0 => self.shared.main_irq_pending = false,
            1 => self.shared.sub_irq_pending = false,
            _ => {}
        }
        0xFF
    }
}

/// Namco Xevious / Super Xevious 3-Z80 arcade board driver.
pub struct XeviousDriver {
    desc: &'static RomSetDesc,
    rom_main: Vec<u8>,
    rom_sub: Vec<u8>,
    rom_sub2: Vec<u8>,
    gfx4: Vec<u8>,
    fg_tiles: Vec<[u8; 64]>,
    bg_tiles: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    palette: [[u8; 4]; 129],
    bg_lut: [u8; 512],
    sprite_lut: [u8; 512],
    main_cpu: Cpu,
    sub_cpu: Cpu,
    sub2_cpu: Cpu,
    shared: XeviousShared,
    fb: Framebuffer,
    mixer: AudioMixer,
    wsg_buf: Vec<i16>,
    n54_buf: Vec<i16>,
    config: DriverConfig,
}

impl XeviousDriver {
    /// Creates a new Xevious driver from a validated ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error string if required Xevious ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let rom_main = rom_set.require_region("maincpu")?.to_vec();
        let rom_sub = rom_set.require_region("sub")?.to_vec();
        let rom_sub2 = rom_set.require_region("sub2")?.to_vec();
        let gfx1 = rom_set.require_region("gfx1")?;
        let gfx2 = rom_set.require_region("gfx2")?;
        let gfx3 = rom_set.require_region("gfx3")?;
        let gfx4_raw = rom_set.require_region("gfx4")?;
        let proms = rom_set.require_region("proms")?;
        let namco = rom_set.require_region("namco")?;

        let xevios_swap = matches!(rom_set.desc.shortname, "xevios" | "battles2");
        let mut gfx4 = vec![0u8; 0x4000];
        let g4_len = gfx4_raw.len().min(0x4000);
        gfx4[..g4_len].copy_from_slice(&gfx4_raw[..g4_len]);
        if xevios_swap {
            for b in &mut gfx4[0..0x1000] {
                *b = bitswap_xevios_gfx4(*b);
            }
        }

        let fg_tiles = decode_xevious_fg(gfx1);
        let bg_tiles = decode_xevious_bg(gfx2);
        let sprites = decode_xevious_sprites(gfx3, xevios_swap);
        let (palette, bg_lut, sprite_lut) = decode_xevious_palette(proms);

        let shared = XeviousShared {
            share1: [0; 0x0800],
            sr1: [0; 0x0800],
            sr2: [0; 0x0800],
            sr3: [0; 0x0800],
            fg_colorram: [0; 0x0800],
            bg_colorram: [0; 0x0800],
            fg_videoram: [0; 0x0800],
            bg_videoram: [0; 0x0800],
            wsg: NamcoWsg::new_3voice(namco),
            n06: Namco06xx::new(64),
            n50: Namco50xxHle::new(),
            n51: Namco51xxHle::new(),
            n54: Namco54xxHle::new(),
            bs: [0; 2],
            bg_scrollx: 0,
            fg_scrollx: 0,
            bg_scrolly: 0,
            fg_scrolly: 0,
            flip_screen: false,
            main_irq_mask: false,
            main_irq_pending: false,
            sub_irq_mask: false,
            sub_irq_pending: false,
            sub2_nmi_mask: false,
            sub_reset_n: false,
            sub_reset_edge: false,
            in0: 0xFF,
            in1: 0xFF,
            dswa: 0xFF,
            dswb: 0xFF,
        };

        Ok(Self {
            desc: rom_set.desc,
            rom_main,
            rom_sub,
            rom_sub2,
            gfx4,
            fg_tiles,
            bg_tiles,
            sprites,
            palette,
            bg_lut,
            sprite_lut,
            main_cpu: crate::z80::power_on(),
            sub_cpu: crate::z80::power_on(),
            sub2_cpu: crate::z80::power_on(),
            shared,
            fb: Framebuffer::new(288, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            wsg_buf: Vec::with_capacity(NAMCO_WSG_SAMPLES_PER_FRAME),
            n54_buf: vec![0; NAMCO_AUDIO_SAMPLES_PER_FRAME],
            config: *config,
        })
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::UP) {
            in0 &= !0x01;
        }
        if p1.has(ArcadePad::RIGHT) {
            in0 &= !0x02;
        }
        if p1.has(ArcadePad::DOWN) {
            in0 &= !0x04;
        }
        if p1.has(ArcadePad::LEFT) {
            in0 &= !0x08;
        }
        if p2.has(ArcadePad::UP) {
            in0 &= !0x10;
        }
        if p2.has(ArcadePad::RIGHT) {
            in0 &= !0x20;
        }
        if p2.has(ArcadePad::DOWN) {
            in0 &= !0x40;
        }
        if p2.has(ArcadePad::LEFT) {
            in0 &= !0x80;
        }

        let mut in1 = 0xFFu8;
        if p1.has(ArcadePad::BTN1) {
            in1 &= !0x01;
        }
        if p2.has(ArcadePad::BTN1) {
            in1 &= !0x02;
        }
        if p1.has(ArcadePad::START) {
            in1 &= !0x04;
        }
        if p2.has(ArcadePad::START) {
            in1 &= !0x08;
        }
        if p1.has(ArcadePad::COIN) {
            in1 &= !0x10;
        }
        if p2.has(ArcadePad::COIN) {
            in1 &= !0x20;
        }
        if p1.has(ArcadePad::SERVICE) {
            in1 &= !0x40;
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            in1 &= !0x80;
        }

        // Factory defaults:
        // DSWA: Coin A 1C/1C (0x03), Bonus 20K/60K (0x1C), 3 lives (0x60), Upright (0x80) => 0xFF
        // DSWB: Flags Bonus Yes (0x02), Coin B 1C/1C (0x0C), Difficulty Normal (0x60), Freeze OFF (0x80) => 0xFF
        // Bits 0 and 4 of DSWB are live P1/P2 BTN2 (bomb) inputs, active-LOW!
        let dswa = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            0xFF
        };

        let mut dswb = if input.dip_b != 0 {
            input.dip_b | 0x11
        } else if self.config.dip_b != 0 {
            self.config.dip_b | 0x11
        } else {
            let diff = match self.config.difficulty {
                Difficulty::Default | Difficulty::Normal => 0x60,
                Difficulty::Easiest | Difficulty::Easy => 0x40,
                Difficulty::Hard => 0x20,
                Difficulty::Hardest => 0x00,
            };
            0x9F | diff
        };
        // Super Xevious has an inverted Freeze DIP on DSWB bit 7 (0 = Off, 1 = On).
        if matches!(self.desc.shortname, "sxevious" | "sxeviousj") {
            dswb &= !0x80;
        }

        if p1.has(ArcadePad::BTN2) {
            dswb &= !0x01;
        }
        if p2.has(ArcadePad::BTN2) {
            dswb &= !0x10;
        }

        self.shared.in0 = in0;
        self.shared.in1 = in1;
        self.shared.dswa = dswa;
        self.shared.dswb = dswb;
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_sprite_tile(
        sprites: &[[u8; 256]],
        sprite_lut: &[u8; 512],
        palette: &[[u8; 4]; 129],
        rgba: &mut [u8],
        code: usize,
        color: usize,
        flipx: bool,
        flipy: bool,
        sx: i32,
        sy: i32,
    ) {
        let spr = &sprites[code % sprites.len()];
        let lut_base = (color & 0x3F) * 8;
        for py in 0..16usize {
            let dy = sy + py as i32;
            if !(0..224).contains(&dy) {
                continue;
            }
            let src_y = if flipy { 15 - py } else { py };
            let row_ptr = (dy as usize) * 288 * 4;
            for px in 0..16usize {
                let dx = sx + px as i32;
                if !(0..288).contains(&dx) {
                    continue;
                }
                let src_x = if flipx { 15 - px } else { px };
                let pen = usize::from(spr[src_y * 16 + src_x]);
                let pal_idx = usize::from(sprite_lut[lut_base + pen]);
                if pal_idx == 0x80 {
                    continue;
                }
                let off = row_ptr + (dx as usize) * 4;
                rgba[off..off + 4].copy_from_slice(&palette[pal_idx]);
            }
        }
    }

    fn render_video(&mut self) {
        let rgba = self.fb.rgba_mut();
        let flip = self.shared.flip_screen;

        // 1. Background 64x32 scrolling tilemap (`scrolldx(-20, 288+27)`, `scrolldy(-16, -16)`).
        // In MAME tilemap_t, screen origin offset `dx`/`dy` is subtracted from scroll when unflipped
        // (`map = pos + scroll - d`), and flipped maps `(W - 1 - pos + scroll + d_flipped)`.
        let bg_sx =
            if flip { self.shared.bg_scrollx + 288 + 27 } else { self.shared.bg_scrollx + 20 };
        let bg_sy = if flip { self.shared.bg_scrolly - 16 } else { self.shared.bg_scrolly + 16 };

        for y in 0..224usize {
            let map_y = if flip { (255 - y as i32 + bg_sy) & 255 } else { (y as i32 + bg_sy) & 255 }
                as usize;
            let ty = map_y >> 3;
            let py_raw = map_y & 7;
            let row_ptr = y * 288 * 4;
            for x in 0..288usize {
                let map_x =
                    if flip { (511 - x as i32 + bg_sx) & 511 } else { (x as i32 + bg_sx) & 511 }
                        as usize;
                let tx = map_x >> 3;
                let px_raw = map_x & 7;
                let tile_idx = (ty << 6) | tx;
                let code = usize::from(self.shared.bg_videoram[tile_idx]);
                let attr = self.shared.bg_colorram[tile_idx];
                let color = usize::from(
                    ((attr & 0x3C) >> 2) | (((code as u8) & 0x80) >> 3) | ((attr & 0x03) << 5),
                );
                let tile_code = (code + (usize::from(attr & 1) << 8)) % self.bg_tiles.len();
                // `TILE_FLIPYX((attr & 0xc0) >> 6)`: bit 6 flips X, bit 7 flips Y.
                let fx = (attr & 0x40) != 0;
                let fy = (attr & 0x80) != 0;
                let src_y = if fy { 7 - py_raw } else { py_raw };
                let src_x = if fx { 7 - px_raw } else { px_raw };
                let pen = usize::from(self.bg_tiles[tile_code][src_y * 8 + src_x]);
                let pal_idx = usize::from(self.bg_lut[(color & 0x7F) * 4 + pen]);
                let off = row_ptr + x * 4;
                rgba[off..off + 4].copy_from_slice(&self.palette[pal_idx]);
            }
        }

        // 2. Hardware sprites (64 entries at sr3/sr1/sr2[0x780..0x800])
        let spr_code = &self.shared.sr3[0x780..0x800];
        let spr_pos = &self.shared.sr1[0x780..0x800];
        let spr_attr = &self.shared.sr2[0x780..0x800];

        for offs in (0..0x80usize).step_by(2) {
            if (spr_code[offs + 1] & 0x40) != 0 {
                continue;
            }
            let mut code = if (spr_attr[offs] & 0x80) != 0 {
                usize::from(spr_code[offs] & 0x3F) + 0x100
            } else {
                usize::from(spr_code[offs])
            };
            let color = usize::from(spr_code[offs + 1] & 0x7F);
            let mut flipx = (spr_attr[offs] & 0x04) != 0;
            let mut flipy = (spr_attr[offs] & 0x08) != 0;
            let sx = i32::from(spr_pos[offs + 1]) - 40 + 0x100 * i32::from(spr_attr[offs + 1] & 1);
            let sy = 28 * 8 - i32::from(spr_pos[offs]) - 1;

            if flip {
                flipx = !flipx;
                flipy = !flipy;
            }

            if (spr_attr[offs] & 2) != 0 {
                if (spr_attr[offs] & 1) != 0 {
                    code &= !3;
                    Self::draw_sprite_tile(
                        &self.sprites,
                        &self.sprite_lut,
                        &self.palette,
                        rgba,
                        code + 3,
                        color,
                        flipx,
                        flipy,
                        if flipx { sx } else { sx + 16 },
                        if flipy { sy - 16 } else { sy },
                    );
                    Self::draw_sprite_tile(
                        &self.sprites,
                        &self.sprite_lut,
                        &self.palette,
                        rgba,
                        code + 1,
                        color,
                        flipx,
                        flipy,
                        if flipx { sx } else { sx + 16 },
                        if flipy { sy } else { sy - 16 },
                    );
                }
                code &= !2;
                Self::draw_sprite_tile(
                    &self.sprites,
                    &self.sprite_lut,
                    &self.palette,
                    rgba,
                    code + 2,
                    color,
                    flipx,
                    flipy,
                    if flipx { sx + 16 } else { sx },
                    if flipy { sy - 16 } else { sy },
                );
                Self::draw_sprite_tile(
                    &self.sprites,
                    &self.sprite_lut,
                    &self.palette,
                    rgba,
                    code,
                    color,
                    flipx,
                    flipy,
                    if flipx { sx + 16 } else { sx },
                    if flipy { sy } else { sy - 16 },
                );
            } else if (spr_attr[offs] & 1) != 0 {
                code &= !1;
                Self::draw_sprite_tile(
                    &self.sprites,
                    &self.sprite_lut,
                    &self.palette,
                    rgba,
                    code,
                    color,
                    flipx,
                    flipy,
                    if flipx { sx + 16 } else { sx },
                    if flipy { sy - 16 } else { sy },
                );
                Self::draw_sprite_tile(
                    &self.sprites,
                    &self.sprite_lut,
                    &self.palette,
                    rgba,
                    code + 1,
                    color,
                    flipx,
                    flipy,
                    if flipx { sx } else { sx + 16 },
                    if flipy { sy - 16 } else { sy },
                );
            } else {
                Self::draw_sprite_tile(
                    &self.sprites,
                    &self.sprite_lut,
                    &self.palette,
                    rgba,
                    code,
                    color,
                    flipx,
                    flipy,
                    sx,
                    sy,
                );
            }
        }

        // 3. Foreground 64x32 1bpp overlay (`scrolldx(-32, 288+32)`, `scrolldy(-18, -10)`).
        let fg_sx =
            if flip { self.shared.fg_scrollx + 288 + 32 } else { self.shared.fg_scrollx + 32 };
        let fg_sy = if flip { self.shared.fg_scrolly - 10 } else { self.shared.fg_scrolly + 18 };

        for y in 0..224usize {
            let map_y = if flip { (255 - y as i32 + fg_sy) & 255 } else { (y as i32 + fg_sy) & 255 }
                as usize;
            let ty = map_y >> 3;
            let py_raw = map_y & 7;
            let row_ptr = y * 288 * 4;
            for x in 0..288usize {
                let map_x =
                    if flip { (511 - x as i32 + fg_sx) & 511 } else { (x as i32 + fg_sx) & 511 }
                        as usize;
                let tx = map_x >> 3;
                let px_raw = map_x & 7;
                let tile_idx = (ty << 6) | tx;
                let code =
                    usize::from(self.shared.fg_videoram[tile_idx]) | if flip { 0x100 } else { 0 };
                let attr = self.shared.fg_colorram[tile_idx];
                let color = usize::from(((attr & 0x03) << 4) | ((attr & 0x3C) >> 2));
                // Bit 6 flips X (with the screen's flip), bit 7 flips Y.
                let fx = ((attr & 0x40) != 0) ^ flip;
                let fy = (attr & 0x80) != 0;
                let src_y = if fy { 7 - py_raw } else { py_raw };
                let src_x = if fx { 7 - px_raw } else { px_raw };
                if self.fg_tiles[code % self.fg_tiles.len()][src_y * 8 + src_x] == 0 {
                    continue;
                }
                let off = row_ptr + x * 4;
                rgba[off..off + 4].copy_from_slice(&self.palette[color & 0x3F]);
            }
        }
    }
}

/// Registry constructor for [`XeviousDriver`].
///
/// # Errors
/// Returns an error string if required Xevious ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(XeviousDriver::new(rom_set, config)?))
}

impl ArcadeDriver for XeviousDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Namco Xevious (3x Z80 @ 3.072 MHz, Namco WSG + 06xx/50xx/51xx/54xx HLE, 288x224 Rotate90)"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let slice_cycles = (NAMCO_CYCLES_PER_LINE * speed) / 100;
        self.wsg_buf.clear();

        for line in 0..NAMCO_TOTAL_LINES {
            let main_target = self.main_cpu.cycles() + slice_cycles;
            {
                let mut bus = XeviousCpuBus {
                    cpu_idx: 0,
                    rom: &self.rom_main,
                    gfx4: &self.gfx4,
                    shared: &mut self.shared,
                };
                self.main_cpu.run(&mut bus, main_target);
            }

            if self.shared.sub_reset_edge {
                self.shared.sub_reset_edge = false;
                self.sub_cpu.reset();
                self.sub2_cpu.reset();
            }

            self.shared.n51.tick(slice_cycles as u32);
            if self.shared.n06.tick(slice_cycles as u32) {
                self.main_cpu.nmi();
            }

            if self.shared.sub_reset_n {
                let sub_target = self.sub_cpu.cycles() + slice_cycles;
                {
                    let mut bus = XeviousCpuBus {
                        cpu_idx: 1,
                        rom: &self.rom_sub,
                        gfx4: &self.gfx4,
                        shared: &mut self.shared,
                    };
                    self.sub_cpu.run(&mut bus, sub_target);
                }

                let sub2_target = self.sub2_cpu.cycles() + slice_cycles;
                {
                    let mut bus = XeviousCpuBus {
                        cpu_idx: 2,
                        rom: &self.rom_sub2,
                        gfx4: &self.gfx4,
                        shared: &mut self.shared,
                    };
                    self.sub2_cpu.run(&mut bus, sub2_target);
                }
            }

            if (line == 64 || line == 192) && self.shared.sub_reset_n && self.shared.sub2_nmi_mask {
                self.sub2_cpu.nmi();
            }

            if line == NAMCO_VBLANK_LINE {
                if self.shared.main_irq_mask {
                    self.shared.main_irq_pending = true;
                }
                if self.shared.sub_reset_n && self.shared.sub_irq_mask {
                    self.shared.sub_irq_pending = true;
                }
            }

            for _ in 0..NAMCO_WSG_TICKS_PER_LINE {
                let raw = self.shared.wsg.tick_mono();
                if render_audio {
                    self.wsg_buf.push((raw * 64).clamp(-32_768, 32_767) as i16);
                }
            }
        }

        if render_video {
            self.render_video();
        }

        self.n54_buf.fill(0);
        self.shared.n54.mix_mono(&mut self.n54_buf);
        if render_audio {
            self.mixer.begin_frame(NAMCO_AUDIO_SAMPLES_PER_FRAME);
            self.mixer.mix_resampled_mono(&self.wsg_buf, 160);
            self.mixer.mix_mono(&self.n54_buf, 256);
            let _ = self.mixer.finish_frame(true);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.sub_cpu = crate::z80::power_on();
        self.sub2_cpu = crate::z80::power_on();
        self.shared.share1.fill(0);
        self.shared.sr1.fill(0);
        self.shared.sr2.fill(0);
        self.shared.sr3.fill(0);
        self.shared.fg_colorram.fill(0);
        self.shared.bg_colorram.fill(0);
        self.shared.fg_videoram.fill(0);
        self.shared.bg_videoram.fill(0);
        self.shared.wsg.reset(true);
        self.shared.n06.reset();
        self.shared.n50.reset();
        self.shared.n51.reset();
        self.shared.n54.reset();
        self.shared.bs = [0; 2];
        self.shared.bg_scrollx = 0;
        self.shared.fg_scrollx = 0;
        self.shared.bg_scrolly = 0;
        self.shared.fg_scrolly = 0;
        self.shared.flip_screen = false;
        self.shared.main_irq_mask = false;
        self.shared.main_irq_pending = false;
        self.shared.sub_irq_mask = false;
        self.shared.sub_irq_pending = false;
        self.shared.sub2_nmi_mask = false;
        self.shared.sub_reset_n = false;
        self.shared.sub_reset_edge = false;
        self.mixer.reset();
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

    fn fast_boot_frames(&self) -> usize {
        600
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"XEVI", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.sub2_cpu.state(io);
            self.shared.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            self.render_video();
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.share1)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn xevious_tilemap_scroll_offsets_match_mame_scrolldx_scrolldy() {
        // Verify unflipped and flip_screen symmetry for FG scrolldx(-32, 288+32)
        // and BG scrolldy(-16, -16).
        for scrollx in [0i32, 4, 137, 511] {
            let fg_sx_norm = scrollx + 32;
            let fg_sx_flip = scrollx + 288 + 32;
            for x in [0i32, 1, 144, 287] {
                let norm_map_x = (x + fg_sx_norm) & 511;
                let flipped_x = 287 - x;
                let flip_map_x = (511 - flipped_x + fg_sx_flip) & 511;
                assert_eq!(norm_map_x, flip_map_x, "scrollx={scrollx} x={x}");
            }
        }
        for scrolly in [0i32, 19, 128, 255] {
            let bg_sy_norm = scrolly + 16;
            let bg_sy_flip = scrolly - 16;
            for y in [0i32, 1, 112, 223] {
                let norm_map_y = (y + bg_sy_norm) & 255;
                let flipped_y = 223 - y;
                let flip_map_y = (255 - flipped_y + bg_sy_flip) & 255;
                assert_eq!(norm_map_y, flip_map_y, "scrolly={scrolly} y={y}");
            }
        }
    }
}
