//! Namco Baraduke / Alien Sector / Metro-Cross arcade board driver (`namco/baraduke.cpp`).
//!
//! Hardware architecture:
//! - Main CPU: Motorola MC6809E at `1.536 MHz` (`49.152 MHz / 32`);
//! - Sound/I/O MCU: Hitachi HD63701V0 (`forge-m6800`, `1.536 MHz` E-clock) running the
//!   real `cus60-60a1.mcu` internal ROM (`0xF000..=0xFFFF`) and external `mcusub` ROM (`0x8000..=0xBFFF`);
//! - Sound: Namco CUS30 8-voice wavetable sound generator (`24,000 Hz`, `forge-namco-wsg`)
//!   with register-5 phase-counter readback used by Baraduke;
//! - Video: `288x224` (`60.606 Hz`, horizontal), Namco CUS42+CUS43 dual 3bpp scrolling
//!   tilemaps, `36x28` 2bpp text overlay, CUS39/CUS48 4bpp buffered sprites, and 2048-color
//!   resistor-weighted 12-bit RGB PROM palette.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{NAMCO_15XX, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m6800::{
    Bus as M6800Bus, Cpu as M6800, Variant as M6800Variant, cc as m6800_cc, tcsr as m6800_tcsr,
};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809};
use forge_namco_wsg::NamcoWsg;
use forge_state::{StateIo, Stateful};

use crate::namco_snk::namco_classics_mod::namco_rgb444_prom;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Namco Baraduke / Alien Sector / Metro-Cross.
pub const DRIVER_ID: &str = "baraduke";

const SCREEN_W: usize = 288;
const SCREEN_H: usize = 224;
const CPU_CYCLES_PER_FRAME: u32 = 25_344;
const SLICES_PER_FRAME: usize = 64;
const CYCLES_PER_SLICE: u32 = CPU_CYCLES_PER_FRAME / SLICES_PER_FRAME as u32;
const WSG_RATE_HZ: u64 = 24_000;
const REFRESH_HZ_NUM: u64 = 49_152_000 / 8;
const REFRESH_HZ_DEN: u64 = 384 * 264;

struct BaradukeShared {
    main_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    mcu_sub_rom: Vec<u8>,
    spriteram: [u8; 0x2000],
    tile_vram: [u8; 0x2000],
    textram: [u8; 0x800],
    mcu_ram: [u8; 0x800],
    cus30_shared: [u8; 0x400],
    wsg: NamcoWsg,
    wsg_counter_shadow: [u32; 8],
    xscroll: [u16; 2],
    yscroll: [u8; 2],
    copy_sprites: bool,
    clear_main_irq: bool,
    inputport_sel: u8,
    dswa: u8,
    dswb: u8,
    edge: u8,
    in0: u8,
    in1: u8,
    in2: u8,
}

impl BaradukeShared {
    fn cus30_read(&self, offset: u16) -> u8 {
        let off = offset & 0x3FF;
        if (0x100..0x140).contains(&off) {
            let reg_off = usize::from(off - 0x100);
            let ch = reg_off >> 3;
            if (reg_off & 7) == 5 && ch < 8 {
                return ((self.wsg_counter_shadow[ch] >> 15) & 0x1F) as u8;
            }
            self.wsg.read_cus30(off)
        } else if off < 0x100 {
            self.wsg.read_cus30(off)
        } else {
            self.cus30_shared[usize::from(off)]
        }
    }

    fn cus30_write(&mut self, offset: u16, val: u8) {
        let off = offset & 0x3FF;
        self.cus30_shared[usize::from(off)] = val;
        if off < 0x140 {
            self.wsg.write_cus30(off, val);
        }
    }

    fn tick_wsg_shadow(&mut self) {
        for ch in 0..8 {
            let base = 0x100u16 + (ch as u16) * 8;
            let r1 = self.wsg.read_cus30(base + 1);
            let r2 = self.wsg.read_cus30(base + 2);
            let r3 = self.wsg.read_cus30(base + 3);
            let freq = (u32::from(r1 & 0x0F) << 16) | (u32::from(r2) << 8) | u32::from(r3);
            self.wsg_counter_shadow[ch] =
                self.wsg_counter_shadow[ch].wrapping_add(freq) & 0x000F_FFFF;
        }
    }

