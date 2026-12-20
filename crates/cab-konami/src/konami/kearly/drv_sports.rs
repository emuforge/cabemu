//! Early Konami sports and martial arts arcade board drivers (1983-1988).
//!
//! Hardware families implemented in this module (all from audited BSD-3-Clause MAME `mame0289`
//! sources under `src/mame/konami/`):
//! - `trackfld` (`trackfld.cpp`, `trackfld_a.cpp`, `hyprolyb.cpp`): Track & Field / Hyper Olympic
//!   (GX361) and its 15 variants including bootleg ADPCM (`hyprolymb`, `hyprolymba`, `hipoly`,
//!   `atlantol`), unencrypted (`trackfldu`, `mastkin`), NZ decryption (`trackfldnz`), Zilec M6800
//!   quiz (`wizzquiz`, `wizzquiza`), Zilec Z80 conversion (`reaktor`), and Yie Ar Kung-Fu GX361
//!   conversion (`yieartf`).
//! - `hyperspt` (`hyperspt.cpp`, `trackfld_a.cpp`, `hyprolyb.cpp`): Hyper Sports / Hyper Olympic
//!   '84 (GX330), bootleg ADPCM (`hypersptb`), and Road Fighter (GX461, `roadf`, `roadf2`).
//! - `yiear` (`yiear.cpp`): Yie Ar Kung-Fu (GX407, `yiear`, `yiear2`) with MC6809E + SN76489A +
//!   VLM5030 speech.
//! - `pingpong` (`pingpong.cpp`): Konami's Ping-Pong (GX555, `pingpong`) and Zilec-Zenitone
//!   conversions (`merlinmm`, `cashquiz`).
//! - `shaolins` (`shaolins.cpp`): Kicker / Shao-lin's Road (GX477, `kicker`, `shaolins`,
//!   `shaolinb`) with MC6809E + dual SN76489A and 3-PROM RGB444 palette.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DAC, DOUBLE, SN76489, VLM5030, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_m6800::{Bus as M6800Bus, Cpu as M6800Cpu, Variant as M6800Variant};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_msm5205::{BitWidth, Msm5205};
use forge_sn76489::{Kind as SnKind, Psg as Sn76489};
use forge_state::{StateIo, Stateful};
use forge_vlm5030::Vlm5030;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::shared::{
    DcBlocker, Konami1Cpu, Sn76489Stream, decode_konami_rgb332_prom, decode_konami_rgb444_3prom,
    load_region_padded, rearrange_quiz_question_roms, samples_for_frame, scale_cycles,
};
use crate::drive::{Drive, LowHigh};
use crate::registry::DriverFactory;
use crate::{
    ArcadeDriver, ArcadePad, ControlHint, Difficulty, DriverConfig, FrameInput, Region, VideoFrame,
};

/// Native visible width shared by all five early Konami sports and martial arts boards.
const SCREEN_W: u32 = 256;
/// Native visible height shared by all five early Konami sports and martial arts boards.
const SCREEN_H: u32 = 224;
/// Top visible hardware scanline (`2 * 8 = 16`, visible range `16..240`).
const VIS_Y_OFFSET: i32 = 16;

/// Master crystal frequency on Konami GX361/GX330/GX407/GX477/GX555 PCBs (`18.432 MHz`).
const MASTER_XTAL_HZ: u32 = 18_432_000;
/// Audio crystal frequency on Track & Field / Hyper Sports sound PCBs (`14.318181 MHz`).
const SOUND_XTAL_HZ: u32 = 14_318_181;
/// VLM5030 speech synthesizer clock (`3.579545 MHz`).
const VLM_CLOCK_HZ: u32 = 3_579_545;

/// Driver factories for the five early Konami sports and martial arts arcade boards.
pub static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: "trackfld",
        family_name: "Konami Track & Field (GX361)",
        create: create_trackfld_driver,
    },
    DriverFactory {
        driver_id: "hyperspt",
        family_name: "Konami Hyper Sports / Road Fighter (GX330 / GX461)",
        create: create_hyperspt_driver,
    },
    DriverFactory {
        driver_id: "yiear",
        family_name: "Konami Yie Ar Kung-Fu (GX407)",
        create: create_yiear_driver,
    },
    DriverFactory {
        driver_id: "pingpong",
        family_name: "Konami Ping-Pong / Zilec Quiz (GX555)",
        create: create_pingpong_driver,
    },
    DriverFactory {
        driver_id: "shaolins",
        family_name: "Konami Shao-lin's Road / Kicker (GX477)",
        create: create_shaolins_driver,
    },
];

// ===========================================================================
// Shared Graphics Decoding & Sound Subsystems
// ===========================================================================

/// Mirrors a `0x2000`-byte VLM5030 speech ROM across the full 64 KiB VLM5030 address space,
/// matching `map.global_mask(0x1fff)` in `trackfld.cpp` and `yiear.cpp`.
fn mirror_vlm_rom_64k(raw: &[u8]) -> Vec<u8> {
    if raw.is_empty() || raw.iter().all(|&b| b == 0) {
        return Vec::new();
    }
    let mask = raw.len().min(0x2000);
    let mut out = vec![0u8; 0x10000];
    for chunk in out.chunks_exact_mut(mask) {
        chunk.copy_from_slice(&raw[..mask]);
    }
    out
}

/// Decodes packed 4bpp MSB-first 8x8 tiles (`gfx_8x8x4_packed_msb`: 32 bytes/tile, high nibble
/// left pixel, low nibble right pixel). Used by `trackfld`.
fn decode_tiles_8x8_4bpp_packed_msb(rom: &[u8]) -> Vec<u8> {
    let tile_count = rom.len() / 32;
    let mut out = vec![0u8; tile_count * 64];
    for t in 0..tile_count {
        let base = t * 32;
        let dst = t * 64;
        for y in 0..8 {
            for col in 0..4 {
                let b = rom[base + y * 4 + col];
                out[dst + y * 8 + col * 2] = (b >> 4) & 0x0F;
                out[dst + y * 8 + col * 2 + 1] = b & 0x0F;
            }
        }
    }
    out
}

/// Decodes Konami split-half 4bpp 8x8 tiles (16 bytes/tile per half).
///
/// When `first_half_is_msb` is `false` (`hyperspt`, `roadf`, `shaolins`), plane offsets are
/// `{ half*8+4, half*8+0, 4, 0 }`.
/// When `first_half_is_msb` is `true` (`yiear`), plane offsets are
/// `{ 4, 0, half*8+4, half*8+0 }`.
fn decode_tiles_8x8_4bpp_split(rom: &[u8], half_bytes: usize, first_half_is_msb: bool) -> Vec<u8> {
    let tile_count = half_bytes / 16;
    let mut out = vec![0u8; tile_count * 64];
    for t in 0..tile_count {
        let base = t * 16;
        let dst = t * 64;
        for y in 0..8 {
            for x in 0..8 {
                let byte_off = y + ((x >> 2) << 3);
                let b0 = rom.get(base + byte_off).copied().unwrap_or(0);
                let b1 = rom.get(half_bytes + base + byte_off).copied().unwrap_or(0);
                let (b_hi, b_lo) = if first_half_is_msb { (b0, b1) } else { (b1, b0) };
                let xb = x & 3;
                let bit3 = (b_hi >> (3 - xb)) & 1;
                let bit2 = (b_hi >> (7 - xb)) & 1;
                let bit1 = (b_lo >> (3 - xb)) & 1;
                let bit0 = (b_lo >> (7 - xb)) & 1;
                out[dst + y * 8 + x] = (bit3 << 3) | (bit2 << 2) | (bit1 << 1) | bit0;
            }
        }
    }
    out
}

/// Decodes Konami split-half 4bpp 16x16 sprites (64 bytes/sprite per half).
///
/// Matches `spritelayout` in `trackfld.cpp`, `hyperspt.cpp`, `shaolins.cpp` (`first_half_is_msb =
/// false`) and `yiear.cpp` (`first_half_is_msb = true`).
fn decode_sprites_16x16_4bpp_split(
    rom: &[u8],
    half_bytes: usize,
    first_half_is_msb: bool,
) -> Vec<u8> {
    let sprite_count = half_bytes / 64;
    let mut out = vec![0u8; sprite_count * 256];
    for s in 0..sprite_count {
        let base = s * 64;
        let dst = s * 256;
        for y in 0..16 {
            let y_byte = ((y & 8) << 2) + (y & 7);
            for x in 0..16 {
                let byte_off = y_byte + ((x >> 2) << 3);
                let b0 = rom.get(base + byte_off).copied().unwrap_or(0);
                let b1 = rom.get(half_bytes + base + byte_off).copied().unwrap_or(0);
                let (b_hi, b_lo) = if first_half_is_msb { (b0, b1) } else { (b1, b0) };
                let xb = x & 3;
                let bit3 = (b_hi >> (3 - xb)) & 1;
                let bit2 = (b_hi >> (7 - xb)) & 1;
                let bit1 = (b_lo >> (3 - xb)) & 1;
                let bit0 = (b_lo >> (7 - xb)) & 1;
                out[dst + y * 16 + x] = (bit3 << 3) | (bit2 << 2) | (bit1 << 1) | bit0;
            }
        }
    }
    out
}

/// Decodes Ping-Pong 2bpp 8x8 tiles (16 bytes/tile, `planeoffset = {4, 0}`, `xoffset` reversed
/// per 4-pixel nibble).
fn decode_tiles_8x8_2bpp_pingpong(rom: &[u8]) -> Vec<u8> {
    let tile_count = rom.len() / 16;
    let mut out = vec![0u8; tile_count * 64];
    for t in 0..tile_count {
        let base = t * 16;
        let dst = t * 64;
        for y in 0..8 {
            for x in 0..8 {
                let byte_off = y + ((x >> 2) << 3);
                let b = rom[base + byte_off];
                let xb = x & 3;
                let bit1 = (b >> xb) & 1;
                let bit0 = (b >> (4 + xb)) & 1;
                out[dst + y * 8 + x] = (bit1 << 1) | bit0;
            }
        }
    }
    out
}

/// Decodes Ping-Pong 2bpp 16x16 sprites (64 bytes/sprite, `planeoffset = {4, 0}`, reversed column
/// groups and reversed nibble pixel order).
fn decode_sprites_16x16_2bpp_pingpong(rom: &[u8]) -> Vec<u8> {
    let sprite_count = rom.len() / 64;
    let mut out = vec![0u8; sprite_count * 256];
    for s in 0..sprite_count {
        let base = s * 64;
        let dst = s * 256;
        for y in 0..16 {
            let y_byte = ((y & 8) << 2) + (y & 7);
            for x in 0..16 {
                let col_byte = (3 - (x >> 2)) * 8;
                let b = rom[base + y_byte + col_byte];
                let xb = x & 3;
                let bit1 = (b >> xb) & 1;
                let bit0 = (b >> (4 + xb)) & 1;
                out[dst + y * 16 + x] = (bit1 << 1) | bit0;
            }
        }
    }
    out
}

/// Bootleg M6802 + MSM5205 ADPCM speech board (`hyprolyb.cpp`, `trackfld.cpp`, `hyperspt.cpp`).
///
/// Exact M6802 memory map:
/// - `$0000..=$007F`: M6802 internal 128-byte RAM
/// - `$1000` (R): `data_r` (clears `adpcm_ready`, returns `latch`)
/// - `$1001` (R): `ready_r` (returns `adpcm_ready`)
/// - `$1002` (W): `msm_data_w` (`msm.write_data(val & 0x0F)`, `adpcm_busy = (val & 0x80) == 0`)
/// - `$1003` (R): `msm_vck_r` (returns `vck_ready` and clears it)
/// - `$8000..=$FFFF` (R): 32 KiB ADPCM program + sample ROM
#[derive(Clone, Debug)]
struct AdpcmSpeechBoard {
    rom: Vec<u8>,
    ram: [u8; 0x80],
    cpu: M6800Cpu,
    msm: Msm5205,
    latch: u8,
    adpcm_ready: u8,
    adpcm_busy: bool,
    vck_ready: u8,
    cpu_cycle_acc: u64,
    msm_clock_acc: u64,
    dc: DcBlocker,
}

struct AdpcmBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x80],
    msm: &'a mut Msm5205,
    latch: u8,
    adpcm_ready: &'a mut u8,
    adpcm_busy: &'a mut bool,
    vck_ready: &'a mut u8,
}

impl M6800Bus for AdpcmBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x007F => self.ram[usize::from(addr)],
            0x1000 => {
                *self.adpcm_ready = 0;
                self.latch
            }
            0x1001 => *self.adpcm_ready,
            0x1003 => {
                let old = *self.vck_ready;
                *self.vck_ready = 0;
                old
            }
            0x8000..=0xFFFF => {
                if self.rom.is_empty() {
                    0xFF
                } else {
                    self.rom[usize::from(addr) % self.rom.len()]
                }
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x007F => self.ram[usize::from(addr)] = val,
            0x1002 => {
                self.msm.write_data(val & 0x0F);
                *self.adpcm_busy = (val & 0x80) == 0;
            }
            _ => {}
        }
    }
}

impl AdpcmSpeechBoard {
    fn new(rom: Vec<u8>) -> Self {
        let mut msm = Msm5205::new();
        msm.set_bit_width(BitWidth::Bit4);
        msm.set_prescaler_code(0); // S96_4B: 384 kHz / 96 = 4 kHz
        let mut s = Self {
            rom,
            ram: [0; 0x80],
            cpu: M6800Cpu::new(M6800Variant::M6802),
            msm,
            latch: 0,
            adpcm_ready: 0,
            adpcm_busy: false,
            vck_ready: 0,
            cpu_cycle_acc: 0,
            msm_clock_acc: 0,
            dc: DcBlocker::new(),
        };
        s.reset();
        s
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.msm.reset();
        self.msm.set_bit_width(BitWidth::Bit4);
        self.msm.set_prescaler_code(0);
        self.latch = 0;
        self.adpcm_ready = 0;
        self.adpcm_busy = false;
        self.vck_ready = 0;
        self.cpu_cycle_acc = 0;
        self.msm_clock_acc = 0;
        self.dc.reset();
        if !self.rom.is_empty() {
            let mut bus = AdpcmBus {
                rom: &self.rom,
                ram: &mut self.ram,
                msm: &mut self.msm,
                latch: self.latch,
                adpcm_ready: &mut self.adpcm_ready,
                adpcm_busy: &mut self.adpcm_busy,
                vck_ready: &mut self.vck_ready,
            };
            self.cpu.reset(&mut bus);
        }
    }

    #[inline]
    fn write(&mut self, data: u8) {
        self.latch = data;
        self.adpcm_ready = 0x80;
    }

    #[inline]
    const fn busy_r(&self) -> u8 {
        if self.adpcm_busy { 0x10 } else { 0x00 }
    }

    fn step_sample(&mut self) -> i16 {
        if self.rom.is_empty() {
            return 0;
        }
        let sr = u64::from(DEFAULT_SAMPLE_RATE);
        // M6802 E-clock = (14.318181 MHz / 8) / 4 = 447,443 Hz
        self.cpu_cycle_acc += 447_443;
        let cpu_steps = (self.cpu_cycle_acc / sr) as u32;
        self.cpu_cycle_acc %= sr;
        if cpu_steps > 0 {
            let mut bus = AdpcmBus {
                rom: &self.rom,
                ram: &mut self.ram,
                msm: &mut self.msm,
                latch: self.latch,
                adpcm_ready: &mut self.adpcm_ready,
                adpcm_busy: &mut self.adpcm_busy,
                vck_ready: &mut self.vck_ready,
            };
            let mut done = 0u32;
            while done < cpu_steps {
                done = done.saturating_add(self.cpu.step(&mut bus));
            }
        }

        self.msm_clock_acc += 384_000;
        let msm_clks = (self.msm_clock_acc / sr) as u32;
        self.msm_clock_acc %= sr;
        if msm_clks > 0 && self.msm.step_clocks(msm_clks) > 0 {
            self.vck_ready = 0x80;
        }

        let ac = self.dc.step(f32::from(self.msm.output()));
        ac.clamp(-32767.0, 32767.0) as i16
    }
}

impl Stateful for AdpcmSpeechBoard {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ADPC", 1, |io, _| {
            self.ram.state(io);
            self.cpu.state(io);
            self.msm.state(io);
            self.latch.state(io);
            self.adpcm_ready.state(io);
            self.adpcm_busy.state(io);
            self.vck_ready.state(io);
            self.cpu_cycle_acc.state(io);
            self.msm_clock_acc.state(io);
            self.dc.state(io);
        });
    }
}

/// Sound board memory map variant for the Konami Z80 + SN76489A + DAC + VLM5030/ADPCM sound board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KonamiSoundVariant {
    /// Track & Field (`trackfld.cpp`: `sound_map` / `hyprolyb_sound_map`).
    Trackfld,
    /// Hyper Sports / Road Fighter (`hyperspt.cpp`: `sound_map`).
    Hyperspt,
}

/// Exact MAME-verified Konami Track & Field / Hyper Sports Z80 sound board
/// (`trackfld.cpp`, `hyperspt.cpp`, `trackfld_a.cpp`, `hyprolyb.cpp`).
#[derive(Clone, Debug)]
struct KonamiSportsAudio {
    variant: KonamiSoundVariant,
    rom: Vec<u8>,
    vlm_rom: Vec<u8>,
    ram: [u8; 0x1000],
    z80: Z80Cpu,
    sn: Sn76489,
    sn_clock_pos: u64,
    sn_latch: u8,
    vlm: Vlm5030,
    adpcm: Option<AdpcmSpeechBoard>,
    dac_val: u8,
    dac_dc: DcBlocker,
    sound_latch: u8,
    last_irq_state: bool,
    irq_pending: bool,
    z80_cycle_acc: u64,
    sn_clock_acc: u64,
    dac_speech_buf: Vec<i16>,
}

