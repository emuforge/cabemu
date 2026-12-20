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
   Some MAME files thank the Raine team, or say that the driver began from Raine's (among
   them `exzisus.cpp`, `taito_h.cpp`, `volfied.cpp` and `raizing.cpp`). cabemu uses those
   MAME files under the license that MAME publishes them with, and never Raine itself.
3. **Clean-room shared chips (`MPL-2.0` in `emuforge/forge`):** Standard CPUs
   (`forge-z80` including Z180/HD64180 mode, `forge-6502`, `forge-i8080`,
   `forge-s2650`, `forge-mcs48`, `forge-mcs51`, `forge-m6800`, `forge-m6805`,
   `forge-m6809`, `forge-hd6309` including Konami 052001 mode, `forge-huc6280`,
   `forge-v30` V20/V25/V30/V33/V35, `forge-tlcs90`, `forge-deco16`,
   `forge-m68000`, `forge-arm7tdmi`, `forge-pic16c5x`, `forge-sh2`,
   `forge-m68020`, `forge-tms34010`, `forge-adsp21xx`, `forge-v60`,
   `forge-upd7725`, `forge-m37710`, `forge-mips3`) and off-the-shelf sound/support chips
   (`forge-ym2149`, `forge-sn76489`, `forge-ym2413`, `forge-pokey`,
   `forge-ym2151`, `forge-oki6295`, `forge-ym2203`, `forge-ym2610`,
   `forge-ym2612`, `forge-opl`, `forge-qsound`, `forge-msm5205`,
   `forge-upd7759`, `forge-segapcm`, `forge-rf5c68`, `forge-ymz280b`,
   `forge-namco-wsg`, `forge-hc55516`, `forge-hd38880`, `forge-vlm5030`, `forge-ics2115`,
   `forge-irem-ga20`, `forge-konami-snd`, `forge-x1-010`, `forge-es5505`,
   `forge-multipcm`, `forge-namco-c140`, `forge-namco-c352`, `forge-ymf278b`,
   `forge-ymf271`, `forge-ym2608`, `forge-eeprom`,
   `forge-ng-video`, `forge-ng-bios`, `forge-pgm-bios`) are written clean-room
   from public datasheets under `MPL-2.0` inside `emuforge/forge`.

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
- **What is ported (Wave 1, Wave 2, Wave 3, and Wave 4):**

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
  - `src/emu/video/resnet.cpp`, `src/lib/util/palette.cpp` (`BSD-3-Clause`), through
    `crates/cab-drivers/src/resnet.rs`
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
  `tc0360pri.cpp`, `tc0080vco.cpp`, `tc0150rod.cpp`, `tc0180vcu.cpp`, `tc0060dca.cpp`,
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

### Cave, Kaneko, Toaplan, Video System, Dooyong, and Alpha68k (`crates/cab-drivers/src/shmup16/`)

- Cave 1st-Gen and Atlus 68000 siblings:
  - `src/mame/atlus/cave.cpp`, `cave.h`, `cave_v.cpp`, `ohmygod.cpp`,
    `patapata.cpp` (`BSD-3-Clause`)
- Kaneko 16, Snow Bros, EXPRO-02, and siblings:
  - `src/mame/kaneko/hvyunit.cpp` (`LGPL-2.1-or-later`)
  - `src/mame/kaneko/kaneko16.cpp`, `kaneko16.h`, `kaneko16_v.cpp`,
    `kaneko_spr.cpp`, `kaneko_spr.h`, `kaneko_tmap.cpp`, `kaneko_tmap.h`,
    `kaneko_calc3.cpp`, `kaneko_calc3.h`, `kaneko_hit.cpp`, `kaneko_hit.h`,
    `kan_pand.cpp`, `kan_pand.h`, `kaneko_toybox.cpp`, `kaneko_toybox.h`,
    `kaneko_grap2.cpp`, `kaneko_grap2.h`, `kaneko_rlespr.cpp`,
    `kaneko_rlespr.h`, `expro02.cpp`, `galpanic.cpp`, `galpani3.cpp`,
    `snowbros.cpp`, `snowbros.h`, `snowbros_v.cpp`, `airbustr.cpp`,
    `sandscrp.cpp`, `djboy.cpp` (`BSD-3-Clause`)
- Toaplan 1, Raizing, and Early Toaplan:
  - `src/mame/toaplan/toaplan1.cpp`, `toaplan1.h`, `rallybik.cpp`,
    `rallybik.h`, `fireshrk.cpp`, `fireshrk.h`, `pipibibi.cpp`, `pipibibi.h`,
    `raizing.cpp`, `raizing.h`, `raizing_batrider.cpp`, `raizing_batrider.h`,
    `snowbro2.cpp`, `snowbro2.h`, `truxton2.cpp`, `truxton2.h`,
    `enmadaio.cpp`, `enmadaio.h`, `slapfght.cpp`, `slapfght.h`,
    `slapfght_m.cpp`, `slapfght_v.cpp`, `twincobr.cpp`, `twincobr.h`,
    `twincobr_m.cpp`, `twincobr_v.cpp`, `wardner.cpp`, `wardner.h`,
    `gp9001.cpp`, `gp9001.h`, `toaplan_bcu.cpp`, `toaplan_bcu.h`,
    `toaplan_fcu.cpp`, `toaplan_fcu.h`, `toaplan_scu.cpp`, `toaplan_scu.h`,
    `toaplan_dsp.cpp`, `toaplan_dsp.h`, `toaplan_video_controller.cpp`,
    `toaplan_video_controller.h`, `toaplan_txtilemap.cpp`,
    `toaplan_txtilemap.h`, `toaplan_coincounter.cpp`, `toaplan_coincounter.h`,
    `toaplipt.h` (`BSD-3-Clause`)
  - `src/mame/shared/taito68705.cpp`, `taito68705.h` (`BSD-3-Clause`)
  - `src/devices/cpu/z180/hd647180x.cpp`,
    `src/devices/cpu/tms320c1x/tms320c1x.cpp`, `tms320c1x.h` (`BSD-3-Clause`)
- Video System, Dooyong, and Alpha68k:
  - `src/mame/vsystem/pspikes.cpp`, `aerofgt.cpp`, `rpunch.cpp`, `f1gp.cpp`,
    `crshrace.cpp`, `taotaido.cpp`, `welltris.cpp`, `inufuku.cpp`,
    `vsystem_spr.cpp`, `vsystem_spr.h`, `vsystem_spr2.cpp`, `vsystem_spr2.h`,
    `vs920a.cpp`, `vs920a.h`, `vs9209.cpp`, `vs9209.h`, `vsystem_gga.cpp`,
    `vsystem_gga.h`, `mb60553.cpp`, `mb60553.h` (`BSD-3-Clause`)
  - `src/devices/video/k053936.cpp` (`BSD-3-Clause`)
  - `src/mame/dooyong/dooyong.cpp`, `dooyong_tilemap.cpp`, `dooyong_tilemap.h`
    (`BSD-3-Clause`)
  - `src/mame/alpha/alpha68k.cpp`, `alpha68k.h`, `alpha68k_v.cpp`,
    `alpha68k_i.cpp`, `alpha68k_n.cpp`, `meijinsn.cpp`, `ad_sound.cpp`,
    `ad_sound.h`, `alpha8201.cpp`, `alpha8201.h` (`BSD-3-Clause`)
  - `src/mame/shared/alpha68k_palette.cpp`, `alpha68k_palette.h`,
    `alpha68k_spr.cpp`, `alpha68k_spr.h` (`BSD-3-Clause`)

### Namco System 1/86, Namco Classics, and SNK Pre-NeoGeo (`crates/cab-drivers/src/namco_snk/`)

- Namco System 1, System 86, and 6809/Z80/8080 classics:
  - `src/mame/namco/nl_rallyx.cpp` (`CC0-1.0`)
  - `src/mame/namco/warpwarp_a.cpp`, `geebee.cpp` (`GPL-2.0-or-later`)
  - `src/mame/namco/namcos1.h`, `namcos1.cpp`, `namcos1_m.cpp`,
    `namcos1_v.cpp`, `c117.h`, `c117.cpp`, `namco_c116.h`, `namco_c116.cpp`,
    `namco_c123tmap.h`, `namco_c123tmap.cpp`, `namcos1_sprite.h`,
    `namcos1_sprite.cpp`, `namcos86.h`, `namcos86.cpp`, `namcos86_v.cpp`,
    `namco_cus4xtmap.h`, `namco_cus4xtmap.cpp`, `mappy.cpp`, `mappy_v.cpp`,
    `namcoio.cpp`, `rallyx.cpp`, `rallyx_v.cpp`, `gaplus.h`, `gaplus.cpp`,
    `gaplus_m.cpp`, `gaplus_v.cpp`, `pacland.cpp`, `skykid.cpp`,
    `baraduke.cpp`, `warpwarp.cpp`, `warpwarp_v.cpp` (`BSD-3-Clause`)
  - `src/mame/shared/timeplt_a.cpp` (`BSD-3-Clause`)
- SNK and Jaleco Pre-NeoGeo:
  - `src/mame/snk/snk.h`, `snk.cpp`, `snk_v.cpp`, `snk68.cpp`, `prehisle.cpp`,
    `bbusters.cpp`, `snk_bbusters_spr.h`, `snk_bbusters_spr.cpp`, `lasso.cpp`
    (`BSD-3-Clause`)
  - `src/mame/shared/alpha68k_spr.h`, `alpha68k_spr.cpp`, `alpha68k_palette.h`,
    `alpha68k_palette.cpp` (`BSD-3-Clause`)
