//! Konami `GX069` (`gijoe.cpp`) arcade board driver:
//! *G.I. Joe* (1992).
//!
//! Hardware summary (derived from audited MAME `mame0289` `src/mame/konami/gijoe.cpp`, `BSD-3-Clause`):
//! - Main CPU: Motorola 68000 @ 16 MHz (`32 MHz / 2`).
//! - Sound CPU: Zilog Z80 @ 8 MHz (`32 MHz / 4`) driven by K054539 480 Hz timer NMI + main IRQ.
//! - Audio: Konami K054539 @ 18.432 MHz (48 kHz native stereo, L/R swapped on PCB)
//!   + Konami K054321 communication latches and digital volume controller.
//! - Video: `288 x 224` @ 59.6374 Hz (`6 MHz / (384 * 262)`, `origin = (24, 16)`),
//!   2048-entry `Xbgr555Be` palette with shadow support, Konami K054156/K054157 (`K056832` 4bpp
//!   with AVAC tile remapping and linemap support), K053246/K053247 256-sprite generator with
//!   VBlank object DMA, and K053251 priority encoder.
//! - Controls & NVRAM: Full 4-player 3-button cabinet controls + ER5911 128-byte serial EEPROM.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    Er5911, K054539Port, interleave_64_word, konami_sortlayers4, konami16_player_byte,
};
use crate::konami::chips::k053246::K053247Sprite;
use crate::konami::chips::k056832::K056832Tile;
use crate::konami::chips::{
    GfxBank, K053247, K053251, K054321, K055673Layout, K056832, K056832Bpp, KonamiPalFormat,
    KonamiPalette, KonamiSurface, state_u16_slice,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Konami `GX069` (*G.I. Joe*).
pub const DRIVER_ID: &str = "konami_gijoe";

const SCREEN_W: u32 = 288;
const SCREEN_H: u32 = 224;
const ORIGIN_X: i32 = 24;
const ORIGIN_Y: i32 = 16;

const M68K_CLOCK_HZ: f64 = 16_000_000.0;
const Z80_CLOCK_HZ: f64 = 8_000_000.0;
const K054539_RATE: f64 = 48_000.0;
const REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 262.0); // 59.6374... Hz
const TOTAL_SCANLINES: usize = 262;
const VBLANK_SCANLINE: usize = 240;
/// 384 us DMA delay after VBlank (6 scanlines at 15.625 kHz = 384 us).
const DMA_END_SCANLINE: usize = 246;

const WORK_RAM_SIZE: usize = 0x10000;
const SPRITE_RAM_WORDS: usize = 0x0800;
const SOUND_RAM_SIZE: usize = 0x0800;

/// Creates a new Konami `GX069` (*G.I. Joe*) arcade driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = rom_set.require_region("maincpu")?.to_vec();
    let sound_rom = rom_set.require_region("audiocpu")?.to_vec();
    let tile_rom = rom_set.require_region("k056832")?.to_vec();
    let spr0 = rom_set.require_region("k053246_0")?;
    let spr1 = rom_set.require_region("k053246_1")?;
    let spr2 = rom_set.require_region("k053246_2")?;
    let spr3 = rom_set.require_region("k053246_3")?;
    let sprite_rom = interleave_64_word(spr0, spr1, spr2, spr3);
    let pcm_rom = rom_set.require_region("k054539")?.to_vec();

    let tile_gfx = GfxBank::decode_k056832(&tile_rom, K056832Bpp::Bpp4);
    let sprite_gfx = GfxBank::decode_k055673(&sprite_rom, K055673Layout::Normal4Bpp);

    let k056832 = K056832::new(tile_rom.len());
    let k053246 = K053247::new(4, -37, 20);

    let mut eeprom = Er5911::new();
    if let Some(ee_bytes) = rom_set.region("eeprom")
        && ee_bytes.iter().any(|&b| b != 0)
    {
        eeprom.load(ee_bytes);
    }

    let mut main_bus = GijoeMainBus {
        main_rom,
        tile_rom,
        sprite_rom,
        work_ram: vec![0; WORK_RAM_SIZE],
        spriteram: vec![0; SPRITE_RAM_WORDS],
        k056832,
        k053246,
        k053251: K053251::new(),
        k054321: K054321::new(),
        palette: KonamiPalette::new(2048, KonamiPalFormat::Xbgr555Be),
        eeprom,
        layer_tile_mode: [true; 4],
        cur_control2: 0,
        irq_pending: 0,
        sound_irq_assert: false,
        p1_p2_port: 0xFF7F,
        p3_p4_port: 0xFF7F,
        sys_port: 0xFFFF,
        start_low: 0xFF,
        test_pressed: false,
    };

    let sound_bus = GijoeSoundBus {
        sound_rom,
        pcm_rom,
        sound_ram: vec![0; SOUND_RAM_SIZE],
        k054539: K054539Port::new(),
        k054321_latches_in: [0; 2],
        k054321_latch_out: 0,
        k054321_out_dirty: false,
        irq_pending: false,
    };

    let mut main_cpu = M68kCpu::new();
    main_cpu.reset(&mut main_bus);
    let mut sound_cpu = crate::z80::power_on();
    sound_cpu.reset();

    Ok(Box::new(GijoeDriver {
        desc: rom_set.desc,
        config: *config,
        main_cpu,
        sound_cpu,
        main_bus,
        sound_bus,
        tile_gfx,
        sprite_gfx,
        surface: KonamiSurface::new(SCREEN_W, SCREEN_H, ORIGIN_X, ORIGIN_Y),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        pcm_scratch: Vec::with_capacity(2048),
        audio_out: Vec::with_capacity(2048),
        main_cyc_frac: 0.0,
        sound_cyc_frac: 0.0,
        pcm_sample_frac: 0.0,
        audio_out_frac: 0.0,
        dma_irq_armed: false,
    }))
}

