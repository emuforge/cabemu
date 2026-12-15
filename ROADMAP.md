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

## Wave 2: 16-bit arcade expansion

- Capcom CPS-2 (reusing QSound HLE + CPS-2 decryption) and pre-CPS Capcom Z80
  boards.
- Sega System 16A/B, Hang-On, Space Harrier, and OutRun.
- Konami 1980s and 1990s 4-player custom ASIC boards.

## Wave 3: 1990s 68000 and shmup hardware

- Cave 1st-Gen 68000, Toaplan 1/2 and Raizing, Taito Classics and F2, Irem
  M72/M92, Data East DECO16, Technos, Mitchell, Tecmo, and Seibu boards.

## Wave 4: Late-1990s 2D 32-bit and specialty CPUs

- Capcom CPS-3 (clean-room `MPL-2.0` `forge-sh2`), IGS PGM, Psikyo 68020/SH-2,
  Taito F3, Midway/Williams TMS34010, Sega System 18/32, Namco System 1/2, and
  Atari classics.

## Wave 5: Long tail and optimization

- Remaining 2D board families prioritized by library coverage, plus core speed
  optimization passes measured with `cabemu-dev` and documented in
  `docs/performance.md`.

It is complete when it keeps all of
[the commandments](https://github.com/emuforge/harness/blob/main/guides/commandments.md).
`docs/status.md` lists those it does not keep yet.
