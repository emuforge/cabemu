# More 1990s boards

The boards of `crates/cab-nineties/`.

| Driver | Board | Games |
|---|---|---|
| `btoads` | Rare | Battletoads |
| `fuukifg2` | Fuuki FG-1C (FG-2) | Susume! Mile Smile / Go Go! Mile Smile, Gyakuten!! Puzzle Bancho |
| `fuukifg3` | Fuuki FG-3J | Asura Blade, Asura Buster |
| `rungun` | Konami GX247 | Run and Gun, on one monitor and on two |
| `prmrsocr` | Konami GX101 | Premier Soccer |
| `mcatadv` | Wintechno | Magical Cat Adventure, Nostradamus |
| `exterm` | Premier Technology | Exterminator |
| `slapshot` | Taito | Slap Shot, Operation Wolf 3 |
| `gunbustr` | Taito | Gunbuster |
| `unico` | Unico | Burglar X, Zero Point |
| `drgnmst` | Unico | Dragon Master, Master's Fury |
| `silkroad` | Unico | The Legend of Silkroad |
| `suna16` | SunA | Back Street Soccer, Ultra Balloon, Best of Best |
| `shangha3` | Sun Electronics | Shanghai III, Hebereke no Popoon, Blocken |
| `cbasebal` | Capcom | Capcom Baseball |
| `battlera` | Data East | Battle Rangers |
| `gcpinbal` | Excellent System ES-9209B | Grand Cross, Power Flipper |
| `aquarium` | Excellent System ES-9206 | Aquarium |
| `jchan` | Kaneko | Jackie Chan, Jackie Chan in Fists of Fire |
| `playmark` | Playmark | Hard Times, World Beach Volley |
| `sslam` | Playmark | Super Slam |
| `silvmil` | Para | Silver Millennium |
| `stlforce` | Electronic Devices | Steel Force, Twin Brats |
| `policetr` | P&P Marketing | Police Trainer, Sharpshooter |

A frame starts at vertical blank, with its interrupt, and its picture is drawn at its end
(`cab_board::frame`). The sound processors run behind the main one and catch up when it looks.

## Battletoads

A TMS34020 at 32 MHz does everything but the sound. A cycle of its instructions is 125 ns.

| Address (bits) | What |
|---|---|
| `00000000` | 512 KiB of work RAM |
| `20000000` | controls and switches; writing, the sprites' steps and shape, the display, the scroll, a TLC34076 and the latches |
| `60000000` | 8 KiB kept by a battery |
| `A0000000`, `A4000000` | the sprite page that is shown, and the one that is drawn in |
| `A8000000` | the sprites' own RAM |
| `B0000000`, `B4000000` | the two backgrounds, two pixels a word |
| `FC000000` | program and pictures |

**Sprites** are drawn by the video RAM's shift registers. With `DPYCTL.SRT` set, a pixel instruction moves a
whole row: one 32-bit `PIXT` from `A8...` loads a row of the sprite, one from `A4...` names the row of the page,
and one to `AC...` sends the pixels through the board's scaler, 16 colours, mirrored, shrunk or as a shadow.
The page that has been shown is cleared the same way, a row at each write, from a quarter of a row
that the program clears first.

**The picture** has the two backgrounds and the sprites in one of four orders. In three of them a sprite's
pens below `80` are in front of everything, and in two the first background's pens from `80` on come
before the sprites. A sprite's pixel is two wide.

**Sound** is a Z80 at 6 MHz with a BSMT2000 in its mode of 12 voices (`cab_board::bsmt`). The two processors
hand each other bytes through latches that each side polls, so they run in turns of 4 microseconds. MAME
lets one wait up to 50 for the other: sending the 5 KiB of a sound bank takes it three frames
longer. With `--mame-slice 5` both show the same pictures.

The cabinet takes three players. The board's switch for the third is on here, as MAME's is off.

## Fuuki

