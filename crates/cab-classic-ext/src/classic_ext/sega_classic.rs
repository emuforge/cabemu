//! Classic Sega arcade board drivers:
//! - `vicdual`: Sega Vic Dual (Carnival with I8035 + AY-3-8912/PIT8253, Head On,
//!   Tranquilizer Gun, Pulsar, Depthcharge, Invinco, Space Trek, Safari, Heiankyo Alien).
//! - `zaxxon`: Sega Zaxxon / Super Zaxxon / Future Spy (Z80 + isometric diagonal-scroll
//!   background + 32x32 sprites + discrete sound) and Congo Bongo (Z80 + dual SN76489).
//! - `turbo`: Sega Z80-3D (Turbo, SubRoc-3D, Buck Rogers) with exact PROM-driven road &
//!   hardware-scaled sprite rasterizer, discrete racing audio, and modern gamepad driving controls.
//!
//! Hardware implementations are derived from audited BSD-3-Clause MAME `mame0289`
//! sources (`sega/vicdual.cpp`, `sega/vicdual_v.cpp`, `sega/vicdual_a.cpp`,
//! `sega/zaxxon.cpp`, `sega/zaxxon_v.cpp`, `sega/zaxxon_a.cpp`,
//! `sega/turbo.cpp`, `sega/turbo_v.cpp`, `sega/turbo_a.cpp`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_i8080::{Bus as I8080Bus, Cpu as I8080Cpu};
use forge_mcs48::{Bus as Mcs48Bus, Cpu as Mcs48Cpu, Model as Mcs48Model};
use forge_sn76489::{Kind as PsgKind, Psg as Sn76489};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::sega_classic_roms::{SegaClassicVariant, rom_chunk_map, variant_for};
use super::vicdual_io::{self, Layout, Machine, Reads, Signal};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Sega Vic Dual boards.
pub const VICDUAL_DRIVER_ID: &str = "vicdual";
/// Board driver identifier for Sega Zaxxon / Congo Bongo boards.
pub const ZAXXON_DRIVER_ID: &str = "zaxxon";
/// Board driver identifier for Sega Turbo / SubRoc-3D / Buck Rogers boards.
pub const TURBO_DRIVER_ID: &str = "turbo";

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

/// 3-bit RGB standard Sega resistor-network color lookup (`1000/470/220` RG, `470/220` B).
fn sega_rgb332(v: u8) -> [u8; 4] {
    let r =
        (u16::from(v & 1) * 0x21 + u16::from((v >> 1) & 1) * 0x47 + u16::from((v >> 2) & 1) * 0x97)
            .min(255) as u8;
    let g = (u16::from((v >> 3) & 1) * 0x21
        + u16::from((v >> 4) & 1) * 0x47
        + u16::from((v >> 5) & 1) * 0x97)
        .min(255) as u8;
    let b = (u16::from((v >> 6) & 1) * 0x51 + u16::from((v >> 7) & 1) * 0xAE).min(255) as u8;
    [r, g, b, 255]
}

// ============================================================================
// Minimal Intel 8255 PPI (shared by Zaxxon & Turbo)
// ============================================================================

#[derive(Clone, Debug, Default)]
struct Ppi8255 {
    pa_out: u8,
    pb_out: u8,
    pc_out: u8,
    ctrl: u8,
}

impl Ppi8255 {
    fn write(&mut self, reg: u8, val: u8) -> Option<(u8, u8)> {
        match reg & 3 {
            0 => {
                self.pa_out = val;
                Some((0, val))
            }
            1 => {
                self.pb_out = val;
                Some((1, val))
            }
            2 => {
                self.pc_out = val;
                Some((2, val))
            }
            _ => {
                if (val & 0x80) != 0 {
                    self.ctrl = val;
                    None
                } else {
                    // BSR mode: set/reset individual bit of Port C.
                    let bit = (val >> 1) & 7;
                    if (val & 1) != 0 {
                        self.pc_out |= 1 << bit;
                    } else {
                        self.pc_out &= !(1 << bit);
                    }
                    Some((2, self.pc_out))
                }
            }
        }
    }
}

impl Stateful for Ppi8255 {
    fn state(&mut self, io: &mut StateIo) {
        self.pa_out.state(io);
        self.pb_out.state(io);
        self.pc_out.state(io);
        self.ctrl.state(io);
    }
}

// ============================================================================
// Driver 1: Sega Vic Dual (`sega/vicdual.cpp`, `vicdual_v.cpp`, `vicdual_a.cpp`)
// ============================================================================

/// 3-channel Intel 8253 PIT tone generator used by `carnivalb`.
#[derive(Clone, Debug, Default)]
struct Pit8253 {
    reload: [u16; 3],
    count: [u16; 3],
    out_high: [bool; 3],
    hi_latch: [bool; 3],
    ctrl: [u8; 3],
}

impl Pit8253 {
    fn write(&mut self, reg: u8, val: u8) {
        let r = usize::from(reg & 3);
        if r == 3 {
            let ch = usize::from((val >> 6) & 3);
            if ch < 3 {
                self.ctrl[ch] = val;
                self.hi_latch[ch] = false;
            }
        } else {
            let rw = (self.ctrl[r] >> 4) & 3;
            match rw {
                1 => {
                    self.reload[r] = u16::from(val);
                    self.count[r] = self.reload[r];
                }
                2 => {
                    self.reload[r] = u16::from(val) << 8;
                    self.count[r] = self.reload[r];
                }
                _ => {
                    if !self.hi_latch[r] {
                        self.reload[r] = (self.reload[r] & 0xFF00) | u16::from(val);
                    } else {
                        self.reload[r] = (self.reload[r] & 0x00FF) | (u16::from(val) << 8);
                        self.count[r] = self.reload[r];
                    }
                    self.hi_latch[r] = !self.hi_latch[r];
                }
            }
        }
    }

    fn step_sample(&mut self, clocks: u32) -> f32 {
        let mut sum = 0.0f32;
        for ch in 0..3 {
            let period = u32::from(self.reload[ch]);
            if period >= 8 {
                let mut c = u32::from(self.count[ch]);
                if clocks >= c {
                    let rem = clocks - c;
                    let toggles = 1 + rem / period;
                    if (toggles & 1) != 0 {
                        self.out_high[ch] = !self.out_high[ch];
                    }
                    c = period - (rem % period);
                } else {
                    c -= clocks;
                }
                self.count[ch] = c as u16;
                sum += if self.out_high[ch] { 0.25 } else { -0.25 };
            }
        }
        sum
    }
}

impl Stateful for Pit8253 {
    fn state(&mut self, io: &mut StateIo) {
        self.reload.state(io);
        self.count.state(io);
        self.out_high.state(io);
        self.hi_latch.state(io);
        self.ctrl.state(io);
    }
}

/// Vic Dual discrete SFX synthesizer (Carnival rifle/clang/duck/pipe/bonus/bear & Head On car/crash/screech).
#[derive(Clone, Debug)]
struct VicDualDiscreteSfx {
    port1: u8,
    port2: u8,
    rifle_env: f64,
    clang_env: f64,
    clang_phase: f64,
    pipe_env: f64,
    pipe_phase: f64,
    bonus_env: f64,
    bonus_phase: f64,
    duck_phase: f64,
    car_phase: f64,
    crash_env: f64,
    lfsr: u32,
}

impl Default for VicDualDiscreteSfx {
    fn default() -> Self {
        Self {
            port1: 0xFF,
            port2: 0xFF,
            rifle_env: 0.0,
            clang_env: 0.0,
            clang_phase: 0.0,
            pipe_env: 0.0,
            pipe_phase: 0.0,
            bonus_env: 0.0,
            bonus_phase: 0.0,
            duck_phase: 0.0,
            car_phase: 0.0,
            crash_env: 0.0,
            lfsr: 0x1_5555,
        }
    }
}

impl VicDualDiscreteSfx {
    fn for_board(is_carnival: bool) -> Self {
        let mut s = Self::default();
        if !is_carnival {
            // Non-Carnival discrete audio ports are active-high; start silent.
            s.port1 = 0x00;
            s.port2 = 0x00;
        }
        s
    }

    fn write_carnival_1(&mut self, data: u8) {
        let gone_low = (self.port1 ^ data) & !data;
        self.port1 = data;
        if (gone_low & 0x01) != 0 {
            self.rifle_env = 1.0;
        }
        if (gone_low & 0x02) != 0 {
            self.clang_env = 1.0;
        }
        if (gone_low & 0x20) != 0 {
            self.pipe_env = 1.0;
        }
        if (gone_low & 0xC0) != 0 {
            self.bonus_env = 1.0;
        }
    }

    fn write_carnival_2(&mut self, data: u8) {
        let gone_low = (self.port2 ^ data) & !data;
        self.port2 = data;
        if (gone_low & 0x24) != 0 {
            self.bonus_env = 1.0;
        }
    }

    fn write_headon(&mut self, data: u8) {
        let changed = self.port1 ^ data;
        self.port1 = data;
        if (changed & 0x04) != 0 && (data & 0x04) != 0 {
            self.crash_env = 1.0;
        }
        if (changed & 0x20) != 0 && (data & 0x20) != 0 {
            self.bonus_env = 1.0;
        }
    }

    fn step_sample(&mut self, is_carnival: bool) -> f32 {
        let bit = ((self.lfsr >> 16) ^ (self.lfsr >> 13)) & 1;
        self.lfsr = ((self.lfsr << 1) | bit) & 0x1_FFFF;
        let noise = if (self.lfsr & 1) != 0 { 1.0 } else { -1.0 };

        let mut out = 0.0f64;
        if is_carnival {
            if self.rifle_env > 0.002 {
                out += noise * self.rifle_env * 0.35;
                self.rifle_env *= (-AUDIO_DT / 0.055).exp();
            }
            if self.clang_env > 0.002 {
                self.clang_phase = (self.clang_phase + 1120.0 * AUDIO_DT) % 1.0;
                out += (if self.clang_phase < 0.5 { 1.0 } else { -1.0 }) * self.clang_env * 0.25;
                self.clang_env *= (-AUDIO_DT / 0.14).exp();
            }
            if self.pipe_env > 0.002 {
                self.pipe_phase = (self.pipe_phase + 740.0 * AUDIO_DT) % 1.0;
                out += (if self.pipe_phase < 0.5 { 1.0 } else { -1.0 }) * self.pipe_env * 0.25;
                self.pipe_env *= (-AUDIO_DT / 0.11).exp();
            }
            if self.bonus_env > 0.002 {
                let f = 440.0 + 440.0 * self.bonus_env;
                self.bonus_phase = (self.bonus_phase + f * AUDIO_DT) % 1.0;
                out += (if self.bonus_phase < 0.5 { 1.0 } else { -1.0 }) * self.bonus_env * 0.25;
                self.bonus_env *= (-AUDIO_DT / 0.18).exp();
            }
            // Active-low duck loop bits 2,3,4 on port 1
            if (self.port1 & 0x1C) != 0x1C {
                let f = if (self.port1 & 0x04) == 0 {
                    320.0
                } else if (self.port1 & 0x08) == 0 {
                    380.0
                } else {
                    440.0
                };
                self.duck_phase = (self.duck_phase + f * AUDIO_DT) % 1.0;
                out += (if self.duck_phase < 0.5 { 1.0 } else { -1.0 }) * 0.12;
            }
        } else {
            // Head On / generic Vic Dual discrete engine + screech + crash + bonus
            if (self.port1 & 0x40) != 0 {
                let f = if (self.port1 & 0x01) != 0 { 165.0 } else { 95.0 };
                self.car_phase = (self.car_phase + f * AUDIO_DT) % 1.0;
                out += (if self.car_phase < 0.5 { 1.0 } else { -1.0 }) * 0.22;
            }
            if (self.port1 & 0x12) != 0 {
                self.clang_phase = (self.clang_phase + 260.0 * AUDIO_DT) % 1.0;
                out += (if self.clang_phase < 0.5 { 1.0 } else { -1.0 }) * 0.16;
            }
            if self.crash_env > 0.002 {
                out += noise * self.crash_env * 0.35;
                self.crash_env *= (-AUDIO_DT / 0.24).exp();
            }
            if self.bonus_env > 0.002 {
                self.bonus_phase = (self.bonus_phase + 660.0 * AUDIO_DT) % 1.0;
                out += (if self.bonus_phase < 0.5 { 1.0 } else { -1.0 }) * self.bonus_env * 0.25;
                self.bonus_env *= (-AUDIO_DT / 0.15).exp();
            }
        }
        out as f32
    }
}

impl Stateful for VicDualDiscreteSfx {
    fn state(&mut self, io: &mut StateIo) {
        self.port1.state(io);
        self.port2.state(io);
        self.rifle_env.state(io);
        self.clang_env.state(io);
        self.clang_phase.state(io);
        self.pipe_env.state(io);
        self.pipe_phase.state(io);
        self.bonus_env.state(io);
        self.bonus_phase.state(io);
        self.duck_phase.state(io);
        self.car_phase.state(io);
        self.crash_env.state(io);
        self.lfsr.state(io);
    }
}

struct VicDualBoard {
    desc: &'static RomSetDesc,
    variant: SegaClassicVariant,
    z80: Z80Cpu,
    mcu: Mcs48Cpu,
    ay: Ym2149,
    ay_addr: u8,
    ay_dc: f32,
    pit: Pit8253,
    sfx: VicDualDiscreteSfx,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    proms: Vec<u8>,
    vram: Vec<u8>,
    ram: Vec<u8>,
    char_ram: Vec<u8>,
    palette_bank: u8,
    music_data: u8,
    music_bus: u8,
    mcu_in_reset: bool,
    coin_status: bool,
    coin_timer_frames: u8,
    prev_coin: bool,
    frame_tick: u64,
    /// Depthcharge's 8080, in place of the Z80 (`vicdual.cpp` depthch).
    i8080: Option<I8080Cpu>,
    tranq_prot: u8,
    /// MAME's machine for this set (`vicdual.cpp`).
    machine: Machine,
    /// The set's input ports as MAME defines them, when `vicdual_ports.tsv` has them.
    layout: Option<Layout>,
    /// Signals wired to input bits.
    signals: &'static [(usize, u8, Signal)],
    /// Safari's extra work RAM.
    safari_ram: Vec<u8>,
    /// The cycle where the coin switch opens again, 70 ms after a coin (`coin_in`); 0 if none.
    coin_clear_at: u64,
    /// Samurai's protection latch.
    samurai_prot: u8,
    in0: u8,
    in1: u8,
    in2: u8,
    in3: u8,
    config: DriverConfig,
    fb: Framebuffer,
    mixer: AudioMixer,
    ay_buf: Vec<i16>,
    sfx_buf: Vec<i16>,
}

impl VicDualBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = variant_for(rom_set.desc.shortname);
        let main_rom = load_unpacked_region(rom_set, "maincpu", 0x4000);
        let audio_rom = load_unpacked_region(rom_set, "audiocpu", 0x400);
        let proms = load_unpacked_region(rom_set, "proms", 0);
        let (machine_name, ports) =
            vicdual_io::game(rom_set.desc.shortname).unwrap_or(("vicdual", "vicdual"));
        let machine = vicdual_io::machine(machine_name);
        let is_carnival =
            matches!(variant, SegaClassicVariant::CarnivalAy | SegaClassicVariant::CarnivalPit);

        let mut board = Self {
            desc: rom_set.desc,
            variant,
            z80: crate::z80::power_on(),
            mcu: Mcs48Cpu::new(Mcs48Model::I8048),
            ay: Ym2149::ay38910(),
            ay_addr: 0,
            ay_dc: 0.0,
            pit: Pit8253::default(),
            sfx: VicDualDiscreteSfx::for_board(is_carnival),
            main_rom,
            audio_rom,
            proms,
            vram: vec![0u8; 0x400],
            ram: vec![0u8; 0x400],
            char_ram: vec![0u8; 0x800],
            palette_bank: 0,
            music_data: 0,
            music_bus: 0,
            mcu_in_reset: false,
            coin_status: true,
            coin_timer_frames: 0,
            prev_coin: false,
            frame_tick: 0,
            tranq_prot: 0,
            i8080: machine.i8080.then(I8080Cpu::new),
            machine,
            layout: vicdual_io::layout(ports),
            signals: vicdual_io::signals(ports),
            safari_ram: vec![0u8; 0x1000],
            coin_clear_at: 0,
            samurai_prot: 0,
            in0: 0xFF,
            in1: 0xFF,
            in2: 0xFF,
            in3: 0xFF,
            config: *config,
            fb: Framebuffer::new(256, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ay_buf: Vec::with_capacity(2048),
            sfx_buf: Vec::with_capacity(1024),
        };
        board.apply_config(config);
        board.reset();
        Ok(board)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let coin = p1.has(ArcadePad::COIN) || p2.has(ArcadePad::COIN);
        // A coin pulses the Z80's RESET and holds the coin switch closed for 70 ms; the game
        // sets coin status by a write, and the switch opening clears it (`vicdual.cpp`
        // coin_in, assert_coin_status, clear_coin_status). MAME's reset keeps AF, SP and IM.
        if coin && !self.prev_coin {
            if let Some(cpu) = &mut self.i8080 {
                cpu.reset();
            } else {
                let (a, f, sp, im) = (self.z80.a, self.z80.f, self.z80.sp, self.z80.im);
                self.z80.reset();
                (self.z80.a, self.z80.f, self.z80.sp, self.z80.im) = (a, f, sp, im);
            }
            self.coin_clear_at = self.cpu_cycles() + vicdual_io::CPU_HZ * 70 / 1000;
        }
        self.prev_coin = coin;
        if let Some(l) = &self.layout {
            [self.in0, self.in1, self.in2, self.in3] = l.ports(input);
            return;
        }

        if matches!(self.variant, SegaClassicVariant::CarnivalAy | SegaClassicVariant::CarnivalPit)
        {
            // Carnival input layout (`vicdual.cpp` INPUT_PORTS_START(carnival)):
            // IN0 bit 4 = demo sounds (active low = ON -> 0)
            let in0 = 0xE3u8; // demo sounds ON (bit 4 low)
            let mut in1 = 0xF7u8;
            if p1.has(ArcadePad::LEFT) {
                in1 &= !0x10;
            }
            if p1.has(ArcadePad::RIGHT) {
                in1 &= !0x20;
            }
            let mut in2 = 0xF7u8;
            if p1.has(ArcadePad::START) {
                in2 &= !0x10;
            }
            if p1.has(ArcadePad::BTN1) {
                in2 &= !0x20;
            }
            let mut in3 = 0xF7u8;
            if p2.has(ArcadePad::START) {
                in3 &= !0x20;
            }
            self.in0 = in0;
            self.in1 = in1;
            self.in2 = in2;
            self.in3 = in3;
        } else {
            // Head On / generic Vic Dual 4-way + Fire + Start1/2 layout.
            let mut in0 = 0xFFu8;
            let mut in1 = 0xF7u8;
            let mut in2 = 0xF7u8;
            let mut in3 = 0xF7u8;
            if p1.has(ArcadePad::UP) {
                in0 &= !0x10;
            }
            if p1.has(ArcadePad::DOWN) {
                in0 &= !0x20;
            }
            if p1.has(ArcadePad::LEFT) {
                in1 &= !0x10;
            }
            if p1.has(ArcadePad::RIGHT) {
                in1 &= !0x20;
            }
            if p1.has(ArcadePad::START) {
                in2 &= !0x10;
            }
            if p1.has(ArcadePad::BTN1) {
                in2 &= !0x20;
            }
            if p2.has(ArcadePad::START) {
                in3 &= !0x20;
            }
            self.in0 = in0;
            self.in1 = in1;
            self.in2 = in2;
            self.in3 = in3;
        }
    }

    fn render_frame(&mut self) {
        // Vic Dual color PROM bit order (`vicdual_v.cpp`):
        // bg = bits 1(G), 2(B), 3(R); fg = bits 5(G), 6(B), 7(R).
        static PROM_COLORS: [[u8; 4]; 8] = [
            [0, 0, 0, 255],
            [0, 255, 0, 255],
            [0, 0, 255, 255],
            [0, 255, 255, 255],
            [255, 0, 0, 255],
            [255, 255, 0, 255],
            [255, 0, 255, 255],
            [255, 255, 255, 255],
        ];
        self.fb.clear([0, 0, 0, 255]);
        let has_prom = !self.proms.is_empty();

        for ty in 0..28usize {
            for tx in 0..32usize {
                let code = usize::from(self.vram[ty * 32 + tx]);
                let (bg, fg) = if has_prom {
                    let p_idx = ((code >> 5) | (usize::from(self.palette_bank & 3) << 3))
                        % self.proms.len();
                    let pv = self.proms[p_idx];
                    (
                        PROM_COLORS[usize::from((pv >> 1) & 7)],
                        PROM_COLORS[usize::from((pv >> 5) & 7)],
                    )
                } else {
                    ([0, 0, 0, 255], [255, 255, 255, 255])
                };
                for py in 0..8usize {
                    let bits = self.char_ram[(code << 3) | py];
                    let sy = (ty * 8 + py) as i32;
                    for px in 0..8usize {
                        let col = if ((bits >> (7 - px)) & 1) != 0 { fg } else { bg };
                        self.fb.put_pixel_prio((tx * 8 + px) as i32, sy, col, 0);
                    }
                }
            }
        }
    }
}

