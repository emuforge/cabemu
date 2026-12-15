# How it was made

How cabemu was designed, built, and verified by owners working with AI agents.
See [Attribution](../ATTRIBUTION.md) for license and provenance details.

## What the person decided, and what agents did

| Decided by the owner | Done by agents |
|---|---|
| `GPL-3.0-or-later` license for `cabemu` and `MPL-2.0` clean-room policy for shared chips in `emuforge/forge` | Workspace scaffold, core crates (`cab-rom`, `cab-sched`, `cab-drivers`, `cabemu-core`), and shared chip implementations |
| Audited post-March-2016 MAME reference policy (zero FBNeo, MAME 2003/2010, or Raine) | Per-file MAME SPDX license audit and board driver porting |
| Strict 2D arcade scope (1978 Golden Age through late-1990s 2D boards, zero 3D) | ROM manifest indexing and per-family board drivers |
| Flat core settings list (rotation/TATE, service input, region, DIPs, NVRAM, analog sensitivity, low-pass, high scores, fast boot) plus `forge-extra-speed` and `forge-extra-autofire` | Integration across standalone, libretro + `forge-c` v0.2, WebAssembly, `-dev`, and `-lab` |
| Compatibility DB tracks parent sets while runtime loads all splits/clones/revisions | Compatibility database configuration and lab tooling |
| Logo artwork (`cabemu-text.svg`, `cabemu-icon.svg`, `cabemu-mark.svg`) | PNG icon generation, brand-free fightstick controller SVG/layout, and packaging |

## How it was built, in order

1. **Wave 0 (shared chips and scaffold):** Lift `MPL-2.0` shared chips into
   `emuforge/forge`, home-cook Wave 1 standard chips (`forge-i8080`,
   `forge-ym2151`, `forge-oki6295`, `forge-ym2203`), audit MAME SPDX headers,
   commit Milestone 1 scaffold and documentation, build core workspace crates
   (`cab-rom`, `cab-sched`, `cab-drivers`, `cabemu-core`), and wire all five
   apps with controller artwork.
2. **Wave 1 (first playable families):** Golden Age classics, Capcom CPS-1, and
   SNK Neo Geo MVS with built-in open-source BIOS and audited encrypted
   cartridge ciphers.

## Verification methods

- Unit tests across every crate (ROM loading, byte-swapping/interleaving,
  scheduler determinism, blitter/rotation, audio filtering, savestate layout
  probes).
- `tools/check.sh` (`cargo fmt --check`, `cargo clippy -D warnings`,
  `cargo test`, `cargo deny check`, `forge-docs check .`).
- `forge-libretro-check` and `wasm32-unknown-unknown` build verification.
- `cabemu-dev` determinism (`verify`, `core`, `reload`) checks and `cabemu-lab`
  compatibility sweeps on the owner's ROM library.

## What this can and cannot show

- The owner has no physical arcade PCBs or EPROM programmers; verification rests
  on CPU single-step tests, hardware self-test ROMs, deterministic savestate
  roundtrips, closed-box visual/audio reference comparisons, and playtesting.
- CI runs no copyrighted commercial ROMs. Per-game outcomes live strictly in the
  compatibility database, never in repository documentation.
