//! Namco Pac-Land arcade board driver (`namco/pacland.cpp`).
//!
//! Hardware architecture:
//! - Main CPU: Motorola MC6809E at `1.536 MHz` (`49.152 MHz / 32`) with 8x 8 KiB banked ROMs;
//! - Sound/I/O MCU: Hitachi HD63701V0 (`forge-m6800`, `1.536 MHz` E-clock) running the
//!   real `cus60-60a1.mcu` internal ROM (`0xF000..=0xFFFF`) and external `mcusub` ROM (`0x8000..=0x9FFF`);
//! - Sound: Namco CUS30 8-voice wavetable sound generator (`24,000 Hz`, `forge-namco-wsg`);
//! - Video: `288x224` (`60.606 Hz`, horizontal), dual scrolling 2bpp tilemaps (FG + BG),
//!   4bpp sprites with CUS29 cookie-cut priority (`< 0x80` high-priority mask, `>= 0xF0`
//!   topmost priority, `0x7F`/`0xFF` transparent), and 4x 256-color bank-switched PROM palettes.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{NAMCO_15XX, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m6800::{Bus as M6800Bus, Cpu as M6800, Variant as M6800Variant};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809};
use forge_namco_wsg::NamcoWsg;
use forge_state::{StateIo, Stateful};

use crate::namco_snk::namco_classics_mod::namco_rgb444_prom;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Namco Pac-Land.
pub const DRIVER_ID: &str = "pacland";

const SCREEN_W: usize = 288;
const SCREEN_H: usize = 224;
const CPU_CYCLES_PER_FRAME: u32 = 25_344;
const SLICES_PER_FRAME: usize = 64;
const CYCLES_PER_SLICE: u32 = CPU_CYCLES_PER_FRAME / SLICES_PER_FRAME as u32;
const WSG_RATE_HZ: u64 = 24_000;
const REFRESH_HZ_NUM: u64 = 49_152_000 / 8;
const REFRESH_HZ_DEN: u64 = 384 * 264;

struct PaclandShared {
    main_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    mcu_sub_rom: Vec<u8>,
    videoram: [[u8; 0x1000]; 2], // 0 = FG, 1 = BG
    spriteram: [u8; 0x1800],
    mcu_ram: [u8; 0x800],
    cus30_shared: [u8; 0x400],
    wsg: NamcoWsg,
    scroll: [u16; 2],
    main_bank: u8,
    palette_bank: u8,
    flip_screen: bool,
    main_irq_mask: bool,
    mcu_irq_mask: bool,
    mcu_reset: bool,
    mcu_reset_edge: bool,
    clear_main_irq: bool,
    clear_mcu_irq: bool,
    inputs: [u8; 4], // DSWA, DSWB, IN0, IN1
    in2: u8,
}

impl PaclandShared {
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

    fn input_r(&self, offset: u16) -> u8 {
        let shift = 4 * (offset & 1);
        let port = usize::from(offset & 2);
        let hi = (self.inputs[port].wrapping_shl(u32::from(shift))) & 0xF0;
        let lo = (self.inputs[port + 1] >> (4 - shift)) & 0x0F;
        hi | lo
    }
}

struct MainBus<'a> {
    shared: &'a mut PaclandShared,
}

impl M6809Bus for MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.shared.videoram[0][usize::from(addr)],
            0x1000..=0x1FFF => self.shared.videoram[1][usize::from(addr - 0x1000)],
            0x2000..=0x37FF => self.shared.spriteram[usize::from(addr - 0x2000)],
            0x4000..=0x5FFF => {
                let off = 0x10000
                    + usize::from(self.shared.main_bank & 7) * 0x2000
                    + usize::from(addr - 0x4000);
                self.shared.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x6800..=0x6BFF => self.shared.cus30_read(addr - 0x6800),
            0x7800..=0x7FFF => 0xFF, // watchdog
            0x8000..=0xFFFF => self.shared.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x0FFF => self.shared.videoram[0][usize::from(addr)] = val,
            0x1000..=0x1FFF => self.shared.videoram[1][usize::from(addr - 0x1000)] = val,
            0x2000..=0x37FF => self.shared.spriteram[usize::from(addr - 0x2000)] = val,
            0x3800..=0x3801 => {
                self.shared.scroll[0] = u16::from(val) + 256 * (addr - 0x3800);
            }
            0x3A00..=0x3A01 => {
                self.shared.scroll[1] = u16::from(val) + 256 * (addr - 0x3A00);
            }
            0x3C00 => {
                self.shared.main_bank = val & 0x07;
                self.shared.palette_bank = (val >> 3) & 0x03;
            }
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
                self.shared.flip_screen = ((addr - 0x9000) & 0x0800) == 0;
            }
            _ => {}
        }
    }
}

