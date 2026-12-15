//! Pac-Man, Puck Man, and Ms. Pac-Man (`pacman`) arcade board driver.
//!
//! Hardware architecture:
//! - CPU: Zilog Z80 at `3.072 MHz` (`18.432 MHz / 6`), `~60.606061 Hz` frame rate
//!   (`384 x 264` at `6.144 MHz` pixel clock, `50,688` Z80 T-states per frame).
//! - Interrupts: VBLANK asserts maskable `/INT` (IM 2) with vector latched via Z80
//!   `OUT (0x00), A` and gated/cleared by latch bit `0x5000`.
//! - Video: `288 x 224` native (`36 x 28` 8x8 tiles, `Orientation::Rotate90`),
//!   8 hardware 16x16 sprites with horizontal wraparound, 32-byte resistor-weighted
//!   color PROM (`82S123`) and 256-byte palette lookup PROM (`82S126`).
//! - Audio: 3-voice Namco WSG wavetable synthesizer (`96,000 Hz`) backed by the
//!   256-byte waveform PROM (`82S126.1M`).
//! - Variants: Standard 16 KB mirrored ROM (`pacman` / `puckman`), Ms. Pac-Man
//!   auxiliary board ROM decryption, 40 patches, and trap-address bank switching
//!   (`mspacman`, `mspacmnf`, `mspacmat`), and 32 KB linear ROM (`woodpek` clones).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::namco_wsg::{NamcoWsg, decode_namco_32_color_prom};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Pac-Man / Ms. Pac-Man hardware.
pub const DRIVER_ID: &str = "pacman";

/// Z80 T-states per video frame (`3,072,000 / 60.606061 = 50,688`).
const CYCLES_PER_FRAME: u64 = 50_688;
/// Z80 T-states until VBLANK (`224 / 264` of frame).
const VBLANK_CYCLES: u64 = 43_008;
/// Stereo audio frames per video frame at `44,100 Hz` (`44100 / 60.606061 ~= 728`).
const SAMPLES_PER_FRAME: usize = 728;

/// Memory-map variant of the Pac-Man PCB family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PacmanVariant {
    /// Standard 16 KB ROM at `0x0000..=0x3FFF` (mirrored at `0x8000..=0xBFFF`).
    Standard,
    /// Ms. Pac-Man auxiliary board with decrypted/patched second 64 KB ROM bank and trap switches.
    MsPacman,
    /// Linear 32 KB ROM (`0x0000..=0x3FFF` and `0x8000..=0xBFFF` distinct, no aux board).
    Woodpek,
}

/// Classifies a Pac-Man / Ms. Pac-Man ROM set shortname into its hardware variant.
#[must_use]
pub fn variant_for_shortname(shortname: &str) -> PacmanVariant {
    match shortname {
        "mspacman" | "mspacmnf" | "mspacmat" => PacmanVariant::MsPacman,
        "mspacmab" | "mspacmab2" | "mspacmab4" | "mspacmane" | "mspacmane2" | "mspacmanlai"
        | "mspacmbmc" | "mspacpls" | "pacgal" => PacmanVariant::Woodpek,
        _ => PacmanVariant::Standard,
    }
}

/// Decodes a single bit-swapped Ms. Pac-Man byte using MAME's `bitswap<8>(v, 0,4,5,7,6,3,2,1)`.
#[inline]
#[must_use]
pub const fn mspacman_bitswap_data(v: u8) -> u8 {
    ((v & 1) << 7)
        | (((v >> 4) & 1) << 6)
        | (((v >> 5) & 1) << 5)
        | (((v >> 7) & 1) << 4)
        | (((v >> 6) & 1) << 3)
        | (((v >> 3) & 1) << 2)
        | (((v >> 2) & 1) << 1)
        | ((v >> 1) & 1)
}

