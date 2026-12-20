//! Mr. Do's Castle, Do! Run Run, Mr. Do's Wild Ride, Jumping Jack, Kick Rider and Indoor Soccer
//! (Universal 8306 and 8339): two Z80s at 4 MHz that pass bytes through one latch, four
//! SN76489As on the second one, a tile layer partly in front of 128 sprites, and an HD46505SP
//! whose syncs are the interrupts. From `universal/docastle.cpp` (MAME 0.289, BSD-3-Clause,
//! Brad Oliver).
//!
//! The main CPU waits at each access of the latch until the second one has answered, so it runs
//! first and the second CPU is run up to each moment they meet. The third Z80 only carries the
//! sprites from the main CPU to the video board and is left out.

use cab_board::ControlHint;
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_msm5205::Msm5205;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::shared::crtc::{Crtc, Events};
use super::shared::gfx::{Bitmap, Clip, Draw, Gfx, Layout, Skip, draw_map, steps};
use super::shared::inputs::{Dip, Dips, Inputs, PORTS};
use super::shared::machine::{Board, Frame, Machine};
use super::shared::roms::{name_in, take};
use super::shared::sound::Sn;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput};

/// The board's identifier.
pub const DRIVER_ID: &str = "docastle";
/// Pixels a second (9.828 MHz / 2) over those of a frame, as the games program the CRTC.
pub const RATE: (u64, u64) = (4_914_000, 312 * 264);

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Universal Mr. Do's Castle", create };

/// The board's sets.
pub static SETS: &[&RomSetDesc] = &[
    &super::docastle_roms::DOCASTLE,
    &super::docastle_roms::DORUNRUN,
    &super::docastle_roms::SPIERO,
    &super::docastle_roms::DOWILD,
    &super::docastle_roms::JJACK,
    &super::docastle_roms::KICKRIDR,
    &super::docastle_roms::IDSOCCER,
];

/// The CPUs' and sound chips' clock.
const CLOCK: u64 = 4_000_000;
/// The CRTC's characters (9.828 MHz / 16) against CPU cycles: 2,457 in the time of 16,000.
fn crtc() -> Crtc {
    Crtc::new(16_000, 2_457, true)
}

const PORT_TABLE: &str = include_str!("docastle_ports.tsv");
const TAGS: [&str; 6] = ["DSW2", "DSW1", "JOYS", "JOYS2", "BUTTONS", "SYSTEM"];
/// The port behind each selection of the two TMS1025s.
const SELECTED: [Option<usize>; 8] =
    [None, Some(0), Some(1), Some(2), Some(3), Some(4), None, Some(5)];

/// The MSM5205's clock.
const ADPCM_CLOCK: u64 = 384_000;
/// The MSM5205's level, as a mixer gain: 0.4 of the board's output, of which the chip's
/// 12 bits fill half.
const SPEECH_LEVEL: i32 = 13_107;
/// Cycles the second CPU waits for an SN76489A to take a byte: the 32 that the chip holds READY
/// low, less what is left of the write itself.
const READY: u64 = 29;

/// How the boards differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// Mr. Do's Castle's addresses.
    Castle,
    /// Do! Run Run's addresses.
    Run,
    /// Indoor Soccer's: larger sprite ROMs, a second pair of sticks and an MSM5205.
    Soccer,
}

struct Ram {
    work: Box<[u8; 0x1800]>,
    sprites: Box<[u8; 0x200]>,
    tiles: Box<[u8; 0x800]>,
    /// The second CPU's RAM.
    second: Box<[u8; 0x800]>,
    /// The byte between the CPUs, the one that replaces it, and the cycle where it does.
    latch: u8,
    next: u8,
    from: u64,
    /// When the second CPU last touched it.
    answered: u64,
    selected: u8,
    port: u8,
    flip: bool,
    tick: bool,
    /// The cycle from which the second CPU sees its /NMI low (0: it is high).
    nmi: u64,
}

forge_state::state_struct!(Ram {
    work,
    sprites,
    tiles,
    second,
    latch,
    next,
    from,
    answered,
    selected,
    port,
    flip,
    tick,
    nmi
});

