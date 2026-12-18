# Irem, Seibu Kaihatsu, and Toaplan V25/V30/GP9001 Arcade Families

Module: `crates/cab-drivers/src/irem_seibu/`

This document covers the Irem classic Z80/M6803 and NEC V30/V33/V35 arcade PCB
families, the Seibu Kaihatsu non-SPI 8-bit/16-bit and Seibu COP families, and
the remaining Toaplan 2 GP9001 / NEC V25 / Hitachi HD647180X arcade boards
(disjoint from the Toaplan 1, Early Toaplan, and Raizing/GP9001 drivers in
`crates/cab-drivers/src/shmup16/toaplan/`).

Every board driver is written in safe Rust (`#![forbid(unsafe_code)]`), supports
deterministic `forge-state` savestates, resamples chip audio from native chip
rates through `cab_sched::AudioMixer`, and provides modern gamepad adaptation
out of the box.

## 1. Irem NEC V30 / V33 / V35 Boards (`irem_v30/`)

- **M72 / M81 / M82 / M84 (`m72`)**: NEC V30 (`forge-v30`) main CPU paired with
  a Z80 (`forge-z80`) sound CPU, Yamaha YM2151 (`forge-ym2151`) FM synthesizer,
  M72 8-bit sample DAC (`m72_a.cpp`), and Intel i8751 (`forge-mcs51`) protection
  MCU where dumped. Dual scrolling 8x8 tilemaps, hardware sprites, raster split
  interrupts, and dual-bank 15-bit palette RAM. Covers *R-Type*, *R-Type II*,
  *Ninja Spirit*, *Image Fight*, *Battle Chopper / Mr. HELI*, *Legend of Hero
  Tonma*, *X Multiply*, *Dragon Breed*, *Hammerin' Harry*, *Cosmic Cop /
  Gallop*, *Air Duel*, *Ken-Go*, *Pound for Pound*, and *Major Title*.
- **M90 (`m90`)**: Encrypted NEC V35 (`forge-v30` `Model::V35` with per-game
  opcode decryption table via `Bus::fetch_op_u8`) main CPU, Z80 sound CPU,
  YM2151, dual scrolling playfields, and sprites. Covers *Bomberman World*,
  *Dynablaster / Bomberman*, *Hasamu*, *Quiz F-1 1,2 Finish*, *Risky
  Challenge*, and *Match It II*.
- **M92 (`m92`)**: NEC V33 (`forge-v30` `Model::V33`) main CPU with 8259 PIC
  interrupt controller, encrypted NEC V35 sound CPU, Irem GA20 4-channel PCM
  chip (`forge-irem-ga20`), and YM2151. Three scrolling playfields with
  rowscroll, sprite DMA, raster interrupts, and 4-player controls on
  *Undercover Cops* and *Ninja Baseball Bat Man*. Covers *In the Hunt*,
  *GunForce II*, *R-Type Leo*, *Undercover Cops*, *Ninja Baseball Bat Man*,
  *Hook*, *Mystic Riders*, *Blade Master*, *GunForce*, *Lethal Thunder*, *Major
  Title 2*, and *Superior Soldiers*.
- **M107 (`m107`)**: NEC V33 main CPU, 8259 PIC, encrypted NEC V35 sound CPU,
  Irem GA20, YM2151, four scrolling playfields, and hardware sprites. Covers
  *Fire Barrel / Air Assault*, *Dream Soccer '94*, and *World PK Soccer*.

## 2. Irem Classic Z80 / M6803 Boards (`irem_z80/`)

Most classic Irem Z80 boards share the modular Irem M52/M62 sound board
(`irem_audio.rs`): a Motorola MC6803 (`forge-m6800` `Variant::M6803`), dual
AY-3-8910 PSGs (`forge-ym2149`), and dual OKI MSM5205 ADPCM decoders
(`forge-msm5205`) driven through a host sound command latch.

- **M62 (`m62`)**: Z80 + M62 sound board, scrolling background + foreground or
  horizon/text layers, hardware sprites, and resistor-weighted color PROMs.
  Covers *Kung-Fu Master / Spartan X*, *Lode Runner* 1 through 4, *Spelunker*,
  *Spelunker II*, *Kid Niki*, *The Battle-Road*, *Lot Lot*, *Youjyuden*, and
  *Horizon*.
