# Sega System 1 / 2, System C / C2, and System E

This document describes three Sega 2D arcade hardware families emulated in
`cabemu` under `crates/cab-drivers/src/sega16/`:

- **Sega System 1 / System 2** (`sega_sys1`, `sys1.rs`, 89 sets, 1983-1988):
  dual-Z80 boards with dual SN76489A PSGs, 3bpp planar tilemaps, hardware
  collision RAM, optional Sega `315-50xx`/`315-51xx`/`317-000x` or NEC MC-8123
  Z80 encryption, and optional Intel i8751 MCU (*Wonder Boy*, *Flicky*,
  *Choplifter*, *Wonder Boy in Monster Land*, *Pitfall II*, *My Hero*).
- **Sega System C / System C2** (`sega_c2`, `sysc2.rs`, 46 sets, 1989-1994):
  MC68000 boards built around the Sega 315-5313 (YM7101) Mode 5 VDP driving an
  external 2048-color 15-bit palette RAM, Yamaha YM3438 FM, integrated SN76489
  PSG, NEC uPD7759 ADPCM on C2 boards, Sega 315-5296 I/O, and per-game EPM5032
  (`317-xxxx`) protection ASICs (*Columns*, *Columns II*, *Puyo Puyo*,
  *Puyo Puyo 2*, *Thunder Force AC*, *Tant-R*, *Ichidant-R*, *Borench*).
- **Sega System E** (`sega_syse`, `syse.rs`, 10 sets, 1985-1988):
  Z80B boards built around dual Sega 315-5124 (SMS Mode 4) VDPs with
  bank-switched double-buffered VRAM, dual integrated SN76489 PSGs, and
  optional 315-5177 or MC-8123 encryption (*Hang-On Jr.*, *Tetris*, *Opa Opa*,
  *Fantasy Zone II*, *Transformer*, *Riddle of Pythagoras*).

## Sega System 1 and System 2 (`sega_sys1`)

### System architecture and clocks

