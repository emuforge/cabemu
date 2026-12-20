//! Sun Electronics' TVX boards: Route 16, Speak & Rescue and Stratovox. Two Z80s at 2.5 MHz with a
//! bitmap each, 1 KiB between them, an AY-3-8910 and, on the speaking games, an SN76477 and a DAC
//! that the second CPU plays speech through. From `sunelectronics/route16.cpp` (MAME 0.289,
//! BSD-3-Clause, Zsolt Vasvari).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::shared::gfx::{Bitmap, Clip};
use super::shared::inputs::{Dips, Inputs, PORTS};
use super::shared::machine::{Board, Frame, Machine};
use super::shared::roms::{name_in, take};
use super::shared::sn76477::{Parts, RATE as SN_RATE, Sn76477};
use super::shared::sound::Ay;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput};

/// The board's identifier.
pub const DRIVER_ID: &str = "sun_route16";
/// Both CPUs' clock: 10 MHz / 4.
const CLOCK: u64 = 2_500_000;
const AY: u64 = CLOCK / 2;
/// Pixels a second (10 MHz / 2) over those of a frame.
pub const RATE: (u64, u64) = (5_000_000, 320 * 260);

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Sun Electronics TVX", create };

/// The board's sets.
pub static SETS: &[&RomSetDesc] = &[
    &super::route16_roms::ROUTE16,
    &super::route16_roms::ROUTE16A,
    &super::route16_roms::SPEAKRES,
    &super::route16_roms::STRATVOX,
];

const PORT_TABLE: &str = include_str!("route16_ports.tsv");
const TAGS: [&str; 3] = ["DSW", "P1", "P2"];

/// Parts of a sample of the speech's stream in which the DAC's time is counted.
const FINE: u64 = 64;

/// What speaks: the DAC behind the second CPU, and the SN76477 that the AY-3-8910's port A drives.
struct Voice {
    sn: Sn76477,
    dac: u8,
    /// The DAC's level summed over the sample that is being made.
    sum: i64,
    /// Time in parts of a sample, and the samples made.
    at: u64,
    made: u64,
    out: Vec<i16>,
    stream: Stream,
}

forge_state::state_struct!(Voice { sn, dac, sum, at, made, stream } skip { out });

const PARTS: Parts = Parts {
    noise_clock_res: 47e3,
    noise_filter_res: 150e3,
    noise_filter_cap: 0.001e-6,
    decay_res: 3.3e6,
    attack_decay_cap: 1e-6,
    attack_res: 4.7e3,
    amplitude_res: 200e3,
    feedback_res: 55e3,
    vco_voltage: 5.0 * 2.0 / 12.0,
    vco_cap: 0.022e-6,
    vco_res: 100e3,
    pitch_voltage: 5.0,
    slf_res: 75e3,
    slf_cap: 1e-6,
    one_shot_cap: 2.2e-6,
    one_shot_res: 4.7e3,
    vco_mode: false,
    mixer: 0,
    envelope: 0,
};

impl Voice {
    fn new() -> Self {
        Self {
            sn: Sn76477::new(PARTS, true),
            dac: 0x80,
            sum: 0,
            at: 0,
            made: 0,
            out: Vec::with_capacity(1024),
            stream: Stream::new(SN_RATE, DEFAULT_SAMPLE_RATE),
        }
    }

    /// Goes on to part `at` of the stream's samples.
    fn run_to(&mut self, at: u64) {
        let level = i64::from(self.dac) - 0x80;
        while self.at < at {
            let until = ((self.made + 1) * FINE).min(at);
            self.sum += level * (until - self.at) as i64;
            self.at = until;
            if until == (self.made + 1) * FINE {
                // The DAC's whole range is a quarter of the output's, and the SN76477 half of it.
                let dac = self.sum as f64 / (FINE as f64 * 128.0) * 0.25;
                let v = self.sn.sample() * 0.5 + dac;
                self.out.push((v * 32_767.0).clamp(-32_768.0, 32_767.0) as i16);
                self.sum = 0;
                self.made += 1;
            }
        }
    }

    /// The AY-3-8910's port A, whose bits are the SN76477's logic inputs.
    fn control(&mut self, v: u8, at: u64) {
        self.run_to(at);
        self.sn.inhibit(v & 1 != 0);
        self.sn.parts.vco_mode = v & 2 != 0;
        self.sn.parts.envelope = v >> 2 & 3;
        self.sn.parts.mixer = v >> 4 & 7;
    }
}

struct Ram {
    shared: Box<[u8; 0x400]>,
    bitmaps: [Box<[u8; 0x4000]>; 2],
    colors: [u8; 2],
    flip: bool,
    irq: bool,
    protection: u8,
    /// When the volume controls' ramp was last started.
    ramp: u64,
}

forge_state::state_struct!(Ram { shared, bitmaps, colors, flip, irq, protection, ramp });

