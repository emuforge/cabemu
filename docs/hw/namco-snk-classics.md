# Namco System 1, System 86, Classics, and SNK Pre-NeoGeo Arcade Boards

This document covers fourteen classic arcade hardware families from Namco (1978-1991)
and SNK / Jaleco (1982-1990) implemented in `cabemu`, spanning 83 parent titles and
218 supported ROM sets:

- **Namco (9 board families, 53 parents, 129 ROM sets)**:
  Namco System 1 (`namcos1`), Namco System 86 (`namcos86`), Mappy / Super Pac-Man
  (`mappy`), Rally-X / Loco-Motion (`rallyx`), Gaplus (`gaplus`), Pac-Land
  (`pacland`), Sky Kid / Dragon Buster (`skykid`), Baraduke / Metro-Cross
  (`baraduke`), and Warp & Warp / Gee Bee (`warpwarp`).
- **SNK and Jaleco Pre-NeoGeo (5 board families, 30 parents, 89 ROM sets)**:
  SNK Pre-NeoGeo Triple-Z80 (`snk`), SNK 68000 / Alpha68K (`snk68`), Beast Busters
  (`bbusters`), Prehistoric Isle (`prehisle`), and Lasso / Pinbo (`lasso`).

All fourteen drivers live under `crates/cab-drivers/src/namco_snk/` and are wired
through `crates/cab-drivers/src/namco_snk/mod.rs`. Every board enforces safe Rust
(`#![forbid(unsafe_code)]`), deterministic `forge-state` savestates, native-rate
resampled audio (`AudioMixer::mix_resampled_mono` / `mix_resampled_stereo`), and
modern gamepad mappings for specialized arcade controls (rotary sticks, lightguns,
spinners/paddles, and pressure buttons).

## Board families overview

