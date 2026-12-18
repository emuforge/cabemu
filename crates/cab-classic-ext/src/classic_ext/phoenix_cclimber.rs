//! Phoenix / Pleiads, Naughty Boy / Pop Flamer, and Nichibutsu Crazy Climber
//! arcade board drivers.
//!
//! Hardware and discrete audio implementations derived from audited MAME `mame0289`
//! sources:
//! - `phoenix/phoenix.cpp`, `phoenix/phoenix_v.cpp`, `phoenix/phoenix_a.cpp` (`BSD-3-Clause`)
//! - `phoenix/naughtyb.cpp`, `phoenix/naughtyb_v.cpp` (`BSD-3-Clause`)
//! - `phoenix/pleiads.cpp` (`GPL-2.0+`)
//! - `devices/sound/tms36xx.cpp` (`BSD-3-Clause`)
//! - `nichibutsu/cclimber.cpp`, `shared/cclimber_a.cpp` (`BSD-3-Clause`)

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_i8080::{Bus as I8080Bus, Cpu as I8080Cpu};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::phoenix_audio::{PhoenixSound, PleiadsAudioVariant, PleiadsSound};
use super::phoenix_cclimber_roms::{
    CcDecrypt, PhxCcVariant, cc_decrypt_for, rom_chunk_map, variant_for,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Phoenix / Pleiads / Survival.
pub const PHOENIX_DRIVER_ID: &str = "phoenix";
/// Board driver identifier for Naughty Boy / Pop Flamer.
pub const NAUGHTYB_DRIVER_ID: &str = "naughtyb";
/// Board driver identifier for Crazy Climber / Crazy Kong / River Patrol / Swimmer.
pub const CCLIMBER_DRIVER_ID: &str = "cclimber";

const AUDIO_SR: f64 = DEFAULT_SAMPLE_RATE as f64;
const AUDIO_DT: f64 = 1.0 / AUDIO_SR;

fn load_unpacked_region(rom_set: &LoadedRomSet, region: &str, min_size: usize) -> Vec<u8> {
    let raw = rom_set.region(region).unwrap_or(&[]);
    if let Some(chunks) = rom_chunk_map(rom_set.desc.shortname, region) {
        // At least the region's whole size: the chunks can leave its end unfilled, and the
        // graphics decoders find their planes from the size.
        let mut max_end = min_size.max(raw.len());
        for &(_, dst, len) in chunks {
            max_end = max_end.max(dst + len);
        }
        let mut out = vec![0u8; max_end];
        for &(src, dst, len) in chunks {
            if src + len <= raw.len() && dst + len <= out.len() {
                out[dst..dst + len].copy_from_slice(&raw[src..src + len]);
            }
        }
        out
    } else {
        let mut out = vec![0u8; raw.len().max(min_size)];
        out[..raw.len()].copy_from_slice(raw);
        out
    }
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn bitswap8(v: u8, b7: u8, b6: u8, b5: u8, b4: u8, b3: u8, b2: u8, b1: u8, b0: u8) -> u8 {
    (((v >> b7) & 1) << 7)
        | (((v >> b6) & 1) << 6)
        | (((v >> b5) & 1) << 5)
        | (((v >> b4) & 1) << 4)
        | (((v >> b3) & 1) << 3)
        | (((v >> b2) & 1) << 2)
        | (((v >> b1) & 1) << 1)
        | ((v >> b0) & 1)
}

// ============================================================================
// Driver 1: Phoenix / Pleiads / Survival (`phoenix/phoenix.cpp`)
// ============================================================================

/// Computes the 4 raw (pre-normalization) RGB channel output levels for the Phoenix / Pleiads /
/// Survival open-collector resistor network (`phoenix_v.cpp`: pullup 100 ohm, pulldown 270 ohm,
/// PROM 0 low bit `r_low` ohm, PROM 1 high bit 1 ohm).
fn phoenix_res_net_levels(r_low: f64) -> [u8; 4] {
    let mut raw = [0u8; 4];
    for (inputs, slot) in raw.iter_mut().enumerate() {
        let mut r_total = 1.0 / 100.0 + 1.0 / 270.0;
        let mut v = 5.0 / 100.0;
        if (inputs & 1) == 0 {
            r_total += 1.0 / r_low;
            v += 0.05 / r_low;
        }
        if (inputs & 2) == 0 {
            r_total += 1.0;
            v += 0.05;
        }
        let v_out = v / r_total;
        *slot = (v_out * 255.0 / 5.0 + 0.4) as u8;
    }
    raw
}

#[derive(Clone, Debug)]
enum PhoenixAudioBackend {
    Phoenix(Box<PhoenixSound>),
    Pleiads(Box<PleiadsSound>),
    Survival,
}

impl PhoenixAudioBackend {
    fn for_variant(variant: PhxCcVariant) -> Self {
        match variant {
            PhxCcVariant::Pleiads => {
                Self::Pleiads(Box::new(PleiadsSound::new(PleiadsAudioVariant::Pleiads)))
            }
            PhxCcVariant::Survival => Self::Survival,
            _ => Self::Phoenix(Box::default()),
        }
    }

    fn control_a_w(&mut self, data: u8) {
        match self {
            Self::Phoenix(s) => s.control_a_w(data),
            Self::Pleiads(s) => s.control_a_w(data),
            Self::Survival => {}
        }
    }

    fn control_b_w(&mut self, data: u8) {
        match self {
            Self::Phoenix(s) => s.control_b_w(data),
            Self::Pleiads(s) => s.control_b_w(data),
            Self::Survival => {}
        }
    }

    fn control_c_w(&mut self, data: u8) {
        if let Self::Pleiads(s) = self {
            s.control_c_w(data);
        }
    }

    fn tms_sample_rate(&self) -> u32 {
        match self {
            Self::Phoenix(s) => s.tms_sample_rate(),
            Self::Pleiads(s) => s.tms_sample_rate(),
            Self::Survival => 0,
        }
    }
}

impl Stateful for PhoenixAudioBackend {
    fn state(&mut self, io: &mut StateIo) {
        match self {
            Self::Phoenix(s) => s.state(io),
            Self::Pleiads(s) => s.state(io),
            Self::Survival => {}
        }
    }
}

struct PhoenixBoard {
    desc: &'static RomSetDesc,
    variant: PhxCcVariant,
    cpu: I8080Cpu,
    main_rom: Vec<u8>,
    bgtiles: Vec<u8>,
    fgtiles: Vec<u8>,
    palette: Palette,
    vram_pg: [Vec<u8>; 2],
    vram_pg_idx: usize,
    palette_bank: u8,
    scroll_x: u8,
    in_vblank: bool,
    in0_low: u8,
    ctrl_p1: u8,
    ctrl_p2: u8,
    dsw0: u8,
    pleiads_prot: u8,
    sound: PhoenixAudioBackend,
    ay: Ym2149,
    ay_addr: u8,
    config: DriverConfig,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_buf: Vec<i16>,
    disc_buf: Vec<i16>,
    tms_buf: Vec<i16>,
}

impl PhoenixBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = variant_for(rom_set.desc.shortname);
        let main_rom = load_unpacked_region(rom_set, "maincpu", 0x4000);
        let bgtiles = load_unpacked_region(rom_set, "bgtiles", 0x1000);
        let fgtiles = load_unpacked_region(rom_set, "fgtiles", 0x1000);
        let proms = rom_set.region("proms").unwrap_or(&[]);

        // Decode Phoenix / Pleiads / Survival 256-entry resistor palette PROM (`phoenix_v.cpp`):
        // PROM 0 (`0x000..0x100`) = low bits, PROM 1 (`0x100..0x200`) = high bits;
        // bit 0 = RED, bit 1 = BLUE, bit 2 = GREEN.
        let r_low = if variant == PhxCcVariant::Survival { 180.0 } else { 270.0 };
        let levels = phoenix_res_net_levels(r_low);
        let mut palette = Palette::new(256);
        let mut raw_rgb = [[0u8; 3]; 256];
        for (i, slot) in raw_rgb.iter_mut().enumerate() {
            let p0 = proms.get(i).copied().unwrap_or(0);
            let p1 = proms.get(0x100 + i).copied().unwrap_or(0);
            let r_idx = usize::from((p0 & 1) | ((p1 & 1) << 1));
            let g_idx = usize::from(((p0 >> 2) & 1) | (((p1 >> 2) & 1) << 1));
            let b_idx = usize::from(((p0 >> 1) & 1) | (((p1 >> 1) & 1) << 1));
            *slot = [levels[r_idx], levels[g_idx], levels[b_idx]];
        }
        crate::resnet::normalize(&mut raw_rgb);
        for i in 0..256usize {
            let col = if variant == PhxCcVariant::Pleiads {
                usize::from(bitswap8(i as u8, 7, 6, 5, 1, 0, 4, 3, 2))
            } else {
                usize::from(bitswap8(i as u8, 7, 6, 5, 1, 0, 4, 3, 2) & 0x7F)
            };
            let [r, g, b] = raw_rgb[col];
            palette.set_rgb(i, r, g, b);
        }

        let mut board = Self {
            desc: rom_set.desc,
            variant,
            cpu: I8080Cpu::new(),
            main_rom,
            bgtiles,
            fgtiles,
            palette,
            vram_pg: [vec![0u8; 0x1000], vec![0u8; 0x1000]],
            vram_pg_idx: 0,
            palette_bank: 0,
            scroll_x: 0,
            in_vblank: false,
            in0_low: 0x0F,
            ctrl_p1: 0x0F,
            ctrl_p2: 0x0F,
            dsw0: 0x60,
            pleiads_prot: 0,
            sound: PhoenixAudioBackend::for_variant(variant),
            ay: Ym2149::ay38910(),
            ay_addr: 0,
            config: *config,
            fb: Framebuffer::new(256, 208),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_buf: Vec::with_capacity(1024),
            disc_buf: Vec::with_capacity(1024),
            tms_buf: Vec::with_capacity(512),
        };
        board.apply_config(config);
        board.reset();
        Ok(board)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut lo = 0x0Fu8; // active low
        if p1.has(ArcadePad::COIN) || p2.has(ArcadePad::COIN) {
            lo &= !0x01;
        }
        if p1.has(ArcadePad::START) {
            lo &= !0x02;
        }
        if p2.has(ArcadePad::START) {
            lo &= !0x04;
        }
        let mut c1 = 0x0Fu8;
        if p1.has(ArcadePad::BTN1) {
            c1 &= !0x01;
        }
        if p1.has(ArcadePad::RIGHT) {
            c1 &= !0x02;
        }
        if p1.has(ArcadePad::LEFT) {
            c1 &= !0x04;
        }
        if p1.has(ArcadePad::BTN2) || p1.has(ArcadePad::DOWN) {
            c1 &= !0x08;
        }
        let mut c2 = 0x0Fu8;
        if p2.has(ArcadePad::BTN1) {
            c2 &= !0x01;
        }
        if p2.has(ArcadePad::RIGHT) {
            c2 &= !0x02;
        }
        if p2.has(ArcadePad::LEFT) {
            c2 &= !0x04;
        }
        if p2.has(ArcadePad::BTN2) || p2.has(ArcadePad::DOWN) {
            c2 &= !0x08;
        }
        self.in0_low = lo;
        self.ctrl_p1 = c1;
        self.ctrl_p2 = c2;
    }

    fn render_frame(&mut self) {
        self.fb.clear(self.palette.get(0));
        let vram = &self.vram_pg[self.vram_pg_idx];
        let pal_hi = usize::from(self.palette_bank) << 4;

        // 1. Background 32x32 2bpp tilemap scrolled horizontally by scroll_x (rows 0..26 = 208px).
        for sy in 0..208usize {
            let ty = sy >> 3;
            let py = sy & 7;
            for sx in 0..256usize {
                let mx = (sx + usize::from(self.scroll_x)) & 0xFF;
                let tx = mx >> 3;
                let px = mx & 7;
                let code = usize::from(vram[0x800 + ty * 32 + tx]);
                let col = (code >> 5) | pal_hi;
                // charlayout: planes { 0x800, 0 }, X bits { 7..0 } (LSB = px 0).
                let b_hi = self.bgtiles.get(0x800 + code * 8 + py).copied().unwrap_or(0);
                let b_lo = self.bgtiles.get(code * 8 + py).copied().unwrap_or(0);
                let pix = ((b_lo >> px) & 1) | (((b_hi >> px) & 1) << 1);
                let pen = (col * 4 + usize::from(pix)) & 0xFF;
                self.fb.put_pixel_prio(sx as i32, sy as i32, self.palette.get(pen), 0);
            }
        }

        // 2. Foreground 32x32 2bpp tilemap (pen 0 transparent).
        for ty in 0..26usize {
            for tx in 0..32usize {
                let code = usize::from(vram[ty * 32 + tx]);
                let col = (code >> 5) | 0x08 | pal_hi;
                for py in 0..8usize {
                    let b_hi = self.fgtiles.get(0x800 + code * 8 + py).copied().unwrap_or(0);
                    let b_lo = self.fgtiles.get(code * 8 + py).copied().unwrap_or(0);
                    if (b_hi | b_lo) == 0 {
                        continue;
                    }
                    let sy = (ty * 8 + py) as i32;
                    for px in 0..8usize {
                        let pix = ((b_lo >> px) & 1) | (((b_hi >> px) & 1) << 1);
                        if pix == 0 {
                            continue;
                        }
                        let pen = (col * 4 + usize::from(pix)) & 0xFF;
                        self.fb.put_pixel_prio((tx * 8 + px) as i32, sy, self.palette.get(pen), 1);
                    }
                }
            }
        }
    }
}

struct PhoenixBus<'a> {
    board: &'a mut PhoenixBoard,
}

