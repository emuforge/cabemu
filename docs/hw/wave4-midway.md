# Wave 4: Midway Y/T/W/X-Unit, Exidy 440, and Art & Magic Hardware

This document describes the six arcade hardware families implemented in `cab-midway`
(`crates/cab-midway/src/midway/`): 35 parent sets and 97 clones (132 sets total),
derived exclusively from audited MAME `mame0289` (`BSD-3-Clause`) sources.

## Driver Summary

| Driver ID | Hardware Family | Main CPU(s) | Sound Hardware | Video / Blitter | Sets (Parents + Clones) |
|---|---|---|---|---|---|
| `midyunit` | Williams / Midway Y-Unit & Z-Unit | TMS34010 @ 40 / 48 / 50 MHz | Williams CVSD, NARC dual-6809, or ADPCM (6809E + YM2151 + HC55516 / OKI6295 + DAC) | 512 KiB VRAM, Y-Unit 10-reg DMA, auto-erase, 15-bit xRGB555 (4/6/8bpp) | 54 (9 + 45*) |
| `midtunit` | Midway T-Unit | TMS34010 @ 50 MHz | Williams ADPCM (MK1, NBA Jam, NBA Jam TE, Judge Dredd) or Midway DCS 2K ADSP-2105 (MK II) | 1 MiB VRAM, DMA2 (scaling, clip, skip, 1..=8bpp), 32768 xRGB555 | 29 (5 + 24) |
| `midwunit` | Midway Wolf-Unit | TMS34010 @ 50 MHz | Midway DCS 8K (ADSP-2105 @ 10 MHz + SPORT1 autobuffer) | 1 MiB VRAM, DMA2, 32768 xRGB555 | 25 (6 + 19) |
| `midxunit` | Midway X-Unit | TMS34020 @ 40 MHz | Midway DCS 2K+UART (ADSP-2105 @ 10 MHz) | 1 MiB VRAM, DMA2 (fixed VRAM pixel/color banks), 32768 xRGB555 | 3 (1 + 2) |
| `exidy440` | Exidy 440 System | MC6809E @ 1.6224 MHz | MC6809 @ 3.2448 MHz + MC6844 4-ch DMA + 4x HC55516 CVSD (50.7 kHz) | 320x240 (236 on Top Secret) 4bpp VRAM + 16x16 sprite overlay, FIRQ beam/VBlank | 15 (11 + 4) |
| `artmagic` | Art & Magic | MC68000 @ 12.5 MHz + TMS34010 @ 40 MHz | OKI MSM6295 (banked 512 KiB) | TMS34010 host interface + encrypted XOR blitter + TLC34076 RAMDAC (320x256) | 6 (3 + 3) |

*Note: The 12 Y-Unit Mortal Kombat clones (`mkla4`, `mkla3`, `mkla2`, `mkla1`, `mkprot9`, `mkprot8`, `mkprot4`, `mkyturbo`, `mkyturboe`, `mknifty`, `mknifty666`, `mkla3bl`) reference parent `"mk"` in `midtunit`.*

---

## Shared Subsystems

### Midway DMA2 Video & Blitter (`dma2.rs`)

Shared by `midtunit`, `midwunit`, and `midxunit`:

- **Local VRAM**: 1 MiB (`512 KiW`) storing 8-bit pixel index in the low byte and palette index in the high byte. T-Unit and Wolf-Unit select pixel vs. palette access via the board control register (`videobank_select`); X-Unit exposes dedicated fixed pixel-data (`0x0000_0000`) and color (`0x0080_0000`) windows.
- **Shift register (`SRT`)**: 1024-word (`2 x 512`) shift register backing TMS34010/34020 `shiftreg_read` / `shiftreg_write` for fast row clears and screen auto-erase.
- **Palette RAM**: 32,768-entry 15-bit xRGB555 palette with a pre-expanded RGBA8888 lookup table rebuilt on write.
- **DMA2 Blitter**: Supports 1..=8 bpp packed ROM streams, compressed pre-skip / post-skip runs, X/Y flip, 8.8 fixed-point X/Y scaling, start/end row skip (`LRSKIP`), 4-edge hardware clip window (`LEFTCLIP`, `RIGHTCLIP`, `TOPCLIP`, `BOTCLIP` banked via `CONFIG` bit 5), all 16 zero/nonzero copy/color/skip operations, and completion interrupt (`INT1`) timing.
- **Display timing helpers**: `tms_begin_scanline`, `tms_display_params`, and `tms_end_scanline` implement TI TMS34010 `DPYADR` decrement-by-`UDT` + `ORG`/XOR and TMS34020 `DPYNX` / `DINC` addressing directly.

