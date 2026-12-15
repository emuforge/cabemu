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

## Playing and building targets

- **Standalone:** `cargo run --release -p cabemu -- path/to/game.zip`
- **Dual-export libretro and `forge-c` v0.2:**
  `cargo build --release -p cabemu-libretro`
- **WebAssembly (`wasm32-unknown-unknown`):**
  `../forge/release/build-wasm.sh .`

## Without a window (`cabemu-dev`)

`cabemu-dev` runs games or the built-in synthetic self-test board (`@cabtest`
and vertical `@cabtest_v`) headlessly:

```text
cargo run --release -p cabemu-dev -- drivers
cargo run --release -p cabemu-dev -- catalog
cargo run --release -p cabemu-dev -- catalog --json
cargo run --release -p cabemu-dev -- identify path/to/game.zip
cargo run --release -p cabemu-dev -- run --frames 300 path/to/game.zip
cargo run --release -p cabemu-dev -- run --frames 300 --coin-start --require-audio path/to/game.zip
cargo run --release -p cabemu-dev -- probe path/to/game.zip
cargo run --release -p cabemu-dev -- verify --frames 180 --seed 1 path/to/game.zip
cargo run --release -p cabemu-dev -- core --frames 120 --out /tmp/core.bin path/to/game.zip
cargo run --release -p cabemu-dev -- reload --frames 120 --seed 1 path/to/game.zip
```

Supported flags for `run`, `probe`, `verify`, `core`, and `reload`:
`--frames N`, `--headless` / `--no-video` (not allowed with `probe` or
`--require-audio`), `--seed N`, `--coin-start`, `--require-audio`,
`--rotation auto|0|90|270|180|tate`, `--fast-boot`, `--screenshot PATH.ppm`,
`--wav PATH.wav`, `--state PATH`, `--out FILE`.

`probe` (default `720` frames) runs an idle boot/attract phase, then injects
spaced pulses of `COIN` (in two waves so both fast-booting and slower-POST
boards credit cleanly), `START`, and active gameplay inputs
(`UP`/`DOWN`/`LEFT`/`RIGHT`, `BTN1`, `BTN2`, `BTN3`). It reports both attract
and post-coin/in-game video (`non_black`, phase change, and counterfactual
input response against an idle run from the same state) as well as audio
(`peak`, `rms`, non-zero sample ratio), and exits non-zero if post-coin/in-game
audio is silent (`peak == 0`). Pass `--coin-start` and `--require-audio` to
`run` for the same input schedule and silence gate on a single run.

For boundary-only BIOS/MCU watching on a developer's own hardware dump (per
[the harness's firmware rules](https://github.com/emuforge/harness/blob/main/guides/firmware.md)),
build with the opt-in `firmware` feature (never enabled in published builds):

```text
cargo run --release -p cabemu-dev --features firmware -- firmware-id path/to/dump.bin
cargo run --release -p cabemu-dev --features firmware -- run --firmware path/to/dump.bin path/to/game.zip
```

## The lab (`cabemu-lab`)

`cabemu-lab` wraps `forge-sweep` to run unattended library sweeps and identify
parent ROM sets in `apps/cabemu-lab/games.tsv`. During sweeps it renders both
video and audio, injects spaced `COIN`, `START`, and action-button pulses
outside `forge-sweep`'s control-measurement windows so arcade titles enter
gameplay, and tracks peak audio amplitude per release:

```text
cargo run --release -p cabemu-lab -- identify path/to/game.zip
cargo run --release -p cabemu-lab -- sweep path/to/arcade/roms
cargo run --release -p cabemu-lab -- sweep --require-audio path/to/arcade/roms
cargo run --release -p cabemu-lab -- summary
cargo run --release -p cabemu-lab -- notes
```

`sweep` warns immediately when a running release produces silent audio
(`peak=0`), `summary` reports audible and silent counts, `notes` flags silent
runs for inspection, and `--require-audio` fails the sweep if any targeted
running release is silent. Published batches written by `pack` omit local
audio telemetry and stay compatible with `forge check`.

## This documentation

Documentation lives as Markdown in `docs/`, and emuforge.org builds the site
pages from it. The harness describes
[how documentation is written](https://github.com/emuforge/harness/blob/main/guides/documentation.md),
and `forge-docs check .` (part of `tools/check.sh`) validates every page and
link.
