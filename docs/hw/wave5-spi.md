# Seibu SPI

The boards of `crates/cab-spi/`: Seibu Kaihatsu's SPI system, a 386 with game cartridges, and the
single boards that Seibu made from it. The map, the registers and the ciphers are those of MAME
0.289's `seibu/seibuspi.cpp`, `seibuspi_v.cpp`, `seibuspi_m.cpp` and `seibu_helper.cpp`
(`BSD-3-Clause`); the chips are forge's, written from their makers' documents.

| Driver | Board | Processor | Sound | Sprite chip | Keeps settings in |
|---|---|---|---|---|---|
| `seibu_spi` | SXX2C main board with a cartridge | Intel 386DX, 25 MHz | Z80 (7.159 MHz), YMF271 (16.9344 MHz), stereo | SEI252, RISE10 or RISE11, by the cartridge | DS2404 clock with battery RAM |
| `seibu_spi_single` | SXX2E | the same | the same, one channel | SEI252 | DS2404 |
| `seibu_spi_single` | SXX2F | the same | the same, one channel | RISE10 | 93C46 |
| `seibu_spi_single` | SXX2G | 28.636 MHz | Z80 at 4.9152 MHz, YMF271 at 16.384 MHz (42,667 samples a second) | RISE11 | 93C46 |
| `seibu_spi_single` | SYS386I | 386DX, 40 MHz | two OKI MSM6295 that the 386 plays | RISE10 or RISE11 | 93C46 |

A set's regions tell its board: `oki1` is a SYS386I, `audiocpu` a single board, and neither a
cartridge. The size of the sprite ROMs tells the sprite chip.

## Memory map of the 386

| Address | What is there |
|---|---|
| `0000_0000..0003_FFFF` | 256 KiB of RAM, with the registers over part of its first 2 KiB |
| `0000_0400..043F` | the CRTC: scrolls, layer enable, line scroll (bit 15 of `41A`) |
| `0000_0480`, `0484`, `0490`, `0494` | tilemap DMA, palette DMA, the DMA's length and address |
| `0000_050E` (SEI252), `0562` (RISE) | sprite DMA |
| `0000_0604`, `060C` | players' switches; service, start and the EEPROM's output |
| `0000_0680`, `0684`, `0688`, `068C` | the FIFO to and from the Z80 (a single board has the coins here), its flags, the Z80's program a byte at a time, and the Z80's reset |
| `0000_068E` | the layers' tile banks; on boards with a 93C46 its three lines too |
| `0000_06D0..06DF` | the DS2404 |
| `0020_0000..003F_FFFF`, mirrored at `FFE0_0000` | 2 MiB of program |
| `00A0_0000..013F_FFFF` | the cartridge's sample chips |
| `0120_0000`, `0120_0004` | the two MSM6295 of a SYS386I |

The vertical blank is the only interrupt, with vector 20h. A frame is 448 by 296 dots of
28.636363 MHz / 4, which is 53.99 a second; 320 by 240 dots of it are seen.

## The 386

`forge-i386` has the programs' side of the 80386: real and protected mode with segments, interrupt
gates and privilege checks, every instruction with its flags, and the clocks of Intel's
*80386 Programmer's Reference Manual*. Paging, task switches, virtual 8086 mode and the 387 are
not in it, and no program here uses them.

Its clocks are the manual's: a branch that is taken costs the parts of the instruction at its
target ("m"), and a multiplication ends early at the multiplier's highest bit. MAME 0.289 charges
neither, so a game whose loading or main loop spans several frames can be a frame ahead or behind
MAME's. Where a game stirs its random numbers while it waits, what it draws by chance differs from
then on. With both effects taken out, RAM is the same again.

Two things make it quick, and neither changes what a frame does: instructions in ROM are decoded
once, and a loop that only reads RAM until an interrupt changes it is skipped to the end of its
time slice. `cabemu-dev run --cpu plain` runs every turn of such loops.

## Video

