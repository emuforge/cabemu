# Releases

Release notes for versioned releases of cabemu, newest first. Update this page
on `main` with a `## <version>` section before cutting a version tag with
`./harness release cabemu <version>`. Per-game test outcomes live in the
[compatibility database](https://emuforge.org/emulators/cabemu/compatibility/),
never here.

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
