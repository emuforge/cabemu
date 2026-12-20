//! Konami Vendetta (`GX081`, 1991) and Escape Kids (`GX975`, 1991) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Konami `052001` / `053248` @ 3.000 MHz (`24 MHz / 8`)
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz
//! - Video: Konami `052109` / `051962` 3-layer tilemap + `053246` / `053247`
//!   256-sprite generator (with Escape Kids half-width sprite mode) + `053251`
//!   priority encoder, 2048-entry big-endian xBGR555 palette RAM with shadows
//!   (`304x224` on Vendetta, `320x240` on Escape Kids, @ `59.1856 Hz`)
//! - Protection / Timing: `K054000` hitbox collision chip (Vendetta) or
//!   `K053252` CCU timing controller (Escape Kids)
//! - Sound: Yamaha YM2151 OPM + Konami `053260` 4-channel stereo PCM/KADPCM
//!   (`3.579545 MHz`, `SH1` driving Z80 NMI)
//! - Storage: `ER5911` 128x8-bit Microwire serial EEPROM
//!
//! Hardware register maps, memory banking, object DMA, and tile/sprite callbacks
//! are derived from audited MAME `mame0289` `vendetta.cpp` (`BSD-3-Clause`).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use cab_sched::levels::{K053260, YM2151, route};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309, Variant};
use forge_konami_snd::K053260;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

