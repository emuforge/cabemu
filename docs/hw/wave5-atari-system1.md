# Atari System 1's motherboard program

A System 1 motherboard (1984) has a program of its own in the first 32 KiB of the 68010's addresses, and the
characters. The cartridges of Marble Madness, Peter Pack Rat, Indiana Jones and the Temple of Doom, Road
Runner and RoadBlasters call it for texts, coins, high scores, sound commands and the tests. Both ROMs are in
a set of their own, `atarisy1`, which no player needs: cabemu has a program and characters of its own for
them, and uses the set when the player has it. The board itself is on
[the page of Atari's raster games](wave5-atari.md#the-boards).

| File in `crates/cab-atari/src/atari/` | What it has |
|---|---|
| `sy1code.rs` | the 68010 code: vectors, start, and an entry for each call |
| `sy1os.rs` | the routines, in Rust |
| `sy1service.rs` | the tests behind the self-test switch |
| `sy1font.txt`, `sy1font.rs` | the small characters as drawn, and the large ones made from them |
| `sy1os_tests.rs` | a test of each routine |

## What it rests on

- **The five cartridges' own code.** They are game data. It shows each call's arguments, what the cartridge
  does with the answer, the formats of texts, options and scores, and the same work done by a cartridge
  itself (RoadBlasters erases large texts with a table of their widths).
- **The sound programs of the cartridges**, for the commands that the motherboard has to give: command 3
  asks for the coins, and the answer has a counter of two bits for each slot.
- **Public documents and MAME's driver** (`atari/atarisy1.cpp`, BSD-3-Clause) for the memory map, the
  interrupts and the cartridges' numbers.
- **Guesses that the games confirmed**, marked below: the one was kept with which all five games behave.

The original was not disassembled or read, its calls were not logged, and none of its bytes or characters are
here. An instruction trace of `maincpu` would show it when the set is there, so these games are traced only
without it. The boards' emulation was compared with MAME 0.289 running the games with the set: work RAM, pictures and
sound, frame by frame. So the games' pictures with the original's texts in them were seen before this program
was written, and some addresses of the RAM that was compared may be the original's own. Those pictures
told, beside the cartridges' code, that numbers have commas, which texts blink and which come letter by letter,
and where the pieces of Road Runner's frame and of Marble Madness's ground are filled.

## How a call works

A cartridge calls through a table of jumps, six bytes apart from `$100` and again from `$200`, as C does:
longwords on the stack, the last argument first, and the answer in D0. Each entry leads to a few words of
68010 code that write the stack pointer to an address where the board has nothing. The routine runs there, in
Rust, on the board's RAM and EEPROM, and the 68010 waits until its time is over. The times (70 cycles for a
letter, 250 for a digit) are estimates.

The cartridge's header at `$10000` has jumps for the start, the interrupts of levels 4, 3, 2 and 6, a start
after an exception (D0 is 0), and for the tests: its own pages, its controls as a word, and its options.

## The calls

| Address | Arguments | What it does |
|---|---|---|
| `$100` | text, colour, n | writes a text that comes and goes every n frames |
| `$106`, `$10C` | value, buffer, width | a byte in decimal, a longword in hexadecimal (scores are BCD), at the right |
| `$112` | value, buffer, size, way, width | decimal: 0 at the right, 1 with zeros, 2 at the left; commas but for 1 |
| `$118` | text | erases it |
| `$12A` | text, colour, n | writes a text and erases it after n frames |
| `$130` | text, colour, n | writes a letter every n frames |
| `$136` | text, colour, n | writes a text that goes up a row every n frames (a guess) |
| `$13C` | text, column, row | places it |
| `$142`, `$200` | text, colour | writes it in small or in large characters |
| `$148` | | once a frame: the texts that do something by themselves |
| `$14E` | | clears the characters |
| `$15A` | | once a frame: asks for the coins, and gives the commands that wait |
| `$160` | | the credit in twelfths, or -1 in free play |
| `$166`, `$1CC` | n | takes n credits; 1 when they were there |
| `$230` | n | the same for n coins |
| `$236` | | coins for a credit, 0 in free play |
| `$172` | command, buffer, 1 | asks the sound computer; here the answer is that of the call before |
| `$178` | | the sound computer's next answer, or -1 |
| `$17E` | | its interrupt |
| `$184` | | whether the EEPROM is busy: never here |
| `$19C` | seven scores and times | a game ended: counts it. The original may keep more (a guess) |
| `$1A8`, `$1C0` | n, value | reads or writes one of the numbers that stay; `$C` is the cartridge's options, `$B` the coins' |
| `$1AE`, `$1B4` | n, entry | reads a high score, or puts one in and moves the others down |
| `$1C6` | score | its place, 10 for none |
| `$1BA` | players | counts a game that starts |
| `$218`, `$21E`, `$224` | column, row, character, colour | writes a character or a word, or gives its address |
| `$22A` | | the tests |
| `$23C`, `$242` | command | gives a command when it can, or only when it can at once |
| `$248` | list | the cartridge's options, for the tests |
| `$24E` | buffer, n, way | reads or writes a record of 10 bytes of the cartridge's own |
| `$254` | value | starts the sound computer again |

At `$1D8`, `$1DC`, `$1E0` and `$1E4` are the addresses of the two scroll registers, of the controls as a word,
and of a word that each vertical blank sets in the tests.

A text is a structure of 12 bytes: column, row, the address of its letters, and at 6 a mark with the address of
another text at 8. Mark 2 goes on with that one, and mark 1 does only while `$401F00` is not 0.

## Characters

A character's tile is its ASCII code. `@` is the copyright sign, a backquote one half. Five codes are pieces
of the frame around Road Runner's seed meter, and `_` and `^` are the ground above and below Marble Madness's
score and time. They are drawn for cabemu. The large ones are the small ones at twice the size, with their
slopes filled and an edge.

## The tests

The self-test switch opens the options (coins for a credit, free play, and those that the cartridge lists),
then the switches and counters, then the cartridge's own pages. RoadBlasters does not know free play and starts with
coins only. They end when the switch goes off, and the game
starts again.

The EEPROM has other contents than the original's. It starts afresh when the cartridge is another one, or when
the set `atarisy1` has used it.
