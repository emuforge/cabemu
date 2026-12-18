# Expanded Golden Age & Classic 80s Arcade Boards

This document covers the Wave 2E-2 extended classic board families in
`crates/cab-drivers/src/classic_ext/`, spanning Wave 1 hardware family
completers (Galaxian / Scramble / Super Cobra / Fast Freddie, Pac-Man / Pengo /
Jr. Pac-Man, Donkey Kong Jr. / DK3 / Radar Scope, Williams 1st-Gen extended,
Namco Galaga-family Dig Dug / Xevious / Bosconian, Midway 8080 B&W, and Atari
Centipede-family Millipede / Warlords) alongside classic early-1980s pillars
(Bally Midway MCR 1/2/3/68k and Astrocade, Nintendo Mario Bros. / Popeye /
Space Firebird, Sega Vic Dual / Zaxxon / Turbo, Amstar Phoenix / Tehkan Pleiads,
Jaleco Naughty Boy / Pop Flamer, and Nichibutsu Crazy Climber / Crazy Kong).

## Nintendo Extended (`dkong_ext`, `mario`, `popeye`, `spacefb`)

### Donkey Kong Jr., Donkey Kong 3, Radar Scope, and Conversions (`dkong_ext`)

- **Donkey Kong Jr. (`dkongjr`)**: Zilog Z80 (`forge-z80`, 3.072 MHz) with
  non-contiguous interleaved program ROMs (`ROM_CONTINUE` chunk unpack map),
  Intel 8257 DMA (`$7800-$780F`, triggered via `$7D85`), Intel 8035 sound MCU
  (`forge-mcs48`, 6 MHz) reading 5-bit sound commands from `ls174.3d` (`$7C00`),
  virtual Port 2 handshaking (`ls259.4h` / `dev_6h`), and discrete walk, jump,
  climb, land, and fall sound circuits (`dkong_a.cpp`).
- **Donkey Kong 3 (`dkong3`)**: Zilog Z80 at 4 MHz (`8 MHz / 2`) with Zilog
  Z80-DMA at I/O port `$00` (triggered via `$7E85`), 12-bit inverted resistor
  palette PROMs (`dkc1-c.1d` / `dkc1-c.1c`), and **dual Ricoh RP2A03** sound
  CPUs (`forge-6502` `Variant::Ricoh2A03` at 1.789773 MHz, each with full 5-channel
  NES APU: 2x pulse, triangle, noise, DMC + direct `$4011` DAC, hardware
  `$4000-$4017` RAM write-conflict tap, and VBlank NMI on both CPUs), resampled
  via `AudioMixer::mix_resampled_mono`.
- **Radar Scope (`radarscp`) and DK Conversions**: Z80 (`radarscp`, `pestplce`,
  `drakton`, `strtheat`), whose program ROM Epos's board decodes four ways, picked by a
  counter that each I/O read steps (`init_drakton`, `epos_decrypt_rom`), and Signetics 2650 (`forge-s2650` at 1.536 MHz: `hunchbkd`,
  `herodk`, `sbdk`, `shootgal`, `8ballact`, `herbiedk`, `spclforc`). The 2650 reaches the
  board through `s2650_map` (RAM at `$1600` and `$1C00`, I/O at `$1400-$15FF`, sprites at
  `$1000`, video at `$1800`, mirrored every `$2000`), takes VBlank's interrupt (vector
  `$03`), reads VBlank on SENSE (inverted on the `herbiedk` boards), and reads its
  protection on extended ports 0 and 1 (a loopback latch written by `WRTD` and the FLAG
  line). The 8257 reaches the 2650's space through the conversion's PROM.
- **Frames**: 384 x 264 at 6.144 MHz; each frame starts as VBlank starts, with the Z80's
  NMI or the 2650's interrupt. The 8257 holds the Z80 off the bus 8 cycles a byte.

### Mario Bros. and Masao (`mario`)

