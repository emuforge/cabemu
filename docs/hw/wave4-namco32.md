# Wave 4 Namco 16/32-Bit Arcade Boards (`cab-namco32`)

The `cab-namco32` crate implements four Namco arcade hardware families sharing
Namco custom video and bus ASICs (`C116`, `C123`, `C148`, `C169`, `C355`,
`C45`):

- `namcos2`: Namco System 2 (61 sets: 28 parents, 33 clones)
- `namcona1`: Namco NA-1 / NA-2 (26 sets: 13 parents, 13 clones)
- `namconb1`: Namco System NB-1 / NB-2 (21 sets: 10 parents, 11 clones)
- `namco_20pacgal`: Namco Ms. Pac-Man / Galaga - 20 Year Reunion and Pac-Man
  25th Anniversary (8 sets: 2 parents, 6 clones)

Total catalog: 116 audited MAME `mame0289` ROM sets (53 parents, 63 clones).

## Shared Namco Custom ASICs

The six custom video/bus ASIC modules under `crates/cab-namco32/src/namco32/`
are shared directly between `namcos2` and `namconb1`:

| Module | ASIC | Function | Performance Notes |
|---|---|---|---|
| `c116.rs` | Namco C116 | 8192-entry 24-bit RGB palette RAM, 8 raster/clipping registers (POSIRQ via reg 5), black/white/shadow pen LUT | Cached `[u8; 4]` RGBA LUT updated lazily on palette writes; `resolve_rgba` uses `as_chunks_mut::<4>().0` |
| `c123.rs` | Namco C123 | 6-layer tilemap generator (4 scrolling 64x64 layers + 2 fixed 36x28 layers), 8x8x8bpp tiles + 1bpp transparency mask | Horizontal 8-pixel tile-span loops, power-of-two index masking, pre-decoded palette base and flip-screen scroll offsets |
| `c148.rs` | Namco C148 | Dual-CPU 68000 interrupt and bus controller (CPU, VBLANK, POSIRQ, SCI, EXIRQ levels; linked Master/Slave IRQ; EXT1/EXT2 reset lines) | Auto-acknowledges VBLANK on CPU IACK (Phelios compatibility) without per-cycle polling |
| `c169.rs` | Namco C169 | Dual affine ROZ (rotate/zoom) tilemap generator with 256x256 master map, 16x16x8bpp tiles + 1bpp mask, per-scanline mode (`mode == 0x8000`) | Dedicated 1:1 axis-aligned fast path when `incxy == 0 && incyx == 0 && incxx == 0x10000` |
| `c355.rs` | Namco C355 | Hardware zoomed sprite engine (up to 256 multi-tile 16x16x8bpp sprites, double-buffered VBLANK swap, page 1 -> page 0 mirroring) | Persistent `render_buf` and `sprite_list` buffers (zero per-frame heap allocation); stack `[u16; 1024]` `tx_lut` for horizontal zoom spans |
| `c45.rs` | Namco C45 | Perspective roadway generator (64x64 16x16x2bpp road map, per-scanline zoom/X-offset/priority/color, optional 256-byte CLUT PROM) | Decodes 2bpp planar tiles into a flat 8-bit cache on write; horizontal per-column cached tile-row walks |

## Namco System 2 (`namcos2`)

### System architecture and clocks

| Subsystem | Chip | Clock / Rate | Role |
|---|---|---|---|
| Master CPU | Motorola MC68000 (`forge-m68000`) | 12.288 MHz (`49.152 MHz / 4`) | Main game logic, C148 master bus/reset control, video setup |
| Slave CPU | Motorola MC68000 (`forge-m68000`) | 12.288 MHz (`49.152 MHz / 4`) | Co-processor math, physics, sprite/ROZ/road preparation |
| Sound CPU | Motorola MC6809 (`forge-m6809`) | 2.048 MHz (`49.152 MHz / 24`) | Banked 16 KiB ROM audio driver, 120 Hz periodic IRQ |
| FM Audio | Yamaha YM2151 (`forge-ym2151`) | 3.579545 MHz (`55,930.39 Hz` out) | 8-channel 4-op FM synthesis (mixer gain scaled for `forge-ym2151` `>> 2` output) |
| PCM Audio | Namco C140 (`forge-namco-c140`) | `21,333.33 Hz` (`49.152 MHz / 384 / 6`) | 24-channel 8-bit/mu-law stereo PCM (`Variant::C140`, `BankMode::System2`) |
| I/O MCU | Namco C65 / C68 HLE (`namcos2_asic.rs`) | Frame-synced at scanline 200 | Clean-room zero-BIOS I/O, coin/credit, DIP, analog, and light-gun HLE |
| Serial I/O | Namco C139 SCI (`namcos2_asic.rs`) | Memory-mapped `0x480000..0x4BFFFF` | Link-cabinet serial RAM/status stub for racing games |
| NVRAM | 8 KiB battery SRAM | `0x180000..0x183FFF` (odd bytes) | High scores, book-keeping, and per-game settings |

