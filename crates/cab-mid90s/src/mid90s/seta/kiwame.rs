//! Pro Mahjong Kiwame arcade board driver (`kiwame.cpp`, 1 set).
//!
//! Hardware: Toshiba TMP68301 (16 MHz) + Seta X1-001A/X1-002A sprites + Seta X1-010 stereo
//! wavetable/PCM sound + 64 KiB battery-backed NVRAM + 2-player mahjong key matrix.
#![forbid(unsafe_code)]

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{X1_010, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as Bus68k, Cpu as Cpu68k};
use forge_state::{StateIo, Stateful};

use super::chips::{
    ClipRect, CoinImpulse, TileSet, Tmp68301, X1001, X1001Config, X1010Wrap,
    decode_seta_16x16_4bpp_split, xrgb555_to_rgba,
};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Driver identifier for *Pro Mahjong Kiwame*.
pub const DRIVER_ID: &str = "seta_kiwame";

/// Driver factory registered in the Seta family registry.
pub const DRIVER_FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Athena / Seta Pro Mahjong Kiwame",
    create: create_driver,
};

/// ROM set descriptor for `kiwame` (*Pro Mahjong Kiwame*).
pub static ROM_KIWAME: RomSetDesc = RomSetDesc {
    shortname: "kiwame",
    parent: None,
    bios: None,
    description: "Pro Mahjong Kiwame",
    manufacturer: "Athena",
    year: "1994",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 448,
        height: 240,
        refresh_hz: 60.0000,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x080000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "fp001001.bin",
                    size: 0x040000,
                    crc32: 0x31B1_7E39,
                    offset: 0x000000,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "fp001002.bin",
                    size: 0x040000,
                    crc32: 0x5A6E_2EFB,
                    offset: 0x000001,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx1",
            total_size: 0x080000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "fp001003.bin",
                size: 0x080000,
                crc32: 0x0F90_4421,
                offset: 0x000000,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "x1snd",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "fp001006.bin",
                    size: 0x080000,
                    crc32: 0x96CF_395D,
                    offset: 0x000000,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "fp001005.bin",
                    size: 0x080000,
                    crc32: 0x65B5_FE9A,
                    offset: 0x080000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "nvram",
            total_size: 0x10000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "nvram.bin",
                size: 0x10000,
                crc32: 0x1F71_9400,
                offset: 0x000000,
                flags: RomFlags::OPTIONAL.with(RomFlags::SWAP_16),
            }],
        },
    ],
};

/// Static list of Kiwame ROM sets (1 parent).
pub static ROM_SETS: &[&RomSetDesc] = &[&ROM_KIWAME];

struct KiwameHw {
    main_rom: Vec<u8>,
    nvram: Vec<u8>,
    pal_ram: Vec<u16>,
    tmp: Tmp68301,
    spritegen: X1001,
    x1snd: X1010Wrap,
    row_select: u16,

    // Inputs
    keys: [u8; 10],
    coins_port: u16,
    dsw1: u16,
    dsw2: u16,

    // Audio
    x1_buf: Vec<i16>,
    audio_frac: u64,
}

impl KiwameHw {
    fn new(rom_set: &LoadedRomSet) -> Self {
        let main_rom =
            rom_set.region("maincpu").map(<[u8]>::to_vec).unwrap_or_else(|| vec![0; 0x80000]);
        let mut nvram = vec![0u8; 0x10000];
        if let Some(nv) = rom_set.region("nvram") {
            let n = nv.len().min(nvram.len());
            nvram[..n].copy_from_slice(&nv[..n]);
        }
        let x1_rom = rom_set.region("x1snd").unwrap_or(&[]);

        let cfg = X1001Config {
            fg_flipxoffs: -16,
            fg_noflipxoffs: 0,
            fg_flipyoffs: -0x12,
            fg_noflipyoffs: 0x0E,
            bg_flipxoffs: 0,
            bg_noflipxoffs: 0,
            bg_flipyoffs: 1,
            bg_noflipyoffs: -1,
            colorbase: 0,
            spritelimit: 0x1FF,
            transpen: 0,
        };

        Self {
            main_rom,
            nvram,
            pal_ram: vec![0; 0x200],
            tmp: Tmp68301::new(),
            spritegen: X1001::new(cfg),
            x1snd: X1010Wrap::new(16_000_000, x1_rom),
            row_select: 0,
            keys: [0x3F; 10],
            coins_port: 0xFFFF,
            dsw1: 0xFFFF,
            dsw2: 0xFFFF,
            x1_buf: Vec::with_capacity(1400),
            audio_frac: 0,
        }
    }

