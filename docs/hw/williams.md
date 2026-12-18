# Williams 1st-Generation (6809 / 6808)

Williams Electronics' first-generation 6809 platform (`williams` driver) powers
Defender, Stargate, Joust, Robotron: 2084, and Bubbles. It combines a Motorola
MC6809E main CPU, a 48 KiB 4bpp bitmap framebuffer, dual MC6821 PIAs,
battery-backed CMOS SRAM, an optional Special Chip 1 (SC1) hardware blitter, and
a dedicated MC6808 + MC6821 + MC1408 DAC sound board.

## Processors, clocks, and interrupts

- **Master oscillator**: 12.000 MHz (`8.0 MHz` pixel clock, 512x260 raster at
  60.096 Hz).
- **Main CPU**: Motorola MC6809E (`forge-m6809`) at 1.000 MHz (`12 MHz / 3 / 4`),
  stepping 64 E-cycles per scanline (16,640 E-cycles per frame). Frames lie on the
  E-clock's grid and start as VBLANK starts, at scanline 247.
- **Main interrupts**: Main PIA1 (`m_pia[1]`) merges `IRQA | IRQB` onto the 6809
  `IRQ` line. `VA11` clocks PIA1 `CB1` every 32 scanlines (`0..224`, skipped at
  256), and `COUNT240` asserts PIA1 `CA1` at scanline 240 (cleared at scanline
  0).
- **Sound CPU**: Self-contained Motorola MC6808 (MC6800 instruction set in
  `williams_sound.rs`) clocked from a 3.579545 MHz crystal divided by 4
  (`894.886 kHz`, 14,891 E-cycles per frame).

## Memory maps

### Defender board

| Address range | Access | Function |
|---|---|---|
| `$0000-$BFFF` | R/W | 48 KiB VRAM and work RAM |
| `$C000-$CFFF` | R/W | Banked view selected by writes to `$D000-$DFFF` (`data & $0F`): bank 0 = I/O (`$C000-$C00F` palette, `$C010-$C01F` cocktail, `$C3FF` watchdog, `$C400-$C4FF` 256x4 CMOS, `$C800-$CBFF` video counter, `$CC00-$CC03` PIA1, `$CC04-$CC07` PIA0); banks 1..=7 = banked ROM (`banked`, 4 KiB each) |
| `$D000-$FFFF` | R | Fixed program ROM (`maincpu`, 12 KiB) |

Jeutel bootleg clones (`zero`, `zero2`) apply a bit 0 / bit 7 swap on `maincpu`
and `banked` ROM bytes at load time.

### Standard Williams board (Stargate, Joust, Robotron, Bubbles)

| Address range | Access | Function |
|---|---|---|
| `$0000-$8FFF` | R / W | Reads from `maincpu` ROM when `$C900` bit 0 (`rom_enable`) is set, otherwise VRAM; writes always target VRAM |
| `$9000-$BFFF` | R/W | VRAM and work RAM |
| `$C000-$C00F` | W | 16-entry `BBGGGRRR` palette RAM (mirrored through `$C3FF`) |
| `$C804-$C807` | R/W | PIA0 (player controls; CB2 muxes P1/P2 on Joust) |
| `$C80C-$C80F` | R/W | PIA1 (Port A = service/coins, Port B = 6-bit sound command) |
| `$C900-$C9FF` | W | Bit 0 = ROM/VRAM read select, bit 1 = cocktail flip |
| `$CA00-$CA07` | W | Williams SC1 blitter (`joust`, `robotron`, `bubbles` only) |
| `$CB00-$CBFF` | R / W | Read: video scanline counter (`vpos & $FC`, clamped at `$FC`); Write `$CBFF`: watchdog reset (`$39`) |
| `$CC00-$CFFF` | R/W | 1 KiB CMOS NVRAM (4-bit `$F0`-masked on Stargate/Joust/Robotron; full 8-bit on Bubbles) |
| `$D000-$FFFF` | R | Fixed program ROM (`maincpu`) |

## Video hardware and SC1 blitter

- **Framebuffer**: 304x256 column-major 4bpp bitmap (`$0000-$97FF`), where pixel
  pair `(x, y)` lives at `(x / 2) * 256 + y` (high nibble even, low nibble odd).
  The visible raster crops to 292x240 horizontal (`y0 = 7`, `x0 = 12` on
  Defender and `x0 = 6` on standard boards), rendered scanline-by-scanline so
  mid-frame palette updates take effect accurately.
