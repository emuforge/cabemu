# Gaelco and ESD 16-bit

The boards of `crates/cab-gaelco/`: the 68000 games of the Spanish maker Gaelco from 1990 to 1999,
ABM's copies of one of its boards, and those of the Korean maker ESD from 1998 to 2002.

| Driver | Boards | Games |
|---|---|---|
| `gaelco_type1` | REF.901112, REF.922804, REF.930217, REF.931021, REF.940411, REF.940531 | Big Karnak, Squash, Thunder Hoop, Biomechanical Toy, Maniac Square (prototype), Last KM, World Rally, Glass, TH Strikes Back, Target Hits |
| `gaelco2` | REF.940411, REF.950510, REF.950906, REF.960419, REF.980921 (GAE1, CG-1V) | Alligator Hunt, Touch & Go, World Rally 2, Snow Board Championship, Maniac Square, Bang! |
| `gaelco_xorworld` | Gaelco's first 68000 board | Xor World |
| `gaelco_abm` | ABM | Blomby Car, Water Balls |
| `esd16` | ESD 11-09-98, 05-28-99, 06-10-1999, 08-26-1999 and later, Z Soft | Multi Champ, Multi Champ Deluxe, Head Panic, Deluxe 5, Tang Tang, SWAT Police, Jumping Pop, Fantasy Story |

## Time

A frame starts at vertical blank, with the interrupt that most of the boards raise there, and its
picture is drawn at its end. Refresh rates are fractions (57.42 Hz on REF.922804), so a frame is seldom
a whole number of cycles. Thunder Hoop and Squash count instructions between two interrupts and
damage their own memory later in the game when the count is not the board's. `FrameClock`
places the interrupt in the cycle in which the period ends, on the same grid of attoseconds as
MAME, and the 68000 runs instruction for instruction as it does there.

## First video hardware (`type1`)

Two TPC1020 gate arrays draw two layers of 16x16 tiles (32x32 or 64x32 tiles) and 511 sprites of 16x16
or 8x8 pixels, four bits deep. The layers' words, scroll registers, colours and sprites are in the
68000's space:

| Address | What |
|---|---|
| `000000` | program |
| `100000` | both layers' tiles, two words each |
| `108000` | scroll: y and x of layer 0, y and x of layer 1 (Target Hits reads its guns here) |
| `10800C` | interrupt acknowledge, on the boards without a DS5002FP |
| `200000` | colours: `xBGR_555`, or `xBRG_444` on World Rally |
| `440000` | sprites |
| `700000` | switches, controls, a 74LS259, the sound latch or the MSM6295 and its bank |
| top | work RAM |

**Priorities.** A tile has one of four priorities, and on most boards its pens 1 to 7 and 8 to 15 are drawn
at different places in the order. A sprite has a priority of its own that says which of these it
goes behind. `type1_video.rs` gives each layer pixel its place in the order and the marks a sprite is
tested against in one word, so two layers are put together with a maximum and an OR.

**Encrypted video RAM.** Squash, Thunder Hoop and World Rally write scrambled words, which the board's logic
stores in the clear (`crypt.rs`, with two keys a board). The second word of a 32-bit write depends on
the first. The logic can only tell such a pair by its bus cycles, which follow each other with no
fetch between, so the port does the same where MAME compares program counters. The order of the two words
counts too: the 68000 writes the low word first after it has read the same address (`ADDQ.L`,
`CLR.L`), and Squash takes its random numbers from video RAM written that way.

**World Rally** has sprites that darken or brighten what is below them, with the palettes 1 to 7 of its
eight. The rule for its sprites' priority is not known: MAME's, by tile number, is used.

**Glass** has a blitter that shows one of 16 pictures behind the layers, chosen by five bits written one
after another.

**Sound** is an MSM6295 at 1 MHz whose top 64 KiB are banked. Big Karnak has a 68B09E at 2 MHz with a YM3812
and an MSM6295 instead, told what to play through a latch that raises its fast interrupt.

## The DS5002FP

From World Rally on, a sealed box holds a Dallas DS5002FP, an 8051 whose program lies in a
battery-backed 32 KiB RAM that the chip encrypts. It does a part of the game's work (collisions,
scores, the high score table) in RAM that it shares with the 68000. The program is a file of
each game's set, in the clear, and `forge-mcs51` runs it: `mcu.rs` is the wiring.

- `MCON` splits the RAM at the partition address: the program is below, and `MOVX` reaches the RAM
  above it. Every other `MOVX` goes out on the expanded bus, where the boards have the 68000's work RAM:
  the whole bus on World Rally and Glass, `8000` to `FFFF` on the others. Each game's `MCON` is what its
  battery kept.
- The chip runs on the 68000's clock by 12. It is run ahead up to each access to the shared RAM, and
  the 68000 up to the same cycle, so neither sees the other too early or too late and the 68000 is
  not cut into slices.
