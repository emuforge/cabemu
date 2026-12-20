//! Konami Bishi Bashi Champ / Super Bishi Bashi Champ (`GS562`, 1996-1998) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Motorola MC68000 @ 12.000 MHz (`24 MHz / 2`, no separate sound CPU)
//! - Sound: Yamaha YMZ280B (PCMD8) 8-channel ADPCM/PCM @ 16.9344 MHz (`44,100 Hz` native,
//!   `/IRQ` -> M68000 IPL 1)
//! - Video: Konami `056832` (8bpp planar, `default_layer_assoc = false`, offsets `-2, 2, 4, 6`,
//!   `bishi_rom_word_r` with `control2 & 0x1000` bank select), `055555` priority encoder,
//!   `054338` color combiner/backdrop/shadows, and 4096-entry `xBGR_888` palette RAM
//!   (`0xB00000..=0xB03FFF`, mirror read `0xB04000..=0xB047FF`)
//! - Screen: `288x224` visible (`origin = (29, 16)`, `512x256` total) @ `60.0 Hz`
//! - Inputs: 3-player Red/Green/Blue + Start (`bishi`, `sbishik`, `sbishika`) and 2-player
//!   variant (`sbishi`, where P2 maps to hardware P3 bits `0..=3`)
//!
//! Hardware facts derived from audited MAME `mame0289` (`bishi.cpp`, `BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{YMZ280B, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};
use forge_ymz280b::Ymz280b;

