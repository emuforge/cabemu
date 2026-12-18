# Sega System 16A / 16B / 18 / 24 and Super Scalers

Sega's 16-bit arcade hardware lineage (1985 to 1995) evolved around Motorola MC68000
processors, custom resistor-weighted 15-bit palettes with hardware shadow/highlight,
3bpp planar tilemaps, scaling sprite ASICs, dual-road generators, and FM + PCM sound
subsystems.

In `cabemu`, the `sega16` module (`crates/cab-drivers/src/sega16/`) implements the
shared Sega 16-bit ASICs, decryption engines, and board drivers for System 16A
(`sega_s16a`), System 16B / System 16C / bootlegs / ISGSM (`sega_s16b`), System 18
(`sega_s18`), Hang-On / Space Harrier (`sega_hangon`), OutRun / Super Hang-On
(`sega_outrun`), X-Board (`sega_xboard`), Y-Board (`sega_yboard`), and System 24
(`sega_s24`). System 1/2, System C/C2, and System E are documented separately in
[sega-system1-c2.md](sega-system1-c2.md).

## Shared Sega 16-bit security, mapper, and math ASICs

### Hitachi FD1089A / FD1089B and FD1094 encrypted 68000 CPUs

Many Sega 16-bit PCBs replace the stock Motorola MC68000 with a battery-backed Hitachi
FD1089A, FD1089B, or FD1094 security module containing an 8 KiB key table (`maincpu:key`):

- **FD1089A / FD1089B** (`sega16::fd1089`): Stateless per-word decryption of bits
  `15..10`, `6`, and `3` keyed by a 12-bit address selector derived from CPU address
  bits `A23..A16, A9, A5, A3, A1`. Separate key halves (`0x0000..0x0FFF` for instruction
  fetches, `0x1000..0x1FFF` for data reads) are applied dynamically against the live
  24-bit bus address.
- **FD1094** (`sega16::fd1094`): Stateful 16-bit opcode decryption keyed by a 4-byte
  global key (`key[0..4]`) plus per-state S-box tables selected by an internal 8-bit
  state register and an IRQ-mode flag. Reset vectors (`$000000..$000007`) are decrypted
  using the dedicated vector key; interrupt acknowledge enters IRQ state (`key[0]`),
  `RTE` (`0x4E73`) restores the normal state, and `CMPI.L #$xxxxFFFF, D0` (`0x0C80`)
  switches states directly. Words that decrypt to one of the PC-relative opcodes in MAME's
  list (`s_masked_opcodes`, 387 words) read as `$FFFF`; every other word, operands
  included, reads as decrypted.

### NEC MC-8123 and Sega 315-5xxx Z80 encryption

- **MC-8123** (`sega16::crypt315::mc8123_decode_rom`): Battery-backed encrypted Z80
  used on selected System 16B sound CPUs (for example *Altered Beast* sets 2/4 and
  *Shinobi* sets 3/4) and System 1/2 boards. Uses an 8 KiB key (`soundcpu:key`) to
  decode separate opcode-fetch and data-read byte tables across `$0000..$7FFF`.
- **Sega 315-5177** (`sega16::crypt315::decode_sega_z80`): Lookup-table opcode
  decryption used by early System 16A sound boards such as `fantzonep`.

### Sega 315-5195 memory mapper and 315-5296 I/O controller

- **315-5195** (`Mapper315_5195`): Dynamically maps 8 configurable 68000 address
  windows (`64 KiB`, `128 KiB`, `512 KiB`, or `2 MiB` each, configured via registers
  `$10..$1F`, with region 0 taking highest priority). Unmapped addresses fall through
  to the mapper's own odd-byte control registers (`$00..$1F`), which also provide the
  68000-to-Z80 sound latch (`reg $03`), 68000 reset/IRQ control (`regs $02/$04`), and
  i8751 MCU bus-mastering word reads/writes (`reg $05`).
  MAME synchronizes the CPUs on each sound latch write, so the Z80 takes every byte at the
  time it was written: the OutRun board queues the main CPU's writes with their cycles and
  runs the Z80 to each before latching it. Super Hang-On sends eight bytes a frame, some
  closer together than one scanline.
- **315-5296** (`Io315_5296`): 8-port bidirectional I/O controller (Ports A through H),
  control outputs `CNT0..CNT2` (`$0E`), direction mask (`$0F`), and fixed `'SEGA'`
  identification bytes at offsets `$08..$0B`. Used on System 18, System 24, and
  System C/C2.
