# More golden-age boards

The boards of `crates/cab-golden2/`.

| Board | Games | Processors | Sound |
|---|---|---|---|
| `kangaroo` | Kangaroo, Funky Fish | Z80 at 2.5 MHz, MB8841 (Kangaroo) | Z80, AY-3-8910 |
| `arabian` | Arabian | Z80 at 3 MHz, MB8841 | AY-3-8910 |
| `exidy` | Venture, Mouse Trap, Pepper II, Hard Hat, Targ, Spectar, Side Trak | 6502 at 705.6 kHz | 6502 with an 8253, a 6840 and noise, a CVSD voice (Mouse Trap); a tone and analog effects on the last three |
| `victory` | Victory | Z80 at 4 MHz, a processor for drawing | Exidy's sound board, TMS5220 |
| `starfire` | Star Fire | Z80 at 2.5 MHz | analog |
| `circus` | Circus, Robot Bowl, Crash, Rip Cord | 6502 at 705.6 kHz | one bit, analog effects |
| `taito8080` | Space Invaders Part II, Lunar Rescue, Space Chaser, Polaris, Balloon Bomber, Lupin III, Indian Battle | 8080 at 2 MHz | analog, SN76477 (Space Chaser) |
| `n8080` | Sheriff, HeliFire, Space Fever, Hi-Splitter, Space Launcher | 8080 at 2 MHz | 8035, SN76477 or a DAC |
| `mmagic` | Monkey Magic | 8085A at 3 MHz | analog effects |
| `cosmic` | Space Panic, Cosmic Alien, Magical Spot, Devil Zone, No Man's Land | Z80 at 1.8 or 2.7 MHz | analog effects, or one bit |
| `cheekyms` | Cheeky Mouse | Z80 at 2.5 MHz | analog |
| `missile` | Missile Command | 6502 at 1.25 MHz | POKEY |
| `ccastles` | Crystal Castles | 6502 at 1.25 MHz | two POKEYs |
| `cvs` | Hunchback, Logger, Dazzler, Gold Bug, Superbike | S2650 at 1.8 MHz | two S2650s, two DACs, three beepers, TMS5100 |
| `epos` | Super Glob, Megadon, IGMO | Z80 at 2.75 MHz | AY-3-8912 |
| `redalert` | Red Alert | 6502 at 781 kHz | 6502, AY-3-8910, a CVSD voice on an 8085A |
| `astrof` | Astro Fighter, Tomahawk 777 | 6502 at 662 kHz | analog effects, SN76477 (Tomahawk 777) |
| `crbaloon` | Crazy Balloon | Z80 at 2.5 MHz | a tone, SN76477 |
| `tankbatt` | Tank Battalion | 6502 at 768 kHz | analog |
| `killcom` | Killer Comet, Megatack, Kaos | 6502 at 895 kHz | 6502, AY-3-8910 |
| `beezer` | Beezer | 6809 at 1 MHz | 6809, a 6840 and noise, with a DAC that four voices share |
| `sbrkout` | Super Breakout | 6502 at 756 kHz | a tone from the line counter |
| `nitedrvr` | Night Driver | 6502 at 1 MHz | analog |
| `superbug` | Super Bug | 6800 at 1 MHz | analog |
| `blockade` | Blockade | 8080 at 2 MHz | a tone, an analog crash |
| `champbas` | Talbot, Champion Base Ball I and II, Exciting Soccer I and II | Z80 at 3 MHz, HD44801 | AY-3-8910; a Z80 with DACs, and up to four AY-3-8910s |
| `equites` | Equites, Bull Fighter, Splendor Blast I and II, High Voltage | 68000 at 3 or 6 MHz, HD44801 | 8085A, MSM5232, AY-3-8910, two DACs |
| `espial` | Espial | Z80 at 3 MHz | Z80, AY-3-8910 |
| `marineb` | Marine Boy, Springer, Hoccer, Wanted | Z80 at 3 MHz | one or two AY-3-8910s |
| `zodiack` | Zodiack, Dog Fight | Z80 at 3 MHz | Z80, AY-3-8910 |
| `vastar` | Vastar | Z80 at 3 MHz | Z80, AY-3-8910 |
| `funkybee` | Funky Bee | Z80 at 3 MHz | AY-3-8912 |
| `ikki` | Markham, Strength & Skill, Ikki | Z80 at 4 MHz | Z80, two SN76489As |
| `mouser` | Mouser | Z80 at 4 MHz | Z80, two AY-3-8910s |
| `ambush` | Ambush | Z80 at 3 MHz | two AY-3-8912s |
| `speedbal` | Speed Ball | Z80 at 4 MHz | Z80, YM3812 |
| `looping` | Looping | TMS9995 at 12 MHz, COP420 | TMS9980A, AY-3-8910, TMS5220 |

## What they share (`kit/`)

- A board implements `kit::Board`: it runs a frame, draws it and mixes its sound. `kit::Shell` does
  the rest: ports and switches from a table, the sticks, the coin lockout, the sound's rate and
  savestates.
