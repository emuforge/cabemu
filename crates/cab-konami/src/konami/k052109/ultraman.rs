//! Banpresto / Konami Ultraman arcade board driver (`ultraman.cpp`, `BSD-3-Clause`).
//!
//! Hardware summary:
//! - Main CPU: Motorola 68000 @ 12 MHz (`24 MHz / 2`)
//! - Sound CPU: Z80 @ 4 MHz (`24 MHz / 6`)
//! - Video: 3x `K051316` PSAC ROZ layers + `K051960` 128-sprite generator + 8192-entry xRGB555 palette
//! - Audio: `YM2151` @ 4 MHz + `OKIM6295` @ `1.056` MHz (Pin 7 HIGH)

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use cab_sched::levels::{MSM6295, YM2151, route};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    K052109_AUDIO_FRAMES, K052109_TOTAL_LINES, K052109_VBLANK_LINE, PMASK_1, new_mixer,
};
use crate::konami::chips::k051960::K051960Sprite;
use crate::konami::chips::{
    GfxBank, K051316, K051960, KonamiPalFormat, KonamiPalette, KonamiSurface, state_u16_slice,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "konami_ultraman";

const LINE_HZ: f64 = 6_000_000.0 / 384.0;
const M68K_CLOCK_HZ: f64 = 12_000_000.0;
const Z80_CLOCK_HZ: f64 = 4_000_000.0;

#[inline]
const fn xrgb555_to_xbgr555(w: u16) -> u16 {
    let r = (w >> 10) & 0x1F;
    let g = (w >> 5) & 0x1F;
    let b = w & 0x1F;
    (b << 10) | (g << 5) | r
}

#[inline]
const fn pack_ultraman_player(pad: ArcadePad) -> u8 {
    let mut v = 0xFFu8;
    if pad.has(ArcadePad::START) {
        v &= !0x01;
    }
    if pad.has(ArcadePad::UP) {
        v &= !0x02;
    }
    if pad.has(ArcadePad::DOWN) {
        v &= !0x04;
    }
    if pad.has(ArcadePad::LEFT) {
        v &= !0x08;
    }
    if pad.has(ArcadePad::RIGHT) {
        v &= !0x10;
    }
    if pad.has(ArcadePad::BTN1) {
        v &= !0x20;
    }
    if pad.has(ArcadePad::BTN2) {
        v &= !0x40;
    }
    if pad.has(ArcadePad::BTN3) {
        v &= !0x80;
    }
    v
}

struct UltramanState {
    // ROMs & decoded graphics
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    k051960_rom: Vec<u8>,
    oki_rom: Vec<u8>,
    zoom_gfx: [GfxBank; 3],
    sprites_gfx: GfxBank,
    // RAM
    work_ram: Vec<u8>, // 64 KiB (0x080000..0x08ffff)
    pal_raw: Vec<u16>, // 8192 raw xRGB555 palette words
    z80_ram: Vec<u8>,  // 16 KiB (0x8000..0xbfff)
    // ASICs
    k051316: [K051316; 3],
    k051960: K051960,
    palette: KonamiPalette,
    ym2151: Ym2151,
    oki: Oki6295,
    // Control & latches
    bank: [u8; 3],
    irq_enabled: bool,
    irq4_pending: bool,
    soundlatch: u8,
    nmi_latch: bool,
    nmi_enable: bool,
    nmi_prev_out: bool,
    z80_nmi_pulse: bool,
    // Input / config
    input: FrameInput,
    dsw1: u8,
    dsw2: u8,
    cpu_speed_pct: u32,
}

impl UltramanState {
    fn update_nmi(&mut self) {
        let out = self.nmi_latch && self.nmi_enable;
        if out && !self.nmi_prev_out {
            self.z80_nmi_pulse = true;
        }
        self.nmi_prev_out = out;
    }

    fn write_pal_word(&mut self, word_off: usize, data: u16, mask: u16) {
        let idx = word_off & 0x1FFF;
        let next = (self.pal_raw[idx] & !mask) | (data & mask);
        self.pal_raw[idx] = next;
        self.palette.write_u16(idx, xrgb555_to_xbgr555(next), 0xFFFF);
    }

    fn rebuild_palette(&mut self) {
        for (idx, &w) in self.pal_raw.iter().enumerate() {
            self.palette.write_u16(idx, xrgb555_to_xbgr555(w), 0xFFFF);
        }
    }

    fn read_system(&self) -> u8 {
        let mut v = 0xFFu8;
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x10;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) {
            v &= !0x20;
        }
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x40;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x80;
        }
        v
    }

    fn sprite_cb(raw_code: usize, raw_color: u8, _default_shadow: bool) -> K051960Sprite {
        let priority = if (raw_color & 0x80) != 0 { 0 } else { PMASK_1 };
        let color = (3072 / 16) + usize::from((raw_color & 0x7E) >> 1);
        K051960Sprite { code: raw_code, color, priority, shadow: false }
    }

    fn read_word_mapped(&mut self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x000000..=0x03FFFF => {
                let i = a as usize;
                let hi = self.main_rom.get(i).copied().unwrap_or(0);
                let lo = self.main_rom.get(i + 1).copied().unwrap_or(0);
                u16::from_be_bytes([hi, lo])
            }
            0x080000..=0x08FFFF => {
                let i = (a - 0x080000) as usize;
                u16::from_be_bytes([self.work_ram[i], self.work_ram[i + 1]])
            }
            0x180000..=0x183FFF => self.pal_raw[((a - 0x180000) >> 1) as usize],
            0x1C0000 => u16::from(self.read_system()),
            0x1C0002 => u16::from(pack_ultraman_player(self.input.pads[0])),
            0x1C0004 => u16::from(pack_ultraman_player(self.input.pads[1])),
            0x1C0006 => u16::from(self.dsw1),
            0x1C0008 => u16::from(self.dsw2),
            0x204000..=0x204FFF => u16::from(self.k051316[0].read(((a - 0x204000) >> 1) as usize)),
            0x205000..=0x205FFF => u16::from(self.k051316[1].read(((a - 0x205000) >> 1) as usize)),
            0x206000..=0x206FFF => u16::from(self.k051316[2].read(((a - 0x206000) >> 1) as usize)),
            0x304000..=0x30400F => {
                let off = ((a - 0x304000) >> 1) as usize;
                let rom = &self.k051960_rom;
                u16::from(self.k051960.read_1937(off, rom, Self::sprite_cb))
            }
            0x304800..=0x304FFF => {
                let off = ((a - 0x304800) >> 1) as usize;
                let rom = &self.k051960_rom;
                u16::from(self.k051960.read(off, rom, Self::sprite_cb))
            }
            _ => 0,
        }
    }

    fn write_masked(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0xFF_FFFE;
        match a {
            0x080000..=0x08FFFF => {
                let i = (a - 0x080000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.work_ram[i] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.work_ram[i + 1] = (data & 0xFF) as u8;
                }
            }
            0x180000..=0x183FFF => self.write_pal_word(((a - 0x180000) >> 1) as usize, data, mask),
            0x1C0010 if (mask & 0x00FF) != 0 => {
                self.irq_enabled = (data & 0x80) != 0;
                if !self.irq_enabled {
                    self.irq4_pending = false;
                }
            }
            0x1C0018 if (mask & 0x00FF) != 0 => {
                let d = (data & 0xFF) as u8;
                self.k051316[0].wrap = (d & 0x01) != 0;
                self.bank[0] = (d >> 1) & 1;
                self.k051316[1].wrap = (d & 0x04) != 0;
                self.bank[1] = (d >> 3) & 1;
                self.k051316[2].wrap = (d & 0x10) != 0;
                self.bank[2] = (d >> 5) & 1;
            }
            0x1C0020 if (mask & 0x00FF) != 0 => {
                self.soundlatch = (data & 0xFF) as u8;
            }
            0x1C0028 if (mask & 0x00FF) != 0 => {
                self.nmi_latch = true;
                self.update_nmi();
            }
            0x204000..=0x204FFF if (mask & 0x00FF) != 0 => {
                self.k051316[0].write(((a - 0x204000) >> 1) as usize, (data & 0xFF) as u8);
            }
            0x205000..=0x205FFF if (mask & 0x00FF) != 0 => {
                self.k051316[1].write(((a - 0x205000) >> 1) as usize, (data & 0xFF) as u8);
            }
            0x206000..=0x206FFF if (mask & 0x00FF) != 0 => {
                self.k051316[2].write(((a - 0x206000) >> 1) as usize, (data & 0xFF) as u8);
            }
            0x207F80..=0x207F9F if (mask & 0x00FF) != 0 => {
                self.k051316[0].ctrl_w(((a - 0x207F80) >> 1) as usize, (data & 0xFF) as u8);
            }
            0x207FA0..=0x207FBF if (mask & 0x00FF) != 0 => {
                self.k051316[1].ctrl_w(((a - 0x207FA0) >> 1) as usize, (data & 0xFF) as u8);
            }
            0x207FC0..=0x207FDF if (mask & 0x00FF) != 0 => {
                self.k051316[2].ctrl_w(((a - 0x207FC0) >> 1) as usize, (data & 0xFF) as u8);
            }
            0x304000..=0x30400F if (mask & 0x00FF) != 0 => {
                let _ =
                    self.k051960.write_1937(((a - 0x304000) >> 1) as usize, (data & 0xFF) as u8);
            }
            0x304800..=0x304FFF if (mask & 0x00FF) != 0 => {
                self.k051960.write(((a - 0x304800) >> 1) as usize, (data & 0xFF) as u8);
            }
            _ => {}
        }
    }
}

