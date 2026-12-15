//! Nintendo Donkey Kong (TKG-04 / `dkong2b`) arcade board driver.
//!
//! Hardware summary (based on Nintendo TKG-04 schematics and audited MAME `mame0289`
//! `src/mame/nintendo/dkong.cpp`, `dkong_v.cpp`, `dkong_a.cpp`):
//! - Main CPU: Zilog Z80 at 3.072 MHz (`61.44 MHz / 20`, 50,688 T-states/frame).
//! - Sound CPU: Intel 8035 / MB8884 MCS-48 MCU at 6.0 MHz (`400,000` machine
//!   cycles/s, 6,600 machine cycles/frame), driving an 8-bit DAC (with P2.7 RC
//!   decay and Sallen-Key low-pass filter) plus discrete Walk, Jump, and Stomp SFX.
//! - DMA: Intel 8257 DMA controller (`$7800-$780F`, triggered by `$7D85`) copying
//!   OAM data from work RAM (`$6900`) into sprite RAM (`$7000-$73FF`).
//! - Video: 256x224 native raster (`384x264` total @ `60.606 Hz`, `Rotate270`),
//!   32x32 2bpp planar tilemap (`gfx1`) with column-band color PROM (`v-5e.bpr`),
//!   128 16x16 2bpp planar sprites (`gfx2`, 16 sprites/scanline limit, horizontal
//!   wraparound), and dual 256x4 inverted resistor-network palette PROMs
//!   (`c-2k.bpr`, `c-2j.bpr`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_mcs48::{Bus as Mcs48Bus, Cpu as Mcs48Cpu, Model as Mcs48Model};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Donkey Kong hardware.
pub const DRIVER_ID: &str = "dkong";

/// Visible native framebuffer width (unrotated).
const SCREEN_W: u32 = 256;
/// Visible native framebuffer height (unrotated).
const SCREEN_H: u32 = 224;
/// Total scanlines per frame (`248..=511` on hardware counter).
const VTOTAL: usize = 264;
/// First visible scanline (`VBEND`).
const VBEND: usize = 16;
/// First VBlank scanline (`VBSTART`), where VBlank NMI triggers.
const VBSTART: usize = 240;
/// Z80 T-states per scanline (`3_072_000 / (6_144_000 / 384) = 192`).
const Z80_CYCLES_PER_LINE: u64 = 192;
/// I8035 machine cycles per scanline (`400_000 / 16_000 = 25`, exact `6_600` per frame).
const MCU_CYCLES_PER_LINE: u64 = 25;
/// Exact pixel clocks per frame (`384 * 264`).
const FRAME_PIXELS: u64 = 101_376;
/// Pixel clock frequency in Hz (`61.44 MHz / 10`).
const PIXEL_CLOCK_HZ: u64 = 6_144_000;

/// Intel 8257 DMA controller state (minimal deterministic model for DK sprite DMA).
#[derive(Clone, Debug, Default)]
struct Dma8257 {
    addr: [u16; 4],
    count: [u16; 4],
    mode: u8,
    status: u8,
    flip_flop: bool,
}