impl VicDualBoard {
    /// The main CPU's cycles.
    fn cpu_cycles(&self) -> u64 {
        self.i8080.as_ref().map_or(self.z80.cycles(), I8080Cpu::cycles)
    }

    /// The coin switch opens at its time: coin status clears unless set again since.
    fn settle_coin(&mut self, at: u64) {
        if self.coin_clear_at != 0 && at >= self.coin_clear_at {
            self.coin_status = false;
            self.coin_clear_at = 0;
        }
    }

    /// Input port `n` at cycle `at`, its signal bits included.
    fn port(&mut self, n: usize, at: u64) -> u8 {
        self.settle_coin(at);
        let mut v = [self.in0, self.in1, self.in2, self.in3][n];
        if self.signals.is_empty() {
            return v;
        }
        let (v64, vblank_comp, cblank) = vicdual_io::beam(at);
        for &(port, bit, signal) in self.signals {
            if port != n {
                continue;
            }
            let on = match signal {
                Signal::V64 => v64,
                Signal::Cblank => cblank,
                Signal::Vblank => vblank_comp,
                Signal::Timer => vicdual_io::timer(at),
                Signal::Coin => self.coin_status,
                Signal::CoinLow => !self.coin_status,
                Signal::Lives(p) => {
                    let lives =
                        self.layout.as_ref().map_or(0, |l| l.lives[usize::from(p >> 8 & 1)]);
                    lives & (p & 0xFF) as u8 == 0
                }
                Signal::Samurai(b) => {
                    let answer: u8 = match self.samurai_prot {
                        0xAB => 0x02,
                        0x1D => 0x0C,
                        _ => 0,
                    };
                    (answer >> b) & 1 != 0
                }
            };
            v = if on { v | bit } else { v & !bit };
        }
        v
    }
}

impl VicDualBoard {
    /// A memory read on the board's map.
    fn mem_read(&mut self, address: u16) -> u8 {
        let m = self.machine;
        if address < 0x8000 {
            if m.tranqgun_prot && address >= 0x4000 {
                return if address == 0x7800 { self.tranq_prot } else { 0 };
            }
            if address >= m.rom_top {
                return 0;
            }
            return self.main_rom.get(usize::from(address & m.rom_mask)).copied().unwrap_or(0);
        }
        if address < m.ram_base {
            return if m.safari_ram { self.safari_ram[usize::from(address & 0x0FFF)] } else { 0 };
        }
        match address & 0x0FFF {
            0x000..=0x3FF => self.vram[usize::from(address & 0x3FF)],
            0x400..=0x7FF => self.ram[usize::from(address & 0x3FF)],
            _ => self.char_ram[usize::from(address & 0x7FF)],
        }
    }

    fn mem_write(&mut self, address: u16, value: u8) {
        let m = self.machine;
        if address < 0x8000 {
            if m.tranqgun_prot && address == 0x4000 {
                self.tranq_prot = match value {
                    0xD8 => 0x02,
                    0x3A => 0x01,
                    0x6A => 0x06,
                    _ => self.tranq_prot,
                };
            } else if m.samurai_prot {
                self.samurai_prot = value;
            }
            return;
        }
        if address < m.ram_base {
            if m.safari_ram {
                self.safari_ram[usize::from(address & 0x0FFF)] = value;
            }
            return;
        }
        match address & 0x0FFF {
            0x000..=0x3FF => self.vram[usize::from(address & 0x3FF)] = value,
            0x400..=0x7FF => self.ram[usize::from(address & 0x3FF)] = value,
            _ => self.char_ram[usize::from(address & 0x7FF)] = value,
        }
    }

    fn io_input(&mut self, port: u16, at: u64) -> u8 {
        let m = self.machine;
        let offset = (port as u8) & m.io_mask;
        match m.reads {
            Reads::Decoded => self.port(usize::from(offset & 3), at),
            Reads::Gates(sel) => {
                let mut v = 0xFF;
                for (n, &bit) in sel.iter().enumerate() {
                    if bit != 0 && offset & bit != 0 {
                        v &= self.port(n, at);
                    }
                }
                v
            }
        }
    }

    fn io_output(&mut self, port: u16, value: u8, at: u64) {
        let m = self.machine;
        let p = (port as u8) & m.io_mask;
        if m.carnival {
            if (p & 0x01) != 0 {
                self.sfx.write_carnival_1(value);
            }
            if (p & 0x02) != 0 {
                self.sfx.write_carnival_2(value);
                let hold_rst = (value & 0x10) == 0;
                if self.mcu_in_reset && !hold_rst {
                    self.mcu = Mcs48Cpu::new(Mcs48Model::I8048);
                }
                self.mcu_in_reset = hold_rst;
            }
        }
        if (p & m.headon_audio) != 0 {
            self.sfx.write_headon(value);
        }
        if (p & m.coin) != 0 {
            self.settle_coin(at);
            self.coin_status = true;
        }
        if (p & m.palette.0) != 0 {
            self.palette_bank = (value & 3) ^ m.palette.1;
        }
    }
}

struct VicDualZ80Bus<'a> {
    board: &'a mut VicDualBoard,
}

// MAME's Z80 reads and writes I/O at the start of the I/O cycle, two T-states before its wait
// state (`z80.lst` in, out; `z80make.py`): the time its screen and timer see.
impl Z80Bus for VicDualZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.board.mem_read(address)
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.board.mem_write(address, value);
    }
    fn input(&mut self, port: u16, at: u64) -> u8 {
        self.board.io_input(port, at.saturating_sub(2))
    }
    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        self.board.io_output(port, value, at.saturating_sub(2));
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        false
    }
}

struct VicDual8080Bus<'a> {
    board: &'a mut VicDualBoard,
}

// MAME's 8080 takes an instruction's cycles before it runs it (`i8085.cpp` execute_one), so its
// I/O falls at the instruction's end: two cycles after T2 of the I/O cycle of IN and OUT.
impl I8080Bus for VicDual8080Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.board.mem_read(address)
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.board.mem_write(address, value);
    }
    fn input(&mut self, port: u8, at: u64) -> u8 {
        self.board.io_input(u16::from(port), at + 2)
    }
    fn output(&mut self, port: u8, value: u8, at: u64) {
        self.board.io_output(u16::from(port), value, at + 2);
    }
}

struct CarnivalMcuBus<'a> {
    board: &'a mut VicDualBoard,
}

impl Mcs48Bus for CarnivalMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.board.audio_rom[usize::from(address & 0x3FF)]
    }
    fn output(&mut self, port: u8, value: u8, _at: u64) {
        if self.board.variant == SegaClassicVariant::CarnivalPit {
            if port == 1 {
                self.board.music_data = value;
            } else if port == 2 {
                if (!self.board.music_bus & value & 0x80) != 0 {
                    self.board.pit.write((value >> 5) & 3, self.board.music_data);
                }
                self.board.music_bus = value;
            }
        } else {
            if port == 1 {
                self.board.music_data = value;
            } else if port == 2 {
                self.board.music_bus = (value >> 6) & 3;
            }
            if (self.board.music_bus & 1) != 0 {
                if (self.board.music_bus & 2) != 0 {
                    self.board.ay_addr = self.board.music_data & 0x0F;
                } else {
                    self.board.ay.write(self.board.ay_addr, self.board.music_data);
                }
            }
        }
    }
    fn t1(&mut self, _at: u64) -> bool {
        ((!self.board.sfx.port2 >> 3) & 1) != 0
    }
}

impl ArcadeDriver for VicDualBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }
    fn hardware_summary(&self) -> String {
        match self.variant {
            SegaClassicVariant::CarnivalAy | SegaClassicVariant::CarnivalPit => {
                "Sega Vic Dual Carnival (Z80 1.93 MHz + I8035 + AY-3-8912 + Discrete SFX)"
                    .to_owned()
            }
            _ => "Sega Vic Dual (Z80 1.93 MHz + Color Char RAM + Discrete SFX)".to_owned(),
        }
    }
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.frame_tick = self.frame_tick.wrapping_add(1);
        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        // 123 cycles a line, 262 lines; the frame starts as VBLANK starts (`vicdual.cpp`).
        let z80_per_line = (vicdual_io::LINE * speed_pct) / 100;
        let (fstart, fend) =
            crate::frame::bounds(self.cpu_cycles(), z80_per_line * vicdual_io::LINES);
        let out_samples = ((f64::from(DEFAULT_SAMPLE_RATE) / self.desc.screen.refresh_hz).round()
            as usize)
            .max(1);
        let is_carnival = matches!(
            self.variant,
            SegaClassicVariant::CarnivalAy | SegaClassicVariant::CarnivalPit
        );
        self.ay_buf.clear();
        self.sfx_buf.clear();

        for line in 0..262usize {
            let target = if line == 261 {
                fend
            } else {
                crate::frame::at(fstart, (line as u64 + 1) * z80_per_line)
            };
            if let Some(mut cpu) = self.i8080.take() {
                cpu.run(&mut VicDual8080Bus { board: self }, target);
                self.i8080 = Some(cpu);
            } else {
                let mut z80 = self.z80;
                let mut bus = VicDualZ80Bus { board: self };
                crate::trace::run_z80(&mut z80, &mut bus, target);
                self.z80 = z80;
            }

            if is_carnival && !self.mcu_in_reset {
                // I8035 at 3.579545 MHz -> 238,636 machine cycles/sec -> 15 cycles/line.
                let mtarget = self.mcu.cycles() + 15;
                let mut mcu = std::mem::replace(&mut self.mcu, Mcs48Cpu::new(Mcs48Model::I8048));
                let mut mbus = CarnivalMcuBus { board: self };
                mcu.run(&mut mbus, mtarget);
                self.mcu = mcu;
            }

            if render_audio {
                if self.variant == SegaClassicVariant::CarnivalAy {
                    // AY-3-8912 at 1.193182 MHz: ~76 clocks/line -> 3 samples of 3x8 clocks.
                    for _ in 0..3 {
                        let mut sum = 0.0f32;
                        for _ in 0..3 {
                            self.ay.clock_many(8);
                            sum += self.ay.output();
                        }
                        let raw = sum / 3.0;
                        // AC-couple unipolar AY-3-8910 output to remove DC bias.
                        self.ay_dc += (raw - self.ay_dc) * 0.005;
                        let ac = raw - self.ay_dc;
                        self.ay_buf.push((ac * 12000.0).clamp(-32768.0, 32767.0) as i16);
                    }
                }
                let s_start = (line * out_samples) / 262;
                let s_end = ((line + 1) * out_samples) / 262;
                for _ in s_start..s_end {
                    let mut sample = self.sfx.step_sample(is_carnival);
                    if self.variant == SegaClassicVariant::CarnivalPit {
                        // PIT8253 clocked at 1.193182 MHz -> 27 clocks per 44.1 kHz sample.
                        sample += self.pit.step_sample(27) * 0.45;
                    }
                    self.sfx_buf.push((sample * 24000.0).clamp(-32768.0, 32767.0) as i16);
                }
            }
        }

        if render_video {
            self.render_frame();
        }
        if render_audio {
            self.mixer.begin_frame(out_samples);
            if self.variant == SegaClassicVariant::CarnivalAy {
                self.mixer.mix_resampled_mono(&self.ay_buf, 220);
            }
            self.mixer.mix_mono(&self.sfx_buf, 240);
            let _ = self.mixer.finish_frame(false);
        }
    }
    fn reset(&mut self) {
        self.z80 = crate::z80::power_on();
        self.mcu = Mcs48Cpu::new(Mcs48Model::I8048);
        self.ay = Ym2149::ay38910();
        self.i8080 = self.machine.i8080.then(I8080Cpu::new);
        self.ay_addr = 0;
        self.ay_dc = 0.0;
        self.pit = Pit8253::default();
        let is_carnival = matches!(
            self.variant,
            SegaClassicVariant::CarnivalAy | SegaClassicVariant::CarnivalPit
        );
        self.sfx = VicDualDiscreteSfx::for_board(is_carnival);
        self.vram.fill(0);
        self.ram.fill(0);
        self.char_ram.fill(0);
        self.palette_bank = self.machine.palette.1;
        self.music_data = 0;
        self.music_bus = 0;
        self.mcu_in_reset = false;
        self.coin_status = false;
        self.coin_timer_frames = 0;
        self.prev_coin = false;
        self.frame_tick = 0;
        self.tranq_prot = 0;
        self.safari_ram.fill(0);
        self.coin_clear_at = 0;
        self.samurai_prot = 0;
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
    }
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"VICD", 4, |io, v| {
            self.z80.state(io);
            self.mcu.state(io);
            self.ay.state(io);
            self.ay_addr.state(io);
            if v >= 4 {
                self.ay_dc.state(io);
            }
            self.pit.state(io);
            self.sfx.state(io);
            self.vram.state(io);
            self.ram.state(io);
            self.char_ram.state(io);
            self.palette_bank.state(io);
            self.music_data.state(io);
            self.music_bus.state(io);
            self.mcu_in_reset.state(io);
            self.coin_status.state(io);
            self.coin_timer_frames.state(io);
            self.prev_coin.state(io);
            self.frame_tick.state(io);
            self.tranq_prot.state(io);
            self.mixer.state(io);
            if v >= 2 {
                self.safari_ram.state(io);
                self.coin_clear_at.state(io);
                self.samurai_prot.state(io);
            }
            if v >= 3
                && let Some(cpu) = &mut self.i8080
            {
                cpu.state(io);
            }
        });
    }
    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}

// ============================================================================
// Driver 2: Sega Zaxxon / Congo Bongo (`sega/zaxxon.cpp`, `zaxxon_v.cpp`, `zaxxon_a.cpp`)
// ============================================================================

/// Zaxxon discrete sound board synthesizer driven by i8255 ports A/B/C (`zaxxon_a.cpp`).
#[derive(Clone, Debug)]
struct ZaxxonDiscreteAudio {
    state: [u8; 3],
    ship_phase: f64,
    laser_phase: f64,
    missile_phase: f64,
    shot_env: f64,
    shot_phase: f64,
    exp_s_env: f64,
    exp_m_env: f64,
    cannon_env: f64,
    alarm_env: f64,
    alarm_phase: f64,
    lfsr: u32,
}

impl Default for ZaxxonDiscreteAudio {
    fn default() -> Self {
        Self {
            state: [0xFF; 3],
            ship_phase: 0.0,
            laser_phase: 0.0,
            missile_phase: 0.0,
            shot_env: 0.0,
            shot_phase: 0.0,
            exp_s_env: 0.0,
            exp_m_env: 0.0,
            cannon_env: 0.0,
            alarm_env: 0.0,
            alarm_phase: 0.0,
            lfsr: 0x1_3579,
        }
    }
}

impl ZaxxonDiscreteAudio {
    fn write_port(&mut self, port: u8, data: u8) {
        let p = usize::from(port.min(2));
        let gone_low = (self.state[p] ^ data) & !data;
        self.state[p] = data;
        match p {
            0 => {
                if (gone_low & 0x20) != 0 {
                    self.cannon_env = 1.0;
                }
            }
            1 => {
                if (gone_low & 0x10) != 0 {
                    self.exp_s_env = 1.0;
                }
                if (gone_low & 0x20) != 0 {
                    self.exp_m_env = 1.0;
                }
                if (gone_low & 0x80) != 0 {
                    self.cannon_env = 1.0;
                }
            }
            2 => {
                if (gone_low & 0x01) != 0 {
                    self.shot_env = 1.0;
                }
                if (gone_low & 0x0C) != 0 {
                    self.alarm_env = 1.0;
                }
            }
            _ => {}
        }
    }

