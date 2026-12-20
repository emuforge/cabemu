# Cave CV1000

The boards of `crates/cab-cv1k/`: the CV1000-B (2004 to 2007) and the CV1000-D (2008 to 2012), which
has twice the main RAM and program flash. They follow MAME 0.289's `src/mame/cave/cv1k.cpp` and the
files it uses ([credits](../../ATTRIBUTION.md)); the processor is forge's own.

| Part | Chip | Where |
|---|---|---|
| Processor | Hitachi SH-3 (SH7709S), 102.4 MHz | `forge-sh3` |
| Main RAM | 8 or 16 MiB SDRAM, 32 bits wide | `board.rs` |
| Program | 2 or 4 MiB flash, 16 bits wide | `board.rs` |
| Graphics and settings | Samsung K9F1G08U0M, 128 MiB NAND flash | `nand.rs` |
| Video | a blitter in an Altera Cyclone EP1C12, with 64 MiB of video RAM | `blitter.rs`, `blend.rs` |
| Sound | Yamaha YMZ770C-F at 16.384 MHz, 8 MiB flash | `ymz770.rs`, `amm.rs` |
| Clock and settings | Epson RTC-9701 with a 4 kbit EEPROM | `rtc.rs` |

The screen is 320 by 240 at 60.024 Hz. The blanking interrupt is the processor's `IRQ2`.

## Memory map

| Address | What |
|---|---|
| `0x0000_0000` | program flash |
| `0x0C00_0000` | main RAM |
| `0x1000_0000` | NAND flash: data, command, address |
| `0x1040_0000` | YMZ770: register number, data |
| `0x10C0_0001` | RTC-9701: data in and out, clock, select |
| `0x1800_0000` | blitter |
| port C | service, test, coins, starts |
| port D, port L | player 1, player 2: stick and four buttons |
| port E bit 5 | flash ready |
| port F bit 1 | test switch |

## Processor time

The games use all of the processor in heavy scenes, so what it does in a frame decides when
they slow down. Instruction times come from Hitachi's programming manual, and the cache (16 KiB, 4
ways, 16-byte lines, write-back) is followed line by line. What the bus takes comes from how the
games set the bus state controller: a 51.2 MHz bus; SDRAM with a row-to-column delay, a CAS latency, a
write recovery and a precharge of two cycles each, so 16 processor cycles to fill a line; three
waits for the 8-bit area of the flash; ten for the blitter's registers.

MAME models the cache and waits too, from its own sources. In traces of the same game frames of
Mushihimesama in play, the instructions that both run equally often took 922,604 cycles here and
938,291 in MAME at one point (1.7% fewer), and at another all the work of three frames took 2,695,492
against 2,655,038 (1.5% more). The two differ on purpose in two places:

- **Flash DMA.** A byte from the NAND flash takes 18 processor cycles here: a read with three
  waits, an idle cycle and a write to SDRAM, as the registers are set. MAME's transfers take 2,
  less than one bus cycle each for the read and the write. Loading takes longer here.
- **The copy at power-on.** The program flash is 16 bits wide with ten waits, so the copy to RAM takes
  longer than in MAME, which reads 32 bits at once.

What a player sees of all this is the frames a game drops. In the same 4,300 game frames of scripted
play the drops come in the same scenes: 263 here and 238 in MAME in Espgaluda II, 103 and 96 in
Deathsmiles, 463 and 504 in DaiFukkatsu, 409 and 385 in Futari Black Label. Neither is a measurement of
the board.

The blitter taking main RAM away from the processor while it fetches its list is not modelled, here or
in MAME.

## The blitter

The processor leaves a list in main RAM, writes its address to `+08` and starts it at `+04`; `+10` bit 4
says that the chip is done. Operations are uploads (`0x2`: pixels from main RAM), draws (`0x1`) and
clipping (`0xC`). Pixels are ARGB1555, and bit 15 says that a pixel is drawn. `+14` and `+18` place the screen
in video RAM, `+40` and `+44` the clipping window, which the chip exceeds by 32 pixels on each side.

A draw multiplies the source by a tint, then adds source and destination, each times a factor:
alpha, the source, the destination or 1, or 1 minus one of them. Levels have five bits,
products are divided by 31 and rounded down, and everything is limited to 31.

The list is drawn at once, and the chip stays busy for as long as the real one would. Its time is the
one in MAME's source, which rests on buffi's measurements of the board
(<https://buffis.com/docs/CV1000_Blitter_Research_by_buffi.pdf>):

- a clock of 13 ns moves four pixels: the source is read, the destination read and written;
- each 32 by 32 pixel row of video RAM opened costs 6 clocks for the source and 31 for the
  destination, and each sprite 12 more;
- uploads take a 20 ns clock for each longword of main RAM;
- 64 bytes of operations that draw nothing take 700 ns to fetch;
- every 63.6 us, reading a line for the screen holds everything up for 2.16 us.

Two things differ from MAME's source, and no supported game was seen to use either. MAME adds the
red source term to all three colours when the destination is multiplied by itself; here each colour has
its own. MAME leaves out a sprite whose source runs past the right edge of video RAM; here the
address wraps, as its 13 bits do.

A colour goes out with its upper three bits repeated below its five, so white is 255. MAME leaves
them 0, and its white is 248: `reference play --colour-bits 5` compares what both have.

Drawing could move to a thread of its own, as in MAME: the list is copied, and the processor sees only
the busy bit. Savestates, uploads and the screen would have to wait for it.

## Sound

Eight channels play blocks of AMM, MPEG audio layer II with a header of Yamaha's own, at 16 kHz. Eight
sequencers read register writes and waits from the sound ROM, which is how the music is made. The board
connects the right output only. Level and spectrum up to 3 kHz agree with MAME within half a decibel over minutes of play. Above
that MAME's output falls off by up to 2 dB towards 8 kHz and has mirror images beyond it, 17 to 21 dB
stronger than here: its resampler interpolates, and cabemu's is band-limited.

## What is saved

The EEPROM, and each 132 KiB block of the NAND flash that is not as in the dump, are a game's saved data
(`CV1KNV01`, the 512 bytes of the EEPROM, then each block after its number). Some games write one such
block on their first start; the others only use the EEPROM. The clock starts at noon on 1 January
2005 at each power-on, as the core reads no clock: Ibara's garden shows that time.

## Comparing with MAME

`cabemu-dev reference play` ([how](../development.md#comparing-with-mame-cabemu-dev-reference))
compares the games by their own frames. The offsets in main RAM:

| Set | Frame count | Random state |
|---|---|---|
| `mushisam` | `049B70` | `1C6DA0` |
| `espgal2` | `051040` | `1B6094` |
| `deathsml` | `051040` | `1CB8A4` |
| `ddpdfk` | `1D1494` | `3E2EFC` |
| `dfkbl` | `1D1494` | `3EF59C` |
| `dsmbl` | `1D1494` | `3B5F18` (seeded again at the start of a game) |
| `akatana` | `1D1494` | `31AAA4` |
| `ddpsdoj` | `1D1494` | `31D758` |
| `futari15` | `051040` | `1ED590` |
| `futaribl` | `051040` | `1E3EB8` |
| `pinkswts` | `4AE8B4` | `19E08C` |
| `mmpork` | `4EA41C` | `1C3328` |
| `ibara` | `286298` | |
| `ibarablk` | `2B039C` | |
| `mushitam` | `0499A0` | |

`pinkswts` and `mmpork` load from the flash while they play and move some things by the count of
blanks (`002310`), so the two emulators' games part after a while. Set the random state early, before a
game fills its tables from it: at count 10, but for `dsmbl`.