- Shared Namco / SNK sound, machine, and core helpers:
  - `src/devices/sound/namco.cpp`, `n63701x.h`, `n63701x.cpp`, `snkwave.h`,
    `snkwave.cpp`, `sn76496.cpp`, `upd7759.h`, `upd7759.cpp` (`BSD-3-Clause`)
  - `src/devices/machine/74157.cpp`, `upd7004.h`, `upd7004.cpp` (`BSD-3-Clause`)
  - `src/emu/tilemap.h`, `tilemap.cpp`, `drawgfx.cpp`, `drawgfxt.ipp`,
    `video/generic.cpp`, `emupal.h`, `emupal.cpp`, `digfx.cpp` (`BSD-3-Clause`)

### Expanded Golden Age, Bally MCR/Astrocade, Nintendo, Phoenix, and Sega Classic (`crates/cab-drivers/src/classic_ext/`)

- Nintendo Extended (`dkong_ext`, `mario`, `popeye`, `spacefb`):
  - `src/mame/nintendo/dkong.h`, `dkong.cpp`, `dkong_v.cpp`, `dkong_a.cpp`,
    `mario.cpp`, `popeye.h`, `popeye.cpp`, `popeye_v.cpp`, `spacefb.cpp`
    (`BSD-3-Clause`)
- Phoenix, Pleiads, Naughty Boy, and Crazy Climber:
  - `src/mame/phoenix/pleiads.h`, `pleiads.cpp` (`GPL-2.0-or-later`)
  - `src/mame/phoenix/phoenix.h`, `phoenix.cpp`, `phoenix_v.cpp`,
    `phoenix_a.h`, `phoenix_a.cpp`, `naughtyb.h`, `naughtyb.cpp`,
    `naughtyb_v.cpp` (`BSD-3-Clause`)
  - `src/devices/sound/tms36xx.h`, `tms36xx.cpp`, `discrete.h`, `discrete.cpp`,
    `disc_cls.h`, `disc_dev.hxx`, `disc_flt.hxx`, `disc_wav.hxx`,
    `disc_mth.hxx`, `disc_sys.hxx` (`BSD-3-Clause`)
  - `src/devices/machine/rescap.h`, `src/emu/video/resnet.cpp` (`BSD-3-Clause`)
  - `src/mame/nichibutsu/cclimber.cpp`, `src/mame/shared/cclimber_a.h`,
    `cclimber_a.cpp` (`BSD-3-Clause`)
- Sega Classic (`vicdual`, `zaxxon`, `turbo`):
  - `src/mame/sega/vicdual.h`, `vicdual.cpp`, `vicdual_v.cpp`, `vicdual_a.cpp`,
    `zaxxon.h`, `zaxxon.cpp`, `zaxxon_v.cpp`, `zaxxon_a.cpp`, `turbo.h`,
    `turbo.cpp`, `turbo_v.cpp`, `turbo_a.cpp` (`BSD-3-Clause`)
- Bally Midway MCR 1/2/3/68k and Astrocade:
  - `src/mame/bally/mcr.cpp`, `mcr.h`, `mcr_m.cpp`, `mcr_v.cpp`, `mcr3.cpp`,
    `mcr3.h`, `mcr3_v.cpp`, `mcr68.cpp`, `mcr68.h`, `zwackery.cpp`,
    `astrocde.cpp`, `astrocde.h`, `astrocde_v.cpp`, `midway_sound.cpp`,
    `midway_sound.h`, `csd.cpp`, `csd.h` (`BSD-3-Clause`)
  - `src/mame/shared/ballysound.cpp`, `ballysound.h`, `s11c_bg.cpp`,
    `s11c_bg.h` (`BSD-3-Clause`)
  - `src/devices/sound/astrocde.cpp`, `astrocde.h`, `votrax.h` (`BSD-3-Clause`)
  - `src/devices/machine/6840ptm.cpp`, `6821pia.h`, `74259.cpp`,
    `src/emu/emumem_heu.cpp` (`BSD-3-Clause`)
- Wave 1 Family Completers (Galaxian/Scramble/Fast Freddie, Pac-Man/Pengo/Jr.
  Pac-Man, Williams Extended, Namco Dig Dug/Xevious/Bosconian, Midway 8080 B&W,
  Atari Millipede/Warlords):
  - `src/mame/galaxian/galaxian.cpp`, `galaxian_v.cpp`, `galaxian_a.cpp`,
    `scramble.cpp`, `scramble_m.cpp`, `scobra.cpp`, `fastfred.cpp`,
    `fastfred_v.cpp`, `galaxold_m.cpp`, `galaxold_v.cpp` (`BSD-3-Clause`)
  - `src/devices/sound/ay8910.cpp` and `dac.cpp` for speaker levels (`BSD-3-Clause`)
  - `src/mame/pacman/pacman.h`, `pacman.cpp`, `pacman_m.cpp`, `pacman_v.cpp`,
    `pacplus.cpp`, `jumpshot.cpp`, `pengo.cpp`, `jrpacman.cpp` (`BSD-3-Clause`)
  - `src/devices/machine/segacrpt_device.cpp`, `segacrpt_device.h`
    (`BSD-3-Clause`)
  - `src/mame/williams/williams.cpp`, `williams.h`, `williams_m.cpp`,
    `williams_v.cpp`, `williamsblitter.cpp`, `williamsblitter.h`,
    `src/mame/shared/williamssound.cpp`, `williamssound.h` (`BSD-3-Clause`)
  - `src/mame/namco/galaga.cpp`, `galaga.h`, `galaga_v.cpp`, `galaga_a.cpp`,
    `digdug.cpp`, `digdug.h`, `xevious.cpp`, `xevious.h`, `xevious_m.cpp`,
    `bosco.cpp`, `bosco.h`, `namco06.cpp`, `namco06.h`, `namco50.cpp`,
    `namco50.h`, `namco51.cpp`, `namco51.h`, `namco52.cpp`, `namco52.h`,
    `namco53.cpp`, `namco53.h`, `starfield_05xx.cpp`, `starfield_05xx.h`
    (`BSD-3-Clause`)
  - `src/mame/midw8080/8080bw.cpp`, `8080bw.h`, `8080bw_v.cpp`, `8080bw_a.cpp`,
    `mw8080bw.cpp`, `mw8080bw.h`, `mw8080bw_a.cpp` (`BSD-3-Clause`)
  - `src/mame/atari/centiped.cpp`, `centiped.h`, `centiped_v.cpp`
    (`BSD-3-Clause`)

### IGS PGM, IGS011, Lord of Gun, and IQ-Block (`crates/cab-drivers/src/igs/`)

- IGS PolyGame Master (PGM) and cartridge protections:
  - `src/mame/igs/pgm.cpp`, `pgm.h`, `igs023_video.cpp`, `igs023_video.h`,
    `pgmcrypt.cpp`, `pgmcrypt.h`, `igs012.cpp`, `igs012.h`, `igs022.cpp`,
    `igs022.h`, `igs025.cpp`, `igs025.h`, `igs027a.cpp`, `igs027a.h`,
    `igs028.cpp`, `igs028.h`, `pgmprot_orlegend.cpp`, `pgmprot_orlegend.h`,
    `pgmprot_igs025_igs012.cpp`, `pgmprot_igs025_igs012.h`,
    `pgmprot_igs025_igs022.cpp`, `pgmprot_igs025_igs022.h`,
    `pgmprot_igs025_igs028.cpp`, `pgmprot_igs025_igs028.h`,
    `pgmprot_igs027a_type1.cpp`, `pgmprot_igs027a_type1.h`,
    `pgmprot_igs027a_type2.cpp`, `pgmprot_igs027a_type2.h`,
    `pgmprot_igs027a_type3.cpp`, `pgmprot_igs027a_type3.h` (`BSD-3-Clause`)
- IGS011, Lord of Gun, and IQ-Block:
  - `src/mame/igs/igs011.cpp`, `igs011_video.cpp`, `igs011_video.h`,
    `igsmahjong.cpp`, `igsmahjong.h`, `lordgun.cpp`, `lordgun.h`,
    `lordgun_v.cpp`, `iqblock.cpp` (`BSD-3-Clause`)
  - `src/mame/shared/mahjong.h`, `src/mame/dataeast/decrmc3.cpp`, `decrmc3.h`
    (`BSD-3-Clause`)
  - `src/devices/machine/v3021.cpp`, `v3021.h`, `i8255.cpp`, `eeprom.cpp`,
    `src/devices/sound/ics2115.cpp`, `ics2115.h`, `ymopl.cpp`,
    `src/emu/video/generic.cpp` (`BSD-3-Clause`)

### Konami 8/16-Bit, Bubble System, K052109, and K056832 (`crates/cab-drivers/src/konami/`)

- Early 8-bit Z80, M6809, and Konami-1 boards (`kearly/`):
  - `src/mame/konami/timeplt.cpp`, `pooyan.cpp`, `tutankhm.cpp`,
    `tutankhm_v.cpp`, `junofrst.cpp`, `rocnrope.cpp`, `gyruss.cpp`,
    `megazone.cpp`, `pandoras.cpp`, `tp84.cpp`, `trackfld.cpp`,
    `trackfld_a.cpp`, `hyprolyb.cpp`, `hyperspt.cpp`, `circusc.cpp`,
    `yiear.cpp`, `mikie.cpp`, `sbasketb.cpp`, `pingpong.cpp`, `shaolins.cpp`,
    `gberet.cpp`, `k005849.cpp`, `jailbrek.cpp`, `finalizr.cpp`,
    `ironhors.cpp`, `scotrsht.cpp`, `kontest.cpp`, `mogura.cpp`, `konami1.cpp`,
    and corresponding `.h` headers + `konamipt.h` (`BSD-3-Clause`)
  - `src/mame/shared/timeplt_a.h`, `timeplt_a.cpp`, `src/emu/video/generic.cpp`
    (`BSD-3-Clause`)