impl Ram {
    fn new() -> Self {
        Self {
            work: Box::new([0; 0x1800]),
            sprites: Box::new([0; 0x200]),
            tiles: Box::new([0; 0x800]),
            second: Box::new([0; 0x800]),
            latch: 0,
            next: 0,
            from: 0,
            answered: 0,
            selected: 0,
            port: 0,
            flip: false,
            tick: false,
            nmi: 0,
        }
    }
}

/// Indoor Soccer's speech: an MSM5205 that plays quarters of its ROM.
struct Speech {
    rom: Vec<u8>,
    chip: Msm5205,
    /// The next nibble, and the one after the last.
    at: u32,
    end: u32,
    idle: bool,
    data: u8,
    /// Samples made since power on.
    made: u64,
    stream: Stream,
}

forge_state::state_struct!(Speech { chip, at, end, idle, data, made, stream } skip { rom });

impl Speech {
    fn new(rom: Vec<u8>) -> Self {
        let mut chip = Msm5205::new();
        chip.set_s1_s2(true, false);
        Self {
            rom,
            chip,
            at: 0,
            end: 0,
            idle: true,
            data: 0,
            made: 0,
            stream: Stream::new(ADPCM_CLOCK / 48, DEFAULT_SAMPLE_RATE),
        }
    }

    /// Plays up to chip clock `at`, a nibble every 48.
    fn run_to(&mut self, at: u64) {
        while self.made < at / 48 {
            self.made += 1;
            let out = self.chip.step_vck();
            self.stream.push([out]);
            if self.at >= self.end {
                self.idle = true;
                self.chip.set_reset(true);
            } else {
                let v = self.rom.get(self.at as usize / 2).copied().unwrap_or(0);
                self.chip.write_data(if self.at & 1 != 0 { v & 15 } else { v >> 4 });
                self.at += 1;
            }
        }
    }

    fn write(&mut self, value: u8) {
        let fell = !value & self.data;
        if fell & 0x80 != 0 {
            self.idle = true;
            self.chip.set_reset(true);
        }
        if fell & 0x40 != 0 {
            self.at = u32::from(value & 3) * 0x8000;
            self.end = self.at + 0x8000;
            self.idle = false;
            self.chip.set_reset(false);
        }
        self.data = value;
    }
}

/// What the second CPU is connected to.
struct Second<'a> {
    rom: &'a [u8],
    ram: &'a mut Ram,
    sn: &'a mut [Sn; 4],
    events: &'a mut Events,
    ports: &'a [u8; PORTS],
    frame: Frame,
    /// Where the latch and the sound chips are.
    latch: u16,
    sound: u16,
    wait: u64,
}

impl Bus for Second<'_> {
    #[inline]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        if let Some(&v) = self.rom.get(usize::from(address)) {
            return v;
        }
        let a = usize::from(address);
        match address & 0xF800 {
            0x8000 => self.ram.second[a & 0x7FF],
            0xC000 => {
                // The expanders give the port that the last access chose.
                if let Some(p) = SELECTED[usize::from(self.ram.selected)] {
                    self.ram.port = self.ports[p];
                } else if self.ram.selected != 0 {
                    self.ram.port = 0;
                }
                self.choose(address);
                self.ram.port
            }
            b if b == self.latch => {
                self.ram.answered = at;
                if at >= self.ram.from { self.ram.next } else { self.ram.latch }
            }
            _ => 0,
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address & 0xF800 {
            0x8000 => self.ram.second[a & 0x7FF] = value,
            0xC000 => self.ram.flip = address & 0x80 != 0,
            b if b == self.latch => {
                (self.ram.latch, self.ram.next) = (value, value);
                self.ram.answered = at;
            }
            b if b & 0xF000 == self.sound & 0xF000 && address & 0x3FF == 0 => {
                let chip = usize::from((address - self.sound) >> 10);
                if let Some(sn) = self.sn.get_mut(chip) {
                    sn.write(value, self.frame.on_chip(at, CLOCK, CLOCK));
                    self.wait = READY;
                }
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    #[inline]
    fn int(&mut self, at: u64) -> bool {
        while let Some(&t) = self.events.ticks.front()
            && t <= at
        {
            self.events.ticks.pop_front();
            self.ram.tick = true;
        }
        self.ram.tick
    }

    #[inline]
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.ram.tick { at } else { self.events.ticks.front().copied().unwrap_or(u64::MAX) }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.ram.tick = false;
        0xFF
    }

    #[inline]
    fn nmi(&mut self, at: u64) -> bool {
        let fell = self.ram.nmi != 0 && self.ram.nmi <= at;
        if fell {
            self.ram.nmi = 0;
        }
        fell
    }

    #[inline]
    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.ram.nmi != 0 { self.ram.nmi.max(at) } else { u64::MAX }
    }

    #[inline]
    fn memory_waits(&mut self) -> u32 {
        std::mem::take(&mut self.wait) as u32
    }

    #[inline]
    fn has_waits(&self) -> bool {
        true
    }
}

