# Arcade games

cabemu plays 2D arcade games from `.zip` ROM sets (split, merged, and
non-merged sets, including clones resolved alongside their parent archive).
Wave 1 and Wave 2 cover Golden Age classics (Space Invaders, Pac-Man,
Ms. Pac-Man, Galaxian, Galaga, Frogger, Scramble, Donkey Kong, Centipede, and
Williams 1st-Gen boards), Capcom CPS-1, CPS-1.5, CPS-2, Pre-CPS, and Mitchell
boards, SNK Neo Geo MVS, Sega System 1/2, 16A/B, 18, 24, C/C2, E, and Super
Scalers (Hang-On, OutRun, X-Board, Y-Board), and Taito 68000 and Classic
Z80/6809 systems (F2, B, Z, Asuka, Rastan, Darius, Operation Wolf, L, TNZS,
SJ, Arkanoid, Bubble Bobble, and Qix). [Status](status.md) says which hardware
families and features are ready today.

## Where it comes from

cabemu combines clean-room `MPL-2.0` shared CPUs, sound chips, and platform
crates from `emuforge/forge` with arcade board drivers, ROM set manifests,
custom ASIC logic, and cartridge decryption audited from post-March-2016
[MAME](https://github.com/mamedev/mame) (`mame0289`, `BSD-3-Clause`, `CC0-1.0`,
`LGPL-2.1-or-later`, and `GPL-2.0-or-later` files only). We thank MAMEdev and
its contributors for decades of arcade hardware preservation and documentation.
[Attribution](../ATTRIBUTION.md) lists every consulted file and license in full.

## What we added

- **Built-in BIOS and custom-chip replacements:** Neo Geo MVS runs with
  built-in open-source MVS BIOS, SFIX, and SM1 (`forge-ng-bios`), CPS-1.5 and
  CPS-2 QSound boards run with built-in clean-room `forge-qsound` HLE, Galaga
  runs with built-in Namco 06xx/51xx/54xx HLE, and Taito C-Chip boards run with
  built-in C-Chip HLE, so players need no separate `neogeo.zip`, `qsound.zip`,
  `cchip.zip`, or `namco50`-`namco54.zip` archives
  ([The hardware](hw/README.md)).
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