struct KonamiSportsAudioBus<'a> {
    variant: KonamiSoundVariant,
    rom: &'a [u8],
    vlm_rom: &'a [u8],
    ram: &'a mut [u8; 0x1000],
    sn: &'a mut Sn76489,
    sn_clock_pos: u64,
    sn_latch: &'a mut u8,
    vlm: &'a mut Vlm5030,
    adpcm: &'a mut Option<AdpcmSpeechBoard>,
    dac_val: &'a mut u8,
    sound_latch: u8,
    irq_pending: &'a mut bool,
}

impl Z80Bus for KonamiSportsAudioBus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match self.variant {
            KonamiSoundVariant::Trackfld => match address {
                0x0000..=0x3FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0x4000..=0x5FFF => self.ram[usize::from(address & 0x3FF)],
                0x6000..=0x7FFF => self.sound_latch,
                0x8000..=0x9FFF => ((at / 1024) & 0x0F) as u8,
                0xC000..=0xDFFF => {
                    // `trackfld_SN76489a_r`: triggers SN76489A write from latch and returns 0xFF.
                    let _ = self.sn.write(*self.sn_latch, self.sn_clock_pos);
                    0xFF
                }
                0xE000..=0xFFFF => match address & 7 {
                    2 => {
                        if let Some(adpcm) = self.adpcm.as_ref() {
                            adpcm.busy_r()
                        } else if !self.vlm_rom.is_empty() && self.vlm.bsy() {
                            0x10
                        } else {
                            0x00
                        }
                    }
                    _ => 0xFF,
                },
                _ => 0xFF,
            },
            KonamiSoundVariant::Hyperspt => match address {
                0x0000..=0x3FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0x4000..=0x4FFF => self.ram[usize::from(address & 0xFFF)],
                0x6000 => self.sound_latch,
                0x8000 => {
                    let timer = ((at / 1024) & 0x03) as u8;
                    if self.adpcm.is_none() && !self.vlm_rom.is_empty() && self.vlm.bsy() {
                        timer | 0x04
                    } else {
                        timer
                    }
                }
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match self.variant {
            KonamiSoundVariant::Trackfld => match address {
                0x4000..=0x5FFF => self.ram[usize::from(address & 0x3FF)] = value,
                0xA000..=0xBFFF => *self.sn_latch = value,
                0xC000..=0xDFFF => {
                    let _ = self.sn.write(*self.sn_latch, self.sn_clock_pos);
                }
                0xE000..=0xFFFF => match address & 7 {
                    0 => *self.dac_val = value,
                    3 => {
                        if self.adpcm.is_none() && !self.vlm_rom.is_empty() {
                            self.vlm.set_rst((address & 0x0200) != 0);
                            self.vlm.set_st((address & 0x0100) != 0, self.vlm_rom);
                        }
                    }
                    4 => {
                        if let Some(adpcm) = self.adpcm.as_mut() {
                            adpcm.write(value);
                        } else {
                            self.vlm.write_data(value);
                        }
                    }
                    _ => {}
                },
                _ => {}
            },
            KonamiSoundVariant::Hyperspt => match address {
                0x4000..=0x4FFF => self.ram[usize::from(address & 0xFFF)] = value,
                0xA000 => {
                    if self.adpcm.is_none() && !self.vlm_rom.is_empty() {
                        self.vlm.write_data(value);
                    }
                }
                0xC000..=0xDFFF => {
                    if let Some(adpcm) = self.adpcm.as_mut() {
                        adpcm.write(value);
                    } else if !self.vlm_rom.is_empty() {
                        self.vlm.set_rst((address & 0x0020) != 0);
                        self.vlm.set_st((address & 0x0010) != 0, self.vlm_rom);
                    }
                }
                0xE000 => *self.dac_val = value,
                0xE001 => *self.sn_latch = value,
                0xE002 => {
                    let _ = self.sn.write(*self.sn_latch, self.sn_clock_pos);
                }
                _ => {}
            },
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

impl KonamiSportsAudio {
    const Z80_CLOCK_HZ: u32 = SOUND_XTAL_HZ / 4; // 3,579,545 Hz
    const SN_CLOCK_HZ: u32 = SOUND_XTAL_HZ / 8; // 1,789,772 Hz

    fn new(
        variant: KonamiSoundVariant,
        rom: Vec<u8>,
        vlm_rom: Vec<u8>,
        adpcm_rom: Option<Vec<u8>>,
    ) -> Self {
        Self {
            variant,
            rom,
            vlm_rom,
            ram: [0; 0x1000],
            z80: crate::z80::power_on(),
            sn: Sn76489::new(SnKind::Ti),
            sn_clock_pos: 0,
            sn_latch: 0,
            vlm: Vlm5030::new(VLM_CLOCK_HZ),
            adpcm: adpcm_rom.map(AdpcmSpeechBoard::new),
            dac_val: 0x80,
            dac_dc: DcBlocker::new(),
            sound_latch: 0,
            last_irq_state: false,
            irq_pending: false,
            z80_cycle_acc: 0,
            sn_clock_acc: 0,
            dac_speech_buf: Vec::with_capacity(1024),
        }
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.z80.reset();
        self.sn = Sn76489::new(SnKind::Ti);
        self.sn_clock_pos = 0;
        self.sn_latch = 0;
        self.vlm.reset();
        if let Some(a) = self.adpcm.as_mut() {
            a.reset();
        }
        self.dac_val = 0x80;
        self.dac_dc.reset();
        self.sound_latch = 0;
        self.last_irq_state = false;
        self.irq_pending = false;
        self.z80_cycle_acc = 0;
        self.sn_clock_acc = 0;
        self.dac_speech_buf.clear();
    }

    #[inline]
    fn write_command(&mut self, data: u8) {
        self.sound_latch = data;
    }

    #[inline]
    fn set_irq_trigger(&mut self, high: bool) {
        if !self.last_irq_state && high {
            self.irq_pending = true;
        }
        self.last_irq_state = high;
    }

    fn begin_frame(&mut self) {
        self.dac_speech_buf.clear();
    }

    /// Advances the sound board by `sample_count` output samples (called per scanline slice).
    fn step_slice(&mut self, sample_count: usize, render_audio: bool) {
        let sr = u64::from(DEFAULT_SAMPLE_RATE);
        let z80_clk = u64::from(Self::Z80_CLOCK_HZ);
        let sn_clk = u64::from(Self::SN_CLOCK_HZ);

        for _ in 0..sample_count {
            self.z80_cycle_acc += z80_clk;
            let z80_step = self.z80_cycle_acc / sr;
            self.z80_cycle_acc %= sr;

            self.sn_clock_acc += sn_clk;
            let sn_step = self.sn_clock_acc / sr;
            self.sn_clock_acc %= sr;
            self.sn_clock_pos = self.sn_clock_pos.saturating_add(sn_step);

            if z80_step > 0 {
                let target = self.z80.cycles().saturating_add(z80_step);
                let mut bus = KonamiSportsAudioBus {
                    variant: self.variant,
                    rom: &self.rom,
                    vlm_rom: &self.vlm_rom,
                    ram: &mut self.ram,
                    sn: &mut self.sn,
                    sn_clock_pos: self.sn_clock_pos,
                    sn_latch: &mut self.sn_latch,
                    vlm: &mut self.vlm,
                    adpcm: &mut self.adpcm,
                    dac_val: &mut self.dac_val,
                    sound_latch: self.sound_latch,
                    irq_pending: &mut self.irq_pending,
                };
                self.z80.run(&mut bus, target);
            }

            let speech = if let Some(adpcm) = self.adpcm.as_mut() {
                adpcm.step_sample()
            } else if !self.vlm_rom.is_empty() {
                self.vlm.step_output_sample(&self.vlm_rom, DEFAULT_SAMPLE_RATE)
            } else {
                0
            };

            let dac_centered = (f32::from(self.dac_val) - 128.0) * route(0.40, DAC) as f32;
            let dac_ac = self.dac_dc.step(dac_centered);

            if render_audio {
                self.dac_speech_buf.push(half(dac_ac as i32 + i32::from(speech)));
            }
        }
    }

    fn finish_frame(&mut self, mixer: &mut AudioMixer, render_audio: bool) {
        self.sn.run_to(self.sn_clock_pos);
        if render_audio {
            mixer.mix_resampled_stereo(self.sn.samples(), route(1.0, SN76489));
            mixer.mix_mono(&self.dac_speech_buf, DOUBLE);
        }
        self.sn.clear();
    }
}

impl Stateful for KonamiSportsAudio {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KSPA", 1, |io, _| {
            self.ram.state(io);
            self.z80.state(io);
            self.sn.state(io);
            self.sn_clock_pos.state(io);
            self.sn_latch.state(io);
            self.vlm.state(io);
            if let Some(a) = self.adpcm.as_mut() {
                a.state(io);
            }
            self.dac_val.state(io);
            self.dac_dc.state(io);
            self.sound_latch.state(io);
            self.last_irq_state.state(io);
            self.irq_pending.state(io);
            self.z80_cycle_acc.state(io);
            self.sn_clock_acc.state(io);
        });
    }
}

/// Computes active-low 3-button sports player input nibble for Track & Field / Hyper Sports:
/// Run1 = `BTN1 | LEFT`, Action/Jump = `BTN2 | UP`, Run2 = `BTN3 | RIGHT`.
#[inline]
fn sports_player_bits(pad: ArcadePad) -> u8 {
    let mut b = 0x07u8;
    if pad.has(ArcadePad::BTN3) || pad.has(ArcadePad::RIGHT) {
        b &= !0x01;
    }
    if pad.has(ArcadePad::BTN2) || pad.has(ArcadePad::UP) {
        b &= !0x02;
    }
    if pad.has(ArcadePad::BTN1) || pad.has(ArcadePad::LEFT) {
        b &= !0x04;
    }
    b
}

/// Builds a standard Konami 8-way joystick + 2/3-button active-low byte, also accepting the left
/// analog stick (`axes[0], axes[1]`).
#[inline]
fn konami_stick_byte(pad: ArcadePad, axes: [i16; 4], include_btn3: bool) -> u8 {
    let mut v = 0xFFu8;
    if pad.has(ArcadePad::LEFT) || axes[0] < -10_000 {
        v &= !0x01;
    }
    if pad.has(ArcadePad::RIGHT) || axes[0] > 10_000 {
        v &= !0x02;
    }
    if pad.has(ArcadePad::UP) || axes[1] > 10_000 {
        v &= !0x04;
    }
    if pad.has(ArcadePad::DOWN) || axes[1] < -10_000 {
        v &= !0x08;
    }
    if pad.has(ArcadePad::BTN1) {
        v &= !0x10;
    }
    if pad.has(ArcadePad::BTN2) {
        v &= !0x20;
    }
    if include_btn3 && pad.has(ArcadePad::BTN3) {
        v &= !0x40;
    }
    v
}

// ===========================================================================
// Driver 1: Track & Field (GX361, 15 sets)
// ===========================================================================

/// Hardware sub-variant for the 15 `trackfld` ROM sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TrackfldVariant {
    /// Standard Konami-1 encrypted + VLM5030 (`trackfld`, `trackfldc`, `hyprolym`, `hyprolyma`).
    Standard,
    /// Unencrypted MC6809E + VLM5030 (`trackfldu`).
    Unencrypted,
    /// Konami-1 encrypted + bootleg M6802/MSM5205 ADPCM (`hyprolymb`, `hyprolymba`, `hipoly`).
    Hyprolyb,
    /// Atlant Olimpic Italian bootleg: Konami-1 (boundary `0x6000`), banked gfx, ADPCM (`atlantol`).
    Atlantol,
    /// NZ bootleg: Konami-1 + bits 7/6 swapped in ROM (`trackfldnz`).
    TrackfldNz,
    /// The Masters of Kin: unencrypted MC6809E, custom map, missing PROMs (`mastkin`).
    Mastkin,
    /// Zilec Wizz Quiz: MC6800 main CPU + 256 KiB banked questions ROM (`wizzquiz`, `wizzquiza`).
    Wizzquiz,
    /// Zilec Reaktor: Z80 main CPU + `+0x8000` shifted memory map (`reaktor`).
    Reaktor,
    /// Yie Ar Kung-Fu GX361 conversion: MC6809E + direct SN76489A + VLM5030 (`yieartf`).
    YiearTf,
}

impl TrackfldVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "trackfldu" => Self::Unencrypted,
            "hyprolymb" | "hyprolymba" | "hipoly" => Self::Hyprolyb,
            "atlantol" => Self::Atlantol,
            "trackfldnz" => Self::TrackfldNz,
            "mastkin" => Self::Mastkin,
            "wizzquiz" | "wizzquiza" => Self::Wizzquiz,
            "reaktor" => Self::Reaktor,
            "yieartf" => Self::YiearTf,
            _ => Self::Standard,
        }
    }
}

/// Main CPU abstraction across the `trackfld` hardware family (Konami-1/MC6809E, MC6800, Z80).
#[derive(Clone, Debug)]
enum TrackfldCpu {
    M6809(Konami1Cpu),
    M6800(M6800Cpu),
    Z80(Z80Cpu),
}

impl Stateful for TrackfldCpu {
    fn state(&mut self, io: &mut StateIo) {
        match self {
            Self::M6809(c) => c.state(io),
            Self::M6800(c) => c.state(io),
            Self::Z80(c) => c.state(io),
        }
    }
}

/// Audio subsystem for `trackfld` (Z80 sound board vs direct main-bus SN76489A+VLM5030 on `yieartf`).
#[derive(Clone, Debug)]
enum TrackfldSound {
    SubBoard(Box<KonamiSportsAudio>),
    Direct {
        sn: Sn76489Stream,
        sn_latch: u8,
        vlm: Box<Vlm5030>,
        vlm_rom: Vec<u8>,
        vlm_buf: Vec<i16>,
    },
}

impl Stateful for TrackfldSound {
    fn state(&mut self, io: &mut StateIo) {
        match self {
            Self::SubBoard(b) => b.state(io),
            Self::Direct { sn, sn_latch, vlm, .. } => {
                io.section(*b"YTFS", 1, |io, _| {
                    sn.state(io);
                    sn_latch.state(io);
                    vlm.state(io);
                });
            }
        }
    }
}

/// Konami Track & Field (GX361) arcade board driver.
pub struct TrackfldBoard {
    desc: &'static RomSetDesc,
    variant: TrackfldVariant,
    main_rom: Vec<u8>,
    questions_rom: Vec<u8>,
    questions_bank: usize,
    cpu: TrackfldCpu,
    sound: TrackfldSound,

    // Main RAM banks
    ram_0000: [u8; 0x80],  // wizzquiz zero-page RAM ($0000..$007F)
    ram_1800: [u8; 0x400], // $1800..$1BFF (spriteram2 $00..$3F, scroll $40..$5F, work RAM)
    ram_1c00: [u8; 0x400], // $1C00..$1FFF (spriteram $00..$3F, scroll2 $40..$5F, work RAM)
    ram_2000: [u8; 0x800], // mastkin extra RAM ($2000..$27FF)
    nvram: [u8; 0x800],    // $2800..$2FFF (battery-backed NVRAM)
    videoram: [u8; 0x800], // $3000..$37FF
    colorram: [u8; 0x800], // $3800..$3FFF

    // Latches & interrupts
    flip_screen: bool,
    irq_mask: bool,
    nmi_mask: bool,
    z80_irq_line: bool,
    bg_bank: bool,
    sprite_bank1: usize,
    sprite_bank2: usize,
    old_gfx_bank: u8,
    sprites_gfx_banked: bool,

    // Decoded graphics & palette
    tiles: Vec<u8>,
    tile_count: usize,
    sprites: Vec<u8>,
    sprite_count: usize,
    palette: Palette,
    sprite_lut: [u8; 256],
    char_lut: [u8; 256],

    // Outputs & config
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_frac: f64,
    frame_count: u64,
    config: DriverConfig,
    inputs: TrackfldInputs,
}

#[derive(Clone, Copy, Debug, Default)]
struct TrackfldInputs {
    system: u8,
    in0: u8,
    in1: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

struct TrackfldBus<'a> {
    variant: TrackfldVariant,
    main_rom: &'a [u8],
    questions_rom: &'a [u8],
    questions_bank: &'a mut usize,
    ram_0000: &'a mut [u8; 0x80],
    ram_1800: &'a mut [u8; 0x400],
    ram_1c00: &'a mut [u8; 0x400],
    ram_2000: &'a mut [u8; 0x800],
    nvram: &'a mut [u8; 0x800],
    videoram: &'a mut [u8; 0x800],
    colorram: &'a mut [u8; 0x800],
    flip_screen: &'a mut bool,
    irq_mask: &'a mut bool,
    nmi_mask: &'a mut bool,
    z80_irq_line: &'a mut bool,
    clear_irq_req: bool,
    clear_nmi_req: bool,
    bg_bank: &'a mut bool,
    sprite_bank1: &'a mut usize,
    sprite_bank2: &'a mut usize,
    old_gfx_bank: &'a mut u8,
    sound: &'a mut TrackfldSound,
    inputs: TrackfldInputs,
    sn_offset_clocks: u64,
}

