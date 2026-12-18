//! Fast Freddie, Fly-Boy, Jump Coaster, Boggy '84, Red Robin, and Imago arcade board driver.
//!
//! Ported from audited MAME `mame0289` BSD-3-Clause `galaxian/fastfred.cpp` and
//! `galaxian/fastfred_v.cpp` (copyright-holders: Zsolt Vasvari).
//!
//! Hardware architecture:
//! - Main CPU: Zilog Z80 at `3.072 MHz` (`18.432 MHz / 6`), `60.0 Hz` frame rate (`51,200`
//!   T-states/frame). VBLANK asserts `/NMI` when LS259 Q1 (`nmi_mask`) is set.
//! - Sound CPU (`fastfred` / `imago`): Zilog Z80 at `3.072 MHz` with periodic `240 Hz`
//!   (`/NMI` gated by `sound_nmi_mask`) driving two AY-3-8910 PSGs at `1.536 MHz`.
//!   `jumpcoas` / `boggy84` omit the sound CPU and map a single AY-3-8910 on the main CPU.
//! - Video: `256 x 224` visible (`Orientation::Rotate90`), 3-bit planar 8x8 tilemap with
//!   per-column vertical scroll, 8 hardware 16x16 3-bit planar sprites, and 256-entry
//!   resistor-weighted RGB444 color PROM. Imago adds dynamic sprite DMA, foreground tiles,
//!   a static web background tilemap, and a Galaxian 17-bit LFSR starfield.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus, Cpu};

use super::audio::state_f64;
use super::meta::load_patched_region;
use super::roms_fastfred::find_meta;
use crate::golden::galaxian::{GalaxianStarTable, STAR_RNG_PERIOD};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for the Fast Freddie / Jump Coaster / Imago family.
pub const DRIVER_ID: &str = "fastfred";

const MAIN_CYCLES_PER_FRAME: u64 = 51_200; // 3.072 MHz / 60 Hz
const MAIN_VBLANK_CYCLES: u64 = 43_442; // 224 / 264 of frame
const SOUND_CYCLES_PER_FRAME: u64 = 51_200;
/// Each AY-3-8910 reaches the speaker at a quarter of its level (`fastfred.cpp`, route 0.25), and
/// a channel there swings half of full scale (`ay8910.cpp`, legacy output levels): a channel
/// (0.0..=1.0) times this gain, before the mixer's 220/256, swings 0.125 of 32,767.
const AY_GAIN: f64 = 4_760.0;
const AY_CLOCK_HZ: f64 = 1_536_000.0; // 18.432 MHz / 12
const AY_NATIVE_RATE_HZ: f64 = AY_CLOCK_HZ / 8.0; // 192 kHz PSG output rate
const SAMPLES_PER_FRAME: usize = 735; // 44,100 / 60

/// Fast Freddie hardware board sub-variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FastfredKind {
    /// Fly-Boy (`init_flyboy`): dual-Z80, 2x AY-3-8910, Fly-Boy custom I/O protection.
    Flyboy,
    /// Fly-Boy bootleg / Red Robin (`init_flyboyb`): dual-Z80, 2x AY-3-8910, no protection.
    FlyboyBootleg,
    /// Fast Freddie (`init_fastfred`): dual-Z80, 2x AY-3-8910, Fast Freddie custom I/O.
    Fastfred,
    /// Jump Coaster (`init_jumpcoas`): single-Z80, 1x AY-3-8910, hardware type 0.
    Jumpcoas,
    /// Boggy '84 (`init_boggy84`): single-Z80, 1x AY-3-8910, hardware type 2, 0x6A protection.
    Boggy84,
    /// Boggy '84 bootleg (`init_boggy84b`): single-Z80, 1x AY-3-8910, hardware type 2, 0x63 prot.
    Boggy84b,
    /// Imago (`init_imago`): dual-Z80, 2x AY-3-8910, sprite DMA, 3 tilemap layers, starfield.
    Imago,
}

impl FastfredKind {
    fn from_meta(machine: &str, init: &str) -> Self {
        match (machine, init) {
            ("imago", _) => Self::Imago,
            ("jumpcoas", "init_boggy84") => Self::Boggy84,
            ("jumpcoas", "init_boggy84b") => Self::Boggy84b,
            ("jumpcoas", _) => Self::Jumpcoas,
            (_, "init_flyboy") => Self::Flyboy,
            (_, "init_fastfred") => Self::Fastfred,
            _ => Self::FlyboyBootleg,
        }
    }

    const fn hardware_type(self) -> u8 {
        match self {
            Self::Jumpcoas => 0,
            Self::Flyboy | Self::FlyboyBootleg | Self::Fastfred => 1,
            Self::Boggy84 | Self::Boggy84b => 2,
            Self::Imago => 3,
        }
    }

    const fn has_sound_cpu(self) -> bool {
        !matches!(self, Self::Jumpcoas | Self::Boggy84 | Self::Boggy84b)
    }

    const fn is_jumpcoas_map(self) -> bool {
        matches!(self, Self::Jumpcoas | Self::Boggy84 | Self::Boggy84b)
    }

