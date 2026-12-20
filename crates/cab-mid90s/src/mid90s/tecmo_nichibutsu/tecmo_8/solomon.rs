//! Tecmo Solomon's Key arcade board driver (`solomon`, `solomonj`).
//!
//! Hardware overview (from audited MAME `mame0289` BSD-3-Clause `src/mame/tecmo/solomon.cpp`):
//! - Main CPU: Zilog Z80 @ 4.0 MHz (`66,667` T-states per 60 Hz frame), VBlank NMI gated by `$E600`.
//! - Sound CPU: Zilog Z80 @ 3.072 MHz (`51,200` T-states per 60 Hz frame), 120 Hz periodic IRQ,
//!   command NMI from main CPU `$E800` latch.
//! - Audio: 3x AY-3-8910 / YM2149 @ 1.5 MHz on I/O ports `$10/$11`, `$20/$21`, `$30/$31`,
//!   DC-blocked and resampled via `cab_sched::AudioMixer`.
//! - Video: `256 x 224` visible (`y = 16..240` of `32 x 32` 8x8 tilemaps), opaque BG tilemap,
//!   transparent FG tilemap, 32 hardware 16x16 4bpp planar sprites, 256-entry `xBGR_444` palette.
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    DcBlocker, DecodedGfx, SoundLatch, X_OFF_16_TECMO, Y_OFF_16_TECMO, dip_override, draw_tile,
    rgb444_xbgr,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Solomon's Key hardware.
pub const DRIVER_ID: &str = "solomon";

/// Visible framebuffer width in pixels.
const SCREEN_WIDTH: usize = 256;
/// Visible framebuffer height in pixels.
const SCREEN_HEIGHT: usize = 224;
/// Vertical visible offset in native 256x256 tilemap space.
const VIS_Y_OFFSET: i32 = 16;

/// Main Z80 clock in Hz (4.0 MHz).
const MAIN_CLOCK_HZ: u64 = 4_000_000;
/// Sound Z80 clock in Hz (3.072 MHz).
const SOUND_CLOCK_HZ: u64 = 3_072_000;
/// AY-3-8910 / YM2149 input clock in Hz (1.5 MHz).
const AY_CLOCK_HZ: u64 = 1_500_000;
/// Target stereo PCM sample pairs per 60 Hz frame (`44_100 / 60 = 735`).
const SAMPLES_PER_FRAME: usize = 735;
/// Audio-synchronous slices per frame (30 slices -> 240 Hz fine interleaving, 120 Hz sound IRQ).
const SLICES_PER_FRAME: usize = 30;

/// Constructs a boxed [`SolomonBoard`] driver instance.
///
/// # Errors
/// Returns an error string if required ROM regions are missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SolomonBoard::new(roms, config)?))
}

/// Tecmo Solomon's Key arcade board implementation.
pub struct SolomonBoard {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,

    // Immutable ROM and decoded graphics
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    fg_gfx: DecodedGfx,
    bg_gfx: DecodedGfx,
    spr_gfx: DecodedGfx,

    // CPUs
    main_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,

    // Volatile RAM
    work_ram: [u8; 0x1000],
    color_ram: [[u8; 0x0400]; 2],
    video_ram: [[u8; 0x0400]; 2],
    sprite_ram: [u8; 0x0080],
    palette_ram: [u8; 0x0200],
    palette: [[u8; 4]; 256],
    audio_ram: [u8; 0x0800],

    // Control and interrupt latches
    nmi_mask: bool,
    main_nmi_pending: bool,
    audio_nmi_pending: bool,
    audio_irq_pending: bool,
    flip_screen: bool,
    last_main_fetch_pc: u16,
    sound_latch: SoundLatch,

    // Sound chips (3x AY-3-8910 / YM2149)
    ay: [Ym2149; 3],
    ay_addr: [u8; 3],
    ay_cycle_accum: u64,
    audio_sample_accum: u64,
    dc_blocker: DcBlocker,
    mono_scratch: Vec<i16>,

