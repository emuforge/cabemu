//! Irem M92 arcade board family driver.
//!
//! Supports all 42 sets from MAME `src/mame/irem/m92.cpp` (BSD-3-Clause):
//! `gunforce`, `bmaster`, `lethalth`, `uccops`, `mysticri`, `majtitl2`, `hook`,
//! `rtypeleo`, `inthunt`, `nbbatman`, `ssoldier`, `dsoccr94j`, `gunforc2` + clones,
//! plus the `ppan` (Peter Pan) OKI6295 bootleg.
//!
//! Hardware:
//! - Main CPU: NEC V33 @ 9.0 MHz + NEC uPD71059C / 8259A PIC
//! - Sound CPU: NEC V35 @ 14.318181 MHz with per-game Software Guard opcode decryption
//! - Sound chips: Yamaha YM2151 @ 3.579545 MHz + Irem GA20 4-ch PCM @ 3.579545 MHz
//! - Video: 3 scrolling playfields (512x512 or 1024x512, per-line rowscroll),
//!   buffered DMA sprites with layer sorting, 8192-color xBGR555 palette, raster split IRQ.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_irem_ga20::IremGa20;
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_v30::{Bus as V30Bus, Model as V30Model, V30};
use forge_ym2151::Ym2151;

use crate::irem_seibu::irem_v30::common::{
    Eeprom2864, Pic8259, SoundLatch8, decode_8x8_planar4, decode_16x16_planar4_linear,
    decode_16x16_planar4_split, run_v30, xbgr555_to_rgba,
};
use crate::irem_seibu::irem_v30::irem_cpu::{
    BOMBERMAN_DECRYPT, DSOCCR94_DECRYPT, DYNABLASTER_DECRYPT, GUNFORCE_DECRYPT, HOOK_DECRYPT,
    INTHUNT_DECRYPT, LEAGUEMAN_DECRYPT, LETHALTH_DECRYPT, MAJTITL2_DECRYPT, MYSTICRI_DECRYPT,
    PSOLDIER_DECRYPT, RTYPELEO_DECRYPT,
};
use crate::irem_seibu::irem_v30::m92_roms;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Driver identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "m92";

/// Native visible width in pixels (`400 - 80`).
const SCREEN_W: usize = 320;
/// Native visible height in pixels (`248 - 8`).
const SCREEN_H: usize = 240;
/// First visible X coordinate in MAME screen space.
const VIS_MIN_X: i32 = 80;
/// First visible Y coordinate in MAME screen space.
const VIS_MIN_Y: i32 = 8;
/// Total scanlines per frame.
const VTOTAL: usize = 262;
/// Pixel clock (`26.666666 MHz / 4`).
const PIXEL_CLOCK_HZ: f64 = 26_666_666.0 / 4.0;
/// Exact vertical refresh rate (`6.6666665 MHz / (424 * 262) = 60.01248... Hz`).
const REFRESH_HZ: f64 = PIXEL_CLOCK_HZ / (424.0 * VTOTAL as f64);
/// Main NEC V33 clock (`9.0 MHz`).
const MAIN_CLOCK_HZ: f64 = 9_000_000.0;
/// Sound NEC V35 clock (`14.318181 MHz`).
const SOUND_CPU_HZ: f64 = 14_318_181.0;
/// YM2151 and GA20 clock (`3.579545 MHz`).
const SOUND_CHIP_HZ: u32 = 3_579_545;

/// Main memory map variant on M92 boards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum M92MemKind {
    /// Early board (`lethalth`, `thndblst`): VRAM at `0x80000..0x8FFFF`, ROM `0x00000..0x7FFFF`.
    Lethalth,
    /// Standard M92: ROM `0x00000..0xBFFFF`, mirror `0xC0000..0xCFFFF`, VRAM `0xD0000..0xDFFFF`.
    Standard,
    /// Banked M92: ROM `0x00000..0x9FFFF`, bank `0xA0000..0xBFFFF`, mirror `0xC0000`, VRAM `0xD0000`.
    Banked,
    /// Banked M92 + 28C64 EEPROM at `0xF0000..0xF3FFF` (`majtitl2*`, `skingame*`).
    BankedEeprom,
    /// Peter Pan bootleg (direct palette RAM, OKI6295 sound, no V35).
    Ppan,
    /// Ninja Baseball Bat Man II bootleg (direct palette, no V35).
    Nbbatman2bl,
}

/// Control/player input layout variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum M92InputKind {
    /// Standard 2-player, 2-button.
    TwoPlayer,
    /// 3-player (`uccops`).
    ThreePlayer,
    /// 4-player (`hook`, `majtitl2`, `nbbatman`, `dsoccr94j`).
    FourPlayer,
    /// 2-player, 6-button fighting layout (`ssoldier`, `psoldier`).
    SixButton,
}

/// Per-set M92 hardware profile.
#[derive(Clone, Copy)]
struct M92Profile {
    mem: M92MemKind,
    inputs: M92InputKind,
    /// Optional 256-byte V35 sound CPU opcode decryption table (`None` for bootlegs without V35).
    sound_decrypt: Option<&'static [u8; 256]>,
    /// True when sprite ROM uses linear `spritelayout2` (`psoldier`, `dsoccr94j`, `leaguemna`).
    linear_sprites: bool,
    /// Default SW1/SW2 DIP switch word (Demo Sounds ON, Flip Screen OFF, Service OFF).
    default_dsw: u16,
    /// Default SW3 DIP switch byte (in high byte of `COINS_DSW3`).
    default_dsw3: u8,
}

