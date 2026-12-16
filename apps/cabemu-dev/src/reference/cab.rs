//! Runs cabemu in this process and keeps what the comparison needs, in memory.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use cabemu_core::{Console, CoreSettings, RawInput, RotationMode};

use super::mame::Frame;
use super::schedule::{self, Span};

/// What one run of cabemu kept.
pub struct Run {
    /// The board family.
    pub driver: &'static str,
    /// Bytes of work RAM a frame (0 when the board exposes none).
    pub size: usize,
    /// Work RAM after each frame, `size` bytes each.
    pub ram: Vec<u8>,
    /// Pictures at the frames asked for, in the board's own orientation.
    pub frames: BTreeMap<i64, Frame>,
    /// Interleaved stereo sound.
    pub audio: Vec<i16>,
    /// Its sample rate.
    pub rate: u32,
}

/// Runs `zip` for `total` frames with `spans`, keeping RAM every frame and pictures at
/// `pictures`.
pub fn run(
    zip: &Path,
    total: i64,
    spans: &[Span],
    pictures: &BTreeSet<i64>,
) -> Result<Run, String> {
    let settings =
        CoreSettings { save_nvram: false, rotation: RotationMode::Rot0, ..CoreSettings::default() };
    let mut console = Console::load_file(zip, settings)?;
    let driver = console.rom_set().driver_id;
    let size = console.work_ram().map_or(0, |r| r.len());
    let mut ram = Vec::with_capacity(size * total as usize);
    let mut frames = BTreeMap::new();
    let mut audio = Vec::with_capacity(total as usize * 1600);
    for f in 0..total {
        let input = RawInput { buttons: [schedule::bits_at(spans, f), 0, 0, 0], axes: [[0; 4]; 4] };
        let picture = pictures.contains(&f);
        console.step_frame_opts(&input, picture, true);
        audio.extend_from_slice(console.audio_samples());
        if let Some(r) = console.work_ram() {
            ram.extend_from_slice(&r);
        }
        if picture {
            let (w, h, rgba) = console.video_output();
            let mut rgb = Vec::with_capacity(rgba.len() / 4 * 3);
            for px in rgba.as_chunks::<4>().0 {
                rgb.extend_from_slice(&px[..3]);
            }
            frames.insert(f, Frame { w: w as usize, h: h as usize, rgb });
        }
    }
    let rate = console.audio_sample_rate();
    Ok(Run { driver, size, ram, frames, audio, rate })
}

/// Runs `zip` with nothing pressed to frame `to`, its main CPU traced into `path` in frames
/// `from..=to` (`cab_drivers::trace`).
pub fn trace(zip: &Path, path: &Path, from: i64, to: i64) -> Result<(), String> {
    let settings =
        CoreSettings { save_nvram: false, rotation: RotationMode::Rot0, ..CoreSettings::default() };
    let mut console = Console::load_file(zip, settings)?;
    cab_drivers::trace::start(&path.display().to_string(), from as u64, to as u64)
        .map_err(|e| e.to_string())?;
    let input = RawInput { buttons: [0; 4], axes: [[0; 4]; 4] };
    for f in 0..=to {
        cab_drivers::trace::set_frame(f as u64);
        console.step_frame_opts(&input, false, false);
    }
    cab_drivers::trace::finish();
    Ok(())
}
