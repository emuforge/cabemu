//! Namco Dig Dug (`digdug`, `digdug1`, `digdugat`, `digdugat1`, `digsid`, `dzigzag`)
//! arcade board driver.
//!
//! Hardware architecture (audited BSD-3-Clause MAME `mame0289` `src/mame/namco/galaga.cpp`,
//! `src/mame/namco/digdug.cpp`, `src/mame/namco/digdug.h`):
//! - CPUs: Three Zilog Z80 processors (Main, Sub/Motion, and Sound) all clocked at
//!   `3.072 MHz` (`18.432 MHz / 6`), sharing common RAM (`0x8000..=0x9BFF`),
//!   `~60.606061 Hz` frame rate (`264` scanlines x `192` T-states = `50,688` T-states/frame).
//! - Custom ICs: Namco 06xx bus controller (`0x7000..=0x7100`), Namco 51xx input/credit
//!   MCU HLE (`CS0`), and Namco 53xx DIP-switch reader HLE (`CS1`).
//! - Non-volatile storage: General Instrument ER2055 64x8 EAROM (`0xB800..=0xB840`).
//! - Video: `288 x 224` native (`36 x 28` tiles, `Orientation::Rotate90`), ROM-based
//!   background playfield (`gfx4` map + `gfx3` 2bpp tiles), 1bpp foreground text (`gfx1`),
//!   and 64 hardware 16x16 / 32x32 2bpp sprites (`gfx2`).
//! - Audio: 3-voice `forge-namco-wsg` clocked at native `96,000 Hz` (`1584` samples/frame)
//!   and resampled to `44,100 Hz` stereo via `AudioMixer::mix_resampled_mono`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{NAMCO_WSG, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_namco_wsg::NamcoWsg;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::namco_common::{
    NAMCO_AUDIO_SAMPLES_PER_FRAME, NAMCO_CYCLES_PER_LINE, NAMCO_TOTAL_LINES, NAMCO_VBLANK_LINE,
    NAMCO_WSG_SAMPLES_PER_FRAME, NAMCO_WSG_TICKS_PER_LINE, Namco06xx, Namco51xxHle, Namco53xxHle,
    decode_char_2bpp, decode_sprite_galaga,
};
use crate::classic::centiped::Er2055;
use crate::golden::namco_wsg::decode_namco_32_color_prom;
use crate::golden::pacman::pacman_scan_rows;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Namco Dig Dug hardware.
pub const DRIVER_ID: &str = "digdug";

/// Decodes Dig Dug's 1bpp 8x8 foreground characters (`charlayout_digdug`: `STEP8(7, -1)`).
fn decode_digdug_fg_chars(gfx1: &[u8]) -> Vec<[u8; 64]> {
    let count = (gfx1.len() / 8).max(256);
    let mut tiles = vec![[0u8; 64]; count];
    for (t, tile) in tiles.iter_mut().enumerate() {
        let base = t * 8;
        if base + 8 > gfx1.len() {
            break;
        }
        for y in 0..8usize {
            let byte = gfx1[base + y];
            for x in 0..8usize {
                tile[y * 8 + x] = (byte >> x) & 1;
            }
        }
    }
    tiles
}

/// Shared memory and custom-chip state accessed by all three Dig Dug Z80 CPUs.
struct DigDugShared {
    videoram: [u8; 0x0400],
    share1: [u8; 0x0400],
    objram: [u8; 0x0400],
    posram: [u8; 0x0400],
    flpram: [u8; 0x0400],
    wsg: NamcoWsg,
    n06: Namco06xx,
    n51: Namco51xxHle,
    n53: Namco53xxHle,
    earom: Er2055,
    main_irq_mask: bool,
    main_irq_pending: bool,
    sub_irq_mask: bool,
    sub_irq_pending: bool,
    sub2_nmi_mask: bool,
    sub_reset_n: bool,
    sub_reset_edge: bool,
    videolatch: u8,
    bg_select: u8,
    bg_color_bank: u8,
    tx_color_mode: bool,
    bg_disable: bool,
    flip_screen: bool,
    in0: u8,
    in1: u8,
    dswa: u8,
    dswb: u8,
}