    fn reset_preserve_nvram(&mut self) {
        self.pal_ram.fill(0);
        self.tmp.reset();
        self.spritegen.reset();
        self.x1snd.reset();
        self.row_select = 0;
        self.audio_frac = 0;
    }

    fn input_r(&self, offset: usize) -> u16 {
        // bitswap<5>(row_select, 0, 4, 3, 1, 2)
        let r = self.row_select;
        let sel = ((r & 1) << 4)
            | (((r >> 4) & 1) << 3)
            | (((r >> 3) & 1) << 2)
            | (((r >> 1) & 1) << 1)
            | ((r >> 2) & 1);
        let base = if offset != 0 { 5 } else { 0 };
        let mut data = 0x3Fu8;
        for i in 0..5 {
            if (sel & (1 << i)) != 0 {
                data &= self.keys[base + i];
            }
        }
        0xFFC0 | u16::from(data)
    }

    fn read_word_bus(&mut self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        if a >= 0xFFFC00 {
            return self.tmp.read16(((a - 0xFFFC00) >> 1) as usize);
        }
        match a {
            0x000000..=0x07FFFE => read_be16(&self.main_rom, a as usize),
            0x200000..=0x20FFFE => read_be16(&self.nvram, (a - 0x200000) as usize),
            0x800000..=0x803FFE => self.spritegen.spritecode_r16(((a - 0x800000) >> 1) as usize),
            0xA00000..=0xA005FE => self.spritegen.spriteylow_r16(((a - 0xA00000) >> 1) as usize),
            0xA00600..=0xA00606 => self.spritegen.spritectrl_r16(((a - 0xA00600) >> 1) as usize),
            0xB00000..=0xB003FE => self.pal_ram[((a - 0xB00000) >> 1) as usize],
            0xC00000..=0xC03FFE => self.x1snd.word_r(((a - 0xC00000) >> 1) as usize),
            0xD00000..=0xD00002 => self.input_r(((a - 0xD00000) >> 1) as usize),
            0xD00004 => self.coins_port,
            0xD00008 => 0xFFFF,
            0xE00000 => self.dsw1,
            0xE00002 => self.dsw2,
            _ => 0xFFFF,
        }
    }

    fn write_word_bus(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0xFF_FFFE;
        if a >= 0xFFFC00 {
            if let Some(pdata) = self.tmp.write16(((a - 0xFFFC00) >> 1) as usize, data, mask) {
                self.row_select = pdata;
            }
            return;
        }
        match a {
            0x200000..=0x20FFFE => write_be16(&mut self.nvram, (a - 0x200000) as usize, data, mask),
            0x800000..=0x803FFE => {
                self.spritegen.spritecode_w16(((a - 0x800000) >> 1) as usize, data, mask);
            }
            0x900000 => {
                if (mask & 0xFF00) != 0 {
                    self.spritegen.spritebgflag_w8((data >> 8) as u8);
                }
            }
            0xA00000..=0xA005FE => {
                self.spritegen.spriteylow_w16(((a - 0xA00000) >> 1) as usize, data, mask);
            }
            0xA00600..=0xA00606 => {
                self.spritegen.spritectrl_w16(((a - 0xA00600) >> 1) as usize, data, mask);
            }
            0xB00000..=0xB003FE => {
                let idx = ((a - 0xB00000) >> 1) as usize;
                self.pal_ram[idx] = (self.pal_ram[idx] & !mask) | (data & mask);
            }
            0xC00000..=0xC03FFE => self.x1snd.word_w(((a - 0xC00000) >> 1) as usize, data, mask),
            _ => {}
        }
    }

