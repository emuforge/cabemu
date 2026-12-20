//! UPL's boards with a sprite framebuffer: Ninja-Kid II, Mutant Night, Ark Area, Atomic Robo-kid
//! and Omega Fighter. Two Z80s at 6 and 5 MHz, two YM2203s, up to four tile layers, and 96
//! sprites drawn into a picture that a game may leave as it is, so that they draw trails. From
//! `upl/ninjakd2.cpp` (MAME 0.289, BSD-3-Clause, Roberto Ventura, Leandro Dardini, Yochizo and
//! Nicola Salmoria).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use cab_sega16::sega16::crypt315::mc8123_decode_rom;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::shared::gfx::{Bitmap, Clip, Draw, Gfx, Layout, Skip, draw_map, steps};
use super::shared::inputs::{Dip, Dips, Inputs, PORTS};
use super::shared::machine::{Board, Frame, Machine};
use super::shared::opn::Opn;
use super::shared::roms::{name_in, take};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput};

/// The board's identifier.
pub const DRIVER_ID: &str = "upl_ninjakd2";
/// The screen's rate, measured on a board.
pub const RATE: (u64, u64) = (5_961, 100);

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "UPL sprite framebuffer", create };

/// The board's sets.
pub static SETS: &[&RomSetDesc] = &[
    &super::ninjakd2_roms::NINJAKD2,
    &super::ninjakd2_roms::MNIGHT,
    &super::ninjakd2_roms::ARKAREA,
    &super::ninjakd2_roms::ROBOKID,
    &super::ninjakd2_roms::OMEGAF,
];

const PORT_TABLE: &str = include_str!("ninjakd2_ports.tsv");
const TAGS: [&str; 5] = ["KEYCOIN", "PAD1", "PAD2", "DIPSW1", "DIPSW2"];

const MAIN: u64 = 6_000_000;
const SOUND: u64 = 5_000_000;
const OPN: u64 = 1_500_000;
/// Ninja-Kid II's samples are played by a 555, at a rate measured on a board.
const PCM: u64 = 16_300;

/// A sprite pixel that shows nothing.
const CLEAR: u8 = 0x0F;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Ninja,
    Night,
    Ark,
    Robo,
    Omega,
}

impl Kind {
    const fn layers(self) -> usize {
        if matches!(self, Self::Robo | Self::Omega) { 3 } else { 1 }
    }

    /// Whether a sprite of colour `c` is erased though the picture is kept. No port is known to
    /// choose the colours; MAME lists them by game.
    const fn erased(self, c: u8) -> bool {
        match self {
            Self::Ninja | Self::Night | Self::Ark => c == 15,
            Self::Robo => c < 14,
            Self::Omega => true,
        }
    }
}

/// A rear layer's registers.
#[derive(Clone, Copy, Debug, Default)]
struct Scroll {
    x: u16,
    y: u16,
    on: bool,
    bank: u8,
}

forge_state::state_struct!(Scroll { x, y, on, bank });

impl Scroll {
    fn write(&mut self, port: u16, v: u8, banks: u8) {
        let v16 = u16::from(v);
        match port {
            0 => self.x = self.x & 0xFF00 | v16,
            1 => self.x = self.x & 0x00FF | v16 << 8,
            2 => self.y = self.y & 0xFF00 | v16,
            3 => self.y = self.y & 0x00FF | v16 << 8,
            4 => self.on = v & 1 != 0,
            5 => self.bank = v & banks,
            _ => {}
        }
    }
}

/// Omega Fighter's input device, which answers three questions at power on and then passes the
/// inputs on: MAME's simulation of it.
#[derive(Clone, Copy, Debug, Default)]
struct Guard {
    regs: [u8; 3],
    input: u8,
    odd: bool,
}

forge_state::state_struct!(Guard { regs, input, odd });

