# Space Invaders (`mw8080bw`) Hardware

Midway's 8080 black-and-white raster platform (Taito / Midway, 1978) pairs an Intel 8080A CPU with a 1-bit-per-pixel raster framebuffer, a Fujitsu MB14241 hardware barrel shifter, and a discrete analog sound board.

## System Overview

| Subsystem | Specification |
|---|---|
| Driver ID | `mw8080bw` |
| Master Clock | `19.968 MHz` crystal |
| CPU | Intel 8080A (`forge-i8080`) at `1.9968 MHz` (`19.968 MHz / 10`) |
| Frame Timing | `320 x 262` at `4.992 MHz` pixel clock (`~59.541985 Hz`, `33,536` CPU cycles/frame) |
| Interrupts | Mid-screen `RST 1` (`0x0008`) at scanline 96; VBLANK `RST 2` (`0x0010`) at scanline 224 |
| Display | `256 x 224` native 1bpp bitmap rotated `270` degrees (`224 x 256` portrait) with cellophane overlay |
| Hardware Assist | Fujitsu MB14241 16-bit barrel shifter on I/O ports 2, 3, and 4 |
| Audio | Discrete analog circuit channels driven by output ports 3 and 5 |

## Memory Map

Address line `A15` is not decoded on the standard Midway 8080 PCB, wrapping the 64 KB CPU address space into a 32 KB window (`address & 0x7FFF`):

| Address Range | Size | Mapping |
|---|---|---|
| `0x0000` - `0x1FFF` | 8 KB | Program ROM (four 2 KB ROMs `H`, `G`, `F`, `E`) |
| `0x2000` - `0x23FF` | 1 KB | Work RAM |
| `0x2400` - `0x3FFF` | 7 KB | 1bpp Video RAM (`224` scanlines x `32` bytes/line) |
| `0x4000` - `0x5FFF` | 8 KB | Optional upper ROM space (`0xFF` when unpopulated) |
| `0x6000` - `0x7FFF` | 8 KB | Mirror of RAM (`0x2000` - `0x3FFF`) |

## I/O Ports and MB14241 Shifter

The Intel 8080 lacks multi-bit shift instructions, so the board exposes a Fujitsu MB14241 barrel shifter on I/O ports `2`, `3`, and `4`. Port decoding masks `port & 0x07`:

- **Reads (`IN`)**:
  - Port `0` (`IN0`): Hardware DIP/upright input port (bit 3 high; bits 4 - 6 mirror Player 1 fire, left, and right).
  - Port `1` (`IN1`): Bit 0 = Coin 1 (active-low), bit 1 = 2P Start, bit 2 = 1P Start, bit 3 = high, bits 4 - 6 = Player 1 fire, left, and right.
  - Port `2` (`IN2`): Bits 0 - 1 = lives DIP (`0` = 3 lives), bit 3 = bonus life DIP (`0` = 1500), bits 4 - 6 = Player 2 controls (or mirrored Player 1 controls in upright cabinets), bit 7 = display coinage.
  - Port `3`: Shifted 8-bit result `((shift_data >> shift_count) & 0xFF)`.
- **Writes (`OUT`)**:
  - Port `2`: Latches the inverted 3-bit shift count `shift_count = !data & 0x07`.
  - Port `3`: Sound control port 1 (bit 0 = saucer loop, bit 1 = player shot, bit 2 = player explosion, bit 3 = invader hit, bit 4 = extended play tone, bit 5 = audio amplifier enable).
  - Port `4`: Shifts a new byte into the 15-bit register `shift_data = (shift_data >> 8) | ((data as u16) << 7)`.
  - Port `5`: Sound control port 2 (bits 0 - 3 = 4-note fleet march triggers, bit 4 = saucer hit, bit 5 = cocktail screen flip).
  - Port `6`: Watchdog timer reset.

## Video and Cellophane Overlay

Each byte in `0x2400` - `0x3FFF` encodes 8 horizontal pixels LSB-first (`bit 0` is the leftmost pixel of the 8-pixel group in native horizontal scan order). The monitor is mounted `270` degrees clockwise (`90` degrees counter-clockwise) so native `(x, y)` maps to upright portrait `(ux = y, uy = 255 - x)`.

