# SNK Neo Geo MVS

The SNK Neo Geo Multi Video System (MVS) is a cartridge-based arcade platform
introduced in 1990. In `cabemu`, the `neogeo` board family emulates the complete
MVS arcade motherboard and cartridge slot using the shared `forge` hardware
cores (`forge-m68000`, `forge-z80`, `forge-ym2610`, `forge-ng-video`, and
`forge-ng-bios`), with full support for both early unencrypted cartridges and
late-era encrypted and protection-equipped MVS boards.

## System architecture and clocks

| Subsystem | Chip | Clock / Rate | Role |
|---|---|---|---|
| Main CPU | Motorola MC68000 | 12.0 MHz | Game logic, VRAM updates, I/O, and sound commands |
| Sound CPU | Zilog Z80A | 4.0 MHz | Sound driver execution, YM2610 control, and M1 banking |
| Video | SNK LSPC2 | 24.0 MHz (6.0 MHz pixel) | 381 sprites (96/line), 8x8 fix layer, raster/VBlank IRQs |
| Audio | Yamaha YM2610 (OPNB) | 8.0 MHz | 4-ch FM, 3-ch SSG, 6-ch ADPCM-A, 1-ch ADPCM-B |
| RTC | NEC uPD4990A | 32.768 kHz | Serial calendar and time pulse |

An NTSC MVS video frame consists of 264 scanlines of 384 pixels (768 MC68000
cycles and 256 Z80 cycles per line), giving a native refresh rate of
`12,000,000 / 202,752` (~59.1856 Hz). Active visible output is 320x224 pixels
(scanlines 24 through 247, hardware raster counter `$110..=$1EF`).

The CPU speed setting scales the MC68000 cycles executed per scanline (stock
100% = 768 cycles/line), while the Z80, YM2610, and display refresh remain
locked to native hardware rates.

## MC68000 memory map

| Address range | Size | Access | Hardware target |
|---|---|---|---|
| `$000000-$00007F` | 128 B | R | BIOS vectors (`REG_SWPBIOS`) or cartridge P-ROM (`REG_SWPROM`) |
| `$000080-$0FFFFF` | ~1 MiB | R | Fixed cartridge P-ROM (plus optional protection overlays) |
| `$100000-$10FFFF` | 64 KiB | R/W | 68000 Work RAM (mirrored through `$1FFFFF`) |
| `$200000-$2FFFFF` | 1 MiB | R/W | Banked cartridge P-ROM window, bank register, and cart protection I/O |
| `$300000-$31FFFF` | I/O | R/W | Read even: P1 stick/buttons; Read odd: DIP switches (`$300001`) / Test (`$300081`); Write: Watchdog kick |
| `$320000-$33FFFF` | I/O | R/W | Even: Z80 reply (R) / command + NMI (W); Odd: `REG_STATUS_A` (coins, service, RTC) |
| `$340000-$35FFFF` | I/O | R | Even: P2 stick/buttons |
| `$380000-$39FFFF` | I/O | R/W | Read even: `REG_STATUS_B` (MVS flag, memcard detect, P1/P2 Start); Write: memcard bank (`$380011`), RTC (`$380051`) |
| `$3A0000-$3BFFFF` | I/O | W | 74HC259 addressable system latch (shadow, vectors, memcard locks, fix select, SRAM lock, palette bank) |
| `$3C0000-$3DFFFF` | I/O | R/W | LSPC2 VRAM address, data, modulo, raster counter, mode, timer, and IRQ acknowledge |
| `$400000-$7FFFFF` | 8 KiB | R/W | Active palette RAM bank (4,096 16-bit colors, mirrored) |
| `$800000-$BFFFFF` | 2 KiB | R/W | Memory card SRAM on odd bytes (guarded by dual lock latches) |
| `$C00000-$CFFFFF` | 128 KiB | R | System BIOS ROM (`forge-ng-bios` or developer override) |
| `$D00000-$DFFFFF` | 64 KiB | R/W | Battery-backed MVS backup SRAM (guarded by `REG_SRAMLOCK` / `REG_SRAMUNLOCK`) |

Interrupt priorities on MVS hardware are:

- IPL 3: Cold-boot IRQ (acknowledged via `REG_IRQACK` bit 0)
- IPL 2: LSPC2 programmable raster/pixel timer IRQ (acknowledged via bit 1)
- IPL 1: LSPC2 vertical blanking IRQ (acknowledged via bit 2)

## Z80 audio subsystem and YM2610

The Z80 runs at 4 MHz with 2 KiB of private work RAM at `$F800-$FFFF` and
accesses either the built-in `SM1` ROM (when `REG_BRDFIX` is asserted or no
cartridge M1 ROM is present) or the cartridge `M1` ROM:

- `$0000-$7FFF`: fixed 32 KiB window
- `$8000-$BFFF`: 16 KiB banked window (`IN ($0B)`, upper address byte selects bank)
- `$C000-$DFFF`: 8 KiB banked window (`IN ($0A)`)
- `$E000-$EFFF`: 4 KiB banked window (`IN ($09)`)
- `$F000-$F7FF`: 2 KiB banked window (`IN ($08)`)

68000 writes to `$320000` latch the sound command byte and trigger a Z80 NMI
when enabled via `OUT ($08)` (disabled via `OUT ($18)`). The Z80 reads the
command on port `$00`, clears the latch by writing port `$00`, and posts replies
back to the 68000 on port `$0C`.

Ports `$04-$07` connect directly to the `forge-ym2610` OPNB synthesizer. One
native YM2610 sample is generated every 216 MC68000 cycles (55,555.56 Hz) and
deterministically resampled to 44,100 Hz stereo `i16` PCM. ADPCM-A and ADPCM-B
sample ROMs (`adpcma` and optional `adpcmb`) are fed directly to the YM2610
decoders.

## LSPC2 video and banked fix layer

`forge-ng-video` implements LSPC2 scanline rendering:

- **Backdrop and palettes:** Dual 8 KiB banks of 16-bit colors (5-bit RGB plus
  a shared dark bit forming 6-bit DAC levels, halved in global shadow mode).
- **Sprites:** Up to 381 vertical sprite strips (16 pixels wide, up to 32 tiles
  tall), horizontal and vertical shrinking via the L0 ROM table, sticky chains,
  hardware 4-frame and 8-frame auto-animation, and a hardware limit of 96 active
  sprites evaluated per scanline. Sprite C-ROM tiles are pre-packed into 4bpp
  words after cartridge decryption and plane reordering.
- **Fix layer:** 40x28 visible 8x8 tile overlay stored column-major at VRAM
  `$7000-$74FF`, selecting either BIOS `SFIX` (`REG_BRDFIX`) or cartridge `S1`
  (`REG_CRTFIX`).
- **Banked fix layer (`CMC42` and `CMC50`):** Later cartridges expand the fix
  layer beyond 128 KiB (up to 512 KiB or 1 MiB) and use VRAM `$7500-$75FF` as a
  per-line or per-column bank table. `cabemu` implements both hardware banking
  modes:
  - Mode 1 (line-based banking, used on `CMC42` and early `CMC50` boards such as
    *Garou: Mark of the Wolves* and *Metal Slug 3*): parses `$7500/$7580`
    control pairs to select one of four 4,096-tile banks per tile row.
  - Mode 2 (tile-group banking, used on `CMC50` boards such as *The King of
    Fighters 2000* and *SNK vs. Capcom: SVC Chaos*): reads 2-bit bank indices
    packed six columns per word from `$7500 + ((y - 1) & 31) + 32 * (x / 6)`.

## Built-in BIOS and firmware override

No external `neogeo.zip` BIOS archive is required. `cabemu` uses the clean-room
open-source `forge-ng-bios` MVS BIOS, `SFIX` font ROM, and `SM1` sound driver.
When the built-in BIOS is active, `TRAP #15` service calls inside `$C00000-$C7FFFF`
handle `MESS_OUT` VRAM display lists, `READ_CALENDAR` BCD calendar reads from
the uPD4990A RTC, `CARD` memory-card operations, and Soft-DIP difficulty
overrides.

The Region setting rebuilds the built-in BIOS with the matching region byte
(Japan, USA, or Europe). Free Play maps to MVS hardware DIP 7 (`$300001` bit 6,
active-low), and the cabinet Service/Test setting asserts MVS hardware DIP 1
and the `$300081` test bit.

When a developer provides a dump of their own MVS BIOS via
`set_firmware_override` (or `cabemu-dev run --firmware`), `cabemu` detects and
byte-swaps little-endian dumps automatically, disables the built-in `TRAP #15`
intercepts, and executes the supplied BIOS directly.

## Cartridge encryption and protection chips

Neo Geo MVS cartridges evolved through several generations of anti-piracy chips
and board-specific logic. All static decryption tables and runtime protection
behaviors in `cabemu` are ported from audited BSD-3-Clause MAME `mame0289`
sources:

- **PRO-CT0 / ALPHA-8921:** Early sprite serializer repurposed as a bus
  security challenge-response device at `$200000-$2FFFFF` (for example on
  *Fatal Fury 2* and *Super Sidekicks*).
