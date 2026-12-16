//! Irem M47 Oli-Boo-Chu / Punching Kid arcade board driver (`olibochu` and `punchkid`).
//!
//! Hardware modeled from audited MAME `mame0289` (`src/mame/irem/olibochu.cpp`, BSD-3-Clause):
//! - Main CPU: Zilog Z80 at `3.072 MHz` (`18.432 MHz / 6`), receiving scanline `RST 08h`
//!   (`0xCF`) at line `128` and VBlank `RST 10h` (`0xD7`) at line `248`;
//! - Sound CPU: Zilog Z80 at `3.072 MHz` (`18.432 MHz / 6`), receiving periodic IRQs at
//!   lines `128` and `248` and reading dual encoded 4-bit latches from main CPU writes to
//!   `0xA800..=0xA801`;
//! - Sound chips: General Instrument AY-3-8910 PSG at `1.536 MHz` (`18.432 MHz / 12`,
//!   AC-coupled through a first-order DC blocker so idle audio floor is exact zero) plus
//!   Harris HC55516/HC55536 CVSD 1-bit speech decoder clocked at `16 kHz` (`1` bit per
//!   scanline) from the 8 KiB `"samples"` ROM, mixed via [`AudioMixer`];
//! - Video: `256 x 240` visible (`384 x 256` total, visible `y = 8..248`) at exact `62.5 Hz`,
//!   `Rotate270` (`ROT270`), two-priority `32 x 32` 2bpp `8x8` tilemap (category 0 opaque
//!   behind sprites, category 1 transparent over sprites), `16` 8x8 sprites (`0x9800..=0x983F`)
//!   and `8` 16x16 sprites (`0x9000..=0x901F`), and resistor-weighted 32-color PROM palette
//!   with 256-entry char and sprite color lookup PROMs (bank `0x10` for `olibochu`, `0x00`
//!   for `punchkid`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_hc55516::{CvsdVariant, Hc55516};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

pub use super::olibochu_roms::ROM_SETS;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Irem M47 Oli-Boo-Chu / Punching Kid hardware.
pub const DRIVER_ID: &str = "irem_olibochu";

/// Visible native framebuffer width in pixels.
const SCREEN_W: u32 = 256;
/// Visible native framebuffer height in pixels (`248 - 8`).
const SCREEN_H: u32 = 240;
/// First visible scanline (`visarea(0, 255, 8, 247)`).
const VIS_Y0: i32 = 8;
/// Total scanlines per frame.
const VTOTAL: usize = 256;
/// Main and audio Z80 clock frequency in Hz (`18.432 MHz / 3 / 2`).
const CPU_CLOCK_HZ: u64 = 3_072_000;
/// Exact Z80 T-states per scanline (`3_072_000 / 16_000 = 192`).
const CYCLES_PER_LINE: u64 = 192;
/// Exact vertical refresh rate in Hz (`6_144_000 / (384 * 256) = 62.5`).
const REFRESH_HZ_MILLI: u64 = 62_500;

