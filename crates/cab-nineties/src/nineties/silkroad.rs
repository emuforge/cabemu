//! Unico's board for The Legend of Silkroad: a 68EC020, three maps of 16x16 tiles in 64 colours, sprites as wide
//! as 16 tiles, a YM2151 and two MSM6295.
//!
//! A port of MAME 0.289's `src/mame/unico/silkroad.cpp` (BSD-3-Clause, David Haywood, R. Belmont).

use cab_gaelco::gaelco::common::{BankedOki, FrameClock, pal5};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68020::{Cpu, Model};
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;

use super::canvas::{Canvas, Cell, Layout, Map, Tiles};
use super::kit::{Clocked, low_bits, rams, swapped};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "silkroad";

/// The 68EC020's clock in Hz.
const CLOCK: u64 = 16_000_000;
const SIZE: (usize, usize) = (380, 224);

/// The board behind the 68EC020's bus.
struct Board {
    rom: Vec<u8>,
    ram: Vec<u8>,
    sprites: Vec<u16>,
    /// The maps from the lowest up.
    maps: Vec<u16>,
    palette: Vec<u16>,
    colours: Vec<[u8; 4]>,
    /// From c0010c on: the maps' scrolls.
    scroll: [u16; 12],
    opm: Clocked<Ym2151>,
    /// The first one's upper half is banked.
    oki: [BankedOki; 2],
    clock: u64,
    irqs: u8,
    /// Player 1's and 2's controls, then the coins and starts.
    inputs: [u16; 2],
    switches: u16,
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
    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        let word = addr as usize >> 1;
        match addr {
            0x40_C000..=0x40_CFFF => self.sprites[word & 0x7FF],
            0x60_0000..=0x60_3FFF if addr & 2 == 0 => self.palette[word >> 1 & 0xFFF],
            0x80_0000..=0x80_BFFF => self.maps[word & 0x7FFF],
            0xC0_0000..=0xC0_0003 => self.inputs[word & 1],
            0xC0_0004 => self.switches,
            0xC0_0006 => 0,
            0xC0_0024 | 0xC0_0030 => {
                let at = self.stock(at);
                let oki = &mut self.oki[usize::from(addr & 0x10 != 0)];
                oki.run_to(at, CLOCK);
                0xFF00 | u16::from(oki.read())
            }
            0xC0_0028 | 0xC0_002C => {
                let at = self.stock(at);
                0xFF00 | u16::from(self.opm.read((addr >> 2) as u8 & 1, at))
            }
            _ => 0xFFFF,
        }
    }

    #[inline(never)]
    fn write_word(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let word = addr as usize >> 1;
        let put = |to: &mut u16| *to = *to & !mask | val & mask;
        match addr {
            0x40_C000..=0x40_CFFF => put(&mut self.sprites[word & 0x7FF]),
            0x60_0000..=0x60_3FFF if addr & 2 == 0 => {
                let place = word >> 1 & 0xFFF;
                put(&mut self.palette[place]);
                self.colours[place] = rgb555(self.palette[place]);
            }
            0x80_0000..=0x80_BFFF => put(&mut self.maps[word & 0x7FFF]),
            0xC0_010C..=0xC0_0123 => put(&mut self.scroll[word - (0xC0_010C >> 1)]),
            0xC0_0024 | 0xC0_0030 if mask & 0xFF != 0 => {
                let at = self.stock(at);
                let oki = &mut self.oki[usize::from(addr & 0x10 != 0)];
                oki.run_to(at, CLOCK);
                oki.write(val as u8);
            }
            0xC0_0028 | 0xC0_002C if mask & 0xFF != 0 => {
                let at = self.stock(at);
                self.opm.write((addr >> 2) as u8 & 1, val as u8, at);
            }
            0xC0_0034 if mask & 0xFF00 != 0 && val >> 8 & 3 != 3 => {
                let at = self.stock(at);
                self.oki[0].run_to(at, CLOCK);
                self.oki[0].set_bank((val >> 8 & 3) as u8 + 1);
            }
            _ => {}
        }
    }
}

const fn rgb555(w: u16) -> [u8; 4] {
    [pal5(w >> 10), pal5(w >> 5), pal5(w), 255]
}

super::kit::bus_020!(Board, 0x20_0000, 0xFE_0000, 0x2_0000);