    fn step_sample(&mut self) -> i16 {
        let bit = ((self.lfsr >> 16) ^ (self.lfsr >> 13)) & 1;
        self.lfsr = ((self.lfsr << 1) | bit) & 0x1_FFFF;
        let noise = if (self.lfsr & 1) != 0 { 1.0 } else { -1.0 };

        let mut out = 0.0f64;
        // Player ship continuous engine (port A bits 2 & 3 active low, volume bits 0..1)
        let vol = 0.5 + 0.157 * f64::from(self.state[0] & 3);
        if (self.state[0] & 0x0C) != 0x0C {
            let f = if (self.state[0] & 0x04) == 0 { 135.0 } else { 195.0 };
            self.ship_phase = (self.ship_phase + f * AUDIO_DT) % 1.0;
            let hum = (if self.ship_phase < 0.5 { 1.0 } else { -1.0 }) * 0.5 + noise * 0.5;
            out += hum * 0.18 * vol;
        }
        // Homing missile / laser / battleship continuous loops
        if (self.state[0] & 0x10) == 0 {
            self.missile_phase = (self.missile_phase + 520.0 * AUDIO_DT) % 1.0;
            out += (if self.missile_phase < 0.5 { 1.0 } else { -1.0 }) * 0.18;
        }
        if (self.state[0] & 0x40) == 0 {
            self.laser_phase = (self.laser_phase + 1320.0 * AUDIO_DT) % 1.0;
            out += (if self.laser_phase < 0.5 { 1.0 } else { -1.0 }) * 0.22;
        }
        if (self.state[0] & 0x80) == 0 {
            self.ship_phase = (self.ship_phase + 85.0 * AUDIO_DT) % 1.0;
            out += (if self.ship_phase < 0.5 { 1.0 } else { -1.0 }) * 0.20;
        }
        // One-shot triggers
        if self.shot_env > 0.002 {
            let f = 450.0 + 1600.0 * self.shot_env;
            self.shot_phase = (self.shot_phase + f * AUDIO_DT) % 1.0;
            out += (if self.shot_phase < 0.5 { 1.0 } else { -1.0 }) * self.shot_env * 0.30;
            self.shot_env *= (-AUDIO_DT / 0.075).exp();
        }
        if self.exp_s_env > 0.002 {
            out += noise * self.exp_s_env * 0.32;
            self.exp_s_env *= (-AUDIO_DT / 0.16).exp();
        }
        if self.exp_m_env > 0.002 {
            out += noise * self.exp_m_env * 0.38;
            self.exp_m_env *= (-AUDIO_DT / 0.34).exp();
        }
        if self.cannon_env > 0.002 {
            out += noise * self.cannon_env * 0.28;
            self.cannon_env *= (-AUDIO_DT / 0.12).exp();
        }
        if self.alarm_env > 0.002 {
            self.alarm_phase = (self.alarm_phase + 880.0 * AUDIO_DT) % 1.0;
            out += (if self.alarm_phase < 0.5 { 1.0 } else { -1.0 }) * self.alarm_env * 0.25;
            self.alarm_env *= (-AUDIO_DT / 0.20).exp();
        }
        (out * 24000.0).clamp(-32768.0, 32767.0) as i16
    }
}

impl Stateful for ZaxxonDiscreteAudio {
    fn state(&mut self, io: &mut StateIo) {
        self.state.state(io);
        self.ship_phase.state(io);
        self.laser_phase.state(io);
        self.missile_phase.state(io);
        self.shot_env.state(io);
        self.shot_phase.state(io);
        self.exp_s_env.state(io);
        self.exp_m_env.state(io);
        self.cannon_env.state(io);
        self.alarm_env.state(io);
        self.alarm_phase.state(io);
        self.lfsr.state(io);
    }
}

/// Sega 315-50xx Z80 program ROM decryption (`segacrpt_device.cpp`, BSD-3-Clause).
fn sega_decode_rom(data: &mut [u8], size: usize, convtable: &[[u8; 4]; 32]) -> Vec<u8> {
    let n = size.min(data.len());
    let mut opcodes = vec![0u8; n];
    for a in 0..n {
        let src = data[a];
        let row = (a & 1) | (((a >> 4) & 1) << 1) | (((a >> 8) & 1) << 2) | (((a >> 12) & 1) << 3);
        let mut col = usize::from(((src >> 3) & 1) | (((src >> 5) & 1) << 1));
        let mut xorval = 0u8;
        if (src & 0x80) != 0 {
            col = 3 - col;
            xorval = 0xA8;
        }
        opcodes[a] = (src & !0xA8) | (convtable[2 * row][col] ^ xorval);
        data[a] = (src & !0xA8) | (convtable[2 * row + 1][col] ^ xorval);
    }
    opcodes
}

/// Sega 315-5013 decryption table (`szaxxon`, `ixion`).
const SEGA_315_5013: [[u8; 4]; 32] = [
    [0x88, 0xA8, 0x80, 0xA0],
    [0x28, 0x20, 0xA8, 0xA0],
    [0x08, 0x28, 0x88, 0xA8],
    [0x88, 0x80, 0x08, 0x00],
    [0xA8, 0x28, 0xA0, 0x20],
    [0x20, 0xA0, 0x00, 0x80],
    [0x88, 0xA8, 0x80, 0xA0],
    [0x28, 0x20, 0xA8, 0xA0],
    [0x08, 0x28, 0x88, 0xA8],
    [0x88, 0x80, 0x08, 0x00],
    [0x88, 0xA8, 0x80, 0xA0],
    [0x28, 0x20, 0xA8, 0xA0],
    [0xA8, 0x28, 0xA0, 0x20],
    [0x20, 0xA0, 0x00, 0x80],
    [0x08, 0x28, 0x88, 0xA8],
    [0x88, 0x80, 0x08, 0x00],
    [0x08, 0x28, 0x88, 0xA8],
    [0x88, 0x80, 0x08, 0x00],
    [0x88, 0xA8, 0x80, 0xA0],
    [0x28, 0x20, 0xA8, 0xA0],
    [0x88, 0xA8, 0x80, 0xA0],
    [0x28, 0x20, 0xA8, 0xA0],
    [0xA8, 0x28, 0xA0, 0x20],
    [0x20, 0xA0, 0x00, 0x80],
    [0xA8, 0x28, 0xA0, 0x20],
    [0x20, 0xA0, 0x00, 0x80],
    [0xA8, 0x28, 0xA0, 0x20],
    [0x20, 0xA0, 0x00, 0x80],
    [0x08, 0x28, 0x88, 0xA8],
    [0x88, 0x80, 0x08, 0x00],
    [0x88, 0xA8, 0x80, 0xA0],
    [0x28, 0x20, 0xA8, 0xA0],
];

/// Sega 315-5061 decryption table (`futspy`).
const SEGA_315_5061: [[u8; 4]; 32] = [
    [0x28, 0x08, 0x20, 0x00],
    [0x28, 0x08, 0x20, 0x00],
    [0x80, 0x00, 0xA0, 0x20],
    [0x08, 0x88, 0x00, 0x80],
    [0x80, 0x00, 0xA0, 0x20],
    [0x08, 0x88, 0x00, 0x80],
    [0xA0, 0x80, 0x20, 0x00],
    [0x20, 0x28, 0xA0, 0xA8],
    [0x28, 0x08, 0x20, 0x00],
    [0x88, 0x80, 0xA8, 0xA0],
    [0x80, 0x00, 0xA0, 0x20],
    [0x08, 0x88, 0x00, 0x80],
    [0x80, 0x00, 0xA0, 0x20],
    [0x20, 0x28, 0xA0, 0xA8],
    [0x20, 0x28, 0xA0, 0xA8],
    [0x08, 0x88, 0x00, 0x80],
    [0x88, 0x80, 0xA8, 0xA0],
    [0x28, 0x08, 0x20, 0x00],
    [0x80, 0x00, 0xA0, 0x20],
    [0xA0, 0x80, 0x20, 0x00],
    [0x20, 0x28, 0xA0, 0xA8],
    [0x08, 0x88, 0x00, 0x80],
    [0x80, 0x00, 0xA0, 0x20],
    [0x20, 0x28, 0xA0, 0xA8],
    [0x88, 0x80, 0xA8, 0xA0],
    [0x88, 0x80, 0xA8, 0xA0],
    [0x80, 0x00, 0xA0, 0x20],
    [0x08, 0x88, 0x00, 0x80],
    [0x80, 0x00, 0xA0, 0x20],
    [0x28, 0x08, 0x20, 0x00],
    [0x20, 0x28, 0xA0, 0xA8],
    [0xA0, 0x80, 0x20, 0x00],
];

/// Sega 315-5098 decryption table (`razmataz`).
const SEGA_315_5098: [[u8; 4]; 32] = [
    [0x08, 0x88, 0x00, 0x80],
    [0xA0, 0x20, 0x80, 0x00],
    [0xA8, 0xA0, 0x28, 0x20],
    [0x88, 0xA8, 0x80, 0xA0],
    [0x88, 0x80, 0x08, 0x00],
    [0x28, 0x08, 0xA8, 0x88],
    [0x88, 0xA8, 0x80, 0xA0],
    [0x28, 0x08, 0xA8, 0x88],
    [0x88, 0xA8, 0x80, 0xA0],
    [0xA0, 0x20, 0x80, 0x00],
    [0xA8, 0xA0, 0x28, 0x20],
    [0xA8, 0xA0, 0x28, 0x20],
    [0x88, 0x80, 0x08, 0x00],
    [0x88, 0xA8, 0x80, 0xA0],
    [0x88, 0xA8, 0x80, 0xA0],
    [0x88, 0xA8, 0x80, 0xA0],
    [0xA0, 0x20, 0x80, 0x00],
    [0xA0, 0x20, 0x80, 0x00],
    [0x08, 0x88, 0x00, 0x80],
    [0x28, 0x08, 0xA8, 0x88],
    [0x88, 0xA8, 0x80, 0xA0],
    [0x88, 0x80, 0x08, 0x00],
    [0x88, 0xA8, 0x80, 0xA0],
    [0x28, 0x08, 0xA8, 0x88],
    [0x88, 0xA8, 0x80, 0xA0],
    [0x88, 0xA8, 0x80, 0xA0],
    [0x88, 0xA8, 0x80, 0xA0],
    [0x88, 0xA8, 0x80, 0xA0],
    [0x88, 0x80, 0x08, 0x00],
    [0x88, 0x80, 0x08, 0x00],
    [0x08, 0x88, 0x00, 0x80],
    [0x28, 0x08, 0xA8, 0x88],
];

/// Zaxxon Japan / Jackson decryption (`zaxxon.cpp` `init_zaxxonj`, BSD-3-Clause).
fn decode_zaxxonj(data: &mut [u8]) -> Vec<u8> {
    const DATA_XOR: [[u8; 8]; 2] = [
        [0x0A, 0x0A, 0x22, 0x22, 0xAA, 0xAA, 0x82, 0x82],
        [0xA0, 0xAA, 0x28, 0x22, 0xA0, 0xAA, 0x28, 0x22],
    ];
    const OPCODE_XOR: [[u8; 8]; 8] = [
        [0x8A, 0x8A, 0x02, 0x02, 0x8A, 0x8A, 0x02, 0x02],
        [0x80, 0x80, 0x08, 0x08, 0xA8, 0xA8, 0x20, 0x20],
        [0x8A, 0x8A, 0x02, 0x02, 0x8A, 0x8A, 0x02, 0x02],
        [0x02, 0x08, 0x2A, 0x20, 0x20, 0x2A, 0x08, 0x02],
        [0x88, 0x0A, 0x88, 0x0A, 0xAA, 0x28, 0xAA, 0x28],
        [0x80, 0x80, 0x08, 0x08, 0xA8, 0xA8, 0x20, 0x20],
        [0x88, 0x0A, 0x88, 0x0A, 0xAA, 0x28, 0xAA, 0x28],
        [0x02, 0x08, 0x2A, 0x20, 0x20, 0x2A, 0x08, 0x02],
    ];
    let n = 0x6000usize.min(data.len());
    let mut opcodes = vec![0u8; n];
    for a in 0..n {
        let src = data[a];
        let v = if (src & 0x80) != 0 { !src } else { src };
        let j = usize::from((((v >> 5) & 1) << 2) | (((v >> 3) & 1) << 1) | ((v >> 1) & 1));
        data[a] = src ^ DATA_XOR[a & 1][j];
        let ii = (((a >> 8) & 1) << 2) | (((a >> 4) & 1) << 1) | (a & 1);
        opcodes[a] = src ^ OPCODE_XOR[ii][j];
    }
    opcodes
}

fn zaxxon_find_minimum_y(value: u8, flip: bool) -> i32 {
    let flipmask = if flip { 0xFFi32 } else { 0x00 };
    let flipconst = if flip { 0xEFi32 } else { 0xF1 };
    let v = i32::from(value);
    let mut y = 0i32;
    while y < 256 {
        let sum = (v + flipconst + 1) + (y ^ flipmask);
        if (sum & 0xE0) == 0xE0 {
            break;
        }
        y += 16;
    }
    loop {
        let sum = (v + flipconst + 1) + ((y - 1) ^ flipmask);
        if (sum & 0xE0) != 0xE0 {
            break;
        }
        y -= 1;
    }
    (y + 1) & 0xFF
}

fn zaxxon_find_minimum_x(value: u8, flip: bool) -> i32 {
    let flipmask = if flip { 0xFFi32 } else { 0x00 };
    let mut x = (i32::from(value) + 0xEF + 1) ^ flipmask;
    if flip {
        x -= 31;
    }
    x & 0xFF
}

/// Sega Universal Sound Board (`segausb.cpp`): I8035 @ 8 MHz + 1 KiB work RAM + 3x 8253 PITs
/// used by `razmataz` and `ixion`.
struct SegaUsbSound {
    cpu: Mcs48Cpu,
    rom: Vec<u8>,
    work_ram: [u8; 0x400],
    pits: [Pit8253; 3],
    in_latch: u8,
    out_latch: u8,
    p2: u8,
    t1_clock: bool,
    t1_accum: u32,
    pit_clk_accum: f64,
    lfsr: u32,
    noise_accum: [f64; 3],
    noise_out: [f32; 3],
    lp1: f32,
    lp2: f32,
}

impl SegaUsbSound {
    fn new(rom: Vec<u8>) -> Self {
        let mut s = Self {
            cpu: Mcs48Cpu::new(Mcs48Model::I8048),
            rom,
            work_ram: [0; 0x400],
            pits: [Pit8253::default(), Pit8253::default(), Pit8253::default()],
            in_latch: 0,
            out_latch: 0xFF,
            p2: 0,
            t1_clock: false,
            t1_accum: 0,
            pit_clk_accum: 0.0,
            lfsr: 0x1_3579,
            noise_accum: [0.0; 3],
            noise_out: [1.0; 3],
            lp1: 0.0,
            lp2: 0.0,
        };
        s.reset();
        s
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.work_ram.fill(0);
        self.pits = [Pit8253::default(), Pit8253::default(), Pit8253::default()];
        self.in_latch = 0;
        self.out_latch = 0xFF;
        self.p2 = 0;
        self.t1_clock = false;
        self.t1_accum = 0;
        self.pit_clk_accum = 0.0;
        self.lfsr = 0x1_3579;
        self.noise_accum = [0.0; 3];
        self.noise_out = [1.0; 3];
        self.lp1 = 0.0;
        self.lp2 = 0.0;
    }

    fn write_command(&mut self, value: u8) {
        self.in_latch = value;
    }

    fn read_status(&self) -> u8 {
        // Bit 7 = input latch ready (cleared while Z80 command awaits P2.6 ack);
        // Bit 0 = I8035 P1.7 (used by razmataz to request music stream packets / signal queue full).
        let ready = if (self.in_latch & 0x7F) == 0 { 0x80 } else { 0x00 };
        ready | ((self.out_latch >> 7) & 1)
    }

    fn step_cpu(&mut self, cycles: u64) {
        if self.rom.is_empty() || cycles == 0 {
            return;
        }
        let target = self.cpu.cycles() + cycles;
        while self.cpu.cycles() < target {
            let before = self.cpu.cycles();
            let step_end = (before + 32).min(target);
            let mut cpu = core::mem::replace(&mut self.cpu, Mcs48Cpu::new(Mcs48Model::I8048));
            let mut bus = SegaUsbBus { usb: self };
            cpu.run(&mut bus, step_end);
            self.cpu = cpu;
            let elapsed = self.cpu.cycles().saturating_sub(before) as u32;
            if (self.p2 & 0x80) != 0 {
                self.t1_clock = false;
                self.t1_accum = 0;
            } else {
                // 8 MHz / 256 / 64 = 488.28 Hz -> 1092 I8035 machine cycles per T1 tick.
                self.t1_accum += elapsed;
                if self.t1_accum >= 1092 {
                    self.t1_accum -= 1092;
                    self.t1_clock = true;
                }
            }
        }
    }

    fn step_sample(&mut self) -> i16 {
        if self.rom.is_empty() {
            return 0;
        }
        // PIT master clock = 2.000 MHz -> ~45.351 clocks per 44.1 kHz sample.
        self.pit_clk_accum += 2_000_000.0 * AUDIO_DT;
        let clocks = self.pit_clk_accum as u32;
        self.pit_clk_accum -= f64::from(clocks);

        let mut mix = 0.0f32;
        for g in 0..3usize {
            let base = g * 8;
            // Channels 0 & 1: 16-bit square-wave oscillators (mode 3 toggles every period/2 clocks).
            for ch in 0..2usize {
                let period = u32::from(self.pits[g].reload[ch]);
                let half = period / 2;
                if half >= 4 {
                    let mut c = u32::from(self.pits[g].count[ch]);
                    if clocks >= c {
                        let rem = clocks - c;
                        let toggles = 1 + rem / half;
                        if (toggles & 1) != 0 {
                            self.pits[g].out_high[ch] = !self.pits[g].out_high[ch];
                        }
                        c = half - (rem % half);
                    } else {
                        c -= clocks;
                    }
                    self.pits[g].count[ch] = c as u16;
                }
                let gate = self.work_ram[base + 4 + ch];
                if gate != 0 && half >= 4 {
                    let level = f32::from((gate & 0x0F).max(6)) / 15.0;
                    mix += if self.pits[g].out_high[ch] { level } else { -level };
                }
            }
            // Channel 2: 8-bit timer clocking a filtered noise/pulse channel.
            let gate2 = self.work_ram[base + 6] | self.work_ram[base + 7];
            if gate2 != 0 {
                let div = f64::from(self.pits[g].reload[2].max(1));
                let noise_hz = (2_000_000.0 / (div * 64.0)).clamp(60.0, 20_000.0);
                self.noise_accum[g] += noise_hz * AUDIO_DT;
                while self.noise_accum[g] >= 1.0 {
                    self.noise_accum[g] -= 1.0;
                    let bit = ((self.lfsr >> 16) ^ (self.lfsr >> 13)) & 1;
                    self.lfsr = ((self.lfsr << 1) | bit) & 0x1_FFFF;
                    self.noise_out[g] = if (self.lfsr & 1) != 0 { 1.0 } else { -1.0 };
                }
                let level = f32::from((gate2 & 0x0F).max(6)) / 15.0;
                mix += self.noise_out[g] * level * 0.65;
            }
        }
        // Analog low-pass output stage (~2.5 kHz) matching the Sega USB op-amp filter.
        const ALPHA: f32 = 0.28;
        self.lp1 += (mix - self.lp1) * ALPHA;
        self.lp2 = self.lp1;
        (self.lp1 * 6_400.0).clamp(-32_768.0, 32_767.0) as i16
    }
}

