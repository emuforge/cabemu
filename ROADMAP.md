# Roadmap

Where cabemu is going. `docs/status.md` says where it is today. cabemu targets
2D arcade hardware from the 1978 Golden Age through late-1990s 2D boards. 3D
polygon arcade boards are out of scope.

## Wave 0: Shared chips and repository scaffold (done)

1. Lifted `MPL-2.0` shared chips (`forge-m68000`, `forge-m6809`, `forge-ym2610`,
   `forge-ng-video`, `forge-ng-bios`) and home-cooked Wave 1 standard chips
   (`forge-i8080`, `forge-ym2151`, `forge-oki6295`, `forge-ym2203`) in
   `emuforge/forge`.
2. Pinned and SPDX-audited MAME `mame0289` (`f34f02505e32`) in `ATTRIBUTION.md`.
3. Built core workspace infrastructure (`cab-rom`, `cab-sched`, `cab-drivers`,
   `cabemu-core`), all five apps (`cabemu`, `cabemu-libretro` dual-exporting
   `forge-c` v0.2, `cabemu-wasm`, `cabemu-dev`, `cabemu-lab`), logo assets, and
   brand-free fightstick controller artwork.

## Wave 1: v0.1 launch milestone (drivers implemented)

1. **Golden Age Z80 and 8080 boards (done):** Space Invaders (`mw8080bw`),
   Pac-Man / Ms. Pac-Man (`pacman`), Galaxian (`galaxian`), Galaga (`galaga`
   with built-in Namco 06xx/51xx/54xx HLE), Frogger (`frogger`), and Scramble
   (`scramble`).
2. **Classic mixed-CPU boards (done):** Donkey Kong (`dkong`), Centipede
   (`centiped`), and Williams 1st-Gen (`williams`: Defender, Stargate, Joust,
   Robotron, Bubbles with M6808 sound CPU).
3. **Capcom CPS-1 and CPS-1.5 (done):** Full CPS-A/B renderer, YM2151 + OKI6295,
   Kabuki Z80 decryption, built-in QSound HLE (no `qsound.zip` required), and
   93C46/M48T35 persistence.
4. **SNK Neo Geo MVS (done):** Built-in `forge-ng-bios` (no `neogeo.zip`
   required), `forge-ng-video` LSPC2, `forge-ym2610`, and audited encrypted
   cartridge ciphers (`CMC42`, `CMC50`, `SMA`, `PCM2`, `PVC`, `KOF2002`,
   `fatfury2`, `kof98`, `mslugx`, `sbp`).
5. **Launch gate (in progress):** Full `cabemu-lab` compatibility sweep,
   registration in `emuforge/frontend`, and `./harness launch cabemu`.

## Wave 2: Broad 1980s and 1990s 2D expansion (done)

1. **Wave 2 shared chips (`emuforge/forge`, done):** Added clean-room `MPL-2.0`
   `forge-m6800`, `forge-qsound`, `forge-namco-wsg`, `forge-opl`,
   `forge-ym2612`, `forge-ymz280b`, `forge-msm5205`, `forge-upd7759`,
   `forge-segapcm`, `forge-rf5c68`, `forge-hc55516`, `forge-mcs51`,
   `forge-m6805`, and `forge-s2650`, plus Z180 mode in `forge-z80` and
   Program Space (`FC=010/110`) routing in `forge-m68000`.
2. **Track 2A: Capcom CPS-2, Pre-CPS, and Mitchell (done):** CPS-2 with
   split Program/Data Space Feistel decryption and `forge-qsound` HLE, plus 24
   pre-CPS 8-bit/16-bit Capcom, Mitchell, and CPS-1 bootleg/extra boards.
3. **Track 2B: Sega 2D systems and Super Scalers (done):** System 1/2, 16A/B,
   18, 24, C/C2, E, and Hang-On, OutRun, X-Board, and Y-Board with
   FD1089/FD1094 decryption, clean-room `315-5313`/`315-5124` VDPs, SegaPCM,
   RF5C68, uPD7759, and authentic i8751 MCUs.
4. **Track 2C: Taito 68000 and Classic Z80/6809 (done):** Taito F2, B, Z,
   Asuka, X, H, Rastan, Rainbow Islands, Operation Wolf, Operation Thunderbolt,
   Volfied, Darius, Ninja Warriors, Warrior Blade, L, TNZS, SJ, Arkanoid,
   Bubble Bobble, Qix, Round-Up, Samurai, Super Qix, and Legend of Kage with
   built-in C-Chip HLE and authentic MC68705/MC6801U4/i8751/i8742 MCUs.
5. **Track 2D: Cave, Kaneko, Toaplan, Video System, Dooyong, and Alpha68k (done):**
   38 drivers covering 131 parents and 402 ROM sets: Cave 1st-Gen 68000 and
   Atlus siblings, Kaneko 16 / Snow Bros / EXPRO-02 and siblings, Toaplan 1 /
   Raizing / GP9001 / early Toaplan, Video System, Dooyong, and Alpha68k.
