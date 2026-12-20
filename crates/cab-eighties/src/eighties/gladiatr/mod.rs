//! Allumer's Gladiator and Ping-Pong King, sold by Taito.
//!
//! Port of MAME 0.289's `src/mame/taito/gladiatr.cpp`, `gladiatr.h` and `gladiatr_v.cpp` by Victor
//! Trucco, Steve Ellenoff, Phil Stroffolino, Tatsuyuki Satoh, Tomasz Slanina, Nicola Salmoria and
//! Vas Crabb (BSD-3-Clause). A Z80 runs the game, another plays a YM2203 and reads the controls, and
//! a 6809 feeds an MSM5205 with speech.

mod link;
mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_msm5205::Msm5205;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};
use link::{CYCLES, Four, Told};
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Layout, Picture, Sheet, Tile, steps};
use super::common::roms::fixed;
use super::common::sound::{Level, Opn};
use super::common::{
    Board, Bus6809, Frame, Grid, Lines, Map, On, Side, Side6809, convert, create, region,
};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory = DriverFactory {
    driver_id: "gladiatr",
    family_name: "Taito Gladiator",
    create: create::<Gladiator>,
};

const CLOCK: u64 = 6_000_000;
const SUB_CLOCK: u64 = 3_000_000;
const SPEECH_CLOCK: u64 = 750_000;
const VIEW: Clip = Clip { x0: 0, x1: 256, y0: 16, y1: 240 };

/// What the 6809 is connected to.
struct Speech {
    banks: [Box<[u8; 0xC000]>; 2],
    bank: usize,
    latch: u8,
    taken: bool,
    msm: Msm5205,
    level: Level,
    strobe: bool,
    at: u64,
}

impl forge_m6809::Bus for Speech {
    #[inline(always)]
    fn read(&mut self, address: u16) -> u8 {
        match address {
            0x4000.. => self.banks[self.bank][usize::from(address) - 0x4000],
            0x2000..=0x2FFF => {
                self.taken = true;
                self.latch
            }
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        if address >> 12 != 1 {
            return;
        }
        self.bank = usize::from(value >> 6 & 1);
        self.msm.write_data(value & 15);
        self.msm.set_reset(value & 0x20 != 0);
        let strobe = value & 0x10 != 0;
        if self.strobe && !strobe {
            self.msm.step_vck();
        }
        self.strobe = strobe;
        self.level.set(i32::from(self.msm.output()), self.at);
    }
}

impl Bus6809 for Speech {
    fn irq(&self) -> bool {
        false
    }

    fn clock(&mut self, at: u64) {
        self.at = at;
    }
}

#[expect(clippy::large_enum_variant, reason = "there is one")]
enum Link {
    Four(Four),
    Told(Told),
}

/// The second Z80 and what it reaches.
struct Sound {
    rom: Box<[u8; 0x8000]>,
    ram: Box<[u8; 0x400]>,
    ym: Opn,
    /// The YM2203's latched register, and whether its port A is an output.
    register: u8,
    port_out: bool,
    nmi_line: bool,
    interrupt: bool,
    /// When the next interrupt of its own timer comes.
    beat: u64,
    link: Link,
    speech_cpu: Side6809,
    speech: Speech,
}

impl Sound {
    fn speech_to(&mut self, at: u64) {
        self.speech_cpu.run("audiocpu", &mut self.speech, at / (SUB_CLOCK / SPEECH_CLOCK));
    }

