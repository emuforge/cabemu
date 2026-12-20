//! Konami `GX068` (`asterix.cpp`) arcade board driver:
//! *Asterix* (1992).
//!
//! Hardware summary (derived from audited MAME `mame0289` `src/mame/konami/asterix.cpp`, `BSD-3-Clause`):
//! - Main CPU: Motorola 68000 @ 12 MHz (`24 MHz / 2`).
//! - Sound CPU: Zilog Z80 @ 6 MHz (`24 MHz / 4`) with K053260 `SH1` NMI latch/arm at `0xFC00`.
//! - Audio: Yamaha YM2151 @ 4 MHz + Konami K053260 @ 4 MHz (4-channel PCM/KADPCM, 31.25 kHz native).
//! - Video: `288 x 224` @ 59.6374 Hz (`6 MHz / (384 * 262)`, `origin = (16, 16)`),
//!   2048-entry `Xbgr555Be` palette with shadow support, Konami K054156/K054157 (`K056832` 4bpp,
//!   half-word VRAM + tile bank lookup + first-owner page association), K053244/K053245 128-sprite
//!   generator with 4 x 4096 sprite banks, and K053251 priority encoder.
//! - Protection & NVRAM: Custom word-copy protection at `0x380800..=0x380803` and
//!   ER5911 128-byte Microwire serial EEPROM.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{K053260, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_konami_snd::K053260;
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{Er5911, konami_sortlayers3, konami16_player_byte};
use crate::konami::chips::k053244::K053244Sprite;
use crate::konami::chips::k056832::K056832Tile;
use crate::konami::chips::{
    GfxBank, K053244, K053251, K056832, K056832Bpp, KonamiPalFormat, KonamiPalette, KonamiSurface,
    state_u16_slice,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Konami `GX068` (*Asterix*).
pub const DRIVER_ID: &str = "konami_asterix";

const SCREEN_W: u32 = 288;
const SCREEN_H: u32 = 224;
const ORIGIN_X: i32 = 16;
const ORIGIN_Y: i32 = 16;

const M68K_CLOCK_HZ: f64 = 12_000_000.0;
const Z80_CLOCK_HZ: f64 = 6_000_000.0;
const YM2151_CLOCK_HZ: f64 = 4_000_000.0;
const K053260_CLOCK_HZ: u32 = 4_000_000;
const YM2151_RATE: f64 = YM2151_CLOCK_HZ / 64.0;
const K053260_RATE: f64 = (K053260_CLOCK_HZ as f64) / 128.0;
const REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 262.0); // 59.6374... Hz
const TOTAL_SCANLINES: usize = 262;
const VBLANK_SCANLINE: usize = 240;

/// K053260 SH1 output asserts every 64 K053260 clocks (4 MHz / 64 = 62.5 kHz -> 96 Z80 cycles at 6 MHz).
const SH1_Z80_PERIOD: u64 = 96;

const WORK_RAM_SIZE: usize = 0x8000;
const EXTRA_RAM_SIZE: usize = 0x0800;
const SOUND_RAM_SIZE: usize = 0x0800;

