//! Nichibutsu Cop 01 / Mighty Guy arcade board driver.
//!
//! Hardware implementation derived from audited MAME `mame0289` sources:
//! - `nichibutsu/cop01.cpp` (`BSD-3-Clause`, Carlos A. Lozano)
//! - `nichibutsu/nb1412m2.cpp`, `nichibutsu/nb1412m2.h` (`LGPL-2.1+`, Angelo Salese)
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{OPL, route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    DcBlocker, Nb1412m2, SoundLatch8, decode_8x8_4bpp_packed_lsb, decode_cop01_sprites, pal4bit,
    set_px,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

const MAIN_CLOCK_HZ: f64 = 12_000_000.0 / 2.0; // 6.0 MHz
const AUDIO_CLOCK_HZ: f64 = 20_000_000.0 / 8.0; // 2.5 MHz
const AY_CLOCK_HZ: f64 = 20_000_000.0 / 16.0; // 1.25 MHz
const OPL_CLOCK_HZ: f64 = 8_000_000.0 / 2.0; // 4.0 MHz
const OPL_NATIVE_RATE: f64 = OPL_CLOCK_HZ / 72.0; // 55_555.56 Hz
const REFRESH_HZ: f64 = 60.0;

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y_MIN: i32 = 16;

struct Cop01MainState {
    main_rom: Vec<u8>,
    main_ram: Vec<u8>,  // 0xC000..=0xCFFF (4 KiB)
    bg_vram: Vec<u8>,   // 0xD000..=0xDFFF (4 KiB)
    spriteram: Vec<u8>, // 0xE000..=0xE0FF (256 bytes)
    fg_vram: Vec<u8>,   // 0xF000..=0xF3FF (1 KiB)
    vreg: [u8; 4],
    flip_screen: bool,
    main_irq: bool,
    sound_latch: SoundLatch8,
    p1: u8,
    p2: u8,
    system: u8,
    dsw1: u8,
    dsw2: u8,
    is_mightguy: bool,
    free_play: bool,
}

impl Cop01MainState {
    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.bg_vram.fill(0);
        self.spriteram.fill(0);
        self.fg_vram.fill(0);
        self.vreg = [0; 4];
        self.flip_screen = false;
        self.main_irq = false;
        self.sound_latch.reset();
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut p1_byte = 0xFFu8;
        if p1.has(ArcadePad::UP) {
            p1_byte &= !0x01;
        }
        if p1.has(ArcadePad::DOWN) {
            p1_byte &= !0x02;
        }
        if p1.has(ArcadePad::LEFT) {
            p1_byte &= !0x04;
        }
        if p1.has(ArcadePad::RIGHT) {
            p1_byte &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            p1_byte &= !0x10;
        }
        if p1.has(ArcadePad::BTN2) {
            p1_byte &= !0x20;
        }
        self.p1 = p1_byte;

        let mut p2_byte = 0xFFu8;
        if p2.has(ArcadePad::UP) {
            p2_byte &= !0x01;
        }
        if p2.has(ArcadePad::DOWN) {
            p2_byte &= !0x02;
        }
        if p2.has(ArcadePad::LEFT) {
            p2_byte &= !0x04;
        }
        if p2.has(ArcadePad::RIGHT) {
            p2_byte &= !0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            p2_byte &= !0x10;
        }
        if p2.has(ArcadePad::BTN2) {
            p2_byte &= !0x20;
        }
        self.p2 = p2_byte;

        let mut sys = 0xFFu8;
        if p1.has(ArcadePad::START) {
            sys &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            sys &= !0x02;
        }
        if p1.has(ArcadePad::COIN) {
            sys &= !0x04;
        }
        if p2.has(ArcadePad::COIN) {
            sys &= !0x08;
        }
        if p1.has(ArcadePad::SERVICE) {
            sys &= !0x10;
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            sys &= !0x20;
        }
        self.system = sys;

        if self.is_mightguy {
            // DSW1: 3 lives (0x03), Bonus 200k (0x04), Demo Sounds On (0x00), Upright (0x00),
            // Flip Off (0x20), Service Off (0x40), Area bit2 (0x80).
            let mut dsw1 = 0x03 | 0x04 | 0x20 | 0x40 | 0x80;
            if input.service_active || p1.has(ArcadePad::TEST) {
                dsw1 &= !0x40;
            }
            self.dsw1 = dsw1;
            // DSW2: Coin A 1C_1C (0x03) / Free Play (0x00), Coin B 1C_3C (0x0C), Easy (0x30), Area bits 0..1 (0xC0).
            let coin_a = if self.free_play { 0x00 } else { 0x03 };
            self.dsw2 = coin_a | 0x0C | 0x30 | 0xC0;
        } else {
            // Cop 01 DSW1: Coin A 1C_1C (0x03) / Free Play (0x00), Coin B 1C_3C (0x0C),
            // Invuln Off (0x10), Demo Sounds On (0x20), Flip Off (0x40), Upright (0x00).
            let coin_a = if self.free_play { 0x00 } else { 0x03 };
            self.dsw1 = coin_a | 0x0C | 0x10 | 0x20 | 0x40;
            // Cop 01 DSW2: Easy (0x03), 3 lives (0x0C), Bonus 20k/50k/30k+ (0x70), Invuln2 Off (0x80).
            self.dsw2 = 0xFF;
        }
    }
}

