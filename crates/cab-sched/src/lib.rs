//! Shared runtime infrastructure for 2D arcade board drivers:
//!
//! - [`Scheduler`]: deterministic multi-CPU cycle scheduler with event-driven
//!   catch-up, zero per-frame heap allocations, and `forge-state` serialization.
//! - [`Framebuffer`], [`Palette`], [`RotationMode`], [`Rotator`]: reusable 2D
//!   tilemap/sprite/palette/priority blitter and 0/90/180/270-degree + TATE
//!   screen rotation transform.
//! - [`AudioMixer`]: multi-chip stereo mixer and band-limited resampler with an
//!   optional zero-cost-when-off arcade cabinet low-pass filter; [`levels`] turns MAME's routes into gains.
#![forbid(unsafe_code)]

mod audio;
pub mod levels;
mod scheduler;
mod stream;
mod video;

pub use audio::{AudioMixer, DEFAULT_SAMPLE_RATE};
pub use scheduler::{CpuSlot, MAX_CPUS, MAX_EVENTS, Scheduler, TimedEvent};
pub use stream::Stream;
pub use video::{
    Framebuffer, Palette, RotationAngle, RotationMode, Rotator, rgb444_to_rgba, rgb555_to_rgba,
};
