//! Capcom Commando (1985) arcade hardware driver.
//!
//! Hardware architecture (derived from audited MAME `mame0289` BSD-3-Clause
//! `src/mame/capcom/commando.cpp`, copyright Nicola Salmoria):
//! - Main CPU: Zilog Z80 at 3.000 MHz (`12 MHz / 4`) with split opcode/data fetch
//!   (bitswap opcode encryption in `0x0000..=0xBFFF`, byte 0 unencrypted on official sets).
//! - Sound CPU: Zilog Z80 at 3.000 MHz (`12 MHz / 4`) driving dual Yamaha YM2203 (OPN)
//!   chips at 1.500 MHz (`12 MHz / 8`), 4 IRQs per frame via `OpnSoundBoard`.
//! - Video: 256x224 visible (`y = 16..240` of 256x256, vertical Rotate270, 59.6374 Hz):
//!   - 16x16 3bpp scrolling background tilemap (`32x32` column-major, colors `0..127`).
//!   - 16x16 4bpp buffered sprites (`0xFE00..=0xFF7F`, 96 entries, colors `128..191`, pen 15 transparent).
//!   - 8x8 2bpp foreground character layer (`32x32` row-major, colors `192..255`, pen 3 transparent).
//!   - 256-color RGB444 resistor-weighted bipolar PROM palette.
//! - Interrupts: 256-entry timing PROM (`irqprom`) fires main Z80 IM 0 vectors
//!   (`RST 08h` at scanline 109, `RST 10h` at scanline 240).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{Framebuffer, Palette};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    DecodedGfx, GfxLayout, OpnIrqMode, OpnMapKind, OpnSoundBoard, OpnSoundConfig, scale_cycles,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier for Capcom Commando hardware.
pub const DRIVER_ID: &str = "commando";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const TOTAL_LINES: u32 = 262;
const SOUND_CLOCK_HZ: u64 = 3_000_000;
const YM_CLOCK_HZ: u64 = 1_500_000;
const REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 262.0);
const MAIN_CYCLES_PER_FRAME: u64 = 50_304; // 3_000_000 / 59.63740458

const CHAR_PLANES: [usize; 2] = [4, 0];
const CHAR_X: [usize; 8] = [0, 1, 2, 3, 8, 9, 10, 11];
const CHAR_Y: [usize; 8] = [0, 16, 32, 48, 64, 80, 96, 112];

const TILE_X: [usize; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 128, 129, 130, 131, 132, 133, 134, 135];
const TILE_Y: [usize; 16] = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];

const SPRITE_X: [usize; 16] = [0, 1, 2, 3, 8, 9, 10, 11, 256, 257, 258, 259, 264, 265, 266, 267];
const SPRITE_Y: [usize; 16] =
    [0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240];

#[inline]
fn resistor_4bit(v: u8) -> u8 {
    let b0 = v & 1;
    let b1 = (v >> 1) & 1;
    let b2 = (v >> 2) & 1;
    let b3 = (v >> 3) & 1;
    0x0E * b0 + 0x1F * b1 + 0x43 * b2 + 0x8F * b3
}

fn decrypt_opcodes(rom: &[u8], encrypt_byte0: bool) -> Vec<u8> {
    let len = rom.len().min(0xC000);
    let mut out = vec![0xFF; 0xC000];
    for (addr, &src) in rom.iter().take(len).enumerate() {
        if addr == 0 && !encrypt_byte0 {
            out[addr] = src;
        } else {
            out[addr] = (src & 0x11) | ((src & 0xE0) >> 4) | ((src & 0x0E) << 4);
        }
    }
    out
}

fn flip_fb_180(fb: &mut Framebuffer) {
    let rgba = fb.rgba_mut();
    let total_px = rgba.len() / 4;
    for i in 0..(total_px / 2) {
        let j = total_px - 1 - i;
        let a = i * 4;
        let b = j * 4;
        for c in 0..4 {
            rgba.swap(a + c, b + c);
        }
    }
}

