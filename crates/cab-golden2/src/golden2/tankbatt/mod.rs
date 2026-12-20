//! Namco's Tank Battalion.
//!
//! Port of MAME 0.289's `src/mame/namco/tankbatt.cpp` by Brad Oliver (BSD-3-Clause). A 6502 at 768 kHz,
//! 32x28 characters of one colour each, and eight shells of 3x3 dots.

mod roms;
mod sound;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_state::{StateIo, Stateful};
pub use roms::ROM_SETS;
use sound::{Line, Sound};

use crate::frame::line_end;
use crate::kit::mos6502::{self, START, Side};
use crate::kit::{BLACK, Board, Rgba, Screen, Shell, region, region_in};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "tankbatt", family_name: "Namco Tank Battalion", create };

const CLOCK: u64 = 768_000;
/// Cycles in a line, and lines in a frame, which starts at line 240 with the 40 blank ones.
const LINE: u64 = 48;
const LINES: u64 = 264;
const FIRST: u64 = 240;
const BLANK: u64 = 40;

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let prom = region(set, "proms")?;
    let board = Tanks {
        cpu: Cpu::new(Variant::Nmos),
        main: Main {
            rom: region_in(set, "maincpu")?,
            ram: Box::new([0; 0xC00]),
            ports: [0; 3],
            nmi_on: false,
            blank: true,
            irq: false,
            due: u64::MAX,
            now: START,
            sound: Sound::new(),
        },
        characters: region_in(set, "chars")?,
        pens: prom[..0x100]
            .iter()
            .map(|&p| {
                let level = if p & 1 != 0 { 0xFF } else { 0xC0 };
                let on = |bit: u8| if p >> bit & 1 != 0 { level } else { 0 };
                [on(1), on(2), on(3), 255]
            })
            .collect(),
        speed: 100,
    };
    Shell::boxed(set, config, include_str!("ports.tsv"), &["DSW", "P1", "P2"], board)
}

struct Main {
    rom: Box<[u8; 0x2000]>,
    /// The shells, the work RAM, and the characters at 0x800.
    ram: Box<[u8; 0xC00]>,
    ports: [u8; 3],
    /// The vertical blank reaches the NMI pin.
    nmi_on: bool,
    blank: bool,
    irq: bool,
    due: u64,
    now: u64,
    sound: Sound,
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16) -> u8 {
        self.now += 1;
        let a = usize::from(address & 0x3FFF);
        if a >= 0x2000 {
            return self.rom[a & 0x1FFF];
        }
        match a & 0xFFF {
            a @ 0..0xC00 => self.ram[a],
            a => {
                let port = match a >> 3 & 3 {
                    0 => self.ports[1],
                    1 => self.ports[2],
                    3 => self.ports[0],
                    _ => return 0,
                };
                port >> (a & 7) << 7
            }
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8) {
        let at = self.now;
        self.now += 1;
        let a = usize::from(address & 0x3FFF);
        if a >= 0x2000 {
            return;
        }
        let on = value & 1 != 0;
        match a & 0xFFF {
            a @ 0..0xC00 => self.ram[a] = value,
            a => match (a >> 3 & 3, a & 7) {
                (1, 7) => self.nmi_on = on,
                (1, n @ 0..=5) => {
                    self.sound.run_to(at, CLOCK);
                    let line =
                        [Line::Low, Line::High, Line::Off, Line::Fast, Line::Shot, Line::Hit];
                    self.sound.set(line[n], on);
                }
                (2, _) => self.irq = false,
                _ => {}
            },
        }
    }

    fn nmi(&mut self) -> bool {
        self.nmi_on && self.blank
    }

    fn irq(&mut self) -> bool {
        self.irq || self.now >= self.due
    }
}

impl Side for Main {
    fn now(&self) -> u64 {
        self.now
    }

    fn quiet_until(&self, until: u64) -> u64 {
        until
    }

    fn peek(&self, address: u16) -> Option<u8> {
        let a = usize::from(address & 0x3FFF);
        match a {
            0x2000.. => Some(self.rom[a & 0x1FFF]),
            _ if a & 0xFFF < 0xC00 => Some(self.ram[a & 0xFFF]),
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

struct Tanks {
    cpu: Cpu,
    main: Main,
    characters: Box<[u8; 0x800]>,
    pens: Vec<Rgba>,
    speed: u64,
}

impl Tanks {
    fn draw(&self, mut screen: Screen<'_>) {
        let m = &self.main;
        let back = self.pens.first().copied().unwrap_or(BLACK);
        for row in 0..224 {
            let y = row + 16;
            let out = screen.row(row);
            for (cell, &code) in
                out.as_chunks_mut::<8>().0.iter_mut().zip(&m.ram[0x800 + y / 8 * 32..][..32])
            {
                let dots = self.characters[usize::from(code) * 8 + y % 8];
                let pen = self.pens[usize::from(code | 1)];
                *cell = std::array::from_fn(|n| if dots << n & 0x80 != 0 { pen } else { back });
            }
            for shell in m.ram[..16].as_chunks::<2>().0 {
                if (253 - i32::from(shell[0])..256 - i32::from(shell[0])).contains(&(y as i32)) {
                    out.iter_mut().skip(usize::from(shell[1])).take(3).for_each(|p| {
                        *p = self.pens[0xFF];
                    });
                }
            }
        }
    }

    /// Runs to the end of line `line`, where an interrupt may come.
    fn run(&mut self, line: u64, irq: bool) {
        let until = line_end(line, CLOCK, CLOCK, LINE);
        self.main.due = if irq { mos6502::irq_at(until, self.speed) } else { u64::MAX };
        mos6502::run_at("maincpu", &mut self.cpu, &mut self.main, until, self.speed);
        self.main.due = u64::MAX;
        self.main.irq |= irq;
    }
}

impl Board for Tanks {
    fn summary(&self) -> String {
        "Namco Tank Battalion (6502 at 768 kHz, analog sound)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (CLOCK, LINE * LINES)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(ports);
        let start = n * LINES;
        self.main.blank = true;
        // 16V interrupts every 32 lines from line 16 to the last one shown.
        self.run(start + BLANK, true);
        self.main.blank = false;
        for part in 1..=7 {
            self.run(start + LINES - FIRST + 16 + part * 32, true);
        }
        self.main.sound.run_to((start + LINES) * LINE, CLOCK);
        if let Some(s) = screen {
            self.draw(s);
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.sound.mix(mixer);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.irq = false;
        self.main.nmi_on = false;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TANK", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.ram, m.ports, m.nmi_on, m.blank, m.irq, m.now, m.sound);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..0x800])
    }
}
