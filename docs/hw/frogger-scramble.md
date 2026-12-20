# Frogger (`frogger`) and Scramble (`scramble`) Hardware

Konami's 1981 Scramble and Frogger arcade boards build directly on Namco's Galaxian video architecture, replacing the discrete analog audio board with a dedicated Z80 sound CPU, one or two General Instrument AY-3-8910 PSGs, and a pair of Intel 8255 Programmable Peripheral Interfaces (PPIs).

## System Overview

| Subsystem | Specification |
|---|---|
| Driver IDs | `frogger`, `scramble` |
| Main CPU | Zilog Z80 (`forge-z80`) at `3.072 MHz` (`18.432 MHz / 6`), VBLANK `/NMI` |
| Sound CPU | Zilog Z80 (`forge-z80`) at `1.789772 MHz` (`14.318181 MHz / 8`), `/INT` from PPI1 PB3 falling edge |
| Frame Timing | `384 x 264` at `6.144 MHz` (`~60.606061 Hz`, `50,688` main cycles and `29,531` sound cycles/frame) |
| I/O Bridge | 2x Intel 8255 PPI (`PPI0` = player/DIP inputs, `PPI1` = sound latch, sound IRQ/mute, Scramble protection) |
| Audio | `frogger`: 1x AY-3-8910 (`forge-ym2149`); `scramble`: 2x AY-3-8910 at `1.789772 MHz` |
| Display | `256 x 224` native (`Orientation::Rotate90`), 32x32 column-scrolled tilemap, 8 16x16 sprites, 32-byte color PROM |

## Scramble Memory Map (`theend_map`)

### Main Z80

- `0x0000` - `0x3FFF`: Program ROM (16 KB)
- `0x4000` - `0x47FF`: Work RAM (2 KB)
- `0x4800` - `0x4FFF`: 1 KB Video RAM (mirrored)
- `0x5000` - `0x57FF`: 256-byte Object RAM (column scroll/color, 8 sprites, 8 bullets)
- `0x6800` - `0x6FFF` (W): `0x6801` = NMI enable, `0x6802` = coin counter, `0x6803` = blue sky background enable (`RGB(0, 0, 0x56)`), `0x6804` = starfield enable, `0x6806`/`0x6807` = flip X/Y
- `0x7000` - `0x77FF` (R): Watchdog reset
- `0x8000` - `0xFFFF`: 8255 PPI bank (`address & 0x0100` selects `PPI0`, `address & 0x0200` selects `PPI1`, `address & 3` selects port A/B/C/control)

### Sound Z80 (2x AY-3-8910)

- `0x0000` - `0x1FFF`: Sound ROM (8 KB)
- `(address & 0x9000) == 0x8000`: 1 KB Sound RAM (`0x8000` - `0x83FF` mirrored with mask `0x6C00`)
- `0x9000` - `0x9FFF` (W): Analog RC filter control switches
- I/O ports: `port & 0x10` = AY1 address, `port & 0x20` = AY1 data R/W, `port & 0x40` = AY0 address, `port & 0x80` = AY0 data R/W

### Scramble Video, Stars, and Protection

Scramble renders 2-pixel-wide yellow shells (`scramble_draw_bullet`), a switchable solid blue sky background behind the tilemap, and a blinking 17-bit LFSR starfield clocked by a 555 timer cycling 4 blink masks (`0x04`, `0x08`, `0x10`, `0x20`). A protection PAL on `PPI1` Port C receives nibble sequences (`op = 0x6, 0x9, 0xA, 0xB, 0xF`) and exposes its upper nibble on `PPI1` Port C reads plus its MSB on `PPI0` `IN2` bits 5 and 7.

## Frogger Memory Map and Hardware Quirks

Konami rearranged the main CPU address lines and swapped data lines on Frogger's PCB as a basic copy-protection measure:

### Main Z80 (`frogger_map`)

- `0x0000` - `0x3FFF`: Program ROM
- `0x8000` - `0x87FF`: Work RAM (2 KB)
- `0x8800` - `0x8FFF` (R): Watchdog reset
- `0xA800` - `0xAFFF`: 1 KB Video RAM (mirrored)
- `0xB000` - `0xB7FF`: 256-byte Object RAM
- `0xB800` - `0xBFFF` (W): `0xB808` = NMI enable, `0xB80C` = flip Y, `0xB810` = flip X, `0xB818`/`0xB81C` = coin counters
- `0xC000` - `0xFFFF`: 8255 PPI bank (`address & 0x1000` selects `PPI1`, `address & 0x2000` selects `PPI0`, `(address >> 1) & 3` selects register)

### Sound Z80 (1x AY-3-8910)

- Address space is 15-bit (`address & 0x7FFF`): `0x0000` - `0x1FFF` Sound ROM, `0x4000` - `0x5FFF` 1 KB Sound RAM (mirrored), `0x6000` - `0x6FFF` filter control.
- I/O ports: `port & 0x40` = AY0 data R/W, `port & 0x80` = AY0 address write.

### Frogger Descrambling and Video Quirks

1. **ROM Data-Line Swaps**: On standard Konami Frogger PCBs, data lines `D0` and `D1` are swapped on the first 2 KB of Sound ROM (`0x0000` - `0x07FF`) and on the second 2 KB of Graphics ROM (`0x0800` - `0x0FFF`).
2. **Nibble-Swapped Scroll and Sprite Y (`m_frogger_adjust`)**: The hardware swaps the upper and lower nibbles (`val.rotate_right(4)`) of column scroll values (`objram[col * 2]`) and sprite Y coordinates (`objram[0x40 + spr * 4]`) before entering the vertical adder.
3. **3-Bit Color Rotation**: Color attributes are rotated right by one bit (`((c >> 1) & 3) | ((c << 2) & 4)`).
4. **River Background Split**: Hardware fills the upper half of the portrait playfield (`x < 128` in unrotated coordinates) with dark blue water (`RGB(0, 0, 0x47)`) and the lower road half with black, with bullets and stars omitted.
5. **PCB Variants**: Sega's `froggers` and `froggrs` boards run on the `theend_map` main memory layout with 1x AY-3-8910 audio and no nibble-swap (`froggrs` keeps the graphics D0/D1 swap); `frogf` relocates VRAM/OBJRAM to `0x8800`/`0x9000` and shifts PPI registers to `(address >> 3) & 3`; `froggert` runs on the Turtles PCB layout with 2x AY-3-8910 audio.

## Konami Hardware Sound Filters

Each output of the AY-3-8910s goes through 1 kilohm to two capacitors, 0.22 and 0.047 microfarads, and through 5 kilohms to the amplifier that adds them up (`KonamiAmp`). The sound CPU switches the capacitors by the address of a write at `0x9000` - `0x9FFF` (Frogger `0x6000` - `0x6FFF`): bits 6 to 11 are two for each output of the first chip and bits 0 to 5 those of the second. The relatives in `galaxian_ext` that have the same board have them too.

## Konami Hardware Sound Timer

Both Scramble and Frogger time music and effects by polling AY-3-8910 #0 Port B (while reading the Main CPU command latch on Port A). A cascade of LS393, LS93, and LS90 counters divides the `14.318181 MHz` sound crystal by `40,960` (`8` master clocks per Sound Z80 T-state), presenting counter bits 11, 13, 14, and the final divide-by-2 output on Port B bits 4 - 7. On Frogger PCBs, Port B bits 3 and 5 are wired swapped relative to Scramble.
