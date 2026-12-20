//! Konami Jackal / Top Gunner (`GX631`, 1986) arcade board driver.
//!
//! Hardware architecture derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/konami/jackal.cpp`
//! - `src/mame/konami/konamipt.h`
//!
//! Hardware overview:
//! - Main CPU: Motorola MC6809E @ 1.536 MHz (`18.432 MHz / 12`), 2 x 32 KiB ROM bank (`0x4000..=0xBFFF`)
//! - Slave CPU: Motorola MC6809E @ 1.536 MHz (`18.432 MHz / 12`), shared RAM (`0x6060..=0x7FFF`),
//!   palette RAM (`0x4000..=0x43FF`), and YM2151 sound
//! - Video: Dual Konami `K005885` merged into an 8bpp 32x32 scrolling background tilemap plus two
//!   4bpp sprite planes with 2 x 256-byte color lookup PROMs and 512-entry little-endian `xBGR555` palette
//! - Audio: Yamaha YM2151 (OPM) stereo @ 3.579545 MHz
//! - Screen: `240 x 224` visible (`256 x 256` total, visarea `8..248, 16..240`, `60.0 Hz`, `Rotate90`)

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu, cc as m6809_cc};
use forge_state::{StateIo, Stateful};

use super::common::{
    STICK_DEADZONE, Ym2151Runner, frame_audio_samples, read_pad_with_stick, scale_cycles,
};
use crate::konami::chips::{GfxBank, K005885, KonamiPalFormat, KonamiPalette, KonamiSurface};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Konami Jackal / Top Gunner.
pub const DRIVER_ID: &str = "jackal";

const CPU_CLOCK_HZ: u64 = 18_432_000 / 12; // 1.536 MHz MC6809E
const YM2151_CLOCK_HZ: u32 = 3_579_545;
const SCREEN_W: u32 = 240;
const SCREEN_H: u32 = 224;
const REFRESH_HZ: f64 = 60.0;
const SLICES_PER_FRAME: usize = 100;
const CYCLES_PER_SLICE: u64 = CPU_CLOCK_HZ / (60 * SLICES_PER_FRAME as u64);

fn decode_jackal_chars_8bpp(rom: &[u8]) -> GfxBank {
    let half = rom.len() / 2;
    let count = (rom.len() / 4) / 32;
    let mut pixels = vec![0u8; count * 64];
    for c in 0..count {
        let off0 = c * 32;
        let off1 = half + off0;
        let dst = &mut pixels[c * 64..(c + 1) * 64];
        for i in 0..32 {
            let b0 = rom.get(off0 + i).copied().unwrap_or(0);
            let b1 = rom.get(off1 + i).copied().unwrap_or(0);
            dst[i * 2] = (b0 & 0xF0) | (b1 >> 4);
            dst[i * 2 + 1] = ((b0 & 0x0F) << 4) | (b1 & 0x0F);
        }
    }
    GfxBank { width: 8, height: 8, count, granularity: 256, pixels }
}

fn decode_konami_16x16_4bpp(rom: &[u8]) -> GfxBank {
    let count = rom.len() / 128;
    let mut pixels = vec![0u8; count * 256];
    for c in 0..count {
        let src = &rom[c * 128..(c + 1) * 128];
        let dst = &mut pixels[c * 256..(c + 1) * 256];
        for qy in 0..2 {
            for qx in 0..2 {
                let q_off = qy * 64 + qx * 32;
                for y in 0..8 {
                    let row_off = q_off + y * 4;
                    let dy = (qy * 8 + y) * 16 + qx * 8;
                    for bx in 0..4 {
                        let b = src[row_off + bx];
                        dst[dy + bx * 2] = (b >> 4) & 0x0F;
                        dst[dy + bx * 2 + 1] = b & 0x0F;
                    }
                }
            }
        }
    }
    GfxBank { width: 16, height: 16, count, granularity: 16, pixels }
}