    // Input and output buffers
    input: FrameInput,
    framebuffer: Framebuffer,
    audio_mixer: AudioMixer,
    frame_count: u64,
}

impl SolomonBoard {
    /// Creates a new Solomon's Key board from loaded ROM regions and configuration.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let raw_main = roms.require_region("maincpu")?;
        let raw_audio = roms.require_region("audiocpu")?;
        let raw_fg = roms.require_region("fgtiles")?;
        let raw_bg = roms.require_region("bgtiles")?;
        let raw_spr = roms.require_region("sprites")?;

        // Rearrange `7.3h` / `slmn_07.bin` (loaded contiguously at 0x4000..0xC000):
        // MAME loads first 0x4000 at 0x8000 and ROM_CONTINUE second 0x4000 at 0x4000.
        let mut main_rom = vec![0xFFu8; 0x10000];
        let copy_len = raw_main.len().min(0x10000);
        main_rom[..copy_len].copy_from_slice(&raw_main[..copy_len]);
        if raw_main.len() >= 0xC000 {
            main_rom[0x8000..0xC000].copy_from_slice(&raw_main[0x4000..0x8000]);
            main_rom[0x4000..0x8000].copy_from_slice(&raw_main[0x8000..0xC000]);
        }

        let mut audio_rom = vec![0xFFu8; 0x4000];
        let audio_len = raw_audio.len().min(0x4000);
        audio_rom[..audio_len].copy_from_slice(&raw_audio[..audio_len]);

        // 8x8x4 packed MSB-first tiles (gfx_8x8x4_packed_msb)
        const X_PACKED_8: [usize; 8] = [0, 4, 8, 12, 16, 20, 24, 28];
        const Y_PACKED_8: [usize; 8] = [0, 32, 64, 96, 128, 160, 192, 224];
        const PLANES_PACKED_4: [usize; 4] = [0, 1, 2, 3];
        let fg_gfx = DecodedGfx::decode(raw_fg, &PLANES_PACKED_4, &X_PACKED_8, &Y_PACKED_8, 256, 0);
        let bg_gfx = DecodedGfx::decode(raw_bg, &PLANES_PACKED_4, &X_PACKED_8, &Y_PACKED_8, 256, 0);

        // 16x16x4 planar separated sprites (512 sprites, 4 planes of 512*32*8 bits)
        let spr_planes = [0, 512 * 32 * 8, 2 * 512 * 32 * 8, 3 * 512 * 32 * 8];
        let spr_gfx =
            DecodedGfx::decode(raw_spr, &spr_planes, &X_OFF_16_TECMO, &Y_OFF_16_TECMO, 32 * 8, 512);

        let mut board = Self {
            rom_set: roms.desc,
            config: *config,
            main_rom,
            audio_rom,
            fg_gfx,
            bg_gfx,
            spr_gfx,
            main_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            work_ram: [0; 0x1000],
            color_ram: [[0; 0x0400]; 2],
            video_ram: [[0; 0x0400]; 2],
            sprite_ram: [0; 0x0080],
            palette_ram: [0; 0x0200],
            palette: [[0, 0, 0, 0xFF]; 256],
            audio_ram: [0; 0x0800],
            nmi_mask: false,
            main_nmi_pending: false,
            audio_nmi_pending: false,
            audio_irq_pending: false,
            flip_screen: false,
            last_main_fetch_pc: 0,
            sound_latch: SoundLatch::default(),
            ay: [Ym2149::ay38910(), Ym2149::ay38910(), Ym2149::ay38910()],
            ay_addr: [0; 3],
            ay_cycle_accum: 0,
            audio_sample_accum: 0,
            dc_blocker: DcBlocker::default(),
            mono_scratch: Vec::with_capacity(SAMPLES_PER_FRAME + 64),
            input: FrameInput::default(),
            framebuffer: Framebuffer::new(SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
            audio_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
        };
        board.reset();
        Ok(board)
    }