impl TrackfldBus<'_> {
    fn write_mainlatch(&mut self, reg: u8, val: u8) {
        let bit = (val & 1) != 0;
        match reg & 7 {
            0 => *self.flip_screen = bit,
            1 => {
                if let TrackfldSound::SubBoard(sb) = self.sound {
                    sb.set_irq_trigger(bit);
                }
            }
            2 => {
                if self.variant == TrackfldVariant::YiearTf {
                    *self.nmi_mask = bit;
                    if !bit {
                        self.clear_nmi_req = true;
                    }
                }
            }
            7 => {
                if self.variant == TrackfldVariant::Wizzquiz {
                    *self.nmi_mask = bit;
                    if !bit {
                        self.clear_nmi_req = true;
                    }
                } else {
                    *self.irq_mask = bit;
                    if !bit {
                        self.clear_irq_req = true;
                        *self.z80_irq_line = false;
                    }
                }
            }
            _ => {}
        }
    }

    fn write_atlantol_gfxbank(&mut self, data: u8) {
        // Exact port of `atlantol_gfxbank_w` (`trackfld.cpp` lines 413-458).
        let bit0 = data & 1;
        if bit0 != 0 {
            *self.sprite_bank2 = 0x200;
            *self.sprite_bank1 = 0;
            *self.old_gfx_bank = 1;
        } else {
            *self.sprite_bank2 = 0;
            *self.sprite_bank1 = 0;
            *self.old_gfx_bank = 0;
        }
        if (data & 3) == 3 {
            *self.sprite_bank1 = if *self.sprite_bank2 != 0 { 0x500 } else { 0x300 };
        } else if (data & 3) == 2 {
            *self.sprite_bank1 = if *self.sprite_bank2 != 0 { 0x300 } else { 0x100 };
        }
        *self.bg_bank = (data & 0x08) != 0;
    }

    fn read_common(&mut self, addr: u16) -> u8 {
        if self.variant == TrackfldVariant::Reaktor {
            return match addr {
                0x0000..=0x7FFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0x9200 => self.inputs.dsw2,
                0x9280 => self.inputs.system,
                0x9281 => self.inputs.in0,
                0x9282 => self.inputs.in1,
                0x9283 => self.inputs.dsw1,
                0x9800..=0x9BFF => self.ram_1800[usize::from(addr - 0x9800)],
                0x9C00..=0x9FFF => self.ram_1c00[usize::from(addr - 0x9C00)],
                0xA800..=0xAFFF => self.nvram[usize::from(addr - 0xA800)],
                0xB000..=0xB7FF => self.videoram[usize::from(addr - 0xB000)],
                0xB800..=0xBFFF => self.colorram[usize::from(addr - 0xB800)],
                _ => 0xFF,
            };
        }

        match addr {
            0x0000..=0x007F if self.variant == TrackfldVariant::Wizzquiz => {
                self.ram_0000[usize::from(addr)]
            }
            0x0000 if self.variant == TrackfldVariant::YiearTf => {
                if let TrackfldSound::Direct { vlm, .. } = self.sound {
                    u8::from(vlm.bsy())
                } else {
                    0
                }
            }
            0x0000..=0x11FF if self.variant == TrackfldVariant::Atlantol => {
                self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
            }
            0x1200..=0x127F => self.inputs.dsw2,
            0x1280..=0x12FF => match addr & 3 {
                0 => self.inputs.system,
                1 => self.inputs.in0,
                2 => self.inputs.in1,
                _ => self.inputs.dsw1,
            },
            0x1300..=0x137F if self.variant == TrackfldVariant::YiearTf => self.inputs.dsw3,
            0x1380..=0x17FF if self.variant == TrackfldVariant::Atlantol => {
                self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
            }
            0x1800..=0x1BFF => self.ram_1800[usize::from(addr - 0x1800)],
            0x1C00..=0x1FFF => self.ram_1c00[usize::from(addr - 0x1C00)],
            0x2000..=0x27FF if self.variant == TrackfldVariant::Mastkin => {
                self.ram_2000[usize::from(addr - 0x2000)]
            }
            0x2000..=0x27FF if self.variant == TrackfldVariant::Atlantol => {
                self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
            }
            0x2800..=0x2FFF => self.nvram[usize::from(addr - 0x2800)],
            0x3000..=0x37FF => self.videoram[usize::from(addr - 0x3000)],
            0x3800..=0x3FFF => self.colorram[usize::from(addr - 0x3800)],
            0x4000..=0x5FFF if self.variant == TrackfldVariant::Atlantol => {
                self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
            }
            0x6000..=0xDFFF if self.variant == TrackfldVariant::Wizzquiz => {
                let off = (*self.questions_bank) * 0x8000 + usize::from(addr - 0x6000);
                self.questions_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x6000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write_common(&mut self, addr: u16, val: u8) {
        if self.variant == TrackfldVariant::Reaktor {
            match addr {
                0x9080..=0x9087 => self.write_mainlatch((addr & 7) as u8, val),
                0x9100 => {
                    if let TrackfldSound::SubBoard(sb) = self.sound {
                        sb.write_command(val);
                    }
                }
                0x9800..=0x9BFF => self.ram_1800[usize::from(addr - 0x9800)] = val,
                0x9C00..=0x9FFF => self.ram_1c00[usize::from(addr - 0x9C00)] = val,
                0xA800..=0xAFFF => self.nvram[usize::from(addr - 0xA800)] = val,
                0xB000..=0xB7FF => self.videoram[usize::from(addr - 0xB000)] = val,
                0xB800..=0xBFFF => self.colorram[usize::from(addr - 0xB800)] = val,
                _ => {}
            }
            return;
        }

        if self.variant == TrackfldVariant::YiearTf && addr <= 0x0003 {
            if let TrackfldSound::Direct { sn, sn_latch, vlm, vlm_rom, .. } = self.sound {
                match addr {
                    0x0000 => *sn_latch = val,
                    0x0001 => sn.write(*sn_latch, self.sn_offset_clocks),
                    0x0002 => {
                        vlm.set_rst((val & 0x04) != 0);
                        vlm.set_st((val & 0x02) != 0, vlm_rom);
                    }
                    0x0003 => vlm.write_data(val),
                    _ => {}
                }
            }
            return;
        }

        match addr {
            0x0000..=0x007F if self.variant == TrackfldVariant::Wizzquiz => {
                self.ram_0000[usize::from(addr)] = val;
            }
            0x0800 if self.variant == TrackfldVariant::Atlantol => {
                self.write_atlantol_gfxbank(val);
            }
            0x10B0..=0x10B7 if self.variant == TrackfldVariant::Mastkin => {
                self.write_mainlatch((addr & 7) as u8, val);
            }
            0x1080..=0x10FF if self.variant != TrackfldVariant::Mastkin => {
                self.write_mainlatch((addr & 7) as u8, val);
            }
            0x1100..=0x117F => {
                if let TrackfldSound::SubBoard(sb) = self.sound {
                    sb.write_command(val);
                }
            }
            0x1800..=0x1BFF => self.ram_1800[usize::from(addr - 0x1800)] = val,
            0x1C00..=0x1FFF => self.ram_1c00[usize::from(addr - 0x1C00)] = val,
            0x2000..=0x27FF if self.variant == TrackfldVariant::Mastkin => {
                self.ram_2000[usize::from(addr - 0x2000)] = val;
            }
            0x2800..=0x2FFF => self.nvram[usize::from(addr - 0x2800)] = val,
            0x3000..=0x37FF => self.videoram[usize::from(addr - 0x3000)] = val,
            0x3800..=0x3FFF => self.colorram[usize::from(addr - 0x3800)] = val,
            0xC000 if self.variant == TrackfldVariant::Wizzquiz => {
                for i in 0..8 {
                    if (val & (1 << i)) == 0 {
                        *self.questions_bank = i;
                        break;
                    }
                }
            }
            _ => {}
        }
    }
}

impl M6809Bus for TrackfldBus<'_> {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        self.read_common(addr)
    }

    #[inline]
    fn write(&mut self, addr: u16, val: u8) {
        self.write_common(addr, val);
    }
}

impl M6800Bus for TrackfldBus<'_> {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        self.read_common(addr)
    }

    #[inline]
    fn write(&mut self, addr: u16, val: u8) {
        self.write_common(addr, val);
    }
}

impl Z80Bus for TrackfldBus<'_> {
    #[inline]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.read_common(address)
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.write_common(address, value);
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.z80_irq_line
    }
}

impl TrackfldBoard {
    /// Instantiates a Track & Field (GX361) family board from `rom_set`.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = TrackfldVariant::from_shortname(rom_set.desc.shortname);

        let mut main_rom = load_region_padded(rom_set, "maincpu", 0x10000);
        if variant == TrackfldVariant::Atlantol && main_rom.len() >= 0x20000 {
            main_rom = main_rom[0x10000..0x20000].to_vec();
        }
        if variant == TrackfldVariant::TrackfldNz {
            for b in &mut main_rom[0x6000..0x10000] {
                let b7 = (*b >> 7) & 1;
                let b6 = (*b >> 6) & 1;
                *b = (*b & 0x3F) | (b6 << 7) | (b7 << 6);
            }
        }

        let mut questions_rom = Vec::new();
        if variant == TrackfldVariant::Wizzquiz {
            for b in &mut main_rom[0xE000..0x10000] {
                *b = b.reverse_bits();
            }
            questions_rom = load_region_padded(rom_set, "user1", 0x40000);
            rearrange_quiz_question_roms(&mut questions_rom);
            for b in &mut questions_rom {
                *b = b.reverse_bits();
            }
        }

        // Graphics ROMs
        let mut gfx1 = load_region_padded(rom_set, "gfx1", 0x4000);
        let mut gfx2 = load_region_padded(rom_set, "gfx2", 0x4000);
        if variant == TrackfldVariant::Reaktor {
            if gfx1.len() > 0x8000 {
                gfx1.truncate(0x8000);
            }
            if gfx2.len() > 0x6000 {
                gfx2.truncate(0x6000);
            }
        }

        let tiles = decode_tiles_8x8_4bpp_packed_msb(&gfx2);
        let tile_count = tiles.len() / 64;
        let sprite_half = gfx1.len() / 2;
        let sprites = decode_sprites_16x16_4bpp_split(&gfx1, sprite_half, false);
        let sprite_count = sprites.len() / 256;

        // Color PROMs
        let mut proms = load_region_padded(rom_set, "proms", 0x220);
        if variant == TrackfldVariant::Mastkin && proms.iter().all(|&b| b == 0) {
            for (i, slot) in proms[..0x20].iter_mut().enumerate() {
                *slot = (i * 4) as u8;
            }
            for i in 0..0x200 {
                proms[0x20 + i] = if (i & 0x0F) == 0 { 0 } else { ((i + i / 16) & 0x0F) as u8 };
            }
        }
        let palette = decode_konami_rgb332_prom(&proms[..0x20]);
        let mut sprite_lut = [0u8; 256];
        let mut char_lut = [0u8; 256];
        for i in 0..256 {
            sprite_lut[i] = proms[0x20 + i] & 0x0F;
            char_lut[i] = (proms[0x120 + i] & 0x0F) | 0x10;
        }

        // Main CPU selection
        let cpu = match variant {
            TrackfldVariant::Standard | TrackfldVariant::Hyprolyb | TrackfldVariant::TrackfldNz => {
                TrackfldCpu::M6809(Konami1Cpu::new(true, 0x0000))
            }
            TrackfldVariant::Atlantol => TrackfldCpu::M6809(Konami1Cpu::new(true, 0x6000)),
            TrackfldVariant::Unencrypted | TrackfldVariant::Mastkin | TrackfldVariant::YiearTf => {
                TrackfldCpu::M6809(Konami1Cpu::new(false, 0x0000))
            }
            TrackfldVariant::Wizzquiz => TrackfldCpu::M6800(M6800Cpu::new(M6800Variant::M6800)),
            TrackfldVariant::Reaktor => TrackfldCpu::Z80(crate::z80::power_on()),
        };

        // Sound subsystem selection
        let sound = if variant == TrackfldVariant::YiearTf {
            let vlm_raw = load_region_padded(rom_set, "vlm", 0x2000);
            let vlm_rom = mirror_vlm_rom_64k(&vlm_raw);
            TrackfldSound::Direct {
                sn: Sn76489Stream::new(MASTER_XTAL_HZ / 12),
                sn_latch: 0,
                vlm: Box::new(Vlm5030::new(VLM_CLOCK_HZ)),
                vlm_rom,
                vlm_buf: Vec::with_capacity(1024),
            }
        } else {
            let mut audio_rom = load_region_padded(rom_set, "audiocpu", 0x4000);
            if variant == TrackfldVariant::Atlantol && audio_rom.len() >= 0x20000 {
                audio_rom = audio_rom[0x10000..0x20000].to_vec();
            }
            let adpcm_rom =
                if matches!(variant, TrackfldVariant::Hyprolyb | TrackfldVariant::Atlantol) {
                    let mut reg = load_region_padded(rom_set, "adpcm", 0x10000);
                    if variant == TrackfldVariant::Atlantol && reg.len() >= 0x20000 {
                        reg = reg[0x10000..0x20000].to_vec();
                    }
                    Some(reg)
                } else {
                    None
                };
            let vlm_rom = if adpcm_rom.is_some() || variant == TrackfldVariant::Wizzquiz {
                Vec::new()
            } else {
                rom_set.region("vlm").map(mirror_vlm_rom_64k).unwrap_or_default()
            };
            TrackfldSound::SubBoard(Box::new(KonamiSportsAudio::new(
                KonamiSoundVariant::Trackfld,
                audio_rom,
                vlm_rom,
                adpcm_rom,
            )))
        };

        let mut board = Self {
            desc: rom_set.desc,
            variant,
            main_rom,
            questions_rom,
            questions_bank: 0,
            cpu,
            sound,
            ram_0000: [0; 0x80],
            ram_1800: [0; 0x400],
            ram_1c00: [0; 0x400],
            ram_2000: [0; 0x800],
            nvram: [0; 0x800],
            videoram: [0; 0x800],
            colorram: [0; 0x800],
            flip_screen: false,
            irq_mask: false,
            nmi_mask: false,
            z80_irq_line: false,
            bg_bank: false,
            sprite_bank1: 0,
            sprite_bank2: 0,
            old_gfx_bank: 0,
            sprites_gfx_banked: variant == TrackfldVariant::Atlantol,
            tiles,
            tile_count,
            sprites,
            sprite_count,
            palette,
            sprite_lut,
            char_lut,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_frac: 0.0,
            frame_count: 0,
            config: *config,
            inputs: TrackfldInputs {
                system: 0xFF,
                in0: 0xFF,
                in1: 0xFF,
                dsw1: 0xFF,
                dsw2: 0x59,
                dsw3: 0xFF,
            },
        };
        board.reset();
        Ok(board)
    }

    fn build_inputs(&self, input: &FrameInput) -> TrackfldInputs {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let p3 = input.pads[2];
        let p4 = input.pads[3];

        let mut system = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            system &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            system &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) || input.service_active {
            system &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            system &= !0x08;
        }
        if p2.has(ArcadePad::START) {
            system &= !0x10;
        }

        let (in0, in1, dsw1, dsw2, dsw3) = match self.variant {
            TrackfldVariant::Mastkin => {
                let in0 = konami_stick_byte(p1, input.axes[0], false);
                let mut d1 = 0xD6u8;
                d1 = match self.config.difficulty {
                    Difficulty::Easiest | Difficulty::Easy => (d1 & !0x0C) | 0x0C,
                    Difficulty::Normal => (d1 & !0x0C) | 0x04,
                    Difficulty::Hard => (d1 & !0x0C) | 0x08,
                    Difficulty::Hardest => d1 & !0x0C,
                    Difficulty::Default => d1,
                };
                (in0, 0xFF, d1, 0x00, 0xFF)
            }
            TrackfldVariant::Wizzquiz => {
                let mut in0 = 0xFFu8;
                if p2.has(ArcadePad::BTN3) {
                    in0 &= !0x01;
                }
                if p2.has(ArcadePad::BTN2) {
                    in0 &= !0x02;
                }
                if p2.has(ArcadePad::BTN1) {
                    in0 &= !0x04;
                }
                if p1.has(ArcadePad::BTN4) {
                    in0 &= !0x08;
                }
                if p1.has(ArcadePad::BTN3) {
                    in0 &= !0x10;
                }
                if p1.has(ArcadePad::BTN2) {
                    in0 &= !0x20;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 &= !0x40;
                }
                let mut in1 = 0xFFu8;
                if p3.has(ArcadePad::COIN) {
                    in1 &= !0x04;
                }
                if p1.has(ArcadePad::BTN5) {
                    in1 &= !0x08;
                }
                let d1 = if self.config.free_play { 0x00 } else { 0xFF };
                (in0, in1, d1, 0xFF, 0xFF)
            }
            TrackfldVariant::Reaktor => {
                let combined = ArcadePad(p1.0 | p2.0);
                let axes = if input.axes[0][0] != 0 || input.axes[0][1] != 0 {
                    input.axes[0]
                } else {
                    input.axes[1]
                };
                let in0 = konami_stick_byte(combined, axes, false) | 0xE0;
                let mut d2 = 0xEFu8; // vertical monitor bit0=1, wipe highscores off bit4=0
                if self.config.free_play {
                    d2 &= !0x08;
                }
                (in0, 0xFF, 0xBF, d2, 0xFF)
            }
            TrackfldVariant::YiearTf => {
                let in0 = konami_stick_byte(p1, input.axes[0], false);
                let in1 = konami_stick_byte(p2, input.axes[1], false);
                let d1 = if self.config.free_play { 0x00 } else { 0xFF };
                let mut d2 = 0x5Bu8;
                d2 = match self.config.difficulty {
                    Difficulty::Easiest | Difficulty::Easy => (d2 & !0x30) | 0x30,
                    Difficulty::Normal => (d2 & !0x30) | 0x10,
                    Difficulty::Hard => (d2 & !0x30) | 0x20,
                    Difficulty::Hardest => d2 & !0x30,
                    Difficulty::Default => d2,
                };
                let mut d3 = 0xFFu8;
                if p1.has(ArcadePad::TEST) || input.service_active {
                    d3 &= !0x04;
                }
                (in0, in1, d1, d2, d3)
            }
            _ => {
                let mut in0 = 0x88 | sports_player_bits(p1) | (sports_player_bits(p2) << 4);
                if p3.has(ArcadePad::START) {
                    in0 &= !0x08;
                }
                let mut in1 = 0x88 | sports_player_bits(p3) | (sports_player_bits(p4) << 4);
                if p4.has(ArcadePad::START) {
                    in1 &= !0x08;
                }
                let d1 = if self.config.free_play { 0x00 } else { 0xFF };
                let mut d2 = if self.variant == TrackfldVariant::Atlantol { 0x5B } else { 0x59 };
                if self.variant == TrackfldVariant::Atlantol && self.config.region == Region::Europe
                {
                    d2 |= 0x04;
                }
                d2 = match self.config.difficulty {
                    Difficulty::Easiest | Difficulty::Easy => (d2 & !0x60) | 0x60,
                    Difficulty::Normal => (d2 & !0x60) | 0x40,
                    Difficulty::Hard => (d2 & !0x60) | 0x20,
                    Difficulty::Hardest => d2 & !0x60,
                    Difficulty::Default => d2,
                };
                (in0, in1, d1, d2, 0xFF)
            }
        };

        TrackfldInputs { system, in0, in1, dsw1, dsw2, dsw3 }
    }

    fn render_frame(&mut self) {
        let flip = self.flip_screen;
        let rgba = self.fb.rgba_mut();

        // 64x32 tilemap with per-row horizontal scroll (`scroll` at $1840..$185F, `scroll2` at $1C40..$1C5F).
        for fb_y in 0..(SCREEN_H as usize) {
            let hw_y = if flip {
                255 - (fb_y + VIS_Y_OFFSET as usize)
            } else {
                fb_y + VIS_Y_OFFSET as usize
            };
            let row = hw_y >> 3;
            let raw_scroll = usize::from(self.ram_1800[0x40 + row])
                + 256 * usize::from(self.ram_1c00[0x40 + row] & 0x01);
            let row_off = fb_y * (SCREEN_W as usize) * 4;

            for sx in 0..(SCREEN_W as usize) {
                // Flipped, the tilemap turns and its scroll counts the other way (`scrollx = -scrollx`
                // in MAME's `hyperspt.cpp` and `trackfld.cpp`).
                let tm_x = if flip {
                    (255 + 512 - sx - raw_scroll) & 511
                } else {
                    (sx + raw_scroll) & 511
                };
                let tx = tm_x >> 3;
                let tile_idx = (row << 6) | tx;
                let attr = self.colorram[tile_idx];
                let mut code = usize::from(self.videoram[tile_idx]) + 4 * usize::from(attr & 0xC0);
                if self.bg_bank {
                    code |= 0x400;
                }
                let color = usize::from(attr & 0x0F);
                let mut px = tm_x & 7;
                let mut py = hw_y & 7;
                if (attr & 0x10) != 0 {
                    px = 7 - px;
                }
                if (attr & 0x20) != 0 {
                    py = 7 - py;
                }
                let pix = if self.tile_count > 0 {
                    usize::from(self.tiles[(code % self.tile_count) * 64 + py * 8 + px])
                } else {
                    0
                };
                let pal_idx = usize::from(self.char_lut[(color << 4) | pix]);
                let c = self.palette.get(pal_idx);
                let dst = row_off + sx * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }

        // 32 16x16 sprites (`spriteram` at $1C00..$1C3F, `spriteram2` at $1800..$183F).
        if self.sprite_count == 0 {
            return;
        }
        let mut offs = 0x3Ei32;
        while offs >= 0 {
            let o = offs as usize;
            let attr = self.ram_1800[o];
            let mut code = usize::from(self.ram_1c00[o + 1]);
            let color = usize::from(attr & 0x0F);
            if !self.sprites_gfx_banked && (attr & 1) != 0 {
                code |= 0x100;
            }
            let sprite_idx = (code + self.sprite_bank1 + self.sprite_bank2) % self.sprite_count;
            let flipx = (attr & 0x40) == 0;
            let mut flipy = (attr & 0x80) != 0;
            let sx = i32::from(self.ram_1c00[o]) - 1;
            let mut sy = 240 - i32::from(self.ram_1800[o + 1]);
            if flip {
                sy = 240 - sy;
                flipy = !flipy;
            }
            sy += 1;

            let sprite_base = sprite_idx * 256;
            for base_x in [sx, sx - 256] {
                for py in 0..16i32 {
                    let dst_y = sy + py - VIS_Y_OFFSET;
                    if !(0..(SCREEN_H as i32)).contains(&dst_y) {
                        continue;
                    }
                    let src_y = if flipy { 15 - py } else { py } as usize;
                    let row_off = (dst_y as usize) * (SCREEN_W as usize) * 4;
                    for px in 0..16i32 {
                        let dst_x = base_x + px;
                        if !(0..(SCREEN_W as i32)).contains(&dst_x) {
                            continue;
                        }
                        let src_x = if flipx { 15 - px } else { px } as usize;
                        let pix = usize::from(self.sprites[sprite_base + src_y * 16 + src_x]);
                        let pal_idx = self.sprite_lut[(color << 4) | pix];
                        if pal_idx == 0 {
                            continue;
                        }
                        let c = self.palette.get(usize::from(pal_idx));
                        let dst = row_off + (dst_x as usize) * 4;
                        rgba[dst..dst + 4].copy_from_slice(&c);
                    }
                }
            }
            offs -= 2;
        }
    }
}

