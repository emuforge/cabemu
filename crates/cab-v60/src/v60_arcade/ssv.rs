//! Seta / Sammy / Visco SSV arcade board driver (`seta_ssv`).
//!
//! Hardware summary (from audited MAME `mame0289` `seta/ssv.cpp`, `seta/ssv_v.cpp`, `seta/st0020.cpp`):
//! - Main CPU: NEC V60 (`Model::V60`) @ 16.000 MHz (`48 MHz / 3`), 24-bit address space.
//! - Sound: Ensoniq ES5506 (OTTO) @ 16.000 MHz, 4 sample ROM banks (banked on `srmp7`).
//! - Optional Math DSP: Seta ST-010 (NEC uPD96050) @ 10.000 MHz on `drifto94`, `stmblade`, `twineag2`.
//! - Video: Seta ST-0006 multi-sprite and floating row-scroll tilemap processor with 2-bit / 4-bit
//!   palette-index shadows, 32,768-color `xRGB_888` palette (ST-0004), dynamic GFX RAM on `eaglshot`,
//!   and auxiliary ST-0020 zooming sprites + blitter + tilemap on `gdfs`.
//! - Controls: Standard 2-player joystick/buttons, 6-button fighter (`survarts`), modern gamepad
//!   driving adaptation (`drifto94`), uPD4701 trackball (`eaglshot`), ADC0809 dual light-gun +
//!   93C46 serial EEPROM (`gdfs`), mahjong matrix, quiz 4-button, and uPD7001 serial dial (`sxyreact`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_es5505::{Es550x, SampleEndian};
use forge_state::{StateIo, Stateful};
use forge_upd7725::Upd7725;
use forge_v60::{Bus as V60Bus, Model as V60Model, V60};

use crate::drive::{Drive, Shifter};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};

use super::ssv_roms::SSV_REFRESH_HZ;

const V60_CLOCK_HZ: f64 = 48_000_000.0 / 3.0;
const ES5506_NATIVE_RATE: f64 = 16_000_000.0 / 512.0; // 31,250 Hz (32 voices)
const TOTAL_LINES: u32 = 262;
const VBLANK_LINE: u32 = 240;
const DSP_INST_PER_FRAME: u32 = 41_667; // 10 MHz / 4 cycles per op / 60 Hz
const SAMPLES_PER_FRAME: usize = 735; // 44100 / 60 Hz
const STATE_TAG: [u8; 4] = *b"SSV0";
const STATE_VERSION: u32 = 1;

/// Board sub-variant capturing SSV ROM-board differences.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SsvVariant {
    Drifto94,
    Twineag2,
    Gdfs,
    Eaglshot,
    Survarts,
    Ultrax,
    Ryorioh,
    Keithlcy,
    Pastelis,
    Mslider,
    Meosism,
    Cairblad,
    Sxyreact,
    Srmp4,
    Srmp7,
    Hypreact,
    Hypreac2,
    Janjans1,
    Jsk,
}

/// Control scheme used for input port synthesis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ControlScheme {
    Joystick,
    Fighter6,
    Driving,
    Trackball,
    LightGun,
    Quiz,
    Mahjong,
    Pachinko,
    Medal,
}

/// BPP mask/shift lookup table matching SSV ST-0006 `drawgfx_line`.
const BPP_MASK_TABLE: [(u8, u8); 8] =
    [(0x3F, 0), (0xFF, 0), (0x3F, 0), (0xFF, 0), (0x0F, 0), (0xF0, 4), (0x3F, 0), (0xFF, 0)];

/// Compact 93C46 (64 x 16-bit) Microwire serial EEPROM for `gdfs`.
#[derive(Clone)]
struct Eeprom93c46x16 {
    words: [u16; 64],
    /// The words as bytes, high byte first, for `ArcadeDriver::nvram` (not saved: kept from `words`).
    bytes: [u8; 128],
    cs: bool,
    clk: bool,
    writable: bool,
    phase: u8,
    bits: u16,
    bit_count: u8,
    opcode: u8,
    addr: u8,
    shift_out: u16,
    out_bits: u8,
    do_pin: bool,
}

impl Eeprom93c46x16 {
    fn sync_bytes(&mut self) {
        for (b, w) in self.bytes.as_chunks_mut::<2>().0.iter_mut().zip(self.words) {
            *b = w.to_be_bytes();
        }
    }

    /// Loads saved contents (64 words, high byte first).
    fn load_saved(&mut self, data: &[u8]) {
        for (w, b) in self.words.iter_mut().zip(data.as_chunks::<2>().0) {
            *w = u16::from_be_bytes(*b);
        }
        self.sync_bytes();
    }

    fn new() -> Self {
        Self {
            words: [0xFFFF; 64],
            bytes: [0xFF; 128],
            cs: false,
            clk: false,
            writable: false,
            phase: 0,
            bits: 0,
            bit_count: 0,
            opcode: 0,
            addr: 0,
            shift_out: 0,
            out_bits: 0,
            do_pin: true,
        }
    }

    fn write_pins(&mut self, cs: bool, clk: bool, di: bool) {
        let rise = clk && !self.clk;
        self.clk = clk;
        if !cs {
            self.cs = false;
            self.phase = 0;
            self.bits = 0;
            self.bit_count = 0;
            self.do_pin = true;
            return;
        }
        self.cs = true;
        if !rise {
            return;
        }
        match self.phase {
            0 => {
                // Wait for start bit 1.
                if di {
                    self.phase = 1;
                    self.bits = 0;
                    self.bit_count = 0;
                }
            }
            1 => {
                // Collect 2-bit opcode + 6-bit address = 8 bits.
                self.bits = (self.bits << 1) | u16::from(di);
                self.bit_count += 1;
                if self.bit_count == 8 {
                    self.opcode = ((self.bits >> 6) & 3) as u8;
                    self.addr = (self.bits & 0x3F) as u8;
                    match self.opcode {
                        0b10 => {
                            // READ: dummy 0 then 16 data bits MSB-first.
                            self.shift_out = self.words[usize::from(self.addr)];
                            self.out_bits = 16;
                            self.do_pin = false;
                            self.phase = 3;
                        }
                        0b01 => {
                            // WRITE: collect 16 data bits.
                            self.bits = 0;
                            self.bit_count = 0;
                            self.phase = 2;
                        }
                        0b11 => {
                            // ERASE word.
                            if self.writable {
                                self.words[usize::from(self.addr)] = 0xFFFF;
                                self.sync_bytes();
                            }
                            self.do_pin = true;
                            self.phase = 4;
                        }
                        0b00 => {
                            // EWDS / WRAL / ERAL / EWEN based on top 2 address bits.
                            match self.addr >> 4 {
                                0b00 => {
                                    self.writable = false;
                                    self.phase = 4;
                                }
                                0b11 => {
                                    self.writable = true;
                                    self.phase = 4;
                                }
                                0b10 => {
                                    if self.writable {
                                        self.words.fill(0xFFFF);
                                        self.sync_bytes();
                                    }
                                    self.phase = 4;
                                }
                                _ => {
                                    self.bits = 0;
                                    self.bit_count = 0;
                                    self.phase = 2;
                                }
                            }
                        }
                        _ => self.phase = 4,
                    }
                }
            }
            2 => {
                self.bits = (self.bits << 1) | u16::from(di);
                self.bit_count += 1;
                if self.bit_count == 16 {
                    if self.writable {
                        if self.opcode == 0b01 {
                            self.words[usize::from(self.addr)] = self.bits;
                            self.sync_bytes();
                        } else if self.opcode == 0b00 && (self.addr >> 4) == 0b01 {
                            self.words.fill(self.bits);
                            self.sync_bytes();
                        }
                    }
                    self.do_pin = true;
                    self.phase = 4;
                }
            }
            3 => {
                if self.out_bits > 0 {
                    self.do_pin = (self.shift_out & 0x8000) != 0;
                    self.shift_out <<= 1;
                    self.out_bits -= 1;
                } else {
                    self.do_pin = true;
                    self.phase = 4;
                }
            }
            _ => {
                self.do_pin = true;
            }
        }
    }

    #[inline]
    fn do_read(&self) -> u16 {
        u16::from(self.do_pin)
    }
}

impl Stateful for Eeprom93c46x16 {
    fn state(&mut self, io: &mut StateIo) {
        self.words.state(io);
        if io.loading() {
            self.sync_bytes();
        }
        self.cs.state(io);
        self.clk.state(io);
        self.writable.state(io);
        self.phase.state(io);
        self.bits.state(io);
        self.bit_count.state(io);
        self.opcode.state(io);
        self.addr.state(io);
        self.shift_out.state(io);
        self.out_bits.state(io);
        self.do_pin.state(io);
    }
}

/// Minimal NEC uPD4701A 2-axis trackball counter (`eaglshot`).
#[derive(Clone, Default)]
struct Upd4701 {
    cs: bool,
    xy: bool,
    ul: bool,
    x_counter: i16,
    y_counter: i16,
    latch_x: u16,
    latch_y: u16,
}

impl Upd4701 {
    fn write_ctrl(&mut self, data: u8) {
        let new_cs = (data & 0x40) == 0;
        let ul = (data & 0x20) != 0;
        let xy = (data & 0x10) != 0;
        let reset_x = (data & 0x08) != 0;
        let reset_y = (data & 0x04) != 0;
        if new_cs && !self.cs {
            self.latch_x = (self.x_counter as u16) & 0x0FFF;
            self.latch_y = (self.y_counter as u16) & 0x0FFF;
        }
        if reset_x {
            self.x_counter = 0;
        }
        if reset_y {
            self.y_counter = 0;
        }
        self.cs = new_cs;
        self.ul = ul;
        self.xy = xy;
    }

    fn read_data(&self) -> u8 {
        if !self.cs {
            return 0xFF;
        }
        let val = if self.xy { self.latch_y } else { self.latch_x };
        if self.ul { ((val >> 8) & 0x0F) as u8 } else { (val & 0xFF) as u8 }
    }
}

/// Auxiliary Seta ST-0020 zooming sprites + blitter chip (`gdfs`).
struct St0020 {
    spriteram: Vec<u16>,
    regs: [u16; 0x80],
    gfxram: Vec<u8>,
    gfxram_bank: usize,
    rom: Vec<u8>,
}

impl St0020 {
    fn new(rom: Vec<u8>) -> Self {
        Self {
            spriteram: vec![0; 0x8_0000 / 2],
            regs: [0; 0x80],
            gfxram: vec![0; 4 * 0x10_0000],
            gfxram_bank: 0,
            rom,
        }
    }

    fn reset(&mut self) {
        self.spriteram.fill(0);
        self.regs.fill(0);
        self.gfxram.fill(0);
        self.gfxram_bank = 0;
    }

    fn do_blit(&mut self) {
        let src =
            (usize::from(self.regs[0xC0 / 2]) | (usize::from(self.regs[0xC2 / 2]) << 16)) << 1;
        let dst =
            (usize::from(self.regs[0xC4 / 2]) | (usize::from(self.regs[0xC6 / 2]) << 16)) << 4;
        let len = usize::from(self.regs[0xC8 / 2]) << 4;
        if len > 0
            && src.saturating_add(len) <= self.rom.len()
            && dst.saturating_add(len) <= self.gfxram.len()
        {
            self.gfxram[dst..dst + len].copy_from_slice(&self.rom[src..src + len]);
        }
    }

    fn write_reg_u16(&mut self, word_off: usize, val: u16, mask: u16) {
        let idx = word_off & 0x7F;
        let merged = (self.regs[idx] & !mask) | (val & mask);
        self.regs[idx] = merged;
        match idx {
            0x45 => {
                // 0x8a / 2
                if (mask & 0x00FF) != 0 {
                    self.gfxram_bank = usize::from(merged & 3);
                }
            }
            0x65 => {
                // 0xca / 2: start blit
                self.do_blit();
            }
            _ => {}
        }
    }

