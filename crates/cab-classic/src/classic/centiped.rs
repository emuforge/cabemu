//! Atari Centipede arcade board driver (`centiped` and clones).
//!
//! Hardware overview (based on Atari Centipede schematics and audited MAME `mame0289`
//! `src/mame/atari/centiped.cpp`, `centiped_v.cpp`, `src/devices/machine/er2055.cpp`):
//! - Main CPU: MOS 6502 (NMOS) @ 1.512 MHz (12.096 MHz master clock / 8).
//! - Audio: Atari POKEY @ 1.512 MHz (`$1000..=$100F`), resampled to 44.1 kHz stereo.
//! - Non-volatile storage: General Instrument ER2055 64x8 EAROM (`$1600..=$173F`).
//! - Video: 256x240 visible (32x30 8x8 2bpp planar playfield tiles + 16 8x16 2bpp planar
//!   motion objects) rotated 270 degrees clockwise (`Rotate270`) for vertical CRT cabinets.
//! - Controls: Supports both digital 8-way joystick (`IN3`) and optical mini-trackball
//!   (`IN0`/`IN2`) driven by pointer deltas (`pointer.dx`/`pointer.dy`) or analog stick
//!   axes (`axes[0][0..2]`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{POKEY_CENTIPEDE, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_6502::{Bus as Bus6502, Cpu as Cpu6502, Variant as Cpu6502Variant};
use forge_pokey::Pokey;
use forge_state::{StateIo, Stateful};

use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Atari Centipede hardware.
pub const DRIVER_ID: &str = "centiped";

/// Native unrotated framebuffer width in pixels (32 tiles).
pub const SCREEN_WIDTH: usize = 256;
/// Native unrotated framebuffer height in pixels (30 visible tile rows).
pub const SCREEN_HEIGHT: usize = 240;
/// Total scanlines per frame (32 * 8 = 256).
const TOTAL_SCANLINES: u16 = 256;
/// The first line of vertical blank, where a frame starts (240 lines shown).
const VBLANK_START: u16 = 240;
/// Exact 6502 CPU cycles per 60 Hz frame (`1_512_000 / 60 = 25_200`).
const CYCLES_PER_FRAME: u32 = 25_200;
/// Exact stereo PCM sample pairs per 60 Hz frame (`44_100 / 60 = 735`).
const SAMPLES_PER_FRAME: usize = 735;
/// Size of ER2055 EAROM in bytes.
const EAROM_SIZE: usize = 64;
/// Program ROM size (8 KiB mapped at `$2000..=$3FFF`, mirrored via 14-bit address bus).
const PRG_ROM_SIZE: usize = 0x2000;
/// Graphics ROM size (4 KiB, two 2 KiB bitplanes).
const GFX_ROM_SIZE: usize = 0x1000;

/// General Instrument ER2055 64x8 Electrically Alterable ROM (EAROM).
///
/// Control lines match Atari Centipede schematics:
/// `CK = DB0`, `C1 = !DB1`, `C2 = DB2`, `CS1 = DB3`, `/CS2 = GND` (always asserted).
#[derive(Clone, Debug)]
pub struct Er2055 {
    data: [u8; EAROM_SIZE],
    control: u8,
    address: u8,
    latch: u8,
}

impl Er2055 {
    const CK: u8 = 0x01;
    const C1: u8 = 0x02;
    const C2: u8 = 0x04;
    const CS1: u8 = 0x08;
    const CS2: u8 = 0x10;

    /// Creates a new blank (all `0xFF`) ER2055 EAROM.
    #[must_use]
    pub fn new() -> Self {
        Self { data: [0xFF; EAROM_SIZE], control: 0, address: 0, latch: 0 }
    }

    /// Resets volatile control state while preserving stored EAROM bytes.
    pub fn reset_control(&mut self) {
        self.control = 0;
    }

    /// Returns the latched data byte for CPU readback.
    #[inline]
    #[must_use]
    pub fn read_data(&self) -> u8 {
        self.latch
    }

