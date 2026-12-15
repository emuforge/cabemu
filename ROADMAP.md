# Roadmap

Where cabemu is going. `docs/status.md` says where it is today. cabemu targets
2D arcade hardware from the 1978 Golden Age through late-1990s 2D boards. 3D
polygon arcade boards are out of scope.

## Wave 0: Shared chips and repository scaffold (done)

1. Lifted `MPL-2.0` shared chips (`forge-m68000`, `forge-m6809`, `forge-ym2610`,
   `forge-ng-video`, `forge-ng-bios`) and home-cooked Wave 1 standard chips
   (`forge-i8080`, `forge-ym2151`, `forge-oki6295`, `forge-ym2203`) in
   `emuforge/forge`.
2. Pinned and SPDX-audited MAME `mame0289` (`f34f02505e32`) in `ATTRIBUTION.md`.
3. Built core workspace infrastructure (`cab-rom`, `cab-sched`, `cab-drivers`,
   `cabemu-core`), all five apps (`cabemu`, `cabemu-libretro` dual-exporting
   `forge-c` v0.2, `cabemu-wasm`, `cabemu-dev`, `cabemu-lab`), logo assets, and
   brand-free fightstick controller artwork.

## Wave 1: v0.1 launch milestone (drivers implemented)

1. **Golden Age Z80 and 8080 boards (done):** Space Invaders (`mw8080bw`),
   Pac-Man / Ms. Pac-Man (`pacman`), Galaxian (`galaxian`), Galaga (`galaga`
   with built-in Namco 06xx/51xx/54xx HLE), Frogger (`frogger`), and Scramble
   (`scramble`).
2. **Classic mixed-CPU boards (done):** Donkey Kong (`dkong`), Centipede
   (`centiped`), and Williams 1st-Gen (`williams`: Defender, Stargate, Joust,
   Robotron, Bubbles with M6808 sound CPU).
3. **Capcom CPS-1 and CPS-1.5 (done):** Full CPS-A/B renderer, YM2151 + OKI6295,
   Kabuki Z80 decryption, built-in QSound HLE (no `qsound.zip` required), and
   93C46/M48T35 persistence.
4. **SNK Neo Geo MVS (done):** Built-in `forge-ng-bios` (no `neogeo.zip`
   required), `forge-ng-video` LSPC2, `forge-ym2610`, and audited encrypted
   cartridge ciphers (`CMC42`, `CMC50`, `SMA`, `PCM2`, `PVC`, `KOF2002`,
   `fatfury2`, `kof98`, `mslugx`, `sbp`).
5. **Launch gate (in progress):** Full `cabemu-lab` compatibility sweep,
   registration in `emuforge/frontend`, and `./harness launch cabemu`.

## Wave 2: Broad 1980s and 1990s 2D expansion (done)

1. **Wave 2 shared chips (`emuforge/forge`, done):** Added clean-room `MPL-2.0`
   `forge-m6800`, `forge-qsound`, `forge-namco-wsg`, `forge-opl`,
   `forge-ym2612`, `forge-ymz280b`, `forge-msm5205`, `forge-upd7759`,
   `forge-segapcm`, `forge-rf5c68`, `forge-hc55516`, `forge-mcs51`,
   `forge-m6805`, and `forge-s2650`, plus Z180 mode in `forge-z80` and
   Program Space (`FC=010/110`) routing in `forge-m68000`.
2. **Track 2A: Capcom CPS-2, Pre-CPS, and Mitchell (done):** CPS-2 with
   split Program/Data Space Feistel decryption and `forge-qsound` HLE, plus 24
   pre-CPS 8-bit/16-bit Capcom, Mitchell, and CPS-1 bootleg/extra boards.
3. **Track 2B: Sega 2D systems and Super Scalers (done):** System 1/2, 16A/B,
   18, 24, C/C2, E, and Hang-On, OutRun, X-Board, and Y-Board with
   FD1089/FD1094 decryption, clean-room `315-5313`/`315-5124` VDPs, SegaPCM,
   RF5C68, uPD7759, and authentic i8751 MCUs.
4. **Track 2C: Taito 68000 and Classic Z80/6809 (done):** Taito F2, B, Z,
   Asuka, X, H, Rastan, Rainbow Islands, Operation Wolf, Operation Thunderbolt,
   Volfied, Darius, Ninja Warriors, Warrior Blade, L, TNZS, SJ, Arkanoid,
   Bubble Bobble, Qix, Round-Up, Samurai, Super Qix, and Legend of Kage with
   built-in C-Chip HLE and authentic MC68705/MC6801U4/i8751/i8742 MCUs.
5. **Track 2D: Cave, Kaneko, Toaplan, Video System, Dooyong, and Alpha68k (done):**
   38 drivers covering 131 parents and 402 ROM sets: Cave 1st-Gen 68000 and
   Atlus siblings, Kaneko 16 / Snow Bros / EXPRO-02 and siblings, Toaplan 1 /
   Raizing / GP9001 / early Toaplan, Video System, Dooyong, and Alpha68k.
6. **Track 2E-1: Namco System 1/86, Classics, and SNK Pre-NeoGeo (done):**
   14 drivers covering 83 parents and 218 ROM sets: Namco System 1, System 86,
   Mappy, Rally-X, Gaplus, Pac-Land, Sky Kid, Baraduke, Warp & Warp, plus SNK
   triple-Z80, SNK68, Beast Busters, Prehistoric Isle, and Lasso.
7. **Track 2E-2: Expanded Golden Age, Bally MCR/Astrocade, and Classic 80s (done):**
   27 drivers covering 244 parents and 826 ROM sets: Wave 1 board-family
   completers (Galaxian / Scramble / Super Cobra / Fast Freddie, Pac-Man / Pengo /
   Jr. Pac-Man, Williams extended, Dig Dug / Xevious / Bosconian, Midway 8080
   B&W, Millipede / Warlords), Bally MCR 1/2/3/68k and Astrocade, Nintendo
   DK Jr. / DK3 / Mario Bros. / Popeye / Space Firebird, Phoenix / Naughty Boy /
   Crazy Climber, and Sega Vic Dual / Zaxxon / Turbo.

## Wave 3: 1990s custom ASIC and mid-era 68000 hardware

- Konami 1980s and 1990s 4-player custom ASIC boards, Irem M72/M92, Data East
  DECO16, Technos, Tecmo, and Seibu boards.

## Wave 4: Late-1990s 2D 32-bit and specialty CPUs

- Capcom CPS-3 (clean-room `MPL-2.0` `forge-sh2`), IGS PGM, Psikyo 68020/SH-2,
  Taito F3, Midway/Williams TMS34010, Sega System 32, Namco System 2, and
  remaining Atari classics.

## Wave 5: Long tail and optimization

- Remaining 2D board families prioritized by library coverage, plus core speed
  optimization passes measured with `cabemu-dev` and documented in
  `docs/performance.md`.

It is complete when it keeps all of
[the commandments](https://github.com/emuforge/harness/blob/main/guides/commandments.md).
`docs/status.md` lists those it does not keep yet.
