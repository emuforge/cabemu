# More 1980s boards

The boards of `crates/cab-eighties/`. They share a shell that makes a driver of a board, a grid for
frames and lines on each processor's clock, tiles and sprites drawn as pen numbers, and sound chips
that are brought up to the cycle of each access.

| Driver | Board | CPU | Sound |
|---|---|---|---|
| `kikikai` | Taito: KiKi KaiKai, Kick and Run | 2x Z80 at 6 MHz, MC6801U4; a Z80 at 4 MHz on the second | YM2203 |
| `flstory` | Taito: The FairyLand Story, Onna Sanshirou, Rumba Lumber, Victorious Nine | Z80, MC68705P5 | Z80, YM2149, MSM5232, DAC |
| `chaknpop` | Taito: Chack'n Pop | Z80 at 3 MHz, MC68705P5 | 2x AY-3-8910 |
| `toypop` | Namco: Libble Rabble, Toypop | MC6809E, 68000 at 6.144 MHz | MC6809E, 15XX |
| `tceptor` | Namco: Thunder Ceptor | MC6809E, 68000 at 12.288 MHz, HD63701 | 2x 65C02, YM2151, CUS30, DAC |

## Processors that share RAM

Where two processors talk through RAM, each runs to where the other is, as finely as the game needs:
one instruction at a time on `kikikai`, whose sound Z80 does sums for the game, and in turns of a
fraction of a line on Namco's boards. A processor that another one holds in reset starts at the cycle
of the write that lets it go. MAME gives each its turn until the next timer, so games whose random
numbers come from how long a wait took go another way there.

## Colours at the end of a picture

A colour written in the vertical blank belongs to the next picture here, as on a tube. MAME applies
it to the picture just drawn, so cycling colours are a frame earlier there.

## Taito's 68705

`common/mcu.rs` has the two latches and their flags that Taito put between the main Z80 and a
68705P5. The 68705 is run up to the cycle of each access.

## Taito's sound half

`common/taito_sound.rs` is the Z80 at 4 MHz with one or two PSGs, an MSM5232, a DAC and Toshiba
TA7630 volume controls (16 steps that grow from 1.5 dB) that several Taito boards have, each with a
map of its own. Its NMI needs a command in the latch and an open gate.

The **MSM5232** (`forge-msm5232`) was measured from outside: its notes, noise, attack and decay times
and how its registers move the envelope are in the crate's README.

## KiKi KaiKai

The picture is made of columns only: each object is 16 dots wide, with a list of tiles in RAM, as on
Bubble Bobble. The MC6801U4 fetches from the main Z80's RAM through its ports: port 4 is the address,
port 3 the data, port 2 has the strobe, and its interrupt is the vertical blank. Kick and Run's third Z80 runs only
with the switch for four players on one board.

`LD A,I` interrupted as it ends clears the parity flag, as Zilog's manual says. Kick and Run takes a
random number there, and MAME leaves the flag set.

## The FairyLand Story

One map of 32x32 tiles scrolls by columns. Each tile is in one of two classes, which split its 16
pens between a half behind the sprites and one before them. A sprite's priority bit says which of
the lower class's front halves hide it. Rumba Lumber draws the same halves in a fixed order, and
Victorious Nine has no halves.

## Chack'n Pop

Four planes of dots lie over the characters and the sprites and change the pens under them: the
cage and the hearts are drawn in them.

## Namco's 56XX and 58XX

Four-bit microcontrollers that read the controls, count the coins and answer a check at power on.
`common/namco_io.rs` does what each mode does, once a frame. Libble Rabble's two sticks are on two of
them; the second stick is the right stick or the four face buttons.

## Thunder Ceptor

Two backgrounds meet at a column that their scrolls give. Over them lie eight layers, each of the
C45 road's lines of two priorities and the sprites of one. The road is a map of 64x512 tiles; each
line of the picture shows one row of it, at its own place and size. A sprite colour can cut a hole:
what was there before the layer's sprites shows through it.

The stick and the pedal go through an ADC0809. The pedal is R2, or X pressed fully.
