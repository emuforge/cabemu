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
  piece of work (no HTML, no em dashes, no per-game compatibility counts, verified
  with `forge-docs check .`), and update `docs/releases.md` on `main` before
  cutting any release
  ([documentation](https://github.com/emuforge/harness/blob/main/guides/documentation.md)).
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

## Performance by Default (New Drivers and Chips)

Every new board driver and shared video/audio ASIC (including Wave 4 and Wave 5
boards) MUST be written with these fast-by-default patterns from the start so
post-hoc optimization passes are unnecessary:

- **Tilemaps in horizontal spans, never per pixel:** Decode the VRAM entry,
  attributes, flip flags, palette row (`&[[u8; 4]; 16]`), and tile row slice
  ONCE per 8/16/32-pixel horizontal tile span
  (`while x < w { let run = (tile_w - fine_x).min(w - x); ... }`), not inside
  the per-pixel loop. Hoist flip, opaque/transparent, and priority branches out
  of the inner pixel loop, and early-out on all-transparent rows (e.g. 64-bit
  zero check or precomputed per-tile/per-row empty bitmask).
- **Power-of-two bitmasks, never `%` or `.rem_euclid(...)` in hot loops:**
  Store or check `is_power_of_two()` on tile sheets, map dimensions, sprite
  sheets, and palettes so hot loops use `& (n - 1)` with `% n` only as the
  non-power-of-two fallback.
- **Bounds-free slices and block ops:** Use `as_chunks_mut::<4>().0` for RGBA
  framebuffers, fixed-size palette row slices (`&[[u8; 4]; 16]`), `.fill(...)`
  for solid backdrops/clears, and `.copy_within(...)` for doubled scanlines.
  Never allocate per-frame scratch buffers inside `render_frame`.
- **Sprites, ROZ, and compositing:** Cull off-screen sprites, rows, and tiles
  BEFORE tile decoding or modulo (while keeping sequential VRAM/code counters
  exact). Hoist X/Y clipping bounds outside inner loops. For zoomed sprites,
  precompute a small stack `tx_lut` per tile instead of dividing `(dx * w) / zw`
  per pixel. For ROZ layers, special-case axis-aligned 1:1 spans and cache the
  active tile across pixels. Fuse multi-pass tilemap/priority/palette passes
  when hardware order allows, and track active sprite priority layers with a
  bitmask so empty layers are skipped.
- **CPU buses and decryption caches:** Implement word/long `Bus` overrides
  (`read_u16`, `write_u16`, `fetch_u16`, `read_long`, `write_long`) with
  ROM/RAM fast-first address checks before peripheral matches. Cache expensive
  stateful opcode decryptors (such as FD1094 or custom block ciphers) in small
  direct-mapped tables keyed on `(state, aligned_addr, raw_word)` (never
  serialized in savestates).
- **Audio:** Always route board audio through `cab-sched`'s `AudioMixer`
  (planar FIR buffers, mono path, silence skip) and check `docs/performance.md`
  for measured reference patterns.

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
- **Driving and racing cabinets** (wheel or handlebar + gas + brake + shifter, bikes
  included; one layout for every one, read through `cab_board::drive::Drive`): Left
  Stick X steers (D-pad `LEFT`/`RIGHT` = full lock, smoothed where the driver ramps it);
  `R2` = Gas and `L2` = Brake, analog, with `BTN1` (South/A) and `BTN2` (East/B) the
  same pedals pressed fully; `BTN6` (R1) / `BTN5` (L1) = Gear Up / Gear Down, and on a
  two-position Low/High lever R1 changes gear and L1 puts it in Low
  (`drive::LowHigh`, kept in savestates); the cabinet's other buttons (turbo,
  nitro, horn, lights, view, weapons) are `BTN3` (West/X), then `BTN4` (North/Y), and
  in a game without a brake `BTN2` (B) and then `L2`. D-pad `UP`/`DOWN` do nothing.
  Joystick racers' switches follow it too (`Drive::left_on`, `gas_on`, ...). The stick and
  trigger readings go through `FrameInput::drive` (`drive::DriveTuning`: core settings Steering
  Dead Zone, 3%, Steering Range, 100%, and Pedal Dead Zone, 4%, kept in `CORE` v4); a driver
  that reads the stick itself passes it through `DriveTuning::steer`, never its own threshold. Every
  driving driver reports its layout with `ArcadeDriver::control_hints`
  (`drive::hints`), which the menu's "How to play" page shows.
- **Flight yokes and rail shooters** (After Burner, Space Harrier, Galaxy Force,
  G-LOC, Thunder Blade): Left Stick X/Y and D-pad = Yoke pitch and roll (matching
  `+Y = up` on both stick and D-pad); face buttons and triggers (`BTN1`/`BTN2`,
  `R2`/`L2`) = Fire / Lock-on; Right Stick Y or `L2`/`R2` (plus `BTN3`/`BTN4`) =
  Throttle where present.
- **Joysticks of analog sets:** the app does not press the D-pad from the left stick in a set
  with `uses_analog`. A board that reads such a set's joystick from the pad says so with
  `ArcadeDriver::left_stick_is_pad`, and a dial turns with `FrameInput::axis_turn`. Try the stick by
  itself (`"axes"` in an input script), not only the D-pad.
- **A right stick of its own** (a rotary joystick, a dial beside a joystick, a second joystick): the
  game goes into `cabemu-core`'s `TWIN_STICKS` (two joysticks and no buttons) or `AIMS` (with the
  buttons that a touch screen shows beside the stick). Without that the app does not send the right stick
  in a set without `uses_analog`, and a touch screen has nothing to aim with. **The right thumb cannot aim
  and press a button at once,** so wherever the right stick does anything but shoot, fire is on `R2` and
  the second button on `L2`, beside the face buttons: `AIMS` does that for its games by the order of
  its buttons, and a board that reads both sticks by itself does it too.
  A rotary joystick goes through `cab_board::rotary`: in most games a notch turns the player from where he
  faces, so the notch that the stick points at says nothing, and the game's own direction has to be read. A
  set of such a game for a plain joystick goes into `PLAIN_JOYSTICKS`.
