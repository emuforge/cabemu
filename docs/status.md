# Status

What works today, and what does not. [Roadmap](../ROADMAP.md) says what comes
next. What games do on cabemu belongs in its compatibility database on
emuforge.org, and never here.

## The console

| Subsystem | State | Notes |
|---|---|---|
| Workspace scaffold and license (`GPL-3.0-or-later`) | done | Initial Milestone 1 commit with provenance policy in `ATTRIBUTION.md` |
| ROM set loader (`cab-rom`) | planned | Split, merged, and non-merged `.zip` sets over `forge-zip` and `CompanionFiles` |
| Multi-CPU scheduler, blitter, rotation, audio mixer (`cab-sched`) | planned | Event-driven catch-up, 0/90/180/270 + TATE, optional low-pass filter |
| Board driver registry (`cab-drivers`) | planned | Modular `ArcadeDriver` trait and Wave 1 board families |
| Core (`cabemu-core`) | planned | Stepped core, flat settings, inputs, DIPs, NVRAM, savestates |

## The app

None of the five applications (`apps/cabemu`, `apps/cabemu-libretro`,
`apps/cabemu-wasm`, `apps/cabemu-dev`, `apps/cabemu-lab`) are built yet in
Milestone 1. Logo assets (`assets/logo/cabemu-{text,icon,mark}.svg` and
`packaging/linux/cabemu.png`) and the Linux desktop entry are in place.

## Commandments not kept yet

[What every core has to have](https://github.com/emuforge/harness/blob/main/guides/commandments.md),
and what is missing here. Take a row out when a test shows that it is kept.

| | Missing |
|---|---|
| 1 to 9 | core infrastructure, board drivers, apps, savestates, and lab sweeps are not built yet |
| 10 | exact pinned MAME release tag and per-file SPDX list in `ATTRIBUTION.md` (to be recorded before any MAME-derived driver code is committed) |

## Known gaps and guesses

- No arcade board hardware is emulated yet in Milestone 1. Subsystem gaps and
  hardware approximations will be listed here and in `docs/hw/` as each board
  family is implemented.
