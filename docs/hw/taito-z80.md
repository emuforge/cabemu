# Taito Classic Z80 and 6809 Arcade Boards

Taito's 1981-1991 8-bit arcade catalog spans ten distinct Zilog Z80 and Motorola
MC6809 board families covering 71 parent titles and 222 supported ROM sets in
`cabemu`. Across this decade Taito evolved from dual-MC6809 bitmap boards (*Qix*,
*Zoo Keeper*) and multi-AY-3-8910 Z80 systems (*Elevator Action*, *Jungle King*,
*Round-Up*, *The Pit*) to microcontroller-protected Z80 platforms with Yamaha FM
synthesis and custom sprite/tilemap ASICs (*Arkanoid*, *Bubble Bobble*, *The Legend
of Kage*, *Super Qix*, *The NewZealand Story*, and *Taito L-System*).

In `cabemu`, all ten board families live under `crates/cab-drivers/src/taito/` and
are aggregated through `crates/cab-drivers/src/taito/classic_mod.rs`. Every board
uses safe Rust (`#![forbid(unsafe_code)]`), deterministic `forge-state` savestates,
and authentic `forge-*` CPU, microcontroller, and sound chip cores.

## Board families overview

| `driver_id` | Hardware family | Flagship titles | CPUs and MCUs | Audio hardware | Native video |
|---|---|---|---|---|---|
| `taito_l` | Taito L-System | *Plotting*, *Puzznic*, *Raimais*, *Fighting Hawk*, *Champion Wrestler*, *Kuri Kinton* | Z80 (6-8 MHz) + optional Z80 sound CPU + MC68705 / C-Chip | YM2203 / YM2610 / MSM5205 | 320x224 @ 60 Hz, 3 tilemaps + 128 sprites, 4bpp |
| `tnzs` | Taito TNZS / SETA X1-001 | *The NewZealand Story*, *Arkanoid: Revenge of Doh*, *Extermination*, *Kabuki-Z*, *Kageki*, *Dr. Toppel* | Dual Z80 (6 MHz) + optional sound Z80 + MCU interface | YM2203 / YM2149 / OKI6295 / DAC | 256x224 @ 60 Hz, SETA X1-001 16x16 4bpp sprites/tilemaps |
| `taitosj` | Taito SJ System | *Elevator Action*, *Jungle King*, *Alpine Ski*, *Front Line*, *Time Tunnel*, *Wild Western* | Dual Z80 (4 MHz + 3 MHz) + MC68705P3/P5 MCU | 4x AY-3-8910 + 8-bit DAC | 256x224 @ 59.19 Hz, 3 scrollable 3bpp tilemaps + 32 sprites + HW collision |
| `arkanoid` | Taito Arkanoid | *Arkanoid*, *Tournament Arkanoid*, *Hexa*, *Tetris (Arkanoid)* | Z80 (6 MHz) + MC68705P3 MCU | YM2149 (3-ch SSG + DIP ports) | 256x224 @ 59.19 Hz, 32x32 3bpp tilemap + 32 sprites, 3x RGB444 PROMs |
| `bublbobl` | Taito Bubble Bobble | *Bubble Bobble*, *Tokio / Scramble Formation* | Dual/Triple Z80 (6 MHz + 6 MHz + 3 MHz) + MC6801 / HD63701 or MC68705P3 MCU | YM2203 + YM3526 (OPL) | 256x224 @ 59.19 Hz, custom object/tilemap RAM, 4bpp, 12-bit palette RAM |
| `qix` | Taito Qix | *Qix*, *Zoo Keeper*, *Space Dungeon*, *The Electric Yo-Yo*, *Kram*, *Slither*, *Complex X* | Dual MC6809E (1.25/1.33 MHz) + MC6802 (0.92 MHz) + optional MC68705P3 MCU | 8-bit stereo-attenuated DAC (or 2x SN76489 on *Slither*) | 256x240 @ 60 Hz, 256x256 8bpp bitmap, 1 KiB R2G2B2I2 palette RAM, 1 KiB NVRAM |
| `taito_roundup` | Taito Round-Up / The Pit | *Round-Up*, *The Pit*, *Intrepid*, *Dock Man*, *Super Mouse*, *Desert Dan*, *Romar Triv* | Dual Z80 (3.072 MHz + 2.5 MHz) | 2x AY-3-8910 (1.536 MHz) | 256x224 @ 60.61 Hz, column-scroll 2bpp/3bpp tilemap + solid layer + 8 sprites |
| `tsamurai` | Taito Samurai / Mission 660 | *Samurai Nihon-Ichi*, *VS Gong Fight*, *Lady Master of Kung Fu*, *Mission 660*, *The Alphax Z* | Main Z80 + 1-3 Audio Z80s (3 MHz) | AY-3-8910 + 1-2x 8-bit R2R DAC | 256x224 @ 60 Hz, BG + column-scroll FG 3bpp tilemaps + 32x32 sprites |
| `superqix` | Taito Super Qix / Prebillian | *Super Qix*, *Prebillian*, *Vs. Hot Smash*, *Perestroika Girls* | Z80 (6 MHz) + i8751/i8031 (`forge-mcs51`) or MC68705P5 (`forge-m6805`) MCU | 2x AY-3-8910 (or 1x AY-3-8910 + PCM samples) | 256x224 @ 60 Hz, dual 4bpp bitmap + 4bpp tilemap + 64 sprites, BBGGRRII palette |
| `lkage` | Taito Legend of Kage | *The Legend of Kage*, *Bygone* | Dual Z80 (6 MHz + 4 MHz) + MC68705P5 MCU | 2x YM2203 (4 MHz) or 2x YM2149 + MSM5232 | 256x224 @ 60 Hz, 3 scrolling 4bpp tilemaps + 24 sprites, 1024-entry xRGB444 palette |

