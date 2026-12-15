# Arcade games

cabemu plays 2D arcade games from `.zip` ROM sets (split, merged, and
non-merged sets, including clones resolved alongside their parent archive).
[Status](status.md) says which hardware families and features are ready today.

## Where it comes from

cabemu combines clean-room `MPL-2.0` shared CPUs, sound chips, and platform
crates from `emuforge/forge` with arcade board drivers, ROM set manifests,
custom ASIC logic, and cartridge decryption audited from post-March-2016
[MAME](https://github.com/mamedev/mame) (`BSD-3-Clause` and `GPL-2.0-or-later`
files only). We thank MAMEdev and its contributors for decades of arcade
hardware preservation and documentation. [Attribution](../ATTRIBUTION.md) lists
all sources and licenses in full.

## What we added

- **Pure-Rust stepped arcade framework:** Deterministic multi-CPU scheduling,
  tilemap and sprite blitting, native 0/90/180/270-degree rotation and TATE
  mode, and multi-chip audio mixing with zero per-frame heap allocations
  ([Architecture](architecture.md)).
- **Unified emuforge front-end targets:** One codebase providing a standalone
  desktop app, a dual-export libretro and `forge-c` v0.2 core with embedded
  brand-free fightstick artwork, a zero-import WebAssembly core, a headless
  developer CLI, and a compatibility sweep lab ([Features](features.md)).
- **Versioned savestates and split-set loading:** Deterministic `forge-state`
  savestates and automatic parent/BIOS `.zip` resolution over `forge-zip` and
  `CompanionFiles` ([Savestates](savestates.md)).
