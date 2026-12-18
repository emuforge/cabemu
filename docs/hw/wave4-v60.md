# Wave 4: NEC V60 / V70 and Yamaha YM2608 (OPNA) Arcade Hardware

This document describes the seven arcade hardware families implemented in `cab-v60`
(`crates/cab-v60/src/v60_arcade/`): 68 parent sets and 65 clones (133 sets total),
derived exclusively from audited MAME `mame0289` (`BSD-3-Clause`) sources.

## Driver Summary

| Driver ID | Hardware Family | Main CPU(s) | Sound Hardware | Video Hardware | Sets (Parents + Clones) |
|---|---|---|---|---|---|
| `sega_s32` | Sega System 32 & System Multi 32 | NEC V60 (`uPD70616`) @ 16.10795 MHz | Z80 @ 8.053975 MHz + YM3438 (OPN2C) + Sega 315-5560 MultiPCM (dual on Multi 32) | Sega System 32 VDP (4 scrolling tilemaps + text layer + bitmap/ROZ + zoomed/rotated/alpha sprites + 15-bit RGB palette + mixer/color-blend/shadow/highlight; dual screen on Multi 32) | 63 (24 + 39) |
| `seta_ssv` | Seta / Sammy / Visco SSV | NEC V60 @ 16.000 MHz (+ optional uPD96050 ST-010 math DSP @ 10 MHz) | Ensoniq ES5506 (OTTO) @ 16.000 MHz (4 sample banks, banked on `srmp7`) | Seta ST-0006 multi-sprite & floating row-scroll tilemap processor (2/4-bit palette shadows, 32768 xRGB888, dynamic GFX RAM on `eaglshot`, auxiliary ST-0020 on `gdfs`) | 33 (26 + 7) |
| `jaleco_ms32` | Jaleco MegaSystem 32 | NEC V70 (`uPD70632`) @ 20.000 MHz | Z80 @ 8.000 MHz + Yamaha YMF271 (OPX) @ 16.9344 MHz | 320x224 @ 59.406 Hz, 32768-entry 24-bit RGB palette with brightness, 8x8 TX + 16x16 BG + 16x16 ROZ (simple & per-line super) + zoomed priority sprites + 8 KiB priority mixer RAM | 21 (13 + 8*) |
| `jaleco_bnstars` | Jaleco Vs. Janshi Brandnew Stars | NEC V70 (`uPD70632`) @ 20.000 MHz | Z80 @ 8.000 MHz + Dual Yamaha YMF271 (OPX) @ 16.9344 MHz | Dual MS32 video pipeline (primary screen 0 output: 320x224 @ 59.406 Hz) | 1 (1 + 0) |
| `vsystem_pipedrm` | Video System Pipe Dream / Hatris | Z80 @ 6.000 MHz | Z80 @ 3.579545 MHz + YM2608 (OPNA, Hatris) or YM2610 (OPNB, Pipe Dream) @ 8 MHz | 352x240 @ 60 Hz, dual 64x64 8x4 4bpp GGA tilemaps, 2048 xRGB555 palette, VS8904/VS8905 zoomed sprites (Pipe Dream) | 7 (2 + 5) |
| `vsystem_tail2nos` | Video System Tail to Nose / Super Formula | MC68000 @ 10.000 MHz | Z80 @ 5.000 MHz + Yamaha YM2608 (OPNA) @ 8 MHz | 320x240 @ 60 Hz (`Rotate90`), Konami K051316 PSAC RAM-tile ROZ BG + 16x32 4bpp sprites + 8x8 text overlay | 4 (1 + 3) |
| `snk_mechatt` | SNK Mechanized Attack | MC68000 @ 12.000 MHz | Z80 @ 4.000 MHz + Yamaha YM2608 (OPNA) @ 8 MHz | 256x224 @ 60 Hz, 1024 RGBx444 palette, 8x8 text + dual 16x16 playfields + VBlank double-buffered SNK scaling sprites (64 KiB scale ROM) | 4 (1 + 3) |

