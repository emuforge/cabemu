//! Konami Lethal Enforcers (`GX191`, 1992) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Hitachi HD6309E @ 3.000 MHz (`24 MHz / 8`), 32 x 8 KiB banked ROM
//!   (`0x0000..=0x1FFF`), 8 KiB WRAM (`0x2000..=0x3FFF`), fixed ROM (`0x8000..=0xFFFF`),
//!   and `CBNK`-banked `0x4400..=0x7FFF` (devices vs. 16 KiB xBGR555 palette RAM)
//! - Sound CPU: Zilog Z80B @ 6.000 MHz (`24 MHz / 4`)
//! - Sound: Konami `054539` 8-channel PCM/DPCM @ 18.432 MHz (48 kHz native, 480 Hz timer -> Z80 NMI)
//!   + Konami `054321` bidirectional sound communication and digital volume controller
//! - Video: Konami `054156`/`054157` (`K056832` 8bpp split-half, external linescroll, 8-bit bus),
//!   Konami `053244`/`053245` 6bpp zoomed sprites with cyan shadow (R dimmed to 5/8),
//!   and `288x224` visible (`origin = (24, 16)`, `59.638 Hz`) with post-render orientation flip
//!   (`FLIP_Y` for US/EU sets, `FLIP_X` for `lethalenj`) so output is always upright
//! - Protection / Storage: Konami `054000` AABB hitbox collision chip + `ER5911` 128-byte EEPROM
//! - Controls: Dual light guns mapped to mouse/pointer, analog sticks, D-pad, trigger, and
//!   one-button off-screen reload
//!
//! Hardware facts derived from audited MAME `mame0289` (`lethal.cpp`, `BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309Cpu, Variant as Hd6309Variant, cc as hd6309_cc};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{Er5911, K054539Port};
use crate::konami::chips::{
    GfxBank, K053244, K054000, K054321, K056832, K056832Bpp, KonamiPalFormat, KonamiPalette,
    KonamiSurface, k053244::K053244Sprite, k056832::K056832Tile,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Registered driver family identifier for Konami Lethal Enforcers (`GX191`).
pub const DRIVER_ID: &str = "konami_lethal";

const SCREEN_W: u32 = 288;
const SCREEN_H: u32 = 224;
const ORIGIN_X: i32 = 24;
const ORIGIN_Y: i32 = 16;

const MAIN_CLOCK_HZ: f64 = 24_000_000.0 / 8.0; // 3.000 MHz
const SOUND_CLOCK_HZ: f64 = 24_000_000.0 / 4.0; // 6.000 MHz
const REFRESH_HZ: f64 = (24_000_000.0 / 4.0) / (384.0 * 262.0); // ~59.6374 Hz
const TOTAL_SCANLINES: usize = 262;
const VBLANK_SCANLINE: usize = 240;

/// Exact Z80 T-states per native 48 kHz K054539 sample (`6,000,000 / 48,000 = 125`).
const Z80_CYCLES_PER_K54539_SAMPLE: u64 = 125;

/// Analog stick deadzone threshold (out of `32767`).
const STICK_DEADZONE: i32 = 4096;
/// Full-deflection analog stick cursor speed in normalized screen units per frame.
const STICK_CURSOR_SPEED: f32 = 0.025;
/// D-pad cursor speed in normalized screen units per frame.
const DPAD_CURSOR_SPEED: f32 = 0.018;

fn scale_cycles(base: f64, speed_pct: u32) -> f64 {
    let pct = speed_pct.clamp(25, 400);
    base * f64::from(pct) / 100.0
}

struct LethalBoard {
    // Immutable ROMs and decoded graphics
    main_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    sample_rom: Vec<u8>,
    tile_gfx: GfxBank,
    sprite_gfx: GfxBank,
    is_japan: bool,
    is_euro: bool,

    // Main RAM & banking
    work_ram: [u8; 0x2000],
    main_bank: u8,
    cur_control2: u8,

    // Video ASICs & palette
    k056832: K056832,
    k053244: K053244,
    k054000: K054000,
    palette: KonamiPalette,
    layer_colorbase: [u16; 4],
    sprite_colorbase: u16,
    back_colorbase: u16,

    // Persistent EEPROM
    eeprom: Er5911,

    // Sound subsystem
    sound_ram: [u8; 0x0800],
    k054321: K054321,
    k054539: K054539Port,
    sound_irq_pending: bool,
    sound_nmi_pending: bool,
    sound_sync_cycle: u64,
    k54539_cycle_accum: u64,
    k54539_buf: Vec<i16>,
    render_audio: bool,

    // Inputs & light guns
    port_inputs: u8,
    dip_upper: u8,
    gun_x: [u16; 2],
    gun_y: [u16; 2],
    gun_offscreen: [bool; 2],
    cursor_x: [f32; 2],
    cursor_y: [f32; 2],
    last_ptr_x: f32,
    last_ptr_y: f32,
}

impl LethalBoard {
    fn sync_k054539(&mut self, z80_cycle: u64) {
        if z80_cycle <= self.sound_sync_cycle {
            return;
        }
        let delta = z80_cycle - self.sound_sync_cycle;
        self.sound_sync_cycle = z80_cycle;
        self.k54539_cycle_accum += delta;

        let (gain_l, gain_r) = self.k054321.stereo_gains_q8();
        while self.k54539_cycle_accum >= Z80_CYCLES_PER_K54539_SAMPLE {
            self.k54539_cycle_accum -= Z80_CYCLES_PER_K54539_SAMPLE;
            if self.k054539.advance_timer(1.0 / 48_000.0) {
                self.sound_nmi_pending = true;
            }
            let (raw_ch0, raw_ch1) = self.k054539.step_sample_stereo(&self.sample_rom);
            if self.render_audio {
                // lethal.cpp routes K054539 ch0 -> right, ch1 -> left.
                let left = ((i32::from(raw_ch1) * gain_l) >> 8).clamp(-32768, 32767) as i16;
                let right = ((i32::from(raw_ch0) * gain_r) >> 8).clamp(-32768, 32767) as i16;
                self.k54539_buf.push(left);
                self.k54539_buf.push(right);
            }
        }
    }

    fn read_guns(&self, offset: usize) -> u8 {
        match offset {
            0 => (self.gun_x[0] >> 1) as u8,
            1 => {
                if self.gun_offscreen[0] || self.gun_y[0] <= 0x0B || self.gun_y[0] >= 0xE8 {
                    0
                } else {
                    (232 - self.gun_y[0]) as u8
                }
            }
            2 => (self.gun_x[1] >> 1) as u8,
            3 => {
                if self.gun_offscreen[1] || self.gun_y[1] <= 0x0B || self.gun_y[1] >= 0xE8 {
                    0
                } else {
                    (232 - self.gun_y[1]) as u8
                }
            }
            _ => 0,
        }
    }

    fn read_guns_aux(&self) -> u8 {
        let mut res = 0u8;
        if (self.gun_x[0] & 1) != 0 {
            res |= 0x80;
        }
        if (self.gun_x[1] & 1) != 0 {
            res |= 0x40;
        }
        res
    }

    fn read_dsw(&self) -> u8 {
        let mut v = self.dip_upper & 0xFC;
        if self.eeprom.do_read() {
            v |= 0x01;
        }
        if self.eeprom.ready_read() {
            v |= 0x02;
        }
        v
    }

    fn write_control2(&mut self, data: u8) {
        self.cur_control2 = data;
        // ER5911 lines: bit 0 = DI, bit 1 = CS (active high), bit 2 = CLK (active high).
        let di = (data & 0x01) != 0;
        let cs = (data & 0x02) != 0;
        let clk = (data & 0x04) != 0;
        self.eeprom.write_lines(cs, clk, di);
    }

    fn write_palette_control(&mut self, offset: usize, data: u8) {
        match offset {
            0 => {
                // 0x40C8: PCU1 (layers A, B)
                self.layer_colorbase[0] = u16::from(data & 0x07) * (1024 / 16);
                self.layer_colorbase[1] = u16::from((data >> 4) & 0x07) * (1024 / 16);
            }
            4 => {
                // 0x40CC: PCU2 (layers C, D)
                self.layer_colorbase[2] = u16::from(data & 0x07) * (1024 / 16);
                self.layer_colorbase[3] = u16::from((data >> 4) & 0x07) * (1024 / 16);
            }
            8 => {
                // 0x40D0: PCU3 (sprites, backdrop)
                self.sprite_colorbase = u16::from(data & 0x07) * (1024 / 64);
                self.back_colorbase = u16::from((data >> 4) & 0x07) * 1024 + 1023;
            }
            _ => {}
        }
    }
}

struct LethalMainBus<'a> {
    board: &'a mut LethalBoard,
}