| `driver_id` | Hardware family | Sets (P / C) | Flagship titles | CPUs and MCUs | Audio hardware | Native video |
|---|---|---|---|---|---|---|
| `namcos1` | Namco System 1 | 40 (20 / 20) | *Splatterhouse*, *Galaga '88*, *Pac-Mania*, *Dragon Spirit*, *Valkyrie no Densetsu*, *Beraboh Man*, *Blazer*, *Quester*, *Tank Force* | 3x MC6809E (1.536 MHz) + HD63701V0 MCU (6.144 MHz) + CUS117 MMU + Key Custom | YM2151 (3.58 MHz) + CUS30 8-voice WSG (12 kHz) + dual 8-bit DAC | 288x224 @ 60.61 Hz, CUS123 6-layer 8bpp tilemaps + 127 sprites, CUS116 8192-color RGB888 |
| `namcos86` | Namco System 86 | 11 (6 / 5) | *Rolling Thunder*, *Hopping Mappy*, *Sky Kid Deluxe*, *The Return of Ishtar*, *Genpei ToumaDen*, *Wonder Momo* | 2x MC6809E (1.536 MHz) + HD63701V0 MCU (6.144 MHz) | YM2151 (3.58 MHz) + CUS30 8-voice WSG (24 kHz) + Namco 63701X 2-ch voice | 288x224 @ 60.61 Hz, dual CUS42/CUS43 (4 scrolling 3bpp tilemaps) + 127 sprites |
| `mappy` | Namco Mappy / Super Pac-Man | 18 (8 / 10) | *Mappy*, *Dig Dug II*, *The Tower of Druaga*, *Motos*, *Super Pac-Man*, *Pac & Pal*, *Grobda*, *Phozon* | 2x or 3x MC6809E (1.536 MHz) + Namco 56XX/58XX/59XX I/O | Namco 15XX 8-voice WSG (24 kHz) + optional DAC | 288x224 @ 60.61 Hz, 36x28 2bpp tilemap + 64 sprites, RGB332 PROM |
| `rallyx` | Namco Rally-X / Loco-Motion | 22 (6 / 16) | *Rally-X*, *New Rally-X*, *Jungler*, *Tactician*, *Loco-Motion*, *Commando (Sega)* | Z80 (3.072 MHz) or dual Z80 + Time Pilot audio CPU | Namco 3-voice WSG (96 kHz) + discrete bang circuit, or 2x AY-3-8910 | 288x224 or 256x224 @ 60.61 Hz, playfield + radar tilemaps + 6-8 sprites + starfield |
| `gaplus` | Namco Gaplus | 10 (1 / 9) | *Gaplus*, *Galaga 3* | 3x MC6809E (1.536 MHz) + Namco 56XX/58XX/62XX I/O | Namco 15XX 8-voice WSG (24 kHz) + 4-bit sample player | 288x224 @ 60.61 Hz, 36x28 2bpp tilemap + 128 sprites + 3-layer starfield |
| `pacland` | Namco Pac-Land | 6 (1 / 5) | *Pac-Land* | MC6809E (1.536 MHz) + HD63701V0 MCU (`cus60-60a1.mcu`) | Namco CUS30 8-voice WSG (24 kHz) | 288x224 @ 60.61 Hz, 2 scrolling tilemaps + 64 sprites + CUS29 cookie-cut priority |
| `skykid` | Namco Sky Kid / Dragon Buster | 5 (2 / 3) | *Sky Kid*, *Dragon Buster* | MC6809E (1.536 MHz) + HD63701V0 MCU (`cus63-63a1.mcu` / `cus60-60a1.mcu`) | Namco CUS30 8-voice WSG (24 kHz) | 288x224 @ 60.61 Hz, 2 scrolling 2bpp tilemaps + 64 sprites, RGB444 PROM |
| `baraduke` | Namco Baraduke / Metro-Cross | 4 (2 / 2) | *Baraduke*, *Alien Sector*, *Metro-Cross* | MC6809E (1.536 MHz) + HD63701V0 MCU (`cus60-60a1.mcu`) | Namco CUS30 8-voice WSG (24 kHz) with reg-5 phase readback | 288x224 @ 60.61 Hz, CUS42/CUS43 dual scrolling 3bpp tilemaps + 64 4bpp sprites |
| `warpwarp` | Namco Warp & Warp / Gee Bee | 13 (7 / 6) | *Warp & Warp*, *Gee Bee*, *Bomb Bee*, *Cutie Q*, *Navarone*, *SOS*, *Kaitei Takara Sagashi* | Intel 8080 (2.048 MHz) | Discrete Gee Bee (8 kHz) or Warp & Warp (192 kHz) melody/noise/ball circuit | 272x224 @ 60.61 Hz, 34x28 1bpp tilemap + 3 hardware ball/bullet overlays |
| `snk` | SNK Pre-NeoGeo Triple-Z80 | 55 (20 / 35) | *Ikari Warriors*, *TNK III*, *Athena*, *Guerrilla War*, *Victory Road*, *ASO*, *Bermuda Triangle*, *Psycho Soldier*, *Chopper I*, *Marvin's Maze* | 3x Z80 (3.36-4.0 MHz: Main, Sub, Audio) | Dual AY-3-8910 + SNK Wave, YM3526 / YM3812 (OPL/OPL2), or Y8950 ADPCM | 288x216, 256x216, or 400x224 @ 60 Hz, BG + TX tilemaps + 16x16/32x32 sprites |
| `snk68` | SNK 68000 (A7008 / A8007) | 17 (4 / 13) | *P.O.W.*, *Street Smart*, *Ikari III: The Rescue*, *Search and Rescue* | MC68000 (9 MHz) + Z80 (4 MHz) | YM3812 (4 MHz) + uPD7759 ADPCM (640 kHz) | 256x224 @ 59.19 Hz, FG tilemap + Alpha68K 96-column sprites, 2048-entry palette |
| `bbusters` | SNK Beast Busters | 5 (1 / 4) | *Beast Busters* | MC68000 (12 MHz) + Z80 (4 MHz) + uPD7004 10-bit ADC | YM2610 OPNB (8 MHz) stereo + ADPCM-A/B | 256x224 @ 60 Hz, TX + 2 scrolling playfields + 2 double-buffered zoom sprite banks |
| `prehisle` | SNK Prehistoric Isle | 5 (1 / 4) | *Prehistoric Isle in 1930* | MC68000 (9 MHz) + Z80 (4 MHz) | YM3812 (4 MHz) + uPD7759 ADPCM (640 kHz) | 256x224 @ 59.19 Hz, ROM BG + RAM FG + TX tilemaps + 256 sprites, 1024-entry palette |
| `lasso` | SNK / Jaleco Lasso | 7 (4 / 3) | *Lasso*, *Chameleon*, *Wai Wai Jockey Gate-In!*, *Pinbo* | 2x/3x MOS 6502 (705-750 kHz), or 6502 + Z80 (3 MHz) on *Pinbo* | 2x SN76489 (2.82-3.0 MHz), or 2x AY-3-8910 (1.5 MHz) on *Pinbo* | 256x224 @ 59-61 Hz, 2bpp/3bpp tilemap + sprites + optional 256x256x1 lasso layer |

