//! Jaleco Exerion hardware driver (`exerion`, `exeriont`, `exerionb`, `exerionb2`,
//! `exerionba`, `irion`).
//!
//! Hardware architecture derived from audited MAME `mame0289` `src/mame/jaleco/exerion.cpp`
//! (BSD-3-Clause; Aaron Giles):
//! - Main CPU: Z80 at 3.328 MHz (`19.968 MHz / 6`)
//! - Sub CPU (raster background controller): Z80 at 3.328 MHz (absent on `irion`)
//! - Audio: 2x AY-3-8910 at 1.664 MHz (`19.968 MHz / 12`)
//! - Video: 320x224 (`ROT90`, ~61.32 Hz), 4-layer hardware parallax background with per-scanline
//!   latches and mixer PROM, 16x16 / 32x32 sprites, 8x8 foreground text layer, resistor PROM palette.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    AyRunner, DecodedGfx, GfxLayout, frame_audio_samples, put_pixel, read_pad_with_stick,
    scale_cycles,
};

/// Driver identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "exerion";

const MASTER_CLOCK_HZ: u64 = 19_968_000;
const CPU_CLOCK_HZ: u64 = MASTER_CLOCK_HZ / 6; // 3_328_000 Hz
const AY_CLOCK_HZ: u64 = MASTER_CLOCK_HZ / 12; // 1_664_000 Hz
const HTOTAL: u32 = 424;
const VTOTAL: u32 = 256;
const VIS_MIN_X: i32 = 96;
const VIS_MIN_Y: i32 = 16;
const VIS_W: u32 = 320;
const VIS_H: u32 = 224;
const CYCLES_PER_LINE: u64 = (HTOTAL as u64) / 2; // 212 Z80 cycles per scanline

/// Hardware variant differences across Exerion sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    Standard,
    ExerionB,
    Irion,
}

impl Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "exerionb" => Self::ExerionB,
            "irion" => Self::Irion,
            _ => Self::Standard,
        }
    }
}

/// Exerion arcade board state.
pub struct ExerionDriver {
    desc: &'static RomSetDesc,
    variant: Variant,
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    bg_mixer_prom: [u8; 0x100],
    palette_rgb: [[u8; 4]; 32],
    pen_indirect: [u8; 0x300],
    fg_gfx: DecodedGfx,
    spr_gfx: DecodedGfx,
    bg_gfx: [Vec<u16>; 4],

    main_cpu: Z80Cpu,
    sub_cpu: Z80Cpu,
    main_ram: [u8; 0x800],
    videoram: [u8; 0x800],
    spriteram: [u8; 0x80],
    extra_ram: [u8; 0x380],
    sub_ram: [u8; 0x800],

    soundlatch: u8,
    cocktail_flip: u8,
    char_palette: u8,
    sprite_palette: u8,
    char_bank: u8,
    bg_latches: [u8; 13],
    bg_line_latches: [[u8; 13]; VIS_H as usize],
    porta: u8,
    portb: u8,
    prev_coin: bool,
    cpu_speed_percent: u32,
    main_cycle_carry: u64,
    sub_cycle_carry: u64,
    audio_frac: u64,

    ay1: AyRunner,
    ay2: AyRunner,
    mixer: AudioMixer,
    fb: Framebuffer,
}