    fn link_at(at: u64) -> u64 {
        convert(at, SUB_CLOCK, CYCLES)
    }
}

impl Bus for Sound {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0..=0x7FFF => self.rom[usize::from(address)],
            0x8000..=0x83FF => self.ram[usize::from(address & 0x3FF)],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if address >> 10 == 0x20 {
            self.ram[usize::from(address & 0x3FF)] = value;
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        let (port, high) = (port as u8, port & 1 != 0);
        if port < 2 {
            return self.ym.read(port, at / 2);
        }
        let t = Self::link_at(at);
        match (&mut self.link, port & 0xFE) {
            (Link::Four(l), 0x20) => l.read(1, high, t),
            (Link::Four(l), 0x60) => l.read(2, high, t),
            (Link::Four(l), 0x80) => l.read(3, high, t),
            (Link::Told(l), 0x20) => l.sound_read(high),
            (Link::Told(_), 0x80) => u8::from(high),
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let (port, high) = (port as u8, port & 1 != 0);
        let t = Self::link_at(at);
        match (&mut self.link, port) {
            (_, 0) => {
                self.register = value;
                self.ym.write(0, value, at / 2);
            }
            (link, 1) => {
                self.ym.write(1, value, at / 2);
                match (self.register, link) {
                    (7, _) => self.port_out = value & 0x40 != 0,
                    (14, Link::Four(l)) if self.port_out => l.hold_controls(value & 0x80 == 0, t),
                    _ => {}
                }
            }
            (_, 0xE0) => {
                self.speech_to(at);
                self.speech.latch = value;
                // The line goes up with the write and down with the read.
                if std::mem::take(&mut self.speech.taken) {
                    self.speech_cpu.cpu.set_nmi(false);
                }
                self.speech_cpu.cpu.set_nmi(true);
            }
            (Link::Four(l), 0x20 | 0x21) => l.write(1, high, value, t),
            (Link::Four(l), 0x60 | 0x61) => l.write(2, high, value, t),
            (Link::Four(l), 0x80 | 0x81) => l.write(3, high, value, t),
            (Link::Told(l), 0x21) if value == 0xF0 => l.taken(),
            (Link::Told(_), 0x40) => self.interrupt = false,
            _ => {}
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        if at >= self.beat {
            self.beat += SUB_CLOCK / 60;
            self.interrupt = true;
        }
        self.interrupt
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.interrupt { at } else { self.beat }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        if matches!(self.link, Link::Four(_)) {
            self.interrupt = false;
        }
        0xFF
    }

    fn nmi(&mut self, at: u64) -> bool {
        let line = self.ym.irq(at / 2);
        line && !std::mem::replace(&mut self.nmi_line, line)
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.ym.chip.irq() == self.nmi_line { self.ym.next() * 2 } else { at }
    }
}

struct Shared {
    /// The banks of program ROM at `$6000`.
    rom: Vec<u8>,
    bank: usize,
    banked: bool,
    /// The objects, `$C000..$CC00`.
    objects: Box<[u8; 0xC00]>,
    palette: Box<[u8; 0x800]>,
    /// The tiles' numbers and colours and the characters, `$D800..$F000`.
    maps: Box<[u8; 0x1800]>,
    ram: Box<[u8; 0x800]>,
    /// The picture's registers, and Ping-Pong King's scrolling columns.
    scroll: [u8; 4],
    columns: [u8; 16],
    attributes: u8,
    second_objects: bool,
    object_bank: bool,
    flipped: bool,
    sub: Side,
    sound: Sound,
    lines: Lines,
}

impl Shared {
    fn sub_to(&mut self, at: u64) {
        self.sub.run("sub", &mut self.sound, at / 2);
    }
}

impl Map for Shared {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x5FFF => self.rom[a],
            0x6000..=0xBFFF => self.rom[self.bank + a],
            0xC000..=0xCBFF => self.objects[a & 0xFFF],
            0xCC00..=0xCFFF => 0,
            0xD000..=0xD7FF => self.palette[a & 0x7FF],
            0xD800..=0xEFFF => self.maps[a - 0xD800],
            0xF000..=0xF7FF => self.ram[a & 0x7FF],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        match address {
            0xC000..=0xCBFF => self.objects[a & 0xFFF] = value,
            0xD000..=0xD7FF => self.palette[a & 0x7FF] = value,
            0xD800..=0xEFFF => self.maps[a - 0xD800] = value,
            0xF000..=0xF7FF => self.ram[a & 0x7FF] = value,
            0xCC00..=0xCFFF if self.banked => match a & 0x3FF {
                0x000 => self.scroll[0] = value,
                0x080 => self.attributes = value,
                0x100 => self.scroll[1] = value,
                0x200 => self.scroll[2] = value,
                0x300 => self.scroll[3] = value,
                _ => {}
            },
            0xCC00..=0xCFFF => match a >> 8 & 3 {
                0 => self.columns[a & 15] = value,
                2 => self.scroll[0] = value,
                3 => self.attributes = value,
                _ => {}
            },
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        let high = port & 1 != 0;
        match (port as u8, &self.sound.link) {
            (0x9E | 0x9F, _) => {
                self.sub_to(at);
                match &mut self.sound.link {
                    Link::Four(l) => l.read(0, high, convert(at, CLOCK, CYCLES)),
                    Link::Told(l) => l.main_read(high),
                }
            }
            (0xC0 | 0xC1, Link::Told(_)) => u8::from(high),
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) {
        let on = value & 1 != 0;
        match port as u8 {
            0 => self.second_objects = on,
            1 => self.object_bank = on,
            2 if self.banked => self.bank = if on { 0x1_0000 } else { 0xA000 },
            4 if self.banked => {
                self.sub_to(at);
                self.sound.interrupt = true;
            }
            7 => self.flipped = on,
            p @ (0x9E | 0x9F) => {
                self.sub_to(at);
                match &mut self.sound.link {
                    Link::Four(l) => l.write(0, p & 1 != 0, value, convert(at, CLOCK, CYCLES)),
                    Link::Told(l) => l.main_write(p & 1 != 0, value),
                }
            }
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

/// The board.
pub struct Gladiator {
    cpu: Cpu,
    shared: Shared,
    now: u64,
    chars: Sheet,
    tiles: Sheet,
    sprites: Sheet,
    colours: Vec<[u8; 4]>,
    picture: Picture,
}

/// Gives each of the first `count` 8 KiB of `rom` a copy after it with its high nibbles, which hold
/// the third plane, moved down.
fn spread(rom: &mut [u8], count: usize) {
    for n in (0..count).rev() {
        let part = rom[n * 0x2000..][..0x2000].to_vec();
        for (i, v) in part.into_iter().enumerate() {
            rom[(2 * n + 1) * 0x2000 + i] = v >> 4;
            rom[2 * n * 0x2000 + i] = v;
        }
    }
}

impl Board for Gladiator {
    const PORTS: &'static [&'static str] =
        &["IN0", "IN1", "IN2", "COINS", "DSW1", "DSW2", "DSW3", "P1", "P2", "SYSTEM"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let gladiator = set.desc.shortname != "ppking";
        let mut rom = region(set, "maincpu")?.to_vec();
        let mut sub: Box<[u8; 0x8000]> = fixed(region(set, "sub")?);
        let mut tiles = region(set, "bg_tiles")?.to_vec();
        let mut sprites = region(set, "sprites")?.to_vec();
        let speech;
        let link = if gladiator {
            rom = roms::GLADIATR_MAINCPU.place(&rom);
            speech = roms::GLADIATR_AUDIOCPU.place(region(set, "audiocpu")?)[0x1_0000..].to_vec();
            spread(&mut tiles, 4);
            swap(&mut tiles, 0x1_4000, 0x1_8000, 0x4000);
            spread(&mut sprites, 6);
            swap(&mut sprites, 0x1_A000, 0x1_C000, 0x2000);
            swap(&mut sprites, 0x2_2000, 0x2_8000, 0x2000);
            swap(&mut sprites, 0x2_6000, 0x2_C000, 0x2000);
            swap(&mut sprites, 0x2_4000, 0x2_8000, 0x4000);
            Link::Four(Four::new([
                region(set, "ucpu")?,
                region(set, "csnd")?,
                region(set, "cctl")?,
                region(set, "ccpu")?,
            ]))
        } else {
            speech = roms::PPKING_AUDIOCPU.place(region(set, "audiocpu")?)[0x4000..].to_vec();
            spread(&mut tiles, 1);
            spread(&mut sprites, 2);
            // The waits for the link's chips, whose programs are not known.
            for at in [0x1B9, 0x839, 0x845] {
                sub[at..at + 3].fill(0);
            }
            Link::Told(Told::new([0; 6]))
        };
        let part = |from: usize| fixed(speech.get(from..).unwrap_or(&[]));
        let planes = |rom: &[u8]| {
            let half = rom.len() as u32 * 4;
            [4, half, half + 4]
        };
        let (tile_planes, sprite_planes) = (planes(&tiles), planes(&sprites));
        let x: [u32; 16] = std::array::from_fn(|i| (i as u32 >> 2) * 64 + (i as u32 & 3));
        let y: [u32; 16] = std::array::from_fn(|i| (i as u32 >> 3) * 256 + (i as u32 & 7) * 8);
        let tile = Layout { planes: &tile_planes, x: &x[..8], y: &y[..8], step: 128 };
        let sprite = Layout { planes: &sprite_planes, x: &x, y: &y, step: 512 };
        let text = Layout { planes: &[0], x: &steps::<8>(0, 1), y: &steps::<8>(0, 8), step: 64 };
        Ok(Self {
            cpu: crate::z80::power_on(),
            shared: Shared {
                rom: {
                    rom.resize(rom.len().max(0x1_C000), 0);
                    rom
                },
                bank: if gladiator { 0xA000 } else { 0 },
                banked: gladiator,
                objects: Box::new([0; 0xC00]),
                palette: Box::new([0; 0x800]),
                maps: Box::new([0; 0x1800]),
                ram: Box::new([0; 0x800]),
                scroll: [0; 4],
                columns: [0; 16],
                attributes: 0,
                second_objects: false,
                object_bank: false,
                flipped: false,
                sub: Side::default(),
                sound: Sound {
                    rom: sub,
                    ram: Box::new([0; 0x400]),
                    ym: Opn::new(1_500_000),
                    register: 0,
                    port_out: false,
                    nmi_line: false,
                    interrupt: false,
                    beat: if gladiator { u64::MAX } else { SUB_CLOCK / 60 },
                    link,
                    speech_cpu: Side6809::default(),
                    speech: Speech {
                        banks: [part(0), part(0xC000)],
                        bank: 0,
                        latch: 0,
                        taken: false,
                        msm: Msm5205::new(),
                        level: Level::new(SPEECH_CLOCK, 16),
                        strobe: false,
                        at: 0,
                    },
                },
                lines: Lines::default(),
            },
            now: 0,
            chars: Sheet::decode(region(set, "tx_tiles")?, 1024, &text),
            tiles: Sheet::decode(&tiles, tiles.len() / 32, &tile),
            sprites: Sheet::decode(&sprites, sprites.len() / 128, &sprite),
            colours: vec![[0, 0, 0, 0xFF]; 1024],
            picture: Picture::new(256, 256),
        })
    }

    fn grid(&self) -> Grid {
        if self.shared.banked { Grid::hz(60) } else { Grid::raw(CLOCK, 384 * 264) }
    }

    fn summary(&self) -> &'static str {
        if self.shared.banked {
            "Taito Gladiator (Z80 at 6 MHz, Z80 at 3 MHz, 6809, 3x 8741, 8742, YM2203, MSM5205)"
        } else {
            "Taito Ping-Pong King (Z80 at 6 MHz, Z80 at 3 MHz, 6809, YM2203, MSM5205)"
        }
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.shared.lines = Lines::default();
        for port in 0..8 {
            if port != 4 {
                self.shared.output(port, 0, self.now);
            }
        }
        let s = &mut self.shared;
        s.sub.cpu.reset();
        s.sound.ym.chip.reset();
        s.sound.interrupt = false;
        s.sound.speech.bank = 0;
        s.sound.speech_cpu.restart(&mut s.sound.speech);
        if let Link::Told(l) = &mut s.sound.link {
            *l = Told::new(l.ports);
        }
    }

    fn frame(&mut self, io: &Frame<'_>) {
        let p: [u8; 10] = std::array::from_fn(|i| io.ports[i] as u8);
        let s = &mut self.shared.sound;
        s.ym.chip.set_port_b(p[6]);
        match &mut s.link {
            Link::Four(l) => l.set_ports([p[0], p[1], p[2], p[3], p[4], p[5]]),
            Link::Told(l) => l.ports = [p[7], p[8], p[9], p[4], p[5], p[6]],
        }
        if io.index == 0 {
            s.speech_cpu.restart(&mut s.speech);
            if let Link::Told(l) = &mut s.link {
                *l = Told::new(l.ports);
            }
        }
        self.shared.lines.once |= io.vblank();
        self.now = self.grid().at(CLOCK, io.index, 1, 1);
        io.run(&mut self.cpu, &mut On(&mut self.shared), self.now);
        self.shared.sub_to(self.now);
        let s = &mut self.shared.sound;
        s.speech_to(self.now / 2);
        if let Link::Four(l) = &mut s.link {
            l.run(convert(self.now, CLOCK, CYCLES));
        }
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        let s = &self.shared;
        let (low, high) = s.palette.split_at(0x400);
        for ((c, &low), &high) in self.colours.iter_mut().zip(low).zip(high) {
            let five = |v: u8, bit: u8| (v & 15) << 1 | high >> bit & 1;
            *c = super::common::gfx::rgb555(five(low, 4), five(low >> 4, 5), five(high, 6));
        }
        let (tiles, rest) = s.maps.split_at(0x800);
        let (tints, text) = rest.split_at(0x800);
        let bank = if s.banked { usize::from(s.attributes >> 4 & 1) << 11 } else { 0 };
        let back = |i: usize| Tile {
            code: usize::from(tiles[i]) | usize::from(tints[i] & 7) << 8 | bank,
            pen: u16::from(tints[i] >> 3 ^ 0x1F) * 8,
            ..Tile::default()
        };
        let text_bank = usize::from(s.attributes & 3) << 8;
        if !s.banked {
            let scroll = s.columns.map(|v| 0x100 - i32::from(v));
            self.picture.map(VIEW, &self.tiles, (32, 64), &[0], &scroll, |c, r| back(r * 32 + c));
        } else if s.attributes & 0x20 == 0 {
            return rgba.as_chunks_mut::<4>().0.fill([0, 0, 0, 0xFF]);
        } else {
            let x = i32::from(s.scroll[3]) + (i32::from(s.attributes & 4) << 6) + 0x30;
            let y = i32::from(s.scroll[2]);
            self.picture.map(VIEW, &self.tiles, (64, 32), &[x], &[y], |c, r| back(r * 64 + c));
        }
        let first = usize::from(s.second_objects) << 7;
        let far = if !s.banked {
            1
        } else if s.object_bank {
            4
        } else {
            2
        };
        for i in (first..first + 0x80).step_by(2) {
            let o = &s.objects;
            let flags = o[i + 0x800];
            let big = usize::from(flags >> 4 & 1);
            let bank = usize::from(flags & 1) + if flags & 2 != 0 { far } else { 0 };
            let x = i32::from(o[i + 0x401]) + 256 * i32::from(o[i + 0x801] & 1) - 0x38;
            let y = 240 - i32::from(o[i + 0x400]) - 16 * big as i32;
            let (fx, fy) = (flags & 4 != 0, flags & 8 != 0);
            for part in 0..=big * 3 {
                let (col, row) = (part & 1, part >> 1);
                let t = Tile {
                    code: usize::from(o[i])
                        + bank * 256
                        + ((row ^ (big * usize::from(fy))) * 2 | (col ^ (big * usize::from(fx)))),
                    pen: 0x100 + u16::from(o[i + 1] & 0x1F) * 8,
                    clear: 1,
                    fx,
                    fy,
                    mark: 0,
                };
                let (x, y) = (x + col as i32 * 16, y + row as i32 * 16);
                self.picture.tile(VIEW, &self.sprites, t, x, y);
                self.picture.tile(VIEW, &self.sprites, t, x, y + 256);
            }
        }
        if s.banked {
            let x = i32::from(s.scroll[1]) + (i32::from(s.attributes & 8) << 5) + 0x30;
            let y = i32::from(s.scroll[0]);
            self.picture.map(VIEW, &self.chars, (64, 32), &[x], &[y], |c, r| Tile {
                code: usize::from(text[r * 64 + c]) | text_bank,
                pen: 0x200,
                clear: 1,
                ..Tile::default()
            });
        } else {
            // The text chooses the upper half of the palette for what is under it.
            let scroll = usize::from(s.scroll[0]) + usize::from(s.scroll[0] & 0x80) * 2;
            for y in 16..240 {
                let from = (y + scroll) & 0x1FF;
                for x in 0..256 {
                    let code = usize::from(text[from / 8 * 32 + x / 8]) | text_bank;
                    if self.chars.tile(code)[(from & 7) * 8 + (x & 7)] != 0 {
                        self.picture.pens[y * 256 + x] += 0x200;
                    }
                }
            }
        }
        self.picture.show(VIEW, &self.colours, s.flipped, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        let s = &mut self.shared.sound;
        s.ym.run_to(self.now / 4);
        s.ym.mix(mixer, 0.5, 0.6);
        s.speech.level.run_to(self.now / 8);
        s.speech.level.mix(mixer, 0.3);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.shared.ram[..]
    }

    fn saved(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.ram[..])
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GLAD", 1, |io, _| {
            self.cpu.state(io);
            self.now.state(io);
            let s = &mut self.shared;
            s.objects.state(io);
            s.palette.state(io);
            s.maps.state(io);
            s.ram.state(io);
            s.scroll.state(io);
            s.columns.state(io);
            s.attributes.state(io);
            let mut upper = s.bank == 0x1_0000;
            upper.state(io);
            if s.banked {
                s.bank = if upper { 0x1_0000 } else { 0xA000 };
            }
            s.second_objects.state(io);
            s.object_bank.state(io);
            s.flipped.state(io);
            s.sub.state(io);
            s.lines.state(io);
            let s = &mut s.sound;
            s.ram.state(io);
            s.ym.state(io);
            s.register.state(io);
            s.port_out.state(io);
            s.nmi_line.state(io);
            s.interrupt.state(io);
            s.beat.state(io);
            match &mut s.link {
                Link::Four(l) => l.state(io),
                Link::Told(l) => l.state(io),
            }
            s.speech_cpu.state(io);
            let s = &mut s.speech;
            let mut bank = s.bank as u8;
            bank.state(io);
            s.bank = usize::from(bank & 1);
            s.latch.state(io);
            s.taken.state(io);
            s.msm.state(io);
            s.level.state(io);
            s.strobe.state(io);
        });
    }
}

/// Swaps `len` bytes at `a` with those at `b`, after them.
fn swap(rom: &mut [u8], a: usize, b: usize, len: usize) {
    let (low, high) = rom.split_at_mut(b);
    low[a..a + len].swap_with_slice(&mut high[..len]);
}
