//! SNK Neo Geo MVS arcade board driver (`cab-drivers`).
//!
//! Combines the lifted `forge` hardware cores:
//! - `forge-m68000` (12 MHz MC68000 main CPU)
//! - `forge-z80` (4 MHz Z80 sound CPU)
//! - `forge-ym2610` (8 MHz YM2610 OPNB FM + SSG + ADPCM-A/B)
//! - `forge-ng-video` (LSPC2 sprite + fix video processor, 320x224 @ ~59.1856 Hz)
//! - `forge-ng-bios` (built-in open-source MVS BIOS + SFIX + SM1; zero `neogeo.zip` needed)
//!
//! Includes banked S-ROM fix-layer rendering (`FIX_BANKTYPE_GAROU` and
//! `FIX_BANKTYPE_KOF2000`), NEC uPD4990A RTC, 64 KiB battery-backed MVS SRAM,
//! 2 KiB memory card, watchdog, hardware DIPs / Free Play, Service / Test mode,
//! and all audited MVS cartridge encryption and runtime protection devices.

use std::sync::Arc;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{YM2610_ADPCM_A, YM2610_SSG, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_ng_bios::{build_mvs_aes_bios, build_sfix, build_sm1, cd_svc};
use forge_ng_video::palette::neo_color_to_rgba;
use forge_ng_video::{
    FIRST_VISIBLE_SCANLINE, LAST_VISIBLE_SCANLINE, Lspc2, SCANLINES_PER_FRAME, SCREEN_HEIGHT,
    SCREEN_WIDTH, pack_sprite_tiles,
};
use forge_state::{StateIo, Stateful};
use forge_ym2610::Ym2610;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::neogeo::crypto::decrypt_cartridge;
use crate::neogeo::manifest::{BootVariant, CartScheme, meta_for};
use crate::neogeo::prot::CartProt;
use crate::neogeo::rtc::Upd4990a;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, Region, VideoFrame};

/// Stock MC68000 master clock in Hz (`12 MHz`).
const M68K_CLOCK_HZ: u64 = 12_000_000;
/// Stock MC68000 cycles per LSPC2 scanline (`12 MHz / 15.625 kHz = 768`).
const M68K_CYCLES_PER_LINE: u64 = 768;
/// Stock Z80 cycles per LSPC2 scanline (`4 MHz / 15.625 kHz = 256`).
const Z80_CYCLES_PER_LINE: u64 = 256;
/// Output PCM audio sample rate (`44,100 Hz`).
const AUDIO_SAMPLE_RATE: u32 = DEFAULT_SAMPLE_RATE;
/// Hardware watchdog timeout in 68000 cycles (`3,244,030` 24 MHz ticks / 2 = `1,622,015`).
const WATCHDOG_CYCLES_68K: u64 = 1_622_015;

/// Complete SNK Neo Geo MVS arcade board instance.
pub struct NeoGeoBoard {
    desc: &'static RomSetDesc,
    scheme: CartScheme,
    config: DriverConfig,
    /// Decrypted 68000 program ROM (big-endian).
    p_rom: Vec<u8>,
    /// Decrypted 8x8 fix-layer ROM (`s1`, 128 KiB to 1 MiB).
    s_rom: Vec<u8>,
    /// Decrypted Z80 sound driver ROM (`m1`).
    m_rom: Vec<u8>,
    /// Decrypted YM2610 ADPCM-A ROM (`v`).
    v_rom_a: Vec<u8>,
    /// Optional YM2610 ADPCM-B ROM (empty when shared with ADPCM-A).
    v_rom_b: Vec<u8>,
    /// Pre-packed 4bpp sprite tiles (`forge-ng-video` format).
    c_tiles: Vec<u32>,
    /// Fix-layer banking mode (`0` = unbanked, `1` = Garou/CMC42, `2` = KOF2000/CMC50).
    fix_bank_type: u8,
    /// Active runtime cartridge protection state.
    prot: CartProt,

    // Hardware chips
    m68k: M68kCpu,
    z80: Z80Cpu,
    lspc: Lspc2,
    ym: Ym2610,
    rtc: Upd4990a,

    // Memories
    work_ram: Box<[u8; 0x1_0000]>,
    z80_ram: Box<[u8; 0x0800]>,
    mvs_sram: Box<[u8; 0x1_0000]>,
    memcard: Box<[u8; 0x0800]>,

    // Firmware (built-in open-source MVS BIOS + SFIX + SM1, or developer override)
    bios_rom: Arc<[u8]>,
    sfix_rom: Arc<[u8]>,
    sm1_rom: Arc<[u8]>,
    custom_bios: bool,

    // System latches & banking
    bios_vectors: bool,
    sram_locked: bool,
    card_lock1: bool,
    card_lock2: bool,
    card_bank: u8,
    p_bank_offset: usize,
    z80_banks: [u8; 4],
    sound_cmd: u8,
    sound_reply: u8,
    z80_nmi_enabled: bool,
    z80_nmi_pending: bool,
    cold_boot_irq: bool,
    watchdog_cycles: u64,
    watchdog_armed: bool,

    // Frame input & timing
    input: FrameInput,
    m68k_cycles_per_line: u64,
    frame_m68k_start: u64,
    next_line_cycle: u64,
    ym_cycle_rem: u64,
    audio_sample_rem: u64,
    ym_buf: Vec<i16>,
    audio_mixer: AudioMixer,

    // Dedicated composited framebuffer used when fix-layer banking is active
    banked_fb: Vec<u8>,
}

impl NeoGeoBoard {
    /// Construct and decrypt a Neo Geo MVS board from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if the required `"maincpu"` ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let mut p_rom = rom_set.require_region("maincpu")?.to_vec();
        let mut s_rom = rom_set.region("fixed").map(<[u8]>::to_vec).unwrap_or_default();
        let mut m_rom = rom_set.region("audiocpu").map(<[u8]>::to_vec).unwrap_or_default();
        let audiocrypt = rom_set.region("audiocrypt").unwrap_or(&[]);
        let mut v_rom_a = rom_set.region("adpcma").map(<[u8]>::to_vec).unwrap_or_default();
        let mut v_rom_b = rom_set.region("adpcmb").map(<[u8]>::to_vec).unwrap_or_default();
        let mut c_rom = rom_set.region("sprites").map(<[u8]>::to_vec).unwrap_or_default();

        let meta = meta_for(rom_set.desc.shortname);
        let side = decrypt_cartridge(
            meta,
            &mut p_rom,
            &mut s_rom,
            &mut m_rom,
            audiocrypt,
            &mut v_rom_a,
            &mut v_rom_b,
            &mut c_rom,
        );
        let c_tiles = pack_sprite_tiles(&c_rom);
        drop(c_rom);

        let prot = CartProt::from_scheme(meta.scheme, &side);
        let region_code = region_to_bios_code(config.region);
        let bios_rom: Arc<[u8]> = build_mvs_aes_bios(true, region_code).into();
        let sfix_rom: Arc<[u8]> = build_sfix().into();
        let sm1_rom: Arc<[u8]> = build_sm1().into();

        let mvs_sram = Box::new([0u8; 0x1_0000]);