    const fn is_imago(self) -> bool {
        matches!(self, Self::Imago)
    }
}

/// Decodes the 3x256-byte Fast Freddie resistor-weighted RGB444 color PROM (`1000/470/220/100` ohm
/// with 470 ohm pulldown, matching MAME `fastfred_palette`).
fn decode_fastfred_palette(prom: &[u8]) -> [[u8; 4]; 256] {
    const R: [f64; 4] = [1000.0, 470.0, 220.0, 100.0];
    let g: [f64; 4] = [1.0 / R[0], 1.0 / R[1], 1.0 / R[2], 1.0 / R[3]];
    let g_sum = g[0] + g[1] + g[2] + g[3];
    let w: [f64; 4] =
        [255.0 * g[0] / g_sum, 255.0 * g[1] / g_sum, 255.0 * g[2] / g_sum, 255.0 * g[3] / g_sum];

    let mut out = [[0, 0, 0, 0xFF]; 256];
    for (i, slot) in out.iter_mut().enumerate() {
        let rb = prom.get(i).copied().unwrap_or(0);
        let gb = prom.get(i | 0x100).copied().unwrap_or(0);
        let bb = prom.get(i | 0x200).copied().unwrap_or(0);
        let combine = |byte: u8| -> u8 {
            let mut sum = 0.0;
            for (bit, &wt) in w.iter().enumerate() {
                if ((byte >> bit) & 1) != 0 {
                    sum += wt;
                }
            }
            (sum + 0.5).clamp(0.0, 255.0) as u8
        };
        *slot = [combine(rb), combine(gb), combine(bb), 0xFF];
    }
    out
}

/// Decodes 3-bit planar 8x8 tiles matching MAME `gfx_8x8x3_planar`
/// (`planes = { RGN_FRAC(2,3), RGN_FRAC(1,3), RGN_FRAC(0,3) }`).
fn decode_8x8x3(rom: &[u8]) -> Vec<[u8; 64]> {
    let plane_sz = rom.len() / 3;
    let count = (plane_sz / 8).max(256);
    let mut tiles = vec![[0u8; 64]; count];
    for (t, tile) in tiles.iter_mut().enumerate() {
        let base = t * 8;
        if base + 8 > plane_sz {
            break;
        }
        for y in 0..8usize {
            let p2 = rom[plane_sz * 2 + base + y];
            let p1 = rom[plane_sz + base + y];
            let p0 = rom[base + y];
            for x in 0..8usize {
                let bit = 7 - x;
                let c = (((p2 >> bit) & 1) << 2) | (((p1 >> bit) & 1) << 1) | ((p0 >> bit) & 1);
                tile[y * 8 + x] = c;
            }
        }
    }
    tiles
}

/// Decodes 3-bit planar 16x16 sprites matching MAME `spritelayout`.
fn decode_16x16x3(rom: &[u8]) -> Vec<[u8; 256]> {
    let plane_sz = rom.len() / 3;
    let count = (plane_sz / 32).max(64);
    let mut sprites = vec![[0u8; 256]; count];
    for (s, spr) in sprites.iter_mut().enumerate() {
        let base = s * 32;
        if base + 32 > plane_sz {
            break;
        }
        for y in 0..16usize {
            let y_off = if y < 8 { y } else { 16 + (y - 8) };
            for x_half in 0..2usize {
                let idx = base + y_off + x_half * 8;
                let p2 = rom[plane_sz * 2 + idx];
                let p1 = rom[plane_sz + idx];
                let p0 = rom[idx];
                for bx in 0..8usize {
                    let bit = 7 - bx;
                    let c = (((p2 >> bit) & 1) << 2) | (((p1 >> bit) & 1) << 1) | ((p0 >> bit) & 1);
                    spr[y * 16 + x_half * 8 + bx] = c;
                }
            }
        }
    }
    sprites
}

/// Decodes 1-bit 8x8 tiles (Imago spiderweb layer `gfx4`).
fn decode_8x8x1(rom: &[u8]) -> Vec<[u8; 64]> {
    let count = (rom.len() / 8).max(1);
    let mut tiles = vec![[0u8; 64]; count];
    for (t, tile) in tiles.iter_mut().enumerate() {
        let base = t * 8;
        if base + 8 > rom.len() {
            break;
        }
        for y in 0..8usize {
            let byte = rom[base + y];
            for x in 0..8usize {
                tile[y * 8 + x] = (byte >> (7 - x)) & 1;
            }
        }
    }
    tiles
}

struct MainBusState {
    kind: FastfredKind,
    input_tag: &'static str,
    rom: Vec<u8>,
    work_ram: [u8; 0x0800],
    videoram: [u8; 0x0400],
    imago_fg_vram: [u8; 0x0400],
    attributesram: [u8; 0x0040],
    spriteram: [u8; 0x0020],
    extra_attr_ram: [u8; 0x03A0],
    imago_sprites_ram: Vec<u8>, // 0x1800 bytes (3 planes x 0x800)
    imago_gfx2_rom: Vec<u8>,
    imago_sprites_address: u16,
    imago_sprites_bank: u8,
    imago_dma_irq: bool,
    bgcolor: u8,
    charbank: u16,
    colorbank: u8,
    flip_x: bool,
    flip_y: bool,
    nmi_mask: bool,
    soundlatch: u8,
    ay_main: Ym2149,
    ay_main_addr: u8,
    last_code_pc: u16,
    buttons: u8,
    joys: u8,
    dsw1: u8,
    dsw2: u8,
}