impl Stateful for SegaUsbSound {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.work_ram.state(io);
        for p in &mut self.pits {
            p.state(io);
        }
        self.in_latch.state(io);
        self.out_latch.state(io);
        self.p2.state(io);
        self.t1_clock.state(io);
        self.t1_accum.state(io);
        self.pit_clk_accum.state(io);
        self.lfsr.state(io);
        self.noise_accum.state(io);
        self.noise_out.state(io);
        self.lp1.state(io);
        self.lp2.state(io);
    }
}

struct SegaUsbBus<'a> {
    usb: &'a mut SegaUsbSound,
}

impl Mcs48Bus for SegaUsbBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.usb.rom.get(usize::from(address & 0xFFF)).copied().unwrap_or(0)
    }

    fn read_external(&mut self, address: u8, _at: u64) -> u8 {
        let full = (usize::from(self.usb.p2 & 0x03) << 8) | usize::from(address);
        self.usb.work_ram[full]
    }

    fn write_external(&mut self, address: u8, value: u8, _at: u64) {
        let page = self.usb.p2 & 0x03;
        let full = (usize::from(page) << 8) | usize::from(address);
        self.usb.work_ram[full] = value;
        if page == 0 && address < 0x18 {
            let group = usize::from(address >> 3);
            let reg = address & 7;
            if reg < 4 {
                self.usb.pits[group].write(reg, value);
            }
        }
    }

    fn input(&mut self, port: u8, _latch: u8, _at: u64) -> u8 {
        match port {
            1 => self.usb.in_latch,
            2 => self.usb.p2,
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u8, value: u8, _at: u64) {
        match port {
            1 => self.usb.out_latch = value,
            2 => {
                let prev = self.usb.p2;
                self.usb.p2 = value;
                if (value & 0x80) != 0 {
                    self.usb.t1_clock = false;
                    self.usb.t1_accum = 0;
                }
                if (prev & 0x40) != 0 && (value & 0x40) == 0 {
                    self.usb.in_latch = 0;
                }
            }
            _ => {}
        }
    }

    fn t0(&mut self, _at: u64) -> bool {
        (self.usb.in_latch & 0x80) != 0
    }

    fn t1(&mut self, _at: u64) -> bool {
        self.usb.t1_clock
    }
}

struct ZaxxonBoard {
    desc: &'static RomSetDesc,
    variant: SegaClassicVariant,
    z80: Z80Cpu,
    sub_z80: Z80Cpu,
    sn1: Sn76489,
    sn2: Sn76489,
    ppi: Ppi8255,
    sfx: ZaxxonDiscreteAudio,
    usb: SegaUsbSound,
    main_rom: Vec<u8>,
    main_opcodes: Vec<u8>,
    sound_rom: Vec<u8>,
    gfx_tx: Vec<u8>,
    gfx_bg: Vec<u8>,
    gfx_spr: Vec<u8>,
    tilemap_dat: Vec<u8>,
    color_codes: Vec<u8>,
    palette: Palette,
    palette_mask: usize,
    ram: Vec<u8>,
    sub_ram: Vec<u8>,
    vram: Vec<u8>,
    color_ram: Vec<u8>,
    sprite_ram: Vec<u8>,
    mainlatch0: u8,
    mainlatch1: u8,
    bg_position: u16,
    bg_enable: bool,
    bg_color: u8,
    fg_color: u8,
    flip_screen: bool,
    congo_fg_bank: u8,
    congo_color_bank: u8,
    int_enable: bool,
    irq_pending: bool,
    sub_irq_pending: bool,
    sub_irq_next: u64,
    usb_in_latch: u8,
    razmataz_counter: u16,
    /// Congo Bongo's sprite DMA registers (`congo_sprite_custom_w`).
    congo_custom: [u8; 4],
    /// Cycles the sprite DMA holds the CPU for.
    congo_stall: u64,
    /// Congo Bongo's sound latch, read by the sound CPU's 8255 port A.
    sound_latch: u8,
    coin_status: [bool; 3],
    prev_coin: [bool; 3],
    sw00: u8,
    sw01: u8,
    sw04: u8,
    sw0c: u8,
    sw100_base: u8,
    dsw02: u8,
    dsw03: u8,
    config: DriverConfig,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_buf: Vec<i16>,
}

impl ZaxxonBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = variant_for(rom_set.desc.shortname);
        let mut main_rom = load_unpacked_region(rom_set, "maincpu", 0x8000);
        let main_opcodes = match rom_set.desc.shortname {
            "zaxxonj" | "zaxxonb" => decode_zaxxonj(&mut main_rom),
            "szaxxon" | "ixion" => sega_decode_rom(&mut main_rom, 0x6000, &SEGA_315_5013),
            "futspy" => sega_decode_rom(&mut main_rom, 0x6000, &SEGA_315_5061),
            "razmataz" => sega_decode_rom(&mut main_rom, 0x6000, &SEGA_315_5098),
            _ => Vec::new(),
        };
        let sound_rom = if rom_set.region("audiocpu").is_some() {
            load_unpacked_region(rom_set, "audiocpu", 0x2000)
        } else {
            load_unpacked_region(rom_set, "soundcpu", 0x2000)
        };
        let usb_rom = if rom_set.region("usbcpu").is_some() {
            load_unpacked_region(rom_set, "usbcpu", 0x1000)
        } else {
            Vec::new()
        };
        let gfx_tx = load_unpacked_region(rom_set, "gfx_tx", 0x1000);
        let gfx_bg = load_unpacked_region(rom_set, "gfx_bg", 0x6000);
        let gfx_spr = load_unpacked_region(rom_set, "gfx_spr", 0x6000);
        let tilemap_dat = load_unpacked_region(rom_set, "tilemap_dat", 0x4000);
        let proms = rom_set.region("proms").unwrap_or(&[]);

        let pal_entries =
            if variant == SegaClassicVariant::Congo && proms.len() >= 512 { 512 } else { 256 };
        let mut palette = Palette::new(pal_entries);
        for i in 0..pal_entries {
            let rgba = sega_rgb332(proms.get(i).copied().unwrap_or(0));
            palette.set_rgb(i, rgba[0], rgba[1], rgba[2]);
        }
        let color_codes =
            if proms.len() >= 0x200 { proms[0x100..0x200].to_vec() } else { vec![0; 256] };

        let mut board = Self {
            desc: rom_set.desc,
            variant,
            z80: crate::z80::power_on(),
            sub_z80: crate::z80::power_on(),
            sn1: Sn76489::new(PsgKind::Ti),
            sn2: Sn76489::new(PsgKind::Ti),
            ppi: Ppi8255::default(),
            sfx: ZaxxonDiscreteAudio::default(),
            usb: SegaUsbSound::new(usb_rom),
            main_rom,
            main_opcodes,
            sound_rom,
            gfx_tx,
            gfx_bg,
            gfx_spr,
            tilemap_dat,
            color_codes,
            palette,
            palette_mask: pal_entries - 1,
            ram: vec![0u8; 0x1000],
            sub_ram: vec![0u8; 0x800],
            vram: vec![0u8; 0x400],
            color_ram: vec![0u8; 0x400],
            sprite_ram: vec![0u8; 0x100],
            congo_custom: [0; 4],
            congo_stall: 0,
            sound_latch: 0,
            mainlatch0: 0x07,
            mainlatch1: 0,
            bg_position: 0,
            bg_enable: false,
            bg_color: 0,
            fg_color: 0,
            flip_screen: false,
            congo_fg_bank: 0,
            congo_color_bank: 0,
            int_enable: false,
            irq_pending: false,
            sub_irq_pending: false,
            sub_irq_next: 16_384,
            usb_in_latch: 0,
            razmataz_counter: 0,
            coin_status: [false; 3],
            prev_coin: [false; 3],
            sw00: 0,
            sw01: 0,
            sw04: 0,
            sw0c: 0,
            sw100_base: 0,
            dsw02: 0x73,
            dsw03: 0x33,
            config: *config,
            fb: Framebuffer::new(256, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_buf: Vec::with_capacity(1024),
        };
        board.apply_config(config);
        board.reset();
        Ok(board)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let coins = [
            p1.has(ArcadePad::COIN),
            p2.has(ArcadePad::COIN),
            input.service_active || p1.has(ArcadePad::SERVICE),
        ];
        for i in 0..3 {
            if coins[i] && !self.prev_coin[i] && ((self.mainlatch0 >> i) & 1) != 0 {
                self.coin_status[i] = true;
            }
            self.prev_coin[i] = coins[i];
        }

        if self.desc.shortname == "razmataz" {
            self.sw00 = 0x01;
            self.sw01 = 0xFF;
            let mut s04 = 0u8;
            if p1.has(ArcadePad::BTN1) {
                s04 |= 0x01;
            }
            if p1.has(ArcadePad::START) {
                s04 |= 0x20;
            }
            let mut s0c = 0u8;
            if p2.has(ArcadePad::BTN1) {
                s0c |= 0x01;
            }
            if p2.has(ArcadePad::START) {
                s0c |= 0x20;
            }
            self.sw04 = s04;
            self.sw0c = s0c;
            self.sw100_base = 0;
            return;
        }

        let mut sw0 = if self.desc.shortname == "ixion" { 0x01 } else { 0u8 };
        if self.desc.shortname != "ixion" {
            if p1.has(ArcadePad::RIGHT) {
                sw0 |= 0x01;
            }
            if p1.has(ArcadePad::LEFT) {
                sw0 |= 0x02;
            }
            // Zaxxon has down at bit 2 and up at bit 3, Congo Bongo the other way (`zaxxon.cpp`).
            let (down, up) =
                if self.variant == SegaClassicVariant::Congo { (0x08, 0x04) } else { (0x04, 0x08) };
            if p1.has(ArcadePad::DOWN) {
                sw0 |= down;
            }
            if p1.has(ArcadePad::UP) {
                sw0 |= up;
            }
            if p1.has(ArcadePad::BTN1) {
                sw0 |= 0x10;
            }
        }
        let mut sw1 = 0u8;
        if p2.has(ArcadePad::RIGHT) {
            sw1 |= 0x01;
        }
        if p2.has(ArcadePad::LEFT) {
            sw1 |= 0x02;
        }
        if p2.has(ArcadePad::UP) {
            sw1 |= 0x04;
        }
        if p2.has(ArcadePad::DOWN) {
            sw1 |= 0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            sw1 |= 0x10;
        }
        let mut s100 = 0u8;
        if p1.has(ArcadePad::START) {
            s100 |= 0x04;
        }
        if p2.has(ArcadePad::START) {
            s100 |= 0x08;
        }
        self.sw00 = sw0;
        self.sw01 = sw1;
        self.sw04 = 0;
        self.sw0c = 0;
        self.sw100_base = s100;
    }

    fn draw_sprites(&mut self, prio: u8) {
        let spr_plane = self.gfx_spr.len() / 3;
        let num_spr = (spr_plane / 128).max(1);
        if spr_plane == 0 {
            return;
        }
        let flip = self.flip_screen;
        let flipmask = if flip { 0xFFu8 } else { 0x00 };
        let (fx_off, fx_bit, fy_off, fy_bit) = match self.desc.shortname {
            "futspy" => (1usize, 0x80u8, 1usize, 0x80u8),
            "congo" | "congoa" | "tiptop" => (2usize, 0x80u8, 1usize, 0x80u8),
            _ => (1usize, 0x40u8, 1usize, 0x80u8),
        };
        let color_bank_off = usize::from(self.congo_color_bank) * 32;
        for offs in (0..0x80usize).step_by(4).rev() {
            let raw_y = self.sprite_ram[offs];
            let raw_code = self.sprite_ram[offs + 1];
            let raw_col = self.sprite_ram[offs + 2];
            let raw_x = self.sprite_ram[offs + 3];
            let code = usize::from(raw_code) % num_spr;
            let flipx = ((self.sprite_ram[offs + fx_off] ^ flipmask) & fx_bit) != 0;
            let flipy = ((self.sprite_ram[offs + fy_off] ^ flipmask) & fy_bit) != 0;
            let color = usize::from(raw_col & 0x1F) + color_bank_off;
            let sy_base = zaxxon_find_minimum_y(raw_y, flip);
            let sx_base = zaxxon_find_minimum_x(raw_x, flip);
            for py in 0..32usize {
                let row = if flipy { 31 - py } else { py };
                let dy = ((sy_base + py as i32) & 0xFF) - 16;
                if !(0..224).contains(&dy) {
                    continue;
                }
                let row_blk = (row / 8) * 32 + (row % 8);
                for px in 0..32usize {
                    let col_x = if flipx { 31 - px } else { px };
                    let byte_off = code * 128 + row_blk + (col_x / 8) * 8;
                    let bit = 7 - (col_x & 7);
                    let p0 = self.gfx_spr.get(byte_off).copied().unwrap_or(0);
                    let p1 = self.gfx_spr.get(spr_plane + byte_off).copied().unwrap_or(0);
                    let p2 = self.gfx_spr.get(2 * spr_plane + byte_off).copied().unwrap_or(0);
                    let pix =
                        ((p0 >> bit) & 1) | (((p1 >> bit) & 1) << 1) | (((p2 >> bit) & 1) << 2);
                    if pix == 0 {
                        continue;
                    }
                    let dx = (sx_base + px as i32) & 0xFF;
                    let pen = (color * 8 + usize::from(pix)) & self.palette_mask;
                    self.fb.put_pixel_prio(dx, dy, self.palette.get(pen), prio);
                }
            }
        }
    }

    fn draw_fg(&mut self, prio: u8) {
        let tx_plane = self.gfx_tx.len() / 2;
        let num_tx = (tx_plane / 8).max(1);
        let flip = self.flip_screen;
        let pal_base = usize::from(self.fg_color) + usize::from(self.congo_color_bank) * 256;
        let fg_bank = usize::from(self.congo_fg_bank) << 8;
        let is_razmataz = self.desc.shortname == "razmataz";
        for ty in 2..30usize {
            let map_ty = if flip { 31 - ty } else { ty };
            for tx in 0..32usize {
                let map_tx = if flip { 31 - tx } else { tx };
                let idx = map_ty * 32 + map_tx;
                let raw_code = usize::from(self.vram[idx]);
                let code = (raw_code + fg_bank) % num_tx;
                let color = if self.variant == SegaClassicVariant::Congo {
                    usize::from(self.color_ram[idx] & 0x1F) * 2
                } else if is_razmataz {
                    usize::from(self.color_codes[raw_code & 0xFF] & 0x0F) * 2
                } else {
                    usize::from(self.color_codes[(map_tx + 32 * (map_ty / 4)) & 0xFF] & 0x0F) * 2
                };
                for py in 0..8usize {
                    let src_py = if flip { 7 - py } else { py };
                    let p0 = self.gfx_tx.get(code * 8 + src_py).copied().unwrap_or(0);
                    let p1 = self.gfx_tx.get(tx_plane + code * 8 + src_py).copied().unwrap_or(0);
                    if (p0 | p1) == 0 {
                        continue;
                    }
                    let dy = ((ty - 2) * 8 + py) as i32;
                    for px in 0..8usize {
                        let src_px = if flip { 7 - px } else { px };
                        let bit = 7 - src_px;
                        let pix = ((p0 >> bit) & 1) | (((p1 >> bit) & 1) << 1);
                        if pix == 0 {
                            continue;
                        }
                        let pen = (pal_base + color * 4 + usize::from(pix)) & self.palette_mask;
                        self.fb.put_pixel_prio(
                            (tx * 8 + px) as i32,
                            dy,
                            self.palette.get(pen),
                            prio,
                        );
                    }
                }
            }
        }
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 255]);
        let half_map = self.tilemap_dat.len() / 2;
        let bg_plane = self.gfx_bg.len() / 3;
        let bg_tiles = (bg_plane / 8).max(1);
        let skew = self.variant != SegaClassicVariant::Razmataz;

        // 1. Isometric background tilemap (`zaxxon_v.cpp` `draw_background`).
        if self.bg_enable && half_map > 0 && bg_plane > 0 {
            let map_mask = half_map - 1;
            let colorbase = usize::from(self.bg_color) + usize::from(self.congo_color_bank) * 256;
            let flipmask = if self.flip_screen { 0xFFusize } else { 0x00 };
            let flipoffs = 0x3Fusize;
            let bg_scroll = ((usize::from(self.bg_position) << 1) ^ 0xFFF) + 1;
            for fy in 0..224usize {
                let y = fy + 16;
                let vf = y ^ flipmask;
                let srcy = vf.wrapping_add(bg_scroll) & 0xFFF;
                let ty = srcy >> 3;
                let py = srcy & 7;
                let x_skew = if skew { (((vf >> 1) ^ 0xFF) + 1).wrapping_add(flipoffs) } else { 0 };
                for x in 0..256usize {
                    let srcx = (x ^ flipmask).wrapping_add(x_skew) & 0xFF;
                    let tx = srcx >> 3;
                    let px = srcx & 7;
                    let idx = (ty * 32 + tx) & map_mask;
                    let b_lo = self.tilemap_dat[idx];
                    let b_hi = self.tilemap_dat[half_map + idx];
                    let code = (usize::from(b_lo) + 256 * usize::from(b_hi & 3)) % bg_tiles;
                    let col = usize::from(b_hi >> 4);
                    let p0 = self.gfx_bg[code * 8 + py];
                    let p1 = self.gfx_bg[bg_plane + code * 8 + py];
                    let p2 = self.gfx_bg[2 * bg_plane + code * 8 + py];
                    let bit = 7 - px;
                    let pix =
                        ((p0 >> bit) & 1) | (((p1 >> bit) & 1) << 1) | (((p2 >> bit) & 1) << 2);
                    let pen = (colorbase + col * 8 + usize::from(pix)) & self.palette_mask;
                    self.fb.put_pixel_prio(x as i32, fy as i32, self.palette.get(pen), 0);
                }
            }
        }

        // 2 & 3. Sprites and foreground tilemap (Ixion draws sprites above fg).
        if self.desc.shortname == "ixion" {
            self.draw_fg(1);
            self.draw_sprites(2);
        } else {
            self.draw_sprites(1);
            self.draw_fg(2);
        }
    }
}