        let mut board = Self {
            desc: rom_set.desc,
            scheme: meta.scheme,
            config: *config,
            p_rom,
            s_rom,
            m_rom,
            v_rom_a,
            v_rom_b,
            c_tiles,
            fix_bank_type: side.fix_bank_type,
            prot,
            m68k: M68kCpu::new(),
            z80: crate::z80::power_on(),
            lspc: Lspc2::new(),
            ym: {
                // MAME's `neogeo.cpp`: the SSG at 0.84, the rest at 0.98.
                let mut ym = Ym2610::new();
                ym.set_ssg_level(route(0.84 / 0.98, YM2610_SSG));
                ym.set_adpcm_a_level(route(1.0, YM2610_ADPCM_A));
                ym
            },
            rtc: Upd4990a::new(),
            work_ram: Box::new([0u8; 0x1_0000]),
            z80_ram: Box::new([0u8; 0x0800]),
            mvs_sram,
            memcard: Box::new([0u8; 0x0800]),
            bios_rom,
            sfix_rom,
            sm1_rom,
            custom_bios: false,
            bios_vectors: true,
            sram_locked: true,
            card_lock1: true,
            card_lock2: true,
            card_bank: 0,
            p_bank_offset: 0x10_0000,
            z80_banks: [0x1E, 0x0E, 0x06, 0x02],
            sound_cmd: 0,
            sound_reply: 0,
            z80_nmi_enabled: false,
            z80_nmi_pending: false,
            cold_boot_irq: false,
            watchdog_cycles: 0,
            watchdog_armed: false,
            input: FrameInput::default(),
            m68k_cycles_per_line: scaled_cycles_per_line(config.cpu_speed_percent),
            frame_m68k_start: 0,
            next_line_cycle: M68K_CYCLES_PER_LINE,
            ym_cycle_rem: 0,
            audio_sample_rem: 0,
            ym_buf: Vec::with_capacity(2048),
            audio_mixer: AudioMixer::new(AUDIO_SAMPLE_RATE),
            banked_fb: if side.fix_bank_type != 0 {
                vec![0u8; SCREEN_WIDTH * SCREEN_HEIGHT * 4]
            } else {
                Vec::new()
            },
        };
        board.reset();
        Ok(board)
    }

    fn rebuild_builtin_bios(&mut self) {
        self.custom_bios = false;
        let region_code = region_to_bios_code(self.config.region);
        self.bios_rom = build_mvs_aes_bios(true, region_code).into();
    }

    #[inline(always)]
    fn read_p_fixed_byte(&self, addr: u32) -> u8 {
        if self.p_rom.is_empty() {
            return 0xFF;
        }
        let off = (addr as usize) & 0xF_FFFF;
        if off < self.p_rom.len() { self.p_rom[off] } else { self.p_rom[off % self.p_rom.len()] }
    }

    #[inline(always)]
    fn read_p_fixed_word(&self, addr: u32) -> u16 {
        let len = self.p_rom.len();
        if len < 2 {
            return 0xFFFF;
        }
        let off = (addr as usize) & 0xF_FFFE;
        let idx = if off + 1 < len { off } else { off % len };
        if idx + 1 < len {
            u16::from_be_bytes([self.p_rom[idx], self.p_rom[idx + 1]])
        } else {
            0xFFFF
        }
    }

    #[inline(always)]
    fn read_p_bank_byte(&self, off_in_bank: u32) -> u8 {
        let len = self.p_rom.len();
        if len == 0 {
            return 0xFF;
        }
        let off = self.p_bank_offset + ((off_in_bank as usize) & 0xF_FFFF);
        self.p_rom[if off < len { off } else { off % len }]
    }

    #[inline(always)]
    fn read_p_bank_word(&self, off_in_bank: u32) -> u16 {
        let len = self.p_rom.len();
        if len < 2 {
            return 0xFFFF;
        }
        let off = self.p_bank_offset + ((off_in_bank as usize) & 0xF_FFFE);
        let idx = if off + 1 < len { off } else { off % len };
        if idx + 1 < len {
            u16::from_be_bytes([self.p_rom[idx], self.p_rom[idx + 1]])
        } else {
            0xFFFF
        }
    }

    #[inline(always)]
    fn read_bios_byte(&self, off: u32) -> u8 {
        if self.bios_rom.is_empty() {
            return 0xFF;
        }
        self.bios_rom[(off as usize) % self.bios_rom.len()]
    }

    #[inline(always)]
    fn read_bios_word(&self, off: u32) -> u16 {
        let hi = self.read_bios_byte(off);
        let lo = self.read_bios_byte(off.wrapping_add(1));
        u16::from_be_bytes([hi, lo])
    }

    /// True when `$000000..=$00007F` should return BIOS exception vectors.
    ///
    /// During built-in open-source BIOS `USER(0)` (`BIOS_USER_REQUEST == 0`), keeping
    /// BIOS vectors mapped ensures VBlank routes to `SYSTEM_INT1` (which does not kick
    /// the watchdog during init) even if a cartridge sets `BIOS_SYSTEM_MODE` bit 7 early
    /// before entering its hardware watchdog self-test (e.g. Garou: Mark of the Wolves).
    #[inline(always)]
    fn use_bios_vectors(&self) -> bool {
        self.bios_vectors || (!self.custom_bios && self.work_ram[0xFDAE] == 0)
    }

    fn peek_byte_68k(&self, addr: u32) -> u8 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x00_0000..=0x00_007F if self.use_bios_vectors() => self.read_bios_byte(a),
            0x00_0000..=0x0F_FFFF => self.read_p_fixed_byte(a),
            0x10_0000..=0x1F_FFFF => self.work_ram[(a as usize) & 0xFFFF],
            0x20_0000..=0x2F_FFFF => self.read_p_bank_byte(a & 0xF_FFFF),
            0xC0_0000..=0xCF_FFFF => self.read_bios_byte(a - 0xC0_0000),
            0xD0_0000..=0xDF_FFFF => self.mvs_sram[(a as usize) & 0xFFFF],
            _ => 0xFF,
        }
    }

    fn peek_word_68k(&self, addr: u32) -> u16 {
        let hi = self.peek_byte_68k(addr);
        let lo = self.peek_byte_68k(addr.wrapping_add(1));
        u16::from_be_bytes([hi, lo])
    }

    fn peek_long_68k(&self, addr: u32) -> u32 {
        let hi = self.peek_word_68k(addr);
        let lo = self.peek_word_68k(addr.wrapping_add(2));
        (u32::from(hi) << 16) | u32::from(lo)
    }

    fn poke_byte_68k(&mut self, addr: u32, val: u8) {
        let a = addr & 0x00FF_FFFF;
        if (0x10_0000..0x20_0000).contains(&a) {
            self.work_ram[(a as usize) & 0xFFFF] = val;
        }
    }

    fn poke_long_68k(&mut self, addr: u32, val: u32) {
        let a = addr & 0x00FF_FFFF;
        for (i, b) in val.to_be_bytes().into_iter().enumerate() {
            self.poke_byte_68k(a.wrapping_add(i as u32), b);
        }
    }

    fn read_dip_switches(&self) -> u8 {
        let mut dips = 0xFFu8;
        dips &= !(self.config.dip_a | self.input.dip_a);
        if self.config.free_play {
            dips &= !0x40; // Hardware DIP 7 (bit 6, active-low) = Free Play
        }
        if self.input.service_active
            || self.input.pads[0].has(ArcadePad::TEST)
            || self.input.pads[1].has(ArcadePad::TEST)
        {
            dips &= !0x01; // Hardware DIP 1 (bit 0, active-low) = Setting Mode
        }
        dips
    }

    fn read_systype(&self) -> u8 {
        let mut v = 0xFFu8;
        if self.input.service_active
            || self.input.pads[0].has(ArcadePad::TEST)
            || self.input.pads[1].has(ArcadePad::TEST)
        {
            v &= !0x80; // Bit 7 active-low = Test switch
        }
        v
    }

    fn read_status_a(&self) -> u8 {
        let mut v = 0x3Fu8;
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) || self.input.pads[1].has(ArcadePad::SERVICE)
        {
            v &= !0x04;
        }
        if self.rtc.data_out {
            v |= 0x80;
        }
        if self.rtc.tp {
            v |= 0x40;
        }
        v
    }

    fn read_status_b(&self) -> u8 {
        // Bit 7: 1 = MVS. Bits 5..4: 00 = memory card inserted.
        // Bits 3..0: P2 Select, P2 Start, P1 Select, P1 Start (active-low).
        let mut v = 0x8Fu8;
        if self.input.pads[0].has(ArcadePad::START) {
            v &= !0x01;
        }
        if self.input.pads[1].has(ArcadePad::START) {
            v &= !0x04;
        }
        v
    }

    fn write_system_latch(&mut self, addr: u32) {
        match addr & 0x1E {
            0x00 => self.lspc.shadow = false,       // $3A0001 REG_NOSHADOW
            0x10 => self.lspc.shadow = true,        // $3A0011 REG_SHADOW
            0x02 => self.bios_vectors = true,       // $3A0003 REG_SWPBIOS
            0x12 => self.bios_vectors = false,      // $3A0013 REG_SWPROM
            0x04 => self.card_lock1 = false,        // $3A0005 REG_CRDUNLOCK1
            0x14 => self.card_lock1 = true,         // $3A0015 REG_CRDLOCK1
            0x06 => self.card_lock2 = true,         // $3A0007 REG_CRDLOCK2
            0x16 => self.card_lock2 = false,        // $3A0017 REG_CRDUNLOCK2
            0x0A => self.lspc.use_bios_fix = true,  // $3A000B REG_BRDFIX
            0x1A => self.lspc.use_bios_fix = false, // $3A001B REG_CRTFIX
            0x0C => self.sram_locked = true,        // $3A000D REG_SRAMLOCK
            0x1C => self.sram_locked = false,       // $3A001D REG_SRAMUNLOCK
            0x0E => self.lspc.palette_bank = 1,     // $3A000F REG_PALBANK1
            0x1E => self.lspc.palette_bank = 0,     // $3A001F REG_PALBANK0
            _ => {}
        }
    }

    fn finish_scanline(&mut self, render_video: bool, render_audio: bool) {
        // 1. Run Z80 for one scanline (256 cycles at 4 MHz).
        let mut z80 = std::mem::take(&mut self.z80);
        let target = z80.cycles() + Z80_CYCLES_PER_LINE;
        {
            let mut zbus = Z80View { board: self };
            z80.run(&mut zbus, target);
        }
        self.z80 = z80;

        // 2. Render LSPC2 scanline and advance VBlank / raster timer IRQs.
        let cur_line = self.lspc.scanline;
        if render_video {
            let use_bios_fix = self.lspc.use_bios_fix;
            let use_banked_fix =
                self.fix_bank_type != 0 && !use_bios_fix && self.s_rom.len() > 0x2_0000;
            if use_banked_fix {
                let prev_fix = self.lspc.fix_enabled;
                self.lspc.fix_enabled = false;
                self.lspc.step_scanline_packed(&self.c_tiles, &self.s_rom);
                self.lspc.fix_enabled = prev_fix;
                if (FIRST_VISIBLE_SCANLINE..LAST_VISIBLE_SCANLINE).contains(&cur_line) {
                    let y = (cur_line - FIRST_VISIBLE_SCANLINE) as usize;
                    let row_start = y * SCREEN_WIDTH * 4;
                    let row_end = row_start + SCREEN_WIDTH * 4;
                    self.banked_fb[row_start..row_end]
                        .copy_from_slice(&self.lspc.framebuffer()[row_start..row_end]);
                    if prev_fix && self.lspc.video_enabled {
                        render_banked_fix_line(
                            y,
                            &mut self.banked_fb[row_start..row_end],
                            &self.lspc.vram_low,
                            &self.s_rom,
                            self.fix_bank_type,
                            &self.lspc.palette_ram[usize::from(self.lspc.palette_bank & 1)],
                            self.lspc.shadow,
                        );
                    }
                }
            } else {
                let s_tiles: &[u8] = if use_bios_fix || self.s_rom.is_empty() {
                    &self.sfix_rom
                } else {
                    &self.s_rom
                };
                self.lspc.step_scanline_packed(&self.c_tiles, s_tiles);
                if self.fix_bank_type != 0
                    && (FIRST_VISIBLE_SCANLINE..LAST_VISIBLE_SCANLINE).contains(&cur_line)
                {
                    let y = (cur_line - FIRST_VISIBLE_SCANLINE) as usize;
                    let row_start = y * SCREEN_WIDTH * 4;
                    let row_end = row_start + SCREEN_WIDTH * 4;
                    self.banked_fb[row_start..row_end]
                        .copy_from_slice(&self.lspc.framebuffer()[row_start..row_end]);
                }
            }
        } else {
            self.lspc.step_scanline(&[], &[]);
        }

        if self.lspc.vblank_irq_pending || self.lspc.timer_irq_pending {
            self.m68k.invalidate_irq_cache();
        }

        // 3. Advance YM2610 at its exact native 55,555.56 Hz rate (216 12 MHz cycles/sample).
        self.ym_cycle_rem += M68K_CYCLES_PER_LINE;
        let fm_samples = (self.ym_cycle_rem / 216) as u32;
        self.ym_cycle_rem %= 216;

        if render_audio {
            for _ in 0..fm_samples {
                let (yl, yr) = self.ym.step_sample(&self.v_rom_a, &self.v_rom_b);
                self.ym_buf.push(yl);
                self.ym_buf.push(yr);
            }
        } else {
            self.ym.step_timers_only(fm_samples);
        }

        // 4. Advance cycle-accurate hardware watchdog timer.
        if self.watchdog_armed {
            self.watchdog_cycles = self.watchdog_cycles.saturating_add(M68K_CYCLES_PER_LINE);
            if self.watchdog_cycles >= WATCHDOG_CYCLES_68K {
                self.watchdog_cycles = 0;
                self.bios_vectors = true;
                self.p_bank_offset = 0x10_0000;
                let mut cpu = std::mem::take(&mut self.m68k);
                {
                    let mut bus = M68kView { board: self };
                    cpu.reset(&mut bus);
                }
                self.m68k = cpu;
            }
        }
    }

    /// Built-in BIOS service handler (`TRAP #15` inside `forge-ng-bios`).
    fn handle_builtin_bios_service(&mut self) {
        let code = self.m68k.d[7] as u16;
        match code {
            cd_svc::MESS_OUT => self.execute_mess_out(),
            cd_svc::READ_CALENDAR => {
                let cal = self.rtc.bcd_calendar();
                for (i, &b) in cal.iter().enumerate() {
                    self.poke_byte_68k(0x0010_FDD2 + i as u32, b);
                }
            }
            cd_svc::CARD_OP => self.execute_card_op(),
            cd_svc::APPLY_SOFT_DIPS => self.apply_soft_dip_overrides(),
            _ => {}
        }
    }

    fn execute_card_op(&mut self) {
        const BIOS_CARD_COMMAND: u32 = 0x0010_FDC4;
        const BIOS_CARD_ANSWER: u32 = 0x0010_FDC6;
        const BIOS_CARD_START: u32 = 0x0010_FDC8;
        const BIOS_CARD_SIZE: u32 = 0x0010_FDCC;
        const BIOS_CARD_FCB: u32 = 0x0010_FDCE;
        const BIOS_CARD_SUB: u32 = 0x0010_FDD0;

        let cmd = self.peek_byte_68k(BIOS_CARD_COMMAND);
        let formatted = &self.memcard[0..7] == b"NEO-GEO";
        let answer: u8 = match cmd {
            0 => {
                self.memcard.fill(0);
                self.memcard[0..7].copy_from_slice(b"NEO-GEO");
                self.memcard[7] = 0x10;
                0x00
            }
            _ if !formatted => 0x81,
            1 => {
                let fcb = self.peek_word_68k(BIOS_CARD_FCB);
                let sub = self.peek_byte_68k(BIOS_CARD_SUB);
                if self.find_memcard_slot(fcb, sub).is_some() { 0x00 } else { 0x82 }
            }
            2 => {
                let fcb = self.peek_word_68k(BIOS_CARD_FCB);
                let sub = self.peek_byte_68k(BIOS_CARD_SUB);
                let dst = self.peek_long_68k(BIOS_CARD_START) & 0x00FF_FFFF;
                let size = usize::from(self.peek_word_68k(BIOS_CARD_SIZE)).min(64);
                if let Some(slot) = self.find_memcard_slot(fcb, sub) {
                    let base = 0x0100 + slot * 64;
                    for i in 0..size {
                        let b = self.memcard[base + i];
                        self.poke_byte_68k(dst.wrapping_add(i as u32), b);
                    }
                    0x00
                } else {
                    0x82
                }
            }
            3 => {
                let fcb = self.peek_word_68k(BIOS_CARD_FCB);
                let sub = self.peek_byte_68k(BIOS_CARD_SUB);
                let src = self.peek_long_68k(BIOS_CARD_START) & 0x00FF_FFFF;
                let size = usize::from(self.peek_word_68k(BIOS_CARD_SIZE)).min(64);
                let slot =
                    self.find_memcard_slot(fcb, sub).or_else(|| self.find_free_memcard_slot());
                if let Some(slot) = slot {
                    let dir = 0x0040 + slot * 4;
                    let [hi, lo] = fcb.to_be_bytes();
                    self.memcard[dir] = hi;
                    self.memcard[dir + 1] = lo;
                    self.memcard[dir + 2] = sub;
                    self.memcard[dir + 3] = 1;
                    let base = 0x0100 + slot * 64;
                    for i in 0..size {
                        self.memcard[base + i] = self.peek_byte_68k(src.wrapping_add(i as u32));
                    }
                    0x00
                } else {
                    0x84
                }
            }
            4 => {
                let fcb = self.peek_word_68k(BIOS_CARD_FCB);
                let sub = self.peek_byte_68k(BIOS_CARD_SUB);
                if let Some(slot) = self.find_memcard_slot(fcb, sub) {
                    let dir = 0x0040 + slot * 4;
                    self.memcard[dir..dir + 4].fill(0);
                    0x00
                } else {
                    0x82
                }
            }
            5..=7 => 0x00,
            _ => 0x80,
        };
        self.poke_byte_68k(BIOS_CARD_ANSWER, answer);
    }

    fn find_memcard_slot(&self, fcb: u16, sub: u8) -> Option<usize> {
        for slot in 0..28usize {
            let dir = 0x0040 + slot * 4;
            if self.memcard[dir + 3] != 0
                && u16::from_be_bytes([self.memcard[dir], self.memcard[dir + 1]]) == fcb
                && self.memcard[dir + 2] == sub
            {
                return Some(slot);
            }
        }
        None
    }

    fn find_free_memcard_slot(&self) -> Option<usize> {
        (0..28usize).find(|&slot| self.memcard[0x0040 + slot * 4 + 3] == 0)
    }

    fn apply_soft_dip_overrides(&mut self) {
        let level: usize = match self.config.difficulty {
            Difficulty::Default => return,
            Difficulty::Easiest => 0,
            Difficulty::Easy => 2,
            Difficulty::Normal => 3,
            Difficulty::Hard => 5,
            Difficulty::Hardest => 7,
        };
        let dip_ptr_addr: u32 = match self.config.region {
            Region::Japan => 0x0000_0116,
            Region::Europe => 0x0000_011E,
            Region::Auto | Region::World | Region::Usa => 0x0000_011A,
        };
        let dip_ptr = self.peek_long_68k(dip_ptr_addr) & 0x00FF_FFFF;
        if dip_ptr == 0 || dip_ptr >= 0x0020_0000 {
            return;
        }
        let mut str_ptr = dip_ptr.wrapping_add(32);
        for slot in 0..10u32 {
            let raw = self.peek_byte_68k(dip_ptr.wrapping_add(22 + slot));
            let count = usize::from(raw & 0x0F);
            if count == 0 {
                continue;
            }
            let option_label = self.read_ascii_12(str_ptr);
            str_ptr = str_ptr.wrapping_add(12);
            let mut choices = Vec::with_capacity(count);
            for _ in 0..count {
                choices.push(self.read_ascii_12(str_ptr));
                str_ptr = str_ptr.wrapping_add(12);
            }
            if option_label.contains("DIFFICULT") || option_label.contains("LEVEL") {
                let digit = char::from(b'1' + (level as u8));
                let chosen = choices
                    .iter()
                    .position(|c| c.contains(digit))
                    .unwrap_or_else(|| level.min(count - 1));
                self.poke_byte_68k(0x0010_FD8A + slot, chosen as u8);
            }
        }
    }

    fn read_ascii_12(&self, addr: u32) -> String {
        let mut s = String::with_capacity(12);
        for i in 0..12u32 {
            let b = self.peek_byte_68k(addr.wrapping_add(i));
            if (0x20..0x7F).contains(&b) {
                s.push((b as char).to_ascii_uppercase());
            } else {
                s.push(' ');
            }
        }
        s
    }

    fn execute_mess_out(&mut self) {
        const BIOS_MESS_POINT: u32 = 0x0010_FDBE;
        const BIOS_MESS_BUSY: u32 = 0x0010_FDC2;
        const BIOS_MESS_BUFFER: u32 = 0x0010_FF00;

        if self.peek_byte_68k(BIOS_MESS_BUSY) != 0 {
            return;
        }
        let end_ptr = self.peek_long_68k(BIOS_MESS_POINT);
        if !(BIOS_MESS_BUFFER..=0x0011_0000).contains(&end_ptr) {
            self.poke_long_68k(BIOS_MESS_POINT, BIOS_MESS_BUFFER);
            return;
        }
        if end_ptr == BIOS_MESS_BUFFER {
            return;
        }

        let mut buf_ptr = BIOS_MESS_BUFFER;
        let mut guard = 0usize;
        while buf_ptr + 4 <= end_ptr && guard < 256 {
            guard += 1;
            let entry = self.peek_long_68k(buf_ptr);
            buf_ptr = buf_ptr.wrapping_add(4);
            if entry == 0 {
                self.run_mess_list(&mut buf_ptr, end_ptr);
            } else {
                let mut list_ptr = entry & 0x00FF_FFFF;
                self.run_mess_list(&mut list_ptr, 0x0100_0000);
            }
        }
        self.poke_long_68k(BIOS_MESS_POINT, BIOS_MESS_BUFFER);
    }

    fn run_mess_list(&mut self, pc: &mut u32, limit: u32) {
        let mut is_word = false;
        let mut has_len = false;
        let mut upper_byte: u8 = 0;
        let mut end_or_len: u16 = 0x00FF;
        let mut vram_addr: u16 = 0x7000;
        let mut data_ptr: u32 = 0;
        let mut call_stack: Vec<u32> = Vec::new();
        let mut ops = 0usize;

        while *pc + 2 <= limit && ops < 4096 {
            ops += 1;
            let cmd = self.peek_word_68k(*pc);
            *pc = pc.wrapping_add(2);
            let hi = (cmd >> 8) as u8;
            let op = (cmd & 0x0F) as u8;

            match op {
                0x0 => break,
                0x1 => {
                    is_word = (cmd & 0x0200) != 0;
                    has_len = (cmd & 0x0100) != 0;
                    let param = self.peek_word_68k(*pc);
                    *pc = pc.wrapping_add(2);
                    if is_word {
                        end_or_len = param;
                    } else {
                        upper_byte = (param >> 8) as u8;
                        end_or_len = param & 0x00FF;
                    }
                }
                0x2 => {
                    let inc = i16::from(hi as i8) as u16;
                    self.lspc.write_register(0x3C_0004, inc);
                }
                0x3 => {
                    vram_addr = self.peek_word_68k(*pc);
                    *pc = pc.wrapping_add(2);
                    self.lspc.write_register(0x3C_0000, vram_addr);
                }
                0x4 => {
                    data_ptr = self.peek_long_68k(*pc) & 0x00FF_FFFF;
                    *pc = pc.wrapping_add(4);
                    self.mess_emit_stream(&mut data_ptr, is_word, has_len, upper_byte, end_or_len);
                }
                0x5 => {
                    let delta = self.peek_word_68k(*pc);
                    *pc = pc.wrapping_add(2);
                    vram_addr = vram_addr.wrapping_add(delta);
                    self.lspc.write_register(0x3C_0000, vram_addr);
                }
                0x6 => {
                    self.mess_emit_stream(&mut data_ptr, is_word, has_len, upper_byte, end_or_len);
                }
                0x7 => {
                    self.mess_emit_stream(pc, is_word, has_len, upper_byte, end_or_len);
                    if *pc & 1 != 0 {
                        *pc = pc.wrapping_add(1);
                    }
                }
                0x8 | 0x9 => {
                    self.lspc.write_register(0x3C_0004, 0x0020);
                    let top_hi = u16::from(hi) << 8;
                    let bot_hi = u16::from((hi & 0xF0) | ((hi.wrapping_add(1)) & 0x0F)) << 8;
                    let mut col_addr = vram_addr;
                    for _ in 0..256 {
                        let b = self.peek_byte_68k(*pc);
                        *pc = pc.wrapping_add(1);
                        if b == 0xFF {
                            break;
                        }
                        self.lspc.write_register(0x3C_0000, col_addr);
                        self.lspc.write_register(0x3C_0002, top_hi | u16::from(b));
                        self.lspc.write_register(0x3C_0000, col_addr.wrapping_add(1));
                        self.lspc.write_register(0x3C_0002, bot_hi | u16::from(b));
                        col_addr = col_addr.wrapping_add(0x0020);
                    }
                    if *pc & 1 != 0 {
                        *pc = pc.wrapping_add(1);
                    }
                }
                0xA => {
                    let sub = self.peek_long_68k(*pc) & 0x00FF_FFFF;
                    *pc = pc.wrapping_add(4);
                    if call_stack.len() < 8 {
                        call_stack.push(*pc);
                        *pc = sub;
                    }
                }
                0xB => {
                    if let Some(ret) = call_stack.pop() {
                        *pc = ret;
                    } else {
                        break;
                    }
                }
                0xC => {
                    let word = self.peek_word_68k(*pc);
                    *pc = pc.wrapping_add(2);
                    for _ in 0..usize::from(hi) {
                        self.lspc.write_register(0x3C_0002, word);
                    }
                }
                0xD => {
                    let mut word = self.peek_word_68k(*pc);
                    *pc = pc.wrapping_add(2);
                    for _ in 0..usize::from(hi) {
                        self.lspc.write_register(0x3C_0002, word);
                        word = (word & 0xFF00) | (word.wrapping_add(1) & 0x00FF);
                    }
                }
                _ => break,
            }
        }
    }

    fn mess_emit_stream(
        &mut self,
        src: &mut u32,
        is_word: bool,
        has_len: bool,
        upper_byte: u8,
        end_or_len: u16,
    ) {
        let max_items = if has_len { usize::from(end_or_len) } else { 1024 };
        for _ in 0..max_items {
            if is_word {
                let w = self.peek_word_68k(*src);
                *src = src.wrapping_add(2);
                if !has_len && w == end_or_len {
                    break;
                }
                self.lspc.write_register(0x3C_0002, w);
            } else {
                let b = self.peek_byte_68k(*src);
                *src = src.wrapping_add(1);
                if !has_len && u16::from(b) == end_or_len {
                    break;
                }
                let w = (u16::from(upper_byte) << 8) | u16::from(b);
                self.lspc.write_register(0x3C_0002, w);
            }
        }
    }

    fn update_standard_p_bank(&mut self, val: u8) {
        let extra_banks = self.p_rom.len().saturating_sub(0x10_0000) / 0x10_0000;
        if extra_banks > 0 {
            let idx = usize::from(val) % extra_banks;
            self.p_bank_offset = (idx + 1) * 0x10_0000;
        }
    }
}

