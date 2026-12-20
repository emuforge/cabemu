//! Namco Bosconian (`bosco`, `bosco3`, `bosco1`, `bosco1o`, `boscomd`, `boscomdo`)
//! and Galaga-extended (`gatsbee`) arcade board drivers.
//!
//! Hardware architecture (audited BSD-3-Clause MAME `mame0289` `src/mame/namco/galaga.cpp`,
//! `src/mame/namco/bosco.cpp`, `src/mame/namco/bosco.h`, `src/mame/namco/galaga_a.cpp`,
//! `src/mame/namco/starfield_05xx.cpp`):
//! - Bosconian (`bosco`): 3x Z80 @ `3.072 MHz`, dual Namco 06xx bus controllers
//!   (`06xx_0` -> 51xx/50xx_1/54xx on Main CPU, `06xx_1` -> 50xx_2/52xx on Sub CPU),
//!   Namco 05xx X+Y scrolling starfield, scrolling 32x32 playfield, 8x32 radar, 6 sprites,
//!   and 12 bullets (`288 x 224` horizontal, `Orientation::Horizontal`), 3-voice `forge-namco-wsg`
//!   clocked at `96,000 Hz`, Namco 54xx explosions, and Namco 52xx speech sample player.
//! - Gatsbee (`galaga_ext`): Galaga 3x Z80 board with `extralatch` (`0x0000..=0x0007`)
//!   character bank select and vertical joystick controls.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{NAMCO_WSG, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_namco_wsg::NamcoWsg;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::namco_common::{
    NAMCO_AUDIO_SAMPLES_PER_FRAME, NAMCO_CYCLES_PER_LINE, NAMCO_TOTAL_LINES, NAMCO_VBLANK_LINE,
    NAMCO_WSG_SAMPLES_PER_FRAME, NAMCO_WSG_TICKS_PER_LINE, Namco06xx, Namco50xxHle, Namco51xxHle,
    Namco52xxHle, Starfield05xx, decode_char_2bpp, decode_sprite_bosco, decode_sprite_galaga,
};
use crate::golden::galaga::Namco54xxHle;
use crate::golden::namco_wsg::decode_namco_32_color_prom;
use crate::golden::pacman::pacman_scan_rows;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Namco Bosconian hardware.
pub const BOSCO_DRIVER_ID: &str = "bosco";
/// Board driver identifier for extended Galaga hardware (`gatsbee`).
pub const GALAGA_EXT_DRIVER_ID: &str = "galaga_ext";

fn decode_bosco_dots(gfx3: &[u8]) -> [[u8; 16]; 8] {
    let mut dots = [[0u8; 16]; 8];
    for (d, dot) in dots.iter_mut().enumerate() {
        let base = d * 16;
        if base + 16 > gfx3.len() {
            break;
        }
        for y in 0..4usize {
            for x in 0..4usize {
                let byte = gfx3[base + y * 4 + x];
                // dotlayout: plane offsets { 5, 6, 7 } => bits 2, 1, 0 of byte
                dot[y * 4 + x] = byte & 0x07;
            }
        }
    }
    dots
}

struct BoscoShared {
    share1: [u8; 0x0800],
    videoram: [u8; 0x1000],
    radarattr: [u8; 0x10],
    scrollx: u8,
    scrolly: u8,
    starcontrol: u8,
    starclr: bool,
    videolatch: u8,
    flip_screen: bool,
    wsg: NamcoWsg,
    n06_0: Namco06xx,
    n06_1: Namco06xx,
    n50_1: Namco50xxHle,
    n50_2: Namco50xxHle,
    n51: Namco51xxHle,
    n52: Namco52xxHle,
    n54: Namco54xxHle,
    main_irq_mask: bool,
    main_irq_pending: bool,
    sub_irq_mask: bool,
    sub_irq_pending: bool,
    sub2_nmi_mask: bool,
    sub_reset_n: bool,
    sub_reset_edge: bool,
    in0: u8,
    in1: u8,
    dswa: u8,
    dswb: u8,
}

impl Stateful for BoscoShared {
    fn state(&mut self, io: &mut StateIo) {
        self.share1.state(io);
        self.videoram.state(io);
        self.radarattr.state(io);
        self.scrollx.state(io);
        self.scrolly.state(io);
        self.starcontrol.state(io);
        self.starclr.state(io);
        self.videolatch.state(io);
        self.flip_screen.state(io);
        self.wsg.state(io);
        self.n06_0.state(io);
        self.n06_1.state(io);
        self.n50_1.state(io);
        self.n50_2.state(io);
        self.n51.state(io);
        self.n52.state(io);
        self.n54.state(io);
        self.main_irq_mask.state(io);
        self.main_irq_pending.state(io);
        self.sub_irq_mask.state(io);
        self.sub_irq_pending.state(io);
        self.sub2_nmi_mask.state(io);
        self.sub_reset_n.state(io);
        self.sub_reset_edge.state(io);
    }
}

struct BoscoCpuBus<'a> {
    cpu_idx: usize,
    rom: &'a [u8],
    shared: &'a mut BoscoShared,
}

