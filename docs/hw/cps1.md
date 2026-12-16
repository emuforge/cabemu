# Capcom CPS-1 and CPS-1.5 (QSound)

The Capcom Play System (CPS-1, 1988) and its Dash / QSound revision (CPS-1.5, 1992)
form a modular multi-board arcade platform built around a Motorola MC68000 main CPU,
the custom CPS-A and CPS-B graphics ASICs, and either a Z80 + YM2151 + OKI MSM6295
mono audio subsystem or an encrypted Kabuki Z80 + QSound stereo DSP subsystem.

In `cabemu`, the `cps1` board family (`crates/cab-drivers/src/cps1/`) emulates standard
10 MHz and 12 MHz CPS-1 boards, CPS-1.5 QSound boards (with built-in QSound HLE and
Kabuki Z80 decryption, requiring no external `qsound.zip` DSP ROM), and game-specific
B-board and C-board hardware extensions.

## System architecture and clocks

A CPS-1 board stack consists of three (or four on QSound) stacked PCBs:

- **A-board**: MC68000 CPU, 64 KiB main RAM, 192 KiB GFX RAM, CPS-A custom video ASIC,
  standard sound CPU/chips (Z80, YM2151, OKI MSM6295), and JAMMA edge connector.
  Early A-boards (`88617A-*`, `89626A-4`) clock the 68000 at 10 MHz; later Dash boards
  (`89626A-4 DASH`) clock it at 12 MHz.
- **B-board**: Game program ROMs, 64-bit interleaved GFX ROMs, B-board PAL address
  mappers (`MAPPER_*`), and optional per-game hardware (such as the NEC uPD4701AC dial
  interface on *Forgotten Worlds* or the Mach215 decryption and 93C46 x16 EEPROM on
  *Pang! 3*).
- **C-board**: CPS-B custom video ASIC (per-game register mapping, priority masks,
  layer enable, palette control, and 16x16 hardware multiplier) plus auxiliary player
  I/O ports (6-button kick harness, 3-player/4-player ports).
- **D-board (QSound / CPS-1.5)**: Replaces the A-board sound section with an 8 MHz
  Kabuki encrypted Z80, dual 4 KiB shared RAM windows, a 93C46 x8 serial EEPROM,
  QSound sample ROMs, and the Capcom DL-1425 QSound DSP.

| Subsystem | Chip | Clock / Rate | Role |
|---|---|---|---|
| Master video clock | Crystal | 8.0 MHz (pixel clock) | 512 pixels/line x 262 scanlines (`~59.6374 Hz`) |
| Main CPU | Motorola MC68000 (`forge-m68000`) | 10.0 MHz or 12.0 MHz | Game logic, VRAM/GFXRAM updates, I/O, sound latches |
| Standard audio CPU | Zilog Z80 (`forge-z80`) | 3.579545 MHz | FM and ADPCM driver execution |
| Standard FM synth | Yamaha YM2151 (`forge-ym2151`) | 3.579545 MHz | 8-channel 4-operator FM synthesis (`~55,930 Hz` native) |
| Standard ADPCM | OKI MSM6295 (`forge-oki6295`) | 1.0 MHz (pin 7 selectable) | 4-channel 4-bit ADPCM (`7.576 kHz` or `6.061 kHz`) |
| QSound audio CPU | Kabuki Z80 (`forge-z80` + `kabuki`) | 8.0 MHz | QSound driver with 250 Hz periodic IRQ (`8 MHz / 32,000`) |
| QSound DSP | DL-1425 HLE (`cps1::qsound`) | 60.0 MHz / 2496 (`~24,038.46 Hz`) | 16 PCM voices, 3 ADPCM voices, echo delay line, stereo pan |
| Non-volatile storage | 93C46 EEPROM / M48T35 | Serial / memory-mapped | Settings and high-score persistence on QSound, *Pang! 3*, and *Ganbare! Marine Kun* |

