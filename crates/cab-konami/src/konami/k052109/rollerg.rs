//! Konami Rollergames (`GX999`, 1991) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Konami `052001` custom CPU @ 3.000 MHz (`24 MHz / 8` E-clock)
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz
//! - Video: Konami `051316` 4bpp PSAC ROZ background + Konami `053244` / `053245`
//!   sprite generator + Konami `053252` CCU timing/IRQ controller,
//!   1024-entry big-endian xBGR555 palette (`288x224`, `ROT0`)
//! - Sound: Yamaha YM3812 OPL2 + Konami `053260` 4-channel PCM/KADPCM @ 3.579545 MHz
//!
//! Hardware memory maps, callbacks, and DIP switches are derived from audited
//! MAME `mame0289` `rollerg.cpp` (`BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use cab_sched::levels::{K053260, OPL, route};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309, Variant};
use forge_konami_snd::K053260;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

use crate::konami::chips::{
    GfxBank, K051316, K053244, K053252, KonamiPalFormat, KonamiPalette, KonamiSurface,
    k053244::K053244Sprite,
};
use crate::konami::k052109::common::{
    K052109_AUDIO_FRAMES, K052109_REFRESH_HZ, K052109_TOTAL_LINES, K052109_VBLANK_LINE, new_mixer,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Konami Rollergames boards.
pub const DRIVER_ID: &str = "konami_rollerg";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const SOUND_CLOCK_HZ: f64 = 3_579_545.0;
const SOUND_CLOCK_U32: u32 = 3_579_545;
const OPL_SAMPLE_RATE: f64 = SOUND_CLOCK_HZ / 72.0;
const K3260_SAMPLE_RATE: f64 = SOUND_CLOCK_HZ / 128.0;

#[inline]
fn sprite_callback(code: usize, color: u8) -> K053244Sprite {
    let prio_mask = if (color & 0x10) != 0 { 0 } else { 0x02 };
    K053244Sprite { code, color: 16 + usize::from(color & 0x0F), prio_mask }
}

#[inline]
fn zoom_callback(code: usize, color: u8) -> (usize, usize) {
    let final_code = code | (usize::from(color & 0x0F) << 8);
    let pal_idx = usize::from((color & 0x30) >> 4);
    (final_code, pal_idx * 16)
}

#[inline]
fn pack_rollerg_player(pad: ArcadePad) -> u8 {
    let mut v = 0xFFu8;
    if pad.has(ArcadePad::BTN2) {
        v &= !0x02;
    }
    if pad.has(ArcadePad::BTN1) {
        v &= !0x04;
    }
    if pad.has(ArcadePad::RIGHT) {
        v &= !0x08;
    }
    if pad.has(ArcadePad::LEFT) {
        v &= !0x10;
    }
    if pad.has(ArcadePad::DOWN) {
        v &= !0x20;
    }
    if pad.has(ArcadePad::UP) {
        v &= !0x40;
    }
    if pad.has(ArcadePad::START) {
        v &= !0x80;
    }
    v
}

struct RollergState {
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    zoom_rom: Vec<u8>,
    k053260_rom: Vec<u8>,
    work_ram: Vec<u8>,
    sound_ram: [u8; 0x800],
    palette: KonamiPalette,
    k053244: K053244,
    k051316: K051316,
    k053252: K053252,
    ym3812: Opl,
    k053260: K053260,
    rom_bank: u8,
    zoom_read_rom: bool,
    current_vpos: i32,
    main_irq_clear: bool,
    sound_irq_pending: bool,
    nmi_armed: bool,
    next_nmi_cycle: u64,
    port_p1: u8,
    port_p2: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

struct RollergMainBus<'a>(&'a mut RollergState);

impl Hd6309Bus for RollergMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let s = &mut *self.0;
        let a = usize::from(addr);
        match addr {
            0x0020 => 0xFF, // watchdog
            0x0030..=0x0031 => s.k053260.main_read((addr - 0x0030) as u8),
            0x0050 => s.port_p1,
            0x0051 => s.port_p2,
            0x0052 => s.dsw3,
            0x0053 => s.dsw1,
            0x0060 => s.dsw2,
            0x0061 => 0x7F, // pip_r
            0x0100..=0x010F => s.k053252.read(a - 0x0100, s.current_vpos),
            0x0300..=0x030F => s.k053244.reg_r(a - 0x0300, &s.sprite_rom),
            0x0800..=0x0FFF => {
                if s.zoom_read_rom {
                    s.k051316.rom_r(a - 0x0800, &s.zoom_rom)
                } else {
                    s.k051316.read(a - 0x0800)
                }
            }
            0x1000..=0x17FF => s.k053244.ram_r(a - 0x1000),
            0x1800..=0x1FFF => s.palette.read_u8(a - 0x1800),
            0x2000..=0x3AFF => s.work_ram[a - 0x2000],
            0x4000..=0x7FFF => {
                let raw_b = usize::from(s.rom_bank & 0x07);
                let b = if raw_b < 6 { raw_b } else { raw_b - 6 };
                let off = b * 0x4000 + (a - 0x4000);
                s.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x8000..=0xFFFF => {
                let off = 0x18000 + (a - 0x8000);
                s.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let s = &mut *self.0;
        let a = usize::from(addr);
        match addr {
            0x0010 => {
                s.zoom_read_rom = (val & 0x04) != 0;
                s.k051316.wrap = (val & 0x20) != 0;
            }
            0x0020 => {} // watchdog
            0x0030..=0x0031 => s.k053260.main_write((addr - 0x0030) as u8, val),
            0x0040 => s.sound_irq_pending = true,
            0x0100..=0x010F => {
                s.k053252.write(a - 0x0100, val);
                if s.k053252.take_int1_ack() {
                    s.main_irq_clear = true;
                }
            }
            0x0200..=0x020F => s.k051316.ctrl_w(a - 0x0200, val),
            0x0300..=0x030F => s.k053244.reg_w(a - 0x0300, val),
            0x0800..=0x0FFF => s.k051316.write(a - 0x0800, val),
            0x1000..=0x17FF => s.k053244.ram_w(a - 0x1000, val),
            0x1800..=0x1FFF => s.palette.write_u8(a - 0x1800, val),
            0x2000..=0x3AFF => s.work_ram[a - 0x2000] = val,
            _ => {}
        }
    }

    fn set_line(&mut self, val: u8) {
        self.0.rom_bank = val & 0x07;
    }
}

struct RollergSoundBus<'a>(&'a mut RollergState);

impl Z80Bus for RollergSoundBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let s = &mut *self.0;
        match addr {
            0x0000..=0x7FFF => s.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => s.sound_ram[usize::from(addr - 0x8000)],
            0xA000..=0xA02F => s.k053260.read((addr - 0xA000) as u8, Some(&s.k053260_rom)),
            0xC000..=0xC001 => s.ym3812.read_port((addr & 1) as u8),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, at: u64) {
        let s = &mut *self.0;
        match addr {
            0x8000..=0x87FF => s.sound_ram[usize::from(addr - 0x8000)] = val,
            0xA000..=0xA02F => s.k053260.write((addr - 0xA000) as u8, val, Some(&s.k053260_rom)),
            0xC000..=0xC001 => s.ym3812.write_port((addr & 1) as u8, val),
            0xFC00 => {
                // Clear NMI flip-flop; re-arm on next K053260 SH1 edge (64 T-states) after 4-cycle block
                s.nmi_armed = true;
                s.next_nmi_cycle = ((at.saturating_add(4) / 64) + 1) * 64;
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
        self.0.sound_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.sound_irq_pending = false;
        0xFF
    }

    fn nmi(&mut self, at: u64) -> bool {
        if self.0.nmi_armed && at >= self.0.next_nmi_cycle {
            self.0.nmi_armed = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, _at: u64) -> u64 {
        if self.0.nmi_armed { self.0.next_nmi_cycle } else { u64::MAX }
    }
}

/// Konami Rollergames (`GX999`) arcade board driver.
pub struct RollergDriver {
    desc: &'static RomSetDesc,
    main_cpu: Hd6309,
    sound_cpu: Z80,
    st: RollergState,
    sprite_gfx: GfxBank,
    zoom_gfx: GfxBank,
    surface: KonamiSurface,
    mixer: AudioMixer,
    config: DriverConfig,
    main_frac: f64,
    sound_frac: f64,
    opl_frac: f64,
    pcm_frac: f64,
    opl_buf: Vec<i16>,
    pcm_buf: Vec<i16>,
    audio_out: Vec<i16>,
}

impl RollergDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let sprite_rom = rom_set.require_region("k053244")?.to_vec();
        let zoom_rom = rom_set.require_region("k051316")?.to_vec();
        let k053260_rom = rom_set.require_region("k053260")?.to_vec();

        let sprite_gfx = GfxBank::decode_k051960_or_244(&sprite_rom, true);
        let zoom_gfx = GfxBank::decode_k051316(&zoom_rom, 4);

        let st = RollergState {
            main_rom,
            audio_rom,
            sprite_rom,
            zoom_rom,
            k053260_rom,
            work_ram: vec![0; 0x1B00],
            sound_ram: [0; 0x800],
            palette: KonamiPalette::new(1024, KonamiPalFormat::Xbgr555Be),
            k053244: K053244::new(-3, -1),
            k051316: K051316::new(4, 22, 1),
            k053252: K053252::new(),
            ym3812: Opl::ym3812(),
            k053260: K053260::with_clock(SOUND_CLOCK_U32),
            rom_bank: 0,
            zoom_read_rom: false,
            current_vpos: 0,
            main_irq_clear: false,
            sound_irq_pending: false,
            nmi_armed: true,
            next_nmi_cycle: 0,
            port_p1: 0xFF,
            port_p2: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x55,
            dsw3: 0xFF,
        };

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: Hd6309::with_variant(Variant::Konami052001),
            sound_cpu: crate::z80::power_on(),
            st,
            sprite_gfx,
            zoom_gfx,
            surface: KonamiSurface::new(288, 224, 16, 16),
            mixer: new_mixer(),
            config: *config,
            main_frac: 0.0,
            sound_frac: 0.0,
            opl_frac: 0.0,
            pcm_frac: 0.0,
            opl_buf: Vec::with_capacity(1024),
            pcm_buf: Vec::with_capacity(1024),
            audio_out: Vec::new(),
        };
        drv.update_dips();
        drv.reset();
        Ok(drv)
    }

    fn update_dips(&mut self) {
        let mut dsw1 = 0xFFu8;
        if self.config.free_play {
            dsw1 &= 0xF0;
        }
        let diff_bits: u8 = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Default | Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        // Lives = 3 (0x01), unused bit 2 high (0x04), Bonus 1/4 Cycle Winner (0x10), Demo Sounds On (0x00)
        self.st.dsw1 = dsw1;
        self.st.dsw2 = 0x01 | 0x04 | 0x10 | diff_bits;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        self.st.port_p1 = pack_rollerg_player(input.pads[0]);
        self.st.port_p2 = pack_rollerg_player(input.pads[1]);

        let mut dsw3 = 0xFFu8;
        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            dsw3 &= !0x04;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            dsw3 &= !0x10;
        }
        if input.pads[0].has(ArcadePad::COIN) {
            dsw3 &= !0x20;
        }
        if input.pads[0].has(ArcadePad::SERVICE) {
            dsw3 &= !0x80;
        }
        self.st.dsw3 = dsw3;
    }

    fn render_video(&mut self) {
        self.surface.clear(self.st.palette.get(16 * 16));
        self.st.k051316.zoom_draw(
            &mut self.surface,
            &self.zoom_gfx,
            &self.st.palette,
            false,
            1,
            0xFF,
            zoom_callback,
        );
        self.st.k053244.draw_sprites(
            &mut self.surface,
            &self.sprite_gfx,
            &self.st.palette,
            sprite_callback,
        );
    }
}