impl Dma8257 {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn read(&mut self, reg: u8) -> u8 {
        match reg & 0x0F {
            8 => {
                let s = self.status;
                self.status &= 0xF0;
                s
            }
            r @ 0..=7 => {
                let ch = usize::from(r >> 1);
                let val = if (r & 1) == 0 { self.addr[ch] } else { self.count[ch] };
                let byte = if self.flip_flop { (val >> 8) as u8 } else { val as u8 };
                self.flip_flop = !self.flip_flop;
                byte
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, reg: u8, val: u8) {
        match reg & 0x0F {
            8 => {
                self.mode = val;
                self.flip_flop = false;
            }
            r @ 0..=7 => {
                let ch = usize::from(r >> 1);
                let target = if (r & 1) == 0 { &mut self.addr[ch] } else { &mut self.count[ch] };
                if self.flip_flop {
                    *target = (*target & 0x00FF) | (u16::from(val) << 8);
                } else {
                    *target = (*target & 0xFF00) | u16::from(val);
                }
                self.flip_flop = !self.flip_flop;
            }
            _ => {}
        }
    }
}

impl Stateful for Dma8257 {
    fn state(&mut self, io: &mut StateIo) {
        self.addr.state(io);
        self.count.state(io);
        self.mode.state(io);
        self.status.state(io);
        self.flip_flop.state(io);
    }
}

/// Discrete analog SFX + I8035 DAC filter state (deterministic fixed-point / float-free).
#[derive(Clone, Debug)]
struct DkongAudioState {
    /// Last 8-bit unsigned sample written to I8035 Port 1.
    dac_value: u8,
    /// P2.7 discharge line (`true` = decay active, `false` = full amplitude).
    decay_active: bool,
    /// Q15 envelope level for the DAC decay circuit (`0..=32768`).
    dac_env_q15: i32,
    /// Single-pole low-pass filter state (~1.9 kHz Sallen-Key approximation) for DAC.
    dac_lp: i32,
    /// Discrete Walk (sound0) trigger latch and envelope/phase.
    walk_prev: bool,
    walk_env: i32,
    walk_phase: u32,
    walk_freq: u32,
    /// Discrete Jump (sound1) trigger latch and VCO sweep state.
    jump_prev: bool,
    jump_env: i32,
    jump_phase: u32,
    jump_freq: u32,
    /// Discrete Stomp/Boom (sound2) trigger latch, envelope, and 24-bit LFSR.
    stomp_prev: bool,
    stomp_env: i32,
    lfsr: u32,
    lfsr_div: u8,
    stomp_lp: i32,
    /// Fractional sample rate accumulator (exact `44_100 / 60.606` samples per frame).
    sample_frac: u64,
}

impl Default for DkongAudioState {
    fn default() -> Self {
        Self {
            dac_value: 0x80,
            decay_active: false,
            dac_env_q15: 32_768,
            dac_lp: 0,
            walk_prev: false,
            walk_env: 0,
            walk_phase: 0,
            walk_freq: 140,
            jump_prev: false,
            jump_env: 0,
            jump_phase: 0,
            jump_freq: 260,
            stomp_prev: false,
            stomp_env: 0,
            lfsr: 0x0055_AA55,
            lfsr_div: 0,
            stomp_lp: 0,
            sample_frac: 0,
        }
    }
}

impl DkongAudioState {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn update_triggers(&mut self, latch_6h: u8) {
        let walk = (latch_6h & 0x01) != 0;
        let jump = (latch_6h & 0x02) != 0;
        let stomp = (latch_6h & 0x04) != 0;

        if walk && !self.walk_prev {
            self.walk_env = 22_000;
            self.walk_freq = 165;
            self.walk_phase = 0;
        }
        self.walk_prev = walk;

        if jump && !self.jump_prev {
            self.jump_env = 28_000;
            self.jump_freq = 240;
            self.jump_phase = 0;
        }
        self.jump_prev = jump;

        if stomp && !self.stomp_prev {
            self.stomp_env = 30_000;
        }
        self.stomp_prev = stomp;
    }