## Taito Qix (`qix`)

The Taito America *Qix* platform (1981-1984) splits game logic, bitmap rendering,
and audio synthesis across three Motorola processors connected via dual-port RAM
and Motorola MC6821 Peripheral Interface Adapters (PIAs).

### Clocks and synchronization

| Subsystem | Chip | Clock / Rate | Role |
|---|---|---|---|
| Data CPU | MC6809E (`forge-m6809`) | 1.25 MHz (1.33125 MHz on *Slither*) | Game logic, input PIAs, sound commands, VSYNC IRQ |
| Video CPU | MC6809E (`forge-m6809`) | 1.25 MHz (1.33125 MHz on *Slither*) | Direct/latched 256x256 VRAM writes, palette, CRTC, CMOS NVRAM |
| Audio CPU | MC6802 (`forge-m6800`) | 0.9216 MHz E-clock (7.3728 MHz / 8) | Sample/effect playback to 8-bit DAC via PIA 4 (`data * 128 - 16384` into the attenuators, MAME `qix_a.cpp`); its interrupt handler clears the PIA flag in the instruction after `CLI`, which the 6802 runs before it takes the next interrupt |
| Coin MCU (selected titles) | MC68705P3 (`forge-m6805`) | 1.0 MHz E-clock (4 MHz / 4) | Coin handling and protection on *Space Dungeon*, *Electric Yo-Yo*, *Kram*, *Zoo Keeper* |
| Slither PSG | 2x SN76489 (`forge-sn76489`) | 1.33125 MHz | Replaces MC6802 + DAC on *Slither*, driven via PIA 1/2 CB2 strobes |

Data and Video CPUs share 1 KiB of dual-port RAM (`$8000-$83FF`, relocated to
`$0000-$03FF` on *Zoo Keeper* to open `$8000-$FFFF` for 32 KiB ROM) and trigger
each other's FIRQ lines via `$8C00`/`$8C01` (`$0C00`/`$0C01` on *Zoo Keeper*).
Because titles such as *The Electric Yo-Yo* and *Zoo Keeper* synchronize tightly
through shared RAM and race the raster beam, `cabemu` interleaves all CPUs in four
sub-slices per scanline across 273 scanlines per frame and latches the current
scanline at `$9800` on every visible line.

### Video and NVRAM

- **Bitmap VRAM (`64 KiB`)**: Mapped in two 32 KiB halves at `$0000-$7FFF` on the
  Video CPU (bank selected by bit 7 of `$9402`), or accessed indirectly through
  `$9400` using the 16-bit address latch at `$9402:$9403`. *Slither* adds a
  write-enable pixel bitmask register at `$9401`.
- **Palette RAM (`$9000-$93FF`)**: 4 banks of 256 entries selected at `$8800`
  (bits 1..0; *Zoo Keeper* `$8801` bit 2 additionally banks Video CPU ROM
  `$A000-$BFFF`). Each byte uses `R2G2B2I2` encoding mapped through a 16-level
  resistor ladder lookup table.
- **CMOS NVRAM (`$8400-$87FF`)**: 1 KiB battery-backed RAM persisted through
  `ArcadeDriver::nvram()` / `load_nvram()`. On a brand-new blank CMOS, *Qix*
  authentically displays its `LANGUAGE SELECTION` setup screen until configured.

