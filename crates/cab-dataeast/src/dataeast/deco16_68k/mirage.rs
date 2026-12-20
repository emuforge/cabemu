//! Mitchell / Data East Mirage Youjuu Mahjongden (`MT4001-2`) driver.
//!
//! Hardware:
//! - Main CPU: M68000 at `28 MHz / 2` (`14 MHz`)
//! - Video: DECO 56 / 141 dual playfield (`Deco16Ic`, DECO 56 encrypted GFX) + buffered DECO 52
//!   sprites (`DecoSpr`) + 15-bit `xBGR_555` palette (1024 entries)
//! - Sound: 2x OKIM6295 (`oki_bgm` at `2 MHz` banked with `ROM_CONTINUE` shuffle, `oki_sfx` at
//!   `1 MHz` banked, both pin 7 high)
//! - NVRAM: 93C46 16-bit serial EEPROM (`Eeprom93c46`)
//! - Input: 5-row Japanese Mahjong key matrix mapped cleanly to [`ArcadePad`]
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `mirage.cpp`, `shared/mahjong.cpp`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Palette};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use crate::cps1::eeprom::Eeprom93c46;
use crate::dataeast::shared::{
    Deco16Ic, Deco16Size, DecoScreen, DecoSpr, DecodedGfx, DrawFlags, deco56_decrypt_gfx,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    OkiChipRunner, frame_grid, read_rom_u8, read_rom_u16, read_word_ram, require_region,
    stereo_frames_per_video_frame, vblank_span, write_word_ram,
};

/// Registered driver ID for the `mirage` board family.
pub const DRIVER_ID: &str = "deco_mirage";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Mitchell / Data East Mirage Youjuu Mahjongden";

const SCREEN_W: u32 = 320;
const SCREEN_H: u32 = 240;
const TOTAL_SCANLINES: u32 = 256;
const VIS_TOP: u32 = 8;
const M68K_CLOCK_HZ: u32 = 14_000_000;
const OKI_BGM_CLOCK_HZ: u32 = 2_000_000;
const OKI_SFX_CLOCK_HZ: u32 = 1_000_000;
const REFRESH_HZ: f64 = 58.0;

#[inline]
const fn expand_5bit(v: u8) -> u8 {
    (v << 3) | (v >> 2)
}

fn decode_tile_8x8(rom: &[u8]) -> DecodedGfx {
    let half_bytes = rom.len() / 2;
    let count = half_bytes / 16;
    let mut pixels = vec![0u8; count * 64];
    for tile in 0..count {
        let base = tile * 16;
        let dst_base = tile * 64;
        for y in 0..8 {
            let row = base + y * 2;
            let p0 = rom[row];
            let p1 = rom[row + 1];
            let p2 = rom[half_bytes + row];
            let p3 = rom[half_bytes + row + 1];
            let dst_row = dst_base + y * 8;
            for x in 0..8 {
                let shift = 7 - x;
                pixels[dst_row + x] = (((p3 >> shift) & 1) << 3)
                    | (((p2 >> shift) & 1) << 2)
                    | (((p1 >> shift) & 1) << 1)
                    | ((p0 >> shift) & 1);
            }
        }
    }
    DecodedGfx { width: 8, height: 8, count, pixels }
}

fn decode_tile_16x16(rom: &[u8]) -> DecodedGfx {
    let half_bytes = rom.len() / 2;
    let count = half_bytes / 64;
    let mut pixels = vec![0u8; count * 256];
    for tile in 0..count {
        let base = tile * 64;
        let dst_base = tile * 256;
        for y in 0..16 {
            let dst_row = dst_base + y * 16;
            let row_l = base + 32 + y * 2;
            let lp0 = rom[row_l];
            let lp1 = rom[row_l + 1];
            let lp2 = rom[half_bytes + row_l];
            let lp3 = rom[half_bytes + row_l + 1];
            for x in 0..8 {
                let shift = 7 - x;
                pixels[dst_row + x] = (((lp3 >> shift) & 1) << 3)
                    | (((lp2 >> shift) & 1) << 2)
                    | (((lp1 >> shift) & 1) << 1)
                    | ((lp0 >> shift) & 1);
            }
            let row_r = base + y * 2;
            let rp0 = rom[row_r];
            let rp1 = rom[row_r + 1];
            let rp2 = rom[half_bytes + row_r];
            let rp3 = rom[half_bytes + row_r + 1];
            for x in 0..8 {
                let shift = 7 - x;
                pixels[dst_row + 8 + x] = (((rp3 >> shift) & 1) << 3)
                    | (((rp2 >> shift) & 1) << 2)
                    | (((rp1 >> shift) & 1) << 1)
                    | ((rp0 >> shift) & 1);
            }
        }
    }
    DecodedGfx { width: 16, height: 16, count, pixels }
}