impl MainBusState {
    fn fastfred_custom_io_r(&self) -> u8 {
        match self.last_code_pc {
            0x03C0 => 0x9D,
            0x03E6 => 0x9F,
            0x0446 => 0x94,
            0x049F | 0x7B18 => 0x01,
            0x0DE4 | 0x46CE | 0x7B58 => 0x20,
            0x122B | 0x1A83 | 0x2491 => 0x10,
            0x1B37 => 0x80,
            _ => 0x00,
        }
    }

    fn flyboy_custom1_io_r(&self) -> u8 {
        match self.last_code_pc {
            0x049D => 0xAD,
            0x0563 => 0x03,
            0x069B => 0x69,
            0x076B => 0xBB,
            0x0852 => 0xD9,
            0x09D5 | 0x0A83 => 0xA4,
            _ => 0x00,
        }
    }

    fn flyboy_custom2_io_r(&self) -> u8 {
        match self.last_code_pc {
            0x0395 => 0xF7,
            0x1031 => 0x01,
            0x1068 => 0x04,
            0x1093 => 0x20,
            0x10BD => 0x80,
            _ => 0x00,
        }
    }

    fn write_ls259(&mut self, bit: usize, state: bool) {
        let s = u16::from(state);
        match bit & 7 {
            1 => self.nmi_mask = state,
            2 => self.colorbank = (self.colorbank & 0x10) | ((s as u8) << 3),
            3 => self.colorbank = (self.colorbank & 0x08) | ((s as u8) << 4),
            4 => {
                if self.kind.is_imago() {
                    self.imago_dma_irq = state;
                } else {
                    self.charbank = (self.charbank & 0x0200) | (s << 8);
                }
            }
            5 => {
                if self.kind.is_imago() {
                    self.charbank = s;
                } else {
                    self.charbank = (self.charbank & 0x0100) | (s << 9);
                }
            }
            6 => self.flip_x = state,
            7 => self.flip_y = state,
            _ => {}
        }
    }

    fn imago_sprites_dma_w(&mut self, offset: usize) {
        let bank_off = usize::from(self.imago_sprites_bank) * 0x1000;
        let base_addr = usize::from(self.imago_sprites_address);
        for plane in 0..3usize {
            let src_idx = base_addr + 0x2000 * plane + bank_off;
            let dst_idx = offset + 0x0800 * plane;
            if dst_idx < self.imago_sprites_ram.len() {
                self.imago_sprites_ram[dst_idx] =
                    self.imago_gfx2_rom.get(src_idx).copied().unwrap_or(0);
            }
        }
    }
}

impl Bus for MainBusState {
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        self.last_code_pc = address.wrapping_add(1);
        self.read_raw(address, at)
    }

    fn read(&mut self, address: u16, at: u64) -> u8 {
        if address < 0xC000 {
            self.last_code_pc = address.wrapping_add(1);
        }
        self.read_raw(address, at)
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if self.kind.is_imago() {
            match address {
                0xB000..=0xB3FF => {
                    self.imago_fg_vram[usize::from(address - 0xB000)] = value;
                }
                0xB800..=0xBFFF => {
                    self.imago_sprites_dma_w(usize::from(address - 0xB800));
                }
                0xC000..=0xC7FF => self.work_ram[usize::from(address - 0xC000)] = value,
                0xC800..=0xCBFF => self.imago_fg_vram[usize::from(address - 0xC800)] = value,
                0xD000..=0xD3FF => self.videoram[usize::from(address - 0xD000)] = value,
                0xD800..=0xD83F => self.attributesram[usize::from(address - 0xD800)] = value,
                0xD840..=0xD85F => self.spriteram[usize::from(address - 0xD840)] = value,
                0xD860..=0xD8FF => self.extra_attr_ram[usize::from(address - 0xD860)] = value,
                0xF000..=0xF3FF => self.write_ls259(usize::from(address & 7), (value & 1) != 0),
                0xF401 => self.imago_sprites_bank = (value & 2) >> 1,
                0xF800 => self.soundlatch = value,
                _ => {}
            }
            return;
        }

        if self.kind.is_jumpcoas_map() {
            match address {
                0xC000..=0xC7FF => self.work_ram[usize::from(address - 0xC000)] = value,
                0xD000..=0xD03F => self.attributesram[usize::from(address - 0xD000)] = value,
                0xD040..=0xD05F => self.spriteram[usize::from(address - 0xD040)] = value,
                0xD060..=0xD3FF => self.extra_attr_ram[usize::from(address - 0xD060)] = value,
                0xD800..=0xDFFF => self.videoram[usize::from(address & 0x03FF)] = value,
                0xE000 => self.bgcolor = value,
                0xF000..=0xF7FF => self.write_ls259(usize::from(address & 7), (value & 1) != 0),
                0xF800 => {
                    self.ay_main_addr = value & 0x0F;
                }
                0xF801 => {
                    self.ay_main.write(self.ay_main_addr, value);
                }
                _ => {}
            }
            return;
        }

        // Standard fastfred / flyboy / redrobin map
        match address {
            0xC000..=0xC7FF => self.work_ram[usize::from(address - 0xC000)] = value,
            0xD000..=0xD7FF => self.videoram[usize::from(address & 0x03FF)] = value,
            0xD800..=0xD83F => self.attributesram[usize::from(address - 0xD800)] = value,
            0xD840..=0xD85F => self.spriteram[usize::from(address - 0xD840)] = value,
            0xD860..=0xDBFF => self.extra_attr_ram[usize::from(address - 0xD860)] = value,
            0xE000 => self.bgcolor = value,
            0xF000..=0xF7FF => self.write_ls259(usize::from(address & 7), (value & 1) != 0),
            0xF800 => self.soundlatch = value,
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
        self.kind.is_imago() && self.imago_dma_irq
    }
}