impl ArcadeDriver for TrackfldBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let cpu_name = match self.variant {
            TrackfldVariant::Wizzquiz => "MC6800 @ 2.05 MHz",
            TrackfldVariant::Reaktor => "Z80 @ 3.07 MHz",
            TrackfldVariant::Unencrypted | TrackfldVariant::Mastkin | TrackfldVariant::YiearTf => {
                "MC6809E @ 1.54 MHz"
            }
            _ => "Konami-1 @ 1.54 MHz",
        };
        let snd_name = match self.variant {
            TrackfldVariant::YiearTf => "SN76489A + VLM5030",
            TrackfldVariant::Hyprolyb | TrackfldVariant::Atlantol => {
                "Z80 + SN76489A + DAC + M6802/MSM5205"
            }
            _ => "Z80 + SN76489A + DAC + VLM5030",
        };
        format!("Konami GX361 ({cpu_name}, {snd_name}, 256x224)")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.inputs = self.build_inputs(input);
        let total_samples = samples_for_frame(self.desc.screen.refresh_hz, &mut self.audio_frac);
        if render_audio {
            self.mixer.begin_frame(total_samples);
        }
        match &mut self.sound {
            TrackfldSound::SubBoard(sb) => sb.begin_frame(),
            TrackfldSound::Direct { vlm_buf, .. } => vlm_buf.clear(),
        }

        let base_cycles_per_frame = match self.variant {
            TrackfldVariant::Wizzquiz => 33_792u32,
            TrackfldVariant::Reaktor => 50_688u32,
            _ => 25_344u32,
        };
        let frame_budget = scale_cycles(base_cycles_per_frame, self.config.cpu_speed_percent);
        let vtotal = 264u32;
        let mut cycles_done = 0u32;
        let mut samples_done = 0usize;

        for line in 0..vtotal {
            // Trigger scanline / VBlank interrupts.
            if line == 240 {
                match self.variant {
                    TrackfldVariant::Wizzquiz => {
                        if self.nmi_mask
                            && let TrackfldCpu::M6800(c) = &mut self.cpu
                        {
                            c.set_nmi(true);
                        }
                    }
                    TrackfldVariant::Reaktor => {
                        if self.irq_mask {
                            self.z80_irq_line = true;
                        }
                    }
                    _ => {
                        if self.irq_mask
                            && let TrackfldCpu::M6809(c) = &mut self.cpu
                        {
                            c.set_irq(true);
                        }
                    }
                }
            }
            if self.variant == TrackfldVariant::YiearTf
                && (line & 0x1F) == 0x10
                && self.nmi_mask
                && let TrackfldCpu::M6809(c) = &mut self.cpu
            {
                c.set_nmi(true);
            }

            let target_cycles =
                ((u64::from(line + 1) * u64::from(frame_budget)) / u64::from(vtotal)) as u32;
            let step_cycles = target_cycles.saturating_sub(cycles_done);
            let sn_off = (u64::from(cycles_done) * 25_344) / u64::from(frame_budget.max(1));

            let mut bus = TrackfldBus {
                variant: self.variant,
                main_rom: &self.main_rom,
                questions_rom: &self.questions_rom,
                questions_bank: &mut self.questions_bank,
                ram_0000: &mut self.ram_0000,
                ram_1800: &mut self.ram_1800,
                ram_1c00: &mut self.ram_1c00,
                ram_2000: &mut self.ram_2000,
                nvram: &mut self.nvram,
                videoram: &mut self.videoram,
                colorram: &mut self.colorram,
                flip_screen: &mut self.flip_screen,
                irq_mask: &mut self.irq_mask,
                nmi_mask: &mut self.nmi_mask,
                z80_irq_line: &mut self.z80_irq_line,
                clear_irq_req: false,
                clear_nmi_req: false,
                bg_bank: &mut self.bg_bank,
                sprite_bank1: &mut self.sprite_bank1,
                sprite_bank2: &mut self.sprite_bank2,
                old_gfx_bank: &mut self.old_gfx_bank,
                sound: &mut self.sound,
                inputs: self.inputs,
                sn_offset_clocks: sn_off,
            };

            match &mut self.cpu {
                TrackfldCpu::M6809(c) => {
                    let mut ran = 0u32;
                    while ran < step_cycles {
                        ran = ran.saturating_add(c.step(&mut bus));
                        if bus.clear_irq_req {
                            bus.clear_irq_req = false;
                            c.set_irq(false);
                        }
                        if bus.clear_nmi_req {
                            bus.clear_nmi_req = false;
                            c.set_nmi(false);
                        }
                    }
                    cycles_done = cycles_done.saturating_add(ran);
                }
                TrackfldCpu::M6800(c) => {
                    let mut ran = 0u32;
                    while ran < step_cycles {
                        ran = ran.saturating_add(c.step(&mut bus));
                        if bus.clear_nmi_req {
                            bus.clear_nmi_req = false;
                            c.set_nmi(false);
                        }
                    }
                    cycles_done = cycles_done.saturating_add(ran);
                }
                TrackfldCpu::Z80(c) => {
                    let target = c.cycles().saturating_add(u64::from(step_cycles));
                    c.run(&mut bus, target);
                    cycles_done = cycles_done.saturating_add(step_cycles);
                }
            }

            let target_samples = ((usize::try_from(line + 1).unwrap_or(1) * total_samples)
                / (vtotal as usize))
                .min(total_samples);
            let sample_slice = target_samples.saturating_sub(samples_done);
            samples_done = target_samples;

            if sample_slice > 0 {
                match &mut self.sound {
                    TrackfldSound::SubBoard(sb) => sb.step_slice(sample_slice, render_audio),
                    TrackfldSound::Direct { vlm, vlm_rom, vlm_buf, .. } => {
                        for _ in 0..sample_slice {
                            let s = vlm.step_output_sample(vlm_rom, DEFAULT_SAMPLE_RATE);
                            if render_audio {
                                vlm_buf.push(s);
                            }
                        }
                    }
                }
            }
        }

        match &mut self.sound {
            TrackfldSound::SubBoard(sb) => sb.finish_frame(&mut self.mixer, render_audio),
            TrackfldSound::Direct { sn, vlm_buf, .. } => {
                sn.finish_frame_exact(25_344, &mut self.mixer, route(1.0, SN76489), render_audio);
                if render_audio {
                    self.mixer.mix_mono(vlm_buf, route(1.0, VLM5030));
                }
            }
        }
        if render_audio {
            let _ = self.mixer.finish_frame(false);
        }
        if render_video {
            self.render_frame();
        }
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.ram_0000.fill(0);
        self.ram_1800.fill(0);
        self.ram_1c00.fill(0);
        self.ram_2000.fill(0);
        self.videoram.fill(0);
        self.colorram.fill(0);
        self.questions_bank = 0;
        self.flip_screen = false;
        self.irq_mask = false;
        self.nmi_mask = false;
        self.z80_irq_line = false;
        self.bg_bank = false;
        self.sprite_bank1 = 0;
        self.sprite_bank2 = 0;
        self.old_gfx_bank = 0;
        self.audio_frac = 0.0;
        self.frame_count = 0;
        self.mixer.reset();

        match &mut self.sound {
            TrackfldSound::SubBoard(sb) => sb.reset(),
            TrackfldSound::Direct { sn, sn_latch, vlm, vlm_buf, .. } => {
                sn.reset();
                *sn_latch = 0;
                vlm.reset();
                vlm_buf.clear();
            }
        }

        let mut bus = TrackfldBus {
            variant: self.variant,
            main_rom: &self.main_rom,
            questions_rom: &self.questions_rom,
            questions_bank: &mut self.questions_bank,
            ram_0000: &mut self.ram_0000,
            ram_1800: &mut self.ram_1800,
            ram_1c00: &mut self.ram_1c00,
            ram_2000: &mut self.ram_2000,
            nvram: &mut self.nvram,
            videoram: &mut self.videoram,
            colorram: &mut self.colorram,
            flip_screen: &mut self.flip_screen,
            irq_mask: &mut self.irq_mask,
            nmi_mask: &mut self.nmi_mask,
            z80_irq_line: &mut self.z80_irq_line,
            clear_irq_req: false,
            clear_nmi_req: false,
            bg_bank: &mut self.bg_bank,
            sprite_bank1: &mut self.sprite_bank1,
            sprite_bank2: &mut self.sprite_bank2,
            old_gfx_bank: &mut self.old_gfx_bank,
            sound: &mut self.sound,
            inputs: self.inputs,
            sn_offset_clocks: 0,
        };
        match &mut self.cpu {
            TrackfldCpu::M6809(c) => {
                c.set_irq(false);
                c.set_nmi(false);
                c.reset(&mut bus);
            }
            TrackfldCpu::M6800(c) => {
                c.set_irq(false);
                c.set_nmi(false);
                c.reset(&mut bus);
            }
            TrackfldCpu::Z80(c) => c.reset(),
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        90
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TRKF", 1, |io, _| {
            self.cpu.state(io);
            self.sound.state(io);
            self.questions_bank.state(io);
            self.ram_0000.state(io);
            self.ram_1800.state(io);
            self.ram_1c00.state(io);
            self.ram_2000.state(io);
            self.nvram.state(io);
            self.videoram.state(io);
            self.colorram.state(io);
            self.flip_screen.state(io);
            self.irq_mask.state(io);
            self.nmi_mask.state(io);
            self.z80_irq_line.state(io);
            self.bg_bank.state(io);
            self.sprite_bank1.state(io);
            self.sprite_bank2.state(io);
            self.old_gfx_bank.state(io);
            self.mixer.state(io);
            self.audio_frac.state(io);
            self.frame_count.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(self.nvram.len());
        self.nvram[..n].copy_from_slice(&data[..n]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram_1800)
    }
}

fn create_trackfld_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(TrackfldBoard::new(rom_set, config)?))
}

// ===========================================================================
// Driver 2: Hyper Sports & Road Fighter (GX330 / GX461, 5 sets)
// ===========================================================================

/// Hardware variant for `hyperspt` / `roadf` ROM sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HypersptVariant {
    /// Hyper Sports / Hyper Olympic '84 (Konami-1 + VLM5030).
    Hyperspt,
    /// Hyper Sports bootleg (Konami-1 + M6802/MSM5205 ADPCM + ROM patching).
    HypersptBootleg,
    /// Road Fighter (Konami-1 + 1536 tiles + 256 sprites, no VLM).
    RoadFighter,
}

impl HypersptVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "hypersptb" => Self::HypersptBootleg,
            "roadf" | "roadf2" | "roadfu" | "roadfh" => Self::RoadFighter,
            _ => Self::Hyperspt,
        }
    }
}

/// Konami Hyper Sports (GX330) and Road Fighter (GX461) arcade board driver.
pub struct HypersptBoard {
    desc: &'static RomSetDesc,
    variant: HypersptVariant,
    main_rom: Vec<u8>,
    cpu: Konami1Cpu,
    sound: KonamiSportsAudio,

    spriteram: [u8; 0xC0], // $1000..$10BF
    scroll: [u8; 0x40],    // $10C0..$10FF
    videoram: [u8; 0x800], // $2000..$27FF
    colorram: [u8; 0x800], // $2800..$2FFF
    work_ram: [u8; 0x800], // $3000..$37FF
    nvram: [u8; 0x800],    // $3800..$3FFF

    flip_screen: bool,
    irq_mask: bool,

    tiles: Vec<u8>,
    tile_count: usize,
    sprites: Vec<u8>,
    sprite_count: usize,
    palette: Palette,
    sprite_lut: [u8; 256],
    char_lut: [u8; 256],

    fb: Framebuffer,
    mixer: AudioMixer,
    audio_frac: f64,
    frame_count: u64,
    config: DriverConfig,
    inputs: HypersptInputs,
}

#[derive(Clone, Copy, Debug, Default)]
struct HypersptInputs {
    system: u8,
    p1: u8,
    p2: u8,
    dsw1: u8,
    dsw2: u8,
}

struct HypersptBus<'a> {
    main_rom: &'a [u8],
    spriteram: &'a mut [u8; 0xC0],
    scroll: &'a mut [u8; 0x40],
    videoram: &'a mut [u8; 0x800],
    colorram: &'a mut [u8; 0x800],
    work_ram: &'a mut [u8; 0x800],
    nvram: &'a mut [u8; 0x800],
    flip_screen: &'a mut bool,
    irq_mask: &'a mut bool,
    clear_irq_req: bool,
    sound: &'a mut KonamiSportsAudio,
    inputs: HypersptInputs,
}

impl M6809Bus for HypersptBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x1000..=0x10BF => self.spriteram[usize::from(addr - 0x1000)],
            0x10C0..=0x10FF => self.scroll[usize::from(addr - 0x10C0)],
            0x1600 => self.inputs.dsw2,
            0x1680 => self.inputs.system,
            0x1681 => self.inputs.p1,
            0x1682 => self.inputs.p2,
            0x1683 => self.inputs.dsw1,
            0x2000..=0x27FF => self.videoram[usize::from(addr - 0x2000)],
            0x2800..=0x2FFF => self.colorram[usize::from(addr - 0x2800)],
            0x3000..=0x37FF => self.work_ram[usize::from(addr - 0x3000)],
            0x3800..=0x3FFF => self.nvram[usize::from(addr - 0x3800)],
            0x4000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x1000..=0x10BF => self.spriteram[usize::from(addr - 0x1000)] = val,
            0x10C0..=0x10FF => self.scroll[usize::from(addr - 0x10C0)] = val,
            0x1480..=0x1487 => {
                let bit = (val & 1) != 0;
                match addr & 7 {
                    0 => *self.flip_screen = bit,
                    1 => self.sound.set_irq_trigger(bit),
                    7 => {
                        *self.irq_mask = bit;
                        if !bit {
                            self.clear_irq_req = true;
                        }
                    }
                    _ => {}
                }
            }
            0x1500 => self.sound.write_command(val),
            0x2000..=0x27FF => self.videoram[usize::from(addr - 0x2000)] = val,
            0x2800..=0x2FFF => self.colorram[usize::from(addr - 0x2800)] = val,
            0x3000..=0x37FF => self.work_ram[usize::from(addr - 0x3000)] = val,
            0x3800..=0x3FFF => self.nvram[usize::from(addr - 0x3800)] = val,
            _ => {}
        }
    }
}

