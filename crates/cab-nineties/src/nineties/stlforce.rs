//! Electronic Devices' board of Steel Force and Twin Brats: a 68000 at 15 MHz, three maps of 16x16 tiles that can
//! scroll each line, a text map, sprites that a command copies to the screen, an MSM6295 and a 93C46.
//!
//! A port of MAME 0.289's `src/mame/edevices/stlforce.cpp` (BSD-3-Clause, David Haywood) and `edevices.cpp`
//! (BSD-3-Clause, Pierpaolo Prazzoli, David Haywood).

use cab_board::m68k::{self, Irqs};
use cab_gaelco::gaelco::common::{BankedOki, FrameClock, OKI_GAIN, pal5, rom_words};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_eeprom::microwire16::Eeprom93c46;
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::canvas::{Canvas, Cell, Layout, Map, Tiles};
use super::kit::{low_bits, rams};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "stlforce";

/// Words of RAM from 100000: the maps, their line scrolls and registers, the palette and the sprites.
const BG: usize = 0;
const TEXT: usize = 0xC00;
const SCROLLS: usize = 0x1800;
const REGS: usize = 0x1E00;
const PALETTE: usize = 0x2000;
const SPRITES: usize = 0x4000;
/// The vertical blank, in microseconds from the start of a frame.
const BLANK_US: u64 = 2_500;

/// The board behind the 68000's bus.
struct Board {
    twin: bool,
    rom: Vec<u16>,
    ram: Vec<u16>,
    /// The sprites as the last command left them on the screen.
    shown: Vec<u16>,
    /// Every second write to the sprite register is a command.
    second: bool,
    oki: BankedOki,
    eeprom: Eeprom93c46,
    clock: u64,
    blank_until: u64,
    irqs: Irqs,
    ports: [u16; 2],
}

impl Board {
    #[inline(never)]
    fn read_parts(&mut self, addr: u32, at: u64) -> u16 {
        match addr {
            0x40_0000 => self.ports[0],
            0x40_0002 => {
                let mut v = self.ports[1] & !0x50;
                if at >= self.blank_until {
                    v |= 0x10;
                }
                v | u16::from(self.eeprom.output()) << 6
            }
            0x41_0000 => {
                self.oki.run_to(at, self.clock);
                0xFF00 | u16::from(self.oki.read())
            }
            _ => 0xFFFF,
        }
    }

    #[inline(never)]
    fn write_parts(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let low = val as u8;
        match addr {
            0x40_0010 if mask & 0xFF != 0 => {
                self.eeprom.wire(low & 2 != 0, low & 4 != 0, low & 1 != 0)
            }
            0x40_0012 if mask & 0xFF00 != 0 && self.twin => {
                self.oki.run_to(at, self.clock);
                self.oki.set_bank((val >> 8) as u8 & 3);
            }
            0x40_001E => self.sprite_command(val),
            0x41_0000 if mask & 0xFF != 0 => {
                self.oki.run_to(at, self.clock);
                self.oki.write(low);
            }
            _ => {}
        }
    }

    /// 0 clears the sprites on the screen, 0xD keeps them, and the rest copies them from their RAM.
    fn sprite_command(&mut self, data: u16) {
        if self.second {
            match data & 15 {
                0 => {
                    self.shown.fill(0);
                    self.second = false;
                }
                0xD => {}
                _ => self.shown.copy_from_slice(&self.ram[SPRITES..SPRITES + 0x400]),
            }
        }
        self.second = !self.second;
    }
}

super::kit::bus_68000!(self, Board, 0x10_0000, 0);

/// Five bits each of blue, green and red from the top down.
fn colour(w: u16) -> [u8; 4] {
    [pal5(w), pal5(w >> 5), pal5(w >> 10), 255]
}

