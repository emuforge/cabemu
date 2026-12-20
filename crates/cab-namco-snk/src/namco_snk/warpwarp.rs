//! Namco Warp & Warp / Gee Bee / Bomb Bee / Cutie Q / Navarone / Kaitei / SOS
//! arcade board driver (`namco/warpwarp.cpp`, `warpwarp_v.cpp`, `warpwarp_a.cpp`, `geebee.cpp`).
//!
//! Hardware architecture:
//! - CPU: Intel 8080 at `2.048 MHz` (`18.432 MHz / 9`, `forge-i8080`);
//! - Video: `272x224` (`60.606 Hz`, vertical `Rotate90`), `34x28` 1bpp character tilemap
//!   (monochrome/3-level on Gee Bee/Navarone/SOS/Kaitei; resistor-weighted 8-bit RGB color RAM
//!   on Bomb Bee/Cutie Q/Warp & Warp) plus hardware ball sprite;
//! - Sound: exact ported Gee Bee single-channel V-counter/LFSR sound (`8 kHz`, `geebee.cpp`,
//!   GPL-2.0+) and Warp & Warp dual-channel music + V-counter/LFSR sound (`192 kHz`,
//!   `warpwarp_a.cpp`, GPL-2.0+), resampled via `AudioMixer::mix_resampled_mono`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_i8080::{Bus as I8080Bus, Cpu as I8080};
use forge_state::{StateIo, Stateful};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Namco Warp & Warp / Gee Bee family.
pub const DRIVER_ID: &str = "warpwarp";

const SCREEN_W: usize = 272;
const SCREEN_H: usize = 224;
const CPU_CYCLES_PER_FRAME: u64 = 33_792; // 2.048 MHz / 60.606060 Hz
const SLICES_PER_FRAME: usize = 64;
const MASTER_CLOCK_HZ: u64 = 18_432_000;
const CLOCK_16H: u64 = MASTER_CLOCK_HZ / 3 / 2 / 16; // 192,000 Hz
const CLOCK_1V: u64 = MASTER_CLOCK_HZ / 3 / 2 / 384; // 8,000 Hz
const REFRESH_HZ_NUM: u64 = MASTER_CLOCK_HZ / 3;
const REFRESH_HZ_DEN: u64 = 384 * 264;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WarpVariant {
    GeeBee,
    Sos,
    Navarone,
    Kaitei,
    KaiteiN,
    BombBee,
    CutieQ,
    WarpWarp,
    WarpWarpR,
}

impl WarpVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "geebee" | "geebeea" | "geebeeb" | "geebeeg" => Self::GeeBee,
            "sos" => Self::Sos,
            "navarone" => Self::Navarone,
            "kaitei" => Self::Kaitei,
            "kaitein" => Self::KaiteiN,
            "bombbee" => Self::BombBee,
            "cutieq" => Self::CutieQ,
            "warpwarpr" | "warpwarpr2" => Self::WarpWarpR,
            _ => Self::WarpWarp,
        }
    }

    const fn is_color_board(self) -> bool {
        matches!(self, Self::BombBee | Self::CutieQ | Self::WarpWarp | Self::WarpWarpR)
    }

    const fn is_warpwarp_map(self) -> bool {
        matches!(self, Self::WarpWarp | Self::WarpWarpR)
    }

    const fn handle_joystick(self) -> bool {
        matches!(
            self,
            Self::Sos | Self::Navarone | Self::KaiteiN | Self::WarpWarp | Self::WarpWarpR
        )
    }

    const fn ball_spec(self) -> (u16, i32, i32) {
        match self {
            Self::GeeBee | Self::Navarone => (1, 4, 4),
            Self::Sos => (0, 4, 2),
            Self::Kaitei | Self::KaiteiN => (8, 1, 16),
            Self::BombBee | Self::CutieQ | Self::WarpWarp | Self::WarpWarpR => (0x200, 4, 4),
        }
    }
}

/// Exact port of MAME `geebee.cpp` (`GPL-2.0+`, Juergen Buchmueller) and
/// `warpwarp_a.cpp` (`GPL-2.0+`, Juergen Buchmueller) discrete sound circuits.
#[derive(Clone, Debug)]
struct WarpSound {
    is_warp: bool,
    decay: Vec<i16>,
    sound_latch: u8,
    music1_latch: u8,
    music2_latch: u8,
    sound_signal: i16,
    sound_volume: u16,
    music_signal: i16,
    music_volume: u16,
    noise: u16,
    vcarry: i32,
    vcount: u32,
    mcarry: i32,
    mcount: u32,
    // Fractional accumulators for decay timers at native sample clock
    sound_decay_accum: u64,
    sound_decay_period_num: u64,
    music_decay_accum: u64,
    music_decay_period_num: u64,
}

