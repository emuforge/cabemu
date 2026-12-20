//! Nichibutsu Seicross / Frisky Tom / Radical Radial arcade board driver.
//!
//! Hardware implementation derived from audited MAME `mame0289` source:
//! - `nichibutsu/seicross.cpp` (`BSD-3-Clause`, Nicola Salmoria)
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::SSG;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_m6800::Bus as M6800Bus;
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    DcBlocker, Nsc8105Mcu, decode_8x8_2bpp_packed, decode_16x16_2bpp_packed, set_px,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

const MAIN_CLOCK_HZ: f64 = 18_432_000.0 / 6.0; // 3.072 MHz
const MCU_ECLOCK_HZ: f64 = 18_432_000.0 / 6.0 / 4.0; // 768 kHz (internal /4)
const AY_CLOCK_HZ: f64 = 18_432_000.0 / 12.0; // 1.536 MHz
const REFRESH_HZ: f64 = 18_432_000.0 / 3.0 / (384.0 * 264.0); // 60.6060606... Hz

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y_MIN: i32 = 16;

/// Default initial 32-byte battery-backed NVRAM contents for Frisky Tom.
const FRISKYT_NVRAM_INIT: [u8; 32] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 3, 0, 1, 0, 0, 0, 0, 0, 0,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SeicrossGame {
    Friskyt,
    Radrad,
    Seicross,
}

impl SeicrossGame {
    fn from_shortname(name: &str) -> Self {
        if name.starts_with("friskyt") {
            Self::Friskyt
        } else if name.starts_with("radrad") {
            Self::Radrad
        } else {
            Self::Seicross
        }
    }

    const fn uses_nvram(self) -> bool {
        matches!(self, Self::Friskyt)
    }

    const fn has_debug_port(self) -> bool {
        matches!(self, Self::Seicross)
    }
}

struct SeicrossState {
    game: SeicrossGame,
    main_rom: Vec<u8>,
    shared_ram: Vec<u8>,  // 0x7800..=0x7FFF (2 KiB)
    spriteram1: Vec<u8>,  // 0x8820..=0x887F (96 bytes)
    spriteram2: Vec<u8>,  // 0x9880..=0x989F (32 bytes)
    videoram: Vec<u8>,    // 0x9000..=0x93FF (1 KiB)
    row_scroll: [u8; 32], // 0x9800..=0x981F
    colorram: Vec<u8>,    // 0x9C00..=0x9FFF (1 KiB)
    nvram: Vec<u8>,       // 256 bytes (Frisky Tom)
    ay: Ym2149,
    ay_addr: u8,
    portb: u8,
    irq_mask: bool,
    irq_pending: bool,
    flip_screen: bool,
    mcu_reset_pulse: bool,
    dac_value: u8,
    // Input / DIP ports
    in0: u8,
    in1: u8,
    test_port: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
    debug_port: u8,
    // Config overrides
    free_play: bool,
}

impl SeicrossState {
    fn reset(&mut self) {
        self.shared_ram.fill(0);
        self.spriteram1.fill(0);
        self.spriteram2.fill(0);
        self.videoram.fill(0);
        self.row_scroll = [0; 32];
        self.colorram.fill(0);
        self.ay = Ym2149::ay38910();
        self.ay_addr = 0;
        self.portb = 0;
        self.irq_mask = false;
        self.irq_pending = false;
        self.flip_screen = false;
        self.mcu_reset_pulse = false;
        self.dac_value = 0;
    }

    fn apply_portb_out(&mut self, data: u8) {
        self.irq_mask = (data & 1) != 0;
        if !self.irq_mask {
            self.irq_pending = false;
        }
        self.flip_screen = (data & 2) != 0;
        if (self.portb & 4) == 0 && (data & 4) != 0 {
            self.mcu_reset_pulse = true;
        }
        self.portb = data;
    }