impl I8080Bus for PhoenixBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => {
                self.board.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x4000..=0x4FFF => {
                self.board.vram_pg[self.board.vram_pg_idx][usize::from(address - 0x4000)]
            }
            0x6900..=0x69FF if self.board.variant == PhxCcVariant::Survival => {
                self.board.ay.read(self.board.ay_addr)
            }
            0x7000..=0x73FF => {
                let hi = (self.board.ctrl_p1 & 0x0F) << 4;
                let mut val = (self.board.in0_low & 0x0F) | hi;
                if self.board.variant == PhxCcVariant::Pleiads {
                    // Pleiads protection bit 3 response (`phoenix.cpp`).
                    let ans = match self.board.pleiads_prot {
                        0x00 | 0x04 | 0x20 | 0x24 | 0x40 | 0x44 => 0,
                        _ => 1,
                    };
                    val = (val & !0x08) | (ans << 3);
                }
                val
            }
            0x7800..=0x7BFF => {
                // Bit 7 active-low VBlank (`0` during VBlank, `1` during active display).
                let vb = if self.board.in_vblank { 0x00 } else { 0x80 };
                (self.board.dsw0 & 0x7F) | vb
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x4000..=0x4FFF => {
                self.board.vram_pg[self.board.vram_pg_idx][usize::from(address - 0x4000)] = value;
            }
            0x5000..=0x53FF => {
                self.board.vram_pg_idx = usize::from(value & 1);
                if self.board.variant == PhxCcVariant::Pleiads {
                    self.board.palette_bank = (value >> 1) & 3;
                    self.board.pleiads_prot = value & 0xFC;
                    self.board.sound.control_c_w(value);
                } else {
                    self.board.palette_bank = (value >> 1) & 1;
                }
            }
            0x5800..=0x5BFF => self.board.scroll_x = value,
            0x6000..=0x63FF => self.board.sound.control_a_w(value),
            0x6800..=0x68FF if self.board.variant == PhxCcVariant::Survival => {
                self.board.ay_addr = value & 0x0F;
            }
            0x6900..=0x69FF if self.board.variant == PhxCcVariant::Survival => {
                self.board.ay.write(self.board.ay_addr, value);
            }
            0x6800..=0x6BFF => self.board.sound.control_b_w(value),
            _ => {}
        }
    }
}

impl ArcadeDriver for PhoenixBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }
    fn hardware_summary(&self) -> String {
        match self.variant {
            PhxCcVariant::Pleiads => {
                "Tehkan Pleiads (I8085A 2.75 MHz + TMS3615 + Discrete Sound)".to_owned()
            }
            PhxCcVariant::Survival => "Survival (Phoenix Board + AY-3-8910)".to_owned(),
            _ => {
                "Amstar / Centuri Phoenix (I8085A 2.75 MHz + MM6221AA + Discrete Sound)".to_owned()
            }
        }
    }
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let cycles_per_line = (176 * speed_pct) / 100; // 2.75 MHz / 60 Hz / 260 lines
        let out_samples = ((f64::from(DEFAULT_SAMPLE_RATE) / self.desc.screen.refresh_hz).round()
            as usize)
            .max(1);
        let tms_sr = self.sound.tms_sample_rate();
        let tms_samples = if tms_sr > 0 {
            ((f64::from(tms_sr) / self.desc.screen.refresh_hz).round() as usize).max(1)
        } else {
            0
        };
        self.audio_buf.clear();
        self.disc_buf.clear();
        self.tms_buf.clear();

        for line in 0..260usize {
            self.in_vblank = line >= 208;
            let target = self.cpu.cycles() + cycles_per_line;
            let mut cpu = self.cpu;
            let mut bus = PhoenixBus { board: self };
            cpu.run(&mut bus, target);
            self.cpu = cpu;

            if render_audio {
                let s_start = (line * out_samples) / 260;
                let s_end = ((line + 1) * out_samples) / 260;
                let t_start = (line * tms_samples) / 260;
                let t_end = ((line + 1) * tms_samples) / 260;
                match &mut self.sound {
                    PhoenixAudioBackend::Phoenix(snd) => {
                        for _ in s_start..s_end {
                            let (noise, disc) = snd.step_analog_samples(DEFAULT_SAMPLE_RATE);
                            self.audio_buf.push(noise);
                            self.disc_buf.push(disc);
                        }
                        for _ in t_start..t_end {
                            self.tms_buf.push(snd.step_tms_sample());
                        }
                    }
                    PhoenixAudioBackend::Pleiads(snd) => {
                        for _ in s_start..s_end {
                            self.audio_buf.push(snd.step_custom_sample(DEFAULT_SAMPLE_RATE));
                        }
                        for _ in t_start..t_end {
                            self.tms_buf.push(snd.step_tms_sample());
                        }
                    }
                    PhoenixAudioBackend::Survival => {
                        for _ in s_start..s_end {
                            self.ay.clock_many(34);
                            let s = (self.ay.output() * 26000.0).clamp(-32768.0, 32767.0) as i16;
                            self.audio_buf.push(s);
                        }
                    }
                }
            }
        }

        if render_video {
            self.render_frame();
        }
        if render_audio {
            self.mixer.begin_frame(out_samples);
            match &self.sound {
                PhoenixAudioBackend::Phoenix(_) => {
                    // MAME `phoenix.cpp`: cust 0.4, discrete 0.6, tms 0.5
                    self.mixer.mix_mono(&self.audio_buf, 102);
                    self.mixer.mix_mono(&self.disc_buf, 154);
                    self.mixer.mix_resampled_mono(&self.tms_buf, 128);
                }
                PhoenixAudioBackend::Pleiads(snd) => {
                    // MAME `phoenix.cpp`: pleiads_custom 0.40, tms 0.75
                    self.mixer.mix_mono(&self.audio_buf, snd.custom_gain_q8());
                    self.mixer.mix_resampled_mono(&self.tms_buf, snd.tms_gain_q8());
                }
                PhoenixAudioBackend::Survival => {
                    self.mixer.mix_mono(&self.audio_buf, 256);
                }
            }
            let _ = self.mixer.finish_frame(false);
        }
    }
    fn reset(&mut self) {
        self.cpu = I8080Cpu::new();
        self.vram_pg[0].fill(0);
        self.vram_pg[1].fill(0);
        self.vram_pg_idx = 0;
        self.palette_bank = 0;
        self.scroll_x = 0;
        self.in_vblank = false;
        self.pleiads_prot = 0;
        self.sound = PhoenixAudioBackend::for_variant(self.variant);
        self.ay = Ym2149::ay38910();
        self.ay_addr = 0;
        self.mixer.reset();
    }
    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: 256, height: 208, rgba: self.fb.rgba() }
    }
    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }
    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.dsw0 = 0x60;
    }
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PHNX", 2, |io, _| {
            self.cpu.state(io);
            self.vram_pg[0].state(io);
            self.vram_pg[1].state(io);
            let mut idx = self.vram_pg_idx as u8;
            idx.state(io);
            if io.loading() {
                self.vram_pg_idx = usize::from(idx & 1);
            }
            self.palette_bank.state(io);
            self.scroll_x.state(io);
            self.in_vblank.state(io);
            self.pleiads_prot.state(io);
            self.sound.state(io);
            self.ay.state(io);
            self.ay_addr.state(io);
            self.mixer.state(io);
        });
    }
    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.vram_pg[0])
    }
}

// ============================================================================
// Driver 2: Naughty Boy / Pop Flamer (`phoenix/naughtyb.cpp`)
// ============================================================================

struct NaughtyBoyBoard {
    desc: &'static RomSetDesc,
    is_popflame: bool,
    z80: Z80Cpu,
    main_rom: Vec<u8>,
    gfx1: Vec<u8>,
    gfx2: Vec<u8>,
    palette: Palette,
    ram: Vec<u8>,
    vram: Vec<u8>,
    vram2: Vec<u8>,
    scroll_reg: u8,
    pal_reg: u8,
    bank_reg: u8,
    in_vblank: bool,
    prev_coin: bool,
    nmi_pending: bool,
    prot_count: u8,
    prot_seed: u8,
    in0: u8,
    dsw0: u8,
    sound: PleiadsSound,
    config: DriverConfig,
    tmp_buf: Vec<[u8; 4]>,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_buf: Vec<i16>,
    tms_buf: Vec<i16>,
}

impl NaughtyBoyBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let is_popflame = variant_for(rom_set.desc.shortname) == PhxCcVariant::PopFlame;
        let audio_variant = if is_popflame {
            PleiadsAudioVariant::PopFlamer
        } else {
            PleiadsAudioVariant::NaughtyBoy
        };
        let main_rom = load_unpacked_region(rom_set, "maincpu", 0x4000);
        let gfx1 = load_unpacked_region(rom_set, "gfx1", 0x2000);
        let gfx2 = load_unpacked_region(rom_set, "gfx2", 0x2000);
        let proms = rom_set.region("proms").unwrap_or(&[]);

        let mut palette = Palette::new(256);
        for i in 0..256usize {
            let p0 = proms.get(i).copied().unwrap_or(0);
            let p1 = proms.get(0x100 + i).copied().unwrap_or(0);
            let r = (u16::from(p0 & 1) * 85 + u16::from(p1 & 1) * 170).min(255) as u8;
            let g = (u16::from((p0 >> 2) & 1) * 85 + u16::from((p1 >> 2) & 1) * 170).min(255) as u8;
            let b = (u16::from((p0 >> 1) & 1) * 85 + u16::from((p1 >> 1) & 1) * 170).min(255) as u8;
            let dst = usize::from(bitswap8(i as u8, 5, 7, 6, 2, 1, 0, 4, 3));
            palette.set_rgb(dst, r, g, b);
        }

        let mut board = Self {
            desc: rom_set.desc,
            is_popflame,
            z80: crate::z80::power_on(),
            main_rom,
            gfx1,
            gfx2,
            palette,
            ram: vec![0u8; 0x4000],
            vram: vec![0u8; 0x800],
            vram2: vec![0u8; 0x800],
            scroll_reg: 0,
            pal_reg: 0,
            bank_reg: 0,
            in_vblank: false,
            prev_coin: false,
            nmi_pending: false,
            prot_count: 0,
            prot_seed: 0,
            in0: 0xFF,
            dsw0: 0x15,
            sound: PleiadsSound::new(audio_variant),
            config: *config,
            tmp_buf: vec![[0, 0, 0, 255]; 68 * 8 * 28 * 8],
            fb: Framebuffer::new(288, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_buf: Vec::with_capacity(1024),
            tms_buf: Vec::with_capacity(512),
        };
        board.apply_config(config);
        board.reset();
        Ok(board)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let coin = p1.has(ArcadePad::COIN) || p2.has(ArcadePad::COIN);
        if coin && !self.prev_coin {
            self.nmi_pending = true;
        }
        self.prev_coin = coin;

        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::START) {
            in0 &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            in0 &= !0x02;
        }
        if p1.has(ArcadePad::BTN1) {
            in0 &= !0x08;
        }
        if p1.has(ArcadePad::UP) {
            in0 &= !0x10;
        }
        if p1.has(ArcadePad::DOWN) {
            in0 &= !0x20;
        }
        if p1.has(ArcadePad::RIGHT) {
            in0 &= !0x40;
        }
        if p1.has(ArcadePad::LEFT) {
            in0 &= !0x80;
        }
        self.in0 = in0;
    }

    fn render_frame(&mut self) {
        let tmp_w = 68 * 8;
        let bank = usize::from(self.bank_reg) * 256;
        let pal_off = usize::from(self.pal_reg) * 8;

        // Draw 68x28 virtual bitmap (0..0x700 = 64x28 scrollable, 0x700..0x770 = 4x28 fixed bars).
        for offs in 0..0x770usize {
            let (tx, ty) = if offs < 0x700 {
                (offs % 64, offs / 64)
            } else {
                (64 + (offs - 0x700) % 4, (offs - 0x700) / 4)
            };
            let bg_code = usize::from(self.vram2[offs]) + bank;
            let bg_col = usize::from(self.vram2[offs] >> 5) + pal_off;
            let fg_code = usize::from(self.vram[offs]) + bank;
            let fg_col = usize::from(self.vram[offs] >> 5) + pal_off;
            for py in 0..8usize {
                let y = ty * 8 + py;
                let bg_hi = self.gfx1.get(0x1000 + bg_code * 8 + py).copied().unwrap_or(0);
                let bg_lo = self.gfx1.get(bg_code * 8 + py).copied().unwrap_or(0);
                let fg_hi = self.gfx2.get(0x1000 + fg_code * 8 + py).copied().unwrap_or(0);
                let fg_lo = self.gfx2.get(fg_code * 8 + py).copied().unwrap_or(0);
                for px in 0..8usize {
                    let bg_pix = ((bg_lo >> px) & 1) | (((bg_hi >> px) & 1) << 1);
                    let fg_pix = ((fg_lo >> px) & 1) | (((fg_hi >> px) & 1) << 1);
                    let rgba = if fg_pix != 0 {
                        self.palette.get((128 + fg_col * 4 + usize::from(fg_pix)) & 0xFF)
                    } else {
                        self.palette.get((bg_col * 4 + usize::from(bg_pix)) & 0xFF)
                    };
                    self.tmp_buf[y * tmp_w + tx * 8 + px] = rgba;
                }
            }
        }

        self.fb.clear([0, 0, 0, 255]);
        let scrollx = i32::from(self.scroll_reg);
        for y in 0..224usize {
            // Left fixed strip (x = 0..16 -> tmp x = 66*8 .. 68*8)
            for x in 0..16usize {
                self.fb.put_pixel_prio(x as i32, y as i32, self.tmp_buf[y * tmp_w + 66 * 8 + x], 0);
            }
            // Middle scrolled strip (x = 16..272 -> tmp x = ((x - 16 + scrollx) & 511))
            for x in 16..272usize {
                let sx = ((x as i32 - 16 + scrollx) & 0x1FF) as usize;
                self.fb.put_pixel_prio(x as i32, y as i32, self.tmp_buf[y * tmp_w + sx], 0);
            }
            // Right fixed strip (x = 272..288 -> tmp x = 64*8 .. 66*8)
            for x in 272..288usize {
                self.fb.put_pixel_prio(
                    x as i32,
                    y as i32,
                    self.tmp_buf[y * tmp_w + 64 * 8 + (x - 272)],
                    0,
                );
            }
        }
    }
}

struct NaughtyBoyBus<'a> {
    board: &'a mut NaughtyBoyBoard,
}

impl Z80Bus for NaughtyBoyBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => {
                self.board.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x4000..=0x7FFF => self.board.ram[usize::from(address - 0x4000)],
            0x8000..=0x87FF => self.board.vram[usize::from(address - 0x8000)],
            0x8800..=0x8FFF => self.board.vram2[usize::from(address - 0x8800)],
            0x9000..=0x97FF if self.board.is_popflame => {
                const SEED00: [u8; 4] = [0x78, 0x68, 0x48, 0xB8];
                const SEED10: [u8; 4] = [0x68, 0x60, 0x68, 0xE0];
                self.board.prot_count = (self.board.prot_count + 1) & 3;
                let base = if self.board.prot_seed == 0x10 {
                    SEED10[usize::from(self.board.prot_count)]
                } else {
                    SEED00[usize::from(self.board.prot_count)]
                };
                base | 1
            }
            0x9800..=0x9FFF => self.board.scroll_reg,
            0xB000..=0xB7FF => self.board.in0,
            0xB800..=0xBFFF => {
                let vb = if self.board.in_vblank { 0x00 } else { 0x80 };
                (self.board.dsw0 & 0x7F) | vb
            }
            _ => 0xFF,
        }
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x4000..=0x7FFF => self.board.ram[usize::from(address - 0x4000)] = value,
            0x8000..=0x87FF => self.board.vram[usize::from(address - 0x8000)] = value,
            0x8800..=0x8FFF => self.board.vram2[usize::from(address - 0x8800)] = value,
            0x9000..=0x97FF => {
                self.board.sound.control_c_w(value);
                self.board.pal_reg = (value >> 1) & 3;
                self.board.bank_reg =
                    if self.board.is_popflame { (value >> 3) & 1 } else { (value >> 2) & 1 };
            }
            0x9800..=0x9FFF => self.board.scroll_reg = value,
            0xA000..=0xA7FF => self.board.sound.control_a_w(value),
            0xA800..=0xAFFF => self.board.sound.control_b_w(value),
            0xB000..=0xB7FF if self.board.is_popflame => {
                self.board.prot_seed = value;
                self.board.prot_count = 0;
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
        false
    }
    fn nmi(&mut self, _at: u64) -> bool {
        let p = self.board.nmi_pending;
        self.board.nmi_pending = false;
        p
    }
}

