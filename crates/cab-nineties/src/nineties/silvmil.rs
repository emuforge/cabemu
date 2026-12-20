//! Para's Silver Millennium: a 68000 at 12 MHz with two maps of 16x16 tiles from 32 banks and a bootleg of Data
//! East's sprite chip, and a Z80 with a YM2151 and an MSM6295.
//!
//! A port of MAME 0.289's `src/mame/f32/silvmil.cpp` (BSD-3-Clause, David Haywood), with the sprites of
//! `src/mame/shared/decospr.cpp` (BSD-3-Clause, Bryan McPhail, David Haywood) in its bootleg form.

use cab_board::m68k::{self, Irqs};
use cab_gaelco::gaelco::common::{BankedOki, FrameClock, merge, pal5, rom_words};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;

use super::canvas::{Canvas, Cell, Layout, Map, Tiles};
use super::kit::{Clocked, low_bits, rams};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "silvmil";

const CLOCK: u64 = 12_000_000;
const SOUND_CLOCK: u64 = 4_096_000;
const SIZE: (usize, usize) = (320, 240);

/// The Z80's side.
struct SoundParts {
    rom: Vec<u8>,
    ram: Box<[u8; 0x800]>,
    opm: Clocked<Ym2151>,
    oki: BankedOki,
    command: u8,
}

impl forge_z80::Bus for SoundParts {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0..=0xBFFF => self.rom[usize::from(address)],
            0xC000..=0xC001 => self.opm.read(address as u8 & 1, at),
            0xC002..=0xC003 => {
                self.oki.run_to(at, SOUND_CLOCK);
                self.oki.read()
            }
            0xC006 => self.command,
            0xD000..=0xD7FF => self.ram[usize::from(address & 0x7FF)],
            _ => 0xFF,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0xC000..=0xC001 => self.opm.write(address as u8 & 1, value, at),
            0xC002..=0xC003 => {
                self.oki.run_to(at, SOUND_CLOCK);
                self.oki.write(value);
            }
            0xD000..=0xD7FF => self.ram[usize::from(address & 0x7FF)] = value,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.opm.irq(at)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.opm.next_irq(at)
    }
}

/// The board behind the 68000's bus.
struct Board {
    rom: Vec<u16>,
    ram: Vec<u16>,
    /// The front map, then the back one.
    vram: Vec<u16>,
    sprites: Vec<u16>,
    palette: Vec<u16>,
    colours: Vec<[u8; 4]>,
    /// The front map's scroll, then the back one's.
    scroll: [u16; 4],
    banks: [u8; 4],
    which: u8,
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
    fn read_parts(&mut self, addr: u32, _at: u64) -> u16 {
        match addr {
            0x12_0000..=0x12_0FFF => self.vram[(addr as usize >> 1) & 0x7FF],
            0x12_2000..=0x12_2FFF => self.vram[0x800 + ((addr as usize >> 1) & 0x7FF)],
            0x20_0000..=0x20_05FF => self.palette[(addr as usize >> 1) & 0x3FF],
            0x21_0000..=0x21_07FF => self.sprites[(addr as usize >> 1) & 0x3FF],
            0x28_0000 => self.ports[0],
            0x28_0002 => self.ports[1],
            0x28_0004 => self.ports[2],
            _ => 0xFFFF,
        }
    }

    #[inline(never)]
    fn write_parts(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        match addr {
            0x10_0000 => self.which = (val >> 8) as u8 & 3,
            0x10_0002..=0x10_0008 => {
                merge(&mut self.scroll[(addr as usize - 0x10_0002) >> 1], val, mask)
            }
            0x10_000E => self.banks[usize::from(self.which)] = (val >> 8) as u8 & 0x1F,
            0x12_0000..=0x12_0FFF => merge(&mut self.vram[(addr as usize >> 1) & 0x7FF], val, mask),
            0x12_2000..=0x12_2FFF => {
                merge(&mut self.vram[0x800 + ((addr as usize >> 1) & 0x7FF)], val, mask)
            }
            0x20_0000..=0x20_05FF => {
                let n = (addr as usize >> 1) & 0x3FF;
                merge(&mut self.palette[n], val, mask);
                self.colours[n] = colour(self.palette[n]);
            }
            0x21_0000..=0x21_07FF => {
                merge(&mut self.sprites[(addr as usize >> 1) & 0x3FF], val, mask)
            }
            0x27_0000 if mask & 0xFF != 0 => {
                self.run_sound(at);
                self.sound.command = val as u8;
            }
            _ => {}
        }
    }
}