    fn read_selected_input(&self) -> u8 {
        match self.inputport_sel {
            0x00 => (self.dswa & 0xF8) >> 3,
            0x01 => ((self.dswa & 0x07) << 2) | ((self.dswb & 0xC0) >> 6),
            0x02 => (self.dswb & 0x3E) >> 1,
            0x03 => ((self.dswb & 0x01) << 4) | (self.edge & 0x0F),
            0x04 => self.in0,
            0x05 => self.in2,
            0x06 => self.in1,
            _ => 0xFF,
        }
    }
}

struct MainBus<'a> {
    shared: &'a mut BaradukeShared,
}

impl M6809Bus for MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.shared.spriteram[usize::from(addr)],
            0x2000..=0x3FFF => self.shared.tile_vram[usize::from(addr - 0x2000)],
            0x4000..=0x43FF => self.shared.cus30_read(addr - 0x4000),
            0x4800..=0x4FFF => self.shared.textram[usize::from(addr - 0x4800)],
            0x6000..=0xFFFF => self.shared.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x1FFF => {
                let off = usize::from(addr);
                self.shared.spriteram[off] = val;
                if off == 0x1FF2 {
                    self.shared.copy_sprites = true;
                }
            }
            0x2000..=0x3FFF => self.shared.tile_vram[usize::from(addr - 0x2000)] = val,
            0x4000..=0x43FF => self.shared.cus30_write(addr - 0x4000, val),
            0x4800..=0x4FFF => self.shared.textram[usize::from(addr - 0x4800)] = val,
            0x8000 => {} // watchdog
            0x8800 => self.shared.clear_main_irq = true,
            0xB000 => {
                self.shared.xscroll[0] = (self.shared.xscroll[0] & 0x00FF) | (u16::from(val) << 8)
            }
            0xB001 => self.shared.xscroll[0] = (self.shared.xscroll[0] & 0xFF00) | u16::from(val),
            0xB002 => self.shared.yscroll[0] = val,
            0xB004 => {
                self.shared.xscroll[1] = (self.shared.xscroll[1] & 0x00FF) | (u16::from(val) << 8)
            }
            0xB005 => self.shared.xscroll[1] = (self.shared.xscroll[1] & 0xFF00) | u16::from(val),
            0xB006 => self.shared.yscroll[1] = val,
            _ => {}
        }
    }
}

struct McuBus<'a> {
    shared: &'a mut BaradukeShared,
}

