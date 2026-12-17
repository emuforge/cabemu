//! Konami *WEC Le Mans 24* (`GX602`, 1986) and *Hot Chase* (`GX763`, 1988) racing arcade driver.
//!
//! Supported games (6 sets across 2 parents):
//! - *WEC Le Mans 24*: `wecleman` (v2.01), `weclemana` (v2.00), `weclemanb` (v2.00 hack),
//!   `weclemanc` (v1.26)
//! - *Hot Chase*: `hotchase` (set 1), `hotchasea` (set 2)
//!
//! Hardware:
//! - Main CPU: Motorola MC68000 @ 10.000 MHz
//! - Sub CPU: Motorola MC68000 @ 10.000 MHz (road & shared math coprocessor)
//! - Sound CPU & chips:
//!   - *WEC Le Mans 24*: Zilog Z80 @ 3.579545 MHz + YM2151 OPM + 1x Konami K007232 PCM +
//!     Konami K007452 multiplier/divider
//!   - *Hot Chase*: Motorola MC6809E @ 1.7897725 MHz + 3x Konami K007232 PCM (496 Hz FIRQ timer)
//! - Video (`320x224` @ `60 Hz`):
//!   - *WEC Le Mans 24*: 3 scrolling 8x8 tilemap layers (`bg`, `fg`, `txt`) with page selection
//!     and row-scroll, cloud alpha-blending layer, scaled road + curbs + sky layer, priority-sorted
//!     hardware zooming sprites, color-blending protection ASIC, word blitter
//!   - *Hot Chase*: Dual Konami K051316 PSAC affine ROZ layers (`bg` + `fg`), scaled 4bpp road
//!     layer, hardware zooming sprites with shadow pen `0x0A`, word blitter
//! - Controls: Modern gamepad analog/digital racing mapping (Left Stick X + D-pad steering via
//!   ADC0804, R2 / BTN1 / UP accelerator, L2 / BTN2 / DOWN brake, BTN3/4/5 gear shift toggle).
//!
//! Derived from audited MAME `mame0289` `src/mame/konami/wecleman.cpp`,
//! `src/mame/konami/wecleman.h`, `src/mame/konami/wecleman_v.cpp`,
//! `src/devices/machine/adc0804.cpp`, and `src/devices/machine/adc0804.h` (`BSD-3-Clause`).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu, cc as m6809_cc};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::konami::chips::{
    GfxBank, K007452, K051316, KonamiPalFormat, KonamiPalette, KonamiSurface, pal5bit,
    state_i32_slice, state_u16_slice,
};
use crate::konami::kmid8::common::{
    K007232Runner, Ym2151Runner, frame_audio_samples, pal4bit, scale_cycles,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for *WEC Le Mans 24* and *Hot Chase* boards.
pub const DRIVER_ID: &str = "wecleman";

const SCREEN_W: usize = 320;
const SCREEN_H: usize = 224;
const TOTAL_SCANLINES: usize = 256;
const SUB_SLICES_PER_LINE: usize = 4;
const REFRESH_HZ: f64 = 60.0;

const M68K_CLOCK_HZ: f64 = 10_000_000.0;
const Z80_CLOCK_HZ: f64 = 3_579_545.0;
const M6809_CLOCK_HZ: f64 = 3_579_545.0 / 2.0;
const SOUND_CHIP_CLOCK_HZ: u32 = 3_579_545;
const HOTCHASE_FIRQ_HZ: f64 = 496.0;

/// ADC0804 conversion time: 74 clocks @ 640 kHz (`~115.6 us` = `1156` cycles @ 10 MHz).
const ADC0804_CONV_CYCLES: u64 = 1156;

const BLEND_STEPS: i32 = 16;
const BLEND_MIN: i32 = 0;
const BLEND_MAX: i32 = BLEND_STEPS * 0x20 - 1;
const BLEND_INC: i32 = 1;
const BLEND_DEC: i32 = -8;

const SPRITE_FLIPX: u8 = 0x01;
const SPRITE_FLIPY: u8 = 0x02;
const NUM_SPRITES: usize = 256;

/// `wecleman` sprite bank map (16 banks of 128 KiB mirrored across 64 bank indices).
const WECLEMAN_SPR_BANKS: [usize; 0x40] = [
    0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13, 14,
    14, 15, 15, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
    13, 13, 14, 14, 15, 15,
];

/// `hotchase` sprite bank map (48 banks of 128 KiB + 16 mirrored).
const HOTCHASE_SPR_BANKS: [usize; 0x40] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 0, 1,
    2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
];

/// `wecleman` road & curb palette lookup table (`wecleman_v.cpp`).
const WECLEMAN_ROAD_COLOR: [u16; 48] = [
    0x3F1, 0x3F3, 0x3F5, 0x3FD, 0x3FD, 0x3FB, 0x3FD, 0x7FF, // road color 0
    0x3F0, 0x3F2, 0x3F4, 0x3FC, 0x3FC, 0x3FB, 0x3FC, 0x7FE, // road color 1
    0, 0, 0, 0x3F9, 0x3F9, 0, 0, 0, // midcurb color 0
    0, 0, 0, 0x3F8, 0x3F8, 0, 0, 0, // midcurb color 1
    0, 0, 0, 0x3F7, 0, 0, 0, 0, // topcurb color 0
    0, 0, 0, 0x3F6, 0, 0, 0, 0, // topcurb color 1
];

/// `wecleman` 64x1 road tile horizontal bit offsets (`wecleman.cpp`).
const WECLEMAN_ROAD_XOFF: [usize; 64] = [
    0, 7, 6, 5, 4, 3, 2, 1, 8, 15, 14, 13, 12, 11, 10, 9, 16, 23, 22, 21, 20, 19, 18, 17, 24, 31,
    30, 29, 28, 27, 26, 25, 32, 39, 38, 37, 36, 35, 34, 33, 40, 47, 46, 45, 44, 43, 42, 41, 48, 55,
    54, 53, 52, 51, 50, 49, 56, 63, 62, 61, 60, 59, 58, 57,
];

/// `hotchase` 64x1 horizontally doubled road tile bit offsets (`wecleman.cpp`).
const HOTCHASE_ROAD_XOFF: [usize; 64] = [
    0, 0, 4, 4, 8, 8, 12, 12, 16, 16, 20, 20, 24, 24, 28, 28, 32, 32, 36, 36, 40, 40, 44, 44, 48,
    48, 52, 52, 56, 56, 60, 60, 64, 64, 68, 68, 72, 72, 76, 76, 80, 80, 84, 84, 88, 88, 92, 92, 96,
    96, 100, 100, 104, 104, 108, 108, 112, 112, 116, 116, 120, 120, 124, 124,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WeclemanVariant {
    Wecleman,
    Hotchase,
}

impl WeclemanVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "hotchase" | "hotchasea" => Self::Hotchase,
            _ => Self::Wecleman,
        }
    }
}

/// Decoded sprite entry built each frame by `get_sprite_info()`.
#[derive(Clone, Copy, Debug, Default)]
struct SpriteEntry {
    gfx_offset: usize,
    line_offset: usize,
    pal_base: usize,
    tile_width: usize,
    tile_height: usize,
    total_width: i32,
    total_height: i32,
    x: i32,
    y: i32,
    shadow_mode: bool,
    flags: u8,
    pri: i32,
}

/// Permutes bits of a byte (`perm[0]` becomes bit 7, `perm[7]` becomes bit 0).
#[inline]
fn bitswap8(val: u8, perm: [u8; 8]) -> u8 {
    let mut out = 0u8;
    for (i, &src_bit) in perm.iter().enumerate() {
        out |= ((val >> src_bit) & 1) << (7 - i);
    }
    out
}

/// Applies MAME's 24-bit address-line bitswap (`bits 23..21` preserved, `bits 20..0` permuted).
fn bitswap_region(buf: &mut [u8], perm21: [u8; 21]) {
    let orig = buf.to_vec();
    let len = buf.len();
    for (i, dst) in buf.iter_mut().enumerate() {
        let mut idx = i & !0x1F_FFFF;
        for (bit_pos, &src_bit) in perm21.iter().enumerate() {
            idx |= ((i >> src_bit) & 1) << (20 - bit_pos);
        }
        if idx < len {
            *dst = orig[idx];
        }
    }
}

/// Unpacks *WEC Le Mans 24* sprites from packed 4bpp nibbles (first half) into 1-byte pixels.
fn unpack_wecleman_sprites(raw: &[u8]) -> Vec<u8> {
    let mut buf = raw.to_vec();
    for b in &mut buf {
        *b = bitswap8(*b, [7, 0, 1, 2, 3, 4, 5, 6]);
    }
    bitswap_region(
        &mut buf,
        [0, 1, 20, 19, 18, 17, 14, 9, 16, 6, 4, 7, 8, 15, 10, 11, 13, 5, 12, 3, 2],
    );
    let half = buf.len() / 2;
    for i in (0..half).rev() {
        let mut data = buf[i];
        if (data & 0xF0) == 0xF0 {
            data &= 0x0F;
        }
        if (data & 0x0F) == 0x0F {
            data &= 0xF0;
        }
        buf[i * 2 + 1] = data & 0x0F;
        buf[i * 2] = data >> 4;
    }
    buf
}

/// Unpacks *Hot Chase* sprites (`3` banks of `1 MiB` packed nibbles -> `6 MiB` 1-byte pixels).
fn unpack_hotchase_sprites(raw: &[u8]) -> Vec<u8> {
    let mut buf = raw.to_vec();
    let bank_size = 0x100000usize;
    let num_banks = 3usize;
    if buf.len() < num_banks * bank_size * 2 {
        buf.resize(num_banks * bank_size * 2, 0);
    }
    let mut temp = vec![0u8; bank_size];
    for i in (1..=num_banks).rev() {
        let src_start = bank_size * (i - 1);
        temp.copy_from_slice(&buf[src_start..src_start + bank_size]);
        let mut dst = (i - 1) * 2 * bank_size;
        let finish = i * 2 * bank_size;
        let mut p1 = 0usize;
        let mut p2 = bank_size / 2;
        while dst < finish {
            for idx in [p1, p1 + 1, p2, p2 + 1] {
                let mut data = temp[idx];
                if (data & 0xF0) == 0xF0 {
                    data &= 0x0F;
                }
                if (data & 0x0F) == 0x0F {
                    data &= 0xF0;
                }
                buf[dst] = data >> 4;
                buf[dst + 1] = data & 0x0F;
                dst += 2;
            }
            p1 += 2;
            p2 += 2;
        }
    }
    buf
}

/// Shared memory, video RAM, blitter, ADC0804, protection ASIC, and control state for dual 68000s.
struct WeclemanShared {
    variant: WeclemanVariant,

    // Program ROMs
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,

    // Main & Sub RAM
    main_work_ram: Vec<u8>,
    hotchase_work_ram2: Vec<u8>,
    shared_ram: Vec<u8>,
    roadram: Vec<u16>,
    sub_work_ram: Vec<u8>,
    sub_vregs: [u8; 0x20],

    // Video RAM & ASICs
    pageram: Vec<u16>,
    txtram: Vec<u16>,
    spriteram: Vec<u16>,
    paletteram: Vec<u16>,
    palette: KonamiPalette,
    k051316: [K051316; 2],

    // WEC Le Mans page / cloud / protection / blitter state
    bgpage: [i32; 4],
    fgpage: [i32; 4],
    videostatus: u16,
    cloud_blend: i32,
    cloud_ds: i32,
    cloud_visible: bool,
    protection_ram: [u16; 3],
    prot_state: bool,
    blitter_regs: [u16; 9],
    in_blitter: bool,
    spr_color_offs: u16,

    // CPU control & IRQ state
    irqctrl: u8,
    selected_ip: u8,
    main_irq_mask: u8,
    sub_irq_mask: u8,
    sub_irq_dirty: bool,
    sub_in_reset: bool,
    sub_reset_pending: bool,
    sound_in_reset: bool,
    sound_reset_pending: bool,

    // Sound CPU latch & handshake
    sound_latch: u8,
    sound_irq_pending: bool,
    hotchase_sound_hs: bool,

    // ADC0804 analog input converter
    adc_result: u8,
    adc_intr_active: bool,
    adc_done_cycle: u64,

    // Input ports, DIP switches, and analog racing axes
    port_in0: u8,
    dswa: u8,
    dswb: u8,
    accel_val: u8,
    steer_val: u8,
}

