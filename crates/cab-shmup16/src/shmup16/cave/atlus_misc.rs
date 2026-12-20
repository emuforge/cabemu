//! Atlus 68000 sibling arcade board drivers: Oh My God! / Naname de Magic!
//! (`atlus/ohmygod.cpp`) and Pata Pata Panic (`atlus/patapata.cpp`).
//!
//! Hardware memory maps, tilemap/sprite formats, OKI6295 banking, and DIP layouts
//! are derived from audited MAME `mame0289` (`src/mame/atlus/ohmygod.cpp` and
//! `src/mame/atlus/patapata.cpp`, `BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};

use crate::shmup16::cave::video::{TileFormat, decode_tiles, xgrb555_to_rgba};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver ID for Oh My God! / Naname de Magic!.
pub const OHMYGOD_DRIVER_ID: &str = "atlus_ohmygod";
/// Driver ID for Pata Pata Panic.
pub const PATAPATA_DRIVER_ID: &str = "atlus_patapata";

/// Constructs an Oh My God! / Naname de Magic! board instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_ohmygod(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(OhMyGodBoard::new(rom_set, config)?))
}

/// Constructs a Pata Pata Panic board instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_patapata(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(PataPataBoard::new(rom_set, config)?))
}

fn decode_16x16_4bpp_msb(raw: &[u8]) -> Vec<u8> {
    let num = raw.len() / 128;
    let mut out = vec![0u8; num * 256];
    for t in 0..num {
        let s = &raw[t * 128..t * 128 + 128];
        let d = &mut out[t * 256..t * 256 + 256];
        for i in 0..128 {
            d[i * 2] = s[i] >> 4;
            d[i * 2 + 1] = s[i] & 0x0F;
        }
    }
    out
}

/// Decodes MAME `gfx_8x8x4_col_2x2_group_packed_msb` 16x16 tiles (4x 8x8 tiles in column-major order).
fn decode_16x16_col2x2_4bpp_msb(raw: &[u8]) -> Vec<u8> {
    let tiles8 = decode_tiles(raw, TileFormat::Bpp4Msb);
    let num16 = (tiles8.len() / 64) / 4;
    let mut out = vec![0u8; num16 * 256];
    for t in 0..num16 {
        // MAME col_2x2_group: sub-tiles (0,0)=+0, (0,1)=+1, (1,0)=+2, (1,1)=+3
        let subs = [
            &tiles8[(t * 4) * 64..(t * 4 + 1) * 64],
            &tiles8[(t * 4 + 1) * 64..(t * 4 + 2) * 64],
            &tiles8[(t * 4 + 2) * 64..(t * 4 + 3) * 64],
            &tiles8[(t * 4 + 3) * 64..(t * 4 + 4) * 64],
        ];
        let dst = &mut out[t * 256..t * 256 + 256];
        for sy in 0..8 {
            dst[sy * 16..sy * 16 + 8].copy_from_slice(&subs[0][sy * 8..sy * 8 + 8]);
            dst[(sy + 8) * 16..(sy + 8) * 16 + 8].copy_from_slice(&subs[1][sy * 8..sy * 8 + 8]);
            dst[sy * 16 + 8..sy * 16 + 16].copy_from_slice(&subs[2][sy * 8..sy * 8 + 8]);
            dst[(sy + 8) * 16 + 8..(sy + 8) * 16 + 16]
                .copy_from_slice(&subs[3][sy * 8..sy * 8 + 8]);
        }
    }
    out
}

/// Converts MAME `RRRRGGGGBBBBRGBx` 16-bit palette word to RGBA8888.
#[inline]
const fn r4g4b4rgbx_to_rgba(word: u16) -> [u8; 4] {
    let r5 = (((word >> 12) & 0x0F) << 1) | ((word >> 3) & 1);
    let g5 = (((word >> 8) & 0x0F) << 1) | ((word >> 2) & 1);
    let b5 = (((word >> 4) & 0x0F) << 1) | ((word >> 1) & 1);
    let r = ((r5 << 3) | (r5 >> 2)) as u8;
    let g = ((g5 << 3) | (g5 >> 2)) as u8;
    let b = ((b5 << 3) | (b5 >> 2)) as u8;
    [r, g, b, 0xFF]
}

struct OhMyGodBoard {
    desc: &'static RomSetDesc,
    is_naname: bool,
    m68k: M68kCpu,
    cpu_speed_percent: u32,
    main_rom: Vec<u8>,
    chars_gfx: Vec<u8>,
    sprites_gfx: Vec<u8>,
    oki_raw: Vec<u8>,
    oki_view: Vec<u8>,
    oki: Oki6295,
    oki_phase: f64,
    oki_buf: Vec<i16>,

