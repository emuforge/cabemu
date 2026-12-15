# Features

cabemu has the
[base](https://github.com/emuforge/harness/blob/main/guides/commandments.md#the-base)
that every emuforge core has, and emulates 2D arcade hardware from the 1978
Golden Age through late-1990s 2D boards. **State** is *done*, *planned*, or
*not for this console* with the reason.

## The base

| Feature | State |
|---|---|
| Standalone app, `--core`, `forge-c` v0.2 C API, libretro, and WebAssembly | planned |
| A game from its `.zip` ROM set on the command line, and the base's options | planned |
| The menu overlay, from forge: pause, savestates, controls, settings, reset and quit | planned |
| Window and fullscreen, aspect ratio, VSync, frame rate on screen, screenshots | planned |
| Sound and volume | planned |
| Gamepads on up to 4 ports, plugged in at any time, and the keyboard | planned |
| Standard arcade fightstick button mapping, with every control remappable | planned |
| Battery-backed NVRAM and EEPROM persistence | planned |
| Ten savestate slots for each game, with pictures, and starting from a state | planned |
| Flat settings list persisted between runs and applied live where hardware allows | planned |
| Rewind and fast forward, from forge (stepped core) | planned |
| 3D picture options (internal resolution, widescreen hacks) | not for this console (2D arcade boards only) |
| Rumble | not for this console (standard 2D arcade cabinets lack gamepad rumble motors) |

## Arcade hardware and core settings

| Hardware / Setting | State |
|---|---|
| Split, merged, and non-merged `.zip` ROM sets with parent and BIOS fallback (`cab-rom`) | planned |
| Deterministic multi-CPU cycle scheduler, tilemap/sprite blitter, and audio mixer (`cab-sched`) | planned |
| Screen rotation and TATE mode (`Auto`, `0`, `90 CW`, `90 CCW`, `180`, `TATE`) | planned |
| Service / Test Mode input (`Service Button`, `Hold Start`, `Coin + Start`, `Off`) | planned |
| Region selection (`Auto`, `World`, `USA`, `Japan`, `Europe`), Free Play, Difficulty, and Hardware DIP Switches | planned |
| Save NVRAM / EEPROM (`On`, `Off`) and Save High Scores (`Off`, `On`) | planned |
| Analog, trackball, spinner, and light-gun sensitivity via `Console::set_pointer` and `Console::axes` | planned |
| Arcade low-pass filter (`Off`, `On`, zero-cost when off) | planned |
| Fast Boot / skip power-on self-test (`Off`, `On`, zero-cost when off) | planned |
| Golden Age classics (Space Invaders, Pac-Man, Galaga, Frogger, Donkey Kong, Centipede, Williams) | planned |
| Capcom CPS-1 (`m68000` + `z80` + `ym2151` + `oki6295`) | planned |
| SNK Neo Geo MVS (with built-in open-source BIOS and audited cartridge decryption) | planned |
| 16-bit and 1990s 2D families (CPS-2, CPS-3, Sega System 16/18/32, Konami, Cave, Toaplan, Taito, Irem, Psikyo, Midway) | planned |

## Extras

Shared emuforge extras plug into the app with zero performance cost when off:

| Extra | State |
|---|---|
| CPU Speed (`forge-extra-speed`: `100% (Stock)`, `125%`, `150%`, `200%`) | planned |
| Button Macros and Autofire (`forge-extra-autofire`: `Off`, `Slow`, `Medium`, `Fast` + 3P/3K/A+B/C+D combos) | planned |
| CRT shaders, cabinet bezels, artwork overlays, cheats, IPS patches, rollback netplay | out-of-core (not built initially; handled by frontends or future optional crates) |