impl WeclemanShared {
    fn reset(&mut self) {
        self.main_work_ram.fill(0);
        self.hotchase_work_ram2.fill(0);
        self.shared_ram.fill(0);
        self.roadram.fill(0);
        self.sub_work_ram.fill(0);
        self.sub_vregs = [0; 0x20];

        self.pageram.fill(0);
        self.txtram.fill(0);
        self.spriteram.fill(0);
        self.k051316[0].reset();
        self.k051316[1].reset();
        self.k051316[0].wrap = true;
        self.k051316[1].wrap = false;

        if self.variant == WeclemanVariant::Hotchase {
            // Matches MAME hotchase::machine_reset() white-filled POST palette RAM.
            self.paletteram.fill(0xFFFF);
            self.palette.reset();
            self.palette.rgba[..0x1000].fill([0xFF, 0xFF, 0xFF, 0xFF]);
        } else {
            self.paletteram.fill(0);
            self.palette.reset();
        }

        self.bgpage = [0; 4];
        self.fgpage = [0; 4];
        self.videostatus = 0;
        self.cloud_blend = BLEND_MAX;
        self.cloud_ds = 0;
        self.cloud_visible = false;
        self.protection_ram = [0; 3];
        self.prot_state = false;
        self.blitter_regs = [0; 9];
        self.in_blitter = false;

        self.irqctrl = 0;
        self.selected_ip = 0;
        self.main_irq_mask = 0;
        self.sub_irq_mask = 0;
        self.sub_irq_dirty = true;
        self.sub_in_reset = false;
        self.sub_reset_pending = false;
        self.sound_in_reset = false;
        self.sound_reset_pending = false;

        self.sound_latch = 0;
        self.sound_irq_pending = false;
        self.hotchase_sound_hs = false;

        self.adc_result = 0;
        self.adc_intr_active = false;
        self.adc_done_cycle = u64::MAX;
    }

    #[inline]
    fn read_be_u16(slice: &[u8], byte_offset: usize) -> u16 {
        let off = byte_offset & !1;
        if off + 1 < slice.len() { u16::from_be_bytes([slice[off], slice[off + 1]]) } else { 0 }
    }

    #[inline]
    fn write_be_u16(slice: &mut [u8], byte_offset: usize, val: u16) {
        let off = byte_offset & !1;
        if off + 1 < slice.len() {
            let [hi, lo] = val.to_be_bytes();
            slice[off] = hi;
            slice[off + 1] = lo;
        }
    }

    #[inline]
    fn read_u16_ram_byte(ram: &[u16], byte_offset: usize) -> u8 {
        let word = ram.get(byte_offset >> 1).copied().unwrap_or(0);
        if (byte_offset & 1) == 0 { (word >> 8) as u8 } else { word as u8 }
    }

    #[inline]
    fn write_u16_ram_byte(ram: &mut [u16], byte_offset: usize, val: u8) {
        if let Some(slot) = ram.get_mut(byte_offset >> 1) {
            if (byte_offset & 1) == 0 {
                *slot = (*slot & 0x00FF) | (u16::from(val) << 8);
            } else {
                *slot = (*slot & 0xFF00) | u16::from(val);
            }
        }
    }

    fn rebuild_palette(&mut self) {
        match self.variant {
            WeclemanVariant::Wecleman => {
                for (i, &w) in self.paletteram.iter().enumerate() {
                    self.palette.rgba[i] =
                        [pal4bit(w as u8), pal4bit((w >> 4) as u8), pal4bit((w >> 8) as u8), 0xFF];
                }
            }
            WeclemanVariant::Hotchase => {
                for i in 0..self.paletteram.len() {
                    let w = self.paletteram[i];
                    self.decode_hotchase_pal_entry(i, w);
                }
            }
        }
    }

    #[inline]
    fn decode_hotchase_pal_entry(&mut self, idx: usize, w: u16) {
        let r = ((w << 1) & 0x1E) | ((w >> 12) & 0x01);
        let g = ((w >> 3) & 0x1E) | ((w >> 13) & 0x01);
        let b = ((w >> 7) & 0x1E) | ((w >> 14) & 0x01);
        self.palette.rgba[idx] = [pal5bit(r), pal5bit(g), pal5bit(b), 0xFF];
        if idx + 0x800 < self.palette.rgba.len() {
            self.palette.rgba[idx + 0x800] =
                [pal5bit(r >> 1) / 2, pal5bit(g >> 1) / 2, pal5bit(b >> 1) / 2, 0xFF];
        }
    }

    fn write_palette_word(&mut self, idx: usize, data: u16, mask: u16) {
        if idx >= self.paletteram.len() {
            return;
        }
        let w = (self.paletteram[idx] & !mask) | (data & mask);
        self.paletteram[idx] = w;
        match self.variant {
            WeclemanVariant::Wecleman => {
                self.palette.rgba[idx] =
                    [pal4bit(w as u8), pal4bit((w >> 4) as u8), pal4bit((w >> 8) as u8), 0xFF];
            }
            WeclemanVariant::Hotchase => {
                self.decode_hotchase_pal_entry(idx, w);
            }
        }
    }

    fn write_txtram_word(&mut self, idx: usize, data: u16, mask: u16) {
        if idx >= self.txtram.len() {
            return;
        }
        let old = self.txtram[idx];
        let new_val = (old & !mask) | (data & mask);
        self.txtram[idx] = new_val;
        if old != new_val {
            if idx == 0xEFE / 2 {
                self.bgpage[0] = i32::from((new_val >> 4) & 3);
                self.bgpage[1] = i32::from(new_val & 3);
                self.bgpage[2] = i32::from((new_val >> 12) & 3);
                self.bgpage[3] = i32::from((new_val >> 8) & 3);
            } else if idx == 0xEFC / 2 {
                self.fgpage[0] = i32::from((new_val >> 4) & 3);
                self.fgpage[1] = i32::from(new_val & 3);
                self.fgpage[2] = i32::from((new_val >> 12) & 3);
                self.fgpage[3] = i32::from((new_val >> 8) & 3);
            }
        }
    }

    fn write_videostatus(&mut self, data: u16, mask: u16) {
        self.videostatus = (self.videostatus & !mask) | (data & mask);
        if (mask & 0x00FF) != 0 {
            let low = data & 0x7F;
            if low == 0 && self.cloud_ds == 0 {
                self.cloud_ds = BLEND_INC;
            } else if low == 1 && !self.cloud_visible {
                self.cloud_ds = BLEND_DEC;
                self.cloud_visible = true;
            }
        }
    }

    fn protection_r(&self) -> u16 {
        let data0 = i32::from(self.protection_ram[0]);
        let data1 = i32::from(self.protection_ram[1]);
        let blend = i32::from(self.protection_ram[2] & 0x03FF);

        let mut r0 = data0 & 0x00F;
        let mut g0 = data0 & 0x0F0;
        let mut b0 = data0 & 0xF00;
        let r1 = ((data1 & 0x00F) - r0) * blend;
        let g1 = ((data1 & 0x0F0) - g0) * blend;
        let b1 = ((data1 & 0xF00) - b0) * blend;
        r0 += r1 >> 10;
        g0 = (g0 + (g1 >> 10)) & 0x0F0;
        b0 = (b0 + (b1 >> 10)) & 0xF00;
        (r0 | g0 | b0) as u16
    }

    fn protection_w(&mut self, idx: usize, data: u16, mask: u16) {
        if idx >= 3 {
            return;
        }
        if idx == 2 {
            self.prot_state = (data & 0x2000) != 0;
        }
        if !self.prot_state {
            self.protection_ram[idx] = (self.protection_ram[idx] & !mask) | (data & mask);
        }
    }

    fn irqctrl_w(&mut self, data: u8) {
        let old = self.irqctrl;

        // Bit 0: SUBINT (1 -> 0 falling edge triggers Sub CPU IPL 4)
        if (old & 0x01) != 0 && (data & 0x01) == 0 {
            self.sub_irq_mask |= 1 << 4;
            self.sub_irq_dirty = true;
        }

        // Bit 1: NSUBRST (0 = hold sub CPU in reset, 1 = run)
        let new_sub_reset = (data & 0x02) == 0;
        if self.sub_in_reset && !new_sub_reset {
            self.sub_reset_pending = true;
        }
        self.sub_in_reset = new_sub_reset;

        // Bit 2: SOUND-ON (1 -> 0 falling edge triggers Sound CPU IRQ)
        if (old & 0x04) != 0 && (data & 0x04) == 0 {
            self.sound_irq_pending = true;
            if self.variant == WeclemanVariant::Hotchase {
                self.hotchase_sound_hs = false;
            }
        }

        // Bit 3: SOUNDRST (0 = hold sound CPU in reset, 1 = run)
        let new_sound_reset = (data & 0x08) == 0;
        if self.sound_in_reset && !new_sound_reset {
            self.sound_reset_pending = true;
        }
        self.sound_in_reset = new_sound_reset;

        self.irqctrl = data;
    }

    #[inline]
    fn sample_selected_ip(&self) -> u8 {
        match (self.selected_ip >> 5) & 3 {
            0 => self.accel_val,
            2 => self.steer_val,
            _ => 0,
        }
    }

    #[inline]
    fn update_adc(&mut self, at: u64) {
        if at >= self.adc_done_cycle {
            self.adc_done_cycle = u64::MAX;
            self.adc_result = self.sample_selected_ip();
            self.adc_intr_active = true;
        }
    }

    fn adc_read(&mut self, at: u64) -> u8 {
        self.update_adc(at);
        self.adc_intr_active = false;
        self.adc_result
    }

    fn adc_write(&mut self, at: u64) {
        self.adc_intr_active = false;
        if self.adc_done_cycle == u64::MAX {
            self.adc_done_cycle = at.saturating_add(ADC0804_CONV_CYCLES);
        }
    }

    fn read_in1(&mut self, at: u64) -> u8 {
        self.update_adc(at);
        // Active-low /INTR on bit 3: 0 when conversion complete, 1 while busy.
        let intr_bit = if self.adc_intr_active { 0x00 } else { 0x08 };
        match self.variant {
            WeclemanVariant::Wecleman => 0xF7 | intr_bit,
            WeclemanVariant::Hotchase => {
                let hs_bit = if self.hotchase_sound_hs { 0x10 } else { 0x00 };
                0xE7 | intr_bit | hs_bit
            }
        }
    }

    #[inline]
    fn highest_ipl(mask: u8) -> u8 {
        if (mask & (1 << 5)) != 0 {
            5
        } else if (mask & (1 << 4)) != 0 {
            4
        } else {
            0
        }
    }
}

/// Main MC68000 bus adapter (dispatches *WEC Le Mans 24* and *Hot Chase* memory maps + blitter).
struct WeclemanMainBus<'a> {
    shared: &'a mut WeclemanShared,
}

impl WeclemanMainBus<'_> {
    fn run_blitter(&mut self, at: u64) {
        if self.shared.in_blitter {
            return;
        }
        self.shared.in_blitter = true;

        let minterm = (self.shared.blitter_regs[0] >> 8) & 0xFF;
        let list_len = usize::from(self.shared.blitter_regs[0] & 0xFF);
        let mut src = ((u32::from(self.shared.blitter_regs[2]) << 16)
            | u32::from(self.shared.blitter_regs[3]))
            & 0x00FF_FFFE;
        let mut list = ((u32::from(self.shared.blitter_regs[4]) << 16)
            | u32::from(self.shared.blitter_regs[5]))
            & 0x00FF_FFFE;
        let mut dest = ((u32::from(self.shared.blitter_regs[6]) << 16)
            | u32::from(self.shared.blitter_regs[7]))
            & 0x00FF_FFFE;
        let size = usize::from(self.shared.blitter_regs[8] & 0xFF);

        if minterm != 2 {
            for _ in 0..size {
                let w = self.read_word(src, at);
                self.write_word(dest, w, at);
                src = src.wrapping_add(2) & 0x00FF_FFFE;
                dest = dest.wrapping_add(2) & 0x00FF_FFFE;
            }
        } else {
            let spr_color_offs = self.shared.spr_color_offs;
            for _ in 0..list_len {
                let off = u32::from(self.read_word(list.wrapping_add(2) & 0x00FF_FFFE, at));
                let mut cur_src = src.wrapping_add(off) & 0x00FF_FFFE;
                let mut cur_dst = dest;
                for _ in 0..size {
                    let w = self.read_word(cur_src, at);
                    self.write_word(cur_dst, w, at);
                    cur_src = cur_src.wrapping_add(2) & 0x00FF_FFFE;
                    cur_dst = cur_dst.wrapping_add(2) & 0x00FF_FFFE;
                }
                let list_word = self.read_word(list, at).wrapping_add(spr_color_offs);
                self.write_word(dest.wrapping_add(14) & 0x00FF_FFFE, list_word, at);
                dest = dest.wrapping_add(16) & 0x00FF_FFFE;
                list = list.wrapping_add(4) & 0x00FF_FFFE;
            }
            self.write_word(dest, 0xFFFF, at);
        }

        self.shared.in_blitter = false;
    }

    fn write_blitter(&mut self, word_idx: usize, data: u16, mask: u16, at: u64) {
        if word_idx >= 9 {
            return;
        }
        self.shared.blitter_regs[word_idx] =
            (self.shared.blitter_regs[word_idx] & !mask) | (data & mask);
        if word_idx == 8 && (mask & 0xFF00) != 0 {
            self.run_blitter(at);
        }
    }
}

