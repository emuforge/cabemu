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
  motion objects, and dual joystick / optical trackball input, with the timing that
  Millipede, Warlords and Maze Invaders share.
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

## Wave 4 board families

- **[Wave 4 SH-2 Arcade Family (CPS-3, Kaneko SuperNova, Psikyo SH-2/PS4)](wave4-sh2.md)**:
  Hitachi SH-2 (`SH7604`) boards: Capcom CPS-3 (Feistel XOR cipher, 16-ch PCM
  ASIC, CPS-3 PPU), Kaneko SuperNova (clean-room SKNS BIOS HLE requiring no
  `skns.zip`, RLE sprites, dual ROZ tilemaps, YMZ280B), and Psikyo SH-2 / PS4
  (PS6406B/PS5/PS6807 video, YMF278B OPL4 audio, 93C56 EEPROM).
- **[CPS-3 boot program (ours)](cps3-bios.md)**: the cart boot flash's program,
  written by us; what it does, what it rests on, and what games read of it.
- **[Wave 4 MC68020 Arcade Family (Taito F3, ITech32, Psikyo, CPS1-BL-PIC, Dream World, Rabbit, Macross Plus)](wave4-m68020.md)**:
  Motorola MC68EC020 / MC68020 boards: Taito F3 (`taito_en` ES5505/ES5510 sound,
  TC0630FDP video), Incredible Technologies ITech32 (ES5506, 6522 VIA, 32-bit
  blitter, trackball controls), Psikyo 68020, CPS-1 PIC16C57 bootlegs, SemiCom
  Dream World, Metro Rabbit (Imagetek I5000), and Banpresto Macross Plus.
- **[Wave 4 Midway TMS34010/34020, Exidy 440, and ArtMagic](wave4-midway.md)**:
  Midway Y-Unit, T-Unit, Wolf-Unit, and X-Unit (`forge-tms34010` GSP, Y/DMA2
  blitters, Williams ADPCM/CVSD and Midway DCS `forge-adsp21xx` sound, PIC16C57
  security, twin-stick and light-gun controls), Exidy 440 (dual MC6809 + 4-ch
  HC55516 CVSD light-gun boards), and Art & Magic (MC68000 + TMS34010 host
  interface).
- **[Killer Instinct](kinst.md)**: Rare / Midway Killer Instinct and Killer
  Instinct 2 (`forge-mips3` R4600 at 100 MHz, a 320 x 240 BGR555 framebuffer in
  RAM, Midway DCS 2K sound, IDE hard disk).
- **[Wave 4 Namco System 2, NA-1, NB-1, and 20PacGal](wave4-namco32.md)**:
  Namco System 2 (dual M68000 + M6809 + YM2151 + C140 + C116/C123/C148/C169/C45
  + zero-BIOS C65/C68 HLE), Namco NA-1/NA-2 (M68000 + M37710 / C69-C70 HLE +
  C219), Namco NB-1/NB-2 (MC68EC020 + M37702 / C75 HLE + C352 + C355/C169 +
  Point Blank light-gun controls), and Ms. Pac-Man/Galaga 20 Year Reunion
  (Z180 + Namco WSG).
- **[Wave 4 V60/V70 and OPNA Arcade Family (Sega System 32, Seta SSV, Jaleco MS32/BnStars, OPNA Boards)](wave4-v60.md)**:
  Sega System 32 / Multi 32 (NEC V60 + Z80 + YM3438 + single/dual MultiPCM +
  System 32 VDP), Seta SSV (NEC V60 + ES5506 + optional ST-010 uPD96050 DSP),
  Jaleco MegaSystem 32 and Battle Stars (NEC V70 + Z80 + YMF271 OPX), and
  Yamaha YM2608 OPNA boards (`pipedrm`, `tail2nos`, `mechatt` with clean-room
  synthesized rhythm drums requiring no `ym2608.zip`).

## Wave 5 board families

- **[Gottlieb, Stern Berzerk and Punch-Out!!](wave5-early80s.md)**: Gottlieb's 8088 boards (Q*bert
  and its stick turned by 45 degrees, Votrax SC-01, SP0250 and the knocker), Nintendo's Punch-Out!!
  and Super Punch-Out!! on two monitors one above the other (RP2A03, VLM5030), and Stern Berzerk with
  its S14001A speech.
