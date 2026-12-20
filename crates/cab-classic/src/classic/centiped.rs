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
use forge_pokey::{Load, Pokey};
use forge_state::{StateIo, Stateful};

use super::centiped_kit::{
    Balls, Beam, Object, PARTS, Planes, START, Tile, chosen, draw_object, draw_tiles, object_clip,
};
use crate::mos6502::{self, Side};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Atari Centipede hardware.
pub const DRIVER_ID: &str = "centiped";

/// Native unrotated framebuffer width in pixels (32 tiles).
pub const SCREEN_WIDTH: usize = 256;
/// Native unrotated framebuffer height in pixels (30 visible tile rows).
pub const SCREEN_HEIGHT: usize = 240;
/// Exact stereo PCM sample pairs per 60 Hz frame (`44_100 / 60 = 735`).
const SAMPLES_PER_FRAME: usize = 735;
/// Size of ER2055 EAROM in bytes.
const EAROM_SIZE: usize = 64;
/// Program ROM size (8 KiB mapped at `$2000..=$3FFF`, mirrored via 14-bit address bus).
const PRG_ROM_SIZE: usize = 0x2000;
/// Graphics ROM size (4 KiB, two 2 KiB bitplanes).
const GFX_ROM_SIZE: usize = 0x1000;
/// The POKEY's clock and its cycles in a sample.
const POKEY_CLOCK: u32 = 1_512_000;
const POKEY_STEP: u32 = 28;
/// The amplifier at the POKEY's output: 3.3k with 0.01 uF beside it. Its level is fitted to MAME
/// 0.289's.
const AMPLIFIER: Load = Load::OpAmp { ohms: 3_300, picofarads: 10_000, full: 4_200 };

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
    planes: Planes,

    // CPU and sound hardware
    cpu: Cpu6502,
    pokey: Pokey,
    /// The cycle that the POKEY has run to.
    pokey_at: u64,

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

    /// The beam, with the interrupt and the watchdog.
    beam: Beam,
    /// The trackball's counters.
    balls: Balls,

    // Cached per-frame input state
    input: FrameInput,

    // Video and audio output buffers
    framebuffer: Framebuffer,
    /// Whether this frame is drawn, and how many of its lines are.
    drawing: bool,
    drawn: usize,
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

        let mut pokey = Pokey::new();
        pokey.set_output(POKEY_CLOCK, POKEY_STEP, AMPLIFIER);
        let mut board = Self {
            rom_set: roms.desc,
            config: *config,
            prg_rom,
            planes: Planes::halves(&gfx_rom),
            cpu: Cpu6502::new(Cpu6502Variant::Nmos),
            pokey,
            pokey_at: START,
            work_ram: [0; 0x0400],
            video_ram: [0; 0x03C0],
            sprite_ram: [0; 0x0040],
            palette_ram: [0x0F; 16],
            playfield_palette: [[0, 0, 0, 0xFF]; 4],
            sprite_palette: [[0, 0, 0, 0xFF]; 4],
            out_latch: 0,
            flip_screen: false,
            earom: Er2055::new(),
            beam: Beam::default(),
            balls: Balls::default(),
            input: FrameInput::default(),
            framebuffer: Framebuffer::new(SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
            drawing: false,
            drawn: 0,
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
        let n = if self.flip_screen { axis + 2 } else { axis };
        switch_bits & 0x70 | self.balls.read(n)
    }

    /// Reads `IN0` (`$0C00`): trackball X + cocktail + self-test + VBlank.
    fn read_in0(&mut self) -> u8 {
        // Bit 4: upright. Revision 4 is for one player and has no switch there (MAME 0.289).
        let one_player = self.rom_set.shortname == "centiped";
        let mut sw = 0x20 | if one_player { 0x10 } else { 0 };
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            sw &= !0x20;
        }
        if self.beam.blank() {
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

    /// Draws the lines of the picture that the beam has passed, before something in it changes.
    #[inline(always)]
    fn catch_up(&mut self) {
        if self.drawing {
            let line = self.beam.line();
            if line > self.drawn {
                self.draw(line);
            }
        }
    }

    /// Draws on to `line`: the 32x30 playfield, and the 16 motion objects over it.
    fn draw(&mut self, line: usize) {
        let lines = std::mem::replace(&mut self.drawn, line)..line;
        let rgba = self.framebuffer.rgba_mut();
        let (ram, pens) = (&self.video_ram, self.playfield_palette);
        draw_tiles(rgba, lines.clone(), &self.planes, |at| {
            let raw = ram[at];
            let (flip_x, flip_y) = (raw & 0x40 != 0, raw & 0x80 != 0);
            Tile { code: usize::from(raw & 0x3F) + 0x40, flip_x, flip_y, pens }
        });
        let clip = object_clip(self.flip_screen);
        for n in 0..16 {
            let [picture, y, x, colours] = [0, 0x10, 0x20, 0x30].map(|o| self.sprite_ram[n + o]);
            let object = Object {
                at: usize::from((picture & 0x3E) >> 1 | (picture & 1) << 6) * 16,
                height: 16,
                x: i32::from(x),
                y: 240 - i32::from(y),
                flip_x: picture & 0x40 != 0,
                flip_y: picture & 0x80 != 0,
                pens: chosen(colours, &self.sprite_palette),
            };
            draw_object(rgba, &lines, &clip, &self.planes, &object);
        }
    }

    /// Runs the POKEY up to now.
    fn run_pokey(&mut self) {
        self.pokey.tick(self.beam.cycle.saturating_sub(self.pokey_at) as u32);
        self.pokey_at = self.pokey_at.max(self.beam.cycle);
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
            0x1000..=0x100F => {
                self.run_pokey();
                let random = a == 0x100A && !self.pokey.init_mode();
                let same = if random { self.beam.number() } else { None };
                same.unwrap_or_else(|| self.pokey.read(a & 0x0F))
            }
            0x1700..=0x173F => self.earom.read_data(),
            0x2000..=0x3FFF => self.prg_rom[usize::from(a - 0x2000)],
            _ => 0xFF,
        }
    }

    fn cpu_write(&mut self, addr: u16, val: u8) {
        let a = addr & 0x3FFF;
        match a {
            0x0000..=0x03FF => self.work_ram[usize::from(a)] = val,
            0x0400..=0x07BF => {
                self.catch_up();
                self.video_ram[usize::from(a - 0x0400)] = val;
            }
            0x07C0..=0x07FF => {
                self.catch_up();
                self.sprite_ram[usize::from(a - 0x07C0)] = val;
            }
            0x1000..=0x100F => {
                self.run_pokey();
                self.pokey.write(a & 0x0F, val);
            }
            0x1400..=0x140F => {
                self.catch_up();
                self.write_palette(usize::from(a & 0x0F), val);
            }
            0x1600..=0x163F => self.earom.write_addr_data((a & 0x3F) as u8, val),
            0x1680 => self.earom.write_control(val),
            0x1800 => self.beam.acknowledge(),
            0x1C00..=0x1C07 => {
                let bit = (a & 0x07) as u8;
                if (val & 0x80) != 0 {
                    self.out_latch |= 1 << bit;
                } else {
                    self.out_latch &= !(1 << bit);
                }
                if bit == 7 {
                    self.catch_up();
                    self.flip_screen = (val & 0x80) != 0;
                }
            }
            0x2000 => self.beam.unwatched = 0,
            // The counters' clear input is not wired to $2400, which the program writes (MAME 0.289).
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

impl Bus6502 for CentipedBoard {
    #[inline(always)]
    fn read(&mut self, addr: u16) -> u8 {
        let value = self.cpu_read(addr);
        self.beam.cycle += 1;
        value
    }

    #[inline(always)]
    fn write(&mut self, addr: u16, val: u8) {
        self.cpu_write(addr, val);
        self.beam.cycle += 1;
    }

    #[inline(always)]
    fn irq(&mut self) -> bool {
        self.beam.irq()
    }
}

impl Side for CentipedBoard {
    fn now(&self) -> u64 {
        self.beam.cycle
    }

    fn quiet_until(&self, until: u64) -> u64 {
        self.beam.quiet_until(until)
    }

    fn peek(&self, address: u16) -> Option<u8> {
        let a = usize::from(address & 0x3FFF);
        match a {
            0x0000..=0x03FF => Some(self.work_ram[a]),
            0x2000..=0x3FFF => Some(self.prg_rom[a - 0x2000]),
            _ => None,
        }
    }

    fn pass(&mut self, cycles: u64) {
        self.beam.cycle += cycles;
    }

    fn set_now(&mut self, at: u64) {
        self.beam.cycle = at;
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
        (self.beam, self.pokey_at) = (Beam::default(), START);
        self.balls = Balls::default();
        self.balls.at = if self.rom_set.shortname == "centiped" {
            super::centiped_kit::BALLS_AT_POWER_ON
        } else {
            super::centiped_kit::BALLS_AT_POWER_ON_TWO_BALLS
        };
        self.pokey.reset();
        self.cpu.reset();
        self.framebuffer.clear([0, 0, 0, 0xFF]);
        self.audio_mixer.reset();
        self.frame_count = 0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.input = *input;
        let sensitivity = self.config.analog_sensitivity_pct;
        self.balls.roll(input, [0; 2], sensitivity);
        self.pokey.clear_audio();
        (self.drawing, self.drawn) = (render_video, 0);
        let (end, watchdog) = self.beam.frame();
        if watchdog {
            (self.out_latch, self.flip_screen) = (0, false);
            self.cpu.reset();
        }

        let mut cpu = std::mem::replace(&mut self.cpu, Cpu6502::new(Cpu6502Variant::Nmos));
        let speed = u64::from(self.config.cpu_speed_percent.clamp(50, 400));
        for part in 0..PARTS {
            if part % 4 == 0 {
                self.balls.turn(4 - part as i32 / 4);
            }
            mos6502::run_at("maincpu", &mut cpu, self, self.beam.part_end(part).min(end), speed);
        }
        self.cpu = cpu;
        self.run_pokey();

        if render_video {
            self.draw(SCREEN_HEIGHT);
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
        io.section(*b"CNTP", 2, |io, version| {
            self.cpu.state(io);
            self.pokey.state(io);
            self.work_ram.state(io);
            self.video_ram.state(io);
            self.sprite_ram.state(io);
            self.palette_ram.state(io);
            self.out_latch.state(io);
            self.flip_screen.state(io);
            self.earom.state(io);
            if version >= 2 {
                self.beam.state(io);
                self.pokey_at.state(io);
                self.balls.state(io);
            } else {
                self.beam.old_state(io, self.cpu.cycles());
                self.pokey_at = self.beam.cycle;
                self.balls.old_state(io);
            }
            self.audio_mixer.state(io);
            self.frame_count.state(io);
        });
        if io.loading() {
            self.rebuild_palette();
            self.drawn = 0;
            self.draw(SCREEN_HEIGHT);
        }
    }
}
