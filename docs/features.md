# Features

cabemu has the
[base](https://github.com/emuforge/harness/blob/main/guides/commandments.md#the-base)
that every emuforge core has, and emulates 2D arcade hardware from the 1978
Golden Age through late-1990s 2D boards. **State** is *done*, *planned*, or
*not for this console* with the reason.

## The base

| Feature | State |
|---|---|
| Standalone app, `--core`, `forge-c` v0.2 C API, libretro, and WebAssembly | done |
| A game from its `.zip` ROM set on the command line, and the base's options | done |
| The menu overlay, from forge: pause, savestates, controls, settings, reset and quit | done |
| A "How to play" page in the menu: each game's controls on a gamepad and what they do | done |
| Window and fullscreen, aspect ratio, VSync, frame rate on screen, screenshots | done |
| Sound and volume | done |
| Gamepads on up to 4 ports, plugged in at any time, and the keyboard | done |
| Standard arcade fightstick button mapping, with every control remappable | done |
| Battery-backed NVRAM and EEPROM persistence | done |
| Ten savestate slots for each game, with pictures, and starting from a state | done |
| Flat settings list persisted between runs and applied live where hardware allows | done |
| Rewind and fast forward, from forge (stepped core) | done |
| 3D picture options (internal resolution, widescreen hacks) | not for this console (2D arcade boards only) |
| Rumble | not for this console (standard 2D arcade cabinets lack gamepad rumble motors) |

## Arcade hardware and core settings

| Hardware / Setting | State |
|---|---|
| Split, merged, and non-merged `.zip` ROM sets in any mix, identified by their ROMs rather than their names, each ROM found in any archive of the folder (`cab-rom`) | done |
| Disks (CHDs) found next to the set: hard disks and CDs listed by name and SHA-1, never written (`cab-rom`, `forge-disc`, `forge-ata`) | loading done; no board reads one yet |
| Deterministic multi-CPU cycle scheduler, tilemap/sprite blitter, and audio mixer (`cab-sched`) | done |
| Screen rotation and TATE mode (`Auto`, `0`, `90 CW`, `90 CCW`, `180`, `TATE`) | done |
| Service / Test Mode input (`Service Button`, `Hold Start`, `Coin + Start`, `Off`) | done |
| Region selection (`Auto`, `World`, `USA`, `Japan`, `Europe`), Free Play, Difficulty, and Hardware DIP Switches | done |
| Save NVRAM / EEPROM (`On`, `Off`) and Save High Scores (`Off`, `On`) | done |
| Analog, trackball, spinner, and light-gun sensitivity via `Console::set_pointer` and `Console::axes` | done |
| The right stick shoots in Out Zone, whose cabinet shot the way the player walked: the stick's direction is set in the game's memory while it is pushed, and nothing is touched at rest (Right Stick Shoots, `On` by default) | done |
| Where the right stick aims, turns or is a second joystick, fire is on `R2` and the second button on `L2`, and touch screens show the `aim` layout (a joystick, an aiming stick and the game's buttons) | done |
| T-MEK as a cockpit game on a gamepad: the left stick drives and slides, the right stick turns | done |
| Missile Command's sight goes where either stick, the mouse or a finger points, and the board turns the trackball until it is there; Crystal Castles' ball is rolled by the stick, the D-pad, the mouse or a finger | done |
| Cabinets with several monitors drawn whole, side by side or one above the other, at their shape (`ArcadeDriver::monitors`) | done |
| Light guns aimed by stick position (circle-to-square, whole screen) or mouse, shared by every gun board (`cab-board` `gun`), with a per-player sight drawn over the output picture (Light-Gun Crosshair, `On` by default) | done |
| One gamepad layout for every driving game: wheel on Left Stick X, gas and brake on `R2`/`L2` (analog) and `A`/`B`, gears on `R1`/`L1`, a Low/High lever kept in savestates, extras on `X` then `Y` (`cab-board` `drive`) | done |
| Steering Dead Zone, Steering Range and Pedal Dead Zone settings for the driving layout, shown only for driving games and kept in savestates | done |
| Arcade low-pass filter (`Off`, `On`, zero-cost when off) | done |
| Fast Boot / skip power-on self-test (`Off`, `On`, zero-cost when off) | done |
| Golden Age classics (Space Invaders, Pac-Man, Ms. Pac-Man, Galaxian, Galaga, Frogger, Scramble, Donkey Kong, Centipede, Williams 1st-Gen) | done |
| Capcom CPS-1 and CPS-1.5 (`m68000` + `z80` + `ym2151` + `oki6295` + Kabuki + built-in QSound HLE) | done |
| SNK Neo Geo MVS (built-in open-source `forge-ng-bios` + audited `CMC42`/`CMC50`/`SMA`/`PCM2`/`PVC` ciphers) | done |
| Capcom CPS-2 (`forge-m68000` split Program/Data Space Feistel decryption + `forge-qsound` HLE) and Pre-CPS / Mitchell boards | done |
| Sega System 1/2, System 16A/B, System 18, System 24, System C/C2, System E, and Super Scalers (Hang-On, OutRun, X-Board, Y-Board) | done |
| Taito 68000 (F2, B, Z, Asuka, X, H, Rastan, Darius, Operation Wolf, Rainbow Islands, Volfied) and Classic Z80/6809 (L, TNZS, SJ, Arkanoid, Bubble Bobble, Qix) | done |
| Cave 1st-Gen 68000, Kaneko 16 / Snow Bros / EXPRO-02, Toaplan 1 / Raizing / GP9001, Video System, Dooyong, and Alpha68k (38 drivers) | done |
| Namco System 1/86, Namco 6809/Z80/8080 classics (Mappy, Rally-X, Gaplus, Pac-Land, Sky Kid, Baraduke, Warp & Warp), and SNK Pre-NeoGeo / SNK68 / Beast Busters / Prehistoric Isle / Lasso (14 drivers) | done |
| Expanded Golden Age completers, Bally Midway MCR 1/2/3/68k and Astrocade, Nintendo (DK Jr., DK3, Mario Bros., Popeye, Space Firebird), Phoenix / Naughty Boy / Crazy Climber, and Sega Vic Dual / Zaxxon / Turbo (27 drivers) | done |
| IGS PGM (`MC68000` + `Z80` + `ARM7TDMI` + `ICS2115` + built-in `forge-pgm-bios`), IGS011, Lord of Gun, and IQ-Block (4 drivers) | done |
| Konami 8-bit/16-bit classics, Bubble System (zero-BIOS HLE), Twin16, `K052109` 4-player beat-'em-ups (TMNT, Simpsons, X-Men, Sunset Riders, Vendetta), and `K056832` late-16-bit boards (68 drivers) | done |
| Irem M72/M90/M92/M107 + classic Z80/M6803, Seibu Kaihatsu Raiden/Raiden II/COP/classic 68000/Z80, and Toaplan 2 V25/HD647180X/GP9001 (39 drivers) | done |
| Data East DECO16, DEC0, DEC8, Karnov, mid-80s boards, and clean-room zero-BIOS DECO Cassette System (40 drivers) | done |
| NMK16 (real TLCS-90 `NMK004`), Jaleco MegaSystem 1 / Tetris Plus 2 / Cisco Heat / classic, Seta 1/2/Kiwame/ST0016, Technos Japan, Tecmo, and Nichibutsu (71 drivers) | done |
| Rare / Midway Killer Instinct and Killer Instinct 2 (`forge-mips3` R4600, DCS 2K sound, IDE hard disk CHD through `forge-ata`) | done |
| Gottlieb (Q*bert), Stern Berzerk and Nintendo Punch-Out!! / Super Punch-Out!! on two monitors (3 drivers) | done |
| Universal (Mr. Do!, Lady Bug, Do! Run Run), SNK 6502 (Vanguard and Fantasy speaking through `forge-hd38880`), UPL, Kyugo, Sun, Nihon System, Noma and Valadon (12 drivers) | done |
| Atari vector games: Asteroids, Lunar Lander, Tempest, Battlezone, Black Widow, Gravitar, Major Havoc, Star Wars and The Empire Strikes Back, on one vector monitor shared with other boards (6 drivers) | done |
| Atari raster games: Gauntlet, Marble Madness and System 1 on our own motherboard program, Paperboy and System 2, Food Fight, Klax, Toobin', Rampart, Pit-Fighter, Batman, Cyberball, Return of the Jedi, Primal Rage and T-MEK on the CAGE (22 drivers) | done |
| Cave CV1000 (SH-3 + YMZ770), Seibu SPI (386 + YMF271), Data East ARM (DECO32, 156, MLC), Metro / Imagetek and Gaelco / ESD 16-bit (21 drivers) | done |
| Sega G80 vector and raster, Cinematronics, Omega Race, Aztarac and Cosmic Chasm, with sound circuits solved from netlists (6 drivers) | done |
| Racing and sports: Pole Position, TX-1 and Buggy Boy, Super Off Road and the Leland boards, Top Speed, Taito's 68020 scalers, Lock-On, Cycle Warriors, Namco System FL, Sprint 1, 4 and 8 (12 drivers) | done |
| More golden-age boards (Missile Command, Crystal Castles, Exidy, Universal, 8080 boards, CVS, Kangaroo, Night Driver and others), more 1980s Taito, Namco, Sanritsu, Allumer and SunA boards, and more 1990s boards (Battletoads, Fuuki, Run and Gun, Unico, Jackie Chan and others) (86 drivers) | done |

## Extras

Shared emuforge extras plug into the core and app with zero performance cost when off:

| Extra | State |
|---|---|
| CPU Speed (`forge-extra-speed`: `100% (Stock)`, `125%`, `150%`, `200%`) | done |
| Button Macros and Autofire (`forge-extra-autofire`: `Off`, `Slow`, `Medium`, `Fast` + 3P/3K/A+B/C+D combos) | done |
| CRT shaders, cabinet bezels, artwork overlays, cheats, IPS patches, rollback netplay | out-of-core (not built initially; handled by frontends or future optional crates) |
