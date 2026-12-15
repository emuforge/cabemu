# Savestates

How cabemu serializes and restores machine state with `forge-state`.

## File format and sections

Savestate files use `forge-state`'s standard `EMUFORG\x01` header (`pack` /
`unpack`), which binds the state to the emulator ID (`cabemu`), the canonical
parent game ID, and an FNV-1a integrity checksum.

Inside the payload, `cabemu-core` writes ordered, length-prefixed `forge-state`
sections so each subsystem evolves independently:

| Order | Tag | Version | Owning crate | Contents |
|---|---|---|---|---|
| 1 | `CORE` | 1 | `cabemu-core` | Frame counter, active driver ID, core settings snapshot, service/DIP latches, pointer/analog state, and low-pass filter state |
| 2 | `DRVR` | 1 | `cab-drivers` | Active arcade board driver state (CPUs, scheduler clocks, RAM, VRAM, palettes, sound chips, NVRAM, timers) |

Individual board drivers inside `DRVR` use their own versioned `forge-state`
subsections for CPUs, schedulers, video hardware, and sound chips.

## Save and load protocol

- **Save:** `cabemu-core` serializes `CORE` followed by `DRVR` into a
  deterministic little-endian byte stream with no host-dependent padding or
  pointers.
- **Load:** Before mutating live state, `forge-state::check` validates every
  section header and length, and `cabemu-core` verifies that the saved driver ID
  matches the loaded game. If validation fails or any section reports an error,
  loading aborts and returns a player-facing error without corrupting the live
  machine.
- **Battery / NVRAM safety:** Savestates capture live board NVRAM so rewind and
  slot reloads remain exact, while persistent `.sav` files on disk are only
  updated when NVRAM saving is enabled.

## Versioning and compatibility rules

- Each section carries an explicit integer version. New fields are appended
  under a bumped version while older versions remain readable with deterministic
  defaults.
- Unit tests (`the_saved_layout_of_...`) pin each section's `StateIo::probe`
  shape hash so unintended layout breaks fail CI immediately.
