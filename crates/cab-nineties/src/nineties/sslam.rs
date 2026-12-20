//! Playmark's Super Slam: a 68000 at 12 MHz whose program shows through all of its space under the RAM, three maps
//! and sprites of 8x8 tiles, and an MSM6295 that an 87C751 plays. The 87C751's program is not dumped: here, as in
//! MAME, the commands play samples and music through tables of what it is known to do.
//!
//! A port of MAME 0.289's `src/mame/playmark/sslam.cpp` and `sslam_v.cpp` (BSD-3-Clause, Pierpaolo Prazzoli,
//! Quench).

use cab_board::m68k::{self, Irqs};
use cab_gaelco::gaelco::common::{
    BankedOki, FrameClock, byte_lane, byte_of, merge, pal5, rom_words,
};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::canvas::{Canvas, Cell, Layout, Map, Tiles};
use super::kit::low_bits;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "sslam";

const CLOCK: u64 = 12_000_000;
const SIZE: (usize, usize) = (304, 240);
/// The music's sequencer steps at 250 Hz.
const BAR: u64 = CLOCK / 250;

/// The sample that each command plays; 0xFF for none.
const COMMANDS: [u8; 64] = [
    0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x70,
    0x71, //
    0x72, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x73, 0x74,
    0x75, //
    0x76, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x63, 0x64, 0x6b, 0xff, 0xff, 0x60, 0x20, 0x6c,
    0x65, //
    0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0xff, 0x69, 0xff, 0x20, 0xff,
];

/// The samples of each piece of music in turn: 0 ends it, 0xFF starts it again.
const TRACKS: [&[u8]; 8] = [
    &[0x00, 0x00],
    &[0x60, 0x60, 0x61, 0x61, 0x60, 0x60, 0x61, 0x62, 0xff],
    &[0x63, 0x00],
    &[0x64, 0x00],
    &[
        0x65, 0x65, 0x66, 0x66, 0x65, 0x65, 0x66, 0x67, 0x67, 0x68, 0x65, 0x65, 0x67, 0x65, 0x66,
        0x66, 0x67, 0x68, 0xff,
    ],
    &[0x69, 0xff],
    &[0x6b, 0x6a, 0x6a, 0x6b, 0x6a, 0xff],
    &[0x6c, 0xff],
];

/// What the sound MCU does, as MAME has it.
struct Music {
    oki: BankedOki,
    track: u8,
    melody: usize,
    bar: usize,
    bank: u8,
    /// The next step of the sequencer, if a track plays.
    next: Option<u64>,
}

impl Music {
    fn play(&mut self, track: bool, data: u8, at: u64) {
        let status = self.oki.read();
        if data < 0x80 {
            if track {
                if self.track != data {
                    self.track = data;
                    self.bar = 0;
                    if status & 8 != 0 {
                        self.oki.write(0x40);
                    }
                    self.oki.write(0x80 | data);
                    self.oki.write(0x81);
                    self.next = Some(at + BAR);
                }
            } else if let Some(voice) = (0..3).find(|v| status >> v & 1 == 0) {
                self.oki.write(0x80 | data);
                self.oki.write(0x10 << voice | 1);
            }
        } else {
            if track {
                self.stop();
            }
            self.oki.write(data & 0x7F);
        }
    }

    fn stop(&mut self) {
        (self.next, self.track, self.melody, self.bar) = (None, 0, 0, 0);
    }

    fn command(&mut self, data: u8, at: u64) {
        if data >= 0x40 {
            // 0xFE resets the MCU; MAME only stops the music, as a reset would lose the first coin's sound.
            if data == 0xFE {
                self.play(true, 0xC0, at);
            }
            return;
        }
        if data == 0 {
            (self.bar, self.melody) = (0, 0);
            return;
        }
        let sound = COMMANDS[usize::from(data)];
        let melody = |bank: u8, this: &mut Self, melody: usize| {
            if this.bank != bank {
                this.oki.set_bank(bank);
                this.bank = bank;
            }
            this.melody = melody;
            if melody == 0 {
                this.bar = 0;
            }
            this.play(melody != 0, sound, at);
        };
        match sound {
            0xFF => {}
            // The calls of bank 1, which the MCU does not choose.
            0x70.. => self.play(false, sound, at),
            0x69.. => melody(
                2,
                self,
                match sound {
                    0x69 => 5,
                    0x6B => 6,
                    0x6C => 7,
                    _ => 0,
                },
            ),
            0x65.. => melody(1, self, 4),
            0x60.. => melody(
                0,
                self,
                match sound {
                    0x60 => 1,
                    0x63 => 2,
                    0x64 => 3,
                    _ => 0,
                },
            ),
            _ => self.play(false, sound, at),
        }
    }

