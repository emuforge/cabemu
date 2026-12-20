//! SNK's 6502 boards: Sasuke vs. Commander, Satan of Saturn, Vanguard, Fantasy, Nibbler and
//! Pioneer Balloon. A 6502, an MC6845, two tile layers of which the front one's tiles are in
//! RAM, and an audio board ([`super::snk6502_sound`]). From `snk/snk6502.cpp` and
//! `snk6502_v.cpp` (MAME 0.289, BSD-3-Clause, Nicola Salmoria and Dan Boris).

use cab_board::ControlHint;
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu};
use forge_state::{StateIo, Stateful};

use super::shared::crtc::{Crtc, Events};
use super::shared::gfx::{Bitmap, Clip, Draw, Gfx, Layout, Skip, draw_map, steps};
use super::shared::inputs::{Dip, Dips, Inputs, PORTS};
use super::shared::m6502::{self, Timed};
use super::shared::machine::{Board, Frame, Machine};
use super::shared::roms::{name_in, take};
use super::shared::sn76477::RATE as SOUND_RATE;
use super::snk6502_sound::{Kind, Sound};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput};

/// The board's identifier.
pub const DRIVER_ID: &str = "snk6502";
/// Pixels a second (11.289 MHz / 2) over those of a frame, as the games program the CRTC.
pub const RATE: (u64, u64) = (5_644_500, 360 * 262);

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "SNK 6502 (Vanguard)", create };

/// The board's sets.
pub static SETS: &[&RomSetDesc] = &[
    &super::snk6502_roms::VANGUARD,
    &super::snk6502_roms::NIBBLER,
    &super::snk6502_roms::FANTASYU,
    &super::snk6502_roms::PBALLOON,
    &super::snk6502_roms::SASUKE,
    &super::snk6502_roms::SATANSAT,
];

const PORT_TABLE: &str = include_str!("snk6502_ports.tsv");
const TAGS: [&str; 4] = ["IN0", "IN1", "DSW", "IN2"];
const IN0: usize = 0;
const IN1: usize = 1;
const IN2: usize = 3;

/// Cycles before the picture's end from which the CPU sees /IRQ low, the phase that MAME gives it.
const IRQ_LEAD: u64 = 4;

/// Which game's addresses the board has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Map {
    /// Sasuke vs. Commander and Satan of Saturn: half the clock, devices at $B000.
    Sasuke,
    Satan,
    /// Vanguard: devices at $3100.
    Vanguard,
    /// Fantasy and Nibbler: devices at $2100.
    Fantasy,
    /// Pioneer Balloon: devices at $B100.
    Balloon,
}

impl Map {
    const fn old(self) -> bool {
        matches!(self, Self::Sasuke | Self::Satan)
    }

    /// The CPU's clock: 11.289 MHz over 8, or 16 on the older boards.
    const fn clock(self) -> u64 {
        if self.old() { 705_562 } else { 1_411_125 }
    }

    /// The page of the devices, and that of the CRTC.
    const fn pages(self) -> (u8, u8) {
        match self {
            Self::Sasuke | Self::Satan => (0xB0, 0x30),
            Self::Vanguard => (0x31, 0x30),
            Self::Fantasy => (0x21, 0x20),
            Self::Balloon => (0xB1, 0xB0),
        }
    }
}

struct Ram {
    /// Work RAM, the front and rear layers, their colours, and the front layer's tiles.
    ram: Box<[u8; 0x2000]>,
    scroll_x: u8,
    scroll_y: u8,
    back_color: u8,
    char_bank: bool,
    flip: bool,
    irq_on: bool,
    irq: bool,
    /// The cycles where this picture and the last one end, until /IRQ has fallen for them.
    ends: [u64; 2],
    /// The coin switch holds /NMI low while it is open again after a coin.
    nmi: bool,
    coin: bool,
    now: u64,
}

forge_state::state_struct!(Ram {
    ram,
    scroll_x,
    scroll_y,
    back_color,
    char_bank,
    flip,
    irq_on,
    irq,
    ends,
    nmi,
    coin,
    now
});

impl Ram {
    fn new(map: Map) -> Self {
        Self {
            ram: Box::new([0; 0x2000]),
            scroll_x: 0,
            scroll_y: 0,
            back_color: 0,
            char_bank: false,
            flip: false,
            irq_on: !map.old(),
            irq: false,
            ends: [u64::MAX; 2],
            nmi: false,
            coin: false,
            // MAME's reset takes a cycle more than the chip's seven, and one that waits.
            now: if map.old() { 1 } else { 2 },
        }
    }
}