/// Rearranges `mbl-03.10a` (`0x200000` bytes) to match MAME's `ROM_CONTINUE` bank shuffle
/// (banks 2,3 and 4,5 swapped).
fn shuffle_oki_bgm_rom(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; 0x200000];
    if raw.len() >= 0x200000 {
        out[0x000000..0x080000].copy_from_slice(&raw[0x000000..0x080000]);
        out[0x100000..0x180000].copy_from_slice(&raw[0x080000..0x100000]);
        out[0x080000..0x100000].copy_from_slice(&raw[0x100000..0x180000]);
        out[0x180000..0x200000].copy_from_slice(&raw[0x180000..0x200000]);
    } else {
        let n = raw.len().min(out.len());
        out[..n].copy_from_slice(&raw[..n]);
    }
    out
}

struct MirageBoard {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: M68kCpu,
    main_rom: Vec<u8>,
    work_ram: Vec<u8>,
    spriteram: Vec<u16>,
    spriteram_buf: Vec<u16>,
    rowscroll0: Vec<u16>,
    rowscroll1: Vec<u16>,
    pal_ram: Vec<u16>,
    palette: Palette,
    tilegen: Deco16Ic,
    sprgen: DecoSpr,
    eeprom: Eeprom93c46,
    gfx_8x8: DecodedGfx,
    gfx_16x16: DecodedGfx,
    gfx_spr: DecodedGfx,
    oki_bgm: OkiChipRunner,
    oki_sfx: OkiChipRunner,
    mixer: AudioMixer,
    screen: DecoScreen,
    key_matrix_select: u8,
    mj_cursor: u8,
    hold_left: u8,
    hold_right: u8,
    vblank_irq: bool,
    in_vblank: bool,
    frame_number: u64,
}

impl MirageBoard {
    fn update_palette_entry(&mut self, idx: usize) {
        let w = self.pal_ram[idx];
        let r = expand_5bit((w & 0x001F) as u8);
        let g = expand_5bit(((w >> 5) & 0x001F) as u8);
        let b = expand_5bit(((w >> 10) & 0x001F) as u8);
        self.palette.set_rgb(idx, r, g, b);
    }

    fn refresh_all_palette(&mut self) {
        for idx in 0..self.pal_ram.len() {
            self.update_palette_entry(idx);
        }
    }

    fn write_palette_word(&mut self, word_offset: usize, val: u16, mask: u16) {
        let idx = word_offset % self.pal_ram.len();
        self.pal_ram[idx] = (self.pal_ram[idx] & !mask) | (val & mask);
        self.update_palette_entry(idx);
    }

    fn update_mahjong_cursor(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let left = p1.has(ArcadePad::LEFT);
        let right = p1.has(ArcadePad::RIGHT);

        if left && !right {
            if self.hold_left == 0 || (self.hold_left >= 14 && self.hold_left.is_multiple_of(5)) {
                self.mj_cursor = (self.mj_cursor + 13) % 14;
            }
            self.hold_left = self.hold_left.saturating_add(1);
        } else {
            self.hold_left = 0;
        }

        if right && !left {
            if self.hold_right == 0 || (self.hold_right >= 14 && self.hold_right.is_multiple_of(5))
            {
                self.mj_cursor = (self.mj_cursor + 1) % 14;
            }
            self.hold_right = self.hold_right.saturating_add(1);
        } else {
            self.hold_right = 0;
        }
    }

    /// Maps `ArcadePad` buttons to the 5-row Japanese Mahjong matrix (`mahjong_matrix_1p_ff`).
    fn build_inputs(&self, input: &FrameInput) -> ([u8; 5], u16) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut keys = [0x3Fu8; 5];

        // Cursor-selected tile A..N (indices 0..14) triggered by BTN1:
        // KEY0: A(0), E(1), I(2), M(3); KEY1: B(0), F(1), J(2), N(3);
        // KEY2: C(0), G(1), K(2);       KEY3: D(0), H(1), L(2).
        if p1.has(ArcadePad::BTN1) {
            let row = usize::from(self.mj_cursor % 4);
            let bit = self.mj_cursor / 4;
            keys[row] &= !(1u8 << bit);
        }
        if p1.has(ArcadePad::START) {
            keys[0] &= !0x20; // START1
        }
        if p1.has(ArcadePad::BTN6) {
            keys[0] &= !0x10; // KAN
        }
        if p1.has(ArcadePad::BTN3) {
            keys[1] &= !0x10; // REACH
        }
        if p1.has(ArcadePad::BTN5) || p1.has(ArcadePad::DOWN) {
            keys[2] &= !0x08; // CHI (also Down in test mode)
        }
        if p1.has(ArcadePad::BTN2) {
            keys[2] &= !0x10; // RON
        }
        if p1.has(ArcadePad::UP) {
            keys[3] &= !0x04; // L (also Up in test mode)
        }
        if p1.has(ArcadePad::BTN4) {
            keys[3] &= !0x08; // PON
        }
        if p2.has(ArcadePad::BTN1) {
            keys[4] &= !0x08; // FLIP FLOP
        }