struct BoardState {
    is_rotary: bool,
    main_rom: Vec<u8>,
    slave_rom: Vec<u8>,
    proms: Vec<u8>,
    shared_ram: [u8; 0x1FA0],
    slave_ram: [u8; 0x60],
    scroll_ram: [[u8; 0x40]; 2],
    video_ram: [[u8; 0x1000]; 2],
    sprite_ram: [[u8; 0x1000]; 2],
    k005885: K005885,
    palette: KonamiPalette,
    ym: Ym2151Runner,
    main_bank: u8,
    sprite_bank: u8,
    video_scroll_bank: u8,
    irq_enable: bool,
    main_irq_pending: bool,
    dial_pos: [u8; 2],
    prev_rot_btns: [u8; 2],
    input: FrameInput,
    config: DriverConfig,
}

impl BoardState {
    fn update_rotary(&mut self) {
        if !self.is_rotary {
            return;
        }
        for p in 0..2 {
            let pad = read_pad_with_stick(&self.input, p);
            let mut cur_btns = 0u8;
            if pad.has(ArcadePad::BTN3) {
                cur_btns |= 1;
            }
            if pad.has(ArcadePad::BTN4) {
                cur_btns |= 2;
            }
            let rising = cur_btns & !self.prev_rot_btns[p];
            self.prev_rot_btns[p] = cur_btns;
            if (rising & 1) != 0 {
                self.dial_pos[p] = self.dial_pos[p].wrapping_sub(1) & 7;
            }
            if (rising & 2) != 0 {
                self.dial_pos[p] = self.dial_pos[p].wrapping_add(1) & 7;
            }

            if let Some(axes) = self.input.axes.get(p) {
                let rx = axes[2];
                let ry = axes[3];
                if rx.abs() > STICK_DEADZONE || ry.abs() > STICK_DEADZONE {
                    // Quantize right analog stick to 8 rotary turret directions.
                    let angle = f64::from(rx).atan2(f64::from(ry));
                    let sector =
                        ((angle / (std::f64::consts::PI / 4.0)).round() as i32).rem_euclid(8);
                    self.dial_pos[p] = sector as u8;
                }
            }
        }
    }

    fn dsw1_r(&self) -> u8 {
        if self.config.free_play { 0xF0 } else { 0xFF }
    }

    fn dsw2_r(&self) -> u8 {
        // 3 lives (0x02), Unused (0x04), Bonus 30K/150K (0x18), Demo Sounds On (0x00).
        let diff = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Default | Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        0x1E | diff
    }

    fn in0_r(&self) -> u8 {
        let p1 = read_pad_with_stick(&self.input, 0);
        let p2 = read_pad_with_stick(&self.input, 1);
        let mut val = if self.is_rotary { 0xFFu8 } else { 0x3Fu8 };
        if p1.has(ArcadePad::COIN) {
            val &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            val &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) || self.input.service_active {
            val &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            val &= !0x08;
        }
        if p2.has(ArcadePad::START) {
            val &= !0x10;
        }
        val
    }

    fn player_r(&self, player: usize) -> u8 {
        let pad = read_pad_with_stick(&self.input, player);
        let mut val = 0xFFu8;
        if pad.has(ArcadePad::LEFT) {
            val &= !0x01;
        }
        if pad.has(ArcadePad::RIGHT) {
            val &= !0x02;
        }
        if pad.has(ArcadePad::UP) {
            val &= !0x04;
        }
        if pad.has(ArcadePad::DOWN) {
            val &= !0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            val &= !0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            val &= !0x20;
        }
        val
    }

    fn rotary_r(&self, offset: usize) -> u8 {
        let pos = if self.is_rotary { self.dial_pos[offset & 1] & 7 } else { 0 };
        !(1u8 << pos)
    }
}

struct MainBus<'a> {
    st: &'a mut BoardState,
}