impl Guard {
    fn read(&mut self, port: usize, ports: &[u8; PORTS]) -> u8 {
        match (self.regs[1] & 3, port) {
            (0, 1) => match self.regs[0] & 0xE0 {
                0x00 => {
                    self.odd = !self.odd;
                    match self.input {
                        _ if self.odd => 0x00,
                        0x00 => 0x82,
                        0x8C => 0x9F,
                        0x89 => 0x8B,
                        _ => 0xFF,
                    }
                }
                0x20 => 0xC7,
                0x60 => 0x00,
                0x80 => 0x20 | self.input & 0x1F,
                0xC0 => 0x60 | self.input & 0x1F,
                _ => 0xFF,
            },
            (1, 0 | 1) => ports[3 + port],
            (1, _) => 0x02,
            (2, 0 | 1) => ports[1 + port],
            (2, _) => 0x01,
            _ => 0xFF,
        }
    }

    fn write(&mut self, port: usize, v: u8) {
        if port == 2 && v & 1 != 0 && self.regs[2] & 1 == 0 {
            self.input = self.regs[0];
        }
        self.regs[port] = v;
    }
}

struct Ram {
    /// $C000 to $FFFF, devices and all.
    ram: Box<[u8; 0x4000]>,
    /// The three banked layers of the later boards, 8 KiB each.
    layers: Box<[u8; 0x6000]>,
    scroll: [Scroll; 3],
    bank: u8,
    keep_sprites: bool,
    flip: bool,
    irq: bool,
    guard: Guard,
    sprites: Box<[u8; 256 * 192]>,
}

forge_state::state_struct!(Ram {
    ram,
    layers,
    scroll,
    bank,
    keep_sprites,
    flip,
    irq,
    guard,
    sprites
});

impl Ram {
    fn new() -> Self {
        Self {
            ram: Box::new([0; 0x4000]),
            layers: Box::new([0; 0x6000]),
            scroll: [Scroll { on: true, ..Scroll::default() }; 3],
            bank: 0,
            keep_sprites: false,
            flip: false,
            irq: false,
            guard: Guard::default(),
            sprites: Box::new([CLEAR; 256 * 192]),
        }
    }
}

/// What the main CPU sends to the sound CPU.
#[derive(Clone, Copy, Debug)]
enum Sent {
    Latch(u8),
    Reset(bool),
}

struct Main<'a> {
    kind: Kind,
    rom: &'a [u8],
    banks: u8,
    ram: &'a mut Ram,
    ports: &'a [u8; PORTS],
    sent: &'a mut Vec<(u64, Sent)>,
    frame: Frame,
}

impl Main<'_> {
    /// The banked layer byte behind `address`, if a later board has one there.
    #[inline]
    fn layer(&self, address: u16) -> Option<usize> {
        let (first, reversed) = match self.kind {
            Kind::Robo => (0xD000, true),
            Kind::Omega => (0xC400, false),
            _ => return None,
        };
        let o = usize::from(address.wrapping_sub(first));
        if o >= 0xC00 {
            return None;
        }
        let layer = if reversed { 2 - (o >> 10) } else { o >> 10 };
        Some(layer * 0x2000 + usize::from(self.ram.scroll[layer].bank) * 0x400 + (o & 0x3FF))
    }

    /// The pages of the inputs and of the outputs.
    const fn pages(&self) -> (u8, u8) {
        match self.kind {
            Kind::Ninja => (0xC0, 0xC2),
            Kind::Night | Kind::Ark => (0xF8, 0xFA),
            Kind::Robo => (0xDC, 0xDC),
            Kind::Omega => (0xC0, 0xC0),
        }
    }

    #[cold]
    fn device(&mut self, address: u16, value: u8, at: u64) {
        let page = (address >> 8) as u8;
        let port = address & 0xFF;
        let sound = self.frame.on_chip(at, MAIN, SOUND);
        let layers = self.kind.layers();
        if page != self.pages().1 {
            // The later boards have a page for each layer.
            let layer = usize::from(page - self.pages().1) - 1;
            let banks = if self.kind == Kind::Omega { 7 } else { 1 };
            if layer < layers {
                self.ram.scroll[layer].write(port, value, banks);
            }
            return;
        }
        match port {
            0 => self.sent.push((sound, Sent::Latch(value))),
            1 => {
                self.sent.push((sound, Sent::Reset(value & 0x10 != 0)));
                self.ram.flip = value & 0x80 != 0;
            }
            2 => self.ram.bank = value & self.banks,
            3 => self.ram.keep_sprites = value & 1 != 0,
            4..=6 if self.kind == Kind::Omega => {
                self.ram.guard.write(usize::from(port) - 4, value);
            }
            8..=12 if layers == 1 => self.ram.scroll[0].write(port - 8, value, 0),
            _ => {}
        }
    }

    /// Whether `address` is a device's.
    #[inline]
    const fn is_device(&self, address: u16) -> bool {
        let page = address >> 8;
        match self.kind {
            Kind::Ninja => page >= 0xC0 && page < 0xC8,
            Kind::Night | Kind::Ark => page >= 0xF8,
            Kind::Robo => page >= 0xDC && page < 0xE0,
            Kind::Omega => page >= 0xC0 && page < 0xC4,
        }
    }
}

