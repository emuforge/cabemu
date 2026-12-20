# Data East ARM boards

The boards of `crates/cab-deco32/`: Data East's 32-bit games of 1991 to 1996, Mitchell's on the same
parts, and Data East Pinball's Tattoo Assassins. Their processor is an ARM with a 26-bit program
counter (`forge-arm26`) in one of Data East's custom packages: the 101, or the 156, which also
decrypts the program and has a coprocessor.

| Module | Board | Games |
|---|---|---|
| `captaven.rs` | DE-0351 | Captain America and The Avengers |
| `fghthist.rs` | DE-0380, DE-0395, DE-0396, DE-0397 | Fighter's History, Night Slashers, Tattoo Assassins |
| `deco156.rs` | DE-0409, DE-0491, MT5601 and others | Joe & Mac Returns, Chain Reaction, Magical Drop, Charlie Ninja, Party Time, Osman, Heavy Smash, World Cup Volleyball '95 |
| `backfire.rs` | DE-0432 | Backfire! |
| `mlc.rs` | "MLC" | Avengers in Galactic Storm, Skull Fang, Hoops '96, Stadium Hero '96 |
| `dragngun.rs` | DE-0359, DE-0420 | Dragon Gun, Locked 'n Loaded |

## Clocks

| Board | Main processor | Screen | Sound |
|---|---|---|---|
| DE-0351, DE-0359, DE-0380 to 0397, DE-0420 | 28 MHz / 4 | 7 MHz / (442 x 274), 57.8 Hz | 32.22 MHz crystal: HuC6280 at / 4 / 3 or Z80 at / 9, YM2151 at / 9, MSM6295s at / 32 and / 16 |
| small 156 boards | 28 MHz | 58 Hz | 28 MHz: MSM6295s at / 28 and / 14 (Mitchell: both / 28), or a YMZ280B at / 2 |
| DE-0432 | 28 MHz | two at 60 Hz | YMZ280B, 28 MHz / 2 |
| MLC | 156 at 14 MHz, or an SH-2 at 21 MHz | 58 Hz | YMZ280B, 42 MHz / 3 |
| Tattoo Assassins' sound | | | 24 MHz: 6809 at / 12, BSMT2000 |

A pin measures 7 MHz on the small 156 boards and the MLC. They run at the rates above because MAME's
do: its authors found that the games are slow, or crash, at 7 MHz. What makes them faster on the
boards is not known.

A frame starts with vertical blank. Cycle counts of lines are rounded down, so that the processor stops
where MAME's does.

### The ARM's clocks

`forge-arm26` has the cycle counts of Acorn's data sheets. `arm::cpu` changes three of them to
MAME's: no clock to enter an interrupt (3 in the data sheets), 2 for a multiplication (2 to 17) and 3
for writing the status bits alone (1). What the 101 and the 156 take is not known. Some programs draw
random numbers from a count that runs while they wait, so one clock more or less makes a game play
out differently, and it could not be compared.

### What the 156 does differently

- **`LDR R15` rounds up.** World Cup Volleyball '95 has jump tables whose addresses are two and three
  bytes before their routines. The data sheets have the two lowest bits dropped. The program
  would then run two bytes of a string as an instruction that jumps into the vectors, and stop. It
  goes to the next word (`Arm26::set_round_up_jumps`).
- **Coprocessor 0** (`arm::Divider`). Registers 0 and 1 take the operands. An operation leaves the
  quotient in register 3 and the remainder in 4, unsigned, all ones for a division by 0. A write to
  register 2 leaves a decimal result, a digit to each four bits, in register 5: the sum for 0, the
  difference for 3. It was worked out by giving MAME's chip the same operands.

  For 1, MAME gives the decimal product. The only program that writes 1 counts days by taking 24
  hours away until the rest is negative, with a 3 in the first turn and a 1 in the others. A product would
  not end that loop, so it is a difference here too.

## Pictures

The 55, 56, 74 and 141 tilemap chips, the 52 sprite chip, the 104 and 146 input and protection chips and
the 99 "ACE" palette are `cab-dataeast`'s. Pictures are drawn down to the beam's line when a
tilemap register changes, as games change them at raster interrupts.