impl WarpSound {
    fn new(is_warp: bool) -> Self {
        let mut decay = vec![0i16; 32768];
        for i in 0..32768usize {
            let v = (32767.0 / (i as f64 / 4096.0).exp()) as i16;
            decay[32767 - i] = v;
        }
        Self {
            is_warp,
            decay,
            sound_latch: 0,
            music1_latch: 0,
            music2_latch: 0,
            sound_signal: 0,
            sound_volume: 0,
            music_signal: 0,
            music_volume: 0,
            noise: 0,
            vcarry: 0,
            vcount: 0,
            mcarry: 0,
            mcount: 0,
            sound_decay_accum: 0,
            sound_decay_period_num: 1,
            music_decay_accum: 0,
            music_decay_period_num: 1,
        }
    }

    fn reset(&mut self) {
        self.sound_latch = 0;
        self.music1_latch = 0;
        self.music2_latch = 0;
        self.sound_signal = 0;
        self.sound_volume = 0;
        self.music_signal = 0;
        self.music_volume = 0;
        self.noise = 0;
        self.vcarry = 0;
        self.vcount = 0;
        self.mcarry = 0;
        self.mcount = 0;
        self.sound_decay_accum = 0;
        self.music_decay_accum = 0;
    }

    fn sound_w(&mut self, data: u8) {
        self.sound_latch = data & 0x0F;
        self.sound_volume = 0x7FFF;
        self.noise = 0;
        self.sound_decay_accum = 0;
        // Scaled against fixed-point denominator 100_000 * sample_rate
        if self.is_warp {
            // warpwarp_a.cpp: 32768 / (0.9585 or 1.9170) Hz -> ticks per 192 kHz sample
            self.sound_decay_period_num =
                if (self.sound_latch & 8) != 0 { 95_850 } else { 191_700 };
        } else {
            // geebee.cpp: 32768 / (0.14058 or 0.29060) Hz -> ticks per 8 kHz sample
            self.sound_decay_period_num = if (self.sound_latch & 8) != 0 { 14_058 } else { 29_060 };
        }
    }

    fn music1_w(&mut self, data: u8) {
        self.music1_latch = data & 0x3F;
    }

    fn music2_w(&mut self, data: u8) {
        self.music2_latch = data & 0x3F;
        self.music_volume = 0x7FFF;
        self.music_decay_accum = 0;
        self.music_decay_period_num =
            if (self.music2_latch & 0x10) != 0 { 95_850 } else { 300_330 };
    }

    fn tick_geebee_8khz(&mut self) -> i16 {
        let out = self.sound_signal;
        // Advance volume decay timer: rate = 32768 * 100_000 / period_num Hz vs 8000 Hz clock
        if self.sound_volume > 0 {
            self.sound_decay_accum += 32_768 * 100_000;
            let denom = CLOCK_1V * self.sound_decay_period_num.max(1);
            let steps = (self.sound_decay_accum / denom) as u16;
            self.sound_decay_accum %= denom;
            self.sound_volume = self.sound_volume.saturating_sub(steps);
        }

        self.vcount = self.vcount.wrapping_add(1);
        if (self.vcount & 3) == 2 {
            let fb = u16::from((self.noise & 1) == ((self.noise >> 10) & 1));
            self.noise = (self.noise << 1) | fb;
        }
        let vol = self.decay[usize::from(self.sound_volume & 0x7FFF)];
        self.sound_signal = match self.sound_latch & 7 {
            0 => {
                if (self.vcount & 0x04) != 0 {
                    vol
                } else {
                    0
                }
            }
            1 => {
                if (self.vcount & 0x08) != 0 {
                    vol
                } else {
                    0
                }
            }
            2 => {
                if (self.vcount & 0x10) != 0 {
                    vol
                } else {
                    0
                }
            }
            3 => {
                if (self.vcount & 0x20) != 0 {
                    vol
                } else {
                    0
                }
            }
            4 => {
                if (self.vcount & 0x01) == 0 && (self.vcount & 0x10) == 0 {
                    vol
                } else {
                    0
                }
            }
            5 => {
                if (self.vcount & 0x02) == 0 && (self.vcount & 0x20) == 0 {
                    vol
                } else {
                    0
                }
            }
            6 => {
                if (self.vcount & 0x04) == 0 && (self.vcount & 0x40) == 0 {
                    vol
                } else {
                    0
                }
            }
            _ => {
                if (self.noise & 0x8000) != 0 {
                    vol
                } else {
                    0
                }
            }
        };
        out
    }