    /// Sets the 6-bit address and 8-bit data latch (writes to `$1600..=$163F`).
    #[inline]
    pub fn write_addr_data(&mut self, addr: u8, val: u8) {
        self.address = addr & 0x3F;
        self.latch = val;
    }

    /// Updates control and clock lines (writes to `$1680`).
    pub fn write_control(&mut self, val: u8) {
        let cs1 = (val & 0x08) != 0;
        let cs2 = true; // /CS2 tied to GND
        let c1 = (val & 0x02) == 0; // C1 = !DB1
        let c2 = (val & 0x04) != 0; // C2 = DB2
        let clk = (val & 0x01) != 0; // CK = DB0

        self.set_control(cs1, cs2, c1, c2);
        self.set_clk(clk);
    }

    fn set_control(&mut self, cs1: bool, cs2: bool, c1: bool, c2: bool) {
        let old = self.control;
        let mut next = old & Self::CK;
        if c1 {
            next |= Self::C1;
        }
        if c2 {
            next |= Self::C2;
        }
        if cs1 {
            next |= Self::CS1;
        }
        if cs2 {
            next |= Self::CS2;
        }
        self.control = next;

        if (next & (Self::CS1 | Self::CS2)) != (Self::CS1 | Self::CS2) || next == old {
            return;
        }
        self.update_state();
    }

    fn set_clk(&mut self, state: bool) {
        let old = self.control;
        if state {
            self.control |= Self::CK;
        } else {
            self.control &= !Self::CK;
        }

        // Falling edge while selected triggers read/write/erase.
        if (self.control & (Self::CS1 | Self::CS2)) == (Self::CS1 | Self::CS2)
            && self.control != old
            && !state
        {
            if (self.control & Self::C1) != 0 {
                self.latch = self.data[usize::from(self.address)];
            }
            self.update_state();
        }
    }

    fn update_state(&mut self) {
        match self.control & (Self::C1 | Self::C2) {
            // Write mode: bits can only be cleared from 1 to 0 unless erased first.
            0 => {
                self.data[usize::from(self.address)] &= self.latch;
            }
            // Erase mode: resets byte to 0xFF.
            Self::C2 => {
                self.data[usize::from(self.address)] = 0xFF;
            }
            _ => {}
        }
    }

    /// Returns the persistent 64-byte EAROM contents.
    #[inline]
    #[must_use]
    pub fn as_slice(&self) -> &[u8] {
        &self.data
    }

    /// Loads up to 64 bytes into the EAROM storage.
    pub fn load_slice(&mut self, src: &[u8]) {
        let len = src.len().min(EAROM_SIZE);
        self.data[..len].copy_from_slice(&src[..len]);
    }
}

impl Default for Er2055 {
    fn default() -> Self {
        Self::new()
    }
}

impl Stateful for Er2055 {
    fn state(&mut self, io: &mut StateIo) {
        self.data.state(io);
        self.control.state(io);
        self.address.state(io);
        self.latch.state(io);
    }
}

/// Atari Centipede hardware board implementation.
pub struct CentipedBoard {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,

    // Immutable ROM data
    prg_rom: Vec<u8>,
    gfx_rom: Vec<u8>,

    // CPU and sound hardware
    cpu: Cpu6502,
    pokey: Pokey,

    // Volatile RAM and video state
    work_ram: [u8; 0x0400],
    video_ram: [u8; 0x03C0],
    sprite_ram: [u8; 0x0040],
    palette_ram: [u8; 16],
    playfield_palette: [[u8; 4]; 4],
    sprite_palette: [[u8; 4]; 4],
    out_latch: u8,
    flip_screen: bool,

    // Persistent high-score EAROM
    earom: Er2055,

    // Scanline and interrupt state
    scanline: u16,
    irq_line: bool,

    // Trackball optical counter state (P1 X, P1 Y, P2 X, P2 Y)
    track_pos: [u8; 4],
    track_old: [u8; 4],
    track_sign: [u8; 4],
    track_frac_x: i32,
    track_frac_y: i32,
    pending_dx: i32,
    pending_dy: i32,

    // Cached per-frame input state
    input: FrameInput,