struct ZaxxonZ80Bus<'a> {
    board: &'a mut ZaxxonBoard,
}

impl ZaxxonZ80Bus<'_> {
    /// SW100's coin bits over its base value.
    fn sw100(&self) -> u8 {
        let mut v = self.board.sw100_base;
        for (n, bit) in [0x20, 0x40, 0x80].into_iter().enumerate() {
            if self.board.coin_status[n] {
                v |= bit;
            }
        }
        v
    }

    /// An LS259 latch at `latch`: bit `bit` of it set to `high`; returns the latch.
    fn latch(latch: &mut u8, bit: u16, high: bool) -> u8 {
        if high {
            *latch |= 1 << bit;
        } else {
            *latch &= !(1 << bit);
        }
        *latch
    }

    /// Congo Bongo's map (`zaxxon.cpp` congo_map).
    fn congo_read(&mut self, address: u16) -> u8 {
        match address {
            0x0000..=0x7FFF => self.board.main_rom.get(usize::from(address)).copied().unwrap_or(0),
            0x8000..=0x8FFF => self.board.ram[usize::from(address & 0x0FFF)],
            0xA000..=0xBFFF if address & 0x0400 == 0 => {
                self.board.vram[usize::from(address & 0x3FF)]
            }
            0xA000..=0xBFFF => self.board.color_ram[usize::from(address & 0x3FF)],
            0xC000..=0xDFFF => match address & 0x3F {
                a if a & 0x38 == 0x08 => self.sw100(),
                a if a & 0x3B == 0x00 => self.board.sw00,
                a if a & 0x3B == 0x01 => self.board.sw01,
                a if a & 0x3B == 0x02 => self.board.dsw02,
                a if a & 0x3B == 0x03 => self.board.dsw03,
                _ => 0,
            },
            _ => 0,
        }
    }

    fn congo_write(&mut self, address: u16, value: u8) {
        let high = value & 1 != 0;
        match address {
            0x8000..=0x8FFF => self.board.ram[usize::from(address & 0x0FFF)] = value,
            0xA000..=0xBFFF if address & 0x0400 == 0 => {
                self.board.vram[usize::from(address & 0x3FF)] = value;
            }
            0xA000..=0xBFFF => self.board.color_ram[usize::from(address & 0x3FF)] = value,
            0xC000..=0xDFFF => match address & 0x3F {
                // U52: coin enables, BEN, FLIP, INTON.
                a @ 0x18..=0x1F => {
                    let l = Self::latch(&mut self.board.mainlatch0, a & 7, high);
                    for (n, status) in self.board.coin_status.iter_mut().enumerate() {
                        if (l >> n) & 1 == 0 {
                            *status = false;
                        }
                    }
                    match a & 7 {
                        5 => self.board.bg_enable = high,
                        6 => self.board.flip_screen = !high,
                        7 => {
                            self.board.int_enable = high;
                            if !high {
                                self.board.irq_pending = false;
                            }
                        }
                        _ => {}
                    }
                }
                // U53: CREF 1, CREF 3, the foreground's bank and colour bank.
                a @ 0x20..=0x27 => {
                    Self::latch(&mut self.board.mainlatch1, a & 7, high);
                    match a & 7 {
                        1 => self.board.fg_color = if high { 0x80 } else { 0 },
                        3 => self.board.bg_color = if high { 0x80 } else { 0 },
                        6 => self.board.congo_fg_bank = u8::from(high),
                        7 => self.board.congo_color_bank = u8::from(high),
                        _ => {}
                    }
                }
                a if a & 0x3A == 0x28 => {
                    if a & 1 == 0 {
                        self.board.bg_position =
                            (self.board.bg_position & 0x700) | u16::from(value);
                    } else {
                        self.board.bg_position =
                            (self.board.bg_position & 0x0FF) | (u16::from(value & 7) << 8);
                    }
                }
                a if a & 0x38 == 0x30 => self.congo_custom(usize::from(a & 3), value),
                0x38..=0x3F => self.board.sound_latch = value,
                _ => {}
            },
            _ => {}
        }
    }

    /// The sprite DMA custom: a write of 1 to its fourth byte copies `count + 1` four-byte
    /// sprites from main RAM, 0x20 apart, to sprite RAM at the index each names, and holds
    /// the CPU 5 cycles a sprite (`zaxxon_v.cpp` congo_sprite_custom_w).
    fn congo_custom(&mut self, offset: usize, value: u8) {
        self.board.congo_custom[offset] = value;
        if offset != 3 || value != 1 {
            return;
        }
        let c = self.board.congo_custom;
        let mut saddr = u16::from(c[0]) | (u16::from(c[1]) << 8);
        let count = i32::from(c[2]);
        self.board.congo_stall += u64::from(c[2]) * 5;
        for _ in 0..=count {
            let d = usize::from(self.congo_read(saddr)) * 4;
            for k in 0..4u16 {
                let v = self.congo_read(saddr.wrapping_add(1 + k));
                self.board.sprite_ram[(d + usize::from(k)) & 0xFF] = v;
            }
            saddr = saddr.wrapping_add(0x20);
        }
    }
}

impl Z80Bus for ZaxxonZ80Bus<'_> {
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        if !self.board.main_opcodes.is_empty()
            && usize::from(address) < self.board.main_opcodes.len()
        {
            return self.board.main_opcodes[usize::from(address)];
        }
        self.read(address, at)
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if self.board.variant == SegaClassicVariant::Congo {
            return self.congo_read(address);
        }
        match address {
            0x0000..=0x5FFF => {
                self.board.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x6000..=0x6FFF => self.board.ram[usize::from(address - 0x6000)],
            0x8000..=0x9FFF => self.board.vram[usize::from(address & 0x3FF)],
            0xA000..=0xBFFF => self.board.sprite_ram[usize::from(address & 0xFF)],
            0xC000..=0xDFFF => {
                if self.board.desc.shortname == "razmataz" && address == 0xC80A {
                    let res = (self.board.razmataz_counter >> 8) as u8;
                    self.board.razmataz_counter = self.board.razmataz_counter.wrapping_add(1);
                    return res;
                }
                if (address & 0x0100) != 0 {
                    self.sw100()
                } else if self.board.desc.shortname == "razmataz" && (address & 0x0C) != 0 {
                    match address & 0x0C {
                        0x04 => self.board.sw04,
                        0x08 => 0x01,
                        _ => self.board.sw0c,
                    }
                } else {
                    match address & 3 {
                        0 => self.board.sw00,
                        1 => self.board.sw01,
                        2 => self.board.dsw02,
                        _ => self.board.dsw03,
                    }
                }
            }
            0xE000..=0xFFFF
                if self.board.variant == SegaClassicVariant::Razmataz
                    && (address & 0xFF) == 0x3C =>
            {
                self.board.usb.read_status()
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if self.board.variant == SegaClassicVariant::Congo {
            self.congo_write(address, value);
            return;
        }
        match address {
            0x6000..=0x6FFF => self.board.ram[usize::from(address - 0x6000)] = value,
            0x8000..=0x9FFF => self.board.vram[usize::from(address & 0x3FF)] = value,
            0xA000..=0xBFFF => self.board.sprite_ram[usize::from(address & 0xFF)] = value,
            0xC000..=0xDFFF if (address & 0x0100) == 0 => {
                let bit = (address & 7) as u8;
                let high = (value & 1) != 0;
                if high {
                    self.board.mainlatch0 |= 1 << bit;
                } else {
                    self.board.mainlatch0 &= !(1 << bit);
                }
                for n in 0..3 {
                    if ((self.board.mainlatch0 >> n) & 1) == 0 {
                        self.board.coin_status[n] = false;
                    }
                }
                if bit == 6 && self.board.desc.shortname != "ixion" {
                    self.board.flip_screen = !high;
                }
            }
            0xE000..=0xFFFF => {
                let low = address & 0xFF;
                if (0x3C..=0x3F).contains(&low) {
                    if self.board.variant == SegaClassicVariant::Razmataz {
                        if low == 0x3C {
                            self.board.usb_in_latch = value;
                            self.board.usb.write_command(value);
                        }
                    } else if let Some((p, v)) = self.board.ppi.write((low & 3) as u8, value) {
                        self.board.sfx.write_port(p, v);
                    }
                } else if (0xF0..=0xFF).contains(&low) {
                    let a3 = (low & 8) != 0;
                    let lbit = (if a3 { 4 } else { 0 }) | (low & 3);
                    let high = (value & 1) != 0;
                    if high {
                        self.board.mainlatch1 |= 1 << lbit;
                    } else {
                        self.board.mainlatch1 &= !(1 << lbit);
                    }
                    match lbit {
                        0 => {
                            self.board.int_enable = high;
                            if !high {
                                self.board.irq_pending = false;
                            }
                        }
                        1 => self.board.fg_color = if high { 0x80 } else { 0x00 },
                        6 => self.board.bg_color = if high { 0x80 } else { 0x00 },
                        7 => self.board.bg_enable = high,
                        _ => {}
                    }
                    if a3 && (low & 2) == 0 {
                        if (low & 1) == 0 {
                            self.board.bg_position =
                                (self.board.bg_position & 0x700) | u16::from(value);
                        } else {
                            self.board.bg_position =
                                (self.board.bg_position & 0x0FF) | (u16::from(value & 7) << 8);
                        }
                    }
                }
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
        self.board.irq_pending
    }
    // The line stays asserted until the game clears INTON (`zaxxon.cpp` int_enable_w).
    fn acknowledge(&mut self, _at: u64) -> u8 {
        0xFF
    }
    fn bus_request(&mut self, _at: u64) -> u64 {
        std::mem::take(&mut self.board.congo_stall)
    }
}

struct CongoSubBus<'a> {
    board: &'a mut ZaxxonBoard,
}

impl Z80Bus for CongoSubBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x1FFF => self.board.sound_rom.get(usize::from(address)).copied().unwrap_or(0),
            0x4000..=0x5FFF => self.board.sub_ram[usize::from(address & 0x7FF)],
            0x8000..=0x9FFF => match address & 3 {
                0 => self.board.sound_latch,
                1 => self.board.ppi.pb_out,
                2 => self.board.ppi.pc_out,
                _ => 0,
            },
            _ => 0xFF,
        }
    }
    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x4000..=0x5FFF => self.board.sub_ram[usize::from(address & 0x7FF)] = value,
            0x6000..=0x7FFF => {
                let _ = self.board.sn1.write(value, at);
            }
            0x8000..=0x9FFF => {
                let _ = self.board.ppi.write((address & 3) as u8, value);
            }
            0xA000..=0xBFFF => {
                let _ = self.board.sn2.write(value, at / 4);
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
        self.board.sub_irq_pending
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.board.sub_irq_pending = false;
        0xFF
    }
}

impl ArcadeDriver for ZaxxonBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }
    fn hardware_summary(&self) -> String {
        if self.variant == SegaClassicVariant::Congo {
            "Sega Congo Bongo (Dual Z80 + Dual SN76489 + Isometric Video)".to_owned()
        } else {
            "Sega Zaxxon (Z80 3.04 MHz + Isometric Background + Discrete Sound)".to_owned()
        }
    }
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        // 384 x 264 at 6.0825 MHz: 192 cycles of the 3.04125 MHz Z80 a line; the frame starts as
        // VBLANK starts, with its interrupt (`zaxxon.cpp` vblank_int).
        let z80_per_line = (192 * speed_pct) / 100;
        let (fstart, fend) = crate::frame::bounds(self.z80.cycles(), z80_per_line * 264);
        // Congo Bongo sound Z80 runs at 4 MHz (`SOUND_CLOCK`) with periodic IRQ at 4 MHz / 16384.
        let (sub_start, sub_end) = if self.variant == SegaClassicVariant::Congo {
            crate::frame::bounds_rate(self.sub_z80.cycles(), 4_000_000, 6_082_500, 101_376)
        } else {
            (0, 0)
        };
        let sub_span = sub_end as i64 - sub_start;
        if fstart >= 0 && self.int_enable {
            self.irq_pending = true;
        }
        let out_samples = ((f64::from(DEFAULT_SAMPLE_RATE) / self.desc.screen.refresh_hz).round()
            as usize)
            .max(1);
        self.audio_buf.clear();

        for line in 0..264usize {
            let target = if line == 263 {
                fend
            } else {
                crate::frame::at(fstart, (line as u64 + 1) * z80_per_line)
            };
            let mut z80 = self.z80;
            let mut bus = ZaxxonZ80Bus { board: self };
            crate::trace::run_z80(&mut z80, &mut bus, target);
            self.z80 = z80;

            if self.variant == SegaClassicVariant::Congo {
                let starget = if line == 263 {
                    sub_end
                } else {
                    (sub_start + sub_span * (line as i64 + 1) / 264).max(0) as u64
                };
                while self.sub_z80.cycles() < starget {
                    let next_stop = starget.min(self.sub_irq_next);
                    if next_stop > self.sub_z80.cycles() {
                        let mut sz = self.sub_z80;
                        let mut sbus = CongoSubBus { board: self };
                        sz.run(&mut sbus, next_stop);
                        self.sub_z80 = sz;
                    }
                    if self.sub_z80.cycles() >= self.sub_irq_next {
                        self.sub_irq_pending = true;
                        self.sub_irq_next = self.sub_irq_next.saturating_add(16_384);
                    }
                }
            } else if self.variant == SegaClassicVariant::Razmataz {
                let u_start = (line * 8889) / 264;
                let u_end = ((line + 1) * 8889) / 264;
                self.usb.step_cpu((u_end - u_start) as u64);
                if render_audio {
                    let s_start = (line * out_samples) / 264;
                    let s_end = ((line + 1) * out_samples) / 264;
                    for _ in s_start..s_end {
                        self.audio_buf.push(self.usb.step_sample());
                    }
                }
            } else if render_audio {
                let s_start = (line * out_samples) / 264;
                let s_end = ((line + 1) * out_samples) / 264;
                for _ in s_start..s_end {
                    self.audio_buf.push(self.sfx.step_sample());
                }
            }
        }

        if render_video {
            self.render_frame();
        }
        if render_audio {
            self.mixer.begin_frame(out_samples);
            if self.variant == SegaClassicVariant::Congo {
                self.sn1.run_to(self.sub_z80.cycles());
                self.sn2.run_to(self.sub_z80.cycles() / 4);
                self.mixer.mix_resampled_stereo(self.sn1.samples(), 180);
                self.mixer.mix_resampled_stereo(self.sn2.samples(), 180);
                self.sn1.clear();
                self.sn2.clear();
            } else {
                self.mixer.mix_mono(&self.audio_buf, 256);
            }
            let _ = self.mixer.finish_frame(false);
        }
    }
    fn reset(&mut self) {
        self.z80 = crate::z80::power_on();
        self.sub_z80 = crate::z80::power_on();
        self.sn1 = Sn76489::new(PsgKind::Ti);
        self.sn2 = Sn76489::new(PsgKind::Ti);
        self.ppi = Ppi8255::default();
        self.sfx = ZaxxonDiscreteAudio::default();
        self.usb.reset();
        self.ram.fill(0);
        self.sub_ram.fill(0);
        self.vram.fill(0);
        self.color_ram.fill(0);
        self.sprite_ram.fill(0);
        self.mainlatch0 = 0x07;
        self.mainlatch1 = 0;
        self.bg_position = 0;
        self.bg_enable = false;
        self.bg_color = 0;
        self.fg_color = 0;
        self.flip_screen = false;
        self.congo_fg_bank = 0;
        self.congo_color_bank = 0;
        self.int_enable = false;
        self.congo_custom = [0; 4];
        self.congo_stall = 0;
        self.sound_latch = 0;
        self.irq_pending = false;
        self.sub_irq_pending = false;
        self.sub_irq_next = 16_384;
        self.usb_in_latch = 0;
        self.razmataz_counter = 0;
        self.coin_status = [false; 3];
        self.prev_coin = [false; 3];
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
        let (dsw02, dsw03) = match self.desc.shortname {
            "szaxxon" | "congo" | "congoa" | "tiptop" => (0x77, 0x33),
            "futspy" => (0x00, 0x43),
            "razmataz" => (0x04, 0x5B),
            "ixion" => (0xB4, 0x1B),
            _ => (0x7F, 0x33),
        };
        self.dsw02 = if config.free_play { 0x43 } else { dsw02 };
        self.dsw03 = dsw03;
    }
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ZAXX", 4, |io, v| {
            self.z80.state(io);
            self.sub_z80.state(io);
            self.sn1.state(io);
            self.sn2.state(io);
            self.ppi.state(io);
            self.sfx.state(io);
            self.ram.state(io);
            self.sub_ram.state(io);
            self.vram.state(io);
            self.color_ram.state(io);
            self.sprite_ram.state(io);
            self.mainlatch0.state(io);
            self.mainlatch1.state(io);
            self.bg_position.state(io);
            self.bg_enable.state(io);
            self.bg_color.state(io);
            self.fg_color.state(io);
            self.int_enable.state(io);
            self.irq_pending.state(io);
            self.coin_status.state(io);
            self.prev_coin.state(io);
            self.mixer.state(io);
            if v >= 2 {
                self.congo_custom.state(io);
                self.congo_stall.state(io);
                self.sound_latch.state(io);
            }
            if v >= 3 {
                self.flip_screen.state(io);
                self.congo_fg_bank.state(io);
                self.congo_color_bank.state(io);
                self.sub_irq_pending.state(io);
                self.sub_irq_next.state(io);
                self.usb_in_latch.state(io);
                self.razmataz_counter.state(io);
            }
            if v >= 4 {
                self.usb.state(io);
            }
        });
    }
    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}

// ============================================================================
// Driver 3: Sega Turbo / SubRoc-3D / Buck Rogers (`sega/turbo.cpp`, `turbo_v.cpp`, `turbo_a.cpp`)
// ============================================================================

const SPRITE_EXPAND: [u32; 16] = [
    0x0000_0000,
    0x0000_0001,
    0x0000_0100,
    0x0000_0101,
    0x0001_0000,
    0x0001_0001,
    0x0001_0100,
    0x0001_0101,
    0x0100_0000,
    0x0100_0001,
    0x0100_0100,
    0x0100_0101,
    0x0101_0000,
    0x0101_0001,
    0x0101_0100,
    0x0101_0101,
];

