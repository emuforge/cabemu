# Mid-90s and Classic Arcade Families (NMK, Jaleco, Seta, Technos, Tecmo, Nichibutsu)

`crates/cab-drivers/src/mid90s/` implements six arcade hardware lineages spanning
early 1980s Z80/6809/6502 classics through mid-1990s 16-bit 68000 boards:
NMK, Jaleco, Seta, Technos Japan, Tecmo, and Nichibutsu.

Across all four submodules (`nmk_jaleco/`, `seta/`, `technos/`, and
`tecmo_nichibutsu/`), this module registers 71 board drivers covering 269 parent
titles and 389 clones (658 ROM sets total). Every driver enforces
`#![forbid(unsafe_code)]`, deterministic `forge-state` savestates, native-rate
resampled audio via `cab_sched::AudioMixer`, and out-of-the-box modern gamepad
adaptation for specialized arcade controls.

## Overview by Submodule

| Submodule | Manufacturers | Drivers | Parents | Clones | Total Sets |
|---|---|---:|---:|---:|---:|
| `nmk_jaleco/` | NMK, Jaleco | 21 | 94 | 141 | 235 |
| `seta/` | Seta, Allumer, Visco | 8 | 92 | 64 | 156 |
| `technos/` | Technos Japan | 17 | 27 | 72 | 99 |
| `tecmo_nichibutsu/` | Tecmo, Nichibutsu | 25 | 56 | 112 | 168 |
| **Total** | **6 lineages** | **71** | **269** | **389** | **658** |

Note on boundaries with other modules:

- 32-bit V60 boards (`ms32` and `ssv`) are excluded here and belong to Wave 4.
- Early Nichibutsu and Jaleco boards already present in `classic_ext/`
  (`cclimber`, `ckong`, `rpatrol`, `swimmer`, `guzzler`, `naughtyb`, `popflame`)
  and Data East `btime`-lineage `scregg` (`dataeast/`) are not duplicated here.

## 1. NMK (`mid90s/nmk_jaleco/nmk/`)

Module: 5 drivers, 37 parents, 73 clones (110 ROM sets).

| Driver ID | Hardware Family | Representative Titles | Parents / Sets |
|---|---|---|---:|
| `nmk16` | NMK16 68000 | *Super Spacefortress Macross*, *Macross II*, *GunNail*, *Bomb Jack Twin*, *Strahl*, *Thunder Dragon*, *Thunder Dragon 2*, *Saboten Bombers*, *Bio-ship Paladin*, *U.S. AAF Mustang*, *Vandyke*, *Acrobat Mission*, *Power Instinct* | 31 / 101 |
| `cultures` | NMK Cultures Z80 | *Jibun wo Migaku Culture School Mahjong Hen* | 1 / 1 |
| `ddealer` | NMK Double Dealer 68000 | *Double Dealer* | 1 / 1 |
| `quizdna` | NMK Quiz DNA Z80 | *Quiz DNA no Hanran*, *Quiz Gakuen Paradise*, *Quiz Gekiretsu Scramble* | 3 / 5 |
| `quizpani` | NMK Quiz Panicuru Fantasy 68000 | *Quiz Panicuru Fantasy* | 1 / 2 |

### NMK16 Hardware Architecture

- **Main CPU**: Motorola MC68000 (`forge-m68000`) at 16.0 MHz on most boards
  (12.0 MHz on early variants and 16.0 MHz with Afega / protection variants).
- **Audio & Protection MCUs**:
  - **NMK004 sound subsystem (`Nmk004`)**: Executes the real Toshiba TMP90840
    TLCS-90 sound MCU firmware via `forge-tlcs90` (with internal 16-bit Timer
    0+1 firing `INTT1` at vector `0x0038`), driving a Yamaha YM2203 OPN
    (`forge-ym2203`) and dual OKI M6295 ADPCM chips (`forge-oki6295`) banked
    through the NMK112 custom ROM banker (`Nmk112`).
  - **Z80 / Seibu / Standalone Sound**: Z80 (`forge-z80`) with YM2203, YM2151,
    YM2413, YM3812/YM3526 (`forge-opl`), or Seibu audio bus (`SeibuAudio`) on
    non-NMK004 boards (*Bomb Jack Twin*, *Power Instinct*, *Saboten Bombers*,
    Afega variants).
  - **Protection MCUs & Descramblers**: Real TMP90840 (`NMK-215`) and TMP91640
    (`NMK-110`/`NMK-113`) protection MCUs, MC68705R3 (`forge-m6805`) on
    *Task Force Harrier* bootleg, PIC16C5X (`forge-pic16c5x`) where present,
    and dual NMK214 graphics descramblers (`Nmk214`).