use super::common::konami_sortlayers4;
use crate::konami::chips::{
    GfxBank, K054338, K055555, K056832, K056832Bpp, KonamiPalFormat, KonamiPalette, KonamiSurface,
    k056832::K056832Tile, misc::k55,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Registered driver family identifier for Konami Bishi Bashi Champ (`GS562`).
pub const DRIVER_ID: &str = "konami_bishi";

const SCREEN_W: u32 = 288;
const SCREEN_H: u32 = 224;
const ORIGIN_X: i32 = 29;
const ORIGIN_Y: i32 = 16;
const REFRESH_HZ: f64 = 60.0;
const TOTAL_SCANLINES: usize = 256;
const VBLANK_OUT_SCANLINE: usize = 240;

const M68K_CLOCK_HZ: u64 = 12_000_000;
const YMZ_NATIVE_RATE: u64 = 44_100; // 16,934,400 / 384

const LAYER_COLORBASE: [usize; 4] = [0x00, 0x40, 0x80, 0xC0];

fn write_xbgr888_byte(pal: &mut KonamiPalette, offset: usize, val: u8) {
    if offset >= pal.ram.len() {
        return;
    }
    pal.ram[offset] = val;
    let idx = offset >> 2;
    let base = idx << 2;
    // xBGR_888 across two big-endian 16-bit words: Word 0 = 00 BB, Word 1 = GG RR.
    let b = pal.ram[base + 1];
    let g = pal.ram[base + 2];
    let r = pal.ram[base + 3];
    pal.rgba[idx] = [r, g, b, 0xFF];
}

fn rebuild_xbgr888_palette(pal: &mut KonamiPalette) {
    for (idx, dst) in pal.rgba.iter_mut().enumerate() {
        let base = idx << 2;
        let b = pal.ram[base + 1];
        let g = pal.ram[base + 2];
        let r = pal.ram[base + 3];
        *dst = [r, g, b, 0xFF];
    }
}

fn scale_cycles(base: f64, speed_pct: u32) -> f64 {
    let pct = speed_pct.clamp(25, 400);
    base * f64::from(pct) / 100.0
}

struct BishiBoard {
    // Immutable ROMs and decoded graphics
    main_rom: Vec<u8>,
    tile_rom: Vec<u8>,
    ymz_rom: Vec<u8>,
    tile_gfx: GfxBank,
    is_2players: bool,

    // Main RAM & control
    work_ram: [u8; 0x8000],
    cur_control: u16,
    cur_control2: u16,
    lamps: u16,
    irq3_hold: bool,
    irq4_hold: bool,

    // Video ASICs & palette
    k056832: K056832,
    k054338: K054338,
    k055555: K055555,
    palette: KonamiPalette,

    // Audio (YMZ280B synced directly to M68000 cycles)
    ymz: Ymz280b,
    ymz_sync_cycle: u64,
    ymz_accum: u64,
    cpu_speed_pct: u64,
    ymz_buf: Vec<i16>,
    render_audio: bool,

    // Inputs & DIPs
    port_dsw: u16,
    port_system: u16,
    port_inputs: u16,
}

impl BishiBoard {
    fn sync_ymz(&mut self, cpu_cycle: u64) {
        if cpu_cycle <= self.ymz_sync_cycle {
            return;
        }
        let delta = cpu_cycle - self.ymz_sync_cycle;
        self.ymz_sync_cycle = cpu_cycle;

        // Effective M68K Hz = M68K_CLOCK_HZ * cpu_speed_pct / 100.
        // Reduced by 300: 44,100 / 300 = 147, 12,000,000 / 300 = 40,000.
        let num = 147u64 * 100;
        let den = 40_000u64 * self.cpu_speed_pct.clamp(25, 400);
        self.ymz_accum = self.ymz_accum.saturating_add(delta.saturating_mul(num));
        while self.ymz_accum >= den {
            self.ymz_accum -= den;
            let (l, r) = self.ymz.step_sample_stereo(&self.ymz_rom);
            if self.render_audio {
                self.ymz_buf.push(l);
                self.ymz_buf.push(r);
            }
        }
    }

    fn read_k056832_rom(&self, word_offset: usize) -> u16 {
        let mut ouroffs = (word_offset >> 1) * 8;
        if (word_offset & 1) != 0 {
            ouroffs += 1;
        }
        if (self.cur_control2 & 0x1000) != 0 {
            ouroffs += 4;
        }
        self.k056832.bishi_rom_word_r(ouroffs, &self.tile_rom)
    }

    fn read_u16_internal(&mut self, addr: u32, at: u64) -> u16 {
        let a = (addr & 0x00FF_FFFF) as usize;
        match a {
            0x000000..=0x0FFFFF => {
                if a + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[a], self.main_rom[a + 1]])
                } else {
                    0
                }
            }
            0x400000..=0x407FFF => {
                let off = a - 0x400000;
                u16::from_be_bytes([self.work_ram[off], self.work_ram[off + 1]])
            }
            0x800000..=0x800001 => self.cur_control,
            0x800004..=0x800005 => self.port_dsw,
            0x800006..=0x800007 => self.port_system,
            0x800008..=0x800009 => self.port_inputs,
            0x880000..=0x880003 => {
                self.sync_ymz(at);
                let port = ((a & 2) >> 1) as u8;
                let v = self.ymz.read_port(port, &self.ymz_rom);
                u16::from(v) << 8
            }
            0xA00000..=0xA01FFF => self.k056832.ram_word_r((a - 0xA00000) >> 1),
            0xB00000..=0xB03FFF => self.palette.read_u16((a - 0xB00000) >> 1),
            0xB04000..=0xB047FF => self.palette.read_u16((a - 0xB04000) >> 1),
            0xC00000..=0xC01FFF => self.read_k056832_rom((a - 0xC00000) >> 1),
            _ => 0,
        }
    }

    fn write_u16_masked(&mut self, addr: u32, data: u16, mask: u16, at: u64) {
        let a = (addr & 0x00FF_FFFE) as usize;
        match a {
            0x400000..=0x407FFF => {
                let off = a - 0x400000;
                if (mask & 0xFF00) != 0 {
                    self.work_ram[off] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.work_ram[off + 1] = data as u8;
                }
            }
            0x800000..=0x800001 => {
                self.cur_control = (self.cur_control & !mask) | (data & mask);
            }
            0x810000..=0x810003 => {
                self.cur_control2 = (self.cur_control2 & !mask) | (data & mask);
            }
            0x820000..=0x820001 => {
                self.lamps = (!data) & 0x0FFF;
            }
            0x830000..=0x83003F => self.k056832.word_w((a & 0x3F) >> 1, data, mask),
            0x840000..=0x840007 => self.k056832.b_word_w((a & 7) >> 1, data, mask),
            0x850000..=0x85001F => self.k054338.write_word((a & 0x1F) >> 1, data, mask),
            0x870000..=0x8700FF => self.k055555.write_word((a & 0xFF) >> 1, data, mask),
            0x880000..=0x880003 => {
                if (mask & 0xFF00) != 0 {
                    self.sync_ymz(at);
                    let port = ((a & 2) >> 1) as u8;
                    self.ymz.write_port(port, (data >> 8) as u8);
                }
            }
            0xA00000..=0xA01FFF => self.k056832.ram_word_w((a - 0xA00000) >> 1, data, mask),
            0xB00000..=0xB03FFF => {
                let off = a - 0xB00000;
                if (mask & 0xFF00) != 0 {
                    write_xbgr888_byte(&mut self.palette, off, (data >> 8) as u8);
                }
                if (mask & 0x00FF) != 0 {
                    write_xbgr888_byte(&mut self.palette, off + 1, data as u8);
                }
            }
            _ => {}
        }
    }
}