/// Discrete Sega Turbo racing sound synthesizer (`sega/turbo_a.cpp` PPI2 ports A/B/C).
#[derive(Clone, Debug)]
struct TurboDiscreteAudio {
    sound_a: u8,
    sound_b: u8,
    accel: u8,
    speed: u8,
    osel: u8,
    bsel: u8,
    eng_phase: f64,
    other_phase: f64,
    ambu_phase: f64,
    ambu_lfo: f64,
    crash_env: f64,
    slip_env: f64,
    spin_env: f64,
    trig_env: f64,
    trig_freq: f64,
    trig_phase: f64,
    lfsr: u32,
}

impl Default for TurboDiscreteAudio {
    fn default() -> Self {
        Self {
            sound_a: 0xFF,
            sound_b: 0xFF,
            accel: 0,
            speed: 0,
            osel: 0,
            bsel: 3,
            eng_phase: 0.0,
            other_phase: 0.0,
            ambu_phase: 0.0,
            ambu_lfo: 0.0,
            crash_env: 0.0,
            slip_env: 0.0,
            spin_env: 0.0,
            trig_env: 0.0,
            trig_freq: 440.0,
            trig_phase: 0.0,
            lfsr: 0x1_7777,
        }
    }
}

impl TurboDiscreteAudio {
    fn write_a(&mut self, data: u8) {
        let gone_low = (self.sound_a ^ data) & !data;
        self.sound_a = data;
        self.osel = (self.osel & 6) | ((data >> 5) & 1);
        if (gone_low & 0x81) != 0 {
            self.crash_env = 1.0;
        }
        if (gone_low & 0x40) != 0 {
            self.slip_env = 1.0;
        }
        if (gone_low & 0x02) != 0 {
            self.trig_env = 1.0;
            self.trig_freq = 440.0;
        }
        if (gone_low & 0x04) != 0 {
            self.trig_env = 1.0;
            self.trig_freq = 554.0;
        }
        if (gone_low & 0x08) != 0 {
            self.trig_env = 1.0;
            self.trig_freq = 659.0;
        }
        if (gone_low & 0x10) != 0 {
            self.trig_env = 1.0;
            self.trig_freq = 880.0;
        }
    }

    fn write_b(&mut self, data: u8) {
        let gone_low = (self.sound_b ^ data) & !data;
        self.sound_b = data;
        self.accel = data & 0x3F;
        if (gone_low & 0x80) != 0 {
            self.spin_env = 1.0;
        }
    }

    fn write_c(&mut self, data: u8) {
        self.osel = (self.osel & 1) | ((data & 3) << 1);
        self.bsel = (data >> 2) & 3;
        self.speed = (data >> 4) & 0x0F;
    }

    fn step_sample(&mut self) -> i16 {
        let bit = ((self.lfsr >> 16) ^ (self.lfsr >> 13)) & 1;
        self.lfsr = ((self.lfsr << 1) | bit) & 0x1_FFFF;
        let noise = if (self.lfsr & 1) != 0 { 1.0 } else { -1.0 };

        let mut out = 0.0f64;
        // Player engine RPM proportional to accel (0..63) + speed (0..15); BSEL == 3 is off.
        if self.bsel != 3 && (self.accel > 0 || self.speed > 0) {
            let eng_hz = 55.0 + f64::from(self.accel) * 3.8 + f64::from(self.speed) * 6.0;
            self.eng_phase = (self.eng_phase + eng_hz * AUDIO_DT) % 1.0;
            let saw = self.eng_phase * 2.0 - 1.0;
            let sq = if self.eng_phase < 0.5 { 1.0 } else { -1.0 };
            out += (0.55 * saw + 0.35 * sq + 0.10 * noise) * 0.24;
        }
        // Traffic / background engine (`osel` != 0 while sound enabled)
        if self.bsel != 3 && self.osel > 0 {
            let f = 75.0 + f64::from(self.osel) * 24.0;
            self.other_phase = (self.other_phase + f * AUDIO_DT) % 1.0;
            out += (if self.other_phase < 0.5 { 1.0 } else { -1.0 }) * 0.10;
        }
        // Ambulance siren (`/AMBU` bit 6 active low on sound_b)
        if (self.sound_b & 0x40) == 0 {
            self.ambu_lfo = (self.ambu_lfo + 1.8 * AUDIO_DT) % 1.0;
            let f = if self.ambu_lfo < 0.5 { 780.0 } else { 580.0 };
            self.ambu_phase = (self.ambu_phase + f * AUDIO_DT) % 1.0;
            out += (if self.ambu_phase < 0.5 { 1.0 } else { -1.0 }) * 0.22;
        }
        if self.crash_env > 0.002 {
            out += noise * self.crash_env * 0.40;
            self.crash_env *= (-AUDIO_DT / 0.32).exp();
        }
        if self.slip_env > 0.002 {
            out += (noise * 0.4 + if self.trig_phase < 0.5 { 0.6 } else { -0.6 })
                * self.slip_env
                * 0.24;
            self.trig_phase = (self.trig_phase + 1550.0 * AUDIO_DT) % 1.0;
            self.slip_env *= (-AUDIO_DT / 0.18).exp();
        }
        if self.spin_env > 0.002 {
            out += noise * self.spin_env * 0.30;
            self.spin_env *= (-AUDIO_DT / 0.25).exp();
        }
        if self.trig_env > 0.002 {
            self.trig_phase = (self.trig_phase + self.trig_freq * AUDIO_DT) % 1.0;
            out += (if self.trig_phase < 0.5 { 1.0 } else { -1.0 }) * self.trig_env * 0.26;
            self.trig_env *= (-AUDIO_DT / 0.14).exp();
        }
        (out * 24000.0).clamp(-32768.0, 32767.0) as i16
    }
}

impl Stateful for TurboDiscreteAudio {
    fn state(&mut self, io: &mut StateIo) {
        self.sound_a.state(io);
        self.sound_b.state(io);
        self.accel.state(io);
        self.speed.state(io);
        self.osel.state(io);
        self.bsel.state(io);
        self.eng_phase.state(io);
        self.other_phase.state(io);
        self.ambu_phase.state(io);
        self.ambu_lfo.state(io);
        self.crash_env.state(io);
        self.slip_env.state(io);
        self.spin_env.state(io);
        self.trig_env.state(io);
        self.trig_freq.state(io);
        self.trig_phase.state(io);
        self.lfsr.state(io);
    }
}

/// Sega 315-5014 decryption table (`buckrog`, `zoom909`).
const SEGA_315_5014: [[u8; 4]; 32] = [
    [0x80, 0x00, 0x88, 0x08],
    [0x28, 0x20, 0xA8, 0xA0],
    [0x88, 0xA8, 0x80, 0xA0],
    [0xA0, 0x80, 0x20, 0x00],
    [0x28, 0xA8, 0x08, 0x88],
    [0xA8, 0xA0, 0x88, 0x80],
    [0x80, 0x00, 0x88, 0x08],
    [0x28, 0x20, 0xA8, 0xA0],
    [0x88, 0xA8, 0x80, 0xA0],
    [0xA0, 0x80, 0x20, 0x00],
    [0x80, 0x00, 0x88, 0x08],
    [0x28, 0x20, 0xA8, 0xA0],
    [0x28, 0xA8, 0x08, 0x88],
    [0xA8, 0xA0, 0x88, 0x80],
    [0x88, 0xA8, 0x80, 0xA0],
    [0xA0, 0x80, 0x20, 0x00],
    [0x28, 0xA8, 0x08, 0x88],
    [0xA8, 0xA0, 0x88, 0x80],
    [0x80, 0x00, 0x88, 0x08],
    [0x28, 0x20, 0xA8, 0xA0],
    [0x80, 0x00, 0x88, 0x08],
    [0x28, 0x20, 0xA8, 0xA0],
    [0x88, 0xA8, 0x80, 0xA0],
    [0xA0, 0x80, 0x20, 0x00],
    [0x80, 0x00, 0x88, 0x08],
    [0x28, 0x20, 0xA8, 0xA0],
    [0x88, 0xA8, 0x80, 0xA0],
    [0xA0, 0x80, 0x20, 0x00],
    [0x88, 0xA8, 0x80, 0xA0],
    [0xA0, 0x80, 0x20, 0x00],
    [0x28, 0xA8, 0x08, 0x88],
    [0xA8, 0xA0, 0x88, 0x80],
];

/// Buck Rogers 10-bit RGB palette (`turbo_v.cpp` `buckrog_state::palette`).
fn buckrog_rgb10(i: usize) -> [u8; 4] {
    let r = ((i & 1) * 36 + ((i >> 1) & 1) * 73 + ((i >> 2) & 1) * 146).min(255) as u8;
    let g = (((i >> 3) & 1) * 36 + ((i >> 4) & 1) * 73 + ((i >> 5) & 1) * 146).min(255) as u8;
    // Blue uses shuffled bits (8, 9, 6, 7) with resistors (2200, 1000, 500, 250).
    let b = ((((i >> 8) & 1) * 16)
        + (((i >> 9) & 1) * 34)
        + (((i >> 6) & 1) * 68)
        + (((i >> 7) & 1) * 137))
        .min(255) as u8;
    [r, g, b, 255]
}

fn bitswap4(v: u8, b3: u8, b2: u8, b1: u8, b0: u8) -> u8 {
    (((v >> b3) & 1) << 3) | (((v >> b2) & 1) << 2) | (((v >> b1) & 1) << 1) | ((v >> b0) & 1)
}

struct TurboBoard {
    desc: &'static RomSetDesc,
    variant: SegaClassicVariant,
    z80: Z80Cpu,
    sub_z80: Z80Cpu,
    ppi: [Ppi8255; 4],
    sfx: TurboDiscreteAudio,
    main_rom: Vec<u8>,
    main_opcodes: Vec<u8>,
    sub_rom: Vec<u8>,
    gfx1: Vec<u8>,
    spriteroms: Vec<u8>,
    roadroms: Vec<u8>,
    bgcolorrom: Vec<u8>,
    proms: Vec<u8>,
    palette: Palette,
    ram: Vec<u8>,
    sub_ram: Vec<u8>,
    bitmap_ram: Vec<u8>,
    vram: Vec<u8>,
    spriteram: Vec<u8>,
    sprite_pos: Vec<u8>,
    // Video registers from PPI 0, 1, 3 (Turbo)
    opa: u8,
    opb: u8,
    opc: u8,
    ipa: u8,
    ipb: u8,
    ipc: u8,
    fbpla: u8,
    fbcol: u8,
    collision: u8,
    // SubRoc-3D registers
    subroc_ply: u8,
    subroc_col: u8,
    subroc_flip: bool,
    // Buck Rogers registers
    buck_fchg: u8,
    buck_mov: u8,
    buck_obch: u8,
    buck_command: u8,
    // Controls
    wheel_pos: u8,
    last_analog: u8,
    pedal_val: u8,
    gear_high: bool,
    prev_gear_btn: bool,
    in0_buttons: u8,
    in1_buttons: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
    i8279_cmd: u8,
    irq_pending: bool,
    sub_irq_pending: bool,
    config: DriverConfig,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_buf: Vec<i16>,
}