#[inline]
const fn mspacman_addr_u7(i: usize) -> usize {
    // bitswap<12>(i, 11,3,7,9,10,8,6,5,4,2,1,0)
    (((i >> 11) & 1) << 11)
        | (((i >> 3) & 1) << 10)
        | (((i >> 7) & 1) << 9)
        | (((i >> 9) & 1) << 8)
        | (((i >> 10) & 1) << 7)
        | (((i >> 8) & 1) << 6)
        | (((i >> 6) & 1) << 5)
        | (((i >> 5) & 1) << 4)
        | (((i >> 4) & 1) << 3)
        | (((i >> 2) & 1) << 2)
        | (((i >> 1) & 1) << 1)
        | (i & 1)
}

#[inline]
const fn mspacman_addr_u5(i: usize) -> usize {
    // bitswap<11>(i, 8,7,5,9,10,6,3,4,2,1,0)
    (((i >> 8) & 1) << 10)
        | (((i >> 7) & 1) << 9)
        | (((i >> 5) & 1) << 8)
        | (((i >> 9) & 1) << 7)
        | (((i >> 10) & 1) << 6)
        | (((i >> 6) & 1) << 5)
        | (((i >> 3) & 1) << 4)
        | (((i >> 4) & 1) << 3)
        | (((i >> 2) & 1) << 2)
        | (((i >> 1) & 1) << 1)
        | (i & 1)
}

#[inline]
const fn mspacman_addr_u6(i: usize) -> usize {
    // bitswap<11>(i, 3,7,9,10,8,6,5,4,2,1,0)
    (((i >> 3) & 1) << 10)
        | (((i >> 7) & 1) << 9)
        | (((i >> 9) & 1) << 8)
        | (((i >> 10) & 1) << 7)
        | (((i >> 8) & 1) << 6)
        | (((i >> 6) & 1) << 5)
        | (((i >> 5) & 1) << 4)
        | (((i >> 4) & 1) << 3)
        | (((i >> 2) & 1) << 2)
        | (((i >> 1) & 1) << 1)
        | (i & 1)
}

/// Forty 8-byte patch pairs `(dst_offset, src_offset)` applied to Ms. Pac-Man's decrypted bank.
const MSPACMAN_PATCHES: [(usize, usize); 40] = [
    (0x0410, 0x8008),
    (0x08E0, 0x81D8),
    (0x0A30, 0x8118),
    (0x0BD0, 0x80D8),
    (0x0C20, 0x8120),
    (0x0E58, 0x8168),
    (0x0EA8, 0x8198),
    (0x1000, 0x8020),
    (0x1008, 0x8010),
    (0x1288, 0x8098),
    (0x1348, 0x8048),
    (0x1688, 0x8088),
    (0x16B0, 0x8188),
    (0x16D8, 0x80C8),
    (0x16F8, 0x81C8),
    (0x19A8, 0x80A8),
    (0x19B8, 0x81A8),
    (0x2060, 0x8148),
    (0x2108, 0x8018),
    (0x21A0, 0x81A0),
    (0x2298, 0x80A0),
    (0x23E0, 0x80E8),
    (0x2418, 0x8000),
    (0x2448, 0x8058),
    (0x2470, 0x8140),
    (0x2488, 0x8080),
    (0x24B0, 0x8180),
    (0x24D8, 0x80C0),
    (0x24F8, 0x81C0),
    (0x2748, 0x8050),
    (0x2780, 0x8090),
    (0x27B8, 0x8190),
    (0x2800, 0x8028),
    (0x2B20, 0x8100),
    (0x2B30, 0x8110),
    (0x2BF0, 0x81D0),
    (0x2CC0, 0x80D0),
    (0x2CD8, 0x80E0),
    (0x2CF0, 0x81E0),
    (0x2D60, 0x8160),
];