- **Altera ROM overlays (`PROGSF1` / `PROGEOP`):** Runtime overlay chips that
  intercept fixed P-ROM header reads (*The King of Fighters '98*) or feed
  bit-serial security data from `$2FFFE0-$2FFFEF` (*Metal Slug X*).
- **NEO-CMC42 and NEO-CMC50:** Tile-level C-ROM scrambling with per-game XOR
  keys, automatic extraction of embedded `S1` fix-layer tiles from the tail of
  decrypted C-ROM (`sfix_decrypt`), and (on `CMC50`) Z80 `M1` ROM address and
  data decryption keyed from a 16-bit byte sum of the encrypted ROM.
- **NEO-SMA:** Custom P-ROM chip combining bit-swapped data lines, scrambled
  fixed and banked address lines, a 16-bit LFSR pseudo-random register, a
  `$9A37` presence register at `$2FE446`, and per-game scrambled bankswitch
  tables (*The King of Fighters '99*, *Garou*, *Metal Slug 3*, *The King of
  Fighters 2000*).
- **NEO-PCM2:** Two generations of ADPCM V-ROM scrambling: early 16-bit
  address-line swaps (*Metal Slug 4*, *Rage of the Dragons*, *Pochi and Nyaa*)
  and late bit-swapped 16 MiB address/XOR tables (*The King of Fighters 2002*
  through *Samurai Shodown V Special*).
- **KOF2002-family P-ROM block swap:** 512 KiB P-ROM bank permutations combined
  with `CMC50` and `PCM2`.
- **NEO-PVC:** Late-era protection chip combining byte-XOR and middle-word
  P-ROM encryption with an 8 KiB cartridge RAM window at `$2FE000-$2FFFFF`
  implementing hardware RGB palette unpack (`$2FFFE0`), palette pack
  (`$2FFFE8-$2FFFEB`), and masked P-ROM bankswitching (`$2FFFF0-$2FFFFF`).
- **NEO-MVH JAMMA PCBs:** Dedicated single-game JAMMA boards adding an extra
  32-bit sprite scramble, `S1` bit-swap, and (on *The King of Fighters 2003*
  JAMMA PCB) post-decryption `M1` byte permutation on top of `PVC`, `CMC50`,
  and `PCM2`.
- **Additional mappers:** 8 KiB battery-backed cartridge SRAM at
  `$200000-$201FFF` (*Jockey Grand Prix*, *V-Liner*), nibble-swapped overlay
  reads (*Super Bubble Pop*), jumper overlays, and audited bootleg clone
  decryptors and bank controllers.

## Persistence and savestates

- **NVRAM:** The 64 KiB MVS battery-backed SRAM (`$D00000-$D0FFFF`) is exposed
  through `ArcadeDriver::nvram` and `ArcadeDriver::load_nvram` for persistent
  high scores, bookkeeping, and Soft-DIP storage.
- **Savestates:** Complete machine state is serialized deterministically under
  the `NGMV` section tag (wrapping `forge-m68000`, `forge-z80`,
  `forge-ng-video`, `forge-ym2610`, the `RTC ` uPD4990A section, and the `CPRT`
  cartridge protection section including `A892` for ALPHA-8921), plus all RAM
  banks, system latches, watchdog state, and audio resampler phase.

## Sources

- NeoGeo Development Wiki (`wiki.neogeodev.org`): memory map, LSPC2 display
  timing, sprites, shrinking, fix layer, palettes, YM2610, uPD4990A, `MESS_OUT`,
  and `CARD` BIOS interfaces.
- Audited MAME `mame0289` (`BSD-3-Clause`) sources for cartridge encryption,
  protection devices, fix-layer banking, and ROM set layouts (listed in
  [Attribution](../../ATTRIBUTION.md)).
- `emuforge/ngemu` (`MPL-2.0`) MVS bus, watchdog, RTC, and built-in BIOS
  integration.

## Simplifications and caveats

- **RTC epoch:** To guarantee deterministic playback and savestate equivalence,
  the uPD4990A calendar starts at a fixed deterministic epoch (`1995-01-01
  00:00:00`) and advances strictly by emulated video frames rather than host
  wall-clock time.
- **Cabinet link and multi-slot switching:** Emulation models a single-slot MVS
  cabinet; multi-slot cartridge switching and serial link-cable multiplayer
  (`Riding Hero`, `League Bowling`, `Thrash Rally`) are not modeled.
- **Memory card persistence:** The 2 KiB memory card is present, formatted on
  demand, and preserved in savestates, while `.sav` persistence currently stores
  the 64 KiB MVS motherboard SRAM.