struct BishiBus<'a> {
    board: &'a mut BishiBoard,
}

impl M68kBus for BishiBus<'_> {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let a = (addr & 0x00FF_FFFF) as usize;
        if a <= 0x0FFFFF {
            return self.board.main_rom.get(a).copied().unwrap_or(0);
        }
        if (0x400000..=0x407FFF).contains(&a) {
            return self.board.work_ram[a - 0x400000];
        }
        if (0x880000..=0x880003).contains(&a) {
            if (a & 1) == 0 {
                self.board.sync_ymz(at);
                let port = ((a & 2) >> 1) as u8;
                return self.board.ymz.read_port(port, &self.board.ymz_rom);
            }
            return 0xFF;
        }
        let w = self.board.read_u16_internal(addr & !1, at);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        self.board.read_u16_internal(addr & !1, at)
    }

    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        if (addr & 1) == 0 {
            self.board.write_u16_masked(addr, u16::from(val) << 8, 0xFF00, at);
        } else {
            self.board.write_u16_masked(addr & !1, u16::from(val), 0x00FF, at);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        self.board.write_u16_masked(addr & !1, val, 0xFFFF, at);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.board.sync_ymz(at);
        if self.board.irq4_hold {
            4
        } else if self.board.irq3_hold {
            3
        } else if self.board.ymz.irq() {
            1
        } else {
            0
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.irq4_hold || self.board.irq3_hold || self.board.ymz.irq() {
            return at;
        }
        // If YMZ280B IRQ is armed and audio is active, check at next sample boundary.
        if self.board.ymz.irq_enable && self.board.ymz.irq_mask != 0 && self.board.ymz.key_on_enable
        {
            let num = 147u64 * 100;
            let den = 40_000u64 * self.board.cpu_speed_pct.clamp(25, 400);
            let rem = den.saturating_sub(self.board.ymz_accum).div_ceil(num).max(1);
            return self.board.ymz_sync_cycle.saturating_add(rem).max(at);
        }
        u64::MAX
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        match level {
            4 => self.board.irq4_hold = false,
            3 => self.board.irq3_hold = false,
            _ => {}
        }
        None
    }

    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        (0x880000..=0x880003).contains(&a)
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        a <= 0x0FFFFF || (0x400000..=0x407FFF).contains(&a)
    }
}

/// Konami Bishi Bashi Champ / Super Bishi Bashi Champ (`GS562`) arcade board driver.
pub struct BishiDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: M68kCpu,
    board: BishiBoard,
    surface: KonamiSurface,
    mixer: AudioMixer,
    audio_out: Vec<i16>,
    main_cycle_frac: f64,
    samples_per_frame_q16: u64,
    sample_frac_q16: u64,
    frame_number: u64,
}

