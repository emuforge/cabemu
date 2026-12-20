# Metro and Imagetek

The boards of `crates/cab-metro/`: Metro's 68000 boards, the ones Excellent System and Human
built around the same video chip, and Technosoft's two.

| Driver | Processors | Video | Sound |
|---|---|---|---|
| `metro` | 68000 at 12 or 16 MHz | Imagetek I4100, I4220 or I4300, on Human's boards with a Konami 053936 behind it | one of the five below |
| `metro_hyprduel` | two 68000s at 10 MHz | Imagetek I4220 | YM2151 (Hyper Duel) or YM2413 (Magical Error wo Sagase), MSM6295 |

A game's row in `src/metro/games.rs` says where its memories, ports and chips are by megabyte,
which interrupts it has, and which sound hardware.

## The video chip (`i4100.rs`, `i4100_draw.rs`)

The I4100, I4220 and I4300 are one design. Offsets are within the chip's 512 KiB.

| Offset | What |
|---|---|
| `00000`, `20000`, `40000` | a layer each: 256 x 256 tiles |
| `60000` | a 64 KiB window on the graphics ROMs, placed by the ROM bank register |
| `70000` | 8 KiB of scratch RAM |
| `72000` | 4,096 colors, `GRBx 5551` |
| `74000` | 512 sprites of four words |
| `75000`, `76000`, `77000` | the upper left 64 x 32 tiles of each layer once more |
| `78000` | the tile table: 512 entries of two words |
| `78800` on | registers |

- **Layers.** Each shows a window of 64 x 32 tiles of its map, which repeats in itself; the window
  registers place it and the scroll registers move it. A tile word names an entry of the tile table
  and one of its 16 tiles, so a set of tiles changes its color or its place with one write. Bit 15
  makes it a block of one color. The I4220 and I4300 also have tiles of 16 x 16 and of 8 bits,
  which are what color 15 selects.
- **Sprites** are 8 to 64 pixels a side and zoom along an exponential curve of 64 steps. The first
  one drawn on a pixel keeps it, and hides later ones even where a layer covers it.
- **The blitter** unpacks a stream from the graphics ROMs into the high or low bytes of a layer:
  copy, count up, fill, pass over, next row, stop. Its interrupt comes 500 microseconds after its
  last register is written. A blit that names no layer still runs and interrupts. Puzzli needs it:
  its list of blits can go around through entries that were never filled, and waits for each.
- **Interrupts.** Eight sources are raised, masked and acknowledged in the chip. On the I4300 each
  has a level and each level a vector; the others have one line and the board's autovector.

How it is drawn fast: the ROMs are unpacked to a byte a pixel once, and each 64 pixels are marked
as clear, solid or mixed, so that a layer is drawn in runs of whole tiles and most of them are a
fill, a copy or nothing. Lines are drawn together until a write would change what is on them
(`I4100::shows`). A write of the same value, an interrupt acknowledged or the blitter's operands
do not split a picture.

## Time

Interrupts that come by time (vertical blank, its end, lines, the blitter, the boards' own
timers) are kept as the cycle they are due at, and are raised when the 68000 looks at its interrupt
lines. A frame is one run of the 68000 on `metro`. The sound side runs behind and catches up when
the 68000 writes a command or reads a status.

On `metro_hyprduel` both processors share memory and poll it, so they take turns of 128 cycles.
The line that holds the second one in reset also resets the sound chips. Hyper Duel shows it: it
restarts that processor before a stage and gives it a command at once, which is lost if a timer of
the YM2151 still interrupts from before.

## Sound

| Hardware | Games | Notes |
|---|---|---|
| uPD78C10 at 12 MHz, YM2413 or YM2151, MSM6295 | most of Metro's | The 68000 sends commands bit by bit into the microcontroller's serial port through a shift register on the board, whose top bit goes first, and polls a busy line. `INT2` is the YM2151's timer |
| YMF278B | Bal Cube, Bang Bang Ball and Battle Bubble, Mouse Shooter GoGo, the later Daitoride | The 68000 drives it. Its FM section and timers run at 684 clocks a sample and its PCM section at 768 |
| ES8712 with an MSM6585, MSM6295 | Varia Metal | The ES8712 only counts through its ROM and feeds the MSM6585 |
| Z80 at 8 MHz, YM2610 | Blazing Tornado, Grand Striker 2 | |
| YM2413, MSM6295 | Mouja | The 68000 drives both |

Levels follow MAME's routes. The constants at the end of `sound.rs` bring forge's chips to the same
loudness for a route of 1, measured with both playing the same music.

## Where it differs from MAME

- **The sound processor's busy line.** MAME runs the two processors in slices, so its 68000 sees
  the line as it was at the last timer event. Here it sees it at the cycle of its read. Programs
  that count their polls keep another number in RAM from then on.
- **Random numbers.** Blazing Tornado and Grand Striker 2 draw them while they wait for a frame, so
  one wait loop more or less gives another game.
- **The two 68000s.** MAME stops the main one at three addresses until the other has read them.
  Here they run side by side.
- **Colors at power on.** MAME's palette starts with colors of its own, which show for a moment; here the
  palette is black until it is written.
- **A blit without a layer** interrupts here and is ignored there.

## Tests

`src/metro/tests.rs` has the blitter's stream, the ROMs' order, layer and sprite priorities, the
window, zoom, flips, lines drawn apart against a whole picture, interrupts, the layouts of the
savestates, and each kind of board going on from a loaded state, with graphics and programs written
there.
