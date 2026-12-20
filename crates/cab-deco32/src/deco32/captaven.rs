//! Captain America and The Avengers (board DE-0351): an ARM behind Data East's 101 at 7 MHz,
//! HuC6280 sound, the 146 for inputs and commands, two 56 tilemap chips and a 52 for sprites.
//!
//! From MAME 0.289's `captaven.cpp`, `deco16ic.cpp`, `deco_irq.cpp`, `deco146.cpp` and
//! `decospr.cpp` (BSD-3-Clause, Bryan McPhail, Charles MacDonald, David Haywood).

use cab_board::{ArcadeDriver, CpuMode, Difficulty, DriverConfig, FrameInput, VideoFrame};
use cab_dataeast::dataeast::shared::{
    Deco16Ic, Deco16Size, DecoIrq, DecoLineStyle, DecoProtChip, DecoSpr, DecodedGfx,
    deco56_decrypt_gfx,
};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_arm26::{Arm26, Bus};
use forge_state::{StateIo, Stateful};

use super::arm::{self, Ram, merge, merge16, set_word, word};
use super::beam::{Beam, Blank};
use super::inputs;
use super::sound::{CRYSTAL, Sound};
use super::video::{HEIGHT, Line, Picture, ScrollRam, TOP, WIDTH, decode_pairs};

/// Registered driver ID.
pub const DRIVER_ID: &str = "deco32_captaven";
/// Hardware family name.
pub const FAMILY_NAME: &str = "Data East Captain America and The Avengers";

/// The processor's clock, which is the pixel clock too.
const CLOCK: u64 = 7_000_000;
/// The raster line where vertical blank starts.
const VBLANK: u32 = 248;

/// Everything on the processor's bus.
struct Hw {
    rom: Box<[u32; 0x4_0000]>,
    ram: Ram<0x8000>,
    ram2: Ram<0x8000>,
    sprites: Box<[u16; 0x800]>,
    /// The sprite chip's copy, made when the program asks.
    shown: Box<[u16; 0x800]>,
    palette: Box<[u32; 0x800]>,
    tiles: [Deco16Ic; 2],
    scroll: [ScrollRam; 4],
    priority: u32,
    irq: DecoIrq,
    prot: DecoProtChip,
    sound: Sound,
    beam: Beam,
    /// An interrupt register changed: the next raster interrupt has to be worked out again.
    replan: bool,
    /// The input words at the 146's ports A, B and C, and the DIP switches' word.
    ports: [u16; 3],
    dips: u32,
    video: Video,
    render: bool,
}

/// What the picture is made with.
struct Video {
    chars: DecodedGfx,
    tiles: DecodedGfx,
    back: DecodedGfx,
    sprite_gfx: DecodedGfx,
    chip: DecoSpr,
    /// The sprite layer: colour byte and pen of the front sprite at each pixel.
    layer: Vec<u16>,
    layer_valid: bool,
    /// Palette indices of the picture so far.
    pens: Vec<[u16; WIDTH]>,
    picture: Picture,
}

impl Hw {
    /// Draws the lines that the beam has passed, before something they depend on changes.
    fn catch_up_picture(&mut self, now: u64) {
        if self.render && !self.beam.in_vblank(now) {
            let (line, along) = self.beam.position(now);
            let lines = self.video.picture.due(line, along);
            self.draw(lines);
        }
    }