    fn step_audio(&mut self, cycles: u64, render_audio: bool) {
        // X1-010 @ 16 MHz = 1 sample per 512 CPU cycles
        self.audio_frac += cycles;
        let samples = self.audio_frac / 512;
        self.audio_frac %= 512;
        for _ in 0..samples {
            let (l, r) = self.x1snd.step_sample();
            if render_audio {
                self.x1_buf.push(l);
                self.x1_buf.push(r);
            }
        }
    }
}

impl Bus68k for KiwameHw {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.read_word_bus(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_word_bus(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.write_word_bus(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_word_bus(addr & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_word_bus(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        self.tmp.highest_irq()
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.tmp.acknowledge_irq(level)
    }
}

impl Stateful for KiwameHw {
    fn state(&mut self, io: &mut StateIo) {
        self.nvram.state(io);
        self.pal_ram.state(io);
        self.tmp.state(io);
        self.spritegen.state(io);
        self.x1snd.state(io);
        self.row_select.state(io);
        self.audio_frac.state(io);
    }
}

/// Complete *Pro Mahjong Kiwame* arcade board driver.
pub struct KiwameDriver {
    config: DriverConfig,
    maincpu: Cpu68k,
    hw: KiwameHw,
    sprites_gfx: TileSet,
    coins: CoinImpulse,
    mixer: AudioMixer,
    audio_frac_out: u64,
    indexed_fb: Vec<u16>,
    rgba_fb: Vec<u8>,
}

impl KiwameDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let hw = KiwameHw::new(rom_set);
        let gfx_rom = rom_set.region("gfx1").unwrap_or(&[]);
        let sprites_gfx = decode_seta_16x16_4bpp_split(gfx_rom, 32, 0);

        let mut drv = Self {
            config: *config,
            maincpu: Cpu68k::new(),
            hw,
            sprites_gfx,
            coins: CoinImpulse::default(),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_frac_out: 0,
            indexed_fb: vec![0; 512 * 256],
            rgba_fb: vec![0; 448 * 240 * 4],
        };
        drv.apply_config(config);
        drv.reset();
        drv
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        self.coins.update(
            [
                input.pads[0].has(ArcadePad::COIN),
                input.pads[1].has(ArcadePad::COIN),
                input.service_active || input.pads[0].has(ArcadePad::SERVICE),
                false,
            ],
            5,
        );
        let mut c = 0xFFFFu16;
        if self.coins.active(0) {
            c &= !0x01;
        }
        if self.coins.active(1) {
            c &= !0x02;
        }
        if self.coins.active(2) {
            c &= !0x04;
        }
        self.hw.coins_port = c;

        // Clean gamepad-to-mahjong mapping for P1 and P2
        self.hw.keys = [0x3F; 10];
        for (p, &pad) in input.pads.iter().take(2).enumerate() {
            let base = p * 5;
            if pad.has(ArcadePad::START) {
                self.hw.keys[base] &= !0x20;
            }
            if pad.has(ArcadePad::BTN1) {
                self.hw.keys[base] &= !0x01;
            }
            if pad.has(ArcadePad::BTN2) {
                self.hw.keys[base] &= !0x02;
            }
            if pad.has(ArcadePad::BTN3) {
                self.hw.keys[base] &= !0x04;
            }
            if pad.has(ArcadePad::BTN4) {
                self.hw.keys[base] &= !0x08;
            }
            if pad.has(ArcadePad::BTN5) {
                self.hw.keys[base + 1] &= !0x01;
            }
            if pad.has(ArcadePad::BTN6) {
                self.hw.keys[base + 1] &= !0x02;
            }
        }
    }

    fn render_frame(&mut self) {
        self.indexed_fb.fill(0x1F0);
        let clip = ClipRect { min_x: 0, max_x: 447, min_y: 8, max_y: 247 };
        self.hw.spritegen.draw_sprites(
            &self.sprites_gfx,
            &mut self.indexed_fb,
            512,
            256,
            247,
            clip,
            0x1000,
            |code, _| code,
        );
        for y in 0..240usize {
            let src = &self.indexed_fb[(y + 8) * 512..(y + 8) * 512 + 448];
            let dst = &mut self.rgba_fb[y * 448 * 4..(y + 1) * 448 * 4];
            for (x, &pen) in src.iter().enumerate() {
                let c = xrgb555_to_rgba(self.hw.pal_ram[(pen as usize) & 0x1FF]);
                let o = x * 4;
                dst[o] = c[0];
                dst[o + 1] = c[1];
                dst[o + 2] = c[2];
                dst[o + 3] = c[3];
            }
        }
    }
}

impl ArcadeDriver for KiwameDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        &ROM_KIWAME
    }