    /// Generates one mono 16-bit sample at `44_100` Hz.
    fn next_sample(&mut self) -> i16 {
        // 1. I8035 8-bit DAC with P2.7 RC decay (R20=10k, C32=10uF -> tau = 100ms).
        if self.decay_active {
            // Decay ~0.023% per sample (~100ms time constant at 44.1 kHz).
            self.dac_env_q15 = (self.dac_env_q15 * 4_409) / 4_410;
        } else {
            self.dac_env_q15 = 32_768;
        }
        let dac_centered = (i32::from(self.dac_value) - 128) * 140;
        let dac_scaled = (dac_centered * self.dac_env_q15) >> 15;
        // Single-pole low-pass (~1.9 kHz cutoff at 44.1 kHz: alpha ~= 0.24 = 61/256).
        self.dac_lp += ((dac_scaled - self.dac_lp) * 61) >> 8;

        // 2. Walk discrete SFX (short low thud ~80ms).
        let walk_out = if self.walk_env > 16 {
            let step = ((u64::from(self.walk_freq) << 32) / u64::from(DEFAULT_SAMPLE_RATE)) as u32;
            self.walk_phase = self.walk_phase.wrapping_add(step);
            let sq = if (self.walk_phase & 0x8000_0000) != 0 {
                self.walk_env >> 2
            } else {
                -(self.walk_env >> 2)
            };
            self.walk_env = (self.walk_env * 2_040) >> 11;
            if self.walk_freq > 95 {
                self.walk_freq -= 1;
            }
            sq
        } else {
            self.walk_env = 0;
            0
        };

        // 3. Jump discrete SFX (rising 555 VCO sweep ~220ms).
        let jump_out = if self.jump_env > 16 {
            let step = ((u64::from(self.jump_freq) << 32) / u64::from(DEFAULT_SAMPLE_RATE)) as u32;
            self.jump_phase = self.jump_phase.wrapping_add(step);
            let sq = if (self.jump_phase & 0x8000_0000) != 0 {
                self.jump_env >> 2
            } else {
                -(self.jump_env >> 2)
            };
            self.jump_env = (self.jump_env * 4_091) >> 12;
            if self.jump_freq < 720 && (self.jump_phase & 0x03) == 0 {
                self.jump_freq += 1;
            }
            sq
        } else {
            self.jump_env = 0;
            0
        };

        // 4. Stomp discrete SFX (24-bit LFSR clocked at ~4 kHz through RC low-pass).
        self.lfsr_div = self.lfsr_div.wrapping_add(1);
        if self.lfsr_div >= 11 {
            self.lfsr_div = 0;
            let bit = ((self.lfsr >> 10) ^ (self.lfsr >> 23)) & 1;
            self.lfsr = ((self.lfsr << 1) | (bit ^ 1)) & 0x00FF_FFFF;
        }
        let stomp_out = if self.stomp_env > 16 {
            let noise =
                if (self.lfsr & 1) != 0 { self.stomp_env >> 2 } else { -(self.stomp_env >> 2) };
            self.stomp_lp += ((noise - self.stomp_lp) * 40) >> 8;
            self.stomp_env = (self.stomp_env * 4_092) >> 12;
            self.stomp_lp
        } else {
            self.stomp_env = 0;
            self.stomp_lp = (self.stomp_lp * 240) >> 8;
            self.stomp_lp
        };

        (self.dac_lp + walk_out + jump_out + stomp_out).clamp(-32_768, 32_767) as i16
    }
}

impl Stateful for DkongAudioState {
    fn state(&mut self, io: &mut StateIo) {
        self.dac_value.state(io);
        self.decay_active.state(io);
        self.dac_env_q15.state(io);
        self.dac_lp.state(io);
        self.walk_prev.state(io);
        self.walk_env.state(io);
        self.walk_phase.state(io);
        self.walk_freq.state(io);
        self.jump_prev.state(io);
        self.jump_env.state(io);
        self.jump_phase.state(io);
        self.jump_freq.state(io);
        self.stomp_prev.state(io);
        self.stomp_env.state(io);
        self.lfsr.state(io);
        self.lfsr_div.state(io);
        self.stomp_lp.state(io);
        self.sample_frac.state(io);
    }
}

/// Shared hardware bus state accessed by both the main Z80 and sound I8035 CPUs.
struct DkongHw {
    main_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    work_ram: [u8; 0x0C00],
    sprite_ram: [u8; 0x0400],
    video_ram: [u8; 0x0400],
    dma: Dma8257,
    /// `ls175.3d` sound command latch written by Z80 at `$7C00`.
    sound_cmd: u8,
    /// `ls259.6h` 8-bit addressable sound/trigger latch (`$7D00-$7D07`).
    latch_6h: u8,
    /// Virtual Port 2 latch written by I8035 (`OUTL P2, A`).
    vp2: u8,
    /// External interrupt line to I8035 (`$7D80` write).
    sound_irq: bool,
    /// VBlank NMI enable mask (`$7D84` write).
    nmi_mask: bool,
    /// Screen flip (`$7D82` write).
    flip_screen: bool,
    /// Active 512-byte sprite RAM bank (`$7D83` write).
    sprite_bank: u8,
    /// 2-bit palette bank (`$7D86-$7D87` writes).
    palette_bank: u8,
    /// Active input snapshot for the current frame.
    in0: u8,
    in1: u8,
    in2_base: u8,
    dsw0: u8,
    audio: DkongAudioState,
}

impl DkongHw {
    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.sprite_ram.fill(0);
        self.video_ram.fill(0);
        self.dma.reset();
        self.sound_cmd = 0;
        self.latch_6h = 0;
        self.vp2 = 0xFF;
        self.sound_irq = false;
        self.nmi_mask = false;
        self.flip_screen = false;
        self.sprite_bank = 0;
        self.palette_bank = 0;
        self.audio.reset();
    }