impl Hd6309Bus for LethalMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x1FFF => {
                let bank = usize::from(self.board.main_bank & 0x1F);
                let off = bank * 0x2000 + a;
                self.board.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x2000..=0x3FFF => self.board.work_ram[a - 0x2000],
            // 0x4000..=0x43FF always overlays bank4000 (0x4080 watchdog, 0x40A0 nop).
            0x4090 => {
                self.board.sound_irq_pending = true;
                0
            }
            0x40D4..=0x40D7 => self.board.read_guns(a - 0x40D4),
            0x40D8 => self.board.read_dsw(),
            0x40D9 => self.board.port_inputs,
            0x40DB => self.board.read_guns_aux(),
            0x4000..=0x43FF => 0,
            // 0x4400..=0x7FFF banked by CBNK (cur_control2 bit 4).
            0x4400..=0x7FFF => {
                let off = a - 0x4000;
                if (self.board.cur_control2 & 0x10) != 0 {
                    self.board.palette.read_u8(off)
                } else {
                    match off {
                        0x0840..=0x084F => {
                            self.board.k053244.reg_r(off - 0x0840, &self.board.sprite_rom)
                        }
                        0x0880..=0x089F => self.board.k054000.read(off - 0x0880),
                        0x08C0..=0x08CF => self.board.k054321.main_read(off - 0x08C0),
                        0x1000..=0x17FF => self.board.k053244.ram_r(off - 0x1000),
                        0x2000..=0x27FF => self.board.k056832.ram_code_lo_r(off - 0x2000),
                        0x2800..=0x2FFF => self.board.k056832.ram_code_hi_r(off - 0x2800),
                        0x3000..=0x37FF => self.board.k056832.ram_attr_lo_r(off - 0x3000),
                        0x3800..=0x3FFF => self.board.k056832.ram_attr_hi_r(off - 0x3800),
                        _ => 0,
                    }
                }
            }
            0x8000..=0xFFFF => {
                let off = 0x38000 + (a - 0x8000);
                self.board.main_rom.get(off).copied().unwrap_or(0xFF)
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x2000..=0x3FFF => self.board.work_ram[a - 0x2000] = val,
            // 0x4000..=0x43FF always overlays bank4000.
            0x4000..=0x403F => self.board.k056832.write_u8(a - 0x4000, val),
            0x4040..=0x404F => self.board.k056832.b_write_u8(a - 0x4040, val),
            0x4090 => {
                self.board.sound_irq_pending = true;
            }
            0x40C4 => self.board.write_control2(val),
            0x40C8..=0x40D0 => self.board.write_palette_control(a - 0x40C8, val),
            0x40DC => self.board.main_bank = val & 0x1F,
            // 0x4400..=0x7FFF banked by CBNK (cur_control2 bit 4).
            0x4400..=0x7FFF => {
                let off = a - 0x4000;
                if (self.board.cur_control2 & 0x10) != 0 {
                    self.board.palette.write_u8(off, val);
                } else {
                    match off {
                        0x0840..=0x084F => self.board.k053244.reg_w(off - 0x0840, val),
                        0x0880..=0x089F => self.board.k054000.write(off - 0x0880, val),
                        0x08C0..=0x08CF => self.board.k054321.main_write(off - 0x08C0, val),
                        0x1000..=0x17FF => self.board.k053244.ram_w(off - 0x1000, val),
                        0x2000..=0x27FF => self.board.k056832.ram_code_lo_w(off - 0x2000, val),
                        0x2800..=0x2FFF => self.board.k056832.ram_code_hi_w(off - 0x2800, val),
                        0x3000..=0x37FF => self.board.k056832.ram_attr_lo_w(off - 0x3000, val),
                        0x3800..=0x3FFF => self.board.k056832.ram_attr_hi_w(off - 0x3800, val),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
}

struct LethalSoundBus<'a> {
    board: &'a mut LethalBoard,
}

impl Z80Bus for LethalSoundBus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x0000..=0xEFFF => self.board.sound_rom.get(usize::from(address)).copied().unwrap_or(0),
            0xF000..=0xF7FF => self.board.sound_ram[usize::from(address - 0xF000)],
            0xF800..=0xFA2F => {
                self.board.sync_k054539(at);
                self.board.k054539.read(address - 0xF800, &self.board.sample_rom)
            }
            0xFC00..=0xFC03 => self.board.k054321.sound_read(usize::from(address - 0xFC00)),
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0xF000..=0xF7FF => self.board.sound_ram[usize::from(address - 0xF000)] = value,
            0xF800..=0xFA2F => {
                self.board.sync_k054539(at);
                let rom = &self.board.sample_rom;
                self.board.k054539.write(address - 0xF800, value, rom);
            }
            0xFC00..=0xFC03 => self.board.k054321.sound_write(usize::from(address - 0xFC00), value),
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
        self.board.sound_irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.sound_irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.board.sound_irq_pending = false;
        0xFF
    }

    fn nmi(&mut self, at: u64) -> bool {
        self.board.sync_k054539(at);
        if self.board.sound_nmi_pending {
            self.board.sound_nmi_pending = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.board.sound_nmi_pending {
            return at;
        }
        // Check if K054539 timer IRQ (reg 0x22F bit 5) is enabled.
        if (self.board.k054539.reg_22f & 0x20) == 0 {
            return u64::MAX;
        }
        // Wake at next sample boundary (or at current cycle if overdue).
        let rem = Z80_CYCLES_PER_K54539_SAMPLE
            .saturating_sub(self.board.k54539_cycle_accum % Z80_CYCLES_PER_K54539_SAMPLE);
        let next = self.board.sound_sync_cycle.saturating_add(rem);
        next.max(at)
    }
}

/// Konami Lethal Enforcers (`GX191`) arcade board driver.
pub struct LethalDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: Hd6309Cpu,
    main_irq_hold: bool,
    sound_cpu: Z80Cpu,
    board: LethalBoard,
    surface: KonamiSurface,
    mixer: AudioMixer,
    audio_out: Vec<i16>,
    main_cycle_frac: f64,
    sound_cycle_frac: f64,
    samples_per_frame_q16: u64,
    sample_frac_q16: u64,
    frame_number: u64,
}

impl LethalDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set
            .region("maincpu")
            .ok_or_else(|| "missing required ROM region 'maincpu'".to_owned())?
            .to_vec();
        let sound_rom = rom_set
            .region("soundcpu")
            .ok_or_else(|| "missing required ROM region 'soundcpu'".to_owned())?
            .to_vec();
        let tile_rom = rom_set
            .region("k056832")
            .ok_or_else(|| "missing required ROM region 'k056832'".to_owned())?;
        let sprite_rom = rom_set
            .region("k053244")
            .ok_or_else(|| "missing required ROM region 'k053244'".to_owned())?
            .to_vec();
        let sample_rom = rom_set
            .region("k054539")
            .ok_or_else(|| "missing required ROM region 'k054539'".to_owned())?
            .to_vec();

