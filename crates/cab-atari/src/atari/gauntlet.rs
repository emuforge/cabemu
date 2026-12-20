//! Atari's Gauntlet board (1985): Gauntlet, Gauntlet II and Vindicators Part II.
//!
//! A 68010 at 7.16 MHz, a playfield of 64 by 64 tiles, motion objects linked in lists with a
//! start for every eight lines, a layer of characters, and a 6502 with a YM2151, a POKEY and a
//! TMS5220C. Four players have a joystick and two buttons each.
//!
//! Ported from MAME 0.289's `atari/gauntlet.cpp` (BSD-3-Clause, Aaron Giles).

use cab_board::m68k::{self, Irqs};
use cab_board::{frame, trace};
use cab_rom::{LoadedRomSet, Orientation, RomSetDesc, ScreenSpec};
use cab_sched::AudioMixer;
use forge_m68000::{Bus, Cpu};
use forge_state::{StateIo, Stateful};

use super::eeprom::Eeprom;
use super::gauntlet_roms::{GAUNT2, GAUNTLET, VINDCTR2};
use super::motion::{Config, EMPTY, Field, MotionObjects};
use super::roms;
use super::slapstic::Slapstic;
use super::sound::{Kind, Parts, SoundBoard};
use super::tiles::{Cell, Tiles, alpha_row, irgb4444, playfield_row};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_gauntlet";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari Gauntlet (68010 + 6502, YM2151, POKEY, TMS5220C)";

const WIDTH: usize = 336;
const HEIGHT: usize = 240;
/// The 68010's and the pixels' clock are the same: 456 to a line, 262 lines.
const LINE: u64 = 456;
const LINES: u64 = 262;
const FRAME: u64 = LINE * LINES;
const CLOCK: f64 = 14_318_181.0 / 2.0;
/// The 6502 runs at a quarter of the 68010's clock.
const SOUND_DIVIDER: u64 = 4;
/// Vertical blanks without a kick after which the watchdog resets the board.
const WATCHDOG: u8 = 8;

const SCREEN: ScreenSpec = ScreenSpec {
    width: WIDTH as u32,
    height: HEIGHT as u32,
    refresh_hz: CLOCK / FRAME as f64,
    orientation: Orientation::Horizontal,
};

const fn set(
    shortname: &'static str,
    description: &'static str,
    year: &'static str,
    players: u8,
    buttons: u8,
    regions: &'static [cab_rom::RomRegionDesc],
) -> RomSetDesc {
    RomSetDesc {
        shortname,
        parent: None,
        bios: None,
        description,
        year,
        manufacturer: "Atari Games",
        driver_id: DRIVER_ID,
        screen: SCREEN,
        players,
        buttons,
        uses_pointer: false,
        uses_analog: buttons == 4,
        regions,
    }
}

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[
    set("gauntlet", "Gauntlet (rev 14)", "1985", 4, 2, GAUNTLET),
    set("gaunt2", "Gauntlet II", "1986", 4, 2, GAUNT2),
    set("vindctr2", "Vindicators Part II (rev 3)", "1988", 2, 4, VINDCTR2),
];

const MOTION: Config = Config {
    split: true,
    slip_offset: 1,
    link: Field::new(3, 0x03FF),
    code: Field::new(0, 0x7FFF),
    color: Field::new(1, 0x000F),
    x: Field::new(1, 0xFF80),
    y: Field::new(2, 0xFF80),
    width: Field::new(2, 0x0038),
    height: Field::new(2, 0x0007),
    hflip: Field::new(2, 0x0040),
    ..Config::BASE
};

/// Where things are in the video RAM, in words.
const MOTION_RAM: usize = 0x1000;
const ALPHA_RAM: usize = 0x2800;
const Y_SCROLL: usize = 0x2FB7;
const SLIP_RAM: usize = 0x2FC0;
const VIDEO_WORDS: usize = 0x3000;

struct Video {
    ram: Box<[u16; VIDEO_WORDS]>,
    colors: Box<[u16; 0x400]>,
    rgba: Box<[[u8; 4]; 0x400]>,
    x_scroll: u16,
    tiles: Tiles,
    characters: Tiles,
    objects: MotionObjects,
    /// Vindicators Part II: the playfield's colours start lower, and its bases' shadows are off.
    vindicators: bool,
    picture: Vec<u8>,
    /// The next line to draw, and whether this frame is drawn at all.
    line: i32,
    render: bool,
}

