//! Jaleco Sky Fox / Exerizer (`skyfox`, `exerizer`, `exerizerb`, 1987) arcade board driver.
//!
//! Hardware overview (derived from audited MAME `mame0289` `src/mame/jaleco/skyfox.cpp`,
//! BSD-3-Clause, copyright Luca Elia):
//! - Main CPU: Zilog Z80 @ 4.000 MHz (`8 MHz / 2`), polls active-low VBlank on `DSW1` bit 0
//!   (`$E002`), no maskable IRQ enabled; coin inputs directly trigger `/NMI`.
//! - Sound CPU: Zilog Z80 @ 1.789772 MHz (`14.318181 MHz / 8`), direct sound latch read at
//!   `$B000`, 2x YM2203 @ 1.789772 MHz (`$A000..=$A001` and `$C000..=$C001`).
//! - Video: 320x224 visible (`0x60..0x1A0`, `16..240` of 512x256 @ 62.65 Hz, vertical `Rotate90`),
//!   256-entry resistor-weighted RGB PROM palette (`1.2k/680/220/110` ohm), 4-pattern blinking
//!   ROM starfield (`tiles` ROM + `$D4E0..=$D4FF` scroll RAM), and 256 8bpp sprites (`$D000..=$D3FF`)
//!   supporting 8x8, 16x16, and 32x32 sizes untangled from 32x32x8 ROM blocks (`init_skyfox`) with
//!   upper-bank switching via `bg_ctrl` bit 7 (`$E008`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::DOUBLE;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as BusZ80, Cpu as CpuZ80};

use super::common::{Ym2203Runner, frame_audio_samples, read_pad_with_stick, scale_cycles};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "skyfox";

const SCREEN_W: u32 = 320;
const SCREEN_H: u32 = 224;
const FULL_W: i32 = 512;
const FULL_H: i32 = 256;
const VIS_X0: i32 = 0x60;
const VIS_Y0: i32 = 16;
const REFRESH_HZ: f64 = 62.65;
const MAIN_CLOCK_HZ: u64 = 4_000_000; // 8 MHz / 2
const AUDIO_CLOCK_HZ: u64 = 1_789_772; // 14.318181 MHz / 8
const YM_CLOCK_HZ: u64 = 1_789_772; // 14.318181 MHz / 8
const MAIN_CYCLES_PER_FRAME: u64 = 63_847; // round(4_000_000 / 62.65)
const AUDIO_CYCLES_PER_FRAME: u64 = 28_568; // round(1_789_772 / 62.65)
const SLICES_PER_FRAME: usize = 32;
const VBLANK_START_SLICE: usize = 27; // ~2500 us of 15961 us frame (~15.7% VBlank)
const SPRITE_TILE_BYTES: usize = 64; // 8x8x8 chunky pixels per untangled tile

/// Registry constructor for the Sky Fox / Exerizer arcade board driver.
///
/// # Errors
/// Returns an error if required ROM regions are missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SkyfoxBoard::new(rom_set, config)?))
}

fn build_resistor_lut() -> [u8; 16] {
    // 4-bit TTL resistor DAC: { 1200, 680, 220, 110 } ohm with RES_NET_VIN_TTL_OUT.
    const RES: [f64; 4] = [1200.0, 680.0, 220.0, 110.0];
    const V_HIGH: f64 = 3.4;
    const V_LOW: f64 = 0.2;
    const R_HIGH: f64 = 130.0;
    const R_LOW: f64 = 25.0;

    let mut voltages = [0.0f64; 16];
    for (v, slot) in voltages.iter_mut().enumerate() {
        let mut g_hi = 0.0;
        let mut g_lo = 0.0;
        for (bit, &r) in RES.iter().enumerate() {
            if ((v >> bit) & 1) != 0 {
                g_hi += 1.0 / (r + R_HIGH);
            } else {
                g_lo += 1.0 / (r + R_LOW);
            }
        }
        *slot = (V_HIGH * g_hi + V_LOW * g_lo) / (g_hi + g_lo);
    }

    let v_min = voltages[0];
    let v_span = (voltages[15] - v_min).max(1e-9);
    let mut lut = [0u8; 16];
    for (v, out) in lut.iter_mut().enumerate() {
        let norm = ((voltages[v] - v_min) / v_span * 255.0).round();
        *out = norm.clamp(0.0, 255.0) as u8;
    }
    lut
}