struct CommandoBus<'a> {
    rom: &'a [u8],
    opcodes: &'a [u8],
    fg_vram: &'a mut [u8; 0x400],
    fg_cram: &'a mut [u8; 0x400],
    bg_vram: &'a mut [u8; 0x400],
    bg_cram: &'a mut [u8; 0x400],
    work_ram: &'a mut [u8; 0x2000],
    sprite_buf: &'a mut [u8; 0x180],
    scroll_x: &'a mut [u8; 2],
    scroll_y: &'a mut [u8; 2],
    flip_screen: &'a mut bool,
    sound: &'a mut OpnSoundBoard,
    ports: [u8; 5],
    irq_pending: &'a mut bool,
    irq_vector: &'a mut u8,
}

impl Z80Bus for CommandoBus<'_> {
    fn fetch(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0xBFFF => self.opcodes.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => self.read(addr, _at),
        }
    }

    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0xBFFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0xC000 => self.ports[0],
            0xC001 => self.ports[1],
            0xC002 => self.ports[2],
            0xC003 => self.ports[3],
            0xC004 => self.ports[4],
            0xD000..=0xD3FF => self.fg_vram[usize::from(addr & 0x3FF)],
            0xD400..=0xD7FF => self.fg_cram[usize::from(addr & 0x3FF)],
            0xD800..=0xDBFF => self.bg_vram[usize::from(addr & 0x3FF)],
            0xDC00..=0xDFFF => self.bg_cram[usize::from(addr & 0x3FF)],
            0xE000..=0xFFFF => self.work_ram[usize::from(addr - 0xE000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC800 => self.sound.write_latch(val),
            0xC804 => {
                self.sound.set_reset((val & 0x10) != 0);
                *self.flip_screen = (val & 0x80) != 0;
            }
            0xC806 => {
                // Sprite DMA copies 0xFE00..=0xFF7F (work_ram[0x1E00..0x1F80]).
                self.sprite_buf.copy_from_slice(&self.work_ram[0x1E00..0x1F80]);
            }
            0xC808..=0xC809 => self.scroll_x[usize::from(addr - 0xC808)] = val,
            0xC80A..=0xC80B => self.scroll_y[usize::from(addr - 0xC80A)] = val,
            0xD000..=0xD3FF => self.fg_vram[usize::from(addr & 0x3FF)] = val,
            0xD400..=0xD7FF => self.fg_cram[usize::from(addr & 0x3FF)] = val,
            0xD800..=0xDBFF => self.bg_vram[usize::from(addr & 0x3FF)] = val,
            0xDC00..=0xDFFF => self.bg_cram[usize::from(addr & 0x3FF)] = val,
            0xE000..=0xFFFF => self.work_ram[usize::from(addr - 0xE000)] = val,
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

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        *self.irq_vector
    }
}

/// Emulated Capcom Commando arcade board.
pub struct CommandoDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    is_commandou: bool,
    main_rom: Vec<u8>,
    opcodes: Vec<u8>,
    irq_prom: [u8; 0x100],
    chars: DecodedGfx,
    tiles: DecodedGfx,
    sprites: DecodedGfx,
    palette: Palette,
    main_cpu: Z80Cpu,
    fg_vram: [u8; 0x400],
    fg_cram: [u8; 0x400],
    bg_vram: [u8; 0x400],
    bg_cram: [u8; 0x400],
    work_ram: [u8; 0x2000],
    sprite_buf: [u8; 0x180],
    scroll_x: [u8; 2],
    scroll_y: [u8; 2],
    flip_screen: bool,
    irq_pending: bool,
    irq_vector: u8,
    sound: OpnSoundBoard,
    fb: Framebuffer,
}