/// Constructs an [`ExerionDriver`] from a loaded ROM set and configuration.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let variant = Variant::from_shortname(rom_set.desc.shortname);

    let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
    if main_rom.len() < 0x6000 {
        main_rom.resize(0x6000, 0xFF);
    }
    if matches!(variant, Variant::ExerionB | Variant::Irion) {
        for b in &mut main_rom[..0x6000] {
            *b = (*b & 0xF9) | ((*b & 2) << 1) | ((*b & 4) >> 1);
        }
    }

    let sub_rom = rom_set.region("subcpu").map_or_else(|| vec![0xFF; 0x2000], ToOwned::to_owned);

    // Unscramble fgchars: n8-n4 v2-v0 n3-n0 h2 -> n8-n0 v2-v0 h2
    let raw_fg = rom_set.require_region("fgchars")?;
    let mut fg_rom = vec![0u8; raw_fg.len()];
    for (oldaddr, &byte) in raw_fg.iter().enumerate() {
        let newaddr = (oldaddr & 0x1F00)
            | ((oldaddr << 3) & 0x00F0)
            | ((oldaddr >> 4) & 0x000E)
            | (oldaddr & 0x0001);
        if newaddr < fg_rom.len() {
            fg_rom[newaddr] = byte;
        }
    }

    // Unscramble sprites: n9 n8 n3 n7-n4 v3-v0 n2-n0 h3-h2 -> n9-n0 v3-v0 h3-h2
    let raw_spr = rom_set.require_region("sprites")?;
    let mut spr_rom = vec![0u8; raw_spr.len()];
    for (oldaddr, &byte) in raw_spr.iter().enumerate() {
        let newaddr = ((oldaddr << 1) & 0x3C00)
            | ((oldaddr >> 4) & 0x0200)
            | ((oldaddr << 4) & 0x01C0)
            | ((oldaddr >> 3) & 0x003C)
            | (oldaddr & 0xC003);
        if newaddr < spr_rom.len() {
            spr_rom[newaddr] = byte;
        }
    }
    if variant == Variant::Irion && spr_rom.len() >= 0x4000 {
        for i in (0..0x4000).step_by(0x400) {
            for j in 0..0x200 {
                spr_rom.swap(i + j, i + j + 0x200);
            }
        }
    }

    let char_layout = GfxLayout {
        width: 8,
        height: 8,
        plane_offsets: &[0, 4],
        x_offsets: &[3, 2, 1, 0, 11, 10, 9, 8],
        y_offsets: &[0, 16, 32, 48, 64, 80, 96, 112],
        char_increment: 16 * 8,
    };
    let spr_layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &[0, 4],
        x_offsets: &[3, 2, 1, 0, 11, 10, 9, 8, 19, 18, 17, 16, 27, 26, 25, 24],
        y_offsets: &[0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480],
        char_increment: 64 * 8,
    };
    let fg_gfx = DecodedGfx::decode(&fg_rom, &char_layout);
    let spr_gfx = DecodedGfx::decode(&spr_rom, &spr_layout);

    // Decode 4 background layers into bit-shuffled 256x256 lookup tables.
    let bg_data = rom_set.region("bgdata").unwrap_or(&[]);
    let mut bg_gfx = [
        vec![0u16; 256 * 256],
        vec![0u16; 256 * 256],
        vec![0u16; 256 * 256],
        vec![0u16; 256 * 256],
    ];
    for (layer, dst_vec) in bg_gfx.iter_mut().enumerate() {
        let mut src_idx = layer * 0x2000;
        let mut dst_idx = 0usize;
        for _y in 0..256 {
            for _x in (0..0x80).step_by(4) {
                let data = bg_data.get(src_idx).copied().unwrap_or(0);
                src_idx += 1;
                for p in 0..4 {
                    let mut val = u16::from(((data >> (3 + p)) & 2) | ((data >> p) & 1));
                    if val != 0 {
                        val |= 0x100 >> layer;
                    }
                    dst_vec[dst_idx] = val << (2 * layer);
                    dst_idx += 1;
                }
            }
            dst_idx += 0x80;
        }
    }

    // Build PROM palette and lookup tables.
    let proms = rom_set.require_region("proms")?;
    let (palette_rgb, pen_indirect) = decode_exerion_proms(proms);
    let mut bg_mixer_prom = [0u8; 0x100];
    if let Some(mix) = rom_set.region("bg_char_mixer_prom") {
        let len = mix.len().min(0x100);
        bg_mixer_prom[..len].copy_from_slice(&mix[..len]);
    }

    let mut drv = ExerionDriver {
        desc: rom_set.desc,
        variant,
        main_rom,
        sub_rom,
        bg_mixer_prom,
        palette_rgb,
        pen_indirect,
        fg_gfx,
        spr_gfx,
        bg_gfx,
        main_cpu: crate::z80::power_on(),
        sub_cpu: crate::z80::power_on(),
        main_ram: [0; 0x800],
        videoram: [0; 0x800],
        spriteram: [0; 0x80],
        extra_ram: [0; 0x380],
        sub_ram: [0; 0x800],
        soundlatch: 0,
        cocktail_flip: 0,
        char_palette: 0,
        sprite_palette: 0,
        char_bank: 0,
        bg_latches: [0; 13],
        bg_line_latches: [[0; 13]; VIS_H as usize],
        porta: 0,
        portb: 0,
        prev_coin: false,
        cpu_speed_percent: config.cpu_speed_percent,
        main_cycle_carry: 0,
        sub_cycle_carry: 0,
        audio_frac: 0,
        ay1: AyRunner::ay38910(AY_CLOCK_HZ),
        ay2: AyRunner::ay38910(AY_CLOCK_HZ),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        fb: Framebuffer::new(VIS_W, VIS_H),
    };
    drv.reset();
    Ok(Box::new(drv))
}