impl M6809Bus for MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0003 => self.st.k005885.read(usize::from(addr)),
            0x0010 => self.st.dsw1_r(),
            0x0011 => self.st.player_r(0),
            0x0012 => self.st.player_r(1),
            0x0013 => self.st.in0_r(),
            0x0014..=0x0015 => self.st.rotary_r(usize::from(addr - 0x0014)),
            0x0018 => self.st.dsw2_r(),
            0x0020..=0x005F => {
                let bank = usize::from(self.st.video_scroll_bank & 1);
                self.st.scroll_ram[bank][usize::from(addr - 0x0020)]
            }
            0x0060..=0x1FFF => self.st.shared_ram[usize::from(addr - 0x0060)],
            0x2000..=0x2FFF => {
                let bank = usize::from(self.st.video_scroll_bank & 1);
                self.st.video_ram[bank][usize::from(addr - 0x2000)]
            }
            0x3000..=0x3FFF => {
                let bank = usize::from(self.st.sprite_bank & 1);
                self.st.sprite_ram[bank][usize::from(addr - 0x3000)]
            }
            0x4000..=0xBFFF => {
                let idx = 0x4000
                    + usize::from(self.st.main_bank & 1) * 0x8000
                    + usize::from(addr - 0x4000);
                self.st.main_rom.get(idx).copied().unwrap_or(0xFF)
            }
            0xC000..=0xFFFF => {
                self.st.main_rom.get(usize::from(addr - 0xC000)).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x0003 => self.st.k005885.write(usize::from(addr), val),
            0x0004 => {
                self.st.irq_enable = (val & 0x02) != 0;
                self.st.k005885.flipscreen = (val & 0x08) != 0;
            }
            0x0019 => {
                // Watchdog reset.
            }
            0x001C => {
                self.st.sprite_bank = (val >> 3) & 1;
                self.st.video_scroll_bank = (val >> 4) & 1;
                self.st.main_bank = (val >> 5) & 1;
            }
            0x0020..=0x005F => {
                let bank = usize::from(self.st.video_scroll_bank & 1);
                self.st.scroll_ram[bank][usize::from(addr - 0x0020)] = val;
            }
            0x0060..=0x1FFF => self.st.shared_ram[usize::from(addr - 0x0060)] = val,
            0x2000..=0x2FFF => {
                let bank = usize::from(self.st.video_scroll_bank & 1);
                self.st.video_ram[bank][usize::from(addr - 0x2000)] = val;
            }
            0x3000..=0x3FFF => {
                let bank = usize::from(self.st.sprite_bank & 1);
                self.st.sprite_ram[bank][usize::from(addr - 0x3000)] = val;
            }
            _ => {}
        }
    }
}

struct SlaveBus<'a> {
    st: &'a mut BoardState,
}

impl M6809Bus for SlaveBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x2000..=0x2001 => self.st.ym.chip.read_port((addr & 1) as u8),
            0x4000..=0x43FF => self.st.palette.read_u8(usize::from(addr - 0x4000)),
            0x6000..=0x605F => self.st.slave_ram[usize::from(addr - 0x6000)],
            0x6060..=0x7FFF => self.st.shared_ram[usize::from(addr - 0x6060)],
            0x8000..=0xFFFF => {
                self.st.slave_rom.get(usize::from(addr - 0x8000)).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x2000..=0x2001 => self.st.ym.chip.write_port((addr & 1) as u8, val),
            0x4000..=0x43FF => self.st.palette.write_u8(usize::from(addr - 0x4000), val),
            0x6000..=0x605F => self.st.slave_ram[usize::from(addr - 0x6000)] = val,
            0x6060..=0x7FFF => self.st.shared_ram[usize::from(addr - 0x6060)] = val,
            _ => {}
        }
    }
}