Both boards have the FI-002K, with two layers of 16x16 tiles and one of 8x8 that has two buffers, and the
FI-003K's sprites of up to 16 by 16 tiles, which shrink to half their size. A register gives the order of the
layers, and each sprite's priority says how many of them it goes behind. A hidden sprite still hides
those behind it.

The processor has three interrupts a frame: at vertical blank (3), eight lines later (1), and at the
end of a line of its choice (5), in which the games change the scroll registers and choose the next line. The
layers are drawn up to that line as the registers are when the interrupt comes.

**FG-3** has a 68EC020 at 20 MHz, sprites that are shown two frames late together with their banks of tiles, and
a Z80 with a YMF278B that shares 16 bytes of RAM with it. Asura Buster takes its random numbers from a counter
in its waiting loop and Asura Blade from one that each raster interrupt raises, so they follow the cycles
of every instruction. MAME's 68020 has its own times, and the two part at the first random number; with the
same number written into both in each frame Asura Buster plays the same fight in both.

**FG-2** has a 68000 at 16 MHz and a Z80 with a YM2203, a YM3812 and an MSM6295. Mile Smile's factory setting
for the language is Japanese; it starts in English here.

The picture is not turned over for a cocktail table.

## Run and Gun

A 68000 at 16 MHz, a K055673 with 256 sprites of 16 colours, a K053936 that turns and zooms the court, a text
plane of 64x32 tiles that does not scroll, and the sound board of a Z80 at 8 MHz with two K054539 and a
K054321 (`konami_pcm.rs`). The first K054539's timer gives the Z80 its beat.

For four players the board drives two monitors. It has colours, sprites, map and text twice, draws them in turn,
and a box behind it gives each monitor every other frame. The set `rungund` is the same program with two
monitors chosen, which stand side by side in the picture here: players 1 and 2 on the left one, 3 and 4 on the
right one.

The interrupt line stays low until the program switches the interrupt off, and the sprites are copied to
the K055673 at each vertical blank, so they are a frame behind the court.

## Premier Soccer

A 68000 at 16 MHz, a K052109 with three layers of 8x8 tiles, a K053245 for the sprites, a K053936 that turns
the field's map of 512x256 tiles of 16x16, and a K053251 that orders them all. The sound board is Run and Gun's
with one K054539.

- The K052109 raises interrupt 5 at vertical blank.
- The K052109 sits at 200000 without its address line 12.
- The K053245 has no address lines 1, 5 and 6: it sees an eighth of the 16 KiB at 104000, and the rest is plain
  memory.
- The low byte of 122000 chooses the sprites' half of the ROMs (bit 6), lets the program read the tiles' ROMs
  (bit 4), and chooses between the field's tiles and its map for the self test (bit 7). The high byte is the
  EEPROM's.
- The field is in front of each layer whose priority in the K053251 is 30 or more.

## Magical Cat Adventure and Nostradamus

A 68000 at 16 MHz, two 038 tilemap chips with 16x16 tiles, sprites of up to 240x240 pixels, and a Z80 at 4 MHz
with a YM2610 on one speaker.

- Each tile and each sprite has a priority of 0 to 3. Of two tiles with the same one the second chip's is in
  front, and a sprite is in front of tiles with a lower one.
- The last sprite in the list is in front, and hides the sprites behind it even where a tile hides it.
- The sprites and the register that chooses their page are copied at vertical blank.
- A line's RAM holds its scroll in the first word and the row it shows in the second.
- Magical Cat Adventure writes a text into RAM when it does not find it there and waits for the watchdog to reset
  the board.

## Exterminator

Two TMS34010 at 40 MHz. The first one runs the game and draws the background, 256 words of 15-bit colour a line.
The second one has no ROM: the first loads its program and its graphics through the host port and starts it with an
NMI. It draws what moves, a byte a pixel, which is in front where it is not 0.