/// Builds the 512-entry indirect palette from the 3 color PROMs (`c-1.n2`, `c-2.k6`, `c-3.d6`).
fn build_palette(proms: &[u8], is_punchkid: bool) -> Palette {
    // Resistor weights: [1000, 470, 220] for R & G; [470, 220] for B (MAME compute_resistor_weights).
    let g_1000 = 1.0_f64 / 1000.0;
    let g_470 = 1.0_f64 / 470.0;
    let g_220 = 1.0_f64 / 220.0;
    let rg_sum = g_1000 + g_470 + g_220;
    let b_sum = g_470 + g_220;

    let wr = [255.0 * g_1000 / rg_sum, 255.0 * g_470 / rg_sum, 255.0 * g_220 / rg_sum];
    let wb = [255.0 * g_470 / b_sum, 255.0 * g_220 / b_sum];

    let mut indirect = [[0u8; 3]; 32];
    for (i, slot) in indirect.iter_mut().enumerate() {
        let p = proms.get(i).copied().unwrap_or(0);
        let r = (f64::from(p & 1) * wr[0]
            + f64::from((p >> 1) & 1) * wr[1]
            + f64::from((p >> 2) & 1) * wr[2]
            + 0.5) as u8;
        let g = (f64::from((p >> 3) & 1) * wr[0]
            + f64::from((p >> 4) & 1) * wr[1]
            + f64::from((p >> 5) & 1) * wr[2]
            + 0.5) as u8;
        let b = (f64::from((p >> 6) & 1) * wb[0] + f64::from((p >> 7) & 1) * wb[1] + 0.5) as u8;
        *slot = [r, g, b];
    }

    let bank = if is_punchkid { 0x00usize } else { 0x10usize };
    let mut pal = Palette::new(512);
    for i in 0..256 {
        let c_idx = usize::from(proms.get(0x20 + i).copied().unwrap_or(0) & 0x0F) | bank;
        let [r, g, b] = indirect[c_idx];
        pal.set_rgb(i, r, g, b);

        let s_idx = usize::from(proms.get(0x120 + i).copied().unwrap_or(0) & 0x0F) | bank;
        let [sr, sg, sb] = indirect[s_idx];
        pal.set_rgb(256 + i, sr, sg, sb);
    }
    pal
}

/// Decodes 2bpp planar `8x8` tiles (`STEP8(7, -1)` = LSB-first X order).
fn decode_gfx8x8(rom: &[u8]) -> Vec<u8> {
    let plane_bytes = rom.len() / 2;
    let num_tiles = plane_bytes / 8;
    let mut out = vec![0u8; num_tiles * 64];
    for tile in 0..num_tiles {
        for y in 0..8 {
            let b0 = rom[tile * 8 + y];
            let b1 = rom[plane_bytes + tile * 8 + y];
            let row = tile * 64 + y * 8;
            for x in 0..8 {
                let p0 = (b0 >> x) & 1;
                let p1 = (b1 >> x) & 1;
                out[row + x] = (p1 << 1) | p0;
            }
        }
    }
    out
}

/// Decodes 2bpp planar `16x16` sprites (`{ STEP8(7, -1), STEP8(128 + 7, -1) }`).
fn decode_gfx16x16(rom: &[u8]) -> Vec<u8> {
    let plane_bytes = rom.len() / 2;
    let num_sprites = plane_bytes / 32;
    let mut out = vec![0u8; num_sprites * 256];
    for spr in 0..num_sprites {
        for y in 0..16 {
            let off_l = spr * 32 + y;
            let off_r = spr * 32 + 16 + y;
            let l0 = rom[off_l];
            let l1 = rom[plane_bytes + off_l];
            let r0 = rom[off_r];
            let r1 = rom[plane_bytes + off_r];
            let row = spr * 256 + y * 16;
            for x in 0..8 {
                out[row + x] = (((l1 >> x) & 1) << 1) | ((l0 >> x) & 1);
                out[row + 8 + x] = (((r1 >> x) & 1) << 1) | ((r0 >> x) & 1);
            }
        }
    }
    out
}

/// Bus adapter for the Oli-Boo-Chu sound Z80 CPU.
struct OlibochuSoundBus<'a> {
    sound_rom: &'a [u8],
    sound_ram: &'a mut [u8; 0x0400],
    ay: &'a mut Ym2149,
    ay_addr: &'a mut u8,
    cvsd: &'a mut Hc55516,
    soundlatch0: u8,
    soundlatch1: &'a mut u8,
    sample_latch: &'a mut u8,
    sample_address: &'a mut u16,
    irq_pending: &'a mut bool,
}

