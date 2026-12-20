//! Sun Electronics' Arabian board.
//!
//! Port of MAME 0.289's `src/mame/sunelectronics/arabian.cpp` by Dan Boris (BSD-3-Clause). A Z80 at
//! 3 MHz draws two layers of 256x256 pixels through a blitter; the colours come from logic that
//! the video control latch, port A of the AY-3-8910, changes. An MB8841 reads the controls and
//! leaves them in the RAM that it shares with the Z80.

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_mb88xx::{Cpu as Mcu, Model};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use crate::kit::chips::Ay;
use crate::kit::{Board, Rgba, Screen, Shell, region, region_in, run_z80};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "arabian", family_name: "Sun Electronics Arabian", create };

/// Z80 cycles in a frame, and in one of the microcontroller's cycles (2 MHz over 6).
const FRAME: u64 = 50_000;
const MCU_CYCLE: u64 = 9;

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let graphics = region(set, "gfx1")?;
    let board = Arabian {
        cpu: crate::z80::power_on(),
        main: Main {
            rom: region_in(set, "maincpu")?,
            pictures: pictures(graphics),
            video: Box::new([0; 0x10000]),
            blitter: [0; 8],
            ports: [0; 2],
            irq: false,
            ay: Ay::ay38910(),
            control: 0,
            reset: false,
            mcu: Mcu::new(Model::Mb8841),
            shared: Shared {
                rom: region_in(set, "mcu")?,
                ram: Box::new([0; 0x800]),
                switches: [0; 6],
                o: 0,
                p: 0,
                r: [0; 4],
            },
        },
        colours: colours(),
        speed: 100,
    };
    let tags = ["IN0", "DSW1", "COM0", "COM1", "COM2", "COM3", "COM4", "COM5"];
    Shell::boxed(set, config, include_str!("arabian.tsv"), &tags, board)
}

/// The graphics ROMs' four pixels of each address, the leftmost first.
fn pictures(rom: &[u8]) -> Vec<[u8; 4]> {
    (0..0x4000)
        .map(|i| {
            let (a, b) = (rom[i], rom[0x4000 + i]);
            std::array::from_fn(|x| {
                let pair = |v: u8| v >> x & 1 | (v >> (x + 4) & 1) << 1;
                pair(a) | pair(b) << 2
            })
        })
        .collect()
}

/// The colour of each layer pair's byte (A in the lower half) for each state of the control
/// latch's upper five bits, as the board's gates make it.
fn colours() -> Vec<[Rgba; 256]> {
    (0..32u16)
        .map(|control| {
            std::array::from_fn(|pixel| {
                let i = control << 8 | pixel as u16;
                let on = |bit: u16| i >> bit & 1 != 0;
                let (show_a, show_b) = (on(12), on(11));
                let [half_b, half_g, half_r] = [10, 9, 8].map(|b| !on(b));
                let [az, ar, ag, ab] = [7, 6, 5, 4].map(on);
                let [bz, br, bg, bb] = [3, 2, 1, 0].map(on);
                let a = (az || ar || ag || ab) && show_a;
                let pick = |from_a: bool, from_b: bool| if a { from_a } else { show_b && from_b };
                let lit = |half: bool, c: bool| c && (half || !az);
                let (r_high, r_low) = (pick(ar, bz), pick(lit(half_r, ar), br));
                let (g_high, g_low) = (pick(ag, bb), pick(lit(half_g, ag), bg));
                let sum = |parts: [(bool, u8); 3]| {
                    parts.into_iter().map(|(on, v)| if on { v } else { 0 }).sum::<u8>()
                };
                [
                    sum([(r_high, 115), (r_low, 77), (r_high || r_low, 63)]),
                    sum([(g_high, 117), (g_low, 75), (g_high || g_low, 63)]),
                    sum([(ab, 192), (lit(half_b, ab), 63), (false, 0)]),
                    255,
                ]
            })
        })
        .collect()
}

/// What the microcontroller is wired to.
struct Shared {
    rom: Box<[u8; 0x800]>,
    ram: Box<[u8; 0x800]>,
    switches: [u8; 6],
    o: u8,
    p: u8,
    r: [u8; 4],
}

impl Shared {
    fn address(&self) -> usize {
        usize::from(self.p & 7) << 8 | usize::from(self.o)
    }
}

impl forge_mb88xx::Bus for Shared {
    fn program(&mut self, address: u16) -> u8 {
        self.rom[usize::from(address)]
    }

    fn read_k(&mut self, _at: u64) -> u8 {
        if self.r[0] & 1 == 0 {
            return self.ram[self.address()] & 15;
        }
        // A low line selects a row of switches.
        let low = !(self.r[2] << 4 | self.r[1]) & 0x3F;
        self.switches.get(low.trailing_zeros() as usize).map_or(15, |s| s & 15)
    }

    fn read_r(&mut self, n: usize, latch: u8, _at: u64) -> u8 {
        // The RAM is there: bit 2 of the first nibble.
        latch | if n == 0 { 4 } else { 0 }
    }

    fn write_r(&mut self, n: usize, value: u8, _at: u64) {
        if n == 0 && value & 2 == 0 {
            let at = self.address();
            self.ram[at] = 0xF0 | self.r[3];
        }
        self.r[n] = value;
    }

    fn write_o(&mut self, value: u8, _at: u64) {
        self.o = value;
    }

    fn write_p(&mut self, value: u8, _at: u64) {
        self.p = value;
    }
}

