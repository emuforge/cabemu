# Status

What works today, and what does not. [Roadmap](../ROADMAP.md) says what comes
next. What games do on cabemu belongs in its compatibility database on
emuforge.org, and never here.

## The console

| Subsystem | State | Notes |
|---|---|---|
| ROM loader (`cab-rom`) | done | Sets ranked by the CRC-32 and size of their ROMs, split, merged and non-merged archives in any mix, each ROM found in any archive of the folder, other dumps used with a warning, optional PLD/BIOS skipping, canonical 40-hex parent ID |
| Scheduler, video, audio (`cab-sched`) | done | Event-driven catch-up scheduler, priority blitter, 0/90/180/270 + TATE transform, stereo mixer and zero-cost-when-off low-pass filter |
| Core (`cabemu-core`) | done | Stepped core, 22 flat settings, 4-player 6-button + pointer/analog inputs, DIP switches, NVRAM/EEPROM + high-score hooks, versioned `forge-state` savestates |
| Space Invaders (`mw8080bw`) | done | Intel 8080, MB14241 shifter, cellophane color overlay, RST 1/2 interrupts, discrete SFX ([doc](hw/space-invaders.md)) |
| Pac-Man / Ms. Pac-Man (`pacman`) | done | Z80, tilemap + 8 sprites + color PROMs, 3-voice Namco WSG, Ms. Pac-Man aux ROM banking ([doc](hw/pacman.md)) |
| Galaxian / Galaga (`galaxian`, `galaga`) | done | Single-Z80 Galaxian and triple-Z80 Galaga, LFSR starfields, Namco WSG, built-in Namco 06xx/51xx/54xx HLE ([doc](hw/galaxian-galaga.md)) |
| Frogger / Scramble (`frogger`, `scramble`) | done | Dual-Z80 Konami hardware, AY-3-8910 PSG sound, 8255 PPIs, Frogger bit/address descrambling ([doc](hw/frogger-scramble.md)) |
| Donkey Kong (`dkong`) | done | Z80 + I8035 sound MCU, 8257 DMA sprites, color PROMs, DAC + discrete SFX ([doc](hw/donkey-kong.md)) |
| Centipede (`centiped`) | done | 6502 + POKEY + ER2055 EAROM NVRAM, joystick + optical trackball input, run to the cycle of each access; Millipede, Warlords and Maze Invaders share the timing ([doc](hw/centipede.md)) |
| Williams 1st-Gen (`williams`) | done | 6809 + 6821 PIAs + SC1 blitter + CMOS NVRAM + M6808/MC1408 DAC sound board ([doc](hw/williams.md)) |
| Capcom CPS-1 / CPS-1.5 (`cps1`) | done | 68000 + Z80 + YM2151 + OKI6295, CPS-A/B layers & priority masks, Kabuki decryption, built-in QSound HLE, 93C46/M48T35 ([doc](hw/cps1.md)) |
| SNK Neo Geo MVS (`neogeo`) | done | 68000 + Z80 + YM2610 + LSPC2, built-in `forge-ng-bios`, backup SRAM, RTC, and audited `CMC42`/`CMC50`/`SMA`/`PCM2`/`PVC` ciphers ([doc](hw/neogeo-mvs.md)) |
| Capcom CPS-2 (`cps2`) | done | 68000 split Program/Data Space Feistel decryption (`.key`), Z80 + `forge-qsound` HLE (no `qsound.zip`), CPS-B-21 scanline raster renderer, 93C46 EEPROM ([doc](hw/cps2.md)) |
| Capcom Pre-CPS & Mitchell (`mitchell`, `lwings`, `gng`, `sidearms`, `1943`, `commando`, `gunsmoke`, `blktiger`, `1942`, `srumbler`, `vulgus`, `exedexes`, `sonson`, `higemaru`, `egghunt`, `supduck`, `tigeroad`, `lastduel`, `bionicc`, `sf`, `cps1bl_5205`, `fcrash`, `cps1_extra`, `kenseim`) | done | 24 Z80/6809/68000 pre-CPS, Mitchell, and CPS-1 bootleg/extra boards with Kabuki, i8751/MC68705 MCUs, AY-3-8910, YM2203, YM2151, YM2413, OKI6295, and MSM5205 audio ([doc](hw/capcom-precps.md)) |
| Sega System 16A/B, 18, 24 & Super Scalers (`sega_s16a`, `sega_s16b`, `sega_s18`, `sega_s24`, `sega_hangon`, `sega_outrun`, `sega_xboard`, `sega_yboard`) | done | 68000/dual/triple-68000 + Z80, FD1089/FD1094 decryption, i8751 MCU, `segaic16`/`segaic24`, clean-room `315-5313` VDP, YM2151/YM3438, SegaPCM, RF5C68, uPD7759 ([doc](hw/sega-system16.md)) |
| Sega System 1/2, C/C2 & E (`sega_sys1`, `sega_c2`, `sega_syse`) | done | Z80 encryption tables, MC-8123, clean-room `315-5313` and dual `315-5124` VDPs, SN76489, YM3438, uPD7759, EPM5032 protection ([doc](hw/sega-system1-c2.md)) |
| Taito 68000 Systems (`taito_f2`, `taito_b`, `taito_z`, `taito_asuka`, `taito_rastan`, `taito_x`, `taito_h`, `taito_rbisland`, `taito_opwolf`, `taito_othunder`, `taito_volfied`, `taito_darius`, `taito_ninjaw`, `taito_warriorb`) | done | Single/dual 68000 + Z80/Z180, `TC0100SCN`/`TC0480SCP`/`TC0180VCU`/`TC0150ROD`, built-in C-Chip HLE (no `cchip.zip`), triple-screen Darius/Ninja Warriors, YM2610/YM2203/YM2151/OKI6295 ([doc](hw/taito-68k.md)) |
| Taito Classic Z80 & 6809 (`taito_l`, `tnzs`, `taitosj`, `arkanoid`, `bublbobl`, `qix`, `taito_roundup`, `tsamurai`, `superqix`, `lkage`) | done | Z80/6809/6802 boards with authentic MC68705/MC6801U4/i8751/i8742 MCUs, SETA X1-001, YM2203/YM3526/AY-3-8910, Vaus spinner and analog controls ([doc](hw/taito-z80.md)) |
| Cave 68k, Kaneko 16, Toaplan 1/Raizing, Video System, Dooyong & Alpha68k (`cave68k`, `atlus_*`, `kaneko16`, `snowbros`, `expro02`, `toaplan1`, `raizing`, `batrider`, `slapfght`, `twincobr`, `vsystem_*`, `dooyong_*`, `alpha68k*` - 38 drivers) | done | 68000/Z80/HD647180/TMS32010 + dumped MCS-51/i8748 MCUs, NEC 038/013, VIEW2/CALC3/Toybox, BCU/FCU/GP9001, YMZ280B/OKI6295/YM2151/YM2203/YM3812, rotary gamepad support ([doc](hw/cave-toaplan-kaneko.md)) |
| Namco System 1/86, Namco Classics & SNK Pre-NeoGeo (`namcos1`, `namcos86`, `mappy`, `rallyx`, `gaplus`, `pacland`, `skykid`, `baraduke`, `warpwarp`, `snk`, `snk68`, `bbusters`, `prehisle`, `lasso` - 14 drivers) | done | Multi-6809E/Z80/8080/6502/68000 + real HD63701V0 MCU, CUS116/117/123/42/43, YM2151/YM2610/YM3812/uPD7759/CUS30 WSG, rotary sticks and lightgun ADC ([doc](hw/namco-snk-classics.md)) |
| Expanded Golden Age, Bally MCR/Astrocade, Nintendo, Phoenix & Sega Classic (`galaxian_ext`, `scramble_ext`, `scobra_ext`, `fastfred`, `pacman_ext`, `pengo`, `jrpacman`, `williams_ext`, `digdug`, `xevious`, `bosco`, `galaga_ext`, `mw8080bw_ext`, `centiped_ext`, `bally_mcr`, `bally_mcr68`, `bally_astrocde`, `dkong_ext`, `mario`, `popeye`, `spacefb`, `phoenix`, `naughtyb`, `cclimber`, `vicdual`, `zaxxon`, `turbo` - 27 drivers) | done | Wave 1 family completers + Bally MCR/68k/Astrocade (SSIO, S11BG, clean-room Votrax SC-01), Nintendo DK Jr./DK3 (dual RP2A03)/Mario/Popeye/Space Firebird, Phoenix/Naughty Boy/Crazy Climber, and Sega Vic Dual/Zaxxon/Turbo ([doc](hw/golden-age-expanded.md)) |
| IGS PGM, IGS011, Lord of Gun & IQ-Block (`pgm`, `igs011`, `lordgun`, `iqblock` - 4 drivers) | done | 68000 + Z80 + ARM7TDMI (`IGS027A`) + ICS2115 WaveFront + IGS023 zoomed RLE video + built-in `forge-pgm-bios`, IGS011 8-layer blitter, Lord of Gun light guns, IQ-Block Z80 ([doc](hw/igs-pgm.md)) |
| Konami 8/16-Bit, Bubble System, K052109 & K056832 (`timeplt`..`mogura`, `contra`..`wecleman`, `konami_tmnt`..`konami_spy`, `konami_moo`..`konami_bishi` - 68 drivers) | done | Z80/M6809/Konami-1/HD6309/Konami 052001/68000, clean-room Bubble System HLE (no `bubsys.zip`), K007121/K007342/K052109/K056832/K051960/K053244/K053246/K051316/K053936, K005289/K007232/K051649/K053260/K054539 audio, 4P & light-gun controls ([doc](hw/konami-arcade.md)) |
| Irem, Seibu Kaihatsu & Toaplan V25/V30/GP9001 (`m72`, `m90`, `m92`, `m107`, `irem_m52`..`irem_olibochu`, `raiden`, `raiden2`, `r2dx_v33`, `legionna`, `seibu_toki`..`seibu_metlfrzr`, `dogyuun`..`tekipaki` - 39 drivers) | done | NEC V25/V30/V33/V35 + Z80/68000/MC6803/HD647180X/i8751, Irem GA20 PCM, Seibu COP/CRTC/`r2crypt`, dual-GP9001 Toaplan 2, YM2151/YM3812/OKI6295/MSM5205 audio ([doc](hw/irem-seibu-toaplan.md)) |
| Data East DECO16, DEC0/DEC8, Karnov & DECO Cassette (`btime`, `decocass`, `liberate`, `progolf`, `deco_dec0`..`deco_mirage` - 40 drivers) | done | Encrypted 6502/DECO16, clean-room zero-BIOS DECO Cassette HLE (no `decocass.zip`), DEC0/DEC8/Karnov/DECO16 68000 + HuC6280 audio, DECO 55/56/74/141/52/71/99/102/104/146/BAC06/MXC06 ASICs, rotary/twin-stick/trackball controls ([doc](hw/dataeast.md)) |
| Mid-90s & Classic Families: NMK, Jaleco, Seta, Technos, Tecmo & Nichibutsu (`nmk16`..`quizpani`, `megasys1`..`skyfox`, `seta_downtown`..`seta_classic`, `technos_*`, `gaiden`..`lvcards`, `armedf`..`dacholer` - 71 drivers) | done | 68000/TMP68301/Z80/6809/HD6309/6502 + real TLCS-90 `NMK004`/protection MCUs + MC68705/HD63701, Seta X1-001/X1-012/X1-020/X1-010, NB1412M2/NB1414M4, YMZ280B/YM2151/YM2203/YM3812/OKI6295 audio ([doc](hw/mid90s-arcade.md)) |
| Wave 4 SH-2 Boards (`cps3`, `suprnova`, `psikyosh`, `psikyo4` - 4 drivers) | done | Hitachi SH-2 (`SH7604`), CPS-3 Feistel cipher, 16-ch PCM ASIC and our own CPS-3 boot program (no `*.29f400.u2`; [doc](hw/cps3-bios.md); CD sets without SIMM dumps install from the CD), clean-room SKNS BIOS HLE (no `skns.zip`), YMZ280B, YMF278B OPL4, 93C56 EEPROM ([doc](hw/wave4-sh2.md)) |
| Wave 4 MC68020 Boards (`taito_f3`, `itech32`, `psikyo`, `cps1bl_pic`, `dreamwld`, `rabbit`, `macrossp` - 7 drivers) | done | MC68EC020/MC68020/MC68000, ES5505/ES5506/ES5510, PIC16C57, YM2610, OKI6295, TC0630FDP, ITech32 blitter, Imagetek I5000, trackball/dial controls ([doc](hw/wave4-m68020.md)) |
| Wave 4 Midway, Exidy 440 & ArtMagic (`midyunit`, `midtunit`, `midwunit`, `midxunit`, `exidy440`, `artmagic` - 6 drivers) | done | TMS34010/TMS34020 GSP, ADSP-2105 DCS sound, PIC16C57 security, Williams CVSD/ADPCM, dual-6809 Exidy 440, twin-stick & light-gun controls ([doc](hw/wave4-midway.md)) |
| Wave 4 Namco 32-Bit & Reunion (`namcos2`, `namcona1`, `namconb1`, `namco_20pacgal` - 4 drivers) | done | Dual-68000/68EC020/M37710/Z180, C140/C219/C352 PCM, shared C116/C123/C148/C169/C355/C45 ASICs, zero-BIOS C65/C68/C69/C70 HLE, a stand-in for the C75 (no coins or sound without `namcoc75.zip`), driving/light-gun/twin-stick controls ([doc](hw/wave4-namco32.md)) |
| Wave 4 V60/V70 & OPNA Boards (`sega_s32`, `seta_ssv`, `jaleco_ms32`, `jaleco_bnstars`, `vsystem_pipedrm`, `vsystem_tail2nos`, `snk_mechatt` - 7 drivers) | done | NEC V60/V70 + uPD96050 DSP, MultiPCM, YM3438, ES5506, YMF271 OPX, YM2608 OPNA (clean-room rhythm, no `ym2608.zip`), System 32/SSV/MS32 video, driving/light-gun/trackball controls ([doc](hw/wave4-v60.md)) |
| Killer Instinct (`kinst` - 1 driver, 11 sets) | done | MIPS R4600 (`forge-mips3`), RAM framebuffer, Midway DCS 2K sound, IDE hard disk CHD (`forge-ata`) ([doc](hw/kinst.md)) |
| Gottlieb, Stern Berzerk & Punch-Out!! (`gottlieb`, `punchout`, `berzerk` - 3 drivers) | done | 8088 (`forge-v30`) with a 6502 and RIOT sound board, Votrax SC-01, SP0250, AY-3-8913, Z80 + RP2A03 + VLM5030 with two monitors, S14001A speech, MC6840; Q*bert's turned stick read from a pad ([doc](hw/wave5-early80s.md)) |
| Universal, SNK 6502, UPL, Kyugo, Sun, Nihon System, Noma & Valadon (`mrdo`, `ladybug`, `docastle`, `snk6502`, `upl_ninjakd2`, `kyugo`, `sun_route16`, `nihon_freekick`, `noma_jack`, `valadon_bagman`, `upl_nova2001`, `upl_xxmissio` - 12 drivers) | done | Z80 (some in an MC-8123) and 6502 boards, SN76489, AY-3-8910, YM2203, SN76477, TMS5110A, and HD38880 speech for Vanguard and Fantasy (`forge-hd38880`) ([doc](hw/wave5-mid80s.md)) |
| Atari vector (`atari_dvg`, `atari_tempest`, `atari_bzone`, `atari_bwidow`, `atari_mhavoc`, `atari_starwars` - 6 drivers) | done | 6502 and 6809, mathbox, Star Wars' matrix processor, Digital and Analog Vector Generators drawn by the shared `cab_board::beam` monitor, POKEY, TMS5220, discrete sound ([doc](hw/wave5-atari-vector.md)) |
| Atari raster (`atari_gauntlet`, `atari_system1`, `atari_system2`, `atari_gt`, `atari_g1`, `atari_g42`, `atari_eprom`, `atari_vad`, `atari_cyberbal` and 13 more - 22 drivers) | done | 68000, 68010, 68EC020, T-11 (`forge-t11`), 6502, TMS320C31 CAGE sound (`forge-tms320c3x`), ASIC65, slapstic, motion objects and VAD, YM2151, POKEY, TMS5220C, MSM6295, YM2413; our own System 1 motherboard program, so no `atarisy1.zip` ([doc](hw/wave5-atari.md), [System 1's program](hw/wave5-atari-system1.md)) |
| Cave CV1000 (`cv1k` - 1 driver) | done | Hitachi SH-3 (`forge-sh3`) with its cache and bus timing, NAND flash, the CV1000 blitter, YMZ770, RTC-9701 with EEPROM ([doc](hw/wave5-cv1k.md)) |
| Seibu SPI (`seibu_spi`, `seibu_spi_single` - 2 drivers) | done | Intel 386 (`forge-i386`), Z80, YMF271, two MSM6295 on SYS386I, SEI252/RISE10/RISE11 sprites, DS2404 or 93C46 ([doc](hw/wave5-spi.md)) |
| Data East ARM (`deco32_captaven`, `deco32_fghthist`, `deco32_nslasher`, `deco32_tattass`, `deco32_simpl156`, `deco32_hvysmsh`, `deco32_backfire`, `deco32_dragngun`, `deco32_lockload`, `deco32_mlc`, `deco32_mlc_sh2` - 11 drivers) | done | 26-bit ARM (`forge-arm26`) in the DE 101 or the decrypting 156, SH-2 on MLC, HuC6280 or Z80 sound, YM2151, MSM6295, YMZ280B, BSMT2000, light guns ([doc](hw/wave5-deco32.md)) |
| Metro & Imagetek (`metro`, `metro_hyprduel` - 2 drivers) | done | 68000, Imagetek I4100/I4220/I4300 with a blitter, Konami 053936 on Human's boards, uPD78C10 (`forge-upd7810`), YM2413, YM2151, YM2610, YMF278B, ES8712, MSM6295 ([doc](hw/wave5-metro.md)) |
| Gaelco & ESD 16-bit (`gaelco_type1`, `gaelco2`, `gaelco_xorworld`, `gaelco_abm`, `esd16` - 5 drivers) | done | 68000, DS5002FP (`forge-mcs51`), TPC1020 and GAE1/CG-1V video, SAA1099 (`forge-saa1099`), MSM6295, YM3812, light guns ([doc](hw/wave5-gaelco.md)) |
| Sega G80, Cinematronics & other vector (`sega_g80v`, `sega_g80r`, `cinemat`, `omegrace`, `aztarac`, `cchasm` - 6 drivers) | done | Z80 behind Sega's security chip, the Cinematronics CCPU, 68000, sound circuits solved from MAME's netlists, AY-3-8910/8912, SP0250, Universal Sound Board, spinners ([doc](hw/wave5-vector.md)) |
| Racing & sports (`namco_polepos`, `tatsumi_tx1`, `leland`, `taito_68020`, `taito_topspeed`, `lockon`, `tatsumi_aba011`, `namcofl`, `amspdwy`, `sprint1`, `sprint4`, `sprint8` - 12 drivers) | done | Z8002 (`forge-z8000`), 8086, 80186, i960 (`forge-i960`) with a stand-in for the C75, V30, 68EC020, 68000, ES5505, YM2151, MSM5205, Namco 51XX/52XX/54XX from their pins, discrete motors ([doc](hw/wave5-racers.md)) |
| More golden-age boards (`missile`, `ccastles`, `exidy`, `cvs`, `taito8080`, `n8080`, `kangaroo`, `champbas`, `equites` and 28 more - 37 drivers) | done | Z80, 8080, 8085A, 6502, 6800, 6809, S2650, TMS9995 (`forge-tms9900`), 68000, MB8841, HD44801, POKEY, AY-3-8910, SN76477, MSM5232, 6522 (`forge-mos6522`), 6840, TMS5220, analog effects ([doc](hw/wave5-golden2.md)) |
| More 1980s boards (`kikikai`, `flstory`, `toypop`, `tceptor`, `halleys`, `suna8`, `sauro`, `flower` and 17 more - 25 drivers) | done | Z80, MC6809E, 68000, HD63701, MC68705P5, MC6801U4, UPI-41 (`forge-mcs48`), YM2203, YM2151, YM3812, AY-3-8910, MSM5232 (`forge-msm5232`), SN76489, MSM5205, CUS30, 15XX ([doc](hw/wave5-eighties.md)) |
| More 1990s boards (`btoads`, `fuukifg2`, `fuukifg3`, `rungun`, `slapshot`, `unico`, `jchan`, `policetr` and 16 more - 24 drivers) | done | 68000, 68EC020, TMS34020, R3000 (`forge-r3000`), HuC6280 with HuC6270 (`forge-huc6270`), Z80, K054539, YMF278B, YMZ280B, YM2610, YM2151, YM3812, BSMT2000, ES8712, MSM6295 ([doc](hw/wave5-nineties.md)) |

## The app

| Target | State | Notes |
|---|---|---|
| Standalone (`apps/cabemu`) | done | `forge-app` desktop/Android wrapper with shared 16-language mini-frontend pause menu, 22 flat settings, 4-player 6-button + analog + pointer controls, `CompanionFiles` split-set and CHD bridge |
| Dual-export core (`apps/cabemu-libretro`) | done | Exports both `retro_*` and `emuforge_*` (`forge-c` v0.2) with embedded controller SVG, layout TOML, PNG icon, and `identify` |
| WebAssembly (`apps/cabemu-wasm`) | done | Zero-import `wasm32-unknown-unknown` core via `forge-wasm` |
| Developer CLI (`apps/cabemu-dev`) | done | `drivers`, `catalog`, `identify`, `run`, `verify`, `core`, `reload`, `disk`, `cps3` (`words`, `disasm`, `watch`), and `--features firmware` (`firmware-id` / `--firmware`) |
| Compatibility lab (`apps/cabemu-lab`) | done | `forge-sweep` runner with 2,339 of the 2,414 parent sets in `games.tsv`; the 75 that are or could be pornographic are in `not-listed.tsv`, run by the emulator but never swept or listed |
| Logo and controller artwork | done | `assets/logo/cabemu-{text,icon,mark}.svg`, `packaging/linux/cabemu.{png,desktop}`, and `assets/controller/cabemu-{controller.svg,layout.toml}` |

## Commandments not kept yet

[What every core has to have](https://github.com/emuforge/harness/blob/main/guides/commandments.md),
and what is missing here. Take a row out when a test shows that it is kept.

| | Missing |
|---|---|
| 8 | Initial published compatibility sweep batch in `cabemu-compatibility` and registration in `emuforge/frontend` |

## Known gaps and guesses

- Analog/discrete sound circuits on Space Invaders, Galaxian, and Donkey Kong
  use analytical behavioral synthesis rather than full SPICE/netlist circuit
  simulation (documented in each board's `docs/hw/` page).
- Built-in HLE replacements for Namco 06xx/51xx/54xx (`galaga`, `digdug`,
  `xevious`, `bosco`), Capcom QSound DL-1425 (`cps1`, `cps2`), Taito C-Chip
  (`taito_f2`, `taito_asuka`, `taito_x`, `taito_rbisland`, `taito_opwolf`,
  `taito_volfied`), Bally Midway SSIO (`bally_mcr`), and Votrax SC-01
  (`bally_astrocde`) cover gameplay audio and I/O without external MCU/DSP ROMs;
  minor filter and envelope differences versus original masked ROMs are noted in
  [galaxian-galaga.md](hw/galaxian-galaga.md), [cps1.md](hw/cps1.md),
  [cps2.md](hw/cps2.md), [taito-68k.md](hw/taito-68k.md), and
  [golden-age-expanded.md](hw/golden-age-expanded.md). The C-Chip programs of
  *Operation Wolf*, *Rainbow Islands*, *Volfied* and *Bonze Adventure* are replaced by our own code that reads the
  game's data from the C-Chip EPROM in the game's own set; the other C-Chip games
  run on the input bridge alone, as no uPD78C11 core runs their EPROMs.
- Several MCU-gated sub-variants (`sega_s16a` i8751 timing and `taitosj`
  MC68705P5 protection handshakes) and LaserDisc video hardware (`bally_mcr` LD
  cabinets) remain unsupported or incomplete; individual affected titles are
  tracked via `known` in `cabemu-compatibility`.
- On Neo Geo MVS and IGS PGM, `forge-ng-bios` and `forge-pgm-bios` provide
  clean-room built-in BIOS routines (with optional `neogeo.zip` / `pgm.zip`
  override); Konami Bubble System and Data East DECO Cassette provide
  clean-room zero-BIOS loader HLE so no `bubsys.zip` or `decocass.zip` is
  required. See [neogeo-mvs.md](hw/neogeo-mvs.md), [igs-pgm.md](hw/igs-pgm.md),
  [konami-arcade.md](hw/konami-arcade.md), and [dataeast.md](hw/dataeast.md).
- Capcom CPS-3 boots on our own boot program; no `*.29f400.u2` is read.  The
  cart bytes games read (region, NO CD flag, JoJo's font and colours) hold our
  own values; the CD-ROM drive on the WD33C93A holds the set's CD, and ours
  installs a CD set's game from it when the zip has no SIMM dumps. See [cps3-bios.md](hw/cps3-bios.md).
- Atari System 1 runs on our own motherboard program and characters, so no `atarisy1.zip` is
  needed; the original is used when the set is there. Some of its routines rest on guesses that
  the five games bear out. See [wave5-atari-system1.md](hw/wave5-atari-system1.md).
- The Namco C75 (an M37702) has a program that is in no game's set. NB-1 and NB-2 take no coins and
  play no sound without `namcoc75.zip`. System FL takes coins and plays on our stand-in, which
  writes what the i960 reads of the C75 and nothing more, so its C352 is silent. See
  [wave4-namco32.md](hw/wave4-namco32.md) and [wave5-racers.md](hw/wave5-racers.md#namco-system-fl-namcoflrs).
- Not emulated: Sauro's SP0256 speech, Dragon Gun's i750 films (nor in MAME), Fantasy Story's sound
  (its PIC16F84A is not dumped), Pit & Run's analog engines, skids and crashes, the shots of Sasuke vs.
  Commander and Satan of Saturn (no source says what makes them), and the cocktail flip of the ESD
  boards. Bally/Sente boards are not emulated.
- The HD38880's coefficient values are in the chip and in no document used here; Vanguard's and
  Fantasy's speech uses tables estimated from the games' phrases. Where the board speaks, its other
  sounds are at half of MAME's level so that the speech is heard. See
  [wave5-mid80s.md](hw/wave5-mid80s.md#the-speech-of-vanguard-and-fantasy).
- The vector boards whose sound is a circuit work it out 48,000 times a second and take more of the
  processor than other boards of their age; on slow devices they may not keep full speed. See
  [performance.md](performance.md#sound-circuits-of-the-vector-boards-cab-vector-not-bit-exact).
