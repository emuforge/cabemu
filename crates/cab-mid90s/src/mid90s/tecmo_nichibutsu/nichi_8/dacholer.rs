//! Nichibutsu Dacholer / Kick Boy / Itazura Tenshi arcade board driver.
//!
//! Hardware implementation derived from audited MAME `mame0289` sources:
//! - `nichibutsu/dacholer.cpp` (`BSD-3-Clause`, Pierpaolo Prazzoli)
//! - `emu/video/resnet.cpp` (`BSD-3-Clause`, Couriersud)
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM5205, SSG};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_msm5205::{BitWidth, Msm5205};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    DcBlocker, SoundLatch8, combine_weights, compute_resistor_weights, decode_8x8_4bpp_packed_lsb,
    decode_16x16_4bpp_packed_lsb, set_px,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

const MAIN_CLOCK_HZ: f64 = 16_000_000.0 / 4.0; // 4.0 MHz
const AUDIO_CLOCK_HZ: f64 = 19_968_000.0 / 8.0; // 2.496 MHz
const AY_CLOCK_HZ: f64 = 19_968_000.0 / 16.0; // 1.248 MHz
const MSM_CLOCK_HZ: f64 = 384_000.0;
const REFRESH_HZ: f64 = 60.0;

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y_MIN: i32 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DacholerGame {
    Dacholer,
    Kickboy,
    Itaten,
}

impl DacholerGame {
    fn from_shortname(name: &str) -> Self {
        match name {
            "kickboy" => Self::Kickboy,
            "itaten" => Self::Itaten,
            _ => Self::Dacholer,
        }
    }

    const fn is_itaten(self) -> bool {
        matches!(self, Self::Itaten)
    }
}

struct DacholerShared {
    game: DacholerGame,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    work_ram: Vec<u8>, // 0x8800..=0x97FF (4 KiB) or 0xA000..=0xB7FF (6 KiB on itaten)
    bg_vram: Vec<u8>,  // 0xC000..=0xC3FF (1 KiB, mirrored at 0xC400..=0xC7FF)
    fg_vram: Vec<u8>,  // 0xD000..=0xD3FF (1 KiB)
    spriteram: Vec<u8>, // 0xE000..=0xE0FF (256 bytes)
    audio_ram: Vec<u8>, // 0xD000..=0xE7FF (6 KiB; itaten uses 0xE000..=0xE7FF)
    bg_bank: u8,
    flip_screen: bool,
    scroll_x: u8,
    scroll_y: u8,
    main_irq: bool,
    sound_latch: SoundLatch8,
    audio_nmi_pending: bool,
    music_irq_pending: bool,
    adpcm_irq_pending: bool,
    snd_interrupt_enable: u8,
    music_interrupt_enable: u8,
    snd_ack: u8,
    ay: [Ym2149; 3],
    ay_addr: [u8; 3],
    msm: Msm5205,
    msm_data: u8,
    msm_toggle: u8,
    p1: u8,
    p2: u8,
    system: u8,
    dswa: u8,
    dswb: u8,
    free_play: bool,
}

impl DacholerShared {
    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.bg_vram.fill(0);
        self.fg_vram.fill(0);
        self.spriteram.fill(0);
        self.audio_ram.fill(0);
        self.bg_bank = 0;
        self.flip_screen = false;
        self.scroll_x = 0;
        self.scroll_y = 0;
        self.main_irq = false;
        self.sound_latch.reset();
        self.audio_nmi_pending = false;
        self.music_irq_pending = false;
        self.adpcm_irq_pending = false;
        self.snd_interrupt_enable = 0;
        self.music_interrupt_enable = 0;
        self.snd_ack = 0;
        self.ay = [Ym2149::ay38910(), Ym2149::ay38910(), Ym2149::ay38910()];
        self.ay_addr = [0; 3];
        self.msm = Msm5205::new();
        self.msm.set_bit_width(BitWidth::Bit4);
        self.msm.set_s1_s2(false, false); // /96 = 4 kHz
        self.msm_data = 0;
        self.msm_toggle = 0;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut p1b = 0xFFu8;
        if p1.has(ArcadePad::UP) {
            p1b &= !0x01;
        }
        if p1.has(ArcadePad::DOWN) {
            p1b &= !0x02;
        }
        if p1.has(ArcadePad::LEFT) {
            p1b &= !0x04;
        }
        if p1.has(ArcadePad::RIGHT) {
            p1b &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            p1b &= !0x10;
        }
        if !self.game.is_itaten() && p1.has(ArcadePad::BTN2) {
            p1b &= !0x20;
        }
        self.p1 = p1b;