impl M6800Bus for McuBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x1000..=0x13FF => self.shared.cus30_read(addr - 0x1000),
            0x8000..=0xBFFF => {
                let off = usize::from(addr - 0x8000);
                let len = self.shared.mcu_sub_rom.len();
                if len > 0 { self.shared.mcu_sub_rom[off % len] } else { 0xFF }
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

/// Namco Baraduke / Alien Sector / Metro-Cross board driver.
pub struct BaradukeDriver {
    desc: &'static RomSetDesc,
    main_cpu: M6809,
    mcu: M6800,
    shared: BaradukeShared,
    chars: Vec<u8>,
    num_chars: usize,
    tiles: [Vec<u8>; 2],
    sprites: Vec<u8>,
    num_sprites: usize,
    palette_rgb: [[u8; 4]; 2048],
    rgba: Vec<u8>,
    pri_buf: Vec<u8>,
    mixer: AudioMixer,
    wsg_buf: Vec<i16>,
    wsg_accum: u64,
    audio_frame_accum: u64,
    cpu_speed_percent: u32,
}

impl BaradukeDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.region("maincpu").ok_or("missing maincpu region")?.to_vec();
        let mcu_rom = rom_set.region("mcu").ok_or("missing mcu region")?.to_vec();
        let mcu_sub_rom = rom_set.region("mcusub").ok_or("missing mcusub region")?.to_vec();
        let chars_rom = rom_set.region("chars").ok_or("missing chars region")?;
        let mut tiles_rom = rom_set.region("tiles").ok_or("missing tiles region")?.to_vec();
        let sprites_rom = rom_set.region("sprites").ok_or("missing sprites region")?;
        let proms = rom_set.region("proms").ok_or("missing proms region")?;

        // init_baraduke tile ROM unpacking from MAME baraduke.cpp
        if tiles_rom.len() >= 0x10000 {
            for i in 0x2000..0x4000 {
                let v = tiles_rom[0x8000 + i];
                tiles_rom[0x8000 + i + 0x2000] = v;
                tiles_rom[0x8000 + i + 0x4000] = v << 4;
            }
            for i in 0..0x2000 {
                tiles_rom[0x8000 + i + 0x2000] = tiles_rom[0x8000 + i] << 4;
            }
        }

        let (chars, num_chars) = decode_text(chars_rom);
        let tiles0 = decode_cus4x_tiles(&tiles_rom, 0x0000);
        let tiles1 = decode_cus4x_tiles(&tiles_rom, 0x4000);
        let (sprites, num_sprites) = decode_packed_sprites(sprites_rom);
        let palette_rgb = decode_baraduke_palette(proms);

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: M6809::new(),
            mcu: M6800::new(M6800Variant::Hd63701),
            shared: BaradukeShared {
                main_rom,
                mcu_rom,
                mcu_sub_rom,
                spriteram: [0; 0x2000],
                tile_vram: [0; 0x2000],
                textram: [0; 0x800],
                mcu_ram: [0; 0x800],
                cus30_shared: [0; 0x400],
                wsg: NamcoWsg::new_cus30(),
                wsg_counter_shadow: [0; 8],
                xscroll: [0; 2],
                yscroll: [0; 2],
                copy_sprites: false,
                clear_main_irq: false,
                inputport_sel: 0,
                dswa: 0xFF,
                dswb: 0xFF,
                edge: 0xFF,
                in0: 0xFF,
                in1: 0xFF,
                in2: 0xFF,
            },
            chars,
            num_chars,
            tiles: [tiles0, tiles1],
            sprites,
            num_sprites,
            palette_rgb,
            rgba: vec![0; SCREEN_W * SCREEN_H * 4],
            pri_buf: vec![0; SCREEN_W * SCREEN_H],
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
        self.shared.edge = if test { 0xFE } else { 0xFF };

        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::SERVICE) {
            in0 &= !0x01;
        }
        if p1.has(ArcadePad::COIN) {
            in0 &= !0x02;
        }
        if p2.has(ArcadePad::COIN) {
            in0 &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            in0 &= !0x08;
        }
        if p2.has(ArcadePad::START) {
            in0 &= !0x10;
        }
        self.shared.in0 = in0;

        let mut in1 = 0xFFu8;
        if p1.has(ArcadePad::LEFT) {
            in1 &= !0x01;
        }
        if p1.has(ArcadePad::RIGHT) {
            in1 &= !0x02;
        }
        if p1.has(ArcadePad::DOWN) {
            in1 &= !0x04;
        }
        if p1.has(ArcadePad::UP) {
            in1 &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            in1 &= !0x10;
        }
        self.shared.in1 = in1;

        let mut in2 = 0xFFu8;
        if p2.has(ArcadePad::LEFT) {
            in2 &= !0x01;
        }
        if p2.has(ArcadePad::RIGHT) {
            in2 &= !0x02;
        }
        if p2.has(ArcadePad::DOWN) {
            in2 &= !0x04;
        }
        if p2.has(ArcadePad::UP) {
            in2 &= !0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            in2 &= !0x10;
        }
        self.shared.in2 = in2;
    }

    fn render_video(&mut self) {
        self.pri_buf.fill(0);
        let flip = (self.shared.spriteram[0x1FF6] & 1) != 0;
        let back = if ((self.shared.xscroll[0] & 0x0E00) >> 9) == 6 { 1usize } else { 0usize };

        // 1. Back CUS4X tilemap (opaque, pri 1)
        self.draw_cus4x_layer(back, flip, true, 1);
        // 2. Front CUS4X tilemap (transparent pen 7, pri 2)
        self.draw_cus4x_layer(back ^ 1, flip, false, 2);
        // 3. Sprites
        self.draw_sprites(flip);
        // 4. Text layer (transparent pen 3)
        self.draw_text(flip);
    }

    fn draw_cus4x_layer(&mut self, layer: usize, flip: bool, opaque: bool, prival: u8) {
        let adj = if layer == 0 { 0i32 } else { 2i32 };
        let dx = -26 + adj;
        let eff_dx = if flip { -227 - dx } else { dx };
        let eff_dy = if flip { 9i32 } else { -9i32 };
        let mut sx_reg = i32::from(self.shared.xscroll[layer] & 0x1FF);
        let mut sy_reg = i32::from(self.shared.yscroll[layer]);
        if flip {
            sx_reg = -sx_reg;
            sy_reg = -sy_reg;
        }
        let vram_base = layer << 12;

        for sy in 0..SCREEN_H {
            let vis_y = sy as i32 + 16;
            let py = if flip { 255 - vis_y } else { vis_y };
            let map_y = (py + sy_reg - eff_dy).rem_euclid(256) as usize;
            let row = map_y >> 3;
            let ty = map_y & 7;
            for sx in 0..SCREEN_W {
                let px = if flip { SCREEN_W as i32 - 1 - sx as i32 } else { sx as i32 };
                let map_x = (px + sx_reg - eff_dx).rem_euclid(512) as usize;
                let col = map_x >> 3;
                let tx = map_x & 7;
                let tile_idx = row * 64 + col;
                let lo = usize::from(self.shared.tile_vram[vram_base + tile_idx * 2]);
                let attr = usize::from(self.shared.tile_vram[vram_base + tile_idx * 2 + 1]);
                let code = (lo + ((attr & 3) << 8)) & 0x3FF;
                let pen = self.tiles[layer][code * 64 + ty * 8 + tx];
                if !opaque && pen == 7 {
                    continue;
                }
                let pal_idx = ((attr << 3) | usize::from(pen & 7)) & 0x7FF;
                let dst = sy * SCREEN_W + sx;
                self.pri_buf[dst] = prival;
                self.rgba[dst * 4..dst * 4 + 4].copy_from_slice(&self.palette_rgb[pal_idx]);
            }
        }
    }

    fn draw_sprites(&mut self, flip: bool) {
        let sprite_xoffs = i32::from(self.shared.spriteram[0x1FF5])
            - 256 * i32::from(self.shared.spriteram[0x1FF4] & 1);
        let sprite_yoffs = i32::from(self.shared.spriteram[0x1FF7]);
        let gfx_offs = [[0usize, 1], [2, 3]];

        let mut src = 0x2000usize - 32;
        while src >= 0x1800 {
            let attr1 = self.shared.spriteram[src + 10];
            let code_b = self.shared.spriteram[src + 11];
            let col_b = self.shared.spriteram[src + 12];
            let x_b = self.shared.spriteram[src + 13];
            let attr2 = self.shared.spriteram[src + 14];
            let y_b = self.shared.spriteram[src + 15];

            let priority = (attr1 & 0x01) != 0;
            let color = usize::from(col_b >> 1);
            let mut sx = i32::from(x_b) + i32::from(col_b & 1) * 256;
            let mut sy = 240 - i32::from(y_b);
            let mut flipx = (attr1 & 0x20) != 0;
            let mut flipy = (attr2 & 0x01) != 0;
            let sizex = usize::from((attr1 >> 7) & 1);
            let sizey = usize::from((attr2 >> 2) & 1);
            let mut sprite = usize::from(code_b) * 4;
            if (attr1 & 0x10) != 0 && sizex == 0 {
                sprite += 1;
            }
            if (attr2 & 0x10) != 0 && sizey == 0 {
                sprite += 2;
            }

            sx += sprite_xoffs;
            sy -= sprite_yoffs;
            sy -= 16 * sizey as i32;

            if flip {
                sx = 496 + 3 - 16 * sizex as i32 - sx;
                sy = 240 - 16 * sizey as i32 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            for ty in 0..=sizey {
                for tx in 0..=sizex {
                    let sub_y = ty ^ (sizey * usize::from(flipy));
                    let sub_x = tx ^ (sizex * usize::from(flipx));
                    let code = (sprite + gfx_offs[sub_y][sub_x]) % self.num_sprites.max(1);
                    let gx = -71 + ((sx + 16 * tx as i32) & 0x1FF);
                    let gy = 1 + ((sy + 16 * ty as i32) & 0xFF) - 16; // visarea min_y = 16
                    let spr_off = code * 256;
                    for py in 0..16i32 {
                        let dy = gy + py;
                        if dy < 0 || dy >= SCREEN_H as i32 {
                            continue;
                        }
                        let src_y = if flipy { 15 - py } else { py } as usize;
                        for px in 0..16i32 {
                            let dx = gx + px;
                            if dx < 0 || dx >= SCREEN_W as i32 {
                                continue;
                            }
                            let src_x = if flipx { 15 - px } else { px } as usize;
                            let pen = self.sprites[spr_off + src_y * 16 + src_x];
                            if pen == 0x0F {
                                continue;
                            }
                            let dst = dy as usize * SCREEN_W + dx as usize;
                            if !priority && self.pri_buf[dst] >= 2 {
                                continue;
                            }
                            let pal_idx = ((color << 4) | usize::from(pen & 0x0F)) & 0x7FF;
                            self.rgba[dst * 4..dst * 4 + 4]
                                .copy_from_slice(&self.palette_rgb[pal_idx]);
                        }
                    }
                }
            }

            if src == 0x1800 {
                break;
            }
            src -= 16;
        }
    }

    fn draw_text(&mut self, flip: bool) {
        for sy in 0..SCREEN_H {
            let py = if flip { SCREEN_H - 1 - sy } else { sy };
            let row = py >> 3;
            let ty = py & 7;
            for sx in 0..SCREEN_W {
                let px = if flip { SCREEN_W - 1 - sx } else { sx };
                let col = px >> 3;
                let tx = px & 7;
                let idx = tx_tilemap_scan(col, row);
                let code = usize::from(self.shared.textram[idx]) % self.num_chars.max(1);
                let pen = self.chars[code * 64 + ty * 8 + tx];
                if pen == 3 {
                    continue;
                }
                let color = (usize::from(self.shared.textram[idx + 0x400]) << 2) & 0x1FF;
                let pal_idx = ((color << 2) | usize::from(pen & 3)) & 0x7FF;
                let out = (sy * SCREEN_W + sx) * 4;
                self.rgba[out..out + 4].copy_from_slice(&self.palette_rgb[pal_idx]);
            }
        }
    }
}

