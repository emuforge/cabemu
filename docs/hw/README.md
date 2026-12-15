# The hardware

A page for each emulated 2D arcade board family (processors, memory maps, video,
sound, ROM formats, controllers, and built-in BIOS or MCU HLE replacements).
Each page explains what the hardware does, how cabemu emulates it, where the
facts come from, and what is simplified or missing.

## Wave 1 board families

- **[Space Invaders (Midway 8080 B&W)](space-invaders.md)**: Intel 8080,
  MB14241 barrel shifter, rotated bitmap framebuffer with cellophane color
  overlay, and discrete sound synthesis.
- **[Pac-Man and Ms. Pac-Man](pacman.md)**: Z80, tilemap and sprite hardware,
  resistor-weighted color PROMs, 3-voice Namco WSG audio, and Ms. Pac-Man
  auxiliary board banking.
- **[Galaxian and Galaga](galaxian-galaga.md)**: single-Z80 Galaxian and
  triple-Z80 Galaga boards, LFSR starfields, scalable sprites, Namco WSG audio,
  and built-in Namco 06xx/51xx/54xx HLE.
- **[Frogger and Scramble](frogger-scramble.md)**: dual-Z80 Konami hardware,
  AY-3-8910 PSG sound, 8255 PPIs, and Frogger address/bit descrambling.
- **[Donkey Kong (TKG-04)](donkey-kong.md)**: Z80 main CPU, I8035 sound MCU,
  8257 DMA sprites, resistor-weighted PROMs, and discrete sound effects.
- **[Centipede](centipede.md)**: 6502 CPU, POKEY audio, ER2055 EAROM NVRAM,
  motion objects, and dual joystick / optical trackball input.
- **[Williams 1st-Gen](williams.md)**: 6809 main CPU, 6821 PIAs, SC1 hardware
  blitter, 4bpp framebuffer, CMOS NVRAM, and M6808/MC1408 DAC sound board.
- **[Capcom CPS-1 and CPS-1.5 (QSound)](cps1.md)**: 68000 + Z80 + YM2151 +
  OKI6295, CPS-A/B tilemaps/sprites/starfields, Kabuki Z80 decryption, built-in
  QSound HLE, and 93C46/M48T35 persistence.
- **[SNK Neo Geo MVS](neogeo-mvs.md)**: 68000 + Z80 + YM2610 + LSPC2, built-in
  `forge-ng-bios`, MVS backup SRAM, uPD4990A RTC, and audited encrypted
  cartridge ciphers (`CMC42`, `CMC50`, `SMA`, `PCM2`, `PVC`).

## Wave 2 board families

- **[Capcom CPS-2 (QSound)](cps2.md)**: 68000 with split Program/Data Space
  Feistel decryption (`.key`), Z80 + clean-room `forge-qsound` HLE (no
  `qsound.zip`), CPS-B-21 scanline raster renderer, 93C46 EEPROM, and all 14
  CPS-2 input layouts.
- **[Capcom Pre-CPS and Mitchell](capcom-precps.md)**: 24 pre-CPS 8-bit Z80/6809
  and 16-bit 68000 Capcom, Mitchell, and CPS-1 bootleg/extra boards (AY-3-8910,
  YM2203, YM2151, YM2413, OKI6295, MSM5205, Kabuki, i8751/MC68705 MCUs).
- **[Sega System 16A/B, 18, 24, and Super Scalers](sega-system16.md)**: System
  16A, 16B, 18, and 24 plus Hang-On, OutRun, X-Board, and Y-Board Super Scalers
  with FD1089/FD1094 decryption, `315-5195`/`315-5296` mappers, i8751 MCUs,
  `segaic16`/`segaic24`, clean-room `315-5313` VDP, YM2151/YM3438, SegaPCM,
  RF5C68, and uPD7759 audio.
- **[Sega System 1/2, System C/C2, and System E](sega-system1-c2.md)**: System
  1/2 (Z80 encryption tables, MC-8123, dual SN76489, i8751), System C/C2 (68000,
  clean-room `315-5313` VDP, YM3438, SN76489, uPD7759, EPM5032 protection), and
  System E (Z80B, dual `315-5124` Mode 4 VDPs, dual SN76489).
- **[Taito 68000 Systems](taito-68k.md)**: Taito F2, B-System, Z-System, Asuka
  (with Z180 sub-CPU), X/H-System, Rastan, Rainbow Islands, Operation Wolf,
  Operation Thunderbolt, Volfied, Darius, Ninja Warriors, and Warrior Blade
  with `TC0100SCN`/`TC0480SCP`/`TC0180VCU`/`TC0150ROD` ASICs, built-in C-Chip
  HLE (no `cchip.zip`), and YM2610/YM2203/YM2151/OKI6295 audio.
- **[Taito Classic Z80 and 6809 Boards](taito-z80.md)**: Taito L, The NewZealand
  Story (SETA X1-001 + i8742), Taito SJ, Arkanoid, Bubble Bobble (MC6801U4 +
  YM2203 + YM3526), Qix (dual 6809E + 6802), Round-Up, Samurai, Super Qix, and
  Legend of Kage with authentic MC68705/i8751 MCUs.