| Address (bits) of the first | What |
|---|---|
| 0000000 | Video RAM, 64K words |
| 0800000 | RAM, 256K words |
| 1000000 | The second one's host port, a register every 100000 |
| 1400000, 1440000 | A player's controls, with how far the joystick was twisted in bits 8 to 13 |
| 1480000 | Switches |
| 1500000 | Bits 0 and 1 clear the twist, bit 13 resets the second processor |
| 1580000 | Sound command |
| 1800000 | Palette, 2K words |
| 2800000 | NVRAM |
| 3000000 | ROM |

The graphics go through the host port with a `PIXBLT` of 8-bit pixels, so the port has to see each word once.

The sound board has a 6502 at 2 MHz for a DAC whose volume is a second DAC, and one for a YM2151 and two
AY-3-8913. All of it is on one speaker.

The joystick twists to aim, which the right stick does here; buttons 3 and 4 do it too.

## Slap Shot and Operation Wolf 3

A 68000 at 16 MHz with the F2 System's sprite lists, here in 64 colours a tile, a TC0480SCP, a TC0360PRI and the
usual Z80 with a YM2610B behind a TC0140SYT. Interrupt 5 comes at vertical blank and interrupt 6 199,500 cycles
later. There are no switches: the settings are in the battery RAM of an MK48T08 clock, whose clock stands still
here.

Operation Wolf 3 writes its settings when that RAM is blank, stops, and runs from the next time it is switched
on, so the board is switched off and on once by itself, 400 frames after a first start. Its guns go through an
ADC0808, whose interrupt 3 holds until the result is read. The program counts a step of the converter as two
pixels, so a gun covers 160 steps across and 112 down. The test mode's "gun pos set" keeps what the
guns gave at two crosses, which is 0 in a blank RAM and sends every shot to a corner; the first start
puts in the values that fit the aim here.

## Gunbuster

A 68EC020 at 16 MHz, a TC0480SCP, and the F3 System's sound board, which is never held in reset. A sprite is
32x32 or 64x64 pixels from a table of 16x16 tiles in ROM, and is drawn at any size from 1 to 128. The cabinet
shows its monitor in a mirror, so the picture is turned over from left to right here. The guns' ADC0809 raises
interrupt 5. The shared RAM at c00000 goes to a second cabinet, which is not connected.

The left stick walks and the right one aims.

## Unico

**Burglar X and Zero Point**: a 68000 at 16 MHz, three maps of 64x64 tiles of 16x16 in 256 colours, and sprites
of 1 to 16 tiles across, each with one of four places among the maps. A YM3812 and an MSM6295 make the sound. Zero
Point's inputs and switches are the other way round, and its guns are read across and down a byte each. The
program takes a gun whose readings do not change at all for one that is not there, so the lowest bit changes
each frame. The tiles' ROMs hold every bit the other way round.

**Dragon Master and Master's Fury**: a 68000 at 12 MHz, maps of 8x8, 16x16 and 32x32 tiles in 16 colours, the
16x16 one with a scroll for each line, and sprites of up to 16x16 tiles, which are in front of the maps and copied
at vertical blank. A register orders the maps; what its bits mean is not known, only the values that the two
games write. Dragon Master's sound is a PIC16C55, whose program the set has as Intel HEX text, with two MSM6295;
Master's Fury has a YM2151 and an MSM6295 on the 68000's bus. Interrupt 2 comes once a frame, at vertical blank;
MAME sometimes takes its held line twice in a frame, which puts its Dragon Master a frame ahead.

**The Legend of Silkroad**: a 68EC020 at 16 MHz, three maps of 16x16 tiles in 64 colours, sprites as wide as 16
tiles, a YM2151 and two MSM6295.

## SunA