    fn read_mem(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x4FFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x6000..=0x6BFF => self.work_ram[usize::from(addr - 0x6000)],
            0x7000..=0x73FF => self.sprite_ram[usize::from(addr - 0x7000)],
            0x7400..=0x77FF => self.video_ram[usize::from(addr - 0x7400)],
            0x7800..=0x780F => self.dma.read((addr & 0x0F) as u8),
            0x7C00 => self.in0,
            0x7C80 => self.in1,
            0x7D00 => {
                // Bit 6 is inverted P2.4 from the I8035 sound MCU.
                let mcu_status = if (self.vp2 & 0x10) == 0 { 0x40 } else { 0x00 };
                (self.in2_base & !0x40) | mcu_status
            }
            0x7D80 => self.dsw0,
            _ => 0xFF,
        }
    }

    fn write_mem(&mut self, addr: u16, val: u8) {
        match addr {
            0x6000..=0x6BFF => self.work_ram[usize::from(addr - 0x6000)] = val,
            0x7000..=0x73FF => self.sprite_ram[usize::from(addr - 0x7000)] = val,
            0x7400..=0x77FF => self.video_ram[usize::from(addr - 0x7400)] = val,
            0x7800..=0x780F => self.dma.write((addr & 0x0F) as u8, val),
            0x7C00 => {
                self.sound_cmd = val & 0x0F;
            }
            0x7D00..=0x7D07 => {
                let bit = (addr & 0x07) as u8;
                if (val & 1) != 0 {
                    self.latch_6h |= 1 << bit;
                } else {
                    self.latch_6h &= !(1 << bit);
                }
                self.audio.update_triggers(self.latch_6h);
            }
            0x7D80 => {
                self.sound_irq = val != 0;
            }
            0x7D82 => {
                self.flip_screen = (val & 1) != 0;
            }
            0x7D83 => {
                self.sprite_bank = val & 1;
            }
            0x7D84 => {
                self.nmi_mask = (val & 1) != 0;
            }
            0x7D85 => {
                if (val & 1) != 0 && (self.dma.mode & 0x03) == 0x03 {
                    self.run_sprite_dma();
                }
            }
            0x7D86 => {
                if (val & 1) != 0 {
                    self.palette_bank |= 1;
                } else {
                    self.palette_bank &= !1;
                }
            }
            0x7D87 => {
                if (val & 1) != 0 {
                    self.palette_bank |= 2;
                } else {
                    self.palette_bank &= !2;
                }
            }
            _ => {}
        }
    }

    fn run_sprite_dma(&mut self) {
        let count = usize::from(self.dma.count[0] & 0x3FFF)
            .min(usize::from(self.dma.count[1] & 0x3FFF))
            .saturating_add(1)
            .min(0x0400);
        let mut src = self.dma.addr[0];
        let mut dst = self.dma.addr[1];
        for _ in 0..count {
            let byte = self.read_mem(src);
            self.write_mem(dst, byte);
            src = src.wrapping_add(1);
            dst = dst.wrapping_add(1);
        }
        self.dma.addr[0] = src;
        self.dma.addr[1] = dst;
        self.dma.status |= 0x03;
    }