impl Second<'_> {
    fn choose(&mut self, address: u16) {
        self.ram.flip = address & 0x80 != 0;
        self.ram.selected = (address & 7) as u8;
    }
}

/// What the main CPU is connected to: its own devices, and the second CPU to wait for.
struct First<'a> {
    rom: &'a [u8],
    kind: Kind,
    second: &'a mut Cpu,
    bus: Second<'a>,
    crtc: &'a mut Crtc,
    speech: Option<&'a mut Speech>,
    /// Where the events were asked to.
    until: u64,
    wait: u64,
}

impl First<'_> {
    /// Runs the second CPU up to cycle `at`.
    fn catch_up(&mut self, at: u64) {
        if self.second.cycles() < at {
            crate::trace::run_z80_as("subcpu", self.second, &mut self.bus, at);
        }
    }

    /// Runs the second CPU until it touches the latch at cycle `at` or later, and gives when.
    fn meet(&mut self, at: u64) -> u64 {
        // A second CPU that never answers would hang the machine; it is given a frame.
        let limit = at + CLOCK / 60;
        while self.bus.ram.answered < at {
            if self.second.cycles() >= limit {
                return limit;
            }
            crate::trace::run_z80_as(
                "subcpu",
                self.second,
                &mut self.bus,
                self.second.cycles() + 1,
            );
        }
        self.bus.ram.answered
    }

    /// What lies at `address`: the offset of the RAM from its usual place, by board.
    #[inline]
    fn place(&self, address: u16) -> Place {
        let a = usize::from(address);
        let ram = match self.kind {
            Kind::Castle => 0x8000,
            Kind::Run => 0x2000,
            Kind::Soccer => 0x4000,
        };
        match a.wrapping_sub(ram) {
            o @ 0..=0x17FF => return Place::Work(o),
            o @ 0x1800..=0x19FF => return Place::Sprites(o - 0x1800),
            _ => {}
        }
        match address {
            0xA000..=0xA7FF => Place::Latch,
            0xB000..=0xB7FF => Place::Tiles(a & 0x7FF),
            0xB800 if self.kind == Kind::Run => Place::Nmi,
            0xB800..=0xBFFF if self.kind != Kind::Run => Place::Tiles(a & 0x7FF),
            0xC000 if self.kind == Kind::Soccer => Place::Speech,
            0xE000 if self.kind != Kind::Run => Place::Nmi,
            _ => Place::None,
        }
    }
}

enum Place {
    Work(usize),
    Sprites(usize),
    Tiles(usize),
    Latch,
    Nmi,
    Speech,
    None,
}

