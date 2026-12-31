# Savestates

How cabemu serializes and restores machine state with `forge-state`.

## File format and top-level sections

Savestate files use `forge-state`'s standard `EMUFORG\x01` header (`pack` /
`unpack`), which binds the state to the emulator ID (`cabemu`), the canonical
40-hex parent game ID, and an FNV-1a integrity checksum.

Inside the payload, `cabemu-core` writes two ordered, length-prefixed
top-level `forge-state` sections:

| Order | Tag | Version | Owning crate | Contents |
|---|---|---|---|---|
| 1 | `CORE` | 4 | `cabemu-core` | Active driver ID, frame counter, Hold-Start service counter, 4x `Autofire` counters, low-pass filter state, `CoreSettings` snapshot (without the Light-Gun Crosshair and Right Stick Shoots choices), 4x light-gun aim (version 2; a version 1 state loads with every aim centred), light-gun stick dead zone and edge (version 3; older states load defaults), and driving stick/pedal tuning (`steer_dead_zone_pct`, `steer_range_pct`, `pedal_dead_zone_pct`, version 4; older states load defaults) |
| 2 | `DRVR` | 1 | `cab-drivers` | Active arcade board driver state |

## Board driver and shared subsections (inside `DRVR`)

Shared infrastructure and individual board drivers serialize their state with
versioned `forge-state` sections (alongside each `forge-*` CPU and sound chip's
own versioned section):