    fn dkong_tune_r(&self, offset: u8) -> u8 {
        let page = self.vp2 & 0x47;
        if (page & 0x40) != 0 {
            // `ls175.3d` has xorvalue 0x0F and maskout 0xF0.
            (self.sound_cmd ^ 0x0F) & 0x0F
        } else {
            let idx = 0x1000 + usize::from(page & 7) * 256 + usize::from(offset);
            self.sound_rom.get(idx).copied().unwrap_or(0xFF)
        }
    }
}

impl Z80Bus for DkongHw {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.read_mem(address)
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.write_mem(address, value);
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

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }
}

impl Mcs48Bus for DkongHw {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.sound_rom.get(usize::from(address & 0x0FFF)).copied().unwrap_or(0x00)
    }

    fn read_external(&mut self, address: u8, _at: u64) -> u8 {
        self.dkong_tune_r(address)
    }

    fn bus_input(&mut self, _at: u64) -> u8 {
        self.dkong_tune_r(0)
    }

    fn input(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        if port == 2 {
            // Bit 5 is inverted `latch_6h` bit 3 (`vp2` xorvalue 0x20).
            let bit5 = if (self.latch_6h & 0x08) == 0 { 0x20 } else { 0x00 };
            (self.vp2 & !0x20) | bit5
        } else {
            latch
        }
    }

    fn output(&mut self, port: u8, value: u8, _at: u64) {
        if port == 1 {
            self.audio.dac_value = value;
        } else if port == 2 {
            self.vp2 = value;
            self.audio.decay_active = (value & 0x80) == 0;
        }
    }

    fn t0(&mut self, _at: u64) -> bool {
        // Inverted `latch_6h` bit 5 (`bit5_q_r`).
        (self.latch_6h & 0x20) == 0
    }

    fn t1(&mut self, _at: u64) -> bool {
        // Inverted `latch_6h` bit 4 (`bit4_q_r`).
        (self.latch_6h & 0x10) == 0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.sound_irq
    }
}

/// Nintendo Donkey Kong (TKG-04) arcade board driver.
pub struct DkongBoard {
    desc: &'static RomSetDesc,
    z80: Z80Cpu,
    mcu: Mcs48Cpu,
    hw: DkongHw,
    /// Pre-decoded 8x8 2bpp tiles (`256 * 64` bytes).
    tiles: Vec<u8>,
    /// Pre-decoded 16x16 2bpp sprites (`128 * 256` bytes).
    sprites: Vec<u8>,
    /// 256-byte character color-band PROM (`v-5e.bpr`).
    color_codes: [u8; 256],
    palette: Palette,
    fb: Framebuffer,
    mixer: AudioMixer,
    mono_buf: Vec<i16>,
    config: DriverConfig,
}

impl DkongBoard {
    /// Creates a new Donkey Kong board instance from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`, `soundcpu`, `gfx1`,
    /// `gfx2`, `proms`) are absent or too small.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let sound_rom = rom_set.require_region("soundcpu")?.to_vec();
        let gfx1 = rom_set.require_region("gfx1")?;
        let gfx2 = rom_set.require_region("gfx2")?;
        let proms = rom_set.require_region("proms")?;
        if gfx1.len() < 0x1000 || gfx2.len() < 0x2000 || proms.len() < 0x0300 {
            return Err(format!(
                "ROM set '{}' has truncated graphics or PROM regions",
                rom_set.desc.shortname
            ));
        }

        // Decode 256 8x8 2bpp planar tiles (`gfx_8x8x2_planar`: plane1 = 0x800, plane0 = 0x000).
        let mut tiles = vec![0u8; 256 * 64];
        for code in 0..256usize {
            let dst = code * 64;
            for row in 0..8usize {
                let b0 = gfx1[code * 8 + row];
                let b1 = gfx1[0x0800 + code * 8 + row];
                for col in 0..8usize {
                    let shift = 7 - col;
                    let pen = (((b1 >> shift) & 1) << 1) | ((b0 >> shift) & 1);
                    tiles[dst + row * 8 + col] = pen;
                }
            }
        }

