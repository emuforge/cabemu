# Using cabemu

How to run games, configure controls and settings, manage savestates, and use
cabemu across supported platforms.

## Starting a game

cabemu loads 2D arcade ROM sets packaged as `.zip` archives. It decides what an archive is by
its ROMs (their CRC-32 and size), not by its name, and launches a game whenever the files it
needs are in the folder, whatever MAME version or fork made or named them:

- **Non-merged sets:** one `.zip` with every ROM the board needs.
- **Split sets:** a clone's `.zip` next to its parent's (`pacman.zip` next to `puckman.zip`).
- **Merged sets:** a parent's `.zip` that also holds its clones' ROMs, in folders or not.
- **Any mix of them,** and sets whose parent has another name: a ROM missing from the archive,
  its parent's and its BIOS's is looked for in every `.zip` of the folder by its CRC-32 and
  size. Only the archives' directories are read for that, once, and again when the folder
  changes.
- **Sets from other MAME versions:** MAME renames sets and revisions between versions (MAME
  0.276's `aburner` is the game MAME 0.289 calls `aburner131`). Every set the archive may hold
  is checked against the folder. Among those that can be loaded whole, sets that need no
  archive but this one and its parent's come first, then the one the archive is named for,
  then a parent before a clone; they are tried in that order until one starts.
- **Other dumps:** when no exact copy of a ROM is found in the set's own archives, a copy with
  the same name that is another dump is used, and the menu's Board line says how many
  (`cabemu-dev identify --all` lists them). A copy that is longer than the listed ROM and starts
  with it is the listed ROM. This needs the archive to have the set's name, or other ROMs that
  show which game it is.
- **Hacks and other modified games:** an archive that holds most of a supported game exactly is
  loaded as that game with its own changed ROMs, and the menu's Board line says so (a modified
  version of the game, and how many ROMs differ). A hack that comes as its changed files alone
  cannot be recognized, unless the archive has the name of a set cabemu knows.
- **Refused** only when a required ROM is in none of the folder's archives: the message names
  the set that came closest and its missing files. An archive of a game cabemu does not
  support says so.
- **No BIOS archive is needed:** cabemu's own programs stand in for the shared ones, such as Neo
  Geo's and PGM's; a BIOS archive that is in the folder is used.

With libretro, the folder is the content folder. On WebAssembly, mount every `.zip` the player
picks (all of a folder, for split or merged sets) with `emuforge_mount_file` before the game
starts; every mounted archive is searched, in any of these layouts.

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
- **How to play:** the menu's **How to play** page lists the game's controls on a gamepad and
  what each does in it: the driving layout's, the light-gun layout's, or buttons 1 to 6 on `A`,
  `B`, `X`, `Y`, `L1` and `R1` for as many buttons as the game has; then coin and start.
  `cabemu-dev hints GAME` prints the same.
- **On a touch screen,** the emuforge app has as many buttons as the game, a joystick that comes to
  your left thumb, and a low layout for a vertical game. A racing game has pedals and its own buttons by
  name, and in a light-gun game a tap on the picture is a shot there. A game with an aim of its own
  (Heavy Barrel, Ikari Warriors, Tron) has a second stick for it; in the rotary shooters, pushing
  that stick all the way fires too.
- **Standard arcade controls (per player):**
  - **Movement:** D-pad / Left Stick (keyboard: Arrow keys, `W`/`A`/`S`/`D` on
    analog boards).
  - **Action buttons 1 to 6:** South/A (`Z`), East/B (`X`), West/X (`C`),
    North/Y (`V`), `L1` (`B`), `R1` (`N`).
  - **Cabinet switches:** `Start` (`1` or `Enter`), `Select` / Coin (`5` or `Backspace`),
    `R3` / Service (`H`).
  - **The other players' switches on the keyboard,** as in MAME: start `2`, `3` and `4`, coin `6`,
    `7` and `8`.
  - **Triggers and macros:** When **Button Macros** is `Off` (the default),
    `L2` (`Q`) and `R2` (`E`) deliver smooth analog trigger pressure to racing,
    flight, and light-gun boards. When **Button Macros** is `On`, `L2` maps to
    `3P` (Buttons 1+2+3), `R2` to `3K` (Buttons 4+5+6), and `L3` (`F`) to `A+B`.