- **315-5248 / 315-5249 / 315-5250** (`Math315_5248`, `Div315_5249`, `Compare315_5250`):
  Signed 16x16 hardware multiplier, 32/16 signed and unsigned divider, and
  compare/clamping/timer/sound-latch ASIC used on System 16B `171-5797` ROM boards
  (*Golden Axe*, *ESWAT*, *M.V.P.*) and X-Board/Y-Board super scalers.

## Shared `segaic16` video architecture

### Resistor-weighted 15-bit palette (`SegaPalette`)

Sega 16-bit boards store 15-bit RGB colors in palette RAM (`2048` to `8192` words)
encoded as `sBGR BBBB GGGG RRRR` (bit 15 = shadow/highlight selector, bits 14..12 =
channel LSBs, bits 11..0 = upper 4 bits per channel). Channel intensities are weighted
through Sega's resistor ladder (`3900, 2000, 1000, 500, 250` ohms with a `470` ohm
shadow/highlight pulldown/pullup resistor). Philko System 16B hardware (`lockonph`)
uses a linear `sRRR RRGG GGGB BBBB` layout instead.

### Tilemaps (`SegaTilemap`), sprites (`sega16sp`), and roads (`SegaRoad`)

- **3bpp planar tiles**: Tile ROMs (`gfx1` / `tiles`) store three equal-size bitplanes
  decoded at startup into chunky 8x8 pixel buffers (`0..=7`).
- **Tilemaps**:
  - *Hang-On / Space Harrier*: 4 pages of 64x32 tiles (`315-5049`), FG + BG + fixed
    text layer, row scroll and column scroll.
  - *System 16A*: 8 pages of 64x32 tiles (`315-5049`), row/column scroll controlled via
    i8255 Port C.
  - *System 16B / System 18 / OutRun / X-Board*: 16 pages of 64x32 tiles (`315-5197`),
    frame-latched page/scroll registers, per-row alternate tilemap windowing, and 2 or
    8 selectable tile ROM banks.
- **Scaling sprite engines**:
  - *System 16A* (`315-5011`/`315-5012`): 16-bit word-packed 4bpp sprites, signed
    16-bit pitch with hardware address-to-flip carry behavior, no scaling.
  - *System 16B / System 18* (`315-5196`): 16-bit word-packed 4bpp sprites with 5-bit
    horizontal/vertical zoom accumulators, per-sprite priority, and bank remapping
    (notably the alternate bank table required on `171-5358` ROM boards).
  - *Hang-On / Space Harrier*: 32-bit sprite data with zoom-table ROM (`proms` /
    `zoom`) and 6-bit H/V scaling.
  - *OutRun / X-Board*: 32-bit sprite data with 10-bit fixed-point H/V scaling, shadow
    sprites, and double-buffered object RAM.
  - *Y-Board* (`315-5306`): 64-bit sprite data rendered into a 512x512 intermediate
    buffer with 16-level sprite-to-sprite priority, then affine-sampled onto the 320x224
    screen by `YBoardRotate`.
- **Road generators**: Dedicated scanline road ASICs (`HangOn`, `SpaceHarrier`,
  `OutRun`, `XBoard`) supporting single-road or dual-road compositing, horizon solid
  fills, road-edge priority, and double-buffered road RAM.

## Board families and clocks

| Driver ID | Family | CPUs | Audio | Video |
|---|---|---|---|---|
| `sega_s16a` | System 16A | MC68000 (10 MHz, optional FD1089/FD1094) + Z80 (4 MHz) + optional i8751 MCU | YM2151 (4 MHz) + uPD7751 sample player (MCS-48, 6 MHz) with 8-bit DAC | 320x224, `315-5049` tilemap, S16A sprites, 2048-color palette |
| `sega_s16b` | System 16B / 16C / ISGSM | MC68000 (10 MHz; 16 MHz ISGSM; optional FD1089/FD1094) + Z80 (5 MHz, optional MC-8123) + optional i8751 MCU | YM2151 (4 MHz) + uPD7759 slave ADPCM (640 kHz); YM2413 on Korean `atomicp` | 320x224 at 60.054 Hz (25.1748 MHz / 4, 400x262), `315-5197` tilemap, S16B sprites, `315-5195` mapper |
| `sega_s18` | System 18 | MC68000 (10 MHz, optional FD1094) + Z80 (8 MHz) + optional i8751 MCU | Dual YM3438 (8 MHz) + Ricoh RF5C68 8-ch PCM (10 MHz) | 320x224, `315-5197` tilemap + S16B sprites + clean-room `315-5313` Mode 5 VDP layer + grayscale mode |
| `sega_hangon` | Hang-On / Space Harrier | Dual MC68000 (10 MHz) + Z80 (4 MHz) + optional i8751 | YM2203 / YM2151 + SegaPCM 16-ch PCM (4 MHz) | 320x224, 4-page tilemap + scaling sprites + Hang-On/Space Harrier road |
| `sega_outrun` | OutRun / Super Hang-On | Dual MC68000 (12.5 MHz, optional FD1089/FD1094) + Z80 (4 MHz) | YM2151 (4 MHz) + SegaPCM (4 MHz) | 320x224, S16B tilemap + OutRun scaling sprites + dual-road generator |
| `sega_xboard` | X-Board | Dual MC68000 (12.5 MHz, optional FD1094) + Z80 (4 MHz) | YM2151 (4 MHz) + SegaPCM (4 MHz) | 320x224, S16B tilemap + X-Board scaling sprites + dual-road + `315-5248/5249/5250` math |
| `sega_yboard` | Y-Board | Triple MC68000 (12.5 MHz, optional FD1094) + Z80 (4 MHz) | YM2151 (4 MHz) + SegaPCM (4 MHz) | 320x224, S16B sprites + 512x512 Y-Board sprites + `315-5306` affine rotator |
| `sega_s24` | System 24 | Dual MC68000 (10 MHz, optional FD1094) | YM2151 (4 MHz) + 8-bit DAC + optional uPD7759 | 496x384 medium-res, `segaic24` 4-layer 4bpp tilemaps + linked-list `315-5293` sprites + `315-5294` mixer + floppy/ROM-board |

