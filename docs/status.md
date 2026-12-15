# Status

What works today, and what does not. [Roadmap](../ROADMAP.md) says what comes
next. What games do on cabemu belongs in its compatibility database on
emuforge.org, and never here.

## The console

| Subsystem | State | Notes |
|---|---|---|
| Workspace scaffold and license (`GPL-3.0-or-later`) | done | Provenance policy and pinned MAME `mame0289` commit in `ATTRIBUTION.md` |
| ROM set loader (`cab-rom`) | done | Split, merged, and non-merged `.zip` loader over `forge-zip`, CRC-32 + parent/BIOS fallback, byte-swap/interleave helpers, canonical parent ID |
| Multi-CPU scheduler, blitter, rotation, audio mixer (`cab-sched`) | done | Event-driven catch-up scheduler, priority blitter, 0/90/180/270 + TATE transform, stereo mixer and zero-cost-when-off low-pass filter |
| Board driver registry (`cab-drivers`) | done | Modular `ArcadeDriver` trait, registry, and built-in synthetic self-test board (`cabtest` / `cabtest_v`); Wave 1 commercial board families next |
| Core (`cabemu-core`) | done | Pure stepped core, flat settings, 4-player + 6-button + pointer/analog inputs, DIPs, NVRAM/high-score hooks, versioned `forge-state` savestates |

## The app

| Target | State | Notes |
|---|---|---|
| Standalone (`apps/cabemu`) | done | `forge-app` desktop/Android wrapper, 15 flat settings, 4-player 6-button + analog + pointer controls, `CompanionFiles` split-set bridge |
| Dual-export core (`apps/cabemu-libretro`) | done | Exports both `retro_*` and `emuforge_*` (`forge-c` v0.2) with embedded controller SVG, layout TOML, PNG icon, and `identify` |
| WebAssembly (`apps/cabemu-wasm`) | done | Zero-import `wasm32-unknown-unknown` core via `forge-wasm` |
| Developer CLI (`apps/cabemu-dev`) | done | `drivers`, `identify`, `run`, `verify`, `core`, `reload`, and `--features firmware` (`firmware-id` / `--firmware`) |
| Compatibility lab (`apps/cabemu-lab`) | done | `forge-sweep` runner tracking canonical parent sets |
| Logo and controller artwork | done | `assets/logo/cabemu-{text,icon,mark}.svg`, `packaging/linux/cabemu.{png,desktop}`, and `assets/controller/cabemu-{controller.svg,layout.toml}` |

## Commandments not kept yet

[What every core has to have](https://github.com/emuforge/harness/blob/main/guides/commandments.md),
and what is missing here. Take a row out when a test shows that it is kept.

| | Missing |
|---|---|
| 1, 8 | Wave 1 commercial arcade board drivers (Golden Age, CPS-1, Neo Geo MVS) and initial `cabemu-lab` compatibility sweep |
| 9 | optimization pass and `docs/performance.md` baseline once Wave 1 drivers run |

## Known gaps and guesses

- Only the built-in synthetic self-test board (`cabtest` / `cabtest_v`) is
  registered in `cab-drivers` in Wave 0. Wave 1 board families (Golden Age,
  Capcom CPS-1, SNK Neo Geo MVS) plug into `crates/cab-drivers` next with
  their dedicated `docs/hw/` pages.