impl Z80Bus for OlibochuSoundBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x1FFF => self.sound_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x6000..=0x63FF => self.sound_ram[usize::from(address - 0x6000)],
            0x7000 => (self.soundlatch0 & 0x0F) | ((*self.soundlatch1 << 4) & 0xF0),
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x6000..=0x63FF => self.sound_ram[usize::from(address - 0x6000)] = value,
            0x7000 => *self.ay_addr = value & 0x0F,
            0x7001 => self.ay.write(*self.ay_addr, value),
            0x7004 => *self.sample_latch = value,
            0x7006 => {
                if (value & 0x80) != 0 {
                    *self.soundlatch1 = 0;
                    *self.sample_address = u16::from(*self.sample_latch).wrapping_mul(0x20 * 8);
                }
                // HC55516 FZQ is active-low: bit 7 == 0 forces silence, bit 7 == 1 plays.
                self.cvsd.set_silence((value & 0x80) == 0);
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
        *self.irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if *self.irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

/// Complete Oli-Boo-Chu sound subsystem (Z80 + AY-3-8910 + HC55516 CVSD + DC blocker + mixer).
#[derive(Clone, Debug)]
struct OlibochuSound {
    cpu: Z80Cpu,
    sound_rom: Vec<u8>,
    sample_rom: Vec<u8>,
    sound_ram: [u8; 0x0400],
    ay: Ym2149,
    ay_addr: u8,
    cvsd: Hc55516,
    sound_command: u16,
    soundlatch0: u8,
    soundlatch1: u8,
    sample_latch: u8,
    sample_address: u16,
    irq_pending: bool,
    ay_clock_acc: u64,
    sample_acc: u64,
    frame_sample_frac: u64,
    dc_prev_in: f32,
    dc_prev_out: f32,
    sample_buf: Vec<i16>,
    mixer: AudioMixer,
}

impl OlibochuSound {
    fn new(sound_rom: Vec<u8>, sample_rom: Vec<u8>) -> Self {
        let mut snd = Self {
            cpu: crate::z80::power_on(),
            sound_rom,
            sample_rom,
            sound_ram: [0; 0x0400],
            ay: Ym2149::ay38910(),
            ay_addr: 0,
            cvsd: Hc55516::with_variant(CvsdVariant::Hc55516),
            sound_command: 0,
            soundlatch0: 0,
            soundlatch1: 0,
            sample_latch: 0,
            sample_address: 0,
            irq_pending: false,
            ay_clock_acc: 0,
            sample_acc: 0,
            frame_sample_frac: 0,
            dc_prev_in: 0.0,
            dc_prev_out: 0.0,
            sample_buf: Vec::with_capacity(1024),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        snd.reset();
        snd
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.sound_ram.fill(0);
        self.ay = Ym2149::ay38910();
        self.ay_addr = 0;
        self.cvsd.reset();
        self.cvsd.set_silence(true);
        self.sound_command = 0;
        self.soundlatch0 = 0;
        self.soundlatch1 = 0;
        self.sample_latch = 0;
        self.sample_address = 0;
        self.irq_pending = false;
        self.ay_clock_acc = 0;
        self.sample_acc = 0;
        self.frame_sample_frac = 0;
        self.dc_prev_in = 0.0;
        self.dc_prev_out = 0.0;
        self.sample_buf.clear();
        self.mixer.reset();
    }

    fn begin_frame(&mut self) {
        self.sample_buf.clear();
    }

    /// Writes byte `offset` (`0` = high byte, `1` = low byte) of the 16-bit sound command word.
    fn write_sound_command(&mut self, offset: u8, data: u8) {
        let prev_lo = self.sound_command & 0x003F;
        if offset == 0 {
            self.sound_command = (self.sound_command & 0x00FF) | (u16::from(data) << 8);
        } else {
            self.sound_command = (self.sound_command & 0xFF00) | u16::from(data);
        }

        let hi = self.sound_command & 0xFFC0;
        let lo = self.sound_command & 0x003F;

        // Low 6 bits are edge-triggered priority-encoded into soundlatch1 (d4..d7).
        if lo != 0 && lo != prev_lo {
            let c = (lo.leading_zeros() as u8).wrapping_sub(10);
            self.soundlatch1 = c & 0x0F;
        }

        // High 10 bits are priority-encoded into soundlatch0 (d0..d3).
        let c = 16u8.wrapping_sub(hi.trailing_zeros() as u8);
        self.soundlatch0 = c & 0x0F;
    }

    /// Advances the HC55516 CVSD speech decoder by one `16 kHz` bit clock (`1` per scanline).
    fn tick_cvsd(&mut self) {
        if !self.sample_rom.is_empty() {
            let byte_idx = (usize::from(self.sample_address) >> 3) % self.sample_rom.len();
            let bit_shift = (!self.sample_address) & 7;
            let bit = ((self.sample_rom[byte_idx] >> bit_shift) & 1) != 0;
            let _ = self.cvsd.clock_bit(bit);
        }
        self.sample_address = self.sample_address.wrapping_add(1);
    }

    /// Advances the sound Z80, AY-3-8910, and `44.1 kHz` mono sample generator by `cycles`.
    fn step_cycles(&mut self, cycles: u64, render_audio: bool) {
        let mut remaining = cycles;
        while remaining > 0 {
            // 32 Z80 cycles = 16 AY clocks (~0.46 samples @ 44.1 kHz).
            let chunk = remaining.min(32);
            remaining -= chunk;

            let target = self.cpu.cycles() + chunk;
            let mut bus = OlibochuSoundBus {
                sound_rom: &self.sound_rom,
                sound_ram: &mut self.sound_ram,
                ay: &mut self.ay,
                ay_addr: &mut self.ay_addr,
                cvsd: &mut self.cvsd,
                soundlatch0: self.soundlatch0,
                soundlatch1: &mut self.soundlatch1,
                sample_latch: &mut self.sample_latch,
                sample_address: &mut self.sample_address,
                irq_pending: &mut self.irq_pending,
            };
            self.cpu.run(&mut bus, target);

            self.ay_clock_acc += chunk;
            let ay_clocks = (self.ay_clock_acc / 2) as u32;
            self.ay_clock_acc %= 2;
            if ay_clocks > 0 {
                self.ay.clock_many(ay_clocks);
            }

            self.sample_acc += chunk * u64::from(DEFAULT_SAMPLE_RATE);
            while self.sample_acc >= CPU_CLOCK_HZ {
                self.sample_acc -= CPU_CLOCK_HZ;
                if render_audio {
                    let s = self.mix_sample();
                    self.sample_buf.push(s);
                }
            }
        }
    }

    fn mix_sample(&mut self) -> i16 {
        // AC-couple unipolar AY-3-8910 output (0.0..=3.0) with a first-order DC blocker so the
        // idle audio floor decays cleanly to exact zero.
        let ay_raw = self.ay.output() * 0.34;
        let mut ay_hp = ay_raw - self.dc_prev_in + 0.996 * self.dc_prev_out;
        if ay_hp.abs() < 1.0e-5 && ay_raw == 0.0 && self.dc_prev_in == 0.0 {
            ay_hp = 0.0;
        }
        self.dc_prev_in = ay_raw;
        self.dc_prev_out = ay_hp;

        let cvsd = if self.cvsd.is_silence() {
            0.0_f32
        } else {
            f32::from(self.cvsd.output()) / 32_768.0 * 0.45
        };
        let mixed = ay_hp + cvsd;
        (mixed * 22_000.0).clamp(-32_768.0, 32_767.0) as i16
    }

    fn finish_frame(&mut self, render_audio: bool) -> &[i16] {
        self.frame_sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * 1000;
        let out_frames = ((self.frame_sample_frac / REFRESH_HZ_MILLI) as usize).max(1);
        self.frame_sample_frac %= REFRESH_HZ_MILLI;

        self.mixer.begin_frame(out_frames);
        if render_audio && !self.sample_buf.is_empty() {
            self.mixer.mix_resampled_mono(&self.sample_buf, 256);
        }
        self.mixer.finish_frame(render_audio)
    }
}

impl Stateful for OlibochuSound {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"OBCS", 1, |io, _| {
            self.cpu.state(io);
            self.sound_ram.state(io);
            self.ay.state(io);
            self.ay_addr.state(io);
            self.cvsd.state(io);
            self.sound_command.state(io);
            self.soundlatch0.state(io);
            self.soundlatch1.state(io);
            self.sample_latch.state(io);
            self.sample_address.state(io);
            self.irq_pending.state(io);
            self.ay_clock_acc.state(io);
            self.sample_acc.state(io);
            self.frame_sample_frac.state(io);
            self.dc_prev_in.state(io);
            self.dc_prev_out.state(io);
            self.mixer.state(io);
        });
    }
}

