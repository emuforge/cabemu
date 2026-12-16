//! Built-in synthetic self-test arcade board (`cabtest` and vertical `cabtest_v`).
//!
//! Exercises the entire cabemu pipeline (split/non-merged `.zip` loading,
//! deterministic `Scheduler`, `Framebuffer` color bars and sprite blitting,
//! 90-degree vertical TATE rotation, `AudioMixer`, 4-player inputs, pointer,
//! DIP switches, NVRAM, high-score RAM, and `forge-state` savestates) without
//! requiring any external commercial ROMs.

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette, Scheduler};
use forge_state::{StateIo, Stateful};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Driver identifier for the synthetic self-test board.
pub const DRIVER_ID: &str = "cabtest";

/// Expected payload of the synthetic test ROM entry (`test.rom`).
pub const TEST_ROM_MAGIC: &[u8] = b"CABEMU_TEST_ROM_V1\0\0\0\0\0\0\0\0\0\0\0\0\0\0";

static TEST_REGIONS: [RomRegionDesc; 1] = [RomRegionDesc {
    name: "maincpu",
    total_size: 32,
    fill_byte: 0,
    entries: &[RomEntry { name: "test.rom", size: 32, crc32: 0, offset: 0, flags: RomFlags::NONE }],
}];

/// Horizontal 320x224 synthetic self-test ROM set (`cabtest.zip`).
pub static CABTEST_DESC: RomSetDesc = RomSetDesc {
    shortname: "cabtest",
    parent: None,
    bios: None,
    description: "cabemu Built-in Self-Test (Horizontal)",
    year: "2026",
    manufacturer: "emuforge",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 6,
    uses_pointer: true,
    uses_analog: true,
    regions: &TEST_REGIONS,
};

/// Vertical 224x288 synthetic self-test ROM set (`cabtest_v.zip`, Rotate90) for TATE/rotation tests.
pub static CABTEST_V_DESC: RomSetDesc = RomSetDesc {
    shortname: "cabtest_v",
    parent: None,
    bios: None,
    description: "cabemu Built-in Self-Test (Vertical)",
    year: "2026",
    manufacturer: "emuforge",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 6,
    uses_pointer: true,
    uses_analog: false,
    regions: &TEST_REGIONS,
};

/// All synthetic self-test ROM sets.
pub static ROM_SETS: &[&RomSetDesc] = &[&CABTEST_DESC, &CABTEST_V_DESC];

/// Builds a synthetic `cabtest.zip` archive in memory for tests and CLI checks.
#[must_use]
pub fn synthetic_test_zip() -> Vec<u8> {
    cab_rom::build_stored_zip(&[("test.rom", TEST_ROM_MAGIC)])
}

/// Deterministic synthetic arcade board driver.
pub struct TestBoard {
    desc: &'static RomSetDesc,
    sched: Scheduler,
    fb: Framebuffer,
    palette: Palette,
    mixer: AudioMixer,
    frame_count: u64,
    cursor_x: i32,
    cursor_y: i32,
    credits: u32,
    tone_phase: u32,
    work_ram: [u8; 4096],
    nvram: [u8; 256],
    hiscore: [u8; 64],
    config: DriverConfig,
    prev_coin: bool,
    scratch_mono: Vec<i16>,
}

impl TestBoard {
    /// Creates a new synthetic self-test board from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if the `"maincpu"` region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let _main = rom_set.require_region("maincpu")?;
        let mut sched = Scheduler::new(6_000_000, 100_000);
        sched.add_cpu(6_000_000);
        sched.set_cpu_speed_percent(0, config.cpu_speed_percent);

        let mut palette = Palette::new(16);
        let bars: [(u8, u8, u8); 8] = [
            (235, 235, 235),
            (235, 235, 16),
            (16, 235, 235),
            (16, 235, 16),
            (235, 16, 235),
            (235, 16, 16),
            (16, 16, 235),
            (18, 18, 24),
        ];
        for (i, (r, g, b)) in bars.into_iter().enumerate() {
            palette.set_rgb(i, r, g, b);
        }
        palette.set_rgb(8, 245, 180, 46); // marquee gold marker
        palette.set_rgb(9, 245, 24, 106); // magenta accent

        let w = rom_set.desc.screen.width;
        let h = rom_set.desc.screen.height;
        Ok(Self {
            desc: rom_set.desc,
            sched,
            fb: Framebuffer::new(w, h),
            palette,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
            cursor_x: (w / 2) as i32,
            cursor_y: (h / 2) as i32,
            credits: 0,
            tone_phase: 0,
            work_ram: [0; 4096],
            nvram: [0; 256],
            hiscore: [0; 64],
            config: *config,
            prev_coin: false,
            scratch_mono: vec![0i16; (DEFAULT_SAMPLE_RATE / 60) as usize],
        })
    }
}

/// Registry constructor for [`TestBoard`].
///
/// # Errors
/// Returns an error if the test ROM region is absent.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(TestBoard::new(rom_set, config)?))
}

