# Capcom CPS-2 (Capcom Play System 2)

The Capcom Play System 2 (CPS-2, 1993 to 2004) evolves Capcom's CPS-1 architecture
into a standardized two-board cartridge-like arcade system built around a 16 MHz
Motorola MC68000 with hardware opcode encryption, upgraded banked sprite hardware
with 8-level tilemap priority interleaving, and an 8 MHz Z80 + Capcom DL-1425 QSound
stereo audio subsystem.

In `cabemu`, the `cps2` driver (`crates/cab-drivers/src/capcom/cps2/`) emulates
standard CPS-2 boards, Tournament Battle communication-equipped boards (`ssf2tb*`),
dead-battery / Phoenix boards, single-board releases, paddle/spinner-capable boards
(`ecofghtr`, `pzloop2`), and the `gigaman2` bootleg hardware, covering all 324 sets
(40 parents and 284 clones) without requiring any external `qsound.zip` DSP ROM.

## System architecture and clocks

A CPS-2 stack consists of a region-coded A-board motherboard and a replaceable game
B-board (plus optional ROM or SIMM daughterboards on later titles):

- **A-board**: CPS-A-01 (`DL-0311`) and CPS-B-21 (`DL-0921`) graphics ASICs, DRAM
  controller (`DL-1625` / `DL-2227`), I/O controller (`DL-1123`), 8 MHz Z80 (or
  unencrypted Kabuki `DL-030P`), Capcom DL-1425 QSound DSP, 93C46 x16 serial EEPROM,
  JAMMA connector, and CN5 34-pin extra button / 3P / 4P harness.
- **B-board**: Motorola H4C gate array containing the 16 MHz 68000 and battery-backed
  64-bit decryption key SRAM (`DL-1525 SPA`), custom sprite/GFX gate arrays
  (`DL-1827 CIF`, `DL-1727 MIF`, `DL-1927 CGA`, `DL-2027 CGD`), main program ROMs,
  64-bit interleaved GFX ROMs (or 72-pin Flash SIMMs), QSound sample ROMs, and audio
  Z80 program ROMs.

| Subsystem | Chip | Clock / Rate | Role |
|---|---|---|---|
| Master video clock | Crystal | 16.0 MHz (`8.0 MHz` pixel clock) | 512 pixels/line x 262 scanlines (`~59.6374 Hz`) |
| Main CPU | Motorola MC68000 (`forge-m68000`) | 16.0 MHz (`~11.8 MHz` effective with DRAM waitstates) | Game logic, VRAM/OBJ updates, raster effects, I/O |
| Opcode encryption | `DL-1525 SPA` (`cps2::crypt`) | Load-time 64-bit Feistel | Decrypts 68000 program fetches (`FC = x10`) within per-game range |
| Audio CPU | Zilog Z80 (`forge-z80`) | 8.0 MHz | QSound driver with 250 Hz periodic IRQ (`8 MHz / 32,000`) |
| Sound DSP | Capcom DL-1425 HLE (`forge-qsound`) | 60.0 MHz / 2496 (`~24,038.46 Hz`) | 16 PCM voices, 3 ADPCM voices, echo delay line, stereo pan |
| Non-volatile storage | Atmel 93C46 (`cps1::eeprom`) | Microwire serial (64 x 16-bit) | Settings, region/bookkeeping, and high-score persistence |

Each frame executes 262 scanlines of 1,024 master cycles (512 pixel clocks,
`268,288` master cycles per frame, `16,000,000 / 268,288 = 59.6374 Hz`). Visible
display spans 384x224 pixels (`x = 64..447`, `y = 16..239`). Vertical shooters such
as *19XX* and *Dimahoo* mount the CRT rotated 270 degrees (`Orientation::Rotate270`).

## 64-bit Feistel opcode encryption

CPS-2 encrypts only 68000 program space fetches (function code `FC = 010` /
`110`: instruction/extension fetches, power-on reset SSP and PC at
`$000000-$000007`, and PC-relative `(d16, PC)` / `(d8, PC, Xn)` reads), while data
bus reads (`FC = 001` / `101`: exception vectors `$000008-$0003FF`, register
indirect, and absolute ROM reads) read raw unencrypted ROM bytes.

