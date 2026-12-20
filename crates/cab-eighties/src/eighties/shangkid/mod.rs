//! Taiyo System's Chinese Hero and Shanghai Kid.
//!
//! Port of MAME 0.289's `src/mame/misc/shangkid.cpp`, `shangkid.h` and `shangkid_v.cpp` by Phil
//! Stroffolino (BSD-3-Clause). Two Z80s share all their RAM, the second with an AY-3-8910, whose
//! ports hand samples to a third Z80 with a DAC. The picture is a layer of tiles, some of them in
//! front of the objects, which come in eight sizes each way.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::Cpu;
pub use roms::ROM_SETS;

use super::common::gfx::{ALL, Clip, Picture, Sheet, Tile, packed_sheet, rgb444_proms};
use super::common::roms::fixed;
use super::common::sound::{Level, Psg};
use super::common::{Board, Frame, Grid, Lines, Map, On, Side, create, region};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory = DriverFactory {
    driver_id: "shangkid",
    family_name: "Taiyo Shanghai Kid",
    create: create::<Taiyo>,
};

/// The three Z80s' clock.
const CLOCK: u64 = 3_072_000;
const VIEW: Clip = Clip { x0: 16, x1: 304, y0: 0, y1: 224 };
/// The turns of the two main Z80s in a frame.
const TURNS: u64 = 256;

struct Sound {
    rom: Box<[u8; 0x2_0000]>,
    ram: Box<[u8; 0x800]>,
    bank: usize,
    latch: u8,
    dac: Level,
    lines: Lines,
}

impl Map for Sound {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0..=0xDFFF => self.rom[self.bank + usize::from(address)],
            0xE000..=0xEFFF => self.ram[usize::from(address & 0x7FF)],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if address >> 12 == 0xE {
            self.ram[usize::from(address & 0x7FF)] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if port as u8 == 0 { self.latch } else { 0 }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) {
        if port as u8 == 0 {
            self.dac.set((i32::from(value) - 128) * 256, at);
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

struct Shared {
    kid: bool,
    map: Box<[u8; 0x1000]>,
    /// The objects are in its last 512 bytes.
    ram: Box<[u8; 0x2000]>,
    scroll: [u8; 3],
    /// `$B000..$B008`, a bit each: resets, the gates of the interrupts and the bank of ROM.
    latch: u8,
    ports: [u8; 4],
    /// The NMIs' levels.
    nmi: [bool; 2],
    /// When the second Z80 was let out of reset.
    second_at: u64,
    psg: Psg,
    /// Which of the PSG's ports are outputs, as bits 6 and 7.
    port_out: u8,
    port: [u8; 2],
    sound_cpu: Side,
    sound: Sound,
}

impl Shared {
    fn sound_to(&mut self, at: u64) {
        self.sound_cpu.run("audiocpu", &mut On(&mut self.sound), at);
    }

    /// A port of the PSG has a new value: A calls the third Z80, and B has the sample's number.
    fn port_changed(&mut self, port: usize) {
        let on = self.port_out >> (6 + port) & 1 != 0;
        let v = if on { self.port[port] } else { 0xFF };
        if port == 1 {
            self.sound.latch = v;
            return;
        }
        self.sound.lines.once |= v & 1 != 0;
        if self.kid {
            self.sound.bank = if v & 0xFE != 0 { 0 } else { 0x1_0000 };
        }
    }

    fn psg_write(&mut self, value: u8, at: u64) {
        self.sound_to(at);
        self.psg.write(value, at / 2);
        match self.psg.latched() {
            7 => {
                let changed = self.port_out ^ value;
                self.port_out = value;
                for port in 0..2 {
                    if changed >> (6 + port) & 1 != 0 {
                        self.port_changed(port);
                    }
                }
            }
            r @ (14 | 15) => {
                let port = usize::from(r - 14);
                self.port[port] = value;
                if self.port_out >> (6 + port) & 1 != 0 {
                    self.port_changed(port);
                }
            }
            _ => {}
        }
    }

    fn psg_reset(&mut self, at: u64) {
        self.psg.reset(at / 2);
        self.port_out = 0;
        self.port = [0; 2];
        self.port_changed(0);
        self.port_changed(1);
    }

    fn set_latch(&mut self, bit: u16, on: bool, at: u64) {
        let mask = 1 << bit;
        if (self.latch & mask != 0) == on {
            return;
        }
        self.latch ^= mask;
        match bit {
            0 if on => self.second_at = at,
            1 => {
                self.sound_to(at);
                self.sound_cpu.hold_at(!on, at);
                if !on {
                    self.psg_reset(at);
                }
            }
            // MAME's driver drops the first NMI by the gate of the interrupt.
            4 if self.latch & 4 == 0 => self.nmi[0] = false,
            5 if !on => self.nmi[1] = false,
            _ => {}
        }
    }

    fn read(&mut self, address: u16) -> u8 {
        let a = usize::from(address);
        match address {
            0xB800..=0xB803 => self.ports[a & 3],
            0xD000..=0xDFFF => self.map[a & 0xFFF],
            0xE000.. => self.ram[a & 0x1FFF],
            _ => 0,
        }
    }
}

/// One of the two main Z80s' view.
struct View<'a> {
    second: bool,
    rom: &'a [u8],
    shared: &'a mut Shared,
    lines: &'a mut [Lines; 2],
}

impl Map for View<'_> {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0x8000..=0x9FFF if self.shared.kid && !self.second => {
                self.rom[a + usize::from(self.shared.latch >> 7) * 0x8000]
            }
            0..=0x9FFF => self.rom[a],
            _ => self.shared.read(address),
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        let s = &mut *self.shared;
        match address {
            0xA000 | 0xA800 => {
                // One Z80 calls the other.
                let n = usize::from(address == 0xA800);
                if s.latch >> (4 + n) & 1 != 0 && !s.nmi[n] {
                    s.nmi[n] = true;
                    self.lines[n].nmi = true;
                }
            }
            0xB000..=0xB007 => {
                s.set_latch(address & 7, value & 1 != 0, at);
                for (n, l) in self.lines.iter_mut().enumerate() {
                    l.held &= s.latch >> (2 + n) & 1 != 0;
                }
            }
            0xC000..=0xC002 if !self.second => s.scroll[a & 3] = value,
            0xD000..=0xDFFF => s.map[a & 0xFFF] = value,
            0xE000.. => s.ram[a & 0x1FFF] = value,
            _ => {}
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) {
        match port as u8 {
            0 if self.second => self.shared.psg.address(value),
            1 if self.second => self.shared.psg_write(value, at),
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines[usize::from(self.second)]
    }
}

/// The board.
pub struct Taiyo {
    cpu: Cpu,
    second: Side,
    roms: [Vec<u8>; 2],
    lines: [Lines; 2],
    shared: Shared,
    now: u64,
    tiles: Sheet,
    sprites: Vec<Sheet>,
    /// For each colour of the tiles, whether they are in front.
    front: [bool; 64],
    colours: Vec<[u8; 4]>,
    picture: Picture,
}

impl Taiyo {
    fn layer(&mut self, front: bool) {
        let s = &self.shared;
        let x = i32::from(s.scroll[0]) - 40;
        let y = i32::from(s.scroll[2]) + 16;
        self.picture.map(VIEW, &self.tiles, (64, 32), &[x], &[y], |col, row| {
            let i = row * 64 + col;
            let flags = s.map[i + 0x800];
            let (colour, flip) = if s.kid {
                (flags >> 3 & 3 | (flags >> 5) << 3, flags & 4 != 0)
            } else {
                (flags >> 2 & 0x1F, flags & 0x80 != 0)
            };
            Tile {
                code: usize::from(s.map[i]) | usize::from(flags & 3) << 8,
                pen: u16::from(colour) * 4,
                clear: if self.front[usize::from(colour)] == front { 0 } else { ALL },
                fx: flip,
                ..Tile::default()
            }
        });
    }

