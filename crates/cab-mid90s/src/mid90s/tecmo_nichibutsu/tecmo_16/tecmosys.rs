//! Tecmo System (`tecmosys.cpp`, `tecmosys_m.cpp`, `tecmosys_v.cpp`) arcade board driver:
//! *Deroon DeroDero* (`deroon`, `deroona`, `deroon2`) and
//! *Toukidenshou - Angel Eyes* (`tkdensho`, `tkdenshoa`).
//!
//! Hardware: M68000 (16 MHz) + Z80 (8 MHz, banked) + YMF262 OPL3 (14.318 MHz) +
//! YMZ280B (16.9344 MHz) + OKIM6295 (2 MHz, dual banked) + 93C46 16-bit EEPROM +
//! 4 tilemaps + zoomed 8bpp sprites + bit-15 alpha blend + MCU protection simulation.
//!
//! Derived from audited MAME `mame0289` (`src/mame/tecmo/tecmosys.cpp`,
//! `tecmosys_m.cpp`, `tecmosys_v.cpp`, BSD-3-Clause).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, YMF262, YMZ280B, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_opl::{OPL3_CLOCKS_PER_SAMPLE, Opl};
use forge_state::{StateIo, Stateful};
use forge_ymz280b::{CLOCKS_PER_SAMPLE as YMZ_CLOCKS_PER_SAMPLE, Ymz280b};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::cps1::eeprom::Eeprom93c46;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

use super::video::{
    DecodedTiles, decode_8x8_packed_msb, decode_16x16_row_2x2_packed_msb, xgrb555_to_rgba,
};

/// Registered driver ID for Tecmo System (`deroon`, `tkdensho`).
pub const DRIVER_ID: &str = "tecmosys";

const SCREEN_W: usize = 320;
const SCREEN_H: usize = 240;
const M68K_CLOCK_HZ: u64 = 16_000_000;
const Z80_CLOCK_HZ: u64 = 8_000_000;
const YMF_CLOCK_HZ: u64 = 14_318_181;
const OKI_CLOCK_HZ: u64 = 2_000_000;
const YMZ_CLOCK_HZ: u64 = 16_934_400;
const SCANLINES_PER_FRAME: u32 = 262;
const VBLANK_SCANLINE: u32 = 240;

const PROT_IDLE: u8 = 0;
const PROT_LOGIN: u8 = 1;
const PROT_SEND_CODE: u8 = 2;
const PROT_SEND_ADRS: u8 = 3;
const PROT_SEND_CHKSUMS: u8 = 4;
const PROT_DONE: u8 = 5;

struct ProtTable {
    passwd: &'static [u8],
    code: &'static [u8],
    ranges: [u8; 17],
    checksums: [u8; 4],
}

const PROT_DEROON: ProtTable = ProtTable {
    passwd: &[b'L', b'U', b'N', b'A', 0],
    code: &[0x02, 0x4E, 0x75, 0x00],
    ranges: [
        0x10, 0x11, 0x12, 0x13, 0x24, 0x25, 0x26, 0x27, 0x38, 0x39, 0x3A, 0x3B, 0x4C, 0x4D, 0x4E,
        0x4F, 0x00,
    ],
    checksums: [0xA6, 0x29, 0x4B, 0x3F],
};

const PROT_TKDENSHO: ProtTable = ProtTable {
    passwd: b"AGEPROTECT START\0",
    code: &[0x06, 0x4E, 0xF9, 0x00, 0x00, 0x22, 0xC4, 0x00],
    ranges: [
        0x10, 0x11, 0x12, 0x13, 0x24, 0x25, 0x26, 0x27, 0x38, 0x39, 0x3A, 0x3B, 0x4C, 0x4D, 0x4E,
        0x4F, 0x00,
    ],
    checksums: [0xBF, 0xFA, 0xDA, 0xDA],
};

const PROT_TKDENSHOA: ProtTable = ProtTable {
    passwd: b"AGEPROTECT START\0",
    code: &[0x06, 0x4E, 0xF9, 0x00, 0x00, 0x22, 0xC4, 0x00],
    ranges: [
        0x10, 0x11, 0x12, 0x13, 0x24, 0x25, 0x26, 0x27, 0x38, 0x39, 0x3A, 0x3B, 0x4C, 0x4D, 0x4E,
        0x4F, 0x00,
    ],
    checksums: [0xBF, 0xFA, 0x21, 0x5D],
};

fn prot_table_for(shortname: &str) -> &'static ProtTable {
    match shortname {
        "tkdensho" => &PROT_TKDENSHO,
        "tkdenshoa" => &PROT_TKDENSHOA,
        _ => &PROT_DEROON,
    }
}

/// Unpacks `tecmosys` sprite ROM (`gfx_sprite`: 4 bytes -> 4 chunky 8bpp pixels).
fn descramble_tecmosys_sprites(raw: &[u8]) -> (Vec<u8>, usize) {
    let mut size = 1usize;
    while size < raw.len() {
        size <<= 1;
    }
    let mut out = vec![0u8; size];
    let chunks = raw.len() / 4;
    for i in 0..chunks {
        let off = i * 4;
        let b0 = raw[off];
        let b1 = raw[off + 1];
        let b2 = raw[off + 2];
        let b3 = raw[off + 3];
        out[off] = (b0 & 0xF0) | (b2 >> 4);
        out[off + 1] = ((b0 & 0x0F) << 4) | (b2 & 0x0F);
        out[off + 2] = (b1 & 0xF0) | (b3 >> 4);
        out[off + 3] = ((b1 & 0x0F) << 4) | (b3 & 0x0F);
    }
    (out, size - 1)
}

struct TecmoSysAudio {
    cpu: Z80Cpu,
    rom: Vec<u8>,
    oki_rom: Vec<u8>,
    oki_window: Vec<u8>,
    ymz_rom: Vec<u8>,
    ram: [u8; 0x1800],
    z80_bank: u8,
    oki_bank: [u8; 2],
    latch: u8,
    sound_pending: bool,
    nmi_enabled: bool,
    nmi_line: bool,
    ymf: Opl,
    oki: Oki6295,
    ymz: Ymz280b,
    last_sync_cycle: u64,
    ymf_accum: u64,
    oki_accum: u64,
    ymz_accum: u64,
    ymf_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    ymz_buf: Vec<i16>,
    render_audio: bool,
    mixer: AudioMixer,
    samples_per_frame_q16: u64,
    sample_frac_q16: u64,
}