impl MainBusState {
    fn read_raw(&mut self, address: u16, _at: u64) -> u8 {
        if self.kind.is_imago() {
            return match address {
                0x0000..=0x0FFF | 0x2000..=0x6FFF => {
                    self.rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0x1000..=0x1FFF => {
                    self.imago_sprites_address = address - 0x1000;
                    0xFF
                }
                0xB000..=0xB3FF => self.imago_fg_vram[usize::from(address - 0xB000)],
                0xC000..=0xC7FF => self.work_ram[usize::from(address - 0xC000)],
                0xC800..=0xCBFF => self.imago_fg_vram[usize::from(address - 0xC800)],
                0xD000..=0xD3FF => self.videoram[usize::from(address - 0xD000)],
                0xD800..=0xD83F => self.attributesram[usize::from(address - 0xD800)],
                0xD840..=0xD85F => self.spriteram[usize::from(address - 0xD840)],
                0xD860..=0xD8FF => self.extra_attr_ram[usize::from(address - 0xD860)],
                0xE000 => self.buttons,
                0xE800 => self.joys,
                0xF000 => self.dsw1,
                _ => 0xFF,
            };
        }

        if self.kind.is_jumpcoas_map() {
            return match address {
                0x0000..=0x7FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0xC000..=0xC7FF => self.work_ram[usize::from(address - 0xC000)],
                0xC800..=0xCFFF => {
                    if address - 0xC800 == 0x0100 {
                        if self.kind == FastfredKind::Boggy84 { 0x6A } else { 0x63 }
                    } else {
                        0x00
                    }
                }
                0xD000..=0xD03F => self.attributesram[usize::from(address - 0xD000)],
                0xD040..=0xD05F => self.spriteram[usize::from(address - 0xD040)],
                0xD060..=0xD3FF => self.extra_attr_ram[usize::from(address - 0xD060)],
                0xD800..=0xDFFF => self.videoram[usize::from(address & 0x03FF)],
                0xE800 => self.dsw1,
                0xE801 => self.dsw2,
                0xE802 => self.buttons,
                0xE803 => self.joys,
                _ => 0xFF,
            };
        }

        // Standard fastfred / flyboy / redrobin map
        if self.kind == FastfredKind::Flyboy {
            if (0xC085..=0xC099).contains(&address) {
                return self.flyboy_custom1_io_r();
            }
            if (0xC8FB..=0xC900).contains(&address) {
                return self.flyboy_custom2_io_r();
            }
        } else if self.kind == FastfredKind::Fastfred && (0xC800..=0xCFFF).contains(&address) {
            return self.fastfred_custom_io_r();
        }

        match address {
            0x0000..=0xBFFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xC000..=0xC7FF => self.work_ram[usize::from(address - 0xC000)],
            0xD000..=0xD7FF => self.videoram[usize::from(address & 0x03FF)],
            0xD800..=0xD83F => self.attributesram[usize::from(address - 0xD800)],
            0xD840..=0xD85F => self.spriteram[usize::from(address - 0xD840)],
            0xD860..=0xDBFF => self.extra_attr_ram[usize::from(address - 0xD860)],
            0xE000 => self.buttons,
            0xE800 => self.joys,
            0xF000 => self.dsw1,
            0xF800 => 0xFF,
            _ => 0xFF,
        }
    }
}

struct SoundBusState {
    rom: Vec<u8>,
    ram: [u8; 0x0400],
    soundlatch: u8,
    nmi_mask: bool,
    ay: [Ym2149; 2],
    ay_addr: [u8; 2],
}

impl Bus for SoundBusState {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x1FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x2000..=0x23FF => self.ram[usize::from(address - 0x2000)],
            0x3000 => self.soundlatch,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x2000..=0x23FF => self.ram[usize::from(address - 0x2000)] = value,
            0x3000 => self.nmi_mask = (value & 1) != 0,
            0x5000 => self.ay_addr[0] = value & 0x0F,
            0x5001 => self.ay[0].write(self.ay_addr[0], value),
            0x6000 => self.ay_addr[1] = value & 0x0F,
            0x6001 => self.ay[1].write(self.ay_addr[1], value),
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
        false
    }
}