Display timing uses `288x224 @ 60.6061 Hz` across 264 scanlines (VBLANK at
scanline 240; C116 POSIRQ mid-screen raster splits supported via band rendering
with per-game `update_before_posirq` timing for `assault`, `finallap`,
`burnforc`, `valkyrie`, `phelios`, `rthun2`, `marvland`, `ordyne`, `dsaber`,
and `finehour`).

### Six System 2 PCB graphics variants

1. **Standard System 2 (`S2BoardKind::Standard`)**: `C123` + `NamcoS2Sprites`
   (C106/C134/C135) + `NamcoS2Roz` (C102 8bpp affine ROZ). Covers *Assault*,
   *Assault Plus*, *Burning Force*, *Cosmo Gang the Video*, *Dirt Fox*,
   *Dragon Saber*, *Finest Hour*, *Golly! Ghost!*, *Bubble Trouble*, *Kyuukai
   Douchuuki*, *Marvel Land*, *Mirai Ninja*, *Ordyne*, *Phelios*, *Rolling
   Thunder 2*, *Super World Stadium* ('91/'92/'93), and *Valkyrie no Densetsu*.
2. **Final Lap Roadway (`S2BoardKind::FinalLap`)**: `C123` + `NamcoS2Sprites`
   (32 KiB extended sprite RAM on *Final Lap 1/2/3*) + `C45` Road + `C116`
   unmapped-register `0xFF` quirk on *Final Lap 1*. Covers *Final Lap 1/2/3*
   and *Four Trax*.
3. **Metal Hawk (`S2BoardKind::MetalHawk`)**: `C123` + `NamcoS2Sprites`
   (unscrambled 32x32 Metal Hawk sprite ROM) + `C169` Dual ROZ. A ROZ map word's bits 9-12 reach
   the tile code as bits 12, 9, 10, 11 (bit 12 to tile bit 9, bits 9-11 to tile bits 10-12);
   the mask ROM takes the word unchanged (`RozCB_metlhawk`).
4. **Steel Gunner (`S2BoardKind::SteelGunner`)**: `C123` + unbuffered `C355`
   zoomed sprites. Covers *Steel Gunner* and *Steel Gunner 2*.
5. **Suzuka 8 Hours (`S2BoardKind::Suzuka8h`)**: `C123` + double-buffered
   `C355` zoomed sprites + `C45` Road. Covers *Suzuka 8 Hours* and *Suzuka 8
   Hours 2*.
6. **Lucky & Wild (`S2BoardKind::LuckyWild`)**: `C123` + double-buffered `C355`
   zoomed sprites + `C45` Road + `C169` Dual ROZ (bit-reversed ROZ mask ROM).

### Zero-BIOS Namco C65 / C68 I/O MCU HLE

System 2 boards use a Hitachi HD63705 (`C65`) or Mitsubishi M37450 (`C68`)
I/O MCU communicating with the Master 68000 through the low 256 bytes of the
2 KiB Dual-Port RAM (`0x460000..0x4601FF`, while `0x100..0x7FF` is shared with
the MC6809 sound CPU). `NamcoC65C68Hle` implements the full DPRAM I/O protocol
clean-room so zero `namcoc65.zip` or `namcoc68.zip` BIOS files are required:

- The DPRAM bytes it posts once a frame (scanline 200), from what the 68000
  programs read and the bytes MAME 0.289 shows there for each switch and DIP
  switch:

  | Offset | Contents |
  |---|---|
  | `0x00` / `0x01` | P1 / P2 held: 7 Start, 6..4 Button 3..1, 3 Up, 2 Down, 1 Left, 0 Right |
  | `0x02` | Held coin and service switches, port C shifted down one bit: 6 Service, 4 Coin 1, 3 Coin 2 |
  | `0x03` / `0x04` | P1 / P2 switches newly pressed this tick |
  | `0x05` | Service newly pressed, coins newly released this tick |
  | `0x08..0x0F` | A/D channels `AN0..AN7` |
  | `0x13`, `0x14`, `0x15` | DIP switches active high (bit 7 test mode), its high nibble, its low nibble |
  | `0x19` / `0x1B` | Coin 1 / Coin 2 counts; the 68000 writes the number it took to `0x16` / `0x17` and the MCU clears that byte |
  | `0x3A` | `0xA6` once the MCU has started; `0x00` from reset release until its first tick (Final Lap waits for the `0x00` before it waits for `0xA6`) |
  | `0x43` | Nonzero while the input block is complete (the slave or the VBLANK handler waits for it) |
  | `0x44` | `1` every tick; games clear it |
  | `0x46` / `0x47` | Coin 1 / Coin 2 counts the 68000 clears when it takes them |

  A coin counts when its switch opens again: the count and its bit in `0x05`
  appear on the tick after release, as on the board in MAME.
- Modern gamepad + pointer mapping profiles (`S2InputProfile`):
  - **Driving (`FinalLap`, `FourTrax`, `Suzuka`, `DirtFox`)**: the driving layout
    (`cab_board::drive`, [using](../using.md#driving-games)): Left Stick X -> wheel `AN5`
    (`0x01..=0xFF`; the D-pad turns it a step a frame and it comes back when let go),
    `R2`/`A` -> accelerator `AN7` (`0x00..=0x80`), `L2`/`B` -> brake `AN6` (`0x00..=0x40`);
    `R1` changes the Low/High Shift Gear lever of Final Lap and Four Trax (`L1` is Low), and
    on Dirt Fox `R1`/`L1` are Gear Shift Up and Down (the cabinet's joystick down and up).
  - **Twin-Stick (`Assault`)**: Left stick / D-pad -> left tread, Right stick
    or face buttons -> right tread, BTN1/BTN2 -> fire and roll.
  - **Flight Stick (`MetalHawk`)**: Left stick / D-pad -> X/Y pitch-roll,
    triggers / BTN2/BTN3 -> altitude throttle.
  - **Light Guns (`SteelGunner`, `GollyGhost`, `BubbleTrouble`, `LuckyWild`)**:
    both guns take the shared `cab_drivers::gun` aim as `0x00..=0xFF`: *Steel Gunner*
    on `AN4`/`AN5` (X) and `AN6`/`AN7` (Y) with trigger and missile, *Golly! Ghost!*
    (reversed, `PORT_REVERSE`) and *Bubble Trouble* on `AN0..AN3`, *Lucky & Wild* P1 on
    `AN4`/`AN2` and P2 on `AN3`/`AN1`. Lucky & Wild's P1 drives on the driving layout (wheel
    `AN5`, brake `AN6`, gas `AN7`, as above), so P1's gun aims with the right stick or the mouse
    (`ArcadeDriver::gun_right_stick_only`) and fires with `R1` or the left mouse button. Golly! Ghost! and Bubble Trouble draw a reticle
    for each gun all through play, so the core draws none; the reticles of Steel Gunner,
    Golly! Ghost!, Bubble Trouble and Lucky & Wild appear under the aimed spot. Open:
    Bubble Trouble lacks the map background with "GRAND MANSION" in one attract scene that
    MAME shows (its ROZ is never written and `gfx_ctrl` stays 0; C123 layers 0-5 are all on), and
    Golly! Ghost!'s "BYE!" bubbles are drawn upside down, which may or may not be the game's own.

### CPU interleave

The master and slave 68000 take turns four times a scanline, each turn's
overshoot carried into its next one so both run their full 12.288 MHz. Games
hand work between the two through shared RAM a few instructions apart:
*Kyuukai Douchuuki*'s slave counts frames right after the master releases it,
and the master tests that count soon after. With one turn a line the order of
the two flipped from frame to frame and its attract never saw the count it
waits for.

### Road boards: sixteen priority levels

The Final Lap, Four Trax, Suzuka 8 Hours and Lucky & Wild boards mix sixteen
levels (MAME 0.289 `namcos2_v.cpp`, `screen_update_finallap` and
`screen_update_luckywld`): tilemap priority `n` at level `2n`, the C45 road
(and Lucky & Wild's C169 ROZ) at every level. Sprites keep all four priority
bits there: System 2 sprites on the Final Lap boards
(`metlhawk_state::sprite_pri_callback_ns2`) and C355 sprites everywhere
(`namco_c355spr.h`, `default_priority`). The other boards mix eight levels and
three sprite priority bits.

### First boot

A blank NVRAM fails the games' own settings check: the screen shows an error
such as `33 TIP` and `EXIT = 1P START`, and waits for Player 1 Start, as on the
board and in MAME. The game writes its settings then, and later boots go
straight to the attract.

### KeyCus and board protection

`read_s2_key` and `read_finallap_prot` implement all System 2 custom key ASICs
(`C137`..`C146` IDs, `MarvelLand` / `RollingThunder2` handshake latch,
`FinalLap` `0x300000` protection counter, `FinalLap3Bootleg` `0x3FFFF0` ID and
NVRAM[0x10] = `0x6B` default, and PRNG registers).

## Namco NA-1 / NA-2 (`namcona1`)

### System architecture and clocks

| Subsystem | Chip | Clock / Rate | Role |
|---|---|---|---|
| Main CPU | Motorola MC68000 (`forge-m68000`) | 12.52825 MHz (`50.113 MHz / 4`) | Main game logic, video DMA/blitter, KeyCus, mailbox |
| Sound / I/O MCU | Mitsubishi M37710 (`forge-m37710`, `Variant::M37710`) | 12.52825 MHz | Optional `c69.bin` (NA-1) / `c70.bin` (NA-2) internal ROM, or clean-room built-in C69/C70 HLE fallback |
| PCM Audio | Namco C219 / ASIC219 (`forge-namco-c140`, `Variant::C219`) | `44,100 Hz` | 16-channel stereo PCM sampling directly from 512 KiB shared work RAM (byte-swapped 16-bit view) |
| Video | Namco C218 + C215 custom PPU | `304x224 @ 60.0 Hz` | 4 scrolling 64x64 tilemaps with line-scroll/line-select, 1 affine ROZ layer, 256 multi-tile 4bpp/8bpp sprites with 1bpp shape mask, DMA blitter, 4096-color palette |
| EEPROM | Parallel 28C16 (2 KiB) / 28C64 (8 KiB on `xday2`) | `0xE00000..0xE03FFF` | Persistent NVRAM for high scores and cabinet configuration |

### Zero-BIOS C69 / C70 MCU HLE fallback

When `c69.bin` or `c70.bin` (`RomFlags::BIOS_OPTIONAL`) is loaded from the user's
archive or via `set_firmware_override`, the driver executes the real `forge-m37710`
CPU core (`Variant::M37710`) with full byte-swapped 512 KiB work RAM sharing,
mailbox IRQ0, and port I/O. When the MCU ROM is absent, `namcona1` automatically
engages a clean-room built-in C69/C70 HLE that releases the 68000 from reset,
populates the board version string (`NAMCO NA-1` / `NAMCO NA-2`) and live
2-player/4-player/quiz input words in shared work RAM, services mailbox commands,
and runs the frame timer without requiring `namcoc69.zip` or `namcoc70.zip`.

### Per-game KeyCus protection

Supports all NA-1 / NA-2 custom key chips at `0xE40000..0xE4000F`:
`Bkrtmaq` (`C348`), `Fa` (`C349`), `Exvania` (`C350`), `Cgangpzl` (`C356`),
`Swcourt` (`C357`), `Swcourtb`, `Emeralda` (`C358`), `Numanath` (`C359`),
`Knckhead` (`C360`), `Quiztou` (`C365`), `Tinklpit` (`C367` 32-bit LFSR
`tinklpit_key_step`), `Xday2` (`C394`, plus printer-ready / battery-OK status),
and `Zelos` / `Bin Bin Bingo`.

## Namco System NB-1 / NB-2 (`namconb1`)

### System architecture and clocks

| Subsystem | Chip | Clock / Rate | Role |
|---|---|---|---|
| Main CPU | Motorola MC68EC020 (`forge-m68020`, `Mc68ec020`) | 24.192 MHz (`48.384 MHz / 2`) | 32-bit game logic, video setup, KeyCus, gun/input reads |
| Sound / I/O MCU | Mitsubishi M37702 (`forge-m37710`, `Variant::M37702`) | 16.128 MHz (`48.384 MHz / 3`) | Optional `c75.bin` internal ROM + external `c75data` program ROM, or clean-room built-in C75 HLE fallback |
| PCM Audio | Namco C352 (`forge-namco-c352`) | `84,000 Hz` (`24.192 MHz / 288`) | 32-channel stereo linear/mu-law PCM with noise/link/filter, resampled to 44.1 kHz |
| Video (NB-1) | Shared `C116` + `C123` + `C355` | `288x224 @ 60.0 Hz` | 6-layer tilemaps + double-buffered zoomed sprites with delayed spritebank latching |
| Video (NB-2) | Shared `C116` + `C123` + `C355` + `C169` | `288x224 @ 60.0 Hz` | Adds dual C169 ROZ layers, 16-level interleaved priority (`outfxies`, `machbrkr`), and per-game tile/ROZ/sprite ROM bank swizzling |
| EEPROM | Parallel 28C16 (2 KiB) | `0x020000..0x02FFFF` | High scores, gun calibration, and test settings |

### Zero-BIOS C75 MCU HLE fallback and light-gun controls

As with NA-1/NA-2, `c75.bin` is declared `RomFlags::BIOS_OPTIONAL`. When present,
`forge-m37710` (`Variant::M37702`) runs the C75 MCU program directly; when
absent, the built-in clean-room C75 HLE populates the shared RAM heartbeat and
acknowledges host commands so games boot without `namcoc75.zip`.

For *Point Blank* / *Gun Bullet* (`ptblank`, `ptblanka`, `gunbuletj`,
`gunbuletw`), both guns take the shared `cab_drivers::gun` aim as MAME's
`LIGHTn_X`/`LIGHTn_Y` (`0..=255`), turned into the counters of `gun_r` in
`namconb1.cpp` (`0x0F + y * 224 / 255`, `0x26 + x * 288 / 314`). The X counter is
held at `0xFF`: MAME's 8-bit counter wraps there, so the rightmost 20 columns read as
the left edge. A shot at the Expert panel and at a lower-left panel picks them. *NebulasRay* uses
vertical (`Rotate90`) orientation.

### Per-game KeyCus and NB-2 graphics banking

Implements KeyCus IDs and RNG/counter registers for `nebulray` (`C366`),
`ptblank`/`gunbulet` (`C386`), `gslugrsj`/`gslgr94u`, `sws95`/`sws96`/`sws97`,
`vshoot`, `outfxies`, and `machbrkr`, plus the NB-2 `outfxies` and `machbrkr`
tile, ROZ, and sprite ROM bank swizzles.

## Namco Ms. Pac-Man / Galaga - 20 Year Reunion (`namco_20pacgal`)

### System architecture and clocks

| Subsystem | Chip | Clock / Rate | Role |
|---|---|---|---|
| Main CPU | Zilog Z180 (`forge-z80`, Z180 mode) | 18.432 MHz | Internal Z180 MMU (`CBAR`/`CBR`/`BBR`), PRT0/1 timers, ASCI/CSI stubs, 256 KiB banked ROM |
| Audio | Namco 3-voice WSG (`forge-namco-wsg`, `Variant::Wsg3`) + 8-bit DAC | `96,000 Hz` WSG + per-line DAC | Classic Pac-Man/Galaga 3-voice wavetable sound plus digitized speech/SFX DAC |
| Video | FPGA Pac-Man / Galaga hybrid | `288x224 @ 60.6061 Hz` (`Rotate90` TATE) | 36x28 8x8 tilemap with Galaga/Ms. Pac-Man RAM bank switching, 64 16x16 sprites, LFSR scrolling starfield, 256-color palette |
| EEPROM | Serial 93LC46A (128 bytes, 7-bit address) | Inline clean-room FSM | High scores and reunion cabinet configuration (omitted on `25pacman` rev 3.00 which uses flash storage) |
| Flash (`25pacman`) | AMD AM29LV200T (256 KiB, byte mode) | Command decoder | Holds the program; the boot test reads its autoselect codes (maker `0x01`, device `0x3B`, MAME 0.289 `intelfsh.cpp`) after `AA`/`55`/`90` to `0xAAA`/`0x555`/`0xAAA`, and `F0` returns to array reads. Program and erase leave the array as it is |

Covers both parent boards and all audited revisions: `20pacgal` (V1.08, plus
clones `20pacgalr4`, `20pacgalr3`, `20pacgalr2`, `20pacgalr1`, `20pacgalr0`)
and `25pacman` (Rev 3.00, plus clone `25pacmano` Rev 2.00).

## Savestate Section Tags

All four drivers and every shared ASIC implement deterministic `forge_state::Stateful`
serialization (including fractional audio resampler phase accumulators):

| Tag | Component |
|---|---|
| `NS20` | `NamcoS2Driver` top-level board state (CPUs, RAM, NVRAM, DPRAM, YM2151, C140, audio phases); version 2 adds the master and slave turn overshoot |
| `NNA1` | `NamcoNa1Driver` top-level board state (68000, M37710, work/video/gfx/shape RAM, mailbox, C219, mixer) |
| `NNB1` | `NamcoNb1Driver` top-level board state (68EC020, M37702, RAM, banks, gun coords, C352, mixer) |
| `20PG` | `Namco20PacGalDriver` top-level board state (Z180, VRAM, sprites, starfield, WSG, 93LC46A EEPROM, mixer); version 2 adds the flash command state |
| `C116` | Shared `NamcoC116` palette RAM and raster registers |
| `C123` | Shared `NamcoC123` tilemap VRAM and control registers |
| `C148` | Shared `NamcoC148` interrupt/bus controller |
| `C169` | Shared `NamcoC169` dual ROZ VRAM and control registers |
| `C355` | Shared `NamcoC355` sprite RAM banks and position registers |
| `C45R` | Shared `NamcoC45Road` map/tile/line RAM (re-decodes tile cache on load) |
| `S2SP` | `NamcoS2Sprites` System 2 sprite RAM |
| `S2RZ` | `NamcoS2Roz` System 2 C102 ROZ RAM and control registers |
| `C139` | `NamcoC139Sci` serial interface RAM and status |
| `C65H` | `NamcoC65C68Hle` C65/C68 I/O MCU HLE credits, edge latches, and analog axes; version 2 adds the start-up tick and the `0x19`/`0x1B` coin counts |

## Crate Dependency Note

`crates/cab-namco32/Cargo.toml` currently lists `forge-eeprom` as a workspace
dependency, which is unused because none of these four boards use the I2C
`24C02`/`X24C01` or 9-bit `93C66` parts in `forge-eeprom` (`namco_20pacgal`
uses a 7-bit 93LC46A implemented inline; `namcona1`/`namconb1` use parallel
28C16/28C64; `namcos2` uses battery-backed SRAM). `forge-eeprom` can be pruned
from `crates/cab-namco32/Cargo.toml` during workspace integration.

## Audited Reference Attribution

All hardware behavior, memory maps, clocks, ASIC register definitions, and
ROM set manifests were audited exclusively from MAME `mame0289` (`BSD-3-Clause`
license):

- `src/mame/namco/namcos2.h`, `namcos2.cpp`, `namcos2_m.cpp`, `namcos2_v.cpp`
- `src/mame/namco/namco_c116.h`, `namco_c116.cpp`
- `src/mame/namco/namco_c123tmap.h`, `namco_c123tmap.cpp`
- `src/mame/namco/namco_c148.h`, `namco_c148.cpp`
- `src/mame/namco/namco_c169roz.h`, `namco_c169roz.cpp`
- `src/mame/namco/namco_c45road.h`, `namco_c45road.cpp`
- `src/mame/shared/namco_c355spr.h`, `namco_c355spr.cpp`
- `src/mame/namco/namcos2_roz.h`, `namcos2_roz.cpp`
- `src/mame/namco/namcos2_sprite.h`, `namcos2_sprite.cpp`
- `src/mame/namco/namcona1.h`, `namcona1.cpp`, `namcona1_v.cpp`
- `src/mame/namco/namconb1.h`, `namconb1.cpp`, `namconb1_v.cpp`
- `src/mame/namco/namcomcu.cpp`
- `src/mame/namco/20pacgal.h`, `20pacgal.cpp`, `20pacgal_v.cpp`
