# Architecture

How cabemu is organized and how its crates, board drivers, and apps work
together.

## Workspace layout

| Crate / App | Role |
|---|---|
| `crates/cab-rom` | ROM set manifest descriptors, the loader of split, merged and non-merged `.zip` sets over `forge-zip` and `RomSource` (sets ranked by their ROMs' CRC-32 and size, each ROM found in any archive the source reaches; [ROM sets](#rom-sets-what-an-archive-is-and-where-its-roms-are)), byte-swap/interleave helpers, canonical 40-hex parent `identify`, and a set's disks (`disks`: CHDs found as `<shortname>/<disk>.chd`, then `<parent>/<disk>.chd`, checked by the SHA-1 in their header, and handed to the board as opened readers) |
| `crates/cab-sched` | Deterministic multi-CPU cycle scheduler, tilemap/sprite/palette blitter, 0/90/180/270-degree rotation and TATE transform, multi-chip audio mixer with optional low-pass filter |
| `crates/cab-board` | What every board shares: the `ArcadeDriver` trait, input and configuration types, the frame grid (`frame`), light-gun aim and sights (`gun`), one driving layout (`drive`), rotary joysticks on a gamepad (`rotary`), MAME-style input ports (`ports`), the Z80's and 68000's power-on state (`z80`, `m68k`), a 6502 runner with its wait loops (`mos6502`), a vector monitor (`beam`, `strokes`) and Atari's DVG (`dvg`), Atari's slapstic (`slapstic`), the SP0250 and BSMT2000 sound chips (`sp0250`, `bsmt`), resistor networks (`resnet`), tracing and the built-in `cabtest` board |
| `crates/cab-golden`, `cab-classic`, `cab-cps1`, `cab-neogeo`, `cab-capcom`, `cab-sega16`, `cab-taito`, `cab-shmup16`, `cab-namco-snk`, `cab-classic-ext`, `cab-igs`, `cab-konami`, `cab-irem-seibu`, `cab-dataeast`, `cab-mid90s` | The hardware families of Waves 1 to 3, a crate each, so that a change to one family rebuilds only it and those that use it |
| `crates/cab-sh2`, `cab-m68020`, `cab-midway`, `cab-namco32`, `cab-v60` | Wave 4: SH-2 boards (CPS-3, SuperNova, Psikyo), MC68020 boards, Midway's TMS34010 boards and Killer Instinct, Namco's 32-bit boards, and the V60/V70 boards |
| `crates/cab-early80s`, `cab-mid80s`, `cab-golden2`, `cab-eighties` | Wave 5: Gottlieb, Punch-Out!! and Berzerk; Universal, SNK 6502, UPL, Kyugo, Sun, Nihon System, Noma and Valadon; more golden-age boards; more 1980s boards ([hw](hw/README.md#wave-5-board-families)) |
| `crates/cab-atari-vector`, `cab-atari`, `cab-vector` | Wave 5: Atari's vector boards, Atari's raster boards with our own System 1 motherboard program, and Sega G80, Cinematronics and the other vector boards with sound circuits solved from netlists (`cab-vector`'s `circuit`) |
| `crates/cab-cv1k`, `cab-spi`, `cab-deco32`, `cab-metro`, `cab-gaelco`, `cab-racers`, `cab-nineties` | Wave 5: Cave CV1000 (SH-3), Seibu SPI (386), Data East's ARM boards, Metro and Imagetek, Gaelco and ESD, racing and sports boards (with Namco System FL's C75 stand-in), and more 1990s boards |
| `crates/cab-drivers` | The static driver registry over every family (562 arcade driver families + built-in `cabtest`, 2,414 parent games, 6,811 arcade ROM sets and 525 more revisions from MAME's lists), with each family as a module (`cab_drivers::sega16` and so on) |
| `crates/cabemu-core` | Pure stepped `Console` state machine, 16 flat settings, 4-player arcade stick + 6-button + analog/pointer input, light-gun aim and sights, DIP switches, NVRAM/EEPROM and high-score hooks, versioned `forge-state` savestates |
| `apps/cabemu` | Standalone desktop and Android app over `forge-app`, bridging `CompanionFiles` to `cab-rom` (sibling archives read a directory or an entry at a time, every archive in the folder or mounted in the ROM index, disks opened in place with `CompanionFiles::open`) |
| `apps/cabemu-libretro` | Dual-export `cdylib` (`forge-libretro` + `forge-c` v0.2 with embedded controller SVG, layout TOML, PNG icon, and `identify`) |
| `apps/cabemu-wasm` | Zero-import `wasm32-unknown-unknown` core via `forge-wasm` |
| `apps/cabemu-dev` | Headless CLI for stepping, determinism/savestate checks (`verify`, `core`, `reload`), driver/catalog inspection (`drivers`, `catalog`, `identify`), disks (`identify` of a set's disks or of a `.chd`, `disk` to read a hard disk through `forge-ata`), CPS-3 boundary views (`cps3 words`, `disasm`, `watch`), and `--features firmware` hooks |
| `apps/cabemu-lab` | Compatibility sweep runner via `forge-sweep` |

## Registered board families and clocks

| Driver ID | Family | CPUs and clocks | Sound chips | Native display |
|---|---|---|---|---|
| `mw8080bw` | Space Invaders | Intel 8080 @ 1.9968 MHz | Discrete 9-channel synth | 256x224 @ 59.54 Hz (Rotate270) |
| `pacman` | Pac-Man / Ms. Pac-Man | Z80 @ 3.072 MHz | 3-voice Namco WSG | 288x224 @ 60.61 Hz (Rotate90) |
| `galaxian` | Galaxian | Z80 @ 3.072 MHz | Discrete synth | 256x224 @ 60.61 Hz (Rotate90) |
| `galaga` | Galaga | 3x Z80 @ 3.072 MHz | Namco WSG + 54xx HLE | 288x224 @ 60.61 Hz (Rotate90) |
| `frogger` | Frogger | Main Z80 @ 3.072 MHz + Sound Z80 @ 1.7898 MHz | AY-3-8910 (`forge-ym2149`) | 256x224 @ 60.61 Hz (Rotate90) |
| `scramble` | Scramble | Main Z80 @ 3.072 MHz + Sound Z80 @ 1.7898 MHz | 2x AY-3-8910 (`forge-ym2149`) | 256x224 @ 60.61 Hz (Rotate90) |
| `dkong` | Donkey Kong | Z80 @ 3.072 MHz + I8035 @ 6.0 MHz | 8-bit DAC + discrete SFX | 256x224 @ 60.61 Hz (Rotate270) |
| `centiped` | Centipede | 6502 @ 1.512 MHz | POKEY (`forge-pokey`) | 256x240 @ 60.00 Hz (Rotate270) |
| `williams` | Williams 1st-Gen | 6809 @ 1.0 MHz + M6808 @ 0.8949 MHz | MC1408 8-bit DAC | 292x240 @ 60.00 Hz (Horizontal) |
| `cps1` | Capcom CPS-1 / 1.5 | 68000 @ 10/12 MHz + Z80 @ 3.58/8 MHz | YM2151 + OKI6295 or QSound HLE | 384x224 @ 59.64 Hz (Horizontal / Rotate270) |
| `neogeo` | SNK Neo Geo MVS | 68000 @ 12.0 MHz + Z80 @ 4.0 MHz | YM2610 (`forge-ym2610`) | 320x224 @ 59.19 Hz (Horizontal) |
| `cps2` | Capcom CPS-2 | 68000 @ 16 MHz (11.8 MHz eff.) + Z80 @ 8 MHz | `forge-qsound` HLE (+ OKI6295 on `gigaman2`) | 384x224 @ 59.64 Hz (Horizontal / Rotate270) |
| `mitchell`, `lwings`, `gng`, `sidearms`, `1943`, `commando`, `gunsmoke`, `blktiger`, `1942`, `srumbler`, `vulgus`, `exedexes`, `sonson`, `higemaru`, `egghunt`, `supduck`, `tigeroad`, `lastduel`, `bionicc`, `sf`, `cps1bl_5205`, `fcrash`, `cps1_extra`, `kenseim` | Capcom Pre-CPS, Mitchell & CPS-1 Extras | Z80 / 6809 / 68000 (+ i8751 / MC68705 MCUs) | AY-3-8910, SN76489, YM2203, YM2151, YM2413, OKI6295, MSM5205, QSound HLE | 256x224 to 384x240 (Horizontal / Rotate270) |
| `sega_s16a`, `sega_s16b`, `sega_s18`, `sega_s24`, `sega_hangon`, `sega_outrun`, `sega_xboard`, `sega_yboard` | Sega System 16A/B, 18, 24 & Super Scalers | 1-3x 68000 (10-12.5 MHz) + Z80 (+ i8751 MCU) | YM2151, YM2203, YM3438, YM2413, uPD7759, SegaPCM, RF5C68, R2R DAC | 320x224 / 496x384 @ 60 Hz (Horizontal / Rotate270) |
| `sega_sys1`, `sega_c2`, `sega_syse` | Sega System 1/2, C/C2 & E | Z80 / 68000 (+ i8751 MCU) | SN76489, YM3438, uPD7759 | 256x192 / 256x224 / 320x224 @ 60 Hz |
| `taito_f2`, `taito_b`, `taito_z`, `taito_asuka`, `taito_rastan`, `taito_x`, `taito_h`, `taito_rbisland`, `taito_opwolf`, `taito_othunder`, `taito_volfied`, `taito_darius`, `taito_ninjaw`, `taito_warriorb` | Taito 68000 Systems | 1-2x 68000 + Z80/Z180 (+ C-Chip HLE) | YM2610, YM2203, YM2151, OKI6295, MSM5205 | 320x224 / 320x240 / 384x240 / 864x224 @ 60 Hz |
| `taito_l`, `tnzs`, `taitosj`, `arkanoid`, `bublbobl`, `qix`, `taito_roundup`, `tsamurai`, `superqix`, `lkage` | Taito Classic Z80 & 6809 | Z80 / 6809E / 6802 (+ MC68705 / MC6801U4 / i8751 / i8742) | AY-3-8910, YM2203, YM3526, R-2R DAC | 240x256 / 256x224 / 320x224 @ 60 Hz |
| `cave68k`, `atlus_ohmygod`, `atlus_patapata`, `kaneko16`, `snowbros`, `expro02`, `airbustr`, `djboy`, `galpanic`, `galpani3`, `hvyunit`, `sandscrp`, `toaplan1`, `rallybik`, `fireshrk`, `pipibibs`, `raizing`, `batrider`, `snowbro2`, `truxton2`, `enmadaio`, `slapfght`, `twincobr`, `wardner`, `vsystem_*`, `dooyong_*`, `alpha68k*`, `meijinsn` (38 drivers) | Cave 68k, Kaneko 16, Toaplan 1 / Raizing, Video System, Dooyong & Alpha68k | 68000 / Z80 / HD647180 / TMS32010 (+ MCS-51 / i8748 / MC68705 MCUs) | YMZ280B, OKI6295, YM2151, YM2203, YM3812, YM2149, YM2413, uPD7759 | 256x224 to 384x240 @ 57.5-60 Hz (Horizontal / Rotate270) |
| `namcos1`, `namcos86`, `mappy`, `rallyx`, `gaplus`, `pacland`, `skykid`, `baraduke`, `warpwarp`, `snk`, `snk68`, `bbusters`, `prehisle`, `lasso` (14 drivers) | Namco System 1/86, Namco Classics & SNK Pre-NeoGeo | 1-3x 6809E / 1-3x Z80 / 8080 / 6502 / 68000 (+ HD63701V0 MCU) | YM2151, YM2610, YM3526, YM3812, Y8950, uPD7759, AY-3-8910, SN76489, CUS30 / 15XX / 3-voice WSG, discrete | 224x288 / 256x224 / 288x224 / 256x216 @ 60-60.61 Hz (Horizontal / Rotate90 / Rotate270) |
| `galaxian_ext`, `scramble_ext`, `scobra_ext`, `fastfred`, `pacman_ext`, `pengo`, `jrpacman`, `williams_ext`, `digdug`, `xevious`, `bosco`, `galaga_ext`, `mw8080bw_ext`, `centiped_ext`, `bally_mcr`, `bally_mcr68`, `bally_astrocde`, `dkong_ext`, `mario`, `popeye`, `spacefb`, `phoenix`, `naughtyb`, `cclimber`, `vicdual`, `zaxxon`, `turbo` (27 drivers) | Expanded Golden Age, Bally MCR/Astrocade, Nintendo, Phoenix & Sega Classic | Z80 / 8080 / 8085 / S2650 / 6502 / 6809 / 68000 (+ I8035 / RP2A03) | AY-3-8910, SN76489, POKEY, YM2151, HC55516 CVSD, Namco WSG, RP2A03 APU, Astrocade, clean-room Votrax SC-01, TMS3615, discrete | 256x224 to 512x480 @ 59.5-60.61 Hz (Horizontal / Rotate90 / Rotate270) |
| `pgm`, `igs011`, `lordgun`, `iqblock` (4 drivers) | IGS PGM, IGS011, Lord of Gun & IQ-Block | 68000 @ 20 MHz + Z80 + ARM7TDMI (`IGS027A`) | ICS2115 WaveFront, OKI6295, YM3812, YM2413, YMF278B | 448x224 / 512x240 @ 59.17-60 Hz (Horizontal / Rotate270) |
| `timeplt`..`mogura`, `contra`..`wecleman`, `konami_tmnt`..`konami_spy`, `konami_moo`..`konami_bishi` (68 drivers) | Konami 8/16-Bit, Bubble System, K052109 & K056832 | Z80 / M6809 / Konami-1 / HD6309 / Konami 052001 / 1-2x 68000 (+ I8039) | AY-3-8910, SN76489, VLM5030, YM2151, YM2203, YM3812, uPD7759, OKI6295, K005289, K007232, K051649, K053260, K054539 | 224x256 to 576x224 @ 59.18-60.61 Hz (Horizontal / Rotate90 / Rotate270) |
| `m72`, `m90`, `m92`, `m107`, `irem_m52`..`irem_olibochu`, `raiden`, `raiden2`, `r2dx_v33`, `legionna`, `seibu_toki`..`seibu_metlfrzr`, `dogyuun`..`tekipaki` (39 drivers) | Irem, Seibu Kaihatsu & Toaplan V25/V30/GP9001 | NEC V20/V25/V30/V33/V35 / 68000 / Z80 / HD647180X / MC6803 (+ i8751 / MC68705) | YM2151, YM3812, YM2203, AY-3-8910, SN76489, OKI6295, MSM5205, Irem GA20, DAC | 240x256 to 384x256 @ 55-60 Hz (Horizontal / Rotate90 / Rotate270) |
| `btime`, `decocass`, `liberate`, `progolf`, `deco_dec0`..`deco_mirage` (40 drivers) | Data East DECO16, DEC0/DEC8, Karnov & DECO Cassette | Encrypted 6502 / DECO16 / M6809 / Z80 / HuC6280 / 1-2x 68000 (+ i8751) | AY-3-8910, YM2151, YM2203, YM3526/YM3812, OKI6295, MSM5205, HuC6280 PSG | 240x240 to 320x240 @ 57.4-60 Hz (Horizontal / Rotate270) |
| `nmk16`..`quizpani`, `megasys1`..`skyfox`, `seta_downtown`..`seta_classic`, `technos_*`, `gaiden`..`lvcards`, `armedf`..`dacholer` (71 drivers) | Mid-90s & Classic Families: NMK, Jaleco, Seta, Technos, Tecmo & Nichibutsu | 68000 / TMP68301 / Z80 / M6809 / HD6309 / 6502 (+ TLCS-90 / MC68705 / HD63701) | YM2151, YM2203, YM2413, YM3526/YM3812, YM3438, YMZ280B, X1-010, OKI6295, MSM5205, AY-3-8910, SN76489, ST0016/Wiping/Gomoku WSG | 224x256 to 448x240 @ 56.1-60.61 Hz (Horizontal / Rotate90 / Rotate270) |

## Frame step order and synchronization

1. `cabemu-core` latches 4-player buttons, evaluates optional `forge-extra-autofire`
   macros and rapid-fire (zero work when disabled), evaluates `ServiceInputMode`,
   scales pointer/analog inputs, and constructs a deterministic `FrameInput`.
   On a board with light guns (`ArcadeDriver::light_guns` above zero) it also aims
   each gun with `cab_drivers::gun::GunAim`: the stick's position, mapped from the
   round gate onto the square (elliptical grid mapping) and onto the picture, or
   the mouse, which holds the aim until a stick is pushed. Each board gets a
   `GunInput` per player in its own unrotated picture (`0..=AIM_ONE` across and
   down, trigger, second button, off-screen shot) and maps it to its own ADC or
   counter range. A board whose game draws its own sights says so
   (`ArcadeDriver::game_draws_sights`) and the core draws none. A board whose left stick has
   another job (Lucky & Wild steers with it) aims that player's gun with the right stick
   only (`ArcadeDriver::gun_right_stick_only`). Driving boards read one layout through
   `cab_board::drive::Drive` (wheel, pedals, shifts and the cabinet's other buttons from a
   `FrameInput`), and a two-position gear lever is a `drive::LowHigh` in the board's state. The
   stick and trigger readings pass through `FrameInput::drive` (`drive::DriveTuning`, from the
   core settings and kept in the `CORE` section, version 4).
   Each board can say how its game is played (`ArcadeDriver::control_hints`); the core adds
   the gun or standard layout's hints and coin and start (`Console::control_hints`), and the
   app hands them to the menu (`forge_app` `Console::hints`). The aim is integer fixed point, kept in the `CORE` section
   (version 2; version 3 adds the stick dead zone and edge settings, `gun::StickTuning`).
2. The active `ArcadeDriver::step_frame` executes one video frame using integer
   cycle budgets: scanline and VBlank interrupts fire at hardware scanline
   boundaries, and main-to-sound command latches synchronize sound CPUs and audio
   chips before mutating latch state.
   Boards place their frames with `cab_drivers::frame`:
   - A frame starts as vertical blank starts, as the raster does at power on,
     with the vertical-blank interrupt; the visible lines follow, and the picture
     is drawn at the frame's end. No interrupt is raised at power on.
   - Frames and scanline slices are counted on the board's clock, never from where
     a CPU's last run stopped: a CPU ends each run a few cycles past its target, at
     the end of an instruction, and counting from there lengthens every frame.
   - The grid sits one cycle before whole frames (frame `k` starts at
     `k * frame - 1`), where MAME, the reference cabemu is compared with, puts its
     deadlines.
   - Z80s start with MAME's power-on registers (`cab_drivers::z80::power_on`); a
     real chip leaves most of them undefined.
   - A device that holds a Z80 off the bus (Donkey Kong's 8257 sprite DMA) answers
     `forge_z80::Bus::bus_request`.
   - Wait loops: the V30 family, V60/V70, 68EC020 and M37710 count the iterations of a
     loop that only waits instead of stepping them, when the board's bus says, by address
     range, which reads are pure (`read_is_pure`: ROM, and RAM that nothing else writes
     during that CPU's run; for the 68EC020 also `write_is_plain` for RAM). A board that
     answers `true` for any range promises that it changes that CPU's interrupt inputs only
     between runs (or, on the 68EC020, at `next_interrupt` and after writes it flags). A board
     that steps a V60, 6809, HD6309 or 6502 itself calls `branched_back` after each step and
     `pass_wait` with the cycles it would still step (System 32 stops short of its V60 timers;
     the 6502 takes a `peek` of the RAM and ROM instead); it is worth it only on runs of 64
     cycles or more.
3. Video renders into a pre-allocated RGBA8888 framebuffer; `cab_sched::Rotator`
   applies `RotationMode` (`Auto`, `0`, `90 CW`, `90 CCW`, `180`, `TATE`) with
   zero copies when effective rotation is `0` degrees.
   With the Light-Gun Crosshair setting on, `Console::video_output` copies the
   rotated picture and draws each gun's sight on the copy
   (`cab_drivers::gun::draw_sight`): the board's own picture, its hashes and
   `Console::picture_rgb` (the lab's pictures) never carry it.
4. Audio outputs interleaved stereo `i16` PCM at `44_100` Hz; when the optional
   arcade low-pass filter is disabled, the raw driver buffer is returned directly
   with zero extra work.

### Idle loops on the SH-2 boards

`forge-sh2` skips whole periods of a loop that only waits for an interrupt (its README and
`spin.rs` say how a skip is proved), on every host. A board takes part by naming its plain
memory in `forge_sh2::Bus::plain`: RAM and ROM that reads have no effect on and that only the
CPU changes during a run. CPS-3 names main RAM, the boot flash, the program SIMMs while they
read as an array, and the scroll registers that read as 0; Psikyo SH-2 and PS4 main RAM and
program ROM; SuperNova main RAM, game ROM and boot ROM. Each driver applies the developer
setting `DriverConfig::cpu` (`CpuMode`) at the start of a frame (`Plain` runs every
instruction).

## Chip interaction summary

| Producer | Consumer | Synchronization boundary |
|---|---|---|
| Main CPU | Video hardware | Scanline / VBlank interrupts and memory-mapped VRAM/register writes |
| Main CPU | Sound CPU / audio chips | Command latches catch up sound CPU / audio chips before latch writes |
| Sound CPU | FM / ADPCM / PSG / DAC | Register writes advance audio chip sample output to the current cycle |
| Main CPU | NVRAM / EEPROM / EAROM | Serialized into `battery()` (`CABS\x02`, a part per ROM set) alongside optional high-score RAM |
| Host input | Board I/O ports | Latched once at frame start before stepping any CPU |

## ROM sets: what an archive is, and where its ROMs are

Names are unreliable: MAME renames sets and revisions between versions, forks repack them, and
players mix split, merged and non-merged archives. A ROM's CRC-32 and size are not, and a zip
lists them in its central directory, so nothing is decompressed to compare them.

`cab_rom::rank_sets` takes the archive, its name, a `Catalog` and a `RomSource`. The catalog
holds every set (`all_rom_sets`), the clones and revisions MAME lists that are not sets of
their own (`Revision`: a base set with some ROMs swapped, played on the base set's board), and
the CRC-32s MAME lists where a manifest entry has none (`ListedCrc`). Both tables are
generated from MAME's drivers by `cabemu-dev mame-listed` (`crates/cab-drivers/src/mame_listed.rs`).

Each set that the archive is named for, or that its checksums show it to be, gets a
`Plan`: for each of its ROMs, the first of

1. a copy with its CRC-32 and size in the archive itself, in the set's own sub-folder first (as
   merged archives keep clones), then in its parent's and its BIOS's archive;
2. a copy with its name in those archives: of its size, or longer, when older sets have the
   chip dumped whole where MAME now lists its first part. Its first part is checked against the
   listed CRC-32 when it is read, and a copy that differs is loaded with a warning;
3. a copy with its CRC-32 and size in any other archive the source reaches.

Plans with every required ROM come first; among those, the ones that need no other archive (3),
then the one the archive is named for, then the fewest other dumps and other archives, then a
parent before a clone. `Console::load` tries them in that order, ROMs, disks and board, and
keeps the first that starts; when none does, the message names the best set's missing ROMs, or
why each set that was tried failed.

An archive that is not named for a set has to show by checksum that it is that set: file names such
as `1.bin`, and chips that many games share, show nothing. One of its ROMs has to be that game's
alone, and those found by checksum have to be half of the archive, or half of the set, or all that
the set's parent and BIOS do not have. A set that would also need ROMs from other archives (3) is
left out when the archive holds ROMs it does not use, or only one. `rank_entries` does all of this
from the directories; only the ROMs of the set that is started are decompressed.

When an archive is neither named for a set nor whole as one, it may be a modified version of a
game (a hack, a translation). At least half of the bytes of a set's required ROMs then have to be
in the archive itself, exactly; what the folder holds says nothing of the archive. The other ROMs
are the archive's own files with the set's name for the ROM, or with the same chip place on the
board (`12f` of `ffj_36.12f`, which many ROM files are named for), at the ROM's size. The set with
the most exact bytes is loaded with those, and `Console::modified` says what it is a modified
version of and how many ROMs differ.

The archives of step 3 are a `RomIndex`: every archive the source reaches, by its ROMs' CRC-32
and size, built only when a set cannot be completed without it. `DirRomSource` (the lab, the
developer tools) and the app (the standalone app, libretro's content folder) index a folder
once per process and list it again when its files, their sizes or times change, rereading only
the archives that changed. The files that a web page mounts are indexed the same way, so a page
mounts every archive the player picks (or all of a folder), in any layout, and the game loads
from them as it would on a desktop.


## Disks

A set's hard disks and CDs are CHD files, listed as MAME lists them (`DISK_IMAGE`,
`DISK_IMAGE_READONLY`): a `cab_rom::DiskDesc` gives the board's name for the drive (`region`,
MAME's `DISK_REGION` tag without the board's prefix, such as `"ata:0:hdd"` or `"cdrom"`), the
file's name, the SHA-1 and flags (`READONLY`, `OPTIONAL`, `NO_DUMP`). A family with disks keeps a
`SetDisks` table by shortname in its own crate and returns it from `disk_sets()`;
`cab_drivers::registry::all_disk_sets` joins them, and a clone without a list has its parent's.

The core opens no file. `Console::load` asks its `RomSource` to open each disk by its path under
the folder of the set's `.zip` (`<shortname>/<disk>.chd`, then `<parent>/<disk>.chd`), reads the
SHA-1 from the CHD header, prefers the listed disk, and refuses a set whose needed disk is not
there. `DirRomSource` opens files in a folder; the app opens them with `forge-app`'s
`CompanionFiles::open`, which libretro (the content folder) and WebAssembly (mounted files) share.

A board takes its disk's reader once, while it is made, and opens it with forge:

```rust
let hdd = rom_set.take_disk("ata:0:hdd").ok_or("no hard disk")?;
let disk = forge_disc::HardDisk::from_chd(hdd)?;                 // GDDD geometry, 512-byte sectors
let drive = forge_ata::AtaDrive::new(Some(Box::new(disk)), 0);  // task file, PIO, DMA, INTRQ

let cd = rom_set.take_disk("cdrom").ok_or("no CD")?;
let disc = forge_disc::Disc::from_chd(cd)?;                      // tracks, raw sectors, audio
```

Disks are never written. `forge-ata` keeps what a game writes in memory, over the image, in its
own savestate section (`ATA `), which the board saves with its other chips.

## Pictures, sound, and savestates

`cabemu-core` exposes RGBA8888 frames, stereo `i16` PCM audio, battery-backed
NVRAM/EEPROM bytes, and versioned `forge-state` savestates. See
[Savestates](savestates.md) for every section tag and version.
