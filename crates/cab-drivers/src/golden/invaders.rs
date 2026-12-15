//! Space Invaders (`mw8080bw`) arcade board driver.
//!
//! Hardware architecture:
//! - CPU: Intel 8080A at `1.9968 MHz` (`19.968 MHz / 10`), `~59.541985 Hz` frame rate
//!   (`262` scanlines x `128` cycles/line = `33,536` cycles/frame).
//! - Interrupts: Mid-screen `RST 1` (`0x0008`) at scanline 96 and vertical blank `RST 2`
//!   (`0x0010`) at scanline 224.
//! - Hardware assistant: Fujitsu MB14241 16-bit barrel shifter on I/O ports 2, 3, and 4.
//! - Video: `256 x 224` 1-bit-per-pixel raster framebuffer at `0x2400..=0x3FFF`
//!   (`Orientation::Rotate270`) rendered with the classic Taito/Midway red and green
//!   cellophane color overlay bands.
//! - Audio: Synthesized analog discrete sound channels driven by output ports 3 and 5
//!   (UFO warble, missile shot, player explosion, invader hit, 4-note fleet march, UFO hit,
//!   and extra-life tone).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_i8080::{Bus, Cpu};
use forge_state::{StateIo, Stateful};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Space Invaders (`mw8080bw`).
pub const DRIVER_ID: &str = "mw8080bw";

/// CPU T-states per scanline (`1.9968 MHz / (262 * 59.541985 Hz) = 128`).
const CYCLES_PER_LINE: u64 = 128;
/// Mid-screen interrupt (`RST 1`) scanline.
const MID_IRQ_LINE: u64 = 96;
/// Vertical blank interrupt (`RST 2`) scanline.
const VBLANK_IRQ_LINE: u64 = 224;
/// Total scanlines per frame.
const TOTAL_LINES: u64 = 262;
/// Total CPU T-states per frame (`33,536`).
const CYCLES_PER_FRAME: u64 = TOTAL_LINES * CYCLES_PER_LINE;
/// Audio sample pairs per frame at `44,100 Hz` (`44100 / 59.541985 ~= 741`).
const SAMPLES_PER_FRAME: usize = 741;

/// Fujitsu MB14241 16-bit hardware barrel shifter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mb14241 {
    /// 15-bit internal shift register (`shift_data`).
    pub shift_data: u16,
    /// Inverted 3-bit shift count (`!val & 7`).
    pub shift_count: u8,
}

impl Mb14241 {
    /// Resets the shifter registers to zero.
    pub fn reset(&mut self) {
        self.shift_data = 0;
        self.shift_count = 0;
    }

    /// Writes the shift count port (`OUT 2`).
    #[inline]
    pub fn write_count(&mut self, data: u8) {
        self.shift_count = !data & 0x07;
    }

    /// Shifts a new byte into the high side of the register (`OUT 4`).
    #[inline]
    pub fn write_data(&mut self, data: u8) {
        self.shift_data = (self.shift_data >> 8) | (u16::from(data) << 7);
    }

    /// Reads the shifted 8-bit result (`IN 3`).
    #[inline]
    #[must_use]
    pub fn read_result(&self) -> u8 {
        ((self.shift_data >> self.shift_count) & 0xFF) as u8
    }
}

impl Stateful for Mb14241 {
    fn state(&mut self, io: &mut StateIo) {
        self.shift_data.state(io);
        self.shift_count.state(io);
    }
}

/// Deterministic discrete sound synthesizer for the Space Invaders analog sound board.
#[derive(Clone, Debug)]
struct InvadersAudio {
    port1: u8,
    port2: u8,
    amp_enable: bool,
    ufo_phase: u32,
    ufo_lfo: u32,
    shot_timer: u32,
    shot_phase: u32,
    player_die_timer: u32,
    invader_die_timer: u32,
    invader_die_phase: u32,
    extra_life_timer: u32,
    extra_life_phase: u32,
    fleet_timer: u32,
    fleet_phase: u32,
    fleet_freq_hz: u32,
    ufo_hit_timer: u32,
    ufo_hit_phase: u32,
    lfsr: u32,
    lp_noise: i32,
}