impl HypersptBoard {
    /// Instantiates a Hyper Sports / Road Fighter arcade board from `rom_set`.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = HypersptVariant::from_shortname(rom_set.desc.shortname);
        let main_rom = load_region_padded(rom_set, "maincpu", 0x10000);
        let audio_rom = load_region_padded(rom_set, "audiocpu", 0x4000);

        let (sprite_size, tile_size) = match variant {
            HypersptVariant::RoadFighter => (0x8000, 0xC000),
            _ => (0x10000, 0x8000),
        };
        let mut sprite_rom = load_region_padded(rom_set, "sprites", sprite_size);
        let mut tile_rom = load_region_padded(rom_set, "tiles", tile_size);

        if variant == HypersptVariant::HypersptBootleg {
            if let Some(s20) = rom_set.region("sprites_20")
                && s20.len() >= 0x8000
                && sprite_rom.len() >= 0x10000
            {
                sprite_rom[0xE000..0x10000].copy_from_slice(&s20[0x6000..0x8000]);
            }
            if let Some(tb) = rom_set.region("tiles_b")
                && tb.len() >= 0x6000
                && tile_rom.len() >= 0x2000
            {
                tile_rom[0x0000..0x2000].copy_from_slice(&tb[0x4000..0x6000]);
            }
        }

        let tiles = decode_tiles_8x8_4bpp_split(&tile_rom, tile_size / 2, false);
        let tile_count = tiles.len() / 64;
        let sprites = decode_sprites_16x16_4bpp_split(&sprite_rom, sprite_size / 2, false);
        let sprite_count = sprites.len() / 256;

        let proms = load_region_padded(rom_set, "proms", 0x220);
        let palette = decode_konami_rgb332_prom(&proms[..0x20]);
        let mut sprite_lut = [0u8; 256];
        let mut char_lut = [0u8; 256];
        for i in 0..256 {
            sprite_lut[i] = proms[0x20 + i] & 0x0F;
            char_lut[i] = (proms[0x120 + i] & 0x0F) | 0x10;
        }

        let adpcm_rom = if variant == HypersptVariant::HypersptBootleg {
            Some(load_region_padded(rom_set, "adpcm", 0x10000))
        } else {
            None
        };
        let vlm_rom = if variant == HypersptVariant::Hyperspt {
            rom_set.region("vlm").map(<[u8]>::to_vec).unwrap_or_default()
        } else {
            Vec::new()
        };

        let encrypted = rom_set.desc.shortname != "roadfu";
        let mut board = Self {
            desc: rom_set.desc,
            variant,
            main_rom,
            cpu: Konami1Cpu::new(encrypted, 0x0000),
            sound: KonamiSportsAudio::new(
                KonamiSoundVariant::Hyperspt,
                audio_rom,
                vlm_rom,
                adpcm_rom,
            ),
            spriteram: [0; 0xC0],
            scroll: [0; 0x40],
            videoram: [0; 0x800],
            colorram: [0; 0x800],
            work_ram: [0; 0x800],
            nvram: [0; 0x800],
            flip_screen: false,
            irq_mask: false,
            tiles,
            tile_count,
            sprites,
            sprite_count,
            palette,
            sprite_lut,
            char_lut,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_frac: 0.0,
            frame_count: 0,
            config: *config,
            inputs: HypersptInputs {
                system: 0xFF,
                p1: 0xFF,
                p2: if variant == HypersptVariant::RoadFighter { 0xBF } else { 0xFF },
                dsw1: 0xFF,
                dsw2: 0x49,
            },
        };
        board.reset();
        Ok(board)
    }

    fn build_inputs(&self, input: &FrameInput) -> HypersptInputs {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let p3 = input.pads[2];
        let p4 = input.pads[3];

        let mut system = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            system &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            system &= !0x02;
        }
        if p1.has(ArcadePad::START) {
            system &= !0x08;
        }
        if p2.has(ArcadePad::START) {
            system &= !0x10;
        }

        let dsw1 = if self.config.free_play { 0x00 } else { 0xFF };

        if self.variant == HypersptVariant::RoadFighter {
            if p1.has(ArcadePad::SERVICE) || input.service_active {
                system &= !0x04;
            }
            // The driving layout: the stick steers, the gas (R2 or A) is the cabinet's low-speed
            // accelerator (button 1) and R1 or X its high-speed one (button 2). The game moves a
            // standing car off only in low speed and keeps to low while both are held.
            let road_pad = |player: usize| -> u8 {
                let drive = Drive::read(input, player);
                let mut v = 0xFFu8;
                if drive.left_on() {
                    v &= !0x01;
                }
                if drive.right_on() {
                    v &= !0x02;
                }
                if drive.gas_on() {
                    v &= !0x10;
                }
                if drive.gear_up || drive.extra[0] {
                    v &= !0x20;
                }
                v
            };
            let in1 = road_pad(0);
            // CRITICAL (`hyperspt.cpp` line 512): P2 bit 6 (`0x40`) MUST be 0 or Road Fighter will not boot.
            let in2 = road_pad(1) & !0x40;
            let mut dsw2 = 0x2Du8; // Allow Continue=No, Opponents=Normal, Speed=Fast, Fuel=Normal, Upright, Demo=On
            dsw2 = match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => (dsw2 & !0x3E) | 0x36,
                Difficulty::Hard => (dsw2 & !0x3E) | 0x1A,
                Difficulty::Hardest => (dsw2 & !0x3E) | 0x08,
                Difficulty::Default | Difficulty::Normal => dsw2,
            };
            HypersptInputs { system, p1: in1, p2: in2, dsw1, dsw2 }
        } else {
            if p3.has(ArcadePad::COIN) {
                system &= !0x04;
            }
            if p4.has(ArcadePad::COIN) {
                system &= !0x20;
            }
            let mut p1_p2 = 0x88 | sports_player_bits(p1) | (sports_player_bits(p2) << 4);
            if p3.has(ArcadePad::START) {
                p1_p2 &= !0x08;
            }
            let mut p3_p4 = 0x88 | sports_player_bits(p3) | (sports_player_bits(p4) << 4);
            if p4.has(ArcadePad::START) {
                p3_p4 &= !0x08;
            }
            let mut dsw2 = 0x49u8; // Game Over after last event, Upright, Demo=On, Keep records, Normal 8
            dsw2 = match self.config.difficulty {
                Difficulty::Easiest => (dsw2 & !0xF0) | 0xF0,
                Difficulty::Easy => (dsw2 & !0xF0) | 0xC0,
                Difficulty::Normal => (dsw2 & !0xF0) | 0x40,
                Difficulty::Hard => (dsw2 & !0xF0) | 0x20,
                Difficulty::Hardest => dsw2 & !0xF0,
                Difficulty::Default => dsw2,
            };
            HypersptInputs { system, p1: p1_p2, p2: p3_p4, dsw1, dsw2 }
        }
    }

    fn render_frame(&mut self) {
        let flip = self.flip_screen;
        let is_roadf = self.variant == HypersptVariant::RoadFighter;
        let rgba = self.fb.rgba_mut();

        for fb_y in 0..(SCREEN_H as usize) {
            let hw_y = if flip {
                255 - (fb_y + VIS_Y_OFFSET as usize)
            } else {
                fb_y + VIS_Y_OFFSET as usize
            };
            let row = hw_y >> 3;
            let raw_scroll = usize::from(self.scroll[row * 2])
                + 256 * usize::from(self.scroll[row * 2 + 1] & 0x01);
            let row_off = fb_y * (SCREEN_W as usize) * 4;

            for sx in 0..(SCREEN_W as usize) {
                // Flipped, the tilemap turns and its scroll counts the other way (`scrollx = -scrollx`
                // in MAME's `hyperspt.cpp` and `trackfld.cpp`).
                let tm_x = if flip {
                    (255 + 512 - sx - raw_scroll) & 511
                } else {
                    (sx + raw_scroll) & 511
                };
                let tx = tm_x >> 3;
                let tile_idx = (row << 6) | tx;
                let attr = self.colorram[tile_idx];
                let code = if is_roadf {
                    usize::from(self.videoram[tile_idx])
                        + (usize::from(attr & 0x80) << 1)
                        + (usize::from(attr & 0x60) << 4)
                } else {
                    usize::from(self.videoram[tile_idx])
                        + (usize::from(attr & 0x80) << 1)
                        + (usize::from(attr & 0x40) << 3)
                };
                let color = usize::from(attr & 0x0F);
                let mut px = tm_x & 7;
                let mut py = hw_y & 7;
                if (attr & 0x10) != 0 {
                    px = 7 - px;
                }
                if !is_roadf && (attr & 0x20) != 0 {
                    py = 7 - py;
                }
                let pix = if self.tile_count > 0 {
                    usize::from(self.tiles[(code % self.tile_count) * 64 + py * 8 + px])
                } else {
                    0
                };
                let pal_idx = usize::from(self.char_lut[(color << 4) | pix]);
                let c = self.palette.get(pal_idx);
                let dst = row_off + sx * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }

        if self.sprite_count == 0 {
            return;
        }
        let mut offs = 0xBCi32;
        while offs >= 0 {
            let o = offs as usize;
            let attr = self.spriteram[o];
            let sx = i32::from(self.spriteram[o + 3]);
            let mut sy = 240 - i32::from(self.spriteram[o + 1]);
            let code = (usize::from(self.spriteram[o + 2]) + 8 * usize::from(attr & 0x20))
                % self.sprite_count;
            let color = usize::from(attr & 0x0F);
            let flipx = (attr & 0x40) == 0;
            let mut flipy = (attr & 0x80) != 0;
            if flip {
                sy = 240 - sy;
                flipy = !flipy;
            }
            sy += 1;

            let sprite_base = code * 256;
            for base_x in [sx, sx - 256] {
                for py in 0..16i32 {
                    let dst_y = sy + py - VIS_Y_OFFSET;
                    if !(0..(SCREEN_H as i32)).contains(&dst_y) {
                        continue;
                    }
                    let src_y = if flipy { 15 - py } else { py } as usize;
                    let row_off = (dst_y as usize) * (SCREEN_W as usize) * 4;
                    for px in 0..16i32 {
                        let dst_x = base_x + px;
                        if !(0..(SCREEN_W as i32)).contains(&dst_x) {
                            continue;
                        }
                        let src_x = if flipx { 15 - px } else { px } as usize;
                        let pix = usize::from(self.sprites[sprite_base + src_y * 16 + src_x]);
                        let pal_idx = self.sprite_lut[(color << 4) | pix];
                        if pal_idx == 0 {
                            continue;
                        }
                        let c = self.palette.get(usize::from(pal_idx));
                        let dst = row_off + (dst_x as usize) * 4;
                        rgba[dst..dst + 4].copy_from_slice(&c);
                    }
                }
            }
            offs -= 4;
        }
    }
}