impl Bus for First<'_> {
    #[inline]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match self.place(address) {
            Place::Work(o) => self.bus.ram.work[o],
            Place::Tiles(o) => self.bus.ram.tiles[o],
            Place::Latch => {
                self.wait = self.meet(at) - at;
                self.bus.ram.latch
            }
            Place::Speech => {
                let clock = self.bus.frame.on_chip(at, CLOCK, ADPCM_CLOCK);
                self.speech.as_mut().map_or(0, |s| {
                    s.run_to(clock);
                    if s.idle { 0 } else { 0x80 }
                })
            }
            _ => self.rom.get(usize::from(address)).copied().unwrap_or(0),
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        match self.place(address) {
            Place::Work(o) => self.bus.ram.work[o] = value,
            Place::Sprites(o) => self.bus.ram.sprites[o] = value,
            Place::Tiles(o) => self.bus.ram.tiles[o] = value,
            Place::Latch => {
                let ram = &mut *self.bus.ram;
                (ram.latch, ram.next, ram.from) = (ram.next, value, at);
                // The second CPU's read ends this write.
                self.wait = self.meet(at).saturating_sub(at + 2);
            }
            Place::Nmi => {
                // The write strobe falls in the cycle after the address: a sample at `at` is over.
                self.bus.ram.nmi = at + 1;
            }
            Place::Speech => {
                let clock = self.bus.frame.on_chip(at, CLOCK, ADPCM_CLOCK);
                if let Some(s) = &mut self.speech {
                    s.run_to(clock);
                    s.write(value);
                }
            }
            Place::None => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port & 0xFF {
            0 => self.crtc.select(value),
            2 => {
                self.catch_up(at);
                // An I/O write names its third cycle.
                self.crtc.write(value, at - 2);
                self.crtc.events(self.until, self.bus.events);
            }
            _ => {}
        }
        0
    }

    #[inline]
    fn int(&mut self, at: u64) -> bool {
        while let Some(s) = self.bus.events.syncs.front()
            && s.1 <= at
        {
            self.bus.events.syncs.pop_front();
        }
        self.bus.events.syncs.front().is_some_and(|s| s.0 <= at)
    }

    #[inline]
    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.bus.events.syncs.front().map_or(u64::MAX, |s| s.0.max(at))
    }

    #[inline]
    fn memory_waits(&mut self) -> u32 {
        std::mem::take(&mut self.wait) as u32
    }

    #[inline]
    fn has_waits(&self) -> bool {
        true
    }
}

struct Castle {
    kind: Kind,
    rom: Vec<u8>,
    second_rom: Vec<u8>,
    tiles: Gfx,
    sprites: Gfx,
    palette: Vec<[u8; 4]>,
    /// Tile pens of 8 and up are in front of the sprites (else those below 8).
    high_in_front: bool,
    cpu: Cpu,
    second: Cpu,
    ram: Ram,
    crtc: Crtc,
    events: Events,
    sn: [Sn; 4],
    speech: Option<Speech>,
    /// The sprites' pens on the screen, 0 where there is none.
    over: Vec<u16>,
}

fn chips() -> [Sn; 4] {
    std::array::from_fn(|_| Sn::new(CLOCK, 0.25))
}

/// The PROM's 256 colours, each half of a 16-pen row the same: a pixel's top bit is its place
/// before or behind the sprites, and not its colour.
fn colors(prom: &[u8]) -> Vec<[u8; 4]> {
    (0..512usize)
        .map(|pen| {
            let v = prom[(pen >> 1 & 0xF8) | (pen & 7)];
            let bit = |b: u8, w: u8| if v >> b & 1 != 0 { w } else { 0 };
            let three = |b: u8| bit(b, 0x23) + bit(b + 1, 0x4B) + bit(b + 2, 0x91);
            [three(5), three(2), bit(0, 0x52) + bit(1, 0xAD), 0xFF]
        })
        .collect()
}

/// A sprite's pen that hides the sprites after it without being seen.
const HIDDEN: u16 = 0x8000;

