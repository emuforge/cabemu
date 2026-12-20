//! Sun Electronics' TVG-1 board: Kangaroo and Funky Fish.
//!
//! Port of MAME 0.289's `src/mame/sunelectronics/kangaroo.cpp` by Ville Laitinen and Aaron Giles
//! (BSD-3-Clause). A Z80 at 2.5 MHz draws two layers of 256x256 pixels through a blitter; another
//! plays an AY-3-8910. The second half of each pixel can be darkened by a mask for each layer.
//! Kangaroo's MB8841 times the ape and answers the program through a nibble.

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_mb88xx::{Cpu as Mcu, Model};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use crate::kit::chips::Ay;
use crate::kit::gfx::BGR3;
use crate::kit::{Board, Rgba, Screen, Shell, region, region_in, run_z80};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "kangaroo", family_name: "Sun Electronics TVG-1", create };

/// Z80 cycles in a line, and lines in a frame, which starts at line 248.
const LINE: u64 = 160;
const LINES: u64 = 260;
const FRAME: u64 = LINE * LINES;
const FIRST: u64 = 248;

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let mcu = match set.region("mcu") {
        Some(rom) if rom.iter().any(|&b| b != 0) => Some(Protection {
            cpu: Mcu::new(Model::Mb8841),
            port: Security {
                rom: rom.to_vec(),
                table: region_in(set, "prot")?,
                address: 0,
                r: [0; 4],
                sent: 0,
                nmi: false,
            },
        }),
        _ => None,
    };
    let mut tiles = vec![[0; 2]; 0x2000];
    let blitter = region(set, "blitter")?;
    for (i, t) in tiles.iter_mut().enumerate() {
        *t = [blitter[i], blitter[0x2000 + i]];
    }
    let board = Kangaroo {
        cpu: crate::z80::power_on(),
        sound: crate::z80::power_on(),
        main: Main {
            rom: region_in(set, "maincpu")?,
            pictures: blitter.to_vec(),
            tiles,
            ram: Box::new([0; 0x400]),
            video: Box::new([0; 0x4000]),
            control: [0; 16],
            bank: 0x2000,
            ports: [0; 4],
            irq: false,
            mcu,
            audio: Audio {
                rom: region_in(set, "audiocpu")?,
                ram: Box::new([0; 0x400]),
                latch: 0,
                irq: false,
                ay: Ay::ay38910(),
            },
        },
        speed: 100,
    };
    Shell::boxed(set, config, include_str!("kangaroo.tsv"), &["IN0", "IN1", "IN2", "DSW0"], board)
}

struct Protection {
    cpu: Mcu,
    port: Security,
}

/// What the microcontroller is wired to.
struct Security {
    rom: Vec<u8>,
    /// A ROM that the chip reads a nibble at a time.
    table: Box<[u8; 0x800]>,
    address: u16,
    r: [u8; 4],
    /// The nibble that the main CPU wrote last.
    sent: u8,
    /// A rising edge of the main CPU's NMI that it has not seen.
    nmi: bool,
}

impl forge_mb88xx::Bus for Security {
    fn program(&mut self, address: u16) -> u8 {
        self.rom[usize::from(address)]
    }

    fn read_k(&mut self, _at: u64) -> u8 {
        let mut k = 0xF;
        if self.r[2] & 1 != 0 {
            k &= self.sent;
        }
        if self.r[3] & 1 == 0 {
            k &= self.table[usize::from(self.address)];
        }
        k
    }

    fn write_o(&mut self, value: u8, _at: u64) {
        self.address = self.address & 0x100 | u16::from(value);
    }

    fn write_r(&mut self, n: usize, value: u8, _at: u64) {
        if n == 3 {
            self.nmi |= value & 8 != 0 && self.r[3] & 8 == 0;
            self.address = self.address & 0xFF | u16::from(value >> 1 & 1) << 8;
        }
        self.r[n] = value;
    }
}

impl Protection {
    fn run_to(&mut self, at: u64) {
        self.cpu.run(&mut self.port, at / forge_mb88xx::CLOCKS_PER_CYCLE);
    }
}

/// The sound CPU's bus.
struct Audio {
    rom: Box<[u8; 0x1000]>,
    ram: Box<[u8; 0x400]>,
    latch: u8,
    irq: bool,
    ay: Ay,
}

impl Bus for Audio {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address >> 12 {
            0 => self.rom[a],
            4 => self.ram[a & 0x3FF],
            6 => self.latch,
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address >> 12 {
            4 => self.ram[usize::from(address & 0x3FF)] = value,
            7 => self.ay.write(value, at / 2),
            8 => self.ay.address(value),
            _ => {}
        }
    }

