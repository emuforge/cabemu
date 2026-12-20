//! Beezer, by Pacific Polytechnical for Tong Electronic.
//!
//! Port of MAME 0.289's `src/mame/misc/beezer.cpp`, `src/devices/sound/mm5837.h` and `dac76.cpp` by
//! Mathis Rosenhauer and Dirk Best (BSD-3-Clause). A 6809 at 1 MHz with a bitmap of 288x240 dots of
//! four bits that lies on its side, a ROM bank for each kind of work, and a 6522 that talks to the
//! sound board and reads the ball's two counters of four bits.

mod ptm;
mod roms;
mod sound;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_m6809::{Bus, Cpu};
use forge_mos6522::Via;
use forge_state::{StateIo, Stateful};
pub use roms::ROM_SETS;
use sound::Sound;

use crate::kit::{BLACK, Board, Rgba, Screen, Shell, region_in};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "beezer", family_name: "Beezer", create };

const CLOCK: u64 = 1_000_000;
/// Cycles in a line, and lines in a frame, which starts at line 240 with the 20 blank ones.
const LINE: u64 = 64;
const LINES: u64 = 260;
const FIRST: u64 = 240;
/// The ball's steps that one read can tell apart.
const MOST: i32 = 7;

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut board = Beezer {
        cpu: Cpu::new(),
        main: Main {
            fixed: region_in(set, "maincpu")?,
            banks: region_in(set, "banked")?,
            ram: vec![0; 0xC000],
            via: Via::new(),
            bank: 0,
            pens: [BLACK; 16],
            ports: [0; 3],
            ball: [15; 2],
            line: 0,
            at: 0,
            sound: Sound::new(region_in(set, "audiocpu")?),
        },
        rolls: [0.0; 2],
        speed: 100,
    };
    board.cpu.reset(&mut board.main);
    let tags = ["IN0", "DSWA", "DSWB"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

struct Main {
    fixed: Box<[u8; 0x3000]>,
    /// Seven banks of two halves of 4 KiB.
    banks: Box<[u8; 0xE000]>,
    /// The bitmap, whose hidden parts are the work RAM.
    ram: Vec<u8>,
    via: Via,
    bank: u8,
    pens: [Rgba; 16],
    ports: [u8; 3],
    ball: [u8; 2],
    line: u64,
    /// The cycle of the instruction that runs.
    at: u64,
    sound: Sound,
}

impl Main {
    /// The 6522's lines reach the sound board, and its answer comes back.
    fn follow(&mut self) {
        self.sound.lines(self.via.cb2(), true);
        self.via.set_cb1(self.sound.answer());
    }

    fn via_write(&mut self, register: u8, value: u8) {
        self.sound.run_to(self.at);
        self.via.write(register, value);
        match register {
            1 | 3 | 15 => {
                let a = self.via.port_a();
                self.sound.run(a & 8 != 0);
                if a & 4 == 0 {
                    let byte = match a & 3 {
                        0 => self.ports[0],
                        1 => self.ball[0] & 15 | self.ball[1] << 4,
                        2 => self.ports[2],
                        _ => self.ports[1],
                    };
                    self.sound.set_bus(byte);
                }
            }
            0 | 2 => {
                let byte = self.via.port_b();
                self.sound.set_bus(byte);
            }
            _ => {}
        }
        self.follow();
    }

    fn via_read(&mut self, register: u8) -> u8 {
        self.sound.run_to(self.at);
        let turned = self.bank >> 3 & 1 << 2 | self.bank >> 4 & 1 << 1 | self.bank >> 5 & 1;
        self.via.set_port_a(0x1F | turned << 5);
        self.via.set_port_b(self.sound.bus());
        let value = self.via.read(register);
        self.follow();
        value
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16) -> u8 {
        let a = usize::from(address);
        match a >> 12 {
            0..12 => self.ram[a],
            12 => match self.bank & 7 {
                0 => match a >> 9 & 7 {
                    5 => (self.line & 0xFC) as u8,
                    7 => self.via_read(address as u8 & 15),
                    _ => 0,
                },
                n => {
                    let half = usize::from(self.bank >> 3 & 1) << 12;
                    self.banks[(usize::from(n) - 1) << 13 | half | a & 0xFFF]
                }
            },
            _ => self.fixed[a - 0xD000],
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8) {
        let a = usize::from(address);
        match a >> 12 {
            0..12 => self.ram[a] = value,
            12 if self.bank & 7 == 0 => match a >> 9 & 7 {
                4 => self.pens[a & 15] = pen(value),
                7 => self.via_write(address as u8 & 15, value),
                _ => {}
            },
            13 => self.bank = value & 0x3F,
            _ => {}
        }
    }
}

/// 1.2k, 560 and 330 ohms, or the last two for blue, with 150 to the supply and 680 to ground.
fn pen(value: u8) -> Rgba {
    let on = |bit: u8, level: f32| if value >> bit & 1 != 0 { level } else { 0.0 };
    let r = on(0, 74.56) + on(1, 84.03) + on(2, 96.41);
    let g = on(3, 74.56) + on(4, 84.03) + on(5, 96.41);
    let b = on(6, 89.44) + on(7, 102.61);
    [r.round() as u8, g.round() as u8, b.round() as u8, 255]
}

struct Beezer {
    cpu: Cpu,
    main: Main,
    /// What the ball has still to turn, across and up.
    rolls: [f32; 2],
    speed: u64,
}

impl Beezer {
    fn run(&mut self, until: u64) {
        while self.main.at < until {
            self.cpu.set_irq(self.main.via.irq());
            let ran = self.cpu.step(&mut self.main);
            self.main.via.tick(ran);
            self.main.at += u64::from(ran);
        }
    }

    fn turn(&mut self, i: &FrameInput) {
        let pad = i.pads[0];
        let way =
            |less: u16, more: u16| f32::from(i8::from(pad.has(more)) - i8::from(pad.has(less)));
        let push = [
            (i.axes[0][0], way(ArcadePad::LEFT, ArcadePad::RIGHT), i.pointer.dx),
            (i.axes[0][1], way(ArcadePad::DOWN, ArcadePad::UP), -i.pointer.dy),
        ];
        for (n, (axis, held, moved)) in push.into_iter().enumerate() {
            let axis = f32::from(axis) / 32_767.0;
            let stick = if axis.abs() < 0.1 { 0.0 } else { axis };
            let r = &mut self.rolls[n];
            *r = (*r + (stick + held).clamp(-1.0, 1.0) * 4.0 + moved * 300.0).clamp(-30.0, 30.0);
            let now = (*r as i32).clamp(-MOST, MOST);
            *r -= now as f32;
            self.main.ball[n] = ((i32::from(self.main.ball[n]) - now) & 15) as u8;
        }
    }
}

impl Board for Beezer {
    fn summary(&self) -> String {
        "Beezer (2x 6809 at 1 MHz, 2x 6522, 6840, DAC-76)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (CLOCK, LINE * LINES)
    }

    fn frame(&mut self, n: u64, i: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(ports);
        self.turn(i);
        let start = n * LINE * LINES;
        for line in 0..LINES {
            let now = (FIRST + line) % LINES;
            self.main.line = now;
            self.main.via.set_ca2(now & 32 != 0);
            self.cpu.set_firq(now == FIRST && n > 0);
            let end = start + (line + 1) * LINE;
            if self.speed == 100 {
                self.run(end);
            } else {
                let from = self.main.at;
                self.run(from + end.saturating_sub(from) * self.speed / 100);
                self.main.at = end;
            }
            let at = self.main.at;
            self.main.sound.run_to(at);
            self.main.follow();
        }
        if let Some(mut s) = screen {
            for y in 0..240 {
                for (two, column) in s.row(y).as_chunks_mut::<2>().0.iter_mut().zip(8..) {
                    let v = self.main.ram[column << 8 | y];
                    *two = [v >> 4, v & 15].map(|c| self.main.pens[usize::from(c)]);
                }
            }
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.sound.mix(mixer);
    }

    fn reset(&mut self) {
        self.main.bank = 0;
        self.main.via.reset();
        self.main.sound.run(false);
        self.cpu.reset(&mut self.main);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BEEZ", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.ram, m.via, m.bank, m.pens, m.ports, m.ball, m.line, m.at);
            state_all!(io, m.sound, self.rolls);
            m.bank &= 0x3F;
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..0x800])
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![("Left stick, D-pad", "fly"), ("Mouse, finger", "fly that way")]
    }
}
