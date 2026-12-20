//! NDK / Data East Dream Ball (`DE-0386-2`) driver.
//!
//! Hardware:
//! - Main CPU: M68000 (Data East 59) at `28 MHz / 2` (`14 MHz`)
//! - Protection / I/O: DECO 104 (unscrambled)
//! - Video: DECO 141 dual playfield (`Deco16Ic`, DECO 56 encrypted GFX) + 12-bit `xBGR_444`
//!   palette (512 entries)
//! - Sound: OKIM6295 at `9.8304 MHz / 8` (`1.2288 MHz`, pin 7 high)
//! - NVRAM: 93C46 16-bit serial EEPROM (`Eeprom93c46`)
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `dreambal.cpp`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use crate::cps1::eeprom::Eeprom93c46;
use crate::dataeast::shared::{
    Deco16Ic, Deco16Size, DecoProtChip, DecoScreen, DecodedGfx, DrawFlags, deco56_decrypt_gfx,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    Deco16Palette, OkiChipRunner, frame_grid, read_rom_u8, read_rom_u16, require_region,
    stereo_frames_per_video_frame,
};

/// Registered driver ID for the `dreambal` board family.
pub const DRIVER_ID: &str = "deco_dreambal";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "NDK / Data East Dream Ball (DE-0386)";

const SCREEN_W: u32 = 320;
const SCREEN_H: u32 = 240;
const TOTAL_SCANLINES: u32 = 256;
const VIS_TOP: u32 = 8;
const M68K_CLOCK_HZ: u32 = 14_000_000;
const OKI_CLOCK_HZ: u32 = 9_830_400 / 8;
const REFRESH_HZ: f64 = 58.0;

#[inline]
const fn deco146_bitswap_addr(real_address: u32) -> u16 {
    ((real_address & 0x07FF) | (((real_address >> 14) & 0x0F) << 11)) as u16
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

struct DreambalBoard {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: M68kCpu,
    main_rom: Vec<u8>,
    work_ram: Vec<u8>,
    extra_ram0: Vec<u8>,
    extra_ram1: Vec<u8>,
    tilegen: Deco16Ic,
    deco104: DecoProtChip,
    eeprom: Eeprom93c46,
    palette: Deco16Palette,
    gfx_8x8: DecodedGfx,
    gfx_16x16: DecodedGfx,
    oki: OkiChipRunner,
    mixer: AudioMixer,
    screen: DecoScreen,
    vblank_irq: bool,
    frame_number: u64,
}

impl DreambalBoard {
    fn build_inputs(&self, input: &FrameInput) -> (u16, u16, u16) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut inputs = 0xFFFFu16;
        if p1.has(ArcadePad::RIGHT) {
            inputs &= !0x0001; // Take
        }
        if p1.has(ArcadePad::LEFT) {
            inputs &= !0x0004; // Cancel / Fold
        }
        if p1.has(ArcadePad::BTN1) {
            inputs &= !0x0008; // Hold 1 / Double Up
        }
        if p1.has(ArcadePad::BTN3) {
            inputs &= !0x0010; // Hold 3 / Small
        }
        if p1.has(ArcadePad::BTN5) {
            inputs &= !0x0020; // Hold 5
        }
        if p1.has(ArcadePad::BTN6) || p1.has(ArcadePad::UP) {
            inputs &= !0x0200; // Bet
        }
        if p1.has(ArcadePad::START) {
            inputs &= !0x0400; // Start / Proceed
        }
        if p1.has(ArcadePad::BTN2) {
            inputs &= !0x0800; // Hold 2 / Big
        }
        if p1.has(ArcadePad::BTN4) {
            inputs &= !0x1000; // Hold 4
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            inputs &= !0x2000; // Service
        }

        let mut system = 0xFFF7u16;
        if p1.has(ArcadePad::COIN) {
            system &= !0x0001;
        }
        if p2.has(ArcadePad::COIN) {
            system &= !0x0002;
        }

        // DSW port C: bit 0 = EEPROM DO (active high), bit 3 default 0, rest 1.
        let dsw_base = 0xFFF6u16;
        let dsw = dsw_base | u16::from(self.eeprom.output());
        (inputs, system, dsw)
    }

    fn render_frame(&mut self) {
        self.screen.clear(self.palette.palette.get(0));

        let bank0 = (u32::from(self.tilegen.layers[0].bankval) & 0x70) << 8;
        let bank1 = (u32::from(self.tilegen.layers[1].bankval) & 0x70) << 8;
        let no_cb = |_: &mut u32, _: &mut u32, _: usize, _: bool| {};

        self.tilegen.draw_playfield(
            1,
            &mut self.screen,
            &self.palette.palette,
            &self.gfx_8x8,
            &self.gfx_16x16,
            None,
            bank1,
            VIS_TOP as i32,
            DrawFlags::TRANSPARENT,
            2,
            0xFF,
            no_cb,
        );
        self.tilegen.draw_playfield(
            0,
            &mut self.screen,
            &self.palette.palette,
            &self.gfx_8x8,
            &self.gfx_16x16,
            None,
            bank0,
            VIS_TOP as i32,
            DrawFlags::TRANSPARENT,
            4,
            0xFF,
            no_cb,
        );
    }
}