impl M68kBus for WeclemanMainBus<'_> {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let a = (addr & 0x00FF_FFFF) as usize;
        match self.shared.variant {
            WeclemanVariant::Wecleman => match a {
                0x000000..=0x03FFFF => self.shared.main_rom.get(a).copied().unwrap_or(0),
                0x040494 => (self.shared.videostatus >> 8) as u8,
                0x040495 => self.shared.videostatus as u8,
                0x040000..=0x043FFF => self.shared.main_work_ram[a - 0x040000],
                0x060006 => (self.shared.protection_r() >> 8) as u8,
                0x060007 => self.shared.protection_r() as u8,
                0x080000..=0x080011 => {
                    WeclemanShared::read_u16_ram_byte(&self.shared.blitter_regs, a - 0x080000)
                }
                0x100000..=0x103FFF => {
                    WeclemanShared::read_u16_ram_byte(&self.shared.pageram, a - 0x100000)
                }
                0x108000..=0x108FFF => {
                    WeclemanShared::read_u16_ram_byte(&self.shared.txtram, a - 0x108000)
                }
                0x110000..=0x110FFF => {
                    WeclemanShared::read_u16_ram_byte(&self.shared.paletteram, a - 0x110000)
                }
                0x124000..=0x127FFF => self.shared.shared_ram[a - 0x124000],
                0x130000..=0x130FFF => {
                    WeclemanShared::read_u16_ram_byte(&self.shared.spriteram, a - 0x130000)
                }
                0x140010..=0x140011 => {
                    if (a & 1) == 1 {
                        self.shared.port_in0
                    } else {
                        0xFF
                    }
                }
                0x140012..=0x140013 => {
                    if (a & 1) == 1 {
                        self.shared.read_in1(at)
                    } else {
                        0xFF
                    }
                }
                0x140014..=0x140015 => {
                    if (a & 1) == 1 {
                        self.shared.dswa
                    } else {
                        0xFF
                    }
                }
                0x140016..=0x140017 => {
                    if (a & 1) == 1 {
                        self.shared.dswb
                    } else {
                        0xFF
                    }
                }
                0x140021 => self.shared.adc_read(at),
                _ => 0xFF,
            },
            WeclemanVariant::Hotchase => match a {
                0x000000..=0x03FFFF => self.shared.main_rom.get(a).copied().unwrap_or(0),
                0x040000..=0x041FFF => self.shared.main_work_ram[a - 0x040000],
                0x060000..=0x063FFF => self.shared.hotchase_work_ram2[a - 0x060000],
                0x080000..=0x080011 => {
                    WeclemanShared::read_u16_ram_byte(&self.shared.blitter_regs, a - 0x080000)
                }
                0x100000..=0x100FFF => {
                    if (a & 1) == 1 {
                        self.shared.k051316[0].read((a - 0x100000) >> 1)
                    } else {
                        0
                    }
                }
                0x102000..=0x102FFF => {
                    if (a & 1) == 1 {
                        self.shared.k051316[1].read((a - 0x102000) >> 1)
                    } else {
                        0
                    }
                }
                0x110000..=0x111FFF => {
                    WeclemanShared::read_u16_ram_byte(&self.shared.paletteram, a - 0x110000)
                }
                0x120000..=0x123FFF => self.shared.shared_ram[a - 0x120000],
                0x130000..=0x130FFF => {
                    WeclemanShared::read_u16_ram_byte(&self.shared.spriteram, a - 0x130000)
                }
                0x140010..=0x140011 => {
                    if (a & 1) == 1 {
                        self.shared.port_in0
                    } else {
                        0xFF
                    }
                }
                0x140012..=0x140013 => {
                    if (a & 1) == 1 {
                        self.shared.read_in1(at)
                    } else {
                        0xFF
                    }
                }
                0x140014..=0x140015 => {
                    if (a & 1) == 1 {
                        self.shared.dswa
                    } else {
                        0xFF
                    }
                }
                0x140016..=0x140017 => {
                    if (a & 1) == 1 {
                        self.shared.dswb
                    } else {
                        0xFF
                    }
                }
                0x140021 => self.shared.adc_read(at),
                _ => 0xFF,
            },
        }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = (addr & 0x00FF_FFFE) as usize;
        match self.shared.variant {
            WeclemanVariant::Wecleman => match a {
                0x000000..=0x03FFFF => WeclemanShared::read_be_u16(&self.shared.main_rom, a),
                0x040494 => self.shared.videostatus,
                0x040000..=0x043FFF => {
                    WeclemanShared::read_be_u16(&self.shared.main_work_ram, a - 0x040000)
                }
                0x060006 => self.shared.protection_r(),
                0x080000..=0x080011 => self.shared.blitter_regs[(a - 0x080000) >> 1],
                0x100000..=0x103FFF => self.shared.pageram[(a - 0x100000) >> 1],
                0x108000..=0x108FFF => self.shared.txtram[(a - 0x108000) >> 1],
                0x110000..=0x110FFF => self.shared.paletteram[(a - 0x110000) >> 1],
                0x124000..=0x127FFF => {
                    WeclemanShared::read_be_u16(&self.shared.shared_ram, a - 0x124000)
                }
                0x130000..=0x130FFF => self.shared.spriteram[(a - 0x130000) >> 1],
                0x140010 => 0xFF00 | u16::from(self.shared.port_in0),
                0x140012 => 0xFF00 | u16::from(self.shared.read_in1(at)),
                0x140014 => 0xFF00 | u16::from(self.shared.dswa),
                0x140016 => 0xFF00 | u16::from(self.shared.dswb),
                0x140020 => 0xFF00 | u16::from(self.shared.adc_read(at)),
                _ => 0xFFFF,
            },
            WeclemanVariant::Hotchase => match a {
                0x000000..=0x03FFFF => WeclemanShared::read_be_u16(&self.shared.main_rom, a),
                0x040000..=0x041FFF => {
                    WeclemanShared::read_be_u16(&self.shared.main_work_ram, a - 0x040000)
                }
                0x060000..=0x063FFF => {
                    WeclemanShared::read_be_u16(&self.shared.hotchase_work_ram2, a - 0x060000)
                }
                0x080000..=0x080011 => self.shared.blitter_regs[(a - 0x080000) >> 1],
                0x100000..=0x100FFF => u16::from(self.shared.k051316[0].read((a - 0x100000) >> 1)),
                0x102000..=0x102FFF => u16::from(self.shared.k051316[1].read((a - 0x102000) >> 1)),
                0x110000..=0x111FFF => self.shared.paletteram[(a - 0x110000) >> 1],
                0x120000..=0x123FFF => {
                    WeclemanShared::read_be_u16(&self.shared.shared_ram, a - 0x120000)
                }
                0x130000..=0x130FFF => self.shared.spriteram[(a - 0x130000) >> 1],
                0x140010 => 0xFF00 | u16::from(self.shared.port_in0),
                0x140012 => 0xFF00 | u16::from(self.shared.read_in1(at)),
                0x140014 => 0xFF00 | u16::from(self.shared.dswa),
                0x140016 => 0xFF00 | u16::from(self.shared.dswb),
                0x140020 => 0xFF00 | u16::from(self.shared.adc_read(at)),
                _ => 0xFFFF,
            },
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        let a = (addr & 0x00FF_FFFF) as usize;
        let (data16, mask16) =
            if (a & 1) == 0 { (u16::from(val) << 8, 0xFF00) } else { (u16::from(val), 0x00FF) };
        match self.shared.variant {
            WeclemanVariant::Wecleman => match a {
                0x040494..=0x040495 => {
                    self.shared.main_work_ram[a - 0x040000] = val;
                    self.shared.write_videostatus(data16, mask16);
                }
                0x040000..=0x043FFF => self.shared.main_work_ram[a - 0x040000] = val,
                0x060000..=0x060005 => {
                    self.shared.protection_w((a - 0x060000) >> 1, data16, mask16);
                }
                0x080000..=0x080011 => {
                    self.write_blitter((a - 0x080000) >> 1, data16, mask16, at);
                }
                0x100000..=0x103FFF => {
                    WeclemanShared::write_u16_ram_byte(&mut self.shared.pageram, a - 0x100000, val);
                }
                0x108000..=0x108FFF => {
                    self.shared.write_txtram_word((a - 0x108000) >> 1, data16, mask16);
                }
                0x110000..=0x110FFF => {
                    self.shared.write_palette_word((a - 0x110000) >> 1, data16, mask16);
                }
                0x124000..=0x127FFF => self.shared.shared_ram[a - 0x124000] = val,
                0x130000..=0x130FFF => {
                    WeclemanShared::write_u16_ram_byte(
                        &mut self.shared.spriteram,
                        a - 0x130000,
                        val,
                    );
                }
                0x140001 => self.shared.sound_latch = val,
                0x140003 => self.shared.selected_ip = val,
                0x140005 => self.shared.irqctrl_w(val),
                0x140021 => self.shared.adc_write(at),
                _ => {}
            },
            WeclemanVariant::Hotchase => match a {
                0x040000..=0x041FFF => self.shared.main_work_ram[a - 0x040000] = val,
                0x060000..=0x063FFF => self.shared.hotchase_work_ram2[a - 0x060000] = val,
                0x080000..=0x080011 => {
                    self.write_blitter((a - 0x080000) >> 1, data16, mask16, at);
                }
                0x100000..=0x100FFF => {
                    if (a & 1) == 1 {
                        self.shared.k051316[0].write((a - 0x100000) >> 1, val);
                    }
                }
                0x101000..=0x10101F => {
                    if (a & 1) == 1 {
                        self.shared.k051316[0].ctrl_w((a - 0x101000) >> 1, val);
                    }
                }
                0x102000..=0x102FFF => {
                    if (a & 1) == 1 {
                        self.shared.k051316[1].write((a - 0x102000) >> 1, val);
                    }
                }
                0x103000..=0x10301F => {
                    if (a & 1) == 1 {
                        self.shared.k051316[1].ctrl_w((a - 0x103000) >> 1, val);
                    }
                }
                0x110000..=0x111FFF => {
                    self.shared.write_palette_word((a - 0x110000) >> 1, data16, mask16);
                }
                0x120000..=0x123FFF => self.shared.shared_ram[a - 0x120000] = val,
                0x130000..=0x130FFF => {
                    WeclemanShared::write_u16_ram_byte(
                        &mut self.shared.spriteram,
                        a - 0x130000,
                        val,
                    );
                }
                0x140001 => self.shared.sound_latch = val,
                0x140003 => self.shared.selected_ip = val,
                0x140005 => self.shared.irqctrl_w(val),
                0x140021 => self.shared.adc_write(at),
                _ => {}
            },
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        let a = (addr & 0x00FF_FFFE) as usize;
        match self.shared.variant {
            WeclemanVariant::Wecleman => match a {
                0x040494 => {
                    WeclemanShared::write_be_u16(&mut self.shared.main_work_ram, a - 0x040000, val);
                    self.shared.write_videostatus(val, 0xFFFF);
                }
                0x040000..=0x043FFF => {
                    WeclemanShared::write_be_u16(&mut self.shared.main_work_ram, a - 0x040000, val);
                }
                0x060000..=0x060005 => {
                    self.shared.protection_w((a - 0x060000) >> 1, val, 0xFFFF);
                }
                0x080000..=0x080011 => {
                    self.write_blitter((a - 0x080000) >> 1, val, 0xFFFF, at);
                }
                0x100000..=0x103FFF => self.shared.pageram[(a - 0x100000) >> 1] = val,
                0x108000..=0x108FFF => {
                    self.shared.write_txtram_word((a - 0x108000) >> 1, val, 0xFFFF);
                }
                0x110000..=0x110FFF => {
                    self.shared.write_palette_word((a - 0x110000) >> 1, val, 0xFFFF);
                }
                0x124000..=0x127FFF => {
                    WeclemanShared::write_be_u16(&mut self.shared.shared_ram, a - 0x124000, val);
                }
                0x130000..=0x130FFF => self.shared.spriteram[(a - 0x130000) >> 1] = val,
                0x140000 => self.shared.sound_latch = val as u8,
                0x140002 => self.shared.selected_ip = val as u8,
                0x140004 => self.shared.irqctrl_w(val as u8),
                0x140020 => self.shared.adc_write(at),
                _ => {}
            },
            WeclemanVariant::Hotchase => match a {
                0x040000..=0x041FFF => {
                    WeclemanShared::write_be_u16(&mut self.shared.main_work_ram, a - 0x040000, val);
                }
                0x060000..=0x063FFF => {
                    WeclemanShared::write_be_u16(
                        &mut self.shared.hotchase_work_ram2,
                        a - 0x060000,
                        val,
                    );
                }
                0x080000..=0x080011 => {
                    self.write_blitter((a - 0x080000) >> 1, val, 0xFFFF, at);
                }
                0x100000..=0x100FFF => self.shared.k051316[0].write((a - 0x100000) >> 1, val as u8),
                0x101000..=0x10101F => {
                    self.shared.k051316[0].ctrl_w((a - 0x101000) >> 1, val as u8);
                }
                0x102000..=0x102FFF => self.shared.k051316[1].write((a - 0x102000) >> 1, val as u8),
                0x103000..=0x10301F => {
                    self.shared.k051316[1].ctrl_w((a - 0x103000) >> 1, val as u8);
                }
                0x110000..=0x111FFF => {
                    self.shared.write_palette_word((a - 0x110000) >> 1, val, 0xFFFF);
                }
                0x120000..=0x123FFF => {
                    WeclemanShared::write_be_u16(&mut self.shared.shared_ram, a - 0x120000, val);
                }
                0x130000..=0x130FFF => self.shared.spriteram[(a - 0x130000) >> 1] = val,
                0x140000 => self.shared.sound_latch = val as u8,
                0x140002 => self.shared.selected_ip = val as u8,
                0x140004 => self.shared.irqctrl_w(val as u8),
                0x140020 => self.shared.adc_write(at),
                _ => {}
            },
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        WeclemanShared::highest_ipl(self.shared.main_irq_mask)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.shared.main_irq_mask != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level < 8 {
            self.shared.main_irq_mask &= !(1 << level);
        }
        None
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }
}

/// Sub MC68000 bus adapter.
struct WeclemanSubBus<'a> {
    shared: &'a mut WeclemanShared,
}