    ram30: Vec<u16>,
    ram70: Vec<u16>,
    pal_ram: Vec<u16>,
    pal_rgba: Vec<[u8; 4]>,
    scrollx: u16,
    scrolly: u16,
    spritebank: u8,
    sndbank: u8,
    vblank_irq: bool,
    /// Cycles elapsed since last watchdog reset read at `0xC00000` (3 s = `36_000_000` cycles).
    watchdog_cycles: u64,
    watchdog_kicked: bool,

    input: FrameInput,
    free_play: bool,
    difficulty: Difficulty,
    mixer: AudioMixer,
    audio_phase: f64,
    fb: Framebuffer,
}

impl OhMyGodBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom =
            rom_set.region("maincpu").ok_or("missing ohmygod 'maincpu' region")?.to_vec();
        let chars_raw = rom_set.region("chars").ok_or("missing ohmygod 'chars' region")?;
        let sprites_raw = rom_set.region("sprites").ok_or("missing ohmygod 'sprites' region")?;
        let oki_raw = rom_set.region("oki").map(<[u8]>::to_vec).unwrap_or_default();

        let mut b = Self {
            desc: rom_set.desc,
            is_naname: rom_set.desc.shortname == "naname",
            m68k: M68kCpu::new(),
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
            main_rom,
            chars_gfx: decode_tiles(chars_raw, TileFormat::Bpp4Msb),
            sprites_gfx: decode_16x16_4bpp_msb(sprites_raw),
            oki_raw,
            oki_view: vec![0u8; 0x4_0000],
            oki: Oki6295::new(true),
            oki_phase: 0.0,
            oki_buf: Vec::with_capacity(512),
            ram30: vec![0u16; 0x8000],
            ram70: vec![0u16; 0x8000],
            pal_ram: vec![0u16; 1024],
            pal_rgba: vec![[0, 0, 0, 0xFF]; 1024],
            scrollx: 0,
            scrolly: 0,
            spritebank: 0,
            sndbank: 0,
            vblank_irq: false,
            watchdog_cycles: 0,
            watchdog_kicked: false,
            input: FrameInput::default(),
            free_play: config.free_play,
            difficulty: config.difficulty,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_phase: 0.0,
            fb: Framebuffer::new(320, 240),
        };
        b.rebuild_oki_view();
        b.reset();
        Ok(b)
    }

    fn rebuild_oki_view(&mut self) {
        self.oki_view.fill(0);
        if self.oki_raw.is_empty() {
            return;
        }
        let lo_len = 0x2_0000.min(self.oki_raw.len());
        self.oki_view[..lo_len].copy_from_slice(&self.oki_raw[..lo_len]);
        let num_banks = (self.oki_raw.len() / 0x2_0000).max(1);
        let hi_off = (usize::from(self.sndbank) % num_banks) * 0x2_0000;
        let hi_len = 0x2_0000.min(self.oki_raw.len().saturating_sub(hi_off));
        self.oki_view[0x2_0000..0x2_0000 + hi_len]
            .copy_from_slice(&self.oki_raw[hi_off..hi_off + hi_len]);
    }

    fn read_player(&self, p: usize) -> u16 {
        let pad = self.input.pads[p];
        let ax = self.input.axes[p][0];
        let ay = self.input.axes[p][1];
        let mut v = 0xFFFFu16;
        if pad.has(ArcadePad::UP) || ay > 10_000 {
            v &= !0x0001;
        }
        if pad.has(ArcadePad::DOWN) || ay < -10_000 {
            v &= !0x0002;
        }
        if pad.has(ArcadePad::LEFT) || ax < -10_000 {
            v &= !0x0004;
        }
        if pad.has(ArcadePad::RIGHT) || ax > 10_000 {
            v &= !0x0008;
        }
        if pad.has(ArcadePad::BTN1) {
            v &= !0x0010;
        }
        if pad.has(ArcadePad::START) {
            v &= !0x0080;
        }
        if pad.has(ArcadePad::COIN) {
            v &= !0x0100;
        }
        if p == 0 && (self.input.service_active || pad.has(ArcadePad::TEST)) {
            v &= !0x0200;
        }
        if p == 1 && (pad.has(ArcadePad::SERVICE) || self.input.pads[0].has(ArcadePad::SERVICE)) {
            v &= !0x0200;
        }
        v
    }

    fn read_dsw1(&self) -> u16 {
        if self.free_play { 0x00FF } else { 0xFFFF }
    }

    fn read_dsw2(&self) -> u16 {
        let diff: u16 = match self.difficulty {
            Difficulty::Default | Difficulty::Normal => 0x0300,
            Difficulty::Easiest | Difficulty::Easy => 0x0200,
            Difficulty::Hard => 0x0100,
            Difficulty::Hardest => 0x0000,
        };
        !0x0300 | diff
    }

    fn render_frame(&mut self) {
        let vis_x = 12 * 8;
        let vis_w = 320usize;
        let vis_h = 240usize;
        let sx = i32::from(self.scrollx).wrapping_sub(0x81EC);
        let sy = i32::from(self.scrolly).wrapping_sub(0x81EF);
        let num_chars = (self.chars_gfx.len() / 64).max(1);
        let dst = self.fb.rgba_mut();

        // Tilemap (64x64 of 8x8 tiles in ram30[0x2000..0x4000])
        for dy in 0..vis_h {
            let map_y = (dy as i32 + sy) & 511;
            let trow = (map_y as usize) >> 3;
            let py = (map_y as usize) & 7;
            for dx in 0..vis_w {
                let map_x = (vis_x + dx as i32 + sx) & 511;
                let tcol = (map_x as usize) >> 3;
                let px = (map_x as usize) & 7;
                let tidx = trow * 64 + tcol;
                let attr = self.ram30[0x2000 + tidx * 2];
                let code = usize::from(self.ram30[0x2000 + tidx * 2 + 1]) % num_chars;
                let color = usize::from((attr >> 8) & 0x0F);
                let pen = usize::from(self.chars_gfx[code * 64 + py * 8 + px]);
                let rgba = self.pal_rgba[(color * 16 + pen) & 0x3FF];
                let off = (dy * vis_w + dx) * 4;
                dst[off..off + 4].copy_from_slice(&rgba);
            }
        }

        // Sprites (0x4000 bytes = 2 banks of 0x2000 bytes = 0x1000 words)
        let sr_base = if self.spritebank != 0 { 0x1000usize } else { 0 };
        let num_spr = (self.sprites_gfx.len() / 256).max(1);
        for offs in (0..0x1000usize).step_by(4) {
            let w0 = self.ram70[sr_base + offs];
            let w1 = self.ram70[sr_base + offs + 1];
            let w2 = self.ram70[sr_base + offs + 2];
            let w3 = self.ram70[sr_base + offs + 3];
            let code = usize::from(w3 & 0x0FFF) % num_spr;
            let color = usize::from(w2 & 0x000F);
            let flipx = (w3 & 0x8000) != 0;
            let spx = i32::from(w0) - 29 - vis_x;
            let spy = i32::from(w1 as i16);
            if spx + 16 <= 0 || spx >= vis_w as i32 || spy + 16 <= 0 || spy >= vis_h as i32 {
                continue;
            }
            let gfx = &self.sprites_gfx[code * 256..code * 256 + 256];
            for py in 0..16i32 {
                let y = spy + py;
                if y < 0 || y >= vis_h as i32 {
                    continue;
                }
                for px in 0..16i32 {
                    let x = spx + px;
                    if x < 0 || x >= vis_w as i32 {
                        continue;
                    }
                    let sx_in = if flipx { 15 - px } else { px } as usize;
                    let pen = usize::from(gfx[(py as usize) * 16 + sx_in]);
                    if pen != 0 {
                        let rgba = self.pal_rgba[(512 + color * 16 + pen) & 0x3FF];
                        let off = ((y as usize) * vis_w + (x as usize)) * 4;
                        dst[off..off + 4].copy_from_slice(&rgba);
                    }
                }
            }
        }
    }
}