impl Video {
    /// Draws the lines up to `last` as the registers and the RAM stand.
    fn draw_to(&mut self, last: i32) {
        let last = last.min(HEIGHT as i32 - 1);
        let first = self.line;
        if last < first {
            return;
        }
        self.line = last + 1;
        if !self.render {
            return;
        }
        let y_word = self.ram[Y_SCROLL];
        let y_scroll = i32::from(y_word >> 7);
        self.objects.scroll = (i32::from(self.x_scroll & 0x1FF), y_scroll);
        self.objects.draw(
            &self.ram[MOTION_RAM..ALPHA_RAM - 0x800],
            &self.ram[SLIP_RAM..SLIP_RAM + 0x40],
            &self.tiles,
            (first, last),
        );
        let bank = u32::from(y_word & 3) << 12;
        let base = if self.vindicators { 0x200 } else { 0x280 };
        let x_scroll = usize::from(self.x_scroll & 0x1FF);
        let mut line = [0u16; WIDTH];
        for y in first..=last {
            let row = (y + y_scroll) as usize & 0x1FF;
            let ram = &self.ram;
            playfield_row(&mut line, &self.tiles, x_scroll, row & 7, |column| {
                let v = ram[(column & 63) << 6 | row >> 3];
                Cell {
                    tile: (bank | u32::from(v & 0xFFF)) ^ 0x800,
                    color: base + ((v >> 12 & 7) << 4),
                    flip: v & 0x8000 != 0,
                }
            });
            if let Some(objects) = self.objects.row(y as usize) {
                for (p, &o) in line.iter_mut().zip(objects) {
                    if o == EMPTY {
                        continue;
                    }
                    // Pen 1 is a shadow: it changes the playfield's colour.
                    if o & 0x0F != 1 {
                        *p = o;
                    } else if !self.vindicators || o & 0xF0 != 0 {
                        *p ^= 0x80;
                    }
                }
            }
            let characters = &self.ram[ALPHA_RAM + (y as usize >> 3 << 6)..][..64];
            alpha_row(&mut line, &self.characters, y as usize & 7, |n| {
                let v = characters[n];
                let color = (v >> 10 & 0x0F | v >> 9 & 0x20) << 2;
                (u32::from(v & 0x3FF), color, v & 0x8000 != 0)
            });
            let out = &mut self.picture[y as usize * WIDTH * 4..][..WIDTH * 4];
            for (d, &p) in out.as_chunks_mut::<4>().0.iter_mut().zip(&line) {
                *d = self.rgba[usize::from(p & 0x3FF)];
            }
        }
    }
}

struct Board {
    rom: Vec<u16>,
    ram: Box<[u16; 0x1000]>,
    eeprom: Eeprom,
    slapstic: Slapstic,
    video: Video,
    sound: SoundBoard,
    irqs: Irqs,
    /// Each player's port, low bits first, as the 68010 reads them.
    ports: [u16; 4],
    service: bool,
    /// The cycle the frame started at, at its vertical blank.
    frame: i64,
    watchdog: u8,
}

/// What an address is.
enum Place {
    Rom(usize),
    Protected(usize),
    Ram(usize),
    Eeprom(usize),
    Io(u32),
    Video(usize),
    Color(usize),
    XScroll,
    Nothing,
}

impl Board {
    #[inline(always)]
    fn place(a: u32) -> Place {
        let word = |m: u32| ((a & m) >> 1) as usize;
        if a & 0x50_0000 == 0 && a < 0x80_0000 {
            return if a & 0x7_8000 == 0x3_8000 {
                Place::Protected(word(0x1FFF))
            } else {
                Place::Rom(word(0x7_FFFF))
            };
        }
        match a & 0xD0_0000 {
            0x80_0000 => match a & 0x3000 {
                0x2000 => Place::Eeprom(word(0x3FF)),
                0x3000 => Place::Io(a & 0x17F),
                _ => Place::Ram(word(0x1FFF)),
            },
            0x90_0000 => match a & 0x3_0000 {
                0 if a & 0x7FFF < 0x6000 => Place::Video(word(0x7FFF)),
                0x1_0000 => Place::Color(word(0x7FF)),
                0x3_0000 => Place::XScroll,
                _ => Place::Nothing,
            },
            _ => Place::Nothing,
        }
    }

    /// The chip that guards the protected ROM sees every address.
    #[inline(always)]
    fn guard(&mut self, a: u32) {
        let inside = a & 0xD7_8000 == 0x3_8000;
        if inside || self.slapstic.listens() {
            self.slapstic.access(a >> 1, inside);
        }
    }