fn build_palette(proms: &[u8]) -> Palette {
    let lut = build_resistor_lut();
    let mut pal = Palette::new(256);
    for i in 0..256 {
        let r = lut[usize::from(proms.get(i).copied().unwrap_or(0) & 0x0F)];
        let g = lut[usize::from(proms.get(0x100 + i).copied().unwrap_or(0) & 0x0F)];
        let b = lut[usize::from(proms.get(0x200 + i).copied().unwrap_or(0) & 0x0F)];
        pal.set_rgb(i, r, g, b);
    }
    pal
}

fn untangle_sprites(rom: &[u8]) -> Vec<u8> {
    // MAME init_skyfox: cut each 32x32x8 tile (1024 bytes) into 16 contiguous 8x8x8 tiles.
    let mut out = rom.to_vec();
    let mut buf = [0u8; 32 * 32];
    for chunk in out.as_chunks_mut::<{ 32 * 32 }>().0 {
        for (i, dst) in buf.iter_mut().enumerate() {
            let src = (i % 8) + ((i / 8) % 8) * 32 + ((i / 64) % 4) * 8 + (i / 256) * 256;
            *dst = chunk[src];
        }
        chunk.copy_from_slice(&buf);
    }
    out
}

struct MainBus<'a> {
    rom: &'a [u8],
    work_ram: &'a mut [u8; 0x1000],
    spriteram: &'a mut [u8; 0x400],
    bgram: &'a mut [u8; 0x100],
    extra_ram: &'a mut [u8; 0xB00],
    bg_ctrl: &'a mut u8,
    soundlatch: &'a mut u8,
    inputs: u8,
    dsw0: u8,
    dsw1: u8,
    dsw2: u8,
}

impl BusZ80 for MainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0xBFFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0xC000..=0xCFFF => self.work_ram[usize::from(addr - 0xC000)],
            0xD000..=0xD3FF => self.spriteram[usize::from(addr - 0xD000)],
            0xD400..=0xD4FF => self.bgram[usize::from(addr - 0xD400)],
            0xD500..=0xDFFF => self.extra_ram[usize::from(addr - 0xD500)],
            0xE000 => self.inputs,
            0xE001 => self.dsw0,
            0xE002 => self.dsw1,
            0xF001 => self.dsw2,
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC000..=0xCFFF => self.work_ram[usize::from(addr - 0xC000)] = val,
            0xD000..=0xD3FF => self.spriteram[usize::from(addr - 0xD000)] = val,
            0xD400..=0xD4FF => self.bgram[usize::from(addr - 0xD400)] = val,
            0xD500..=0xDFFF => self.extra_ram[usize::from(addr - 0xD500)] = val,
            0xE008 => *self.bg_ctrl = val,
            0xE009 => *self.soundlatch = val,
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

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }
}

struct SoundBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x800],
    soundlatch: u8,
    ym1: &'a mut Ym2203Runner,
    ym2: &'a mut Ym2203Runner,
}

impl BusZ80 for SoundBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.ram[usize::from(addr - 0x8000)],
            0xA000..=0xA001 => self.ym1.chip.read_port((addr & 1) as u8),
            0xB000 => self.soundlatch,
            0xC000..=0xC001 => self.ym2.chip.read_port((addr & 1) as u8),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x87FF => self.ram[usize::from(addr - 0x8000)] = val,
            0xA000..=0xA001 => self.ym1.chip.write_port((addr & 1) as u8, val),
            0xC000..=0xC001 => self.ym2.chip.write_port((addr & 1) as u8, val),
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

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }
}

