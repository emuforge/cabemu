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
   carry an audited `BSD-3-Clause`, `CC0-1.0`, `LGPL-2.1-or-later`, or
   `GPL-2.0-or-later` SPDX license header with zero non-commercial clauses.
   MAME's C++ core framework is not ported; cabemu uses its own Rust scheduler
   (`cab-sched`), ROM loader (`cab-rom`), and `forge-app` interface.
2. **Forbidden sources (zero code, zero consultation):** FinalBurn Neo (FBNeo),
   MAME 2003 / MAME 2003-Plus / MAME 2010, and Raine carry non-commercial
   restrictions incompatible with open source and emuforge's porting rules.
   Their source code is never read, referenced, or ported.
3. **Clean-room shared chips (`MPL-2.0` in `emuforge/forge`):** Standard CPUs
   (`forge-z80` including Z180/HD64180 mode, `forge-6502`, `forge-i8080`,
   `forge-mcs48`, `forge-mcs51`, `forge-m6800`, `forge-m6805`, `forge-m6809`,
   `forge-m68000`) and off-the-shelf sound/support chips (`forge-ym2149`,
   `forge-sn76489`, `forge-ym2413`, `forge-pokey`, `forge-ym2151`,
   `forge-oki6295`, `forge-ym2203`, `forge-ym2610`, `forge-ym2612`, `forge-opl`,
   `forge-qsound`, `forge-msm5205`, `forge-upd7759`, `forge-segapcm`,
   `forge-rf5c68`, `forge-ng-video`, `forge-ng-bios`) are
   written clean-room from public datasheets under `MPL-2.0` inside
   `emuforge/forge`.

## The base (audited MAME reference)