        let mut p2b = 0xFFu8;
        if p2.has(ArcadePad::UP) {
            p2b &= !0x01;
        }
        if p2.has(ArcadePad::DOWN) {
            p2b &= !0x02;
        }
        if p2.has(ArcadePad::LEFT) {
            p2b &= !0x04;
        }
        if p2.has(ArcadePad::RIGHT) {
            p2b &= !0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            p2b &= !0x10;
        }
        if !self.game.is_itaten() && p2.has(ArcadePad::BTN2) {
            p2b &= !0x20;
        }
        self.p2 = p2b;

        let mut sys = 0xFFu8;
        if p1.has(ArcadePad::START) {
            sys &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            sys &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            sys &= !0x04;
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            sys &= !0x08;
        }
        if p1.has(ArcadePad::COIN) {
            sys &= !0x10;
        }
        if p2.has(ArcadePad::COIN) {
            sys &= !0x20;
        }
        self.system = sys;

        match self.game {
            DacholerGame::Dacholer => {
                // DSWA: Coin A 1C_1C (0x03), Coin B 1C_1C (0x0C), bit 4 = snd_ack (dynamic).
                self.dswa = 0x0F;
                // DSWB: 1 life (0x03), Bonus 20k/70k/50k+ (0x3C), Demo Sounds On (0x00), Upright (0x00).
                self.dswb = 0x3F;
            }
            DacholerGame::Kickboy => {
                // DSWA: Coin A 1C_1C (0x03), Coin B 1C_1C (0x0C) / Free Play (0x00).
                let coin_b = if self.free_play { 0x00 } else { 0x0C };
                self.dswa = 0x03 | coin_b;
                // DSWB: 5 lives (0x01), Bonus 20k/50k/30k+ (0x3C), Easy (0x40), Upright (0x00).
                self.dswb = 0x7D;
            }
            DacholerGame::Itaten => {
                // DSWA: Coin A 1C_1C (0x03) / Free Play (0x00), Coin B 1C_3C (0x0C), upper 0xF0.
                let coin_a = if self.free_play { 0x00 } else { 0x03 };
                self.dswa = 0xFC ^ (0x03 ^ coin_a);
                // DSWB: Medium (0x02), 3 lives (0x0C), Bonus 30k/50k+ (0x30), Demo On (0x00), Upright (0x00).
                self.dswb = 0x3E;
            }
        }
    }
}

struct DacholerMainBus<'a>(&'a mut DacholerShared);