    /// The sequencer's step: the next sample of the track when the last one ends.
    fn step(&mut self) {
        if self.oki.read() & 8 == 0 {
            self.bar += 1;
            let mut pattern = TRACKS[self.melody].get(self.bar).copied().unwrap_or(0);
            if pattern == 0xFF {
                self.bar = 0;
                pattern = TRACKS[self.melody][0];
            }
            if pattern != 0 {
                self.oki.write(0x80 | pattern);
                self.oki.write(0x81);
            } else {
                self.stop();
            }
        }
    }
}

/// The board behind the 68000's bus.
struct Board {
    rom: Vec<u16>,
    low_ram: Vec<u16>,
    ram: Vec<u16>,
    /// The back map, the middle one and the text, from 100000.
    vram: Vec<u16>,
    regs: [u16; 7],
    sprites: Vec<u16>,
    palette: Vec<u16>,
    colours: Vec<[u8; 4]>,
    /// The protection at 458: a number times 0xB1.
    product: u32,
    music: Music,
    clock: u64,
    irqs: Irqs,
    ports: [u8; 7],
}

impl Board {
    fn read(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr as usize & 0xFF_FFFE;
        match a {
            0x458 => (self.product >> 16) as u16,
            0x45A => self.product as u16,
            0x400..=0x7_FFFF => self.low_ram[a >> 1],
            0x10_0000..=0x10_FFFF => self.vram[(a >> 1) & 0x7FFF],
            0x11_0000..=0x11_000D => self.regs[(a - 0x11_0000) >> 1],
            0x20_1000..=0x20_1FFF => self.sprites[(a >> 1) & 0x7FF],
            0x28_0000..=0x28_0FFF => self.palette[(a >> 1) & 0x7FF],
            0x30_0010..=0x30_001D => {
                let _ = at;
                u16::from(self.ports[(a - 0x30_0010) >> 1])
            }
            0xF0_0000.. => self.ram[(a >> 1) & 0x7_FFFF],
            _ => self.rom[(a >> 1) & 0x7_FFFF],
        }
    }

    fn write(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let a = addr as usize & 0xFF_FFFE;
        match a {
            0x45A => self.product = u32::from(val & 0xFFF) * 0xB1,
            0x458 => {}
            0x400..=0x7_FFFF => merge(&mut self.low_ram[a >> 1], val, mask),
            0x10_0000..=0x10_FFFF => merge(&mut self.vram[(a >> 1) & 0x7FFF], val, mask),
            0x11_0000..=0x11_000D => merge(&mut self.regs[(a - 0x11_0000) >> 1], val, mask),
            0x20_1000..=0x20_1FFF => merge(&mut self.sprites[(a >> 1) & 0x7FF], val, mask),
            0x28_0000..=0x28_0FFF => {
                let n = (a >> 1) & 0x7FF;
                merge(&mut self.palette[n], val, mask);
                self.colours[n] = colour(self.palette[n]);
            }
            0x30_001E if mask & 0xFF != 0 => {
                self.music.oki.run_to(at, self.clock);
                self.music.command(val as u8, at);
            }
            0xF0_0000.. => merge(&mut self.ram[(a >> 1) & 0x7_FFFF], val, mask),
            _ => {}
        }
    }
}

/// Four bits each of red, green and blue from the top down, and their lowest bits at 3, 2 and 1.
fn colour(w: u16) -> [u8; 4] {
    let c = |top: u16, low: u16| pal5((w >> top & 15) << 1 | (w >> low & 1));
    [c(12, 3), c(8, 2), c(4, 1), 255]
}

impl forge_m68000::Bus for Board {
    #[inline(always)]
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        byte_of(self.read(addr, at), addr)
    }

    #[inline(always)]
    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        self.read(addr, at)
    }

    #[inline(always)]
    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        let (val, mask) = byte_lane(addr, val);
        self.write(addr, val, mask, at);
    }

    #[inline(always)]
    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        self.write(addr, val, 0xFFFF, at);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.irqs.ipl(at.saturating_sub(4))
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.irqs.ipl(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.irqs.next(at)
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.irqs.clear(level);
        None
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr as usize & 0xFF_FFFF;
        (0x400..0x8_0000).contains(&a) && !(0x458..0x45C).contains(&a) || a >= 0xF0_0000
    }
}