impl Bus for BoscoCpuBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x6800..=0x6807 => {
                let off = address & 7;
                let bit0 = (self.shared.dswb >> off) & 1;
                let bit1 = (self.shared.dswa >> off) & 1;
                bit0 | (bit1 << 1)
            }
            0x7000..=0x70FF => {
                if !self.shared.n06_0.is_read() {
                    return 0x00;
                }
                let cs = self.shared.n06_0.cs_mask();
                let mut res = 0xFF;
                if (cs & 0x01) != 0 {
                    res &= self.shared.n51.read_next();
                }
                if (cs & 0x04) != 0 {
                    res &= self.shared.n50_1.read_next();
                }
                res
            }
            0x7100 => self.shared.n06_0.control,
            0x7800..=0x7FFF => self.shared.share1[usize::from(address - 0x7800)],
            0x8000..=0x8FFF => self.shared.videoram[usize::from(address - 0x8000)],
            0x9000..=0x90FF => {
                if !self.shared.n06_1.is_read() {
                    return 0x00;
                }
                let cs = self.shared.n06_1.cs_mask();
                let mut res = 0xFF;
                if (cs & 0x01) != 0 {
                    res &= self.shared.n50_2.read_next();
                }
                res
            }
            0x9100 => self.shared.n06_1.control,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x6800..=0x681F => {
                self.shared.wsg.write_reg(usize::from(address - 0x6800), value);
            }
            0x6820..=0x6827 => {
                let bit = (value & 1) != 0;
                match address & 7 {
                    0 => {
                        self.shared.main_irq_mask = bit;
                        if !bit {
                            self.shared.main_irq_pending = false;
                        }
                    }
                    1 => {
                        self.shared.sub_irq_mask = bit;
                        if !bit {
                            self.shared.sub_irq_pending = false;
                        }
                    }
                    2 => {
                        self.shared.sub2_nmi_mask = !bit;
                    }
                    3 => {
                        let prev = self.shared.sub_reset_n;
                        self.shared.sub_reset_n = bit;
                        if !bit {
                            self.shared.n50_1.reset();
                            self.shared.n51.reset();
                            self.shared.n54.reset();
                        } else if !prev {
                            self.shared.n51.release_reset();
                            self.shared.sub_reset_edge = true;
                        }
                    }
                    _ => {}
                }
            }
            0x6830 => {} // watchdog
            0x7000..=0x70FF => {
                if !self.shared.n06_0.is_read() {
                    let cs = self.shared.n06_0.cs_mask();
                    if (cs & 0x01) != 0 {
                        self.shared.n51.write(value & 0x07);
                    }
                    if (cs & 0x04) != 0 {
                        self.shared.n50_1.write(value);
                    }
                    if (cs & 0x08) != 0 {
                        self.shared.n54.write(value);
                    }
                }
            }
            0x7100 => {
                let (is_read, cs) = self.shared.n06_0.write_ctrl(value);
                if is_read {
                    if (cs & 0x01) != 0 {
                        self.shared.n51.begin_read(self.shared.in0, self.shared.in1);
                    }
                    if (cs & 0x04) != 0 {
                        self.shared.n50_1.begin_read();
                    }
                }
            }
            0x7800..=0x7FFF => self.shared.share1[usize::from(address - 0x7800)] = value,
            0x8000..=0x8FFF => self.shared.videoram[usize::from(address - 0x8000)] = value,
            0x9000..=0x90FF => {
                if !self.shared.n06_1.is_read() {
                    let cs = self.shared.n06_1.cs_mask();
                    if (cs & 0x01) != 0 {
                        self.shared.n50_2.write(value);
                    }
                    if (cs & 0x02) != 0 {
                        self.shared.n52.write(value);
                    }
                }
            }
            0x9100 => {
                let (is_read, cs) = self.shared.n06_1.write_ctrl(value);
                if is_read && (cs & 0x01) != 0 {
                    self.shared.n50_2.begin_read();
                }
            }
            0x9800..=0x980F => self.shared.radarattr[usize::from(address - 0x9800)] = value,
            0x9810 => self.shared.scrollx = value,
            0x9820 => self.shared.scrolly = value,
            0x9830 => self.shared.starcontrol = value,
            0x9840 => self.shared.starclr = false,
            0x9870..=0x9877 => {
                let bit_idx = (address & 7) as u8;
                let bit = (value & 1) != 0;
                if bit {
                    self.shared.videolatch |= 1 << bit_idx;
                } else {
                    self.shared.videolatch &= !(1 << bit_idx);
                }
                if bit_idx == 0 {
                    // Inverted flip_screen on Q0
                    self.shared.flip_screen = !bit;
                } else if bit_idx == 7 && !bit {
                    self.shared.n50_2.reset();
                    self.shared.n52.reset();
                }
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
        match self.cpu_idx {
            0 => self.shared.main_irq_pending,
            1 => self.shared.sub_irq_pending,
            _ => false,
        }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        match self.cpu_idx {
            0 => self.shared.main_irq_pending = false,
            1 => self.shared.sub_irq_pending = false,
            _ => {}
        }
        0xFF
    }
}

/// Namco Bosconian 3-Z80 arcade board driver.
pub struct BoscoDriver {
    desc: &'static RomSetDesc,
    rom_main: Vec<u8>,
    rom_sub: Vec<u8>,
    rom_sub2: Vec<u8>,
    tiles: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    dots: [[u8; 16]; 8],
    palette_32: [[u8; 4]; 32],
    char_lut: [u8; 256],
    sprite_lut: [u8; 256],
    main_cpu: Cpu,
    sub_cpu: Cpu,
    sub2_cpu: Cpu,
    shared: BoscoShared,
    starfield: Starfield05xx,
    fb: Framebuffer,
    mixer: AudioMixer,
    wsg_buf: Vec<i16>,
    discrete_buf: Vec<i16>,
    config: DriverConfig,
}

impl BoscoDriver {
    /// Creates a new Bosconian driver from a validated ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error string if required Bosconian ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let rom_main = rom_set.require_region("maincpu")?.to_vec();
        let rom_sub = rom_set.require_region("sub")?.to_vec();
        let rom_sub2 = rom_set.require_region("sub2")?.to_vec();
        let gfx1 = rom_set.require_region("gfx1")?;
        let gfx2 = rom_set.require_region("gfx2")?;
        let gfx3 = rom_set.require_region("gfx3")?;
        let proms = rom_set.require_region("proms")?;
        let namco = rom_set.require_region("namco")?;
        let speech_rom = rom_set.region("52xx").unwrap_or(&[]);

        let tiles = decode_char_2bpp(gfx1);
        let sprites = decode_sprite_bosco(gfx2);
        let dots = decode_bosco_dots(gfx3);
        let palette_32 = decode_namco_32_color_prom(proms);

        let mut char_lut = [0x1Fu8; 256];
        let mut sprite_lut = [0x0Fu8; 256];
        if proms.len() >= 32 + 256 {
            for i in 0..256usize {
                let p = proms[32 + i] & 0x0F;
                char_lut[i] = p | 0x10;
                sprite_lut[i] = p;
            }
        }