| Subsystem | Chip | Clock / Rate | Role |
|---|---|---|---|
| Master clock | Crystal | 20.0 MHz | Pixel clock (`10.0 MHz`, 640 dots x 260 lines, `~60.096 Hz`) and main Z80 |
| Main CPU | Zilog Z80A (`forge-z80`) | 4.0 MHz (`20 MHz / 5`, M1-stretched) | Game logic, VRAM/sprite/palette updates, hardware collision reads |
| Sound CPU | Zilog Z80A (`forge-z80`) | 4.0 MHz (`8 MHz / 2`; 2.5 MHz on *Star Jacker*, *Up'n Down*) | Music/SFX driver with 4x/frame periodic IRQ (scanlines 32, 96, 160, 224) and host NMI |
| Audio PSG 1 | TI SN76489A (`forge-sn76489`, `Kind::Ti`) | 2.0 MHz (`8 MHz / 4`; 2.5 MHz on *Star Jacker*, *Up'n Down*) | 3 square + 1 noise channel routed into PSG 2 mixing resistor |
| Audio PSG 2 | TI SN76489A (`forge-sn76489`, `Kind::Ti`) | 4.0 MHz (`8 MHz / 2`; 2.0 MHz on *Gardia*, *Noboranka*; 1.25 MHz on *Star Jacker*) | 3 square + 1 noise channel |
| Optional MCU | Intel i8751 (`forge-mcs51`) | 8.0 MHz (`666.7 kHz` machine cycle) | Bus-mastering protection/VBlank IRQ controller (*Choplifter*, *Shooting Master*) or latch MCU (*Noboranka*) |
| Host I/O | Intel 8255 PPI or Zilog Z80 PIO | System clock | Sound command latch, sound NMI strobe, video mode, ROM/VRAM banking |

### Main and sound Z80 memory maps

| Main Z80 address | Size | Access | Target |
|---|---|---|---|
| `$0000-$7FFF` | 32 KiB | R | Fixed program ROM (separate decrypted M1 opcode and data tables when encrypted) |
| `$8000-$BFFF` | 16 KiB | R | Banked program ROM (`bank1`, fixed on 48 KiB sets; 16 KiB banks from `+0x10000` on banked sets) |
| `$C000-$CFFF` | 4 KiB | R/W | Main work RAM (swapped with collision RAM on *Noboranka* `nobo_map`) |
| `$D000-$D7FF` | 2 KiB | R/W | Sprite attribute RAM (32 sprites x 16 bytes) |
| `$D800-$DFFF` | 2 KiB | R/W | Palette RAM (2048 indirect color indices) |
| `$E000-$EFFF` | 4 KiB | R/W | Tilemap VRAM window (pages 0-1 on System 1; banked 4 KiB pairs from 16 KiB on System 2) |
| `$F000-$F3FF` | 1 KiB | R/W | Mixer collision RAM (`64` entries; bit 0 = entry, bit 7 = summary; write clears entry) |
| `$F400-$F7FF` | 1 KiB | W | Clears mixer collision summary latch |
| `$F800-$FBFF` | 1 KiB | R/W | Sprite-sprite collision RAM (`32x32` matrix; bit 0 = pair, bit 7 = summary; write clears entry) |
| `$FC00-$FFFF` | 1 KiB | W | Clears sprite-sprite collision summary latch |

The main Z80's clock is the 20 MHz crystal divided by 5, or by 6 while /M1 is low: each M1
cycle (opcode, prefix or halted NOP fetch) adds 2/5 of a cycle, a whole cycle on two fetches
of five. An access to `$E000-$EFFF` holds the CPU until the next FIXST, every 3.2 CPU cycles
(four 5 MHz pixel clocks). Both come from MAME `system1.cpp` and `system1_v.cpp`. A frame starts
at VBLANK (line 224), with the main Z80's IRQ (held until taken) and the sound Z80's 224V IRQ.
DIP switches default to MAME's settings for each set (`sys1_dips.tsv`).
On the first PPI boards port A is a strobed output: a write takes /OBF (PC7) low, the sound Z80's
NMI, and the sound board's read of the latch strobes /ACK (PC6), which takes it high again. On the
i8751 boards (*Choplifter*, *Shooting Master*) the MCU's port 1 holds the Z80's /BUSREQ from power
on (bit 6) and drives its /INT (bit 0, low for 5 machine cycles); the Z80's clock runs while it is
held. *Star Jacker*, *Mister Viking*, *Water Match* and *Spatter* show 480 of the 512 dots, from dot
16, as their monitors do (MAME `sys1ppis`, `sys1pios`).

*Shooting Master* checks its RAM and ROM for about 3,600 frames (a minute) before its attract mode;
Fast Boot skips them. Its gun takes the shared `cab_drivers::gun` aim at ports `0x1C`-`0x1F`: X over
`0x00..=0xFE` and Y from `0xF0` at the top to `0x10` (`PORT_MINMAX`, `PORT_REVERSE` in MAME
`system1.cpp`), moved 17 left and 12 up, where the game's bullet marks land under the sight in play.

Main Z80 I/O ports decode the low 5 bits (`$00-$1F`): `$00-$03` P1 inputs,
`$04-$07` P2 inputs, `$08-$0B` coin/start/service, `$0C/$0E` DIP bank A,
`$0D/$0F/$10-$13` DIP bank B, `$14-$17` Intel 8255 PPI (PPI System 1 and all
System 2 boards), or `$18-$1B` Z80 PIO (PIO System 1 boards).

Sound Z80 maps `$0000-$7FFF` ROM, `$8000-$87FF` (mirrored) 2 KiB work RAM,
`$A000-$BFFF` SN76489A #1, `$C000-$DFFF` SN76489A #2, and `$E000-$FFFF` host
sound latch read (acknowledging PPI `PC6` or PIO `ARDY`).

### Encryption and banking

- **Sega `315-50xx` / `315-51xx` / `317-000x`**: First-generation `segacrpt`
  (address/data bit-substitution tables for `315-5033`, `5041`, `5048`, `5051`,
  `5064`, `5065`, `5093`, `5096`, `5098`, `5099`, `5102`, `5110`, `5111`,
  `5132`, `5133`, `5135`, `5155`) and second-generation `segacrp2` (`315-5162`,
  `5176`, `5177`, `5178`, `5179`, `317-0006`, `317-0007`) are decoded at startup
  into distinct M1 opcode and data arrays via `crypt315::decode_sega_z80`,
  dispatched cleanly by `forge_z80::Bus::fetch` vs `Bus::read`.
- **NEC MC-8123**: *Block Gal* (`317-0029`, fixed 32 KiB) and System 2 titles
  *Wonder Boy in Monster Land* (`317-0043`), *Toki no Senshi* (`317-0040`), and
  *Ufo Senshi Yohko Chan* (`317-0064`, full banked ROM) decrypt via
  `crypt315::mc8123_decode_rom` using the `maincpu:key` region.
- **ROM banking**: Writes to PPI/PIO Port B (`videomode_w`) select the 16 KiB
  ROM bank at `$8000-$BFFF` using bits 6 and 2 (`init_bank44`) or bits 3 and 2
  (`init_bank0c`, `init_wbml`, `init_bootsys2`).

### Video and hardware collision pipeline

Tiles are 8x8 3bpp planar (`tiles` split into 3 equal bitplane sections, plane 0
MSB). Each 16-bit tilemap word encodes a 12-bit tile index
`((w >> 4) & 0x800) | (w & 0x7FF)`, a 6-bit color group, and a 2-bit priority
field. On System 1, page 0 is the scrolling background (`$FFC/$FFD` X scroll,
`$FBD` Y scroll) and page 1 is the fixed foreground. On System 2, page 0 is the
fixed foreground while `$740/$742/$744/$746` select four 32x32 pages from 8
total VRAM pages to form a 64x64 scrolling background, with either single X
scroll (`$7C0`) or 32-entry per-8-line rowscroll (`$7C0-$7FF`).

Sprites (up to 32 active entries, terminated by `spriteram[i*16] == 0xFF`)
stream 4bpp nibble pairs from 32 KiB sprite ROM banks, halting each scanline at
nibble `0x0F`, and draw onto a 512-dot horizontal line buffer so half-pixel
sprite positioning and `32x32` sprite-sprite collision bits match hardware. The
picture is that 512-dot line, 512x224, so the half-pixel sprite positions show. The
256-byte `lookup_proms` combines sprite transparency, FG transparency/priority,
and BG transparency/priority to select the winning layer (`0` = sprite `$000`,
`1` = FG `$200`, `2` = BG `$400`) and latch mixer collision bits (PROM bit 2
active-low, bit 3 selects collision bank). System 1 converts `paletteram` bytes
directly via resistor-weighted `BBGGGRRR`; System 2 passes each byte through
three 256x4 `color_proms` (`RRRR`, `GGGG`, `BBBB`).

---

## Sega System C and System C2 (`sega_c2`)

### System architecture and clocks

| Subsystem | Chip | Clock / Rate | Role |
|---|---|---|---|
| Master clock (`XL2`) | Crystal | 53.693175 MHz | Drives 68000, VDP, YM3438, and PSG dividers |
| Main CPU | Motorola MC68000 (`forge-m68000`) | 8.948863 MHz (`XL2 / 6`, 570 cycles/line) | All game logic, VDP/DMA, audio control, protection |
| Video | Sega 315-5313 (`Vdp315_5313`) + 315-5242 DAC | 53.693175 MHz (262 lines, `~59.9227 Hz`) | Mode 5 planes A/B, window, 64/80 sprites, H32 (256px) / H40 (320px) |
| FM Audio | Yamaha YM3438 (`forge-ym2612`, `ChipVariant::Ym3438`) | 7.670454 MHz (`XL2 / 7`, `~53,267 Hz`) | 6-channel 4-op FM + DAC, left channel to mono speaker, timer IRQ on IPL 2 |
| PSG Audio | Sega SN76489 (`forge-sn76489`, `Kind::Sega`) | 3.579545 MHz (`XL2 / 15`, 228 cycles/line) | 3 square + 1 noise channel inside 315-5313 |
| ADPCM Audio (C2) | NEC uPD7759 (`forge-upd7759`, `Mode::Standalone`) | 640.0 kHz (`XL1`) | Banked 128 KiB voice/SFX ROMs (up to 4 banks via I/O Port H bits 3..2) |
| I/O Controller | Sega 315-5296 (`Io315_5296`) | 8.948863 MHz | 8 bidirectional ports (P1/P2/Service/DIPs/Palette bank/uPD7759 `/BUSY` & `/RESET`), `'SEGA'` ID |
| Protection | Altera EPM5032 (`317-xxxx`) | Combinational | 2-stage 4-bit FIFO protection lookup + BG/sprite palette base select |

### MC68000 memory map and interrupts

| Address range | Access | Target |
|---|---|---|
| `$000000-$1FFFFF` | R | Main 68000 program ROM (up to 2 MiB) |
| `$800000-$800001` (mirrored) | R/W (low byte) | EPM5032 protection read/write and BG (`bits 1..0`) / Sprite (`bits 3..2`) palette base |
| `$800200-$800201` (mirrored) | W (low byte) | Global control: bit 0 = display blank, bit 1 = active-low protection reset, bit 2 = active-low alt palette swizzle |
| `$840000-$84001F` (mirrored) | R/W (low byte) | Sega 315-5296 I/O chip (`Port A` = P1, `Port B` = P2, `Port C` bit 6 = uPD7759 `/BUSY`, `Port E` = Service/Coins/Start, `Port F` = Coinage DIP, `Port G` = Options DIP, `Port H` = Palette/uPD bank, `CNT1` = uPD7759 `/RESET`) |
| `$840100-$840107` (mirrored) | R/W (low byte) | Yamaha YM3438 ports 0..3 (bootleg `ichirjbl` maps `$840108` protection read returning `$00F5`) |
| `$880000-$880001` (C2 only) | W (low byte) | uPD7759 phrase trigger |
| `$880100-$880101` (mirrored) | W (low byte) | Coin/game counter-timer control |
| `$8C0000-$8C0FFF` (mirrored) | R/W (16-bit) | External Palette RAM (512-word window into 2048-word 15-bit color RAM) |
| `$C00000-$C0001F` (mirrored) | R/W | Sega 315-5313 VDP data/control/HV ports and SN76489 PSG (`$C00011-$C00017` odd bytes) |
| `$E00000-$E0FFFF` (mirrored) | R/W | 64 KiB battery-backed 68000 work RAM / NVRAM (initialized to `$FF` per hardware default) |

Interrupt wiring differs from the Mega Drive:
- **IPL 2** (autovector 26): YM3438 Timer A/B overflow IRQ.
- **IPL 4** (autovector 28): VDP H-Int (acknowledged on IPL 4 vector fetch).
- **IPL 6** (autovector 30): VDP VBlank pulse at scanline 224 (wired from the
  315-5313's Z80 V-Int output, so it asserts unconditionally at line 224 and
  clears on IPL 6 acknowledge).

IPL 6 is the VDP's Z80 interrupt line, raised as line 224 starts; IPL 4 (H-int) comes 32 ticks of
the VDP clock / 4 (128 XL2 clocks, about 21 68000 cycles) into its line (MAME `segac2.cpp`,
`315_5313.cpp`). A frame starts at VBLANK, line 224. The status register reads FIFO empty, H-blank
from dot 401 to 460, and V-int pending from line 224 on. The YM3438 reads BUSY for 224 68000 cycles
after a data write.

### External palette RAM and protection

System C/C2 bypasses the 315-5313's internal 64-entry CRAM and feeds the VDP's
digital pixel/priority/sprite bus into an external 2048-word palette RAM
organized as 4 banks of 512 entries (`palbank` from 315-5296 Port H bits 1..0).
Within each 512-entry bank, entries `$000-$0FF` serve background/window/backdrop
pixels (4 bases of 64 colors selected by `bg_palbase`) and entries `$100-$1FF`
serve sprite pixels (4 bases of 64 colors selected by `sp_palbase`). Each 16-bit
entry stores 5 bits per channel as `xBGR BBBB GGGG RRRR` (LSBs in bits 14..12,
high nibbles in bits 11..0), with shadow (`c >> 1`) and highlight
(`(c >> 1) | 0x10`) variants applied when VDP S/H mode is enabled. *Ribbit!* and
*Twin Squash* also enable the EPM5032 alternate palette address swizzle via
`$800200` bit 2.

Every protected System C/C2 title implements its exact EPM5032 boolean equation
(`Columns`, `Columns II`, `Thunder Force AC`, `Borench`, `Ribbit!`,
`Twin Squash`, `Puyo Puyo`, `Tant-R`, `Tant-R Korea`, `Poto Poto`,
`Stack Columns` World/Japan, `Ichidant-R` World/Japan/Korea, `Puyo Puyo 2`, and
`Zunzunkyou no Yabou`).

---

## Sega System E (`sega_syse`)

### System architecture and clocks

| Subsystem | Chip | Clock / Rate | Role |
|---|---|---|---|
| Master clock | Crystal | 10.738635 MHz | Drives dual 315-5124 VDPs, Z80B, and dual PSGs |
| Main CPU | Zilog Z80B (`forge-z80`) | 5.369318 MHz (`10.738635 MHz / 2`, 342 cycles/line) | Game logic, VRAM writes, banking; optional `315-5177` (*Astro Flash*) or MC-8123 (*Opa Opa*, *Fantasy Zone II*) |
| Video | Dual Sega 315-5124 (`Vdp315_5124`) | 10.738635 MHz (262 lines, 256x192 active, `~59.9227 Hz`) | Back layer (VDP1) + Front layer (VDP2), each with 2x 16 KiB banked VRAM and 32-byte CRAM (`00BBGGRR`) |
| Audio | Dual Sega SN76489 (`forge-sn76489`, `Kind::Sega`) | 3.579545 MHz (`10.738635 MHz / 3`, 228 cycles/line) | Integrated in VDP1 (`$7B`) and VDP2 (`$7E-$7F`), summed to mono |
| I/O | Intel 8255 PPI (`$F8-$FB`) | 5.369318 MHz | Coin counters + optional ADC0804 analog board (*Hang-On Jr.*) or uPD4701A rotary dial board (*Riddle of Pythagoras*, *Megumi Rescue*) |

### Memory, I/O, and VRAM double-buffering

- `$0000-$7FFF`: 32 KiB fixed program ROM.
- `$8000-$BFFF` (read): 16 KiB banked program ROM (`$10000 + (port_f7 & 0x0F) * 0x4000`).
- `$8000-$BFFF` (write): Direct CPU write window into the non-displayed VRAM
  bank of either VDP1 (`port_f7` bit 5 = 1, bank = `!(bit 7)`) or VDP2
  (`port_f7` bit 5 = 0, bank = `!(bit 6)`), enabling tear-free double-buffered
  VRAM updates while each VDP scans its active bank (`bit 7` for VDP1, `bit 6`
  for VDP2).
- `$C000-$FFFF`: 16 KiB main work RAM.

I/O ports map `$7B` VDP1 PSG write, `$7E/$7F` VDP2 PSG write and VDP1 V/H
counter read, `$BA/$BB` VDP1 data/control, `$BE/$BF` VDP2 data/control (only
VDP2 `/INT` connects to Z80 `/INT`), `$E0-$E2` cabinet and P1/P2 inputs,
`$F2-$F3` DIP switches, `$F7` banking register, and `$F8-$FB` 8255 PPI. `$E1`/`$E2` read 0 on
boards without those joysticks (*Hang-On Jr.*, the dial boards, P2 on single-player sets).

The 315-5124 acts at fixed pixels of each 342-pixel line (pixel clock = CPU clock): its line
timer at 2, the V counter changes at 23, VINT (line 193 of the active-display count) at 24 and
the line interrupt at 26 (MAME `315_5124.cpp`). A frame starts at VBLANK, line 192.

### Dual-VDP compositing

Each 315-5124 renders its 256x192 Mode 4 scanline (32x28 4bpp planar background
with fine X/Y scroll, column-0 mask, and up to 64 sprites / 8 per line) using
measured 315-5124 RGB levels (`[0, 78, 160, 238]` for R/G, `[0, 98, 160, 238]`
for B). VDP2 outputs a per-pixel `Y1` opacity flag (`(pen & 0x0F) != 0` on
active pixels, or `(reg7 & 0x0F) != 0` on masked/blanked pixels); the final
composite selects VDP2 where `Y1 == 1` and reveals VDP1 where `Y1 == 0`.

---

## Save states and determinism

All three drivers serialize their complete machine state through `forge-state`
with dedicated section tags:

- `SYS1` (v1): main Z80, sound Z80, optional i8751 MCU, work/sprite/palette/video/sound
  RAMs, hardware collision matrices and summaries, PPI/PIO/MCU latches, ROM/VRAM
  banks, both SN76489A chips, cycle counters, and audio mixer state.
- `SYSC` (v1): MC68000, 64 KiB work RAM/NVRAM, 2048-word external palette RAM
  (rebuilding derived RGBA tables on load), `Vdp315_5313`, `Io315_5296`, YM3438,
  SN76489, uPD7759, protection FIFO, palette bank/base latches, IRQ latches,
  exact rational clock accumulators, and audio mixer state.
- `SYSE` (v1): Z80B, 16 KiB work RAM, all four 16 KiB VRAM banks, port `$F7`
  bank register, both `Vdp315_5124` instances, both SN76489 chips, PPI/ADC0804/uPD4701A
  state, cycle counters, and audio mixer state.