    fn hardware_summary(&self) -> String {
        "TMP68301 (16 MHz) | Seta X1-001A | Seta X1-010".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.hw.x1_buf.clear();

        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let frame_cycles = ((16_000_000.0 / 60.0) * (speed as f64) / 100.0).round() as u64;
        const LINES: usize = 256;
        let base_line = frame_cycles / LINES as u64;
        let rem_line = frame_cycles % LINES as u64;

        for line in 0..LINES {
            if line == 0 {
                self.hw.tmp.set_ext_irq(0, false);
            } else if line == 240 {
                self.hw.tmp.set_ext_irq(0, true);
            }

            let cyc = base_line + u64::from((line as u64) < rem_line);
            let target = self.maincpu.cycles() + cyc;
            while self.maincpu.cycles() < target {
                self.maincpu.step(&mut self.hw);
            }
            self.hw.tmp.step_timers(cyc as u32);
            self.hw.step_audio(cyc, render_audio);
        }

        if render_video {
            self.render_frame();
        }

        let rate_num = u64::from(DEFAULT_SAMPLE_RATE);
        self.audio_frac_out += rate_num;
        let out_frames = (self.audio_frac_out / 60) as usize;
        self.audio_frac_out %= 60;

        self.mixer.begin_frame(out_frames);
        if render_audio && !self.hw.x1_buf.is_empty() {
            self.mixer.mix_resampled_stereo(&self.hw.x1_buf, route(1.0, X1_010));
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.hw.reset_preserve_nvram();
        self.maincpu.reset(&mut self.hw);
        self.coins = CoinImpulse::default();
        self.mixer.reset();
        self.audio_frac_out = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: 448, height: 240, rgba: &self.rgba_fb }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        let mut d2 = 0xFFFFu16;
        if config.free_play {
            d2 &= !0x0007;
        }
        self.hw.dsw2 = d2;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.maincpu.state(io);
        self.hw.state(io);
        self.coins.state(io);
        self.mixer.state(io);
        self.audio_frac_out.state(io);
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.hw.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let len = data.len().min(self.hw.nvram.len());
        self.hw.nvram[..len].copy_from_slice(&data[..len]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.nvram)
    }
}

#[inline]
fn read_be16(mem: &[u8], off: usize) -> u16 {
    if off + 1 < mem.len() { u16::from_be_bytes([mem[off], mem[off + 1]]) } else { 0xFFFF }
}

#[inline]
fn write_be16(mem: &mut [u8], off: usize, data: u16, mask: u16) {
    if off + 1 < mem.len() {
        let cur = u16::from_be_bytes([mem[off], mem[off + 1]]);
        let next = (cur & !mask) | (data & mask);
        let b = next.to_be_bytes();
        mem[off] = b[0];
        mem[off + 1] = b[1];
    }
}

fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(KiwameDriver::new(rom_set, config)))
}