Each frame executes 262 scanlines of 512 master pixel cycles (`134,144` master cycles
per frame, `8,000,000 / 134,144 = 59.6374 Hz`). Visible output spans 384x224 pixels
(hardware coordinates `x = 64..447`, `y = 16..239`). At scanline 240 (VBlank), the
renderer draws the active frame, latches OBJ sprite RAM into the 1-frame hardware
sprite buffer, and asserts MC68000 `IPL1` (level 2 autovector, vector 26). On
CPS-B-21 boards with raster interrupts enabled (*Ganbare! Marine Kun*), two 9-bit
scanline counters decrement each line and assert `IPL2` (level 4 autovector, vector
28; combined with `IPL1` as level 6) when either counter reaches zero. Interrupt
acknowledge clears both `IPL1` and `IPL2`.

## MC68000 memory maps

### Standard CPS-1 (`main_map`)

| Address range | Size | Access | Hardware target |
|---|---|---|---|
| `$000000-$3FFFFF` | Up to 4 MiB | R | Main 68000 program ROM |
| `$800000-$800007` | I/O | R | `IN1`: P1/P2 joysticks and primary action buttons (active-low) |
| `$800018-$80001F` | I/O | R | `IN0` (coins, start, service/test) and DIP switch banks A, B, C on high byte |
| `$800030-$800037` | I/O | W | Coin counters and coin lockouts |
| `$800040-$80005F` | I/O | R/W | NEC uPD4701AC rotary dial reset/counters (*Forgotten Worlds* only) |
| `$800100-$80013F` | 64 B | W | CPS-A video registers (32 x 16-bit words) |
| `$800140-$80017F` | 64 B | R/W | CPS-B registers, hardware multiplier, and C-board `IN2`/`IN3` ports (mirrored at `$8001C0-$8001FF` on SF2 rev E) |
| `$800180-$800187` | I/O | W | Sound latch 0 (command byte to Z80) |
| `$800188-$80018F` | I/O | W | Sound latch 1 (fade/timer byte to Z80) |
| `$900000-$92FFFF` | 192 KiB | R/W | Shared GFX RAM (tilemaps, OBJ table, rowscroll table, palette source; executable by 68000) |
| `$FF0000-$FFFFFF` | 64 KiB | R/W | 68000 work RAM (low bytes backed by 32 KiB M48T35 NVRAM/timekeeper on *Ganbare! Marine Kun*) |

### QSound / CPS-1.5 (`qsound_main_map`)

QSound boards restrict main program ROM to `$000000-$1FFFFF`, remove the `$800180-$80018F`
sound latches, and map the QSound D-board into `$F00000-$F1FFFF`:

| Address range | Size | Access | Hardware target |
|---|---|---|---|
| `$F00000-$F0FFFF` | 64 KiB (32 KiB odd bytes) | R | Un-decrypted audio Z80 ROM byte read (protection used by *Saturday Night Slam Masters*) |
| `$F18000-$F19FFF` | 8 KiB (4 KiB odd bytes) | R/W | Shared QSound RAM bank 0 (Z80 `$C000-$CFFF`), low byte valid, high byte `$FF` |
| `$F1C000-$F1C001` | I/O | R | `IN2`: Player 3 controls |
| `$F1C002-$F1C003` | I/O | R | `IN3`: Player 4 controls |
| `$F1C004-$F1C005` | I/O | W | Player 3/4 coin counters and lockouts |
| `$F1C006-$F1C007` | I/O | R/W | 93C46 x8 serial EEPROM (`DO` on bit 0 read; `DI` bit 0, `CLK` bit 6, `CS` bit 7 write) |
| `$F1E000-$F1FFFF` | 8 KiB (4 KiB odd bytes) | R/W | Shared QSound RAM bank 1 (Z80 `$F000-$FFFF`), low byte valid, high byte `$FF` |

*Pang! 3* is the sole non-QSound board with an EEPROM: it maps a 93C46 in x16 mode
(64 x 16-bit words) at `$80017A-$80017B` behind its Mach215 decryption PAL, which also
applies a byte-level address/data XOR cipher to the odd bytes of the 68000 ROM below
`$100000` at load time.

## CPS-A and CPS-B video hardware

### GFX ROM interleaving and B-board PAL banking

CPS-1 graphics ROMs are wired onto a 64-bit bus (`ROM_LOAD64_WORD` / `ROM_LOAD64_BYTE`),
where each 4-byte planar group encodes 8 pixels at 4 bits per pixel (bitplanes 0..3
MSB-first). At board startup, `cps1::rom_layout` reconstructs the logical 64-bit
interleaved GFX ROM from linearly verified `cab-rom` regions, and `decode_gfx_chunky`
pre-decodes every 4 planar bytes into 4 packed 4bpp chunky bytes (two nibbles per byte).

