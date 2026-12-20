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
  Cosmic Alien and Monkey Magic.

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

## Controls

| Game | Controls |
|---|---|
| Sheriff | left stick walks, right stick aims, A, R1 or R2 fires; without the right stick the shot goes where you walk |
| Mouse Trap | B, X and Y turn the yellow, red and blue doors, A turns the mouse into a dog |
| Victory | the stick, the D-pad or the mouse turns the ship; A fires, B thrusts, X is the shield, Y the doomsday device |
| Star Fire | the left stick steers, A fires, R2 and L2 or the right stick change the speed |
| Circus, Rip Cord, Monkey Magic | the stick, the D-pad or the mouse moves |
| Robot Bowl | the stick or the D-pad moves, A bowls, X and Y hook the ball |
| Crash | the stick or the D-pad changes lanes, A speeds up |
| Space Fever, Hi-Splitter | B, X and Y choose a game before the start |
| Space Panic | A digs, B fills |