- **Project:** MAME (<https://github.com/mamedev/mame>)
- **Authors:** MAMEdev and contributors
- **License:** `GPL-2.0-or-later` overall; every consulted driver, device, and
  layout file listed below was individually verified as `BSD-3-Clause`,
  `CC0-1.0`, `LGPL-2.1-or-later`, or `GPL-2.0-or-later` (post-March-2016
  relicensing with all non-commercial restrictions removed). All are compatible
  with `GPL-3.0-or-later`.
- **Pinned release:** `mame0289` (MAME 0.289, annotated tag
  `d0b7160e54874fa58f553614db373d73100d5ecb`, commit
  `f34f02505e32c1993c6a782b6814232cbfc74e36`, 2026-07-30).
- **What is ported (Wave 1 and Wave 2):**

### Golden Age Z80 and 8080 boards (`crates/cab-drivers/src/golden/`)

- Space Invaders (`mw8080bw`):
  - `src/mame/midw8080/mw8080bw.cpp`, `mw8080bw.h`, `mw8080bw_v.cpp`,
    `mw8080bw_a.cpp`, `mw8080bw_a.h` (`BSD-3-Clause`)
  - `src/devices/machine/mb14241.cpp` (`BSD-3-Clause`)
  - `src/devices/sound/sn76477.h`, `sn76477.cpp` (`BSD-3-Clause`)
  - `src/mame/layout/invaders.lay` (`CC0-1.0`)
- Pac-Man and Ms. Pac-Man (`pacman`):
  - `src/mame/pacman/pacman.cpp`, `pacman_m.cpp`, `pacman_v.cpp` (`BSD-3-Clause`)
  - `src/devices/sound/namco.cpp` (`BSD-3-Clause`)
- Galaxian, Frogger, and Scramble (`galaxian`, `frogger`, `scramble`):
  - `src/mame/galaxian/galaxian.cpp`, `galaxian.h`, `galaxian_v.cpp`,
    `galaxian_a.cpp` (`BSD-3-Clause`)
- Galaga and Namco 06xx/51xx/54xx HLE (`galaga`):
  - `src/mame/namco/galaga.cpp`, `galaga.h`, `galaga_v.cpp`, `galaga_a.cpp`,
    `namco06.cpp`, `namco51.cpp`, `namco54.cpp`, `namcoio.cpp`,
    `starfield_05xx.cpp` (`BSD-3-Clause`)
- Shared discrete analog audio circuit models (Space Invaders, Galaxian,
  Galaga, Donkey Kong):
  - `src/devices/sound/discrete.h`, `disc_cls.h`, `disc_wav.h`, `disc_wav.hxx`,
    `disc_flt.hxx`, `disc_mth.hxx`, `disc_dev.hxx`, `disc_sys.hxx`
    (`BSD-3-Clause`)
  - `src/devices/machine/rescap.h` (`BSD-3-Clause`)

### Classic mixed-CPU boards (`crates/cab-drivers/src/classic/`)

- Donkey Kong (`dkong`):
  - `src/mame/nintendo/dkong.h`, `dkong.cpp`, `dkong_v.cpp`, `dkong_a.cpp`
    (`BSD-3-Clause`)
- Centipede (`centiped`):
  - `src/mame/atari/centiped.h`, `centiped.cpp`, `centiped_v.cpp` (`BSD-3-Clause`)
  - `src/devices/machine/er2055.cpp` (`BSD-3-Clause`)
- Williams 1st-Gen (`williams`):
  - `src/mame/williams/williams.h`, `williams.cpp`, `williams_m.cpp`,
    `williams_v.cpp`, `williamsblitter.h`, `williamsblitter.cpp` (`BSD-3-Clause`)
  - `src/mame/shared/williamssound.cpp` (`BSD-3-Clause`)
  - `src/devices/machine/6821pia.h`, `6821pia.cpp` (`BSD-3-Clause`)
  - `src/emu/digfx.h`, `tilemap.h`, `video/generic.cpp` (`BSD-3-Clause`)

### Capcom CPS-1 and CPS-1.5 QSound (`crates/cab-drivers/src/cps1/`)

- `src/mame/capcom/cps1.h`, `cps1.cpp`, `cps1_v.cpp`, `kabuki.cpp` (`BSD-3-Clause`)
- `src/devices/sound/qsoundhle.h`, `qsoundhle.cpp` (`BSD-3-Clause`)
- `src/devices/machine/upd4701.cpp` (`BSD-3-Clause`)
- `src/emu/romentry.h` (`BSD-3-Clause`)

### SNK Neo Geo MVS (`crates/cab-drivers/src/neogeo/`)

- `src/mame/snk/neogeo.cpp`, `neogeo.h`, `neogeo_spr.cpp`, `neopcb.cpp`
  (`BSD-3-Clause`)
- `src/devices/bus/neogeo/slot.cpp`, `cmc.cpp`, `cmc.h`, `prot_cmc.cpp`,
  `prot_cmc.h`, `pcm2.cpp`, `pcm2.h`, `prot_pcm2.cpp`, `prot_pcm2.h`,
  `sma.cpp`, `sma.h`, `prot_sma.cpp`, `prot_sma.h`, `pvc.cpp`, `pvc.h`,
  `prot_pvc.cpp`, `prot_pvc.h`, `kof2k2.cpp`, `kof2k2.h`, `prot_kof2k2.cpp`,
  `fatfury2.cpp`, `fatfury2.h`, `prot_fatfury2.cpp`, `prot_fatfury2.h`,
  `kof98.h`, `prot_kof98.cpp`, `mslugx.h`, `prot_mslugx.cpp`, `sbp.cpp`,
  `prot_misc.cpp`, `boot_misc.cpp`, `boot_kof2k2.cpp`, `boot_svc.cpp`,
  `boot_kof2k3.cpp`, `prot_kof2k3bl.cpp`, `boot_cthd.cpp`, `prot_cthd.cpp`,
  `boot_kof10th.cpp` (`BSD-3-Clause`)
- `src/devices/machine/alpha_8921.cpp`, `alpha_8921.h` (`BSD-3-Clause`)
- `src/lib/util/endianness.h`, `hashing.cpp` (`BSD-3-Clause`)

### Capcom CPS-2, Pre-CPS, Mitchell, and CPS-1 extras (`crates/cab-drivers/src/capcom/`)

- `src/mame/capcom/cps2.cpp`, `cps2crypt.cpp`, `cps1.h`, `cps1.cpp`,
  `cps1_v.cpp`, `cps1bl_5205.cpp`, `fcrash.cpp`, `fcrash.h`, `kenseim.cpp`
  (`BSD-3-Clause`)
- `src/mame/capcom/mitchell.cpp`, `kabuki.cpp`, `lwings.cpp`, `gng.cpp`,
  `sidearms.cpp`, `sidearms.h`, `sidearms_v.cpp`, `1943.cpp`, `1943.h`,
  `1943_v.cpp`, `commando.cpp`, `gunsmoke.cpp`, `blktiger.cpp`, `1942.cpp`,
  `1942.h`, `1942_v.cpp`, `srumbler.cpp`, `vulgus.cpp`, `exedexes.cpp`,
  `sonson.cpp`, `higemaru.cpp`, `egghunt.cpp`, `supduck.cpp` (`BSD-3-Clause`)
- `src/mame/capcom/tigeroad.cpp`, `tigeroad_v.cpp`, `tigeroad_spr.cpp`,
  `lastduel.cpp`, `bionicc.cpp`, `sf.cpp` (`BSD-3-Clause`)
- `src/devices/cpu/z80/tmpz84c011.cpp`, `src/devices/machine/mb89363b.cpp`,
  `3rdparty/ymfm/src/ymfm_opl.cpp` (`BSD-3-Clause`)

### Sega System 1/2, 16A/B, 18, 24, C/C2, E, and Super Scalers (`crates/cab-drivers/src/sega16/`)

- `src/mame/sega/segas16a.cpp`, `segas16b.cpp`, `system16.cpp`,
  `segas16b_isgsm.cpp`, `segas18.cpp`, `segas24.cpp`, `segahang.cpp`,
  `segaorun.cpp`, `segaxbd.cpp`, `segaybd.cpp`, `system1.cpp`, `system1.h`,
  `system1_v.cpp`, `segac2.cpp`, `segae.cpp` (`BSD-3-Clause`)
- `src/mame/sega/segaic16.cpp`, `segaic16.h`, `segaic16_m.cpp`,
  `segaic16_road.cpp`, `sega16sp.cpp`, `sega16sp.h`, `segaic24.cpp`,
  `segaic24.h`, `315_5195.cpp`, `315_5296.cpp`, `fd1089.cpp`, `fd1094.cpp`,
  `fd1094.h`, `mc8123.cpp`, `segacrpt_device.cpp`, `segaipt.h` (`BSD-3-Clause`)
- `src/devices/video/315_5313.cpp`, `315_5313.h`, `315_5124.cpp`
  (`BSD-3-Clause`)
- `src/devices/machine/i8255.cpp`, `z80pio.cpp`, `adc0804.cpp`, `adc0804.h`,
  `cxd1095.cpp`, `msm6253.cpp`, `upd4701.cpp` (`BSD-3-Clause`)
- `src/devices/sound/segapcm.h`, `segapcm.cpp`, `upd7759.cpp`, `ymopm.h`,
  `ymopm.cpp`, `ymfm_mame.h`, `3rdparty/ymfm/src/ymfm_opm.cpp` (`BSD-3-Clause`)

### Taito 68000 and Classic Z80/6809 boards (`crates/cab-drivers/src/taito/`)

- `src/mame/taito/taito_b.cpp`, `taito_b.h`, `taito_b_v.cpp`, `rastan.cpp`,
  `darius.cpp`, `opwolf.cpp` (`GPL-2.0-or-later`)
- `src/devices/machine/tc009xlvc.h`, `tc009xlvc.cpp` (`LGPL-2.1-or-later`)
- `src/mame/taito/taito_f2.cpp`, `taito_f2.h`, `taito_f2_v.cpp`, `taito_z.cpp`,
  `taito_z.h`, `taito_z_v.cpp`, `asuka.cpp`, `taito_x.cpp`, `taito_h.cpp`,
  `taito_h.h`, `taito_h_v.cpp`, `ninjaw.cpp`, `othunder.cpp`, `othunder.h`,
  `othunder_v.cpp`, `rbisland.cpp`, `volfied.cpp`, `warriorb.cpp`,
  `tc0100scn.cpp`, `tc0100scn.h`, `tc0480scp.cpp`, `tc0480scp.h`,
  `tc0280grd.cpp`, `tc0280grd.h`, `tc0110pcr.cpp`, `tc0110pcr.h`,
  `tc0360pri.cpp`, `tc0080vco.cpp`, `tc0150rod.cpp`, `tc0180vcu.cpp`,
  `tc0180vcu.h`, `pc080sn.cpp`, `pc090oj.cpp`, `taitoio.cpp`, `taitocchip.cpp`,
  `taitoipt.h`, `taito_l.cpp`, `tnzs.cpp`, `tnzs_video.h`, `tnzs_video.cpp`,
  `taitosj.h`, `taitosj.cpp`, `taitosj_m.cpp`, `taitosj_v.cpp`, `taitosjsec.h`,
  `taitosjsec.cpp`, `arkanoid.h`, `arkanoid.cpp`, `arkanoid_m.cpp`,
  `arkanoid_v.cpp`, `bublbobl.h`, `bublbobl.cpp`, `bublbobl_m.cpp`,
  `bublbobl_v.cpp`, `qix.h`, `qix.cpp`, `qix_m.cpp`, `qix_v.cpp`, `qix_a.cpp`,
  `roundup.cpp`, `tsamurai.h`, `tsamurai.cpp`, `tsamurai_v.cpp`, `superqix.h`,
  `superqix.cpp`, `superqix_v.cpp`, `lkage.cpp` (`BSD-3-Clause`)
- `src/mame/shared/taitosnd.cpp`, `taito68705.h`, `taito68705.cpp`
  (`BSD-3-Clause`)
- `src/devices/machine/mb8421.h`, `mb8421.cpp`, `upd4701.cpp` (`BSD-3-Clause`)
- `src/devices/video/x1_001.h`, `x1_001.cpp` (`BSD-3-Clause`)
- `src/devices/cpu/mcs48/mcs48.cpp` (`BSD-3-Clause`)
- `src/emu/emupal.h`, `emupal.cpp`, `tilemap.h`, `tilemap.cpp` (`BSD-3-Clause`)

## Others

- **emuforge/forge** (<https://github.com/emuforge/forge>): `MPL-2.0` shared
  CPUs (`forge-i8080`, `forge-z80`, `forge-6502`, `forge-mcs48`, `forge-mcs51`,
  `forge-m6800`, `forge-m6805`, `forge-m6809`, `forge-m68000`), sound chips
  (`forge-ym2149`, `forge-sn76489`, `forge-ym2151`, `forge-ym2203`,
  `forge-ym2413`, `forge-ym2610`, `forge-ym2612`, `forge-opl`, `forge-oki6295`,
  `forge-msm5205`, `forge-upd7759`, `forge-segapcm`, `forge-rf5c68`,
  `forge-qsound`, `forge-pokey`), `forge-ng-video`,
  `forge-ng-bios`, `forge-zip`, `forge-state`, `forge-app`, `forge-c`,
  `forge-libretro`, `forge-wasm`, `forge-sweep`, `forge-extra-speed`, and
  `forge-extra-autofire`.
- This software is based in part on the work of the Independent JPEG Group
  (through the `jpeg-encoder` crate, which writes screenshots).