struct GijoeMainBus {
    main_rom: Vec<u8>,
    tile_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    work_ram: Vec<u8>,
    spriteram: Vec<u16>,
    k056832: K056832,
    k053246: K053247,
    k053251: K053251,
    k054321: K054321,
    palette: KonamiPalette,
    eeprom: Er5911,
    /// Per-layer tilemap vs linemap mode (`true` = tilemap, `false` = linemap via reg `0x04`).
    layer_tile_mode: [bool; 4],
    cur_control2: u16,
    irq_pending: u8,
    sound_irq_assert: bool,
    p1_p2_port: u16,
    p3_p4_port: u16,
    sys_port: u16,
    start_low: u8,
    test_pressed: bool,
}

impl GijoeMainBus {
    fn object_dma(&mut self) {
        let mut dst_head = 0usize;
        let mut dst_tail = 255 * 8;
        for src in (0..256 * 8).step_by(8) {
            if (self.spriteram[src] & 0x8000) != 0 {
                self.k053246.ram[dst_head..dst_head + 8]
                    .copy_from_slice(&self.spriteram[src..src + 8]);
                dst_head += 8;
            } else {
                self.k053246.ram[dst_tail] = 0;
                dst_tail = dst_tail.saturating_sub(8);
            }
        }
    }

    fn read_start_port(&self) -> u16 {
        let mut hi = 0xFCu8; // active-low unused high bits + bit 11 (TEST)
        if self.eeprom.do_read() {
            hi |= 0x01;
        }
        if self.eeprom.ready_read() {
            hi |= 0x02;
        }
        if self.test_pressed {
            hi &= !0x08;
        }
        (u16::from(hi) << 8) | u16::from(self.start_low)
    }