impl Stateful for DigDugShared {
    fn state(&mut self, io: &mut StateIo) {
        self.videoram.state(io);
        self.share1.state(io);
        self.objram.state(io);
        self.posram.state(io);
        self.flpram.state(io);
        self.wsg.state(io);
        self.n06.state(io);
        self.n51.state(io);
        self.n53.state(io);
        self.earom.state(io);
        self.main_irq_mask.state(io);
        self.main_irq_pending.state(io);
        self.sub_irq_mask.state(io);
        self.sub_irq_pending.state(io);
        self.sub2_nmi_mask.state(io);
        self.sub_reset_n.state(io);
        self.sub_reset_edge.state(io);
        self.videolatch.state(io);
        self.bg_select.state(io);
        self.bg_color_bank.state(io);
        self.tx_color_mode.state(io);
        self.bg_disable.state(io);
        self.flip_screen.state(io);
    }
}

struct DigDugCpuBus<'a> {
    cpu_idx: usize,
    rom: &'a [u8],
    shared: &'a mut DigDugShared,
}

impl Bus for DigDugCpuBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x7000..=0x70FF => {
                if !self.shared.n06.is_read() {
                    return 0x00;
                }
                let cs = self.shared.n06.cs_mask();
                let mut res = 0xFF;
                if (cs & 0x01) != 0 {
                    res &= self.shared.n51.read_next();
                }
                if (cs & 0x02) != 0 {
                    res &= self.shared.n53.read_next();
                }
                res
            }
            0x7100 => self.shared.n06.control,
            0x8000..=0x83FF => self.shared.videoram[usize::from(address - 0x8000)],
            0x8400..=0x87FF => self.shared.share1[usize::from(address - 0x8400)],
            0x8800..=0x8BFF => self.shared.objram[usize::from(address - 0x8800)],
            0x9000..=0x93FF => self.shared.posram[usize::from(address - 0x9000)],
            0x9800..=0x9BFF => self.shared.flpram[usize::from(address - 0x9800)],
            0xA000..=0xA007 => 0xFF,
            0xB800..=0xB83F => self.shared.earom.read_data(),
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
                            self.shared.n51.reset();
                            self.shared.n53.reset();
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
                if !self.shared.n06.is_read() && (self.shared.n06.cs_mask() & 0x01) != 0 {
                    // Namco 51xx K0..K2 only wires the low 3 bits of the 06xx data bus.
                    self.shared.n51.write(value & 0x07);
                }
            }
            0x7100 => {
                let (is_read, cs) = self.shared.n06.write_ctrl(value);
                if is_read {
                    if (cs & 0x01) != 0 {
                        self.shared.n51.begin_read(self.shared.in0, self.shared.in1);
                    }
                    if (cs & 0x02) != 0 {
                        self.shared.n53.begin_read(self.shared.dswa, self.shared.dswb);
                    }
                }
            }
            0x8000..=0x83FF => self.shared.videoram[usize::from(address - 0x8000)] = value,
            0x8400..=0x87FF => self.shared.share1[usize::from(address - 0x8400)] = value,
            0x8800..=0x8BFF => self.shared.objram[usize::from(address - 0x8800)] = value,
            0x9000..=0x93FF => self.shared.posram[usize::from(address - 0x9000)] = value,
            0x9800..=0x9BFF => self.shared.flpram[usize::from(address - 0x9800)] = value,
            0xA000..=0xA007 => {
                let bit_idx = (address & 7) as u8;
                if (value & 1) != 0 {
                    self.shared.videolatch |= 1 << bit_idx;
                } else {
                    self.shared.videolatch &= !(1 << bit_idx);
                }
                self.shared.bg_select = self.shared.videolatch & 0x03;
                self.shared.tx_color_mode = (self.shared.videolatch & 0x04) != 0;
                self.shared.bg_disable = (self.shared.videolatch & 0x08) != 0;
                self.shared.bg_color_bank = self.shared.videolatch & 0x30;
                self.shared.flip_screen = (self.shared.videolatch & 0x80) != 0;
            }
            0xB800..=0xB83F => self.shared.earom.write_addr_data((address & 0x3F) as u8, value),
            0xB840 => self.shared.earom.write_control(value),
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