    fn tick_warpwarp_192khz(&mut self) -> i16 {
        let out = ((i32::from(self.sound_signal) + i32::from(self.music_signal)) >> 1) as i16;

        if self.sound_volume > 0 {
            self.sound_decay_accum += 32_768 * 100_000;
            let denom = CLOCK_16H * self.sound_decay_period_num.max(1);
            let steps = (self.sound_decay_accum / denom) as u16;
            self.sound_decay_accum %= denom;
            self.sound_volume = self.sound_volume.saturating_sub(steps);
        }
        if self.music_volume > 0 {
            self.music_decay_accum += 32_768 * 100_000;
            let denom = CLOCK_16H * self.music_decay_period_num.max(1);
            let steps = (self.music_decay_accum / denom) as u16;
            self.music_decay_accum %= denom;
            self.music_volume = self.music_volume.saturating_sub(steps);
        }

        let m_step = (CLOCK_16H as i32) / (4 * (64 - i32::from(self.music1_latch)));
        self.mcarry -= m_step;
        while self.mcarry < 0 {
            self.mcarry += CLOCK_16H as i32;
            self.mcount = self.mcount.wrapping_add(1);
            let mvol = self.decay[usize::from(self.music_volume & 0x7FFF)];
            self.music_signal =
                if (self.mcount & u32::from(!self.music2_latch) & 15) != 0 { mvol } else { 0 };
            if (self.music2_latch & 32) != 0 && (self.noise & 0x8000) != 0 {
                self.music_signal = mvol;
            }
        }

        self.vcarry -= CLOCK_1V as i32;
        while self.vcarry < 0 {
            self.vcarry += CLOCK_16H as i32;
            self.vcount = self.vcount.wrapping_add(1);
            if (self.vcount & 3) == 2 {
                let fb = u16::from((self.noise & 1) == ((self.noise >> 10) & 1));
                self.noise = (self.noise << 1) | fb;
            }
            let svol = self.decay[usize::from(self.sound_volume & 0x7FFF)];
            self.sound_signal = match self.sound_latch & 7 {
                0 => {
                    if (self.vcount & 0x04) != 0 {
                        svol
                    } else {
                        0
                    }
                }
                1 => {
                    if (self.vcount & 0x08) != 0 {
                        svol
                    } else {
                        0
                    }
                }
                2 => {
                    if (self.vcount & 0x10) != 0 {
                        svol
                    } else {
                        0
                    }
                }
                3 => {
                    if (self.vcount & 0x20) != 0 {
                        svol
                    } else {
                        0
                    }
                }
                4 => {
                    if (self.vcount & 0x01) == 0 && (self.vcount & 0x10) == 0 {
                        svol
                    } else {
                        0
                    }
                }
                5 => {
                    if (self.vcount & 0x02) == 0 && (self.vcount & 0x20) == 0 {
                        svol
                    } else {
                        0
                    }
                }
                6 => {
                    if (self.vcount & 0x04) == 0 && (self.vcount & 0x40) == 0 {
                        svol
                    } else {
                        0
                    }
                }
                _ => {
                    if (self.noise & 0x8000) != 0 {
                        svol
                    } else {
                        0
                    }
                }
            };
        }
        out
    }
}

impl Stateful for WarpSound {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"WSND", 1, |io, _| {
            self.sound_latch.state(io);
            self.music1_latch.state(io);
            self.music2_latch.state(io);
            self.sound_signal.state(io);
            self.sound_volume.state(io);
            self.music_signal.state(io);
            self.music_volume.state(io);
            self.noise.state(io);
            self.vcarry.state(io);
            self.vcount.state(io);
            self.mcarry.state(io);
            self.mcount.state(io);
            self.sound_decay_accum.state(io);
            self.sound_decay_period_num.state(io);
            self.music_decay_accum.state(io);
            self.music_decay_period_num.state(io);
        });
    }
}

struct WarpBus<'a> {
    variant: WarpVariant,
    rom: &'a [u8],
    gfx1: &'a [u8],
    ram: &'a mut [u8; 0x400],
    vram: &'a mut [u8; 0x800],
    sound: &'a mut WarpSound,
    ball_h: &'a mut u8,
    ball_v: &'a mut u8,
    ball_on: &'a mut bool,
    geebee_bgw: &'a mut bool,
    flip_screen: &'a mut bool,
    irq_line: &'a mut bool,
    in_sw0: u8,
    in_sw1: u8,
    in_dsw: u8,
    in_vol1: u8,
    in_vol2: u8,
}

