# Development

You need the Rust toolchain named in `rust-toolchain.toml`.

```text
cargo build --release
cargo test --workspace
tools/check.sh          # everything CI runs; run before every push
tools/check.sh clippy   # run one check: format, clippy, tests, bins, licenses, or markdown
```

`tools/check.sh` also needs two installed tools:

```text
cargo install --locked cargo-deny
cargo install --locked --git https://github.com/emuforge/forge forge-docs
```

## Building while working on a fix

`cargo build --release` is the standard build: what is published, measured and handed
out. It builds every CPU core once for each board's bus, inlined, which is fast to run and
slower to build: about a minute after a change to one driver. While fixing, build the
developer program this way instead:

```text
cargo build --profile dev-fast -p cabemu-dev --features dyn-bus
./target/dev-fast/cabemu-dev ...
```

`dev-fast` builds without link-time optimization and with incremental compilation, and
`dyn-bus` (forge's development switch) runs each CPU core on `&mut dyn Bus`, built once for
all boards. Each hardware family is a crate of its own, so a change to one driver rebuilds
only its family, in about two seconds. Games give the
same results as in the standard build (`cabemu-dev core` writes the same hash for each
frame), about a quarter slower. The lab refuses to run when built with `dyn-bus`, and no
such build is published. Run clippy and the standard build at the end of a piece of work.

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
cargo run --release -p cabemu-dev -- identify path/to/disk.chd
cargo run --release -p cabemu-dev -- disk path/to/hard-disk.chd
cargo run --release -p cabemu-dev -- run --frames 300 path/to/game.zip
cargo run --release -p cabemu-dev -- run --frames 300 --coin-start --require-audio path/to/game.zip
cargo run --release -p cabemu-dev -- probe path/to/game.zip
cargo run --release -p cabemu-dev -- verify --frames 180 --seed 1 path/to/game.zip
cargo run --release -p cabemu-dev -- core --frames 120 --out /tmp/core.bin path/to/game.zip
cargo run --release -p cabemu-dev -- reload --frames 120 --seed 1 path/to/game.zip
cargo run --release -p cabemu-dev -- hints path/to/game.zip
```

`hints` prints the controls that the menu's How to play page shows for the game.

Supported flags for `run`, `probe`, `verify`, `core`, and `reload`:
`--frames N`, `--headless` / `--no-video` (not allowed with `probe` or
`--require-audio`), `--seed N`, `--coin-start`, `--inputs-json PATH`,
`--require-audio`, `--rotation auto|0|90|270|180|tate`, `--fast-boot`, `--crosshair`,
`--png`, `--screenshot PATH.ppm|PATH.png`, `--screenshot-dir DIR`, `--checkpoints F1,F2,...`,
`--wav PATH.wav`, `--state PATH`, `--out FILE`.

`--cpu fast|interp|plain` chooses how a board's main processor runs, for comparisons and
measurements: `fast` (the default, as players get) is the fastest exact path the host has,
`interp` the interpreter with its idle-loop skip (what WebAssembly runs), and `plain` the
interpreter running every instruction. All three give the same frames, sound and memory;
a hash that differs between them is a fault. Today the SH-2 boards (CPS-3, Psikyo SH-2 and
PS4, Kaneko SuperNova) honour it; other boards run as they always do. `reload --cpu A
--cpu-b B` saves a state in mode `A` and loads it into a console running in mode `B`,
then checks that both go on alike.

The input script of `--inputs-json PATH` is a JSON array of spans, each held from frame
`start` up to (not including) `end`: `{"start": 600, "end": 640, "player": 2, "buttons":
["btn1", "r2"], "axes": [32767, 0, 0, 0], "pointer": [0.5, 0.25], "click": "left"}`. Only
`start` and `end` are required; `player` counts from 1, `axes` are `[left_x, left_y,
right_x, right_y]` with up above zero, and `pointer` is the mouse across and down the picture
(`0.0..=1.0`). With `--coin-start`, `run` adds the script to its coin and start schedule.
`rom-find A.zip REGION B.zip REGION [--min N]` prints the runs of at least `N` bytes (default 32)
of one set's region that also appear in another's, as offsets and lengths only: for finding a
board's data in a set's own files. Input scripts also take `btn4` to `btn6`.
`loadcheck [--quick] [--jobs N] [--only NAME,...] DIR` identifies and loads every `.zip` in a folder as
the app does, without running a frame, and prints one tab-separated line per zip (board,
outcome, set, detail) and the totals. A zip counts as a set of a supported board when its
name is a set's or a revision's, or when it holds at least half of one set's required ROMs by
CRC-32 and size; the others are `other`. Outcomes are `loaded`, `warned` (loaded with a
near-miss dump), `failed` (with the reason) and `unidentified`. Zips holding no ROM of a
supported set are only listed, never read whole. `--quick` reads only the archives' directories (no
ROM is decompressed and no board made) and is the check to use while working; the full one also
finds missing disks and boards that do not start. `identify --all ZIP` prints every set a
zip may be loaded as, in the order they are tried, with where its ROMs are and what is missing.
`mame-listed --out crates/cab-drivers/src/mame_listed.rs MAME/src/mame` writes the tables of
revisions and CRC-32s again from a copy of MAME's source (then `cargo fmt`). It adds a clone
that MAME lists for a supported game when a supported set has the same ROM layout, machine and
initialisation in MAME, and prints how many it left out and why.
`run` prints each light gun's aim at the end (`gun1: x=0.500 y=0.500`). The light-gun sight
is left out of the pictures and hashes of the developer commands unless `--crosshair` is
given; `--png` writes the checkpoint pictures of `--screenshot-dir` as PNG.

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

### Disks

`identify` on a set's `.zip` also prints a line for each disk the set lists: its drive, file and
SHA-1, and where it was found (`found=jojo/cap-jjk-3.chd ok`), that it has another SHA-1
(`WRONG`), or that it is `MISSING` and where it is looked for. `identify` on a `.chd` prints its
header (kind, SHA-1, raw SHA-1, size, unit and hunk bytes), a hard disk's geometry or a CD's
tracks, and which sets list it.

`disk` reads a hard disk's CHD through `forge-ata`'s drive as a board does: IDENTIFY DEVICE, then
READ MULTIPLE over the whole disk (or `--sectors N`), each block checked against the CHD read
directly. When the whole disk was read, the SHA-1 of what came through the drive is compared with
the CHD header's raw SHA-1:

```text
cargo run --release -p cabemu-dev -- identify path/to/kokoroj2.zip
cargo run --release -p cabemu-dev -- identify path/to/kinst/kinst.chd
cargo run --release -p cabemu-dev -- disk path/to/kinst/kinst.chd
cargo run --release -p cabemu-dev -- disk --sectors 100000 path/to/area51/area51.chd
```

`run`, `probe`, `reload`, `reference` and the lab load a set's disks the way the app does, from
the folders next to its `.zip` ([Using](using.md#disks-chds)).

## Comparing with MAME (`cabemu-dev reference`)

MAME 0.289 is the reference cabemu is measured against. It runs in Docker, built
once from `tools/mame-ref.Dockerfile` (the full `mame` binary at tag `mame0289`):

```text
docker build -f tools/mame-ref.Dockerfile -t cabemu-mame-ref:0.289 tools/
```

`cabemu-dev reference sweep` compares each game with it, from power on, in one
pass: RAM frame by frame, pictures and sound. Working files go under
`--work-dir`, which is best a ramdisk (a 64 KiB board writes about 235 MB of RAM
a minute there), and are removed after each game.

```text
cabemu-dev reference sweep --mame-docker cabemu-mame-ref:0.289 \
  --rom-dir /path/to/roms --out /path/to/results --work-dir /path/to/ramdisk \
  --jobs 16 --games-file games.txt
cabemu-dev reference report --out /path/to/results
```

For each game, MAME boots once untouched (so it starts with the NVRAM a first
boot writes, such as a Williams board's factory settings), then runs 1,800
frames untouched and 1,800 frames of coin, start and play, keeping its RAM after
every frame, its screen's raw pixels every 30 frames and its sound. cabemu runs
in the same process, untouched and then with the same inputs, and is compared
as it goes:

- **RAM:** where cabemu's work RAM sits in MAME's address space (as a whole,
  equal at some frame or 90% equal near the same frame, or page by page when
  the board's buffer is larger or in pieces), the sync point
  (the first frame after cold boot from which the two stay equal), and, with
  inputs given at the same frames counted from that point, the first frame
  from which they part. `LOCKSTEP` is equal to the end; `CONTAINED` differs in
  a few bytes that never spread (registers saved before they were set);
  `ATTRACT_DIVERGES` and `PLAY_DIVERGES` give the frame, the bytes with their
  recent values and the frame where the difference spreads; `NO_SYNC` gives the
  frame where most bytes agree and what differs there. A difference that is
  gone again within 8 frames is counted as a blip.
- **Pictures:** each of MAME's pictures against cabemu's at the same frame
  (moved by the sync's offset), lined up by scaling a dimension that is a whole
  multiple of the other (MAME draws Galaxian 3x wide) and cropping a small
  difference. A frame is the same (0.1% of pixels or fewer differ), near (2%),
  a palette difference (one consistent colour mapping explains 90% of what
  differs) or different. Games get `EXACT`, `SAME`, `CLOSE`, `PARTLY`,
  `DIFFERENT` or `BLANK`, and up to six differing pairs as JPEG.
- **Sound:** `whole` takes the same windows of both recordings over all of attract mode and all of
  play, below 8 kHz (from there on MAME's resampler takes treble away that its chips make): a level
  for each, their ratio, each octave's difference in dB, and the mean difference of the third octaves, each counted
  by its amplitude in MAME, with (`off_db`) and without (`tone_db`) the level. The sweep prints the ratio and `off_db` of play. Where the RAM is
  in step, 0.1 dB means something; where the games part, they play other sounds. DC offset, clipping, balance and onset
  after the coin are there too, with symptoms such as `AUDIO_SILENT`, `AUDIO_TONE` or `AUDIO_LEVEL_LOW`.
  The spectrum in `cabemu`, `mame` and `diff` is an older one, from 24 short windows that each emulator picks for
  itself: it is kept for old reports, and moves by a tenth when nothing has changed. With `--wavs`, the sweep keeps both
  sounds, as `cabemu.wav` and `mame.wav` in the game's folder, for comparing single effects.

A chip's gain in a board's mix is MAME's route times the chip's own scale: `cab_sched::levels` has
the scales, each measured once against MAME, and `route(gain, scale)`. A board whose sum can be
louder than 16 bits before its gain keeps its samples at half size (`half`) and mixes them at
`DOUBLE`.

MAME runs one processor until its next timer ends, and then the others: where two talk to each
other, one may wait milliseconds for an answer that the hardware gives in microseconds, and the
game starts later. With `--mame-slice 20` they take turns at least every 20 microseconds (MAME is
slower then). Use it when a game with more than one processor drifts from MAME in time.

A clone that only its parent's merged archive holds is compared with `--cab-roms DIR`, where
`DIR/GAME.zip` is a link to that archive: cabemu chooses the set by the file's name, and MAME finds
it in `--rom-dir` by itself.

Each game runs in a child process; one whose cabemu part takes longer than 3
minutes is stopped and reported as `TIMEOUT` (a hang in cabemu). cabemu is given
only the buttons MAME finds on the game.

**MAME's runs are cached.** MAME's output for a game does not change while what
goes into it stays the same, so `sweep`, `watch`, `shot` and `trace` keep each run
of MAME and use it again: a game swept again runs only cabemu. An entry is kept
under a key made of the Docker image's ID (or the SHA-256 of the `--mame`
binary), the SHA-256 of every ROM file MAME may load for the game (its zip, its
parents and BIOS, and its devices' ROMs, as MAME's `-listxml` names them), and
every argument and generated Lua script of each start of MAME (so the frame
counts, the input schedule, `start.tsv`'s rule and any change to `mame.lua` are
in it). A change to any of them misses. A game MAME cannot run is kept too, and
runs again when its key changes; a run stopped from outside, crashed, or whose
script could not write its files is never kept. `watch` uses a sweep's entry of
the game when there is one, as both runs are the same until the first input.

The cache is `--mame-cache DIR`, else `CABEMU_MAME_CACHE`, else
`~/emuforge/work/cabemu/mame-cache`; `--mame-cache off` leaves it alone and
`--refresh-mame-cache` runs MAME again and replaces what is kept. Entries are
`DIR/GAME/run-HASH` (or `trace-HASH`), written whole and renamed into place, so
many sweeps may share the folder at once. RAM is kept as each frame XORed with
the one before, sound as differences of samples, everything through zstd: 2 to 8
MB a game, mostly its pictures and sound whatever the size of its RAM (about 4 GB
for 1,430 games). `cabemu-dev reference cache --prune DAYS` removes entries not
used in DAYS days. Each report says `mame_cache`: `hit`, `miss`, `refresh` or
`off`, and the sweep prints it on each game's line and the totals at the end.

Each game's folder has `report.json`; the results folder has `reference.json`,
`reference.tsv` and `families.tsv`. Each game's `visible` column in
`reference.tsv` says what a player would see wrong, worst first: `hang`, `blank`,
`garbled` (pictures `DIFFERENT`), `partly-garbled` (`PARTLY`), `rotated`,
`colours`, `silent` or `sound` (pitch, tempo, level and the like), joined by
`+`; `ok` when nothing, `unknown` when MAME gave nothing to compare with.
`no-input` comes from cabemu's own input check (`reference smoke` runs it alone): from the NVRAM
a first boot wrote, it compares an idle branch with coin and start (30 frames apart, as in the
comparison) by the picture, then probes directions and buttons; while nothing reacts it waits
300 frames more, with one Start press for setup screens, up to 2,400 frames, so a board still in
its power-on tests is not reported as having dead inputs. `boot_wait_frames` in its report says
how long it waited.
`families.tsv` ranks the families by that first (`visible_score`: blank 5, hang
4, garbled 3, partly garbled and silent 2, sound and colours 1 a game), then by
the older `score`, which counts games not in step with MAME's RAM too.
`cabemu-dev reference report --out DIR` writes both again from the reports.
`apps/cabemu-dev/src/reference/mask.tsv` leaves out bytes that no correct
emulator can match because MAME's own scheduling decides them (Donkey Kong's
random numbers). A game that MAME cannot run (a chip's ROM missing from the
library) is listed as not compared; its pictures are looked at instead.
`apps/cabemu-dev/src/reference/start.tsv` lists boards whose MAME run is compared
from a later frame than power on: the first frame after the main CPU's PC is below
an address, or after at most so many frames. The DECO Cassette's BIOS loads the tape
for up to two and a half minutes before it starts the game, where cabemu's loader
starts it at once; MAME's sound before that frame is left out too.
`apps/cabemu-dev/src/reference/dips.tsv` lists games that cabemu starts with other DIP switches than MAME (for
more players, say), with MAME's, which the comparison sets.
`apps/cabemu-dev/src/reference/warm.tsv` lists boards whose first boot in MAME is a long one, with the
frames that the warm-up boot runs for them: a Seibu SPI board programs its sound flash then.

**What is compared.** MAME's RAM is read through each range's memory share, so a board
whose mapper moves RAM at run time (Sega's 315-5195) is read where the game uses it. The
bytes around the main CPU's stack (from its stack pointers each frame) are left out: what
lies there depends on where the CPU was when the frame was sampled. cabemu's RAM is placed
in MAME's from attract mode, where neither run has inputs. A board exposes its work RAM as
bytes in address order (`system_ram`) or, for a 16-bit board that keeps it as words,
`system_ram_words`, read high byte first. A game without either is `NO_RAM`; one whose RAM
is not found in MAME's is `NOT_FOUND`, usually a board exposing a larger or different block
than the RAM MAME lists (`sync.mame_ram` in its report gives MAME's ranges and shares).

**Watching a game.** `cabemu-dev reference watch ... GAME` runs both from power on with
nothing pressed and prints, each frame where it changes, how many RAM bytes differ and the
first of them; with addresses after GAME it prints both values of each instead.

**Pictures.** `cabemu-dev reference shot ... GAME FRAME...` writes both emulators'
pictures at each frame with nothing pressed, lossless at their own size, side by side:
`DIR/GAME-FRAME.png`.

**With buttons pressed.** `watch` and `shot` take `--inputs-json PATH`, a script in the
format of `cabemu-dev run --inputs-json` (`start`, `end`, `player`, `buttons`), and feed it to
both emulators from the compared run's frame 0 (after MAME's untouched warm-up boot).
cabemu gets each player's buttons as they are; MAME gets each as its input token
(`coin` is `COIN<n>`, `start` `START<n>`, `btn1` `P<n>_BUTTON1`, `left` `P<n>_JOYSTICK_LEFT`,
`service` `SERVICE1`), set by `mame.lua` every frame. A board's own mapping of the
gamepad (a driving or gun layout) still applies on cabemu's side, so a script for such a
game presses the buttons that give the same port bits in both. `sweep` takes a script too, in
place of its own coin, start and play; frame `--attract` should come before its first input.

**By the game's own frames.** Where loading or slowdown ends at another host frame in each
emulator, `cabemu-dev reference play` lines them up by the game's count of its own frames, a
longword in RAM. The script's spans and the pictures go by that count, and `--set` writes a
longword in both at a count: with the game's random numbers alike, both play the same game.
It prints the number of pixels that differ at each count, and how many game frames each dropped:

```text
cabemu-dev reference play --mame-docker cabemu-mame-ref:0.289 --rom-dir DIR --out DIR \
  --work-dir DIR --counter 0x0C1D1494 --ram 0x0C000000 --set 10:0C3EF59C=12345678 \
  --inputs-json play.json --colour-bits 5 dfkbl 2500 3300 4100
```

`--counter host` counts host frames instead, for a game that drops none or keeps no such count.

`--colour-bits N` compares the upper N bits of each colour, for a board whose colours have fewer
than eight and whose picture fills the others in its own way.

[The CV1000's page](hw/wave5-cv1k.md#comparing-with-mame) lists both addresses for its games. A
script should not press or release a button at a count where the game drops a frame: which of
the two blanks reads it is not defined.

**Dials, sticks and pedals.** A span may have `"mame": {"P1_DIAL": 3}`, MAME's analog fields by
input token (`P1_DIAL`, `P1_TRACKBALL_X`, `P1_AD_STICK_X`, `P1_PADDLE`, `P1_PEDAL`, ...). A dial
or trackball turns by the value each frame, from where its port reads at rest; any other field holds the value, which is the port's own
(`reference ports` shows it at rest), and goes back to rest after the span. cabemu gets the span's `axes`,
`l2` and `r2`, which MAME does not see: choose them so that cabemu's port moves alike.
`pointer` is refused. A field that does not start at bit 0 cannot be set from MAME's Lua, and the run
says so. The script is part of the Lua that MAME
runs, so it is in the MAME cache's key; a run without one keeps the script it had before.
`watch` with a script runs MAME for `--attract` frames with it instead of reusing a sweep's
run, and moves cabemu's spans by `--offset` with its frames.

**Vector screens.** MAME's bitmap of a vector screen is empty, so for the boards in
`apps/cabemu-dev/src/reference/vector.tsv` the tool takes MAME's snapshots, at cabemu's size and with the
game's coloured overlay. Lines are never on the same pixels, so a picture is the same when almost every lit
pixel of each has a lit one within a pixel in the other. MAME shows a list as soon as it is drawn,
where cabemu keeps the last whole one: the best of cabemu's picture and the three before it counts, and
`frames_ahead` in the report says which it was. A run of more than 24 pictures keeps them at half
size. The table has the MAME tag of each board's main CPU, and for a game of which cabemu shows only a
part of MAME's screen, that part.

**RAM behind handlers.** A board whose RAM MAME reaches only through handlers (Missile Command's)
has no RAM range; its memory shares are compared instead.

**Random numbers from a chip.** What a POKEY's `RANDOM` gives depends on the cycle of the read, which
MAME's scheduler moves about. `apps/cabemu-dev/src/reference/numbers.tsv` lists the games that use one,
with the CPU and the addresses. MAME reads a fixed sequence there (`numbers.lua`), which starts again with
every frame by the time of the read, and cabemu's board takes the same one from
`cab_board::trace::number`. A line marked `pokey` keeps the chip's `$FF` while `SKCTL` holds it in
init mode, which programs test: MAME's side watches the writes to `SKCTL`, and the board asks the chip. `matrix.lua` does the like for Star Wars, where MAME's rounding decides
whether a flag read in the cycle in which it changes is still set. A board that helps the
player where MAME does not leaves its help out while `cab_board::trace::comparing` is true.

**Buttons that differ.** A script's span may name cabemu's buttons and MAME's apart, when a board puts an
action on another button than MAME does: `"cabemu_buttons": ["r2"], "mame_buttons": ["P1_BUTTON2"]`.

**Input ports.** Each report also keeps MAME's input ports with nothing pressed
(the game's DIP switch defaults) and where each input sits. `cabemu-dev reference
ports --out DIR --tags IN0,IN1,IN2,IN3` prints them as a table for a board's
games; a board that keeps such a table (`galaxian_ext/input_ports.tsv`) sets each
game's own defaults and input bits from it.

**Instruction traces** find the cause once the RAM comparison has found the
frame. A board that runs its main CPU through `cab_drivers::trace::run_z80`
(`PC AF BC DE HL IX IY SP cycles`) or `cab_drivers::trace::run_m68k`
(`PC SR D0-D7 A0-A7 cycles`) writes a line before each instruction, interrupt
entries marked `int`. A board that steps its 68000 itself (the FD1094 boards)
writes the same lines with `cab_drivers::trace::m68k_before` and `m68k_after`. A 6809-family board writes
`PC AB X Y U S CC DP cycles` through `cab_drivers::trace::write_lines` (`deco_dec8`). MAME's side also traces a
6502 as `PC A X Y P S cycles`, which the Technos 6502 boards write. A uPD7810 is
`PC VA BC DE HL EA SP PSW cycles` (Metro's `audiocpu`). `cabemu-dev reference trace` traces both emulators from
power on with nothing pressed, MAME through its debugger in the same layout,
and prints the first instruction where the address, the registers or the
cycles it took differ, with those before it:

```text
cabemu-dev reference trace --mame-docker cabemu-mame-ref:0.289 --rom-dir DIR \
  --out DIR --work-dir DIR GAME 0 60
```

With `--inputs-json PATH` both start from the NVRAM that a first boot leaves and get the script's
buttons, so that a difference in play can be traced too.

`--cpu TAG` traces another CPU by its MAME tag (`audiocpu`, `slave`, `sub`, ...) when the
board runs it through `cab_drivers::trace::run_z80_as` or `run_m68k_as` with that tag, or asks
`active_for` about it; MAME's
trace of it starts at the end of the first frame, and both are compared from there.

MAME's trace starts from its first boot (no NVRAM), and the 68000's `pc` in it
is ahead by the prefetch, so the address of its disassembly is used. A 68000
board resets its CPU with `cab_drivers::m68k::reset` (MAME's first instruction
is at cycle 34) and keeps its interrupt lines in `cab_drivers::m68k::Irqs`, raising them with
`Irqs::raise_on` so the CPU looks at them again,
which MAME's 68000 sees only from the instruction whose latch comes after the
line was raised. `cabemu-dev probe ... --trace PATH --trace-frames A-B` writes
cabemu's trace alone, and `--ram-dump PATH` the board's work RAM after every
frame. An MC68020 board that runs its CPU through
`m68020_arcade::shared::run_m68020_traced` (`taito_f3`) writes
`PC SR [three opcode words] D0-D7 A0-A7 cycles` for `probe --trace`; it is not in MAME's
layout, so `reference trace` does not compare it.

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

Capcom CPS-3 has no dump of anyone's own cart here, so its boot program is never
watched; `cabemu-dev cps3` looks at what the games do from outside instead
([cps3-bios.md](hw/cps3-bios.md)). Nothing in it opens a `*.29f400.u2` file:

```text
cabemu-dev cps3 words  GAME.zip 0x06000000 [count]   # the game's program SIMMs, decrypted
cabemu-dev cps3 disasm GAME.zip 0x06000EA0 [count]   # ... as SH-2 instructions
cabemu-dev cps3 watch [--frames N] [--coin-at F] [--poke ADDR=BYTE] [--shots DIR:F1,F2] [--erase] GAME.zip
cabemu-dev cps3 cd DISC.chd [LBA [COUNT]]            # the CD's files, or a sector
cabemu-dev cps3 install GAME.zip                     # start with blank SIMMs (install from the CD), compare with the dumps
```

`watch` runs the game on our boot program one instruction at a time and lists
its reads of the boot flash area, jumps into it, reads of main RAM it never
wrote, reads that no hardware answers, and WD33C93 accesses. With `CPS3_SCSI_LOG=1` set it also
prints the first 40,000 WD33C93A accesses in order. With `CPS3_PC_BLOCKS=1` it prints the
addresses where the most instructions ran.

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