| Tag | Version | Owning module | Contents |
|---|---|---|---|
| `SCHD` | 1 | `cab-sched::Scheduler` | Master clock, cycle cursor, CPU slots, pending timed events |
| `AMIX` | 1 | `cab-sched::AudioMixer` | Sample rate and low-pass filter state |
| `TEST` | 1 | `cab-drivers::test_board` | Synthetic self-test board state |
| `DKNG` | 1 | `cab-drivers::classic::dkong` | Donkey Kong Z80, I8035, DMA, RAM, video/audio latches |
| `CNTP` | 1 | `cab-drivers::classic::centiped` | Centipede 6502, POKEY, ER2055 EAROM, RAM, trackball counters |
| `WLMS` | 1 | `cab-drivers::classic::williams` | Williams 6809, PIAs, SC1 blitter, VRAM, CMOS NVRAM, M6808 sound board |
| `CPS1` | 2 | `cab-drivers::cps1` | CPS-1 68000, Z80, YM2151, OKI6295, RAM, sound latches, dials, protections; version 2 adds the cycle each IPL line was raised at |
| `CPSV` | 1 | `cab-drivers::cps1::video` | CPS-A/B registers, GFXRAM, palette RAM, OBJ latch |
| `QSND` | 1 | `cab-drivers::cps1::qsound` | QSound HLE 16 PCM + 3 ADPCM voices, echo delay line, pan/register state |
| `E93C` | 2 | `cab-drivers::cps1::eeprom` | 93C46 Microwire EEPROM array, serial shift state and (v2) the end of a programming cycle |
| `M48T` | 1 | `cab-drivers::cps1::eeprom` | M48T35 32 KiB NVRAM and RTC latch state |
| `NGMV` | 1 | `cab-drivers::neogeo::board` | Neo Geo MVS 68000, Z80, YM2610, LSPC2, work/backup SRAM, watchdog, banking |
| `CPRT` | 1 | `cab-drivers::neogeo::prot` | Neo Geo cartridge protection state (`SMA`, `PVC`, `fatfury2`, `kof98`, `mslugx`, etc.) |
| `A892` | 1 | `cab-drivers::neogeo::prot` | `ALPHA-8921` / `PRO-CT0` Fatal Fury 2 protection shift state |
| `RTC ` | 1 | `cab-drivers::neogeo::rtc` | uPD4990A calendar/RTC shift registers and deterministic counter |
| `CPS2`, `CP2V` | 1 | `cab-drivers::capcom::cps2` | CPS-2 68000, Z80, `forge-qsound`, work/object/gfx RAM, CPS-B-21 raster state, 93C46 EEPROM |
| `MITC`, `LWIN`, `GNG1`, `SARM`, `1943`, `CMND`, `GNSM`, `BLKT`, `1942`, `SRMB`, `VULG`, `EXED`, `HIGE`, `EGGH`, `SDUK`, `TGRD`, `LDUL`, `BION`, `SF1B`, `CPBL`, `CPEX` | 1 | `cab-drivers::capcom::precps_*` | Pre-CPS Capcom, Mitchell, and CPS-1 bootleg/extra board states plus shared sound/MCU subsections (`OPNB`, `AYSB`, `43MC`, `BTMC`, `WHZS`, `ZCTC`, `KDRV`) |
| `SONS` | 2 | `cab-drivers::capcom::precps_8bit::sonson` | SonSon 6809s, AY-3-8910s, RAM and latches; version 2 adds the main CPU's clock-grid count |
| `S16A`, `S16B`, `S18 `, `SS24`, `SHON`, `SORN`, `SXBD`, `SYBD`, `SYS1`, `SYSC`, `SYSE` | 1 | `cab-drivers::sega16` | Sega System 1/2, 16A/B, 18, 24, C/C2, E, and Super Scaler board states (CPUs, MCUs, VDPs, `segaic16`/`segaic24`, audio chips, protection latches) |
| `TF2B`, `TAIB`, `TAIZ`, `ASUK`, `TE68` (version 3: the ADC0808 end of conversion; version 4: the `opwolfb` sub-Z80 interrupt), `TTOL`, `TNZS`, `TTSJ`, `ARKN`, `BUBL`, `QIX!`, `RNDP`, `TSAM`, `SQIX`, `LKAG` | 1 | `cab-drivers::taito` | Taito 68000 and Classic Z80/6809 board states plus custom ASIC/MCU subsections (`TPCR`, `T100`, `T480`, `T280`, `TSYT`, `TIOC`, `TPRI`, `P080`, `P090`, `T080`, `TROD`, `T180`, `TCHP`, `TSND`, `4701`, `8421`, `PZMC`, `X101`, `A2MC`, `8742`) |
| `CAVE`, `OMGD`, `PATA`, `KN16`, `SNBR`, `EXPR`, `DJBY`, `GLPN`, `GP3B`, `HVYU`, `PIPI`, `RAIZ`, `SLPF`, `TWCB`, `WARD`, `VSYB`, `DYZ8`, `DY68`, `A68I`, `A68N`, `MJNS` | 1 | `cab-drivers::shmup16` | Cave 68k, Kaneko 16 / Snow Bros / EXPRO-02, Toaplan 1 / Raizing / early Toaplan, Video System, Dooyong, and Alpha68k board states plus custom chip subsections (`CAUD`, `E946`, `N112`, `S013`, `T038`, `KVW2`, `KSPR`, `KCL3`, `KTBX`, `KPND`, `KGP2`, `KRLE`, `SMCU`, `TBCU`, `TFCU`, `TSCU`, `TDSP`, `T320`, `GP90`, `GP91`, `TPTX`, `TCVD`, `TVCT`, `K936`, `VS09`, `VSAU`, `DRTM`, `DTXM`, `DAUD`, `APAL`, `DPAL`, `OKBK`) |
| `A68K` | 2 | `cab-drivers::shmup16` | Alpha68k II board state; version 2 keeps each rotary joystick's notch clockwise, with when it last turned |
| `TP1D` | 2 | `cab-drivers::shmup16::toaplan::toaplan1` | Toaplan 1 board state; version 2 keeps each held 68000 interrupt level with the cycle it was raised at |
| `ABST` | 2 | `cab-drivers::shmup16::kaneko::siblings` | Air Buster board state; version 2 adds the watchdog's remaining cycles |
| `KHIT` | 2 | `cab-drivers::shmup16::kaneko::chips` | Kaneko CALC1 hit boxes and RNG; version 2 adds the multiplier operands and the watchdog kick |
| `SDSC` | 2 | `cab-drivers::shmup16::kaneko::siblings` | Sand Scorpion board state; version 2 adds the watchdog's remaining cycles and kick |
| `NS01`, `NS86`, `MPPY`, `RLYX`, `GPLS`, `PCLD`, `SKYK`, `BRDK`, `WRPW`, `BBST`, `PRHI`, `LASS` | 1 | `cab-drivers::namco_snk` | Namco System 1/86, Namco 6809/Z80/8080 classics, and SNK / Jaleco Pre-NeoGeo board states plus custom chip subsections (`C116`, `C123`, `C4XT`, `NSPR`, `N63X`, `NCIO`, `RBNG`, `WSND`, `SNKW`, `S68A`, `PAUD`, `U704`) |
| `SNKZ`, `SN68` | 2 | `cab-drivers::namco_snk` | SNK triple-Z80 and SNK 68000 board states; version 2 keeps each rotary joystick's notch clockwise, with the way the player faced and when it last turned |
| `GEXT`, `PMEX`, `PENG`, `JRPM`, `WLEX`, `DIGD`, `XEVI`, `BOSC`, `OZMA`, `CNTX`, `BMCR`, `M68B`, `BAST`, `DKEX`, `MRIO`, `POPE`, `SPFB`, `PHNX`, `NBOY`, `CCLM`, `VICD`, `ZAXX`, `TURB` | 1 | `cab-drivers::classic_ext` | Expanded Golden Age completers, Bally MCR 1/2/3/68k and Astrocade, Nintendo extended, Phoenix / Naughty Boy / Crazy Climber, and Sega Vic Dual / Zaxxon / Turbo board states plus sound/peripheral subsections (`ASND`, `AYRN`, `BSNT`, `M68S`, `MTCS`, `PIA6`, `PTM4`, `S11B`, `SNRN`, `SSIO`, `SW2A`, `VSC1`, `WSGR`, `ZCTC`) |
| `PGM `, `PGMV`, `PGMA`, `PGMP`, `I011`, `LGUN`, `IQBK` | 1 | `cab-drivers::igs` | IGS PGM (68000, Z80, ARM7TDMI, ICS2115, IGS023 video, V3021 RTC, ASIC 3 / IGS012 / IGS022 / IGS025 / IGS027A / IGS028), IGS011, Lord of Gun, and IQ-Block board states |
| `KEAR`, `KMID`, `K521`, `K568`, `KCHP` | 1 | `cab-drivers::konami` | Konami early 8-bit, mid-80s, Nemesis/Bubble System, Twin16, WeCleMan, K052109, and K056832 board states plus custom Konami video/audio/math/EEPROM ASICs |
| `IV30`, `IZ80`, `SBV3`, `SBCL`, `TPV3` | 1 | `cab-drivers::irem_seibu` | Irem M72/M90/M92/M107 and classic Z80/M6803 boards, Seibu V30/V33/COP and classic 68000/Z80 boards, and Toaplan 2 V25/HD647180X/GP9001 boards |
| `DECC`, `DE16`, `DESH` | 1 | `cab-drivers::dataeast` | Data East classic 6502 / DECO16 / DECO Cassette, DEC0/DEC8/Karnov/mid-80s, and DECO16 68000 board states plus shared DECO ASICs and HuC6280 sound state |
| `DEC0`, `DEC8` | 2 | `cab-drivers::dataeast` | Data East DEC0 and DEC8 board states; version 2 adds the way each rotary joystick's player faced and when it last turned |
| `NMKJ`, `SETA`, `TCHN`, `TCMN` | 1 | `cab-drivers::mid90s` | NMK16, Jaleco MegaSystem 1 / Tetris Plus 2 / Cisco Heat / classic, Seta 1/2/Kiwame/ST0016, Technos Japan, Tecmo, and Nichibutsu board states plus TLCS-90/MCU/ASIC subsections |
| `CPS3` | 4 | `cab-sh2::sh2_arcade::cps3` | CPS-3 SH-2, RAM, PPU and DMA registers, EEPROM, flash command state, sound ASIC; version 2 adds the SIMM flash blocks changed since load, version 3 the WD33C93A (`WD33`, forge-wd33c93), version 4 the CD-ROM drive (forge-scsi) |