### Midway DCS Audio Board (`dcs.rs`)

Shared by `midtunit` (Mortal Kombat II, `Dcs2k`), `midwunit` (`Dcs8k`), and `midxunit` (`Dcs2kUart`):

- **CPU**: Analog Devices ADSP-2105 (`forge-adsp21xx`) @ 10 MHz (16-bit data / 24-bit program memory).
- **Boot loader**: On `/RESET` release (`dcs_boot()`), unpacks `pagelen = (rom[bank_base + 6] + 1) * 8` 24-bit opcodes from the selected 4 KiW boot EPROM bank into internal PM.
- **Host latches**: Bidirectional 16-bit command/response latches with `LCTRL_INPUT_EMPTY` (`0x0800`) and `LCTRL_OUTPUT_EMPTY` (`0x0400`) flags; host writes assert ADSP `IRQ2`, and DCS writes on X-Unit raise an output-full IRQ2 back to the TMS34020.
- **SPORT1 Autobuffer DMA**: Captures signed 16-bit PCM samples directly from the ADSP-2105 SPORT1 transmit autobuffer (`DM 0x3FEF` / `0x3FF5`) at the programmed SCLKDIV sample rate and mixes them into `AudioMixer`.

### Midway Serial PIC Security (`midway_pic.rs`)

Shared by `midwunit` (`PicWiring::WolfUnit`) and `midxunit` (`PicWiring::XUnit`):

- **Authentic PIC16C57 execution**: When a `"pic"` ROM dump is loaded (`mk3`, `umk3`, `wwfmania`, `openice`, `nbahangt`, `rmpgwt`, `revx` and clones), `MidwaySerialPic::new_emulated` executes the actual Microchip PIC16C57 firmware on `forge-pic16c5x` @ 4 MHz with exact Port A / Port B / Port C handshake wiring (`midwayic.cpp`).
- **Deterministic serial fallback**: When no PIC dump is present (e.g. prototypes `mk3p40`, `wwfmaniap`, or synthetic tests), `MidwaySerialPic::new_serial_sim` reproduces the Midway serial number shift register and status handshake deterministically from the game's 3-digit serial prefix and year.

### Williams MC6809E Sound Boards (`williams_sound.rs`)

Shared by `midyunit` and `midtunit`:

- **CVSD (`WilliamsSoundKind::Cvsd`)**: Single MC6809E @ 2 MHz + MC6821 PIA + YM2151 (3.579545 MHz) + HC55516 CVSD + 8-bit DAC. Used on Y-Unit early titles (`trog`, `smashtv`, `hiimpact`, `shimpact`, `strkforc`, `yunittst`).
- **NARC (`WilliamsSoundKind::Narc`)**: Dual MC6809E @ 2 MHz (master + slave) + YM2151 + HC55516 CVSD + dual 8-bit DACs + talkback/sync pulse. Used on Z-Unit (`narc`).
- **ADPCM (`WilliamsSoundKind::Adpcm`)**: Single MC6809E @ 2 MHz + YM2151 + OKI MSM6295 (1 MHz, Pin 7 High, banked lower 128 KiB + fixed upper 128 KiB) + 8-bit DAC + delayed external IRQ line for self-test. Used on Y-Unit late titles (`term2`, `mkla*`, `totcarn`) and T-Unit (`mk`, `nbajam`, `nbajamte`, `jdreddp`).
- **Hidden RAM protection overlay**: `set_hidden_ram(start, end, init_from_rom0_bank0)` maps the per-game copy-protection RAM window inside master 6809 ROM space (including bank-0 ROM prefill on `SOUND_CVSD_SMALL` boards).

---

## Board-Specific Details

### 1. Williams / Midway Y-Unit & Z-Unit (`midyunit`)