    fn draw(&mut self, lines: std::ops::Range<usize>) {
        if lines.is_empty() {
            return;
        }
        let flip = self.tiles[0].flip_screen();
        let v = &mut self.video;
        if !v.layer_valid {
            v.chip.flip_screen = flip;
            let list = &self.shown[..0x400];
            v.chip.draw_list(&mut v.layer, WIDTH, TOP, &v.sprite_gfx, list, self.beam.odd());
            v.layer_valid = true;
        }
        let front = DecoLineStyle {
            gfx_8x8: &v.chars,
            gfx_16x16: &v.tiles,
            scroll: &[],
            bank: 0,
            depth: 4,
            base: (0, 0),
            priority: 0,
            opaque: false,
        };
        for y in lines {
            let raster = if flip { HEIGHT - 1 - y } else { y } as i32 + TOP;
            let mut line = Line::new(0);
            let swapped = self.priority & 1 != 0;
            let back = DecoLineStyle {
                gfx_16x16: &v.back,
                scroll: self.scroll[2].words(),
                bank: u32::from(self.tiles[1].layers[0].bankval & 0x20) << 9,
                depth: if self.tiles[1].layers[0].is_8x8() { 4 } else { 8 },
                priority: if swapped { 2 } else { 1 },
                ..front
            };
            let mid = DecoLineStyle {
                scroll: self.scroll[1].words(),
                priority: if swapped { 1 } else { 2 },
                ..front
            };
            for k in 0..2 {
                if (k == 1) == swapped {
                    // 8 bits a pixel: two of the colour bits are the tile's.
                    self.tiles[1].draw_line(0, raster, &back, line.out(), |tile, colour| {
                        *tile |= (*colour & 3) << 12;
                        *colour >>= 2;
                    });
                } else {
                    self.tiles[0].draw_line(1, raster, &mid, line.out(), |_, _| {});
                }
            }
            let text = DecoLineStyle { scroll: self.scroll[0].words(), priority: 4, ..front };
            self.tiles[0].draw_line(0, raster, &text, line.out(), |_, _| {});
            if flip {
                line.pens.reverse();
                line.pri.reverse();
            }
            // Colour bits 5 and 6 put a sprite under nothing, the text, the next playfield too,
            // or all three.
            const UNDER: [u8; 4] = [0, 4, 6, 7];
            let sprites = &v.layer[y * WIDTH..][..WIDTH];
            for ((pen, pri), &s) in line.pens.iter_mut().zip(&line.pri).zip(sprites) {
                if s & 0xF != 0 && pri & UNDER[usize::from(s >> 13 & 3)] == 0 {
                    *pen = (s >> 4 & 0x1F0) | (s & 0xF);
                }
            }
            v.pens[y] = line.pens;
        }
    }

    /// Finishes the frame's picture: the palette applies to all of it.
    fn finish_picture(&mut self) {
        let rest = self.video.picture.rest();
        self.draw(rest);
        for (y, pens) in self.video.pens.iter().enumerate() {
            for (out, &pen) in self.video.picture.line(y).iter_mut().zip(pens) {
                *out = (self.palette[usize::from(pen & 0x7FF)] | 0xFF00_0000).to_le_bytes();
            }
        }
    }

    #[cold]
    fn read_io(&mut self, addr: u32, now: u64) -> u32 {
        let at = (addr as usize) >> 2;
        match addr {
            0x10_0000..=0x10_0007 => 0xFFFF_FFFF,
            0x11_0000..=0x11_1FFF => u32::from(self.sprites[at & 0x7FF]) | 0xFFFF_0000,
            0x12_8000..=0x12_FFFF => {
                let [a, b, c] = self.ports;
                u32::from(self.prot.read_data((at as u16 & 0x1FFF) << 1 & 0x7FF, a, b, c).0)
            }
            0x13_0000..=0x13_1FFF => self.palette[at & 0x7FF],
            0x14_8000..=0x14_800F => u32::from(match at & 3 {
                1 => self.irq.scanline_r(),
                2 => {
                    self.replan = true;
                    self.irq.raster_irq_ack_r()
                }
                3 => {
                    let (line, along) = self.beam.position(now);
                    let hblank = along >= 723;
                    let vblank = !(8..VBLANK).contains(&line);
                    0x80 | self.irq.status_r(vblank) | u8::from(hblank)
                }
                _ => 0,
            }),
            0x16_8000..=0x16_8003 => {
                let busy = self.sound.busy(self.beam.ticks(now, CRYSTAL));
                self.dips | if busy { 0x7F00_0000 } else { 0xFF00_0000 }
            }
            0x18_0000..=0x18_001F => u32::from(self.tiles[0].control_r(at & 7)) | 0xFFFF_0000,
            0x19_0000..=0x19_3FFF => u32::from(self.tiles[0].vram_r(0, at & 0x7FF)) | 0xFFFF_0000,
            0x19_4000..=0x19_5FFF => u32::from(self.tiles[0].vram_r(1, at & 0x7FF)) | 0xFFFF_0000,
            0x1A_0000..=0x1A_3FFF => self.scroll[0].read(at),
            0x1A_4000..=0x1A_5FFF => self.scroll[1].read(at),
            0x1C_0000..=0x1C_001F => u32::from(self.tiles[1].control_r(at & 7)) | 0xFFFF_0000,
            0x1D_0000..=0x1D_1FFF => u32::from(self.tiles[1].vram_r(0, at & 0x7FF)) | 0xFFFF_0000,
            0x1D_4000..=0x1D_5FFF => u32::from(self.tiles[1].vram_r(1, at & 0x7FF)) | 0xFFFF_0000,
            0x1E_0000..=0x1E_3FFF => self.scroll[2].read(at),
            0x1E_4000..=0x1E_5FFF => self.scroll[3].read(at),
            _ => 0,
        }
    }