use crate::konami::chips::k052109::K052109Tile;
use crate::konami::chips::k053246::K053247Sprite;
use crate::konami::chips::{
    GfxBank, K052109, K053247, K053251, K053252, K054000, K055673Layout, KonamiPalFormat,
    KonamiPalette, KonamiSurface,
};
use crate::konami::k052109::common::{
    Er5911, K052109_AUDIO_FRAMES, K052109_REFRESH_HZ, K052109_TOTAL_LINES, K052109_VBLANK_LINE,
    interleave_load64_word, k053251_sort_3, k053251_sprite_mask, new_k052109, new_mixer,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Konami Vendetta (`GX081`) and Escape Kids (`GX975`) boards.
pub const DRIVER_ID: &str = "konami_vendetta";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const SOUND_CLOCK_HZ: f64 = 3_579_545.0;
const YM_CLOCK_HZ: f64 = 3_579_545.0;
const K053260_CLOCK_HZ: u32 = 3_579_545;

const MAIN_CYCLES_PER_LINE: f64 = MAIN_CLOCK_HZ / (K052109_REFRESH_HZ * K052109_TOTAL_LINES as f64);
const SOUND_CYCLES_PER_LINE: f64 =
    SOUND_CLOCK_HZ / (K052109_REFRESH_HZ * K052109_TOTAL_LINES as f64);
const YM_SAMPLES_PER_LINE: f64 =
    (YM_CLOCK_HZ / 64.0) / (K052109_REFRESH_HZ * K052109_TOTAL_LINES as f64);
const K053260_SAMPLES_PER_LINE: f64 =
    (K053260_CLOCK_HZ as f64 / 128.0) / (K052109_REFRESH_HZ * K052109_TOTAL_LINES as f64);

const STICK_DEADZONE: i16 = 8192;

#[inline]
fn read_pad_with_stick(input: &FrameInput, player: usize) -> ArcadePad {
    let mut bits = input.pads.get(player).copied().unwrap_or_default().0;
    if let Some(axes) = input.axes.get(player) {
        if axes[0] < -STICK_DEADZONE {
            bits |= ArcadePad::LEFT;
        } else if axes[0] > STICK_DEADZONE {
            bits |= ArcadePad::RIGHT;
        }
        if axes[1] > STICK_DEADZONE {
            bits |= ArcadePad::UP;
        } else if axes[1] < -STICK_DEADZONE {
            bits |= ArcadePad::DOWN;
        }
    }
    ArcadePad(bits)
}

/// Packs `KONAMI8_RL_B12_COIN`: bit0=Right, bit1=Left, bit2=Up, bit3=Down, bit4=B1, bit5=B2, bit7=Coin.
#[inline]
const fn pack_vendetta_player(pad: ArcadePad) -> u8 {
    let mut v = 0xFFu8;
    if pad.has(ArcadePad::RIGHT) {
        v &= !0x01;
    }
    if pad.has(ArcadePad::LEFT) {
        v &= !0x02;
    }
    if pad.has(ArcadePad::UP) {
        v &= !0x04;
    }
    if pad.has(ArcadePad::DOWN) {
        v &= !0x08;
    }
    if pad.has(ArcadePad::BTN1) {
        v &= !0x10;
    }
    if pad.has(ArcadePad::BTN2) {
        v &= !0x20;
    }
    if pad.has(ArcadePad::COIN) {
        v &= !0x80;
    }
    v
}

#[inline]
fn decode_tile(
    is_esckids: bool,
    layer_colorbase: &[usize; 3],
    layer: usize,
    bank: u8,
    raw_code: usize,
    attr: u8,
) -> K052109Tile {
    let (code, color) = if is_esckids {
        let c = (raw_code & 0xFF)
            | (usize::from(attr & 0x03) << 8)
            | (usize::from(attr & 0x10) << 6)
            | (usize::from(attr & 0x0C) << 9)
            | (usize::from(bank) << 13);
        let col = layer_colorbase[layer.min(2)] + usize::from((attr & 0xE0) >> 5);
        (c, col)
    } else {
        let c = (raw_code & 0xFF)
            | (usize::from(attr & 0x03) << 8)
            | (usize::from(attr & 0x30) << 6)
            | (usize::from(attr & 0x0C) << 10)
            | (usize::from(bank) << 14);
        let col = layer_colorbase[layer.min(2)] + usize::from((attr & 0xC0) >> 6);
        (c, col)
    };
    K052109Tile { code, color, flip_x: false, category: 0 }
}

struct VendettaMain {
    is_esckids: bool,
    main_rom: Vec<u8>,
    tile_rom: Vec<u8>,
    spr_rom: Vec<u8>,
    work_ram: Vec<u8>,
    spriteram: Vec<u8>,
    palette: KonamiPalette,
    k052109: K052109,
    k053247: K053247,
    k053251: K053251,
    k053252: K053252,
    k054000: K054000,
    eeprom: Er5911,
    main_bank: u8,
    video_view: bool,
    irq_enabled: bool,
    irq_clear: bool,
    obj_busy_lines: u8,
    current_line: i32,
    layer_colorbase: [usize; 3],
    port_p: [u8; 4],
    port_service: u8,
    test_pressed: bool,
}

impl VendettaMain {
    #[inline]
    fn read_eeprom_port(&self) -> u8 {
        let mut v = 0xF4u8;
        if self.eeprom.do_read() {
            v |= 0x01;
        }
        if self.eeprom.ready_read() {
            v |= 0x02;
        }
        if self.test_pressed {
            v &= !0x04;
        }
        if self.obj_busy_lines > 0 {
            v |= 0x08;
        }
        v
    }

    #[inline]
    fn write_5fe0(&mut self, val: u8) {
        self.k052109.set_rmrd((val & 0x08) != 0);
        self.k053247.set_objcha((val & 0x20) != 0);
    }

    #[inline]
    fn write_eeprom(&mut self, val: u8) {
        if val == 0xFF {
            return;
        }
        self.eeprom.write_lines((val & 0x08) != 0, (val & 0x10) != 0, (val & 0x20) != 0);
        self.irq_enabled = (val & 0x40) != 0;
        if !self.irq_enabled {
            self.irq_clear = true;
        }
        self.video_view = (val & 0x01) != 0;
    }

    #[inline]
    fn k052109_read(&self, offset: usize) -> u8 {
        let is_esc = self.is_esckids;
        let cb = self.layer_colorbase;
        self.k052109
            .read(offset, &self.tile_rom, |l, b, c, at| decode_tile(is_esc, &cb, l, b, c, at))
    }

    #[inline]
    fn k052109_write(&mut self, offset: usize, val: u8) {
        // Escape Kids mirrors 0x3D80/0x3E00/0x3F00 back to 0x1D80/0x1E00/0x1F00 during ROM test.
        if self.is_esckids && matches!(offset, 0x3D80 | 0x3E00 | 0x3F00) {
            let _ = self.k052109.write(offset - 0x2000, val);
        }
        let _ = self.k052109.write(offset, val);
    }
}

struct VendettaSound {
    audio_rom: Vec<u8>,
    sound_ram: [u8; 0x800],
    k053260_rom: Vec<u8>,
    ym2151: Ym2151,
    k053260: K053260,
    irq_pending: bool,
    nmi_next_cycle: u64,
}

struct VendettaMainBus<'a> {
    main: &'a mut VendettaMain,
    sound: &'a mut VendettaSound,
}