- **Memory map**:
  - `0x0000_0000..=0x001F_FFFF`: 512 KiB local VRAM (`videobank_select` selects pixel low byte vs. palette high byte).
  - `0x0100_0000..=0x010F_FFFF`: 128 KiB main DRAM.
  - `0x0140_0000..=0x0140_FFFF`: 8 KiB window into 32 KiB 4-page CMOS NVRAM (`cmos_page` from control bits 6..=7).
  - `0x0180_0000..=0x0181_FFFF`: 8192-word xRGB555 palette RAM (masked to `0x00FF` for 4bpp, `0x0FFF` for 6bpp, `0x1FFF` for 8bpp). Two words that alias one pen under the mask leave the pen the colour of the later write (MAME `midyunit_v.cpp` `paletteram_w`), so the pen colours are kept beside palette RAM.
  - `0x01A0_0000..=0x01A0_009F` (mirror `0x01A8_0000`): 10-register Y-Unit DMA blitter (41 ns/pixel completion timer driving `INT1`) plus hardware auto-erase (copies VRAM row `510 + (line & 1)` onto `rowaddr - 1` when `autoerase_enable` is active).
  - `0x01C0_0000..=0x01C0_007F`: 6 input ports (`IN0`, `IN1`, `IN2`, `DSW`, `UNK0`, `UNK1`) + protection FIFO / CMOS write enable (`0x01C0_0060`).
  - `0x01E0_0000..=0x01E0_001F`: Sound command + reset write (also latches ADC0844 channel on Terminator 2).
  - `0x01F0_0000..=0x01F0_001F`: System control register (CMOS page, `videobank_select`, `/autoerase_enable`).
  - `0x0200_0000..=0x05FF_FFFF`: 8 MiB unpacked GFX ROM (4bpp, 6bpp, or 8bpp planes unpacked at init; `mkla3bl` performs its custom 4 MiB GFX rearrangement prior to 6bpp unpacking).
  - `0xFF80_0000..=0xFFFF_FFFF`: 1 MiB main program ROM (with deterministic security GAL counter overlay at `0xFFFF_F400..=0xFFFF_F40F` on `mkyturbo`, `mkyturboe`, `mknifty`, `mknifty666`).
- **Screen geometry**:
  - Z-Unit (`narc*`): `512 x 400` @ `54.8242 Hz` (`VIS_MIN_X=122`, `VIS_MIN_Y=27`, `TOTAL_LINES=433`).
  - Y-Unit (all others): `410 x 256` @ `54.70684 Hz` (`VIS_MIN_X=90`, `VIS_MIN_Y=20`, `TOTAL_LINES=289`); `term2*` flips X horizontally (`ORIENTATION_FLIP_X`) to match the mirrored cabinet reflection.
- **Shift-register transfers**: with `DPYCTL.SRT` set, only accesses inside VRAM (`0x0000_0000..=0x001F_FFFF`) become row transfers; DRAM (and the stack in it) is read and written as usual.
- **Per-game protection**: Complete FIFO protection tables for `trog`, `hiimpact`, `shimpact`/`yunittst`, `strkforc`/`saurnfrnt` (DRAM read at `0x010A_4390 << 4`), `mk*`, `term2*` (plus per-revision `term2_hack_w` at `0x010A_A0E0..=0x010A_A0FF`), and `totcarn`.

### 2. Midway T-Unit (`midtunit`)

- **Memory map**: 512 KiB DRAM, 16 KiB CMOS NVRAM, DMA2 VRAM/palette/registers, 400x254 @ `54.70684 Hz`, 8 MiB / 16 MiB GFX ROM, 1 MiB main ROM.
- **Sound**: Williams ADPCM (`mk`, `nbajam`, `nbajamte`, `jdreddp`) with 43-byte hidden RAM overlays, or Midway DCS 2K (`mk2` and all 10 clones).
- **Protection**: Exact per-game protection overlays for MK1 (`0x01B0_0000..=0x01B6_FFF0`), MK Turbo (`0xFFFF_F400`), MK2 (`0x01B0_0000`), NBA Jam / TE (`0x01B0_0000` 5-word FIFO), and Judge Dredd (`0x01B0_0000`).

### 3. Midway Wolf-Unit (`midwunit`)

- **Memory map**: 512 KiB DRAM, 48 KiB CMOS NVRAM, DMA2 + 16 MiB GFX ROM, DCS 8K sound, PIC16C57 security, 400x254 @ `54.70684 Hz`.
- **Quirks**: WWF WrestleMania I/O register address shuffle (`0x0180_0000` / `0x0187_FFE0` remapping); UMK3 palette RAM circular-buffer write timing penalty; automatic 4-player DIP bit configuration on `openice` and `nbahangt`.

### 4. Midway X-Unit (`midxunit`)

- **Hardware**: TMS34020 @ 40 MHz, 1 MiB DRAM, 8 KiB CMOS NVRAM, DMA2 (fixed pixel/color VRAM windows), DCS 2K+UART sound, PIC16C57 security, ADC0848 8-channel A/D converter for 3-player optical light-guns, SCC2691 UART stub, 400x254 @ `54.70684 Hz`.

### 5. Exidy 440 System (`exidy440`)