## Namco System 1 (`namcos1`)

Namco System 1 (1987-1991) pairs three 1.536 MHz Motorola MC6809E CPUs (`maincpu`,
`subcpu`, `audiocpu`) with a 6.144 MHz Hitachi HD63701V0 MCU (`cus64-64a1.mcu`)
and Namco's CUS117/CUS116/CUS123/CUS121 custom ASIC chipset:

- **CUS117 MMU and bus arbitration**: Maps 8 KiB bank windows across a 23-bit
  address space independently for `maincpu` and `subcpu`, controls CPU reset and
  IRQ/FIRQ routing, and multiplexes shared work RAM, video RAM, and protection
  key-chip regions. Tight 8-cycle quantum interleaving keeps synchronization-sensitive
  titles such as *Bakutotsu Kijuutei* (`bakutotu`) and *Splatterhouse* (`splatter`)
  lock-free.
- **Key custom protection**: Supports all three System 1 key custom families:
  Type 1 (CUS136 / CUS143 / CUS144), Type 2 (CUS151..155), and Type 3
  (CUS181..185, CUS308..311), plus per-game ID/readback mappings across all 40 sets.
- **Video (CUS116 + CUS123/CUS133 + CUS39/CUS48)**: 288x224 visible (`73..360`,
  `16..239`) at 60.6061 Hz with 6 8bpp tilemap layers (3x 64x64 scrolling, 1x 64x32
  scrolling, 2x 36x28 fixed) masked by a 1bpp transparency ROM, 127 multi-size
  sprites with shadow/highlight support, and an 8,192-entry 24-bit RGB palette
  with dynamic clipping registers.
- **Audio**: Yamaha YM2151 (OPM) at 3.579545 MHz stereo (with timer IRQ routed to
  the sound CPU FIRQ), Namco CUS30 8-voice stereo wavetable PSG (`forge-namco-wsg`)
  at 12 kHz, and dual 8-bit R2R voice DACs driven by the real HD63701V0 MCU with
  4-step gain control and 3.3 kHz low-pass filtering.

## Namco System 86 (`namcos86`)

Namco System 86 (1986-1987) bridges Namco's 6809 classics and System 1 across
six parent titles (*Rolling Thunder*, *Hopping Mappy*, *Sky Kid Deluxe*, *The
Return of Ishtar*, *Genpei ToumaDen*, and *Wonder Momo*):

- **CPUs and MCU**: Dual 1.536 MHz MC6809E CPUs (`cpu1`, `cpu2`) interleaved at a
  4-cycle quantum for shared-RAM semaphore reliability (*Rolling Thunder*, *Wonder
  Momo*), plus a real 6.144 MHz HD63701V0 MCU (`cus60-60a1.mcu` + per-game
  `mcusub` external ROM).
- **Video**: Dual CUS42/CUS43 dual-tilemap generators providing 4 independently
  scrolled 64x32 3bpp tilemap layers (`288x224 @ 60.61 Hz`), a CUS39 + CUS35/CUS48
  127-sprite generator, and resistor-weighted RGB444 color PROMs with separate
  tile/sprite color lookup PROMs.