/// Builds the two 64 KB ROM banks `(bank0_pacman, bank1_mspacman)` for the Ms. Pac-Man aux board.
#[must_use]
pub fn build_mspacman_banks(raw: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut bank0 = vec![0xFFu8; 0x10000];
    let mut bank1 = vec![0xFFu8; 0x10000];

    let get = |idx: usize| -> u8 { raw.get(idx).copied().unwrap_or(0xFF) };

    for i in 0..0x1000 {
        let p6e = get(i);
        let p6f = get(0x1000 + i);
        let p6h = get(0x2000 + i);
        let p6j = get(0x3000 + i);

        // Bank 0: unmodified Pac-Man ROMs at 0x0000..=0x3FFF mirrored to 0x8000..=0xBFFF
        bank0[i] = p6e;
        bank0[0x1000 + i] = p6f;
        bank0[0x2000 + i] = p6h;
        bank0[0x3000 + i] = p6j;
        bank0[0x8000 + i] = p6e;
        bank0[0x9000 + i] = p6f;
        bank0[0xA000 + i] = p6h;
        bank0[0xB000 + i] = p6j;

        // Bank 1: decrypted Ms. Pac-Man code
        bank1[i] = p6e;
        bank1[0x1000 + i] = p6f;
        bank1[0x2000 + i] = p6h;
        bank1[0x3000 + i] = mspacman_bitswap_data(get(0xB000 + mspacman_addr_u7(i)));
        bank1[0xA000 + i] = p6h;
        bank1[0xB000 + i] = p6j;
    }

    for i in 0..0x0800 {
        bank1[0x8000 + i] = mspacman_bitswap_data(get(0x8000 + mspacman_addr_u5(i)));
        bank1[0x8800 + i] = mspacman_bitswap_data(get(0x9800 + mspacman_addr_u6(i)));
        bank1[0x9000 + i] = mspacman_bitswap_data(get(0x9000 + mspacman_addr_u6(i)));
        bank1[0x9800 + i] = get(0x1800 + i);
    }

    // Install forty 8-byte patches into bank1
    for &(dst, src) in &MSPACMAN_PATCHES {
        for i in 0..8 {
            bank1[dst + i] = bank1[src + i];
        }
    }

    (bank0, bank1)
}

/// Checks whether `addr` is a Ms. Pac-Man aux-board decode trap address.
/// Returns `Some(false)` to disable aux bank (bank 0) or `Some(true)` to enable aux bank (bank 1).
#[inline]
#[must_use]
pub const fn mspacman_trap(addr: u16) -> Option<bool> {
    match addr {
        0x0038..=0x003F
        | 0x03B0..=0x03B7
        | 0x1600..=0x1607
        | 0x2120..=0x2127
        | 0x3FF0..=0x3FF7
        | 0x8000..=0x8007
        | 0x97F0..=0x97F7 => Some(false),
        0x3FF8..=0x3FFF => Some(true),
        _ => None,
    }
}

/// Pre-decoded 8x8 tile (64 pixels, values `0..=3`) and 16x16 sprite (256 pixels, values `0..=3`).
fn decode_tiles_and_sprites(gfx: &[u8]) -> (Vec<[u8; 64]>, Vec<[u8; 256]>) {
    let half = gfx.len() / 2;
    let tile_count = (half / 16).max(256);
    let mut tiles = vec![[0u8; 64]; tile_count];
    for (t, tile) in tiles.iter_mut().enumerate() {
        let base = t * 16;
        if base + 16 > half {
            break;
        }
        for y in 0..8usize {
            let b_left = gfx[base + 8 + y];
            let b_right = gfx[base + y];
            for bx in 0..4usize {
                let p0 = (b_left >> (7 - bx)) & 1;
                let p1 = (b_left >> (3 - bx)) & 1;
                tile[y * 8 + bx] = (p0 << 1) | p1;

                let q0 = (b_right >> (7 - bx)) & 1;
                let q1 = (b_right >> (3 - bx)) & 1;
                tile[y * 8 + 4 + bx] = (q0 << 1) | q1;
            }
        }
    }

    let spr_region = &gfx[half..];
    let spr_count = (spr_region.len() / 64).max(64);
    let mut sprites = vec![[0u8; 256]; spr_count];
    const X_BYTE_OFF: [usize; 4] = [8, 16, 24, 0];
    for (s, sprite) in sprites.iter_mut().enumerate() {
        let base = s * 64;
        if base + 64 > spr_region.len() {
            break;
        }
        for y in 0..16usize {
            let row_off = if y < 8 { y } else { 32 + (y - 8) };
            for (chunk, &x_off) in X_BYTE_OFF.iter().enumerate() {
                let byte = spr_region[base + row_off + x_off];
                for bx in 0..4usize {
                    let p0 = (byte >> (7 - bx)) & 1;
                    let p1 = (byte >> (3 - bx)) & 1;
                    sprite[y * 16 + chunk * 4 + bx] = (p0 << 1) | p1;
                }
            }
        }
    }

    (tiles, sprites)
}