impl WarpBus<'_> {
    fn geebee_in_r(&self, offset: u16) -> u8 {
        match offset & 3 {
            0 => self.in_sw0,
            1 => self.in_sw1,
            2 => self.in_dsw,
            _ => {
                let res = if *self.flip_screen { self.in_vol2 } else { self.in_vol1 };
                if self.variant.handle_joystick() {
                    if (res & 2) != 0 {
                        0x9F
                    } else if (res & 1) != 0 {
                        0x0F
                    } else {
                        0x60
                    }
                } else {
                    res
                }
            }
        }
    }

    fn geebee_out6_w(&mut self, offset: u16, val: u8) {
        match offset & 3 {
            0 => *self.ball_h = val,
            1 => *self.ball_v = val,
            3 => self.sound.sound_w(val),
            _ => {}
        }
    }

    fn latch_w(&mut self, offset: u16, val: u8) {
        let bit = (offset & 7) as u8;
        let state = (val & 1) != 0;
        match bit {
            5 if !self.variant.is_color_board() => *self.geebee_bgw = state,
            6 => {
                *self.ball_on = state;
                if !state {
                    *self.irq_line = false;
                }
            }
            7 => *self.flip_screen = state,
            _ => {}
        }
    }

    fn warpwarp_vol_r(&self) -> u8 {
        let res = if *self.flip_screen { self.in_vol2 } else { self.in_vol1 };
        if self.variant.handle_joystick() {
            if (res & 1) != 0 {
                0x0F
            } else if (res & 2) != 0 {
                0x3F
            } else if (res & 4) != 0 {
                0x6F
            } else if (res & 8) != 0 {
                0x9F
            } else {
                0xFF
            }
        } else {
            res
        }
    }

    fn warpwarp_out0_w(&mut self, offset: u16, val: u8) {
        match offset & 3 {
            0 => *self.ball_h = val,
            1 => *self.ball_v = val,
            2 => self.sound.sound_w(val),
            _ => {}
        }
    }
}

impl I8080Bus for WarpBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        if !self.variant.is_color_board() {
            match addr {
                0x0000..=0x1FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0x2000..=0x27FF => self.vram[usize::from(addr & 0x3FF)],
                0x3000..=0x37FF => {
                    self.gfx1.get(usize::from(addr - 0x3000)).copied().unwrap_or(0xFF)
                }
                0x4000..=0x40FF => self.ram[usize::from(addr - 0x4000)],
                0x5000..=0x53FF => self.geebee_in_r(addr - 0x5000),
                _ => 0xFF,
            }
        } else if self.variant.is_warpwarp_map() {
            match addr {
                0x0000..=0x3FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0x4000..=0x47FF => self.vram[usize::from(addr - 0x4000)],
                0x4800..=0x4FFF => {
                    self.gfx1.get(usize::from(addr - 0x4800)).copied().unwrap_or(0xFF)
                }
                0x8000..=0x83FF => self.ram[usize::from(addr - 0x8000)],
                0xC000..=0xC00F => (self.in_sw0 >> (addr & 7)) & 1,
                0xC010..=0xC01F => self.warpwarp_vol_r(),
                0xC020..=0xC02F => (self.in_dsw >> (addr & 7)) & 1,
                _ => 0xFF,
            }
        } else {
            match addr {
                0x0000..=0x1FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0x2000..=0x23FF => self.ram[usize::from(addr - 0x2000)],
                0x4000..=0x47FF => self.vram[usize::from(addr - 0x4000)],
                0x4800..=0x4FFF => {
                    self.gfx1.get(usize::from(addr - 0x4800)).copied().unwrap_or(0xFF)
                }
                0x6000..=0x600F => (self.in_sw0 >> (addr & 7)) & 1,
                0x6010..=0x601F => self.warpwarp_vol_r(),
                0x6020..=0x602F => (self.in_dsw >> (addr & 7)) & 1,
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        if !self.variant.is_color_board() {
            match addr {
                0x2000..=0x27FF => self.vram[usize::from(addr & 0x3FF)] = val,
                0x4000..=0x40FF => self.ram[usize::from(addr - 0x4000)] = val,
                0x6000..=0x6FFF => self.geebee_out6_w(addr - 0x6000, val),
                0x7000..=0x7FFF => self.latch_w(addr, val),
                _ => {}
            }
        } else if self.variant.is_warpwarp_map() {
            match addr {
                0x4000..=0x47FF => self.vram[usize::from(addr - 0x4000)] = val,
                0x8000..=0x83FF => self.ram[usize::from(addr - 0x8000)] = val,
                0xC000..=0xC00F => self.warpwarp_out0_w(addr - 0xC000, val),
                0xC010..=0xC01F => self.sound.music1_w(val),
                0xC020..=0xC02F => self.sound.music2_w(val),
                0xC030..=0xC03F => self.latch_w(addr, val),
                _ => {}
            }
        } else {
            match addr {
                0x2000..=0x23FF => self.ram[usize::from(addr - 0x2000)] = val,
                0x4000..=0x47FF => self.vram[usize::from(addr - 0x4000)] = val,
                0x6000..=0x600F => self.warpwarp_out0_w(addr - 0x6000, val),
                0x6010..=0x601F => self.sound.music1_w(val),
                0x6020..=0x602F => self.sound.music2_w(val),
                0x6030..=0x603F => self.latch_w(addr, val),
                _ => {}
            }
        }
    }

    fn input(&mut self, port: u8, _at: u64) -> u8 {
        if !self.variant.is_color_board() && (0x50..=0x53).contains(&port) {
            self.geebee_in_r(u16::from(port - 0x50))
        } else {
            0xFF
        }
    }

    fn output(&mut self, port: u8, val: u8, _at: u64) {
        if !self.variant.is_color_board() {
            match port {
                0x60..=0x6F => self.geebee_out6_w(u16::from(port - 0x60), val),
                0x70..=0x7F => self.latch_w(u16::from(port), val),
                _ => {}
            }
        }
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.irq_line
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        0xFF // RST 7 (0x0038)
    }
}