    // Video and audio output buffers
    framebuffer: Framebuffer,
    audio_mixer: AudioMixer,
    frame_count: u64,
}

impl CentipedBoard {
    /// Creates a new Centipede board from a validated ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error string if required ROM regions (`maincpu`, `gfx1`) are missing.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_slice = roms.require_region("maincpu")?;
        let gfx_slice = roms.require_region("gfx1")?;

        let mut prg_rom = vec![0xFFu8; PRG_ROM_SIZE];
        if main_slice.len() >= 0x4000 {
            prg_rom.copy_from_slice(&main_slice[0x2000..0x4000]);
        } else {
            let prg_len = main_slice.len().min(PRG_ROM_SIZE);
            prg_rom[..prg_len].copy_from_slice(&main_slice[..prg_len]);
        }

        let mut gfx_rom = vec![0u8; GFX_ROM_SIZE];
        let gfx_len = gfx_slice.len().min(GFX_ROM_SIZE);
        gfx_rom[..gfx_len].copy_from_slice(&gfx_slice[..gfx_len]);

        let mut board = Self {
            rom_set: roms.desc,
            config: *config,
            prg_rom,
            gfx_rom,
            cpu: Cpu6502::new(Cpu6502Variant::Nmos),
            pokey: Pokey::new(),
            work_ram: [0; 0x0400],
            video_ram: [0; 0x03C0],
            sprite_ram: [0; 0x0040],
            palette_ram: [0x0F; 16],
            playfield_palette: [[0, 0, 0, 0xFF]; 4],
            sprite_palette: [[0, 0, 0, 0xFF]; 4],
            out_latch: 0,
            flip_screen: false,
            earom: Er2055::new(),
            scanline: 0,
            irq_line: false,
            track_pos: [0; 4],
            track_old: [0; 4],
            track_sign: [0; 4],
            track_frac_x: 0,
            track_frac_y: 0,
            pending_dx: 0,
            pending_dy: 0,
            input: FrameInput::default(),
            framebuffer: Framebuffer::new(SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
            audio_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
        };
        board.reset();
        Ok(board)
    }

    /// Evaluates Centipede DIP switch bank 1 (`$0800`, active-low).
    fn read_dsw1(&self) -> u8 {
        if self.input.dip_a != 0 {
            return self.input.dip_a;
        }
        if self.config.dip_a != 0 {
            return self.config.dip_a;
        }
        // Factory defaults: English (0x00), 3 lives (0x04), 12k bonus (0x10),
        // Easy difficulty (0x40), 1 credit minimum (0x00) => 0x54.
        let diff = match self.config.difficulty {
            Difficulty::Default | Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => {
                0x40
            }
            Difficulty::Hard | Difficulty::Hardest => 0x00,
        };
        0x14 | diff
    }

    /// Evaluates Centipede DIP switch bank 2 (`$0801`, active-low).
    fn read_dsw2(&self) -> u8 {
        if self.input.dip_b != 0 {
            return self.input.dip_b;
        }
        if self.config.dip_b != 0 {
            return self.config.dip_b;
        }
        // 0x00 = Free play, 0x02 = 1 coin / 1 credit (factory default).
        if self.config.free_play { 0x00 } else { 0x02 }
    }

    /// Decodes a 4-bit inverted Centipede palette entry into RGBA8888.
    #[inline]
    fn decode_color(data: u8) -> [u8; 4] {
        let inv = !data;
        let r = if (inv & 0x01) != 0 { 0xFFu8 } else { 0x00 };
        let mut g = if (inv & 0x02) != 0 { 0xFFu8 } else { 0x00 };
        let mut b = if (inv & 0x04) != 0 { 0xFFu8 } else { 0x00 };

        // Alternate bit attenuates blue if present, otherwise green.
        if (inv & 0x08) != 0 {
            if b != 0 {
                b = 0xC0;
            } else if g != 0 {
                g = 0xC0;
            }
        }
        [r, g, b, 0xFF]
    }

