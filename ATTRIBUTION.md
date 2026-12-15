# Attribution

cabemu is a 2D arcade emulator in Rust licensed under `GPL-3.0-or-later`. It
combines clean-room `MPL-2.0` shared CPU, sound, and platform crates from
`emuforge/forge` with board drivers, ROM set manifests, custom ASIC logic, and
cartridge decryption audited from post-March-2016 MAME.

The authors of the projects below did the hardware preservation and research
that this emulator rests on. They have no part in cabemu: please report cabemu's
problems here, and not to them.

## Provenance and License Policy

1. **Audited MAME reference only:** Every MAME source file consulted for board
   drivers, ROM layouts, custom ASICs, or decryption MUST come from a pinned
   post-March-2016 release of [MAME](https://github.com/mamedev/mame) and MUST
   carry an audited `BSD-3-Clause` or `GPL-2.0-or-later` SPDX license header
   with zero non-commercial clauses. MAME's C++ core framework is not ported;
   cabemu uses its own Rust scheduler (`cab-sched`), ROM loader (`cab-rom`), and
   `forge-app` interface.
2. **Forbidden sources (zero code, zero consultation):** FinalBurn Neo (FBNeo),
   MAME 2003 / MAME 2003-Plus / MAME 2010, and Raine carry non-commercial
   restrictions incompatible with open source and emuforge's porting rules.
   Their source code is never read, referenced, or ported.
3. **Clean-room shared chips (`MPL-2.0` in `emuforge/forge`):** Standard CPUs
   (`forge-z80`, `forge-6502`, `forge-i8080`, `forge-mcs48`, `forge-m68000`,
   `forge-m6809`, `forge-arm7tdmi`) and off-the-shelf sound/support chips
   (`forge-ym2149`, `forge-sn76489`, `forge-ym2413`, `forge-pokey`,
   `forge-ym2151`, `forge-oki6295`, `forge-ym2203`, `forge-ym2610`,
   `forge-eeprom`, `forge-ng-video`, `forge-ng-bios`) are written clean-room
   from public datasheets under `MPL-2.0` inside `emuforge/forge`.

## The base (audited MAME reference)

- **Project:** MAME (<https://github.com/mamedev/mame>)
- **Authors:** MAMEdev and contributors
- **License:** `GPL-2.0-or-later` overall; consulted driver and device files
  individually verified as `BSD-3-Clause` or `GPL-2.0-or-later` (post-March-2016
  relicensing with all non-commercial restrictions removed). Both `BSD-3-Clause`
  and `GPL-2.0-or-later` are compatible with `GPL-3.0-or-later`.
- **Pinned release:** `mame0289` (MAME 0.289, annotated tag
  `d0b7160e54874fa58f553614db373d73100d5ecb`, commit
  `f34f02505e32c1993c6a782b6814232cbfc74e36`, 2026-07-30).
- **What is ported:** Wave 0 workspace scaffold and core infrastructure only
  (zero MAME code ported yet). Wave 1 board drivers and ROM manifests reference
  individually SPDX-audited `BSD-3-Clause` / `CC0-1.0` files from `mame0289`
  recorded here and in each family's `docs/hw/` page as each driver lands.

## Others

- **emuforge/forge** (<https://github.com/emuforge/forge>): `MPL-2.0` shared
  CPUs, sound chips, `forge-zip`, `forge-state`, `forge-app`, `forge-c`,
  `forge-libretro`, `forge-wasm`, `forge-sweep`, `forge-extra-speed`, and
  `forge-extra-autofire`.
- This software is based in part on the work of the Independent JPEG Group
  (through the `jpeg-encoder` crate, which writes screenshots).