/// The board.
struct ForceDriver {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    /// Sprites, the text and the back, low and high maps.
    tiles: [Tiles; 5],
    colours: Vec<[u8; 4]>,
    size: (usize, usize),
    clock: FrameClock,
    canvas: Canvas,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl ForceDriver {
    fn render(&mut self) {
        let b = &self.board;
        let ram = &b.ram;
        let regs = &ram[REGS..REGS + 8];
        for (n, c) in self.colours.iter_mut().enumerate() {
            *c = colour(ram[PALETTE + n]);
        }
        self.canvas.clear(0);
        // The back map, the low and the high one: each scrolls one pixel less than the one before.
        for layer in 0..3 {
            if regs[5] >> layer & 1 == 0 {
                continue;
            }
            let map = Map {
                tiles: &self.tiles[2 + layer],
                size: (64, 16),
                clear: (layer > 0).then_some(0),
                mark: 1 << layer,
            };
            let scroll = &ram[SCROLLS + layer * 0x200..][..256];
            let lines = regs[6] >> (layer * 2) & 1 != 0;
            let (dx, dy) = (18 - layer as i32, i32::from(regs[1 + layer]) + 1);
            let base = BG + layer * 0x400;
            self.canvas.map(
                &map,
                |line| {
                    let y = dy + line;
                    let row = if lines { (y & 255) as usize } else { 0 };
                    (i32::from(scroll[row]) + dx, y)
                },
                |column, row| {
                    let w = ram[base + column * 16 + row];
                    Cell {
                        code: usize::from(w & 0x1FFF),
                        pens: (w >> 13) * 16 + 128 * layer as u16,
                        flip: (false, false),
                    }
                },
            );
        }
        if regs[5] & 8 != 0 {
            let text = Map { tiles: &self.tiles[1], size: (64, 32), clear: Some(0), mark: 0x10 };
            self.canvas.map(
                &text,
                |line| (i32::from(regs[0]) + 15, i32::from(regs[4]) + 1 + line),
                |column, row| {
                    let w = ram[TEXT + row * 64 + column];
                    Cell {
                        code: usize::from(w & 0x1FFF),
                        pens: 384 + (w >> 13) * 16,
                        flip: (false, false),
                    }
                },
            );
        }
        if regs[5] & 0x10 != 0 {
            self.sprites();
        }
        self.canvas.show(&self.colours, &mut self.fb);
    }

    /// The sprites from the last, each a column of up to 16 tiles, shown again 1024 to the left and 512 up; a
    /// sprite is behind the layers above its priority.
    fn sprites(&mut self) {
        let x_offset = if self.board.twin { -2 } else { 7 };
        for e in self.board.shown.as_chunks::<4>().0.iter().rev() {
            if e[0] & 0x800 == 0 {
                continue;
            }
            let y = 0x1FF - i32::from(e[0] & 0x1FF);
            let x = i32::from(e[3] & 0x3FF) - x_offset;
            let pri = [2, 4, 0xC, 0xE][usize::from(e[1] >> 4 & 3)];
            let hidden = !((1u32 << (pri + 1)) - 1);
            let pens = 1024 + (e[1] & 15) * 16;
            let flip = (e[1] & 0x200 != 0, false);
            for i in 0..=i32::from(e[0] >> 12) {
                let tile = Cell { code: usize::from(e[2]) + i as usize, pens, flip };
                for (dx, dy) in [(0, 0), (-1024, 0), (0, -512), (-1024, -512)] {
                    self.canvas.sprite(
                        &self.tiles[0],
                        tile,
                        (x + dx, y + dy + i * 16),
                        0,
                        Some(hidden),
                    );
                }
            }
        }
    }
}

impl ArcadeDriver for ForceDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Electronic Devices (MC68000 @ 15 MHz + MSM6295)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        const KEYS: [(u16, u16); 8] = [
            (ArcadePad::UP, 0x01),
            (ArcadePad::DOWN, 0x02),
            (ArcadePad::LEFT, 0x04),
            (ArcadePad::RIGHT, 0x08),
            (ArcadePad::BTN1, 0x10),
            (ArcadePad::BTN2, 0x20),
            (ArcadePad::BTN3, 0x40),
            (ArcadePad::START, 0x80),
        ];
        let [p1, p2] = [input.pads[0], input.pads[1]];
        let b = &mut self.board;
        b.ports[0] = low_bits(p1, &KEYS) & 0xFF | low_bits(p2, &KEYS) << 8;
        b.ports[1] = low_bits(p1, &[(ArcadePad::COIN, 1)]) & low_bits(p2, &[(ArcadePad::COIN, 2)]);
        if input.service_active || p1.has(ArcadePad::TEST) {
            b.ports[1] &= !8;
        }