struct OhMyGodBus<'a> {
    b: &'a mut OhMyGodBoard,
}

impl M68kBus for OhMyGodBus<'_> {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let w = self.read_word(addr & !1, at);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x00_0000..=0x07_FFFF => {
                let o = a as usize;
                if o + 1 < self.b.main_rom.len() {
                    u16::from_be_bytes([self.b.main_rom[o], self.b.main_rom[o + 1]])
                } else {
                    0xFFFF
                }
            }
            0x30_0000..=0x30_FFFF => self.b.ram30[((a - 0x30_0000) >> 1) as usize],
            0x60_0000..=0x60_07FF => self.b.pal_ram[((a - 0x60_0000) >> 1) as usize],
            0x70_0000..=0x70_FFFF => self.b.ram70[((a - 0x70_0000) >> 1) as usize],
            0x80_0000 => self.b.read_player(0),
            0x80_0002 => self.b.read_player(1),
            0xA0_0000 => self.b.read_dsw1(),
            0xA0_0002 => self.b.read_dsw2(),
            0xB0_0000 => 0x00F0 | u16::from(self.b.oki.read_status()),
            0xC0_0000 => {
                self.b.watchdog_kicked = true;
                0xFFFF
            }
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x00FF_FFFE;
        let is_hi = (addr & 1) == 0;
        let mask = if is_hi { 0xFF00 } else { 0x00FF };
        let data = if is_hi { u16::from(val) << 8 } else { u16::from(val) };
        match a {
            0x30_0000..=0x30_FFFF => {
                let s = &mut self.b.ram30[((a - 0x30_0000) >> 1) as usize];
                *s = (*s & !mask) | (data & mask);
            }
            0x40_0000 => self.b.scrollx = (self.b.scrollx & !mask) | (data & mask),
            0x40_0002 => self.b.scrolly = (self.b.scrolly & !mask) | (data & mask),
            0x60_0000..=0x60_07FF => {
                let idx = ((a - 0x60_0000) >> 1) as usize;
                self.b.pal_ram[idx] = (self.b.pal_ram[idx] & !mask) | (data & mask);
                self.b.pal_rgba[idx] = xgrb555_to_rgba(self.b.pal_ram[idx]);
            }
            0x70_0000..=0x70_FFFF => {
                let s = &mut self.b.ram70[((a - 0x70_0000) >> 1) as usize];
                *s = (*s & !mask) | (data & mask);
            }
            0x90_0000 if !is_hi => {
                let shift = if self.b.is_naname { 0 } else { 4 };
                let bank = (val >> shift) & 0x0F;
                if bank != self.b.sndbank {
                    self.b.sndbank = bank;
                    self.b.rebuild_oki_view();
                }
            }
            0xB0_0000 if !is_hi => self.b.oki.write(val, &self.b.oki_view),
            0xD0_0000 if is_hi => self.b.spritebank = (val >> 7) & 1,
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        self.write_byte(addr, (val >> 8) as u8, at);
        self.write_byte(addr + 1, (val & 0xFF) as u8, at);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.b.vblank_irq { 1 } else { 0 }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.b.vblank_irq = false;
        None
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.b.vblank_irq { at } else { u64::MAX }
    }
}