        // Decode 128 16x16 2bpp planar sprites (`planes = {0x1000, 0x0000}`, right half at +0x800).
        let mut sprites = vec![0u8; 128 * 256];
        for code in 0..128usize {
            let dst = code * 256;
            for row in 0..16usize {
                let l0 = gfx2[code * 16 + row];
                let r0 = gfx2[0x0800 + code * 16 + row];
                let l1 = gfx2[0x1000 + code * 16 + row];
                let r1 = gfx2[0x1800 + code * 16 + row];
                for col in 0..8usize {
                    let shift = 7 - col;
                    sprites[dst + row * 16 + col] =
                        (((l1 >> shift) & 1) << 1) | ((l0 >> shift) & 1);
                    sprites[dst + row * 16 + 8 + col] =
                        (((r1 >> shift) & 1) << 1) | ((r0 >> shift) & 1);
                }
            }
        }

        // Decode Nintendo TKG-04 inverted open-collector resistor-network palette PROMs.
        let mut palette = Palette::new(256);
        for i in 0..256usize {
            if (i & 0x03) == 0 {
                // NOR gate tri-states PROM outputs -> pure black background.
                palette.set_rgb(i, 0, 0, 0);
                continue;
            }
            let lo = proms[i];
            let hi = proms[256 + i];
            let r_raw = (hi >> 1) & 0x07;
            let g_raw = ((hi << 2) & 0x04) | ((lo >> 2) & 0x03);
            let b_raw = lo & 0x03;

            // Sanyo EZV20 monitor inverts RGB inputs; weights match 1k / 470 / 220 ohm (R, G)
            // and 470 / 220 ohm (B).
            let r_bits = (!r_raw) & 0x07;
            let g_bits = (!g_raw) & 0x07;
            let b_bits = (!b_raw) & 0x03;
            let r = 0x21 * (r_bits & 1) + 0x47 * ((r_bits >> 1) & 1) + 0x97 * ((r_bits >> 2) & 1);
            let g = 0x21 * (g_bits & 1) + 0x47 * ((g_bits >> 1) & 1) + 0x97 * ((g_bits >> 2) & 1);
            let b = 81 * (b_bits & 1) + 174 * ((b_bits >> 1) & 1);
            palette.set_rgb(i, r, g, b);
        }

        let mut color_codes = [0u8; 256];
        color_codes.copy_from_slice(&proms[0x200..0x300]);

        let mut board = Self {
            desc: rom_set.desc,
            z80: Z80Cpu::new(),
            mcu: Mcs48Cpu::new(Mcs48Model::I8048),
            hw: DkongHw {
                main_rom,
                sound_rom,
                work_ram: [0; 0x0C00],
                sprite_ram: [0; 0x0400],
                video_ram: [0; 0x0400],
                dma: Dma8257::default(),
                sound_cmd: 0,
                latch_6h: 0,
                vp2: 0xFF,
                sound_irq: false,
                nmi_mask: false,
                flip_screen: false,
                sprite_bank: 0,
                palette_bank: 0,
                in0: 0,
                in1: 0,
                in2_base: 0,
                dsw0: 0x80,
                audio: DkongAudioState::default(),
            },
            tiles,
            sprites,
            color_codes,
            palette,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            mono_buf: Vec::with_capacity(800),
            config: *config,
        };
        board.reset();
        Ok(board)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut in0 = 0u8;
        if p1.has(ArcadePad::RIGHT) {
            in0 |= 0x01;
        }
        if p1.has(ArcadePad::LEFT) {
            in0 |= 0x02;
        }
        if p1.has(ArcadePad::UP) {
            in0 |= 0x04;
        }
        if p1.has(ArcadePad::DOWN) {
            in0 |= 0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            in0 |= 0x10;
        }
        self.hw.in0 = in0;