/// Computes Exerion's resistor-weighted 32-color palette and 768-entry indirect pen table.
fn decode_exerion_proms(proms: &[u8]) -> ([[u8; 4]; 32], [u8; 0x300]) {
    // Resistor weights: RG = [1000, 470, 220], B = [470, 220].
    let rg_inv = [1.0 / 1000.0, 1.0 / 470.0, 1.0 / 220.0];
    let rg_sum = rg_inv[0] + rg_inv[1] + rg_inv[2];
    let b_inv = [1.0 / 470.0, 1.0 / 220.0];
    let b_sum = b_inv[0] + b_inv[1];

    let mut palette_rgb = [[0, 0, 0, 0xFF]; 32];
    for (i, slot) in palette_rgb.iter_mut().enumerate() {
        let v = proms.get(i).copied().unwrap_or(0);
        let r_f = (f64::from(v & 1) * rg_inv[0]
            + f64::from((v >> 1) & 1) * rg_inv[1]
            + f64::from((v >> 2) & 1) * rg_inv[2])
            * 255.0
            / rg_sum;
        let g_f = (f64::from((v >> 3) & 1) * rg_inv[0]
            + f64::from((v >> 4) & 1) * rg_inv[1]
            + f64::from((v >> 5) & 1) * rg_inv[2])
            * 255.0
            / rg_sum;
        let b_f = (f64::from((v >> 6) & 1) * b_inv[0] + f64::from((v >> 7) & 1) * b_inv[1]) * 255.0
            / b_sum;
        *slot = [
            (r_f + 0.5).clamp(0.0, 255.0) as u8,
            (g_f + 0.5).clamp(0.0, 255.0) as u8,
            (b_f + 0.5).clamp(0.0, 255.0) as u8,
            0xFF,
        ];
    }

    let mut pen_indirect = [0u8; 0x300];
    for (i, slot) in pen_indirect.iter_mut().enumerate().take(0x200) {
        let idx = 0x20 + ((i & 0x1C0) | ((i & 3) << 4) | ((i >> 2) & 0x0F));
        let entry = proms.get(idx).copied().unwrap_or(0) & 0x0F;
        *slot = 0x10 | entry;
    }
    for (i, slot) in pen_indirect.iter_mut().enumerate().skip(0x200) {
        let entry = proms.get(0x20 + i).copied().unwrap_or(0) & 0x0F;
        *slot = entry;
    }
    (palette_rgb, pen_indirect)
}

struct MainBus<'a> {
    main_rom: &'a [u8],
    main_ram: &'a mut [u8; 0x800],
    videoram: &'a mut [u8; 0x800],
    spriteram: &'a mut [u8; 0x80],
    extra_ram: &'a mut [u8; 0x380],
    soundlatch: &'a mut u8,
    cocktail_flip: &'a mut u8,
    char_palette: &'a mut u8,
    sprite_palette: &'a mut u8,
    char_bank: &'a mut u8,
    porta: &'a mut u8,
    portb: &'a mut u8,
    ay1: &'a mut AyRunner,
    ay2: &'a mut AyRunner,
    p1_bits: u8,
    p2_bits: u8,
    start_bits: u8,
    dsw0: u8,
    dsw1: u8,
    prot_check_active: bool,
}

