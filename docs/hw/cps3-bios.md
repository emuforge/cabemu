# CPS-3 boot program (ours)

A CPS-3 security cart holds a 512 KiB boot flash (Fujitsu 29F400) at
`0x0000_0000`, which the cart's SH-2 runs after reset. cabemu needs no file of
it: the boot flash holds a program of our own, assembled by
`crates/cab-sh2/src/sh2_arcade/cps3_bios.rs`. No set lists the cart's
`*.29f400.u2` file. A zip that still holds one is identified by its name, and the
file is never opened.

## What it does

At power on:

1. On a CD cart (bit 0 of `0x0001_FECC` clear) it resets the WD33C93A (own ID 7)
   and asks the CD-ROM drive at SCSI ID 1 TEST UNIT READY, with REQUEST SENSE after
   each CHECK CONDITION, at most four times. A drive's first answer after power on is
   UNIT ATTENTION; Red Earth's own START STOP UNIT takes that for a missing drive, so
   the boot program has to have spoken to the drive first.
2. If program SIMM 1 is erased and the drive is ready, it installs the game from the
   CD (below), with its own screen up.
3. If SIMM 1 still holds no game, it shows its "no game" screen and waits.
4. Otherwise it sets `VBR` to `0x0600_0000`, loads `R15` from `0x0600_0004` and jumps
   to the address at `0x0600_0000`, as a power-on reset of the game would.

| Address | What is there |
|---|---|
| `0x0000_0000` | SH-2 vector table: power-on and manual reset PC `0x0000_0600`, SP `0x0208_0000` (top of main RAM); every other vector `0x0000_0400` |
| `0x0000_0400` | Stop: a branch to itself. An exception nobody handles ends here |
| `0x0000_0500` | `EMUFORGE CPS3 BOOT` |
| `0x0000_0600` | The code (`cps3_bios.rs`: `emit_boot`, `emit_screen`, `emit_sbic`, `emit_install`) |
| `0x0000_8000` | Our 8x8 font as SS-layer tiles (4 bpp, 32 bytes each), from `cps3_font.rs` |
| `0x0000_9000`, `0x0000_A000` | The SS tilemaps of the "no game" and install screens |
| `0x0000_B000` | Our SCSI command blocks: TEST UNIT READY, REQUEST SENSE |
| `0x0000_C000` | Our 1-bit font, 256 glyphs of 8 bytes by character code (`cps3_font::font_1bpp`) |
| `0x0000_C800` | Our 8 text colours (BGR555 words) |
| `0x0001_FEB0` | Pointer to the colours (`0x0000_C800`) |
| `0x0001_FEB4` | Pointer to the font (`0x0000_C000`) |
| `0x0001_FECB` | Region code (below) |
| `0x0001_FECC` | Bit 0 set on a cart that needs no CD |
| `0x0001_FEDB` | Region code; 8 on Red Earth's NO CD carts |

While it runs, ours uses main RAM `0x0204_0000..=0x0206_1FFF` (CD data, a directory
sector, a command block) and the stack below `0x0208_0000`; the game clears and sets
up its own RAM after the hand-off.

The driver stores the image encrypted with the set's keys, as the flash would
hold it. The CPU reads it through the cart's decryption, and the SH-2 DMA path,
which bypasses decryption (MAME's `SH2_DMA_KLUDGE_CB`), sees the stored bytes.

### The install

A CD holds the SIMMs' contents as ISO 9660 files in its root directory, named for
the SIMM (`cabemu-dev cps3 cd DISC.chd` lists them):

| File | SIMM | Layout |
|---|---|---|
| `10`, `20` | program SIMMs 1 and 2 (8 MiB each) | the four chips byte by byte, as the CPU's 32-bit word sees them |
| `30`, `40`, `50`, `60` | SIMMs 3 to 6, chips 0-1 then 2-3 | each pair byte by byte, 4 MiB a pair |
| `31`, `41`, `61` | SIMMs 3, 4, 6, chips 4-5 then 6-7 | the same |

Files `90` to `93` are not SIMM contents, and ours leaves them. Ours reads the
primary volume descriptor (sector 16) for the root directory, then each SIMM file
128 KiB at a time with READ(10) through Select-And-Transfer and the polled Data
register, and programs the flash with the MBM29F016A's commands: program SIMMs as
32-bit words at `0x0600_0000`/`0x0680_0000`, SIMMs 3 to 6 as 16-bit halfwords
through the `0x0420_0000` window, its bank (`(SIMM - 3) * 8 + half * 4 + offset / 2 MiB`)
set at `0x040C_0088`. The layout was found by comparing the CD files with the SIMM
dumps in `jojo.zip` and `redearth.zip`; `cabemu-dev cps3 install SET.zip` erases a
set's SIMMs, lets ours install from the CD, and compares the result with the dumps.
On jojo (cap-jjk-3), jojor1 (cap-jjk-2), jojor2 (cap-jjk000), redearth (cap-wzd-5)
and redearthr1 (cap-wzd-3) every byte of the program and graphics SIMMs matches;
the install takes about 1,500 to 1,700 frames (25 to 29 seconds of the board's time).

The SIMMs are not kept between power-ons: a CD set whose zip holds no SIMM dumps is
installed again at each start.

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

- The SIMMs are installed again at each power-on of a CD set without SIMM dumps
  (25 to 29 seconds of the board's time): keeping 80 MiB of flash between runs is
  not done.
- The bootleg `cps3boot` CDs hold a menu of several games; their layout has not been
  looked at, and ours installs only files named for a SIMM.
- Our screens use our own font (`cps3_font.rs`: capitals, digits and marks).