fn profile_for(shortname: &str) -> M92Profile {
    match shortname {
        "gunforce" | "gunforcej" | "gunforceu" => M92Profile {
            mem: M92MemKind::Standard,
            inputs: M92InputKind::TwoPlayer,
            sound_decrypt: Some(&GUNFORCE_DECRYPT),
            linear_sprites: false,
            default_dsw: 0xFFBF,
            default_dsw3: 0xFF,
        },
        "bmaster" | "crossbld" => M92Profile {
            mem: M92MemKind::Standard,
            inputs: M92InputKind::TwoPlayer,
            sound_decrypt: Some(&BOMBERMAN_DECRYPT),
            linear_sprites: false,
            default_dsw: 0xFFBF,
            default_dsw3: 0xFF,
        },
        "lethalth" | "thndblst" => M92Profile {
            mem: M92MemKind::Lethalth,
            inputs: M92InputKind::TwoPlayer,
            sound_decrypt: Some(&LETHALTH_DECRYPT),
            linear_sprites: false,
            default_dsw: if shortname == "thndblst" { 0xFFAF } else { 0xFFBF },
            default_dsw3: 0xFF,
        },
        "uccops" | "uccopsu" | "uccopsj" | "uccopsar" | "uccopsaru" => M92Profile {
            mem: M92MemKind::Standard,
            inputs: M92InputKind::ThreePlayer,
            sound_decrypt: Some(&DYNABLASTER_DECRYPT),
            linear_sprites: false,
            // SW2 bit 9 = 0 selects 3-player cabinet if desired; 0xFFBE (3 lives, Demo ON, 2P default -> 0xFDBE for 3P!)
            default_dsw: 0xFDBE,
            default_dsw3: 0xFF,
        },
        "mysticri" | "gunhohki" | "mysticrib" => M92Profile {
            mem: M92MemKind::Standard,
            inputs: M92InputKind::TwoPlayer,
            sound_decrypt: Some(&MYSTICRI_DECRYPT),
            linear_sprites: false,
            default_dsw: 0xFFBF,
            default_dsw3: 0xFF,
        },
        "majtitl2" | "majtitl2b" | "majtitl2j" | "skingame" | "skingame2" => M92Profile {
            mem: M92MemKind::BankedEeprom,
            inputs: M92InputKind::FourPlayer,
            sound_decrypt: Some(&MAJTITL2_DECRYPT),
            linear_sprites: false,
            default_dsw: 0xFF9F,
            default_dsw3: 0xFF,
        },
        "majtitl2a" => {
            M92Profile { sound_decrypt: Some(&MYSTICRI_DECRYPT), ..profile_for("majtitl2") }
        }
        "hook" | "hooku" | "hookj" => M92Profile {
            mem: M92MemKind::Standard,
            inputs: M92InputKind::FourPlayer,
            sound_decrypt: Some(&HOOK_DECRYPT),
            linear_sprites: false,
            default_dsw: 0xFDBF,
            default_dsw3: 0xFF,
        },
        "ppan" => M92Profile {
            mem: M92MemKind::Ppan,
            inputs: M92InputKind::FourPlayer,
            sound_decrypt: None,
            linear_sprites: false,
            default_dsw: 0xFFBF,
            default_dsw3: 0xFF,
        },
        "rtypeleo" | "rtypeleoj" => M92Profile {
            mem: M92MemKind::Standard,
            inputs: M92InputKind::TwoPlayer,
            sound_decrypt: Some(&RTYPELEO_DECRYPT),
            linear_sprites: false,
            default_dsw: 0xFFBF,
            default_dsw3: 0xFF,
        },
        "inthunt" | "inthuntu" | "kaiteids" | "inthuntk" => M92Profile {
            mem: M92MemKind::Standard,
            inputs: M92InputKind::TwoPlayer,
            sound_decrypt: Some(&INTHUNT_DECRYPT),
            linear_sprites: false,
            default_dsw: 0xFFBF,
            default_dsw3: 0xFF,
        },
        "nbbatman" | "nbbatmanu" | "leaguemn" => M92Profile {
            mem: M92MemKind::Banked,
            inputs: M92InputKind::FourPlayer,
            sound_decrypt: Some(&LEAGUEMAN_DECRYPT),
            linear_sprites: false,
            // SW2 bit 9 = 0 for 4P cabinet, SW1 bit 6 = 0 Demo Sounds ON, bit 5 = 0 Any Button Start
            default_dsw: 0xFD9F,
            default_dsw3: 0xFF,
        },
        "leaguemna" => M92Profile { linear_sprites: true, ..profile_for("nbbatman") },
        "nbbatman2bl" => M92Profile {
            mem: M92MemKind::Nbbatman2bl,
            inputs: M92InputKind::FourPlayer,
            sound_decrypt: None,
            linear_sprites: false,
            default_dsw: 0xFD9F,
            default_dsw3: 0xFF,
        },
        "ssoldier" | "psoldier" => M92Profile {
            mem: M92MemKind::Standard,
            inputs: M92InputKind::SixButton,
            sound_decrypt: Some(&PSOLDIER_DECRYPT),
            linear_sprites: true,
            default_dsw: 0xFF9F,
            default_dsw3: 0xFF,
        },
        "dsoccr94j" => M92Profile {
            mem: M92MemKind::Banked,
            inputs: M92InputKind::FourPlayer,
            sound_decrypt: Some(&DSOCCR94_DECRYPT),
            linear_sprites: true,
            default_dsw: 0xFFBF,
            default_dsw3: 0xFF,
        },
        "gunforc2" | "geostorm" => M92Profile {
            mem: M92MemKind::Banked,
            inputs: M92InputKind::TwoPlayer,
            sound_decrypt: Some(&LETHALTH_DECRYPT),
            linear_sprites: false,
            default_dsw: 0xFFBF,
            default_dsw3: 0xFF,
        },
        "geostorma" => {
            M92Profile { sound_decrypt: Some(&DSOCCR94_DECRYPT), ..profile_for("gunforc2") }
        }
        _ => profile_for("inthunt"),
    }
}

/// Shared M92 board state accessed by the main V33 and sound V35 buses.
struct M92State {
    profile: M92Profile,
    main_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    ga20_rom: Vec<u8>,
    oki_rom: Vec<u8>,
    tiles: Vec<u8>,
    num_tiles: usize,
    sprites: Vec<u8>,
    num_sprites: usize,

    /// Main system RAM (`0xE0000..=0xEFFFF`, 64 KiB).
    work_ram: Vec<u8>,
    /// Tilemap / rowscroll VRAM (`0xD0000..=0xDFFFF` or `0x80000..=0x8FFFF`, 64 KiB = 32K words).
    vram: Vec<u8>,
    /// Sound CPU RAM (`0xA0000..=0xA3FFF`, 16 KiB).
    sound_ram: Vec<u8>,
    /// Dual-bank sprite RAM (2048 words = 4096 bytes).
    spriteram: Vec<u16>,
    /// DMA destination sprite buffer (1024 words = 2048 bytes).
    spriteram_buf: Vec<u16>,
    /// Four-bank staging palette RAM (4096 words = 8192 bytes).
    paletteram: Vec<u16>,
    /// Live hardware palette RAM (8192 words = 16384 bytes, `xBGR_555`).
    palette_live: Vec<u16>,
    /// Expanded live RGBA8888 palette (8192 entries).
    palette_rgba: Vec<[u8; 4]>,
    /// Optional 8 KiB parallel EEPROM (`majtitl2`, `skingame`).
    eeprom: Option<Eeprom2864>,

    /// NEC uPD71059C / 8259A PIC.
    pic: Pic8259,
    /// Main -> Sound command latch (`INTP1` on sound V35).
    soundlatch: SoundLatch8,
    /// Sound -> Main response latch (`IR3` on main PIC).
    soundlatch2: SoundLatch8,
    /// Yamaha YM2151 FM synthesizer (`INTP0` on sound V35).
    ym2151: Ym2151,
    /// Irem GA20 4-channel PCM player.
    ga20: IremGa20,
    /// Optional OKI6295 for `ppan` bootleg.
    oki: Option<Oki6295>,
    oki_bank: usize,

    /// Banked ROM entry index (`0..4`) for `0xA0000..=0xBFFFF`.
    main_bank: usize,
    /// True while sound V35 is held in reset (`sound_reset_w(0)`).
    sound_in_reset: bool,
    /// DMA control registers (`0xF9000..=0xF900F`, 8 words).
    dmacontrol: [u16; 8],
    /// Video control register (`0xF9800..=0xF9801`).
    videocontrol: u16,
    /// DMA busy status bit (`1` = idle/done, `0` = busy).
    dma_busy: bool,
    /// Remaining V33 cycles until DMA completion raises `dma_busy = true` and PIC `IR1`.
    dma_cycles_left: i32,
    /// Playfield per-layer control (`[0]` = scrolly, `[2]` = scrollx).
    pf_control: [[u16; 4]; 3],
    /// Playfield master control (`[0..3]` = layers 0..2, `[3]` = raster IRQ).
    pf_master_control: [u16; 4],
    /// Raster IRQ scanline (`(reg & 0x1FF) - 128`).
    raster_irq_pos: i32,
    /// Flip screen flag (derived from DSW bit 8 == 0).
    flip_screen: bool,

    /// Latched frame input words.
    p1_p2: u16,
    coins_dsw3: u16,
    dsw: u16,
    p3_p4: u16,
    config: DriverConfig,
}

