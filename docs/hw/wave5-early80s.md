# Gottlieb, Stern Berzerk and Punch-Out!!

The boards of `crates/cab-early80s/`.

| Driver | Board | CPU | Sound |
|---|---|---|---|
| `gottlieb` | Gottlieb's 8088 board: Q*bert, Faster Harder More Challenging Q*bert, Q*bert's Qubes, Mad Planets, Krull, Curve Ball, Insector, Tylz, Argus | 8088 at 5 MHz | 6502, RIOT, 8-bit DAC; a Votrax SC-01 on the first two |
| `gottlieb` | the same with the second sound board: Screw Loose, The Three Stooges, Video Vince, Wiz Warz | 8088 at 5 MHz | two 6502s, two AY-3-8913s, SP0250, DAC |
| `punchout` | Nintendo CHP1: Punch-Out!!, Super Punch-Out!!, Arm Wrestling | Z80 at 4 MHz | RP2A03, VLM5030 |
| `berzerk` | Stern: Berzerk, Frenzy, the first Moon War | Z80 at 2.5 MHz | S14001A, MC6840 with a noise register |

## Gottlieb

### The 8088

`forge-v30`'s `I8088` counts the manual's clocks, four more for each word on its 8-bit bus, and the
waits that a 4-byte prefetch queue causes. MAME's takes fewer: it has no fetch waits, words cost more
on the stack only, a near call takes no more than on an 8086, and an interrupt none at all. On Mad
Planets, Tylz, Q*bert's Qubes, Insector, The Three Stooges and Video Vince the two therefore start a
demo some frames apart, with other random numbers. With MAME's counts put into this core for a
test, every instruction of Video Vince's start has the same cycle, its work RAM is the same frame by
frame, and the pictures of Mad Planets, Tylz, Insector and the last two are the same as MAME's.

### Q*bert's stick

The cabinet has a four-way stick turned by 45 degrees. The pad reads so:

- a corner of a stick or a D-pad is its hop, at once;
- a straight direction has no meaning on the cabinet. Held for three frames, it is the stick turned
  back: up is up-right, right is down-right, down is down-left, left is up-left. The frames keep a
  thumb that rolls onto a corner from hopping the wrong way. What is left of a corner that was held
  goes on as that corner;
- L1, R1, L2 and R2 are the four hops by their place, and so are the four face buttons.

Tylz has the same stick and the same reading, with the face buttons to fire.

### The other controls

Wiz Warz has a knob that walks the wizard along the wall and a stick that hurls bolts: the left stick
or the D-pad is the knob, and the right stick or the face buttons the stick. Curve Ball has no start
buttons: a batter's button starts a game for one, so Start is one.

### Speech and the knocker

No dump of the SC-01's own ROM is used or asked for. `forge-votrax` has the 64 phonemes as sources,
formants, closures and glides, fitted to what MAME's SC-01 says, watched from outside, for each of
them and for many pairs. The second sound board's SP0250 is a port of MAME's. Where a phrase of Faster Harder More
Challenging Q*bert drives MAME's SC-01 to its lowest level, where it stays for a second or longer,
this one speaks on. When the program changes the clock and interrupts a phoneme at the same
moment, MAME's chip asks for the next one later, by the interrupted one's rest; here the new
phoneme takes its own time. Q*bert picks its curses by when the chip asks, so they differ from then on.

The knocker in Q*bert's cabinet is a solenoid that hits the wood. MAME plays a recording if it
has one; here it is a synthesized knock.

## Punch-Out!!

The cabinet has two monitors, one above the other, and the picture is both: 256x224 twice. The
upper one shows the big portraits and the score, the lower one the ring with its two big sprites.

- **2A03** (`forge-rp2a03`, with `forge-6502`): sounds only in the right channel, as the cabinet
  has an amplifier for each chip. An unused triangle generator rests at zero.
- **VLM5030** (`forge-vlm5030`): its tables, speeds, glides and phrase table were measured with speech
  data made for it, and the games' own phrases give MAME's samples until the first noise, which MAME
  draws at random. The ten-bit output is used at full scale, each sample held and smoothed by a
  low-pass at 4.1 kHz, as MAME's output rolls off. A phrase is taken as ST falls, also when ST rose
  before a reset, which Arm Wrestling's first coin needs. In MAME the last fade sounds again in
  every further frame of silence, and stops short at a phrase's end; here it is heard once, whole.
- **Security**: Super Punch-Out!! has a Ricoh RP5C01 whose clock does not run, used as a RAM with
  bits missing, and a blank RP5H01 PROM behind a counter. The game keeps counters of play in it.

## Stern Berzerk

- **Picture**: one bit a dot, 256x224, in 8 KiB that are work RAM too. Each 4x4 dots have one of 16
  colours: red, green, blue and intensity, with the levels of a Wells-Gardner monitor.
- **Magic RAM**: writes to the picture's second address go through a shifter, a mirror and two
  74181s in their logic mode, and a flip-flop notes when dots meet dots.
- **Interrupts**: two interrupts and eight NMIs a frame, on fixed lines. An instruction that closes
  the NMI's gate while the NMI comes does not stop it.
- **Speech** (`forge-s14001a`): a latch gives volume and clock, 19.5 to 34.7 kHz, and
  the program changes the clock from word to word.
- **Effects**: three 6840 timers, each with a volume, counted by the E clock or by a 128-stage shift
  register. Port of MAME's.
- **Moon War** has a dial that counts 16 bars round and a bit for its direction. The left stick, the
  D-pad or a mouse turns it.

An NMI that comes while the Z80 acknowledges an interrupt is taken at once here, and in MAME after the
handler's first instruction.