- **Video**: Up to three scrolling 4bpp tilemap layers (16x16 background layers
  with rowscroll and 8x8 foreground text layer), forward-order NMK16 sprite
  blitter (`nmk16spr`) with DMA sprite RAM and priority sorting, PROM-driven
  NMK IRQ timing (`NmkIrq`), and 15-bit/16-bit palette RAM.

## 2. Jaleco (`mid90s/nmk_jaleco/`)

Submodules: `megasys1/`, `tetrisp2_cischeat/`, and `jaleco_classic/` (16 drivers,
57 parents, 68 clones, 125 ROM sets total).

| Driver ID | Hardware Family | Representative Titles | Parents / Sets |
|---|---|---|---:|
| `megasys1` | Jaleco MegaSystem 1 (Z / A / B / C / D) | *P-47: The Phantom Fighter*, *Rod-Land*, *Avenging Spirit*, *The Astyanax*, *64th. Street*, *Saint Dragon*, *E.D.F.*, *Soldam*, *Plus Alpha*, *Cybattler*, *Phantasm*, *Peek-a-Boo!* | 21 / 55 |
| `tetrisp2` | Jaleco Tetris Plus 2 / Rock'n Tread | *Tetris Plus 2*, *Nandemo Seal Iinkai*, *Rock'n Tread 1-4*, *Rock'n MegaSession* | 7 / 17 |
| `cischeat` | Jaleco Cisco Heat / F1 Grand Prix Star | *Big Run*, *Cisco Heat*, *F-1 Grand Prix Star*, *F-1 Grand Prix Star II*, *Wild Pilot* | 5 / 8 |
| `scudhamm` | Jaleco Scud Hammer / Arm Champs II | *Scud Hammer*, *Arm Champs II*, *Captain Flag* | 4 / 7 |
| `exerion` | Jaleco Exerion Z80 | *Exerion* | 1 / 6 |
| `citycon` | Jaleco City Connection 6809 | *City Connection* | 1 / 3 |
| `argus` | Jaleco / NMK Argus Z80 | *Argus*, *Valtric*, *Butasan* | 3 / 4 |
| `psychic5` | Jaleco / NMK Psychic 5 Z80 | *Psychic 5*, *Bombs Away* | 2 / 3 |
| `ginganin` | Jaleco Ginga NinkyouDen 6809 | *Ginga NinkyouDen* | 1 / 2 |
| `momoko` | Jaleco Momoko 120% Z80 | *Momoko 120%* | 1 / 3 |
| `aeroboto` | Jaleco Formation Z / Aeroboto 6809 | *Formation Z*, *Aeroboto* | 1 / 2 |
| `blueprnt` | Jaleco / Zilec Blue Print Z80 | *Blue Print*, *Saturn*, *Grasspin* | 4 / 5 |
| `homerun` | Jaleco Moero!! Pro Yakyuu Homerun Kyousou | *Dynamic Shooting*, *Ganjaja*, *New Moero!! Pro Yakyuu* | 3 / 4 |
| `ddayjlc` | Jaleco D-Day Z80 | *D-Day (Jaleco)* | 1 / 2 |
| `fcombat` | Jaleco Field Combat Z80 | *Field Combat* | 1 / 1 |
| `skyfox` | Jaleco / Nichibutsu Sky Fox Z80 | *Sky Fox*, *Exerizer* | 1 / 3 |

### Jaleco Architecture Highlights