        let mut system_in = 0xFFCFu16;
        if p1.has(ArcadePad::SERVICE) {
            system_in &= !0x0001; // SERVICE1
        }
        if p1.has(ArcadePad::COIN) {
            system_in &= !0x0002; // COIN1
        }
        if p2.has(ArcadePad::COIN) {
            system_in &= !0x0004; // COIN2
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            system_in &= !0x0008; // SERVICE / Test
        }
        if self.in_vblank {
            system_in |= 0x0010;
        }
        if self.eeprom.output() {
            system_in |= 0x0020;
        }

        (keys, system_in)
    }

    fn read_key_matrix(&self, keys: [u8; 5]) -> u16 {
        let m = self.key_matrix_select;
        // bitswap<5>(m_key_matrix_select, 2, 4, 1, 3, 0)
        let select = (((m >> 2) & 1) << 4)
            | (((m >> 4) & 1) << 3)
            | (((m >> 1) & 1) << 2)
            | (((m >> 3) & 1) << 1)
            | (m & 1);
        let mut result = 0x3Fu8;
        for (i, &row) in keys.iter().enumerate() {
            if ((select >> i) & 1) != 0 {
                result &= row;
            }
        }
        0xFFC0 | u16::from(result)
    }

    fn render_frame(&mut self) {
        let flip = self.tilegen.flip_screen();
        self.sprgen.flip_screen = flip;
        self.screen.clear(self.palette.get(256));

        let bank0 = (u32::from(self.tilegen.layers[0].bankval) & 0x70) << 8;
        let bank1 = (u32::from(self.tilegen.layers[1].bankval) & 0x70) << 8;
        let no_cb = |_: &mut u32, _: &mut u32, _: usize, _: bool| {};

        self.tilegen.draw_playfield(
            1,
            &mut self.screen,
            &self.palette,
            &self.gfx_8x8,
            &self.gfx_16x16,
            Some(&self.rowscroll1),
            bank1,
            VIS_TOP as i32,
            DrawFlags::OPAQUE,
            1,
            0xFF,
            no_cb,
        );
        self.tilegen.draw_playfield(
            0,
            &mut self.screen,
            &self.palette,
            &self.gfx_8x8,
            &self.gfx_16x16,
            Some(&self.rowscroll0),
            bank0,
            VIS_TOP as i32,
            DrawFlags::TRANSPARENT,
            2,
            0xFF,
            no_cb,
        );
        self.sprgen.draw_sprites(
            &mut self.screen,
            &self.palette,
            &self.gfx_spr,
            &self.spriteram_buf,
            self.frame_number,
            VIS_TOP as i32,
            0x200,
            |word2, _| (word2 >> 9) & 0x1F,
            Some(|_: u16, ext_pri: bool| if ext_pri { 2 } else { 0 }),
        );
    }
}

struct MirageBus<'a> {
    board: &'a mut MirageBoard,
    keys: [u8; 5],
    system_in: u16,
}