/// Five bits each of red, green and blue.
fn colour(w: u16) -> [u8; 4] {
    [pal5(w >> 10), pal5(w >> 5), pal5(w), 255]
}

super::kit::bus_68000!(self, Board, 0x30_0000, 0);

/// The board.
struct SilverDriver {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    tiles: Tiles,
    sprite_tiles: Tiles,
    frame: u64,
    clock: FrameClock,
    canvas: Canvas,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl SilverDriver {
    fn render(&mut self) {
        let b = &self.board;
        let s = b.scroll.map(i32::from);
        for (layer, base, clear, at) in
            [(1, 0x20, None, (s[2] + 4, s[3] + 8)), (0, 0x10, Some(0), (s[0], s[1] + 8))]
        {
            let map = Map { tiles: &self.tiles, size: (64, 32), clear, mark: 0 };
            self.canvas.map(
                &map,
                |line| (at.0, at.1 + line),
                |column, row| {
                    let place = (column & 0x1F)
                        | (row & 0x1F) << 5
                        | (column & 0x20) << 5
                        | (row & 0x20) << 6;
                    let data = b.vram[layer * 0x800 + place];
                    let bank = usize::from(b.banks[usize::from(data >> 10 & 3)]) * 0x400;
                    Cell {
                        code: usize::from(data & 0x3FF) + bank,
                        pens: (base + (data >> 12)) * 16,
                        flip: (false, false),
                    }
                },
            );
        }
        self.sprites();
        self.canvas.show(&self.board.colours, &mut self.fb);
    }

    /// Data East's sprite list as its bootlegs read it: a column of up to eight tiles each, the code counting up the
    /// column, and a second column on the left for the wide ones.
    fn sprites(&mut self) {
        let s = &self.board.sprites;
        for e in s.as_chunks::<4>().0 {
            let (y_word, x_word) = (e[0], e[2]);
            if y_word & 0x1000 != 0 && self.frame & 1 != 0 {
                continue;
            }
            let wide = y_word & 0x800 != 0;
            let pens = (x_word >> 9 & 0x1F) * 16;
            let flip = (y_word & 0x2000 != 0, y_word & 0x4000 != 0);
            let mut multi = (1i32 << (y_word >> 9 & 3)) - 1;
            let mut x = (i32::from(x_word & 0x1FF) + 5) & 0x1FF;
            let mut y = (i32::from(y_word & 0x1FF) + 7) & 0x1FF;
            if x >= 320 {
                x -= 512;
            }
            if y >= 256 {
                y -= 512;
            }
            (x, y) = (304 - x, 240 - y);
            let mut sprite = i32::from(e[1]);
            let inc = if flip.1 {
                -1
            } else {
                sprite += multi;
                1
            };
            let columns = multi + 1;
            while multi >= 0 {
                let at_y = y - 16 * multi;
                let code = sprite - multi * inc;
                let mut put = |code: i32, x: i32| {
                    let tile = Cell { code: code as usize & 0xFFFF, pens, flip };
                    self.canvas.sprite(&self.sprite_tiles, tile, (x, at_y), 0, None);
                };
                put(code, x);
                if wide {
                    put(code - columns, x - 16);
                }
                multi -= 1;
            }
        }
    }
}

impl ArcadeDriver for SilverDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Para (MC68000 @ 12 MHz + Z80 + YM2151 + MSM6295)".to_string()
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
        b.ports[1] =
            low_bits(p1, &[(ArcadePad::COIN, 0x100)]) & low_bits(p2, &[(ArcadePad::COIN, 0x200)]);
        let test = input.service_active || p1.has(ArcadePad::TEST);
        b.ports[2] = if test { 0xFBFF & !0x8000 } else { 0xFBFF };

