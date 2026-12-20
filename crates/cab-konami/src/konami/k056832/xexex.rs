//! Konami `GX067` (`xexex.cpp`) arcade board driver:
//! *Xexex* / *Orius* (1991).
//!
//! Hardware summary (derived from audited MAME `mame0289` `src/mame/konami/xexex.cpp`
//! and `k053250.cpp`, `BSD-3-Clause`):
//! - Main CPU: Motorola 68000 @ 16 MHz (`32 MHz / 2`).
//! - Sound CPU: Zilog Z80 @ 8 MHz (`32 MHz / 4`) with 8 x 16 KiB banked ROM window at `0x8000..=0xBFFF`.
//! - Audio: Yamaha YM2151 @ 4 MHz + Konami K054539 @ 18.432 MHz (48 kHz native stereo)
//!   + Konami K054321 communication latches and digital volume controller.
//! - Video: `384 x 256` @ 54.0657 Hz (`8 MHz / (512 * 289)`, `origin = (40, 0)`),
//!   2048-entry 24-bit `Rgb888WordPair` palette, Konami K054156/K054157 (`K056832` 4bpp),
//!   K053246/K053247 256-sprite generator with scattered VBlank object DMA,
//!   K053250 LVC scaled scanline road/effect generator, K053251 priority encoder,
//!   K053252 CCU timing controller, and K054338 color/shadow/alpha combiner.
//! - NVRAM: ER5911 128-byte Microwire serial EEPROM.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{K054539, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    Er5911, K054539Port, draw_k056832_layer_alpha, interleave_64_word, konami_sortlayers4,
    konami16_player_byte,
};
use crate::konami::chips::k053246::K053247Sprite;
use crate::konami::chips::k056832::K056832Tile;
use crate::konami::chips::{
    GfxBank, K053247, K053250, K053251, K053252, K054321, K054338, K055673Layout, K056832,
    K056832Bpp, KonamiPalFormat, KonamiPalette, KonamiSurface, state_u16_slice,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Konami `GX067` (*Xexex* / *Orius*).
pub const DRIVER_ID: &str = "konami_xexex";

const SCREEN_W: u32 = 384;
const SCREEN_H: u32 = 256;
const ORIGIN_X: i32 = 40;
const ORIGIN_Y: i32 = 0;

const M68K_CLOCK_HZ: f64 = 16_000_000.0;
const Z80_CLOCK_HZ: f64 = 8_000_000.0;
const YM2151_CLOCK_HZ: f64 = 4_000_000.0;
const YM2151_RATE: f64 = YM2151_CLOCK_HZ / 64.0;
const K054539_RATE: f64 = 48_000.0;
const REFRESH_HZ: f64 = 8_000_000.0 / (512.0 * 289.0); // 54.0657... Hz
const TOTAL_SCANLINES: usize = 289;
const VBLANK_SCANLINE: usize = 256;
/// ~256 us DMA delay after scanline 256 (4 scanlines at 15.367 kHz = ~260 us).
const DMA_END_SCANLINE: usize = 260;

const WORK_RAM_SIZE: usize = 0x10000;
const SPRITE_RAM_WORDS: usize = 0x4000;
const SOUND_RAM_SIZE: usize = 0x2000;

/// Creates a new Konami `GX067` (*Xexex* / *Orius*) arcade driver instance.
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
    let k053250_rom = rom_set.require_region("k053250")?.to_vec();
    let pcm_rom = rom_set.require_region("k054539")?.to_vec();

    let tile_gfx = GfxBank::decode_k056832(&tile_rom, K056832Bpp::Bpp4);
    let sprite_gfx = GfxBank::decode_k055673(&sprite_rom, K055673Layout::Normal4Bpp);

    let mut k053250_unpacked = Vec::with_capacity(k053250_rom.len() * 2);
    for &b in &k053250_rom {
        k053250_unpacked.push(b >> 4);
        k053250_unpacked.push(b & 0x0F);
    }

    let mut k056832 = K056832::new(tile_rom.len());
    configure_k056832(&mut k056832);
    let k053246 = K053247::new(4, -48, 32);
    let k053250 = K053250::new(&k053250_rom, -5, -16);

    let mut eeprom = Er5911::new();
    if let Some(ee_bytes) = rom_set.region("eeprom")
        && ee_bytes.iter().any(|&b| b != 0)
    {
        eeprom.load(ee_bytes);
    }

    let mut main_bus = XexexMainBus {
        main_rom,
        tile_rom,
        sprite_rom,
        k053250_rom,
        work_ram: vec![0; WORK_RAM_SIZE],
        spriteram: vec![0; SPRITE_RAM_WORDS],
        k056832,
        k053246,
        k053250,
        k053251: K053251::new(),
        k053252: K053252::new(),
        k054338: K054338::new(),
        k054321: K054321::new(),
        palette: KonamiPalette::new(2048, KonamiPalFormat::Rgb888WordPair),
        eeprom,
        cur_control2: 0,
        cur_alpha: true,
        irq_pending: 0,
        sound_irq_assert: false,
        current_scanline: 0,
        frame_number: 0,
        k053250_dma_frame: u64::MAX,
        p1_port: 0xFFFF,
        p2_port: 0xFFFF,
        sys_port: 0xFFFF,
        test_pressed: false,
    };

    let sound_bus = XexexSoundBus {
        sound_rom,
        pcm_rom,
        sound_ram: vec![0; SOUND_RAM_SIZE],
        sound_bank: 0,
        ym2151: Ym2151::new(),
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

    Ok(Box::new(XexexDriver {
        desc: rom_set.desc,
        config: *config,
        main_cpu,
        sound_cpu,
        main_bus,
        sound_bus,
        tile_gfx,
        sprite_gfx,
        k053250_unpacked,
        surface: KonamiSurface::new(SCREEN_W, SCREEN_H, ORIGIN_X, ORIGIN_Y),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        ym_scratch: Vec::with_capacity(2048),
        pcm_scratch: Vec::with_capacity(2048),
        audio_out: Vec::with_capacity(2048),
        main_cyc_frac: 0.0,
        sound_cyc_frac: 0.0,
        ym_sample_frac: 0.0,
        pcm_sample_frac: 0.0,
        audio_out_frac: 0.0,
        dma_irq_armed: false,
    }))
}

fn configure_k056832(k: &mut K056832) {
    // Xexex relative plane offsets: -2, 2, 4, 6 with Y offset 16.
    k.set_layer_offs(0, -2, 16);
    k.set_layer_offs(1, 2, 16);
    k.set_layer_offs(2, 4, 16);
    k.set_layer_offs(3, 6, 16);
}

struct XexexMainBus {
    main_rom: Vec<u8>,
    tile_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    k053250_rom: Vec<u8>,
    work_ram: Vec<u8>,
    spriteram: Vec<u16>,
    k056832: K056832,
    k053246: K053247,
    k053250: K053250,
    k053251: K053251,
    k053252: K053252,
    k054338: K054338,
    k054321: K054321,
    palette: KonamiPalette,
    eeprom: Er5911,
    cur_control2: u16,
    cur_alpha: bool,
    irq_pending: u8,
    sound_irq_assert: bool,
    current_scanline: usize,
    frame_number: u64,
    k053250_dma_frame: u64,
    p1_port: u16,
    p2_port: u16,
    sys_port: u16,
    test_pressed: bool,
}

impl XexexMainBus {
    fn parse_control2(&mut self) {
        let di = (self.cur_control2 & 0x0001) != 0;
        let cs = (self.cur_control2 & 0x0002) != 0;
        let clk = (self.cur_control2 & 0x0004) != 0;
        self.eeprom.write_lines(cs, clk, di);
        self.k053246.set_objcha((self.cur_control2 & 0x0100) != 0);
        self.cur_alpha = (self.cur_control2 & 0x0200) == 0;
    }

    fn k053250_dma(&mut self) {
        if self.k053250_dma_frame == self.frame_number {
            return;
        }
        self.k053250_dma_frame = self.frame_number;
        let dst_base = if self.k053250.page != 0 { 0x2800 } else { 0x2000 };
        self.k053250.ram.copy_within(0..0x800, dst_base);
        self.k053250.page ^= 1;
    }

    fn object_dma(&mut self) {
        let mut dst = 0usize;
        let mut src = 0usize;
        let mut num_inactive = 256usize;
        for _ in 0..256 {
            if (self.spriteram[src] & 0x8000) != 0 {
                self.k053246.ram[dst] = self.spriteram[src];
                self.k053246.ram[dst + 1] = self.spriteram[src + 0x2];
                self.k053246.ram[dst + 2] = self.spriteram[src + 0x4];
                self.k053246.ram[dst + 3] = self.spriteram[src + 0x6];
                self.k053246.ram[dst + 4] = self.spriteram[src + 0x8];
                self.k053246.ram[dst + 5] = self.spriteram[src + 0xA];
                self.k053246.ram[dst + 6] = self.spriteram[src + 0xC];
                self.k053246.ram[dst + 7] = self.spriteram[src + 0xE];
                dst += 8;
                num_inactive -= 1;
            }
            src += 0x40;
        }
        while num_inactive > 0 {
            self.k053246.ram[dst] = 0;
            dst += 8;
            num_inactive -= 1;
        }
    }

    fn read_eeprom_port(&self) -> u16 {
        let mut v = 0u16;
        if self.eeprom.do_read() {
            v |= 0x0001;
        }
        if self.eeprom.ready_read() {
            v |= 0x0002;
        }
        if !self.test_pressed {
            v |= 0x0008;
        }
        v
    }

    fn read_word_internal(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x00_0000..=0x07_FFFE | 0x10_0000..=0x17_FFFE => {
                let idx = a as usize;
                if idx + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[idx], self.main_rom[idx + 1]])
                } else {
                    0
                }
            }
            0x08_0000..=0x08_FFFE => {
                let idx = (a - 0x08_0000) as usize;
                u16::from_be_bytes([self.work_ram[idx], self.work_ram[idx + 1]])
            }
            0x09_0000..=0x09_7FFE => self.spriteram[((a - 0x09_0000) >> 1) as usize],
            0x09_8000..=0x09_FFFE => self.spriteram[((a - 0x09_8000) >> 1) as usize],
            0x0C_0000..=0x0C_003E => self.k056832.regs[(((a - 0x0C_0000) >> 1) as usize) & 0x1F],
            0x0C_2000..=0x0C_2006 => {
                let off = (a - 0x0C_2000) as usize;
                u16::from_be_bytes([
                    self.k053246.kx46_regs[off & 7],
                    self.k053246.kx46_regs[(off + 1) & 7],
                ])
            }
            0x0C_4000 => {
                let hi = self.k053246.k053246_r(0, &self.sprite_rom);
                let lo = self.k053246.k053246_r(1, &self.sprite_rom);
                u16::from_be_bytes([hi, lo])
            }
            0x0C_6000..=0x0C_7FFE => self.k053250.ram_r(((a - 0x0C_6000) >> 1) as usize),
            0x0C_8000..=0x0C_800E => {
                let idx = (((a - 0x0C_8000) >> 1) as usize) & 7;
                u16::from(self.k053250.regs[idx])
            }
            0x0C_A000..=0x0C_A01E => self.k054338.read_word(((a - 0x0C_A000) >> 1) as usize),
            0x0D_0000..=0x0D_001E => {
                let idx = ((a - 0x0D_0000) >> 1) as usize;
                u16::from(self.k053252.read(idx, self.current_scanline as i32))
            }
            0x0D_6000..=0x0D_601E => {
                let idx = ((a - 0x0D_6000) >> 1) as usize;
                u16::from(self.k054321.main_read(idx))
            }
            0x0D_8000..=0x0D_8006 => self.k056832.regsb[(((a - 0x0D_8000) >> 1) as usize) & 3],
            0x0D_A000 => self.p1_port,
            0x0D_A002 => self.p2_port,
            0x0D_C000 => self.sys_port,
            0x0D_C002 => self.read_eeprom_port(),
            0x0D_E000 => self.cur_control2,
            0x18_0000..=0x18_1FFE => self.k056832.ram_word_r(((a - 0x18_0000) >> 1) as usize),
            0x18_2000..=0x18_3FFE => self.k056832.ram_word_r(((a - 0x18_2000) >> 1) as usize),
            0x19_0000..=0x19_1FFE => {
                self.k056832.rom_word_r(((a - 0x19_0000) >> 1) as usize, &self.tile_rom)
            }
            0x1A_0000..=0x1A_1FFE => {
                if self.k053250_rom.is_empty() {
                    0
                } else {
                    let word_off = ((a - 0x1A_0000) >> 1) as usize;
                    let idx = 0x80000 * usize::from(self.k053250.regs[6])
                        + 0x800 * usize::from(self.k053250.regs[7])
                        + (word_off >> 1);
                    u16::from(self.k053250_rom[idx % self.k053250_rom.len()])
                }
            }
            0x1B_0000..=0x1B_1FFE => self.palette.read_u16(((a - 0x1B_0000) >> 1) as usize),
            _ => 0,
        }
    }

    fn write_word_masked(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x08_0000..=0x08_FFFE => {
                let idx = (a - 0x08_0000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.work_ram[idx] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.work_ram[idx + 1] = data as u8;
                }
            }
            0x09_0000..=0x09_7FFE => {
                let slot = &mut self.spriteram[((a - 0x09_0000) >> 1) as usize];
                *slot = (*slot & !mask) | (data & mask);
            }
            0x09_8000..=0x09_FFFE => {
                let slot = &mut self.spriteram[((a - 0x09_8000) >> 1) as usize];
                *slot = (*slot & !mask) | (data & mask);
            }
            0x0C_0000..=0x0C_003E => {
                self.k056832.word_w(((a - 0x0C_0000) >> 1) as usize, data, mask);
            }
            0x0C_2000..=0x0C_2006 => {
                let off = (a - 0x0C_2000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.k053246.k053246_w(off, (data >> 8) as u8);
                }
                if (mask & 0x00FF) != 0 {
                    self.k053246.k053246_w(off + 1, data as u8);
                }
            }
            0x0C_6000..=0x0C_7FFE => {
                self.k053250.ram_w(((a - 0x0C_6000) >> 1) as usize, data, mask);
            }
            0x0C_8000..=0x0C_800E => {
                if (mask & 0x00FF) != 0 {
                    let idx = (((a - 0x0C_8000) >> 1) as usize) & 7;
                    let byte = data as u8;
                    if idx == 4 && (byte & 0x02) == 0 && (self.k053250.regs[4] & 0x02) != 0 {
                        self.k053250_dma();
                    }
                    self.k053250.regs[idx] = byte;
                }
            }
            0x0C_A000..=0x0C_A01E => {
                self.k054338.write_word(((a - 0x0C_A000) >> 1) as usize, data, mask);
            }
            0x0C_C000..=0x0C_C01E => {
                if (mask & 0x00FF) != 0 {
                    self.k053251.write(((a - 0x0C_C000) >> 1) as usize, data as u8);
                }
            }
            0x0D_0000..=0x0D_001E => {
                if (mask & 0x00FF) != 0 {
                    self.k053252.write(((a - 0x0D_0000) >> 1) as usize, data as u8);
                }
            }
            0x0D_4000 => {
                self.sound_irq_assert = true;
            }
            0x0D_6000..=0x0D_601E => {
                if (mask & 0x00FF) != 0 {
                    self.k054321.main_write(((a - 0x0D_6000) >> 1) as usize, data as u8);
                }
            }
            0x0D_8000..=0x0D_8006 => {
                self.k056832.b_word_w(((a - 0x0D_8000) >> 1) as usize, data, mask);
            }
            0x0D_E000 => {
                self.cur_control2 = (self.cur_control2 & !mask) | (data & mask);
                self.parse_control2();
            }
            0x18_0000..=0x18_1FFE => {
                self.k056832.ram_word_w(((a - 0x18_0000) >> 1) as usize, data, mask);
            }
            0x18_2000..=0x18_3FFE => {
                self.k056832.ram_word_w(((a - 0x18_2000) >> 1) as usize, data, mask);
            }
            0x1B_0000..=0x1B_1FFE => {
                self.palette.write_u16(((a - 0x1B_0000) >> 1) as usize, data, mask);
            }
            _ => {}
        }
    }
}

