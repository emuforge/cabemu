# Racing and sports boards

The boards of `crates/cab-racers/`.

| Board | Games | Processors | Sound |
|---|---|---|---|
| `namco_polepos` | Pole Position, Pole Position II | Z80 and two Z8002 at 3.072 MHz | eight wavetable voices, the engine's samples, 52XX speech, 54XX noise |
| `tatsumi_tx1` | Buggy Boy, Buggy Boy Junior, TX-1 | two 8086 at 5 MHz, arithmetic unit, Z80 | two YM2149 or an AY-3-8910, engines from a timer, tyres |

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
