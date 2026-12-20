//! Capcom / Mitchell arcade board driver (`mitchell`: Pang / Buster Bros., Super Pang,
//! Block Block, Dokaben, Capcom World, Hatena, Quiz Tonosama, Quiz Sangokushi,
//! Mahjong Gakuen 1 & 2, Poker Ladies, Super Marukin-Ban, Monsters World).
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/capcom/mitchell.cpp`, `src/mame/capcom/kabuki.cpp`, BSD-3-Clause).
//!
//! - Main CPU: Z80 (Kabuki custom encrypted Z80 on Capcom/Mitchell PCBs, plain Z80 on
//!   `mgakuen` and decrypted bootlegs) at 8.0 MHz (`16 MHz / 2`), 16 KiB ROM banking at
//!   `$8000-$BFFF`.
//! - Video: 384x240 visible from 512x256 (`64..448, 8..248`), 64x32 8x8 4bpp tilemap,
//!   127 16x16 4bpp sprites, banked palette RAM (`xRGB_444` LE, 2048 entries; 1024 on
//!   `mgakuen`), banked char/sprite RAM (`$D000-$DFFF`).
//! - Audio: Yamaha YM2413 (OPLL) at 4.0 MHz + OKI MSM6295 ADPCM at 1.0 MHz (Pin 7 high,
//!   2x 256 KiB banks); or dedicated Z80 + OKI6295 on `mstworld`.
//! - NVRAM: 93C46 16-bit Microwire serial EEPROM + optional battery-backed work RAM.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette, rgb444_to_rgba};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2413::Opll;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    DecodedGfx, GfxLayout, KabukiKey, YM2413_PATCHES, mitchell_decode, scale_cycles,
};
use crate::cps1::eeprom::Eeprom93c46;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Mitchell / Pang hardware.
pub const DRIVER_ID: &str = "mitchell";

const SCREEN_W: u32 = 384;
const SCREEN_H: u32 = 240;
const MAIN_CLOCK_HZ: u64 = 8_000_000;
const OKI_CLOCK_HZ: u64 = 1_000_000;
const MSTWORLD_AUDIO_CLOCK_HZ: u64 = 6_000_000;
/// Monsters World's main Z80: a TMPZ84C00AP-6 on the 12 MHz crystal halved, as on TCH's Speed
/// Spin board (MAME `mitchell.cpp` board notes, `speedspn.cpp`).
const MSTWORLD_MAIN_CLOCK_HZ: u64 = 6_000_000;

/// Hardware variant within the Mitchell family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MitchellVariant {
    /// Early unencrypted board (`mgakuen`, `7toitsu`): no RAM/palette banking, 1024 colors, DSW0/1.
    Mgakuen,
    /// Marukin-layout char GFX (32 bytes/char): `mgakuen2`, `pkladies*`, `marukin*`.
    Marukin,
    /// Standard Mitchell / Pang board: `pang*`, `dokaben*`, `cworld`, `hatena`, `spang*`, `qtono1`, `qsangoku`, `block*`.
    Pang,
    /// Monsters World (`mstworld`): dedicated Z80 audio CPU + OKI6295, inverted/custom GFX, descrambled ROM.
    Mstworld,
}

/// Input layout variant within the Mitchell family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InputMode {
    /// Standard joystick + 2 buttons (`pang`, `spang`, `dokaben`, `mstworld`).
    Joystick,
    /// 4-button quiz (`cworld`, `hatena`, `qtono1`, `qsangoku`).
    Quiz,
    /// Mahjong / Poker matrix (`mgakuen`, `mgakuen2`, `pkladies`, `marukin`).
    Mahjong,
    /// Block Block dial + joystick (`block*`).
    Block,
}

#[derive(Clone, Copy, Debug)]
struct GameProfile {
    variant: MitchellVariant,
    input_mode: InputMode,
    kabuki: Option<KabukiKey>,
    bootleg_split: bool,
    refresh_hz: f64,
    has_nvram: bool,
    /// With a blank EEPROM the game waits at power on for START 2, which initializes it
    /// (the operator's setup); START 2 reads pressed until the game first writes the EEPROM.
    blank_eeprom_start2: bool,
}

const KEY_MGAKUEN2: KabukiKey = KabukiKey::new(0x7654_3210, 0x0123_4567, 0xAA55, 0xA5);
const KEY_PANG: KabukiKey = KabukiKey::new(0x0123_4567, 0x7654_3210, 0x6548, 0x24);
const KEY_CWORLD: KabukiKey = KabukiKey::new(0x0415_2637, 0x4051_6273, 0x5751, 0x43);
const KEY_HATENA: KabukiKey = KabukiKey::new(0x4567_0123, 0x4567_0123, 0x5751, 0x43);
const KEY_SPANG: KabukiKey = KabukiKey::new(0x4567_0123, 0x4567_0123, 0x5852, 0x43);
const KEY_SPANGJ: KabukiKey = KabukiKey::new(0x4512_3670, 0x6701_2345, 0x55AA, 0x5A);
const KEY_SBBROS: KabukiKey = KabukiKey::new(0x4567_0123, 0x4567_0123, 0x2130, 0x12);
const KEY_MARUKIN: KabukiKey = KabukiKey::new(0x5432_1076, 0x5432_1076, 0x4854, 0x4F);
const KEY_QTONO1: KabukiKey = KabukiKey::new(0x1234_5670, 0x1234_5670, 0x1111, 0x11);
const KEY_QSANGOKU: KabukiKey = KabukiKey::new(0x2345_6701, 0x2345_6701, 0x1828, 0x18);
const KEY_BLOCK: KabukiKey = KabukiKey::new(0x0246_1357, 0x6420_7531, 0x0002, 0x01);

fn game_profile(shortname: &str) -> GameProfile {
    match shortname {
        "mgakuen" | "7toitsu" => GameProfile {
            variant: MitchellVariant::Mgakuen,
            input_mode: InputMode::Mahjong,
            kabuki: None,
            bootleg_split: false,
            refresh_hz: 60.0,
            has_nvram: false,
            blank_eeprom_start2: false,
        },
        "mgakuen2" | "pkladies" | "pkladiesl" | "pkladiesla" => GameProfile {
            variant: MitchellVariant::Marukin,
            input_mode: InputMode::Mahjong,
            kabuki: Some(KEY_MGAKUEN2),
            bootleg_split: false,
            refresh_hz: 60.0,
            has_nvram: false,
            blank_eeprom_start2: false,
        },
        "marukin" | "marukina" => GameProfile {
            variant: MitchellVariant::Marukin,
            input_mode: InputMode::Mahjong,
            kabuki: Some(KEY_MARUKIN),
            bootleg_split: false,
            refresh_hz: 60.0,
            has_nvram: false,
            blank_eeprom_start2: false,
        },
        "dokaben" | "dokaben2" => GameProfile {
            variant: MitchellVariant::Pang,
            input_mode: InputMode::Joystick,
            kabuki: Some(KEY_MGAKUEN2),
            bootleg_split: false,
            refresh_hz: 57.42,
            has_nvram: false,
            blank_eeprom_start2: false,
        },
        "pang" | "bbros" | "pompingw" => GameProfile {
            variant: MitchellVariant::Pang,
            input_mode: InputMode::Joystick,
            kabuki: Some(KEY_PANG),
            bootleg_split: false,
            refresh_hz: 57.42,
            has_nvram: false,
            blank_eeprom_start2: false,
        },
        "pangb" | "pangbold" | "pangb2" => GameProfile {
            variant: MitchellVariant::Pang,
            input_mode: InputMode::Joystick,
            kabuki: None,
            bootleg_split: true,
            refresh_hz: 57.42,
            has_nvram: false,
            blank_eeprom_start2: false,
        },
        "cworld" => GameProfile {
            variant: MitchellVariant::Pang,
            input_mode: InputMode::Quiz,
            kabuki: Some(KEY_CWORLD),
            bootleg_split: false,
            refresh_hz: 57.42,
            has_nvram: false,
            blank_eeprom_start2: false,
        },
        "hatena" => GameProfile {
            variant: MitchellVariant::Pang,
            input_mode: InputMode::Quiz,
            kabuki: Some(KEY_HATENA),
            bootleg_split: false,
            refresh_hz: 57.42,
            has_nvram: false,
            blank_eeprom_start2: false,
        },
        "spang" => GameProfile {
            variant: MitchellVariant::Pang,
            input_mode: InputMode::Joystick,
            kabuki: Some(KEY_SPANG),
            bootleg_split: false,
            refresh_hz: 57.42,
            has_nvram: true,
            blank_eeprom_start2: false,
        },
        "sbbros" => GameProfile {
            variant: MitchellVariant::Pang,
            input_mode: InputMode::Joystick,
            kabuki: Some(KEY_SBBROS),
            bootleg_split: false,
            refresh_hz: 57.42,
            has_nvram: true,
            blank_eeprom_start2: false,
        },
        "spangj" => GameProfile {
            variant: MitchellVariant::Pang,
            input_mode: InputMode::Joystick,
            kabuki: Some(KEY_SPANGJ),
            bootleg_split: false,
            refresh_hz: 57.42,
            has_nvram: true,
            blank_eeprom_start2: false,
        },
        "mstworld" => GameProfile {
            variant: MitchellVariant::Mstworld,
            input_mode: InputMode::Joystick,
            kabuki: None,
            bootleg_split: true,
            refresh_hz: 60.0,
            has_nvram: false,
            blank_eeprom_start2: false,
        },
        "qtono1" => GameProfile {
            variant: MitchellVariant::Pang,
            input_mode: InputMode::Quiz,
            kabuki: Some(KEY_QTONO1),
            bootleg_split: false,
            refresh_hz: 57.42,
            has_nvram: false,
            blank_eeprom_start2: true,
        },
        "qsangoku" => GameProfile {
            variant: MitchellVariant::Pang,
            input_mode: InputMode::Quiz,
            kabuki: Some(KEY_QSANGOKU),
            bootleg_split: false,
            refresh_hz: 57.42,
            has_nvram: false,
            blank_eeprom_start2: true,
        },
        "block" | "blockr1" | "blockr2" | "blockj" => GameProfile {
            variant: MitchellVariant::Pang,
            input_mode: InputMode::Block,
            kabuki: Some(KEY_BLOCK),
            bootleg_split: false,
            refresh_hz: 57.42,
            has_nvram: true,
            blank_eeprom_start2: false,
        },
        "blockbl" => GameProfile {
            variant: MitchellVariant::Pang,
            input_mode: InputMode::Block,
            kabuki: None,
            bootleg_split: true,
            refresh_hz: 57.42,
            has_nvram: true,
            blank_eeprom_start2: false,
        },
        _ => GameProfile {
            variant: MitchellVariant::Pang,
            input_mode: InputMode::Joystick,
            kabuki: Some(KEY_PANG),
            bootleg_split: false,
            refresh_hz: 57.42,
            has_nvram: false,
            blank_eeprom_start2: false,
        },
    }
}

fn unpack_main_roms(shortname: &str, profile: GameProfile, raw: &[u8]) -> (Vec<u8>, Vec<u8>) {
    if let Some(key) = profile.kabuki {
        return mitchell_decode(raw, key);
    }
    if shortname == "mstworld" {
        // Descramble mw-1.rom per MAME mstworld_state::init_mstworld.
        const TABLE: [i32; 40] = [
            0, 0, 1, 1, -1, -1, -1, -1, 10, 4, 5, 13, 7, 17, 21, 2, 18, 9, 15, 3, 6, 11, 19, 8, -1,
            -1, -1, -1, -1, -1, -1, -1, 20, 20, 14, 14, 16, 16, 12, 12,
        ];
        // Slots the table leaves out (-1) keep the ROM's own bytes at that place.
        let mut whole = raw.to_vec();
        whole.resize(0xA0000, 0);
        let mut data = whole[..0x50000].to_vec();
        let mut ops = whole[0x50000..].to_vec();
        for i in 0..20 {
            let d_src = TABLE[i * 2];
            let o_src = TABLE[i * 2 + 1];
            if d_src >= 0 {
                let soff = (d_src as usize) * 0x4000;
                let doff = i * 0x4000;
                if soff + 0x4000 <= raw.len() && doff + 0x4000 <= data.len() {
                    data[doff..doff + 0x4000].copy_from_slice(&raw[soff..soff + 0x4000]);
                }
            }
            if o_src >= 0 {
                let soff = (o_src as usize) * 0x4000;
                let doff = i * 0x4000;
                if soff + 0x4000 <= raw.len() && doff + 0x4000 <= ops.len() {
                    ops[doff..doff + 0x4000].copy_from_slice(&raw[soff..soff + 0x4000]);
                }
            }
        }
        return (ops, data);
    }
    if profile.bootleg_split {
        // Pre-decrypted opcode + data bootlegs (pangb, pangbold, pangb2, blockbl).
        // Manifest loads full continued ROMs contiguously into 0xA0000 maincpu region:
        // - Fixed 0x10000 ROM at 0x50000: [0x50000..0x58000] = opcodes, [0x58000..0x60000] = data.
        // - Bank ROMs:
        //   * pangb / pangbold: opcodes at 0x60000..0x80000, data at 0x10000..0x30000.
        //   * pangb2: 0x40000 ROM at 0x60000 -> [0x60000..0x80000] = opcodes, [0x80000..0xA0000] = data.
        //   * blockbl: 0x40000 ROM at 0x60000 -> [0x60000..0x80000] = opcodes, [0x80000..0xA0000] = data (0x10000..0x30000),
        //              plus 0x20000 data ROM at 0x30000..0x50000.
        let mut ops = vec![0u8; 0x50000];
        let mut data = vec![0u8; 0x50000];
        if raw.len() >= 0x60000 {
            ops[0x00000..0x08000].copy_from_slice(&raw[0x50000..0x58000]);
            data[0x00000..0x08000].copy_from_slice(&raw[0x58000..0x60000]);
        }
        if raw.len() >= 0x80000 {
            ops[0x10000..0x30000].copy_from_slice(&raw[0x60000..0x80000]);
        }
        match shortname {
            "pangb2" => {
                if raw.len() >= 0xA0000 {
                    data[0x10000..0x30000].copy_from_slice(&raw[0x80000..0xA0000]);
                }
            }
            "blockbl" => {
                if raw.len() >= 0xA0000 {
                    data[0x10000..0x30000].copy_from_slice(&raw[0x80000..0xA0000]);
                    data[0x30000..0x50000].copy_from_slice(&raw[0x30000..0x50000]);
                    ops[0x30000..0x50000].copy_from_slice(&raw[0x30000..0x50000]);
                }
            }
            _ => {
                // pangb / pangbold
                if raw.len() >= 0x30000 {
                    data[0x10000..0x30000].copy_from_slice(&raw[0x10000..0x30000]);
                }
            }
        }
        return (ops, data);
    }
    // Unencrypted (mgakuen / 7toitsu)
    (raw.to_vec(), raw.to_vec())
}

fn decode_mitchell_gfx(
    variant: MitchellVariant,
    chars_rom: &[u8],
    sprites_rom: &[u8],
) -> (DecodedGfx, DecodedGfx) {
    if variant == MitchellVariant::Mstworld {
        let chars_inv: Vec<u8> = chars_rom.iter().map(|b| !b).collect();
        let spr_inv: Vec<u8> = sprites_rom.iter().map(|b| !b).collect();
        let c_frac = (chars_inv.len() * 8) / 4;
        let char_layout = GfxLayout {
            width: 8,
            height: 8,
            plane_offsets: &[c_frac * 2, c_frac * 3, 0, c_frac],
            x_offsets: &[7, 6, 5, 4, 3, 2, 1, 0],
            y_offsets: &[0, 8, 16, 24, 32, 40, 48, 56],
            char_increment: 64,
        };
        let s_frac = (spr_inv.len() * 8) / 2;
        let spr_layout = GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &[4, 0, s_frac + 4, s_frac],
            x_offsets: &[0, 1, 2, 3, 8, 9, 10, 11, 256, 257, 258, 259, 264, 265, 266, 267],
            y_offsets: &[0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240],
            char_increment: 512,
        };
        let chars = DecodedGfx::decode_count(&chars_inv, &char_layout, chars_inv.len() / 32);
        let sprites = DecodedGfx::decode_count(&spr_inv, &spr_layout, spr_inv.len() / 128);
        return (chars, sprites);
    }

    let chars = match variant {
        MitchellVariant::Mgakuen | MitchellVariant::Marukin => {
            let layout = GfxLayout {
                width: 8,
                height: 8,
                plane_offsets: &[12, 8, 4, 0],
                x_offsets: &[0, 1, 2, 3, 16, 17, 18, 19],
                y_offsets: &[0, 32, 64, 96, 128, 160, 192, 224],
                char_increment: 256,
            };
            DecodedGfx::decode_count(chars_rom, &layout, (chars_rom.len() / 32).min(65536))
        }
        MitchellVariant::Pang => {
            let half = 32768 * 16 * 8;
            let layout = GfxLayout {
                width: 8,
                height: 8,
                plane_offsets: &[half + 4, half, 4, 0],
                x_offsets: &[0, 1, 2, 3, 8, 9, 10, 11],
                y_offsets: &[0, 16, 32, 48, 64, 80, 96, 112],
                char_increment: 128,
            };
            DecodedGfx::decode_count(chars_rom, &layout, 32768)
        }
        MitchellVariant::Mstworld => unreachable!(),
    };

    let spr_half = 2048 * 64 * 8;
    let spr_layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &[spr_half + 4, spr_half, 4, 0],
        x_offsets: &[0, 1, 2, 3, 8, 9, 10, 11, 256, 257, 258, 259, 264, 265, 266, 267],
        y_offsets: &[0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240],
        char_increment: 512,
    };
    let sprites = DecodedGfx::decode_count(sprites_rom, &spr_layout, 2048);
    (chars, sprites)
}

fn build_oki_rom(shortname: &str, loaded: &LoadedRomSet) -> Vec<u8> {
    if shortname == "mstworld" {
        // Reconstruct 1 MiB OKI space from user2 per MAME ROM_COPY rules.
        let u2 = loaded.region("user2").unwrap_or(&[]);
        let mut oki = vec![0u8; 0x100000];
        let copies = [
            (0x00000, 0x00000),
            (0x00000, 0x20000),
            (0x00000, 0x40000),
            (0x20000, 0x60000),
            (0x00000, 0x80000),
            (0x40000, 0xA0000),
            (0x00000, 0xC0000),
            (0x60000, 0xE0000),
        ];
        for (src_off, dst_off) in copies {
            if src_off + 0x20000 <= u2.len() {
                oki[dst_off..dst_off + 0x20000].copy_from_slice(&u2[src_off..src_off + 0x20000]);
            }
        }
        return oki;
    }
    loaded.region("oki").unwrap_or(&[]).to_vec()
}

struct MstworldAudioBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x800],
    oki: &'a mut Oki6295,
    oki_rom: &'a [u8],
    oki_bank: &'a mut u8,
    soundlatch: u8,
    /// The latch holds a byte the sound CPU has not read: its IRQ line (MAME `mitchell.cpp`
    /// `mstworld`, `data_pending_callback` to `INPUT_LINE_IRQ0`).
    latch_pending: &'a mut bool,
}

impl MstworldAudioBus<'_> {
    fn oki_bank_slice(&self) -> &[u8] {
        let base = usize::from(*self.oki_bank & 3) * 0x40000;
        if base < self.oki_rom.len() {
            let end = (base + 0x40000).min(self.oki_rom.len());
            &self.oki_rom[base..end]
        } else {
            self.oki_rom
        }
    }
}

impl Z80Bus for MstworldAudioBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.ram[usize::from(addr & 0x7FF)],
            0x9800 => self.oki.read_status(),
            0xA000 => {
                *self.latch_pending = false;
                self.soundlatch
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x87FF => self.ram[usize::from(addr & 0x7FF)] = val,
            0x9000 => *self.oki_bank = val & 3,
            0x9800 => {
                let bank = self.oki_bank_slice().to_vec();
                self.oki.write(val, &bank);
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.latch_pending
    }
}

struct MitchellMainBus<'a> {
    drv: &'a mut MitchellDriver,
    input: &'a FrameInput,
    in_vblank: bool,
}

impl MitchellMainBus<'_> {
    fn read_in0(&self) -> u8 {
        let mut v = 0xFFu8;
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        if p1.has(ArcadePad::COIN) {
            v &= !0x80;
        }
        match self.drv.profile.input_mode {
            InputMode::Mahjong => {}
            InputMode::Quiz => {
                if self.input.service_active || p1.has(ArcadePad::TEST) {
                    v &= !0x01;
                }
                if p1.has(ArcadePad::SERVICE) {
                    v &= !0x40;
                }
            }
            InputMode::Joystick | InputMode::Block => {
                if p1.has(ArcadePad::START) {
                    v &= !0x08;
                }
                if p2.has(ArcadePad::START) {
                    v &= !0x02;
                }
                if self.drv.profile.variant == MitchellVariant::Mstworld {
                    // Monsters World: COIN 2 at bit 5, SERVICE 1 at bit 6 (MAME `mstworld` IN0).
                    if p2.has(ArcadePad::COIN) {
                        v &= !0x20;
                    }
                    if p1.has(ArcadePad::SERVICE) {
                        v &= !0x40;
                    }
                } else if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::COIN) {
                    v &= !0x40;
                }
            }
        }
        v
    }

    fn read_player_in(&self, player: usize) -> u8 {
        let p = self.input.pads[player];
        let mut v = 0xFFu8;
        if self.drv.profile.variant == MitchellVariant::Mstworld {
            // Bit 0 of both player ports reads 0 (active high, unused); with it at 1 the game
            // never copies a stage's background to the screen (MAME `mstworld` IN1, IN2).
            v &= !0x01;
        }
        match self.drv.profile.input_mode {
            InputMode::Joystick => {
                if p.has(ArcadePad::UP) {
                    v &= !0x80;
                }
                if p.has(ArcadePad::DOWN) {
                    v &= !0x40;
                }
                if p.has(ArcadePad::LEFT) {
                    v &= !0x20;
                }
                if p.has(ArcadePad::RIGHT) {
                    v &= !0x10;
                }
                if p.has(ArcadePad::BTN1) {
                    v &= !0x08;
                }
                if p.has(ArcadePad::BTN2) {
                    v &= !0x04;
                }
            }
            InputMode::Quiz => {
                let first_boot = player == 1
                    && self.drv.profile.blank_eeprom_start2
                    && self.drv.eeprom.data.iter().all(|&b| b == 0xFF);
                if p.has(ArcadePad::START) || first_boot {
                    v &= !0x04;
                }
                if p.has(ArcadePad::BTN1) {
                    v &= !0x80;
                }
                if p.has(ArcadePad::BTN2) {
                    v &= !0x40;
                }
                if p.has(ArcadePad::BTN3) {
                    v &= !0x20;
                }
                if p.has(ArcadePad::BTN4) {
                    v &= !0x10;
                }
            }
            InputMode::Block => {
                if p.has(ArcadePad::BTN1) {
                    v &= !0x80;
                }
                if p.has(ArcadePad::LEFT) {
                    v &= !0x20;
                }
                if p.has(ArcadePad::RIGHT) {
                    v &= !0x10;
                }
            }
            InputMode::Mahjong => {
                // Row 0 = Start/A/E/I/M/Kan
                if (self.drv.keymatrix & 0x80) != 0 {
                    if p.has(ArcadePad::START) {
                        v &= !0x04;
                    }
                    if p.has(ArcadePad::BTN1) {
                        v &= !0x80;
                    }
                    if p.has(ArcadePad::BTN2) {
                        v &= !0x40;
                    }
                }
            }
        }
        v
    }

    fn read_block_in(&mut self, player: usize) -> u8 {
        if self.drv.dial_selected != 0 {
            let p = self.input.pads[player];
            let delta = if p.has(ArcadePad::RIGHT) {
                self.drv.dial_dir[player] = 1;
                4u8
            } else if p.has(ArcadePad::LEFT) {
                self.drv.dial_dir[player] = 0;
                4u8
            } else {
                0u8
            };
            delta << 2
        } else {
            let mut res = self.read_player_in(player) & 0xF7;
            if self.drv.dial_dir[player] != 0 {
                res |= 0x08;
            }
            res
        }
    }

    fn read_port5(&self) -> u8 {
        let mut v = 0x7F; // bits 0..6 default high (active low)
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x02;
        }
        if self.in_vblank {
            v &= !0x08;
        }
        if self.drv.profile.variant != MitchellVariant::Mstworld {
            v = (v & 0xFE) | (self.drv.irq_source & 1);
            if self.drv.eeprom.output() {
                v |= 0x80;
            }
        } else {
            v |= 0x80;
        }
        v
    }
}

impl Z80Bus for MitchellMainBus<'_> {
    fn fetch(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.drv.op_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let bank = usize::from(self.drv.rom_bank & 0x0F);
                let off = 0x10000 + bank * 0x4000 + usize::from(addr & 0x3FFF);
                self.drv.op_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xE000..=0xFFFF => {
                if self.drv.profile.variant == MitchellVariant::Mgakuen {
                    if addr < 0xF000 {
                        self.drv.work_ram[usize::from(addr & 0x0FFF)]
                    } else {
                        self.drv.obj_ram[usize::from(addr & 0x0FFF)]
                    }
                } else {
                    self.drv.work_ram[usize::from(addr & 0x1FFF)]
                }
            }
            _ => self.read(addr, _at),
        }
    }

    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.drv.data_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let bank = usize::from(self.drv.rom_bank & 0x0F);
                let off = 0x10000 + bank * 0x4000 + usize::from(addr & 0x3FFF);
                self.drv.data_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xC000..=0xC7FF => {
                let base = if self.drv.profile.variant != MitchellVariant::Mgakuen
                    && self.drv.pal_bank != 0
                {
                    0x800
                } else {
                    0x000
                };
                self.drv.pal_ram[base + usize::from(addr & 0x7FF)]
            }
            0xC800..=0xCFFF => self.drv.color_ram[usize::from(addr & 0x7FF)],
            0xD000..=0xDFFF => {
                let off = usize::from(addr & 0xFFF);
                if self.drv.profile.variant != MitchellVariant::Mgakuen && self.drv.video_bank != 0
                {
                    self.drv.obj_ram[off]
                } else {
                    self.drv.video_ram[off]
                }
            }
            0xE000..=0xFFFF => {
                if self.drv.profile.variant == MitchellVariant::Mgakuen {
                    if addr < 0xF000 {
                        self.drv.work_ram[usize::from(addr & 0x0FFF)]
                    } else {
                        self.drv.obj_ram[usize::from(addr & 0x0FFF)]
                    }
                } else {
                    self.drv.work_ram[usize::from(addr & 0x1FFF)]
                }
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC000..=0xC7FF => {
                let base = if self.drv.profile.variant != MitchellVariant::Mgakuen
                    && self.drv.pal_bank != 0
                {
                    0x800
                } else {
                    0x000
                };
                let idx = base + usize::from(addr & 0x7FF);
                self.drv.pal_ram[idx] = val;
                let pair = idx & !1;
                let word = u16::from_le_bytes([self.drv.pal_ram[pair], self.drv.pal_ram[pair + 1]]);
                let rgba = rgb444_to_rgba(word);
                self.drv.palette.set_rgb(pair >> 1, rgba[0], rgba[1], rgba[2]);
            }
            0xC800..=0xCFFF => self.drv.color_ram[usize::from(addr & 0x7FF)] = val,
            0xD000..=0xDFFF => {
                let off = usize::from(addr & 0xFFF);
                if self.drv.profile.variant != MitchellVariant::Mgakuen && self.drv.video_bank != 0
                {
                    self.drv.obj_ram[off] = val;
                } else {
                    self.drv.video_ram[off] = val;
                }
            }
            0xE000..=0xFFFF => {
                if self.drv.profile.variant == MitchellVariant::Mgakuen {
                    if addr < 0xF000 {
                        self.drv.work_ram[usize::from(addr & 0x0FFF)] = val;
                    } else {
                        self.drv.obj_ram[usize::from(addr & 0x0FFF)] = val;
                    }
                } else {
                    self.drv.work_ram[usize::from(addr & 0x1FFF)] = val;
                }
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x00 => self.read_in0(),
            0x01 => {
                if self.drv.profile.input_mode == InputMode::Block {
                    self.read_block_in(0)
                } else {
                    self.read_player_in(0)
                }
            }
            0x02 => {
                if self.drv.profile.input_mode == InputMode::Block {
                    self.read_block_in(1)
                } else {
                    self.read_player_in(1)
                }
            }
            0x03 => {
                if self.drv.profile.variant == MitchellVariant::Mgakuen
                    || self.drv.profile.variant == MitchellVariant::Mstworld
                {
                    self.drv.dsw0
                } else {
                    0xFF
                }
            }
            0x04 => {
                if self.drv.profile.variant == MitchellVariant::Mgakuen
                    || self.drv.profile.variant == MitchellVariant::Mstworld
                {
                    self.drv.dsw1
                } else {
                    0xFF
                }
            }
            0x05 => self.read_port5(),
            // Monsters World's third DIP bank, at MAME's defaults.
            0x06 if self.drv.profile.variant == MitchellVariant::Mstworld => 0xF0,
            0x06 => 0xFF,
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, at: u64) -> u32 {
        let ym_at = at >> 1;
        match port & 0xFF {
            0x00 => {
                self.drv.flip_screen = (val & 0x04) != 0;
                if self.drv.profile.variant != MitchellVariant::Mstworld {
                    self.drv.oki_bank = (val >> 4) & 1;
                }
                self.drv.pal_bank = val & 0x20;
            }
            0x01 => match self.drv.profile.input_mode {
                InputMode::Mahjong => self.drv.keymatrix = val,
                InputMode::Block => {
                    if val == 0x80 {
                        self.drv.dial_selected = 0;
                    } else if val != 0x08 {
                        self.drv.dial_selected = 1;
                    }
                }
                _ => {}
            },
            0x02 => self.drv.rom_bank = val & 0x0F,
            0x03 => {
                if self.drv.profile.variant == MitchellVariant::Mstworld {
                    self.drv.soundlatch = val;
                    self.drv.sound_irq_pending = true;
                } else {
                    self.drv.opll.write_data(val, ym_at);
                }
            }
            0x04 => {
                if self.drv.profile.variant != MitchellVariant::Mstworld {
                    self.drv.opll.write_address(val, ym_at);
                }
            }
            0x05 => {
                if self.drv.profile.variant != MitchellVariant::Mstworld {
                    let base = usize::from(self.drv.oki_bank & 1) * 0x40000;
                    let end = (base + 0x40000).min(self.drv.oki_rom.len());
                    let slice = if base < self.drv.oki_rom.len() {
                        &self.drv.oki_rom[base..end]
                    } else {
                        &self.drv.oki_rom[..]
                    };
                    self.drv.oki.write(val, slice);
                }
            }
            0x06 => {}
            0x07 => {
                self.drv.video_bank = if self.drv.profile.variant == MitchellVariant::Mstworld {
                    val & 1
                } else {
                    val
                };
            }
            0x08 => {
                self.drv.eeprom_cs = val != 0;
                self.drv.eeprom.wire(self.drv.eeprom_cs, self.drv.eeprom_clk, self.drv.eeprom_di);
            }
            0x10 => {
                self.drv.eeprom_clk = val != 0;
                self.drv.eeprom.wire(self.drv.eeprom_cs, self.drv.eeprom_clk, self.drv.eeprom_di);
            }
            0x18 => {
                self.drv.eeprom_di = (val & 1) != 0;
                self.drv.eeprom.wire(self.drv.eeprom_cs, self.drv.eeprom_clk, self.drv.eeprom_di);
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.drv.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.drv.irq_pending = false;
        0xFF
    }
}

/// Mitchell / Pang arcade board driver.
pub struct MitchellDriver {
    desc: &'static RomSetDesc,
    profile: GameProfile,
    op_rom: Vec<u8>,
    data_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    oki_rom: Vec<u8>,
    chars_gfx: DecodedGfx,
    sprites_gfx: DecodedGfx,
    default_eeprom: Option<Vec<u8>>,

    main_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    work_ram: [u8; 0x2000],
    audio_ram: [u8; 0x800],
    video_ram: [u8; 0x1000],
    color_ram: [u8; 0x800],
    obj_ram: [u8; 0x1000],
    pal_ram: [u8; 0x1000],
    palette: Palette,

    rom_bank: u8,
    video_bank: u8,
    pal_bank: u8,
    oki_bank: u8,
    flip_screen: bool,
    irq_source: u8,
    irq_pending: bool,
    soundlatch: u8,
    sound_irq_pending: bool,
    keymatrix: u8,
    dial_selected: u8,
    dial_dir: [u8; 2],

    eeprom: Eeprom93c46,
    eeprom_cs: bool,
    eeprom_clk: bool,
    eeprom_di: bool,

    opll: Opll,
    oki: Oki6295,
    oki_clock_accum: u64,
    oki_buf: Vec<i16>,
    sample_frac: u64,
    mixer: AudioMixer,
    fb: Framebuffer,

    dsw0: u8,
    dsw1: u8,
    cpu_speed_percent: u32,
}

impl MitchellDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let profile = game_profile(rom_set.desc.shortname);
        let raw_main = rom_set.require_region("maincpu")?;
        let (op_rom, data_rom) = unpack_main_roms(rom_set.desc.shortname, profile, raw_main);
        let chars_rom = rom_set.region("chars").unwrap_or(&[]);
        let sprites_rom = rom_set.region("sprites").unwrap_or(&[]);
        let (chars_gfx, sprites_gfx) = decode_mitchell_gfx(profile.variant, chars_rom, sprites_rom);
        let audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
        let oki_rom = build_oki_rom(rom_set.desc.shortname, rom_set);
        let default_eeprom = rom_set.region("eeprom").map(<[u8]>::to_vec);

        let mut eeprom = Eeprom93c46::new(true);
        if let Some(ref init_data) = default_eeprom {
            eeprom.load(init_data);
        }

        let mut drv = Self {
            desc: rom_set.desc,
            profile,
            op_rom,
            data_rom,
            audio_rom,
            oki_rom,
            chars_gfx,
            sprites_gfx,
            default_eeprom,
            main_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            work_ram: [0; 0x2000],
            audio_ram: [0; 0x800],
            video_ram: [0; 0x1000],
            color_ram: [0; 0x800],
            obj_ram: [0; 0x1000],
            pal_ram: [0; 0x1000],
            palette: Palette::new(2048),
            rom_bank: 0,
            video_bank: 0,
            pal_bank: 0,
            oki_bank: 0,
            flip_screen: false,
            irq_source: 0,
            irq_pending: false,
            soundlatch: 0,
            sound_irq_pending: false,
            keymatrix: 0,
            dial_selected: 0,
            dial_dir: [0; 2],
            eeprom,
            eeprom_cs: false,
            eeprom_clk: false,
            eeprom_di: false,
            opll: Opll::new(&YM2413_PATCHES),
            oki: Oki6295::new(true),
            oki_clock_accum: 0,
            oki_buf: Vec::with_capacity(512),
            sample_frac: 0,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            dsw0: 0xFF,
            dsw1: 0xFF,
            cpu_speed_percent: config.cpu_speed_percent,
        };
        drv.apply_config(config);
        Ok(drv)
    }

    fn rebuild_palette(&mut self) {
        for i in 0..2048 {
            let word = u16::from_le_bytes([self.pal_ram[i * 2], self.pal_ram[i * 2 + 1]]);
            let rgba = rgb444_to_rgba(word);
            self.palette.set_rgb(i, rgba[0], rgba[1], rgba[2]);
        }
    }

    fn render_video(&mut self) {
        self.fb.clear(self.palette.get(0));
        let pal_mask = if self.profile.variant == MitchellVariant::Mgakuen { 0x3F } else { 0x7F };

        // 64x32 8x8 tilemap, visible area x=[64..448), y=[8..248)
        for row in 0..32usize {
            for col in 0..64usize {
                let tile_idx = row * 64 + col;
                let code = usize::from(self.video_ram[tile_idx * 2])
                    | (usize::from(self.video_ram[tile_idx * 2 + 1]) << 8);
                let attr = self.color_ram[tile_idx];
                let color = usize::from(attr & pal_mask);
                let mut fx = (attr & 0x80) != 0;
                let mut fy = false;
                let (dx, dy) = if self.flip_screen {
                    fx = !fx;
                    fy = true;
                    (((63 - col) * 8) as i32 - 64, ((31 - row) * 8) as i32 - 8)
                } else {
                    ((col * 8) as i32 - 64, (row * 8) as i32 - 8)
                };
                if dx <= -8 || dx >= SCREEN_W as i32 || dy <= -8 || dy >= SCREEN_H as i32 {
                    continue;
                }
                let pixels = self.chars_gfx.tile(code);
                self.fb.blit_indexed(
                    dx,
                    dy,
                    8,
                    8,
                    pixels,
                    &self.palette,
                    color * 16,
                    Some(15),
                    fx,
                    fy,
                    1,
                );
            }
        }

        // Sprites: reverse order from 0x1000 - 0x40 down to 0, step 0x20.
        let mut offs = 0x1000 - 0x40;
        loop {
            let mut code = usize::from(self.obj_ram[offs]);
            let attr = self.obj_ram[offs + 1];
            let color = usize::from(attr & 0x0F);
            let mut sx = i32::from(self.obj_ram[offs + 3]) + ((i32::from(attr & 0x10)) << 4);
            let mut sy = ((i32::from(self.obj_ram[offs + 2]) + 8) & 0xFF) - 8;
            code += usize::from(attr & 0xE0) << 3;
            if self.flip_screen {
                sx = 496 - sx;
                sy = 240 - sy;
            }
            let dx = sx - 64;
            let dy = sy - 8;
            if dx > -16 && dx < SCREEN_W as i32 && dy > -16 && dy < SCREEN_H as i32 {
                let pixels = self.sprites_gfx.tile(code);
                self.fb.blit_indexed(
                    dx,
                    dy,
                    16,
                    16,
                    pixels,
                    &self.palette,
                    color * 16,
                    Some(15),
                    self.flip_screen,
                    self.flip_screen,
                    2,
                );
            }
            if offs == 0 {
                break;
            }
            offs -= 0x20;
        }
    }
}

impl ArcadeDriver for MitchellDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.profile.variant == MitchellVariant::Mstworld {
            "Z80 6MHz + Z80 6MHz Audio + OKI6295 (Mitchell / Monsters World)".to_owned()
        } else if self.profile.kabuki.is_some() {
            "Kabuki Z80 8MHz + YM2413 4MHz + OKI6295 1MHz + 93C46 EEPROM".to_owned()
        } else {
            "Z80 8MHz + YM2413 4MHz + OKI6295 1MHz (Mitchell)".to_owned()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let clock = if self.profile.variant == MitchellVariant::Mstworld {
            MSTWORLD_MAIN_CLOCK_HZ
        } else {
            MAIN_CLOCK_HZ
        };
        let base_cycles = ((clock as f64) / self.profile.refresh_hz).round() as u64;
        let frame_cycles = scale_cycles(base_cycles, self.cpu_speed_percent);
        // Monsters World's VBLANK lasts 2.5 ms (MAME `mstworld` `set_vblank_time`).
        let active_cycles = if self.profile.variant == MitchellVariant::Mstworld {
            frame_cycles - scale_cycles(clock / 400, self.cpu_speed_percent)
        } else {
            (frame_cycles * 240) / 256
        };
        let vblank_cycles = frame_cycles - active_cycles;

        // Scanline 0 IRQ (irq_source = 0)
        if self.profile.variant != MitchellVariant::Mstworld {
            self.irq_source = 0;
            self.irq_pending = true;
        }

        // Active display (scanlines 0..240)
        let target_active = self.main_cpu.cycles().saturating_add(active_cycles);
        {
            let mut cpu = std::mem::replace(&mut self.main_cpu, crate::z80::power_on());
            let mut bus = MitchellMainBus { drv: self, input, in_vblank: false };
            crate::trace::run_z80(&mut cpu, &mut bus, target_active);
            self.main_cpu = cpu;
        }

        // Scanline 240 IRQ (VBlank, irq_source = 1)
        self.irq_source = 1;
        self.irq_pending = true;
        let target_end = self.main_cpu.cycles().saturating_add(vblank_cycles);
        {
            let mut cpu = std::mem::replace(&mut self.main_cpu, crate::z80::power_on());
            let mut bus = MitchellMainBus { drv: self, input, in_vblank: true };
            crate::trace::run_z80(&mut cpu, &mut bus, target_end);
            self.main_cpu = cpu;
        }

        // Audio CPU for mstworld
        if self.profile.variant == MitchellVariant::Mstworld && !self.audio_rom.is_empty() {
            let acycles =
                ((MSTWORLD_AUDIO_CLOCK_HZ as f64) / self.profile.refresh_hz).round() as u64;
            let atarget = self.audio_cpu.cycles().saturating_add(acycles);
            let mut acpu = std::mem::replace(&mut self.audio_cpu, crate::z80::power_on());
            let mut abus = MstworldAudioBus {
                rom: &self.audio_rom,
                ram: &mut self.audio_ram,
                oki: &mut self.oki,
                oki_rom: &self.oki_rom,
                oki_bank: &mut self.oki_bank,
                soundlatch: self.soundlatch,
                latch_pending: &mut self.sound_irq_pending,
            };
            acpu.run(&mut abus, atarget);
            self.audio_cpu = acpu;
        }

        // Mix audio: YM2413 + OKI6295
        let hz_milli = (self.profile.refresh_hz * 1000.0).round() as u64;
        self.sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * 1000;
        let out_frames = ((self.sample_frac / hz_milli) as usize).max(1);
        self.sample_frac %= hz_milli;
        self.mixer.begin_frame(out_frames);

        if self.profile.variant != MitchellVariant::Mstworld {
            let ym_end = self.main_cpu.cycles() >> 1;
            self.opll.run_to(ym_end);
            if render_audio {
                self.mixer.mix_resampled_mono(self.opll.samples(), 256);
            }
            self.opll.clear();
        }

        // OKI6295 stepping (1 MHz / 132 = 7575.76 Hz)
        self.oki_buf.clear();
        self.oki_clock_accum += OKI_CLOCK_HZ * 1000;
        let oki_div = 132 * hz_milli;
        let oki_samples = (self.oki_clock_accum / oki_div) as usize;
        self.oki_clock_accum %= oki_div;
        let bank_base = usize::from(self.oki_bank & 3) * 0x40000;
        let bank_end = (bank_base + 0x40000).min(self.oki_rom.len());
        let oki_slice = if bank_base < self.oki_rom.len() {
            &self.oki_rom[bank_base..bank_end]
        } else {
            &self.oki_rom[..]
        };
        for _ in 0..oki_samples {
            let s = self.oki.step_sample(oki_slice);
            if render_audio {
                self.oki_buf.push(s);
            }
        }
        if render_audio && !self.oki_buf.is_empty() {
            let gain = if self.profile.variant == MitchellVariant::Mstworld { 1.0 } else { 0.30 };
            self.mixer.mix_resampled_mono(&self.oki_buf, route(gain, MSM6295));
        }
        let _ = self.mixer.finish_frame(false);

        if render_video {
            self.render_video();
        }
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.audio_cpu.reset();
        if !self.profile.has_nvram {
            self.work_ram.fill(0);
        }
        self.audio_ram.fill(0);
        self.video_ram.fill(0);
        self.color_ram.fill(0);
        self.obj_ram.fill(0);
        self.pal_ram.fill(0);
        self.palette = Palette::new(2048);
        self.rom_bank = 0;
        self.video_bank = 0;
        self.pal_bank = 0;
        self.oki_bank = 0;
        self.flip_screen = false;
        self.irq_source = 0;
        self.irq_pending = false;
        self.soundlatch = 0;
        self.sound_irq_pending = false;
        self.keymatrix = 0;
        self.dial_selected = 0;
        self.dial_dir = [0; 2];
        self.eeprom.reset_bus();
        self.eeprom_cs = false;
        self.eeprom_clk = false;
        self.eeprom_di = false;
        self.opll = Opll::new(&YM2413_PATCHES);
        self.oki.reset();
        self.oki_clock_accum = 0;
        self.sample_frac = 0;
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent;
        // Monsters World's DIP banks default as MAME sets them (`mstworld` DSW0, DSW1).
        let (dsw0, dsw1) = if self.profile.variant == MitchellVariant::Mstworld {
            (0xA0, 0xF0)
        } else {
            (0xFF, 0xFF)
        };
        self.dsw0 = if config.dip_a != 0 { config.dip_a } else { dsw0 };
        self.dsw1 = if config.dip_b != 0 { config.dip_b } else { dsw1 };
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MITC", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.work_ram.state(io);
            self.audio_ram.state(io);
            self.video_ram.state(io);
            self.color_ram.state(io);
            self.obj_ram.state(io);
            self.pal_ram.state(io);
            self.rom_bank.state(io);
            self.video_bank.state(io);
            self.pal_bank.state(io);
            self.oki_bank.state(io);
            self.flip_screen.state(io);
            self.irq_source.state(io);
            self.irq_pending.state(io);
            self.soundlatch.state(io);
            self.sound_irq_pending.state(io);
            self.keymatrix.state(io);
            self.dial_selected.state(io);
            self.dial_dir.state(io);
            self.eeprom.state(io);
            self.eeprom_cs.state(io);
            self.eeprom_clk.state(io);
            self.eeprom_di.state(io);
            self.opll.state(io);
            self.oki.state(io);
            self.oki_clock_accum.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
            if io.loading() {
                self.rebuild_palette();
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.eeprom.data)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if !data.is_empty() {
            self.eeprom.load(data);
        } else if let Some(ref def) = self.default_eeprom {
            self.eeprom.load(def);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Constructs a Mitchell / Pang board driver instance.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(MitchellDriver::new(rom_set, config)?))
}
