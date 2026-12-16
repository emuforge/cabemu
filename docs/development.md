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
`--require-audio`), `--seed N`, `--coin-start`, `--inputs-json PATH`,
`--require-audio`, `--rotation auto|0|90|270|180|tate`, `--fast-boot`,
`--screenshot PATH.ppm`, `--screenshot-dir DIR`, `--checkpoints F1,F2,...`,
`--wav PATH.wav`, `--state PATH`, `--out FILE`.

`probe` (default `720` frames) runs an idle boot/attract phase, then injects
spaced pulses of `COIN` (in two waves so both fast-booting and slower-POST
boards credit cleanly), `START`, and active gameplay inputs
(`UP`/`DOWN`/`LEFT`/`RIGHT`, `BTN1`, `BTN2`, `BTN3`), or an explicit button
schedule from `--inputs-json PATH`. It reports both attract and post-coin/in-game
video (`non_black`, phase change, and counterfactual input response against an
idle run from the same state) as well as detailed audio health telemetry
(`peak`, `rms`, `ac_rms`, `dc_offset`, `clip_count`, `clip_ratio`, `lr_ratio`,
`zcr_hz`, `onset_frame`, `onset_delay_frames`, and deterministic `flags` such as
`silent`, `high_dc`, `clipping`, `stuck_idle_noise`, `dead_channel`,
`delayed_audio`, `no_input_delta`, and `low_video`). It exits non-zero if
post-coin/in-game audio is silent (`peak == 0`). Pass `--screenshot-dir DIR`
(optionally with `--checkpoints F1,F2,...`) and `--wav PATH.wav` to capture
matched frames and audio during `run` or `probe`. Pass `--coin-start` and
`--require-audio` to `run` for the same input schedule and silence gate on a
single run.

## Two-tier audio/video QA (`tools/mame_audit.py`)

`tools/mame_audit.py` is a Python 3 tool (stdlib only, except `parity`, which needs numpy and Pillow) for automated audio and
video regression hunting against closed-box `/usr/games/mame` reference runs:

```text
# Tier 1: fast family sweep across one parent per board family (no MAME needed)
python3 tools/mame_audit.py smoke --rom-dir /path/to/roms --out /tmp/smoke --shots /tmp/smoke/shots
python3 tools/mame_audit.py smoke --rom-dir /path/to/roms --games pacman,sf2ce,tmnt2 --out /tmp/smoke

# Tier 2: deep closed-box MAME reference diff (WAV + matched screenshots + diff heatmaps)
python3 tools/mame_audit.py deep --rom-dir /path/to/roms --out /tmp/deep tmnt2 sf2ce

# Tier 2 with a pinned local MAME 0.289 binary or Docker container (strict version gate)
python3 tools/mame_audit.py deep --mame-bin /path/to/mame0289 --strict-mame-version \
  --rom-dir /path/to/roms --out /tmp/deep tmnt2
docker build -f tools/mame-ref.Dockerfile -t cabemu-mame-ref:0.289 tools/
python3 tools/mame_audit.py deep --mame-docker cabemu-mame-ref:0.289 --strict-mame-version \
  --rom-dir /path/to/roms --out /tmp/deep tmnt2

# Parity: frame-by-frame comparison with MAME 0.289 from power on (needs numpy and Pillow)
python3 tools/mame_audit.py parity --mame-docker cabemu-mame-ref:0.289 \
  --rom-dir /path/to/roms --out /path/to/parity --jobs 16 --games-file games.txt

# Pure-Python DSP and image codec unit tests (no ROMs required)
python3 tools/mame_audit.py self-test
```

