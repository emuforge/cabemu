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

The five applications (`apps/cabemu`, `apps/cabemu-libretro`,
`apps/cabemu-wasm`, `apps/cabemu-dev`, `apps/cabemu-lab`) and controller
artwork are scheduled for Milestone 3 next. Logo assets
(`assets/logo/cabemu-{text,icon,mark}.svg` and `packaging/linux/cabemu.png`)
and the Linux desktop entry are in place.

## Commandments not kept yet

[What every core has to have](https://github.com/emuforge/harness/blob/main/guides/commandments.md),
and what is missing here. Take a row out when a test shows that it is kept.

| | Missing |
|---|---|
| 1 to 8 | standalone app, libretro + `forge-c` v0.2 dual export, WebAssembly build, `-dev` CLI, `-lab` sweeps, and Wave 1 commercial board drivers |
| 9 | no optimization pass or `docs/performance.md` baseline yet |

## Known gaps and guesses

- Only the built-in synthetic self-test board (`cabtest` / `cabtest_v`) is
  registered in `cab-drivers` so far. Wave 1 board families (Golden Age,
  Capcom CPS-1, SNK Neo Geo MVS) plug into `crates/cab-drivers` next with
  their dedicated `docs/hw/` pages.