impl ArcadeDriver for NaughtyBoyBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }
    fn hardware_summary(&self) -> String {
        if self.is_popflame {
            "Jaleco Pop Flamer (Z80 3 MHz + TMS3615 + Discrete Sound)".to_owned()
        } else {
            "Jaleco Naughty Boy (Z80 3 MHz + TMS3615 + Discrete Sound)".to_owned()
        }
    }
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let cycles_per_line = (195 * speed_pct) / 100; // 3 MHz / 60 Hz / 256 lines
        let out_samples = ((f64::from(DEFAULT_SAMPLE_RATE) / self.desc.screen.refresh_hz).round()
            as usize)
            .max(1);
        let tms_samples = ((f64::from(self.sound.tms_sample_rate()) / self.desc.screen.refresh_hz)
            .round() as usize)
            .max(1);
        self.audio_buf.clear();
        self.tms_buf.clear();

        for line in 0..256usize {
            self.in_vblank = line >= 224;
            let target = self.z80.cycles() + cycles_per_line;
            let mut z80 = self.z80;
            let mut bus = NaughtyBoyBus { board: self };
            z80.run(&mut bus, target);
            self.z80 = z80;

            if render_audio {
                let s_start = (line * out_samples) / 256;
                let s_end = ((line + 1) * out_samples) / 256;
                for _ in s_start..s_end {
                    self.audio_buf.push(self.sound.step_custom_sample(DEFAULT_SAMPLE_RATE));
                }
                let t_start = (line * tms_samples) / 256;
                let t_end = ((line + 1) * tms_samples) / 256;
                for _ in t_start..t_end {
                    self.tms_buf.push(self.sound.step_tms_sample());
                }
            }
        }

        if render_video {
            self.render_frame();
        }
        if render_audio {
            self.mixer.begin_frame(out_samples);
            self.mixer.mix_mono(&self.audio_buf, self.sound.custom_gain_q8());
            self.mixer.mix_resampled_mono(&self.tms_buf, self.sound.tms_gain_q8());
            let _ = self.mixer.finish_frame(false);
        }
    }
    fn reset(&mut self) {
        self.z80 = crate::z80::power_on();
        self.ram.fill(0);
        self.vram.fill(0);
        self.vram2.fill(0);
        self.scroll_reg = 0;
        self.pal_reg = 0;
        self.bank_reg = 0;
        self.in_vblank = false;
        self.prev_coin = false;
        self.nmi_pending = false;
        self.prot_count = 0;
        self.prot_seed = 0;
        let audio_variant = if self.is_popflame {
            PleiadsAudioVariant::PopFlamer
        } else {
            PleiadsAudioVariant::NaughtyBoy
        };
        self.sound = PleiadsSound::new(audio_variant);
        self.mixer.reset();
    }
    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: 288, height: 224, rgba: self.fb.rgba() }
    }
    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }
    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.dsw0 = 0x15; // 3 lives, 30k bonus, 1C/1C, easy, upright
    }
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"NBOY", 2, |io, _| {
            self.z80.state(io);
            self.ram.state(io);
            self.vram.state(io);
            self.vram2.state(io);
            self.scroll_reg.state(io);
            self.pal_reg.state(io);
            self.bank_reg.state(io);
            self.in_vblank.state(io);
            self.prev_coin.state(io);
            self.nmi_pending.state(io);
            self.prot_count.state(io);
            self.prot_seed.state(io);
            self.sound.state(io);
            self.mixer.state(io);
        });
    }
    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}

// ============================================================================
// Driver 3: Nichibutsu Crazy Climber / Crazy Kong / River Patrol / Swimmer (`cclimber.cpp`)
// ============================================================================

/// Exact resistor-weighted 3-bit RG channel LUT (`{1000, 470, 220}` ohm, `cclimber.cpp`).
const CCLIMBER_RG_LUT: [u8; 8] = [0, 33, 71, 104, 151, 184, 222, 255];

/// Exact resistor-weighted 2-bit B channel LUT (`{470, 220}` ohm, `cclimber.cpp`).
const CCLIMBER_B_LUT: [u8; 4] = [0, 81, 174, 255];

/// Single-pole DC blocker for unipolar AY-3-8910 audio streams.
#[derive(Clone, Debug, Default)]
struct CcDcBlocker {
    prev_in: f32,
    prev_out: f32,
}

impl CcDcBlocker {
    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let y = x - self.prev_in + 0.999 * self.prev_out;
        self.prev_in = x;
        self.prev_out = y;
        y
    }

    fn reset(&mut self) {
        self.prev_in = 0.0;
        self.prev_out = 0.0;
    }
}

impl Stateful for CcDcBlocker {
    fn state(&mut self, io: &mut StateIo) {
        self.prev_in.state(io);
        self.prev_out.state(io);
    }
}

/// Crazy Climber TTL 4-bit voice sample ROM playback (`shared/cclimber_a.cpp`).
#[derive(Clone, Debug, Default)]
struct CClimberSamplePlayer {
    address: u16,
    start_address: u8,
    loop_address: u8,
    sample_rate: u8,
    sample_volume: u8,
    trigger: bool,
    tick_accum: f64,
    dac_nibble: u8,
}

impl CClimberSamplePlayer {
    fn set_trigger(&mut self, high: bool) {
        if high && !self.trigger {
            self.address = u16::from(self.start_address).wrapping_mul(64);
        }
        self.trigger = high;
    }

    fn step_sample(&mut self, rom: &[u8]) -> f32 {
        if rom.is_empty() {
            return 0.0;
        }
        // Sample clock = 18.432 MHz / 12 / 2 = 768_000 Hz, divider = (256 - sample_rate).
        let div = f64::from(256u32 - u32::from(self.sample_rate));
        let rate_hz = 768_000.0 / div;
        self.tick_accum += rate_hz * AUDIO_DT;
        while self.tick_accum >= 1.0 {
            self.tick_accum -= 1.0;
            let byte = rom[(usize::from(self.address >> 1) & 0x1FFF) % rom.len()];
            self.dac_nibble = if (self.address & 1) != 0 { byte & 0x0F } else { byte >> 4 };
            if self.trigger {
                self.address = self.address.wrapping_add(1);
            }
            if byte == 0x70 {
                self.address = u16::from(self.loop_address).wrapping_mul(64);
            }
        }
        let gain = f32::from(self.sample_volume & 0x1F) / 31.0;
        ((f32::from(self.dac_nibble) - 7.5) / 7.5) * gain
    }
}

impl Stateful for CClimberSamplePlayer {
    fn state(&mut self, io: &mut StateIo) {
        self.address.state(io);
        self.start_address.state(io);
        self.loop_address.state(io);
        self.sample_rate.state(io);
        self.sample_volume.state(io);
        self.trigger.state(io);
        self.tick_accum.state(io);
        self.dac_nibble.state(io);
    }
}

/// Hardware sub-architecture within the Crazy Climber family (`cclimber.cpp`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CcHwKind {
    /// Standard 2bpp single-CPU Crazy Climber / Crazy Kong / River Patrol.
    Standard,
    /// Cannon Ball bootleg on Crazy Kong hardware (sprites at tile offset 0x1000).
    CannonBall,
    /// Tehkan Swimmer / Guzzler (3bpp tiles, dual Z80, dual AY-3-8910, sidebg + bgcolor).
    Swimmer,
    /// Tehkan Au (Swimmer hardware with dynamic xBGR_333 palette RAM).
    Au,
    /// Sega's Yamato: Crazy Climber's video with a 315-5018 encrypted Z80 at 3 MHz, 4 KiB of RAM at
    /// 0x6000, a colour gradient behind the playfield, and a sound Z80 with two AY-3-8910s
    /// (`cclimber.cpp` yamato).
    Yamato,
    /// SNK's Tangram Q: Crazy Climber's video with 3 KiB RAM at 0x6000, system inputs at 0x8000,
    /// DSW2/sound latch at 0xB000, DSW1 at 0xB800, and a sound Z80 with two memory-mapped AYs.
    TangramQ,
    /// Jaleco's Top Roller: 3 banks of 315-5018 encrypted ROM at 0x0000..0x5FFF, fixed ROM at
    /// 0xC000..0xFFFF, background tilemap (gfx3) at 0x8C00/0x9400, and standard Crazy Climber audio.
    TopRollr,
    /// Le Bagnard bootleg on Crazy Kong hardware (`cclimber.cpp` bagmanf_map): inputs at 0x8000,
    /// 0x8800 and 0x9800, sprites at 0x9800..0x981F, colour RAM at 0x9820..0x9BFF, column scroll at
    /// 0xFFE0, and VBLANK drives a held `/INT` instead of `/NMI`.
    Bagmanf,
}

struct CClimberBoard {
    desc: &'static RomSetDesc,
    variant: PhxCcVariant,
    hw_kind: CcHwKind,
    is_guzzler: bool,
    is_ckongb: bool,
    z80: Z80Cpu,
    audio_z80: Z80Cpu,
    ay: Ym2149,
    ay_addr: u8,
    ay2: Ym2149,
    ay2_addr: u8,
    ay_dc: CcDcBlocker,
    sampler: CClimberSamplePlayer,
    main_rom: Vec<u8>,
    decrypted_opcodes: Option<Vec<u8>>,
    /// Top Roller's 3x 24 KiB decrypted ROM banks (`(opcodes, data)`).
    toprollr_opcodes: Vec<u8>,
    toprollr_data: Vec<u8>,
    audio_rom: Vec<u8>,
    samples_rom: Vec<u8>,
    gfx1: Vec<u8>,
    gfx2: Vec<u8>,
    gfx3: Vec<u8>,
    palette: Palette,
    ckong_ram: Vec<u8>,
    /// Yamato's colour gradient ROM.
    gradient: Vec<u8>,
    /// Top Roller's 1 KiB background tilemap VRAM (`0x8C00..=0x8FFF`) and color RAM (`0x9400..=0x97FF`).
    toprollr_bg_vram: Vec<u8>,
    toprollr_bg_cram: Vec<u8>,
    /// The 74LS259 main latch as written (Yamato's gradient bank reads bits 3, 5 and 6).
    mainlatch: u8,
    /// Yamato's second sound latch.
    sound_latch2: u8,
    /// Yamato's input ports as MAME defines them.
    ports: Option<crate::ports::Ports>,
    ram: Vec<u8>,
    guzzler_ram: Vec<u8>,
    audio_ram: Vec<u8>,
    bigsprite_ram: Vec<u8>,
    video_ram: Vec<u8>,
    attr_ram: Vec<u8>,
    color_ram: Vec<u8>,
    au_pal_ram: Vec<u8>,
    nmi_mask: bool,
    nmi_pending: bool,
    flip_x: bool,
    flip_y: bool,
    sidebg_enabled: bool,
    palette_bank: bool,
    bgcolor: u8,
    sound_latch: u8,
    audio_int_pending: bool,
    audio_nmi_line: bool,
    audio_nmi_pending: bool,
    audio_nmi_accum: u32,
    in_p1: u8,
    in_p2: u8,
    in_sys: u8,
    dsw: u8,
    dsw2: u8,
    config: DriverConfig,
    fb: Framebuffer,
    mixer: AudioMixer,
    ay_buf: Vec<i16>,
    sample_buf: Vec<i16>,
}