- Mid-80s custom ASIC, Nemesis/Bubble System, Twin16, and WeCleMan (`kmid8/`):
  - `src/mame/konami/contra.cpp`, `combatsc.cpp`, `combatsc_v.cpp`,
    `flkatck.cpp`, `hcastle.cpp`, `fastlane.cpp`, `labyrunr.cpp`,
    `battlnts.cpp`, `bladestl.cpp`, `rockrage.cpp`, `jackal.cpp`,
    `ddribble.cpp`, `hexion.cpp`, `divebomb.cpp`, `nemesis.cpp`,
    `nemesis_v.cpp`, `twin16.cpp`, `twin16_v.cpp`, `wecleman.cpp`,
    `wecleman_v.cpp`, `k007121.cpp`, `k007342.cpp`, `k051733.cpp`, and
    corresponding `.h` headers (`BSD-3-Clause`)
  - `src/devices/sound/k005289.cpp`, `k007232.cpp`, `k051649.cpp`,
    `src/devices/machine/adc0804.cpp`, `74259.cpp` (`BSD-3-Clause`)
- K052109 and K056832 16-bit / 4-player families and shared chips (`chips/`,
  `k052109/`, `k056832/`):
  - `src/mame/konami/tmnt.cpp`, `tmnt2.cpp`, `xmen.cpp`, `gradius3.cpp`,
    `ultraman.cpp`, `simpsons.cpp`, `vendetta.cpp`, `aliens.cpp`,
    `parodius.cpp`, `surpratk.cpp`, `crimfght.cpp`, `thunderx.cpp`,
    `mainevt.cpp`, `ajax.cpp`, `88games.cpp`, `blockhl.cpp`, `bottom9.cpp`,
    `chqflag.cpp`, `rollerg.cpp`, `spy.cpp`, `moo.cpp`, `mystwarr.cpp`,
    `mystwarr.h`, `mystwarr_v.cpp`, `konamigx_m.cpp`, `konamigx_v.cpp`,
    `xexex.cpp`, `asterix.cpp`, `gijoe.cpp`, `lethal.cpp`, `dbz.cpp`,
    `bishi.cpp`, `konami_helper.h`, `konami_helper.cpp`, `k052109.cpp`,
    `k051960.cpp`, `k053244_k053245.cpp`, `k053246_k053247_k055673.h`,
    `k053246_k053247_k055673.cpp`, `k053250.cpp`, `k053251.cpp`,
    `k054156_k054157_k056832.cpp`, `k054338.h`, `k055555.h`, `k055555.cpp`,
    and corresponding `.h` headers (`BSD-3-Clause`)
  - `src/devices/video/k051316.cpp`, `src/devices/machine/eepromser.h`,
    `eepromser.cpp`, `src/devices/sound/k053260.cpp`, `k054539.cpp`,
    `upd7759.cpp` (`BSD-3-Clause`)

### Irem, Seibu Kaihatsu, and Toaplan V25/V30 (`crates/cab-drivers/src/irem_seibu/`)

- Irem NEC V30/V33/V35 and Classic Z80/M6803 (`irem_v30/`, `irem_z80/`):
  - `src/mame/irem/m72.cpp`, `m72.h`, `m72_v.cpp`, `m72_a.cpp`, `m72_a.h`,
    `m90.cpp`, `m90.h`, `m90_v.cpp`, `m92.cpp`, `m92.h`, `m92_v.cpp`,
    `m107.cpp`, `irem_cpu.cpp`, `irem_cpu.h`, `iremipt.h`, `m52.cpp`,
    `m57.cpp`, `m58.cpp`, `m62.cpp`, `m63.cpp`, `m80.cpp`, `vigilant.cpp`,
    `travrusa.cpp`, `olibochu.cpp`, `irem_a.cpp`, `irem_a.h` (`BSD-3-Clause`)
  - `src/devices/machine/mb8421.cpp`, `mb8421.h` (`BSD-3-Clause`)
- Seibu Kaihatsu V30/V33/COP and Classic 68000/Z80 (`seibu_v30/`, `seibu_classic/`):
  - `src/mame/seibu/raiden2.h`, `raiden2.cpp`, `raiden2_v.cpp`, `r2crypt.h`,
    `seibucop.h`, `seibucop.cpp`, `seibucop_cmd.ipp`, `seibucop_dma.ipp`,
    `seibu_crtc.h`, `seibu_crtc.cpp` (`LGPL-2.1-or-later`)
  - `src/mame/shared/seibusound.h`, `seibusound.cpp`, `src/mame/seibu/raiden.cpp`,
    `r2crypt.cpp`, `r2dx_v33.cpp`, `legionna.h`, `legionna.cpp`,
    `legionna_v.cpp`, `sei021x_sei0220_spr.h`, `sei021x_sei0220_spr.cpp`,
    `sei25x_rise1x_spr.h`, `sei25x_rise1x_spr.cpp`, `sei80bu.h`, `sei80bu.cpp`,
    `seibu_helper.h`, `seibu_helper.cpp`, `t5182.h`, `t5182.cpp`, `toki.cpp`,
    `bloodbro.cpp`, `cabal.cpp`, `dynduke.cpp`, `dcon.cpp`, `deadang.cpp`,
    `goodejan.cpp`, `stfight.cpp`, `stfight_dev.h`, `stfight_dev.cpp`,
    `airraid.cpp`, `airraid_dev.h`, `airraid_dev.cpp`, `panicr.cpp`, `wiz.cpp`,
    `kncljoe.cpp`, `mustache.cpp`, `darkmist.cpp`, `metlfrzr.cpp`
    (`BSD-3-Clause`)
- Toaplan 2 V25 / HD647180X / GP9001 (`toaplan_v30/`):
  - `src/mame/toaplan/dogyuun.cpp`, `fixeight.cpp`, `vfive.cpp`,
    `batsugun.cpp`, `kbash.cpp`, `ghox.cpp`, `tekipaki.cpp`,
    `toaplan_v25_tables.h` (`BSD-3-Clause`)

### Data East DECO16, DEC0/DEC8, and DECO Cassette (`crates/cab-drivers/src/dataeast/`)

- Classic 6502, DECO16, and DECO Cassette (`classic_cass/`):
  - `src/mame/dataeast/decocass.h`, `decocass.cpp`, `decocass_m.cpp`,
    `decocass_v.cpp`, `decocass_tape.cpp` (`GPL-2.0-or-later`)
  - `src/mame/dataeast/btime.cpp`, `deco222.cpp`, `decocpu7.cpp`,
    `decocpu6.cpp`, `progolf.cpp`, `liberate.h`, `liberate.cpp`,
    `liberate_v.cpp` (`BSD-3-Clause`)
- DEC0, DEC8, Karnov, mid-80s, and DECO16 68000 boards (`shared/`, `dec0_dec8/`,
  `deco16_68k/`):
  - `src/mame/dataeast/dec0.cpp`, `dec0_m.cpp`, `dec0_v.cpp`, `dec8.cpp`,
    `dec8_v.cpp`, `decbac06.cpp`, `decmxc06.cpp`, `deckarn.cpp`, `decrmc3.cpp`,
    `deco16ic.cpp`, `deco102.cpp`, `deco104.cpp`, `deco146.cpp`, `deco_ace.cpp`,
    `karnov.cpp`, `stadhero.cpp`, `actfancr.cpp`, `thedeep.cpp`, `brkthru.cpp`,
    `shootout.cpp`, `sidepckt.cpp`, `pcktgal.cpp`, `exprraid.cpp`,
    `kchamp.cpp`, `kchamp_v.cpp`, `metlclsh.cpp`, `compgolf.cpp`,
    `firetrap.cpp`, `kingofb.cpp`, `chanbara.cpp`, `bwing.cpp`, `cninja.cpp`,
    `cninja_v.cpp`, `cninja.h`, `rohga.cpp`, `cbuster.cpp`, `darkseal.cpp`,
    `dassault.cpp`, `boogwing.cpp`, `dietgo.cpp`, `funkyjet.cpp`,
    `lemmings.cpp`, `vaportra.cpp`, `supbtime.cpp`, `tumblep.cpp`,
    `tumbleb.cpp`, `madmotor.cpp`, `dblewing.cpp`, `sshangha.cpp`,
    `pktgaldx.cpp`, `dreambal.cpp`, and corresponding `.h` headers
    (`BSD-3-Clause`)
  - `src/mame/shared/decospr.cpp`, `decospr.h`, `src/devices/machine/mb8421.cpp`,
    `upd4701.cpp`, `74157.cpp`, `src/devices/sound/ay8910.h`, `ay8910.cpp`,
    `src/emu/video/resnet.cpp` (`BSD-3-Clause`)

### Mid-90s and Classic Families: NMK, Jaleco, Seta, Technos, Tecmo, Nichibutsu (`crates/cab-drivers/src/mid90s/`)