    #[inline(never)]
    fn write_io(&mut self, addr: u32, data: u32, mask: u32, now: u64) {
        let at = (addr as usize) >> 2;
        let (half, half_mask) = (data as u16, mask as u16);
        match addr {
            0x10_0000..=0x10_0003 => {
                self.shown.copy_from_slice(&*self.sprites);
                self.video.layer_valid = false;
            }
            0x11_0000..=0x11_1FFF => merge16(&mut self.sprites[at & 0x7FF], data, mask),
            0x12_8000..=0x12_FFFF if half_mask != 0 => {
                let at = (at as u16 & 0x1FFF) << 1 & 0x7FF;
                if let (_, Some(command)) = self.prot.write_data(at, half, half_mask) {
                    self.sound.command(command, self.beam.ticks(now, CRYSTAL));
                }
            }
            0x13_0000..=0x13_1FFF => {
                let cell = &mut self.palette[at & 0x7FF];
                *cell = merge(*cell, data, mask);
            }
            0x14_8000..=0x14_800F if mask & 0xFF != 0 => {
                match at & 3 {
                    0 => self.irq.control_w(data as u8),
                    1 => self.irq.scanline_w(data as u8),
                    2 => self.irq.vblank_irq_ack_w(),
                    _ => {}
                }
                self.replan = true;
            }
            0x17_8000..=0x17_8003 => self.priority = data,
            0x18_0000..=0x18_001F | 0x1C_0000..=0x1C_001F => {
                self.catch_up_picture(now);
                self.tiles[addr as usize >> 18 & 1].control_w(at & 7, half, half_mask);
            }
            0x19_0000..=0x19_3FFF => self.tiles[0].vram_w(0, at & 0x7FF, half, half_mask),
            0x19_4000..=0x19_5FFF => self.tiles[0].vram_w(1, at & 0x7FF, half, half_mask),
            0x1A_0000..=0x1A_3FFF => self.scroll[0].write(at, data, mask),
            0x1A_4000..=0x1A_5FFF => self.scroll[1].write(at, data, mask),
            0x1D_0000..=0x1D_1FFF => self.tiles[1].vram_w(0, at & 0x7FF, half, half_mask),
            0x1D_4000..=0x1D_5FFF => self.tiles[1].vram_w(1, at & 0x7FF, half, half_mask),
            0x1E_0000..=0x1E_3FFF => self.scroll[2].write(at, data, mask),
            0x1E_4000..=0x1E_5FFF => self.scroll[3].write(at, data, mask),
            _ => {}
        }
    }

    /// The next cycle where the interrupt chip has something to do: its raster line, or the end
    /// of the frame. `true` with it for a raster line.
    fn next_event(&self, now: u64) -> (u64, bool) {
        let line = u32::from(self.irq.raster_irq_scanline);
        if !self.irq.raster_irq_masked && (8..VBLANK).contains(&line) {
            let at = self.beam.line_start(line);
            if at > now {
                return (at, true);
            }
        }
        (self.beam.end(), false)
    }
}

impl Bus for Hw {
    #[inline(always)]
    fn read32(&mut self, addr: u32, now: u64) -> u32 {
        match addr >> 15 {
            0x00..=0x1F => self.rom[addr as usize >> 2 & 0x3_FFFF],
            0x24 => word(&self.ram, addr),
            0x2C => word(&self.ram2, addr),
            _ => self.read_io(addr, now),
        }
    }