    /// The line the beam is on at cycle `at`.
    fn line(&self, at: u64) -> i32 {
        let line = (at as i64 - self.frame).max(0) as u64 / LINE;
        ((line + HEIGHT as u64) % LINES) as i32
    }

    fn catch_up(&mut self, at: u64) {
        self.sound.run(at / SOUND_DIVIDER);
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u32, at: u64) -> u16 {
        match a & 0x10E {
            n @ (0 | 2 | 4 | 6) => self.ports[n as usize / 2],
            8 => {
                self.catch_up(at);
                let mut v = 0;
                if !self.service {
                    v |= 0x08;
                }
                if self.sound.answer_waits() {
                    v |= 0x10;
                }
                if self.sound.command_waits() {
                    v |= 0x20;
                }
                if self.line(at) < HEIGHT as i32 {
                    v |= 0x40;
                }
                v
            }
            0xE => {
                self.catch_up(at);
                let v = self.sound.take_answer();
                self.irqs.clear(6);
                0xFF00 | u16::from(v)
            }
            _ => 0xFFFF,
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u32, v: u16, at: u64) {
        match a & 0x170 {
            0x100 => self.watchdog = 0,
            0x120 if a & 0xE == 0xE => {
                self.catch_up(at);
                self.sound.set_running(v & 1 != 0);
                if !self.sound.answer_waits() {
                    self.irqs.clear(6);
                }
            }
            0x140 => self.irqs.clear(4),
            0x150 => self.eeprom.unlock(),
            0x170 => {
                self.catch_up(at);
                self.sound.command(v as u8);
            }
            _ => {}
        }
    }

    #[inline(always)]
    fn read(&mut self, a: u32, at: u64) -> u16 {
        self.guard(a);
        match Self::place(a) {
            Place::Rom(i) => self.rom[i],
            Place::Protected(i) => self.rom[0x1_C000 | self.slapstic.bank() << 12 | i],
            Place::Ram(i) => self.ram[i & 0xFFF],
            Place::Video(i) => self.video.ram[i],
            Place::Color(i) => self.video.colors[i & 0x3FF],
            Place::Eeprom(i) => 0xFF00 | u16::from(self.eeprom.read(i)),
            Place::Io(a) => self.io_read(a, at),
            Place::XScroll | Place::Nothing => 0xFFFF,
        }
    }

    /// Writes the bits of `v` that `mask` covers.
    #[inline(always)]
    fn write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        self.guard(a);
        let merge = |old: u16| old & !mask | v & mask;
        match Self::place(a) {
            Place::Ram(i) => self.ram[i & 0xFFF] = merge(self.ram[i & 0xFFF]),
            Place::Video(i) => {
                let new = merge(self.video.ram[i]);
                if i == Y_SCROLL && new != self.video.ram[i] {
                    self.draw_before(at, 0);
                }
                self.video.ram[i] = new;
            }
            Place::Color(i) => {
                let i = i & 0x3FF;
                let new = merge(self.video.colors[i]);
                if new != self.video.colors[i] {
                    self.draw_before(at, 1);
                    self.video.colors[i] = new;
                    self.video.rgba[i] = irgb4444(new);
                }
            }
            Place::XScroll => {
                let new = merge(self.video.x_scroll);
                if new != self.video.x_scroll {
                    self.draw_before(at, 0);
                    self.video.x_scroll = new;
                }
            }
            Place::Eeprom(i) if mask & 0xFF != 0 => self.eeprom.write(i, v as u8),
            Place::Io(a) if mask & 0xFF != 0 || a & 0x171 != 0x170 => self.io_write(a, v, at),
            _ => {}
        }
    }

    /// Draws what the beam has passed, before something changes: to the line it is on, or
    /// `less` lines before that.
    fn draw_before(&mut self, at: u64, less: i32) {
        let line = self.line(at);
        if line < HEIGHT as i32 {
            self.video.draw_to(line - less);
        }
    }
}

impl Bus for Board {
    #[inline(always)]
    fn read_byte(&mut self, a: u32, at: u64) -> u8 {
        let v = self.read(a & !1, at);
        if a & 1 == 0 { (v >> 8) as u8 } else { v as u8 }
    }

    #[inline(always)]
    fn read_word(&mut self, a: u32, at: u64) -> u16 {
        self.read(a, at)
    }

    #[inline(always)]
    fn write_byte(&mut self, a: u32, v: u8, at: u64) {
        let mask = if a & 1 == 0 { 0xFF00 } else { 0x00FF };
        self.write(a & !1, u16::from(v) * 0x101, mask, at);
    }