impl Bus for Main<'_> {
    #[inline]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        if a < 0x8000 {
            return self.rom[a];
        }
        if a < 0xC000 {
            return self.rom[0x10000 + usize::from(self.ram.bank) * 0x4000 + (a & 0x3FFF)];
        }
        if self.is_device(address) {
            let port = a & 0xFF;
            if (address >> 8) as u8 != self.pages().0 {
                // Omega Fighter reads $C1E7, where nothing is known to be.
                return if self.kind == Kind::Omega { 0xFF } else { 0 };
            }
            return match port {
                1..=3 if self.kind == Kind::Omega => self.ram.guard.read(port - 1, self.ports),
                0..=4 => self.ports[port],
                _ => 0,
            };
        }
        match self.layer(address) {
            Some(o) => self.ram.layers[o],
            None => self.ram.ram[a & 0x3FFF],
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        if address < 0xC000 {
            return;
        }
        if self.is_device(address) {
            self.device(address, value, at);
        } else if let Some(o) = self.layer(address) {
            self.ram.layers[o] = value;
        } else {
            self.ram.ram[usize::from(address & 0x3FFF)] = value;
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    #[inline]
    fn int(&mut self, _at: u64) -> bool {
        self.ram.irq
    }

    #[inline]
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.ram.irq { at } else { u64::MAX }
    }

    /// RST 10h.
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.ram.irq = false;
        0xD7
    }
}

/// Ninja-Kid II's samples: bytes that a counter reads at the 555's rate until a zero.
struct Pcm {
    rom: Vec<u8>,
    at: usize,
    on: bool,
    made: u64,
    out: Vec<i16>,
    stream: Stream,
}

forge_state::state_struct!(Pcm { at, on, made, stream } skip { rom, out });

impl Pcm {
    fn new(rom: Vec<u8>) -> Self {
        Self {
            rom,
            at: 0,
            on: false,
            made: 0,
            out: Vec::with_capacity(512),
            stream: Stream::new(PCM, DEFAULT_SAMPLE_RATE),
        }
    }

    fn run_to(&mut self, at: u64) {
        while self.made < at {
            self.made += 1;
            let v = if self.on { self.rom.get(self.at).copied().unwrap_or(0) } else { 0 };
            self.on = v != 0;
            self.at += 1;
            self.out.push(i16::from(v) << 7);
        }
    }

    fn play(&mut self, page: u8, at: u64) {
        self.run_to(at);
        self.at = usize::from(page) << 8;
        self.on = true;
    }
}

struct Audio {
    ram: Box<[u8; 0x800]>,
    latch: u8,
    held: bool,
    opn: [Opn; 2],
    pcm: Option<Pcm>,
}

impl Audio {
    fn new(pcm: Option<Vec<u8>>) -> Self {
        let chip = || Opn::new(OPN, 0.5, 0.10);
        Self {
            ram: Box::new([0; 0x800]),
            latch: 0,
            held: false,
            opn: [chip(), chip()],
            pcm: pcm.map(Pcm::new),
        }
    }
}

struct SoundBus<'a> {
    rom: &'a [u8],
    opcodes: &'a [u8],
    audio: &'a mut Audio,
    frame: Frame,
}

impl SoundBus<'_> {
    #[inline]
    fn chip_at(&self, at: u64) -> u64 {
        self.frame.on_chip(at, SOUND, OPN)
    }
}