6. **Track 2E-1: Namco System 1/86, Classics, and SNK Pre-NeoGeo (done):**
   14 drivers covering 83 parents and 218 ROM sets: Namco System 1, System 86,
   Mappy, Rally-X, Gaplus, Pac-Land, Sky Kid, Baraduke, Warp & Warp, plus SNK
   triple-Z80, SNK68, Beast Busters, Prehistoric Isle, and Lasso.
7. **Track 2E-2: Expanded Golden Age, Bally MCR/Astrocade, and Classic 80s (done):**
   27 drivers covering 244 parents and 826 ROM sets: Wave 1 board-family
   completers (Galaxian / Scramble / Super Cobra / Fast Freddie, Pac-Man / Pengo /
   Jr. Pac-Man, Williams extended, Dig Dug / Xevious / Bosconian, Midway 8080
   B&W, Millipede / Warlords), Bally MCR 1/2/3/68k and Astrocade, Nintendo
   DK Jr. / DK3 / Mario Bros. / Popeye / Space Firebird, Phoenix / Naughty Boy /
   Crazy Climber, and Sega Vic Dual / Zaxxon / Turbo.

## Wave 3: 1990s custom ASIC and mid-era 68000 hardware (done)

1. **Wave 3A shared chips (`emuforge/forge`, done):** Added clean-room `MPL-2.0`
   `forge-hd6309` (including Konami 052001 mode), `forge-huc6280`, `forge-v30`
   (V20/V25/V30/V33/V35), `forge-tlcs90`, `forge-deco16`, `forge-vlm5030`,
   `forge-ics2115`, `forge-irem-ga20`, `forge-konami-snd`, `forge-x1-010`, and
   `forge-pgm-bios`, and wired `forge-arm7tdmi` for IGS PGM ARM coprocessors.
2. **Track 3A: IGS PGM, IGS011, Lord of Gun, and IQ-Block (done):** 4 drivers
   covering 40 parents and 180 ROM sets with IGS023 zoomed RLE video, ICS2115
   WaveFront audio, built-in `forge-pgm-bios`, and ARM7TDMI/ASIC protections.
3. **Track 3B: Konami 8/16-bit, Bubble System, K052109, and K056832 (done):**
   68 drivers covering 111 parents and 400 ROM sets across early 8-bit classics,
   mid-80s ASICs, zero-BIOS Bubble System HLE, Twin16, WeCleMan, and 4-player
   K052109/K056832 boards.
4. **Track 3C: Irem, Seibu Kaihatsu, and Toaplan V25/V30/GP9001 (done):**
   39 drivers covering 106 parents and 379 ROM sets across Irem M72/M90/M92/M107
   and classic Z80/M6803 boards, Seibu Raiden/Raiden II/COP and classic boards,
   and Toaplan 2 V25/HD647180X/dual-GP9001 boards.
5. **Track 3D: Data East DECO16, DEC0/DEC8, Karnov, and DECO Cassette (done):**
   40 drivers covering 135 parents and 329 ROM sets including clean-room
   zero-BIOS DECO Cassette HLE across all dongle types.
6. **Track 3E: Mid-90s and classic families (done):** 71 drivers covering 269
   parents and 658 ROM sets across NMK (real TLCS-90 `NMK004`), Jaleco, Seta
   1/2/Kiwame/ST0016, Technos Japan, Tecmo, and Nichibutsu.

## Wave 4: Late-1990s 2D 32-bit and specialty CPUs (done)

1. **Wave 4 shared chips (`emuforge/forge`, done):** Added 14 clean-room `MPL-2.0`
   crates: `forge-sh2` (SH7604), `forge-m68020` (MC68020/MC68EC020),
   `forge-tms34010` (TMS34010/TMS34020), `forge-adsp21xx` (ADSP-2105/2115),
   `forge-v60` (NEC V60/V70), `forge-upd7725` (uPD7725/uPD96050),
   `forge-m37710` (M37710/M37702), `forge-es5505` (ES5505/ES5506/ES5510),
   `forge-multipcm`, `forge-namco-c140` (C140/C219), `forge-namco-c352`,
   `forge-ymf278b` (OPL4), `forge-ymf271` (OPX), and `forge-ym2608` (OPNA with
   clean-room synthesized rhythm drums), plus wired `forge-pic16c5x`.
2. **Track 4A (`cab-sh2`, done):** 4 drivers (126 ROM sets): Capcom CPS-3,
   Kaneko SuperNova (clean-room SKNS BIOS HLE), Psikyo SH-2, and Psikyo PS4.
3. **Track 4B (`cab-m68020`, done):** 7 drivers (231 ROM sets): Taito F3,
   ITech32, Psikyo 68020, CPS-1 PIC16C57 bootlegs, Dream World, Rabbit, and
   Macross Plus.
