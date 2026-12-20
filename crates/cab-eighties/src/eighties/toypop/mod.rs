//! Namco's Libble Rabble and Toypop.
//!
//! Port of MAME 0.289's `src/mame/namco/toypop.cpp` by Angelo Salese (BSD-3-Clause). A 6809 runs
//! the game, a 68000 draws the background a dot at a time, and a second 6809 plays the 15XX. The
//! 56XX and 58XX chips have the controls: two sticks for Libble Rabble.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_namco_wsg::NamcoWsg;
use forge_state::{StateIo, Stateful};
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Layout, Picture, Sheet, Tile, resistors4, rgb};
use super::common::namco_io::{Kind, NamcoIo};
use super::common::roms::fixed;
use super::common::{Board, Bus6809, Frame, Grid, Side6809, create, region};
use crate::ControlHint;
use crate::m68k::Irqs;
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory = DriverFactory {
    driver_id: "toypop",
    family_name: "Namco Libble Rabble / Toypop",
    create: create::<Toypop>,
};

/// The clock of the 68000 and of the dots; the 6809s have a quarter of it.
const CLOCK: u64 = 6_144_000;
const LINES: u64 = 264;
/// The vertical blank's lines, the frame's first.
const BLANK: u64 = 40;
/// How many turns the processors take in a line: they talk through RAM.
const TURNS: u64 = 4;
const VIEW: Clip = Clip::new(0, 288, 0, 224);
/// What one step of the 15XX's output is of a 16-bit sample.
const WSG_STEP: i32 = 32;

/// What the three processors share.
struct Shared {
    /// Between the first 6809 and the 68000.
    link: Box<[u8; 0x800]>,
    /// The 15XX's registers, and RAM between the two 6809s.
    sound: Box<[u8; 0x400]>,
    wsg: NamcoWsg,
}

impl Shared {
    fn sound_write(&mut self, a: u16, value: u8) {
        self.sound[usize::from(a & 0x3FF)] = value;
        if a & 0x3FF < 0x40 {
            self.wsg.write_reg(usize::from(a & 0x3F), value);
        }
    }
}

struct Main {
    rom: Box<[u8; 0x8000]>,
    /// The characters, their colours, and the sprites.
    ram: Box<[u8; 0x2000]>,
    shared: Shared,
    io: [NamcoIo; 3],
    /// Toypop has the sound RAM, the input chips and the interrupt's gate at other addresses.
    toypop: bool,
    irq_open: bool,
    irq: bool,
    bank: u16,
    hold_sub: bool,
    hold_sound: bool,
    /// One of the two reset lines has changed.
    held_changed: bool,
}

impl Main {
    /// Whether an address is the sound RAM's, or else an input chip's.
    fn io_at(&self, a: u16) -> Option<bool> {
        match (a & 0xFC00, self.toypop) {
            (0x6000, false) | (0x6800, true) => Some(true),
            (0x6800, false) | (0x6000, true) if a & 0x3FF < 0x30 => Some(false),
            _ => None,
        }
    }
}

impl forge_m6809::Bus for Main {
    #[inline(always)]
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x8000.. => {
                if addr == 0xFFF8 {
                    self.irq = false;
                }
                self.rom[a & 0x7FFF]
            }
            0..=0x1FFF => self.ram[a],
            0x2800..=0x2FFF => self.shared.link[a & 0x7FF],
            0x6000..=0x6FFF => match self.io_at(addr) {
                Some(true) => self.shared.sound[a & 0x3FF],
                Some(false) => self.io[a >> 4 & 3].read(addr),
                None => 0,
            },
            0x7000 if self.toypop => {
                self.irq_open = true;
                0
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0..=0x1FFF => self.ram[a] = val,
            0x2800..=0x2FFF => self.shared.link[a & 0x7FF] = val,
            0x6000..=0x6FFF => match self.io_at(addr) {
                Some(true) => self.shared.sound_write(addr, val),
                Some(false) => self.io[a >> 4 & 3].write(addr, val),
                None => {}
            },
            0x7000..=0x7FFF if !self.toypop => self.irq_open = addr & 0x800 == 0,
            0x7000 => self.irq_open = false,
            0x8000..=0x8FFF => {
                self.held_changed |= self.hold_sub != (addr & 0x800 != 0);
                self.hold_sub = addr & 0x800 != 0;
            }
            0x9000..=0x9FFF => {
                self.held_changed |= self.hold_sound != (addr & 0x800 != 0);
                self.hold_sound = addr & 0x800 != 0;
            }
            0xA000..=0xA001 => self.bank = addr & 1,
            _ => {}
        }
    }

    fn read_is_pure(&self, addr: u16) -> bool {
        matches!(addr, 0..=0x1FFF | 0x2800..=0x2FFF | 0x6000..=0x6FFF | 0x8000..=0xFFF0)
    }
}

