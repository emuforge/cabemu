# IGS PolyGame Master (PGM) and Earlier IGS Arcade Boards

International Games System (IGS) produced a series of 2D arcade hardware
platforms through the 1990s and early 2000s, culminating in the cartridge-based
PolyGame Master (PGM) system. In `cabemu`, the `igs` driver module implements
four hardware families:

- `pgm`: PolyGame Master (PGM) cartridge system and Cave single-PCB derivatives
- `igs011`: IGS011 blitter arcade board
- `lordgun`: Lord of Gun / Alien Challenge dual light-gun board
- `iqblock`: I.Q. Block / Grand Tour Z80 puzzle board

## PolyGame Master (`pgm`)

### System architecture and clocks

| Subsystem | Chip | Clock / Rate | Role |
|---|---|---|---|
| Main CPU | Motorola MC68000 | 20.0 MHz | Game logic, VRAM updates, I/O, Z80 uploads, and protection host |
| Sound CPU | Zilog Z80 | 8.4672 MHz (`33.8688 MHz / 4`) | RAM-loaded sound driver and ICS2115 control |
| Video | IGS023 | 50.0 MHz (10.0 MHz pixel) | 32x32 BG with rowscroll, 8x8 TX overlay, zoomed RLE sprites |
| Audio | ICS2115 WaveFront | 33.8688 MHz (33,075 Hz native) | 32-voice wavetable PCM / u-law synthesizer with dual timers |
| RTC | EM V3021 | 32.768 kHz | Serial BCD real-time calendar clock |
| Coprocessor | IGS027A (ARM7TDMI) | 20.0 / 22.0 / 24.0 / 33.0 / 33.8688 MHz | Cartridge protection, decryption, and game logic offloading |

Video timing uses 640 total pixels per line and 264 scanlines per frame at a
10 MHz pixel clock (`50 MHz / 5`), producing a native refresh rate of
`10,000,000 / (640 * 264)` (~59.1856 Hz) with a visible area of 448x224 pixels
(rotated 270 degrees counter-clockwise on vertical shooters such as
*DoDonPachi II*, *DoDonPachi III*, *Ketsui*, and *Espgaluda*).

### MC68000 memory map

| Address range | Size | Access | Hardware target |
|---|---|---|---|
| `$000000-$01FFFF` | 128 KiB | R | Motherboard BIOS ROM (`forge-pgm-bios` or optional `pgm.zip` override); single-PCB boards map up to 4 MiB ROM from `$000000` |
| `$100000-$5FFFFF` | up to 5 MiB | R | Cartridge 68000 Program ROM (`P` ROM) |
| `$700006-$700007` | 2 B | W | Watchdog kick |
| `$800000-$81FFFF` | 128 KiB | R/W | Battery-backed Main Work RAM (mirrored across `$800000-$8FFFFF`; first `$0A00` bytes serve as sprite DMA list) |
| `$900000-$907FFF` | 32 KiB | R/W | IGS023 VRAM: BG tilemap (`$0000-$0FFF`), TX tilemap (`$4000-$5FFF`), BG rowscroll (`$7000-$7FFF`) |
| `$A00000-$A013FF` | 5 KiB | R/W | 2,560-entry xRGB555 Palette RAM (`$000-$3FF` sprites, `$400-$7FF` BG, `$800-$9FF` TX) |
| `$B00000-$B0FFFF` | 64 KiB | R/W | IGS023 registers: sprite buffer (`$0000`), zoom RAM (`$1000`), scroll/scale (`$2000-$6000`), VPOS (`$7000`), control (`$E000`) |
| `$C00002-$C0000D` | I/O | R/W | Sound latches 1/2/3 (`$C00003/$C00005/$C0000D`), V3021 RTC (`$C00007`), Z80 reset (`$C00008`), Z80 bus control (`$C0000A`) |
| `$C08000-$C08007` | I/O | R/W | Active-low 4-player inputs (`P1P2`, `P3P4`, `Service`/Button 4, `DSW`) and coin counters |
| `$C10000-$C1FFFF` | 64 KiB | R/W | Shared 64 KiB Z80 RAM (68000 uploads Z80 sound program while Z80 is held halted) |

Interrupts on the 68000 are autovectored IPL 6 on VBlank start (scanline 224,
accompanied by hardware sprite DMA when `ctrl` bit 0 is set) and IPL 4 at
scanline 0 (suppressed on *Puzzli 2* boards).

### IGS023 video processor

The IGS023 composes three hardware layers over background clear pen `$3FF`:

1. **Background tilemap:** 64x16 grid of 32x32 5bpp LSB-first packed tiles
   (pen 31 transparent), with global X/Y scroll and per-scanline horizontal
   rowscroll (`rowscrollram[y]`).
2. **Zoomed sprites:** Up to 256 descriptors copied from main RAM `$0000-$09FF`
   into the internal sprite buffer during VBlank DMA. Sprite graphics split
   into a 16-bit LE mask/header ROM (`B`) and a 5bpp packed color ROM (`A`,
   three 5-bit pixels per 16-bit word). Per-axis 32-bit zoom/shrink bitmasks
   stored in `zoomram` duplicate or drop individual rows and columns during
   stream decode. Sprites draw in reverse list order using a first-writer-wins
   priority buffer supporting both over-BG (`pri = 0`) and under-BG (`pri = 1`)
   ordering.
3. **Text overlay:** 64x32 grid of 8x8 4bpp LSB-nibble tiles (pen 15
   transparent) with global X/Y scroll, drawn above both BG and sprites.

### Z80 and ICS2115 audio subsystem

