//! Excellent System's ES-9206 board, of Aquarium: a 68000 at 16 MHz, two maps of 16x16 tiles in 32 colours and one
//! of 8x8, the Excellent sprite chip, and a Z80 with a YM2151 and an MSM6295, whose data lines are wired the other
//! way round.
//!
//! A port of MAME 0.289's `src/mame/excellent/aquarium.cpp` (BSD-3-Clause, David Haywood).

use cab_board::m68k::{self, Irqs};
use cab_gaelco::gaelco::common::{BankedOki, FrameClock, merge, pal5, rom_words};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;

use super::canvas::{Canvas, Cell, Layout, Map, Tiles};
use super::excellent_spr::Sprites;
use super::kit::{Clocked, low_bits, rams};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "aquarium";

const CLOCK: u64 = 16_000_000;
/// The Z80 at a third of the 68000's clock.
const SOUND_CLOCK: u64 = CLOCK / 3;
const SIZE: (usize, usize) = (320, 256);

/// The Z80's side.
struct SoundParts {
    rom: Vec<u8>,
    ram: Box<[u8; 0x800]>,
    bank: usize,
    opm: Clocked<Ym2151>,
    oki: BankedOki,
    command: u8,
    /// The latch holds a command until the Z80 says that it took it.
    pending: bool,
    nmi: bool,
}