impl Z80Bus for MainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x5FFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x6008..=0x600B => {
                if self.prot_check_active {
                    let idx = 0x33C0
                        + (usize::from(self.main_ram[0x0D]) << 2)
                        + usize::from(addr - 0x6008);
                    self.main_rom.get(idx).copied().unwrap_or(0xFF)
                } else {
                    self.main_ram[usize::from(addr - 0x6000)]
                }
            }
            0x6000..=0x67FF => self.main_ram[usize::from(addr - 0x6000)],
            0x8000..=0x87FF => self.videoram[usize::from(addr - 0x8000)],
            0x8800..=0x887F => self.spriteram[usize::from(addr - 0x8800)],
            0x8880..=0x8BFF => self.extra_ram[usize::from(addr - 0x8880)],
            0xA000 => {
                let ctrl = if (*self.cocktail_flip & 1) != 0 { self.p2_bits } else { self.p1_bits };
                (ctrl & 0x3F) | (self.start_bits & 0xC0)
            }
            0xA800 => self.dsw0,
            0xB000 => self.dsw1,
            0xD802 => {
                if self.ay2.addr == 14 {
                    *self.porta ^= 0x40;
                    *self.porta
                } else {
                    self.ay2.read_data()
                }
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x6000..=0x67FF => self.main_ram[usize::from(addr - 0x6000)] = val,
            0x8000..=0x87FF => self.videoram[usize::from(addr - 0x8000)] = val,
            0x8800..=0x887F => self.spriteram[usize::from(addr - 0x8800)] = val,
            0x8880..=0x8BFF => self.extra_ram[usize::from(addr - 0x8880)] = val,
            0xC000 => {
                *self.cocktail_flip = val & 1;
                *self.char_palette = (val & 0x06) >> 1;
                *self.char_bank = (val & 0x08) >> 3;
                *self.sprite_palette = (val & 0xC0) >> 6;
            }
            0xC800 => *self.soundlatch = val,
            0xD000 => self.ay1.write_addr(val),
            0xD001 => self.ay1.write_data(val),
            0xD800 => self.ay2.write_addr(val),
            0xD801 => {
                if self.ay2.addr == 15 {
                    *self.porta = self.main_rom.get(0x5F76).copied().unwrap_or(0);
                    *self.portb = val;
                }
                self.ay2.write_data(val);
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
        false
    }
}

struct SubBus<'a> {
    sub_rom: &'a [u8],
    sub_ram: &'a mut [u8; 0x800],
    soundlatch: u8,
    bg_latches: &'a mut [u8; 13],
    line_start_cycle: u64,
    line_cycles: u64,
    vblank: bool,
}

impl Z80Bus for SubBus<'_> {
    fn read(&mut self, addr: u16, at: u64) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.sub_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x4000..=0x47FF => self.sub_ram[usize::from(addr - 0x4000)],
            0x6000 => self.soundlatch,
            0xA000 => {
                let elapsed = at.saturating_sub(self.line_start_cycle);
                let hpos = ((elapsed * u64::from(HTOTAL)) / self.line_cycles.max(1))
                    .min(u64::from(HTOTAL - 1)) as u16;
                let hcount_start = 0x200u16.saturating_sub(HTOTAL as u16);
                let hcounter = hpos.wrapping_add(hcount_start);
                let snmi = if ((hcounter & 0x180) == 0x180) && !self.vblank {
                    u8::from(((hcounter >> 6) & 1) == 0)
                } else {
                    1
                };
                (u8::from(self.vblank) << 1) | snmi
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x4000..=0x47FF => self.sub_ram[usize::from(addr - 0x4000)] = val,
            0x8000..=0x800C => self.bg_latches[usize::from(addr - 0x8000)] = val,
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
        false
    }
}

impl ExerionDriver {
    fn build_ports(&self, input: &FrameInput, vblank: bool) -> (u8, u8, u8, u8, u8) {
        let map_ctrl = |p: usize| -> u8 {
            let bits = read_pad_with_stick(input, p);
            let mut v = 0x3Fu8;
            if (bits & ArcadePad::UP) != 0 {
                v &= !0x01;
            }
            if (bits & ArcadePad::DOWN) != 0 {
                v &= !0x02;
            }
            if (bits & ArcadePad::RIGHT) != 0 {
                v &= !0x04;
            }
            if (bits & ArcadePad::LEFT) != 0 {
                v &= !0x08;
            }
            if (bits & ArcadePad::BTN1) != 0 {
                v &= !0x10;
            }
            if (bits & ArcadePad::BTN2) != 0 {
                v &= !0x20;
            }
            v
        };
        let p1_bits = map_ctrl(0);
        let p2_bits = map_ctrl(1);
        let mut start_bits = 0xC0u8;
        if input.pads[0].has(ArcadePad::START) {
            start_bits &= !0x40;
        }
        if input.pads[1].has(ArcadePad::START) {
            start_bits &= !0x80;
        }
        // DSW0: 3 lives (0x02), 10000 bonus (0x00), Easy (0x00), Upright (0x00).
        let dsw0 = if input.dip_a != 0 { input.dip_a } else { 0x02 };
        // DSW1: bit 0 = VBLANK, bits 1..3 = 1C/1C (0x00), bits 4..7 = unused active low (0xF0).
        let dsw1 = 0xF0 | u8::from(vblank);
        (p1_bits, p2_bits, start_bits, dsw0, dsw1)
    }