- **Vigilante (`vigilant`)**: Z80 main + Z80 sound + YM2151 + DAC, scrolling
  playfield, rear background layer, and sprites. Covers *Vigilante*, *Kickle
  Cubicle*, *Buccaneers*, and *Bowmen*.
- **Traverse USA (`travrusa`)**: Z80 + Irem sound board, scrolling playfield,
  sprites, and PROM palette. Covers *Traverse USA / Zippy Race* and *Shot
  Rider*.
- **M58 (`m58`)**: Z80 + Irem sound board, wide scrolling football field, radar
  overlay, and sprites. Covers *10-Yard Fight* and *Vs 10-Yard Fight*.
- **M52 (`m52`)**: Z80 + M52 sound board, 3-layer parallax lunar mountains,
  scrolling tilemap, and sprites. Covers *Moon Patrol* and *Alpha One*.
- **M63 (`m63`)**, **M57 (`m57`)**, **M80 (`m80`)**, and **Oli-Boo-Chu
  (`olibochu`)**: Classic Z80 boards covering *Wily Tower / Atomic Boy*,
  *Fighting Basketball*, *Tropical Angel*, *Match It / Shisensho*, and
  *Oli-Boo-Chu / Punching Kid*.

## 3. Seibu Kaihatsu NEC V30 / V33 and COP Boards (`seibu_v30/`)

- **Seibu Sound Subsystem**: Z80 + YM3812 (`forge-opl`) or YM2151
  (`forge-ym2151`) + 1 to 2 OKI M6295 (`forge-oki6295`) ADPCM chips with
  bidirectional main/sound latches, bank switching, and interrupt handshaking.
- **Seibu COP Coprocessor**: Hardware math, trigonometric lookup, bounding-box
  collision, sprite sorting, and palette/tilemap DMA engine shared across
  *Raiden II*, *Raiden DX*, *Zero Team*, and the *Legionnaire* family.
- **Raiden (`raiden`)**: Dual NEC V30 (`forge-v30` `Model::V30`) with SEI80BU /
  SEI8904 decryption, Z80 Seibu sound (YM3812 + OKI6295), 3 tilemaps (BG/FG/TX),
  sprites, and vertical (`Rotate270`) orientation.
- **Raiden II / DX / Zero Team (`raiden2`)**: NEC V30, load-time `r2crypt` ROM
  decryption, Seibu COP, Seibu CRTC, SEI25x sprites, and Z80 Seibu sound
  (YM2151/YM3812 + dual OKI6295).
- **Raiden DX V33 / New Zero Team (`r2dx_v33`)**: NEC V33 (`forge-v30`
  `Model::V33`), Seibu COP, Seibu CRTC, and Z80 Seibu sound.
- **Legionnaire Family (`legionna`)**: MC68000 (`forge-m68000`), Seibu COP,
  Seibu CRTC, SEI021x sprites, and Z80 Seibu sound. Covers *Legionnaire*,
  *Heated Barrel*, *Denjin Makai*, *Godzilla*, *Grain Bow*, and *Seibu Cup
  Soccer*.

## 4. Seibu Kaihatsu 68000 / Z80 Classic Boards (`seibu_classic/`)

Excludes Seibu SPI (Wave 5 i386) and *Seicross* (Nichibutsu hardware in
`mid90s/`).

- **68000 + Seibu Sound**: *Toki* (`toki`), *Blood Bros.* / *Sky Smasher*
  (`bloodbro`), *Cabal* (`cabal` with trackball/aim support via mouse/pointer,
  analog sticks, and D-pad), *Dynamite Duke* (`dynduke`), *D-Con* / *SD Gundam
  Psycho Salamander* (`dcon`), and *Dead Angle* (`deadang`).
