# How it was made

How cabemu was designed, built, and verified by owners working with AI agents.
See [Attribution](../ATTRIBUTION.md) for license and provenance details.

## What the person decided, and what agents did

| Decided by the owner | Done by agents |
|---|---|
| `GPL-3.0-or-later` license for `cabemu` and `MPL-2.0` clean-room policy for shared chips in `emuforge/forge` | Built and lifted clean-room `MPL-2.0` CPUs, MCUs, and sound chips in `emuforge/forge` across Waves 0-3 (`forge-i8080`, `forge-z80` Z180 mode, `forge-s2650`, `forge-m6800`, `forge-m6805`, `forge-m6809`, `forge-hd6309` with Konami 052001 mode, `forge-huc6280`, `forge-v30`, `forge-tlcs90`, `forge-deco16`, `forge-m68000`, `forge-arm7tdmi`, `forge-mcs51`, `forge-ym2151`, `forge-ym2203`, `forge-ym2610`, `forge-ym2612`, `forge-opl`, `forge-oki6295`, `forge-msm5205`, `forge-upd7759`, `forge-segapcm`, `forge-rf5c68`, `forge-ymz280b`, `forge-namco-wsg`, `forge-hc55516`, `forge-vlm5030`, `forge-ics2115`, `forge-irem-ga20`, `forge-konami-snd`, `forge-x1-010`, `forge-qsound`, `forge-eeprom`, `forge-ng-video`, `forge-ng-bios`, `forge-pgm-bios`) |
| Audited post-March-2016 MAME reference policy (zero FBNeo, MAME 2003/2010, or Raine) | Audited MAME `mame0289` SPDX headers (`BSD-3-Clause`, `CC0-1.0`, `LGPL-2.1-or-later`, `GPL-2.0-or-later`) and ported Wave 1, Wave 2, and Wave 3 board drivers and ROM manifests |
| Strict 2D arcade scope (1978 Golden Age through late-1990s 2D boards, zero 3D) | Implemented 562 arcade driver families (2,414 parents, 6,811 ROM sets) across 34 family modules (`golden`, `classic`, `cps1`, `neogeo`, `capcom`, `sega16`, `taito`, `shmup16`, `namco_snk`, `classic_ext`, `igs`, `konami`, `irem_seibu`, `dataeast`, `mid90s`, `sh2_arcade`, `m68020_arcade`, `midway`, `namco32`, `v60_arcade`, `early80s`, `mid80s`, `atari_vector`, `atari`, `cv1k`, `spi`, `deco32`, `metro`, `gaelco`, `vector`, `racers`, `golden2`, `eighties`, `nineties`) with dedicated `docs/hw/*.md` pages |
| Flat core settings list (rotation/TATE, service input, region, DIPs, NVRAM, analog sensitivity, low-pass, high scores, fast boot) plus `forge-extra-speed` and `forge-extra-autofire` | Built `cab-rom`, `cab-sched`, `cab-drivers`, `cabemu-core`, and all 5 apps (`cabemu`, `cabemu-libretro`, `cabemu-wasm`, `cabemu-dev`, `cabemu-lab`) |
| Wave 5's scope: games people play with a gamepad, one playable set of each game, with the iconic ones first; a family is done when its games are close to MAME 0.289 in play | Wrote Wave 5 in parallel lanes, one agent for each hardware family, each comparing its games with MAME 0.289 and handing its branch back to be checked and merged |
| How an arcade control is played on a gamepad: where the right stick aims, fire is on `R2` and the second button on `L2` | Fitted each cabinet's controls to a gamepad and a touch screen (T-MEK's treads, Q*bert's turned stick, Missile Command's trackball), and checked the stick's directions against the D-pad's in every analog game |
| Compatibility DB tracks parent sets while runtime loads all splits, clones, and revisions | Generated `apps/cabemu-lab/games.tsv` and `cabemu-compatibility/titles.json` across the registered Wave 1 to Wave 5 parent sets, leaving out those in `apps/cabemu-lab/not-listed.tsv` |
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
3. **Wave 2 (Tracks 2A-2E 2D arcade expansion):** Added 14 new `MPL-2.0` chip
   crates plus Z180 mode and MC68000 Program Space routing in `emuforge/forge`;
   implemented and committed Track 2A (Capcom CPS-2, Pre-CPS 8-bit/16-bit,
   Mitchell, and CPS-1 extras), Track 2B (Sega System 1/2, 16A/B, 18, 24, C/C2,
   E, and Hang-On/OutRun/X-Board/Y-Board Super Scalers), Track 2C (Taito F2, B,
   Z, Asuka, X, H, Rastan, Darius, Operation Wolf, Rainbow Islands, Volfied, L,
   TNZS, SJ, Arkanoid, Bubble Bobble, and Qix), Track 2D (Cave 1st-Gen 68000,
   Kaneko 16 / Snow Bros / EXPRO-02, Toaplan 1 / Raizing / early Toaplan, Video
   System, Dooyong, and Alpha68k), Track 2E-1 (Namco System 1/86, Namco
   6809/Z80/8080 classics, and SNK Pre-NeoGeo / SNK68 / Beast Busters /
   Prehistoric Isle / Lasso), and Track 2E-2 (Wave 1 family completers, Bally
   MCR 1/2/3/68k and Astrocade, Nintendo extended, Phoenix / Naughty Boy / Crazy
   Climber, and Sega Vic Dual / Zaxxon / Turbo) with nine new `docs/hw/*.md`
   pages.