        let shared = BoscoShared {
            share1: [0; 0x0800],
            videoram: [0; 0x1000],
            radarattr: [0; 0x10],
            scrollx: 0,
            scrolly: 0,
            starcontrol: 0,
            starclr: true,
            videolatch: 0x01,
            flip_screen: false,
            wsg: NamcoWsg::new_3voice(namco),
            n06_0: Namco06xx::new(64),
            n06_1: Namco06xx::new(512),
            n50_1: Namco50xxHle::new(),
            n50_2: Namco50xxHle::new(),
            n51: Namco51xxHle::new(),
            n52: Namco52xxHle::new(speech_rom),
            n54: Namco54xxHle::new(),
            main_irq_mask: false,
            main_irq_pending: false,
            sub_irq_mask: false,
            sub_irq_pending: false,
            sub2_nmi_mask: false,
            sub_reset_n: false,
            sub_reset_edge: false,
            in0: 0xFF,
            in1: 0xFF,
            dswa: 0xF7,
            dswb: 0xA7,
        };

        Ok(Self {
            desc: rom_set.desc,
            rom_main,
            rom_sub,
            rom_sub2,
            tiles,
            sprites,
            dots,
            palette_32,
            char_lut,
            sprite_lut,
            main_cpu: crate::z80::power_on(),
            sub_cpu: crate::z80::power_on(),
            sub2_cpu: crate::z80::power_on(),
            shared,
            starfield: Starfield05xx::new(0, 16, 224),
            fb: Framebuffer::new(288, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            wsg_buf: Vec::with_capacity(NAMCO_WSG_SAMPLES_PER_FRAME),
            discrete_buf: vec![0; NAMCO_AUDIO_SAMPLES_PER_FRAME],
            config: *config,
        })
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::UP) {
            in0 &= !0x01;
        }
        if p1.has(ArcadePad::RIGHT) {
            in0 &= !0x02;
        }
        if p1.has(ArcadePad::DOWN) {
            in0 &= !0x04;
        }
        if p1.has(ArcadePad::LEFT) {
            in0 &= !0x08;
        }
        if p2.has(ArcadePad::UP) {
            in0 &= !0x10;
        }
        if p2.has(ArcadePad::RIGHT) {
            in0 &= !0x20;
        }
        if p2.has(ArcadePad::DOWN) {
            in0 &= !0x40;
        }
        if p2.has(ArcadePad::LEFT) {
            in0 &= !0x80;
        }

        let mut in1 = 0xFFu8;
        if p1.has(ArcadePad::BTN1) {
            in1 &= !0x01;
        }
        if p2.has(ArcadePad::BTN1) {
            in1 &= !0x02;
        }
        if p1.has(ArcadePad::START) {
            in1 &= !0x04;
        }
        if p2.has(ArcadePad::START) {
            in1 &= !0x08;
        }
        if p1.has(ArcadePad::COIN) {
            in1 &= !0x10;
        }
        if p2.has(ArcadePad::COIN) {
            in1 &= !0x20;
        }
        if p1.has(ArcadePad::SERVICE) {
            in1 &= !0x40;
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            in1 &= !0x80;
        }