    fn objects(&mut self) {
        for o in self.shared.ram[0x1E00..].as_chunks::<8>().0.iter().rev() {
            let [y, code, flags, height, low, high, colour, width] = *o;
            let (fx, fy) = (code & 0x40 != 0, code & 0x80 != 0);
            let (wide, tall) = (i32::from(flags >> 6 & 1), i32::from(flags >> 7));
            let mut x = ((i32::from(low) + i32::from(high) * 255) & 0x1FF) - 23;
            let mut y = 209 - i32::from(y);
            if wide == 0 && fx {
                x -= 16;
            }
            if tall == 0 && !fy {
                y += 16;
            }
            let bank = usize::from(flags & 0x3F);
            let tile = usize::from(code & 0x3F);
            let colour = u16::from(colour & 0x3F);
            let (sheet, tile, pen, clear) = if self.shared.kid {
                let bank = match bank >> 4 {
                    0 | 1 => bank & 15,
                    2 => bank & 3 | 0x10,
                    _ => bank & 3 | 0x14,
                };
                (0, tile + bank * 0x40, colour * 4, 1 << 3)
            } else {
                let sheet = match bank >> 2 {
                    9 => 1,
                    6 => 2,
                    15 => 3,
                    _ => 0,
                };
                if colour < 2 {
                    continue;
                }
                (sheet, tile + (bank & 1) * 0x40, (colour >> 1) * 8, 1 << 7)
            };
            let (w, h) = (i32::from(width & 7) * 2 + 2, i32::from(height & 7) * 2 + 2);
            x += (16 - w) * (wide + 1) / 2;
            y += (16 - h) * (tall + 1) / 2;
            let zoom = ((w as u32) << 12, (h as u32) << 12);
            for row in 0..=tall {
                for col in 0..=wide {
                    let t =
                        Tile { code: tile + (col * 8 + row) as usize, pen, clear, fx, fy, mark: 0 };
                    let sx = x + (col ^ i32::from(fx)) * w;
                    let sy = y + (row ^ i32::from(fy)) * h;
                    for sy in [sy, sy + 256] {
                        self.picture.zoomed(VIEW, &self.sprites[sheet], t, (sx, sy), zoom);
                    }
                }
            }
        }
    }
}

impl Board for Taiyo {
    const PORTS: &'static [&'static str] = &["DSW", "SYSTEM", "P2", "P1"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let kid = set.desc.shortname == "shangkid";
        let sprites = if kid {
            vec![packed_sheet(region(set, "sprites")?, &[0, 4], true, 0x600, 0xFF)]
        } else {
            let mut out = Vec::new();
            for name in ["sprites", "sprites_2"] {
                let rom = region(set, name)?;
                let (one, two) = (0x2000 * 8, 0x4000 * 8);
                out.push(packed_sheet(rom, &[two + 4, 0, 4], true, 0x80, 0xFF));
                out.push(packed_sheet(rom, &[two, one, one + 4], true, 0x80, 0xFF));
            }
            out
        };
        let proms = region(set, "proms")?;
        let held = || {
            let mut s = Side::default();
            s.hold(true);
            s
        };
        Ok(Self {
            cpu: crate::z80::power_on(),
            second: held(),
            roms: [region(set, "maincpu")?, region(set, "bbx")?].map(|r| {
                let mut r = r.to_vec();
                r.resize(0x1_2000, 0);
                r
            }),
            lines: [Lines::default(); 2],
            shared: Shared {
                kid,
                map: Box::new([0; 0x1000]),
                ram: Box::new([0; 0x2000]),
                scroll: [0; 3],
                latch: 0,
                ports: [0xFF; 4],
                nmi: [false; 2],
                second_at: 0,
                psg: Psg::ay(CLOCK / 2),
                port_out: 0,
                port: [0; 2],
                sound_cpu: held(),
                sound: Sound {
                    rom: fixed(region(set, "audiocpu")?),
                    ram: Box::new([0; 0x800]),
                    bank: 0,
                    latch: 0xFF,
                    dac: Level::new(CLOCK, 64),
                    lines: Lines { once: true, ..Lines::default() },
                },
            },
            now: 0,
            tiles: packed_sheet(region(set, "tiles")?, &[0, 4], false, 1024, 0xFF),
            sprites,
            front: std::array::from_fn(|c| proms.get(0x800 + c * 4) == Some(&2)),
            colours: rgb444_proms(proms, 256),
            picture: Picture::new(320, 224),
        })
    }

