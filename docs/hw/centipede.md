# Atari Centipede

Atari's Centipede hardware (`centiped` driver) is a single-CPU 6502 arcade board
combining an Atari POKEY sound chip, a 64-byte ER2055 electrically alterable ROM
for high-score persistence, a 32x30 planar playfield with 16 motion objects, and
quadrature optical trackball inputs alongside digital joystick ports.

## Processor, timing, and interrupts

- **Master oscillator**: 12.096 MHz.
- **Main CPU**: MOS 6502 NMOS (`forge-6502`) at 1.512 MHz (`12.096 MHz / 8`),
  executing 25,200 cycles per 60 Hz frame across 256 total scanlines (240
  visible). Frames lie on the clock's grid and start as VBLANK starts, at line 240.
- **32V IRQ generator**: Hardware clocks an IRQ latch every 16 scanlines on the
  rising edge of `16V`, latching the prior state of `32V` (four IRQs per frame,
  240 Hz). Any write to `$1800` acknowledges and clears the IRQ line.

## Memory map

The 6502 address bus is decoded with a 14-bit global mask (`addr & $3FFF`),
mirroring `$2000-$3FFF` ROM into `$E000-$FFFF` for hardware vectors.

| Address range | Access | Function |
|---|---|---|
| `$0000-$03FF` | R/W | Work RAM (1 KiB) |
| `$0400-$07BF` | R/W | Playfield tile RAM (32x30 bytes) |
| `$07C0-$07FF` | R/W | Motion object RAM (16 sprites: picture/flip, Y, X, color) |
| `$0800-$0801` | R | Option DIP switch banks `DSW1` and `DSW2` (active low) |
| `$0C00` | R | `IN0`: Trackball X counter (`0..3`), cocktail (`4`), self-test (`5`, active low), VBlank (`6`), trackball X sign (`7`) |
| `$0C01` | R | `IN1`: Start 1/2, Fire 1/2, slam, and coin switches (active low) |
| `$0C02` | R | `IN2`: Trackball Y counter (`0..3`) and trackball Y sign (`7`) |
| `$0C03` | R | `IN3`: P1 and P2 8-way digital joysticks (active low) |
| `$1000-$100F` | R/W | Atari POKEY (`forge-pokey`) audio, timers, and LFSR RNG |
| `$1400-$140F` | W | Inverted 4-bit color RAM (`$1404-$1407` playfield, `$140C-$140F` sprites) |
| `$1600-$163F` | W | ER2055 EAROM 6-bit address and 8-bit data latch |
| `$1680` | W | ER2055 EAROM control and clock latch (`CK`, `/C1`, `C2`, `CS1`) |
| `$1700-$173F` | R | ER2055 EAROM read data latch |
| `$1800` | W | IRQ acknowledge |
| `$1C00-$1C07` | W | 74LS259 output latch (bit 7 of data sets coin counters, start LEDs, and bit 7 screen flip) |
| `$2000` | W | Watchdog reset |
| `$2400` | W | Clear mini-trackball counters |
| `$2000-$3FFF` | R | Program ROM (8 KiB) |

## Video hardware

- **Display**: 256x240 visible native raster rotated `Rotate270` (240x256
  vertical orientation) at 60 Hz.
- **Playfield**: 32x30 tiles of 8x8 2bpp planar graphics (`gfx1`, tile index
  `(raw & $3F) + $40`, bit 6 flip-X, bit 7 flip-Y).
- **Motion objects**: 16 sprites of 8x16 2bpp planar graphics (`gfx1`), drawn
  with an 8-pixel edge clip (`x < 248` unflipped, `x >= 8` flipped). Each
  sprite's 6-bit color attribute maps pens 1, 2, and 3 independently onto the
  4-entry sprite palette; pen 0 and any pen mapped to color index 0 are
  transparent.
- **Color RAM**: Four inverted bits (`~data`): R (bit 0), G (bit 1), B (bit 2),
  and an alternate intensity bit (bit 3) that reduces blue (or green when blue
  is zero) from `$FF` to `$C0`.

## Audio hardware

An Atari POKEY (`forge-pokey`) clocked at 1.512 MHz generates all four-channel
polynomial music, laser, spider, flea, and centipede sound effects as well as
hardware random numbers (`$100A`). Mono POKEY output is linearly resampled into
735 stereo PCM frames per 60 Hz frame at 44.1 kHz via `AudioMixer`.

## Controls, EAROM persistence, and savestates

- **Dual trackball and joystick support**: Centipede's ROM natively polls both
  `IN3` (8-way digital joystick) and `IN0`/`IN2` (4-bit optical mini-trackball
  counters with latched direction sign bit). The driver maps the digital D-pad
  directly to `IN3` while feeding pointer deltas (`pointer.dx`/`pointer.dy`) and
  left analog stick deflection (`axes[0][0..2]`) into a deterministic fixed-point
  trackball accumulator stepped at 240 Hz (clamped to +/-7 counts per 64
  scanlines to prevent counter wraparound). Primary fire responds to both `BTN1`
  and `pointer.left`.
- **ER2055 EAROM**: All 64 bytes of the GI ER2055 (default `$FF`, with authentic
  erase-before-write bitwise AND semantics) are exposed through `nvram()` and
  `load_nvram()` for high-score persistence.
- **Savestates**: Complete `forge-state` section (`CNTP` v1) covering 6502,
  POKEY, ER2055, RAM, palette, scanline IRQ state, fixed-point trackball state,
  and `AudioMixer`.

## Sources and simplifications

- Hardware behavior and ROM layouts are derived from Atari Centipede schematics
  and audited BSD-3-Clause MAME `mame0289` sources (`src/mame/atari/centiped.h`,
  `centiped.cpp`, `centiped_v.cpp`, `src/devices/machine/er2055.cpp`).
- **Simplifications**: The hardware 6502 clock halving during playfield RAM bus
  accesses (1.512 MHz to 0.756 MHz) is modeled at nominal 1.512 MHz; the POKEY
  op-amp RC output low-pass is handled by the shared cabinet audio stage rather
  than a discrete analog filter.