    fn rebuild_palette(&mut self) {
        for i in 0..256 {
            let lo = self.palette_ram[i * 2];
            let hi = self.palette_ram[i * 2 + 1];
            self.palette[i] = rgb444_xbgr(hi, lo);
        }
    }

    fn write_palette(&mut self, offset: usize, val: u8) {
        let idx = offset & 0x1FF;
        self.palette_ram[idx] = val;
        let entry = idx >> 1;
        self.palette[entry] =
            rgb444_xbgr(self.palette_ram[entry * 2 + 1], self.palette_ram[entry * 2]);
    }

    fn read_pad(&self, player: usize) -> u8 {
        let p = self.input.pads[player];
        let mut v = 0u8;
        if p.has(ArcadePad::RIGHT) {
            v |= 0x01;
        }
        if p.has(ArcadePad::LEFT) {
            v |= 0x02;
        }
        if p.has(ArcadePad::UP) {
            v |= 0x04;
        }
        if p.has(ArcadePad::DOWN) {
            v |= 0x08;
        }
        if p.has(ArcadePad::BTN2) {
            v |= 0x10;
        }
        if p.has(ArcadePad::BTN1) {
            v |= 0x20;
        }
        v
    }

    fn read_system(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0u8;
        if p1.has(ArcadePad::START) {
            v |= 0x01;
        }
        if p2.has(ArcadePad::START) {
            v |= 0x02;
        }
        if p1.has(ArcadePad::COIN) {
            v |= 0x04;
        }
        if p2.has(ArcadePad::COIN) {
            v |= 0x08;
        }
        v
    }

    fn read_dsw1(&self) -> u8 {
        // Default: Demo Sounds On (0x00), Upright (0x02), 3 lives (0x00), 1C/1C (0x00).
        dip_override(self.input.dip_a, self.config.dip_a, 0x02)
    }