impl InvadersAudio {
    fn new() -> Self {
        Self {
            port1: 0,
            port2: 0,
            amp_enable: false,
            ufo_phase: 0,
            ufo_lfo: 0,
            shot_timer: 0,
            shot_phase: 0,
            player_die_timer: 0,
            invader_die_timer: 0,
            invader_die_phase: 0,
            extra_life_timer: 0,
            extra_life_phase: 0,
            fleet_timer: 0,
            fleet_phase: 0,
            fleet_freq_hz: 98,
            ufo_hit_timer: 0,
            ufo_hit_phase: 0,
            lfsr: 0x1_FFFF,
            lp_noise: 0,
        }
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    fn write_port1(&mut self, data: u8) {
        let rising = data & !self.port1;
        self.port1 = data;
        self.amp_enable = (data & 0x20) != 0;

        if (rising & 0x02) != 0 {
            self.shot_timer = DEFAULT_SAMPLE_RATE / 4;
            self.shot_phase = 0;
        }
        if (rising & 0x04) != 0 {
            self.player_die_timer = DEFAULT_SAMPLE_RATE;
        }
        if (rising & 0x08) != 0 {
            self.invader_die_timer = DEFAULT_SAMPLE_RATE / 5;
            self.invader_die_phase = 0;
        }
        if (rising & 0x10) != 0 {
            self.extra_life_timer = DEFAULT_SAMPLE_RATE / 2;
            self.extra_life_phase = 0;
        }
    }

    fn write_port2(&mut self, data: u8) {
        let rising = data & !self.port2;
        self.port2 = data;

        const FLEET_FREQS: [u32; 4] = [98, 87, 78, 69];
        for (i, &freq) in FLEET_FREQS.iter().enumerate() {
            if (rising & (1 << i)) != 0 {
                self.fleet_timer = DEFAULT_SAMPLE_RATE / 9;
                self.fleet_freq_hz = freq;
                self.fleet_phase = 0;
            }
        }
        if (rising & 0x10) != 0 {
            self.ufo_hit_timer = (DEFAULT_SAMPLE_RATE * 3) / 4;
            self.ufo_hit_phase = 0;
        }
    }

    #[inline]
    fn next_noise(&mut self) -> i32 {
        let fb = ((self.lfsr ^ (self.lfsr >> 3)) & 1) << 16;
        self.lfsr = (self.lfsr >> 1) | fb;
        if self.lfsr == 0 {
            self.lfsr = 1;
        }
        if (self.lfsr & 1) != 0 { 1 } else { -1 }
    }

    fn render_mono(&mut self, dst: &mut [i16]) {
        let sr = DEFAULT_SAMPLE_RATE;
        for slot in dst.iter_mut() {
            let noise = self.next_noise();
            self.lp_noise = (self.lp_noise * 7 + noise * 4096) >> 3;

            let mut acc = 0i32;

            // UFO saucer continuous warble (SN76477)
            if (self.port1 & 0x01) != 0 {
                self.ufo_lfo = self.ufo_lfo.wrapping_add(1);
                let tri = ((self.ufo_lfo / 36) & 0x7F) as i32;
                let mod_val = if tri < 64 { tri } else { 127 - tri };
                let freq = 420 + (mod_val as u32) * 5;
                self.ufo_phase = (self.ufo_phase + freq) % sr;
                let sq = if self.ufo_phase < sr / 2 { 2200 } else { -2200 };
                acc += sq;
            }

            // Player missile shot
            if self.shot_timer > 0 {
                let env = ((self.shot_timer * 256) / (sr / 4)).min(256) as i32;
                let freq = 600 + (self.shot_timer * 1400) / (sr / 4);
                self.shot_phase = (self.shot_phase + freq) % sr;
                let carrier = if self.shot_phase < sr / 2 { 1 } else { -1 };
                acc += ((carrier * 1800 + noise * 1400) * env) >> 8;
                self.shot_timer -= 1;
            }

            // Player base explosion
            if self.player_die_timer > 0 {
                let env = ((self.player_die_timer * 256) / sr).min(256) as i32;
                acc += (self.lp_noise * env) >> 7;
                self.player_die_timer -= 1;
            }

            // Invader hit descending chirp
            if self.invader_die_timer > 0 {
                let env = ((self.invader_die_timer * 256) / (sr / 5)).min(256) as i32;
                let freq = 260 + (self.invader_die_timer * 900) / (sr / 5);
                self.invader_die_phase = (self.invader_die_phase + freq) % sr;
                let sq = if self.invader_die_phase < sr / 2 { 2800 } else { -2800 };
                acc += (sq * env) >> 8;
                self.invader_die_timer -= 1;
            }

            // Extra life chime
            if self.extra_life_timer > 0 {
                let env = ((self.extra_life_timer * 256) / (sr / 2)).min(256) as i32;
                let freq =
                    if (self.extra_life_timer / 2400).is_multiple_of(2) { 1046 } else { 784 };
                self.extra_life_phase = (self.extra_life_phase + freq) % sr;
                let sq = if self.extra_life_phase < sr / 2 { 2400 } else { -2400 };
                acc += (sq * env) >> 8;
                self.extra_life_timer -= 1;
            }

            // 4-note fleet march pulse
            if self.fleet_timer > 0 {
                let env = ((self.fleet_timer * 256) / (sr / 9)).min(256) as i32;
                self.fleet_phase = (self.fleet_phase + self.fleet_freq_hz) % sr;
                let sq = if self.fleet_phase < sr / 2 { 3800 } else { -3800 };
                acc += (sq * env) >> 8;
                self.fleet_timer -= 1;
            }

            // UFO destroyed metallic explosion
            if self.ufo_hit_timer > 0 {
                let env = ((self.ufo_hit_timer * 256) / ((sr * 3) / 4)).min(256) as i32;
                let freq = 180 + (((self.ufo_hit_timer / 500) & 7) * 65);
                self.ufo_hit_phase = (self.ufo_hit_phase + freq) % sr;
                let sq = if self.ufo_hit_phase < sr / 2 { 2400 } else { -2400 };
                acc += ((sq + (self.lp_noise >> 1)) * env) >> 8;
                self.ufo_hit_timer -= 1;
            }

            *slot = if self.amp_enable { acc.clamp(-32_768, 32_767) as i16 } else { 0 };
        }
    }
}

impl Stateful for InvadersAudio {
    fn state(&mut self, io: &mut StateIo) {
        self.port1.state(io);
        self.port2.state(io);
        self.amp_enable.state(io);
        self.ufo_phase.state(io);
        self.ufo_lfo.state(io);
        self.shot_timer.state(io);
        self.shot_phase.state(io);
        self.player_die_timer.state(io);
        self.invader_die_timer.state(io);
        self.invader_die_phase.state(io);
        self.extra_life_timer.state(io);
        self.extra_life_phase.state(io);
        self.fleet_timer.state(io);
        self.fleet_phase.state(io);
        self.fleet_freq_hz.state(io);
        self.ufo_hit_timer.state(io);
        self.ufo_hit_phase.state(io);
        self.lfsr.state(io);
        self.lp_noise.state(io);
    }
}

/// Bus state exposed to the Intel 8080A CPU.
struct InvadersBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x2000],
    shifter: &'a mut Mb14241,
    audio: &'a mut InvadersAudio,
    in0: u8,
    in1: u8,
    in2: u8,
    flip_screen: &'a mut bool,
}

