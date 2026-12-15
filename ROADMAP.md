# Roadmap

Where cabemu is going. `docs/status.md` says where it is today. cabemu targets
2D arcade hardware from the 1978 Golden Age through late-1990s 2D boards. 3D
polygon arcade boards are out of scope.

## Wave 0: Shared chips and repository scaffold

1. Lift existing `MPL-2.0` shared chips (`forge-m68000`, `forge-m6809`,
   `forge-ym2610`, `forge-ng-video`, `forge-ng-bios`) and home-cook Wave 1
   standard chips (`forge-i8080`, `forge-ym2151`, `forge-oki6295`,
   `forge-ym2203`) in `emuforge/forge`.
2. Pin and SPDX-audit a modern post-March-2016 MAME release tag for board
   drivers, ROM manifests, custom ASICs, and cartridge decryption.
3. Build core workspace infrastructure: `cab-rom` (split/merged/non-merged `.zip`
   loader over `forge-zip` and `CompanionFiles`), `cab-sched` (deterministic
   multi-CPU scheduler, tilemap/sprite/palette blitter, 0/90/180/270-degree
   rotation and TATE transform, multi-chip audio mixer with optional low-pass
   filter), `cab-drivers` (modular `ArcadeDriver` registry), and `cabemu-core`
   (stepped core with flat settings, 4-player arcade input, analog/pointer
   support, DIP switches, NVRAM/EEPROM, high-score hook, and `forge-state`
   savestates).
4. Ship all five apps (`cabemu`, `cabemu-libretro` dual-exporting `forge-c`
   v0.2, `cabemu-wasm`, `cabemu-dev`, `cabemu-lab`), brand-free arcade
   controller SVG and layout TOML, and logo assets.

## Wave 1: v0.1 launch milestone

1. **Golden Age classics:** Space Invaders (`i8080`), Pac-Man and Ms. Pac-Man
   (`z80`, Namco WSG, TATE), Galaxian and Galaga (multi-`z80`, starfield),
   Frogger and Scramble (`z80`, `ym2149`), Donkey Kong (`z80`, `mcs48`),
   Centipede (`6502`, `pokey`, trackball/pointer), and Williams classics
   (`m6809`: Defender, Joust, Robotron).
2. **Capcom CPS-1:** `m68000` + `z80` + `ym2151` + `oki6295` + CPS-B mappers
   with 6-button fighting layout.
3. **SNK Neo Geo MVS:** MVS arcade `.zip` sets reusing `forge-m68000`,
   `forge-ym2610`, `forge-z80`, `forge-ng-video`, and `forge-ng-bios` (no
   external `neogeo.zip` required), plus audited encrypted cartridge ciphers
   (`CMC42`, `CMC50`, `SMA`, `PCM2`, `PVC`).
4. Pass `tools/check.sh`, `forge-libretro-check`, `cabemu-lab` sweeps, complete
   `docs/hw/` pages, and register `cabemu` in `emuforge/frontend`.

## Wave 2: 16-bit arcade expansion

- Capcom CPS-2 (with built-in open-source QSound HLE) and pre-CPS Capcom Z80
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