- What its battery keeps, the RAM and the 128 bytes of scratch RAM, is the game's save. The save file
  holds the difference from the set's program, so it has none of the program in it.

Gaelco also sold Alligator Hunt, Touch & Go and Maniac Square without the chip; those sets run without it.

## GAE1 and CG-1V (`gaelco2`)

Gaelco's own chip draws two layers of 64x32 tiles, with one scroll value a line when asked, and sprites of
up to 16x16 tiles, all 16x16 pixels and five bits deep. A sprite's tiles are listed elsewhere in video RAM,
each with an offset to the sprite's palette. Sprites with the last palette are shadows (pens 1 to 7) or highlights
(8 to 15). The sprites come from video RAM as it was at vertical blank, a frame behind the layers.

The same chip plays seven channels of 8-bit samples at 7,812.5 Hz (`gae1.rs`). A channel has two
chunks that follow each other, each with its volumes, its ROM bank, the page it ends at and its length, and
plays from the highest address down.

**Two monitors.** World Rally 2 and Touch & Go can drive two cabinets side by side: each monitor has one
layer, half of the colours and the sprites marked for it, and one side of the sound. A DIP switch
tells the game. The factory's setting is two monitors; cabemu starts with one, and shows both
pictures side by side when the switches are set for two (World Rally 2: bank A `FD`; Touch & Go: bank A
`CF`).

**Snow Board Championship** has a protection that answers with a scramble of the last 32 bits written to it.
It, Bang! and a Maniac Square made for its board keep their settings in a 93C66.

**Bang!** asks for its guns' positions with a write, and gets an interrupt every 64 lines until the next
vertical blank.

## Controls

World Rally, World Rally 2 and Blomby Car are played with joysticks or wheels, by their DIP switches; the
factory's setting is joysticks, and the game then changes gear by itself. With the switches at a
potentiometer wheel (World Rally: bank A `D7`; World Rally 2: bank A `C5`; Blomby Car: bank A `D7`) the stick
steers in proportion and R1 and L1 move the gear lever. The wheel is read through a serial converter that
the 74LS259 clocks. Gas is A or R2 in both.

Last KM has a pedal, pressed again and again (A, X or R2), and two buttons for the gears (R1 or B, and L1),
either of which starts a race, as Start does.

Target Hits and Bang! use the light-gun layout. Their aim was set so that Target Hits's bullet holes lie
under the sight.

## Xor World

One layer of 8x8 tiles, 32 sprites, colours from three PROMs, a SAA1099 (`forge-saa1099`) and a 93C46. The
interrupts follow MAME, as the board's timer is not known: level 2 at vertical blank and level 6 three times a
frame. The game also looks for something on its board that nobody has described, and puts wrong
characters on the screen from level 5 on when it does not find it. As in MAME, the routine that looks at the
marks of that check is replaced with one that clears them.

## ABM

World Rally's pictures with the parts moved about in the 68000's space, no encryption and no
DS5002FP. Two pairs of data lines are crossed on one Blomby Car set. One input line has to change between two
reads; what drives it is not known.

## ESD

A 68000 at 16 MHz, two layers of 8x8 or 16x16 tiles with 8 bits a pixel, and a copy of Data East's
sprite chip with five bits a pixel (four on Jumping Pop). The boards differ in where the parts lie
(`Map` in `esd16.rs`), in DIP switches or a 93C46 with factory settings, and in where the later ones
place their sprites. Head Panic, Deluxe 5 and Tang Tang write single tiles through two registers that hold
the column and row.

The sound board is a Z80 at 4 MHz (3.5 MHz for Jumping Pop) with a YM3812 and an MSM6295, paced by 1,920
NMIs a second. Some sound commands follow each other sooner than the Z80 takes them. The 68000 waits
50 us at each, as in MAME; what makes it wait on the board is not known.

Fantasy Story's sound comes from a PIC16F84A that has not been dumped, so it is silent. The cocktail
flip of the picture is not emulated.

## Where MAME differs

- MAME's palette devices start with a rainbow of colours. Palette RAM here starts at 0, so what some games show while they test
  their RAM is black.
- A comparison reads MAME's colours one frame after its pixels, so fades and colour cycling look a
  frame apart in `reference sweep`; the RAM is in step.
- MAME makes 7,575 samples a second for an MSM6295 at 1 MHz, a whole number; here it is 1,000,000 / 132. A
  voice that ends between two reads of the status register can be seen a moment apart.
- MAME lets the DS5002FP's `MOVX` reach the shared RAM as the instruction starts. Here the 68000 first
  finishes the instruction it is in.
- MAME's World Rally sprites leave out the last column and line of the picture.
- MAME lets through mirror images above half of a sample chip's rate (3.8 kHz for an MSM6295 at 1 MHz),
  which cabemu's mixer filters out. Below it the sounds are as loud in every octave.
