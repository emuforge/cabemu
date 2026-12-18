# Cave, Kaneko, Toaplan, Video System, Dooyong, and Alpha68k Arcade Families

Wave 2D (`crates/cab-drivers/src/shmup16/`) implements the classic 16-bit
shoot-'em-up and action arcade PCB lineages spanning Cave 1st-Gen 68000 (plus
Atlus 68000 siblings), Kaneko 16 / Snow Bros / EXPRO-02 (plus Kaneko siblings),
Toaplan 1 / Toaplan 2 / Raizing / early Toaplan Z80/68000 boards, and Video
System, Dooyong, and Alpha68k hardware.

Across all four sub-families, Track 2D registers 38 board driver families
covering 131 parent games and 402 ROM sets total, with `#![forbid(unsafe_code)]`,
deterministic `forge-state` savestates, native-rate chip audio resampled via
`AudioMixer::mix_resampled_mono` / `mix_resampled_stereo`, and full modern
gamepad mappings out of the box.

## 1. Cave 1st-Gen 68000 and Atlus 68000 Siblings

Module: `crates/cab-drivers/src/shmup16/cave/` (3 drivers, 21 parents, 63 ROM sets).

| Driver ID | Hardware Family | Representative Titles | Parents / Sets |
|---|---|---|---|
| `cave68k` | Cave 1st-Gen 68000 | *DonPachi*, *DoDonPachi*, *ESP Ra.De.*, *Fever SOS* / *Dangun Feveron*, *Guwange*, *Puzzle Uo Poko*, *Gaia Crusaders*, *Mazinger Z*, *Metamoqester*, *Sailor Moon*, *Hotdog Storm*, *Koro Koro Quest*, *Power Instinct 2*, *Power Instinct Legends*, *Air Gallet* | 18 / 60 |
| `atlus_ohmygod` | Atlus Oh My God! 68000 | *Oh My God!*, *Naname de Magic!* | 2 / 2 |
| `atlus_patapata` | Atlus / NTC Pata Pata Panic 68000 | *Pata Pata Panic* | 1 / 1 |

### Cave 1st-Gen Architecture

- **Main CPU**: Motorola MC68000 (`forge-m68000`) at 16.0 MHz on most boards
  (14.318 MHz on *Power Instinct 2* / *Legends*, 28.0 MHz / 2 on *Mazinger Z* /
  *Metamoqester* / *Sailor Moon*, and 16.0 MHz on *Guwange* / *ESP Ra.De.* /
  *DoDonPachi*).
- **Video ASICs** (`cave/video.rs`):
  - **Tilemap generator (`038` / `9310` / `9410`)**: 1 to 4 scrolling tilemap
    layers supporting 8x8 and 16x16 tiles, 4bpp (`16` colors) and 8bpp (`256`
    colors) modes, per-line rowscroll / rowselect, per-tile priority (`0..=3`),
    and per-game layer X/Y offset tables.
  - **Sprite generator (`013` / `9307`)**: Double-buffered sprite RAM supporting
    both standard and zoomed sprite descriptor layouts, 4bpp / 8bpp tiles,
    chained multi-tile blocks (`size_x x size_y`), arbitrary X/Y zooming,
    hardware flip, and 4 priority classes composited against tilemaps.
  - **Palette**: 15-bit `xGRB555` color RAM (with 64-entry / 256-entry palette
    granularity per layer) expanded via 5-bit to 8-bit MSB replication.
  - **TATE (vertical) orientation**: Vertical shmups (*DonPachi*, *DoDonPachi*,
    *ESP Ra.De.*, *Fever SOS*, *Guwange*, *Hotdog Storm*, *Mazinger Z*,
    *Air Gallet*) declare `Orientation::Rotate270` in `ScreenSpec` so the
    frontend rotates the 320x240 native raster automatically.
