//! Tehkan Lovely Cards / Lovely Poker / Pontoon arcade board driver
//! (`lvcards`, `lvcardsa`, `lvpoker`, `ponttehk`).
//!
//! Hardware overview (from audited MAME `mame0289` BSD-3-Clause `src/mame/tecmo/lvcards.cpp`,
//! copyright Zsolt Vasvari and Curt Coder):
//! - Main CPU: Zilog Z80 @ 4.608 MHz (`18.432 MHz / 4`), VBlank IRQ (hold/ack).
//!   `lvcardsa` uses per-address XOR + bit-permutation decryption on `0x0000..0x6000`
//!   (separate opcode and data tables).
//! - Audio: 1x AY-3-8910 / YM2149 @ 1.536 MHz (`18.432 MHz / 12`) on I/O ports `$00` (data R/W)
//!   and `$01` (address W), with DIP switch banks wired to Ports A and B.
//! - Video: `256 x 224` visible (`y = 16..240` of a `32 x 32` 8x8 tilemap), 4bpp packed-LSB
//!   tiles (`gfx_8x8x4_packed_lsb`), 256-entry color PROM palette (resistor-weighted for
//!   `lvcards`/`lvcardsa`/`lvpoker`, standard `RGB_444` for `ponttehk`).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{DcBlocker, DecodedGfx, dip_override, draw_tile, expand4};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Tehkan Lovely Cards / Poker / Pontoon hardware.
pub const DRIVER_ID: &str = "lvcards";

const SCREEN_W: usize = 256;
const SCREEN_H: usize = 224;
const VIS_Y_OFFSET: i32 = 16;

const MAIN_CLOCK_HZ: u64 = 18_432_000 / 4; // 4.608 MHz
const AY_CLOCK_HZ: u64 = 18_432_000 / 12; // 1.536 MHz
const REFRESH_HZ: u64 = 60;
const CYCLES_PER_FRAME: u64 = MAIN_CLOCK_HZ / REFRESH_HZ; // 76,800
const SAMPLES_PER_FRAME: usize = (DEFAULT_SAMPLE_RATE as u64 / REFRESH_HZ) as usize; // 735
const SLICES_PER_FRAME: usize = 30;

/// Constructs a boxed [`LvCardsBoard`] driver instance.
///
/// # Errors
/// Returns an error string if required ROM regions are missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(LvCardsBoard::new(roms, config)?))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    LvCards,
    LvCardsA,
    LvPoker,
    PontTehk,
}

impl Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "lvcardsa" => Self::LvCardsA,
            "lvpoker" => Self::LvPoker,
            "ponttehk" => Self::PontTehk,
            _ => Self::LvCards,
        }
    }

    const fn vram_base(self) -> u16 {
        match self {
            Self::PontTehk => 0x8000,
            Self::LvCards | Self::LvCardsA | Self::LvPoker => 0x9000,
        }
    }

    const fn has_upper_rom(self) -> bool {
        !matches!(self, Self::PontTehk)
    }

    const fn has_payout_pulse(self) -> bool {
        matches!(self, Self::LvPoker | Self::PontTehk)
    }

    const fn nvram_default_ff(self) -> bool {
        matches!(self, Self::LvCardsA | Self::LvPoker | Self::PontTehk)
    }
}

#[inline]
#[allow(clippy::too_many_arguments)]
const fn bitswap8(v: u8, b7: u8, b6: u8, b5: u8, b4: u8, b3: u8, b2: u8, b1: u8, b0: u8) -> u8 {
    (((v >> b7) & 1) << 7)
        | (((v >> b6) & 1) << 6)
        | (((v >> b5) & 1) << 5)
        | (((v >> b4) & 1) << 4)
        | (((v >> b3) & 1) << 3)
        | (((v >> b2) & 1) << 2)
        | (((v >> b1) & 1) << 1)
        | ((v >> b0) & 1)
}

