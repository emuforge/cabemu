# How it was made

How cabemu was designed, built, and verified by owners working with AI agents.
See [Attribution](../ATTRIBUTION.md) for license and provenance details.

## What the person decided, and what agents did

| Decided by the owner | Done by agents |
|---|---|
| `GPL-3.0-or-later` license for `cabemu` and `MPL-2.0` clean-room policy for shared chips in `emuforge/forge` | Lifted 5 `MPL-2.0` crates and home-cooked 4 clean-room chips (`forge-i8080`, `forge-ym2151`, `forge-oki6295`, `forge-ym2203`) in `emuforge/forge` |
| Audited post-March-2016 MAME reference policy (zero FBNeo, MAME 2003/2010, or Raine) | Audited 148+ MAME `mame0289` SPDX headers (`BSD-3-Clause` / `CC0-1.0`) and ported Wave 1 board drivers and ROM manifests |
| Strict 2D arcade scope (1978 Golden Age through late-1990s 2D boards, zero 3D) | Implemented 11 Wave 1 arcade board drivers across 4 family modules with dedicated `docs/hw/*.md` pages |
| Flat core settings list (rotation/TATE, service input, region, DIPs, NVRAM, analog sensitivity, low-pass, high scores, fast boot) plus `forge-extra-speed` and `forge-extra-autofire` | Built `cab-rom`, `cab-sched`, `cab-drivers`, `cabemu-core`, and all 5 apps (`cabemu`, `cabemu-libretro`, `cabemu-wasm`, `cabemu-dev`, `cabemu-lab`) |
| Compatibility DB tracks parent sets while runtime loads all splits, clones, and revisions | Generated `apps/cabemu-lab/games.tsv` and `cabemu-compatibility/titles.json` for all 213 Wave 1 parent sets |
| Logo artwork (`cabemu-text.svg`, `cabemu-icon.svg`, `cabemu-mark.svg`) | Rendered 256x256 PNG icon, authored brand-free 6-button fightstick SVG and layout TOML, and wired packaging |

## How it was built, in order

1. **Wave 0 (shared chips and scaffold):** Lifted `forge-m68000`, `forge-m6809`,
   `forge-ym2610`, `forge-ng-video`, and `forge-ng-bios` into `emuforge/forge`;
   home-cooked `forge-i8080` (verified on CP/M 8080 diagnostics), `forge-ym2151`,
   `forge-oki6295`, and `forge-ym2203`; pinned and SPDX-audited MAME `mame0289`;
   scaffolded `cabemu` in three milestone commits (scaffold/docs, core crates,
   controller artwork and 5 apps).
2. **Wave 1 (first playable 2D families):** Implemented and committed each
   board family in its own milestone commit alongside its `docs/hw/` pages:
   Golden Age Z80/8080 (`mw8080bw`, `pacman`, `galaxian`, `galaga` with Namco
   06xx/51xx/54xx HLE, `frogger`, `scramble`), Classic mixed-CPU (`dkong`,
   `centiped`, `williams` with M6808 sound CPU), Capcom CPS-1 / CPS-1.5 (with
   Kabuki Z80 decryption and built-in QSound HLE), and SNK Neo Geo MVS (with
   built-in `forge-ng-bios` and audited encrypted cartridge ciphers).

## Verification methods

- Unit tests across every crate (ROM CRC/split loading, byte-swapping,
  scheduler timing, blitter/rotation, audio filtering, per-family hardware
  subsystems, and savestate roundtrip/layout probes).
- `tools/check.sh` (`cargo fmt --check`, `cargo clippy -D warnings`,
  `cargo test`, `cargo deny check`, `forge-docs check .`).
- `forge-libretro-check` (`retro_*` + `emuforge_*` v0.2 symbol and reload
  verification) and zero-import `wasm32-unknown-unknown` `+simd128` build check.
- `cabemu-dev` determinism (`verify`), savestate roundtrip (`reload`), and
  visual/audio inspection on the owner's read-only arcade ROM library, plus
  `cabemu-lab` sweeps.

## What this can and cannot show

- The owner has no physical arcade PCBs or EPROM programmers; verification rests
  on CPU diagnostic tests, board self-test routines, deterministic savestate
  roundtrips, visual/audio inspection, and playtesting.
- CI runs no copyrighted commercial ROMs. Per-game outcomes live strictly in the
  compatibility database, never in repository documentation.