## Taito L-System (`taito_l`)

Taito L-System (1988-1991) is a cost-reduced Z80 arcade platform built around the
custom Taito L video and memory-banking ASIC, driving a 320x224 (40x28 tiles)
display with three 4bpp tilemap layers (BG18, BG19, TX20) and up to 128 sprites.

- **Main CPU and banking**: Z80 at 6 MHz (8 MHz on later boards) with programmable
  8 KiB bank windows covering ROM, work RAM, video RAM, and palette RAM across
  board sub-variants (*Plotting*, *Puzznic*, *Raimais*, *Fighting Hawk*, *Kuri
  Kinton*, *Champion Wrestler*, *Evil Stone*, *Cachat*, *Palamedes*, *Play Girls*,
  *Cuby Bop*, and *American Horseshoes*).
- **Audio**: Board-dependent combinations of YM2203 (OPN), YM2610 (OPNB on
  *Raimais* and *Champion Wrestler*), and MSM5205 ADPCM, driven either directly by
  the main Z80 or via a secondary sound Z80.
- **Special inputs and ROM layouts**: *American Horseshoes* (`horshoes`) wires
  trackball/spinner input through `FrameInput.pointer` and loads its four split
  128 KiB GFX ROMs through a contiguous `gfx_raw` region rearranged at board init.

## Taito TNZS / SETA X1-001 (`tnzs`)

The *NewZealand Story* hardware family (1988-1990) pairs dual 6 MHz Z80 CPUs
(`maincpu` and `sub`) sharing work RAM with the SETA X1-001 (`seta001`) custom
16x16 4bpp sprite/tilemap video processor.

- **Video (`SETA X1-001`)**: Renders 256x224 visible output (`y = 16..239`) from
  an X1-001 sprite/column-strip table with per-column X/Y scroll, 16x16 4bpp
  tiled sprites, and either PROM-based (*Extermination*, *Dr. Toppel*) or RAM-based
  (*The NewZealand Story*, *Arkanoid: Revenge of Doh*, *Insector X*, *Kabuki-Z*,
  *Kageki*, *Chuka Taisen*, *Plump Pop*) RGB palette lookup.
- **Audio and MCU**: YM2203 (with SSG ports), optional third Z80 audio CPU on
  *Kabuki-Z* and *Kageki*, OKI MSM6295 / DAC / sample playback on supported sets,
  and shared-RAM / coin-MCU interfaces. *Arkanoid: Revenge of Doh* (`arknoid2`)
  wires its spinner paddle to both `FrameInput.pointer` and digital left/right.

## Taito SJ System (`taitosj`)

Taito SJ System (1982-1985) powers *Elevator Action*, *Jungle King*, *Alpine Ski*,
*Front Line*, *Time Tunnel*, *Bio Attack*, *Wild Western*, *Water Ski*, *Tin Star*,
*Kick Start*, *Highway Race*, *Space Cruiser*, and *Space Seeker*.

- **CPUs**: 4 MHz Main Z80 + 3 MHz Sound Z80 + optional MC68705P3/P5 security MCU
  (`forge-m6805`, active whenever the `mcu` ROM region is populated, with clean
  handling for non-MCU sets and bootlegs).
- **Audio**: Four AY-3-8910 PSGs (`forge-ym2149`) plus an 8-bit DAC controlled by
  the sound Z80 via bidirectional command/status latches.
- **Video and hardware collision**: 256x224 (`y = 16..239`) with three 32x32
  scrollable 3bpp tilemap layers, 32 16x16 sprites, 64-entry palette RAM, and
  per-frame hardware sprite-to-sprite and sprite-to-playfield collision latches
  read back by the main Z80.
- **Inputs**: the coins in `IN2` are active high on *Alpine Ski*, *Bio Attack*,
  *Adventure Canoe* and *Kick Start* and active low on the rest (MAME
  `taitosj.cpp`); *Kick Start* stops at power on when it sees a coin held. *Kick Start* maps only `0x8800-0x8801` of the MCU window;
  `0x8802` and up read 0, and its program waits while `0x8802` bit 0 is set.

## Taito Arkanoid (`arkanoid`)

The *Arkanoid* board (1986) runs a single 6 MHz Z80 paired with a Yamaha YM2149
SSG (also hosting DIP switch ports A and B) and a Motorola MC68705P3 protection
and paddle-reading microcontroller (`forge-m6805`).