impl M68kBus for WeclemanSubBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = (addr & 0x00FF_FFFF) as usize;
        match self.shared.variant {
            WeclemanVariant::Wecleman => match a {
                0x000000..=0x00FFFF => self.shared.sub_rom.get(a).copied().unwrap_or(0),
                0x060000..=0x060FFF => {
                    WeclemanShared::read_u16_ram_byte(&self.shared.roadram, a - 0x060000)
                }
                0x070000..=0x073FFF => self.shared.shared_ram[a - 0x070000],
                _ => 0xFF,
            },
            WeclemanVariant::Hotchase => match a {
                0x000000..=0x01FFFF => self.shared.sub_rom.get(a).copied().unwrap_or(0),
                0x020000..=0x020FFF => {
                    WeclemanShared::read_u16_ram_byte(&self.shared.roadram, a - 0x020000)
                }
                0x040000..=0x043FFF => self.shared.shared_ram[a - 0x040000],
                0x060000..=0x060FFF => self.shared.sub_work_ram[a - 0x060000],
                0x061000..=0x06101F => self.shared.sub_vregs[a - 0x061000],
                _ => 0xFF,
            },
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = (addr & 0x00FF_FFFE) as usize;
        match self.shared.variant {
            WeclemanVariant::Wecleman => match a {
                0x000000..=0x00FFFF => WeclemanShared::read_be_u16(&self.shared.sub_rom, a),
                0x060000..=0x060FFF => self.shared.roadram[(a - 0x060000) >> 1],
                0x070000..=0x073FFF => {
                    WeclemanShared::read_be_u16(&self.shared.shared_ram, a - 0x070000)
                }
                _ => 0xFFFF,
            },
            WeclemanVariant::Hotchase => match a {
                0x000000..=0x01FFFF => WeclemanShared::read_be_u16(&self.shared.sub_rom, a),
                0x020000..=0x020FFF => self.shared.roadram[(a - 0x020000) >> 1],
                0x040000..=0x043FFF => {
                    WeclemanShared::read_be_u16(&self.shared.shared_ram, a - 0x040000)
                }
                0x060000..=0x060FFF => {
                    WeclemanShared::read_be_u16(&self.shared.sub_work_ram, a - 0x060000)
                }
                0x061000..=0x06101F => {
                    WeclemanShared::read_be_u16(&self.shared.sub_vregs, a - 0x061000)
                }
                _ => 0xFFFF,
            },
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = (addr & 0x00FF_FFFF) as usize;
        match self.shared.variant {
            WeclemanVariant::Wecleman => match a {
                0x060000..=0x060FFF => {
                    WeclemanShared::write_u16_ram_byte(&mut self.shared.roadram, a - 0x060000, val);
                }
                0x070000..=0x073FFF => self.shared.shared_ram[a - 0x070000] = val,
                _ => {}
            },
            WeclemanVariant::Hotchase => match a {
                0x020000..=0x020FFF => {
                    WeclemanShared::write_u16_ram_byte(&mut self.shared.roadram, a - 0x020000, val);
                }
                0x040000..=0x043FFF => self.shared.shared_ram[a - 0x040000] = val,
                0x060000..=0x060FFF => self.shared.sub_work_ram[a - 0x060000] = val,
                0x061000..=0x06101F => self.shared.sub_vregs[a - 0x061000] = val,
                _ => {}
            },
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = (addr & 0x00FF_FFFE) as usize;
        match self.shared.variant {
            WeclemanVariant::Wecleman => match a {
                0x060000..=0x060FFF => self.shared.roadram[(a - 0x060000) >> 1] = val,
                0x070000..=0x073FFF => {
                    WeclemanShared::write_be_u16(&mut self.shared.shared_ram, a - 0x070000, val);
                }
                _ => {}
            },
            WeclemanVariant::Hotchase => match a {
                0x020000..=0x020FFF => self.shared.roadram[(a - 0x020000) >> 1] = val,
                0x040000..=0x043FFF => {
                    WeclemanShared::write_be_u16(&mut self.shared.shared_ram, a - 0x040000, val);
                }
                0x060000..=0x060FFF => {
                    WeclemanShared::write_be_u16(&mut self.shared.sub_work_ram, a - 0x060000, val);
                }
                0x061000..=0x06101F => {
                    WeclemanShared::write_be_u16(&mut self.shared.sub_vregs, a - 0x061000, val);
                }
                _ => {}
            },
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        WeclemanShared::highest_ipl(self.shared.sub_irq_mask)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.shared.sub_irq_mask != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level < 8 {
            self.shared.sub_irq_mask &= !(1 << level);
        }
        None
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }
}

/// *WEC Le Mans 24* Z80 audio subsystem (YM2151 + 1x K007232 + K007452).
struct WeclemanZ80Audio {
    rom: Vec<u8>,
    ram: [u8; 0x400],
    k007232_rom: Vec<u8>,
    ym2151: Ym2151Runner,
    k007232: K007232Runner,
    k007452: K007452,
    last_sync_cycle: u64,
    render_audio: bool,
}

impl WeclemanZ80Audio {
    fn new(rom: Vec<u8>, k007232_rom: Vec<u8>) -> Self {
        let mut a = Self {
            rom,
            ram: [0; 0x400],
            k007232_rom,
            ym2151: Ym2151Runner::new(SOUND_CHIP_CLOCK_HZ),
            k007232: K007232Runner::new(SOUND_CHIP_CLOCK_HZ),
            k007452: K007452::new(),
            last_sync_cycle: 0,
            render_audio: true,
        };
        a.reset(0);
        a
    }

    fn reset(&mut self, z80_cycles: u64) {
        self.ram.fill(0);
        self.ym2151.reset();
        self.k007232.reset();
        self.k007232.chip.set_bank(0, 0x20000);
        self.k007452.reset();
        self.last_sync_cycle = z80_cycles;
    }

    fn begin_frame(&mut self, render_audio: bool) {
        self.render_audio = render_audio;
        self.ym2151.begin_frame();
        self.k007232.begin_frame();
    }

    fn sync_to(&mut self, at: u64) {
        if at <= self.last_sync_cycle {
            return;
        }
        let dt = (at - self.last_sync_cycle) as f64;
        self.last_sync_cycle = at;
        self.ym2151.advance(dt, self.render_audio);
        self.k007232.advance(dt, &self.k007232_rom, self.render_audio);
    }
}

struct WeclemanZ80Bus<'a> {
    audio: &'a mut WeclemanZ80Audio,
    sound_latch: u8,
    irq_pending: &'a mut bool,
}

impl Z80Bus for WeclemanZ80Bus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.audio.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x83FF => self.audio.ram[usize::from(address - 0x8000)],
            0x9000..=0x9007 => self.audio.k007452.read(usize::from(address - 0x9000)),
            0xA000 => self.sound_latch,
            0xB000..=0xB00D => {
                self.audio.sync_to(at);
                let reg = (address - 0xB000) as u8;
                self.audio.k007232.chip.read(reg, Some(&self.audio.k007232_rom))
            }
            0xC000..=0xC001 => {
                self.audio.sync_to(at);
                self.audio.ym2151.chip.read_port((address & 1) as u8)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x8000..=0x83FF => self.audio.ram[usize::from(address - 0x8000)] = value,
            0x9000..=0x9007 => self.audio.k007452.write(usize::from(address - 0x9000), value),
            0xB000..=0xB00D => {
                self.audio.sync_to(at);
                let reg = (address - 0xB000) as u8;
                self.audio.k007232.chip.write(reg, value, Some(&self.audio.k007232_rom));
                if reg == 0x0C {
                    let v0 = (value >> 4) & 0x0F;
                    let v1 = value & 0x0F;
                    self.audio.k007232.chip.set_volume(0, v0, v0);
                    self.audio.k007232.chip.set_volume(1, v1, v1);
                }
            }
            0xC000..=0xC001 => {
                self.audio.sync_to(at);
                self.audio.ym2151.chip.write_port((address & 1) as u8, value);
            }
            0xF000 => {
                self.audio.sync_to(at);
                let bank_b = u32::from((!value) & 1) * 0x20000;
                self.audio.k007232.chip.set_bank(0, bank_b);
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
        *self.irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if *self.irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

/// *Hot Chase* MC6809E audio subsystem (3x K007232 PCM with external volume/banking + 496 Hz FIRQ).
struct HotchaseM6809Audio {
    rom: Vec<u8>,
    ram: [u8; 0x800],
    k007232_roms: [Vec<u8>; 3],
    k007232: [K007232Runner; 3],
    firq_pending: bool,
    firq_accum: f64,
}

impl HotchaseM6809Audio {
    fn new(rom: Vec<u8>, k007232_roms: [Vec<u8>; 3]) -> Self {
        Self {
            rom,
            ram: [0; 0x800],
            k007232_roms,
            k007232: [
                K007232Runner::new(SOUND_CHIP_CLOCK_HZ),
                K007232Runner::new(SOUND_CHIP_CLOCK_HZ),
                K007232Runner::new(SOUND_CHIP_CLOCK_HZ),
            ],
            firq_pending: false,
            firq_accum: 0.0,
        }
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        for chip in &mut self.k007232 {
            chip.reset();
        }
        self.firq_pending = false;
        self.firq_accum = 0.0;
    }

    fn begin_frame(&mut self) {
        for chip in &mut self.k007232 {
            chip.begin_frame();
        }
    }

    fn advance_chips(&mut self, elapsed_clocks: f64, render_audio: bool) {
        for (chip, rom) in self.k007232.iter_mut().zip(self.k007232_roms.iter()) {
            chip.advance(elapsed_clocks, rom, render_audio);
        }
    }

    fn sound_control_w(&mut self, offset: usize, data: u8) {
        match offset {
            0..=5 => {
                let chip = offset >> 1;
                let ch = offset & 1;
                self.k007232[chip].chip.set_volume(ch, data & 0x0F, (data >> 4) & 0x0F);
            }
            6 => {
                let bank0_a = u32::from((data >> 1) & 1) * 0x20000;
                let bank1_a = u32::from((data >> 2) & 1) * 0x20000;
                let bank0_b = u32::from((data >> 3) & 1) * 0x20000;
                let bank1_b = u32::from((data >> 4) & 1) * 0x20000;
                self.k007232[0].chip.set_bank(bank0_a, bank0_b);
                self.k007232[1].chip.set_bank(bank1_a, bank1_b);
            }
            7 => {
                let bank2_a = u32::from(data & 7) * 0x20000;
                let bank2_b = u32::from((data >> 3) & 7) * 0x20000;
                self.k007232[2].chip.set_bank(bank2_a, bank2_b);
            }
            _ => {}
        }
    }
}

struct HotchaseM6809Bus<'a> {
    audio: &'a mut HotchaseM6809Audio,
    sound_latch: u8,
    sound_hs: &'a mut bool,
}

impl M6809Bus for HotchaseM6809Bus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x07FF => self.audio.ram[usize::from(addr)],
            0x1000..=0x100D => {
                let reg = ((addr - 0x1000) as u8) ^ 1;
                self.audio.k007232[0].chip.read(reg, Some(&self.audio.k007232_roms[0]))
            }
            0x2000..=0x200D => {
                let reg = ((addr - 0x2000) as u8) ^ 1;
                self.audio.k007232[1].chip.read(reg, Some(&self.audio.k007232_roms[1]))
            }
            0x3000..=0x300D => {
                let reg = ((addr - 0x3000) as u8) ^ 1;
                self.audio.k007232[2].chip.read(reg, Some(&self.audio.k007232_roms[2]))
            }
            0x6000 => self.sound_latch,
            0x8000..=0xFFFF => self.audio.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x07FF => self.audio.ram[usize::from(addr)] = val,
            0x1000..=0x100D => {
                let reg = ((addr - 0x1000) as u8) ^ 1;
                // SLEV (0x0C) is not connected to volume on Hot Chase; volume is controlled via 0x4000..0x4005.
                if reg != 0x0C {
                    self.audio.k007232[0].chip.write(reg, val, Some(&self.audio.k007232_roms[0]));
                }
            }
            0x2000..=0x200D => {
                let reg = ((addr - 0x2000) as u8) ^ 1;
                if reg != 0x0C {
                    self.audio.k007232[1].chip.write(reg, val, Some(&self.audio.k007232_roms[1]));
                }
            }
            0x3000..=0x300D => {
                let reg = ((addr - 0x3000) as u8) ^ 1;
                if reg != 0x0C {
                    self.audio.k007232[2].chip.write(reg, val, Some(&self.audio.k007232_roms[2]));
                }
            }
            0x4000..=0x4007 => self.audio.sound_control_w(usize::from(addr - 0x4000), val),
            0x7000 => *self.sound_hs = true,
            _ => {}
        }
    }
}