        let mut in1 = 0u8;
        if p2.has(ArcadePad::RIGHT) {
            in1 |= 0x01;
        }
        if p2.has(ArcadePad::LEFT) {
            in1 |= 0x02;
        }
        if p2.has(ArcadePad::UP) {
            in1 |= 0x04;
        }
        if p2.has(ArcadePad::DOWN) {
            in1 |= 0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            in1 |= 0x10;
        }
        self.hw.in1 = in1;

        let mut in2 = 0u8;
        if p1.has(ArcadePad::START) {
            in2 |= 0x04;
        }
        if p2.has(ArcadePad::START) {
            in2 |= 0x08;
        }
        if p1.has(ArcadePad::COIN) || p2.has(ArcadePad::COIN) || input.service_active {
            in2 |= 0x80;
        }
        self.hw.in2_base = in2;

        // DSW0 default = 0x80 (Upright cabinet, 3 lives, 7000 bonus, 1C/1C).
        let mut dsw = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            0x80
        };
        if self.config.free_play && self.desc.shortname == "dkongf" {
            dsw = (dsw & !0x70) | 0x70;
        }
        self.hw.dsw0 = dsw;
    }

    fn render_frame(&mut self) {
        let flip = self.hw.flip_screen;
        let pal_bank = usize::from(self.hw.palette_bank & 0x03) * 16;
        let spr_base = usize::from(self.hw.sprite_bank & 1) << 9;
        let rgba = self.fb.rgba_mut();

        for vis_y in 0..SCREEN_H as usize {
            let scanline = vis_y + VBEND;
            let row_out = vis_y * (SCREEN_W as usize) * 4;

            // 1. Background 32x32 tilemap row.
            let tile_y_src = if flip { 255 - scanline } else { scanline };
            let ty = tile_y_src >> 3;
            let py = tile_y_src & 7;
            for tx in 0..32usize {
                let col_src = if flip { 31 - tx } else { tx };
                let tile_idx = ty * 32 + col_src;
                let code = usize::from(self.hw.video_ram[tile_idx]);
                let color =
                    usize::from(self.color_codes[(tile_idx % 32) + 32 * (tile_idx / 128)] & 0x0F)
                        + pal_bank;
                let tile_row = code * 64 + py * 8;
                let base_x = tx * 8;
                for px in 0..8usize {
                    let sx = if flip { 7 - px } else { px };
                    let pen = usize::from(self.tiles[tile_row + sx]);
                    let c = self.palette.get(color * 4 + pen);
                    let off = row_out + (base_x + px) * 4;
                    rgba[off..off + 4].copy_from_slice(&c);
                }
            }

            // 2. Sprites on this scanline (up to 16 active sprites, wrapping horizontally).
            let scanline_vf =
                if flip { ((scanline - 1) & 0xFF) ^ 0xFF } else { (scanline - 1) & 0xFF };
            let add_y: usize = if flip { 0xF7 } else { 0xF9 };
            let add_x: usize = 0xF7;
            let mut count = 0usize;

            for i in 0..128usize {
                if count >= 16 {
                    break;
                }
                let offs = spr_base + i * 4;
                let spr_y = usize::from(self.hw.sprite_ram[offs]);
                let sum_y = spr_y.wrapping_add(add_y).wrapping_add(1).wrapping_add(scanline_vf);
                if (sum_y & 0xF0) != 0xF0 {
                    continue;
                }

                let attr1 = self.hw.sprite_ram[offs + 1];
                let attr2 = self.hw.sprite_ram[offs + 2];
                let raw_x = usize::from(self.hw.sprite_ram[offs + 3]);

                let code = usize::from(attr1 & 0x7F);
                let color = usize::from(attr2 & 0x0F) + pal_bank;
                let mut flipx = (attr2 & 0x80) != 0;
                let flipy = (attr1 & 0x80) != 0;

                let mut x = (raw_x.wrapping_add(add_x).wrapping_add(1) & 0xFF) as i32;
                if flip {
                    x = (x ^ 0xFF) - 15;
                    flipx = !flipx;
                }

                let mut spr_row = sum_y & 0x0F;
                if flipy {
                    spr_row = 15 - spr_row;
                }
                let spr_off = code * 256 + spr_row * 16;

                for px in 0..16i32 {
                    let sx = if flipx { 15 - px } else { px } as usize;
                    let pen = usize::from(self.sprites[spr_off + sx]);
                    if pen == 0 {
                        continue;
                    }
                    let dst_x = (x + px).rem_euclid(256) as usize;
                    let c = self.palette.get(color * 4 + pen);
                    let off = row_out + dst_x * 4;
                    rgba[off..off + 4].copy_from_slice(&c);
                }
                count += 1;
            }
        }
    }
}

