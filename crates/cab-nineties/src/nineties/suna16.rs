//! SunA's 68000 boards: Back Street Soccer, Ultra Balloon and Best of Best. All that they draw is sprites that are
//! made of 8x8 tiles.
//!
//! A port of MAME 0.289's `src/mame/suna/suna16.cpp` and `suna16_v.cpp` (BSD-3-Clause, Luca
//! Elia).

use cab_board::m68k::{self, Irqs};
use cab_gaelco::gaelco::common::{Dips, FrameClock, merge, rom_words, xbgr555};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::canvas::{Canvas, Cell, Layout, Tiles};
use super::kit::{low_bits, rams};
use super::suna_sound::Sound;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "suna16";

const SIZE: (usize, usize) = (256, 224);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Soccer,
    Balloon,
    Best,
}

/// Where a board has its parts.
struct Places {
    clock: u64,
    ram: usize,
    palette: u32,
    sprites: u32,
    ports: u32,
    dips: Dips,
}

impl Kind {
    const fn places(self) -> Places {
        match self {
            Self::Soccer => Places {
                clock: 8_000_000,
                ram: 0x20_0000,
                palette: 0x40_0000,
                sprites: 0x60_0000,
                ports: 0xA0_0000,
                dips: Dips {
                    idle: [0xFF, 0xFF],
                    free: [0, 0],
                    difficulty: (0, 0x18, [0x10, 0x18, 0x08, 0x00]),
                },
            },
            Self::Balloon => Places {
                clock: 8_000_000,
                ram: 0x80_0000,
                palette: 0x20_0000,
                sprites: 0x40_0000,
                ports: 0x60_0000,
                // Demo sounds.
                dips: Dips {
                    idle: [0xFF, 0x7F],
                    free: [0, 0],
                    difficulty: (0, 0x60, [0x40, 0x60, 0x20, 0x00]),
                },
            },
            Self::Best => Places {
                clock: 6_000_000,
                ram: 0x58_0000,
                palette: 0x54_0000,
                sprites: 0x5C_0000,
                ports: 0x50_0000,
                // Normal difficulty, demo sounds and play time.
                dips: Dips {
                    idle: [0x77, 0xFD],
                    free: [0, 0],
                    difficulty: (0, 0x18, [0x18, 0x10, 0x08, 0x00]),
                },
            },
        }
    }
}

/// The board behind the 68000's bus.
struct Board {
    kind: Kind,
    places: Places,
    rom: Vec<u16>,
    /// Best of Best's second ROM.
    data: Vec<u16>,
    ram: Vec<u16>,
    /// RAM behind the palette.
    spare: Vec<u16>,
    palette: Vec<u16>,
    colours: Vec<[u8; 4]>,
    /// Which half of the palette the program sees and the sprites use.
    bank: usize,
    flip: bool,
    /// Each chip's lists and tiles.
    sprites: Vec<u16>,
    protection: u8,
    sound: Sound,
    clock: u64,
    irqs: Irqs,
    ports: [u16; 6],
}

impl Board {
    #[inline(never)]
    fn read_parts(&mut self, addr: u32, _at: u64) -> u16 {
        let word = addr as usize >> 1;
        let p = &self.places;
        let window = if self.kind == Kind::Best { 0x1000 } else { 0x200 };
        if self.kind == Kind::Best && addr >> 20 == 2 {
            return self.data.get(word & 0x7_FFFF).copied().unwrap_or(0xFFFF);
        }
        if let Some(&port) = self.ports.get((addr.wrapping_sub(p.ports) >> 1) as usize) {
            return port;
        }
        let at = addr.wrapping_sub(p.palette);
        if at < window {
            return self.palette[self.bank * 0x100 + (at >> 1) as usize];
        }
        if let Some(&w) = self.spare.get(at as usize >> 1).filter(|_| at < 0x1_0000) {
            return w;
        }
        if let Some(place) = self.sprite_place(addr) {
            return self.sprites[place];
        }
        match (self.kind, addr) {
            (Kind::Best, 0x50_0018) => 0xFF00 | u16::from(self.protection),
            (Kind::Balloon, 0xA0_0010) => {
                let both = |mask: u8| self.protection & mask == mask;
                0xFF00 | u16::from(both(0x03)) << 1 | u16::from(both(0x30))
            }
            (Kind::Balloon, 0xA0_0310) => 0xFF03,
            (Kind::Balloon, 0xA0_0000..=0xA0_FFFF) => 0xFF00,
            _ => 0xFFFF,
        }
    }