impl TecmoSysAudio {
    fn new(rom: Vec<u8>, oki_rom: Vec<u8>, ymz_rom: Vec<u8>, refresh_hz: f64) -> Self {
        let samples_per_frame_q16 =
            ((f64::from(DEFAULT_SAMPLE_RATE) / refresh_hz) * 65536.0).round() as u64;
        let mut s = Self {
            cpu: crate::z80::power_on(),
            rom,
            oki_rom,
            oki_window: vec![0u8; 0x40000],
            ymz_rom,
            ram: [0; 0x1800],
            z80_bank: 0,
            oki_bank: [0, 0],
            latch: 0,
            sound_pending: false,
            nmi_enabled: false,
            nmi_line: false,
            ymf: Opl::ymf262(),
            oki: Oki6295::new(true),
            ymz: Ymz280b::new(),
            last_sync_cycle: 0,
            ymf_accum: 0,
            oki_accum: 0,
            ymz_accum: 0,
            ymf_buf: Vec::with_capacity(2048),
            oki_buf: Vec::with_capacity(512),
            ymz_buf: Vec::with_capacity(2048),
            render_audio: true,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            samples_per_frame_q16,
            sample_frac_q16: 0,
        };
        s.refresh_oki_window();
        s
    }

    fn refresh_oki_window(&mut self) {
        if self.oki_rom.is_empty() {
            self.oki_window.fill(0);
            return;
        }
        for slot in 0..2 {
            let bank = usize::from(self.oki_bank[slot] & 3);
            let src_start = (bank * 0x20000) % self.oki_rom.len();
            let dst_start = slot * 0x20000;
            let avail = (self.oki_rom.len() - src_start).min(0x20000);
            self.oki_window[dst_start..dst_start + avail]
                .copy_from_slice(&self.oki_rom[src_start..src_start + avail]);
            if avail < 0x20000 {
                self.oki_window[dst_start + avail..dst_start + 0x20000].fill(0);
            }
        }
    }

    fn update_nmi(&mut self) {
        let new_line = self.sound_pending && self.nmi_enabled;
        if new_line && !self.nmi_line {
            self.cpu.nmi();
        }
        self.nmi_line = new_line;
    }

    fn write_latch(&mut self, val: u8) {
        self.latch = val;
        self.sound_pending = true;
        self.update_nmi();
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.ram.fill(0);
        self.z80_bank = 0;
        self.oki_bank = [0, 0];
        self.refresh_oki_window();
        self.latch = 0;
        self.sound_pending = false;
        self.nmi_enabled = false;
        self.nmi_line = false;
        self.ymf.reset();
        self.oki.reset();
        self.ymz.reset();
        self.last_sync_cycle = self.cpu.cycles();
        self.ymf_accum = 0;
        self.oki_accum = 0;
        self.ymz_accum = 0;
        self.mixer.reset();
        self.sample_frac_q16 = 0;
    }

    fn begin_frame(&mut self, render_audio: bool) {
        self.render_audio = render_audio;
        self.ymf_buf.clear();
        self.oki_buf.clear();
        self.ymz_buf.clear();
    }

    fn run_until(&mut self, target: u64) {
        let mut cpu = std::mem::replace(&mut self.cpu, crate::z80::power_on());
        {
            let mut bus = TecmoSysZ80Bus { audio: self };
            cpu.run(&mut bus, target);
            bus.sync_to(cpu.cycles());
        }
        self.cpu = cpu;
    }

    fn finish_frame(&mut self) {
        self.sample_frac_q16 += self.samples_per_frame_q16;
        let frames = (self.sample_frac_q16 >> 16) as usize;
        self.sample_frac_q16 &= 0xFFFF;
        self.mixer.begin_frame(frames);
        if self.render_audio {
            self.mixer.mix_resampled_stereo(&self.ymf_buf, route(0.50, YMF262));
            self.mixer.mix_resampled_mono(&self.oki_buf, route(0.25, MSM6295));
            self.mixer.mix_resampled_stereo(&self.ymz_buf, route(0.30, YMZ280B));
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn samples(&self) -> &[i16] {
        self.mixer.samples()
    }
}

impl Stateful for TecmoSysAudio {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TSYA", 1, |io, _| {
            self.cpu.state(io);
            self.ram.state(io);
            self.z80_bank.state(io);
            self.oki_bank.state(io);
            self.latch.state(io);
            self.sound_pending.state(io);
            self.nmi_enabled.state(io);
            self.nmi_line.state(io);
            self.ymf.state(io);
            self.oki.state(io);
            self.ymz.state(io);
            self.last_sync_cycle.state(io);
            self.ymf_accum.state(io);
            self.oki_accum.state(io);
            self.ymz_accum.state(io);
            self.mixer.state(io);
            self.sample_frac_q16.state(io);
        });
        if io.loading() {
            self.refresh_oki_window();
        }
    }
}

struct TecmoSysZ80Bus<'a> {
    audio: &'a mut TecmoSysAudio,
}

impl TecmoSysZ80Bus<'_> {
    fn sync_to(&mut self, at: u64) {
        if at <= self.audio.last_sync_cycle {
            return;
        }
        let dt = at - self.audio.last_sync_cycle;
        self.audio.last_sync_cycle = at;

        self.audio.ymf_accum = self.audio.ymf_accum.saturating_add(dt.saturating_mul(YMF_CLOCK_HZ));
        let ymf_step = Z80_CLOCK_HZ * u64::from(OPL3_CLOCKS_PER_SAMPLE);
        while self.audio.ymf_accum >= ymf_step {
            self.audio.ymf_accum -= ymf_step;
            if self.audio.render_audio {
                let (l, r) = self.audio.ymf.step_sample_stereo();
                self.audio.ymf_buf.push(l);
                self.audio.ymf_buf.push(r);
            } else {
                self.audio.ymf.step_timers_only(1);
            }
        }

        self.audio.oki_accum = self.audio.oki_accum.saturating_add(dt.saturating_mul(OKI_CLOCK_HZ));
        let oki_step = Z80_CLOCK_HZ * u64::from(self.audio.oki.clocks_per_sample());
        while self.audio.oki_accum >= oki_step {
            self.audio.oki_accum -= oki_step;
            let s = self.audio.oki.step_sample(&self.audio.oki_window);
            if self.audio.render_audio {
                self.audio.oki_buf.push(s);
            }
        }

        self.audio.ymz_accum = self.audio.ymz_accum.saturating_add(dt.saturating_mul(YMZ_CLOCK_HZ));
        let ymz_step = Z80_CLOCK_HZ * u64::from(YMZ_CLOCKS_PER_SAMPLE);
        while self.audio.ymz_accum >= ymz_step {
            self.audio.ymz_accum -= ymz_step;
            let (l, r) = self.audio.ymz.step_sample_stereo(self.audio.ymz_rom.as_slice());
            if self.audio.render_audio {
                self.audio.ymz_buf.push(l);
                self.audio.ymz_buf.push(r);
            }
        }
    }
}