- **MegaSystem 1 (`megasys1`)**: Dual MC68000 (main + sound CPU on System A/B/C/D,
  or MC68000 + Z80/YM2203 on System Z *Lomakai*/*P-47* variants), custom
  `Ms1GateArray` and `Ms1Tmap` multi-scroll tilemap controllers (up to 3
  independent 4bpp scrolling layers with per-layer bank/size/scroll modes),
  priority sprite engine, `jalcrpt` ROM descrambling, and Yamaha YM2151 + OKI
  M6295 (or YM2203) audio.
- **Tetris Plus 2 (`tetrisp2`)**: MC68000 with multi-layer 4bpp/8bpp tilemaps,
  zooming sprites, `JalBlend` alpha/color blending, and Yamaha YMZ280B
  (`forge-ymz280b`) + OKI M6295 audio.
- **Cisco Heat / Big Run / F1 GP Star (`cischeat`) & `scudhamm`**: Multi-68000
  architecture with Jaleco road generator (`JalecoRoad`), zooming sprite
  controller (`JalecoZoomSpr`), 3 scrolling tilemaps, and OKI M6295 + YM2151 /
  ES5505-class audio.
  - **Modern gamepad controls**: the racers play on the driving layout
    (`cab_board::drive`, [using](../using.md#driving-games)): Left Stick X and smooth D-pad
    steering, `R2`/`A` gas, `L2`/`B` brake, `R1`/`L1` the Low/High Gear Shift lever, `X` the
    horn (Big Run, Cisco Heat); pointer and analog stick aiming on *Wild Pilot* (`wildplt`).
- **Classic Jaleco (`jaleco_classic/`)**: Twelve Z80 and MC6809 boards covering
  early parallax hardware (*Exerion*, *Field Combat*), dual-CPU road/scroll
  boards (*City Connection*, *Argus*, *Valtric*, *Butasan*, *Psychic 5*), and
  classic AY-3-8910 / YM2203 / YM2149 / DAC audio boards.
  Their PSGs step every 8 input clocks (16 on a YM2149), each step advancing the chip by
  that many clocks, so a tone of period `P` sounds at `clock / (16 * P)`.

## 3. Seta 1, Seta 2, and Kiwame (`mid90s/seta/`)

Module: 8 drivers, 92 parents, 64 clones (156 ROM sets).

| Driver ID | Hardware Family | Representative Titles | Parents / Sets |
|---|---|---|---:|
| `seta_downtown` | Seta 1 / Downtown (68000 + X1-001/X1-012) | *Twin Eagle*, *Caliber 50*, *Downtown*, *Thundercade*, *U.S. Classic*, *Arbalester*, *Meta Fox* | 7 / 11 |
| `seta1` | Seta 1 (68000 + X1-001/X1-012 + X1-010) | *Daioh*, *Blandia*, *Gundhara*, *Krazy Bowl*, *Zing Zing Zip*, *Mad Shark*, *Strike Gunner S.T.G.*, *Rezon*, *Thunder & Lightning*, *Zombie Raid*, *Wiggie Waggie*, *JJ Squawkers* | 35 / 67 |
| `seta2` | Seta 2 (TMP68301 + X1-020/DX-101 + X1-010) | *Guardians / Denjin Makai II*, *Mobile Suit Gundam EX Revue*, *Penguin Brothers*, *Puzzle De Bowling*, *My Angel*, *Mahjong 4 Shimai*, *Samurai Shodown (Seta)* | 17 / 32 |
| `seta_kiwame` | Seta Pro Mahjong Kiwame (TMP68301 + X1-001) | *Pro Mahjong Kiwame* | 1 / 1 |
| `seta_champbwl` | Seta / Romstar Championship Bowling | *Championship Bowling*, *Doraemon* | 2 / 4 |
| `seta_srmp2` | Seta Super Real Mahjong P2/P3 | *Super Real Mahjong P1-P3*, *Mahjong Yuugi*, *Ponchin* | 5 / 8 |
| `seta_st0016` | Seta ST0016 Single-Chip Z80 SoC | *Renju Kisen*, *Mayjinsen 1-2*, *Koi Koi Shimasho*, *Go-Stop*, *Crown Poker* | 9 / 10 |
| `seta_classic` | Seta Classic Z80 / Hanafuda / Mahjong | *Speed Attack*, *Hana Awase*, *Hana Dojo*, *Hanaroku*, *Real Mahjong Haihai* | 16 / 23 |

### Seta Architecture Highlights

- **Custom Video ASICs (`seta/chips.rs`)**:
  - **X1-001 / X1-002 sprite generator**: Dual-table 16x16 sprite RAM with
    X/Y flip, per-sprite banking, and configurable priority ordering across
    Seta 1, Downtown, and Kiwame boards.
  - **X1-012 dual scrolling tilemap generator**: 2 scrolling 4bpp (or 6bpp on
    *U.S. Classic*) tilemap layers with hardware scroll offsets and per-line
    raster scroll support (*Caliber 50*).
  - **X1-020 / DX-101 scanline renderer (`seta2`)**: Unified sprite and tilemap
    command-list processor supporting 4bpp/6bpp/8bpp graphics, zooming,
    translucent shadows, and scanline raster IRQs driven by the Toshiba
    TMP68301 integrated peripheral controller (ICU + 3 timers).
- **Audio**:
  - **Seta X1-010 (`forge-x1-010`)**: 16-channel stereo wavetable + banked
    8-bit PCM synthesizer (`16 MHz / 512 = 31.25 kHz` native), including 8x
    128 KiB external ROM bank registers on Seta 2.
  - **FM & ADPCM variants**: Yamaha YM3438 / YM2612 (`forge-ym2612`), YM2203
    (`forge-ym2203`), YM2151 (`forge-ym2151`), YM3812 (`forge-opl`), OKI M6295
    (`forge-oki6295`), and the ST0016 8-channel PCM core.
  - **Sound CPUs**: Dedicated Z80 or MOS 65C02 (`forge-6502`) sound CPUs with
    fine-grained 50-microsecond sound-latch interleaving (*Caliber 50*).
- **Modern Gamepad Controls**:
  - **Rotary joysticks**: in *DownTown* each step to the next of 12 notches turns the player an eighth of a
    turn from where he faces; *Caliber 50*'s encoders count 64 for a turn, and the player faces one of 16
    ways, four counts apart. The Right Stick turns the grip until the direction in the game's main RAM
    agrees (`cab_board::rotary`): `$FEF90` and `$FEFD0` (0 to 7) in *DownTown*, `$2503` and `$2527` (0 to 15) in
    *Caliber 50*, 0 up and clockwise. `L1`/`R1` or `X`/`Y` turn it by a step. `downtownj` is for a plain
    joystick.
  - **Gundhara** has a plain joystick, but holding fire locks the way the player faces while he walks. The
    Right Stick uses it: fire is let go and the joystick pushed that way until the player faces there
    (main RAM `$1CC70` and `$1CC74`, eighths of a turn times 32), and then fire is held and the Left Stick
    walks.
  - **Trackballs & light guns**: Dual uPD4701A trackballs (*Krazy Bowl*,
    *U.S. Classic*, *Championship Bowling*) map mouse/pointer, Left/Right
    sticks, and D-pad. The light-gun games take the shared `cab_drivers::gun` aim:
    *Zombie Raid* on ADC0834 channels 0-3 (P1 X, P1 Y, P2 X, P2 Y; X falling to the
    right, `PORT_REVERSE` in MAME `seta.cpp`; the second button is its reload), and the
    Sammy guns of Seta 2 (*Deer Hunting* and its kin) as `y << 8 | x`, each `0..=255`,
    with fire, pump and buttons from the trigger and second button.
  - **EEPROM**: 93C46x16 serial EEPROM (`forge-eeprom`) on Seta 2 (*Gundam EX
    Revue*, etc.) and battery-backed NVRAM on *Kiwame*.

## 4. Technos Japan (`mid90s/technos/`)

Module: 17 drivers, 27 parents, 72 clones (99 ROM sets).

| Driver ID | Hardware Family | Representative Titles | Parents / Sets |
|---|---|---|---:|
| `technos_ddragon` | Double Dragon / DD2 (HD6309/M6809 + MCU) | *Double Dragon*, *Double Dragon II: The Revenge*, *Thunder Strike*, *Dark Tower*, *Toffy* | 7 / 27 |
| `technos_chinagat` | China Gate (Dual HD6309/M6809 + Z80) | *China Gate / Sai Yu Gou Ma Roku* | 1 / 4 |
| `technos_ddragon3` | Double Dragon 3 / Combatribes / WWF WrestleFest (68000) | *Double Dragon 3: The Rosetta Stone*, *The Combatribes*, *WWF WrestleFest* | 3 / 16 |
| `technos_wwfsstar` | WWF Superstars (68000 + Z80) | *WWF Superstars* | 1 / 8 |
| `technos_shadfrce` | Shadow Force (68000 + Z80) | *Shadow Force* | 1 / 3 |
| `technos_blockout` | Block Out / Agress (68000 + Z80) | *Block Out*, *Agress* | 2 / 6 |
| `technos_renegade` | Renegade / Nekketsu Kouha Kunio-kun (M6809 + 68705) | *Renegade* | 1 / 4 |
| `technos_matmania` | Mat Mania / Mania Challenge (6502 + M6809) | *Mat Mania*, *Exciting Hour*, *Mania Challenge* | 2 / 4 |
| `technos_xain` | Xain'd Sleena / Solar-Warrior (3x M6809 + 68705) | *Xain'd Sleena*, *Solar-Warrior* | 1 / 6 |
| `technos_vball` | U.S. Championship V'ball (6502 + Z80) | *U.S. Championship V'ball* | 1 / 4 |
| `technos_spdodgeb` | Super Dodge Ball (6502 + HD63701Y0 + Z80) | *Super Dodge Ball* | 1 / 3 |
| `technos_battlane` | Battle Lane! Vol. 5 (M6809) | *Battle Lane! Vol. 5* | 1 / 3 |
| `technos_bogeyman` | Bogey Manor (6502) | *Bogey Manor* | 1 / 1 |
| `technos_tagteam` | Tag Team Wrestling / Big Pro Wrestling (6502) | *Tag Team Wrestling*, *The Big Pro Wrestling!* | 1 / 3 |
| `technos_mystston` | Mysterious Stones (6502) | *Mysterious Stones: Dr. John's Adventure* | 1 / 3 |
| `technos_dogfgt` | Acrobatic Dog-Fight (6502) | *Acrobatic Dog-Fight* | 1 / 3 |
| `technos_ssozumo` | Syusse Oozumou (6502) | *Syusse Oozumou* | 1 / 1 |

### Technos Architecture Highlights

- **CPUs & Real MCUs**:
  - 8-bit beat-'em-ups pair Hitachi HD6309E (`forge-hd6309`) or Motorola
    MC6809E (`forge-m6809`) main CPUs with HD63701Y0 / MC6803 (`forge-m6800`)
    sub-CPUs and MC68705P3 (`forge-m6805` via `Taito68705Mcu`) protection MCUs
    (*Double Dragon*, *Renegade*, *Mania Challenge*, *Xain'd Sleena*, *Super
    Dodge Ball*).
  - The 6502 main CPUs (*Renegade*, *Mat Mania*, *U.S. Championship V'ball*, *Super Dodge
    Ball*) run to each line's end on the frame's cycle grid, so an instruction past a line's
    end does not add up over the frame. *Mat Mania* frames start at VBLANK, where its
    inputs change and its IRQ comes: the game sees a coin in the IRQ and reads it again
    after a debounce delay later in the same frame.
  - 16-bit boards (*Double Dragon 3*, *The Combatribes*, *WWF WrestleFest*,
    *WWF Superstars*, *Shadow Force*, *Block Out*) pair a Motorola MC68000 with
    a Z80 sound CPU driving Yamaha YM2151 + OKI M6295 (with 2x MSM5205 ADPCM
    on *Double Dragon*/*Super Dodge Ball* and YM3526/YM3812/YM2203 on earlier
    boards).