- **Main CPU & DMA**: Zilog Z80 at 4 MHz (`8 MHz / 2`), Zilog Z80-DMA at I/O
  port `$00` (`$7E85` RDY trigger), vertical scroll register `$7D00` (`+17`),
  32x32 2bpp tilemap (`gfx1`), 16x16 3bpp sprites (`gfx2`), and 256-entry
  inverted palette PROM (`tma1-c-4p.4p`).
- **Sound**: Mitsubishi M58715 MCS-48 MCU (`forge-mcs48` `Model::I8049` at
  11 MHz) with external `soundrom` (`$0000-$0FFF`), bootstrap jump to MB1 when
  `EA = 0`, 8-bit DAC on `MOVX`, and discrete Mario/Luigi walk (`$7C00`/`$7C80`)
  and skid (`$7F07`) circuits (`nl_mario.cpp`). `masao` uses a Z80 sound sub-CPU
  with an AY-3-8910 (`forge-ym2149`).

### Popeye and Sky Skipper (`popeye`)

- **Main CPU & Protection**: Zilog Z80 at 4 MHz with TPP2 (`popeye`, `popeyeu`,
  `popeyef`) and TNX1 (`skyskipr`, `popeyej`, `popeyejo`) address/data bitswap
  ROM decryption, shift-register protection ALU (`$E000-$E001`), and VBlank NMI
  enable latched from bit 0 of the Z80 refresh address (`I` register bit 0).
- **Video & Audio**: 512x448 visible display (`59.94 Hz`, horizontal) combining
  a scrollable 4bpp background RAM layer, 64-slot scanline-evaluated 16x16 2bpp
  sprites (`gfx2`, DMA-copied from `$8C00-$8E7F` at VBlank), and 2x-scaled 8x8
  1bpp foreground characters (`gfx1`). Audio is driven by an AY-3-8910
  (`forge-ym2149`, 2 MHz) with Port A reading `DSW0` + multiplexed `DSW1` bit
  selected by Port B.

### Space Firebird (`spacefb`)

- **Hardware**: Zilog Z80 at 4 MHz with dual IM0 interrupts per frame (`RST 08`
  at scanline `$80`, `RST 10` at scanline `$F0`), Intel 8035 sound MCU driving
  an 8-bit DAC plus discrete ship-fire, enemy-kill, and explosion SFX, double-width
  512x224 (`Rotate270`) sprite/bullet renderer, and 17-bit LFSR starfield.

## Phoenix / Pleiads, Naughty Boy / Pop Flamer, and Crazy Climber

### Amstar Phoenix / Tehkan Pleiads (`phoenix`)

- **CPU & Video**: Intel 8085A (`forge-i8080`, 2.75 MHz) polling VBlank on
  `DSW0` bit 7 (no interrupts), dual-page 4 KiB VRAM (`$4000-$4FFF`), scrolled
  2bpp background + 2bpp foreground tilemaps (`256x208`, `Rotate90`), and
  resistor-weighted color PROM palettes (`bitswap<7>` / `bitswap<8>`).
- **Audio**: Ported MAME `phoenix_a.cpp` / `pleiads.cpp` 18-bit CD4006 EXNOR
  polynomial noise with C24 (`6.8 uF`) and C25 (`47 uF`) RC charge/discharge
  envelopes, dual NE555 sweep/divider effects, and `tms36xx.cpp` MM6221AA
  melody synthesizer (Fur Elise / Romance de Amor) on `phoenix` / TMS3615
  4-voice organ on `pleiads` (`survival` uses AY-3-8910).

### Jaleco Naughty Boy / Pop Flamer (`naughtyb`)

- **Hardware**: Zilog Z80 at 3 MHz (`12 MHz / 4`), Coin1 rising-edge NMI,
  polled VBlank on `DSW0` bit 7, 288x224 (`Rotate90`) split scrolled/fixed dual
  2bpp tilemap, Pop Flamer protection register (`$9000`), and TMS3615 +
  18-bit polynomial noise discrete audio.