impl ArcadeDriver for HypersptBoard {
    fn control_hints(&self) -> Vec<ControlHint> {
        if self.variant == HypersptVariant::RoadFighter {
            vec![
                crate::drive::STEER_HINT,
                ("R2 or A", "accelerate, low speed"),
                ("R1 or X", "accelerate, high speed"),
            ]
        } else {
            Vec::new()
        }
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.variant {
            HypersptVariant::RoadFighter => {
                "Konami GX461 Road Fighter (Konami-1 @ 1.54 MHz, Z80 + SN76489A + DAC, 256x224)"
                    .to_string()
            }
            HypersptVariant::HypersptBootleg => {
                "Konami GX330 Bootleg (Konami-1 @ 1.54 MHz, Z80 + SN76489A + DAC + MSM5205, 256x224)"
                    .to_string()
            }
            HypersptVariant::Hyperspt => {
                "Konami GX330 Hyper Sports (Konami-1 @ 1.54 MHz, Z80 + SN76489A + DAC + VLM5030, 256x224)"
                    .to_string()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.inputs = self.build_inputs(input);
        let total_samples = samples_for_frame(self.desc.screen.refresh_hz, &mut self.audio_frac);
        if render_audio {
            self.mixer.begin_frame(total_samples);
        }
        self.sound.begin_frame();

        let frame_budget = scale_cycles(25_600, self.config.cpu_speed_percent);
        let vtotal = 264u32;
        let mut cycles_done = 0u32;
        let mut samples_done = 0usize;

        for line in 0..vtotal {
            if line == 240 && self.irq_mask {
                self.cpu.set_irq(true);
            }

            let target_cycles =
                ((u64::from(line + 1) * u64::from(frame_budget)) / u64::from(vtotal)) as u32;
            let step_cycles = target_cycles.saturating_sub(cycles_done);

            let mut bus = HypersptBus {
                main_rom: &self.main_rom,
                spriteram: &mut self.spriteram,
                scroll: &mut self.scroll,
                videoram: &mut self.videoram,
                colorram: &mut self.colorram,
                work_ram: &mut self.work_ram,
                nvram: &mut self.nvram,
                flip_screen: &mut self.flip_screen,
                irq_mask: &mut self.irq_mask,
                clear_irq_req: false,
                sound: &mut self.sound,
                inputs: self.inputs,
            };

            let mut ran = 0u32;
            while ran < step_cycles {
                ran = ran.saturating_add(self.cpu.step(&mut bus));
                if bus.clear_irq_req {
                    bus.clear_irq_req = false;
                    self.cpu.set_irq(false);
                }
            }
            cycles_done = cycles_done.saturating_add(ran);

            let target_samples = ((usize::try_from(line + 1).unwrap_or(1) * total_samples)
                / (vtotal as usize))
                .min(total_samples);
            let sample_slice = target_samples.saturating_sub(samples_done);
            samples_done = target_samples;
            if sample_slice > 0 {
                self.sound.step_slice(sample_slice, render_audio);
            }
        }

        self.sound.finish_frame(&mut self.mixer, render_audio);
        if render_audio {
            let _ = self.mixer.finish_frame(false);
        }
        if render_video {
            self.render_frame();
        }
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.spriteram.fill(0);
        self.scroll.fill(0);
        self.videoram.fill(0);
        self.colorram.fill(0);
        self.work_ram.fill(0);
        self.flip_screen = false;
        self.irq_mask = false;
        self.audio_frac = 0.0;
        self.frame_count = 0;
        self.sound.reset();
        self.mixer.reset();

        let mut bus = HypersptBus {
            main_rom: &self.main_rom,
            spriteram: &mut self.spriteram,
            scroll: &mut self.scroll,
            videoram: &mut self.videoram,
            colorram: &mut self.colorram,
            work_ram: &mut self.work_ram,
            nvram: &mut self.nvram,
            flip_screen: &mut self.flip_screen,
            irq_mask: &mut self.irq_mask,
            clear_irq_req: false,
            sound: &mut self.sound,
            inputs: self.inputs,
        };
        self.cpu.set_irq(false);
        self.cpu.set_nmi(false);
        self.cpu.reset(&mut bus);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        90
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"HYPS", 3, |io, ver| {
            self.cpu.state(io);
            self.sound.state(io);
            self.spriteram.state(io);
            self.scroll.state(io);
            self.videoram.state(io);
            self.colorram.state(io);
            self.work_ram.state(io);
            self.nvram.state(io);
            self.flip_screen.state(io);
            self.irq_mask.state(io);
            self.mixer.state(io);
            self.audio_frac.state(io);
            self.frame_count.state(io);
            if ver == 2 {
                // Version 2 kept a Low/High gear for each player, which the layout no longer has.
                let mut gears = [LowHigh::default(); 2];
                gears.state(io);
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(self.nvram.len());
        self.nvram[..n].copy_from_slice(&data[..n]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

fn create_hyperspt_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(HypersptBoard::new(rom_set, config)?))
}

// ===========================================================================
// Driver 3: Yie Ar Kung-Fu (GX407, 2 sets: yiear, yiear2)
// ===========================================================================

/// Konami Yie Ar Kung-Fu (GX407) arcade board driver (`yiear.cpp`).
pub struct YiearBoard {
    desc: &'static RomSetDesc,
    main_rom: Vec<u8>,
    vlm_rom: Vec<u8>,
    cpu: M6809Cpu,
    sn: Sn76489Stream,
    sn_latch: u8,
    vlm: Vlm5030,
    vlm_buf: Vec<i16>,

    ram_5000: [u8; 0x400], // $5000..$53FF (spriteram0 at $00..$2F)
    ram_5400: [u8; 0x400], // $5400..$57FF (spriteram1 at $00..$2F)
    videoram: [u8; 0x800], // $5800..$5FFF

    flip_screen: bool,
    nmi_enable: bool,
    irq_enable: bool,

    tiles: Vec<u8>,
    tile_count: usize,
    sprites: Vec<u8>,
    sprite_count: usize,
    palette: Palette,

    fb: Framebuffer,
    mixer: AudioMixer,
    audio_frac: f64,
    frame_count: u64,
    config: DriverConfig,
    inputs: YiearInputs,
}

#[derive(Clone, Copy, Debug, Default)]
struct YiearInputs {
    system: u8,
    p1: u8,
    p2: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

struct YiearBus<'a> {
    main_rom: &'a [u8],
    vlm_rom: &'a [u8],
    sn: &'a mut Sn76489Stream,
    sn_latch: &'a mut u8,
    sn_offset_clocks: u64,
    vlm: &'a mut Vlm5030,
    ram_5000: &'a mut [u8; 0x400],
    ram_5400: &'a mut [u8; 0x400],
    videoram: &'a mut [u8; 0x800],
    flip_screen: &'a mut bool,
    nmi_enable: &'a mut bool,
    irq_enable: &'a mut bool,
    clear_nmi_req: bool,
    clear_irq_req: bool,
    inputs: YiearInputs,
}

impl M6809Bus for YiearBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000 => u8::from(self.vlm.bsy()),
            0x4C00 => self.inputs.dsw2,
            0x4D00 => self.inputs.dsw3,
            0x4E00 => self.inputs.system,
            0x4E01 => self.inputs.p1,
            0x4E02 => self.inputs.p2,
            0x4E03 => self.inputs.dsw1,
            0x5000..=0x53FF => self.ram_5000[usize::from(addr - 0x5000)],
            0x5400..=0x57FF => self.ram_5400[usize::from(addr - 0x5400)],
            0x5800..=0x5FFF => self.videoram[usize::from(addr - 0x5800)],
            0x8000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x4000 => {
                *self.flip_screen = (val & 0x01) != 0;
                let next_nmi = (val & 0x02) != 0;
                if *self.nmi_enable && !next_nmi {
                    self.clear_nmi_req = true;
                }
                *self.nmi_enable = next_nmi;
                let next_irq = (val & 0x04) != 0;
                if *self.irq_enable && !next_irq {
                    self.clear_irq_req = true;
                }
                *self.irq_enable = next_irq;
            }
            0x4800 => *self.sn_latch = val,
            0x4900 => self.sn.write(*self.sn_latch, self.sn_offset_clocks),
            0x4A00 => {
                self.vlm.set_rst((val & 0x04) != 0);
                self.vlm.set_st((val & 0x02) != 0, self.vlm_rom);
            }
            0x4B00 => self.vlm.write_data(val),
            0x5000..=0x53FF => self.ram_5000[usize::from(addr - 0x5000)] = val,
            0x5400..=0x57FF => self.ram_5400[usize::from(addr - 0x5400)] = val,
            0x5800..=0x5FFF => self.videoram[usize::from(addr - 0x5800)] = val,
            _ => {}
        }
    }
}

impl YiearBoard {
    /// Instantiates a Yie Ar Kung-Fu (GX407) arcade board from `rom_set`.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = load_region_padded(rom_set, "maincpu", 0x10000);
        let tile_rom = load_region_padded(rom_set, "tiles", 0x4000);
        let sprite_rom = load_region_padded(rom_set, "sprites", 0x10000);
        let proms = load_region_padded(rom_set, "proms", 0x20);
        let vlm_raw = load_region_padded(rom_set, "vlm", 0x2000);
        let vlm_rom = mirror_vlm_rom_64k(&vlm_raw);

        // Yie Ar Kung-Fu uses planeoffset `{ 4, 0, RGN_FRAC(1,2)+4, RGN_FRAC(1,2)+0 }`.
        let tiles = decode_tiles_8x8_4bpp_split(&tile_rom, tile_rom.len() / 2, true);
        let tile_count = tiles.len() / 64;
        let sprites = decode_sprites_16x16_4bpp_split(&sprite_rom, sprite_rom.len() / 2, true);
        let sprite_count = sprites.len() / 256;
        let palette = decode_konami_rgb332_prom(&proms[..0x20]);

        let mut board = Self {
            desc: rom_set.desc,
            main_rom,
            vlm_rom,
            cpu: M6809Cpu::new(),
            sn: Sn76489Stream::new(MASTER_XTAL_HZ / 12),
            sn_latch: 0,
            vlm: Vlm5030::new(VLM_CLOCK_HZ),
            vlm_buf: Vec::with_capacity(1024),
            ram_5000: [0; 0x400],
            ram_5400: [0; 0x400],
            videoram: [0; 0x800],
            flip_screen: false,
            nmi_enable: false,
            irq_enable: false,
            tiles,
            tile_count,
            sprites,
            sprite_count,
            palette,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_frac: 0.0,
            frame_count: 0,
            config: *config,
            inputs: YiearInputs {
                system: 0xFF,
                p1: 0xFF,
                p2: 0xFF,
                dsw1: 0xFF,
                dsw2: 0x5B,
                dsw3: 0xFF,
            },
        };
        board.reset();
        Ok(board)
    }

    fn build_inputs(&self, input: &FrameInput) -> YiearInputs {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut system = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            system &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            system &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            system &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            system &= !0x08;
        }
        if p2.has(ArcadePad::START) {
            system &= !0x10;
        }
        let in1 = konami_stick_byte(p1, input.axes[0], true);
        let in2 = konami_stick_byte(p2, input.axes[1], true);
        let dsw1 = if self.config.free_play { 0x00 } else { 0xFF };
        let mut dsw2 = 0x5Bu8; // Lives=1, Upright, Bonus 30k/80k, Normal, Demo=On
        dsw2 = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => (dsw2 & !0x30) | 0x30,
            Difficulty::Normal => (dsw2 & !0x30) | 0x10,
            Difficulty::Hard => (dsw2 & !0x30) | 0x20,
            Difficulty::Hardest => dsw2 & !0x30,
            Difficulty::Default => dsw2,
        };
        let mut dsw3 = 0xFFu8;
        if p1.has(ArcadePad::TEST) || input.service_active {
            dsw3 &= !0x04;
        }
        YiearInputs { system, p1: in1, p2: in2, dsw1, dsw2, dsw3 }
    }

    fn render_frame(&mut self) {
        let flip = self.flip_screen;
        let rgba = self.fb.rgba_mut();

        // 32x32 4bpp tilemap, palette entries 16..31.
        for fb_y in 0..(SCREEN_H as usize) {
            let hw_y = if flip {
                255 - (fb_y + VIS_Y_OFFSET as usize)
            } else {
                fb_y + VIS_Y_OFFSET as usize
            };
            let ty = hw_y >> 3;
            let row_off = fb_y * (SCREEN_W as usize) * 4;

            for sx in 0..(SCREEN_W as usize) {
                let hw_x = if flip { 255 - sx } else { sx };
                let tx = hw_x >> 3;
                let offs = ((ty << 5) | tx) * 2;
                let attr = self.videoram[offs];
                let code = usize::from(self.videoram[offs + 1]) | (usize::from(attr & 0x10) << 4);
                let mut px = hw_x & 7;
                let mut py = hw_y & 7;
                if (attr & 0x80) != 0 {
                    px = 7 - px;
                }
                if (attr & 0x40) != 0 {
                    py = 7 - py;
                }
                let pix = if self.tile_count > 0 {
                    usize::from(self.tiles[(code % self.tile_count) * 64 + py * 8 + px])
                } else {
                    0
                };
                let c = self.palette.get(16 + pix);
                let dst = row_off + sx * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }

        // 24 16x16 sprites (`spriteram0` at $5000..$502F, `spriteram1` at $5400..$542F), palette 0..15.
        if self.sprite_count == 0 {
            return;
        }
        let mut offs = 0x2Ei32;
        while offs >= 0 {
            let o = offs as usize;
            let attr = self.ram_5000[o];
            let code = (usize::from(self.ram_5400[o + 1]) + 256 * usize::from(attr & 0x01))
                % self.sprite_count;
            let flipx = (attr & 0x40) == 0;
            let mut flipy = (attr & 0x80) != 0;
            let sx = i32::from(self.ram_5400[o]);
            let mut sy = 240 - i32::from(self.ram_5000[o + 1]);
            if flip {
                sy = 240 - sy;
                flipy = !flipy;
            }
            if o < 0x26 {
                sy += 1;
            }

            let sprite_base = code * 256;
            for py in 0..16i32 {
                let dst_y = sy + py - VIS_Y_OFFSET;
                if !(0..(SCREEN_H as i32)).contains(&dst_y) {
                    continue;
                }
                let src_y = if flipy { 15 - py } else { py } as usize;
                let row_off = (dst_y as usize) * (SCREEN_W as usize) * 4;
                for px in 0..16i32 {
                    let dst_x = sx + px;
                    if !(0..(SCREEN_W as i32)).contains(&dst_x) {
                        continue;
                    }
                    let src_x = if flipx { 15 - px } else { px } as usize;
                    let pix = usize::from(self.sprites[sprite_base + src_y * 16 + src_x]);
                    if pix == 0 {
                        continue;
                    }
                    let c = self.palette.get(pix);
                    let dst = row_off + (dst_x as usize) * 4;
                    rgba[dst..dst + 4].copy_from_slice(&c);
                }
            }
            offs -= 2;
        }
    }
}

impl ArcadeDriver for YiearBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX407 Yie Ar Kung-Fu (MC6809E @ 1.54 MHz, SN76489A + VLM5030, 256x224)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.inputs = self.build_inputs(input);
        let total_samples = samples_for_frame(self.desc.screen.refresh_hz, &mut self.audio_frac);
        if render_audio {
            self.mixer.begin_frame(total_samples);
        }
        self.vlm_buf.clear();

        let base_cycles = 25_344u32; // 264 * 96 exact @ 1.536 MHz / 60.606 Hz
        let frame_budget = scale_cycles(base_cycles, self.config.cpu_speed_percent);
        let vtotal = 264u32;
        let mut cycles_done = 0u32;
        let mut samples_done = 0usize;

        for line in 0..vtotal {
            if (line & 0x1F) == 0x10 && self.nmi_enable {
                self.cpu.set_nmi(true);
            }
            if line == 240 && self.irq_enable {
                self.cpu.set_irq(true);
            }

            let target_cycles =
                ((u64::from(line + 1) * u64::from(frame_budget)) / u64::from(vtotal)) as u32;
            let step_cycles = target_cycles.saturating_sub(cycles_done);
            let sn_off =
                (u64::from(cycles_done) * u64::from(base_cycles)) / u64::from(frame_budget.max(1));

            let mut bus = YiearBus {
                main_rom: &self.main_rom,
                vlm_rom: &self.vlm_rom,
                sn: &mut self.sn,
                sn_latch: &mut self.sn_latch,
                sn_offset_clocks: sn_off,
                vlm: &mut self.vlm,
                ram_5000: &mut self.ram_5000,
                ram_5400: &mut self.ram_5400,
                videoram: &mut self.videoram,
                flip_screen: &mut self.flip_screen,
                nmi_enable: &mut self.nmi_enable,
                irq_enable: &mut self.irq_enable,
                clear_nmi_req: false,
                clear_irq_req: false,
                inputs: self.inputs,
            };

            let mut ran = 0u32;
            while ran < step_cycles {
                ran = ran.saturating_add(self.cpu.step(&mut bus));
                if bus.clear_nmi_req {
                    bus.clear_nmi_req = false;
                    self.cpu.set_nmi(false);
                }
                if bus.clear_irq_req {
                    bus.clear_irq_req = false;
                    self.cpu.set_irq(false);
                }
            }
            cycles_done = cycles_done.saturating_add(ran);

            let target_samples = ((usize::try_from(line + 1).unwrap_or(1) * total_samples)
                / (vtotal as usize))
                .min(total_samples);
            let sample_slice = target_samples.saturating_sub(samples_done);
            samples_done = target_samples;
            for _ in 0..sample_slice {
                let s = self.vlm.step_output_sample(&self.vlm_rom, DEFAULT_SAMPLE_RATE);
                if render_audio {
                    self.vlm_buf.push(s);
                }
            }
        }

        self.sn.finish_frame_exact(
            u64::from(base_cycles),
            &mut self.mixer,
            route(1.0, SN76489),
            render_audio,
        );
        if render_audio {
            self.mixer.mix_mono(&self.vlm_buf, route(1.0, VLM5030));
            let _ = self.mixer.finish_frame(false);
        }
        if render_video {
            self.render_frame();
        }
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.ram_5000.fill(0);
        self.ram_5400.fill(0);
        self.videoram.fill(0);
        self.flip_screen = false;
        self.nmi_enable = false;
        self.irq_enable = false;
        self.sn.reset();
        self.sn_latch = 0;
        self.vlm.reset();
        self.vlm_buf.clear();
        self.mixer.reset();
        self.audio_frac = 0.0;
        self.frame_count = 0;

        let mut bus = YiearBus {
            main_rom: &self.main_rom,
            vlm_rom: &self.vlm_rom,
            sn: &mut self.sn,
            sn_latch: &mut self.sn_latch,
            sn_offset_clocks: 0,
            vlm: &mut self.vlm,
            ram_5000: &mut self.ram_5000,
            ram_5400: &mut self.ram_5400,
            videoram: &mut self.videoram,
            flip_screen: &mut self.flip_screen,
            nmi_enable: &mut self.nmi_enable,
            irq_enable: &mut self.irq_enable,
            clear_nmi_req: false,
            clear_irq_req: false,
            inputs: self.inputs,
        };
        self.cpu.set_irq(false);
        self.cpu.set_nmi(false);
        self.cpu.reset(&mut bus);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        75
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"YIEA", 1, |io, _| {
            self.cpu.state(io);
            self.sn.state(io);
            self.sn_latch.state(io);
            self.vlm.state(io);
            self.ram_5000.state(io);
            self.ram_5400.state(io);
            self.videoram.state(io);
            self.flip_screen.state(io);
            self.nmi_enable.state(io);
            self.irq_enable.state(io);
            self.mixer.state(io);
            self.audio_frac.state(io);
            self.frame_count.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram_5000)
    }
}

fn create_yiear_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(YiearBoard::new(rom_set, config)?))
}

// ===========================================================================
// Driver 4: Ping-Pong / Merlin's Money Maze / Cash Quiz (GX555, 3 sets)
// ===========================================================================

/// Hardware sub-variant for `pingpong` ROM sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PingpongVariant {
    /// Konami's Ping-Pong (`pingpong`).
    Pingpong,
    /// Zilec-Zenitone Merlin's Money Maze (`merlinmm`).
    Merlinmm,
    /// Zilec-Zenitone Cash Quiz (`cashquiz`).
    Cashquiz,
}

impl PingpongVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "merlinmm" => Self::Merlinmm,
            "cashquiz" => Self::Cashquiz,
            _ => Self::Pingpong,
        }
    }
}

/// Konami's Ping-Pong (GX555) and Zilec-Zenitone quiz board driver (`pingpong.cpp`).
pub struct PingpongBoard {
    desc: &'static RomSetDesc,
    variant: PingpongVariant,
    main_rom: Vec<u8>,
    questions_rom: Vec<u8>,
    question_banks: [usize; 8],
    question_addr_high: usize,

    z80: Z80Cpu,
    sn: Sn76489Stream,
    sn_base_clocks_per_frame: u64,

    nvram: [u8; 0x400],    // merlinmm $5000..$53FF
    ram_5400: [u8; 0x400], // merlinmm $5400..$57FF
    colorram: [u8; 0x400], // $8000..$83FF
    videoram: [u8; 0x400], // $8400..$87FF
    work_ram: [u8; 0x800], // $9000..$97FF (spriteram at $9003..$9052)

    int_enable: u8,
    irq_pending: bool,

    tiles: Vec<u8>,
    tile_count: usize,
    sprites: Vec<u8>,
    sprite_count: usize,
    palette: Palette,
    char_lut: [u8; 256],
    sprite_lut: [u8; 256],

    fb: Framebuffer,
    mixer: AudioMixer,
    audio_frac: f64,
    frame_count: u64,
    config: DriverConfig,
    inputs: PingpongInputs,
}

#[derive(Clone, Copy, Debug, Default)]
struct PingpongInputs {
    in0: u8,
    in1: u8,
    in2: u8,
    in3: u8,
    in4: u8,
}

struct PingpongBus<'a> {
    variant: PingpongVariant,
    main_rom: &'a [u8],
    questions_rom: &'a [u8],
    question_banks: &'a mut [usize; 8],
    question_addr_high: &'a mut usize,
    nvram: &'a mut [u8; 0x400],
    ram_5400: &'a mut [u8; 0x400],
    colorram: &'a mut [u8; 0x400],
    videoram: &'a mut [u8; 0x400],
    work_ram: &'a mut [u8; 0x800],
    int_enable: &'a mut u8,
    irq_pending: &'a mut bool,
    sn: &'a mut Sn76489Stream,
    frame_start_cycle: u64,
    frame_cpu_budget: u64,
    sn_base_clocks: u64,
    inputs: PingpongInputs,
}