    #[inline(always)]
    fn write_word(&mut self, a: u32, v: u16, at: u64) {
        self.write(a, v, 0xFFFF, at);
    }

    #[inline(always)]
    fn ipl(&mut self, at: u64) -> u8 {
        self.irqs.ipl(at)
    }

    #[inline(always)]
    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.irqs.ipl(sample)
    }

    #[inline(always)]
    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.irqs.next(at)
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, a: u32) -> bool {
        a & 0xD0_3000 == 0x80_3000
    }

    #[inline(always)]
    fn read_is_pure(&self, a: u32) -> bool {
        !self.slapstic.listens() && matches!(Self::place(a), Place::Rom(_) | Place::Ram(_))
    }
}

/// A Gauntlet board.
pub struct Gauntlet {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    mixer: AudioMixer,
    audio: Vec<i16>,
    /// The sample position of the frame's end, in 1/65536ths.
    samples: u64,
}

impl Gauntlet {
    fn new(roms: &LoadedRomSet) -> Result<Self, String> {
        let desc = roms.desc;
        let (chip, swapped): (u8, &[usize]) = match desc.shortname {
            "gaunt2" => (106, &[0, 0x4_0000, 0x5_0000]),
            "vindctr2" => (118, &[0, 0x4_0000, 0x5_0000, 0x6_0000, 0x7_0000]),
            _ => (104, &[0, 0x4_0000]),
        };
        let vindicators = chip == 118;
        let mut tiles = roms.require_region("spr_tiles")?.to_vec();
        if chip == 106 {
            // Four chips are half the size of the others, and seen twice.
            for at in [0x1_0000, 0x2_8000, 0x4_0000, 0x5_8000] {
                tiles.copy_within(at..at + 0x4000, at + 0x4000);
            }
        }
        if vindicators {
            // The address lines of the chip at 2J, and of no other, are crossed.
            let chip = tiles[0x8_8000..0x9_0000].to_vec();
            for (i, t) in tiles[0x8_8000..0x9_0000].iter_mut().enumerate() {
                *t = chip[i & 0x4000 | i << 11 & 0x3800 | i >> 3 & 0x07FF];
            }
        }
        for b in &mut tiles {
            *b = !*b;
        }
        let mut objects = MotionObjects::new(MOTION, WIDTH, HEIGHT);
        objects.code_xor = 0x800;
        let video = Video {
            ram: Box::new([0; VIDEO_WORDS]),
            colors: Box::new([0; 0x400]),
            rgba: Box::new([[0, 0, 0, 0xFF]; 0x400]),
            x_scroll: 0,
            tiles: Tiles::planar4(&tiles),
            characters: Tiles::alpha(roms.require_region("chars")?),
            objects,
            vindicators,
            picture: [0, 0, 0, 0xFF].repeat(WIDTH * HEIGHT),
            line: 0,
            render: true,
        };
        let sound = SoundBoard::new(Parts {
            kind: Kind::Gauntlet,
            program: roms.require_region("audiocpu")?.to_vec(),
            pokey: true,
            speech: true,
            samples: Vec::new(),
            level: 256,
        });
        let board = Board {
            rom: roms::program(roms, swapped)?,
            ram: Box::new([0; 0x1000]),
            eeprom: Eeprom::new(0x200),
            slapstic: Slapstic::new(chip),
            video,
            sound,
            irqs: Irqs::default(),
            ports: [0xFFFF; 4],
            service: false,
            frame: -1,
            watchdog: 0,
        };
        let mut g = Self {
            desc,
            cpu: Cpu::new_68010(),
            board,
            mixer: AudioMixer::default(),
            audio: Vec::with_capacity(2048),
            samples: 0,
        };
        m68k::reset(&mut g.cpu, &mut g.board);
        Ok(g)
    }

    fn inputs(&mut self, input: &FrameInput) {
        let b = &mut self.board;
        b.service = input.service_active;
        let mut coins = 0xFF;
        for (p, pad) in input.pads.iter().enumerate() {
            if pad.has(ArcadePad::COIN) {
                coins &= !(8 >> p);
            }
        }
        if b.service {
            coins &= !0x80;
        }
        b.sound.set_switches(coins);
        b.ports = if b.video.vindicators { tanks(input) } else { heroes(input) };
    }