impl Z80Bus for DacholerMainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let s = &*self.0;
        if s.game.is_itaten() {
            match addr {
                0x0000..=0x9FFF => s.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0xA000..=0xB7FF => s.work_ram[usize::from(addr - 0xA000)],
                0xC000..=0xC7FF => s.bg_vram[usize::from(addr & 0x03FF)],
                0xD000..=0xD3FF => s.fg_vram[usize::from(addr - 0xD000)],
                0xE000..=0xE0FF => s.spriteram[usize::from(addr - 0xE000)],
                _ => 0xFF,
            }
        } else {
            match addr {
                0x0000..=0x7FFF => s.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0x8800..=0x97FF => s.work_ram[usize::from(addr - 0x8800)],
                0xC000..=0xC7FF => s.bg_vram[usize::from(addr & 0x03FF)],
                0xD000..=0xD3FF => s.fg_vram[usize::from(addr - 0xD000)],
                0xE000..=0xE0FF => s.spriteram[usize::from(addr - 0xE000)],
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        let s = &mut *self.0;
        if s.game.is_itaten() {
            match addr {
                0xA000..=0xB7FF => s.work_ram[usize::from(addr - 0xA000)] = val,
                0xC000..=0xC7FF => s.bg_vram[usize::from(addr & 0x03FF)] = val,
                0xD000..=0xD3FF => s.fg_vram[usize::from(addr - 0xD000)] = val,
                0xE000..=0xE0FF => s.spriteram[usize::from(addr - 0xE000)] = val,
                _ => {}
            }
        } else {
            match addr {
                0x8800..=0x97FF => s.work_ram[usize::from(addr - 0x8800)] = val,
                0xC000..=0xC7FF => s.bg_vram[usize::from(addr & 0x03FF)] = val,
                0xD000..=0xD3FF => s.fg_vram[usize::from(addr - 0xD000)] = val,
                0xE000..=0xE0FF => s.spriteram[usize::from(addr - 0xE000)] = val,
                _ => {}
            }
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let s = &*self.0;
        match port as u8 {
            0x00 => s.p1,
            0x01 => s.p2,
            0x02 => s.system,
            0x03 => {
                if s.game.is_itaten() {
                    s.dswa
                } else {
                    (s.dswa & !0x10) | if s.snd_ack != 0 { 0x10 } else { 0x00 }
                }
            }
            0x04 => s.dswb,
            0x05 => 0xFF, // watchdog in itaten
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        let s = &mut *self.0;
        match port as u8 {
            0x20 => {} // coin counters + LEDs
            0x21 => {
                s.bg_bank = val & 0x03;
                s.flip_screen = (val & 0x0C) != 0;
            }
            0x22 => s.scroll_x = val,
            0x23 => s.scroll_y = val,
            0x24 => s.main_irq = false,
            0x27 => {
                let was_pending = s.sound_latch.pending;
                s.sound_latch.write(val);
                if !was_pending {
                    s.audio_nmi_pending = true;
                }
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.main_irq
    }
}

struct DacholerAudioBus<'a>(&'a mut DacholerShared);

impl Z80Bus for DacholerAudioBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let s = &*self.0;
        if s.game.is_itaten() {
            match addr {
                0x0000..=0x2FFF => s.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0xE000..=0xE7FF => s.audio_ram[usize::from(addr - 0xD000)],
                _ => 0xFF,
            }
        } else {
            match addr {
                0x0000..=0x5FFF => s.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0xD000..=0xE7FF => s.audio_ram[usize::from(addr - 0xD000)],
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        let s = &mut *self.0;
        if s.game.is_itaten() {
            if (0xE000..=0xE7FF).contains(&addr) {
                s.audio_ram[usize::from(addr - 0xD000)] = val;
            }
        } else if (0xD000..=0xE7FF).contains(&addr) {
            s.audio_ram[usize::from(addr - 0xD000)] = val;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port as u8 {
            0x00 => {
                let v = self.0.sound_latch.read();
                self.0.sound_latch.acknowledge();
                v
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        let s = &mut *self.0;
        match port as u8 {
            0x00 => s.sound_latch.acknowledge(),
            0x04 if !s.game.is_itaten() => s.music_interrupt_enable = val,
            0x08 if !s.game.is_itaten() => s.snd_interrupt_enable = val,
            0x0C if !s.game.is_itaten() => s.snd_ack = val,
            0x80 if !s.game.is_itaten() => {
                s.msm_data = val;
                s.msm_toggle = 0;
            }
            // Note: `ay8910_device::data_address_w` -> even port = DATA, odd port = ADDRESS.
            0x86 => s.ay[0].write(s.ay_addr[0], val),
            0x87 => s.ay_addr[0] = val & 0x0F,
            0x8A => s.ay[1].write(s.ay_addr[1], val),
            0x8B => s.ay_addr[1] = val & 0x0F,
            0x8E => s.ay[2].write(s.ay_addr[2], val),
            0x8F => s.ay_addr[2] = val & 0x0F,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.adpcm_irq_pending || self.0.music_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        // Z80 IM 2 vectors: 0x38 for ADPCM nibble request, 0x30 for 60 Hz music timer.
        if self.0.adpcm_irq_pending {
            self.0.adpcm_irq_pending = false;
            0x38
        } else {
            self.0.music_irq_pending = false;
            0x30
        }
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.0.audio_nmi_pending {
            self.0.audio_nmi_pending = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.audio_nmi_pending { at } else { u64::MAX }
    }
}

/// Dacholer / Kick Boy / Itazura Tenshi arcade board driver.
pub struct DacholerBoard {
    desc: &'static RomSetDesc,
    main_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    shared: DacholerShared,
    fg_tiles: Vec<u8>,
    bg_tiles: Vec<u8>,
    sprites: Vec<u8>,
    palette: Palette,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_buf: Vec<i16>,
    main_frac: f64,
    audio_frac: f64,
    ay_frac: f64,
    msm_frac: f64,
    dc_blocker: DcBlocker,
    cpu_speed_percent: u32,
}

impl DacholerBoard {
    /// Constructs a new [`DacholerBoard`] from a validated ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn create(
        rom_set: &LoadedRomSet,
        config: &DriverConfig,
    ) -> Result<Box<dyn ArcadeDriver>, String> {
        let game = DacholerGame::from_shortname(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let fg_tiles = decode_8x8_4bpp_packed_lsb(rom_set.require_region("gfx1")?);
        let bg_tiles = decode_8x8_4bpp_packed_lsb(rom_set.require_region("gfx2")?);
        let sprites = decode_16x16_4bpp_packed_lsb(rom_set.require_region("gfx3")?);
        let proms = rom_set.require_region("proms")?;

        let nets =
            compute_resistor_weights(0.0, 255.0, &[(&[1000, 470, 220], 0, 0), (&[470, 220], 0, 0)]);
        let mut palette = Palette::new(32);
        for i in 0..32usize {
            let p = proms.get(i).copied().unwrap_or(0);
            let r = combine_weights(&nets[0], &[p & 1, (p >> 1) & 1, (p >> 2) & 1]);
            let g = combine_weights(&nets[0], &[(p >> 3) & 1, (p >> 4) & 1, (p >> 5) & 1]);
            let b = combine_weights(&nets[1], &[(p >> 6) & 1, (p >> 7) & 1]);
            palette.set_rgb(i, r, g, b);
        }

        let work_ram_size = if game.is_itaten() { 0x1800 } else { 0x1000 };
        let shared = DacholerShared {
            game,
            main_rom,
            audio_rom,
            work_ram: vec![0u8; work_ram_size],
            bg_vram: vec![0u8; 0x0400],
            fg_vram: vec![0u8; 0x0400],
            spriteram: vec![0u8; 0x0100],
            audio_ram: vec![0u8; 0x1800],
            bg_bank: 0,
            flip_screen: false,
            scroll_x: 0,
            scroll_y: 0,
            main_irq: false,
            sound_latch: SoundLatch8::default(),
            audio_nmi_pending: false,
            music_irq_pending: false,
            adpcm_irq_pending: false,
            snd_interrupt_enable: 0,
            music_interrupt_enable: 0,
            snd_ack: 0,
            ay: [Ym2149::ay38910(), Ym2149::ay38910(), Ym2149::ay38910()],
            ay_addr: [0; 3],
            msm: Msm5205::new(),
            msm_data: 0,
            msm_toggle: 0,
            p1: 0xFF,
            p2: 0xFF,
            system: 0xFF,
            dswa: 0xFF,
            dswb: 0xFF,
            free_play: config.free_play,
        };

        let mut board = Self {
            desc: rom_set.desc,
            main_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            shared,
            fg_tiles,
            bg_tiles,
            sprites,
            palette,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_buf: Vec::with_capacity(1024),
            main_frac: 0.0,
            audio_frac: 0.0,
            ay_frac: 0.0,
            msm_frac: 0.0,
            dc_blocker: DcBlocker::default(),
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
        };
        board.reset();
        Ok(Box::new(board))
    }

    fn render_video(&mut self) {
        let flip = self.shared.flip_screen;
        let bg_count = self.bg_tiles.len() / 64;
        let bg_pal_base: usize = if self.shared.game.is_itaten() { 0x00 } else { 0x10 };
        let bank_off = usize::from(self.shared.bg_bank) * 0x100;

        // 1. Background 32x32 8x8 tilemap with X/Y scroll.
        if bg_count > 0 {
            let scx = if flip {
                (256 - i32::from(self.shared.scroll_x)) & 0xFF
            } else {
                i32::from(self.shared.scroll_x)
            };
            let scy = if flip {
                (256 - i32::from(self.shared.scroll_y)) & 0xFF
            } else {
                i32::from(self.shared.scroll_y)
            };
            for vis_y in 0..SCREEN_H as i32 {
                let raw_y = vis_y + VIS_Y_MIN;
                let fy = if flip { 255 - raw_y } else { raw_y };
                let map_y = (fy + scy) & 0xFF;
                let row = (map_y >> 3) as usize;
                let py = (map_y & 7) as usize;
                for sx in 0..SCREEN_W as i32 {
                    let fx = if flip { 255 - sx } else { sx };
                    let map_x = (fx + scx) & 0xFF;
                    let col = (map_x >> 3) as usize;
                    let px = (map_x & 7) as usize;
                    let code =
                        (usize::from(self.shared.bg_vram[(row << 5) | col]) + bank_off) % bg_count;
                    let pen = self.bg_tiles[code * 64 + py * 8 + px];
                    set_px(
                        &mut self.fb,
                        sx as u32,
                        vis_y as u32,
                        self.palette.get(bg_pal_base + usize::from(pen)),
                    );
                }
            }
        } else {
            self.fb.clear(self.palette.get(0));
        }

        // 2. Sprites (64 entries x 4 bytes, 16x16, transparent pen 0).
        let spr_count = self.sprites.len() / 256;
        if spr_count > 0 {
            for offs in (0..self.shared.spriteram.len()).step_by(4) {
                let code = usize::from(self.shared.spriteram[offs + 1]) % spr_count;
                let attr = self.shared.spriteram[offs + 2];
                let mut flipx = (attr & 0x10) != 0;
                let mut flipy = (attr & 0x20) != 0;
                let mut sx =
                    (i32::from(self.shared.spriteram[offs + 3]) - 128) + 256 * i32::from(attr & 1);
                let mut sy = 255 - i32::from(self.shared.spriteram[offs]);
                if flip {
                    sx = 240 - sx;
                    sy = 240 - sy;
                    flipx = !flipx;
                    flipy = !flipy;
                }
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
                        if pen != 0 {
                            set_px(
                                &mut self.fb,
                                px as u32,
                                py as u32,
                                self.palette.get(0x10 + usize::from(pen)),
                            );
                        }
                    }
                }
            }
        }

        // 3. Foreground 32x32 8x8 tilemap (transparent pen 0).
        let fg_count = self.fg_tiles.len() / 64;
        if fg_count > 0 {
            for vis_y in 0..SCREEN_H as i32 {
                let raw_y = vis_y + VIS_Y_MIN;
                let fy = if flip { 255 - raw_y } else { raw_y };
                let row = (fy >> 3) as usize;
                let py = (fy & 7) as usize;
                for sx in 0..SCREEN_W as i32 {
                    let fx = if flip { 255 - sx } else { sx };
                    let col = (fx >> 3) as usize;
                    let px = (fx & 7) as usize;
                    let code = usize::from(self.shared.fg_vram[(row << 5) | col]) % fg_count;
                    let pen = self.fg_tiles[code * 64 + py * 8 + px];
                    if pen != 0 {
                        set_px(
                            &mut self.fb,
                            sx as u32,
                            vis_y as u32,
                            self.palette.get(usize::from(pen)),
                        );
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for DacholerBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.shared.game.is_itaten() {
            "2x Z80 (4.0 MHz / 2.496 MHz) + 3x AY-3-8910".to_string()
        } else {
            "2x Z80 (4.0 MHz / 2.496 MHz) + 3x AY-3-8910 + MSM5205 ADPCM".to_string()
        }
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.audio_cpu = crate::z80::power_on();
        self.shared.reset();
        self.mixer.reset();
        self.main_frac = 0.0;
        self.audio_frac = 0.0;
        self.ay_frac = 0.0;
        self.msm_frac = 0.0;
        self.dc_blocker.reset();
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.shared.free_play = config.free_play;
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.shared.update_inputs(input);

        let samples_this_frame = (f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ).round() as usize; // 735
        let speed = f64::from(self.cpu_speed_percent) / 100.0;
        let main_per_sample = (MAIN_CLOCK_HZ * speed) / f64::from(DEFAULT_SAMPLE_RATE);
        let audio_per_sample = AUDIO_CLOCK_HZ / f64::from(DEFAULT_SAMPLE_RATE);
        let ay_per_sample = AY_CLOCK_HZ / f64::from(DEFAULT_SAMPLE_RATE);
        let msm_per_sample = MSM_CLOCK_HZ / f64::from(DEFAULT_SAMPLE_RATE);

        self.audio_buf.clear();
        if render_audio {
            self.audio_buf.reserve(samples_this_frame);
        }

        let vblank_sample = (samples_this_frame * 240) / 256;

        for s_idx in 0..samples_this_frame {
            if s_idx == vblank_sample {
                self.shared.main_irq = true;
                if !self.shared.game.is_itaten() && self.shared.music_interrupt_enable == 1 {
                    self.shared.music_irq_pending = true;
                }
            }

            // Step Main Z80.
            self.main_frac += main_per_sample;
            let mt = self.main_frac.floor() as u64;
            self.main_frac -= mt as f64;
            if mt > 0 {
                let target = self.main_cpu.cycles().saturating_add(mt);
                let mut bus = DacholerMainBus(&mut self.shared);
                self.main_cpu.run(&mut bus, target);
            }

            // Step Audio Z80.
            if self.shared.audio_nmi_pending {
                self.shared.audio_nmi_pending = false;
                self.audio_cpu.nmi();
            }
            self.audio_frac += audio_per_sample;
            let at = self.audio_frac.floor() as u64;
            self.audio_frac -= at as f64;
            if at > 0 {
                let target = self.audio_cpu.cycles().saturating_add(at);
                let mut bus = DacholerAudioBus(&mut self.shared);
                self.audio_cpu.run(&mut bus, target);
            }

            // Clock 3x AY-3-8910.
            self.ay_frac += ay_per_sample;
            let ay_ticks = self.ay_frac.floor() as u32;
            self.ay_frac -= f64::from(ay_ticks);
            if ay_ticks > 0 {
                for ay in &mut self.shared.ay {
                    ay.clock_many(ay_ticks);
                }
            }

            // Clock MSM5205 ADPCM on Dacholer / Kick Boy.
            if !self.shared.game.is_itaten() {
                self.msm_frac += msm_per_sample;
                let msm_ticks = self.msm_frac.floor() as u32;
                self.msm_frac -= f64::from(msm_ticks);
                if msm_ticks > 0 {
                    self.shared.msm.step_clocks(msm_ticks);
                    if self.shared.msm.take_vck_edge()
                        && (self.shared.snd_interrupt_enable == 1
                            || (self.shared.snd_interrupt_enable == 0
                                && self.shared.msm_toggle == 1))
                    {
                        let nib = self.shared.msm_data >> 4;
                        self.shared.msm.write_data(nib);
                        self.shared.msm_data <<= 4;
                        self.shared.msm_toggle ^= 1;
                        if self.shared.msm_toggle == 0 {
                            self.shared.adpcm_irq_pending = true;
                        }
                    }
                }
            }

            if render_audio {
                let ay_sum = self.shared.ay[0].output()
                    + self.shared.ay[1].output()
                    + self.shared.ay[2].output();
                let mut raw = ay_sum * (SSG * 0.15) as f32;
                if !self.shared.game.is_itaten() {
                    raw += f32::from(self.shared.msm.output()) * (MSM5205 * 0.30) as f32;
                }
                let mixed =
                    self.dc_blocker.process(raw).clamp(f32::from(i16::MIN), f32::from(i16::MAX))
                        as i16;
                self.audio_buf.push(mixed);
            }
        }

        if render_video {
            self.render_video();
        }

        self.mixer.begin_frame(samples_this_frame);
        if render_audio {
            self.mixer.mix_mono(&self.audio_buf, 256);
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
        Some(&mut self.shared.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DACH", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.shared.work_ram.state(io);
            self.shared.bg_vram.state(io);
            self.shared.fg_vram.state(io);
            self.shared.spriteram.state(io);
            self.shared.audio_ram.state(io);
            self.shared.bg_bank.state(io);
            self.shared.flip_screen.state(io);
            self.shared.scroll_x.state(io);
            self.shared.scroll_y.state(io);
            self.shared.main_irq.state(io);
            self.shared.sound_latch.state(io);
            self.shared.audio_nmi_pending.state(io);
            self.shared.music_irq_pending.state(io);
            self.shared.adpcm_irq_pending.state(io);
            self.shared.snd_interrupt_enable.state(io);
            self.shared.music_interrupt_enable.state(io);
            self.shared.snd_ack.state(io);
            for ay in &mut self.shared.ay {
                ay.state(io);
            }
            self.shared.ay_addr.state(io);
            self.shared.msm.state(io);
            self.shared.msm_data.state(io);
            self.shared.msm_toggle.state(io);
            self.main_frac.state(io);
            self.audio_frac.state(io);
            self.ay_frac.state(io);
            self.msm_frac.state(io);
            self.dc_blocker.state(io);
            self.mixer.state(io);
        });
    }
}