/// Namco Dig Dug 3-Z80 arcade board driver.
pub struct DigDugDriver {
    desc: &'static RomSetDesc,
    rom_main: Vec<u8>,
    rom_sub: Vec<u8>,
    rom_sub2: Vec<u8>,
    fg_tiles: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    bg_tiles: Vec<[u8; 64]>,
    bg_map: Vec<u8>,
    palette_32: [[u8; 4]; 32],
    sprite_lut: [u8; 256],
    bg_lut: [u8; 256],
    main_cpu: Cpu,
    sub_cpu: Cpu,
    sub2_cpu: Cpu,
    shared: DigDugShared,
    fb: Framebuffer,
    mixer: AudioMixer,
    wsg_buf: Vec<i16>,
    config: DriverConfig,
}

impl DigDugDriver {
    /// Creates a new Dig Dug driver from a validated ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error string if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let rom_main = rom_set.require_region("maincpu")?.to_vec();
        let rom_sub = rom_set.require_region("sub")?.to_vec();
        let rom_sub2 = rom_set.require_region("sub2")?.to_vec();
        let gfx1 = rom_set.require_region("gfx1")?;
        let gfx2 = rom_set.require_region("gfx2")?;
        let gfx3 = rom_set.require_region("gfx3")?;
        let gfx4 = rom_set.require_region("gfx4")?;
        let proms = rom_set.require_region("proms")?;
        let namco = rom_set.require_region("namco")?;

        let fg_tiles = decode_digdug_fg_chars(gfx1);
        let sprites = decode_sprite_galaga(gfx2);
        let bg_tiles = decode_char_2bpp(gfx3);
        let mut bg_map = vec![0u8; 0x1000];
        let map_len = gfx4.len().min(0x1000);
        bg_map[..map_len].copy_from_slice(&gfx4[..map_len]);

        let palette_32 = decode_namco_32_color_prom(proms);
        let mut sprite_lut = [0x1Fu8; 256];
        let mut bg_lut = [0x00u8; 256];
        if proms.len() >= 32 + 256 {
            for (dst, &src) in sprite_lut.iter_mut().zip(&proms[32..32 + 256]) {
                *dst = (src & 0x0F) | 0x10;
            }
        }
        if proms.len() >= 32 + 512 {
            for (dst, &src) in bg_lut.iter_mut().zip(&proms[288..288 + 256]) {
                *dst = src & 0x0F;
            }
        }

        let mut earom = Er2055::new();
        earom.write_control(0);

        let shared = DigDugShared {
            videoram: [0; 0x0400],
            share1: [0; 0x0400],
            objram: [0; 0x0400],
            posram: [0; 0x0400],
            flpram: [0; 0x0400],
            wsg: NamcoWsg::new_3voice(namco),
            n06: Namco06xx::new(64),
            n51: Namco51xxHle::new(),
            n53: Namco53xxHle::new(),
            earom,
            main_irq_mask: false,
            main_irq_pending: false,
            sub_irq_mask: false,
            sub_irq_pending: false,
            sub2_nmi_mask: false,
            sub_reset_n: false,
            sub_reset_edge: false,
            videolatch: 0,
            bg_select: 0,
            bg_color_bank: 0,
            tx_color_mode: false,
            bg_disable: false,
            flip_screen: false,
            in0: 0xFF,
            in1: 0xFF,
            dswa: 0x99,
            dswb: 0x24,
        };

        Ok(Self {
            desc: rom_set.desc,
            rom_main,
            rom_sub,
            rom_sub2,
            fg_tiles,
            sprites,
            bg_tiles,
            bg_map,
            palette_32,
            sprite_lut,
            bg_lut,
            main_cpu: crate::z80::power_on(),
            sub_cpu: crate::z80::power_on(),
            sub2_cpu: crate::z80::power_on(),
            shared,
            fb: Framebuffer::new(288, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            wsg_buf: Vec::with_capacity(NAMCO_WSG_SAMPLES_PER_FRAME),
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

        // Factory defaults:
        // DSWA: Coin B 1C/1C (0x01), Bonus 20K/60K (0x18), 3 lives (0x80) => 0x99.
        // DSWB: Coin A 1C/1C (0x00), Freeze OFF (0x20), Demo Sounds ON (0x00),
        //       Continue Yes (0x00), Upright (0x04), Difficulty Easy (0x00) => 0x24.
        let dswa = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            0x99
        };
        let dswb = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            let diff = match self.config.difficulty {
                Difficulty::Default | Difficulty::Easiest | Difficulty::Easy => 0x00,
                Difficulty::Normal => 0x02,
                Difficulty::Hard => 0x01,
                Difficulty::Hardest => 0x03,
            };
            0x24 | diff
        };

        self.shared.in0 = in0;
        self.shared.in1 = in1;
        self.shared.dswa = dswa;
        self.shared.dswb = dswb;
    }

