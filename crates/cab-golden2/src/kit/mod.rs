//! What this crate's boards share: the driver around a board ([`Shell`]), the input ports with
//! their DIP switches, ROM tables, colour resistors, graphics and sound chips on their clocks.

pub mod alpha8201;
pub mod canvas;
pub mod chips;
pub mod cues;
pub mod dial;
pub mod discrete;
pub mod gfx;
pub mod hmcs40;
pub mod inputs;
pub mod mos6502;
pub mod paddle;
pub mod pia;
pub mod pit;
pub mod rom;
#[cfg(test)]
mod tests;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_state::{StateIo, Stateful};
use inputs::Inputs;

use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};

/// A pixel: red, green, blue and full opacity.
pub type Rgba = [u8; 4];
/// Black.
pub const BLACK: Rgba = [0, 0, 0, 255];

/// Where a board draws its picture.
pub struct Screen<'a> {
    /// The pixels, row after row.
    pub pixels: &'a mut [Rgba],
    /// The pixels of a row.
    pub width: usize,
}

impl Screen<'_> {
    /// Row `y` of the picture.
    pub fn row(&mut self, y: usize) -> &mut [Rgba] {
        &mut self.pixels[y * self.width..][..self.width]
    }
}

/// What a board of this crate does; [`Shell`] makes a driver of it.
pub trait Board: Send {
    /// The hardware in a line.
    fn summary(&self) -> String;
    /// The exact frame rate as a fraction.
    fn rate(&self) -> (u64, u64);
    /// Runs frame `n`, counted from power on; it starts as vertical blank does. `ports` are the
    /// values of the input ports in the order of the board's table. Draws the picture when there
    /// is a `screen` for it.
    fn frame(&mut self, n: u64, input: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>);
    /// Adds the frame's sound.
    fn sound(&mut self, mixer: &mut AudioMixer);
    /// The reset button.
    fn reset(&mut self);
    /// Saves or restores the board in a section of its own.
    fn state(&mut self, io: &mut StateIo);
    /// The main CPU's speed in percent.
    fn set_speed(&mut self, percent: u64);
    /// The work RAM.
    fn ram(&mut self) -> Option<&mut [u8]> {
        None
    }
    /// The battery-backed RAM.
    fn nvram(&self) -> Option<&[u8]> {
        None
    }
    /// Restores [`Board::nvram`].
    fn load_nvram(&mut self, _data: &[u8]) {}
    /// The controls that are not the standard ones.
    fn hints(&self) -> Vec<ControlHint> {
        Vec::new()
    }
    /// The players take turns at one panel, so either pad works it.
    fn one_panel(&self) -> bool {
        true
    }
    /// Frames of self-test and waiting that Fast Boot skips.
    fn boot_frames(&self) -> usize {
        0
    }
    /// How many players aim at a sight that the game draws: the core then gives their
    /// [`crate::gun::GunInput`]s.
    fn aims(&self) -> usize {
        0
    }
}

/// A driver around a [`Board`].
pub struct Shell<B> {
    desc: &'static RomSetDesc,
    board: B,
    inputs: Inputs,
    pixels: Vec<Rgba>,
    frames: u64,
    mixer: AudioMixer,
    sample_rem: u64,
    /// The output's blocking capacitor: the last input and output.
    blocked: (f64, f64),
    out: Vec<i16>,
}

impl<B: Board + 'static> Shell<B> {
    /// The driver of `board` with the set's ports from `table`, whose columns are `tags`.
    ///
    /// # Errors
    /// When the table has no line for the set or its parent.
    pub fn boxed(
        set: &LoadedRomSet,
        config: &DriverConfig,
        table: &str,
        tags: &[&str],
        mut board: B,
    ) -> Result<Box<dyn ArcadeDriver>, String> {
        let desc = set.desc;
        let mut inputs = Inputs::new(table, tags, desc)?;
        inputs.configure(config);
        board.set_speed(u64::from(config.cpu_speed_percent.clamp(25, 400)));
        let size = desc.screen.width as usize * desc.screen.height as usize;
        Ok(Box::new(Self {
            desc,
            board,
            inputs,
            pixels: vec![BLACK; size],
            frames: 0,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            sample_rem: 0,
            blocked: (0.0, 0.0),
            out: Vec::new(),
        }))
    }
}