    /// The watchdog's reset: everything but the memories.
    fn restart(&mut self) {
        let b = &mut self.board;
        b.slapstic.reset();
        b.sound.reset();
        b.irqs = Irqs::default();
        b.eeprom.reset();
        b.watchdog = 0;
        m68k::reset(&mut self.cpu, b);
    }
}

/// Gauntlet's ports: each player's stick, fire, and magic, which starts the game too.
fn heroes(input: &FrameInput) -> [u16; 4] {
    std::array::from_fn(|p| {
        let pad = input.pads[p];
        let mut v = 0xFFFF;
        for (bit, buttons) in [
            (0x01, [ArcadePad::BTN2, ArcadePad::START]),
            (0x02, [ArcadePad::BTN1, ArcadePad::BTN1]),
            (0x10, [ArcadePad::RIGHT, ArcadePad::RIGHT]),
            (0x20, [ArcadePad::LEFT, ArcadePad::LEFT]),
            (0x40, [ArcadePad::DOWN, ArcadePad::DOWN]),
            (0x80, [ArcadePad::UP, ArcadePad::UP]),
        ] {
            if buttons.iter().any(|&b| pad.has(b)) {
                v &= !bit;
            }
        }
        v
    })
}

/// Vindicators Part II's ports: a stick for each tread.
fn tanks(input: &FrameInput) -> [u16; 4] {
    let mut ports = [0xFFFF; 4];
    for p in 0..2 {
        ports[p] = !super::treads::read(input, p).port();
        if input.pads[p].has(ArcadePad::START) {
            ports[2] &= !(1 << p);
        }
    }
    ports
}

impl ArcadeDriver for Gauntlet {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        FAMILY_NAME.into()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.inputs(input);
        let (start, end) = frame::bounds(self.cpu.cycles(), FRAME);
        let b = &mut self.board;
        b.frame = start;
        b.video.line = 0;
        b.video.render = render_video;
        if start >= 0 {
            b.irqs.raise_on(&mut self.cpu, 4, start as u64);
            b.watchdog += 1;
            if b.watchdog >= WATCHDOG {
                self.restart();
            }
        }
        for line in 1..=LINES {
            let b = &mut self.board;
            let until = frame::at(start, line * LINE).min(end);
            trace::run_m68k(&mut self.cpu, b, until, |_| true);
            b.catch_up(until);
            if b.sound.answer_waits() && b.irqs.held & 1 << 6 == 0 {
                b.irqs.raise_on(&mut self.cpu, 6, until);
            }
            // The line that starts now.
            let y = (line + HEIGHT as u64) % LINES;
            if y & 63 == 32 {
                b.sound.raise_timed();
            }
            if y & 63 == 0 && y > 0 && y < HEIGHT as u64 {
                b.video.draw_to(y as i32 - 1);
            }
        }
        self.board.video.draw_to(HEIGHT as i32 - 1);

        self.samples +=
            ((u64::from(cab_sched::DEFAULT_SAMPLE_RATE) * FRAME) << 16) / (CLOCK as u64);
        let count = (self.samples >> 16) as usize;
        self.samples &= 0xFFFF;
        self.mixer.begin_frame(count);
        let now = self.cpu.cycles() / SOUND_DIVIDER;
        self.board.sound.end_frame(now, &mut self.mixer, render_audio);
        self.audio.clear();
        self.audio.extend_from_slice(self.mixer.finish_frame(false));
    }

    fn reset(&mut self) {
        self.board.ram.fill(0);
        self.board.video.ram.fill(0);
        self.restart();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: WIDTH as u32, height: HEIGHT as u32, rgba: &self.board.video.picture }
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GAUN", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            b.ram.state(io);
            b.eeprom.state(io);
            b.slapstic.state(io);
            b.video.ram.state(io);
            b.video.colors.state(io);
            b.video.x_scroll.state(io);
            b.sound.state(io);
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            b.watchdog.state(io);
            self.mixer.state(io);
            self.samples.state(io);
            if io.loading() {
                for (c, &v) in b.video.rgba.iter_mut().zip(b.video.colors.iter()) {
                    *c = irgb4444(v);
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

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.ram[..])
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        if self.board.video.vindicators {
            return super::treads::hints();
        }
        vec![
            ("Left stick, D-pad", "walk"),
            ("A", "shoot (stand and turn while held)"),
            ("B", "magic"),
            ("Select", "coin"),
            ("Start, B", "join the game"),
        ]
    }
}

/// Makes the board for a loaded set.
///
/// # Errors
/// When a region is missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    _config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Gauntlet::new(roms)?))
}