struct McuBus<'a> {
    shared: &'a mut PaclandShared,
}

impl M6800Bus for McuBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x1000..=0x13FF => self.shared.cus30_read(addr - 0x1000),
            0x8000..=0x9FFF => {
                self.shared.mcu_sub_rom.get(usize::from(addr - 0x8000)).copied().unwrap_or(0xFF)
            }
            0xC000..=0xC7FF => self.shared.mcu_ram[usize::from(addr - 0xC000)],
            0xD000..=0xD003 => self.shared.input_r(addr - 0xD000),
            0xF000..=0xFFFF => {
                self.shared.mcu_rom.get(usize::from(addr - 0xF000)).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x1000..=0x13FF => self.shared.cus30_write(addr - 0x1000, val),
            0x2000..=0x3FFF => {} // watchdog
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
            1 => self.shared.in2,
            2 => 0xFF, // Required for LED/port2 logic
            _ => 0xFF,
        }
    }
}

/// Namco Pac-Land board driver.
pub struct PaclandDriver {
    desc: &'static RomSetDesc,
    main_cpu: M6809,
    mcu: M6800,
    shared: PaclandShared,
    fg_chars: Vec<u8>,
    num_fg_chars: usize,
    bg_chars: Vec<u8>,
    num_bg_chars: usize,
    sprites: Vec<u8>,
    num_sprites: usize,
    palette_banks: [[[u8; 4]; 256]; 4],
    fg_lut: [u8; 1024],
    bg_lut: [u8; 1024],
    spr_lut: [u8; 1024],
    rgba: Vec<u8>,
    ind_buf: Vec<u8>,
    pri_buf: Vec<u8>,
    top_spr_buf: Vec<u8>,
    mixer: AudioMixer,
    wsg_buf: Vec<i16>,
    wsg_accum: u64,
    audio_frame_accum: u64,
    cpu_speed_percent: u32,
}