impl CClimberBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let shortname = rom_set.desc.shortname;
        let variant = variant_for(shortname);
        let decrypt = cc_decrypt_for(shortname);
        let hw_kind = match shortname {
            "cannonb" | "cannonb2" | "cannonb3" => CcHwKind::CannonBall,
            "swimmer" | "swimmera" | "swimmerb" | "guzzler" | "guzzlers" => CcHwKind::Swimmer,
            "au" => CcHwKind::Au,
            "yamato" | "yamatoa" | "yamatou" => CcHwKind::Yamato,
            "tangramq" => CcHwKind::TangramQ,
            "toprollr" => CcHwKind::TopRollr,
            "bagmanf" => CcHwKind::Bagmanf,
            _ => CcHwKind::Standard,
        };
        let is_guzzler = matches!(shortname, "guzzler" | "guzzlers");
        let is_ckongb = shortname == "ckongpt2b";

        let mut main_rom = load_unpacked_region(rom_set, "maincpu", 0x8000);
        let mut decrypted_opcodes = None;

        match decrypt {
            CcDecrypt::CClimberProm => {
                if let Some(prom) = rom_set.region("decryption_prom")
                    && prom.len() >= 128
                {
                    let mut dec = main_rom.clone();
                    for a in 0..0x6000.min(main_rom.len()) {
                        let src = main_rom[a];
                        let j = usize::from(src & 0x01)
                            | usize::from((src & 0x04) >> 1)
                            | usize::from((src & 0x10) >> 1)
                            | usize::from((src & 0x40) >> 4)
                            | ((a & 1) << 6)
                            | usize::from((src & 0x02) << 3)
                            | usize::from((src & 0x80) >> 2);
                        let prm = prom[j & 0x7F];
                        dec[a] = (src & 0xAA)
                            | (prm & 0x01)
                            | ((prm & 0x02) << 1)
                            | ((prm & 0x04) << 4)
                            | ((prm & 0x08) << 1);
                    }
                    decrypted_opcodes = Some(dec);
                }
            }
            CcDecrypt::CKongXorF0 => {
                for b in main_rom.iter_mut().take(0x6000) {
                    *b ^= 0xF0;
                }
            }
            CcDecrypt::DKing => {
                for base in (0..0x5000.min(main_rom.len())).step_by(0x1000) {
                    for i in 0x0500..0x0800 {
                        if base + i < main_rom.len() {
                            main_rom[base + i] ^= 0xFF;
                        }
                    }
                    for i in 0x0D00..0x1000 {
                        if base + i < main_rom.len() {
                            main_rom[base + i] ^= 0xFF;
                        }
                    }
                }
            }
            CcDecrypt::RPatrol => {
                for (i, b) in main_rom.iter_mut().take(0x5000).enumerate() {
                    *b ^= if (i & 1) == 0 { 0x79 } else { 0x5B };
                }
            }
            CcDecrypt::None => {}
        }

        // Yamato's Z80 is Sega's 315-5018: opcodes and data decode apart (`cclimber.cpp` yamato).
        if hw_kind == CcHwKind::Yamato {
            let (op, data) = cab_sega16::sega16::crypt315::decode_sega_z80(
                "sega_315_5018",
                &main_rom,
                0x8000,
                0,
                0,
            );
            main_rom = data;
            decrypted_opcodes = Some(op);
        }

        // Cannon Ball set 1 decrypts the first 4 KB from offset 0x10000 (`init_cannonb`).
        if shortname == "cannonb" && main_rom.len() >= 0x11000 {
            const XOR_TAB: [u8; 4] = [0x92, 0x82, 0x12, 0x10];
            for a in 0..0x1000 {
                let src = main_rom[a + 0x10000];
                let idx = ((a & 0x200) >> 8) | ((a & 0x80) >> 7);
                main_rom[a] = src ^ XOR_TAB[idx];
            }
        }

        // Top Roller: 3x 24 KiB banks in `user1`, each encrypted with Sega 315-5018.
        let mut toprollr_opcodes = Vec::new();
        let mut toprollr_data = Vec::new();
        if hw_kind == CcHwKind::TopRollr {
            let user1 = rom_set.region("user1").unwrap_or(&[]);
            toprollr_opcodes.resize(0x12000, 0xFF);
            toprollr_data.resize(0x12000, 0xFF);
            for bank in 0..3usize {
                let start = bank * 0x6000;
                let end = (start + 0x6000).min(user1.len());
                if start < end {
                    let mut slice = vec![0u8; 0x6000];
                    slice[..end - start].copy_from_slice(&user1[start..end]);
                    let (op, dt) = cab_sega16::sega16::crypt315::decode_sega_z80(
                        "sega_315_5018",
                        &slice,
                        0x6000,
                        0,
                        0,
                    );
                    toprollr_opcodes[start..start + 0x6000].copy_from_slice(&op[..0x6000]);
                    toprollr_data[start..start + 0x6000].copy_from_slice(&dt[..0x6000]);
                }
            }
        }

        let audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
        let samples_rom = rom_set.region("cclimber_audio:samples").unwrap_or(&[]).to_vec();
        let gfx1 = if rom_set.region("tile").is_some() {
            load_unpacked_region(rom_set, "tile", 0)
        } else {
            load_unpacked_region(rom_set, "gfx1", 0)
        };
        let gfx2 = if rom_set.region("bigsprite").is_some() {
            load_unpacked_region(rom_set, "bigsprite", 0)
        } else {
            load_unpacked_region(rom_set, "gfx2", 0)
        };
        let gfx3 = load_unpacked_region(rom_set, "gfx3", 0);
        let proms = rom_set.region("proms").unwrap_or(&[]);

        let palette = Self::build_palette(hw_kind, proms);

        let mut board = Self {
            desc: rom_set.desc,
            variant,
            hw_kind,
            is_guzzler,
            is_ckongb,
            z80: crate::z80::power_on(),
            audio_z80: crate::z80::power_on(),
            ay: Ym2149::ay38910(),
            ay_addr: 0,
            ay2: Ym2149::ay38910(),
            ay2_addr: 0,
            ay_dc: CcDcBlocker::default(),
            sampler: CClimberSamplePlayer::default(),
            main_rom,
            decrypted_opcodes,
            toprollr_opcodes,
            toprollr_data,
            audio_rom,
            samples_rom,
            gfx1,
            gfx2,
            gfx3,
            palette,
            ckong_ram: vec![0u8; if hw_kind == CcHwKind::Yamato { 0x1000 } else { 0xC00 }],
            gradient: rom_set.region("gradient").unwrap_or(&[]).to_vec(),
            toprollr_bg_vram: vec![0u8; 0x400],
            toprollr_bg_cram: vec![0u8; 0x400],
            mainlatch: 0,
            sound_latch2: 0,
            ports: crate::ports::Ports::find(
                include_str!("cclimber_ports.tsv"),
                shortname,
                &["P1", "P2", "DSW1", "SYSTEM"],
            ),
            ram: vec![0u8; 0x800],
            guzzler_ram: vec![0u8; 0x800],
            audio_ram: vec![0u8; 0x400],
            bigsprite_ram: vec![0u8; 0x400],
            video_ram: vec![0u8; 0x400],
            attr_ram: vec![0u8; 0x400],
            color_ram: vec![0u8; 0x400],
            au_pal_ram: vec![0u8; 0x80],
            nmi_mask: false,
            nmi_pending: false,
            flip_x: false,
            flip_y: false,
            sidebg_enabled: false,
            palette_bank: false,
            bgcolor: 0,
            sound_latch: 0,
            audio_int_pending: false,
            audio_nmi_line: false,
            audio_nmi_pending: false,
            audio_nmi_accum: 0,
            in_p1: 0,
            in_p2: 0,
            in_sys: 0x10,
            dsw: 0x00,
            dsw2: 0x30,
            config: *config,
            fb: Framebuffer::new(256, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ay_buf: Vec::with_capacity(4096),
            sample_buf: Vec::with_capacity(1024),
        };
        board.apply_config(config);
        board.reset();
        Ok(board)
    }

    /// Decodes Crazy Climber / Swimmer PROM palettes (`cclimber.cpp:623-762`).
    fn build_palette(hw_kind: CcHwKind, proms: &[u8]) -> Palette {
        match hw_kind {
            CcHwKind::Swimmer => {
                let mut palette = Palette::new(0x121);
                for i in 0..0x100usize {
                    let p0 = proms.get(i).copied().unwrap_or(0);
                    let p1 = proms.get(i + 0x100).copied().unwrap_or(0);
                    let r = 0x20 * (p0 & 1) + 0x40 * ((p0 >> 1) & 1) + 0x80 * ((p0 >> 2) & 1);
                    let g = 0x20 * ((p0 >> 3) & 1) + 0x40 * (p1 & 1) + 0x80 * ((p1 >> 1) & 1);
                    let b = 0x40 * ((p1 >> 2) & 1) + 0x80 * ((p1 >> 3) & 1);
                    palette.set_rgb(i, r, g, b);
                }
                for i in 0..0x20usize {
                    let v = proms.get(i + 0x200).copied().unwrap_or(0);
                    let r = 0x20 * (v & 1) + 0x40 * ((v >> 1) & 1) + 0x80 * ((v >> 2) & 1);
                    let g = 0x20 * ((v >> 3) & 1) + 0x40 * ((v >> 4) & 1) + 0x80 * ((v >> 5) & 1);
                    let b = 0x40 * ((v >> 6) & 1) + 0x80 * ((v >> 7) & 1);
                    palette.set_rgb(0x100 + i, r, g, b);
                }
                // Side panel background pen (`swimmer_palette`, `cclimber.cpp:760`).
                palette.set_rgb(0x120, 0x20, 0x98, 0x79);
                palette
            }
            CcHwKind::Au => Palette::new(0x100),
            CcHwKind::Yamato => {
                // 64 character pens of 12 bits, then 32 big sprite pens of 8 (`yamato_palette`).
                let w4 = |v: u8| {
                    0x0E * (v & 1)
                        + 0x1F * ((v >> 1) & 1)
                        + 0x43 * ((v >> 2) & 1)
                        + 0x8F * ((v >> 3) & 1)
                };
                let w3 = |v: u8| 0x21 * (v & 1) + 0x47 * ((v >> 1) & 1) + 0x97 * ((v >> 2) & 1);
                let mut palette = Palette::new(0x60);
                for i in 0..0x40usize {
                    let rg = proms.get(i).copied().unwrap_or(0);
                    let b = proms.get(i + 0x40).copied().unwrap_or(0);
                    palette.set_rgb(i, w4(rg & 0x0F), w4(rg >> 4), w4(b & 0x0F));
                }
                for i in 0..0x20usize {
                    let v = proms.get(i + 0x80).copied().unwrap_or(0);
                    palette.set_rgb(0x40 + i, w3(v & 7), w3((v >> 3) & 7), w3((v >> 5) & 6));
                }
                palette
            }
            CcHwKind::TopRollr => {
                // Top Roller uses {1000, 470, 220} ohm weights on all 3 channels (B uses 470/220 -> 0,71,151,222).
                const TOPROLLR_B_LUT: [u8; 4] = [0, 71, 151, 222];
                let mut palette = Palette::new(256);
                for (i, &v) in proms.iter().take(0xA0).enumerate() {
                    let r = CCLIMBER_RG_LUT[usize::from(v & 0x07)];
                    let g = CCLIMBER_RG_LUT[usize::from((v >> 3) & 0x07)];
                    let b = TOPROLLR_B_LUT[usize::from((v >> 6) & 0x03)];
                    palette.set_rgb(i, r, g, b);
                }
                palette
            }
            CcHwKind::Standard | CcHwKind::CannonBall | CcHwKind::TangramQ | CcHwKind::Bagmanf => {
                let mut palette = Palette::new(256);
                for (i, &v) in proms.iter().take(0x60).enumerate() {
                    let r = CCLIMBER_RG_LUT[usize::from(v & 0x07)];
                    let g = CCLIMBER_RG_LUT[usize::from((v >> 3) & 0x07)];
                    let b = CCLIMBER_B_LUT[usize::from((v >> 6) & 0x03)];
                    palette.set_rgb(i, r, g, b);
                }
                palette
            }
        }
    }

    fn update_swimmer_bgcolor(&mut self) {
        let bg = self.bgcolor;
        let r = 0x40 * ((bg >> 6) & 1) + 0x80 * ((bg >> 7) & 1);
        let g = 0x20 * ((bg >> 3) & 1) + 0x40 * ((bg >> 4) & 1) + 0x80 * ((bg >> 5) & 1);
        let b = 0x20 * (bg & 1) + 0x40 * ((bg >> 1) & 1) + 0x80 * ((bg >> 2) & 1);
        self.palette.set_rgb(0, r, g, b);
    }

    fn update_au_palette_byte(&mut self, off: usize, value: u8) {
        if off < self.au_pal_ram.len() {
            self.au_pal_ram[off] = value;
            let entry = off >> 1;
            let hi = self.au_pal_ram[entry * 2];
            let lo = self.au_pal_ram[entry * 2 + 1];
            let r = ((lo & 0x07) << 5) | ((lo & 0x07) << 2) | ((lo & 0x07) >> 1);
            let g =
                (((lo >> 4) & 0x07) << 5) | (((lo >> 4) & 0x07) << 2) | (((lo >> 4) & 0x07) >> 1);
            let b = ((hi & 0x07) << 5) | ((hi & 0x07) << 2) | ((hi & 0x07) >> 1);
            self.palette.set_rgb(entry, r, g, b);
        }
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        if let Some(p) = &self.ports {
            let v = p.read(input);
            (self.in_p1, self.in_p2, self.dsw, self.in_sys) = (v[0], v[1], v[2], v[3]);
            return;
        }
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let ax = input.axes[0];

        match self.hw_kind {
            CcHwKind::Swimmer | CcHwKind::Au => {
                // Swimmer / Guzzler / Au: 0=RIGHT, 1=LEFT, 2=UP, 3=DOWN, 4=BTN1 (`cclimber.cpp:2053`).
                let encode_pad = |pad: ArcadePad, axis_x: i16, axis_y: i16| -> u8 {
                    let mut r = 0u8;
                    if pad.has(ArcadePad::RIGHT) || axis_x > 10_000 {
                        r |= 0x01;
                    }
                    if pad.has(ArcadePad::LEFT) || axis_x < -10_000 {
                        r |= 0x02;
                    }
                    if pad.has(ArcadePad::UP) || axis_y > 10_000 {
                        r |= 0x04;
                    }
                    if pad.has(ArcadePad::DOWN) || axis_y < -10_000 {
                        r |= 0x08;
                    }
                    if pad.has(ArcadePad::BTN1) {
                        r |= 0x10;
                    }
                    r
                };
                self.in_p1 = encode_pad(p1, ax[0], ax[1]);
                self.in_p2 = encode_pad(p2, input.axes[1][0], input.axes[1][1]);
                let mut d2 = if self.hw_kind == CcHwKind::Au {
                    0x80u8 // Upright
                } else if self.is_guzzler {
                    0x10u8 // Upright
                } else {
                    0x30u8 // Upright + Demo Sounds On
                };
                if p1.has(ArcadePad::COIN) {
                    d2 |= 0x01;
                }
                if p2.has(ArcadePad::COIN) {
                    d2 |= 0x02;
                }
                if p1.has(ArcadePad::START) {
                    d2 |= 0x04;
                }
                if p2.has(ArcadePad::START) {
                    d2 |= 0x08;
                }
                self.dsw2 = d2;
                return;
            }
            CcHwKind::TangramQ => {
                let encode_tq = |pad: ArcadePad, axis_x: i16| -> u8 {
                    let mut r = 0u8;
                    if pad.has(ArcadePad::BTN1) {
                        r |= 0x02;
                    }
                    if pad.has(ArcadePad::RIGHT) || axis_x > 10_000 {
                        r |= 0x04;
                    }
                    if pad.has(ArcadePad::LEFT) || axis_x < -10_000 {
                        r |= 0x08;
                    }
                    r
                };
                self.in_p1 = encode_tq(p1, ax[0]);
                self.in_p2 = encode_tq(p2, input.axes[1][0]);
                let mut sys = 0xFFu8;
                if p1.has(ArcadePad::COIN) {
                    sys &= !0x20;
                }
                if p2.has(ArcadePad::COIN) {
                    sys &= !0x08;
                }
                if p1.has(ArcadePad::START) {
                    sys &= !0x04;
                }
                if p2.has(ArcadePad::START) {
                    sys &= !0x02;
                }
                self.in_sys = sys;
                return;
            }
            CcHwKind::TopRollr => {
                let encode_tr = |pad: ArcadePad, axis_x: i16, axis_y: i16| -> u8 {
                    let mut r = 0u8;
                    if pad.has(ArcadePad::BTN1) {
                        r |= 0x08;
                    }
                    if pad.has(ArcadePad::UP) || axis_y > 10_000 {
                        r |= 0x10;
                    }
                    if pad.has(ArcadePad::DOWN) || axis_y < -10_000 {
                        r |= 0x20;
                    }
                    if pad.has(ArcadePad::LEFT) || axis_x < -10_000 {
                        r |= 0x40;
                    }
                    if pad.has(ArcadePad::RIGHT) || axis_x > 10_000 {
                        r |= 0x80;
                    }
                    r
                };
                self.in_p1 = encode_tr(p1, ax[0], ax[1]);
                self.in_p2 = encode_tr(p2, input.axes[1][0], input.axes[1][1]);
                let mut sys = 0xFFu8;
                if p2.has(ArcadePad::COIN) {
                    sys &= !0x01;
                }
                if p1.has(ArcadePad::COIN) {
                    sys &= !0x02;
                }
                if p1.has(ArcadePad::START) {
                    sys &= !0x04;
                }
                if p2.has(ArcadePad::START) {
                    sys &= !0x08;
                }
                self.in_sys = sys;
                return;
            }
            CcHwKind::Standard | CcHwKind::CannonBall | CcHwKind::Yamato | CcHwKind::Bagmanf => {}
        }

        if self.variant == PhxCcVariant::CClimber {
            // Twin-stick arcade layout: Left Stick/D-pad = bits 0..3, Right Stick/face diamond = bits 4..7.
            let mut r1 = 0u8;
            if p1.has(ArcadePad::UP) || ax[1] > 10_000 {
                r1 |= 0x01;
            }
            if p1.has(ArcadePad::DOWN) || ax[1] < -10_000 {
                r1 |= 0x02;
            }
            if p1.has(ArcadePad::LEFT) || ax[0] < -10_000 {
                r1 |= 0x04;
            }
            if p1.has(ArcadePad::RIGHT) || ax[0] > 10_000 {
                r1 |= 0x08;
            }
            // Right stick + face diamond (BTN4=Up, BTN1=Down, BTN3=Left, BTN2=Right).
            if p1.has(ArcadePad::BTN4) || ax[3] > 10_000 {
                r1 |= 0x10;
            }
            if p1.has(ArcadePad::BTN1) || ax[3] < -10_000 {
                r1 |= 0x20;
            }
            if p1.has(ArcadePad::BTN3) || ax[2] < -10_000 {
                r1 |= 0x40;
            }
            if p1.has(ArcadePad::BTN2) || ax[2] > 10_000 {
                r1 |= 0x80;
            }
            self.in_p1 = r1;
            self.in_p2 = r1;
        } else if self.variant == PhxCcVariant::RPatrol {
            // River Patrol: P2 tag (0xA800) is P1 (`0x01=BTN1, 0x40=LEFT, 0x80=RIGHT`, `cclimber.cpp:1921`).
            let encode_rp = |pad: ArcadePad, axis_x: i16| -> u8 {
                let mut r = 0u8;
                if pad.has(ArcadePad::BTN1) {
                    r |= 0x01;
                }
                if pad.has(ArcadePad::LEFT) || axis_x < -10_000 {
                    r |= 0x40;
                }
                if pad.has(ArcadePad::RIGHT) || axis_x > 10_000 {
                    r |= 0x80;
                }
                r
            };
            self.in_p2 = encode_rp(p1, ax[0]);
            self.in_p1 = encode_rp(p2, input.axes[1][0]);
        } else {
            // Crazy Kong / Cannon Ball: P1/P2 bits 3=BTN1, 4=UP, 5=DOWN, 6=LEFT, 7=RIGHT.
            let mut r1 = 0u8;
            if p1.has(ArcadePad::BTN1) {
                r1 |= 0x08;
            }
            if p1.has(ArcadePad::UP) || ax[1] > 10_000 {
                r1 |= 0x10;
            }
            if p1.has(ArcadePad::DOWN) || ax[1] < -10_000 {
                r1 |= 0x20;
            }
            if self.hw_kind == CcHwKind::CannonBall {
                // Cannon Ball swaps P1 left/right (`cclimber.cpp:1891`).
                if p1.has(ArcadePad::RIGHT) || ax[0] > 10_000 {
                    r1 |= 0x40;
                }
                if p1.has(ArcadePad::LEFT) || ax[0] < -10_000 {
                    r1 |= 0x80;
                }
            } else {
                if p1.has(ArcadePad::LEFT) || ax[0] < -10_000 {
                    r1 |= 0x40;
                }
                if p1.has(ArcadePad::RIGHT) || ax[0] > 10_000 {
                    r1 |= 0x80;
                }
            }
            let mut r2 = 0u8;
            if p2.has(ArcadePad::BTN1) {
                r2 |= 0x08;
            }
            if p2.has(ArcadePad::UP) {
                r2 |= 0x10;
            }
            if p2.has(ArcadePad::DOWN) {
                r2 |= 0x20;
            }
            if p2.has(ArcadePad::LEFT) {
                r2 |= 0x40;
            }
            if p2.has(ArcadePad::RIGHT) {
                r2 |= 0x80;
            }
            self.in_p1 = r1;
            self.in_p2 = r2;
        }

        if self.variant == PhxCcVariant::CKong {
            // Crazy Kong SYSTEM bits 0..7 are active-low (`cclimber.cpp:1828`).
            let mut sys = 0xFFu8;
            if p1.has(ArcadePad::COIN) {
                sys &= !0x01;
            }
            if p2.has(ArcadePad::COIN) {
                sys &= !0x02;
            }
            if p1.has(ArcadePad::START) {
                sys &= !0x04;
            }
            if p2.has(ArcadePad::START) {
                sys &= !0x08;
            }
            self.in_sys = sys;
        } else if self.variant == PhxCcVariant::RPatrol {
            // River Patrol SYSTEM: COIN1 active-low (bit 0), START1/2 active-high (bits 2,3) (`cclimber.cpp:1958`).
            let mut sys = 0xF3u8;
            if p1.has(ArcadePad::COIN) || p2.has(ArcadePad::COIN) {
                sys &= !0x01;
            }
            if p1.has(ArcadePad::START) {
                sys |= 0x04;
            }
            if p2.has(ArcadePad::START) {
                sys |= 0x08;
            }
            self.in_sys = sys;
        } else {
            let mut sys = 0x10u8; // Upright cabinet
            if p1.has(ArcadePad::COIN) {
                sys |= 0x01;
            }
            if p2.has(ArcadePad::COIN) {
                sys |= 0x02;
            }
            if p1.has(ArcadePad::START) {
                sys |= 0x04;
            }
            if p2.has(ArcadePad::START) {
                sys |= 0x08;
            }
            self.in_sys = sys;
        }
    }

    /// Le Bagnard's main CPU reads (`cclimber.cpp` bagmanf_map). The board's colour RAM at
    /// 0x9800 holds what Crazy Kong keeps at 0x9C00; sprites sit at its first 32 bytes.
    fn bagmanf_read(&self, address: u16) -> u8 {
        match address {
            0x0000..=0x5FFF => self.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x6000..=0x6BFF => self.ckong_ram[usize::from(address - 0x6000)],
            0x8000 => self.in_p1,
            0x8800 => self.in_p2,
            0x8801..=0x8BFF => self.bigsprite_ram[usize::from(address - 0x8800)],
            0x9000..=0x93FF => self.video_ram[usize::from(address - 0x9000)],
            0x9800 => self.in_sys,
            0x9801..=0x981F => self.attr_ram[0x80 + usize::from(address - 0x9800)],
            0x98DC..=0x98DF => self.attr_ram[usize::from(address - 0x9800)],
            0x9820..=0x9BFF => self.color_ram[usize::from(address - 0x9800)],
            0xA000 => 0x3F,
            0xB000 => self.dsw,
            0xFFE0..=0xFFFF => self.attr_ram[usize::from(address - 0xFFE0)],
            _ => 0x00,
        }
    }

    /// Le Bagnard's main CPU writes that differ from Crazy Kong's; false for the shared ones
    /// (work RAM, big sprite RAM, the LS259 latch and the sample registers).
    fn bagmanf_write(&mut self, address: u16, value: u8) -> bool {
        match address {
            0x9000..=0x93FF => self.video_ram[usize::from(address - 0x9000)] = value,
            0x9800..=0x981F => self.attr_ram[0x80 + usize::from(address - 0x9800)] = value,
            0x98DC..=0x98DF => self.attr_ram[usize::from(address - 0x9800)] = value,
            0x9820..=0x9BFF => self.color_ram[usize::from(address - 0x9800)] = value,
            0xFFE0..=0xFFFF => self.attr_ram[usize::from(address - 0xFFE0)] = value,
            0x6000..=0x6BFF | 0x8800..=0x8BFF | 0xA000..=0xA007 | 0xA800 | 0xB000 => return false,
            _ => {}
        }
        true
    }

    fn draw_playfield(&mut self) {
        let is_3bpp = matches!(self.hw_kind, CcHwKind::Swimmer | CcHwKind::Au);
        let plane_stride = if is_3bpp { self.gfx1.len() / 3 } else { self.gfx1.len() / 2 };
        let num_chars = (plane_stride / 8).max(1);
        let colors_per_pal = if is_3bpp { 8usize } else { 4usize };
        let pal_bank = if is_3bpp && self.palette_bank { 16usize } else { 0usize };

        // 32x32 column-scrolled playfield, visible rows my = 16..240 -> fy = 0..224.
        // MAME `cclimber_charlayout` / `swimmer_charlayout` order planes MSB-first (`plane 0` = MSB).
        for fy in 0..224usize {
            let my = fy + 16;
            for fx in 0..256usize {
                let sx = if self.flip_x { 255 - fx } else { fx };
                let tx = sx >> 3;
                let px = sx & 7;
                let col_scroll = usize::from(self.attr_ram[tx]);
                let sy = if self.flip_y {
                    (255 - my + col_scroll) & 0xFF
                } else {
                    (my + col_scroll) & 0xFF
                };
                let ty = sy >> 3;
                let py = sy & 7;
                let raw_idx = ty * 32 + tx;
                let attr0 = self.color_ram[raw_idx];
                let tile_flip_x = (attr0 & 0x40) != 0;
                let tile_flip_y = (attr0 & 0x80) != 0;
                // Vertical flip swaps two adjacent character rows (`cclimber_get_pf_tile_info`).
                let idx = if tile_flip_y { raw_idx ^ 0x20 } else { raw_idx };
                let attr = self.color_ram[idx];
                let code = if is_3bpp {
                    ((usize::from(attr & 0x30) << 4) | usize::from(self.video_ram[idx])) % num_chars
                } else {
                    ((usize::from(attr & 0x10) << 5)
                        | (usize::from(attr & 0x20) << 3)
                        | usize::from(self.video_ram[idx]))
                        % num_chars
                };
                let color = pal_bank | usize::from(attr & 0x0F);
                let row = if tile_flip_y { 7 - py } else { py };
                let bit = if tile_flip_x { px } else { 7 - px };
                let pix = if is_3bpp {
                    let b0 = self.gfx1.get(code * 8 + row).copied().unwrap_or(0);
                    let b1 = self.gfx1.get(plane_stride + code * 8 + row).copied().unwrap_or(0);
                    let b2 = self.gfx1.get(plane_stride * 2 + code * 8 + row).copied().unwrap_or(0);
                    (((b0 >> bit) & 1) << 2) | (((b1 >> bit) & 1) << 1) | ((b2 >> bit) & 1)
                } else {
                    let b0 = self.gfx1.get(code * 8 + row).copied().unwrap_or(0);
                    let b1 = self.gfx1.get(plane_stride + code * 8 + row).copied().unwrap_or(0);
                    (((b0 >> bit) & 1) << 1) | ((b1 >> bit) & 1)
                };
                if pix == 0 {
                    continue;
                }
                let pen = color * colors_per_pal + usize::from(pix);
                self.fb.put_pixel_prio(fx as i32, fy as i32, self.palette.get(pen), 0);
            }
        }
    }

    fn bigsprite_ctrl(&self) -> [u8; 4] {
        let base = match self.hw_kind {
            CcHwKind::Swimmer | CcHwKind::Au => 0xFC,
            CcHwKind::TopRollr => 0x1DC,
            _ => 0xDC,
        };
        [
            self.attr_ram[base],
            self.attr_ram[base + 1],
            self.attr_ram[base + 2],
            self.attr_ram[base + 3],
        ]
    }

    fn draw_bigsprite(&mut self) {
        // 32x32 tilemap where only the lower-right 16x16 quadrant (sx >= 128 && sy >= 128)
        // is visible (`cclimber_get_bs_tile_info`, `cclimber_draw_bigsprite`, `cclimber.cpp:950`).
        let is_3bpp = matches!(self.hw_kind, CcHwKind::Swimmer | CcHwKind::Au);
        let plane_stride = if is_3bpp { self.gfx2.len() / 3 } else { self.gfx2.len() / 2 };
        let num_bs = (plane_stride / 8).max(1);

        let ctrl = self.bigsprite_ctrl();
        let bs_flip_x = (ctrl[1] & 0x10) != 0;
        let bs_flip_y = (ctrl[1] & 0x20) != 0;
        let mut scroll_x = ctrl[3].wrapping_sub(8);
        let mut scroll_y = ctrl[2];
        if bs_flip_x {
            scroll_x = 0x80u8.wrapping_sub(scroll_x);
        }
        if bs_flip_y {
            scroll_y = 0x80u8.wrapping_sub(scroll_y);
        }
        let tm_flip_x = bs_flip_x;
        let tm_flip_y = self.flip_y ^ bs_flip_y;

        let bs_color = usize::from(ctrl[1] & 0x07);
        let bs_bank = usize::from(ctrl[1] & 0x08) << 5;
        let (pal_base, colors_per_pal) = match self.hw_kind {
            CcHwKind::Swimmer => (0x100 + (bs_color & 0x03) * 8, 8usize),
            CcHwKind::Au => (bs_color * 8, 8usize),
            CcHwKind::Standard
            | CcHwKind::CannonBall
            | CcHwKind::Yamato
            | CcHwKind::TangramQ
            | CcHwKind::TopRollr
            | CcHwKind::Bagmanf => (64 + bs_color * 4, 4usize),
        };
        let _ = colors_per_pal;

        for fy in 0..224usize {
            let my = fy + 16;
            let sy = if tm_flip_y {
                (255 - my + usize::from(scroll_y)) & 0xFF
            } else {
                (my + usize::from(scroll_y)) & 0xFF
            };
            if sy < 128 {
                continue;
            }
            let by = (sy >> 3) & 0x0F;
            let py = sy & 7;
            for fx in 0..256usize {
                let sx = if tm_flip_x {
                    (255 - fx + usize::from(scroll_x)) & 0xFF
                } else {
                    (fx + usize::from(scroll_x)) & 0xFF
                };
                if sx < 128 {
                    continue;
                }
                let bx = (sx >> 3) & 0x0F;
                let px = sx & 7;
                let code = (bs_bank | usize::from(self.bigsprite_ram[by * 16 + bx])) % num_bs;
                let bit = 7 - px;
                let pix = if is_3bpp {
                    let b0 = self.gfx2.get(code * 8 + py).copied().unwrap_or(0);
                    let b1 = self.gfx2.get(plane_stride + code * 8 + py).copied().unwrap_or(0);
                    let b2 = self.gfx2.get(plane_stride * 2 + code * 8 + py).copied().unwrap_or(0);
                    (((b0 >> bit) & 1) << 2) | (((b1 >> bit) & 1) << 1) | ((b2 >> bit) & 1)
                } else {
                    let b0 = self.gfx2.get(code * 8 + py).copied().unwrap_or(0);
                    let b1 = self.gfx2.get(plane_stride + code * 8 + py).copied().unwrap_or(0);
                    (((b0 >> bit) & 1) << 1) | ((b1 >> bit) & 1)
                };
                if pix == 0 {
                    continue;
                }
                let pen = pal_base + usize::from(pix);
                self.fb.put_pixel_prio(fx as i32, fy as i32, self.palette.get(pen), 0);
            }
        }
    }

    fn draw_sprites(&mut self) {
        // 8 regular 16x16 sprites at 0x9880..0x989F, drawn back-to-front (`cclimber.cpp:1102`).
        let is_3bpp = matches!(self.hw_kind, CcHwKind::Swimmer | CcHwKind::Au);
        let (spr_base, plane_stride, num_spr) = match self.hw_kind {
            CcHwKind::CannonBall => (0x1000usize, 0x2000usize, 64usize),
            CcHwKind::Swimmer | CcHwKind::Au => {
                let third = self.gfx1.len() / 3;
                (0usize, third, (third / 32).max(1))
            }
            CcHwKind::Standard
            | CcHwKind::Yamato
            | CcHwKind::TangramQ
            | CcHwKind::TopRollr
            | CcHwKind::Bagmanf => {
                let half = self.gfx1.len() / 2;
                (0usize, half, (half / 32).max(1))
            }
        };
        let colors_per_pal = if is_3bpp { 8usize } else { 4usize };
        let pal_bank = if is_3bpp && self.palette_bank { 16usize } else { 0usize };
        let sprite_len = if self.hw_kind == CcHwKind::TopRollr { 0x60usize } else { 0x20usize };

        for offs in (0..sprite_len).step_by(4).rev() {
            if self.hw_kind == CcHwKind::TopRollr && (0x20..0x40).contains(&offs) {
                continue;
            }
            let b0 = self.attr_ram[0x80 + offs];
            let b1 = self.attr_ram[0x80 + offs + 1];
            let raw_y = self.attr_ram[0x80 + offs + 2];
            let raw_x = self.attr_ram[0x80 + offs + 3];

            // Crazy Climber's sprites sit one pixel right; Swimmer's, Yamato's and Top Roller's do not
            // (`cclimber_draw_sprites`, `toprollr_draw_sprites`).
            let exact_x = is_3bpp || matches!(self.hw_kind, CcHwKind::Yamato | CcHwKind::TopRollr);
            let mut sx = if exact_x { i32::from(raw_x) } else { i32::from(raw_x) + 1 };
            let mut sy = 240 - i32::from(raw_y);
            let mut flipx = (b0 & 0x40) != 0;
            let mut flipy = (b0 & 0x80) != 0;

            if self.flip_x {
                sx = if exact_x { 240 - sx } else { 242 - sx };
                flipx = !flipx;
            }
            if self.flip_y {
                sy = 240 - sy;
                flipy = !flipy;
            }

            let code = if is_3bpp {
                ((usize::from(b1 & 0x30) << 2) | usize::from(b0 & 0x3F)) % num_spr
            } else {
                ((usize::from(b1 & 0x10) << 3)
                    | (usize::from(b1 & 0x20) << 1)
                    | usize::from(b0 & 0x3F))
                    % num_spr
            };
            let color = pal_bank | usize::from(b1 & 0x0F);

            for py in 0..16usize {
                let dy = sy + py as i32 - 16;
                if !(0..224).contains(&dy) {
                    continue;
                }
                let row = if flipy { 15 - py } else { py };
                let qy = if row < 8 { row } else { 16 + (row - 8) };
                let off0 = spr_base + code * 32 + qy;
                let p0_l = self.gfx1.get(off0).copied().unwrap_or(0);
                let p0_r = self.gfx1.get(off0 + 8).copied().unwrap_or(0);
                let p1_l = self.gfx1.get(off0 + plane_stride).copied().unwrap_or(0);
                let p1_r = self.gfx1.get(off0 + plane_stride + 8).copied().unwrap_or(0);
                let (p2_l, p2_r) = if is_3bpp {
                    (
                        self.gfx1.get(off0 + plane_stride * 2).copied().unwrap_or(0),
                        self.gfx1.get(off0 + plane_stride * 2 + 8).copied().unwrap_or(0),
                    )
                } else {
                    (0, 0)
                };
                for px in 0..16usize {
                    let dx = sx + px as i32;
                    if !(0..256).contains(&dx) {
                        continue;
                    }
                    let col = if flipx { 15 - px } else { px };
                    let (s0, s1, s2, bit) = if col < 8 {
                        (p0_l, p1_l, p2_l, 7 - col)
                    } else {
                        (p0_r, p1_r, p2_r, 15 - col)
                    };
                    let pix = if is_3bpp {
                        (((s0 >> bit) & 1) << 2) | (((s1 >> bit) & 1) << 1) | ((s2 >> bit) & 1)
                    } else {
                        (((s0 >> bit) & 1) << 1) | ((s1 >> bit) & 1)
                    };
                    if pix == 0 {
                        continue;
                    }
                    let pen = color * colors_per_pal + usize::from(pix);
                    self.fb.put_pixel_prio(dx, dy, self.palette.get(pen), 0);
                }
            }
        }
    }

    /// Yamato's background: 128 colours across the screen two pixels each, from the gradient ROM
    /// at the bank latch bits 3, 5 and 6 pick (`screen_update_yamato`).
    fn draw_yamato_gradient(&mut self) {
        let l = self.mainlatch;
        let bank = (usize::from((l >> 3) & 1) << 10)
            | (usize::from((l >> 5) & 1) << 9)
            | (usize::from((l >> 6) & 1) << 8)
            | if self.flip_x { 0x80 } else { 0 };
        let pal5 = |v: u8| (v << 3) | (v >> 2);
        let pal6 = |v: u8| (v << 2) | (v >> 4);
        for i in 0..0x80usize {
            let d0 = self.gradient.get(bank | i).copied().unwrap_or(0);
            let d1 = self.gradient.get(0x1000 | bank | i).copied().unwrap_or(0);
            let r = pal5(d0 & 0x1F);
            let g = pal5((d0 >> 5) | ((d1 << 3) & 0x18));
            let b = pal6(d1 >> 2);
            let start = (i * 2).wrapping_sub(8) & 0xFF;
            for x in start..start + 2 {
                if x < 256 {
                    for y in 0..224 {
                        self.fb.put_pixel_prio(x as i32, y, [r, g, b, 0xFF], 0);
                    }
                }
            }
        }
    }

    /// Top Roller's scrolled background tilemap (`gfx3`, `0x8C00..=0x8FFF` / `0x9400..=0x97FF`).
    fn draw_toprollr_bg(&mut self) {
        let plane_stride = self.gfx3.len() / 2;
        if plane_stride == 0 {
            return;
        }
        let num_tiles = (plane_stride / 8).max(1);
        let (x_min, x_max) = if self.flip_x { (24usize, 216usize) } else { (40usize, 232usize) };
        let bg_scroll_x = usize::from(self.toprollr_bg_vram[0]);
        for fy in 0..224usize {
            let my = fy + 16;
            for fx in x_min..x_max {
                let raw_x = if self.flip_x { 255 - fx } else { fx };
                let sx = raw_x.wrapping_add(bg_scroll_x) & 0xFF;
                let tx = sx >> 3;
                let px = sx & 7;
                let sy = if self.flip_y { 255 - my } else { my };
                let ty = sy >> 3;
                let py = sy & 7;
                let idx = ty * 32 + tx;
                let attr = self.toprollr_bg_cram[idx];
                let code = ((usize::from(attr & 0x40) << 2)
                    | usize::from(self.toprollr_bg_vram[idx]))
                    % num_tiles;
                let color = usize::from(attr & 0x0F);
                let bit = px;
                let b0 = self.gfx3.get(code * 8 + py).copied().unwrap_or(0);
                let b1 = self.gfx3.get(plane_stride + code * 8 + py).copied().unwrap_or(0);
                let pix = (((b0 >> bit) & 1) << 1) | ((b1 >> bit) & 1);
                let pen = 0x60 + color * 4 + usize::from(pix);
                self.fb.put_pixel_prio(fx as i32, fy as i32, self.palette.get(pen), 0);
            }
        }
    }

    fn render_frame(&mut self) {
        if self.hw_kind == CcHwKind::Swimmer {
            self.update_swimmer_bgcolor();
        }

        // Fill background (plus Swimmer side panel when enabled, `cclimber.cpp:1299`).
        let bg_color = self.palette.get(0);
        self.fb.clear(bg_color);
        if self.hw_kind == CcHwKind::Yamato {
            self.draw_yamato_gradient();
        } else if self.hw_kind == CcHwKind::TopRollr {
            self.draw_toprollr_bg();
        }
        if self.hw_kind == CcHwKind::Swimmer && self.sidebg_enabled {
            let side_color = self.palette.get(0x120);
            let (x_start, x_end) =
                if self.flip_x { (0usize, 64usize) } else { (192usize, 256usize) };
            for fy in 0..224usize {
                for fx in x_start..x_end {
                    self.fb.put_pixel_prio(fx as i32, fy as i32, side_color, 0);
                }
            }
        }

        self.draw_playfield();

        // Exact hardware draw order (`cclimber.cpp:1215-1226`).
        if (self.bigsprite_ctrl()[0] & 0x01) != 0 {
            self.draw_bigsprite();
            self.draw_sprites();
        } else {
            self.draw_sprites();
            self.draw_bigsprite();
        }
    }
}