/// Pac-Man tilemap mapper from `(col in 0..36, row in 0..28)` to `0..1024` VRAM offset.
#[inline]
#[must_use]
pub const fn pacman_scan_rows(col: usize, row: usize) -> usize {
    let r = row + 2;
    let c = col.wrapping_sub(2);
    if (c & 0x20) != 0 { r + ((c & 0x1F) << 5) } else { c + (r << 5) }
}

/// Bus view passed to `forge_z80::Cpu` during frame execution.
struct PacmanBus<'a> {
    variant: PacmanVariant,
    rom_bank0: &'a [u8],
    rom_bank1: &'a [u8],
    aux_bank: &'a mut bool,
    vram: &'a mut [u8; 0x0400],
    cram: &'a mut [u8; 0x0400],
    work_ram: &'a mut [u8; 0x0400],
    spriteram2: &'a mut [u8; 0x0010],
    wsg: &'a mut NamcoWsg,
    irq_enable: &'a mut bool,
    irq_pending: &'a mut bool,
    irq_vector: &'a mut u8,
    flip_screen: &'a mut bool,
    in0: u8,
    in1: u8,
    dsw1: u8,
    dsw2: u8,
}

impl PacmanBus<'_> {
    fn read_rom(&mut self, addr: u16) -> u8 {
        match self.variant {
            PacmanVariant::Standard => {
                let idx = usize::from(addr & 0x3FFF);
                self.rom_bank0.get(idx).copied().unwrap_or(0xFF)
            }
            PacmanVariant::Woodpek => {
                let idx = usize::from(addr);
                self.rom_bank0.get(idx).copied().unwrap_or(0xFF)
            }
            PacmanVariant::MsPacman => {
                if let Some(enable) = mspacman_trap(addr) {
                    *self.aux_bank = enable;
                }
                let bank = if *self.aux_bank { self.rom_bank1 } else { self.rom_bank0 };
                bank.get(usize::from(addr)).copied().unwrap_or(0xFF)
            }
        }
    }
}

impl Bus for PacmanBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        // RAM / I/O block when A14 is high (`0x4000..=0x7FFF`, mirrored at `0xC000..=0xFFFF`).
        if (address & 0x4000) != 0 {
            let low = address & 0x1FFF;
            return match low {
                0x0000..=0x03FF => self.vram[usize::from(low)],
                0x0400..=0x07FF => self.cram[usize::from(low - 0x0400)],
                0x0800..=0x0BFF => 0xBF,
                0x0C00..=0x0FFF => self.work_ram[usize::from(low - 0x0C00)],
                _ => {
                    // 0x5000..=0x5FFF (mirrored 0xAF3F)
                    match low & 0x00C0 {
                        0x0000 => self.in0,
                        0x0040 => self.in1,
                        0x0080 => self.dsw1,
                        _ => self.dsw2,
                    }
                }
            };
        }
        self.read_rom(address)
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if self.variant == PacmanVariant::MsPacman
            && let Some(enable) = mspacman_trap(address)
        {
            *self.aux_bank = enable;
        }
        if (address & 0x4000) == 0 {
            return;
        }
        let low = address & 0x1FFF;
        match low {
            0x0000..=0x03FF => self.vram[usize::from(low)] = value,
            0x0400..=0x07FF => self.cram[usize::from(low - 0x0400)] = value,
            0x0800..=0x0BFF => {}
            0x0C00..=0x0FFF => self.work_ram[usize::from(low - 0x0C00)] = value,
            _ => {
                // 0x5000..=0x5FFF mirrored per `0xAF00` / `0xAF38`
                let reg = low & 0x00FF;
                match reg {
                    0x00..=0x3F => match reg & 0x07 {
                        0 => {
                            *self.irq_enable = (value & 1) != 0;
                            if !*self.irq_enable {
                                *self.irq_pending = false;
                            }
                        }
                        1 => self.wsg.set_enabled((value & 1) != 0),
                        3 => *self.flip_screen = (value & 1) != 0,
                        _ => {}
                    },
                    0x40..=0x5F => self.wsg.write_reg(usize::from(reg - 0x40), value),
                    0x60..=0x6F => self.spriteram2[usize::from(reg - 0x60)] = value,
                    _ => {}
                }
            }
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        if (port & 0xFF) == 0 {
            *self.irq_vector = value;
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        *self.irq_vector
    }
}