impl MirageBus<'_> {
    fn read_w(&mut self, a: u32) -> u16 {
        match a {
            0x000000..=0x07FFFE => read_rom_u16(&self.board.main_rom, a as usize),
            0x100000..=0x101FFE => self.board.tilegen.vram_r(0, ((a - 0x100000) >> 1) as usize),
            0x102000..=0x103FFE => self.board.tilegen.vram_r(1, ((a - 0x102000) >> 1) as usize),
            0x110000..=0x110BFE => {
                read_word_ram(&self.board.rowscroll0, ((a - 0x110000) >> 1) as usize)
            }
            0x112000..=0x112BFE => {
                read_word_ram(&self.board.rowscroll1, ((a - 0x112000) >> 1) as usize)
            }
            0x120000..=0x1207FE => {
                read_word_ram(&self.board.spriteram, ((a - 0x120000) >> 1) as usize)
            }
            0x130000..=0x1307FE => {
                read_word_ram(&self.board.pal_ram, ((a - 0x130000) >> 1) as usize)
            }
            0x140000..=0x14000E => 0xFF00 | u16::from(self.board.oki_sfx.read_status()),
            0x150000..=0x15000E => 0xFF00 | u16::from(self.board.oki_bgm.read_status()),
            0x168000..=0x16800E => self.board.tilegen.control_r(((a - 0x168000) >> 1) as usize),
            0x16C006 => self.board.read_key_matrix(self.keys),
            0x16E002 => {
                // Refresh bit 5 dynamically from live EEPROM DO pin.
                (self.system_in & !0x0020) | (u16::from(self.board.eeprom.output()) << 5)
            }
            0x170000..=0x173FFE => {
                let off = (a - 0x170000) as usize;
                u16::from_be_bytes([self.board.work_ram[off], self.board.work_ram[off + 1]])
            }
            _ => 0xFFFF,
        }
    }

    fn write_w(&mut self, a: u32, val: u16, mask: u16) {
        match a {
            0x100000..=0x101FFE => {
                self.board.tilegen.vram_w(0, ((a - 0x100000) >> 1) as usize, val, mask);
            }
            0x102000..=0x103FFE => {
                self.board.tilegen.vram_w(1, ((a - 0x102000) >> 1) as usize, val, mask);
            }
            0x110000..=0x110BFE => {
                write_word_ram(
                    &mut self.board.rowscroll0,
                    ((a - 0x110000) >> 1) as usize,
                    val,
                    mask,
                );
            }
            0x112000..=0x112BFE => {
                write_word_ram(
                    &mut self.board.rowscroll1,
                    ((a - 0x112000) >> 1) as usize,
                    val,
                    mask,
                );
            }
            0x120000..=0x1207FE => {
                write_word_ram(
                    &mut self.board.spriteram,
                    ((a - 0x120000) >> 1) as usize,
                    val,
                    mask,
                );
            }
            0x130000..=0x1307FE => {
                self.board.write_palette_word(((a - 0x130000) >> 1) as usize, val, mask);
            }
            0x140000..=0x14000E if (mask & 0x00FF) != 0 => {
                self.board.oki_sfx.write((val & 0xFF) as u8);
            }
            0x150000..=0x15000E if (mask & 0x00FF) != 0 => {
                self.board.oki_bgm.write((val & 0xFF) as u8);
            }
            0x168000..=0x16800E => {
                self.board.tilegen.control_w(((a - 0x168000) >> 1) as usize, val, mask);
            }
            0x16C000 => {
                self.board.oki_sfx.bank = usize::from(val & 0x03);
            }
            0x16C002 => {
                let cs = (val & 0x40) != 0;
                let clk = (val & 0x20) != 0;
                let di = (val & 0x10) != 0;
                self.board.eeprom.wire(cs, clk, di);
                self.board.oki_bgm.bank = usize::from(val & 0x07);
            }
            0x16C004 => {
                self.board.key_matrix_select = (val & 0x1F) as u8;
            }
            0x170000..=0x173FFE => {
                let off = (a - 0x170000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.board.work_ram[off] = (val >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.board.work_ram[off + 1] = (val & 0xFF) as u8;
                }
            }
            _ => {}
        }
    }
}