impl M68kBus for XexexMainBus {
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
        matches!(addr & 0x00FF_FFFF, 0x00_0000..=0x09_FFFF | 0x10_0000..=0x17_FFFF)
    }
}

struct XexexSoundBus {
    sound_rom: Vec<u8>,
    pcm_rom: Vec<u8>,
    sound_ram: Vec<u8>,
    sound_bank: u8,
    ym2151: Ym2151,
    k054539: K054539Port,
    k054321_latches_in: [u8; 2],
    k054321_latch_out: u8,
    k054321_out_dirty: bool,
    irq_pending: bool,
}

impl Z80Bus for XexexSoundBus {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => {
                let idx = usize::from(address);
                self.sound_rom.get(idx).copied().unwrap_or(0)
            }
            0x8000..=0xBFFF => {
                if self.sound_rom.is_empty() {
                    0
                } else {
                    let bank = usize::from(self.sound_bank & 0x07);
                    let idx =
                        (bank * 0x4000 + usize::from(address - 0x8000)) % self.sound_rom.len();
                    self.sound_rom[idx]
                }
            }
            0xC000..=0xDFFF => self.sound_ram[usize::from(address - 0xC000)],
            0xE000..=0xE22F => self.k054539.read(address - 0xE000, &self.pcm_rom),
            0xEC00..=0xEC01 => self.ym2151.read_port((address & 1) as u8),
            0xF000..=0xF003 => match address & 3 {
                2 => self.k054321_latches_in[0],
                3 => self.k054321_latches_in[1],
                _ => 0,
            },
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xC000..=0xDFFF => self.sound_ram[usize::from(address - 0xC000)] = value,
            0xE000..=0xE22F => self.k054539.write(address - 0xE000, value, &self.pcm_rom),
            0xEC00..=0xEC01 => self.ym2151.write_port((address & 1) as u8, value),
            0xF000..=0xF003 => {
                if (address & 3) == 0 {
                    self.k054321_latch_out = value;
                    self.k054321_out_dirty = true;
                }
            }
            0xF800 => self.sound_bank = value & 0x07,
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

/// Konami `GX067` (*Xexex* / *Orius*) arcade board driver.
pub struct XexexDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: M68kCpu,
    sound_cpu: Z80Cpu,
    main_bus: XexexMainBus,
    sound_bus: XexexSoundBus,
    tile_gfx: GfxBank,
    sprite_gfx: GfxBank,
    k053250_unpacked: Vec<u8>,
    surface: KonamiSurface,
    mixer: AudioMixer,
    ym_scratch: Vec<i16>,
    pcm_scratch: Vec<i16>,
    audio_out: Vec<i16>,
    main_cyc_frac: f64,
    sound_cyc_frac: f64,
    ym_sample_frac: f64,
    pcm_sample_frac: f64,
    audio_out_frac: f64,
    dma_irq_armed: bool,
}