/// Pac-Man / Puck Man / Ms. Pac-Man arcade board driver.
pub struct PacmanDriver {
    desc: &'static RomSetDesc,
    variant: PacmanVariant,
    rom_bank0: Vec<u8>,
    rom_bank1: Vec<u8>,
    tiles: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    palette_32: [[u8; 4]; 32],
    color_lut: [u8; 256],
    cpu: Cpu,
    aux_bank: bool,
    vram: [u8; 0x0400],
    cram: [u8; 0x0400],
    work_ram: [u8; 0x0400],
    spriteram2: [u8; 0x0010],
    wsg: NamcoWsg,
    irq_enable: bool,
    irq_pending: bool,
    irq_vector: u8,
    flip_screen: bool,
    fb: Framebuffer,
    mixer: AudioMixer,
    scratch_mono: Vec<i16>,
    config: DriverConfig,
}

impl PacmanDriver {
    /// Creates a new Pac-Man / Ms. Pac-Man driver from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`, `gfx1`, `proms`, `namco`) are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main = rom_set.require_region("maincpu")?;
        let gfx1 = rom_set.require_region("gfx1")?;
        let proms = rom_set.require_region("proms")?;
        let namco = rom_set.require_region("namco")?;

        let variant = variant_for_shortname(rom_set.desc.shortname);
        let (rom_bank0, rom_bank1) = match variant {
            PacmanVariant::MsPacman => build_mspacman_banks(main),
            PacmanVariant::Standard | PacmanVariant::Woodpek => (main.to_vec(), Vec::new()),
        };

        let (tiles, sprites) = decode_tiles_and_sprites(gfx1);
        let palette_32 = decode_namco_32_color_prom(proms);
        let mut color_lut = [0u8; 256];
        if proms.len() >= 32 + 256 {
            color_lut.copy_from_slice(&proms[32..32 + 256]);
        }

        let mut wsg = NamcoWsg::new(namco);
        wsg.set_enabled(false);

        Ok(Self {
            desc: rom_set.desc,
            variant,
            rom_bank0,
            rom_bank1,
            tiles,
            sprites,
            palette_32,
            color_lut,
            cpu: Cpu::new(),
            aux_bank: variant == PacmanVariant::MsPacman,
            vram: [0; 0x0400],
            cram: [0; 0x0400],
            work_ram: [0; 0x0400],
            spriteram2: [0; 0x0010],
            wsg,
            irq_enable: false,
            irq_pending: false,
            irq_vector: 0,
            flip_screen: false,
            fb: Framebuffer::new(288, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            scratch_mono: vec![0; SAMPLES_PER_FRAME],
            config: *config,
        })
    }