struct CClimberZ80Bus<'a> {
    board: &'a mut CClimberBoard,
}

impl Z80Bus for CClimberZ80Bus<'_> {
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        if self.board.hw_kind == CcHwKind::TopRollr && address < 0x6000 {
            let base = if address < 0x4000 {
                usize::from((self.board.mainlatch >> 5) & 3).min(2) * 0x6000
            } else {
                0
            };
            return self
                .board
                .toprollr_opcodes
                .get(base + usize::from(address))
                .copied()
                .unwrap_or(0xFF);
        }
        let top = if self.board.hw_kind == CcHwKind::Yamato { 0x8000 } else { 0x6000 };
        if address < top
            && let Some(ref dec) = self.board.decrypted_opcodes
        {
            return dec.get(usize::from(address)).copied().unwrap_or(0xFF);
        }
        self.read(address, at)
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if self.board.hw_kind == CcHwKind::Bagmanf {
            return self.board.bagmanf_read(address);
        }
        let is_swimmer = matches!(self.board.hw_kind, CcHwKind::Swimmer | CcHwKind::Au);
        let is_toprollr = self.board.hw_kind == CcHwKind::TopRollr;
        let is_tangramq = self.board.hw_kind == CcHwKind::TangramQ;
        match address {
            0x0000..=0x5FFF if is_toprollr => {
                let base = if address < 0x4000 {
                    usize::from((self.board.mainlatch >> 5) & 3).min(2) * 0x6000
                } else {
                    0
                };
                self.board.toprollr_data.get(base + usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x6000..=0x6FFF if self.board.hw_kind == CcHwKind::Yamato => {
                self.board.ckong_ram[usize::from(address - 0x6000)]
            }
            0x7000..=0x7FFF if self.board.hw_kind == CcHwKind::Yamato => {
                self.board.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x0000..=0x5FFF => {
                self.board.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x6000..=0x7FFF if is_swimmer => {
                self.board.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x6000..=0x6BFF => self.board.ckong_ram[usize::from(address - 0x6000)],
            0x8000..=0x87FF if is_tangramq => self.board.in_sys,
            // Crazy Climber has 1 KiB of work RAM at 0x8000, Swimmer 2 KiB (`cclimber.cpp`).
            0x8000..=0x83FF => self.board.ram[usize::from(address - 0x8000)],
            0x8400..=0x87FF if is_swimmer => self.board.ram[usize::from(address - 0x8000)],
            0x8800..=0x8BFF => {
                if self.board.hw_kind == CcHwKind::CannonBall && address < 0x8900 {
                    0x00
                } else if is_swimmer {
                    self.board.bigsprite_ram[usize::from(address & 0xFF)]
                } else {
                    self.board.bigsprite_ram[usize::from(address - 0x8800)]
                }
            }
            0x8C00..=0x8FFF if is_swimmer => self.board.bigsprite_ram[usize::from(address & 0xFF)],
            0x8C00..=0x8FFF if is_toprollr => {
                self.board.toprollr_bg_vram[usize::from(address - 0x8C00)]
            }
            0x9000..=0x93FF if is_toprollr => self.board.video_ram[usize::from(address - 0x9000)],
            0x9400..=0x97FF if is_toprollr => {
                self.board.toprollr_bg_cram[usize::from(address - 0x9400)]
            }
            0x9000..=0x97FF => self.board.video_ram[usize::from(address & 0x3FF)],
            0x9800..=0x9BFF => self.board.attr_ram[usize::from(address - 0x9800)],
            0x9C00..=0x9FFF => self.board.color_ram[usize::from(address - 0x9C00)],
            0xA000..=0xA7FF => {
                if is_swimmer {
                    self.board.in_p2
                } else {
                    self.board.in_p1
                }
            }
            0xA800..=0xAFFF => {
                if is_swimmer {
                    self.board.in_p1
                } else {
                    self.board.in_p2
                }
            }
            0xB000..=0xB7FF => {
                if is_tangramq {
                    self.board.dsw2
                } else {
                    self.board.dsw
                }
            }
            0xB800..=0xBFFF => {
                if is_swimmer {
                    self.board.dsw2
                } else if is_tangramq {
                    self.board.dsw
                } else {
                    self.board.in_sys
                }
            }
            0xC000..=0xC7FF if self.board.is_guzzler || self.board.hw_kind == CcHwKind::Au => {
                self.board.guzzler_ram[usize::from(address - 0xC000)]
            }
            0xC000..=0xFFFF if is_toprollr => {
                self.board.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0xE000..=0xFFFF if self.board.is_guzzler => {
                self.board.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if self.board.hw_kind == CcHwKind::Bagmanf && self.board.bagmanf_write(address, value) {
            return;
        }
        let is_swimmer = matches!(self.board.hw_kind, CcHwKind::Swimmer | CcHwKind::Au);
        let is_toprollr = self.board.hw_kind == CcHwKind::TopRollr;
        let is_tangramq = self.board.hw_kind == CcHwKind::TangramQ;
        match address {
            0x6000..=0x6FFF if self.board.hw_kind == CcHwKind::Yamato => {
                self.board.ckong_ram[usize::from(address - 0x6000)] = value;
            }
            0x6000..=0x6BFF if !is_swimmer => {
                self.board.ckong_ram[usize::from(address - 0x6000)] = value;
            }
            0x8000..=0x83FF if !is_tangramq => {
                self.board.ram[usize::from(address - 0x8000)] = value
            }
            0x8400..=0x87FF if is_swimmer => self.board.ram[usize::from(address - 0x8000)] = value,
            0x8800..=0x8BFF => {
                if is_swimmer {
                    self.board.bigsprite_ram[usize::from(address & 0xFF)] = value;
                } else {
                    self.board.bigsprite_ram[usize::from(address - 0x8800)] = value;
                }
            }
            0x8C00..=0x8FFF if is_swimmer => {
                self.board.bigsprite_ram[usize::from(address & 0xFF)] = value;
            }
            0x8C00..=0x8FFF if is_toprollr => {
                self.board.toprollr_bg_vram[usize::from(address - 0x8C00)] = value;
            }
            0x9000..=0x93FF if is_toprollr => {
                self.board.video_ram[usize::from(address - 0x9000)] = value;
            }
            0x9400..=0x97FF if is_toprollr => {
                self.board.toprollr_bg_cram[usize::from(address - 0x9400)] = value;
            }
            0x9000..=0x97FF => self.board.video_ram[usize::from(address & 0x3FF)] = value,
            0x9800..=0x9BFF => self.board.attr_ram[usize::from(address - 0x9800)] = value,
            0x9C00..=0x9FFF => {
                // A5 not connected on color RAM (`cclimber_colorram_w`).
                let off = usize::from(address - 0x9C00);
                self.board.color_ram[off & !0x20] = value;
                self.board.color_ram[off | 0x20] = value;
            }
            0xA000..=0xA007 => {
                let high = (value & 1) != 0;
                let bit = address & 7;
                self.board.mainlatch =
                    (self.board.mainlatch & !(1 << bit)) | (u8::from(high) << bit);
                match address & 7 {
                    0 => self.board.nmi_mask = high,
                    1 => {
                        self.board.flip_x = high;
                        if self.board.hw_kind == CcHwKind::CannonBall {
                            self.board.flip_y = high;
                        }
                    }
                    2 => {
                        if self.board.hw_kind != CcHwKind::CannonBall {
                            self.board.flip_y = high;
                        }
                    }
                    3 => {
                        if self.board.hw_kind == CcHwKind::Swimmer {
                            self.board.sidebg_enabled = high;
                        } else if self.board.is_ckongb {
                            self.board.nmi_mask = high;
                        }
                    }
                    4 => {
                        if self.board.hw_kind == CcHwKind::Swimmer {
                            self.board.palette_bank = high;
                        } else if !is_swimmer && !is_tangramq {
                            self.board.sampler.set_trigger(high);
                        }
                    }
                    _ => {}
                }
            }
            0xA800..=0xAFFF if is_swimmer => {
                self.board.sound_latch = value;
                self.board.audio_int_pending = true;
            }
            0xA800 => self.board.sampler.sample_rate = value,
            0xB000..=0xB7FF if is_tangramq => {
                self.board.sound_latch = value;
                self.board.audio_int_pending = true;
            }
            0xB000 => self.board.sampler.sample_volume = value,
            0xB800..=0xBFFF if self.board.hw_kind == CcHwKind::Swimmer => {
                self.board.bgcolor = value;
            }
            0xB800..=0xBFFF if self.board.hw_kind == CcHwKind::Au => {
                self.board.update_au_palette_byte(usize::from(address & 0x7F), value);
            }
            0xC000..=0xC7FF if self.board.is_guzzler || self.board.hw_kind == CcHwKind::Au => {
                self.board.guzzler_ram[usize::from(address - 0xC000)] = value;
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if !matches!(
            self.board.hw_kind,
            CcHwKind::Swimmer | CcHwKind::Au | CcHwKind::Yamato | CcHwKind::TangramQ
        ) && (port & 0xFF) == 0x0C
        {
            self.board.ay.read(self.board.ay_addr)
        } else {
            0xFF
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        if self.board.hw_kind == CcHwKind::Yamato {
            match port & 0xFF {
                0x00 => self.board.sound_latch = value,
                0x01 => self.board.sound_latch2 = value,
                _ => {}
            }
            return 0;
        }
        if !matches!(self.board.hw_kind, CcHwKind::Swimmer | CcHwKind::Au | CcHwKind::TangramQ) {
            match port & 0xFF {
                0x08 => self.board.ay_addr = value & 0x0F,
                0x09 => {
                    self.board.ay.write(self.board.ay_addr, value);
                    if self.board.ay_addr == 14 {
                        self.board.sampler.start_address = value;
                    } else if self.board.ay_addr == 15 {
                        self.board.sampler.loop_address = value;
                    }
                }
                _ => {}
            }
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.board.hw_kind == CcHwKind::Bagmanf && self.board.nmi_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        // Le Bagnard's VBLANK `/INT` is held until acknowledged (`bagmanf_vblank_irq`, HOLD_LINE).
        self.board.nmi_pending = false;
        0xFF
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.board.hw_kind == CcHwKind::Bagmanf {
            return false;
        }
        let p = self.board.nmi_pending;
        self.board.nmi_pending = false;
        p
    }
}

struct SwimmerAudioBus<'a> {
    board: &'a mut CClimberBoard,
}

impl Z80Bus for SwimmerAudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x0FFF => {
                self.board.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x2000..=0x2FFF => self.board.audio_ram[usize::from(address & 0x3FF)],
            0x3000..=0x3FFF => {
                self.board.audio_int_pending = false;
                let v = self.board.sound_latch;
                if self.board.hw_kind == CcHwKind::Au {
                    self.board.sound_latch = 0;
                }
                v
            }
            0x4000..=0x4FFF => {
                self.board.audio_nmi_line = false;
                self.board.audio_nmi_pending = false;
                0xFF
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x2000..=0x2FFF => self.board.audio_ram[usize::from(address & 0x3FF)] = value,
            0x4000..=0x4FFF => {
                self.board.audio_nmi_line = false;
                self.board.audio_nmi_pending = false;
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        // Swimmer audio portmap uses `data_address_w` (even=data, odd=address, `cclimber.cpp:1694`).
        match port & 0xFF {
            0x00 => self.board.ay.write(self.board.ay_addr, value),
            0x01 => self.board.ay_addr = value & 0x0F,
            0x80 => self.board.ay2.write(self.board.ay2_addr, value),
            0x81 => self.board.ay2_addr = value & 0x0F,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.board.audio_int_pending
    }

    fn nmi(&mut self, _at: u64) -> bool {
        let p = self.board.audio_nmi_pending;
        self.board.audio_nmi_pending = false;
        p
    }
}

impl ArcadeDriver for CClimberBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }
    fn hardware_summary(&self) -> String {
        if matches!(self.hw_kind, CcHwKind::Swimmer | CcHwKind::Au) {
            "Tehkan Swimmer / Guzzler (Dual Z80 + Dual AY-3-8910 + 3bpp Video)".to_owned()
        } else {
            "Nichibutsu Crazy Climber (Z80 3.072 MHz + AY-3-8910 + 4-bit Voice Samples)".to_owned()
        }
    }
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let is_swimmer = matches!(self.hw_kind, CcHwKind::Swimmer | CcHwKind::Au);
        let yamato = self.hw_kind == CcHwKind::Yamato;
        let tangramq = self.hw_kind == CcHwKind::TangramQ;
        let is_3mhz = matches!(self.hw_kind, CcHwKind::Yamato | CcHwKind::TopRollr);
        // Swimmer's boards, Yamato, and Tangram Q have a sound Z80 and two AY-3-8910s.
        let two_ay = is_swimmer || yamato || tangramq;
        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        // 3.072 MHz / 60 Hz; Yamato's and Top Roller's Z80s run at 3 MHz.
        let main_frame_cycles = (if is_3mhz { 50_000 } else { 51_200 } * speed_pct) / 100;
        let out_samples = ((f64::from(DEFAULT_SAMPLE_RATE) / self.desc.screen.refresh_hz).round()
            as usize)
            .max(1);
        self.ay_buf.clear();
        self.sample_buf.clear();

        // AY-3-8910 clock per frame:
        // - Standard / Au / Tangram Q: 1.536 MHz / 60 Hz = 25_600 clocks -> 800 blocks of 4 x 8 clocks.
        // - Swimmer:  2.000 MHz / 60 Hz = 33_333 clocks -> 1042 blocks of 4 x 8 clocks.
        // - Yamato / Top Roller: 1.5 MHz / 60 Hz = 25_000 clocks -> 781 blocks of 4 x 8 clocks.
        let ay_blocks_total: usize = if is_3mhz {
            781
        } else if self.hw_kind == CcHwKind::Swimmer {
            1042
        } else {
            800
        };
        // Crazy Climber runs at 60 Hz, Swimmer's boards at 60.57 Hz (`cclimber.cpp`); both
        // with a 3.072 MHz Z80. The frame starts as VBLANK starts, with its NMI.
        let main_clock = (if is_3mhz { 3_000_000 } else { 3_072_000 } * speed_pct) / 100;
        let (fstart, fend) = if is_swimmer {
            crate::frame::bounds_rate(self.z80.cycles(), main_clock, 6057, 100)
        } else {
            crate::frame::bounds(self.z80.cycles(), main_frame_cycles)
        };
        let frame_len = (fend as i64 - fstart) as u64;
        // Swimmer's sound Z80 runs at 2 MHz, Au/TangramQ at 3.072 MHz, Yamato's at 1.5 MHz.
        let audio_clock: u64 = match self.hw_kind {
            CcHwKind::Au | CcHwKind::TangramQ => 3_072_000,
            CcHwKind::Yamato => 1_500_000,
            _ => 2_000_000,
        };
        if fstart >= 0 {
            if self.nmi_mask {
                self.nmi_pending = true;
            }
            if self.hw_kind == CcHwKind::Au {
                self.audio_nmi_pending = true;
            } else if tangramq && !self.audio_nmi_line {
                self.audio_nmi_line = true;
                self.audio_nmi_pending = true;
            }
        }

        for line in 0..264usize {
            let target = if line == 263 {
                fend
            } else {
                crate::frame::at(fstart, (line as u64 + 1) * frame_len / 264)
            };
            let mut z80 = self.z80;
            let mut bus = CClimberZ80Bus { board: self };
            crate::trace::run_z80(&mut z80, &mut bus, target);
            self.z80 = z80;

            if yamato {
                let atarget =
                    (u128::from(target) * u128::from(audio_clock) / u128::from(main_clock)) as u64;
                let mut az80 = self.audio_z80;
                az80.run(&mut YamatoAudioBus { board: self }, atarget);
                self.audio_z80 = az80;
            } else if tangramq {
                let atarget =
                    (u128::from(target) * u128::from(audio_clock) / u128::from(main_clock)) as u64;
                let mut az80 = self.audio_z80;
                az80.run(&mut TangramQAudioBus { board: self }, atarget);
                self.audio_z80 = az80;
            } else if is_swimmer {
                let atarget =
                    (u128::from(target) * u128::from(audio_clock) / u128::from(main_clock)) as u64;
                loop {
                    // Swimmer's sound NMI every 0x4000 ticks of 4 MHz: 8,192 of its 2 MHz
                    // cycles, raised one cycle early (frame rule 3).
                    let next = ((self.audio_z80.cycles() + 1) / 8192 + 1) * 8192 - 1;
                    let nmi = self.hw_kind == CcHwKind::Swimmer && next <= atarget;
                    let mut az80 = self.audio_z80;
                    let mut abus = SwimmerAudioBus { board: self };
                    az80.run(&mut abus, if nmi { next } else { atarget });
                    self.audio_z80 = az80;
                    if !nmi {
                        break;
                    }
                    if !self.audio_nmi_line {
                        self.audio_nmi_line = true;
                        self.audio_nmi_pending = true;
                    }
                }
            }

            if render_audio {
                let b_start = (line * ay_blocks_total) / 264;
                let b_end = ((line + 1) * ay_blocks_total) / 264;
                for _ in b_start..b_end {
                    let mut sum = 0.0f32;
                    if two_ay {
                        for _ in 0..4 {
                            self.ay.clock_many(8);
                            self.ay2.clock_many(8);
                            sum += self.ay.output() + self.ay2.output();
                        }
                        // Dual AY-3-8910 speaker mix.
                        let centered = self.ay_dc.process((sum * 0.25) * 5_460.0);
                        self.ay_buf.push(centered.clamp(-32_768.0, 32_767.0) as i16);
                    } else {
                        for _ in 0..4 {
                            self.ay.clock_many(8);
                            sum += self.ay.output();
                        }
                        // Single AY-3-8910 at 0.5 speaker route (`cclimber_a.cpp:73`): 3ch max = 16_380.
                        let centered = self.ay_dc.process((sum * 0.25) * 5_460.0);
                        self.ay_buf.push(centered.clamp(-32_768.0, 32_767.0) as i16);
                    }
                }
                if !two_ay {
                    let s_start = (line * out_samples) / 264;
                    let s_end = ((line + 1) * out_samples) / 264;
                    for _ in s_start..s_end {
                        let pcm = self.sampler.step_sample(&self.samples_rom);
                        // 4-bit R2R DAC at 0.5 speaker route (`cclimber_a.cpp:75`).
                        self.sample_buf.push((pcm * 14_000.0).clamp(-32_768.0, 32_767.0) as i16);
                    }
                }
            }
        }

        if render_video {
            self.render_frame();
        }
        if render_audio {
            self.mixer.begin_frame(out_samples);
            self.mixer.mix_resampled_mono(&self.ay_buf, 256);
            if !two_ay {
                self.mixer.mix_mono(&self.sample_buf, 256);
            }
            let _ = self.mixer.finish_frame(false);
        }
    }
    fn reset(&mut self) {
        self.z80 = crate::z80::power_on();
        self.audio_z80 = crate::z80::power_on();
        self.ay = Ym2149::ay38910();
        self.ay_addr = 0;
        self.ay2 = Ym2149::ay38910();
        self.ay2_addr = 0;
        self.ay_dc.reset();
        self.sampler = CClimberSamplePlayer::default();
        self.ckong_ram.fill(0);
        self.toprollr_bg_vram.fill(0);
        self.toprollr_bg_cram.fill(0);
        self.mainlatch = 0;
        self.sound_latch2 = 0;
        self.ram.fill(0);
        self.guzzler_ram.fill(0);
        self.audio_ram.fill(0);
        self.bigsprite_ram.fill(0);
        self.video_ram.fill(0);
        self.attr_ram.fill(0);
        self.color_ram.fill(0);
        self.au_pal_ram.fill(0);
        self.nmi_mask = false;
        self.nmi_pending = false;
        self.flip_x = false;
        self.flip_y = false;
        self.sidebg_enabled = false;
        self.palette_bank = false;
        self.bgcolor = 0;
        self.sound_latch = 0;
        self.audio_int_pending = false;
        self.audio_nmi_line = false;
        self.audio_nmi_pending = false;
        self.audio_nmi_accum = 0;
        self.mixer.reset();
    }
    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: 256, height: 224, rgba: self.fb.rgba() }
    }
    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }
    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.dsw = match self.hw_kind {
            CcHwKind::Swimmer | CcHwKind::Au | CcHwKind::Yamato => 0x00,
            CcHwKind::TangramQ => 0x8E,
            CcHwKind::TopRollr => 0x80,
            // 3 lives, 1C/1C table, Easy, English, 30000 bonus, Upright (`cclimber.cpp` bagmanf ports).
            CcHwKind::Bagmanf => 0xFE,
            CcHwKind::CannonBall => 0x07, // Scores + Progression Bars + Upright (`cclimber.cpp:1899`)
            CcHwKind::Standard => {
                if self.variant == PhxCcVariant::CKong {
                    0x80 // Upright cabinet, 3 lives, 1C/1C
                } else if self.variant == PhxCcVariant::RPatrol {
                    if config.free_play { 0x93 } else { 0x90 } // Upright + Stop on Error
                } else if config.free_play {
                    0xC0
                } else {
                    0x00
                }
            }
        };
        if self.hw_kind == CcHwKind::TangramQ {
            self.dsw2 = 0xFF;
        }
    }
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CCLM", 4, |io, v| {
            self.z80.state(io);
            self.audio_z80.state(io);
            self.ay.state(io);
            self.ay_addr.state(io);
            self.ay2.state(io);
            self.ay2_addr.state(io);
            self.ay_dc.state(io);
            self.sampler.state(io);
            self.ckong_ram.state(io);
            self.ram.state(io);
            self.guzzler_ram.state(io);
            self.audio_ram.state(io);
            self.bigsprite_ram.state(io);
            self.video_ram.state(io);
            self.attr_ram.state(io);
            self.color_ram.state(io);
            self.au_pal_ram.state(io);
            self.nmi_mask.state(io);
            self.nmi_pending.state(io);
            self.flip_x.state(io);
            self.flip_y.state(io);
            self.sidebg_enabled.state(io);
            self.palette_bank.state(io);
            self.bgcolor.state(io);
            self.sound_latch.state(io);
            self.audio_int_pending.state(io);
            self.audio_nmi_line.state(io);
            self.audio_nmi_pending.state(io);
            self.audio_nmi_accum.state(io);
            self.mixer.state(io);
            if v >= 3 {
                self.mainlatch.state(io);
                self.sound_latch2.state(io);
            }
            if v >= 4 {
                self.toprollr_bg_vram.state(io);
                self.toprollr_bg_cram.state(io);
            }
            if io.loading() && self.hw_kind == CcHwKind::Au {
                let snapshot = self.au_pal_ram.clone();
                for (i, &b) in snapshot.iter().enumerate() {
                    self.update_au_palette_byte(i, b);
                }
            }
        });
    }
    fn system_ram(&mut self) -> Option<&mut [u8]> {
        if matches!(self.hw_kind, CcHwKind::Yamato | CcHwKind::TangramQ | CcHwKind::TopRollr) {
            return Some(&mut self.ckong_ram);
        }
        let len =
            if matches!(self.hw_kind, CcHwKind::Swimmer | CcHwKind::Au) { 0x800 } else { 0x400 };
        Some(&mut self.ram[..len])
    }
}

/// Instantiates a Phoenix / Pleiads / Survival board driver.
pub fn create_phoenix(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(PhoenixBoard::new(rom_set, config)?))
}