*Note: `tp2m32` ("Tetris Plus 2 (MegaSystem 32 Version)") in `jaleco_ms32` is a clone of parent `"tetrisp2"`, which lives in `cab-mid90s` (`jaleco/tetrisp2.cpp`).*

---

## Board-Specific Details

### 1. Sega System 32 & System Multi 32 (`sega_s32`)

- **Source files**: `crates/cab-v60/src/v60_arcade/segas32.rs`, `segas32_video.rs`, `segas32_roms.rs`
- **CPUs & clocks**:
  - Main CPU: NEC V60 (`forge-v60`, `Model::V60`) @ `16.10795 MHz` (`32.2159 MHz / 2`), 24-bit address bus, 5-line priority interrupt controller (`v60_irq_control[0..8]`).
  - Sound CPU: Zilog Z80 (`forge-z80`) @ `8.053975 MHz` (`32.2159 MHz / 4`), 32 KiB banked ROM window, 8 KiB shared RAM (`0x70_0000` on V60 / `0xC000..=0xDFFF` on Z80), YM3438 + MultiPCM IRQ routing.
- **Audio**:
  - Yamaha YM3438 (OPN2C) via `forge-ym2612` (`ChipKind::Ym3438`) @ `8.053975 MHz`.
  - Sega 315-5560 MultiPCM via `forge-multipcm` @ `8.053975 MHz` (28 PCM channels with 16 KiB banked sample ROM addressing). System Multi 32 boards (`harddunk`, `orunners`, `scross`, `titlef`, `as1`) mount dual MultiPCM chips (56 voices total).
- **Video (`segas32_video.rs`)**:
  - `320 x 224` (or `416 x 224` wide mode) @ `60 Hz`, 512 KiB palette/character/tilemap VRAM, 128 KiB sprite RAM, 4 scrolling 4bpp/8bpp tilemap layers (supporting per-scanline rowscroll and rowselect, plus 2-layer ROZ/bitmap affine mode), 4bpp text overlay, zoomed/rotated/shadow/alpha-blended sprites with 5 clip regions, and full priority mixer with RGB color offsets and color-blending/shadow/highlight tables.
  - Multi 32 boards render both independent mixer channels and present Screen 0 as the primary display output.
