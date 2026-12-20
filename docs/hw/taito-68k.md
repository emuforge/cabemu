# Taito 68000 Arcade Family

Between 1986 and 1994, Taito built a prolific family of Motorola MC68000-based 2D
arcade PCBs sharing a modular ecosystem of custom video, I/O, palette, priority,
and sound communication ASICs. In `cabemu`, the Taito 68000 family
(`crates/cab-drivers/src/taito/`) covers 14 board families (78 parent titles and
242 ROM sets total):

- **Taito F2 System** (`taito_f2`): *Liquid Kids*, *Metal Black*, *Gun Frontier*,
  *Growl*, *Mega Blast*, *Don Doko Don*, *Cameltry*, *PuLiRuLa*, *Drift Out*,
  *Dino Rex*, *Dead Connection*, *Football Champ*, *Final Blow*, *Thunder Fox*,
  *The Ninja Kids*, *Solitary Fighter*, and quiz/mahjong titles.
- **Taito B-System** (`taito_b`): *Puzzle Bobble*, *Master of Weapon*, *Rastan Saga 2*
  (*Nastar*), *Rambo III*, *Crime City*, *Violence Fight*, *Hit the Ice*, *Silent Dragon*,
  *Space Invaders DX*, *Ashura Blaster*, and *Tetris (Taito)*.
- **Taito Z-System** (`taito_z`): *Chase H.Q.*, *S.C.I.*, *Continental Circus*,
  *Night Striker*, *Battle Shark*, *Double Axle*, *Space Gun*, *Enforce*, and *Aqua Jack*.
- **Asuka / Cadash** (`taito_asuka`): *Asuka & Asuka*, *Bonze Adventure*, *Cadash*,
  *Galmedes*, *Earth Joker*, and *Maze of Flott*.
- **Early and Multi-Screen 68000 Boards**: *Rastan* (`taito_rastan`), Taito X-System
  (*Superman*, *Twin Hawk*, *Gigandes*, `taito_x`), Taito H-System (*Syvalion*,
  *Recordbreaker*, *Dynamite League*, `taito_h`), *Rainbow Islands* (`taito_rbisland`),
  *Operation Wolf* (`taito_opwolf`), *Operation Thunderbolt* (`taito_othunder`),
  *Volfied* (`taito_volfied`), *Darius* (`taito_darius`), *The Ninja Warriors* and
  *Darius II* (`taito_ninjaw`), and *Warrior Blade* (`taito_warriorb`).

## Shared Taito custom ASICs

All shared Taito 68000-era ASICs live in `crates/cab-drivers/src/taito/chips.rs`
with full `forge-state` serialization and zero `unsafe` code.