impl Z80Bus for TecmoSysZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.audio.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                if self.audio.rom.is_empty() {
                    return 0xFF;
                }
                let off = (usize::from(self.audio.z80_bank & 0x0F) * 0x4000
                    + usize::from(address - 0x8000))
                    % self.audio.rom.len();
                self.audio.rom[off]
            }
            0xE000..=0xF7FF => self.audio.ram[usize::from(address - 0xE000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if (0xE000..=0xF7FF).contains(&address) {
            self.audio.ram[usize::from(address - 0xE000)] = value;
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port & 0xFF {
            0x00..=0x03 => {
                self.sync_to(at);
                self.audio.ymf.read_port((port & 3) as u8)
            }
            0x10 => {
                self.sync_to(at);
                self.audio.oki.read_status()
            }
            0x40 => {
                self.audio.sound_pending = false;
                self.audio.update_nmi();
                self.audio.latch
            }
            0x60..=0x61 => {
                self.sync_to(at);
                self.audio.ymz.read_port((port & 1) as u8, self.audio.ymz_rom.as_slice())
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port & 0xFF {
            0x00..=0x03 => {
                self.sync_to(at);
                self.audio.ymf.write_port((port & 3) as u8, value);
            }
            0x10 => {
                self.sync_to(at);
                self.audio.oki.write(value, &self.audio.oki_window);
            }
            0x20 => {
                self.sync_to(at);
                self.audio.oki_bank[0] = value & 0x03;
                self.audio.oki_bank[1] = (value >> 4) & 0x03;
                self.audio.refresh_oki_window();
            }
            0x30 => self.audio.z80_bank = value & 0x0F,
            0x50 => {
                self.audio.nmi_enabled = value == 0;
                self.audio.update_nmi();
            }
            0x60..=0x61 => {
                self.sync_to(at);
                self.audio.ymz.write_port((port & 1) as u8, value);
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.sync_to(at);
        self.audio.ymf.irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.sync_to(at);
        if self.audio.ymf.irq() { at } else { at.saturating_add(256) }
    }
}

/// Complete Tecmo System (`deroon`, `tkdensho`) board driver.
pub struct TecmoSysBoard {
    desc: &'static RomSetDesc,
    prot_table: &'static ProtTable,
    config: DriverConfig,
    main_cpu: M68kCpu,
    main_rom: Vec<u8>,
    work_ram: Vec<u8>,
    vram_0: Vec<u16>,
    vram_1: Vec<u16>,
    vram_2: Vec<u16>,
    vram_3: Vec<u16>,
    lineram: [[u16; 0x0200]; 3],
    spriteram: Vec<u16>,
    regs_880000: [u16; 0x18],
    scroll: [[u16; 3]; 4],
    obj_pal_ram: Vec<u16>,
    tmap_pal_ram: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,
    layer_tiles: [DecodedTiles; 4],
    sprite_gfx: Vec<u8>,
    sprite_gfx_mask: usize,
    spritelist: u8,
    current_scanline: u32,
    watchdog_vblanks: u32,
    irq1_pending: bool,
    prot_status: u8,
    prot_read_ptr: usize,
    prot_value: u8,
    eeprom: Eeprom93c46,
    audio: TecmoSysAudio,
    sprite_bitmap: Vec<u16>,
    compose_bitmap: Vec<u16>,
    fb: Framebuffer,
}

impl TecmoSysBoard {
    /// Creates a new `tecmosys` board instance.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let prot_table = prot_table_for(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let oki_rom = rom_set.require_region("oki")?.to_vec();
        let ymz_rom = rom_set.require_region("ymz")?.to_vec();
        let layer0 = decode_8x8_packed_msb(rom_set.require_region("layer0")?);
        let layer1 = decode_16x16_row_2x2_packed_msb(rom_set.require_region("layer1")?);
        let layer2 = decode_16x16_row_2x2_packed_msb(rom_set.require_region("layer2")?);
        let layer3 = decode_16x16_row_2x2_packed_msb(rom_set.require_region("layer3")?);
        let (sprite_gfx, sprite_gfx_mask) =
            descramble_tecmosys_sprites(rom_set.require_region("sprites")?);
        let audio = TecmoSysAudio::new(audio_rom, oki_rom, ymz_rom, rom_set.desc.screen.refresh_hz);

        let mut board = Self {
            desc: rom_set.desc,
            prot_table,
            config: *config,
            main_cpu: M68kCpu::new(),
            main_rom,
            work_ram: vec![0u8; 0x10000],
            vram_0: vec![0u16; 0x2000],
            vram_1: vec![0u16; 0x0800],
            vram_2: vec![0u16; 0x0800],
            vram_3: vec![0u16; 0x0800],
            lineram: [[0u16; 0x0200]; 3],
            spriteram: vec![0u16; 0x8000],
            regs_880000: [0u16; 0x18],
            scroll: [[0u16; 3]; 4],
            obj_pal_ram: vec![0u16; 0x4000],
            tmap_pal_ram: vec![0u16; 0x0800],
            palette_rgba: vec![[0, 0, 0, 0xFF]; 0x4800],
            layer_tiles: [layer0, layer1, layer2, layer3],
            sprite_gfx,
            sprite_gfx_mask,
            spritelist: 0,
            current_scanline: 0,
            watchdog_vblanks: 0,
            irq1_pending: false,
            prot_status: PROT_IDLE,
            prot_read_ptr: 0,
            prot_value: 0xFF,
            eeprom: Eeprom93c46::new(true),
            audio,
            sprite_bitmap: vec![0x4000u16; SCREEN_W * SCREEN_H],
            compose_bitmap: vec![0u16; SCREEN_W * SCREEN_H],
            fb: Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32),
        };
        board.reset();
        Ok(board)
    }

    fn write_obj_pal_word(&mut self, word_idx: usize, val: u16) {
        if word_idx < self.obj_pal_ram.len() {
            self.obj_pal_ram[word_idx] = val;
            self.palette_rgba[word_idx] = xgrb555_to_rgba(val);
        }
    }

    fn write_obj_pal_byte(&mut self, byte_off: usize, val: u8) {
        let idx = byte_off >> 1;
        if idx < self.obj_pal_ram.len() {
            let mut cur = self.obj_pal_ram[idx];
            if (byte_off & 1) == 0 {
                cur = (cur & 0x00FF) | (u16::from(val) << 8);
            } else {
                cur = (cur & 0xFF00) | u16::from(val);
            }
            self.write_obj_pal_word(idx, cur);
        }
    }

    fn write_tmap_pal_word(&mut self, word_idx: usize, val: u16) {
        if word_idx < self.tmap_pal_ram.len() {
            self.tmap_pal_ram[word_idx] = val;
            self.palette_rgba[0x4000 + word_idx] = xgrb555_to_rgba(val);
        }
    }

    fn write_tmap_pal_byte(&mut self, byte_off: usize, val: u8) {
        let idx = byte_off >> 1;
        if idx < self.tmap_pal_ram.len() {
            let mut cur = self.tmap_pal_ram[idx];
            if (byte_off & 1) == 0 {
                cur = (cur & 0x00FF) | (u16::from(val) << 8);
            } else {
                cur = (cur & 0xFF00) | u16::from(val);
            }
            self.write_tmap_pal_word(idx, cur);
        }
    }

    fn prot_data_r(&mut self) -> u16 {
        let ret = self.prot_value;
        self.prot_value = 0xFF;
        u16::from(ret) << 8
    }

    fn prot_data_w(&mut self, data: u8) {
        let tbl = self.prot_table;
        match self.prot_status {
            PROT_IDLE => {
                if data == 0x13 {
                    self.prot_status = PROT_LOGIN;
                    self.prot_value = tbl.passwd.len() as u8;
                    self.prot_read_ptr = 0;
                }
            }
            PROT_LOGIN => {
                if self.prot_read_ptr >= tbl.passwd.len() {
                    self.prot_status = PROT_SEND_CODE;
                    self.prot_value = tbl.code[0];
                    self.prot_read_ptr = 1;
                } else {
                    self.prot_value = if tbl.passwd[self.prot_read_ptr] == data { 0 } else { 0xFF };
                    self.prot_read_ptr += 1;
                }
            }
            PROT_SEND_CODE => {
                let limit = usize::from(tbl.code[0]) + 2;
                if self.prot_read_ptr >= limit {
                    self.prot_status = PROT_SEND_ADRS;
                    self.prot_value = tbl.ranges[0];
                    self.prot_read_ptr = 1;
                } else if self.prot_read_ptr > 0
                    && self.prot_read_ptr < tbl.code.len()
                    && data == tbl.code[self.prot_read_ptr - 1]
                {
                    self.prot_value = tbl.code[self.prot_read_ptr];
                    self.prot_read_ptr += 1;
                } else {
                    self.prot_value = 0xFF;
                }
            }
            PROT_SEND_ADRS => {
                if self.prot_read_ptr >= 17 {
                    self.prot_status = PROT_SEND_CHKSUMS;
                    self.prot_value = 0;
                    self.prot_read_ptr = 0;
                } else if self.prot_read_ptr > 0 && data == tbl.ranges[self.prot_read_ptr - 1] {
                    self.prot_value = tbl.ranges[self.prot_read_ptr];
                    self.prot_read_ptr += 1;
                } else {
                    self.prot_value = 0xFF;
                }
            }
            PROT_SEND_CHKSUMS => {
                if self.prot_read_ptr >= 4 {
                    self.prot_status = PROT_DONE;
                    self.prot_value = 0;
                } else if data == tbl.checksums[self.prot_read_ptr] {
                    self.prot_value = tbl.checksums[self.prot_read_ptr];
                    self.prot_read_ptr += 1;
                } else {
                    self.prot_value = 0xFF;
                }
            }
            _ => {}
        }
    }

    fn build_inputs(&self, input: &FrameInput) -> (u16, u16) {
        let mut p = [0xFFFFu16; 2];
        for i in 0..2 {
            let pad = input.pads[i];
            let mut v = 0xFFFFu16;
            if pad.has(ArcadePad::UP) {
                v &= !0x0001;
            }
            if pad.has(ArcadePad::DOWN) {
                v &= !0x0002;
            }
            if pad.has(ArcadePad::LEFT) {
                v &= !0x0004;
            }
            if pad.has(ArcadePad::RIGHT) {
                v &= !0x0008;
            }
            if pad.has(ArcadePad::BTN1) {
                v &= !0x0010;
            }
            if pad.has(ArcadePad::BTN2) {
                v &= !0x0020;
            }
            if pad.has(ArcadePad::BTN3) {
                v &= !0x0040;
            }
            if pad.has(ArcadePad::START) {
                v &= !0x0080;
            }
            if i == 0 && pad.has(ArcadePad::COIN) {
                v &= !0x0100;
            }
            if (i == 0 && (input.service_active || pad.has(ArcadePad::TEST)))
                || (i == 1 && pad.has(ArcadePad::SERVICE))
            {
                v &= !0x0200;
            }
            if pad.has(ArcadePad::BTN4) {
                v &= !0x0400;
            }
            p[i] = v;
        }
        (p[0], p[1])
    }

    fn render_sprites(&mut self) {
        self.sprite_bitmap.fill(0);
        let extrax = i32::from(self.regs_880000[0]);
        let extray = i32::from(self.regs_880000[1]);
        let list_base = usize::from(self.spritelist & 3) * 0x2000;
        let list_end = list_base + 0x2000;

        for i in (list_base..list_end).step_by(8) {
            let attr = self.spriteram[i + 4];
            if (attr & 0x8000) != 0 {
                continue;
            }
            let mut x = (i32::from(self.spriteram[i]) + 386 - extrax) & 0x3FF;
            let mut y = (i32::from(self.spriteram[i + 1]) + 1 - extray) & 0x1FF;
            if (x & 0x200) != 0 {
                x -= 0x400;
            }
            if (y & 0x100) != 0 {
                y -= 0x200;
            }

            let addr =
                (usize::from(self.spriteram[i + 5]) | (usize::from(attr & 0x000F) << 16)) << 8;
            let flipx = (attr & 0x0040) != 0;
            let flipy = (attr & 0x0080) != 0;
            let zoomx = i32::from(self.spriteram[i + 2] & 0x0FFF);
            let zoomy = i32::from(self.spriteram[i + 3] & 0x0FFF);
            let size_w = self.spriteram[i + 6];
            let ysize = usize::from(size_w & 0xFF) * 16;
            let xsize = usize::from(size_w >> 8) * 16;
            if xsize == 0 || ysize == 0 || zoomx == 0 || zoomy == 0 {
                continue;
            }
            let colour = attr & 0x3F00;
            let priority = (attr & 0x0030) << 10;
            let attr_hi = colour | priority;
            let gfx_mask = self.sprite_gfx_mask;
            let gfx_len = self.sprite_gfx.len();

            if zoomx == 0x100 && zoomy == 0x100 {
                let mut drawx_base = x;
                let mut srcx = 0usize;
                if drawx_base < 0 {
                    srcx = (-drawx_base) as usize;
                    drawx_base = 0;
                }
                if srcx >= xsize || drawx_base >= SCREEN_W as i32 {
                    continue;
                }
                let mut drawy = y;
                let mut srcy = 0usize;
                if drawy < 0 {
                    srcy = (-drawy) as usize;
                    drawy = 0;
                }
                if srcy >= ysize || drawy >= SCREEN_H as i32 {
                    continue;
                }
                let drawx_u = drawx_base as usize;
                let drawy_u = drawy as usize;
                let span_w = (SCREEN_W - drawx_u).min(xsize - srcx);
                let span_h = (SCREEN_H - drawy_u).min(ysize - srcy);

                for row_k in 0..span_h {
                    let ycnt = srcy + row_k;
                    let ressy = if flipy { ysize - 1 - ycnt } else { ycnt };
                    let srcoffs = addr.wrapping_add(ressy * xsize);
                    let dst_start = (drawy_u + row_k) * SCREEN_W + drawx_u;
                    let dst_span = &mut self.sprite_bitmap[dst_start..dst_start + span_w];

                    if !flipx {
                        let start_off = srcoffs.wrapping_add(srcx) & gfx_mask;
                        if start_off + span_w <= gfx_len {
                            let src_span = &self.sprite_gfx[start_off..start_off + span_w];
                            for (dst, &data) in dst_span.iter_mut().zip(src_span.iter()) {
                                if data != 0 {
                                    *dst = attr_hi | u16::from(data);
                                }
                            }
                        } else {
                            for (k, dst) in dst_span.iter_mut().enumerate() {
                                let data =
                                    self.sprite_gfx[srcoffs.wrapping_add(srcx + k) & gfx_mask];
                                if data != 0 {
                                    *dst = attr_hi | u16::from(data);
                                }
                            }
                        }
                    } else {
                        let lo_x = xsize - srcx - span_w;
                        let start_off = srcoffs.wrapping_add(lo_x) & gfx_mask;
                        if start_off + span_w <= gfx_len {
                            let src_span = &self.sprite_gfx[start_off..start_off + span_w];
                            for (dst, &data) in dst_span.iter_mut().zip(src_span.iter().rev()) {
                                if data != 0 {
                                    *dst = attr_hi | u16::from(data);
                                }
                            }
                        } else {
                            for (k, dst) in dst_span.iter_mut().enumerate() {
                                let ressx = xsize - 1 - (srcx + k);
                                let data = self.sprite_gfx[srcoffs.wrapping_add(ressx) & gfx_mask];
                                if data != 0 {
                                    *dst = attr_hi | u16::from(data);
                                }
                            }
                        }
                    }
                }
            } else {
                let max_x = (SCREEN_W as i32) << 8;
                let max_y = (SCREEN_H as i32) << 8;
                let mut drawx_base = x << 8;
                let mut srcx = 0usize;
                if drawx_base < 0 {
                    let skip = ((-drawx_base + zoomx - 1) / zoomx) as usize;
                    if skip >= xsize {
                        continue;
                    }
                    srcx = skip;
                    drawx_base += (skip as i32) * zoomx;
                }
                if drawx_base >= max_x {
                    continue;
                }
                let mut drawy = y << 8;
                let mut srcy = 0usize;
                if drawy < 0 {
                    let skip = ((-drawy + zoomy - 1) / zoomy) as usize;
                    if skip >= ysize {
                        continue;
                    }
                    srcy = skip;
                    drawy += (skip as i32) * zoomy;
                }
                if drawy >= max_y {
                    continue;
                }
                let x_steps = (((max_x - 1 - drawx_base) / zoomx) as usize + 1).min(xsize - srcx);
                let y_steps = (((max_y - 1 - drawy) / zoomy) as usize + 1).min(ysize - srcy);

                for yk in 0..y_steps {
                    let ycnt = srcy + yk;
                    let ressy = if flipy { ysize - 1 - ycnt } else { ycnt };
                    let srcoffs = addr.wrapping_add(ressy * xsize);
                    let dst_row_start = ((drawy >> 8) as usize) * SCREEN_W;
                    let dst_row = &mut self.sprite_bitmap[dst_row_start..dst_row_start + SCREEN_W];
                    let mut drawx = drawx_base;

                    if !flipx {
                        let start_off = srcoffs.wrapping_add(srcx) & gfx_mask;
                        if start_off + x_steps <= gfx_len {
                            let src_span = &self.sprite_gfx[start_off..start_off + x_steps];
                            for &data in src_span {
                                if data != 0 {
                                    dst_row[(drawx >> 8) as usize] = attr_hi | u16::from(data);
                                }
                                drawx += zoomx;
                            }
                        } else {
                            for xcnt in srcx..srcx + x_steps {
                                let data = self.sprite_gfx[srcoffs.wrapping_add(xcnt) & gfx_mask];
                                if data != 0 {
                                    dst_row[(drawx >> 8) as usize] = attr_hi | u16::from(data);
                                }
                                drawx += zoomx;
                            }
                        }
                    } else {
                        let lo_x = xsize - srcx - x_steps;
                        let start_off = srcoffs.wrapping_add(lo_x) & gfx_mask;
                        if start_off + x_steps <= gfx_len {
                            let src_span = &self.sprite_gfx[start_off..start_off + x_steps];
                            for &data in src_span.iter().rev() {
                                if data != 0 {
                                    dst_row[(drawx >> 8) as usize] = attr_hi | u16::from(data);
                                }
                                drawx += zoomx;
                            }
                        } else {
                            for xcnt in srcx..srcx + x_steps {
                                let ressx = xsize - 1 - xcnt;
                                let data = self.sprite_gfx[srcoffs.wrapping_add(ressx) & gfx_mask];
                                if data != 0 {
                                    dst_row[(drawx >> 8) as usize] = attr_hi | u16::from(data);
                                }
                                drawx += zoomx;
                            }
                        }
                    }
                    drawy += zoomy;
                }
            }
        }
    }

    fn compose_tilemap(&mut self, layer: usize, pri: u16) {
        let tiles = &self.layer_tiles[layer];
        let count = tiles.count;
        if count == 0 {
            return;
        }
        let (vram, tile_sz, cols, sx, sy, col_base) = match layer {
            0 => (&self.vram_0, 8usize, 64usize, 0i32, 0i32, 0x400u16),
            1 => (
                &self.vram_1,
                16usize,
                32usize,
                i32::from(self.scroll[1][0]) + 104,
                i32::from(self.scroll[1][1]) + 16,
                0x000u16,
            ),
            2 => (
                &self.vram_2,
                16usize,
                32usize,
                i32::from(self.scroll[2][0]) + 106,
                i32::from(self.scroll[2][1]) + 17,
                0x000u16,
            ),
            _ => (
                &self.vram_3,
                16usize,
                32usize,
                i32::from(self.scroll[3][0]) + 106,
                i32::from(self.scroll[3][1]) + 17,
                0x000u16,
            ),
        };
        let shift = if tile_sz == 8 { 3usize } else { 4usize };
        let mask = tile_sz - 1;
        let stride = tile_sz * tile_sz;
        let count_pow2 = count.is_power_of_two();
        let count_mask = count - 1;
        let pixels = &tiles.pixels;
        let mx_start = (sx & 511) as usize;

        for out_y in 0..SCREEN_H {
            let my = ((out_y as i32).wrapping_add(sy) & 511) as usize;
            let ty_idx = my >> shift;
            let py = my & mask;
            let vram_row = ty_idx * cols;
            let dst_row = &mut self.compose_bitmap[out_y * SCREEN_W..(out_y + 1) * SCREEN_W];

            let mut out_x = 0usize;
            let mut mx = mx_start;
            while out_x < SCREEN_W {
                let tx_idx = mx >> shift;
                let px = mx & mask;
                let span = (tile_sz - px).min(SCREEN_W - out_x);

                let t_idx = (vram_row + tx_idx) * 2;
                let attr = vram[t_idx];
                let code = usize::from(vram[t_idx + 1]);
                let wrapped = if count_pow2 { code & count_mask } else { code % count };
                let flipy = (attr & 0x80) != 0;
                let spy = if flipy { tile_sz - 1 - py } else { py };
                let row_off = wrapped * stride + spy * tile_sz;
                let tile_row = &pixels[row_off..row_off + tile_sz];

                let row_empty =
                    tile_row[..8] == [0u8; 8] && (tile_sz == 8 || tile_row[8..16] == [0u8; 8]);
                if !row_empty {
                    let flipx = (attr & 0x40) != 0;
                    let color = attr & 0x3F;
                    let base_pri = ((col_base + (color << 4)) & 0x07FF) | pri;
                    let dst_span = &mut dst_row[out_x..out_x + span];

                    if !flipx {
                        let src_span = &tile_row[px..px + span];
                        for (dst, &pix) in dst_span.iter_mut().zip(src_span.iter()) {
                            if pix != 0 {
                                *dst = base_pri | u16::from(pix);
                            }
                        }
                    } else {
                        let src_span = &tile_row[tile_sz - px - span..tile_sz - px];
                        for (dst, &pix) in dst_span.iter_mut().zip(src_span.iter().rev()) {
                            if pix != 0 {
                                *dst = base_pri | u16::from(pix);
                            }
                        }
                    }
                }

                out_x += span;
                mx = (mx + span) & 511;
            }
        }
    }

    fn render_video(&mut self) {
        self.compose_bitmap.fill(0);
        self.compose_tilemap(1, 0x0000);
        self.compose_tilemap(2, 0x4000);
        self.compose_tilemap(3, 0x8000);
        self.compose_tilemap(0, 0xC000);

        let rgba = self.fb.rgba_mut();
        let obj_pal_ram = &self.obj_pal_ram;
        let tmap_pal_ram = &self.tmap_pal_ram;
        let obj_pal_rgba = &self.palette_rgba[..0x4000];
        let tmap_pal_rgba = &self.palette_rgba[0x4000..0x4800];
        let bg_fallback = obj_pal_rgba[0x3F00];

        for ((dst, &src), &src2) in rgba
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(self.compose_bitmap.iter())
            .zip(self.sprite_bitmap.iter())
        {
            let out = if (src2 & 0xFF) == 0 {
                if (src & 0xF) != 0 {
                    tmap_pal_rgba[usize::from(src & 0x07FF)]
                } else {
                    bg_fallback
                }
            } else {
                let s_idx = usize::from(src2 & 0x3FFF);
                if (src & 0xF) == 0 {
                    if (src2 & 0xC000) >= (src & 0xC000) {
                        obj_pal_rgba[s_idx]
                    } else {
                        bg_fallback
                    }
                } else {
                    let t_idx = usize::from(src & 0x07FF);
                    if (tmap_pal_ram[t_idx] & 0x8000) != 0 && (obj_pal_ram[s_idx] & 0x8000) != 0 {
                        let c1 = tmap_pal_rgba[t_idx];
                        let c2 = obj_pal_rgba[s_idx];
                        [
                            ((u16::from(c1[0]) + u16::from(c2[0])) >> 1) as u8,
                            ((u16::from(c1[1]) + u16::from(c2[1])) >> 1) as u8,
                            ((u16::from(c1[2]) + u16::from(c2[2])) >> 1) as u8,
                            0xFF,
                        ]
                    } else if (src2 & 0xC000) >= (src & 0xC000) {
                        obj_pal_rgba[s_idx]
                    } else {
                        tmap_pal_rgba[t_idx]
                    }
                }
            };
            *dst = out;
        }

        // Render sprites for next frame (matches `tecmosys_v.cpp`).
        self.render_sprites();
    }
}

struct TecmoSysM68kBus<'a> {
    board: &'a mut TecmoSysBoard,
    p1: u16,
    p2: u16,
}

impl TecmoSysM68kBus<'_> {
    #[inline]
    fn read_w(slice: &[u16], byte_off: usize) -> u16 {
        slice.get(byte_off >> 1).copied().unwrap_or(0)
    }

    #[inline]
    fn read_b(slice: &[u16], byte_off: usize) -> u8 {
        let w = slice.get(byte_off >> 1).copied().unwrap_or(0);
        if (byte_off & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    #[inline]
    fn write_w(slice: &mut [u16], byte_off: usize, val: u16) {
        if let Some(s) = slice.get_mut(byte_off >> 1) {
            *s = val;
        }
    }

    #[inline]
    fn write_b(slice: &mut [u16], byte_off: usize, val: u8) {
        if let Some(s) = slice.get_mut(byte_off >> 1) {
            if (byte_off & 1) == 0 {
                *s = (*s & 0x00FF) | (u16::from(val) << 8);
            } else {
                *s = (*s & 0xFF00) | u16::from(val);
            }
        }
    }

    fn write_880000(&mut self, word_off: usize, val: u16, mask: u16) {
        if word_off < self.board.regs_880000.len() {
            let slot = &mut self.board.regs_880000[word_off];
            *slot = (*slot & !mask) | (val & mask);
            if word_off == 4 {
                self.board.spritelist = (*slot & 3) as u8;
            } else if word_off == 0x11 {
                // `0x880022`: watchdog reset
                self.board.watchdog_vblanks = 0;
            }
        }
    }

    fn write_eeprom(&mut self, val: u16, mask: u16) {
        if (mask & 0xFF00) != 0 {
            let di = (val & 0x0800) != 0;
            let cs = (val & 0x0200) != 0;
            let clk = (val & 0x0400) == 0;
            self.board.eeprom.wire(cs, clk, di);
        }
    }
}

impl M68kBus for TecmoSysM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        match a {
            0x000000..=0x0FFFFF => self.board.main_rom.get(a as usize).copied().unwrap_or(0xFF),
            0x200000..=0x20FFFF => self.board.work_ram[(a - 0x200000) as usize],
            0x210000..=0x210001 => 0,
            0x300000..=0x300FFF => Self::read_b(&self.board.vram_1, (a - 0x300000) as usize),
            0x301000..=0x3013FF => Self::read_b(&self.board.lineram[0], (a - 0x301000) as usize),
            0x400000..=0x400FFF => Self::read_b(&self.board.vram_2, (a - 0x400000) as usize),
            0x401000..=0x4013FF => Self::read_b(&self.board.lineram[1], (a - 0x401000) as usize),
            0x500000..=0x500FFF => Self::read_b(&self.board.vram_3, (a - 0x500000) as usize),
            0x501000..=0x5013FF => Self::read_b(&self.board.lineram[2], (a - 0x501000) as usize),
            0x700000..=0x703FFF => Self::read_b(&self.board.vram_0, (a - 0x700000) as usize),
            0x800000..=0x80FFFF => Self::read_b(&self.board.spriteram, (a - 0x800000) as usize),
            0x880000..=0x88000B => {
                let w = if (a & !1) == 0x880000 {
                    u16::from(self.board.current_scanline < VBLANK_SCANLINE)
                } else {
                    0
                };
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x900000..=0x907FFF => Self::read_b(&self.board.obj_pal_ram, (a - 0x900000) as usize),
            0x980000..=0x980FFF => Self::read_b(&self.board.tmap_pal_ram, (a - 0x980000) as usize),
            0xB80000 => 0x00,
            0xB80001 => 0xC0,
            0xD00000 => (self.p1 >> 8) as u8,
            0xD00001 => self.p1 as u8,
            0xD00002 => (self.p2 >> 8) as u8,
            0xD00003 => self.p2 as u8,
            0xD80000 => {
                if self.board.eeprom.output() {
                    0x08
                } else {
                    0x00
                }
            }
            0xD80001 => 0x00,
            0xF00001 => u8::from(self.board.audio.sound_pending),
            0xF80000 => (self.board.prot_data_r() >> 8) as u8,
            0xF80001 => 0x00,
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x000000..=0x0FFFFE => {
                let idx = a as usize;
                u16::from_be_bytes([
                    self.board.main_rom.get(idx).copied().unwrap_or(0xFF),
                    self.board.main_rom.get(idx + 1).copied().unwrap_or(0xFF),
                ])
            }
            0x200000..=0x20FFFE => {
                let idx = (a - 0x200000) as usize;
                u16::from_be_bytes([self.board.work_ram[idx], self.board.work_ram[idx + 1]])
            }
            0x210000 => 0,
            0x300000..=0x300FFE => Self::read_w(&self.board.vram_1, (a - 0x300000) as usize),
            0x301000..=0x3013FE => Self::read_w(&self.board.lineram[0], (a - 0x301000) as usize),
            0x400000..=0x400FFE => Self::read_w(&self.board.vram_2, (a - 0x400000) as usize),
            0x401000..=0x4013FE => Self::read_w(&self.board.lineram[1], (a - 0x401000) as usize),
            0x500000..=0x500FFE => Self::read_w(&self.board.vram_3, (a - 0x500000) as usize),
            0x501000..=0x5013FE => Self::read_w(&self.board.lineram[2], (a - 0x501000) as usize),
            0x700000..=0x703FFE => Self::read_w(&self.board.vram_0, (a - 0x700000) as usize),
            0x800000..=0x80FFFE => Self::read_w(&self.board.spriteram, (a - 0x800000) as usize),
            0x880000 => u16::from(self.board.current_scanline < VBLANK_SCANLINE),
            0x880002..=0x88000A => 0,
            0x900000..=0x907FFE => Self::read_w(&self.board.obj_pal_ram, (a - 0x900000) as usize),
            0x980000..=0x980FFE => Self::read_w(&self.board.tmap_pal_ram, (a - 0x980000) as usize),
            0xB80000 => 0x0000,
            0xD00000 => self.p1,
            0xD00002 => self.p2,
            0xD80000 => {
                if self.board.eeprom.output() {
                    0x0800
                } else {
                    0x0000
                }
            }
            0xF00000 => u16::from(self.board.audio.sound_pending),
            0xF80000 => self.board.prot_data_r(),
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        match a {
            0x200000..=0x20FFFF => self.board.work_ram[(a - 0x200000) as usize] = val,
            0x300000..=0x300FFF => {
                Self::write_b(&mut self.board.vram_1, (a - 0x300000) as usize, val)
            }
            0x301000..=0x3013FF => {
                Self::write_b(&mut self.board.lineram[0], (a - 0x301000) as usize, val);
            }
            0x400000..=0x400FFF => {
                Self::write_b(&mut self.board.vram_2, (a - 0x400000) as usize, val)
            }
            0x401000..=0x4013FF => {
                Self::write_b(&mut self.board.lineram[1], (a - 0x401000) as usize, val);
            }
            0x500000..=0x500FFF => {
                Self::write_b(&mut self.board.vram_3, (a - 0x500000) as usize, val)
            }
            0x501000..=0x5013FF => {
                Self::write_b(&mut self.board.lineram[2], (a - 0x501000) as usize, val);
            }
            0x700000..=0x703FFF => {
                Self::write_b(&mut self.board.vram_0, (a - 0x700000) as usize, val)
            }
            0x800000..=0x80FFFF => {
                Self::write_b(&mut self.board.spriteram, (a - 0x800000) as usize, val);
            }
            0x880000..=0x88002F => {
                let word_off = ((a - 0x880000) >> 1) as usize;
                if (a & 1) == 0 {
                    self.write_880000(word_off, u16::from(val) << 8, 0xFF00);
                } else {
                    self.write_880000(word_off, u16::from(val), 0x00FF);
                }
            }
            0x900000..=0x907FFF => self.board.write_obj_pal_byte((a - 0x900000) as usize, val),
            0x980000..=0x980FFF => self.board.write_tmap_pal_byte((a - 0x980000) as usize, val),
            0xA00000 => self.write_eeprom(u16::from(val) << 8, 0xFF00),
            0xA80000..=0xA80005 => {
                Self::write_b(&mut self.board.scroll[2], (a - 0xA80000) as usize, val)
            }
            0xB00000..=0xB00005 => {
                Self::write_b(&mut self.board.scroll[3], (a - 0xB00000) as usize, val)
            }
            0xC00000..=0xC00005 => {
                Self::write_b(&mut self.board.scroll[0], (a - 0xC00000) as usize, val)
            }
            0xC80000..=0xC80005 => {
                Self::write_b(&mut self.board.scroll[1], (a - 0xC80000) as usize, val)
            }
            0xE00001 => self.board.audio.write_latch(val),
            0xE80000 => self.board.prot_data_w(val),
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0xFF_FFFE;
        match a {
            0x200000..=0x20FFFE => {
                let idx = (a - 0x200000) as usize;
                let [hi, lo] = val.to_be_bytes();
                self.board.work_ram[idx] = hi;
                self.board.work_ram[idx + 1] = lo;
            }
            0x300000..=0x300FFE => {
                Self::write_w(&mut self.board.vram_1, (a - 0x300000) as usize, val)
            }
            0x301000..=0x3013FE => {
                Self::write_w(&mut self.board.lineram[0], (a - 0x301000) as usize, val);
            }
            0x400000..=0x400FFE => {
                Self::write_w(&mut self.board.vram_2, (a - 0x400000) as usize, val)
            }
            0x401000..=0x4013FE => {
                Self::write_w(&mut self.board.lineram[1], (a - 0x401000) as usize, val);
            }
            0x500000..=0x500FFE => {
                Self::write_w(&mut self.board.vram_3, (a - 0x500000) as usize, val)
            }
            0x501000..=0x5013FE => {
                Self::write_w(&mut self.board.lineram[2], (a - 0x501000) as usize, val);
            }
            0x700000..=0x703FFE => {
                Self::write_w(&mut self.board.vram_0, (a - 0x700000) as usize, val)
            }
            0x800000..=0x80FFFE => {
                Self::write_w(&mut self.board.spriteram, (a - 0x800000) as usize, val);
            }
            0x880000..=0x88002E => self.write_880000(((a - 0x880000) >> 1) as usize, val, 0xFFFF),
            0x900000..=0x907FFE => {
                self.board.write_obj_pal_word(((a - 0x900000) >> 1) as usize, val);
            }
            0x980000..=0x980FFE => {
                self.board.write_tmap_pal_word(((a - 0x980000) >> 1) as usize, val);
            }
            0xA00000 => self.write_eeprom(val, 0xFFFF),
            0xA80000..=0xA80004 => {
                Self::write_w(&mut self.board.scroll[2], (a - 0xA80000) as usize, val)
            }
            0xB00000..=0xB00004 => {
                Self::write_w(&mut self.board.scroll[3], (a - 0xB00000) as usize, val)
            }
            0xC00000..=0xC00004 => {
                Self::write_w(&mut self.board.scroll[0], (a - 0xC00000) as usize, val)
            }
            0xC80000..=0xC80004 => {
                Self::write_w(&mut self.board.scroll[1], (a - 0xC80000) as usize, val)
            }
            0xE00000 => self.board.audio.write_latch(val as u8),
            0xE80000 => self.board.prot_data_w((val >> 8) as u8),
            _ => {}
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.board.irq1_pending { 1 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.irq1_pending { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 1 {
            self.board.irq1_pending = false;
        }
        None
    }
}

impl ArcadeDriver for TecmoSysBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Tecmo System: M68000 16MHz + Z80 8MHz + YMF262 + YMZ280B + OKI6295".into()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.audio.begin_frame(render_audio);

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let refresh = self.desc.screen.refresh_hz;
        let main_cycles_per_frame =
            ((M68K_CLOCK_HZ as f64 * (speed_pct as f64 / 100.0)) / refresh).round() as u64;
        let audio_cycles_per_frame = (Z80_CLOCK_HZ as f64 / refresh).round() as u64;

        let main_start = self.main_cpu.cycles();
        let audio_start = self.audio.cpu.cycles();
        let (p1, p2) = self.build_inputs(input);

        for line in 0..SCANLINES_PER_FRAME {
            self.current_scanline = line;
            if line == VBLANK_SCANLINE {
                self.watchdog_vblanks = self.watchdog_vblanks.saturating_add(1);
                if self.watchdog_vblanks >= 32 {
                    self.watchdog_vblanks = 0;
                    self.irq1_pending = false;
                    self.prot_status = PROT_IDLE;
                    self.prot_read_ptr = 0;
                    self.prot_value = 0xFF;
                    let mut main_cpu = std::mem::replace(&mut self.main_cpu, M68kCpu::new());
                    {
                        let mut bus = TecmoSysM68kBus { board: self, p1, p2 };
                        main_cpu.reset(&mut bus);
                    }
                    self.main_cpu = main_cpu;
                } else {
                    self.irq1_pending = true;
                    self.main_cpu.invalidate_irq_cache();
                }
            }

            let main_target = main_start
                + (main_cycles_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
            let audio_target = audio_start
                + (audio_cycles_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);

            let mut main_cpu = std::mem::replace(&mut self.main_cpu, M68kCpu::new());
            {
                let mut bus = TecmoSysM68kBus { board: self, p1, p2 };
                main_cpu.run(&mut bus, main_target);
            }
            self.main_cpu = main_cpu;

            self.audio.run_until(audio_target);
        }

        if render_video {
            self.render_video();
        }
        self.audio.finish_frame();
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.vram_0.fill(0);
        self.vram_1.fill(0);
        self.vram_2.fill(0);
        self.vram_3.fill(0);
        self.lineram = [[0; 0x0200]; 3];
        self.spriteram.fill(0);
        self.regs_880000 = [0; 0x18];
        self.scroll = [[0; 3]; 4];
        self.obj_pal_ram.fill(0);
        self.tmap_pal_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.spritelist = 0;
        self.current_scanline = 0;
        self.watchdog_vblanks = 0;
        self.irq1_pending = false;
        self.prot_status = PROT_IDLE;
        self.prot_read_ptr = 0;
        self.prot_value = 0xFF;
        self.eeprom.reset_bus();
        self.sprite_bitmap.fill(0x4000);
        self.compose_bitmap.fill(0);
        self.fb.clear([0, 0, 0, 0xFF]);
        self.audio.reset();

        let mut main_cpu = std::mem::replace(&mut self.main_cpu, M68kCpu::new());
        {
            let mut bus = TecmoSysM68kBus { board: self, p1: 0xFFFF, p2: 0xFFFF };
            main_cpu.reset(&mut bus);
        }
        self.main_cpu = main_cpu;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.eeprom.data)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.eeprom.load(data);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TSYS", 1, |io, _| {
            self.main_cpu.state(io);
            self.work_ram.state(io);
            self.vram_0.state(io);
            self.vram_1.state(io);
            self.vram_2.state(io);
            self.vram_3.state(io);
            for line in &mut self.lineram {
                line.state(io);
            }
            self.spriteram.state(io);
            self.regs_880000.state(io);
            for s in &mut self.scroll {
                s.state(io);
            }
            self.obj_pal_ram.state(io);
            self.tmap_pal_ram.state(io);
            self.spritelist.state(io);
            self.current_scanline.state(io);
            self.watchdog_vblanks.state(io);
            self.irq1_pending.state(io);
            self.prot_status.state(io);
            let mut ptr = self.prot_read_ptr as u32;
            ptr.state(io);
            if io.loading() {
                self.prot_read_ptr = ptr as usize;
            }
            self.prot_value.state(io);
            self.eeprom.state(io);
            self.sprite_bitmap.state(io);
            self.audio.state(io);
        });
        if io.loading() {
            for (dst, &raw) in self.palette_rgba[..0x4000].iter_mut().zip(self.obj_pal_ram.iter()) {
                *dst = xgrb555_to_rgba(raw);
            }
            for (dst, &raw) in
                self.palette_rgba[0x4000..0x4800].iter_mut().zip(self.tmap_pal_ram.iter())
            {
                *dst = xgrb555_to_rgba(raw);
            }
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Registry constructor for Tecmo System (`deroon`, `tkdensho`).
///
/// # Errors
/// Returns an error if required ROM regions cannot be loaded.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(TecmoSysBoard::new(rom_set, config)?))
}