Every tile or sprite code passes through the game's B-board PAL mapper (`GfxMapper`),
which scales the code by layer granularity (`OBJ` / `SCROLL2` x1, `SCROLL1` x2,
`SCROLL3` x4), matches against up to 16 `(layer_mask, start..=end, bank)` rules, and
computes the final ROM tile index within that bank. Unmapped codes are skipped.

### Palette and brightness control

Palette RAM stores 6 pages of 512 colors (3,072 entries total: 32 palettes of 16 pens
per layer across OBJ, SCROLL1, SCROLL2, SCROLL3, STAR1, and STAR2). Writing the
CPS-A `PALETTE_BASE` register (`$80010A`) triggers an immediate copy from GFX RAM
starting at `(val << 8) & 0x3FC00` into palette RAM, controlled by the 6-bit CPS-B
`palette_control` mask: enabled pages consume consecutive 1 KiB blocks from source RAM,
while disabled pages are skipped without advancing the source pointer (matching real
CPS-A DMA behavior).

Each 16-bit palette word encodes `BBBB_RRRR_GGGG_BBBB` (4-bit brightness in bits
15..12, 4-bit R/G/B in bits 11..0):

```text
bright = 15 + (word >> 12) * 2
channel = ((nibble * 17) * bright) / 45
```

Pen 15 (`0x0F`) is transparent on all tile and sprite layers.

### Layers, rowscroll, sprites, and priority masks