- **I/O & protection**:
  - Sega 315-5296 I/O chip, 93C46 16-bit serial EEPROM (kept between runs as the board's NVRAM, `nvram` / `load_nvram`; its DO line is read live on port F bit 7 of the chip that drives it, chip 0 on System 32 and chip 1 on Multi 32, since programs clock it bit by bit within a frame), an OKI MSM6253 A/D converter for the analog channels (a write to channel `n`'s address at `0xC00050 + 2n` loads that channel's value into a shift register, and each read returns its top bit on D7 and shifts it left, so a program reads a value in eight reads, MSB first; MAME `msm6253.cpp`), and dual-PCB communication RAM at `0x810000` (`0x818000` reads 0 on the first PCB, 1 on the second). Air Rescue (`arescue`) runs its second PCB (V60, Z80 and YM3438 timers, no picture or sound output) because the first waits for it to answer; F1 Exhaust Note (`f1en`) sees an empty link (all `0xFFFF`) and runs alone.
  - Link board at `0x800000` (`s32comm.cpp`): 2 KiB shared RAM on even bytes, CN at `0x801000` (reads `0xFE | cn`; CN low holds the board in reset and clears FG) and FG at `0x801002` (reads `0xFE | fg`, bit 7 set because the board's own Z80 flag stays low). Rad Rally (`radr`, link program EPR-14084) runs with the ring closed on itself: a master waits `0xE8` VBLANKs, then reports node 1 of 1 online and copies its ready frame (`0x480..0x500`) into the ring buffer (`0x080..0x100`). Other link programs (EPR-15033, EPR-15612) only see the RAM and flags.
  - Per-game ROM protection handlers and pre-decrypted ROM / lookup tables for `ga2`, `spidman`, `arabfgt`, `sonic`, `brival`, `darkedge`, `dbzvrvs`, `f1en`, `f1lap`, `holo`, `jpark`, `radm`, `radr`, `slipstrm`, `svf`, `harddunk`, `orunners`, `scross`, and `titlef`.
- **Modern controls**:
  - Standard 2P/3P/4P arcade pads (`ga2`, `spidman`, `arabfgt`, `harddunk`, `darkedge`, `dbzvrvs`, `brival`, `svf`, `titlef`, `holo`).
  - Driving (`orunners`, `radm`, `radr`, `f1en`, `f1lap`, `scross`, `slipstrm`) on the driving layout (`cab_board::drive`, [using](../using.md#driving-games)): Left Stick X / D-pad = wheel, `R2`/`A` = gas, `L2`/`B` = brake (Stadium Cross: a switch), `R1`/`L1` = Gear Up / Gear Down (`f1en`, `f1lap`, `orunners`) or the Low/High Gear Change lever (`radr`, `slipstrm`, kept in savestates), `X`/`Y` = Light and Wiper (`radm`), Overtake (`f1lap`), DJ/music and the ">>" song button (`orunners`; "<<" is not mapped), Attack and Wheelie (`scross`).
  - Flight stick (`airrescue`): Left Stick / D-pad = pitch/roll, `R2`/`L2` = throttle, `BTN1`/`BTN2` = fire/missile.
  - Light gun (`alien3`, `jpark`): both guns from the shared `cab_drivers::gun` aim on analog channels 0-3 (X `0..=255`, Y `1..=255` down the picture); trigger and, on Alien 3, the second button (secondary weapon).
  - Trackball (`sonic`): Mouse/Pointer delta + Left/Right Stick / D-pad movement, `BTN1` = jump.
- **Savestate**: Tag `b"S320"`, version `3` (version 3 adds the second PCB after the first when the board has one).

### 2. Seta / Sammy / Visco SSV (`seta_ssv`)

- **Source files**: `crates/cab-v60/src/v60_arcade/ssv.rs`, `ssv_roms.rs`
- **CPUs & clocks**:
  - Main CPU: NEC V60 (`forge-v60`, `Model::V60`) @ `16.000 MHz` (`48 MHz / 3`), 24-bit address bus, 8-vector programmable interrupt controller (VBlank, HBlank/raster, UltraX line-0).
  - Optional Math DSP: Seta ST-010 (NEC uPD96050 via `forge-upd7725`, `Model::Upd96050`) @ `10.000 MHz` with 8 KiB shared RAM (`drifto94`, `stmblade`, `twineag2`).
- **Audio**:
  - Ensoniq ES5506 (OTTO) via `forge-es5505` (`Es550x::new_es5506()`, big-endian samples) @ `16.000 MHz` (`31,250 Hz` native stereo over 32 voices), 4 sample ROM banks with per-game ROM mirrors and dynamic bank switching on `srmp7`. The board fetches the samples: 16-bit big-endian words, and for a compressed (`CMPD`) voice the high byte of the word as 8-bit u-law (MAME `sound/es5506.cpp`), which is where the 8-bit sample ROMs loaded with `ROM_LOAD16_BYTE` sit.
- **Video**:
  - Seta ST-0006 multi-sprite and 64-pixel-strip floating row-scroll tilemap processor, 32,768-color `xRGB_888` ST-0004 palette with 2-bit / 4-bit palette-index shadows, CRTC clip window (`twineag2`, `ultrax`), pre-decoded 8bpp `16 x 8` sprites, dynamic 4 MiB GFX RAM (`eaglshot`), and auxiliary ST-0020 zooming sprites + blitter + 16x16 tilemap (`gdfs`).
  - Native per-game screen sizes (`320x224` to `352x240`, vertical `Rotate270` on shmups `twineag2`, `ultrax`, `stmblade`, `cairblad`, `vasara`, `vasara2`).
- **Modern controls**:
  - Standard 2P joystick/buttons, 6-button fighter (`survarts`), driving on the driving layout (`drifto94`: the stick or the D-pad steers, `R2`/`A` = button 2, which accelerates in a race, `L2`/`B` = button 1 brake, `X` = button 3; up and down do nothing), uPD4701A trackball (`eaglshot`: pointer delta + Right Stick), ADC0809 dual light-gun + 93C46 16-bit EEPROM (`gdfs`: both guns from the shared `cab_drivers::gun` aim on channels 0-3, X inverted as `PORT_INVERT`; fire and secondary from the trigger and second button. The EEPROM (gun centres in words 3-6 after a `JUN` mark, settings, scores) is kept between runs as the board's NVRAM. The game draws its own reticle from its calibration, which with a blank EEPROM sits off the aim (centre aim shows it near (219, 90) of 338x240), so the core draws no sight for it), 4-button quiz (`keithlcy`, `ryorioh`), mahjong matrix (`srmp4`, `srmp7`, `hypreact`, `hypreac2`, `janjans1`, `janjans2`, `koikois2`, `jsk`), and uPD7001 serial dial (`sxyreact`, `sxyreac2`).
- **Savestate**: Tag `b"SSV0"`, version `1`.

### 3. Jaleco MegaSystem 32 (`jaleco_ms32`) & Vs. Janshi Brandnew Stars (`jaleco_bnstars`)

- **Source files**: `crates/cab-v60/src/v60_arcade/ms32.rs`, `ms32_roms.rs`
- **CPUs & clocks**:
  - Main CPU: NEC V70 (`forge-v60`, `Model::V70`) @ `20.000 MHz` (`40 MHz / 2`), 32-bit address space, Jaleco MS32 system controller (`sysctrl`) with programmable timer and 4-channel IRQ mask/vector table.
  - Sound CPU: Zilog Z80 (`forge-z80`) @ `8.000 MHz`, NMI on V70 sound latch write, `/INT` from YMF271 timers, two 16 KiB banked ROM windows (`0x8000..=0xBFFF`, `0xC000..=0xFFFF`).
- **Audio**:
  - Yamaha YMF271 (OPX) via `forge-ymf271` @ `16.9344 MHz` (`44,100 Hz` native stereo, 12 groups / 48 FM slots + 12 PCM channels). `bnstars1` runs dual YMF271 chips (`0x3F00..=0x3F0F` and `0x3F20..=0x3F2F`).
- **Video**:
  - `320 x 224` @ `59.406 Hz` (`6 MHz / (384 * 263)`), 32,768-entry 24-bit RGB palette with per-plane RGB brightness multipliers, 8x8 8bpp ASCII text layer, 16x16 8bpp BG layer (standard 64x64 and alternate 256x16 modes), 16x16 8bpp ROZ layer (simple affine with 1:1 fast path and per-line super mode), 256x256 zoomed/priority sprites (VBlank double-buffered), and 8 KiB priority mixer RAM.
  - Pre-decrypted TX and BG ROM caches at init for Jaleco security chips `SS91022-10` (`akiss`, `gratia`, `hayaosi3`, `suchie2`, `tp2m32`), `SS92046-01` (`f1superb`, `gametngk`, `p47aces`), `SS92047-01` (`47pie2`, `bbbxing`, `desertwr`, `tetrisp`), and `SS92048-01` (`wpksoc`).
- **Modern controls**:
  - Standard 2P joystick/buttons, driving on the driving layout (`f1superb`: Left Stick X / D-pad wheel, `R2`/`A` gas, `L2`/`B` brake, `R1`/`L1` the Low/High Shift lever), quiz/mahjong panels (`hayaosi3`, `suchie2`, `akiss`, `bnstars1`).
- **DIP switches**: each family starts with the factory settings MAME's input ports give (`ms32_default_dsw`); where there is a language switch (SW3:1) it is English.
- **Savestates**: `jaleco_ms32` tag `b"MS32"`, version `1`; `jaleco_bnstars` tag `b"BNST"`, version `1`.

### 4. Video System Pipe Dream / Hatris (`vsystem_pipedrm`)

- **Source file**: `crates/cab-v60/src/v60_arcade/pipedrm.rs`
- **CPUs & clocks**:
  - Main CPU: Zilog Z80 (`forge-z80`) @ `6.000 MHz` (`12 MHz / 2`), VBlank IRQ, 8 KiB banked ROM window (`0xA000..=0xBFFF`).
  - Sound CPU: Zilog Z80 (`forge-z80`) @ `3.579545 MHz` (`14.318181 MHz / 4`), YM timer IRQ (+ NMI on Pipe Dream sound latch writes).
- **Audio**:
  - Hatris: Yamaha YM2608 (OPNA) via `forge-ym2608` @ `8.000 MHz` with 128 KiB ADPCM-B ROM (self-contained synthesized rhythm percussion, zero `ym2608.zip`).
  - Pipe Dream: Yamaha YM2610 (OPNB) @ `8.000 MHz` (4 FM + 3 SSG + ADPCM-B via `forge-ym2608` plus 6-channel YM2610 ADPCM-A decoder reading `ymsnd:adpcma`).
- **Video**:
  - `352 x 240` @ `60 Hz`, dual 64x64 8x4 4bpp scrolling GGA tilemaps, 2048-entry `xRGB_555` palette, and VS8904/VS8905 zoomed 16x16 sprites on Pipe Dream (`0xCC00..=0xCFFF`).
- **Savestate**: Tag `b"PDRM"`, version `1`.

### 5. Video System Tail to Nose / Super Formula (`vsystem_tail2nos`)

- **Source file**: `crates/cab-v60/src/v60_arcade/tail2nos.rs`
- **CPUs & clocks**:
  - Main CPU: Motorola 68000 (`forge-m68000`) @ `10.000 MHz` (`20 MHz / 2`), VBlank on IPL 6.
  - Sound CPU: Zilog Z80 (`forge-z80`) @ `5.000 MHz` (`20 MHz / 4`), NMI on sound latch write, `/INT` from YM2608; SSG Port B switches the upper 32 KiB Z80 ROM bank.
- **Audio**:
  - Yamaha YM2608 (OPNA) via `forge-ym2608` @ `8.000 MHz` with 128 KiB ADPCM-B ROM (zero `ym2608.zip`).
- **Video**:
  - `320 x 240` @ `60 Hz` (`Rotate90`, `visarea 0..320, 8..248`), Konami K051316 PSAC RAM-tile ROZ background (`128 KiB` 4bpp tile RAM), 16x32 4bpp sprites, 64x32 8x8 4bpp text overlay, and 2048-entry `xRGB_555` palette.
- **Modern controls**:
  - The driving layout (`cab_board::drive`): the stick or the D-pad steers, `R2`/`A` accelerates and `L2`/`B` brakes (proportional 3-bit pedal ladders on the original board, switches on the standard one).
- **Savestate**: Tag `b"T2NS"`, version `1`.

### 6. SNK Mechanized Attack (`snk_mechatt`)

- **Source file**: `crates/cab-v60/src/v60_arcade/mechatt.rs`
- **CPUs & clocks**:
  - Main CPU: Motorola 68000 (`forge-m68000`) @ `12.000 MHz`, VBlank on IPL 4.
  - Sound CPU: Zilog Z80 (`forge-z80`) @ `4.000 MHz`, NMI on main latch write, `/INT` from YM2608.
- **Audio**:
  - Yamaha YM2608 (OPNA) via `forge-ym2608` @ `8.000 MHz` with 128 KiB ADPCM-B ROM (zero `ym2608.zip`).
- **Video**:
  - `256 x 224` @ `60 Hz` (`visarea 0..256, 16..240`), 1024-entry `RGBx_444` palette, 8x8 text overlay, two 256x32 column-major 16x16 playfields, and VBlank double-buffered SNK scaling sprites driven by the external 64 KiB scale-table ROM.
- **Modern controls**:
  - Light guns: both from the shared `cab_drivers::gun` aim as `0..=255` across and down; `gun_r` adds `0x18` to X and holds X at `0xFF` and Y at `0xEF` (MAME `mechatt.cpp`); fire and grenade from the trigger and second button.
- **Savestate**: Tag `b"MATT"`, version `1`.

---

## Audited MAME `mame0289` Source Attribution

All board logic, memory maps, video pipelines, decryption/protection tables, and ROM manifests in `cab-v60` were written in pure Rust from the following audited MAME `mame0289` (`BSD-3-Clause`) source files:

- **Sega System 32 / Multi 32 (`sega_s32`)**:
  - `src/mame/sega/segas32.cpp` (`BSD-3-Clause`, Aaron Giles)
  - `src/mame/sega/segas32.h` (`BSD-3-Clause`, Aaron Giles)
  - `src/mame/sega/segas32_v.cpp` (`BSD-3-Clause`, Aaron Giles)
  - `src/mame/sega/segas32_m.cpp` (`BSD-3-Clause`, Aaron Giles)
  - `src/mame/sega/315_5296.cpp` (`BSD-3-Clause`, Charles MacDonald / Aaron Giles)
- **Seta / Sammy / Visco SSV (`seta_ssv`)**:
  - `src/mame/seta/ssv.cpp` (`BSD-3-Clause`, Luca Elia)
  - `src/mame/seta/ssv.h` (`BSD-3-Clause`, Luca Elia)
  - `src/mame/seta/ssv_v.cpp` (`BSD-3-Clause`, Luca Elia)
  - `src/mame/seta/st0020.cpp` (`BSD-3-Clause`, Luca Elia / David Haywood)
  - `src/devices/sound/es5506.cpp` (`BSD-3-Clause`, Aaron Giles): compressed sample expansion
- **Jaleco MegaSystem 32 & Brandnew Stars (`jaleco_ms32`, `jaleco_bnstars`)**:
  - `src/mame/jaleco/ms32.cpp` (`BSD-3-Clause`, David Haywood / Paul Priest)
  - `src/mame/jaleco/ms32_v.cpp` (`BSD-3-Clause`, David Haywood / Paul Priest)
  - `src/mame/jaleco/ms32_sprite.cpp` (`BSD-3-Clause`, David Haywood / Paul Priest)
  - `src/mame/jaleco/jaleco_ms32_sysctrl.cpp` (`BSD-3-Clause`, Angelo Salese)
  - `src/mame/jaleco/jalcrpt.cpp` (`BSD-3-Clause`, David Haywood / Nicola Salmoria)
  - `src/mame/jaleco/bnstars.cpp` (`BSD-3-Clause`, David Haywood / Angelo Salese)
- **Video System Pipe Dream / Hatris (`vsystem_pipedrm`)**:
  - `src/mame/vsystem/pipedrm.cpp` (`BSD-3-Clause`, Aaron Giles)
  - `src/mame/vsystem/fromance_v.cpp` (`BSD-3-Clause`, Aaron Giles / Takahiro Nogi)
  - `src/mame/vsystem/vsystem_spr2.cpp` (`BSD-3-Clause`, Nicola Salmoria / David Haywood)
- **Video System Tail to Nose (`vsystem_tail2nos`)**:
  - `src/mame/vsystem/tail2nos.cpp` (`BSD-3-Clause`, Nicola Salmoria)
  - `src/devices/video/k051316.cpp` (`BSD-3-Clause`, Nicola Salmoria / Fabio Priuli)
- **SNK Mechanized Attack (`snk_mechatt`)**:
  - `src/mame/snk/mechatt.cpp` (`BSD-3-Clause`, Bryan McPhail)
  - `src/mame/snk/snk_bbusters_spr.cpp` (`BSD-3-Clause`, Bryan McPhail)