impl Ram {
    fn new() -> Self {
        Self {
            shared: Box::new([0; 0x400]),
            bitmaps: [Box::new([0; 0x4000]), Box::new([0; 0x4000])],
            colors: [0; 2],
            flip: false,
            irq: false,
            protection: 0,
            ramp: 0,
        }
    }
}

struct First<'a> {
    rom: &'a [u8],
    ram: &'a mut Ram,
    ay: &'a mut Ay,
    voice: Option<&'a mut Voice>,
    /// Speak & Rescue reads its volume controls.
    reads_volume: bool,
    ports: &'a [u8; PORTS],
    frame: Frame,
}

impl Bus for First<'_> {
    #[inline]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0x3000 | 0x3001 if self.voice.is_none() => {
                // Never read while the checks of the board's MB8841 are patched out.
                self.ram.protection = self.ram.protection.wrapping_add(1);
                1 << (self.ram.protection >> 1 & 7)
            }
            0x0000..=0x3FFF => self.rom[a],
            0x4000..=0x43FF => self.ram.shared[a & 0x3FF],
            0x8000..=0xBFFF => self.ram.bitmaps[0][a & 0x3FFF],
            0x4800 => self.ports[0],
            0x5000 => self.ports[1],
            0x5800 => self.ports[2],
            0x6000 if self.reads_volume => {
                // Each control stops the ramp after its own time; MAME's guess at the circuit,
                // with the times that the game's own test wants.
                let us = at.saturating_sub(self.ram.ramp) * 1_000_000 / CLOCK;
                !((u8::from(us > 0x3000) * 5) | (u8::from(us > 0x2000) * 2))
            }
            _ => 0,
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0x4000..=0x43FF => self.ram.shared[a & 0x3FF] = value,
            0x8000..=0xBFFF => self.ram.bitmaps[0][a & 0x3FFF] = value,
            0x4800 => self.ram.colors[0] = value & 0x1F,
            0x5000 => {
                self.ram.colors[1] = value & 0x1F;
                self.ram.flip = value & 0x20 != 0;
            }
            0x5800 => self.ram.ramp = at,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        if port & 0x100 != 0 {
            self.ay.latch = value;
            return 0;
        }
        self.ay.write(value, self.frame.on_chip(at, CLOCK, AY));
        if self.ay.latch & 15 == 14
            && let Some(voice) = &mut self.voice
        {
            voice.control(value, self.frame.on_chip(at, CLOCK, SN_RATE * FINE));
        }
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

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.ram.irq = false;
        0xFF
    }
}

struct Second<'a> {
    rom: &'a [u8],
    ram: &'a mut Ram,
    voice: Option<&'a mut Voice>,
    frame: Frame,
}

impl Bus for Second<'_> {
    #[inline]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0x0000..=0x1FFF => self.rom[a],
            0x4000..=0x43FF => self.ram.shared[a & 0x3FF],
            0x8000..=0xBFFF => self.ram.bitmaps[1][a & 0x3FFF],
            _ => 0,
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0x4000..=0x43FF => self.ram.shared[a & 0x3FF] = value,
            0x8000..=0xBFFF => self.ram.bitmaps[1][a & 0x3FFF] = value,
            0x2800 => {
                if let Some(voice) = &mut self.voice {
                    voice.run_to(self.frame.on_chip(at, CLOCK, SN_RATE * FINE));
                    // The highest bit comes from its flip-flop's inverted output.
                    voice.dac = value ^ 0x80;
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
    fn int(&mut self, _at: u64) -> bool {
        false
    }

    #[inline]
    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }
}

struct Route16 {
    speaks: bool,
    reads_volume: bool,
    rom: Vec<u8>,
    second_rom: Vec<u8>,
    prom: Vec<u8>,
    palette: Vec<[u8; 4]>,
    cpu: Cpu,
    second: Cpu,
    ram: Ram,
    ay: Ay,
    voice: Option<Voice>,
}

type Patch = (usize, &'static [u8]);

/// What MAME changes in Route 16's program to pass the checks of its MB8841, whose ROM is not
/// dumped: the address and the bytes.
const PATCHES: [(&str, [Patch; 4]); 2] = [
    (
        "route16",
        [(0x105, &[0, 0, 0]), (0x731, &[0, 0, 0]), (0x0E9, &[0x3A]), (0x747, &[0xC3, 0x56, 0x07])],
    ),
    (
        "route16a",
        [(0x105, &[0, 0, 0]), (0x72A, &[0, 0, 0]), (0x0E9, &[0x3A]), (0x754, &[0xC3, 0x63, 0x07])],
    ),
];

impl Route16 {
    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let name = name_in(set, SETS);
        let speaks = matches!(name, "speakres" | "stratvox");
        let mut rom = take(set, "cpu1")?;
        for (_, patches) in PATCHES.iter().filter(|p| p.0 == name) {
            for &(at, bytes) in patches {
                rom[at..at + bytes.len()].copy_from_slice(bytes);
            }
        }
        Ok(Self {
            speaks,
            reads_volume: name == "speakres",
            rom,
            second_rom: take(set, "cpu2")?,
            prom: take(set, "proms")?,
            palette: (0..8u8)
                .map(|i| {
                    let of = |b: u8| if i >> b & 1 != 0 { 0xFF } else { 0 };
                    [of(0), of(1), of(2), 0xFF]
                })
                .collect(),
            cpu: crate::z80::power_on(),
            second: crate::z80::power_on(),
            ram: Ram::new(),
            ay: Ay::new(AY, 0.5),
            voice: speaks.then(Voice::new),
        })
    }

    /// The colour of a pixel with two bits from each bitmap (the first one's in bits 0 and 1).
    fn color(&self, bits: usize) -> u16 {
        let (first, second) = (bits & 3, bits >> 2);
        let [c1, c2] = self.ram.colors.map(usize::from);
        let (a7, b7) = if self.speaks {
            // The second PROM sees whether the first bitmap shows anything here.
            (0, usize::from(first != 0) << 7)
        } else {
            (c1 << 6 & 0x80, c2 << 6 & 0x80)
        };
        let a = self.prom[a7 | c1 << 2 | first];
        let b = self.prom[0x100 | b7 | c2 << 2 | second];
        u16::from((a | b) & 7)
    }
}