/// Registry constructor for [`DkongBoard`].
///
/// # Errors
/// Returns an error if the Donkey Kong ROM regions are missing or invalid.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(DkongBoard::new(rom_set, config)?))
}

impl ArcadeDriver for DkongBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Nintendo TKG-04: Z80 @ 3.072 MHz + I8035 MCU @ 6 MHz + Discrete SFX (256x224 Rotate270)"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        // Compute exact number of 44.1 kHz audio samples for this frame (~727.65).
        self.hw.audio.sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * FRAME_PIXELS;
        let samples_this_frame = (self.hw.audio.sample_frac / PIXEL_CLOCK_HZ) as usize;
        self.hw.audio.sample_frac %= PIXEL_CLOCK_HZ;

        self.mono_buf.clear();
        if render_audio {
            self.mono_buf.reserve(samples_this_frame);
        }

        let z80_speed = u64::from(self.config.cpu_speed_percent.clamp(50, 400));
        let mut samples_emitted = 0usize;

        // Step scanline-by-scanline (264 lines) so Z80 <-> I8035 communication,
        // VBlank NMI at scanline 240, and DAC audio timing stay tightly synchronized.
        for line in 0..VTOTAL {
            let z80_due = (Z80_CYCLES_PER_LINE * z80_speed) / 100;
            let z80_target = self.z80.cycles().saturating_add(z80_due);
            self.z80.run(&mut self.hw, z80_target);

            let mcu_start = self.mcu.cycles();
            let target_samples = ((line + 1) * samples_this_frame) / VTOTAL;
            let samples_now = target_samples.saturating_sub(samples_emitted);

            if samples_now == 0 {
                self.mcu.run(&mut self.hw, mcu_start + MCU_CYCLES_PER_LINE);
            } else {
                for s in 0..samples_now {
                    let sub_end =
                        mcu_start + ((s as u64 + 1) * MCU_CYCLES_PER_LINE) / (samples_now as u64);
                    self.mcu.run(&mut self.hw, sub_end);
                    let sample = self.hw.audio.next_sample();
                    if render_audio {
                        self.mono_buf.push(sample);
                    }
                }
                samples_emitted = target_samples;
            }

            if line + 1 == VBSTART && self.hw.nmi_mask {
                self.z80.nmi();
            }
        }

        if render_video {
            self.render_frame();
        }

        if render_audio {
            self.mixer.begin_frame(self.mono_buf.len());
            self.mixer.mix_mono(&self.mono_buf, 256);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.z80.reset();
        self.mcu.reset();
        self.hw.reset();
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 255]);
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
        36
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DKNG", 1, |io, _| {
            self.z80.state(io);
            self.mcu.state(io);
            self.hw.work_ram.state(io);
            self.hw.sprite_ram.state(io);
            self.hw.video_ram.state(io);
            self.hw.dma.state(io);
            self.hw.sound_cmd.state(io);
            self.hw.latch_6h.state(io);
            self.hw.vp2.state(io);
            self.hw.sound_irq.state(io);
            self.hw.nmi_mask.state(io);
            self.hw.flip_screen.state(io);
            self.hw.sprite_bank.state(io);
            self.hw.palette_bank.state(io);
            self.hw.audio.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.work_ram)
    }
}