impl Hd6309Bus for VendettaMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        if self.main.is_esckids {
            match addr {
                0x0000..=0x1FFF => self.main.work_ram[a],
                0x2000..=0x2FFF => {
                    if self.main.video_view {
                        self.main.spriteram[a - 0x2000]
                    } else {
                        self.main.k052109_read(a - 0x2000)
                    }
                }
                0x3F80..=0x3F83 => self.main.port_p[a - 0x3F80],
                0x3F92 => self.main.read_eeprom_port(),
                0x3F93 => self.main.port_service,
                0x3FC0..=0x3FCF => self.main.k053252.read(a - 0x3FC0, self.main.current_line),
                0x3FD4 => {
                    self.sound.irq_pending = true;
                    0x00
                }
                0x3FD6..=0x3FD7 => self.sound.k053260.main_read((a - 0x3FD6) as u8),
                0x3FD8..=0x3FD9 => self.main.k053247.k053246_r(a - 0x3FD8, &self.main.spr_rom),
                0x3000..=0x3FFF => self.main.k052109_read(a - 0x2000),
                0x4000..=0x4FFF => {
                    if self.main.video_view {
                        self.main.palette.read_u8(a - 0x4000)
                    } else {
                        self.main.k052109_read(a - 0x2000)
                    }
                }
                0x5000..=0x5FFF => self.main.k052109_read(a - 0x2000),
                0x6000..=0x7FFF => {
                    let off = usize::from(self.main.main_bank) * 0x2000 + (a - 0x6000);
                    self.main.main_rom.get(off).copied().unwrap_or(0xFF)
                }
                0x8000..=0xFFFF => {
                    let base = self.main.main_rom.len().saturating_sub(0x8000);
                    self.main.main_rom.get(base + (a - 0x8000)).copied().unwrap_or(0xFF)
                }
            }
        } else {
            match addr {
                0x0000..=0x1FFF => {
                    let off = usize::from(self.main.main_bank) * 0x2000 + a;
                    self.main.main_rom.get(off).copied().unwrap_or(0xFF)
                }
                0x2000..=0x3FFF => self.main.work_ram[a - 0x2000],
                0x4000..=0x4FFF => {
                    if self.main.video_view {
                        self.main.spriteram[a - 0x4000]
                    } else {
                        self.main.k052109_read(a - 0x4000)
                    }
                }
                0x5F80..=0x5F9F => self.main.k054000.read(a - 0x5F80),
                0x5FC0..=0x5FC3 => self.main.port_p[a - 0x5FC0],
                0x5FD0 => self.main.read_eeprom_port(),
                0x5FD1 => self.main.port_service,
                0x5FE4 => {
                    self.sound.irq_pending = true;
                    0x00
                }
                0x5FE6..=0x5FE7 => self.sound.k053260.main_read((a - 0x5FE6) as u8),
                0x5FE8..=0x5FE9 => self.main.k053247.k053246_r(a - 0x5FE8, &self.main.spr_rom),
                0x5FEA => 0xFF, // Watchdog reset
                0x5000..=0x5FFF => self.main.k052109_read(a - 0x4000),
                0x6000..=0x6FFF => {
                    if self.main.video_view {
                        self.main.palette.read_u8(a - 0x6000)
                    } else {
                        self.main.k052109_read(a - 0x4000)
                    }
                }
                0x7000..=0x7FFF => self.main.k052109_read(a - 0x4000),
                0x8000..=0xFFFF => {
                    let base = self.main.main_rom.len().saturating_sub(0x8000);
                    self.main.main_rom.get(base + (a - 0x8000)).copied().unwrap_or(0xFF)
                }
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        if self.main.is_esckids {
            match addr {
                0x0000..=0x1FFF => self.main.work_ram[a] = val,
                0x2000..=0x2FFF => {
                    if self.main.video_view {
                        self.main.spriteram[a - 0x2000] = val;
                    } else {
                        self.main.k052109_write(a - 0x2000, val);
                    }
                }
                0x3FA0..=0x3FA7 => self.main.k053247.k053246_w(a - 0x3FA0, val),
                0x3FB0..=0x3FBF => self.main.k053251.write(a - 0x3FB0, val),
                0x3FC0..=0x3FCF => self.main.k053252.write(a - 0x3FC0, val),
                0x3FD0 => self.main.write_5fe0(val),
                0x3FD2 => self.main.write_eeprom(val),
                0x3FD4 => self.sound.irq_pending = true,
                0x3FD6..=0x3FD7 => self.sound.k053260.main_write((a - 0x3FD6) as u8, val),
                0x3FDA => {}
                0x3000..=0x3FFF => self.main.k052109_write(a - 0x2000, val),
                0x4000..=0x4FFF => {
                    if self.main.video_view {
                        self.main.palette.write_u8(a - 0x4000, val);
                    } else {
                        self.main.k052109_write(a - 0x2000, val);
                    }
                }
                0x5000..=0x5FFF => self.main.k052109_write(a - 0x2000, val),
                _ => {}
            }
        } else {
            match addr {
                0x2000..=0x3FFF => self.main.work_ram[a - 0x2000] = val,
                0x4000..=0x4FFF => {
                    if self.main.video_view {
                        self.main.spriteram[a - 0x4000] = val;
                    } else {
                        self.main.k052109_write(a - 0x4000, val);
                    }
                }
                0x5F80..=0x5F9F => self.main.k054000.write(a - 0x5F80, val),
                0x5FA0..=0x5FAF => self.main.k053251.write(a - 0x5FA0, val),
                0x5FB0..=0x5FB7 => self.main.k053247.k053246_w(a - 0x5FB0, val),
                0x5FE0 => self.main.write_5fe0(val),
                0x5FE2 => self.main.write_eeprom(val),
                0x5FE4 => self.sound.irq_pending = true,
                0x5FE6..=0x5FE7 => self.sound.k053260.main_write((a - 0x5FE6) as u8, val),
                0x5000..=0x5FFF => self.main.k052109_write(a - 0x4000, val),
                0x6000..=0x6FFF => {
                    if self.main.video_view {
                        self.main.palette.write_u8(a - 0x6000, val);
                    } else {
                        self.main.k052109_write(a - 0x4000, val);
                    }
                }
                0x7000..=0x7FFF => self.main.k052109_write(a - 0x4000, val),
                _ => {}
            }
        }
    }

    fn set_line(&mut self, val: u8) {
        let max_banks = (self.main.main_rom.len() / 0x2000).min(0x1C);
        if usize::from(val) < max_banks {
            self.main.main_bank = val;
        }
    }
}

