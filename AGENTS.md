# cabemu: rules for agents and humans

cabemu is a 2D arcade emulator core in Rust, part of
[emuforge](https://emuforge.org). Start from the
[harness](https://github.com/emuforge/harness): it has
[the ten commandments](https://github.com/emuforge/harness/blob/main/guides/commandments.md)
that every core keeps, the
[spec](https://github.com/emuforge/harness/blob/main/guides/spec.md) every
emulator meets, the
[rules](https://github.com/emuforge/harness/blob/main/guides/rules.md), how an
emulator is
[ported](https://github.com/emuforge/harness/blob/main/guides/porting.md), how
it is tested with
[movies](https://github.com/emuforge/harness/blob/main/guides/movies.md), and how
[cores and front ends](https://github.com/emuforge/harness/blob/main/guides/frontends.md)
work together. They all hold here. MUST, SHOULD and MAY are used as in RFC 2119.

- `docs/status.md` says what works, `docs/features.md` which features there are,
  `docs/using.md` how to run and configure it, `docs/releasing.md` what CI builds,
  `docs/savestates.md` the savestate layout, `docs/releases.md` the release notes
  for every version tag, and `ROADMAP.md` what comes next. Keep all of `docs/`
  (including `architecture.md` and `hw/*.md`) in sync with the code in the same
  piece of work, and update `docs/releases.md` on `main` before cutting any
  release ([documentation](https://github.com/emuforge/harness/blob/main/guides/documentation.md)).
- `ATTRIBUTION.md` names what this derives from. Nothing is ported before its
  license was checked and it is there. Only audited post-March-2016 MAME files
  (`BSD-3-Clause` or `GPL-2.0-or-later`, zero non-commercial clauses) may be
  consulted for board drivers, ROM manifests, custom ASICs, and decryption.
  Never read or port FinalBurn Neo (FBNeo), MAME 2003 / 2003-Plus / 2010, or
  Raine source code. Standard CPUs and off-the-shelf sound chips live in
  `emuforge/forge` under `MPL-2.0` and MUST be written clean-room from public
  datasheets without consulting GPL sources.

## Code

- Every crate has `#![forbid(unsafe_code)]`. A crate that cannot is named here,
  with the reason, and each `unsafe` block says why it is sound.
- `crates/cabemu-core` is a core that others build on, through emuforge's own
  interface. It has no code for libretro or any other front end. Its settings are
  data in one flat list. A game can be unloaded and another loaded, and several
  cores can run at once.
- It is published with forge's standard modes: standalone (`apps/cabemu`),
  dual-export libretro + `forge-c` v0.2 (`apps/cabemu-libretro`), WebAssembly
  (`apps/cabemu-wasm`), developer CLI (`apps/cabemu-dev`), and compatibility lab
  (`apps/cabemu-lab`). The menu overlay, wrapping, and button mapping are forge's,
  and cabemu has none of its own.
- The core has the
  [base](https://github.com/emuforge/harness/blob/main/guides/commandments.md#the-base)
  and stays pure. Optional enhancements (speed, autofire/macros, arcade low-pass
  filter, fast boot, high-score RAM persistence) MUST default to hardware-accurate
  zero-cost behavior when disabled.
- There is one
  [standard build](https://github.com/emuforge/harness/blob/main/guides/commandments.md#the-standard-build),
  and its speed is measured automatically. No Cargo feature or environment
  variable may change what the core does or how fast it is; the app's features for
  extras only leave an extra out. **Switches that development or sweeps need are
  kept.** They are off by default, documented with the tests, and in no build that
  is published or measured.
- The core is deterministic. It reads no clock, random source, file or
  environment variable.
- Savestates use forge's `forge-state`. Each section has a version, and older ones
  are still read. A test records each layout.
- Emulate the hardware. Never recognize a game to treat it specially beyond its
  hardware board/ROM manifest.
- **What the console itself runs is ours.** No BIOS, boot ROM or firmware is
  needed, shipped or used in a test; our replacement is part of the core. The
  original can be watched, never read: from a dump of a developer's own board,
  in `cabemu-dev` behind the `firmware` feature, with forge's `forge-firmware`
  ([how](https://github.com/emuforge/harness/blob/main/guides/firmware.md)). It is
  never disassembled, none of its bytes are in the repository, and every change to
  the replacement says what was seen.
- No guessed behavior: a comment says what it rests on (an audited MAME file, a
  hardware test, or a public datasheet).
- **Zero rough audio or hardware shortcuts:** Never write rough hand-waved
  behavioral synths when an audited MAME `mame0289` (`BSD-3-Clause`,
  `LGPL-2.1-or-later`, or `GPL-2.0-or-later`, zero non-commercial clauses)
  discrete circuit or sound model exists. Port the real circuit equations into
  clean Rust and verify discrete sound boards against closed-box
  `/usr/games/mame` WAV captures.
- `//!` on every module and `///` on every public item. Comments say what is true
  now, not how it came to be.

## Modern Gamepad and Input Adaptation

Every board driver MUST work out of the box on a **standard modern gamepad**
(dual analog sticks, analog triggers `L2`/`R2`, D-pad, 4 face buttons, `L1`/`R1`,
`Start`/`Select`) as well as keyboard, with zero manual remapping required.

Host input conventions delivered in `FrameInput`:
- `axes[p]` = `[left_x, left_y, right_x, right_y]` in `-32767..=32767`, with
  **right and up positive** (`+X` = right, `+Y` = up). Never invert Y relative to
  D-pad `UP`/`DOWN`.
- `triggers[p]` = `[L2, R2]` analog pressure in `0..=255` (active whenever
  fighting-game `button_macros` is disabled, which is the default; falls back to
  `255` on digital-only hosts or keyboard `Q`/`E`).

Mandatory adaptation rules for non-standard arcade cabinets:
- **Driving and racing cabinets** (wheel + gas + brake + shifter): Left Stick X
  and D-pad `LEFT`/`RIGHT` = Steering; Right Trigger (`R2`), `BTN1` (South/A),
  `UP`, and Right Stick Y Up = Gas; Left Trigger (`L2`), `BTN2` (East/B), `DOWN`,
  and Right Stick Y Down = Brake; `BTN3` (West/X), `BTN5` (L1), or `BTN6` (R1) =
  Gear Shift (Low/High toggle or shift down/up); `BTN4` (North/Y) = Turbo/Boost
  where present.
- **Flight yokes and rail shooters** (After Burner, Space Harrier, Galaxy Force,
  G-LOC, Thunder Blade): Left Stick X/Y and D-pad = Yoke pitch and roll (matching
  `+Y = up` on both stick and D-pad); face buttons and triggers (`BTN1`/`BTN2`,
  `R2`/`L2`) = Fire / Lock-on; Right Stick Y or `L2`/`R2` (plus `BTN3`/`BTN4`) =
  Throttle where present.
- **Twin-stick shooters** (Robotron, Smash TV): Left Stick and D-pad = Move;
  Right Stick and 4-way face-button diamond (`BTN4` North = Up, `BTN1` South =
  Down, `BTN3` West = Left, `BTN2` East = Right) = Aim / Fire.
- **Trackballs and spinners / dials** (Centipede, Arkanoid, Forgotten Worlds,
  Tempest): Mouse/Pointer AND Left Stick / Right Stick AND D-pad/Shoulder
  fallbacks.
- **Light guns** (Operation Wolf, Line of Fire, Rail Chase, Space Gun, Terminator
  2, Point Blank): Mouse/Pointer AND Left Stick / Right Stick cursor (`+Y = up`
  mapped to screen top) plus Triggers (`R2`/`L2`) and face buttons (`BTN1`/`BTN2`)
  for Fire / Reload / Grenade.

## Tests

- Named as a sentence that must be true. A fix has a test that fails without it.
  No test is weakened to make a check pass.
- **Attract-only testing is never sufficient:** Every driver flagship MUST be
  verified past `COIN` + `START` into active gameplay with non-zero audio
  verified AND interactive controls confirmed working (acceleration/steering,
  movement/firing, shifting, etc.).
- **Visual and Idle-Audio Completion Audit:** When finishing any new board
  family (or modifying video/audio hardware), use the two-tier QA toolbox in
  `tools/mame_audit.py`: run Tier 1 (`tools/mame_audit.py smoke` /
  `cabemu-dev probe`) to check audio health telemetry (`dc_offset`, `ac_rms`,
  `clip_ratio`, `lr_ratio`, `zcr_hz`, `onset_delay_frames`, and `flags`), and
  run Tier 2 (`tools/mame_audit.py deep`) on flagship or flagged titles to
  capture and inspect matched attract/title and active-gameplay PNGs plus
  side-by-side diff heatmaps (catching upside-down screens, garbled
  tiles/sprites, corrupt columns, or swapped color channels) and compare idle
  and in-game WAVs (catching stuck noise gates, DC offsets, onset delays, or
  pitch/tempo skew) against closed-box `/usr/games/mame` reference captures.
- **Finish each wave cleanly:** Every wave MUST pass Coin + Start + Gameplay +
  Audio probes, modern-gamepad control checks, and savestate determinism before
  moving on to the next wave.
- A ported driver is done when it agrees with hardware behavior and closed-box
  reference runs, and passes determinism and savestate reload checks. Test
  programs are in git only with a license that allows it, which goes beside them.
- A test that needs a person's own game passes, with a printed note, when it is
  not there.

## Working

- What knows no console and the next emulator needs is made in forge or the
  harness, in the same piece of work, and not here.
- Commit each milestone as it is built (scaffold and license, core infrastructure,
  each board family driver with its `docs/hw/` page, BIOS or firmware replacement,
  apps/lab/packages, playtest fixes, and each optimization pass) once its tests
  pass. Never squash or bundle the build into a single commit.
- `tools/check.sh` MUST pass before every push. Say which checks ran, and which
  did not.
- Documentation and comments describe what is there, without diaries.
- No AI attribution lines in commits. No comparison with another project.