To replicate the original Taito / Midway upright cabinet's tinted cellophane strips placed over the monochrome CRT, lit pixels are tinted by upright screen region:

- `uy` in `32..62`: Red (mystery saucer band)
- `uy` in `184..240`: Green (bunkers and player laser base)
- `uy` in `240..256` with `ux` in `16..134`: Green (reserve lives icons)
- All other lit pixels: White (scores, invaders, and credits)

## Interrupts and Discrete Audio Hardware

The CRT timing chain generates two maskable interrupts per frame:

1. `RST 1` (`0xCF`, vector `0x0008`) at scanline `96` (`12,288` cycles from frame start), allowing the game to update the bottom half of the display while the electron beam is in the upper half.
2. `RST 2` (`0xD7`, vector `0x0010`) at scanline `224` (`28,672` cycles from frame start, VBLANK), allowing the game to update the upper half without tearing.

Space Invaders uses dedicated discrete analog sound circuits driven directly by I/O ports `3` and `5`. `cab-drivers` models the PCB's analog circuitry at `44,100 Hz` (with cycle-accurate catch-up on every port 3 and port 5 write), ported from audited BSD-3-Clause MAME `mame0289` (`mw8080bw_a.cpp`, `sn76477.cpp`, and `disc_*.hxx`):

- **Mystery Saucer (TI SN76477, Port 3 bit 0)**: Active-low pin 9 inhibit, SLF triangle oscillator (`120k`, `1 uF`, `~7.23 Hz`, `0.33 V` to `2.37 V`) driving the SLF-modulated VCO (`8.2k`, `0.1 uF`, `~780 Hz` to `5.33 kHz`, 50% duty), mixer mode 0, amplifier resistors `Ra = 56k`, `Rf = 10k`, clipped to `0.715 V..3.51 V` around `2.57 V`.
- **Shared Noise Generator (Midway 17-bit LFSR)**: Clocked at `7,515 Hz`, reset value `0x1FFFF`, XOR feedback taps on bits `4` and `16`, output tap on bit `12` (`0..12 V`).
- **Player Missile Shot (Port 3 bit 1)**: LM3900 Norton one-shot (`B3`), RC integrator, high-pass noise injection (`C11`), voltage-controlled oscillator (`C1`), op-amp buffer (`A3`), and Norton TVCA envelope.
- **Player Explosion (Port 3 bit 2)**: LM3900 one-shot (`D2`) gating the 17-bit LFSR noise through a Norton TVCA and two-stage RC low-pass filter (`5.6k / 0.1 uF` + `12.4k / 0.1 uF`).
- **Invader Hit (Port 3 bit 3)**: LM3900 one-shot (`D3`) and integrator driving a fast-rise ramp LFO (`B4`), VCO, and Norton VCA.
- **Bonus Missile Base / Extended Play (Port 3 bit 4)**: NE555 astable oscillator (`~7.4 Hz`) gating a `480 Hz` square wave.
- **4-Step Invader Fleet March (Port 5 bits 0 - 3)**: Four parallel timing resistors (`40k`, `68k`, `82k`, `100k`) modulating an NE555 astable (`R2 = 75k`, `C = 0.1 uF`, `Vcharge = 4.4 V`) followed by a two-stage RC low-pass filter (`100 / 4.7 uF` + `200 / 10 uF`).
- **Saucer Hit (Port 5 bit 4)**: LM3900 LFO (`B3`), VCO (`A4`), and VCA warble.
- **Summing Mixer and Amplifier Enable (Port 3 bit 5)**: All six discrete channels sum through the LM3900 inverting op-amp mixer (`Rf = 100k`, `C11 = 0.001 uF` missile coupling, `C45 = 0.1 uF` output coupling) alongside the SN76477 saucer output. Port 3 bit 5 gates the final amplifier output so attract mode is completely silent with zero stray buzz while internal RC capacitors remain settled.