impl M68kBus for MirageBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        if a < 0x080000 {
            return read_rom_u8(&self.board.main_rom, a as usize);
        }
        let w = self.read_w(a & !1);
        if (a & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_w(addr & 0xFF_FFFE)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        if (a & 1) == 0 {
            self.write_w(a & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_w(a & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_w(addr & 0xFF_FFFE, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.board.vblank_irq { 6 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.vblank_irq { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 6 {
            self.board.vblank_irq = false;
        }
        None
    }
}

impl ArcadeDriver for MirageBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Mitchell MT4001-2: M68000 14MHz + DECO56 + Buffered DECO52 + 2x OKI6295 + 93C46 EEPROM"
            .into()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_mahjong_cursor(input);

        // 58 Hz frames start at VBLANK, which lasts 529 us (`mirage.cpp`), with the vblank
        // interrupt; none at power on.
        let (start, span) =
            frame_grid(self.main_cpu.cycles(), M68K_CLOCK_HZ, self.config.cpu_speed_percent, 58, 1);
        let vblank = vblank_span(span, 529, 58, 1);
        let lines = i64::from(TOTAL_SCANLINES);

        for line in 0..TOTAL_SCANLINES {
            let l = i64::from(line);
            self.in_vblank = span * l / lines < vblank;
            if line == 0 && start >= 0 {
                self.spriteram_buf.copy_from_slice(&self.spriteram);
                self.vblank_irq = true;
                self.main_cpu.invalidate_irq_cache();
            }
            let (keys, system_in) = self.build_inputs(input);
            let target = (start + span * (l + 1) / lines) as u64;
            let mut cpu = core::mem::replace(&mut self.main_cpu, M68kCpu::new());
            {
                let mut bus = MirageBus { board: self, keys, system_in };
                cpu.run(&mut bus, target);
            }
            self.main_cpu = cpu;
        }

        if render_video {
            self.render_frame();
        }

        let audio_frames = stereo_frames_per_video_frame(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        self.mixer.begin_frame(audio_frames);
        self.oki_bgm.step_frame(REFRESH_HZ, render_audio, &mut self.mixer, route(0.30, MSM6295));
        self.oki_sfx.step_frame(REFRESH_HZ, render_audio, &mut self.mixer, route(0.70, MSM6295));
        let _ = self.mixer.finish_frame(false);

        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        self.spriteram_buf.fill(0);
        self.rowscroll0.fill(0);
        self.rowscroll1.fill(0);
        self.pal_ram.fill(0);
        self.refresh_all_palette();
        self.tilegen.reset();
        self.sprgen.reset();
        self.eeprom.reset_bus();
        self.oki_bgm.reset();
        self.oki_sfx.reset();
        self.mixer.reset();
        self.key_matrix_select = 0;
        self.mj_cursor = 0;
        self.hold_left = 0;
        self.hold_right = 0;
        self.vblank_irq = false;
        self.in_vblank = false;
        self.frame_number = 0;

        let mut cpu = core::mem::replace(&mut self.main_cpu, M68kCpu::new());
        {
            let mut bus = MirageBus { board: self, keys: [0x3F; 5], system_in: 0xFFEF };
            cpu.reset(&mut bus);
        }
        self.main_cpu = cpu;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DMRG", 1, |io, _| {
            self.main_cpu.state(io);
            io.bytes(&mut self.work_ram);
            self.spriteram.state(io);
            self.spriteram_buf.state(io);
            self.rowscroll0.state(io);
            self.rowscroll1.state(io);
            self.pal_ram.state(io);
            if io.loading() {
                self.refresh_all_palette();
            }
            self.tilegen.state(io);
            self.sprgen.state(io);
            self.eeprom.state(io);
            self.oki_bgm.state(io);
            self.oki_sfx.state(io);
            self.mixer.state(io);
            self.key_matrix_select.state(io);
            self.mj_cursor.state(io);
            self.hold_left.state(io);
            self.hold_right.state(io);
            self.vblank_irq.state(io);
            self.in_vblank.state(io);
            self.frame_number.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.eeprom.data)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.eeprom.load(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Instantiates a `mirage` board driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = require_region(rom_set, "maincpu")?;
    let mut tiles_rom = require_region(rom_set, "tiles")?;
    let sprites_rom = require_region(rom_set, "sprites")?;
    let oki_bgm_raw = require_region(rom_set, "oki_bgm_raw")?;
    let oki_sfx_rom = require_region(rom_set, "oki_sfx")?;

    deco56_decrypt_gfx(&mut tiles_rom);
    let gfx_8x8 = decode_tile_8x8(&tiles_rom);
    let gfx_16x16 = decode_tile_16x16(&tiles_rom);
    let gfx_spr = decode_tile_16x16(&sprites_rom);
    let oki_bgm_rom = shuffle_oki_bgm_rom(&oki_bgm_raw);

    let mut board = MirageBoard {
        desc: rom_set.desc,
        config: *config,
        main_cpu: M68kCpu::new(),
        main_rom,
        work_ram: vec![0u8; 0x4000],
        spriteram: vec![0u16; 0x400],
        spriteram_buf: vec![0u16; 0x400],
        rowscroll0: vec![0u16; 0x600],
        rowscroll1: vec![0u16; 0x600],
        pal_ram: vec![0u16; 1024],
        palette: Palette::new(1024),
        tilegen: Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0x00, 0x10),
        sprgen: DecoSpr::new(),
        eeprom: Eeprom93c46::new(true),
        gfx_8x8,
        gfx_16x16,
        gfx_spr,
        oki_bgm: OkiChipRunner::new(OKI_BGM_CLOCK_HZ, true, oki_bgm_rom),
        oki_sfx: OkiChipRunner::new(OKI_SFX_CLOCK_HZ, true, oki_sfx_rom),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        key_matrix_select: 0,
        mj_cursor: 0,
        hold_left: 0,
        hold_right: 0,
        vblank_irq: false,
        in_vblank: false,
        frame_number: 0,
    };
    board.reset();
    Ok(Box::new(board))
}