/// Creates a new Konami `GX068` (*Asterix*) arcade driver instance.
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
    let sprite_rom = rom_set.require_region("k053244")?.to_vec();
    let pcm_rom = rom_set.require_region("k053260")?.to_vec();

    let tile_gfx = GfxBank::decode_k056832(&tile_rom, K056832Bpp::Bpp4);
    let sprite_gfx = GfxBank::decode_k051960_or_244(&sprite_rom, true);

    let mut k056832 = K056832::new(tile_rom.len());
    k056832.set_tile_bank(0);
    apply_asterix_page_owner(&mut k056832);
    let k053244 = K053244::new(-3, -1);

    let mut eeprom = Er5911::new();
    if let Some(ee_bytes) = rom_set.region("eeprom")
        && ee_bytes.iter().any(|&b| b != 0)
    {
        eeprom.load(ee_bytes);
    }

    let mut main_bus = AsterixMainBus {
        main_rom,
        tile_rom,
        sprite_rom,
        work_ram: vec![0; WORK_RAM_SIZE],
        extra_ram: vec![0; EXTRA_RAM_SIZE],
        k056832,
        k053244,
        k053251: K053251::new(),
        palette: KonamiPalette::new(2048, KonamiPalFormat::Xbgr555Be),
        eeprom,
        spritebank: 0,
        spritebanks: [0; 4],
        prot: [0; 2],
        k053260_to_sub: [0; 2],
        k053260_to_sub_dirty: [false; 2],
        k053260_from_sub: [0; 2],
        irq_pending: 0,
        sound_irq_assert: false,
        in0_port: 0xFFFF,
        p2_byte: 0xFF,
        test_pressed: false,
    };

    let sound_bus = AsterixSoundBus {
        sound_rom,
        pcm_rom,
        sound_ram: vec![0; SOUND_RAM_SIZE],
        ym2151: Ym2151::new(),
        k053260: K053260::with_clock(K053260_CLOCK_HZ),
        irq_pending: false,
        // Z80 /NMI goes low at the same time as /RESET (no edge until armed via 0xFC00).
        nmi_line: true,
        nmi_unblock_cycle: 0,
    };

    let mut main_cpu = M68kCpu::new();
    main_cpu.reset(&mut main_bus);
    let mut sound_cpu = crate::z80::power_on();
    sound_cpu.reset();

    Ok(Box::new(AsterixDriver {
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
        ym_scratch: Vec::with_capacity(2048),
        pcm_scratch: Vec::with_capacity(1024),
        audio_out: Vec::with_capacity(2048),
        main_cyc_frac: 0.0,
        sound_cyc_frac: 0.0,
        ym_sample_frac: 0.0,
        pcm_sample_frac: 0.0,
        audio_out_frac: 0.0,
    }))
}

/// Applies Asterix's `K056832` first-owner page association rule (`m_djmain_hack == 1` in MAME).
fn apply_asterix_page_owner(k: &mut K056832) {
    k.page_owner = [-1; 16];
    for layer in 0..4 {
        let rs = k.layer_y[layer];
        let cs = k.layer_x[layer];
        let rspan = k.layer_h[layer] + 1;
        let cspan = k.layer_w[layer] + 1;
        let owner = if k.layer_assoc { layer as i8 } else { k.active_layer as i8 };
        for r in 0..rspan {
            for c in 0..cspan {
                let page = (((rs + r) & 3) << 2) | ((cs + c) & 3);
                if k.page_owner[page] == -1 {
                    k.page_owner[page] = owner;
                }
            }
        }
    }
}

struct AsterixMainBus {
    main_rom: Vec<u8>,
    tile_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    work_ram: Vec<u8>,
    extra_ram: Vec<u8>,
    k056832: K056832,
    k053244: K053244,
    k053251: K053251,
    palette: KonamiPalette,
    eeprom: Er5911,
    spritebank: u16,
    spritebanks: [usize; 4],
    prot: [u16; 2],
    k053260_to_sub: [u8; 2],
    k053260_to_sub_dirty: [bool; 2],
    k053260_from_sub: [u8; 2],
    irq_pending: u8,
    sound_irq_assert: bool,
    in0_port: u16,
    p2_byte: u8,
    test_pressed: bool,
}

impl AsterixMainBus {
    fn reset_spritebank(&mut self) {
        self.k053244.set_rombank(usize::from(self.spritebank & 7));
        let sb = usize::from(self.spritebank);
        self.spritebanks[0] = (sb << 12) & 0x7000;
        self.spritebanks[1] = (sb << 9) & 0x7000;
        self.spritebanks[2] = (sb << 6) & 0x7000;
        self.spritebanks[3] = (sb << 3) & 0x7000;
    }

    fn read_in1_port(&self) -> u16 {
        let mut hi = 0u8;
        if self.eeprom.do_read() {
            hi |= 0x01;
        }
        if self.eeprom.ready_read() {
            hi |= 0x02;
        }
        if !self.test_pressed {
            hi |= 0x04;
        }
        (u16::from(hi) << 8) | u16::from(self.p2_byte)
    }