struct Main {
    rom: Box<[u8; 0x8000]>,
    pictures: Vec<[u8; 4]>,
    /// A byte a pixel, row after row: layer A in the upper half, B in the lower.
    video: Box<[u8; 0x10000]>,
    blitter: [u8; 8],
    ports: [u8; 2],
    irq: bool,
    ay: Ay,
    /// The AY's port A.
    control: u8,
    /// The microcontroller is held in reset.
    reset: bool,
    mcu: Mcu,
    shared: Shared,
}

impl Main {
    #[inline(always)]
    fn mcu_to(&mut self, at: u64) {
        let until = at / MCU_CYCLE;
        if self.reset {
            self.mcu.skip_to(until);
        } else if self.mcu.cycles() < until {
            self.mcu.run(&mut self.shared, until);
        }
    }

    fn blit(&mut self) {
        let b = self.blitter;
        let mut from = usize::from(u16::from_le_bytes([b[1], b[2]]));
        let (top, rows, columns) = (b[3], b[5], b[6]);
        let layer = if b[0] & 1 != 0 { 0xF0 } else { 0 } | if b[0] & 4 != 0 { 0x0F } else { 0 };
        for i in 0..=columns {
            let x = usize::from((b[4] << 2).wrapping_add(i.wrapping_mul(4)));
            for j in 0..=rows {
                let four = self.pictures.get(from & 0x7FFF).copied().unwrap_or([0; 4]);
                from += 1;
                let at = usize::from(top.wrapping_add(j)) << 8 | x;
                for (to, p) in self.video[at..at + 4].iter_mut().zip(four) {
                    if p != 8 {
                        *to = *to & !layer | (p * 0x11) & layer;
                    }
                }
            }
        }
    }

    fn video_write(&mut self, at: usize, value: u8) {
        let m = self.blitter[0];
        let at = (at & 0xFF) << 8 | (at >> 8) << 2 & 0xFF;
        for (x, to) in self.video[at..at + 4].iter_mut().enumerate() {
            let two = value >> x & 1 | (value >> (x + 4) & 1) << 1;
            for (bit, shift) in [(8, 0), (4, 2), (2, 4), (1, 6)] {
                if m & bit != 0 {
                    *to = *to & !(3 << shift) | two << shift;
                }
            }
        }
    }

    fn ay_write(&mut self, value: u8, at: u64) {
        self.ay.write(value, at / 2);
        if matches!(self.ay.latched(), 7 | 14 | 15) {
            self.control = self.ay.chip.port_a_out();
            // As inputs, the port's pins are pulled up.
            let out = self.ay.chip.read(7) & 0x80 != 0;
            let b = if out { self.ay.chip.port_b_out() } else { 0xFF };
            self.mcu_to(at);
            self.mcu.set_irq(b & 0x20 == 0);
            let reset = b & 0x10 == 0;
            if reset && !self.reset {
                self.mcu.reset();
            }
            self.reset = reset;
        }
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        if a < 0x8000 {
            return self.rom[a];
        }
        match address >> 8 {
            0xD0..=0xDF => {
                self.mcu_to(at);
                self.shared.ram[a & 0x7FF]
            }
            0xC0 | 0xC1 => self.ports[0],
            0xC2 | 0xC3 => self.ports[1],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address >> 12 {
            0xD => {
                self.mcu_to(at);
                self.shared.ram[a & 0x7FF] = value;
            }
            8..=0xB => self.video_write(a & 0x3FFF, value),
            0xE => {
                self.blitter[a & 7] = value;
                if a & 7 == 6 {
                    self.blit();
                }
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port >> 9 {
            0x64 => self.ay.address(value),
            0x65 => self.ay_write(value, at),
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

struct Arabian {
    cpu: Cpu,
    main: Main,
    colours: Vec<[Rgba; 256]>,
    speed: u64,
}

impl Board for Arabian {
    fn summary(&self) -> String {
        "Sun Electronics Arabian (Z80 at 3 MHz, MB8841, AY-3-8910)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (3_000_000, FRAME)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(&ports[..2]);
        self.main.shared.switches.copy_from_slice(&ports[2..]);
        self.main.irq |= n > 0;
        let end = (n + 1) * FRAME;
        run_z80("maincpu", &mut self.cpu, &mut self.main, end, self.speed);
        self.main.mcu_to(end);
        self.main.ay.run_to(end / 2);
        let Some(mut screen) = screen else { return };
        let pens = &self.colours[usize::from(self.main.control >> 3)];
        let flip = self.main.shared.r[0] & 8 != 0;
        for y in 0..234 {
            let from = if flip { 255 - (y + 11) } else { y + 11 };
            let row = &self.main.video[from << 8..][..256];
            let out = screen.row(y);
            if flip {
                for (to, &p) in out.iter_mut().zip(row.iter().rev()) {
                    *to = pens[usize::from(p)];
                }
            } else {
                for (to, &p) in out.iter_mut().zip(row) {
                    *to = pens[usize::from(p)];
                }
            }
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.ay.mix(mixer, 256);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.irq = false;
        self.main.ay.reset();
        self.main.mcu.reset();
        self.main.reset = false;
        self.main.control = 0;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ARAB", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.video, m.blitter, m.ports, m.irq, m.ay, m.control, m.reset);
            let s = &mut m.shared;
            state_all!(io, m.mcu, s.ram, s.switches, s.o, s.p, s.r);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.shared.ram[..])
    }
}