    /// The word of the sprites' RAM at `addr`.
    fn sprite_place(&self, addr: u32) -> Option<usize> {
        let addr = if self.kind == Kind::Balloon { addr & !0x1E_0000 } else { addr };
        let place = addr.wrapping_sub(self.places.sprites) as usize >> 1;
        (place < self.sprites.len()).then_some(place)
    }

    #[inline(never)]
    fn write_parts(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let low = val as u8;
        let port = addr.wrapping_sub(self.places.ports);
        if port < 0x20 {
            if mask & 0xFF == 0 {
                return;
            }
            match (self.kind, port) {
                (_, 0) => {
                    self.sound.run_to(at, self.clock);
                    self.sound.send(low);
                }
                (Kind::Soccer, 2) | (Kind::Balloon, 4) => {
                    self.flip = low & 1 != 0;
                    self.bank = usize::from(low >> 2 & 1);
                }
                (Kind::Best, 2) => self.flip = low & 0x10 != 0,
                (Kind::Best, 8) => {
                    self.protection ^= match low {
                        0x00 => 9,
                        0x08 => 2,
                        0x0C => 3,
                        _ => 0,
                    };
                }
                _ => {}
            }
            return;
        }
        let window = if self.kind == Kind::Best { 0x1000 } else { 0x200 };
        let at = addr.wrapping_sub(self.places.palette);
        if at < window {
            let place = self.bank * 0x100 + (at >> 1) as usize;
            merge(&mut self.palette[place], val, mask);
            self.colours[place] = xbgr555(self.palette[place]);
        } else if let Some(w) = self.spare.get_mut(at as usize >> 1) {
            merge(w, val, mask);
        } else if let Some(place) = self.sprite_place(addr) {
            merge(&mut self.sprites[place], val, mask);
        } else if addr == 0xA0_0000 && self.kind == Kind::Balloon && mask & 0xFF != 0 {
            self.protection = low;
        }
    }
}

super::kit::bus_68000!(self, Board, self.places.ram, 0);

