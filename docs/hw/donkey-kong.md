# Nintendo Donkey Kong (TKG-04)

Nintendo's TKG-04 two-board hardware (`dkong` driver) pairs a Zilog Z80 main CPU
with an Intel 8035 (MCS-48) sound microcontroller, an Intel 8257 DMA controller
for sprite transfers, dual 2bpp planar tile/sprite ROMs, resistor-weighted color
PROMs, and a hybrid DAC plus discrete analog sound stage.

## Processors and clocks

- **Master oscillator**: 61.44 MHz (`PIXEL_CLOCK = 6.144 MHz`).
- **Main CPU**: Zilog Z80 (`forge-z80`) at 3.072 MHz (`61.44 MHz / 20`),
  stepping 192 T-states per scanline across 264 total scanlines (50,688 T-states
  per frame at 60.606 Hz). VBlank NMI triggers at scanline 240 when the NMI mask
  register (`$7D84`) is enabled.
- **Sound MCU**: Intel 8035 / MB8884 (`forge-mcs48`, 64 bytes internal RAM) at
  6.0 MHz (`400,000` machine cycles/s, 25 machine cycles per scanline, 6,600
  machine cycles per frame). Runs from external ROM (`soundcpu`, 4 KiB).

## Memory map

| Address range | Access | Function |
|---|---|---|
| `$0000-$3FFF` | R | Main program ROM (16 KiB) |
| `$6000-$6BFF` | R/W | Work RAM (3 KiB, includes OAM staging at `$6900`) |
| `$7000-$73FF` | R/W | Sprite RAM (1 KiB, two 512-byte banks selected by `$7D82`) |
| `$7400-$77FF` | R/W | Tilemap video RAM (32x32 byte character grid) |
| `$7800-$780F` | R/W | Intel 8257 DMA controller registers |
| `$7C00` | R / W | Read: `IN0` (P1 stick + Jump); Write: `ls175.3d` sound latch (4-bit inverted, XOR `$0F`) |
| `$7C80` | R / W | Read: `IN1` (P2 stick + Jump) |
| `$7D00` | R / W | Read: `IN2` (Start 1/2, Coin, and inverted MCU `vp2` bit 4 on bit 6); Write: `ls259.6h` discrete SFX and MCU trigger latches (`$7D00-$7D07`) |
| `$7D80` | R / W | Read: `DSW0` (lives, bonus, coinage, upright/cocktail); Write: `$7D80-$7D87` control latches (MCU IRQ, flip screen, sprite bank, NMI mask, DMA trigger, palette bank bits 0 and 1) |

Writing `$01` to `$7D85` triggers an Intel 8257 DMA block transfer from the
configured source address in work RAM into sprite RAM (`$7000-$73FF`).

## Video hardware

- **Timing and orientation**: 384x264 total raster at 60.606 Hz; visible area is
  256x224 (`VBEND = 16`, `VBSTART = 240`), oriented `Rotate270` (224x256
  vertical display).
- **Playfield**: 32x32 grid of 8x8 2bpp planar tiles (`gfx1`). Each column band
  maps through the 256-byte color-code PROM (`v-5e.bpr`) plus the 2-bit palette
  bank (`$7D86-$7D87`).
- **Sprites**: Up to 128 16x16 2bpp planar entries (`gfx2`) in the active
  512-byte sprite bank, rendered scanline-by-scanline with the hardware 16
  sprites per scanline limit and horizontal 256-pixel wraparound.
- **Color PROMs**: Dual 256x4 inverted color PROMs (`c-2k.bpr` and `c-2j.bpr`)
  decoded through the TKG-04 pull-down resistor network (R and G: 1k, 470, 220
  ohm; B: 470, 220 ohm) into 64 palette banks of 4 colors.

## Audio hardware

- **I8035 music and effects**: The Z80 writes 4-bit commands into `ls175.3d`
  (read by the MCU via `MOVX` / `INS A,BUS` when virtual Port 2 bit 6 is low)
  and triggers MCU `INT` via `$7D03` (`$7D80`). The MCU writes 8-bit unsigned
  samples to Port 1 (MC1408-style DAC) with an RC decay envelope controlled by
  Port 2 bit 7 and a Sallen-Key low-pass filter stage.
- **Virtual Port 2 (`vp2`)**: `ls259.6h` bit 3 drives `vp2` bit 5 (inverted),
  and MCU Port 2 bit 4 feeds back inverted into Z80 `IN2` bit 6 for command
  handshaking.
- **Discrete SFX**: `ls259.6h` bits 0, 1, and 2 trigger deterministic digital
  models of the board's analog Walk (footstep thud), Jump (rising pitch sweep),
  and Stomp (low-frequency impact) circuits, mixed alongside the filtered DAC
  output at 44.1 kHz.

## Controls, persistence, and savestates

- **Controls**: 4-way digital joystick, single Jump action button (`BTN1`), Start
  1/2, Coin, and DIP switch bank `DSW0` (default `$80`: upright cabinet, 3
  lives, 7,000 bonus, 1 coin / 1 credit).
- **Savestates**: Complete `forge-state` section (`DKNG` v1) covering Z80,
  I8035, all RAM banks, 8257 DMA registers, audio latches, DAC filter and
  discrete SFX phase state, and the `AudioMixer`.

## Sources and simplifications

- Hardware behavior and ROM layouts are derived from Nintendo TKG-04 schematics
  and audited BSD-3-Clause MAME `mame0289` sources (`src/mame/nintendo/dkong.h`,
  `dkong.cpp`, `dkong_v.cpp`, `dkong_a.cpp`).
- **Simplifications**: The discrete Walk, Jump, and Stomp circuits use
  deterministic fixed-point resonant/sweep digital approximations rather than a
  full SPICE netlist solver; the 8257 DMA transfer completes instantaneously on
  `$7D85` assertion rather than cycle-stealing per byte.
