# Sega G80, Cinematronics and other vector boards

The boards of `crates/cab-vector/`. Most have a vector monitor, drawn by `cab_board::beam` (see
[Atari vector games](wave5-atari-vector.md)); Sega's G80 also comes with raster boards.

| Driver | Games | Processors | Picture | Sound |
|---|---|---|---|---|
| `sega_g80v` | Space Fury, Star Trek, Zektor, Tac/Scan, Eliminator (2 and 4 players) | Z80 at 3.867 MHz behind a security chip | XY boards | circuits, AY-3-8912, SP0250 speech, Universal Sound Board |
| `sega_g80r` | Astro Blaster, 005, Space Odyssey, Monster Bash, Pig Newton, Sindbad Mystery | the same | characters in RAM, a background board | circuits, speech, melody board, TMS3617, uPD7751, Universal Sound Board, two SN76496 |
| `cinemat` | Space Wars, Barrier, Tailgunner, Speed Freak, Starhawk, Sundance, Warrior, Armor Attack, Star Castle, Rip Off, Solar Quest, Boxing Bugs, War of the Worlds | the CCPU at 4.98 MHz | the processor draws | circuits |
| `omegrace` | Omega Race | two Z80s | Atari's DVG | two AY-3-8912 |
| `aztarac` | Aztarac | 68000, Z80 | list of shapes | four AY-3-8910 |
| `cchasm` | Cosmic Chasm | 68000, Z80 | list in the work RAM | two AY-3-8910, a Z80 CTC |

## The circuits (`src/circuit/`)

Most of these games make their sound with circuits of their own. `Circuit` reads such a circuit as a
netlist, a part or a connection a line (`src/netlists/*.net`), and works out its voltages 48,000 times
a second. The netlists come from MAME's `nl_*.cpp`.

- **Islands.** Nets that depend on each other are solved together (nodal analysis), and the groups one
  after another. All that is linear is solved once for each position of the switches, so a sample is
  one product of a small matrix.