    #[inline(always)]
    fn read8(&mut self, addr: u32, now: u64) -> u8 {
        (self.read32(addr & !3, now) >> ((addr & 3) * 8)) as u8
    }

    #[inline(always)]
    fn write32(&mut self, addr: u32, val: u32, now: u64) {
        match addr >> 15 {
            0x24 => set_word(&mut self.ram, addr, val),
            0x2C => set_word(&mut self.ram2, addr, val),
            _ => self.write_io(addr, val, u32::MAX, now),
        }
    }

    #[inline(always)]
    fn write8(&mut self, addr: u32, val: u8, now: u64) {
        match addr >> 15 {
            0x24 => self.ram[addr as usize & 0x7FFF] = val,
            0x2C => self.ram2[addr as usize & 0x7FFF] = val,
            _ => {
                let all = u32::from(val) * 0x0101_0101;
                self.write_io(addr & !3, all, 0xFF << ((addr & 3) * 8), now);
            }
        }
    }

    #[inline(always)]
    fn fetch(&mut self, addr: u32) -> u32 {
        if addr < 0x10_0000 {
            self.rom[addr as usize >> 2 & 0x3_FFFF]
        } else {
            self.read32(addr, 0)
        }
    }

    #[inline(always)]
    fn irq(&self) -> bool {
        self.irq.raster2_line || self.irq.vblank_line
    }

    #[inline(always)]
    fn wants_stop(&self) -> bool {
        self.replan
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        matches!(addr >> 15, 0..=0x1F | 0x24 | 0x2C)
    }
}

/// The board.
pub struct Captaven {
    desc: &'static RomSetDesc,
    cpu: Arm26,
    hw: Hw,
    mixer: AudioMixer,
    config: DriverConfig,
}

impl Captaven {
    /// Puts the board together from `set`'s ROMs.
    ///
    /// # Errors
    /// When a region is missing.
    pub fn new(set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let mut tiles1 = set.require_region("tiles1")?.to_vec();
        deco56_decrypt_gfx(&mut tiles1);
        // Each 1 MiB ROM holds a quarter of four pairs of planes.
        let mut tiles2 = vec![0; 0x50_0000];
        for (n, rom) in set.require_region("tiles2")?.chunks_exact(0x4_0000).enumerate() {
            tiles2[n % 4 * 0x14_0000 + n / 4 * 0x4_0000..][..0x4_0000].copy_from_slice(rom);
        }
        deco56_decrypt_gfx(&mut tiles2);
        let mut chip = DecoSpr::new();
        (chip.alt_format, chip.raw_shift) = (true, 8);
        let mut back = Deco16Ic::new(Deco16Size::Size32x32, Deco16Size::Size32x32, 4, 0);
        back.layers[0].colour_mask = 3;
        back.layers[1].colour_mask = 0;
        let samples = [set.require_region("oki1")?, set.require_region("oki2")?];
        let mut board = Self {
            desc: set.desc,
            cpu: arm::cpu(),
            hw: Hw {
                rom: arm::program(set.require_region("maincpu")?),
                ram: arm::ram(),
                ram2: arm::ram(),
                sprites: Box::new([0; 0x800]),
                shown: Box::new([0; 0x800]),
                palette: Box::new([0; 0x800]),
                tiles: [
                    Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0x20, 0x30),
                    back,
                ],
                scroll: [0x1000, 0x800, 0x1000, 0x800].map(ScrollRam::new),
                priority: 0,
                irq: DecoIrq::new(),
                prot: DecoProtChip::new_deco146(),
                sound: Sound::new(
                    true,
                    set.require_region("audiocpu")?,
                    samples,
                    [0.42, 1.0, 0.35],
                ),
                beam: Beam::new(CLOCK, (CLOCK, 442 * 274), 274, VBLANK, Blank::Lines(34)),
                replan: false,
                ports: [0xFFFF; 3],
                dips: 0xFF_7FFF,
                video: Video {
                    chars: decode_pairs(&tiles1, 2, 8),
                    tiles: decode_pairs(&tiles1, 2, 16),
                    back: decode_pairs(&tiles2, 4, 16),
                    sprite_gfx: decode_pairs(set.require_region("sprites")?, 2, 16),
                    chip,
                    layer: vec![0; WIDTH * HEIGHT],
                    layer_valid: false,
                    pens: vec![[0; WIDTH]; HEIGHT],
                    picture: Picture::default(),
                },
                render: true,
            },
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            config: *config,
        };
        board.apply_config(config);
        board.reset();
        Ok(board)
    }

    fn set_inputs(&mut self, input: &FrameInput) {
        let mut third = inputs::sticks(input, 2, 2, false);
        third = inputs::low(third, 7, inputs::service(input));
        self.hw.ports = [inputs::sticks(input, 0, 2, true), inputs::coins(input, 4), third];
        // Both start buttons held through a reset open the test mode.
        if inputs::test(input) {
            self.hw.ports[0] &= !0x8080;
        }
    }
}