impl PaclandDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.region("maincpu").ok_or("missing maincpu region")?.to_vec();
        let mcu_rom = rom_set.region("mcu").ok_or("missing mcu region")?.to_vec();
        let mcu_sub_rom = rom_set.region("mcusub").ok_or("missing mcusub region")?.to_vec();
        let fg_rom = rom_set.region("fg_chars").ok_or("missing fg_chars region")?;
        let bg_rom = rom_set.region("bg_chars").ok_or("missing bg_chars region")?;
        let spr_rom = rom_set.region("sprites").ok_or("missing sprites region")?;
        let proms = rom_set.region("proms").ok_or("missing proms region")?;

        let (fg_chars, num_fg_chars) = decode_pacland_chars(fg_rom);
        let (bg_chars, num_bg_chars) = decode_pacland_chars(bg_rom);
        let (sprites, num_sprites) = decode_pacland_sprites(spr_rom);
        let (palette_banks, fg_lut, bg_lut, spr_lut) = decode_pacland_palettes(proms);

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: M6809::new(),
            mcu: M6800::new(M6800Variant::Hd63701),
            shared: PaclandShared {
                main_rom,
                mcu_rom,
                mcu_sub_rom,
                videoram: [[0; 0x1000]; 2],
                spriteram: [0; 0x1800],
                mcu_ram: [0; 0x800],
                cus30_shared: [0; 0x400],
                wsg: NamcoWsg::new_cus30(),
                scroll: [0; 2],
                main_bank: 0,
                palette_bank: 0,
                flip_screen: false,
                main_irq_mask: false,
                mcu_irq_mask: false,
                mcu_reset: true,
                mcu_reset_edge: false,
                clear_main_irq: false,
                clear_mcu_irq: false,
                inputs: [0xFF, 0xFF, 0xFF, 0xFF],
                in2: 0xFF,
            },
            fg_chars,
            num_fg_chars,
            bg_chars,
            num_bg_chars,
            sprites,
            num_sprites,
            palette_banks,
            fg_lut,
            bg_lut,
            spr_lut,
            rgba: vec![0; SCREEN_W * SCREEN_H * 4],
            ind_buf: vec![0; SCREEN_W * SCREEN_H],
            pri_buf: vec![0; SCREEN_W * SCREEN_H],
            top_spr_buf: vec![0; SCREEN_W * SCREEN_H],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            wsg_buf: Vec::with_capacity(1024),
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

        let mut dswa = 0xFFu8; // 3 lives, 1C/1C, demo sounds on, test off
        if test {
            dswa &= !0x80;
        }
        let dswb = 0xFFu8;

        let mut in0 = 0xFFu8;
        if p2.has(ArcadePad::RIGHT) || p2.has(ArcadePad::BTN2) {
            in0 &= !0x01;
        }
        if p1.has(ArcadePad::SERVICE) {
            in0 &= !0x02;
        }
        if p1.has(ArcadePad::COIN) {
            in0 &= !0x04;
        }
        if p2.has(ArcadePad::COIN) {
            in0 &= !0x08;
        }
        if p1.has(ArcadePad::START) {
            in0 &= !0x10;
        }
        if p2.has(ArcadePad::START) {
            in0 &= !0x20;
        }
        if test {
            in0 &= !0x40;
        }

        // Modern gamepad friendly: Left/Right/A/B/X all map seamlessly to Pac-Land's
        // original 3-button Left / Right / Jump controls.
        let mut in2 = 0xFFu8;
        if p1.has(ArcadePad::BTN1) {
            in2 &= !0x08; // P1 Jump
        }
        if p1.has(ArcadePad::LEFT) || p1.has(ArcadePad::BTN3) {
            in2 &= !0x10; // P1 Left
        }
        if p1.has(ArcadePad::RIGHT) || p1.has(ArcadePad::BTN2) {
            in2 &= !0x20; // P1 Right
        }
        if p2.has(ArcadePad::BTN1) {
            in2 &= !0x40; // P2 Jump
        }
        if p2.has(ArcadePad::LEFT) || p2.has(ArcadePad::BTN3) {
            in2 &= !0x80; // P2 Left
        }

        self.shared.inputs = [dswa, dswb, in0, 0xFF];
        self.shared.in2 = in2;
    }

    fn render_video(&mut self) {
        let flip = self.shared.flip_screen;
        self.pri_buf.fill(0);
        self.top_spr_buf.fill(0);

        // 1. Mark high-priority cookie-cut sprite mask (palette entry < 0x80)
        self.draw_sprites(flip, 0);

        // 2. Background tilemap (visarea X = 3*8..39*8, Y = 2*8..30*8)
        let bg_scroll_x = i32::from(self.shared.scroll[1]) + if flip { 340 } else { 3 };
        for sy in 0..SCREEN_H {
            let vis_y = sy + 16;
            let py = if flip { 255 - vis_y } else { vis_y };
            let row = (py >> 3) & 31;
            let ty = py & 7;
            for sx in 0..SCREEN_W {
                let vis_x = sx + 24;
                let px = if flip { 511 - vis_x } else { vis_x };
                let scrolled_x = (px as i32 + bg_scroll_x).rem_euclid(512) as usize;
                let col = (scrolled_x >> 3) & 63;
                let tx = scrolled_x & 7;
                let offs = (row * 64 + col) * 2;
                let b0 = usize::from(self.shared.videoram[1][offs]);
                let attr = usize::from(self.shared.videoram[1][offs + 1]);
                let code = (b0 + ((attr & 1) << 8)) % self.num_bg_chars.max(1);
                let color = ((attr & 0x3E) >> 1) + ((code & 0x1C0) >> 1);
                let flipx = ((attr >> 6) & 1) != 0;
                let flipy = ((attr >> 7) & 1) != 0;
                let lx = if flipx { 7 - tx } else { tx };
                let ly = if flipy { 7 - ty } else { ty };
                let pen = self.bg_chars[code * 64 + ly * 8 + lx];
                self.ind_buf[sy * SCREEN_W + sx] =
                    self.bg_lut[((color & 0xFF) << 2) | usize::from(pen & 3)];
            }
        }

        // 3. Low-priority FG tiles (cat 0)
        self.draw_fg(flip, 0);

        // 4. Sprites (regular transparency: 0x7F and 0xFF transparent)
        self.draw_sprites(flip, 1);

        // 5. Capture topmost sprite pixels (>= 0xF0 and != 0xFF) that won sprite-sprite priority
        self.draw_sprites(flip, 2);

        // 6. High-priority FG tiles (cat 1)
        self.draw_fg(flip, 1);

        // 7. Re-apply topmost sprite pixels (>= 0xF0)
        for idx in 0..SCREEN_W * SCREEN_H {
            let top = self.top_spr_buf[idx];
            if top != 0 {
                self.ind_buf[idx] = top;
            }
        }

        let pal = &self.palette_banks[usize::from(self.shared.palette_bank & 3)];
        for (idx, &ind) in self.ind_buf.iter().enumerate() {
            self.rgba[idx * 4..idx * 4 + 4].copy_from_slice(&pal[usize::from(ind)]);
        }
    }

    fn draw_fg(&mut self, flip: bool, priority: u8) {
        let fg_scroll_base = i32::from(self.shared.scroll[0]) - if flip { 7 } else { 0 };
        let fg_dx = if flip { 336 } else { 0 };
        for sy in 0..SCREEN_H {
            let vis_y = sy + 16;
            let py = if flip { 255 - vis_y } else { vis_y };
            let row = (py >> 3) & 31;
            let ty = py & 7;
            let row_scroll = if (5..29).contains(&row) { fg_scroll_base } else { 0 };
            for sx in 0..SCREEN_W {
                let dst = sy * SCREEN_W + sx;
                if self.pri_buf[dst] != 0 {
                    continue;
                }
                let vis_x = sx + 24;
                let px = if flip { 511 - vis_x } else { vis_x };
                let scrolled_x = (px as i32 + row_scroll + fg_dx).rem_euclid(512) as usize;
                let col = (scrolled_x >> 3) & 63;
                let tx = scrolled_x & 7;
                let offs = (row * 64 + col) * 2;
                let b0 = usize::from(self.shared.videoram[0][offs]);
                let attr = usize::from(self.shared.videoram[0][offs + 1]);
                let cat = if (attr & 0x20) != 0 { 1 } else { 0 };
                if cat != priority {
                    continue;
                }
                let code = (b0 + ((attr & 1) << 8)) % self.num_fg_chars.max(1);
                let color = ((attr & 0x1E) >> 1) + ((code & 0x1E0) >> 1);
                let flipx = ((attr >> 6) & 1) != 0;
                let flipy = ((attr >> 7) & 1) != 0;
                let lx = if flipx { 7 - tx } else { tx };
                let ly = if flipy { 7 - ty } else { ty };
                let pen = self.fg_chars[code * 64 + ly * 8 + lx];
                let ind = self.fg_lut[((color & 0xFF) << 2) | usize::from(pen & 3)];
                if (ind & 0x7F) != 0x7F {
                    self.ind_buf[dst] = ind;
                }
            }
        }
    }

    fn draw_sprites(&mut self, flip: bool, mode: u8) {
        let base = 0x780usize;
        let spr2 = 0xF80usize;
        let spr3 = 0x1780usize;
        let gfx_offs = [[0usize, 1], [2, 3]];

        for offs in (0..0x80).step_by(2) {
            let mut sprite = usize::from(self.shared.spriteram[base + offs])
                + (usize::from(self.shared.spriteram[spr3 + offs] & 0x80) << 1);
            let color = usize::from(self.shared.spriteram[base + offs + 1] & 0x3F);
            let sx = i32::from(self.shared.spriteram[spr2 + offs + 1])
                + 0x100 * i32::from(self.shared.spriteram[spr3 + offs + 1] & 1)
                - 47
                - 24; // visarea min_x = 24
            let mut sy = 256 - i32::from(self.shared.spriteram[spr2 + offs]) + 9;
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
            sy -= 16 * (sizey as i32 + 1);
            sy = (sy & 0xFF) - 16 - 16; // wraparound -16, minus visarea min_y=16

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
                        let draw_y = if flip { SCREEN_H - 1 - dy as usize } else { dy as usize };
                        for px in 0..16i32 {
                            let dx = gx + px;
                            if dx < 0 || dx >= SCREEN_W as i32 {
                                continue;
                            }
                            let src_x = if flipx { 15 - px } else { px } as usize;
                            let pen = self.sprites[spr_off + src_y * 16 + src_x];
                            let ind = self.spr_lut[(color << 4) | usize::from(pen & 0x0F)];
                            let draw_x =
                                if flip { SCREEN_W - 1 - dx as usize } else { dx as usize };
                            let dst = draw_y * SCREEN_W + draw_x;
                            match mode {
                                0 => {
                                    if ind < 0x80 {
                                        self.pri_buf[dst] = 1;
                                    }
                                }
                                1 => {
                                    if (ind & 0x7F) != 0x7F {
                                        self.ind_buf[dst] = ind;
                                    }
                                }
                                _ => {
                                    if ind >= 0xF0 && ind != 0xFF && self.ind_buf[dst] == ind {
                                        self.top_spr_buf[dst] = ind;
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

impl ArcadeDriver for PaclandDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Namco Pac-Land (MC6809E 1.536 MHz + HD63701V0 MCU + Namco CUS30 WSG)".to_owned()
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
                    ran += self.mcu.step(&mut mbus);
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
        self.shared.videoram[0].fill(0);
        self.shared.videoram[1].fill(0);
        self.shared.spriteram.fill(0);
        self.shared.mcu_ram.fill(0);
        self.shared.cus30_shared.fill(0);
        self.shared.wsg.reset(true);
        self.shared.scroll = [0; 2];
        self.shared.main_bank = 0;
        self.shared.palette_bank = 0;
        self.shared.flip_screen = false;
        self.shared.main_irq_mask = false;
        self.shared.mcu_irq_mask = false;
        self.shared.mcu_reset = true;
        self.shared.mcu_reset_edge = false;
        self.shared.clear_main_irq = false;
        self.shared.clear_mcu_irq = false;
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
        io.section(*b"PCLD", 1, |io, _| {
            self.main_cpu.state(io);
            self.mcu.state(io);
            self.shared.videoram[0].state(io);
            self.shared.videoram[1].state(io);
            self.shared.spriteram.state(io);
            self.shared.mcu_ram.state(io);
            self.shared.cus30_shared.state(io);
            self.shared.wsg.state(io);
            self.shared.scroll.state(io);
            self.shared.main_bank.state(io);
            self.shared.palette_bank.state(io);
            self.shared.flip_screen.state(io);
            self.shared.main_irq_mask.state(io);
            self.shared.mcu_irq_mask.state(io);
            self.shared.mcu_reset.state(io);
            self.shared.mcu_reset_edge.state(io);
            self.wsg_accum.state(io);
            self.audio_frame_accum.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.spriteram)
    }
}

/// Constructs a Namco Pac-Land board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(PaclandDriver::new(rom_set, config)?))
}

type PaclandPalettes = ([[[u8; 4]; 256]; 4], [u8; 1024], [u8; 1024], [u8; 1024]);

fn decode_pacland_palettes(proms: &[u8]) -> PaclandPalettes {
    let mut banks = [[[0u8; 4]; 256]; 4];
    for (bank, bank_pal) in banks.iter_mut().enumerate() {
        let base = bank * 256;
        for (i, slot) in bank_pal.iter_mut().enumerate() {
            let rg = proms.get(base + i).copied().unwrap_or(0);
            let b = proms.get(base + i + 0x400).copied().unwrap_or(0);
            *slot = namco_rgb444_prom(rg & 0x0F, rg >> 4, b & 0x0F);
        }
    }
    let mut fg_lut = [0u8; 1024];
    let mut bg_lut = [0u8; 1024];
    let mut spr_lut = [0u8; 1024];
    for i in 0..1024 {
        fg_lut[i] = proms.get(0x800 + i).copied().unwrap_or(0);
        bg_lut[i] = proms.get(0xC00 + i).copied().unwrap_or(0);
        spr_lut[i] = proms.get(0x1000 + i).copied().unwrap_or(0);
    }
    (banks, fg_lut, bg_lut, spr_lut)
}

fn decode_pacland_chars(rom: &[u8]) -> (Vec<u8>, usize) {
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

fn decode_pacland_sprites(rom: &[u8]) -> (Vec<u8>, usize) {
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
                let b0 = rom.get(off).copied().unwrap_or(0);
                let b1 = rom.get(half + off).copied().unwrap_or(0);
                let shift = 3 - (x & 3);
                let p0 = (b0 >> (4 + shift)) & 1;
                let p1 = (b0 >> shift) & 1;
                let p2 = (b1 >> (4 + shift)) & 1;
                let p3 = (b1 >> shift) & 1;
                out[dst + y * 16 + x] = (p0 << 3) | (p1 << 2) | (p2 << 1) | p3;
            }
        }
    }
    (out, count)
}