impl Bus for InvadersBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let addr = usize::from(address & 0x7FFF);
        match addr {
            0x0000..=0x1FFF => self.rom.get(addr).copied().unwrap_or(0xFF),
            0x2000..=0x3FFF => self.ram[addr - 0x2000],
            0x4000..=0x5FFF => self.rom.get(addr).copied().unwrap_or(0xFF),
            0x6000..=0x7FFF => self.ram[addr - 0x6000],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let addr = usize::from(address & 0x7FFF);
        if (0x2000..=0x3FFF).contains(&addr) {
            self.ram[addr - 0x2000] = value;
        } else if (0x6000..=0x7FFF).contains(&addr) {
            self.ram[addr - 0x6000] = value;
        }
    }

    fn input(&mut self, port: u8, _at: u64) -> u8 {
        match port & 0x07 {
            0 => self.in0,
            1 => self.in1,
            2 => self.in2,
            3 => self.shifter.read_result(),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u8, value: u8, _at: u64) {
        match port & 0x07 {
            2 => self.shifter.write_count(value),
            3 => self.audio.write_port1(value),
            4 => self.shifter.write_data(value),
            5 => {
                self.audio.write_port2(value);
                *self.flip_screen = (value & 0x20) != 0;
            }
            _ => {}
        }
    }
}