impl Z80Bus for VendettaSound {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0x0000..=0xEFFF => self.audio_rom.get(a).copied().unwrap_or(0xFF),
            0xF000..=0xF7FF => self.sound_ram[a - 0xF000],
            0xF800..=0xF801 => self.ym2151.read_port((a - 0xF800) as u8),
            0xFC00..=0xFC2F => {
                self.k053260.read((a - 0xFC00) as u8, Some(self.k053260_rom.as_slice()))
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0xF000..=0xF7FF => self.sound_ram[a - 0xF000] = value,
            0xF800..=0xF801 => self.ym2151.write_port((a - 0xF800) as u8, value),
            0xFA00 => {
                self.nmi_next_cycle = (at.saturating_add(4 + 63)) & !63;
            }
            0xFC00..=0xFC2F => {
                self.k053260.write((a - 0xFC00) as u8, value, Some(self.k053260_rom.as_slice()));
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

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq_pending = false;
        0xFF
    }

    fn nmi(&mut self, at: u64) -> bool {
        if at >= self.nmi_next_cycle {
            self.nmi_next_cycle = u64::MAX;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, _at: u64) -> u64 {
        self.nmi_next_cycle
    }
}

/// Konami Vendetta (`GX081`) / Escape Kids (`GX975`) arcade board driver.
pub struct VendettaDriver {
    desc: &'static RomSetDesc,
    is_2p: bool,
    has_4p_service: bool,
    main_cpu: Hd6309,
    sound_cpu: Z80,
    main: VendettaMain,
    sound: VendettaSound,
    tile_gfx: GfxBank,
    spr_gfx: GfxBank,
    surface: KonamiSurface,
    mixer: AudioMixer,
    config: DriverConfig,
    frame_number: u64,
    main_frac: f64,
    sound_frac: f64,
    ym_frac: f64,
    pcm_frac: f64,
    ym_buf: Vec<i16>,
    pcm_buf: Vec<i16>,
    audio_out: Vec<i16>,
}

impl VendettaDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let is_esckids = rom_set.desc.shortname.starts_with("esckids");
        let is_2p = rom_set.desc.shortname.contains("2p") || rom_set.desc.shortname == "esckidsj";
        let has_4p_service = is_esckids || rom_set.desc.shortname == "vendettan";

        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();

        let tile_rom = rom_set.require_region("k052109")?.to_vec();
        let tile_gfx = GfxBank::decode_k052109(&tile_rom);

        let spr_raw = rom_set.require_region("k053246")?;
        let spr_rom = interleave_load64_word(spr_raw);
        let spr_gfx = GfxBank::decode_k055673(&spr_rom, K055673Layout::Normal4Bpp);

        let k053260_rom = rom_set.require_region("k053260")?.to_vec();

        let mut eeprom = Er5911::new();
        if let Some(ee_raw) = rom_set.region("eeprom") {
            let all_zero = ee_raw.iter().all(|&b| b == 0x00);
            let all_ff = ee_raw.iter().all(|&b| b == 0xFF);
            if !all_zero && !all_ff {
                eeprom.load(ee_raw);
            } else {
                eeprom.data.fill(0x00);
            }
        } else {
            eeprom.data.fill(0x00);
        }

        let (k053247, surface) = if is_esckids {
            (K053247::new(4, 5, 6), KonamiSurface::new(320, 240, 0, 8))
        } else {
            (K053247::new(4, -43, 6), KonamiSurface::new(304, 224, 8, 16))
        };

        let main = VendettaMain {
            is_esckids,
            main_rom,
            tile_rom,
            spr_rom,
            work_ram: vec![0; 0x2000],
            spriteram: vec![0; 0x1000],
            palette: KonamiPalette::new(2048, KonamiPalFormat::Xbgr555Be),
            k052109: new_k052109(),
            k053247,
            k053251: K053251::new(),
            k053252: K053252::new(),
            k054000: K054000::new(),
            eeprom,
            main_bank: 0,
            video_view: false,
            irq_enabled: false,
            irq_clear: false,
            obj_busy_lines: 0,
            current_line: 0,
            layer_colorbase: [0; 3],
            port_p: [0xFF; 4],
            port_service: 0xFF,
            test_pressed: false,
        };

        let sound = VendettaSound {
            audio_rom,
            sound_ram: [0; 0x800],
            k053260_rom,
            ym2151: Ym2151::new(),
            k053260: K053260::with_clock(K053260_CLOCK_HZ),
            irq_pending: false,
            nmi_next_cycle: u64::MAX,
        };

        let mut drv = Self {
            desc: rom_set.desc,
            is_2p,
            has_4p_service,
            main_cpu: Hd6309::with_variant(Variant::Konami052001),
            sound_cpu: crate::z80::power_on(),
            main,
            sound,
            tile_gfx,
            spr_gfx,
            surface,
            mixer: new_mixer(),
            config: *config,
            frame_number: 0,
            main_frac: 0.0,
            sound_frac: 0.0,
            ym_frac: 0.0,
            pcm_frac: 0.0,
            ym_buf: Vec::with_capacity(2048),
            pcm_buf: Vec::with_capacity(1024),
            audio_out: Vec::with_capacity(K052109_AUDIO_FRAMES * 2),
        };
        drv.reset();
        Ok(drv)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = read_pad_with_stick(input, 0);
        let p2 = read_pad_with_stick(input, 1);
        let p3 = read_pad_with_stick(input, 2);
        let p4 = read_pad_with_stick(input, 3);

        self.main.port_p[0] = pack_vendetta_player(p1);
        self.main.port_p[1] = pack_vendetta_player(p2);
        if self.is_2p {
            self.main.port_p[2] = 0xFF;
            self.main.port_p[3] = 0xFF;
        } else {
            self.main.port_p[2] = pack_vendetta_player(p3);
            self.main.port_p[3] = pack_vendetta_player(p4);
        }

        let mut svc = 0xFFu8;
        if self.is_2p {
            if p1.has(ArcadePad::START) {
                svc &= !0x01;
            }
            if p2.has(ArcadePad::START) {
                svc &= !0x02;
            }
            if p1.has(ArcadePad::SERVICE) {
                svc &= !0x10;
            }
            if self.main.is_esckids && p2.has(ArcadePad::SERVICE) {
                svc &= !0x20;
            }
        } else if self.has_4p_service {
            if p1.has(ArcadePad::SERVICE) {
                svc &= !0x10;
            }
            if p2.has(ArcadePad::SERVICE) {
                svc &= !0x20;
            }
            if p3.has(ArcadePad::SERVICE) {
                svc &= !0x40;
            }
            if p4.has(ArcadePad::SERVICE) {
                svc &= !0x80;
            }
        }
        self.main.port_service = svc;
        self.main.test_pressed = input.service_active || p1.has(ArcadePad::TEST);
    }

