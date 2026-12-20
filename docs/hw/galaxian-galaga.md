# Galaxian (`galaxian`) and Galaga (`galaga`) Hardware

Namco's 1979 Galaxian board introduced RGB color tilemaps, per-column scrolling, hardware sprites, and an LFSR starfield. Its 1981 successor, Galaga, expanded the architecture to three shared-memory Z80 CPUs, Namco's 3-voice WSG audio, a dedicated 05xx starfield IC, and custom 06xx / 51xx / 54xx microcontroller ICs.

## Galaxian (`galaxian`) Architecture

| Subsystem | Specification |
|---|---|
| Driver ID | `galaxian` |
| Master Clock | `18.432 MHz` crystal |
| CPU | Single Zilog Z80 (`forge-z80`) at `3.072 MHz` (`18.432 MHz / 6`) |
| Frame Timing | `384 x 264` at `6.144 MHz` (`~60.606061 Hz`, `50,688` T-states/frame) |
| Interrupts | VBLANK asserts `/NMI` when `0x7001` (`irq_enable`) is high |
| Display | `256 x 224` native (`Orientation::Rotate90`), 32x32 column-scrolled tilemap, 8 16x16 sprites, 7 shells + 1 missile, 17-bit LFSR starfield |
| Audio | Discrete analog sound circuits (4-bit R1 ladder DAC + 555 CC LFO sweeping three CV-modulated 555 background VCOs through a 477 Hz RC low-pass filter, 1.536 MHz pitch divider + 74LS393 QA/QC/QD mixer with VOL1/VOL2 gates, 17-bit LFSR latched at 2V into a 168 Hz resonant MFB op-amp bandpass explosion filter, and noise-modulated 555 VCO fire pulse with C26/R43 differentiation and C46 output AC coupling) |

### Galaxian Memory Map

- `0x0000` - `0x3FFF`: Program ROM (up to 16 KB)
- `0x4000` - `0x47FF`: 1 KB Work RAM (mirrored)
- `0x5000` - `0x57FF`: 1 KB Video RAM (32x32 tile codes)
- `0x5800` - `0x5FFF`: 256-byte Object RAM (`0x00` - `0x3F` = 32 column `(scroll_y, color)` pairs; `0x40` - `0x5F` = 8 sprites x 4 bytes; `0x60` - `0x7F` = 8 bullets x 4 bytes)
- `0x6000` - `0x67FF`: Read = `IN0` (active-high coins, P1 left/right/fire, service); Write `0x6004` - `0x6007` = 4-bit LFO speed
- `0x6800` - `0x6FFF`: Read = `IN1` (active-high starts, P2 controls, coinage DIPs); Write `0x6800` - `0x6807` = discrete sound triggers (`FS1` - `FS3`, `HIT`, `FIRE`, `VOL1` - `VOL2`)
- `0x7000` - `0x77FF`: Read = `IN2` (bonus/lives DIPs); Write `0x7001` = NMI enable, `0x7004` = starfield enable, `0x7006`/`0x7007` = flip X/Y
- `0x7800` - `0x7FFF`: Read = watchdog; Write = tone pitch divider (`0xFF` = silent)

### Galaxian Video and Starfield

Graphics ROM `gfx1` stores 2bpp planar tiles and sprites (first half = bitplane 0, second half = bitplane 1) mapped through a 32-byte resistor-weighted color PROM (`1000 / 470 / 220` ohms with 470-ohm pulldown). The hardware starfield clocks a 17-bit LFSR (`period = 131,071`, feedback `bit12 ^ !bit0`) twice per 6 MHz pixel; stars appear when `(shiftreg & 0x1FE01) == 0x1FE00` and `(V1 ^ H8) == 1`, scrolling horizontally by one pixel each frame due to the period offset relative to `2^17`.

### Galaxian Discrete Audio

The Galaxian audio board is modeled from the discrete circuit equations in audited MAME `galaxian_a.cpp` (BSD-3-Clause):

- **Background drone (`0x6004` - `0x6007`, `FS1` - `FS3`)**: The 4-bit LFO register feeds an R1 resistor ladder (`R15` - `R20`) into a PNP constant-current 555 sawtooth ramp (`R21 = 100k`, `C15 = 1 uF`), sweeping from `~0.80 Hz` (`0x0F`, wave start) up to `~5.66 Hz` (`0x00`, few aliens left). An op-amp scaler (`R31` - `R33`) maps the ramp to pin-5 Control Voltage (`1.31 V` - `3.69 V`) for three astable 555 VCOs (`FS1`: `238` - `121 Hz`, `FS2`: `328` - `165 Hz`, `FS3`: `489` - `231 Hz`), summed through `10k` resistors and low-pass filtered by `C20 = 0.1 uF` (`~477 Hz`).
- **Pitch / dive / fanfare (`0x7800`, `VOL1`, `VOL2`)**: An 8-bit reload counter divides `1.536 MHz` by `(256 - pitch)` (halted when `pitch == 0xFF`) to clock a 4-bit 74LS393 counter. `QA` (`R51 = 33k`) and `QC` (`R50 = 22k`) are always connected so coin and quiet dive tones sound even when `VOL1 = VOL2 = 0`; `VOL1` switches `R49 = 10k` in parallel on `QC` and `VOL2` switches `R52 = 15k` on `QD`.
- **Hit explosion (`0x6803`)**: A 17-bit LFSR (`bit4 ^ !bit16`) latched at the `2V` scanline clock (`7,920 Hz`) chops an RC discharge (`C21 = 2.2 uF`, `R35 + R36 = 172k`, diode-charged when `HIT` is high) feeding a resonant multiple-feedback op-amp bandpass filter (`f0 ~ 168 Hz`, `Q ~ 2.47`, `R35 = 150k`, `R36 = 22k`, `R37 = 470k`, `C22 = C23 = 0.01 uF`).
- **Player fire (`0x6805`)**: Inverted `FIRE` drives an RC sweep (`R47 = 2.2k`, `C28 = 47 uF`) summed with `2V`-latched LFSR noise (`R46 = 10k`, `R48 = 2.2k`) into a 555 VCO (`R44 = 10k`, `R45 = 22k`, `C27 = 0.01 uF`), which chops the `C25 = 1 uF` / `R41 = 100k` envelope into a `C26 = 0.01 uF` / `R43 = 2.2k` high-pass differentiator.
- **Final mix**: Resistor voltage divider (`R34 = 5.1k`, `R40 = 1.32k`, `R43 = 2.2k`, `R91 = 10k` shunt) followed by `C46 = 0.1 uF` output AC coupling, yielding exact zero output in idle attract mode.