impl XexexDriver {
    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = konami16_player_byte(input.pads[0], false, true);
        let p2 = konami16_player_byte(input.pads[1], false, true);
        self.main_bus.p1_port = 0xFF00 | u16::from(p1);
        self.main_bus.p2_port = 0xFF00 | u16::from(p2);

        let mut sys = 0xFFFFu16;
        if input.pads[0].has(ArcadePad::COIN) {
            sys &= !0x0001;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            sys &= !0x0002;
        }
        if input.pads[0].has(ArcadePad::SERVICE) {
            sys &= !0x0010;
        }
        if input.pads[1].has(ArcadePad::SERVICE) {
            sys &= !0x0020;
        }
        self.main_bus.sys_port = sys;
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
        let k51 = &self.main_bus.k053251;
        let sprite_colorbase = k51.get_palette_index(K053251::CI0);
        let bg_colorbase = k51.get_palette_index(K053251::CI1);
        let layer_colorbase = [
            0x70usize,
            k51.get_palette_index(K053251::CI2),
            k51.get_palette_index(K053251::CI3),
            k51.get_palette_index(K053251::CI4),
        ];

        let mut layer = [1i32, 2, 3, -1];
        let mut layerpri = [
            i32::from(k51.get_priority(K053251::CI2)),
            i32::from(k51.get_priority(K053251::CI3)),
            i32::from(k51.get_priority(K053251::CI4)),
            i32::from(k51.get_priority(K053251::CI1)),
        ];
        konami_sortlayers4(&mut layer, &mut layerpri);