/// Bus adapter exposing Oli-Boo-Chu memory-mapped hardware to the main Z80 CPU.
struct OlibochuMainBus<'a> {
    main_rom: &'a [u8],
    work_ram: &'a mut [u8; 0x1000],
    videoram: &'a mut [u8; 0x0400],
    colorram: &'a mut [u8; 0x0400],
    spriteram0: &'a mut [u8; 0x0040],
    spriteram1: &'a mut [u8; 0x0020],
    flip_screen: &'a mut bool,
    main_irq_pending: &'a mut bool,
    main_irq_vector: u8,
    in0: u8,
    in1: u8,
    in2: u8,
    dsw0: u8,
    dsw2: u8,
    sound: &'a mut OlibochuSound,
    line_start_cycle: u64,
    line_sound_done: &'a mut u64,
    cpu_speed_pct: u64,
    render_audio: bool,
}

impl OlibochuMainBus<'_> {
    fn sync_sound_to(&mut self, at: u64) {
        let elapsed_main = at.saturating_sub(self.line_start_cycle);
        let desired = if self.cpu_speed_pct == 100 {
            elapsed_main
        } else {
            (elapsed_main * 100) / self.cpu_speed_pct
        }
        .min(CYCLES_PER_LINE);
        if desired > *self.line_sound_done {
            let delta = desired - *self.line_sound_done;
            *self.line_sound_done = desired;
            self.sound.step_cycles(delta, self.render_audio);
        }
    }
}

