# Universal, SNK 6502, UPL, Kyugo, Sun, Nihon System, Noma and Valadon

The boards of `crates/cab-mid80s/`.

| Board | Games | Processors | Sound |
|---|---|---|---|
| `mrdo` | Mr. Do! | Z80 at 4.1 MHz | two SN76489 |
| `ladybug` | Lady Bug, Snap Jack, Cosmic Avenger, Dorodon | Z80 at 4 MHz | two SN76489 |
| `docastle` | Mr. Do's Castle, Do! Run Run, Super Pierrot, Mr. Do's Wild Ride, Jumping Jack, Kick Rider, Indoor Soccer | two Z80 at 4 MHz | four SN76489A, MSM5205 (Indoor Soccer) |
| `snk6502` | Vanguard, Fantasy, Nibbler, Pioneer Balloon, Sasuke vs. Commander, Satan of Saturn | 6502 | counters that play from ROM, SN76477, filtered noise, HD38880 speech (Vanguard, Fantasy) |
| `upl_ninjakd2` | Ninja-Kid II, Mutant Night, Ark Area, Atomic Robo-kid, Omega Fighter | Z80 at 6 and 5 MHz | two YM2203, PCM (Ninja-Kid II) |
| `kyugo` | Gyrodine, Repulse, Flashgal, S.R.D. Mission, Legend, Airwolf | two Z80 at 3.072 MHz | two AY-3-8910 |
| `sun_route16` | Route 16, Speak & Rescue, Stratovox | two Z80 at 2.5 MHz | AY-3-8910, SN76477 and a DAC on the games that speak |
| `nihon_freekick` | Free Kick, Gigas, Gigas Mark II, Omega, Perfect Billiard, Counter Run | Z80 at 3 MHz, some in an MC-8123 | four SN76489A |
| `noma_jack` | Jack the Giantkiller, Zzyzzyxx, Freeze, Tri-Pool | two Z80 at 3 MHz | AY-3-8910 |
| `valadon_bagman` | Bagman, Super Bagman, Pickin', Botanic, Squash | Z80 at 3.072 MHz | one or two AY-3-8910, TMS5110A (Bagman) |
| `upl_nova2001` | Nova 2001, Ninjakun Majou no Bouken, Penguin-Kun Wars, Raiders5 | one or two Z80 at 3 MHz | two AY-3-8910 |
| `upl_xxmissio` | XX Mission | two Z80 at 3 MHz | two YM2203 |

## What they share (`shared/`)

- `machine.rs` is the cabinet around a board: frames, inputs, picture and sound. A frame starts with
  the vertical blank, and its picture is drawn at its end, from what the RAM holds when the next
  blank begins.
- An interrupt that the program can switch off is only raised if it was on when the blank began. The
  instruction that crosses a frame's end may switch it on a few cycles later: Super Bagman does, and
  has to wait for the next one.
- Where a second processor only listens, it runs after the first one with the list of what it was
  sent. Where two processors share RAM, the one that is behind always goes on, an instruction at a
  time. MAME lets each run for a fixed time (80 us on Raiders5, 167 us on Ninjakun and XX Mission)
  before the other sees what it wrote. Waits between the processors end at other moments there, and
  random numbers that count those waits come out differently.
- The SN76489's outputs only pull one way, and a capacitor (10 Hz is a guess) takes the steady part
  away. MAME's chip plays a tone from power on until the program silences it; here it starts silent.
- The AY-3-8910's levels are measured ones (Peter Sovietov's table), not the even steps of 3 dB that
  its manual draws.

## The boards

**Mr. Do!** The PAL at `U001` guards the title screen. The program asks for a byte next to one in
its own table, and the PAL answers with it. The board's own PAL is not dumped; the Taito sets have
one that is, and its equations are used there.

**Lady Bug.** There is no vertical blank interrupt: the program waits for a status bit, and the coin
switches are the interrupts.

**Mr. Do's Castle.** The processors pass bytes through one latch, and the first one is held by WAIT
until the second has answered. The syncs of the HD46505SP are the interrupts. On Kick Rider MAME
takes the second processor's NMI two cycles late in some cases, by how its time slices fall.

**SNK's 6502 boards.** Music is played by counters that run through ROMs. An explosion is an
SN76477's noise through filters. MAME plays recordings for it, and cabemu makes it from the listed
parts. The MC6845's clock is 705,562.5 Hz; MAME rounds it down, so its interrupt moves by a cycle in
60 frames. The shots of Sasuke vs. Commander and Satan of Saturn are silent: no source says what
makes them.

**UPL's framebuffer boards.** Sprites are drawn into a picture of their own that a game may keep, so
that they leave trails. The YM2203's prescaler is set to 2 by some of the games, and the manual
divides the SSG's clock by 1 then.

**Kyugo.** The text layer's RAM is wider than the picture, and the sprites' places and colours are
in the part that is not seen. Upside down, the rear layer scrolls the other way.

**Sun TVX.** Each processor draws its own bitmap, and PROMs mix them. Speech is the second processor
writing to a DAC. Route 16's MB8841 is not dumped; the checks that it answers are patched as in
MAME.