        let dswa = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            let diff = match self.config.difficulty {
                Difficulty::Default | Difficulty::Normal => 0x03,
                Difficulty::Easiest | Difficulty::Easy => 0x01,
                Difficulty::Hard => 0x00,
                Difficulty::Hardest => 0x02,
            };
            0xF4 | diff
        };
        let mut dswb = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            0xA7
        };
        if self.config.free_play {
            dswb &= !0x07;
        }

        self.shared.in0 = in0;
        self.shared.in1 = in1;
        self.shared.dswa = dswa;
        self.shared.dswb = dswb;
    }

    fn render_video(&mut self) {
        let rgba = self.fb.rgba_mut();
        for px in rgba.as_chunks_mut::<4>().0 {
            *px = [0, 0, 0, 0xFF];
        }

        let flip = self.shared.flip_screen;
        let (bg_min_x, bg_max_x, fg_min_x, fg_max_x) = if flip {
            (64usize, 288usize, 0usize, 64usize)
        } else {
            (0usize, 224usize, 224usize, 288usize)
        };

        // 1. Namco 05xx starfield
        self.starfield.draw(rgba, 288, 224, bg_min_x, bg_max_x, flip);

        // 2. Sprites (6 entries at videoram[0x3D4..0x3E0] and [0xBD4..0xBE0])
        for offs in (0..0x0Cusize).step_by(2) {
            let s1_0 = self.shared.videoram[0x3D4 + offs];
            let s1_1 = self.shared.videoram[0x3D4 + offs + 1];
            let s2_0 = self.shared.videoram[0xBD4 + offs];
            let s2_1 = self.shared.videoram[0xBD4 + offs + 1];

            let mut sx = i32::from(s1_1) - 2;
            if flip {
                sx += 31;
            }
            let sy = (240 - i32::from(s2_0)) - 16;
            let flipx = (s1_0 & 1) != 0;
            let flipy = (s1_0 & 2) != 0;
            let code = usize::from((s1_0 & 0xFC) >> 2) % self.sprites.len();
            let color = usize::from(s2_1 & 0x3F);
            let lut_base = color * 4;
            let spr = &self.sprites[code];

            for py in 0..16usize {
                let dy = sy + py as i32;
                if !(0..224).contains(&dy) {
                    continue;
                }
                let src_y = if flipy { 15 - py } else { py };
                let row_ptr = (dy as usize) * 288 * 4;
                for px_i in 0..16usize {
                    let dx = sx + px_i as i32;
                    if dx < bg_min_x as i32 || dx >= bg_max_x as i32 {
                        continue;
                    }
                    let src_x = if flipx { 15 - px_i } else { px_i };
                    let pen = usize::from(spr[src_y * 16 + src_x]);
                    let pal_idx = usize::from(self.sprite_lut[lut_base + pen]);
                    if pal_idx == 0x0F {
                        continue;
                    }
                    let off = row_ptr + (dx as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&self.palette_32[pal_idx]);
                }
            }
        }

        // 3. Scrolling 32x32 playfield tilemap (`videoram[0x400..0x800]` + attr `[0xC00..0x1000]`)
        let scrollx = i32::from(self.shared.scrollx);
        let scrolly = i32::from(self.shared.scrolly);
        for y in 0..224usize {
            let vy = (y + 16) as i32;
            let map_y =
                if flip { (255 - vy + scrolly) & 255 } else { (vy + scrolly) & 255 } as usize;
            let ty = map_y >> 3;
            let py_raw = map_y & 7;
            let row_ptr = y * 288 * 4;
            for x in bg_min_x..bg_max_x {
                let map_x = if flip {
                    (287 - x as i32 + scrollx) & 255
                } else {
                    (x as i32 + scrollx) & 255
                } as usize;
                let tx = map_x >> 3;
                let px_raw = map_x & 7;
                let tile_idx = 0x400 + (ty << 5) + tx;
                let code = usize::from(self.shared.videoram[tile_idx]) % self.tiles.len();
                let attr = self.shared.videoram[tile_idx + 0x800];
                let color = usize::from(attr & 0x3F);
                // `TILE_FLIPYX(attr >> 6) ^ TILE_FLIPX`: bit 6 flips X, bit 7 flips Y, and the
                // characters are stored mirrored in X.
                let fx = ((attr & 0x40) != 0) ^ true;
                let fy = (attr & 0x80) != 0;
                let src_y = if fy { 7 - py_raw } else { py_raw };
                let src_x = if fx { 7 - px_raw } else { px_raw };
                let pen = usize::from(self.tiles[code][src_y * 8 + src_x]);
                let pal_idx = usize::from(self.char_lut[color * 4 + pen]);
                if pal_idx == 0x1F {
                    continue;
                }
                let off = row_ptr + x * 4;
                rgba[off..off + 4].copy_from_slice(&self.palette_32[pal_idx]);
            }
        }

        // 4. Radar / status 8x32 tilemap (`videoram[0x000..0x400]` + attr `[0x800..0xC00]`)
        for y in 0..224usize {
            let vy = if flip { 255 - (y + 16) } else { y + 16 };
            let ty = (vy >> 3) & 31;
            let py_raw = vy & 7;
            let row_ptr = y * 288 * 4;
            for x in fg_min_x..fg_max_x {
                let vx = if flip { 287 - x } else { x };
                let tx = (vx >> 3) & 7;
                let px_raw = vx & 7;
                let tile_idx = (ty << 5) + tx;
                let code = usize::from(self.shared.videoram[tile_idx]) % self.tiles.len();
                let attr = self.shared.videoram[tile_idx + 0x800];
                let color = usize::from(attr & 0x3F);
                // `TILE_FLIPYX(attr >> 6) ^ TILE_FLIPX`: bit 6 flips X, bit 7 flips Y, and the
                // characters are stored mirrored in X.
                let fx = ((attr & 0x40) != 0) ^ true;
                let fy = (attr & 0x80) != 0;
                let src_y = if fy { 7 - py_raw } else { py_raw };
                let src_x = if fx { 7 - px_raw } else { px_raw };
                let pen = usize::from(self.tiles[code][src_y * 8 + src_x]);
                let pal_idx = usize::from(self.char_lut[color * 4 + pen]);
                if pal_idx == 0x1F {
                    continue;
                }
                let off = row_ptr + x * 4;
                rgba[off..off + 4].copy_from_slice(&self.palette_32[pal_idx]);
            }
        }

        // 5. Bullets and radar dots (entries 4..16)
        for offs in 4..16usize {
            let rx = self.shared.videoram[0x3F0 + offs];
            let ry = self.shared.videoram[0xBF0 + offs];
            let ra = self.shared.radarattr[offs];
            let mut x = i32::from(rx) + (i32::from((!ra) & 1) << 8) - 2;
            let mut y = (251 - i32::from(ry)) - 16;
            if flip {
                x -= 1;
                y += 2;
            }
            let code = usize::from(((ra & 0x0E) >> 1) ^ 0x07);
            let dot = &self.dots[code];
            let df = !flip;

            for py in 0..4usize {
                let dy = y + py as i32;
                if !(0..224).contains(&dy) {
                    continue;
                }
                let src_y = if df { 3 - py } else { py };
                let row_ptr = (dy as usize) * 288 * 4;
                for px_i in 0..4usize {
                    let dx = x + px_i as i32;
                    if !(0..288).contains(&dx) {
                        continue;
                    }
                    let src_x = if df { 3 - px_i } else { px_i };
                    let pen = dot[src_y * 4 + src_x];
                    if pen >= 4 {
                        continue;
                    }
                    let pal_idx = 31 - usize::from(pen);
                    let off = row_ptr + (dx as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&self.palette_32[pal_idx]);
                }
            }
        }

        // 6. Hardware 3-pixel radar shift (H offsets 221..223 skipped)
        for y in 0..224usize {
            let row_ptr = y * 288 * 4;
            if flip {
                for x in (0..64usize).rev() {
                    let src = row_ptr + x * 4;
                    let dst = row_ptr + (x + 3) * 4;
                    rgba.copy_within(src..src + 4, dst);
                }
                for x in 0..3usize {
                    let off = row_ptr + x * 4;
                    rgba[off..off + 4].copy_from_slice(&[0, 0, 0, 0xFF]);
                }
            } else {
                for x in 224..288usize {
                    let src = row_ptr + x * 4;
                    let dst = row_ptr + (x - 3) * 4;
                    rgba.copy_within(src..src + 4, dst);
                }
                for x in 285..288usize {
                    let off = row_ptr + x * 4;
                    rgba[off..off + 4].copy_from_slice(&[0, 0, 0, 0xFF]);
                }
            }
        }
    }
}

/// Registry constructor for [`BoscoDriver`].
///
/// # Errors
/// Returns an error string if required Bosconian ROM regions are missing.
pub fn create_bosco_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(BoscoDriver::new(rom_set, config)?))
}