impl CommandoDriver {
    fn build_ports(&self, input: &FrameInput) -> [u8; 5] {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        // SYSTEM (0xC000), active-low.
        let mut system = 0xFFu8;
        if p1.has(ArcadePad::START) {
            system &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            system &= !0x02;
        }
        if p2.has(ArcadePad::COIN) {
            system &= !0x40;
        }
        if p1.has(ArcadePad::COIN) || p1.has(ArcadePad::SERVICE) {
            system &= !0x80;
        }

        // P1 (0xC001), active-low.
        let mut in_p1 = 0xFFu8;
        if p1.has(ArcadePad::RIGHT) {
            in_p1 &= !0x01;
        }
        if p1.has(ArcadePad::LEFT) {
            in_p1 &= !0x02;
        }
        if p1.has(ArcadePad::DOWN) {
            in_p1 &= !0x04;
        }
        if p1.has(ArcadePad::UP) {
            in_p1 &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            in_p1 &= !0x10;
        }
        if p1.has(ArcadePad::BTN2) {
            in_p1 &= !0x20;
        }

        // P2 (0xC002), active-low.
        let mut in_p2 = 0xFFu8;
        if p2.has(ArcadePad::RIGHT) {
            in_p2 &= !0x01;
        }
        if p2.has(ArcadePad::LEFT) {
            in_p2 &= !0x02;
        }
        if p2.has(ArcadePad::DOWN) {
            in_p2 &= !0x04;
        }
        if p2.has(ArcadePad::UP) {
            in_p2 &= !0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            in_p2 &= !0x10;
        }
        if p2.has(ArcadePad::BTN2) {
            in_p2 &= !0x20;
        }

        // DSW1 (0xC003): default 0xFF (Area 0, 3 lives, 1C/1C Coin B, 1C/1C Coin A).
        let dsw1 = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            0xFF
        };

        // DSW2 (0xC004): default 0x1F (Bonus 10K 50K+, Demo Sounds On / Service Off, Normal, Upright).
        let mut dsw2 = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            let diff_bit = match self.config.difficulty {
                Difficulty::Hard | Difficulty::Hardest => 0x00,
                _ => 0x10,
            };
            0x0F | diff_bit
        };
        if self.is_commandou && (input.service_active || p1.has(ArcadePad::TEST)) {
            dsw2 &= !0x08;
        }

        [system, in_p1, in_p2, dsw1, dsw2]
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);

        // 1. Background 16x16 tilemap (32x32 column-major = 512x512).
        let scroll_x = i32::from(u16::from_le_bytes(self.scroll_x));
        let scroll_y = i32::from(u16::from_le_bytes(self.scroll_y));
        for vis_y in 0..SCREEN_H as i32 {
            let map_y = (vis_y + 16 + scroll_y).rem_euclid(512);
            let tile_row = (map_y >> 4) as usize;
            let py_in_tile = (map_y & 15) as usize;
            for vis_x in 0..SCREEN_W as i32 {
                let map_x = (vis_x + scroll_x).rem_euclid(512);
                let tile_col = (map_x >> 4) as usize;
                let px_in_tile = (map_x & 15) as usize;

                let idx = tile_col * 32 + tile_row;
                let attr = self.bg_cram[idx];
                let code = usize::from(self.bg_vram[idx]) | (usize::from(attr & 0xC0) << 2);
                let color = usize::from(attr & 0x0F);
                let flip_x = (attr & 0x10) != 0;
                let flip_y = (attr & 0x20) != 0;

                let sx = if flip_x { 15 - px_in_tile } else { px_in_tile };
                let sy = if flip_y { 15 - py_in_tile } else { py_in_tile };
                let pen = self.tiles.tile(code)[sy * 16 + sx];
                let col = self.palette.get(color * 8 + usize::from(pen));
                self.fb.put_pixel_prio(vis_x, vis_y, col, 1);
            }
        }

        // 2. Buffered sprites (0x180 bytes = 96 sprites, drawn back-to-front).
        let mut offs = self.sprite_buf.len() as i32 - 4;
        while offs >= 0 {
            let o = offs as usize;
            let attr = self.sprite_buf[o + 1];
            let bank = (attr & 0xC0) >> 6;
            if bank < 3 {
                let code = usize::from(self.sprite_buf[o]) + 256 * usize::from(bank);
                let color = usize::from((attr & 0x30) >> 4);
                let flip_x = (attr & 0x04) != 0;
                let flip_y = (attr & 0x08) != 0;
                let sx = i32::from(self.sprite_buf[o + 3]) - (i32::from(attr & 0x01) << 8);
                let sy = i32::from(self.sprite_buf[o + 2]) - 16;

                let pixels = self.sprites.tile(code);
                self.fb.blit_indexed(
                    sx,
                    sy,
                    16,
                    16,
                    pixels,
                    &self.palette,
                    128 + color * 16,
                    Some(15),
                    flip_x,
                    flip_y,
                    2,
                );
            }
            offs -= 4;
        }

        // 3. Foreground 8x8 character layer (32x32 row-major, visible rows 2..30).
        for row in 2..30usize {
            let dst_y = (row as i32 - 2) * 8;
            for col in 0..32usize {
                let idx = row * 32 + col;
                let attr = self.fg_cram[idx];
                let code = usize::from(self.fg_vram[idx]) | (usize::from(attr & 0xC0) << 2);
                let color = usize::from(attr & 0x0F);
                let flip_x = (attr & 0x10) != 0;
                let flip_y = (attr & 0x20) != 0;
                let pixels = self.chars.tile(code);
                self.fb.blit_indexed(
                    (col as i32) * 8,
                    dst_y,
                    8,
                    8,
                    pixels,
                    &self.palette,
                    192 + color * 4,
                    Some(3),
                    flip_x,
                    flip_y,
                    3,
                );
            }
        }

        if self.flip_screen {
            flip_fb_180(&mut self.fb);
        }
    }
}