        let tile_gfx = GfxBank::decode_k056832(tile_rom, K056832Bpp::Bpp8Le);
        let sprite_gfx = GfxBank::decode_k053244_6bpp(&sprite_rom);

        let shortname = rom_set.desc.shortname;
        let is_japan = shortname.eq_ignore_ascii_case("lethalenj");
        let is_euro = shortname.to_ascii_lowercase().starts_with("lethalene");

        let mut k056832 = K056832::new(tile_rom.len());
        k056832.use_ext_linescroll = true;

        let mut palette = KonamiPalette::new(0x2000, KonamiPalFormat::Xbgr555Be);
        // Disable built-in RGB shadow darkening so put_shadow_pixel only marks
        // surface.shadowed[]; we apply Lethal Enforcers' exact cyan shadow (R * 5/8)
        // in a dedicated pass right after K053244::draw_sprites.
        palette.multiplicative_shadow = false;
        palette.shadow_rgb = [[0, 0, 0]; 3];

        let mut eeprom = Er5911::new();
        if let Some(eep_rom) = rom_set.region("eeprom")
            && eep_rom.iter().any(|&b| b != 0)
        {
            eeprom.load(eep_rom);
        }

        let dip_upper = Self::compute_dip_upper(config, is_japan);

        let board = LethalBoard {
            main_rom,
            sound_rom,
            sprite_rom,
            sample_rom,
            tile_gfx,
            sprite_gfx,
            is_japan,
            is_euro,
            work_ram: [0; 0x2000],
            main_bank: 0,
            cur_control2: 0,
            k056832,
            k053244: K053244::new(0, -1),
            k054000: K054000::new(),
            palette,
            layer_colorbase: [0; 4],
            sprite_colorbase: 0,
            back_colorbase: 0,
            eeprom,
            sound_ram: [0; 0x0800],
            k054321: K054321::new(),
            k054539: K054539Port::new(),
            sound_irq_pending: false,
            sound_nmi_pending: false,
            sound_sync_cycle: 0,
            k54539_cycle_accum: 0,
            k54539_buf: Vec::with_capacity(2048),
            render_audio: true,
            port_inputs: 0xFF,
            dip_upper,
            gun_x: [160, 160],
            gun_y: [122, 122],
            gun_offscreen: [false, false],
            cursor_x: [0.5, 0.5],
            cursor_y: [0.5, 0.5],
            last_ptr_x: -1.0,
            last_ptr_y: -1.0,
        };