PGM cartridges have no dedicated Z80 ROM; the 68000 holds the Z80 halted via
`$C00008`, copies the sound driver into shared 64 KiB RAM at `$C10000-$C1FFFF`,
and releases reset by writing `$5050` to `$C00008`. The Z80 communicates with
the 68000 through three 8-bit command/status latches (`$8100`, `$8200`, `$8400`,
with latch 1 triggering Z80 NMI) and drives the `forge-ics2115` 32-voice
WaveFront synthesizer on I/O ports `$8000-$8003`. Native 33,075 Hz stereo PCM
output is linearly resampled to 44,100 Hz via `AudioMixer::mix_resampled_stereo`.

### Built-in PGM BIOS and optional override

No external `pgm.zip` archive is required. Cartridge sets boot using the
clean-room `forge-pgm-bios` 68000 BIOS image, which clears Work RAM, VRAM,
palette RAM, and registers, initializes sound latches and default BCD calendar
metadata, forwards exception vectors `2..=63` to the cartridge vector table at
`$100000`, and jumps directly to the cartridge entry point. When `pgm.zip` is
present alongside a cartridge archive, shared motherboard tile (`pgm_t01s.rom`)
and sample (`pgm_m01s.rom`) ROMs load automatically as optional BIOS data, and
developers may override the 68000 BIOS via `set_firmware_override`.

### Cartridge encryption and protection ASICs

PGM cartridges employ several generations of ROM scrambling and custom ASICs:

- **ASIC 3 (`orlegend`):** Stateful 3-byte latch and bit-shift challenge/response
  unit mapped at `$C04000-$C04007`.
- **IGS025 + IGS012 (`drgw2`):** Command/region state machine paired with an
  address-triggered byte-swap and counter overlay ASIC.
- **IGS025 + IGS022 (`killbld`, `drgw3`, `dwex`):** IGS025 command dispatcher
  coupled to a register/stack DMA engine executing encrypted micro-operations
  over shared protection RAM.
- **IGS025 + IGS028 (`olds`):** IGS025 paired with an encrypted shared-RAM DMA
  coprocessor.
- **IGS027A ARM7TDMI Type 1 (`55857E`), Type 2 (`55857F`), and Type 3
  (`55857G`):** Executed directly on `forge-arm7tdmi` for boards with dumped
  internal/external ARM ROMs (`photoy2k`, `kovsh`, `kov2`, `kov2p`, `martmast`,
  `ddp2`, `dw2001`, `dmnfrnt`, `theglad`, `svg`, `killbldp`, `happy6`), including
  Type 2 external-ROM XOR table decryption, Type 2/3 FIQ latch signaling, and
  Type 3 dual-banked shared RAM (`ram_sel`). Boards whose internal `55857E` or
  execute-only `55857G` ROMs remain undumped (`kov`, `kovplus`, `ddp3`, `ket`,
  `espgal`, `puzzli2`, `py2k2`, `puzlstar`, `oldsplus`, `pgm3in1`) use audited
  Type 1 protocol simulation.

## IGS011 Blitter Hardware (`igs011`)

The IGS011 platform (*Dragon World*, *Virtua Bowling*, *Long Hu Bang*, *Long Hu
Bang 2*, *Xing Yen Man Guan*) pairs a 68000 main CPU with an OKI MSM6295 ADPCM
chip and the custom IGS011 multi-layer framebuffer blitter:

- **CPU:** MC68000 (`forge-m68000`) with VBlank and periodic interrupts.
- **Video:** `512x240` native resolution composed from 8 hardware blitter
  layers (each backed by 8bpp pen RAM, composited with priority and per-layer
  xRGB555 palette RAM), driven by an axis-aligned rectangular blitter supporting
  flip, clear, transparent copy, and depth-aware pixel fills.
- **Audio:** OKI MSM6295 (`forge-oki6295`) resampled from its native ADPCM rate
  into the 44,100 Hz stereo mixer.
- **Protection:** Per-game IGS011 command/protection state machine and ROM
  bit-swapping tables.

## Lord of Gun / Alien Challenge (`lordgun`)

The `lordgun` hardware powers IGS's dual light-gun shooters (*Lord of Gun*,
*Alien Challenge*):

- **CPU:** MC68000 (`forge-m68000`) with 93C46 serial EEPROM (`forge-eeprom`).
- **Video:** `448x256` (32-line top/bottom framing) four-layer scrolling
  tilemaps plus zoomed/flipped hardware sprites and RGB555 palette RAM.
- **Audio:** OKI MSM6295 (`forge-oki6295`) ADPCM sample playback.
- **Modern gamepad and light-gun mapping:** Both mouse/pointer coordinates
  (`PointerInput`) and analog/digital gamepad inputs control the P1/P2 aim
  crosshairs smoothly without manual remapping. Left Stick and Right Stick
  axes (`+Y` = up mapped to screen top) plus D-pad move the aiming reticle,
  while `R2` trigger, `BTN1`, and left mouse button fire, and `L2` trigger,
  `BTN2`, and right mouse button trigger reload or secondary weapon actions.

## I.Q. Block / Grand Tour (`iqblock`)

The `iqblock` board (*I.Q. Block*, *Grand Tour*) is an earlier Z80-based IGS
hardware platform:

- **CPU:** Zilog Z80 (`forge-z80`) with banked program ROM and per-game opcode
  decryption.
- **Video:** `512x224` dual scrolling tilemaps (background and foreground) with
  RGB555 palette RAM.
- **Audio:** Yamaha YM2413 OPLL FM synthesizer (`forge-ym2413`) plus OKI
  MSM6295 ADPCM (`forge-oki6295`), each stepped at native rate and mixed via
  `AudioMixer`.

## Savestates

All four IGS board families serialize complete machine state through
`forge-state` with versioned sections covering CPUs, sound chips, video
registers/RAM, protection devices, ARM7 coprocessor state, RTC/EEPROM, and
audio mixers.