    fn portb_r(&self) -> u8 {
        let dbg = if self.game.has_debug_port() { self.debug_port & 0xF0 } else { 0 };
        (self.portb & 0x0F) | dbg
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut in0 = 0u8;
        if p1.has(ArcadePad::UP) {
            in0 |= 0x01;
        }
        if p1.has(ArcadePad::DOWN) {
            in0 |= 0x02;
        }
        if p1.has(ArcadePad::LEFT) {
            in0 |= 0x04;
        }
        if p1.has(ArcadePad::RIGHT) {
            in0 |= 0x08;
        }
        if p1.has(ArcadePad::COIN) {
            in0 |= 0x10;
        }
        if p2.has(ArcadePad::COIN) {
            in0 |= 0x20;
        }
        if p1.has(ArcadePad::START) {
            in0 |= 0x40;
        }
        if p2.has(ArcadePad::START) {
            in0 |= 0x80;
        }
        self.in0 = in0;

        let mut in1 = 0u8;
        if p2.has(ArcadePad::UP) {
            in1 |= 0x01;
        }
        if p2.has(ArcadePad::DOWN) {
            in1 |= 0x02;
        }
        if p2.has(ArcadePad::LEFT) {
            in1 |= 0x04;
        }
        if p2.has(ArcadePad::RIGHT) {
            in1 |= 0x08;
        }
        if p1.has(ArcadePad::SERVICE) {
            in1 |= 0x10;
        }

        let mut test = 0u8;
        match self.game {
            SeicrossGame::Friskyt => {
                if input.service_active || p1.has(ArcadePad::TEST) {
                    in1 |= 0x20;
                }
            }
            SeicrossGame::Radrad => {
                if p1.has(ArcadePad::BTN1) {
                    in1 |= 0x20;
                }
                if p1.has(ArcadePad::BTN2) {
                    in1 |= 0x40;
                }
                if p2.has(ArcadePad::BTN1) {
                    test |= 0x01;
                }
                if p2.has(ArcadePad::BTN2) {
                    test |= 0x02;
                }
            }
            SeicrossGame::Seicross => {
                if p1.has(ArcadePad::BTN1) {
                    in1 |= 0x40;
                }
                if p2.has(ArcadePad::BTN1) {
                    in1 |= 0x80;
                }
                if input.service_active || p1.has(ArcadePad::TEST) {
                    test |= 0x01;
                }
            }
        }
        self.in1 = in1;
        self.test_port = test;

        // Default DIPs matching MAME definitions.
        match self.game {
            SeicrossGame::Friskyt => {
                self.dsw1 = 0x00;
                self.dsw2 = 0x00;
                self.dsw3 = 0x00;
            }
            SeicrossGame::Radrad => {
                // DSW1: Upright (0x01) + 3 lives (0x02) + Bonus On (0x00) = 0x03.
                self.dsw1 = 0x03;
                // DSW2: Coin A 1C_1C (0x01) or Free Play (0x00).
                self.dsw2 = if self.free_play { 0x00 } else { 0x01 };
                // DSW3: Coin B 1C_1C (0x00).
                self.dsw3 = 0x00;
            }
            SeicrossGame::Seicross => {
                // DSW1: Free Play bit 1.
                self.dsw1 = if self.free_play { 0x02 } else { 0x00 };
                // DSW2: Upright (0x01), Easy (0x00), 3 lives (0x00).
                self.dsw2 = 0x01;
                // DSW3: 1C_1C (0x00).
                self.dsw3 = 0x00;
            }
        }
    }
}

struct MainBus<'a>(&'a mut SeicrossState);

