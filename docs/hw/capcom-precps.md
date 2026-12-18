# Capcom Pre-CPS (8-bit, 16-bit 68000, Mitchell) and CPS-1 Bootleg Boards

Between 1984 and 1988, before standardizing on CPS-1, Capcom built a progression of
discrete 8-bit (Z80 and MC6809) and early 16-bit (MC68000) arcade PCBs, alongside
licensed Mitchell/Comad derivatives and later CPS-1 bootleg and home-console
conversions.

In `cabemu`, these boards are organized into two sibling modules under
`crates/cab-drivers/src/capcom/`:

- **`precps_8bit`**: Early 8-bit Z80/MC6809 Capcom boards (AY-3-8910 and dual-YM2203
  OPN generations), Mitchell Pang/Block Block Kabuki boards, *Egg Hunt*, and *Super Duck*.
- **`precps_16bit`**: Early 16-bit MC68000 Capcom boards (*Tiger Road* / *F-1 Dream* /
  *Pushman*, *Last Duel* / *Mad Gear* / *Led Storm*, *Bionic Commando*, *Street Fighter*),
  plus CPS-1 MSM5205/fcrash bootlegs, CPS Changer sets, and *Ken Sei Mogura*.

## Pre-CPS 8-bit and Mitchell boards (`precps_8bit`)

The 8-bit generation spans three audio/video eras:

1. **AY-3-8910 / PROM-palette era (1984-1985)**:
   - `vulgus` (*Vulgus*): Dual 3 MHz Z80s, 2x AY-3-8910, 256x224 vertical, IRQ PROM.
   - `sonson` (*SonSon*): Dual 1.5 MHz MC6809s, 2x AY-3-8910, 240x240 split-scroll tilemap.
   - `higemaru` (*Pirate Ship Higemaru*): Single Z80, 2x AY-3-8910, 256x224.
   - `1942` (*1942*): Dual 3 MHz Z80s, 2x AY-3-8910, 256x224 vertical, scanline sprite chains.
   - `exedexes` (*Exed Exes*): Dual Z80s, AY-3-8910 + 2x SN76489, 256x224 vertical.