- NMK and Jaleco (`nmk_jaleco/`):
  - `src/mame/nmk/nmk16.cpp`, `nmk16.h`, `nmk16_v.cpp`, `nmk16spr.cpp`,
    `nmk16spr.h`, `nmk004.cpp`, `nmk004.h`, `nmk214.cpp`, `nmk214.h`,
    `nmk_irq.cpp`, `nmk_irq.h`, `cultures.cpp`, `ddealer.cpp`, `quizdna.cpp`,
    `quizpani.cpp`, `src/devices/machine/nmk112.cpp`, `nmk112.h`,
    `src/mame/shared/seibusound.cpp`, `seibusound.h` (`BSD-3-Clause`)
  - `src/mame/jaleco/megasys1.cpp`, `megasys1.h`, `megasys1_v.cpp`,
    `ms1_tmap.cpp`, `ms1_tmap.h`, `ms1_gatearray.cpp`, `ms1_gatearray.h`,
    `jalcrpt.cpp`, `jalcrpt.h`, `tetrisp2.cpp`, `tetrisp2.h`, `tetrisp2_v.cpp`,
    `jalblend.cpp`, `jalblend.h`, `cischeat.cpp`, `scudhamm.cpp`,
    `jaleco_road.cpp`, `jaleco_road.h`, `jaleco_zoomspr.cpp`,
    `jaleco_zoomspr.h`, `exerion.cpp`, `citycon.cpp`, `argus.cpp`, `argus.h`,
    `argus_v.cpp`, `psychic5.cpp`, `ginganin.cpp`, `momoko.cpp`,
    `aeroboto.cpp`, `blueprnt.cpp`, `homerun.cpp`, `dday.cpp`, `fcombat.cpp`,
    `skyfox.cpp` (`BSD-3-Clause`)
- Seta 1, Seta 2, Kiwame, and ST0016 (`seta/`):
  - `src/mame/seta/downtown.cpp`, `seta.cpp`, `seta2.cpp`, `kiwame.cpp`,
    `x1_012.h`, `x1_012.cpp`, `iox_hle.h`, `iox_hle.cpp`, `champbwl.cpp`,
    `srmp2.cpp`, `st0016.h`, `st0016.cpp`, `simple_st0016.cpp`, `speedatk.cpp`,
    `hanaawas.cpp`, `hanadojo.cpp`, `albazc.cpp`, `albazg.cpp`, `rmhaihai.cpp`,
    `vsmjtria.cpp` (`BSD-3-Clause`)
  - `src/devices/video/x1_001.h`, `x1_001.cpp`, `x1_020_dx_101.h`,
    `x1_020_dx_101.cpp`, `src/devices/sound/x1_010.h`, `x1_010.cpp`,
    `st0016.h`, `st0016.cpp`, `src/devices/machine/upd4701.h`, `upd4701.cpp`,
    `adc083x.h`, `adc083x.cpp` (`BSD-3-Clause`)
- Technos Japan (`technos/`):
  - `src/mame/technos/ddragon.h`, `ddragon.cpp`, `ddragon_v.cpp`,
    `chinagat.cpp`, `ddragon3.h`, `ddragon3.cpp`, `ddragon3_v.cpp`,
    `wwfsstar.cpp`, `shadfrce.cpp`, `blockout.cpp`, `renegade.cpp`,
    `matmania.cpp`, `xain.cpp`, `vball.cpp`, `spdodgeb.cpp`, `battlane.cpp`,
    `bogeyman.cpp`, `tagteam.cpp`, `mystston.cpp`, `dogfgt.cpp`, `ssozumo.cpp`,
    `src/mame/shared/taito68705.cpp` (`BSD-3-Clause`)
- Tecmo and Nichibutsu (`tecmo_nichibutsu/`):
  - `src/mame/nichibutsu/nb1412m2.cpp`, `nb1412m2.h`, `nb1414m4.cpp`,
    `nb1414m4.h` (`LGPL-2.1-or-later`)
  - `src/mame/nichibutsu/tubep.cpp`, `tubep.h`, `tubep_v.cpp`
    (`GPL-2.0-or-later`)
  - `src/mame/tecmo/gaiden.cpp`, `tecmo_mix.cpp`, `tecmo_mix.h`, `tecmo16.cpp`,
    `spbactn.cpp`, `tecmosys.cpp`, `tecmosys.h`, `tecmosys_m.cpp`,
    `tecmosys_v.cpp`, `tecmo.cpp`, `bombjack.cpp`, `solomon.cpp`,
    `tehkanwc.cpp`, `senjyo.cpp`, `wc90.cpp`, `wc90b.cpp`, `pbaction.cpp`,
    `tbowl.cpp`, `lvcards.cpp`, `src/mame/shared/tecmo_spr.cpp`, `tecmo_spr.h`
    (`BSD-3-Clause`)
  - `src/mame/nichibutsu/armedf.cpp`, `armedf.h`, `armedf_v.cpp`,
    `galivan.cpp`, `terracre.cpp`, `magmax.cpp`, `seicross.cpp`, `cop01.cpp`,
    `gomoku.cpp`, `gomoku_a.cpp`, `gomoku_a.h`, `wiping.cpp`, `wiping_a.cpp`,
    `wiping_a.h`, `clshroad.cpp`, `dacholer.cpp`, `src/emu/video/generic.cpp`,
    `resnet.cpp`, `src/devices/machine/74157.h` (`BSD-3-Clause`)

### Wave 4 32-Bit and Specialty Arcade Families (`crates/cab-{sh2,m68020,midway,namco32,v60}/`)

- Wave 4 SH-2 (`crates/cab-sh2/`):
  - `src/mame/capcom/cps3.cpp`, `cps3.h`, `cps3_a.cpp`, `cps3_a.h`
    (`BSD-3-Clause`)
  - The CPS-3 boot program (`cps3_bios.rs`) is ours. It rests on Hitachi's
    public SH7604 and SH-1/SH-2 manuals, on `cps3.cpp` for the hardware, and on
    what the games' own programs do at the boundary
    ([docs/hw/cps3-bios.md](docs/hw/cps3-bios.md)). Capcom's boot program was
    never disassembled, read or watched, and none of its bytes are in the
    repository. That cannot rule out that a value of ours equals one of its own
    where the hardware leaves one choice (the SH-2 reset vectors).
  - `src/mame/kaneko/suprnova.cpp`, `suprnova.h`, `suprnova_v.cpp`,
    `kaneko_rlespr.cpp`, `kaneko_rlespr.h` (`BSD-3-Clause`)
  - `src/mame/psikyo/psikyosh.cpp`, `psikyosh.h`, `psikyosh_v.cpp`,
    `psikyo4.cpp` (`BSD-3-Clause`)
- Wave 4 MC68020 (`crates/cab-m68020/`):
  - `src/mame/taito/taito_f3.cpp`, `taito_f3.h`, `taito_f3_v.cpp`,
    `taito_en.cpp`, `taito_en.h` (`BSD-3-Clause`)
  - `src/mame/itech/itech32.cpp`, `itech32.h`, `itech32_v.cpp` (`BSD-3-Clause`)
  - `src/mame/psikyo/psikyo.cpp`, `psikyo.h`, `psikyo_v.cpp`,
    `src/mame/capcom/cps1bl_pic.cpp`, `src/mame/misc/dreamwld.cpp`,
    `src/mame/metro/rabbit.cpp`, `src/mame/nmk/macrossp.cpp`,
    `macrossp_v.cpp` (`BSD-3-Clause`)
  - `src/devices/machine/eeprom.cpp`, `eepromser.cpp` (`BSD-3-Clause`): the 93C46
    programming times and READY/BUSY status that `taito_f3` turns on
- Wave 4 Midway, Exidy 440, and ArtMagic (`crates/cab-midway/`):
  - `src/mame/williams/midyunit.cpp`, `midyunit.h`, `midyunit_m.cpp`,
    `midyunit_v.cpp`, `midtunit.cpp`, `midtunit.h`, `midtunit_m.cpp`,
    `midtunit_v.cpp`, `midwunit.cpp`, `midwunit.h`, `midwunit_m.cpp`,
    `midxunit.cpp`, `midxunit_m.cpp`, `src/mame/shared/dcs.cpp`,
    `dcs.h`, `midwayic.cpp`, `midwayic.h` (`BSD-3-Clause`)
  - `src/mame/exidy/exidy440.cpp`, `exidy440.h`, `exidy440_v.cpp`,
    `exidy440_a.cpp`, `src/mame/misc/artmagic.cpp`, `artmagic.h`,
    `artmagic_v.cpp` (`BSD-3-Clause`)
  - `src/mame/rare/kinst.cpp` (`BSD-3-Clause`): the Killer Instinct board map,
    inputs, DIP switches, video and the upgrade kit's CPLD
- Wave 4 Namco 32-Bit and Reunion (`crates/cab-namco32/`):
  - `src/mame/namco/namcos2.cpp`, `namcos2.h`, `namcos2_v.cpp`,
    `namcos2_m.cpp`, `namcos2_sprite.cpp`, `namcos2_roz.cpp`,
    `namco_c116.cpp`, `namco_c123tmap.cpp`, `namco_c139.cpp`,
    `namco_c148.cpp`, `namco_c169roz.cpp`, `namco_c355spr.cpp`,
    `namco_c45road.cpp`, `namco65.cpp`, `namco68.cpp`, `namcomcu.cpp`,
    `namcona1.cpp`, `namcona1.h`, `namcona1_v.cpp`, `namconb1.cpp`,
    `namconb1_v.cpp`, `20pacgal.cpp`, `20pacgal.h`, `20pacgal_v.cpp`
    (`BSD-3-Clause`)