impl Bus for SoundBus<'_> {
    #[inline]
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        match self.opcodes.get(usize::from(address)) {
            Some(&v) => v,
            None => self.read(address, at),
        }
    }

    #[inline]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0x0000..=0xBFFF => self.rom[a],
            0xC000..=0xC7FF => self.audio.ram[a & 0x7FF],
            0xE000 => self.audio.latch,
            _ => 0,
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0xC000..=0xC7FF => self.audio.ram[usize::from(address & 0x7FF)] = value,
            0xF000 => {
                let at = self.frame.on_chip(at, SOUND, PCM);
                if let Some(pcm) = &mut self.audio.pcm {
                    pcm.play(value, at);
                }
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        let at = self.chip_at(at);
        match port & 0xFE {
            0x00 => self.audio.opn[0].read(port, at),
            0x80 => self.audio.opn[1].read(port, at),
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let at = self.chip_at(at);
        match port & 0xFE {
            0x00 => self.audio.opn[0].write(port, value, at),
            0x80 => self.audio.opn[1].write(port, value, at),
            _ => {}
        }
        0
    }

    #[inline]
    fn int(&mut self, at: u64) -> bool {
        let at = self.chip_at(at);
        self.audio.opn[0].run_to(at);
        self.audio.opn[0].irq()
    }

    #[inline]
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.audio.opn[0].irq() {
            return at;
        }
        let next = self.audio.opn[0].next();
        (next * SOUND * self.frame.speed).div_ceil(OPN * 100).max(at)
    }
}

struct Upl {
    kind: Kind,
    rom: Vec<u8>,
    sound_rom: Vec<u8>,
    sound_opcodes: Vec<u8>,
    chars: Gfx,
    sprite_tiles: Gfx,
    tiles: Vec<Gfx>,
    pcm: Option<Vec<u8>>,
    cpu: Cpu,
    sound_cpu: Cpu,
    ram: Ram,
    audio: Audio,
    sent: Vec<(u64, Sent)>,
    palette: Vec<[u8; 4]>,
}

/// Moves address bit `bit` to the bottom, under the bits below it: the older games' graphics
/// ROMs have it elsewhere.
pub fn unswap(rom: &[u8], bit: u32) -> Vec<u8> {
    let mask = (1usize << (bit + 1)) - 1;
    let mut out = vec![0; rom.len()];
    for (from, &v) in rom.iter().enumerate() {
        out[from & !mask | from << 1 & mask | from >> bit & 1] = v;
    }
    out
}

