# CPS-3 boot program (ours)

A CPS-3 security cart holds a 512 KiB boot flash (Fujitsu 29F400) at
`0x0000_0000`, which the cart's SH-2 runs after reset. cabemu needs no file of
it: the boot flash holds a program of our own, assembled by
`crates/cab-sh2/src/sh2_arcade/cps3_bios.rs`. No set lists the cart's
`*.29f400.u2` file. A zip that still holds one is identified by its name, and the
file is never opened.

## What it does

| Address | What is there |
|---|---|
| `0x0000_0000` | SH-2 vector table: power-on and manual reset PC `0x0000_0600`, SP `0x0208_0000` (top of main RAM); every other vector `0x0000_0400` |
| `0x0000_0400` | Stop: a branch to itself. An exception nobody handles ends here |
| `0x0000_0500` | `EMUFORGE CPS3 BOOT` |
| `0x0000_0600` | Boot: read the game's vector table at `0x0600_0000`; if its first word is `0xFFFF_FFFF` (erased flash) go to "no game"; otherwise set `VBR` to `0x0600_0000`, load `R15` from `0x0600_0004` and jump to the address at `0x0600_0000` |
| `0x0000_0800` | No game, when program SIMM 1 is erased: colour 1 white, our font into the SS layer's tiles, "EMUFORGE CPS-3 BOOT" and "NO GAME IN THE PROGRAM SIMMS" into its tilemap, then a branch to itself |
| `0x0000_1000` | Our 8x8 font as SS-layer tiles (4 bpp, 32 bytes each), from `cps3_font.rs` |
| `0x0000_2000` | The "no game" screen's SS tilemap |
| `0x0000_3000` | Our 1-bit font, 256 glyphs of 8 bytes by character code (`cps3_font::font_1bpp`) |
| `0x0000_3800` | Our 8 text colours (BGR555 words) |
| `0x0001_FEB0` | Pointer to the colours (`0x0000_3800`) |
| `0x0001_FEB4` | Pointer to the font (`0x0000_3000`) |
| `0x0001_FECB` | Region code (below) |
| `0x0001_FECC` | Bit 0 set on a cart that needs no CD |
| `0x0001_FEDB` | Region code; 8 on Red Earth's NO CD carts |