/// Emulated Jaleco Sky Fox / Exerizer arcade board.
pub struct SkyfoxBoard {
    desc: &'static RomSetDesc,
    config: DriverConfig,

    // Immutable ROM, PROM palette, and untangled sprite graphics.
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    bg_rom: Vec<u8>,
    sprites: Vec<u8>,
    sprite_tile_count: usize,
    palette: Palette,

    // Main Z80 state and memory.
    main_cpu: CpuZ80,
    main_target_cycles: u64,
    work_ram: [u8; 0x1000],
    spriteram: [u8; 0x400],
    bgram: [u8; 0x100],
    extra_ram: [u8; 0xB00],
    bg_ctrl: u8,
    prev_coin1: bool,
    prev_coin2: bool,
    prev_service: bool,

    // Audio Z80 state and dual YM2203 chips.
    audio_cpu: CpuZ80,
    audio_target_cycles: u64,
    audio_ram: [u8; 0x800],
    soundlatch: u8,
    ym1: Ym2203Runner,
    ym2: Ym2203Runner,

    // Audio and video output buffers.
    audio_frac: u64,
    mixer: AudioMixer,
    fb: Framebuffer,
}

impl SkyfoxBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let sprites_raw = rom_set.require_region("sprites")?;
        let bg_rom = rom_set.require_region("tiles")?.to_vec();
        let proms = rom_set.require_region("proms")?;

        let palette = build_palette(proms);
        let sprites = untangle_sprites(sprites_raw);
        let sprite_tile_count = (sprites.len() / SPRITE_TILE_BYTES).max(1);

        let mut board = Self {
            desc: rom_set.desc,
            config: *config,
            main_rom,
            audio_rom,
            bg_rom,
            sprites,
            sprite_tile_count,
            palette,
            main_cpu: crate::z80::power_on(),
            main_target_cycles: 0,
            work_ram: [0; 0x1000],
            spriteram: [0; 0x400],
            bgram: [0; 0x100],
            extra_ram: [0; 0xB00],
            bg_ctrl: 0,
            prev_coin1: false,
            prev_coin2: false,
            prev_service: false,
            audio_cpu: crate::z80::power_on(),
            audio_target_cycles: 0,
            audio_ram: [0; 0x800],
            soundlatch: 0,
            ym1: Ym2203Runner::new(YM_CLOCK_HZ, 0.80, 0.80),
            ym2: Ym2203Runner::new(YM_CLOCK_HZ, 0.80, 0.80),
            audio_frac: 0,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        };
        board.reset();
        Ok(board)
    }

    fn read_ports(&mut self, input: &FrameInput) -> (u8, u8, u8, u8, bool) {
        let p1 = read_pad_with_stick(input, 0);
        let p2 = read_pad_with_stick(input, 1);

        let mut inputs = 0xFFu8;
        if (p1 & ArcadePad::UP) != 0 {
            inputs &= !0x01;
        }
        if (p1 & ArcadePad::DOWN) != 0 {
            inputs &= !0x02;
        }
        if (p1 & ArcadePad::RIGHT) != 0 {
            inputs &= !0x04;
        }
        if (p1 & ArcadePad::LEFT) != 0 {
            inputs &= !0x08;
        }
        if (p1 & ArcadePad::BTN2) != 0 {
            inputs &= !0x10;
        }
        if (p1 & ArcadePad::BTN1) != 0 {
            inputs &= !0x20;
        }
        if (p1 & ArcadePad::START) != 0 {
            inputs &= !0x40;
        }
        if (p2 & ArcadePad::START) != 0 {
            inputs &= !0x80;
        }

        // Coin chutes are directly wired to Main Z80 /NMI (edge-triggered on press).
        let coin1 = (p1 & ArcadePad::COIN) != 0;
        let coin2 = (p2 & ArcadePad::COIN) != 0;
        let service = input.service_active || ((p1 | p2) & ArcadePad::SERVICE) != 0;
        let trigger_nmi = (coin1 && !self.prev_coin1)
            || (coin2 && !self.prev_coin2)
            || (service && !self.prev_service);
        self.prev_coin1 = coin1;
        self.prev_coin2 = coin2;
        self.prev_service = service;

        // DSW0 default: 0x01|0x02|0x04 (off), 30K bonus (0x08), Hard (0x00), Flip Off (0x40),
        // Upright (0x00) -> 0x4F.
        let mut dsw0 = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            0x4F
        };
        if input.dip_a == 0 && self.config.dip_a == 0 {
            match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => dsw0 |= 0x20,
                Difficulty::Hard | Difficulty::Hardest => dsw0 &= !0x20,
                Difficulty::Default => {}
            }
        }

        // DSW1 default: bit 0 = active-low VBlank, bits 1..3 = 1C/1C (0x00), bits 4..7 = 0xF0.
        let mut dsw1_base = if input.dip_b != 0 {
            input.dip_b & !0x01
        } else if self.config.dip_b != 0 {
            self.config.dip_b & !0x01
        } else {
            0xF0
        };
        if input.dip_b == 0 && self.config.dip_b == 0 && self.config.free_play {
            // Board has no hardware Free Play DIP; select most generous coinage (1C/4C).
            dsw1_base = (dsw1_base & !0x0E) | 0x0C;
        }

        // DSW2 default: 3 lives (0x02), bits 3..7 active-low high (0xF8) -> 0xFA.
        let dsw2 = 0xFAu8;

        (inputs, dsw0, dsw1_base, dsw2, trigger_nmi)
    }

    fn blit_sprite_tile(&mut self, code: usize, sx: i32, sy: i32, flipx: bool, flipy: bool) {
        let dst_x = sx - VIS_X0;
        let dst_y = sy - VIS_Y0;
        if dst_x >= SCREEN_W as i32 || dst_y >= SCREEN_H as i32 || dst_x + 8 <= 0 || dst_y + 8 <= 0
        {
            return;
        }

        let tile_idx = code % self.sprite_tile_count;
        let base = tile_idx * SPRITE_TILE_BYTES;
        if base + SPRITE_TILE_BYTES > self.sprites.len() {
            return;
        }
        let width_u = SCREEN_W as usize;
        let rgba = self.fb.rgba_mut();

        for ty in 0..8i32 {
            let py = dst_y + ty;
            if py < 0 || py >= SCREEN_H as i32 {
                continue;
            }
            let src_y = if flipy { 7 - ty } else { ty } as usize;
            let row_off = base + src_y * 8;
            let dst_row = (py as usize) * width_u;
            for tx in 0..8i32 {
                let px_x = dst_x + tx;
                if px_x < 0 || px_x >= SCREEN_W as i32 {
                    continue;
                }
                let src_x = if flipx { 7 - tx } else { tx } as usize;
                let pen = self.sprites[row_off + src_x];
                if pen == 0xFF {
                    continue;
                }
                let c = self.palette.get(usize::from(pen));
                let off = (dst_row + px_x as usize) * 4;
                rgba[off..off + 4].copy_from_slice(&c);
            }
        }
    }

    fn draw_background(&mut self) {
        let bg_black = self.palette.get(0xFF);
        self.fb.clear(bg_black);

        let blinking = (self.bg_ctrl & 0x08) != 0;
        let pattern = usize::from((self.bg_ctrl & 0x06) >> 1);
        let blink_phase = (self.bg_ctrl >> 4) & 3;
        let width_u = SCREEN_W as usize;
        let rgba = self.fb.rgba_mut();

        for i in 0..0x1000usize {
            let ramoffset = 0xE0 + (i & 0x0F) * 2;
            let pos = usize::from(self.bgram[ramoffset + 1]) * 2
                + usize::from((self.bgram[ramoffset] & 0x80) != 0);

            let offs = (i * 2) % 0x2000 + pattern * 0x2000;
            if offs + 1 >= self.bg_rom.len() {
                continue;
            }
            let pen = self.bg_rom[offs];
            let x = (usize::from(self.bg_rom[offs + 1]) * 2 + pos + 0x5B) % (FULL_W as usize);
            let y = ((i >> 4) + 1) % (FULL_H as usize);

            if !blinking || blink_phase != (pen & 3) {
                let fx = x as i32 - VIS_X0;
                let fy = y as i32 - VIS_Y0;
                if fx >= 0 && fx < SCREEN_W as i32 && fy >= 0 && fy < SCREEN_H as i32 {
                    let c = self.palette.get(usize::from(pen));
                    let off = ((fy as usize) * width_u + (fx as usize)) * 4;
                    rgba[off..off + 4].copy_from_slice(&c);
                }
            }
        }
    }

    fn draw_sprites(&mut self) {
        let shift = if (self.bg_ctrl & 0x80) != 0 { 3 } else { 4 };
        let flipscreen = (self.bg_ctrl & 0x01) != 0;

        for offs in (0..0x400).step_by(4) {
            let raw_code = (usize::from(self.spriteram[offs + 3]) << 8)
                | usize::from(self.spriteram[offs + 2]);
            let mut flipx = (raw_code & 0x02) != 0;
            let mut flipy = (raw_code & 0x04) != 0;
            let mut y = i32::from(self.spriteram[offs]);
            let mut x = (i32::from(self.spriteram[offs + 1]) << 1) | ((raw_code & 1) as i32);

            let high_code = ((raw_code >> 4) & 0x7F0) + ((raw_code & 0x8000) >> shift);
            let (n, low_code) = match raw_code & 0x88 {
                0x88 => (4i32, 0usize),
                0x08 => (2i32, ((raw_code & 0x20) >> 2) | ((raw_code & 0x10) >> 3)),
                _ => (1i32, (raw_code >> 4) & 0x0F),
            };

            if flipscreen {
                x = FULL_W - x - n * 8;
                y = FULL_H - y - n * 8;
                flipx = !flipx;
                flipy = !flipy;
            }

            let mut code = low_code + high_code;
            for step_y in 0..n {
                let dy = if flipy { n - 1 - step_y } else { step_y };
                for step_x in 0..n {
                    let dx = if flipx { n - 1 - step_x } else { step_x };
                    let sx = dx * 8 + x;
                    let sy = dy * 8 + y;
                    self.blit_sprite_tile(code, sx, sy, flipx, flipy);
                    // Hardware Y wraparound for large sprites crossing screen edges.
                    self.blit_sprite_tile(code, sx, sy - FULL_H, flipx, flipy);
                    code += 1;
                }
                if n == 2 {
                    code += 2;
                }
            }
        }
    }

    fn render_frame(&mut self) {
        self.draw_background();
        self.draw_sprites();
    }
}