impl<B: Board> ArcadeDriver for Shell<B> {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        self.board.summary()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let mut input = *input;
        if self.board.one_panel() {
            const PANEL: u16 = !(ArcadePad::START | ArcadePad::COIN | ArcadePad::SERVICE);
            input.pads[0].0 |= input.pads[1].0 & PANEL;
            if input.axes[0] == [0; 4] {
                input.axes[0] = input.axes[1];
            }
        }
        let ports = self.inputs.read(&input);
        let screen = render_video
            .then_some(Screen { pixels: &mut self.pixels, width: self.desc.screen.width as usize });
        self.board.frame(self.frames, &input, &ports, screen);
        self.frames += 1;
        // The output rate over the frame rate, kept exact.
        let (num, den) = self.board.rate();
        let due = u64::from(DEFAULT_SAMPLE_RATE) * den + self.sample_rem;
        self.sample_rem = due % num;
        self.mixer.begin_frame((due / num) as usize);
        self.board.sound(&mut self.mixer);
        if render_audio {
            let mixed = self.mixer.finish_frame(false);
            self.out.clear();
            // 5 Hz, as the capacitor before an amplifier.
            let (mut x0, mut y0) = self.blocked;
            for pair in mixed.as_chunks::<2>().0 {
                let x = f64::from(pair[0]);
                y0 = x - x0 + 0.999_287 * y0;
                x0 = x;
                let y = y0.clamp(-32_768.0, 32_767.0) as i16;
                self.out.extend([y, y]);
            }
            self.blocked = (x0, if y0.abs() < 1e-3 { 0.0 } else { y0 });
        }
    }

    fn reset(&mut self) {
        self.board.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.desc.screen.width,
            height: self.desc.screen.height,
            rgba: self.pixels.as_flattened(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        &self.out
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.inputs.configure(config);
        self.board.set_speed(u64::from(config.cpu_speed_percent.clamp(25, 400)));
    }

    fn fast_boot_frames(&self) -> usize {
        self.board.boot_frames()
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GOL2", 1, |io, _| {
            self.frames.state(io);
            self.sample_rem.state(io);
            self.blocked.state(io);
            self.inputs.state(io);
        });
        self.board.state(io);
        self.mixer.state(io);
    }

    fn nvram(&self) -> Option<&[u8]> {
        self.board.nvram()
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.board.load_nvram(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        self.board.ram()
    }

    fn light_guns(&self) -> usize {
        self.board.aims()
    }

    fn game_draws_sights(&self) -> bool {
        true
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        self.board.hints()
    }
}

/// The set's region `name`.
///
/// # Errors
/// When the set has none.
pub fn region<'a>(set: &'a LoadedRomSet, name: &str) -> Result<&'a [u8], String> {
    set.region(name).ok_or_else(|| format!("{}: no region {name}", set.desc.shortname))
}

/// The set's region `name` in an array of `N` bytes, zeros behind it.
///
/// # Errors
/// When the set has none.
pub fn region_in<const N: usize>(set: &LoadedRomSet, name: &str) -> Result<Box<[u8; N]>, String> {
    let from = region(set, name)?;
    let mut out = Box::new([0; N]);
    let n = from.len().min(N);
    out[..n].copy_from_slice(&from[..n]);
    Ok(out)
}

/// Runs a Z80 to the cycle `until`, at `percent` of its speed: the rest of the board follows the
/// frames all the same.
pub fn run_z80(
    tag: &str,
    cpu: &mut forge_z80::Cpu,
    bus: &mut impl forge_z80::Bus,
    until: u64,
    percent: u64,
) {
    if percent == 100 {
        crate::trace::run_z80_as(tag, cpu, bus, until);
        return;
    }
    let end = cpu.cycles() + until.saturating_sub(cpu.cycles()) * percent / 100;
    cpu.run(bus, end);
    cpu.set_cycles(until);
}

/// Fills a savestate's RAM or registers in order.
#[macro_export]
macro_rules! state_all {
    ($io:expr, $($field:expr),+ $(,)?) => {{ $( $field.state($io); )+ }};
}