        self.main_bus.k054338.update_shadows(&mut self.main_bus.palette);
        self.surface.clear(self.main_bus.k054338.solid_bg_rgba());

        let tile_cb = |l: usize,
                       raw_code: usize,
                       raw_color: usize,
                       fx: bool,
                       fy: bool,
                       _attr: u16|
         -> K056832Tile {
            K056832Tile {
                code: raw_code,
                color: layer_colorbase[l] | ((raw_color >> 2) & 0x0F),
                flip_x: fx,
                flip_y: fy,
                category: (raw_color & 1) as u8,
            }
        };

        for (plane, &l) in layer.iter().enumerate() {
            let prio_val = 1u8 << plane;
            if l < 0 {
                draw_k053250(
                    &self.main_bus.k053250,
                    &self.k053250_unpacked,
                    &mut self.surface,
                    &self.main_bus.palette,
                    bg_colorbase,
                    prio_val,
                );
            } else {
                let lu = l as usize;
                let cat = if self.main_bus.cur_alpha && lu == 1 { Some(0) } else { None };
                self.main_bus.k056832.draw_layer(
                    &mut self.surface,
                    lu,
                    &self.tile_gfx,
                    &self.main_bus.palette,
                    false,
                    cat,
                    prio_val,
                    0xFF,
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
                let prio_mask = if pri <= layerpri[3] {
                    0
                } else if pri <= layerpri[2] {
                    0xFF00
                } else if pri <= layerpri[1] {
                    0xFF00 | 0xF0F0
                } else if pri <= layerpri[0] {
                    0xFF00 | 0xF0F0 | 0xCCCC
                } else {
                    0xFF00 | 0xF0F0 | 0xCCCC | 0xAAAA
                };
                let color = sprite_colorbase | usize::from(w6 & 0x001F);
                let shadow_preset = ((w6 >> 10) & 3) as u8;
                K053247Sprite::normal(raw_code, color, prio_mask, shadow_preset)
            },
        );

        if self.main_bus.cur_alpha {
            let (alpha, additive) = self.main_bus.k054338.alpha_params(1);
            if alpha > 0 {
                draw_k056832_layer_alpha(
                    &self.main_bus.k056832,
                    &mut self.surface,
                    1,
                    &self.tile_gfx,
                    &self.main_bus.palette,
                    alpha,
                    additive,
                    Some(1),
                    0,
                    0xFF,
                    tile_cb,
                );
            }
        }

        // Layer 0 (status / HUD) drawn on top.
        self.main_bus.k056832.draw_layer(
            &mut self.surface,
            0,
            &self.tile_gfx,
            &self.main_bus.palette,
            false,
            None,
            0,
            0xFF,
            tile_cb,
        );
    }
}