- **Z80 / T5182 / V30 Boards**: *Empire City: 1931* / *Street Fight*
  (`stfight`), *Wiz* / *Kung-Fu Taikun* / *Stinger* / *Scion* (`wiz`), *Air
  Raid* / *Cross Shooter* (`airraid`), *Mustache Boy* (`mustache`), *Panic
  Road* (`panicr`), *Good E Jong* / *Tottemo E Jong* (`goodejan`), *Knuckle
  Joe* (`kncljoe`), *The Lost Castle in Darkmist* (`darkmist`), and *Metal
  Freezer* (`metlfrzr`).
  The T5182 sound boards mix the YM2151 at MAME's routes: both outputs at 1.0 on
  *Darkmist* and *Panic Road*, at 0.5 on *Mustache Boy* and *Metal Freezer* (gains 2048
  and 1024, set against MAME's measured level).

## 5. Toaplan 2 GP9001 / NEC V25 / HD647180X Boards (`toaplan_v30/`)

Reuses `Gp9001`, `Gp9001Gfx`, and `ToaplanTxTilemap` from
`crates/cab-drivers/src/shmup16/toaplan/raizing/` while adding NEC V25
(`forge-v30` `Model::V25` with opcode-only decryption via `Bus::fetch_op_u8`
and internal ports `P0`/`P1`/`P2`/`PT`), Hitachi HD647180X (Z180 MMU + PRT
timers + parallel ports over `forge_z80::Cpu::new_z180()`), and a 93C46 x16
Microwire serial EEPROM (`eeprom93c46.rs`).

| Driver ID | Hardware Family | Representative Titles | Parents / Sets |
|---|---|---|---|
| `dogyuun` | M68000 12.5 MHz + V25 (`NITRO`) + 2x GP9001 + YM2151 + OKI6295 (`dogyuunto`: Z80) | *Dogyuun* | 1 / 5 |
| `fixeight` | M68000 16 MHz + V25 (`TS001TURBO`) + GP9001 + TxRAM + YM2151 + OKI6295 + 93C46 EEPROM | *FixEight* (14 regions + Shine bootleg) | 1 / 15 |
| `vfive` | M68000 10 MHz + V25 (`NITRO`) + GP9001 + YM2151 | *Grind Stormer*, *V-Five* | 1 / 3 |
| `batsugun` | M68000 16 MHz + V25 (unencrypted) + 2x GP9001 (GAL16V8B priority mixer) + YM2151 + OKI6295 | *Batsugun*, *Batsugun Special Version* | 1 / 7 |
| `kbash` | M68000 16 MHz + ROM V25 (`NITRO`) + GP9001 + YM2151 + OKI6295 (`kbash2`: 2x OKI6295) | *Knuckle Bash*, *Knuckle Bash 2* | 2 / 4 |
| `ghox` | M68000 10 MHz + HD647180X + GP9001 + YM2151 + horizontal paddle/spinner | *Ghox* (spinner and joystick) | 1 / 3 |
| `tekipaki` | M68000 10 MHz + HD647180X + GP9001 + YM3812 | *Teki Paki*, *Whoopee!!* | 1 / 3 |

### Dual-GP9001 Mixing and Controls

- **Dogyuun**: Secondary GP9001 (`gp9001_1`) renders underneath, and any
  non-transparent pixel (`(pen & 0xF) != 0`) from primary GP9001 (`gp9001_0`)
  overrides it.
- **Batsugun**: Both GP9001 VDPs render independently and are combined per
  pixel using the TP-030 U19 GAL16V8B rule comparing bits `10..=7` (`0x0780`)
  when both chips emit opaque pixels.
- **Ghox Paddle Adaptation**: `ghox` maps Mouse/Pointer horizontal delta (`dx`),
  Left Stick X, Right Stick X, D-pad Left/Right, and L1/R1 directly into the
  signed 8-bit paddle delta registers at `0x100000` (P1) and `0x040000` (P2),
  with pointer buttons also wired to P1 fire/action.
- **FixEight 3-Player & Region EEPROM**: All 3 player ports are wired to
  `pads[0..3]`, and each regional set preloads its 128-byte big-endian 93C46
  factory EEPROM image from the optional `"eeprom"` ROM region while persisting
  writes through `ArcadeDriver::nvram()`.

## 6. Savestates and Verification

All board drivers serialize complete CPU, sound chip, custom ASIC, RAM,
palette, latch, EEPROM/NVRAM, and scheduler state through versioned
`forge-state` sections. Final driver/set counts and flagship probe, determinism,
savestate reload, and visual audit results are recorded upon integration.
