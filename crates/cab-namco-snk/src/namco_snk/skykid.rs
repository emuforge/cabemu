//! Namco Sky Kid / Dragon Buster arcade board driver (`namco/skykid.cpp`).
//!
//! Hardware architecture:
//! - Main CPU: Motorola MC6809E at `1.536 MHz` (`49.152 MHz / 32`) with 2x 8 KiB banked ROMs;
//! - Sound/I/O MCU: Hitachi HD63701V0 (`forge-m6800`, `1.536 MHz` E-clock) running the
//!   real `cus63-63a1.mcu` or `cus60-60a1.mcu` internal ROM (`0xF000..=0xFFFF`) and external
//!   `mcusub` ROM (`0x8000..=0x9FFF`) with multiplexed Port 1 I/O selection;
//! - Sound: Namco CUS30 8-voice wavetable sound generator (`24,000 Hz`, `forge-namco-wsg`);
//! - Video: `288x224` (`60.606 Hz`), scrolling `64x32` 2bpp background tilemap, `36x28` 2bpp
//!   text layer with per-category priority, and 3bpp `16x16`/`32x32` sprites.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{NAMCO_15XX, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m6800::{
    Bus as M6800Bus, Cpu as M6800, Variant as M6800Variant, cc as m6800_cc, tcsr as m6800_tcsr,
};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809};
use forge_namco_wsg::NamcoWsg;
use forge_state::{StateIo, Stateful};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Namco Sky Kid / Dragon Buster.
pub const DRIVER_ID: &str = "skykid";

const SCREEN_W: usize = 288;
const SCREEN_H: usize = 224;
const CPU_CYCLES_PER_FRAME: u32 = 25_344;
const SLICES_PER_FRAME: usize = 64;
const CYCLES_PER_SLICE: u32 = CPU_CYCLES_PER_FRAME / SLICES_PER_FRAME as u32;
const WSG_RATE_HZ: u64 = 24_000;
const REFRESH_HZ_NUM: u64 = 49_152_000 / 8;
const REFRESH_HZ_DEN: u64 = 384 * 264;

struct SkykidShared {
    main_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    mcu_sub_rom: Vec<u8>,
    videoram: [u8; 0x1000],
    textram: [u8; 0x800],
    spriteram: [u8; 0x1800],
    mcu_ram: [u8; 0x800],
    cus30_shared: [u8; 0x400],
    wsg: NamcoWsg,
    rom_bank: u8,
    scroll_x: u16,
    scroll_y: u16,
    priority: u8,
    flip_screen: bool,
    main_irq_mask: bool,
    mcu_irq_mask: bool,
    mcu_reset: bool,
    mcu_reset_edge: bool,
    clear_main_irq: bool,
    clear_mcu_irq: bool,
    inputport_sel: u8,
    dswa: u8,
    dswb: u8,
    in_btn2: u8,
    in_sys: u8,
    in_p1: u8,
    in_p2: u8,
}

impl SkykidShared {
    fn cus30_read(&self, offset: u16) -> u8 {
        let off = offset & 0x3FF;
        if off < 0x140 { self.wsg.read_cus30(off) } else { self.cus30_shared[usize::from(off)] }
    }

    fn cus30_write(&mut self, offset: u16, val: u8) {
        let off = offset & 0x3FF;
        self.cus30_shared[usize::from(off)] = val;
        if off < 0x140 {
            self.wsg.write_cus30(off, val);
        }
    }

    fn read_selected_input(&self) -> u8 {
        match self.inputport_sel {
            0x00 => (self.dswb & 0xF8) >> 3,
            0x01 => ((self.dswb & 0x07) << 2) | ((self.dswa & 0xC0) >> 6),
            0x02 => (self.dswa & 0x3E) >> 1,
            0x03 => ((self.dswa & 0x01) << 4) | (self.in_btn2 & 0x0F),
            0x04 => self.in_sys,
            0x05 => self.in_p2,
            0x06 => self.in_p1,
            _ => 0xFF,
        }
    }
}