The CPS-B `layer_control` register specifies both the 4-slot back-to-front draw order
(2-bit layer IDs in bits 13..6) and per-layer enable bits (checked against each CPS-B
chip's `layer_enable_mask[5]` table):

1. **Starfields 1 and 2**: Optional 32 KiB starfield tables copied from GFX ROM
   (*Forgotten Worlds*, *Strider*), rendered behind tile layers with independent X/Y
   scroll registers (`$800118-$80011E`) and frame-stepped color twinkle.
2. **SCROLL1**: 8x8 tiles on a 64x64 tilemap (`512x512` pixels), with each tile's
   alternating left/right 8x8 half selected by column parity.
3. **SCROLL2**: 16x16 tiles on a 64x64 tilemap (`1024x1024` pixels), supporting
   per-scanline horizontal rowscroll when `VIDEOCONTROL` bit 0 is set (reading signed
   16-bit offsets from `OTHER_BASE` indexed by `(scanline + ROWSCROLL_OFFS) & 0x3FF`).
4. **SCROLL3**: 32x32 tiles on a 64x64 tilemap (`2048x2048` pixels).
5. **OBJ sprites**: Up to 256 hardware entries in the 2 KiB 1-frame-delayed sprite
   buffer (`buffered_obj`, latched at VBlank). Each 4-word entry encodes X, Y, tile
   code, palette/flip attributes, and optional multi-block dimensions (`nx` x `ny`
   16x16 blocks, up to 16x16 blocks per entry). End-of-list is signaled by
   `(attr & 0xFF00) == 0xFF00`. Entries are drawn first to last, and the first opaque
   sprite pixel at a place keeps it, so earlier entries stay in front of later ones.

CPS-B implements per-pen foreground occlusion through four 16-bit `priority` mask
registers. When rendering a tile layer behind sprites, any opaque tile pixel whose
2-bit priority group `(attr >> 7) & 3` has bit `pen` set in the corresponding CPS-B
priority mask sets the screen priority buffer, occluding subsequent sprite pixels at
that coordinate.

### CPS-B per-game register variations and multiplier

Capcom produced over 25 CPS-B chip revisions (`CPS-B-01` through `CPS-B-21` plus
QSound and board-specific variants), permuting the register offsets inside
`$800140-$80017F` as an anti-bootleg measure. Each game's `CpsBConfig` records the
exact byte offsets for:

- `cpsb_addr` / `cpsb_value` (fixed chip ID word read by games during POST),
- `mult_factor1`, `mult_factor2`, `mult_result_lo`, `mult_result_hi` (unsigned 16x16
  to 32-bit hardware multiplier),
- `layer_control`, `priority[0..4]`, `palette_control`, and `layer_enable_mask[0..5]`.

## Audio subsystems

### Standard CPS-1 audio (Z80 + YM2151 + OKI6295)

On standard CPS-1 boards, a 3.579545 MHz Z80 runs from `$0000-$7FFF` (fixed) and
`$8000-$BFFF` (switchable 16 KiB banks from ROM offset `$10000`, selected by writing
`$F004`), with 2 KiB RAM at `$D000-$D7FF`:

| Z80 address | Access | Hardware target |
|---|---|---|
| `$F000-$F001` | R/W | Yamaha YM2151 register select and data/status (`IRQ` wired directly to Z80 `/INT`) |
| `$F002` | R/W | OKI MSM6295 ADPCM command write and status read (256 KiB sample ROM) |
| `$F004` | W | Audio ROM bank select (bit 0) |
| `$F006` | W | OKI MSM6295 pin 7 clock divider select (`0` = /132, `1` = /165) |
| `$F008` | R | Sound latch 0 (written by 68000 at `$800180-$800187`) |
| `$F00A` | R | Sound latch 1 (written by 68000 at `$800188-$80018F`) |

### QSound audio (Kabuki Z80 + built-in QSound HLE)

On CPS-1.5 QSound boards, an 8 MHz Kabuki Z80 communicates with the 68000 through
shared RAM at `$C000-$CFFF` and `$F000-$FFFF`, receives a periodic 250 Hz interrupt
(`8,000,000 / 32,000` T-states), and drives the QSound DSP via `$D000-$D007`:

| Z80 address | Access | Hardware target |
|---|---|---|
| `$0000-$7FFF` | Fetch / R | Kabuki-decrypted 32 KiB window (separate M1 opcode and data tables) |
| `$8000-$BFFF` | R | Unencrypted 16 KiB banked music/sequence ROM (`$10000 + bank * $4000`) |
| `$C000-$CFFF` | R/W | Shared QSound RAM bank 0 (68000 `$F18000-$F19FFF` odd bytes) |
| `$D000` | W | QSound 16-bit data latch high byte |
| `$D001` | W | QSound 16-bit data latch low byte |
| `$D002` | W | QSound command/register address write (commits data latch, clears ready flag) |
| `$D003` | W | Audio ROM bank select (`0..=15`) |
| `$D007` | R | QSound DSP status (`$80` = ready, `$00` = busy) |
| `$F000-$FFFF` | R/W | Shared QSound RAM bank 1 (68000 `$F1E000-$F1FFFF` odd bytes) |

#### Kabuki Z80 decryption

The Kabuki module (`cps1::kabuki`) decrypts the lower 32 KiB of the Z80 ROM using
game-specific `(swap_key1, swap_key2, addr_key, xor_key)` keys. Hardware checks the
Z80 `M1` pin on every read:

- Opcode fetches (`forge_z80::Bus::fetch`) derive the bit-swap selector from
  `(addr + addr_key) & 0xFFFF`.
- Data and operand reads (`forge_z80::Bus::read`) derive the selector from
  `((addr ^ 0x1FC0) + addr_key + 1) & 0xFFFF`.

At startup, the driver precomputes both 32 KiB tables (`opcodes` and `data`) once.

#### Built-in QSound HLE (no `qsound.zip` required)

The real DL-1425 DSP executes an internal mask ROM (`dl-1425.bin`). To satisfy
emuforge's zero-external-BIOS principle, `cps1::qsound` provides a clean-room
high-level emulation of the DL-1425 DSP with zero proprietary ROM bytes:

- Full register map (`$00-$7F` 16 PCM voices with 4.12 fixed-point pitch, looping,
  volume, and echo send; `$80-$92` per-voice stereo pan; `$93` / `$D9` echo feedback
  and delay length; `$BA-$C9` PCM echo sends; `$CA-$D8` 3 fixed-8 kHz ADPCM voices;
  `$DA-$E7` filter/delay/wet/dry/state registers).
- Exact boot/init/refresh/normal state machine (`ready_flag` clears on command write
  and returns `$80` on normal sample ticks).
- Clean-room analytical constant-power stereo pan curve (`round(sin(i * pi / 64) * 16384)`
  for `i = 0..=32`) and standard 4-bit ADPCM step multipliers.
- Mono echo delay line (up to 1,024 samples) with 2-sample moving-average smoothing
  and programmable feedback.

## Inputs, DIP switches, and EEPROM

All CPS-1 inputs are active-low (`0` = pressed, `1` = released):

- **2-player standard / 3-button**: `IN0` (coins, service, starts, test) and `IN1`
  (P1/P2 4-way directions + 3 buttons).
- **6-button fighting kick harness** (*Street Fighter II* family): P1/P2 punches on
  `IN1`, P1/P2 kicks on C-board `IN2` (`in2_addr` inside CPS-B space).
- **3-player and 4-player cabinets**: P1/P2 on `IN1`, P3 on `IN2`, P4 on `IN3`
  (mapped via C-board CPS-B ports on standard boards or `$F1C000`/`$F1C002` on QSound;
  *Saturday Night Slam Masters* packs P3/P4 button 3 into bits 7 and 15 of `IN1`).
- **Quiz cabinets**: 4 answer buttons per player on `IN1`.
- **Rotary dials** (*Forgotten Worlds*): 12-bit signed quadrature counters read via
  `$800052-$80005D` and reset via `$800040`/`$800048`, driven by buttons 2 and 3.

Factory DIP switch defaults are stored per game (`default_dsw[3]`) with runtime
overrides for `dip_a`, `dip_b`, Free Play, and difficulty. On QSound and *Pang! 3*
boards, settings persist in the 93C46 EEPROM; on *Ganbare! Marine Kun*, settings
persist in the 32 KiB M48T35 NVRAM.

## Savestate layout

`Cps1Board` serializes its complete deterministic machine state through `forge-state`
under section tag `CPS1` (version 1), containing:

- `frame_count`, `audio_sample_rem`, `master_cycle`, `ym_cycle`, `oki_master_cycle`,
  `qsound_sample_count`, `qsound_next_irq`, `qsound_irq_pending`,
- `forge-m68000` CPU state, `forge-z80` CPU state, `forge-ym2151` state,
  `forge-oki6295` state, `QSoundHle` (`QSND` v1),
- `Cps1Video` (`CPSV` v1: 192 KiB GFX RAM, 2 KiB buffered OBJ RAM, CPS-A/B registers,
  and decoded 3,072-entry palette RAM),
- 64 KiB main RAM, 2 KiB Z80 RAM, dual 4 KiB QSound shared RAM banks, bootleg extra
  RAM, `Eeprom93c46` (`E93C` v1), `M48t35` (`M48T` v1), sound latches, banking, IRQ
  lines, raster counters, dial positions, and per-game protection latches.

## Known gaps and approximations

- **QSound Q1/Q2 spatial FIR filters**: The built-in QSound HLE uses an analytical
  constant-power pan curve and echo delay line rather than the proprietary 95-tap /
  45-tap FIR tables stored in `dl-1425.bin`. Voices, pitch, looping, stereo balance,
  and echo match normal playback closely, while subtle 3D HRTF phase coloration from
  the proprietary FIR taps is omitted by design.
- **Per-scanline mid-frame register latches**: Except for *Ganbare! Marine Kun*'s
  raster IRQ counters, CPS-A/B registers and palette RAM are rendered once per frame at
  scanline 240. Games that rely solely on VBlank updates are unaffected.
- **CPU bus wait states**: Standard 68000 / GFXRAM bus contention wait states from PAL
  `PRG1`/`PRG2` are not cycle-modeled; both CPUs run at their nominal crystal rates.

## Sources

Hardware behavior, register maps, B-board PAL mappers, Kabuki decryption, QSound HLE
register/state-machine semantics, and ROM set layouts were derived from audited
BSD-3-Clause MAME `mame0289` sources (`src/mame/capcom/cps1.h`,
`src/mame/capcom/cps1.cpp`, `src/mame/capcom/cps1_v.cpp`, `src/mame/capcom/kabuki.cpp`,
`src/devices/sound/qsoundhle.h`, `src/devices/sound/qsoundhle.cpp`, and
`src/devices/machine/upd4701.cpp`). See `ATTRIBUTION.md` for full credits.
