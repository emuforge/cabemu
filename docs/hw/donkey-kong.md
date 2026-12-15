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
  samples to Port 1 (MC1408-style DAC) into an exact 2nd-order pre-warped
  bilinear Sallen-Key low-pass filter (`R1 = R2 = 5.6k`, `C1 = 22 nF`,
  `C2 = 10 nF`, `fc = 1,916.2 Hz`, `Q = 0.7416`) and the Q7/R20/C32 exponential
  decay envelope (`tau = 100 ms`) controlled by inverted Port 2 bit 7
  (`DS_DISCHARGE_INV`).
- **Virtual Port 2 (`vp2`)**: `ls259.6h` bit 3 drives `vp2` bit 5 (inverted),
  and MCU Port 2 bit 4 feeds back inverted into Z80 `IN2` bit 6 for command
  handshaking.
- **Discrete SFX (`dkong2b_discrete`)**: `ls259.6h` bits 0, 1, and 2 drive
  inverted trigger latches (`DS_SOUND0_INV` Walk, `DS_SOUND1_INV` Jump,
  `DS_SOUND2_INV` Stomp) feeding ported MAME `mame0289` discrete circuit models
  at `44,100 Hz`:
  - **Shared Noise (`DkongNoiseGen`)**: 24-bit LFSR clocked at `2VF = 4 kHz`
    (taps `10` and `23`, inverted feedback) feeding an LS161 `/8` divider.
  - **Walk (bit 0)**: `RCDISC_MODULATED` trigger (`47k/100k`, `10 uF`) ->
    CD4049UB Type 2 inverter oscillator (`4.3k/43k/10 uF`) -> custom NE555 CV
    RC network -> CV-modulated NE555 VCO (`47k/27k/33 nF`).
  - **Jump (bit 1)**: `RCDISC_MODULATED` trigger -> CD4049UB Type 1 inverter
    oscillator (`18k/3.3M/3.3 uF`) -> custom NE555 CV RC network ->
    CV-modulated NE555 VCO (`47k/27k/47 nF`) gated by an `RCDISC2` + 1N5553
    diode mixer (`0.8 V`) and Ebers-Moll NPN RC integrator (`TYPE1`).
  - **Stomp (bit 2)**: `RCDISC_MODULATED` trigger modulating the 24-bit LFSR
    noise through an `RCDISC2` + 1N5553 diode mixer (`0.4 V`) and Ebers-Moll
    NPN RC integrator (`TYPE1`).
  - **Output Stage**: Four-input `47k` resistor mixer (`rF = 10k`,
    `C159 = 100 nF`, `C12 = 1 uF`, `VR2 = 0.90`) driving the Ebers-Moll class-A
    amplifier (`TYPE3`) and dual CR output coupling stages (`50k / 33 uF` and
    EZV20 `1k / 4.7 uF`). Quiescent DC operating points are pre-settled on
    reset so attract mode has zero startup click or stray buzz.

## Controls, persistence, and savestates

- **Controls**: 4-way digital joystick, single Jump action button (`BTN1`), Start
  1/2, Coin, and DIP switch bank `DSW0` (default `$80`: upright cabinet, 3
  lives, 7,000 bonus, 1 coin / 1 credit).
- **Savestates**: Complete `forge-state` section (`DKNG` v2, with backward-compatible
  v1 load fallback) covering Z80, I8035, all RAM banks, 8257 DMA registers,
  audio latches, Sallen-Key DAC filter, full `dkong2b_discrete` analog node
  state, and the `AudioMixer`.

## Sources and simplifications

- Hardware behavior and ROM layouts are derived from Nintendo TKG-04 schematics
  and audited BSD-3-Clause MAME `mame0289` sources (`src/mame/nintendo/dkong.h`,
  `dkong.cpp`, `dkong_v.cpp`, `dkong_a.cpp`, and `src/devices/sound/disc_*.hxx`).
- **Simplifications**: The discrete audio circuits are solved sample-by-sample
  at `44,100 Hz` using MAME's closed-form discrete node equations rather than a
  full SPICE netlist solver; the 8257 DMA transfer completes instantaneously on
  `$7D85` assertion rather than cycle-stealing per byte.