/// Instantiates a Naughty Boy / Pop Flamer board driver.
pub fn create_naughtyb(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(NaughtyBoyBoard::new(rom_set, config)?))
}

/// Instantiates a Crazy Climber / Crazy Kong / River Patrol / Swimmer board driver.
pub fn create_cclimber(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(CClimberBoard::new(rom_set, config)?))
}

/// Yamato's sound Z80: it polls the two latches the main CPU writes and drives two
/// AY-3-8910s (`cclimber.cpp` yamato_audio_map, yamato_audio_portmap).
struct YamatoAudioBus<'a> {
    board: &'a mut CClimberBoard,
}

impl Z80Bus for YamatoAudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x07FF => self.board.audio_rom.get(usize::from(address)).copied().unwrap_or(0),
            0x5000..=0x53FF => self.board.audio_ram[usize::from(address & 0x3FF)],
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if let 0x5000..=0x53FF = address {
            self.board.audio_ram[usize::from(address & 0x3FF)] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x04 => self.board.sound_latch,
            0x08 => self.board.sound_latch2,
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x00 => self.board.ay_addr = value & 0x0F,
            0x01 => self.board.ay.write(self.board.ay_addr, value),
            0x02 => self.board.ay2_addr = value & 0x0F,
            0x03 => self.board.ay2.write(self.board.ay2_addr, value),
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }
}