- **Audio Subsystems**:
  - **Yamaha YMZ280B** (`forge-ymz280b`) at 16.9344 MHz (native 44.1 kHz
    stereo PCM/ADPCM) on *DoDonPachi*, *ESP Ra.De.*, *Fever SOS*, *Guwange*,
    *Uo Poko*, *Hotdog Storm*, *Koro Koro Quest*, *Gaia Crusaders*.
  - **Dual OKI M6295** (`forge-oki6295`) on *DonPachi* (banked ADPCM).
  - **Z80 + YM2203 + Dual OKI M6295** (`forge-z80`, `forge-ym2203`,
    `forge-oki6295`) on *Mazinger Z*, *Metamoqester*, *Sailor Moon*, *Power
    Instinct 2*, *Power Instinct Legends*, and *Air Gallet* (with Z80 ROM
    banking and bidirectional sound latch / NMI handshaking).
- **Non-volatile Memory**: 93C46 Microwire serial EEPROM (`cave/eeprom93c46.rs`)
  supporting both standard 16-bit word protocol and Cave's streaming read
  variant used by *ESP Ra.De.* and *Guwange*, with per-game factory default
  images loaded from the `"eeprom"` ROM region.
- **Controls**: Full JAMMA 3-button / 4-button shmup layouts (Shot, Bomb,
  Auto-Shot / C button, plus Fighter 6-button layouts on *Power Instinct 2* /
  *Legends*) mapped directly to modern gamepad face buttons, D-pad, and left
  analog stick.
  *Gaia Crusaders* / *Tarot Heroes* (Noise Factory) read player 1 and 2 at `$D00010` and
  coins, the test switch, SERVICE 1 and the starts at `$D00012` bits 0-5; the DIPs at
  `$D00014` default to English (MAME `cave.cpp` `gaia`).

## 2. Kaneko 16, Snow Bros, EXPRO-02, and Kaneko Siblings

Module: `crates/cab-drivers/src/shmup16/kaneko/` (9 drivers, 47 parents, 129 ROM sets).

| Driver ID | Hardware Family | Representative Titles | Parents / Sets |
|---|---|---|---|
| `kaneko16` | Kaneko 16 (VIEW2 + VU-002 + Toybox/CALC3) | *The Berlin Wall*, *Magical Crystals*, *Blaze On*, *Explosive Breaker*, *Blood Warrior*, *B.C. Kid / Bonk's Adventure*, *Great 1000 Miles Rally*, *GTMR 2*, *Shogun Warriors*, *B.Rap Boys*, *Wing Force* | 12 / 37 |
| `snowbros` | Kaneko / Toaplan Snow Bros 68000 | *Snow Bros.*, *Honey Dolls*, *Twin Adventure*, *Hyper Pacman*, *Cookie & Bibi 2/3*, *Puzzle Break*, *Twinkle*, *More More*, *3-in-1 SemiCom* | 16 / 34 |
| `expro02` | Kaneko EXPRO-02 / Comad 68000 | *Gals Panic (EXPRO-02)*, *Fantasia*, *Fantasia II*, *Super Model*, *New Fantasia*, *Miss World 2002*, *Zip & Zap*, *Gals Hustler* | 12 / 34 |
| `airbustr` | Kaneko Air Buster (3x Z80) | *Air Buster: Trouble Specialty Raid Unit* | 1 / 3 |
| `djboy` | Kaneko DJ Boy (3x Z80 + BEAST 80C51) | *DJ Boy* | 1 / 5 |
| `galpanic` | Kaneko Gals Panic (Pandora 68000) | *Gals Panic* | 1 / 4 |
| `galpani3` | Kaneko Gals Panic 3 (3x GRAP2 + RLE) | *Gals Panic 3* | 1 / 4 |
| `hvyunit` | Kaneko Heavy Unit (3x Z80 + MERMAID 8751) | *Heavy Unit* | 1 / 5 |
| `sandscrp` | Kaneko Sand Scorpion (68000 + Z80) | *Sand Scorpion* | 1 / 3 |

### Shared Kaneko Custom ASICs (`kaneko/chips.rs`)

- **`KanekoView2` (VIEW2)**: Dual 32x32 16x16 4bpp scrolling tilemap generator
  with per-line rowscroll, programmable tile code additive offsets (used by
  *EXPRO-02*), per-layer flip control, and optional Comad inverted-flip polarity.