/// The board.
struct SlamDriver {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    /// Sprites' 8x8 tiles, the maps' 16x16 ones and the text's 8x8 ones.
    tiles: [Tiles; 3],
    clock: FrameClock,
    canvas: Canvas,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl SlamDriver {
    fn render(&mut self) {
        let b = &self.board;
        if b.regs[6] & 1 == 0 {
            self.canvas.clear(0);
            self.canvas.show(&[[0, 0, 0, 255]], &mut self.fb);
            return;
        }
        let r = b.regs.map(i32::from);
        let bg = Map { tiles: &self.tiles[1], size: (32, 32), clear: None, mark: 0 };
        self.canvas.map(
            &bg,
            |line| (r[4] + 4, r[5] + 8 + line),
            |column, row| {
                let tile = b.vram[row * 32 + column];
                Cell {
                    code: usize::from(tile & 0x1FFF),
                    pens: (tile >> 13) * 16,
                    flip: (false, false),
                }
            },
        );
        // The title screen's middle map does not wrap: past 0x8C8 its right part is cut, and the back map shows there.
        let cut = (r[2] + 2 - 0x8C8).max(0) as usize;
        let from = SIZE.0.saturating_sub(cut);
        let kept = (cut > 0).then(|| self.canvas.save_from(from));
        let middle = Map { tiles: &self.tiles[1], size: (32, 32), clear: Some(0), mark: 0 };
        self.canvas.map(
            &middle,
            |line| (r[2] + 2, r[3] + 8 + line),
            |column, row| {
                let tile = b.vram[0x2000 + row * 32 + column];
                Cell {
                    code: usize::from(tile & 0xFFF) + 0x2000,
                    pens: 0x100 + (tile >> 12) * 16,
                    flip: (false, false),
                }
            },
        );
        if let Some(kept) = kept {
            self.canvas.restore_from(from, &kept);
        }
        self.sprites();
        let b = &self.board;
        let text = Map { tiles: &self.tiles[2], size: (64, 64), clear: Some(0), mark: 0 };
        self.canvas.map(
            &text,
            |line| (r[0] + 1, (r[1] & 0xFF) + 8 + line),
            |column, row| {
                let tile = b.vram[0x4000 + row * 64 + column];
                Cell {
                    code: usize::from(tile & 0xFFF) + 0xC000,
                    pens: 0x200 + (tile >> 12) * 16,
                    flip: (false, false),
                }
            },
        );
        self.canvas.show(&b.colours, &mut self.fb);
    }

    /// The sprites in order until one marks the end; a sprite is four 8x8 tiles, or one.
    fn sprites(&mut self) {
        let s = &self.board.sprites;
        let mut i = 3;
        while i + 3 < s.len() {
            let e = &s[i..i + 4];
            i += 4;
            if e[0] & 0x2000 != 0 {
                break;
            }
            let x = i32::from(e[2] & 0x1FF) - 23;
            let mut y = 0xFF - i32::from(e[0] & 0x1FF) - 23;
            if y < 0 {
                y += 256;
            }
            if y >= 249 {
                y -= 256;
            }
            let pens = 0x300 + (e[2] >> 12) * 16;
            let flip = e[0] & 0x4000 != 0;
            let code = usize::from(e[3]);
            let mut put = |code: usize, at: (i32, i32)| {
                self.canvas.sprite(
                    &self.tiles[0],
                    Cell { code, pens, flip: (flip, false) },
                    at,
                    0,
                    None,
                );
            };
            if e[0] & 0x1000 != 0 {
                put(if flip { code ^ 2 } else { code }, (x, y));
            } else {
                let (left, right) = if flip { (x + 8, x) } else { (x, x + 8) };
                put(code, (left, y));
                put(code + 1, (left, y + 8));
                put(code + 2, (right, y));
                put(code + 3, (right, y + 8));
            }
        }
    }
}

impl ArcadeDriver for SlamDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Playmark Super Slam (MC68000 @ 12 MHz + MSM6295)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        const KEYS: [(u16, u16); 8] = [
            (ArcadePad::RIGHT, 0x01),
            (ArcadePad::LEFT, 0x02),
            (ArcadePad::DOWN, 0x04),
            (ArcadePad::UP, 0x08),
            (ArcadePad::BTN1, 0x10),
            (ArcadePad::BTN2, 0x20),
            (ArcadePad::BTN3, 0x40),
            (ArcadePad::START, 0x80),
        ];
        let b = &mut self.board;
        let mut coins = 0xFF;
        for (n, pad) in input.pads.iter().take(4).enumerate() {
            b.ports[1 + n] = low_bits(*pad, &KEYS) as u8;
            if n < 3 && pad.has(ArcadePad::COIN) {
                coins &= !(0x10 << n);
            }
        }
        b.ports[0] = coins;