**Nihon System.** The timer interrupts 120 times a second, and the ones that come while interrupts
are off are one. Free Kick, Gigas and Omega are played with a dial: on a gamepad a stick turns it by
how far it is pushed, the D-pad at MAME's speed for a key, and the mouse as it moves. Perfect
Billiard and Counter Run have a stick. The original program of Counter Run is not dumped, so the set
here is the bootleg that runs on the same board.

**Noma.** A 74LS90 behind the sound processor's clock gives the music its time. Zzyzzyxx's program
needs another count than its schematics say, and gets the one that MAME found. Tri-Pool's cabinet
has eight buttons, of which three only choose the game; here they are also on buttons 1 to 3, and
the match does not read them.

**Valadon.** A PAL16R6 with seven registers steers the guards, and its equations are the dumped
ones. Its inputs are address lines; that the latch at `$A800` stands for them is MAME's finding.
Bagman speaks with a TMS5110A. Each bit of its two ROMs is a phrase of its own, read by a counter
that steps before the chip takes the bit, so the first bit of a phrase is never read. A 16-step PROM
resets the chip three times, clears the counter and gives the command to speak. Squash does not read
its dial: a circuit tells which way it went since the last read, with a rest between two steps, so
only the direction counts and not the speed.

**Nova 2001 and its successors.** The sixteen sprite palettes are the same but for the second
colour, which is another one in each. Ninjakun and Raiders5 add the scroll to the address at which
the processor reaches the rear layer. The schematics put part of Nova 2001's front layer behind the
sprites, which would hide the score at the end of a level; it is drawn in front, as in MAME.

**XX Mission.** Each processor sees its own 4 KiB at `$E000` and the other's at `$F000`. A pixel is
half as wide as high.

## The speech of Vanguard and Fantasy

The chip is a Hitachi HD38880, a PARCOR synthesizer with ten stages, at 8 kHz as far as the data
shows. It speaks from the board's own ROMs with `forge-hd38880`, whose README says what is found and
what is estimated. MAME plays recordings and does not know the ROMs' format. What the ROMs show, the
same in both games:

- The program gives the address of a phrase in five nibbles, the lowest first. Address `$4000` is
  the first byte of the first ROM.
- A phrase is a stream of bits, the lowest bit of each byte first. Each value is also stored lowest
  bit first.
- A frame is 20 ms. Its first 6 bits are the amplitude. 0 is a silent frame and has nothing more; 63
  ends the phrase. Any other frame has 49 bits: the amplitude, a repeat bit (never set in these
  ROMs), 6 bits of pitch (0 is noise, and the value grows with the period), 7 of K1, 5 of K2 and 3
  each of K3 to K10.
- Read that way, 27 of the 28 addresses that MAME lists lead to a phrase that ends at its stop
  code; Vanguard's next phrase follows within a byte. The other one, Fantasy's `$53FD`, lies inside
  another phrase.
- The amplitude is linear, and it is the level that comes out, not the strength of the source: read
  so, an /n/ is 10 dB and an /s/ 19 dB below a vowel. The filter has to be normalized for it.
- All ten coefficients grow with their index, with the sign of the correlation: index 0 of K1 is a
  hiss, the middle a vowel, and the end a nasal.

The values behind the indices are in the chip and in no document that was used here. They can be
estimated. The programs show which phrase belongs to which part of the game, so the sounds of some
phrases are known, and one table for each coefficient has to put the resonances of all of them where
speech has them. `K = sin(a + b x)`, with `x` from 0 to 1 over the indices, does that with the
ranges below (K1 is bent: `x + 0.5 x (1 - x)`). Phrases that were left out of the fit come out as
well as those in it. With the indices reversed, or the sounds of the phrases mixed up, the fit is
clearly worse. The signal that the encoder saw was pre-emphasized with about 0.85.

| | K1 | K2 | K3 | K4 | K5 | K6 | K7 | K8 | K9 | K10 |
|---|---|---|---|---|---|---|---|---|---|---|
| first | -0.88 | -1.00 | -0.93 | -0.79 | -0.55 | -0.67 | -0.40 | -0.41 | -0.17 | -0.37 |
| last | 1.00 | 0.75 | 0.77 | 0.52 | 0.59 | 0.42 | 0.68 | 0.48 | 0.39 | 0.25 |

The pitch's period is taken as its value plus 20 samples at 8 kHz, which is an estimate by the
voices. A person who knows the games judged the speech good.

The program writes the chip's port at `$3400` on Vanguard and `$2400` on Fantasy: four bits of data
and the two strobes. It reads nothing back. A start that comes while the chip talks is not taken, as
in MAME. Vanguard needs that when it starts a phrase in every picture for as long as the ship
touches the energy pod. It also loses a laugh that the program starts a moment before the end of
"Bleak Zone", so the chip may do something else there.

The music of these boards fills half of the output's range by MAME's gains, and the speech would
drown in it and clip. Where the board speaks, its other sounds are at half of MAME's level.
