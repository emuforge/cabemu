# Status

What works today, and what does not. [Roadmap](../ROADMAP.md) says what comes
next. What games do on cabemu belongs in its compatibility database on
emuforge.org, and never here.

## The console

| Subsystem | State | Notes |
|---|---|---|
| ROM loader (`cab-rom`) | done | Split, merged, and non-merged `.zip` loader over `forge-zip`, CRC-32-first across `[self, parent, bios]` + filename fallback, optional PLD/BIOS skipping, canonical 40-hex parent ID |
| Scheduler, video, audio (`cab-sched`) | done | Event-driven catch-up scheduler, priority blitter, 0/90/180/270 + TATE transform, stereo mixer and zero-cost-when-off low-pass filter |
| Core (`cabemu-core`) | done | Stepped core, 15 flat settings, 4-player 6-button + pointer/analog inputs, DIP switches, NVRAM/EEPROM + high-score hooks, versioned `forge-state` savestates |
| Space Invaders (`mw8080bw`) | done | Intel 8080, MB14241 shifter, cellophane color overlay, RST 1/2 interrupts, discrete SFX ([doc](hw/space-invaders.md)) |
| Pac-Man / Ms. Pac-Man (`pacman`) | done | Z80, tilemap + 8 sprites + color PROMs, 3-voice Namco WSG, Ms. Pac-Man aux ROM banking ([doc](hw/pacman.md)) |
| Galaxian / Galaga (`galaxian`, `galaga`) | done | Single-Z80 Galaxian and triple-Z80 Galaga, LFSR starfields, Namco WSG, built-in Namco 06xx/51xx/54xx HLE ([doc](hw/galaxian-galaga.md)) |
| Frogger / Scramble (`frogger`, `scramble`) | done | Dual-Z80 Konami hardware, AY-3-8910 PSG sound, 8255 PPIs, Frogger bit/address descrambling ([doc](hw/frogger-scramble.md)) |
| Donkey Kong (`dkong`) | done | Z80 + I8035 sound MCU, 8257 DMA sprites, color PROMs, DAC + discrete SFX ([doc](hw/donkey-kong.md)) |
| Centipede (`centiped`) | done | 6502 + POKEY + ER2055 EAROM NVRAM, joystick + optical trackball input ([doc](hw/centipede.md)) |
| Williams 1st-Gen (`williams`) | done | 6809 + 6821 PIAs + SC1 blitter + CMOS NVRAM + M6808/MC1408 DAC sound board ([doc](hw/williams.md)) |
| Capcom CPS-1 / CPS-1.5 (`cps1`) | done | 68000 + Z80 + YM2151 + OKI6295, CPS-A/B layers & priority masks, Kabuki decryption, built-in QSound HLE, 93C46/M48T35 ([doc](hw/cps1.md)) |
| SNK Neo Geo MVS (`neogeo`) | done | 68000 + Z80 + YM2610 + LSPC2, built-in `forge-ng-bios`, backup SRAM, RTC, and audited `CMC42`/`CMC50`/`SMA`/`PCM2`/`PVC` ciphers ([doc](hw/neogeo-mvs.md)) |
| Capcom CPS-2 (`cps2`) | done | 68000 split Program/Data Space Feistel decryption (`.key`), Z80 + `forge-qsound` HLE (no `qsound.zip`), CPS-B-21 scanline raster renderer, 93C46 EEPROM ([doc](hw/cps2.md)) |
| Capcom Pre-CPS & Mitchell (`mitchell`, `lwings`, `gng`, `sidearms`, `1943`, `commando`, `gunsmoke`, `blktiger`, `1942`, `srumbler`, `vulgus`, `exedexes`, `sonson`, `higemaru`, `egghunt`, `supduck`, `tigeroad`, `lastduel`, `bionicc`, `sf`, `cps1bl_5205`, `fcrash`, `cps1_extra`, `kenseim`) | done | 24 Z80/6809/68000 pre-CPS, Mitchell, and CPS-1 bootleg/extra boards with Kabuki, i8751/MC68705 MCUs, AY-3-8910, YM2203, YM2151, YM2413, OKI6295, and MSM5205 audio ([doc](hw/capcom-precps.md)) |
| Sega System 16A/B, 18, 24 & Super Scalers (`sega_s16a`, `sega_s16b`, `sega_s18`, `sega_s24`, `sega_hangon`, `sega_outrun`, `sega_xboard`, `sega_yboard`) | done | 68000/dual/triple-68000 + Z80, FD1089/FD1094 decryption, i8751 MCU, `segaic16`/`segaic24`, clean-room `315-5313` VDP, YM2151/YM3438, SegaPCM, RF5C68, uPD7759 ([doc](hw/sega-system16.md)) |
| Sega System 1/2, C/C2 & E (`sega_sys1`, `sega_c2`, `sega_syse`) | done | Z80 encryption tables, MC-8123, clean-room `315-5313` and dual `315-5124` VDPs, SN76489, YM3438, uPD7759, EPM5032 protection ([doc](hw/sega-system1-c2.md)) |
| Taito 68000 Systems (`taito_f2`, `taito_b`, `taito_z`, `taito_asuka`, `taito_rastan`, `taito_x`, `taito_h`, `taito_rbisland`, `taito_opwolf`, `taito_othunder`, `taito_volfied`, `taito_darius`, `taito_ninjaw`, `taito_warriorb`) | done | Single/dual 68000 + Z80/Z180, `TC0100SCN`/`TC0480SCP`/`TC0180VCU`/`TC0150ROD`, built-in C-Chip HLE (no `cchip.zip`), triple-screen Darius/Ninja Warriors, YM2610/YM2203/YM2151/OKI6295 ([doc](hw/taito-68k.md)) |
| Taito Classic Z80 & 6809 (`taito_l`, `tnzs`, `taitosj`, `arkanoid`, `bublbobl`, `qix`, `taito_roundup`, `tsamurai`, `superqix`, `lkage`) | done | Z80/6809/6802 boards with authentic MC68705/MC6801U4/i8751/i8742 MCUs, SETA X1-001, YM2203/YM3526/AY-3-8910, Vaus spinner and analog controls ([doc](hw/taito-z80.md)) |
| Wave 3-5 board families (Konami 90s, Cave, Toaplan, Irem, Psikyo, CPS-3, Midway, Namco System 1/2) | planned | See [Roadmap](../ROADMAP.md) |