- **Audio**: Yamaha YM2151 at 3.579545 MHz (right channel routed mono), Namco
  CUS30 8-voice WSG at 24 kHz mono, and the Namco 63701X 2-channel 8-bit voice
  sample playback expansion board at 6 kHz on *Rolling Thunder*, *Genpei ToumaDen*,
  and *Wonder Momo*.

## Namco 6809, Z80, and 8080 Classics

### Mappy / Super Pac-Man (`mappy`) and Gaplus (`gaplus`)

- **Mappy (`mappy`, 18 sets)**: Dual MC6809E (main + sound) at 1.536 MHz (adding a
  third sub-6809 on *Phozon*), Namco 56XX/58XX/59XX custom I/O chips handling
  credits, inputs, and bootup checks, Namco 15XX 8-voice WSG (`forge-namco-wsg`)
  at 24 kHz, and 288x224 video with a 36x28 2bpp tilemap, 64 16x16/32x32 sprites,
  and RGB332 color PROMs. Covers *Super Pac-Man*, *Pac & Pal*, *Grobda*, *Phozon*,
  *Mappy*, *The Tower of Druaga*, *Dig Dug II*, and *Motos* (handling `ROMREGION_INVERT`
  tile ROMs cleanly on the Mappy-layout titles).
- **Gaplus (`gaplus`, 10 sets)**: Triple 1.536 MHz MC6809E CPUs (`maincpu`, `sub`,
  `sub2`), Namco 56XX/58XX/62XX custom I/O, Namco 15XX 8-voice WSG + 4-bit sample
  player, 3-layer hardware starfield generator, 36x28 tilemap, and 128 sprites
  (with `driver_init` 2bpp/4bpp graphics unpacking).

### Pac-Land (`pacland`), Sky Kid (`skykid`), and Baraduke (`baraduke`)

These three 1984-1985 boards standardize on a 1.536 MHz MC6809E main CPU paired
with a real 6.144 MHz Hitachi HD63701V0 MCU (`forge-m6800`, `Variant::Hd63701`)
executing the genuine internal `cus60-60a1.mcu` / `cus63-63a1.mcu` firmware and
external `mcusub` ROM, plus a Namco CUS30 8-voice WSG (`forge-namco-wsg`) at 24 kHz:

- **Pac-Land (`pacland`, 6 sets)**: Two scrolling 64x32 tilemaps, 64 sprites,
  4-bank PROM palette, and CUS29 foreground cookie-cut sprite-masking priority
  (allowing Pac-Man to pass behind fire hydrants and trees).
- **Sky Kid / Dragon Buster (`skykid`, 5 sets)**: Two scrolling 64x32 2bpp
  tilemaps, 64 sprites with `init_skykid` unpacking, and RGB444 color PROMs.
- **Baraduke / Metro-Cross (`baraduke`, 4 sets)**: CUS42/CUS43 dual scrolling
  3bpp tilemaps with `init_baraduke` unpacking, 64 packed-4bpp sprites, `HOLD_LINE`
  MCU IRQ clearing, and CUS30 register-5 phase-counter readback shadow used by
  the audio engine for tempo/envelope synchronization.

### Rally-X (`rallyx`) and Warp & Warp (`warpwarp`)

- **Rally-X (`rallyx`, 22 sets)**: Covers two closely related Z80 board lineages:
  - *Rally-X* and *New Rally-X*: 3.072 MHz Z80, Namco 3-voice WSG (`forge-namco-wsg`)
    at 96 kHz, plus a discrete `RallyxBangCircuit` explosion synthesizer ported
    from MAME's `nl_rallyx.cpp` (CC0-1.0), driving a 288x224 playfield + radar
    display. *New Rally-X* split `ROM_CONTINUE` regions are reassembled at driver
    init.
  - *Jungler*, *Tactician*, *Loco-Motion*, and *Commando (Sega)*: Dual Z80 with
    Konami `LOCOMOTN_AUDIO` (Time Pilot sound board: 2x AY-3-8910 via `forge-ym2149`)
    and hardware starfield (`288x224` on *Jungler*/*Tactician*, `256x224` on
    *Loco-Motion*/*Commando*).