impl ArcadeDriver for NeoGeoBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let chip = match self.scheme {
            CartScheme::Standard => "Standard MVS",
            CartScheme::Vliner => "V-Liner Cart SRAM",
            CartScheme::FatFury2 => "PRO-CT0",
            CartScheme::Kof98 => "PROGSF1",
            CartScheme::MslugX => "PROGEOP",
            CartScheme::Sbp => "SBP",
            CartScheme::Kog => "KOG",
            CartScheme::Cmc42 { .. } => "CMC42",
            CartScheme::Cmc50 { .. } => "CMC50",
            CartScheme::Sma(_) => "SMA + CMC",
            CartScheme::Pcm2(_) => "CMC50 + PCM2",
            CartScheme::Kof2002(_) => "CMC50 + PCM2",
            CartScheme::Pvc(_) => "PVC + CMC50 + PCM2",
            CartScheme::NeoPcbMs5 | CartScheme::NeoPcbSvc | CartScheme::NeoPcbKf2k3 => {
                "NEO-MVH JAMMA PCB"
            }
            CartScheme::Boot(_) => "MVS Bootleg",
        };
        format!("SNK Neo Geo MVS (MC68000 12 MHz, Z80 4 MHz, YM2610, LSPC2, {chip})")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.input = *input;
        self.ym_buf.clear();
        self.frame_m68k_start = self.m68k.cycles();
        self.next_line_cycle = self.frame_m68k_start + self.m68k_cycles_per_line;
        let frame_end =
            self.frame_m68k_start + self.m68k_cycles_per_line * u64::from(SCANLINES_PER_FRAME);
        let custom_bios = self.custom_bios;

        while self.m68k.cycles() < frame_end {
            let line_end = self.next_line_cycle.min(frame_end);
            let mut cpu = std::mem::take(&mut self.m68k);
            while cpu.cycles() < line_end {
                if !custom_bios && (0x00C0_0000..0x00C8_0000).contains(&cpu.pc) {
                    let op = self.peek_word_68k(cpu.pc);
                    if op == 0x4E4F {
                        cpu.pc = cpu.pc.wrapping_add(2);
                        self.m68k = cpu;
                        self.handle_builtin_bios_service();
                        self.m68k.set_cycles(self.m68k.cycles() + 34);
                        cpu = std::mem::take(&mut self.m68k);
                        if cpu.cycles() >= frame_end {
                            break;
                        }
                        continue;
                    }
                    let mut bus = M68kView { board: self };
                    cpu.step(&mut bus);
                } else {
                    let mut bus = M68kView { board: self };
                    cpu.run_while(&mut bus, line_end, |c| {
                        custom_bios || !(0x00C0_0000..0x00C8_0000).contains(&c.pc)
                    });
                }
            }
            self.m68k = cpu;

            while self.m68k.cycles() >= self.next_line_cycle {
                self.finish_scanline(render_video, render_audio);
                self.next_line_cycle += self.m68k_cycles_per_line;
            }
        }

        // Linearly resample native 55,555.56 Hz YM2610 stereo buffer to 44,100 Hz.
        let frame_m68k_cycles = M68K_CYCLES_PER_LINE * u64::from(SCANLINES_PER_FRAME);
        self.audio_sample_rem += frame_m68k_cycles * u64::from(AUDIO_SAMPLE_RATE);
        let out_frames = (self.audio_sample_rem / M68K_CLOCK_HZ) as usize;
        self.audio_sample_rem %= M68K_CLOCK_HZ;
        if render_audio {
            self.audio_mixer.begin_frame(out_frames);
            self.audio_mixer.mix_resampled_stereo(&self.ym_buf, route(0.98, 1.0));
            let _ = self.audio_mixer.finish_frame(false);
        } else {
            self.audio_mixer.begin_frame(0);
            let _ = self.audio_mixer.finish_frame(false);
        }

        self.rtc.step_frame();
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.z80_ram.fill(0);
        self.prot.reset();
        self.lspc.reset();
        self.ym.reset();
        self.bios_vectors = true;
        self.sram_locked = true;
        self.card_lock1 = true;
        self.card_lock2 = true;
        self.card_bank = 0;
        self.p_bank_offset = 0x10_0000;
        self.z80_banks = [0x1E, 0x0E, 0x06, 0x02];
        self.sound_cmd = 0;
        self.sound_reply = 0;
        self.z80_nmi_enabled = false;
        self.z80_nmi_pending = false;
        self.cold_boot_irq = false;
        self.watchdog_cycles = 0;
        self.watchdog_armed = false;
        self.ym_cycle_rem = 0;
        self.audio_sample_rem = 0;
        self.ym_buf.clear();
        self.audio_mixer.reset();
        self.banked_fb.fill(0);

        self.z80 = crate::z80::power_on();
        self.m68k = M68kCpu::new();
        let mut cpu = std::mem::take(&mut self.m68k);
        {
            let mut bus = M68kView { board: self };
            cpu.reset(&mut bus);
        }
        self.m68k = cpu;
        self.frame_m68k_start = self.m68k.cycles();
        self.next_line_cycle = self.frame_m68k_start + self.m68k_cycles_per_line;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        let rgba = if self.fix_bank_type != 0 { &self.banked_fb } else { self.lspc.framebuffer() };
        VideoFrame { width: SCREEN_WIDTH as u32, height: SCREEN_HEIGHT as u32, rgba }
    }

    fn audio_sample_rate(&self) -> u32 {
        AUDIO_SAMPLE_RATE
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio_mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        let region_changed = config.region != self.config.region;
        self.config = *config;
        self.m68k_cycles_per_line = scaled_cycles_per_line(config.cpu_speed_percent);
        if region_changed && !self.custom_bios {
            self.rebuild_builtin_bios();
        }
    }

    fn fast_boot_frames(&self) -> usize {
        30
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"NGMV", 2, |io, v| {
            self.m68k.state(io);
            self.z80.state(io);
            self.lspc.state(io);
            self.ym.state(io);
            self.rtc.state(io);
            self.prot.state(io);
            self.work_ram.state(io);
            self.z80_ram.state(io);
            self.mvs_sram.state(io);
            self.memcard.state(io);
            self.bios_vectors.state(io);
            self.sram_locked.state(io);
            self.card_lock1.state(io);
            self.card_lock2.state(io);
            self.card_bank.state(io);
            let mut p_bank = self.p_bank_offset as u32;
            p_bank.state(io);
            if io.loading() {
                self.p_bank_offset = p_bank as usize;
            }
            self.z80_banks.state(io);
            self.sound_cmd.state(io);
            self.sound_reply.state(io);
            self.z80_nmi_enabled.state(io);
            self.z80_nmi_pending.state(io);
            self.cold_boot_irq.state(io);
            self.watchdog_cycles.state(io);
            self.watchdog_armed.state(io);
            self.frame_m68k_start.state(io);
            self.next_line_cycle.state(io);
            if v < 2 {
                let mut legacy_audio_phase: f64 = 0.0;
                legacy_audio_phase.state(io);
                self.audio_sample_rem = 0;
                self.audio_mixer.reset();
            }
            self.ym_cycle_rem.state(io);
            if v >= 2 {
                self.audio_sample_rem.state(io);
                self.audio_mixer.state(io);
            }
            if matches!(self.scheme, CartScheme::Boot(BootVariant::Kof10th)) {
                self.s_rom.state(io);
            }
            if io.loading() {
                self.m68k.invalidate_irq_cache();
                self.ym_buf.clear();
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&*self.mvs_sram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let len = data.len().min(self.mvs_sram.len());
        self.mvs_sram[..len].copy_from_slice(&data[..len]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut *self.work_ram)
    }

    fn set_firmware_override(&mut self, mut bytes: Vec<u8>) {
        if bytes.len() >= 4 && bytes[0] == 0x10 && bytes[1] == 0x00 {
            for pair in bytes.as_chunks_mut::<2>().0 {
                pair.swap(0, 1);
            }
        }
        self.bios_rom = bytes.into();
        self.custom_bios = true;
        self.reset();
    }
}

/// Registry constructor for [`NeoGeoBoard`].
///
/// # Errors
/// Returns an error if the required `"maincpu"` ROM region is absent.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(NeoGeoBoard::new(rom_set, config)?))
}

