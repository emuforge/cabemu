# Racing and sports boards

The boards of `crates/cab-racers/`.

| Board | Games | Processors | Sound |
|---|---|---|---|
| `namco_polepos` | Pole Position, Pole Position II | Z80 and two Z8002 at 3.072 MHz | eight wavetable voices, the engine's samples, 52XX speech, 54XX noise |
| `tatsumi_tx1` | Buggy Boy, Buggy Boy Junior, TX-1 | two 8086 at 5 MHz, arithmetic unit, Z80 | two YM2149 or an AY-3-8910, engines from a timer, tyres |
| `leland` | Cerberus to Asylum, with Super Off Road, Quarterback, Pig Out, Ataxx, Danger Zone, Indy Heat | two Z80 at 6 MHz, from Redline Racer on an 80186 at 8 MHz for the sound | AY-3-8910 and two DACs, or DACs alone, or with a YM2151 |
| `taito_68020` | Super Chase, Chase Bombers, Ground Effects, Under Fire | 68EC020 at 20 MHz, a 68000 at 16 MHz in two | Taito's Ensoniq board: 68000, ES5505, ES5510 |
| `taito_topspeed` | Top Speed | two 68000 at 8 MHz, Z80 | YM2151, two MSM5205 |
| `lockon` | Lock-On | three V30 at 8 MHz, Z80 | YM2203 |
| `tatsumi_aba011` | Cycle Warriors, Big Fight | two 68000 at 12.5 MHz, Z80 | YM2151, MSM6295 |
| `namcofl` | Final Lap R, Speed Racer | i960KA at 20 MHz; a stand-in for the C75 (M37702) | C352 (silent) |
| `amspdwy` | American Speedway | two Z80 at 3 MHz | YM2151 |
| `sprint4` | Sprint 4 | 6502 at 756 kHz | discrete: motors, tyres, crashes |
| `sprint1` | Sprint 1 | 6502 at 756 kHz | discrete: motor, tyres, crashes |
| `sprint8` | Sprint 8 | 6800 at 1 MHz | discrete: motors, crashes, tyres |

Every driving game uses one layout for the gamepad (`cab_board::drive`): the left stick steers, R2 is
the gas, L2 the brake, R1 and L1 the gears.

## Pole Position (`polepos.rs`)

The Z80 runs the game's inputs and sounds, and the two Z8002s the road and the cars. They share the
video RAM; the Z80 sees the low byte of each word. Each runs a line of the picture in turn. The
Z80 starts the Z8002s through a latch, and its interrupt comes at lines 64 and 192.

