# Wave 4 SH-2 Arcade Boards (`cab-sh2`)

The `cab-sh2` crate implements four Hitachi SH-2 (SH7604) 32-bit RISC arcade
hardware families built on `forge-sh2`:

- `cps3`: Capcom CP System III (61 sets: 7 parents, 54 clones; 18 NO-CD SIMM
  sets + 43 CD/BIOS sets)
- `suprnova`: Super Kaneko Nova System (SKNS) (41 sets: 15 parents, 26 clones)
- `psikyosh`: Psikyo SH-2 PS3v1 / PS5 / PS5v2 (16 sets: 10 parents, 6 clones)
- `psikyo4`: Psikyo PS4 / PS6807 (8 sets: 7 parents, 1 clone)

Total catalog: 126 audited MAME `mame0289` ROM sets (39 parents, 87 clones).

## Capcom CP System III (`cps3`)

### System architecture and clocks

| Subsystem | Chip | Clock / Rate | Role |
|---|---|---|---|
| Main CPU | Hitachi SH7604 (SH-2) | 25.0 MHz (`6.25 MHz * 4`) | Game logic, PPU DMA setup, flash access, and sound control |
| Video | CPS-3 PPU + SS | `42.954545 MHz / 6` pixel | 4 scroll/linescroll tilemaps, zoomed sprites, fullscreen zoom, SS 8x8x4bpp overlay |
| Audio | CPS-3 Custom PCM ASIC | `42.954545 MHz / 3` (`~37,286.93 Hz`) | 16-channel 8-bit signed PCM from graphics/audio SIMM flash |
| Flash SIMMs | Fujitsu MBM29F016A | up to 6 SIMMs (80 MiB total) | Program SIMMs 1-2 (16 MiB) and graphics/audio SIMMs 3-6 (64 MiB) |
| NVRAM | Serial EEPROM interface | 128 bytes | High scores, book-keeping, and test menu configuration |

Video timing uses `42,954,545 / (6 * 455 * 264)` (~59.5995 Hz) with a default
visible resolution of 384x224 pixels and dynamic widescreen switching to
496x224 via CRTC registers (`0x040C_0060..0x040C_007F`).

### Security encryption and SIMM flash layout

- **2-key 32-bit Feistel XOR cipher:** `cps3_mask(addr, key1, key2)` decrypts
  the 512 KiB cart boot flash (`0x0000_0000`, which holds our boot program:
  [CPS-3 boot program](cps3-bios.md)) and SIMM1/SIMM2 program flash
  (`0x0600_0000..0x06FF_FFFF`). Decrypted caches (`bios_decrypted` and
  `decrypted_gamerom`) are pre-computed at load time and rebuilt on reset or
  savestate load, and are never serialized in savestates.
- **Encryption modes:** `alt_encryption = 0` (standard cartridge encryption on
  both data and opcodes), `alt_encryption = 1` (dead-cartridge mode such as
  `sfiii2` / `cps3boota`: raw data reads, decrypted opcode fetches), and
  `alt_encryption = 2` (unencrypted multi-boot sets such as `cps3boot`).
- **NO-CD SIMM sets vs CD sets:** All 18 NO-CD SIMM sets (`redearthn`,
  `redearthnr1`, `sfiiin`, `sfiiina`, `sfiii2n`, `jojon`, `jojonr1`, `jojonr2`,
  `sfiii3n`, `sfiii3na`, `sfiii3nr1`, `sfiii3nar1`, `jojoba`, `jojoban`,
  `jojobanr1`, `jojobaner1`, `jojobanr2`, `jojobaner2`) include their complete
  SIMM1-SIMM6 flash chip regions. The 43 CD-ROM sets (`is_cd_set: true`) list
  the same SIMM chips as optional: a zip that holds SIMM dumps runs from them,
  otherwise the SIMMs start erased. No set lists the cart's boot flash file
  (`*.29f400.u2`); a zip that holds one is identified by name and the file is
  never read. The WD33C93A (`forge-wd33c93`) is on the bus with forge-scsi's CD-ROM drive
  at ID 1, holding the set's CD when it is found; our boot program installs a CD
  set's game from it into erased SIMMs ([cps3-bios.md](cps3-bios.md)).
- **Minimal Fujitsu 29F016A FSM:** Tracks Read Array (`0xF0`), Autoselect
  (`0x90`, returning Fujitsu `0x04` / 29F016A `0xAD`), Byte Program (`0xA0`),
  and Sector/Chip Erase (`0x80`/`0x30`/`0x10`) directly over the linearized
  `user4_raw` and `user5` buffers without duplicating 80 MiB of per-chip arrays.