        let (start, end) = self.clock.bounds(self.cpu.cycles());
        if let Some(start) = start {
            b.irqs.raise_on(&mut self.cpu, 2, FrameClock::irq_at(start));
        }
        // The 68000 runs to each step of the music's sequencer.
        loop {
            let b = &self.board;
            let until = b.music.next.filter(|&t| t < end).unwrap_or(end);
            crate::trace::run_m68k(&mut self.cpu, &mut self.board, until, |_| true);
            let b = &mut self.board;
            match b.music.next {
                Some(t) if t < end => {
                    b.music.oki.run_to(t, b.clock);
                    b.music.next = Some(t + BAR);
                    b.music.step();
                }
                _ => break,
            }
        }
        let b = &mut self.board;
        self.mixer.begin_frame(self.clock.out_samples());
        b.music.oki.run_to(end, b.clock);
        // 0.8 of full scale.
        b.music.oki.mix(&mut self.mixer, 819);
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        for ram in [&mut b.low_ram, &mut b.ram, &mut b.vram, &mut b.sprites, &mut b.palette] {
            ram.fill(0);
        }
        b.colours.fill([0, 0, 0, 255]);
        (b.regs, b.product) = ([0; 7], 0);
        b.irqs = Irqs::default();
        m68k::reset(&mut self.cpu, b);
        let m = &mut b.music;
        m.oki.reset(self.cpu.cycles(), b.clock);
        m.oki.set_bank(0);
        m.bank = 0;
        m.stop();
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
        // DSW2 at 30001a (demo sounds off), DSW1 at 30001c.
        (b.ports[5], b.ports[6]) = (0x7F, 0xFF);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SSLM", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            for ram in [&mut b.low_ram, &mut b.ram, &mut b.vram, &mut b.sprites, &mut b.palette] {
                for w in ram.iter_mut() {
                    w.state(io);
                }
            }
            b.regs.state(io);
            b.product.state(io);
            let m = &mut b.music;
            m.oki.state(io);
            m.track.state(io);
            let mut v = [m.melody as u8, m.bar as u8];
            v.state(io);
            (m.melody, m.bar) = (usize::from(v[0] & 7), usize::from(v[1]).min(18));
            m.bank.state(io);
            let mut next = m.next.unwrap_or(u64::MAX);
            next.state(io);
            m.next = (next != u64::MAX).then_some(next);
            b.irqs.held.state(io);
            b.irqs.at.state(io);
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

/// Creates the board of `rom_set`.
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let region = |name: &str| rom_set.require_region(name);
    let gfx = region("gfx1")?;
    let sprites = region("gfx2")?;
    let quarter = |rom: &[u8]| rom.len() * 8 / 4;
    let planes = |rom: &[u8]| [0, quarter(rom), 2 * quarter(rom), 3 * quarter(rom)];
    let columns: [usize; 16] = std::array::from_fn(|x| x % 8 + x / 8 * 128);
    let lines: [usize; 16] = std::array::from_fn(|y| y * 8);
    let (gp, sp) = (planes(gfx), planes(sprites));
    let big = Layout { planes: &gp, columns: &columns, lines: &lines, step: 256 };
    let small = Layout { planes: &gp, columns: &columns[..8], lines: &lines[..8], step: 64 };
    let sprite = Layout { planes: &sp, columns: &columns[..8], lines: &lines[..8], step: 64 };
    // The samples' three banks: the first 128 KiB of the ROM, then one of its other quarters.
    let file = region("oki")?;
    let mut samples = vec![0; 0xC_0000];
    samples[..0x4_0000].copy_from_slice(&file[..0x4_0000]);
    for (bank, part) in [(1, 0x4_0000), (2, 0x6_0000)] {
        let at = bank * 0x4_0000;
        samples[at..at + 0x2_0000].copy_from_slice(&file[..0x2_0000]);
        samples[at + 0x2_0000..at + 0x4_0000].copy_from_slice(&file[part..part + 0x2_0000]);
    }
    let mut driver = SlamDriver {
        desc: rom_set.desc,
        cpu: Cpu::new(),
        tiles: [
            Tiles::new(sprites, &sprite, sprites.len() / 4 / 8),
            Tiles::new(gfx, &big, gfx.len() / 4 / 32),
            Tiles::new(gfx, &small, gfx.len() / 4 / 8),
        ],
        board: Board {
            rom: rom_words(&region("maincpu")?[..0x10_0000]),
            low_ram: vec![0; 0x4_0000],
            ram: vec![0; 0x8_0000],
            vram: vec![0; 0x8000],
            regs: [0; 7],
            sprites: vec![0; 0x800],
            palette: vec![0; 0x800],
            colours: vec![[0, 0, 0, 255]; 0x800],
            product: 0,
            music: Music {
                oki: BankedOki::new(&samples, 0x4_0000),
                track: 0,
                melody: 0,
                bar: 0,
                bank: 0,
                next: None,
            },
            clock: CLOCK,
            irqs: Irqs::default(),
            ports: [0xFF; 7],
        },
        clock: FrameClock::new(CLOCK, 5_800),
        canvas: Canvas::new(SIZE, (8, 8)),
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
