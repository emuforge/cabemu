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
| `retofinv` | Taito: Return of the Invaders | 2x Z80 at 3.072 MHz, MC68705P5 | Z80, 2x SN76489A |
| `gladiatr` | Allumer: Gladiator, Ping-Pong King | Z80 at 6 MHz | Z80 at 3 MHz, YM2203, MC6809, MSM5205, 3x 8741, 8742 |
| `gsword` | Allumer: Great Swordsman | Z80 at 3 MHz | 2x Z80, 2x AY-3-8910, MSM5205, 3x 8041 |
| `halleys` | Taito: Halley's Comet, Ben Bero Beh | MC6809E, MB15511 and MB15512 blitter | Z80, 3x YM2149 |
| `exzisus` | Taito: Exzisus | 3x Z80 at 6 MHz | Z80 at 4 MHz, YM2151 |
| `nycaptor` | Taito: N.Y. Captor | 2x Z80 at 4 MHz, MC68705P5 | Z80, 2x AY-3-8910, MSM5232, DAC |
| `lsasquad` | Taito: Land Sea Air Squad, Daikaiju no Gyakushu | Z80 at 6 MHz, MC68705P5 | Z80, YM2203, YM2149 |
| `buggychl` | Taito: Buggy Challenge | Z80 at 6 MHz, MC68705P5 | Z80, 2x YM2149, MSM5232 |
| `40love` | Taito: Forty-Love, Field Day | Z80 at 4 MHz, MC68705P5 | Z80, YM2149, MSM5232, DAC |
| `msisaac` | Taito: Metal Soldier Isaac II | Z80 at 4 MHz | Z80, 2x AY-3-8910, MSM5232 |
| `pitnrun` | Taito: Pit & Run | Z80 at 3.072 MHz, MC68705P5 | Z80 at 2.5 MHz, 2x AY-3-8910 |
| `jollyjgr` | Taito: Jolly Jogger | Z80 at 3 MHz | AY-3-8910 |
| `bankp` | Sanritsu: Bank Panic, Combat Hawk | Z80 at 2.578 MHz | 3x SN76489A |
| `appoooh` | Sanritsu: Appoooh, Robo Wres 2001 | Z80 at 3.072 MHz | 3x SN76489A, MSM5205 |
| `suprloco` | Sega: Super Locomotive | Z80 at 4 MHz | Z80, 2x SN76489A |
| `shangkid` | Taiyo: Shanghai Kid, Chinese Hero | 2x Z80 at 3.072 MHz | Z80, AY-3-8910, DAC |
| `dynamski` | Taiyo: Dynamic Ski | Z80 at 3 MHz | AY-3-8910 |
| `suna8` | SunA: Hard Head, Hard Head 2, Spark Man, Star Fighter, Brick Zone | Z80 at 6 MHz | 1 or 2 Z80s, YM3812, AY-3-8910, samples or 4 DACs |
| `sauro` | Tecfri: Sauro, Tricky Doc | Z80 at 5 MHz | Z80, YM3812, SP0256 |
| `flower` | Clarue: Flower | 2x Z80 at 4.608 MHz | Z80, 8 voices of samples |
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

## UPI-41s between two Z80s

Gladiator and Great Swordsman have Intel 8041s and their kin (`forge-mcs48`) as slaves of their Z80s.
Two of them are wired to each other: the low bit of port 1 goes to the same pin of the other and the
next bit to its `T1`, and a clock of 12 MHz over 2,048 times the bits on `T0`. `common/upi.rs` runs
such a pair one instruction at a time, and only when a Z80 reaches one of them or a frame ends.

The programs of Gladiator's two chips for the controls were read badly; their first byte is put
right, as in MAME. Ping-Pong King's chips were never read, so what they answer is written out.

## Speech a nibble at a time

A processor hands the MSM5205 each sample with its strobe in the same byte: bit 4, at whose fall the
chip takes the nibble. The chip's own clock does not matter then.

## Halley's Comet

A blitter draws each object into one of six layers of 256x256 dots as its registers are written. An
object has two sources of two bits a dot. The odd one of two objects is copied over the even one, which
erases it the next time. The front layer keeps a mark with each solid dot, and an object that meets
one is on a list that the program reads when it looks for hits: how it does that on the board is not
known, so the read is told by where the program is.

## Exzisus

Three Z80s hand flags to each other in the cycles after the vertical blank, so they take turns of a
hundred cycles.

## Buggy Challenge

The wheel is a counter, and the program takes 8 steps of it each way. The stick's place is the
wheel's place.

## Pit & Run

Besides its latches, the 68705 puts an address together and reads and writes the Z80's memory. The engines, skids and crashes are analog circuits, which are not emulated.

## The AY-3-8910's levels

They are measured ones (Peter Sovietov's table), not the even steps of 3 dB that its manual draws.

## Encrypted programs

Robo Wres 2001 and Super Locomotive have Sega's Z80s that see an opcode and data differently
(`cab-sega16`'s `crypt315`). SunA's boards swap two address lines in some 4 KiB of the program and data
lines by the address, again apart for opcodes (`suna8/decrypt.rs`). Brick Zone's protection also
changes how colours are kept, which bits of a sound command are swapped, whether the work RAM takes
writes and whether opcodes come as data does, all through two registers.

## Super Locomotive

An 8255 hands commands to the sound Z80 with a handshake: its output that says the buffer is full is
that Z80's NMI.

## Shanghai Kid and Chinese Hero

The two main Z80s share all their RAM and call each other with NMIs. A port of the AY-3-8910 calls the
third Z80, and the other one tells it the sample. Objects have eight sizes each way.

## SunA's pictures

There is only one kind of object: blocks of tiles from a table of columns in RAM, two or four columns
wide and up to the picture's height. A run of columns that follow each other is the background. Hard
Head has lines of text among them, which hide what comes later in the list.

## Sauro

The SP0256's speech is not emulated; its requests for the next sound are there, a tenth of a second
after each.

## Flower

Eight voices play from a ROM of samples, and another ROM looks up each sample's loudness. The two main
Z80s run an instruction or two in turn.

## An event that falls on a cycle

MAME counts time in attoseconds and drops the rest of a cycle's length and of a frame's. When a frame's
end or a timer falls exactly on a cycle, whichever of the two loses more decides whether the
instruction that ends there sees it. `Grid::at` and the boards' timers follow the same rule
(Dynamic Ski at 3 MHz and 60 Hz sees its blank a cycle later than a board at 4 MHz would).

## Where these boards still part from MAME

- Ben Bero Beh: an interrupt one instruction apart at frame 89, not explained.
- Land Sea Air Squad, Daikaiju no Gyakushu: waits for the 68705 end a poll apart.
- N.Y. Captor: from frame 59, where two Z80s and the 68705 share RAM and MAME's slices differ.
- Shanghai Kid, Chinese Hero: the two main Z80s share all their RAM; MAME's 600 turns a second do
  not bring them closer.
- Kick and Run, Libble Rabble, Toypop, Forty-Love, The FairyLand Story: races between processors
  or random numbers, from block 1.
