# Performance

Every optimization in `cabemu` and its shared `forge` CPU and audio crates is
strictly bit-exact: each change is verified against a frozen baseline build so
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

## Notes on what did not help

- **Aggressive `#[inline(always)]` on `forge-v30` memory/ModR/M helpers and
  `run_body`:** Inlining `V30::run_body` (all 3 model loops) into dual-CPU
  `step_frame` functions (`M92Driver::step_frame`) bloated instruction-cache
  footprint and regressed `gunforce` by ~260 us/f. Marking `run_body`
  `#[inline(never)]` and keeping `mem_*`/`rm_*` as `#[inline]` recovered the
  I-cache while preserving gains across all V25/V30/V33/V35 boards.
