//! The machine around a board: its frames, settings, picture and sound as an `ArcadeDriver`.

use cab_board::ControlHint;
use cab_rom::RomSetDesc;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_state::{StateIo, Stateful};

use crate::{ArcadeDriver, DriverConfig, FrameInput, VideoFrame};

/// The frame that runs: its number, the screen's rate and the CPUs' speed.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    /// Frames since power on.
    pub index: u64,
    /// The screen's rate in Hz is `rate.0 / rate.1`.
    pub rate: (u64, u64),
    /// The CPUs' speed setting in percent.
    pub speed: u64,
}

impl Frame {
    /// The cycle a `hz` CPU has run to at part `n` of `of` of frame 0, where [`cab_board::frame`]
    /// places it.
    fn edge(&self, n: u64, of: u64, hz: u64) -> i64 {
        let cycles = u128::from(n) * u128::from(hz * self.speed / 100) * u128::from(self.rate.1);
        cycles.div_ceil(u128::from(self.rate.0) * u128::from(of)) as i64 - 1
    }

    /// The cycles at which a `hz` CPU starts and ends this frame; -1 at power on.
    #[must_use]
    pub fn cycles(&self, hz: u64) -> (i64, u64) {
        (self.edge(self.index, 1, hz), self.edge(self.index + 1, 1, hz) as u64)
    }

    /// The cycle of a `hz` CPU at part `n` of `of` of this frame.
    #[must_use]
    pub fn part(&self, hz: u64, n: u64, of: u64) -> u64 {
        self.edge(self.index * of + n, of, hz).max(0) as u64
    }

    /// Cycle `at` of a `hz` CPU on a chip's clock of `chip` Hz.
    #[inline]
    #[must_use]
    pub fn on_chip(&self, at: u64, hz: u64, chip: u64) -> u64 {
        if hz == chip && self.speed == 100 {
            at
        } else {
            (u128::from(at) * u128::from(chip) * 100 / u128::from(hz * self.speed)) as u64
        }
    }

    /// The clock of a chip of `chip` Hz at the end of this frame.
    #[must_use]
    pub fn chip_end(&self, chip: u64) -> u64 {
        Self { speed: 100, ..*self }.cycles(chip).1
    }
}

/// What a board does in a [`Machine`].
pub trait Board: Send {
    /// The hardware in a line.
    fn summary(&self) -> String;
    /// Runs the CPUs and chips for a frame.
    fn run(&mut self, frame: Frame, input: &FrameInput, config: &DriverConfig);
    /// Mixes the frame's sound; asked every frame, so that the chips keep time.
    fn mix(&mut self, frame: Frame, mixer: &mut AudioMixer);
    /// Draws the picture into RGBA pixels of the set's screen.
    fn draw(&mut self, rgba: &mut [[u8; 4]]);
    /// Power on. Battery-backed memory stays.
    fn reset(&mut self);
    /// The CPUs' clocks go on from the start of `frame` at its speed.
    fn set_speed(&mut self, frame: Frame);
    /// What a savestate holds, all but the picture.
    fn state(&mut self, io: &mut StateIo);
    /// The work RAM.
    fn ram(&mut self) -> Option<&mut [u8]> {
        None
    }
    /// The work RAM of a board that keeps it as words.
    fn ram_words(&self) -> Option<&[u16]> {
        None
    }
    /// Battery-backed memory.
    fn nvram(&self) -> Option<&[u8]> {
        None
    }
    /// Puts back what [`Board::nvram`] gave.
    fn load_nvram(&mut self, _data: &[u8]) {}
    /// The controls.
    fn hints(&self) -> Vec<ControlHint>;
    /// Whether the left stick is the cabinet's joystick, like the D-pad.
    fn left_stick_is_pad(&self) -> bool {
        false
    }
    /// How many monitors the picture shows, side by side and one above another.
    fn monitors(&self) -> (u32, u32) {
        (1, 1)
    }
    /// How many light guns the game has.
    fn guns(&self) -> usize {
        0
    }
}

/// A board with its screen and speaker.
pub struct Machine<B> {
    desc: &'static RomSetDesc,
    board: B,
    config: DriverConfig,
    frame: Frame,
    /// Output samples made since power on.
    heard: u64,
    tag: [u8; 4],
    rgba: Vec<[u8; 4]>,
    mixer: AudioMixer,
}

impl<B: Board> Machine<B> {
    /// `board` at power on, with a screen of `rate.0 / rate.1` Hz and `tag` on its savestate.
    #[must_use]
    pub fn new(
        desc: &'static RomSetDesc,
        board: B,
        config: &DriverConfig,
        rate: (u64, u64),
        tag: [u8; 4],
    ) -> Self {
        let mut m = Self {
            desc,
            board,
            config: *config,
            frame: Frame { index: 0, rate, speed: 100 },
            heard: 0,
            tag,
            rgba: vec![[0, 0, 0, 0xFF]; (desc.screen.width * desc.screen.height) as usize],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        m.apply_config(config);
        m
    }
}

impl<B: Board> ArcadeDriver for Machine<B> {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        self.board.summary()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.run(self.frame, input, &self.config);
        if render_video {
            self.board.draw(&mut self.rgba);
        }
        let until = (u128::from(self.frame.index + 1)
            * u128::from(DEFAULT_SAMPLE_RATE)
            * u128::from(self.frame.rate.1)
            / u128::from(self.frame.rate.0)) as u64;
        self.mixer.begin_frame((until - self.heard) as usize);
        self.heard = until;
        self.board.mix(self.frame, &mut self.mixer);
        if !render_audio {
            self.mixer.begin_frame(0);
        }
        let _ = self.mixer.finish_frame(false);
        self.frame.index += 1;
    }

    fn reset(&mut self) {
        self.frame.index = 0;
        self.heard = 0;
        self.board.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        let s = &self.desc.screen;
        VideoFrame { width: s.width, height: s.height, rgba: self.rgba.as_flattened() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        let speed = u64::from(config.cpu_speed_percent.clamp(25, 400));
        if speed != self.frame.speed {
            self.frame.speed = speed;
            self.board.set_speed(self.frame);
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(self.tag, 1, |io, _| {
            self.frame.index.state(io);
            self.frame.speed.state(io);
            self.heard.state(io);
            self.board.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            let config = self.config;
            self.apply_config(&config);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        self.board.ram()
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        self.board.ram_words()
    }

    fn nvram(&self) -> Option<&[u8]> {
        self.board.nvram()
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.board.load_nvram(data);
    }

    fn left_stick_is_pad(&self) -> bool {
        self.board.left_stick_is_pad()
    }

    fn monitors(&self) -> (u32, u32) {
        self.board.monitors()
    }

    fn light_guns(&self) -> usize {
        self.board.guns()
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        self.board.hints()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_lie_where_the_shared_grid_has_them() {
        // Pole Position: 3.072 MHz, 6.144 MHz pixels, 384 by 264.
        let rate = (6_144_000, 384 * 264);
        for index in [0u64, 1, 7, 1000] {
            let f = Frame { index, rate, speed: 100 };
            let at = f.cycles(3_072_000);
            let from = if index == 0 { 0 } else { at.0 as u64 };
            assert_eq!(at, cab_board::frame::bounds_rate(from, 3_072_000, rate.0, rate.1));
            assert_eq!(f.part(3_072_000, 264, 264), at.1);
        }
    }
}