impl Z80Bus for OlibochuMainBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x83FF => self.videoram[usize::from(address - 0x8000)],
            0x8400..=0x87FF => self.colorram[usize::from(address - 0x8400)],
            0xA000 => self.in0,
            0xA001 => self.in1,
            0xA002 => self.in2,
            0xA003 => self.dsw0,
            0xA004 => 0xFF, // DSW1: unused on hardware
            0xA005 => self.dsw2,
            0xF000..=0xFFFF => self.work_ram[usize::from(address - 0xF000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x8000..=0x83FF => self.videoram[usize::from(address - 0x8000)] = value,
            0x8400..=0x87FF => self.colorram[usize::from(address - 0x8400)] = value,
            0x9000..=0x901F => self.spriteram1[usize::from(address - 0x9000)] = value,
            0x9800..=0x983F => self.spriteram0[usize::from(address - 0x9800)] = value,
            0xA800..=0xA801 => {
                self.sync_sound_to(at);
                self.sound.write_sound_command((address & 1) as u8, value);
            }
            0xA802 => {
                *self.flip_screen = (value & 0x80) != 0;
            }
            0xF000..=0xFFFF => self.work_ram[usize::from(address - 0xF000)] = value,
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
        *self.main_irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if *self.main_irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.main_irq_pending = false;
        self.main_irq_vector
    }
}

/// Complete Irem M47 Oli-Boo-Chu / Punching Kid arcade board driver.
pub struct OlibochuDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: Z80Cpu,
    main_rom: Vec<u8>,
    work_ram: [u8; 0x1000],
    videoram: [u8; 0x0400],
    colorram: [u8; 0x0400],
    spriteram0: [u8; 0x0040],
    spriteram1: [u8; 0x0020],
    flip_screen: bool,
    main_irq_pending: bool,
    main_irq_vector: u8,
    main_speed_rem: u64,
    sound: OlibochuSound,
    gfx8x8: Vec<u8>,
    gfx16x16: Vec<u8>,
    palette: Palette,
    fb: Framebuffer,
}

impl OlibochuDriver {
    /// Creates a new Oli-Boo-Chu / Punching Kid board driver from a validated ROM set.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let is_punchkid = rom_set.desc.shortname == "punchkid";
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let sound_rom = rom_set.require_region("audiocpu")?.to_vec();
        let sample_rom = rom_set.require_region("samples")?.to_vec();
        let gfx8x8_raw = rom_set.require_region("gfx8x8")?;
        let gfx16x16_raw = rom_set.require_region("gfx16x16")?;
        let proms = rom_set.require_region("proms")?;