/// Space Invaders (`mw8080bw`) arcade board driver.
pub struct Mw8080bwDriver {
    desc: &'static RomSetDesc,
    rom: Vec<u8>,
    cpu: Cpu,
    ram: [u8; 0x2000],
    shifter: Mb14241,
    audio: InvadersAudio,
    flip_screen: bool,
    fb: Framebuffer,
    mixer: AudioMixer,
    scratch_mono: Vec<i16>,
    config: DriverConfig,
}

impl Mw8080bwDriver {
    /// Constructs a new Space Invaders driver from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if the `"maincpu"` region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main = rom_set.require_region("maincpu")?;
        Ok(Self {
            desc: rom_set.desc,
            rom: main.to_vec(),
            cpu: Cpu::new(),
            ram: [0; 0x2000],
            shifter: Mb14241::default(),
            audio: InvadersAudio::new(),
            flip_screen: false,
            fb: Framebuffer::new(256, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            scratch_mono: vec![0; SAMPLES_PER_FRAME],
            config: *config,
        })
    }

    /// Evaluates active cabinet inputs for ports `IN0`, `IN1`, and `IN2`.
    fn build_inputs(&self, input: &FrameInput) -> (u8, u8, u8) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut p1_ctrl = 0u8;
        if p1.has(ArcadePad::BTN1) {
            p1_ctrl |= 0x10;
        }
        if p1.has(ArcadePad::LEFT) {
            p1_ctrl |= 0x20;
        }
        if p1.has(ArcadePad::RIGHT) {
            p1_ctrl |= 0x40;
        }

        let mut p2_ctrl = 0u8;
        if p2.has(ArcadePad::BTN1) {
            p2_ctrl |= 0x10;
        }
        if p2.has(ArcadePad::LEFT) {
            p2_ctrl |= 0x20;
        }
        if p2.has(ArcadePad::RIGHT) {
            p2_ctrl |= 0x40;
        }

        // IN0: bit 3 = 1 (active low unused), bits 4..6 = P1 controls in upright mode
        let in0 = 0x08 | p1_ctrl;

        // IN1: bit 0 = COIN1 (active LOW), bit 1 = START2, bit 2 = START1, bit 3 = 1, bits 4..6 = P1 controls
        let mut in1 = 0x09 | p1_ctrl;
        if p1.has(ArcadePad::COIN) || p2.has(ArcadePad::COIN) {
            in1 &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            in1 |= 0x02;
        }
        if p1.has(ArcadePad::START) {
            in1 |= 0x04;
        }

        // IN2: bits 0..1 = lives DIP (0=3), bit 3 = bonus (0=1500), bits 4..6 = P2/P1 controls
        let dip_lives = self.config.dip_a & 0x03;
        let dip_bonus = self.config.dip_a & 0x08;
        let in2 = dip_lives | dip_bonus | (p1_ctrl | p2_ctrl);