impl ArcadeDriver for OhMyGodBoard {
    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.ram30)
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Atlus Oh My God! (MC68000 12 MHz + OKI6295)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.input = *input;
        self.oki_buf.clear();
        let cycles = (12_000_000u64 * u64::from(self.cpu_speed_percent)) / (100 * 60);
        let mut cpu = std::mem::take(&mut self.m68k);
        let target = cpu.cycles().saturating_add(cycles);
        self.watchdog_kicked = false;
        {
            let mut bus = OhMyGodBus { b: self };
            crate::trace::run_m68k(&mut cpu, &mut bus, target, |_| true);
        }
        self.vblank_irq = true;
        cpu.invalidate_irq_cache();
        if self.watchdog_kicked {
            self.watchdog_cycles = 0;
        } else {
            self.watchdog_cycles = self.watchdog_cycles.saturating_add(cycles);
            // MAME `WATCHDOG_TIMER` 3 s timeout (`ohmygod.cpp`): soft-reset CPU preserving RAM
            // so the boot watchdog self-test (`$703FFC == $12345678` / `$704000 == $1234`) passes.
            if self.watchdog_cycles >= 36_000_000 {
                self.watchdog_cycles = 0;
                self.vblank_irq = false;
                self.scrollx = 0;
                self.scrolly = 0;
                self.spritebank = 0;
                self.sndbank = 0;
                self.oki.reset();
                self.rebuild_oki_view();
                let mut bus = OhMyGodBus { b: self };
                cpu.reset(&mut bus);
            }
        }
        self.m68k = cpu;

        let oki_rate = 2_000_000.0 / 132.0;
        self.oki_phase += oki_rate / 60.0;
        let cnt = self.oki_phase as usize;
        self.oki_phase -= cnt as f64;
        for _ in 0..cnt {
            let s = self.oki.step_sample(&self.oki_view);
            if render_audio {
                self.oki_buf.push(s);
            }
        }

        if render_video {
            self.render_frame();
        }
        self.audio_phase += f64::from(DEFAULT_SAMPLE_RATE) / 60.0;
        let out_n = self.audio_phase as usize;
        self.audio_phase -= out_n as f64;
        self.mixer.begin_frame(out_n);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.oki_buf, route(1.0, MSM6295));
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.ram30.fill(0);
        self.ram70.fill(0);
        self.pal_ram.fill(0);
        self.pal_rgba.fill([0, 0, 0, 0xFF]);
        self.scrollx = 0;
        self.scrolly = 0;
        self.spritebank = 0;
        self.sndbank = 0;
        self.vblank_irq = false;
        self.watchdog_cycles = 0;
        self.watchdog_kicked = false;
        self.oki.reset();
        self.oki_phase = 0.0;
        self.rebuild_oki_view();
        self.mixer.reset();
        self.audio_phase = 0.0;
        let mut cpu = std::mem::take(&mut self.m68k);
        {
            let mut bus = OhMyGodBus { b: self };
            cpu.reset(&mut bus);
        }
        self.m68k = cpu;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        self.free_play = config.free_play;
        self.difficulty = config.difficulty;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"OMGD", 1, |io, _| {
            self.m68k.state(io);
            for w in &mut self.ram30 {
                w.state(io);
            }
            for w in &mut self.ram70 {
                w.state(io);
            }
            for w in &mut self.pal_ram {
                w.state(io);
            }
            self.scrollx.state(io);
            self.scrolly.state(io);
            self.spritebank.state(io);
            self.sndbank.state(io);
            self.vblank_irq.state(io);
            self.watchdog_cycles.state(io);
            self.oki.state(io);
            self.oki_phase.state(io);
            self.mixer.state(io);
            self.audio_phase.state(io);
        });
        if io.loading() {
            for (d, &w) in self.pal_rgba.iter_mut().zip(self.pal_ram.iter()) {
                *d = xgrb555_to_rgba(w);
            }
            self.rebuild_oki_view();
            self.m68k.invalidate_irq_cache();
        }
    }
}