### System 16B ROM boards and `315-5195` region layout

System 16B mainboards pair with interchangeable ROM boards that alter regions `0..2`
of the `315-5195` mapper and uPD7759 sound ROM banking:

| ROM board | Region 0 | Region 1 | Region 2 | Sprite bank map |
|---|---|---|---|---|
| `171-5358` (small / standard) | ROM `0x00000` | ROM `0x10000` / `0x20000` | ROM `0x20000` / `0x40000` | Alternate (`[0, 255, ..., 3, ..., 2, 255, 1, 0, 255]`) |
| `171-5521` / `171-5704` | ROM `0x00000..0x3FFFF` | ROM `0x40000..0x7FFFF` | Tile bank select (`0..7`) | Linear (`0..15`) |
| `171-5797` | ROM `0x00000..0x7FFFF` | `315-5248` mul + `315-5250` #1 + tile bank | `315-5250` #2 | Linear (`0..15`) |
| Korean (`atomicp`) | ROM `0x00000..0x3FFFF` | Direct YM2413 writes | Unmapped (mapper regs) | Linear (`0..15`) |

Philko's Lock On board (`lockonph`) has no uPD7759: its Z80 runs flat from ROM up to `$F7FF`,
reads the sound latch at port `$C0` (an IRQ, not an NMI) and drives an MSM6295 at port `$80`
(1 MHz, pin 7 low), as MAME `segas16b.cpp` has it. The speech plays at MAME's balance with the
YM2151 (routes 0.5 and 0.4).

### System 18 VDP layer mixing

System 18 pairs a standard System 16B tilemap/sprite pipeline with a clean-room Sega
`315-5313` (YM7101) Mode 5 VDP (`sega16::vdp315_5313`), controlled through `315-5296`
`CNT1` (display enable), `CNT2` (VDP enable), and the `vdp_mixing` register at I/O
offset `$2000`. Bits `2..1` of `vdp_mixing` select the VDP insertion depth (`0..3`:
behind BG, between BG and FG, between FG and Text, or above Text), while bit `0`
controls whether VDP pixels assert priority `1 << vdplayer` against sprites.

### System 24 medium-resolution video and storage

System 24 (`sega_s24`) runs dual 10 MHz MC68000 CPUs with 256 KiB shared main RAM,
an external 3.5-inch floppy controller (`floppy` region) or ROM-board mapper, and the
`segaic24` 496x384 video chipset (`315-5292` tile generator with 128 KiB 4bpp char RAM
and 4 tile layers with window/linescroll, `315-5293` linked-list tile-based sprites,
`315-5294` priority mixer, and `315-5242` 4096-entry 15-bit palette).
A frame is 424 lines of 656 pixels and starts at VBLANK, line 384, with the VBLANK interrupt;
the sprite interrupt comes at line 0 (MAME `segas24.cpp`, `irq_vbl`).

### Sound levels

