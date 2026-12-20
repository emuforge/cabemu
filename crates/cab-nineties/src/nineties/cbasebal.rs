//! Capcom Baseball: a Z80 whose program is Kabuki-encrypted, a map of 16x16 tiles, a text layer, sprites, a YM2413
//! and an MSM6295.
//!
//! A port of MAME 0.289's `src/mame/capcom/cbasebal.cpp` (BSD-3-Clause, Nicola Salmoria).

use cab_capcom::capcom::precps_8bit::common::{KabukiKey, YM2413_PATCHES, mitchell_decode};
use cab_gaelco::gaelco::common::{BankedOki, FrameClock};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{YM2413, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_eeprom::microwire16::Eeprom93c46;
use forge_state::{StateIo, Stateful};
use forge_ym2413::Opll;
use forge_z80::{Bus, Cpu};

use super::canvas::{Canvas, Cell, Layout, Map, Tiles};
use super::kit::low_bits;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "cbasebal";

/// The Z80's and the YM2413's clocks in Hz.
const CLOCK: u64 = 6_000_000;
const OPLL: u64 = 3_579_545;
const SIZE: (usize, usize) = (384, 224);
/// Pang's key.
const KEY: KabukiKey = KabukiKey::new(0x0123_4567, 0x7654_3210, 0x6548, 0x24);
/// The vertical blank, from the start of a frame: 2,500 of its microseconds.
const BLANK_US: u64 = 2_500;

/// The board behind the Z80's bus.
struct Board {
    opcodes: Vec<u8>,
    data: Vec<u8>,
    bank: usize,
    /// What c000 shows: the map, the palette, the text, the map again.
    view: u8,
    map: Box<[u8; 0x1000]>,
    text: Box<[u8; 0x1000]>,
    palette: Box<[u8; 0x800]>,
    colours: Vec<[u8; 4]>,
    ram: Box<[u8; 0x1E00]>,
    sprites: Box<[u8; 0x200]>,
    scroll: [u8; 4],
    control: u8,
    opll: Opll,
    oki: BankedOki,
    eeprom: Eeprom93c46,
    eeprom_lines: [bool; 3],
    clock: u64,
    /// The cycle at which the frame began and when its vertical blank ends.
    blank_until: u64,
    irq: bool,
    ports: [u8; 3],
}

impl Board {
    fn opll_at(&self, at: u64) -> u64 {
        (u128::from(at) * u128::from(OPLL) / u128::from(self.clock)) as u64
    }

    fn colour(&mut self, n: usize) {
        let w = u16::from_le_bytes([self.palette[n * 2], self.palette[n * 2 + 1]]);
        let wide = |v: u16| (v & 15) as u8 * 17;
        self.colours[n] = [wide(w >> 4), wide(w), wide(w >> 8), 255];
    }

    fn banked(&self, a: usize) -> u8 {
        self.data[(0x1_0000 + self.bank * 0x4000 + (a & 0x3FFF)) % self.data.len()]
    }
}

impl Bus for Board {
    #[inline(always)]
    fn fetch(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        if a < 0x8000 {
            self.opcodes[a]
        } else if a < 0xC000 {
            self.opcodes[(0x1_0000 + self.bank * 0x4000 + (a & 0x3FFF)) % self.opcodes.len()]
        } else {
            self.read(address, 0)
        }
    }

    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x7FFF => self.data[a],
            0x8000..=0xBFFF => self.banked(a),
            0xC000..=0xCFFF => match self.view {
                1 if a < 0xC800 => self.palette[a & 0x7FF],
                1 => 0xFF,
                2 => self.text[a & 0xFFF],
                _ => self.map[a & 0xFFF],
            },
            0xE000..=0xFDFF => self.ram[a - 0xE000],
            0xFE00.. => self.sprites[a & 0x1FF],
            _ => 0xFF,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        match address {
            0xC000..=0xCFFF => match self.view {
                1 if a < 0xC800 => {
                    self.palette[a & 0x7FF] = value;
                    self.colour((a & 0x7FF) / 2);
                }
                1 => {}
                2 => self.text[a & 0xFFF] = value,
                _ => self.map[a & 0xFFF] = value,
            },
            0xE000..=0xFDFF => self.ram[a - 0xE000] = value,
            0xFE00.. => self.sprites[a & 0x1FF] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port & 0xFF {
            0x10 => self.ports[0],
            0x11 => self.ports[1],
            0x12 => {
                let mut v = self.ports[2] & 0x3F;
                if at >= self.blank_until {
                    v |= 0x40;
                }
                v | u8::from(self.eeprom.output()) << 7
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port & 0xFF {
            0 => {
                self.bank = usize::from(value & 0x1F);
                self.view = value >> 6;
            }
            n @ 1..=3 => {
                let lines = &mut self.eeprom_lines;
                match n {
                    1 => lines[0] = value & 0x10 != 0,
                    2 => lines[1] = value & 0x20 == 0,
                    _ => lines[2] = value & 0x40 != 0,
                }
                self.eeprom.wire(lines[0], lines[1], lines[2]);
            }
            5 => {
                self.oki.run_to(at, self.clock);
                self.oki.write(value);
            }
            6 => {
                let at = self.opll_at(at);
                self.opll.write_address(value, at);
            }
            7 => {
                let at = self.opll_at(at);
                self.opll.write_data(value, at);
            }
            n @ 8..=0xB => self.scroll[usize::from(n - 8)] = value,
            0x13 => self.control = value,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq = false;
        0xFF
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.irq { at } else { u64::MAX }
    }
}

/// The board.
struct BaseballDriver {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    text: Tiles,
    tiles: Tiles,
    sprites: Tiles,
    clock: FrameClock,
    canvas: Canvas,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl BaseballDriver {
    fn render(&mut self) {
        let b = &self.board;
        let c = b.control;
        if c & 0x40 == 0 {
            let (x, y) = (
                i32::from(u16::from_le_bytes([b.scroll[0], b.scroll[1]])),
                i32::from(u16::from_le_bytes([b.scroll[2], b.scroll[3]])),
            );
            let bank = usize::from(c >> 3 & 1) * 0x800;
            let map = Map { tiles: &self.tiles, size: (64, 32), clear: None, mark: 0 };
            self.canvas.map(
                &map,
                |line| (x, y + line),
                |column, row| {
                    let place = (row * 64 + column) * 2;
                    let attr = b.map[place + 1];
                    let code = usize::from(b.map[place]) | usize::from(attr & 7) << 8;
                    let pens = 768 + u16::from(attr >> 4) * 16;
                    Cell { code: code + bank, pens, flip: (attr & 8 != 0, false) }
                },
            );
        } else {
            self.canvas.clear(768);
        }
        if c & 0x80 == 0 {
            let bank = usize::from(c >> 4 & 1) * 0x800;
            for e in b.sprites.as_chunks::<4>().0[..0x7F].iter().rev() {
                let attr = e[1];
                let code = usize::from(e[0]) | usize::from(attr & 0xE0) << 3;
                let x = i32::from(e[3]) + i32::from(attr & 0x10) * 16;
                let y = ((i32::from(e[2]) + 8) & 0xFF) - 8;
                let tile = Cell {
                    code: code + bank,
                    pens: 512 + u16::from(attr & 7) * 16,
                    flip: (attr & 8 != 0, false),
                };
                self.canvas.sprite(&self.sprites, tile, (x, y), 15, None);
            }
        }
        if c & 0x20 == 0 {
            let map = Map { tiles: &self.text, size: (64, 32), clear: Some(3), mark: 0 };
            self.canvas.map(
                &map,
                |line| (0, line),
                |column, row| {
                    let place = row * 64 + column;
                    let attr = b.text[place + 0x800];
                    let code = usize::from(b.text[place]) | usize::from(attr & 0xF0) << 4;
                    let pens = 256 + u16::from(attr & 7) * 4;
                    Cell { code, pens, flip: (attr & 8 != 0, false) }
                },
            );
        }
        self.canvas.show(&b.colours, &mut self.fb);
    }
}

impl ArcadeDriver for BaseballDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Capcom (Z80 @ 6 MHz, Kabuki + YM2413 + MSM6295)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        const KEYS: [(u16, u16); 7] = [
            (ArcadePad::BTN3, 0x02),
            (ArcadePad::BTN2, 0x04),
            (ArcadePad::BTN1, 0x08),
            (ArcadePad::RIGHT, 0x10),
            (ArcadePad::LEFT, 0x20),
            (ArcadePad::DOWN, 0x40),
            (ArcadePad::UP, 0x80),
        ];
        let b = &mut self.board;
        let [p1, p2] = [input.pads[0], input.pads[1]];
        b.ports[0] = low_bits(p1, &KEYS) as u8;
        b.ports[1] = low_bits(p2, &KEYS) as u8;
        b.ports[2] = (low_bits(p1, &[(ArcadePad::COIN, 1), (ArcadePad::START, 0x20)])
            & low_bits(p2, &[(ArcadePad::COIN, 2), (ArcadePad::START, 0x10)]))
            as u8;
        if input.service_active || p1.has(ArcadePad::TEST) {
            b.ports[2] &= !8;
        }

        // A frame starts at vertical blank.
        let (start, end) = self.clock.bounds(self.cpu.cycles());
        let first = start.unwrap_or(0);
        b.blank_until = first + b.clock * BLANK_US / 1_000_000;
        if start.is_some() {
            b.irq = true;
        }
        crate::trace::run_z80(&mut self.cpu, &mut self.board, end);

        let b = &mut self.board;
        self.mixer.begin_frame(self.clock.out_samples());
        let at = b.opll_at(end);
        b.opll.run_to(at);
        self.mixer.mix_resampled_mono(b.opll.samples(), route(1.0, YM2413));
        b.opll.clear();
        b.oki.run_to(end, b.clock);
        // 0.5 of full scale.
        b.oki.mix(&mut self.mixer, 512);
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        b.map.fill(0);
        b.text.fill(0);
        b.palette.fill(0);
        b.ram.fill(0);
        b.sprites.fill(0);
        b.colours.fill([0, 0, 0, 255]);
        (b.bank, b.view, b.scroll, b.control, b.irq) = (0, 0, [0; 4], 0, false);
        b.eeprom.power_on();
        let at = self.cpu.cycles();
        self.cpu = cab_board::z80::power_on();
        self.cpu.reset();
        self.cpu.set_cycles(at);
        b.opll = Opll::new(&YM2413_PATCHES);
        let ym = b.opll_at(at);
        b.opll.run_to(ym);
        b.opll.clear();
        b.oki.reset(at, b.clock);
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
        self.board.clock = self.clock.now();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CBAS", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            for ram in [&mut b.map[..], &mut b.text[..], &mut b.palette[..], &mut b.ram[..]] {
                io.bytes(ram);
            }
            io.bytes(&mut b.sprites[..]);
            let mut bank = b.bank as u8;
            bank.state(io);
            b.bank = usize::from(bank & 0x1F);
            b.view.state(io);
            b.scroll.state(io);
            b.control.state(io);
            b.opll.state(io);
            b.oki.state(io);
            b.eeprom.state(io);
            b.eeprom_lines.state(io);
            b.irq.state(io);
            self.clock.state(io);
            if io.loading() {
                for n in 0..0x400 {
                    b.colour(n);
                }
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.board.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.board.eeprom.load(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.ram[..])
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
    let (opcodes, data) = mitchell_decode(region("maincpu")?, KEY);
    let lines: [usize; 16] = std::array::from_fn(|y| y * 16);
    let text = Layout {
        planes: &[0, 4],
        columns: &[11, 10, 9, 8, 3, 2, 1, 0],
        lines: &lines[..8],
        step: 128,
    };
    let half = 4096 * 64 * 8;
    let columns: [usize; 16] = std::array::from_fn(|x| x / 8 * 256 + x / 4 % 2 * 8 + x % 4);
    let big =
        Layout { planes: &[half + 4, half, 4, 0], columns: &columns, lines: &lines, step: 512 };
    let mut driver = BaseballDriver {
        desc: rom_set.desc,
        cpu: cab_board::z80::power_on(),
        text: Tiles::new(region("text")?, &text, 4096),
        tiles: Tiles::new(region("tiles")?, &big, 4096),
        sprites: Tiles::new(region("sprites")?, &big, 4096),
        board: Board {
            opcodes,
            data,
            bank: 0,
            view: 0,
            map: Box::new([0; 0x1000]),
            text: Box::new([0; 0x1000]),
            palette: Box::new([0; 0x800]),
            colours: vec![[0, 0, 0, 255]; 0x400],
            ram: Box::new([0; 0x1E00]),
            sprites: Box::new([0; 0x200]),
            scroll: [0; 4],
            control: 0,
            opll: Opll::new(&YM2413_PATCHES),
            oki: BankedOki::new(region("oki")?, 0).at(1_056_000),
            eeprom: Eeprom93c46::new(),
            eeprom_lines: [false; 3],
            clock: CLOCK,
            blank_until: 0,
            irq: false,
            ports: [0xFF; 3],
        },
        clock: FrameClock::new(CLOCK, 6_000),
        canvas: Canvas::new(SIZE, (64, 16)),
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