    fn read_word_internal(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x00_0000..=0x0F_FFFE => {
                let idx = a as usize;
                if idx + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[idx], self.main_rom[idx + 1]])
                } else {
                    0
                }
            }
            0x10_0000..=0x10_0FFE => self.spriteram[((a - 0x10_0000) >> 1) as usize],
            0x11_0000..=0x11_0006 => {
                let off = (a - 0x11_0000) as usize;
                u16::from_be_bytes([
                    self.k053246.kx46_regs[off & 7],
                    self.k053246.kx46_regs[(off + 1) & 7],
                ])
            }
            0x12_0000..=0x12_1FFE => self.k056832.ram_word_r(((a - 0x12_0000) >> 1) as usize),
            0x12_2000..=0x12_3FFE => self.k056832.ram_word_r(((a - 0x12_2000) >> 1) as usize),
            0x13_0000..=0x13_1FFE => {
                self.k056832.rom_word_r(((a - 0x13_0000) >> 1) as usize, &self.tile_rom)
            }
            0x16_0000..=0x16_0006 => self.k056832.regsb[(((a - 0x16_0000) >> 1) as usize) & 3],
            0x18_0000..=0x18_FFFE => {
                let idx = (a - 0x18_0000) as usize;
                u16::from_be_bytes([self.work_ram[idx], self.work_ram[idx + 1]])
            }
            0x19_0000..=0x19_0FFE => self.palette.read_u16(((a - 0x19_0000) >> 1) as usize),
            0x1B_0000..=0x1B_003E => self.k056832.regs[(((a - 0x1B_0000) >> 1) as usize) & 0x1F],
            0x1C_0000..=0x1C_001E => {
                u16::from(self.k054321.main_read(((a - 0x1C_0000) >> 1) as usize))
            }
            0x1E_0000 => self.p1_p2_port,
            0x1E_0002 => self.p3_p4_port,
            0x1E_4000 => self.sys_port,
            0x1E_4002 => self.read_start_port(),
            0x1E_8000 => self.cur_control2,
            0x1F_0000 => {
                let hi = self.k053246.k053246_r(0, &self.sprite_rom);
                let lo = self.k053246.k053246_r(1, &self.sprite_rom);
                u16::from_be_bytes([hi, lo])
            }
            _ => 0,
        }
    }

    fn write_word_masked(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x10_0000..=0x10_0FFE => {
                let slot = &mut self.spriteram[((a - 0x10_0000) >> 1) as usize];
                *slot = (*slot & !mask) | (data & mask);
            }
            0x11_0000..=0x11_0006 => {
                let off = (a - 0x11_0000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.k053246.k053246_w(off, (data >> 8) as u8);
                }
                if (mask & 0x00FF) != 0 {
                    self.k053246.k053246_w(off + 1, data as u8);
                }
            }
            0x12_0000..=0x12_1FFE => {
                self.k056832.ram_word_w(((a - 0x12_0000) >> 1) as usize, data, mask);
            }
            0x12_2000..=0x12_3FFE => {
                self.k056832.ram_word_w(((a - 0x12_2000) >> 1) as usize, data, mask);
            }
            0x16_0000..=0x16_0006 => {
                self.k056832.b_word_w(((a - 0x16_0000) >> 1) as usize, data, mask);
            }
            0x17_0000 => {} // Watchdog
            0x18_0000..=0x18_FFFE => {
                let idx = (a - 0x18_0000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.work_ram[idx] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.work_ram[idx + 1] = data as u8;
                }
            }
            0x19_0000..=0x19_0FFE => {
                self.palette.write_u16(((a - 0x19_0000) >> 1) as usize, data, mask);
            }
            0x1A_0000..=0x1A_001E => {
                if (mask & 0x00FF) != 0 {
                    self.k053251.write(((a - 0x1A_0000) >> 1) as usize, data as u8);
                }
            }
            0x1B_0000..=0x1B_003E => {
                let idx = ((a - 0x1B_0000) >> 1) as usize;
                self.k056832.word_w(idx, data, mask);
                if (idx & 0x1F) == 0x04 {
                    let reg4 = self.k056832.regs[0x04];
                    for (layer, mode) in self.layer_tile_mode.iter_mut().enumerate() {
                        *mode = (reg4 & (1u16 << layer)) != 0;
                    }
                }
            }
            0x1C_0000..=0x1C_001E => {
                if (mask & 0x00FF) != 0 {
                    self.k054321.main_write(((a - 0x1C_0000) >> 1) as usize, data as u8);
                }
            }
            0x1D_0000 => {
                self.sound_irq_assert = true;
            }
            0x1E_8000 if (mask & 0x00FF) != 0 => {
                let di = (data & 0x0001) != 0;
                let cs = (data & 0x0002) != 0;
                let clk = (data & 0x0004) != 0;
                self.eeprom.write_lines(cs, clk, di);
                self.cur_control2 = data;
                self.k053246.set_objcha((data & 0x0040) != 0);
            }
            _ => {}
        }
    }
}