- **Authentic MC68705P3 MCU**: When the `mcu` ROM region is present, `cabemu` runs
  the real 68705P3 firmware with exact Port A bidirectional latch, Port B paddle
  mux, and Port C semaphore/latch handshake (`PC0` host flag, `PC1` MCU flag,
  `PC2` host ack, `PC3` MCU latch). Bootleg sets (*Hexa*, *Tetris (Arkanoid)*,
  unprotected clones) use their corresponding board memory maps and protection
  handlers cleanly.
- **Video**: 256x224 (`y = 16..239`), 32x32 8x8 3bpp background tilemap, 32 8x8
  sprites, and 512-entry RGB444 color PROMs.
- **Spinner input**: The Vaus rotary dial responds simultaneously to
  `FrameInput.pointer` (delta/position), `FrameInput.axes`, and digital
  `LEFT`/`RIGHT` buttons so the game is immediately playable with mouse, gamepad,
  or keyboard.

## Taito Bubble Bobble (`bublbobl`)

*Bubble Bobble* and *Tokio / Scramble Formation* (1986) combine a 6 MHz Main Z80,
6 MHz Sub Z80, 3 MHz Sound Z80, and an authentic microcontroller: an MC6801 /
HD63701 (`forge-m6800`) on *Bubble Bobble* or an MC68705P3/P5 (`forge-m6805`) on
*Tokio* (with clean bootleg handlers for *Bobble Bobble* and `bub68705`).

- **Audio**: Yamaha YM2203 (OPN) + Yamaha YM3526 (OPL, `forge-opl`) driven by the
  3 MHz sound Z80 with timer IRQ and NMI command latch.
- **Video**: 256x224 (`y = 16..239`) driven by Taito's custom object/tilemap RAM
  (`$D000-$DFFF` tilemaps, `$E000-$EFFF` object column/sprite descriptors), 4bpp
  GFX ROMs, and 256-entry 12-bit palette RAM (`$F800-$F9FF`).

## Taito Round-Up / The Pit / Intrepid / Super Mouse (`taito_roundup`)

This early 1981-1984 dual-Z80 architecture (3.072 MHz Main Z80 + 2.5 MHz Sound Z80
with 2x AY-3-8910 at 1.536 MHz) spans *Round-Up*, *The Pit*, *Desert Dan*, *Dock
Man*, *Intrepid*, *Super Mouse*, *Macho Mouse*, *Zarya Vostoka*, and *Romar Triv*.

- **Memory map variants**: *Round-Up* and *The Pit* map Color RAM at `$8800-$8BFF`
  and Video RAM at `$9000-$93FF` (mirrored); *Intrepid*, *Dock Man*, *Super Mouse*,
  and *Romar Triv* relocate Color RAM to `$9400-$97FF` and add a 2-bank GFX select
  bit at `$B005`. *Romar Triv* additionally maps its encrypted trivia question ROM
  bank reader at `$4000-$4FFF`.
- **Video**: 256x224 (`y = 16..239`, 60.6061 Hz) with 32x32 2bpp (3bpp on *Super
  Mouse* / *Macho Mouse*) column-scrolling tilemap, a solid-color background/foreground
  priority layer derived from Color RAM bits 6..4 and 7, 8 16x16 sprites, and a
  32-entry resistor-weighted (or 5-bit/4-bit on *Super Mouse*) color PROM.

## Taito Samurai / VS Gong Fight / Mission 660 (`tsamurai`)

Kaneko/Taito's 1984-1986 multi-Z80 boards run all CPUs at 3.0 MHz (24 MHz / 8):

- **Samurai Nihon-Ichi / Lady Master of Kung Fu / Go Go Mr. Yamaguchi**: Main Z80
  drives an AY-3-8910 directly on I/O `$00-$01` and dispatches commands (`$F401`,
  `$F402`) to two Z80 sample-player CPUs feeding dual 8-bit R2R DACs (`$6002`).
- **Mission 660 / The Alphax Z**: Adds a third audio Z80 (`audio3`) dedicated to
  the AY-3-8910 (clocked by VBlank NMI) plus extended BG (`attr` bit 5) and FG
  (`mainlatch` bit 7) tile banking.
- **VS Gong Fight / Ring Fighter**: Earlier single-tilemap board with 16 32x32
  sprites and a single audio Z80 running both the AY-3-8910 and DAC with a 180 Hz
  gated NMI.
- **Video**: 256x224 (`y = 16..239`), 3bpp planar BG and column-scrolled FG
  tilemaps, 32x32 3bpp planar sprites, and 256-entry RGB444 color PROMs.

