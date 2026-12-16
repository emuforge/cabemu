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
- **[Cave, Kaneko, Toaplan, Video System, Dooyong, and Alpha68k](cave-toaplan-kaneko.md)**:
  Cave 1st-Gen 68000 and Atlus siblings, Kaneko 16 / Snow Bros / EXPRO-02 and
  siblings (with CALC3, Toybox, VIEW2, and dumped MCS-51 MCUs), Toaplan 1 /
  Raizing / GP9001 / early Toaplan (with TMS32010 DSP and HD647180X), and
  Video System, Dooyong, and Alpha68k boards with YMZ280B, OKI6295, YM2151,
  YM2203, YM3812, and rotary-stick gamepad controls.
- **[Namco System 1/86, Classics, and SNK Pre-NeoGeo](namco-snk-classics.md)**:
  Namco System 1 and System 86 (multi-6809E + real HD63701V0 MCU, CUS116/117/123,
  YM2151, CUS30 WSG), Namco Mappy, Rally-X, Gaplus, Pac-Land, Sky Kid, Baraduke,
  and Warp & Warp classics, plus SNK triple-Z80, SNK68, Beast Busters (lightgun),
  Prehistoric Isle, and Lasso boards.
- **[Expanded Golden Age, Bally MCR/Astrocade, and Classic 80s](golden-age-expanded.md)**:
  Wave 1 board-family completers (Galaxian / Scramble / Super Cobra / Fast
  Freddie, Pac-Man / Pengo / Jr. Pac-Man, Williams extended with HC55516 CVSD,
  Dig Dug / Xevious / Bosconian, Midway 8080 B&W, and Millipede / Warlords),
  Bally Midway MCR 1/2/3/68k and Astrocade (SSIO, S11BG, clean-room Votrax SC-01
  with no `midssio.zip`/`votrax.zip`), Nintendo Donkey Kong Jr. / DK3 (dual
  RP2A03) / Mario Bros. / Popeye / Space Firebird, Phoenix / Pleiads / Naughty
  Boy / Crazy Climber, and Sega Vic Dual / Zaxxon / Turbo.

## Wave 3 board families

- **[IGS PGM, IGS011, Lord of Gun, and IQ-Block](igs-pgm.md)**: IGS PolyGame
  Master (`MC68000` + `Z80` + `ICS2115` WaveFront + `IGS023` zoomed RLE video +
  `V3021` RTC + built-in `forge-pgm-bios` + `IGS027A` ARM7TDMI and ASIC 3 /
  IGS012 / IGS022 / IGS025 / IGS028 protections), IGS011 8-layer blitter boards,
  Lord of Gun light-gun boards, and IQ-Block Z80 boards.
- **[Konami 8/16-Bit and 4-Player Arcade Family](konami-arcade.md)**: Early
  8-bit Z80/6809/Konami-1 classics (1982-1986), mid-80s `K007121` / `K007342` /
  `K005885` boards, Nemesis / Salamander / Bubble System (with clean-room
  Bubble System HLE requiring no `bubsys.zip`), Twin16 / WEC Le Mans 24,
  `K052109` 3-layer 4-player boards (TMNT, TMNT 2, Sunset Riders, Simpsons,
  X-Men, Vendetta, Aliens, Parodius), and `K056832` late-16-bit boards (Moo
  Mesa, Mystic Warriors, Violent Storm, Xexex, Asterix, G.I. Joe, Lethal
  Enforcers, DBZ, Bishi Bashi) with `K005289` / `K007232` / `K051649` /
  `K053260` / `K054539` audio.
- **[Irem, Seibu Kaihatsu, and Toaplan V25/V30/GP9001](irem-seibu-toaplan.md)**:
  Irem NEC V30/V33/V35 (M72, M90, M92, M107 with GA20 PCM and i8751 MCU) and
  classic Z80/M6803 boards (M52, M57, M58, M62, M63, M80, Vigilante, Traverse
  USA, Oli-Boo-Chu), Seibu Kaihatsu Raiden / Raiden II / DX / Zero Team /
  Legionnaire (Seibu COP + CRTC + `r2crypt`) and classic 68000/Z80 boards
  (Toki, Cabal, Blood Bros., Dynamite Duke, Street Fight, Wiz, Knuckle Joe),
  and Toaplan 2 V25 / HD647180X / dual-GP9001 boards (Dogyuun, FixEight,
  V-Five, Batsugun, Knuckle Bash, Ghox, Teki Paki).
- **[Data East DECO16, DEC0/DEC8, and DECO Cassette](dataeast.md)**: Classic
  encrypted 6502 / DECO16 boards (Burger Time, Bump 'n' Jump, Liberator, Pro
  Golf), clean-room zero-BIOS DECO Cassette loader HLE across all dongle types
  (no `decocass.zip`), DEC0 / DEC8 / Karnov / mid-80s boards (RoboCop, Bad
  Dudes, Sly Spy, Midnight Resistance, Heavy Barrel, Gondomania, Karnov, Karate
  Champ), and DECO 16-bit 68000 boards (Caveman Ninja, Rohga, Wizard Fire,
  Crude Buster, Dark Seal, Desert Assault, Boogie Wings, Tumble Pop, Vapor
  Trail, Lemmings) with HuC6280 audio, DECO 55/56/74/141/52/71/99/102/104/146
  ASICs, and rotary/twin-stick/trackball controls.
- **[Mid-90s and Classic Arcade Families (NMK, Jaleco, Seta, Technos, Tecmo, Nichibutsu)](mid90s-arcade.md)**:
  NMK16 (real TLCS-90 `NMK004` + protection MCUs + `NMK112`/`NMK214`), Jaleco
  MegaSystem 1 / Tetris Plus 2 / Cisco Heat / classic boards, Seta 1 / Downtown
  / Seta 2 (`TMP68301` + `X1-001`/`X1-012`/`X1-020` + `X1-010`) / Kiwame /
  ST0016, Technos Japan 8-bit/16-bit beat-'em-ups (Double Dragon 1-3, Renegade,
  WWF Superstars/WrestleFest, Combatribes, Shadow Force, Super Dodge Ball),
  Tecmo 16-bit/8-bit (Ninja Gaiden, Rygar, Silkworm, Bomb Jack, Solomon's Key,
  Tehkan World Cup, Star Force), and Nichibutsu 16-bit/8-bit (Armed Formation,
  Terra Cresta, Mag Max, Galivan, Seicross, Tube Panic, Wiping) with `NB1412M2`
  and `NB1414M4`.