fn region_to_bios_code(region: Region) -> u8 {
    match region {
        Region::Japan => 0,
        Region::Europe => 2,
        Region::Auto | Region::World | Region::Usa => 1,
    }
}

fn scaled_cycles_per_line(cpu_speed_percent: u32) -> u64 {
    let pct = u64::from(cpu_speed_percent.clamp(25, 800));
    (M68K_CYCLES_PER_LINE * pct / 100).max(192)
}

/// Overlay a banked fix-layer scanline (`FIX_BANKTYPE_GAROU` = 1, `FIX_BANKTYPE_KOF2000` = 2)
/// onto a 320-pixel RGBA8888 scanline buffer.
fn render_banked_fix_line(
    y: usize,
    row_out: &mut [u8],
    vram_low: &[u16; 0x8000],
    s_tiles: &[u8],
    bank_type: u8,
    palette_words: &[u16; 0x1000],
    shadow: bool,
) {
    let s_len = s_tiles.len();
    if s_len < 32 {
        return;
    }
    let addr_mask = s_len - 1;
    let is_pow2 = s_len.is_power_of_two();
    let tile_y = (y >> 3) + 2;
    let py = y & 7;

    let mut garou_offsets = [0usize; 34];
    if bank_type == 1 {
        let mut bank = 0usize;
        let mut k = 0usize;
        let mut gy = 0usize;
        while gy < 32 && 0x7580 + k < vram_low.len() {
            if vram_low[0x7500 + k] == 0x0200 && (vram_low[0x7580 + k] & 0xFF00) == 0xFF00 {
                bank = usize::from(vram_low[0x7580 + k] & 3);
                garou_offsets[gy] = bank;
                gy += 1;
            }
            garou_offsets[gy] = bank;
            gy += 1;
            k += 2;
        }
    }

    // Fix layer uses only the first 16 palettes (256 colors).
    let mut fix_pal = [[0u8; 4]; 256];
    for (i, slot) in fix_pal.iter_mut().enumerate() {
        *slot = neo_color_to_rgba(palette_words[i], shadow);
    }

    let row_px = row_out.as_chunks_mut::<4>().0;
    for tile_x in 0..40usize {
        let entry = vram_low[0x7000 + tile_x * 32 + tile_y];
        let mut code = usize::from(entry & 0x0FFF);
        if bank_type == 1 {
            code += 0x1000 * (garou_offsets[(tile_y.wrapping_sub(2)) & 31] ^ 3);
        } else if bank_type == 2 {
            let v_idx = 0x7500 + ((tile_y.wrapping_sub(1)) & 31) + 32 * (tile_x / 6);
            let shift = (5 - (tile_x % 6)) * 2;
            let bank = (usize::from(vram_low[v_idx] >> shift) & 3) ^ 3;
            code += 0x1000 * bank;
        }

        let raw_off = (code << 5) | py;
        let base = if is_pow2 { raw_off & addr_mask } else { raw_off % s_len };
        if base + 24 >= s_len {
            continue;
        }
        let b0 = s_tiles[base + 16];
        let b1 = s_tiles[base + 24];
        let b2 = s_tiles[base];
        let b3 = s_tiles[base + 8];
        if (b0 | b1 | b2 | b3) == 0 {
            continue;
        }
        let pal_base = usize::from(entry >> 12) * 16;
        let pal_slice = &fix_pal[pal_base..pal_base + 16];
        let dst = &mut row_px[tile_x * 8..tile_x * 8 + 8];
        let l0 = usize::from(b0 & 0x0F);
        let r0 = usize::from(b0 >> 4);
        let l1 = usize::from(b1 & 0x0F);
        let r1 = usize::from(b1 >> 4);
        let l2 = usize::from(b2 & 0x0F);
        let r2 = usize::from(b2 >> 4);
        let l3 = usize::from(b3 & 0x0F);
        let r3 = usize::from(b3 >> 4);
        if l0 != 0 {
            dst[0] = pal_slice[l0];
        }
        if r0 != 0 {
            dst[1] = pal_slice[r0];
        }
        if l1 != 0 {
            dst[2] = pal_slice[l1];
        }
        if r1 != 0 {
            dst[3] = pal_slice[r1];
        }
        if l2 != 0 {
            dst[4] = pal_slice[l2];
        }
        if r2 != 0 {
            dst[5] = pal_slice[r2];
        }
        if l3 != 0 {
            dst[6] = pal_slice[l3];
        }
        if r3 != 0 {
            dst[7] = pal_slice[r3];
        }
    }
}