- **Capacitors** are stepped so that one alone with its resistance is exact.
- **Op amps** are ideal between their limits. Where an oscillator starts by the speed of its
  amplifiers, the netlist gives their gain-bandwidth (Astro Blaster's sonar).
- **Junctions** (diodes, zeners, transistors) take Newton steps, which stop when the next one would
  move less than 2 mV. Each junction keeps the voltage at which its current was last worked out, with
  the current and its slope there: the first step starts from them, so a junction that moves little
  needs no exponential. Coming down its curve, a junction starts again from the current that the rest
  of the island would carry. One that pushes its own voltage on (feedback through an op amp that is
  free) has no answer to settle on within a sample: it takes 8 steps and keeps the nearest.
  Transconductance amplifiers (CA3080) give their bias current times `tanh(v / 2 kT/q)`.
- **A 555** whose capacitor is alone is worked out from one crossing to the next, at any time within a
  sample.
- **Resting.** An island whose inputs stay and whose capacitors move less than a nanovolt in a step
  rests. A net that changes wakes the islands that it drives, so one at rest costs nothing.
- **Comparators** (op amps whose feedback pushes them on) are worked out in 8 steps a sample. While none
  of them comes to or leaves a limit and no timer turns, the sample is taken in one step; after one that
  swings, the next four samples are taken in steps.
- **Formulas** run as the steps of a stack machine, and one whose arguments stay keeps its value.
- **Logic** (`logic.rs`) changes at its own time within a sample. Gates that change together see what
  was there before, so registers on one clock pass their bits on. A gate that changes only at its clock's edge,
  and that an edge left as it was, is passed over at the next ones until something else of it changes:
  the next edge would leave it as it is. A clock of fixed pace that nothing hears then runs on alone, an
  edge at a time, without its gates.

Oscillators that MAME replaces with a measured curve (`varclock`) have the same curve here. Past the
curve's range, where it is above hearing, they stand still.

A line `rest CLOCK SECONDS SIGNAL...` stops a clock that nothing is heard of. `cargo run --example
circuit` plays a netlist by itself and prints its nets.

### Where they differ from MAME

| What | Here | MAME |
|---|---|---|
| Isolating parts of a circuit from each other (`OPTIMIZE_FRONTIER`) | not done: each load is there | changes the levels of some sounds, up to 6 dB |
| CA3080 | its current ends at the bias current, as RCA's data sheet says | in proportion to the input, so strong signals come out louder |
| Noise of shift registers (Solar Quest, Star Hawk) | each bit for as long as it lasts | looked at 25,000 or 50,000 times a second, which makes low noise up to 7 dB louder |
| MM5837 | 48 kHz | slowed down to 24 or 12 kHz |
| Speech | through the board's filter, as `nl_segaspeech.cpp` has it from a working board | without it, so brighter above 1 kHz |
| USB noise | pink filter from the schematic | an approximation, about 7 dB louder above 500 Hz |

The level of Sundance is set so that its sounds are as loud as MAME's.

## Sega G80

**Waits.** The memory boards add wait states to each memory cycle. How many is not certain; these are
MAME's, at which the games have the speed known.

**Security chips** (`security.rs`) change the low byte of the address that `LD (nn),A` writes to, by two
address lines of the instruction. Sindbad Mystery has an encrypted Z80 in their place.

**The XY boards** read a list 40 times a second, and the picture is the list as it is when the frame
ends.

**The Universal Sound Board** is an 8035 with three timers and noise, whose program the game loads. MAME
stops the main processor for 200 cycles at each look at it, to keep the two in step. The board does
not, so cabemu does it only in a comparison.

Tac/Scan and Star Trek ask the 8035 whether it has taken a command about 140 microseconds after they
send it, which is about how long it takes. The two processors have crystals of their own, so the
answer depends on how they happen to lie; a late one is asked for again, and the Z80's `R`, from which
these games draw their random numbers, then counts on differently.

**Space Odyssey's** background board finds hits: something in one of the characters' colours over
the ground sets a flag while the beam passes. The picture is drawn up to the beam whenever the game
looks at the flag.

**005, Space Odyssey and Monster Bash** have sounds whose circuits no schematic at hand shows, and MAME
plays recordings there. `cues.rs` has guesses in their place: a tone or noise that slides and fades,
by each line's name on the board. 005's melody board and Monster Bash's music and samples are the
boards' own.

## Cinematronics

**The CCPU** is a processor of TTL chips with two 12-bit accumulators. Its flags come one or two
instructions late, and its `DV` draws a line. Sound goes out over an eight-bit latch, which the
later boards shift into registers: each change reaches the circuit at its own time.

**Overlays** (`overlay.rs`). Star Castle, Armor Attack, Tailgunner, Solar Quest, Barrier, Warrior,
Sundance and War of the Worlds have coloured sheets in front of a black and white tube. A line
changes its colour where it crosses a shape's edge. Armor Attack's town and Warrior's floor are
printed on theirs and are part of the picture.

**Controls.** Tailgunner's sight goes where the stick, the mouse or a finger points. Star Hawk's has three
speeds, each with a button; the stick also chooses them by how far it is pushed. Space Wars has a
row of ten buttons for its options: L1 and R1 step through them and Start presses the one chosen.

## Omega Race

Its generator is Atari's DVG (`cab_board::dvg`) on the board's own crystal of 12 MHz. MAME runs it at
Atari's 12.096 MHz, and cabemu does that only in a comparison. The spinner is an encoder of 64
positions in Gray code. The amber sheet is part of the picture.

## Aztarac

The left stick flies the ship, and the right stick or the shoulder buttons turn the turret. The
68000 finds the numbers of its interrupt vectors in RAM, at the address an acknowledge cycle has.

## Cosmic Chasm

Two channels of the CTC (`ctc.rs`) make square waves, and an MC6840 (`ptm.rs`) interrupts the 68000.
The program does not count a coin that takes a fifth of a second, so a coin here is a pulse of a
tenth however long the button is held.