    fn object_dma(&mut self) {
        for i in 0..0x800 {
            let hi = u16::from(self.main.spriteram[i * 2]);
            let lo = u16::from(self.main.spriteram[i * 2 + 1]);
            self.main.k053247.ram[i] = (hi << 8) | lo;
        }
        // ~250 us OBJ DMA busy window (~4 scanlines at 64 us/line).
        self.main.obj_busy_lines = 4;
    }

    fn step_audio_scanline(&mut self, render_audio: bool) {
        self.ym_frac += YM_SAMPLES_PER_LINE;
        let ym_n = self.ym_frac as u32;
        self.ym_frac -= f64::from(ym_n);
        for _ in 0..ym_n {
            let (l, r) = self.sound.ym2151.step_sample();
            if render_audio {
                self.ym_buf.push(l);
                self.ym_buf.push(r);
            }
        }

        self.pcm_frac += K053260_SAMPLES_PER_LINE;
        let pcm_n = self.pcm_frac as u32;
        self.pcm_frac -= f64::from(pcm_n);
        for _ in 0..pcm_n {
            let (l, r) = self.sound.k053260.step_sample_stereo(self.sound.k053260_rom.as_slice());
            if render_audio {
                self.pcm_buf.push(l);
                self.pcm_buf.push(r);
            }
        }
    }