/// Fast Freddie, Fly-Boy, Jump Coaster, Boggy '84, Red Robin, and Imago arcade board driver.
pub struct FastfredDriver {
    desc: &'static RomSetDesc,
    main_cpu: Cpu,
    sound_cpu: Cpu,
    main_bus: MainBusState,
    sound_bus: SoundBusState,
    palette: [[u8; 4]; 256],
    tiles: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    imago_fg_tiles: Vec<[u8; 64]>,
    imago_web_tiles: Vec<[u8; 64]>,
    stars: GalaxianStarTable,
    frame_count: u64,
    fb: Framebuffer,
    mixer: AudioMixer,
    native_audio: Vec<i16>,
    dc_prev_in: f64,
    dc_prev_out: f64,
}

impl FastfredDriver {
    /// Creates a new Fast Freddie family driver instance from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, _config: &DriverConfig) -> Result<Self, String> {
        let meta = find_meta(rom_set.desc.shortname);
        let patches = meta.map_or(&[][..], |m| m.patches);
        let machine = meta.map_or("fastfred", |m| m.machine);
        let input_tag = meta.map_or("fastfred", |m| m.input);
        let init = meta.map_or("init_flyboyb", |m| m.init);
        let kind = FastfredKind::from_meta(machine, init);

        let main_rom = load_patched_region(rom_set, patches, "maincpu");
        if main_rom.is_empty() {
            return Err(format!("'{}' is missing region 'maincpu'", rom_set.desc.shortname));
        }
        let sound_rom = load_patched_region(rom_set, patches, "audiocpu");
        let gfx1 = load_patched_region(rom_set, patches, "gfx1");
        let gfx2 = load_patched_region(rom_set, patches, "gfx2");
        let gfx3 = load_patched_region(rom_set, patches, "gfx3");
        let gfx4 = load_patched_region(rom_set, patches, "gfx4");
        let proms = load_patched_region(rom_set, patches, "proms");

        let palette = decode_fastfred_palette(&proms);
        let tiles = decode_8x8x3(&gfx1);
        let sprites = if kind.is_jumpcoas_map() {
            decode_16x16x3(&gfx1)
        } else if kind.is_imago() {
            vec![[0u8; 256]; 64]
        } else {
            decode_16x16x3(&gfx2)
        };
        let imago_fg_tiles = if kind.is_imago() { decode_8x8x3(&gfx3) } else { Vec::new() };
        let imago_web_tiles = if kind.is_imago() { decode_8x8x1(&gfx4) } else { Vec::new() };

        let mut driver = Self {
            desc: rom_set.desc,
            main_cpu: crate::z80::power_on(),
            sound_cpu: crate::z80::power_on(),
            main_bus: MainBusState {
                kind,
                input_tag,
                rom: main_rom,
                work_ram: [0; 0x0800],
                videoram: [0; 0x0400],
                imago_fg_vram: [0; 0x0400],
                attributesram: [0; 0x0040],
                spriteram: [0; 0x0020],
                extra_attr_ram: [0; 0x03A0],
                imago_sprites_ram: vec![0; 0x1800],
                imago_gfx2_rom: gfx2,
                imago_sprites_address: 0,
                imago_sprites_bank: 0,
                imago_dma_irq: false,
                bgcolor: 0,
                charbank: 0,
                colorbank: 0,
                flip_x: false,
                flip_y: false,
                nmi_mask: false,
                soundlatch: 0,
                ay_main: Ym2149::ay38910(),
                ay_main_addr: 0,
                last_code_pc: 0,
                buttons: 0,
                joys: 0,
                dsw1: 0,
                dsw2: 0xFF,
            },
            sound_bus: SoundBusState {
                rom: sound_rom,
                ram: [0; 0x0400],
                soundlatch: 0,
                nmi_mask: false,
                ay: [Ym2149::ay38910(), Ym2149::ay38910()],
                ay_addr: [0; 2],
            },
            palette,
            tiles,
            sprites,
            imago_fg_tiles,
            imago_web_tiles,
            stars: GalaxianStarTable::build(),
            frame_count: 0,
            fb: Framebuffer::new(256, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            native_audio: Vec::with_capacity(3400),
            dc_prev_in: 0.0,
            dc_prev_out: 0.0,
        };
        driver.reset();
        Ok(driver)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut buttons = 0u8;
        let mut joys = 0u8;

        if self.main_bus.kind.is_imago() {
            // Imago uses bit 1 for COIN1
            if p1.has(ArcadePad::COIN) {
                buttons |= 0x02;
            }
        } else {
            if p1.has(ArcadePad::COIN) {
                buttons |= 0x01;
            }
            if p2.has(ArcadePad::COIN) {
                buttons |= 0x02;
            }
        }

        if matches!(self.main_bus.input_tag, "boggy84" | "redrobin") {
            if p1.has(ArcadePad::BTN2) {
                buttons |= 0x04;
            }
        } else if p1.has(ArcadePad::SERVICE) || input.service_active {
            buttons |= 0x04;
        }

        if p1.has(ArcadePad::START) {
            buttons |= 0x08;
        }
        if p2.has(ArcadePad::START) {
            buttons |= 0x10;
        }
        if p1.has(ArcadePad::BTN1) {
            buttons |= 0x40;
        }
        if p2.has(ArcadePad::BTN1) {
            buttons |= 0x80;
        }

        if p1.has(ArcadePad::LEFT) {
            joys |= 0x01;
        }
        if p1.has(ArcadePad::RIGHT) {
            joys |= 0x02;
        }
        if p2.has(ArcadePad::LEFT) {
            joys |= 0x04;
        }
        if p2.has(ArcadePad::RIGHT) {
            joys |= 0x08;
        }
        if p1.has(ArcadePad::UP) {
            joys |= 0x10;
        }
        if p1.has(ArcadePad::DOWN) {
            joys |= 0x20;
        }
        if p2.has(ArcadePad::UP) {
            joys |= 0x40;
        }
        if p2.has(ArcadePad::DOWN) {
            joys |= 0x80;
        }

        self.main_bus.buttons = buttons;
        self.main_bus.joys = joys;
        self.main_bus.dsw1 = match self.main_bus.input_tag {
            "fastfred" => 0x20,         // 3 lives, 30000 bonus, 1C_1C, upright
            "redrobin" => 0x10,         // 3 lives, 1C_1C
            "imago" | "imagoa" => 0x01, // 3 lives, 1C_1C
            _ => 0x00,                  // 3 lives, 1C_1C, upright
        };
        self.main_bus.dsw2 = 0xFF;
    }