    fn grid(&self) -> Grid {
        Grid::hz(60)
    }

    fn summary(&self) -> &'static str {
        "Taiyo Shanghai Kid (3x Z80 at 3.072 MHz, AY-3-8910, DAC)"
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.lines = [Lines::default(); 2];
        let s = &mut self.shared;
        for bit in 0..8 {
            s.set_latch(bit, false, self.now);
        }
        s.nmi = [false; 2];
        self.second.hold(true);
    }

    fn frame(&mut self, io: &Frame<'_>) {
        self.shared.ports = std::array::from_fn(|i| io.ports[i] as u8);
        if io.vblank() {
            for (n, l) in self.lines.iter_mut().enumerate() {
                l.held |= self.shared.latch >> (2 + n) & 1 != 0;
            }
        }
        let [rom, second_rom] = &self.roms;
        for turn in 0..TURNS {
            self.now = self.grid().at(CLOCK, io.index, turn + 1, TURNS);
            let (shared, lines) = (&mut self.shared, &mut self.lines);
            let mut view = View { second: false, rom, shared, lines };
            io.run(&mut self.cpu, &mut On(&mut view), self.now);
            let held = self.shared.latch & 1 == 0;
            if held != self.second.held() {
                self.second.hold_at(held, self.shared.second_at);
            }
            let (shared, lines) = (&mut self.shared, &mut self.lines);
            let mut view = View { second: true, rom: second_rom, shared, lines };
            self.second.run("bbx", &mut On(&mut view), self.now);
        }
        self.shared.sound_to(self.now);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        self.picture.fill(0);
        self.layer(false);
        self.objects();
        self.layer(true);
        self.picture.show(VIEW, &self.colours, false, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        let s = &mut self.shared;
        s.psg.run_to(self.now / 2);
        s.psg.mix(mixer, 0.1);
        s.sound.dac.run_to(self.now);
        s.sound.dac.mix(mixer, 0.25);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.shared.ram[..]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SHKD", 1, |io, _| {
            self.cpu.state(io);
            self.second.state(io);
            for l in &mut self.lines {
                l.state(io);
            }
            self.now.state(io);
            let s = &mut self.shared;
            s.map.state(io);
            s.ram.state(io);
            s.scroll.state(io);
            s.latch.state(io);
            s.nmi.state(io);
            s.second_at.state(io);
            s.psg.state(io);
            s.port_out.state(io);
            s.port.state(io);
            s.sound_cpu.state(io);
            let s = &mut s.sound;
            s.ram.state(io);
            let mut upper = s.bank != 0;
            upper.state(io);
            s.bank = usize::from(upper) << 16;
            s.latch.state(io);
            s.dac.state(io);
            s.lines.state(io);
        });
    }
}
