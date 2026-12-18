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
their own cart. No byte of it is in the repository. Our image has none of its
values at addresses games read as data (below); those are left for an owner to
decide, one address at a time.

## What games do at the boundary

`cabemu-dev cps3 watch GAME.zip` runs a game on our boot program, one instruction
at a time, and lists what its own code reads in the boot flash area, any jump
into it, reads of main RAM it never wrote, reads of addresses no hardware
answers, and accesses to the WD33C93 SCSI controller.

Seen so far (1,500 frames with coin, start and play):

- **No jump into the boot flash area** by any game, and no read of RAM it did
  not write first: the games set themselves up from their own entry.
- **`0x0001_FEDB` (byte):** 3rd Strike, 2nd Impact and New Generation read it
  once at start-up and use `& 7` as an index into a table of their own (3rd
  Strike: `0x0600_0F42`, table at `0x0613_BF1C`). Red Earth reads its low
  nibble as a region (`1..8`) and its high nibble as a second setting
  (`0x0601_0D4A`, `0x0601_0D5C`, `0x0601_0E1A`, `0x0601_10DC`). Public
  documentation says the cart's flash holds the game's region and its CD / NO CD
  flag in two bytes. Ours holds `0x00` there; Red Earth then shows its Japanese
  title.
- **`0x0001_FECB` (byte):** 3rd Strike (`0x0600_50D8`, `0x0600_5322`), 2nd
  Impact, New Generation and both JoJo games (JoJo's Venture at `0x0616_5E42`) use
  both nibbles.
- **`0x0001_FECC` (byte):** 3rd Strike (`0x0600_516C`) keeps bit 0; both JoJo
  games test bits 0 and 1 (JoJo's Venture at `0x0600_16FA`, `0x0616_5318`).
- **`0x0001_FEB0`, `0x0001_FEB4` (32-bit):** JoJo's Venture and JoJo's Bizarre
  Adventure read two pointers here (`0x0600_30D6`, `0x0600_30E2`) and pass them
  to their own routines. The first is the source of a 1 bpp font that the game
  expands into the SS text layer (`0x0616_F6D0`): with ours (`0`), it reads
  `0x0000_0000..=0x0000_07FF`, and its boot text is garbled.
- **`0x0000_0000..=0x0000_001F` and `0x0000_018C`:** every game reads small
  structures through a pointer that is 0 (for example 3rd Strike at
  `0x0613_7182..0x0613_72AE`, which then follows the word at `0x0000_000C`).
  Those addresses hold our vector table.
- **WD33C93 (`0x0514_0000`):** Red Earth's own program sends the CD-ROM drive at
  ID 1 START STOP UNIT at start-up (`0x0600_E996` on); while the drive answers
  NOT READY (no disc), it tries five times and stops at "NO CD-ROM DRIVE". Both
  JoJo games scan IDs 0 to 6 with TEST UNIT READY, INQUIRY and REQUEST SENSE
  (`0x061C_4982` on, JoJo's Bizarre Adventure) and go on to play whatever
  they find. All of this is with `0x0001_FEDB` and `0x0001_FECC` at 0 (open
  below).

## What is open

- The bytes above that games read as data are an owner's decision per address.
  Until then the region of every set is whatever `0x00` means to the game, and
  `DriverConfig::region` has no effect on CPS-3.
- The CD install: on a CD set whose zip holds no SIMM dumps, the program SIMMs
  start erased and ours waits at "no game". Installing the game from the CD
  through the WD33C93 is the next part of this program.
- Our screens: "no game" is drawn with our own font (`cps3_font.rs`, capitals,
  digits and `- . : / %`); the install screen comes with the CD install.
