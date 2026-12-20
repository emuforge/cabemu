//! Allied Leisure's board for GamePlan: Killer Comet, Megatack and Kaos.
//!
//! Port of MAME 0.289's `src/mame/alliedleisure/killcom.cpp` by Chris Moore (BSD-3-Clause). A 6502 at
//! 895 kHz with three 6522s. The first one gives dots, places and a command that clears the screen to
//! a bitmap of 256x256 in eight colours, which the processor cannot see.

mod roms;
mod sound;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_mos6522::Via;
use forge_state::{StateIo, Stateful};
pub use roms::ROM_SETS;
use sound::Sound;

use crate::frame::line_end;
use crate::kit::gfx::RGB3;
use crate::kit::mos6502::{self, START, Side};
use crate::kit::{BLACK, Board, Rgba, Screen, Shell, region, region_in};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "killcom", family_name: "Allied Leisure Killer Comet", create };

/// Both processors' clock, 3.579545 MHz over 4, and the dots'.
const CLOCK: u64 = 894_886;
const DOTS: u64 = 5_834_400;
/// Dots in a line, and lines in a frame, which starts with the 24 blank ones.
const LINE: u64 = 352;
const LINES: u64 = 280;
const BLANK: u64 = 24;

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut rom: Box<[u8; 0x10000]> = region_in(set, "maincpu")?;
    if set.desc.canonical_parent() == "kaos" {
        // Half of each chip is at 0x9000 and up, the other half at 0xD000 and up.
        let chips = region(set, "maincpu")?;
        rom.fill(0);
        for n in 0..6 {
            for (half, to) in [0x9000, 0xD000].into_iter().enumerate() {
                rom[to + n * 0x800..][..0x800]
                    .copy_from_slice(&chips[n * 0x1000 + half * 0x800..][..0x800]);
            }
        }
    }
    let audio = region(set, "audiocpu")?;
    let mut music = Box::new([0; 0x800]);
    music.copy_from_slice(&audio[0xE000..0xE800]);
    let board = KillerComet {
        cpu: Cpu::new(Variant::Nmos),
        main: Main {
            rom,
            ram: Box::new([0; 0x400]),
            bitmap: vec![0; 0x10000],
            place: [0; 2],
            vias: [const { Via::new() }; 3],
            via_at: 0,
            via_due: 0,
            blanks: true,
            edge: u64::MAX,
            strobe: true,
            ports: [0; 8],
            lines: 0,
            start: 0,
            now: START,
            irq: false,
            sound: Sound::new(music),
            picture: vec![[BLACK; 256]; 256],
            drawn: 0,
        },
        speed: 100,
    };
    let tags = ["IN0", "IN1", "IN2", "IN3", "DSW0", "DSW1", "DSW2", "DSW3"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

struct Main {
    rom: Box<[u8; 0x10000]>,
    ram: Box<[u8; 0x400]>,
    bitmap: Vec<u8>,
    /// The next dot, across and down.
    place: [u8; 2],
    /// The video's, the inputs' and the sound's.
    vias: [Via; 3],
    via_at: u64,
    via_due: u64,
    /// The vertical blank, and the cycle where it next starts or ends.
    blanks: bool,
    edge: u64,
    /// The line whose rise gives the video a command.
    strobe: bool,
    ports: [u8; 8],
    /// Lines since power on, as timer 2 counts them.
    lines: u64,
    /// The cycle where line 0 starts.
    start: u64,
    now: u64,
    irq: bool,
    sound: Sound,
    picture: Vec<[Rgba; 256]>,
    drawn: usize,
}

impl Main {
    /// Draws up to line `to`, not included.
    fn draw_to(&mut self, to: usize) {
        for y in self.drawn..to {
            let line = &self.bitmap[y << 8..][..256];
            for (to, &c) in self.picture[y].iter_mut().zip(line) {
                *to = RGB3[usize::from(c & 7)];
            }
        }
        self.drawn = self.drawn.max(to);
    }

    /// Draws what the beam has passed, before the bitmap changes.
    fn beam(&mut self) {
        if self.now > self.start {
            let line = (self.now - self.start) * DOTS / CLOCK / LINE;
            self.draw_to((line as usize).min(256));
        }
    }

    fn video(&mut self) {
        let data = self.vias[0].port_a();
        match self.vias[0].port_b() & 7 {
            0 => {
                let [x, y] = &mut self.place;
                let step = |v: &mut u8, on: u8, back: u8| {
                    if data & on != 0 {
                        *v = if data & back != 0 { v.wrapping_sub(1) } else { v.wrapping_add(1) };
                    }
                };
                step(x, 0x10, 0x40);
                step(y, 0x20, 0x80);
                let at = usize::from(*y) << 8 | usize::from(*x);
                if usize::from(*y) < self.drawn
                    || usize::from(*y) == 0
                    || self.bitmap[at] != data & 7
                {
                    self.beam();
                }
                self.bitmap[at] = data & 7;
            }
            n @ 1..=2 => self.place[usize::from(n) - 1] = data,
            3 => {
                self.beam();
                self.bitmap.fill(data & 7);
            }
            _ => {}
        }
    }

    /// Brings the 6522s to now, and their lines to the other boards.
    fn sync(&mut self) {
        let cycles = (self.now - self.via_at) as u32;
        self.via_at = self.now;
        self.vias.iter_mut().for_each(|v| v.tick(cycles));
        let lines = (u128::from(self.now) * u128::from(DOTS) / u128::from(CLOCK)) as u64 / LINE;
        // PB6 falls as a line starts; only a timer that counts lines wants to know.
        for _ in 0..(lines - self.lines).min(1_000) {
            self.vias[0].set_port_b(0xFF);
            self.vias[0].set_port_b(0xBF);
        }
        self.lines = lines;
        self.follow();
    }

    /// The vertical blank starts or ends, which CA1 sees.
    fn blank(&mut self) {
        self.edge = u64::MAX;
        self.sync();
        self.blanks = !self.blanks;
        self.vias[0].set_ca1(self.blanks);
        self.follow();
    }

    /// Looks at the 6522s' outputs.
    fn follow(&mut self) {
        let strobe = self.vias[0].ca2();
        if strobe && !self.strobe {
            self.video();
        }
        self.strobe = strobe;
        let v = &self.vias[2];
        let (command, runs) = (v.port_a() & 0x7F | u8::from(v.ca2()) << 7, v.cb2());
        self.sound.command(command, self.now);
        self.sound.run(runs, self.now);
        self.irq = self.vias.iter().any(Via::irq);
        let quiet = self.vias.iter().map(Via::quiet).min().unwrap_or(u32::MAX);
        // A line that a pulse holds low rises with the next cycle.
        let low = !strobe || !self.vias[2].ca2();
        self.via_due = self.now + if low { 1 } else { u64::from(quiet).max(1) };
    }

    fn inputs(&self) -> u8 {
        let chosen = self.vias[1].port_b();
        let port = |bit: u32, n: usize| if chosen >> bit & 1 != 0 { self.ports[n] } else { 0xFF };
        (0..4).fold(port(7, 4) & port(6, 5), |v, n| v & port(n as u32, n))
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16) -> u8 {
        self.now += 1;
        let a = usize::from(address);
        match a >> 11 {
            0 => self.ram[a & 0x3FF],
            16.. => self.rom[a],
            n @ 4..=6 => {
                self.sync();
                match n {
                    4 => {
                        let dot = u128::from(self.now) * u128::from(DOTS) / u128::from(CLOCK);
                        let blank = dot as u64 % LINE >= 256;
                        self.vias[0].set_port_b(0xBF | u8::from(blank) << 6);
                    }
                    5 => {
                        let value = self.inputs();
                        self.vias[1].set_port_a(value);
                    }
                    _ => {
                        let value = self.sound.answer(self.now);
                        self.vias[2].set_port_b(value);
                    }
                }
                let value = self.vias[n - 4].read(address as u8);
                self.follow();
                value
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8) {
        self.now += 1;
        let a = usize::from(address);
        match a >> 11 {
            0 => self.ram[a & 0x3FF] = value,
            n @ 4..=6 => {
                self.sync();
                self.vias[n - 4].write(address as u8, value);
                self.follow();
            }
            _ => {}
        }
    }

    fn irq(&mut self) -> bool {
        if self.now >= self.via_due {
            self.sync();
        }
        if self.now >= self.edge {
            self.blank();
        }
        self.irq
    }
}

impl Side for Main {
    fn now(&self) -> u64 {
        self.now
    }

    fn quiet_until(&self, until: u64) -> u64 {
        until.min(self.via_due)
    }

    fn peek(&self, address: u16) -> Option<u8> {
        let a = usize::from(address);
        match a >> 11 {
            0 => Some(self.ram[a & 0x3FF]),
            16.. => Some(self.rom[a]),
            _ => None,
        }
    }

    fn pass(&mut self, cycles: u64) {
        self.now += cycles;
    }

    fn set_now(&mut self, at: u64) {
        self.now = at;
    }
}

struct KillerComet {
    cpu: Cpu,
    main: Main,
    speed: u64,
}

impl KillerComet {
    fn run(&mut self, line: u64) {
        let until = line_end(line, CLOCK, DOTS, LINE);
        self.main.edge = mos6502::irq_at(until, self.speed);
        mos6502::run_at("maincpu", &mut self.cpu, &mut self.main, until, self.speed);
        if self.main.edge != u64::MAX || self.speed != 100 {
            self.main.blank();
        }
    }
}

impl Board for KillerComet {
    fn summary(&self) -> String {
        "Allied Leisure Killer Comet (2x 6502, 3x 6522, 6532, AY-3-8910)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (DOTS, LINE * LINES)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(ports);
        self.main.sound.switches(ports[6], ports[7]);
        self.main.start = line_end(n * LINES + BLANK, CLOCK, DOTS, LINE);
        self.main.drawn = 0;
        self.run(n * LINES + BLANK);
        self.run((n + 1) * LINES);
        let now = self.main.now;
        self.main.sound.run_to(now);
        self.main.draw_to(256);
        if let Some(mut s) = screen {
            for (y, line) in self.main.picture.iter().enumerate() {
                s.row(y).copy_from_slice(line);
            }
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.sound.mix(mixer);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.vias.iter_mut().for_each(Via::reset);
        self.main.follow();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KCOM", 1, |io, _| {
            let m = &mut self.main;
            state_all!(
                io, self.cpu, m.ram, m.bitmap, m.place, m.via_at, m.via_due, m.blanks, m.strobe
            );
            m.vias.iter_mut().for_each(|v| v.state(io));
            state_all!(io, m.ports, m.lines, m.start, m.now, m.irq, m.sound);
            m.via_at = m.via_at.min(m.now);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }
}