        let (start, end) = self.clock.bounds(self.cpu.cycles());
        let first = start.unwrap_or(0);
        b.blank_until = first + b.clock * BLANK_US / 1_000_000;
        if let Some(start) = start {
            b.irqs.raise_on(&mut self.cpu, 4, FrameClock::irq_at(start));
        }
        crate::trace::run_m68k(&mut self.cpu, &mut self.board, end, |_| true);
        let b = &mut self.board;
        self.mixer.begin_frame(self.clock.out_samples());
        b.oki.run_to(end, b.clock);
        b.oki.mix(&mut self.mixer, OKI_GAIN);
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        b.ram.fill(0);
        b.shown.fill(0);
        b.second = false;
        b.irqs = Irqs::default();
        b.eeprom.power_on();
        m68k::reset(&mut self.cpu, b);
        let now = self.cpu.cycles();
        b.oki.reset(now, b.clock);
        b.oki.set_bank(0);
        self.clock.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.size.0 as u32, height: self.size.1 as u32, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.clock.set_speed(config.cpu_speed_percent);
        self.board.clock = self.clock.now();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"STLF", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            if !rams(io, &mut [&mut b.ram, &mut b.shown]) {
                return;
            }
            b.second.state(io);
            b.oki.state(io);
            b.eeprom.state(io);
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            self.clock.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.board.eeprom.data()[..])
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.board.eeprom.load(data);
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.ram)
    }
}

/// Creates the board of `rom_set`.
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let region = |name: &str| rom_set.require_region(name);
    let twin = rom_set.desc.canonical_parent() == "twinbrat";
    let gfx = region("tiles")?;
    let sprites = region("sprites")?;
    let nibble = [4, 0, 12, 8, 20, 16, 28, 24];
    // 8x8 tiles of packed nibbles, low one first; a 16x16 tile is four of them, down then across.
    let small_columns: [usize; 8] = nibble;
    let small_lines: [usize; 8] = std::array::from_fn(|y| y * 32);
    let big_columns: [usize; 16] = std::array::from_fn(|x| nibble[x % 8] + x / 8 * 512);
    let big_lines: [usize; 16] = std::array::from_fn(|y| y % 8 * 32 + y / 8 * 256);
    let packed = [0, 1, 2, 3];
    let small = Layout { planes: &packed, columns: &small_columns, lines: &small_lines, step: 256 };
    let big = Layout { planes: &packed, columns: &big_columns, lines: &big_lines, step: 1024 };
    let quarter = sprites.len() * 2;
    let sprite_planes = [3 * quarter, 2 * quarter, quarter, 0];
    let sprite_columns: [usize; 16] = std::array::from_fn(|x| if x < 8 { 135 - x } else { 15 - x });
    let sprite_lines: [usize; 16] = std::array::from_fn(|y| y * 8);
    let sprite = Layout {
        planes: &sprite_planes,
        columns: &sprite_columns,
        lines: &sprite_lines,
        step: 256,
    };
    let part = |n: usize| &gfx[n * 0x8_0000..][..0x8_0000];
    let tiles = [
        Tiles::new(sprites, &sprite, sprites.len() / 4 / 32),
        Tiles::new(part(3), &small, 0x8_0000 / 32),
        Tiles::new(part(0), &big, 0x8_0000 / 128),
        Tiles::new(part(1), &big, 0x8_0000 / 128),
        Tiles::new(part(2), &big, 0x8_0000 / 128),
    ];
    let (clock, oki_hz, size, left) = if twin {
        (14_745_600, 30_000_000 / 32, (328, 240), 24)
    } else {
        (15_000_000, 1_000_000, (366, 240), 8)
    };
    let mut eeprom = Eeprom93c46::new();
    eeprom.load(region("eeprom")?);
    let mut driver = ForceDriver {
        desc: rom_set.desc,
        cpu: Cpu::new(),
        tiles,
        colours: vec![[0, 0, 0, 255]; 0x800],
        size,
        board: Board {
            twin,
            rom: rom_words(region("maincpu")?),
            ram: vec![0; 0x1_0000],
            shown: vec![0; 0x400],
            second: false,
            oki: BankedOki::new(region("oki")?, if twin { 0x2_0000 } else { 0 }).at(oki_hz),
            eeprom,
            clock,
            blank_until: 0,
            irqs: Irqs::default(),
            ports: [0xFFFF; 2],
        },
        clock: FrameClock::new(clock, 5_800),
        canvas: Canvas::new(size, (left, 0)),
        fb: Framebuffer::new(size.0 as u32, size.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