### Nichibutsu Crazy Climber / Crazy Kong / River Patrol (`cclimber`)

- **CPU & Encryption**: Zilog Z80 at 3.072 MHz (`18.432 MHz / 6`) with VBlank
  NMI (`$A000` latch bit 0); frames of 51,200 cycles (60 Hz), 60.57 Hz on Swimmer,
  Guzzler and Au, each starting with VBlank. 1 KiB of work RAM at `$8000` (2 KiB on
  Swimmer's boards, whose sound Z80 at 2 MHz takes an NMI every 8,192 cycles). Separate M1 opcode fetch decryption (`Bus::fetch` vs
  `Bus::read`) supports `cclimber` decryption PROMs alongside `ckongb`, `dking`,
  and `rpatrol` XOR schemes.
- **Yamato**: Sega's 315-5018 encrypted Z80 at 3 MHz (opcodes and data decoded apart), 4 KiB
  of RAM at `$6000`, a background of 128 colours from the gradient ROM (bank from latch bits
  3, 5 and 6), a 12-bit character palette, and a 1.5 MHz sound Z80 that polls two latches
  and drives two AY-3-8910s.
- **Le Bagnard (`bagmanf`)**: a bootleg on Crazy Kong hardware with its own decoding
  (`bagmanf_map`): inputs at `$8000`, `$8800` and `$9800`, no work RAM at `$8000`, sprites at
  `$9800-$981F`, colour RAM at `$9820-$9BFF`, column scroll at `$FFE0`, and VBlank holding
  `/INT` until acknowledged instead of pulsing `/NMI`. MAME 0.289 makes it a clone of `bagman`, whose
  archive holds its first program ROM; `bagman` is not emulated yet (Wave 5), so the set loads only
  with that ROM in its own archive.
- **Video & Audio**: 256x224 (`Rotate90`) 32x32 column-scrolled 2bpp playfield
  (`$9800-$981F`), 128x128 big sprite (`$8800-$88FF`), and 8 hardware 16x16
  sprites (`$9880-$989F`). Audio combines an AY-3-8910 (`forge-ym2149`,
  1.536 MHz) with Crazy Climber's TTL 4-bit voice sample ROM playback
  (`shared/cclimber_a.cpp`, driven by AY Port A/B start/loop addresses, sample
  rate `$A800`, volume `$B000`, and trigger latch `$A004`).
- **Modern Gamepad Adaptation**: Crazy Climber maps twin-stick climbing controls
  to Left Stick / D-pad (left stick) and Right Stick / 4-way face-button diamond
  (`BTN4` Up, `BTN1` Down, `BTN3` Left, `BTN2` Right) for the right stick.

## Sega Classic Boards (`vicdual`, `zaxxon`, `turbo`)

### Sega Vic Dual (`vicdual`)

- **Hardware**: Zilog Z80 at 1.933 MHz (`15.46848 MHz / 8`), 1 KiB tile VRAM,
  2 KiB dynamic 1bpp character RAM (`$8800-$8FFF`), color PROM per 32-char block
  with palette banking. Frames of 32,226 cycles (123 a line, 262 lines) start with
  VBlank. Each machine of `vicdual.cpp` keeps its own ROM and RAM decoding and I/O
  (logic-gate selects or decoded ports, the write bits for coin status, palette bank
  and sound); input ports come from `vicdual_ports.tsv` (MAME 0.289's defaults and
  input bits), with the signals each set wires in: 64V, VBlank and composite blank as
  the beam stands when the Z80 reads, the 500 Hz timer, coin status and the lives
  settings. A coin pulses the Z80's reset and holds the coin switch for 70 ms; a write
  sets coin status and the switch opening clears it. Depthcharge runs an Intel 8080
  (`forge-i8080`) in place of the Z80.