Golden Age drivers (`mw8080bw`, `pacman`, `galaxian`, `galaga`, `frogger`,
`scramble`) serialize their CPUs, RAM, VRAM, audio chips, starfields, and
Namco 06xx/51xx/54xx HLE state directly inside `DRVR` v1.

## Save and load protocol

- **Save:** `cabemu-core` serializes `CORE` followed by `DRVR` into a
  deterministic little-endian byte stream with no host-dependent padding or
  pointers.
- **Load:** Before mutating live state, `forge_state::check` validates every
  section header and length, and `cabemu-core` verifies that the saved
  `driver_id` in `CORE` matches the loaded board. If validation fails or any
  section reports an error, loading aborts and returns a player-facing error
  without corrupting live state.
- **Disks:** a set's disks (CHDs) are not in a savestate; the board opens them again when the
  game is loaded. What a game wrote to a hard disk is: `forge-ata`'s drive keeps it in its own
  `ATA ` section (version 1, inside the board's), every sector that was written.
- **Battery / NVRAM safety:** Savestates capture live board NVRAM so rewind and
  slot reloads remain exact, while persistent `.sav` files on disk (`CABS\x02`
  format) are only updated when NVRAM or high-score saving is enabled.
- **One `.sav`, a part per set:** a game's parent and clones share a `.sav`, as they share
  the game ID, and a board may refuse the EEPROM of another version (*X-Men* reports it as a
  defective IC). `CABS\x02` therefore holds a count, then for each set its MAME name and its
  NVRAM and high scores. A set loads its own part and keeps the others unchanged. `CABS\x01`
  names no set: a set that brings factory NVRAM starts from that, and the old contents
  stay in the file; the other sets load it.

## Versioning and compatibility rules

- Each section carries an explicit integer version. New fields are appended
  under a bumped version while older versions remain readable with deterministic
  defaults.
- Unit tests (`the_saved_layout_of_...`) pin serialized shapes and verify
  mid-run reload equivalence via `cabemu-dev reload`.