- **Palette**: 16 write-only `BBGGGRRR` entries decoded via the Williams
  resistor network (R and G: 1200, 560, 330 ohm; B: 560, 330 ohm).
- **Special Chip 1 (SC1, VL2001)**: Present on Joust, Robotron, and Bubbles at
  `$CA00-$CA07` (control trigger, solid mask, source address, destination
  address, width, height). Emulates the SC1 `size ^ 4` width/height quirk,
  linear vs. 256-byte column strides, foreground-only nibble transparency, solid
  color fill, 4-bit right pixel shift, odd/even nibble write masks, direct VRAM
  readback beneath the ROM overlay, and 6809 DMA halt cycle accounting.

## Sound board

- **Architecture**: MC6808 @ 894.886 kHz, 128 bytes internal RAM (`$0000-$007F`,
  plus 128 bytes MC6810 at `$0080-$00FF` on Stargate/Joust/Robotron/Bubbles),
  PIA2 at `$0400-$0403` (mirrored `$8400-$8403`), and program ROM at
  `$B000-$FFFF`.
- **Command handoff**: Whenever Main PIA1 Port B is written, the sound CPU is
  synchronized to the main 6809 cycle count and receives `data | $C0` on PIA2
  Port B with `CB1 = (val != $FF)`, triggering an edge-driven sound IRQ.
- **DAC output**: PIA2 Port A drives an 8-bit unsigned MC1408 DAC sampled every
  20 sound E-cycles (~44.74 kHz) through a fixed-point DC-blocking high-pass
  filter and resampled to 44.1 kHz stereo. Its full swing reaches the speaker at a quarter of
  full scale on the first-generation boards and at half on the second generation.

## Controls, CMOS persistence, and savestates

- **Variant controls**:
  - *Defender / Stargate*: Up/Down stick, Fire (`BTN1`), Thrust (`BTN2` or
    Right), Smart Bomb (`BTN3`), Hyperspace (`BTN4` / `BTN6`), Reverse (`BTN5`
    or Left), and Inviso (`BTN5` on Stargate).
  - *Joust*: Left/Right + Flap (`BTN1` or Up) for P1 and P2, multiplexed through
    PIA0 `CB2`.
  - *Robotron: 2084*: Move via P1 D-pad or left analog stick (`axes[0][0..2]`);
    Fire via `BTN1..BTN4` (Up/Down/Left/Right), right analog stick
    (`axes[0][2..4]`), or P2 D-pad.
  - *Bubbles*: 8-way P1 joystick.
- **CMOS NVRAM and first-boot initialization**: Battery-backed CMOS is exposed
  via `nvram()` and `load_nvram()`. When a board starts with blank CMOS, it
  runs one deterministic headless power-on cycle so the game's own ROM writes
  valid factory defaults, then resets with that initialized CMOS so the cabinet
  boots past the "FACTORY SETTINGS RESTORED" operator halt. Fast Boot skips the
  ~6-second RAM rug pattern self-test (420 frames).
- **Savestates**: Complete `forge-state` section (`WLMS` v1) covering MC6809E,
  PIA0, PIA1, SC1 blitter, MC6808 sound board (CPU, RAM, PIA2, DAC filter),
  48 KiB VRAM, CMOS, palette RAM, banking state, cycle synchronization
  counters, and `AudioMixer`.

## Sources and simplifications

- Hardware behavior and ROM layouts are derived from Williams 1st-Generation
  schematics, the Motorola MC6800 Programming Reference Manual, and audited
  BSD-3-Clause MAME `mame0289` sources (`src/mame/williams/williams.h`,
  `williams.cpp`, `williams_m.cpp`, `williams_v.cpp`, `williamsblitter.h`,
  `williamsblitter.cpp`, `src/devices/machine/6821pia.cpp`).
- **Simplifications**: Watchdog timeout resets are not enforced (watchdog writes
  to `$C3FF`/`$CBFF` are accepted as no-ops); sound board diagnostic test button
  and second-generation tilemap extensions (`williams2`) are outside this
  1st-generation board scope.