/// The board.
struct SunaDriver {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    /// The tiles of each chip.
    tiles: Vec<Tiles>,
    clock: FrameClock,
    canvas: Canvas,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl SunaDriver {
    /// Draws the list of a chip, the last sprite in front.
    fn draw(&mut self, chip: usize) {
        let b = &self.board;
        let (ram, more) = b.sprites[chip * 0x1_0000..][..0x1_0000].split_at(0x8000);
        let colours = b.colours.len() / 16;
        for n in (0x7E00..0x8000).step_by(2) {
            let (first, second, size) = (ram[n], ram[n + 1], more[n]);
            let page = usize::from(first >> 12 | second >> 5 & 0x10) * 0x400;
            let mut column = usize::from(first >> 8 & 15) * 2;
            let row = usize::from(size & 15) * 2;
            let (wide, high, below) = match size >> 6 & 3 {
                0 => (2, 2, 0x100),
                1 => (4, 4, 0x100),
                2 => (2, 32, 0x130),
                _ => (4, 32, 0x120),
            };
            let mirrored = wide == 4 && column & 2 != 0;
            if wide == 4 {
                column &= !2;
            }
            let x = i32::from(second & 0xFF) - i32::from(second & 0x100);
            let y = below - i32::from(first & 0xFF) - high as i32 * 8;
            for line in 0..high {
                for step in 0..wide {
                    let from = if mirrored { wide - 1 - step } else { step };
                    let place = page + ((column + from) & 31) * 32 + ((row + line) & 31);
                    let (tile, attr) = (ram[place], usize::from(more[place]));
                    let mut flip = ((tile & 0x4000 != 0) != mirrored, tile & 0x8000 != 0);
                    let mut at = (x + step as i32 * 8, (y + line as i32 * 8) & 0xFF);
                    if b.flip {
                        at = (248 - at.0, 248 - at.1);
                        flip = (!flip.0, !flip.1);
                    }
                    let cell = Cell {
                        code: usize::from(tile & 0x3FFF) | usize::from(second >> 12) << 14,
                        pens: ((attr + b.bank * 16) % colours * 16) as u16,
                        flip,
                    };
                    self.canvas.sprite(&self.tiles[chip], cell, at, 15, None);
                }
            }
        }
    }
}

impl ArcadeDriver for SunaDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.board.kind {
            Kind::Soccer => "SunA (MC68000 @ 8 MHz + 3x Z80 + YM2151)",
            Kind::Balloon => "SunA (MC68000 @ 8 MHz + 2x Z80 + YM2151)",
            Kind::Best => "SunA (MC68000 @ 6 MHz + 2x Z80 + YM3526 + AY-3-8910)",
        }
        .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        const KEYS: [(u16, u16); 7] = [
            (ArcadePad::UP, 0x01),
            (ArcadePad::DOWN, 0x02),
            (ArcadePad::LEFT, 0x04),
            (ArcadePad::RIGHT, 0x08),
            (ArcadePad::BTN1, 0x10),
            (ArcadePad::BTN2, 0x20),
            (ArcadePad::BTN3, 0x40),
        ];
        const MORE: [(u16, u16); 5] = [
            (ArcadePad::BTN4, 0x200),
            (ArcadePad::BTN5, 0x400),
            (ArcadePad::BTN6, 0x800),
            (ArcadePad::START, 0x4000),
            (ArcadePad::COIN, 0x8000),
        ];
        let b = &mut self.board;
        let kept = b.ports;
        let test = input.service_active || input.pads[0].has(ArcadePad::TEST);
        match b.kind {
            Kind::Soccer => {
                for (port, &pad) in b.ports.iter_mut().zip(&input.pads) {
                    *port = low_bits(pad, &KEYS) & low_bits(pad, &[(ArcadePad::START, 0x80)]);
                }
                for (n, &pad) in input.pads.iter().enumerate() {
                    b.ports[5] &= low_bits(pad, &[(ArcadePad::COIN, 0x10 << n)]);
                }
            }
            kind => {
                for (port, &pad) in b.ports[..2].iter_mut().zip(&input.pads) {
                    *port = low_bits(pad, &KEYS) & low_bits(pad, &MORE);
                }
                if kind == Kind::Balloon {
                    b.ports[0] &= low_bits(input.pads[0], &[(ArcadePad::SERVICE, 0x1000)]);
                }
                if test {
                    b.ports[2] &= if kind == Kind::Best { !0x40 } else { !0x80 };
                }
            }
        }

        // A frame starts at vertical blank, below line 239.
        let (start, end) = self.clock.bounds(self.cpu.cycles());
        if let Some(start) = start {
            b.irqs.raise_on(&mut self.cpu, 1, FrameClock::irq_at(start));
        }
        if b.kind != Kind::Balloon {
            let first = start.unwrap_or(0);
            let top = first + (end - first) / 16;
            crate::trace::run_m68k(&mut self.cpu, &mut self.board, top, |_| true);
            self.board.irqs.raise_on(&mut self.cpu, 2, FrameClock::irq_at(top));
        }
        crate::trace::run_m68k(&mut self.cpu, &mut self.board, end, |_| true);