impl ArcadeDriver for CommandoDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Capcom Commando (Z80 3 MHz + Z80 3 MHz + 2x YM2203)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let ports = self.build_ports(input);
        let total_cycles = scale_cycles(MAIN_CYCLES_PER_FRAME, self.config.cpu_speed_percent);
        let mut prev_rel = 0u64;

        for scanline in 0..TOTAL_LINES {
            let irq_byte = self.irq_prom[(scanline & 0xFF) as usize];
            if (irq_byte & 0x08) != 0 {
                self.irq_pending = true;
                self.irq_vector = 0xC7 | ((irq_byte << 3) & 0x18);
            }

            let target_rel = total_cycles * u64::from(scanline + 1) / u64::from(TOTAL_LINES);
            let delta = target_rel - prev_rel;
            prev_rel = target_rel;

            let target_abs = self.main_cpu.cycles().saturating_add(delta);
            let mut bus = CommandoBus {
                rom: &self.main_rom,
                opcodes: &self.opcodes,
                fg_vram: &mut self.fg_vram,
                fg_cram: &mut self.fg_cram,
                bg_vram: &mut self.bg_vram,
                bg_cram: &mut self.bg_cram,
                work_ram: &mut self.work_ram,
                sprite_buf: &mut self.sprite_buf,
                scroll_x: &mut self.scroll_x,
                scroll_y: &mut self.scroll_y,
                flip_screen: &mut self.flip_screen,
                sound: &mut self.sound,
                ports,
                irq_pending: &mut self.irq_pending,
                irq_vector: &mut self.irq_vector,
            };
            self.main_cpu.run(&mut bus, target_abs);
        }

        let _ = self.sound.step_frame(render_audio);

        if render_video {
            self.render_frame();
        }
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.fg_vram.fill(0);
        self.fg_cram.fill(0);
        self.bg_vram.fill(0);
        self.bg_cram.fill(0);
        self.work_ram.fill(0);
        self.sprite_buf.fill(0);
        self.scroll_x = [0; 2];
        self.scroll_y = [0; 2];
        self.flip_screen = false;
        self.irq_pending = false;
        self.irq_vector = 0xFF;
        self.sound.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.sound.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CMND", 1, |io, _| {
            self.main_cpu.state(io);
            self.fg_vram.state(io);
            self.fg_cram.state(io);
            self.bg_vram.state(io);
            self.bg_cram.state(io);
            self.work_ram.state(io);
            self.sprite_buf.state(io);
            self.scroll_x.state(io);
            self.scroll_y.state(io);
            self.flip_screen.state(io);
            self.irq_pending.state(io);
            self.irq_vector.state(io);
            self.sound.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Constructs a Capcom Commando arcade board driver from a loaded ROM set.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = rom_set
        .region("maincpu")
        .ok_or_else(|| "commando: missing maincpu region".to_string())?
        .to_vec();
    let audio_rom = rom_set
        .region("audiocpu")
        .ok_or_else(|| "commando: missing audiocpu region".to_string())?
        .to_vec();
    let chars_rom =
        rom_set.region("chars").ok_or_else(|| "commando: missing chars region".to_string())?;
    let tiles_rom =
        rom_set.region("tiles").ok_or_else(|| "commando: missing tiles region".to_string())?;
    let sprites_rom =
        rom_set.region("sprites").ok_or_else(|| "commando: missing sprites region".to_string())?;
    let proms =
        rom_set.region("proms").ok_or_else(|| "commando: missing proms region".to_string())?;

    let mut irq_prom = [0u8; 0x100];
    if let Some(src) = rom_set.region("irqprom") {
        let n = src.len().min(0x100);
        irq_prom[..n].copy_from_slice(&src[..n]);
    } else {
        // Fallback timing matching vtb5.6l: RST 08h at line 109, RST 10h at line 240.
        irq_prom[109] = 0x09;
        irq_prom[240] = 0x0A;
    }

    let encrypt_byte0 = matches!(rom_set.desc.shortname, "commandob" | "sinvasnb" | "mercenario");
    let opcodes = decrypt_opcodes(&main_rom, encrypt_byte0);

    let chars = DecodedGfx::decode_count(
        chars_rom,
        &GfxLayout {
            width: 8,
            height: 8,
            plane_offsets: &CHAR_PLANES,
            x_offsets: &CHAR_X,
            y_offsets: &CHAR_Y,
            char_increment: 16 * 8,
        },
        chars_rom.len() / 16,
    );

    let tile_third_bits = (tiles_rom.len() / 3) * 8;
    let tile_planes = [0, tile_third_bits, tile_third_bits * 2];
    let tiles = DecodedGfx::decode_count(
        tiles_rom,
        &GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &tile_planes,
            x_offsets: &TILE_X,
            y_offsets: &TILE_Y,
            char_increment: 32 * 8,
        },
        (tiles_rom.len() / 3) / 32,
    );

    let spr_half_bits = (sprites_rom.len() / 2) * 8;
    let spr_planes = [spr_half_bits + 4, spr_half_bits, 4, 0];
    let sprites = DecodedGfx::decode_count(
        sprites_rom,
        &GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &spr_planes,
            x_offsets: &SPRITE_X,
            y_offsets: &SPRITE_Y,
            char_increment: 64 * 8,
        },
        (sprites_rom.len() / 2) / 64,
    );

    let mut palette = Palette::new(256);
    for i in 0..256 {
        let r = resistor_4bit(proms.get(i).copied().unwrap_or(0));
        let g = resistor_4bit(proms.get(256 + i).copied().unwrap_or(0));
        let b = resistor_4bit(proms.get(512 + i).copied().unwrap_or(0));
        palette.set_rgb(i, r, g, b);
    }

    let sound = OpnSoundBoard::new(
        audio_rom,
        OpnSoundConfig {
            cpu_clock_hz: SOUND_CLOCK_HZ,
            ym_clock_hz: YM_CLOCK_HZ,
            refresh_hz: REFRESH_HZ,
            map_kind: OpnMapKind::Commando,
            irq_mode: OpnIrqMode::Periodic(4),
            ym_readable: false,
            avengers_ack: false,
            gain_q8: 256,
        },
    );

    let mut driver = CommandoDriver {
        desc: rom_set.desc,
        config: *config,
        is_commandou: rom_set.desc.shortname == "commandou",
        main_rom,
        opcodes,
        irq_prom,
        chars,
        tiles,
        sprites,
        palette,
        main_cpu: crate::z80::power_on(),
        fg_vram: [0; 0x400],
        fg_cram: [0; 0x400],
        bg_vram: [0; 0x400],
        bg_cram: [0; 0x400],
        work_ram: [0; 0x2000],
        sprite_buf: [0; 0x180],
        scroll_x: [0; 2],
        scroll_y: [0; 2],
        flip_screen: false,
        irq_pending: false,
        irq_vector: 0xFF,
        sound,
        fb: Framebuffer::new(SCREEN_W, SCREEN_H),
    };
    driver.reset();
    Ok(Box::new(driver))
}
