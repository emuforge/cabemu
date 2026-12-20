# Performance

Every optimization in `cabemu` and its shared `forge` CPU and audio crates is
strictly bit-exact, but for parts of the vector boards' sound circuits
([below](#sound-circuits-of-the-vector-boards-cab-vector-not-bit-exact)): each change is verified against a frozen baseline build so
that final framebuffer (`fb`), RAM (`ram`), and audio (`snd`) hashes match
bit-for-bit across all 350 parent arcade board families, and savestate
roundtrips (`cabemu-dev reload`) stay identical.

## Measurement setup

- **Host CPU:** AMD Ryzen 9 5950X (16-core / 32-thread, single-threaded sequential runs)
- **Compiler:** `rustc 1.100.0 (0ef1bc386 2026-11-09)`, standard `--release` profile
- **Harness:** `cabemu-dev run --frames 300 --coin-start <rom.zip>` (plus `--no-video` to split CPU/audio vs video time) and `cabemu-dev reload --frames 120 <rom.zip>`
- **Baseline:** frozen `cabemu-dev` binary built before the optimization rounds (`cabemu` `eb5b3f0` + `forge` `f3b8597`)
- **Final build:** `cabemu` `9fc3450` + `forge` `ccabd76`

## 350-driver census summary

Running all 350 parent arcade board families sequentially against the frozen
baseline (`300` frames with `--coin-start`, verifying `fb`, `ram`, and `snd`
hashes on every driver):

| Metric | Baseline | Optimized | Change |
|---|---:|---:|---:|
| Drivers verified bit-exact (`fb` / `ram` / `snd`) | 350 / 350 | 350 / 350 | 0 mismatches, 0 errors |
| Aggregate frame time sum (350 drivers) | 303,565 us/f | 212,678 us/f | **1.43x** aggregate |
| Mean frame time | 867.3 us/f | 607.7 us/f | **-29.9%** |
| Median frame time | 677.0 us/f | 570.7 us/f | **-15.7%** |
| 90th-percentile (p90) frame time | 1,684.6 us/f | 1,007.1 us/f | **-40.2%** |
| Worst-case driver (`max`) | 4,215.2 us/f | 2,573.1 us/f | **-39.0%** |
| Geometric mean speedup | 1.00x | 1.27x | **+27%** |
| Drivers > 2,000 us/f | 24 | 2 | **-91.7%** |
| Drivers > 1,500 us/f | 46 | 2 | **-95.7%** |
| Drivers > 1,000 us/f | 103 | 36 | **-65.0%** |

At 60 fps (16,667 us/f frame budget), 314 of the 350 board families now render
in under 1 ms/frame (>16x real-time on one core), and the heaviest dual-V33+V35
boards (`m107` / `m92`) run above 6.4x real-time.

## Selected before / after benchmarks

Single-game A/B timings against the frozen baseline (300 frames, `--coin-start`,
all verified `exact=True` and `reload=True`):

| Family | Title | Baseline (us/f) | Optimized (us/f) | Speedup |
|---|---|---:|---:|---:|
| `sega_s16a` | `shinobi` | 3,012.9 | 545.3 | **5.53x** |
| `sega_s16b` | `altbeast` | 3,460.9 | 728.4 | **4.75x** |
| `sega_s18` | `mwalk` | 4,215.2 | 1,185.7 | **3.56x** |
| `popeye` | `popeye` | 718.6 | 204.7 | **3.51x** |
| `pipibibs` | `pipibibs` | 1,550.9 | 473.8 | **3.27x** |
| `konami_thunderx` | `gbusters` | 2,428.4 | 768.4 | **3.16x** |
| `nemesis` | `blkpnthr` | 2,005.8 | 638.3 | **3.14x** |
| `sega_s24` | `bnzabros` | 1,493.3 | 500.7 | **2.98x** |
| `sega_xboard` | `aburner2` | 2,885.0 | 1,012.7 | **2.85x** |
| `dooyong_z80` | `bluehawk` | 1,152.2 | 406.5 | **2.83x** |
| `konami_tmnt` | `tmnt` | 1,824.8 | 651.6 | **2.80x** |
| `sega_outrun` | `outrun` | 2,897.6 | 1,058.7 | **2.74x** |
| `sega_hangon` | `enduror` | 2,778.8 | 1,031.3 | **2.69x** |
| `konami_xexex` | `xexex` | 3,435.1 | 1,398.2 | **2.46x** |
| `konami_mystwarr` | `gaiapols` | 2,606.5 | 1,141.3 | **2.28x** |
| `cps1` | `sf2` | 1,455.4 | 640.7 | **2.27x** |
| `dogyuun` | `dogyuun` | 2,528.6 | 1,119.2 | **2.26x** |
| `konami_tmnt2` | `tmnt2` | 2,087.7 | 951.4 | **2.19x** |
| `konami_dbz` | `dbz` | 2,135.6 | 1,036.5 | **2.06x** |
| `batsugun` | `batsugun` | 2,954.2 | 1,447.0 | **2.04x** |
| `konami_moo` | `bucky` | 2,369.5 | 1,161.0 | **2.04x** |
| `m90` | `bbmanw` | 2,894.2 | 1,449.2 | **2.00x** |
| `tecmosys` | `deroon` | 1,507.5 | 759.2 | **1.99x** |
| `lordgun` | `aliencha` | 1,648.9 | 860.5 | **1.92x** |
| `vfive` | `grindstm` | 1,794.7 | 957.4 | **1.87x** |
| `taito_ninjaw` | `darius2` | 2,365.2 | 1,350.5 | **1.75x** |
| `raiden2` | `raiden2` | 1,925.6 | 1,141.3 | **1.69x** |
| `pgm` | `kov` | 1,455.4 | 882.9 | **1.65x** |
| `m107` | `wpksoc` | 4,014.1 | 2,573.1 | **1.56x** |
| `deco_boogwing` | `boogwing` | 2,177.1 | 1,446.0 | **1.51x** |
| `m92` | `gunforce` | 3,549.6 | 2,522.0 | **1.41x** |
| `cischeat` | `bigrun` | 1,835.3 | 1,338.5 | **1.37x** |
| `neogeo` | `mslug` | 672.4 | 613.1 | **1.10x** |

## What changed and why it stays bit-exact

### Shared CPU and audio crates (`forge` and `cab-sched`)

1. **`forge-m68000` (`ccabd76`):** Deferred `latch_point(op, begin, end)`
   evaluation into a pure `compute_irq_sample(&self)` helper (materialized on
   `Trace` exceptions and savestate save) and inlined the fast
   `level == 0 && !nmi_pending` path of `check_interrupt`. For buses using the
   default `Bus::ipl_sampled` (which ignores `_sample`), LLVM dead-code
   eliminates `latch_point` completely; buses overriding `ipl_sampled` compute
   the exact same latch point on demand. Savestate `M68K` v2 format is
   unchanged.
2. **`forge-v30` (`9051527`, `70a2bf1`, `84737fd`):**
   - Cached `irq_ready_mask`, `timers_active`, and `next_timer_event` for
     V25/V35 microcontrollers; deferred timer ticks until expiration, SFR
     writes, `STOP`, or savestate save, and fast-forwarded halted V25/V35 CPUs
     to the next timer event. Live SFR reads compute up-to-date counters
     without mutating state.
   - Cached `ida_window`, `emul_8080_mask`, and `is_v25s` model flags (always
     refreshed on `with_model`, `set_model`, `reset`, `IDB` writes, and state
     load); replaced `nec_prefetch` loops with exact O(1) shift math; added a
     `NEC_FIXED_CLK` lookup table for fixed-clock V20/V30/V33 opcodes; added a
     256-bit prefix mask fast path; shrank `RmLoc` from 24 bytes to 4 bytes;
     and outlined `run_body` to avoid I-cache bloat on dual-CPU boards.
3. **`cab-sched` `AudioMixer` (`bf1f979`):** Replaced interleaved FIR storage
   with planar L/R buffers, added a single-channel mono resampling path, and
   fast-skipped silent input spans (exact zero output for zero history + zero
   input).

### Shared arcade video ASICs and board families (`cabemu`)

4. **Sega 16 / 18 / 24 and Super Scalers (`b40526c`, `320e7ac`, `fc66d92`, `9fc3450`):**
   - Converted `SegaTilemap`, `Sega315_5313` VDP, and System 24 tilemaps to
     8-pixel tile spans, fused dual-priority and opaque backdrop tilemap passes,
     added 64-bit empty-row early-outs, optimized `SegaRoad` (`draw_hangon`,
     `draw_outrun`) into contiguous spans, fused final palette lookup with
     bitmask indexing, and tightened all Sega sprite scalers (`s16a`/`s16b`/
     `hangon`/`sharrier`/`outrun`/`xboard`/`yboard`/`sys24`) with O(1)
     clipping and zero-word skips.
   - Added a 4,096-entry direct-mapped `Fd1094` fetch cache keyed on
     `(state, aligned_addr, raw_word)` plus a 256-entry precomputed global-key
     table, eliminating `Fd1094::decrypt_one` (previously 31.3% of `mwalk`)
     with identical keystream output.
5. **Konami 8/16-bit and 4-player ASICs (`a7a250b`, `22d2491`, `781ecb7`):**
   - Converted `K052109`, `K056832`, `draw_k056832_layer_alpha`, `Nemesis`
     (merged from 8 to 4 passes), `Twin16`, and `Wecleman` scroll/text layers
     to 8-pixel tile spans with power-of-two wraps.
   - Added tile-cached ROZ paths in `K051316` and `K053936` (`zoom_draw_tiled`
     for `dbz` and `mystwarr`, eliminating temporary surface allocations),
     replaced per-pixel `(dx * 16) / zw` sprite zoom divisions with a stack
     `tx_lut` in `K051960`/`K053244`/`K053247`/`Mystwarr`, and eliminated
     per-pixel `% rom_len` divisions in `K053250`.
6. **Capcom CPS-1 (`235418f`):** Converted `scroll1`, `scroll2`, and `scroll3`
   renderers to tile-span loops.
7. **Toaplan / Raizing / Cave / Kaneko / Dooyong / Video System (`03d9412`, `96d97aa`, `988a467`):**
   - Converted `Gp9001`/`Gp9001Single` (single-pass priority), `CaveTilemap`,
     `KanekoView2`, `Dooyong` ROM/RAM tilemaps, and `Video System` tilemaps /
     `K053936` ROZ to tile spans with power-of-two wraps and empty-row skips.
   - Added offscreen RLE skipping and exact division-free `alpha_blend_rgba`
     for `galpani3`.
8. **Data East (`f673ee3`, `39cb6a7`):** Added power-of-two wrapping on
   `DecodedGfx` and tile-span renderers for `Deco16Ic`, `DecoBac06`, and
   `Boogie Wings` indexed/combined layers.
9. **Taito ASICs (`41e3751`):** Tile-span renderers and power-of-two wraps for
   `Tc0110Pcr`, `Tc0100Scn`, `Tc0480Scp`, `Tc0280Grd`, `Pc080Sn`, `Pc090Oj`,
   `Tc0080Vco`, and `Tc0180Vcu`.
10. **Irem M90/M92/M107 and Seibu Raiden 1/2 (`2c55948`, `5284730`):** Added
    word-width ROM/RAM bus fast paths for V30/V33/V35 CPUs, 8px/16px tile-span
    playfields, power-of-two `GfxSheet` wraps, and active sprite-priority
    layer bitmasking in `Raiden2Video`.
11. **IGS (`6efbb5c`):** Added per-tile transparency classification and
    scanline-buffered compositing for `lordgun`, specialized 5-mode compositing
    and clipped blits for `igs011`, tile-span 5bpp/4bpp unpacking and
    `trailing_zeros()` sprite decoding for `pgm`, and direct RGBA lookups for
    `iqblock`.
12. **Mid-90s (`da6bbee`):** Tile-span playfields, power-of-two wraps, clipped
    sprites, and palette RGBA caches across `tecmosys`, `cischeat`, `seta2`,
    `megasys1`, and `technos_shadfrce`.
13. **Classic Extended (`6647a16`, `53c5866`):** Optimized `Popeye` / `Sky
    Skipper` 512x448 video (8-pixel background runs + `copy_within` odd rows,
    pre-filtered sprite slots with 64-bit active mask) and Bally MCR 1/2/3 /
    Spy Hunter tilemap and sprite renderers.

## Wave 4 optimization pass (bit-exact A/B)

After landing the 28 Wave 4 board drivers, a 28-driver full vs `--no-video`
census (`300` frames, `--coin-start --fast-boot`) and `perf` profiling isolated
four bottlenecks (`forge-sh2`, `forge-tms34010` + Midway bus dispatch, Sega
System 32 mixer / V60 / V25 MCU, and Taito F3 / Rabbit video). All 18 measured
titles match the frozen baseline (`cabemu` `675475d` + `forge` `20e78a3`)
bit-for-bit on final `fb`, `ram`, and `snd` hashes:

| Driver | Title | Baseline (us/f) | Optimized (us/f) | Release FPS | Speedup | Insn Delta |
|---|---|---:|---:|---:|---:|---:|
| `rabbit` | `rabbit` | 1,382.9 | 793.0 | 1,261 | **1.74x** | -49.80% |
| `taito_f3` | `rayforce` | 1,459.9 | 966.1 | 1,035 | **1.51x** | -34.46% |
| `midtunit` | `mk` | 1,127.1 | 749.4 | 1,334 | **1.50x** | -32.73% |
| `taito_f3` | `pbobble2` | 1,396.8 | 951.3 | 1,051 | **1.47x** | -30.69% |
| `sega_s32` | `spidman` | 1,983.9 | 1,403.9 | 712 | **1.41x** | -32.54% |
| `sega_s32` | `orunners` | 2,169.7 | 1,535.4 | 651 | **1.41x** | -30.01% |
| `midyunit` | `smashtv` | 1,022.5 | 775.7 | 1,289 | **1.32x** | -22.92% |
| `psikyosh` | `s1945ii` | 2,410.8 | 1,842.5 | 543 | **1.31x** | -14.81% |
| `midtunit` | `mk2` | 2,626.8 | 2,057.4 | 486 | **1.28x** | -19.28% |
| `midyunit` | `term2` | 1,049.6 | 818.6 | 1,222 | **1.28x** | -20.81% |
| `sega_s32` | `ga2` | 2,379.9 | 1,872.9 | 534 | **1.27x** | -17.90% |
| `midwunit` | `mk3` | 2,582.0 | 2,074.0 | 482 | **1.24x** | -15.34% |
| `midxunit` | `revxp5` | 2,964.1 | 2,409.7 | 415 | **1.23x** | -13.16% |
| `psikyo4` | `loderndf` | 2,323.0 | 1,910.0 | 524 | **1.22x** | -19.56% |
| `suprnova` | `cyvern` | 2,804.7 | 2,342.1 | 427 | **1.20x** | -19.67% |
| `taito_f3` | `dariusg` | 1,308.5 | 1,126.8 | 887 | **1.16x** | -11.36% |
| `sega_s32` | `arabfgt` | 2,932.4 | 2,671.3 | 374 | **1.10x** | -12.46% |
| `cps3` | `sfiiin` | 2,610.1 | 2,385.7 | 419 | **1.09x** | -5.08% |

14. **`forge-sh2` (`0ff3103`):** Inlined top-level `execute_opcode` into
    `run_body`, replaced `Result<u64, u64>` with plain `u64` returns (clearing
    `in_delay_slot` inside `take_exception_raw`), shrank all `exec_group_*`
    helpers from up to 8 arguments to 3 (`self`, `bus`, `op`), collapsed
    internal-RAM/peripheral checks to a single `addr < 0xC000_0000` fast path
    with `#[cold]` slow helpers, and added a zero-IRQ bitmask short-circuit in
    `has_pending_interrupt`.
15. **`forge-tms34010` (`fd29696`) and `cab-midway` (`35fa8c2`):** Outlined
    `Tms34010::run_body`, removed the duplicate halt check, split
    `has_pending_interrupt` from a `#[cold]` `take_pending_interrupt` handler,
    placed ROM/DRAM/VRAM fast-first ahead of `#[cold]` protection/MMIO slow
    paths across `midtunit`/`midwunit`/`midxunit`/`midyunit`, and cached
    `rom_bank_byte_base` in `DcsBoard`.
16. **Sega System 32 (`b8d3edc`):** Compacted active non-transparent layers per
    scanline in `S32Video::mix_all_layers` with a `sprpix == 0xFFFF` background
    fast path, added power-of-two tile-count masking and all-zero row skips in
    zoom/rowscroll tilemaps, added direct `main_rom` fast paths in `V60Bus`,
    and pre-decrypted `mcu_op_rom` with 16-bit bus overrides in `V25BusView`.
17. **Taito F3 and Rabbit (`2bd229d`):** Added 16-pixel horizontal tile spans,
    power-of-two tile/sprite masks, a per-scanline 4-bit active sprite-group
    bitmask, stable insertion sort, and unblended scanline fast paths in
    `TaitoF3Video`, and converted `RabbitDriver::render_tilemap` to 16px/8px
    horizontal tile spans (plus per-tile caching on zoomed layers).

## CPS-3 (bit-exact A/B)

Two changes in `cab-sh2`'s `cps3.rs`, each giving the same frames, RAM and sound as
before (900 frames, `--coin-start --fast-boot`, `fb`/`ram`/`snd` hashes equal):

- Data reads of the program SIMMs (`0x0600_0000..0x0700_0000`) while their chips are
  in read-array mode, which is always outside a flash write, go straight to the image
  from `read_u8`/`read_u16`/`read_u32`, behind a flag kept after each flash write,
  reset and load; before, each went through the MMIO match and the flash read helper.
- The SS text layer skips a tile row whose four bytes are all pen 0.

| Game | Before (us/f) | After (us/f) |
|---|---|---|
| `sfiii3n` | 2,679 / 2,673 | 2,303 / 2,308 |
| `jojoba` | 2,724 / 2,624 | 2,296 / 2,342 |
| `sfiiin` | 2,669 / 2,646 | 2,282 / 2,269 |

(Two alternating rounds on a shared machine.) What is left is the SH-2 interpreter:
73% of the time; 3rd Strike spends about half of its instructions in its own task
loop (`0x0600_0856..0x0600_08CC`), which polls memory with interrupts masked and
unmasked and is not a plain spin.

A second round, also bit-exact on CPS-3 and on the Psikyo SH-2, PS4 and SKNS games
below (900 frames, `fb`/`ram`/`snd` hashes equal):

- `forge-sh2` looks for a pending interrupt only after something that can raise one:
  a bus access, an `SR` write, a peripheral or IRL change, the start of a run, or the
  end of a delay slot (`Bus::irq_level` documents when a board may change its IRL).
- The CPS-3 bus keeps its IRL as one byte, refreshed when an IRQ is raised or
  acknowledged, fetches from the program SIMMs before the boot flash, reads colours
  through a fixed-size view of colour RAM, and keeps its rare reads out of line.

| Game | Before (us/f) | After (us/f) |
|---|---|---|
| `sfiii3n` | 2,206 / 2,134 | 2,097 / 1,947 |
| `jojoba` | 2,212 / 2,077 | 1,924 / 1,883 |
| `sfiiin` | 2,123 / 2,098 | 2,014 / 1,964 |
| `s1945ii` | 2,012 / 1,976 | 2,080 / 2,095 |
| `gunbird2` | 2,033 / 2,135 | 2,083 / 2,125 |
| `dragnblz` | 2,164 / 2,204 | 2,085 / 2,208 |
| `cyvern` | 2,281 / 2,368 | 2,279 / 2,298 |
| `puzzloop` | 2,330 / 2,458 | 2,281 / 2,365 |
| `loderndf` | 1,906 / 1,974 | 1,813 / 1,903 |

The Psikyo SH-2 games run 8% fewer instructions but about the same number of cycles
(`s1945ii` 1 to 2% more, `perf stat`); a tighter inner loop in `run_body` cut the
interpreter's own instructions further but cost CPS-3 cycles, and was left out.

## SH-2 idle loops (bit-exact A/B)

`forge-sh2` skips whole periods of a loop that only waits for an interrupt, with the same
registers, memory and cycles at the end of every run as running it (`forge-sh2` README). The
boards name their plain RAM and ROM (`Bus::plain`). `--cpu plain` runs every instruction, for
comparisons.

`cabemu-dev run --frames 900 --coin-start --fast-boot`, standard `--release` profile, one
core (`taskset`), the mean of two alternating rounds; `Gcyc`/`Ginsn` are `perf stat`
`cycles:u`/`instructions:u` of the whole run (ROM load included). Before: the build without
the skip. `fb`/`ram`/`snd` hashes are equal in all three columns for every game.

| Game | Board | Before us/f | `plain` us/f | Skip us/f | Before Ginsn | Skip Ginsn | Skip Gcyc / before |
|---|---|---:|---:|---:|---:|---:|---:|
| `sfiii3n` | CPS-3 | 2,127 | 2,138 | 756 | 35.49 | 14.22 | 0.43 |
| `jojoba` | CPS-3 | 2,046 | 2,096 | 792 | 34.02 | 15.20 | 0.44 |
| `redearth` | CPS-3 | 1,846 | 1,878 | 1,917 | 31.83 | 32.39 | 1.04 |
| `s1945ii` | Psikyo SH-2 | 2,144 | 2,014 | 829 | 41.04 | 14.23 | 0.41 |
| `gunbird2` | Psikyo SH-2 | 2,134 | 2,016 | 720 | 41.10 | 13.01 | 0.38 |
| `dragnblz` | Psikyo SH-2 | 2,188 | 2,077 | 778 | 41.57 | 13.37 | 0.38 |
| `loderndf` | Psikyo PS4 | 1,979 | 1,964 | 375 | 34.59 | 6.58 | 0.22 |
| `cyvern` | Kaneko SuperNova | 2,367 | 2,458 | 715 | 42.85 | 14.03 | 0.32 |
| `puzzloop` | Kaneko SuperNova | 2,395 | 2,470 | 741 | 42.98 | 14.39 | 0.32 |

The loops: Psikyo's increments an idle counter in RAM and polls a flag that the vertical-blank
interrupt sets; SuperNova's polls a word; 3rd Strike's and JoJo's look at each of 8 tasks with
interrupts masked, then unmasked, and count a frame counter that a later test compares with
0. Red Earth's task loop has 24 tasks and a flag that changes every period, longer than a proof
follows, so it runs as before; the proofs it tries cost it about 1% more instructions than
`plain`.

`plain` costs 0.4 to 1.5% more instructions than before (the check of each backward branch).
3rd Strike's board needed its instruction fetch kept inline (`#[inline(always)]`): with the
skip's own calls to it, the compiler had stopped inlining it into the run loop.

## Busy loops (Killer Instinct pass, bit-exact A/B)

The DCS sound board's ADSP-2105 spends most of its time in busy loops: a
one-instruction `NOP` `DO ... UNTIL CE` delay loop, and a polling loop that copies
an autobuffer index register into `AR`, compares it and jumps back. `forge-adsp21xx`
now runs both ahead to the next timer or SPORT event (or the end of the run): the
delay loop by counting `CNTR` down, the polling loop once an iteration leaves the
registers exactly as the one before it (a fixed point, proven without reading what
the instructions mean). `forge-mips3` does the same for loops that poll COP0
`Cause` and count, and its run loop compares one limit per instruction.

`900` frames, `--coin-start --fast-boot`, release, A/B in one sitting on a shared
host (load average about 8, so the times are higher than on a quiet machine; the
instruction counts are not). The baseline is the same build with the two ADSP
loop skips switched off; `fb`, `ram` and `snd` hashes match on every title:

| Driver | Title | Baseline (us/f) | New (us/f) | Speedup | Insn Delta |
|---|---|---:|---:|---:|---:|
| `midtunit` | `mk2` | 2,877.2 | 1,419.7 | **2.03x** | -49.65% |
| `midwunit` | `mk3` | 2,920.2 | 1,418.9 | **2.06x** | -49.25% |
| `midwunit` | `umk3` | 3,045.6 | 1,514.5 | **2.01x** | -47.53% |
| `midxunit` | `revxp5` | 3,159.3 | 1,597.9 | **1.98x** | -40.82% |
| `kinst` | `kinst` | 5,145.9 | 3,743.7 | **1.37x** | -24.01% |
| `kinst` | `kinst2` | 5,750.7 | 4,634.5 | **1.24x** | -21.99% |

Killer Instinct stays above the 2,000 us/f gate: the R4600 runs at 100 MHz, and
about half of its cycles in a fight are real work (the other half, a
vertical-blank poll with a counter, is skipped). What is left is the interpreter
itself.

A second round on the R4600 path, `1,500` frames, two alternating runs each, hashes equal:
`SPECIAL` instructions run inline in the dispatch, a bus's wait cycles touch the
cycle count only when there are some, and the board reads and writes doublewords in
RAM directly (`LDL`/`LDR`/`SDL`/`SDR` copies are much of Killer Instinct's work).

| Title | Before (us/f) | After (us/f) | Cycles Delta | Insn Delta |
|---|---:|---:|---:|---:|
| `kinst` | 4,113 | 3,861 | -5.2% | -2.5% |
| `kinst2` | 4,919 | 4,635 | -7.2% | -2.7% |

The interpreter is not held back by branch mispredictions (0.55% of branches) or by
latency (3.3 instructions a cycle): it runs about 40 host instructions of
bookkeeping per R4600 instruction (cycle count, PC and delay slot, address check,
fetch, dispatch). A decoded-instruction cache would only replace the fetch part of
that (the decode is a shift and a table jump); what would pay is running a block
with its bookkeeping once per block, a larger change.

## Wait loops (V30 family, V60/V70, 68EC020, M37710; bit-exact A/B)

Most CPUs spend most of their instructions in one short loop that waits for an
interrupt or for another CPU. `forge-v30`, `forge-v60`, `forge-m68020` and
`forge-m37710` now count the iterations of such a loop instead of stepping them,
with proof each time, the same way on every platform:

- After a branch back of less than 64 bytes, the loop from its target is run once
  for real on a bus that watches it. It is a wait when it read and fetched only
  addresses the board declares pure (`read_is_pure`: ROM, and RAM that nothing else
  writes during that CPU's run), wrote nothing (on the 68EC020: only the value
  already there, or one `ADDQ`/`SUBQ`/`ADDI`/`SUBI` counter that nothing else
  reads), did no I/O, took no interrupt, and came back with the CPU's whole state
  as it was but for the cycle count. An inner loop that comes back to the same
  start before the state repeats is part of one iteration.
- Whole iterations are then counted as cycles up to the end of the run and short of
  the next on-chip timer event (V25/V35, M37710), the next interrupt check (68EC020)
  or the next board timer (System 32's V60, through `V60::pass_wait`); an idle
  counter steps with them only while its flags stay what they were. The rest of the
  run is stepped.
- A board opts in per address range; the default is no range. Opting in promises
  that the CPU's interrupt inputs change only between its runs (68EC020: at
  `next_interrupt` or after a flagged write). A loop found not to wait is looked at
  again after 1,024 more branches back to it.

Boards opted in: Irem M92 and M107 (V35 sound), M90 (V35 main), Toaplan 2 (V25),
System 32 (V60 and the protection V25), SSV (V60), MS32 (V70), Taito F3, Psikyo and
`rabbit` (68EC020), Namco NB-1/NB-2 (68EC020 and C75) and NA-1 (C69). Taito F3,
Psikyo and NB-1/NB-2 also report no timed interrupt (`next_interrupt` is
`u64::MAX`): their levels change only between runs or on acknowledge, and a masked
level is looked at again when `SR` changes, so a masked pending level no longer
makes the 68EC020 poll on every instruction.

`900` frames with `--coin-start --fast-boot`, standard release build, one core
(`taskset`), two alternating runs each against the build before (cabemu `9a14527`,
forge `1983ead`); cycles and instructions from `perf stat -e cycles:u,instructions:u`;
`fb`, `ram` and `snd` hashes equal on every title, and on `gunbird`, `rabbit`,
`outfxies`, `ga2`, `firebarr`, `drifto94` and `batsugun` after `3,600` frames;
`cabemu-dev reload` passes on 13 of them. Other lanes were building, so the wall
times are noisy (the cycle and instruction changes are steadier):

| Board | Title | CPU with the wait | Before (us/f) | After (us/f) | Speedup | Cycles | Insns |
|---|---|---|---:|---:|---:|---:|---:|
| `m92` | `gunforce` | V35 sound | 2,835 | 1,329 | **2.13x** | -52.9% | -41.5% |
| `m92` | `bmaster` | V35 sound | 2,705 | 1,137 | **2.38x** | -57.2% | -43.7% |
| `m92` | `hook` | V35 sound | 1,724 | 1,185 | **1.45x** | -30.9% | -35.0% |
| `m107` | `firebarr` | V35 sound | 2,774 | 1,726 | **1.61x** | -37.0% | -38.9% |
| `m107` | `dsoccr94` | V35 sound | 2,647 | 1,537 | **1.72x** | -42.0% | -47.2% |
| `m90` | `bbmanw` | V35 main | 2,065 | 1,662 | **1.24x** | -19.8% | -21.8% |
| `m90` | `dynablst` | V35 main | 2,141 | 1,929 | **1.11x** | -9.8% | -9.8% |
| `toaplan2` | `batsugun` | V25 sound | 1,740 | 1,318 | **1.32x** | -24.6% | -26.3% |
| `toaplan2` | `dogyuun` | V25 sound | 1,309 | 1,013 | **1.29x** | -23.9% | -27.3% |
| `sega_s32` | `ga2` | V60, V25 | 2,188 | 1,381 | **1.58x** | -36.3% | -41.1% |
| `sega_s32` | `orunners` | V60 | 2,559 | 1,977 | **1.29x** | -22.2% | -22.3% |
| `sega_s32` | `arabfgt` | V60, V25 | 3,346 | 3,087 | **1.08x** | -8.8% | -11.1% |
| `seta_ssv` | `drifto94` | V60 | 2,167 | 1,012 | **2.14x** | -48.9% | -42.4% |
| `seta_ssv` | `survarts` | V60 | 1,638 | 1,246 | **1.31x** | -21.4% | -30.4% |
| `jaleco_ms32` | `p47aces` | V70 | 2,126 | 1,342 | **1.58x** | -35.8% | -39.0% |
| `jaleco_ms32` | `kirarast` | V70 | 2,632 | 1,750 | **1.50x** | -34.0% | -33.8% |
| `jaleco_ms32` | `gratia` | none found | 2,365 | 2,302 | 1.03x | -3.1% | +1.5% |
| `namconb1` | `outfxies` | 68EC020, C75 | 2,431 | 1,021 | **2.38x** | -56.7% | -59.1% |
| `namconb1` | `nebulray` | C75 | 2,012 | 1,356 | **1.48x** | -31.7% | -36.1% |
| `namcona1` | `emeralda` | C69 | 1,347 | 779 | **1.73x** | -41.9% | -44.6% |
| `namcona1` | `knckhead` | C69 | 1,520 | 1,014 | **1.50x** | -32.8% | -36.9% |
| `taito_f3` | `dariusg` | 68EC020 | 1,066 | 971 | **1.10x** | -8.8% | -9.5% |
| `rabbit` | `rabbit` | 68EC020 | 938 | 505 | **1.86x** | -43.8% | -45.5% |
| `psikyo` | `gunbird` | 68EC020 (idle counter) | 986 | 677 | **1.46x** | -30.5% | -33.7% |
| `psikyo` | `s1945` | 68EC020 (idle counter) | 1,108 | 795 | **1.39x** | -27.4% | -29.3% |
| `psikyo` | `tengai` | 68EC020 (idle counter) | 1,092 | 842 | **1.30x** | -22.2% | -24.4% |

Where no wait is found the cost is the check after each backward branch: `gratia`
(whose V70 loops write a changing value outside the declared RAM) runs 1.5% more
host instructions. `nebulray`'s 68EC020 idle loop calls a random-number routine
that changes RAM every pass, so only its C75 is passed.

Not done: the TMS34010 (Midway boards run it in 64-cycle slices, shorter than the
trial of one iteration).

### Second round: boards that step the CPU, and more opt-ins

`forge-m6809` and `forge-hd6309` gained `branched_back`/`pass_wait` for boards that step the
CPU themselves (the same watched iteration, the board giving the cycles it would still step),
and `forge-6502` the same entry points on top of its `waiting`/`pass_waits`. All three try
only when the board gives at least 64 cycles: the Data East 8-bit boards (`dec8`, 16 slices a
line of about 6 CPU cycles), Karnov's sound CPU and the Konami boards that run a CPU one line at
a time (`simpsons`) were tried, stayed bit-identical, got 2 to 17% slower and were left out.
Boards that step a CPU give the next turn to `pass_wait` after a step that branched back, so
their checks after each step (interrupt clears, latches) run after it as after any step.

Same method as above (cabemu `72bbf4f`, forge `7c70da6` before), two alternating runs; the
machine was busy with other lanes and with this lane's tests during the runs, so wall times and
cycles are noisy and host instructions are the steadier column. Hashes equal on every title;
`reload` passes on 11:

| Board | Title | CPU with the wait | Before (us/f) | After (us/f) | Cycles | Insns |
|---|---|---|---:|---:|---:|---:|
| `contra` | `contra` | HD6309, 6809 sound | 1,038 | 889 | -11.2% | -8.2% |
| `hcastle` | `hcastle` | HD6309 | 997 | 816 | -14.4% | -8.8% |
| `dec0` | `hbarrel` | 6502 sound | 1,011 | 966 | -5.8% | -4.8% |
| `dec0` | `robocop` | 6502 sound | 1,000 | 979 | -1.9% | -1.2% |
| `m72` | `rtype2` | V30 | 1,276 | 1,191 | -7.2% | -4.0% |
| `m72` | `hharry` | V30 | 2,593 | 1,800 | -23.5% | -5.7% |
| `m72` | `dbreed` | V30 | 1,862 | 2,014 | +11.5% | -9.3% |
| `m72` | `airduel` | none found | 1,355 | 1,561 | +9.2% | +0.1% |
| `raiden` | `raiden` | V30 main and sub | 1,200 | 1,147 | -4.5% | -4.5% |
| `raiden2` | `raiden2` | V30 | 1,609 | 1,450 | -8.1% | -0.5% |
| `r2dx_v33` | `r2dx_v33` | V33 | 2,286 | 1,377 | -35.8% | -36.9% |
| `r2dx_v33` | `nzeroteam` | V33 | 2,335 | 1,481 | -33.5% | -39.7% |
| `macrossp` | `macrossp` | 68EC020 | 1,573 | 1,007 | -32.4% | -38.8% |
| `macrossp` | `quizmoon` | 68EC020 | 1,521 | 638 | -53.9% | -50.3% |
| `dreamwld` | `dreamwld` | 68EC020 | 1,025 | 695 | -31.0% | -31.0% |
| `dreamwld` | `baryon` | 68EC020 | 860 | 514 | -38.9% | -44.2% |
| `dreamwld` | `cutefght` | 68EC020 | 1,014 | 682 | -31.7% | -31.6% |

## Sound circuits of the vector boards (`cab-vector`; not bit-exact)

The boards whose sound is a circuit (`src/circuit/`, see
[the vector boards](hw/wave5-vector.md#the-circuits-srccircuit)) spend most of
their time on it, 48,000 times a second. What changed:

- Each island's rows and its junctions are worked out in arrays of their own size
  (const generics), and the exponential takes its power of two from the bits of
  the rounded number. Bit-exact.
- Newton's method starts from the voltage at which each junction's current was
  last worked out, with that current and slope: a junction that moves less than
  the method's tolerance (2 mV) needs no exponential. Coming down its curve, a
  junction starts again from the current the rest of the island would carry. One
  in feedback through a free op amp, which has no answer to settle on, takes 8
  rounds where it took 40. Not bit-exact: the answer is one that the method
  accepted before as well.
- An island rests once nothing outside it changes and its capacitors move less than
  a nanovolt in a step; a net that changes wakes the islands that it drives. An
  island of 8 steps a sample takes the sample in one while no op amp in it swings
  and no timer turns. The first and the last are not bit-exact.
- Formulas run as a stack machine and keep their value while their arguments stay;
  each gate's state lies together. Bit-exact.

**What stays and what may change.** RAM and pictures were equal to the bit in the
18 games with circuits (1,500 frames of a script that presses every control).
Sound was compared by its level in nine bands over the whole run and in each 3 s,
against the build before. A change of arithmetic sends free-running oscillators
on another phase, so a build that only halves Newton's tolerance (more exact) is
the yardstick: it moves the whole run by up to 0.28 dB in a band and a 3 s window
by up to 2.9 dB. Over the whole run, 17 games differ by at most 0.15 dB in any
band, within that yardstick or under 0.05 dB; Astro Blaster's 60 to 125 Hz band
differs by 0.14 dB, its sonar, whose Newton method before did not converge. The
sweep against MAME shows the same symptoms before and after.

Standard release build, `run --frames 1200 --coin-start`, best of two alternating
runs, on the machine above with other builds running; before: cabemu `7eb50f2`,
forge `86906ab`; after: cabemu `1b8298b`, forge `b4bb7e8` (games without circuits
are unchanged):

| Board | Title | Before (us/f) | After (us/f) | Instructions/f before | after |
|---|---|---:|---:|---:|---:|
| `sega_g80r` | `astrob` | 4,317 | 1,358 | 53.4 M | 19.7 M |
| `cinemat` | `sundance` | 1,892 | 967 | 21.8 M | 14.6 M |
| `cinemat` | `starhawk` | 2,097 | 1,237 | 34.7 M | 18.6 M |
| `sega_g80v` | `elim4` | 1,431 | 877 | 25.5 M | 15.2 M |
| `sega_g80v` | `elim2` | 1,414 | 947 | 24.8 M | 16.1 M |
| `sega_g80v` | `spacfury` | 2,599 | 1,845 | 45.0 M | 29.2 M |
| `cinemat` | `tailg` | 1,194 | 884 | 17.9 M | 13.1 M |
| `sega_g80v` | `zektor` | 1,817 | 1,368 | 31.0 M | 22.4 M |
| `cinemat` | `ripoff` | 855 | 649 | 14.6 M | 11.2 M |
| `cinemat` | `boxingb` | 2,765 | 2,169 | 46.6 M | 34.3 M |
| `cinemat` | `starcas` | 1,386 | 1,142 | 23.3 M | 17.8 M |
| `cinemat` | `wotw` | 1,586 | 1,316 | 28.7 M | 20.8 M |
| `cinemat` | `warrior` | 1,336 | 1,096 | 20.8 M | 17.1 M |
| `cinemat` | `armora` | 1,461 | 1,215 | 25.4 M | 19.4 M |
| `cinemat` | `spacewar` | 1,277 | 1,130 | 20.8 M | 15.9 M |
| `cinemat` | `solarq` | 2,592 | 2,291 | 42.9 M | 33.9 M |
| `cinemat` | `barrier` | 1,210 | 1,081 | 20.3 M | 15.7 M |
| `cinemat` | `speedfrk` | 2,860 | 2,601 | 52.1 M | 45.3 M |

A second round, bit-exact (`fb`, `ram` and `snd` equal on the same 18 games):

- A gate that changes only at its clock's edge, and that an edge left as it was,
  is passed over at the next ones until another of its inputs or its register
  changes; a clock of fixed pace whose gates are all passed over runs on alone,
  each edge still added in turn, so its times are the same to the bit. Speed
  Freak's 2 MHz clock drives a counter and a flip-flop that are mostly at rest.
- Signals that no gate hears and whose mean is not kept only take their level.
- Islands whose junctions are all their own take a step without the parts for
  the others; the stages keep, beside the islands, which can sleep and which are
  still, so a still one costs one test.
- The Cinematronics program is laid out at each of the processor's 65,536
  addresses once, so a fetch is one load.

| Title | Instructions/f before | after |
|---|---:|---:|
| `speedfrk` | 45.7 M | 26.7 M |
| `boxingb` | 34.2 M | 31.4 M |
| `solarq` | 31.2 M | 28.9 M |
| `spacfury` | 29.1 M | 28.2 M |
| `zektor` | 23.2 M | 22.5 M |
| `wotw` | 20.9 M | 19.7 M |
| `starcas` | 18.5 M | 17.3 M |
| `armora` | 18.4 M | 17.5 M |
| `warrior` | 17.0 M | 16.0 M |
| `spacewar` | 15.9 M | 15.0 M |
| `barrier` | 15.6 M | 14.9 M |

(1,500 frames of the play script, before: cabemu `c38785e`.)

What is left: Boxing Bugs and Solar Quest count at 156 to 278 kHz through flip-flops
and counters that really change; in the others, junctions and the steps of islands
that move; the beam is 3 to 15 % of a G80 vector game and the CCPU about 15 % of a
Cinematronics one.

## Notes on what did not help

- **Aggressive `#[inline(always)]` on `forge-v30` memory/ModR/M helpers and
  `run_body`:** Inlining `V30::run_body` (all 3 model loops) into dual-CPU
  `step_frame` functions (`M92Driver::step_frame`) bloated instruction-cache
  footprint and regressed `gunforce` by ~260 us/f. Marking `run_body`
  `#[inline(never)]` and keeping `mem_*`/`rm_*` as `#[inline]` recovered the
  I-cache while preserving gains across all V25/V30/V33/V35 boards.
- **Caching `loop_end_pc` and outlining SPORT/hardware-loop helpers in
  `forge-adsp21xx`:** Cut instructions on `mk2`/`mk3` by 6-11%, but perturbed
  code layout inside `DcsBoard::step_chunk` and regressed `mk3` wall time
  (`2,536 -> 2,767 us/f`, +9.3% cycles). Reverted.
- **Inlining full 12-arm Midway bus `match` blocks (`midwunit`/`midxunit`):**
  Marking `read_u16`/`write_u16` `#[inline(always)]` without moving MMIO and
  protection arms into `#[cold] #[inline(never)]` slow helpers bloated
  `Tms34010::execute_one` and regressed `mk3`; outlining the slow paths
  recovered I-cache and delivered 1.23x-1.50x across Midway T/W/X/Y-Unit.