**The Z8002** is `forge-z8000`. Its cycle counts are the Zilog manual's. With MAME 0.289's counts put
in their place (it charges no time for a shift's bits, `LDM`'s registers or an interrupt's entry),
both games run in step with it: work RAM, every picture and the sound's timing, in attract mode and
through a whole race. One thing stays apart: MAME's `DAB` makes `C6` of `29` plus `37`, so its score
gains now and then, while 129 and 737 are 866 here.

**The chips behind the 06XX** (`namco_io.rs`, and `namco52.rs` and `namco54.rs` in `cab-golden`) are microcontrollers with Namco's own
programs. None is needed, and none was read: they are written from what they do at their pins.

- 51XX: credits, buttons and DIP switches. It looks at its switches as the vertical blank ends and
  answers with what it saw one blank before; a button's edge shows one later still. The game presses
  the start button itself, through the latch, half a second after the coin.
- 52XX: speech from ROM, at 4 kHz. The ROM starts with a table of addresses, each byte plays
  its low nibble first, and a sample ends at the next one's paragraph.
- 53XX: it counts the wheel's pulses, 2 in a millisecond at the most, and passes the DIP switches on.
- 54XX: two noises and a tone, whose loop, shift registers and envelopes are described in
  `namco54.rs`. The game uses a noise for the explosion and the tone for the tyres. The loop stands
  still while a command's parameters come, and the game sends six bytes every 8 ms.

**The steering wheel** has no middle. The game moves the car aside as the wheel turns, so the stick
sets how fast it turns and not where it stands: a stick let go goes straight on, and a bend
takes a push as long as it lasts. The game takes no notice of a wheel that turns by 12 or more of its
256 steps in a frame.

**Sound** differs from MAME in two places, where the board's parts say otherwise:

- The engine goes through three filters of 150 Hz, 425 Hz and 950 Hz. MAME computes them for 48 kHz
  and runs them at 24 kHz, which puts each an octave lower. With that done here the engine is the
  same as MAME's; without it, it is as bright as its resistors and capacitors make it.
- The speech's amplifier works around 2 V and reaches from 0 V to 3.5 V. MAME cuts all that is below the
  2 V, half of the wave.

Pole Position II has a multiplier on the first Z8002's bus, which answers with the product of the
two bytes before.

## Buggy Boy and TX-1 (`tx1.rs`)

Both cabinets have three monitors side by side, and cabemu shows one picture of 768 by 240 in their
shape, four units wide and one high. Buggy Boy Junior is the upright with one monitor.

The first 8086 runs the game and the second the road's geometry; a latch tells one that the other is done,
and the second waits for it with `WAIT` on its `TEST` pin. **The 8086** is `forge-v30`'s, written from
Intel's manual: a word at an even address takes one bus cycle. MAME 0.289 charges it the 8088's clocks
(`PUSH` 15, `POP` 12, `RET` 20), so a frame's work ends at another place there and the games part by a
frame here and there. Registers are the same through the game's start-up, and the pictures are the same
where the games are at the same frame.

**The arithmetic unit** (`tx1_math.rs`) is an SN74S516 multiplier and divider with a sequencer of PROMs that
feeds it from ROM and RAM as the second 8086 reads its window. TX-1's and Buggy Boy's
sequencers differ. Only reads of the window itself step it, and not program fetches of its mirrors.

**The picture** (`tx1_video.rs`) has a character layer, the road and objects of scaled tiles. The road is
drawn by line from slices of the road RAM. Each of a colour's bits drives a resistor from a TTL output.

**The wheel and the pedals** go through the sound board: its Z80 reads four bits of each and adds up how
they change. The games keep the wheel's place, steer up to 55 (Buggy Boy) or 56 steps (TX-1) from the
middle, and move the middle along when it goes on. So the stick sets the wheel's place, and held at its
end it goes on by a step a frame, which turns through Buggy Boy's courses. A pedal goes from 0 to 20 and
moves by at most 5 a frame, as a jump of 8 or more reads as one the other way.

**Sound.** Port B of TX-1's AY-3-8910 sets how loud the chip is in the middle speaker, and cabemu folds that
speaker into both sides. MAME puts the same gain on the engines instead, which are a half louder there.

MAME gives Buggy Boy 289 lines, though the game sets its CRTC to 288; cabemu follows MAME.

## Cinematronics and Leland (`leland.rs`)

The master Z80 runs the game and the slave draws, into one bitmap of 320 by 240 by 4 bits that both reach
through ports. The last 4 KiB of the bitmap's memory do not show: the two leave each other messages there. The
master's latch resets the slave and gives it interrupts, and a port says whether the slave is halted. Behind the
bitmap lies a background of characters, which a PROM lays out and, from Ataxx on, RAM.

The boards differ in where the master's ports lie, how its banks are chosen and how its ROMs' address lines are
crossed; `SPECS` has each game's. With the master's interrupt on every sixteenth line and the bitmap drawn line
by line as the beam passes, Pig Out and Cerberus run in step with MAME 0.289, RAM and pictures, and a race of
Super Off Road is the same in both but for the money bags, which are random.

**The 80186** is `forge-v30`'s, with its timers, DMA channels and interrupt controller (`i80186.rs`), from
Intel's manual. It plays samples and music: 8254 timers give each DAC its pace, two DACs are fed by DMA and the
program polls the others. Every write to the DACs in Super Off Road is the same as in MAME, in value and order.
Redline Racer has the 80186's registers in memory and the later boards among the ports.

**The first boards' sound** is an AY-3-8910, whose three channels meet at a resistor, and two DACs that take a byte
each from the bitmap's blank at every line. Port A of the AY-3-8910 also chooses the background's bank. The later
boards keep the chip for that port alone.

**Controls.** Super Off Road, Indy Heat and Redline Racer have wheels without a middle, so the stick sets how fast
they turn. Danger Zone and Viper have a sight that a ball moves; here it stands where the stick, the mouse or a
finger points, as a light gun's does. Quarterback has the offense's controls on the left and the defense's on the
right, and tells its players to change places: a player who is alone has both. The sprung stick that throws the ball
is the right stick.

Known differences: MAME plays the boards with an 80186 and an AY-3-8910 at half the level of the others, and so
does cabemu. Demos whose teams or players are random show others than MAME's.

## Taito's 68020 boards (`taito020.rs`)

Super Chase, Chase Bombers, Ground Effects and Under Fire share a board: a 68EC020 at 20 MHz, a TC0480SCP with
four zooming layers and text, a TC0620SCC under it (a TC0100SCN of six bits a pixel: four from one ROM and two
from another), zoomed sprites that a map in ROM puts together from tiles of 16 by 16, and Taito's Ensoniq sound
board (`taito_en`). Super Chase has the devices at other addresses, which `place` moves onto the others' map.
Super Chase and Chase Bombers add a 68000 at 16 MHz that works out the road in RAM shared with the 68020; the
68020 holds it in reset by a bit of its control word.

The wheel, the pedals and the volume knob are read through an ADC0809, whose end of conversion is an interrupt;
the rest through a TC0510NIO, with the EEPROM on its fourth port. Under Fire's two guns are read as two longs.
Chase Bombers sets its priorities in a TC0360PRI; the others have them fixed. Ground Effects shows a mirror through
its text layer, which MAME draws as a rectangle, and so does cabemu.

Ground Effects' gas pedal rests at the top of its range: the car goes at 0. MAME's port rests at 0, so in MAME
the car does not move with its default inputs.

The sound board sets its volume with an MB87078, which counts twice, on the ES5505 and on the effects chip, as
in MAME, whose source is unsure of it too.

The ROM and the 68020's RAM are declared pure to `forge-m68020`, which passes the games' idle loop (a counter in
RAM, raised and compared with a limit until the next interrupt) without stepping each pass.

## Top Speed (`topspeed.rs`)

Two 68000s at 8 MHz share 64 KiB: the first runs the game and the second reads the controls through a TC0040IOC
and drives the cabinet's motors, whose board answers with a number that changes at every look. Two PC080SN draw the
scenery and the road; each line of the road's two layers recolours its pixels by a word of the first 68000's RAM,
which makes the lines and the ground move. The sprites are made of 128 chunks of 8 by 16 each, from a map in RAM.

The Z80 has a YM2151, whose CT pins bank its ROM, and two MSM5205: the first at 8 kHz, the second paced by a Z80
CTC's first channel, at every second end of its count. It loops the engine's sample at the end of its 4 KiB. Each
of the four outputs has its own volume, written by the Z80. The pedals give three bits of Gray code.

## Lock-On (`lockon.rs`)

Three V30s at 8 MHz: one runs the game, one fills the ground's list of lines and one the objects' list. The first
holds the others' buses to reach their memory through windows that its control register banks, and a Z80's. At the
start of every frame the board draws the scenery, the ground and the objects into one of two frame buffers of
512 by 512, and the next frame shows it, turned and shifted by two pairs of counters with sums whose carries move
them, under the text and a head-up display of 1-bit tiles. When the ground's list ends, the ground's V30 gets an
interrupt and the objects' V30 is let out of its `POLL`. The main V30's interrupt comes at the CRT controller's
cursor, at the last line.

The objects' palette RAM is written through the objects' V30 while a bit is set: the first object in the list
names the palette. A pixel of colour 255 is a shadow, which does not fall on the sky. Colours above 1024 are
copies of the palette's that the main V30 picks.

The Z80 has a YM2203, whose first tone channel goes straight out and the rest through two volume networks of four
resistors each. The stick and two of the buttons are read through an M58990 converter; the fourth input fires the
missiles, though MAME names the third one so.

## Tatsumi's ABA-011 board (`cyclwarr.rs`)

Cycle Warriors and Big Fight: two 68000s at 12.5 MHz that share 64 KiB, four tilemaps of 8 by 8 tiles in two
banks of RAM that also hold their scroll tables, and the TZB315's sprites. A tile's three bits pick one of eight
colours from its own entry in a table in ROM, and it is clear only where both are 0. Each line of a layer may have
its own scroll, and a page register keeps the maps from wrapping; Cycle Warriors' road layer also picks a colour
bank by line. Tiles with their top bit set stand in front of the sprites.

The TZB315 builds a sprite from a table in its ROMs, line by line, of 8 by 8 tiles from two banks, scaled. Its
colours go through tables at the end of the same ROMs to the palette's second half; colour 255 is a shadow, which
halves what is under it. The sprites are drawn twice: once to mark the shadows, before the layers behind them, and
once for their colours.

The second 68000 is held by a bit of a CXD1095's fifth port, which is an output only once its direction is set.
The sound is a Z80 with a YM2151 and an MSM6295, whose busy bits the games read inverted; a command is an NMI.

## Namco System FL (`namcofl.rs`)

Final Lap R and Speed Racer: an i960KA at 20 MHz (`forge-i960`), with the video of Namco's NB-2: the C123's
tilemaps, the C169's two layers that turn and zoom, the C355's sprites and the C116's palette and clip, all
`cab-namco32`'s. The C169 is wired its own way here: eight colour banks, the per-line registers on its first
layer, and the whole map of 4096 pixels, which wraps or not by a bit of the layer. A register of the board puts
the RAM at 0 and the program ROM at 0x10000000, or the other way round as at power on.

The three interrupt pins (the network's at line 226, the raster's at the line the C116 names, the blank's at line
224) give vectors 0xF0, 0xE8 and 0xE0. The i960 clears each line by a write to the board's registers.

The C75, an M37702 with its own program in the chip, reads the controls and plays the C352. Its program
is not here and was not read or watched, nor was MAME's C75 while it ran. A stand-in in the board
(`namcofl_c75.rs`) writes, once a frame, what the i960 reads of the C75's part of the 32 KiB they share
(0x30284000 to 0x3028BFFF on the i960's side, little-endian; the C75 sees it at 0x4000). It rests on the
two games' i960 programs: which addresses their code reads and writes, from which routines and how often,
and what it does with the values, found by logging the i960's accesses there and reading its code around
them; on MAME 0.289's `namcofl.cpp` for the map and the wiring; and on the games' own test screens, which
showed each guess right. Offsets are from 0x30284000:

| Offset | What the i960 finds there | Rests on |
|---|---|---|
| 0x6000 bit 7 | set while the C75 writes the controls: Final Lap R waits at power on until it is set, Speed Racer reads the controls once it is clear | both games' code; that it is set once a frame for a moment is a guess they bear out |
| 0x6000 bits 2 and 3 | the test switch and the service button, set while on | both games' switch tests and test menus |
| 0x6003 | the panel's switches, set while on: bit 4 the gear lever in High, bit 5 freezes the picture | Final Lap R's switch test (SHIFT) and its main loop |
| 0x6005 | the cabinet's buttons, set while pressed: Speed Racer's jump and start (bit 7), A (bit 5), B (bit 6) and C (bit 4), which also move through its test menu; in Final Lap R bit 7 freezes the game | Speed Racer's switch test and test menu, Final Lap R's main loop; MAME's input ports named the bits first |
| 0x6009 bits 6 and 7 | the two DIP switches, both off; the first is also the test switch | both games' switch tests |
| 0x600A + 2n | the A/D converter's channel n, eight bits: the wheel on 5 (0x80 ahead, higher to the right), the brake on 6, the gas on 7 (0 released); the others read 0xFF | both games' input routines and switch tests; the channels and the levels at rest from MAME's wiring and the calibration in the sets' NVRAM |
| 0x601E, 0x6020 | coins counted at the first and second slot, 16 bits; the games take a change as a coin | both games' coin routines; a count only on a switch's closing is a guess |
| 0x60B8 bits 5 and 4 | the first and second coin switch as they are, low while closed | both games' switch tests |

The i960 also writes there: 0xFF to 0x6001 while it waits for the blank, its coin totals or a coin's pulse
at 0x6026 and 0x6028, outputs at 0x602E to 0x6030, and the sound's commands (from 0x0000, 0x6035 to 0x6043
and 0x7000). The stand-in leaves these alone, as no sound is played. Final Lap R's gas pedal starts it,
so Start presses the gas there; Speed Racer's Start is its jump.

The games were compared with MAME 0.289 running its sets, by pictures, with the same coins and controls
in both. Speed Racer is the same in attract mode, through the coins, the start and the choice of car, and in
the race the cars, the speed, the time and what each control does stay with MAME's, but for the C169's
layers in places (MAME notes its own as wrong for this game). Final Lap R starts four frames earlier than
in MAME, as the stand-in is ready at once, and in play sees a control at times a frame before MAME's C75
passes it on, whose 60 Hz is not the screen's; otherwise the coins, the start, the choice of course and the
race go as in MAME.

## American Speedway (`amspdwy.rs`)

Two Z80s at 3 MHz in step: the first runs the game and reads the tracks' layouts from a ROM on its I/O
ports, the second plays the YM2151, whose status the first reads too. One tilemap of 2-bit tiles, laid out by
columns from the bottom, and 64 sprites. Each wheel reports the size and way of its last turn, a count that
the stick moves by its lean, up to 16 a frame.

## Sprint 4 (`sprint4.rs`)

A 6502 at 756 kHz, a playfield of 1-bit characters, four cars of 12 by 16, and NMIs at lines 32, 96, 160
and 224. The wheels and gear levers are read through comparators against a 4-bit latch: a wheel by two
flip-flops, its count's fifth bit and the way it last turned. A car collides when one of its pixels lies on
a lit pixel of the playfield. The motors, tyres and crashes are discrete circuits, built from
`cab-golden2`'s parts as Super Bug's are: a motor's speed sets a current-controlled 555 whose output a 7492
counts, the noise of a shift register gives the crash and, through a Schmitt trigger, the tyres. Cars 1 and
2 are on the left, 3 and 4 on the right.

## Sprint 1 (`sprint1.rs`)

Sprint 2's board with one driven car: a 6502 at 756 kHz, a playfield of characters 16 pixels wide and 8 high (each
of 8 pixels shown twice), and four cars, of which three drive themselves. An NMI comes at each blank unless the
service switch holds it. The wheel reports the way it last turned; the gear lever's first three positions are
lines that the program reads, and the fourth is none of them. A driven car's collision says whether one of its
pixels lay on black or another car, and whether on white. The motor, tyres and crash are the same discrete
circuits as Sprint 4's, for one car and to one speaker.

## Sprint 8 (`sprint8.rs`)

A 6800 at 1 MHz, sixteen cars (eight to drive, eight drones) and one playfield map read two ways: as the
picture, and as the lines that cars collide with. At each blank the board finds where a car lies on such a line,
and the last place found, in the beam's order, becomes an interrupt when the beam reaches it in the next frame,
with the car's number to read; a latch bit lets it through and clears it. Teams change the cars' colours. The
wheels report whether and which way they turned, a sixteenth of a turn at a time. The front end has four
players, so the other four cars stay with the drones.

The sound is the first of the cabinet's four speaker pairs, as MAME plays it: cars 1 and 2 with the crash and
tyres. Each motor is a 555 whose control voltage its car's motor line raises slowly, triggering a one-shot
whose pulses a band-pass shapes; the crash is the noise of a shift register under an envelope that each crash
starts. Its level follows MAME's; the crash is brighter than MAME's.