    fn render_video(&mut self) {
        let flip = (self.cocktail_flip & 1) != 0;

        // 1. Render 4-layer parallax background scanline-by-scanline.
        let rgba = self.fb.rgba_mut();
        for vis_y in 0..(VIS_H as usize) {
            let latches = self.bg_line_latches[vis_y];
            let src0 = &self.bg_gfx[0][usize::from(latches[1]) * 256..][..256];
            let src1 = &self.bg_gfx[1][usize::from(latches[3]) * 256..][..256];
            let src2 = &self.bg_gfx[2][usize::from(latches[5]) * 256..][..256];
            let src3 = &self.bg_gfx[3][usize::from(latches[7]) * 256..][..256];

            let mut xoffs0 = i32::from(latches[0]);
            let mut xoffs1 = i32::from(latches[2]);
            let mut xoffs2 = i32::from(latches[4]);
            let mut xoffs3 = i32::from(latches[6]);
            let mut start0 = i32::from(latches[8] & 0x0F);
            let mut start1 = i32::from(latches[9] & 0x0F);
            let mut start2 = i32::from(latches[10] & 0x0F);
            let mut start3 = i32::from(latches[11] & 0x0F);
            let mut stop0 = i32::from(latches[8] >> 4);
            let mut stop1 = i32::from(latches[9] >> 4);
            let mut stop2 = i32::from(latches[10] >> 4);
            let mut stop3 = i32::from(latches[11] >> 4);

            let mixer_base = (usize::from(latches[12]) << 4) & 0xF0;
            let pen_base = 0x200usize + ((usize::from(latches[12]) >> 4) << 4);
            let row_off = vis_y * (VIS_W as usize) * 4;

            if !flip {
                for _ in 0x20..VIS_MIN_X {
                    xoffs0 += 1;
                    if (xoffs0 & 0x1F) == 0 {
                        start0 += 1;
                        stop0 += 1;
                    }
                    xoffs1 += 1;
                    if (xoffs1 & 0x1F) == 0 {
                        start1 += 1;
                        stop1 += 1;
                    }
                    xoffs2 += 1;
                    if (xoffs2 & 0x1F) == 0 {
                        start2 += 1;
                        stop2 += 1;
                    }
                    xoffs3 += 1;
                    if (xoffs3 & 0x1F) == 0 {
                        start3 += 1;
                        stop3 += 1;
                    }
                }
                for vx in 0..(VIS_W as usize) {
                    let mut combined = 0u16;
                    if ((start0 ^ stop0) & 0x10) != 0 {
                        combined |= src0[(xoffs0 & 0xFF) as usize];
                    }
                    if ((start1 ^ stop1) & 0x10) != 0 {
                        combined |= src1[(xoffs1 & 0xFF) as usize];
                    }
                    if ((start2 ^ stop2) & 0x10) != 0 {
                        combined |= src2[(xoffs2 & 0xFF) as usize];
                    }
                    if ((start3 ^ stop3) & 0x10) != 0 {
                        combined |= src3[(xoffs3 & 0xFF) as usize];
                    }
                    let lookup = usize::from(
                        self.bg_mixer_prom[mixer_base | usize::from(combined >> 8)] & 3,
                    );
                    let pen =
                        pen_base | (lookup << 2) | usize::from((combined >> (2 * lookup)) & 3);
                    let col = self.palette_rgb[usize::from(self.pen_indirect[pen] & 0x1F)];
                    let off = row_off + vx * 4;
                    rgba[off..off + 4].copy_from_slice(&col);

                    xoffs0 += 1;
                    if (xoffs0 & 0x1F) == 0 {
                        start0 += 1;
                        stop0 += 1;
                    }
                    xoffs1 += 1;
                    if (xoffs1 & 0x1F) == 0 {
                        start1 += 1;
                        stop1 += 1;
                    }
                    xoffs2 += 1;
                    if (xoffs2 & 0x1F) == 0 {
                        start2 += 1;
                        stop2 += 1;
                    }
                    xoffs3 += 1;
                    if (xoffs3 & 0x1F) == 0 {
                        start3 += 1;
                        stop3 += 1;
                    }
                }
            } else {
                for _ in 0x20..VIS_MIN_X {
                    let prev0 = xoffs0;
                    xoffs0 -= 1;
                    if (prev0 & 0x1F) == 0 {
                        start0 += 1;
                        stop0 += 1;
                    }
                    let prev1 = xoffs1;
                    xoffs1 -= 1;
                    if (prev1 & 0x1F) == 0 {
                        start1 += 1;
                        stop1 += 1;
                    }
                    let prev2 = xoffs2;
                    xoffs2 -= 1;
                    if (prev2 & 0x1F) == 0 {
                        start2 += 1;
                        stop2 += 1;
                    }
                    let prev3 = xoffs3;
                    xoffs3 -= 1;
                    if (prev3 & 0x1F) == 0 {
                        start3 += 1;
                        stop3 += 1;
                    }
                }
                for vx in 0..(VIS_W as usize) {
                    let mut combined = 0u16;
                    if ((start0 ^ stop0) & 0x10) != 0 {
                        combined |= src0[(xoffs0 & 0xFF) as usize];
                    }
                    if ((start1 ^ stop1) & 0x10) != 0 {
                        combined |= src1[(xoffs1 & 0xFF) as usize];
                    }
                    if ((start2 ^ stop2) & 0x10) != 0 {
                        combined |= src2[(xoffs2 & 0xFF) as usize];
                    }
                    if ((start3 ^ stop3) & 0x10) != 0 {
                        combined |= src3[(xoffs3 & 0xFF) as usize];
                    }
                    let lookup = usize::from(
                        self.bg_mixer_prom[mixer_base | usize::from(combined >> 8)] & 3,
                    );
                    let pen =
                        pen_base | (lookup << 2) | usize::from((combined >> (2 * lookup)) & 3);
                    let col = self.palette_rgb[usize::from(self.pen_indirect[pen] & 0x1F)];
                    let off = row_off + vx * 4;
                    rgba[off..off + 4].copy_from_slice(&col);

                    let prev0 = xoffs0;
                    xoffs0 -= 1;
                    if (prev0 & 0x1F) == 0 {
                        start0 += 1;
                        stop0 += 1;
                    }
                    let prev1 = xoffs1;
                    xoffs1 -= 1;
                    if (prev1 & 0x1F) == 0 {
                        start1 += 1;
                        stop1 += 1;
                    }
                    let prev2 = xoffs2;
                    xoffs2 -= 1;
                    if (prev2 & 0x1F) == 0 {
                        start2 += 1;
                        stop2 += 1;
                    }
                    let prev3 = xoffs3;
                    xoffs3 -= 1;
                    if (prev3 & 0x1F) == 0 {
                        start3 += 1;
                        stop3 += 1;
                    }
                }
            }
        }

        // 2. Render sprites.
        let mut i = 0usize;
        while i < self.spriteram.len() {
            let flags = self.spriteram[i];
            let mut y = i32::from(self.spriteram[i + 1] ^ 0xFF);
            let mut code = usize::from(self.spriteram[i + 2]);
            let mut x = i32::from(self.spriteram[i + 3]) * 2 + 72;

            let mut xflip = (flags & 0x80) != 0;
            let mut yflip = (flags & 0x40) != 0;
            let doubled = (flags & 0x10) != 0;
            let wide = (flags & 0x08) != 0;
            let mut code2 = code;

            let color = (usize::from(flags >> 1) & 0x03)
                | ((code >> 5) & 0x04)
                | (code & 0x08)
                | (usize::from(self.sprite_palette) * 16);
            let scale = if doubled { 2i32 } else { 1i32 };
            let sw = 16 * scale;
            let sh = 16 * scale;

            if flip {
                x = 64 * 8 - sw - x;
                y = 32 * 8 - sh - y;
                if wide {
                    y -= sh;
                }
                xflip = !xflip;
                yflip = !yflip;
            }

            if wide {
                if yflip {
                    code |= 0x10;
                    code2 &= !0x10;
                } else {
                    code &= !0x10;
                    code2 |= 0x10;
                }
                self.draw_sprite(
                    code2,
                    color,
                    xflip,
                    yflip,
                    x - VIS_MIN_X,
                    y + sh - VIS_MIN_Y,
                    scale,
                );
            }
            self.draw_sprite(code, color, xflip, yflip, x - VIS_MIN_X, y - VIS_MIN_Y, scale);

            i += if doubled { 8 } else { 4 };
        }

        // 3. Render 8x8 foreground text layer.
        for sy in (VIS_MIN_Y / 8)..((VIS_MIN_Y + VIS_H as i32) / 8) {
            for sx in (VIS_MIN_X / 8)..((VIS_MIN_X + VIS_W as i32) / 8) {
                let x = if flip { 63 * 8 - 8 * sx } else { 8 * sx } - VIS_MIN_X;
                let y = if flip { 31 * 8 - 8 * sy } else { 8 * sy } - VIS_MIN_Y;
                let offs = (sx + sy * 64) as usize;
                let ch = self.videoram[offs & 0x7FF];
                let code = usize::from(ch) + 256 * usize::from(self.char_bank);
                let color = usize::from((ch & 0xF0) >> 4) + usize::from(self.char_palette) * 16;
                let pen_base = color * 4;
                let tile = self.fg_gfx.tile(code);
                for ty in 0..8i32 {
                    let py = y + ty;
                    if !(0..VIS_H as i32).contains(&py) {
                        continue;
                    }
                    let row = if flip { 7 - ty } else { ty } as usize;
                    for tx in 0..8i32 {
                        let px_x = x + tx;
                        if !(0..VIS_W as i32).contains(&px_x) {
                            continue;
                        }
                        let col_idx = if flip { 7 - tx } else { tx } as usize;
                        let px = tile[row * 8 + col_idx];
                        if px == 0 {
                            continue;
                        }
                        let pal_idx =
                            usize::from(self.pen_indirect[pen_base + usize::from(px)] & 0x1F);
                        put_pixel(&mut self.fb, px_x as u32, py as u32, self.palette_rgb[pal_idx]);
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_sprite(
        &mut self,
        code: usize,
        color: usize,
        xflip: bool,
        yflip: bool,
        dst_x: i32,
        dst_y: i32,
        scale: i32,
    ) {
        let tile = self.spr_gfx.tile(code);
        let pen_base = 256 + (color & 0x3F) * 4;
        let sw = 16 * scale;
        let sh = 16 * scale;
        for ty in 0..sh {
            let py = dst_y + ty;
            if !(0..VIS_H as i32).contains(&py) {
                continue;
            }
            let sy = ((if yflip { sh - 1 - ty } else { ty }) / scale) as usize;
            for tx in 0..sw {
                let px_x = dst_x + tx;
                if !(0..VIS_W as i32).contains(&px_x) {
                    continue;
                }
                let sx = ((if xflip { sw - 1 - tx } else { tx }) / scale) as usize;
                let px = tile[sy * 16 + sx];
                let indirect = self.pen_indirect[pen_base + usize::from(px)];
                if indirect == 0x10 {
                    continue;
                }
                put_pixel(
                    &mut self.fb,
                    px_x as u32,
                    py as u32,
                    self.palette_rgb[usize::from(indirect & 0x1F)],
                );
            }
        }
    }
}

impl ArcadeDriver for ExerionDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.variant == Variant::Irion {
            "Jaleco Exerion bootleg (Irion): Z80 @ 3.33 MHz, 2x AY-3-8910, 320x224 ROT90"
                .to_string()
        } else {
            "Jaleco Exerion: Dual Z80 @ 3.33 MHz, 2x AY-3-8910, 320x224 ROT90".to_string()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let coin = input.pads[0].has(ArcadePad::COIN) || input.pads[1].has(ArcadePad::COIN);
        if coin && !self.prev_coin {
            self.main_cpu.nmi();
        }
        self.prev_coin = coin;

        self.ay1.begin_frame();
        self.ay2.begin_frame();

        let line_cycles = scale_cycles(CYCLES_PER_LINE, self.cpu_speed_percent);
        let sub_line_cycles = CYCLES_PER_LINE;
        let has_sub = self.variant != Variant::Irion;

        for line in 0..VTOTAL {
            let vblank = !(16..240).contains(&line);
            let (p1_bits, p2_bits, start_bits, dsw0, dsw1) = self.build_ports(input, vblank);

            // Step Main CPU across this scanline.
            let target_main =
                self.main_cpu.cycles() + line_cycles.saturating_sub(self.main_cycle_carry);
            let start_main = self.main_cpu.cycles();
            while self.main_cpu.cycles() < target_main {
                let pc = self.main_cpu.pc;
                let prot_check_active = (0x4140..=0x4145).contains(&pc);
                let mut bus = MainBus {
                    main_rom: &self.main_rom,
                    main_ram: &mut self.main_ram,
                    videoram: &mut self.videoram,
                    spriteram: &mut self.spriteram,
                    extra_ram: &mut self.extra_ram,
                    soundlatch: &mut self.soundlatch,
                    cocktail_flip: &mut self.cocktail_flip,
                    char_palette: &mut self.char_palette,
                    sprite_palette: &mut self.sprite_palette,
                    char_bank: &mut self.char_bank,
                    porta: &mut self.porta,
                    portb: &mut self.portb,
                    ay1: &mut self.ay1,
                    ay2: &mut self.ay2,
                    p1_bits,
                    p2_bits,
                    start_bits,
                    dsw0,
                    dsw1,
                    prot_check_active,
                };
                self.main_cpu.step(&mut bus);
            }
            self.main_cycle_carry = self.main_cpu.cycles().saturating_sub(target_main);
            let main_ran = self.main_cpu.cycles().saturating_sub(start_main);

            // Step Sub CPU (raster background controller) across this scanline.
            if has_sub {
                let sub_start = self.sub_cpu.cycles();
                let target_sub = sub_start + sub_line_cycles.saturating_sub(self.sub_cycle_carry);
                let mut sub_bus = SubBus {
                    sub_rom: &self.sub_rom,
                    sub_ram: &mut self.sub_ram,
                    soundlatch: self.soundlatch,
                    bg_latches: &mut self.bg_latches,
                    line_start_cycle: sub_start,
                    line_cycles: sub_line_cycles,
                    vblank,
                };
                self.sub_cpu.run(&mut sub_bus, target_sub);
                self.sub_cycle_carry = self.sub_cpu.cycles().saturating_sub(target_sub);
            }

            if (16..240).contains(&line) {
                self.bg_line_latches[(line - 16) as usize] = self.bg_latches;
            }

            // Step both AY-3-8910 chips synchronized with Main CPU cycles.
            let audio_cpu_cycles = main_ran.max(1);
            let eff_cpu_hz = scale_cycles(CPU_CLOCK_HZ, self.cpu_speed_percent);
            self.ay1.step_cpu_cycles(
                audio_cpu_cycles,
                eff_cpu_hz,
                u64::from(DEFAULT_SAMPLE_RATE),
                render_audio,
            );
            self.ay2.step_cpu_cycles(
                audio_cpu_cycles,
                eff_cpu_hz,
                u64::from(DEFAULT_SAMPLE_RATE),
                render_audio,
            );
        }

        if render_video {
            self.render_video();
        }

        let out_frames = frame_audio_samples(
            DEFAULT_SAMPLE_RATE,
            self.desc.screen.refresh_hz,
            &mut self.audio_frac,
        );
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.ay1.buf, route(0.30, ssg(10_000.0)));
            self.mixer.mix_resampled_mono(&self.ay2.buf, route(0.30, ssg(10_000.0)));
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.sub_cpu.reset();
        self.main_ram.fill(0);
        self.videoram.fill(0);
        self.spriteram.fill(0);
        self.extra_ram.fill(0);
        self.sub_ram.fill(0);
        self.soundlatch = 0;
        self.cocktail_flip = 0;
        self.char_palette = 0;
        self.sprite_palette = 0;
        self.char_bank = 0;
        self.bg_latches = [0; 13];
        self.bg_line_latches = [[0; 13]; VIS_H as usize];
        self.porta = 0;
        self.portb = 0;
        self.prev_coin = false;
        self.main_cycle_carry = 0;
        self.sub_cycle_carry = 0;
        self.audio_frac = 0;
        self.ay1.reset();
        self.ay2.reset();
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"EXRN", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.main_ram.state(io);
            self.videoram.state(io);
            self.spriteram.state(io);
            self.extra_ram.state(io);
            self.sub_ram.state(io);
            self.soundlatch.state(io);
            self.cocktail_flip.state(io);
            self.char_palette.state(io);
            self.sprite_palette.state(io);
            self.char_bank.state(io);
            self.bg_latches.state(io);
            self.porta.state(io);
            self.portb.state(io);
            self.prev_coin.state(io);
            self.main_cycle_carry.state(io);
            self.sub_cycle_carry.state(io);
            self.audio_frac.state(io);
            self.ay1.state(io);
            self.ay2.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main_ram)
    }
}