/// Konami *WEC Le Mans 24* / *Hot Chase* arcade board driver.
struct WeclemanDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: M68kCpu,
    sub_cpu: M68kCpu,
    z80_cpu: Z80Cpu,
    m6809_cpu: M6809Cpu,
    shared: WeclemanShared,
    z80_audio: Option<WeclemanZ80Audio>,
    m6809_audio: Option<HotchaseM6809Audio>,

    // Decoded graphics ROMs
    sprite_pixels: Vec<u8>,
    layers_gfx: Option<GfxBank>,
    road_gfx: GfxBank,
    k051316_gfx: [Option<GfxBank>; 2],

    // Reusable per-frame sprite render buffers (zero heap allocs per frame)
    sprite_list: Vec<SpriteEntry>,
    sprite_idx_list: Vec<usize>,
    sprite_count: usize,

    // Video & audio output
    surface: KonamiSurface,
    mixer: AudioMixer,
    audio_out: Vec<i16>,

    // Cycle & racing control state
    main_cycle_accum: f64,
    sub_cycle_accum: f64,
    audio_cycle_accum: f64,
    steer_digital: f32,
    gear_high: bool,
    prev_shift_btn: bool,
}

impl WeclemanDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = WeclemanVariant::from_shortname(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let sub_rom = rom_set.require_region("sub")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let raw_sprites = rom_set.require_region("sprites")?;

        let (sprite_pixels, layers_gfx, road_gfx, k051316_gfx, z80_audio, m6809_audio) =
            match variant {
                WeclemanVariant::Wecleman => {
                    let sprites = unpack_wecleman_sprites(raw_sprites);

                    let mut layers_raw = rom_set.require_region("layers")?.to_vec();
                    bitswap_region(
                        &mut layers_raw,
                        [20, 19, 18, 17, 16, 15, 12, 7, 14, 4, 2, 5, 6, 13, 8, 9, 11, 3, 10, 1, 0],
                    );
                    let mut layers = GfxBank::decode_layout(
                        &layers_raw,
                        8,
                        8,
                        &[0, 0x8000 * 8, 0x8000 * 16],
                        &[0, 7, 6, 5, 4, 3, 2, 1],
                        &[0, 8, 16, 24, 32, 40, 48, 56],
                        64,
                    );
                    // Matches wecleman_v.cpp sky pixel patch on tile 0xACA.
                    if 0xACA * 64 + 7 < layers.pixels.len() {
                        layers.pixels[0xACA * 64 + 7] = 0;
                    }

                    let mut road_raw = rom_set.require_region("road")?.to_vec();
                    bitswap_region(
                        &mut road_raw,
                        [20, 19, 18, 17, 16, 15, 14, 7, 12, 4, 2, 5, 6, 13, 8, 9, 11, 3, 10, 1, 0],
                    );
                    let road = GfxBank::decode_layout(
                        &road_raw,
                        64,
                        1,
                        &[0x4000 * 16, 0x4000 * 8, 0],
                        &WECLEMAN_ROAD_XOFF,
                        &[0],
                        64,
                    );

                    let k007232_1 = rom_set.require_region("k007232_1")?.to_vec();
                    let audio = WeclemanZ80Audio::new(audio_rom, k007232_1);
                    (sprites, Some(layers), road, [None, None], Some(audio), None)
                }
                WeclemanVariant::Hotchase => {
                    let sprites = unpack_hotchase_sprites(raw_sprites);

                    let k1_rom = rom_set.require_region("k051316_1")?;
                    let k2_rom = rom_set.require_region("k051316_2")?;
                    // Hot Chase uses the upper 32 KiB of 763a13 for k051316_2 (lower half is empty).
                    let k2_slice =
                        if k2_rom.len() >= 0x10000 { &k2_rom[0x8000..0x10000] } else { k2_rom };
                    let k1_gfx = GfxBank::decode_k051316(k1_rom, 4);
                    let k2_gfx = GfxBank::decode_k051316(k2_slice, 4);

                    let road_raw = rom_set.require_region("road")?;
                    let road = GfxBank::decode_layout(
                        road_raw,
                        64,
                        1,
                        &[0, 1, 2, 3],
                        &HOTCHASE_ROAD_XOFF,
                        &[0],
                        128,
                    );

                    let k007232_1 = rom_set.require_region("k007232_1")?.to_vec();
                    let k007232_2 = rom_set.require_region("k007232_2")?.to_vec();
                    let k007232_3 = rom_set.require_region("k007232_3")?.to_vec();
                    let audio =
                        HotchaseM6809Audio::new(audio_rom, [k007232_1, k007232_2, k007232_3]);
                    (sprites, None, road, [Some(k1_gfx), Some(k2_gfx)], None, Some(audio))
                }
            };

        let (pal_ram_words, pal_entries, spr_color_offs, work_ram_len, work_ram2_len) =
            match variant {
                WeclemanVariant::Wecleman => (0x800, 2048, 0x40, 0x4000, 0),
                WeclemanVariant::Hotchase => (0x1000, 8192, 0x00, 0x2000, 0x4000),
            };

        let mut k051316_1 = K051316::new(4, 8, -16);
        k051316_1.wrap = true;
        let k051316_2 = K051316::new(4, 8, -16);

        let shared = WeclemanShared {
            variant,
            main_rom,
            sub_rom,
            main_work_ram: vec![0; work_ram_len],
            hotchase_work_ram2: vec![0; work_ram2_len],
            shared_ram: vec![0; 0x4000],
            roadram: vec![0; 0x800],
            sub_work_ram: vec![0; 0x1000],
            sub_vregs: [0; 0x20],
            pageram: vec![0; if variant == WeclemanVariant::Wecleman { 0x2000 } else { 0 }],
            txtram: vec![0; if variant == WeclemanVariant::Wecleman { 0x800 } else { 0 }],
            spriteram: vec![0; 0x800],
            paletteram: vec![0; pal_ram_words],
            palette: KonamiPalette::new(pal_entries, KonamiPalFormat::Xbgr555Be),
            k051316: [k051316_1, k051316_2],
            bgpage: [0; 4],
            fgpage: [0; 4],
            videostatus: 0,
            cloud_blend: BLEND_MAX,
            cloud_ds: 0,
            cloud_visible: false,
            protection_ram: [0; 3],
            prot_state: false,
            blitter_regs: [0; 9],
            in_blitter: false,
            spr_color_offs,
            irqctrl: 0,
            selected_ip: 0,
            main_irq_mask: 0,
            sub_irq_mask: 0,
            sub_irq_dirty: false,
            sub_in_reset: false,
            sub_reset_pending: false,
            sound_in_reset: false,
            sound_reset_pending: false,
            sound_latch: 0,
            sound_irq_pending: false,
            hotchase_sound_hs: false,
            adc_result: 0,
            adc_intr_active: false,
            adc_done_cycle: u64::MAX,
            port_in0: if variant == WeclemanVariant::Wecleman { 0x00 } else { 0xFF },
            dswa: 0xFF,
            dswb: 0xFF,
            accel_val: 0,
            steer_val: 0x80,
        };

        let mut driver = Self {
            desc: rom_set.desc,
            config: *config,
            main_cpu: M68kCpu::new(),
            sub_cpu: M68kCpu::new(),
            z80_cpu: crate::z80::power_on(),
            m6809_cpu: M6809Cpu::new(),
            shared,
            z80_audio,
            m6809_audio,
            sprite_pixels,
            layers_gfx,
            road_gfx,
            k051316_gfx,
            sprite_list: vec![SpriteEntry::default(); NUM_SPRITES],
            sprite_idx_list: vec![0; NUM_SPRITES],
            sprite_count: 0,
            surface: KonamiSurface::new(SCREEN_W as u32, SCREEN_H as u32, 0, 0),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_out: Vec::with_capacity(2048),
            main_cycle_accum: 0.0,
            sub_cycle_accum: 0.0,
            audio_cycle_accum: 0.0,
            steer_digital: 0.0,
            gear_high: false,
            prev_shift_btn: false,
        };
        driver.update_dips();
        driver.reset();
        Ok(driver)
    }

    fn update_dips(&mut self) {
        match self.shared.variant {
            WeclemanVariant::Wecleman => {
                // DSWA ($140015): Coin A & B (0xFF = 1C/1C, low nibble 0x0 = Free Play)
                let mut dswa = 0xFFu8;
                if self.config.free_play {
                    dswa &= 0xF0;
                }
                // DSWB ($140017): km/h (0x01), demo sounds on (bit 5 = 0), difficulty bits 3..4
                let diff = match self.config.difficulty {
                    Difficulty::Default | Difficulty::Easiest | Difficulty::Easy => 0x18,
                    Difficulty::Normal => 0x10,
                    Difficulty::Hard => 0x08,
                    Difficulty::Hardest => 0x00,
                };
                let dswb = (0xDF & !0x18) | diff;
                self.shared.dswa = dswa;
                self.shared.dswb = dswb;
            }
            WeclemanVariant::Hotchase => {
                // DSW2 ($140015, stored in dswa): km/h, motor off, high tech, diff, vib off, potentiometer (0x40), demo on (0x00)
                let diff = match self.config.difficulty {
                    Difficulty::Easiest | Difficulty::Easy => 0x18,
                    Difficulty::Default | Difficulty::Normal => 0x10,
                    Difficulty::Hard => 0x08,
                    Difficulty::Hardest => 0x00,
                };
                let dsw2 = (0x63 & !0x18) | diff;
                // DSW1 ($140017, stored in dswb): Coin A & B (0xFF = 1C/1C, low nibble 0x0 = Free Play)
                let mut dsw1 = 0xFFu8;
                if self.config.free_play {
                    dsw1 &= 0xF0;
                }
                self.shared.dswa = dsw2;
                self.shared.dswb = dsw1;
            }
        }
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let pad0 = input.pads[0];
        let pad1 = input.pads[1];
        let stick_x = input.axes[0][0];
        let l2 = input.triggers[0][0];
        let r2 = input.triggers[0][1];

        // Steering: Left Stick X (analog) OR D-pad Left/Right (smooth auto-centering), centered at 0x80.
        let steer_norm = if stick_x.abs() > 2048 {
            let norm = (f32::from(stick_x) / 32767.0).clamp(-1.0, 1.0);
            self.steer_digital = norm;
            norm
        } else {
            let left = pad0.has(ArcadePad::LEFT);
            let right = pad0.has(ArcadePad::RIGHT);
            if left && !right {
                self.steer_digital = (self.steer_digital - 0.20).max(-1.0);
            } else if right && !left {
                self.steer_digital = (self.steer_digital + 0.20).min(1.0);
            } else if self.steer_digital > 0.0 {
                self.steer_digital = (self.steer_digital - 0.25).max(0.0);
            } else if self.steer_digital < 0.0 {
                self.steer_digital = (self.steer_digital + 0.25).min(0.0);
            }
            self.steer_digital
        };
        let steer_u8 = (128.0 + steer_norm * 127.0).round().clamp(0.0, 255.0) as u8;
        self.shared.steer_val = steer_u8;

        // Accelerator (0x00..=0x80): analog R2 trigger OR digital BTN1 / UP.
        let r2_accel = ((u16::from(r2) * 0x80) / 255) as u8;
        let digital_accel =
            if pad0.has(ArcadePad::BTN1) || pad0.has(ArcadePad::UP) { 0x80 } else { 0x00 };
        self.shared.accel_val = r2_accel.max(digital_accel);

        // Brake: L2 trigger OR digital BTN2 / DOWN.
        let brake_active = l2 > 32 || pad0.has(ArcadePad::BTN2) || pad0.has(ArcadePad::DOWN);

        // Gear Shift toggle on rising edge of BTN3 / BTN4 / BTN5 (L1/R1/Shift).
        let shift_btn =
            pad0.has(ArcadePad::BTN3) || pad0.has(ArcadePad::BTN4) || pad0.has(ArcadePad::BTN5);
        if shift_btn && !self.prev_shift_btn {
            self.gear_high = !self.gear_high;
        }
        self.prev_shift_btn = shift_btn;

        // Assemble active-high bitmask for IN0 ($140011), then invert for Hot Chase (active-low).
        let mut active = 0u8;
        if pad0.has(ArcadePad::COIN) {
            active |= 0x01;
        }
        if pad1.has(ArcadePad::COIN) {
            active |= 0x02;
        }
        if input.service_active || pad0.has(ArcadePad::TEST) {
            active |= 0x04;
        }
        if pad0.has(ArcadePad::SERVICE) {
            active |= 0x08;
        }
        if pad0.has(ArcadePad::START) {
            active |= 0x10;
        }
        if self.gear_high {
            active |= 0x20;
        }
        if brake_active {
            active |= 0x40;
        }

        self.shared.port_in0 = match self.shared.variant {
            WeclemanVariant::Wecleman => active,
            WeclemanVariant::Hotchase => !active,
        };
    }

    fn collect_sprites(&mut self) {
        let gfx_max = self.sprite_pixels.len();
        let (banks, spr_offsx, spr_offsy) = match self.shared.variant {
            WeclemanVariant::Wecleman => (&WECLEMAN_SPR_BANKS, -0xBCi32, 1i32),
            WeclemanVariant::Hotchase => (&HOTCHASE_SPR_BANKS, -0xC0i32, 0i32),
        };

        self.sprite_count = 0;
        for idx in 0..NUM_SPRITES {
            let base = idx * 8;
            let w0 = self.shared.spriteram[base];
            if w0 == 0xFFFF {
                break;
            }

            let y = i32::from(w0 & 0xFF);
            let total_height_raw = i32::from(w0 >> 8) - y;
            if total_height_raw < 1 {
                continue;
            }

            let w1 = self.shared.spriteram[base + 1];
            let x = i32::from(w1 & 0x1FF);
            let bank = usize::from(w1 >> 10);
            if bank == 0x3F {
                continue;
            }

            let w2 = self.shared.spriteram[base + 2];
            let tile_width_blocks = usize::from(w2 & 0xFF);
            if tile_width_blocks < 1 {
                continue;
            }
            let shadow_mode = (w2 & 0x4000) != 0;

            let code = self.shared.spriteram[base + 3];
            let zoom = self.shared.spriteram[base + 4];
            let w7 = self.shared.spriteram[base + 7];
            let pal_base = usize::from(w7 & 0xFF) << 4;

            let mut gfx = (banks[bank] << 15) as isize + ((code & 0x7FFF) as isize);
            let mut flags = 0u8;
            if (code & 0x8000) != 0 {
                flags |= SPRITE_FLIPX;
                gfx += 1 - (tile_width_blocks as isize);
            }
            if (w1 & 0x0200) != 0 {
                flags |= SPRITE_FLIPY;
            }
            if gfx < 0 {
                continue;
            }

            let gfx_offset = (gfx as usize) << 3;
            let tile_width = tile_width_blocks << 3;
            let zoom_y = i32::from(zoom >> 8);
            let denom = 0x80 - zoom_y;
            if denom <= 0 {
                continue;
            }
            let tile_height = ((total_height_raw * 0x80) / denom) as usize;
            if tile_height == 0 {
                continue;
            }
            if gfx_offset.saturating_add(tile_width.saturating_mul(tile_height)) > gfx_max {
                continue;
            }

            let zoom_x = i32::from(zoom & 0xFF);
            let total_width = (tile_width as i32) - ((tile_width as i32) * zoom_x) / 0x80;
            if total_width <= 0 {
                continue;
            }

            let count = self.sprite_count;
            self.sprite_list[count] = SpriteEntry {
                gfx_offset,
                line_offset: tile_width,
                pal_base,
                tile_width,
                tile_height,
                total_width,
                total_height: total_height_raw + 1,
                x: x + spr_offsx,
                y: y + spr_offsy,
                shadow_mode,
                flags,
                pri: i32::from(w7 >> 8),
            };
            self.sprite_idx_list[count] = count;
            self.sprite_count += 1;
        }

        if self.shared.variant == WeclemanVariant::Wecleman && self.sprite_count > 1 {
            // Exact MAME sortsprite order: ascending priority, higher index first on tie.
            let list = &self.sprite_list;
            self.sprite_idx_list[..self.sprite_count]
                .sort_by(|&a, &b| list[a].pri.cmp(&list[b].pri).then_with(|| b.cmp(&a)));
        }
    }

    fn blit_zoom_sprite(&mut self, sprite: SpriteEntry) {
        const PRECISION_X: u32 = 20;
        const PRECISION_Y: u32 = 20;
        const FPY_HALF: i64 = 1 << (PRECISION_Y - 1);

        let clip_min_x = 0i32;
        let clip_max_x = SCREEN_W as i32;
        let clip_min_y = 0i32;
        let clip_max_y = SCREEN_H as i32;

        let (mut x1, mut x2, dx, xcount0) = if (sprite.flags & SPRITE_FLIPX) != 0 {
            let mut left = sprite.x;
            let mut right = left + sprite.total_width;
            let mut xc0 = 0i32;
            if left < clip_min_x {
                left = clip_min_x;
            }
            if right > clip_max_x {
                xc0 = right - clip_max_x;
                right = clip_max_x;
            }
            if left >= right {
                return;
            }
            (right - 1, left - 1, -1i32, xc0)
        } else {
            let mut left = sprite.x;
            let mut right = left + sprite.total_width;
            let mut xc0 = 0i32;
            if left < clip_min_x {
                xc0 = clip_min_x - left;
                left = clip_min_x;
            }
            if right > clip_max_x {
                right = clip_max_x;
            }
            if left >= right {
                return;
            }
            (left, right, 1i32, xc0)
        };

        let (y1, y2, dy, ycount0) = if (sprite.flags & SPRITE_FLIPY) != 0 {
            let mut top = sprite.y;
            let mut bottom = top + sprite.total_height;
            let mut yc0 = 0i32;
            if top < clip_min_y {
                top = clip_min_y;
            }
            if bottom > clip_max_y {
                yc0 = bottom - clip_max_y;
                bottom = clip_max_y;
            }
            if top >= bottom {
                return;
            }
            (bottom - 1, top - 1, -1i32, yc0)
        } else {
            let mut top = sprite.y;
            let mut bottom = top + sprite.total_height;
            let mut yc0 = 0i32;
            if top < clip_min_y {
                yc0 = clip_min_y - top;
                top = clip_min_y;
            }
            if bottom > clip_max_y {
                bottom = clip_max_y;
            }
            if top >= bottom {
                return;
            }
            (top, bottom, 1i32, yc0)
        };

        let src_fdy = ((sprite.tile_height as i64) << PRECISION_Y) / i64::from(sprite.total_height);
        let mut src_f0y = src_fdy * i64::from(ycount0) + FPY_HALF;
        let src_fdx = ((sprite.tile_width as i64) << PRECISION_X) / i64::from(sprite.total_width);
        let src_f0x = src_fdx * i64::from(xcount0);

        if x1 > clip_min_x {
            x1 -= dx;
            x2 -= dx;
        }

        let is_wecleman = self.shared.variant == WeclemanVariant::Wecleman;
        let palette = &self.shared.palette;
        let pal_rgba = palette.rgba.as_slice();
        let pal_len = pal_rgba.len();
        let pal_pow2 = pal_len > 0 && pal_len.is_power_of_two();
        let pal_mask = pal_len.wrapping_sub(1);
        let (fb_pixels, _) = self.surface.fb.rgba_mut().as_chunks_mut::<4>();
        let shadowed = &mut self.surface.shadowed;
        let sprite_pixels = &self.sprite_pixels;
        let pal_base = sprite.pal_base;

        let mut sy = y1;
        if !sprite.shadow_mode {
            while sy != y2 {
                let row_idx = (src_f0y >> PRECISION_Y) as usize;
                if (sy as u32) < (SCREEN_H as u32) && row_idx < sprite.tile_height {
                    let row_base = sprite.gfx_offset + row_idx * sprite.line_offset;
                    let dst_row = (sy as usize) * SCREEN_W;
                    let mut src_fpx = src_f0x;
                    let mut sx = x1;
                    while sx != x2 {
                        let col_idx = (src_fpx >> PRECISION_X) as usize;
                        if col_idx >= sprite.tile_width {
                            break;
                        }
                        let pix = sprite_pixels[row_base + col_idx];
                        if (pix & 0x80) != 0 {
                            break;
                        }
                        if pix != 0 && (sx as u32) < (SCREEN_W as u32) {
                            let px_idx = dst_row + (sx as usize);
                            let idx = pal_base + usize::from(pix);
                            fb_pixels[px_idx] =
                                if pal_pow2 { pal_rgba[idx & pal_mask] } else { palette.get(idx) };
                            shadowed[px_idx] = 0;
                        }
                        src_fpx += src_fdx;
                        sx += dx;
                    }
                }
                src_f0y += src_fdy;
                sy += dy;
            }
        } else {
            while sy != y2 {
                let row_idx = (src_f0y >> PRECISION_Y) as usize;
                if (sy as u32) < (SCREEN_H as u32) && row_idx < sprite.tile_height {
                    let row_base = sprite.gfx_offset + row_idx * sprite.line_offset;
                    let dst_row = (sy as usize) * SCREEN_W;
                    let mut src_fpx = src_f0x;
                    let mut sx = x1;
                    while sx != x2 {
                        let col_idx = (src_fpx >> PRECISION_X) as usize;
                        if col_idx >= sprite.tile_width {
                            break;
                        }
                        let pix = sprite_pixels[row_base + col_idx];
                        if (pix & 0x80) != 0 {
                            break;
                        }
                        if pix != 0 && (sx as u32) < (SCREEN_W as u32) {
                            let px_idx = dst_row + (sx as usize);
                            if pix == 0x0A {
                                let px = &mut fb_pixels[px_idx];
                                if is_wecleman {
                                    px[0] = (px[0] >> 1) & 0x7F;
                                    px[1] = (px[1] >> 1) & 0x7F;
                                    px[2] = (px[2] >> 1) & 0x7F;
                                } else if shadowed[px_idx] == 0
                                    && (px[0] != 0 || px[1] != 0 || px[2] != 0)
                                {
                                    shadowed[px_idx] = 1;
                                    px[0] >>= 2;
                                    px[1] >>= 2;
                                    px[2] >>= 2;
                                }
                            } else {
                                let idx = pal_base + usize::from(pix);
                                fb_pixels[px_idx] = if pal_pow2 {
                                    pal_rgba[idx & pal_mask]
                                } else {
                                    palette.get(idx)
                                };
                                shadowed[px_idx] = 0;
                            }
                        }
                        src_fpx += src_fdx;
                        sx += dx;
                    }
                }
                src_f0y += src_fdy;
                sy += dy;
            }
        }
    }

    fn draw_sprites(&mut self) {
        for i in 0..self.sprite_count {
            let idx = if self.shared.variant == WeclemanVariant::Wecleman {
                self.sprite_idx_list[i]
            } else {
                i
            };
            let sprite = self.sprite_list[idx];
            self.blit_zoom_sprite(sprite);
        }
    }

    fn draw_wecleman_road(&mut self, priority: u16) {
        let (fb_pixels, _) = self.surface.fb.rgba_mut().as_chunks_mut::<4>();
        if priority == 0x02 {
            // Sky lines
            for sy in 0..SCREEN_H {
                let road = self.shared.roadram[sy];
                if (road >> 8) != 0x02 {
                    continue;
                }
                let pal_idx = usize::from(self.shared.roadram[sy + 512] & 0x0F) + 0x7F0;
                let rgba = self.shared.palette.get(pal_idx);
                let row_off = sy * SCREEN_W;
                fb_pixels[row_off..row_off + SCREEN_W].fill(rgba);
            }
        } else if priority == 0x04 {
            // Road + raised mid/top curbs
            let mut road_rgb: [Option<[u8; 4]>; 48] = [None; 48];
            for (slot, &col) in road_rgb.iter_mut().zip(WECLEMAN_ROAD_COLOR.iter()) {
                *slot =
                    if col != 0 { Some(self.shared.palette.get(usize::from(col))) } else { None };
            }

            for sy in 0..SCREEN_H {
                let road_raw = self.shared.roadram[sy];
                if (road_raw >> 8) != 0x04 {
                    continue;
                }
                let road = usize::from(road_raw & 0xFF);
                let src_base = (road << 3) * 64;
                if src_base + 512 > self.road_gfx.pixels.len() {
                    continue;
                }
                let src_line = &self.road_gfx.pixels[src_base..src_base + 512];
                let mdy = (road * 5) >> 8;
                let tdy = (road * 7) >> 8;
                let scrollx_base = i32::from(self.shared.roadram[sy + 256]) + (0x18 - 0xE00);
                let pal_bank = usize::from((self.shared.roadram[sy + 512] << 3) & 8);
                let fallback = road_rgb[pal_bank + 7].unwrap_or([0, 0, 0, 0xFF]);
                let row_off = sy * SCREEN_W;

                for sx in 0..SCREEN_W {
                    let scrollx = scrollx_base + (sx as i32);
                    if (scrollx as u32) < 512 {
                        let pix = usize::from(src_line[scrollx as usize] & 7);
                        let main_col = road_rgb[pal_bank + pix].unwrap_or([0, 0, 0, 0xFF]);
                        fb_pixels[row_off + sx] = main_col;

                        if sy >= mdy
                            && let Some(curb) = road_rgb[pal_bank + pix + 16]
                        {
                            fb_pixels[(sy - mdy) * SCREEN_W + sx] = curb;
                        }
                        if sy >= tdy
                            && let Some(curb) = road_rgb[pal_bank + pix + 32]
                        {
                            fb_pixels[(sy - tdy) * SCREEN_W + sx] = curb;
                        }
                    } else {
                        fb_pixels[row_off + sx] = fallback;
                    }
                }
            }
        }
    }

    fn draw_wecleman_scroll_layer(&mut self, is_fg: bool) {
        let Some(ref gfx) = self.layers_gfx else {
            return;
        };
        let pages = if is_fg { self.shared.fgpage } else { self.shared.bgpage };
        let base_y =
            i32::from(self.shared.txtram[if is_fg { 0x0F24 >> 1 } else { 0x0F26 >> 1 }] & 511);
        let row_scroll_base = if is_fg { 0x0F80 } else { 0x0F82 };
        let pageram = &self.shared.pageram;
        let palette = &self.shared.palette;
        let pal_rgba = palette.rgba.as_slice();
        let pal_len = pal_rgba.len();
        let pal_pow2 = pal_len > 0 && pal_len.is_power_of_two();
        let pal_mask = pal_len.wrapping_sub(1);
        let (fb_pixels, _) = self.surface.fb.rgba_mut().as_chunks_mut::<4>();

        for sy in 0..SCREEN_H {
            let strip = sy >> 3;
            let scroll_x = i32::from(self.shared.txtram[(row_scroll_base + strip * 4) >> 1]) + 0xB0;
            let tm_y = ((sy as i32) + base_y) & 511;
            let ty = (tm_y >> 3) as usize;
            let inner_y = (tm_y & 7) as usize;
            let page_row = (ty >> 5) << 1;
            let local_row = (ty & 31) << 6;
            let dst_row = &mut fb_pixels[sy * SCREEN_W..(sy + 1) * SCREEN_W];

            let mut sx = 0usize;
            while sx < SCREEN_W {
                let tm_x = ((sx as i32) + scroll_x) & 1023;
                let tx = (tm_x >> 3) as usize;
                let inner_x = (tm_x & 7) as usize;
                let span = (8 - inner_x).min(SCREEN_W - sx);
                let page = pages[(tx >> 6) + page_row] as usize;
                let mut code = pageram[(tx & 63) + local_row + (page << 11)];
                if is_fg && (code == 0 || code == 0xFFFF) {
                    code = 0x20;
                }
                let tile = gfx.tile(usize::from(code & 0x0FFF));
                if tile.len() < 64 {
                    sx += span;
                    continue;
                }
                let pal_base = usize::from(((code >> 5) & 0x78) + (code >> 12)) * 8;
                let src = &tile[inner_y * 8 + inner_x..inner_y * 8 + inner_x + span];
                let dst = &mut dst_row[sx..sx + span];
                if pal_pow2 {
                    for (out, &pen) in dst.iter_mut().zip(src) {
                        if pen != 0 {
                            *out = pal_rgba[(pal_base + usize::from(pen)) & pal_mask];
                        }
                    }
                } else {
                    for (out, &pen) in dst.iter_mut().zip(src) {
                        if pen != 0 {
                            *out = palette.get(pal_base + usize::from(pen));
                        }
                    }
                }
                sx += span;
            }
        }
    }

    fn draw_wecleman_cloud(&mut self, cloud_sx: i32, cloud_sy: i32, alpha: i32) {
        if alpha > 0x1F {
            return;
        }
        let Some(ref gfx) = self.layers_gfx else {
            return;
        };
        let scrollx = cloud_sx & 511;
        let scrolly = cloud_sy & 255;
        let tmskipx = (scrollx >> 3) as usize;
        let dx = -(scrollx & 7) + 8;
        let tmskipy = (scrolly >> 3) as usize;
        let dy = -(scrolly & 7);
        let fb = self.surface.fb.rgba_mut();

        for i in 0..20usize {
            let row_base = 0x1800 + (((tmskipy + i) & 31) << 6);
            for j in 0..41usize {
                let tiledata = self.shared.pageram[row_base + ((tmskipx + j) & 63)];
                let tile = gfx.tile(usize::from(tiledata & 0x0FFF));
                if tile.len() < 64 {
                    continue;
                }
                let color = usize::from(((tiledata >> 5) & 0x78) + (tiledata >> 12));
                let pal_base = color * 8;
                let base_x = dx + (j as i32) * 8;
                let base_y = dy + (i as i32) * 8;

                for ty in 0..8usize {
                    let sy = base_y + (ty as i32);
                    if !(0..SCREEN_H as i32).contains(&sy) {
                        continue;
                    }
                    let row_off = (sy as usize) * SCREEN_W;
                    for tx in 0..8usize {
                        let sx = base_x + (tx as i32);
                        if !(0..SCREEN_W as i32).contains(&sx) {
                            continue;
                        }
                        let pen = tile[ty * 8 + tx];
                        let src = self.shared.palette.get(pal_base + usize::from(pen));
                        let off = (row_off + (sx as usize)) * 4;
                        if alpha > 0 {
                            let a = alpha as u16;
                            let inv = 32 - a;
                            fb[off] =
                                ((u16::from(src[0]) * inv + u16::from(fb[off]) * a) >> 5) as u8;
                            fb[off + 1] =
                                ((u16::from(src[1]) * inv + u16::from(fb[off + 1]) * a) >> 5) as u8;
                            fb[off + 2] =
                                ((u16::from(src[2]) * inv + u16::from(fb[off + 2]) * a) >> 5) as u8;
                        } else {
                            fb[off..off + 4].copy_from_slice(&src);
                        }
                    }
                }
            }
        }
    }

    fn draw_wecleman_text(&mut self) {
        let Some(ref gfx) = self.layers_gfx else {
            return;
        };
        let txtram = &self.shared.txtram;
        let palette = &self.shared.palette;
        let pal_rgba = palette.rgba.as_slice();
        let pal_len = pal_rgba.len();
        let pal_pow2 = pal_len > 0 && pal_len.is_power_of_two();
        let pal_mask = pal_len.wrapping_sub(1);
        let (fb_pixels, _) = self.surface.fb.rgba_mut().as_chunks_mut::<4>();

        for sy in 0..SCREEN_H {
            let ty = sy >> 3;
            let inner_y = sy & 7;
            let row_txt = ty << 6;
            let dst_row = &mut fb_pixels[sy * SCREEN_W..(sy + 1) * SCREEN_W];

            let mut sx = 0usize;
            while sx < SCREEN_W {
                let tm_x = (sx + 176) & 511;
                let tx = tm_x >> 3;
                let inner_x = tm_x & 7;
                let span = (8 - inner_x).min(SCREEN_W - sx);
                let code = txtram[row_txt | tx];
                let tile = gfx.tile(usize::from(code & 0x0FFF));
                if tile.len() < 64 {
                    sx += span;
                    continue;
                }
                let pal_base = usize::from(((code >> 5) & 0x78) + (code >> 12)) * 8;
                let src = &tile[inner_y * 8 + inner_x..inner_y * 8 + inner_x + span];
                let dst = &mut dst_row[sx..sx + span];
                if pal_pow2 {
                    for (out, &pen) in dst.iter_mut().zip(src) {
                        if pen != 0 {
                            *out = pal_rgba[(pal_base + usize::from(pen)) & pal_mask];
                        }
                    }
                } else {
                    for (out, &pen) in dst.iter_mut().zip(src) {
                        if pen != 0 {
                            *out = palette.get(pal_base + usize::from(pen));
                        }
                    }
                }
                sx += span;
            }
        }
    }

    fn draw_hotchase_road(&mut self) {
        let roadram = &self.shared.roadram;
        let palette = &self.shared.palette;
        let road_gfx = &self.road_gfx;
        let (fb_pixels, _) = self.surface.fb.rgba_mut().as_chunks_mut::<4>();

        for sy in 0..SCREEN_H {
            let code = (u32::from(roadram[sy * 2]) << 16) | u32::from(roadram[sy * 2 + 1]);
            let pal_base = 0x700 + ((((code >> 20) & 0x0F) as usize) << 4);
            let scrollx = (((code & 0x0007_FC00) >> 10) * 2) as i32;
            let tile_base = ((code & 0x1FF) as usize) * 16;
            let dst_row = &mut fb_pixels[sy * SCREEN_W..(sy + 1) * SCREEN_W];
            let pal16 = palette.bank16(pal_base);

            for step in 0..16usize {
                let sx_base = ((((step * 64) as i32).wrapping_sub(scrollx)) & 0x3FF) - (384 - 32);
                let tx0 = (-sx_base).max(0) as usize;
                let tx1 = ((SCREEN_W as i32) - sx_base).clamp(0, 64) as usize;
                if tx0 >= tx1 {
                    continue;
                }
                let tile = road_gfx.tile(tile_base + step);
                if tile.len() < 64 {
                    continue;
                }
                let dst_x0 = (sx_base + (tx0 as i32)) as usize;
                let count = tx1 - tx0;
                let src = &tile[tx0..tx1];
                let dst = &mut dst_row[dst_x0..dst_x0 + count];
                if let Some(p16) = pal16 {
                    for (out, &pen) in dst.iter_mut().zip(src) {
                        if pen != 0 {
                            *out = p16[usize::from(pen) & 0x0F];
                        }
                    }
                } else {
                    for (out, &pen) in dst.iter_mut().zip(src) {
                        if pen != 0 {
                            *out = palette.get(pal_base + usize::from(pen));
                        }
                    }
                }
            }
        }
    }

    fn render_wecleman(&mut self) {
        let video_on = (self.shared.irqctrl & 0x40) != 0;
        let bg_y = i32::from(self.shared.txtram[0x0F26 >> 1] & 511);
        let cloud_sx = i32::from(self.shared.txtram[0x0FEE >> 1]) + 0xB0;

        // Matches wecleman_v.cpp ranking screen palette patch.
        self.shared.palette.rgba[0x27] = self.shared.palette.rgba[0x24];

        self.collect_sprites();
        self.surface.clear([0, 0, 0, 0xFF]);

        if video_on {
            self.draw_wecleman_road(0x02);
            self.draw_wecleman_scroll_layer(false);
        }

        if self.shared.cloud_visible {
            let c205 = self.shared.palette.rgba[0x205];
            self.shared.palette.rgba[0x000] = c205;
            self.shared.palette.rgba[0x040] = c205;
            self.shared.palette.rgba[0x200] = c205;
            if video_on {
                self.draw_wecleman_cloud(cloud_sx, bg_y, self.shared.cloud_blend / BLEND_STEPS);
            }
            self.shared.cloud_blend += self.shared.cloud_ds;
            if self.shared.cloud_blend < BLEND_MIN {
                self.shared.cloud_blend = BLEND_MIN;
                self.shared.cloud_ds = 0;
                self.shared.videostatus |= 1;
            } else if self.shared.cloud_blend > BLEND_MAX {
                self.shared.cloud_blend = BLEND_MAX;
                self.shared.cloud_ds = 0;
                self.shared.cloud_visible = false;
            }
        }

        if video_on {
            self.draw_wecleman_scroll_layer(true);
            self.draw_wecleman_road(0x04);
            self.draw_sprites();
            self.draw_wecleman_text();
        }
    }

    fn render_hotchase(&mut self) {
        let video_on = (self.shared.irqctrl & 0x40) != 0;
        self.collect_sprites();
        self.surface.clear([0, 0, 0, 0xFF]);

        if video_on {
            if let Some(ref bg_gfx) = self.k051316_gfx[0] {
                self.shared.k051316[0].zoom_draw(
                    &mut self.surface,
                    bg_gfx,
                    &self.shared.palette,
                    false,
                    0,
                    0xFF,
                    |code, color| {
                        let final_code = code | (usize::from(color & 0x03) << 8);
                        let pal_base = usize::from((color & 0xFC) >> 2) * 16;
                        (final_code, pal_base)
                    },
                );
            }
            self.draw_hotchase_road();
            self.draw_sprites();
            if let Some(ref fg_gfx) = self.k051316_gfx[1] {
                self.shared.k051316[1].zoom_draw(
                    &mut self.surface,
                    fg_gfx,
                    &self.shared.palette,
                    false,
                    0,
                    0xFF,
                    |code, color| {
                        let pal_idx = (usize::from(color & 0x3F) << 1) | ((code & 0x80) >> 7);
                        (code, pal_idx * 16)
                    },
                );
            }
        }
    }
}