- **Specialized cabinet adaptations (work out of the box with no remapping):**
  - **Driving and racing** (wheel, handlebar, pedals and shifter): one layout for
    every driving game, in [Driving games](#driving-games) below.
  - **Flight yokes and rail shooters** (After Burner, Space Harrier, Thunder
    Blade, Galaxy Force II, G-LOC): Left Stick or D-pad controls pitch and roll;
    face buttons and triggers fire/lock on; Right Stick Y or `L2`/`R2` adjusts
    throttle.
  - **Twin-stick shooters** (Robotron: 2084): Left Stick or D-pad moves; Right
    Stick (`I`/`J`/`K`/`L`) or the 4-way face-button diamond (`Y` Up, `A` Down,
    `X` Left, `B` Right) fires.
  - **Rotary joysticks** (Heavy Barrel, Ikari Warriors, DownTown): Left Stick or D-pad moves, and
    the Right Stick points the aim, which stays there when it is let go. `L1`/`R1` turn it a step. The
    versions for a plain joystick (Ikari III's World version 1 is one) aim the way the player walks.
    `R2` fires and `L2` is the second button, as the right thumb is on the stick; so it is in every
    game with an aim of its own (Tron, Assault).
  - **Out Zone:** the Right Stick shoots the way it points while the Left Stick walks, as in a
    twin-stick game. The cabinet had one joystick and shot the way the player walked, so this sets the
    direction in the game's memory while the stick is pushed. At rest nothing is changed, and
    **Right Stick Shoots** turns it off.
  - **Gundhara:** the Right Stick shoots the way it points while the Left Stick walks, with the cabinet's own
    joystick and buttons: there, holding fire keeps the way that the player faces.
  - **T-MEK:** played as a game seen from the cockpit. The Left Stick drives forward, back and
    sideways, the Right Stick turns, and the D-pad drives and turns.
  - **Q*bert** (and Tylz): the cabinet's stick is turned by 45 degrees. A diagonal of the stick or
    the D-pad hops that way at once; a straight direction held for three frames is the stick turned
    back (up is up-right); `L1`, `R1`, `L2`, `R2` and the face buttons are the four hops by their place.
  - **Trackballs, spinners, and dials** (Centipede, Arkanoid): Mouse/pointer,
    Left/Right Stick, or D-pad all control motion.
  - **Missile Command:** the sight goes where either stick, the mouse or a finger points, and the
    D-pad moves it. `X` or `L2`, `A` or `R1`, and `B` or `R2` fire from the left, middle and right
    base; a click or a tap aims and fires from the nearest base.
  - **Cabinets with several monitors** (Darius, Punch-Out!!, Cyberball): the picture has
    every monitor, side by side or one above the other.
  - **Light guns** (Operation Wolf, Beast Busters, Lethal Enforcers, Space Gun,
    Terminator 2, Lord of Gun): the stick's position is the aim. Centred, you aim
    at the middle of the screen; pushed fully into a corner, at that corner; let
    go, back to the middle. Either stick aims (the one pushed further wins), and
    every spot on the screen can be reached, corners included. A small dead zone keeps
    a resting stick on the centre, and the outer edge of the stick's travel counts as the
    screen's edge; **Light-Gun Stick Dead Zone** and **Light-Gun Stick Edge** set both. In Lucky & Wild the
    left stick steers, so player 1 aims with the right stick and fires with `R1` (`R2` and `A`
    are the gas there). The mouse aims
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

### Driving games

Every driving game has the same layout on a gamepad: cars, bikes, trucks and karts, with a
wheel or a handlebar on the cabinet, and the joystick racers too. The menu's **How to play**
page shows each game's controls, its extra buttons named.

| Control | Gamepad (keyboard) | Notes |
|---|---|---|
| Steer | Left Stick X; D-pad Left/Right (arrow keys) | The D-pad is full lock. An endless wheel (Turbo, Hot Rod, Konami GT) turns as far as the stick is pushed. |
| Gas | `R2` (`E`), as far as it is pulled; `A` (`Z`) | `A` is the pedal pressed fully. |
| Brake | `L2` (`Q`), as far as it is pulled; `B` (`X`) | `B` is the pedal pressed fully. In Demolition Derby it is reverse. |
| Gear up / gear down | `R1` (`N`) / `L1` (`B`) | Like paddles, on a game with up and down shifts. |
| Low/High gear lever | `R1` (`N`) changes gear; `L1` (`B`) is Low | The game shows the gear it is in. |
| The cabinet's other buttons | `X` (`C`), then `Y` (`V`) | Turbo, nitro, horn, lights, weapons and so on. A game without a brake adds `B` (`X`) and then `L2` (`Q`). |
| D-pad Up/Down | nothing | So that a thumb on the D-pad never shifts or brakes. |

| Game | Shifter | Other buttons |
|---|---|---|
| Out Run, Turbo Out Run, Power Drift, Chase H.Q., Continental Circus, Racing Beat, Special Criminal Investigation, Double Axle, Final Lap, Four Trax, Rad Rally, Slip Stream, Big Run, Cisco Heat, Grand Prix Star, F-1 Grand Prix Star II, WEC Le Mans 24, Hot Chase, Chequered Flag, Konami GT, Hyper Crash, Spy Hunter, Turbo Tag, Turbo | Low/High | Turbo Out Run and Chase H.Q.: `X` turbo. Special Criminal Investigation: `X` gun, `Y` turbo. Double Axle: `X` nitro, `Y` reverse. Racing Beat: `X` pit in. Big Run and Cisco Heat: `X` horn. Spy Hunter: `X` machine guns, `Y` missiles, `B` oil slick, `L2` smoke screen, `Start` the weapons van. Turbo Tag: `X`, `Y` and `B` the right trigger, left trigger and center button |
| F1 Exhaust Note, F1 Super Lap, Super Monaco GP, GP Rider, Dirt Fox, Max RPM, Spy Hunter II, Outrunners | up/down | F1 Super Lap: `X` overtake. Outrunners: `X` music, `Y` next song. Spy Hunter II: `X`, `Y`, `B` and `L2` the right trigger, left trigger, left button and right button |
| Hang-On, Super Hang-On, Hang-On Jr., Enduro Racer, Suzuka 8 Hours, Stadium Cross, Racing Hero, A.B. Cop, Hot Rod, Demolition Derby, Lucky & Wild, Driving Force, 1000 Miglia, F-1 Grand Prix, Lethal Crash Race, Drift Out '94, Tail to Nose, Road Fighter | none | Super Hang-On: `X` supercharger. Enduro Racer: Left Stick down for a wheelie. Stadium Cross: `X` attack, `Y` wheelie. Racing Hero: `X` move to center, `Y` suicide. A.B. Cop: `X` jump. Rad Mobile (no shifter): `X` lights, `Y` wiper. F-1 Grand Prix Part II: `X` turbo. Lethal Crash Race and Drift Out '94: `X` button 3. Lucky & Wild: player 1 aims with the right stick and fires with `R1`. Road Fighter: `R2` or `A` accelerates in low speed, `R1` or `X` in high speed (a standing car moves off only in low speed) |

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
| Right Stick Shoots | `On`, `Off` | `On` | Live |
| Light-Gun Stick Dead Zone | `0%` to `20%` (step `1%`) | `6%` | Live |
| Light-Gun Stick Edge | `0%` to `15%` (step `1%`) | `4%` | Live |
| Steering Dead Zone | `0%` to `20%` (step `1%`) | `3%` | Live |
| Steering Range | `50%` to `100%` (step `5%`) | `100%` | Live |
| Pedal Dead Zone | `0%` to `20%` (step `1%`) | `4%` | Live |

The three light-gun settings are shown only for games with light guns, and the three driving
settings only for games on the driving layout, in the menu, as libretro core options and
through the control messages; they are kept for the others. **Steering Dead Zone** is the
stick travel read as straight ahead, **Steering Range** the travel that reaches full lock
(lower it to steer harder with less movement), and **Pedal Dead Zone** the trigger travel read
as released; a pedal that the cabinet reads as a switch is down from a quarter of the rest.
All three are kept in savestates, as they change what the game reads.

## Data directory and savestates

Settings, controls, NVRAM/EEPROM saves (`saves/`), screenshots, and ten
savestate slots per game live under the standard `forge-app` data directory for
`cabemu` (overridable with `--data-dir`). See [Savestates](savestates.md) for
the state format.

## Platform notes and the emuforge ecosystem

cabemu targets desktop Linux (x86-64 and arm64, glibc and musl), macOS
(universal), Windows (x86-64), Android (arm64), iOS (arm64 core), and
WebAssembly (`wasm32-unknown-unknown`).

- **Standalone app:** ships `forge-app`'s shared mini-frontend in-game pause
  menu (`F1` / `Escape`), automatically matching the OS locale across 16
  languages, with DPI-aware landscape and portrait layouts, savestate slot cards
  with thumbnails, and full mouse, keyboard, gamepad, and touch navigation.
- **[emuforge frontend](https://emuforge.org/frontend/):** multi-system app for
  Linux, macOS, Windows, Android, and iOS that downloads SHA-256-verified
  `forge-c` v0.2 cores on demand and shares NVRAM saves and savestates with
  standalone builds.
- **[emuserver](https://emuforge.org/server/):** self-hosted personal game
  library server supporting in-browser play, server streaming, on-demand CHD
  disc streaming, cross-device save and savestate sync, and pairing with the
  emuforge app.
- **[wasmemu](https://emuforge.org/web/):** embeddable WebAssembly player
  (`<emuforge-player>` and `wasmemu-pack`) serving cabemu's `stable` and
  `nightly` cores at `wasmemu.emuforge.org` on `forge`'s shared
  `emuforge-worker.mjs` runtime and `wasmemu-ui.wasm` overlay.
- **Libretro and `forge-c`:** `libcabemu_libretro` exports both `retro_*` and
  `emuforge_*` (`forge-c` v0.2) from the same shared library; run
  `cabemu --install-libretro <cores-dir>` to install the core and `.info` file.