    fn read_dsw2(&self) -> u8 {
        let diff = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x02,
            Difficulty::Default | Difficulty::Normal => 0x00,
            Difficulty::Hard => 0x01,
            Difficulty::Hardest => 0x03,
        };
        dip_override(self.input.dip_b, self.config.dip_b, diff)
    }

    fn step_ay_audio(&mut self, sound_cycles: u64, render_audio: bool) {
        self.audio_sample_accum += sound_cycles * u64::from(DEFAULT_SAMPLE_RATE);
        let samples = (self.audio_sample_accum / SOUND_CLOCK_HZ) as usize;
        self.audio_sample_accum %= SOUND_CLOCK_HZ;

        let total_num = sound_cycles * AY_CLOCK_HZ + self.ay_cycle_accum;
        let total_ay = total_num / SOUND_CLOCK_HZ;
        self.ay_cycle_accum = total_num % SOUND_CLOCK_HZ;

        if samples == 0 || !render_audio {
            if total_ay > 0 {
                for chip in &mut self.ay {
                    chip.clock_many(total_ay as u32);
                }
            }
            return;
        }

        let per_sample = total_ay / (samples as u64);
        let mut rem = total_ay % (samples as u64);
        for _ in 0..samples {
            let step = per_sample + u64::from(rem > 0);
            rem = rem.saturating_sub(1);
            if step > 0 {
                for chip in &mut self.ay {
                    chip.clock_many(step as u32);
                }
            }
            let sum = self.ay[0].output() + self.ay[1].output() + self.ay[2].output();
            let raw = (sum * 3_000.0).clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16;
            self.mono_scratch.push(self.dc_blocker.process(raw));
        }
    }

    fn render_frame(&mut self) {
        let rgba = self.framebuffer.rgba_mut();
        let flip = self.flip_screen;

        // 1. Background tilemap (32x32 8x8, opaque, palette 128..255)
        for ty in 0..32usize {
            for tx in 0..32usize {
                let idx = ty * 32 + tx;
                let attr = self.color_ram[1][idx];
                let code = usize::from(self.video_ram[1][idx]) + 256 * usize::from(attr & 0x07);
                let color = usize::from((attr & 0x70) >> 4);
                let mut fx = (attr & 0x80) != 0;
                let mut fy = (attr & 0x08) != 0;
                let (sx, sy) = if flip {
                    fx = !fx;
                    fy = !fy;
                    ((31 - tx) as i32 * 8, (31 - ty) as i32 * 8 - VIS_Y_OFFSET)
                } else {
                    (tx as i32 * 8, ty as i32 * 8 - VIS_Y_OFFSET)
                };
                draw_tile(
                    rgba,
                    SCREEN_WIDTH,
                    SCREEN_HEIGHT,
                    &self.bg_gfx,
                    code,
                    &self.palette,
                    128 + color * 16,
                    sx,
                    sy,
                    fx,
                    fy,
                    None,
                );
            }
        }

        // 2. Foreground tilemap (32x32 8x8, transparent pen 0, palette 0..127)
        for ty in 0..32usize {
            for tx in 0..32usize {
                let idx = ty * 32 + tx;
                let attr = self.color_ram[0][idx];
                let code = usize::from(self.video_ram[0][idx]) + 256 * usize::from(attr & 0x07);
                let color = usize::from((attr & 0x70) >> 4);
                let (sx, sy) = if flip {
                    ((31 - tx) as i32 * 8, (31 - ty) as i32 * 8 - VIS_Y_OFFSET)
                } else {
                    (tx as i32 * 8, ty as i32 * 8 - VIS_Y_OFFSET)
                };
                draw_tile(
                    rgba,
                    SCREEN_WIDTH,
                    SCREEN_HEIGHT,
                    &self.fg_gfx,
                    code,
                    &self.palette,
                    color * 16,
                    sx,
                    sy,
                    flip,
                    flip,
                    Some(0),
                );
            }
        }

        // 3. Hardware sprites (32x 16x16x4, reverse order, palette 0..127)
        for i in (0..32usize).rev() {
            let offs = i * 4;
            let b0 = self.sprite_ram[offs];
            let b1 = self.sprite_ram[offs + 1];
            let b2 = self.sprite_ram[offs + 2];
            let b3 = self.sprite_ram[offs + 3];
            let code = usize::from(b0) + 16 * usize::from(b1 & 0x10);
            let color = usize::from((b1 & 0x0E) >> 1);
            let mut fx = (b1 & 0x40) != 0;
            let mut fy = (b1 & 0x80) != 0;
            let mut sx = i32::from(b3);
            let mut sy = 241 - i32::from(b2);
            if flip {
                sx = 240 - sx;
                sy = 242 - sy;
                fx = !fx;
                fy = !fy;
            }
            draw_tile(
                rgba,
                SCREEN_WIDTH,
                SCREEN_HEIGHT,
                &self.spr_gfx,
                code,
                &self.palette,
                color * 16,
                sx,
                sy - VIS_Y_OFFSET,
                fx,
                fy,
                Some(0),
            );
        }
    }
}

struct SolomonMainBus<'a> {
    board: &'a mut SolomonBoard,
    bc_low: u8,
}