struct MainBus<'a> {
    shared: &'a mut SkykidShared,
}

impl M6809Bus for MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1FFF => {
                let off =
                    0x10000 + usize::from(self.shared.rom_bank & 1) * 0x2000 + usize::from(addr);
                self.shared.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x2000..=0x2FFF => self.shared.videoram[usize::from(addr - 0x2000)],
            0x4000..=0x47FF => self.shared.textram[usize::from(addr - 0x4000)],
            0x4800..=0x5FFF => self.shared.spriteram[usize::from(addr - 0x4800)],
            0x6800..=0x6BFF => self.shared.cus30_read(addr - 0x6800),
            0x7800..=0x7FFF => 0xFF, // watchdog
            0x8000..=0xFFFF => self.shared.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x2000..=0x2FFF => self.shared.videoram[usize::from(addr - 0x2000)] = val,
            0x4000..=0x47FF => self.shared.textram[usize::from(addr - 0x4000)] = val,
            0x4800..=0x5FFF => self.shared.spriteram[usize::from(addr - 0x4800)] = val,
            0x6000..=0x60FF => self.shared.scroll_y = addr - 0x6000,
            0x6200..=0x63FF => self.shared.scroll_x = addr - 0x6200,
            0x6800..=0x6BFF => self.shared.cus30_write(addr - 0x6800, val),
            0x7000..=0x7FFF => {
                let enable = ((addr - 0x7000) & 0x0800) == 0;
                self.shared.main_irq_mask = enable;
                if !enable {
                    self.shared.clear_main_irq = true;
                }
            }
            0x8000..=0x8FFF => {
                let run = ((addr - 0x8000) & 0x0800) == 0;
                if self.shared.mcu_reset && run {
                    self.shared.mcu_reset_edge = true;
                }
                self.shared.mcu_reset = !run;
            }
            0x9000..=0x9FFF => {
                self.shared.rom_bank = u8::from(((addr - 0x9000) & 0x0800) == 0);
            }
            0xA000..=0xA001 => {
                self.shared.priority = val;
                self.shared.flip_screen = (addr & 1) != 0;
            }
            _ => {}
        }
    }
}

struct McuBus<'a> {
    shared: &'a mut SkykidShared,
}

impl M6800Bus for McuBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x1000..=0x13FF => self.shared.cus30_read(addr - 0x1000),
            0x8000..=0x9FFF => {
                self.shared.mcu_sub_rom.get(usize::from(addr - 0x8000)).copied().unwrap_or(0xFF)
            }
            0xC000..=0xC7FF => self.shared.mcu_ram[usize::from(addr - 0xC000)],
            0xF000..=0xFFFF => {
                self.shared.mcu_rom.get(usize::from(addr - 0xF000)).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x1000..=0x13FF => self.shared.cus30_write(addr - 0x1000, val),
            0x2000..=0x3FFF => {}
            0x4000..=0x7FFF => {
                let enable = ((addr - 0x4000) & 0x2000) == 0;
                self.shared.mcu_irq_mask = enable;
                if !enable {
                    self.shared.clear_mcu_irq = true;
                }
            }
            0xC000..=0xC7FF => self.shared.mcu_ram[usize::from(addr - 0xC000)] = val,
            _ => {}
        }
    }

    fn read_port(&mut self, port: u8) -> u8 {
        match port {
            1 => self.shared.read_selected_input(),
            2 => 0xFF,
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, val: u8) {
        if port == 1 && (val & 0xE0) == 0x60 {
            self.shared.inputport_sel = val & 0x07;
        }
    }
}

