//! Namco Rally-X / New Rally-X and Konami/Sega Jungler / Tactician / Loco-Motion /
//! Commando arcade board driver (`namco/rallyx.cpp`).
//!
//! Hardware architecture:
//! - Rally-X / New Rally-X: Zilog Z80 at `3.072 MHz` (`18.432 MHz / 6`), Namco 3-voice
//!   WSG (`96 kHz`, `forge-namco-wsg`), discrete CD4006 LFSR + RC envelope/differentiator
//!   explosion (`BANG`) circuit (ported from `nl_rallyx.cpp`, CC0-1.0), `288x224` (`60.606 Hz`).
//! - Jungler / Tactician / Loco-Motion / Commando (Sega): main Z80 at `3.072 MHz` plus
//!   Konami `LOCOMOTN_AUDIO` slave Z80 (`1.7897725 MHz`) driving dual AY-3-8910 PSGs
//!   (`forge-ym2149`) with bi-quinary timer, starfield generator, `288x224` (Jungler/Tactician)
//!   or `256x224` (Loco-Motion/Commando) at `60.606 Hz`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{NAMCO_WSG, route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_namco_wsg::NamcoWsg;
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Namco Rally-X and Konami/Sega derivatives.
pub const DRIVER_ID: &str = "rallyx";

const SCREEN_H: usize = 224;
const MAIN_CYCLES_PER_FRAME: u64 = 50_688; // 3.072 MHz / 60.606060 Hz
const SND_CYCLES_PER_FRAME: u64 = 29_531; // 1.7897725 MHz / 60.606060 Hz
const SLICES_PER_FRAME: usize = 64;
const WSG_RATE_HZ: u64 = 96_000;
const BANG_RATE_HZ: u64 = 48_000;
const AY_STEP_RATE_HZ: u64 = 44_744; // 1,789,772.5 / 40 (exact 5 AY half-steps per sample)
const REFRESH_HZ_NUM: u64 = 18_432_000 / 3;
const REFRESH_HZ_DEN: u64 = 384 * 264;

const TIMEPLT_TIMER: [u8; 10] = [0x00, 0x10, 0x20, 0x30, 0x40, 0x90, 0xA0, 0xB0, 0xA0, 0xD0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RallyxVariant {
    Rallyx,
    RallyxEg,
    DngrTrck,
    NRallyx,
    Jungler,
    Tactcian,
    Locomotn,
    CommSega,
}

impl RallyxVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "rallyxeg" | "rallyxtd" => Self::RallyxEg,
            "dngrtrck" => Self::DngrTrck,
            "nrallyx" | "nrallyxb" => Self::NRallyx,
            "jungler" | "junglers" | "junglero" | "jackler" | "savanna" => Self::Jungler,
            "tactcian" | "tactcian2" => Self::Tactcian,
            "locomotn" | "gutangtn" | "gutangtns" | "cottong" | "locoboot" => Self::Locomotn,
            "commsega" => Self::CommSega,
            _ => Self::Rallyx,
        }
    }

    const fn is_namco(self) -> bool {
        matches!(self, Self::Rallyx | Self::RallyxEg | Self::DngrTrck | Self::NRallyx)
    }

    const fn is_locomotn_video(self) -> bool {
        matches!(self, Self::Tactcian | Self::Locomotn | Self::CommSega)
    }

    const fn screen_width(self) -> usize {
        if matches!(self, Self::Locomotn | Self::CommSega) { 256 } else { 288 }
    }

    const fn spriteram_base(self) -> usize {
        if matches!(self, Self::CommSega) { 0x00 } else { 0x14 }
    }
}

/// Discrete Rally-X explosion ("BANG") circuit modeled from `nl_rallyx.cpp` (CC0-1.0):
/// 18-stage CD4006 LFSR clocked at 2 kHz, C35=1uF envelope capacitor charging while BANG=1
/// and discharging through R27+R31=172kOhm (tau = 172 ms), gated by LFSR output, and shaped
/// by the uA741 C5=10nF/R41=470kOhm/C6=10nF differentiator/bandpass stage.
#[derive(Clone, Debug)]
struct RallyxBangCircuit {
    trigger: bool,
    lfsr: u32,
    clk_accum: u32,
    env: f32,
    hp_prev_in: f32,
    hp_prev_out: f32,
    lp_out: f32,
}

impl RallyxBangCircuit {
    const fn new() -> Self {
        Self {
            trigger: false,
            lfsr: 0x3FFFF,
            clk_accum: 0,
            env: 0.0,
            hp_prev_in: 0.0,
            hp_prev_out: 0.0,
            lp_out: 0.0,
        }
    }

    fn reset(&mut self) {
        self.trigger = false;
        self.lfsr = 0x3FFFF;
        self.clk_accum = 0;
        self.env = 0.0;
        self.hp_prev_in = 0.0;
        self.hp_prev_out = 0.0;
        self.lp_out = 0.0;
    }