impl Upl {
    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let kind = match name_in(set, SETS) {
            "ninjakd2" => Kind::Ninja,
            "mnight" => Kind::Night,
            "arkarea" => Kind::Ark,
            "robokid" => Kind::Robo,
            _ => Kind::Omega,
        };
        let old = kind.layers() == 1;
        let gfx = |name: &str, bit| {
            let rom = take(set, name)?;
            Ok::<_, String>(if old { unswap(&rom, bit) } else { rom })
        };
        let chars = gfx("chars", 13)?;
        let (x8, y8) = (steps(0, 8, 4), steps(0, 8, 32));
        let planes = [0, 1, 2, 3];
        let l = Layout { w: 8, h: 8, count: 1024, planes: &planes, x: &x8, y: &y8, step: 256 };
        let chars = Gfx::decode(&chars, &l);
        // Four tiles of 8 by 8, by rows on the older boards and by columns on the later ones.
        let (right, down) = if old { (256, 512) } else { (512, 256) };
        let x: Vec<usize> = x8.iter().copied().chain(x8.iter().map(|b| b + right)).collect();
        let y: Vec<usize> = y8.iter().copied().chain(y8.iter().map(|b| b + down)).collect();
        let large = |rom: &[u8]| {
            let count = rom.len() / 128;
            Gfx::decode(
                rom,
                &Layout { w: 16, h: 16, count, planes: &planes, x: &x, y: &y, step: 1024 },
            )
        };
        let names = ["tiles1", "tiles2", "tiles3"];
        let tiles = names[..kind.layers()]
            .iter()
            .map(|n| gfx(n, 14).map(|r| large(&r)))
            .collect::<Result<Vec<_>, _>>()?;
        let sound_rom = take(set, "soundcpu")?;
        let (sound_opcodes, sound_rom) = match set.region("soundcpu:key") {
            Some(key) => {
                // The MC-8123 only decrypts the fixed half.
                let (opcodes, data) = mc8123_decode_rom(&sound_rom[..0x8000], key);
                (opcodes, [&data, &sound_rom[0x8000..]].concat())
            }
            None => (sound_rom[..0xC000].to_vec(), sound_rom),
        };
        let pcm = set.region("pcm").map(<[u8]>::to_vec);
        Ok(Self {
            kind,
            rom: take(set, "maincpu")?,
            sound_rom,
            sound_opcodes,
            chars,
            sprite_tiles: large(&gfx("sprites", 14)?),
            tiles,
            audio: Audio::new(pcm.clone()),
            pcm,
            cpu: crate::z80::power_on(),
            sound_cpu: crate::z80::power_on(),
            ram: Ram::new(),
            sent: Vec::new(),
            palette: vec![[0, 0, 0, 0xFF]; 0x400],
        })
    }

    /// Where the sprites, the palette, the front layer and the first rear layer are in RAM.
    const fn places(&self) -> (usize, usize, usize, usize) {
        match self.kind {
            Kind::Ninja => (0x3A00, 0x0800, 0x1000, 0x1800),
            Kind::Night | Kind::Ark => (0x1A00, 0x3000, 0x2800, 0x2000),
            Kind::Robo => (0x3A00, 0x0000, 0x0800, 0),
            Kind::Omega => (0x3A00, 0x1800, 0x1000, 0),
        }
    }

    fn run_sound(&mut self, frame: Frame, until: u64) {
        let mut bus = SoundBus {
            rom: &self.sound_rom,
            opcodes: &self.sound_opcodes,
            audio: &mut self.audio,
            frame,
        };
        if bus.audio.held {
            if self.sound_cpu.cycles() < until {
                self.sound_cpu.set_cycles(until);
            }
        } else {
            crate::trace::run_z80_as("soundcpu", &mut self.sound_cpu, &mut bus, until);
        }
    }

    /// Draws this frame's sprites over those that stay.
    fn draw_sprites(&mut self) {
        let robo = self.kind.layers() == 3;
        let at = self.places().0;
        let picture = &mut self.ram.sprites[..];
        if self.ram.keep_sprites {
            for p in picture.iter_mut() {
                if self.kind.erased(*p >> 4) {
                    *p = CLEAR;
                }
            }
        } else {
            picture.fill(CLEAR);
        }
        let list = &self.ram.ram[at..][..0x600];
        // The hardware has time for 96 sprites of 16 by 16, drawn or not.
        let mut left = 96;
        for s in list.as_chunks::<16>().0.iter().map(|s| &s[11..]) {
            let on = s[2] & 2 != 0;
            let big = on && s[2] & 4 != 0;
            let (across, down) = if robo { (2, 1) } else { (1, 2) };
            let flip_x = s[2] & 0x10 != 0;
            let flip_y = s[2] & 0x20 != 0;
            let mut code =
                usize::from(s[3]) | usize::from(s[2] & 0xC0) << 2 | usize::from(s[2] & 0x08) << 7;
            if big {
                code = code & !3 ^ if flip_x { across } else { 0 } ^ if flip_y { down } else { 0 };
            }
            let x = i32::from(s[1]) - if s[2] & 1 != 0 { 256 } else { 0 };
            let y = i32::from(s[0]);
            for part in 0..if big { 4 } else { 1 } {
                if on {
                    let (px, py) = (part & 1, part >> 1);
                    let tile =
                        code ^ if px != 0 { across } else { 0 } ^ if py != 0 { down } else { 0 };
                    let color = s[4] << 4;
                    sprite(
                        picture,
                        self.sprite_tiles.tile(tile),
                        color,
                        (flip_x, flip_y),
                        (x + 16 * px, y + 16 * py - 32),
                    );
                }
                left -= 1;
                if left == 0 {
                    return;
                }
            }
        }
    }
}

/// Puts a 16 by 16 tile at `(x, y)` into the 256 by 192 sprite picture.
fn sprite(picture: &mut [u8], tile: &[u8], color: u8, flip: (bool, bool), (x, y): (i32, i32)) {
    for row in y.max(0)..(y + 16).min(192) {
        let ty = if flip.1 { 15 - (row - y) } else { row - y } as usize;
        let src = &tile[ty * 16..ty * 16 + 16];
        for col in x.max(0)..(x + 16).min(256) {
            let p = src[if flip.0 { 15 - (col - x) } else { col - x } as usize];
            if p != 0x0F {
                picture[(row * 256 + col) as usize] = color | p;
            }
        }
    }
}