/// Decrypts `lvcardsa` main CPU ROM `0x0000..0x6000` into `(opcodes, data)` vectors.
fn decrypt_lvcardsa(raw: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut opcodes = raw.to_vec();
    let mut data = raw.to_vec();
    let limit = raw.len().min(0x6000);

    for (i, &src) in raw.iter().enumerate().take(limit) {
        let op = match i & 0x1111 {
            0x0000 | 0x0111 | 0x1000 | 0x1101 => bitswap8(src ^ 0xA8, 7, 6, 3, 4, 5, 2, 1, 0),
            0x0001 | 0x0100 | 0x0101 | 0x1010 | 0x1011 | 0x1100 | 0x1111 => {
                bitswap8(src ^ 0xA8, 3, 6, 5, 4, 7, 2, 1, 0)
            }
            0x0010 | 0x0110 => bitswap8(src ^ 0x28, 5, 6, 3, 4, 7, 2, 1, 0),
            0x0011 => src ^ 0xA8,
            0x1001 | 0x1110 => bitswap8(src ^ 0x28, 5, 6, 7, 4, 3, 2, 1, 0),
            _ => src,
        };
        opcodes[i] = op;

        let dt = match i & 0x1111 {
            0x0000 | 0x0001 | 0x0101 | 0x1000 | 0x1011 | 0x1110 => {
                bitswap8(src ^ 0xA8, 3, 6, 5, 4, 7, 2, 1, 0)
            }
            0x0010 | 0x0110 => bitswap8(src ^ 0x28, 5, 6, 3, 4, 7, 2, 1, 0),
            0x0011 => src ^ 0xA8,
            0x0100 => bitswap8(src ^ 0xA8, 3, 6, 7, 4, 5, 2, 1, 0),
            0x0111 | 0x1100 | 0x1111 => bitswap8(src ^ 0xA8, 7, 6, 3, 4, 5, 2, 1, 0),
            0x1001 | 0x1010 | 0x1101 => bitswap8(src ^ 0x28, 5, 6, 7, 4, 3, 2, 1, 0),
            _ => src,
        };
        data[i] = dt;
    }

    (opcodes, data)
}

/// Unpacks raw contiguous `"tiles"` ROM region for `lvcards`, `lvcardsa`, and `lvpoker`
/// into MAME's 0x10000 split/reloaded layout.
fn unpack_lvcards_tiles(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; 0x10000];
    if raw.len() >= 0xC000 {
        // rom4: [0x0000..0x4000] -> 0x0000 (first 8K), 0x8000 (second 8K)
        out[0x0000..0x2000].copy_from_slice(&raw[0x0000..0x2000]);
        out[0x8000..0xA000].copy_from_slice(&raw[0x2000..0x4000]);
        // rom5: [0x4000..0x8000] -> 0x2000 (first 8K), 0xA000 (second 8K)
        out[0x2000..0x4000].copy_from_slice(&raw[0x4000..0x6000]);
        out[0xA000..0xC000].copy_from_slice(&raw[0x6000..0x8000]);
        // rom6: [0x8000..0xA000] -> 0x4000 and reloaded at 0xC000
        out[0x4000..0x6000].copy_from_slice(&raw[0x8000..0xA000]);
        out[0xC000..0xE000].copy_from_slice(&raw[0x8000..0xA000]);
        // rom7: [0xA000..0xC000] -> 0x6000 and reloaded at 0xE000
        out[0x6000..0x8000].copy_from_slice(&raw[0xA000..0xC000]);
        out[0xE000..0x10000].copy_from_slice(&raw[0xA000..0xC000]);
    } else {
        let len = raw.len().min(out.len());
        out[..len].copy_from_slice(&raw[..len]);
    }
    out
}

/// Decodes MAME `gfx_8x8x4_packed_lsb` tiles (32 bytes per 8x8 tile -> 64 chunky pixels).
fn decode_tiles_4bpp_lsb(rom: &[u8]) -> DecodedGfx {
    let count = rom.len() / 32;
    let mut pixels = vec![0u8; count * 64];
    for (i, &b) in rom[..count * 32].iter().enumerate() {
        pixels[i * 2] = b & 0x0F;
        pixels[i * 2 + 1] = b >> 4;
    }
    DecodedGfx { width: 8, height: 8, count, pixels }
}