    fn draw_sprites(&self, fb_idx: &mut [u16], width: usize, height: usize) {
        let total_tiles = self.gfxram.len() / 128;
        if total_tiles == 0 {
            return;
        }
        let mut tx_lut = [0u8; 512];
        for pri in 0..=0xFu16 {
            let pri_bits = pri << 4;
            let mut s1 = 0usize;
            while s1 + 4 <= 0x1000 {
                let xoffs = i32::from(self.spriteram[s1]);
                let yoffs = i32::from(self.spriteram[s1 + 1]);
                let sprite = self.spriteram[s1 + 2];
                let num = usize::from(self.spriteram[s1 + 3]) % 0x101;
                s1 += 4;
                if (sprite & 0x8000) != 0 {
                    break;
                }
                let spritebase = usize::from(sprite & 0x7FFF) * 8;
                for n in 0..num {
                    let base = (spritebase + n * 8) & 0x3_FFFF;
                    if base + 6 > self.spriteram.len() {
                        break;
                    }
                    let mut code = usize::from(self.spriteram[base]);
                    let attr = self.spriteram[base + 1];
                    let sx_raw = i32::from(self.spriteram[base + 2]);
                    let sy_raw = i32::from(self.spriteram[base + 3]);
                    let zoom = self.spriteram[base + 4];
                    let size = self.spriteram[base + 5];

                    if (size & 0x00F0) != pri_bits {
                        break;
                    }
                    let flipx = (attr & 0x8000) != 0;
                    let flipy = (attr & 0x4000) != 0;
                    let color_raw = usize::from(attr & 0x07FF);
                    let color = if (color_raw & 0x0400) != 0 {
                        color_raw & 0x03FF
                    } else {
                        (color_raw & 0x03FF) * 4
                    };
                    // granularity = 16, and MAME passes color * 4 -> color * 64
                    let color_base = ((color * 64) & 0x7FFF) as u16;

                    let xnum = (1usize << (size & 3)).div_ceil(2);
                    let ynum = 1usize << ((size >> 2) & 3);

                    let sx_s = (((sx_raw + xoffs) & 0x3FF) << 22) >> 22;
                    let sy_s = -((((sy_raw + yoffs) & 0x3FF) << 22) >> 22);

                    let total_w = i32::from(zoom & 0xFF) + 1;
                    let total_h = i32::from((zoom >> 8) & 0xFF) + 1;
                    let xdim = (total_w << 16) / (xnum as i32);
                    let ydim = (total_h << 16) / (ynum as i32);

                    // Cull entire sprite if offscreen.
                    if sx_s + total_w <= 0
                        || sx_s >= width as i32
                        || sy_s + total_h <= 0
                        || sy_s >= height as i32
                    {
                        continue;
                    }

                    for xi in 0..xnum {
                        let gx = if flipx { xnum - 1 - xi } else { xi };
                        let dst_x0 = ((sx_s << 16) + (gx as i32) * xdim) >> 16;
                        let dst_x1 = ((sx_s << 16) + ((gx as i32) + 1) * xdim) >> 16;
                        let tile_w = (dst_x1 - dst_x0).max(1) as usize;
                        let clamped_w = tile_w.min(tx_lut.len());
                        for (dx, slot) in tx_lut[..clamped_w].iter_mut().enumerate() {
                            let src_x = (dx * 16) / tile_w;
                            *slot = if flipx { (15 - src_x) as u8 } else { src_x as u8 };
                        }

                        for yi in 0..ynum {
                            let tile_code = code % total_tiles;
                            code += 1;
                            let gy = if flipy { ynum - 1 - yi } else { yi };
                            let dst_y0 = ((sy_s << 16) + (gy as i32) * ydim) >> 16;
                            let dst_y1 = ((sy_s << 16) + ((gy as i32) + 1) * ydim) >> 16;
                            let tile_h = (dst_y1 - dst_y0).max(1);
                            if dst_x0 + clamped_w as i32 <= 0
                                || dst_x0 >= width as i32
                                || dst_y0 + tile_h <= 0
                                || dst_y0 >= height as i32
                            {
                                continue;
                            }
                            let tile_base = tile_code * 128;
                            let y_start = (-dst_y0).max(0);
                            let y_end = (height as i32 - dst_y0).min(tile_h);
                            let x_start = (-dst_x0).max(0) as usize;
                            let x_end = (width as i32 - dst_x0).min(clamped_w as i32) as usize;
                            for dy in y_start..y_end {
                                let src_y = ((dy * 8) / tile_h) as usize;
                                let ty = if flipy { 7 - src_y } else { src_y };
                                let src_row =
                                    &self.gfxram[tile_base + ty * 16..tile_base + ty * 16 + 16];
                                let dst_row =
                                    &mut fb_idx[(dst_y0 + dy) as usize * width..][..width];
                                for dx in x_start..x_end {
                                    let pen = src_row[usize::from(tx_lut[dx])];
                                    if pen != 0 {
                                        dst_row[(dst_x0 as usize).wrapping_add(dx)] =
                                            (color_base.wrapping_add(u16::from(pen))) & 0x7FFF;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Bus-visible hardware state of an SSV board.
struct SsvBoard {
    variant: SsvVariant,
    controls: ControlScheme,
    rom_base: u32,
    rom_mask: usize,
    main_rom: Vec<u8>,
    main_ram: Vec<u8>,
    extra_ram: Vec<u8>,
    nvram: Vec<u8>,
    spriteram: Vec<u16>,
    pal_ram: Vec<u8>,
    palette_rgba: Vec<[u8; 4]>,
    extra_vram: Vec<u8>,
    scroll: [u16; 0x40],
    irq_vectors: [u16; 0x40],
    requested_int: u8,
    irq_enable: u16,
    irq_line: bool,
    enable_video: bool,
    interrupt_ultrax: bool,
    raster_irq_enabled: bool,
    tile_code: [u32; 16],
    input_sel: u16,
    srmp7_snd_bank: u8,
    latches: [u32; 8],
    prng: u32,
    in_vblank: bool,
    in_hblank: bool,
    // Inputs
    dsw1: u8,
    dsw2: u8,
    p1: u8,
    p2: u8,
    system: u8,
    add_buttons: u8,
    mahjong_keys: [u8; 4],
    // Sound
    ensoniq: Es550x,
    snd_banks: [Vec<u8>; 4],
    // Optional ST-010 uPD96050 DSP
    dsp: Option<Upd7725>,
    // Optional Eagle Shot Golf dynamic GFX RAM + banked ROM + uPD4701
    eaglshot_gfxram: Vec<u8>,
    eaglshot_gfxdata: Vec<u8>,
    eaglshot_gfxbank: usize,
    upd4701: Upd4701,
    // Optional GDFS ST-0020 + extra tilemap + ADC0809 + 93C46 EEPROM
    st0020: Option<St0020>,
    gdfs_tmapram: Vec<u16>,
    gdfs_extra_ram: Vec<u8>,
    gdfs_tmapscroll: [u16; 0x20],
    gdfs_tiles: Vec<u8>,
    eeprom: Eeprom93c46x16,
    adc_channel: u8,
    adc_start_prev: bool,
    adc_values: [u8; 4],
    // Optional Sexy Reaction serial dial ADC
    dial_value: u8,
    dial_shift: u8,
    dial_cs_prev: bool,
    dial_sck_prev: bool,
    ballswitch: u16,
    // Pre-decoded linear 8bpp 16x8 sprite tiles (for non-eaglshot games)
    decoded_sprites: Vec<u8>,
}

impl SsvBoard {
    #[inline]
    fn update_palette_entry(&mut self, color_idx: usize) {
        let base = color_idx * 4;
        if base + 3 < self.pal_ram.len() && color_idx < self.palette_rgba.len() {
            // V60 little-endian xRGB_888: byte0 = B, byte1 = G, byte2 = R, byte3 = x
            let b = self.pal_ram[base];
            let g = self.pal_ram[base + 1];
            let r = self.pal_ram[base + 2];
            self.palette_rgba[color_idx] = [r, g, b, 0xFF];
        }
    }

    #[inline]
    fn next_rand(&mut self) -> u16 {
        self.prng = self.prng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.prng >> 16) as u16
    }

    fn mahjong_input_r(&self, mode: SsvVariant) -> u16 {
        let sel = self.input_sel;
        match mode {
            SsvVariant::Hypreact | SsvVariant::Hypreac2 => {
                let mut res = 0x3Fu16;
                if (sel & 1) != 0 {
                    res &= u16::from(self.mahjong_keys[0]);
                }
                if (sel & 2) != 0 {
                    res &= u16::from(self.mahjong_keys[1]);
                }
                if (sel & 4) != 0 {
                    res &= u16::from(self.mahjong_keys[2]);
                }
                if (sel & 8) != 0 {
                    res &= u16::from(self.mahjong_keys[3]);
                }
                res | 0x00C0
            }
            SsvVariant::Srmp4 | SsvVariant::Janjans1 => {
                let mut res = 0x3Fu16;
                if (sel & 2) != 0 {
                    res &= u16::from(self.mahjong_keys[3]);
                }
                if (sel & 4) != 0 {
                    res &= u16::from(self.mahjong_keys[2]);
                }
                if (sel & 8) != 0 {
                    res &= u16::from(self.mahjong_keys[1]);
                }
                if (sel & 16) != 0 {
                    res &= u16::from(self.mahjong_keys[0]);
                }
                reverse_6bits(res) | 0xFFC0
            }
            SsvVariant::Srmp7 => {
                let mut res = 0x3Fu16;
                if (sel & 2) != 0 {
                    res &= u16::from(self.mahjong_keys[2]);
                }
                if (sel & 4) != 0 {
                    res &= u16::from(self.mahjong_keys[1]);
                }
                if (sel & 8) != 0 {
                    res &= u16::from(self.mahjong_keys[0]);
                }
                if (sel & 16) != 0 {
                    res &= u16::from(self.mahjong_keys[3]);
                }
                reverse_6bits(res) | 0x00C0
            }
            _ => 0xFFFF,
        }
    }

    fn read_word_aligned(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        // Fast path: ROM and Main RAM.
        if a >= self.rom_base {
            let off = ((a - self.rom_base) as usize) & self.rom_mask;
            if off + 1 < self.main_rom.len() {
                return u16::from_le_bytes([self.main_rom[off], self.main_rom[off + 1]]);
            }
            return 0xFFFF;
        }
        if a < 0x01_0000 {
            let off = a as usize;
            return u16::from_le_bytes([self.main_ram[off], self.main_ram[off + 1]]);
        }
        if (0x10_0000..0x14_0000).contains(&a) {
            return self.spriteram[((a - 0x10_0000) >> 1) as usize];
        }
        if (0x14_0000..0x16_0000).contains(&a) {
            let off = (a - 0x14_0000) as usize;
            return u16::from_le_bytes([self.pal_ram[off], self.pal_ram[off + 1]]);
        }
        if (0x16_0000..0x18_0000).contains(&a) {
            let off = (a - 0x16_0000) as usize;
            return u16::from_le_bytes([self.extra_vram[off], self.extra_vram[off + 1]]);
        }
        if (0x1C_0000..0x1C_0080).contains(&a) {
            if a == 0x1C_0000 {
                let mut ret = 0u16;
                if self.in_vblank {
                    ret |= 0x3000;
                }
                if self.in_hblank {
                    ret |= 0x0800;
                }
                return ret;
            }
            return self.scroll[((a - 0x1C_0000) >> 1) as usize];
        }
        if (0x21_0000..0x21_0020).contains(&a) {
            return match a {
                0x21_0002 => u16::from(self.dsw1),
                0x21_0004 => u16::from(self.dsw2),
                0x21_0008 => u16::from(self.p1),
                0x21_000A => u16::from(self.p2),
                0x21_000C => u16::from(self.system),
                _ => 0x0000,
            };
        }
        if (0x30_0000..0x30_0080).contains(&a) {
            if self.variant == SsvVariant::Srmp7 && a == 0x30_0076 {
                return 0x0080;
            }
            let reg_off = ((a - 0x30_0000) >> 1) as u8;
            return u16::from(self.ensoniq.read_u8(reg_off));
        }

        // Variant-specific read regions.
        match self.variant {
            SsvVariant::Drifto94 => match a {
                0x48_0000 => {
                    if let Some(dsp) = &mut self.dsp {
                        dsp.run(32);
                        u16::from(dsp.read_data())
                    } else {
                        0
                    }
                }
                0x48_2000..=0x48_2FFE => {
                    if let Some(dsp) = &mut self.dsp {
                        dsp.run(32);
                        let off = ((a - 0x48_2000) >> 1) as u16;
                        u16::from(dsp.read_ram_u8(off))
                    } else {
                        0
                    }
                }
                0x51_0000 | 0x52_0000 => self.next_rand(),
                0x58_0000..=0x58_07FE => {
                    let off = (a - 0x58_0000) as usize;
                    u16::from_le_bytes([self.nvram[off], self.nvram[off + 1]])
                }
                _ => 0,
            },
            SsvVariant::Twineag2 => match a {
                0x01_0000..=0x03_FFFE => {
                    let off = (a - 0x01_0000) as usize;
                    u16::from_le_bytes([self.extra_ram[off], self.extra_ram[off + 1]])
                }
                0x48_0000 => {
                    if let Some(dsp) = &mut self.dsp {
                        dsp.run(32);
                        u16::from(dsp.read_data())
                    } else {
                        0
                    }
                }
                0x48_2000..=0x48_2FFE => {
                    if let Some(dsp) = &mut self.dsp {
                        dsp.run(32);
                        let off = ((a - 0x48_2000) >> 1) as u16;
                        u16::from(dsp.read_ram_u8(off))
                    } else {
                        0
                    }
                }
                _ => 0,
            },
            SsvVariant::Ultrax => {
                if (0x01_0000..0x04_0000).contains(&a) {
                    let off = (a - 0x01_0000) as usize;
                    u16::from_le_bytes([self.extra_ram[off], self.extra_ram[off + 1]])
                } else {
                    0
                }
            }
            SsvVariant::Survarts => match a {
                0x40_0000..=0x43_FFFE => {
                    let off = (a - 0x40_0000) as usize;
                    u16::from_le_bytes([self.extra_ram[off], self.extra_ram[off + 1]])
                }
                0x50_0008 => u16::from(self.add_buttons),
                _ => 0,
            },
            SsvVariant::Mslider => {
                if (0x01_0000..0x02_0000).contains(&a) {
                    let off = (a - 0x01_0000) as usize;
                    u16::from_le_bytes([self.main_ram[off], self.main_ram[off + 1]])
                } else {
                    0
                }
            }
            SsvVariant::Meosism | SsvVariant::Cairblad => {
                if (0x58_0000..0x59_0000).contains(&a) {
                    let off = (a - 0x58_0000) as usize;
                    u16::from_le_bytes([self.nvram[off], self.nvram[off + 1]])
                } else {
                    0
                }
            }
            SsvVariant::Sxyreact => match a {
                0x50_0002 => self.ballswitch,
                0x50_0004 => {
                    if (self.dial_shift & 0x80) != 0 {
                        0x0080
                    } else {
                        0x0000
                    }
                }
                0x58_0000..=0x58_FFFE => {
                    let off = (a - 0x58_0000) as usize;
                    u16::from_le_bytes([self.nvram[off], self.nvram[off + 1]])
                }
                _ => 0,
            },
            SsvVariant::Srmp4 => {
                if a == 0xC0_000A {
                    self.mahjong_input_r(SsvVariant::Srmp4)
                } else {
                    0
                }
            }
            SsvVariant::Srmp7 => match a {
                0x01_0000..=0x05_0FAE => {
                    let off = (a - 0x01_0000) as usize;
                    u16::from_le_bytes([self.extra_ram[off], self.extra_ram[off + 1]])
                }
                0x60_0000 => self.mahjong_input_r(SsvVariant::Srmp7),
                _ => 0,
            },
            SsvVariant::Hypreact => match a {
                0xC0_0000 => self.mahjong_input_r(SsvVariant::Hypreact),
                0xC0_0006 => self.input_sel,
                _ => 0,
            },
            SsvVariant::Hypreac2 => {
                if a == 0x50_0000 || a == 0x50_0002 {
                    self.mahjong_input_r(SsvVariant::Hypreac2)
                } else {
                    0
                }
            }
            SsvVariant::Janjans1 => {
                if a == 0x80_0002 {
                    self.mahjong_input_r(SsvVariant::Janjans1)
                } else {
                    0
                }
            }
            SsvVariant::Jsk => match a {
                0x05_0000..=0x05_FFFE => {
                    let off = (a - 0x05_0000) as usize;
                    u16::from_le_bytes([self.main_ram[off], self.main_ram[off + 1]])
                }
                0x40_0000..=0x47_FFFE => {
                    let off = (a - 0x40_0000) as usize;
                    u16::from_le_bytes([self.extra_ram[off], self.extra_ram[off + 1]])
                }
                0x90_0000..=0x90_0006 => {
                    let idx = ((a - 0x90_0000) >> 1) as usize;
                    if idx == 0 {
                        self.latches[2] &= !1;
                    }
                    self.latches[idx] as u16
                }
                _ => 0,
            },
            SsvVariant::Eaglshot => match a {
                0x18_0000..=0x1B_FFFE => {
                    let bank = usize::from(self.scroll[0x76 / 2] & 0xF);
                    let off = bank * 0x4_0000 + (a - 0x18_0000) as usize;
                    u16::from_le_bytes([self.eaglshot_gfxram[off], self.eaglshot_gfxram[off + 1]])
                }
                0xA0_0000..=0xBF_FFFE => {
                    let off = self.eaglshot_gfxbank * 0x20_0000 + (a - 0xA0_0000) as usize;
                    if off + 1 < self.eaglshot_gfxdata.len() {
                        u16::from_le_bytes([
                            self.eaglshot_gfxdata[off],
                            self.eaglshot_gfxdata[off + 1],
                        ])
                    } else {
                        0xFFFF
                    }
                }
                0xC0_0000..=0xC0_07FE => {
                    let off = (a - 0xC0_0000) as usize;
                    u16::from_le_bytes([self.nvram[off], self.nvram[off + 1]])
                }
                0xD0_0000 => u16::from(self.upd4701.read_data()),
                _ => 0,
            },
            SsvVariant::Gdfs => match a {
                0x40_0000..=0x41_FFFE => self.gdfs_tmapram[((a - 0x40_0000) >> 1) as usize],
                0x42_0000..=0x43_FFFE => {
                    let off = (a - 0x42_0000) as usize;
                    u16::from_le_bytes([self.gdfs_extra_ram[off], self.gdfs_extra_ram[off + 1]])
                }
                0x44_0000..=0x44_003E => self.gdfs_tmapscroll[((a - 0x44_0000) >> 1) as usize],
                0x54_0000 => {
                    let adc_val = u16::from(self.adc_values[usize::from(self.adc_channel & 3)]);
                    adc_val | (self.eeprom.do_read() << 8)
                }
                0x60_0000..=0x60_0FFE => {
                    let off = (a - 0x60_0000) as usize;
                    u16::from_le_bytes([self.extra_ram[off], self.extra_ram[off + 1]])
                }
                0x80_0000..=0x87_FFFE => {
                    if let Some(st) = &self.st0020 {
                        st.spriteram[((a - 0x80_0000) >> 1) as usize]
                    } else {
                        0
                    }
                }
                0x8C_0000..=0x8C_00FE => 0,
                0x90_0000..=0x9F_FFFE => {
                    if let Some(st) = &self.st0020 {
                        let off = st.gfxram_bank * 0x10_0000 + (a - 0x90_0000) as usize;
                        u16::from_le_bytes([st.gfxram[off], st.gfxram[off + 1]])
                    } else {
                        0
                    }
                }
                _ => 0,
            },
            SsvVariant::Ryorioh | SsvVariant::Keithlcy | SsvVariant::Pastelis => 0,
        }
    }

    fn write_word_aligned(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        if a < 0x01_0000 {
            let off = a as usize;
            if (mask & 0x00FF) != 0 {
                self.main_ram[off] = val as u8;
            }
            if (mask & 0xFF00) != 0 {
                self.main_ram[off + 1] = (val >> 8) as u8;
            }
            return;
        }
        if (0x10_0000..0x14_0000).contains(&a) {
            let idx = ((a - 0x10_0000) >> 1) as usize;
            self.spriteram[idx] = (self.spriteram[idx] & !mask) | (val & mask);
            return;
        }
        if (0x14_0000..0x16_0000).contains(&a) {
            let off = (a - 0x14_0000) as usize;
            if (mask & 0x00FF) != 0 {
                self.pal_ram[off] = val as u8;
            }
            if (mask & 0xFF00) != 0 {
                self.pal_ram[off + 1] = (val >> 8) as u8;
            }
            self.update_palette_entry(off >> 2);
            return;
        }
        if (0x16_0000..0x18_0000).contains(&a) {
            let off = (a - 0x16_0000) as usize;
            if (mask & 0x00FF) != 0 {
                self.extra_vram[off] = val as u8;
            }
            if (mask & 0xFF00) != 0 {
                self.extra_vram[off + 1] = (val >> 8) as u8;
            }
            return;
        }
        if (0x1C_0000..0x1C_0080).contains(&a) {
            let idx = ((a - 0x1C_0000) >> 1) as usize;
            self.scroll[idx] = (self.scroll[idx] & !mask) | (val & mask);
            return;
        }
        if a == 0x21_000E {
            if (mask & 0x00FF) != 0 {
                self.enable_video = (val & 0x0080) != 0;
            }
            return;
        }
        if (0x23_0000..0x23_0072).contains(&a) {
            let idx = ((a - 0x23_0000) >> 1) as usize;
            self.irq_vectors[idx] = (self.irq_vectors[idx] & !mask) | (val & mask);
            return;
        }
        if (0x24_0000..0x24_0072).contains(&a) {
            let level = ((a & 0x70) >> 4) as u8;
            self.requested_int &= !(1u8 << level);
            self.irq_line = (self.requested_int & (self.irq_enable as u8)) != 0;
            return;
        }
        if a == 0x26_0000 {
            self.irq_enable = (self.irq_enable & !mask) | (val & mask);
            return;
        }
        if (0x30_0000..0x30_0080).contains(&a) {
            if (mask & 0x00FF) != 0 {
                let reg_off = ((a - 0x30_0000) >> 1) as u8;
                self.ensoniq.write_u8(reg_off, val as u8);
            }
            return;
        }

        // Variant-specific write regions.
        match self.variant {
            SsvVariant::Drifto94 => match a {
                0x48_0000 => {
                    if (mask & 0x00FF) != 0
                        && let Some(dsp) = &mut self.dsp
                    {
                        dsp.write_data(val as u8);
                        dsp.run(64);
                    }
                }
                0x48_2000..=0x48_2FFE => {
                    if (mask & 0x00FF) != 0
                        && let Some(dsp) = &mut self.dsp
                    {
                        let off = ((a - 0x48_2000) >> 1) as u16;
                        dsp.write_ram_u8(off, val as u8);
                    }
                }
                0x58_0000..=0x58_07FE => {
                    let off = (a - 0x58_0000) as usize;
                    if (mask & 0x00FF) != 0 {
                        self.nvram[off] = val as u8;
                    }
                    if (mask & 0xFF00) != 0 {
                        self.nvram[off + 1] = (val >> 8) as u8;
                    }
                }
                _ => {}
            },
            SsvVariant::Twineag2 => match a {
                0x01_0000..=0x03_FFFE => {
                    let off = (a - 0x01_0000) as usize;
                    if (mask & 0x00FF) != 0 {
                        self.extra_ram[off] = val as u8;
                    }
                    if (mask & 0xFF00) != 0 {
                        self.extra_ram[off + 1] = (val >> 8) as u8;
                    }
                }
                0x48_0000 => {
                    if (mask & 0x00FF) != 0
                        && let Some(dsp) = &mut self.dsp
                    {
                        dsp.write_data(val as u8);
                        dsp.run(64);
                    }
                }
                0x48_2000..=0x48_2FFE => {
                    if (mask & 0x00FF) != 0
                        && let Some(dsp) = &mut self.dsp
                    {
                        let off = ((a - 0x48_2000) >> 1) as u16;
                        dsp.write_ram_u8(off, val as u8);
                    }
                }
                _ => {}
            },
            SsvVariant::Ultrax => {
                if (0x01_0000..0x04_0000).contains(&a) {
                    let off = (a - 0x01_0000) as usize;
                    if (mask & 0x00FF) != 0 {
                        self.extra_ram[off] = val as u8;
                    }
                    if (mask & 0xFF00) != 0 {
                        self.extra_ram[off + 1] = (val >> 8) as u8;
                    }
                }
            }
            SsvVariant::Survarts => {
                if (0x40_0000..0x44_0000).contains(&a) {
                    let off = (a - 0x40_0000) as usize;
                    if (mask & 0x00FF) != 0 {
                        self.extra_ram[off] = val as u8;
                    }
                    if (mask & 0xFF00) != 0 {
                        self.extra_ram[off + 1] = (val >> 8) as u8;
                    }
                }
            }
            SsvVariant::Mslider => {
                if (0x01_0000..0x02_0000).contains(&a) {
                    let off = (a - 0x01_0000) as usize;
                    if (mask & 0x00FF) != 0 {
                        self.main_ram[off] = val as u8;
                    }
                    if (mask & 0xFF00) != 0 {
                        self.main_ram[off + 1] = (val >> 8) as u8;
                    }
                }
            }
            SsvVariant::Meosism | SsvVariant::Cairblad => {
                if (0x58_0000..0x59_0000).contains(&a) {
                    let off = (a - 0x58_0000) as usize;
                    if (mask & 0x00FF) != 0 {
                        self.nvram[off] = val as u8;
                    }
                    if (mask & 0xFF00) != 0 {
                        self.nvram[off + 1] = (val >> 8) as u8;
                    }
                }
            }
            SsvVariant::Sxyreact => match a {
                0x52_0000 => {
                    if (mask & 0x00FF) != 0 {
                        let cs = (val & 0x20) != 0;
                        let sck = (val & 0x40) != 0;
                        if cs && !self.dial_cs_prev {
                            self.dial_shift = self.dial_value;
                        } else if cs && sck && !self.dial_sck_prev {
                            self.dial_shift = self.dial_shift.wrapping_shl(1);
                        }
                        self.dial_cs_prev = cs;
                        self.dial_sck_prev = sck;
                    }
                }
                0x58_0000..=0x58_FFFE => {
                    let off = (a - 0x58_0000) as usize;
                    if (mask & 0x00FF) != 0 {
                        self.nvram[off] = val as u8;
                    }
                    if (mask & 0xFF00) != 0 {
                        self.nvram[off + 1] = (val >> 8) as u8;
                    }
                }
                _ => {}
            },
            SsvVariant::Srmp4 => {
                if a == 0xC0_000E {
                    self.input_sel = (self.input_sel & !mask) | (val & mask);
                }
            }
            SsvVariant::Srmp7 => match a {
                0x01_0000..=0x05_0FAE => {
                    let off = (a - 0x01_0000) as usize;
                    if (mask & 0x00FF) != 0 {
                        self.extra_ram[off] = val as u8;
                    }
                    if (mask & 0xFF00) != 0 {
                        self.extra_ram[off + 1] = (val >> 8) as u8;
                    }
                }
                0x58_0000 => {
                    if (mask & 0x00FF) != 0 {
                        self.srmp7_snd_bank = (val & 1) as u8;
                    }
                }
                0x68_0000 => {
                    self.input_sel = (self.input_sel & !mask) | (val & mask);
                }
                _ => {}
            },
            SsvVariant::Hypreact => {
                if a == 0xC0_0006 {
                    self.input_sel = (self.input_sel & !mask) | (val & mask);
                }
            }
            SsvVariant::Hypreac2 => {
                if a == 0x52_0000 {
                    self.input_sel = (self.input_sel & !mask) | (val & mask);
                }
            }
            SsvVariant::Janjans1 => {
                if a == 0x80_0000 {
                    self.input_sel = (self.input_sel & !mask) | (val & mask);
                }
            }
            SsvVariant::Jsk => match a {
                0x05_0000..=0x05_FFFE => {
                    let off = (a - 0x05_0000) as usize;
                    if (mask & 0x00FF) != 0 {
                        self.main_ram[off] = val as u8;
                    }
                    if (mask & 0xFF00) != 0 {
                        self.main_ram[off + 1] = (val >> 8) as u8;
                    }
                }
                0x40_0000..=0x47_FFFE => {
                    let off = (a - 0x40_0000) as usize;
                    if (mask & 0x00FF) != 0 {
                        self.extra_ram[off] = val as u8;
                    }
                    if (mask & 0xFF00) != 0 {
                        self.extra_ram[off + 1] = (val >> 8) as u8;
                    }
                }
                0x90_0000..=0x90_0006 => {
                    let idx = ((a - 0x90_0000) >> 1) as usize;
                    if idx == 0 {
                        self.latches[2] |= 2;
                    }
                    self.latches[idx] = u32::from(val);
                }
                _ => {}
            },
            SsvVariant::Eaglshot => match a {
                0x18_0000..=0x1B_FFFE => {
                    let bank = usize::from(self.scroll[0x76 / 2] & 0xF);
                    let off = bank * 0x4_0000 + (a - 0x18_0000) as usize;
                    if (mask & 0x00FF) != 0 {
                        self.eaglshot_gfxram[off] = val as u8;
                    }
                    if (mask & 0xFF00) != 0 {
                        self.eaglshot_gfxram[off + 1] = (val >> 8) as u8;
                    }
                }
                0x80_0000 => {
                    if (mask & 0x00FF) != 0 {
                        let b = (val & 0xFF) as usize;
                        self.eaglshot_gfxbank = b.min(6);
                    }
                }
                0x90_0000 => {
                    if (mask & 0x00FF) != 0 {
                        self.upd4701.write_ctrl(val as u8);
                    }
                }
                0xC0_0000..=0xC0_07FE => {
                    let off = (a - 0xC0_0000) as usize;
                    if (mask & 0x00FF) != 0 {
                        self.nvram[off] = val as u8;
                    }
                    if (mask & 0xFF00) != 0 {
                        self.nvram[off + 1] = (val >> 8) as u8;
                    }
                }
                _ => {}
            },
            SsvVariant::Gdfs => match a {
                0x40_0000..=0x41_FFFE => {
                    let idx = ((a - 0x40_0000) >> 1) as usize;
                    self.gdfs_tmapram[idx] = (self.gdfs_tmapram[idx] & !mask) | (val & mask);
                }
                0x42_0000..=0x43_FFFE => {
                    let off = (a - 0x42_0000) as usize;
                    if (mask & 0x00FF) != 0 {
                        self.gdfs_extra_ram[off] = val as u8;
                    }
                    if (mask & 0xFF00) != 0 {
                        self.gdfs_extra_ram[off + 1] = (val >> 8) as u8;
                    }
                }
                0x44_0000..=0x44_003E => {
                    let idx = ((a - 0x44_0000) >> 1) as usize;
                    self.gdfs_tmapscroll[idx] = (self.gdfs_tmapscroll[idx] & !mask) | (val & mask);
                }
                0x50_0000 => {
                    if (mask & 0xFF00) != 0 {
                        let di = (val & 0x4000) != 0;
                        let clk = (val & 0x2000) != 0;
                        let cs = (val & 0x1000) != 0;
                        self.eeprom.write_pins(cs, clk, di);
                        self.adc_channel = ((val >> 8) & 7) as u8;
                        let start = (val & 0x0800) != 0;
                        if self.adc_start_prev && !start {
                            // Conversion completes on falling edge of START: fire IRQ level 6.
                            self.requested_int |= 1 << 6;
                            self.irq_line = (self.requested_int & (self.irq_enable as u8)) != 0;
                        }
                        self.adc_start_prev = start;
                    }
                }
                0x60_0000..=0x60_0FFE => {
                    let off = (a - 0x60_0000) as usize;
                    if (mask & 0x00FF) != 0 {
                        self.extra_ram[off] = val as u8;
                    }
                    if (mask & 0xFF00) != 0 {
                        self.extra_ram[off + 1] = (val >> 8) as u8;
                    }
                }
                0x80_0000..=0x87_FFFE => {
                    if let Some(st) = &mut self.st0020 {
                        let idx = ((a - 0x80_0000) >> 1) as usize;
                        st.spriteram[idx] = (st.spriteram[idx] & !mask) | (val & mask);
                    }
                }
                0x8C_0000..=0x8C_00FE => {
                    if let Some(st) = &mut self.st0020 {
                        st.write_reg_u16(((a - 0x8C_0000) >> 1) as usize, val, mask);
                    }
                }
                0x90_0000..=0x9F_FFFE => {
                    if let Some(st) = &mut self.st0020 {
                        let off = st.gfxram_bank * 0x10_0000 + (a - 0x90_0000) as usize;
                        if (mask & 0x00FF) != 0 {
                            st.gfxram[off] = val as u8;
                        }
                        if (mask & 0xFF00) != 0 {
                            st.gfxram[off + 1] = (val >> 8) as u8;
                        }
                    }
                }
                _ => {}
            },
            SsvVariant::Ryorioh | SsvVariant::Keithlcy | SsvVariant::Pastelis => {}
        }
    }

    #[inline]
    fn sprite_source(&self) -> &[u8] {
        if self.variant == SsvVariant::Eaglshot {
            &self.eaglshot_gfxram
        } else {
            &self.decoded_sprites
        }
    }
}

impl V60Bus for SsvBoard {
    #[inline]
    fn read_u8(&mut self, addr: u32) -> u8 {
        let w = self.read_word_aligned(addr);
        if (addr & 1) == 0 { w as u8 } else { (w >> 8) as u8 }
    }

    #[inline]
    fn read_u16(&mut self, addr: u32) -> u16 {
        if (addr & 1) == 0 {
            self.read_word_aligned(addr)
        } else {
            let lo = self.read_u8(addr);
            let hi = self.read_u8(addr.wrapping_add(1));
            u16::from_le_bytes([lo, hi])
        }
    }

    #[inline]
    fn read_u32(&mut self, addr: u32) -> u32 {
        let lo = self.read_u16(addr);
        let hi = self.read_u16(addr.wrapping_add(2));
        u32::from(lo) | (u32::from(hi) << 16)
    }

    #[inline]
    fn write_u8(&mut self, addr: u32, val: u8) {
        if (addr & 1) == 0 {
            self.write_word_aligned(addr, u16::from(val), 0x00FF);
        } else {
            self.write_word_aligned(addr, u16::from(val) << 8, 0xFF00);
        }
    }

    #[inline]
    fn write_u16(&mut self, addr: u32, val: u16) {
        if (addr & 1) == 0 {
            self.write_word_aligned(addr, val, 0xFFFF);
        } else {
            self.write_u8(addr, val as u8);
            self.write_u8(addr.wrapping_add(1), (val >> 8) as u8);
        }
    }

    #[inline]
    fn write_u32(&mut self, addr: u32, val: u32) {
        self.write_u16(addr, val as u16);
        self.write_u16(addr.wrapping_add(2), (val >> 16) as u16);
    }

    fn io_read_u8(&mut self, _addr: u32) -> u8 {
        0xFF
    }

    fn io_write_u8(&mut self, _addr: u32, _val: u8) {}

    #[inline]
    fn irq_pending(&mut self) -> bool {
        self.irq_line
    }

    #[inline]
    fn acknowledge_irq(&mut self) -> u8 {
        let active = self.requested_int & (self.irq_enable as u8);
        let mask = if active != 0 { active } else { self.requested_int };
        for i in 0..8usize {
            if (mask & (1u8 << i)) != 0 {
                // V60 external maskable interrupt vectors map into SBT entries 0x40..=0xFF.
                return 0x40 + ((self.irq_vectors[i * 8] & 7) as u8);
            }
        }
        0x40
    }

    /// The program ROM, the main RAM, the blanking status word and the inputs: the board sets
    /// blanking and inputs only between this CPU's runs, as it splits each line into an active
    /// run and an hblank run (MAME `ssv.cpp` `ssv_map`).
    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        a >= self.rom_base
            || a < 0x01_0000
            || (0x1C_0000..0x1C_0002).contains(&a)
            || (0x21_0000..0x21_0020).contains(&a)
    }
}

/// Seta / Sammy / Visco SSV arcade board driver.
pub struct SsvDriver {
    rom_set: &'static RomSetDesc,
    cpu: V60,
    board: SsvBoard,
    width: usize,
    height: usize,
    fb: Framebuffer,
    fb_idx: Vec<u16>,
    mixer: AudioMixer,
    es_stereo_buf: Vec<i16>,
    cpu_cycle_frac: f64,
    es_sample_frac: f64,
    gun_x: [f32; 2],
    gun_y: [f32; 2],
    prev_ptr_x: i16,
    prev_ptr_y: i16,
    frame_count: u64,
    config: DriverConfig,
    /// Snapshot of ROM set shortname for reset defaults.
    default_dsw1: u8,
    default_dsw2: u8,
}

impl SsvDriver {
    /// Creates a new Seta SSV driver from an audited ROM set.
    ///
    /// # Errors
    /// Returns an error if the `"maincpu"` region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set
            .region("maincpu")
            .ok_or_else(|| "missing maincpu ROM region".to_string())?
            .to_vec();
        if main_rom.is_empty() {
            return Err("empty maincpu ROM region".to_string());
        }

        let name = rom_set.desc.shortname;
        let (variant, controls, rom_base, tilescram, interrupt_ultrax, raster_irq, dsw1, dsw2) =
            classify_game(name);

        let rom_mask = main_rom.len().next_power_of_two().saturating_sub(1);
        let mut main_rom_pow2 = main_rom;
        if main_rom_pow2.len() < rom_mask + 1 {
            main_rom_pow2.resize(rom_mask + 1, 0);
        }

        // Decode 8bpp 16x8 sprite ROMs upfront (linear 8bpp, 128 bytes per tile).
        let decoded_sprites = if variant == SsvVariant::Eaglshot {
            Vec::new()
        } else {
            let raw_spr = rom_set.region("sprites").unwrap_or(&[]);
            decode_ssv_sprites_16x8x8(raw_spr)
        };

        let eaglshot_gfxdata = if variant == SsvVariant::Eaglshot {
            rom_set.region("gfxdata").unwrap_or(&[]).to_vec()
        } else {
            Vec::new()
        };

        // Build 4 ES5506 sample banks with per-game ROM_COPY mirrors.
        let mut snd_banks = [
            rom_set.region("ensoniq.0").unwrap_or(&[]).to_vec(),
            rom_set.region("ensoniq.1").unwrap_or(&[]).to_vec(),
            rom_set.region("ensoniq.2").unwrap_or(&[]).to_vec(),
            rom_set.region("ensoniq.3").unwrap_or(&[]).to_vec(),
        ];
        match name {
            "eaglshot" | "eaglshotj" | "jsk" => {
                snd_banks[1] = snd_banks[0].clone();
                snd_banks[2] = snd_banks[0].clone();
                snd_banks[3] = snd_banks[0].clone();
            }
            "koikois2" | "twineag2" | "ultrax" | "ultraxg" | "gdfs" => {
                snd_banks[2] = snd_banks[0].clone();
                snd_banks[3] = snd_banks[1].clone();
            }
            "sxyreact" | "sxyreac2" => {
                // MAME loads first 2 MiB at 0x20_0000 and second 2 MiB at 0x00_0000,
                // then copies ensoniq.1[0..0x20_0000] to ensoniq.2[0x20_0000..0x40_0000].
                if snd_banks[1].len() >= 0x40_0000 {
                    let (first, second) = snd_banks[1].split_at_mut(0x20_0000);
                    first.swap_with_slice(second);
                    let mut bank2 = vec![0u8; 0x40_0000];
                    bank2[0x20_0000..0x40_0000].copy_from_slice(&snd_banks[1][..0x20_0000]);
                    snd_banks[2] = bank2;
                }
            }
            _ => {}
        }

        // Optional ST-010 (uPD96050) math DSP.
        let dsp = if matches!(variant, SsvVariant::Drifto94 | SsvVariant::Twineag2) {
            let mut d = Upd7725::upd96050();
            if let Some(st010) = rom_set.region("st010")
                && st010.len() >= 0x1_1000
            {
                // MAME ROM_REGION32_BE: 24-bit opcode sits in top 24 bits of each 32-bit BE word!
                let mut prg = Vec::with_capacity(16_384);
                let (chunks, _) = st010[..0x1_0000].as_chunks::<4>();
                for &c in chunks {
                    prg.push(u32::from_be_bytes(c) >> 8);
                }
                d.load_prg(&prg);
                d.load_drom_bytes_be(&st010[0x1_0000..0x1_1000]);
            }
            Some(d)
        } else {
            None
        };

        // Optional ST-0020 for `gdfs`.
        let st0020 = if variant == SsvVariant::Gdfs {
            Some(St0020::new(rom_set.region("st0020_spr").unwrap_or(&[]).to_vec()))
        } else {
            None
        };
        let gdfs_tiles = if variant == SsvVariant::Gdfs {
            rom_set.region("tiles").unwrap_or(&[]).to_vec()
        } else {
            Vec::new()
        };

        let extra_ram_len = match variant {
            SsvVariant::Twineag2 | SsvVariant::Ultrax => 0x3_0000,
            SsvVariant::Survarts => 0x4_0000,
            SsvVariant::Srmp7 => 0x4_0FB0,
            SsvVariant::Jsk => 0x8_0000,
            SsvVariant::Gdfs => 0x1000,
            _ => 0,
        };
        let nvram_len = match variant {
            SsvVariant::Drifto94 | SsvVariant::Eaglshot => 0x0800,
            SsvVariant::Meosism | SsvVariant::Cairblad | SsvVariant::Sxyreact => 0x1_0000,
            _ => 0,
        };

        let mut tile_code = [0u32; 16];
        for (i, slot) in tile_code.iter_mut().enumerate() {
            if tilescram {
                *slot = (i as u32) << 16;
            } else {
                let b0 = (i & 1) << 3;
                let b1 = (i & 2) << 1;
                let b2 = (i & 4) >> 1;
                let b3 = (i & 8) >> 3;
                *slot = ((b0 | b1 | b2 | b3) as u32) << 16;
            }
        }

        let mut ensoniq = Es550x::new_es5506();
        ensoniq.set_sample_endian(SampleEndian::Big);

        let width = rom_set.desc.screen.width as usize;
        let height = rom_set.desc.screen.height as usize;

        let board = SsvBoard {
            variant,
            controls,
            rom_base,
            rom_mask,
            main_rom: main_rom_pow2,
            main_ram: vec![0; 0x1_0000],
            extra_ram: vec![0; extra_ram_len],
            nvram: vec![0; nvram_len],
            spriteram: vec![0; 0x4_0000 / 2],
            pal_ram: vec![0; 0x2_0000],
            palette_rgba: vec![[0, 0, 0, 0xFF]; 0x8000],
            extra_vram: vec![0; 0x2_0000],
            scroll: [0; 0x40],
            irq_vectors: [0; 0x40],
            requested_int: 0,
            irq_enable: 0,
            irq_line: false,
            enable_video: true,
            interrupt_ultrax,
            raster_irq_enabled: raster_irq,
            tile_code,
            input_sel: 0,
            srmp7_snd_bank: 0,
            latches: [0; 8],
            prng: 0x1234_5678,
            in_vblank: false,
            in_hblank: false,
            dsw1,
            dsw2,
            p1: 0xFF,
            p2: 0xFF,
            system: 0xFF,
            add_buttons: 0xFF,
            mahjong_keys: [0x3F; 4],
            ensoniq,
            snd_banks,
            dsp,
            eaglshot_gfxram: if variant == SsvVariant::Eaglshot {
                vec![0; 16 * 0x4_0000]
            } else {
                Vec::new()
            },
            eaglshot_gfxdata,
            eaglshot_gfxbank: 0,
            upd4701: Upd4701::default(),
            st0020,
            gdfs_tmapram: if variant == SsvVariant::Gdfs {
                vec![0; 0x2_0000 / 2]
            } else {
                Vec::new()
            },
            gdfs_extra_ram: if variant == SsvVariant::Gdfs {
                vec![0; 0x2_0000]
            } else {
                Vec::new()
            },
            gdfs_tmapscroll: [0; 0x20],
            gdfs_tiles,
            eeprom: Eeprom93c46x16::new(),
            adc_channel: 0,
            adc_start_prev: false,
            adc_values: [0x80; 4],
            dial_value: 0,
            dial_shift: 0,
            dial_cs_prev: false,
            dial_sck_prev: false,
            ballswitch: 0,
            decoded_sprites,
        };

        let mut cpu = V60::with_model(V60Model::V60);
        cpu.reset();

        Ok(Self {
            rom_set: rom_set.desc,
            cpu,
            board,
            width,
            height,
            fb: Framebuffer::new(width as u32, height as u32),
            fb_idx: vec![0; width * height],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            es_stereo_buf: Vec::with_capacity(2048),
            cpu_cycle_frac: 0.0,
            es_sample_frac: 0.0,
            gun_x: [0.5, 0.5],
            gun_y: [0.5, 0.5],
            prev_ptr_x: 0,
            prev_ptr_y: 0,
            frame_count: 0,
            config: *config,
            default_dsw1: dsw1,
            default_dsw2: dsw2,
        })
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1_pad = input.pads[0];
        let p2_pad = input.pads[1];
        let p1_ax = input.axes[0];
        let p2_ax = input.axes[1];
        let p1_tr = input.triggers[0];
        let p2_tr = input.triggers[1];

        let mut sys = 0xFFu8;
        if p1_pad.has(ArcadePad::COIN) {
            sys &= !0x01;
        }
        if p2_pad.has(ArcadePad::COIN) {
            sys &= !0x02;
        }
        if input.service_active {
            sys &= !0x04;
            sys &= !0x10;
        }
        self.board.system = sys;
        self.board.dsw1 = self.default_dsw1;
        self.board.dsw2 = self.default_dsw2;

        match self.board.controls {
            ControlScheme::Joystick | ControlScheme::Fighter6 => {
                self.board.p1 = pack_ssv_joy(p1_pad, p1_ax, p1_tr, false);
                self.board.p2 = pack_ssv_joy(p2_pad, p2_ax, p2_tr, false);
                if self.board.controls == ControlScheme::Fighter6 {
                    let mut add = 0xFFu8;
                    if p1_pad.has(ArcadePad::BTN4) {
                        add &= !0x01;
                    }
                    if p1_pad.has(ArcadePad::BTN5) {
                        add &= !0x02;
                    }
                    if p1_pad.has(ArcadePad::BTN6) {
                        add &= !0x04;
                    }
                    if p2_pad.has(ArcadePad::BTN4) {
                        add &= !0x10;
                    }
                    if p2_pad.has(ArcadePad::BTN5) {
                        add &= !0x20;
                    }
                    if p2_pad.has(ArcadePad::BTN6) {
                        add &= !0x40;
                    }
                    self.board.add_buttons = add;
                }
            }
            ControlScheme::Driving => {
                self.board.p1 = pack_ssv_drive(p1_pad, Drive::read(input, 0));
                self.board.p2 = pack_ssv_drive(p2_pad, Drive::read(input, 1));
            }
            ControlScheme::Trackball => {
                self.board.p1 = pack_ssv_joy(p1_pad, p1_ax, p1_tr, false);
                self.board.p2 = pack_ssv_joy(p2_pad, p2_ax, p2_tr, false);
                // Feed uPD4701 from right stick or pointer movement.
                let mut dx = p1_ax[2] / 4096;
                let mut dy = -p1_ax[3] / 4096;
                if input.pointer.on_screen {
                    let px = (input.pointer.x * 256.0) as i16;
                    let py = (input.pointer.y * 256.0) as i16;
                    dx = dx.wrapping_add(px.wrapping_sub(self.prev_ptr_x));
                    dy = dy.wrapping_add(py.wrapping_sub(self.prev_ptr_y));
                    self.prev_ptr_x = px;
                    self.prev_ptr_y = py;
                }
                self.board.upd4701.x_counter = self.board.upd4701.x_counter.wrapping_add(dx);
                self.board.upd4701.y_counter = self.board.upd4701.y_counter.wrapping_add(dy);
            }
            ControlScheme::LightGun => {
                // Both guns from the shared aim; X is `PORT_INVERT` in MAME `ssv.cpp`.
                let guns = [input.guns[0], input.guns[1]];
                for (p, g) in guns.iter().enumerate() {
                    self.gun_x[p] = g.norm_x();
                    self.gun_y[p] = g.norm_y();
                    self.board.adc_values[p * 2] = g.scale_x(255, 0) as u8;
                    self.board.adc_values[p * 2 + 1] = g.scale_y(0, 255) as u8;
                }
                let gun_bits = |mut v: u8, g: crate::gun::GunInput| {
                    if g.fire {
                        v &= !0x08;
                    }
                    if g.second {
                        v &= !0x04;
                    }
                    v
                };
                self.board.p1 = gun_bits(pack_ssv_joy(p1_pad, [0; 4], p1_tr, false), guns[0]);
                self.board.p2 = gun_bits(pack_ssv_joy(p2_pad, [0; 4], p2_tr, false), guns[1]);
            }
            ControlScheme::Quiz => {
                let pack_quiz = |pad: ArcadePad| -> u8 {
                    let mut v = 0xFFu8;
                    if pad.has(ArcadePad::START) {
                        v &= !0x01;
                    }
                    if pad.has(ArcadePad::BTN1) || pad.has(ArcadePad::UP) {
                        v &= !0x80;
                    }
                    if pad.has(ArcadePad::BTN2) || pad.has(ArcadePad::DOWN) {
                        v &= !0x40;
                    }
                    if pad.has(ArcadePad::BTN3) || pad.has(ArcadePad::LEFT) {
                        v &= !0x20;
                    }
                    if pad.has(ArcadePad::BTN4) || pad.has(ArcadePad::RIGHT) {
                        v &= !0x10;
                    }
                    v
                };
                self.board.p1 = pack_quiz(p1_pad);
                self.board.p2 = pack_quiz(p2_pad);
            }
            ControlScheme::Mahjong => {
                self.board.p1 = pack_ssv_joy(p1_pad, p1_ax, p1_tr, false);
                self.board.p2 = pack_ssv_joy(p2_pad, p2_ax, p2_tr, false);
                let mut k = [0x3Fu8; 4];
                if p1_pad.has(ArcadePad::START) {
                    k[0] &= !0x20;
                }
                if p1_pad.has(ArcadePad::BTN1) {
                    k[0] &= !0x01;
                }
                if p1_pad.has(ArcadePad::BTN2) {
                    k[1] &= !0x01;
                }
                if p1_pad.has(ArcadePad::BTN3) {
                    k[2] &= !0x01;
                }
                if p1_pad.has(ArcadePad::BTN4) {
                    k[3] &= !0x01;
                }
                self.board.mahjong_keys = k;
            }
            ControlScheme::Pachinko => {
                self.board.p1 = pack_ssv_joy(p1_pad, p1_ax, p1_tr, false);
                self.board.p2 = pack_ssv_joy(p2_pad, p2_ax, p2_tr, false);
                let stick = ((f32::from(p1_ax[0]) / 32768.0 + 1.0) * 0.5).clamp(0.0, 1.0);
                self.board.dial_value = (stick * 207.0) as u8;
            }
            ControlScheme::Medal => {
                let mut p1 = 0xFFu8;
                if p1_pad.has(ArcadePad::START) {
                    p1 &= !0x40;
                }
                if p1_pad.has(ArcadePad::BTN1) {
                    p1 &= !0x08;
                }
                if p1_pad.has(ArcadePad::BTN2) {
                    p1 &= !0x04;
                }
                if p1_pad.has(ArcadePad::BTN3) {
                    p1 &= !0x02;
                }
                if p1_pad.has(ArcadePad::BTN4) {
                    p1 &= !0x01;
                }
                if p1_pad.has(ArcadePad::LEFT) {
                    p1 &= !0x20;
                }
                if p1_pad.has(ArcadePad::RIGHT) {
                    p1 &= !0x10;
                }
                self.board.p1 = p1;
                self.board.p2 = 0xFF;
            }
        }
    }

    fn render_frame(&mut self) {
        let w = self.width;
        let h = self.height;
        self.fb_idx.fill(0);

        let shadow_shift: u32 =
            if (self.board.scroll[0x76 / 2] & 0x0080) != 0 { 15 - 4 } else { 15 - 2 };
        let shadow_mask: u16 = (1u16 << shadow_shift) - 1;

        let max_x = (w as i32) - 1;
        let max_y = (h as i32) - 1;
        let scroll = &self.board.scroll;

        // Visible clip window computed from CRTC registers (used by twineag2/ultrax).
        let raw_min_x =
            (max_x / 2 + i32::from(scroll[0x62 / 2])) * 2 - i32::from(scroll[0x64 / 2]) * 2 + 2;
        let raw_max_x =
            (max_x / 2 + i32::from(scroll[0x62 / 2])) * 2 - i32::from(scroll[0x62 / 2]) * 2 + 1;
        let raw_min_y = (max_y + i32::from(scroll[0x6A / 2])) - i32::from(scroll[0x6C / 2]) + 1;
        let raw_max_y = (max_y + i32::from(scroll[0x6A / 2])) - i32::from(scroll[0x6A / 2]);

        let clip = if scroll[0x64 / 2] > scroll[0x62 / 2] && scroll[0x6C / 2] > scroll[0x6A / 2] {
            (
                raw_min_x.clamp(0, max_x),
                raw_max_x.clamp(0, max_x),
                raw_min_y.clamp(0, max_y),
                raw_max_y.clamp(0, max_y),
            )
        } else {
            (0, max_x, 0, max_y)
        };

        if self.board.enable_video && clip.0 <= clip.1 && clip.2 <= clip.3 {
            // Draw background layer (scroll 0) in 64-pixel tall strips.
            let mut sy = 0i32;
            while sy <= max_y {
                draw_row_64pixhigh(
                    &self.board,
                    &mut self.fb_idx,
                    w,
                    clip,
                    sy,
                    0,
                    shadow_mask,
                    shadow_shift,
                );
                sy += 0x40;
            }
            // Draw sprites list.
            draw_sprites(&self.board, &mut self.fb_idx, w, clip, shadow_mask, shadow_shift);
        }

        // GDFS auxiliary ST-0020 zooming sprites + extra 16x16 tilemap.
        if self.board.variant == SsvVariant::Gdfs {
            if let Some(st) = &self.board.st0020 {
                st.draw_sprites(&mut self.fb_idx, w, h);
            }
            draw_gdfs_tilemap(&self.board, &mut self.fb_idx, w, h);
        }

        // Resolve 15-bit palette index buffer -> RGBA8888 framebuffer.
        let pal = &self.board.palette_rgba;
        let (dst_chunks, _) = self.fb.rgba_mut().as_chunks_mut::<4>();
        for (dst, &idx) in dst_chunks.iter_mut().zip(self.fb_idx.iter()) {
            *dst = pal[usize::from(idx & 0x7FFF)];
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn drawgfx_line(
    src_gfx: &[u8],
    total_tiles: usize,
    fb_idx: &mut [u16],
    fb_width: usize,
    clip: (i32, i32, i32, i32),
    gfx_mode: usize,
    code: u32,
    color: u32,
    flipx: bool,
    flipy: bool,
    base_sx: i32,
    shadow: bool,
    shadow_mask: u16,
    shadow_shift: u32,
    realline: i32,
    line: i32,
) {
    if total_tiles == 0 || realline < clip.2 || realline > clip.3 {
        return;
    }
    if base_sx + 16 <= clip.0 || base_sx > clip.1 {
        return;
    }
    let tile_idx = (code as usize) % total_tiles;
    let ty = if flipy { (7 - line) as usize } else { line as usize };
    let row_off = tile_idx * 128 + ty * 16;
    if row_off + 16 > src_gfx.len() {
        return;
    }
    let src_row = &src_gfx[row_off..row_off + 16];
    let (bpp_mask, bpp_shift) = BPP_MASK_TABLE[gfx_mode & 7];
    let realcolor = ((color & 0x1FF) * 64) as u16;
    let dst_row = &mut fb_idx[(realline as usize) * fb_width..][..fb_width];

    let x_start = (clip.0 - base_sx).max(0);
    let x_end = (clip.1 - base_sx + 1).min(16);
    for dx in x_start..x_end {
        let col = if flipx { (15 - dx) as usize } else { dx as usize };
        let pen = (src_row[col] & bpp_mask) >> bpp_shift;
        if pen != 0 {
            let sx = (base_sx + dx) as usize;
            if shadow {
                dst_row[sx] =
                    ((dst_row[sx] & shadow_mask) | (u16::from(pen) << shadow_shift)) & 0x7FFF;
            } else {
                dst_row[sx] = realcolor.wrapping_add(u16::from(pen)) & 0x7FFF;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_row_64pixhigh(
    board: &SsvBoard,
    fb_idx: &mut [u16],
    fb_width: usize,
    clip: (i32, i32, i32, i32),
    in_sy_raw: i32,
    scrollreg: usize,
    shadow_mask: u16,
    shadow_shift: u32,
) {
    let scrollreg = scrollreg & 7;
    let in_sy = (in_sy_raw & 0x1FF) - (in_sy_raw & 0x200);

    let out_min_x = clip.0.max(0);
    let out_max_x = clip.1.min(0x20 * 0x10);
    let out_min_y = clip.2.max(in_sy);
    let out_max_y = clip.3.min(in_sy + 0x40);
    if out_min_x > out_max_x || out_min_y > out_max_y {
        return;
    }

    let mode = usize::from(board.scroll[scrollreg * 4 + 3]);
    if (mode & 0xE000) == 0 {
        return;
    }
    let size = 1usize << (8 + ((mode & 0xE000) >> 13));
    let base_scrollx = i32::from(board.scroll[scrollreg * 4]);
    let page = ((base_scrollx & 0x7FFF) as usize) / size;
    let unknown = usize::from(board.scroll[scrollreg * 4 + 2]);
    let kludge_x = match unknown & 0x05FF {
        0x0440 => -0x10,
        0x0401 => -0x20,
        _ => 0,
    };

    let s70 = i32::from(board.scroll[0x70 / 2]);
    let y_tweak = (s70 & 0x1FF) - (s70 & 0x200) + i32::from(board.scroll[0x6A / 2]) + 2;
    let base_scrolly = i32::from(board.scroll[scrollreg * 4 + 1]) + in_sy + y_tweak;

    let s74 = board.scroll[0x74 / 2];
    let global_flipx = (s74 & 0x1000) != 0 && (s74 & 0x2000) == 0;
    let global_flipy = (s74 & 0x4000) != 0 && (s74 & 0x2000) == 0;
    let rowscroll_en = (mode & 0x1000) != 0;
    let rowscroll_base = ((mode & 0x00FF) * 0x400) / 2;
    let shadow = (mode & 0x0800) != 0;
    let gfx_mode = (mode & 0x0700) >> 8;

    let src_gfx = board.sprite_source();
    let total_tiles = src_gfx.len() / 128;
    if total_tiles == 0 {
        return;
    }
    let spr_mask = board.spriteram.len() - 1;
    let page_base = page * (size * 4);
    let x_mask = (size - 1) & !0xF;

    for line in out_min_y..=out_max_y {
        let realy = base_scrolly + (line - in_sy);
        let mut tilemap_scrollx = base_scrollx + kludge_x;
        if rowscroll_en {
            let idx = (rowscroll_base + ((realy as usize) & 0x1FF)) & spr_mask;
            tilemap_scrollx += i32::from(board.spriteram[idx]);
        }
        let line_clip = (out_min_x, out_max_x, line, line);
        let tile_y_off = ((realy as usize) & 0x1F0) >> 3;
        let line_in_16 = realy & 0xF;
        let tileline = line_in_16 & 7;

        let sx1 = -(tilemap_scrollx & 0xF);
        let mut x = tilemap_scrollx;
        let mut sx = sx1;
        while sx <= out_max_x {
            let s3_idx = (page_base + (((x as usize) & x_mask) << 2) + tile_y_off) & spr_mask;
            let raw_code = u32::from(board.spriteram[s3_idx]);
            let attr = board.spriteram[(s3_idx + 1) & spr_mask];
            let code = raw_code.wrapping_add(board.tile_code[usize::from((attr & 0x3C00) >> 10)]);
            let flipy = ((attr & 0x4000) != 0) ^ global_flipy;
            let flipx = ((attr & 0x8000) != 0) ^ global_flipx;
            let realcode = if flipy {
                if (line_in_16 & 8) != 0 { code } else { code.wrapping_add(1) }
            } else if (line_in_16 & 8) != 0 {
                code.wrapping_add(1)
            } else {
                code
            };
            drawgfx_line(
                src_gfx,
                total_tiles,
                fb_idx,
                fb_width,
                line_clip,
                gfx_mode,
                realcode,
                u32::from(attr),
                flipx,
                flipy,
                sx,
                shadow,
                shadow_mask,
                shadow_shift,
                line,
                tileline,
            );
            x += 0x10;
            sx += 0x10;
        }
    }
}

fn draw_sprites(
    board: &SsvBoard,
    fb_idx: &mut [u16],
    fb_width: usize,
    clip: (i32, i32, i32, i32),
    shadow_mask: u16,
    shadow_shift: u32,
) {
    let src_gfx = board.sprite_source();
    let total_tiles = src_gfx.len() / 128;
    if total_tiles == 0 {
        return;
    }

    let scroll = &board.scroll;
    let s70 = i32::from(scroll[0x70 / 2]);
    let s74 = scroll[0x74 / 2];
    let s76 = scroll[0x76 / 2];
    let s7a = scroll[0x7A / 2];
    let use_local = (s76 & 0x4000) != 0;
    let global_flipx = (s74 & 0x1000) != 0 && (s74 & 0x2000) == 0;
    let global_flipy = (s74 & 0x4000) != 0 && (s74 & 0x2000) == 0;
    let sprites_offsx = i32::from(s74 & 0x7F) - i32::from(s74 & 0x80);
    let sprites_offsy = -((s70 & 0x1FF) - (s70 & 0x200) + i32::from(scroll[0x6A / 2]) + 1);

    let spr = &board.spriteram;
    let spr_len = spr.len();
    let global_end = (0x2000 / 2).min(spr_len);

    let mut g = 0usize;
    while g + 4 <= global_end {
        let sprite = spr[g + 1];
        if (sprite & 0x8000) != 0 {
            break;
        }
        let mode = usize::from(spr[g]);
        let g_x = i32::from(spr[g + 2]);
        let g_y = i32::from(spr[g + 3]);
        g += 4;

        let local_num = mode & 0x001F;
        let mut l = usize::from(sprite & 0x7FFF) * 4;
        if l + 4 > spr_len {
            continue;
        }
        let tilemaps_offsy = i32::from(spr[l + 3] & 0x1FF) - i32::from(spr[l + 3] & 0x200);

        for _ in 0..=local_num {
            if l + 4 > spr_len {
                break;
            }
            let l0 = spr[l];
            let l1 = spr[l + 1];
            let sx_w = spr[l + 2];
            let sy_w = spr[l + 3];
            l += 4;

            let xnum_bits = if use_local { usize::from(sx_w & 0x0C00) } else { mode & 0x0C00 };
            let ynum_bits =
                if use_local { usize::from(sy_w & 0x0C00) } else { (mode & 0x0300) << 2 };
            let depth = if use_local { usize::from(sx_w & 0xF000) } else { mode & 0xF000 };

            if l0 <= 7 && l1 == 0 && xnum_bits == 0 && ynum_bits == 0x0C00 {
                let mut sy = i32::from(sy_w);
                if (s76 & 0x1000) != 0 {
                    sy -= 0x20;
                } else if (s7a & 0x0800) != 0 {
                    if (s7a & 0x1000) != 0 {
                        sy -= tilemaps_offsy;
                    } else {
                        sy += tilemaps_offsy;
                    }
                }
                if local_num != 0 && l0 != 0 {
                    draw_row_64pixhigh(
                        board,
                        fb_idx,
                        fb_width,
                        clip,
                        sy,
                        usize::from(l0),
                        shadow_mask,
                        shadow_shift,
                    );
                }
            } else {
                let mut code =
                    u32::from(l0).wrapping_add(board.tile_code[usize::from((l1 & 0x3C00) >> 10)]);
                let flipy = ((l1 & 0x4000) != 0) ^ global_flipy;
                let flipx = ((l1 & 0x8000) != 0) ^ global_flipx;
                let gfx_mode = (depth & 0x7000) >> 12;
                let shadow = (depth & 0x8000) != 0;

                let scrollreg = (mode & 0x00E0) >> 4;
                let mut sx = i32::from(sx_w) + g_x + i32::from(scroll[scrollreg + (0x40 / 2)]);
                let mut sy = i32::from(sy_w) + g_y + i32::from(scroll[scrollreg + (0x42 / 2)]);
                sx = (sx & 0x1FF) - (sx & 0x200);
                sy = (sy & 0x1FF) - (sy & 0x200);

                if (s74 & 0x4000) != 0 {
                    sy = -sy;
                    if (s74 & 0x8000) == 0 {
                        sy -= 0x10;
                    }
                }
                if (s74 & 0x1000) != 0 {
                    sx = -sx + 0x100;
                }

                let xnum = 1i32 << (xnum_bits >> 10);
                let ynum = 1i32 << (ynum_bits >> 10);

                if s7a == 0x7140 {
                    sx += sprites_offsx;
                    sy = sprites_offsy - sy;
                } else if (s7a & 0x0800) != 0 {
                    sx = sprites_offsx + sx - (xnum * 8);
                    sy = sprites_offsy - sy - (ynum * 8) / 2;
                } else {
                    sx += sprites_offsx;
                    sy = sprites_offsy - sy - (ynum * 8);
                }

                if xnum == 2 && ynum == 4 {
                    code &= !7;
                }

                // Offscreen culling for entire multi-tile sprite.
                if sx + xnum * 16 <= clip.0 || sx > clip.1 || sy + ynum * 8 <= clip.2 || sy > clip.3
                {
                    continue;
                }

                for xi in 0..xnum {
                    let gx = if flipx { xnum - 1 - xi } else { xi };
                    let tile_sx = sx + gx * 16;
                    for yi in 0..ynum {
                        let c = code;
                        code = code.wrapping_add(1);
                        let gy = if flipy { ynum - 1 - yi } else { yi };
                        let tile_sy = sy + gy * 8;
                        if tile_sx + 16 <= clip.0
                            || tile_sx > clip.1
                            || tile_sy + 8 <= clip.2
                            || tile_sy > clip.3
                        {
                            continue;
                        }
                        let y_lo = (clip.2 - tile_sy).max(0);
                        let y_hi = (clip.3 - tile_sy + 1).min(8);
                        for line in y_lo..y_hi {
                            drawgfx_line(
                                src_gfx,
                                total_tiles,
                                fb_idx,
                                fb_width,
                                clip,
                                gfx_mode,
                                c,
                                u32::from(l1),
                                flipx,
                                flipy,
                                tile_sx,
                                shadow,
                                shadow_mask,
                                shadow_shift,
                                tile_sy + line,
                                line,
                            );
                        }
                    }
                }
            }
        }
    }
}

fn draw_gdfs_tilemap(board: &SsvBoard, fb_idx: &mut [u16], width: usize, height: usize) {
    let total_tiles = board.gdfs_tiles.len() / 256;
    if total_tiles == 0 || board.gdfs_tmapram.len() < 0x1_0000 {
        return;
    }
    let scroll_x = usize::from(board.gdfs_tmapscroll[0x0C / 2]);
    let scroll_y = usize::from(board.gdfs_tmapscroll[0x10 / 2]);
    for sy in 0..height {
        let map_y = (sy + scroll_y) & 0xFFF;
        let ty = map_y >> 4;
        let py = map_y & 15;
        let dst_row = &mut fb_idx[sy * width..][..width];
        let mut sx = 0usize;
        while sx < width {
            let map_x = (sx + scroll_x) & 0xFFF;
            let tx = map_x >> 4;
            let px0 = map_x & 15;
            let span = (16 - px0).min(width - sx);
            let entry = board.gdfs_tmapram[ty * 256 + tx];
            let code = usize::from(entry & 0x3FFF) % total_tiles;
            let flipx = (entry & 0x4000) != 0;
            let flipy = (entry & 0x8000) != 0;
            let src_y = if flipy { 15 - py } else { py };
            let tile_row = &board.gdfs_tiles[code * 256 + src_y * 16..][..16];
            for i in 0..span {
                let src_x = if flipx { 15 - (px0 + i) } else { px0 + i };
                let pen = tile_row[src_x];
                if pen != 0 {
                    dst_row[sx + i] = u16::from(pen);
                }
            }
            sx += span;
        }
    }
}

impl ArcadeDriver for SsvDriver {
    fn control_hints(&self) -> Vec<ControlHint> {
        if self.board.controls == ControlScheme::Driving {
            crate::drive::hints(Shifter::None, true, &["button 3"])
        } else {
            Vec::new()
        }
    }

    fn light_guns(&self) -> usize {
        if self.board.controls == ControlScheme::LightGun { 2 } else { 0 }
    }

    /// Gundam Final Shooting draws a reticle for each gun from its own calibration.
    fn game_draws_sights(&self) -> bool {
        self.board.controls == ControlScheme::LightGun
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        if self.board.dsp.is_some() {
            "NEC V60 (16 MHz) + uPD96050 ST-010 (10 MHz) + ES5506 (16 MHz) + Seta SSV".to_owned()
        } else if self.board.st0020.is_some() {
            "NEC V60 (16 MHz) + ES5506 (16 MHz) + Seta SSV + ST-0020".to_owned()
        } else {
            "NEC V60 (16 MHz) + ES5506 (16 MHz) + Seta SSV".to_owned()
        }
    }

    fn reset(&mut self) {
        self.board.main_ram.fill(0);
        self.board.extra_ram.fill(0);
        self.board.spriteram.fill(0);
        self.board.pal_ram.fill(0);
        self.board.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.board.extra_vram.fill(0);
        self.board.scroll.fill(0);
        self.board.irq_vectors.fill(0);
        self.board.requested_int = 0;
        self.board.irq_enable = 0;
        self.board.irq_line = false;
        self.board.enable_video = true;
        self.board.input_sel = 0;
        self.board.srmp7_snd_bank = 0;
        self.board.latches.fill(0);
        self.board.in_vblank = false;
        self.board.in_hblank = false;
        self.board.ensoniq.reset();
        if let Some(dsp) = &mut self.board.dsp {
            dsp.reset();
        }
        if let Some(st) = &mut self.board.st0020 {
            st.reset();
        }
        self.board.eaglshot_gfxram.fill(0);
        self.board.eaglshot_gfxbank = 0;
        self.board.upd4701 = Upd4701::default();
        self.board.gdfs_tmapram.fill(0);
        self.board.gdfs_extra_ram.fill(0);
        self.board.gdfs_tmapscroll.fill(0);
        self.board.adc_channel = 0;
        self.board.adc_start_prev = false;
        self.cpu.reset();
        self.mixer.reset();
        self.cpu_cycle_frac = 0.0;
        self.es_sample_frac = 0.0;
        self.frame_count = 0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let cycles_per_frame = V60_CLOCK_HZ / SSV_REFRESH_HZ;
        let cycles_per_line = cycles_per_frame / f64::from(TOTAL_LINES);
        let dsp_per_line = DSP_INST_PER_FRAME / TOTAL_LINES;
        let es_per_line = ES5506_NATIVE_RATE / (SSV_REFRESH_HZ * f64::from(TOTAL_LINES));

        self.es_stereo_buf.clear();

        for line in 0..TOTAL_LINES {
            self.board.in_vblank = line >= VBLANK_LINE;
            if line == 0 && self.board.interrupt_ultrax {
                self.board.requested_int |= 1 << 1;
                self.board.irq_line =
                    (self.board.requested_int & (self.board.irq_enable as u8)) != 0;
            } else if line == 120 && self.board.raster_irq_enabled {
                self.board.requested_int |= 1 << 2;
                self.board.irq_line =
                    (self.board.requested_int & (self.board.irq_enable as u8)) != 0;
            } else if line == VBLANK_LINE {
                self.board.requested_int |= 1 << 3;
                self.board.irq_line =
                    (self.board.requested_int & (self.board.irq_enable as u8)) != 0;
            }

            self.cpu_cycle_frac += cycles_per_line;
            let line_cycles = self.cpu_cycle_frac as u32;
            self.cpu_cycle_frac -= f64::from(line_cycles);

            // Split scanline into active display (~75%) and HBlank (~25%) for polled raster loops.
            let active_cycles = (line_cycles * 3) / 4;
            let hblank_cycles = line_cycles.saturating_sub(active_cycles);
            self.board.in_hblank = false;
            if active_cycles > 0 {
                let _ = self.cpu.run(&mut self.board, active_cycles);
            }
            self.board.in_hblank = true;
            if hblank_cycles > 0 {
                let _ = self.cpu.run(&mut self.board, hblank_cycles);
            }

            if let Some(dsp) = &mut self.board.dsp {
                dsp.run(dsp_per_line);
            }

            self.es_sample_frac += es_per_line;
            let n_samples = self.es_sample_frac as usize;
            self.es_sample_frac -= n_samples as f64;
            if n_samples > 0 {
                let bank2: &[u8] = if self.board.variant == SsvVariant::Srmp7
                    && self.board.snd_banks[2].len() >= 0x80_0000
                {
                    let off = usize::from(self.board.srmp7_snd_bank & 1) * 0x40_0000;
                    &self.board.snd_banks[2][off..off + 0x40_0000]
                } else {
                    &self.board.snd_banks[2]
                };
                let bank3: &[u8] = if self.board.variant == SsvVariant::Srmp7
                    && self.board.snd_banks[3].len() >= 0x80_0000
                {
                    let off = usize::from(self.board.srmp7_snd_bank & 1) * 0x40_0000;
                    &self.board.snd_banks[3][off..off + 0x40_0000]
                } else {
                    &self.board.snd_banks[3]
                };
                let regions: [&[u8]; 4] =
                    [&self.board.snd_banks[0], &self.board.snd_banks[1], bank2, bank3];
                let limit = self.board.ensoniq.active_voice_count();
                let mut cmpd_mask = 0u32;
                for (i, v) in self.board.ensoniq.voices[..limit].iter().enumerate() {
                    if (v.control & forge_es5505::cr::ES5506_CMPD) != 0 {
                        cmpd_mask |= 1 << i;
                    }
                }
                for _ in 0..n_samples {
                    let (l, r) = self.board.ensoniq.step_sample_with(|vidx, bank, idx| {
                        es5506_sample(
                            regions[usize::from(bank & 3)],
                            idx,
                            (cmpd_mask >> vidx) & 1 != 0,
                        )
                    });
                    if render_audio {
                        self.es_stereo_buf.push(l);
                        self.es_stereo_buf.push(r);
                    }
                }
            }
        }

        self.mixer.begin_frame(SAMPLES_PER_FRAME);
        if render_audio && !self.es_stereo_buf.is_empty() {
            self.mixer.mix_resampled_stereo(&self.es_stereo_buf, 1024);
        }
        self.mixer.finish_frame(false);

        if render_video {
            self.render_frame();
        }
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.width as u32, height: self.height as u32, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    /// The battery RAM, or on `gdfs` the 93C46 EEPROM (calibration, settings and scores).
    fn nvram(&self) -> Option<&[u8]> {
        if !self.board.nvram.is_empty() {
            Some(&self.board.nvram)
        } else if self.board.controls == ControlScheme::LightGun {
            Some(&self.board.eeprom.bytes)
        } else {
            None
        }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if !self.board.nvram.is_empty() {
            let n = data.len().min(self.board.nvram.len());
            self.board.nvram[..n].copy_from_slice(&data[..n]);
        } else if self.board.controls == ControlScheme::LightGun {
            self.board.eeprom.load_saved(data);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        Stateful::state(self, io);
    }
}

impl Stateful for SsvDriver {
    fn state(&mut self, io: &mut StateIo) {
        io.section(STATE_TAG, STATE_VERSION, |io, _v| {
            self.cpu.state(io);
            self.board.ensoniq.state(io);
            self.board.main_ram.state(io);
            self.board.extra_ram.state(io);
            self.board.nvram.state(io);
            self.board.spriteram.state(io);
            self.board.pal_ram.state(io);
            self.board.extra_vram.state(io);
            self.board.scroll.state(io);
            self.board.irq_vectors.state(io);
            self.board.requested_int.state(io);
            self.board.irq_enable.state(io);
            self.board.irq_line.state(io);
            self.board.irq_line.state(io);
            self.board.enable_video.state(io);
            self.board.input_sel.state(io);
            self.board.srmp7_snd_bank.state(io);
            self.board.latches.state(io);
            self.board.prng.state(io);
            self.board.in_vblank.state(io);
            self.board.in_hblank.state(io);

            if let Some(dsp) = &mut self.board.dsp {
                dsp.state(io);
            }

            self.board.eaglshot_gfxram.state(io);
            let mut gfxbank = self.board.eaglshot_gfxbank as u32;
            gfxbank.state(io);
            if io.loading() {
                self.board.eaglshot_gfxbank = (gfxbank as usize).min(6);
            }
            self.board.upd4701.cs.state(io);
            self.board.upd4701.xy.state(io);
            self.board.upd4701.ul.state(io);
            self.board.upd4701.x_counter.state(io);
            self.board.upd4701.y_counter.state(io);
            self.board.upd4701.latch_x.state(io);
            self.board.upd4701.latch_y.state(io);

            if let Some(st) = &mut self.board.st0020 {
                st.spriteram.state(io);
                st.regs.state(io);
                st.gfxram.state(io);
                let mut st_bank = st.gfxram_bank as u32;
                st_bank.state(io);
                if io.loading() {
                    st.gfxram_bank = (st_bank as usize) & 3;
                }
            }
            self.board.gdfs_tmapram.state(io);
            self.board.gdfs_extra_ram.state(io);
            self.board.gdfs_tmapscroll.state(io);
            self.board.eeprom.state(io);
            self.board.adc_channel.state(io);
            self.board.adc_start_prev.state(io);
            self.board.dial_value.state(io);
            self.board.dial_shift.state(io);
            self.board.dial_cs_prev.state(io);
            self.board.dial_sck_prev.state(io);
            self.cpu_cycle_frac.state(io);
            self.es_sample_frac.state(io);
            self.gun_x.state(io);
            self.gun_y.state(io);
            self.prev_ptr_x.state(io);
            self.prev_ptr_y.state(io);
            self.frame_count.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            for i in 0..self.board.palette_rgba.len() {
                self.board.update_palette_entry(i);
            }
        }
    }
}

/// Decodes SSV `layout_16x8x8` (4 planar quarters of 2bpp) into linear 8bpp 16x8 tiles (128 bytes/tile).
fn decode_ssv_sprites_16x8x8(raw: &[u8]) -> Vec<u8> {
    let quarter = raw.len() / 4;
    let num_tiles = quarter / 32;
    if num_tiles == 0 {
        return Vec::new();
    }
    let mut out = vec![0u8; num_tiles * 128];
    let q0 = &raw[0..quarter];
    let q1 = &raw[quarter..quarter * 2];
    let q2 = &raw[quarter * 2..quarter * 3];
    let q3 = &raw[quarter * 3..quarter * 4];

    for t in 0..num_tiles {
        let src_tile = t * 32;
        let dst_tile = t * 128;
        for y in 0..8usize {
            let s = src_tile + y * 4;
            let d = dst_tile + y * 16;
            // Left 8 pixels (bytes +0 and +1) and right 8 pixels (bytes +2 and +3).
            for half in 0..2usize {
                let s0 = s + half * 2;
                let s1 = s0 + 1;
                let p0 = q0[s0];
                let p1 = q0[s1];
                let p2 = q1[s0];
                let p3 = q1[s1];
                let p4 = q2[s0];
                let p5 = q2[s1];
                let p6 = q3[s0];
                let p7 = q3[s1];
                let d_base = d + half * 8;
                for x in 0..8usize {
                    let sh = 7 - x;
                    let pen = ((p0 >> sh) & 1)
                        | (((p1 >> sh) & 1) << 1)
                        | (((p2 >> sh) & 1) << 2)
                        | (((p3 >> sh) & 1) << 3)
                        | (((p4 >> sh) & 1) << 4)
                        | (((p5 >> sh) & 1) << 5)
                        | (((p6 >> sh) & 1) << 6)
                        | (((p7 >> sh) & 1) << 7);
                    out[d_base + x] = pen;
                }
            }
        }
    }
    out
}

#[inline]
const fn reverse_6bits(v: u16) -> u16 {
    ((v & 0x01) << 5)
        | ((v & 0x02) << 3)
        | ((v & 0x04) << 1)
        | ((v & 0x08) >> 1)
        | ((v & 0x10) >> 3)
        | ((v & 0x20) >> 5)
}

/// A joystick racer's port on the driving layout (`cab_board::drive`): the stick or the
/// D-pad steers, R2/A is button 2 (the gas: it accelerates in a race and confirms in the
/// menus; MAME names no buttons), L2/B button 1 (the brake), X button 3; up and down do nothing.
fn pack_ssv_drive(pad: ArcadePad, drive: Drive) -> u8 {
    let mut v = 0xFFu8;
    for (held, bit) in [
        (pad.has(ArcadePad::START), 0x01),
        (drive.extra[0], 0x02),
        (drive.gas_on(), 0x04),
        (drive.brake_on(), 0x08),
        (drive.right_on(), 0x10),
        (drive.left_on(), 0x20),
    ] {
        if held {
            v &= !bit;
        }
    }
    v
}

#[inline]
fn pack_ssv_joy(pad: ArcadePad, axes: [i16; 4], triggers: [u8; 2], driving: bool) -> u8 {
    let mut v = 0xFFu8;
    if pad.has(ArcadePad::START) {
        v &= !0x01;
    }
    let btn1 = pad.has(ArcadePad::BTN1) || (driving && triggers[1] > 64);
    let btn2 = pad.has(ArcadePad::BTN2) || (driving && triggers[0] > 64);
    let btn3 = pad.has(ArcadePad::BTN3);
    if btn3 {
        v &= !0x02;
    }
    if btn2 {
        v &= !0x04;
    }
    if btn1 {
        v &= !0x08;
    }
    if pad.has(ArcadePad::RIGHT) || axes[0] > 10_000 {
        v &= !0x10;
    }
    if pad.has(ArcadePad::LEFT) || axes[0] < -10_000 {
        v &= !0x20;
    }
    if pad.has(ArcadePad::DOWN) || axes[1] < -10_000 {
        v &= !0x40;
    }
    if pad.has(ArcadePad::UP) || axes[1] > 10_000 {
        v &= !0x80;
    }
    v
}

#[allow(clippy::type_complexity)]
fn classify_game(shortname: &str) -> (SsvVariant, ControlScheme, u32, bool, bool, bool, u8, u8) {
    // Returns: (variant, controls, rom_base, tilescram, interrupt_ultrax, raster_irq, dsw1, dsw2)
    match shortname {
        "drifto94" => (
            SsvVariant::Drifto94,
            ControlScheme::Driving,
            0xC0_0000,
            false,
            false,
            false,
            0xFF,
            0xFF,
        ),
        "stmblade" | "stmbladej" => (
            SsvVariant::Drifto94,
            ControlScheme::Joystick,
            0xC0_0000,
            false,
            false,
            false,
            0xFF,
            0xFE,
        ),
        "twineag2" => (
            SsvVariant::Twineag2,
            ControlScheme::Joystick,
            0xE0_0000,
            false,
            true,
            false,
            0xFF,
            0xFF,
        ),
        "ultrax" | "ultraxg" => {
            (SsvVariant::Ultrax, ControlScheme::Joystick, 0xE0_0000, false, true, false, 0xFF, 0xEF)
        }
        "gdfs" => {
            (SsvVariant::Gdfs, ControlScheme::LightGun, 0xC0_0000, false, false, false, 0xFE, 0xF7)
        }
        "eaglshot" | "eaglshotj" => (
            SsvVariant::Eaglshot,
            ControlScheme::Trackball,
            0xF0_0000,
            true,
            false,
            false,
            0xDF,
            0xFF,
        ),
        "survarts" | "survartsu" | "survartsj" => (
            SsvVariant::Survarts,
            ControlScheme::Fighter6,
            0xF0_0000,
            false,
            false,
            false,
            0x99,
            0xFD,
        ),
        "dynagear" => (
            SsvVariant::Survarts,
            ControlScheme::Joystick,
            0xF0_0000,
            false,
            false,
            false,
            0xFF,
            0xFD,
        ),
        "keithlcy" => {
            (SsvVariant::Keithlcy, ControlScheme::Quiz, 0xE0_0000, false, false, false, 0xFF, 0xFF)
        }
        "pastelis" => (
            SsvVariant::Pastelis,
            ControlScheme::Joystick,
            0xE0_0000,
            false,
            false,
            true,
            0xFF,
            0xFF,
        ),
        "ryorioh" => {
            (SsvVariant::Ryorioh, ControlScheme::Quiz, 0xC0_0000, false, false, false, 0xFF, 0xFF)
        }
        "vasara" => (
            SsvVariant::Ryorioh,
            ControlScheme::Joystick,
            0xC0_0000,
            false,
            false,
            false,
            0xFF,
            0x7F,
        ),
        "vasara2" | "vasara2a" => (
            SsvVariant::Ryorioh,
            ControlScheme::Joystick,
            0xC0_0000,
            false,
            false,
            false,
            0xFF,
            0xFF,
        ),
        "mslider" => (
            SsvVariant::Mslider,
            ControlScheme::Joystick,
            0xF0_0000,
            false,
            false,
            false,
            0xFF,
            0xFE,
        ),
        "meosism" => {
            (SsvVariant::Meosism, ControlScheme::Medal, 0xF0_0000, false, false, false, 0xFF, 0x9F)
        }
        "cairblad" => (
            SsvVariant::Cairblad,
            ControlScheme::Joystick,
            0xE0_0000,
            true,
            false,
            false,
            0xFF,
            0xFF,
        ),
        "sxyreact" | "sxyreac2" => (
            SsvVariant::Sxyreact,
            ControlScheme::Pachinko,
            0xE0_0000,
            true,
            false,
            false,
            0xFF,
            0xFF,
        ),
        "srmp4" | "srmp4o" => {
            (SsvVariant::Srmp4, ControlScheme::Mahjong, 0xF0_0000, false, false, false, 0xFF, 0xFF)
        }
        "srmp7" => {
            (SsvVariant::Srmp7, ControlScheme::Mahjong, 0xC0_0000, false, false, false, 0xFF, 0xFF)
        }
        "hypreact" => (
            SsvVariant::Hypreact,
            ControlScheme::Mahjong,
            0xF0_0000,
            false,
            false,
            false,
            0xFF,
            0xFF,
        ),
        "hypreac2" => (
            SsvVariant::Hypreac2,
            ControlScheme::Mahjong,
            0xE0_0000,
            true,
            false,
            false,
            0xFF,
            0xFF,
        ),
        "janjans1" | "janjans2" | "koikois2" => (
            SsvVariant::Janjans1,
            ControlScheme::Mahjong,
            0xC0_0000,
            false,
            false,
            false,
            0xFF,
            0xFF,
        ),
        "jsk" => {
            (SsvVariant::Jsk, ControlScheme::Joystick, 0xF0_0000, false, false, false, 0xFF, 0xFF)
        }
        _ => (
            SsvVariant::Ryorioh,
            ControlScheme::Joystick,
            0xC0_0000,
            false,
            false,
            false,
            0xFF,
            0xFF,
        ),
    }
}

/// One ES5506 sample from a bank holding 16-bit big-endian words (`ROM_REGION16_BE`): the word
/// itself, or for a compressed (`CMPD`) voice its high byte as 8-bit u-law, which is where the
/// boards that load 8-bit sample ROMs with `ROM_LOAD16_BYTE` put the data.
fn es5506_sample(rom: &[u8], idx: u32, compressed: bool) -> i32 {
    let word_count = rom.len() >> 1;
    if word_count == 0 {
        return 0;
    }
    let off = ((idx as usize) % word_count) << 1;
    if compressed {
        es5506_ulaw_decode(rom[off])
    } else {
        i32::from(i16::from_be_bytes([rom[off], rom[off + 1]]))
    }
}

/// ES5506 8-bit compressed sample (`[exp:3][sign:1][mant:4]`, two's complement), as MAME 0.289
/// `sound/es5506.cpp` expands it (the same decode `cab-m68020`'s ES5506 boards use).
fn es5506_ulaw_decode(byte: u8) -> i32 {
    let rawval = (u16::from(byte) << 8) | 0x0080;
    let exp = u32::from(rawval >> 13);
    let mant = rawval.wrapping_shl(3);
    if exp == 0 {
        i32::from((mant as i16) >> 7)
    } else {
        let mant = (mant >> 1) | (!mant & 0x8000);
        i32::from((mant as i16) >> (7 - exp))
    }
}

#[cfg(test)]
mod sample_tests {
    use super::{es5506_sample, es5506_ulaw_decode};

    #[test]
    fn compressed_voices_read_the_high_byte_of_each_word() {
        // Two words: 0x5A00 and 0xA500, as ROM_LOAD16_BYTE leaves 8-bit samples.
        let rom = [0x5A, 0x00, 0xA5, 0x00];
        assert_eq!(es5506_sample(&rom, 1, true), es5506_ulaw_decode(0xA5));
        assert_eq!(es5506_sample(&rom, 1, false), i32::from(0xA500u16 as i16));
        assert_ne!(es5506_ulaw_decode(0xA5), es5506_ulaw_decode(0x00));
    }
}

#[cfg(test)]
mod eeprom_tests {
    use super::Eeprom93c46x16;
    use forge_state::{StateIo, Stateful};

    #[test]
    fn the_eeprom_is_kept_as_bytes_high_byte_first_and_after_a_savestate() {
        let mut e = Eeprom93c46x16::new();
        let mut saved = [0xFFu8; 128];
        saved[..4].copy_from_slice(&[0x4A, 0x00, 0x00, 0x7F]);
        e.load_saved(&saved);
        assert_eq!(e.words[0], 0x4A00);
        assert_eq!(e.words[1], 0x007F);
        assert_eq!(e.bytes, saved);

        let mut io = StateIo::save();
        e.state(&mut io);
        let mut back = Eeprom93c46x16::new();
        back.state(&mut StateIo::load(io.into_bytes()));
        assert_eq!(back.bytes, saved);
    }
}
