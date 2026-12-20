# Atari Centipede

Atari's Centipede hardware (`centiped` driver) is a single-CPU 6502 arcade board
combining an Atari POKEY sound chip, a 64-byte ER2055 electrically alterable ROM
for high-score persistence, a 32x30 planar playfield with 16 motion objects, and
quadrature optical trackball inputs alongside digital joystick ports.

## Processor, timing, and interrupts

- **Master oscillator**: 12.096 MHz.
- **Main CPU**: MOS 6502 NMOS (`forge-6502`) at 1.512 MHz (`12.096 MHz / 8`),
  25,200 cycles per 60 Hz frame of 256 lines, 240 of them shown. A frame starts as
  the vertical blank starts. Millipede, Warlords and Maze Invaders have the same board
  timing (`centiped_kit::Beam`).
- **32V IRQ generator**: an IRQ latch is clocked every 16 lines on the rising edge of
  `16V` and takes the value `32V` had, so four interrupts come in a frame. Any write
  to `$1800` (`$2600` on Millipede and Maze Invaders) clears it. The 6502 looks at
  the line a cycle before an instruction ends, MAME's as the next one starts: the line
  is seen a cycle before it changes, so the two take the same interrupts.
- **Watchdog**: eight frames without a write to `$2000` (`$2680`, `$4000` on Warlords)
  reset the processor.
- **POKEY**: runs to the cycle of each access, so its timers, sound and random numbers
  fall on the processor's cycles.
- **Pictures**: the lines that the beam has passed are drawn before the program changes
  the characters, the objects, the colours or the flip, so a change in the middle of a
  frame shows from that line on.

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
| `$2400` | W | Written by the program; the counters' clear input is not wired there (MAME 0.289) |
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

An Atari POKEY (`forge-pokey`) clocked at 1.512 MHz makes the music and the effects and gives
the random numbers (`$100A`). Its output goes into an op-amp with 3.3k and 0.01 uF in its
feedback, a low pass at about 4.8 kHz; the level is fitted to MAME 0.289's.

## Controls, EAROM persistence, and savestates

- **Trackball**: the stick, the mouse or a finger roll the ball: up and right move the
  shooter up and right. The two 4-bit counters, with the direction latched as they move, are
  read four times a frame, and a frame's counts are given in four turns, at most 28 a frame.
  On a cocktail table the second player's counters turn the other way, so that the same stick
  moves the second player's shooter the way it is pushed on the turned picture.
- **Joystick**: the D-pad is the 8-way joystick (`IN3`) that the program reads too.
- **Revision 4** (`centiped`) is for one player: `IN0` bit 4 reads 1 and there is no second ball.
- **Warlords**: each pot scan takes the paddles where they are as it starts.
- **Maze Invaders**: the four analog stick channels, the second player's turned round.
- **ER2055 EAROM**: all 64 bytes (default `$FF`, written by clearing bits after an
  erase) are exposed through `nvram()` and `load_nvram()`.
- **Savestates**: `CNTP` and `CNTX` version 2 add the beam, the balls and the cycle the
  sound chips have run to. Version 1 states load.

## Against MAME 0.289

With the same random numbers, the memory of Centipede, Centipede revision 3 (two players, and
again as a cocktail table with the second player's picture turned), Millipede, Warlords and Maze
Invaders is the same as MAME's in every frame of games of 4,000 to 9,000 frames, with the
trackball, the paddle, the stick and the D-pad, and every picture compared is the same. What
differs:

- **A taken branch.** A 6502 takes an interrupt that comes in the last cycle of a taken branch one
  instruction later. MAME takes it at once. Millipede parts from MAME there after 6,082 frames;
  with MAME's rule put in for a test it stays in step.
- **Random numbers.** MAME brings a POKEY up to date when its scheduler runs, so what `RANDOM` reads
  depends on where a timeslice ends. The comparison gives both emulators the same numbers, but
  for `$FF` in init mode, which the programs test.

## Sources and simplifications

- Hardware behavior and ROM layouts are derived from Atari Centipede schematics
  and audited BSD-3-Clause MAME `mame0289` sources (`src/mame/atari/centiped.h`,
  `centiped.cpp`, `centiped_v.cpp`, `src/devices/machine/er2055.cpp`).
- **Simplifications**: the 6502's clock is said to slow to 0.756 MHz while it reaches the
  playfield RAM (MAME's comment). Neither MAME nor cabemu models that, and the comparisons above
  run without it.