        let gfx8x8 = decode_gfx8x8(gfx8x8_raw);
        let gfx16x16 = decode_gfx16x16(gfx16x16_raw);
        let palette = build_palette(proms, is_punchkid);
        let sound = OlibochuSound::new(sound_rom, sample_rom);

        let mut drv = Self {
            desc: rom_set.desc,
            config: *config,
            main_cpu: crate::z80::power_on(),
            main_rom,
            work_ram: [0; 0x1000],
            videoram: [0; 0x0400],
            colorram: [0; 0x0400],
            spriteram0: [0; 0x0040],
            spriteram1: [0; 0x0020],
            flip_screen: false,
            main_irq_pending: false,
            main_irq_vector: 0xD7,
            main_speed_rem: 0,
            sound,
            gfx8x8,
            gfx16x16,
            palette,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        };
        drv.reset();
        Ok(drv)
    }

    fn build_ports(&self, input: &FrameInput) -> (u8, u8, u8, u8, u8) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::START) {
            in0 &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            in0 &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            in0 &= !0x04;
        }
        if p2.has(ArcadePad::COIN) {
            in0 &= !0x40;
        }
        if p1.has(ArcadePad::COIN) {
            in0 &= !0x80;
        }

        let encode_stick = |pad: ArcadePad| -> u8 {
            let mut v = 0xFFu8;
            if pad.has(ArcadePad::RIGHT) {
                v &= !0x01;
            }
            if pad.has(ArcadePad::LEFT) {
                v &= !0x02;
            }
            if pad.has(ArcadePad::DOWN) {
                v &= !0x04;
            }
            if pad.has(ArcadePad::UP) {
                v &= !0x08;
            }
            v
        };
        let in1 = encode_stick(p1);
        let in2 = encode_stick(p2);

        // DSW0 factory default: 3 lives (0x03), Bonus 5000 (0x0C), Unused (0x30),
        // Upright cabinet (0x00), Cross Hatch Off (0x80) = 0xBF.
        let mut dsw0 = 0xBFu8;
        match self.config.difficulty {
            Difficulty::Easiest => dsw0 = (dsw0 & !0x0F) | 0x01 | 0x0C, // 5 lives, 5000 bonus
            Difficulty::Easy => dsw0 = (dsw0 & !0x0F) | 0x02 | 0x0C,    // 4 lives, 5000 bonus
            Difficulty::Normal => dsw0 = (dsw0 & !0x0F) | 0x03 | 0x08,  // 3 lives, 10000 bonus
            Difficulty::Hard => dsw0 = (dsw0 & !0x0F) | 0x04,           // 2 lives, 15000 bonus
            Difficulty::Hardest => dsw0 &= !0x0F,                       // 2 lives, no bonus
            Difficulty::Default => {}
        }

        // DSW2 factory default: Freeze Off (0x01), Coin A 1C/1C (0x0E), Service Off (0x10),
        // Invincibility Off (0x20), Level Select Off (0x40), Unused (0x80) = 0xFF.
        let mut dsw2 = 0xFFu8;
        if self.config.free_play {
            // Oli-Boo-Chu has no hardware Free Play switch; select 1 Coin / 5 Credits (0x06).
            dsw2 = (dsw2 & !0x0E) | 0x06;
        }

        if input.dip_a != 0 {
            dsw0 = input.dip_a;
        } else if self.config.dip_a != 0 {
            dsw0 = self.config.dip_a;
        }
        if input.dip_b != 0 {
            dsw2 = input.dip_b;
        } else if self.config.dip_b != 0 {
            dsw2 = self.config.dip_b;
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            dsw2 &= !0x10;
        }

        (in0, in1, in2, dsw0, dsw2)
    }

    fn draw_bg_category(&mut self, category: u8, opaque: bool, prio: u8) {
        let num_tiles = self.gfx8x8.len() / 64;
        if num_tiles == 0 {
            return;
        }
        let transparent = if opaque { None } else { Some(0) };
        for ty in 0..32usize {
            for tx in 0..32usize {
                let tile_idx = ty * 32 + tx;
                let attr = self.colorram[tile_idx];
                let bank = (attr >> 5) & 1;
                if bank != category {
                    continue;
                }
                let code =
                    (usize::from(self.videoram[tile_idx]) | (usize::from(bank) << 8)) % num_tiles;
                let color = usize::from((attr & 0x1F) | 0x20);
                // MAME TILE_FLIPYX(attr >> 6 & 3): bit 6 = FLIPX, bit 7 = FLIPY (`TILE_FLIPX` 1,
                // `TILE_FLIPY` 2).
                let mut flip_x = (attr & 0x40) != 0;
                let mut flip_y = (attr & 0x80) != 0;
                let (dst_x, dst_y) = if self.flip_screen {
                    flip_x = !flip_x;
                    flip_y = !flip_y;
                    (((31 - tx) * 8) as i32, ((31 - ty) * 8) as i32 - VIS_Y0)
                } else {
                    ((tx * 8) as i32, (ty * 8) as i32 - VIS_Y0)
                };
                let pixels = &self.gfx8x8[code * 64..(code + 1) * 64];
                self.fb.blit_indexed(
                    dst_x,
                    dst_y,
                    8,
                    8,
                    pixels,
                    &self.palette,
                    color << 2,
                    transparent,
                    flip_x,
                    flip_y,
                    prio,
                );
            }
        }
    }

    fn draw_sprites(&mut self) {
        // Bank 0: 16 x 8x8 sprites in spriteram0 (0x9800..=0x983F), drawn back-to-front.
        let num_8 = self.gfx8x8.len() / 64;
        if num_8 > 0 {
            for offs in (0..self.spriteram0.len()).step_by(4).rev() {
                let code = usize::from(self.spriteram0[offs]) % num_8;
                let attr = self.spriteram0[offs + 1];
                let color = usize::from(attr & 0x3F);
                let mut flip_x = (attr & 0x40) != 0;
                let mut flip_y = (attr & 0x80) != 0;
                let mut ypos = i32::from(self.spriteram0[offs + 2]);
                let mut xpos = i32::from(self.spriteram0[offs + 3]);

                if self.flip_screen {
                    xpos = 248 - xpos;
                    ypos = 248 - ypos;
                    flip_x = !flip_x;
                    flip_y = !flip_y;
                }

                let pixels = &self.gfx8x8[code * 64..(code + 1) * 64];
                self.fb.blit_indexed(
                    xpos,
                    ypos - VIS_Y0,
                    8,
                    8,
                    pixels,
                    &self.palette,
                    color << 2,
                    Some(0),
                    flip_x,
                    flip_y,
                    2,
                );
            }
        }

        // Bank 1: 8 x 16x16 sprites in spriteram1 (0x9000..=0x901F), drawn back-to-front.
        let num_16 = self.gfx16x16.len() / 256;
        if num_16 > 0 {
            for offs in (0..self.spriteram1.len()).step_by(4).rev() {
                let code = usize::from(self.spriteram1[offs]) % num_16;
                let attr = self.spriteram1[offs + 1];
                let color = usize::from(attr & 0x3F);
                let mut flip_x = (attr & 0x40) != 0;
                let mut flip_y = (attr & 0x80) != 0;
                let mut ypos = i32::from(self.spriteram1[offs + 2].wrapping_add(8)) - 8;
                let mut xpos = i32::from(self.spriteram1[offs + 3]);

                if self.flip_screen {
                    xpos = 240 - xpos;
                    ypos = 240 - ypos;
                    flip_x = !flip_x;
                    flip_y = !flip_y;
                }

                let pixels = &self.gfx16x16[code * 256..(code + 1) * 256];
                self.fb.blit_indexed(
                    xpos,
                    ypos - VIS_Y0,
                    16,
                    16,
                    pixels,
                    &self.palette,
                    256 + (color << 2),
                    Some(0),
                    flip_x,
                    flip_y,
                    2,
                );
            }
        }
    }

    fn render_frame(&mut self) {
        self.fb.clear(self.palette.get(0));
        self.draw_bg_category(0, true, 1);
        self.draw_sprites();
        // High-priority tiles (bank 1) overlay sprites during intermissions.
        self.draw_bg_category(1, false, 3);
    }
}