    fn tick_48khz(&mut self) -> i16 {
        // 2 kHz "4V" clock from 48 kHz sample clock (1 tick every 24 samples)
        self.clk_accum += 1;
        if self.clk_accum >= 24 {
            self.clk_accum = 0;
            // 18-stage LFSR with taps at stages 18 and 14 (CD4006 + CD4070 + all-zero guard)
            let b0 = (self.lfsr >> 17) & 1;
            let b1 = (self.lfsr >> 13) & 1;
            let mut next = (self.lfsr << 1) | (b0 ^ b1);
            next &= 0x3FFFF;
            if next == 0 {
                next = 1;
            }
            self.lfsr = next;
        }

        // C35 (1uF) envelope: fast charge through CD4066 (~500 ohm, tau ~0.5 ms),
        // decay through R27 (150k) + R31 (22k) = 172k (tau = 0.172 s -> exp(-1/(48000*0.172)) = 0.999879).
        if self.trigger {
            self.env += (1.0 - self.env) * 0.04;
        } else {
            self.env *= 0.999_879;
            if self.env < 1e-5 {
                self.env = 0.0;
            }
        }

        let gated = if (self.lfsr & 1) != 0 { self.env } else { -self.env };
        // Bandpass shaping: differentiator HP (C5/R41) + HF tame LP (C6/R41)
        let hp = 0.96 * (self.hp_prev_out + gated - self.hp_prev_in);
        self.hp_prev_in = gated;
        self.hp_prev_out = hp;
        self.lp_out += (hp - self.lp_out) * 0.12;
        (self.lp_out * 14_000.0).clamp(-32_768.0, 32_767.0) as i16
    }
}

impl Stateful for RallyxBangCircuit {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"RBNG", 1, |io, _| {
            self.trigger.state(io);
            self.lfsr.state(io);
            self.clk_accum.state(io);
            self.env.state(io);
            self.hp_prev_in.state(io);
            self.hp_prev_out.state(io);
            self.lp_out.state(io);
        });
    }
}

struct MainBus<'a> {
    variant: RallyxVariant,
    rom: &'a [u8],
    videoram: &'a mut [u8; 0x1000],
    workram: &'a mut [u8; 0x800],
    radarattr: &'a mut [u8; 16],
    wsg: &'a mut NamcoWsg,
    bang: &'a mut RallyxBangCircuit,
    scrollx: &'a mut u8,
    scrolly: &'a mut u8,
    flip_screen: &'a mut bool,
    stars_enable: &'a mut bool,
    main_irq_mask: &'a mut bool,
    main_irq_line: &'a mut bool,
    main_nmi_pending: &'a mut bool,
    interrupt_vector: &'a mut u8,
    sound_latch: &'a mut u8,
    sound_irq_prev: &'a mut bool,
    sound_irq_line: &'a mut bool,
    sound_muted: &'a mut bool,
    in_p1: u8,
    in_p2: u8,
    in_dsw1: u8,
    in_dsw2: u8,
}

impl Z80Bus for MainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        if self.variant.is_namco() {
            match addr {
                0x0000..=0x3FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0x8000..=0x8FFF => self.videoram[usize::from(addr - 0x8000)],
                0x9800..=0x9FFF => self.workram[usize::from(addr - 0x9800)],
                0xA000..=0xA07F => self.in_p1,
                0xA080..=0xA0FF => self.in_p2,
                0xA100..=0xA17F => self.in_dsw1,
                _ => 0xFF,
            }
        } else {
            match addr {
                0x0000..=0x7FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0x8000..=0x8FFF => self.videoram[usize::from(addr - 0x8000)],
                0x9800..=0x9FFF => self.workram[usize::from(addr - 0x9800)],
                0xA000..=0xA07F => self.in_p1,
                0xA080..=0xA0FF => self.in_p2,
                0xA100..=0xA17F => self.in_dsw1,
                0xA180..=0xA1FF => self.in_dsw2,
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x8FFF => self.videoram[usize::from(addr - 0x8000)] = val,
            0x9800..=0x9FFF => self.workram[usize::from(addr - 0x9800)] = val,
            0xA000..=0xA0FF if !self.variant.is_namco() && addr != 0xA080 => {
                self.radarattr[usize::from(addr & 0x0F)] = val;
            }
            0xA000..=0xA00F if self.variant.is_namco() => {
                self.radarattr[usize::from(addr - 0xA000)] = val;
            }
            0xA080 => {} // Watchdog reset
            0xA100..=0xA11F if self.variant.is_namco() => {
                self.wsg.write_reg(usize::from(addr - 0xA100), val);
            }
            0xA100 if !self.variant.is_namco() => {
                *self.sound_latch = val;
            }
            0xA130 => *self.scrollx = val,
            0xA140 => *self.scrolly = val,
            0xA180..=0xA187 => {
                let bit = (addr - 0xA180) as u8;
                let state = (val & 1) != 0;
                if self.variant.is_namco() {
                    match bit {
                        0 => self.bang.trigger = state,
                        1 => {
                            *self.main_irq_mask = state;
                            if !state {
                                *self.main_irq_line = false;
                            }
                        }
                        2 => {} // SOUND ON ignored per MAME (broken on New Rally-X)
                        3 => *self.flip_screen = state,
                        _ => {}
                    }
                } else {
                    match bit {
                        0 => {
                            if !*self.sound_irq_prev && state {
                                *self.sound_irq_line = true;
                            }
                            *self.sound_irq_prev = state;
                        }
                        1 => {
                            *self.main_irq_mask = state;
                            if !state {
                                *self.main_nmi_pending = false;
                            }
                        }
                        2 => *self.sound_muted = state,
                        3 => *self.flip_screen = state,
                        7 => *self.stars_enable = state,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        if self.variant.is_namco() && (port & 0xFF) == 0 {
            *self.interrupt_vector = val;
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.variant.is_namco() && *self.main_irq_line
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.interrupt_vector
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if !self.variant.is_namco() && *self.main_nmi_pending {
            *self.main_nmi_pending = false;
            true
        } else {
            false
        }
    }
}

struct SoundBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x400],
    ay1: &'a mut Ym2149,
    ay2: &'a mut Ym2149,
    ay1_addr: &'a mut u8,
    ay2_addr: &'a mut u8,
    sound_latch: u8,
    sound_irq_line: &'a mut bool,
}

impl Z80Bus for SoundBus<'_> {
    fn read(&mut self, addr: u16, at: u64) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x2000..=0x2FFF => self.ram[usize::from(addr & 0x3FF)],
            0x4000..=0x4FFF => {
                self.ay1.set_port_a(self.sound_latch);
                self.ay1.set_port_b(TIMEPLT_TIMER[((at / 512) % 10) as usize]);
                self.ay1.read(*self.ay1_addr)
            }
            0x6000..=0x6FFF => self.ay2.read(*self.ay2_addr),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x2000..=0x2FFF => self.ram[usize::from(addr & 0x3FF)] = val,
            0x4000..=0x4FFF => self.ay1.write(*self.ay1_addr, val),
            0x5000..=0x5FFF => *self.ay1_addr = val & 0x0F,
            0x6000..=0x6FFF => self.ay2.write(*self.ay2_addr, val),
            0x7000..=0x7FFF => *self.ay2_addr = val & 0x0F,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _val: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.sound_irq_line
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        // HOLD_LINE semantics: cleared on acknowledge
        *self.sound_irq_line = false;
        0xFF
    }
}