### SH-2 memory map

| Address range | Access | Hardware target |
|---|---|---|
| `0x0000_0000-0x0007_FFFF` | R | 512 KiB cart boot flash: our boot program ([doc](cps3-bios.md)), pre-decrypted |
| `0x0200_0000-0x0207_FFFF` | R/W | 512 KiB Main Work RAM |
| `0x0300_0000-0x0300_03FF` | R/W | 1 KiB FRAM (memory test scratch RAM) |
| `0x0400_0000-0x0407_FFFF` | R/W | 512 KiB Sprite / Tilemap RAM |
| `0x0408_0000-0x040B_FFFF` | R/W | 256 KiB / 131,072-entry 15-bit BGR555 CRAM (DAC bits 0-2 grounded) |
| `0x040C_0000-0x040C_00AF` | R/W | PPU global scroll, tilemap regs, CRTC/zoom, DMA status, sprite/char/palette DMA |
| `0x040E_0000-0x040E_02FF` | R/W | 16-channel CPS-3 custom PCM sound ASIC |
| `0x0410_0000-0x041F_FFFF` | R/W | 8 MiB Character RAM (1 MiB window selected by `cram_bank & 7`) |
| `0x0420_0000-0x043F_FFFF` | R/W | Banked graphics/audio SIMM3-6 flash window (`cram_gfxflash_bank`) |
| `0x0500_0000-0x0500_0007` | R | Active-low 6-button fighting inputs (`INPUTS` + `EXTRA`) |
| `0x0500_1000-0x0500_1203` | R/W | 128-byte EEPROM latch/storage interface |
| `0x0504_0000-0x0504_FFFF` | R/W | 32 KiB SS foreground tilemap/rowscroll/4bpp tiles (odd bytes) |
| `0x0505_0000-0x0505_002B` | W | SS scroll and palette base registers |
| `0x0510_0000-0x0513_0003` | W | IRQ acknowledge lines (IRL 12 VBlank, IRL 10 DMA, IRL 14, IRL 6) |
| `0x0514_0000-0x0514_0003` | R/W | WD33C93A SCSI controller (`forge-wd33c93`): port 0 on bits 16-23, port 1 on bits 0-7; CD-ROM drive at ID 1 (forge-scsi `CdRom`, with the set's CD when it is found), interrupt and DMA request not wired |
| `0x0600_0000-0x06FF_FFFF` | R/W | SIMM1 (`0x0600_0000`) and SIMM2 (`0x0680_0000`) program flash |

### Controls

Standard 6-button Capcom fighting layout: P1/P2 8-way joystick, Buttons 1-3
(Jab/Strong/Fierce Punch or Light/Medium/Strong) in `INPUTS`, Buttons 4-6
(Short/Forward/Roundhouse Kick or Stand) in `EXTRA` and `INPUTS` bit 26 (P2
BTN6), P1/P2 Start, Coin 1/2, Service, and Test.

### Integration notes for `forge-sh2`

- `forge-sh2` handles on-chip DMAC transfers via standard `Bus::read_*` and
  routes `0xC000_0000-0xC000_0FFF` directly to `Sh2::internal_ram`. For full
  encrypted CPS-3 boot sequences that execute encrypted code out of cache RAM
  (`0xC000_0000-0xC000_03FF`) or rely on SH-2 DMAC bypassing cartridge
  encryption (MAME's `SH2_DMA_KLUDGE_CB`), optional `forge-sh2` hooks for DMAC
  read transforms and cache-RAM opcode fetch delegation can be wired cleanly in
  a follow-up `forge-sh2` change.

---

## Super Kaneko Nova System (`suprnova`)

### System architecture and clocks

| Subsystem | Chip | Clock / Rate | Role |
|---|---|---|---|
| Main CPU | Hitachi SH7604 (SH-2) | 28.636 MHz | Game logic, sprite/tilemap control, HIT/RTC/YMZ I/O |
| Video (Sprites) | Kaneko `SPCII-A`/`SPCII-B` | 59.5971 Hz | Double-buffered RLE-compressed zoomed sprites with priority and additive blend |
| Video (BG) | Kaneko `VIEWIII-A` | 59.5971 Hz | Dual 64x64 4bpp/8bpp ROZ/rowscroll/colscroll tilemaps (RAM tiles on layer 1) |
| Audio | Yamaha YMZ280B | 16.666666 MHz (`33.333333 MHz / 2`) | 8-channel ADPCM/PCM stereo audio (`forge-ymz280b`) |
| Coprocessors | HIT ASIC + MSM6242 RTC | Deterministic | 3D bounding-box collision, region lock, PRNG, BCD calendar clock |
| NVRAM | Battery-backed SRAM | 8 KiB | Per-game settings and high scores (`0x0100_0000`) |

### Clean-room SKNS BIOS HLE

SuperNova cartridges boot through a 512 KiB regional motherboard BIOS
(`skns.zip`). To allow every SKNS game to run out of the box with zero external
BIOS archive required, `suprnova` includes a clean-room built-in SH-2 bootstrap
generator (`build_hle_bios`) whenever `"maincpu"` (`RomFlags::BIOS_OPTIONAL`) is
absent:

1. Populates the SH-2 exception vector table (`0x0000_0000-0x0000_03FF`) with
   initial reset PC `0x0000_0500`, initial SP `0x060F_FFF0`, and safe `RTE; NOP`
   default handlers for all external/peripheral vectors.
2. Places the expected ASCII motherboard region banner at `0x0000_0420`
   (`"FOR JAPAN"`, `"FOR USA  "`, `"FOR KOREA"`, `"FOR EUROP"`, or `"FOR ASIA "`)
   matching the cartridge's hardware region.
3. Unlocks the HIT collision ASIC by writing the regional unlock word to
   `0x0180_0000`.
4. Initializes the sprite and background palette brightness registers
   (`0x02A0_0000-0x02A0_001C`) to full unity brightness (`0x0101` / `0x00FF`).
5. Inspects the cartridge header at `0x0400_0000` (loading `[entry_pc, sp]` when
   a valid vector pair is present, or jumping directly to `0x0400_0000`
   otherwise), clears scratch registers, and jumps to the cartridge entry point.

If an authentic `skns.zip` BIOS is supplied or loaded through
`set_firmware_override`, the driver automatically uses it in place of the HLE
bootstrap.

### Controls

Supports standard 2-player 1/2/3-button joystick sets, 1-player sets (`vsnetscr`,
`jjparads`, `jjparad2`), *Gals Panic S* series 1-button controls, and rotary
paddle controls (*Puzz Loop*, *Varia Metal* / *VS Block Breaker*) mapped to
pointer horizontal delta (`pointer.dx`), analog X axis, and D-pad left/right
fallback. Vertical titles (*Cyvern*, *Sengeki Striker*, *Sarukani Hamu Zou*,
*Tel Jan*) declare `Rotate270` or `Rotate90` screen orientation metadata.

---

## Psikyo SH-2 (`psikyosh`)

### System architecture and clocks

| Subsystem | Chip | Clock / Rate | Role |
|---|---|---|---|
| Main CPU | Hitachi SH7604 (SH-2) | 28.63636 MHz (`57.27272 MHz / 2`) | Game logic, PS6406B sprite/BG lists, YMF278B and EEPROM I/O |
| Video | Psikyo PS6406B (`PS3v1` / `PS5` / `PS5v2`) | 60.0 Hz (57.27272 MHz / 4 pixel) | 320x224 or 320x240, 3+1 BG tilemap layers, zoomed 4bpp/8bpp sprites, alpha/lineblend |
| Audio | Yamaha YMF278B (OPL4) | 33.8688 MHz (44,100 Hz native) | 18-ch OPL3 FM + 24-ch PCM wavetable (`forge-ymf278b`) |
| NVRAM | 93C56 Microwire EEPROM | 256 bytes | High scores and soft-DIP settings (`Eeprom93c56x8`) |

### Video and variants

- **Board variants:** `Ps3V1` (*Strikers 1945 II*, *Sol Divide*, *Daraku
  Tenshi*, *Space Bomber*), `Ps5` (*Strikers 1945 III* / *1999*, *Gunbird 2*,
  *Dragon Blaze*), `Ps5_240` (240-line boards), `Ps5Mahjong` (*Mahjong G-Taste*
  matrix input), and `S1945iiiBl` / `S1945iiiBla` bootleg ROM mapping.
- **TATE vertical orientation:** Vertical shmups (*Strikers 1945 II*,
  *Strikers 1945 III*, *Gunbird 2*, *Dragon Blaze*) carry `Orientation::Rotate270`
  metadata.
- **Rendering:** Per-scanline prelineblend background clear, priority-ordered
  passes (`0..=7`) interleaving zoomed/unzoomed sprites (with Z-buffer and
  per-palette or fixed alpha blending), 16x16 scroll/rowscroll/rowzoom BG
  tilemaps, and postlineblend full-line alpha overlays.

---

## Psikyo PS4 (`psikyo4`)

### System architecture and clocks

| Subsystem | Chip | Clock / Rate | Role |
|---|---|---|---|
| Main CPU | Hitachi SH7604 (SH-2) | 28.63636 MHz | Game logic, PS6807 sprite list, YMF278B and EEPROM I/O |
| Video | Psikyo PS6807 | 60.0 Hz | 8bpp sprite-only video (primary screen: 320x224 `ps4big` / 320x240 `ps4small`) |
| Audio | Yamaha YMF278B (OPL4) | 33.8688 MHz (44,100 Hz native) | Banked OPL4 wavetable + FM stereo output (`forge-ymf278b`) |
| NVRAM | 93C56 Microwire EEPROM | 256 bytes | Settings and scores (`Eeprom93c56x8`) |

Covers *Taisen Hot Gimmick* (series 1-5), *Lode Runner: The Dig Fight* (parent +
clone), and *Quiz de Idol! Hot Debut* with Joystick, Quiz, and Mahjong input
modes, screen brightness scaling, and banked YMF278B wave memory.

---

## Savestate sections

All four drivers serialize deterministic machine state via `forge-state` and
reconstruct derived caches (decrypted CPS-3 ROMs, RGBA palette tables, latched
sprite lists) on load:

| Driver | Section tag | Version | NVRAM size |
|---|---|---|---|
| `cps3` | `CPS3` | 4 | 128 bytes (EEPROM) |
| `suprnova` | `SKNS` | 1 | 8,192 bytes (battery SRAM) |
| `psikyosh` | `PSH\0` | 1 | 256 bytes (93C56 EEPROM) |
| `psikyo4` | `PS4\0` | 1 | 256 bytes (93C56 EEPROM) |

CPS-3 version 4 adds the CD-ROM drive (forge-scsi), version 3 the WD33C93A (`WD33` section). Version 2 adds the SIMM flash: a bitmap of the 128 KiB blocks of the
linear program (16 MiB) and graphics/sound (64 MiB) images that were programmed or
erased since the set was loaded, then those blocks' bytes. Loading puts every
other changed block back as it was at load. Older states load without what they lack.

## Audited MAME `mame0289` source attribution

All hardware register maps, timing constants, video/audio algorithms, encryption
keys, and ROM manifests were audited exclusively against MAME `mame0289`
BSD-3-Clause source files:

- `src/mame/capcom/cps3.cpp` (BSD-3-Clause; David Haywood, Andreas Naive, Tomasz Slanina, ElSemi)
- `src/mame/capcom/cps3.h` (BSD-3-Clause; David Haywood, Andreas Naive, Tomasz Slanina, ElSemi)
- `src/mame/capcom/cps3_a.cpp` (BSD-3-Clause; Philip Bennett)
- `src/mame/capcom/cps3_a.h` (BSD-3-Clause; Philip Bennett)
- `src/mame/kaneko/suprnova.cpp` (BSD-3-Clause; David Haywood, Paul Priest, Olivier Galibert)
- `src/mame/kaneko/suprnova.h` (BSD-3-Clause; David Haywood, Paul Priest, Olivier Galibert)
- `src/mame/kaneko/suprnova_v.cpp` (BSD-3-Clause; David Haywood, Paul Priest, Olivier Galibert)
- `src/mame/kaneko/kaneko_rlespr.cpp` (BSD-3-Clause; David Haywood, Paul Priest, Olivier Galibert)
- `src/mame/kaneko/kaneko_rlespr.h` (BSD-3-Clause; David Haywood, Paul Priest, Olivier Galibert)
- `src/mame/psikyo/psikyosh.cpp` (BSD-3-Clause; David Haywood, Paul Priest)
- `src/mame/psikyo/psikyosh.h` (BSD-3-Clause; David Haywood, Paul Priest)
- `src/mame/psikyo/psikyosh_v.cpp` (BSD-3-Clause; David Haywood, Paul Priest)
- `src/mame/psikyo/psikyo4.cpp` (BSD-3-Clause; David Haywood, Paul Priest)
- `src/mame/psikyo/psikyo4.h` (BSD-3-Clause; David Haywood, Paul Priest)
- `src/mame/psikyo/psikyo4_v.cpp` (BSD-3-Clause; David Haywood, Paul Priest)
