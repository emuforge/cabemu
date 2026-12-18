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

### Disks (CHDs)

Some boards have a hard disk or a CD as well as their ROMs. Their sets list each disk by name
and SHA-1, as MAME's do, and the disks are `.chd` files (CHD version 5, as `chdman` has made
since 2012). Each goes in a folder named after its set, next to the set's `.zip`:

```text
Arcade/
  kokoroj2.zip
  kokoroj2/cdp-00146.chd
  jojo.zip
  jojo/cap-jjk-3.chd
```

A clone looks in its own folder first, then in its parent's (`cps3boota.zip` finds
`cps3boot/unicd-cps3_for_custom_sh2_v5.chd`). Names match in any case. This is the layout MAME
and libretro arcade front ends use, so one folder serves them all.

- A set whose disk is missing does not start, and says which file it wants and where. A disk
  that a board can do without (marked optional, such as the CD of a CPS-3 set while the board
  does not read it) is left out quietly.
- A disk with another SHA-1 than the set lists is still used, as MAME does; `cabemu-dev
  identify` says so.
- Disks are only read, never written, and stay where they are. When a game writes to its hard
  disk, the writes are kept in memory and in its savestates; the file does not change.
- With libretro, put the disks next to the `.zip` in the content folder, as above. On
  WebAssembly, mount each disk with `emuforge_mount_file` under its path, such as
  `kokoroj2/cdp-00146.chd`.

Launch `cabemu` with no arguments to open the file picker, or pass a ROM archive
on the command line:

```text
cabemu path/to/game.zip [options]
```

Shared `forge-app` CLI options (`--fullscreen`, `--data-dir`, `--state`,
`--frames`, `--core`, `--control`) and exit codes (`0` clean exit, `1` game
failed to start, `2` invalid arguments, `3` runtime core error) apply.

## Controls

cabemu supports up to 4 players out of the box on standard modern gamepads (dual
analog sticks, analog `L2`/`R2` triggers, D-pad, face buttons, `L1`/`R1`,
`Start`/`Select`) and keyboard, plus mouse/pointer input for trackball, spinner,
dial, and light-gun boards.

- **Shared hotkeys:** `F1` or `Escape` toggles the menu, `F2` saves a state,
  `F4` loads a state, `F6` / `F7` cycles savestate slots, `F11` toggles
  fullscreen, `F12` saves a screenshot, and fast-forward / rewind use the
  standard `forge-app` bindings.
- **Standard arcade controls (per player):**
  - **Movement:** D-pad / Left Stick (keyboard: Arrow keys, `W`/`A`/`S`/`D` on
    analog boards).
  - **Action buttons 1 to 6:** South/A (`Z`), East/B (`X`), West/X (`C`),
    North/Y (`V`), `L1` (`1`), `R1` (`2`).
  - **Cabinet switches:** `Start` (`Enter`), `Select` / Coin (`Backspace`),
    `R3` / Service (`H`).
  - **Triggers and macros:** When **Button Macros** is `Off` (the default),
    `L2` (`Q`) and `R2` (`E`) deliver smooth analog trigger pressure to racing,
    flight, and light-gun boards. When **Button Macros** is `On`, `L2` maps to
    `3P` (Buttons 1+2+3), `R2` to `3K` (Buttons 4+5+6), and `L3` (`F`) to `A+B`.
- **Specialized cabinet adaptations (work out of the box with no remapping):**
  - **Driving and racing** (OutRun, Hang-On, Super Hang-On, Turbo OutRun, Power
    Drift, Super Monaco GP, Chase H.Q., Hot Rod): Left Stick or D-pad Left/Right
    steers; `R2` trigger (analog), `A` (`Z`), `Up`, or Right Stick Up (`I`)
    accelerates; `L2` trigger (analog), `B` (`X`), `Down`, or Right Stick Down
    (`K`) brakes; `X` (`C`), `L1` (`1`), or `R1` (`2`) shifts Low/High gear;
    `Y` (`V`) activates Turbo/Boost where present.
  - **Flight yokes and rail shooters** (After Burner, Space Harrier, Thunder
    Blade, Galaxy Force II, G-LOC): Left Stick or D-pad controls pitch and roll;
    face buttons and triggers fire/lock on; Right Stick Y or `L2`/`R2` adjusts
    throttle.
  - **Twin-stick shooters** (Robotron: 2084): Left Stick or D-pad moves; Right
    Stick (`I`/`J`/`K`/`L`) or the 4-way face-button diamond (`Y` Up, `A` Down,
    `X` Left, `B` Right) fires.
  - **Trackballs, spinners, and dials** (Centipede, Arkanoid): Mouse/pointer,
    Left/Right Stick, or D-pad all control motion.
  - **Light guns** (Operation Wolf, Beast Busters, Lethal Enforcers, Space Gun,
    Terminator 2, Lord of Gun): the stick's position is the aim. Centred, you aim
    at the middle of the screen; pushed fully into a corner, at that corner; let
    go, back to the middle. Either stick aims (the one pushed further wins), and
    every spot on the screen can be reached, corners included. A small dead zone keeps
    a resting stick on the centre, and the outer edge of the stick's travel counts as the
    screen's edge; **Light-Gun Stick Dead Zone** and **Light-Gun Stick Edge** set both. In Lucky & Wild the
    left stick steers, so player 1 aims with the right stick. The mouse aims
    too: the sight goes where it points and stays there until a stick is
    pushed. `R2`, `A` (`Z`) or the left mouse button fires; `L2`, `B` (`X`) or
    the right mouse button is the gun's second button (grenade, bomb, or the
    reload in games that reload by shooting off the screen); `X` (`C`) shoots
    off the screen. A small sight in each player's colour (red, blue, green,
    yellow) shows where each gun aims; turn it off with **Light-Gun
    Crosshair**. Games that draw a sight of their own (Rail Chase, Golly! Ghost!,
    Bubble Trouble, Gundam Final Shooting, Turkey Shoot) get none from cabemu. Player 1's sight is hidden while the mouse aims, as the mouse
    pointer shows the spot. Some games ask to calibrate the guns on their first
    boot (Terminator 2): put the sight on each target and fire.
  - **Joystick crosshair games** (Battle Shark): Left Stick or D-pad moves the
    game's own sight.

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
| Light-Gun Crosshair | `On`, `Off` | `On` | Live |
| Light-Gun Stick Dead Zone | `0%` to `20%` (step `1%`) | `6%` | Live |
| Light-Gun Stick Edge | `0%` to `15%` (step `1%`) | `4%` | Live |

## Data directory and savestates

Settings, controls, NVRAM/EEPROM saves (`saves/`), screenshots, and ten
savestate slots per game live under the standard `forge-app` data directory for
`cabemu` (overridable with `--data-dir`). See [Savestates](savestates.md) for
the state format.

## Platform notes and front ends

cabemu targets desktop Linux, macOS, Windows, mobile, WebAssembly, and front
ends supporting `forge-c` v0.2 (`emuforge_*`) or libretro (`retro_*`).
