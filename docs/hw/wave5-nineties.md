# More 1990s boards

The boards of `crates/cab-nineties/`.

| Driver | Board | Games |
|---|---|---|
| `btoads` | Rare | Battletoads |
| `fuukifg2` | Fuuki FG-1C (FG-2) | Susume! Mile Smile / Go Go! Mile Smile, Gyakuten!! Puzzle Bancho |
| `fuukifg3` | Fuuki FG-3J | Asura Blade, Asura Buster |
| `rungun` | Konami GX247 | Run and Gun, on one monitor and on two |
| `prmrsocr` | Konami GX101 | Premier Soccer |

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