    fn run_protection_cmd(&mut self) {
        let cmd = (u32::from(self.prot[0]) << 16) | u32::from(self.prot[1]);
        if (cmd >> 24) == 0x64 {
            let base = cmd & 0x00FF_FFFE;
            let param1 = (u32::from(self.read_word_internal(base)) << 16)
                | u32::from(self.read_word_internal(base.wrapping_add(2)));
            let param2 = (u32::from(self.read_word_internal(base.wrapping_add(4))) << 16)
                | u32::from(self.read_word_internal(base.wrapping_add(6)));

            if (param1 >> 24) == 0x22 {
                let count = ((param2 >> 24) & 0xFF) as usize;
                let mut src = param1 & 0x00FF_FFFE;
                let mut dst = param2 & 0x00FF_FFFE;
                for _ in 0..=count {
                    let word = self.read_word_internal(src);
                    self.write_word_masked(dst, word, 0xFFFF);
                    src = src.wrapping_add(2) & 0x00FF_FFFE;
                    dst = dst.wrapping_add(2) & 0x00FF_FFFE;
                }
            }
        }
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
            0x10_0000..=0x10_7FFE => {
                let idx = (a - 0x10_0000) as usize;
                u16::from_be_bytes([self.work_ram[idx], self.work_ram[idx + 1]])
            }
            0x18_0000..=0x18_07FE => self.k053244.ram_word_r(((a - 0x18_0000) >> 1) as usize),
            0x18_0800..=0x18_0FFE => {
                let idx = (a - 0x18_0800) as usize;
                u16::from_be_bytes([self.extra_ram[idx], self.extra_ram[idx + 1]])
            }
            0x20_0000..=0x20_000E => {
                let off = (a - 0x20_0000) as usize;
                let hi = self.k053244.reg_r(off, &self.sprite_rom);
                let lo = self.k053244.reg_r(off + 1, &self.sprite_rom);
                u16::from_be_bytes([hi, lo])
            }
            0x28_0000..=0x28_0FFE => self.palette.read_u16(((a - 0x28_0000) >> 1) as usize),
            0x30_0000..=0x30_001E => {
                let idx = ((a - 0x30_0000) >> 1) as usize;
                u16::from(self.k053244.reg_r(idx, &self.sprite_rom))
            }
            0x38_0000 => self.in0_port,
            0x38_0002 => self.read_in1_port(),
            0x38_0200..=0x38_0202 => {
                let idx = (((a - 0x38_0200) >> 1) as usize) & 1;
                u16::from(self.k053260_from_sub[idx])
            }
            0x38_0600 => 0, // Watchdog
            0x40_0000..=0x40_0FFE => self.k056832.ram_half_word_r(((a - 0x40_0000) >> 1) as usize),
            0x42_0000..=0x42_1FFE => {
                self.k056832.rom_word_r(((a - 0x42_0000) >> 1) as usize, &self.tile_rom)
            }
            _ => 0,
        }
    }

    fn write_word_masked(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x10_0000..=0x10_7FFE => {
                let idx = (a - 0x10_0000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.work_ram[idx] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.work_ram[idx + 1] = data as u8;
                }
            }
            0x18_0000..=0x18_07FE => {
                self.k053244.ram_word_w(((a - 0x18_0000) >> 1) as usize, data, mask);
            }
            0x18_0800..=0x18_0FFE => {
                let idx = (a - 0x18_0800) as usize;
                if (mask & 0xFF00) != 0 {
                    self.extra_ram[idx] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.extra_ram[idx + 1] = data as u8;
                }
            }
            0x20_0000..=0x20_000E => {
                let off = (a - 0x20_0000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.k053244.reg_w(off, (data >> 8) as u8);
                }
                if (mask & 0x00FF) != 0 {
                    self.k053244.reg_w(off + 1, data as u8);
                }
            }
            0x28_0000..=0x28_0FFE => {
                self.palette.write_u16(((a - 0x28_0000) >> 1) as usize, data, mask);
            }
            0x30_0000..=0x30_001E => {
                if (mask & 0x00FF) != 0 {
                    self.k053244.reg_w(((a - 0x30_0000) >> 1) as usize, data as u8);
                }
            }
            0x38_0100 => {
                if (mask & 0x00FF) != 0 {
                    let di = (data & 0x0001) != 0;
                    let cs = (data & 0x0002) != 0;
                    let clk = (data & 0x0004) != 0;
                    self.eeprom.write_lines(cs, clk, di);
                    self.k056832.set_tile_bank(usize::from((data & 0x0020) >> 5));
                }
            }
            0x38_0200..=0x38_0202 => {
                if (mask & 0x00FF) != 0 {
                    let idx = (((a - 0x38_0200) >> 1) as usize) & 1;
                    self.k053260_to_sub[idx] = data as u8;
                    self.k053260_to_sub_dirty[idx] = true;
                }
            }
            0x38_0300 => {
                self.sound_irq_assert = true;
            }
            0x38_0400 => {
                self.spritebank = (self.spritebank & !mask) | (data & mask);
                self.reset_spritebank();
            }
            0x38_0500..=0x38_051E => {
                if (mask & 0x00FF) != 0 {
                    self.k053251.write(((a - 0x38_0500) >> 1) as usize, data as u8);
                }
            }
            0x38_0600 => {} // Watchdog
            0x38_0700..=0x38_0706 => {
                self.k056832.b_word_w(((a - 0x38_0700) >> 1) as usize, data, mask);
            }
            0x38_0800..=0x38_0802 => {
                let idx = ((a - 0x38_0800) >> 1) as usize;
                self.prot[idx] = (self.prot[idx] & !mask) | (data & mask);
                if idx == 1 {
                    self.run_protection_cmd();
                }
            }
            0x40_0000..=0x40_0FFE => {
                self.k056832.ram_half_word_w(((a - 0x40_0000) >> 1) as usize, data, mask);
            }
            0x44_0000..=0x44_003E => {
                let idx = ((a - 0x44_0000) >> 1) as usize;
                self.k056832.word_w(idx, data, mask);
                if (0x08..=0x0F).contains(&(idx & 0x1F)) {
                    apply_asterix_page_owner(&mut self.k056832);
                }
            }
            _ => {}
        }
    }
}