/// Namco Sky Kid / Dragon Buster board driver.
pub struct SkykidDriver {
    desc: &'static RomSetDesc,
    main_cpu: M6809,
    mcu: M6800,
    shared: SkykidShared,
    chars: Vec<u8>,
    num_chars: usize,
    tiles: Vec<u8>,
    num_tiles: usize,
    sprites: Vec<u8>,
    num_sprites: usize,
    palette_rgb: [[u8; 4]; 256],
    pen_indirect: [u8; 0x500],
    rgba: Vec<u8>,
    mixer: AudioMixer,
    wsg_buf: Vec<i16>,
    wsg_accum: u64,
    audio_frame_accum: u64,
    cpu_speed_percent: u32,
}

impl SkykidDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.region("maincpu").ok_or("missing maincpu region")?.to_vec();
        let mcu_rom = rom_set.region("mcu").ok_or("missing mcu region")?.to_vec();
        let mcu_sub_rom = rom_set.region("mcusub").ok_or("missing mcusub region")?.to_vec();
        let chars_rom = rom_set.region("chars").ok_or("missing chars region")?;
        let tiles_rom = rom_set.region("tiles").ok_or("missing tiles region")?;
        let mut spr_rom = rom_set.region("sprites").ok_or("missing sprites region")?.to_vec();
        let proms = rom_set.region("proms").ok_or("missing proms region")?;

        // init_skykid sprite ROM unpacking from MAME skykid.cpp
        if spr_rom.len() >= 0xC000 {
            for i in 0..0x2000 {
                let src = spr_rom[0x4000 + i];
                spr_rom[0x8000 + i] = src;
                spr_rom[0xA000 + i] = src >> 4;
                spr_rom[0x4000 + i] = spr_rom[0x6000 + i];
            }
        }

        let (chars, num_chars) = decode_text(chars_rom);
        let (tiles, num_tiles) = decode_tiles(tiles_rom);
        let (sprites, num_sprites) = decode_sprites(&spr_rom);
        let (palette_rgb, pen_indirect) = decode_palette(proms);

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: M6809::new(),
            mcu: M6800::new(M6800Variant::Hd63701),
            shared: SkykidShared {
                main_rom,
                mcu_rom,
                mcu_sub_rom,
                videoram: [0; 0x1000],
                textram: [0; 0x800],
                spriteram: [0; 0x1800],
                mcu_ram: [0; 0x800],
                cus30_shared: [0; 0x400],
                wsg: NamcoWsg::new_cus30(),
                rom_bank: 0,
                scroll_x: 0,
                scroll_y: 0,
                priority: 0,
                flip_screen: false,
                main_irq_mask: false,
                mcu_irq_mask: false,
                mcu_reset: true,
                mcu_reset_edge: false,
                clear_main_irq: false,
                clear_mcu_irq: false,
                inputport_sel: 0,
                dswa: 0xFF,
                dswb: 0xFF,
                in_btn2: 0xFF,
                in_sys: 0xFF,
                in_p1: 0xFF,
                in_p2: 0xFF,
            },
            chars,
            num_chars,
            tiles,
            num_tiles,
            sprites,
            num_sprites,
            palette_rgb,
            pen_indirect,
            rgba: vec![0; SCREEN_W * SCREEN_H * 4],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            wsg_buf: Vec::with_capacity(512),
            wsg_accum: 0,
            audio_frame_accum: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(50, 200),
        };
        drv.reset();
        Ok(drv)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let test = input.service_active || p1.has(ArcadePad::TEST);

        self.shared.dswa = if test { 0x7F } else { 0xFF };
        self.shared.dswb = 0xFF;

        let mut btn2 = 0xFFu8;
        if p2.has(ArcadePad::BTN2) {
            btn2 &= !0x04;
        }
        if p1.has(ArcadePad::BTN2) {
            btn2 &= !0x08;
        }
        self.shared.in_btn2 = btn2;

        let mut sys = 0xFFu8;
        if p1.has(ArcadePad::SERVICE) {
            sys &= !0x01;
        }
        if p1.has(ArcadePad::COIN) {
            sys &= !0x02;
        }
        if p2.has(ArcadePad::COIN) {
            sys &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            sys &= !0x08;
        }
        if p2.has(ArcadePad::START) {
            sys &= !0x10;
        }
        self.shared.in_sys = sys;

        let mut pl1 = 0xFFu8;
        if p1.has(ArcadePad::LEFT) {
            pl1 &= !0x01;
        }
        if p1.has(ArcadePad::RIGHT) {
            pl1 &= !0x02;
        }
        if p1.has(ArcadePad::DOWN) {
            pl1 &= !0x04;
        }
        if p1.has(ArcadePad::UP) {
            pl1 &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            pl1 &= !0x10;
        }
        self.shared.in_p1 = pl1;

        let mut pl2 = 0xFFu8;
        if p2.has(ArcadePad::LEFT) {
            pl2 &= !0x01;
        }
        if p2.has(ArcadePad::RIGHT) {
            pl2 &= !0x02;
        }
        if p2.has(ArcadePad::DOWN) {
            pl2 &= !0x04;
        }
        if p2.has(ArcadePad::UP) {
            pl2 &= !0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            pl2 &= !0x10;
        }
        self.shared.in_p2 = pl2;
    }

    fn render_video(&mut self) {
        let flip = self.shared.flip_screen;
        let (scroll_x, scroll_y) = if flip {
            (189 - i32::from(self.shared.scroll_x ^ 1), 7 - i32::from(self.shared.scroll_y))
        } else {
            (i32::from(self.shared.scroll_x) + 35, i32::from(self.shared.scroll_y) + 25)
        };

        // 1. Background 64x32 scrolling tilemap
        for sy in 0..SCREEN_H {
            let py = if flip { SCREEN_H - 1 - sy } else { sy };
            let bg_y = (py as i32 + scroll_y).rem_euclid(256) as usize;
            let row = bg_y >> 3;
            let ty = bg_y & 7;
            for sx in 0..SCREEN_W {
                let px = if flip { SCREEN_W - 1 - sx } else { sx };
                let bg_x = (px as i32 + scroll_x).rem_euclid(512) as usize;
                let col = bg_x >> 3;
                let tx = bg_x & 7;
                let idx = row * 64 + col;
                let code = usize::from(self.shared.videoram[idx])
                    + (usize::from(self.shared.videoram[idx + 0x800] & 0x01) << 8);
                let attr = usize::from(self.shared.videoram[idx + 0x800]);
                let color = ((attr & 0x7E) >> 1) | ((attr & 0x01) << 6);
                let pen = self.tiles[(code % self.num_tiles.max(1)) * 64 + ty * 8 + tx];
                let ind = self.pen_indirect[64 * 4 + (color << 2) + usize::from(pen & 3)];
                let rgb = self.palette_rgb[usize::from(ind)];
                let out = (sy * SCREEN_W + sx) * 4;
                self.rgba[out..out + 4].copy_from_slice(&rgb);
            }
        }

        // 2. Text & Sprites with priority control
        if (self.shared.priority & 0x04) != 0 {
            let pri = self.shared.priority >> 4;
            self.draw_text(flip, Some(pri), true);
            self.draw_sprites(flip);
            self.draw_text(flip, Some(pri), false);
        } else {
            self.draw_sprites(flip);
            self.draw_text(flip, None, true);
        }
    }

    fn draw_text(&mut self, flip: bool, filter_cat: Option<u8>, match_cat: bool) {
        for sy in 0..SCREEN_H {
            let py = if flip { SCREEN_H - 1 - sy } else { sy };
            let row = py >> 3;
            let ty = py & 7;
            for sx in 0..SCREEN_W {
                let px = if flip { SCREEN_W - 1 - sx } else { sx };
                let col = px >> 3;
                let tx = px & 7;
                let idx = tx_tilemap_scan(col, row);
                let raw_code = self.shared.textram[idx];
                let cat = (raw_code >> 4) & 0x0F;
                if let Some(target) = filter_cat
                    && (cat == target) != match_cat
                {
                    continue;
                }
                let attr = self.shared.textram[idx + 0x400];
                let code = usize::from(raw_code) | if flip { 0x100 } else { 0 };
                let lx = if flip { 7 - tx } else { tx };
                let ly = if flip { 7 - ty } else { ty };
                let pen = self.chars[(code % self.num_chars.max(1)) * 64 + ly * 8 + lx];
                if pen == 0 {
                    continue;
                }
                let color = usize::from(attr & 0x3F);
                let ind = self.pen_indirect[(color << 2) + usize::from(pen & 3)];
                let rgb = self.palette_rgb[usize::from(ind)];
                let out = (sy * SCREEN_W + sx) * 4;
                self.rgba[out..out + 4].copy_from_slice(&rgb);
            }
        }
    }

    fn draw_sprites(&mut self, flip: bool) {
        let base = 0x780usize;
        let spr2 = base + 0x800;
        let spr3 = spr2 + 0x800;
        let gfx_offs = [[0usize, 1], [2, 3]];

        for offs in (0..0x80).step_by(2) {
            let mut sprite = usize::from(self.shared.spriteram[base + offs])
                + (usize::from(self.shared.spriteram[spr3 + offs] & 0x80) << 1);
            let color = usize::from(self.shared.spriteram[base + offs + 1] & 0x3F);
            let sx = i32::from(self.shared.spriteram[spr2 + offs + 1])
                + 0x100 * i32::from(self.shared.spriteram[spr3 + offs + 1] & 1)
                - 71;
            let mut sy = 256 - i32::from(self.shared.spriteram[spr2 + offs]) - 7;
            let mut flipx = (self.shared.spriteram[spr3 + offs] & 0x01) != 0;
            let mut flipy = (self.shared.spriteram[spr3 + offs] & 0x02) != 0;
            let sizex = usize::from((self.shared.spriteram[spr3 + offs] & 0x04) >> 2);
            let sizey = usize::from((self.shared.spriteram[spr3 + offs] & 0x08) >> 3);

            sprite &= !sizex;
            sprite &= !(sizey << 1);
            if flip {
                flipx = !flipx;
                flipy = !flipy;
            }
            sy -= 16 * sizey as i32;
            sy = (sy & 0xFF) - 32;

            for ty in 0..=sizey {
                for tx in 0..=sizex {
                    let sub_y = ty ^ (sizey * usize::from(flipy));
                    let sub_x = tx ^ (sizex * usize::from(flipx));
                    let code = (sprite + gfx_offs[sub_y][sub_x]) % self.num_sprites.max(1);
                    let gx = sx + (tx as i32) * 16;
                    let gy = sy + (ty as i32) * 16;
                    let spr_off = code * 256;
                    for py in 0..16i32 {
                        let dy = gy + py;
                        if dy < 0 || dy >= SCREEN_H as i32 {
                            continue;
                        }
                        let src_y = if flipy { 15 - py } else { py } as usize;
                        let draw_y = dy as usize;
                        for px in 0..16i32 {
                            let dx = gx + px;
                            if dx < 0 || dx >= SCREEN_W as i32 {
                                continue;
                            }
                            let src_x = if flipx { 15 - px } else { px } as usize;
                            let pen = self.sprites[spr_off + src_y * 16 + src_x];
                            let ind = self.pen_indirect
                                [64 * 4 + 128 * 4 + (color << 3) + usize::from(pen & 7)];
                            if ind != 0xFF {
                                let draw_x = dx as usize;
                                let out = (draw_y * SCREEN_W + draw_x) * 4;
                                self.rgba[out..out + 4]
                                    .copy_from_slice(&self.palette_rgb[usize::from(ind)]);
                            }
                        }
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for SkykidDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Namco Sky Kid / Dragon Buster (MC6809E 1.536 MHz + HD63701V0 MCU + CUS30 WSG)".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let scale = u64::from(self.cpu_speed_percent);
        let slice_cycles = ((u64::from(CYCLES_PER_SLICE) * scale) / 100).max(16) as u32;

        self.wsg_accum += WSG_RATE_HZ * REFRESH_HZ_DEN;
        let wsg_frame = (self.wsg_accum / REFRESH_HZ_NUM) as usize;
        self.wsg_accum %= REFRESH_HZ_NUM;

        self.wsg_buf.clear();
        let mut wsg_done = 0usize;

        for slice in 0..SLICES_PER_FRAME {
            if self.shared.mcu_reset_edge {
                self.shared.mcu_reset_edge = false;
                let mut mbus = McuBus { shared: &mut self.shared };
                self.mcu.reset(&mut mbus);
            }

            if slice == 56 {
                if self.shared.main_irq_mask {
                    self.main_cpu.set_irq(true);
                }
                if self.shared.mcu_irq_mask && !self.shared.mcu_reset {
                    self.mcu.set_irq(true);
                }
            }

            {
                let mut bus = MainBus { shared: &mut self.shared };
                let mut ran = 0u32;
                while ran < slice_cycles {
                    ran += self.main_cpu.step(&mut bus);
                    if bus.shared.clear_main_irq {
                        self.main_cpu.set_irq(false);
                        bus.shared.clear_main_irq = false;
                    }
                }
            }

            if !self.shared.mcu_reset {
                let mut mbus = McuBus { shared: &mut self.shared };
                let mut ran = 0u32;
                while ran < slice_cycles {
                    let prev_ddr1 = self.mcu.ddr[0];
                    ran += step_hd63701_with_undoc(&mut self.mcu, &mut mbus);
                    // HD63701 DDR1 write updates external Port 1 pins even if Port 1 data was
                    // latched while pins were configured as inputs.
                    let ddr1 = self.mcu.ddr[0];
                    if ddr1 != prev_ddr1 {
                        let out = (self.mcu.port_out[0] & ddr1) | !ddr1;
                        mbus.write_port(1, out);
                    }
                    if mbus.shared.clear_mcu_irq {
                        self.mcu.set_irq(false);
                        mbus.shared.clear_mcu_irq = false;
                    }
                }
            }

            let target = ((slice + 1) * wsg_frame) / SLICES_PER_FRAME;
            while wsg_done < target {
                let (l, r) = self.shared.wsg.tick_stereo();
                if render_audio {
                    let s = (((l + r) >> 1) * 28).clamp(i32::from(i16::MIN), i32::from(i16::MAX))
                        as i16;
                    self.wsg_buf.push(s);
                }
                wsg_done += 1;
            }
        }

        if render_video {
            self.render_video();
        }

        self.audio_frame_accum += u64::from(DEFAULT_SAMPLE_RATE) * REFRESH_HZ_DEN;
        let out_frames = (self.audio_frame_accum / REFRESH_HZ_NUM) as usize;
        self.audio_frame_accum %= REFRESH_HZ_NUM;

        if render_audio {
            self.mixer.begin_frame(out_frames);
            self.mixer.mix_resampled_mono(&self.wsg_buf, route(2.0, NAMCO_15XX));
            self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.shared.videoram.fill(0);
        self.shared.textram.fill(0);
        self.shared.spriteram.fill(0);
        self.shared.mcu_ram.fill(0);
        self.shared.cus30_shared.fill(0);
        self.shared.wsg.reset(true);
        self.shared.rom_bank = 0;
        self.shared.scroll_x = 0;
        self.shared.scroll_y = 0;
        self.shared.priority = 0;
        self.shared.flip_screen = false;
        self.shared.main_irq_mask = false;
        self.shared.mcu_irq_mask = false;
        self.shared.mcu_reset = true;
        self.shared.mcu_reset_edge = false;
        self.shared.clear_main_irq = false;
        self.shared.clear_mcu_irq = false;
        self.shared.inputport_sel = 0;
        self.mixer.reset();
        self.wsg_accum = 0;
        self.audio_frame_accum = 0;

        {
            let mut bus = MainBus { shared: &mut self.shared };
            self.main_cpu.reset(&mut bus);
        }
        {
            let mut mbus = McuBus { shared: &mut self.shared };
            self.mcu.reset(&mut mbus);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.rgba }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(50, 200);
    }

    fn fast_boot_frames(&self) -> usize {
        120
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SKYK", 1, |io, _| {
            self.main_cpu.state(io);
            self.mcu.state(io);
            self.shared.videoram.state(io);
            self.shared.textram.state(io);
            self.shared.spriteram.state(io);
            self.shared.mcu_ram.state(io);
            self.shared.cus30_shared.state(io);
            self.shared.wsg.state(io);
            self.shared.rom_bank.state(io);
            self.shared.scroll_x.state(io);
            self.shared.scroll_y.state(io);
            self.shared.priority.state(io);
            self.shared.flip_screen.state(io);
            self.shared.main_irq_mask.state(io);
            self.shared.mcu_irq_mask.state(io);
            self.shared.mcu_reset.state(io);
            self.shared.mcu_reset_edge.state(io);
            self.shared.inputport_sel.state(io);
            self.wsg_accum.state(io);
            self.audio_frame_accum.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.spriteram)
    }
}

/// Constructs a Namco Sky Kid / Dragon Buster board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SkykidDriver::new(rom_set, config)?))
}

/// Steps the HD63701 MCU while handling undocumented opcodes `0x12` and `0x13` (`X += mem[SP+1]`)
/// used by Namco CUS60/CUS63 MCU firmware instead of letting them trap as illegal opcodes.
fn step_hd63701_with_undoc(mcu: &mut M6800, bus: &mut impl M6800Bus) -> u32 {
    let irq_pending = mcu.irq_line
        || ((mcu.tcsr & m6800_tcsr::ICF) != 0 && (mcu.tcsr & m6800_tcsr::EICI) != 0)
        || ((mcu.tcsr & m6800_tcsr::OCF) != 0 && (mcu.tcsr & m6800_tcsr::EOCI) != 0)
        || ((mcu.tcsr & m6800_tcsr::TOF) != 0 && (mcu.tcsr & m6800_tcsr::ETOI) != 0);
    let can_fetch = !mcu.nmi_pending
        && !mcu.wai
        && !mcu.sleeping
        && !((mcu.cc & m6800_cc::I) == 0 && irq_pending);

    if can_fetch {
        let op = if (0x0080..=0x00FF).contains(&mcu.pc) && (mcu.ramcr & 0x40) != 0 {
            mcu.internal_ram[usize::from(mcu.pc - 0x0080)]
        } else if mcu.pc >= 0x0020 {
            bus.fetch(mcu.pc)
        } else {
            0x00
        };
        if op == 0x12 || op == 0x13 {
            let sp1 = mcu.sp.wrapping_add(1);
            let addend = if (0x0080..=0x00FF).contains(&sp1) && (mcu.ramcr & 0x40) != 0 {
                mcu.internal_ram[usize::from(sp1 - 0x0080)]
            } else {
                bus.read(sp1)
            };
            mcu.x = mcu.x.wrapping_add(u16::from(addend));
            mcu.pc = mcu.pc.wrapping_add(1);
            let start = u32::from(mcu.counter);
            let end = start + 4;
            let ocr = u32::from(mcu.ocr);
            let hit = if end <= 0xFFFF {
                ocr > start && ocr <= end
            } else {
                ocr > start || ocr <= (end & 0xFFFF)
            };
            if hit {
                mcu.tcsr |= m6800_tcsr::OCF;
            }
            if end > 0xFFFF {
                mcu.tcsr |= m6800_tcsr::TOF;
            }
            mcu.counter = (end & 0xFFFF) as u16;
            mcu.cycles += 4;
            return 4;
        }
    }
    mcu.step(bus)
}

fn tx_tilemap_scan(col: usize, row: usize) -> usize {
    let r = row + 2;
    let c = col.wrapping_sub(2);
    if (c & 0x20) != 0 { r + ((c & 0x1F) << 5) } else { c + (r << 5) }
}

fn pal4bit(v: u8) -> u8 {
    let n = v & 0x0F;
    (n << 4) | n
}

fn decode_palette(proms: &[u8]) -> ([[u8; 4]; 256], [u8; 0x500]) {
    let mut rgb = [[0u8; 4]; 256];
    for (i, slot) in rgb.iter_mut().enumerate() {
        let r = pal4bit(proms.get(i).copied().unwrap_or(0));
        let g = pal4bit(proms.get(i + 0x100).copied().unwrap_or(0));
        let b = pal4bit(proms.get(i + 0x200).copied().unwrap_or(0));
        *slot = [r, g, b, 0xFF];
    }
    let mut pen_ind = [0u8; 0x500];
    for (i, slot) in pen_ind.iter_mut().take(0x100).enumerate() {
        *slot = i as u8;
    }
    for i in 0..0x400 {
        pen_ind[0x100 + i] = proms.get(0x300 + i).copied().unwrap_or(0);
    }
    (rgb, pen_ind)
}

fn decode_text(rom: &[u8]) -> (Vec<u8>, usize) {
    let count = (rom.len() / 16).max(1);
    let mut out = vec![0u8; count * 64];
    for c in 0..count {
        let src = c * 16;
        let dst = c * 64;
        for y in 0..8 {
            for x in 0..8 {
                let byte = rom.get(src + y + if x < 4 { 8 } else { 0 }).copied().unwrap_or(0);
                let shift = 3 - (x & 3);
                let p0 = (byte >> (4 + shift)) & 1;
                let p1 = (byte >> shift) & 1;
                out[dst + y * 8 + x] = (p0 << 1) | p1;
            }
        }
    }
    (out, count)
}

fn decode_tiles(rom: &[u8]) -> (Vec<u8>, usize) {
    let count = (rom.len() / 16).max(1);
    let mut out = vec![0u8; count * 64];
    for c in 0..count {
        let src = c * 16;
        let dst = c * 64;
        for y in 0..8 {
            for x in 0..8 {
                let byte = rom.get(src + y * 2 + (x >> 2)).copied().unwrap_or(0);
                let shift = 3 - (x & 3);
                let p0 = (byte >> (4 + shift)) & 1;
                let p1 = (byte >> shift) & 1;
                out[dst + y * 8 + x] = (p0 << 1) | p1;
            }
        }
    }
    (out, count)
}

fn decode_sprites(rom: &[u8]) -> (Vec<u8>, usize) {
    let half = rom.len() / 2;
    let count = (half / 64).max(1);
    let mut out = vec![0u8; count * 256];
    for s in 0..count {
        let src = s * 64;
        let dst = s * 256;
        for y in 0..16 {
            let y_off = if y >= 8 { 32 } else { 0 } + (y & 7);
            for x in 0..16 {
                let off = src + y_off + (x >> 2) * 8;
                let b_hi = rom.get(half + off).copied().unwrap_or(0);
                let b_lo = rom.get(off).copied().unwrap_or(0);
                let shift = 3 - (x & 3);
                let p0 = (b_hi >> shift) & 1; // RGN_FRAC(1,2) + 4 -> low nibble
                let p1 = (b_lo >> (4 + shift)) & 1;
                let p2 = (b_lo >> shift) & 1;
                out[dst + y * 16 + x] = (p0 << 2) | (p1 << 1) | p2;
            }
        }
    }
    (out, count)
}