## The app

| Target | State | Notes |
|---|---|---|
| Standalone (`apps/cabemu`) | done | `forge-app` desktop/Android wrapper, 15 flat settings, 4-player 6-button + analog + pointer controls, `CompanionFiles` split-set bridge |
| Dual-export core (`apps/cabemu-libretro`) | done | Exports both `retro_*` and `emuforge_*` (`forge-c` v0.2) with embedded controller SVG, layout TOML, PNG icon, and `identify` |
| WebAssembly (`apps/cabemu-wasm`) | done | Zero-import `wasm32-unknown-unknown` core via `forge-wasm` |
| Developer CLI (`apps/cabemu-dev`) | done | `drivers`, `catalog`, `identify`, `run`, `verify`, `core`, `reload`, and `--features firmware` (`firmware-id` / `--firmware`) |
| Compatibility lab (`apps/cabemu-lab`) | done | `forge-sweep` runner with Wave 1 and Wave 2 parent sets in `games.tsv` |
| Logo and controller artwork | done | `assets/logo/cabemu-{text,icon,mark}.svg`, `packaging/linux/cabemu.{png,desktop}`, and `assets/controller/cabemu-{controller.svg,layout.toml}` |

## Commandments not kept yet

[What every core has to have](https://github.com/emuforge/harness/blob/main/guides/commandments.md),
and what is missing here. Take a row out when a test shows that it is kept.

| | Missing |
|---|---|
| 1 | Wave 3-5 2D arcade board families are not implemented yet |
| 8 | Initial published compatibility sweep batch in `cabemu-compatibility` and registration in `emuforge/frontend` |
| 9 | Dedicated optimization pass and `docs/performance.md` baseline |

## Known gaps and guesses

- Analog/discrete sound circuits on Space Invaders, Galaxian, and Donkey Kong
  use analytical behavioral synthesis rather than full SPICE/netlist circuit
  simulation (documented in each board's `docs/hw/` page).
- Built-in HLE replacements for Namco 06xx/51xx/54xx (`galaga`), Capcom
  QSound DL-1425 (`cps1`, `cps2`), and Taito C-Chip (`taito_f2`, `taito_asuka`,
  `taito_x`, `taito_rbisland`, `taito_opwolf`, `taito_volfied`) cover gameplay
  audio and I/O without external MCU/DSP ROMs; minor filter and envelope
  differences versus original masked ROMs are noted in
  [galaxian-galaga.md](hw/galaxian-galaga.md), [cps1.md](hw/cps1.md),
  [cps2.md](hw/cps2.md), and [taito-68k.md](hw/taito-68k.md).
- On Neo Geo MVS, `forge-ng-bios` provides clean-room MVS BIOS/SFIX/SM1
  routines; see [neogeo-mvs.md](hw/neogeo-mvs.md) for current BIOS coverage and
  remaining edge cases.