/// Tangram Q's sound Z80 (`s1.a6`): IM 1 IRQ reads the sound latch at `0x4000`,
/// NMI ticks the music sequencer (acked at `0xA000`), and two AY-3-8910s sit at
/// `0x8000/0x8001` and `0x8008/0x8009`.
struct TangramQAudioBus<'a> {
    board: &'a mut CClimberBoard,
}

impl Z80Bus for TangramQAudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x1FFF => {
                self.board.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x4000..=0x4FFF => {
                self.board.audio_int_pending = false;
                self.board.sound_latch
            }
            0xE000..=0xE3FF => self.board.audio_ram[usize::from(address - 0xE000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x8000 => self.board.ay_addr = value & 0x0F,
            0x8001 => self.board.ay.write(self.board.ay_addr, value),
            0x8008 => self.board.ay2_addr = value & 0x0F,
            0x8009 => self.board.ay2.write(self.board.ay2_addr, value),
            0xA000..=0xAFFF => {
                self.board.audio_nmi_line = false;
                self.board.audio_nmi_pending = false;
            }
            0xE000..=0xE3FF => self.board.audio_ram[usize::from(address - 0xE000)] = value,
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
        self.board.audio_int_pending
    }

    fn nmi(&mut self, _at: u64) -> bool {
        let p = self.board.audio_nmi_pending;
        self.board.audio_nmi_pending = false;
        p
    }
}

#[cfg(test)]
mod cclimber_tests {
    use super::*;
    use cab_rom::{Orientation, ScreenSpec};