impl ArcadeDriver for OlibochuDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Irem M47 (2x Z80 @ 3.072 MHz, AY-3-8910 + HC55516 CVSD, 256x240 ROT270)".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.sound.begin_frame();
        let (in0, in1, in2, dsw0, dsw2) = self.build_ports(input);
        let cpu_speed_pct = u64::from(self.config.cpu_speed_percent.clamp(50, 300));

        // Frames start at VBLANK (line 248), on the main CPU's clock; the scanline timer
        // first fires at line 0, so line 248 raises nothing at power on.
        let frame_cycles = CYCLES_PER_LINE * VTOTAL as u64 * cpu_speed_pct / 100;
        let (start, _) = crate::frame::bounds(self.main_cpu.cycles(), frame_cycles);
        for l in 0..VTOTAL {
            let line = (248 + l) % VTOTAL;
            if line == 128 {
                self.main_irq_pending = true;
                self.main_irq_vector = 0xCF; // Z80 RST 08h
                self.sound.irq_pending = true;
            } else if line == 248 && start >= 0 {
                self.main_irq_pending = true;
                self.main_irq_vector = 0xD7; // Z80 RST 10h
                self.sound.irq_pending = true;
            }

            let line_start_cycle = self.main_cpu.cycles();
            let target = (start + (l as i64 + 1) * frame_cycles as i64 / VTOTAL as i64) as u64;
            let mut line_sound_done = 0u64;

            {
                let mut bus = OlibochuMainBus {
                    main_rom: &self.main_rom,
                    work_ram: &mut self.work_ram,
                    videoram: &mut self.videoram,
                    colorram: &mut self.colorram,
                    spriteram0: &mut self.spriteram0,
                    spriteram1: &mut self.spriteram1,
                    flip_screen: &mut self.flip_screen,
                    main_irq_pending: &mut self.main_irq_pending,
                    main_irq_vector: self.main_irq_vector,
                    in0,
                    in1,
                    in2,
                    dsw0,
                    dsw2,
                    sound: &mut self.sound,
                    line_start_cycle,
                    line_sound_done: &mut line_sound_done,
                    cpu_speed_pct,
                    render_audio,
                };

                crate::trace::run_z80(&mut self.main_cpu, &mut bus, target);
            }

            if CYCLES_PER_LINE > line_sound_done {
                self.sound.step_cycles(CYCLES_PER_LINE - line_sound_done, render_audio);
            }
            // Clock HC55516 CVSD once per scanline (16,000 Hz exact).
            self.sound.tick_cvsd();
        }

        if render_video {
            self.render_frame();
        }
        let _ = self.sound.finish_frame(render_audio);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.work_ram.fill(0);
        self.videoram.fill(0);
        self.colorram.fill(0);
        self.spriteram0.fill(0);
        self.spriteram1.fill(0);
        self.flip_screen = false;
        self.main_irq_pending = false;
        self.main_irq_vector = 0xD7;
        self.main_speed_rem = 0;
        self.sound.reset();
        self.fb.clear(self.palette.get(0));
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.sound.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"OBCH", 1, |io, _| {
            self.main_cpu.state(io);
            self.work_ram.state(io);
            self.videoram.state(io);
            self.colorram.state(io);
            self.spriteram0.state(io);
            self.spriteram1.state(io);
            self.flip_screen.state(io);
            self.main_irq_pending.state(io);
            self.main_irq_vector.state(io);
            self.main_speed_rem.state(io);
            self.sound.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Factory function creating an [`OlibochuDriver`] instance for `cab-drivers` registration.
///
/// # Errors
/// Returns an error if the ROM set is missing any required region.
pub fn create(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(OlibochuDriver::new(rom_set, config)?))
}