    fn write_palette(&mut self, offset: usize, data: u8) {
        let idx = offset & 0x0F;
        self.palette_ram[idx] = data;
        // Bit 2 of palette address is tied high on the video output path.
        if (idx & 0x04) != 0 {
            let color = Self::decode_color(data);
            if (idx & 0x08) == 0 {
                self.playfield_palette[idx & 0x03] = color;
            } else {
                self.sprite_palette[idx & 0x03] = color;
            }
        }
    }

    fn rebuild_palette(&mut self) {
        for i in 0..16 {
            let val = self.palette_ram[i];
            if (i & 0x04) != 0 {
                let color = Self::decode_color(val);
                if (i & 0x08) == 0 {
                    self.playfield_palette[i & 0x03] = color;
                } else {
                    self.sprite_palette[i & 0x03] = color;
                }
            }
        }
    }

    /// Reads one trackball axis (0 = X, 1 = Y) and blends with switch bits.
    fn read_trackball(&mut self, axis: usize, switch_bits: u8) -> u8 {
        let idx = if self.flip_screen { axis + 2 } else { axis };
        let newpos = self.track_pos[idx];
        if newpos != self.track_old[idx] {
            self.track_sign[idx] = newpos.wrapping_sub(self.track_old[idx]) & 0x80;
            self.track_old[idx] = newpos;
        }
        (switch_bits & 0x70) | (self.track_old[idx] & 0x0F) | self.track_sign[idx]
    }

    /// Queues pointer and analog stick movement for smooth 240 Hz trackball stepping.
    fn prepare_trackball_frame(&mut self) {
        let sens = f32::from(self.config.analog_sensitivity_pct.clamp(25, 300)) / 100.0;
        let ptr_dx_fp = (self.input.pointer.dx * 128.0 * sens).clamp(-32_768.0, 32_767.0) as i32;
        let ptr_dy_fp = (self.input.pointer.dy * 128.0 * sens).clamp(-32_768.0, 32_767.0) as i32;

        let stick_x = i32::from(self.input.axes[0][0]);
        let stick_y = i32::from(self.input.axes[0][1]);
        let analog_dx_fp = if stick_x.abs() > 3000 { (stick_x * 6) >> 7 } else { 0 };
        // The ball counts up when it rolls down, and an axis is above zero when the stick is up.
        let analog_dy_fp = if stick_y.abs() > 3000 { -((stick_y * 6) >> 7) } else { 0 };

        // Centipede X trackball is reversed relative to vertical screen coordinates.
        self.track_frac_x = self.track_frac_x.saturating_sub(ptr_dx_fp + analog_dx_fp);
        self.track_frac_y = self.track_frac_y.saturating_add(ptr_dy_fp + analog_dy_fp);

        let whole_x = self.track_frac_x / 256;
        let whole_y = self.track_frac_y / 256;
        self.track_frac_x -= whole_x * 256;
        self.track_frac_y -= whole_y * 256;

        self.pending_dx = whole_x.clamp(-28, 28);
        self.pending_dy = whole_y.clamp(-28, 28);
    }

    /// Advances optical trackball counters by one quarter-frame slice (clamped to +/-7).
    fn step_trackball_slice(&mut self, slices_remaining: i32) {
        if slices_remaining <= 0 {
            return;
        }
        let step_x = (self.pending_dx / slices_remaining).clamp(-7, 7);
        let step_y = (self.pending_dy / slices_remaining).clamp(-7, 7);
        self.pending_dx -= step_x;
        self.pending_dy -= step_y;

        if step_x != 0 {
            self.track_pos[0] = self.track_pos[0].wrapping_add(step_x as u8);
            self.track_pos[2] = self.track_pos[2].wrapping_sub(step_x as u8);
        }
        if step_y != 0 {
            self.track_pos[1] = self.track_pos[1].wrapping_add(step_y as u8);
            self.track_pos[3] = self.track_pos[3].wrapping_sub(step_y as u8);
        }
    }