impl Z80Bus for SolomonMainBus<'_> {
    fn fetch(&mut self, address: u16, _at: u64) -> u8 {
        self.board.last_main_fetch_pc = address;
        self.read(address, _at)
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0xBFFF => self.board.main_rom[usize::from(address)],
            0xC000..=0xCFFF => self.board.work_ram[usize::from(address - 0xC000)],
            0xD000..=0xD3FF => self.board.color_ram[0][usize::from(address - 0xD000)],
            0xD400..=0xD7FF => self.board.video_ram[0][usize::from(address - 0xD400)],
            0xD800..=0xDBFF => self.board.color_ram[1][usize::from(address - 0xD800)],
            0xDC00..=0xDFFF => self.board.video_ram[1][usize::from(address - 0xDC00)],
            0xE000..=0xE07F => self.board.sprite_ram[usize::from(address - 0xE000)],
            0xE400..=0xE5FF => self.board.palette_ram[usize::from(address - 0xE400)],
            0xE600 => self.board.read_pad(0),
            0xE601 => self.board.read_pad(1),
            0xE602 => self.board.read_system(),
            0xE603 => {
                // Protection read at 0x4CED (`LD A,(0xE603)` -> next PC 0x4CF0) expects BC & 0x08.
                if self.board.last_main_fetch_pc == 0x4CED { self.bc_low & 0x08 } else { 0 }
            }
            0xE604 => self.board.read_dsw1(),
            0xE605 => self.board.read_dsw2(),
            0xE606 => 0xFF,
            0xF000..=0xFFFF => self.board.main_rom[usize::from(address)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xC000..=0xCFFF => self.board.work_ram[usize::from(address - 0xC000)] = value,
            0xD000..=0xD3FF => self.board.color_ram[0][usize::from(address - 0xD000)] = value,
            0xD400..=0xD7FF => self.board.video_ram[0][usize::from(address - 0xD400)] = value,
            0xD800..=0xDBFF => self.board.color_ram[1][usize::from(address - 0xD800)] = value,
            0xDC00..=0xDFFF => self.board.video_ram[1][usize::from(address - 0xDC00)] = value,
            0xE000..=0xE07F => self.board.sprite_ram[usize::from(address - 0xE000)] = value,
            0xE400..=0xE5FF => self.board.write_palette(usize::from(address - 0xE400), value),
            0xE600 => {
                self.board.nmi_mask = (value & 1) != 0;
                if !self.board.nmi_mask {
                    self.board.main_nmi_pending = false;
                }
            }
            0xE604 => {
                self.board.flip_screen = (value & 1) != 0;
            }
            0xE800 => {
                self.board.sound_latch.write(value);
                self.board.audio_nmi_pending = true;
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
        if self.board.main_nmi_pending {
            self.board.main_nmi_pending = false;
            true
        } else {
            false
        }
    }
}

struct SolomonAudioBus<'a> {
    board: &'a mut SolomonBoard,
}

impl Z80Bus for SolomonAudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => self.board.audio_rom[usize::from(address)],
            0x4000..=0x47FF => self.board.audio_ram[usize::from(address - 0x4000)],
            0x8000 => self.board.sound_latch.read(),
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if let 0x4000..=0x47FF = address {
            self.board.audio_ram[usize::from(address - 0x4000)] = value;
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x10 => self.board.ay_addr[0] = value & 0x0F,
            0x11 => self.board.ay[0].write(self.board.ay_addr[0], value),
            0x20 => self.board.ay_addr[1] = value & 0x0F,
            0x21 => self.board.ay[1].write(self.board.ay_addr[1], value),
            0x30 => self.board.ay_addr[2] = value & 0x0F,
            0x31 => self.board.ay[2].write(self.board.ay_addr[2], value),
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.board.audio_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.board.audio_irq_pending = false;
        0xFF
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.board.audio_nmi_pending {
            self.board.audio_nmi_pending = false;
            true
        } else {
            false
        }
    }
}