/// Namco Warp & Warp / Gee Bee / Bomb Bee / Cutie Q / Navarone / Kaitei / SOS driver.
pub struct WarpwarpDriver {
    desc: &'static RomSetDesc,
    variant: WarpVariant,
    cpu: I8080,
    rom: Vec<u8>,
    gfx1: Vec<u8>,
    ram: [u8; 0x400],
    vram: [u8; 0x800],
    sound: WarpSound,
    ball_h: u8,
    ball_v: u8,
    ball_on: bool,
    geebee_bgw: bool,
    flip_screen: bool,
    irq_line: bool,
    paddle_pos: [f32; 2],
    palette_rgb: Vec<[u8; 4]>,
    rgba: Vec<u8>,
    mixer: AudioMixer,
    snd_buf: Vec<i16>,
    snd_accum: u64,
    audio_frame_accum: u64,
    cpu_speed_percent: u32,
}

impl WarpwarpDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = WarpVariant::from_shortname(rom_set.desc.shortname);
        let rom = rom_set.region("maincpu").ok_or("missing maincpu region")?.to_vec();
        let gfx1 = rom_set.region("gfx1").ok_or("missing gfx1 region")?.to_vec();
        let palette_rgb = build_palette(variant);

        let mut drv = Self {
            desc: rom_set.desc,
            variant,
            cpu: I8080::new(),
            rom,
            gfx1,
            ram: [0; 0x400],
            vram: [0; 0x800],
            sound: WarpSound::new(variant.is_color_board()),
            ball_h: 0,
            ball_v: 0,
            ball_on: false,
            geebee_bgw: false,
            flip_screen: false,
            irq_line: false,
            paddle_pos: [96.0, 96.0],
            palette_rgb,
            rgba: vec![0; SCREEN_W * SCREEN_H * 4],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            snd_buf: Vec::with_capacity(4096),
            snd_accum: 0,
            audio_frame_accum: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(50, 200),
        };
        drv.reset();
        Ok(drv)
    }

    fn update_paddle(&mut self, player: usize, input: &FrameInput) -> u8 {
        let pad = input.pads[player];
        if player == 0 && input.pointer.on_screen {
            let norm = (1.0 - input.pointer.x).clamp(0.0, 1.0);
            self.paddle_pos[0] = 20.0 + norm * 152.0;
        } else {
            let ax = if input.axes[player][0].abs() >= input.axes[player][2].abs() {
                input.axes[player][0]
            } else {
                input.axes[player][2]
            };
            if ax.abs() > 3000 {
                let norm = (1.0 - (f32::from(ax) / 32767.0 + 1.0) * 0.5).clamp(0.0, 1.0);
                self.paddle_pos[player] = 20.0 + norm * 152.0;
            } else {
                if pad.has(ArcadePad::LEFT) || pad.has(ArcadePad::BTN5) {
                    self.paddle_pos[player] = (self.paddle_pos[player] + 4.0).min(172.0);
                }
                if pad.has(ArcadePad::RIGHT) || pad.has(ArcadePad::BTN6) {
                    self.paddle_pos[player] = (self.paddle_pos[player] - 4.0).max(20.0);
                }
            }
        }
        self.paddle_pos[player].round().clamp(20.0, 172.0) as u8
    }

    fn build_inputs(&mut self, input: &FrameInput) -> (u8, u8, u8, u8, u8) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let test = input.service_active || p1.has(ArcadePad::TEST);

        if !self.variant.is_color_board() {
            let mut sw0 = if self.variant == WarpVariant::Kaitei { 0xADu8 } else { 0xFFu8 };
            if p1.has(ArcadePad::COIN) {
                sw0 &= !0x01;
            }
            if p2.has(ArcadePad::COIN) {
                sw0 &= !0x02;
            }
            if p1.has(ArcadePad::START) {
                sw0 &= !0x04;
            }
            if p2.has(ArcadePad::START) {
                sw0 &= !0x08;
            }
            if self.variant != WarpVariant::Kaitei
                && (p1.has(ArcadePad::BTN1) || input.pointer.left)
            {
                sw0 &= !0x10;
            }
            if test {
                sw0 &= !0x20;
            }

            let mut sw1 = if self.variant == WarpVariant::Kaitei { 0xBFu8 } else { 0xFFu8 };
            if self.variant == WarpVariant::Kaitei {
                if p1.has(ArcadePad::RIGHT) {
                    sw1 &= !0x01;
                }
                if p1.has(ArcadePad::LEFT) {
                    sw1 &= !0x02;
                }
                if p1.has(ArcadePad::BTN1) || input.pointer.left {
                    sw1 &= !0x04;
                }
                if p2.has(ArcadePad::RIGHT) {
                    sw1 &= !0x08;
                }
                if p2.has(ArcadePad::LEFT) {
                    sw1 &= !0x10;
                }
                if p2.has(ArcadePad::BTN1) {
                    sw1 &= !0x20;
                }
            }

            let dsw = match self.variant {
                WarpVariant::Sos => 0x2A,
                WarpVariant::Kaitei => 0xBF,
                _ => 0x10,
            };

            let (v1, v2) = if self.variant.handle_joystick() {
                let mut r1 = 0u8;
                if p1.has(ArcadePad::RIGHT) {
                    r1 |= 1;
                }
                if p1.has(ArcadePad::LEFT) {
                    r1 |= 2;
                }
                let mut r2 = 0u8;
                if p2.has(ArcadePad::RIGHT) {
                    r2 |= 1;
                }
                if p2.has(ArcadePad::LEFT) {
                    r2 |= 2;
                }
                (r1, r2)
            } else {
                (self.update_paddle(0, input), self.update_paddle(1, input))
            };
            (sw0, sw1, dsw, v1, v2)
        } else {
            // Color board (Bomb Bee, Cutie Q, Warp & Warp)
            let mut in0 = 0xFFu8;
            if p1.has(ArcadePad::COIN) {
                in0 &= !0x01;
            }
            if self.variant.is_warpwarp_map() {
                if p2.has(ArcadePad::BTN1) {
                    in0 &= !0x02;
                }
            } else if p2.has(ArcadePad::COIN) {
                in0 &= !0x02;
            }
            if p1.has(ArcadePad::START) {
                in0 &= !0x04;
            }
            if p2.has(ArcadePad::START) {
                in0 &= !0x08;
            }
            if p1.has(ArcadePad::BTN1) || input.pointer.left {
                in0 &= !0x10;
            }
            if test {
                in0 &= !0x20;
            }
            if p1.has(ArcadePad::SERVICE) {
                in0 &= !0x80;
            }

            let dsw = match self.variant {
                WarpVariant::BombBee | WarpVariant::CutieQ => 0x13,
                WarpVariant::WarpWarp => 0x85, // 1C/1C, 3 lives, demo sounds ON
                WarpVariant::WarpWarpR => 0x05,
                _ => 0x05,
            };

            let (v1, v2) = if self.variant.handle_joystick() {
                let mut r1 = 0u8;
                if p1.has(ArcadePad::DOWN) {
                    r1 |= 1;
                }
                if p1.has(ArcadePad::UP) {
                    r1 |= 2;
                }
                if p1.has(ArcadePad::LEFT) {
                    r1 |= 4;
                }
                if p1.has(ArcadePad::RIGHT) {
                    r1 |= 8;
                }
                let mut r2 = 0u8;
                if p2.has(ArcadePad::DOWN) {
                    r2 |= 1;
                }
                if p2.has(ArcadePad::UP) {
                    r2 |= 2;
                }
                if p2.has(ArcadePad::LEFT) {
                    r2 |= 4;
                }
                if p2.has(ArcadePad::RIGHT) {
                    r2 |= 8;
                }
                (r1, r2)
            } else {
                (self.update_paddle(0, input), self.update_paddle(1, input))
            };
            (in0, 0xFF, dsw, v1, v2)
        }
    }

    fn render_video(&mut self) {
        let flip = self.flip_screen;
        let is_color = self.variant.is_color_board();
        let is_nav_sos = matches!(self.variant, WarpVariant::Navarone | WarpVariant::Sos);

        for sy in 0..SCREEN_H {
            let py = if flip { SCREEN_H - 1 - sy } else { sy };
            let row = py >> 3;
            let ty = py & 7;
            for sx in 0..SCREEN_W {
                let px = if flip { SCREEN_W - 1 - sx } else { sx };
                let col = px >> 3;
                let tx = px & 7;
                let idx = tilemap_scan(col, row);
                let code = usize::from(self.vram[idx]);
                let g_byte = self.gfx1.get(code * 8 + ty).copied().unwrap_or(0);
                let pixel = (g_byte >> (7 - tx)) & 1;

                let pen = if is_color {
                    let color = usize::from(self.vram[idx + 0x400]);
                    (color << 1) | usize::from(pixel)
                } else if is_nav_sos {
                    let color = usize::from(self.geebee_bgw);
                    (color << 1) | usize::from(pixel)
                } else {
                    let color = usize::from(self.geebee_bgw) | ((code & 0x80) >> 6);
                    (color << 1) | usize::from(pixel)
                };

                let rgb = self.palette_rgb.get(pen).copied().unwrap_or([0, 0, 0, 0xFF]);
                let out = (sy * SCREEN_W + sx) * 4;
                self.rgba[out..out + 4].copy_from_slice(&rgb);
            }
        }

        if self.ball_on {
            let (ball_pen, size_x, size_y) = self.variant.ball_spec();
            let rgb = self
                .palette_rgb
                .get(usize::from(ball_pen))
                .copied()
                .unwrap_or([0xFF, 0xFF, 0xFF, 0xFF]);
            let x = 264 - i32::from(self.ball_h);
            let y = 240 - i32::from(self.ball_v);
            for i in 1..=size_y {
                let dy = y - i;
                if dy < 0 || dy >= SCREEN_H as i32 {
                    continue;
                }
                for j in 1..=size_x {
                    let dx = x - j;
                    if dx < 0 || dx >= SCREEN_W as i32 {
                        continue;
                    }
                    let out = (dy as usize * SCREEN_W + dx as usize) * 4;
                    self.rgba[out..out + 4].copy_from_slice(&rgb);
                }
            }
        }
    }
}