/// Builds the 256-entry RGBA8888 palette from the 3x 256-byte color PROMs.
fn build_palette(proms: &[u8], variant: Variant) -> [[u8; 4]; 256] {
    let mut pal = [[0u8, 0u8, 0u8, 0xFFu8]; 256];
    for (i, slot) in pal.iter_mut().enumerate() {
        let pr = proms.get(i).copied().unwrap_or(0);
        let pg = proms.get(256 + i).copied().unwrap_or(0);
        let pb = proms.get(512 + i).copied().unwrap_or(0);
        if variant == Variant::PontTehk {
            *slot = [expand4(pr), expand4(pg), expand4(pb), 0xFF];
        } else {
            let chan = |v: u8| -> u8 {
                let b0 = i32::from(v & 0x11);
                let b1 = i32::from((v >> 1) & 0x11);
                let b2 = i32::from((v >> 2) & 0x11);
                let b3 = i32::from((v >> 3) & 0x11);
                (0x0E * b0 + 0x1F * b1 + 0x43 * b2 + 0x8F * b3) as u8
            };
            *slot = [chan(pr), chan(pg), chan(pb), 0xFF];
        }
    }
    pal
}

struct MainBus<'a> {
    variant: Variant,
    opcodes: &'a [u8],
    data_rom: &'a [u8],
    nvram: &'a mut [u8; 0x800],
    videoram: &'a mut [u8; 0x400],
    colorram: &'a mut [u8; 0x400],
    ay: &'a mut Ym2149,
    ay_addr: &'a mut u8,
    irq_pending: &'a mut bool,
    payout: &'a mut bool,
    pulse: &'a mut u8,
    in0: u8,
    in1: u8,
    in2: u8,
}