impl ArcadeDriver for TestBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Synthetic Self-Test ({}x{} @ {:.1} Hz)",
            self.desc.screen.width, self.desc.screen.height, self.desc.screen.refresh_hz
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.sched.run_frame(|_, budget| budget, |_, _| {});
        self.frame_count = self.frame_count.wrapping_add(1);

        let p1 = input.pads[0];
        let speed = if p1.has(ArcadePad::BTN2) { 4 } else { 2 };
        if p1.has(ArcadePad::LEFT) {
            self.cursor_x -= speed;
        }
        if p1.has(ArcadePad::RIGHT) {
            self.cursor_x += speed;
        }
        if p1.has(ArcadePad::UP) {
            self.cursor_y -= speed;
        }
        if p1.has(ArcadePad::DOWN) {
            self.cursor_y += speed;
        }
        if input.pointer.on_screen && (input.pointer.dx != 0.0 || input.pointer.dy != 0.0) {
            self.cursor_x += (input.pointer.dx * self.fb.width() as f32) as i32;
            self.cursor_y += (input.pointer.dy * self.fb.height() as f32) as i32;
        }
        let max_x = self.fb.width().saturating_sub(16) as i32;
        let max_y = self.fb.height().saturating_sub(16) as i32;
        self.cursor_x = self.cursor_x.clamp(0, max_x);
        self.cursor_y = self.cursor_y.clamp(0, max_y);

        let coin = p1.has(ArcadePad::COIN);
        if coin && !self.prev_coin {
            self.credits = self.credits.saturating_add(1);
            self.nvram[0..4].copy_from_slice(&self.credits.to_le_bytes());
        }
        self.prev_coin = coin;

        // Record deterministic state in work RAM and high-score RAM.
        self.work_ram[0..8].copy_from_slice(&self.frame_count.to_le_bytes());
        self.work_ram[8..10].copy_from_slice(&p1.0.to_le_bytes());
        self.work_ram[10] = input.dip_a;
        self.work_ram[11] = input.dip_b;
        self.work_ram[12] = u8::from(input.service_active);
        self.hiscore[0..4].copy_from_slice(&self.credits.to_le_bytes());

        if render_video {
            let w = self.fb.width() as i32;
            let h = self.fb.height() as i32;
            let bar_w = (w / 8).max(1);
            self.fb.clear([12, 10, 18, 255]);
            for i in 0..8 {
                let x = i * bar_w;
                let bw = if i == 7 { w - x } else { bar_w };
                let color = if input.service_active {
                    self.palette.get((i as usize + 3) % 8)
                } else {
                    self.palette.get(i as usize)
                };
                self.fb.fill_rect(x, 0, bw, h - 32, color, 1);
            }
            // Bottom animated scan bar + player-controlled cursor marker.
            let pulse = ((self.frame_count * 3) % (w.max(1) as u64)) as i32;
            self.fb.fill_rect(pulse, h - 24, 24, 16, self.palette.get(9), 2);
            let marker =
                if p1.has(ArcadePad::BTN1) { self.palette.get(9) } else { self.palette.get(8) };
            self.fb.fill_rect(self.cursor_x, self.cursor_y, 16, 16, marker, 3);
        }

        if render_audio {
            let samples_per_frame = (DEFAULT_SAMPLE_RATE / 60) as usize;
            self.scratch_mono.resize(samples_per_frame, 0);
            let emit_tone = p1.has(ArcadePad::BTN1) || input.service_active;
            for s in &mut self.scratch_mono {
                if emit_tone {
                    let v = if (self.tone_phase / 50).is_multiple_of(2) { 4_000 } else { -4_000 };
                    *s = v;
                    self.tone_phase = self.tone_phase.wrapping_add(1);
                } else {
                    *s = 0;
                }
            }
            self.mixer.begin_frame(samples_per_frame);
            self.mixer.mix_mono(&self.scratch_mono, 256);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.sched.reset();
        self.mixer.reset();
        self.frame_count = 0;
        self.cursor_x = (self.fb.width() / 2) as i32;
        self.cursor_y = (self.fb.height() / 2) as i32;
        self.tone_phase = 0;
        self.work_ram.fill(0);
        self.prev_coin = false;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.sched.set_cpu_speed_percent(0, config.cpu_speed_percent);
    }

    fn fast_boot_frames(&self) -> usize {
        12
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TEST", 1, |io, _| {
            self.sched.state(io);
            self.mixer.state(io);
            self.frame_count.state(io);
            self.cursor_x.state(io);
            self.cursor_y.state(io);
            self.credits.state(io);
            self.tone_phase.state(io);
            self.prev_coin.state(io);
            self.work_ram.state(io);
            self.nvram.state(io);
            self.hiscore.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(self.nvram.len());
        self.nvram[..n].copy_from_slice(&data[..n]);
        self.credits =
            u32::from_le_bytes([self.nvram[0], self.nvram[1], self.nvram[2], self.nvram[3]]);
    }

    fn hiscore_snapshot(&self) -> Option<Vec<u8>> {
        Some(self.hiscore.to_vec())
    }

    fn load_hiscore(&mut self, data: &[u8]) {
        let n = data.len().min(self.hiscore.len());
        self.hiscore[..n].copy_from_slice(&data[..n]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}