impl Z80Bus for MainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let s = &mut *self.0;
        match addr {
            0x0000..=0x77FF => s.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x7800..=0x7FFF => s.shared_ram[usize::from(addr - 0x7800)],
            0x8820..=0x887F => s.spriteram1[usize::from(addr - 0x8820)],
            0x9000..=0x93FF => s.videoram[usize::from(addr - 0x9000)],
            0x9800..=0x981F => s.row_scroll[usize::from(addr - 0x9800)],
            0x9C00..=0x9FFF => s.colorram[usize::from(addr - 0x9C00)],
            0xA000 => s.in0,
            0xA800 => s.in1,
            0xB000 => s.test_port,
            0xB800 => 0xFF, // watchdog reset
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        let s = &mut *self.0;
        match addr {
            0x7800..=0x7FFF => s.shared_ram[usize::from(addr - 0x7800)] = val,
            0x8820..=0x887F => s.spriteram1[usize::from(addr - 0x8820)] = val,
            0x9000..=0x93FF => s.videoram[usize::from(addr - 0x9000)] = val,
            0x9800..=0x981F => s.row_scroll[usize::from(addr - 0x9800)] = val,
            0x9880..=0x989F => s.spriteram2[usize::from(addr - 0x9880)] = val,
            0x9C00..=0x9FFF => {
                // Bit 5 of offset is unconnected: consecutive pairs of rows share color RAM.
                let off = usize::from((addr - 0x9C00) & 0x03DF);
                s.colorram[off] = val;
                s.colorram[off + 0x20] = val;
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let s = &mut *self.0;
        match (port as u8) & 0xF7 {
            0x04 => {
                if s.ay_addr == 15 {
                    let portb_val = s.portb_r();
                    s.ay.set_port_b(portb_val);
                }
                s.ay.read(s.ay_addr)
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        let s = &mut *self.0;
        match (port as u8) & 0xF7 {
            0x00 => s.ay_addr = val & 0x0F,
            0x01 => {
                let prev_r7 = s.ay.read(7);
                s.ay.write(s.ay_addr, val);
                if s.ay_addr == 15 && (s.ay.read(7) & 0x80) != 0 {
                    s.apply_portb_out(val);
                } else if s.ay_addr == 7 && (prev_r7 & 0x80) == 0 && (val & 0x80) != 0 {
                    let out_b = s.ay.port_b_out();
                    s.apply_portb_out(out_b);
                }
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        // HOLD_LINE behavior: clear IRQ on interrupt acknowledge.
        self.0.irq_pending = false;
        0xFF
    }
}

struct McuBus<'a> {
    state: &'a mut SeicrossState,
    wait_cycles: u32,
}

impl M6800Bus for McuBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        if addr >= 0x8000 {
            self.wait_cycles += 1;
        }
        let s = &*self.state;
        match addr {
            0x1000..=0x10FF if s.game.uses_nvram() => s.nvram[usize::from(addr - 0x1000)],
            0x1003 if !s.game.uses_nvram() => s.dsw1,
            0x1005 if !s.game.uses_nvram() => s.dsw2,
            0x1006 if !s.game.uses_nvram() => s.dsw3,
            0x8000..=0xF7FF => s.main_rom.get(usize::from(addr - 0x8000)).copied().unwrap_or(0xFF),
            0xF800..=0xFFFF => s.shared_ram[usize::from(addr - 0xF800)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        if addr >= 0x8000 {
            self.wait_cycles += 1;
        }
        let s = &mut *self.state;
        match addr {
            0x1000..=0x10FF if s.game.uses_nvram() => s.nvram[usize::from(addr - 0x1000)] = val,
            0x2000 => s.dac_value = val >> 4,
            0xF800..=0xFFFF => s.shared_ram[usize::from(addr - 0xF800)] = val,
            _ => {}
        }
    }
}

/// Seicross / Frisky Tom / Radical Radial arcade board driver.
pub struct SeicrossBoard {
    desc: &'static RomSetDesc,
    main_cpu: Z80Cpu,
    mcu: Nsc8105Mcu,
    state: SeicrossState,
    chars: Vec<u8>,
    sprites: Vec<u8>,
    palette: Palette,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_buf: Vec<i16>,
    sample_frac: f64,
    main_frac: f64,
    mcu_frac: f64,
    ay_frac: f64,
    dc_blocker: DcBlocker,
    cpu_speed_percent: u32,
}

impl SeicrossBoard {
    /// Constructs a new [`SeicrossBoard`] from a validated ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn create(
        rom_set: &LoadedRomSet,
        config: &DriverConfig,
    ) -> Result<Box<dyn ArcadeDriver>, String> {
        let game = SeicrossGame::from_shortname(rom_set.desc.shortname);
        let main_raw = rom_set.require_region("maincpu")?;
        let mut main_rom = vec![0u8; 0x7800];
        let copy_len = main_raw.len().min(0x7800);
        main_rom[..copy_len].copy_from_slice(&main_raw[..copy_len]);

        let gfx_raw = rom_set.require_region("gfx")?;
        let chars = decode_8x8_2bpp_packed(gfx_raw);
        let sprites = decode_16x16_2bpp_packed(gfx_raw);

        let proms = rom_set.require_region("proms")?;
        let mut palette = Palette::new(64);
        for (i, &p) in proms.iter().take(64).enumerate() {
            let r = 0x21 * (p & 1) + 0x47 * ((p >> 1) & 1) + 0x97 * ((p >> 2) & 1);
            let g = 0x21 * ((p >> 3) & 1) + 0x47 * ((p >> 4) & 1) + 0x97 * ((p >> 5) & 1);
            let b = 0x52 * ((p >> 6) & 1) + 0xAD * ((p >> 7) & 1);
            palette.set_rgb(i, r, g, b);
        }

        let mut nvram = vec![0u8; 256];
        if game.uses_nvram() {
            nvram[..FRISKYT_NVRAM_INIT.len()].copy_from_slice(&FRISKYT_NVRAM_INIT);
        }

        let is_nsc8105 = !matches!(rom_set.desc.shortname, "friskytb" | "sectrzont");
        let mut mcu = Nsc8105Mcu::new(is_nsc8105, true);
        mcu.halted = true;

        let state = SeicrossState {
            game,
            main_rom,
            shared_ram: vec![0u8; 0x0800],
            spriteram1: vec![0u8; 0x60],
            spriteram2: vec![0u8; 0x20],
            videoram: vec![0u8; 0x0400],
            row_scroll: [0; 32],
            colorram: vec![0u8; 0x0400],
            nvram,
            ay: Ym2149::ay38910(),
            ay_addr: 0,
            portb: 0,
            irq_mask: false,
            irq_pending: false,
            flip_screen: false,
            mcu_reset_pulse: false,
            dac_value: 0,
            in0: 0,
            in1: 0,
            test_port: 0,
            dsw1: 0,
            dsw2: 0,
            dsw3: 0,
            debug_port: 0xF0,
            free_play: config.free_play,
        };

        let mut board = Self {
            desc: rom_set.desc,
            main_cpu: crate::z80::power_on(),
            mcu,
            state,
            chars,
            sprites,
            palette,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_buf: Vec::with_capacity(1024),
            sample_frac: 0.0,
            main_frac: 0.0,
            mcu_frac: 0.0,
            ay_frac: 0.0,
            dc_blocker: DcBlocker::default(),
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
        };
        board.reset();
        Ok(Box::new(board))
    }

    fn render_video(&mut self) {
        let bg = self.palette.get(0);
        self.fb.clear(bg);

        let char_count = self.chars.len() / 64;
        let flip = self.state.flip_screen;

        // Background 32x32 8x8 tilemap with per-column vertical scroll.
        if char_count > 0 {
            for vis_y in 0..SCREEN_H as i32 {
                let raw_y = vis_y + VIS_Y_MIN;
                let fy = if flip { 255 - raw_y } else { raw_y };
                for sx in 0..SCREEN_W as i32 {
                    let fx = if flip { 255 - sx } else { sx };
                    let col = (fx >> 3) as usize;
                    let scroll_y = i32::from(self.state.row_scroll[col]);
                    let map_y = (fy + scroll_y) & 0xFF;
                    let row = (map_y >> 3) as usize;
                    let tile_idx = (row << 5) | col;
                    let attr = self.state.colorram[tile_idx];
                    let code = (usize::from(self.state.videoram[tile_idx])
                        | (usize::from(attr & 0x10) << 4))
                        % char_count;
                    let color = usize::from(attr & 0x0F);
                    let flipx = (attr & 0x40) != 0;
                    let flipy = (attr & 0x80) != 0;
                    let px_x = if flipx { 7 - (fx & 7) } else { fx & 7 } as usize;
                    let px_y = if flipy { 7 - (map_y & 7) } else { map_y & 7 } as usize;
                    let pen = self.chars[code * 64 + px_y * 8 + px_x];
                    if pen != 0 {
                        let c = self.palette.get(color * 4 + usize::from(pen));
                        set_px(&mut self.fb, sx as u32, vis_y as u32, c);
                    }
                }
            }
        }

        // Sprites: bank 0 (24 entries) then bank 1 (8 entries), reverse order, with X wrap copy.
        let spr_count = self.sprites.len() / 256;
        if spr_count > 0 {
            for bank in 0..2 {
                let mut offs = if bank == 0 {
                    self.state.spriteram1.len()
                } else {
                    self.state.spriteram2.len()
                };
                while offs >= 4 {
                    offs -= 4;
                    let (d0, d1, d2, d3) = {
                        let ram =
                            if bank == 0 { &self.state.spriteram1 } else { &self.state.spriteram2 };
                        (ram[offs], ram[offs + 1], ram[offs + 2], ram[offs + 3])
                    };
                    let code = (usize::from(d0 & 0x3F)
                        | (usize::from(d1 & 0x10) << 2)
                        | if bank == 0 { 0x80 } else { 0 })
                        % spr_count;
                    let color = usize::from(d1 & 0x0F);
                    let mut flipx = (d0 & 0x40) != 0;
                    let mut flipy = (d0 & 0x80) != 0;
                    let mut sx = i32::from(d3);
                    let mut sy = 240 - i32::from(d2);
                    if flip {
                        sx = 240 - sx;
                        sy = 240 - sy;
                        flipx = !flipx;
                        flipy = !flipy;
                    }
                    let dx = if flip { 256 } else { -256 };
                    for x_base in [sx, sx + dx] {
                        self.draw_sprite_16x16(code, color, flipx, flipy, x_base, sy);
                    }
                }
            }
        }
    }

    fn draw_sprite_16x16(
        &mut self,
        code: usize,
        color: usize,
        flipx: bool,
        flipy: bool,
        sx: i32,
        sy: i32,
    ) {
        let base = code * 256;
        for row in 0..16i32 {
            let py = sy + row - VIS_Y_MIN;
            if !(0..SCREEN_H as i32).contains(&py) {
                continue;
            }
            let ty = if flipy { 15 - row } else { row } as usize;
            for col in 0..16i32 {
                let px = sx + col;
                if !(0..SCREEN_W as i32).contains(&px) {
                    continue;
                }
                let tx = if flipx { 15 - col } else { col } as usize;
                let pen = self.sprites[base + ty * 16 + tx];
                if pen != 0 {
                    let c = self.palette.get(color * 4 + usize::from(pen));
                    set_px(&mut self.fb, px as u32, py as u32, c);
                }
            }
        }
    }
}

impl ArcadeDriver for SeicrossBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let mcu_name = if self.mcu.is_nsc8105 { "NSC8105" } else { "MC6802" };
        format!("Z80 @ 3.072 MHz + {mcu_name} MCU @ 768 kHz + AY-3-8910 + 4-bit DAC")
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.state.reset();
        self.mcu.halted = true;
        self.mixer.reset();
        self.sample_frac = 0.0;
        self.main_frac = 0.0;
        self.mcu_frac = 0.0;
        self.ay_frac = 0.0;
        self.dc_blocker.reset();
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.free_play = config.free_play;
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.update_inputs(input);

        let exact_samples = f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ + self.sample_frac;
        let samples_this_frame = exact_samples.floor() as usize;
        self.sample_frac = exact_samples - samples_this_frame as f64;

        let speed = f64::from(self.cpu_speed_percent) / 100.0;
        let main_per_sample = (MAIN_CLOCK_HZ * speed) / f64::from(DEFAULT_SAMPLE_RATE);
        let mcu_per_sample = MCU_ECLOCK_HZ / f64::from(DEFAULT_SAMPLE_RATE);
        let ay_per_sample = AY_CLOCK_HZ / f64::from(DEFAULT_SAMPLE_RATE);

        self.audio_buf.clear();
        if render_audio {
            self.audio_buf.reserve(samples_this_frame);
        }

        let vblank_sample = (samples_this_frame * 240) / 264;

        for s_idx in 0..samples_this_frame {
            if s_idx == vblank_sample && self.state.irq_mask {
                self.state.irq_pending = true;
            }

            // Step Main Z80.
            self.main_frac += main_per_sample;
            let main_ticks = self.main_frac.floor() as u64;
            self.main_frac -= main_ticks as f64;
            if main_ticks > 0 {
                let target = self.main_cpu.cycles().saturating_add(main_ticks);
                let mut bus = MainBus(&mut self.state);
                self.main_cpu.run(&mut bus, target);
            }

            // Handle MCU reset/unhalt triggered via AY Port B bit 2 rising edge.
            if self.state.mcu_reset_pulse {
                self.state.mcu_reset_pulse = false;
                let mut mbus = McuBus { state: &mut self.state, wait_cycles: 0 };
                self.mcu.reset(&mut mbus);
                self.mcu.halted = false;
            }

            // Step MCU.
            self.mcu_frac += mcu_per_sample;
            let mcu_ticks = self.mcu_frac.floor() as u64;
            self.mcu_frac -= mcu_ticks as f64;
            if mcu_ticks > 0 {
                if self.mcu.halted {
                    self.mcu.cpu.cycles += mcu_ticks;
                } else {
                    let target = self.mcu.cpu.cycles.saturating_add(mcu_ticks);
                    while self.mcu.cpu.cycles < target {
                        let mut mbus = McuBus { state: &mut self.state, wait_cycles: 0 };
                        self.mcu.step(&mut mbus);
                        if mbus.wait_cycles > 0 {
                            self.mcu.cpu.cycles += u64::from(mbus.wait_cycles);
                        }
                    }
                }
            }

            // Clock AY-3-8910 and mix with 4-bit DAC.
            self.ay_frac += ay_per_sample;
            let ay_ticks = self.ay_frac.floor() as u32;
            self.ay_frac -= f64::from(ay_ticks);
            if ay_ticks > 0 {
                self.state.ay.clock_many(ay_ticks);
            }

            if render_audio {
                // AY output is unipolar 0.0..=3.0 and DAC is 0..=15; remove DC via high-pass filter.
                let raw = self.state.ay.output() * (SSG * 0.25) as f32
                    + f32::from(self.state.dac_value) * 491.0;
                let mixed =
                    self.dc_blocker.process(raw).clamp(f32::from(i16::MIN), f32::from(i16::MAX))
                        as i16;
                self.audio_buf.push(mixed);
            }
        }

        if render_video {
            self.render_video();
        }

        self.mixer.begin_frame(samples_this_frame);
        if render_audio {
            self.mixer.mix_mono(&self.audio_buf, 256);
        }
        self.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn nvram(&self) -> Option<&[u8]> {
        if self.state.game.uses_nvram() { Some(&self.state.nvram) } else { None }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if self.state.game.uses_nvram() {
            let n = data.len().min(self.state.nvram.len());
            self.state.nvram[..n].copy_from_slice(&data[..n]);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.shared_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SEIC", 1, |io, _| {
            self.main_cpu.state(io);
            self.mcu.state(io);
            self.state.shared_ram.state(io);
            self.state.spriteram1.state(io);
            self.state.spriteram2.state(io);
            self.state.videoram.state(io);
            self.state.row_scroll.state(io);
            self.state.colorram.state(io);
            self.state.nvram.state(io);
            self.state.ay.state(io);
            self.state.ay_addr.state(io);
            self.state.portb.state(io);
            self.state.irq_mask.state(io);
            self.state.irq_pending.state(io);
            self.state.flip_screen.state(io);
            self.state.mcu_reset_pulse.state(io);
            self.state.dac_value.state(io);
            self.sample_frac.state(io);
            self.main_frac.state(io);
            self.mcu_frac.state(io);
            self.ay_frac.state(io);
            self.dc_blocker.state(io);
            self.mixer.state(io);
        });
    }
}