    fn render_frame(&mut self) {
        let pixels = self.fb.rgba_mut();
        let bg = self.palette[usize::from(self.main_bus.bgcolor)];
        if self.main_bus.kind.is_imago() {
            // 1. Web layer
            for ty in 2..30usize {
                for tx in 0..32usize {
                    let tile_idx = (ty * 32 + tx) & 0x1FF;
                    if let Some(tile) = self.imago_web_tiles.get(tile_idx) {
                        for py in 0..8usize {
                            let sy = (ty - 2) * 8 + py;
                            for px in 0..8usize {
                                let sx = tx * 8 + px;
                                let c = if tile[py * 8 + px] == 0 {
                                    [0x50, 0x00, 0x00, 0xFF]
                                } else {
                                    [0x00, 0x00, 0x00, 0xFF]
                                };
                                let off = (sy * 256 + sx) * 4;
                                pixels[off..off + 4].copy_from_slice(&c);
                            }
                        }
                    }
                }
            }
            // 2. Starfield
            let origin = (self.frame_count as u32) % STAR_RNG_PERIOD;
            for y in 0..224usize {
                let mut so = (origin + ((y + 16) as u32) * 512) % STAR_RNG_PERIOD;
                for x in 0..256usize {
                    let enable = ((y + 16) ^ (x >> 3)) & 1 != 0;
                    let s0 = self.stars.entries[so as usize];
                    so = (so + 1) % STAR_RNG_PERIOD;
                    let s1 = self.stars.entries[so as usize];
                    so = (so + 1) % STAR_RNG_PERIOD;
                    let chosen = if (s0 & 0x80) != 0 {
                        Some(s0 & 0x3F)
                    } else if (s1 & 0x80) != 0 {
                        Some(s1 & 0x3F)
                    } else {
                        None
                    };
                    if enable && let Some(ci) = chosen {
                        let off = (y * 256 + x) * 4;
                        pixels[off..off + 4].copy_from_slice(&self.stars.colors[usize::from(ci)]);
                    }
                }
            }
        } else {
            for px in pixels.as_chunks_mut::<4>().0 {
                *px = bg;
            }
        }

        // 3. Background tilemap (32x32 with per-column vertical scroll, visarea y=16..240)
        let tile_count = self.tiles.len();
        let charbank_shift = if self.main_bus.kind.is_imago() {
            usize::from(self.main_bus.charbank) * 0x100
        } else {
            usize::from(self.main_bus.charbank)
        };
        for sy in 0..224usize {
            let eff_y = if self.main_bus.flip_y { 239 - sy } else { sy + 16 };
            for sx in 0..256usize {
                let eff_x = if self.main_bus.flip_x { 255 - sx } else { sx };
                let col = eff_x >> 3;
                let scroll_y = usize::from(self.main_bus.attributesram[col * 2]);
                let color_base = usize::from(
                    self.main_bus.colorbank | (self.main_bus.attributesram[col * 2 + 1] & 0x07),
                ) * 8;
                let tile_y = (eff_y + scroll_y) & 0xFF;
                let row = tile_y >> 3;
                let code = charbank_shift | usize::from(self.main_bus.videoram[row * 32 + col]);
                let pen = self.tiles[code % tile_count][(tile_y & 7) * 8 + (eff_x & 7)];
                if pen != 0 {
                    let pal_idx = (color_base + usize::from(pen)) & 0xFF;
                    let off = (sy * 256 + sx) * 4;
                    pixels[off..off + 4].copy_from_slice(&self.palette[pal_idx]);
                }
            }
        }

        // 4. Sprites (8 entries in spriteram, reverse order matching MAME draw_sprites)
        let hw_type = self.main_bus.kind.hardware_type();
        let min_x = if self.main_bus.flip_x { 0usize } else { 16usize };
        let max_x = if self.main_bus.flip_x { 240usize } else { 256usize };
        let imago_decoded = if hw_type == 3 {
            Some(decode_16x16x3(&self.main_bus.imago_sprites_ram))
        } else {
            None
        };
        let spr_bank: &[[u8; 256]] = imago_decoded.as_deref().unwrap_or(&self.sprites);
        let spr_count = spr_bank.len().max(1);

        for slot in (0..8usize).rev() {
            let base = slot * 4;
            let mut sx = self.main_bus.spriteram[base + 3];
            let mut sy = 240u8.wrapping_sub(self.main_bus.spriteram[base]);
            let attr1 = self.main_bus.spriteram[base + 1];
            let color_base =
                usize::from(self.main_bus.colorbank | (self.main_bus.spriteram[base + 2] & 0x07))
                    * 8;

            let (code, mut flipx, mut flipy) = match hw_type {
                3 => (usize::from(attr1 & 0x3F), false, false),
                2 => (usize::from(attr1 & 0x7F), false, (attr1 & 0x80) != 0),
                1 => (usize::from(attr1 & 0x7F), false, (attr1 & 0x80) == 0),
                _ => (usize::from((attr1 & 0x3F) | 0x40), (attr1 & 0x40) == 0, (attr1 & 0x80) != 0),
            };

            if self.main_bus.flip_x {
                sx = 240u8.wrapping_sub(sx);
                flipx = !flipx;
            }
            if self.main_bus.flip_y {
                sy = 240u8.wrapping_sub(sy);
                flipy = !flipy;
            }

            let spr = &spr_bank[code % spr_count];
            for py in 0..16usize {
                let scr_y = usize::from(sy).wrapping_add(py) & 0xFF;
                if !(16..240).contains(&scr_y) {
                    continue;
                }
                let src_y = if flipy { 15 - py } else { py };
                for px in 0..16usize {
                    let scr_x = usize::from(sx).wrapping_add(px) & 0xFF;
                    if scr_x < min_x || scr_x >= max_x {
                        continue;
                    }
                    let src_x = if flipx { 15 - px } else { px };
                    let pen = spr[src_y * 16 + src_x];
                    if pen != 0 {
                        let pal_idx = (color_base + usize::from(pen)) & 0xFF;
                        let off = ((scr_y - 16) * 256 + scr_x) * 4;
                        pixels[off..off + 4].copy_from_slice(&self.palette[pal_idx]);
                    }
                }
            }
        }

        // 5. Imago foreground tilemap
        if self.main_bus.kind.is_imago() && !self.imago_fg_tiles.is_empty() {
            let fg_count = self.imago_fg_tiles.len();
            for sy in 0..224usize {
                let ty = (sy + 16) >> 3;
                let py = (sy + 16) & 7;
                for sx in 0..256usize {
                    let tx = sx >> 3;
                    let px = sx & 7;
                    let code = usize::from(self.main_bus.imago_fg_vram[ty * 32 + tx]);
                    let pen = self.imago_fg_tiles[code % fg_count][py * 8 + px];
                    if pen != 0 {
                        let pal_idx = (16 + usize::from(pen)) & 0xFF;
                        let off = (sy * 256 + sx) * 4;
                        pixels[off..off + 4].copy_from_slice(&self.palette[pal_idx]);
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for FastfredDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.main_bus.kind.has_sound_cpu() {
            "Kaneko Fast Freddie (2x Z80 @ 3.072 MHz, 2x AY-3-8910)".to_string()
        } else {
            "Kaneko Jump Coaster (Z80 @ 3.072 MHz, AY-3-8910)".to_string()
        }
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.sound_cpu = crate::z80::power_on();
        self.main_bus.work_ram.fill(0);
        self.main_bus.videoram.fill(0);
        self.main_bus.imago_fg_vram.fill(0);
        self.main_bus.attributesram.fill(0);
        self.main_bus.spriteram.fill(0);
        self.main_bus.extra_attr_ram.fill(0);
        self.main_bus.imago_sprites_ram.fill(0);
        self.main_bus.imago_sprites_address = 0;
        self.main_bus.imago_sprites_bank = 0;
        self.main_bus.imago_dma_irq = false;
        self.main_bus.bgcolor = 0;
        self.main_bus.charbank = 0;
        self.main_bus.colorbank = 0;
        self.main_bus.flip_x = false;
        self.main_bus.flip_y = false;
        self.main_bus.nmi_mask = false;
        self.main_bus.soundlatch = 0;
        self.main_bus.ay_main = Ym2149::ay38910();
        self.main_bus.ay_main_addr = 0;
        self.main_bus.last_code_pc = 0;
        self.sound_bus.ram.fill(0);
        self.sound_bus.soundlatch = 0;
        self.sound_bus.nmi_mask = false;
        self.sound_bus.ay[0] = Ym2149::ay38910();
        self.sound_bus.ay[1] = Ym2149::ay38910();
        self.sound_bus.ay_addr = [0; 2];
        self.frame_count = 0;
        self.dc_prev_in = 0.0;
        self.dc_prev_out = 0.0;
        self.mixer.reset();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let main_start = self.main_cpu.cycles();
        let sound_start = self.sound_cpu.cycles();
        let native_per_frame = (AY_NATIVE_RATE_HZ / 60.0).round() as usize; // 3200
        let native_per_slice = native_per_frame / 4;
        self.native_audio.clear();

        let mut vblank_fired = false;
        for slice in 0..4u64 {
            let main_target = main_start + MAIN_CYCLES_PER_FRAME * (slice + 1) / 4;
            let vblank_at = main_start + MAIN_VBLANK_CYCLES;
            if !vblank_fired && main_target >= vblank_at {
                self.main_cpu.run(&mut self.main_bus, vblank_at);
                if self.main_bus.nmi_mask {
                    self.main_cpu.nmi();
                }
                vblank_fired = true;
            }
            self.main_cpu.run(&mut self.main_bus, main_target);

            if self.main_bus.kind.has_sound_cpu() {
                self.sound_bus.soundlatch = self.main_bus.soundlatch;
                if self.sound_bus.nmi_mask {
                    self.sound_cpu.nmi();
                }
                let snd_target = sound_start + SOUND_CYCLES_PER_FRAME * (slice + 1) / 4;
                self.sound_cpu.run(&mut self.sound_bus, snd_target);

                for _ in 0..native_per_slice {
                    self.sound_bus.ay[0].clock_many(8);
                    self.sound_bus.ay[1].clock_many(8);
                    let x = (f64::from(self.sound_bus.ay[0].output())
                        + f64::from(self.sound_bus.ay[1].output()))
                        * AY_GAIN;
                    let y = x - self.dc_prev_in + 0.9992 * self.dc_prev_out;
                    self.dc_prev_in = x;
                    self.dc_prev_out = y;
                    self.native_audio
                        .push(y.clamp(f64::from(i16::MIN), f64::from(i16::MAX)) as i16);
                }
            } else {
                for _ in 0..native_per_slice {
                    self.main_bus.ay_main.clock_many(8);
                    let x = f64::from(self.main_bus.ay_main.output()) * AY_GAIN;
                    let y = x - self.dc_prev_in + 0.9992 * self.dc_prev_out;
                    self.dc_prev_in = x;
                    self.dc_prev_out = y;
                    self.native_audio
                        .push(y.clamp(f64::from(i16::MIN), f64::from(i16::MAX)) as i16);
                }
            }
        }

        self.frame_count = self.frame_count.wrapping_add(1);
        if render_video {
            self.render_frame();
        }

        if render_audio {
            self.mixer.begin_frame(SAMPLES_PER_FRAME);
            self.mixer.mix_resampled_mono(&self.native_audio, 220);
            let _ = self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn state(&mut self, io: &mut StateIo) {
        Stateful::state(self, io);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main_bus.work_ram)
    }
}

impl Stateful for FastfredDriver {
    fn state(&mut self, io: &mut StateIo) {
        self.main_cpu.state(io);
        self.sound_cpu.state(io);
        self.main_bus.work_ram.state(io);
        self.main_bus.videoram.state(io);
        self.main_bus.imago_fg_vram.state(io);
        self.main_bus.attributesram.state(io);
        self.main_bus.spriteram.state(io);
        self.main_bus.extra_attr_ram.state(io);
        self.main_bus.imago_sprites_ram.state(io);
        self.main_bus.imago_sprites_address.state(io);
        self.main_bus.imago_sprites_bank.state(io);
        self.main_bus.imago_dma_irq.state(io);
        self.main_bus.bgcolor.state(io);
        self.main_bus.charbank.state(io);
        self.main_bus.colorbank.state(io);
        self.main_bus.flip_x.state(io);
        self.main_bus.flip_y.state(io);
        self.main_bus.nmi_mask.state(io);
        self.main_bus.soundlatch.state(io);
        self.main_bus.ay_main.state(io);
        self.main_bus.ay_main_addr.state(io);
        self.main_bus.last_code_pc.state(io);
        self.sound_bus.ram.state(io);
        self.sound_bus.soundlatch.state(io);
        self.sound_bus.nmi_mask.state(io);
        self.sound_bus.ay[0].state(io);
        self.sound_bus.ay[1].state(io);
        self.sound_bus.ay_addr.state(io);
        self.frame_count.state(io);
        state_f64(&mut self.dc_prev_in, io);
        state_f64(&mut self.dc_prev_out, io);
        self.mixer.state(io);
        if io.loading() {
            self.render_frame();
        }
    }
}

/// Factory constructor for the Fast Freddie / Jump Coaster / Imago driver family.
///
/// # Errors
/// Returns an error if the ROM set is missing required regions.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(FastfredDriver::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use super::AY_GAIN;

    #[test]
    fn one_ay_channel_swings_an_eighth_of_full_scale_as_on_the_board() {
        // Route 0.25 of a channel that swings half of full scale.
        let swing = AY_GAIN * 220.0 / 256.0;
        assert!((swing - 0.125 * 32_767.0).abs() < 50.0, "{swing}");
    }
}
