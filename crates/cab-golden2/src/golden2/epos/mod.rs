//! Epos's Tristar 8000: Super Glob, Megadon and IGMO.
//!
//! Port of MAME 0.289's `src/mame/misc/epos.cpp` by Zsolt Vasvari (BSD-3-Clause). A Z80 at 2.75 MHz,
//! a bitmap of 272x236 dots of four bits, and an AY-3-8912.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};
pub use roms::ROM_SETS;

use crate::kit::chips::Ay;
use crate::kit::{Board, Rgba, Screen, Shell, region, region_in, run_z80};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "epos", family_name: "Epos Tristar 8000", create };

const CLOCK: u64 = 2_750_000;
/// The cycles in a frame: 258 lines of 352 dots, which starts with the 22 blank ones.
const FRAME: u64 = 176 * 258;
/// Bytes in a line of the bitmap.
const LINE: usize = 136;

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let prom = region(set, "proms")?;
    let board = Epos {
        cpu: crate::z80::power_on(),
        main: Main {
            rom: region_in(set, "maincpu")?,
            ram: Box::new([0; 0x800]),
            video: Box::new([0; 0x8000]),
            ports: [0; 4],
            coins: 0,
            latch: 0,
            bank: 0,
            irq: false,
            ay: Ay::ay38910(),
        },
        pens: std::array::from_fn(|i| {
            let on = |bit: u8, level: u8| if prom[i] >> bit & 1 != 0 { level } else { 0 };
            let three = |top: u8| on(top, 0x92) + on(top - 1, 0x4A) + on(top - 2, 0x23);
            [three(7), three(4), on(1, 0xAD) + on(0, 0x52), 255]
        }),
        speed: 100,
    };
    let tags = ["DSW", "SYSTEM", "INPUTS", "COIN"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

struct Main {
    rom: Box<[u8; 0x7800]>,
    ram: Box<[u8; 0x800]>,
    video: Box<[u8; 0x8000]>,
    ports: [u8; 4],
    /// The coin switch in the last frame, and the coins that the program has not cleared.
    coins: u8,
    latch: u8,
    bank: usize,
    irq: bool,
    ay: Ay,
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match a {
            0..0x7800 => self.rom[a],
            0x7800..0x8000 => self.ram[a & 0x7FF],
            _ => self.video[a & 0x7FFF],
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        match a {
            0..0x7800 => {}
            0x7800..0x8000 => self.ram[a & 0x7FF] = value,
            _ => self.video[a & 0x7FFF] = value,
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port as u8 {
            0 => self.ports[0],
            1 => self.ports[1] & !3 | self.latch,
            2 => self.ports[2],
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port as u8 {
            1 => self.bank = usize::from(value << 1 & 0x10),
            2 => self.ay.write(value, at / 4),
            3 => self.latch = 0,
            6 => self.ay.address(value),
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq = false;
        0xFF
    }
}

struct Epos {
    cpu: Cpu,
    main: Main,
    pens: [Rgba; 32],
    speed: u64,
}

impl Board for Epos {
    fn summary(&self) -> String {
        "Epos Tristar 8000 (Z80 at 2.75 MHz, AY-3-8912)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (CLOCK, FRAME)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        let m = &mut self.main;
        m.ports.copy_from_slice(ports);
        let coins = ports[3] & 1;
        m.latch |= coins & !m.coins;
        m.coins = coins;
        m.irq |= n > 0;
        let end = (n + 1) * FRAME;
        run_z80("maincpu", &mut self.cpu, m, end, self.speed);
        m.ay.run_to(end / 4);
        if let Some(mut s) = screen {
            for (y, line) in m.video.as_chunks::<LINE>().0.iter().take(236).enumerate() {
                for (two, &v) in s.row(y).as_chunks_mut::<2>().0.iter_mut().zip(line) {
                    *two = [v & 15, v >> 4].map(|c| self.pens[m.bank | usize::from(c)]);
                }
            }
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.ay.mix(mixer, 512);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.irq = false;
        self.main.bank = 0;
        self.main.ay.reset();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"EPOS", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.ram, m.video, m.ports, m.coins, m.latch, m.bank, m.irq);
            m.ay.state(io);
            m.bank &= 0x10;
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }
}