- The ports' tables come from MAME's port definitions as it runs. A fourth column says which switches
  give free play (`F`) and which are the difficulty (`D`), and that a joystick has four ways (`W`).
  Between two ways a four-way joystick gives the one that was pressed last.
- The left stick always stands for the D-pad, in eight equal sectors.
- A frame starts where the vertical blank starts, and each line ends on the cycle that
  `cab_board::frame::line_end` gives, so an interrupt comes on the same cycle as in MAME.
- `kit::discrete` has the parts that analog boards are made of, at 48 kHz: 555s with and without a
  control voltage, one-shots, resistor ladders, mixers, Norton amplifiers and filters.
- `kit::cues` makes effects for which no circuit is published and MAME has only recordings. A cue is a
  tone that glides or wobbles, with noise, a low pass and an envelope. Cues are approximations by
  description; a circuit should replace each one when somebody publishes it. They are the effects of
  Targ, Spectar, Side Trak, Circus, Robot Bowl, Crash, Rip Cord, Lunar Rescue, Lupin III, Space Panic,
  Cosmic Alien, Monkey Magic, Astro Fighter and Blockade, and the bongos of Equites and its
  relatives.

## Sun Electronics

Both boards draw through a blitter into two layers of 256x256 dots. Kangaroo's layers have a latch each
that says which planes a write changes, and the second half of each dot can be darkened by a mask, so
the picture is 512 dots wide. Arabian's colours come from gates that the video latch and a port of the
sound chip change.

The MB8841, a 4-bit microcontroller with its program inside, is run from its dump on both boards.
Kangaroo's times the ape and answers the program. Arabian's reads the joysticks and the coin switches
and puts them in RAM that it shares with the Z80, where neither waits for the other.

## Exidy

Characters are in RAM, with one bit a dot, or two on Pepper II and Hard Hat. The video board compares
the first motion object with the background and the second object while it draws, and interrupts the
6502 at each dot where they meet, with what met in a latch. The frame therefore finds those dots first
and gives the CPU their cycles.

The sound board's 6502 plays an 8253, the three timers of a 6840 and a noise register through switched
filters. Mouse Trap has a second program that feeds a one-bit CVSD decoder (an MC3417), from ROM.

Victory's drawing processor copies, draws sprites and lines with XOR, and follows lists of commands
that it finds in the bitmap's unused halves. Its self-test asks for a button the first time.

Star Fire draws through a shifter and an ALU on every write. Its sounds are timers, a noise register
and filters, as in MAME's netlist of the board. The enemy's and the laser's one-shots are read back by
the program, which takes random numbers from how long they last.

Circus and its relatives have one object and a picture of one bit a dot under coloured sheets.

## The 8080 boards

Taito's boards after Space Invaders keep its picture, shifter and two interrupts, and add colours from
a PROM or a RAM for each 8x8 dots. The mixers, oscillators and one-shots follow the schematics as MAME
has them. Polaris's plane and sea sounds, and Space Chaser's SN76477, are there too.

Nintendo's boards have their own interrupt lines and sound computer. 13 lines go from the game's latches
to the sound board: some to the 8035's ports, test pins and interrupt, and some to one-shots that switch
the SN76477. HeliFire's sky and sea are drawn by a counter of lines that is one line longer than the
picture in three frames of four, so the waves move; the stars are a 63-step shift register.

Monkey Magic's 8085A has other instruction times than an 8080 (`forge_i8080::Cpu::new_8085`).

## Universal

A PROM gives a colour to each block of 16x8 or 8x16 dots, and sprites have three colours. The coin
switches are wired to the Z80's interrupt or NMI. Space Panic takes two interrupts a frame with their
own RST instructions. Cosmic Alien reads the beam's line as a number, and its stars come from a PROM whose
byte is latched every 32 dots. Devil Zone's grid is run-length coded in a PROM.

Cheeky Mouse's interrupt comes at both ends of the vertical blank. Its sounds are six 555s and three
amplifiers that run into their rails; a capacitor fades the hammer and the pest, and a transistor makes
the noise.

## Atari's trackball games

Missile Command has no characters and no sprites. Its bitmap has two bits a dot, and a third one in the
lowest 32 lines, where the processor runs at half its speed. The instructions that have their address
at `(zero page,X)` reach the bitmap a dot at a time, and the board knows them by the SYNC pin: it
counts cycles from the fetch of the opcode. SYNC also clocks the flip-flop that the interrupt comes
through, so the program takes an interrupt after the instruction whose fetch found the line low.

The program keeps the sight in RAM and moves it by the ball's counts, which 4-bit counters carry. A
stick, a mouse or a finger gives a place, and the board turns the ball, at most 7 counts between two
reads, until the sight is there. The sight's place is read and never written.

Crystal Castles walks its bitmap through a pair of addresses that count by themselves, and a PROM decides
which of a byte's dots a write changes. The bear takes up to 8 counts a frame. The set with a joystick is
Atari's own.

## Century, Epos and the others

Century's board puts three 2636s, which draw four objects each, over characters in ROM or RAM. The
chips and the board note what touched what, and the program reads it. Eight bullets are a line
apart. One of its two sound processors speaks through a TMS5100.