4. **Wave 3 (Tracks 3A-3E 1990s custom ASIC and mid-era expansion):** Added 11
   clean-room `MPL-2.0` chip/BIOS crates in `emuforge/forge` (`forge-hd6309`
   including Konami 052001 mode, `forge-huc6280`, `forge-v30`, `forge-tlcs90`,
   `forge-deco16`, `forge-vlm5030`, `forge-ics2115`, `forge-irem-ga20`,
   `forge-konami-snd`, `forge-x1-010`, `forge-pgm-bios`, plus `forge-arm7tdmi`
   wiring); implemented and committed Track 3A (IGS PGM, IGS011, Lord of Gun,
   IQ-Block), Track 3B (Konami 8/16-bit, Bubble System, K052109, K056832),
   Track 3C (Irem V30/V33/V35 + classic Z80/M6803, Seibu Kaihatsu Raiden /
   Raiden II / COP / classic, Toaplan 2 V25/HD647180X/GP9001), Track 3D (Data
   East DECO16, DEC0/DEC8, Karnov, mid-80s, and zero-BIOS DECO Cassette), and
   Track 3E (NMK, Jaleco, Seta, Technos Japan, Tecmo, and Nichibutsu) with five
   new `docs/hw/*.md` pages.
5. **Wave 4 (late-1990s 32-bit and specialty CPUs):** Added 14 clean-room
   `MPL-2.0` chip crates in `emuforge/forge` (SH-2, MC68020, TMS34010, ADSP-21xx,
   V60, uPD7725, M37710, ES5505, MultiPCM, C140, C352, YMF278B, YMF271 and
   YM2608); implemented `cab-sh2`, `cab-m68020`, `cab-midway`, `cab-namco32` and
   `cab-v60`, with our own CPS-3 boot program.
6. **Wave 5 (classics, Atari, bullet hell and Japanese 2D):** Nine lanes at a
   time, one for each hardware family, each in its own branch and crate
   (`cab-early80s`, `cab-mid80s`, `cab-atari-vector`, `cab-atari`, `cab-cv1k`,
   `cab-spi`, `cab-deco32`, `cab-metro`, `cab-gaelco`, then `cab-vector`,
   `cab-racers`, `cab-golden2`, `cab-eighties` and `cab-nineties`). A lane wrote
   the processors and chips its boards needed in `emuforge/forge` (SH-3, 386,
   26-bit ARM, i960, Z8002, T-11, TMS320C31, R3000, TMS9900, uPD7810, the 68010,
   the HD38880 and others), then its boards, and compared each game with MAME
   0.289 from power on with `cabemu-dev reference`: work RAM frame by frame, the
   pictures, and the sound by its level in bands. Where the two parted, the lane
   found why, and where cabemu follows a data sheet and MAME does not, the page
   of the board says so ([Atari's](hw/wave5-atari.md#against-mame-0289) is an
   example). Each branch was checked again before it was merged: pictures in play,
   the tests of the crates it touched, and older games of the chips it changed,
   which had to stay the same frame by frame or come nearer to MAME.
   - **A board's own program** was written from the games' side only. Atari
     System 1's motherboard program rests on the five cartridges' code, which
     shows each call and what is done with its answer, and on guesses that the
     games confirm ([the program](hw/wave5-atari-system1.md)). The stand-in for
     Namco System FL's C75 was written by an agent that had seen nothing of the
     C75 or of earlier attempts, from the i960 programs alone
     ([System FL](hw/wave5-racers.md#namco-system-fl-namcoflrs)).
   - **Sound** was measured board by board against MAME 0.289, with the chips
     tested alone first (`tools/chipbox.py` in forge), and every family's mix
     levels were brought to MAME's: the median distance over 554 games went from
     4.9 dB to 0.5 dB. The HD38880's tables are in the chip and in no document, so
     they were estimated from phrases whose sounds the games show, and a person
     who knows the games judged the speech.
   - **Controls** were tried with the stick alone as well as the D-pad, and a
     check of every analog game compared which way the stick and the D-pad move
     it.

## Verification methods

- Unit tests across every crate (ROM CRC/split loading, byte-swapping,
  scheduler timing, blitter/rotation, audio filtering, per-family hardware
  subsystems, and savestate roundtrip/layout probes).
- `tools/check.sh` (`cargo fmt --check`, `cargo clippy -D warnings`,
  `cargo test`, `cargo deny check`, `forge-docs check .`).
- `forge-libretro-check` (`retro_*` + `emuforge_*` v0.2 symbol and reload
  verification) and zero-import `wasm32-unknown-unknown` `+simd128` build check.
- `cabemu-dev reference` against MAME 0.289 run as a closed box in Docker: work
  RAM frame by frame, pictures, sound levels in bands, and instruction traces
  ([Development](development.md#comparing-with-mame-cabemu-dev-reference)).
- `cabemu-dev` determinism (`verify`), savestate roundtrip (`reload`), and
  visual/audio inspection on the owner's read-only arcade ROM library, plus
  `cabemu-lab` sweeps.

## What this can and cannot show

- The owner has no physical arcade PCBs or EPROM programmers; verification rests
  on CPU diagnostic tests, board self-test routines, deterministic savestate
  roundtrips, visual/audio inspection, and playtesting.
- CI runs no copyrighted commercial ROMs. Per-game outcomes live strictly in the
  compatibility database, never in repository documentation.