impl Z80Bus for PingpongBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match self.variant {
            PingpongVariant::Pingpong => match address {
                0x0000..=0x7FFF => self.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0x8000..=0x83FF => self.colorram[usize::from(address - 0x8000)],
                0x8400..=0x87FF => self.videoram[usize::from(address - 0x8400)],
                0x9000..=0x97FF => self.work_ram[usize::from(address - 0x9000)],
                0xA800 => self.inputs.in0,
                0xA880 => self.inputs.in1,
                0xA900 => self.inputs.in2,
                0xA980 => self.inputs.in3,
                _ => 0xFF,
            },
            PingpongVariant::Merlinmm => match address {
                0x0000..=0x3FFF => self.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0x5000..=0x53FF => self.nvram[usize::from(address - 0x5000)],
                0x5400..=0x57FF => self.ram_5400[usize::from(address - 0x5400)],
                0x7000 => self.inputs.in4,
                0x8000..=0x83FF => self.colorram[usize::from(address - 0x8000)],
                0x8400..=0x87FF => self.videoram[usize::from(address - 0x8400)],
                0x9000..=0x97FF => self.work_ram[usize::from(address - 0x9000)],
                0xA000 => self.inputs.in0,
                0xA080 => self.inputs.in1,
                0xA100 => self.inputs.in2,
                0xA180 => self.inputs.in3,
                _ => 0xFF,
            },
            PingpongVariant::Cashquiz => match address {
                0x0000..=0x3FFF => self.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0x5000..=0x57FF => {
                    let slot = usize::from((address - 0x5000) >> 8);
                    let off = usize::from(address & 0xFF);
                    let addr_q = self.question_banks[slot] * 0x100 + off;
                    if self.questions_rom.is_empty() {
                        0xFF
                    } else {
                        self.questions_rom[addr_q % self.questions_rom.len()]
                    }
                }
                0x7000 => self.inputs.in4,
                0x8000..=0x83FF => self.colorram[usize::from(address - 0x8000)],
                0x8400..=0x87FF => self.videoram[usize::from(address - 0x8400)],
                0x9000..=0x97FF => self.work_ram[usize::from(address - 0x9000)],
                0xA000 => self.inputs.in0,
                0xA080 => self.inputs.in1,
                0xA100 => self.inputs.in2,
                0xA180 => self.inputs.in3,
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x4000 if self.variant == PingpongVariant::Cashquiz => {
                if value != 0xFF {
                    let inv = !value;
                    for i in 0..8 {
                        if inv == (1u8 << i) {
                            *self.question_addr_high = i;
                            break;
                        }
                    }
                }
            }
            0x4001 if self.variant == PingpongVariant::Cashquiz => {
                if (0x60..=0xDF).contains(&value) {
                    let bank_entry = (*self.question_addr_high << 7) | usize::from(value - 0x60);
                    self.question_banks[usize::from(value & 7)] = bank_entry;
                }
            }
            0x5000..=0x53FF if self.variant == PingpongVariant::Merlinmm => {
                self.nvram[usize::from(address - 0x5000)] = value;
            }
            0x5400..=0x57FF if self.variant == PingpongVariant::Merlinmm => {
                self.ram_5400[usize::from(address - 0x5400)] = value;
            }
            0x8000..=0x83FF => self.colorram[usize::from(address - 0x8000)] = value,
            0x8400..=0x87FF => self.videoram[usize::from(address - 0x8400)] = value,
            0x9000..=0x97FF => self.work_ram[usize::from(address - 0x9000)] = value,
            0xA000 => *self.int_enable = value & 0x0C,
            0xA400 => {
                let elapsed = at.saturating_sub(self.frame_start_cycle);
                let sn_off = (elapsed * self.sn_base_clocks) / self.frame_cpu_budget.max(1);
                self.sn.write(value, sn_off.min(self.sn_base_clocks.saturating_sub(1)));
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
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

impl PingpongBoard {
    /// Instantiates a Ping-Pong / Merlin's Money Maze / Cash Quiz board from `rom_set`.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = PingpongVariant::from_shortname(rom_set.desc.shortname);
        let mut main_rom = load_region_padded(rom_set, "maincpu", 0x8000);
        let mut questions_rom = Vec::new();

        if matches!(variant, PingpongVariant::Merlinmm | PingpongVariant::Cashquiz) {
            for b in &mut main_rom[..0x4000] {
                *b = b.reverse_bits();
            }
        }
        if variant == PingpongVariant::Cashquiz {
            questions_rom = load_region_padded(rom_set, "questions", 0x40000);
            rearrange_quiz_question_roms(&mut questions_rom);
            for b in &mut questions_rom {
                *b = b.reverse_bits();
            }
        }

        let mut tile_rom = load_region_padded(rom_set, "tiles", 0x2000);
        if variant == PingpongVariant::Cashquiz && tile_rom.len() >= 0x4000 {
            tile_rom = tile_rom[0x2000..0x4000].to_vec();
        }
        let sprite_rom = load_region_padded(rom_set, "sprites", 0x2000);

        let tiles = decode_tiles_8x8_2bpp_pingpong(&tile_rom);
        let tile_count = tiles.len() / 64;
        let sprites = decode_sprites_16x16_2bpp_pingpong(&sprite_rom);
        let sprite_count = sprites.len() / 256;

        let proms = load_region_padded(rom_set, "proms", 0x220);
        let palette = decode_konami_rgb332_prom(&proms[..0x20]);
        let mut char_lut = [0u8; 256];
        let mut sprite_lut = [0u8; 256];
        for i in 0..256 {
            char_lut[i] = (proms[0x20 + i] & 0x0F) | 0x10;
            // `bitswap<8>(prom[0x120 + i], 7,6,5,4,0,1,2,3)`
            let v = proms[0x120 + i];
            let low_rev = ((v & 1) << 3) | ((v & 2) << 1) | ((v & 4) >> 1) | ((v & 8) >> 3);
            sprite_lut[i] = ((v & 0xF0) | low_rev) & 0x1F;
        }

        let (sn_clk, sn_base_clocks_per_frame) = match variant {
            PingpongVariant::Pingpong => (MASTER_XTAL_HZ / 6, 51_200u64),
            PingpongVariant::Merlinmm | PingpongVariant::Cashquiz => {
                (MASTER_XTAL_HZ / 8, 38_400u64)
            }
        };

        let mut board = Self {
            desc: rom_set.desc,
            variant,
            main_rom,
            questions_rom,
            question_banks: [0, 1, 2, 3, 4, 5, 6, 7],
            question_addr_high: 0,
            z80: crate::z80::power_on(),
            sn: Sn76489Stream::new(sn_clk),
            sn_base_clocks_per_frame,
            nvram: [0; 0x400],
            ram_5400: [0; 0x400],
            colorram: [0; 0x400],
            videoram: [0; 0x400],
            work_ram: [0; 0x800],
            int_enable: 0,
            irq_pending: false,
            tiles,
            tile_count,
            sprites,
            sprite_count,
            palette,
            char_lut,
            sprite_lut,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_frac: 0.0,
            frame_count: 0,
            config: *config,
            inputs: PingpongInputs { in0: 0xFF, in1: 0xFF, in2: 0xFF, in3: 0xFA, in4: 0xFF },
        };
        board.reset();
        Ok(board)
    }

    fn build_inputs(&self, input: &FrameInput) -> PingpongInputs {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let p3 = input.pads[2];
        let p4 = input.pads[3];

        match self.variant {
            PingpongVariant::Pingpong => {
                let mut sys = 0xFFu8;
                if p1.has(ArcadePad::TEST) || input.service_active {
                    sys &= !0x04;
                }
                if p2.has(ArcadePad::START) {
                    sys &= !0x08;
                }
                if p1.has(ArcadePad::START) {
                    sys &= !0x10;
                }
                if p1.has(ArcadePad::SERVICE) {
                    sys &= !0x20;
                }
                if p2.has(ArcadePad::COIN) {
                    sys &= !0x40;
                }
                if p1.has(ArcadePad::COIN) {
                    sys &= !0x80;
                }

                let mut inp = 0xFFu8;
                if p2.has(ArcadePad::BTN1) || p2.has(ArcadePad::LEFT) {
                    inp &= !0x01;
                }
                if p2.has(ArcadePad::BTN2) || p2.has(ArcadePad::RIGHT) {
                    inp &= !0x02;
                }
                if p2.has(ArcadePad::BTN3) || p2.has(ArcadePad::UP) {
                    inp &= !0x04;
                }
                if p2.has(ArcadePad::BTN4) || p2.has(ArcadePad::DOWN) {
                    inp &= !0x08;
                }
                if p1.has(ArcadePad::BTN1) || p1.has(ArcadePad::LEFT) {
                    inp &= !0x10;
                }
                if p1.has(ArcadePad::BTN2) || p1.has(ArcadePad::RIGHT) {
                    inp &= !0x20;
                }
                if p1.has(ArcadePad::BTN3) || p1.has(ArcadePad::UP) {
                    inp &= !0x40;
                }
                if p1.has(ArcadePad::BTN4) || p1.has(ArcadePad::DOWN) {
                    inp &= !0x80;
                }

                let dsw1 = if self.config.free_play { 0x00 } else { 0xFF };
                let mut dsw2 = 0xFAu8; // Demo=On, Normal
                dsw2 = match self.config.difficulty {
                    Difficulty::Easiest | Difficulty::Easy => (dsw2 & !0x06) | 0x06,
                    Difficulty::Normal => (dsw2 & !0x06) | 0x02,
                    Difficulty::Hard => (dsw2 & !0x06) | 0x04,
                    Difficulty::Hardest => dsw2 & !0x06,
                    Difficulty::Default => dsw2,
                };
                PingpongInputs { in0: sys, in1: inp, in2: dsw1, in3: dsw2, in4: 0xFF }
            }
            PingpongVariant::Merlinmm => {
                let mut in1 = 0xFFu8;
                if p1.has(ArcadePad::DOWN) {
                    in1 &= !0x08;
                }
                if p1.has(ArcadePad::START) {
                    in1 &= !0x10;
                }
                if p1.has(ArcadePad::UP) {
                    in1 &= !0x20;
                }
                if p1.has(ArcadePad::RIGHT) {
                    in1 &= !0x40;
                }
                if p1.has(ArcadePad::LEFT) {
                    in1 &= !0x80;
                }
                let mut in2 = 0x0Fu8; // Enable all coin acceptors (bits 4..7 active low)
                if p1.has(ArcadePad::TEST) || input.service_active {
                    in2 &= !0x01;
                }
                let mut in4 = 0xFFu8;
                if p1.has(ArcadePad::COIN) {
                    in4 &= !0x10;
                }
                if p2.has(ArcadePad::COIN) {
                    in4 &= !0x20;
                }
                if p3.has(ArcadePad::COIN) {
                    in4 &= !0x40;
                }
                if p4.has(ArcadePad::COIN) {
                    in4 &= !0x80;
                }
                PingpongInputs { in0: 0xFF, in1, in2, in3: 0xFF, in4 }
            }
            PingpongVariant::Cashquiz => {
                let mut in0 = 0xFFu8;
                if p2.has(ArcadePad::START) {
                    in0 &= !0x08;
                }
                if p1.has(ArcadePad::START) {
                    in0 &= !0x10;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 &= !0x80;
                }
                let mut in1 = 0xFFu8;
                if p1.has(ArcadePad::BTN5) {
                    in1 &= !0x01;
                }
                if p1.has(ArcadePad::BTN2) {
                    in1 &= !0x02;
                }
                if p1.has(ArcadePad::BTN4) {
                    in1 &= !0x08;
                }
                if p1.has(ArcadePad::BTN3) {
                    in1 &= !0x10;
                }
                if p2.has(ArcadePad::BTN1) {
                    in1 &= !0x20;
                }
                if p2.has(ArcadePad::BTN2) {
                    in1 &= !0x40;
                }
                if p2.has(ArcadePad::BTN3) {
                    in1 &= !0x80;
                }
                let mut in4 = 0xFFu8;
                if p1.has(ArcadePad::COIN) {
                    in4 &= !0x10;
                }
                if p2.has(ArcadePad::COIN) {
                    in4 &= !0x20;
                }
                if p3.has(ArcadePad::COIN) {
                    in4 &= !0x40;
                }
                if p4.has(ArcadePad::COIN) {
                    in4 &= !0x80;
                }
                PingpongInputs { in0, in1, in2: 0xFF, in3: 0xFF, in4 }
            }
        }
    }

    fn render_frame(&mut self) {
        let rgba = self.fb.rgba_mut();

        // 32x32 2bpp tilemap.
        for fb_y in 0..(SCREEN_H as usize) {
            let hw_y = fb_y + VIS_Y_OFFSET as usize;
            let ty = hw_y >> 3;
            let row_off = fb_y * (SCREEN_W as usize) * 4;
            for sx in 0..(SCREEN_W as usize) {
                let tx = sx >> 3;
                let tile_idx = (ty << 5) | tx;
                let attr = self.colorram[tile_idx];
                let code = usize::from(self.videoram[tile_idx]) + (usize::from(attr & 0x20) << 3);
                let color = usize::from(attr & 0x1F);
                let mut px = sx & 7;
                let mut py = hw_y & 7;
                if (attr & 0x40) != 0 {
                    px = 7 - px;
                }
                if (attr & 0x80) != 0 {
                    py = 7 - py;
                }
                let pix = if self.tile_count > 0 {
                    usize::from(self.tiles[(code % self.tile_count) * 64 + py * 8 + px])
                } else {
                    0
                };
                let pal_idx = usize::from(self.char_lut[(color << 2) | pix]);
                let c = self.palette.get(pal_idx);
                let dst = row_off + sx * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }

        // 20 16x16 sprites at $9003..$9052, clipped to hw_y in 32..232 (`fb_y` in 16..216).
        if self.sprite_count == 0 {
            return;
        }
        let spriteram = &self.work_ram[0x03..0x53];
        let mut offs = 0x4Ci32;
        while offs >= 0 {
            let o = offs as usize;
            let attr = spriteram[o];
            let sx = i32::from(spriteram[o + 3]);
            let sy = 241 - i32::from(spriteram[o + 1]);
            let flipx = (attr & 0x40) != 0;
            let flipy = (attr & 0x80) != 0;
            let color = usize::from(attr & 0x1F);
            let code = usize::from(spriteram[o + 2] & 0x7F) % self.sprite_count;

            let sprite_base = code * 256;
            for py in 0..16i32 {
                let dst_y = sy + py - VIS_Y_OFFSET;
                // Hardware sprite visible band (`4*8 .. 29*8 - 1` -> `fb_y` in `16..216`).
                if !(16..216).contains(&dst_y) {
                    continue;
                }
                let src_y = if flipy { 15 - py } else { py } as usize;
                let row_off = (dst_y as usize) * (SCREEN_W as usize) * 4;
                for px in 0..16i32 {
                    let dst_x = sx + px;
                    if !(0..(SCREEN_W as i32)).contains(&dst_x) {
                        continue;
                    }
                    let src_x = if flipx { 15 - px } else { px } as usize;
                    let pix = usize::from(self.sprites[sprite_base + src_y * 16 + src_x]);
                    let pal_idx = self.sprite_lut[(color << 2) | pix];
                    if pal_idx == 0 {
                        continue;
                    }
                    let c = self.palette.get(usize::from(pal_idx));
                    let dst = row_off + (dst_x as usize) * 4;
                    rgba[dst..dst + 4].copy_from_slice(&c);
                }
            }
            offs -= 4;
        }
    }
}

impl ArcadeDriver for PingpongBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.variant {
            PingpongVariant::Pingpong => {
                "Konami GX555 Ping-Pong (Z80 @ 3.07 MHz, SN76489A, 256x224)".to_string()
            }
            PingpongVariant::Merlinmm => {
                "Zilec-Zenitone Merlin's Money Maze (Z80 @ 3.07 MHz, SN76489A, 256x224)".to_string()
            }
            PingpongVariant::Cashquiz => {
                "Zilec-Zenitone Cash Quiz (Z80 @ 3.07 MHz, SN76489A, 256x224)".to_string()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.inputs = self.build_inputs(input);
        let total_samples = samples_for_frame(self.desc.screen.refresh_hz, &mut self.audio_frac);
        if render_audio {
            self.mixer.begin_frame(total_samples);
        }

        let frame_budget = u64::from(scale_cycles(51_200, self.config.cpu_speed_percent));
        let frame_start_cycle = self.z80.cycles();
        let vtotal = 262u64;

        for line in 0..vtotal {
            if line == 240 {
                if (self.int_enable & 0x04) != 0 {
                    self.irq_pending = true;
                }
            } else {
                let fire_nmi = match self.variant {
                    PingpongVariant::Pingpong => (line % 32) == 0,
                    PingpongVariant::Merlinmm | PingpongVariant::Cashquiz => line == 0,
                };
                if fire_nmi && (self.int_enable & 0x08) != 0 {
                    self.z80.nmi();
                }
            }

            let target = frame_start_cycle + ((line + 1) * frame_budget) / vtotal;
            let mut bus = PingpongBus {
                variant: self.variant,
                main_rom: &self.main_rom,
                questions_rom: &self.questions_rom,
                question_banks: &mut self.question_banks,
                question_addr_high: &mut self.question_addr_high,
                nvram: &mut self.nvram,
                ram_5400: &mut self.ram_5400,
                colorram: &mut self.colorram,
                videoram: &mut self.videoram,
                work_ram: &mut self.work_ram,
                int_enable: &mut self.int_enable,
                irq_pending: &mut self.irq_pending,
                sn: &mut self.sn,
                frame_start_cycle,
                frame_cpu_budget: frame_budget,
                sn_base_clocks: self.sn_base_clocks_per_frame,
                inputs: self.inputs,
            };
            self.z80.run(&mut bus, target);
        }

        self.sn.finish_frame_exact(
            self.sn_base_clocks_per_frame,
            &mut self.mixer,
            route(1.0, SN76489),
            render_audio,
        );
        if render_audio {
            let _ = self.mixer.finish_frame(false);
        }
        if render_video {
            self.render_frame();
        }
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.ram_5400.fill(0);
        self.colorram.fill(0);
        self.videoram.fill(0);
        self.work_ram.fill(0);
        self.question_banks = [0, 1, 2, 3, 4, 5, 6, 7];
        self.question_addr_high = 0;
        self.int_enable = 0;
        self.irq_pending = false;
        self.z80.reset();
        self.sn.reset();
        self.mixer.reset();
        self.audio_frac = 0.0;
        self.frame_count = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        60
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PING", 1, |io, _| {
            self.z80.state(io);
            self.sn.state(io);
            self.question_banks.state(io);
            self.question_addr_high.state(io);
            self.nvram.state(io);
            self.ram_5400.state(io);
            self.colorram.state(io);
            self.videoram.state(io);
            self.work_ram.state(io);
            self.int_enable.state(io);
            self.irq_pending.state(io);
            self.mixer.state(io);
            self.audio_frac.state(io);
            self.frame_count.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        if self.variant == PingpongVariant::Merlinmm { Some(&self.nvram) } else { None }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if self.variant == PingpongVariant::Merlinmm {
            let n = data.len().min(self.nvram.len());
            self.nvram[..n].copy_from_slice(&data[..n]);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

fn create_pingpong_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(PingpongBoard::new(rom_set, config)?))
}

// ===========================================================================
// Driver 5: Shao-lin's Road / Kicker (GX477, 3 sets: kicker, shaolins, shaolinb)
// ===========================================================================

/// Konami Shao-lin's Road / Kicker (GX477) arcade board driver (`shaolins.cpp`).
pub struct ShaolinsBoard {
    desc: &'static RomSetDesc,
    main_rom: Vec<u8>,
    cpu: M6809Cpu,
    sn1: Sn76489Stream, // 18.432 MHz / 12 = 1.536 MHz
    sn2: Sn76489Stream, // 18.432 MHz / 6  = 3.072 MHz

    spriteram0: [u8; 0x400], // $2800..$2BFF (RAM bank 2)
    spriteram1: [u8; 0x400], // $3000..$33FF (RAM bank 1)
    colorram: [u8; 0x400],   // $3800..$3BFF
    videoram: [u8; 0x400],   // $3C00..$3FFF

    palette_bank: u8,
    scroll: u8,
    nmi_enable: u8,
    flip_screen: bool,
    irq_hold: bool,

    tiles: Vec<u8>,
    tile_count: usize,
    sprites: Vec<u8>,
    sprite_count: usize,
    palette: Palette,
    char_lut: [u8; 256],
    sprite_lut: [u8; 256],

    fb: Framebuffer,
    mixer: AudioMixer,
    audio_frac: f64,
    frame_count: u64,
    config: DriverConfig,
    inputs: ShaolinsInputs,
}

#[derive(Clone, Copy, Debug, Default)]
struct ShaolinsInputs {
    system: u8,
    p1: u8,
    p2: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

struct ShaolinsBus<'a> {
    main_rom: &'a [u8],
    sn1: &'a mut Sn76489Stream,
    sn2: &'a mut Sn76489Stream,
    sn1_offset: u64,
    sn2_offset: u64,
    spriteram0: &'a mut [u8; 0x400],
    spriteram1: &'a mut [u8; 0x400],
    colorram: &'a mut [u8; 0x400],
    videoram: &'a mut [u8; 0x400],
    palette_bank: &'a mut u8,
    scroll: &'a mut u8,
    nmi_enable: &'a mut u8,
    flip_screen: &'a mut bool,
    vpos: u8,
    inputs: ShaolinsInputs,
}

impl M6809Bus for ShaolinsBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0200..=0x02FF => self.vpos,
            0x0500 => self.inputs.dsw2,
            0x0600 => self.inputs.dsw3,
            0x0700 => self.inputs.system,
            0x0701 => self.inputs.p1,
            0x0702 => self.inputs.p2,
            0x0703 => self.inputs.dsw1,
            0x2800..=0x2BFF => self.spriteram0[usize::from(addr - 0x2800)],
            0x3000..=0x33FF => self.spriteram1[usize::from(addr - 0x3000)],
            0x3800..=0x3BFF => self.colorram[usize::from(addr - 0x3800)],
            0x3C00..=0x3FFF => self.videoram[usize::from(addr - 0x3C00)],
            0x4000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000 => {
                *self.nmi_enable = val;
                *self.flip_screen = (val & 0x01) != 0;
            }
            0x0300 => self.sn1.write(val, self.sn1_offset),
            0x0400 => self.sn2.write(val, self.sn2_offset),
            0x1800 => *self.palette_bank = val & 0x07,
            0x2000 => *self.scroll = val,
            0x2800..=0x2BFF => self.spriteram0[usize::from(addr - 0x2800)] = val,
            0x3000..=0x33FF => self.spriteram1[usize::from(addr - 0x3000)] = val,
            0x3800..=0x3BFF => self.colorram[usize::from(addr - 0x3800)] = val,
            0x3C00..=0x3FFF => self.videoram[usize::from(addr - 0x3C00)] = val,
            _ => {}
        }
    }
}

impl ShaolinsBoard {
    /// Instantiates a Shao-lin's Road / Kicker (GX477) arcade board from `rom_set`.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = load_region_padded(rom_set, "maincpu", 0x10000);
        let tile_rom = load_region_padded(rom_set, "tiles", 0x4000);
        let sprite_rom = load_region_padded(rom_set, "sprites", 0x8000);
        let proms = load_region_padded(rom_set, "proms", 0x500);

