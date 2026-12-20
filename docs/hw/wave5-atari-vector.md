# Atari vector games

The boards of `crates/cab-atari-vector/`. Their screens have no pixels: a generator reads a list
from memory and moves the beam of the tube along each line. One crystal of 12.096 MHz runs most of
them, and the processors get an eighth of it.

| Driver | Games | Processors | Generator | Sound |
|---|---|---|---|---|
| `atari_dvg` | Asteroids, Asteroids Deluxe, Lunar Lander | 6502 | DVG | discrete, Deluxe also a POKEY |
| `atari_tempest` | Tempest | 6502, mathbox | AVG, 16 colours | two POKEYs |
| `atari_bzone` | Battlezone, Bradley Trainer, Red Baron | 6502, mathbox | AVG, one colour | POKEY, discrete |
| `atari_bwidow` | Black Widow, Gravitar, Space Duel | 6502 | AVG, 8 colours | two POKEYs |
| `atari_mhavoc` | Major Havoc | 6502 at 2.5 MHz, 6502 at 1.25 MHz | AVG, 16 colours | four POKEYs |
| `atari_starwars` | Star Wars, The Empire Strikes Back | two 6809s, matrix processor | AVG, 8 colours, 256 levels | four POKEYs, TMS5220 |

## The monitor (`cab_board::beam`)

`BeamScreen` takes a list of strokes and draws them as lines of light, 1440 by 1080. The spot is
round and soft, light adds where lines cross, and a dot on which the beam rests glares. It knows no
generator, so other vector boards can use it. A picture stays until the next list is whole.

A generator has 16 levels, and the games draw most lines at half of them or less. The monitor's curve
is the 0.6th power, as an operator turns the brightness up until those lines are bright.

## The generators

**The Digital Vector Generator** (`cab_board::dvg`) counts the beam's place in two 10-bit counters. What goes
past 1,023 is not drawn, and this is the hardware's limit: an object that leaves to the right or the
top is cut there. MAME shows 1,045 units, so its picture has an empty edge where objects are cut
before they reach it. cabemu's picture ends where the counters do, so they are cut at the edge of
the screen.

**The Analog Vector Generator** (`avg.rs`) charges capacitors through converters. A state machine in
a PROM reads the list, shifts each vector up until it fills the converter, and shortens its time by
as much. The boards differ in what a colour word means, and in what cuts a line: Battlezone has a box,
Major Havoc a lower edge.

Both run up to the cycle at which the processor reads their state or writes their memory, so a list
that is changed while it is drawn looks as it does on the board.

## The boards

**Asteroids.** A line swaps two pages of the 6502's memory between the players. Every sound is a
circuit of its own (`asteroid_sound.rs`). The tones and the noise are clocked at 12.096 MHz divided
by 4,096 and 1,024.

**Lunar Lander.** The thrust lever is the right trigger, with a button for all of it.

**Tempest.** The spinner is the left stick or the D-pad, which give its speed, or the mouse, which turns
it as far as it moves. To the right is clockwise around the web, as the knob is. So a push to the
right moves the blaster to the left along the bottom of a web, and on the open ones.

**Battlezone.** Two sticks are the two treads. One stick or the D-pad drives the tank as one expects:
each of its eight ways is one of the pairs that the cabinet's sticks can make. The right stick takes
the right tread as soon as it moves. The red and the green sheet over the tube are part of the
picture. The shell's loudness has its own bit of the sound latch, as Al Kossow's notes in MAME's
source have it; MAME takes the explosion's.

**Red Baron.** The stick's two potentiometers go to the POKEY's inputs, and the program learns how far
each goes from what it has seen. Until it has, a first push to the left or up does nothing for a
second. cabemu moves the stick through its range once after power on, as an operator would, unless
the player moves it first.

**Black Widow.** One stick moves, the other shoots. To begin, push the left stick and press Start, as
the screen says.

**Major Havoc.** The second processor reads the controls, makes the sound and writes the EEPROM. The two
leave bytes for each other in latches. The second catches up with the first at the cycle where one
looks at the other, so neither sees a byte early. The roller is a dial, as Tempest's.

**Star Wars and The Empire Strikes Back.** The matrix processor multiplies and adds under a program in
four PROMs, on 4 KiB of memory that it shares with the 6809 (`matrix.rs`). Random numbers come
from a shift register of 23 bits.

The yoke is aimed as a light gun is in cabemu: the sight goes where the stick points, or to where the
mouse or a finger is. These programs learn the yoke's range too, so cabemu moves it through once after
power on. With the yoke at rest, the sight is a little below the middle.

The Empire Strikes Back has a slapstic (137412-101, `cab_board::slapstic`). The program switches banks
by what the 6809 puts on the bus in the cycles in which it reads nothing: the program's next byte
first, then $FFFF. So the board shows the chip those cycles too.

## Against MAME 0.289

With the same random numbers, the memory of these games is the same as MAME's frame by frame, in
attract mode and in play, but for Black Widow and Major Havoc. Star Wars was compared over
games of 7,020 and 3,500 frames (space, the trench, the exhaust port and the explosion, the second
wave's surface, the third's towers, and the loss of every shield) and The Empire Strikes Back over
one of 6,000. Its sound processor's instructions were traced for two seconds and come at the same
cycles. What differs:

- **Random numbers.** A POKEY's random number depends on the cycle of the read, which MAME's
  scheduler moves by a few. The comparison gives both emulators the same ones
  ([Development](../development.md#comparing-with-mame-cabemu-dev-reference)).
- **Major Havoc's interrupts.** They come every 2,048 cycles of 10 MHz, 4,882.8 times a second. MAME
  rounds to 4,882, so the two drift apart by a tick in about a second.
- **Major Havoc's switches.** The program reads them through the POKEY while it is held in init mode.
  MAME gives 0 there, so its lives and bonus switches do nothing. cabemu gives the pins.
- **Major Havoc's two processors.** With MAME's 4,882 Hz and its moment for an interrupt (below) put
  into cabemu for a test, the two processors send each other the same 7,342 messages in 12 seconds.
- **Black Widow's "done".** MAME runs a processor only for the whole cycles that fit before an
  event, so a program there can see the vector generator's "done" up to a cycle before it comes. In
  one read the list ends 83 ns after the 6502 took its data. cabemu gives "not done", and the two
  part there. With MAME's rounding put in for a test they stay together.
- **Star Wars' matrix processor.** The same rounding decides what MAME gives when a run ends in the
  cycle of the read. cabemu gives "still running", as the data has to stand before the cycle's end.
  The comparison tells MAME to do the same.
- **A list that is cut short.** MAME works out up to 10,000 clocks of a list ahead, so lines that a
  reset should have stopped still show for a frame.
- **A taken branch.** A 6502 takes an interrupt that comes in a branch's last cycle one instruction
  later. MAME takes it at once.
- **Noise and tones.** MAME rounds the clocks of Asteroids' noise and tones to 12,000 and 3,000 Hz.
- **Levels.** MAME keeps the resting level of some sound circuits in its output, and Asteroids Deluxe
  clips there. cabemu couples each through a capacitor, as the boards do.
- **Beating notes.** Two notes of nearly the same pitch beat. Where in the beat they start is not
  the same in MAME's POKEY, so one can be louder or softer for a moment. Pitch and level agree.
- **Fades.** The brightness of a dim line follows a tube's curve in cabemu, and is linear in MAME.
- **Star Wars' voice.** MAME lets the steps of the speech chip's samples through, which adds sound above
  4 kHz. cabemu takes them off.