impl Board for Upl {
    fn summary(&self) -> String {
        let more = if self.pcm.is_some() { ", PCM" } else { "" };
        format!("UPL: Z80 at 6 MHz, Z80 at 5 MHz, 2x YM2203{more}")
    }

    fn run(&mut self, frame: Frame, ports: &[u8; PORTS], _pads: &FrameInput) {
        let (start, end) = frame.cycles(MAIN);
        if start >= 0 {
            self.ram.irq = true;
        }
        let mut sent = std::mem::take(&mut self.sent);
        let mut bus = Main {
            kind: self.kind,
            banks: ((self.rom.len() - 0x10000) / 0x4000 - 1) as u8,
            rom: &self.rom,
            ram: &mut self.ram,
            ports,
            sent: &mut sent,
            frame,
        };
        crate::trace::run_z80(&mut self.cpu, &mut bus, end);
        // Nothing comes back from the sound CPU, so it runs after the main one, up to each thing
        // it was sent.
        for &(at, what) in &sent {
            self.run_sound(frame, at);
            match what {
                Sent::Latch(v) => self.audio.latch = v,
                Sent::Reset(held) => {
                    if held && !self.audio.held {
                        self.sound_cpu.reset();
                    }
                    self.audio.held = held;
                }
            }
        }
        sent.clear();
        self.sent = sent;
        self.run_sound(frame, frame.cycles(SOUND).1);
        self.draw_sprites();
    }

    fn mix(&mut self, frame: Frame, mixer: &mut AudioMixer) {
        for opn in &mut self.audio.opn {
            opn.finish(frame.chip_end(OPN), mixer);
        }
        if let Some(pcm) = &mut self.audio.pcm {
            pcm.run_to(frame.chip_end(PCM));
            pcm.stream.push(pcm.out.drain(..));
            mixer.mix_stream(&mut pcm.stream, 52_429);
        }
    }