#[derive(Clone, Copy)]
struct Star {
    x: u16,
    y: u16,
    color: u8,
}

/// Namco Rally-X / New Rally-X / Jungler / Tactician / Loco-Motion / Commando driver.
pub struct RallyxDriver {
    desc: &'static RomSetDesc,
    variant: RallyxVariant,
    screen_w: usize,
    main_cpu: Z80,
    sound_cpu: Z80,
    main_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    videoram: [u8; 0x1000],
    workram: [u8; 0x800],
    sound_ram: [u8; 0x400],
    radarattr: [u8; 16],
    wsg: NamcoWsg,
    bang: RallyxBangCircuit,
    ay1: Ym2149,
    ay2: Ym2149,
    ay1_addr: u8,
    ay2_addr: u8,
    sound_latch: u8,
    sound_irq_prev: bool,
    sound_irq_line: bool,
    sound_muted: bool,
    scrollx: u8,
    scrolly: u8,
    flip_screen: bool,
    stars_enable: bool,
    main_irq_mask: bool,
    main_irq_line: bool,
    main_nmi_pending: bool,
    interrupt_vector: u8,
    chars: Vec<u8>,
    num_chars: usize,
    sprites: Vec<u8>,
    num_sprites: usize,
    dots: Vec<u8>,
    palette_rgb: [[u8; 4]; 96],
    color_lut: [u8; 256],
    stars: Vec<Star>,
    rgba: Vec<u8>,
    ind_buf: Vec<u8>,
    pri_buf: Vec<u8>,
    mixer: AudioMixer,
    wsg_buf: Vec<i16>,
    bang_buf: Vec<i16>,
    ay_buf: Vec<i16>,
    wsg_accum: u64,
    bang_accum: u64,
    ay_accum: u64,
    audio_frame_accum: u64,
    cpu_speed_percent: u32,
}