impl ArcadeDriver for RollergDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX999: K052001 @ 3.00 MHz, Z80 @ 3.58 MHz, K051316, K053244, K053252, YM3812, K053260"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.opl_buf.clear();
        self.pcm_buf.clear();

        let speed = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let line_hz = K052109_REFRESH_HZ * (K052109_TOTAL_LINES as f64);
        let main_per_line = (MAIN_CLOCK_HZ * speed) / line_hz;
        let sound_per_line = SOUND_CLOCK_HZ / line_hz;
        let opl_per_line = OPL_SAMPLE_RATE / line_hz;
        let pcm_per_line = K3260_SAMPLE_RATE / line_hz;

        for line in 0..K052109_TOTAL_LINES {
            self.st.current_vpos = line as i32;
            if line == K052109_VBLANK_LINE {
                self.main_cpu.set_irq(true);
            }

            self.main_frac += main_per_line;
            while self.main_frac >= 1.0 {
                let cyc = {
                    let mut bus = RollergMainBus(&mut self.st);
                    self.main_cpu.step(&mut bus)
                };
                self.main_frac -= f64::from(cyc);
                if self.st.main_irq_clear {
                    self.st.main_irq_clear = false;
                    self.main_cpu.set_irq(false);
                }
            }

            self.sound_frac += sound_per_line;
            let z80_budget = self.sound_frac.floor() as u64;
            if z80_budget > 0 {
                self.sound_frac -= z80_budget as f64;
                let target = self.sound_cpu.cycles().wrapping_add(z80_budget);
                let mut bus = RollergSoundBus(&mut self.st);
                self.sound_cpu.run(&mut bus, target);
            }

            self.opl_frac += opl_per_line;
            let opl_n = self.opl_frac.floor() as u32;
            if opl_n > 0 {
                self.opl_frac -= f64::from(opl_n);
                if render_audio {
                    for _ in 0..opl_n {
                        self.opl_buf.push(self.st.ym3812.step_sample());
                    }
                } else {
                    self.st.ym3812.step_timers_only(opl_n);
                }
            }

            self.pcm_frac += pcm_per_line;
            let pcm_n = self.pcm_frac.floor() as u32;
            if pcm_n > 0 {
                self.pcm_frac -= f64::from(pcm_n);
                for _ in 0..pcm_n {
                    let (l, r) = self.st.k053260.step_sample_stereo(&self.st.k053260_rom);
                    if render_audio {
                        self.pcm_buf.push(l);
                        self.pcm_buf.push(r);
                    }
                }
            }
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.mixer.begin_frame(K052109_AUDIO_FRAMES);
            self.mixer.mix_resampled_mono(&self.opl_buf, route(1.0, OPL));
            self.mixer.mix_resampled_sum(&self.pcm_buf, route(0.70, K053260));
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }
    }

    fn reset(&mut self) {
        self.st.work_ram.fill(0);
        self.st.sound_ram.fill(0);
        self.st.palette.reset();
        self.st.k053244.reset();
        self.st.k051316.reset();
        self.st.k053252.reset();
        self.st.ym3812.reset();
        self.st.k053260.reset();
        self.st.rom_bank = 0;
        self.st.zoom_read_rom = false;
        self.st.current_vpos = 0;
        self.st.main_irq_clear = false;
        self.st.sound_irq_pending = false;
        self.st.nmi_armed = true;
        self.st.next_nmi_cycle = 0;

        {
            let mut bus = RollergMainBus(&mut self.st);
            self.main_cpu.reset(&mut bus);
        }
        self.sound_cpu.reset();
        self.mixer.reset();
        self.main_frac = 0.0;
        self.sound_frac = 0.0;
        self.opl_frac = 0.0;
        self.pcm_frac = 0.0;
        self.audio_out.clear();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio_out
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.update_dips();
    }

    fn fast_boot_frames(&self) -> usize {
        180
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"RLRG", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.st.work_ram);
            io.bytes(&mut self.st.sound_ram);
            self.st.palette.state(io);
            self.st.k053244.state(io);
            self.st.k051316.state(io);
            self.st.k053252.state(io);
            self.st.ym3812.state(io);
            self.st.k053260.state(io);
            self.st.rom_bank.state(io);
            self.st.zoom_read_rom.state(io);
            self.st.current_vpos.state(io);
            self.st.main_irq_clear.state(io);
            self.st.sound_irq_pending.state(io);
            self.st.nmi_armed.state(io);
            self.st.next_nmi_cycle.state(io);

            self.main_frac.state(io);
            self.sound_frac.state(io);
            self.opl_frac.state(io);
            self.pcm_frac.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.st.work_ram)
    }
}

/// Constructs a Konami Rollergames driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(RollergDriver::new(rom_set, config)?))
}