- **Multiplayer & Control Mapping**:
  - Full 4-player JAMMA/expansion inputs on *WWF WrestleFest* and 4P *U.S.
    Championship V'ball*, and 3-player inputs on *Double Dragon 3* and *The
    Combatribes*.
  - Native 3-button left-attack / jump / right-attack controls on *Renegade*.

## 5. Tecmo (`mid90s/tecmo_nichibutsu/tecmo_16/` and `tecmo_8/`)

Submodules: 14 drivers, 29 parents, 67 clones (96 ROM sets).

| Driver ID | Hardware Family | Representative Titles | Parents / Sets |
|---|---|---|---:|
| `gaiden` | Tecmo Gaiden 68000 (`tecmo_mix` + `tecmo_spr`) | *Shadow Warriors / Ninja Gaiden*, *Ninja Ryukenden*, *Wild Fang / Tecmo Knight*, *Raiga: Strato Fighter*, *Dragon Bowl* | 4 / 15 |
| `tecmo16` | Tecmo 16-bit 68000 | *Final Star Force*, *Riot*, *Ginga NinkyouDen (Ginkun)* | 3 / 7 |
| `spbactn` | Tecmo Super Pinball Action 68000 | *Super Pinball Action* | 1 / 3 |
| `tecmosys` | Tecmo System 68000 + Z80 | *Deroon DeroDero*, *Tkdensho / Touki Denshou: Angel Eyes* | 2 / 5 |
| `tecmo` | Tecmo Z80 (Dual Z80 + OPL/OPL2 + MSM5205) | *Rygar*, *Silkworm*, *Gemini Wing*, *Back Fire* | 4 / 15 |
| `bombjack` | Tehkan Bomb Jack (Dual Z80 + 3x AY-3-8910) | *Bomb Jack*, *Calorie Kun vs Moguranian* | 2 / 6 |
| `solomon` | Tecmo Solomon's Key (Dual Z80 + 3x AY-3-8910) | *Solomon's Key* | 1 / 2 |
| `tehkanwc` | Tehkan World Cup (3x Z80 + AY-3-8910 + MSM5205) | *Tehkan World Cup*, *Tee'd Off*, *Gridiron Fight* | 3 / 9 |
| `senjyo` | Tehkan Senjyo / Star Force (Dual Z80 + SN76489) | *Senjyo*, *Star Force*, *Baluba-louk no Densetsu* | 3 / 8 |
| `wc90` | Tecmo World Cup '90 (Dual Z80 + YM2203) | *Tecmo World Cup '90*, *Euro League*, *Pac-90* | 2 / 6 |
| `wc90b` | Tecmo World Cup '90 Bootleg | *World Cup '90* (bootleg variants) | 1 / 6 |
| `pbaction` | Tehkan Pinball Action (Dual Z80 + 3x AY-3-8910) | *Pinball Action* | 1 / 6 |
| `tbowl` | Tecmo Bowl (Dual Z80 + YM2203 + MSM5205) | *Tecmo Bowl* | 1 / 4 |
| `lvcards` | Tehkan Lovely Cards (Z80 + AY-3-8910) | *Lovely Cards*, *Pontoon* | 2 / 4 |