impl Bus6809 for Main {
    #[inline(always)]
    fn irq(&self) -> bool {
        self.irq
    }

    #[inline(always)]
    fn pauses(&self) -> bool {
        self.held_changed
    }
}

struct SoundBus<'a> {
    rom: &'a [u8; 0x2000],
    shared: &'a mut Shared,
    irq: &'a mut bool,
}

impl forge_m6809::Bus for SoundBus<'_> {
    #[inline(always)]
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0xE000.. => {
                if addr == 0xFFF8 {
                    *self.irq = false;
                }
                self.rom[usize::from(addr & 0x1FFF)]
            }
            0..=0x3FF => self.shared.sound[usize::from(addr)],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, addr: u16, val: u8) {
        if addr < 0x400 {
            self.shared.sound_write(addr, val);
        }
    }

    fn read_is_pure(&self, addr: u16) -> bool {
        matches!(addr, 0..=0x3FF | 0xE000..=0xFFF0)
    }
}

impl Bus6809 for SoundBus<'_> {
    #[inline(always)]
    fn irq(&self) -> bool {
        *self.irq
    }
}

/// The 68000's own.
struct Sub {
    rom: Box<[u8; 0x8000]>,
    ram: Vec<u8>,
    /// `$190000..$1E0000`: two dots a word. The picture starts 256 words in.
    dots: Vec<u8>,
    irqs: Irqs,
    irq_open: bool,
}

struct SubBus<'a> {
    own: &'a mut Sub,
    link: &'a mut [u8; 0x800],
}

impl SubBus<'_> {
    /// The memory behind an address, for whole words.
    #[inline(always)]
    fn plain(&mut self, a: u32) -> Option<&mut [u8; 2]> {
        let (mem, at) = match a >> 16 {
            0x08..=0x0B => (&mut self.own.ram, a - 0x8_0000),
            0x19..=0x1D => (&mut self.own.dots, a - 0x19_0000),
            _ => return None,
        };
        let at = at as usize & !1;
        mem.get_mut(at..at + 2)?.try_into().ok()
    }
}