    fn render_video(&mut self) {
        let rgba = self.fb.rgba_mut();
        let flip = self.shared.flip_screen;
        let bg_bank_off = usize::from(self.shared.bg_select) << 10;

        // 1. Background playfield tilemap (36 x 28 tiles, gfx4 -> gfx3 2bpp)
        for row in 0..28usize {
            for col in 0..36usize {
                let offs = pacman_scan_rows(col, row);
                let code = usize::from(self.bg_map[(offs | bg_bank_off) & 0x0FFF]);
                let color = if self.shared.bg_disable { 0x0F } else { code >> 4 }
                    | usize::from(self.shared.bg_color_bank);
                let tile = &self.bg_tiles[code % self.bg_tiles.len()];
                let lut_base = (color & 0x3F) * 4;

                let dst_col = if flip { 35 - col } else { col };
                let dst_row = if flip { 27 - row } else { row };

                for ty in 0..8usize {
                    let sy = dst_row * 8 + if flip { 7 - ty } else { ty };
                    let row_ptr = sy * 288 * 4;
                    for tx in 0..8usize {
                        let sx = dst_col * 8 + if flip { 7 - tx } else { tx };
                        let pen = usize::from(tile[ty * 8 + tx]);
                        let pal_idx = usize::from(self.bg_lut[lut_base + pen]);
                        let off = row_ptr + sx * 4;
                        rgba[off..off + 4].copy_from_slice(&self.palette_32[pal_idx]);
                    }
                }
            }
        }

        // 2. Foreground 1bpp alpha/text tilemap (36 x 28 tiles, pen 0 transparent)
        for row in 0..28usize {
            for col in 0..36usize {
                let offs = pacman_scan_rows(col, row);
                let raw = self.shared.videoram[offs];
                let color = if self.shared.tx_color_mode {
                    usize::from(raw & 0x0F)
                } else {
                    usize::from(((raw >> 4) & 0x0E) | ((raw >> 3) & 0x02))
                };
                let code = usize::from(raw & 0x7F) | if flip { 0x80 } else { 0 };
                let tile = &self.fg_tiles[code % self.fg_tiles.len()];
                let fg_color = self.palette_32[color & 0x0F];

                let dst_col = if flip { 35 - col } else { col };
                let dst_row = if flip { 27 - row } else { row };

                for ty in 0..8usize {
                    let sy = dst_row * 8 + if flip { 7 - ty } else { ty };
                    let row_ptr = sy * 288 * 4;
                    for tx in 0..8usize {
                        if tile[ty * 8 + tx] == 0 {
                            continue;
                        }
                        let sx = dst_col * 8 + tx;
                        let off = row_ptr + sx * 4;
                        rgba[off..off + 4].copy_from_slice(&fg_color);
                    }
                }
            }
        }

        // 3. Hardware sprites (64 entries at objram/posram/flpram[0x380..0x400])
        // Clipped to visible playfield columns [16, 272).
        let spr1 = &self.shared.objram[0x380..0x400];
        let spr2 = &self.shared.posram[0x380..0x400];
        let spr3 = &self.shared.flpram[0x380..0x400];
        const GFX_OFFS: [[usize; 2]; 2] = [[0, 1], [2, 3]];

        for offs in (0..0x80usize).step_by(2) {
            let raw_sprite = usize::from(spr1[offs]);
            let color = usize::from(spr1[offs + 1] & 0x3F);
            let sx_base = i32::from(spr2[offs + 1]) - 40 + 1;
            let mut sy = 256 - i32::from(spr2[offs]) + 1;
            let mut fx = (spr3[offs] & 0x01) != 0;
            let mut fy = (spr3[offs] & 0x02) != 0;
            let size = (raw_sprite & 0x80) >> 7;

            let sprite_base = if size != 0 {
                (raw_sprite & 0xC0) | ((raw_sprite & !0xC0) << 2)
            } else {
                raw_sprite
            };

            sy -= 16 * (size as i32);
            sy = (sy & 0xFF) - 32;

            if flip {
                fx = !fx;
                fy = !fy;
            }

            let lut_base = color * 4;
            for ty_tile in 0..=size {
                for tx_tile in 0..=size {
                    let sub_y = ty_tile ^ (size * usize::from(fy));
                    let sub_x = tx_tile ^ (size * usize::from(fx));
                    let code = (sprite_base + GFX_OFFS[sub_y][sub_x]) % self.sprites.len();
                    let spr = &self.sprites[code];
                    let x0 = (sx_base + 16 * (tx_tile as i32)) & 0xFF;
                    let base_y = sy + 16 * (ty_tile as i32);

                    for wrap in [0i32, 256i32] {
                        let base_x = x0 + wrap;
                        if base_x + 16 <= 16 || base_x >= 272 {
                            continue;
                        }
                        for py in 0..16usize {
                            let dy = base_y + py as i32;
                            if !(0..224).contains(&dy) {
                                continue;
                            }
                            let src_y = if fy { 15 - py } else { py };
                            let row_ptr = (dy as usize) * 288 * 4;
                            for px_i in 0..16usize {
                                let dx = base_x + px_i as i32;
                                if !(16..272).contains(&dx) {
                                    continue;
                                }
                                let src_x = if fx { 15 - px_i } else { px_i };
                                let pen = usize::from(spr[src_y * 16 + src_x]);
                                let pal_idx = usize::from(self.sprite_lut[lut_base + pen]);
                                if pal_idx == 0x1F {
                                    continue;
                                }
                                let off = row_ptr + (dx as usize) * 4;
                                rgba[off..off + 4].copy_from_slice(&self.palette_32[pal_idx]);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Registry constructor for [`DigDugDriver`].
///
/// # Errors
/// Returns an error string if required Dig Dug ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(DigDugDriver::new(rom_set, config)?))
}

impl ArcadeDriver for DigDugDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Namco Dig Dug (3x Z80 @ 3.072 MHz, Namco WSG + 06xx/51xx/53xx HLE + ER2055, 288x224 Rotate90)"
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
                    DigDugCpuBus { cpu_idx: 0, rom: &self.rom_main, shared: &mut self.shared };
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
                    let mut bus =
                        DigDugCpuBus { cpu_idx: 1, rom: &self.rom_sub, shared: &mut self.shared };
                    self.sub_cpu.run(&mut bus, sub_target);
                }

                let sub2_target = self.sub2_cpu.cycles() + slice_cycles;
                {
                    let mut bus =
                        DigDugCpuBus { cpu_idx: 2, rom: &self.rom_sub2, shared: &mut self.shared };
                    self.sub2_cpu.run(&mut bus, sub2_target);
                }
            }

            if (line == 64 || line == 192) && self.shared.sub_reset_n && self.shared.sub2_nmi_mask {
                self.sub2_cpu.nmi();
            }

            if line == NAMCO_VBLANK_LINE {
                if self.shared.main_irq_mask {
                    self.shared.main_irq_pending = true;
                }
                if self.shared.sub_reset_n && self.shared.sub_irq_mask {
                    self.shared.sub_irq_pending = true;
                }
            }

            // Clock 3-voice WSG at exact native 96,000 Hz (6 ticks per scanline).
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

        if render_audio {
            self.mixer.begin_frame(NAMCO_AUDIO_SAMPLES_PER_FRAME);
            self.mixer.mix_resampled_mono(&self.wsg_buf, route(0.90 * 10.0 / 16.0, NAMCO_WSG));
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
        self.shared.share1.fill(0);
        self.shared.objram.fill(0);
        self.shared.posram.fill(0);
        self.shared.flpram.fill(0);
        self.shared.wsg.reset(true);
        self.shared.n06.reset();
        self.shared.n51.reset();
        self.shared.n53.reset();
        self.shared.earom.reset_control();
        self.shared.earom.write_control(0);
        self.shared.main_irq_mask = false;
        self.shared.main_irq_pending = false;
        self.shared.sub_irq_mask = false;
        self.shared.sub_irq_pending = false;
        self.shared.sub2_nmi_mask = false;
        self.shared.sub_reset_n = false;
        self.shared.sub_reset_edge = false;
        self.shared.videolatch = 0;
        self.shared.bg_select = 0;
        self.shared.bg_color_bank = 0;
        self.shared.tx_color_mode = false;
        self.shared.bg_disable = false;
        self.shared.flip_screen = false;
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
        700
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.shared.earom.as_slice())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.shared.earom.load_slice(data);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DIGD", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.sub2_cpu.state(io);
            self.shared.state(io);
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