    static SYNTH_DESC: RomSetDesc = RomSetDesc {
        shortname: "cclimber",
        parent: None,
        bios: None,
        description: "Crazy Climber synthetic test",
        year: "1980",
        manufacturer: "Nichibutsu",
        driver_id: "cclimber",
        screen: ScreenSpec {
            width: 256,
            height: 224,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &[],
    };

    fn make_test_board() -> CClimberBoard {
        let mut proms = vec![0u8; 0x60];
        // Pen 0 = black; pen 1 = blue (0xC0); pen 2 = red (0x07); pen 3 = white (0xFF).
        proms[0] = 0x00;
        proms[1] = 0xC0;
        proms[2] = 0x07;
        proms[3] = 0xFF;
        // Color 1 pen 0 is bright green (0x38) to confirm pix==0 stays transparent.
        proms[4] = 0x38;
        proms[5] = 0xC0;
        proms[6] = 0x07;
        proms[7] = 0xFF;
        // Big sprite palette 0 (entries 64..68): pen 1 = blue, pen 2 = red, pen 3 = white.
        proms[64] = 0x38;
        proms[65] = 0xC0;
        proms[66] = 0x07;
        proms[67] = 0xFF;

        let mut gfx1 = vec![0u8; 0x4000];
        // Tile 1: plane 0 (MSB) = 0x80 (pixel 0 -> pix 2 = red), plane 1 (LSB) = 0x40 (pixel 1 -> pix 1 = blue).
        gfx1[8] = 0x80;
        gfx1[0x2000 + 8] = 0x40;
        // Sprite 1 (offset 32): top-left pixel plane 0 = 0x80 -> pix 2 = red.
        gfx1[32] = 0x80;

        let mut gfx2 = vec![0u8; 0x1000];
        // Big sprite tile 1: top-left pixel plane 0 = 0x80 -> pix 2 = red.
        gfx2[8] = 0x80;

        let palette = CClimberBoard::build_palette(CcHwKind::Standard, &proms);
        CClimberBoard {
            desc: &SYNTH_DESC,
            variant: PhxCcVariant::CClimber,
            hw_kind: CcHwKind::Standard,
            is_guzzler: false,
            is_ckongb: false,
            z80: crate::z80::power_on(),
            audio_z80: crate::z80::power_on(),
            ay: Ym2149::ay38910(),
            ay_addr: 0,
            ay2: Ym2149::ay38910(),
            ay2_addr: 0,
            ay_dc: CcDcBlocker::default(),
            sampler: CClimberSamplePlayer::default(),
            main_rom: vec![0u8; 0x6000],
            decrypted_opcodes: None,
            toprollr_opcodes: Vec::new(),
            toprollr_data: Vec::new(),
            audio_rom: Vec::new(),
            samples_rom: Vec::new(),
            gfx1,
            gfx2,
            gfx3: Vec::new(),
            palette,
            ckong_ram: vec![0u8; 0xC00],
            gradient: Vec::new(),
            toprollr_bg_vram: vec![0u8; 0x400],
            toprollr_bg_cram: vec![0u8; 0x400],
            mainlatch: 0,
            sound_latch2: 0,
            ports: None,
            ram: vec![0u8; 0x800],
            guzzler_ram: vec![0u8; 0x800],
            audio_ram: vec![0u8; 0x400],
            bigsprite_ram: vec![0u8; 0x400],
            video_ram: vec![0u8; 0x400],
            attr_ram: vec![0u8; 0x400],
            color_ram: vec![0u8; 0x400],
            au_pal_ram: vec![0u8; 0x80],
            nmi_mask: false,
            nmi_pending: false,
            flip_x: false,
            flip_y: false,
            sidebg_enabled: false,
            palette_bank: false,
            bgcolor: 0,
            sound_latch: 0,
            audio_int_pending: false,
            audio_nmi_line: false,
            audio_nmi_pending: false,
            audio_nmi_accum: 0,
            in_p1: 0,
            in_p2: 0,
            in_sys: 0x10,
            dsw: 0,
            dsw2: 0,
            config: DriverConfig::default(),
            fb: Framebuffer::new(256, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ay_buf: Vec::new(),
            sample_buf: Vec::new(),
        }
    }

    fn pixel_at(board: &CClimberBoard, x: usize, y: usize) -> [u8; 3] {
        let off = (y * 256 + x) * 4;
        let rgba = board.fb.rgba();
        [rgba[off], rgba[off + 1], rgba[off + 2]]
    }

    #[test]
    fn cclimber_playfield_pen0_is_transparent_and_bitplanes_are_msb_first() {
        let mut board = make_test_board();
        // Row ty=2 (visible fy=0), col tx=0: tile 1, color 1 (whose pen 0 is green in PROM).
        board.video_ram[2 * 32] = 1;
        board.color_ram[2 * 32] = 1;
        board.render_frame();
        // Plane 0 (bit 1) -> pen 2 = red (255, 0, 0).
        assert_eq!(pixel_at(&board, 0, 0), [255, 0, 0]);
        // Plane 1 (bit 0) -> pen 1 = blue (0, 0, 255), verifying resistor-weighted full blue 255.
        assert_eq!(pixel_at(&board, 1, 0), [0, 0, 255]);
        // Pixel 2 has pix==0 -> transparent over background pen 0 = black (NOT color 1 pen 0 green).
        assert_eq!(pixel_at(&board, 2, 0), [0, 0, 0]);
    }

    #[test]
    fn cclimber_bigsprite_uses_lower_right_quadrant_and_sprites_invert_y() {
        let mut board = make_test_board();
        // Place big sprite tile 1 at (bx=0, by=0) with scroll_x = 128-20 -> ctrl[3] = 116, scroll_y = 128-24 -> ctrl[2] = 104.
        // Visible at mx = (128 - 108) = 20, my = (128 - 104) = 24 -> fy = 24 - 16 = 8.
        board.bigsprite_ram[0] = 1;
        board.attr_ram[0xDC] = 0; // bigsprite over sprites
        board.attr_ram[0xDD] = 0; // color 0, no flip
        board.attr_ram[0xDE] = 104; // y scroll
        board.attr_ram[0xDF] = 116; // x scroll + 8

        // Sprite 0: code=1, raw_x=49 (sx=50), raw_y=200 -> y = 240-200 = 40 -> fy = 40-16 = 24.
        board.attr_ram[0x80] = 1;
        board.attr_ram[0x81] = 0;
        board.attr_ram[0x82] = 200;
        board.attr_ram[0x83] = 49;

        board.render_frame();
        assert_eq!(pixel_at(&board, 20, 8), [255, 0, 0]);
        assert_eq!(pixel_at(&board, 50, 24), [255, 0, 0]);
    }

    #[test]
    fn bagmanf_decodes_its_own_map_and_holds_int_until_acknowledged() {
        let mut board = make_test_board();
        board.hw_kind = CcHwKind::Bagmanf;
        board.in_p1 = 0x11;
        board.in_p2 = 0x22;
        board.in_sys = 0x33;
        let mut bus = CClimberZ80Bus { board: &mut board };
        assert_eq!(bus.read(0x8000, 0), 0x11);
        assert_eq!(bus.read(0x8800, 0), 0x22);
        assert_eq!(bus.read(0x9800, 0), 0x33);
        bus.write(0x9801, 0xA5, 0);
        bus.write(0x9840, 0x07, 0);
        bus.write(0x98DC, 0x5A, 0);
        bus.write(0xFFE3, 0x44, 0);
        bus.write(0x9400, 0x99, 0);
        assert_eq!(bus.board.attr_ram[0x81], 0xA5);
        assert_eq!(bus.board.color_ram[0x40], 0x07);
        assert_eq!(bus.board.color_ram[0x60], 0x00);
        assert_eq!(bus.board.attr_ram[0xDC], 0x5A);
        assert_eq!(bus.board.attr_ram[0x03], 0x44);
        assert_eq!(bus.board.video_ram[0], 0x00);

        bus.board.nmi_pending = true;
        assert!(!bus.nmi(0));
        assert!(bus.int(0));
        assert!(bus.int(1));
        bus.acknowledge(2);
        assert!(!bus.int(3));
    }
}