    /// Reads `IN0` (`$0C00`): trackball X + cocktail + self-test + VBlank.
    fn read_in0(&mut self) -> u8 {
        let mut sw = 0x20u8; // Bit 4 = 0 (Upright), Bit 5 = 1 (Self-Test off)
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            sw &= !0x20;
        }
        if self.scanline >= SCREEN_HEIGHT as u16 {
            sw |= 0x40; // VBlank active high
        }
        self.read_trackball(0, sw)
    }

    /// Reads `IN1` (`$0C01`): start, fire, slam, and coin switches (active low).
    fn read_in1(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;

        if p1.has(ArcadePad::START) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::BTN1) || self.input.pointer.left {
            v &= !0x04;
        }
        if p2.has(ArcadePad::BTN1) {
            v &= !0x08;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x20;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x40;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x80;
        }
        v
    }

    /// Reads `IN2` (`$0C02`): trackball Y.
    fn read_in2(&mut self) -> u8 {
        self.read_trackball(1, 0x00)
    }

    /// Reads `IN3` (`$0C03`): P1 and P2 8-way digital joysticks (active low).
    fn read_in3(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;

        if p2.has(ArcadePad::DOWN) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::UP) {
            v &= !0x02;
        }
        if p2.has(ArcadePad::RIGHT) {
            v &= !0x04;
        }
        if p2.has(ArcadePad::LEFT) {
            v &= !0x08;
        }
        if p1.has(ArcadePad::UP) {
            v &= !0x10;
        }
        if p1.has(ArcadePad::DOWN) {
            v &= !0x20;
        }
        if p1.has(ArcadePad::LEFT) {
            v &= !0x40;
        }
        if p1.has(ArcadePad::RIGHT) {
            v &= !0x80;
        }
        v
    }

    /// Renders the 32x30 playfield and 16 motion objects into the RGBA8888 framebuffer.
    fn render_frame(&mut self) {
        let rgba = self.framebuffer.rgba_mut();

        // 1. Draw 32x30 playfield tiles (8x8x2 planar).
        for ty in 0..30usize {
            for tx in 0..32usize {
                let raw = self.video_ram[ty * 32 + tx];
                let code = usize::from(raw & 0x3F) + 0x40;
                let flip_x = (raw & 0x40) != 0;
                let flip_y = (raw & 0x80) != 0;
                let tile_base = code * 8;

                for py in 0..8usize {
                    let sy = if flip_y { 7 - py } else { py };
                    let b0 = self.gfx_rom[(tile_base + sy) & 0x07FF];
                    let b1 = self.gfx_rom[0x0800 + ((tile_base + sy) & 0x07FF)];
                    let dst_row = ((ty * 8 + py) * SCREEN_WIDTH + tx * 8) * 4;

                    for px in 0..8usize {
                        let sx = if flip_x { 7 - px } else { px };
                        let shift = 7 - sx;
                        let pen = (((b1 >> shift) & 1) << 1) | ((b0 >> shift) & 1);
                        let c = self.playfield_palette[usize::from(pen)];
                        let off = dst_row + px * 4;
                        rgba[off..off + 4].copy_from_slice(&c);
                    }
                }
            }
        }

        // 2. Draw 16 motion objects (8x16x2 planar) with 8-pixel edge clip and penmask.
        let (clip_min_x, clip_max_x) = if self.flip_screen {
            (8i32, SCREEN_WIDTH as i32)
        } else {
            (0i32, (SCREEN_WIDTH - 8) as i32)
        };

        for offs in 0..16usize {
            let pic = self.sprite_ram[offs];
            let code = usize::from(((pic & 0x3E) >> 1) | ((pic & 0x01) << 6));
            let color = self.sprite_ram[offs + 0x30] & 0x3F;
            let flip_x = (pic & 0x40) != 0;
            let flip_y = (pic & 0x80) != 0;
            let sx_base = i32::from(self.sprite_ram[offs + 0x20]);
            let sy_base = 240 - i32::from(self.sprite_ram[offs + 0x10]);

            // Per-pen color mapping from the 6-bit sprite color attribute.
            // Any pen whose mapped 2-bit color index is 0 is transparent.
            let pen_col = [0u8, color & 0x03, (color >> 2) & 0x03, (color >> 4) & 0x03];
            let spr_base = code * 16;

            for py in 0..16i32 {
                let dy = sy_base + py;
                if !(0..SCREEN_HEIGHT as i32).contains(&dy) {
                    continue;
                }
                let src_y = if flip_y { 15 - py } else { py } as usize;
                let b0 = self.gfx_rom[(spr_base + src_y) & 0x07FF];
                let b1 = self.gfx_rom[0x0800 + ((spr_base + src_y) & 0x07FF)];
                let row_off = (dy as usize) * SCREEN_WIDTH * 4;

                for px in 0..8i32 {
                    let dx = sx_base + px;
                    if dx < clip_min_x || dx >= clip_max_x {
                        continue;
                    }
                    let src_x = if flip_x { 7 - px } else { px } as usize;
                    let shift = 7 - src_x;
                    let pen = usize::from((((b1 >> shift) & 1) << 1) | ((b0 >> shift) & 1));
                    if pen == 0 {
                        continue;
                    }
                    let cidx = pen_col[pen];
                    if cidx == 0 {
                        continue;
                    }
                    let c = self.sprite_palette[usize::from(cidx)];
                    let off = row_off + (dx as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&c);
                }
            }
        }
    }

    fn cpu_read(&mut self, addr: u16) -> u8 {
        let a = addr & 0x3FFF;
        match a {
            0x0000..=0x03FF => self.work_ram[usize::from(a)],
            0x0400..=0x07BF => self.video_ram[usize::from(a - 0x0400)],
            0x07C0..=0x07FF => self.sprite_ram[usize::from(a - 0x07C0)],
            0x0800 => self.read_dsw1(),
            0x0801 => self.read_dsw2(),
            0x0C00 => self.read_in0(),
            0x0C01 => self.read_in1(),
            0x0C02 => self.read_in2(),
            0x0C03 => self.read_in3(),
            0x1000..=0x100F => self.pokey.read(a & 0x0F),
            0x1700..=0x173F => self.earom.read_data(),
            0x2000..=0x3FFF => self.prg_rom[usize::from(a - 0x2000)],
            _ => 0xFF,
        }
    }

    fn cpu_write(&mut self, addr: u16, val: u8) {
        let a = addr & 0x3FFF;
        match a {
            0x0000..=0x03FF => self.work_ram[usize::from(a)] = val,
            0x0400..=0x07BF => self.video_ram[usize::from(a - 0x0400)] = val,
            0x07C0..=0x07FF => self.sprite_ram[usize::from(a - 0x07C0)] = val,
            0x1000..=0x100F => self.pokey.write(a & 0x0F, val),
            0x1400..=0x140F => self.write_palette(usize::from(a & 0x0F), val),
            0x1600..=0x163F => self.earom.write_addr_data((a & 0x3F) as u8, val),
            0x1680 => self.earom.write_control(val),
            0x1800 => self.irq_line = false,
            0x1C00..=0x1C07 => {
                let bit = (a & 0x07) as u8;
                if (val & 0x80) != 0 {
                    self.out_latch |= 1 << bit;
                } else {
                    self.out_latch &= !(1 << bit);
                }
                if bit == 7 {
                    self.flip_screen = (val & 0x80) != 0;
                }
            }
            0x2000 => {
                // Watchdog reset.
            }
            0x2400 => {
                // Clear mini-trackball counters.
                self.track_pos = [0; 4];
                self.track_old = [0; 4];
            }
            _ => {}
        }
    }
}