impl ArcadeDriver for Captaven {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Data East 101 (ARM, 7 MHz), HuC6280, YM2151, 2x MSM6295, DECO 146, 2x 56, 52".into()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.set_inputs(input);
        let hw = &mut self.hw;
        hw.render = render_video;
        hw.video.layer_valid = false;
        hw.sound.set_render(render_audio);
        if hw.beam.begin() {
            hw.irq.vblank_irq = true;
            hw.irq.vblank_line = true;
        }
        loop {
            hw.replan = false;
            let (at, raster) = hw.next_event(self.cpu.cycles());
            arm::run(&mut self.cpu, hw, at);
            if self.cpu.cycles() < at {
                continue;
            }
            if !raster {
                break;
            }
            let line = u16::from(hw.irq.raster_irq_scanline);
            hw.irq.step_scanline(line, 8, VBLANK as u16 - 1);
        }
        if render_video {
            hw.finish_picture();
        }
        self.mixer.begin_frame(hw.beam.samples(DEFAULT_SAMPLE_RATE));
        hw.sound.end_frame(hw.beam.ticks(hw.beam.end(), CRYSTAL), &mut self.mixer);
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        let hw = &mut self.hw;
        hw.ram.fill(0);
        hw.ram2.fill(0);
        hw.sprites.fill(0);
        hw.shown.fill(0);
        hw.palette.fill(0);
        hw.tiles.iter_mut().for_each(Deco16Ic::reset);
        hw.scroll.iter_mut().for_each(ScrollRam::reset);
        hw.priority = 0;
        hw.irq.reset();
        hw.prot.reset();
        hw.sound.reset();
        hw.beam.reset();
        self.cpu = arm::cpu();
        self.cpu.set_idle_skip(self.config.cpu != CpuMode::Plain);
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.hw.video.picture.frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.hw.beam.percent = config.cpu_speed_percent.clamp(25, 400);
        self.cpu.set_idle_skip(config.cpu != CpuMode::Plain);
        let or = |dip: u8, stock: u8| if dip == 0 { stock } else { dip };
        let hard = match config.difficulty {
            Difficulty::Default | Difficulty::Normal => 0x0C,
            Difficulty::Easiest | Difficulty::Easy => 0x08,
            Difficulty::Hard => 0x04,
            Difficulty::Hardest => 0x00,
        };
        let third = if config.free_play { 0xDF } else { 0xFF };
        let second = or(config.dip_b, 0x73 | hard);
        self.hw.dips = u32::from_le_bytes([or(config.dip_a, 0xFF), second, third, 0]);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CAVN", 1, |io, _| {
            self.cpu.state(io);
            let hw = &mut self.hw;
            io.bytes(&mut hw.ram[..]);
            io.bytes(&mut hw.ram2[..]);
            u16::states(&mut hw.sprites[..], io);
            u16::states(&mut hw.shown[..], io);
            u32::states(&mut hw.palette[..], io);
            hw.tiles.iter_mut().for_each(|t| t.state(io));
            hw.scroll.iter_mut().for_each(|s| s.state(io));
            hw.priority.state(io);
            hw.irq.state(io);
            hw.prot.state(io);
            hw.sound.state(io);
            hw.beam.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.ram[..])
    }

    fn control_hints(&self) -> Vec<cab_board::ControlHint> {
        vec![("Left stick, D-pad", "move"), ("A", "attack"), ("B", "jump")]
    }
}

/// Creates the board.
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Captaven::new(set, config)?))
}
