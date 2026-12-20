# Arcade games

cabemu plays 2D arcade games from `.zip` ROM sets (split, merged, and
non-merged sets, including clones resolved alongside their parent archive).
Waves 1 to 5 cover 562 arcade driver families spanning 2,414 parent games
and 6,811 ROM sets: Golden Age classics and extended 1980s boards (Space
Invaders, Pac-Man, Ms. Pac-Man, Pengo, Galaxian, Galaga, Dig Dug, Xevious,
Frogger, Scramble, Donkey Kong / DK Jr. / DK3 / Mario Bros. / Popeye,
Centipede / Millipede / Warlords, Williams 1st-Gen / Sinistar, Bally Midway
MCR 1/2/3/68k and Astrocade, Phoenix, Crazy Climber, Sega Vic Dual / Zaxxon /
Turbo), Capcom CPS-1, CPS-1.5, CPS-2, Pre-CPS, and Mitchell boards, SNK Neo
Geo MVS and Pre-NeoGeo / SNK68 / Beast Busters, Sega System 1/2, 16A/B, 18,
24, C/C2, E, and Super Scalers (Hang-On, OutRun, X-Board, Y-Board), Taito
68000 and Classic Z80/6809 systems, Cave 1st-Gen 68000, Kaneko 16 / Snow Bros /
EXPRO-02, Toaplan 1 / Toaplan 2 / Raizing / early Toaplan, Video System /
Dooyong / Alpha68k, Namco System 1, System 86, and 6809/Z80 classics, IGS PGM /
IGS011 / Lord of Gun / IQ-Block, Konami 8/16-bit, Bubble System, K052109, and
K056832 4-player systems, Irem M72/M90/M92/M107 and classic Z80/M6803 boards,
Seibu Kaihatsu Raiden / Raiden II / COP and classic 68000/Z80 boards, Data East
DECO16, DEC0/DEC8, Karnov, and DECO Cassette, and mid-90s / classic families
from NMK, Jaleco, Seta, Technos Japan, Tecmo, and Nichibutsu. Wave 4 adds the
late-1990s 32-bit boards: Capcom CPS-3, Kaneko Super Nova, Psikyo SH-2 and
68020, Taito F3, Incredible Technologies 32-bit, Midway Y-, T-, Wolf- and
X-Unit, Exidy 440, Art & Magic, Namco System 2, NA-1 and NB-1, Sega System 32,
Seta SSV and Jaleco MegaSystem 32. Wave 5 adds Gottlieb (Q*bert), Punch-Out!!,
Berzerk, Mr. Do!, Lady Bug, Vanguard and the other SNK 6502 boards, Atari's
vector games (Asteroids, Tempest, Battlezone, Major Havoc, Star Wars) and raster
games (Gauntlet, Marble Madness, Paperboy, Food Fight, Klax, Pit-Fighter,
Primal Rage, T-MEK), Missile Command and Crystal Castles, Sega G80 and
Cinematronics vector games, Pole Position, TX-1, Super Off Road and Top Speed,
Cave CV1000, Seibu SPI, Data East's ARM boards, Metro, Gaelco and ESD, and a long
tail of 1980s and 1990s boards.
[Status](status.md) says which hardware families and features are ready today.

## Where it comes from

cabemu combines clean-room `MPL-2.0` shared CPUs, sound chips, and platform
crates from `emuforge/forge` with arcade board drivers, ROM set manifests,
custom ASIC logic, and cartridge decryption audited from post-March-2016
[MAME](https://github.com/mamedev/mame) (`mame0289`, `BSD-3-Clause`, `CC0-1.0`,
`LGPL-2.1-or-later`, and `GPL-2.0-or-later` files only). We thank MAMEdev and
its contributors for decades of arcade hardware preservation and documentation.
[Attribution](../ATTRIBUTION.md) lists every consulted file and license in full.

## What we added

- **Built-in BIOS and custom-chip replacements:** Neo Geo MVS and IGS PGM run
  with built-in open-source `forge-ng-bios` and `forge-pgm-bios` (with optional
  `neogeo.zip` / `pgm.zip` override), Konami Bubble System and Data East DECO
  Cassette run with clean-room zero-BIOS loader HLE, CPS-1.5 and CPS-2 QSound
  boards run with built-in clean-room `forge-qsound` HLE, Galaga, Dig Dug,
  Xevious, and Bosconian run with built-in Namco 06xx/50xx-54xx HLE, Taito
  C-Chip boards run with built-in C-Chip HLE, and Bally MCR / Astrocade run
  with built-in SSIO and clean-room Votrax SC-01 synthesis, so players need no
  separate `neogeo.zip`, `pgm.zip`, `bubsys.zip`, `decocass.zip`, `qsound.zip`,
  `cchip.zip`, `midssio.zip`, `votrax.zip`, or `namco50`-`namco54.zip` archives
  ([The hardware](hw/README.md)).
- **Atari System 1's motherboard program, written by us:** Marble Madness, Indiana
  Jones and the Temple of Doom, Road Runner, RoadBlasters and Peter Pack Rat run
  without `atarisy1.zip` ([the program](hw/wave5-atari-system1.md)).
- **Sound at the arcade's level:** every board's mix was measured against MAME
  0.289 and brought to it, and Vanguard and Fantasy speak from their own ROMs
  through a synthesizer for the HD38880, whose tables were estimated from the
  games' phrases ([the speech](hw/wave5-mid80s.md#the-speech-of-vanguard-and-fantasy)).
- **Made for a gamepad:** games that aim or turn take the right stick, with fire
  on `R2`; Q*bert's turned stick, T-MEK's two treads and Missile Command's
  trackball are read from a pad, a mouse or a finger, and cabinets with several
  monitors show all of them ([Using cabemu](using.md)).
- **Pure-Rust stepped arcade framework:** Deterministic multi-CPU scheduling,
  native 0/90/180/270-degree rotation and TATE mode, split/merged/non-merged
  CRC-first `.zip` loading over `forge-zip` and `CompanionFiles`, and
  multi-chip audio mixing with an optional zero-cost-when-off arcade low-pass
  filter ([Architecture](architecture.md)).
- **Unified emuforge front-end targets:** One codebase providing a standalone
  desktop app, a dual-export libretro and `forge-c` v0.2 core with embedded
  brand-free fightstick artwork, a zero-import WebAssembly core, a headless
  developer CLI, and a compatibility sweep lab ([Features](features.md)).
- **Versioned savestates:** Deterministic `forge-state` savestates across all
  registered board drivers ([Savestates](savestates.md)).