        let (start, end) = self.clock.bounds(self.cpu.cycles());
        if let Some(start) = start {
            b.irqs.raise_on(&mut self.cpu, 6, FrameClock::irq_at(start));
            self.frame += 1;
        }
        crate::trace::run_m68k(&mut self.cpu, &mut self.board, end, |_| true);
        let b = &mut self.board;
        b.run_sound(end);
        let at = b.cpu.cycles();
        self.mixer.begin_frame(self.clock.out_samples());
        b.sound.opm.mix(&mut self.mixer, at);
        b.sound.oki.run_to(at, SOUND_CLOCK);
        // 0.25 of full scale.
        b.sound.oki.mix(&mut self.mixer, 256);
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        for ram in [&mut b.ram, &mut b.vram, &mut b.sprites, &mut b.palette] {
            ram.fill(0);
        }
        b.colours.fill([0, 0, 0, 255]);
        (b.scroll, b.banks, b.which) = ([0; 4], [0; 4], 0);
        b.irqs = Irqs::default();
        m68k::reset(&mut self.cpu, b);
        let at = b.cpu.cycles();
        *b.cpu = cab_board::z80::power_on();
        b.cpu.reset();
        b.cpu.set_cycles(at);
        let s = &mut b.sound;
        s.ram.fill(0);
        s.command = 0;
        s.opm.reset(at);
        s.oki.reset(at, SOUND_CLOCK);
        self.frame = 0;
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
        io.section(*b"SILV", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            if !rams(io, &mut [&mut b.ram, &mut b.vram, &mut b.sprites, &mut b.palette]) {
                return;
            }
            b.scroll.state(io);
            b.banks.state(io);
            b.which.state(io);
            b.cpu.state(io);
            let s = &mut b.sound;
            io.bytes(&mut s.ram[..]);
            s.opm.state(io);
            s.oki.state(io);
            s.command.state(io);
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            self.frame.state(io);
            self.clock.state(io);
            if io.loading() {
                for n in 0..b.palette.len() {
                    b.colours[n] = colour(b.palette[n]);
                }
            }
        });
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.ram)
    }
}

/// The tiles as MAME's ROM_CONTINUE lays them out: each pair of files fills the even and odd bytes of four places.
fn tile_rom(files: &[u8]) -> Vec<u8> {
    let mut out = vec![0; 0x40_0000];
    let file = |n: usize| &files[n * 0x8_0000..][..0x8_0000];
    for (even, odd, base) in [(0, 1, 0), (3, 2, 0x8_0000), (5, 4, 0x10_0000), (7, 6, 0x18_0000)] {
        for (c, to) in [0, 0x20_0000, 0x4_0000, 0x24_0000].into_iter().enumerate() {
            let at = base + to;
            let (e, o) =
                (&file(even)[c * 0x2_0000..][..0x2_0000], &file(odd)[c * 0x2_0000..][..0x2_0000]);
            for (i, (&e, &o)) in e.iter().zip(o).enumerate() {
                out[at + 2 * i] = e;
                out[at + 2 * i + 1] = o;
            }
        }
    }
    out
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
    let tiles = tile_rom(region("tiles")?);
    let sprites = region("sprites")?;
    let half = |rom: &[u8]| rom.len() * 8 / 2;
    let lines: [usize; 16] = std::array::from_fn(|y| y * 16);
    let tile_columns: [usize; 16] = std::array::from_fn(|x| if x < 8 { x } else { 256 + x - 8 });
    let sprite_columns: [usize; 16] = std::array::from_fn(|x| if x < 8 { 256 + x } else { x - 8 });
    let tile_planes = [8, 0, half(&tiles) + 8, half(&tiles)];
    let sprite_planes = [half(sprites) + 8, half(sprites), 8, 0];
    let tile_layout =
        Layout { planes: &tile_planes, columns: &tile_columns, lines: &lines, step: 512 };
    let sprite_layout =
        Layout { planes: &sprite_planes, columns: &sprite_columns, lines: &lines, step: 512 };
    let mut rom = region("audiocpu")?.to_vec();
    rom.resize(0x1_0000, 0xFF);
    let parts = SoundParts {
        rom,
        ram: Box::new([0; 0x800]),
        // Both sides to one speaker at 0.25 of full scale.
        opm: Clocked::new(Ym2151::new(), 14_318_181 / 4, 64, SOUND_CLOCK, route(0.25, YM2151))
            .mono(),
        oki: BankedOki::new(region("oki")?, 0).at(SOUND_CLOCK / 4),
        command: 0,
    };
    let mut driver = SilverDriver {
        desc: rom_set.desc,
        cpu: Cpu::new(),
        tiles: Tiles::new(&tiles, &tile_layout, tiles.len() / 2 / 64),
        sprite_tiles: Tiles::new(sprites, &sprite_layout, sprites.len() / 2 / 64),
        board: Board {
            rom: rom_words(region("maincpu")?),
            ram: vec![0; 0x8000],
            vram: vec![0; 0x1000],
            sprites: vec![0; 0x400],
            palette: vec![0; 0x300],
            colours: vec![[0, 0, 0, 255]; 0x300],
            scroll: [0; 4],
            banks: [0; 4],
            which: 0,
            cpu: Box::new(cab_board::z80::power_on()),
            sound: Box::new(parts),
            clock: CLOCK,
            irqs: Irqs::default(),
            ports: [0xFFFF; 3],
        },
        frame: 0,
        clock: FrameClock::new(CLOCK, 6_000),
        canvas: Canvas::new(SIZE, (0, 0)),
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