impl M92State {
    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.vram.fill(0);
        self.sound_ram.fill(0);
        self.spriteram.fill(0);
        self.spriteram_buf.fill(0);
        self.paletteram.fill(0);
        self.palette_live.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.pic.reset();
        self.soundlatch.reset();
        self.soundlatch2.reset();
        self.ym2151.reset();
        self.ga20.reset();
        if let Some(ref mut oki) = self.oki {
            oki.reset();
        }
        self.oki_bank = 0;
        self.main_bank = 0;
        self.sound_in_reset = false;
        self.dmacontrol = [0; 8];
        self.videocontrol = 0;
        self.dma_busy = true;
        self.dma_cycles_left = 0;
        self.pf_control = [[0; 4]; 3];
        self.pf_master_control = [0; 4];
        self.raster_irq_pos = -1;
        self.flip_screen = false;
        self.p1_p2 = 0xFFFF;
        self.dsw = self.effective_dsw(false);
        self.coins_dsw3 = (u16::from(self.profile.default_dsw3) << 8) | 0x00FF;
        self.p3_p4 = 0xFFFF;
    }

    fn effective_dsw(&self, service_active: bool) -> u16 {
        let mut dsw = self.profile.default_dsw;
        if self.config.free_play {
            // Coin Mode 1 (bit 11 = 1) + Free Play (bits 12..15 = 0).
            dsw = (dsw | 0x0800) & !0xF000;
        }
        if service_active {
            dsw &= !0x0080;
        }
        dsw
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let p3 = input.pads[2];
        let p4 = input.pads[3];

        let mut p12 = 0xFFFFu16;
        if p1.has(ArcadePad::RIGHT) {
            p12 &= !0x0001;
        }
        if p1.has(ArcadePad::LEFT) {
            p12 &= !0x0002;
        }
        if p1.has(ArcadePad::DOWN) {
            p12 &= !0x0004;
        }
        if p1.has(ArcadePad::UP) {
            p12 &= !0x0008;
        }
        if self.profile.inputs == M92InputKind::SixButton && p1.has(ArcadePad::BTN3) {
            p12 &= !0x0020;
        }
        if p1.has(ArcadePad::BTN2) {
            p12 &= !0x0040;
        }
        if p1.has(ArcadePad::BTN1) {
            p12 &= !0x0080;
        }

        if p2.has(ArcadePad::RIGHT) {
            p12 &= !0x0100;
        }
        if p2.has(ArcadePad::LEFT) {
            p12 &= !0x0200;
        }
        if p2.has(ArcadePad::DOWN) {
            p12 &= !0x0400;
        }
        if p2.has(ArcadePad::UP) {
            p12 &= !0x0800;
        }
        if self.profile.inputs == M92InputKind::SixButton && p2.has(ArcadePad::BTN3) {
            p12 &= !0x2000;
        }
        if p2.has(ArcadePad::BTN2) {
            p12 &= !0x4000;
        }
        if p2.has(ArcadePad::BTN1) {
            p12 &= !0x8000;
        }
        self.p1_p2 = p12;

        let mut coins = (u16::from(self.profile.default_dsw3) << 8) | 0x007F;
        if p1.has(ArcadePad::START) {
            coins &= !0x0001;
        }
        if p2.has(ArcadePad::START) {
            coins &= !0x0002;
        }
        if p1.has(ArcadePad::COIN) {
            coins &= !0x0004;
        }
        if p2.has(ArcadePad::COIN) {
            coins &= !0x0008;
        }
        if p1.has(ArcadePad::SERVICE) {
            coins &= !0x0010;
        }
        if p1.has(ArcadePad::TEST) {
            coins &= !0x0020;
        }
        self.coins_dsw3 = coins;

        self.dsw = self.effective_dsw(input.service_active);
        self.flip_screen = (self.dsw & 0x0100) == 0;

        let mut p34 = 0xFFFFu16;
        match self.profile.inputs {
            M92InputKind::TwoPlayer => {}
            M92InputKind::ThreePlayer | M92InputKind::FourPlayer => {
                if p3.has(ArcadePad::RIGHT) {
                    p34 &= !0x0001;
                }
                if p3.has(ArcadePad::LEFT) {
                    p34 &= !0x0002;
                }
                if p3.has(ArcadePad::DOWN) {
                    p34 &= !0x0004;
                }
                if p3.has(ArcadePad::UP) {
                    p34 &= !0x0008;
                }
                if p3.has(ArcadePad::START) {
                    p34 &= !0x0010;
                }
                if p3.has(ArcadePad::COIN) {
                    p34 &= !0x0020;
                }
                if p3.has(ArcadePad::BTN2) {
                    p34 &= !0x0040;
                }
                if p3.has(ArcadePad::BTN1) {
                    p34 &= !0x0080;
                }
                if self.profile.inputs == M92InputKind::FourPlayer {
                    if p4.has(ArcadePad::RIGHT) {
                        p34 &= !0x0100;
                    }
                    if p4.has(ArcadePad::LEFT) {
                        p34 &= !0x0200;
                    }
                    if p4.has(ArcadePad::DOWN) {
                        p34 &= !0x0400;
                    }
                    if p4.has(ArcadePad::UP) {
                        p34 &= !0x0800;
                    }
                    if p4.has(ArcadePad::START) {
                        p34 &= !0x1000;
                    }
                    if p4.has(ArcadePad::COIN) {
                        p34 &= !0x2000;
                    }
                    if p4.has(ArcadePad::BTN2) {
                        p34 &= !0x4000;
                    }
                    if p4.has(ArcadePad::BTN1) {
                        p34 &= !0x8000;
                    }
                }
            }
            M92InputKind::SixButton => {
                if p1.has(ArcadePad::BTN4) {
                    p34 &= !0x0200;
                }
                if p1.has(ArcadePad::BTN5) {
                    p34 &= !0x0400;
                }
                if p1.has(ArcadePad::BTN6) {
                    p34 &= !0x0800;
                }
                if p2.has(ArcadePad::BTN4) {
                    p34 &= !0x2000;
                }
                if p2.has(ArcadePad::BTN5) {
                    p34 &= !0x4000;
                }
                if p2.has(ArcadePad::BTN6) {
                    p34 &= !0x8000;
                }
            }
        }
        self.p3_p4 = p34;
    }

    #[inline]
    fn write_live_palette_word(&mut self, idx: usize, val: u16) {
        let i = idx & 0x1FFF;
        self.palette_live[i] = val;
        self.palette_rgba[i] = xbgr555_to_rgba(val);
    }

    fn run_sprite_dma(&mut self, amount: usize) {
        let src_base = usize::from((self.videocontrol << 7) & 0x400);
        let sort = (self.dmacontrol[2] & 0x01) != 0;
        let skip_layer7 = (self.dmacontrol[2] & 0x08) == 0;
        let mut dest_offs = 0usize;

        for layer in 0..8usize {
            let mut offs = 0usize;
            while offs < 0x400 {
                let w0 = self.spriteram[src_base + offs];
                let curlayer = usize::from((w0 >> 13) & 7);
                let numcols = 1usize << ((w0 >> 11) & 3);

                if (!sort || layer == curlayer) && !(curlayer == 7 && skip_layer7) {
                    for i in 0..4 {
                        if dest_offs + i < self.spriteram_buf.len()
                            && src_base + offs + i < self.spriteram.len()
                        {
                            self.spriteram_buf[dest_offs + i] = self.spriteram[src_base + offs + i];
                        }
                    }
                    dest_offs += 4 * numcols;
                    if dest_offs >= amount {
                        return;
                    }
                }
                offs += 4 * numcols;
            }
            if layer == 6 && skip_layer7 {
                return;
            }
        }
    }

    fn trigger_dma(&mut self) {
        let mut clocks: i32 = 0x400;

        let src_palbank = usize::from((self.videocontrol << 6) & 0xC00);
        let dest_palbank = usize::from((self.dmacontrol[2] << 2) & 0x1C00);
        for i in 0..0x400 {
            let w = self.paletteram[i | src_palbank];
            self.write_live_palette_word(i | dest_palbank, w);
        }

        self.spriteram_buf.fill(0);
        let size_reg = usize::from(self.dmacontrol[0] & 0xFF);
        if size_reg != 0 {
            let amount = (0x100 - size_reg) * 4;
            clocks += amount as i32;
            self.run_sprite_dma(amount);
        }

        // Convert clocks at 2 * pixel clock (13.333 MHz) into V33 cycles (9.0 MHz).
        self.dma_cycles_left = ((i64::from(clocks) * 9) / 13).max(64) as i32;
        self.dma_busy = false;
        self.pic.set_ir(1, false);
    }

    fn tick_dma(&mut self, v33_cycles: u32) {
        if self.dma_cycles_left > 0 {
            self.dma_cycles_left -= v33_cycles as i32;
            if self.dma_cycles_left <= 0 {
                self.dma_cycles_left = 0;
                self.dma_busy = true;
                self.pic.set_ir(1, true);
            }
        }
    }

    fn read_spriteram_u8(&self, byte_off: usize) -> u8 {
        let woff = (byte_off & 0x7FF) >> 1;
        let word = if self.profile.mem == M92MemKind::Ppan {
            self.spriteram[woff]
        } else if (self.dmacontrol[1] & 1) != 0 {
            self.spriteram_buf[woff]
        } else {
            let bank = usize::from((self.videocontrol << 10) & 0x400);
            self.spriteram[woff | bank]
        };
        if byte_off & 1 == 0 { word as u8 } else { (word >> 8) as u8 }
    }

    fn write_spriteram_u8(&mut self, byte_off: usize, val: u8) {
        let woff = (byte_off & 0x7FF) >> 1;
        let slot = if self.profile.mem == M92MemKind::Ppan {
            &mut self.spriteram[woff]
        } else if (self.dmacontrol[1] & 1) != 0 {
            &mut self.spriteram_buf[woff]
        } else {
            let bank = usize::from((self.videocontrol << 10) & 0x400);
            &mut self.spriteram[woff | bank]
        };
        if byte_off & 1 == 0 {
            *slot = (*slot & 0xFF00) | u16::from(val);
        } else {
            *slot = (*slot & 0x00FF) | (u16::from(val) << 8);
        }
    }

    fn read_paletteram_u8(&self, byte_off: usize) -> u8 {
        let woff = (byte_off & 0x7FF) >> 1;
        let word = if matches!(self.profile.mem, M92MemKind::Ppan | M92MemKind::Nbbatman2bl) {
            self.palette_live[woff & 0x3FF]
        } else if (self.dmacontrol[1] & 2) != 0 {
            let bank = usize::from((self.videocontrol << 2) & 0x1C00);
            self.palette_live[woff | bank]
        } else {
            let bank = usize::from((self.videocontrol << 9) & 0xC00);
            self.paletteram[woff | bank]
        };
        if byte_off & 1 == 0 { word as u8 } else { (word >> 8) as u8 }
    }

    fn write_paletteram_u8(&mut self, byte_off: usize, val: u8) {
        let woff = (byte_off & 0x7FF) >> 1;
        if matches!(self.profile.mem, M92MemKind::Ppan | M92MemKind::Nbbatman2bl) {
            let idx = woff & 0x3FF;
            let cur = self.palette_live[idx];
            let next = if byte_off & 1 == 0 {
                (cur & 0xFF00) | u16::from(val)
            } else {
                (cur & 0x00FF) | (u16::from(val) << 8)
            };
            self.write_live_palette_word(idx, next);
        } else if (self.dmacontrol[1] & 2) != 0 {
            let bank = usize::from((self.videocontrol << 2) & 0x1C00);
            let idx = woff | bank;
            let cur = self.palette_live[idx];
            let next = if byte_off & 1 == 0 {
                (cur & 0xFF00) | u16::from(val)
            } else {
                (cur & 0x00FF) | (u16::from(val) << 8)
            };
            self.write_live_palette_word(idx, next);
        } else {
            let bank = usize::from((self.videocontrol << 9) & 0xC00);
            let slot = &mut self.paletteram[woff | bank];
            if byte_off & 1 == 0 {
                *slot = (*slot & 0xFF00) | u16::from(val);
            } else {
                *slot = (*slot & 0x00FF) | (u16::from(val) << 8);
            }
        }
    }

    #[inline]
    fn main_read_u8(&mut self, addr: u32) -> u8 {
        let a = addr & 0xF_FFFF;
        if a < 0x80000 {
            return self.main_rom[a as usize];
        }
        if a >= 0xFFFF0 {
            let off = 0x7FFF0 + (a - 0xFFFF0) as usize;
            return self.main_rom.get(off).copied().unwrap_or(0xFF);
        }
        match a {
            0xE0000..=0xEFFFF => self.work_ram[(a - 0xE0000) as usize],
            0xF0000..=0xF3FFF if self.profile.mem == M92MemKind::BankedEeprom => {
                if a & 1 == 0 {
                    self.eeprom.as_ref().map_or(0xFF, |ep| ep.read(((a - 0xF0000) >> 1) as usize))
                } else {
                    0xFF
                }
            }
            0xF8000..=0xF87FF => self.read_spriteram_u8((a - 0xF8000) as usize),
            0xF8800..=0xF8FFF => self.read_paletteram_u8((a - 0xF8800) as usize),
            _ => match self.profile.mem {
                M92MemKind::Lethalth => match a {
                    0x00000..=0x7FFFF => self.main_rom.get(a as usize).copied().unwrap_or(0xFF),
                    0x80000..=0x8FFFF => self.vram[(a - 0x80000) as usize],
                    _ => 0xFF,
                },
                M92MemKind::Standard | M92MemKind::Ppan => match a {
                    0x00000..=0xBFFFF => self.main_rom.get(a as usize).copied().unwrap_or(0xFF),
                    0xC0000..=0xCFFFF => {
                        self.main_rom.get((a - 0xC0000) as usize).copied().unwrap_or(0xFF)
                    }
                    0xD0000..=0xDFFFF => self.vram[(a - 0xD0000) as usize],
                    _ => 0xFF,
                },
                M92MemKind::Banked | M92MemKind::BankedEeprom | M92MemKind::Nbbatman2bl => {
                    match a {
                        0x00000..=0x9FFFF => self.main_rom.get(a as usize).copied().unwrap_or(0xFF),
                        0xA0000..=0xBFFFF => {
                            let off = 0x80000 + self.main_bank * 0x20000 + (a - 0xA0000) as usize;
                            self.main_rom.get(off).copied().unwrap_or(0xFF)
                        }
                        0xC0000..=0xCFFFF => {
                            self.main_rom.get((a - 0xC0000) as usize).copied().unwrap_or(0xFF)
                        }
                        0xD0000..=0xDFFFF => self.vram[(a - 0xD0000) as usize],
                        _ => 0xFF,
                    }
                }
            },
        }
    }

    #[inline]
    fn main_write_u8(&mut self, addr: u32, val: u8) {
        let a = addr & 0xF_FFFF;
        match a {
            0x80000..=0x8FFFF if self.profile.mem == M92MemKind::Lethalth => {
                self.vram[(a - 0x80000) as usize] = val;
            }
            0xD0000..=0xDFFFF if self.profile.mem != M92MemKind::Lethalth => {
                self.vram[(a - 0xD0000) as usize] = val;
            }
            0xE0000..=0xEFFFF => self.work_ram[(a - 0xE0000) as usize] = val,
            0xF0000..=0xF3FFF if self.profile.mem == M92MemKind::BankedEeprom => {
                if a & 1 == 0
                    && let Some(ref mut ep) = self.eeprom
                {
                    ep.write(((a - 0xF0000) >> 1) as usize, val);
                }
            }
            0xF8000..=0xF87FF => self.write_spriteram_u8((a - 0xF8000) as usize, val),
            0xF8800..=0xF8FFF => self.write_paletteram_u8((a - 0xF8800) as usize, val),
            0xF9000..=0xF900F
                if !matches!(self.profile.mem, M92MemKind::Ppan | M92MemKind::Nbbatman2bl) =>
            {
                let byte_off = (a - 0xF9000) as usize;
                let idx = byte_off >> 1;
                if byte_off & 1 == 0 {
                    self.dmacontrol[idx] = (self.dmacontrol[idx] & 0xFF00) | u16::from(val);
                } else {
                    self.dmacontrol[idx] = (self.dmacontrol[idx] & 0x00FF) | (u16::from(val) << 8);
                }
                if idx == 4 && byte_off & 1 == 0 {
                    self.trigger_dma();
                }
            }
            0xF9800..=0xF9801
                if !matches!(self.profile.mem, M92MemKind::Ppan | M92MemKind::Nbbatman2bl) =>
            {
                if a & 1 == 0 {
                    self.videocontrol = (self.videocontrol & 0xFF00) | u16::from(val);
                } else {
                    self.videocontrol = (self.videocontrol & 0x00FF) | (u16::from(val) << 8);
                }
            }
            _ => {}
        }
    }

    fn main_in_u8(&mut self, port: u16) -> u8 {
        match port {
            0x00 => self.p1_p2 as u8,
            0x01 => (self.p1_p2 >> 8) as u8,
            0x02 => (self.coins_dsw3 as u8 & 0x7F) | if self.dma_busy { 0x80 } else { 0x00 },
            0x03 => (self.coins_dsw3 >> 8) as u8,
            0x04 => self.dsw as u8,
            0x05 => (self.dsw >> 8) as u8,
            0x06 => self.p3_p4 as u8,
            0x07 => (self.p3_p4 >> 8) as u8,
            0x08 if self.profile.mem != M92MemKind::Ppan => {
                let v = self.soundlatch2.read_ack();
                self.pic.set_ir(3, false);
                v
            }
            0x18 if self.profile.mem == M92MemKind::Ppan => {
                self.oki.as_ref().map_or(0xFF, Oki6295::read_status)
            }
            0x40 => self.pic.read(0),
            0x42 => self.pic.read(1),
            _ => 0xFF,
        }
    }

    fn main_out_u8(&mut self, port: u16, val: u8) {
        match port {
            0x00 if self.profile.mem != M92MemKind::Ppan => {
                self.soundlatch.write(val);
            }
            0x10 if self.profile.mem == M92MemKind::Ppan => {
                self.oki_bank = usize::from(val & 3);
            }
            0x18 if self.profile.mem == M92MemKind::Ppan => {
                if let Some(ref mut oki) = self.oki {
                    let base = self.oki_bank * 0x40000;
                    let end = (base + 0x40000).min(self.oki_rom.len());
                    if base < end {
                        oki.write(val, &self.oki_rom[base..end]);
                    }
                }
            }
            0x20 if matches!(
                self.profile.mem,
                M92MemKind::Banked | M92MemKind::BankedEeprom | M92MemKind::Nbbatman2bl
            ) =>
            {
                self.main_bank = usize::from((val & 0x06) >> 1);
            }
            0x40 => self.pic.write(0, val),
            0x42 => self.pic.write(1, val),
            0x80..=0x97 => {
                let off = usize::from(port - 0x80);
                let layer = off >> 3;
                let reg = (off & 7) >> 1;
                if off & 1 == 0 {
                    self.pf_control[layer][reg] =
                        (self.pf_control[layer][reg] & 0xFF00) | u16::from(val);
                } else {
                    self.pf_control[layer][reg] =
                        (self.pf_control[layer][reg] & 0x00FF) | (u16::from(val) << 8);
                }
            }
            0x98..=0x9F => {
                let off = usize::from(port - 0x98);
                let reg = off >> 1;
                if off & 1 == 0 {
                    self.pf_master_control[reg] =
                        (self.pf_master_control[reg] & 0xFF00) | u16::from(val);
                } else {
                    self.pf_master_control[reg] =
                        (self.pf_master_control[reg] & 0x00FF) | (u16::from(val) << 8);
                }
                if reg == 3 {
                    self.raster_irq_pos = i32::from(self.pf_master_control[3] & 0x1FF) - 128;
                    self.pic.set_ir(2, false);
                }
            }
            0xC0 if self.profile.mem != M92MemKind::Ppan => {
                self.sound_in_reset = val == 0;
            }
            _ => {}
        }
    }

    #[inline]
    fn sound_read_u8(&mut self, addr: u32) -> u8 {
        let a = addr & 0xF_FFFF;
        match a {
            0x00000..=0x1FFFF => self.sound_rom.get(a as usize).copied().unwrap_or(0xFF),
            0xA0000..=0xA3FFF => self.sound_ram[(a - 0xA0000) as usize],
            0xA8000..=0xA803F => {
                if a & 1 == 0 {
                    self.ga20.read_reg(((a - 0xA8000) >> 1) as u8)
                } else {
                    0xFF
                }
            }
            0xA8040..=0xA8043 => {
                if a & 1 == 0 {
                    self.ym2151.read_port(((a - 0xA8040) >> 1) as u8)
                } else {
                    0xFF
                }
            }
            0xA8044 => self.soundlatch.read_keep(),
            0xFFFF0..=0xFFFFF => {
                let off = 0x1FFF0 + (a - 0xFFFF0) as usize;
                self.sound_rom.get(off).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    #[inline]
    fn sound_write_u8(&mut self, addr: u32, val: u8) {
        let a = addr & 0xF_FFFF;
        match a {
            0xA0000..=0xA3FFF => self.sound_ram[(a - 0xA0000) as usize] = val,
            0xA8000..=0xA803F => {
                if a & 1 == 0 {
                    self.ga20.write_reg(((a - 0xA8000) >> 1) as u8, val);
                }
            }
            0xA8040..=0xA8043 => {
                if a & 1 == 0 {
                    self.ym2151.write_port(((a - 0xA8040) >> 1) as u8, val);
                }
            }
            0xA8044 => self.soundlatch.acknowledge(),
            0xA8046 => {
                self.soundlatch2.write(val);
                self.pic.set_ir(3, true);
            }
            _ => {}
        }
    }

    #[inline(always)]
    fn blit_tile_span(
        dst: &mut [[u8; 4]],
        pri: &mut [u8],
        pens: impl Iterator<Item = u8>,
        pal: &[[u8; 4]],
        is_bottom: bool,
        group: u8,
    ) {
        if is_bottom {
            match group {
                0 => {
                    for (d, pen) in dst.iter_mut().zip(pens) {
                        *d = pal[usize::from(pen)];
                    }
                }
                1 => {
                    for ((d, p), pen) in dst.iter_mut().zip(pri.iter_mut()).zip(pens) {
                        if pen >= 8 {
                            *p = 1;
                        }
                        *d = pal[usize::from(pen)];
                    }
                }
                _ => {
                    for ((d, p), pen) in dst.iter_mut().zip(pri.iter_mut()).zip(pens) {
                        if pen != 0 {
                            *p = 1;
                        }
                        *d = pal[usize::from(pen)];
                    }
                }
            }
        } else {
            match group {
                0 => {
                    for (d, pen) in dst.iter_mut().zip(pens) {
                        if pen != 0 {
                            *d = pal[usize::from(pen)];
                        }
                    }
                }
                1 => {
                    for ((d, p), pen) in dst.iter_mut().zip(pri.iter_mut()).zip(pens) {
                        if pen != 0 {
                            if pen >= 8 {
                                *p = 1;
                            }
                            *d = pal[usize::from(pen)];
                        }
                    }
                }
                _ => {
                    for ((d, p), pen) in dst.iter_mut().zip(pri.iter_mut()).zip(pens) {
                        if pen != 0 {
                            *p = 1;
                            *d = pal[usize::from(pen)];
                        }
                    }
                }
            }
        }
    }

    fn render_scanline(&self, y_out: usize, fb: &mut [u8], pri_buf: &mut [u8]) {
        let row_pri = y_out * SCREEN_W;
        let fb_row = &mut fb.as_chunks_mut::<4>().0[row_pri..row_pri + SCREEN_W];
        let pri_row = &mut pri_buf[row_pri..row_pri + SCREEN_W];
        fb_row.fill(self.palette_rgba[0]);
        pri_row.fill(0);
        if self.num_tiles == 0 {
            return;
        }

        let num_tiles = self.num_tiles;
        let pow2 = num_tiles.is_power_of_two();
        let tile_mask = num_tiles - 1;
        let screen_y = y_out as i32 + VIS_MIN_Y;
        let is_ppan = self.profile.mem == M92MemKind::Ppan;
        let pal_hi = usize::from((self.videocontrol >> 7) & 0x180);

        // Draw bottom (2) -> middle (1) -> top (0).
        for laynum in (0..3usize).rev() {
            let ctrl = self.pf_master_control[laynum];
            // Bit 4 = 1 disables playfield.
            if (ctrl & 0x10) != 0 {
                continue;
            }
            let wide = (ctrl & 0x04) != 0;
            let vram_base = usize::from(ctrl & 3) * 0x2000;
            let rowscroll = (ctrl & 0x40) != 0;

            // MAME places a tilemap at its dx/dy less its scroll (`tilemap.cpp`
            // `effective_rowscroll`): a pixel comes from screen + scroll - dx/dy.
            let scrolldy = if is_ppan { -8 } else { -128 };
            let mut scrolldx = 2 * (laynum as i32);
            if wide {
                scrolldx -= 256;
            }
            if is_ppan {
                scrolldx += 11;
            }

            let scrolly = i32::from(self.pf_control[laynum][0]);
            let map_y = (screen_y + scrolly - scrolldy) & 511;
            let ty = (map_y >> 3) as usize;
            let py = (map_y & 7) as usize;

            let scrollx = if rowscroll {
                let rs_base = 0xF400 + 0x400 * laynum;
                let rs_off = rs_base + (map_y as usize) * 2;
                i32::from(u16::from_le_bytes([self.vram[rs_off], self.vram[rs_off + 1]]))
            } else {
                i32::from(self.pf_control[laynum][2])
            };

            let map_w_mask = if wide { 1023 } else { 511 };
            let row_tiles = if wide { 128 } else { 64 };
            let is_bottom = laynum == 2;
            let ty_base = ty * row_tiles;
            let x_bias = VIS_MIN_X + scrollx - scrolldx;

            let mut x_out = 0usize;
            while x_out < SCREEN_W {
                let map_x = (x_out as i32 + x_bias) & map_w_mask;
                let tx = (map_x >> 3) as usize;
                let px = (map_x & 7) as usize;
                let run = (8 - px).min(SCREEN_W - x_out);

                let w_idx = (vram_base + (ty_base + tx) * 2) & 0x7FFE;
                let b_idx = w_idx * 2;
                let code_w = u16::from_le_bytes([self.vram[b_idx], self.vram[b_idx + 1]]);
                let attr_w = u16::from_le_bytes([self.vram[b_idx + 2], self.vram[b_idx + 3]]);

                let raw_tile = usize::from(code_w) | (usize::from(attr_w & 0x8000) << 1);
                let tile = if pow2 { raw_tile & tile_mask } else { raw_tile % num_tiles };
                let color = usize::from(attr_w & 0x7F) | pal_hi;
                let fx = (attr_w & 0x0200) != 0;
                let fy = (attr_w & 0x0400) != 0;
                let group = if (attr_w & 0x0100) != 0 {
                    2u8
                } else if (attr_w & 0x0080) != 0 {
                    1u8
                } else {
                    0u8
                };

                let sy = if fy { 7 - py } else { py };
                let tile_row = &self.tiles[tile * 64 + sy * 8..tile * 64 + sy * 8 + 8];
                let pal_base = (color * 16) & 0x1FFF;
                let pal = &self.palette_rgba[pal_base..pal_base + 16];
                let dst = &mut fb_row[x_out..x_out + run];
                let pri = &mut pri_row[x_out..x_out + run];

                if fx {
                    Self::blit_tile_span(
                        dst,
                        pri,
                        tile_row[8 - px - run..8 - px].iter().copied().rev(),
                        pal,
                        is_bottom,
                        group,
                    );
                } else {
                    Self::blit_tile_span(
                        dst,
                        pri,
                        tile_row[px..px + run].iter().copied(),
                        pal,
                        is_bottom,
                        group,
                    );
                }
                x_out += run;
            }
        }
    }

    fn draw_sprites(&self, fb: &mut [u8], pri_buf: &mut [u8]) {
        if self.num_sprites == 0 {
            return;
        }
        if self.profile.mem == M92MemKind::Nbbatman2bl {
            return;
        }
        if self.profile.mem != M92MemKind::Ppan && (self.videocontrol & 0x80) != 0 {
            return;
        }

        let num_sprites = self.num_sprites;
        let spr_pow2 = num_sprites.is_power_of_two();
        let spr_mask = num_sprites - 1;
        let fb_px = fb.as_chunks_mut::<4>().0;

        let is_ppan = self.profile.mem == M92MemKind::Ppan;
        let source = if is_ppan { &self.spriteram[..] } else { &self.spriteram_buf[..] };
        let pri_enabled = is_ppan || (self.videocontrol & 0x2000) != 0;
        let cmask: u16 = if pri_enabled { 0x7F } else { 0xFF };
        let chigh: usize = if !is_ppan && (self.videocontrol & 0x8000) != 0 { 0x100 } else { 0 };

        let (mut offs, limit) = if is_ppan {
            let amt = usize::from(source[0] & 0xFF) * 4;
            (4usize, amt.min(source.len().saturating_sub(4)))
        } else {
            (0usize, 0x400usize.min(source.len()))
        };

        while offs < limit {
            let w0 = source[offs];
            let w1 = source[offs + 1];
            let w2 = source[offs + 2];
            let w3 = source[offs + 3];

            let numcols = 1usize << ((w0 >> 11) & 3);
            let numrows = 1usize << ((w0 >> 9) & 3);
            offs += 4 * numcols;

            let mut x = i32::from(w3 & 0x1FF);
            let mut y = 384 - 16 - i32::from(w0 & 0x1FF);
            if is_ppan {
                y -= 7 + 128;
                if y < 0 {
                    y += 512;
                }
            } else {
                x = (x - 16) & 0x1FF;
            }

            let code = usize::from(w1);
            let color = usize::from(w2 & cmask) | chigh;
            let pal_base = (color * 16) & 0x1FFF;
            let pal = &self.palette_rgba[pal_base..pal_base + 16];
            let behind_hi_tile = !pri_enabled || (w2 & 0x80) == 0;
            let flipx = (w2 & 0x0100) != 0;
            let flipy = (w2 & 0x0200) != 0;

            if flipx {
                x += 16 * (numcols as i32 - 1);
            }

            for col in 0..numcols {
                let mut s_ptr = (8 * col) as i32 + if !flipy { numrows as i32 - 1 } else { 0 };
                for row in 0..numrows {
                    let sy_base = y - (row as i32) * 16 - VIS_MIN_Y;
                    if sy_base + 16 > 0 && sy_base < SCREEN_H as i32 {
                        let raw_tile = code.wrapping_add(s_ptr as usize);
                        let tile =
                            if spr_pow2 { raw_tile & spr_mask } else { raw_tile % num_sprites };
                        let src_base = tile * 256;
                        let py_start = (-sy_base).max(0) as usize;
                        let py_end = (SCREEN_H as i32 - sy_base).min(16) as usize;
                        for wrap in [0i32, -512i32] {
                            let sx_base = x + wrap - VIS_MIN_X;
                            if sx_base + 16 <= 0 || sx_base >= SCREEN_W as i32 {
                                continue;
                            }
                            let px_start = (-sx_base).max(0) as usize;
                            let px_end = (SCREEN_W as i32 - sx_base).min(16) as usize;
                            let dst_x = (sx_base + px_start as i32) as usize;
                            let span = px_end - px_start;
                            for py in py_start..py_end {
                                let dy = (sy_base + py as i32) as usize;
                                let spy = if flipy { 15 - py } else { py };
                                let src_row =
                                    &self.sprites[src_base + spy * 16..src_base + spy * 16 + 16];
                                let row_off = dy * SCREEN_W + dst_x;
                                let dst_slice = &mut fb_px[row_off..row_off + span];
                                let pri_slice = &mut pri_buf[row_off..row_off + span];
                                if flipx {
                                    for ((d, p), &pen) in dst_slice
                                        .iter_mut()
                                        .zip(pri_slice.iter_mut())
                                        .zip(src_row[16 - px_end..16 - px_start].iter().rev())
                                    {
                                        // The first sprite to cover a pixel keeps it, hidden behind a
                                        // high tile or not (MAME `prio_transpen` marks the pixel 31).
                                        let pri = *p;
                                        if pen != 0 && pri != 2 {
                                            *p = 2;
                                            if !behind_hi_tile || pri == 0 {
                                                *d = pal[usize::from(pen)];
                                            }
                                        }
                                    }
                                } else {
                                    for ((d, p), &pen) in dst_slice
                                        .iter_mut()
                                        .zip(pri_slice.iter_mut())
                                        .zip(&src_row[px_start..px_end])
                                    {
                                        let pri = *p;
                                        if pen != 0 && pri != 2 {
                                            *p = 2;
                                            if !behind_hi_tile || pri == 0 {
                                                *d = pal[usize::from(pen)];
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if flipy {
                        s_ptr += 1;
                    } else {
                        s_ptr -= 1;
                    }
                }
                if flipx {
                    x -= 16;
                } else {
                    x += 16;
                }
            }
        }
    }
}

/// Main V33 bus adapter for M92.
struct M92MainBus<'a>(&'a mut M92State);

impl V30Bus for M92MainBus<'_> {
    #[inline(always)]
    fn read_u8(&mut self, addr: u32) -> u8 {
        self.0.main_read_u8(addr)
    }

    #[inline(always)]
    fn read_u16(&mut self, addr: u32) -> u16 {
        let a = addr & 0xF_FFFF;
        if a < 0x7FFFF {
            let i = a as usize;
            return u16::from_le_bytes([self.0.main_rom[i], self.0.main_rom[i + 1]]);
        }
        if (0xE0000..0xEFFFF).contains(&a) {
            let i = (a - 0xE0000) as usize;
            return u16::from_le_bytes([self.0.work_ram[i], self.0.work_ram[i + 1]]);
        }
        let lo = self.0.main_read_u8(a);
        let hi = self.0.main_read_u8((a + 1) & 0xF_FFFF);
        u16::from_le_bytes([lo, hi])
    }

    #[inline(always)]
    fn write_u8(&mut self, addr: u32, val: u8) {
        self.0.main_write_u8(addr, val);
    }

    #[inline(always)]
    fn write_u16(&mut self, addr: u32, val: u16) {
        let a = addr & 0xF_FFFF;
        let [lo, hi] = val.to_le_bytes();
        if (0xE0000..0xEFFFF).contains(&a) {
            let i = (a - 0xE0000) as usize;
            self.0.work_ram[i] = lo;
            self.0.work_ram[i + 1] = hi;
            return;
        }
        self.0.main_write_u8(a, lo);
        self.0.main_write_u8((a + 1) & 0xF_FFFF, hi);
    }

    #[inline(always)]
    fn fetch_u16(&mut self, addr: u32) -> u16 {
        self.read_u16(addr)
    }

    fn in_u8(&mut self, port: u16) -> u8 {
        self.0.main_in_u8(port)
    }

    fn out_u8(&mut self, port: u16, val: u8) {
        self.0.main_out_u8(port, val);
    }

    fn out_u16(&mut self, port: u16, val: u16) {
        if port == 0xC0 && self.0.profile.mem != M92MemKind::Ppan {
            self.0.sound_in_reset = val == 0;
            return;
        }
        let [lo, hi] = val.to_le_bytes();
        self.0.main_out_u8(port, lo);
        self.0.main_out_u8(port.wrapping_add(1), hi);
    }

    fn poll_irq(&mut self) -> Option<u8> {
        self.0.pic.poll_irq()
    }

    fn ack_irq(&mut self, _vec: u8) {
        let _ = self.0.pic.acknowledge();
    }
}

/// Sound V35 bus adapter for M92 (decrypts opcodes via per-game Software Guard table).
struct M92SoundBus<'a>(&'a mut M92State);

impl V30Bus for M92SoundBus<'_> {
    #[inline(always)]
    fn read_u8(&mut self, addr: u32) -> u8 {
        self.0.sound_read_u8(addr)
    }

    #[inline(always)]
    fn read_u16(&mut self, addr: u32) -> u16 {
        let a = addr & 0xF_FFFF;
        if a < 0x1FFFF && (a as usize + 1) < self.0.sound_rom.len() {
            let i = a as usize;
            return u16::from_le_bytes([self.0.sound_rom[i], self.0.sound_rom[i + 1]]);
        }
        if (0xA0000..0xA3FFF).contains(&a) {
            let i = (a - 0xA0000) as usize;
            return u16::from_le_bytes([self.0.sound_ram[i], self.0.sound_ram[i + 1]]);
        }
        let lo = self.0.sound_read_u8(a);
        let hi = self.0.sound_read_u8((a + 1) & 0xF_FFFF);
        u16::from_le_bytes([lo, hi])
    }

    #[inline(always)]
    fn write_u8(&mut self, addr: u32, val: u8) {
        self.0.sound_write_u8(addr, val);
    }

    #[inline(always)]
    fn write_u16(&mut self, addr: u32, val: u16) {
        let a = addr & 0xF_FFFF;
        let [lo, hi] = val.to_le_bytes();
        if (0xA0000..0xA3FFF).contains(&a) {
            let i = (a - 0xA0000) as usize;
            self.0.sound_ram[i] = lo;
            self.0.sound_ram[i + 1] = hi;
            return;
        }
        self.0.sound_write_u8(a, lo);
        self.0.sound_write_u8((a + 1) & 0xF_FFFF, hi);
    }

    #[inline(always)]
    fn fetch_u16(&mut self, addr: u32) -> u16 {
        self.read_u16(addr)
    }

    #[inline(always)]
    fn fetch_op_u8(&mut self, addr: u32) -> u8 {
        let raw = self.0.sound_read_u8(addr);
        if let Some(table) = self.0.profile.sound_decrypt { table[usize::from(raw)] } else { raw }
    }

    /// The sound ROM and the sound RAM, which only this CPU writes (MAME `m92.cpp`
    /// `sound_map`). Its interrupt inputs change only between runs.
    fn read_is_pure(&self, addr: u32) -> bool {
        matches!(addr, 0x00000..=0x1FFFF | 0xA0000..=0xA3FFF | 0xFFFF0..=0xFFFFF)
    }
}

/// Complete Irem M92 arcade board driver.
pub struct M92Driver {
    desc: &'static RomSetDesc,
    main_cpu: V30,
    sound_cpu: Option<V30>,
    state: M92State,

    fb: Vec<u8>,
    pri_buf: Vec<u8>,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    ga20_buf: Vec<i16>,
    oki_buf: Vec<i16>,

    main_cyc_frac: f64,
    sound_cyc_frac: f64,
    ym_sample_frac: f64,
    out_sample_frac: f64,
}

/// Instantiates an [`M92Driver`] for a loaded ROM set and configuration.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let profile = profile_for(rom_set.desc.shortname);

    let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
    if main_rom.len() < 0x100000 {
        main_rom.resize(0x100000, 0);
    }
    let sound_rom = rom_set.region("soundcpu").map(<[u8]>::to_vec).unwrap_or_default();
    let ga20_rom = rom_set.region("irem").map(<[u8]>::to_vec).unwrap_or_default();

    // `ppan` bootleg builds its 1 MiB OKI ROM by mirroring slices of `okidata`.
    let oki_rom = if profile.mem == M92MemKind::Ppan {
        let mut buf = vec![0u8; 0x100000];
        if let Some(raw) = rom_set.region("okidata") {
            let copies: [(usize, usize); 8] = [
                (0x00000, 0x00000),
                (0x20000, 0x20000),
                (0x00000, 0x40000),
                (0x40000, 0x60000),
                (0x00000, 0x80000),
                (0x60000, 0xA0000),
                (0x00000, 0xC0000),
                (0x00000, 0xE0000),
            ];
            for (src, dst) in copies {
                if src + 0x20000 <= raw.len() {
                    buf[dst..dst + 0x20000].copy_from_slice(&raw[src..src + 0x20000]);
                }
            }
        }
        buf
    } else {
        Vec::new()
    };

    let gfx1_raw = rom_set.require_region("gfx1")?;
    let (tiles, num_tiles) = decode_8x8_planar4(gfx1_raw);
    let gfx2_raw = rom_set.require_region("gfx2")?;
    let (sprites, num_sprites) = if profile.linear_sprites {
        decode_16x16_planar4_linear(gfx2_raw)
    } else {
        decode_16x16_planar4_split(gfx2_raw)
    };

    let eeprom = if profile.mem == M92MemKind::BankedEeprom {
        Some(Eeprom2864::new(rom_set.region("eeprom")))
    } else {
        None
    };

    let oki = if profile.mem == M92MemKind::Ppan { Some(Oki6295::new(true)) } else { None };
    let sound_cpu =
        if profile.sound_decrypt.is_some() { Some(V30::with_model(V30Model::V35)) } else { None };

    let mut state = M92State {
        profile,
        main_rom,
        sound_rom,
        ga20_rom,
        oki_rom,
        tiles,
        num_tiles,
        sprites,
        num_sprites,
        work_ram: vec![0; 0x10000],
        vram: vec![0; 0x10000],
        sound_ram: vec![0; 0x4000],
        spriteram: vec![0; 0x800],
        spriteram_buf: vec![0; 0x400],
        paletteram: vec![0; 0x1000],
        palette_live: vec![0; 0x2000],
        palette_rgba: vec![[0, 0, 0, 0xFF]; 0x2000],
        eeprom,
        pic: Pic8259::new(),
        soundlatch: SoundLatch8::new(),
        soundlatch2: SoundLatch8::new(),
        ym2151: Ym2151::new(),
        ga20: IremGa20::new(SOUND_CHIP_HZ),
        oki,
        oki_bank: 0,
        main_bank: 0,
        sound_in_reset: false,
        dmacontrol: [0; 8],
        videocontrol: 0,
        dma_busy: true,
        dma_cycles_left: 0,
        pf_control: [[0; 4]; 3],
        pf_master_control: [0; 4],
        raster_irq_pos: -1,
        flip_screen: false,
        p1_p2: 0xFFFF,
        coins_dsw3: 0xFFFF,
        dsw: profile.default_dsw,
        p3_p4: 0xFFFF,
        config: *config,
    };
    state.reset();

    Ok(Box::new(M92Driver {
        desc: rom_set.desc,
        main_cpu: V30::with_model(V30Model::V33),
        sound_cpu,
        state,
        fb: vec![0; SCREEN_W * SCREEN_H * 4],
        pri_buf: vec![0; SCREEN_W * SCREEN_H],
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        ym_buf: Vec::with_capacity(2048 * 2),
        ga20_buf: Vec::with_capacity(1024),
        oki_buf: Vec::with_capacity(1024),
        main_cyc_frac: 0.0,
        sound_cyc_frac: 0.0,
        ym_sample_frac: 0.0,
        out_sample_frac: 0.0,
    }))
}

impl ArcadeDriver for M92Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.state.profile.mem == M92MemKind::Ppan {
            "Irem M92 (bootleg): NEC V33 @ 9 MHz + OKI6295 + 3x Playfields".into()
        } else {
            "Irem M92: NEC V33 @ 9 MHz + V35 Sound @ 14.3 MHz + YM2151 + GA20".into()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.update_inputs(input);
        self.ym_buf.clear();
        self.ga20_buf.clear();
        self.oki_buf.clear();

        let speed_pct = u64::from(self.state.config.cpu_speed_percent.clamp(25, 400));
        // 424x262 pixels at 26.666666 MHz / 4 (`m92.cpp` `set_raw`): frames start at VBLANK (line
        // 248), each CPU on its own clock. The scanline timer first fires at line 0, so the lines
        // before it raise nothing at power on.
        // Each line ends where MAME's scanline timer ends the CPUs' slices (`frame::line_end`).
        // `set_raw` takes the pixel clock as a whole number: 26.666666 MHz / 4 is 6,666,666 Hz.
        let (pixel_num, line_den) = (6_666_666, 424);
        let frame_den = line_den * VTOTAL as u64;
        let main_clock = MAIN_CLOCK_HZ as u64 * speed_pct / 100;
        let (main_start, main_end) =
            crate::frame::bounds_rate(self.main_cpu.cycles(), main_clock, pixel_num, frame_den);
        let main_line0 = (crate::frame::index_rate(main_end, main_clock, pixel_num, frame_den) - 1)
            * VTOTAL as u64;
        let sound_line0 = self.sound_cpu.as_ref().map_or(0, |scpu| {
            let clock = SOUND_CPU_HZ as u64;
            let (_, end) = crate::frame::bounds_rate(scpu.cycles(), clock, pixel_num, frame_den);
            (crate::frame::index_rate(end, clock, pixel_num, frame_den) - 1) * VTOTAL as u64
        });
        let vblank_line = VIS_MIN_Y as usize + SCREEN_H;
        let line_sec = 1.0 / (REFRESH_HZ * VTOTAL as f64);
        let ym_per_line = (f64::from(SOUND_CHIP_HZ) / 64.0) * line_sec;

        for l in 0..VTOTAL {
            let scanline = (vblank_line + l) % VTOTAL;
            let timed = main_start >= 0 || scanline < vblank_line;
            let in_vis = scanline >= VIS_MIN_Y as usize && scanline < VIS_MIN_Y as usize + SCREEN_H;
            if render_video && in_vis {
                self.state.render_scanline(
                    scanline - VIS_MIN_Y as usize,
                    &mut self.fb,
                    &mut self.pri_buf,
                );
            }

            // Raster IRQ (IR2) and VBLANK IRQ (IR0 at scanline 248).
            let raster_hit = timed && scanline as i32 == self.state.raster_irq_pos;
            self.state.pic.set_ir(2, raster_hit);
            self.state.pic.set_ir(0, timed && scanline == vblank_line);

            let next = l as i64 + 1;
            let m_target =
                crate::frame::line_end(main_line0 + next as u64, main_clock, pixel_num, line_den);
            let m_cyc = m_target.saturating_sub(self.main_cpu.cycles()) as u32;
            if m_cyc > 0 {
                let mut bus = M92MainBus(&mut self.state);
                let ran = run_v30(&mut self.main_cpu, &mut bus, m_cyc);
                self.state.tick_dma(ran);
            }

            if let Some(ref mut scpu) = self.sound_cpu {
                let s_target = crate::frame::line_end(
                    sound_line0 + next as u64,
                    SOUND_CPU_HZ as u64,
                    pixel_num,
                    line_den,
                );
                let s_cyc = s_target.saturating_sub(scpu.cycles()) as u32;
                if self.state.sound_in_reset {
                    scpu.reset();
                } else {
                    scpu.set_intp(0, self.state.ym2151.irq());
                    scpu.set_intp(1, self.state.soundlatch.pending);
                    if s_cyc > 0 {
                        let mut sbus = M92SoundBus(&mut self.state);
                        scpu.run(&mut sbus, s_cyc);
                    }
                    scpu.set_intp(0, self.state.ym2151.irq());
                    scpu.set_intp(1, self.state.soundlatch.pending);
                }
            }

            self.ym_sample_frac += ym_per_line;
            let ym_n = self.ym_sample_frac as u32;
            self.ym_sample_frac -= f64::from(ym_n);
            if ym_n > 0 {
                if render_audio && self.sound_cpu.is_some() {
                    for _ in 0..ym_n {
                        let (l, r) = self.state.ym2151.step_sample();
                        self.ym_buf.push(l);
                        self.ym_buf.push(r);
                    }
                } else {
                    self.state.ym2151.step_timers_only(ym_n);
                }
            }
        }

        if render_video {
            self.state.draw_sprites(&mut self.fb, &mut self.pri_buf);
        }

        self.out_sample_frac += f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ;
        let out_frames = self.out_sample_frac as usize;
        self.out_sample_frac -= out_frames as f64;

        self.mixer.begin_frame(out_frames);
        if render_audio {
            if self.sound_cpu.is_some() {
                // MAME mixes both YM2151 outputs into one speaker at 0.4 each and both GA20
                // outputs at 1.0 each (`m92.cpp`): 0.8 and 2.0 on each channel here.
                self.mixer.mix_resampled_stereo(&self.ym_buf, 205);
                self.ga20_buf.resize(out_frames, 0);
                self.state.ga20.step_samples(
                    &self.state.ga20_rom,
                    DEFAULT_SAMPLE_RATE,
                    &mut self.ga20_buf,
                );
                self.mixer.mix_mono(&self.ga20_buf, 512);
            } else if let Some(ref mut oki) = self.state.oki {
                let base = self.state.oki_bank * 0x40000;
                let end = (base + 0x40000).min(self.state.oki_rom.len());
                let slice = if base < end { &self.state.oki_rom[base..end] } else { &[] };
                let oki_native = ((1_000_000.0 / 132.0) / REFRESH_HZ).round() as usize;
                self.oki_buf.clear();
                for _ in 0..oki_native {
                    self.oki_buf.push(oki.step_sample(slice));
                }
                self.mixer.mix_resampled_mono(&self.oki_buf, 220);
            }
        } else {
            // Advance GA20 sample positions deterministically even when audio is muted.
            for _ in 0..out_frames {
                let _ = self.state.ga20.step_sample(&self.state.ga20_rom, DEFAULT_SAMPLE_RATE);
            }
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        if let Some(ref mut scpu) = self.sound_cpu {
            scpu.reset();
        }
        self.state.reset();
        self.fb.fill(0);
        self.pri_buf.fill(0);
        self.mixer.reset();
        self.main_cyc_frac = 0.0;
        self.sound_cyc_frac = 0.0;
        self.ym_sample_frac = 0.0;
        self.out_sample_frac = 0.0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.fb }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.config = *config;
    }

    fn nvram(&self) -> Option<&[u8]> {
        self.state.eeprom.as_ref().map(|e| e.data.as_slice())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if let Some(ref mut ep) = self.state.eeprom {
            ep.load(data);
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"IM92", 1, |io, _| {
            self.main_cpu.state(io);
            if let Some(ref mut scpu) = self.sound_cpu {
                scpu.state(io);
            }
            self.state.work_ram.state(io);
            self.state.vram.state(io);
            self.state.sound_ram.state(io);
            self.state.spriteram.state(io);
            self.state.spriteram_buf.state(io);
            self.state.paletteram.state(io);
            self.state.palette_live.state(io);
            if io.loading() {
                for (i, &w) in self.state.palette_live.iter().enumerate() {
                    self.state.palette_rgba[i] = xbgr555_to_rgba(w);
                }
            }
            if let Some(ref mut ep) = self.state.eeprom {
                ep.state(io);
            }
            self.state.pic.state(io);
            self.state.soundlatch.state(io);
            self.state.soundlatch2.state(io);
            self.state.ym2151.state(io);
            self.state.ga20.state(io);
            if let Some(ref mut oki) = self.state.oki {
                oki.state(io);
            }
            let mut ob = self.state.oki_bank as u8;
            ob.state(io);
            self.state.oki_bank = usize::from(ob);
            let mut mb = self.state.main_bank as u8;
            mb.state(io);
            self.state.main_bank = usize::from(mb);
            self.state.sound_in_reset.state(io);
            self.state.dmacontrol.state(io);
            self.state.videocontrol.state(io);
            self.state.dma_busy.state(io);
            self.state.dma_cycles_left.state(io);
            for pf in &mut self.state.pf_control {
                pf.state(io);
            }
            self.state.pf_master_control.state(io);
            self.state.raster_irq_pos.state(io);
            self.state.flip_screen.state(io);
            self.mixer.state(io);
            self.main_cyc_frac.state(io);
            self.sound_cyc_frac.state(io);
            self.ym_sample_frac.state(io);
            self.out_sample_frac.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.work_ram)
    }
}

/// Returns all static ROM set descriptors for the M92 driver family.
#[must_use]
pub fn rom_sets() -> &'static [&'static RomSetDesc] {
    m92_roms::ROM_SETS
}