impl Board for Route16 {
    fn summary(&self) -> String {
        let more = if self.speaks { ", SN76477, DAC speech" } else { "" };
        format!("Sun TVX: 2x Z80 at 2.5 MHz, AY-3-8910{more}")
    }

    fn run(&mut self, frame: Frame, ports: &[u8; PORTS], _pads: &FrameInput) {
        if frame.index > 0 {
            self.ram.irq = true;
        }
        let (_, end) = frame.cycles(CLOCK);
        // The CPUs talk through the shared RAM, so the one that is behind always goes on.
        while self.cpu.cycles() < end {
            let mut bus = First {
                rom: &self.rom,
                ram: &mut self.ram,
                ay: &mut self.ay,
                voice: self.voice.as_mut(),
                reads_volume: self.reads_volume,
                ports,
                frame,
            };
            crate::trace::run_z80_as(
                "cpu1",
                &mut self.cpu,
                &mut bus,
                (self.second.cycles() + 1).min(end),
            );
            let mut bus = Second {
                rom: &self.second_rom,
                ram: &mut self.ram,
                voice: self.voice.as_mut(),
                frame,
            };
            crate::trace::run_z80_as("cpu2", &mut self.second, &mut bus, self.cpu.cycles());
        }
    }

    fn mix(&mut self, frame: Frame, mixer: &mut AudioMixer) {
        self.ay.finish(frame.chip_end(AY), mixer);
        if let Some(v) = &mut self.voice {
            // The second CPU may be an instruction ahead.
            v.run_to(frame.chip_end(SN_RATE * FINE));
            v.stream.push(v.out.drain(..));
            mixer.mix_stream(&mut v.stream, 65_536);
        }
    }

    fn draw(&mut self, bitmap: &mut Bitmap) {
        let colors: [u16; 16] = std::array::from_fn(|i| self.color(i));
        let [first, second] = &self.ram.bitmaps;
        for y in bitmap.clip.y0 as usize..=bitmap.clip.y1 as usize {
            let (a, b) = (&first[y * 64..][..64], &second[y * 64..][..64]);
            for (out, (&a, &b)) in
                bitmap.row(y).as_chunks_mut::<4>().0.iter_mut().zip(a.iter().zip(b))
            {
                for (i, pen) in out.iter_mut().enumerate() {
                    let of = |v: u8| usize::from(v >> i & 1 | (v >> i >> 3) & 2);
                    *pen = colors[of(a) | of(b) << 2];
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
        self.ay = Ay::new(AY, 0.5);
        self.voice = self.speaks.then(Voice::new);
    }

    fn set_speed(&mut self, frame: Frame) {
        let now = frame.part(CLOCK, 0, 1);
        self.cpu.set_cycles(now);
        self.second.set_cycles(now);
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.second.state(io);
        self.ram.state(io);
        self.ay.state(io);
        if let Some(v) = &mut self.voice {
            v.state(io);
            // The chip's logic inputs are the AY-3-8910's port, which its state holds.
            if io.loading() {
                let port = self.ay.chip.port_a_out();
                v.sn.parts.vco_mode = port & 2 != 0;
                v.sn.parts.envelope = port >> 2 & 3;
                v.sn.parts.mixer = port >> 4 & 7;
            }
        }
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.ram.shared[..]
    }
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let name = name_in(set, SETS);
    let dips = Dips { banks: [Some(0), None], ..Dips::default() };
    let inputs = Inputs::new(PORT_TABLE, name, &TAGS, dips).four_way(name.starts_with("route16"));
    let bitmap = Bitmap::new(256, 256, Clip { x0: 0, x1: 255, y0: 8, y1: 247 });
    let board = Route16::new(set)?;
    Ok(Box::new(Machine::new(set.desc, board, inputs, config, RATE, bitmap, *b"RT16")))
}
