# Using cabemu

How to run games, configure controls and settings, manage savestates, and use
cabemu across supported platforms.

## Starting a game

cabemu loads 2D arcade ROM sets packaged as `.zip` archives:

- **Non-merged sets:** a single `.zip` containing all ROMs required by the board.
- **Split sets:** a clone `.zip` placed alongside its parent `.zip` in the same
  folder (for example `pacman.zip` alongside `puckman.zip`). Sibling archives
  are resolved lazily through `CompanionFiles`, matching ROMs by CRC-32 and
  size first across `[self.zip, parent.zip, bios.zip]` before falling back to
  filename.
- **Merged sets:** a parent `.zip` containing both parent and clone ROM entries.
- **No separate BIOS archives needed for Wave 1 boards:** Neo Geo MVS uses
  built-in open-source `forge-ng-bios`, CPS-1.5 QSound boards use built-in
  QSound HLE, and Galaga uses built-in Namco 06xx/51xx/54xx HLE.

Launch `cabemu` with no arguments to open the file picker, or pass a ROM archive
on the command line:

```text
cabemu path/to/game.zip [options]
```

Shared `forge-app` CLI options (`--fullscreen`, `--data-dir`, `--state`,
`--frames`, `--core`, `--control`) and exit codes (`0` clean exit, `1` game
failed to start, `2` invalid arguments, `3` runtime core error) apply.

## Controls

cabemu supports up to 4 players on standard gamepads and keyboard, plus analog
axes and pointer/mouse input for trackball, spinner, dial, and light-gun boards.

- **Shared hotkeys:** `F1` or `Escape` toggles the menu, `F2` saves a state,
  `F4` loads a state, `F6` / `F7` cycles savestate slots, `F11` toggles
  fullscreen, `F12` saves a screenshot, and fast-forward / rewind use the
  standard `forge-app` bindings.
- **Arcade controls (per player):** 8-way Stick (`up`, `down`, `left`, `right`),
  6 action buttons (`button1` through `button6`), `start`, `coin`, `service`,
  and optional macro triggers (`macro_3p`, `macro_3k`, `macro_ab`, `macro_cd`)
  when button macros are enabled.

## Settings

All cabemu settings live in one flat list inside the menu, persisted between
runs:

| Setting | Values | Default | Applies |
|---|---|---|---|
| Screen Rotation | `Auto`, `0`, `90 CW`, `90 CCW`, `180`, `TATE` | `Auto` | Live |
| Service / Test Input | `Service Button`, `Hold Start`, `Coin + Start`, `Off` | `Service Button` | Live |
| Region | `Auto`, `World`, `USA`, `Japan`, `Europe` | `Auto` | On reset |
| Free Play | `Hardware Default`, `On` | `Hardware Default` | Live |
| Difficulty | `Hardware Default`, `Easiest`, `Easy`, `Normal`, `Hard`, `Hardest` | `Hardware Default` | On reset |
| DIP Switch Bank A | `0` to `255` | `0` | On reset |
| DIP Switch Bank B | `0` to `255` | `0` | On reset |
| Save NVRAM / EEPROM | `On`, `Off` | `On` | On reset |
| Analog / Pointer Sensitivity | `25%` to `300%` (step `25%`) | `100%` | Live |
| CPU Speed | `100% (Stock)`, `125%`, `150%`, `200%` | `100% (Stock)` | Live |
| Button Macros | `Off`, `On` | `Off` | Live |
| Autofire Rate | `Off`, `Slow`, `Medium`, `Fast` | `Off` | Live |
| Arcade Low-Pass Filter | `Off`, `On` | `Off` | Live |
| Save High Scores | `Off`, `On` | `Off` | On reset |
| Fast Boot | `Off`, `On` | `Off` | On reset |

## Data directory and savestates

Settings, controls, NVRAM/EEPROM saves (`saves/`), screenshots, and ten
savestate slots per game live under the standard `forge-app` data directory for
`cabemu` (overridable with `--data-dir`). See [Savestates](savestates.md) for
the state format.

## Platform notes and front ends

cabemu targets desktop Linux, macOS, Windows, mobile, WebAssembly, and front
ends supporting `forge-c` v0.2 (`emuforge_*`) or libretro (`retro_*`).