impl ArcadeDriver for WarpwarpDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!("Namco {:?} (Intel 8080 2.048 MHz + Discrete Tone/Music/Noise)", self.variant)
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in_sw0, in_sw1, in_dsw, in_vol1, in_vol2) = self.build_inputs(input);
        let scale = u64::from(self.cpu_speed_percent);
        let slice_cycles = ((CPU_CYCLES_PER_FRAME * scale) / 100 / SLICES_PER_FRAME as u64).max(32);

        let native_rate = if self.variant.is_color_board() { CLOCK_16H } else { CLOCK_1V };
        self.snd_accum += native_rate * REFRESH_HZ_DEN;
        let snd_frame = (self.snd_accum / REFRESH_HZ_NUM) as usize;
        self.snd_accum %= REFRESH_HZ_NUM;

        self.snd_buf.clear();
        let mut snd_done = 0usize;

        for slice in 0..SLICES_PER_FRAME {
            if slice == 56 && self.ball_on {
                self.irq_line = true;
            }

            {
                let mut bus = WarpBus {
                    variant: self.variant,
                    rom: &self.rom,
                    gfx1: &self.gfx1,
                    ram: &mut self.ram,
                    vram: &mut self.vram,
                    sound: &mut self.sound,
                    ball_h: &mut self.ball_h,
                    ball_v: &mut self.ball_v,
                    ball_on: &mut self.ball_on,
                    geebee_bgw: &mut self.geebee_bgw,
                    flip_screen: &mut self.flip_screen,
                    irq_line: &mut self.irq_line,
                    in_sw0,
                    in_sw1,
                    in_dsw,
                    in_vol1,
                    in_vol2,
                };
                let target = self.cpu.cycles().saturating_add(slice_cycles);
                self.cpu.run(&mut bus, target);
            }

            let target = ((slice + 1) * snd_frame) / SLICES_PER_FRAME;
            while snd_done < target {
                let s = if self.variant.is_color_board() {
                    self.sound.tick_warpwarp_192khz()
                } else {
                    self.sound.tick_geebee_8khz()
                };
                if render_audio {
                    self.snd_buf.push(s);
                }
                snd_done += 1;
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
            if self.variant.is_color_board() && self.snd_buf.len() >= 4 {
                // Boxcar-average 192 kHz -> 48 kHz and apply gentle 2-tap smoothing before
                // resampling to 44.1 kHz to suppress ultrasonic square-wave aliasing.
                let decimated_len = self.snd_buf.len() / 4;
                let mut prev = 0i32;
                for i in 0..decimated_len {
                    let base = i * 4;
                    let avg = (i32::from(self.snd_buf[base])
                        + i32::from(self.snd_buf[base + 1])
                        + i32::from(self.snd_buf[base + 2])
                        + i32::from(self.snd_buf[base + 3]))
                        >> 2;
                    let smooth = (avg + prev) >> 1;
                    prev = avg;
                    self.snd_buf[i] = smooth as i16;
                }
                self.snd_buf.truncate(decimated_len);
            }
            let gain = if self.variant.is_color_board() { 270 } else { 182 };
            self.mixer.mix_resampled_mono(&self.snd_buf, gain);
            self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.cpu = I8080::new();
        self.ram.fill(0);
        self.vram.fill(0);
        self.sound.reset();
        self.ball_h = 0;
        self.ball_v = 0;
        self.ball_on = false;
        self.geebee_bgw = false;
        self.flip_screen = false;
        self.irq_line = false;
        self.paddle_pos = [96.0, 96.0];
        self.mixer.reset();
        self.snd_accum = 0;
        self.audio_frame_accum = 0;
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
        60
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"WRPW", 1, |io, _| {
            self.cpu.state(io);
            self.ram.state(io);
            self.vram.state(io);
            self.sound.state(io);
            self.ball_h.state(io);
            self.ball_v.state(io);
            self.ball_on.state(io);
            self.geebee_bgw.state(io);
            self.flip_screen.state(io);
            self.irq_line.state(io);
            self.paddle_pos.state(io);
            self.snd_accum.state(io);
            self.audio_frame_accum.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}

/// Constructs a Namco Warp & Warp / Gee Bee family board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(WarpwarpDriver::new(rom_set, config)?))
}

fn tilemap_scan(col: usize, row: usize) -> usize {
    let r = row + 2;
    let c = col.wrapping_sub(1);
    if (c & 0x20) != 0 { r + ((c & 1) << 5) } else { c + (r << 5) }
}

fn build_palette(variant: WarpVariant) -> Vec<[u8; 4]> {
    let black = [0x00, 0x00, 0x00, 0xFF];
    let white = [0xFF, 0xFF, 0xFF, 0xFF];
    let grey = [0x7F, 0x7F, 0x7F, 0xFF];
    match variant {
        WarpVariant::GeeBee => vec![black, white, white, black, black, grey, grey, black],
        WarpVariant::Navarone => vec![black, white, white, black],
        WarpVariant::Sos => vec![white, black, black, white],
        WarpVariant::Kaitei | WarpVariant::KaiteiN => {
            let cyan = [0x00, 0xFF, 0xFF, 0xFF];
            let green = [0x00, 0xFF, 0x00, 0xFF];
            let red = [0xFF, 0x00, 0x00, 0xFF];
            vec![black, cyan, cyan, black, black, green, green, black, red]
        }
        WarpVariant::BombBee
        | WarpVariant::CutieQ
        | WarpVariant::WarpWarp
        | WarpVariant::WarpWarpR => {
            // Exact resistor-network weights: RG [1600, 820, 390] || 150, B [820, 390] || 150,
            // normalized against ball [220] || 150 = 255.
            const RG_LUT: [u8; 8] = [0, 35, 69, 105, 146, 181, 215, 250];
            const B_LUT: [u8; 4] = [0, 73, 154, 228];
            let mut pal = vec![black; 0x201];
            for i in 0..256usize {
                let r = RG_LUT[i & 7];
                let g = RG_LUT[(i >> 3) & 7];
                let b = B_LUT[(i >> 6) & 3];
                pal[i << 1] = black;
                pal[(i << 1) | 1] = [r, g, b, 0xFF];
            }
            pal[0x200] = white;
            pal
        }
    }
}