- **Twin-stick shooters** (Robotron, Smash TV): Left Stick and D-pad = Move;
  Right Stick and 4-way face-button diamond (`BTN4` North = Up, `BTN1` South =
  Down, `BTN3` West = Left, `BTN2` East = Right) = Aim / Fire.
- **Trackballs and spinners / dials** (Centipede, Arkanoid, Forgotten Worlds,
  Tempest): Mouse/Pointer AND Left Stick / Right Stick AND D-pad/Shoulder
  fallbacks.
- **Light guns** (Operation Wolf, Line of Fire, Rail Chase, Space Gun, Terminator
  2, Point Blank): the stick's position is the aim (Left Stick or Right Stick,
  `+Y = up` at the screen top; centred = screen centre, released = back to the
  centre), mapped from the round gate onto the square and then onto the screen's
  width and height so every pixel, corners included, is reachable; a centre dead zone and an
  outer edge band (core settings Light-Gun Stick Dead Zone, 6%, and Edge, 4%) shape it; Mouse/Pointer
  sets the aim directly and holds it until a stick is pushed. Where the left stick has
  another job (Lucky & Wild steers with it on the driving layout), that gun aims with the right
  stick and fires with `BTN6` (R1), as `R2`/`BTN1` are the gas. Triggers and face
  buttons: `R2`/`BTN1` fire, `L2`/`BTN2` the second button (grenade, bomb, or
  reload where the game reloads off screen), `BTN3` shoots off screen. Every gun
  board uses `cab_drivers::gun` (never its own aim code) and reports
  `ArcadeDriver::light_guns`; the core draws a per-player sight over the output
  picture (Light-Gun Crosshair setting, on by default).
- **How to play:** every game reports its controls to the menu (`ArcadeDriver::control_hints`,
  then `cabemu_core::Console::control_hints`): a driving game its `drive::hints`, a gun board
  `gun::hints`, any other `standard_hints` for its button count, each followed by coin and
  start. A driver that maps a game's buttons in its own way gives hints of its own. Hints are
  short and true for the game: a control, and what it does there.

## Tests

- Named as a sentence that must be true. A fix has a test that fails without it.
  No test is weakened to make a check pass.
- **Attract-only testing is never sufficient:** Every driver flagship MUST be
  verified past `COIN` + `START` into active gameplay with non-zero audio
  verified AND interactive controls confirmed working (acceleration/steering,
  movement/firing, shifting, etc.).
- **Visual and Idle-Audio Completion Audit:** When finishing any new board
  family (or modifying video/audio hardware), run `cabemu-dev probe` for audio
  health telemetry (`dc_offset`, `ac_rms`, `clip_ratio`, `lr_ratio`, `zcr_hz`,
  `onset_delay_frames`, and `flags`) and `cabemu-dev reference sweep` on the
  family's games against MAME 0.289 (`docs/development.md`): RAM frame by frame,
  pictures (catching upside-down screens, garbled tiles or sprites, corrupt
  columns, swapped colour channels, palettes) and sound (stuck noise, DC offset,
  onset delays, pitch or tempo skew).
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
- `tools/check.sh` (format, clippy, tests, bins, licenses, markdown) MUST pass
  before every push. Say which checks ran, and which did not.
- Documentation and comments describe what is there, without diaries.
- No AI attribution lines in commits. No comparison with another project.