impl ArcadeDriver for SolomonBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        "Tecmo Solomon's Key: 2x Z80 (4.0 / 3.072 MHz), 3x AY-3-8910, 256x224".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.input = *input;
        self.mono_scratch.clear();

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let main_frame_cycles = (MAIN_CLOCK_HZ / 60) * speed_pct / 100;
        let sound_frame_cycles = SOUND_CLOCK_HZ / 60;
        let main_per_slice = main_frame_cycles / (SLICES_PER_FRAME as u64);
        let sound_per_slice = sound_frame_cycles / (SLICES_PER_FRAME as u64);

        for slice in 0..SLICES_PER_FRAME {
            // Trigger main VBlank NMI near start of vertical blank (slice 27 of 30)
            if slice == 27 && self.nmi_mask {
                self.main_nmi_pending = true;
            }
            // Trigger 120 Hz periodic sound IRQ twice per frame (slices 0 and 15)
            if slice == 0 || slice == 15 {
                self.audio_irq_pending = true;
            }

            let mut main_cpu = std::mem::take(&mut self.main_cpu);
            let target_main = main_cpu.cycles() + main_per_slice;
            {
                let bc_low = main_cpu.bc as u8;
                let mut bus = SolomonMainBus { board: self, bc_low };
                main_cpu.run(&mut bus, target_main);
            }
            self.main_cpu = main_cpu;

            let mut audio_cpu = std::mem::take(&mut self.audio_cpu);
            let start_audio = audio_cpu.cycles();
            let target_audio = start_audio + sound_per_slice;
            {
                let mut bus = SolomonAudioBus { board: self };
                audio_cpu.run(&mut bus, target_audio);
            }
            let elapsed_audio = audio_cpu.cycles().saturating_sub(start_audio);
            self.audio_cpu = audio_cpu;

            self.step_ay_audio(elapsed_audio, render_audio);
        }

        if render_video {
            self.render_frame();
        }

        self.audio_mixer.begin_frame(SAMPLES_PER_FRAME);
        if render_audio && !self.mono_scratch.is_empty() {
            self.audio_mixer.mix_resampled_mono(&self.mono_scratch, route(0.12, ssg(3_000.0)));
        }
        self.audio_mixer.finish_frame(false);
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.audio_cpu = crate::z80::power_on();
        self.work_ram.fill(0);
        self.color_ram[0].fill(0);
        self.color_ram[1].fill(0);
        self.video_ram[0].fill(0);
        self.video_ram[1].fill(0);
        self.sprite_ram.fill(0);
        self.palette_ram.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.audio_ram.fill(0);
        self.nmi_mask = false;
        self.main_nmi_pending = false;
        self.audio_nmi_pending = false;
        self.audio_irq_pending = false;
        self.flip_screen = false;
        self.last_main_fetch_pc = 0;
        self.sound_latch.clear();
        self.ay = [Ym2149::ay38910(), Ym2149::ay38910(), Ym2149::ay38910()];
        self.ay_addr = [0; 3];
        self.ay_cycle_accum = 0;
        self.audio_sample_accum = 0;
        self.dc_blocker.reset();
        self.mono_scratch.clear();
        self.audio_mixer.reset();
        self.framebuffer.clear([0, 0, 0, 0xFF]);
        self.frame_count = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.framebuffer.width(),
            height: self.framebuffer.height(),
            rgba: self.framebuffer.rgba(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio_mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SLMN", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.work_ram.state(io);
            self.color_ram[0].state(io);
            self.color_ram[1].state(io);
            self.video_ram[0].state(io);
            self.video_ram[1].state(io);
            self.sprite_ram.state(io);
            self.palette_ram.state(io);
            self.audio_ram.state(io);
            self.nmi_mask.state(io);
            self.main_nmi_pending.state(io);
            self.audio_nmi_pending.state(io);
            self.audio_irq_pending.state(io);
            self.flip_screen.state(io);
            self.last_main_fetch_pc.state(io);
            self.sound_latch.state(io);
            for chip in &mut self.ay {
                chip.state(io);
            }
            self.ay_addr.state(io);
            self.ay_cycle_accum.state(io);
            self.audio_sample_accum.state(io);
            self.dc_blocker.state(io);
            self.audio_mixer.state(io);
            self.frame_count.state(io);
            if io.loading() {
                self.rebuild_palette();
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}