/// Registry constructor for [`CentipedBoard`].
///
/// # Errors
/// Returns an error if required Centipede ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(CentipedBoard::new(rom_set, config)?))
}

/// Borrowed bus view implementing `forge_6502::Bus` for `CentipedBoard`.
struct CentipedBus<'a> {
    board: &'a mut CentipedBoard,
}

impl Bus6502 for CentipedBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.board.cpu_read(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.board.cpu_write(addr, val);
    }

    fn nmi(&mut self) -> bool {
        false
    }

    fn irq(&mut self) -> bool {
        self.board.irq_line
    }
}

impl ArcadeDriver for CentipedBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        "Atari Centipede: MOS 6502 @ 1.512 MHz + POKEY + ER2055 EAROM (256x240 Rotate270)"
            .to_owned()
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.video_ram.fill(0);
        self.sprite_ram.fill(0);
        self.palette_ram.fill(0x0F);
        self.rebuild_palette();
        self.out_latch = 0;
        self.flip_screen = false;
        self.earom.reset_control();
        self.earom.write_control(0);
        self.scanline = 0;
        self.irq_line = false;
        self.track_pos = [0; 4];
        self.track_old = [0; 4];
        self.track_sign = [0; 4];
        self.track_frac_x = 0;
        self.track_frac_y = 0;
        self.pending_dx = 0;
        self.pending_dy = 0;
        self.pokey.reset();
        self.cpu.reset();
        self.framebuffer.clear([0, 0, 0, 0xFF]);
        self.audio_mixer.reset();
        self.frame_count = 0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.input = *input;
        self.prepare_trackball_frame();
        self.pokey.clear_audio();

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(50, 400));
        let frame_cycles = ((u64::from(CYCLES_PER_FRAME) * speed_pct) / 100) as u32;
        // The frame starts as VBLANK starts, at line 240 (`centiped.cpp`: 256 lines, 240
        // shown), on the clock's grid; the 32V timer fires as the beam reaches its lines.
        let (fstart, fend) = crate::frame::bounds(self.cpu.cycles(), u64::from(frame_cycles));
        let mut remaining_track_slices = 4i32;

        for i in 0..TOTAL_SCANLINES {
            let line = (VBLANK_START + i) % TOTAL_SCANLINES;
            self.scanline = line;

            // Step optical trackball smoothly at 240 Hz (every 64 scanlines).
            if (i & 63) == 0 {
                self.step_trackball_slice(remaining_track_slices);
                remaining_track_slices -= 1;
            }

            // 32V IRQ generator: clocked every 16 scanlines; on rising edge of 16V,
            // IRQ latch takes the previous value of 32V.
            if (line & 15) == 0 && (line & 16) != 0 {
                let prev = line.wrapping_sub(1);
                self.irq_line = (prev & 32) != 0;
            }

            let desired = if i + 1 == TOTAL_SCANLINES {
                fend
            } else {
                crate::frame::at(
                    fstart,
                    u64::from(i + 1) * u64::from(frame_cycles) / u64::from(TOTAL_SCANLINES),
                )
            };

            let mut cpu = std::mem::replace(&mut self.cpu, Cpu6502::new(Cpu6502Variant::Nmos));
            let slice_start = cpu.cycles();
            {
                let mut bus = CentipedBus { board: self };
                while cpu.cycles() < desired {
                    cpu.step(&mut bus);
                }
            }
            let ran = (cpu.cycles() - slice_start) as u32;
            self.cpu = cpu;

            if ran > 0 {
                self.pokey.tick(ran);
            }
        }

        if render_video {
            self.render_frame();
        }
        if render_audio {
            self.audio_mixer.begin_frame(SAMPLES_PER_FRAME);
            self.audio_mixer.mix_resampled_mono(self.pokey.audio(), route(0.50, POKEY_CENTIPEDE));
            let _ = self.audio_mixer.finish_frame(false);
        }
        self.frame_count += 1;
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

    fn fast_boot_frames(&self) -> usize {
        30
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.earom.as_slice())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.earom.load_slice(data);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CNTP", 1, |io, _| {
            self.cpu.state(io);
            self.pokey.state(io);
            self.work_ram.state(io);
            self.video_ram.state(io);
            self.sprite_ram.state(io);
            self.palette_ram.state(io);
            self.out_latch.state(io);
            self.flip_screen.state(io);
            self.earom.state(io);
            self.scanline.state(io);
            self.irq_line.state(io);
            self.track_pos.state(io);
            self.track_old.state(io);
            self.track_sign.state(io);
            self.track_frac_x.state(io);
            self.track_frac_y.state(io);
            self.pending_dx.state(io);
            self.pending_dy.state(io);
            self.audio_mixer.state(io);
            self.frame_count.state(io);
        });
        if io.loading() {
            self.rebuild_palette();
            self.render_frame();
        }
    }
}