        (in0, in1, in2)
    }

    /// Renders the 256x224 1bpp VRAM (`0x2400..=0x3FFF`) with the classic cellophane color overlay.
    fn render_video(&mut self) {
        let rgba = self.fb.rgba_mut();
        for y in 0..224usize {
            let row_base = 0x0400 + y * 32;
            let dst_row = y * 256 * 4;
            for byte_idx in 0..32usize {
                let byte = self.ram[row_base + byte_idx];
                let base_x = byte_idx * 8;
                for bit in 0..8usize {
                    let x = base_x + bit;
                    let on = ((byte >> bit) & 1) != 0;
                    let color = if on { cellophane_color(x, y) } else { [0, 0, 0, 0xFF] };
                    let off = dst_row + x * 4;
                    rgba[off..off + 4].copy_from_slice(&color);
                }
            }
        }
    }
}

/// Returns the authentic Taito/Midway cellophane color overlay pixel for native unrotated
/// coordinates `(x in 0..256, y in 0..224)` (displayed `Rotate270` as `ux = y`, `uy = 255 - x`).
#[inline]
#[must_use]
fn cellophane_color(x: usize, y: usize) -> [u8; 4] {
    let ux = y;
    let uy = 255 - x;
    if (32..62).contains(&uy) {
        [0xFF, 0x20, 0x20, 0xFF] // Red UFO band
    } else if (184..240).contains(&uy) || ((240..256).contains(&uy) && (16..134).contains(&ux)) {
        [0x20, 0xFF, 0x20, 0xFF] // Green shields, cannon, and credits/lives
    } else {
        [0xFF, 0xFF, 0xFF, 0xFF] // White score and invader rows
    }
}

/// Registry constructor for [`Mw8080bwDriver`].
///
/// # Errors
/// Returns an error if the ROM set cannot be instantiated.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Mw8080bwDriver::new(rom_set, config)?))
}

impl ArcadeDriver for Mw8080bwDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Midway 8080 B&W (Intel 8080A @ 1.9968 MHz, MB14241 shifter, 256x224 Rotate270)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in0, in1, in2) = self.build_inputs(input);
        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let frame_cycles = (CYCLES_PER_FRAME * speed) / 100;
        let mid_cycles = (MID_IRQ_LINE * CYCLES_PER_LINE * speed) / 100;
        let vblank_cycles = (VBLANK_IRQ_LINE * CYCLES_PER_LINE * speed) / 100;

        let start = self.cpu.cycles();
        let mut bus = InvadersBus {
            rom: &self.rom,
            ram: &mut self.ram,
            shifter: &mut self.shifter,
            audio: &mut self.audio,
            in0,
            in1,
            in2,
            flip_screen: &mut self.flip_screen,
        };

        // Run to mid-screen scanline 96 and deliver RST 1 (0x0008).
        self.cpu.run(&mut bus, start + mid_cycles);
        self.cpu.rst(1);

        // Run to vblank scanline 224 and deliver RST 2 (0x0010).
        self.cpu.run(&mut bus, start + vblank_cycles);
        self.cpu.rst(2);

        // Finish remaining scanlines to end of frame.
        self.cpu.run(&mut bus, start + frame_cycles);

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.audio.render_mono(&mut self.scratch_mono);
            self.mixer.begin_frame(SAMPLES_PER_FRAME);
            self.mixer.mix_mono(&self.scratch_mono, 256);
            let _ = self.mixer.finish_frame(true);
        } else {
            // Still advance timers deterministically even when audio rendering is skipped.
            self.audio.render_mono(&mut self.scratch_mono);
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.cpu = Cpu::new();
        self.ram.fill(0);
        self.shifter.reset();
        self.audio.reset();
        self.flip_screen = false;
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram.state(io);
        self.shifter.state(io);
        self.audio.state(io);
        self.flip_screen.state(io);
        self.mixer.state(io);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}