A 68000 draws nothing but sprites, which are made of 8x8 tiles from a page in their RAM. A Z80 plays the music on
a YM2151 (Best of Best: a YM3526 and an AY-3-8910), and one or two more Z80 without RAM send samples from their ROM
to DACs of 4 bits. Back Street Soccer and Best of Best raise interrupt 1 at vertical blank and interrupt 2 at the
top of the screen. Best of Best has two sprite chips, and its picture runs at 59.1734 Hz.

## Sun Electronics

A 68000 at 16 MHz and a GA9201 blitter, which draws a list in RAM into a picture of 512x263 pens that it never
clears. An entry is a tile, zoomed and repeated across, or a window onto a map of 16x16 or 8x8 tiles in RAM.
A tile of one entry that is zoomed down to nothing fills its rectangle with one pixel of the tile. In Shanghai
III pen 14 is a shadow, which moves the pen under it to a darker copy of the palette; there a YM2149 and an
MSM6295 sit on the 68000's bus, and a protection port counts through 0, 1, 3, 7, f, e, c, 8. Hebereke no Popoon
and Blocken have a Z80 with a YM3438, whose timers raise its NMI, and an MSM6295 whose bank the 68000 chooses;
their 68000 can read the blitter's ROM, and an input bit is low in vertical blank.

## Capcom Baseball

A Z80 at 6 MHz whose program is Kabuki-encrypted with Pang's key (`cab_capcom`'s decoder), a map of 64x32
tiles of 16x16, a text layer of 8x8 tiles, sprites, a YM2413 and an MSM6295. The bank register also chooses what
c000 shows: the map, the palette or the text. A 93C46 keeps the settings.

## Battle Rangers

The PC Engine's video on an arcade board: a HuC6280 at 7.16 MHz with a HuC6270 of 64K words of VRAM and a
HuC6260 (`forge-huc6270`), whose colour table the program also writes directly at 1e1000. A second HuC6280
plays the music on its own PSG, with a YM2203 and an MSM5205 at 8 kHz, which interrupts it every second nibble.
The inputs are five ports behind the CPU's own, chosen by the bits it writes there. The picture is the 256 dots
that the VDC shows, without the border that MAME draws on the left.

## Excellent System

Both boards have a 68000 at 16 MHz, palettes of 2,048 colours of 5 bits, and the same sprite chip: 512 chains of
up to eight 16x16 tiles in a byte-wide RAM, copied at vertical blank and drawn from the last, behind a map's
pixels by a mask of their marks as MAME's priority bitmap has them.

**ES-9209B** (Grand Cross, Power Flipper): two maps of 32x32 tiles of 16x16, the first opaque, and one of 64x64
tiles of 8x8. Interrupt 1 comes at vertical blank and interrupt 4 at each line from 16 to 239, where the games
change the scroll, so each line is drawn with the scroll it ends with. An ES8712 counts through its ROM and gives
an MSM6585 a nibble at 16 kHz; it raises interrupt 3 when a sample ends, until the 68000 resets it. A latch
chooses the banks of the ES8712's and the MSM6295's ROMs and of the maps' tiles. The flippers on each side are
one button: buttons 1 and 2 are the left and right flippers, 3 and 4 the items, 5 and 6 the tilts.

**ES-9206** (Aquarium): two maps of 16x16 tiles in 32 colours, whose fifth bit is in ROMs of its own, and a text
map of 8x8. Each map's tiles are in front of the sprites or behind them, by a bit of each tile. A Z80 at 5.33 MHz
has a YM2151 and an MSM6295 whose data lines are reversed; a command from the 68000 raises its NMI and stays
until the Z80 acknowledges it, which the 68000 can read.

## Jackie Chan