    fn build_inputs(&self, input: &FrameInput) -> (u8, u8, u8, u8) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        // Active-LOW IN0: 0=UP, 1=LEFT, 2=RIGHT, 3=DOWN, 4=rack test(off=1), 5=COIN1, 6=COIN2, 7=SERVICE1
        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::UP) {
            in0 &= !0x01;
        }
        if p1.has(ArcadePad::LEFT) {
            in0 &= !0x02;
        }
        if p1.has(ArcadePad::RIGHT) {
            in0 &= !0x04;
        }
        if p1.has(ArcadePad::DOWN) {
            in0 &= !0x08;
        }
        if p1.has(ArcadePad::COIN) {
            in0 &= !0x20;
        }
        if p2.has(ArcadePad::COIN) {
            in0 &= !0x40;
        }
        if p1.has(ArcadePad::SERVICE) {
            in0 &= !0x80;
        }

        // Active-LOW IN1: 0..3=P2 stick, 4=service/test(off=1), 5=START1, 6=START2, 7=cabinet upright(1)
        let mut in1 = 0xFFu8;
        if p2.has(ArcadePad::UP) {
            in1 &= !0x01;
        }
        if p2.has(ArcadePad::LEFT) {
            in1 &= !0x02;
        }
        if p2.has(ArcadePad::RIGHT) {
            in1 &= !0x04;
        }
        if p2.has(ArcadePad::DOWN) {
            in1 &= !0x08;
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            in1 &= !0x10;
        }
        if p1.has(ArcadePad::START) {
            in1 &= !0x20;
        }
        if p2.has(ArcadePad::START) {
            in1 &= !0x40;
        }

        // DSW1 factory default: 1C/1C (0x01) or Free Play (0x00), 3 lives (0x08),
        // 10000 bonus (0x00), normal difficulty (0x40), normal ghost names (0x80) => 0xC9
        let mut dsw1 = if self.config.dip_a != 0 { self.config.dip_a } else { 0xC9 };
        if self.config.free_play {
            dsw1 &= !0x03;
        }
        let dsw2 = if self.config.dip_b != 0 { self.config.dip_b } else { 0xFF };
        (in0, in1, dsw1, dsw2)
    }

    fn render_video(&mut self) {
        let rgba = self.fb.rgba_mut();

        // 1. Render 36x28 tilemap (288x224)
        for row in 0..28usize {
            for col in 0..36usize {
                let offs = pacman_scan_rows(col, row);
                let code = usize::from(self.vram[offs]);
                let color = usize::from(self.cram[offs] & 0x1F);
                let tile = &self.tiles[code % self.tiles.len()];
                let lut_base = color * 4;

                let dst_col = if self.flip_screen { 35 - col } else { col };
                let dst_row = if self.flip_screen { 27 - row } else { row };

                for ty in 0..8usize {
                    let sy = dst_row * 8 + if self.flip_screen { 7 - ty } else { ty };
                    let row_ptr = sy * 288 * 4;
                    for tx in 0..8usize {
                        let sx = dst_col * 8 + if self.flip_screen { 7 - tx } else { tx };
                        let pen = usize::from(tile[ty * 8 + tx]);
                        let pal_idx = usize::from(self.color_lut[lut_base + pen] & 0x0F);
                        let px = self.palette_32[pal_idx];
                        let off = row_ptr + sx * 4;
                        rgba[off..off + 4].copy_from_slice(&px);
                    }
                }
            }
        }

        // 2. Render 8 hardware sprites (`0x4FF0..=0x4FFF` + `0x5060..=0x506F`), back-to-front
        let spr1 = &self.work_ram[0x03F0..0x0400];
        for idx in (0..8usize).rev() {
            let offs = idx * 2;
            let code = usize::from(spr1[offs] >> 2);
            let fx = (spr1[offs] & 1) != 0;
            let fy = (spr1[offs] & 2) != 0;
            let color = usize::from(spr1[offs + 1] & 0x1F);

            let sx_base = 272 - i32::from(self.spriteram2[offs + 1]);
            let y_hack = if offs <= 4 { 1 } else { 0 };
            let sy_base = i32::from(self.spriteram2[offs]) - 31 + y_hack;

            let sprite = &self.sprites[code % self.sprites.len()];
            let lut_base = color * 4;

            for wrap_x in [sx_base, sx_base - 256] {
                for py in 0..16usize {
                    let dy = sy_base + py as i32;
                    if !(0..224).contains(&dy) {
                        continue;
                    }
                    let src_y = if fy { 15 - py } else { py };
                    let row_ptr = (dy as usize) * 288 * 4;
                    for px_i in 0..16usize {
                        let dx = wrap_x + px_i as i32;
                        if !(16..272).contains(&dx) {
                            continue;
                        }
                        let src_x = if fx { 15 - px_i } else { px_i };
                        let pen = usize::from(sprite[src_y * 16 + src_x]);
                        let pal_idx = usize::from(self.color_lut[lut_base + pen] & 0x0F);
                        if pal_idx == 0 {
                            continue;
                        }
                        let px = self.palette_32[pal_idx];
                        let off = row_ptr + (dx as usize) * 4;
                        rgba[off..off + 4].copy_from_slice(&px);
                    }
                }
            }
        }
    }
}

