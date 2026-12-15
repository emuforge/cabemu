# Architecture

How cabemu is organized and how its crates and apps work together.

## Workspace layout

| Crate / App | Role |
|---|---|
| `crates/cab-rom` | ROM set manifest descriptors, split/merged/non-merged `.zip` loader over `forge-zip` and `CompanionFiles`, byte-swap/interleave helpers, canonical `identify` |
| `crates/cab-sched` | Deterministic multi-CPU cycle scheduler, tilemap/sprite/palette blitter, 0/90/180/270-degree rotation and TATE transform, multi-chip audio mixer with optional low-pass filter |
| `crates/cab-drivers` | Modular `ArcadeDriver` trait, driver registry, and per-family 2D arcade board implementations |
| `crates/cabemu-core` | Pure stepped `Console` state machine, flat settings, 4-player arcade stick + 6-button + analog/pointer input, DIP switches, NVRAM/EEPROM and high-score hooks, versioned `forge-state` savestates |
| `apps/cabemu` | Standalone desktop and mobile app over `forge-app`, `forge-extra-speed`, and `forge-extra-autofire` |
| `apps/cabemu-libretro` | Dual-export `cdylib` (`forge-libretro` + `forge-c` v0.2 with embedded controller SVG, layout TOML, PNG icon, and `identify`) |
| `apps/cabemu-wasm` | Zero-import `wasm32-unknown-unknown` core via `forge-wasm` |
| `apps/cabemu-dev` | Headless CLI for stepping, determinism checks (`verify`, `core`, `reload`), driver inspection, and `--features firmware` comparison |
| `apps/cabemu-lab` | Compatibility sweep runner via `forge-sweep` |

## Clocks, timing, and scheduling

Arcade boards vary widely in master clock rates, frame refresh rates (for
example 59.1856 Hz on Neo Geo MVS, 59.6374 Hz on CPS-1, 60.6061 Hz on Pac-Man),
and CPU combinations. `cab-sched` drives all CPUs inside a frame using
deterministic integer cycle accounting (event-driven catch-up with zero
per-frame heap allocations):

1. Each board driver declares its native width, height, orientation (horizontal
   or vertical 90/270 degrees), exact frame rate, and audio sample rate.
2. Within a frame, `cab-sched` steps CPUs in fixed quanta or until the next
   scheduled synchronization event (scanline IRQ, VBlank, sound latch write, or
   sound timer overflow).
3. Video rendering writes into a pre-allocated RGBA8888 framebuffer; when
   rotation or TATE transform is active, the final pixel transform runs into a
   pre-allocated rotated buffer with zero per-frame allocations.
4. Audio chips emit samples into `cab-sched`'s mixer and resampler, with an
   optional single-pole arcade cabinet low-pass filter that performs zero work
   when disabled.

## Chip interaction summary

| Producer | Consumer | Synchronization boundary |
|---|---|---|
| Main CPU | Video hardware | Scanline / VBlank events and memory-mapped VRAM/register writes |
| Main CPU | Sound CPU / audio chips | Command latches force sound CPU catch-up before latch mutation |
| Sound CPU | FM / ADPCM / PSG chips | Register writes catch up chip sample generation to current cycle |
| Host input | Board I/O ports | Latched deterministically at the start of each frame before stepping |

## Pictures, sound, and savestates

`cabemu-core` exposes RGBA8888 frames, stereo `i16` PCM audio, battery-backed
NVRAM/EEPROM bytes, and versioned `forge-state` savestates. See
[Savestates](savestates.md) for the section table and versioning rules.