impl ArcadeDriver for BoscoDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Namco Bosconian (3x Z80 @ 3.072 MHz, WSG + 06xx/50xx/51xx/52xx/54xx HLE, 288x224)"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let slice_cycles = (NAMCO_CYCLES_PER_LINE * speed) / 100;
        self.wsg_buf.clear();

        for line in 0..NAMCO_TOTAL_LINES {
            let main_target = self.main_cpu.cycles() + slice_cycles;
            {
                let mut bus =
                    BoscoCpuBus { cpu_idx: 0, rom: &self.rom_main, shared: &mut self.shared };
                self.main_cpu.run(&mut bus, main_target);
            }

            if self.shared.sub_reset_edge {
                self.shared.sub_reset_edge = false;
                self.sub_cpu.reset();
                self.sub2_cpu.reset();
            }

            self.shared.n51.tick(slice_cycles as u32);
            if self.shared.n06_0.tick(slice_cycles as u32) {
                self.main_cpu.nmi();
            }

            if self.shared.sub_reset_n {
                let sub_target = self.sub_cpu.cycles() + slice_cycles;
                {
                    let mut bus =
                        BoscoCpuBus { cpu_idx: 1, rom: &self.rom_sub, shared: &mut self.shared };
                    self.sub_cpu.run(&mut bus, sub_target);
                }

                if self.shared.n06_1.tick(slice_cycles as u32) {
                    self.sub_cpu.nmi();
                }

                let sub2_target = self.sub2_cpu.cycles() + slice_cycles;
                {
                    let mut bus =
                        BoscoCpuBus { cpu_idx: 2, rom: &self.rom_sub2, shared: &mut self.shared };
                    self.sub2_cpu.run(&mut bus, sub2_target);
                }
            }

            if (line == 64 || line == 192) && self.shared.sub_reset_n && self.shared.sub2_nmi_mask {
                self.sub2_cpu.nmi();
            }

            if line == NAMCO_VBLANK_LINE {
                self.starfield.set_scroll_speed(
                    self.shared.starcontrol & 0x07,
                    (self.shared.starcontrol >> 3) & 0x07,
                );
                self.starfield.set_active_sets(
                    (self.shared.videolatch >> 4) & 1,
                    ((self.shared.videolatch >> 5) & 1) | 2,
                );
                self.starfield.set_enabled(!self.shared.starclr);
                if self.shared.main_irq_mask {
                    self.shared.main_irq_pending = true;
                }
                if self.shared.sub_reset_n && self.shared.sub_irq_mask {
                    self.shared.sub_irq_pending = true;
                }
            }

            for _ in 0..NAMCO_WSG_TICKS_PER_LINE {
                let raw = self.shared.wsg.tick_mono();
                if render_audio {
                    self.wsg_buf.push((raw * 64).clamp(-32_768, 32_767) as i16);
                }
            }
        }

        if render_video {
            self.render_video();
        }

        self.discrete_buf.fill(0);
        self.shared.n54.mix_mono(&mut self.discrete_buf);
        self.shared.n52.mix_mono(&mut self.discrete_buf);
        if render_audio {
            self.mixer.begin_frame(NAMCO_AUDIO_SAMPLES_PER_FRAME);
            self.mixer.mix_resampled_mono(&self.wsg_buf, route(0.90 * 10.0 / 16.0, NAMCO_WSG));
            self.mixer.mix_mono(&self.discrete_buf, 256);
            let _ = self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.sub_cpu = crate::z80::power_on();
        self.sub2_cpu = crate::z80::power_on();
        self.shared.share1.fill(0);
        self.shared.videoram.fill(0);
        self.shared.radarattr.fill(0);
        self.shared.scrollx = 0;
        self.shared.scrolly = 0;
        self.shared.starcontrol = 0;
        self.shared.starclr = true;
        self.shared.videolatch = 0x01;
        self.shared.flip_screen = false;
        self.shared.wsg.reset(true);
        self.shared.n06_0.reset();
        self.shared.n06_1.reset();
        self.shared.n50_1.reset();
        self.shared.n50_2.reset();
        self.shared.n51.reset();
        self.shared.n52.reset();
        self.shared.n54.reset();
        self.shared.main_irq_mask = false;
        self.shared.main_irq_pending = false;
        self.shared.sub_irq_mask = false;
        self.shared.sub_irq_pending = false;
        self.shared.sub2_nmi_mask = false;
        self.shared.sub_reset_n = false;
        self.shared.sub_reset_edge = false;
        self.starfield.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        600
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BOSC", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.sub2_cpu.state(io);
            self.shared.state(io);
            self.starfield.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            self.render_video();
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.share1)
    }
}

// ============================================================================
// Extended Galaga board (`gatsbee`) with character bank latch (`extralatch`)
// ============================================================================

struct GalagaExtShared {
    videoram: [u8; 0x0800],
    ram1: [u8; 0x0400],
    ram2: [u8; 0x0400],
    ram3: [u8; 0x0400],
    wsg: NamcoWsg,
    n06: Namco06xx,
    n51: Namco51xxHle,
    n54: Namco54xxHle,
    main_irq_mask: bool,
    main_irq_pending: bool,
    sub_irq_mask: bool,
    sub_irq_pending: bool,
    sub2_nmi_mask: bool,
    sub_reset_n: bool,
    sub_reset_edge: bool,
    videolatch: u8,
    gfxbank: u8,
    flip_screen: bool,
    in0: u8,
    in1: u8,
    dswa: u8,
    dswb: u8,
}

impl Stateful for GalagaExtShared {
    fn state(&mut self, io: &mut StateIo) {
        self.videoram.state(io);
        self.ram1.state(io);
        self.ram2.state(io);
        self.ram3.state(io);
        self.wsg.state(io);
        self.n06.state(io);
        self.n51.state(io);
        self.n54.state(io);
        self.main_irq_mask.state(io);
        self.main_irq_pending.state(io);
        self.sub_irq_mask.state(io);
        self.sub_irq_pending.state(io);
        self.sub2_nmi_mask.state(io);
        self.sub_reset_n.state(io);
        self.sub_reset_edge.state(io);
        self.videolatch.state(io);
        self.gfxbank.state(io);
        self.flip_screen.state(io);
    }
}