        let samples_per_frame_q16 =
            ((f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ) * 65536.0).round() as u64;

        let mut drv = Self {
            desc: rom_set.desc,
            config: *config,
            main_cpu: Hd6309Cpu::with_variant(Hd6309Variant::Hd6309),
            main_irq_hold: false,
            sound_cpu: crate::z80::power_on(),
            board,
            surface: KonamiSurface::new(SCREEN_W, SCREEN_H, ORIGIN_X, ORIGIN_Y),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_out: Vec::with_capacity(2048),
            main_cycle_frac: 0.0,
            sound_cycle_frac: 0.0,
            samples_per_frame_q16,
            sample_frac_q16: 0,
            frame_number: 0,
        };
        drv.reset();
        Ok(drv)
    }

    fn compute_dip_upper(config: &DriverConfig, is_japan: bool) -> u8 {
        if config.dip_a != 0 {
            return config.dip_a & 0xFC;
        }
        // DSW bits 7..2:
        // - bit 7: Sound Output (1 = Stereo, 0 = Mono)
        // - bit 6: Coin Mechanism (1 = Common, 0 = Independent)
        // - bit 5: Game Type (0 = Arcade default on US/EU, 1 = default on Japan)
        // - bit 4: Language (1 = English, 0 = Spanish)
        // - bits 3..2: unused (active-low -> 1)
        if is_japan { 0xFC } else { 0xDC }
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let sens = f32::from(self.config.analog_sensitivity_pct.clamp(25, 300)) / 100.0;
        let stick_speed = STICK_CURSOR_SPEED * sens;
        let dpad_speed = DPAD_CURSOR_SPEED * sens;

        // 1. Mouse / Pointer updates P1 cursor when on-screen and active.
        let ptr = input.pointer;
        let ptr_moved = (ptr.x - self.board.last_ptr_x).abs() > 1e-6
            || (ptr.y - self.board.last_ptr_y).abs() > 1e-6
            || ptr.dx.abs() > 1e-6
            || ptr.dy.abs() > 1e-6;
        if ptr.on_screen && (ptr_moved || ptr.left || ptr.right) {
            self.board.cursor_x[0] = ptr.x.clamp(0.0, 1.0);
            self.board.cursor_y[0] = ptr.y.clamp(0.0, 1.0);
            self.board.last_ptr_x = ptr.x;
            self.board.last_ptr_y = ptr.y;
        }

        // 2. Analog sticks (left + right) & D-pad update persistent cursor for P1 and P2.
        for p in 0..2 {
            let axes = input.axes[p];
            let lx = i32::from(axes[0]);
            let ly = i32::from(axes[1]);
            let rx = i32::from(axes[2]);
            let ry = i32::from(axes[3]);

            let norm_axis = |v: i32| -> f32 {
                if v.abs() <= STICK_DEADZONE { 0.0 } else { (v as f32 / 32767.0).clamp(-1.0, 1.0) }
            };
            let ax = (norm_axis(lx) + norm_axis(rx)).clamp(-1.0, 1.0);
            let ay = (norm_axis(ly) + norm_axis(ry)).clamp(-1.0, 1.0);
            // +Y on analog stick is UP (toward top of screen = decreasing cursor_y).
            self.board.cursor_x[p] = (self.board.cursor_x[p] + ax * stick_speed).clamp(0.0, 1.0);
            self.board.cursor_y[p] = (self.board.cursor_y[p] - ay * stick_speed).clamp(0.0, 1.0);

            let pad = input.pads[p];
            if pad.has(ArcadePad::LEFT) {
                self.board.cursor_x[p] = (self.board.cursor_x[p] - dpad_speed).clamp(0.0, 1.0);
            }
            if pad.has(ArcadePad::RIGHT) {
                self.board.cursor_x[p] = (self.board.cursor_x[p] + dpad_speed).clamp(0.0, 1.0);
            }
            if pad.has(ArcadePad::UP) {
                self.board.cursor_y[p] = (self.board.cursor_y[p] - dpad_speed).clamp(0.0, 1.0);
            }
            if pad.has(ArcadePad::DOWN) {
                self.board.cursor_y[p] = (self.board.cursor_y[p] + dpad_speed).clamp(0.0, 1.0);
            }

            // Convert normalized display cursor (0.0..=1.0, top-left origin) to raw MAME
            // LIGHTx_X / LIGHTx_Y port values (0..=255), applying PORT_REVERSE on lethalenj.
            let mut px = (self.board.cursor_x[p] * 255.0).round() as u32;
            let mut py = (self.board.cursor_y[p] * 255.0).round() as u32;
            if self.board.is_japan {
                px = 255 - px;
                py = 255 - py;
            }
            // Exact lethal.cpp macros:
            // GUNX(a) = ((port_x * 287) / 0xff) + 16
            // GUNY(a) = ((port_y * 223) / 0xff) + 10
            self.board.gun_x[p] = ((px * 287) / 255 + 16) as u16;
            self.board.gun_y[p] = ((py * 223) / 255 + 10) as u16;
        }

        // 3 & 4. Trigger & Reload / Off-screen shot + cabinet inputs (active low).
        let mut port = 0xFFu8;
        if input.pads[0].has(ArcadePad::COIN) {
            port &= !0x01;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            port &= !0x02;
        }
        if input.pads[0].has(ArcadePad::SERVICE) || input.pads[1].has(ArcadePad::SERVICE) {
            port &= !0x04;
        }
        if input.service_active
            || input.pads[0].has(ArcadePad::TEST)
            || input.pads[1].has(ArcadePad::TEST)
        {
            port &= !0x08;
        }
        if input.pads[0].has(ArcadePad::START) {
            port &= !0x40;
        }
        if input.pads[1].has(ArcadePad::START) {
            port &= !0x80;
        }

        for p in 0..2 {
            let trigger = input.triggers[p][1] > 32
                || input.pads[p].has(ArcadePad::BTN1)
                || (p == 0 && ptr.left);
            let reload = input.triggers[p][0] > 32
                || input.pads[p].has(ArcadePad::BTN2)
                || (p == 0 && ptr.right);
            self.board.gun_offscreen[p] = reload;
            if trigger || reload {
                port &= !(0x10 << p);
            }
        }
        self.board.port_inputs = port;

        if input.dip_a != 0 {
            self.board.dip_upper = input.dip_a & 0xFC;
        }
    }

    fn render_video(&mut self) {
        let reg0 = self.board.k056832.regs[0];
        if (reg0 & 0x10) != 0 {
            self.board.k056832.set_layer_offs(0, -4 - 167, 0);
            self.board.k056832.set_layer_offs(1, -2 - 167, 0);
            self.board.k056832.set_layer_offs(2, -167, 0);
            self.board.k056832.set_layer_offs(3, 2 - 167, 0);
        } else {
            self.board.k056832.set_layer_offs(0, -4, 0);
            self.board.k056832.set_layer_offs(1, -2, 0);
            self.board.k056832.set_layer_offs(2, 0, 0);
            self.board.k056832.set_layer_offs(3, 2, 0);
        }

        if (reg0 & 0x20) != 0 {
            self.board.k053244.dx = 0;
            self.board.k053244.dy = 1;
        } else {
            self.board.k053244.dx = 0;
            self.board.k053244.dy = -1;
        }

        let bg = self.board.palette.get(usize::from(self.board.back_colorbase));
        self.surface.clear(bg);

        let layer_cb = self.board.layer_colorbase;
        let tile_cb = |layer: usize,
                       code: usize,
                       raw_color: usize,
                       flip_x: bool,
                       flip_y: bool,
                       _attr: u16|
         -> K056832Tile {
            K056832Tile {
                code,
                color: usize::from(layer_cb[layer]) + ((raw_color & 0x3C) << 2),
                flip_x,
                flip_y,
                category: 0,
            }
        };

        // Background layers D (3), C (2), B (1) with priority bitmasks 1, 2, 4.
        self.board.k056832.draw_layer(
            &mut self.surface,
            3,
            &self.board.tile_gfx,
            &self.board.palette,
            false,
            None,
            1,
            0xFF,
            tile_cb,
        );
        self.board.k056832.draw_layer(
            &mut self.surface,
            2,
            &self.board.tile_gfx,
            &self.board.palette,
            false,
            None,
            2,
            0xFF,
            tile_cb,
        );
        self.board.k056832.draw_layer(
            &mut self.surface,
            1,
            &self.board.tile_gfx,
            &self.board.palette,
            false,
            None,
            4,
            0xFF,
            tile_cb,
        );

        // K053244 6bpp sprites.
        let spr_base = usize::from(self.board.sprite_colorbase);
        self.board.k053244.draw_sprites(
            &mut self.surface,
            &self.board.sprite_gfx,
            &self.board.palette,
            |code, color_byte| {
                let prio_mask = match color_byte & 0x30 {
                    0x00 => 0x00,
                    0x10 => 0xF0,
                    0x20 => 0xFC,
                    _ => 0xFE,
                };
                K053244Sprite {
                    code: code & 0x3FFF,
                    color: spr_base + usize::from(color_byte & 0x0F),
                    prio_mask,
                }
            },
        );

        // Apply Lethal Enforcers cyan shadow (only R channel dimmed to 5/8) on all shadowed pixels.
        let rgba = self.surface.fb.rgba_mut();
        for (idx, &flag) in self.surface.shadowed.iter().enumerate() {
            if flag != 0 {
                let off = idx * 4;
                rgba[off] = ((u16::from(rgba[off]) * 5) >> 3) as u8;
            }
        }

        // Force layer A (0) on top of sprites and shadows.
        self.board.k056832.draw_layer(
            &mut self.surface,
            0,
            &self.board.tile_gfx,
            &self.board.palette,
            false,
            None,
            0,
            0xFF,
            tile_cb,
        );

        // Post-render cabinet mirror orientation correction so output is always upright & unmirrored:
        // - lethalenj: ORIENTATION_FLIP_X (horizontal flip)
        // - all other lethalen* sets: ORIENTATION_FLIP_Y (vertical flip)
        let w = SCREEN_W as usize;
        let h = SCREEN_H as usize;
        let buf = self.surface.fb.rgba_mut();
        if self.board.is_japan {
            for y in 0..h {
                let row = y * w * 4;
                for x in 0..(w / 2) {
                    let a = row + x * 4;
                    let b = row + (w - 1 - x) * 4;
                    for c in 0..4 {
                        buf.swap(a + c, b + c);
                    }
                }
            }
        } else {
            let row_bytes = w * 4;
            for y in 0..(h / 2) {
                let top = y * row_bytes;
                let bot = (h - 1 - y) * row_bytes;
                let (head, tail) = buf.split_at_mut(bot);
                head[top..top + row_bytes].swap_with_slice(&mut tail[..row_bytes]);
            }
        }
    }
}