impl TurboBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = variant_for(rom_set.desc.shortname);
        let mut main_rom = load_unpacked_region(rom_set, "maincpu", 0xA000);
        let main_opcodes = match rom_set.desc.shortname {
            "buckrog" | "zoom909" => sega_decode_rom(&mut main_rom, 0x8000, &SEGA_315_5014),
            _ => Vec::new(),
        };
        let sub_rom = if rom_set.region("subcpu").is_some() {
            load_unpacked_region(rom_set, "subcpu", 0x2000)
        } else {
            Vec::new()
        };
        let gfx1 = if rom_set.region("fgtiles").is_some() {
            load_unpacked_region(rom_set, "fgtiles", 0x1000)
        } else {
            load_unpacked_region(rom_set, "gfx1", 0x1000)
        };
        let spriteroms = load_unpacked_region(rom_set, "sprites", 0x20000);
        let roadroms = load_unpacked_region(rom_set, "road", 0x4800);
        let bgcolorrom = if rom_set.region("bgcolor").is_some() {
            load_unpacked_region(rom_set, "bgcolor", 0x2000)
        } else {
            Vec::new()
        };
        let proms = load_unpacked_region(rom_set, "proms", 0x1000);

        let palette = if variant == SegaClassicVariant::BuckRog {
            let mut pal = Palette::new(1024);
            for i in 0..1024usize {
                let rgba = buckrog_rgb10(i);
                pal.set_rgb(i, rgba[0], rgba[1], rgba[2]);
            }
            pal
        } else {
            let mut pal = Palette::new(256);
            for i in 0..256usize {
                let rgba = sega_rgb332(i as u8);
                pal.set_rgb(i, rgba[0], rgba[1], rgba[2]);
            }
            pal
        };

        let mut board = Self {
            desc: rom_set.desc,
            variant,
            z80: crate::z80::power_on(),
            sub_z80: crate::z80::power_on(),
            ppi: [Ppi8255::default(), Ppi8255::default(), Ppi8255::default(), Ppi8255::default()],
            sfx: TurboDiscreteAudio::default(),
            main_rom,
            main_opcodes,
            sub_rom,
            gfx1,
            spriteroms,
            roadroms,
            bgcolorrom,
            proms,
            palette,
            ram: vec![0u8; 0x800],
            sub_ram: vec![0u8; 0x800],
            bitmap_ram: vec![0u8; 0xE000],
            vram: vec![0u8; 0x800],
            spriteram: vec![0u8; 0x400],
            sprite_pos: vec![0u8; 0x400],
            opa: 0,
            opb: 0,
            opc: 0,
            ipa: 0,
            ipb: 0,
            ipc: 0,
            fbpla: 0,
            fbcol: 0,
            collision: 0,
            subroc_ply: 0,
            subroc_col: 0,
            subroc_flip: false,
            buck_fchg: 0,
            buck_mov: 0,
            buck_obch: 0,
            buck_command: 0,
            wheel_pos: 0,
            last_analog: 0,
            pedal_val: 0,
            gear_high: false,
            prev_gear_btn: false,
            in0_buttons: 0xF8,
            in1_buttons: 0xFF,
            dsw1: 0xFB,
            dsw2: 0xFF,
            dsw3: 0x30,
            i8279_cmd: 0,
            irq_pending: false,
            sub_irq_pending: false,
            config: *config,
            fb: Framebuffer::new(256, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_buf: Vec::with_capacity(1024),
        };
        board.apply_config(config);
        board.reset();
        Ok(board)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        if self.variant == SegaClassicVariant::Subroc3d {
            let mut in0 = 0x0Cu8;
            if p1.has(ArcadePad::DOWN) {
                in0 &= !0x04;
            }
            if p1.has(ArcadePad::UP) {
                in0 &= !0x08;
            }
            let mut in1 = 0xFFu8;
            if p1.has(ArcadePad::RIGHT) {
                in1 &= !0x01;
            }
            if p1.has(ArcadePad::LEFT) {
                in1 &= !0x02;
            }
            if p1.has(ArcadePad::BTN1) {
                in1 &= !0x04;
            }
            if p1.has(ArcadePad::START) {
                in1 &= !0x08;
            }
            if input.service_active || p1.has(ArcadePad::SERVICE) {
                in1 &= !0x20;
            }
            if p2.has(ArcadePad::COIN) {
                in1 &= !0x40;
            }
            if p1.has(ArcadePad::COIN) {
                in1 &= !0x80;
            }
            self.in0_buttons = in0;
            self.in1_buttons = in1;
            return;
        }
        if self.variant == SegaClassicVariant::BuckRog {
            let mut in0 = 0xF8u8;
            if p2.has(ArcadePad::START) {
                in0 &= !0x08;
            }
            if p1.has(ArcadePad::BTN2) {
                in0 &= !0x10;
            }
            if p1.has(ArcadePad::BTN3) {
                in0 &= !0x20;
            }
            if p1.has(ArcadePad::DOWN) {
                in0 &= !0x40;
            }
            if p1.has(ArcadePad::UP) {
                in0 &= !0x80;
            }
            let mut in1 = 0xFFu8;
            if p1.has(ArcadePad::LEFT) {
                in1 &= !0x01;
            }
            if p1.has(ArcadePad::RIGHT) {
                in1 &= !0x02;
            }
            if p1.has(ArcadePad::BTN1) {
                in1 &= !0x04;
            }
            if p1.has(ArcadePad::START) {
                in1 &= !0x08;
            }
            if input.service_active || p1.has(ArcadePad::SERVICE) {
                in1 &= !0x20;
            }
            if p2.has(ArcadePad::COIN) {
                in1 &= !0x40;
            }
            if p1.has(ArcadePad::COIN) {
                in1 &= !0x80;
            }
            self.in0_buttons = in0;
            self.in1_buttons = in1;
            return;
        }

        let ax = input.axes[0];
        let trig = input.triggers[0];

        // Modern gamepad driving adaptation (AGENTS.md):
        // Steering: Left Stick X + D-pad LEFT/RIGHT.
        let mut steer_delta: i32 = 0;
        if ax[0].abs() > 4000 {
            steer_delta = i32::from(ax[0]) / 2400;
        } else {
            if p1.has(ArcadePad::LEFT) {
                steer_delta -= 6;
            }
            if p1.has(ArcadePad::RIGHT) {
                steer_delta += 6;
            }
        }
        self.wheel_pos = self.wheel_pos.wrapping_add(steer_delta as u8);

        // Gas: R2 analog trigger, BTN1 (South/A), UP, or Right Stick Y Up.
        // Brake: L2 analog trigger, BTN2 (East/B), DOWN, or Right Stick Y Down.
        let mut gas: u8 = trig[1];
        if p1.has(ArcadePad::BTN1) || p1.has(ArcadePad::UP) {
            gas = 255;
        } else if ax[3] > 6000 {
            gas = gas.max(((i32::from(ax[3]) * 255) / 32767) as u8);
        }
        let brake =
            trig[0] > 64 || p1.has(ArcadePad::BTN2) || p1.has(ArcadePad::DOWN) || ax[3] < -8000;
        self.pedal_val = if brake { 0 } else { gas };

        // Gear shift toggle: BTN3 (West/X), BTN5 (L1), or BTN6 (R1).
        let gear_btn =
            p1.has(ArcadePad::BTN3) || p1.has(ArcadePad::BTN5) || p1.has(ArcadePad::BTN6);
        if gear_btn && !self.prev_gear_btn {
            self.gear_high = !self.gear_high;
        }
        self.prev_gear_btn = gear_btn;

        // IN0 bits 3..7 (active low): Start1=bit3, Test=bit4, Service=bit5, Coin2=bit6, Coin1=bit7.
        let mut btns = 0xF8u8;
        if p1.has(ArcadePad::START) {
            btns &= !0x08;
        }
        if input.service_active || p1.has(ArcadePad::SERVICE) {
            btns &= !0x20;
        }
        if p2.has(ArcadePad::COIN) {
            btns &= !0x40;
        }
        if p1.has(ArcadePad::COIN) {
            btns &= !0x80;
        }
        self.in0_buttons = btns;
    }

    fn read_in0(&self) -> u8 {
        // Inverted 2-bit Gray code for optical gas pedal (`turbo_base_state::pedal_r`).
        let gray = ((self.pedal_val >> 6) ^ (self.pedal_val >> 7) ^ 0x03) & 0x03;
        let gear = if self.gear_high { 0x04 } else { 0x00 };
        (self.in0_buttons & 0xF8) | gear | gray
    }

    fn sprite_xscale_params(dacinput: u8, vr1: f64, vr2: f64, cext: f64) -> u32 {
        let iref = 5.0 / (1.5e3 + vr2);
        let iout = iref * (f64::from(dacinput) / 256.0);
        let vref = 5.0 * 1e3 / (3.8e3 + 1e3 + vr1);
        let vco_cv = (2.2e3 * iout + vref).clamp(0.0, 5.0);
        let vco_freq = 10.0f64.powf(
            -0.989_294_2 * cext.log10() - 0.030_969_7 * vco_cv * vco_cv + 0.344_079_975 * vco_cv
                - 4.086_395_841,
        );
        ((vco_freq / 5.0e6) * 16_777_216.0).clamp(0.0, f64::from(u32::MAX)) as u32
    }

    fn sprite_xscale(dacinput: u8) -> u32 {
        // Turbo VCO formula from `turbo_v.cpp` (`VR1 = 310 Ohm`, `VR2 = 910 Ohm`, `C = 100 pF`).
        Self::sprite_xscale_params(dacinput, 310.0, 910.0, 100e-12)
    }

    fn render_turbo_scanline(&mut self, y: usize, render_video: bool) {
        let pr1114 = &self.proms[0x000..0x020];
        let pr1115 = &self.proms[0x020..0x040];
        let pr1116 = &self.proms[0x040..0x060];
        let pr1117 = &self.proms[0x060..0x080];
        let pr1118 = &self.proms[0x100..0x200];
        let pr1119 = &self.proms[0x200..0x600];
        let pr1121 = &self.proms[0x600..0x800];
        let pr1122 = &self.proms[0x800..0xC00];
        let pr1123 = &self.proms[0xC00..0x1000];

        let half_fg = self.gfx1.len() / 2;
        let num_fg = (half_fg / 8).max(1);

        let mut road = 0u8;
        let mut va = (y + usize::from(self.opa)) & 0xFF;
        if (self.opc & 0x80) == 0 {
            va ^= 0xFF;
        }

        // Prepare 16 hardware sprites across 8 priority levels (`prepare_sprites` in `turbo_v.cpp`).
        let mut ve = 0u16;
        let mut lst = 0u8;
        let mut latched = [0u32; 8];
        let mut spr_off = [0u16; 8];
        let mut spr_frac = [0u32; 8];
        let mut spr_step = [0u32; 8];

        for sprnum in 0..16usize {
            let base = sprnum * 8;
            let level = sprnum & 7;
            let b0 = self.spriteram[base];
            let b1 = self.spriteram[base + 1];
            let mut sum = (y as u32) + u32::from(b0 ^ 0xFF);
            let clo = (sum >> 8) & 1;
            sum += ((y as u32) << 8) + (u32::from(b1 ^ 0xFF) << 8);
            let chi = (sum >> 16) & 1;
            if (clo & (chi ^ 1)) != 0 {
                let xscale = self.spriteram[base + 2] ^ 0xFF;
                let yscale = self.spriteram[base + 3];
                let mut offset = u16::from(self.spriteram[base + 6])
                    | (u16::from(self.spriteram[base + 7]) << 8);
                ve |= 1 << sprnum;
                let po = ((sum & 0xFF) | (u32::from(yscale & 0x08) << 5)) as usize;
                if ((pr1119[po & 0x3FF] >> (yscale & 7)) & 1) == 0 {
                    let rowbytes = u16::from(self.spriteram[base + 4])
                        | (u16::from(self.spriteram[base + 5]) << 8);
                    offset = offset.wrapping_add(rowbytes);
                    self.spriteram[base + 6] = offset as u8;
                    self.spriteram[base + 7] = (offset >> 8) as u8;
                }
                latched[level] = 0;
                spr_off[level] = offset;
                spr_frac[level] = 0;
                spr_step[level] = Self::sprite_xscale(xscale);
            }
        }

        let ty = y >> 3;
        let py = y & 7;
        for x in 0..256usize {
            let mut he =
                u16::from(self.sprite_pos[x]) | (u16::from(self.sprite_pos[x + 0x100]) << 8);
            he &= ve;
            lst |= (he | (he >> 8)) as u8;

            let carry = (x + usize::from(self.opb)) >> 8;
            let (sel, coch) = if carry != 0 {
                (usize::from(self.ipb), usize::from(self.ipc >> 4))
            } else {
                (usize::from(self.ipa), usize::from(self.ipc & 0x0F))
            };

            let o12 = va | ((sel & 0x0F) << 8);
            let a0 = ((usize::from(self.roadroms[o12 & 0xFFF]) + x) >> 8) & 1;
            let a1 = ((usize::from(self.roadroms[0x1000 | (o12 & 0xFFF)]) + x) >> 8) & 1;
            let o34 = va | ((sel & 0xF0) << 4);
            let a2 = ((usize::from(self.roadroms[0x2000 | (o34 & 0xFFF)]) + x) >> 8) & 1;
            let a3 = ((usize::from(self.roadroms[0x3000 | (o34 & 0xFFF)]) + x) >> 8) & 1;
            let o5 = (x >> 3) | (usize::from(self.opc & 0x3F) << 5);
            let a4 = usize::from((self.roadroms[0x4000 + (o5 & 0x7FF)] >> (7 - (x & 7))) & 1);
            let area = a0 | (a1 << 1) | (a2 << 2) | (a3 << 3) | (a4 << 4);

            let babit = pr1115[area & 0x1F];
            let slipar_acciar = babit & 0x30;
            if road == 0 && (slipar_acciar & 0x20) != 0 {
                road = 1;
            }

            // Step live sprite levels (must run even when not rendering video to track collisions).
            let mut sprlive = if road == 0 { lst & 0x07 } else { lst };
            let mut sprbits = 0u32;
            for level in 0..8usize {
                if (sprlive & (1 << level)) != 0 {
                    sprbits |= latched[level];
                    spr_frac[level] = spr_frac[level].wrapping_add(spr_step[level]);
                    while spr_frac[level] >= 0x0100_0000 {
                        let off = spr_off[level];
                        let ridx = (level << 14) | usize::from((off >> 1) & 0x3FFF);
                        let byte = self.spriteroms.get(ridx).copied().unwrap_or(0);
                        let pixdata = byte >> (if (off & 1) == 0 { 4 } else { 0 });
                        latched[level] = SPRITE_EXPAND[usize::from(pixdata & 0x0F)] << level;
                        if (pixdata & 0x0C) == 0x04 {
                            lst &= !(1 << level);
                            sprlive &= !(1 << level);
                        }
                        spr_off[level] = if (off & 0x8000) != 0 {
                            off.wrapping_sub(1)
                        } else {
                            off.wrapping_add(1)
                        };
                        spr_frac[level] -= 0x0100_0000;
                    }
                }
            }

            self.collision |=
                pr1116[(((sprbits >> 24) & 7) as usize) | usize::from(slipar_acciar >> 1)];

            if !render_video {
                continue;
            }

            let co = (coch & 0x0F) | (usize::from(self.fbcol & 1) << 4);
            let bacol = usize::from(pr1114[co]) | (usize::from(pr1117[co]) << 8);

            // Foreground character lookup (shifted right by 8 pixels on hardware).
            let foreraw = if x < 8 {
                0usize
            } else {
                let fx = x - 8;
                let code = usize::from(self.vram[ty * 32 + (fx >> 3)]) % num_fg;
                let bit = 7 - (fx & 7);
                let p0 = self.gfx1.get(code * 8 + py).copied().unwrap_or(0);
                let p1 = self.gfx1.get(half_fg + code * 8 + py).copied().unwrap_or(0);
                let pix = usize::from(((p0 >> bit) & 1) | (((p1 >> bit) & 1) << 1));
                ((code >> 2) << 2) | pix
            };
            let forebits = pr1118[foreraw & 0xFF];

            let prio_idx =
                (((sprbits & 0xFE00_0000) >> 25) as usize) | (usize::from(self.fbpla & 7) << 7);
            let priority = usize::from(pr1122[prio_idx & 0x3FF]);

            let mx_idx = (priority & 7)
                | (((sprbits & 0x0100_0000) >> 21) as usize)
                | ((foreraw & 0x80) >> 3)
                | (usize::from(forebits & 0x08) << 2)
                | (usize::from(babit & 7) << 6)
                | (usize::from(self.fbpla & 8) << 6);
            let mx = usize::from(pr1123[mx_idx & 0x3FF] & 0x0F);

            let red = (sprbits & 0xFF)
                | (u32::from(forebits & 1) << 8)
                | (((bacol & 0x001F) as u32) << 9)
                | (1 << 14);
            let grn = ((sprbits >> 8) & 0xFF)
                | (u32::from(forebits & 2) << 7)
                | (((bacol & 0x03E0) as u32) << 4)
                | (1 << 14);
            let blu = ((sprbits >> 16) & 0xFF)
                | (u32::from(forebits & 4) << 6)
                | (((bacol & 0x7C00) as u32) >> 1)
                | (1 << 14);

            let p_off = mx
                | ((((!red >> mx) & 1) as usize) << 4)
                | ((((!grn >> mx) & 1) as usize) << 5)
                | ((((!blu >> mx) & 1) as usize) << 6)
                | (usize::from(self.fbcol & 6) << 6);
            let pen = usize::from(pr1121[p_off & 0x1FF]);
            self.fb.put_pixel_prio(x as i32, y as i32, self.palette.get(pen), 0);
        }
    }

    fn fg_pixel_raw(&self, x: usize, y: usize) -> usize {
        let half_fg = self.gfx1.len() / 2;
        let num_fg = (half_fg / 8).max(1);
        let ty = y >> 3;
        let py = y & 7;
        let code = usize::from(self.vram[(ty * 32 + (x >> 3)) & 0x7FF]) % num_fg;
        let bit = 7 - (x & 7);
        let p0 = self.gfx1.get(code * 8 + py).copied().unwrap_or(0);
        let p1 = self.gfx1.get(half_fg + code * 8 + py).copied().unwrap_or(0);
        let pix = usize::from(((p0 >> bit) & 1) | (((p1 >> bit) & 1) << 1));
        ((code >> 2) << 2) | pix
    }

    fn render_subroc3d_scanline(&mut self, y: usize, render_video: bool) {
        const PLB_END: [u8; 16] = [0, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 2];
        let pr1419 = &self.proms[0x000..0x200];
        let pr1620 = &self.proms[0x200..0x300];
        let pr1449 = &self.proms[0x300..0x500];
        let pr1450 = &self.proms[0x500..0x700];
        let pr1454 = &self.proms[0x920..0x940];

        let mut ve = 0u16;
        let mut lst = 0u8;
        let mut latched = [0u32; 8];
        let mut plb_arr = [0u8; 8];
        let mut spr_off = [0u32; 8];
        let mut spr_frac = [0u32; 8];
        let mut spr_step = [0u32; 8];

        for sprnum in 0..16usize {
            let base = sprnum * 8;
            let level = sprnum & 7;
            let b0 = self.spriteram[base];
            let b1 = self.spriteram[base + 1];
            let mut sum = (y as u32) + u32::from(b0);
            let clo = (sum >> 8) & 1;
            sum += ((y as u32) << 8) + (u32::from(b1) << 8);
            let chi = (sum >> 16) & 1;
            if (clo & (chi ^ 1)) != 0 {
                let xscale = self.spriteram[base + 2] ^ 0xFF;
                let yscale = self.spriteram[base + 3];
                let mut offset = u16::from(self.spriteram[base + 6])
                    | (u16::from(self.spriteram[base + 7]) << 8);
                ve |= 1 << sprnum;
                let po = ((sum & 0xFF) | (u32::from(yscale & 0x08) << 5)) as usize;
                if ((pr1449[po & 0x1FF] >> (yscale & 7)) & 1) == 0 {
                    let rowbytes = u16::from(self.spriteram[base + 4])
                        | (u16::from(self.spriteram[base + 5]) << 8);
                    offset = offset.wrapping_add(rowbytes);
                    self.spriteram[base + 6] = offset as u8;
                    self.spriteram[base + 7] = (offset >> 8) as u8;
                }
                latched[level] = 0;
                plb_arr[level] = 0;
                spr_off[level] = u32::from(offset) << 1;
                spr_frac[level] = 0;
                spr_step[level] = Self::sprite_xscale_params(xscale, 1.2e3, 1.2e3, 220e-12);
            }
        }

        if !render_video {
            return;
        }

        for x in 0..256usize {
            let mut he =
                u16::from(self.sprite_pos[x * 2]) | (u16::from(self.sprite_pos[x * 2 + 1]) << 8);
            he &= ve;
            lst |= (he | (he >> 8)) as u8;

            let fg_x = if !self.subroc_flip {
                x
            } else {
                (usize::from(pr1454[(x >> 3) & 0x1F]) << 3) | (x & 7)
            };
            let foreraw = self.fg_pixel_raw(fg_x & 0xFF, y);
            let forebits = pr1620[foreraw & 0xFF];
            let mplb = (foreraw & 0x80) != 0 || (forebits & 0x0F) == 0;

            let mut sprbits = 0u32;
            let mut plb = 0u8;
            for level in 0..8usize {
                if (lst & (1 << level)) != 0 {
                    sprbits |= latched[level];
                    plb |= plb_arr[level];
                    spr_frac[level] = spr_frac[level].wrapping_add(spr_step[level]);
                    while spr_frac[level] >= 0x0080_0000 {
                        let off = spr_off[level];
                        let ridx = (level << 15) | ((off >> 1) as usize & 0x7FFF);
                        let byte = self.spriteroms.get(ridx).copied().unwrap_or(0);
                        let pixdata = (byte >> (if (off & 1) == 0 { 4 } else { 0 })) & 0x0F;
                        latched[level] = SPRITE_EXPAND[usize::from(pixdata)] << level;
                        plb_arr[level] = (PLB_END[usize::from(pixdata)] & 1) << level;
                        if (PLB_END[usize::from(pixdata)] & 2) != 0 {
                            lst &= !(1 << level);
                        }
                        spr_off[level] = if (off & 0x10000) != 0 {
                            off.wrapping_sub(1)
                        } else {
                            off.wrapping_add(1)
                        };
                        spr_frac[level] -= 0x0080_0000;
                    }
                }
            }

            let mux = if mplb {
                let offs = usize::from(plb ^ 0xFF) | (usize::from(self.subroc_ply & 2) << 7);
                pr1450[offs & 0x1FF] >> ((self.subroc_ply & 1) * 4)
            } else {
                0
            };
            let s = sprbits >> (mux & 7);
            let cd =
                ((s & 1) | (((s >> 8) & 1) << 1) | (((s >> 16) & 1) << 2) | (((s >> 24) & 1) << 3))
                    as u8;
            let finalbits = if (mux & 0x08) != 0 { cd } else { forebits };
            let pal_offs = usize::from(finalbits & 0x0F)
                | (usize::from(mux & 0x08) << 1)
                | (usize::from(self.subroc_col) << 5);
            let pen = usize::from(pr1419[pal_offs & 0x1FF]);
            self.fb.put_pixel_prio(x as i32, y as i32, self.palette.get(pen), 0);
        }
    }

    fn render_buckrog_scanline(&mut self, y: usize, render_video: bool) {
        const PLB_END: [u8; 16] = [0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2];
        let pr5194 = &self.proms[0x000..0x020];
        let pr5196 = &self.proms[0x100..0x300];
        let pr5198 = &self.proms[0x500..0x700];
        let pr5199 = &self.proms[0x700..0xB00];

        let mut ve = 0u16;
        let mut lst = 0u8;
        let mut latched = [0u32; 8];
        let mut plb_arr = [0u8; 8];
        let mut spr_off = [0u32; 8];
        let mut spr_frac = [0u32; 8];
        let mut spr_step = [0u32; 8];

        for sprnum in 0..16usize {
            let base = sprnum * 8;
            let level = sprnum & 7;
            let b0 = self.spriteram[base];
            let b1 = self.spriteram[base + 1];
            let mut sum = (y as u32) + u32::from(b0);
            let clo = (sum >> 8) & 1;
            sum += ((y as u32) << 8) + (u32::from(b1) << 8);
            let chi = (sum >> 16) & 1;
            if (clo & (chi ^ 1)) != 0 {
                let xscale = self.spriteram[base + 2] ^ 0xFF;
                let yscale = self.spriteram[base + 3];
                let mut offset = u16::from(self.spriteram[base + 6])
                    | (u16::from(self.spriteram[base + 7]) << 8);
                ve |= 1 << sprnum;
                let po = ((sum & 0xFF) | (u32::from(yscale & 0x08) << 5)) as usize;
                if ((pr5196[po & 0x1FF] >> (yscale & 7)) & 1) == 0 {
                    let rowbytes = u16::from(self.spriteram[base + 4])
                        | (u16::from(self.spriteram[base + 5]) << 8);
                    offset = offset.wrapping_add(rowbytes);
                    self.spriteram[base + 6] = offset as u8;
                    self.spriteram[base + 7] = (offset >> 8) as u8;
                }
                latched[level] = 0;
                plb_arr[level] = 0;
                spr_off[level] = u32::from(offset) << 1;
                spr_frac[level] = 0;
                spr_step[level] = Self::sprite_xscale_params(xscale, 1.2e3, 820.0, 220e-12);
            }
        }

        if !render_video {
            return;
        }

        let bg_raw =
            self.bgcolorrom.get(y | (usize::from(self.buck_mov & 0x1F) << 8)).copied().unwrap_or(0);
        let bg_pal = usize::from(bg_raw & 0xC0)
            | (usize::from(bg_raw & 0x30) << 4)
            | (usize::from(bg_raw & 0x0F) << 2);

        for x in 0..256usize {
            let mut he =
                u16::from(self.sprite_pos[x * 2]) | (u16::from(self.sprite_pos[x * 2 + 1]) << 8);
            he &= ve;
            lst |= (he | (he >> 8)) as u8;

            let fg_col = ((x >> 3).wrapping_sub(1)) & 0x1F;
            let fg_x = (usize::from(pr5194[fg_col]) << 3) | (x & 7);
            let foreraw = self.fg_pixel_raw(fg_x & 0xFF, y);
            let fg_offs =
                (foreraw & 0x03) | ((foreraw & 0xF8) >> 1) | (usize::from(self.buck_fchg & 3) << 7);
            let forebits = pr5198[fg_offs & 0x1FF];

            let star = self.bitmap_ram[y * 256 + x];

            let mut sprbits = 0u32;
            let mut plb = 0u8;
            for level in 0..8usize {
                if (lst & (1 << level)) != 0 {
                    sprbits |= latched[level];
                    plb |= plb_arr[level];
                    spr_frac[level] = spr_frac[level].wrapping_add(spr_step[level]);
                    while spr_frac[level] >= 0x0080_0000 {
                        let off = spr_off[level];
                        let ridx = (level << 15) | ((off >> 1) as usize & 0x7FFF);
                        let byte = self.spriteroms.get(ridx).copied().unwrap_or(0);
                        let pixdata = (byte >> (if (off & 1) == 0 { 4 } else { 0 })) & 0x0F;
                        latched[level] = SPRITE_EXPAND[usize::from(pixdata)] << level;
                        plb_arr[level] = (PLB_END[usize::from(pixdata)] & 1) << level;
                        if (PLB_END[usize::from(pixdata)] & 2) != 0 {
                            lst &= !(1 << level);
                        }
                        spr_off[level] = if (off & 0x10000) != 0 {
                            off.wrapping_sub(1)
                        } else {
                            off.wrapping_add(1)
                        };
                        spr_frac[level] -= 0x0080_0000;
                    }
                }
            }

            // Lowest set bit of `plb` (matching `countl_zero(bitswap<8>(plb, 0..7))`).
            let mux = if plb == 0 { 0x0Fu8 } else { plb.trailing_zeros() as u8 };
            let s = sprbits >> (mux & 7);
            let cd =
                ((s & 1) | (((s >> 8) & 1) << 1) | (((s >> 16) & 1) << 2) | (((s >> 24) & 1) << 3))
                    as usize;

            let palbits = if (forebits & 0x80) == 0 {
                (usize::from(forebits & 0x3C) << 2)
                    | (usize::from(forebits & 0x06) << 1)
                    | usize::from(forebits & 0x01)
            } else if (mux & 0x08) == 0 {
                let offs = (cd & 0x0F)
                    | (usize::from(mux & 7) << 4)
                    | (usize::from(self.buck_obch & 7) << 7);
                usize::from(pr5199[offs & 0x3FF])
            } else if (forebits & 0x40) == 0 {
                (usize::from(forebits & 0x3C) << 2)
                    | (usize::from(forebits & 0x06) << 1)
                    | usize::from(forebits & 0x01)
            } else if star != 0 {
                0xFF
            } else {
                bg_pal
            };
            self.fb.put_pixel_prio(x as i32, y as i32, self.palette.get(palbits & 0x3FF), 0);
        }
    }
}

