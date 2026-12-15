# Development

You need the Rust toolchain named in `rust-toolchain.toml`.

```text
cargo build --release
cargo test --workspace
tools/check.sh          # everything CI runs; run before every push
tools/check.sh clippy   # run one check: format, clippy, tests, licenses, or markdown
```

`tools/check.sh` also needs two installed tools:

```text
cargo install --locked cargo-deny
cargo install --locked --git https://github.com/emuforge/forge forge-docs
```

## Workspace layout

As Milestone 2 and Milestone 3 land, the workspace is organized into:

- `crates/cab-rom`: ROM set manifests, split/merged/non-merged `.zip` loading,
  byte-swap/interleave helpers, and canonical set identification.
- `crates/cab-sched`: deterministic multi-CPU scheduler, tilemap/sprite/palette
  blitter, rotation and TATE transform, and multi-chip audio mixer.
- `crates/cab-drivers`: modular `ArcadeDriver` trait and per-family board
  drivers.
- `crates/cabemu-core`: stepped core, settings, inputs, NVRAM/high-score
  persistence, and `forge-state` savestates.
- `apps/*`: standalone app, dual-export libretro + `forge-c` v0.2 library,
  WebAssembly core, headless developer CLI (`cabemu-dev`), and compatibility lab
  (`cabemu-lab`).

## This documentation

Documentation lives as Markdown in `docs/`, and emuforge.org builds the site
pages from it. The harness describes
[how documentation is written](https://github.com/emuforge/harness/blob/main/guides/documentation.md),
and `forge-docs check .` (part of `tools/check.sh`) validates every page and
link.
