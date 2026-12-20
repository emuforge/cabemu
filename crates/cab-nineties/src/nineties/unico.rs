//! Unico's board for Burglar X and Zero Point: a 68000, three maps of 16x16 tiles in 256 colours, sprites as wide
//! as 16 tiles between them, a YM3812 and an MSM6295.
//!
//! A port of MAME 0.289's `src/mame/unico/unico.cpp` (BSD-3-Clause, Luca Elia).

use cab_board::m68k::{self, Irqs};
use cab_gaelco::gaelco::common::{BankedOki, Dips, FrameClock, merge, rom_words};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::Cpu;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};

use super::canvas::{Canvas, Cell, Layout, Map, Tiles};
use super::kit::{Clocked, low_bits, rams};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "unico";

/// The 68000's clock in Hz.
const CLOCK: u64 = 16_000_000;
const SIZE: (usize, usize) = (384, 224);

/// The board behind the 68000's bus.
struct Board {
    rom: Vec<u16>,
    ram: Vec<u16>,
    /// The second, third and first map, and RAM behind them that nothing shows.
    maps: Vec<u16>,
    spare: Vec<u16>,
    sprites: Vec<u16>,
    /// From 80010c on.
    scroll: [u16; 11],
    palette: Vec<u16>,
    colours: Vec<[u8; 4]>,
    opl: Clocked<Opl>,
    oki: BankedOki,
    clock: u64,
    irqs: Irqs,
    /// Zero Point has guns, its inputs the other way round, and only half of the samples banked.
    guns: bool,
    ports: [u16; 4],
    /// Each player's gun down and across, player 2 first.
    aims: [u8; 4],
}

impl Board {
    /// The cycle at the stock clock, which the sound runs on.
    fn stock(&self, at: u64) -> u64 {
        if self.clock == CLOCK {
            at
        } else {
            (u128::from(at) * u128::from(CLOCK) / u128::from(self.clock)) as u64
        }
    }

    #[inline(never)]
    fn read_parts(&mut self, addr: u32, at: u64) -> u16 {
        let word = addr as usize >> 1;
        match addr {
            0x80_0000 => self.ports[0],
            0x80_0018 => self.ports[1],
            0x80_001A => self.ports[2],
            0x80_001C => self.ports[3],
            0x80_010C..=0x80_0121 => self.scroll[word - (0x80_010C >> 1)],
            0x80_0170..=0x80_017D if self.guns && addr & 3 == 0 => {
                u16::from(self.aims[word >> 1 & 3]) << 8
            }
            0x80_0188 => {
                let at = self.stock(at);
                self.oki.run_to(at, CLOCK);
                0xFF00 | u16::from(self.oki.read())
            }
            0x80_018C => {
                let at = self.stock(at);
                u16::from(self.opl.read(0, at)) << 8 | 0xFF
            }
            0x90_4000..=0x90_FFFF => self.maps[word - (0x90_4000 >> 1)],
            0x92_0000..=0x92_3FFF => self.spare[word & 0x1FFF],
            0x93_0000..=0x93_07FF => self.sprites[word & 0x3FF],
            0x94_0000..=0x94_7FFF => self.palette[word & 0x3FFF],
            _ => 0xFFFF,
        }
    }

    #[inline(never)]
    fn write_parts(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let word = addr as usize >> 1;
        let high = (val >> 8) as u8;
        match addr {
            0x80_010C..=0x80_0121 => merge(&mut self.scroll[word - (0x80_010C >> 1)], val, mask),
            0x80_0188 if mask & 0xFF != 0 => {
                let at = self.stock(at);
                self.oki.run_to(at, CLOCK);
                self.oki.write(val as u8);
            }
            0x80_018A if mask & 0xFF00 != 0 => {
                let at = self.stock(at);
                self.opl.write(1, high, at);
            }
            0x80_018C if mask & 0xFF00 != 0 => {
                let at = self.stock(at);
                self.opl.write(0, high, at);
            }
            0x80_018E if mask & 0xFF00 != 0 => {
                let at = self.stock(at);
                self.oki.run_to(at, CLOCK);
                self.oki.set_bank((high & 1) + u8::from(self.guns));
            }
            0x90_4000..=0x90_FFFF => merge(&mut self.maps[word - (0x90_4000 >> 1)], val, mask),
            0x92_0000..=0x92_3FFF => merge(&mut self.spare[word & 0x1FFF], val, mask),
            0x93_0000..=0x93_07FF => merge(&mut self.sprites[word & 0x3FF], val, mask),
            0x94_0000..=0x94_7FFF => {
                let place = word & 0x3FFF;
                merge(&mut self.palette[place], val, mask);
                self.colours[place / 2] = colour(&self.palette[place & !1..]);
            }
            _ => {}
        }
    }
}