impl M68kBus for UltramanState {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        let w = self.read_word_mapped(a & !1);
        if (a & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_word_mapped(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        if (a & 1) == 0 {
            self.write_masked(a, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_masked(a & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_masked(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.irq4_pending && self.irq_enabled { 4 } else { 0 }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 4 {
            self.irq4_pending = false;
        }
        None
    }
}

struct UltramanZ80Bus<'a> {
    st: &'a mut UltramanState,
}

impl Z80Bus for UltramanZ80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.st.audio_rom.get(usize::from(addr)).copied().unwrap_or(0),
            0x8000..=0xBFFF => self.st.z80_ram[usize::from(addr - 0x8000)],
            0xC000 => self.st.soundlatch,
            0xE000 => self.st.oki.read_status(),
            0xF000..=0xF001 => self.st.ym2151.read_status(),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0xBFFF => self.st.z80_ram[usize::from(addr - 0x8000)] = val,
            0xD000 => {
                self.st.nmi_enable = (val & 0x01) != 0;
                self.st.update_nmi();
            }
            0xE000 => self.st.oki.write(val, &self.st.oki_rom),
            0xF000 => self.st.ym2151.write_address(val),
            0xF001 => self.st.ym2151.write_data(val),
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, port: u16, _val: u8, _at: u64) -> u32 {
        if (port & 0xFF) == 0 {
            self.st.nmi_latch = false;
            self.st.update_nmi();
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }
}

/// Banpresto / Konami Ultraman arcade board driver.
pub struct UltramanDriver {
    desc: &'static RomSetDesc,
    m68k: M68kCpu,
    z80: Z80Cpu,
    state: UltramanState,
    surface: KonamiSurface,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    ym_acc: f64,
    oki_acc: f64,
}

impl UltramanDriver {
    fn render_screen(&mut self) {
        self.surface.clear([0, 0, 0, 0xFF]);
        let st = &self.state;
        let bank = st.bank;

        st.k051316[2].zoom_draw(
            &mut self.surface,
            &st.zoom_gfx[2],
            &st.palette,
            true,
            0,
            0,
            |code, color| {
                let c = code | (usize::from(color & 0x07) << 8) | (usize::from(bank[2]) << 11);
                let pal = ((2048 / 16) + usize::from((color & 0xF8) >> 3)) * 16;
                (c, pal)
            },
        );
        st.k051316[1].zoom_draw(
            &mut self.surface,
            &st.zoom_gfx[1],
            &st.palette,
            false,
            0,
            0,
            |code, color| {
                let c = code | (usize::from(color & 0x07) << 8) | (usize::from(bank[1]) << 11);
                let pal = ((1024 / 16) + usize::from((color & 0xF8) >> 3)) * 16;
                (c, pal)
            },
        );
        st.k051316[0].zoom_draw(
            &mut self.surface,
            &st.zoom_gfx[0],
            &st.palette,
            false,
            1,
            0xFF,
            |code, color| {
                let c = code | (usize::from(color & 0x07) << 8) | (usize::from(bank[0]) << 11);
                let pal = usize::from((color & 0xF8) >> 3) * 16;
                (c, pal)
            },
        );
        st.k051960.draw_sprites(
            &mut self.surface,
            &st.sprites_gfx,
            &st.palette,
            -1,
            -1,
            UltramanState::sprite_cb,
        );
    }

    fn step_audio_line(&mut self, render_audio: bool) {
        let ym_per_line = (Z80_CLOCK_HZ / 64.0) / LINE_HZ;
        self.ym_acc += ym_per_line;
        let ym_steps = self.ym_acc as u32;
        self.ym_acc -= f64::from(ym_steps);
        if render_audio {
            for _ in 0..ym_steps {
                let (l, r) = self.state.ym2151.step_sample();
                self.ym_buf.push(l);
                self.ym_buf.push(r);
            }
        } else {
            self.state.ym2151.step_timers_only(ym_steps);
        }

        let oki_per_line = (1_056_000.0 / f64::from(self.state.oki.clocks_per_sample())) / LINE_HZ;
        self.oki_acc += oki_per_line;
        let oki_steps = self.oki_acc as u32;
        self.oki_acc -= f64::from(oki_steps);
        for _ in 0..oki_steps {
            let s = self.state.oki.step_sample(&self.state.oki_rom);
            if render_audio {
                self.oki_buf.push(s);
            }
        }
    }
}

impl ArcadeDriver for UltramanDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami/Banpresto Ultraman (M68000 12 MHz + Z80 + 3x K051316 + K051960 + YM2151 + OKIM6295)"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        if render_audio {
            self.ym_buf.clear();
            self.oki_buf.clear();
        }

        let m68k_line =
            (((M68K_CLOCK_HZ / LINE_HZ) as u64) * u64::from(self.state.cpu_speed_pct)) / 100;
        let z80_line = (Z80_CLOCK_HZ / LINE_HZ) as u64;

        for line in 0..K052109_TOTAL_LINES {
            if line == K052109_VBLANK_LINE {
                self.state.k051960.vblank_dma();
                if self.state.irq_enabled {
                    self.state.irq4_pending = true;
                    self.m68k.invalidate_irq_cache();
                }
            }
            self.state.k051960.tick_busy();

            let m_target = self.m68k.cycles() + m68k_line;
            self.m68k.run(&mut self.state, m_target);

            if self.state.z80_nmi_pulse {
                self.state.z80_nmi_pulse = false;
                self.z80.nmi();
            }
            let z_target = self.z80.cycles() + z80_line;
            let mut zbus = UltramanZ80Bus { st: &mut self.state };
            self.z80.run(&mut zbus, z_target);

            self.step_audio_line(render_audio);
        }

        if render_video {
            self.render_screen();
        }

        if render_audio {
            self.mixer.begin_frame(K052109_AUDIO_FRAMES);
            self.mixer.mix_resampled_stereo(&self.ym_buf, route(1.0, YM2151));
            self.mixer.mix_resampled_mono(&self.oki_buf, route(0.50, MSM6295));
            self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.state.work_ram.fill(0);
        self.state.pal_raw.fill(0);
        self.state.z80_ram.fill(0);
        for k in &mut self.state.k051316 {
            k.reset();
        }
        self.state.k051960.reset();
        self.state.palette.reset();
        self.state.ym2151.reset();
        self.state.oki.reset();
        self.state.bank = [0; 3];
        self.state.irq_enabled = false;
        self.state.irq4_pending = false;
        self.state.soundlatch = 0;
        self.state.nmi_latch = false;
        self.state.nmi_enable = false;
        self.state.nmi_prev_out = false;
        self.state.z80_nmi_pulse = false;
        self.ym_acc = 0.0;
        self.oki_acc = 0.0;
        self.mixer.reset();
        self.m68k.reset(&mut self.state);
        self.z80.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.cpu_speed_pct = config.cpu_speed_percent.clamp(25, 400);
        self.state.dsw1 = 0xFF;
        let diff = match config.difficulty {
            Difficulty::Default | Difficulty::Normal => 0x30,
            Difficulty::Easiest | Difficulty::Easy => 0x10,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        // Upright (0x00), Single (0x40), Demo Sounds On (0x00), Allow Continue (0x04)
        self.state.dsw2 = 0x47 | diff;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ULTR", 1, |io, _| {
            self.m68k.state(io);
            self.z80.state(io);
            io.bytes(&mut self.state.work_ram);
            state_u16_slice(io, &mut self.state.pal_raw);
            io.bytes(&mut self.state.z80_ram);
            for k in &mut self.state.k051316 {
                k.state(io);
            }
            self.state.k051960.state(io);
            self.state.ym2151.state(io);
            self.state.oki.state(io);
            io.bytes(&mut self.state.bank);
            self.state.irq_enabled.state(io);
            self.state.irq4_pending.state(io);
            self.state.soundlatch.state(io);
            self.state.nmi_latch.state(io);
            self.state.nmi_enable.state(io);
            self.state.nmi_prev_out.state(io);
            self.state.z80_nmi_pulse.state(io);
            self.mixer.state(io);
            if io.loading() {
                self.state.rebuild_palette();
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.work_ram)
    }
}

/// Instantiates a Konami/Banpresto Ultraman arcade board driver from `rom_set`.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = rom_set.require_region("maincpu")?.to_vec();
    let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
    let k051960_rom = rom_set.require_region("k051960")?.to_vec();
    let z1 = rom_set.require_region("k051316_1")?;
    let z2 = rom_set.require_region("k051316_2")?;
    let z3 = rom_set.require_region("k051316_3")?;
    let oki_rom = rom_set.region("oki").unwrap_or(&[]).to_vec();

    let zoom_gfx = [
        GfxBank::decode_k051316(z1, 4),
        GfxBank::decode_k051316(z2, 4),
        GfxBank::decode_k051316(z3, 4),
    ];
    let sprites_gfx = GfxBank::decode_k051960_or_244(&k051960_rom, false);

    let state = UltramanState {
        main_rom,
        audio_rom,
        k051960_rom,
        oki_rom,
        zoom_gfx,
        sprites_gfx,
        work_ram: vec![0; 0x10000],
        pal_raw: vec![0; 8192],
        z80_ram: vec![0; 0x4000],
        k051316: [K051316::new(4, 8, 0), K051316::new(4, 8, 0), K051316::new(4, 8, 0)],
        k051960: K051960::new(),
        palette: KonamiPalette::new(8192, KonamiPalFormat::Xbgr555Be),
        ym2151: Ym2151::new(),
        oki: Oki6295::new(true),
        bank: [0; 3],
        irq_enabled: false,
        irq4_pending: false,
        soundlatch: 0,
        nmi_latch: false,
        nmi_enable: false,
        nmi_prev_out: false,
        z80_nmi_pulse: false,
        input: FrameInput::default(),
        dsw1: 0xFF,
        dsw2: 0x77,
        cpu_speed_pct: 100,
    };

    let mut drv = UltramanDriver {
        desc: rom_set.desc,
        m68k: M68kCpu::new(),
        z80: crate::z80::power_on(),
        state,
        surface: KonamiSurface::new(288, 224, 16, 16),
        mixer: new_mixer(),
        ym_buf: Vec::with_capacity(2048),
        oki_buf: Vec::with_capacity(1024),
        ym_acc: 0.0,
        oki_acc: 0.0,
    };
    drv.apply_config(config);
    drv.reset();
    Ok(Box::new(drv))
}