Each game's 20-byte `.key` block encodes a 64-bit master key and an encrypted upper
address limit (`$000000..=upper`, or `$FF0000..=$FFFFFF` on dead/Phoenix boards where
`decoded[9] == 0xFFFF`). For every 16-bit word address `A` in range, the hardware
computes:

```text
seed   = FN1(A & 0xFFFF, master_key)
subkey = master_key XOR expand_64(seed)
plain  = FN2(cipher, subkey)
```

where `FN1` and `FN2` are four-round Feistel networks built from four 6-input,
2-output S-boxes per round. `cabemu` pre-decrypts the program ROM into a separate
opcode buffer at load time and serves `Bus::fetch_byte` and `Bus::fetch_word`
from the decrypted image while serving `Bus::read_word` and `Bus::read_byte` from
the raw ROM image.

## MC68000 memory map

| Address range | Size | Access | Hardware target |
|---|---|---|---|
| `$000000-$3FFFFF` | Up to 4 MiB | R | Main 68000 program ROM (separate decrypted opcode fetch vs raw data read) |
| `$400000-$40000B` | 12 B | R/W | CPS-2 OBJ output registers (`BASE`, `UNK1`, `PRI`, `UNK2`, `XOFFS`, `YOFFS`) |
| `$618000-$619FFF` | 8 KiB (4 KiB low bytes) | R/W | QSound shared RAM bank 0 (Z80 `$C000-$CFFF`), high byte `$FF` |
| `$620000-$620021` | I/O | R/W | Optional Tournament Battle D71051C serial communication board (`ssf2tb*`) |
| `$660000-$663FFF` | 16 KiB | R/W | Optional extra adapter RAM (`$664000-$664001` control word) |
| `$700000-$701FFF` | 8 KiB | R/W | CPS-2 OBJ sprite RAM bank `objram_bank ^ 0` |
| `$708000-$70FFFF` | 8 KiB (mirrored) | R/W | CPS-2 OBJ sprite RAM bank `objram_bank ^ 1` |
| `$800100-$80013F` | 64 B | W | CPS-A video registers (mirror of `$804100-$80413F`) |
| `$800140-$80017F` | 64 B | R/W | CPS-B-21 registers, hardware multiplier, raster counters (mirror of `$804140-$80417F`) |
| `$804000-$804001` | I/O | R | `IN0`: P1/P2 sticks and buttons 1..4 (or paddle/spinner mux on `pzloop2`/`ecofghtr`) |
| `$804010-$804011` | I/O | R | `IN1`: Kick harness (P1/P2 buttons 4..6) or P3/P4 sticks and buttons |
| `$804020-$804021` | I/O | R | `IN2`: 93C46 EEPROM `DO` (bit 0), Test/Service, Starts 1..4, Coins 1..4 (bit 14 = P2 BTN6 on 6B) |
| `$804030-$804031` | I/O | R | Digital volume slider state (`$E021` at max; `$D000` on single-board sets) |
| `$804040-$804041` | I/O | W | High byte: EEPROM `DI` (bit 12), `CLK` (bit 13), `CS` (bit 14); Low byte: Z80 reset (bit 3, active-low), coin counters/lockouts |
| `$8040E0-$8040E1` | I/O | W | CPS-2 OBJ RAM bank swap (`bit 0`) |
| `$804100-$80413F` | 64 B | W | CPS-A video registers (32 x 16-bit words) |
| `$804140-$80417F` | 64 B | R/W | CPS-B-21 video registers (fixed `CPS_B_21_DEF` layout) |
| `$900000-$92FFFF` | 192 KiB | R/W | Shared GFX RAM (SCROLL1/2/3 tilemaps, rowscroll table, palette source) |
| `$FF0000-$FFFFFF` | 64 KiB | R/W | 68000 work RAM (dead/Phoenix boards mirror CPS-2 OBJ output registers at `$FFFFF0-$FFFFFB`) |

## Video hardware and raster interrupts