impl Castle {
    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let kind = match name_in(set, SETS) {
            "docastle" => Kind::Castle,
            "idsoccer" => Kind::Soccer,
            _ => Kind::Run,
        };
        let packed = |rom: &[u8], n: usize| {
            let (x, y) = (steps(0, n, 4), steps(0, n, n as isize * 4));
            let bits = n * n * 4;
            let count = rom.len() * 8 / bits;
            Gfx::decode(
                rom,
                &Layout { w: n, h: n, count, planes: &[0, 1, 2, 3], x: &x, y: &y, step: bits },
            )
        };
        let mut second_rom = take(set, "subcpu")?;
        second_rom.truncate(0x4000);
        Ok(Self {
            kind,
            rom: take(set, "maincpu")?,
            second_rom,
            tiles: packed(&take(set, "gfx1")?, 8),
            sprites: packed(&take(set, "gfx2")?, 16),
            palette: colors(&take(set, "proms")?),
            high_in_front: kind == Kind::Castle,
            cpu: crate::z80::power_on(),
            second: crate::z80::power_on(),
            ram: Ram::new(),
            crtc: crtc(),
            events: Events::default(),
            sn: chips(),
            speech: set.region("adpcm").map(|r| Speech::new(r.to_vec())),
            over: vec![0; 256 * 192],
        })
    }

    /// Puts a sprite into `over`, where none is yet.
    fn sprite(&mut self, s: [u8; 4]) {
        let soccer = self.kind == Kind::Soccer;
        let (color, flip_y, more) = if soccer {
            let more = usize::from(s[2] & 0x10) << 4 | usize::from(s[2] & 0x80) << 2;
            (s[2] & 0x0F, false, more)
        } else {
            (s[2] & 0x1F, s[2] & 0x80 != 0, 0)
        };
        let flip_x = s[2] & 0x40 != 0;
        let x = i32::from(s[1].wrapping_add(8)) - 8;
        let y = i32::from(s[0]) - 32;
        let tile = self.sprites.tile(usize::from(s[3]) | more);
        let base = u16::from(color) << 4;
        for row in y.max(0)..(y + 16).min(192) {
            let ty = if flip_y { 15 - (row - y) } else { row - y } as usize;
            let src = &tile[ty * 16..ty * 16 + 16];
            for col in x.max(0)..(x + 16).min(256) {
                let tx = if flip_x { 15 - (col - x) } else { col - x } as usize;
                let p = src[tx];
                if p >= 8 {
                    let o = &mut self.over[(row * 256 + col) as usize];
                    if *o == 0 {
                        *o = if p == 15 { HIDDEN } else { base | u16::from(p) };
                    }
                }
            }
        }
    }
}

impl Board for Castle {
    fn summary(&self) -> String {
        match self.kind {
            Kind::Soccer => "Universal: 2x Z80 at 4 MHz, 4x SN76489A, MSM5205".to_owned(),
            _ => "Universal: 2x Z80 at 4 MHz, 4x SN76489A".to_owned(),
        }
    }

    fn run(&mut self, frame: Frame, ports: &[u8; PORTS], pads: &FrameInput) {
        let mut ports = *ports;
        if self.kind == Kind::Soccer {
            ports[2] &= !right_sticks(pads);
        } else {
            // Nothing is wired to this selection.
            ports[3] = 0;
        }
        let length = CLOCK * frame.speed / 100 * RATE.1 / RATE.0;
        let from = self.cpu.cycles();
        let until = from + length * 2;
        self.crtc.advance(from);
        self.crtc.events(until, &mut self.events);
        // The second CPU may have run past a tick already.
        let seen = self.second.cycles();
        self.events.ticks.retain(|&t| t > seen);
        let (latch, sound) =
            if self.kind == Kind::Run { (0xE000, 0xA000) } else { (0xA000, 0xE000) };
        let mut first = First {
            rom: &self.rom,
            kind: self.kind,
            second: &mut self.second,
            bus: Second {
                rom: &self.second_rom,
                ram: &mut self.ram,
                sn: &mut self.sn,
                events: &mut self.events,
                ports: &ports,
                frame,
                latch,
                sound,
                wait: 0,
            },
            crtc: &mut self.crtc,
            speech: self.speech.as_mut(),
            until,
            wait: 0,
        };
        // A frame ends with the picture, where the CRTC has one.
        let end = Crtc::frame_end(first.bus.events, from, length);
        crate::trace::run_z80(&mut self.cpu, &mut first, end);
        first.catch_up(end);
    }