The driver stores the image encrypted with the set's keys, as the flash would
hold it. The CPU reads it through the cart's decryption, and the SH-2 DMA path,
which bypasses decryption (MAME's `SH2_DMA_KLUDGE_CB`), sees the stored bytes.

## What it rests on

- The SH-2 reset sequence and instruction encodings: Hitachi's public
  *SH7604 Hardware Manual* and *SH-1/SH-2 Programming Manual*.
- The memory map, the encryption and the SIMM layout: MAME 0.289
  `capcom/cps3.cpp` (BSD-3-Clause), read for what the hardware is.
- The hand-off, from the games' own programs (game data), read with
  `cabemu-dev cps3 words` and `cabemu-dev cps3 disasm`:
  - Program SIMM 1 starts with an SH-2 vector table in every game: power-on PC
    at `+0`, SP at `+4` (Street Fighter III, 2nd Impact, 3rd Strike, JoJo's
    Venture, JoJo's Bizarre Adventure, Red Earth).
  - The entry is the game's own start-up: it saves registers, clears and copies
    its RAM sections, sets up the SH-2's on-chip peripherals, and later loads
    `VBR` itself (3rd Strike at `0x0600_0E36`).
  - Games fill the vector-table entries they do not handle with `0x0000_0400`.

Capcom's boot program was never read or watched: nobody here has a dump of
their own cart. No byte of it is in the repository. At the addresses games read
as data, ours holds values of our own, as an owner decided: what each one means
was found from what the games do with it and show (below).

## What games do at the boundary

`cabemu-dev cps3 watch GAME.zip` runs a game on our boot program, one instruction
at a time, and lists what its own code reads in the boot flash area, any jump
into it, reads of main RAM it never wrote, reads of addresses no hardware
answers, and accesses to the WD33C93 SCSI controller. `--poke ADDR=BYTE`
changes a byte of our image first and `--shots DIR:F1,F2` keeps pictures, which
is how the values below were tried.

- **No jump into the boot flash area** by any game, and no read of RAM it did
  not write first: the games set themselves up from their own entry.
- **`0x0001_FEDB` (byte), region code.** Red Earth reads its low nibble
  (`0x0601_0D4A`, `0x0601_0E1A`, `0x0601_10DC`): its title shows 1 JAPAN (as
  "WAR-ZARD"), 2 ASIA, 3 EURO, 4 USA, 5 HISPANIC, 6 BRAZIL, 7 OCEANIA, 8 ASIA (NCD),
  and with 8 it never selects the CD drive. The three
  Street Fighter III games read it once at start-up with `& 7` into a table of
  their own (3rd Strike: `0x0600_0F42`, table at `0x0613_BF1C`). Ours holds the
  set's region from its name (Japan 1, Asia 2, Europe 3, USA 4, Hispanic 5), or
  the region setting (Japan 1, World 2, Europe 3, USA 4), and 8 on Red Earth's
  NO CD sets, whatever the setting.
- **`0x0001_FECB` (byte), region code.** Both JoJo games use its low nibble:
  their boot screen and warning text follow it, 1 Japan, 2 "South-East Asian
  countries", 3 European countries, 4 United States, 5 Mexico, Central and
  South America (JoJo's Venture, `0x0616_5E42`). The Street Fighter III games
  keep both nibbles (3rd Strike `0x0600_50D8`, `0x0600_5322`). Ours holds the
  same region code, the high nibble 0.
- **`0x0001_FECC` (byte), bit 0: no CD.** With it set, both JoJo games never
  select the CD drive (`0x0600_16FA`; at 0 they scan the SCSI bus), and New
  Generation's boot screen says "ASIA (NCD)". 3rd Strike keeps the bit
  (`0x0600_516C`). Ours sets it on the NO CD sets.
- **`0x0001_FEB0`, `0x0001_FEB4` (32-bit pointers):** both JoJo games read them
  at start-up (`0x0600_30D6`, `0x0600_30E2`). From the first they take 8 words,
  one colour each for 8 palettes of the SS layer (pens 1-15), `0xFFFF` to leave
  one as it is (`0x0616_FB4A`). From the second they take 256 one-bit 8x8
  glyphs, 8 bytes each with the left pixel in bit 7, into the SS layer's tiles
  by character code (`0x0616_F4EA`). Ours points at our own colours and our own
  font.
- **`0x0000_0000..=0x0000_001F` and `0x0000_018C`:** every game reads small
  structures through a pointer that is 0 (for example 3rd Strike at
  `0x0613_7182..0x0613_72AE`, which then follows the word at `0x0000_000C`).
  Those addresses hold our vector table.
- **WD33C93 (`0x0514_0000`):** a CD set's Red Earth sends the CD-ROM drive at
  ID 1 START STOP UNIT at start-up (`0x0600_E996` on); the drive's first answer
  after power on is CHECK CONDITION (UNIT ATTENTION, as SCSI-2 drives report), and
  Red Earth then shows "NO CD-ROM DRIVE": a boot program that has spoken to the
  drive first is what the game expects; the JoJo games scan IDs 0
  to 6 with TEST UNIT READY, INQUIRY and REQUEST SENSE (`0x061C_4982` on, JoJo's
  Bizarre Adventure).

## What is open

- The CD install: on a CD set whose zip holds no SIMM dumps, the program SIMMs
  start erased and ours shows "no game". Installing the game from the CD
  through the WD33C93 is the next part of this program.
- Our screens: "no game" is drawn with our own font (`cps3_font.rs`, capitals,
  digits and marks); the install screen comes with the CD install.