impl M68kBus for AsterixMainBus {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        // Handle K053244 control registers byte-granularly so reading reg 6 never touches reg 7.
        if (0x20_0000..=0x20_000F).contains(&a) {
            return self.k053244.reg_r((a - 0x20_0000) as usize, &self.sprite_rom);
        }
        if (0x30_0000..=0x30_001F).contains(&a) {
            return if (a & 1) != 0 {
                self.k053244.reg_r(((a - 0x30_0000) >> 1) as usize, &self.sprite_rom)
            } else {
                0
            };
        }
        let w = self.read_word_internal(a & !1);
        if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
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
        matches!(addr & 0x00FF_FFFF, 0x00_0000..=0x10_7FFF | 0x18_0000..=0x18_0FFF)
    }
}

struct AsterixSoundBus {
    sound_rom: Vec<u8>,
    pcm_rom: Vec<u8>,
    sound_ram: Vec<u8>,
    ym2151: Ym2151,
    k053260: K053260,
    irq_pending: bool,
    nmi_line: bool,
    nmi_unblock_cycle: u64,
}

impl AsterixSoundBus {
    #[inline]
    fn next_sh1_cycle(&self) -> u64 {
        self.nmi_unblock_cycle.div_ceil(SH1_Z80_PERIOD) * SH1_Z80_PERIOD
    }
}

impl Z80Bus for AsterixSoundBus {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0xEFFF => self.sound_rom.get(usize::from(address)).copied().unwrap_or(0),
            0xF000..=0xF7FF => self.sound_ram[usize::from(address - 0xF000)],
            0xF801 => self.ym2151.read_status(),
            0xFA00..=0xFA2F => self.k053260.read((address - 0xFA00) as u8, Some(&self.pcm_rom)),
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0xF000..=0xF7FF => self.sound_ram[usize::from(address - 0xF000)] = value,
            0xF801 => self.ym2151.write_data(value),
            0xFA00..=0xFA2F => {
                self.k053260.write((address - 0xFA00) as u8, value, Some(&self.pcm_rom));
            }
            0xFC00 => {
                // Arm NMI flip-flop; block re-assertion for 4 Z80 cycles so following HALT starts.
                self.nmi_line = false;
                self.nmi_unblock_cycle = at.saturating_add(4);
            }
            0xFE00 => self.ym2151.write_address(value),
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

    fn nmi(&mut self, at: u64) -> bool {
        if !self.nmi_line && at >= self.next_sh1_cycle() {
            self.nmi_line = true;
            return true;
        }
        false
    }

    fn next_nmi(&mut self, _at: u64) -> u64 {
        if !self.nmi_line { self.next_sh1_cycle() } else { u64::MAX }
    }
}

/// Konami `GX068` (*Asterix*) arcade board driver.
pub struct AsterixDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: M68kCpu,
    sound_cpu: Z80Cpu,
    main_bus: AsterixMainBus,
    sound_bus: AsterixSoundBus,
    tile_gfx: GfxBank,
    sprite_gfx: GfxBank,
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
}