- **Audio**: `carnival` runs an Intel 8035 (`forge-mcs48`, 3.579545 MHz)
  driving an AY-3-8912 (`forge-ym2149`, 1.193182 MHz) or 3-channel Intel 8253
  PIT (`carnivalb`) plus discrete rifle, clang, duck, pipe, and bonus SFX.
  `headon` and siblings drive discrete car engine, screech, crash, and bonus SFX.

### Sega Zaxxon and Congo Bongo (`zaxxon`)

- **Hardware**: Zilog Z80 at 3.043 MHz (`24.344 MHz / 8`), 11-bit diagonal
  isometric background scroll (`tilemap_dat` + 3bpp `gfx_bg`), 32x32 3bpp
  sprites (`gfx_spr`), 8x8 2bpp foreground overlay (`gfx_tx`), and latched coin
  inputs (`mainlatch[0]`). Frames of 50,688 cycles start with VBlank's interrupt, which
  stays asserted until the game clears INTON. Congo Bongo has its own map (4 KiB of RAM at
  `$8000`, video and colour RAM at `$A000`, I/O at `$C000`) and a sprite DMA custom that
  copies four-byte sprites from RAM to sprite RAM and holds the CPU 5 cycles a sprite.
- **Audio**: `zaxxon` drives an i8255 PPI (`$E03C-$E03F`) into discrete ship
  engine, missile, laser, battleship, explosion, cannon, shot, and alarm SFX
  (`zaxxon_a.cpp`). `congo` uses a Z80 sound sub-CPU driving dual TI SN76489
  PSGs (`forge-sn76489`) resampled via `AudioMixer::mix_resampled_stereo`.

### Sega Turbo, SubRoc-3D, and Buck Rogers (`turbo`)

- **Hardware**: Zilog Z80 at 5 MHz (`20 MHz / 4`), VBlank IRQ, four i8255 PPIs
  (`$F800-$FBFF`), i8279 keyboard/display controller (`$FC00-$FC01`), and Sega's
  PROM-driven hardware rasterizer (`turbo_v.cpp`: `pr1114`-`pr1123` road/area,
  foreground, priority mux, collision detection `pr1116`, and 8-level VCO
  X/Y-scaled sprite engine).