struct DreambalBus<'a> {
    board: &'a mut DreambalBoard,
    inputs: u16,
    system: u16,
    dsw: u16,
}

impl DreambalBus<'_> {
    fn read_w(&mut self, a: u32) -> u16 {
        match a {
            0x000000..=0x07FFFE => read_rom_u16(&self.board.main_rom, a as usize),
            0x100000..=0x100FFE => self.board.tilegen.vram_r(0, ((a - 0x100000) >> 1) as usize),
            0x101000..=0x101FFE => {
                let off = (a - 0x101000) as usize;
                u16::from_be_bytes([self.board.extra_ram0[off], self.board.extra_ram0[off + 1]])
            }
            0x102000..=0x102FFE => self.board.tilegen.vram_r(1, ((a - 0x102000) >> 1) as usize),
            0x103000..=0x103FFE => {
                let off = (a - 0x103000) as usize;
                u16::from_be_bytes([self.board.extra_ram1[off], self.board.extra_ram1[off + 1]])
            }
            0x120000..=0x123FFE => {
                let off = (a - 0x120000) as usize;
                u16::from_be_bytes([self.board.work_ram[off], self.board.work_ram[off + 1]])
            }
            0x140000..=0x1403FE => self.board.palette.read_lo(((a - 0x140000) >> 1) as usize),
            0x161000..=0x16100E => self.board.tilegen.control_r(((a - 0x161000) >> 1) as usize),
            0x160000..=0x163FFE => {
                let addr = deco146_bitswap_addr(a - 0x160000);
                // Refresh DSW bit 0 dynamically from live EEPROM DO pin.
                let live_dsw = (self.dsw & !1) | u16::from(self.board.eeprom.output());
                let (val, _) =
                    self.board.deco104.read_data(addr, self.inputs, self.system, live_dsw);
                val
            }
            0x180000 => 0xFF00 | u16::from(self.board.oki.read_status()),
            _ => 0xFFFF,
        }
    }

    fn write_w(&mut self, a: u32, val: u16, mask: u16) {
        match a {
            0x100000..=0x100FFE => {
                self.board.tilegen.vram_w(0, ((a - 0x100000) >> 1) as usize, val, mask);
            }
            0x101000..=0x101FFE => {
                let off = (a - 0x101000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.board.extra_ram0[off] = (val >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.board.extra_ram0[off + 1] = (val & 0xFF) as u8;
                }
            }
            0x102000..=0x102FFE => {
                self.board.tilegen.vram_w(1, ((a - 0x102000) >> 1) as usize, val, mask);
            }
            0x103000..=0x103FFE => {
                let off = (a - 0x103000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.board.extra_ram1[off] = (val >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.board.extra_ram1[off + 1] = (val & 0xFF) as u8;
                }
            }
            0x120000..=0x123FFE => {
                let off = (a - 0x120000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.board.work_ram[off] = (val >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.board.work_ram[off + 1] = (val & 0xFF) as u8;
                }
            }
            0x140000..=0x1403FE => {
                self.board.palette.write_xbgr444(((a - 0x140000) >> 1) as usize, val, mask);
            }
            0x161000..=0x16100E => {
                self.board.tilegen.control_w(((a - 0x161000) >> 1) as usize, val, mask);
            }
            0x162000 | 0x163000 | 0x164000 | 0x16C002..=0x16C00C | 0x1A0000..=0x1A0002 => {}
            0x160000..=0x163FFE => {
                let addr = deco146_bitswap_addr(a - 0x160000);
                let _ = self.board.deco104.write_data(addr, val, mask);
            }
            0x165000 if (mask & 0x00FF) != 0 => {
                let cs = (val & 0x04) != 0;
                let clk = (val & 0x02) != 0;
                let di = (val & 0x01) != 0;
                self.board.eeprom.wire(cs, clk, di);
            }
            0x180000 if (mask & 0x00FF) != 0 => {
                self.board.oki.write((val & 0xFF) as u8);
            }
            _ => {}
        }
    }
}

impl M68kBus for DreambalBus<'_> {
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

impl ArcadeDriver for DreambalBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "NDK / Data East DE-0386: M68000 14MHz + DECO104 + DECO141 + 93C46 EEPROM + OKI6295".into()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        // 58 Hz frames start at VBLANK, (`dreambal.cpp`), with the vblank interrupt; none at power on.
        let (start, span) =
            frame_grid(self.main_cpu.cycles(), M68K_CLOCK_HZ, self.config.cpu_speed_percent, 58, 1);
        let lines = i64::from(TOTAL_SCANLINES);

        for line in 0..TOTAL_SCANLINES {
            let l = i64::from(line);
            if line == 0 && start >= 0 {
                self.vblank_irq = true;
                self.main_cpu.invalidate_irq_cache();
            }
            let (inputs, system, dsw) = self.build_inputs(input);
            let target = (start + span * (l + 1) / lines) as u64;
            let mut cpu = core::mem::replace(&mut self.main_cpu, M68kCpu::new());
            {
                let mut bus = DreambalBus { board: self, inputs, system, dsw };
                cpu.run(&mut bus, target);
            }
            self.main_cpu = cpu;
        }

        if render_video {
            self.render_frame();
        }

        let audio_frames = stereo_frames_per_video_frame(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        self.mixer.begin_frame(audio_frames);
        self.oki.step_frame(REFRESH_HZ, render_audio, &mut self.mixer, route(1.0, MSM6295));
        let _ = self.mixer.finish_frame(false);

        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.extra_ram0.fill(0);
        self.extra_ram1.fill(0);
        self.tilegen.reset();
        self.deco104.reset();
        self.eeprom.reset_bus();
        self.palette.reset();
        self.oki.reset();
        self.mixer.reset();
        self.vblank_irq = false;
        self.frame_number = 0;

        let mut cpu = core::mem::replace(&mut self.main_cpu, M68kCpu::new());
        {
            let mut bus = DreambalBus { board: self, inputs: 0xFFFF, system: 0xFFF7, dsw: 0xFFF7 };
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
        io.section(*b"DDRB", 1, |io, _| {
            self.main_cpu.state(io);
            io.bytes(&mut self.work_ram);
            io.bytes(&mut self.extra_ram0);
            io.bytes(&mut self.extra_ram1);
            self.tilegen.state(io);
            self.deco104.state(io);
            self.eeprom.state(io);
            self.palette.state(io);
            if io.loading() {
                self.palette.refresh_all_xbgr444();
            }
            self.oki.state(io);
            self.mixer.state(io);
            self.vblank_irq.state(io);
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

/// Instantiates a `dreambal` board driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = require_region(rom_set, "maincpu")?;
    let mut tiles_rom = require_region(rom_set, "tiles")?;
    let oki_rom = require_region(rom_set, "oki")?;

    deco56_decrypt_gfx(&mut tiles_rom);
    let gfx_8x8 = decode_tile_8x8(&tiles_rom);
    let gfx_16x16 = decode_tile_16x16(&tiles_rom);

    let mut board = DreambalBoard {
        desc: rom_set.desc,
        config: *config,
        main_cpu: M68kCpu::new(),
        main_rom,
        work_ram: vec![0u8; 0x4000],
        extra_ram0: vec![0u8; 0x1000],
        extra_ram1: vec![0u8; 0x1000],
        tilegen: Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0x00, 0x10),
        deco104: DecoProtChip::new_deco104(),
        eeprom: Eeprom93c46::new(true),
        palette: Deco16Palette::new(512),
        gfx_8x8,
        gfx_16x16,
        oki: OkiChipRunner::new(OKI_CLOCK_HZ, true, oki_rom),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        vblank_irq: false,
        frame_number: 0,
    };
    board.reset();
    Ok(Box::new(board))
}