System 16A and 16B, System 24 and the OutRun, X-Board and Y-Board mix their chips at the levels
of MAME's routes for them; Sega's System 16B mixer, a netlist in MAME, at MAME's measured output.
`forge-segapcm` sums its channels at an eighth of MAME's scale and `forge-oki6295` at a quarter.
`forge-ym2151` sums its channels at a quarter of the operator scale, so a YM2151 that MAME
routes at `r` takes a gain of `4 r`: on System 24 the YM2151 and the 8-bit DAC are both routed
at 0.5, and the YM2151 takes 2.0. System 16A has a mono speaker: the YM2151's two outputs are
summed into it at 0.43 each, and the uPD7751's DAC at 0.4.

### System 16A sample player

Most System 16A sets carry a NEC uPD7751 (an MCS-48 at 6 MHz, `forge-mcs48`) that plays
speech and effects from its own sample ROMs (`upd7751`, `upd7751data`; `sega16::upd7751`),
wired as MAME `segas16a.cpp` has it: the Z80 writes the command and the sample ROM selects
at port `$80`, the YM2151's `CT1` and `CT2` pins drive the uPD7751's `/RESET` and `/INT`,
an i8243 expander on ports 4 to 7 holds the sample address, and port 1 drives the DAC,
sampled at 25 kHz. Sets MAME builds without it (`no7751`) have none.

## Controls, DIP switches, and savestates

- Digital sticks and 3-button layouts map directly from `FrameInput::pads` (active-low
  on all Sega 16-bit boards; System 18 rotates buttons 1/2/3 to bits `0/1/2` vs System
  16A/B bits `1/2/0`).
- Analog steering, throttle/brake, flight yokes, light guns, and trackballs on Super
  Scalers, System 16/18 special cabinets (`sdi`, `dunkshot`, `lghost`, `wwally`), and
  System 24 (`hotrod`, `roughrac`) read from `FrameInput::axes` and `FrameInput::pointer`.
- The driving games play on the driving layout (`cab_board::drive`,
  [using](../using.md#driving-games)): Hang-On, Super Hang-On, Hang-On Jr., Enduro Racer
  (wheelie on the left stick pulled back), Out Run, Turbo Out Run, Power Drift, Racing Hero,
  Super Monaco GP, A.B. Cop, GP Rider and Hot Rod. The wheel or handlebar is on Left Stick X
  over each game's ADC range, `R2`/`A` and `L2`/`B` are the gas and brake, and `R1`/`L1`
  shift: Super Monaco GP's and GP Rider's Shift Up and Shift Down (`segaxbd.cpp`), or the
  Low/High Gear Shift lever of Out Run, Turbo Out Run and Power Drift (`drive::LowHigh`, in
  the boards' savestates as before). Turbo, supercharger, foot switches, Jump, and Racing
  Hero's Move to Center and Suicide are on `X` and `Y`. Rough Racer keeps its own buttons.
- Light guns take the shared `cab_drivers::gun` aim: *Shooting Master* (System 1) reads X
  `0x00..=0xFE` and Y `0xF0` (top) to `0x10` (`system1.cpp`), with a measured offset; *Line of Fire* (X-board) and
  *Rail Chase* (Y-board) read `0..=255` on ADC channels 0-3 (P1 X, P1 Y, P2 X, P2 Y),
  Line of Fire's Y reversed by the board. The X-board's ADC0804 converts the channel selected when the
  conversion ends, as MAME's `adc0804.cpp` reads its input at `conversion_done`: Line of Fire
  selects the next channel before it reads, and sampled at the start its gun adjustment showed
  X and Y swapped. With no saved settings it boots into that adjustment and stays there (only
  the left gun's minimum and maximum take, the screen does not leave); not solved. Rail Chase draws a sight for each gun
  (`ArcadeDriver::game_draws_sights`), so the core draws none: with MAME's full-range
  ports its sight sits up to 30 pixels from a sight drawn at the aim (its own range is
  about 12..307 across and 41..209 down).
- System 16B's sound board sums the YM2151 and the uPD7759 in an op-amp whose feedback
  (47 kOhm || 1000 pF) is a low-pass at 3.39 kHz, then couples to the amplifier through 2.2 uF
  capacitors (a high-pass near 1.5 Hz), as MAME's netlist `nl_segas16b.cpp` models it. Philko's
  Lock On board has no such stage. A savestate keeps the stage's filters and the frame count
  that shares the chips' samples among frames.
- The two DIP switch banks of System 16A, 16B and 18 default to MAME's settings for each set
  (`dips.tsv`: `DSW1`/`DSW2`, on System 18 `COINAGE`/`DSW`).
- Complete board state (all CPUs, FD1094 state, mappers, I/O chips, math ASICs,
  tilemaps, road/rotate RAM, VDP VRAM/CRAM/VSRAM, FM/PCM/ADPCM audio chips, and audio
  mixers) serializes deterministically through `forge-state`.