## Galaga (`galaga`) Architecture

| Subsystem | Specification |
|---|---|
| Driver ID | `galaga` |
| CPUs | 3x Zilog Z80 (Main, Sub/Motion, Sound), all at `3.072 MHz` (`18.432 MHz / 6`) |
| Frame Timing | `384 x 264` at `6.144 MHz` (`~60.606061 Hz`, `264` scanlines x `192` T-states) |
| Display | `288 x 224` native (`36 x 28` tiles, `Orientation::Rotate90`), 64 16x16 sprites (with 2x X/Y expansion), Namco 05xx starfield |
| Palette | 32-byte color PROM + 256-byte char LUT (`\| 0x10`, pen `0x1F` transparent) + 256-byte sprite LUT (`& 0x0F`, pen `0x0F` transparent) |
| Audio | 3-voice Namco WSG (`96,000 Hz`) + Namco 54xx 3-channel explosion/noise HLE |
| Custom ICs | Built-in HLE for Namco 06xx bus controller, 51xx I/O & credit MCU, and 54xx explosion MCU |

### Galaga Shared Memory Map

All three Z80 CPUs share one common memory map above `0x3FFF`, with private program ROMs at `0x0000` - `0x3FFF`:

- `0x6800` - `0x6807` (R): DIP switch banks `DSWA` (bit 1) and `DSWB` (bit 0) read one bit pair per address
- `0x6800` - `0x681F` (W): 3-voice Namco WSG sound registers
- `0x6820` - `0x6827` (W): Misc latch (`0` = Main IRQ mask, `1` = Sub IRQ mask, `2` = Sound NMI mask active-low, `3` = active-low reset for Sub CPU, Sound CPU, 51xx, and 54xx)
- `0x6830` (W): Watchdog reset
- `0x7000` - `0x70FF` (R/W): Namco 06xx custom chip data bus
- `0x7100` (R/W): Namco 06xx control register (bits 0 - 3 chip select, bit 4 read/write, bits 5 - 7 clock divider)
- `0x8000` - `0x87FF`: Tilemap RAM (`0x000` - `0x3FF` code, `0x400` - `0x7FF` color)
- `0x8800` - `0x8BFF`, `0x9000` - `0x93FF`, `0x9800` - `0x9BFF`: Three 1 KB shared work RAM banks whose upper 128 bytes (`+0x380` - `+0x3FF`) drive the 64 hardware sprites
- `0xA000` - `0xA007` (W): Video latch (bits 0 - 2 starfield X speed, bits 3 - 4 active starfield sets, bit 5 starfield enable, bit 7 screen flip)

### Interrupts and Multi-CPU Synchronization

The three Z80s run interleaved one scanline (`192` T-states) at a time. Sub and Sound CPUs remain in reset until the Main CPU raises `0x6823`. At VBLANK (scanline `224`), maskable `/INT` is asserted on Main and Sub CPUs when enabled. The Sound CPU receives `/NMI` twice per frame (scanlines `64` and `192`) when `0x6822` is clear, preserving timing around the sound ROM's startup RAM-clear loop.

### Namco 06xx / 51xx / 54xx High-Level Emulation

Rather than requiring external `namco50` - `namco54` MCU ROM archives, `cab-drivers` implements deterministic HLE for the three custom chips on Galaga's CPU board:

- **Namco 06xx**: Drives periodic `/NMI` pulses to the Main CPU whenever the control register divider (`bits 5..7`) is non-zero, routing data reads/writes to chip 0 (`51xx`) and chip 3 (`54xx`).
- **Namco 51xx**: Implements coinage setup (`0x01` + 4 bytes), credit mode (`0x02`), joystick remapping (`0x03` / `0x04` mapping 4-bit raw switches to 0 - 7 clockwise directions and 8 = center), and switch mode (`0x05`). In credit mode, coin chutes increment the internal BCD credit counter (`0x00` - `0x99`, or `0xBB` when the test switch is active), while 1P/2P Start presses decrement credits so the Main CPU detects game start cleanly.
- **Namco 54xx** (`golden/namco54.rs`): two noises and a tone, each with its own envelope. The shift registers, the loop's length, the envelopes and what each parameter does were measured at the chip's pins on MAME 0.289, for its own program is neither needed nor read. In Galaga, Bosconian and Xevious an explosion has MAME's level in every octave to 1 or 2 dB.
- **Namco 52xx** (`golden/namco52.rs`), in Bosconian: speech from ROM at 4 kHz. The ROM starts with a table of the samples' addresses. The chip's 555 timer is not used by any of Bosconian's samples.
- **Namco 05xx Starfield**: Emulates the 16-bit Fibonacci LFSR (`seed = 0x7FFF`, taps 16, 13, 11, 6, hit mask `0xFA14 == 0x7800`) with exact pre-visible and post-visible blanking clock counts and selectable star sets.