- Wave 4 V60/V70 and OPNA (`crates/cab-v60/`):
  - `src/mame/sega/segas32.cpp`, `segas32.h`, `segas32_v.cpp`,
    `segas32_m.cpp`, `s32comm.cpp`, `s32comm.h` (`BSD-3-Clause`; Ariane Fugmann wrote the
    link board model)
  - `src/mame/seta/ssv.cpp`, `ssv.h`, `ssv_v.cpp`, `st0020.cpp`
    (`BSD-3-Clause`)
  - `src/devices/sound/es5506.cpp` (`BSD-3-Clause`, Aaron Giles): the ES5506 compressed
    sample expansion
  - `src/mame/jaleco/ms32.cpp`, `ms32.h`, `ms32_v.cpp`, `ms32_sprite.cpp`,
    `jaleco_ms32_sysctrl.cpp`, `bnstars.cpp` (`BSD-3-Clause`)
  - `src/mame/vsystem/pipedrm.cpp`, `tail2nos.cpp`, `src/mame/snk/mechatt.cpp`
    (`BSD-3-Clause`)
- Wave 5 Gottlieb, Stern Berzerk and Punch-Out!! (`crates/cab-early80s/`):
  - `src/mame/gottlieb/gottlieb.cpp` (`BSD-3-Clause`, Fabrice Frances, Nicola Salmoria
    and Aaron Giles), `src/mame/shared/gottlieb_a.cpp` (`BSD-3-Clause`, Aaron Giles)
  - `src/devices/sound/sp0250.cpp` (`BSD-3-Clause`, Olivier Galibert): the SP0250 speech chip
  - `src/mame/nintendo/punchout.cpp` (`BSD-3-Clause`, Nicola Salmoria),
    `src/devices/machine/rp5c01.cpp` (`BSD-3-Clause`, Curt Coder), `rp5h01.cpp`
    (`BSD-3-Clause`, Nicola Salmoria): Super Punch-Out!!'s security board
  - `src/mame/stern/berzerk.cpp` (`BSD-3-Clause`, Zsolt Vasvari, Aaron Giles, R. Belmont
    and Jonathan Gevaryahu), `src/mame/shared/exidysound.cpp` (`BSD-3-Clause`, Aaron
    Giles): the 6840 effects
- Wave 5 Universal, Valadon, UPL, Kyugo, Sun and SNK 6502 (`crates/cab-mid80s/`):
  - `src/mame/universal/mrdo.cpp`, `mrdo_v.cpp`, `ladybug.cpp`, `ladybug_video.cpp`
    (`BSD-3-Clause`, Nicola Salmoria), `docastle.cpp` (`BSD-3-Clause`, Brad Oliver)
  - `src/mame/snk/snk6502.cpp`, `snk6502_v.cpp`, `snk6502_a.cpp` (`BSD-3-Clause`, Nicola Salmoria,
    Dan Boris; the circuit of the bomb by Derrick Renaud)
  - `src/mame/upl/ninjakd2.cpp` (`BSD-3-Clause`, Roberto Ventura, Leandro Dardini, Yochizo, Nicola
    Salmoria), `nova2001.cpp`, `nova2001_v.cpp` (`BSD-3-Clause`, Howie Cohen, Frank Palazzolo, Alex
    Pasadyn, David Haywood, Phil Stroffolino, Uki, Stephane Humbert), `xxmissio.cpp`
    (`BSD-3-Clause`, Uki)
  - `src/mame/orca/kyugo.cpp` (`BSD-3-Clause`, Ernesto Corvi)
  - `src/mame/sunelectronics/route16.cpp` (`BSD-3-Clause`, Zsolt Vasvari)
  - `src/mame/misc/freekick.cpp` (`BSD-3-Clause`, Tomasz Slanina, David Haywood)
  - `src/mame/cinematronics/jack.cpp` (`BSD-3-Clause`, Brad Oliver)
  - `src/mame/valadon/bagman.cpp`, `bagman.h`, `bagman_v.cpp` (`BSD-3-Clause`, Nicola Salmoria),
    `bagman_m.cpp` (`GPL-2.0+`, Jarek Burczynski): the board, and the equations of its PAL
  - `src/devices/video/mc6845.cpp` (`BSD-3-Clause`, Wilbert Pol, Nigel Barnes): when the CRTC's
    signals change
  - `src/devices/sound/sn76477.cpp` (`BSD-3-Clause`, Zsolt Vasvari, with thanks to Derrick Renaud):
    the SN76477
  - `src/devices/sound/disc_flt.hxx` (`BSD-3-Clause`, K.Wilkins): the filters of an explosion
  - `src/emu/video/resnet.cpp` (`BSD-3-Clause`, Couriersud): colours from resistors
  - The AY-3-8910's 16 levels are the table in Peter Sovietov's `ayumi`
    (<https://github.com/true-grue/ayumi>, MIT)
- Wave 5 Atari vector games (`crates/cab-atari-vector/`):
  - `src/devices/video/avgdvg.cpp` (`BSD-3-Clause`, Mathis Rosenhauer): the two generators
  - `src/mame/atari/asteroid.cpp`, `asteroid_m.cpp`, `tempest.cpp`, `bwidow.cpp` (`BSD-3-Clause`,
    Brad Oliver, Bernd Wiebelt, Allard van der Bas), `bzone.cpp`, `redbaron.cpp` (`BSD-3-Clause`,
    Brad Oliver, Nicola Salmoria), `mhavoc.cpp` (`BSD-3-Clause`, Mike Appolo), `starwars.cpp`,
    `starwars_m.cpp` (`BSD-3-Clause`, Steve Baines, Frank Palazzolo), `mathbox.cpp`
    (`BSD-3-Clause`, Eric Smith)
  - `src/mame/atari/asteroid_a.cpp` and `src/devices/sound/disc_*.hxx` (`BSD-3-Clause`,
    K.Wilkins, Derrick Renaud), `bzone_a.cpp`, `bwidow_a.cpp` (`BSD-3-Clause`, Couriersud): the
    discrete sound circuits
  - `src/devices/machine/er2055.cpp` (`BSD-3-Clause`, Aaron Giles)
  - `src/mame/layout/astdelux.lay`, `bzone.lay`, `redbaron.lay` (`CC0-1.0`): the coloured sheets
- Wave 5 Atari raster games (`crates/cab-atari/`):
  - `src/mame/atari/gauntlet.cpp`, `klax.cpp`, `toobin.cpp`, `xybots.cpp`, `vindictr.cpp`,
    `blstroid.cpp`, `atarigen.cpp`, `rampart.cpp`, `foodf.cpp`, `atarisy1.cpp`, `atarisy1_v.cpp`, `atarisy2.cpp`, `atarisy2_v.cpp`,
    `eprom.cpp`, `atarig1.cpp`, `atarig1_v.cpp`, `atarig42.cpp`, `atarig42_v.cpp`, `asic65.cpp`, `atarigt.cpp`, `atarigt_v.cpp`, `batman.cpp`, `thunderj.cpp`, `offtwall.cpp`,
    `skullxbo.cpp`, `badlands.cpp`, `badlands_v.cpp`, `badlands_m.cpp`, `cyberbal.cpp`
    (`BSD-3-Clause`, Aaron Giles),
    `atetris.cpp` (`BSD-3-Clause`, Zsolt Vasvari, Aaron Giles),
    `jedi.cpp` (`BSD-3-Clause`, Dan Boris, Aaron Giles),
    `cloak.cpp` (`BSD-3-Clause`, Dan Boris, Mirko Buffoni)
  - `src/mame/atari/atarimo.cpp`, `atarirle.cpp`, `atarivad.cpp`, `slapstic.cpp`, `atarijsa.cpp`,
    `atarisac.cpp`, `atariscom.cpp` (`BSD-3-Clause`, Aaron Giles): the motion objects, the VAD, the
    slapstic and the sound boards
  - `src/mame/shared/cage.cpp` (`BSD-3-Clause`, Aaron Giles): the CAGE sound board
  - `src/devices/machine/eeprompar.cpp` (`BSD-3-Clause`, Aaron Giles) and `x2212.cpp`
    (`BSD-3-Clause`, smf, Barry Rodewald): the
    parallel EEPROMs and the X2212
  - System 1's motherboard program and characters (`sy1code.rs`, `sy1os.rs`, `sy1service.rs`,
    `sy1font.txt`) are cabemu's own, written from what the cartridges call and read; the original
    was not disassembled or read, and none of its bytes are here (`docs/hw/wave5-atari-system1.md`)