struct Lines<'a> {
    map: Map,
    rom: &'a [u8],
    ram: &'a mut Ram,
    crtc: &'a mut Crtc,
    events: &'a mut Events,
    until: u64,
    sound: &'a mut Sound,
    ports: &'a [u8; PORTS],
    frame: Frame,
}

impl Lines<'_> {
    /// This cycle on the sound's clock.
    fn sound_at(&self) -> u64 {
        self.frame.on_chip(self.ram.now, self.map.clock(), SOUND_RATE)
    }

    fn input(&mut self, port: u16) -> u8 {
        let at = self.sound_at();
        let mut playing = |bit: u8| {
            self.sound.run_to(at);
            if self.sound.music_over() { bit } else { 0 }
        };
        let old = self.map.old();
        match port {
            4 => self.ports[IN0],
            5 if old => self.ports[IN1] & 0x7F | playing(0x80),
            5 => self.ports[IN1],
            6 => self.ports[2],
            // A counter at twice the CPU's clock, in the phase that MAME gives it.
            7 if old => {
                self.ports[IN2] & 0x0F | ((self.ram.now * 2).wrapping_sub(3) as u8 & 0x0F) << 4
            }
            7 if self.map == Map::Vanguard => self.ports[IN2] & 0xEF | playing(0x10),
            7 => self.ports[IN2],
            _ => 0,
        }
    }

    /// VBLANK, once its cycle has come.
    #[inline]
    fn vsync(&mut self) {
        if self.ram.now >= self.ram.ends[0] {
            self.ram.ends = [self.ram.ends[1], u64::MAX];
            self.ram.irq |= self.ram.irq_on;
        }
    }

    #[cold]
    fn device(&mut self, address: u16, value: u8) {
        let page = (address >> 8) as u8;
        let (devices, crtc) = self.map.pages();
        let port = address & 0xFF;
        if page == crtc {
            match port {
                0 => self.crtc.select(value),
                1 => {
                    self.crtc.write(value, self.ram.now);
                    self.crtc.events(self.until, self.events);
                }
                _ => {}
            }
        } else if page == devices {
            let at = self.sound_at();
            match (port, self.map) {
                (0 | 1, _) | (2, Map::Vanguard | Map::Fantasy | Map::Balloon) => {
                    self.sound.write(port, value, at);
                }
                (2, _) => {
                    self.ram.flip = value & 1 != 0;
                    self.vsync();
                    self.ram.irq_on = value & 2 != 0;
                }
                (3, Map::Sasuke | Map::Satan) => self.ram.back_color = value & 3,
                (3, _) => {
                    self.sound.write(3, value, at);
                    self.ram.back_color = value & 7;
                    self.ram.char_bank = value & 8 == 0;
                    self.ram.flip = value & 0x80 != 0;
                }
                _ => {}
            }
        } else if !self.map.old() && port == 0 {
            match page.wrapping_sub(devices) {
                1 => self.ram.scroll_x = value,
                2 => self.ram.scroll_y = value,
                3 => {
                    let at = self.sound_at();
                    self.sound.speak(value, at);
                }
                _ => {}
            }
        }
    }
}

impl Bus for Lines<'_> {
    #[inline]
    fn read(&mut self, address: u16) -> u8 {
        let a = usize::from(address);
        // The newer boards' RDY adds a cycle to each read from $4000 on.
        let wait = address >= 0x4000 && !self.map.old();
        self.ram.now += u64::from(wait);
        let v = if a < 0x2000 {
            self.ram.ram[a]
        } else if (address >> 8) as u8 == self.map.pages().0 {
            self.input(address & 0xFF)
        } else {
            if address == 0xFFFE {
                self.ram.irq = false;
            }
            self.rom[a]
        };
        self.ram.now += 1;
        v
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8) {
        if let Some(v) = self.ram.ram.get_mut(usize::from(address)) {
            *v = value;
        } else {
            self.device(address, value);
        }
        self.ram.now += 1;
    }

    #[inline]
    fn nmi(&mut self) -> bool {
        self.ram.nmi
    }

    #[inline]
    fn irq(&mut self) -> bool {
        self.vsync();
        self.ram.irq
    }
}

impl Timed for Lines<'_> {
    #[inline]
    fn now(&self) -> u64 {
        self.ram.now
    }
}

struct Snk {
    map: Map,
    rom: Vec<u8>,
    back: Gfx,
    front: Gfx,
    prom: Vec<u8>,
    palette: Vec<[u8; 4]>,
    music: Vec<u8>,
    speech: Option<Vec<u8>>,
    cpu: Cpu,
    ram: Ram,
    crtc: Crtc,
    events: Events,
    sound: Sound,
}