struct PataPataBoard {
    desc: &'static RomSetDesc,
    m68k: M68kCpu,
    cpu_speed_percent: u32,
    main_rom: Vec<u8>,
    bg_gfx: Vec<u8>,
    fg_gfx: Vec<u8>,
    bg_ram: Vec<u16>,
    fg_ram: Vec<u16>,
    vregs: Vec<u16>,
    pal_ram: Vec<u16>,
    pal_rgba: Vec<[u8; 4]>,
    work_ram: Vec<u16>,

    oki: [Oki6295; 2],
    oki_raw: [Vec<u8>; 2],
    oki_view: [Vec<u8>; 2],
    nmk_banks: [[u8; 4]; 2],
    oki_phase: [f64; 2],
    oki_buf: [Vec<i16>; 2],
    irq1_pending: bool,
    irq4_pending: bool,

    input: FrameInput,
    mixer: AudioMixer,
    audio_phase: f64,
    fb: Framebuffer,
}

impl PataPataBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom =
            rom_set.region("maincpu").ok_or("missing patapata 'maincpu' region")?.to_vec();
        let bg_raw = rom_set.region("tilesa").ok_or("missing patapata 'tilesa' region")?;
        let fg_raw = rom_set.region("tilesb").ok_or("missing patapata 'tilesb' region")?;
        let oki0 = rom_set.region("oki1").map(<[u8]>::to_vec).unwrap_or_default();
        let oki1 = rom_set.region("oki2").map(<[u8]>::to_vec).unwrap_or_default();

        let mut b = Self {
            desc: rom_set.desc,
            m68k: M68kCpu::new(),
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
            main_rom,
            bg_gfx: decode_16x16_col2x2_4bpp_msb(bg_raw),
            fg_gfx: decode_16x16_col2x2_4bpp_msb(fg_raw),
            bg_ram: vec![0u16; 0x8000],
            fg_ram: vec![0u16; 0x8000],
            vregs: vec![0u16; 0x200],
            pal_ram: vec![0u16; 0x300],
            pal_rgba: vec![[0, 0, 0, 0xFF]; 0x300],
            work_ram: vec![0u16; 0x8000],
            oki: [Oki6295::new(false), Oki6295::new(false)],
            oki_raw: [oki0, oki1],
            oki_view: [vec![0u8; 0x4_0000], vec![0u8; 0x4_0000]],
            nmk_banks: [[0; 4]; 2],
            oki_phase: [0.0; 2],
            oki_buf: [Vec::with_capacity(512), Vec::with_capacity(512)],
            irq1_pending: false,
            irq4_pending: false,
            input: FrameInput::default(),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_phase: 0.0,
            fb: Framebuffer::new(480, 352),
        };
        b.rebuild_oki(0);
        b.rebuild_oki(1);
        b.reset();
        Ok(b)
    }

    fn rebuild_oki(&mut self, chip: usize) {
        self.oki_view[chip].fill(0);
        let raw = &self.oki_raw[chip];
        if raw.is_empty() {
            return;
        }
        let num = (raw.len() / 0x1_0000).max(1);
        for slot in 0..4usize {
            let bank = usize::from(self.nmk_banks[chip][slot]) % num;
            let src = bank * 0x1_0000;
            let len = 0x1_0000.min(raw.len().saturating_sub(src));
            self.oki_view[chip][slot * 0x1_0000..slot * 0x1_0000 + len]
                .copy_from_slice(&raw[src..src + len]);
            let hdr = src + slot * 0x100;
            if hdr + 0x100 <= raw.len() {
                self.oki_view[chip][slot * 0x100..slot * 0x100 + 0x100]
                    .copy_from_slice(&raw[hdr..hdr + 0x100]);
            }
        }
    }

    fn render_frame(&mut self) {
        let vis_w = 480usize;
        let vis_h = 352usize;
        let num_bg = (self.bg_gfx.len() / 256).max(1);
        let num_fg = (self.fg_gfx.len() / 256).max(1);
        let fg_bank = usize::from(self.vregs[4] & 3) * 0x1000;

        let mut bg_sx = i32::from(self.vregs[2].wrapping_sub(0x0FF0) & 0x0FFF);
        let mut bg_sy = i32::from(self.vregs[3].wrapping_sub(0x07B0) & 0x0FFF);
        if (bg_sy & 0x200) != 0 {
            bg_sx += 0x1000;
        }
        bg_sy &= 0x1FF;

        let mut fg_sx = i32::from(self.vregs[0].wrapping_sub(0x0FF0) & 0x0FFF);
        let mut fg_sy = i32::from(self.vregs[1].wrapping_sub(0x07B0) & 0x0FFF);
        if (fg_sy & 0x200) != 0 {
            fg_sx += 0x1000;
        }
        fg_sy &= 0x1FF;

        let dst = self.fb.rgba_mut();
        for dy in 0..vis_h {
            let by = ((dy as i32 + bg_sy) & 511) as usize;
            let brow = by >> 4;
            let bpy = by & 15;
            let fy = ((dy as i32 + fg_sy) & 511) as usize;
            let frow = fy >> 4;
            let fpy = fy & 15;

            for dx in 0..vis_w {
                let bx = ((dx as i32 + bg_sx) & 16383) as usize;
                let bcol = (bx >> 4) & 0x3FF;
                let bpx = bx & 15;
                let bidx = ((bcol & 0xFF) * 16
                    + (brow & 0xF)
                    + ((brow & 0x10) << 8)
                    + ((bcol & 0x300) << 5))
                    & 0x7FFF;
                let bword = self.bg_ram[bidx];
                let bcode = usize::from(bword & 0x1FFF) % num_bg;
                let bpal = usize::from(bword >> 12);
                let bpen = usize::from(self.bg_gfx[bcode * 256 + bpy * 16 + bpx]);
                let mut rgba = self.pal_rgba[(bpal * 16 + bpen).min(0x2FF)];

                let fx = ((dx as i32 + fg_sx) & 16383) as usize;
                let fcol = (fx >> 4) & 0x3FF;
                let fpx = fx & 15;
                let fidx = ((fcol & 0xFF) * 16
                    + (frow & 0xF)
                    + ((frow & 0x10) << 8)
                    + ((fcol & 0x300) << 5))
                    & 0x7FFF;
                let fword = self.fg_ram[fidx];
                let fcode = (usize::from(fword & 0x0FFF) + fg_bank) % num_fg;
                let fpal = usize::from(fword >> 12);
                let fpen = usize::from(self.fg_gfx[fcode * 256 + fpy * 16 + fpx]);
                if fpen != 0x0F {
                    rgba = self.pal_rgba[(0x100 + fpal * 16 + fpen).min(0x2FF)];
                }
                let off = (dy * vis_w + dx) * 4;
                dst[off..off + 4].copy_from_slice(&rgba);
            }
        }
    }
}