- **`KanekoSprites` (VU-002 / KC002)**: Chained 16x16 4bpp sprite engine with
  hardware X/Y flip, keep-relative coordinate chaining (`keep_x` / `keep_y`),
  color/priority attributes, and selectable standard or bootleg descriptor
  encoding.
- **`KanekoPandora`**: Dual-buffered 8-bit sprite framebuffer ASIC with VBlank
  swap, used across *Snow Bros.*, *Air Buster*, *DJ Boy*, *Gals Panic*, *Heavy
  Unit*, and *Sand Scorpion*.
- **`KanekoToybox` / `KanekoCalc3`**: Clean-room high-level emulation of
  Kaneko's Toybox and CALC3 protection microcontrollers (including all 36
  per-game CALC3 key tables in `kaneko/tables.rs`) for *Blood Warrior*, *Bonk's
  Adventure*, *Great 1000 Miles Rally 1 & 2*, *Shogun Warriors*, *B.Rap Boys*,
  and *Gals Panic 3*.
- **93C46 EEPROM** on `kaneko16` and `galpani3` boards (settings and scores, read and written
  through the Toybox on some games) is kept between runs as the board's NVRAM.
- **`KanekoHit` (CALC1)**: Hardware bounding-box collision and arithmetic
  coprocessor used by *Air Buster*, *Gals Panic*, *EXPRO-02*, and *Sand Scorpion*.
- **`KanekoGrap2` & `KanekoRleSprites`**: Three independent RLE-decompressed
  bitmap framebuffers with dual brightness/alpha channels (`bright1` / `bright2`)
  plus RLE sprite renderer for *Gals Panic 3*.

### Audio, Protection, and Controls

- **Audio**: Native-rate resampling across YM2149 (1.0 / 2.0 MHz), YM2203
  (3.0 / 4.0 MHz), YM2151 (4.0 MHz), YM3812 OPL2 (3.579545 MHz), single/dual
  banked OKI M6295 (1.056 / 1.5 / 2.0 / 3.0 MHz with accurate Pin 7 divisor
  selection 132 vs 165), and YMZ280B (16.6665 MHz on *Gals Panic 3*).
- **Real MCU Execution**: *DJ Boy* runs the dumped BEAST 80C51 MCU, *Heavy Unit*
  runs the MERMAID 8751 MCU, and *Snow Bros.* SemiCom variants run the AT89C52
  MCU via `forge-mcs51` synchronized per scanline.