    fn render_frame(&mut self) {
        const CI: [usize; 3] = [K053251::CI2, K053251::CI3, K053251::CI4];
        let sprite_colorbase = self.main.k053251.get_palette_index(K053251::CI1);
        let mut layer_cb = [0usize; 3];
        let mut raw_pri = [0u8; 3];
        for i in 0..3 {
            layer_cb[i] = self.main.k053251.get_palette_index(CI[i]);
            raw_pri[i] = self.main.k053251.get_priority(CI[i]);
        }
        self.main.layer_colorbase = layer_cb;

        let (order, sorted_pri) = k053251_sort_3(raw_pri);
        self.surface.clear([0, 0, 0, 0xFF]);

        let is_esc = self.main.is_esckids;
        for (slot, &layer) in order.iter().enumerate() {
            let prio_bit = 1u8 << slot;
            self.main.k052109.draw_layer(
                &mut self.surface,
                layer,
                &self.tile_gfx,
                &self.main.palette,
                slot == 0,
                None,
                prio_bit,
                0xFF,
                |l, b, c, at| decode_tile(is_esc, &layer_cb, l, b, c, at),
            );
        }

        self.main.k053247.draw_sprites(
            &mut self.surface,
            &self.spr_gfx,
            &self.main.palette,
            |raw_code, w6, _w7| {
                let pri = ((w6 & 0x03E0) >> 4) as u8;
                let prio_mask = k053251_sprite_mask(pri, sorted_pri, true);
                let color = sprite_colorbase + usize::from(w6 & 0x001F);
                let shadow_preset = ((w6 >> 10) & 3) as u8;
                K053247Sprite::normal(raw_code, color, prio_mask, shadow_preset)
            },
        );
    }
}