struct JackalDriver {
    desc: &'static RomSetDesc,
    main_cpu: M6809Cpu,
    slave_cpu: M6809Cpu,
    st: BoardState,
    bg_gfx: GfxBank,
    spr16_gfx: [GfxBank; 2],
    spr8_gfx: [GfxBank; 2],
    surface: KonamiSurface,
    mixer: AudioMixer,
    main_cycle_rem: i64,
    slave_cycle_rem: i64,
}

impl JackalDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let slave_rom = rom_set.require_region("slave")?.to_vec();
        let gfx_rom = rom_set.require_region("gfx")?;
        let proms = rom_set.require_region("proms")?.to_vec();

        let bg_gfx = decode_jackal_chars_8bpp(gfx_rom);
        let spr0_slice = gfx_rom.get(0x20000..0x40000).unwrap_or(&[]);
        let spr1_slice = gfx_rom.get(0x60000..0x80000).unwrap_or(&[]);
        let spr16_gfx =
            [decode_konami_16x16_4bpp(spr0_slice), decode_konami_16x16_4bpp(spr1_slice)];
        let spr8_gfx = [
            GfxBank::decode_packed_4bpp_8x8(spr0_slice),
            GfxBank::decode_packed_4bpp_8x8(spr1_slice),
        ];

        let is_rotary = matches!(rom_set.desc.shortname, "jackalr" | "jackalbl" | "topgunbl");

        let st = BoardState {
            is_rotary,
            main_rom,
            slave_rom,
            proms,
            shared_ram: [0; 0x1FA0],
            slave_ram: [0; 0x60],
            scroll_ram: [[0; 0x40]; 2],
            video_ram: [[0; 0x1000]; 2],
            sprite_ram: [[0; 0x1000]; 2],
            k005885: K005885::new(),
            palette: KonamiPalette::new(0x200, KonamiPalFormat::Xbgr555Le),
            ym: Ym2151Runner::new(YM2151_CLOCK_HZ),
            main_bank: 0,
            sprite_bank: 0,
            video_scroll_bank: 0,
            irq_enable: false,
            main_irq_pending: false,
            dial_pos: [0; 2],
            prev_rot_btns: [0; 2],
            input: FrameInput::default(),
            config: *config,
        };

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: M6809Cpu::new(),
            slave_cpu: M6809Cpu::new(),
            st,
            bg_gfx,
            spr16_gfx,
            spr8_gfx,
            surface: KonamiSurface::new(SCREEN_W, SCREEN_H, 8, 16),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            main_cycle_rem: 0,
            slave_cycle_rem: 0,
        };
        drv.reset();
        Ok(drv)
    }

    fn run_main_cycles(&mut self, cycles: u64) {
        let mut budget = (cycles as i64) + self.main_cycle_rem;
        while budget > 0 {
            let pre_irq_enabled = (self.main_cpu.cc & m6809_cc::I) == 0;
            self.main_cpu.set_irq(self.st.main_irq_pending);
            let will_take_irq = self.st.main_irq_pending && pre_irq_enabled;
            let mut bus = MainBus { st: &mut self.st };
            let used = self.main_cpu.step(&mut bus);
            if will_take_irq {
                self.st.main_irq_pending = false;
                self.main_cpu.set_irq(false);
            }
            budget -= i64::from(used);
        }
        self.main_cycle_rem = budget;
    }

    fn run_slave_cycles(&mut self, cycles: u64) {
        let mut budget = (cycles as i64) + self.slave_cycle_rem;
        while budget > 0 {
            let mut bus = SlaveBus { st: &mut self.st };
            let used = self.slave_cpu.step(&mut bus);
            budget -= i64::from(used);
        }
        self.slave_cycle_rem = budget;
    }

    fn draw_background(&mut self) {
        let vctrl = self.st.k005885.ctrl;
        let flip = self.st.k005885.flipscreen;
        let row_scroll = (vctrl[2] & 0x0A) == 0x0A;
        let col_scroll = (vctrl[2] & 0x06) == 0x06;
        let base_sy = i32::from(vctrl[0]);
        let base_sx = i32::from(vctrl[1]);
        let w = self.surface.width as i32;
        let h = self.surface.height as i32;

        for sy in 0..h {
            let vy =
                if flip { 255 - (sy + self.surface.origin_y) } else { sy + self.surface.origin_y };
            let row_sx = if row_scroll {
                i32::from(self.st.scroll_ram[0][((vy >> 3) & 0x1F) as usize])
            } else {
                base_sx
            };
            for sx in 0..w {
                let vx = if flip {
                    255 - (sx + self.surface.origin_x)
                } else {
                    sx + self.surface.origin_x
                };
                let col_sy = if col_scroll {
                    i32::from(self.st.scroll_ram[0][((vx >> 3) & 0x1F) as usize])
                } else {
                    base_sy
                };
                let map_x = (vx.wrapping_add(row_sx)) & 0xFF;
                let map_y = (vy.wrapping_add(col_sy)) & 0xFF;
                let tile_idx = (((map_y >> 3) & 0x1F) << 5 | ((map_x >> 3) & 0x1F)) as usize;
                let attr = self.st.video_ram[0][tile_idx];
                let code = usize::from(self.st.video_ram[0][0x400 + tile_idx])
                    + (usize::from(attr & 0xC0) << 2)
                    + (usize::from(attr & 0x30) << 6);
                let fx = (attr & 0x10) != 0;
                let fy = (attr & 0x20) != 0;
                let tile = self.bg_gfx.tile(code);
                if tile.len() < 64 {
                    continue;
                }
                let tx = (map_x & 7) as usize;
                let ty = (map_y & 7) as usize;
                let px = if fx { 7 - tx } else { tx };
                let py = if fy { 7 - ty } else { ty };
                let pen = usize::from(tile[py * 8 + px]);
                let rgba = self.st.palette.get(pen | 0x100);
                self.surface.put_tile_pixel(sx as usize, sy as usize, rgba, 0, 0xFF);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn blit_sprite_tile(
        surface: &mut KonamiSurface,
        gfx: &GfxBank,
        palette: &KonamiPalette,
        proms: &[u8],
        bank_idx: usize,
        code: usize,
        color: usize,
        flipx: bool,
        flipy: bool,
        dx: i32,
        dy: i32,
    ) {
        let tile = gfx.tile(code);
        let tw = gfx.width;
        let th = gfx.height;
        if tile.len() < tw * th {
            return;
        }
        let prom_base = bank_idx * 0x100 + color * 16;
        let pal_hi = if bank_idx == 1 { 0x10 } else { 0x00 };
        let screen_x = dx - surface.origin_x;
        let screen_y = dy - surface.origin_y;
        let w = surface.width as i32;
        let h = surface.height as i32;

        for py in 0..th {
            let dst_y = screen_y + py as i32;
            if dst_y < 0 || dst_y >= h {
                continue;
            }
            let src_y = if flipy { th - 1 - py } else { py };
            for px in 0..tw {
                let dst_x = screen_x + px as i32;
                if dst_x < 0 || dst_x >= w {
                    continue;
                }
                let src_x = if flipx { tw - 1 - px } else { px };
                let pen = tile[src_y * tw + src_x];
                if pen == 0 {
                    continue;
                }
                let mapped = usize::from(
                    proms.get(prom_base + usize::from(pen)).copied().unwrap_or(0) & 0x0F,
                ) | pal_hi;
                let rgba = palette.get(mapped);
                surface.put_sprite_pixel(dst_x as usize, dst_y as usize, rgba, 0, false);
            }
        }
    }

    fn draw_sprites_region(&mut self, sram_idx: usize, length: usize, bank_idx: usize) {
        let base_off = if (self.st.k005885.ctrl[3] & 0x08) != 0 { 0x800 } else { 0 };
        let flip = self.st.k005885.flipscreen;
        let spr16 = &self.spr16_gfx[bank_idx];
        let spr8 = &self.spr8_gfx[bank_idx];
        let mut offs = 0usize;

        while offs < length {
            let s = &self.st.sprite_ram[sram_idx][base_off + offs..base_off + offs + 5];
            let sn1 = usize::from(s[0]);
            let sn2 = usize::from(s[1]);
            let mut sy = i32::from(s[2]);
            let mut sx = i32::from(s[3]);
            let attr = s[4];
            let mut flipx = (attr & 0x20) != 0;
            let mut flipy = (attr & 0x40) != 0;
            let color = (sn2 & 0xF0) >> 4;

            if (attr & 0x01) != 0 {
                sx -= 256;
            }
            if sy > 0xF0 {
                sy -= 256;
            }
            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            if (attr & 0x0C) != 0 {
                let spritenum = sn1 * 4 + ((sn2 & 0x0C) >> 2) + ((sn2 & 0x03) << 10);
                let mut mod_off = -8;
                if flip {
                    sx += 8;
                    sy -= 8;
                    mod_off = 8;
                }
                match attr & 0x0C {
                    0x0C => {
                        if flip {
                            sy += 16;
                        }
                        Self::blit_sprite_tile(
                            &mut self.surface,
                            spr8,
                            &self.st.palette,
                            &self.st.proms,
                            bank_idx,
                            spritenum,
                            color,
                            flipx,
                            flipy,
                            sx,
                            sy,
                        );
                    }
                    0x08 => {
                        sy += 8;
                        Self::blit_sprite_tile(
                            &mut self.surface,
                            spr8,
                            &self.st.palette,
                            &self.st.proms,
                            bank_idx,
                            spritenum,
                            color,
                            flipx,
                            flipy,
                            sx,
                            sy,
                        );
                        Self::blit_sprite_tile(
                            &mut self.surface,
                            spr8,
                            &self.st.palette,
                            &self.st.proms,
                            bank_idx,
                            spritenum.wrapping_sub(2) % spr8.count.max(1),
                            color,
                            flipx,
                            flipy,
                            sx,
                            sy + mod_off,
                        );
                    }
                    0x04 => {
                        Self::blit_sprite_tile(
                            &mut self.surface,
                            spr8,
                            &self.st.palette,
                            &self.st.proms,
                            bank_idx,
                            spritenum,
                            color,
                            flipx,
                            flipy,
                            sx,
                            sy,
                        );
                        Self::blit_sprite_tile(
                            &mut self.surface,
                            spr8,
                            &self.st.palette,
                            &self.st.proms,
                            bank_idx,
                            spritenum + 1,
                            color,
                            flipx,
                            flipy,
                            sx + mod_off,
                            sy,
                        );
                    }
                    _ => {}
                }
            } else {
                let spritenum = sn1 + ((sn2 & 0x03) << 8);
                if (attr & 0x10) != 0 {
                    if flip {
                        sx -= 16;
                        sy -= 16;
                    }
                    let coords = [
                        (
                            spritenum,
                            if flipx { sx + 16 } else { sx },
                            if flipy { sy + 16 } else { sy },
                        ),
                        (
                            spritenum + 1,
                            if flipx { sx } else { sx + 16 },
                            if flipy { sy + 16 } else { sy },
                        ),
                        (
                            spritenum + 2,
                            if flipx { sx + 16 } else { sx },
                            if flipy { sy } else { sy + 16 },
                        ),
                        (
                            spritenum + 3,
                            if flipx { sx } else { sx + 16 },
                            if flipy { sy } else { sy + 16 },
                        ),
                    ];
                    for (code, dx, dy) in coords {
                        Self::blit_sprite_tile(
                            &mut self.surface,
                            spr16,
                            &self.st.palette,
                            &self.st.proms,
                            bank_idx,
                            code,
                            color,
                            flipx,
                            flipy,
                            dx,
                            dy,
                        );
                    }
                } else {
                    Self::blit_sprite_tile(
                        &mut self.surface,
                        spr16,
                        &self.st.palette,
                        &self.st.proms,
                        bank_idx,
                        spritenum,
                        color,
                        flipx,
                        flipy,
                        sx,
                        sy,
                    );
                }
            }

            offs += 5;
        }
    }

    fn render_video(&mut self) {
        self.draw_background();
        self.draw_sprites_region(1, 0x0F5, 1);
        self.draw_sprites_region(0, 0x500, 0);
    }
}

impl ArcadeDriver for JackalDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX631: 2x MC6809E @ 1.536 MHz, Dual K005885 (8bpp BG + Dual Sprite), YM2151"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        self.st.update_rotary();
        let out_samples = frame_audio_samples(self.mixer.sample_rate(), REFRESH_HZ);
        self.mixer.begin_frame(out_samples);
        self.st.ym.begin_frame();

        let main_per_slice = scale_cycles(CYCLES_PER_SLICE, self.st.config.cpu_speed_percent);
        let ym_clocks_per_slice =
            f64::from(YM2151_CLOCK_HZ) / (REFRESH_HZ * SLICES_PER_FRAME as f64);

        for slice in 0..SLICES_PER_FRAME {
            if slice == 87 && self.st.irq_enable {
                self.st.main_irq_pending = true;
                self.slave_cpu.set_nmi(true);
                self.slave_cpu.set_nmi(false);
            }
            self.run_main_cycles(main_per_slice);
            self.run_slave_cycles(CYCLES_PER_SLICE);
            self.st.ym.advance(ym_clocks_per_slice, render_audio);
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.st.ym.mix_into(&mut self.mixer, route(0.50, YM2151));
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.st.shared_ram.fill(0);
        self.st.slave_ram.fill(0);
        for bank in &mut self.st.scroll_ram {
            bank.fill(0);
        }
        for bank in &mut self.st.video_ram {
            bank.fill(0);
        }
        for bank in &mut self.st.sprite_ram {
            bank.fill(0);
        }
        self.st.k005885.reset();
        self.st.palette.reset();
        self.st.ym.reset();
        self.st.main_bank = 0;
        self.st.sprite_bank = 0;
        self.st.video_scroll_bank = 0;
        self.st.irq_enable = false;
        self.st.main_irq_pending = false;
        self.st.dial_pos = [0; 2];
        self.st.prev_rot_btns = [0; 2];
        self.main_cycle_rem = 0;
        self.slave_cycle_rem = 0;
        self.mixer.reset();
        {
            let mut bus = MainBus { st: &mut self.st };
            self.main_cpu.reset(&mut bus);
        }
        {
            let mut bus = SlaveBus { st: &mut self.st };
            self.slave_cpu.reset(&mut bus);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.st.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"JCKL", 1, |io, _| {
            self.main_cpu.state(io);
            self.slave_cpu.state(io);
            io.bytes(&mut self.st.shared_ram);
            io.bytes(&mut self.st.slave_ram);
            for bank in &mut self.st.scroll_ram {
                io.bytes(bank);
            }
            for bank in &mut self.st.video_ram {
                io.bytes(bank);
            }
            for bank in &mut self.st.sprite_ram {
                io.bytes(bank);
            }
            self.st.k005885.state(io);
            self.st.palette.state(io);
            self.st.ym.state(io);
            self.st.main_bank.state(io);
            self.st.sprite_bank.state(io);
            self.st.video_scroll_bank.state(io);
            self.st.irq_enable.state(io);
            self.st.main_irq_pending.state(io);
            io.bytes(&mut self.st.dial_pos);
            io.bytes(&mut self.st.prev_rot_btns);
            self.main_cycle_rem.state(io);
            self.slave_cycle_rem.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.st.shared_ram)
    }
}

/// Instantiates a Jackal / Top Gunner board driver.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(JackalDriver::new(rom_set, config)?))
}