fn rgb(v: u8) -> [u8; 4] {
    let bit = |b: u8, w: u8| if v >> b & 1 != 0 { w } else { 0 };
    let three = |b: u8| bit(b, 0x21) + bit(b + 1, 0x47) + bit(b + 2, 0x97);
    [three(0), three(3), bit(6, 0x52) + bit(7, 0xAD), 0xFF]
}

/// Tiles of two planes, the first `high` bytes into `rom` and the second `low`.
fn tiles(rom: &[u8], count: usize, high: usize, low: usize) -> Gfx {
    let (x, y) = (steps(0, 8, 1), steps(0, 8, 8));
    let planes = [high * 8, low * 8];
    Gfx::decode(rom, &Layout { w: 8, h: 8, count, planes: &planes, x: &x, y: &y, step: 64 })
}

impl Snk {
    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let map = match name_in(set, SETS) {
            "sasuke" => Map::Sasuke,
            "satansat" => Map::Satan,
            "vanguard" => Map::Vanguard,
            "pballoon" => Map::Balloon,
            _ => Map::Fantasy,
        };
        let gfx = take(set, "gfx1")?;
        let half = gfx.len() / 2;
        let back = if map == Map::Sasuke {
            tiles(&gfx, 256, 0x800, 0)
        } else {
            tiles(&gfx, half / 8, 0, half)
        };
        let music = take(set, "snk6502")?;
        let speech = set.region("speech").map(<[u8]>::to_vec);
        let mut s = Self {
            map,
            rom: take(set, "maincpu")?,
            back,
            front: tiles(&[], 256, 0, 0),
            prom: take(set, "proms")?,
            palette: vec![[0, 0, 0, 0xFF]; 64],
            sound: sound(map, &music, speech.as_deref()),
            music,
            speech,
            cpu: m6502::power_on(),
            ram: Ram::new(map),
            crtc: crtc(map),
            events: Events::default(),
        };
        s.color();
        Ok(s)
    }

    /// The front layer's 32 pens, then the rear one's, whose every fourth is the background.
    fn color(&mut self) {
        let back = usize::from(self.ram.back_color);
        for i in 0..32 {
            if self.map.old() {
                let (pen, row) = (i % 4, i / 4 % 4);
                let at = 4 * pen + row;
                self.palette[i] = rgb(self.prom[at]);
                self.palette[i + 32] = rgb(self.prom[0x10 + if pen == 0 { back & 3 } else { at }]);
            } else {
                self.palette[i] = rgb(self.prom[i]);
                let at = if i % 4 == 0 { 4 * back } else { i };
                self.palette[i + 32] = rgb(self.prom[0x20 + at]);
            }
        }
    }
}

fn crtc(map: Map) -> Crtc {
    Crtc::new(if map.old() { 1 } else { 2 }, 1, false)
}

fn sound(map: Map, music: &[u8], speech: Option<&[u8]>) -> Sound {
    let (kind, note) = match map {
        Map::Sasuke => (Kind::Sasuke, std::f64::consts::LN_2 * 19e3 * 1e-6),
        Map::Satan => (Kind::Satan, std::f64::consts::LN_2 * 37e3 * 1e-6),
        Map::Vanguard => (Kind::Vanguard, 1.0 / 41.6),
        Map::Fantasy => (Kind::Fantasy, 1.0 / 41.6),
        Map::Balloon => (Kind::Fantasy, 1.0 / 40.3),
    };
    Sound::new(kind, music.to_vec(), speech.map(<[u8]>::to_vec), note)
}

impl Board for Snk {
    fn summary(&self) -> String {
        let chips = match self.map {
            Map::Sasuke => "3x SN76477",
            Map::Satan => "SN76477",
            Map::Vanguard => "2x SN76477, HD38880 speech",
            _ if self.speech.is_some() => "SN76477, HD38880 speech",
            _ => "SN76477",
        };
        let mhz = if self.map.old() { "0.7" } else { "1.4" };
        format!("SNK: 6502 at {mhz} MHz, 3-channel music, {chips}")
    }

    fn run(&mut self, frame: Frame, ports: &[u8; PORTS], pads: &FrameInput) {
        let mut ports = *ports;
        if self.map == Map::Vanguard {
            ports[IN0] = ports[IN0] & 0xF0 | fire(pads, 0);
            ports[IN1] = ports[IN1] & 0xF0 | fire(pads, 1);
        }
        let closed = ports[IN2] & if self.map.old() { 1 } else { 3 } != 0;
        if closed != self.ram.coin {
            self.ram.coin = closed;
            self.ram.nmi = !closed;
        }
        let from = self.ram.now;
        let length = self.map.clock() * frame.speed / 100 * RATE.1 / RATE.0;
        let until = from + length * 2;
        self.crtc.advance(from);
        self.crtc.events(until, &mut self.events);
        let end = Crtc::frame_end(&self.events, from, length);
        let late = usize::from(self.ram.ends[0] != u64::MAX);
        self.ram.ends[late] = end - IRQ_LEAD;
        let mut bus = Lines {
            map: self.map,
            rom: &self.rom,
            ram: &mut self.ram,
            crtc: &mut self.crtc,
            events: &mut self.events,
            until,
            sound: &mut self.sound,
            ports: &ports,
            frame,
        };
        m6502::run(&mut self.cpu, &mut bus, end);
    }