| ASIC | Function | Used by |
|---|---|---|
| `TC0100SCN` | 3-layer tilemap generator: two 64x64 (or 128x64 double-width) 8x8 4bpp ROM BG layers with per-row X scroll and BG1 per-column Y scroll, plus a 2bpp 8x8 RAM text layer (`FG0`); BG tile codes use all 16 bits (2 MiB of tiles; *Warrior Blade*'s title), 15 on *Mahjong Quest*, whose board bank bit is the 16th | F2, Z, Asuka, OThunder, NinjaW, WarriorB |
| `TC0480SCP` | 5-layer tilemap generator: four 32x32 (or 64x32 double-width) 16x16 4bpp zooming/rowscroll BG layers with programmable priority order, plus a 64x64 8x8 4bpp RAM text layer (`FG0`) | F2 (*Metal Black*, *Dead Connection*, *Football Champ*, *Hat Trick Hero*) |
| `TC0280GRD` / `TC0430GRW` | Affine rotating/zooming 64x64 8x8 4bpp tilemap (`24-bit` fixed-point start and `16-bit` affine matrix; `x_multiply = 2` on `TC0280GRD`, `1` on `TC0430GRW`) | F2 (*Don Doko Don*, *Cameltry*, *PuLiRuLa*, *Drift Out*) |
| `TC0110PCR` | 4096-entry (or 8192-entry direct palette RAM) color controller supporting `xBGR555`, `xRGB555`, `RGBx444`, `xRGB444`, `xBGR444`, and split-LSB `RRRRGGGGBBBBRGBx` | All 14 boards |
| `TC0360PRI` | 16-byte priority mixer mapping 4-bit priorities for tilemap layers, ROZ layers, and 4 sprite priority classes, plus two hardware color-blending modes (`0x80` and `0xC0`) | F2, Z, OThunder |
| `TC0140SYT` / `PC060HA` | Bidirectional 4-nibble main-to-sound CPU communication controller with status bits (`0x01`/`0x02` slave full, `0x04`/`0x08` master full), Z80 NMI enable/disable (modes `5`/`6`), and Z80 reset pulse (mode `4`) | All 14 boards |
| `TC0220IOC` / `TC0510NIO` / `TC0040IOC` | 8-register JAMMA I/O and watchdog controller (DIP A/B, P1/P2 controls, coin counters/lockouts, system inputs; `TC0510NIO` also supports word-swapped access on *Gun Frontier* and *Metal Black*) | F2, B, Z, Asuka, early 68k |
| `PC080SN` | Dual 64x64 (or 128x64 double-width on *Darius*) 8x8 4bpp tilemap generator with rowscroll | Rastan, OpWolf, Rainbow Islands, Darius, Asuka |
| `PC090OJ` | 256-entry 16x16 4bpp sprite generator with optional VBlank double buffering and flip/priority control | Rastan, OpWolf, Rainbow Islands, Volfied, Asuka, Taito X |
| `TC0080VCO` | Combined dual 64x64 16x16 4bpp tilemaps, 3bpp 8x8 RAM foreground (`FG0`), and zooming chained sprite engine (4x1 to 4x4 16x16 blocks) | Taito H, Taito Z |
| `TC0150ROD` | Dual-road scanline renderer (Road A and Road B with double-buffered bank pages, 2bpp 1024-pixel line tiles, edge/body clipping, and priority split) | Taito Z (*Chase H.Q.*, *S.C.I.*, *Continental Circus*, *Night Striker*, *Double Axle*) |
| `TC0180VCU` | Dual 64x64 16x16 tilemaps with variable-height scroll blocks, 8x8 banked text layer, and dual 512x256 8-bit double-buffered zooming sprite framebuffers | Taito B |

## Clean-room Taito C-Chip (`TC0030CMD`) HLE

Six Taito 68000 titles (*Mega Blast*, *Bonze Adventure*, *Superman*, *Operation Wolf*,
*Rainbow Islands*, and *Volfied*) mount a Taito `TC0030CMD` "C-Chip" module containing
a NEC uPD78C11 microcontroller, a 4 KiB internal mask ROM, an 8 KiB game EPROM, an
8 KiB `uPD4464` SRAM, and an ASIC bus bridge.

In `cabemu`, `chips::CChipHle` provides a clean-room high-level emulation of the
C-Chip external bus contract so no external `cchip.zip` ROM archive is required:

- `+0x000..+0x7FF` (odd/low bytes `0x000..0x3FF`): 1 KiB window into the 8 KiB SRAM,
  selected by the 3-bit bank register.
- `+0x800..+0xBFF` (`0x400..0x403`): 4-byte ASIC control RAM. Offset `1` reports bit 0
  (`0x01`) as ready / self-test OK; writing bit 1 (`0x02`) acknowledges and returns
  ready status immediately.
- `+0xC00..+0xFFF` (`0x600`): 3-bit SRAM bank select (`0..=7`).
- On each VBlank interrupt (`vblank_tick`), per-game HLE profiles update the shared
  bank 0 input, DIP, coin, analog gun, and mailbox handshake bytes expected by the
  68000 game program.

### The C-Chip programs we replace (`cchip_prog.rs`)

A game's C-Chip program hands the 68000 data that lives only in the C-Chip EPROM of the
game's own set (`cchip:cchip_eprom`). Our replacement of each program reads that EPROM at run
time; no byte of it is in our source. Where each table lies, and what each request returns,
was found by driving MAME 0.289's C-Chip (which runs the EPROM) with each request, writing the
request bytes into its shared RAM, and finding the answers in the EPROM. Bank `b` offset `o`
is written `b/o`.

*Rainbow Islands* (`b22-15`; the Extra version's `b39-05` has the same layout, with the
worlds' tables in another order):

| When | The chip does |
|---|---|
| the 68000 sets ASIC byte 1 bit 1 (after it clears and tests the RAM) | start values to `1/005..=0FF` (EPROM `0x370`), `1/105..=140` (`0x580`) and `2/000..=061` (`0x5F8`) |
| every frame | frame count in `0/00E`, one less in `1/000`; `1/001` = the 16-bit word of the round in `0/00D` (a word a round at `0x1FC`) |
| `1/100` = 1 | the 68000 address of the round in `1/141` (a 32-bit word a round at `0x49E`) to `1/142..=145`; `1/100` = `0xFF` |
| `5/000` = 1 | world `0/00D / 4`: banks 4, 5 and 7 from offset 2, each from a table of ten pointers then ten lengths (`0xFA5`, `0x8C9`, `0x854`); bank 6 from offset 2 (`0x13E` bytes at `0x714`); `5/000` = `0xFF` |
| `1/149` = 1 | one of sixteen 12-byte goal-in position sets (`0x299`) to `1/14A..=155`; `1/149` = `0xFF` |

The chip picks the goal-in set at random; ours takes the frame count's low four bits. The
inputs are in `0/003..=006`; `0/000..=002`, `0/008` and `0/00A..=00C` are the 68000's (port
setup, coin lockout and counters).

*Volfied* (`c04-23`):

| When | The chip does |
|---|---|
| `0/3FE` = `n`, 1 to 0x10 | round `n`'s 0x50 colours to `0/010..=0AF`: five 32-byte blocks, one shared by every round (EPROM `0x378`), the round's first, the shared one again, the round's second and third (`0x398 + 0x60 * (n - 1)`); `0/3FE` = `0x80` |
| `0/3FE` = `0x11` | 0xA0 bytes in a row from `0x998` to `0/010`; `0/3FE` = `0x80` |
| `0/3FE` = `0x80 + n` | round `n`'s byte (`0x368 + n - 1`) to `0/023`; `0/3FE` = 0 |
| `2/004` = `0x65` | `2/005` = `0xD0 - 2/005 - 2 * 2/006`; `2/004` = 0 |

The last is a fit: it gives the chip's answer to every pair we tried but (`0xFF`, `0xFF`),
one less. The game sends (`0xAA`, `0x55`), answered `0x7C`; without the answer no enemy
appears in round 1. Other values of `2/004` are cleared and leave `2/005` as it is. Without
the palette answer the game waits for `0/3FE` at the start of every round.

*Bonze Adventure* (`b41-05`), round 0 to 10 in `0/010`:

| When | The chip does |
|---|---|
| the 68000 starts it | `0/00D` = `0xFF` |
| `0/00F` set | the round's start data to `0/011..=02A`: 8 bytes from `0x339 + 8 * round`, 16 from `0x289 + 16 * round`, 2 from `0x391 + 2 * round`; `0/00F` = 0 |
| `0/00E` set (`0x55`) | a restart point for the position in `0/011..=018` (16-bit scroll x, scroll y, player x, player y): the round's table (16-bit pointers from `0x271`) is a 16-bit count and 16-byte records `x0, y0, x1, y1, sx, sy, px, py`; the first record with `x0 <= scroll x + player x < x1` and `y0 <= scroll y + player y < y1` gives the four new words; `0/00E` = 0, or `0xFF` when none does (the game then shows START POSITION ERROR); the position's y and x to `0/02D` and `0/02F` |

Ours answers these the moment the 68000 writes `0/00E` or `0/00F`, as well as at each frame.

## Taito F2 System architecture

### Clocks and interrupts

| Subsystem | Chip | Clock / Rate | Role |
|---|---|---|---|
| Main CPU | Motorola MC68000 (`forge-m68000`) | 12.0 MHz (14.0 MHz on *Drive Out*) | Game logic, VRAM/sprite updates, I/O, sound comm |
| Audio CPU | Zilog Z80 (`forge-z80`) | 4.0 MHz (6.0 MHz on *Cameltry* alt) | Sound driver, ROM banking (`0x4000-0x7FFF`), `TC0140SYT` NMI handler |
| FM + ADPCM synth | Yamaha YM2610 (`forge-ym2610`) | 8.0 MHz (24 MHz / 3) | 4-ch FM, 3-ch SSG, 6-ch ADPCM-A, 1-ch Delta-T ADPCM-B; Timer A/B drives Z80 `/INT` |
| Video timing | Raster CRT | 320x224 visible @ 60.0 Hz (`y = 16..239`) | Horizontal or vertical (`Rotate90`/`Rotate270`) per game |

A frame is 256 lines at 60 Hz and starts at VBlank (line 240). At VBlank the F2 board
asserts MC68000 **IPL 5** (autovector 29) and, 500 68000 cycles later, **IPL 6**
(autovector 30); each is held until acknowledged. Most F2 games use IPL 5 for
sprite/video latching and IPL 6 for main loop synchronization. Each `TC0140SYT` comm
access from the 68000 lets the Z80 catch up to the 68000's time before the 68000 goes on.

### F2 sprite engine and priority mixing

F2 sprite RAM spans 64 KiB (`0x10000` bytes) split into two 32 KiB active banks
(`0x0000` and `0x8000`). Each 16-byte sprite entry encodes:

- Word 0 (`+0x00`): 13-bit tile code (`0x0000..0x1FFF`), extended either through 8
  programmable sprite banks (`sprite_type 0`, `spritebank_w` / `koshien_spritebank_w`)
  or through a companion sprite-extension RAM area (`sprite_type 1` for *YuYu*,
  `sprite_type 2` for *PuLiRuLa*, `sprite_type 3` for *Dino Rex* and late quizzes).
- Word 1 (`+0x02`): 8-bit Y zoom (high byte) and 8-bit X zoom (low byte), where `0x00`
  is 100% scale and `0xFF` shrinks to zero pixels.
- Word 2 (`+0x04`): 12-bit signed X coordinate plus top-4-bit scroll control (`0xA000`
  latches master scroll, `0x5000` latches extra scroll, bit 15 absolute, bit 14 ignores
  extra scroll).
- Word 3 (`+0x06`): 12-bit signed Y coordinate, or bit 15 (`0x8000`) special control
  marker (paired with word 5 `+0x0A` for disable bit 12, flipscreen bit 13, and active
  bank bit 0).
- Word 4 (`+0x08`): 8-bit color bank (low byte; top 2 bits select one of 4 `TC0360PRI`
  sprite priority levels) and 8-bit continuation/flip flags (high byte).

Boards use five distinct VBlank sprite-buffering policies (`None`, `PartialDelayed`,
`PartialDelayedThundfox`, `PartialDelayedQzchikyu`, and `FullDelayed`) to keep sprite
positions synchronized with tilemap scroll updates.

### F2 audio Z80 memory map

| Address range | Access | Hardware target |
|---|---|---|
| `$0000-$3FFF` | R | Fixed audio ROM bank 0 |
| `$4000-$7FFF` | R | Switchable 16 KiB audio ROM bank (`$F200` bits 0..2) |
| `$C000-$DFFF` | R/W | 8 KiB Z80 work RAM |
| `$E000-$E003` | R/W | Yamaha YM2610 ports (A0/A1 = address/data for banks A and B) |
| `$E200` | W | `TC0140SYT` slave port select |
| `$E201` | R/W | `TC0140SYT` slave data / status |
| `$F200` | W | Audio ROM bank select (`0..=7`) |

## Taito B, Z, Asuka, and early 68000 boards

### Taito B-System (`taito_b`)

Built around a 12 MHz MC68000, the `TC0180VCU` video controller, 4 KiB direct palette
RAM (`xRGB555` / `xBGR555`), and a Z80 + `YM2610` (or `YM2203` on early boards) audio
subsystem connected through `TC0140SYT`. The `TC0180VCU` renders 16x16 zoomed sprites
into a double-buffered 512x256 8-bit pixel framebuffer during VBlank and composites
the framebuffer between its variable-block-scrolled BG/FG tilemaps and banked 8x8
text layer. A frame is 256 lines at 60 Hz and starts at VBlank (line 240): the
`TC0180VCU` raises INTH there and, 8 lines later, drops it and raises INTL (each board
wires them to its own 68000 levels; both held until acknowledged). The Z80 catches up
with the 68000 every 1/600 s and after each `TC0140SYT` comm access.

### Taito Z-System (`taito_z`)

High-speed scaling/road hardware combining dual MC68000 CPUs (main + sub CPU sharing
RAM), `TC0100SCN` / `TC0080VCO` background and sprite generators, the `TC0150ROD`
dual-road scanline engine, `TC0110PCR` palette, analog steering/accelerator/light-gun
ADC inputs, and a Z80 + `YM2610` (`TC0140SYT`) sound board.

The picture is 320 pixels wide and 240 lines high (lines 16..256), 224 lines (24..248) on
*Continental Circus* and *Enforce* (`screen_config` in MAME `taito_z.cpp`).

The `TC0150ROD` follows MAME `tc0150rod.cpp`. Each line of road A and road B has a left
edge, a body and a right edge, drawn from a 2bpp road graphic of 2048 pixels (the edge line,
then the body line, each 16-bit word 8 pixels). Bit 15 of an edge word fills the background
beside the road with the edge's colour (the grass). Bit 12 of an edge word adds two groups
of 16 colours and bits 11-12 of the body word zero to three; the tile word holds the line's
colour group. Pixels of the two roads compete by priorities from bit 13 of each word; a line
of road B is drawn only when the control word's bit 11 is set (or on *Aqua Jack*). The road
marks the priority map 1 above the control word's switch line and 2 below it, so that
sprites of the high priority class go behind the near road. The games differ in MAME's
`type` argument. With 0 (most games) a road pixel 0-3 is pen 4-7 of its group; with 1
(*Continental Circus* and *Enforce*, their road palette bank from bits 6-7 of the output
port) and 2 (*Aqua Jack*) pixel 0 is pen 4 and pixels 1-3 pens 1-3.

*Space Gun* (`spacegun*`) shows its monitor through a mirror (`ORIENTATION_FLIP_X` in MAME
`taito_z.cpp`): the driver mirrors each row of the finished picture, so its text reads the
right way round. Its two potentiometer guns take the shared aim on ADC channels 0-3 (P1 X,
P1 Y, P2 X, P2 Y), X falling to the right (`PORT_REVERSE`); the game's own sight and its
muzzle flashes then sit under the drawn sight, at the corners too.

### Asuka / Cadash (`taito_asuka`)

Single MC68000 paired with `PC090OJ` sprites, `PC080SN` or `TC0100SCN` tilemaps,
`TC0110PCR` palette, `YM2151` or `YM2610` Z80 sound, and either a clean-room
`CChipHle` (*Bonze Adventure*) or a Z180 (`forge-z80::Cpu::new_z180()`) I/O sub-CPU
(*Cadash*, *Asuka*, *Galmedes*, *Earth Joker*, *Maze of Flott*).

### Early and multi-screen 68000 boards

- **Rastan** (`taito_rastan`): 8 MHz MC68000, `PC080SN`, `PC090OJ`, `xBGR444` palette,
  Z80 + `YM2151` + `MSM5205` ADPCM.
- **Taito X-System** (`taito_x`): 8 MHz MC68000, `CChipHle` (*Superman*), banked
  tilemaps/sprites, Z80 + `YM2610` / `YM2151`.
- **Taito H-System** (`taito_h`): Dual MC68000, `TC0080VCO` (with 3bpp `FG0` used by
  *Syvalion*), Z80 + `YM2151`.
- **Rainbow Islands / Operation Wolf / Volfied** (`taito_rbisland`, `taito_opwolf`,
  `taito_volfied`): MC68000, `PC080SN` / bitmap RAM + `PC090OJ`, clean-room
  `CChipHle`, Z80 + `YM2151`. On *Operation Wolf* a PAL (IC19) fixes the order: `PC080SN`
  layer 0, then all sprites, then layer 1, which holds the right-hand panel (score, ammo,
  enemies, hostages, damage), so sprites pass under the panel's opaque pixels (MAME
  `opwolf.cpp` `colpri_cb`, `pri_mask = 0xfc`). *Operation Wolf*'s gun reads the shared aim as the
  beam position of `gun_x_r`/`gun_y_r` in MAME `opwolf.cpp`: picture column + `0x15`
  and 8-bit row - `0x24`, plus the offsets the program keeps at `0x3FFB1`/`0x3FFAF`
  (`opwolfb`: -2, 17). Our replacement for its C-Chip (the board's protection CPU) does what
  `opwolfb`'s sub CPU does at the shared RAM: when the 68000 sets a level in `0x1B` and clears
  `0x7A`, it copies that level's 0x199-byte table to `0x200` from the set's own C-Chip EPROM
  (`b20-18.73`, one table every 0x19A bytes from `0x0CC5` for levels 0-7; the bootleg's tables
  for levels 1-7 match them but for one byte each) and sets `0x7A`; it clears the level's state
  bytes while `0x34` is 0 or 1, sets `0x32` when no enemies are left, answers `0x0E`, and
  writes four play parameters for the difficulty switch, without which no enemy appears. Not
  done: what the bootleg's sub CPU does on level 6 and when `0x7F` reads `0x0A`. *Operation
  Wolf*'s voices and effects are two MSM5205s at 8 kHz (384 kHz / 48) playing the `adpcm`
  region, high nibble first: the sound Z80 writes start and end (16-byte units) to registers
  0-3 of `0xB000` or `0xC000`, the volume to 5, and starts the voice with 4; `0xD000` and
  `0xE000` set the master left and right volume. Two TC0060DCA volume chips mix them (MAME
  `opwolf.cpp`, `tc0060dca.cpp`: gain `1 / (1 + e^(-10 (v / 256 - 0.6)))`); the YM2151 goes
  in at 0.35 and a voice at full scale is half of full scale. The sound Z80 of Rastan, Rainbow
  Islands and Operation Wolf banks its ROM only through the YM2151's CT pins. *Operation Bear* (`opwolfb`) replaces the C-Chip with a Z80 at 4 MHz: it reads
  `IN1` (trigger, grenade, service, start, active low) at `0x8800` and `IN0` (coins active high)
  at `0x9800`, shares RAM with the 68000 at `0xC000-0xC7FF` (`0x0F0000` on the 68000, low bytes),
  and takes an interrupt at each vertical blank, held until it is acknowledged (`irq0_line_hold`
  in MAME `opwolf.cpp`). Its interrupt reads the inputs and counts coins; without it, or with the
  ports read as a joystick, coins never count right and the level's background is never drawn.
  *Rastan* has one MSM5205 at 8 kHz that a counter feeds from the `adpcm` region: a write at
  `0xB000` sets its high byte, `0xC000` starts the voice and `0xD000` stops it.
- **Operation Thunderbolt / Darius / Ninja Warriors / Warrior Blade** (`taito_othunder`,
  `taito_darius`, `taito_ninjaw`, `taito_warriorb`): Single or dual MC68000, wide
  `PC080SN` or `TC0100SCN` tilemaps, zooming sprites, and `YM2610` / `YM2203` Z80 sound.
  *Darius* plays its samples with a second Z80 (4 MHz, ROM and ports only) that the MSM5205's
  clock interrupts, and mixes with the two YM2203s' ports (a volume in each nibble, 32 dB in 15
  steps) and five pan registers at `0xC000` to `0xD000`. The YM2610 boards here pan each FM output
  to both sides with the four registers at `0xE400`.
  *Operation Thunderbolt*'s two potentiometer guns go through an ADC0808 at
  `0x500000`: a write starts a conversion of channel 0-3 (P1 X, P1 Y, P2 X, P2 Y) and
  IRQ 6 comes at its end, 72 ADC clocks (500 kHz) later. The game acknowledges
  IRQ 6 at `0x600002` after starting the next conversion, so an end of conversion
  at the write was lost and the guns read nothing. X falls to the right
  (`PORT_REVERSE`); Y rises down the picture: impact puffs land on the row aimed
  at with no offset, where MAME draws its crosshair 0.057 of the range higher.

## Savestates and determinism

Every board driver serializes its complete CPU state (`forge-m68000`, `forge-z80`),
work RAM, sprite RAM/buffers, palette RAM, all custom ASIC sections (`TPCR`, `T100`,
`T480`, `T280`, `TSYT`, `TIOC`, `TPRI`, `P080`, `P090`, `T080`, `TROD`, `T180`,
`TCHP`, `TSND`), interrupt flags, and frame/audio counters through `forge-state`
versioned sections. No host clock, RNG, or filesystem access occurs during stepping.