impl M68kBus for GijoeMainBus {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.read_word_internal(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_word_internal(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.write_word_masked(addr, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_word_masked(addr & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_word_masked(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        for lvl in (1..=7u8).rev() {
            if (self.irq_pending & (1 << lvl)) != 0 {
                return lvl;
            }
        }
        0
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        if self.irq_pending != 0 { 0 } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.irq_pending &= !(1u8 << level);
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        matches!(addr & 0x00FF_FFFF, 0x00_0000..=0x10_0FFF | 0x18_0000..=0x18_FFFF)
    }
}

struct GijoeSoundBus {
    sound_rom: Vec<u8>,
    pcm_rom: Vec<u8>,
    sound_ram: Vec<u8>,
    k054539: K054539Port,
    k054321_latches_in: [u8; 2],
    k054321_latch_out: u8,
    k054321_out_dirty: bool,
    irq_pending: bool,
}

impl Z80Bus for GijoeSoundBus {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0xEFFF => self.sound_rom.get(usize::from(address)).copied().unwrap_or(0),
            0xF000..=0xF7FF => self.sound_ram[usize::from(address - 0xF000)],
            0xF800..=0xFA2F => self.k054539.read(address - 0xF800, &self.pcm_rom),
            0xFC00..=0xFC03 => match address & 3 {
                2 => self.k054321_latches_in[0],
                3 => self.k054321_latches_in[1],
                _ => 0,
            },
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xF000..=0xF7FF => self.sound_ram[usize::from(address - 0xF000)] = value,
            0xF800..=0xFA2F => self.k054539.write(address - 0xF800, value, &self.pcm_rom),
            0xFC00..=0xFC03 if (address & 3) == 0 => {
                self.k054321_latch_out = value;
                self.k054321_out_dirty = true;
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
        self.irq_pending
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        if self.irq_pending { 0 } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq_pending = false;
        0xFF
    }
}

/// Konami `GX069` (*G.I. Joe*) arcade board driver.
pub struct GijoeDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: M68kCpu,
    sound_cpu: Z80Cpu,
    main_bus: GijoeMainBus,
    sound_bus: GijoeSoundBus,
    tile_gfx: GfxBank,
    sprite_gfx: GfxBank,
    surface: KonamiSurface,
    mixer: AudioMixer,
    pcm_scratch: Vec<i16>,
    audio_out: Vec<i16>,
    main_cyc_frac: f64,
    sound_cyc_frac: f64,
    pcm_sample_frac: f64,
    audio_out_frac: f64,
    dma_irq_armed: bool,
}

impl GijoeDriver {
    fn update_inputs(&mut self, input: &FrameInput) {
        // SW1:1 (bit 7 of P1) = Stereo (0) / Mono (1).
        // SW1:2 (bit 15 of P2) = Common coin (1) / Independent (0).
        // SW1:3 (bit 7 of P3) = 4 Players (0) / 2 Players (1).
        // SW1:4 (bit 15 of P4) = Unused (1).
        let p1 = konami16_player_byte(input.pads[0], true, false) & 0x7F;
        let p2 = (konami16_player_byte(input.pads[1], true, false) & 0x7F) | 0x80;
        let p3 = konami16_player_byte(input.pads[2], true, false) & 0x7F;
        let p4 = (konami16_player_byte(input.pads[3], true, false) & 0x7F) | 0x80;

        self.main_bus.p1_p2_port = (u16::from(p2) << 8) | u16::from(p1);
        self.main_bus.p3_p4_port = (u16::from(p4) << 8) | u16::from(p3);

        let mut sys = 0xFFFFu16;
        let mut start = 0xFFu8;
        for (i, pad) in input.pads.iter().enumerate() {
            if pad.has(ArcadePad::COIN) {
                sys &= !(1u16 << i);
            }
            if pad.has(ArcadePad::SERVICE) {
                sys &= !(1u16 << (8 + i));
            }
            if pad.has(ArcadePad::START) {
                start &= !(1u8 << i);
            }
        }
        self.main_bus.sys_port = sys;
        self.main_bus.start_low = start;
        self.main_bus.test_pressed = input.service_active || input.pads[0].has(ArcadePad::TEST);
    }

    fn sync_sound_comm(&mut self) {
        self.sound_bus.k054321_latches_in =
            [self.main_bus.k054321.latches[0], self.main_bus.k054321.latches[1]];
        if self.sound_bus.k054321_out_dirty {
            self.sound_bus.k054321_out_dirty = false;
            self.main_bus.k054321.latches[2] = self.sound_bus.k054321_latch_out;
        }
        if self.main_bus.sound_irq_assert {
            self.main_bus.sound_irq_assert = false;
            self.sound_bus.irq_pending = true;
        }
    }

    fn render_video(&mut self) {
        let (vrc_mode, vrc_new) = self.main_bus.k056832.read_avac();
        let avac_bits = if vrc_mode != 0 {
            let v = usize::from(vrc_new);
            [(v << 4) & 0xF000, v & 0xF000, (v << 8) & 0xF000, (v << 12) & 0xF000]
        } else {
            [0xF000; 4]
        };

        let k51 = &self.main_bus.k053251;
        let sprite_colorbase = k51.get_palette_index(K053251::CI0);
        let layer_colorbase = [
            k51.get_palette_index(K053251::CI1),
            k51.get_palette_index(K053251::CI2),
            k51.get_palette_index(K053251::CI3),
            k51.get_palette_index(K053251::CI4),
        ];

        // Layer A X-scroll register == 2 selects standard K056832 plane alignment.
        if self.main_bus.k056832.regs[0x14] == 2 {
            self.main_bus.k056832.set_layer_offs(0, 2, 0);
            self.main_bus.k056832.set_layer_offs(1, 4, 0);
            self.main_bus.k056832.set_layer_offs(2, 6, 0);
            self.main_bus.k056832.set_layer_offs(3, 8, 0);
        } else {
            self.main_bus.k056832.set_layer_offs(0, 0, 0);
            self.main_bus.k056832.set_layer_offs(1, 8, 0);
            self.main_bus.k056832.set_layer_offs(2, 14, 0);
            self.main_bus.k056832.set_layer_offs(3, 16, 0);
        }

        let mut layer = [0i32, 1, 2, 3];
        let mut layer_pri = [
            0i32,
            i32::from(k51.get_priority(K053251::CI2)),
            i32::from(k51.get_priority(K053251::CI3)),
            i32::from(k51.get_priority(K053251::CI4)),
        ];
        konami_sortlayers4(&mut layer, &mut layer_pri);

        self.surface.clear([0, 0, 0, 0xFF]);

        let tile_cb = |l: usize,
                       raw_code: usize,
                       raw_color: usize,
                       fx: bool,
                       fy: bool,
                       _attr: u16|
         -> K056832Tile {
            let code = if (0xF000..=0xF4FF).contains(&raw_code) {
                let t = raw_code & 0x0FFF;
                if t < 0x0310 {
                    t | avac_bits[0]
                } else if t < 0x0470 {
                    t | avac_bits[1]
                } else {
                    t | avac_bits[2]
                }
            } else {
                raw_code
            };
            let color = ((raw_color >> 2) & 0x0F) | layer_colorbase[l];
            K056832Tile { code, color, flip_x: fx, flip_y: fy, category: 0 }
        };

        for (plane, &l) in layer.iter().enumerate() {
            let lu = l as usize;
            let prio_val = 1u8 << plane;
            if self.main_bus.layer_tile_mode[lu] {
                self.main_bus.k056832.draw_layer(
                    &mut self.surface,
                    lu,
                    &self.tile_gfx,
                    &self.main_bus.palette,
                    false,
                    None,
                    prio_val,
                    0xFF,
                    tile_cb,
                );
            } else {
                draw_k056832_linemap(
                    &self.main_bus.k056832,
                    &mut self.surface,
                    lu,
                    &self.tile_gfx,
                    &self.main_bus.palette,
                    prio_val,
                    tile_cb,
                );
            }
        }

        self.main_bus.k053246.draw_sprites(
            &mut self.surface,
            &self.sprite_gfx,
            &self.main_bus.palette,
            |raw_code, w6, _w7| {
                let pri = i32::from((w6 & 0x03E0) >> 4);
                let prio_mask = if pri <= layer_pri[3] {
                    0
                } else if pri <= layer_pri[2] {
                    0xFF00
                } else if pri <= layer_pri[1] {
                    0xFF00 | 0xF0F0
                } else if pri <= layer_pri[0] {
                    0xFF00 | 0xF0F0 | 0xCCCC
                } else {
                    0xFF00 | 0xF0F0 | 0xCCCC | 0xAAAA
                };
                let color = sprite_colorbase | usize::from(w6 & 0x001F);
                let shadow_preset = if ((w6 >> 10) & 3) != 0 { 1 } else { 0 };
                K053247Sprite::normal(raw_code, color, prio_mask, shadow_preset)
            },
        );
    }
}

/// Renders a `K056832` layer in G.I. Joe's per-line `linemap` mode (`regs[0x04]` bit cleared).
fn draw_k056832_linemap<F>(
    k056832: &K056832,
    surface: &mut KonamiSurface,
    layer: usize,
    gfx: &GfxBank,
    palette: &KonamiPalette,
    prio_val: u8,
    mut tile_cb: F,
) where
    F: FnMut(usize, usize, usize, bool, bool, u16) -> K056832Tile,
{
    const SHIFTMASKS: [(u32, u16, u32, u16); 4] =
        [(6, 0x3F, 0, 0x00), (4, 0x0F, 2, 0x30), (2, 0x03, 2, 0x3C), (0, 0x00, 2, 0x3F)];

    if layer >= 4 || gfx.count == 0 {
        return;
    }

    let rowstart = k056832.layer_y[layer];
    let colstart = k056832.layer_x[layer];
    let rowspan = k056832.layer_h[layer] + 1;
    let colspan = k056832.layer_w[layer] + 1;
    let map_w = (colspan * 512) as i32;
    let map_h = (rowspan * 256) as i32;

    let flipy = (k056832.regs[0] & 0x20) != 0;
    let flipx = (k056832.regs[0] & 0x10) != 0;
    let corr_y = if flipy {
        let mut c = i32::from(k056832.regs[0x1E]);
        if (c & 0x400) != 0 {
            c |= !0x7FF;
        }
        c
    } else {
        0
    };
    let corr_x = if flipx {
        let mut c = i32::from(k056832.regs[0x1D]);
        if (c & 0x800) != 0 {
            c |= !0xFFF;
        }
        c
    } else {
        0
    } - k056832.layer_offs[layer][0];

    let dy_total = k056832.dy[layer] + corr_y - k056832.layer_offs[layer][1];
    let scrollbank = usize::from(((k056832.regs[0x18] >> 1) & 0x0C) | (k056832.regs[0x18] & 3));
    let scrollmode = (k056832.regs[0x05] >> (k056832.lsram_page[layer][0] * 2)) & 3;
    let ls_base = (scrollbank << 12) + (k056832.lsram_page[layer][1] >> 1);

    let fbits = usize::from((k056832.regs[3] >> 6) & 3);
    let (flips, palm1, pals2, palm2) = SHIFTMASKS[fbits];
    let flip_override = (k056832.regs[1] >> (layer * 2)) & 3;

    let w = surface.width as i32;
    let h = surface.height as i32;

    for sy in 0..h {
        let vy = if flipy { 255 - (sy + surface.origin_y) } else { sy + surface.origin_y };
        let world_y = vy.wrapping_add(dy_total).rem_euclid(map_h);
        let page_r = (world_y >> 8) as usize;
        let local_y = (world_y & 0xFF) as usize;

        let line_dx = match scrollmode {
            0 => {
                let sdat_offs = ((world_y as usize) * 2) & 0x3FF;
                let w_hi = k056832.videoram.get(ls_base + sdat_offs).copied().unwrap_or(0);
                let w_lo = k056832.videoram.get(ls_base + sdat_offs + 1).copied().unwrap_or(0);
                ((i32::from(w_hi) << 16) | i32::from(w_lo)).wrapping_add(corr_x)
            }
            2 => {
                let sdat_offs = (((world_y as usize) & !7) * 2) & 0x3FF;
                let w_hi = k056832.videoram.get(ls_base + sdat_offs).copied().unwrap_or(0);
                let w_lo = k056832.videoram.get(ls_base + sdat_offs + 1).copied().unwrap_or(0);
                ((i32::from(w_hi) << 16) | i32::from(w_lo)).wrapping_add(corr_x)
            }
            _ => k056832.dx[layer].wrapping_add(corr_x),
        };

        for sx in 0..w {
            let vx = if flipx { surface.origin_x + w - 1 - sx } else { sx + surface.origin_x };
            let world_x = vx.wrapping_add(line_dx).rem_euclid(map_w);
            let page_c = (world_x >> 9) as usize;
            let page_idx = (((rowstart + page_r) & 3) << 2) | ((colstart + page_c) & 3);

            if k056832.layer_assoc {
                if k056832.page_owner[page_idx] != layer as i8 {
                    continue;
                }
            } else if k056832.page_owner[page_idx] == -1 {
                continue;
            }

            // In linemap mode, VRAM entry `local_y` (0..255) supplies the tile group for the scanline.
            let vram_off = (page_idx << 12) + (local_y << 1);
            let attr = k056832.videoram[vram_off];
            let raw_code = usize::from(k056832.videoram[vram_off + 1]);

            let f = flip_override & ((attr >> flips) & 3);
            let raw_color = usize::from((attr & palm1) | ((attr >> pals2) & palm2));
            let info = tile_cb(layer, raw_code, raw_color, (f & 1) != 0, (f & 2) != 0, attr);

            let local_x = (world_x & 0x1FF) as usize;
            let sub_tile = (info.code & !7) | (local_x >> 6);
            let tile = gfx.tile(sub_tile);
            if tile.len() < 64 {
                continue;
            }
            let pen = tile[local_x & 0x3F];
            if pen == 0 {
                continue;
            }
            let rgba = palette.get(info.color * 16 + usize::from(pen));
            surface.put_tile_pixel(sx as usize, sy as usize, rgba, prio_val, 0xFF);
        }
    }
}

impl ArcadeDriver for GijoeDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX069: M68000 @ 16 MHz, Z80 @ 8 MHz, K056832, K053246/47, K053251, K054321, K054539"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let speed_scale = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let main_per_line = (M68K_CLOCK_HZ * speed_scale) / (REFRESH_HZ * TOTAL_SCANLINES as f64);
        let sound_per_line = Z80_CLOCK_HZ / (REFRESH_HZ * TOTAL_SCANLINES as f64);
        let pcm_per_line = K054539_RATE / (REFRESH_HZ * TOTAL_SCANLINES as f64);

        if render_audio {
            self.pcm_scratch.clear();
        }

        for scanline in 0..TOTAL_SCANLINES {
            if scanline == VBLANK_SCANLINE && self.main_bus.k056832.is_irq_enabled(0) {
                if self.main_bus.k053246.is_irq_enabled() {
                    self.main_bus.object_dma();
                    self.dma_irq_armed = true;
                }
                if (self.main_bus.cur_control2 & 0x0080) != 0 {
                    self.main_bus.irq_pending |= 1 << 5;
                    self.main_cpu.invalidate_irq_cache();
                }
            }

            if scanline == DMA_END_SCANLINE && self.dma_irq_armed {
                self.dma_irq_armed = false;
                if (self.main_bus.cur_control2 & 0x0020) != 0 {
                    self.main_bus.irq_pending |= 1 << 6;
                    self.main_cpu.invalidate_irq_cache();
                }
            }

            self.main_cyc_frac += main_per_line;
            let main_run = self.main_cyc_frac.floor() as u64;
            self.main_cyc_frac -= main_run as f64;
            if main_run > 0 {
                let target = self.main_cpu.cycles().wrapping_add(main_run);
                self.main_cpu.run(&mut self.main_bus, target);
            }

            self.sync_sound_comm();

            // Step K054539 per scanline; its programmable 0x227/0x22F timer fires Z80 NMI.
            self.pcm_sample_frac += pcm_per_line;
            let pcm_n = self.pcm_sample_frac.floor() as usize;
            self.pcm_sample_frac -= pcm_n as f64;
            let mut nmi_fired = false;
            for _ in 0..pcm_n {
                if self.sound_bus.k054539.advance_timer(1.0 / K054539_RATE) {
                    nmi_fired = true;
                }
                let (l, r) = self.sound_bus.k054539.step_sample_stereo(&self.sound_bus.pcm_rom);
                if render_audio {
                    // G.I. Joe PCB routes K054539 output 0 -> right, output 1 -> left.
                    self.pcm_scratch.push(r);
                    self.pcm_scratch.push(l);
                }
            }
            if nmi_fired {
                self.sound_cpu.nmi();
            }

            self.sound_cyc_frac += sound_per_line;
            let sound_run = self.sound_cyc_frac.floor() as u64;
            self.sound_cyc_frac -= sound_run as f64;
            if sound_run > 0 {
                let target = self.sound_cpu.cycles().wrapping_add(sound_run);
                self.sound_cpu.run(&mut self.sound_bus, target);
            }

            self.sync_sound_comm();
        }

        if render_video {
            self.render_video();
        }

        self.audio_out_frac += f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ;
        let out_frames = self.audio_out_frac.floor() as usize;
        self.audio_out_frac -= out_frames as f64;

        if render_audio && out_frames > 0 {
            let (gl, gr) = self.main_bus.k054321.stereo_gains_q8();
            if gl != 256 || gr != 256 {
                for pair in self.pcm_scratch.as_chunks_mut::<2>().0 {
                    pair[0] = ((i32::from(pair[0]) * gl) >> 8).clamp(-32768, 32767) as i16;
                    pair[1] = ((i32::from(pair[1]) * gr) >> 8).clamp(-32768, 32767) as i16;
                }
            }
            self.mixer.begin_frame(out_frames);
            self.mixer.mix_resampled_stereo(&self.pcm_scratch, 256);
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }
    }

    fn reset(&mut self) {
        self.main_bus.work_ram.fill(0);
        self.main_bus.spriteram.fill(0);
        self.main_bus.k056832.reset();
        self.main_bus.k053246.reset();
        self.main_bus.k053251.reset();
        self.main_bus.k054321.reset();
        self.main_bus.palette.reset();
        self.main_bus.eeprom.reset_bus();
        self.main_bus.layer_tile_mode = [true; 4];
        self.main_bus.cur_control2 = 0;
        self.main_bus.irq_pending = 0;
        self.main_bus.sound_irq_assert = false;

        self.sound_bus.sound_ram.fill(0);
        self.sound_bus.k054539.reset();
        self.sound_bus.k054321_latches_in = [0; 2];
        self.sound_bus.k054321_latch_out = 0;
        self.sound_bus.k054321_out_dirty = false;
        self.sound_bus.irq_pending = false;

        self.main_cpu.reset(&mut self.main_bus);
        self.sound_cpu.reset();
        self.mixer.reset();
        self.audio_out.clear();
        self.main_cyc_frac = 0.0;
        self.sound_cyc_frac = 0.0;
        self.pcm_sample_frac = 0.0;
        self.audio_out_frac = 0.0;
        self.dma_irq_armed = false;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio_out
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        240
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GIJO", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.main_bus.work_ram);
            state_u16_slice(io, &mut self.main_bus.spriteram);
            self.main_bus.k056832.state(io);
            self.main_bus.k053246.state(io);
            self.main_bus.k053251.state(io);
            self.main_bus.k054321.state(io);
            self.main_bus.palette.state(io);
            self.main_bus.eeprom.state(io);
            for m in &mut self.main_bus.layer_tile_mode {
                m.state(io);
            }
            self.main_bus.cur_control2.state(io);
            self.main_bus.irq_pending.state(io);
            self.main_bus.sound_irq_assert.state(io);

            io.bytes(&mut self.sound_bus.sound_ram);
            self.sound_bus.k054539.state(io);
            io.bytes(&mut self.sound_bus.k054321_latches_in);
            self.sound_bus.k054321_latch_out.state(io);
            self.sound_bus.k054321_out_dirty.state(io);
            self.sound_bus.irq_pending.state(io);

            self.mixer.state(io);
            self.main_cyc_frac.state(io);
            self.sound_cyc_frac.state(io);
            self.pcm_sample_frac.state(io);
            self.audio_out_frac.state(io);
            self.dma_irq_armed.state(io);

            if io.loading() {
                self.main_cpu.invalidate_irq_cache();
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.main_bus.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.main_bus.eeprom.load(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main_bus.work_ram)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gijoe_object_dma_packs_active_sprites_and_clears_inactive_from_tail() {
        let mut bus = GijoeMainBus {
            main_rom: vec![0; 0x100],
            tile_rom: vec![0; 0x2000],
            sprite_rom: vec![0; 0x1000],
            work_ram: vec![0; WORK_RAM_SIZE],
            spriteram: vec![0; SPRITE_RAM_WORDS],
            k056832: K056832::new(0x2000),
            k053246: K053247::new(4, -37, 20),
            k053251: K053251::new(),
            k054321: K054321::new(),
            palette: KonamiPalette::new(2048, KonamiPalFormat::Xbgr555Be),
            eeprom: Er5911::new(),
            layer_tile_mode: [true; 4],
            cur_control2: 0,
            irq_pending: 0,
            sound_irq_assert: false,
            p1_p2_port: 0xFF7F,
            p3_p4_port: 0xFF7F,
            sys_port: 0xFFFF,
            start_low: 0xFF,
            test_pressed: false,
        };

        // Entry 2 active, others inactive.
        for i in 0..8 {
            bus.spriteram[16 + i] = 0x8000 | (i as u16 + 0x10);
        }
        bus.k053246.ram[255 * 8] = 0xFFFF;

        bus.object_dma();

        for (i, &word) in bus.k053246.ram.iter().enumerate().take(8) {
            assert_eq!(word, 0x8000 | (i as u16 + 0x10));
        }
        assert_eq!(bus.k053246.ram[255 * 8], 0);
    }
}