struct PataPataBus<'a> {
    b: &'a mut PataPataBoard,
}

impl M68kBus for PataPataBus<'_> {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let w = self.read_word(addr & !1, at);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x00_0000..=0x07_FFFF => {
                let o = a as usize;
                if o + 1 < self.b.main_rom.len() {
                    u16::from_be_bytes([self.b.main_rom[o], self.b.main_rom[o + 1]])
                } else {
                    0xFFFF
                }
            }
            0x10_0000 => {
                let p1 = self.b.input.pads[0];
                let p2 = self.b.input.pads[1];
                let mut v = 0xFFFFu16;
                if p1.has(ArcadePad::SERVICE) {
                    v &= !0x04;
                }
                if p2.has(ArcadePad::START) {
                    v &= !0x08;
                }
                if self.b.input.service_active || p1.has(ArcadePad::TEST) {
                    v &= !0x20;
                }
                v
            }
            0x10_0002 => {
                let p1 = self.b.input.pads[0];
                let p2 = self.b.input.pads[1];
                let mut v = 0xFFFFu16;
                if p1.has(ArcadePad::DOWN) || p1.has(ArcadePad::BTN1) {
                    v &= !0x01;
                }
                if p1.has(ArcadePad::UP) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::RIGHT) || p1.has(ArcadePad::BTN2) {
                    v &= !0x04;
                }
                if p1.has(ArcadePad::LEFT) {
                    v &= !0x08;
                }
                if p1.has(ArcadePad::START) {
                    v &= !0x20;
                }
                if p2.has(ArcadePad::COIN) {
                    v &= !0x40;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x80;
                }
                v
            }
            0x10_0008 | 0x10_000A => 0xFFFF,
            0x11_0000..=0x11_03FF => self.b.vregs[((a - 0x11_0000) >> 1) as usize],
            0x12_0000..=0x12_05FF => self.b.pal_ram[((a - 0x12_0000) >> 1) as usize],
            0x13_0000..=0x13_FFFF => self.b.fg_ram[((a - 0x13_0000) >> 1) as usize],
            0x14_0000..=0x14_FFFF => self.b.bg_ram[((a - 0x14_0000) >> 1) as usize],
            0x15_0000 => 0x00F0 | u16::from(self.b.oki[0].read_status()),
            0x15_0010 => 0x00F0 | u16::from(self.b.oki[1].read_status()),
            0x18_0000..=0x18_FFFF => self.b.work_ram[((a - 0x18_0000) >> 1) as usize],
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x00FF_FFFE;
        let is_hi = (addr & 1) == 0;
        let mask = if is_hi { 0xFF00 } else { 0x00FF };
        let data = if is_hi { u16::from(val) << 8 } else { u16::from(val) };
        match a {
            0x11_0000..=0x11_03FF => {
                let s = &mut self.b.vregs[((a - 0x11_0000) >> 1) as usize];
                *s = (*s & !mask) | (data & mask);
            }
            0x12_0000..=0x12_05FF => {
                let idx = ((a - 0x12_0000) >> 1) as usize;
                self.b.pal_ram[idx] = (self.b.pal_ram[idx] & !mask) | (data & mask);
                self.b.pal_rgba[idx] = r4g4b4rgbx_to_rgba(self.b.pal_ram[idx]);
            }
            0x13_0000..=0x13_FFFF => {
                let s = &mut self.b.fg_ram[((a - 0x13_0000) >> 1) as usize];
                *s = (*s & !mask) | (data & mask);
            }
            0x14_0000..=0x14_FFFF => {
                let s = &mut self.b.bg_ram[((a - 0x14_0000) >> 1) as usize];
                *s = (*s & !mask) | (data & mask);
            }
            0x15_0000 if !is_hi => self.b.oki[0].write(val, &self.b.oki_view[0]),
            0x15_0010 if !is_hi => self.b.oki[1].write(val, &self.b.oki_view[1]),
            0x15_0020..=0x15_002F if !is_hi => {
                let off = ((a - 0x15_0020) >> 1) as usize;
                let chip = (off >> 2) & 1;
                let slot = off & 3;
                if self.b.nmk_banks[chip][slot] != val {
                    self.b.nmk_banks[chip][slot] = val;
                    self.b.rebuild_oki(chip);
                }
            }
            0x18_0000..=0x18_FFFF => {
                let s = &mut self.b.work_ram[((a - 0x18_0000) >> 1) as usize];
                *s = (*s & !mask) | (data & mask);
            }
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        self.write_byte(addr, (val >> 8) as u8, at);
        self.write_byte(addr + 1, (val & 0xFF) as u8, at);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.b.irq4_pending {
            4
        } else if self.b.irq1_pending {
            1
        } else {
            0
        }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        match level {
            4 => self.b.irq4_pending = false,
            1 => self.b.irq1_pending = false,
            _ => {}
        }
        None
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.b.irq4_pending || self.b.irq1_pending { at } else { u64::MAX }
    }
}