- **Warp & Warp (`warpwarp`, 13 sets)**: Intel 8080 (`forge-i8080`) at 2.048 MHz
  covering all seven early Namco parent titles (*Gee Bee*, *Bomb Bee*, *Cutie Q*,
  *Navarone*, *SOS*, *Kaitei Takara Sagashi*, and *Warp & Warp*), with authentic
  ported `geebee.cpp` (8 kHz) and `warpwarp_a.cpp` (192 kHz) discrete sound
  generators and 272x224 tile + 3-ball/bullet overlay video.

## SNK Pre-NeoGeo and Jaleco Boards

### SNK Pre-NeoGeo Triple-Z80 (`snk`)

Covers all 55 sets (20 parents + 35 clones) across four hardware revisions running
three Z80 CPUs (Main, Sub, and Audio at 3.36-4.0 MHz):

- **Early 3-layer boards** (*Marvin's Maze*, *Vanguard II*, *Mad Crasher*): Dual
  AY-3-8910 (`forge-ym2149`) + SNK Wave 31.25 kHz programmable waveform synthesizer
  (ported from MAME `snkwave.cpp`).
- **Mid-generation OPL boards** (*Jumping Cross*, *Gladiator*, *HAL 21*, *ASO*,
  *TNK III*, *Athena*, *Fighting Golf*, *Country Club*): AY-3-8910, YM3526, dual
  YM3526, or YM3812 (`forge-opl`).
- **Hard Flags boards** (*Ikari Warriors*, *Victory Road*): 16x16 and 32x32
  sprites with dual YM3526 or YM3526 + Y8950 ADPCM.
- **High-resolution 400x224 Turbo Front / 4bpp boards** (*Bermuda Triangle*,
  *World Wars*, *Psycho Soldier*, *Guerrilla War*, *Chopper I*, *TouchDown Fever*,
  *Fighting Soccer*): Extended 400x224 playfield with YM3526/YM3812 + Y8950 ADPCM.

### SNK 68000 (`snk68`) and Prehistoric Isle (`prehisle`)

- **SNK 68000 (`snk68`, 17 sets)**: 9 MHz MC68000 + 4 MHz Z80 + YM3812 (4 MHz) +
  uPD7759 ADPCM (640 kHz, omitted on `powbl`) driving 256x224 @ 59.19 Hz video
  with the Alpha68K 96-column sprite engine and 2,048-entry resistor-DAC palette.
  Supports both A7008 (*P.O.W.*, early *Street Smart*) and A8007/A7007 revisions
  (later *Street Smart*, *Ikari III*, *Search and Rescue* with swapped VRAM layout,
  extra ROM bank, control-inversion protection register at `$080007`, and
  bidirectional sound latch).
- **Prehistoric Isle (`prehisle`, 5 sets)**: 9 MHz MC68000 + 4 MHz Z80 + YM3812
  (4 MHz) + uPD7759 ADPCM (640 kHz) driving 256x224 @ 59.19 Hz video with a
  ROM-based 16x16 background tilemap (`1024x32`), RAM-based 16x16 foreground
  tilemap (`256x32`), 8x8 text overlay, 256 16x16 sprites, and 1,024-entry
  RGBx444 palette.

### Beast Busters (`bbusters`) and Lasso (`lasso`)

- **Beast Busters (`bbusters`, 5 sets)**: 12 MHz MC68000 (VBlank IPL 6, uPD7004
  EOC IPL 2) + 4 MHz Z80 + Yamaha YM2610 OPNB stereo @ 8 MHz (512 KiB ADPCM-A +
  512 KiB ADPCM-B) + 256-byte 28C04 parallel EEPROM (`$0F8000-$0F80FF`) + NEC
  uPD7004 10-bit 8-channel ADC reading three mounted analog light guns. Video
  renders 256x224 @ 60 Hz with an 8x8 text layer, two 16x16 column-major scrolling
  playfields, and two double-buffered SNK zoom sprite banks driven by external
  64 KiB scale-table ROMs.
- **Lasso (`lasso`, 7 sets)**: Covers all four MOS 6502 / Z80 board variants:
  *Lasso* (3x 6502 @ 705.56 kHz + 2x SN76489 + 256x256x1 bitmap layer),
  *Chameleon* (2x 6502 @ 750 kHz + 2x SN76489), *Wai Wai Jockey Gate-In!* /
  *Photo Finish* (2x 6502 + 2x SN76489 + ROM track tilemap + dynamic palette),
  and *Pinbo* (6502 @ 750 kHz + Z80 @ 3 MHz + 2x AY-3-8910 @ 1.5 MHz + 3bpp
  graphics + RGB444 PROMs).

## Modern gamepad mappings

Specialized cabinet controls are mapped for immediate playability on standard
modern gamepads without requiring dedicated arcade hardware:

- **Rotary joysticks** (SNK's LS-30, 12 notches; `ikari`, `victroad`, `tnk3`, `gwar`,
  `bermudat`, `worldwar`, `searchar`, `ikari3w`, `ikari3u`, `ikari3j`):
  - **What a notch does.** None of these games takes the position for a direction. Each step to the next
    notch turns the player an eighth of a turn from where he faces, so eight notches are a full turn,
    and a jump of more than one notch is ignored. A new life starts facing up.
  - **Right Stick**: the player turns to where it points, the short way round, a notch every other frame
    (`cab_board::rotary`). The board compares the stick with the way the player faces, which each game
    keeps in a byte of its work RAM (read, never written), so a death, a pause or a step that the
    game missed cannot put it off. A tank's turret uses the same byte.

    | Games | Player 1, 2 | Value |
    |---|---|---|
    | `ikari`, `victroad` and their sets | `$FDB6`, `$FE06` | 0 up, 2 up-right, ... 14 up-left |
    | `tnk3`, `tnk3j`, whose players take turns (bit 4 of `$FC58`: player 2's) | `$FD47`, `$FD8D` | the same |
    | `gwar` and its sets | `$E3D3`, `$E437` | the same |
    | `bermudat`, `bermudatj` | `$F408`, `$F4A8` | 0 to 7 |
    | `worldwar`, `bermudata` | `$F408`, `$F448` | 0 to 14 by 2 |
    | `searchar` and its sets | `$040197`, `$04019B` | 0 to 7 |
    | `ikari3w`, `ikari3u`, `ikari3j` | `$040B3A`, `$040B9A` | 0 to 7, anticlockwise |

  - **`L1` / `R1`** turn the grip by one notch, and go on when held. With the Right Stick let go, the aim
    stays.
  - `ikari3`, `ikari3k` and the bootlegs `ikarijpb`, `ikariram`, `tnk3b`, `dogosokb` and `gwarb` are for a
    plain joystick: the player faces the way he walks, and the Right Stick has nothing to do.
- **Beast Busters 3-player analog lightguns (`bbusters`)**:
  - All three guns take the shared `cab_drivers::gun` aim (stick position or
    mouse). Each axis maps through the `PORT_MINMAX` range of MAME `bbusters.cpp`
    in two straight pieces that meet at the port's default at the picture's
    centre: shots land under the sight at the centre and at the edges, where one
    straight line over the range lands about 10 pixels off at the centre. Fire and
    second button are fire and grenade.
- **Spinners and paddles** (*Quester* on `namcos1`; *Gee Bee*, *Bomb Bee*,
  *Cutie Q*, *Navarone* on `warpwarp`):
  - Respond simultaneously to `FrameInput.pointer`, Left and Right analog sticks,
    and digital D-pad / `L1` / `R1` fallbacks.
- **Pac-Land 3-button cabinet (`pacland`)**:
  - Standard D-pad / Left Stick `LEFT` and `RIGHT` drive the cabinet Left/Right
    run buttons, while `BTN1` (and `UP` / `BTN2`) triggers Jump, matching muscle
    memory for side-scrolling platformers.
- **Beraboh Man pressure buttons (`berabohm` on `namcos1`)**:
  - Weak, medium, and strong punch/kick pressures are exposed cleanly across face
    buttons and triggers so all attack strengths work without custom pressure pads.

## Save states and determinism

Every driver serializes 100% of its CPU, MCU, audio chip, RAM, VRAM, palette,
latch, rotary/ADC, and mixer state through versioned `forge-state` sections:

- Namco System 1 / 86: `NS01`, `C116`, `C123`, `NS86`, `C4XT`, `N63X`
- Namco Classics: `MPPY`, `RLYX`, `RBNG`, `GPLS`, `PCLD`, `SKYK`, `BRDK`, `WRPW`, `WSND`
- SNK / Jaleco Pre-NeoGeo: `SNKZ`, `SNKW`, `SN68`, `S68A`, `BBST`, `U704`, `PRHI`, `PAUD`, `LASS`

Reloading a savestate at frame 60 reproduces bit-identical framebuffer and audio
hashes at frame 120 across all fourteen families.

## Reference sources

Hardware register maps, memory banking, MCU interfaces, discrete sound circuits,
and ROM manifests were verified against audited MAME `mame0289` source files:

- **Namco System 1 (`BSD-3-Clause`)**: `src/mame/namco/namcos1.h`, `namcos1.cpp`,
  `namcos1_m.cpp`, `namcos1_v.cpp`, `c117.h`, `c117.cpp`, `namco_c116.h`,
  `namco_c116.cpp`, `namco_c123tmap.h`, `namco_c123tmap.cpp`, `namcos1_sprite.h`,
  `namcos1_sprite.cpp`, `src/devices/machine/74157.cpp`, `src/devices/sound/namco.cpp`
- **Namco System 86 (`BSD-3-Clause`)**: `src/mame/namco/namcos86.h`, `namcos86.cpp`,
  `namcos86_v.cpp`, `namco_cus4xtmap.h`, `namco_cus4xtmap.cpp`,
  `src/devices/sound/n63701x.h`, `n63701x.cpp`
- **Namco Classics (`BSD-3-Clause`, `CC0-1.0`, `GPL-2.0+`)**:
  - `src/mame/namco/mappy.cpp`, `mappy_v.cpp`, `namcoio.cpp` (`BSD-3-Clause`)
  - `src/mame/namco/rallyx.cpp`, `rallyx_v.cpp`, `src/mame/shared/timeplt_a.cpp` (`BSD-3-Clause`),
    `src/mame/namco/nl_rallyx.cpp` (`CC0-1.0`)
  - `src/mame/namco/gaplus.h`, `gaplus.cpp`, `gaplus_m.cpp`, `gaplus_v.cpp` (`BSD-3-Clause`)
  - `src/mame/namco/pacland.cpp` (`BSD-3-Clause`)
  - `src/mame/namco/skykid.cpp` (`BSD-3-Clause`)
  - `src/mame/namco/baraduke.cpp` (`BSD-3-Clause`)
  - `src/mame/namco/warpwarp.cpp`, `warpwarp_v.cpp` (`BSD-3-Clause`),
    `src/mame/namco/warpwarp_a.cpp`, `geebee.cpp` (`GPL-2.0+`)
- **SNK and Jaleco Pre-NeoGeo (`BSD-3-Clause`)**:
  - `src/mame/snk/snk.h`, `snk.cpp`, `snk_v.cpp`, `src/devices/sound/snkwave.h`, `snkwave.cpp`
  - `src/mame/snk/snk68.cpp`, `src/mame/shared/alpha68k_spr.h`, `alpha68k_spr.cpp`,
    `alpha68k_palette.h`, `alpha68k_palette.cpp`
  - `src/mame/snk/bbusters.cpp`, `snk_bbusters_spr.h`, `snk_bbusters_spr.cpp`,
    `src/devices/machine/upd7004.cpp`
  - `src/mame/snk/prehisle.cpp`
  - `src/mame/snk/lasso.cpp`
