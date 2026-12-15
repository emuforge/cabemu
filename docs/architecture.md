# Architecture

How cabemu is organized and how its crates, board drivers, and apps work
together.

## Workspace layout

| Crate / App | Role |
|---|---|
| `crates/cab-rom` | ROM set manifest descriptors, split/merged/non-merged `.zip` loader over `forge-zip` and `RomSource`, CRC-32-first across `[self, parent, bios]` + filename fallback, byte-swap/interleave helpers, canonical 40-hex parent `identify` |
| `crates/cab-sched` | Deterministic multi-CPU cycle scheduler, tilemap/sprite/palette blitter, 0/90/180/270-degree rotation and TATE transform, multi-chip audio mixer with optional low-pass filter |
| `crates/cab-drivers` | Modular `ArcadeDriver` trait, static driver registry, built-in self-test board (`cabtest`), and 4 Wave 1 hardware family modules (`golden`, `classic`, `cps1`, `neogeo`) |
| `crates/cabemu-core` | Pure stepped `Console` state machine, 15 flat settings, 4-player arcade stick + 6-button + analog/pointer input, DIP switches, NVRAM/EEPROM and high-score hooks, versioned `forge-state` savestates |
| `apps/cabemu` | Standalone desktop and Android app over `forge-app`, bridging `CompanionFiles` to `cab-rom` |
| `apps/cabemu-libretro` | Dual-export `cdylib` (`forge-libretro` + `forge-c` v0.2 with embedded controller SVG, layout TOML, PNG icon, and `identify`) |
| `apps/cabemu-wasm` | Zero-import `wasm32-unknown-unknown` core via `forge-wasm` |
| `apps/cabemu-dev` | Headless CLI for stepping, determinism/savestate checks (`verify`, `core`, `reload`), driver/catalog inspection (`drivers`, `catalog`, `identify`), and `--features firmware` hooks |
| `apps/cabemu-lab` | Compatibility sweep runner via `forge-sweep` |

## Registered board families and clocks

| Driver ID | Family | CPUs and clocks | Sound chips | Native display |
|---|---|---|---|---|
| `mw8080bw` | Space Invaders | Intel 8080 @ 1.9968 MHz | Discrete 9-channel synth | 256x224 @ 59.54 Hz (Rotate270) |
| `pacman` | Pac-Man / Ms. Pac-Man | Z80 @ 3.072 MHz | 3-voice Namco WSG | 288x224 @ 60.61 Hz (Rotate90) |
| `galaxian` | Galaxian | Z80 @ 3.072 MHz | Discrete synth | 256x224 @ 60.61 Hz (Rotate90) |
| `galaga` | Galaga | 3x Z80 @ 3.072 MHz | Namco WSG + 54xx HLE | 288x224 @ 60.61 Hz (Rotate90) |
| `frogger` | Frogger | Main Z80 @ 3.072 MHz + Sound Z80 @ 1.7898 MHz | AY-3-8910 (`forge-ym2149`) | 256x224 @ 60.61 Hz (Rotate90) |
| `scramble` | Scramble | Main Z80 @ 3.072 MHz + Sound Z80 @ 1.7898 MHz | 2x AY-3-8910 (`forge-ym2149`) | 256x224 @ 60.61 Hz (Rotate90) |
| `dkong` | Donkey Kong | Z80 @ 3.072 MHz + I8035 @ 6.0 MHz | 8-bit DAC + discrete SFX | 256x224 @ 60.61 Hz (Rotate270) |
| `centiped` | Centipede | 6502 @ 1.512 MHz | POKEY (`forge-pokey`) | 256x240 @ 60.00 Hz (Rotate270) |
| `williams` | Williams 1st-Gen | 6809 @ 1.0 MHz + M6808 @ 0.8949 MHz | MC1408 8-bit DAC | 292x240 @ 60.00 Hz (Horizontal) |
| `cps1` | Capcom CPS-1 / 1.5 | 68000 @ 10/12 MHz + Z80 @ 3.58/8 MHz | YM2151 + OKI6295 or QSound HLE | 384x224 @ 59.64 Hz (Horizontal / Rotate270) |
| `neogeo` | SNK Neo Geo MVS | 68000 @ 12.0 MHz + Z80 @ 4.0 MHz | YM2610 (`forge-ym2610`) | 320x224 @ 59.19 Hz (Horizontal) |

## Frame step order and synchronization

1. `cabemu-core` latches 4-player buttons, evaluates optional `forge-extra-autofire`
   macros and rapid-fire (zero work when disabled), evaluates `ServiceInputMode`,
   scales pointer/analog inputs, and constructs a deterministic `FrameInput`.
2. The active `ArcadeDriver::step_frame` executes one video frame using integer
   cycle budgets: scanline and VBlank interrupts fire at hardware scanline
   boundaries, and main-to-sound command latches synchronize sound CPUs and audio
   chips before mutating latch state.
3. Video renders into a pre-allocated RGBA8888 framebuffer; `cab_sched::Rotator`
   applies `RotationMode` (`Auto`, `0`, `90 CW`, `90 CCW`, `180`, `TATE`) with
   zero copies when effective rotation is `0` degrees.
4. Audio outputs interleaved stereo `i16` PCM at `44_100` Hz; when the optional
   arcade low-pass filter is disabled, the raw driver buffer is returned directly
   with zero extra work.

## Chip interaction summary

| Producer | Consumer | Synchronization boundary |
|---|---|---|
| Main CPU | Video hardware | Scanline / VBlank interrupts and memory-mapped VRAM/register writes |
| Main CPU | Sound CPU / audio chips | Command latches catch up sound CPU / audio chips before latch writes |
| Sound CPU | FM / ADPCM / PSG / DAC | Register writes advance audio chip sample output to the current cycle |
| Main CPU | NVRAM / EEPROM / EAROM | Serialized into `battery()` (`CABS\x01`) alongside optional high-score RAM |
| Host input | Board I/O ports | Latched once at frame start before stepping any CPU |

## Pictures, sound, and savestates

`cabemu-core` exposes RGBA8888 frames, stereo `i16` PCM audio, battery-backed
NVRAM/EEPROM bytes, and versioned `forge-state` savestates. See
[Savestates](savestates.md) for every section tag and version.