impl Z80Bus for MainBus<'_> {
    fn fetch(&mut self, addr: u16, at: u64) -> u8 {
        match addr {
            0x0000..=0x5FFF => self.opcodes.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0xC000..=0xDFFF if self.variant.has_upper_rom() => {
                self.opcodes.get(usize::from(addr)).copied().unwrap_or(0xFF)
            }
            _ => self.read(addr, at),
        }
    }

    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let vram_base = self.variant.vram_base();
        let cram_base = vram_base + 0x400;
        match addr {
            0x0000..=0x5FFF => self.data_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x6000..=0x67FF => self.nvram[usize::from(addr - 0x6000)],
            a if (vram_base..vram_base + 0x400).contains(&a) => {
                self.videoram[usize::from(a - vram_base)]
            }
            a if (cram_base..cram_base + 0x400).contains(&a) => {
                self.colorram[usize::from(a - cram_base)]
            }
            0xA000 => self.in0,
            0xA001 => self.in1,
            0xA002 => {
                let mut result = self.in2;
                if self.variant.has_payout_pulse() && *self.payout {
                    if *self.pulse < 3 {
                        result |= 0x40;
                        *self.pulse += 1;
                    } else {
                        *self.pulse = 0;
                    }
                }
                result
            }
            0xC000..=0xDFFF if self.variant.has_upper_rom() => {
                self.data_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        let vram_base = self.variant.vram_base();
        let cram_base = vram_base + 0x400;
        match addr {
            0x6000..=0x67FF => self.nvram[usize::from(addr - 0x6000)] = val,
            a if (vram_base..vram_base + 0x400).contains(&a) => {
                self.videoram[usize::from(a - vram_base)] = val;
            }
            a if (cram_base..cram_base + 0x400).contains(&a) => {
                self.colorram[usize::from(a - cram_base)] = val;
            }
            0xA001 => {
                // Lamp output latch.
            }
            0xA002 => match self.variant {
                Variant::LvPoker => {
                    *self.payout = matches!(val, 0x60 | 0xC0);
                }
                Variant::PontTehk => {
                    *self.payout = matches!(val, 0x60 | 0x80);
                }
                Variant::LvCards | Variant::LvCardsA => {}
            },
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if (port & 0xFF) == 0x00 { self.ay.read(*self.ay_addr) } else { 0xFF }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        // MAME ay8910_device::data_address_w: port 0x00 = data, port 0x01 = address.
        match port & 0xFF {
            0x00 => self.ay.write(*self.ay_addr, value),
            0x01 => *self.ay_addr = value & 0x0F,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

/// Tehkan Lovely Cards / Lovely Poker / Pontoon arcade board implementation.
pub struct LvCardsBoard {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,
    variant: Variant,

    // Immutable ROM and decoded graphics.
    opcodes: Vec<u8>,
    data_rom: Vec<u8>,
    tiles: DecodedGfx,
    palette: [[u8; 4]; 256],

    // Emulated CPU, memory, and hardware state.
    cpu: Z80Cpu,
    nvram: [u8; 0x800],
    videoram: [u8; 0x400],
    colorram: [u8; 0x400],
    irq_pending: bool,
    payout: bool,
    pulse: u8,
    coin1_prev: bool,
    coin1_pulse: u8,
    coin2_prev: bool,
    coin2_pulse: u8,

    // Audio state.
    ay: Ym2149,
    ay_addr: u8,
    ay_clock_accum: u64,
    dc_blocker: DcBlocker,
    ay_buf: Vec<i16>,
    mixer: AudioMixer,

    fb: Framebuffer,
}

impl LvCardsBoard {
    /// Creates a new [`LvCardsBoard`] from the loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`, `tiles`, `proms`) are missing.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = Variant::from_shortname(roms.desc.shortname);
        let raw_main = roms.require_region("maincpu")?;
        let raw_tiles = roms.require_region("tiles")?;
        let proms = roms.require_region("proms")?;

        let (opcodes, data_rom) = if variant == Variant::LvCardsA {
            decrypt_lvcardsa(raw_main)
        } else {
            (raw_main.to_vec(), raw_main.to_vec())
        };

        let unpacked_tiles = if variant == Variant::PontTehk {
            raw_tiles.to_vec()
        } else {
            unpack_lvcards_tiles(raw_tiles)
        };
        let tiles = decode_tiles_4bpp_lsb(&unpacked_tiles);
        let palette = build_palette(proms, variant);

        let nvram_fill = if variant.nvram_default_ff() { 0xFF } else { 0x00 };

        let mut board = Self {
            rom_set: roms.desc,
            config: *config,
            variant,
            opcodes,
            data_rom,
            tiles,
            palette,
            cpu: crate::z80::power_on(),
            nvram: [nvram_fill; 0x800],
            videoram: [0; 0x400],
            colorram: [0; 0x400],
            irq_pending: false,
            payout: false,
            pulse: 0,
            coin1_prev: false,
            coin1_pulse: 0,
            coin2_prev: false,
            coin2_pulse: 0,
            ay: Ym2149::ay38910(),
            ay_addr: 0,
            ay_clock_accum: 0,
            dc_blocker: DcBlocker::default(),
            ay_buf: Vec::with_capacity(SAMPLES_PER_FRAME),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            fb: Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32),
        };
        board.reset();
        Ok(board)
    }

    fn read_inputs(&mut self, input: &FrameInput) -> (u8, u8, u8, u8, u8) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let coin1_now = p1.has(ArcadePad::COIN);
        if coin1_now && !self.coin1_prev {
            self.coin1_pulse = 3;
        }
        self.coin1_prev = coin1_now;
        let coin1_active = self.coin1_pulse > 0;
        if self.coin1_pulse > 0 {
            self.coin1_pulse -= 1;
        }

        let coin2_now = p2.has(ArcadePad::COIN);
        if coin2_now && !self.coin2_prev {
            self.coin2_pulse = 3;
        }
        self.coin2_prev = coin2_now;
        let coin2_active = self.coin2_pulse > 0;
        if self.coin2_pulse > 0 {
            self.coin2_pulse -= 1;
        }

        let mut in0 = 0xFFu8;
        if input.service_active || p1.has(ArcadePad::TEST) {
            in0 &= !0x01;
        }
        if p1.has(ArcadePad::SERVICE) {
            in0 &= !0x02;
        }

        let mut in1 = 0xFFu8;
        let mut in2;
        let (default_dsw0, default_dsw1);

        match self.variant {
            Variant::LvCards | Variant::LvCardsA => {
                if p1.has(ArcadePad::UP) {
                    in0 &= !0x40; // Red / High
                }
                if p1.has(ArcadePad::DOWN) {
                    in0 &= !0x80; // Black / Low
                }
                if p1.has(ArcadePad::BTN1) {
                    in1 &= !0x01; // Hold 1
                }
                if p1.has(ArcadePad::BTN2) {
                    in1 &= !0x02; // Hold 2
                }
                if p1.has(ArcadePad::BTN3) {
                    in1 &= !0x04; // Hold 3
                }
                if p1.has(ArcadePad::BTN4) {
                    in1 &= !0x08; // Hold 4
                }
                if p1.has(ArcadePad::BTN5) {
                    in1 &= !0x10; // Hold 5
                }
                if p1.has(ArcadePad::START) {
                    in1 &= !0x20; // Deal / Double
                }
                if p1.has(ArcadePad::BTN6) || p1.has(ArcadePad::RIGHT) {
                    in1 &= !0x40; // Bet
                }
                in2 = 0xFF;
                if p1.has(ArcadePad::LEFT) {
                    in2 &= !0x02; // Cancel / Take Score
                }
                if coin1_active {
                    in2 &= !0x10; // Coin 1
                }
                default_dsw0 = 0xFF;
                default_dsw1 = 0xFF;
            }
            Variant::LvPoker => {
                if p1.has(ArcadePad::UP) {
                    in0 &= !0x40; // Red / High
                }
                if p1.has(ArcadePad::DOWN) {
                    in0 &= !0x80; // Black / Low
                }
                if p1.has(ArcadePad::BTN1) {
                    in1 &= !0x01; // Hold 1
                }
                if p1.has(ArcadePad::BTN2) {
                    in1 &= !0x02; // Hold 2
                }
                if p1.has(ArcadePad::BTN3) {
                    in1 &= !0x04; // Hold 3
                }
                if p1.has(ArcadePad::BTN4) {
                    in1 &= !0x08; // Hold 4
                }
                if p1.has(ArcadePad::BTN5) {
                    in1 &= !0x10; // Hold 5
                }
                if p1.has(ArcadePad::START) {
                    in1 &= !0x20; // Deal / Double
                }
                if p1.has(ArcadePad::BTN6) || p1.has(ArcadePad::RIGHT) {
                    in1 &= !0x40; // Bet
                }
                // Bits 0..4 active-low, bits 5..7 active-high.
                in2 = 0x1F;
                if p1.has(ArcadePad::LEFT) {
                    in2 &= !0x02; // Cancel / Take Score
                }
                if coin1_active {
                    in2 &= !0x04; // Coin 1
                }
                if coin2_active {
                    in2 &= !0x08; // Coin 2
                }
                default_dsw0 = 0xBF;
                default_dsw1 = 0xF6;
            }
            Variant::PontTehk => {
                if p1.has(ArcadePad::BTN3) {
                    in1 &= !0x08; // Bonus Game
                }
                if p1.has(ArcadePad::BTN2) {
                    in1 &= !0x10; // Stand
                }
                if p1.has(ArcadePad::BTN1) || p1.has(ArcadePad::START) {
                    in1 &= !0x20; // Hit
                }
                if p1.has(ArcadePad::BTN4) || p1.has(ArcadePad::RIGHT) {
                    in1 &= !0x40; // Use Credit
                }
                if p1.has(ArcadePad::BTN5) || p1.has(ArcadePad::LEFT) {
                    in1 &= !0x80; // Remove Credit
                }
                // Bits 0..4 and 7 active-low, bits 5..6 active-high.
                in2 = 0x9F;
                if coin2_active {
                    in2 &= !0x04; // Coin 2
                }
                if coin1_active {
                    in2 &= !0x08; // Coin 1
                }
                default_dsw0 = 0xBF;
                default_dsw1 = 0xF6;
            }
        }

        let dsw0 = dip_override(input.dip_a, self.config.dip_a, default_dsw0);
        let dsw1 = dip_override(input.dip_b, self.config.dip_b, default_dsw1);
        (in0, in1, in2, dsw0, dsw1)
    }

    fn render_frame(&mut self) {
        let rgba = self.fb.rgba_mut();
        for row in 2..30usize {
            let sy = (row as i32) * 8 - VIS_Y_OFFSET;
            let row_base = row * 32;
            for col in 0..32usize {
                let idx = row_base + col;
                let attr = self.colorram[idx];
                let code = usize::from(self.videoram[idx])
                    + (usize::from(attr & 0x30) << 4)
                    + (usize::from(attr & 0x80) << 3);
                let color_base = usize::from(attr & 0x0F) * 16;
                let flip_x = (attr & 0x40) != 0;
                draw_tile(
                    rgba,
                    SCREEN_W,
                    SCREEN_H,
                    &self.tiles,
                    code,
                    &self.palette,
                    color_base,
                    (col as i32) * 8,
                    sy,
                    flip_x,
                    false,
                    None,
                );
            }
        }
    }
}

impl ArcadeDriver for LvCardsBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Tehkan {} ({}): Z80 @ 4.608 MHz, AY-3-8910 @ 1.536 MHz, 256x224 @ 60 Hz",
            self.rom_set.description, self.rom_set.shortname
        )
    }

    fn reset(&mut self) {
        self.cpu = crate::z80::power_on();
        self.videoram.fill(0);
        self.colorram.fill(0);
        self.irq_pending = false;
        self.payout = false;
        self.pulse = 0;
        self.coin1_prev = false;
        self.coin1_pulse = 0;
        self.coin2_prev = false;
        self.coin2_pulse = 0;
        self.ay = Ym2149::ay38910();
        self.ay_addr = 0;
        self.ay_clock_accum = 0;
        self.dc_blocker.reset();
        self.ay_buf.clear();
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in0, in1, in2, dsw0, dsw1) = self.read_inputs(input);
        self.ay.set_port_a(dsw0);
        self.ay.set_port_b(dsw1);

        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let frame_cycles = ((CYCLES_PER_FRAME * speed) / 100).max(SLICES_PER_FRAME as u64);

        self.mixer.begin_frame(SAMPLES_PER_FRAME);
        self.ay_buf.clear();

        let mut prev_cycles = 0u64;
        for slice in 0..SLICES_PER_FRAME {
            // Assert VBlank IRQ near the end of active display.
            if slice == SLICES_PER_FRAME - 3 {
                self.irq_pending = true;
            }

            let next_cycles = (frame_cycles * (slice as u64 + 1)) / SLICES_PER_FRAME as u64;
            let delta = next_cycles - prev_cycles;
            prev_cycles = next_cycles;

            let target = self.cpu.cycles().saturating_add(delta);
            {
                let mut bus = MainBus {
                    variant: self.variant,
                    opcodes: &self.opcodes,
                    data_rom: &self.data_rom,
                    nvram: &mut self.nvram,
                    videoram: &mut self.videoram,
                    colorram: &mut self.colorram,
                    ay: &mut self.ay,
                    ay_addr: &mut self.ay_addr,
                    irq_pending: &mut self.irq_pending,
                    payout: &mut self.payout,
                    pulse: &mut self.pulse,
                    in0,
                    in1,
                    in2,
                };
                self.cpu.run(&mut bus, target);
            }

            let slice_samples = ((SAMPLES_PER_FRAME * (slice + 1)) / SLICES_PER_FRAME)
                - ((SAMPLES_PER_FRAME * slice) / SLICES_PER_FRAME);
            for _ in 0..slice_samples {
                self.ay_clock_accum += AY_CLOCK_HZ;
                let clocks = (self.ay_clock_accum / u64::from(DEFAULT_SAMPLE_RATE)) as u32;
                self.ay_clock_accum %= u64::from(DEFAULT_SAMPLE_RATE);
                self.ay.clock_many(clocks);
                let raw = (self.ay.output() * 14_000.0).clamp(-32_768.0, 32_767.0) as i16;
                let filtered = self.dc_blocker.process(raw);
                if render_audio {
                    self.ay_buf.push(filtered);
                }
            }
        }

        if render_audio && !self.ay_buf.is_empty() {
            self.mixer.mix_resampled_mono(&self.ay_buf, route(0.25, ssg(14_000.0)));
        }
        let _ = self.mixer.finish_frame(false);

        if render_video {
            self.render_frame();
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let len = data.len().min(self.nvram.len());
        self.nvram[..len].copy_from_slice(&data[..len]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.nvram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"LVCD", 1, |io, _| {
            self.cpu.state(io);
            self.nvram.state(io);
            self.videoram.state(io);
            self.colorram.state(io);
            self.irq_pending.state(io);
            self.payout.state(io);
            self.pulse.state(io);
            self.coin1_prev.state(io);
            self.coin1_pulse.state(io);
            self.coin2_prev.state(io);
            self.coin2_pulse.state(io);
            self.ay.state(io);
            self.ay_addr.state(io);
            self.ay_clock_accum.state(io);
            self.dc_blocker.state(io);
            self.mixer.state(io);
        });
    }
}