/// Six bits each of red, green and blue, at the top of three bytes.
fn colour(words: &[u16]) -> [u8; 4] {
    let [red, green] = words[0].to_be_bytes();
    let wide = |v: u8| v & 0xFC | v >> 6;
    [wide(red), wide(green), wide((words[1] >> 8) as u8), 255]
}

/// A tile's word and its attributes: colour, mirrored across and down.
fn cell(words: &[u16]) -> Cell {
    let attr = words[1];
    Cell {
        code: usize::from(words[0]),
        pens: (attr & 0x1F) << 8,
        flip: (attr & 0x20 != 0, attr & 0x40 != 0),
    }
}

/// The board.
struct UnicoDriver {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    tiles: Tiles,
    sprites: Tiles,
    clock: FrameClock,
    frame: u32,
    canvas: Canvas,
    fb: Framebuffer,
    mixer: AudioMixer,
}

super::kit::bus_68000!(self, Board, if self.guns { 0xEF_0000 } else { 0xFF_0000 }, 0);

const DIPS: Dips =
    Dips { idle: [0xF7, 0xFF], free: [0x02, 0], difficulty: (1, 0x30, [0x20, 0x30, 0x10, 0x00]) };

impl UnicoDriver {
    fn render(&mut self) {
        let b = &self.board;
        // The background is the first colour of the last palette.
        self.canvas.clear(0x1F00);
        // Each map's RAM, its scroll registers across and down, and where the picture begins in it.
        const MAPS: [(usize, usize, usize, i32); 3] =
            [(0x4000, 0, 1, 0x32), (0, 5, 10, 0x30), (0x2000, 4, 2, 0x2E)];
        for (n, (ram, across, down, left)) in MAPS.into_iter().enumerate() {
            let (x, y) = (i32::from(b.scroll[across]) + left, i32::from(b.scroll[down]) + 0x0F);
            let map = Map { tiles: &self.tiles, size: (64, 64), clear: Some(0), mark: 1 << n };
            let ram = &b.maps[ram..ram + 0x2000];
            self.canvas.map(
                &map,
                |line| (x, y + line),
                |column, row| cell(&ram[(row * 64 + column) * 2..][..2]),
            );
        }
        for e in b.sprites.as_chunks::<4>().0.iter().rev() {
            let attr = e[3];
            let wide = i32::from(attr >> 8 & 15) + 1;
            // Below all, above the first map, above the first two, above all.
            let hidden = [0xFE, 0xF0, 0xFC, 0][usize::from(attr >> 12 & 3)];
            let place = |v: u16, from: i32| {
                let v = i32::from(v) - from;
                (v & 0x1FF) - (v & 0x200)
            };
            let (x, y) = (place(e[0], 0x3F), place(e[1], 0x0E));
            let mut tile = cell(&e[2..]);
            for n in 0..wide {
                let column = if tile.flip.0 { wide - 1 - n } else { n };
                self.canvas.sprite(&self.sprites, tile, (x + column * 16, y), 0, Some(hidden));
                tile.code += 1;
            }
        }
        self.canvas.show(&b.colours, &mut self.fb);
    }
}