    fn draw(&mut self, bitmap: &mut Bitmap) {
        let (_, colors, front, rear) = self.places();
        let ram = &self.ram.ram;
        let fine = self.kind.layers() == 3;
        for (p, c) in self.palette.iter_mut().zip(ram[colors..].as_chunks::<2>().0) {
            let v = [c[0] >> 4, c[0] & 15, c[1] >> 4];
            *p = if fine {
                // Five bits a colour, the lowest of them in the second byte's low half.
                let five = |hi: u8, lo: u8| {
                    let v = hi << 1 | c[1] >> lo & 1;
                    v << 3 | v >> 2
                };
                [five(v[0], 3), five(v[1], 2), five(v[2], 1), 0xFF]
            } else {
                [v[0] * 17, v[1] * 17, v[2] * 17, 0xFF]
            };
        }
        bitmap.fill(0);
        let clip = bitmap.clip;
        let blank = Draw {
            code: 0,
            base: 0,
            flip_x: false,
            flip_y: false,
            x: 0,
            y: 0,
            skip: Skip::Nothing,
        };
        let layer = |bitmap: &mut Bitmap, n: usize| {
            let s = self.ram.scroll[n];
            if !s.on {
                return;
            }
            let scroll = (i32::from(s.x), i32::from(s.y));
            let gfx = &self.tiles[n];
            if fine {
                let ram = &self.ram.layers[n * 0x2000..][..0x2000];
                let wide = self.kind == Kind::Omega;
                let skip = if n > 0 || wide { Skip::Pen(15) } else { Skip::Nothing };
                draw_map(
                    bitmap,
                    gfx,
                    clip,
                    (if wide { 128 } else { 32 }, 32),
                    scroll,
                    |col, row| {
                        let i = (col & 15 | row << 4 | (col & 0x70) << 5) * 2;
                        let (lo, hi) = (usize::from(ram[i]), usize::from(ram[i + 1]));
                        Some(Draw {
                            code: lo | (hi & 0xC0) << 2 | (hi & 0x20) << 5 | (hi & 0x10) << 7,
                            base: (hi as u16 & 15) << 4,
                            skip,
                            ..blank
                        })
                    },
                );
            } else {
                let turns = self.kind == Kind::Ninja;
                draw_map(bitmap, gfx, clip, (32, 32), scroll, |col, row| {
                    let i = rear + (row * 32 + col) * 2;
                    let (lo, hi) = (usize::from(ram[i]), usize::from(ram[i + 1]));
                    Some(Draw {
                        code: lo | (hi & 0xC0) << 2 | if turns { 0 } else { (hi & 0x10) << 6 },
                        base: (hi as u16 & 15) << 4,
                        flip_x: turns && hi & 0x10 != 0,
                        flip_y: hi & 0x20 != 0,
                        ..blank
                    })
                });
            }
        };
        let sprites = |bitmap: &mut Bitmap| {
            let base = if fine { 0x200 } else { 0x100 };
            for (y, line) in self.ram.sprites.as_chunks::<256>().0.iter().enumerate() {
                for (o, &p) in bitmap.row(y + 32).iter_mut().zip(line) {
                    if p & 15 != 15 {
                        *o = base + u16::from(p);
                    }
                }
            }
        };
        layer(bitmap, 0);
        if fine {
            layer(bitmap, 1);
        }
        if self.kind == Kind::Robo {
            sprites(bitmap);
            layer(bitmap, 2);
        } else {
            if fine {
                layer(bitmap, 2);
            }
            sprites(bitmap);
        }
        let base = if fine { 0x300 } else { 0x200 };
        draw_map(bitmap, &self.chars, clip, (32, 32), (0, 0), |col, row| {
            let i = front + (row * 32 + col) * 2;
            let (lo, hi) = (usize::from(ram[i]), usize::from(ram[i + 1]));
            Some(Draw {
                code: lo | (hi & 0xC0) << 2,
                base: base + ((hi as u16 & 15) << 4),
                flip_x: hi & 0x10 != 0,
                flip_y: hi & 0x20 != 0,
                skip: Skip::Pen(15),
                ..blank
            })
        });
    }

    fn palette(&self) -> &[[u8; 4]] {
        &self.palette
    }

    fn upside_down(&self) -> bool {
        self.ram.flip
    }

    fn reset(&mut self) {
        self.cpu = crate::z80::power_on();
        self.sound_cpu = crate::z80::power_on();
        self.ram = Ram::new();
        self.audio = Audio::new(self.pcm.clone());
    }

    fn set_speed(&mut self, frame: Frame) {
        self.cpu.set_cycles(frame.part(MAIN, 0, 1));
        self.sound_cpu.set_cycles(frame.part(SOUND, 0, 1));
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.sound_cpu.state(io);
        self.ram.state(io);
        let a = &mut self.audio;
        a.ram.state(io);
        a.latch.state(io);
        a.held.state(io);
        a.opn.state(io);
        if let Some(pcm) = &mut a.pcm {
            pcm.state(io);
        }
    }

    fn ram(&mut self) -> &mut [u8] {
        match self.kind {
            Kind::Night | Kind::Ark => &mut self.ram.ram[..0x2000],
            _ => &mut self.ram.ram[0x2000..],
        }
    }
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let name = name_in(set, SETS);
    let dip = |port, mask| Dip { port, mask };
    let difficulty = match name {
        "ninjakd2" | "arkarea" => (dip(3, 0x20), [0x20, 0x20, 0x20, 0, 0]),
        "omegaf" => (dip(3, 0x06), [0, 0, 6, 2, 4]),
        _ => (dip(3, 0x04), [4, 4, 4, 0, 0]),
    };
    let dips = Dips {
        banks: [Some(3), Some(4)],
        free_play: (name == "robokid").then_some((dip(3, 0x08), 0)),
        difficulty: Some(difficulty),
    };
    let inputs = Inputs::new(PORT_TABLE, name, &TAGS, dips);
    let bitmap = Bitmap::new(256, 256, Clip { x0: 0, x1: 255, y0: 32, y1: 223 });
    Ok(Box::new(Machine::new(set.desc, Upl::new(set)?, inputs, config, RATE, bitmap, *b"NJK2")))
}
