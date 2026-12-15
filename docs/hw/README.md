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