struct Cop01AudioState {
    audio_rom: Vec<u8>,
    audio_ram: Vec<u8>, // 0xC000..=0xC7FF (2 KiB)
    // Cop 01: 3x AY-3-8910 + LS74 timer latch
    ay: [Ym2149; 3],
    ay_addr: [u8; 3],
    ls74_q: u8,
    ls74_clr: u8,
    // Mighty Guy: YM3526 + NB1412M2
    opl: Opl,
    prot: Option<Nb1412m2>,
}

impl Cop01AudioState {
    fn reset(&mut self) {
        self.audio_ram.fill(0);
        self.ay = [Ym2149::ay38910(), Ym2149::ay38910(), Ym2149::ay38910()];
        self.ay_addr = [0; 3];
        self.ls74_q = 0;
        self.ls74_clr = 0;
        self.opl.reset();
        if let Some(p) = &mut self.prot {
            p.reset();
        }
    }
}

struct Cop01MainBus<'a>(&'a mut Cop01MainState);

impl Z80Bus for Cop01MainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let s = &*self.0;
        match addr {
            0x0000..=0xBFFF => s.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0xC000..=0xCFFF => s.main_ram[usize::from(addr - 0xC000)],
            0xD000..=0xDFFF => s.bg_vram[usize::from(addr - 0xD000)],
            0xF000..=0xF3FF => s.fg_vram[usize::from(addr - 0xF000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        let s = &mut *self.0;
        match addr {
            0xC000..=0xCFFF => s.main_ram[usize::from(addr - 0xC000)] = val,
            0xD000..=0xDFFF => s.bg_vram[usize::from(addr - 0xD000)] = val,
            0xE000..=0xE0FF => s.spriteram[usize::from(addr - 0xE000)] = val,
            0xF000..=0xF3FF => s.fg_vram[usize::from(addr - 0xF000)] = val,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let s = &*self.0;
        match port as u8 {
            0x00 => s.p1,
            0x01 => s.p2,
            0x02 => s.system,
            0x03 => s.dsw1,
            0x04 => s.dsw2,
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        let s = &mut *self.0;
        match port as u8 {
            0x40..=0x43 => {
                let idx = usize::from((port as u8) - 0x40);
                s.vreg[idx] = val;
                if idx == 0 {
                    s.flip_screen = (val & 0x04) != 0;
                }
            }
            0x44 => s.sound_latch.write(val),
            0x45 => s.main_irq = false,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.main_irq
    }
}

struct Cop01AudioBus<'a> {
    audio: &'a mut Cop01AudioState,
    latch: &'a mut SoundLatch8,
    is_mightguy: bool,
}

impl Z80Bus for Cop01AudioBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.audio.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000 => {
                self.latch.acknowledge();
                0xFF
            }
            0xC000..=0xC7FF => self.audio.audio_ram[usize::from(addr - 0xC000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000 => self.latch.acknowledge(),
            0xC000..=0xC7FF => self.audio.audio_ram[usize::from(addr - 0xC000)] = val,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if self.is_mightguy {
            match port as u8 {
                0x03 => self.audio.prot.as_ref().map_or(0xFF, Nb1412m2::data_r),
                0x06 => self.latch.read() << 1,
                _ => 0xFF,
            }
        } else {
            match port as u8 {
                0x06 => (self.latch.read() << 1) | (self.audio.ls74_q & 1),
                _ => 0xFF,
            }
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        if self.is_mightguy {
            match port as u8 {
                0x00 => self.audio.opl.write_port(0, val),
                0x01 => self.audio.opl.write_port(1, val),
                0x02 => {
                    if let Some(p) = &mut self.audio.prot {
                        p.command_w(val);
                    }
                }
                0x03 => {
                    if let Some(p) = &mut self.audio.prot {
                        p.data_w(val);
                    }
                }
                _ => {}
            }
        } else {
            match port as u8 {
                0x00 => self.audio.ay_addr[0] = val & 0x0F,
                0x01 => {
                    let reg = self.audio.ay_addr[0];
                    self.audio.ay[0].write(reg, val);
                    if reg == 15 {
                        self.audio.ls74_clr = val & 1;
                        self.audio.ls74_q &= self.audio.ls74_clr;
                    }
                }
                0x02 => self.audio.ay_addr[1] = val & 0x0F,
                0x03 => {
                    let reg = self.audio.ay_addr[1];
                    self.audio.ay[1].write(reg, val);
                }
                0x04 => self.audio.ay_addr[2] = val & 0x0F,
                0x05 => {
                    let reg = self.audio.ay_addr[2];
                    self.audio.ay[2].write(reg, val);
                }
                _ => {}
            }
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.latch.pending
    }
}

/// Cop 01 / Mighty Guy arcade board driver.
pub struct Cop01Board {
    desc: &'static RomSetDesc,
    main_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    main: Cop01MainState,
    audio: Cop01AudioState,
    chars: Vec<u8>,
    tiles: Vec<u8>,
    sprites: Vec<u8>,
    palette: Palette,
    // Pen -> indirect color lookup (0..16 chars, 16..144 bg tiles, 144..400 sprites).
    pen_indirect: [u8; 400],
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_buf: Vec<i16>,
    opl_buf: Vec<i16>,
    dac_buf: Vec<i16>,
    main_frac: f64,
    audio_frac: f64,
    ay_frac: f64,
    opl_frac: f64,
    dc_blocker: DcBlocker,
    cpu_speed_percent: u32,
}

impl Cop01Board {
    /// Constructs a new [`Cop01Board`] from a validated ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn create(
        rom_set: &LoadedRomSet,
        config: &DriverConfig,
    ) -> Result<Box<dyn ArcadeDriver>, String> {
        let is_mightguy = rom_set.desc.shortname == "mightguy";
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let chars = decode_8x8_4bpp_packed_lsb(rom_set.require_region("chars")?);
        let tiles = decode_8x8_4bpp_packed_lsb(rom_set.require_region("tiles")?);
        let sprites = decode_cop01_sprites(rom_set.require_region("sprites")?);
        let proms = rom_set.require_region("proms")?;

        // Build 256-entry indirect RGB palette and 400-entry pen lookup table.
        let mut palette = Palette::new(256);
        for i in 0..256 {
            let r = pal4bit(proms.get(i).copied().unwrap_or(0));
            let g = pal4bit(proms.get(i + 0x100).copied().unwrap_or(0));
            let b = pal4bit(proms.get(i + 0x200).copied().unwrap_or(0));
            palette.set_rgb(i, r, g, b);
        }

        let mut pen_indirect = [0u8; 400];
        // Chars: 0x00..0x0F -> 0x00..0x0F.
        for (i, slot) in pen_indirect[0..16].iter_mut().enumerate() {
            *slot = i as u8;
        }
        // BG tiles: 8 palettes x 16 pens = 0x80 entries -> 0xC0..0xFF.
        for i in 0..0x80usize {
            let lut_idx = 0x300 + (((i & 0x40) >> 2) | (i & 0x0F));
            let lut_val = proms.get(lut_idx).copied().unwrap_or(0) & 0x0F;
            pen_indirect[0x10 + i] = 0xC0 | ((i as u8) & 0x30) | lut_val;
        }
        // Sprites: 16 palettes x 16 pens = 0x100 entries -> 0x80..0x8F.
        for i in 0..0x100usize {
            let lut_val = proms.get(0x400 + i).copied().unwrap_or(0) & 0x0F;
            pen_indirect[0x90 + i] = 0x80 | lut_val;
        }

        let prot = if is_mightguy {
            let prot_rom = rom_set.require_region("prot_chip")?.to_vec();
            Some(Nb1412m2::new(prot_rom, OPL_CLOCK_HZ as u32))
        } else {
            None
        };

        let main = Cop01MainState {
            main_rom,
            main_ram: vec![0u8; 0x1000],
            bg_vram: vec![0u8; 0x1000],
            spriteram: vec![0u8; 0x0100],
            fg_vram: vec![0u8; 0x0400],
            vreg: [0; 4],
            flip_screen: false,
            main_irq: false,
            sound_latch: SoundLatch8::default(),
            p1: 0xFF,
            p2: 0xFF,
            system: 0xFF,
            dsw1: 0xFF,
            dsw2: 0xFF,
            is_mightguy,
            free_play: config.free_play,
        };

        let audio = Cop01AudioState {
            audio_rom,
            audio_ram: vec![0u8; 0x0800],
            ay: [Ym2149::ay38910(), Ym2149::ay38910(), Ym2149::ay38910()],
            ay_addr: [0; 3],
            ls74_q: 0,
            ls74_clr: 0,
            opl: Opl::ym3526(),
            prot,
        };

        let mut board = Self {
            desc: rom_set.desc,
            main_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            main,
            audio,
            chars,
            tiles,
            sprites,
            palette,
            pen_indirect,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_buf: Vec::with_capacity(1024),
            opl_buf: Vec::with_capacity(1024),
            dac_buf: Vec::with_capacity(1024),
            main_frac: 0.0,
            audio_frac: 0.0,
            ay_frac: 0.0,
            opl_frac: 0.0,
            dc_blocker: DcBlocker::default(),
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
        };
        board.reset();
        Ok(Box::new(board))
    }

    fn render_bg_layer(&mut self, front_half: bool) {
        let tile_count = self.tiles.len() / 64;
        if tile_count == 0 {
            return;
        }
        let scrollx = i32::from(self.main.vreg[1]) + 256 * i32::from(self.main.vreg[2] & 1);
        let scrolly = i32::from(self.main.vreg[3]);
        let flip = self.main.flip_screen;

        for vis_y in 0..SCREEN_H as i32 {
            let raw_y = vis_y + VIS_Y_MIN;
            let fy = if flip { 255 - raw_y } else { raw_y };
            let map_y = (fy + scrolly) & 0xFF;
            let row = (map_y >> 3) as usize;
            let py = (map_y & 7) as usize;

            for sx in 0..SCREEN_W as i32 {
                let fx = if flip { 255 - sx } else { sx };
                let map_x = (fx + scrollx) & 0x1FF;
                let col = (map_x >> 3) as usize;
                let px = (map_x & 7) as usize;

                let tile_idx = (row << 6) | col;
                let tile = usize::from(self.main.bg_vram[tile_idx]);
                let attr = self.main.bg_vram[tile_idx + 0x800];
                let pri = if (attr & 0x10) != 0 { 0 } else { (attr & 0x80) >> 7 };
                if front_half && pri == 0 {
                    continue;
                }

                let code = (tile + (usize::from(attr & 0x03) << 8)) % tile_count;
                let pen = self.tiles[code * 64 + py * 8 + px];
                if front_half && pen < 12 {
                    continue;
                }
                let color = usize::from((attr & 0x1C) >> 2);
                let indirect = self.pen_indirect[0x10 + color * 16 + usize::from(pen)];
                set_px(
                    &mut self.fb,
                    sx as u32,
                    vis_y as u32,
                    self.palette.get(usize::from(indirect)),
                );
            }
        }
    }

    fn render_sprites(&mut self) {
        let spr_count = self.sprites.len() / 256;
        if spr_count == 0 {
            return;
        }
        let flip = self.main.flip_screen;
        let bank_hi = usize::from(self.main.vreg[0] & 0x30) << 3;

        for offs in (0..self.main.spriteram.len()).step_by(4) {
            let mut code = usize::from(self.main.spriteram[offs + 1]);
            let attr = self.main.spriteram[offs + 2];
            let color = usize::from(attr >> 4);
            let mut flipx = (attr & 0x04) != 0;
            let mut flipy = (attr & 0x08) != 0;
            let mut sx =
                (i32::from(self.main.spriteram[offs + 3]) - 0x80) + 256 * i32::from(attr & 0x01);
            let mut sy = 240 - i32::from(self.main.spriteram[offs]);

            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }
            if (code & 0x80) != 0 {
                code += bank_hi;
            }
            code %= spr_count;

            let base = code * 256;
            for row in 0..16i32 {
                let py = sy + row - VIS_Y_MIN;
                if !(0..SCREEN_H as i32).contains(&py) {
                    continue;
                }
                let ty = if flipy { 15 - row } else { row } as usize;
                for col in 0..16i32 {
                    let px = sx + col;
                    if !(0..SCREEN_W as i32).contains(&px) {
                        continue;
                    }
                    let tx = if flipx { 15 - col } else { col } as usize;
                    let pen = self.sprites[base + ty * 16 + tx];
                    let indirect = self.pen_indirect[0x90 + color * 16 + usize::from(pen)];
                    if indirect != 0x8F {
                        set_px(
                            &mut self.fb,
                            px as u32,
                            py as u32,
                            self.palette.get(usize::from(indirect)),
                        );
                    }
                }
            }
        }
    }

    fn render_fg_layer(&mut self) {
        let char_count = self.chars.len() / 64;
        if char_count == 0 {
            return;
        }
        let flip = self.main.flip_screen;
        for vis_y in 0..SCREEN_H as i32 {
            let raw_y = vis_y + VIS_Y_MIN;
            let fy = if flip { 255 - raw_y } else { raw_y };
            let row = (fy >> 3) as usize;
            let py = (fy & 7) as usize;
            for sx in 0..SCREEN_W as i32 {
                let fx = if flip { 255 - sx } else { sx };
                let col = (fx >> 3) as usize;
                let px = (fx & 7) as usize;
                let code = usize::from(self.main.fg_vram[(row << 5) | col]) % char_count;
                let pen = self.chars[code * 64 + py * 8 + px];
                if pen != 15 {
                    let indirect = self.pen_indirect[usize::from(pen)];
                    set_px(
                        &mut self.fb,
                        sx as u32,
                        vis_y as u32,
                        self.palette.get(usize::from(indirect)),
                    );
                }
            }
        }
    }

    fn render_video(&mut self) {
        self.render_bg_layer(false);
        self.render_sprites();
        self.render_bg_layer(true);
        self.render_fg_layer();
    }
}

impl ArcadeDriver for Cop01Board {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.main.is_mightguy {
            "2x Z80 (6.0 MHz / 2.5 MHz) + YM3526 OPL + NB1412M2 + 8-bit DAC".to_string()
        } else {
            "2x Z80 (6.0 MHz / 2.5 MHz) + 3x AY-3-8910".to_string()
        }
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.audio_cpu = crate::z80::power_on();
        self.main.reset();
        self.audio.reset();
        self.mixer.reset();
        self.main_frac = 0.0;
        self.audio_frac = 0.0;
        self.ay_frac = 0.0;
        self.opl_frac = 0.0;
        self.dc_blocker.reset();
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.main.free_play = config.free_play;
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.main.update_inputs(input);

        let samples_this_frame = (DEFAULT_SAMPLE_RATE as f64 / REFRESH_HZ).round() as usize; // 735
        let speed = f64::from(self.cpu_speed_percent) / 100.0;
        let main_per_sample = (MAIN_CLOCK_HZ * speed) / f64::from(DEFAULT_SAMPLE_RATE);
        let audio_per_sample = AUDIO_CLOCK_HZ / f64::from(DEFAULT_SAMPLE_RATE);
        let ay_per_sample = AY_CLOCK_HZ / f64::from(DEFAULT_SAMPLE_RATE);
        let opl_per_sample = OPL_NATIVE_RATE / f64::from(DEFAULT_SAMPLE_RATE);
        let dt_per_sample = 1.0 / f64::from(DEFAULT_SAMPLE_RATE);

        self.audio_buf.clear();
        self.opl_buf.clear();
        self.dac_buf.clear();
        if render_audio {
            if self.main.is_mightguy {
                self.opl_buf.reserve(1024);
                self.dac_buf.reserve(samples_this_frame);
            } else {
                self.audio_buf.reserve(samples_this_frame);
            }
        }

        let scan64_sample = (samples_this_frame * 64) / 256;
        let scan192_sample = (samples_this_frame * 192) / 256;
        let vblank_sample = (samples_this_frame * 240) / 256;

        for s_idx in 0..samples_this_frame {
            if s_idx == vblank_sample {
                self.main.main_irq = true;
            }
            if !self.main.is_mightguy && (s_idx == scan64_sample || s_idx == scan192_sample) {
                self.audio.ls74_q = self.audio.ls74_clr;
            }

            // Step Main Z80.
            self.main_frac += main_per_sample;
            let main_ticks = self.main_frac.floor() as u64;
            self.main_frac -= main_ticks as f64;
            if main_ticks > 0 {
                let target = self.main_cpu.cycles().saturating_add(main_ticks);
                let mut mbus = Cop01MainBus(&mut self.main);
                self.main_cpu.run(&mut mbus, target);
            }

            // Step Audio Z80.
            self.audio_frac += audio_per_sample;
            let audio_ticks = self.audio_frac.floor() as u64;
            self.audio_frac -= audio_ticks as f64;
            if audio_ticks > 0 {
                let target = self.audio_cpu.cycles().saturating_add(audio_ticks);
                let mut abus = Cop01AudioBus {
                    audio: &mut self.audio,
                    latch: &mut self.main.sound_latch,
                    is_mightguy: self.main.is_mightguy,
                };
                self.audio_cpu.run(&mut abus, target);
            }

            if self.main.is_mightguy {
                // Step YM3526 at native 55.556 kHz and NB1412M2 timer + DAC at 44.1 kHz.
                self.opl_frac += opl_per_sample;
                let opl_steps = self.opl_frac.floor() as u32;
                self.opl_frac -= f64::from(opl_steps);
                if render_audio {
                    for _ in 0..opl_steps {
                        self.opl_buf.push(self.audio.opl.step_sample());
                    }
                } else if opl_steps > 0 {
                    self.audio.opl.step_timers_only(opl_steps);
                }
                let dac_s = self.audio.prot.as_mut().map_or(0, |p| p.step_seconds(dt_per_sample));
                if render_audio {
                    let filtered = self
                        .dc_blocker
                        .process(f32::from(dac_s))
                        .clamp(f32::from(i16::MIN), f32::from(i16::MAX))
                        as i16;
                    self.dac_buf.push(filtered);
                }
            } else {
                // Step 3x AY-3-8910.
                self.ay_frac += ay_per_sample;
                let ay_ticks = self.ay_frac.floor() as u32;
                self.ay_frac -= f64::from(ay_ticks);
                if ay_ticks > 0 {
                    for ay in &mut self.audio.ay {
                        ay.clock_many(ay_ticks);
                    }
                }
                if render_audio {
                    let sum = self.audio.ay[0].output()
                        + self.audio.ay[1].output()
                        + self.audio.ay[2].output();
                    let sample = self
                        .dc_blocker
                        .process(sum * 4_500.0)
                        .clamp(f32::from(i16::MIN), f32::from(i16::MAX))
                        as i16;
                    self.audio_buf.push(sample);
                }
            }
        }

        if render_video {
            self.render_video();
        }

        self.mixer.begin_frame(samples_this_frame);
        if render_audio {
            if self.main.is_mightguy {
                self.mixer.mix_resampled_mono(&self.opl_buf, route(1.0, OPL));
                self.mixer.mix_mono(&self.dac_buf, 128);
            } else {
                self.mixer.mix_mono(&self.audio_buf, route(0.25, ssg(4_500.0)));
            }
        }
        self.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"COP1", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.main.main_ram.state(io);
            self.main.bg_vram.state(io);
            self.main.spriteram.state(io);
            self.main.fg_vram.state(io);
            self.main.vreg.state(io);
            self.main.flip_screen.state(io);
            self.main.main_irq.state(io);
            self.main.sound_latch.state(io);
            self.audio.audio_ram.state(io);
            for ay in &mut self.audio.ay {
                ay.state(io);
            }
            self.audio.ay_addr.state(io);
            self.audio.ls74_q.state(io);
            self.audio.ls74_clr.state(io);
            self.audio.opl.state(io);
            if let Some(p) = &mut self.audio.prot {
                p.state(io);
            }
            self.main_frac.state(io);
            self.audio_frac.state(io);
            self.ay_frac.state(io);
            self.opl_frac.state(io);
            self.dc_blocker.state(io);
            self.mixer.state(io);
        });
    }
}