- Wave 5 Cave CV1000 (`crates/cab-cv1k/`): the board (`src/mame/cave/cv1k.cpp`) and its
  blitter (`src/mame/cave/cv1k_v.cpp`, `cv1k_v.h`, `cv1k_v_in.ipp`, `cv1k_v_pixel.ipp`), BSD-3-Clause,
  David Haywood, Luca Elia and MetalliC; the YMZ770 (`src/devices/sound/ymz770.cpp`, `ymz770.h`),
  BSD-3-Clause, Olivier Galibert, R. Belmont and MetalliC; its AMM decoder
  (`src/devices/sound/mpeg_audio.cpp`, `mpeg_audio.h`), BSD-3-Clause, Olivier Galibert; the NAND
  flash (`src/devices/machine/nandflash.cpp`, `nandflash.h`), BSD-3-Clause, Raphael Nabet; the
  RTC-9701 (`src/devices/machine/rtc9701.cpp`, `rtc9701.h`), BSD-3-Clause, Angelo Salese and David
  Haywood. The blitter's timing in those files rests on buffi's measurements of the board
  (<https://buffis.com/docs/CV1000_Blitter_Research_by_buffi.pdf>).
- Wave 5 Seibu SPI (`crates/cab-spi/`):
  - `src/mame/seibu/seibuspi.cpp`, `seibuspi.h`, `seibuspi_v.cpp`, `seibuspi_m.cpp`
    (`BSD-3-Clause`; Ville Linde, hap, Nicola Salmoria): the boards' maps, inputs, video, the list of
    pens that blend, and the tile and sprite ciphers
  - `src/mame/seibu/seibu_helper.cpp`, `seibu_helper.h`: the ciphers' partial sums
  - `src/mame/seibu/sei25x_rise1x_spr.cpp` (`BSD-3-Clause`; Olivier Galibert, Angelo Salese, David
    Haywood, Tomasz Slanina, Nicola Salmoria, Ville Linde, hap): the sprite lists
  - `src/mame/seibu/seibu_crtc.cpp` (`LGPL-2.1+`, Angelo Salese): the CRTC's registers
  - `src/devices/machine/ds2404.cpp` (`BSD-3-Clause`, Aaron Giles): the clock chip's registers
  - `src/devices/machine/7200fifo.cpp` (`BSD-3-Clause`, hap): the FIFOs' flags
- Wave 5 1990s boards (`crates/cab-nineties/`):
  - `src/mame/rare/btoads.cpp` (`BSD-3-Clause`, Aaron Giles)
  - `src/mame/fuuki/fuukifg2.cpp` (`BSD-3-Clause`, Luca Elia, Paul Priest), `fuukifg3.cpp`
    (`BSD-3-Clause`, Paul Priest, David Haywood, Luca Elia), `fuukitmap.cpp` and `fuukispr.cpp`
    (`BSD-3-Clause`, Luca Elia, David Haywood)
  - `src/mame/konami/rungun.cpp` (`BSD-3-Clause`, R. Belmont), `tmnt2.cpp`
    (`BSD-3-Clause`, Nicola Salmoria)
  - `src/mame/misc/mcatadv.cpp` (`BSD-3-Clause`, Paul Priest, David Haywood) and the registers of
    `src/devices/video/tmap038.cpp` (`BSD-3-Clause`, Luca Elia, Paul Priest, David Haywood)
  - `src/mame/gottlieb/exterm.cpp` (`BSD-3-Clause`, Alex Pasadyn, Zsolt Vasvari, Aaron Giles) and
    the pin. 5 board of `src/mame/shared/gottlieb_a.cpp` (`BSD-3-Clause`, Aaron Giles)
  - `src/mame/taito/slapshot.cpp`, `slapshot_v.cpp` (`BSD-3-Clause`, David Graves), `gunbustr.cpp`
    (`BSD-3-Clause`, Bryan McPhail, David Graves), the registers of the TC0640FIO and TC0510NIO in
    `taitoio.cpp` (`BSD-3-Clause`, Nicola Salmoria) and the timing of `src/devices/machine/adc0808.cpp` (`BSD-3-Clause`, Dirk Best)
  - `src/mame/unico/unico.cpp` (`BSD-3-Clause`, Luca Elia), `drgnmst.cpp`, `drgnmst_v.cpp`
    (`BSD-3-Clause`, David Haywood), `silkroad.cpp` (`BSD-3-Clause`, David Haywood, R. Belmont)
  - `src/mame/suna/suna16.cpp`, `suna16_v.cpp` (`BSD-3-Clause`, Luca Elia)
  - `src/mame/sunelectronics/shangha3.cpp` (`BSD-3-Clause`, Nicola Salmoria)
  - `src/mame/capcom/cbasebal.cpp` (`BSD-3-Clause`, Nicola Salmoria)
  - `src/mame/dataeast/battlera.cpp` (`BSD-3-Clause`, Bryan McPhail) and the direct colour table of
    `src/devices/video/huc6260.cpp` (`BSD-3-Clause`, Wilbert Pol)
  - `src/mame/excellent/gcpinbal.cpp` (`BSD-3-Clause`, David Graves, R. Belmont, David Haywood),
    `aquarium.cpp` and `excellent_spr.cpp` (`BSD-3-Clause`, David Haywood), and
    `src/devices/sound/es8712.cpp` (`BSD-3-Clause`, Quench, David Graves, R. Belmont)
  - `src/mame/kaneko/jchan.cpp` (`BSD-3-Clause`, David Haywood)
  - `src/mame/playmark/playmark.cpp`, `playmark_v.cpp` (`BSD-3-Clause`, Nicola Salmoria, Pierpaolo
    Prazzoli, Quench), `sslam.cpp`, `sslam_v.cpp` (`BSD-3-Clause`, Pierpaolo Prazzoli, Quench)
  - `src/mame/f32/silvmil.cpp` (`BSD-3-Clause`, David Haywood) and the bootleg sprites of
    `src/mame/shared/decospr.cpp` (`BSD-3-Clause`, Bryan McPhail, David Haywood)
  - `src/mame/edevices/stlforce.cpp` (`BSD-3-Clause`, David Haywood) and `edevices.cpp`
    (`BSD-3-Clause`, Pierpaolo Prazzoli, David Haywood)
  - `src/mame/misc/policetr.cpp`, `policetr_v.cpp` (`BSD-3-Clause`, Aaron Giles) and the Bt481 of
    `src/devices/video/bt48x.cpp` (`BSD-3-Clause`, Dirk Best)
- Wave 5 Data East ARM boards (`crates/cab-deco32/`):
  - `src/mame/dataeast/captaven.cpp`, `fghthist.cpp`, `fghthist_v.cpp`, `deco_ace.cpp`,
    `deco156.cpp`, `deco16ic.cpp`, `hvysmsh.cpp`, `deco_mlc.cpp`, `deco_mlc_v.cpp`,
    `dragngun.cpp` (`BSD-3-Clause`, Bryan McPhail)
  - `src/mame/dataeast/simpl156.cpp`, `backfire.cpp`, `deco104.cpp` (`BSD-3-Clause`,
    David Haywood)
  - `src/mame/dataeast/deco146.cpp` (`BSD-3-Clause`, David Haywood, Charles MacDonald)
  - `src/mame/shared/decospr.cpp` (`BSD-3-Clause`, Bryan McPhail, David Haywood)
  - `src/mame/dataeast/decocrpt.cpp` (`BSD-3-Clause`, Nicola Salmoria)
  - `src/mame/dataeast/deco_irq.cpp`, `src/devices/sound/lc7535.cpp`,
    `src/devices/machine/adc0808.cpp` (`BSD-3-Clause`, Dirk Best)
  - `src/mame/shared/namco_c355spr.cpp` (`BSD-3-Clause`, David Haywood, Phil Stroffolino,
    Bryan McPhail)
  - `src/mame/shared/decobsmt.cpp` (`BSD-3-Clause`, R. Belmont): Tattoo Assassins' sound
    board; `src/devices/sound/bsmt2000.cpp` (`BSD-3-Clause`, Aaron Giles): the BSMT2000's
    pins. Its program is not used, and was not read
- Wave 5 Metro and Imagetek (`crates/cab-metro/`):
  - `src/mame/metro/metro.cpp`, `metro.h`, `metro_v.cpp` (`BSD-3-Clause`, Luca Elia and
    David Haywood): the boards, their ports and DIP switches, ROM sets and sound
  - `src/mame/metro/hyprduel.cpp` (`BSD-3-Clause`, Luca Elia and Hau): Technosoft's two boards
  - `src/devices/video/imagetek_i4100.cpp` (`BSD-3-Clause`, Luca Elia, David Haywood and
    Angelo Salese): the Imagetek I4100, I4220 and I4300
  - `src/devices/sound/es8712.cpp` (`BSD-3-Clause`, Quench, David Graves and R. Belmont)
- Wave 5 Gaelco and ESD 16-bit (`crates/cab-gaelco/`):
  - `src/mame/gaelco/gaelco.cpp`, `gaelco.h`, `gaelco_v.cpp`, `gaelcrpt.cpp`,
    `xorworld.cpp` (`BSD-3-Clause`, Manuel Abadia)
  - `src/mame/gaelco/wrally.cpp`, `gaelco_wrally_sprites.cpp` (`BSD-3-Clause`, Manuel Abadia,
    Mike Coates, Nicola Salmoria, Miguel Angel Horna, Luca Elia, David Haywood)
  - `src/mame/gaelco/gaelco_ds5002fp.cpp` (`BSD-3-Clause`, David Haywood): the DS5002FP's wiring. The
    chip itself is forge's
  - `src/mame/gaelco/glass.cpp`, `targeth.cpp`, `gaelco2.cpp`, `gaelco2.h`, `gaelco2_m.cpp`,
    `gaelco2_v.cpp`, `src/devices/sound/gaelco.cpp`, `gaelco.h` (`BSD-3-Clause`, Manuel
    Abadia, David Haywood)
  - `src/mame/gaelco/thoop2.cpp` (`BSD-3-Clause`, Manuel Abadia, Peter Ferrie, David Haywood)
  - `src/mame/gaelco/blmbycar.cpp` (`BSD-3-Clause`, Luca Elia)
  - `src/mame/misc/esd16.cpp` (`BSD-3-Clause`, Luca Elia, David Haywood),
    `src/mame/shared/decospr.cpp` (`BSD-3-Clause`, Bryan McPhail, David Haywood)
- Wave 5 Sega G80, Cinematronics and other vector boards (`crates/cab-vector/`):
  - `src/mame/sega/segag80v.cpp`, `segag80v.h`, `segag80v_v.cpp`, `segag80.cpp`, `segag80r.cpp`,
    `segag80r_v.cpp`, `segag80r_a.cpp`, `segaspeech.cpp`, `segausb.cpp` (`BSD-3-Clause`, Aaron
    Giles): Sega's G80 boards, their inputs, video, sound and ROM sets
  - `src/mame/sega/segag80_m.cpp` (`BSD-3-Clause`, Aaron Giles and Mike Balfour): the security chips
  - `src/devices/machine/segacrpt_device.cpp` (`BSD-3-Clause`, Nicola Salmoria and David Haywood): the
    315-5028
  - `src/devices/sound/tms36xx.cpp` (`BSD-3-Clause`, Juergen Buchmueller): the TMS3617
  - `src/devices/cpu/ccpu/ccpu.cpp`, `src/mame/cinematronics/cinemat.cpp`, `cinemat_v.cpp` and
    `cinemat_a.cpp` (`BSD-3-Clause`, Aaron Giles, after Zonn Moore's documentation): the CCPU and its
    boards
  - `src/mame/sega/nl_*.cpp` and `src/mame/cinematronics/nl_*.cpp` (`CC0-1.0`, Aaron Giles): the
    netlists of the sound circuits, which `src/netlists/` has in another form; the models of their
    parts follow the parts' data sheets
  - `src/mame/layout/{starcas,armora,tailg,solarq,barrier,warrior,sundance,wotw,omegrace}.lay`
    (`CC0-1.0`): the coloured sheets
  - `src/mame/bally/omegrace.cpp` (`BSD-3-Clause`, Bernd Wiebelt): Omega Race
  - `src/mame/alliedleisure/aztarac.cpp` and `src/mame/cinematronics/cchasm.cpp` (`BSD-3-Clause`,
    Mathis Rosenhauer): Aztarac and Cosmic Chasm
  - `src/devices/machine/6840ptm.cpp` (`BSD-3-Clause`, James Wallace): what starts an MC6840's count
  - `src/devices/sound/ay8910.cpp` (`BSD-3-Clause`, Couriersud): the AY-3-8910's levels
- Wave 5 racing and sports boards (`crates/cab-racers/`):
  - `src/mame/namco/polepos.cpp`, `polepos_v.cpp` (`BSD-3-Clause`, Ernesto Corvi, Juergen
    Buchmueller, Alex Pasadyn, Aaron Giles, Nicola Salmoria), `polepos_a.cpp` (`BSD-3-Clause`,
    Derrick Renaud), `namco06.cpp`, `namco51.cpp` (`BSD-3-Clause`, Mike Harris, Aaron Giles),
    `namco52.cpp`, `namco53.cpp`, `namco54.cpp` (`BSD-3-Clause`, Aaron Giles): Pole Position's
    boards and what their custom chips are told
  - `src/devices/sound/namco.cpp` (`BSD-3-Clause`, Nicola Salmoria, Aaron Giles): its voices;
    `src/devices/machine/adc0804.cpp` (`BSD-3-Clause`, AJR): its pedals
  - `src/mame/tatsumi/tx1.cpp`, `tx1.h`, `tx1_a.cpp`, `tx1_m.cpp` and `tx1_v.cpp` (`BSD-3-Clause`,
    Philip Bennett): TX-1, Buggy Boy and their arithmetic units; `src/emu/video/resnet.cpp`
    (`BSD-3-Clause`, Couriersud): what a TTL output gives into a resistor
  - `src/mame/cinematronics/leland.cpp`, `leland.h`, `leland_m.cpp`, `leland_a.cpp`, `leland_a.h`
    (`BSD-3-Clause`, Aaron Giles, Paul Leaman) and `leland_v.cpp` (`BSD-3-Clause`, Aaron Giles):
    Cinematronics' and Leland's boards; `src/devices/sound/ay8910.cpp` (`BSD-3-Clause`, Couriersud): what an
    AY-3-8910's output conducts; `src/devices/sound/dac.cpp` (`BSD-3-Clause`, smf): the DACs' levels
  - `src/mame/taito/superchs.cpp`, `superchs_v.cpp`, `undrfire.cpp`, `undrfire_v.cpp` and `groundfx.cpp`
    (`BSD-3-Clause`, Bryan McPhail, David Graves): Taito's 68020 boards
  - `src/mame/taito/topspeed.cpp` (`BSD-3-Clause`, David Graves) and `pc080sn.cpp` (`BSD-3-Clause`,
    Nicola Salmoria): Top Speed
  - `src/mame/tatsumi/lockon.cpp`, `lockon.h` and `lockon_v.cpp` (`BSD-3-Clause`, Philip Bennett): Lock-On
  - `src/mame/tatsumi/cyclwarr.cpp`, `tatsumi.cpp` and `tzbx15_sprites.cpp` (`BSD-3-Clause`, Bryan
    McPhail, Angelo Salese) and `src/devices/machine/cxd1095.cpp` (`BSD-3-Clause`, AJR): Tatsumi's
    ABA-011 board
  - `src/mame/namco/namcofl.cpp` (`BSD-3-Clause`, R. Belmont, ElSemi) and `namco_c169roz.cpp`
    (`BSD-3-Clause`, David Haywood, Phil Stroffolino): Namco System FL and its C169, and the map and
    wiring of its C75. The stand-in for the C75 (`namcofl_c75.rs`) rests on that and on Final Lap R's and
    Speed Racer's own i960 programs; the C75's program was neither read nor watched, in the chip or in
    MAME
  - `src/mame/misc/amspdwy.cpp` (`BSD-3-Clause`, Luca Elia): American Speedway
  - `src/mame/atari/sprint4.cpp` (`BSD-3-Clause`, Stefan Jokisch) and `sprint4_a.cpp` (`BSD-3-Clause`,
    Derrick Renaud): Sprint 4
  - `src/mame/atari/sprint2.cpp` (`BSD-3-Clause`, Mike Balfour) and `sprint2_a.cpp` (`BSD-3-Clause`,
    Hans Andersson): Sprint 1
  - `src/mame/atari/sprint8.cpp` (`BSD-3-Clause`, Stefan Jokisch) and `sprint8_a.cpp` (`BSD-3-Clause`,
    Derrick Renaud): Sprint 8
- Wave 5 More golden-age boards (`crates/cab-golden2/`):
  - `src/mame/sunelectronics/kangaroo.cpp` (`BSD-3-Clause`, Ville Laitinen, Aaron Giles) and
    `arabian.cpp` (`BSD-3-Clause`, Dan Boris)
  - `src/mame/exidy/exidy.cpp`, `victory.cpp`, `victory_v.cpp` and `src/mame/shared/exidysound.cpp`
    (`BSD-3-Clause`, Aaron Giles)
  - `src/mame/exidy/circus.cpp`, `circus_v.cpp` and `circus_a.cpp` (`BSD-3-Clause`, Mike Coates), with
    the coloured sheets of `src/mame/layout/circus.lay` and `crash.lay` (`CC0-1.0`)
  - `src/mame/exidy/starfire.cpp`, `starfire_v.cpp` (`BSD-3-Clause`, Dan Boris, Olivier Galibert,
    Aaron Giles, Ryan Holtz) and `nl_starfire.cpp` (`BSD-3-Clause`, Ryan Holtz)
  - `src/mame/midw8080/8080bw.cpp`, `8080bw_v.cpp`, `8080bw_a.cpp` (`BSD-3-Clause`, Nicola Salmoria,
    Tormod Tjaberg, Mirko Buffoni, Lee Taylor, Valerio Verrando, Zsolt Vasvari, Aaron Giles, Jonathan
    Gevaryahu, hap, Robbbert), `mw8080bw.cpp`, `mw8080bw_v.cpp` and `mw8080bw_a.cpp` (`BSD-3-Clause`,
    the first six of them, and Derrick Renaud)
  - `src/mame/nintendo/n8080.cpp` and `n8080_a.cpp` (`BSD-3-Clause`, Pierpaolo Prazzoli)
  - `src/mame/nintendo/mmagic.cpp` (`GPL-2.0-or-later`, Dirk Best)
  - `src/mame/universal/cosmic.cpp` and `cosmic_v.cpp` (`BSD-3-Clause`, Nicola Salmoria, Lee Taylor)
  - `src/mame/universal/cheekyms.cpp` (`BSD-3-Clause`, Lee Taylor, Chris Moore), `cheekyms_a.cpp`
    (`BSD-3-Clause`, Vas Crabb) and `nl_cheekyms.cpp` (`CC0-1.0`, Vas Crabb)
  - `src/devices/sound/disc_wav`, `disc_flt`, `disc_mth` and `disc_dev` (`.hxx` and `.h`,
    `BSD-3-Clause`, K. Wilkins, Derrick Renaud, Frank Palazzolo, Couriersud): the parts of the analog
    sounds
  - `src/mame/atari/missile.cpp` and `ccastles.cpp` (`BSD-3-Clause`, Aaron Giles)
  - `src/mame/atari/sbrkout.cpp` and `nitedrvr.cpp` (`BSD-3-Clause`, Mike Balfour), `nitedrvr_a.cpp`
    (`BSD-3-Clause`, Derrick Renaud), `firetrk.cpp` (`BSD-3-Clause`, Phil Stroffolino) and
    `firetrk_a.cpp` (`BSD-3-Clause`, K. Wilkins, Derrick Renaud), with the coloured sheets of
    `src/mame/layout/sbrkout.lay` and `superbug.lay` (`CC0-1.0`)
  - `src/mame/misc/cvs.cpp` (`BSD-3-Clause`, Mike Coates, Couriersud), `src/devices/machine/s2636.cpp`
    (`BSD-3-Clause`, Vas Crabb) and the TMS5100's tables of `src/devices/sound/tms5110r.hxx`
    (`BSD-3-Clause`, Frank Palazzolo, Couriersud, Jonathan Gevaryahu)
  - `src/mame/misc/epos.cpp` (`BSD-3-Clause`, Zsolt Vasvari)
  - `src/mame/misc/beezer.cpp` (`BSD-3-Clause`, Mathis Rosenhauer, Dirk Best),
    `src/devices/sound/mm5837` and `dac76` (`BSD-3-Clause`, Dirk Best)
  - `src/mame/irem/redalert.cpp`, `redalert_v.cpp` and `redalert_a.cpp` (`BSD-3-Clause`, Mike Balfour)
  - `src/mame/dataeast/astrof.cpp` and `astrof_a.cpp` (`BSD-3-Clause`, Lee Taylor)
  - `src/mame/taito/crbaloon.cpp`, `crbaloon_v.cpp` (`BSD-3-Clause`, Nicola Salmoria) and
    `crbaloon_a.cpp` (`BSD-3-Clause`, Nicola Salmoria, Derrick Renaud)
  - `src/mame/namco/tankbatt.cpp` (`BSD-3-Clause`, Brad Oliver) and `nl_tankbatt.cpp`
    (`BSD-3-Clause`, Ryan Holtz)
  - `src/mame/alliedleisure/killcom.cpp` (`BSD-3-Clause`, Chris Moore)
  - `src/mame/sega/blockade.cpp` (`BSD-3-Clause`, Frank Palazzolo, Dirk Best), with the green of
    `src/mame/layout/blockade.lay` (`CC0-1.0`)
  - `src/mame/alpha/champbas.cpp` (`BSD-3-Clause`, Ernesto Corvi, Jarek Parchanski, Nicola Salmoria),
    `equites.cpp`, `splendor.cpp` and `ad_sound.cpp` (`BSD-3-Clause`, Acho A. Tang, Nicola Salmoria),
    and `alpha8201.cpp` (`BSD-3-Clause`, hap)
  - `src/devices/cpu/hmcs40/hmcs40.cpp` and `hmcs40op.cpp` (`BSD-3-Clause`, hap): the HD44801 in the
    Alpha 8201 family
  - `src/devices/machine/i8155.cpp` (`BSD-3-Clause`, Curt Coder, AJR): its output ports and its timer
  - `src/mame/orca/espial.cpp` (`BSD-3-Clause`, Brad Oliver), `marineb.cpp`, `zodiack.cpp`,
    `orca40c.cpp` and `funkybee.cpp` (`BSD-3-Clause`, Zsolt Vasvari), `vastar.cpp` and
    `vastar_viddev.cpp` (`BSD-3-Clause`, Allard van der Bas)
  - `src/mame/sunelectronics/markham.cpp` and `ikki.cpp` (`BSD-3-Clause`, Uki)
  - `src/mame/upl/mouser.cpp` (`BSD-3-Clause`, Frank Palazzolo)
  - `src/mame/tecfri/ambush.cpp` (`BSD-3-Clause`, Zsolt Vasvari, Dirk Best) and `speedbal.cpp`
    (`BSD-3-Clause`, Joseba Epalza, Andreas Naive)
  - `src/mame/videogames/looping.cpp` (`BSD-3-Clause`, Phil Stroffolino), and its COP420 from
    `src/devices/cpu/cop400/cop400.cpp` and `cop400op.hxx` (`BSD-3-Clause`, Curt Coder)
- Wave 5 More 1980s boards (`crates/cab-eighties/`):
  - `src/mame/taito/kikikai.cpp` (`BSD-3-Clause`, Ernesto Corvi), `src/mame/taito/flstory.cpp`
    (`BSD-3-Clause`, Nicola Salmoria), `src/mame/taito/chaknpop.cpp` (`BSD-3-Clause`, BUT)
  - `src/mame/shared/taito68705.cpp` (`BSD-3-Clause`, David Haywood, Vas Crabb): Taito's 68705
    interface; `src/devices/sound/ta7630.cpp` (`BSD-3-Clause`, Angelo Salese): the volume control
  - `src/mame/taito/nycaptor.cpp` (`BSD-3-Clause`, Tomasz Slanina), `buggychl.cpp` (`BSD-3-Clause`,
    Ernesto Corvi, Nicola Salmoria), `msisaac.cpp`, `40love.cpp`, `40love.h` and `40love_v.cpp`
    (`GPL-2.0+`, Jarek Burczynski)
  - `src/mame/taito/retofinv.cpp`, `retofinv_v.cpp` (`BSD-3-Clause`, Jarek Parchanski, Andrea
    Mazzoleni), `exzisus.cpp` (`BSD-3-Clause`, Yochizo; with thanks there to Richard Bush), `lsasquad.cpp` (`BSD-3-Clause`, Nicola
    Salmoria), `pitnrun.cpp` (`BSD-3-Clause`, Tomasz Slanina, Pierpaolo Prazzoli), `jollyjgr.cpp`
    (`BSD-3-Clause`, Pierpaolo Prazzoli), `halleys.cpp` (`BSD-3-Clause`, Phil Stroffolino, Acho A.
    Tang)
  - `src/mame/taito/gladiatr.cpp`, `gladiatr.h`, `gladiatr_v.cpp` (`BSD-3-Clause`, Victor Trucco,
    Steve Ellenoff, Phil Stroffolino, Tatsuyuki Satoh, Tomasz Slanina, Nicola Salmoria, Vas Crabb),
    `gsword.cpp`, `gsword.h`, `gsword_v.cpp` (`BSD-3-Clause`, Steve Ellenoff, Jarek Parchanski, Vas
    Crabb)
  - `src/mame/sanritsu/bankp.cpp` (`BSD-3-Clause`, Nicola Salmoria), `appoooh.cpp` (`BSD-3-Clause`,
    Tatsuyuki Satoh), `src/mame/sega/suprloco.cpp` and `src/mame/tecfri/sauro.cpp` (`BSD-3-Clause`,
    Zsolt Vasvari)
  - `src/mame/misc/shangkid.cpp`, `shangkid.h`, `shangkid_v.cpp` (`BSD-3-Clause`, Phil Stroffolino):
    Shanghai Kid, Chinese Hero and Dynamic Ski; `flower.cpp`, `flower_a.cpp`, `flower_a.h`
    (`BSD-3-Clause`, Angelo Salese)
  - `src/mame/suna/suna8.cpp`, `suna8.h`, `suna8_v.cpp`, `suna8_a.cpp` (`BSD-3-Clause`, Luca Elia)
  - The AY-3-8910's levels: Peter Sovietov's table, measured for `ayumi`
  - `src/mame/namco/toypop.cpp` (`BSD-3-Clause`, Angelo Salese): Libble Rabble; `namcoio.cpp`
    (`BSD-3-Clause`, Nicola Salmoria): the 56XX and 58XX input chips
  - `src/mame/namco/tceptor.cpp`, `tceptor_v.cpp` (`BSD-3-Clause`, BUT), `namco_c45road.cpp`
    (`BSD-3-Clause`, Phil Stroffolino, Aaron Giles, Alex W. Jackson): Thunder Ceptor and the C45 road
- Wave 5 More 1990s boards (`crates/cab-nineties/`):

## Others

- **emuforge/forge** (<https://github.com/emuforge/forge>): `MPL-2.0` shared
  CPUs (`forge-i8080`, `forge-z80`, `forge-6502`, `forge-s2650`, `forge-mcs48`,
  `forge-mcs51`, `forge-m6800`, `forge-m6805`, `forge-m6809`, `forge-hd6309`,
  `forge-huc6280`, `forge-v30`, `forge-tlcs90`, `forge-deco16`, `forge-m68000`,
  `forge-arm7tdmi`, `forge-pic16c5x`, `forge-sh2`, `forge-m68020`,
  `forge-tms34010`, `forge-adsp21xx`, `forge-v60`, `forge-upd7725`,
  `forge-m37710`, `forge-mips3`), sound and support chips (`forge-ym2149`, `forge-sn76489`,
  `forge-ym2151`, `forge-ym2203`, `forge-ym2413`, `forge-ym2610`,
  `forge-ym2612`, `forge-opl`, `forge-oki6295`, `forge-msm5205`,
  `forge-upd7759`, `forge-segapcm`, `forge-rf5c68`, `forge-qsound`,
  `forge-pokey`, `forge-ymz280b`, `forge-namco-wsg`, `forge-hc55516`,
  `forge-vlm5030`, `forge-ics2115`, `forge-irem-ga20`, `forge-konami-snd`,
  `forge-x1-010`, `forge-es5505`, `forge-multipcm`, `forge-namco-c140`,
  `forge-namco-c352`, `forge-ymf278b`, `forge-ymf271`, `forge-ym2608`,
  `forge-eeprom`, `forge-wd33c93`, `forge-scsi`), `forge-ng-video`, `forge-ng-bios`,
  `forge-pgm-bios`, `forge-zip`, `forge-state`, `forge-app`, `forge-c`,
  `forge-libretro`, `forge-wasm`, `forge-sweep`, `forge-extra-speed`, and
  `forge-extra-autofire`.
- This software is based in part on the work of the Independent JPEG Group
  (through the `jpeg-encoder` crate, which writes screenshots).
