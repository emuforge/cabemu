//! Runs cabemu in this process and keeps what the comparison needs, in memory.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Mutex;

use cabemu_core::{Console, CoreSettings, RawInput, RotationMode};

use super::mame::Frame;
use super::schedule::{self, Span};

/// The core's settings for comparing `zip`: the DIP switches of `dips.tsv` where cabemu starts a game
/// with others than MAME.
fn settings_for(zip: &Path) -> CoreSettings {
    let game = zip.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
    let switches = |line: &str| {
        let mut fields = line.split('\t');
        (fields.next() == Some(game)).then(|| {
            let mut bank = || u8::from_str_radix(fields.next().unwrap_or("0").trim(), 16);
            (bank().unwrap_or(0), bank().unwrap_or(0))
        })
    };
    let (dip_a, dip_b) = include_str!("dips.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .find_map(switches)
        .unwrap_or((0, 0));
    CoreSettings { dip_a, dip_b, ..CoreSettings::default() }
}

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
    let nvram = warm_nvram(zip);
    // MAME's snapshot of a vector screen stands upright, its other pictures as the board draws.
    let vector = super::vector::screen(zip, pictures.len());
    let settings = CoreSettings {
        crosshair: false,
        save_nvram: nvram.is_some(),
        rotation: if vector.is_some() { RotationMode::Auto } else { RotationMode::Rot0 },
        ..settings_for(zip)
    };
    let mut console = Console::load_file(zip, settings)?;
    if let Some(bytes) = &nvram {
        console.load_battery(bytes);
    }
    let driver = console.rom_set().driver_id;
    cab_drivers::trace::compare(true);
    cab_drivers::trace::same_numbers(super::vector::numbers(zip).is_some());
    let size = console.work_ram().map_or(0, |r| r.len());
    let mut ram = Vec::with_capacity(size * total as usize);
    let mut frames = BTreeMap::new();
    let mut audio = Vec::with_capacity(total as usize * 1600);
    for f in 0..total {
        let input =
            RawInput { buttons: schedule::bits_at(spans, f), axes: schedule::axes_at(spans, f) };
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
            let frame = Frame { w: w as usize, h: h as usize, rgb };
            frames
                .insert(f, vector.as_ref().map_or_else(|| frame.clone(), |v| v.fit(frame.clone())));
        }
    }
    cab_drivers::trace::same_numbers(false);
    let rate = console.audio_sample_rate();
    Ok(Run { driver, size, ram, frames, audio, rate })
}

/// Runs `zip` with the buttons of `spans` to frame `to`, the CPU MAME tags `cpu` traced into `path` in frames
/// `from..=to` (`cab_drivers::trace`).
pub fn trace(
    zip: &Path,
    path: &Path,
    cpu: &str,
    from: i64,
    to: i64,
    spans: &[Span],
) -> Result<(), String> {
    let nvram = if spans.is_empty() { None } else { warm_nvram(zip) };
    let settings = CoreSettings {
        save_nvram: nvram.is_some(),
        rotation: RotationMode::Rot0,
        crosshair: false,
        ..settings_for(zip)
    };
    let mut console = Console::load_file(zip, settings)?;
    if let Some(bytes) = &nvram {
        console.load_battery(bytes);
    }
    cab_drivers::trace::select(cpu);
    cab_drivers::trace::start(&path.display().to_string(), from as u64, to as u64)
        .map_err(|e| e.to_string())?;
    cab_drivers::trace::compare(true);
    cab_drivers::trace::same_numbers(super::vector::numbers(zip).is_some());
    for f in 0..=to {
        cab_drivers::trace::set_frame(f as u64);
        let input =
            RawInput { buttons: schedule::bits_at(spans, f), axes: schedule::axes_at(spans, f) };
        console.step_frame_opts(&input, false, false);
    }
    cab_drivers::trace::same_numbers(false);
    cab_drivers::trace::finish();
    cab_drivers::trace::select(cab_drivers::trace::MAIN);
    Ok(())
}

/// The NVRAM that `super::WARM` frames untouched from power on leave, as MAME's runs start with
/// the NVRAM its first boot wrote; `None` for a board without any. Kept for the process's game.
pub(super) fn warm_nvram(zip: &Path) -> Option<Vec<u8>> {
    static WARMED: Mutex<Option<(std::path::PathBuf, Option<Vec<u8>>)>> = Mutex::new(None);
    let mut warmed = WARMED.lock().ok()?;
    if let Some((path, nvram)) = warmed.as_ref()
        && path == zip
    {
        return nvram.clone();
    }
    let settings = CoreSettings { save_nvram: true, crosshair: false, ..settings_for(zip) };
    let nvram = Console::load_file(zip, settings).ok().and_then(|mut console| {
        cab_drivers::trace::compare(true);
        cab_drivers::trace::same_numbers(super::vector::numbers(zip).is_some());
        for _ in 0..super::WARM {
            console.step_frame_opts(&RawInput::default(), false, false);
        }
        console.battery().map(<[u8]>::to_vec)
    });
    *warmed = Some((zip.to_path_buf(), nvram.clone()));
    nvram
}