impl ArcadeDriver for LethalDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let region = if self.board.is_japan {
            "Japan (FLIP_X)"
        } else if self.board.is_euro {
            "Europe (FLIP_Y)"
        } else {
            "USA (FLIP_Y)"
        };
        format!(
            "Konami GX191 ({region}): HD6309E @ 3.00 MHz, Z80 @ 6.00 MHz, K056832, K053244, K054000, K054321, K054539"
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        self.sample_frac_q16 += self.samples_per_frame_q16;
        let out_frames = (self.sample_frac_q16 >> 16) as usize;
        self.sample_frac_q16 &= 0xFFFF;

        self.board.render_audio = render_audio;
        self.board.k54539_buf.clear();
        if render_audio {
            self.mixer.begin_frame(out_frames);
        }

        let main_per_line = scale_cycles(
            MAIN_CLOCK_HZ / REFRESH_HZ / (TOTAL_SCANLINES as f64),
            self.config.cpu_speed_percent,
        );
        let sound_per_line = SOUND_CLOCK_HZ / REFRESH_HZ / (TOTAL_SCANLINES as f64);

        for scanline in 0..TOTAL_SCANLINES {
            if scanline == VBLANK_SCANLINE && self.board.k056832.is_irq_enabled(0) {
                self.main_irq_hold = true;
                self.main_cpu.set_irq(true);
            }

            // Step HD6309E main CPU.
            self.main_cycle_frac += main_per_line;
            while self.main_cycle_frac >= 1.0 {
                let will_take_irq = self.main_irq_hold && (self.main_cpu.cc & hd6309_cc::I) == 0;
                let cyc = {
                    let mut bus = LethalMainBus { board: &mut self.board };
                    self.main_cpu.step(&mut bus)
                };
                if will_take_irq {
                    self.main_irq_hold = false;
                    self.main_cpu.set_irq(false);
                }
                self.main_cycle_frac -= f64::from(cyc);
            }

            // Step Z80 sound CPU + K054539.
            self.sound_cycle_frac += sound_per_line;
            let z80_budget = self.sound_cycle_frac.floor() as u64;
            if z80_budget > 0 {
                self.sound_cycle_frac -= z80_budget as f64;
                let target = self.sound_cpu.cycles().saturating_add(z80_budget);
                let mut bus = LethalSoundBus { board: &mut self.board };
                self.sound_cpu.run(&mut bus, target);
                let end_cyc = self.sound_cpu.cycles();
                self.board.sync_k054539(end_cyc);
            }
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.mixer.mix_resampled_stereo(&self.board.k54539_buf, 256);
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }
        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.board.work_ram.fill(0);
        self.board.main_bank = 0;
        self.board.cur_control2 = 0;
        self.board.k056832.reset();
        self.board.k053244.reset();
        self.board.k054000.reset();
        self.board.palette.reset();
        self.board.palette.multiplicative_shadow = false;
        self.board.palette.shadow_rgb = [[0, 0, 0]; 3];
        self.board.layer_colorbase = [0; 4];
        self.board.sprite_colorbase = 0;
        self.board.back_colorbase = 0;
        self.board.eeprom.reset_bus();

        self.board.sound_ram.fill(0);
        self.board.k054321.reset();
        // Default to unity stereo active until the game's boot code programs volume.
        self.board.k054321.active = 3;
        self.board.k054321.volume = 40;
        self.board.k054539.reset();
        self.board.sound_irq_pending = false;
        self.board.sound_nmi_pending = false;
        self.board.k54539_cycle_accum = 0;
        self.board.k54539_buf.clear();

        self.board.cursor_x = [0.5, 0.5];
        self.board.cursor_y = [0.5, 0.5];
        self.board.last_ptr_x = -1.0;
        self.board.last_ptr_y = -1.0;
        self.board.gun_offscreen = [false, false];

        self.main_irq_hold = false;
        self.main_cpu.set_irq(false);
        self.main_cpu.set_firq(false);
        self.main_cpu.set_nmi(false);
        {
            let mut bus = LethalMainBus { board: &mut self.board };
            self.main_cpu.reset(&mut bus);
        }
        self.sound_cpu.reset();
        self.board.sound_sync_cycle = self.sound_cpu.cycles();

        self.mixer.reset();
        self.audio_out.clear();
        self.main_cycle_frac = 0.0;
        self.sound_cycle_frac = 0.0;
        self.sample_frac_q16 = 0;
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
        self.board.dip_upper = Self::compute_dip_upper(config, self.board.is_japan);
    }

    fn fast_boot_frames(&self) -> usize {
        240
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"LTHL", 1, |io, _| {
            self.main_cpu.state(io);
            self.main_irq_hold.state(io);
            self.sound_cpu.state(io);

            io.bytes(&mut self.board.work_ram);
            self.board.main_bank.state(io);
            self.board.cur_control2.state(io);

            self.board.k056832.state(io);
            self.board.k053244.state(io);
            self.board.k054000.state(io);
            self.board.palette.state(io);
            for v in &mut self.board.layer_colorbase {
                v.state(io);
            }
            self.board.sprite_colorbase.state(io);
            self.board.back_colorbase.state(io);

            self.board.eeprom.state(io);

            io.bytes(&mut self.board.sound_ram);
            self.board.k054321.state(io);
            self.board.k054539.state(io);
            self.board.sound_irq_pending.state(io);
            self.board.sound_nmi_pending.state(io);
            self.board.sound_sync_cycle.state(io);
            self.board.k54539_cycle_accum.state(io);

            self.board.port_inputs.state(io);
            self.board.dip_upper.state(io);
            for v in &mut self.board.gun_x {
                v.state(io);
            }
            for v in &mut self.board.gun_y {
                v.state(io);
            }
            for v in &mut self.board.gun_offscreen {
                v.state(io);
            }
            for v in &mut self.board.cursor_x {
                v.state(io);
            }
            for v in &mut self.board.cursor_y {
                v.state(io);
            }
            self.board.last_ptr_x.state(io);
            self.board.last_ptr_y.state(io);

            self.mixer.state(io);
            self.main_cycle_frac.state(io);
            self.sound_cycle_frac.state(io);
            self.sample_frac_q16.state(io);
            self.frame_number.state(io);

            if io.loading() {
                self.board.palette.multiplicative_shadow = false;
                self.board.palette.shadow_rgb = [[0, 0, 0]; 3];
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.board.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.board.eeprom.load(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.work_ram)
    }
}

/// Constructs a Konami Lethal Enforcers (`GX191`) arcade board driver.
///
/// # Errors
/// Returns an error if any required ROM region (`maincpu`, `soundcpu`, `k056832`,
/// `k053244`, or `k054539`) is missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(LethalDriver::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use super::super::roms::LETHAL_ROM_SETS;
    use super::*;

    fn make_synthetic_board(is_japan: bool) -> LethalBoard {
        let mut main_rom = vec![0x12u8; 0x40000]; // HD6309 NOP
        // Reset vector at 0x3FFFE -> 0x8000 (infinite BRA -2 loop: 0x20, 0xFE)
        main_rom[0x38000] = 0x20;
        main_rom[0x38001] = 0xFE;
        main_rom[0x3FFFE] = 0x80;
        main_rom[0x3FFFF] = 0x00;

        let mut palette = KonamiPalette::new(0x2000, KonamiPalFormat::Xbgr555Be);
        palette.multiplicative_shadow = false;
        palette.shadow_rgb = [[0, 0, 0]; 3];

        let mut k056832 = K056832::new(0x4000);
        k056832.use_ext_linescroll = true;

        LethalBoard {
            main_rom,
            sound_rom: vec![0x76u8; 0x10000], // Z80 HALT
            sprite_rom: vec![0u8; 0x400],
            sample_rom: vec![0u8; 0x400],
            tile_gfx: GfxBank::decode_k056832(&[0u8; 0x400], K056832Bpp::Bpp8Le),
            sprite_gfx: GfxBank::decode_k053244_6bpp(&[0u8; 0x400]),
            is_japan,
            is_euro: false,
            work_ram: [0; 0x2000],
            main_bank: 0,
            cur_control2: 0,
            k056832,
            k053244: K053244::new(0, -1),
            k054000: K054000::new(),
            palette,
            layer_colorbase: [0; 4],
            sprite_colorbase: 0,
            back_colorbase: 0,
            eeprom: Er5911::new(),
            sound_ram: [0; 0x0800],
            k054321: K054321::new(),
            k054539: K054539Port::new(),
            sound_irq_pending: false,
            sound_nmi_pending: false,
            sound_sync_cycle: 0,
            k54539_cycle_accum: 0,
            k54539_buf: Vec::new(),
            render_audio: false,
            port_inputs: 0xFF,
            dip_upper: if is_japan { 0xFC } else { 0xDC },
            gun_x: [160, 160],
            gun_y: [122, 122],
            gun_offscreen: [false, false],
            cursor_x: [0.5, 0.5],
            cursor_y: [0.5, 0.5],
            last_ptr_x: -1.0,
            last_ptr_y: -1.0,
        }
    }

    #[test]
    fn gun_coordinates_and_reload_match_mame_formulas() {
        let mut drv = LethalDriver {
            desc: LETHAL_ROM_SETS[0],
            config: DriverConfig::default(),
            main_cpu: Hd6309Cpu::with_variant(Hd6309Variant::Hd6309),
            main_irq_hold: false,
            sound_cpu: crate::z80::power_on(),
            board: make_synthetic_board(false),
            surface: KonamiSurface::new(SCREEN_W, SCREEN_H, ORIGIN_X, ORIGIN_Y),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_out: Vec::new(),
            main_cycle_frac: 0.0,
            sound_cycle_frac: 0.0,
            samples_per_frame_q16: 0,
            sample_frac_q16: 0,
            frame_number: 0,
        };

        // Pointer center with left click asserts P1 trigger and computes center gun coords.
        let mut inp = FrameInput::default();
        inp.pointer.on_screen = true;
        inp.pointer.x = 0.5;
        inp.pointer.y = 0.5;
        inp.pointer.left = true;
        drv.update_inputs(&inp);
        assert_eq!(drv.board.port_inputs & 0x10, 0);
        // px = 128, py = 128 -> GUNX = (128*287)/255 + 16 = 160, GUNY = (128*223)/255 + 10 = 121
        assert_eq!(drv.board.read_guns(0), 80);
        assert_eq!(drv.board.read_guns(1), 232 - 121);

        // Reload (right click) asserts trigger AND reports off-screen Y = 0.
        inp.pointer.left = false;
        inp.pointer.right = true;
        drv.update_inputs(&inp);
        assert_eq!(drv.board.port_inputs & 0x10, 0);
        assert_eq!(drv.board.read_guns(1), 0);

        // Analog stick +Y moves cursor UP (decreasing cursor_y).
        let mut inp2 = FrameInput::default();
        inp2.axes[0][1] = 32767;
        let y_before = drv.board.cursor_y[0];
        drv.update_inputs(&inp2);
        assert!(drv.board.cursor_y[0] < y_before);
    }

    #[test]
    fn cbnk_switches_palette_and_devices_and_savestate_roundtrips() {
        let mut drv = LethalDriver {
            desc: LETHAL_ROM_SETS[0],
            config: DriverConfig::default(),
            main_cpu: Hd6309Cpu::with_variant(Hd6309Variant::Hd6309),
            main_irq_hold: false,
            sound_cpu: crate::z80::power_on(),
            board: make_synthetic_board(false),
            surface: KonamiSurface::new(SCREEN_W, SCREEN_H, ORIGIN_X, ORIGIN_Y),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_out: Vec::new(),
            main_cycle_frac: 0.0,
            sound_cycle_frac: 0.0,
            samples_per_frame_q16: 48_000_000,
            sample_frac_q16: 0,
            frame_number: 0,
        };
        drv.reset();

        {
            let mut bus = LethalMainBus { board: &mut drv.board };
            // CBNK = 1 -> write palette entry 0x0200 (byte offset 0x0400) = 0x7FFF (white)
            bus.write(0x40C4, 0x10);
            bus.write(0x4400, 0x7F);
            bus.write(0x4401, 0xFF);
            assert_eq!(bus.read(0x4400), 0x7F);
            assert_eq!(bus.read(0x4401), 0xFF);
            // CBNK = 0 -> write K053245 sprite RAM at 0x5000
            bus.write(0x40C4, 0x00);
            bus.write(0x5000, 0xAB);
            assert_eq!(bus.read(0x5000), 0xAB);
        }
        assert_eq!(drv.board.palette.get(0x0200), [255, 255, 255, 255]);

        let mut save_io = StateIo::save();
        drv.state(&mut save_io);
        let bytes = save_io.into_bytes();

        let mut restored = LethalDriver {
            desc: LETHAL_ROM_SETS[0],
            config: DriverConfig::default(),
            main_cpu: Hd6309Cpu::with_variant(Hd6309Variant::Hd6309),
            main_irq_hold: false,
            sound_cpu: crate::z80::power_on(),
            board: make_synthetic_board(false),
            surface: KonamiSurface::new(SCREEN_W, SCREEN_H, ORIGIN_X, ORIGIN_Y),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_out: Vec::new(),
            main_cycle_frac: 0.0,
            sound_cycle_frac: 0.0,
            samples_per_frame_q16: 48_000_000,
            sample_frac_q16: 0,
            frame_number: 0,
        };
        let mut load_io = StateIo::load(bytes);
        restored.state(&mut load_io);
        assert!(load_io.failed().is_none());
        assert_eq!(restored.board.palette.get(0x0200), [255, 255, 255, 255]);
        assert_eq!(restored.board.k053244.ram_r(0), 0xAB);
    }
}