/// Registry constructor for [`PacmanDriver`].
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(PacmanDriver::new(rom_set, config)?))
}

impl ArcadeDriver for PacmanDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let board = match self.variant {
            PacmanVariant::Standard => "Namco Pac-Man",
            PacmanVariant::MsPacman => "Namco Pac-Man + Midway Ms. Pac-Man Aux Board",
            PacmanVariant::Woodpek => "Namco Pac-Man (32 KB Linear ROM)",
        };
        format!("{board} (Z80 @ 3.072 MHz, Namco WSG, 288x224 Rotate90)")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in0, in1, dsw1, dsw2) = self.build_inputs(input);
        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let vblank_at = (VBLANK_CYCLES * speed) / 100;
        let frame_total = (CYCLES_PER_FRAME * speed) / 100;
        let start = self.cpu.cycles();

        let mut bus = PacmanBus {
            variant: self.variant,
            rom_bank0: &self.rom_bank0,
            rom_bank1: &self.rom_bank1,
            aux_bank: &mut self.aux_bank,
            vram: &mut self.vram,
            cram: &mut self.cram,
            work_ram: &mut self.work_ram,
            spriteram2: &mut self.spriteram2,
            wsg: &mut self.wsg,
            irq_enable: &mut self.irq_enable,
            irq_pending: &mut self.irq_pending,
            irq_vector: &mut self.irq_vector,
            flip_screen: &mut self.flip_screen,
            in0,
            in1,
            dsw1,
            dsw2,
        };

        self.cpu.run(&mut bus, start + vblank_at);
        if *bus.irq_enable {
            *bus.irq_pending = true;
        }
        self.cpu.run(&mut bus, start + frame_total);

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.wsg.render_mono(DEFAULT_SAMPLE_RATE, &mut self.scratch_mono);
            self.mixer.begin_frame(SAMPLES_PER_FRAME);
            self.mixer.mix_mono(&self.scratch_mono, 256);
            let _ = self.mixer.finish_frame(true);
        } else {
            self.wsg.render_mono(DEFAULT_SAMPLE_RATE, &mut self.scratch_mono);
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.cpu = Cpu::new();
        self.aux_bank = self.variant == PacmanVariant::MsPacman;
        self.vram.fill(0);
        self.cram.fill(0);
        self.work_ram.fill(0);
        self.spriteram2.fill(0);
        self.wsg.reset(false);
        self.irq_enable = false;
        self.irq_pending = false;
        self.irq_vector = 0;
        self.flip_screen = false;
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
        320
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.aux_bank.state(io);
        self.vram.state(io);
        self.cram.state(io);
        self.work_ram.state(io);
        self.spriteram2.state(io);
        self.wsg.state(io);
        self.irq_enable.state(io);
        self.irq_pending.state(io);
        self.irq_vector.state(io);
        self.flip_screen.state(io);
        self.mixer.state(io);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}
