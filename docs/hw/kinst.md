# Killer Instinct

Rare's Killer Instinct (1994) and Killer Instinct 2 (1996), made by Midway. Driver `kinst`
in `cab-midway` (`crates/cab-midway/src/midway/kinst.rs`), 11 sets: `kinst` and `kinst2`
and a clone for each other boot ROM revision.

The board is followed from audited MAME `mame0289` `src/mame/rare/kinst.cpp`
(BSD-3-Clause). The processor is forge's own `forge-mips3`.

## The hardware

| Part | What it is | How cabemu has it |
|---|---|---|
| CPU | IDT R4600, little-endian, 100 MHz pipeline clock (50 MHz system clock times two) | `forge-mips3`, `Model::R4600` |
| RAM | 512 KiB at `0x0000_0000`, 8 MiB at `0x0800_0000` | byte arrays, little-endian words |
| Boot ROM | 512 KiB EPROM `u98` at `0x1FC0_0000` (the reset vector `0xBFC0_0000`) | each data read holds the CPU for 128 cycles (`RdRdy`), as `kinst.cpp` has it |
| Video | a 320 x 240 framebuffer of BGR555 pixels (red in bits 0..4) read from RAM at `0x30000`, or at `0x58000` when bit 2 of the video control register is set; 640 bytes a line | drawn from RAM once a frame |
| Timing | `50 MHz / 8` pixel clock, 406 clocks a line, 261 lines (58.98 Hz); VBLANK on `Int0` | the frame starts at VBLANK; 6,496 CPU cycles a line |
| Sound | Midway DCS, ADSP-2105 at 10 MHz with 2K of SRAM, 8 sound EPROMs | `DcsBoard` (`Dcs2k`) shared with the T-Unit; commands go in on the rising edge of bit 1 of the sound control register; bit 1 of the volume port reads the DCS input latch empty |
| Disk | a 2.5" IDE hard disk (`kinst/kinst.chd`, `kinst2/kinst2.chd`), interrupt on `Int1`, task file at `0x1000_0100` (a register every 8 bytes; a 32-bit read of the data register moves one 16-bit word), alternate status and device control at `0x1000_0170` | `forge-ata` over the CHD (`forge-disc`), set disk region `ata:0:hdd`, clones use their parent's disk. The boot ROM checks the drive model: as in `kinst.cpp` the IDENTIFY serial number becomes `0000...`, the model blank, and `ST9150AG` is written at word 27 (Killer Instinct) or 11 (Killer Instinct 2) |
| Upgrade kit | Killer Instinct 2 on a Killer Instinct board: a CPLD on the IDE drive/head register returns a counter mixed with two registers | `kinst2uk` |

### Control registers

Killer Instinct has its ports at `0x1000_0080` (P1, video control), `0x88` (P2, sound reset),
`0x90` (volume and sound status, sound control), `0x98` (sound data), `0xA0` (DIP switches)
and `0xB0` (coin counters). Killer Instinct 2 moves them: `0x80` volume and sound control,
`0x88` DIP switches, `0x90` P2 and sound reset, `0x98` P1 and video control, `0xA0` sound data,
`0xB8` coin counters.

### Controls

Two players, a stick and six buttons each: high quick, medium and fierce attack on `BTN1` to
`BTN3`, low quick, medium and fierce on `BTN4` to `BTN6` (punches on the top row of a pad, kicks
on the bottom). Coin and start; the test switch is P1 bit 12, service is P2 bit 13.

### DIP switches

All off is the factory setting (blood high, demo sounds, finishing moves, the warning screen,
red blood, coinage from the switches, USA-1). Free play sets coinage to `USA-Free Play`.

## What is simplified or missing

- The R4600's caches are not modelled. The boot ROM's diagnostic SRAM test runs from the cache
  while it overwrites itself, as MAME notes too.
- EPROM wait cycles are charged on data reads; instruction fetches from the EPROM take none.

## Savestates

| Section | Version | What |
|---|---|---|
| `KINS` | 1 | the board: `MIP3` (the R4600), both RAMs, `MDCS`, the control registers, the upgrade kit's CPLD, the ATA drive (its registers and any sectors the game wrote), `AMIX` |
| `MIP3` | 1 | `forge-mips3`: registers, `HI`/`LO`, the PC and delay slot, COP0 and the TLB, the interrupt pins and timer, the FPU |