impl ArcadeDriver for PataPataBoard {
    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.work_ram)
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Atlus / NTC Pata Pata Panic (MC68000 16 MHz + 2x OKI6295 + NMK112)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.input = *input;
        self.oki_buf[0].clear();
        self.oki_buf[1].clear();
        // MAME `patapata.cpp`: 512 total scanlines, 352 visible; scanline 128 asserts IRQ1,
        // VBlank (line 352) asserts IRQ4.
        let total = (16_000_000u64 * u64::from(self.cpu_speed_percent)) / (100 * 60);
        let q1 = total / 4; // line 128
        let q2 = (total * 352) / 512; // line 352 (VBlank)
        let mut cpu = std::mem::take(&mut self.m68k);
        let start = cpu.cycles();
        let t1 = start.saturating_add(q1);
        let t2 = start.saturating_add(q2);
        let t3 = start.saturating_add(total);
        {
            let mut bus = PataPataBus { b: self };
            crate::trace::run_m68k(&mut cpu, &mut bus, t1, |_| true);
        }
        self.irq1_pending = true;
        cpu.invalidate_irq_cache();
        {
            let mut bus = PataPataBus { b: self };
            crate::trace::run_m68k(&mut cpu, &mut bus, t2, |_| true);
        }
        self.irq4_pending = true;
        cpu.invalidate_irq_cache();
        {
            let mut bus = PataPataBus { b: self };
            crate::trace::run_m68k(&mut cpu, &mut bus, t3, |_| true);
        }
        self.m68k = cpu;

        let rate = 4_000_000.0 / 165.0;
        for chip in 0..2 {
            self.oki_phase[chip] += rate / 60.0;
            let cnt = self.oki_phase[chip] as usize;
            self.oki_phase[chip] -= cnt as f64;
            for _ in 0..cnt {
                let s = self.oki[chip].step_sample(&self.oki_view[chip]);
                if render_audio {
                    self.oki_buf[chip].push(s);
                }
            }
        }

        if render_video {
            self.render_frame();
        }
        self.audio_phase += f64::from(DEFAULT_SAMPLE_RATE) / 60.0;
        let out_n = self.audio_phase as usize;
        self.audio_phase -= out_n as f64;
        self.mixer.begin_frame(out_n);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.oki_buf[0], route(0.40, MSM6295));
            self.mixer.mix_resampled_mono(&self.oki_buf[1], route(0.40, MSM6295));
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.bg_ram.fill(0);
        self.fg_ram.fill(0);
        self.vregs.fill(0);
        self.pal_ram.fill(0);
        self.pal_rgba.fill([0, 0, 0, 0xFF]);
        self.work_ram.fill(0);
        self.oki[0].reset();
        self.oki[1].reset();
        self.nmk_banks = [[0; 4]; 2];
        self.oki_phase = [0.0; 2];
        self.rebuild_oki(0);
        self.rebuild_oki(1);
        self.irq1_pending = false;
        self.irq4_pending = false;
        self.mixer.reset();
        self.audio_phase = 0.0;
        let mut cpu = std::mem::take(&mut self.m68k);
        {
            let mut bus = PataPataBus { b: self };
            cpu.reset(&mut bus);
        }
        self.m68k = cpu;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PATA", 1, |io, _| {
            self.m68k.state(io);
            for w in &mut self.bg_ram {
                w.state(io);
            }
            for w in &mut self.fg_ram {
                w.state(io);
            }
            for w in &mut self.vregs {
                w.state(io);
            }
            for w in &mut self.pal_ram {
                w.state(io);
            }
            for w in &mut self.work_ram {
                w.state(io);
            }
            self.oki[0].state(io);
            self.oki[1].state(io);
            self.nmk_banks[0].state(io);
            self.nmk_banks[1].state(io);
            self.oki_phase[0].state(io);
            self.oki_phase[1].state(io);
            self.irq1_pending.state(io);
            self.irq4_pending.state(io);
            self.mixer.state(io);
            self.audio_phase.state(io);
        });
        if io.loading() {
            for (d, &w) in self.pal_rgba.iter_mut().zip(self.pal_ram.iter()) {
                *d = r4g4b4rgbx_to_rgba(w);
            }
            self.rebuild_oki(0);
            self.rebuild_oki(1);
            self.m68k.invalidate_irq_cache();
        }
    }
}
