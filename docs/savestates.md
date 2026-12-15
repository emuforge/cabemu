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
| 1 | `CORE` | 1 | `cabemu-core` | Active driver ID, frame counter, Hold-Start service counter, 4x `Autofire` counters, low-pass filter state, and `CoreSettings` snapshot |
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
| `CPS1` | 1 | `cab-drivers::cps1` | CPS-1 68000, Z80, YM2151, OKI6295, RAM, sound latches, dials, protections |
| `CPSV` | 1 | `cab-drivers::cps1::video` | CPS-A/B registers, GFXRAM, palette RAM, OBJ latch |
| `QSND` | 1 | `cab-drivers::cps1::qsound` | QSound HLE 16 PCM + 3 ADPCM voices, echo delay line, pan/register state |
| `E93C` | 1 | `cab-drivers::cps1::eeprom` | 93C46 Microwire EEPROM array and serial shift state |
| `M48T` | 1 | `cab-drivers::cps1::eeprom` | M48T35 32 KiB NVRAM and RTC latch state |
| `NGMV` | 1 | `cab-drivers::neogeo::board` | Neo Geo MVS 68000, Z80, YM2610, LSPC2, work/backup SRAM, watchdog, banking |
| `CPRT` | 1 | `cab-drivers::neogeo::prot` | Neo Geo cartridge protection state (`SMA`, `PVC`, `fatfury2`, `kof98`, `mslugx`, etc.) |
| `A892` | 1 | `cab-drivers::neogeo::prot` | `ALPHA-8921` / `PRO-CT0` Fatal Fury 2 protection shift state |
| `RTC ` | 1 | `cab-drivers::neogeo::rtc` | uPD4990A calendar/RTC shift registers and deterministic counter |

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
- **Battery / NVRAM safety:** Savestates capture live board NVRAM so rewind and
  slot reloads remain exact, while persistent `.sav` files on disk (`CABS\x01`
  format) are only updated when NVRAM or high-score saving is enabled.

## Versioning and compatibility rules

- Each section carries an explicit integer version. New fields are appended
  under a bumped version while older versions remain readable with deterministic
  defaults.
- Unit tests (`the_saved_layout_of_...`) pin serialized shapes and verify
  mid-run reload equivalence via `cabemu-dev reload`.