impl BishiDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set
            .region("maincpu")
            .ok_or_else(|| "missing required ROM region 'maincpu'".to_owned())?
            .to_vec();
        let tile_rom = rom_set
            .region("k056832")
            .ok_or_else(|| "missing required ROM region 'k056832'".to_owned())?
            .to_vec();
        let ymz_rom = rom_set
            .region("ymz")
            .ok_or_else(|| "missing required ROM region 'ymz'".to_owned())?
            .to_vec();

        let tile_gfx = GfxBank::decode_k056832(&tile_rom, K056832Bpp::Bpp8);
        let is_2players = rom_set.desc.shortname.eq_ignore_ascii_case("sbishi");

        let mut k056832 = K056832::new(tile_rom.len());
        k056832.default_layer_assoc = false;
        k056832.set_layer_offs(0, -2, 0);
        k056832.set_layer_offs(1, 2, 0);
        k056832.set_layer_offs(2, 4, 0);
        k056832.set_layer_offs(3, 6, 0);
        k056832.reset();

        let port_dsw = Self::compute_dsw(config);

        let board = BishiBoard {
            main_rom,
            tile_rom,
            ymz_rom,
            tile_gfx,
            is_2players,
            work_ram: [0; 0x8000],
            cur_control: 0,
            cur_control2: 0,
            lamps: 0,
            irq3_hold: false,
            irq4_hold: false,
            k056832,
            k054338: K054338::new(),
            k055555: K055555::new(),
            palette: KonamiPalette::new(4096, KonamiPalFormat::Rgb888WordPair),
            ymz: Ymz280b::new(),
            ymz_sync_cycle: 0,
            ymz_accum: 0,
            cpu_speed_pct: u64::from(config.cpu_speed_percent.clamp(25, 400)),
            ymz_buf: Vec::with_capacity(2048),
            render_audio: true,
            port_dsw,
            port_system: 0xFFFF,
            port_inputs: 0xFFFF,
        };

        let samples_per_frame_q16 =
            ((f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ) * 65536.0).round() as u64;

        let mut drv = Self {
            desc: rom_set.desc,
            config: *config,
            main_cpu: M68kCpu::new(),
            board,
            surface: KonamiSurface::new(SCREEN_W, SCREEN_H, ORIGIN_X, ORIGIN_Y),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_out: Vec::with_capacity(2048),
            main_cycle_frac: 0.0,
            samples_per_frame_q16,
            sample_frac_q16: 0,
            frame_number: 0,
        };
        drv.reset();
        Ok(drv)
    }

    fn compute_dsw(config: &DriverConfig) -> u16 {
        // Default DSW from bishi.cpp:
        // Difficulty = Medium (0x0004), Lives = 3 (0x0028), Demo Sounds = All (0x00C0),
        // Coinage = 1C/1C (0x0F00), Free Play = No (0x1000), Slack Difficulty = Off (0x2000),
        // Title Demo = Every (0x0000), Gamedemo = 7 Kinds (0x0000) -> 0x3FEC.
        let mut dsw = if config.dip_a != 0 || config.dip_b != 0 {
            u16::from_be_bytes([config.dip_b, config.dip_a])
        } else {
            0x3FECu16
        };
        if config.dip_a == 0 && config.dip_b == 0 {
            let diff: Option<u16> = match config.difficulty {
                Difficulty::Default => None,
                Difficulty::Easiest => Some(0x0007),
                Difficulty::Easy => Some(0x0005),
                Difficulty::Normal => Some(0x0004),
                Difficulty::Hard => Some(0x0002),
                Difficulty::Hardest => Some(0x0000),
            };
            if let Some(d) = diff {
                dsw = (dsw & !0x0007) | d;
            }
        }
        if config.free_play {
            dsw &= !0x1000;
        }
        dsw
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let mut sys = 0xFFFFu16;
        if input.pads[0].has(ArcadePad::COIN)
            || input.pads[1].has(ArcadePad::COIN)
            || input.pads[2].has(ArcadePad::COIN)
        {
            sys &= !0x0800;
        }
        self.board.port_system = sys;

        let mut inp = 0xFFFFu16;
        // Player 1: bits 8..=11 (Blue=BTN3, Green=BTN2, Red=BTN1, Start)
        let p1 = input.pads[0];
        if p1.has(ArcadePad::BTN3) {
            inp &= !0x0100;
        }
        if p1.has(ArcadePad::BTN2) {
            inp &= !0x0200;
        }
        if p1.has(ArcadePad::BTN1) {
            inp &= !0x0400;
        }
        if p1.has(ArcadePad::START) {
            inp &= !0x0800;
        }

        if self.board.is_2players {
            // 2-player variant (sbishi): P2 maps to hardware P3 bits 0..=3!
            let p2 = input.pads[1];
            if p2.has(ArcadePad::BTN3) {
                inp &= !0x0001;
            }
            if p2.has(ArcadePad::BTN2) {
                inp &= !0x0002;
            }
            if p2.has(ArcadePad::BTN1) {
                inp &= !0x0004;
            }
            if p2.has(ArcadePad::START) {
                inp &= !0x0008;
            }
        } else {
            // 3-player variants (bishi, sbishik, sbishika): P2 -> bits 12..=15, P3 -> bits 0..=3.
            let p2 = input.pads[1];
            if p2.has(ArcadePad::BTN3) {
                inp &= !0x1000;
            }
            if p2.has(ArcadePad::BTN2) {
                inp &= !0x2000;
            }
            if p2.has(ArcadePad::BTN1) {
                inp &= !0x4000;
            }
            if p2.has(ArcadePad::START) {
                inp &= !0x8000;
            }

            let p3 = input.pads[2];
            if p3.has(ArcadePad::BTN3) {
                inp &= !0x0001;
            }
            if p3.has(ArcadePad::BTN2) {
                inp &= !0x0002;
            }
            if p3.has(ArcadePad::BTN1) {
                inp &= !0x0004;
            }
            if p3.has(ArcadePad::START) {
                inp &= !0x0008;
            }
        }

        if input.service_active
            || input.pads[0].has(ArcadePad::TEST)
            || input.pads[1].has(ArcadePad::TEST)
        {
            inp &= !0x0040;
        }
        if input.pads[0].has(ArcadePad::SERVICE) || input.pads[1].has(ArcadePad::SERVICE) {
            inp &= !0x0080;
        }
        self.board.port_inputs = inp;

        if input.dip_a != 0 || input.dip_b != 0 {
            let mut dsw = u16::from_be_bytes([input.dip_b, input.dip_a]);
            if self.config.free_play {
                dsw &= !0x1000;
            }
            self.board.port_dsw = dsw;
        }
    }

    fn render_video(&mut self) {
        const PRIS: [usize; 4] = [k55::PRI_A_0, k55::PRI_B_0, k55::PRI_C, k55::PRI_D];
        const ENABLES: [u8; 4] = [0x01, 0x02, 0x04, 0x08];

        self.board.k054338.update_shadows(&mut self.board.palette);
        self.surface.clear(self.board.k054338.solid_bg_rgba());

        let mut layers = [0i32, 1, 2, 3];
        let mut layerpri = [0i32; 4];
        for (dst, &reg) in layerpri.iter_mut().zip(PRIS.iter()) {
            *dst = i32::from(self.board.k055555.read_reg(reg));
        }
        konami_sortlayers4(&mut layers, &mut layerpri);

        let inp_en = self.board.k055555.read_reg(k55::INPUT_ENABLES);
        for (i, &layer_i) in layers.iter().enumerate() {
            let layer = layer_i as usize;
            if (inp_en & ENABLES[layer]) != 0 {
                self.board.k056832.draw_layer(
                    &mut self.surface,
                    layer,
                    &self.board.tile_gfx,
                    &self.board.palette,
                    false,
                    None,
                    1u8 << i,
                    0xFF,
                    |l, code, raw_color, flip_x, flip_y, _attr| K056832Tile {
                        code,
                        color: LAYER_COLORBASE[l] + (raw_color & 0xF0),
                        flip_x,
                        flip_y,
                        category: 0,
                    },
                );
            }
        }
    }
}

