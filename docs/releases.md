# Releases

Release notes for versioned releases of cabemu, newest first. Update this page
on `main` with a `## <version>` section before cutting a version tag with
`./harness release cabemu <version>`. Per-game test outcomes live in the
[compatibility database](https://emuforge.org/emulators/cabemu/compatibility/),
never here.

## 0.1.2

Per-ROM-set NVRAM/EEPROM isolation and shared `forge` platform upgrades across standalone, mobile,
and WebAssembly builds.

### Core and saves

- **Per-ROM-set NVRAM and EEPROM (`CABS` v2):** Each version of a game keeps its own NVRAM and
  EEPROM section inside the shared game `.sav` file. Previously a parent and its clones shared one
  NVRAM blob, causing boards such as *X-Men* (6 Players) to stop at `16B BAD` after another version
  had been played. Where a set supplies factory NVRAM, saves from 0.1.1 and earlier are not loaded,
  so operator settings and high scores for those sets start fresh.

### Platform and ecosystem (`forge` `33bd5a5`)

- **Shared mini-frontend pause menu:** Standalone builds use `forge-app`'s shared in-game pause
  menu with 16 languages matching the OS locale automatically, DPI-aware landscape and portrait
  layouts, savestate slot cards with thumbnails, and mouse, keyboard, gamepad, and touch
  navigation.
- **Cross-platform savestates (`forge-state` / `EMUFORG`):** Updated shared savestate packaging for
  interoperability across standalone builds, the [emuforge frontend](https://emuforge.org/frontend/),
  [emuserver](https://emuforge.org/server/), and [wasmemu](https://emuforge.org/web/).
- **Android ADPF performance hints:** Reports frame timing to Android's Performance Hint Manager
  for steadier frame pacing on mobile devices.
- **WebAssembly and `wasmemu`:** Uses `forge`'s shared `emuforge-worker.mjs` runtime with a 180 ms
  audio latency cap and `wasmemu-ui.wasm` overlay, with automatic `stable` and `nightly` channel
  publishing to `wasmemu.emuforge.org`.
- **Verification and documentation:** Added binary smoke checks (`bins`) to `tools/check.sh` and
  updated repository documentation for the full emuforge ecosystem (`emuforge` frontend,
  `emuserver` with CHD disc streaming, and `wasmemu`).

## 0.1.1

437 more games on 14 more groups of boards, so cabemu now has 2,414 parent games in 6,811 ROM sets.
What each game does is in the [compatibility database](https://emuforge.org/emulators/cabemu/compatibility/).

### New games and boards

- **Classics:** Q*bert and the other Gottlieb games, Punch-Out!! and Super Punch-Out!!, Berzerk, Mr. Do!,
  Lady Bug, Do! Run Run, Vanguard, Bagman, Route 16, Missile Command, Crystal Castles, Venture, Kangaroo,
  Pole Position, TX-1 and Buggy Boy, and the Sega G80 and Cinematronics vector games.
- **Atari:** Asteroids, Tempest, Battlezone, Major Havoc, Star Wars and The Empire Strikes Back; Gauntlet,
  Marble Madness, Paperboy, 720 Degrees, Food Fight, Klax, Toobin', Rampart, Pit-Fighter, Batman, Cyberball,
  Return of the Jedi, Primal Rage and T-MEK. The System 1 games run on a motherboard program of our own,
  without `atarisy1.zip`.
- **1990s:** Cave's CV1000 shooters, Seibu SPI (Raiden Fighters), Data East's ARM boards, Metro, Gaelco, ESD,
  Top Speed, Super Off Road and the Leland games, Battletoads, Run and Gun and many more
  ([status](status.md)).

### Sound

- Every board's mix was measured against MAME 0.289 and brought to its levels: the median distance over 554
  games went from 4.9 dB to 0.5 dB, so many games are louder than before. Missing samples are back (Darius,
  Rastan).
- Vanguard and Fantasy speak.

### Playing

- Where the right stick aims or turns, fire is on `R2` and the second button on `L2`. The touch screen has an
  `aim` layout with a second stick.
- Missile Command's sight goes where a stick, the mouse or a finger points. T-MEK plays from the cockpit: the
  left stick drives and slides, the right stick turns.
- Cabinets with several monitors show all of them, side by side or one above the other.
- Centipede's and Millipede's stick is the right way up.

### Known limits

- Namco NB-1 and NB-2 take no coins and play no sound without `namcoc75.zip`. Namco System FL plays without
  it, but silently.
- Not emulated yet: Bally/Sente boards, Sauro's speech, Dragon Gun's films, and Fantasy Story's sound.
- The vector games whose sound is a circuit need a fast processor.
- Savestates from 0.1.0 of the games on `frogger`, `scramble` and `galaxian_ext` do not load.

## 0.1.0 - Alpha baseline

First stable release of cabemu, an emulator of 2D arcade machines in Rust: 401 families of boards, from the
late 1970s to the late 1990s, with 1,977 parent games in 6,311 ROM sets. What each game does is in the
[compatibility database](https://emuforge.org/emulators/cabemu/compatibility/).

This is an alpha baseline. [Status](status.md) says what each family has, and [Roadmap](../ROADMAP.md) what
comes next.

### Games and hardware

- **ROM sets:** `.zip` archives, split, merged and non-merged in any mix, found by what is in them and not by
  their names. Hard disks and CDs (`.chd`) are found beside the set, and are never written.
- **Boards:** early classics, Capcom (CPS-1 to CPS-3), Neo Geo MVS, Sega (System 1 to System 32, and the
  Super Scalers), Taito, Konami, Namco, Irem, Data East, Toaplan, Cave, Midway, Seibu, IGS PGM and many more
  ([overview](overview.md)).
- **No BIOS files** for Neo Geo, PGM, CPS-3, Bubble System, DECO Cassette and others: cabemu has its own
  programs for them ([the hardware](hw/README.md)).

### Playing

- **Every game says how it is played:** the menu has a page with its controls, and the emuforge app draws a
  touch panel with the cabinet's buttons, pedals, gears, light gun or two joysticks.
- **One layout for every driving game,** and light guns with a stick, the mouse or a finger.
- **The keyboard** has MAME's keys for coins (`5` to `8`) and starts (`1` to `4`).
- Savestates, high scores and NVRAM, screen rotation, DIP switches, fast boot, CPU speed, autofire and button
  macros.

### Known limits

- The Namco NB-1 and NB-2 boards have a chip whose program is in no game's set. Without `namcoc75.zip`,
  those games take no coins and play no sound.

### Downloads

- **Linux** (x86-64 and arm64, glibc and musl), **Windows** (x86-64), **macOS** (universal), **Android**
  (arm64), a core for **iOS**, and **WebAssembly**. The desktop packages have the app, and the core for emuforge
  and for libretro.
- Each file has its SHA-256 in `SHA256SUMS` and a build attestation
  (`gh attestation verify FILE -R emuforge/cabemu --signer-repo emuforge/forge`).

### More

- [Using cabemu](using.md) | [Features](features.md) | [Architecture](architecture.md) |
  [Savestates](savestates.md) | [Releasing](releasing.md)
- Credits and licenses: [Attribution](../ATTRIBUTION.md)