## Taito Super Qix / Prebillian / Vs. Hot Smash (`superqix`)

Kaneko/Taito's 1986-1987 Z80 (6 MHz) boards introduce packed 4bpp graphics and
8-bit `BBGGRRII` palette RAM mapped into Z80 I/O space (`$0000-$01FF`):

- **Super Qix (`sqix`, `sqixb1`, `sqixb2`, `perestro`)**: Pairs the 6 MHz Z80
  (running 4 NMIs per frame when enabled via port `$0410` bit 3) with an Intel
  i8751 (`forge-mcs51`, or external-ROM i8031 on `sqixb1`) communicating through
  AY-3-8910 #2 Port B and handshake semaphores on AY-3-8910 #1 Port B. Two 4bpp
  256x224 bitmaps sit in Z80 I/O space at `$0800-$77FF` and `$8800-$F7FF`, layered
  between low-priority and high-priority 8x8 BG tiles and 64 16x16 sprites.
- **Prebillian / Vs. Hot Smash (`pbillian`, `hotsmash`)**: Earlier revision without
  bitmap layers, using one AY-3-8910, a 3906.25 Hz raw 8-bit unsigned PCM sample
  player (`$041A`), and an authentic MC68705P5 (`forge-m6805`) quadrature dial and
  protection MCU on I/O `$0408`.

## Taito Legend of Kage (`lkage`)

*The Legend of Kage* and *Bygone* (1984-1985) pair a 6 MHz Main Z80, a 4 MHz Sound
Z80, and an authentic MC68705P5 (`forge-m6805`) protection MCU wired through
Taito's standard `PB1`/`PB2` latch and `PC0`/`PC1` semaphore interface (`$F062`
data, `$F087` status; bootlegs use their board-specific response handler).

- **Video**: 256x224 (`y = 16..239`) with three independently scrolled 32x32 4bpp
  planar tilemaps (`TX` `$F400`, `FG` `$F800`, `BG` `$FC00`), 24 16x16/16x32
  sprites (`$F100-$F15F`) with per-sprite priority masking against FG/TX, and
  1,024-entry little-endian `xRGB444` palette RAM (`$E800-$EFFF`).
- **Audio**: Dual Yamaha YM2203 (OPN, `forge-ym2203`) at 4 MHz (`$9000-$9001` and
  `$A000-$A001`), with YM1 timer overflow driving the Sound Z80 IRQ and gated
  sound-latch writes (`$F060` -> `$B000`) driving the Sound Z80 NMI. The `lkagem`
  revision swaps the YM2203 pair for dual YM2149 + MSM5232.

## Save states and determinism

Every driver serializes 100% of its CPU, MCU, audio chip, RAM, VRAM, palette,
latch, and mixer state through versioned `forge-state` sections (`RNDP`, `TSAM`,
`SQIX`, `LKAG`, `QIX!`, and the dedicated sections in `taito_l`, `tnzs`,
`taitosj`, `arkanoid`, and `bublbobl`). Reloading a savestate at frame 60 produces
bit-identical framebuffer and audio hashes at frame 120 across all ten families.

## Reference sources

Hardware register maps, memory banking, video layouts, and ROM manifests were
verified against audited MAME `mame0289` BSD-3-Clause source files:

- `src/mame/taito/taito_l.cpp`
- `src/mame/taito/tnzs.cpp`, `tnzs_video.h`, `tnzs_video.cpp`, `src/devices/video/x1_001.h`, `x1_001.cpp`
- `src/mame/taito/taitosj.cpp`, `taitosj.h`, `taitosj_m.cpp`, `taitosj_v.cpp`, `taitosjsec.h`, `taitosjsec.cpp`
- `src/mame/taito/arkanoid.cpp`, `arkanoid.h`, `arkanoid_m.cpp`, `arkanoid_v.cpp`
- `src/mame/taito/bublbobl.cpp`, `bublbobl.h`, `bublbobl_m.cpp`, `bublbobl_v.cpp`
- `src/mame/taito/qix.cpp`, `qix.h`, `qix_m.cpp`, `qix_v.cpp`, `qix_a.cpp`
- `src/mame/taito/roundup.cpp`
- `src/mame/taito/tsamurai.cpp`, `tsamurai.h`, `tsamurai_v.cpp`
- `src/mame/taito/superqix.cpp`, `superqix.h`, `superqix_v.cpp`
- `src/mame/taito/lkage.cpp`
- `src/mame/shared/taito68705.h`, `taito68705.cpp`