struct GalagaExtCpuBus<'a> {
    cpu_idx: usize,
    rom: &'a [u8],
    shared: &'a mut GalagaExtShared,
}

impl Bus for GalagaExtCpuBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x6800..=0x6807 => {
                let off = address & 7;
                let bit0 = (self.shared.dswb >> off) & 1;
                let bit1 = (self.shared.dswa >> off) & 1;
                bit0 | (bit1 << 1)
            }
            0x7000..=0x70FF => {
                if self.shared.n06.is_read() && (self.shared.n06.cs_mask() & 0x01) != 0 {
                    self.shared.n51.read_next()
                } else {
                    0xFF
                }
            }
            0x7100 => self.shared.n06.control,
            0x8000..=0x87FF => self.shared.videoram[usize::from(address - 0x8000)],
            0x8800..=0x8BFF => self.shared.ram1[usize::from(address - 0x8800)],
            0x9000..=0x93FF => self.shared.ram2[usize::from(address - 0x9000)],
            0x9800..=0x9BFF => self.shared.ram3[usize::from(address - 0x9800)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x0000..=0x3FFF if self.cpu_idx == 0 => {
                if (address & 7) == 0 {
                    self.shared.gfxbank = value & 1;
                }
            }
            0x6800..=0x681F => {
                self.shared.wsg.write_reg(usize::from(address - 0x6800), value);
            }
            0x6820..=0x6827 => {
                let bit = (value & 1) != 0;
                match address & 7 {
                    0 => {
                        self.shared.main_irq_mask = bit;
                        if !bit {
                            self.shared.main_irq_pending = false;
                        }
                    }
                    1 => {
                        self.shared.sub_irq_mask = bit;
                        if !bit {
                            self.shared.sub_irq_pending = false;
                        }
                    }
                    2 => self.shared.sub2_nmi_mask = !bit,
                    3 => {
                        let prev = self.shared.sub_reset_n;
                        self.shared.sub_reset_n = bit;
                        if !bit {
                            self.shared.n51.reset();
                            self.shared.n54.reset();
                        } else if !prev {
                            self.shared.n51.release_reset();
                            self.shared.sub_reset_edge = true;
                        }
                    }
                    _ => {}
                }
            }
            0x6830 => {}
            0x7000..=0x70FF => {
                if !self.shared.n06.is_read() {
                    let cs = self.shared.n06.cs_mask();
                    if (cs & 0x01) != 0 {
                        self.shared.n51.write(value & 0x07);
                    }
                    if (cs & 0x08) != 0 {
                        self.shared.n54.write(value);
                    }
                }
            }
            0x7100 => {
                let (is_read, cs) = self.shared.n06.write_ctrl(value);
                if is_read && (cs & 0x01) != 0 {
                    self.shared.n51.begin_read(self.shared.in0, self.shared.in1);
                }
            }
            0x8000..=0x87FF => self.shared.videoram[usize::from(address - 0x8000)] = value,
            0x8800..=0x8BFF => self.shared.ram1[usize::from(address - 0x8800)] = value,
            0x9000..=0x93FF => self.shared.ram2[usize::from(address - 0x9000)] = value,
            0x9800..=0x9BFF => self.shared.ram3[usize::from(address - 0x9800)] = value,
            0xA000..=0xA007 => {
                let bit_idx = (address & 7) as u8;
                if (value & 1) != 0 {
                    self.shared.videolatch |= 1 << bit_idx;
                } else {
                    self.shared.videolatch &= !(1 << bit_idx);
                }
                if bit_idx == 7 {
                    self.shared.flip_screen = (value & 1) != 0;
                }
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
        match self.cpu_idx {
            0 => self.shared.main_irq_pending,
            1 => self.shared.sub_irq_pending,
            _ => false,
        }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        match self.cpu_idx {
            0 => self.shared.main_irq_pending = false,
            1 => self.shared.sub_irq_pending = false,
            _ => {}
        }
        0xFF
    }
}

/// Extended Galaga board driver (`gatsbee`) with character bank latch and 4-way controls.
pub struct GalagaExtDriver {
    desc: &'static RomSetDesc,
    rom_main: Vec<u8>,
    rom_sub: Vec<u8>,
    rom_sub2: Vec<u8>,
    tiles: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    palette_32: [[u8; 4]; 32],
    char_lut: [u8; 256],
    sprite_lut: [u8; 256],
    main_cpu: Cpu,
    sub_cpu: Cpu,
    sub2_cpu: Cpu,
    shared: GalagaExtShared,
    starfield: Starfield05xx,
    fb: Framebuffer,
    mixer: AudioMixer,
    wsg_buf: Vec<i16>,
    n54_buf: Vec<i16>,
    config: DriverConfig,
}

impl GalagaExtDriver {
    /// Creates a new extended Galaga (`gatsbee`) driver from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error string if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let rom_main = rom_set.require_region("maincpu")?.to_vec();
        let rom_sub = rom_set.require_region("sub")?.to_vec();
        let rom_sub2 = rom_set.require_region("sub2")?.to_vec();
        let gfx1 = rom_set.require_region("gfx1")?;
        let gfx2 = rom_set.require_region("gfx2")?;
        let proms = rom_set.require_region("proms")?;
        let namco = rom_set.require_region("namco")?;

        let tiles = decode_char_2bpp(gfx1);
        let sprites = decode_sprite_galaga(gfx2);
        let palette_32 = decode_namco_32_color_prom(proms);
        let mut char_lut = [0x1Fu8; 256];
        let mut sprite_lut = [0x0Fu8; 256];
        if proms.len() >= 32 + 256 {
            for (dst, &src) in char_lut.iter_mut().zip(&proms[32..32 + 256]) {
                *dst = (src & 0x0F) | 0x10;
            }
        }
        if proms.len() >= 32 + 512 {
            for (dst, &src) in sprite_lut.iter_mut().zip(&proms[288..288 + 256]) {
                *dst = src & 0x0F;
            }
        }