// ============================================================================
// MC68000 Bus Adapter
// ============================================================================

struct M68kView<'a> {
    board: &'a mut NeoGeoBoard,
}

impl M68kView<'_> {
    fn read_bank_prot_word(&mut self, a: u32) -> Option<u16> {
        let p_rom = &self.board.p_rom;
        let work_ram = &self.board.work_ram;
        let read_byte = |addr: u32| -> u8 {
            let masked = addr & 0x00FF_FFFF;
            if masked < 0x10_0000 {
                if p_rom.is_empty() { 0xFF } else { p_rom[(masked as usize) % p_rom.len()] }
            } else if masked < 0x20_0000 {
                work_ram[(masked as usize) & 0xFFFF]
            } else {
                0xFF
            }
        };
        let read_word = |addr: u32| -> u16 {
            let hi = read_byte(addr);
            let lo = read_byte(addr.wrapping_add(1));
            u16::from_be_bytes([hi, lo])
        };
        self.board.prot.read_bank_word(a, read_byte, read_word)
    }

    fn read_byte_slow(&mut self, a: u32) -> u8 {
        match a {
            0x00_0000..=0x00_007F if self.board.use_bios_vectors() => self.board.read_bios_byte(a),
            0x00_0000..=0x0F_FFFF => {
                if let Some(w) = self.board.prot.read_lo_rom_word(a, &self.board.p_rom) {
                    if a & 1 == 0 { (w >> 8) as u8 } else { w as u8 }
                } else {
                    self.board.read_p_fixed_byte(a)
                }
            }
            0x20_0000..=0x2F_FFFF => {
                if let Some(w) = self.read_bank_prot_word(a) {
                    if a & 1 == 0 { (w >> 8) as u8 } else { w as u8 }
                } else {
                    self.board.read_p_bank_byte(a & 0xF_FFFF)
                }
            }
            0x30_0000..=0x31_FFFF => {
                if a & 1 == 0 {
                    !(self.board.input.pads[0].0 as u8)
                } else if (a & 0x80) != 0 {
                    self.board.read_systype()
                } else {
                    self.board.read_dip_switches()
                }
            }
            0x32_0000..=0x33_FFFF => {
                if a & 1 == 0 {
                    self.board.sound_reply
                } else {
                    self.board.read_status_a()
                }
            }
            0x34_0000..=0x35_FFFF => {
                if a & 1 == 0 {
                    !(self.board.input.pads[1].0 as u8)
                } else {
                    0xFF
                }
            }
            0x38_0000..=0x39_FFFF => {
                if a & 1 == 0 {
                    self.board.read_status_b()
                } else {
                    0xFF
                }
            }
            0x3C_0000..=0x3D_FFFF => {
                let w = self.board.lspc.read_register(a);
                if a & 1 == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x40_0000..=0x7F_FFFF => {
                let w = self.board.lspc.read_palette(((a >> 1) & 0x0FFF) as usize);
                if a & 1 == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x80_0000..=0xBF_FFFF => {
                if a & 1 != 0 {
                    self.board.memcard[((a >> 1) as usize) & 0x07FF]
                } else {
                    0xFF
                }
            }
            0xC0_0000..=0xCF_FFFF => self.board.read_bios_byte(a - 0xC0_0000),
            0xD0_0000..=0xDF_FFFF => self.board.mvs_sram[(a as usize) & 0xFFFF],
            _ => 0xFF,
        }
    }

    fn read_word_slow(&mut self, a: u32, at: u64) -> u16 {
        match a {
            0x00_0000..=0x00_007F if self.board.use_bios_vectors() => self.board.read_bios_word(a),
            0x00_0000..=0x0F_FFFF => {
                if let Some(w) = self.board.prot.read_lo_rom_word(a, &self.board.p_rom) {
                    w
                } else {
                    self.board.read_p_fixed_word(a)
                }
            }
            0x20_0000..=0x2F_FFFF => {
                if let Some(w) = self.read_bank_prot_word(a) {
                    w
                } else {
                    self.board.read_p_bank_word(a & 0xF_FFFE)
                }
            }
            0x3C_0000..=0x3D_FFFF => self.board.lspc.read_register(a),
            0x40_0000..=0x7F_FFFF => self.board.lspc.read_palette(((a >> 1) & 0x0FFF) as usize),
            0xC0_0000..=0xCF_FFFF => self.board.read_bios_word(a - 0xC0_0000),
            0xD0_0000..=0xDF_FFFF => {
                let o = (a as usize) & 0xFFFE;
                u16::from_be_bytes([self.board.mvs_sram[o], self.board.mvs_sram[o + 1]])
            }
            _ => {
                let hi = self.read_byte(a, at);
                let lo = self.read_byte(a + 1, at);
                u16::from_be_bytes([hi, lo])
            }
        }
    }

    fn write_byte_slow(&mut self, a: u32, val: u8) {
        match a {
            0x20_0000..=0x2F_FFFF => {
                let (word, mask) = if a & 1 == 0 {
                    (u16::from(val) << 8, 0xFF00)
                } else {
                    (u16::from(val), 0x00FF)
                };
                let new_bank = self.board.prot.write_word(a, word, mask, &mut self.board.s_rom);
                if let Some(off) = new_bank {
                    self.board.p_bank_offset = off as usize;
                } else if !self.board.prot.uses_custom_banking() && a >= 0x2F_FFF0 {
                    self.board.update_standard_p_bank(val);
                }
            }
            0x30_0000..=0x31_FFFF => {
                self.board.watchdog_cycles = 0;
                self.board.watchdog_armed = true;
            }
            0x32_0000..=0x33_FFFF => {
                if a & 1 == 0 {
                    self.board.sound_cmd = val;
                    if self.board.z80_nmi_enabled {
                        self.board.z80_nmi_pending = true;
                    }
                }
            }
            0x38_0000..=0x39_FFFF => match a & 0xFF {
                0x11 => self.board.card_bank = val & 7,
                0x51 => self.board.rtc.write_ctrl(val),
                _ => {}
            },
            0x3A_0000..=0x3B_FFFF => self.board.write_system_latch(a),
            0x3C_0000..=0x3D_FFFF => {
                let w = u16::from_be_bytes([val, val]);
                if (a & 0xE) == 0xC && (w & 0x01) != 0 {
                    self.board.cold_boot_irq = false;
                }
                self.board.lspc.write_register(a, w);
            }
            0x40_0000..=0x7F_FFFF => {
                let idx = ((a >> 1) & 0x0FFF) as usize;
                let mut w = self.board.lspc.read_palette(idx);
                if a & 1 == 0 {
                    w = (w & 0x00FF) | (u16::from(val) << 8);
                } else {
                    w = (w & 0xFF00) | u16::from(val);
                }
                self.board.lspc.write_palette(idx, w);
            }
            0x80_0000..=0xBF_FFFF => {
                if a & 1 != 0 && !self.board.card_lock1 && !self.board.card_lock2 {
                    self.board.memcard[((a >> 1) as usize) & 0x07FF] = val;
                }
            }
            0xD0_0000..=0xDF_FFFF if !self.board.sram_locked => {
                self.board.mvs_sram[(a as usize) & 0xFFFF] = val;
            }
            _ => {}
        }
    }

    fn write_word_slow(&mut self, a: u32, val: u16, at: u64) {
        match a {
            0x20_0000..=0x2F_FFFF => {
                let new_bank = self.board.prot.write_word(a, val, 0xFFFF, &mut self.board.s_rom);
                if let Some(off) = new_bank {
                    self.board.p_bank_offset = off as usize;
                } else if !self.board.prot.uses_custom_banking() && a >= 0x2F_FFF0 {
                    self.board.update_standard_p_bank(val as u8);
                }
            }
            0x3C_0000..=0x3D_FFFF => {
                if (a & 0xE) == 0xC && (val & 0x01) != 0 {
                    self.board.cold_boot_irq = false;
                }
                self.board.lspc.write_register(a, val);
            }
            0x40_0000..=0x7F_FFFF => {
                self.board.lspc.write_palette(((a >> 1) & 0x0FFF) as usize, val);
            }
            0xD0_0000..=0xDF_FFFF if !self.board.sram_locked => {
                let o = (a as usize) & 0xFFFE;
                let [hi, lo] = val.to_be_bytes();
                self.board.mvs_sram[o] = hi;
                self.board.mvs_sram[o + 1] = lo;
            }
            _ => {
                let [hi, lo] = val.to_be_bytes();
                self.write_byte(a, hi, at);
                self.write_byte(a + 1, lo, at);
            }
        }
    }
}

impl M68kBus for M68kView<'_> {
    #[inline(always)]
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if (0x10_0000..0x20_0000).contains(&a) {
            return self.board.work_ram[(a as usize) & 0xFFFF];
        }
        if matches!(self.board.prot, CartProt::None) {
            if (0x00_0080..0x10_0000).contains(&a) {
                return self.board.read_p_fixed_byte(a);
            }
            if (0x20_0000..0x30_0000).contains(&a) {
                return self.board.read_p_bank_byte(a & 0xF_FFFF);
            }
        }
        self.read_byte_slow(a)
    }

    #[inline(always)]
    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if (0x10_0000..0x20_0000).contains(&a) {
            let o = (a as usize) & 0xFFFE;
            return u16::from_be_bytes([self.board.work_ram[o], self.board.work_ram[o + 1]]);
        }
        if matches!(self.board.prot, CartProt::None) {
            if (0x00_0080..0x10_0000).contains(&a) {
                return self.board.read_p_fixed_word(a);
            }
            if (0x20_0000..0x30_0000).contains(&a) {
                return self.board.read_p_bank_word(a & 0xF_FFFE);
            }
        }
        self.read_word_slow(a, at)
    }

    #[inline(always)]
    fn fetch_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if a < 0x30_0000 {
            self.read_word(a, at)
        } else if (0xC0_0000..=0xCF_FFFF).contains(&a) {
            self.board.read_bios_word(a - 0xC0_0000)
        } else {
            self.read_word_slow(a, at)
        }
    }

    #[inline(always)]
    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x00FF_FFFF;
        if (0x10_0000..0x20_0000).contains(&a) {
            self.board.work_ram[(a as usize) & 0xFFFF] = val;
            return;
        }
        self.write_byte_slow(a, val);
    }

    #[inline(always)]
    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        let a = addr & 0x00FF_FFFE;
        if (0x10_0000..0x20_0000).contains(&a) {
            let o = (a as usize) & 0xFFFE;
            let [hi, lo] = val.to_be_bytes();
            self.board.work_ram[o] = hi;
            self.board.work_ram[o + 1] = lo;
            return;
        }
        self.write_word_slow(a, val, at);
    }

    #[inline(always)]
    fn ipl(&mut self, _at: u64) -> u8 {
        if self.board.cold_boot_irq {
            3
        } else if self.board.lspc.timer_irq_pending {
            2
        } else if self.board.lspc.vblank_irq_pending {
            1
        } else {
            0
        }
    }

    #[inline(always)]
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.ipl(at) != 0 { at } else { self.board.next_line_cycle }
    }

    #[inline(always)]
    fn write_byte_is_nop(&self, addr: u32, _val: u8) -> bool {
        (0x30_0000..=0x31_FFFF).contains(&addr)
            && self.board.watchdog_cycles == 0
            && self.board.watchdog_armed
    }
}