impl ArcadeDriver for VendettaDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.main.is_esckids {
            format!(
                "Konami GX975 ({}): 053248 @ 3.00 MHz, Z80 @ 3.58 MHz, K052109 + K053247 + K053251 + K053252, YM2151 + K053260",
                self.desc.shortname
            )
        } else {
            format!(
                "Konami GX081 ({}): 052001 @ 3.00 MHz, Z80 @ 3.58 MHz, K052109 + K053247 + K053251 + K054000, YM2151 + K053260",
                self.desc.shortname
            )
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.ym_buf.clear();
        self.pcm_buf.clear();

        let speed_scale = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let main_per_line = MAIN_CYCLES_PER_LINE * speed_scale;

        for line in 0..K052109_TOTAL_LINES {
            self.main.current_line = line as i32;

            if line == K052109_VBLANK_LINE {
                if self.main.irq_enabled {
                    self.main_cpu.set_irq(true);
                }
                if self.main.k053247.is_irq_enabled() {
                    self.object_dma();
                }
            } else if self.main.obj_busy_lines > 0 {
                self.main.obj_busy_lines -= 1;
            }

            self.main_frac += main_per_line;
            let mut main_budget = self.main_frac as i64;
            self.main_frac -= main_budget as f64;
            while main_budget > 0 {
                let mut bus = VendettaMainBus { main: &mut self.main, sound: &mut self.sound };
                let c = self.main_cpu.step(&mut bus);
                if self.main.irq_clear {
                    self.main.irq_clear = false;
                    self.main_cpu.set_irq(false);
                }
                main_budget -= i64::from(c);
            }
            self.main_frac += main_budget as f64;

            self.sound_frac += SOUND_CYCLES_PER_LINE;
            let sound_step = self.sound_frac as u64;
            self.sound_frac -= sound_step as f64;
            let z80_target = self.sound_cpu.cycles().saturating_add(sound_step);
            self.sound_cpu.run(&mut self.sound, z80_target);

            self.step_audio_scanline(render_audio);
        }

        if render_video {
            self.render_frame();
        }

        self.audio_out.clear();
        if render_audio {
            self.mixer.begin_frame(K052109_AUDIO_FRAMES);
            self.mixer.mix_resampled_stereo(&self.ym_buf, route(0.50, YM2151));
            self.mixer.mix_resampled_stereo(&self.pcm_buf, route(0.75, K053260));
            let mixed = self.mixer.finish_frame(false);
            self.audio_out.extend_from_slice(mixed);
        }

        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main.work_ram.fill(0);
        self.main.spriteram.fill(0);
        self.main.palette.reset();
        self.main.k052109.reset();
        self.main.k053247.reset();
        self.main.k053251.reset();
        self.main.k053252.reset();
        self.main.k054000.reset();
        self.main.eeprom.reset_bus();
        self.main.main_bank = 0;
        self.main.video_view = false;
        self.main.irq_enabled = false;
        self.main.irq_clear = false;
        self.main.obj_busy_lines = 0;
        self.main.current_line = 0;
        self.main.layer_colorbase = [0; 3];

        self.sound.sound_ram = [0; 0x800];
        self.sound.ym2151.reset();
        self.sound.k053260.reset();
        self.sound.irq_pending = false;
        self.sound.nmi_next_cycle = u64::MAX;

        self.main_cpu.set_irq(false);
        self.main_cpu.set_firq(false);
        self.main_cpu.set_nmi(false);
        let mut bus = VendettaMainBus { main: &mut self.main, sound: &mut self.sound };
        self.main_cpu.reset(&mut bus);

        self.sound_cpu.reset();
        self.mixer.reset();
        self.surface.clear([0, 0, 0, 0xFF]);
        self.main_frac = 0.0;
        self.sound_frac = 0.0;
        self.ym_frac = 0.0;
        self.pcm_frac = 0.0;
        self.audio_out.clear();
        self.frame_number = 0;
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

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.main.eeprom.data)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if !data.is_empty() {
            self.main.eeprom.load(data);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"VEND", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.main.work_ram);
            io.bytes(&mut self.main.spriteram);
            self.main.palette.state(io);
            self.main.k052109.state(io);
            self.main.k053247.state(io);
            self.main.k053251.state(io);
            self.main.k053252.state(io);
            self.main.k054000.state(io);
            self.main.eeprom.state(io);
            self.main.main_bank.state(io);
            self.main.video_view.state(io);
            self.main.irq_enabled.state(io);
            self.main.irq_clear.state(io);
            self.main.obj_busy_lines.state(io);
            self.main.current_line.state(io);
            for cb in &mut self.main.layer_colorbase {
                let mut v = *cb as u32;
                v.state(io);
                *cb = v as usize;
            }

            io.bytes(&mut self.sound.sound_ram);
            self.sound.ym2151.state(io);
            self.sound.k053260.state(io);
            self.sound.irq_pending.state(io);
            self.sound.nmi_next_cycle.state(io);

            self.mixer.state(io);
            self.frame_number.state(io);
            self.main_frac.state(io);
            self.sound_frac.state(io);
            self.ym_frac.state(io);
            self.pcm_frac.state(io);
        });
    }
}

/// Constructs a Konami Vendetta (`GX081`) / Escape Kids (`GX975`) arcade board driver.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(VendettaDriver::new(rom_set, config)?))
}
