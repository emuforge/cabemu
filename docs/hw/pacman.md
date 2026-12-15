# Pac-Man and Ms. Pac-Man (`pacman`) Hardware

Namco's 1980 Z80 arcade board (Puck Man / Pac-Man) and General Computer Corporation's 1981 auxiliary daughterboard (Ms. Pac-Man) share a single-Z80 architecture with a 36x28 tilemap, 8 hardware sprites, resistor-weighted bipolar PROM colors, and Namco's custom 3-voice Wavetable Sound Generator (WSG).

## System Overview

| Subsystem | Specification |
|---|---|
| Driver ID | `pacman` |
| Master Clock | `18.432 MHz` crystal |
| CPU | Zilog Z80 (`forge-z80`) at `3.072 MHz` (`18.432 MHz / 6`) |
| Frame Timing | `384 x 264` at `6.144 MHz` pixel clock (`~60.606061 Hz`, `50,688` Z80 T-states/frame) |
| Interrupts | VBLANK maskable `/INT` in Z80 IM 2; vector latched via `OUT (0x00), A`, gated by `0x5000` |
| Display | `288 x 224` native (`36 x 28` 8x8 tiles + 8 16x16 sprites), `Rotate90` (`224 x 288` portrait) |
| Palette | 32-byte resistor-weighted color PROM (`82S123`) + 256-byte palette LUT PROM (`82S126`) |
| Audio | 3-voice Namco WSG clocked at `96,000 Hz` (`18.432 MHz / 6 / 32`) backed by 256-byte waveform PROM |

## Memory Map

On the stock Pac-Man PCB, `A15` is ignored across ROM and RAM/IO space:

| Address Range | Mapping |
|---|---|
| `0x0000` - `0x3FFF` | 16 KB Program ROM (mirrored at `0x8000` - `0xBFFF` on stock Pac-Man) |
| `0x4000` - `0x43FF` | 1 KB Video RAM (tile codes) |
| `0x4400` - `0x47FF` | 1 KB Color RAM (5-bit palette LUT selector per tile) |
| `0x4800` - `0x4BFF` | Unmapped read returns `0xBF` |
| `0x4C00` - `0x4FEF` | Work RAM |
| `0x4FF0` - `0x4FFF` | Sprite RAM 1 (8 sprites x 2 bytes: `[code<<2 \| flipy<<1 \| flipx]`, `[color]`) |
| `0x5000` - `0x503F` (R) | `IN0`: Active-low P1 joystick (`UP/LEFT/RIGHT/DOWN`), rack test, `COIN1`, `COIN2`, `SERVICE1` |
| `0x5040` - `0x507F` (R) | `IN1`: Active-low P2 joystick, test switch, `START1`, `START2`, upright cabinet jumper |
| `0x5080` - `0x50BF` (R) | `DSW1`: Coinage, lives, bonus life, difficulty, ghost names |
| `0x50C0` - `0x50FF` (R) | `DSW2`: Secondary DIP bank (`0xFF` default) |
| `0x5000` - `0x5007` (W) | 74LS259 latch: `0` = IRQ enable, `1` = sound enable, `3` = flip screen, `6` = coin lockout, `7` = coin counter |
| `0x5040` - `0x505F` (W) | Namco WSG 4-bit sound registers |
| `0x5060` - `0x506F` (W) | Sprite RAM 2 (8 sprites x 2 bytes: `y`, `x`) |
| `0x50C0` (W) | Watchdog reset |

I/O port `0x00` (`OUT (0x00), A`) latches the 8-bit IM 2 interrupt vector byte placed on the data bus during VBLANK interrupt acknowledge.

## Video Architecture

- **Tilemap Addressing**: The `36 x 28` visible tile grid (`288 x 224` pixels) maps into the 1 KB VRAM via a non-linear row/column scan formula (`pacman_scan_rows`): the top and bottom 2-tile score/credit bands (`col < 2` and `col >= 34`) use vertical strips, while the central `32 x 28` maze area uses linear row-major offsets.
- **2bpp Planar-Packed Graphics**: Both 8x8 tiles (16 bytes each) and 16x16 sprites (64 bytes each) pack 4 pixels per byte, with bitplane 0 (MSB) in bits 7 - 4 and bitplane 1 (LSB) in bits 3 - 0.
- **Sprites**: Eight 16x16 sprites are drawn back-to-front (`offs = 14, 12, ..., 0`), clipped to `x in 16..272` with horizontal wraparound (`sx - 256`) for the maze tunnels. Palette LUT entry `0` is transparent.
- **Resistor-Weighted Palette**: The 32-byte `82S123` PROM drives resistor ladders of `1000 / 470 / 220` ohms on Red (bits 0 - 2) and Green (bits 3 - 5) and `470 / 220` ohms on Blue (bits 6 - 7). Each tile and sprite selects one of 32 four-entry rows in the 256-byte `82S126` lookup PROM, whose low 4 bits index entries `0..15` of the color PROM.

## Namco WSG Audio

The Namco 3-voice Wavetable Sound Generator clocks three 20-bit phase accumulators at `96,000 Hz`. Voice 0 has a full 20-bit frequency register (`0x5050` - `0x5054`), while voices 1 and 2 use 16-bit frequency registers shifted left by 4 (`0x5056` - `0x5059` and `0x505B` - `0x505E`). The top 5 bits of each accumulator index one of 8 32-sample 4-bit waveforms stored in the 256-byte waveform PROM (`82S126.1M`), scaled by each voice's 4-bit volume register (`0x5055`, `0x505A`, `0x505F`) and gated by the master sound latch at `0x5001`.

## Ms. Pac-Man Auxiliary Board and Variants

Ms. Pac-Man runs on a standard Pac-Man PCB fitted with GCC's Z80 daughterboard containing three encrypted EPROMs (`u5`, `u6`, `u7`) and address-trap banking logic:

- **Decryption and Patching**: At initialization, `u5`, `u6`, and `u7` undergo address-line and data-line bit permutations (`bitswap`), and forty 8-byte patches from `0x8000` - `0x81EF` are overlaid onto the Pac-Man base ROM image in `0x0000` - `0x2FFF` to form Bank 1 (64 KB). Bank 0 retains the unmodified Pac-Man ROMs mirrored at `0x8000` - `0xBFFF`.
- **Trap-Address Banking**: Execution begins in Bank 1. Any read or write touching `0x0038` - `0x003F`, `0x03B0` - `0x03B7`, `0x1600` - `0x1607`, `0x2120` - `0x2127`, `0x3FF0` - `0x3FF7`, `0x8000` - `0x8007`, or `0x97F0` - `0x97F7` switches immediately to Bank 0 (defeating checksum/self-test mismatches). Accessing `0x3FF8` - `0x3FFF` re-enables Bank 1.
- **32 KB Linear Variant (`woodpek`)**: Bootleg conversions that omit the daughterboard map a flat 32 KB ROM linearly across `0x0000` - `0x3FFF` and `0x8000` - `0xBFFF` without trap banking.