impl ArcadeDriver for UnicoDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Unico (MC68000 @ 16 MHz + YM3812 + MSM6295)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        const KEYS: [(u16, u16); 7] = [
            (ArcadePad::RIGHT, 0x01),
            (ArcadePad::LEFT, 0x02),
            (ArcadePad::DOWN, 0x04),
            (ArcadePad::UP, 0x08),
            (ArcadePad::BTN1, 0x10),
            (ArcadePad::BTN2, 0x20),
            (ArcadePad::BTN3, 0x40),
        ];
        let b = &mut self.board;
        let [p1, p2] = [input.pads[0], input.pads[1]];
        let test = input.service_active || p1.has(ArcadePad::TEST);
        let switches = b.ports;
        b.ports[0] = low_bits(p1, &KEYS) & 0xFF | low_bits(p2, &KEYS) << 8;
        let coins = low_bits(p1, &[(ArcadePad::COIN, 1), (ArcadePad::START, 0x10)])
            & low_bits(p2, &[(ArcadePad::COIN, 2), (ArcadePad::START, 0x20)]);
        if b.guns {
            let mut held = !coins & 0xFF;
            held |= u16::from(p1.has(ArcadePad::SERVICE)) << 7 | u16::from(test) << 2;
            let fire = u16::from(input.guns[0].fire) | u16::from(input.guns[1].fire) << 1;
            b.ports[1] = held | !(fire << 8) & 0xFF00;
            for (n, gun) in input.guns[..2].iter().enumerate() {
                // The program takes a gun that stands quite still for one that is not there.
                let shake = (self.frame & 1) as i32;
                let x = gun.scale_x(0, 383);
                let x = if x < 0x160 { 0x30 + x * 0xD0 / 0x15F } else { (x - 0x160) * 0x20 / 0x1F };
                let y = 0x18 + gun.scale_y(0, 255) * 0xE0 / 0xFF;
                let to = (1 - n) * 2;
                (b.aims[to], b.aims[to + 1]) = ((y ^ shake) as u8, (x ^ shake) as u8);
            }
        } else {
            b.ports[1] = coins & low_bits(p1, &[(ArcadePad::SERVICE, 4)]);
            if test {
                b.ports[2] &= !0x100;
            }
        }
        self.frame = self.frame.wrapping_add(1);

        // A frame starts at vertical blank.
        let (start, end) = self.clock.bounds(self.cpu.cycles());
        if let Some(start) = start {
            b.irqs.raise_on(&mut self.cpu, 2, FrameClock::irq_at(start));
        }
        crate::trace::run_m68k(&mut self.cpu, &mut self.board, end, |_| true);

        let b = &mut self.board;
        (b.ports[2], b.ports[3]) = (switches[2], switches[3]);
        let now = b.stock(end);
        self.mixer.begin_frame(self.clock.out_samples());
        b.opl.mix(&mut self.mixer, now);
        b.oki.run_to(now, CLOCK);
        // 0.8 of full scale.
        b.oki.mix(&mut self.mixer, 819);
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.render();
        }
    }

    fn light_guns(&self) -> usize {
        if self.board.guns { 2 } else { 0 }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        for ram in [&mut b.ram, &mut b.maps, &mut b.spare, &mut b.sprites, &mut b.palette] {
            ram.fill(0);
        }
        b.colours.fill([0, 0, 0, 255]);
        b.scroll = [0; 11];
        b.irqs = Irqs::default();
        m68k::reset(&mut self.cpu, b);
        let now = b.stock(self.cpu.cycles());
        b.opl.reset(now);
        b.oki.reset(now, CLOCK);
        b.oki.set_bank(u8::from(b.guns));
        self.clock.reset();
        self.frame = 0;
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
        for (port, bank) in b.ports[2..].iter_mut().zip(DIPS.apply(config)) {
            let word = u16::from(bank) << 8 | 0xFF;
            *port = if b.guns { !word } else { word };
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"UNIC", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            let words =
                &mut [&mut b.ram, &mut b.maps, &mut b.spare, &mut b.sprites, &mut b.palette];
            if !rams(io, words) {
                return;
            }
            b.scroll.state(io);
            b.opl.state(io);
            b.oki.state(io);
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            self.clock.state(io);
            self.frame.state(io);
            if io.loading() {
                for (to, words) in b.colours.iter_mut().zip(b.palette.as_chunks::<2>().0) {
                    *to = colour(words);
                }
            }
        });
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.ram)
    }
}

/// 16x16 tiles of 8 bits a pixel, two of which each quarter of `rom` has, the other way round.
fn tiles(rom: &[u8]) -> Tiles {
    let rom: Vec<u8> = rom.iter().map(|b| !b).collect();
    let quarter = rom.len() * 2;
    let planes: [usize; 8] = std::array::from_fn(|n| (3 - n / 2) * quarter + (1 - n % 2) * 8);
    let columns: [usize; 16] = std::array::from_fn(|x| x / 8 * 16 + x % 8);
    let lines: [usize; 16] = std::array::from_fn(|y| y * 32);
    let layout = Layout { planes: &planes, columns: &columns, lines: &lines, step: 512 };
    Tiles::new(&rom, &layout, rom.len() / 256)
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
    let guns = rom_set.desc.uses_pointer;
    let mut driver = UnicoDriver {
        desc: rom_set.desc,
        cpu: Cpu::new(),
        tiles: tiles(region("tiles")?),
        sprites: tiles(region("sprites")?),
        board: Board {
            rom: rom_words(region("maincpu")?),
            ram: vec![0; 0x8000],
            maps: vec![0; 0x6000],
            spare: vec![0; 0x2000],
            sprites: vec![0; 0x400],
            scroll: [0; 11],
            palette: vec![0; 0x4000],
            colours: vec![[0, 0, 0, 255]; 0x2000],
            // 0.4 of full scale.
            opl: Clocked::new(Opl::ym3812(), 14_318_181 / 4, 72, CLOCK, 102),
            oki: BankedOki::new(region("oki")?, if guns { 0x2_0000 } else { 0x4_0000 }),
            clock: CLOCK,
            irqs: Irqs::default(),
            guns,
            ports: [0xFFFF; 4],
            aims: [0; 4],
        },
        clock: FrameClock::new(CLOCK, 6_000),
        frame: 0,
        canvas: Canvas::new(SIZE, (0, 0)),
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