- **The 52's flicker.** Half of the flickering sprites are shown in odd frames. Which half is
  counted from power on, as in MAME.
- **The ACE** blends a playfield and one of the two sprite layers. Its rules (`ace_mix.rs`) come from
  MAME, whose authors found them by watching the games. Not all of them are verified.
- **The MLC's chip** draws everything in blocks of zoomed tiles, line by line, from the registers as each
  line starts. Hoops '96 changes them for the first visible line at the very moment it starts:
  MAME then draws that line from the frame before, and cabemu from the new one.
- **Namco's C355** in Dragon Gun and Locked 'n Loaded is `cab-namco32`'s, with 16-colour banks. It
  draws a whole frame at once, under the text playfield. Bit 7 of a sprite's palette word shows it
  in every second frame.
- **Backfire!** shows its two screens side by side in one picture of 640 x 240.

## Sound

`sound.rs` has the HuC6280 and Z80 boards. The sound processor runs up to the main one's time when
that writes a command or looks whether the last was taken, and at the end of a frame.

- The YM2151's timer B counts on a divider that runs free, and is not restarted with the timer:
  otherwise the music is 2.7% slow (`Ym2151::set_free_prescaler`).
- Joe & Mac Returns and Heavy Smash play phrase 0 of the MSM6295 (`Oki6295::set_phrase_zero`).
- The YMZ280B's status shows the end of a sample at the next read. In MAME it shows at the next
  access after the one that found it, which in World Cup Volleyball '95 and Hoops '96 can be a
  frame later. The game then frees its voice a frame earlier here.
- **The BSMT2000** (`bsmt.rs`) is a TMS320C15 with a program in its ROM. That program is not needed
  and was not read. The voices were worked out from the writes of Tattoo Assassins' sound program and
  the samples that MAME's chip made of them: 11 voices of 8-bit samples at 23,952 Hz, without
  interpolation. The compressed voice, which the game only clears, is not there.
- **The LC7535s** of Dragon Gun set the volume of the cabinet and of the speaker at the guns in
  decibels, in front of an amplifier whose gain is not known. The program's own settings out of the
  box (-25 dB and -36 dB, or -20 dB in the Locked 'n Loaded that runs on this board) are given the
  levels that MAME gives them.

## Light guns

**Dragon Gun** reads each gun's two axes from a converter. It draws its own sights.

**Locked 'n Loaded** works with the beam. After a shot the program shows a bright picture, has the
interrupt chip interrupt it at every line, and reads for each gun whether it has seen light since the
last line and at which column. It takes the middle one of the lines with light. MAME does not
know this mechanism: its guns hit near the top of the screen. The program shows how it works:

- `$170000` and `$170004` are the guns. Bits 0 to 8 are a column counter, bits 9 and 10 the
  buttons, and bit 11 is set when the gun has seen light. The program leaves out a line without it.
  Bit 16 tells which of the two boards the program is on, by which it chooses how to set the
  volume.
- A write to `$178008` or `$17800C` answers one gun.
- Register 2 of the interrupt chip reads the beam's line. The gun interrupt's handler stores
  it as the line.
- Control bit 3 of the chip masks the guns' interrupt. It is set while the game polls.
- The program's adjustment out of the box has the picture's edges at columns 40 and 342 and at lines
  8 and 247. The guns are made to match it, so that shots land where they point without an adjustment.

A shot off the screen is the trigger with no light. It is a miss: the second button reloads.

## Dragon Gun's films

The board has an Intel i750 that plays films from 12 MiB of ROM. It is not emulated, here or in MAME:
the game goes on behind a film that is not seen. MAME skips the program's start of the i750 by changing
the program. Here the program runs as it is and gets the answers that it waits for: the i750
reports that it is up (8 in `$1000100`) once it is let run, and that every picture it was given is
decoded. That start takes 10 frames, by which the game is behind MAME's.

## Savestates

Each module saves one section: `CAVN`, `FGHH`, `D156`, `BKFR`, `DMLC` and `DRGN`. `tests.rs` holds a
number for each layout, which changes with it.

## Sources

MAME 0.289's drivers and devices, listed in [`ATTRIBUTION.md`](../../ATTRIBUTION.md). `forge-arm26` was
written from Acorn's and VLSI's data sheets, without MAME's ARM source.