        let b = &mut self.board;
        b.ports = kept;
        self.mixer.begin_frame(self.clock.out_samples());
        b.sound.run_to(end, b.clock);
        b.sound.mix(&mut self.mixer);
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.canvas.clear(0xFF);
            for chip in 0..self.tiles.len() {
                self.draw(chip);
            }
            self.canvas.show(&self.board.colours, &mut self.fb);
        }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        for ram in [&mut b.ram, &mut b.spare, &mut b.palette, &mut b.sprites] {
            ram.fill(0);
        }
        b.colours.fill([0, 0, 0, 255]);
        (b.bank, b.flip, b.protection) = (0, false, 0);
        b.sound.reset();
        b.irqs = Irqs::default();
        m68k::reset(&mut self.cpu, b);
        self.clock.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SIZE.0 as u32, height: SIZE.1 as u32, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.clock.set_speed(config.cpu_speed_percent);
        let b = &mut self.board;
        b.clock = self.clock.now();
        let [low, high] = b.places.dips.apply(config);
        b.ports = [0xFFFF; 6];
        let word = u16::from_be_bytes([high, low]);
        match b.kind {
            Kind::Soccer => b.ports[4] = word,
            Kind::Balloon => {
                (b.ports[2], b.ports[3]) = (0xFF00 | u16::from(low), 0xFF00 | u16::from(high));
            }
            Kind::Best => b.ports[2] = word,
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SUNA", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            let words = &mut [&mut b.ram, &mut b.spare, &mut b.palette, &mut b.sprites];
            if !rams(io, words) {
                return;
            }
            let mut bank = b.bank as u8;
            bank.state(io);
            b.bank = usize::from(bank & 1);
            b.flip.state(io);
            b.protection.state(io);
            b.sound.state(io);
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            self.clock.state(io);
            if io.loading() {
                for (to, &word) in b.colours.iter_mut().zip(&b.palette) {
                    *to = xbgr555(word);
                }
            }
        });
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.ram)
    }
}

/// 8x8 tiles of 4 bits a pixel in two bytes a line, the other way round.
fn tiles(rom: &[u8]) -> Tiles {
    let rom: Vec<u8> = rom.iter().map(|b| !b).collect();
    let lines: [usize; 8] = std::array::from_fn(|y| y * 32);
    let layout = Layout {
        planes: &[8, 12, 0, 4],
        columns: &[3, 2, 1, 0, 19, 18, 17, 16],
        lines: &lines,
        step: 256,
    };
    Tiles::new(&rom, &layout, rom.len() / 32)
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
    let kind = match rom_set.desc.canonical_parent() {
        "uballoon" => Kind::Balloon,
        "bestbest" => Kind::Best,
        _ => Kind::Soccer,
    };
    let places = kind.places();
    let mut rom = rom_words(region("maincpu")?);
    let program = region("audiocpu")?;
    let mut graphics = vec![tiles(region("gfx1")?)];
    let mut data = Vec::new();
    // Full scale is 1,024 for the YM2151 and 256 for the DACs.
    let sound = match kind {
        Kind::Soccer => Sound::fm(program, &[region("pcm1")?, region("pcm2")?], 0x1000, (205, 51)),
        Kind::Balloon => Sound::fm(program, &[region("pcm1")?], 0x400, (512, 64)),
        Kind::Best => {
            graphics.push(tiles(region("gfx2")?));
            data = rom_words(region("user1")?);
            // Four times one after the other.
            rom = rom.repeat(4);
            Sound::best(program, region("pcm1")?)
        }
    };
    let best = kind == Kind::Best;
    let entries = if best { 0x800 } else { 0x200 };
    let clock = if best {
        FrameClock::with_unit(places.clock, 591_734, 10_000)
    } else {
        FrameClock::new(places.clock, 6_000)
    };
    let mut driver = SunaDriver {
        desc: rom_set.desc,
        cpu: Cpu::new(),
        board: Board {
            kind,
            rom,
            data,
            ram: vec![0; if best { 0x8000 } else { 0x2000 }],
            spare: vec![0; if best { 0x8000 } else { 0x800 }],
            palette: vec![0; entries],
            colours: vec![[0, 0, 0, 255]; entries],
            bank: 0,
            flip: false,
            sprites: vec![0; graphics.len() * 0x1_0000],
            protection: 0,
            sound,
            clock: places.clock,
            irqs: Irqs::default(),
            ports: [0xFFFF; 6],
            places,
        },
        tiles: graphics,
        clock,
        canvas: Canvas::new(SIZE, (0, 16)),
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