`video.rs` draws three scrolling layers of 16x16 tiles and 512 sprites of up to 8 by 8 tiles, all of
6 bits a pixel, and a text layer of 8x8 characters of 5 bits. Maps, palette and sprites reach the chips only by DMA. With line scroll on, each layer has
a word of scroll a line, and the maps lie further apart in RAM.

Tile and text ROMs are encrypted by address, sprites by a cipher that the sprite chip undoes with
keys the program sends it. `graphics.rs` has the keys as tables and decrypts once, at load.

**Blending.** Some groups of 16 pens mix half and half with what is behind them. Which ones do is
not read from a register that anyone has found: the list is MAME's, put together by looking at
games, and it may be incomplete.

## Sound

On a cartridge board the 386 sends the Z80's 256 KiB program through `688h` while it holds the Z80
in reset. The two processors then talk through a pair of 512-byte FIFOs. The YMF271's timers interrupt
the Z80 (`RST 10h`).

### The sound flash

The YMF271 of a cartridge board plays from two Intel E28F008SA flash chips of 1 MiB on the main board.
A cartridge has its samples in ROM that only the 386 can read. When the board starts and the flash
does not begin with the cartridge's own four bytes, the program asks for the update, writes the
samples into the flash for some minutes, and needs a restart. Later starts find the flash done.

A cabemu board starts as a main board on which that update has been done (`samples.rs`), with the
jumper JP1 in its normal position, so nobody waits. The flash's contents are:

- the last four bytes of the program (region code and mark), at the start of the first chip;
- each sample chip either as it is, or unpacked. Packed chips hold blocks of byte pairs (Philip
  Gage, *A New Algorithm for Data Compression*, The C Users Journal, February 1994), whose output
  is the difference from one sample to the next.

This is what the programs themselves write. With JP1 moved, and flash that is blank but for the board's
region code in its first byte, the update runs on the emulated board to its "UPDATE COMPLETED", and all
2 MiB are then the same as those made at load, and as MAME's flash files after its update. A
cartridge whose region is not the board's stops with "HARDWARE ERROR". The flash chips answer their
data sheet's commands; programming and erasing take no time.

In MAME the jumper is in the update position and the flash starts blank, so a game first spends minutes
there. `cabemu-dev reference` warms MAME up for 23,000 frames on these sets (`warm.tsv`) before it
compares.

### The YMF271

`forge-ymf271` is written from Yamaha's YMF271-F data sheet. What the sheet leaves open (the exact
attack and decay curves, feedback, modulation depth, LFO depths) was measured on MAME's chip as
a closed box, with registers written and the output recorded; the crate's `README.md` lists it, with
the places where this chip goes its own way. One of them can be heard: a few of Raiden Fighters Jet's
voices use the LFO's deepest tremolo, which is louder than no tremolo at all in MAME (a product
that overflows) and quieter here, about 10 dB apart.

### The SYS386I

Both MSM6295 run at 1.431818 MHz with pin 7 high, and the second's sample ROM has a bank switch at
bit 26 of `68Ch`. How loud the board is was not measured by anyone here: the chips are mixed so that
the games are as loud as on the boards with a YMF271. MAME has them 10 dB louder, which clips.

## Clock and EEPROM

The DS2404 counts 256ths of a second and has 512 bytes of battery RAM, which is the board's NVRAM.
Its clock starts at ten past noon on its first day with each power on and counts emulated time, so
that a run can be repeated. The American Raiden Fighters shows its parental advisory on red in the
first minute of every hour, and on grey-blue in the others. Senkyu and Battle Balls draw their
random numbers from it and keep a coin log by date, so they deal other balls than in MAME, whose
clock is the host's. With MAME's date and clocks the RAM is the same. Where a board has a 93C46, its
contents are the NVRAM, and it shows itself busy for 2 ms after a write, which the programs wait to
see.

## Savestates

Section `SSPI`, version 1: the 386, its RAM, the video chips, the clock or EEPROM, the sound side
(with the blocks of the flash that were written) or both MSM6295.