2. **Dual-YM2203 OPN era (1985-1987)**:
   - `gng` (*Ghosts'n Goblins*): MC6809 main + Z80 sound + 2x YM2203, 256x224.
   - `commando` (*Commando*): Encrypted-opcode Z80 + Z80 sound + 2x YM2203, 256x224 vertical.
   - `gunsmoke` (*Gun.Smoke*): Z80 + Z80 sound + 2x YM2203, 256x224 vertical.
   - `lwings` (*Legendary Wings* / *Trojan* / *Avengers*): Z80 + Z80 sound + 2x YM2203, 256x224.
     *Avengers* adds an Intel 8751 (`av.13k`, run on `forge-mcs51`) that sends the sound
     commands, answers the main CPU's direction queries after a fixed delay loop and supplies
     background colours. The main Z80 takes one wait state in each memory cycle and each M1
     (the board's MREQ/WAIT wiremods), and it and the MCU take turns in 16 slices a line. The
     one dump of the 8751 has bit 7 of `$0B84` flipped; it reads `$02` (MAME `lwings.cpp`).
     *Fire Ball* (`fball`, FM Work) has one DIP bank whose bit 7, the test switch, is active
     high: it defaults to `$6D` (MAME `fball` DSWA).
   - `srumbler` (*The Speed Rumbler*): MC6809 with PROM banking + Z80 sound + 2x YM2203, 352x240 vertical.
   - `sidearms` (*Side Arms* / *Turtle Ship* / *Dyger* / *Twin Falcons* / *Whizz*): 8 MHz Z80 + Z80 sound (2x YM2203 or YM2151), 384x224 with EPROM starfield and 32x32 ROM tilemap.
     The Philko YM2151 board (*Twin Falcons*, *Whizz*) routes both outputs at 1.0 (MAME
     `whizz`); its mixer gain, 2048, is set against MAME's measured level.
   - `1943` (*1943* / *1943 Kai*): 6 MHz Z80 + i8751 MCU + Z80 sound + 2x YM2203, 256x224 vertical, dual 32x32 ROM tilemaps.
   - `blktiger` (*Black Tiger*): 6 MHz Z80 + i8751 MCU + Z80 sound + 2x YM2203, 256x224, paged 16x16 BG with color split priority.
3. **Mitchell / Comad derivatives (1989-1995)**:
   - `mitchell` (*Pang* / *Super Pang* / *Block Block* / *Super Buster Bros.* / *Mahjong*): Kabuki-encrypted Z80 + YM2413 (OPLL) + OKI MSM6295, 384x240, optional 93C46 EEPROM / NVRAM.
     The quiz boards *Quiz Tonosama no Yabou* and *Quiz Sangokushi* wait at power on with a
     blank EEPROM until START 2 is pressed, which has them initialize it (the operator's
     setup); cabemu reads START 2 pressed while their EEPROM is blank, so a first boot plays.
     *Monsters World* (`mstworld`, TCH bootleg): bit 0 of both player ports reads 0, which the
     game needs to copy a stage's background to the screen; its three DIP banks default to
     MAME's settings (`$A0`, `$F0`, `$F0`), and descrambling its program keeps the ROM's
     own bytes in the banks the table leaves out (MAME `mitchell.cpp` `init_mstworld`).
   - `egghunt` (*Egg Hunt*): Mitchell-style unencrypted Z80 + OKI MSM6295.
   - `supduck` (*Super Duck*): 8 MHz MC68000 + 2 MHz Z80 + banked OKI MSM6295 + Tiger Road sprites.

The Z80 boards' frames are counted on the main CPU's clock and start as VBLANK starts
(line 240 of 262; line 248 of 282 on `lwings`, line 240 of 256 on `sidearms`), with the
IRQ PROM's or the fixed lines' interrupts raised at the start of their line
(`LineGrid` in `common.rs`). No interrupt is raised before the first line after power on.

## Pre-CPS 16-bit 68000 and CPS-1 bootleg boards (`precps_16bit`)

All eight driver families in `precps_16bit` use a Motorola MC68000 main CPU paired
with one or two Z80 sound/drive CPUs, discrete Capcom or Comad video generators (or
the CPS-1 CPS-A/CPS-B ASICs), and real MCU firmware where present.

### Hardware summary

| `driver_id` | Representative games | Main CPU | Audio / Sub CPUs & Sound | MCU / Protection | Native Video |
|---|---|---|---|---|---|
| `tigeroad` | *Tiger Road*, *Toramichi*, *F-1 Dream*, *Pushman*, *Bouncing Balls* | MC68000 @ 12 MHz (`8 MHz` on Pushman/BBalls) | Z80 @ 4 MHz + 2x YM2203; 2nd Z80 + MSM5205 on *Toramichi* | i8751 (`f1dream`), MC68705R3 (`pushman*`) | 256x224 @ 60.096 Hz (32x32 ROM BG + 8x8 TX + 16x16 sprites, `xRGB444`) |
| `lastduel` | *Last Duel*, *Mad Gear*, *Led Storm* | MC68000 @ 12 MHz (`8 MHz` on Last Duel) | Z80 @ 4 MHz + 2x YM2203 (+ OKI6295 @ 750 kHz on *Mad Gear* / *Led Storm*) | None | 384x240 Rotate270 @ 57.445 Hz (dual 16x16 VRAM BG/FG + 8x8 TX + 16x16 sprites, `RGB4I`) |
| `bionicc` | *Bionic Commando*, *Top Secret* | MC68000 @ 12 MHz | Z80 @ 3.58 MHz + YM2151 | Intel i8751 MCU (`bionicc*`, `topsecrt*`; bypassed on bootlegs) | 256x224 @ 60.096 Hz (16x16 BG + split-priority 16x16 FG + 8x8 TX + 16x16 sprites, `RGB4I`) |
| `sf` | *Street Fighter* (1987, 6-button & pneumatic) | MC68000 @ 8 MHz | Music Z80 @ 3.58 MHz + YM2151; Voice Z80 @ 3.58 MHz + 2x MSM5205 (8 kHz IRQ) | Intel i8751 MCU (`sfua`, `sfj`, `sfw`) | 384x224 @ 60.000 Hz (dual 16x16 ROM BG/FG + 8x8 TX + 16x16 sprites, `xRGB444`) |
| `cps1bl_5205` | *SF2* / *SF2CE* / *Captain Commando* / *Knights* MSM5205 bootlegs | MC68000 @ 10 or 12 MHz | Z80 @ 4 MHz + YM2151 + 2x MSM5205 (LS157 nibble mux) | Bootleg GFX/sprite swaps (`captcommb2`, `sf2mdtb`) | 384x224 @ 59.637 Hz (CPS-1 video, identity mapper where PAL absent) |
| `fcrash` | *Final Crash*, *Final Fight* / *Carrier Air Wing* / *KoD* / *Mega Twins* / *WoF* / *Varth* bootlegs | MC68000 @ 10 or 12 MHz | Z80 + 2x YM2203 + 2x MSM5205 (*fcrash*/*ffightbl*/*cawingbl*) or YM2151 + OKI6295 | 93C46 EEPROM on `wofabl`/`wofr1bl` | 384x224 @ 59.637 Hz (CPS-1 video / simplified bootleg video registers) |
| `cps1_extra` | *SF2 STT*, *SF2 AMF*, *WoF* / *SFA* / *SFZ* CPS Changer | MC68000 @ 10 or 12 MHz | Standard YM2151 + OKI6295, or Kabuki Z80 + QSound HLE + 93C46 (`wofch`) | `MAPPER_SFZ63B`, Kabuki Wof (`wofch`), CPS Changer 6-button input | 384x224 @ 59.637 Hz (CPS-1 video) |
| `kenseim` | *Ken Sei Mogura* (Street Fighter II whack-a-mole) | MC68000 @ 12 MHz | Standard CPS-1 Z80 + YM2151 + OKI6295 + TMPZ84C011 drive board Z80 | `MAPPER_KNM10B`, TMPZ84C011 CTC/ports, MB89363B dual-8255 PPI | 384x224 @ 59.637 Hz (CPS-1 video) |

---

## Detailed 16-bit board architectures

### 1. Tiger Road / F-1 Dream / Pushman / Bouncing Balls (`tigeroad`)

#### Board variants and CPUs
- **Capcom Tiger Road PCB** (`tigeroad`, `tigeroadu`, `tigeroadb`, `toramich`):
  MC68000 at 12 MHz, Z80 at 4 MHz driving dual YM2203 (OPN) chips.
  *Toramichi* (`toramich`) adds a second 4 MHz Z80 driving an OKI MSM5205 ADPCM chip
  for Japanese speech samples, triggered by writes to the main sound latch.
- **Capcom F-1 Dream PCB** (`f1dream`, `f1dreamb`, `f1dreamba`):
  Same 12 MHz 68000 video/audio platform with an Intel i8751 MCU (`forge-mcs51`) on
  official `f1dream` handling protection commands and sprite/palette transfers via
  shared RAM and `P3.0` handshake. `f1dream` accepts both the MAME 0.289 parent ROM
  revision (`f1_hi.6j`/`f1_lo.6k`) and the alternate revision (`f1_02.6j`/`f1_03.6k`)
  through an optional `maincpu_alt` region fallback.
- **Comad Pushman / Bouncing Balls PCB** (`pushman*`, `bballs*`):
  MC68000 at 8 MHz, Z80 at 4 MHz driving dual YM2203 chips on Z80 I/O ports. Official
  *Pushman* sets run real MC68705R3 MCU firmware (`forge-m6805`) coupled to 68000
  shared registers for protection and input routing.

#### Memory map (Capcom Tiger Road / F-1 Dream)
- `$000000-$07FFFF`: 68000 program ROM.
- `$0C0000-$0C000F`: Active-low inputs (system, P1, P2, DIP switches A and B).
- `$0C0000-$0C0007` (write): Scroll X/Y, sound latch, and video/bank control.
- `$0E0000-$0E0FFF`: 8x8 foreground text tilemap RAM (`32x32`).
- `$0E8000-$0E87FF`: 12-bit `xRGB444` palette RAM (1,024 entries).
- `$0F0000-$0F1FFF`: Sprite RAM (double-buffered on VBlank; 16x16 4bpp Tiger Road format).
- `$0F8000-$0FFFFF`: 32 KiB 68000 work RAM (shared with MCU on `f1dream`).

#### Video pipeline
Visible output is 256x224 at `60.096 Hz` (`384x262`). Three layers render back-to-front:
1. **32x32 ROM-backed scrolling background** (`gfx2` + `bgmap` ROM, 128x128 tiles) with
   per-tile priority bit (`0x0008` in attribute word) splitting behind/in-front of sprites.
2. **16x16 4bpp buffered sprites** (`tigeroad_spr` format, up to 128 entries, pen 15
   transparent; `tigeroadb` swaps sprite byte nibbles at decode time).
3. **8x8 2bpp foreground text** (`32x32`, pen 3 transparent).

---

### 2. Last Duel / Mad Gear / Led Storm (`lastduel`)

#### Board variants
- **Last Duel** (`lastduel`, `lastduelo`, `lastduelj`, `lastduelb`):
  MC68000 at 8 MHz, Z80 at 4 MHz + dual YM2203 (1.5 MHz), MC68000 IPL 2/4 interrupts,
  64x64 row-scanned BG/FG tilemaps.
- **Mad Gear / Led Storm** (`madgear`, `madgearj`, `ledstorm`, `leds2011`, `leds2011u`):
  MC68000 at 12 MHz, Z80 at 4 MHz + dual YM2203 + OKI MSM6295 (`PIN7_HIGH`, 750 kHz),
  MC68000 IPL 5/6 interrupts, 64x32 column-scanned BG/FG tilemaps, and split sprite
  priority.

#### Video pipeline
Visible output is 384x240 rotated 270 degrees (vertical monitor, `57.445 Hz`). Palette RAM
uses 16-bit `RRRR_GGGG_BBBB_IIII` words (4-bit R/G/B modulated by a 4-bit brightness
nibble, matching MAME `lastduel_v.cpp`). Layers render in order: BG (16x16 4bpp),
low-priority sprites, FG (16x16 4bpp, pen 15 transparent), high-priority sprites, and
8x8 2bpp foreground text (pen 3 transparent).

---

### 3. Bionic Commando / Top Secret (`bionicc`)

#### Architecture and MCU
MC68000 at 12 MHz, Z80 at 3.579545 MHz driving a Yamaha YM2151 (3.579545 MHz, driving
Z80 `INT`), and an Intel i8751 MCU (`forge-mcs51`) on all official sets (`bionicc`,
`bionicc1`, `bionicc2`, `topsecrt`, `topsecrt2`). Bootlegs (`bioniccbl`, `bioniccbl2`)
omit the MCU and expose direct sound-latch writes and sprite DMA.

On official boards, the 68000 communicates with the i8751 through shared RAM (`$FF0000`
window) and triggers an MCU command/DMA cycle when writing the handshake port. `cabemu`
runs the real i8751 firmware synchronously until it releases its `P3.0` busy/handshake
line, executing authentic input reading, sprite buffer copying, and sound-command
forwarding to the Z80.

#### Video pipeline
256x224 at `60.096 Hz`. Palette RAM uses `RRRR_GGGG_BBBB_IIII` (16-bit words with 4-bit
brightness). Four layers render back-to-front:
1. **16x16 4bpp BG tilemap** (`64x64`).
2. **16x16 4bpp FG tilemap** (`64x64`) with per-tile split priority (behind/above sprites
   via pen priority mask).
3. **16x16 4bpp Tiger Road sprites** (buffered, pen 15 transparent).
4. **8x8 2bpp TX tilemap** (`32x32`, pen 3 transparent).

---

### 4. Street Fighter (1987) (`sf`)

#### Architecture
MC68000 at 8 MHz paired with two independent 3.579545 MHz Z80 audio CPUs:
- **Music Z80**: Drives a Yamaha YM2151 (3.579545 MHz, YM2151 IRQ -> Z80 `INT`).
- **Voice Z80**: Drives dual OKI MSM5205 4-bit ADPCM synthesizers fed by a periodic
  8 kHz interrupt (`3,579,545 / 448` cycles).

Japanese/World 6-button boards (`sfua`, `sfj`, `sfw`) include an Intel i8751 MCU
(`forge-mcs51`) with `P3.1` handshake for input/coin/protection handling. Pneumatic
pressure-pad cabinets (`sfan`, `sfjan`) convert digital punch/kick buttons into timed
pressure pulses for light/medium/heavy strength detection. Prototype `sfp` uses MC68000
level 6 interrupts instead of level 2.

Note that bit 7 (`$0080`) of the `SYSTEM` input port is active-high (`Freeze` switch), so
idle state holds `$FF7F`.

#### Video pipeline
384x224 at `60.000 Hz`. Palette RAM is 12-bit `xRGB444`. Both BG and FG layers are
32x32 / 16x16 ROM-backed tilemaps (`bgmap` / `fgmap`), overlaid with 16x16/32x32 4bpp
sprites (inverted bitplane data, plane order `{4, 0, half+4, half}`) and an 8x8 2bpp
foreground text layer.

---

### 5. CPS-1 Bootlegs (`cps1bl_5205` and `fcrash`)

Bootleg CPS-1 boards replace Capcom's custom audio section (and sometimes CPS-B PAL
protection) with off-the-shelf sound chips and simplified glue logic:

- **`cps1bl_5205`** (13 sets: `captcommb2`, `knightsb`, `knightsb3`, `sf2b`, `sf2b2`,
  `sf2ceb`, `sf2ceb2`, `sf2ceb3`, `sf2ceb4`, `sf2ceb5`, `sf2mdt`, `sf2mdta`, `sf2mdtb`):
  Replaces the OKI6295 with dual OKI MSM5205 chips driven through 74LS157 nibble
  multiplexers alongside a YM2151 on a 4 MHz Z80. Handles `captcommb2` sprite buffer
  inversion and bitswap, `sf2mdtb` 8-byte GFX ROM swaps, and level-4 IRQ timing on `sf2*`
  bootlegs.
- **`fcrash`** (11 sets: `cawingbl`, `cawingb2`, `fcrash`, `ffightbl`, `ffightbla`,
  `kodb`, `mtwinsb`, `sgyxz`, `wofabl`, `wofr1bl`, `varthb`):
  Covers both dual-YM2203 + dual-MSM5205 bootleg sound boards (*Final Crash*,
  *Final Fight* bootlegs, *Carrier Air Wing* bootlegs with level-6 IRQ) and
  YM2151 + OKI6295 bootleg boards (*King of Dragons*, *Mega Twins*, *San Guo Ying Xiong
  Zhuan*, *Warriors of Fate* bootlegs with 93C46 EEPROM, and *Varth* bootleg).

Bootleg sets lacking a B-board PAL mapper use an identity pass-through `GfxMapper`,
matching MAME's direct tile-code wrapping.

---

### 6. Remaining CPS-1 / CPS Changer Sets (`cps1_extra`) and Ken Sei Mogura (`kenseim`)

- **`cps1_extra`** (6 sets):
  - `sf2stt` (*Street Fighter II: Champion Edition* Street Turbo) and `sf2amf` (*SF2 CE*
    Accelerator / Magic) run on standard 10/12 MHz CPS-1 video and YM2151 + OKI6295
    sound with bootleg kludge `0x41`.
  - `wofch` (*Tenchi wo Kurau II* CPS Changer) runs on the CPS-1.5 QSound board with
    Kabuki `Wof` Z80 decryption, QSound HLE, 93C46 EEPROM, and CPS Changer joypad
    mapping.
  - `sfach`, `sfzch`, `sfzbch` (*Street Fighter Zero / Alpha* CPS Changer) run on 12 MHz
    CPS-1 with `MAPPER_SFZ63B`, YM2151 + OKI6295, and CPS Changer 6-button input ports.
- **`kenseim`** (*Ken Sei Mogura: Street Fighter II*):
  Combines a 12 MHz CPS-1 board (`MAPPER_KNM10B`, YM2151 + OKI6295) with an auxiliary
  whack-a-mole drive board powered by a Toshiba TMPZ84C011 (Z80 + 4-channel CTC + 5
  parallel I/O ports) and a Fujitsu MB89363B dual-8255 PPI. Arcade buttons map to mole
  pad hits so the cabinet runs interactively without physical solenoid hardware.

---

## ROM unpacking and savestate determinism

All 67 `precps_16bit` ROM sets use exact MAME `mame0289` CRC-32 checksums and byte
sizes in `crates/cab-drivers/src/capcom/precps_16bit/manifests.rs`. A shared
`rom_unpack` engine reconstructs MAME's `ROM_LOAD16_BYTE`, `ROM_LOAD16_WORD_SWAP`,
`ROM_LOAD32_*`, `ROM_LOAD64_*`, `ROM_FILL`, and `ROM_COPY` layouts deterministically from
linearly verified `cab-rom` regions.

Every board implements deterministic `forge-state` serialization (with 4-byte section
tags `TIGR`, `LSDL`, `BION`, `SF1B`, `CPBL`, and `CPEX`) covering all CPU registers,
MCU internal RAM/SFRs, audio chip state, RAM, palette, latches, and frame/audio cycle
accumulators.

## Attribution

All hardware documentation, memory maps, clocks, GFX layouts, MCU wiring, and ROM
manifests for `precps_8bit` and `precps_16bit` were derived from audited MAME `mame0289`
BSD-3-Clause sources under `src/mame/capcom/` (including `tigeroad.cpp`, `tigeroad_v.cpp`,
`tigeroad_spr.cpp`, `lastduel.cpp`, `lastduel_v.cpp`, `bionicc.cpp`, `bionicc_v.cpp`,
`sf.cpp`, `sf_v.cpp`, `cps1.cpp`, `cps1_v.cpp`, `cps1bl_5205.cpp`, `fcrash.cpp`,
`fcrash.h`, `kenseim.cpp`, `mitchell.cpp`, `gng.cpp`, `1942.cpp`, `1943.cpp`,
`commando.cpp`, `gunsmoke.cpp`, `lwings.cpp`, `sidearms.cpp`, `blktiger.cpp`,
`srumbler.cpp`, `vulgus.cpp`, `sonson.cpp`, `higemaru.cpp`, `exedexes.cpp`,
`egghunt.cpp`, `supduck.cpp`) and `src/devices/cpu/z80/tmpz84c011.cpp` and
`src/devices/machine/mb89363b.cpp`.