impl AsterixDriver {
    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = konami16_player_byte(input.pads[0], false, true);
        let mut sys_hi = 0xFFu8;
        if input.pads[0].has(ArcadePad::COIN) {
            sys_hi &= !0x01;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            sys_hi &= !0x02;
        }
        if input.pads[0].has(ArcadePad::SERVICE) || input.pads[1].has(ArcadePad::SERVICE) {
            sys_hi &= !0x04;
        }
        self.main_bus.in0_port = (u16::from(sys_hi) << 8) | u16::from(p1);
        self.main_bus.p2_byte = konami16_player_byte(input.pads[1], false, true);
        self.main_bus.test_pressed = input.service_active || input.pads[0].has(ArcadePad::TEST);
    }

    fn sync_sound_comm(&mut self) {
        for idx in 0..2 {
            if self.main_bus.k053260_to_sub_dirty[idx] {
                self.main_bus.k053260_to_sub_dirty[idx] = false;
                self.sound_bus.k053260.main_write(idx as u8, self.main_bus.k053260_to_sub[idx]);
            }
            self.main_bus.k053260_from_sub[idx] = self.sound_bus.k053260.main_read(idx as u8);
        }
        if self.main_bus.sound_irq_assert {
            self.main_bus.sound_irq_assert = false;
            self.sound_bus.irq_pending = true;
        }
    }

    fn render_video(&mut self) {
        // Horizontal-flip-dependent offsets for K056832 and K053244.
        if (self.main_bus.k056832.regs[0] & 0x0010) != 0 {
            self.main_bus.k056832.set_layer_offs(0, -7 - 177, 0);
            self.main_bus.k056832.set_layer_offs(1, -5 - 177, 0);
            self.main_bus.k056832.set_layer_offs(2, -3 - 177, 0);
            self.main_bus.k056832.set_layer_offs(3, -1 - 177, 0);
            self.main_bus.k053244.dx = 3;
            self.main_bus.k053244.dy = -1;
        } else {
            self.main_bus.k056832.set_layer_offs(0, -7, 0);
            self.main_bus.k056832.set_layer_offs(1, -5, 0);
            self.main_bus.k056832.set_layer_offs(2, -3, 0);
            self.main_bus.k056832.set_layer_offs(3, -1, 0);
            self.main_bus.k053244.dx = -3;
            self.main_bus.k053244.dy = -1;
        }

        let tilebanks = [
            self.main_bus.k056832.get_lookup(0) << 10,
            self.main_bus.k056832.get_lookup(1) << 10,
            self.main_bus.k056832.get_lookup(2) << 10,
            self.main_bus.k056832.get_lookup(3) << 10,
        ];

        let k51 = &self.main_bus.k053251;
        let sprite_colorbase = k51.get_palette_index(K053251::CI1);
        let layer_colorbase = [
            k51.get_palette_index(K053251::CI0),
            k51.get_palette_index(K053251::CI2),
            k51.get_palette_index(K053251::CI3),
            k51.get_palette_index(K053251::CI4),
        ];

        let mut layer = [0i32, 1, 3];
        let mut layerpri = [
            i32::from(k51.get_priority(K053251::CI0)),
            i32::from(k51.get_priority(K053251::CI2)),
            i32::from(k51.get_priority(K053251::CI4)),
        ];
        konami_sortlayers3(&mut layer, &mut layerpri);

        self.surface.clear(self.main_bus.palette.get(0));

        let tile_cb = |l: usize,
                       raw_code: usize,
                       _raw_color: usize,
                       _fx: bool,
                       _fy: bool,
                       _attr: u16|
         -> K056832Tile {
            let flip_x = (raw_code & 0x1000) != 0;
            let color = (layer_colorbase[l] + ((raw_code & 0xE000) >> 13)) & 0x7F;
            let code = (raw_code & 0x03FF) | tilebanks[(raw_code >> 10) & 3];
            K056832Tile { code, color, flip_x, flip_y: false, category: 0 }
        };

        for (plane, &l) in layer.iter().enumerate() {
            self.main_bus.k056832.draw_layer(
                &mut self.surface,
                l as usize,
                &self.tile_gfx,
                &self.main_bus.palette,
                false,
                None,
                1u8 << plane,
                0xFF,
                tile_cb,
            );
        }

        let spritebanks = self.main_bus.spritebanks;
        self.main_bus.k053244.draw_sprites(
            &mut self.surface,
            &self.sprite_gfx,
            &self.main_bus.palette,
            |raw_code, color_byte| {
                let pri = i32::from((color_byte & 0xE0) >> 2);
                let prio_mask = if pri <= layerpri[2] {
                    0
                } else if pri <= layerpri[1] {
                    0xF0
                } else if pri <= layerpri[0] {
                    0xF0 | 0xCC
                } else {
                    0xF0 | 0xCC | 0xAA
                };
                let color = sprite_colorbase | usize::from(color_byte & 0x1F);
                let code = (raw_code & 0x0FFF) | spritebanks[(raw_code >> 12) & 3];
                K053244Sprite { code, color, prio_mask }
            },
        );

        // Layer 2 (text / HUD) drawn on top of sprites.
        self.main_bus.k056832.draw_layer(
            &mut self.surface,
            2,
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

impl ArcadeDriver for AsterixDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX068: M68000 @ 12 MHz, Z80 @ 6 MHz, K056832, K053244/45, K053251, YM2151, K053260"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let speed_scale = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let main_per_line = (M68K_CLOCK_HZ * speed_scale) / (REFRESH_HZ * TOTAL_SCANLINES as f64);
        let sound_per_line = Z80_CLOCK_HZ / (REFRESH_HZ * TOTAL_SCANLINES as f64);
        let ym_per_line = YM2151_RATE / (REFRESH_HZ * TOTAL_SCANLINES as f64);
        let pcm_per_line = K053260_RATE / (REFRESH_HZ * TOTAL_SCANLINES as f64);

        if render_audio {
            self.ym_scratch.clear();
            self.pcm_scratch.clear();
        }

        for scanline in 0..TOTAL_SCANLINES {
            if scanline == VBLANK_SCANLINE && self.main_bus.k056832.is_irq_enabled(0) {
                self.main_bus.irq_pending |= 1 << 5;
                self.main_cpu.invalidate_irq_cache();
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
                let (l, r) = self.sound_bus.k053260.step_sample_stereo(&self.sound_bus.pcm_rom);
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
            self.mixer.begin_frame(out_frames);
            self.mixer.mix_resampled_stereo(&self.ym_scratch, route(1.0, YM2151));
            self.mixer.mix_resampled_stereo(&self.pcm_scratch, route(0.75, K053260));
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }
    }

    fn reset(&mut self) {
        self.main_bus.work_ram.fill(0);
        self.main_bus.extra_ram.fill(0);
        self.main_bus.k056832.reset();
        self.main_bus.k056832.set_tile_bank(0);
        apply_asterix_page_owner(&mut self.main_bus.k056832);
        self.main_bus.k053244.reset();
        self.main_bus.k053251.reset();
        self.main_bus.palette.reset();
        self.main_bus.eeprom.reset_bus();
        self.main_bus.spritebank = 0;
        self.main_bus.spritebanks = [0; 4];
        self.main_bus.prot = [0; 2];
        self.main_bus.k053260_to_sub = [0; 2];
        self.main_bus.k053260_to_sub_dirty = [false; 2];
        self.main_bus.k053260_from_sub = [0; 2];
        self.main_bus.irq_pending = 0;
        self.main_bus.sound_irq_assert = false;

        self.sound_bus.sound_ram.fill(0);
        self.sound_bus.ym2151.reset();
        self.sound_bus.k053260.reset();
        self.sound_bus.irq_pending = false;
        self.sound_bus.nmi_line = true;
        self.sound_bus.nmi_unblock_cycle = 0;

        self.main_cpu.reset(&mut self.main_bus);
        self.sound_cpu.reset();
        self.mixer.reset();
        self.audio_out.clear();
        self.main_cyc_frac = 0.0;
        self.sound_cyc_frac = 0.0;
        self.ym_sample_frac = 0.0;
        self.pcm_sample_frac = 0.0;
        self.audio_out_frac = 0.0;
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
        io.section(*b"ASTX", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.main_bus.work_ram);
            io.bytes(&mut self.main_bus.extra_ram);
            self.main_bus.k056832.state(io);
            self.main_bus.k053244.state(io);
            self.main_bus.k053251.state(io);
            self.main_bus.palette.state(io);
            self.main_bus.eeprom.state(io);
            self.main_bus.spritebank.state(io);
            state_u16_slice(io, &mut self.main_bus.prot);
            io.bytes(&mut self.main_bus.k053260_to_sub);
            for d in &mut self.main_bus.k053260_to_sub_dirty {
                d.state(io);
            }
            io.bytes(&mut self.main_bus.k053260_from_sub);
            self.main_bus.irq_pending.state(io);
            self.main_bus.sound_irq_assert.state(io);

            io.bytes(&mut self.sound_bus.sound_ram);
            self.sound_bus.ym2151.state(io);
            self.sound_bus.k053260.state(io);
            self.sound_bus.irq_pending.state(io);
            self.sound_bus.nmi_line.state(io);
            self.sound_bus.nmi_unblock_cycle.state(io);

            self.mixer.state(io);
            self.main_cyc_frac.state(io);
            self.sound_cyc_frac.state(io);
            self.ym_sample_frac.state(io);
            self.pcm_sample_frac.state(io);
            self.audio_out_frac.state(io);

            if io.loading() {
                self.main_bus.k056832.uses_tile_banks = true;
                apply_asterix_page_owner(&mut self.main_bus.k056832);
                self.main_bus.reset_spritebank();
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
    fn asterix_protection_word_copy_copies_inclusive_count() {
        let mut bus = AsterixMainBus {
            main_rom: vec![0; 0x100],
            tile_rom: vec![0; 0x2000],
            sprite_rom: vec![0; 0x1000],
            work_ram: vec![0; WORK_RAM_SIZE],
            extra_ram: vec![0; EXTRA_RAM_SIZE],
            k056832: K056832::new(0x2000),
            k053244: K053244::new(-3, -1),
            k053251: K053251::new(),
            palette: KonamiPalette::new(2048, KonamiPalFormat::Xbgr555Be),
            eeprom: Er5911::new(),
            spritebank: 0,
            spritebanks: [0; 4],
            prot: [0; 2],
            k053260_to_sub: [0; 2],
            k053260_to_sub_dirty: [false; 2],
            k053260_from_sub: [0; 2],
            irq_pending: 0,
            sound_irq_assert: false,
            in0_port: 0xFFFF,
            p2_byte: 0xFF,
            test_pressed: false,
        };

        // Descriptor at 0x100000:
        // param1 = 0x2210_0100 (subcmd 0x22, src 0x100100)
        // param2 = 0x0210_0200 (size 2 -> 3 words, dst 0x100200)
        bus.write_word_masked(0x10_0000, 0x2210, 0xFFFF);
        bus.write_word_masked(0x10_0002, 0x0100, 0xFFFF);
        bus.write_word_masked(0x10_0004, 0x0210, 0xFFFF);
        bus.write_word_masked(0x10_0006, 0x0200, 0xFFFF);

        bus.write_word_masked(0x10_0100, 0x1111, 0xFFFF);
        bus.write_word_masked(0x10_0102, 0x2222, 0xFFFF);
        bus.write_word_masked(0x10_0104, 0x3333, 0xFFFF);

        // Trigger protection command 0x6410_0000.
        bus.write_word_masked(0x38_0800, 0x6410, 0xFFFF);
        bus.write_word_masked(0x38_0802, 0x0000, 0xFFFF);

        assert_eq!(bus.read_word_internal(0x10_0200), 0x1111);
        assert_eq!(bus.read_word_internal(0x10_0202), 0x2222);
        assert_eq!(bus.read_word_internal(0x10_0204), 0x3333);
        assert_eq!(bus.read_word_internal(0x10_0206), 0x0000);
    }

    #[test]
    fn asterix_sh1_nmi_arms_after_block_window() {
        let mut sound = AsterixSoundBus {
            sound_rom: vec![0; 0x100],
            pcm_rom: vec![0; 0x100],
            sound_ram: vec![0; SOUND_RAM_SIZE],
            ym2151: Ym2151::new(),
            k053260: K053260::with_clock(K053260_CLOCK_HZ),
            irq_pending: false,
            nmi_line: true,
            nmi_unblock_cycle: 0,
        };

        // Held low at reset -> no falling edge yet.
        assert!(!sound.nmi(100));
        assert_eq!(sound.next_nmi(100), u64::MAX);

        // Z80 arms NMI at cycle 94 -> blocked until 98 -> next multiple of 96 is 192.
        sound.write(0xFC00, 0, 94);
        assert_eq!(sound.next_nmi(94), 192);
        assert!(!sound.nmi(96));
        assert!(!sound.nmi(191));
        assert!(sound.nmi(192));
        // Stays latched until re-armed.
        assert!(!sound.nmi(288));
    }
}
