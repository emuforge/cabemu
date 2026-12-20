//! The machine around a board: its frames, inputs, picture and sound as an `ArcadeDriver`.

use cab_board::ControlHint;
use cab_rom::RomSetDesc;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_state::{StateIo, Stateful};

use super::gfx::Bitmap;
use super::inputs::{Inputs, PORTS};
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
    /// Runs the CPUs and chips for a frame, with the ports' values.
    fn run(&mut self, frame: Frame, ports: &[u8; PORTS], pads: &FrameInput);
    /// Mixes the frame's sound; asked every frame, so that the chips keep time.
    fn mix(&mut self, frame: Frame, mixer: &mut AudioMixer);
    /// Draws the picture.
    fn draw(&mut self, bitmap: &mut Bitmap);
    /// The colour of each pen.
    fn palette(&self) -> &[[u8; 4]];
    /// Whether the whole picture is turned upside down.
    fn upside_down(&self) -> bool {
        false
    }
    /// Power on.
    fn reset(&mut self);
    /// The CPUs' clocks go on from the start of `frame` at its speed.
    fn set_speed(&mut self, frame: Frame);
    /// What a savestate holds, all but the picture.
    fn state(&mut self, io: &mut StateIo);
    /// The work RAM.
    fn ram(&mut self) -> &mut [u8];
    /// The controls, when the standard ones do not say it.
    fn hints(&self) -> Vec<ControlHint> {
        Vec::new()
    }
}

/// A board with its screen, inputs and speaker.
pub struct Machine<B> {
    desc: &'static RomSetDesc,
    board: B,
    inputs: Inputs,
    config: DriverConfig,
    frame: Frame,
    /// Output samples made since power on.
    heard: u64,
    tag: [u8; 4],
    bitmap: Bitmap,
    rgba: Vec<u8>,
    mixer: AudioMixer,
}

impl<B: Board> Machine<B> {
    /// `board` at power on, with a screen of `rate.0 / rate.1` Hz and `tag` on its savestate.
    #[must_use]
    pub fn new(
        desc: &'static RomSetDesc,
        board: B,
        inputs: Inputs,
        config: &DriverConfig,
        rate: (u64, u64),
        bitmap: Bitmap,
        tag: [u8; 4],
    ) -> Self {
        let mut rgba = vec![0; (desc.screen.width * desc.screen.height * 4) as usize];
        for px in rgba.as_chunks_mut::<4>().0 {
            px[3] = 0xFF;
        }
        let mut m = Self {
            desc,
            board,
            inputs,
            config: *config,
            frame: Frame { index: 0, rate, speed: 100 },
            heard: 0,
            tag,
            bitmap,
            rgba,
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
        let pads = self.inputs.pads(input);
        let ports = self.inputs.read(&pads, &self.config);
        self.board.run(self.frame, &ports, &pads);
        if render_video {
            self.board.draw(&mut self.bitmap);
            let flip = self.board.upside_down();
            self.bitmap.show(self.board.palette(), &mut self.rgba, flip);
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
        self.inputs.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        let s = &self.desc.screen;
        VideoFrame { width: s.width, height: s.height, rgba: &self.rgba }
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
            self.inputs.state(io);
            self.board.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            let config = self.config;
            self.apply_config(&config);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(self.board.ram())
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
        // Mr. Do!: 4.1 MHz, 4.9 MHz pixels, 312 by 262.
        let rate = (4_900_000, 312 * 262);
        for index in [0u64, 1, 7, 1000] {
            let f = Frame { index, rate, speed: 100 };
            let at = f.cycles(4_100_000);
            let from = if index == 0 { 0 } else { at.0 as u64 };
            assert_eq!(at, cab_board::frame::bounds_rate(from, 4_100_000, rate.0, rate.1));
            assert_eq!(f.part(4_100_000, 262, 262), at.1);
        }
    }
}
