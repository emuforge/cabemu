# Data East Arcade Hardware Families

From 1980 through 1995, Data East (DECO) evolved a continuous lineage of 2D arcade
hardware spanning custom encrypted 6502 cabinets, the magnetic-tape DECO Cassette
System, dual-6809 and early 68000 boards (DEC8, Karnov, DEC0), and the modular
16-bit DECO16 platform built around Motorola MC68000, Hudson HuC6280, and custom
tilemap, sprite, palette, and protection ASICs.

In `cabemu`, all non-ARM Data East hardware families live in
`crates/cab-drivers/src/dataeast/` (`#![forbid(unsafe_code)]`, deterministic
stepping, native-rate resampled audio, and full `forge-state` serialization):

- **Classic 6502, DECO16, and DECO Cassette** (`dataeast::classic_cass`):
  *Burger Time*, *Bump 'n' Jump* (*Burnin' Rubber*), *Lock 'n' Chase*, *Zoar*,
  *Minky Monkey*, *Disco No. 1*, *Scrambled Egg*, *Dommy*, *Liberator* /
  *Boomer Rang'r* / *Kamikaze Cabbie*, *18 Holes Pro Golf*, and the DECO Cassette
  System library (*Burger Time*, *Bump 'n' Jump*, *Lock 'n' Chase*, *Graplop*,
  *Pro Bowling*, *Pro Golf*, *Boulder Dash*, *Highway Chase*, *Astro Fantasia*,
  *Super Astro Fighter*, *Cluster Buster*, *Tornado*, *Mission-X*, *Pro Soccer*,
  *Zeroize*, *Skater*, *Flying Ball*, and companion cassette releases).
- **DEC0, DEC8, Karnov, and mid-1980s boards** (`dataeast::dec0_dec8`):
  DEC0 (*RoboCop*, *Bad Dudes vs. Dragonninja*, *Sly Spy* / *Secret Agent*,
  *Midnight Resistance*, *Heavy Barrel*, *Hippodrome* / *Fighting Fantasy*,
  *Birdie Try*, *Boulder Dash*), DEC8 (*Gondomania*, *Psycho-Nics Oscar*,
  *Super Real Darwin*, *The Real Ghostbusters*, *Cobra-Command*, *Last Mission*,
  *Shackled* / *Breywood*, *Captain Silver*, *Garyo Retsuden*, *Makyosen*),
  *Karnov* / *Wonder Planet* / *Chelnov*, *Stadium Hero*, *Act-Fancer* /
  *Trio The Punch*, *The Deep*, *Break Thru* / *Darwin 4078*, *Shoot Out*,
  *Side Pocket*, *Pocket Gal*, *Express Raider*, *Karate Champ*, *Metal Clash*,
  *Competition Golf*, *Fire Trap*, *King of Boxer* / *Ring King*, *Chanbara*,
  and *B-Wings* / *Zaviga*.
- **DECO 16-bit 68000 boards** (`dataeast::deco16_68k`):
  *Caveman Ninja* / *Joe & Mac*, *RoboCop 2*, *Edward Randy*, *Mutant Fighter* /
  *Death Brade*, *Rohga: Armor Force* / *Wolf Fang*, *Wizard Fire* / *Dark Seal 2*,
  *Nitro Ball*, *Schmeiser Robo*, *Crude Buster* / *Two Crude*, *Dark Seal* /
  *Gate of Doom*, *Desert Assault* / *Thunder Zone*, *Boogie Wings* /
  *The Great Ragtime Show*, *Diet Go Go*, *Funky Jet*, *Sotsugyo Shousho*,
  *Lemmings*, *Vapor Trail* / *Kuhga*, *Super Burger Time*, *China Town*,
  *Tumble Pop*, the *Tumble Pop* bootleg/derivative family (*Jump Kids*,
  *Pang Pang*, *Fancy World*, *Metal Saver*, *Choky! Choky!*, *Wonder League Star*,
  *Hatch Catch*, *Super Trio*, etc.), *Mad Motor*, *Double Wings*, *Super Shanghai
  Dragon's Eye*, *Pocket Gal Deluxe*, and *Dream Ball*.

(ARM-based DECO32, DECO 156, and DECO MLC boards are tracked separately.)

## Shared Data East custom ASICs

Shared Data East custom silicon lives in `crates/cab-drivers/src/dataeast/shared/`
with complete `forge-state` serialization:

| Module | ASIC / Chip | Function | Used by |
|---|---|---|---|
| `deco16ic.rs` | DECO 55 / 56 / 74 / 141 | Dual 4bpp playfield tilemap generator (8x8 or 16x16 tiles, 32x32 to 64x64 maps, simultaneous row and column scroll, optional 8bpp dual-layer combine) | All DECO16 68000 boards |
| `decospr.rs` | DECO 52 / 71 | 16-bit 16x16 chained sprite generator supporting standard format, alternate multi-tile format (*Mutant Fighter*), raw sprite bitmap mixing, alpha copy, and bootleg variants | DECO16 68000 and `tumbleb` boards |
| `decbac06.rs` | DECO BAC06 | Single-layer 4bpp playfield generator (8x8 or 16x16, 4x1 / 2x2 / 1x4 shapes, row/col scroll, column-major mode, VRAM banking) | DEC0, DEC8, *Stadium Hero*, *Act-Fancer*, *Mad Motor*, *The Deep*, *Pocket Gal* |
| `decmxc06.rs` | DECO MXC06 | Chained multi-width/height 16x16 sprite generator with priority masking and *Automat* bootleg format | DEC0, DEC8, *Stadium Hero*, *Act-Fancer*, *The Deep*, *Mad Motor*, *Vapor Trail* |
| `deckarn.rs` | DECO Karnov Sprites | 16x16 and 16x32 vertical-chained sprite generator | *Karnov*, *Wonder Planet*, *Chelnov*, DEC8 (*Gondomania*, *Last Mission*, *Shackled*, *Captain Silver*, *Super Real Darwin*) |
| `deco_ace.rs` | DECO 99 "ACE" | Double-buffered 2048-entry 24-bit palette RAM, per-layer/object alpha table, and multiplicative/additive hardware fade | *Boogie Wings* |
| `deco_prot.rs` | DECO 104 / DECO 146 | Address-remapping protection ASIC, dual-bank scratchpad RAM with nibble-reordering / XOR / NAND transforms, I/O port router, and host-to-sound latch | *Caveman Ninja*, *Rohga*, *Wizard Fire*, *Boogie Wings*, *Diet Go Go*, *Funky Jet*, *Nitro Ball*, *Double Wings*, *Pocket Gal DX*, *Super Shanghai* |
| `deco_crypt.rs` | DECO 56 / 74 / 102 | Block-based 0x800-word GFX ROM decryption (56/141 and 74 tables) and encrypted MC68000 opcode/data ROM decryption (DECO 102) | *Mutant Fighter*, *Rohga*, *Tumble Pop*, *Wizard Fire*, *Funky Jet*, *Boogie Wings*, *Diet Go Go*, *Double Wings*, *Pocket Gal DX* |
| `deco_irq.rs` | DECO IRQ Controller | Programmable scanline raster IRQ (`IPL 3` / `IPL 4`) and VBlank IRQ (`IPL 5`) controller | *Caveman Ninja*, *Rohga*, *Crude Buster*, *Dark Seal*, and sibling DECO16 boards |
| `deco_audio.rs` | HuC6280 Sound PCB | Shared Hudson HuC6280 (`forge-huc6280`) + YM2151 + optional YM2203 + 1 or 2 OKI MSM6295 + HuC6280 PSG sound subsystem | DECO16 68000 and DEC0 boards |
| `gfx.rs` | DECO RM-C3 & Input | RM-C3 resistor-weighted 12-bit color DAC (`220`, `470`, `1k`, `2.2k` ohm weights: `0x0E`, `0x1F`, `0x43`, `0x8F`), planar tile decoder, and `TrackballState` | All families |

## Classic 6502, DECO16, and DECO Cassette System

### Burger Time hardware (`btime`)

Early Data East 6502 boards pair a custom opcode-encrypted 6502 main CPU (`forge-deco16`
configured for DECO CPU-7 or DECO 222 bit-swapping, or unencrypted 6502 on variants)
with a 6502 audio CPU driving two AY-3-8910 (`forge-ym2149`) sound generators. Video
combines a scrollable tiled playfield (or background ROM layer on *Burger Time* and
*Bump 'n' Jump*), an 8x8 foreground character layer, 16x16 hardware sprites, and
color PROM or palette RAM decoding.

### Clean-room DECO Cassette loader HLE (`decocass`)

The physical DECO Cassette System loads encrypted program and graphics blocks from an
audio cassette tape into battery-free motherboard RAM through a 4 KiB BIOS ROM
(`decocass.zip`) and a per-game hardware security dongle (Types 1 through 5 and
no-dongle boards).

In `cabemu`, `dataeast::classic_cass` implements a clean-room DECO Cassette loader
HLE so no external `decocass.zip` BIOS archive is required:

- On reset, the HLE decodes the cassette tape image and applies the game's exact
  hardware dongle decryption transform (Types 1, 2, 3, 4, 5, and unencrypted).
- Decrypted main CPU code, sound CPU code, tile/object graphics, and color data are
  loaded directly into motherboard RAM.
- A minimal clean-room 6502 vector trampoline in `$F000-$FFFF` bridges hardware
  `RESET`, `NMI`, and `IRQ` vectors into the loaded game's RAM vectors while
  preserving the standard DECO Cassette I/O, video, watchdog, and dual-AY-3-8910
  sound hardware registers.
- The HLE has no 8041 program. On a board without a dongle, a command written to
  `$E501` leaves 0 in the 8041 data register that `$E500` reads (else `$FF`): *Flying
  Ball* sends command 0 after its load and jumps back to the loader at `$F000` unless it
  reads 0. This answer is inferred from what the game checks, not from the 8041's program.

### Liberator and 18 Holes Pro Golf (`liberate`, `progolf`)

- **`liberate`** (*Liberator*, *Boomer Rang'r*, *Kamikaze Cabbie*): DECO16 custom
  6502 main CPU (`forge-deco16`, including `VBL` `$8F` and auxiliary I/O instructions),
  6502 + dual AY-3-8910 sound board, 3bpp/4bpp playfield and sprite hardware.
- **`progolf`** (*18 Holes Pro Golf*): DECO 222 encrypted 6502 main CPU, 6502 + dual
  AY-3-8910 audio, and 256x240 vertical display.

## DEC0, DEC8, Karnov, and mid-1980s architectures

### DEC0 (`dec0`)

DEC0 combines a Motorola MC68000 main CPU (10 MHz to 12 MHz) with three `BAC06`
playfield generators, an `MXC06` sprite generator, 12-bit/24-bit color RAM, and a
HuC6280 (or Z80 on bootlegs) sound board running Yamaha `YM2203`, `YM3812`, and
`OKI MSM6295` or `MSM5205` ADPCM. Games carrying an Intel 8751 protection MCU
(*Bad Dudes*, *RoboCop*, *Hippodrome*, *Birdie Try*, *Boulder Dash*) run either the
8751 MCU (`forge-mcs51`) or exact bus-level protection handshake handling matching
hardware behavior.

### DEC8 (`dec8`) and Karnov (`karnov`)

- **DEC8** runs dual Motorola MC6809 CPUs (or MC6809 + 6502) with `YM2203`, `YM3526` /
  `YM3812`, and `MSM5205` audio, `DECO RM-C3` color DACs, and either `BAC06` + `MXC06`
  (*The Real Ghostbusters*, *Psycho-Nics Oscar*, *Cobra-Command*) or `DecoKarnSprites`
  (*Gondomania*, *Super Real Darwin*, *Last Mission*, *Shackled*, *Captain Silver*).
- **DEC8 NMI gate** (*Gondomania*, *Garyo Retsuden*, *The Real Ghostbusters*,
  *Meikyuu Hunter G*): the main CPU's NMI is VBLANK gated by bit 1 of the bank
  register. A change of the gate and the start of VBLANK both reach the NMI one
  instruction late, while the VBLANK bit of `$3803` reads at once (MAME `dec8.cpp`).
  Ghostbusters waits for that bit in a loop that the VBLANK NMI handler outlasts, so
  the loop sees VBLANK only in that instruction.
- **Karnov** (*Karnov*, *Wonder Planet*, *Chelnov*) pairs an MC68000 main CPU with a
  6502 + `YM2203` + `YM3526` sound CPU, 16x16 background + 8x8 foreground tilemaps,
  `DecoKarnSprites`, and `RM-C3` resistor-weighted color PROMs.

### Mid-1980s single-board titles

- **Z80 / dual-Z80 / triple-Z80 boards**: *Karate Champ* (`kchamp`: dual Z80, 2x
  AY-3-8910, MSM5205 ADPCM), *King of Boxer* / *Ring King* (`kingofb`: triple Z80,
  3x AY-3-8910, DAC), *Fire Trap* (`firetrap`: dual Z80 + 6502 + YM2203 + MSM5205),
  *The Deep* (`thedeep`: Z80 + 6502 + YM2203 + BAC06 + MXC06).
- **M6809 and encrypted-6502 boards**: *Break Thru* / *Darwin 4078* (`brkthru`),
  *Side Pocket* (`sidepckt`), *Metal Clash* (`metlclsh`), *Competition Golf*
  (`compgolf`), *Chanbara* (`chanbara`), *B-Wings* / *Zaviga* (`bwing`), *Shoot Out*
  (`shootout`), *Pocket Gal* (`pcktgal`), *Express Raider* (`exprraid`), *Act-Fancer* /
  *Trio The Punch* (`actfancr`, HuC6280 main CPU), and *Stadium Hero* (`stadhero`).

## DECO 16-bit 68000 architecture

DECO16 standardizes the late-1980s and early-1990s Data East PCB around:

| Subsystem | Chip | Typical Clock | Role |
|---|---|---|---|
| Main CPU | MC68000 (`forge-m68000`, DECO 59 or encrypted DECO 102) | 14.0 MHz (12.0 to 16.0 MHz) | Main game logic, video RAM, sprite DMA, DECO 104/146 I/O |
| Sub CPU (optional) | Second MC68000 | 14.0 MHz | Shared-RAM coprocessor (*Desert Assault* / *Thunder Zone*) |
| Sound CPU | HuC6280 (`forge-huc6280`), Z80 (`forge-z80`), or PIC16C57 (`forge-pic16c5x`) | 3.58 MHz (HuC6280) / 4.0 MHz (Z80) | Music/SFX sequencer, soundlatch IRQ handler |
| Audio chips | `YM2151` + optional `YM2203` + 1 or 2 `OKI MSM6295` + HuC6280 PSG | 3.58 MHz FM / 1.0 to 1.5 MHz OKI | 8-channel stereo FM, 4-bit ADPCM voice/SFX, optional 6-ch wavetable PSG |
| Tilemaps | 1 or 2 `DECO 55/56/74/141` (`Deco16Ic`) | 256x240 or 320x240 @ ~58 Hz | Up to 4 playfields with row/column scroll and 8bpp combine |
| Sprites | 1 or 2 `DECO 52/71` (`DecoSpr`) | Buffered per-frame DMA | 16x16 chained sprites with priority and alpha mixing |
| Palette | 24-bit xBGR888 RAM or `DECO 99 ACE` (`DecoAce`) | 2048 entries | Direct 24-bit color or DMA-buffered hardware alpha and fade |

## Modern gamepad and cabinet control adaptation

All Data East drivers map non-standard arcade hardware controls onto standard modern
gamepads and keyboard/mouse input with zero manual remapping:

- **Rotary joysticks** (*Heavy Barrel*, *Midnight Resistance*, *Gondomania*): Left Stick / D-pad moves. As
  on SNK's boards, a step to the next of the 12 notches turns the player an eighth of a turn from where he
  faces, and the notch by itself means nothing. So the Right Stick turns the grip until the byte in
  which the game keeps the player's direction agrees with it (`cab_board::rotary`): for players 1 and 2
  at `$66` and `$AA` of *Heavy Barrel*'s work RAM, `$21BC` and `$2238` of *Midnight Resistance*'s (`$21BE` and
  `$223A` in `midresj`), each 0 to 28 by 4, and `$7D` and `$7F` of *Gondomania*'s, 0 to 7; 0 is up and all
  count clockwise. `L1` (`BTN5`) or `BTN3` and `R1` (`BTN6`) or `BTN4` turn it by a notch. `midres2`
  takes no notice of the joystick's grip and turns the player with `BTN3`.
- **Twin-stick fighting controls** (*Karate Champ*): Left Stick / D-pad controls the
  left stick; Right Analog Stick and the 4-way face-button diamond (`BTN4` North = Up,
  `BTN1` South = Down, `BTN3` West = Left, `BTN2` East = Right) control the right
  stick.
- **Trackballs** (*Lemmings*, *Birdie Try*): Mouse / pointer motion, Left and Right
  Analog Sticks, and D-pad all feed the hardware quadrature counters via
  `TrackballState`.

## Savestate layout

Every Data East driver implements `ArcadeDriver::state` using `forge-state`, saving
and restoring all CPU cores (`forge-m68000`, `forge-huc6280`, `forge-m6809`,
`forge-6502`, `forge-deco16`, `forge-z80`, `forge-mcs51`, `forge-pic16c5x`), all RAM
and buffered sprite/palette arrays, custom ASIC registers (`Deco16Ic`, `DecoSpr`,
`DecoBac06`, `DecoMxc06`, `DecoKarnSprites`, `DecoAce`, `DecoProtChip`, `DecoIrq`),
sound chips and fractional resampler accumulators, and rotary/trackball state.

## References

Board schematics, ROM manifests, custom ASIC register layouts, and decryption tables
are derived from audited MAME `mame0289` sources (`BSD-3-Clause`, and `GPL-2.0+` for
`decocass*.cpp` compatible with `cabemu`'s `GPL-3.0-or-later`). All CPU and sound
chip cores live in `emuforge/forge` under `MPL-2.0` and were written clean-room from
public datasheets.