    // The memory map answers I/O cycles too.
    fn input(&mut self, port: u16, at: u64) -> u8 {
        self.read(port, at)
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        self.write(port, value, at);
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

/// The main CPU's bus.
struct Main {
    rom: Box<[u8; 0x6000]>,
    /// The blitter's ROMs as the CPU reads them, and as the blitter does: a byte for each layer
    /// pair of planes.
    pictures: Vec<u8>,
    tiles: Vec<[u8; 2]>,
    ram: Box<[u8; 0x400]>,
    /// Four pixels a word, row after row: a byte a pixel, layer A in its lower half and B in its
    /// upper.
    video: Box<[u32; 0x4000]>,
    control: [u8; 16],
    bank: usize,
    ports: [u8; 4],
    irq: bool,
    mcu: Option<Protection>,
    audio: Audio,
}

/// Four pixels of two bits each, `DCBADCBA`, in every plane pair of a word.
const SPREAD: [u32; 256] = {
    let mut out = [0; 256];
    let mut d = 0;
    while d < 256 {
        let mut bit = 0;
        while bit < 4 {
            if d >> bit & 1 != 0 {
                out[d] |= 0x55 << (bit * 8);
            }
            if d >> (bit + 4) & 1 != 0 {
                out[d] |= 0xAA << (bit * 8);
            }
            bit += 1;
        }
        d += 1;
    }
    out
};

/// The plane pairs that the bank select latch lets be written.
const PLANES: [u32; 16] = {
    let mut out = [0; 16];
    let mut m = 0;
    while m < 16 {
        if m & 8 != 0 {
            out[m] |= 0x3030_3030;
        }
        if m & 4 != 0 {
            out[m] |= 0xC0C0_C0C0;
        }
        if m & 2 != 0 {
            out[m] |= 0x0303_0303;
        }
        if m & 1 != 0 {
            out[m] |= 0x0C0C_0C0C;
        }
        m += 1;
    }
    out
};

impl Main {
    #[inline(always)]
    fn video_write(&mut self, at: usize, value: u8, planes: u32) {
        let w = &mut self.video[(at & 0xFF) << 6 | at >> 8 & 0x3F];
        *w = *w & !planes | SPREAD[usize::from(value)] & planes;
    }

    fn blit(&mut self) {
        let c = self.control;
        let mut from = usize::from(u16::from_le_bytes([c[0], c[1]]));
        let mut to = usize::from(u16::from_le_bytes([c[2], c[3]]));
        // While the blitter runs, both planes of a layer are selected when either is.
        let mut mask = usize::from(c[8] & 15);
        for pair in [0x0C, 0x03] {
            if mask & pair != 0 {
                mask |= pair;
            }
        }
        let (even, odd) = (PLANES[mask & 5], PLANES[mask & 10]);
        for _ in 0..=c[5] {
            for x in 0..=usize::from(c[4]) {
                let [a, b] = self.tiles[from & 0x1FFF];
                from += 1;
                self.video_write(to + x, a, even);
                self.video_write(to + x, b, odd);
            }
            to += 256;
        }
    }

    fn control_write(&mut self, reg: usize, value: u8) {
        self.control[reg] = value;
        match reg {
            5 => self.blit(),
            8 => self.bank = if value & 5 != 0 { 0 } else { 0x2000 },
            _ => {}
        }
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        if a < 0x6000 {
            return self.rom[a];
        }
        match address >> 8 {
            0xE0..=0xE3 => self.ram[a & 0x3FF],
            0xC0..=0xDF => self.pictures[self.bank + (a & 0x1FFF)],
            0xE4..=0xE7 => self.ports[3],
            0xEC => self.ports[0],
            0xED => self.ports[1],
            0xEE => self.ports[2],
            0xEF => self.mcu.as_mut().map_or(0, |m| {
                m.run_to(at);
                m.port.r[0]
            }),
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address >> 8 {
            0xE0..=0xE3 => self.ram[a & 0x3FF] = value,
            0x80..=0xBF => {
                let planes = PLANES[usize::from(self.control[8] & 15)];
                self.video_write(a & 0x3FFF, value, planes);
            }
            0xE8..=0xEB if a & 15 < 11 => self.control_write(a & 15, value),
            0xEC => self.audio.latch = value,
            0xEF => {
                if let Some(m) = &mut self.mcu {
                    m.run_to(at);
                    m.port.sent = value & 15;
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

    fn nmi(&mut self, at: u64) -> bool {
        self.mcu.as_mut().is_some_and(|m| {
            m.run_to(at);
            std::mem::take(&mut m.port.nmi)
        })
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.mcu.is_some() { at + forge_mb88xx::CLOCKS_PER_CYCLE } else { u64::MAX }
    }
}

struct Kangaroo {
    cpu: Cpu,
    sound: Cpu,
    main: Main,
    speed: u64,
}

impl Kangaroo {
    /// Both halves of a pixel for each pair of layer A's (lower half) and B's colours.
    fn mixes(&self) -> [[Rgba; 2]; 256] {
        let c = &self.main.control;
        let (mask_a, mask_b) = (c[10] >> 3 & 5, c[10] & 7);
        let (show_a, show_b) = (c[9] & 8 != 0, c[9] & 4 != 0);
        let (over_a, over_b) = (c[9] & 2 == 0, c[9] & 1 == 0);
        std::array::from_fn(|i| {
            let (a, b) = (i as u8 & 15, i as u8 >> 4);
            // Colours without the Z bit are masked in the second half.
            let dark = |v: u8, mask: u8| if v & 8 == 0 { v & mask } else { v };
            let (mut first, mut second) = (0, 0);
            if show_a && (over_a || b == 0) {
                first |= a;
                second |= dark(a, mask_a);
            }
            if show_b && (over_b || a == 0) {
                first |= b;
                second |= dark(b, mask_b);
            }
            [BGR3[usize::from(first & 7)], BGR3[usize::from(second & 7)]]
        })
    }

    fn draw_line(&self, y: usize, mixes: &[[Rgba; 2]; 256], out: &mut [Rgba]) {
        let m = &self.main;
        let flip = |bit: u8| if m.control[9] & bit != 0 { 0xFF } else { 0 };
        let (flip_a, flip_b) = (flip(0x20), flip(0x10));
        let scroll_x = usize::from(m.control[7]);
        let row_a = (usize::from(m.control[6]) + (y ^ flip_a)) & 0xFF;
        let row_b = y ^ flip_b;
        let row = |y: usize| &m.video[y * 64..][..64];
        let (row_a, row_b) = (row(row_a), row(row_b));
        for (x, two) in out.as_chunks_mut::<2>().0.iter_mut().enumerate() {
            let xa = (scroll_x + (x ^ flip_a)) & 0xFF;
            let xb = (x ^ flip_b) & 0xFF;
            let a = (row_a[xa >> 2] >> ((xa & 3) * 8)) as u8 & 0x0F;
            let b = (row_b[xb >> 2] >> ((xb & 3) * 8)) as u8 & 0xF0;
            *two = mixes[usize::from(a | b)];
        }
    }

    fn run(&mut self, until: u64) {
        run_z80("maincpu", &mut self.cpu, &mut self.main, until, self.speed);
        crate::trace::run_z80_as("audiocpu", &mut self.sound, &mut self.main.audio, until);
    }
}

impl Board for Kangaroo {
    fn summary(&self) -> String {
        "Sun Electronics TVG-1 (2x Z80 at 2.5 MHz, MB8841, AY-3-8910)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (2_500_000, FRAME)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], mut screen: Option<Screen<'_>>) {
        self.main.ports.copy_from_slice(ports);
        let start = n * FRAME;
        for line in 0..LINES {
            self.run(start + line * LINE);
            if line == 0 && n > 0 {
                self.main.irq = true;
                self.main.audio.irq = true;
            }
            let y = (FIRST + line) % LINES;
            if let Some(s) = &mut screen
                && (8..248).contains(&y)
            {
                let mixes = self.mixes();
                self.draw_line(y as usize, &mixes, s.row(y as usize - 8));
            }
        }
        self.run(start + FRAME);
        self.main.audio.ay.run_to((start + FRAME) / 2);
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        self.main.audio.ay.mix(mixer, 256);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.sound.reset();
        self.main.irq = false;
        self.main.audio.irq = false;
        self.main.audio.ay.reset();
        if let Some(m) = &mut self.main.mcu {
            m.cpu.reset();
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KANG", 1, |io, _| {
            self.cpu.state(io);
            self.sound.state(io);
            let m = &mut self.main;
            state_all!(io, m.ram, m.video, m.control, m.bank, m.ports, m.irq);
            let a = &mut m.audio;
            state_all!(io, a.ram, a.latch, a.irq, a.ay);
            if let Some(p) = &mut m.mcu {
                state_all!(io, p.cpu, p.port.address, p.port.r, p.port.sent, p.port.nmi);
            }
            if m.bank > 0x2000 {
                io.fail("the blitter's bank");
            }
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }
}