impl ArcadeDriver for BaradukeDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Namco Baraduke / Metro-Cross (MC6809E 1.536 MHz + HD63701V0 MCU + CUS30 + CUS4X)"
            .to_owned()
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
            if slice == 56 {
                if self.shared.copy_sprites {
                    for i in (0x1800..0x2000).step_by(16) {
                        for j in 10..16 {
                            self.shared.spriteram[i + j] = self.shared.spriteram[i + j - 6];
                        }
                    }
                    self.shared.copy_sprites = false;
                }
                self.main_cpu.set_irq(true);
                // HOLD_LINE on MCU IRQ
                self.mcu.set_irq(true);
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

            {
                let mut mbus = McuBus { shared: &mut self.shared };
                let mut ran = 0u32;
                while ran < slice_cycles {
                    let was_irq_masked = (self.mcu.cc & m6800_cc::I) != 0;
                    let irq_was_set = self.mcu.irq_line;
                    let prev_ddr1 = self.mcu.ddr[0];
                    ran += step_hd63701_with_undoc(&mut self.mcu, &mut mbus);
                    // HD63701 DDR1 write updates external Port 1 pins even if Port 1 data was
                    // latched while pins were configured as inputs.
                    let ddr1 = self.mcu.ddr[0];
                    if ddr1 != prev_ddr1 {
                        let out = (self.mcu.port_out[0] & ddr1) | !ddr1;
                        mbus.write_port(1, out);
                    }
                    // Clear HOLD_LINE once MCU acknowledges IRQ (I flag becomes set)
                    if irq_was_set && !was_irq_masked && (self.mcu.cc & m6800_cc::I) != 0 {
                        self.mcu.set_irq(false);
                    }
                }
            }

            let target = ((slice + 1) * wsg_frame) / SLICES_PER_FRAME;
            while wsg_done < target {
                self.shared.tick_wsg_shadow();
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
        self.shared.spriteram.fill(0);
        self.shared.tile_vram.fill(0);
        self.shared.textram.fill(0);
        self.shared.mcu_ram.fill(0);
        self.shared.cus30_shared.fill(0);
        self.shared.wsg.reset(true);
        self.shared.wsg_counter_shadow = [0; 8];
        self.shared.xscroll = [0; 2];
        self.shared.yscroll = [0; 2];
        self.shared.copy_sprites = false;
        self.shared.clear_main_irq = false;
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
        io.section(*b"BRDK", 1, |io, _| {
            self.main_cpu.state(io);
            self.mcu.state(io);
            self.shared.spriteram.state(io);
            self.shared.tile_vram.state(io);
            self.shared.textram.state(io);
            self.shared.mcu_ram.state(io);
            self.shared.cus30_shared.state(io);
            self.shared.wsg.state(io);
            self.shared.wsg_counter_shadow.state(io);
            self.shared.xscroll.state(io);
            self.shared.yscroll.state(io);
            self.shared.copy_sprites.state(io);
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

/// Constructs a Namco Baraduke / Alien Sector / Metro-Cross board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(BaradukeDriver::new(rom_set, config)?))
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

fn decode_baraduke_palette(proms: &[u8]) -> [[u8; 4]; 2048] {
    let mut rgb = [[0u8; 4]; 2048];
    for (i, slot) in rgb.iter_mut().enumerate() {
        let bg = proms.get(i).copied().unwrap_or(0);
        let r = proms.get(i | 0x800).copied().unwrap_or(0);
        *slot = namco_rgb444_prom(r & 0x0F, bg & 0x0F, bg >> 4);
    }
    rgb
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

fn decode_cus4x_tiles(rom: &[u8], base: usize) -> Vec<u8> {
    let mut out = vec![0u8; 1024 * 64];
    for t in 0..1024 {
        let src = base + t * 16;
        let dst = t * 64;
        for y in 0..8 {
            for x in 0..8 {
                let off = src + y * 2 + (x >> 2);
                let b_hi = rom.get(0x8000 + off).copied().unwrap_or(0);
                let b_lo = rom.get(off).copied().unwrap_or(0);
                let shift = 3 - (x & 3);
                let p0 = (b_hi >> (4 + shift)) & 1;
                let p1 = (b_lo >> (4 + shift)) & 1;
                let p2 = (b_lo >> shift) & 1;
                out[dst + y * 8 + x] = (p0 << 2) | (p1 << 1) | p2;
            }
        }
    }
    out
}

fn decode_packed_sprites(rom: &[u8]) -> (Vec<u8>, usize) {
    // gfx_16x16x4_packed_msb: 128 bytes per 16x16 sprite, 2 pixels/byte (high nibble = even x, low nibble = odd x)
    let count = (rom.len() / 128).max(1);
    let mut out = vec![0u8; count * 256];
    for s in 0..count {
        let src = s * 128;
        let dst = s * 256;
        for y in 0..16 {
            for x in 0..8 {
                let b = rom.get(src + y * 8 + x).copied().unwrap_or(0);
                out[dst + y * 16 + x * 2] = b >> 4;
                out[dst + y * 16 + x * 2 + 1] = b & 0x0F;
            }
        }
    }
    (out, count)
}