Two 68000 at 16 MHz share 16 KiB; a word at its end interrupts the sub CPU (level 4) and one at its start the main
CPU (level 3). The main CPU has the Toybox MCU, the palette of 32,768 colours, the inputs and the first sprite
chip; the sub CPU has the VIEW2, the second sprite chip and the YMZ280B. Both CPUs run a line at a time. The two
RLE sprite chips (`cab_shmup16`'s) draw the sprite RAM of the frame before into bitmaps of their own, whose pixels
go over the maps by their priority against the maps' and, between the chips, the higher one first. A switch
chooses where buttons 3 and 4 are read; with its default, button 4 of each player is in the fourth input port.
MAME's script token for button 4 presses the field of the other layout, so a scripted press reaches only cabemu.

## Playmark

A 68000 at 12 MHz with one interrupt at vertical blank (6 on Hard Times, 2 on World Beach Volley), a back map
that is opaque, a front one and a text map, and sprites of 16x16 tiles drawn from the end of their list, each in
front of the maps or behind the front one. A PIC16C57 at 12 MHz (3 million instructions a second) takes the
68000's commands through a latch whose flag it reads on port C, and drives an MSM6295 through port B; port A
(and on Hard Times also port C) chooses which 128 KiB of the samples the upper half of the chip's space shows.
Hard Times' tiles are 4 bits a pixel, its front map four pages of 32x32 tiles side by side. World Beach Volley's
are 6 bits (the sprites 5), its front map can scroll each line, its coins are high when pressed, and a 93C46
keeps its settings: it comes zeroed, and the program waits for the chip to be busy after each write. Its palette
cannot be read, nor the RAM between its maps.

**Super Slam**: a 68000 at 12 MHz whose program shows every MiB of its space under the RAM at 400 and f00000,
three maps and sprites of one or four 8x8 tiles. Words at 458 and 45a read back the last number written there times
0xB1. The 87C751 that plays the MSM6295 is protected and not dumped; as in MAME, each command plays the sample of
a table on a free voice, or starts a piece of music whose samples a sequencer at 250 Hz plays in turn from a
second table. Past a scroll of 0x8C8 the middle map is cut at the right instead of wrapping.

## Para

**Silver Millennium**: a 68000 at 12 MHz with interrupt 6 at vertical blank, two maps of 64x32 tiles of 16x16
whose codes come from four of 32 banks of 1,024 that registers choose, and Data East's sprite chip as its bootlegs
have it: no rounding of a column's first code, and offsets of 5 and 7. A Z80 at 4.096 MHz polls the command latch
and plays a YM2151 and an MSM6295 at 1.024 MHz. Each tile ROM holds four parts that lie apart in the tiles' space.

## Electronic Devices

**Steel Force and Twin Brats**: a 68000 at 15 MHz (Twin Brats 14.7456 MHz) with interrupt 4 at vertical blank,
three maps of 64x16 tiles of 16x16 laid out by columns that can each scroll every line, a text map of 8x8 tiles,
and sprites in columns of up to 16 tiles behind the maps above their priority. Every second write to the sprite
register is a command: 0 clears the sprites on the screen, 0xD keeps them, and the rest copy them from their RAM.
A 93C46 keeps the settings and comes with the set's contents; Twin Brats banks the upper half of its MSM6295's
samples.

## P&P Marketing

**Police Trainer and Sharpshooter**: an R3041 at 24 MHz, wired big-endian (`forge-r3000` turns the byte lanes of
its unaligned loads and stores for it), with 128 KiB of RAM. IRQ4 comes as vertical blank begins and IRQ5 as it
ends; the program clears each through the video registers. The blitter copies rectangles of a ROM picture 4,096
pixels wide, stepped in 16.16, into a picture of 512x256, or fills them with one pixel, following a chain of
entries in RAM that a write starts; the program can also read a pixel of the ROM and write one of the picture.
A Bt481 holds 256 colours, written as three bytes in turn, and a mask on the pixels. Each gun's reading is its
column plus 0x50 and its line plus 0x17. A 93C66 of 256 words keeps the settings. The BSMT2000 runs in its mode
of 11 voices; the program also reads its samples, from a bank and an offset of its own. Sharpshooter and the
last Police Trainer sets have the same parts at other addresses.