impl ArcadeDriver for SkyfoxBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Jaleco Sky Fox / Exerizer ({}): Z80 @ 4.0 MHz + Z80 @ 1.79 MHz, 2x YM2203 @ 1.79 MHz, 320x224 @ {:.2} Hz",
            self.desc.shortname, REFRESH_HZ
        )
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.main_target_cycles = 0;
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        self.bgram.fill(0);
        self.extra_ram.fill(0);
        self.bg_ctrl = 0;
        self.prev_coin1 = false;
        self.prev_coin2 = false;
        self.prev_service = false;

        self.audio_cpu = crate::z80::power_on();
        self.audio_target_cycles = 0;
        self.audio_ram.fill(0);
        self.soundlatch = 0;
        self.ym1.reset();
        self.ym2.reset();

        self.audio_frac = 0;
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (inputs, dsw0, dsw1_base, dsw2, trigger_nmi) = self.read_ports(input);
        if trigger_nmi {
            self.main_cpu.nmi();
        }

        let out_frames = frame_audio_samples(DEFAULT_SAMPLE_RATE, REFRESH_HZ, &mut self.audio_frac);
        self.mixer.begin_frame(out_frames);
        self.ym1.begin_frame();
        self.ym2.begin_frame();

        let main_frame_cycles = scale_cycles(MAIN_CYCLES_PER_FRAME, self.config.cpu_speed_percent);
        let audio_frame_cycles = AUDIO_CYCLES_PER_FRAME;
        let mut prev_main = 0u64;
        let mut prev_audio = 0u64;

        for slice in 0..SLICES_PER_FRAME {
            // Active-low VBlank on DSW1 bit 0: 1 during active display, 0 during VBlank.
            let dsw1 = if slice >= VBLANK_START_SLICE { dsw1_base } else { dsw1_base | 0x01 };

            let target_main = (main_frame_cycles * (slice as u64 + 1)) / (SLICES_PER_FRAME as u64);
            let main_budget = target_main - prev_main;
            prev_main = target_main;
            self.main_target_cycles = self.main_target_cycles.saturating_add(main_budget);

            {
                let mut bus = MainBus {
                    rom: &self.main_rom,
                    work_ram: &mut self.work_ram,
                    spriteram: &mut self.spriteram,
                    bgram: &mut self.bgram,
                    extra_ram: &mut self.extra_ram,
                    bg_ctrl: &mut self.bg_ctrl,
                    soundlatch: &mut self.soundlatch,
                    inputs,
                    dsw0,
                    dsw1,
                    dsw2,
                };
                self.main_cpu.run(&mut bus, self.main_target_cycles);
            }

            let target_audio =
                (audio_frame_cycles * (slice as u64 + 1)) / (SLICES_PER_FRAME as u64);
            let audio_budget = target_audio - prev_audio;
            prev_audio = target_audio;
            self.audio_target_cycles = self.audio_target_cycles.saturating_add(audio_budget);

            let audio_before = self.audio_cpu.cycles();
            {
                let mut bus = SoundBus {
                    rom: &self.audio_rom,
                    ram: &mut self.audio_ram,
                    soundlatch: self.soundlatch,
                    ym1: &mut self.ym1,
                    ym2: &mut self.ym2,
                };
                self.audio_cpu.run(&mut bus, self.audio_target_cycles);
            }
            let audio_ran = self.audio_cpu.cycles().saturating_sub(audio_before);

            self.ym1.step_cpu_cycles(audio_ran, AUDIO_CLOCK_HZ, render_audio);
            self.ym2.step_cpu_cycles(audio_ran, AUDIO_CLOCK_HZ, render_audio);
        }

        let _ = MAIN_CLOCK_HZ;

        if render_audio {
            if !self.ym1.buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.ym1.buf, DOUBLE);
            }
            if !self.ym2.buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.ym2.buf, DOUBLE);
            }
        }
        let _ = self.mixer.finish_frame(false);

        if render_video {
            self.render_frame();
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SKFX", 1, |io, _| {
            self.main_cpu.state(io);
            self.main_target_cycles.state(io);
            self.work_ram.state(io);
            self.spriteram.state(io);
            self.bgram.state(io);
            self.extra_ram.state(io);
            self.bg_ctrl.state(io);
            self.prev_coin1.state(io);
            self.prev_coin2.state(io);
            self.prev_service.state(io);

            self.audio_cpu.state(io);
            self.audio_target_cycles.state(io);
            self.audio_ram.state(io);
            self.soundlatch.state(io);
            self.ym1.state(io);
            self.ym2.state(io);
            self.audio_frac.state(io);
            self.mixer.state(io);
        });
    }
}