    fn mix(&mut self, frame: Frame, mixer: &mut AudioMixer) {
        let at = self.second.cycles();
        let end = frame.on_chip(at, CLOCK, CLOCK);
        for sn in &mut self.sn {
            sn.finish(end, mixer);
        }
        if let Some(s) = &mut self.speech {
            s.run_to(frame.on_chip(at, CLOCK, ADPCM_CLOCK));
            mixer.mix_stream(&mut s.stream, SPEECH_LEVEL);
        }
    }

    fn draw(&mut self, bitmap: &mut Bitmap) {
        self.over.fill(0);
        for i in (0..128).rev() {
            let s = &self.ram.sprites[i * 4..i * 4 + 4];
            self.sprite([s[0], s[1], s[2], s[3]]);
        }
        let clip = Clip { y0: 0, y1: 191, x0: 0, x1: 255 };
        let tiles = &self.ram.tiles;
        draw_map(bitmap, &self.tiles, clip, (32, 32), (0, 32), |col, row| {
            let i = row * 32 + col;
            let attr = tiles[i + 0x400];
            Some(Draw {
                code: usize::from(tiles[i]) + usize::from(attr & 0x20) * 8,
                base: u16::from(attr & 0x1F) << 4,
                flip_x: false,
                flip_y: false,
                x: 0,
                y: 0,
                skip: Skip::Nothing,
            })
        });
        let front = if self.high_in_front { 8 } else { 0 };
        for (y, over) in self.over.as_chunks::<256>().0.iter().enumerate() {
            for (o, &s) in bitmap.row(y).iter_mut().zip(over) {
                if s & 0x1FF != 0 && *o & 8 != front {
                    *o = s;
                }
            }
        }
    }

    fn palette(&self) -> &[[u8; 4]] {
        &self.palette
    }

    fn upside_down(&self) -> bool {
        self.ram.flip
    }

    fn reset(&mut self) {
        self.cpu = crate::z80::power_on();
        self.second = crate::z80::power_on();
        self.ram = Ram::new();
        self.crtc = crtc();
        self.sn = chips();
        if let Some(s) = &mut self.speech {
            *s = Speech::new(std::mem::take(&mut s.rom));
        }
    }

    fn set_speed(&mut self, frame: Frame) {
        let (first, second) = (self.cpu.cycles(), self.second.cycles());
        let now = self.crtc.set_speed(frame.speed, first);
        self.cpu.set_cycles(now);
        self.second.set_cycles(now + second.saturating_sub(first));
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.second.state(io);
        self.ram.state(io);
        self.crtc.state(io);
        self.sn.state(io);
        if let Some(s) = &mut self.speech {
            s.state(io);
        }
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.ram.work[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        if self.kind != Kind::Soccer {
            return Vec::new();
        }
        vec![
            ("Left stick, D-pad", "move"),
            ("Right stick", "second stick"),
            ("A, B", "buttons 1, 2"),
            ("Select", "coin"),
            ("Start", "start"),
        ]
    }
}

/// Indoor Soccer's second stick for each player, as bits of its port.
fn right_sticks(pads: &FrameInput) -> u8 {
    let mut held = 0;
    for (p, &[_, _, x, y]) in pads.axes.iter().enumerate().take(2) {
        let of = |on: bool, bit: u8| if on { bit << (p * 4) } else { 0 };
        held |= of(x > 12_000, 1) | of(y > 12_000, 2) | of(x < -12_000, 4) | of(y < -12_000, 8);
    }
    held
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let name = name_in(set, SETS);
    let dip = |port, mask| Dip { port, mask };
    let dips = Dips {
        banks: [Some(1), Some(0)],
        free_play: None,
        difficulty: Some((dip(1, 0x03), [3, 3, 2, 1, 0])),
    };
    let four = matches!(name, "docastle" | "dorunrun" | "spiero");
    let inputs = Inputs::new(PORT_TABLE, name, &TAGS, dips).four_way(four);
    let bitmap = Bitmap::new(256, 192, Clip { x0: 8, x1: 247, y0: 0, y1: 191 });
    Ok(Box::new(Machine::new(set.desc, Castle::new(set)?, inputs, config, RATE, bitmap, *b"CAST")))
}