/// The board.
struct SilkroadDriver {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    tiles: Tiles,
    clock: FrameClock,
    canvas: Canvas,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl SilkroadDriver {
    fn render(&mut self) {
        let b = &self.board;
        self.canvas.clear(0x7C0);
        let s = &b.scroll;
        for (n, (across, down)) in
            [(s[0], s[1]), (s[5], s[10]), (s[4], s[2])].into_iter().enumerate()
        {
            let (across, down) = (i32::from(across), i32::from(down));
            let map = Map { tiles: &self.tiles, size: (64, 64), clear: Some(0), mark: n as u8 };
            let ram = &b.maps[n * 0x2000..][..0x2000];
            self.canvas.map(
                &map,
                |line| (across, down + line),
                |column, row| {
                    let place = (row * 64 + column) * 2;
                    Cell {
                        code: usize::from(ram[place]) + 0x1_8000,
                        pens: (ram[place + 1] & 0x1F) << 6,
                        flip: (ram[place + 1] & 0x80 != 0, false),
                    }
                },
            );
        }
        for &[x, y, code, attr] in b.sprites.as_chunks::<4>().0 {
            if attr & 0xFF00 == 0xFF00 {
                break;
            }
            let wide = i32::from(attr >> 8 & 15) + 1;
            let flip = attr & 0x80 != 0;
            // Behind the maps above the first one, or above the second.
            let hidden = if attr & 0x1000 != 0 { !3 } else { !1 };
            let mut tile = Cell {
                code: usize::from(code) | usize::from(attr & 0x8000 != 0) << 16,
                pens: (attr & 0x3F) << 6,
                flip: (flip, false),
            };
            let (x, y) = (i32::from(x & 0x1FF) + 8, i32::from(y));
            for n in 0..wide {
                let column = if flip { wide - 1 - n } else { n };
                self.canvas.sprite(&self.tiles, tile, (x + column * 16, y), 0, Some(hidden));
                tile.code += 1;
            }
        }
        self.canvas.show(&b.colours, &mut self.fb);
    }
}

impl ArcadeDriver for SilkroadDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Unico Silkroad (MC68EC020 @ 16 MHz + YM2151 + 2x MSM6295)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        const KEYS: [(u16, u16); 7] = [
            (ArcadePad::BTN3, 0x02),
            (ArcadePad::BTN2, 0x04),
            (ArcadePad::BTN1, 0x08),
            (ArcadePad::LEFT, 0x10),
            (ArcadePad::RIGHT, 0x20),
            (ArcadePad::DOWN, 0x40),
            (ArcadePad::UP, 0x80),
        ];
        let b = &mut self.board;
        let [p1, p2] = [input.pads[0], input.pads[1]];
        b.inputs[0] = low_bits(p1, &KEYS) << 8 | low_bits(p2, &KEYS) & 0xFF;
        b.inputs[1] = low_bits(
            p1,
            &[(ArcadePad::COIN, 1), (ArcadePad::START, 4), (ArcadePad::SERVICE, 0x10)],
        ) & low_bits(p2, &[(ArcadePad::COIN, 2), (ArcadePad::START, 8)]);
        if input.service_active || p1.has(ArcadePad::TEST) {
            b.inputs[1] &= !0x20;
        }

        // A frame starts at vertical blank.
        let (start, end) = self.clock.bounds(self.cpu.cycles());
        if start.is_some() {
            b.irqs |= 1 << 4;
            self.cpu.invalidate_irq_cache();
        }
        super::kit::run_020("maincpu", &mut self.cpu, &mut self.board, end);

        let b = &mut self.board;
        let now = b.stock(end);
        self.mixer.begin_frame(self.clock.out_samples());
        b.opm.mix(&mut self.mixer, now);
        for oki in &mut b.oki {
            oki.run_to(now, CLOCK);
            // 0.45 of full scale.
            oki.mix(&mut self.mixer, 461);
        }
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        b.ram.fill(0);
        for ram in [&mut b.sprites, &mut b.maps, &mut b.palette] {
            ram.fill(0);
        }
        b.colours.fill([0, 0, 0, 255]);
        (b.scroll, b.irqs) = ([0; 12], 0);
        self.cpu.reset(b);
        let now = b.stock(self.cpu.cycles());
        b.opm.reset(now);
        for oki in &mut b.oki {
            oki.reset(now, CLOCK);
        }
        b.oki[0].set_bank(1);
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
        // Two lives, all effects, demo sounds, a coin for a credit.
        let mut switches = 0xF71C;
        switches |= match config.difficulty {
            Difficulty::Default | Difficulty::Normal => 0,
            Difficulty::Easiest => 0x60,
            Difficulty::Easy => 0x20,
            Difficulty::Hard => 0xC0,
            Difficulty::Hardest => 0x80,
        };
        if config.free_play {
            switches &= !0x200;
        }
        self.board.switches = switches;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SILK", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            io.bytes(&mut b.ram);
            if !rams(io, &mut [&mut b.sprites, &mut b.maps, &mut b.palette]) {
                return;
            }
            b.scroll.state(io);
            b.opm.state(io);
            for oki in &mut b.oki {
                oki.state(io);
            }
            b.irqs.state(io);
            self.clock.state(io);
            if io.loading() {
                for (to, &word) in b.colours.iter_mut().zip(&b.palette) {
                    *to = rgb555(word);
                }
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.ram)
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
    // Two bits of a pixel in each third, the other way round.
    let graphics: Vec<u8> = region("gfx")?.iter().map(|b| !b).collect();
    let third = graphics.len() / 3 * 8;
    let planes = [8, 0, third + 8, third, 2 * third + 8, 2 * third];
    let columns: [usize; 16] = std::array::from_fn(|x| x / 8 * 16 + x % 8);
    let lines: [usize; 16] = std::array::from_fn(|y| y * 32);
    let layout = Layout { planes: &planes, columns: &columns, lines: &lines, step: 512 };
    let mut rom = swapped(region("maincpu")?);
    rom.resize(0x20_0000, 0xFF);
    let mut driver = SilkroadDriver {
        desc: rom_set.desc,
        cpu: Cpu::new(Model::Mc68ec020),
        tiles: Tiles::new(&graphics, &layout, third / 512),
        board: Board {
            rom,
            ram: vec![0; 0x2_0000],
            sprites: vec![0; 0x800],
            maps: vec![0; 0x8000],
            palette: vec![0; 0x1000],
            colours: vec![[0, 0, 0, 255]; 0x1000],
            scroll: [0; 12],
            // The chip is at a quarter of full scale here.
            opm: Clocked::new(Ym2151::new(), 3_579_545, 64, CLOCK, 1024),
            oki: [
                BankedOki::new(region("oki1")?, 0x2_0000),
                BankedOki::new(region("oki2")?, 0).at(2_000_000),
            ],
            clock: CLOCK,
            irqs: 0,
            inputs: [0xFFFF; 2],
            switches: 0,
        },
        clock: FrameClock::new(CLOCK, 6_000),
        canvas: Canvas::new(SIZE, (50, 16)),
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