        let shared = GalagaExtShared {
            videoram: [0; 0x0800],
            ram1: [0; 0x0400],
            ram2: [0; 0x0400],
            ram3: [0; 0x0400],
            wsg: NamcoWsg::new_3voice(namco),
            n06: Namco06xx::new(64),
            n51: Namco51xxHle::new(),
            n54: Namco54xxHle::new(),
            main_irq_mask: false,
            main_irq_pending: false,
            sub_irq_mask: false,
            sub_irq_pending: false,
            sub2_nmi_mask: false,
            sub_reset_n: false,
            sub_reset_edge: false,
            videolatch: 0,
            gfxbank: 0,
            flip_screen: false,
            in0: 0xFF,
            in1: 0xFF,
            dswa: 0xF7,
            dswb: 0x97,
        };

        Ok(Self {
            desc: rom_set.desc,
            rom_main,
            rom_sub,
            rom_sub2,
            tiles,
            sprites,
            palette_32,
            char_lut,
            sprite_lut,
            main_cpu: crate::z80::power_on(),
            sub_cpu: crate::z80::power_on(),
            sub2_cpu: crate::z80::power_on(),
            shared,
            starfield: Starfield05xx::new(16, 0, 272),
            fb: Framebuffer::new(288, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            wsg_buf: Vec::with_capacity(NAMCO_WSG_SAMPLES_PER_FRAME),
            n54_buf: vec![0; NAMCO_AUDIO_SAMPLES_PER_FRAME],
            config: *config,
        })
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        // Gatsbee swaps P1 UP (bit 2) and DOWN (bit 0) on IN0.
        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::DOWN) {
            in0 &= !0x01;
        }
        if p1.has(ArcadePad::RIGHT) {
            in0 &= !0x02;
        }
        if p1.has(ArcadePad::UP) {
            in0 &= !0x04;
        }
        if p1.has(ArcadePad::LEFT) {
            in0 &= !0x08;
        }
        if p2.has(ArcadePad::UP) {
            in0 &= !0x10;
        }
        if p2.has(ArcadePad::RIGHT) {
            in0 &= !0x20;
        }
        if p2.has(ArcadePad::DOWN) {
            in0 &= !0x40;
        }
        if p2.has(ArcadePad::LEFT) {
            in0 &= !0x80;
        }

        let mut in1 = 0xFFu8;
        if p1.has(ArcadePad::BTN1) {
            in1 &= !0x01;
        }
        if p2.has(ArcadePad::BTN1) {
            in1 &= !0x02;
        }
        if p1.has(ArcadePad::START) {
            in1 &= !0x04;
        }
        if p2.has(ArcadePad::START) {
            in1 &= !0x08;
        }
        if p1.has(ArcadePad::COIN) {
            in1 &= !0x10;
        }
        if p2.has(ArcadePad::COIN) {
            in1 &= !0x20;
        }
        if p1.has(ArcadePad::SERVICE) {
            in1 &= !0x40;
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            in1 &= !0x80;
        }

        let dswa = if self.config.dip_a != 0 { self.config.dip_a } else { 0xF7 };
        let mut dswb = if self.config.dip_b != 0 { self.config.dip_b } else { 0x97 };
        if self.config.free_play {
            dswb &= !0x07;
        }
        self.shared.in0 = in0;
        self.shared.in1 = in1;
        self.shared.dswa = dswa;
        self.shared.dswb = dswb;
    }

    fn render_video(&mut self) {
        let rgba = self.fb.rgba_mut();
        for px in rgba.as_chunks_mut::<4>().0 {
            *px = [0, 0, 0, 0xFF];
        }
        let flip = self.shared.flip_screen;
        self.starfield.draw(rgba, 288, 224, 0, 288, flip);

        let spr1 = &self.shared.ram1[0x380..0x400];
        let spr2 = &self.shared.ram2[0x380..0x400];
        let spr3 = &self.shared.ram3[0x380..0x400];
        const GFX_OFFS: [[usize; 2]; 2] = [[0, 1], [2, 3]];

        for offs in (0..0x80usize).step_by(2) {
            let sprite_base = usize::from(spr1[offs] & 0x7F);
            let color = usize::from(spr1[offs + 1] & 0x3F);
            let sx = i32::from(spr2[offs + 1]) - 40 + 0x100 * i32::from(spr3[offs + 1] & 3);
            let mut sy = 256 - i32::from(spr2[offs]) + 1;
            let mut fx = (spr3[offs] & 0x01) != 0;
            let mut fy = (spr3[offs] & 0x02) != 0;
            let sizex = usize::from((spr3[offs] & 0x04) >> 2);
            let sizey = usize::from((spr3[offs] & 0x08) >> 3);
            sy -= 16 * (sizey as i32);
            sy = (sy & 0xFF) - 32;
            if flip {
                fx = !fx;
                fy = !fy;
            }
            let lut_base = color * 4;
            for ty_tile in 0..=sizey {
                for tx_tile in 0..=sizex {
                    let sub_y = ty_tile ^ (sizey * usize::from(fy));
                    let sub_x = tx_tile ^ (sizex * usize::from(fx));
                    let code = (sprite_base + GFX_OFFS[sub_y][sub_x]) % self.sprites.len();
                    let spr = &self.sprites[code];
                    let base_x = sx + 16 * (tx_tile as i32);
                    let base_y = sy + 16 * (ty_tile as i32);
                    for py in 0..16usize {
                        let dy = base_y + py as i32;
                        if !(0..224).contains(&dy) {
                            continue;
                        }
                        let src_y = if fy { 15 - py } else { py };
                        let row_ptr = (dy as usize) * 288 * 4;
                        for px_i in 0..16usize {
                            let dx = base_x + px_i as i32;
                            if !(0..288).contains(&dx) {
                                continue;
                            }
                            let src_x = if fx { 15 - px_i } else { px_i };
                            let pen = usize::from(spr[src_y * 16 + src_x]);
                            let pal_idx = usize::from(self.sprite_lut[lut_base + pen]);
                            if pal_idx == 0x0F {
                                continue;
                            }
                            let off = row_ptr + (dx as usize) * 4;
                            rgba[off..off + 4].copy_from_slice(&self.palette_32[pal_idx]);
                        }
                    }
                }
            }
        }

        let bank_off = usize::from(self.shared.gfxbank) << 8;
        for row in 0..28usize {
            for col in 0..36usize {
                let offs = pacman_scan_rows(col, row);
                let code = (usize::from(self.shared.videoram[offs] & 0x7F)
                    | if flip { 0x80 } else { 0 }
                    | bank_off)
                    % self.tiles.len();
                let color = usize::from(self.shared.videoram[offs + 0x400] & 0x3F);
                let tile = &self.tiles[code];
                let lut_base = color * 4;
                let dst_col = if flip { 35 - col } else { col };
                let dst_row = if flip { 27 - row } else { row };
                for ty in 0..8usize {
                    let sy = dst_row * 8 + if flip { 7 - ty } else { ty };
                    let row_ptr = sy * 288 * 4;
                    for tx in 0..8usize {
                        let sx = dst_col * 8 + tx;
                        let pen = usize::from(tile[ty * 8 + tx]);
                        let pal_idx = usize::from(self.char_lut[lut_base + pen]);
                        if pal_idx == 0x1F {
                            continue;
                        }
                        let off = row_ptr + sx * 4;
                        rgba[off..off + 4].copy_from_slice(&self.palette_32[pal_idx]);
                    }
                }
            }
        }
    }
}