- **[Universal, SNK 6502, UPL, Kyugo, Sun, Nihon System, Noma and Valadon](wave5-mid80s.md)**: Mr. Do!,
  Lady Bug and the Do! Run Run boards, SNK's 6502 boards with Vanguard and Fantasy's HD38880 speech,
  UPL's Ninja-Kid II and Nova 2001 families, Kyugo, Route 16, Free Kick (MC-8123), Jack the
  Giantkiller, and Bagman with its TMS5110A.
- **[Atari vector games](wave5-atari-vector.md)**: the shared vector monitor (`cab_board::beam`), the
  Digital and Analog Vector Generators, the mathbox and Star Wars' matrix processor, with POKEY and
  TMS5220 sound.
- **[Atari raster games](wave5-atari.md)**: motion objects, run-length coded objects, VAD and the
  slapstic shared by Atari's 68000 boards, the sound computers (JSA I to III, the CAGE), and each board
  from Food Fight and Gauntlet to System 2 (T-11), G1, G42 and Primal Rage's GT.
  - **[Atari System 1's motherboard program (ours)](wave5-atari-system1.md)**: the program and
    characters that the cartridges call, written by us; what each call does and what it rests on.
- **[Cave CV1000](wave5-cv1k.md)**: the SH-3 (`forge-sh3`) with its cache and bus timing, NAND flash,
  the blitter in its FPGA, the YMZ770 and the RTC-9701.
- **[Seibu SPI](wave5-spi.md)**: the 386 (`forge-i386`) with cartridges and the single boards, the
  CRTC and sprite chips, the YMF271 with its flash, the SYS386I's two MSM6295, and the DS2404.
- **[Data East ARM boards](wave5-deco32.md)**: the 26-bit ARM (`forge-arm26`) in the 101 and the
  decrypting 156, the MLC with an SH-2, Data East's 16-bit video chips, HuC6280, Z80 and BSMT2000
  sound, and the light guns of Dragon Gun and Locked 'n Loaded.
- **[Metro and Imagetek](wave5-metro.md)**: the I4100, I4220 and I4300 video chips with their blitter,
  the uPD78C10 sound controller (`forge-upd7810`), YMF278B, YM2610 and ES8712.
- **[Gaelco and ESD 16-bit](wave5-gaelco.md)**: Gaelco's TPC1020 and GAE1/CG-1V video, the DS5002FP
  that holds part of the game, Xor World's SAA1099, ABM's copies, and ESD's boards.
- **[Sega G80, Cinematronics and other vector boards](wave5-vector.md)**: sound circuits solved from
  MAME's netlists, Sega's G80 vector and raster boards with speech and the Universal Sound Board, the
  Cinematronics CCPU, Omega Race, Aztarac and Cosmic Chasm.
- **[Racing and sports boards](wave5-racers.md)**: Pole Position (Z8002), Buggy Boy and TX-1, the
  Leland boards, Taito's 68020 scalers, Top Speed, Lock-On, Tatsumi's ABA-011, Namco System FL (i960)
  with a stand-in for its C75, American Speedway, and Sprint 1, 4 and 8.
- **[More golden-age boards](wave5-golden2.md)**: Exidy, Universal, the 8080 boards, CVS, Kangaroo,
  Atari's Missile Command, Crystal Castles and black and white games, Alpha Denshi, and others, with a
  table of their controls.
- **[More 1980s boards](wave5-eighties.md)**: Taito's Z80 boards with the 68705, Namco's Libble
  Rabble, Toypop and Thunder Ceptor, Allumer's UPI-41s, Halley's Comet's blitter, Sanritsu, SunA,
  Sauro and Flower.
- **[More 1990s boards](wave5-nineties.md)**: Battletoads (TMS34020), Fuuki, Konami's Run and Gun and
  Premier Soccer, Taito's Slap Shot and Gunbuster, Unico, SunA, Sun's Shanghai III, Data East's Battle
  Rangers (HuC6280 and HuC6270), Kaneko's Jackie Chan, Playmark, and Police Trainer (R3000).