impl RallyxDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = RallyxVariant::from_shortname(rom_set.desc.shortname);
        let mut main_rom = rom_set.region("maincpu").ok_or("missing maincpu region")?.to_vec();

        // New Rally-X ROM_CONTINUE rearrangement (4x 4 KiB chips split into 2 KiB halves)
        if rom_set.desc.shortname == "nrallyx" && main_rom.len() >= 0x4000 {
            let orig = main_rom.clone();
            main_rom[0x0000..0x0800].copy_from_slice(&orig[0x0000..0x0800]);
            main_rom[0x1000..0x1800].copy_from_slice(&orig[0x0800..0x1000]);
            main_rom[0x0800..0x1000].copy_from_slice(&orig[0x1000..0x1800]);
            main_rom[0x1800..0x2000].copy_from_slice(&orig[0x1800..0x2000]);
            main_rom[0x2000..0x2800].copy_from_slice(&orig[0x2000..0x2800]);
            main_rom[0x3000..0x3800].copy_from_slice(&orig[0x2800..0x3000]);
            main_rom[0x2800..0x3000].copy_from_slice(&orig[0x3000..0x3800]);
            main_rom[0x3800..0x4000].copy_from_slice(&orig[0x3800..0x4000]);
        }

        let sound_rom = rom_set
            .region("timeplt_audio:tpsound")
            .or_else(|| rom_set.region("audiocpu"))
            .map(|r| r.to_vec())
            .unwrap_or_default();

        let mut gfx1 = rom_set.region("gfx1").ok_or("missing gfx1 region")?.to_vec();
        // Compact jungler clone ROM_IGNORE(0x800) layout (two 4 KiB ROMs -> first 2 KiB each)
        if gfx1.len() == 0x2000 && matches!(variant, RallyxVariant::Jungler) {
            let mut compacted = vec![0u8; 0x1000];
            compacted[0x0000..0x0800].copy_from_slice(&gfx1[0x0000..0x0800]);
            compacted[0x0800..0x1000].copy_from_slice(&gfx1[0x1000..0x1800]);
            gfx1 = compacted;
        }
        let gfx2 = rom_set.region("gfx2").ok_or("missing gfx2 region")?;
        let proms = rom_set.region("proms").ok_or("missing proms region")?;
        let wsg_prom = rom_set.region("namco").unwrap_or(&[]);

        let (chars, num_chars) = decode_chars(&gfx1, !variant.is_namco());
        let (sprites, num_sprites) = decode_sprites(&gfx1, !variant.is_namco());
        let dots = decode_dots(gfx2);
        let (palette_rgb, color_lut) = decode_palette(proms, variant.is_namco());
        let stars = if variant.is_namco() { Vec::new() } else { build_stars() };

        let screen_w = variant.screen_width();
        let mut drv = Self {
            desc: rom_set.desc,
            variant,
            screen_w,
            main_cpu: crate::z80::power_on(),
            sound_cpu: crate::z80::power_on(),
            main_rom,
            sound_rom,
            videoram: [0; 0x1000],
            workram: [0; 0x800],
            sound_ram: [0; 0x400],
            radarattr: [0; 16],
            wsg: NamcoWsg::new_3voice(wsg_prom),
            bang: RallyxBangCircuit::new(),
            ay1: Ym2149::ay38910(),
            ay2: Ym2149::ay38910(),
            ay1_addr: 0,
            ay2_addr: 0,
            sound_latch: 0,
            sound_irq_prev: false,
            sound_irq_line: false,
            sound_muted: false,
            scrollx: 0,
            scrolly: 0,
            flip_screen: false,
            stars_enable: false,
            main_irq_mask: false,
            main_irq_line: false,
            main_nmi_pending: false,
            interrupt_vector: 0,
            chars,
            num_chars,
            sprites,
            num_sprites,
            dots,
            palette_rgb,
            color_lut,
            stars,
            rgba: vec![0; screen_w * SCREEN_H * 4],
            ind_buf: vec![0; screen_w * SCREEN_H],
            pri_buf: vec![0; screen_w * SCREEN_H],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            wsg_buf: Vec::with_capacity(2048),
            bang_buf: Vec::with_capacity(1024),
            ay_buf: Vec::with_capacity(1024),
            wsg_accum: 0,
            bang_accum: 0,
            ay_accum: 0,
            audio_frame_accum: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(50, 200),
        };
        drv.reset();
        Ok(drv)
    }

    fn build_inputs(&self, input: &FrameInput) -> (u8, u8, u8, u8) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        if self.variant.is_namco() {
            let mut port1 = 0xFFu8;
            if p1.has(ArcadePad::SERVICE) {
                port1 &= !0x01;
            }
            if p1.has(ArcadePad::BTN1) {
                port1 &= !0x02;
            }
            if self.variant == RallyxVariant::RallyxEg {
                if p1.has(ArcadePad::UP) {
                    port1 &= !0x04;
                }
                if p1.has(ArcadePad::DOWN) {
                    port1 &= !0x08;
                }
                if p1.has(ArcadePad::LEFT) {
                    port1 &= !0x10;
                }
                if p1.has(ArcadePad::RIGHT) {
                    port1 &= !0x20;
                }
            } else {
                if p1.has(ArcadePad::LEFT) {
                    port1 &= !0x04;
                }
                if p1.has(ArcadePad::RIGHT) {
                    port1 &= !0x08;
                }
                if p1.has(ArcadePad::DOWN) {
                    port1 &= !0x10;
                }
                if p1.has(ArcadePad::UP) {
                    port1 &= !0x20;
                }
            }
            if p1.has(ArcadePad::START) {
                port1 &= !0x40;
            }
            if p1.has(ArcadePad::COIN) {
                port1 &= !0x80;
            }

            let mut port2 = 0xFFu8;
            if p2.has(ArcadePad::BTN1) {
                port2 &= !0x02;
            }
            if p2.has(ArcadePad::LEFT) {
                port2 &= !0x04;
            }
            if p2.has(ArcadePad::RIGHT) {
                port2 &= !0x08;
            }
            if p2.has(ArcadePad::DOWN) {
                port2 &= !0x10;
            }
            if p2.has(ArcadePad::UP) {
                port2 &= !0x20;
            }
            if p2.has(ArcadePad::START) {
                port2 &= !0x40;
            }
            if p2.has(ArcadePad::COIN) {
                port2 &= !0x80;
            }

            let mut dsw = match self.variant {
                RallyxVariant::DngrTrck => 0x0B,
                RallyxVariant::NRallyx => 0xC3,
                _ => 0xCB, // 1C/1C, 3 cars easy, bonus 20k, test off
            };
            if input.service_active || p1.has(ArcadePad::TEST) {
                dsw &= !0x01;
            }
            (port1, port2, dsw, 0xFF)
        } else {
            // Jungler / Tactician / Loco-Motion / Commando (Sega)
            let mut port1 = 0xFFu8;
            let mut port2 = 0xFFu8;
            let mut dsw1 = match self.variant {
                RallyxVariant::Jungler => 0xFF,
                RallyxVariant::Tactcian => 0xC4,
                RallyxVariant::Locomotn => 0xF6, // 3 lives, upright, intermissions on, demo sound on
                RallyxVariant::CommSega => 0xFF,
                _ => 0xFF,
            };
            let dsw2 = match self.variant {
                RallyxVariant::Jungler => 0xBF,
                RallyxVariant::Tactcian => 0x00,
                RallyxVariant::Locomotn => 0xFF,
                RallyxVariant::CommSega => 0x7F,
                _ => 0xFF,
            };

            if p2.has(ArcadePad::UP) {
                port1 &= !0x01;
            }
            if self.variant == RallyxVariant::Tactcian && p1.has(ArcadePad::BTN2) {
                port1 &= !0x02;
            }
            if self.variant != RallyxVariant::CommSega && p1.has(ArcadePad::SERVICE) {
                port1 &= !0x04;
            }
            if self.variant == RallyxVariant::CommSega {
                if p1.has(ArcadePad::BTN2) {
                    port1 &= !0x08;
                }
            } else if p1.has(ArcadePad::BTN1) {
                port1 &= !0x08;
            }
            if p1.has(ArcadePad::LEFT) {
                port1 &= !0x10;
            }
            if p1.has(ArcadePad::RIGHT) {
                port1 &= !0x20;
            }
            if p2.has(ArcadePad::COIN) {
                port1 &= !0x40;
            }
            if p1.has(ArcadePad::COIN) {
                port1 &= !0x80;
            }

            if p1.has(ArcadePad::UP) {
                port2 &= !0x01;
            }
            if p2.has(ArcadePad::DOWN) {
                port2 &= !0x02;
            }
            if self.variant == RallyxVariant::Tactcian && p2.has(ArcadePad::BTN2) {
                port2 &= !0x04;
            }
            if self.variant == RallyxVariant::CommSega {
                if p2.has(ArcadePad::BTN1) {
                    port2 &= !0x04;
                }
                if p2.has(ArcadePad::BTN2) {
                    port2 &= !0x08;
                }
            } else if p2.has(ArcadePad::BTN1) {
                port2 &= !0x08;
            }
            if p2.has(ArcadePad::RIGHT) {
                port2 &= !0x10;
            }
            if p2.has(ArcadePad::LEFT) {
                port2 &= !0x20;
            }
            if p2.has(ArcadePad::START) {
                port2 &= !0x40;
            }
            if p1.has(ArcadePad::START) {
                port2 &= !0x80;
            }

            if p1.has(ArcadePad::DOWN) {
                dsw1 &= !0x80;
            }
            if self.variant == RallyxVariant::CommSega && p1.has(ArcadePad::BTN1) {
                dsw1 &= !0x40;
            }
            (port1, port2, dsw1, dsw2)
        }
    }

    fn render_video(&mut self) {
        let w = self.screen_w;
        let flip = self.flip_screen;
        self.pri_buf.fill(0);

        let (bg_min_x, bg_max_x, fg_min_x, fg_max_x) = if flip {
            if self.variant.is_locomotn_video() && w == 256 {
                (4 * 8, w, 0, 4 * 8)
            } else {
                (8 * 8, w, 0, 8 * 8)
            }
        } else {
            (0, 28 * 8, 28 * 8, w)
        };

        let sx_off = if self.variant.is_namco() { 3i32 } else { 0i32 };
        let use_pri = self.variant != RallyxVariant::Jungler;

        // 1. Background (scrolling) & Foreground (radar) tilemaps
        for sy in 0..SCREEN_H {
            let vis_y = sy + 16; // visarea Y = 2*8 .. 30*8
            for sx in 0..w {
                let is_bg = sx >= bg_min_x && sx < bg_max_x;
                let is_fg = sx >= fg_min_x && sx < fg_max_x;
                if !is_bg && !is_fg {
                    continue;
                }
                let py = if flip { 255 - vis_y } else { vis_y };
                let px = if flip { w - 1 - sx } else { sx };

                let (ram_offs, tx_pix, ty_pix) = if is_bg {
                    let scrolled_x =
                        (px as i32 + i32::from(self.scrollx) - sx_off).rem_euclid(256) as usize;
                    let scrolled_y = (py + usize::from(self.scrolly)) & 0xFF;
                    (0x400usize, scrolled_x, scrolled_y)
                } else {
                    (0x000usize, px & 0x3F, py & 0xFF)
                };

                let col = tx_pix >> 3;
                let row = ty_pix >> 3;
                let tile_idx = col + (row << 5);
                let attr = self.videoram[ram_offs + tile_idx + 0x800];
                let raw_code = usize::from(self.videoram[ram_offs + tile_idx]);

                let (code, flipx, flipy) = if self.variant.is_locomotn_video() {
                    let c =
                        (raw_code & 0x7F) + 2 * usize::from(attr & 0x40) + 2 * (raw_code & 0x80);
                    let f = (attr & 0x80) != 0;
                    (c, f, f)
                } else {
                    let f_bits = attr >> 6;
                    // TILE_FLIPYX(attr >> 6) ^ TILE_FLIPX: bit 0 is FLIPX, bit 1 is FLIPY.
                    let fx = ((f_bits & 1) != 0) ^ true;
                    let fy = (f_bits & 2) != 0;
                    (raw_code, fx, fy)
                };

                let lx = if flipx { 7 - (tx_pix & 7) } else { tx_pix & 7 };
                let ly = if flipy { 7 - (ty_pix & 7) } else { ty_pix & 7 };
                let pen = self.chars[(code % self.num_chars.max(1)) * 64 + ly * 8 + lx];
                let color = usize::from(attr & 0x3F);
                let ind = self.color_lut[(color << 2) | usize::from(pen & 3)];

                let dst = sy * w + sx;
                self.ind_buf[dst] = ind;
                if use_pri && (attr & 0x20) != 0 {
                    self.pri_buf[dst] = 1;
                }
            }
        }

        // 2. Bullets pass 1 (normal)
        self.draw_bullets(true);

        // 3. Sprites (respecting priority buffer)
        self.draw_sprites();

        // 4. Bullets pass 2 (shadow bank shift over sprites)
        self.draw_bullets(false);

        // 5. Starfield on Jungler/Tactician/Loco-Motion/Commando
        if !self.variant.is_namco() && self.stars_enable {
            for star in &self.stars {
                let mut x = usize::from(star.x);
                let mut y = usize::from(star.y);
                if ((y & 1) ^ ((x >> 3) & 1)) == 0 {
                    continue;
                }
                if flip {
                    x = 255usize.saturating_sub(x);
                    y = 255usize.saturating_sub(y);
                }
                if x < w && (16..240).contains(&y) {
                    let idx = (y - 16) * w + x;
                    if self.ind_buf[idx] == 0 {
                        self.ind_buf[idx] = 0x20 + (star.color & 0x3F);
                    }
                }
            }
        }

        // Convert indirect color indices to RGBA8888
        for (idx, &ind) in self.ind_buf.iter().enumerate() {
            let rgb = self.palette_rgb[usize::from(ind).min(95)];
            self.rgba[idx * 4..idx * 4 + 4].copy_from_slice(&rgb);
        }
    }

    fn draw_sprites(&mut self) {
        let w = self.screen_w as i32;
        let base = self.variant.spriteram_base();
        let loco = self.variant.is_locomotn_video();

        for offs in (base..0x20).step_by(2).rev() {
            let b0 = self.videoram[offs];
            let b1 = self.videoram[offs + 1];
            let b2 = self.videoram[0x800 + offs];
            let b3 = self.videoram[0x800 + offs + 1];

            let sx = i32::from(b1) + (i32::from(b3 & 0x80) << 1);
            let sy = 241 - i32::from(b2) - 16; // subtract visarea min_y=16
            let color = usize::from(b3 & 0x3F);

            let (code, flipx, flipy) = if loco {
                let c = usize::from((b0 & 0x7C) >> 2)
                    + 0x20 * usize::from(b0 & 0x01)
                    + usize::from((b0 & 0x80) >> 1);
                let f = (b0 & 0x02) != 0;
                (c, f, f)
            } else {
                let c = usize::from((b0 & 0xFC) >> 2);
                (c, (b0 & 1) != 0, (b0 & 2) != 0)
            };

            let spr_off = (code % self.num_sprites.max(1)) * 256;
            for py in 0..16i32 {
                let dy = sy + py;
                if dy < 0 || dy >= SCREEN_H as i32 {
                    continue;
                }
                let src_y = if flipy { 15 - py } else { py } as usize;
                for px in 0..16i32 {
                    let dx = sx + px;
                    if dx < 0 || dx >= w {
                        continue;
                    }
                    let src_x = if flipx { 15 - px } else { px } as usize;
                    let pen = self.sprites[spr_off + src_y * 16 + src_x];
                    let ind = self.color_lut[(color << 2) | usize::from(pen & 3)];
                    if ind == 0 {
                        continue;
                    }
                    let dst = dy as usize * self.screen_w + dx as usize;
                    if self.pri_buf[dst] == 0 {
                        self.ind_buf[dst] = ind;
                    }
                }
            }
        }
    }

    fn draw_bullets(&mut self, normal_pass: bool) {
        let w = self.screen_w as i32;
        let base = self.variant.spriteram_base();
        let is_namco = self.variant.is_namco();
        let is_loco = self.variant.is_locomotn_video();

        for offs in base..0x20 {
            let rx = self.videoram[0x20 + offs];
            let ry = self.videoram[0x820 + offs];
            let attr = self.radarattr[offs & 0x0F];

            let mut x = if is_namco {
                i32::from(rx) + (i32::from((!attr) & 0x01) << 8)
            } else {
                i32::from(rx) + (i32::from((!attr) & 0x08) << 5)
            };
            if is_namco && self.flip_screen {
                x -= 3;
            }
            let y = (if is_loco { 252 } else { 253 }) - i32::from(ry) - 16;
            let code = if is_namco {
                usize::from(((attr & 0x0E) >> 1) ^ 0x07)
            } else {
                usize::from((attr & 0x07) ^ 0x07)
            };

            let dot_off = (code & 7) * 16;
            for py in 0..4i32 {
                let dy = y + py;
                if dy < 0 || dy >= SCREEN_H as i32 {
                    continue;
                }
                for px in 0..4i32 {
                    let dx = x + px;
                    if dx < 0 || dx >= w {
                        continue;
                    }
                    let pen = self.dots[dot_off + py as usize * 4 + px as usize];
                    if pen == 3 {
                        continue;
                    }
                    let dst = dy as usize * self.screen_w + dx as usize;
                    if normal_pass {
                        self.ind_buf[dst] = 0x10 | (pen & 3);
                    } else if self.ind_buf[dst] < 16 {
                        self.ind_buf[dst] += 16;
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for RallyxDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.variant.is_namco() {
            format!("Namco {:?} (Z80 3.072 MHz + Namco 3-voice WSG + Discrete BANG)", self.variant)
        } else {
            format!("Konami/Sega {:?} (2x Z80 + 2x AY-3-8910 + Starfield)", self.variant)
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in_p1, in_p2, in_dsw1, in_dsw2) = self.build_inputs(input);
        let scale = u64::from(self.cpu_speed_percent);
        let main_slice = ((MAIN_CYCLES_PER_FRAME * scale) / 100 / SLICES_PER_FRAME as u64).max(32);
        let snd_slice = (SND_CYCLES_PER_FRAME / SLICES_PER_FRAME as u64).max(16);

        self.wsg_accum += WSG_RATE_HZ * REFRESH_HZ_DEN;
        let wsg_frame = (self.wsg_accum / REFRESH_HZ_NUM) as usize;
        self.wsg_accum %= REFRESH_HZ_NUM;

        self.bang_accum += BANG_RATE_HZ * REFRESH_HZ_DEN;
        let bang_frame = (self.bang_accum / REFRESH_HZ_NUM) as usize;
        self.bang_accum %= REFRESH_HZ_NUM;

        self.ay_accum += AY_STEP_RATE_HZ * REFRESH_HZ_DEN;
        let ay_frame = (self.ay_accum / REFRESH_HZ_NUM) as usize;
        self.ay_accum %= REFRESH_HZ_NUM;

        self.wsg_buf.clear();
        self.bang_buf.clear();
        self.ay_buf.clear();
        let mut wsg_done = 0usize;
        let mut bang_done = 0usize;
        let mut ay_done = 0usize;

        for slice in 0..SLICES_PER_FRAME {
            if slice == 56 && self.main_irq_mask {
                if self.variant.is_namco() {
                    self.main_irq_line = true;
                } else {
                    self.main_nmi_pending = true;
                }
            }

            {
                let mut bus = MainBus {
                    variant: self.variant,
                    rom: &self.main_rom,
                    videoram: &mut self.videoram,
                    workram: &mut self.workram,
                    radarattr: &mut self.radarattr,
                    wsg: &mut self.wsg,
                    bang: &mut self.bang,
                    scrollx: &mut self.scrollx,
                    scrolly: &mut self.scrolly,
                    flip_screen: &mut self.flip_screen,
                    stars_enable: &mut self.stars_enable,
                    main_irq_mask: &mut self.main_irq_mask,
                    main_irq_line: &mut self.main_irq_line,
                    main_nmi_pending: &mut self.main_nmi_pending,
                    interrupt_vector: &mut self.interrupt_vector,
                    sound_latch: &mut self.sound_latch,
                    sound_irq_prev: &mut self.sound_irq_prev,
                    sound_irq_line: &mut self.sound_irq_line,
                    sound_muted: &mut self.sound_muted,
                    in_p1,
                    in_p2,
                    in_dsw1,
                    in_dsw2,
                };
                let target = self.main_cpu.cycles().saturating_add(main_slice);
                self.main_cpu.run(&mut bus, target);
            }

            if self.variant.is_namco() {
                let wsg_tgt = ((slice + 1) * wsg_frame) / SLICES_PER_FRAME;
                while wsg_done < wsg_tgt {
                    let raw = self.wsg.tick_mono();
                    if render_audio {
                        let s = (raw * 64).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
                        self.wsg_buf.push(s);
                    }
                    wsg_done += 1;
                }
                let bang_tgt = ((slice + 1) * bang_frame) / SLICES_PER_FRAME;
                while bang_done < bang_tgt {
                    let s = self.bang.tick_48khz();
                    if render_audio {
                        self.bang_buf.push(s);
                    }
                    bang_done += 1;
                }
            } else {
                {
                    let mut sbus = SoundBus {
                        rom: &self.sound_rom,
                        ram: &mut self.sound_ram,
                        ay1: &mut self.ay1,
                        ay2: &mut self.ay2,
                        ay1_addr: &mut self.ay1_addr,
                        ay2_addr: &mut self.ay2_addr,
                        sound_latch: self.sound_latch,
                        sound_irq_line: &mut self.sound_irq_line,
                    };
                    let target = self.sound_cpu.cycles().saturating_add(snd_slice);
                    self.sound_cpu.run(&mut sbus, target);
                }
                let ay_tgt = ((slice + 1) * ay_frame) / SLICES_PER_FRAME;
                while ay_done < ay_tgt {
                    self.ay1.clock_many(40);
                    self.ay2.clock_many(40);
                    if render_audio {
                        let s = if self.sound_muted {
                            0
                        } else {
                            let mix = (self.ay1.output() + self.ay2.output()) * 5_000.0;
                            mix as i16
                        };
                        self.ay_buf.push(s);
                    }
                    ay_done += 1;
                }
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
            if self.variant.is_namco() {
                self.mixer.mix_resampled_mono(&self.wsg_buf, route(1.5, NAMCO_WSG));
                self.mixer.mix_resampled_mono(&self.bang_buf, 256);
            } else {
                self.mixer.mix_resampled_mono(&self.ay_buf, route(0.60, ssg(5_000.0)));
            }
            self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.sound_cpu = crate::z80::power_on();
        self.videoram.fill(0);
        self.workram.fill(0);
        self.sound_ram.fill(0);
        self.radarattr.fill(0);
        self.wsg.reset(true);
        self.bang.reset();
        self.ay1 = Ym2149::ay38910();
        self.ay2 = Ym2149::ay38910();
        self.ay1_addr = 0;
        self.ay2_addr = 0;
        self.sound_latch = 0;
        self.sound_irq_prev = false;
        self.sound_irq_line = false;
        self.sound_muted = false;
        self.scrollx = 0;
        self.scrolly = 0;
        self.flip_screen = false;
        self.stars_enable = false;
        self.main_irq_mask = false;
        self.main_irq_line = false;
        self.main_nmi_pending = false;
        self.interrupt_vector = 0;
        self.mixer.reset();
        self.wsg_accum = 0;
        self.bang_accum = 0;
        self.ay_accum = 0;
        self.audio_frame_accum = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.screen_w as u32, height: SCREEN_H as u32, rgba: &self.rgba }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(50, 200);
    }

    fn fast_boot_frames(&self) -> usize {
        if self.variant.is_namco() { 780 } else { 90 }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"RLYX", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            self.videoram.state(io);
            self.workram.state(io);
            self.sound_ram.state(io);
            self.radarattr.state(io);
            self.wsg.state(io);
            self.bang.state(io);
            self.ay1.state(io);
            self.ay2.state(io);
            self.ay1_addr.state(io);
            self.ay2_addr.state(io);
            self.sound_latch.state(io);
            self.sound_irq_prev.state(io);
            self.sound_irq_line.state(io);
            self.sound_muted.state(io);
            self.scrollx.state(io);
            self.scrolly.state(io);
            self.flip_screen.state(io);
            self.stars_enable.state(io);
            self.main_irq_mask.state(io);
            self.main_irq_line.state(io);
            self.main_nmi_pending.state(io);
            self.interrupt_vector.state(io);
            self.wsg_accum.state(io);
            self.bang_accum.state(io);
            self.ay_accum.state(io);
            self.audio_frame_accum.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.workram)
    }
}

/// Constructs a Rally-X / Jungler / Loco-Motion family board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(RallyxDriver::new(rom_set, config)?))
}

fn decode_chars(rom: &[u8], swap_planes: bool) -> (Vec<u8>, usize) {
    let count = (rom.len() / 16).max(1);
    let mut out = vec![0u8; count * 64];
    for c in 0..count {
        let src = c * 16;
        let dst = c * 64;
        for y in 0..8 {
            for x in 0..8 {
                let byte = rom.get(src + y + if x < 4 { 8 } else { 0 }).copied().unwrap_or(0);
                let shift = 3 - (x & 3);
                let hi = (byte >> (4 + shift)) & 1;
                let lo = (byte >> shift) & 1;
                out[dst + y * 8 + x] = if swap_planes { (lo << 1) | hi } else { (hi << 1) | lo };
            }
        }
    }
    (out, count)
}

fn decode_sprites(rom: &[u8], jungler: bool) -> (Vec<u8>, usize) {
    let count = (rom.len() / 64).max(1);
    let mut out = vec![0u8; count * 256];
    let x_quads_rallyx = [8usize, 16, 24, 0];
    let x_quads_jungler = [8usize, 0, 24, 16];
    let x_quads = if jungler { x_quads_jungler } else { x_quads_rallyx };

    for s in 0..count {
        let src = s * 64;
        let dst = s * 256;
        for y in 0..16 {
            let y_off = if y >= 8 { 32 } else { 0 } + (y & 7);
            for x in 0..16 {
                let byte = rom.get(src + y_off + x_quads[x >> 2]).copied().unwrap_or(0);
                let shift = 3 - (x & 3);
                let hi = (byte >> (4 + shift)) & 1;
                let lo = (byte >> shift) & 1;
                out[dst + y * 16 + x] = if jungler { (lo << 1) | hi } else { (hi << 1) | lo };
            }
        }
    }
    (out, count)
}

fn decode_dots(rom: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; 8 * 16];
    for d in 0..8 {
        for y in 0..4 {
            for x in 0..4 {
                let byte = rom.get(d * 16 + y * 4 + x).copied().unwrap_or(3);
                let p0 = (byte >> 1) & 1;
                let p1 = byte & 1;
                out[d * 16 + y * 4 + x] = (p0 << 1) | p1;
            }
        }
    }
    out
}

fn decode_palette(proms: &[u8], is_namco: bool) -> ([[u8; 4]; 96], [u8; 256]) {
    let mut rgb = [[0u8; 4]; 96];
    // Resistor weights matching MAME rallyx_palette / jungler_palette:
    // Rally-X has a 1k pull-down on B only; Jungler/Loco-Motion/Tactician/Commando
    // have a 1k pull-down on all three RGB channels (scaled against star weights [150, 100]).
    let rg_pulldown = if is_namco { 0.0f64 } else { 1.0 / 1000.0 };
    let rg_g_tot = 1.0 / 1000.0 + 1.0 / 470.0 + 1.0 / 220.0 + rg_pulldown;
    let rg_w = [
        255.0 * (1.0 / 1000.0) / rg_g_tot,
        255.0 * (1.0 / 470.0) / rg_g_tot,
        255.0 * (1.0 / 220.0) / rg_g_tot,
    ];
    let b_g_tot = 1.0 / 470.0 + 1.0 / 220.0 + 1.0 / 1000.0;
    let b_w = [255.0 * (1.0 / 470.0) / b_g_tot, 255.0 * (1.0 / 220.0) / b_g_tot];
    let combine3 = |w: [f64; 3], b0: u8, b1: u8, b2: u8| -> u8 {
        let v = w[0] * f64::from(b0) + w[1] * f64::from(b1) + w[2] * f64::from(b2);
        (v + 0.5) as u8
    };
    let combine2 = |w: [f64; 2], b0: u8, b1: u8| -> u8 {
        let v = w[0] * f64::from(b0) + w[1] * f64::from(b1);
        (v + 0.5) as u8
    };
    for (i, slot) in rgb.iter_mut().take(32).enumerate() {
        let b = proms.get(i).copied().unwrap_or(0);
        let r = combine3(rg_w, b & 1, (b >> 1) & 1, (b >> 2) & 1);
        let g = combine3(rg_w, (b >> 3) & 1, (b >> 4) & 1, (b >> 5) & 1);
        let bl = combine2(b_w, (b >> 6) & 1, (b >> 7) & 1);
        *slot = [r, g, bl, 0xFF];
    }
    // Star colors 0x20..0x60 (2-bit R, G, B with [150, 100] ohm weights)
    let star_w = [102.0f64, 153.0f64];
    for i in 0..64usize {
        let r = combine2(star_w, (i & 1) as u8, ((i >> 1) & 1) as u8);
        let g = combine2(star_w, ((i >> 2) & 1) as u8, ((i >> 3) & 1) as u8);
        let bl = combine2(star_w, ((i >> 4) & 1) as u8, ((i >> 5) & 1) as u8);
        rgb[0x20 + i] = [r, g, bl, 0xFF];
    }
    let mut lut = [0u8; 256];
    for (i, slot) in lut.iter_mut().enumerate() {
        *slot = proms.get(0x20 + i).copied().unwrap_or(0) & 0x0F;
    }
    (rgb, lut)
}

fn build_stars() -> Vec<Star> {
    let mut stars = Vec::with_capacity(252);
    let mut generator = 0i32;
    for y in 0..256u16 {
        for x in 0..288u16 {
            generator <<= 1;
            let bit1 = (!generator >> 17) & 1;
            let bit2 = (generator >> 5) & 1;
            if (bit1 ^ bit2) != 0 {
                generator |= 1;
            }
            if (((!generator >> 16) & 1) != 0) && ((generator & 0xFE) == 0xFE) {
                let color = (!(generator >> 8) & 0x3F) as u8;
                if color != 0 && stars.len() < 252 {
                    stars.push(Star { x, y, color });
                }
            }
        }
    }
    stars
}