- **Main CPU**: MC6809E @ 1.6224 MHz (`12.9792 MHz / 8`), banked ROM (`0x4000..=0x7FFF` with bank 15 upper 8 KiB mapped to EEROM), 4 KiB work RAM, 8 KiB image RAM, 240x512 4bpp VRAM (256-row window via `scanline_reg`), dual 256-color palette banks (`palettebank_io` / `palettebank_vis`), 16x16 sprite overlay, FIRQ from VBlank or light-gun beam hit (`latched_x = ((beamx + 1)/2 + 3) ^ 2`).
- **Audio CPU**: MC6809 @ 3.2448 MHz (`12.9792 MHz / 4`), MC6844 4-channel DMA controller feeding 4 independent HC55516/MC3418 CVSD decoders at exact 50.7 kHz (`AUDIO_CPU_HZ / 64`) with per-channel stereo panning and volume.
- **Game quirks**: `claypign` protection read (`0x76` at `0x2EC0..=0x2EC3`), `topsecex` 236-line visible area + Y-scroll + rotary dial/button ports (`0x2EC5..=0x2EC7`), `showdown` / `yukon` extra ROM bank 0 window.

### 6. Art & Magic (`artmagic`)

- **Dual CPUs**: MC68000 @ 12.5 MHz + TMS34010 @ 40 MHz communicating via the TMS34010 16-bit host interface (`HSTADRL`, `HSTADRH`, `HSTDATA`, `HSTCTLL`, `HSTCTLH`) and `INTIN`/`INTOUT` interrupts. A host `HSTDATA` access whose address is in the GSP's on-chip I/O window (`0xC000_0000..=0xC000_01FF`) goes to those registers with the GSP-side rules, so the host can set `INTOUT` in `HSTCTLL` (Stone Ball's boot handshake).
- **Video**: 320x256 @ 60 Hz, TLC34076 256-color RGB888 RAMDAC, encrypted XOR blitter (`ultennis`, `cheesech`, `stonebal` XOR key tables).
- **Audio & NVRAM**: Banked OKI MSM6295 ADPCM (`oki_bank`), 2 KiB 28C16 EEPROM, per-game protection state machine (`ultennis` / `cheesech` / `stonebal`).

---

## Player Controls

- **Twin-stick shooters (`smashtv`, `totcarn`)**:
  - Move: D-pad or Left analog stick (`axes[p][0..2]`).
  - Aim / Fire: Right analog stick (`axes[p][2..4]`) OR 4-way face buttons (`BTN4` = Up, `BTN1` = Down, `BTN3` = Left, `BTN2` = Right).
  - Bomb (`totcarn`): `START` or `BTN5`.
- **Light-gun shooters (`term2`, `revx`, `exidy440`)**:
  - `term2` aims with the shared `cab_drivers::gun` aim (stick position or mouse, see `docs/using.md`): `FrameInput::guns[0..2]` feed the ADC channels 0-3 (P1 X, P1 Y, P2 X, P2 Y) as `0..=255`, X falling to the right (`PORT_REVERSE` in MAME `midyunit.cpp`; the picture is mirrored with it), trigger and second button to `IN0` bits `0x0010`/`0x0020` (P1) and `0x1000`/`0x2000` (P2).
  - With no saved CMOS, `term2` first asks to calibrate both guns on three targets (upper left, centre, lower right). With the sight on each target the readouts are the linear `0..=255` values of that pixel (upper left at `(16, 6)` reads `10, 6`), so a calibration made with the sight puts later shots under it.
  - `revx` takes the shared aim for its three guns on ADC0848 channels 0-5 (X falling to the right, `PORT_REVERSE` in MAME `midxunit.cpp`), trigger and bomb in `IN0`/`IN1`. Its first boot asks to calibrate the guns like `term2`; the readouts match the aim (`0.27, 0.36` reads `69, 91`).
  - `exidy440` gun games (all but *Top Secret*, *Showdown* and *Yukon*) take the shared aim as `an0`/`an1` `0..=255`, the beam at `an * 320 / 256` across and `an * height / 256` down; *Cheyenne*'s "choose a gang" screen picks the panel under the sight.
  - `topsecex`: Pointer X delta or analog stick drives the rotary dial; `BTN1`/`BTN2` fire/action.
- **6-button fighters (`mk*`, `mk2*`, `mk3*`, `umk3*`, `wwfmania*`)**:
  - Standard 6-button layout (`BTN1`..`BTN6`: High Punch, Block, High Kick, Low Punch, Low Kick, Run / Block 2).