impl ArcadeDriver for BishiDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let mode = if self.board.is_2players { "2P" } else { "3P" };
        format!(
            "Konami GS562 ({mode}): M68000 @ 12.00 MHz, K056832 (8bpp), K055555, K054338, YMZ280B @ 16.9344 MHz"
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        self.sample_frac_q16 += self.samples_per_frame_q16;
        let out_frames = (self.sample_frac_q16 >> 16) as usize;
        self.sample_frac_q16 &= 0xFFFF;

        self.board.render_audio = render_audio;
        self.board.ymz_buf.clear();
        if render_audio {
            self.mixer.begin_frame(out_frames);
        }

        let main_per_line = scale_cycles(
            (M68K_CLOCK_HZ as f64) / REFRESH_HZ / (TOTAL_SCANLINES as f64),
            self.config.cpu_speed_percent,
        );

        for scanline in 0..TOTAL_SCANLINES {
            if (self.board.cur_control & 0x0800) != 0 {
                if scanline == 0 {
                    self.board.irq4_hold = true;
                    self.main_cpu.invalidate_irq_cache();
                } else if scanline == VBLANK_OUT_SCANLINE {
                    self.board.irq3_hold = true;
                    self.main_cpu.invalidate_irq_cache();
                }
            }

            self.main_cycle_frac += main_per_line;
            let budget = self.main_cycle_frac.floor() as u64;
            if budget > 0 {
                self.main_cycle_frac -= budget as f64;
                let target = self.main_cpu.cycles().saturating_add(budget);
                let mut bus = BishiBus { board: &mut self.board };
                self.main_cpu.run(&mut bus, target);
                let end_cyc = self.main_cpu.cycles();
                self.board.sync_ymz(end_cyc);
            }
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.mixer.mix_resampled_stereo(&self.board.ymz_buf, route(1.0, YMZ280B));
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }
        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.board.work_ram.fill(0);
        self.board.cur_control = 0;
        self.board.cur_control2 = 0;
        self.board.lamps = 0;
        self.board.irq3_hold = false;
        self.board.irq4_hold = false;

        self.board.k056832.reset();
        self.board.k054338.reset();
        self.board.k055555.reset();
        self.board.palette.reset();
        self.board.ymz.reset();
        self.board.ymz_accum = 0;
        self.board.ymz_buf.clear();

        {
            let mut bus = BishiBus { board: &mut self.board };
            self.main_cpu.reset(&mut bus);
        }
        self.board.ymz_sync_cycle = self.main_cpu.cycles();

        self.mixer.reset();
        self.audio_out.clear();
        self.main_cycle_frac = 0.0;
        self.sample_frac_q16 = 0;
        self.frame_number = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_sample_rate(&self) -> u32 {
        YMZ_NATIVE_RATE as u32
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio_out
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.board.port_dsw = Self::compute_dsw(config);
        self.board.cpu_speed_pct = u64::from(config.cpu_speed_percent.clamp(25, 400));
    }

    fn fast_boot_frames(&self) -> usize {
        180
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BSHB", 1, |io, _| {
            self.main_cpu.state(io);

            io.bytes(&mut self.board.work_ram);
            self.board.cur_control.state(io);
            self.board.cur_control2.state(io);
            self.board.lamps.state(io);
            self.board.irq3_hold.state(io);
            self.board.irq4_hold.state(io);

            self.board.k056832.state(io);
            self.board.k054338.state(io);
            self.board.k055555.state(io);
            self.board.palette.state(io);
            if io.loading() {
                rebuild_xbgr888_palette(&mut self.board.palette);
            }

            self.board.ymz.state(io);
            self.board.ymz_sync_cycle.state(io);
            self.board.ymz_accum.state(io);
            self.board.cpu_speed_pct.state(io);

            self.board.port_dsw.state(io);
            self.board.port_system.state(io);
            self.board.port_inputs.state(io);

            self.mixer.state(io);
            self.main_cycle_frac.state(io);
            self.sample_frac_q16.state(io);
            self.frame_number.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.work_ram)
    }
}