    fn mix(&mut self, frame: Frame, mixer: &mut AudioMixer) {
        self.sound.finish(frame.on_chip(self.ram.now, self.map.clock(), SOUND_RATE), mixer);
    }

    fn draw(&mut self, bitmap: &mut Bitmap) {
        self.color();
        let ram = &self.ram.ram;
        self.front = tiles(&ram[0x1000..], 256, 0, 0x800);
        if self.map == Map::Sasuke {
            self.front = tiles(&ram[0x1000..], 256, 0x800, 0);
        }
        let clip = bitmap.clip;
        let down = if self.map == Map::Balloon { 16 } else { 0 };
        let old = self.map.old();
        let bank = if self.ram.char_bank { 256 } else { 0 };
        let cell = |code: usize, base: u16, skip| {
            Some(Draw { code, base, flip_x: false, flip_y: false, x: 0, y: 0, skip })
        };
        let scroll = (i32::from(self.ram.scroll_x), i32::from(self.ram.scroll_y) + down);
        draw_map(bitmap, &self.back, clip, (32, 32), scroll, |col, row| {
            let i = row * 32 + col;
            let c = ram[0x0C00 + i];
            let color = if old { c >> 2 & 3 } else { c >> 3 & 7 };
            cell(usize::from(ram[0x0800 + i]) + bank, 32 + u16::from(color) * 4, Skip::Nothing)
        });
        draw_map(bitmap, &self.front, clip, (32, 32), (0, down), |col, row| {
            let i = row * 32 + col;
            let color = ram[0x0C00 + i] & if old { 3 } else { 7 };
            cell(usize::from(ram[0x0400 + i]), u16::from(color) * 4, Skip::Pen(0))
        });
    }

    fn palette(&self) -> &[[u8; 4]] {
        &self.palette
    }

    fn upside_down(&self) -> bool {
        self.ram.flip
    }

    fn reset(&mut self) {
        self.cpu = m6502::power_on();
        self.ram = Ram::new(self.map);
        self.crtc = crtc(self.map);
        self.sound = sound(self.map, &self.music, self.speech.as_deref());
    }

    fn set_speed(&mut self, frame: Frame) {
        self.ram.now = self.crtc.set_speed(frame.speed, self.ram.now);
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram.state(io);
        self.crtc.state(io);
        self.sound.state(io);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.ram.ram[..0x400]
    }

    fn hints(&self) -> Vec<ControlHint> {
        if self.map != Map::Vanguard {
            return Vec::new();
        }
        vec![
            ("Left stick, D-pad", "fly"),
            ("Right stick", "fire that way"),
            ("Y, A, X, B", "fire up, down, left, right"),
            ("Select", "coin"),
            ("Start", "start"),
        ]
    }
}

/// Vanguard's four fire buttons of `player`, as its port has them: down, up, right and left. The
/// face buttons lie as the cabinet's do, and the right stick fires where it points.
fn fire(pads: &FrameInput, player: usize) -> u8 {
    let pad = pads.pads[player];
    let [_, _, x, y] = pads.axes[player];
    let far = 12_000;
    u8::from(pad.has(ArcadePad::BTN1) || y < -far)
        | u8::from(pad.has(ArcadePad::BTN4) || y > far) << 1
        | u8::from(pad.has(ArcadePad::BTN2) || x > far) << 2
        | u8::from(pad.has(ArcadePad::BTN3) || x < -far) << 3
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let name = name_in(set, SETS);
    let dip = |mask| Dip { port: 2, mask };
    let nibbler = name == "nibbler";
    let dips = Dips {
        banks: [Some(2), None],
        free_play: nibbler.then_some((dip(0x20), 0x20)),
        difficulty: nibbler.then_some((dip(0x04), [0, 0, 0, 4, 4])),
    };
    let inputs = Inputs::new(PORT_TABLE, name, &TAGS, dips).four_way(nibbler).coin_frames(1);
    let bitmap = Bitmap::new(256, 256, Clip { x0: 0, x1: 255, y0: 0, y1: 223 });
    Ok(Box::new(Machine::new(set.desc, Snk::new(set)?, inputs, config, RATE, bitmap, *b"S652")))
}