struct TurboZ80Bus<'a> {
    board: &'a mut TurboBoard,
}

impl Z80Bus for TurboZ80Bus<'_> {
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        if !self.board.main_opcodes.is_empty()
            && usize::from(address) < self.board.main_opcodes.len()
        {
            return self.board.main_opcodes[usize::from(address)];
        }
        self.read(address, at)
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match self.board.variant {
            SegaClassicVariant::Subroc3d => match address {
                0x0000..=0x9FFF => {
                    self.board.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0xA000..=0xA3FF => self.board.sprite_pos[usize::from(address & 0x3FF)],
                0xA400..=0xA7FF => self.board.spriteram[usize::from(address & 0x3FF)],
                0xA800..=0xAFFF => match address & 3 {
                    0 => self.board.in0_buttons,
                    1 => self.board.in1_buttons,
                    2 => self.board.dsw2,
                    _ => self.board.dsw3,
                },
                0xB000..=0xB7FF => self.board.ram[usize::from(address - 0xB000)],
                0xE000..=0xE7FF => self.board.vram[usize::from(address - 0xE000)],
                0xF800..=0xFFFF => {
                    if (address & 1) == 0 {
                        self.board.dsw1
                    } else {
                        0x00
                    }
                }
                _ => 0xFF,
            },
            SegaClassicVariant::BuckRog => match address {
                0x0000..=0x7FFF => {
                    self.board.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0xC000..=0xC7FF => self.board.vram[usize::from(address - 0xC000)],
                0xC800..=0xCFFF => match address & 3 {
                    0 => self.board.buck_command,
                    1 => self.board.buck_mov,
                    2 => {
                        let obf_n = if self.board.sub_irq_pending { 0x00 } else { 0x80 };
                        let intr = if self.board.sub_irq_pending { 0x00 } else { 0x08 };
                        obf_n | intr | (self.board.buck_fchg & 0x07)
                    }
                    _ => 0xFF,
                },
                0xD800..=0xDFFF => {
                    if (address & 1) == 0 {
                        self.board.dsw1
                    } else {
                        0x00
                    }
                }
                0xE000..=0xE3FF => self.board.sprite_pos[usize::from(address & 0x3FF)],
                0xE400..=0xE7FF => self.board.spriteram[usize::from(address & 0x3FF)],
                0xE800..=0xEFFF => match address & 3 {
                    0 => self.board.in0_buttons,
                    1 => self.board.in1_buttons,
                    2 => {
                        bitswap4(self.board.dsw1, 6, 4, 3, 0)
                            | (bitswap4(self.board.dsw2, 6, 4, 3, 0) << 4)
                    }
                    _ => {
                        bitswap4(self.board.dsw1, 7, 5, 2, 1)
                            | (bitswap4(self.board.dsw2, 7, 5, 2, 1) << 4)
                    }
                },
                0xF800..=0xFFFF => self.board.ram[usize::from(address - 0xF800)],
                _ => 0xFF,
            },
            _ => match address {
                0x0000..=0x9FFF => {
                    self.board.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0xA000..=0xA7FF => {
                    let off = usize::from((address & 0x07) | ((address & 0xF0) >> 1));
                    self.board.spriteram[off]
                }
                0xB000..=0xB7FF => self.board.sprite_pos[usize::from(address & 0x3FF)],
                0xE000..=0xE7FF => self.board.vram[usize::from(address - 0xE000)],
                0xF000..=0xF7FF => self.board.ram[usize::from(address - 0xF000)],
                0xFB00..=0xFBFF => match address & 3 {
                    0 => self.board.wheel_pos.wrapping_sub(self.board.last_analog),
                    1 => self.board.dsw2,
                    _ => 0xFF,
                },
                0xFC00..=0xFCFF => {
                    if (address & 1) == 0 {
                        self.board.dsw1
                    } else {
                        0x00
                    }
                }
                0xFD00..=0xFDFF => self.board.read_in0(),
                0xFE00..=0xFEFF => (self.board.dsw3 & 0xF0) | (self.board.collision & 0x0F),
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match self.board.variant {
            SegaClassicVariant::Subroc3d => match address {
                0xA000..=0xA3FF => self.board.sprite_pos[usize::from(address & 0x3FF)] = value,
                0xA400..=0xA7FF => self.board.spriteram[usize::from(address & 0x3FF)] = value,
                0xB000..=0xB7FF => self.board.ram[usize::from(address - 0xB000)] = value,
                0xE000..=0xE7FF => self.board.vram[usize::from(address - 0xE000)] = value,
                0xE800..=0xEFFF => {
                    if let Some((p, v)) = self.board.ppi[0].write((address & 3) as u8, value) {
                        match p {
                            0 => self.board.subroc_ply = v & 0x0F,
                            1 => self.board.subroc_flip = (v & 0x10) != 0,
                            _ => self.board.subroc_col = v & 0x0F,
                        }
                    }
                }
                0xF000..=0xF7FF => {
                    let _ = self.board.ppi[1].write((address & 3) as u8, value);
                }
                0xF800..=0xFFFF if (address & 1) != 0 => {
                    self.board.i8279_cmd = value;
                }
                _ => {}
            },
            SegaClassicVariant::BuckRog => match address {
                0xC000..=0xC7FF => self.board.vram[usize::from(address - 0xC000)] = value,
                0xC800..=0xCFFF => {
                    if let Some((p, v)) = self.board.ppi[0].write((address & 3) as u8, value) {
                        match p {
                            0 => {
                                self.board.buck_command = v;
                                self.board.sub_irq_pending = true;
                            }
                            1 => self.board.buck_mov = v & 0x3F,
                            _ => {
                                self.board.buck_fchg = v & 0x07;
                                if (self.board.ppi[0].ctrl & 0x60) == 0 {
                                    self.board.sub_irq_pending = (v & 0x80) == 0;
                                }
                            }
                        }
                    }
                }
                0xD000..=0xD7FF => {
                    if let Some((2, v)) = self.board.ppi[1].write((address & 3) as u8, value) {
                        self.board.buck_obch = v & 0x07;
                    }
                }
                0xD800..=0xDFFF if (address & 1) != 0 => {
                    self.board.i8279_cmd = value;
                }
                0xE000..=0xE3FF => self.board.sprite_pos[usize::from(address & 0x3FF)] = value,
                0xE400..=0xE7FF => self.board.spriteram[usize::from(address & 0x3FF)] = value,
                0xF800..=0xFFFF => self.board.ram[usize::from(address - 0xF800)] = value,
                _ => {}
            },
            _ => match address {
                0xA000..=0xA7FF => {
                    let off = usize::from((address & 0x07) | ((address & 0xF0) >> 1));
                    self.board.spriteram[off] = value;
                }
                0xB000..=0xB7FF => self.board.sprite_pos[usize::from(address & 0x3FF)] = value,
                0xB800..=0xBFFF => self.board.last_analog = self.board.wheel_pos,
                0xE000..=0xE7FF => self.board.vram[usize::from(address - 0xE000)] = value,
                0xE800..=0xEFFF => self.board.collision = 0,
                0xF000..=0xF7FF => self.board.ram[usize::from(address - 0xF000)] = value,
                0xF800..=0xF8FF => {
                    if let Some((p, v)) = self.board.ppi[0].write((address & 3) as u8, value) {
                        match p {
                            0 => self.board.opa = v,
                            1 => self.board.opb = v,
                            _ => self.board.opc = v,
                        }
                    }
                }
                0xF900..=0xF9FF => {
                    if let Some((p, v)) = self.board.ppi[1].write((address & 3) as u8, value) {
                        match p {
                            0 => self.board.ipa = v,
                            1 => self.board.ipb = v,
                            _ => self.board.ipc = v,
                        }
                    }
                }
                0xFA00..=0xFAFF => {
                    if let Some((p, v)) = self.board.ppi[2].write((address & 3) as u8, value) {
                        match p {
                            0 => self.board.sfx.write_a(v),
                            1 => self.board.sfx.write_b(v),
                            _ => self.board.sfx.write_c(v),
                        }
                    }
                }
                0xFB00..=0xFBFF => {
                    if let Some((2, v)) = self.board.ppi[3].write((address & 3) as u8, value) {
                        self.board.fbpla = v & 0x0F;
                        self.board.fbcol = (v >> 4) & 0x07;
                    }
                }
                0xFC00..=0xFCFF if (address & 1) != 0 => {
                    self.board.i8279_cmd = value;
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
        self.board.irq_pending
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.board.irq_pending = false;
        0xFF
    }
}

struct BuckSubZ80Bus<'a> {
    board: &'a mut TurboBoard,
}

impl Z80Bus for BuckSubZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x1FFF => {
                self.board.sub_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0xE000..=0xFFFF => self.board.sub_ram[usize::from(address & 0x7FF)],
            _ => 0xFF,
        }
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x0000..=0xDFFF => self.board.bitmap_ram[usize::from(address)] = value & 1,
            0xE000..=0xFFFF => self.board.sub_ram[usize::from(address & 0x7FF)] = value,
        }
    }
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        self.board.sub_irq_pending = false;
        self.board.buck_command
    }
    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.board.sub_irq_pending
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        0xFF
    }
}

impl ArcadeDriver for TurboBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }
    fn hardware_summary(&self) -> String {
        match self.variant {
            SegaClassicVariant::Subroc3d => "Sega SubRoc-3D (Z80-3D Hardware)".to_owned(),
            SegaClassicVariant::BuckRog => {
                "Sega Buck Rogers: Planet of Zoom (Z80-3D Hardware)".to_owned()
            }
            _ => "Sega Turbo (Z80 5 MHz + PROM Road/Sprite Rasterizer + Discrete Racing SFX)"
                .to_owned(),
        }
    }
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let z80_per_line = (320 * speed_pct) / 100; // 19.968 MHz / 4 = 4.992 MHz, 320 pixels/line, 264 lines
        let out_samples = ((f64::from(DEFAULT_SAMPLE_RATE) / self.desc.screen.refresh_hz).round()
            as usize)
            .max(1);
        self.audio_buf.clear();

        for line in 0..264usize {
            if line == 224 {
                self.irq_pending = true;
            }
            if self.variant == SegaClassicVariant::BuckRog {
                let slice = (z80_per_line / 4).max(1);
                for _ in 0..4 {
                    let target = self.z80.cycles() + slice;
                    let mut z80 = self.z80;
                    let mut bus = TurboZ80Bus { board: self };
                    z80.run(&mut bus, target);
                    self.z80 = z80;

                    let starget = self.sub_z80.cycles() + slice;
                    let mut sz = self.sub_z80;
                    let mut sbus = BuckSubZ80Bus { board: self };
                    sz.run(&mut sbus, starget);
                    self.sub_z80 = sz;
                }
            } else {
                let target = self.z80.cycles() + z80_per_line;
                let mut z80 = self.z80;
                let mut bus = TurboZ80Bus { board: self };
                z80.run(&mut bus, target);
                self.z80 = z80;
            }

            if line < 224 {
                match self.variant {
                    SegaClassicVariant::Subroc3d => {
                        self.render_subroc3d_scanline(line, render_video)
                    }
                    SegaClassicVariant::BuckRog => self.render_buckrog_scanline(line, render_video),
                    _ => self.render_turbo_scanline(line, render_video),
                }
            }

            if render_audio && self.variant == SegaClassicVariant::Turbo {
                let s_start = (line * out_samples) / 264;
                let s_end = ((line + 1) * out_samples) / 264;
                for _ in s_start..s_end {
                    self.audio_buf.push(self.sfx.step_sample());
                }
            }
        }

        if render_audio {
            self.mixer.begin_frame(out_samples);
            if self.variant == SegaClassicVariant::Turbo {
                self.mixer.mix_mono(&self.audio_buf, 256);
            }
            let _ = self.mixer.finish_frame(false);
        }
    }
    fn reset(&mut self) {
        self.z80 = crate::z80::power_on();
        self.sub_z80 = crate::z80::power_on();
        self.ppi = [Ppi8255::default(), Ppi8255::default(), Ppi8255::default(), Ppi8255::default()];
        self.sfx = TurboDiscreteAudio::default();
        self.ram.fill(0);
        self.sub_ram.fill(0);
        self.bitmap_ram.fill(0);
        self.vram.fill(0);
        self.spriteram.fill(0);
        self.sprite_pos.fill(0);
        self.opa = 0;
        self.opb = 0;
        self.opc = 0;
        self.ipa = 0;
        self.ipb = 0;
        self.ipc = 0;
        self.fbpla = 0;
        self.fbcol = 0;
        self.collision = 0;
        self.subroc_ply = 0;
        self.subroc_col = 0;
        self.subroc_flip = false;
        self.buck_fchg = 0;
        self.buck_mov = 0;
        self.buck_obch = 0;
        self.buck_command = 0;
        self.wheel_pos = 0;
        self.last_analog = 0;
        self.pedal_val = 0;
        self.gear_high = false;
        self.prev_gear_btn = false;
        self.i8279_cmd = 0;
        self.irq_pending = false;
        self.sub_irq_pending = false;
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
        match self.variant {
            SegaClassicVariant::Subroc3d => {
                self.dsw1 = 0x00;
                self.dsw2 = 0x40;
                self.dsw3 = if config.free_play { 0xAF } else { 0xBF };
            }
            SegaClassicVariant::BuckRog => {
                self.dsw1 = 0xC0;
                self.dsw2 = 0x92;
                self.dsw3 = 0x00;
            }
            _ => {
                self.dsw1 = 0xFB;
                self.dsw2 = 0xFF;
                self.dsw3 = 0x30;
            }
        }
    }
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TURB", 2, |io, v| {
            self.z80.state(io);
            for p in &mut self.ppi {
                p.state(io);
            }
            self.sfx.state(io);
            self.ram.state(io);
            self.vram.state(io);
            self.spriteram.state(io);
            self.sprite_pos.state(io);
            self.opa.state(io);
            self.opb.state(io);
            self.opc.state(io);
            self.ipa.state(io);
            self.ipb.state(io);
            self.ipc.state(io);
            self.fbpla.state(io);
            self.fbcol.state(io);
            self.collision.state(io);
            self.wheel_pos.state(io);
            self.last_analog.state(io);
            self.pedal_val.state(io);
            self.gear_high.state(io);
            self.prev_gear_btn.state(io);
            self.i8279_cmd.state(io);
            self.irq_pending.state(io);
            self.mixer.state(io);
            if v >= 2 {
                self.sub_z80.state(io);
                self.sub_ram.state(io);
                self.bitmap_ram.state(io);
                self.subroc_ply.state(io);
                self.subroc_col.state(io);
                self.subroc_flip.state(io);
                self.buck_fchg.state(io);
                self.buck_mov.state(io);
                self.buck_obch.state(io);
                self.buck_command.state(io);
                self.sub_irq_pending.state(io);
            }
        });
    }
    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}

/// Instantiates a Sega Vic Dual board driver.
pub fn create_vicdual(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(VicDualBoard::new(rom_set, config)?))
}

/// Instantiates a Sega Zaxxon / Congo Bongo board driver.
pub fn create_zaxxon(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ZaxxonBoard::new(rom_set, config)?))
}

/// Instantiates a Sega Turbo / SubRoc-3D / Buck Rogers board driver.
pub fn create_turbo(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(TurboBoard::new(rom_set, config)?))
}