CPS-2 retains the CPS-A / CPS-B-21 tilemap and palette engine (`SCROLL1` 8x8,
`SCROLL2` 16x16 with per-scanline rowscroll, `SCROLL3` 32x32, and 6 pages of 512
12-bit RGB + 4-bit brightness palette entries) with fixed `CPS_B_21_DEF` register
offsets (`layer_control = $26`, `palette_control = $30`, hardware multiplier at
`$00-$07`, raster counters at `$0E`, `$10`, `$12`).

Key CPS-2 video enhancements over CPS-1:

1. **2 MiB GFX bank unshuffling**: After 64-bit ROM interleaving, each 2 MiB
   (`$200000`) bank of GFX ROM undergoes a recursive 8-byte chunk unshuffle before
   4bpp planar-to-chunky decoding. Tilemap layers (`SCROLL1/2/3`) map into bank 1
   (`+$800000` bytes), while CPS-2 sprites directly index up to 32 MiB of 16x16
   tiles via an 18-bit tile code (`word2 | ((y & $6000) << 3)`).
2. **Banked CPS-2 OBJ sprites and 8-level priority**: Two 8 KiB OBJ RAM banks
   (`$700000` and `$708000`) are toggled via `$8040E0` bit 0 and latched at VBlank
   alongside the priority control register (`$400004`, 4 nibbles assigning priorities
   `0..7` to tilemap layers). Sprites carry a 3-bit priority in `x >> 13`, global
   X/Y offsets (`$400008`/`$40000A`, toggled per-sprite by attribute bit 7), 10-bit
   coordinate wrapping, and multi-tile `nx x ny` blocks. Sprites render from the end
   of the table backward so higher-index entries take priority over lower-index
   entries, including priority-0 masking sprites.
3. **Mid-frame raster interrupts**: CPS-B-21 drives two 9-bit scanline counters
   (`$10`, `$12`) and an X offset counter (`$0E`). When either scanline counter hits
   zero, `IPL2` (68000 level 4 autovector; level 6 when combined with VBlank `IPL1`)
   fires at the programmed horizontal position. `cabemu` renders visible scanlines
   `16..239` progressively so mid-frame scroll, rowscroll, and palette splits render
   on the exact scanline.

## Audio subsystem

All standard CPS-2 boards pair an unencrypted 8 MHz Z80 (`forge-z80`) with the
clean-room `forge-qsound` HLE DSP:

- `$0000-$7FFF`: Fixed 32 KiB Z80 program ROM.
- `$8000-$BFFF`: 16 KiB banked music ROM window (`$D003` selects 4-bit bank starting
  at offset `$10000`).
- `$C000-$CFFF`: 4 KiB shared RAM bank 0 (accessible by 68000 at `$618000-$619FFF`).
- `$D000-$D002`: QSound command write ports (data high, data low, register select).
- `$D007`: QSound ready status (`$80` ready).
- `$F000-$FFFF`: 4 KiB Z80 work RAM.

The Z80 receives a 250 Hz periodic IRQ (`8,000,000 / 32,000` T-states) and can be
held in reset by the 68000 via bit 3 of `$804040`. The `gigaman2` bootleg replaces
QSound with an OKI MSM6295 ADPCM chip (`forge-oki6295`) and dummy RAM at `$618000`.

## Savestates and NVRAM

`Cps2Board::state()` serializes all CPU, video, OBJ bank, raster counter, Z80,
QSound/OKI, mixer, and 93C46 EEPROM state under the `CPS2` v1 `forge-state` section.
The 128-byte 93C46 EEPROM persists across sessions via `nvram()` / `load_nvram()`.

## Reference sources

Hardware details, Feistel S-boxes, key decoding, GFX bank unshuffling, memory maps,
and ROM manifests were verified against audited MAME `mame0289` (`BSD-3-Clause`):

- `src/mame/capcom/cps2.cpp`
- `src/mame/capcom/cps2crypt.cpp`
- `src/mame/capcom/cps1.h`, `src/mame/capcom/cps1.cpp`, `src/mame/capcom/cps1_v.cpp`