Epos's board has a bitmap of four bits a dot and nothing else to draw.

Red Alert and Astro Fighter have a bit a dot, and latch a colour for each group of bytes. Crazy
Balloon's board notes the character that the balloon touches. Tank Battalion's sounds are noise
through two filters, two tones, and an oscillator with a counter for the engine.

Allied Leisure's board cannot read its bitmap: the program gives a 6522 places and dots, and a
command that clears the screen to a colour.

Beezer's companding DAC serves four voices in turns of 16 cycles. The sound processor gives each a
level, and the 6522's timer and the 6840's three give the signs.

Its sound program takes its clock from the 6522's shift register under timer 2. The data sheet's timing
figure (WDC W65C22, 2-10) gives each half of the shift clock N+2 cycles. MAME's byte takes about half as
long, so its effects are over in about half the time.

## Atari's black and white games

Super Breakout, Night Driver and Super Bug have a few rows of characters or a map, and objects that
counters place. The boards' gates and resistors make the sounds, and they follow the schematics as
MAME has them. Super Breakout's coloured strips, Super Bug's green strips and yellow disc, and
Blockade's green are sheets over the screen. Night Driver's car was painted on it and is not drawn.

Super Breakout times its paddle by a capacitor's charge, which ends in an interrupt. Super Bug notes
whether the car touches a lit dot of the map that stands for a crash or for the roadside.

Blockade's processor stops when it writes to the characters while they are shown, until the vertical
blank. A coin resets it.

## Alpha Denshi

The 8201 and its successors 8302 and 8303 are Hitachi's HD44801, a 4-bit microcontroller, with their
programs inside and a kilobyte of RAM outside. The game writes a command and a list of addresses there,
gives the RAM away with one line and starts the chip with another. The chip is run from its dump. Some
games read a number that the chip changes all the time, so what they draw from it depends on the cycle.

Champion Base Ball's second Z80 sends samples to a DAC. Exciting Soccer's Z80 does
that 4,000 times a second, and plays the music 75 times a second.

Splendor Blast bends its background with two PROMs: one says which dots of a line are left out, the
other how many lines are skipped. Another PROM has the lines of a sprite at each of sixteen heights.
The first sprite ROM has a plane of both banks of sprites, in Splendor Blast II as in the others.

The sound board's MSM5232 takes its clock from an oscillator with a potentiometer, which is set per game
as in MAME. An 8155 gives volumes and interrupts the 8085A through `TRAP`, whose program passes the
work on to its other two interrupts.

## Orca, Sun and the others

Orca's games mix the same parts: a sound board whose AY-3-8910 tells the interrupt timer how fast to
run, and the OVG-40C video board with eight sprites, eight bullets and a layer that scrolls in columns.
Marine Boy's family keeps its sprites in the characters' RAM.

On Sun's boards the second Z80 has the sprites' RAM or the sound, and both share 2 KiB. In Ikki a PROM
says how each column moves and which ones cover the sprites; one of the sprites' pens is a hole.

Mouser's opcodes go through a PROM, its other bytes do not. Ambush has sprites that are characters. In
Speed Ball the parts of both layers in one colour lie over the ball.

Looping's COP420 sees four address lines. The game reads an address, and the next read has the answer.
The TMS9995's data lines go to the ROMs in reverse.

## Controls

| Game | Controls |
|---|---|
| Sheriff | the left stick walks, the right stick shoots the way it points; A, R1 or R2 shoots where you walk |
| Mouse Trap | B, X and Y turn the yellow, red and blue doors, A turns the mouse into a dog |
| Victory | the stick, the D-pad or the mouse turns the ship; A fires, B thrusts, X is the shield, Y the doomsday device |
| Star Fire | the left stick steers, A fires, R2 and L2 or the right stick change the speed |
| Circus, Rip Cord, Monkey Magic | the stick, the D-pad or the mouse moves |
| Robot Bowl | the stick or the D-pad moves, A bowls, X and Y hook the ball |
| Crash | the stick or the D-pad changes lanes, A speeds up |
| Space Fever, Hi-Splitter | B, X and Y choose a game before the start |
| Space Panic | A digs, B fills |
| Missile Command | either stick, the mouse or a finger aims, the D-pad moves the sight; X or L2, A or R1, and B or R2 fire from the left, middle and right base; a click or a tap aims and fires from the nearest base |
| Crystal Castles | the stick, the D-pad, the mouse or a finger rolls the ball; A, B or a second click jumps |
| Beezer | the stick, the D-pad, the mouse or a finger flies |
| Super Breakout | the stick, the D-pad or the mouse moves the paddle, A or a click serves; B, X and a second click choose a game |
| Night Driver | the stick, the D-pad or the mouse steers, A or R2 is the gas, R1 and L1 shift; X, Y and B choose the track |
| Super Bug | as Night Driver; X chooses the track |
| Blockade | each player has a stick or a D-pad |
| Champion Base Ball | A throws, B steals, X changes a player |
| Speed Ball | A, B, X and Y move the flippers |
| Looping | the stick or the D-pad goes up and down |