### Tecmo Architecture Highlights

- **16-bit Tecmo (`gaiden`, `tecmo16`, `spbactn`, `tecmosys`)**: MC68000 main
  CPU + Z80 sound CPU with Yamaha YM2151 (or YM3812) and OKI M6295, three
  scrolling tilemaps + text layer, `tecmo_spr` multi-size sprites, and
  `tecmo_mix` alpha/shadow/highlight priority blender. `tecmosys` includes
  32-VBlank watchdog cold-boot reset handling.
  On the Gaiden boards the sound Z80 reads 0 at `0xFC00` and at unmapped addresses.
- **8-bit Tecmo/Tehkan (`tecmo`, `bombjack`, `solomon`, `tehkanwc`, `senjyo`,
  `wc90`, `pbaction`, `tbowl`, `lvcards`)**: Dual- and triple-Z80 boards
  covering 3x AY-3-8910 (*Bomb Jack*, *Solomon's Key*, *Pinball Action*),
  SN76489 + DAC (*Star Force*, *Senjyo*), YM3526/YM3812 + MSM5205 (*Rygar*,
  *Silkworm*, *Gemini Wing*), and YM2203 (*Tecmo World Cup '90*, *Tecmo Bowl*).
- **Modern Gamepad Trackball**: *Tehkan World Cup*, *Tee'd Off*, and *Gridiron
  Fight* (`tehkanwc`) map trackball velocity from Pointer/Mouse deltas, Left
  Stick, Right Stick, and D-pad simultaneously.
- **`tehkanwc` sound CPU reset and command**: the main CPU holds the sound Z80
  in reset (`$F850` = 0), releases it and writes the first command (`$F820`,
  an NMI) about 850 cycles later. The sound CPU runs from the release and takes
  the NMI at the write's cycle, so its program sets the stack pointer first;
  an NMI while it is held in reset is lost (MAME `tehkanwc.cpp`). *Gridiron
  Fight* waits on the answer in `$F820` before it starts.

## 6. Nichibutsu (`mid90s/tecmo_nichibutsu/nichi_16/` and `nichi_8/`)

Submodules: 11 drivers, 27 parents, 45 clones (72 ROM sets).

| Driver ID | Hardware Family | Representative Titles | Parents / Sets |
|---|---|---|---:|
| `armedf` | Nichibutsu Armed Formation 68000 + NB1414M4 | *Armed Formation*, *Crazy Climber 2*, *Kozure Ookami*, *Sky Robo*, *Terra Force*, *Legion* | 6 / 19 |
| `galivan` | Nichibutsu Galivan Z80 + NB1414M4 | *Cosmo Police Galivan*, *Dangar: Ufo Robo*, *Ninja Emaki* | 3 / 14 |
| `terracre` | Nichibutsu Terra Cresta 68000 + NB1412M2 | *Terra Cresta*, *Soldier Girl Amazon*, *Kid no Hore Hore Daisakusen* | 3 / 11 |
| `magmax` | Nichibutsu Mag Max 68000 + Z80 | *Mag Max* | 1 / 2 |
| `seicross` | Nichibutsu Seicross / Frisky Tom (Z80 + NSC8105) | *Seicross*, *Sector Zone*, *Frisky Tom*, *Radical Radial* | 3 / 10 |
| `cop01` | Nichibutsu Cop 01 / Mighty Guy (Dual Z80) | *Cop 01*, *Mighty Guy* | 2 / 3 |
| `tubep` | Nichibutsu Tube Panic / Roller Jammer (3x Z80 + NSC8105) | *Tube Panic*, *Roller Jammer* | 2 / 3 |
| `gomoku` | Nichibutsu Gomoku Narabe Renju (Z80 + Custom WSG) | *Gomoku Narabe Renju* | 1 / 1 |
| `wiping` | Nichibutsu Wiping / Rug Rats (Dual Z80 + Custom WSG) | *Wiping*, *Rug Rats* | 1 / 2 |
| `clshroad` | Nichibutsu Clash-Road / Fire Battle (Dual Z80 + Custom WSG) | *Clash-Road*, *Fire Battle* | 2 / 4 |
| `dacholer` | Nichibutsu DACHOLER / Kick Boy (Dual Z80 + MSM5205) | *Dacholer*, *Kick Boy*, *Itaten* | 3 / 3 |

### Nichibutsu Architecture Highlights

- **Custom Protection & Blitter Devices**:
  - **NB1414M4** (`armedf`, `galivan`): Hardware text/scroll/blitter coprocessor
    handling attract screens, HUD text, and protection readbacks.
  - **NB1412M2** (`terracre`, `amazon`, `horekid`, `mightguy`): Sound/protection
    ROM decrypter, programmable timer, and 8-bit DAC controller.
  - **NSC8105 / MS2010-A MCU** (`seicross`, `tubep`): Opcode-swapped MC6802
    microcontroller with custom `0xEC`/`0xFC` instructions and A15 waitstate
    handling (with standard MC6802 fallback on unencrypted sets).
- **Video & Custom Sound**:
  - **16-bit Nichibutsu (`armedf`, `terracre`, `magmax`)**: MC68000 + Z80 with
    multi-layer scrolling backgrounds, road/perspective layers (*Mag Max*),
    high-density sprites, and YM3812 / YM3526 / YM2203 / 3x AY-3-8910 + DAC
    audio.
  - **8-bit Nichibutsu (`seicross`, `cop01`, `tubep`, `gomoku`, `wiping`,
    `clshroad`, `dacholer`)**: Scanline-accurate 74LS368 resistor-ladder
    palette (*Tube Panic*) and 3-layer perspective road (*Roller Jammer*),
    custom `WipingSound` (8-channel wavetable + one-shot at 24/48 kHz) and
    `GomokuSound` (4-channel wavetable + one-shot) synthesizers resampled
    through `cab_sched::AudioMixer`, plus DC-blocked DAC/AY/MSM5205 mixing.
    Clash-Road's two 512-pixel layers show map pixel `x + scroll + 0x30` at screen
    column `x` (`+ 0x2A` on Fire Battle).

## Savestates and Determinism

Every driver in `mid90s/` serializes its complete CPU, MCU, video ASIC, sound
chip, audio mixer, and scheduler state through versioned `forge-state` sections
via `ArcadeDriver::state(&mut self, io: &mut StateIo)`. No driver reads host
clocks, entropy sources, environment variables, or external files at runtime.