        // Fixed plane split `0x2000` for tiles (handles both 0x4000 standard and 0x6000 `shaolinb`)
        // and `0x4000` for sprites.
        let tiles = decode_tiles_8x8_4bpp_split(&tile_rom, 0x2000, false);
        let tile_count = tiles.len() / 64;
        let sprites = decode_sprites_16x16_4bpp_split(&sprite_rom, 0x4000, false);
        let sprite_count = sprites.len() / 256;

        let palette = decode_konami_rgb444_3prom(&proms[..0x300], 256);
        let mut char_lut = [0u8; 256];
        let mut sprite_lut = [0u8; 256];
        for i in 0..256 {
            char_lut[i] = proms[0x300 + i] & 0x0F;
            sprite_lut[i] = proms[0x400 + i] & 0x0F;
        }

        let mut board = Self {
            desc: rom_set.desc,
            main_rom,
            cpu: M6809Cpu::new(),
            sn1: Sn76489Stream::new(MASTER_XTAL_HZ / 12),
            sn2: Sn76489Stream::new(MASTER_XTAL_HZ / 6),
            spriteram0: [0; 0x400],
            spriteram1: [0; 0x400],
            colorram: [0; 0x400],
            videoram: [0; 0x400],
            palette_bank: 0,
            scroll: 0,
            nmi_enable: 0,
            flip_screen: false,
            irq_hold: false,
            tiles,
            tile_count,
            sprites,
            sprite_count,
            palette,
            char_lut,
            sprite_lut,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_frac: 0.0,
            frame_count: 0,
            config: *config,
            inputs: ShaolinsInputs {
                system: 0xFF,
                p1: 0xFF,
                p2: 0xFF,
                dsw1: 0xFF,
                dsw2: 0x5A,
                dsw3: 0xFF,
            },
        };
        board.reset();
        Ok(board)
    }

    fn build_inputs(&self, input: &FrameInput) -> ShaolinsInputs {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut system = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            system &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            system &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            system &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            system &= !0x08;
        }
        if p2.has(ArcadePad::START) {
            system &= !0x10;
        }
        let in1 = konami_stick_byte(p1, input.axes[0], false);
        let in2 = konami_stick_byte(p2, input.axes[1], false);
        let dsw1 = if self.config.free_play { 0x00 } else { 0xFF };
        let mut dsw2 = 0x5Au8; // Lives=3, Upright, Bonus 30k/70k, Medium, Demo=On
        dsw2 = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => (dsw2 & !0x60) | 0x60,
            Difficulty::Normal => (dsw2 & !0x60) | 0x40,
            Difficulty::Hard => (dsw2 & !0x60) | 0x20,
            Difficulty::Hardest => dsw2 & !0x60,
            Difficulty::Default => dsw2,
        };
        let mut dsw3 = 0xFFu8;
        if p1.has(ArcadePad::TEST) || input.service_active {
            dsw3 &= !0x04;
        }
        ShaolinsInputs { system, p1: in1, p2: in2, dsw1, dsw2, dsw3 }
    }

    fn render_frame(&mut self) {
        let flip = self.flip_screen;
        let bank_base = usize::from(self.palette_bank) << 5;
        let scroll_y = usize::from(self.scroll.wrapping_add(1));
        let rgba = self.fb.rgba_mut();

        // 32x32 4bpp tilemap with column scroll on columns 4..32 (`shaolins.cpp` lines 261-265).
        for fb_y in 0..(SCREEN_H as usize) {
            let base_y = if flip {
                255 - (fb_y + VIS_Y_OFFSET as usize)
            } else {
                fb_y + VIS_Y_OFFSET as usize
            };
            let row_off = fb_y * (SCREEN_W as usize) * 4;

            for sx in 0..(SCREEN_W as usize) {
                let hw_x = if flip { 255 - sx } else { sx };
                let col = hw_x >> 3;
                let tm_y = if col >= 4 { (base_y + scroll_y) & 255 } else { base_y & 255 };
                let ty = tm_y >> 3;
                let tile_idx = (ty << 5) | col;
                let attr = self.colorram[tile_idx];
                let code = usize::from(self.videoram[tile_idx]) + (usize::from(attr & 0x40) << 2);
                let color = usize::from(attr & 0x0F);
                let px = hw_x & 7;
                let mut py = tm_y & 7;
                if (attr & 0x20) != 0 {
                    py = 7 - py;
                }
                let pix = if self.tile_count > 0 {
                    usize::from(self.tiles[(code % self.tile_count) * 64 + py * 8 + px])
                } else {
                    0
                };
                let pal_idx = bank_base | 0x10 | usize::from(self.char_lut[(color << 4) | pix]);
                let c = self.palette.get(pal_idx);
                let dst = row_off + sx * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }

        // Up to 24 16x16 sprites (`offs = 46..=0` step -2).
        if self.sprite_count == 0 {
            return;
        }
        let mut offs = 46i32;
        while offs >= 0 {
            let o = offs as usize;
            let attr = self.spriteram0[o];
            let code = usize::from(self.spriteram1[o + 1]) % self.sprite_count;
            let color = usize::from(attr & 0x0F);
            let flipx = (attr & 0x40) == 0;
            let flipy = (attr & 0x80) != 0;
            let sx = i32::from(self.spriteram1[o]);
            let mut sy = 241 - i32::from(self.spriteram0[o + 1]);
            if flip {
                sy -= 1;
            }

            let sprite_base = code * 256;
            for py in 0..16i32 {
                let dst_y = sy + py - VIS_Y_OFFSET;
                if !(0..(SCREEN_H as i32)).contains(&dst_y) {
                    continue;
                }
                let src_y = if flipy { 15 - py } else { py } as usize;
                let row_off = (dst_y as usize) * (SCREEN_W as usize) * 4;
                for px in 0..16i32 {
                    let dst_x = sx + px;
                    if !(0..(SCREEN_W as i32)).contains(&dst_x) {
                        continue;
                    }
                    let src_x = if flipx { 15 - px } else { px } as usize;
                    let pix = usize::from(self.sprites[sprite_base + src_y * 16 + src_x]);
                    let lut_val = self.sprite_lut[(color << 4) | pix];
                    if lut_val == 0 {
                        continue;
                    }
                    let c = self.palette.get(bank_base | usize::from(lut_val));
                    let dst = row_off + (dst_x as usize) * 4;
                    rgba[dst..dst + 4].copy_from_slice(&c);
                }
            }
            offs -= 2;
        }
    }
}

impl ArcadeDriver for ShaolinsBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX477 Shao-lin's Road / Kicker (MC6809E @ 1.54 MHz, 2x SN76489A, 256x224)"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.inputs = self.build_inputs(input);
        let total_samples = samples_for_frame(self.desc.screen.refresh_hz, &mut self.audio_frac);
        if render_audio {
            self.mixer.begin_frame(total_samples);
        }

        let base_cycles = 25_344u32;
        let frame_budget = scale_cycles(base_cycles, self.config.cpu_speed_percent);
        let vtotal = 264u32;
        let irq_vec = u16::from_be_bytes([
            self.main_rom.get(0xFFF8).copied().unwrap_or(0),
            self.main_rom.get(0xFFF9).copied().unwrap_or(0),
        ]);
        let mut cycles_done = 0u32;

        for line in 0..vtotal {
            if line == 240 {
                self.irq_hold = true;
                self.cpu.set_irq(true);
            }
            if (line & 0x1F) == 0x10 && (self.nmi_enable & 0x02) != 0 {
                // `pulse_input_line(INPUT_LINE_NMI)`
                self.cpu.set_nmi(false);
                self.cpu.set_nmi(true);
                self.cpu.set_nmi(false);
            }

            let target_cycles =
                ((u64::from(line + 1) * u64::from(frame_budget)) / u64::from(vtotal)) as u32;
            let step_cycles = target_cycles.saturating_sub(cycles_done);
            let sn1_off =
                (u64::from(cycles_done) * u64::from(base_cycles)) / u64::from(frame_budget.max(1));
            let sn2_off = sn1_off.saturating_mul(2);

            let mut bus = ShaolinsBus {
                main_rom: &self.main_rom,
                sn1: &mut self.sn1,
                sn2: &mut self.sn2,
                sn1_offset: sn1_off,
                sn2_offset: sn2_off,
                spriteram0: &mut self.spriteram0,
                spriteram1: &mut self.spriteram1,
                colorram: &mut self.colorram,
                videoram: &mut self.videoram,
                palette_bank: &mut self.palette_bank,
                scroll: &mut self.scroll,
                nmi_enable: &mut self.nmi_enable,
                flip_screen: &mut self.flip_screen,
                vpos: line as u8,
                inputs: self.inputs,
            };

            let mut ran = 0u32;
            while ran < step_cycles {
                let cc_before = self.cpu.cc;
                ran = ran.saturating_add(self.cpu.step(&mut bus));
                // Emulate `HOLD_LINE` auto-clear once the MC6809 acknowledges IRQ.
                if self.irq_hold
                    && (cc_before & forge_m6809::cc::I) == 0
                    && (self.cpu.cc & forge_m6809::cc::I) != 0
                    && self.cpu.pc == irq_vec
                {
                    self.irq_hold = false;
                    self.cpu.set_irq(false);
                }
            }
            cycles_done = cycles_done.saturating_add(ran);
        }

        self.sn1.finish_frame_exact(
            u64::from(base_cycles),
            &mut self.mixer,
            route(1.0, SN76489),
            render_audio,
        );
        self.sn2.finish_frame_exact(
            u64::from(base_cycles) * 2,
            &mut self.mixer,
            route(1.0, SN76489),
            render_audio,
        );
        if render_audio {
            let _ = self.mixer.finish_frame(false);
        }
        if render_video {
            self.render_frame();
        }
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.spriteram0.fill(0);
        self.spriteram1.fill(0);
        self.colorram.fill(0);
        self.videoram.fill(0);
        self.palette_bank = 0;
        self.scroll = 0;
        self.nmi_enable = 0;
        self.flip_screen = false;
        self.irq_hold = false;
        self.sn1.reset();
        self.sn2.reset();
        self.mixer.reset();
        self.audio_frac = 0.0;
        self.frame_count = 0;

        let mut bus = ShaolinsBus {
            main_rom: &self.main_rom,
            sn1: &mut self.sn1,
            sn2: &mut self.sn2,
            sn1_offset: 0,
            sn2_offset: 0,
            spriteram0: &mut self.spriteram0,
            spriteram1: &mut self.spriteram1,
            colorram: &mut self.colorram,
            videoram: &mut self.videoram,
            palette_bank: &mut self.palette_bank,
            scroll: &mut self.scroll,
            nmi_enable: &mut self.nmi_enable,
            flip_screen: &mut self.flip_screen,
            vpos: 0,
            inputs: self.inputs,
        };
        self.cpu.set_irq(false);
        self.cpu.set_nmi(false);
        self.cpu.reset(&mut bus);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        75
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SHAO", 1, |io, _| {
            self.cpu.state(io);
            self.sn1.state(io);
            self.sn2.state(io);
            self.spriteram0.state(io);
            self.spriteram1.state(io);
            self.colorram.state(io);
            self.videoram.state(io);
            self.palette_bank.state(io);
            self.scroll.state(io);
            self.nmi_enable.state(io);
            self.flip_screen.state(io);
            self.irq_hold.state(io);
            self.mixer.state(io);
            self.audio_frac.state(io);
            self.frame_count.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.spriteram0)
    }
}

fn create_shaolins_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ShaolinsBoard::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sports_gamepad_mapping_combines_buttons_and_dpad() {
        assert_eq!(sports_player_bits(ArcadePad(0)), 0x07);
        assert_eq!(sports_player_bits(ArcadePad(ArcadePad::BTN1)), 0x03);
        assert_eq!(sports_player_bits(ArcadePad(ArcadePad::LEFT)), 0x03);
        assert_eq!(sports_player_bits(ArcadePad(ArcadePad::BTN2)), 0x05);
        assert_eq!(sports_player_bits(ArcadePad(ArcadePad::UP)), 0x05);
        assert_eq!(sports_player_bits(ArcadePad(ArcadePad::BTN3)), 0x06);
        assert_eq!(sports_player_bits(ArcadePad(ArcadePad::RIGHT)), 0x06);
    }

    #[test]
    fn packed_msb_tile_decoder_unpacks_nibbles() {
        let mut rom = vec![0u8; 32];
        rom[0] = 0xA5;
        rom[1] = 0x3C;
        let dec = decode_tiles_8x8_4bpp_packed_msb(&rom);
        assert_eq!(dec[0], 0x0A);
        assert_eq!(dec[1], 0x05);
        assert_eq!(dec[2], 0x03);
        assert_eq!(dec[3], 0x0C);
    }

    #[test]
    fn split_tile_decoder_respects_half_order() {
        let mut rom = vec![0u8; 32]; // 1 tile, half = 16
        rom[0] = 0x80; // x=0 bit 0 (planeoffset +0) in first half
        rom[16] = 0x08; // x=0 bit 3 (planeoffset +4) in second half
        let normal = decode_tiles_8x8_4bpp_split(&rom, 16, false);
        assert_eq!(normal[0], 0x09); // bit3 (from second half +4) | bit0 (from first half +0)
        let swapped = decode_tiles_8x8_4bpp_split(&rom, 16, true);
        assert_eq!(swapped[0], 0x06); // bit2 (from first half +0) | bit1 (from second half +4)
    }

    #[test]
    fn pingpong_2bpp_tile_decoder_reverses_x_within_nibble() {
        let mut rom = vec![0u8; 16];
        // x=0 uses bit 0 (bit1) and bit 4 (bit0)
        rom[0] = 0x11;
        let dec = decode_tiles_8x8_2bpp_pingpong(&rom);
        assert_eq!(dec[0], 3);
        assert_eq!(dec[1], 0);
    }

    #[test]
    fn vlm_mirror_maps_8k_rom_across_64k_space() {
        let mut raw = vec![0u8; 0x2000];
        raw[0x123] = 0xAB;
        let mirrored = mirror_vlm_rom_64k(&raw);
        assert_eq!(mirrored.len(), 0x10000);
        assert_eq!(mirrored[0x123], 0xAB);
        assert_eq!(mirrored[0x2123], 0xAB);
        assert_eq!(mirrored[0xE123], 0xAB);
        assert!(mirror_vlm_rom_64k(&[0u8; 0x2000]).is_empty());
    }

    #[test]
    fn drivers_table_exports_all_five_families() {
        let ids: Vec<&str> = DRIVERS.iter().map(|d| d.driver_id).collect();
        assert_eq!(ids, vec!["trackfld", "hyperspt", "yiear", "pingpong", "shaolins"]);
    }
}