- **Tier 1 (`smoke`)** queries `cabemu-dev catalog --json`, runs `cabemu-dev probe --frames 900 --fast-boot` in parallel across board families, and writes ranked `smoke_report.json` and `smoke_report.tsv` tables listing every flagged title (`silent`, `high_dc`, `clipping`, `stuck_idle_noise`, `dead_channel`, `delayed_audio`, `no_input_delta`, `low_video`).
- **Tier 2 (`deep`)** drives both `cabemu-dev` and closed-box MAME (via a generated `-autoboot_script` Lua driver with `-video none -sound none -wavwrite`) through the same `COIN`, `START`, and active gameplay movement/action schedule. It checks `<mame> -version` against `EXPECTED_MAME_VERSION` (`0.289`, matching `cabemu`'s audited ROM baseline, overridable via `--expected-mame-version`) and records `mame_version`, `expected_mame_version`, `mame_version_match`, `mame_runner` (`local` or `docker`), and `cabemu_commit` in every `report.json` and `report.md`. Local dev runs default to `$CABEMU_MAME_BIN` or `/usr/games/mame` and emit a `mame_version_mismatch` notice if the host MAME version differs; pass `--mame-docker IMAGE` (or `$CABEMU_MAME_DOCKER`, built from `tools/mame-ref.Dockerfile`, running with `--network=none`, `:ro` ROM mount, and `:rw` temporary workdir) and `--strict-mame-version` for reproducible `0.289` runs. It saves `cabemu.wav`, `mame.wav`, matched checkpoint PNGs, 3-panel side-by-side + diff-heatmap PNGs (`compare_*.png`), and structured `report.json` / `report.md` diagnostics comparing idle/in-game RMS, DC offset, clipping, L/R balance, post-coin onset latency delta, octave-band spectrum, spectral centroid, ZCR, envelope modulation tempo, and aligned video MAE/histogram/orientation/color-swap checks.

- **Parity (`parity`)** is how cabemu is measured against MAME. Both start from
  power on with the normal boot (no `--fast-boot`); MAME first boots once,
  untouched, so that it starts with the NVRAM that a first boot writes (a
  Williams board's factory settings, a Neo Geo's backup RAM), as cabemu does.
  Both run 1,800 frames untouched
  (attract mode), then 1,800 frames of coin, start and play. MAME's picture is
  taken every 30 frames and cabemu's every 5. The pictures are lined up by
  scaling a dimension that is a whole multiple of the other (Galaxian's
  3x-wide screen) and by cropping a small difference (Space Invaders' 260 lines
  against 256); then each pair is compared for shape (pixels lit in one picture
  only) and colour (lit pixels whose colour differs). When cabemu's attract mode
  runs ahead of MAME's, as on boards where our own BIOS skips the RAM check,
  the offset is found to the frame and cabemu runs again with its inputs moved
  by it; MAME's frames from before cabemu's start are not counted. Each game
  gets a verdict (`EXACT`, `SAME`, `PLAY_DIFFERS`, `PARTLY`, `DIFFERENT`,
  `BLANK`, with `+COLOUR` and `+AUDIO` when those differ), shares of matching
  frames, the first frame that differs and one picture pair of it, in
  `parity.tsv`, `parity.json` and a folder for each game. MAME's version must be
  0.289.

- **Sync (`sync`)** compares the game's RAM with MAME's, frame by frame, and is
  the first test to run on a board. Both run from power on: once untouched, to
  find where cabemu's RAM sits in MAME's address space (as a whole, or page by
  page when the board's buffer is larger or in pieces) and the sync point, the
  first frame after cold boot from which the two stay equal; then with coin,
  start and play, given at the same frames counted from that point. Each game
  gets `LOCKSTEP` (equal to the end), `CONTAINED` (a few bytes differ and never
  spread), `ATTRACT_DIVERGES` or `PLAY_DIVERGES` (with the first frame, the bytes
  and their recent values, and the frame where differences spread), `NO_SYNC` (the
  closest frame and what differs) or `NOT_FOUND`. One-frame differences that come
  back are counted as blips. `tools/sync-mask.tsv` leaves out bytes that no correct
  emulator can match because MAME's own scheduling decides them (Donkey Kong's
  random numbers). All Phase 1 games take about 3 minutes with 16 jobs.

```text
python3 tools/mame_audit.py sync --mame-docker cabemu-mame-ref:0.289 \
  --rom-dir /path/to/roms --out /path/to/sync --jobs 16 --games-file games.txt
```

- **Instruction traces** find the cause once `sync` has found the frame. A board
  that runs its Z80 through `cab_drivers::trace::run_z80` writes one line before
  each instruction (`PC AF BC DE HL IX IY SP cycles`, interrupt entries marked
  `int`, halted steps left out):

```text
cabemu-dev probe --frames 120 --inputs-json none.json --ram-dump ram.bin \
  --trace cabemu.tr --trace-frames 40-60 game.zip
```

  MAME writes the same layout from its debugger (`-debug -debugger none`, and a
  Lua script that runs `trace FILE,maincpu,noloop,{tracelog "%04X %02X%02X %04X
  %04X %04X %04X %04X %04X %d ",pc,a,f,bc,de,hl,ix,iy,sp,totalcycles}`), and the
  first line that differs in address, registers or cycles is the cause.
  `--ram-dump PATH` writes the board's work RAM after every frame.

Neo Geo is left out of cabemu's lab and parity sweeps. Its core is ngemu's,
which is measured and published there; cabemu adds only the encrypted
cartridge boards that some titles need, and those are checked by playing them.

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
(`peak=0`), `summary` reports audible and silent counts, `notes` records
deterministic audio health metrics (`audio_dc`, `audio_clip_ratio`,
`audio_idle_rms`, `audio_ingame_rms`, `audio_lr_ratio`, and `audio_flags`) and
flags anomalous runs for inspection, and `--require-audio` fails the sweep if
any targeted running release is silent. Published batches written by `pack`
omit local audio telemetry and stay compatible with `forge check`.


`apps/cabemu-lab/not-listed.tsv` lists the parent sets that the emulator runs
but that no lab sweeps and no database lists: games that are, or could be,
pornographic. Keep each of them out of `games.tsv` and out of
`cabemu-compatibility/titles.json`.

## This documentation

Documentation lives as Markdown in `docs/`, and emuforge.org builds the site
pages from it. The harness describes
[how documentation is written](https://github.com/emuforge/harness/blob/main/guides/documentation.md),
and `forge-docs check .` (part of `tools/check.sh`) validates every page and
link.