/// Faithful Konami `K053250` LVC scanline/column renderer matching MAME `k053250.cpp`.
fn draw_k053250(
    chip: &K053250,
    unpacked_rom: &[u8],
    surface: &mut KonamiSurface,
    palette: &KonamiPalette,
    colorbase: usize,
    prio_val: u8,
) {
    if unpacked_rom.is_empty() {
        return;
    }
    let rom_len = unpacked_rom.len();
    let buf_base = if chip.page != 0 { 0x2800 } else { 0x2000 };
    let line_ram = &chip.ram[buf_base..buf_base + 0x800];

    let map_scrollx = i32::from(i16::from_be_bytes([chip.regs[0], chip.regs[1]])) - chip.offx;
    let map_scrolly = i32::from(i16::from_be_bytes([chip.regs[2], chip.regs[3]])) - chip.offy;
    let ctrl = chip.regs[4];

    let swap_xy = (ctrl & 0x01) == 0;
    let flip_x = (ctrl & 0x08) != 0;
    let flip_y = (ctrl & 0x10) != 0;

    let (src_wrapmask, mut src_clipmask, dst_height, wrap500) = match ctrl >> 5 {
        0 => (0xFFi32, 0xFFi32, 0x100i32, false),
        1 => (0x1FF, 0x1FF, 0x200, false),
        4 => (0xFF, 0xFF, 0x200, true),
        _ => (0x3FF, 0x3FF, 0x200, false),
    };
    if (ctrl & 0x04) != 0 {
        src_clipmask = 0;
    }

    let min_x = surface.origin_x;
    let max_x = surface.origin_x + (surface.width as i32) - 1;
    let min_y = surface.origin_y;
    let max_y = surface.origin_y + (surface.height as i32) - 1;

    let (line_start, line_end, mut linedata_offs, linedata_adv, scroll_corr, dst_wrapmask, passes) =
        if !swap_xy {
            let sc = if flip_x { -map_scrollx } else { map_scrollx };
            let (adv, offs) =
                if flip_y { (-4i32, map_scrolly + max_y) } else { (4i32, map_scrolly) };
            (min_y, max_y, offs, adv, sc, !0i32, 1usize)
        } else {
            let mut sc = map_scrolly;
            let mut offs = map_scrollx;
            if flip_y {
                sc = 0x100 - sc - 2;
                offs -= 5;
            }
            let adv = if flip_x {
                offs += max_x;
                -4i32
            } else {
                4i32
            };
            if src_clipmask != 0 {
                (min_x, max_x, offs, adv, sc, dst_height - 1, 2usize)
            } else {
                (min_x, max_x, offs, adv, sc, !0i32, 1usize)
            }
        };

    linedata_offs = ((linedata_offs * 4) & 0x7FF) + line_start * linedata_adv;

    let (dst_min, dst_max, flip_axis) =
        if !swap_xy { (min_x, max_x, flip_x) } else { (min_y, max_y, flip_y) };

    for line_pos in line_start..=line_end {
        let entry = (linedata_offs & 0x7FF) as usize;
        linedata_offs = linedata_offs.wrapping_add(linedata_adv);

        let color = line_ram[entry];
        if color == 0xFFFF {
            continue;
        }
        let offset = usize::from(line_ram[entry + 1]);
        if (color & 0xFF) == 0 && offset == 0 {
            continue;
        }
        let zoom = i32::from(line_ram[entry + 2]);
        let mut scroll = i32::from(line_ram[entry + 3] as i16);
        if wrap500 && scroll >= 0x500 {
            scroll -= 0x800;
        }
        scroll = scroll.wrapping_add(scroll_corr) & dst_wrapmask;

        let pal_base = (colorbase + usize::from(color & 0x1F)) * 16;
        let src_base = if rom_len.is_power_of_two() {
            (offset << 8) & (rom_len - 1)
        } else {
            (offset << 8) % rom_len
        };

        for _ in 0..passes {
            draw_k053250_line(
                surface,
                palette,
                unpacked_rom,
                src_base,
                pal_base,
                line_pos,
                dst_min,
                dst_max,
                scroll,
                zoom,
                src_clipmask,
                src_wrapmask,
                swap_xy,
                flip_axis,
                prio_val,
            );
            scroll -= dst_height;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_k053250_line(
    surface: &mut KonamiSurface,
    palette: &KonamiPalette,
    unpacked_rom: &[u8],
    src_base: usize,
    pal_base: usize,
    line_pos: i32,
    dst_min: i32,
    dst_max: i32,
    scroll: i32,
    zoom: i32,
    src_clipmask: i32,
    src_wrapmask: i32,
    swap_xy: bool,
    flip_axis: bool,
    prio_val: u8,
) {
    const FP: i32 = 16;
    const FP_HALF: i64 = 1 << (FP - 1);

    let (mut dst_start, mut dst_length, mut src_fx, mut src_fdx, effective_wrap);
    if src_clipmask != 0 {
        dst_start = -scroll;
        if dst_start > dst_max {
            return;
        }
        dst_length = src_clipmask + 1;
        if zoom != 0 {
            dst_length = (dst_length << 6) / zoom;
        }
        let mut end_pixel = dst_start + dst_length - 1;
        if end_pixel < dst_min {
            return;
        }
        end_pixel -= dst_max;
        if end_pixel > 0 {
            dst_length -= end_pixel;
        }
        if dst_length <= 0 {
            return;
        }
        src_fdx = i64::from(zoom) << (FP - 6);
        let head = dst_min - dst_start;
        if head > 0 {
            dst_length -= head;
            dst_start = dst_min;
            src_fx = i64::from(head) * src_fdx + FP_HALF;
        } else {
            src_fx = FP_HALF;
        }
        if flip_axis {
            dst_start = dst_max + dst_min - dst_start - (dst_length - 1);
            src_fx += i64::from(dst_length - 1) * src_fdx - 1;
            src_fdx = -src_fdx;
        }
        effective_wrap = usize::MAX;
    } else {
        dst_start = dst_min;
        dst_length = dst_max - dst_min + 1;
        src_fdx = i64::from(zoom) << (FP - 6);
        if !flip_axis {
            src_fx = i64::from(scroll + dst_min) * src_fdx + FP_HALF;
        } else {
            src_fx = i64::from(scroll + dst_max) * src_fdx + FP_HALF - 1;
            src_fdx = -src_fdx;
        }
        effective_wrap = src_wrapmask as usize;
    }

    let rom_len = unpacked_rom.len();
    let rom_pow2 = rom_len.is_power_of_two();
    let rom_mask = rom_len - 1;
    let surf_w = surface.width as i32;
    let surf_h = surface.height as i32;
    let surf_wu = surface.width as usize;
    let ox = surface.origin_x;
    let oy = surface.origin_y;
    let pal_rgba = palette.rgba.as_slice();
    let pal_len = pal_rgba.len();
    let pal_pow2 = pal_len > 0 && pal_len.is_power_of_two();
    let pal_mask = pal_len.wrapping_sub(1);
    let (fb_pixels, _) = surface.fb.rgba_mut().as_chunks_mut::<4>();
    let prio_buf = &mut surface.prio;

    if !swap_xy {
        let sy = line_pos - oy;
        if sy < 0 || sy >= surf_h {
            return;
        }
        let step0 = (ox - dst_start).clamp(0, dst_length);
        let step1 = (ox + surf_w - dst_start).clamp(0, dst_length);
        if step0 >= step1 {
            return;
        }
        src_fx += i64::from(step0) * src_fdx;
        let sx0 = (dst_start + step0 - ox) as usize;
        let count = (step1 - step0) as usize;
        let row_off = (sy as usize) * surf_wu + sx0;
        let dst_rgba = &mut fb_pixels[row_off..row_off + count];
        let dst_prio = &mut prio_buf[row_off..row_off + count];

        if rom_pow2 && pal_pow2 {
            for k in 0..count {
                let src_off = ((src_fx >> FP) as usize) & effective_wrap;
                src_fx += src_fdx;
                let pen = unpacked_rom[(src_base + src_off) & rom_mask];
                if pen != 0 {
                    dst_rgba[k] = pal_rgba[(pal_base + usize::from(pen)) & pal_mask];
                    dst_prio[k] |= prio_val;
                }
            }
        } else {
            for k in 0..count {
                let src_off = ((src_fx >> FP) as usize) & effective_wrap;
                src_fx += src_fdx;
                let r_idx = if rom_pow2 {
                    (src_base + src_off) & rom_mask
                } else {
                    (src_base + src_off) % rom_len
                };
                let pen = unpacked_rom[r_idx];
                if pen != 0 {
                    dst_rgba[k] = palette.get(pal_base + usize::from(pen));
                    dst_prio[k] |= prio_val;
                }
            }
        }
    } else {
        let sx = line_pos - ox;
        if sx < 0 || sx >= surf_w {
            return;
        }
        let step0 = (oy - dst_start).clamp(0, dst_length);
        let step1 = (oy + surf_h - dst_start).clamp(0, dst_length);
        if step0 >= step1 {
            return;
        }
        src_fx += i64::from(step0) * src_fdx;
        let sy0 = (dst_start + step0 - oy) as usize;
        let count = (step1 - step0) as usize;
        let mut idx = sy0 * surf_wu + (sx as usize);

        if rom_pow2 && pal_pow2 {
            for _ in 0..count {
                let src_off = ((src_fx >> FP) as usize) & effective_wrap;
                src_fx += src_fdx;
                let pen = unpacked_rom[(src_base + src_off) & rom_mask];
                if pen != 0 {
                    fb_pixels[idx] = pal_rgba[(pal_base + usize::from(pen)) & pal_mask];
                    prio_buf[idx] |= prio_val;
                }
                idx += surf_wu;
            }
        } else {
            for _ in 0..count {
                let src_off = ((src_fx >> FP) as usize) & effective_wrap;
                src_fx += src_fdx;
                let r_idx = if rom_pow2 {
                    (src_base + src_off) & rom_mask
                } else {
                    (src_base + src_off) % rom_len
                };
                let pen = unpacked_rom[r_idx];
                if pen != 0 {
                    fb_pixels[idx] = palette.get(pal_base + usize::from(pen));
                    prio_buf[idx] |= prio_val;
                }
                idx += surf_wu;
            }
        }
    }
}

impl ArcadeDriver for XexexDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX067: M68000 @ 16 MHz, Z80 @ 8 MHz, K056832, K053246/47, K053250, K053251/52, K054338, YM2151, K054539"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let speed_scale = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let main_per_line = (M68K_CLOCK_HZ * speed_scale) / (REFRESH_HZ * TOTAL_SCANLINES as f64);
        let sound_per_line = Z80_CLOCK_HZ / (REFRESH_HZ * TOTAL_SCANLINES as f64);
        let ym_per_line = YM2151_RATE / (REFRESH_HZ * TOTAL_SCANLINES as f64);
        let pcm_per_line = K054539_RATE / (REFRESH_HZ * TOTAL_SCANLINES as f64);

        if render_audio {
            self.ym_scratch.clear();
            self.pcm_scratch.clear();
        }

        for scanline in 0..TOTAL_SCANLINES {
            self.main_bus.current_scanline = scanline;

            if scanline == 0 && (self.main_bus.cur_control2 & 0x0020) != 0 {
                self.main_bus.irq_pending |= 1 << 6;
                self.main_cpu.invalidate_irq_cache();
            }

            if scanline == VBLANK_SCANLINE {
                if self.main_bus.k053246.is_irq_enabled() {
                    self.main_bus.object_dma();
                    self.dma_irq_armed = true;
                }
                if (self.main_bus.cur_control2 & 0x0800) != 0 {
                    self.main_bus.irq_pending |= 1 << 4;
                    self.main_cpu.invalidate_irq_cache();
                }
            }

            if scanline == DMA_END_SCANLINE && self.dma_irq_armed {
                self.dma_irq_armed = false;
                if (self.main_bus.cur_control2 & 0x0040) != 0 {
                    self.main_bus.irq_pending |= 1 << 5;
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

            self.sound_cyc_frac += sound_per_line;
            let sound_run = self.sound_cyc_frac.floor() as u64;
            self.sound_cyc_frac -= sound_run as f64;
            if sound_run > 0 {
                let target = self.sound_cpu.cycles().wrapping_add(sound_run);
                self.sound_cpu.run(&mut self.sound_bus, target);
            }

            self.sync_sound_comm();

            // Step YM2151 and K054539 per scanline for accurate timer/register sync.
            self.ym_sample_frac += ym_per_line;
            let ym_n = self.ym_sample_frac.floor() as usize;
            self.ym_sample_frac -= ym_n as f64;
            for _ in 0..ym_n {
                let (l, r) = self.sound_bus.ym2151.step_sample();
                if render_audio {
                    self.ym_scratch.push(l);
                    self.ym_scratch.push(r);
                }
            }

            self.pcm_sample_frac += pcm_per_line;
            let pcm_n = self.pcm_sample_frac.floor() as usize;
            self.pcm_sample_frac -= pcm_n as f64;
            for _ in 0..pcm_n {
                let (l, r) = self.sound_bus.k054539.step_sample_stereo(&self.sound_bus.pcm_rom);
                if render_audio {
                    self.pcm_scratch.push(l);
                    self.pcm_scratch.push(r);
                }
            }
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
                for pair in self.ym_scratch.as_chunks_mut::<2>().0 {
                    pair[0] = ((i32::from(pair[0]) * gl) >> 8).clamp(-32768, 32767) as i16;
                    pair[1] = ((i32::from(pair[1]) * gr) >> 8).clamp(-32768, 32767) as i16;
                }
                for pair in self.pcm_scratch.as_chunks_mut::<2>().0 {
                    pair[0] = ((i32::from(pair[0]) * gl) >> 8).clamp(-32768, 32767) as i16;
                    pair[1] = ((i32::from(pair[1]) * gr) >> 8).clamp(-32768, 32767) as i16;
                }
            }
            self.mixer.begin_frame(out_frames);
            // Both outputs of both chips go to both speakers, the FM through a gain that the
            // K054539 sets, 1.29 times 0.71 in the middle.
            self.mixer.mix_resampled_sum(&self.ym_scratch, route(0.20 * 0.91, YM2151));
            self.mixer.mix_resampled_sum(&self.pcm_scratch, route(0.40, K054539));
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }

        self.main_bus.frame_number = self.main_bus.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main_bus.work_ram.fill(0);
        self.main_bus.spriteram.fill(0);
        self.main_bus.k056832.reset();
        configure_k056832(&mut self.main_bus.k056832);
        self.main_bus.k053246.reset();
        self.main_bus.k053250.reset();
        self.main_bus.k053251.reset();
        self.main_bus.k053252.reset();
        self.main_bus.k054338.reset();
        self.main_bus.k054321.reset();
        self.main_bus.palette.reset();
        self.main_bus.eeprom.reset_bus();
        self.main_bus.cur_control2 = 0;
        self.main_bus.cur_alpha = true;
        self.main_bus.irq_pending = 0;
        self.main_bus.sound_irq_assert = false;
        self.main_bus.current_scanline = 0;
        self.main_bus.frame_number = 0;
        self.main_bus.k053250_dma_frame = u64::MAX;

        self.sound_bus.sound_ram.fill(0);
        self.sound_bus.sound_bank = 0;
        self.sound_bus.ym2151.reset();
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
        self.ym_sample_frac = 0.0;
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
        900
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"XEXX", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.main_bus.work_ram);
            state_u16_slice(io, &mut self.main_bus.spriteram);
            self.main_bus.k056832.state(io);
            self.main_bus.k053246.state(io);
            self.main_bus.k053250.state(io);
            self.main_bus.k053251.state(io);
            self.main_bus.k053252.state(io);
            self.main_bus.k054338.state(io);
            self.main_bus.k054321.state(io);
            self.main_bus.palette.state(io);
            self.main_bus.eeprom.state(io);
            self.main_bus.cur_control2.state(io);
            self.main_bus.cur_alpha.state(io);
            self.main_bus.irq_pending.state(io);
            self.main_bus.sound_irq_assert.state(io);
            self.main_bus.frame_number.state(io);
            self.main_bus.k053250_dma_frame.state(io);

            io.bytes(&mut self.sound_bus.sound_ram);
            self.sound_bus.sound_bank.state(io);
            self.sound_bus.ym2151.state(io);
            self.sound_bus.k054539.state(io);
            io.bytes(&mut self.sound_bus.k054321_latches_in);
            self.sound_bus.k054321_latch_out.state(io);
            self.sound_bus.k054321_out_dirty.state(io);
            self.sound_bus.irq_pending.state(io);

            self.mixer.state(io);
            self.main_cyc_frac.state(io);
            self.sound_cyc_frac.state(io);
            self.ym_sample_frac.state(io);
            self.pcm_sample_frac.state(io);
            self.audio_out_frac.state(io);
            self.dma_irq_armed.state(io);

            if io.loading() {
                configure_k056832(&mut self.main_bus.k056832);
                self.main_bus.parse_control2();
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
    fn xexex_object_dma_copies_scattered_entries_and_clears_tail() {
        let mut bus = XexexMainBus {
            main_rom: vec![0; 0x100],
            tile_rom: vec![0; 0x2000],
            sprite_rom: vec![0; 0x1000],
            k053250_rom: vec![0; 0x1000],
            work_ram: vec![0; WORK_RAM_SIZE],
            spriteram: vec![0; SPRITE_RAM_WORDS],
            k056832: K056832::new(0x2000),
            k053246: K053247::new(4, -48, 32),
            k053250: K053250::new(&[], -5, -16),
            k053251: K053251::new(),
            k053252: K053252::new(),
            k054338: K054338::new(),
            k054321: K054321::new(),
            palette: KonamiPalette::new(2048, KonamiPalFormat::Rgb888WordPair),
            eeprom: Er5911::new(),
            cur_control2: 0,
            cur_alpha: true,
            irq_pending: 0,
            sound_irq_assert: false,
            current_scanline: 0,
            frame_number: 0,
            k053250_dma_frame: u64::MAX,
            p1_port: 0xFFFF,
            p2_port: 0xFFFF,
            sys_port: 0xFFFF,
            test_pressed: false,
        };

        // Entry 1 (at word 0x40) active with scattered stride-2 words.
        for i in 0..8 {
            bus.spriteram[0x40 + i * 2] = 0x8000 | (i as u16 + 1);
        }
        // Pre-fill dst[8] to verify trailing inactive entry is cleared.
        bus.k053246.ram[8] = 0xFFFF;

        bus.object_dma();

        for (i, &word) in bus.k053246.ram.iter().enumerate().take(8) {
            assert_eq!(word, 0x8000 | (i as u16 + 1));
        }
        assert_eq!(bus.k053246.ram[8], 0);
    }

    #[test]
    fn xexex_k053250_dma_and_rom_readback_match_hardware() {
        let mut rom = vec![0u8; 0x80000];
        rom[0x1805] = 0x5A; // bank7 = 3 (0x1800) + word_off/2 = 5
        let mut bus = XexexMainBus {
            main_rom: vec![0; 0x100],
            tile_rom: vec![0; 0x2000],
            sprite_rom: vec![0; 0x1000],
            k053250_rom: rom.clone(),
            work_ram: vec![0; WORK_RAM_SIZE],
            spriteram: vec![0; SPRITE_RAM_WORDS],
            k056832: K056832::new(0x2000),
            k053246: K053247::new(4, -48, 32),
            k053250: K053250::new(&rom, -5, -16),
            k053251: K053251::new(),
            k053252: K053252::new(),
            k054338: K054338::new(),
            k054321: K054321::new(),
            palette: KonamiPalette::new(2048, KonamiPalFormat::Rgb888WordPair),
            eeprom: Er5911::new(),
            cur_control2: 0,
            cur_alpha: true,
            irq_pending: 0,
            sound_irq_assert: false,
            current_scanline: 0,
            frame_number: 1,
            k053250_dma_frame: u64::MAX,
            p1_port: 0xFFFF,
            p2_port: 0xFFFF,
            sys_port: 0xFFFF,
            test_pressed: false,
        };

        // Select ROM bank reg6=0, reg7=3 and read word_off=10 (byte 0x1A0014 -> word_off/2 = 5).
        bus.write_word_masked(0x0C_800C, 0x0000, 0xFFFF);
        bus.write_word_masked(0x0C_800E, 0x0003, 0xFFFF);
        assert_eq!(bus.read_word_internal(0x1A_0014), 0x005A);

        // Write RAM word 0, raise reg4 bit 1 then clear bit 1 to trigger LVC DMA.
        bus.write_word_masked(0x0C_6000, 0x1234, 0xFFFF);
        bus.write_word_masked(0x0C_8008, 0x0002, 0xFFFF);
        assert_eq!(bus.k053250.page, 0);
        bus.write_word_masked(0x0C_8008, 0x0000, 0xFFFF);
        assert_eq!(bus.k053250.page, 1);
        assert_eq!(bus.k053250.ram[0x2000], 0x1234);
    }
}