// ============================================================================
// Z80 Bus Adapter
// ============================================================================

struct Z80View<'a> {
    board: &'a mut NeoGeoBoard,
}

impl Z80Bus for Z80View<'_> {
    #[inline(always)]
    fn fetch(&mut self, addr: u16, at: u64) -> u8 {
        self.read(addr, at)
    }

    #[inline(always)]
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        if addr >= 0xF800 {
            return self.board.z80_ram[usize::from(addr - 0xF800)];
        }
        let rom: &[u8] = if self.board.lspc.use_bios_fix || self.board.m_rom.is_empty() {
            &self.board.sm1_rom
        } else {
            &self.board.m_rom
        };
        let len = rom.len();
        if len == 0 {
            return 0xFF;
        }
        let off = if addr < 0x8000 {
            usize::from(addr)
        } else if addr < 0xC000 {
            usize::from(self.board.z80_banks[3]) * 0x4000 + usize::from(addr & 0x3FFF)
        } else if addr < 0xE000 {
            usize::from(self.board.z80_banks[2]) * 0x2000 + usize::from(addr & 0x1FFF)
        } else if addr < 0xF000 {
            usize::from(self.board.z80_banks[1]) * 0x1000 + usize::from(addr & 0x0FFF)
        } else {
            usize::from(self.board.z80_banks[0]) * 0x0800 + usize::from(addr & 0x07FF)
        };
        rom[if off < len { off } else { off % len }]
    }

    #[inline(always)]
    fn write(&mut self, addr: u16, value: u8, _at: u64) {
        if addr >= 0xF800 {
            self.board.z80_ram[usize::from(addr - 0xF800)] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match (port & 0xFF) as u8 {
            0x00 => self.board.sound_cmd,
            0x04..=0x07 => self.board.ym.read_port((port & 3) as u8),
            lo if (lo & 0x0C) == 0x08 => {
                self.board.z80_banks[(lo & 3) as usize] = (port >> 8) as u8;
                0xFF
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match (port & 0xFF) as u8 {
            0x00 => {
                self.board.sound_cmd = 0;
                self.board.z80_nmi_pending = false;
            }
            0x04..=0x07 => self.board.ym.write_port((port & 3) as u8, value),
            0x08 => self.board.z80_nmi_enabled = true,
            0x0C => self.board.sound_reply = value,
            0x18 => self.board.z80_nmi_enabled = false,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.board.ym.irq()
    }

    #[inline(always)]
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.ym.irq() { at } else { u64::MAX }
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.board.z80_nmi_pending {
            self.board.z80_nmi_pending = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.board.z80_nmi_pending { at } else { u64::MAX }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cab_rom::{
        EmptyRomSource, Orientation, RomEntry, RomFlags, RomRegionDesc, ScreenSpec,
        build_stored_zip, load_rom_set,
    };

    static SYNTH_NG_REGIONS: &[RomRegionDesc] = &[RomRegionDesc {
        name: "maincpu",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "p1.bin",
            size: 0x8000,
            crc32: 0,
            offset: 0,
            flags: RomFlags::NONE,
        }],
    }];

    static SYNTH_NG_DESC: RomSetDesc = RomSetDesc {
        shortname: "ngsynth",
        parent: None,
        bios: None,
        description: "Synthetic Neo Geo Test",
        year: "1990",
        manufacturer: "SNK",
        driver_id: "neogeo",
        screen: ScreenSpec {
            width: 320,
            height: 224,
            refresh_hz: 59.1856,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: SYNTH_NG_REGIONS,
    };

    #[test]
    fn ym2610_native_stereo_buffer_resamples_deterministically_via_audio_mixer() {
        let zip = build_stored_zip(&[("p1.bin", &vec![0u8; 0x8000])]);
        let loaded = load_rom_set(&SYNTH_NG_DESC, &zip, &EmptyRomSource).expect("synthetic ng");

        let mut board = NeoGeoBoard::new(&loaded, &DriverConfig::default()).expect("neogeo board");
        // Program YM2610 SSG channel A tone directly to verify non-zero resampled stereo output.
        board.ym.write_port(0, 0x07);
        board.ym.write_port(1, 0x3E);
        board.ym.write_port(0, 0x00);
        board.ym.write_port(1, 0x40);
        board.ym.write_port(0, 0x08);
        board.ym.write_port(1, 0x0F);

        let input = FrameInput::default();
        board.step_frame(&input, false, true);

        // One Neo Geo frame = 264 * 768 = 202,752 12 MHz cycles:
        // YM2610 native samples = floor(202,752 / 216) = 938 stereo pairs (1,876 i16),
        // linearly resampled to floor(202,752 * 44,100 / 12,000,000) = 745 stereo frames (1,490 i16).
        assert_eq!(board.ym_buf.len(), 938 * 2);
        assert_eq!(board.audio_samples().len(), 745 * 2);
        let peak = board.audio_samples().iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        assert!(peak > 0, "expected active resampled YM2610 stereo audio");

        // Verify NGMV v2 savestate round-trip reproduces identical resampled audio.
        let mut save_io = StateIo::save();
        board.state(&mut save_io);
        let blob = save_io.into_bytes();

        board.step_frame(&input, false, true);
        let expected = board.audio_samples().to_vec();

        let mut load_io = StateIo::load(blob);
        board.state(&mut load_io);
        assert!(load_io.failed().is_none());
        board.step_frame(&input, false, true);
        assert_eq!(board.audio_samples(), expected.as_slice());
    }
}