- **Modern Gamepad Mapping**:
  - *Great 1000 Miles Rally* (`gtmr`) and *GTMR 2* (`gtmr2`) play on the driving layout
    (`cab_board::drive`, [using](../using.md#driving-games)): the stick or the D-pad steers
    (the wheel, or the joystick's left and right), `R2`/`A` is the gas (the board's
    button 2) and `L2`/`B` the brake (button 1); up and down do nothing.
  - *Snow Bros.* and all 34 SemiCom/bootleg variants apply exact per-set
    active-low vs active-high input polarity.

## 3. Toaplan 1, Toaplan 2 / Raizing, and Early Toaplan Boards

Module: `crates/cab-drivers/src/shmup16/toaplan/` (12 drivers, 25 parents, 106 ROM sets).

| Submodule / Driver IDs | Hardware Family | Representative Titles | Parents / Sets |
|---|---|---|---|
| `toaplan1`, `rallybik`, `fireshrk`, `pipibibs` | Toaplan 1 (68000 + Z80/Z180 + YM3812 + BCU/FCU/GP9001) | *Truxton / Tatsujin*, *Zero Wing*, *Out Zone*, *Hellfire*, *Vimana*, *Demon's World*, *Fire Shark*, *Rally Bike*, *Pipi & Bibis* | 9 / 35 |
| `raizing`, `batrider`, `snowbro2`, `truxton2`, `enmadaio` | Toaplan 2 / Raizing (GP9001) | *Battle Garegga*, *Armed Police Batrider*, *Mahou Daisakusen*, *Shippu Mahou Daisakusen*, *Battle Bakraid*, *Snow Bros. 2*, *Truxton II*, *Enma Daio* | 8 / 34 |
| `slapfght`, `twincobr`, `wardner` | Early Toaplan Z80 / 68000 + TMS320C10 | *Slap Fight / Alcon*, *Tiger-Heli*, *Guardian / Get Star*, *Performan*, *Twin Cobra*, *Flying Shark*, *Gulf War II*, *Wardner* | 8 / 37 |

### Toaplan Architecture Highlights

- **Toaplan 1 (`toaplan1/`)**:
  - Motorola 68000 @ 10.0 MHz + Z80 sound CPU @ 3.5 MHz (with HD647180 / Z180
    banked sound MCU HLE where required, e.g. *Vimana* and *Fire Shark* 2P).
  - Dual-layer / 4-layer scrolling tilemaps (`BG0`..`BG3`) plus FCU sprite
    controller (256 sprites, 4 priority levels, per-layer scroll offsets).
  - Audio: Yamaha YM3812 OPL2 (`forge-opl`) @ 3.5 MHz, plus OKI M6295 on
    supported boards.
- **Toaplan 2 / Raizing (`raizing/`)**:
  - Motorola 68000 @ 16.0 MHz + Z80 @ 4.0 MHz (or direct 68k audio on *Snow
    Bros. 2*).
  - **GP9001 VDP**: Three 32x32 16x16 4bpp tilemaps (`BG0`, `BG1`, `FG0`) with
    hardware scroll registers and 16-bit palette indexing, plus high-density
    chained sprites with 16 priority levels, plus text overlay layer on
    *Batrider* / *Battle Garegga* / *Truxton II*.
  - Audio: Yamaha YM2151 (`forge-ym2151`) @ 4.0 MHz + OKI M6295
    (`forge-oki6295`) @ 1.0..2.0 MHz on *Battle Garegga*, *Mahou Daisakusen*,
    *Shippu Mahou Daisakusen*, *Snow Bros. 2*, and *Truxton II*; Yamaha YMZ280B
    (`forge-ymz280b`) @ 16.9344 MHz on *Armed Police Batrider* and *Battle
    Bakraid*. *Battle Bakraid*'s board is mono: the YMZ280B's two outputs are
    summed, so sounds the game pans hard to one side still play (MAME `bbakraid`).
- **Early Toaplan (`early/`)**:
  - *Slap Fight* / *Alcon* / *Tiger-Heli*: Dual Z80 + dual AY-3-8910 / YM2149
    (`forge-ym2149`) + clean-room MCU HLE for the undumped 68705 protection
    variants, with `Rotate270` vertical raster.
  - *Twin Cobra* / *Flying Shark* / *Wardner*: Motorola 68000 (or Z80 on
    *Wardner*) + TMS32010 DSP HLE + Z80 audio CPU + Yamaha YM3812 OPL2
    (`forge-opl`).
  - *Fire Shark*: Motorola 68000 @ 10.0 MHz + Z80 @ 4.0 MHz + YM3812 + Toaplan
    FCU2 tilemaps and sprites.
  - *Pipi & Bibis*: Motorola 68000 + Z80 + YM2151 + Toaplan GP9001-class video.

## 4. Video System, Dooyong, and Alpha68k

Module: `crates/cab-drivers/src/shmup16/vda/` (14 drivers, 38 parents, 104 ROM sets).

| Submodule / Driver IDs | Hardware Family | Representative Titles | Parents / Sets |
|---|---|---|---|
| `vsystem_pspikes`, `vsystem_aerofgt`, `vsystem_f1gp`, `vsystem_rpunch`, `vsystem_taotaido`, `vsystem_welltris`, `vsystem_crshrace`, `vsystem_inufuku` | Video System 68000 (`VS8803` / `VS8905` / `VS920A` / `VS920E` / `K053936`) | *Power Spikes*, *Aero Fighters / Sonic Wings*, *Turbo Force*, *Karate Blazers*, *Spinal Breakers*, *F-1 Grand Prix 1 & 2*, *Rabbit Punch*, *Tao Taido*, *Welltris*, *Crash Road*, *Quiz & Variety Sukusuku Inufuku* | 17 / 52 |
| `dooyong_z80`, `dooyong_68k` | Dooyong Z80 & 68000 | *Blue Hawk*, *The Last Day*, *Gulf Storm*, *Pollux*, *Flying Tiger*, *R-Shark*, *Primella*, *Pop Bingo* | 10 / 25 |
| `alpha68k`, `alpha68k_i`, `alpha68k_n`, `meijinsn` | SNK / Alpha Denshi Alpha68k | *Time Soldiers*, *Sky Adventure*, *Gang Wars*, *Sky Soldiers*, *Gold Medalist*, *Paddle Mania*, *Super Stingray*, *Kyros*, *Meijinsen* | 11 / 27 |

### Architecture and Modern Gamepad Highlights

- **Video System (`vda/vsystem.rs`, `vda/vsystem_video.rs`)**:
  - Motorola 68000 @ 10..16 MHz + Z80 audio CPU @ 3.5..4.0 MHz (or dual Z80 /
    YM2610 on *Aero Fighters*, *F-1 Grand Prix 2*, *Tao Taido*, *Inufuku*).
  - Custom `VS8803` / `VS8905` / `VS920A` / `VS920E` tilemap and sprite chips
    with programmable tile banking, 16x16 zoomed sprites, and `K053936` ROZ
    layer on *F-1 Grand Prix*.
  - Audio: Yamaha YM2151 + OKI M6295 (*Power Spikes*, *Turbo Force*, *Karate
    Blazers*, *Spinal Breakers*), Yamaha YM2610 (*Aero Fighters*, *F-1 Grand
    Prix 2*, *Tao Taido*), and YM2203 / YM2413 on earlier boards.
- **Dooyong (`vda/dooyong.rs`)**:
  - **Z80 Boards**: Z80 main CPU + Z80 sound CPU + YM2151 / YM2203 + OKI M6295,
    ROM-driven hardware tilemaps (BG/FG layers read directly from ROM tables
    indexed by scroll registers) plus text layer and 16x16 sprites.
  - **68000 Boards** (*R-Shark*, *Primella*, *Pop Bingo*): Motorola 68000 @
    16.0 MHz + Z80 @ 4.0 MHz + YM2151 + OKI M6295 + 4-layer ROM tilemaps and
    high-capacity 16x16 sprites.
- **Alpha68k (`vda/alpha68k.rs`)**:
  - Motorola 68000 @ 8..10 MHz + Z80 sound CPU + Yamaha YM2413 / YM2203 /
    YM3812 + DAC/ADPCM audio + Alpha68k MCU HLE for input/protection handshake
    ports.
  - **Rotary Joystick Mapping (*Time Soldiers*, *Sky Adventure*, *Sky Soldiers*)**:
    The original LS-30 12-position rotary optical encoder is mapped ergonomically
    for modern gamepads:
    - **`L1` / `R1` (shoulders)** rotate aim step-by-step counter-clockwise /
      clockwise (matching classic arcade rotary feel).
    - **Right Analog Stick** points directly to the corresponding 12-way aim
      direction whenever deflected past the deadzone.
    - **Left Stick / D-pad** controls 8-way character movement, while face
      buttons fire and use special weapons.

## Frame Timing

On Kaneko 16, Snow Bros, Toaplan 1, Twin Cobra, Raizing and Dooyong boards a frame is
counted on the main CPU's clock and starts as VBLANK starts, as MAME's screens do: the
line after the visible area (line 240 on most; 256 on *Hellfire*, *Zero Wing* and *Demon's
World*; 248 on Dooyong; 232 / 224 / 0 on the 240-line Kaneko 16 boards). Line timers first
fire at line 0 after power on, and no VBLANK interrupt is raised at power on.

## Savestates and Verification

Every driver in `crates/cab-drivers/src/shmup16/` implements full `forge-state`
serialization (`Stateful`) for all CPUs, MCUs, sound chips, fractional clock
accumulators, VRAM, palette RAM, scroll/sprite registers, EEPROM, and latch
states, ensuring bit-exact video and audio reproducibility across save/reload
boundaries (`cabemu-dev reload` and `cabemu-dev verify`).