/// Constructs a Konami Bishi Bashi Champ / Super Bishi Bashi Champ (`GS562`) arcade board driver.
///
/// # Errors
/// Returns an error if any required ROM region (`maincpu`, `k056832`, or `ymz`) is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(BishiDriver::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use super::super::roms::BISHI_ROM_SETS;
    use super::*;

    fn make_synthetic_driver(is_2players: bool) -> BishiDriver {
        let mut main_rom = vec![0u8; 0x2000];
        main_rom[0..4].copy_from_slice(&0x0040_7FFEu32.to_be_bytes());
        main_rom[4..8].copy_from_slice(&0x0000_0100u32.to_be_bytes());
        main_rom[0x100] = 0x60;
        main_rom[0x101] = 0xFE;

        let mut k056832 = K056832::new(0x4000);
        k056832.default_layer_assoc = false;
        k056832.set_layer_offs(0, -2, 0);
        k056832.set_layer_offs(1, 2, 0);
        k056832.set_layer_offs(2, 4, 0);
        k056832.set_layer_offs(3, 6, 0);
        k056832.reset();

        let board = BishiBoard {
            main_rom,
            tile_rom: (0u8..=255).cycle().take(0x8000).collect(),
            ymz_rom: vec![0u8; 0x400],
            tile_gfx: GfxBank::decode_k056832(&[0u8; 0x400], K056832Bpp::Bpp8),
            is_2players,
            work_ram: [0; 0x8000],
            cur_control: 0,
            cur_control2: 0,
            lamps: 0,
            irq3_hold: false,
            irq4_hold: false,
            k056832,
            k054338: K054338::new(),
            k055555: K055555::new(),
            palette: KonamiPalette::new(4096, KonamiPalFormat::Rgb888WordPair),
            ymz: Ymz280b::new(),
            ymz_sync_cycle: 0,
            ymz_accum: 0,
            cpu_speed_pct: 100,
            ymz_buf: Vec::new(),
            render_audio: false,
            port_dsw: 0x3FEC,
            port_system: 0xFFFF,
            port_inputs: 0xFFFF,
        };

        let mut drv = BishiDriver {
            desc: BISHI_ROM_SETS[usize::from(is_2players)],
            config: DriverConfig::default(),
            main_cpu: M68kCpu::new(),
            board,
            surface: KonamiSurface::new(SCREEN_W, SCREEN_H, ORIGIN_X, ORIGIN_Y),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_out: Vec::new(),
            main_cycle_frac: 0.0,
            samples_per_frame_q16: 735 << 16,
            sample_frac_q16: 0,
            frame_number: 0,
        };
        drv.reset();
        drv
    }

    #[test]
    fn xbgr888_palette_mirror_rom_readback_and_savestate_work() {
        let mut drv = make_synthetic_driver(false);
        {
            let mut bus = BishiBus { board: &mut drv.board };
            // Entry 1 at 0xB00004..=0xB00007: Word 0 = 0x0011 (B=0x11), Word 1 = 0x2233 (G=0x22, R=0x33)
            bus.write_word(0xB00004, 0x0011, 0);
            bus.write_word(0xB00006, 0x2233, 0);
            // Mirror read at 0xB04004..0xB04007 returns exact same words.
            assert_eq!(bus.read_word(0xB04004, 0), 0x0011);
            assert_eq!(bus.read_word(0xB04006, 0), 0x2233);

            // ROM readback at 0xC00000 with control2 bit 12 toggling +4 byte offset.
            bus.write_word(0x810000, 0x0000, 0);
            let w_lo = bus.read_word(0xC00000, 0);
            bus.write_word(0x810000, 0x1000, 0);
            let w_hi = bus.read_word(0xC00000, 0);
            assert_eq!(w_lo, 0x0002); // tile_rom[0] << 8 | tile_rom[2]
            assert_eq!(w_hi, 0x0406); // tile_rom[4] << 8 | tile_rom[6]
        }
        assert_eq!(drv.board.palette.get(1), [0x33, 0x22, 0x11, 0xFF]);

        let mut save_io = StateIo::save();
        drv.state(&mut save_io);
        let bytes = save_io.into_bytes();

        let mut restored = make_synthetic_driver(false);
        let mut load_io = StateIo::load(bytes);
        restored.state(&mut load_io);
        assert!(load_io.failed().is_none());
        // Must stay xBGR_888 ([0x33, 0x22, 0x11, 0xFF]), NOT Rgb888 ([0x11, 0x22, 0x33, 0xFF])!
        assert_eq!(restored.board.palette.get(1), [0x33, 0x22, 0x11, 0xFF]);
    }

    #[test]
    fn two_player_and_three_player_inputs_map_correctly() {
        let mut drv2p = make_synthetic_driver(true);
        let mut inp = FrameInput::default();
        inp.pads[0] = ArcadePad(ArcadePad::BTN1); // P1 Red -> bit 10 (0x0400)
        inp.pads[1] = ArcadePad(ArcadePad::BTN2 | ArcadePad::START); // P2 -> P3 bits 1 & 3 (0x000A)
        drv2p.update_inputs(&inp);
        assert_eq!(drv2p.board.port_inputs & 0x0400, 0);
        assert_eq!(drv2p.board.port_inputs & 0x000A, 0);
        assert_eq!(drv2p.board.port_inputs & 0xF000, 0xF000);

        let mut drv3p = make_synthetic_driver(false);
        inp.pads[2] = ArcadePad(ArcadePad::BTN3); // P3 Blue -> bit 0 (0x0001)
        drv3p.update_inputs(&inp);
        assert_eq!(drv3p.board.port_inputs & 0x0400, 0); // P1 Red
        assert_eq!(drv3p.board.port_inputs & 0xA000, 0); // P2 Green + Start
        assert_eq!(drv3p.board.port_inputs & 0x0001, 0); // P3 Blue
    }
}