/// Registry constructor for [`GalagaExtDriver`].
///
/// # Errors
/// Returns an error string if required ROM regions are missing.
pub fn create_galaga_ext_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(GalagaExtDriver::new(rom_set, config)?))
}

impl ArcadeDriver for GalagaExtDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Namco Galaga Extended (3x Z80 @ 3.072 MHz, banked GFX1, WSG + 06xx/51xx/54xx, 288x224 Rotate90)"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let slice_cycles = (NAMCO_CYCLES_PER_LINE * speed) / 100;
        self.wsg_buf.clear();

        for line in 0..NAMCO_TOTAL_LINES {
            let main_target = self.main_cpu.cycles() + slice_cycles;
            {
                let mut bus =
                    GalagaExtCpuBus { cpu_idx: 0, rom: &self.rom_main, shared: &mut self.shared };
                self.main_cpu.run(&mut bus, main_target);
            }
            if self.shared.sub_reset_edge {
                self.shared.sub_reset_edge = false;
                self.sub_cpu.reset();
                self.sub2_cpu.reset();
            }
            self.shared.n51.tick(slice_cycles as u32);
            if self.shared.n06.tick(slice_cycles as u32) {
                self.main_cpu.nmi();
            }
            if self.shared.sub_reset_n {
                let sub_target = self.sub_cpu.cycles() + slice_cycles;
                {
                    let mut bus = GalagaExtCpuBus {
                        cpu_idx: 1,
                        rom: &self.rom_sub,
                        shared: &mut self.shared,
                    };
                    self.sub_cpu.run(&mut bus, sub_target);
                }
                let sub2_target = self.sub2_cpu.cycles() + slice_cycles;
                {
                    let mut bus = GalagaExtCpuBus {
                        cpu_idx: 2,
                        rom: &self.rom_sub2,
                        shared: &mut self.shared,
                    };
                    self.sub2_cpu.run(&mut bus, sub2_target);
                }
            }
            if (line == 64 || line == 192) && self.shared.sub_reset_n && self.shared.sub2_nmi_mask {
                self.sub2_cpu.nmi();
            }
            if line == NAMCO_VBLANK_LINE {
                self.starfield.set_scroll_speed(self.shared.videolatch & 7, 0);
                self.starfield.set_active_sets(
                    (self.shared.videolatch >> 3) & 1,
                    ((self.shared.videolatch >> 4) & 1) | 2,
                );
                self.starfield.set_enabled((self.shared.videolatch & 0x20) != 0);
                if self.shared.main_irq_mask {
                    self.shared.main_irq_pending = true;
                }
                if self.shared.sub_reset_n && self.shared.sub_irq_mask {
                    self.shared.sub_irq_pending = true;
                }
            }
            for _ in 0..NAMCO_WSG_TICKS_PER_LINE {
                let raw = self.shared.wsg.tick_mono();
                if render_audio {
                    self.wsg_buf.push((raw * 64).clamp(-32_768, 32_767) as i16);
                }
            }
        }

        if render_video {
            self.render_video();
        }
        self.n54_buf.fill(0);
        self.shared.n54.mix_mono(&mut self.n54_buf);
        if render_audio {
            self.mixer.begin_frame(NAMCO_AUDIO_SAMPLES_PER_FRAME);
            self.mixer.mix_resampled_mono(&self.wsg_buf, route(0.90 * 10.0 / 16.0, NAMCO_WSG));
            self.mixer.mix_mono(&self.n54_buf, 256);
            let _ = self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.sub_cpu = crate::z80::power_on();
        self.sub2_cpu = crate::z80::power_on();
        self.shared.videoram.fill(0);
        self.shared.ram1.fill(0);
        self.shared.ram2.fill(0);
        self.shared.ram3.fill(0);
        self.shared.wsg.reset(true);
        self.shared.n06.reset();
        self.shared.n51.reset();
        self.shared.n54.reset();
        self.shared.main_irq_mask = false;
        self.shared.main_irq_pending = false;
        self.shared.sub_irq_mask = false;
        self.shared.sub_irq_pending = false;
        self.shared.sub2_nmi_mask = false;
        self.shared.sub_reset_n = false;
        self.shared.sub_reset_edge = false;
        self.shared.videolatch = 0;
        self.shared.gfxbank = 0;
        self.shared.flip_screen = false;
        self.starfield.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        900
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GEXT", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.sub2_cpu.state(io);
            self.shared.state(io);
            self.starfield.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            self.render_video();
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.ram1)
    }
}