impl forge_m68000::Bus for SubBus<'_> {
    fn read_byte(&mut self, a: u32, at: u64) -> u8 {
        if a >> 15 == 0x18_0000 >> 15 {
            // A dot a nibble: two of the background's dots.
            let i = (a as usize & 0x7FFF) * 2;
            return self.own.dots[i] << 4 | self.own.dots[i + 1] & 15;
        }
        let w = self.read_word(a & !1, at);
        if a & 1 == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    #[inline(always)]
    fn read_word(&mut self, a: u32, _at: u64) -> u16 {
        if a < 0x8000 {
            let i = a as usize & 0x7FFE;
            return u16::from_be_bytes([self.own.rom[i], self.own.rom[i + 1]]);
        }
        if let Some(w) = self.plain(a) {
            return u16::from_be_bytes(*w);
        }
        match a >> 15 {
            0x20 => 0xFF00 | u16::from(self.link[a as usize >> 1 & 0x7FF]),
            0x30 => {
                let two = [0, 1].map(|i| self.read_byte(a + i, 0));
                u16::from_be_bytes(two)
            }
            _ => 0,
        }
    }

    fn write_byte(&mut self, a: u32, val: u8, _at: u64) {
        if let Some(w) = self.plain(a) {
            w[a as usize & 1] = val;
            return;
        }
        match a >> 15 {
            0x20 if a & 1 != 0 => self.link[a as usize >> 1 & 0x7FF] = val,
            0x30 => {
                let i = (a as usize & 0x7FFF) * 2;
                self.own.dots[i] = val >> 4;
                self.own.dots[i + 1] = val & 15;
            }
            0x60..=0x7F => self.own.irq_open = a & 0x8_0000 == 0,
            _ => {}
        }
    }

    #[inline(always)]
    fn write_word(&mut self, a: u32, val: u16, at: u64) {
        if let Some(w) = self.plain(a) {
            *w = val.to_be_bytes();
            return;
        }
        let [high, low] = val.to_be_bytes();
        self.write_byte(a, high, at);
        self.write_byte(a | 1, low, at);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.own.irqs.ipl(at)
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.own.irqs.ipl(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.own.irqs.next(at)
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.own.irqs.clear(level);
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }

    fn read_is_pure(&self, a: u32) -> bool {
        a < 0x8000 || matches!(a >> 15, 0x10..=0x17 | 0x20)
    }
}

/// The board.
pub struct Toypop {
    cpu: Side6809,
    main: Main,
    sub_cpu: forge_m68000::Cpu,
    sub: Sub,
    sub_held: bool,
    sound_cpu: Side6809,
    sound_rom: Box<[u8; 0x2000]>,
    sound_irq: bool,
    sound_frames: u64,
    flipped: bool,
    chars: Sheet,
    sprites: Sheet,
    /// The colour of each pen: 128 characters' fours, 64 sprites' fours, then two backgrounds.
    colours: Vec<[u8; 4]>,
    /// The transparent dots of each sprite colour.
    clear: [u32; 64],
    picture: Picture,
    out: Stream,
}

impl Toypop {
    fn run_sub(&mut self, until: u64) {
        if self.sub_held {
            self.sub_cpu.set_cycles(until.max(self.sub_cpu.cycles()));
            return;
        }
        let mut bus = SubBus { own: &mut self.sub, link: &mut self.main.shared.link };
        crate::trace::run_m68k_as("sub", &mut self.sub_cpu, &mut bus, until, |_| true);
    }

    fn run_sound(&mut self, until: u64) {
        let mut bus = SoundBus {
            rom: &self.sound_rom,
            shared: &mut self.main.shared,
            irq: &mut self.sound_irq,
        };
        self.sound_cpu.run("soundcpu", &mut bus, until);
    }

    /// The main processor has changed a reset line: the others catch up to it first.
    fn change_holds(&mut self) {
        let now = self.cpu.now();
        self.run_sub(now * 4);
        self.run_sound(now);
        if self.sub_held && !self.main.hold_sub {
            let mut bus = SubBus { own: &mut self.sub, link: &mut self.main.shared.link };
            crate::m68k::reset(&mut self.sub_cpu, &mut bus);
        }
        self.sub_held = self.main.hold_sub;
        let mut bus = SoundBus {
            rom: &self.sound_rom,
            shared: &mut self.main.shared,
            irq: &mut self.sound_irq,
        };
        self.sound_cpu.hold(self.main.hold_sound, &mut bus);
    }

    fn run_inputs(&mut self, p: &[u16]) {
        let p: [u8; 9] = std::array::from_fn(|i| p[i] as u8);
        let [coins, left1, left2, right1, right2, buttons, service, dip1, dip2] = p;
        let [one, two, three] = &mut self.main.io;
        one.run(|_| [coins, right1, right2, buttons]);
        // Its output pin also turns the picture round.
        if let Some(out) = two.run(|_| [dip1 >> 4, dip2, dip2 >> 4, dip1]) {
            self.flipped = out & 1 != 0;
        }
        three.run(|_| [0, left1, left2, service]);
    }

    fn draw_sprites(&mut self) {
        let ram = &self.main.ram;
        for i in (0xF80..0x1000).step_by(2) {
            let [place, size] = [i + 0x800, i + 0x1000];
            if ram[size + 1] & 2 != 0 {
                continue;
            }
            let flags = ram[size];
            let (fx, fy) = (flags & 1 != 0, flags & 2 != 0);
            let (wide, high) = (usize::from(flags >> 2 & 1), usize::from(flags >> 3 & 1));
            let code = usize::from(ram[i]) & !wide & !(high << 1);
            let colour = usize::from(ram[i + 1] & 63);
            let x = i32::from(ram[place + 1]) + (i32::from(ram[size + 1]) << 8) - 71;
            let y = 217 - i32::from(ram[place]) - if high != 0 { 16 } else { 0 };
            for row in 0..=high {
                for col in 0..=wide {
                    // The game gives the places for the turned picture, and the mirrors for this one.
                    let turned = self.flipped;
                    let part = (row ^ (high * usize::from(fy ^ turned))) * 2
                        + (col ^ (wide * usize::from(fx ^ turned)));
                    let t = Tile {
                        code: code + part,
                        pen: 0x200 + colour as u16 * 4,
                        clear: self.clear[colour],
                        fx,
                        fy,
                        mark: 0,
                    };
                    let (x, y) = (x + col as i32 * 16, y + row as i32 * 16);
                    let (x, y) = if turned { (272 - x, 208 - y) } else { (x, y) };
                    self.picture.tile(VIEW, &self.sprites, t, x, y);
                }
            }
        }
    }
}

impl Board for Toypop {
    const PORTS: &'static [&'static str] = &[
        "COINS", "P1_LEFT", "P2_LEFT", "P1_RIGHT", "P2_RIGHT", "BUTTONS", "SERVICE", "DSW1", "DSW2",
    ];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let quarter = |i: usize, columns: [u32; 4]| columns[i >> 2] + (i as u32 & 3);
        let x8: [u32; 8] = std::array::from_fn(|i| quarter(i, [64, 0, 0, 0]));
        let x16: [u32; 16] = std::array::from_fn(|i| quarter(i, [0, 64, 128, 192]));
        let y: [u32; 16] = std::array::from_fn(|i| (i as u32 >> 3) * 256 + (i as u32 & 7) * 8);
        let chars = Layout { planes: &[0, 4], x: &x8, y: &y[..8], step: 128 };
        let sprites = Layout { planes: &[0, 4], x: &x16, y: &y, step: 512 };
        let proms = region(set, "proms")?;
        let pens: Vec<[u8; 4]> = (0..256)
            .map(|i| {
                rgb(resistors4(proms[i]), resistors4(proms[i + 256]), resistors4(proms[i + 512]))
            })
            .collect();
        let mut colours = Vec::with_capacity(1024);
        for bank in [0x70, 0xF0] {
            colours.extend(proms[0x300..0x400].iter().map(|p| pens[usize::from(p & 15 | bank)]));
        }
        let sprite = &proms[0x500..0x600];
        colours.extend(sprite.iter().map(|&p| pens[usize::from(p)]));
        colours.extend((0x60..0x70).chain(0xE0..0xF0).map(|i| pens[i]));
        colours.resize(1024, [0, 0, 0, 0xFF]);
        let clear = std::array::from_fn(|c| {
            (0..4).fold(0, |m, d| m | u32::from(sprite[c * 4 + d] == 0xFF) << d)
        });
        let mut main = Main {
            rom: fixed(region(set, "maincpu")?),
            ram: Box::new([0; 0x2000]),
            shared: Shared {
                link: Box::new([0; 0x800]),
                sound: Box::new([0; 0x400]),
                wsg: NamcoWsg::new_15xx(region(set, "namco")?),
            },
            io: [Kind::Io58, Kind::Io56, Kind::Io56].map(NamcoIo::new),
            toypop: set.desc.canonical_parent() == "toypop",
            irq_open: false,
            irq: false,
            bank: 0,
            hold_sub: true,
            hold_sound: true,
            held_changed: true,
        };
        let mut cpu = Side6809::default();
        cpu.restart(&mut main);
        Ok(Self {
            cpu,
            main,
            sub_cpu: forge_m68000::Cpu::new(),
            sub: Sub {
                rom: fixed(region(set, "sub")?),
                ram: vec![0; 0x4_0000],
                dots: vec![0; 0x5_0000],
                irqs: Irqs::default(),
                irq_open: false,
            },
            sub_held: true,
            sound_cpu: Side6809::default(),
            sound_rom: fixed(region(set, "soundcpu")?),
            sound_irq: false,
            sound_frames: 0,
            flipped: false,
            chars: Sheet::decode(region(set, "tiles")?, 512, &chars),
            sprites: Sheet::decode(region(set, "sprites")?, 256, &sprites),
            colours,
            clear,
            picture: Picture::new(288, 224),
            out: Stream::new(24_000, DEFAULT_SAMPLE_RATE),
        })
    }

    fn grid(&self) -> Grid {
        Grid::raw(CLOCK, 384 * LINES)
    }

    fn summary(&self) -> &'static str {
        "Namco Libble Rabble (2x MC6809E at 1.536 MHz, M68000 at 6.144 MHz, 15XX, 56XX, 58XX)"
    }

    fn reset(&mut self) {
        self.cpu.restart(&mut self.main);
        let m = &mut self.main;
        (m.irq_open, m.irq, m.hold_sub, m.hold_sound) = (false, false, true, true);
        m.held_changed = true;
        self.sub.irq_open = false;
        self.sub.irqs = Irqs::default();
        self.sound_irq = false;
    }

    fn frame(&mut self, io: &Frame<'_>) {
        let grid = self.grid();
        let start = grid.at(CLOCK, io.index, 0, 1);
        if io.vblank() {
            self.main.irq |= self.main.irq_open;
            if self.sub.irq_open {
                self.sub.irqs.raise_on(&mut self.sub_cpu, 6, start);
            }
        }
        for turn in 0..LINES * TURNS {
            if turn == BLANK * TURNS {
                self.run_inputs(io.ports);
            }
            let until = grid.at(CLOCK, io.index, turn + 1, LINES * TURNS);
            loop {
                self.cpu.run_at("maincpu", &mut self.main, until / 4, io.percent);
                if !std::mem::take(&mut self.main.held_changed) {
                    break;
                }
                self.change_holds();
            }
            self.run_sub(until);
            // The sound 6809's interrupt comes from a timer of 60 Hz of its own.
            if until / 4 >= (self.sound_frames + 1) * (CLOCK / 4 / 60) {
                self.sound_frames += 1;
                self.sound_irq = !self.main.hold_sound;
            }
            self.run_sound(until / 4);
            // 24 kHz: a sample every 256 clocks.
            let due = (until / 256 - grid.at(CLOCK, io.index, turn, LINES * TURNS) / 256) as usize;
            for _ in 0..due {
                let s = self.main.shared.wsg.tick_mono() * WSG_STEP;
                self.out.push([s.clamp(-32_768, 32_767) as i16]);
            }
        }
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        let bank = self.main.bank;
        let dots = self.sub.dots[0x200..].as_chunks::<288>().0;
        for (row, from) in self.picture.pens.as_chunks_mut::<288>().0.iter_mut().zip(dots) {
            for (pen, d) in row.iter_mut().zip(from) {
                *pen = 0x300 + bank * 16 + u16::from(d & 15);
            }
        }
        let ram = &self.main.ram;
        self.picture.map(VIEW, &self.chars, (36, 28), &[0], &[0], |col, row| {
            // 32 columns, with the two on each side kept above and below them.
            let (col, row) = ((col as i32 - 2) as usize & 63, row + 2);
            let i = if col & 32 != 0 { row + (col & 31) * 32 } else { col + row * 32 };
            Tile {
                code: usize::from(ram[i]),
                pen: bank * 256 + u16::from(ram[i + 0x400] & 63) * 4,
                clear: 1,
                ..Tile::default()
            }
        });
        self.draw_sprites();
        self.picture.show(VIEW, &self.colours, self.flipped, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        mixer.mix_stream(&mut self.out, 65_536);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.main.ram[..]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TPOP", 1, |io, _| {
            self.cpu.state(io);
            let m = &mut self.main;
            m.ram.state(io);
            m.shared.link.state(io);
            m.shared.sound.state(io);
            m.shared.wsg.state(io);
            for c in &mut m.io {
                c.state(io);
            }
            m.irq_open.state(io);
            m.irq.state(io);
            m.bank.state(io);
            m.hold_sub.state(io);
            m.hold_sound.state(io);
            self.sub_cpu.state(io);
            self.sub.ram.state(io);
            self.sub.dots.state(io);
            self.sub.irqs.held.state(io);
            self.sub.irqs.at.state(io);
            self.sub.irq_open.state(io);
            self.sub_held.state(io);
            self.sound_cpu.state(io);
            self.sound_irq.state(io);
            self.sound_frames.state(io);
            self.flipped.state(io);
            self.out.state(io);
        });
        if io.loading() {
            self.main.bank &= 1;
            self.sub.ram.resize(0x4_0000, 0);
            self.sub.dots.resize(0x5_0000, 0);
        }
    }

    fn hints(&self) -> Vec<ControlHint> {
        if self.main.toypop {
            return Vec::new();
        }
        vec![
            ("Left stick, D-pad", "move the left arrow"),
            ("Right stick, A/B/X/Y", "move the right arrow"),
        ]
    }
}