- **Audio & Modern Gamepad Controls**: PPI2 ports A/B/C drive engine RPM,
  traffic engine, ambulance siren, tire screech/spin, crash, and chime triggers.
  Turbo plays on the driving layout (`cab_board::drive`,
  [using](../using.md#driving-games)): the stick turns the endless wheel as far as it is
  pushed, `R2`/`A` is the gas (encoded into Turbo's inverted 2-bit optical Gray code; the
  cabinet has no brake), and `R1` changes the Low/High Gear Shift lever (`L1` is Low).

## Bally Midway MCR 1/2/3/68k and Astrocade (`bally/`)

- **MCR 1/2/3 (`bally_mcr`)**: Zilog Z80 (`forge-z80`, 2.5-5 MHz) with Z80 CTC
  IM2 timers on the Z80 daisy chain (a channel in service holds off lower ones until
  `RETI`, which the CTC reads off the data bus), frames of 30 Hz on the clock's grid,
  tilemap + 16x16/32x32 sprite engine, and authentic Bally Midway
  sound boards with **zero external `midssio.zip` dependency**: SSIO (Z80 + dual
  AY-3-8910 `forge-ym2149` + duty-cycle volume curve), Cheap Squeak Deluxe
  (`forge-m68000` + PIA + 10-bit DAC), Turbo Cheap Squeak (`forge-m6809` + PIA +
  DAC), Squawk & Talk (`forge-m6800` + dual PIA + DAC), and Sounds Good
  (`forge-m68000` + PIA + DAC).
- **MCR 68k and Zwackery (`bally_mcr68`)**: Motorola 68000 (`forge-m68000`) with
  MC6840 PTM, MCR68 / Zwackery tilemap and sprite hardware, and Sounds Good,
  Turbo Cheap Squeak, Cheap Squeak Deluxe, or System 11B/C Background Sound
  (`forge-m6809` + PIA + `forge-ym2151` + `forge-hc55516` CVSD + MC1408 DAC).
- **Astrocade (`bally_astrocde`)**: Zilog Z80 (`forge-z80`) with Bally Astrocade
  Magic shifter/ALU + Pattern Board blitter, 3-voice/vibrato/noise custom sound
  chip, Seawolf II discrete stereo SFX, and clean-room 1980 datasheet 64-phoneme
  Votrax SC-01 speech synthesis (`gorf`, `wow`, `seawolf2`, `spacezap`, `robby`;
  zero external `votrax.zip` required).
- **Modern Gamepad Controls**: `tron` / `dotron` spinner maps to `L1`/`R1` +
  Right Stick + Mouse/Pointer; `spyhunt`, `turbotag`, `spyhunt2`, `maxrpm` and
  `demoderb` play on the driving layout ([using](../using.md#driving-games)): wheel on the
  stick, gas on `R2`/`A` (Demolition Derby's reverse on `L2`/`B`), Spy Hunter's and Turbo
  Tag's Low/High lever and Max RPM's and Spy Hunter II's gears on `R1`/`L1`, and the weapons
  on `X`, `Y`, `B` and `L2` (these have no brake; Spy Hunter's weapons van stays on Start);
  `powerdrv` keeps its own buttons; 49-way joystick
  and trackball titles map to Left Stick analog + Mouse/Pointer + D-pad.

## Wave 1 Board Family Completers (`wave1/`)

- **Galaxian / Scramble / Super Cobra / Fast Freddie (`galaxian_ext`, `scramble_ext`, `scobra_ext`, `fastfred`)**:
  Remaining `galaxian.cpp`, `scramble.cpp`, `scobra.cpp`, and `fastfred.cpp`
  board variants (`mooncrst`, `amidar`, `scobra`, `uniwars`, `pisces`, `turtles`,
  `tazmania`, `anteater`, `rescue`, `minefld`, `losttomb`, `jumpbug`, `flyboy`,
  `boggy84`, and Signetics 2650 sub-boards via `forge-s2650`), with AY-3-8910
  (`forge-ym2149`) and discrete Galaxian/Konami audio.
  - Checkman's sound command pulses the sound Z80's `/NMI`, and VBLANK holds its
    `/INT`; Checkman (alternate) and Dingo take the same `/NMI`, read the latch
    through the AY's port A, and get `/INT` every 8 scanlines.
  - Scorpion's protection sits on port C of the second 8255: bit 5 low clears a
    shift register, bit 4 low shifts in the inverse of the parity of the register
    under `0xCE29`, and a read returns that bit count.
  - Anteater is a Super Cobra board.
  - VBLANK sets an interrupt flip-flop while the NMI enable is on, and only writing
    0 to the enable clears it; the Z80 takes the NMI on its rising edge, so a
    handler that leaves without clearing it gets no NMI at the next VBLANK.
  - Hunchback Olympic's 2650 runs at a quarter of Hunchback's clock, it draws only
    the upper 64 sprites, and its protection answers 1 to the `REDE` instructions
    at `0x0029` and `0x0A25`.
  - King & Balloon adds a speech board to Moon Cresta's hardware: a Z80 at
    `2.5 MHz` with 8 KB of ROM reads the command latch (`sound | 0xF0`, bits set
    at `0xB000` and `0xB002`) on every port and writes a 4-bit DAC on the same
    ports. `0xB001` enables the main `/NMI`, `0xB003` picks which switch
    (service or speech) `IN0` bit 6 reads, `IN1` bit 5 is the noise line, and
    there are no stars.
  - Harem draws its tilemap opaque: pen 0 shows the colour of each tile, which paints
    the sky, river and sand.
  - Pisces-style tile banking extends tile codes by the whole latched bank byte (bits 8
    up) and sprite codes from bit 6 up. On Moon Cresta boards (Port Man, Sky Base) the
    latch sits at `0xA002`, where the coin lockout was.
  - On the `scramble.cpp` boards (`scramble_ext`) each AY-3-8910 reaches the speaker at 0.16 of
    its level, Hot Shock's at 0.33 and A. D. 2083's at 1.0.
  - Fast Freddie's boards send each AY-3-8910 to the speaker at a quarter of its level, the
    same on Jump Coaster and Boggy '84 with one AY as on the two-AY boards.
  - Strategy X fills each 8-pixel column with the background latches (red `0x7C`, green
    `0x3C`, blue `0x47`), gated by its 32-byte column PROM: bit 1 low passes red and
    green, bit 0 low passes blue.
- **Pac-Man / Pengo / Jr. Pac-Man (`pacman_ext`, `pengo`, `jrpacman`)**:
  Remaining `pacman.cpp` conversions (`crush`, `eyes`, `mrtnt`, `eggor`,
  `jumpshot`, `alibaba`, `ponpoko`, `lizwiz`, `theglobp`, `vanvan`, `pacplus`),
  Sega `pengo` (encrypted Z80 + Namco WSG), and `jrpacman` (scrolling 64-col
  maze + Namco WSG).
- **Namco Galaga-Family, Midway 8080 B&W, and Atari Centipede-Family (`digdug`, `xevious`, `bosco`, `galaga_ext`, `mw8080bw_ext`, `centiped_ext`)**:
  `digdug`, `xevious`, `sxevious`, `bosco`, `battles` (multi-Z80 + Namco custom
  I/O + `forge-namco-wsg`), remaining `8080bw.cpp` sets (`ozmawars`), and
  `milliped` / `warlords` / `mazeinv` / `qwak` (`forge-6502` + dual `forge-pokey`
  + ER2055 EAROM + trackball/paddle mapped to Mouse/Pointer + Left/Right Stick +
  D-pad).
  The Centipede bootlegs with an AY-3-8910 (`centipdb`, `caterplr`, `magworm`) clock it with
  the 6502 at `1.512 MHz`, eight input clocks a step.
- **Williams 1st-Gen and 2nd-Gen Extended (`williams_ext`)**: Remaining
  `williams.cpp` sets (`sinistar`, `splat`, `blaster`, `playball`, `colony7`,
  `mayday`, `alienar`, `spdball`, `lottofun`, `jin`, `mysticm`, `inferno`,
  `joust2`, `tshoot`), featuring Williams Speech Sound Board with `forge-hc55516`
  CVSD speech, S11 OBG (`forge-ym2151` + `forge-hc55516`) on `joust2`, SC1/SC2
  clipped blitters, and full 7x7 49-way Sinistar/Blaster optical stick encoding
  mapped to Left Stick analog + D-pad. *Turkey Shoot*'s positional gun stick takes the
  shared `cab_drivers::gun` aim as `GUNX` (rows) and `GUNY` (columns), `0..=0x3F` in gray code;
  the game draws its own sight, so the core draws none.

## Provenance and Savestates

- Every board driver in `classic_ext/` uses deterministic `forge-state`
  savestates (`Stateful` / `StateIo`), `#![forbid(unsafe_code)]`, native-rate
  audio resampling via `AudioMixer::mix_resampled_mono` / `mix_resampled_stereo`,
  and zero external BIOS archives (`midssio.zip` is not required).
- All hardware behavior, memory maps, discrete sound circuits, and ROM
  manifests are derived solely from audited MAME `mame0289` (`BSD-3-Clause` and
  `GPL-2.0+`) sources recorded in `ATTRIBUTION.md`.