- **3-player and 4-player cabinets (`trog`, `hiimpact`, `shimpact`, `nbajam*`, `openice*`, `nbahangt*`, `rmpgwt*`, `jdreddp`, `stonebal`)**:
  - All 4 `input.pads[0..4]` slots are wired directly to their hardware player ports, coin chutes, and Start switches.

---

## Savestate Section Tags

| Tag | Version | Scope |
|---|---|---|
| `MYUN` | 2 | `MidYUnitDriver` (Z-Unit & Y-Unit main state, VRAM, palette, CMOS, DMA, protection, `WSND`, `AMIX`); version 2 adds each pen's colour word |
| `MTUN` | 1 | `MidTUnitDriver` (T-Unit main state, `DMA2`, `WSND` or `MDCS`, protection, `AMIX`) |
| `MWUN` | 1 | `MidWUnitDriver` (Wolf-Unit main state, `DMA2`, `MDCS`, `MPIC`, `AMIX`) |
| `MXUN` | 1 | `MidXUnitDriver` (X-Unit main state, `DMA2`, `MDCS`, `MPIC`, ADC0848, UART, `AMIX`) |
| `E440` | 1 | `Exidy440Driver` (dual MC6809, VRAM/sprite/palette, EEROM, MC6844 + 4x HC55516, `AMIX`) |
| `ARTM` | 1 | `ArtMagicDriver` (MC68000, TMS34010, TLC34076, blitter, 28C16 EEPROM, protection, OKI6295, `AMIX`) |
| `DMA2` | 1 | `MidwayDma2` shared video/blitter subsystem |
| `MDCS` | 1 | `DcsBoard` shared ADSP-2105 DCS audio subsystem |
| `MPIC` | 1 | `MidwaySerialPic` shared PIC16C57 / serial security subsystem |
| `WSND` | 1 | `WilliamsSound` shared CVSD / NARC / ADPCM 6809 sound subsystem |

---

## Excluded MAME Sets

- `midyunit`: `mkyawdim`, `mkyawdim2`, `mkyawdim3`, `mkyawdim4` (Z80-based Yawdim bootlegs; `forge-z80` is not in `cab-midway/Cargo.toml`), and `mkrep` (`MACHINE_NOT_WORKING | MACHINE_UNEMULATED_PROTECTION` in MAME).
- `exidy440`: `showdown4` (`MACHINE_NOT_WORKING` in MAME; undumped PLD).
- `artmagic`: `shtstar` (`MACHINE_NOT_WORKING` in MAME; unemulated protection and 13 undumped PLDs).

---

## Audited Source Attribution (`mame0289`)

All hardware behavior, memory maps, clocks, protection sequences, and ROM manifests were
consulted exclusively from audited MAME `mame0289` sources under `BSD-3-Clause`:

| Reference File (`mame0289`) | License | Copyright Holders |
|---|---|---|
| `src/mame/williams/midyunit.h`, `midyunit.cpp`, `midyunit_m.cpp`, `midyunit_v.cpp` | `BSD-3-Clause` | Alex Pasadyn, Zsolt Vasvari, Ernesto Corvi, Aaron Giles |
| `src/mame/williams/midtunit.h`, `midtunit.cpp`, `midtunit_m.cpp`, `midtunit_v.h`, `midtunit_v.cpp`, `midtunit_v.ipp` | `BSD-3-Clause` | Alex Pasadyn, Zsolt Vasvari, Ernesto Corvi, Aaron Giles |
| `src/mame/williams/midwunit.h`, `midwunit.cpp`, `midwunit_m.cpp` | `BSD-3-Clause` | Aaron Giles, Ernesto Corvi |
| `src/mame/williams/midxunit.h`, `midxunit.cpp` | `BSD-3-Clause` | Aaron Giles |
| `src/mame/shared/dcs.h`, `dcs.cpp` | `BSD-3-Clause` | Aaron Giles |
| `src/mame/shared/midwayic.h`, `midwayic.cpp` | `BSD-3-Clause` | Aaron Giles |
| `src/mame/shared/williamssound.h`, `williamssound.cpp` | `BSD-3-Clause` | Aaron Giles |
| `src/mame/exidy/exidy440.h`, `exidy440.cpp`, `exidy440_v.cpp`, `exidy440_a.h`, `exidy440_a.cpp` | `BSD-3-Clause` | Aaron Giles |
| `src/mame/misc/artmagic.h`, `artmagic.cpp`, `artmagic_v.cpp` | `BSD-3-Clause` | Aaron Giles, Nicola Salmoria |