impl forge_z80::Bus for SoundParts {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x3FFF => self.rom[a],
            0x7800..=0x7FFF => self.ram[a & 0x7FF],
            0x8000.. => self.rom[(self.bank * 0x8000 + (a & 0x7FFF)) % self.rom.len()],
            _ => 0xFF,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if (0x7800..0x8000).contains(&address) {
            self.ram[usize::from(address) & 0x7FF] = value;
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port & 0xFF {
            p @ 0..=1 => self.opm.read(p as u8, at),
            2 => {
                self.oki.run_to(at, SOUND_CLOCK);
                self.oki.read().reverse_bits()
            }
            4 => self.command,
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port & 0xFF {
            p @ 0..=1 => self.opm.write(p as u8, value, at),
            2 => {
                self.oki.run_to(at, SOUND_CLOCK);
                self.oki.write(value.reverse_bits());
            }
            6 => self.pending = false,
            8 => {
                let bit = |n: u8| usize::from(value >> n & 1);
                self.bank = bit(1) << 2 | bit(4) << 1 | bit(0);
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.opm.irq(at)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.opm.next_irq(at)
    }

    fn nmi(&mut self, _at: u64) -> bool {
        let rose = self.pending && !self.nmi;
        self.nmi = self.pending;
        rose
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.pending && !self.nmi { at } else { u64::MAX }
    }
}

/// The board behind the 68000's bus.
struct Board {
    rom: Vec<u16>,
    ram: Vec<u16>,
    /// The middle map, the back one and the text, as the 68000 sees them from c00000.
    maps: Vec<u16>,
    palette: Vec<u16>,
    colours: Vec<[u8; 4]>,
    sprites: Sprites,
    scroll: [u16; 6],
    cpu: Box<forge_z80::Cpu>,
    sound: Box<SoundParts>,
    clock: u64,
    irqs: Irqs,
    ports: [u16; 3],
}

impl Board {
    fn run_sound(&mut self, at: u64) {
        let until = (u128::from(at) * u128::from(SOUND_CLOCK) / u128::from(self.clock)) as u64;
        if self.cpu.cycles() < until {
            crate::trace::run_z80_as("audiocpu", &mut self.cpu, &mut *self.sound, until);
        }
    }

    #[inline(never)]
    fn read_parts(&mut self, addr: u32, at: u64) -> u16 {
        match addr {
            0xC0_0000..=0xC0_3FFF => self.maps[(addr as usize >> 1) & 0x1FFF],
            0xC8_0000..=0xC8_1FFF => {
                0xFF00 | u16::from(self.sprites.ram[(addr as usize >> 1) & 0xFFF])
            }
            0xD0_0000..=0xD0_0FFF => self.palette[(addr as usize >> 1) & 0x7FF],
            0xD8_0080 => self.ports[0],
            0xD8_0084 => self.ports[1],
            0xD8_0086 => {
                self.run_sound(at);
                self.ports[2] & 0x7FFF | u16::from(self.sound.pending) << 15
            }
            _ => 0xFFFF,
        }
    }

    #[inline(never)]
    fn write_parts(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        match addr {
            0xC0_0000..=0xC0_3FFF => {
                merge(&mut self.maps[(addr as usize >> 1) & 0x1FFF], val, mask)
            }
            0xC8_0000..=0xC8_1FFF if mask & 0xFF != 0 => {
                self.sprites.ram[(addr as usize >> 1) & 0xFFF] = val as u8;
            }
            0xD0_0000..=0xD0_0FFF => {
                let n = (addr as usize >> 1) & 0x7FF;
                merge(&mut self.palette[n], val, mask);
                self.colours[n] = colour(self.palette[n]);
            }
            0xD8_0014..=0xD8_001F => {
                merge(&mut self.scroll[(addr as usize - 0xD8_0014) >> 1], val, mask)
            }
            0xD8_008A if mask & 0xFF != 0 => {
                self.run_sound(at);
                self.sound.command = val as u8;
                self.sound.pending = true;
            }
            _ => {}
        }
    }
}

/// Four bits each of red, green and blue from the top down, and their lowest bits at 3, 2 and 1.
fn colour(w: u16) -> [u8; 4] {
    let c = |top: u16, low: u16| pal5((w >> top & 15) << 1 | (w >> low & 1));
    [c(12, 3), c(8, 2), c(4, 1), 255]
}

super::kit::bus_68000!(self, Board, 0xFF_0000, 0);

/// The board.
struct AquariumDriver {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    /// The middle map's tiles, the back one's, and the text's.
    tiles: [Tiles; 3],
    clock: FrameClock,
    canvas: Canvas,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl AquariumDriver {
    fn render(&mut self) {
        let b = &self.board;
        let s = b.scroll.map(i32::from);
        self.canvas.clear(0);
        let big = |layer: usize, front: bool, mark: u8, canvas: &mut Canvas| {
            let map = Map { tiles: &self.tiles[layer], size: (32, 32), clear: Some(0), mark };
            let base = layer * 0x800;
            let (x, y) = (s[layer * 2], s[layer * 2 + 1]);
            canvas.map_some(
                &map,
                |line| (x, y + line),
                |column, row| {
                    let place = base + (row * 32 + column) * 2;
                    let (tile, attr) = (b.maps[place], b.maps[place + 1]);
                    ((attr & 0x20 != 0) == front).then(|| Cell {
                        code: usize::from(tile & 0xFFF),
                        pens: 0x400 + (attr & 0x1F) * 32,
                        flip: (attr & 0x100 != 0, attr & 0x200 != 0),
                    })
                },
            );
        };
        let text = |front: bool, mark: u8, canvas: &mut Canvas| {
            let map = Map { tiles: &self.tiles[2], size: (64, 64), clear: Some(0), mark };
            canvas.map_some(
                &map,
                |line| (s[4], s[5] + line),
                |column, row| {
                    let tile = b.maps[0x1000 + row * 64 + column];
                    ((tile & 0x8000 != 0) == front).then(|| Cell {
                        code: usize::from(tile & 0xFFF),
                        pens: 0x200 + (tile >> 12) * 16,
                        flip: (false, false),
                    })
                },
            );
        };
        big(1, false, 1, &mut self.canvas);
        big(0, false, 2, &mut self.canvas);
        text(true, 4, &mut self.canvas);
        big(1, true, 8, &mut self.canvas);
        // A sprite of colours 8 to 15 is behind all but the back map's tiles.
        let hidden = |colour: u8| if colour & 8 != 0 { 0xFFFC } else { 0 };
        b.sprites.draw(&mut self.canvas, 0x300, hidden, true, true);
        big(0, true, 0, &mut self.canvas);
        text(false, 0, &mut self.canvas);
        self.canvas.show(&b.colours, &mut self.fb);
    }
}

impl ArcadeDriver for AquariumDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Excellent System ES-9206 (MC68000 @ 16 MHz + Z80 + YM2151 + MSM6295)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        const KEYS: [(u16, u16); 7] = [
            (ArcadePad::UP, 0x01),
            (ArcadePad::DOWN, 0x02),
            (ArcadePad::LEFT, 0x04),
            (ArcadePad::RIGHT, 0x08),
            (ArcadePad::BTN1, 0x10),
            (ArcadePad::BTN2, 0x20),
            (ArcadePad::START, 0x80),
        ];
        let [p1, p2] = [input.pads[0], input.pads[1]];
        let b = &mut self.board;
        b.ports[1] = low_bits(p1, &KEYS) << 8 | low_bits(p2, &KEYS) & 0xFF;
        b.ports[2] = low_bits(p1, &[(ArcadePad::COIN, 0x200), (ArcadePad::SERVICE, 0x800)])
            & low_bits(p2, &[(ArcadePad::COIN, 0x100)]);
        if input.service_active || p1.has(ArcadePad::TEST) {
            b.ports[2] &= !0x1000;
        }

        // A frame starts at vertical blank, with interrupt 1.
        let (start, end) = self.clock.bounds(self.cpu.cycles());
        if let Some(start) = start {
            self.board.sprites.latch();
            self.board.irqs.raise_on(&mut self.cpu, 1, FrameClock::irq_at(start));
        }
        crate::trace::run_m68k(&mut self.cpu, &mut self.board, end, |_| true);
        let b = &mut self.board;
        b.run_sound(end);
        let at = b.cpu.cycles();
        self.mixer.begin_frame(self.clock.out_samples());
        b.sound.opm.mix(&mut self.mixer, at);
        b.sound.oki.run_to(at, SOUND_CLOCK);
        // 0.47 of full scale on each side.
        b.sound.oki.mix(&mut self.mixer, 481);
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        for ram in [&mut b.ram, &mut b.maps, &mut b.palette] {
            ram.fill(0);
        }
        b.colours.fill([0, 0, 0, 255]);
        b.sprites.reset();
        b.scroll = [0; 6];
        b.irqs = Irqs::default();
        m68k::reset(&mut self.cpu, b);
        let at = b.cpu.cycles();
        *b.cpu = cab_board::z80::power_on();
        b.cpu.reset();
        b.cpu.set_cycles(at);
        let s = &mut b.sound;
        s.ram.fill(0);
        (s.bank, s.command, s.pending, s.nmi) = (0, 0, false, false);
        s.opm.reset(at);
        s.oki.reset(at, SOUND_CLOCK);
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
        // Normal difficulty, two rounds to win, demo sounds.
        self.board.ports[0] = 0xFFFF;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"AQUA", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            if !rams(io, &mut [&mut b.ram, &mut b.maps, &mut b.palette]) {
                return;
            }
            b.sprites.state(io);
            b.scroll.state(io);
            b.cpu.state(io);
            let s = &mut b.sound;
            io.bytes(&mut s.ram[..]);
            let mut bank = s.bank as u8;
            bank.state(io);
            s.bank = usize::from(bank & 7);
            s.opm.state(io);
            s.oki.state(io);
            s.command.state(io);
            s.pending.state(io);
            s.nmi.state(io);
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            self.clock.state(io);
            if io.loading() {
                for (n, &w) in b.palette.iter().enumerate() {
                    b.colours[n] = colour(w);
                }
            }
        });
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
    let columns: [usize; 16] = std::array::from_fn(|x| x * 4);
    let lines: [usize; 16] = std::array::from_fn(|y| y * 64);
    let big = Layout { planes: &[0, 1, 2, 3], columns: &columns, lines: &lines, step: 1024 };
    let bits: [usize; 16] = std::array::from_fn(|x| x);
    let bit_lines: [usize; 16] = std::array::from_fn(|y| y * 16);
    let top = Layout { planes: &[0], columns: &bits, lines: &bit_lines, step: 256 };
    let five = |low: &str, high: &str| -> Result<Tiles, String> {
        let (low, high) = (region(low)?, region(high)?);
        let count = low.len() / 128;
        Ok(Tiles::new(low, &big, count).with_high(&Tiles::new(high, &top, count), 4))
    };
    let small_lines: [usize; 8] = std::array::from_fn(|y| y * 32);
    let small =
        Layout { planes: &[0, 1, 2, 3], columns: &columns[..8], lines: &small_lines, step: 256 };
    let txt = region("txt")?;
    let parts = SoundParts {
        rom: region("audiocpu")?.to_vec(),
        ram: Box::new([0; 0x800]),
        bank: 0,
        // 0.45 of full scale on each side.
        opm: Clocked::new(Ym2151::new(), 3_579_545, 64, SOUND_CLOCK, route(0.45, YM2151)),
        oki: BankedOki::new(region("oki")?, 0).at(1_056_000),
        command: 0,
        pending: false,
        nmi: false,
    };
    let mut driver = AquariumDriver {
        desc: rom_set.desc,
        cpu: Cpu::new(),
        tiles: [
            five("mid", "mid_hi")?,
            five("bak", "bak_hi")?,
            Tiles::new(txt, &small, txt.len() / 32),
        ],
        board: Board {
            rom: rom_words(region("maincpu")?),
            ram: vec![0; 0x8000],
            maps: vec![0; 0x2000],
            palette: vec![0; 0x800],
            colours: vec![[0, 0, 0, 255]; 0x800],
            sprites: Sprites::new(region("spritegen")?),
            scroll: [0; 6],
            cpu: Box::new(cab_board::z80::power_on()),
            sound: Box::new(parts),
            clock: CLOCK,
            irqs: Irqs::default(),
            ports: [0xFFFF; 3],
        },
        clock: FrameClock::new(CLOCK, 6_000),
        canvas: Canvas::new(SIZE, (16, 16)),
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