impl ArcadeDriver for WeclemanDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.shared.variant {
            WeclemanVariant::Wecleman => {
                "Konami WEC Le Mans 24: 2x MC68000 @ 10 MHz + Z80 + YM2151 + K007232 + K007452 (320x224)"
                    .to_owned()
            }
            WeclemanVariant::Hotchase => {
                "Konami Hot Chase: 2x MC68000 @ 10 MHz + MC6809E + 3x K007232 + 2x K051316 (320x224)"
                    .to_owned()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        if let Some(ref mut a) = self.z80_audio {
            a.begin_frame(render_audio);
        }
        if let Some(ref mut a) = self.m6809_audio {
            a.begin_frame();
        }
        let audio_frames = frame_audio_samples(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        if render_audio {
            self.mixer.begin_frame(audio_frames);
        }

        let total_slices = TOTAL_SCANLINES * SUB_SLICES_PER_LINE;
        let main_frame_cycles = scale_cycles(
            (M68K_CLOCK_HZ / REFRESH_HZ).round() as u64,
            self.config.cpu_speed_percent,
        ) as f64;
        let main_per_slice = main_frame_cycles / (total_slices as f64);
        let sub_per_slice = main_per_slice;

        let z80_per_line = (Z80_CLOCK_HZ / REFRESH_HZ) / (TOTAL_SCANLINES as f64);
        let m6809_per_line = (M6809_CLOCK_HZ / REFRESH_HZ) / (TOTAL_SCANLINES as f64);
        let k007232_per_line =
            (f64::from(SOUND_CHIP_CLOCK_HZ) / REFRESH_HZ) / (TOTAL_SCANLINES as f64);
        let firq_period = M6809_CLOCK_HZ / HOTCHASE_FIRQ_HZ;

        for scanline in 0..TOTAL_SCANLINES {
            // Scanline interrupt triggers matching MAME wecleman_scanline / hotchase_scanline.
            match self.shared.variant {
                WeclemanVariant::Wecleman => {
                    if scanline == 232 {
                        self.shared.main_irq_mask |= 1 << 4;
                        self.main_cpu.invalidate_irq_cache();
                    } else if scanline.is_multiple_of(64) {
                        self.shared.main_irq_mask |= 1 << 5;
                        self.main_cpu.invalidate_irq_cache();
                    }
                }
                WeclemanVariant::Hotchase => {
                    if scanline == 224 {
                        self.shared.main_irq_mask |= 1 << 4;
                        self.main_cpu.invalidate_irq_cache();
                    }
                }
            }

            for _ in 0..SUB_SLICES_PER_LINE {
                // Step Main MC68000
                self.main_cycle_accum += main_per_slice;
                let main_step = self.main_cycle_accum.floor() as u64;
                if main_step > 0 {
                    self.main_cycle_accum -= main_step as f64;
                    let target = self.main_cpu.cycles().wrapping_add(main_step);
                    let mut bus = WeclemanMainBus { shared: &mut self.shared };
                    self.main_cpu.run(&mut bus, target);
                }

                // Handle deferred Sub/Sound CPU reset releases from irqctrl_w
                if self.shared.sub_reset_pending {
                    self.shared.sub_reset_pending = false;
                    self.shared.sub_irq_mask = 0;
                    let mut bus = WeclemanSubBus { shared: &mut self.shared };
                    self.sub_cpu.reset(&mut bus);
                }
                if self.shared.sub_irq_dirty {
                    self.shared.sub_irq_dirty = false;
                    self.sub_cpu.invalidate_irq_cache();
                }

                if self.shared.sound_reset_pending {
                    self.shared.sound_reset_pending = false;
                    self.shared.sound_irq_pending = false;
                    match self.shared.variant {
                        WeclemanVariant::Wecleman => {
                            self.z80_cpu.reset();
                            if let Some(ref mut a) = self.z80_audio {
                                a.last_sync_cycle = self.z80_cpu.cycles();
                            }
                        }
                        WeclemanVariant::Hotchase => {
                            if let Some(ref mut a) = self.m6809_audio {
                                a.firq_pending = false;
                                let latch = self.shared.sound_latch;
                                let mut bus = HotchaseM6809Bus {
                                    audio: a,
                                    sound_latch: latch,
                                    sound_hs: &mut self.shared.hotchase_sound_hs,
                                };
                                self.m6809_cpu.reset(&mut bus);
                            }
                        }
                    }
                }

                // Step Sub MC68000 (when not held in reset)
                self.sub_cycle_accum += sub_per_slice;
                let sub_step = self.sub_cycle_accum.floor() as u64;
                if sub_step > 0 {
                    self.sub_cycle_accum -= sub_step as f64;
                    if !self.shared.sub_in_reset {
                        let target = self.sub_cpu.cycles().wrapping_add(sub_step);
                        let mut bus = WeclemanSubBus { shared: &mut self.shared };
                        self.sub_cpu.run(&mut bus, target);
                    }
                }
            }

            // Step audio CPU + sound chips once per scanline
            match self.shared.variant {
                WeclemanVariant::Wecleman => {
                    self.audio_cycle_accum += z80_per_line;
                    let audio_step = self.audio_cycle_accum.floor() as u64;
                    if audio_step > 0 {
                        self.audio_cycle_accum -= audio_step as f64;
                        if let Some(ref mut a) = self.z80_audio {
                            if !self.shared.sound_in_reset {
                                let target = self.z80_cpu.cycles().wrapping_add(audio_step);
                                let latch = self.shared.sound_latch;
                                let mut bus = WeclemanZ80Bus {
                                    audio: a,
                                    sound_latch: latch,
                                    irq_pending: &mut self.shared.sound_irq_pending,
                                };
                                self.z80_cpu.run(&mut bus, target);
                                a.sync_to(self.z80_cpu.cycles());
                            } else {
                                a.ym2151.advance(audio_step as f64, render_audio);
                                a.k007232.advance(audio_step as f64, &a.k007232_rom, render_audio);
                            }
                        }
                    }
                }
                WeclemanVariant::Hotchase => {
                    if let Some(ref mut a) = self.m6809_audio {
                        if !self.shared.sound_in_reset {
                            self.audio_cycle_accum += m6809_per_line;
                            let latch = self.shared.sound_latch;
                            while self.audio_cycle_accum >= 1.0 {
                                if a.firq_accum >= firq_period {
                                    a.firq_accum -= firq_period;
                                    a.firq_pending = true;
                                }

                                // Emulate MAME HOLD_LINE for FIRQ and IRQ on MC6809E.
                                let waiting = self.m6809_cpu.is_waiting();
                                let firq_take =
                                    a.firq_pending && (self.m6809_cpu.cc & m6809_cc::F) == 0;
                                let irq_take = !firq_take
                                    && self.shared.sound_irq_pending
                                    && (self.m6809_cpu.cc & m6809_cc::I) == 0;

                                self.m6809_cpu.set_firq(firq_take || (waiting && a.firq_pending));
                                self.m6809_cpu.set_irq(
                                    irq_take || (waiting && self.shared.sound_irq_pending),
                                );

                                let cyc = {
                                    let mut bus = HotchaseM6809Bus {
                                        audio: a,
                                        sound_latch: latch,
                                        sound_hs: &mut self.shared.hotchase_sound_hs,
                                    };
                                    self.m6809_cpu.step(&mut bus)
                                };

                                if firq_take {
                                    a.firq_pending = false;
                                }
                                if irq_take {
                                    self.shared.sound_irq_pending = false;
                                }
                                self.m6809_cpu.set_firq(false);
                                self.m6809_cpu.set_irq(false);

                                self.audio_cycle_accum -= f64::from(cyc);
                                a.firq_accum += f64::from(cyc);
                            }
                        }
                        a.advance_chips(k007232_per_line, render_audio);
                    }
                }
            }
        }

        if render_video {
            match self.shared.variant {
                WeclemanVariant::Wecleman => self.render_wecleman(),
                WeclemanVariant::Hotchase => self.render_hotchase(),
            }
        }

        if render_audio {
            if let Some(ref a) = self.z80_audio {
                a.ym2151.mix_into(&mut self.mixer, 175);
                a.k007232.mix_into(&mut self.mixer, 96);
            }
            if let Some(ref a) = self.m6809_audio {
                for chip in &a.k007232 {
                    chip.mix_into(&mut self.mixer, 96);
                }
            }
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }
    }

    fn reset(&mut self) {
        self.shared.reset();
        {
            let mut bus = WeclemanMainBus { shared: &mut self.shared };
            self.main_cpu.reset(&mut bus);
        }
        {
            let mut bus = WeclemanSubBus { shared: &mut self.shared };
            self.sub_cpu.reset(&mut bus);
        }
        match self.shared.variant {
            WeclemanVariant::Wecleman => {
                self.z80_cpu.reset();
                if let Some(ref mut a) = self.z80_audio {
                    a.reset(self.z80_cpu.cycles());
                }
            }
            WeclemanVariant::Hotchase => {
                if let Some(ref mut a) = self.m6809_audio {
                    a.reset();
                    let mut bus = HotchaseM6809Bus {
                        audio: a,
                        sound_latch: 0,
                        sound_hs: &mut self.shared.hotchase_sound_hs,
                    };
                    self.m6809_cpu.reset(&mut bus);
                }
            }
        }
        self.mixer.reset();
        self.audio_out.clear();
        self.main_cycle_accum = 0.0;
        self.sub_cycle_accum = 0.0;
        self.audio_cycle_accum = 0.0;
        self.steer_digital = 0.0;
        self.gear_high = false;
        self.prev_shift_btn = false;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio_out
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.update_dips();
    }

    fn fast_boot_frames(&self) -> usize {
        match self.shared.variant {
            WeclemanVariant::Hotchase => 900,
            WeclemanVariant::Wecleman => 240,
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"WECL", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            match self.shared.variant {
                WeclemanVariant::Wecleman => self.z80_cpu.state(io),
                WeclemanVariant::Hotchase => self.m6809_cpu.state(io),
            }

            io.bytes(&mut self.shared.main_work_ram);
            io.bytes(&mut self.shared.hotchase_work_ram2);
            io.bytes(&mut self.shared.shared_ram);
            state_u16_slice(io, &mut self.shared.roadram);
            io.bytes(&mut self.shared.sub_work_ram);
            io.bytes(&mut self.shared.sub_vregs);

            state_u16_slice(io, &mut self.shared.pageram);
            state_u16_slice(io, &mut self.shared.txtram);
            state_u16_slice(io, &mut self.shared.spriteram);
            state_u16_slice(io, &mut self.shared.paletteram);
            self.shared.k051316[0].state(io);
            self.shared.k051316[1].state(io);

            state_i32_slice(io, &mut self.shared.bgpage);
            state_i32_slice(io, &mut self.shared.fgpage);
            self.shared.videostatus.state(io);
            self.shared.cloud_blend.state(io);
            self.shared.cloud_ds.state(io);
            self.shared.cloud_visible.state(io);
            state_u16_slice(io, &mut self.shared.protection_ram);
            self.shared.prot_state.state(io);
            state_u16_slice(io, &mut self.shared.blitter_regs);

            self.shared.irqctrl.state(io);
            self.shared.selected_ip.state(io);
            self.shared.main_irq_mask.state(io);
            self.shared.sub_irq_mask.state(io);
            self.shared.sub_in_reset.state(io);
            self.shared.sub_reset_pending.state(io);
            self.shared.sound_in_reset.state(io);
            self.shared.sound_reset_pending.state(io);

            self.shared.sound_latch.state(io);
            self.shared.sound_irq_pending.state(io);
            self.shared.hotchase_sound_hs.state(io);

            self.shared.adc_result.state(io);
            self.shared.adc_intr_active.state(io);
            self.shared.adc_done_cycle.state(io);

            if let Some(ref mut a) = self.z80_audio {
                io.bytes(&mut a.ram);
                a.ym2151.state(io);
                a.k007232.state(io);
                a.k007452.state(io);
                a.last_sync_cycle.state(io);
            }
            if let Some(ref mut a) = self.m6809_audio {
                io.bytes(&mut a.ram);
                for chip in &mut a.k007232 {
                    chip.state(io);
                }
                a.firq_pending.state(io);
                a.firq_accum.state(io);
            }

            self.mixer.state(io);
            self.main_cycle_accum.state(io);
            self.sub_cycle_accum.state(io);
            self.audio_cycle_accum.state(io);
            self.steer_digital.state(io);
            self.gear_high.state(io);
            self.prev_shift_btn.state(io);

            if io.loading() {
                self.shared.rebuild_palette();
                self.main_cpu.invalidate_irq_cache();
                self.sub_cpu.invalidate_irq_cache();
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.main_work_ram)
    }
}

/// Constructs a Konami *WEC Le Mans 24* / *Hot Chase* arcade board driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(WeclemanDriver::new(rom_set, config)?))
}