4. **Track 4C (`cab-midway`, done):** 6 drivers (132 ROM sets): Midway Y-Unit,
   T-Unit, Wolf-Unit, X-Unit, Exidy 440, and Art & Magic.
5. **Track 4D (`cab-namco32`, done):** 4 drivers (116 ROM sets): Namco System 2,
   NA-1/NA-2, NB-1/NB-2 (zero-BIOS C65/C68/C69/C70/C75 HLE), and 20PacGal.
6. **Track 4E (`cab-v60`, done):** 7 drivers (133 ROM sets): Sega System 32 /
   Multi 32, Seta SSV, Jaleco MegaSystem 32, Battle Stars, Pipe Dream, Tail to
   Nose, and Mechanized Attack.

## Wave 5: Classics, Atari, bullet hell and Japanese 2D (done)

Games people play with a gamepad, one playable set of each game rather than every variant: 168
drivers with 437 parents, which brings cabemu to 562 driver families, 2,414 parents and 6,811 ROM
sets, with 525 revisions listed from MAME 0.289.

1. **Shared chips (`emuforge/forge`):** processors `forge-sh3`, `forge-i386`, `forge-arm26`,
   `forge-i960`, `forge-z8000`, `forge-t11`, `forge-tms320c3x`, `forge-tms32010`, `forge-r3000`,
   `forge-tms9900`, `forge-upd7810`, `forge-mb88xx` and a 68010 in `forge-m68000`; `forge-mos6522`,
   `forge-riot` and `forge-huc6270`; sound and speech `forge-rp2a03`, `forge-hd38880` (Vanguard and
   Fantasy), `forge-tms5220` with the TMS5110A, `forge-votrax`, `forge-s14001a`, `forge-sn76477`,
   `forge-saa1099`, `forge-msm5232` and `forge-opll-patches`.
2. **Classic joystick games (`cab-early80s`, `cab-mid80s`):** Gottlieb (Q*bert and its turned stick),
   Punch-Out!! on its two monitors, Stern Berzerk, Mr. Do!, Lady Bug, Do! Run Run, SNK 6502, UPL,
   Kyugo, Route 16, Free Kick, Jack the Giantkiller and Bagman.
3. **Atari (`cab-atari-vector`, `cab-atari`):** a vector monitor that other boards share, the DVG
   and AVG (Asteroids, Tempest, Battlezone, Black Widow, Major Havoc, Star Wars), and the raster
   boards from Food Fight to Primal Rage and T-MEK, with our own System 1 motherboard program.
4. **Cave CV1000, Seibu SPI and Data East ARM (`cab-cv1k`, `cab-spi`, `cab-deco32`).**
5. **Metro, Gaelco and ESD (`cab-metro`, `cab-gaelco`).**
6. **More vector boards (`cab-vector`):** Sega G80, Cinematronics, Omega Race, Aztarac and Cosmic
   Chasm, with their sound circuits solved from MAME's netlists.
7. **Racing and sports (`cab-racers`):** Pole Position, TX-1, Leland, Top Speed, Taito's 68020
   boards, Lock-On, Tatsumi's ABA-011, Namco System FL with a stand-in for its C75, and Sprint.
8. **The long tail (`cab-golden2`, `cab-eighties`, `cab-nineties`):** golden-age boards with
   Missile Command and Crystal Castles, 1980s Taito, Namco, Sanritsu and SunA boards, and 1990s
   boards from Battletoads to Police Trainer.
9. **Across the families:** every board's mix level measured against MAME 0.289, the Centipede
   family brought into step with MAME, the right stick for games that aim or turn (fire on `R2`,
   the second button on `L2`), the touch layout `aim`, and cabinets with several monitors.

Not planned: other trackball-only games, rhythm games, CD quiz machines, medal, pachinko and
gambling games, mahjong-panel cabinets, 3D boards, the Hyperstone E1 boards and Atari
CoJag (parked).

## Later: size and sound

- **Smaller Linux downloads:** `.tar.xz` or `.tar.zst` instead of `.tar.gz`, once the site,
  the hub and the release checks read them.
- **Sound chips and circuits not emulated yet:** TMS5110 and Digitalker speech, the Vic Dual,
  Head On, Nostromo and Radar Scope discrete circuits, and the VLM5030's output level.
- **A C75 program of our own** for the sound of Namco NB-1, NB-2 and System FL, and the coins of NB-1
  and NB-2 without `namcoc75.zip`.
- **Bally/Sente** (CEM3394 voices, 8253, 6850).
- **More sound not emulated yet:** the SP0256 for Sauro's speech, Pit & Run's analog engines and
  crashes, and the shots of Sasuke vs. Commander and Satan of Saturn.
- **The vector boards' sound circuits** on slow devices: measure them on a phone.

It is complete when it keeps all of
[the commandments](https://github.com/emuforge/harness/blob/main/guides/commandments.md).
`docs/status.md` lists those it does not keep yet.
