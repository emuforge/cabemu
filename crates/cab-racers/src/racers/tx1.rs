//! Tatsumi's TX-1 and Buggy Boy: two 8086 at 5 MHz, the second one with the
//! [arithmetic unit](super::tx1_math), and a [sound board](super::tx1_sound) with a Z80. Three
//! monitors side by side, or one on the upright Buggy Boy Junior. From MAME 0.289's
//! `tatsumi/tx1.cpp` and `tx1.h` (BSD-3-Clause, Philip Bennett).

use cab_board::ControlHint;
use cab_board::drive::{self, Drive, LowHigh, Shifter};
use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_v30::I8086;

use super::machine::{Board, Frame, Machine};
use super::roms::{name_in, take};
use super::tx1_math::{Kind, Math};
pub use super::tx1_roms::ROM_SETS as SETS;
use super::tx1_sound::{self as sound, Sound, TICK};
use super::tx1_video::{Registers, Video};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput};

/// The board's identifier.
pub const DRIVER_ID: &str = "tatsumi_tx1";
/// Both 8086s' clock: 15 MHz / 3.
const CLOCK: u64 = 5_000_000;
/// Pixels a second, and those of a line.
const PIXELS: u64 = 6_000_000;
const WIDTH: u64 = 384;
/// Bytes of the main RAM.
const RAM: usize = 0x5000;
/// The slices of a frame in which the processors take turns.
const SLICES: u64 = 512;

/// The lines of a picture with its blank.
const fn lines(tx1: bool) -> u64 {
    if tx1 { 264 } else { 289 }
}

const fn rate(tx1: bool) -> (u64, u64) {
    (PIXELS, WIDTH * lines(tx1))
}

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Tatsumi TX-1 and Buggy Boy", create };

/// What the two 8086s share, and the math one's own.
struct Shared {
    vram: Box<[u16; 0x1000]>,
    road: Box<[u16; 0x800]>,
    objects: Box<[u16; 0x180]>,
    math_ram: Box<[u16; 0x400]>,
    math: Math,
    regs: Registers,
    /// The math 8086's `TEST` pin, which the main one lets go.
    resume: bool,
}

/// The sound board with its Z80's memory.
struct SoundBoard {
    kind: sound::Board,
    rom: Vec<u8>,
    ram: Box<[u8; 0x800]>,
    sound: Sound,
    /// The main 8086 has the Z80's bus.
    held: bool,
    irq: bool,
    /// The cycle of its next timer interrupt.
    tick: u64,
    /// Switches and jumpers, and the wheel, accelerator and brake.
    switches: u8,
    jumper: u8,
    analog: [u8; 3],
    /// TX-1's latch of those three.
    latch: [u8; 2],
    frame: Frame,
}

impl SoundBoard {
    fn sound_to(&mut self, at: u64) {
        let clock = self.kind.clock();
        self.sound.run(self.frame.on_chip(at, clock, clock) * sound::RATE / clock);
    }

    /// An 8255 whose port B or C counts coins and whose others read switches.
    fn switches(&self, port: u16) -> u8 {
        match (self.kind, port & 3) {
            (sound::Board::Tx1, 0) => self.latch[0],
            (sound::Board::Tx1, 1) => self.latch[1],
            (sound::Board::Tx1, 2) | (_, 0) => self.switches,
            (_, 2) => self.jumper,
            _ => 0xFF,
        }
    }

    fn read(&mut self, address: u16) -> u8 {
        use sound::Board::{BuggyBoy, Junior, Tx1};
        let a = usize::from(address);
        let [wheel, gas, brake] = self.analog;
        match (self.kind, address) {
            (Tx1, 0x0000..=0x1FFF) | (BuggyBoy | Junior, 0x0000..=0x3FFF) => self.rom[a],
            (Tx1, 0x3000..=0x3FFF | 0xB000..=0xBFFF) | (_, 0x4000..=0x47FF | 0xC000..=0xC7FF) => {
                self.ram[a & 0x7FF]
            }
            (Tx1, 0x5000..=0x5003) | (BuggyBoy, 0x6800..=0x6803) => self.switches(address),
            (BuggyBoy, 0x6000) => (gas << 4 | wheel & 15).reverse_bits(),
            (BuggyBoy, 0x6001) => (brake << 4).reverse_bits(),
            (Junior, 0x6000) => gas << 4 | wheel & 15,
            (Junior, 0x6001) => brake << 4,
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        use sound::Board::{BuggyBoy, Junior, Tx1};
        let a = usize::from(address);
        match (self.kind, address) {
            (Tx1, 0x3000..=0x3FFF | 0xB000..=0xBFFF)
            | (BuggyBoy | Junior, 0x4000..=0x47FF | 0xC000..=0xC7FF) => {
                self.ram[a & 0x7FF] = value;
            }
            (Tx1, 0x4000) | (BuggyBoy, 0x7800) | (Junior, 0x7000) => self.irq = true,
            (Tx1, 0x6000..=0x6003) | (BuggyBoy, 0x7000..=0x7003) | (Junior, 0x5000..=0x5003) => {
                self.sound_to(at);
                self.sound.set_timer(a, value);
            }
            (Tx1, 0x7000..=0x7FFF) => {
                let [wheel, gas, brake] = self.analog;
                self.latch = [brake << 4 | gas & 15, wheel & 15];
            }
            _ => {}
        }
    }
}

impl forge_z80::Bus for SoundBoard {
    #[inline]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.read(address)
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        self.write(address, value, at);
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        let n = match port & 0xFF {
            0x40 => 0,
            0x80 => 1,
            _ => return 0,
        };
        if self.kind == sound::Board::Tx1 {
            return 0;
        }
        match (self.kind, n, self.sound.latch[n]) {
            // The upright board's switches are on the first chip's ports.
            (sound::Board::Junior, 0, 14) => self.switches,
            (sound::Board::Junior, 0, 15) => self.jumper,
            (_, _, latch) => {
                self.sound_to(at);
                self.sound.chips[n].read(latch)
            }
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let n = usize::from(port & 0x80 != 0);
        if !matches!(port & 0xFF, 0x40 | 0x41 | 0x80 | 0x81) || n >= self.sound.chips.len() {
            return 0;
        }
        if port & 1 != 0 {
            self.sound.latch[n] = value & 15;
        } else {
            self.sound_to(at);
            self.sound.chips[n].write(self.sound.latch[n], value);
        }
        0
    }

    #[inline]
    fn int(&mut self, at: u64) -> bool {
        while self.tick <= at {
            self.tick += TICK;
            self.irq = true;
        }
        self.irq
    }

    #[inline]
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.irq { at } else { self.tick }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq = false;
        0xFF
    }
}

/// The main 8086's bus.
struct MainBus<'a> {
    tx1: bool,
    rom: &'a [u8],
    ram: &'a mut [u8; RAM],
    shared: &'a mut Shared,
    sound: &'a mut SoundBoard,
    irq: &'a mut bool,
    hungry: &'a mut u8,
    dips: u16,
    /// It resumed the math 8086, or touched the sound board.
    stop: bool,
    /// The sound board's clock, for what is written to it.
    at: u64,
}

impl MainBus<'_> {
    fn word(&mut self, a: u32) -> u16 {
        let i = a as usize >> 1;
        match a {
            0x00000..=0x03FFF | 0x04000..=0x05FFF if a < 0x4000 || self.tx1 => {
                let i = self.ram_at(a);
                u16::from_le_bytes([self.ram[i], self.ram[i | 1]])
            }
            0x08000..=0x09FFF => self.shared.vram[i & 0xFFF],
            0x0A000..=0x0AFFF => self.shared.road[i & 0x7FF],
            0x0B000..=0x0BFFF => self.dips,
            0x0F000..=0x0FFFF => {
                *self.hungry = 0;
                0
            }
            0x10000..=0x1FFFF => {
                self.stop = true;
                u16::from(self.sound.read((i & 0x7FFF) as u16))
            }
            // The CRT controller, at 4000 or 6000.
            0x04000..=0x06FFF => 0xFFFF,
            _ => 0,
        }
    }

    fn set_word(&mut self, a: u32, value: u16, mask: u16) {
        let i = a as usize >> 1;
        let put = |w: &mut u16| *w = *w & !mask | value & mask;
        match a {
            0x00000..=0x03FFF | 0x04000..=0x05FFF if a < 0x4000 || self.tx1 => {
                let i = self.ram_at(a);
                let mut w = u16::from_le_bytes([self.ram[i], self.ram[i | 1]]);
                put(&mut w);
                [self.ram[i], self.ram[i | 1]] = w.to_le_bytes();
            }
            0x08000..=0x09FFF => put(&mut self.shared.vram[i & 0xFFF]),
            0x0A000..=0x0AFFF => put(&mut self.shared.road[i & 0x7FF]),
            0x0B000..=0x0BFFF => {
                self.sound.held = value & 1 == 0;
                self.stop = true;
            }
            0x0C000..=0x0CFFF => {
                self.shared.regs.scol = if self.tx1 { value & 0x0707 } else { value };
            }
            0x0D000..=0x0DFFF => {
                let regs = &mut self.shared.regs;
                if a & 2 != 0 {
                    regs.slin_inc = value as u8;
                } else {
                    (regs.slin_inc, regs.slin_val) = (0, 0);
                }
            }
            0x0E000..=0x0EFFF if self.tx1 => self.shared.regs.slock = value & 1 != 0,
            0x0E000..=0x0EFFF => self.shared.regs.sky = value as u8,
            0x0F000..=0x0FFFF => {
                self.shared.resume = true;
                self.stop = true;
            }
            0x10000..=0x1FFFF => {
                self.sound.write((i & 0x7FFF) as u16, value as u8, self.at);
                self.stop = true;
            }
            _ => {}
        }
    }

    /// Where address `a` of the main RAM lies: TX-1 has three chips of 4 KiB, each seen twice.
    #[inline(always)]
    fn ram_at(&self, a: u32) -> usize {
        if self.tx1 { a as usize & 0x6FFE } else { a as usize & 0x3FFE }
    }

    /// The ROM, which TX-1 sees in every upper 64 KiB.
    #[inline(always)]
    fn rom_at(&self, a: u32) -> Option<usize> {
        if a < 0x20000 {
            None
        } else if self.tx1 {
            Some(0x20000 | a as usize & 0xFFFF)
        } else {
            Some(a as usize)
        }
    }
}

impl forge_v30::Bus for MainBus<'_> {
    #[inline(always)]
    fn fetch_u8(&mut self, a: u32) -> u8 {
        match self.rom_at(a) {
            Some(i) => self.rom[i],
            None => self.read_u8(a),
        }
    }

    #[inline]
    fn read_u8(&mut self, a: u32) -> u8 {
        if let Some(i) = self.rom_at(a) {
            return self.rom[i];
        }
        self.word(a & !1).to_le_bytes()[(a & 1) as usize]
    }

    #[inline]
    fn read_u16(&mut self, a: u32) -> u16 {
        match self.rom_at(a) {
            Some(i) => u16::from_le_bytes([self.rom[i], self.rom[i | 1]]),
            None => self.word(a),
        }
    }

    #[inline]
    fn write_u8(&mut self, a: u32, v: u8) {
        let shift = (a & 1) * 8;
        self.set_word(a & !1, u16::from(v) << shift, 0xFF << shift);
    }

    #[inline]
    fn write_u16(&mut self, a: u32, v: u16) {
        self.set_word(a, v, 0xFFFF);
    }

    #[inline]
    fn poll_irq(&mut self) -> Option<u8> {
        self.irq.then_some(0xFF)
    }

    fn ack_irq(&mut self, _vec: u8) {
        *self.irq = false;
    }

    #[inline(always)]
    fn read_is_pure(&self, a: u32) -> bool {
        a < 0x4000 || (0x8000..0xC000).contains(&a) || a >= 0x20000
    }

    #[inline(always)]
    fn stop_run(&self) -> bool {
        self.stop
    }
}

/// The math 8086's bus.
struct MathBus<'a> {
    tx1: bool,
    rom: &'a [u8],
    shared: &'a mut Shared,
}

impl MathBus<'_> {
    fn word(&mut self, a: u32) -> u16 {
        let i = a as usize >> 1;
        match a {
            0x0000..=0x07FF => self.shared.math_ram[i & 0x3FF],
            0x0800..=0x0FFF => {
                let v = self.shared.math_ram[i & 0x3FF];
                self.shared.math.listen(v);
                v
            }
            0x1000..=0x1FFF => self.shared.road[i & 0x7FF],
            0x2000..=0x22FF => self.shared.objects[i & 0x1FF],
            0x3000..=0x3FFF => self.shared.math.read((a & 0xFFE) as u16),
            // The same ROMs at other addresses, where the program runs, are out of its hearing.
            0x5000..=0x7FFF => {
                let v = self.rom_word(a);
                self.shared.math.listen(v);
                v
            }
            _ if a & 0x4000 != 0 => self.rom_word(a),
            _ => 0,
        }
    }

    fn rom_word(&self, a: u32) -> u16 {
        let i = a as usize & 0x7FFE;
        u16::from_le_bytes([self.rom[i], self.rom[i | 1]])
    }

    fn set_word(&mut self, a: u32, value: u16, mask: u16) {
        let i = a as usize >> 1;
        let put = |w: &mut u16| *w = *w & !mask | value & mask;
        match a {
            0x0000..=0x0FFF => put(&mut self.shared.math_ram[i & 0x3FF]),
            0x1000..=0x1FFF => put(&mut self.shared.road[i & 0x7FF]),
            0x2000..=0x22FF => put(&mut self.shared.objects[i & 0x1FF]),
            0x2400..=0x27FF if self.tx1 => self.bank((a & 0x3FE) as u16, value),
            0x2400..=0x24FF => self.gas((a & 0xFE) as u16, value),
            0x2800..=0x2BFF if self.tx1 => self.shared.resume = false,
            0x2C00..=0x2FFF if self.tx1 => self.shared.regs.flags = value as u8,
            0x3000..=0x3FFF => self.shared.math.write((a & 0xFFE) as u16, value),
            _ => {}
        }
    }

    /// TX-1's road registers: each address bit is a strobe.
    fn bank(&mut self, offset: u16, data: u16) {
        let r = &mut self.shared.regs;
        let clear = offset & 2 == 0;
        if offset & 4 != 0 {
            r.ba_inc = r.ba_inc & 0xFFFF_0000 | u32::from(data);
            if clear {
                r.ba_val &= 0xFFFF_0000;
            }
        }
        if offset & 8 != 0 {
            r.ba_inc = r.ba_inc & 0xFFFF | u32::from(data & 0xFF) << 16;
            r.bank_mode = data & 2 != 0;
            if clear {
                r.ba_val &= 0xFFFF;
            }
        }
        if offset & 0x10 == 0 && !clear {
            r.ba_val = r.ba_val.wrapping_add(r.ba_inc) & 0xFF_FFFF;
        }
        if offset & 0x20 != 0 {
            r.h_inc = data;
            if clear {
                r.h_val = 0;
            }
        }
        if offset & 0x40 == 0 {
            r.h_val = r.h_val.wrapping_add(r.h_inc);
        }
    }

    /// Buggy Boy's road registers.
    fn gas(&mut self, offset: u16, mut data: u16) {
        let r = &mut self.shared.regs;
        let clear = offset & 2 == 0;
        match offset >> 5 {
            0 => {
                r.ba_inc = r.ba_inc & 0xFFFF_0000 | u32::from(data);
                if clear {
                    r.ba_val &= 0xFFFF_0000;
                }
            }
            1 => {
                data &= 0xFF;
                r.ba_inc = r.ba_inc & 0xFFFF | u32::from(data) << 16;
                r.bank_mode = data & 1 != 0;
                if clear {
                    r.ba_val &= 0xFFFF;
                }
            }
            2 if !clear => r.ba_val = r.ba_val.wrapping_add(r.ba_inc) & 0xFF_FFFF,
            3 => {
                (r.h_inc, r.shift) = (data, 0);
                if clear {
                    r.h_val = 0;
                }
            }
            4 if !clear => r.h_val = r.h_val.wrapping_add(r.h_inc),
            5 => (r.wa8, r.wa4) = ((data >> 8) as u8, 0),
            7 => {
                r.flags = data as u8;
                self.shared.resume = false;
            }
            _ => {}
        }
        self.shared.regs.gas = data;
    }
}

impl forge_v30::Bus for MathBus<'_> {
    #[inline(always)]
    fn fetch_u8(&mut self, a: u32) -> u8 {
        // The unit does not listen to what the processor fetches for itself.
        if a & 0x4000 != 0 { self.rom[a as usize & 0x7FFF] } else { self.read_u8(a) }
    }

    #[inline]
    fn read_u8(&mut self, a: u32) -> u8 {
        self.word(a & !1).to_le_bytes()[(a & 1) as usize]
    }

    #[inline]
    fn read_u16(&mut self, a: u32) -> u16 {
        self.word(a)
    }

    #[inline]
    fn write_u8(&mut self, a: u32, v: u8) {
        let shift = (a & 1) * 8;
        self.set_word(a & !1, u16::from(v) << shift, 0xFF << shift);
    }

    #[inline]
    fn write_u16(&mut self, a: u32, v: u16) {
        self.set_word(a, v, 0xFFFF);
    }

    #[inline]
    fn test_pin(&mut self) -> bool {
        self.shared.resume
    }
}

struct Tx1 {
    tx1: bool,
    rom: Vec<u8>,
    math_rom: Vec<u8>,
    main: I8086,
    math: I8086,
    z80: forge_z80::Cpu,
    ram: Box<[u8; RAM]>,
    shared: Shared,
    sound: SoundBoard,
    irq: bool,
    hungry: u8,
    video: Video,
    /// The registers as the picture's first line had them.
    top: Registers,
    gear: LowHigh,
    /// Where the steering wheel stands, in steps from its middle: 16 are one turn.
    wheel: i16,
    /// How far it went past its ends, in steps.
    past: i16,
    /// Where the gas and the brake pedal stand.
    pedals: [u8; 2],
}

/// Where the stick's end holds the wheel, and how far the wheel goes in a frame. The games add up its
/// steps, steer up to this far from the middle (Buggy Boy, TX-1) and move the middle along when it goes on: the stick's
/// end goes on by a step a frame, for Buggy Boy's course selection.
const WHEEL_END: [i32; 2] = [55, 56];
const WHEEL_SPEED: i16 = 5;

/// Where a pedal ends, and how far it goes in a frame. The sound board reads four bits of a pedal's
/// place and adds up how they change, from 0 to 20, so a pedal that jumps by more than 7 would turn
/// back for it.
const PEDAL_END: u8 = 20;
const PEDAL_SPEED: u8 = 5;

impl Tx1 {
    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let name = name_in(set, SETS);
        let (tx1, junior) = (name == "tx1", name == "buggyboyjr");
        let kind = match (tx1, junior) {
            (true, _) => sound::Board::Tx1,
            (_, true) => sound::Board::Junior,
            _ => sound::Board::BuggyBoy,
        };
        let math = if tx1 { Kind::Tx1 } else { Kind::BuggyBoy };
        Ok(Self {
            tx1,
            rom: take(set, "main_cpu")?,
            math_rom: take(set, "math_cpu")?[..0x8000].to_vec(),
            main: I8086::new(),
            math: I8086::new(),
            z80: crate::z80::power_on(),
            ram: Box::new([0; RAM]),
            shared: Shared {
                vram: Box::new([0; 0x1000]),
                road: Box::new([0; 0x800]),
                objects: Box::new([0; 0x180]),
                math_ram: Box::new([0; 0x400]),
                math: Math::new(math, &take(set, "au_data")?),
                regs: Registers::default(),
                resume: false,
            },
            sound: SoundBoard {
                kind,
                rom: take(set, "soundbrd:audio_cpu")?,
                ram: Box::new([0; 0x800]),
                sound: Sound::new(kind),
                held: false,
                irq: false,
                tick: TICK,
                switches: 0,
                jumper: 0x80,
                analog: [0; 3],
                latch: [0; 2],
                frame: Frame { index: 0, rate: rate(tx1), speed: 100 },
            },
            irq: false,
            hungry: 0,
            video: Video::new(set, !tx1, junior)?,
            top: Registers::default(),
            gear: LowHigh::default(),
            wheel: 0,
            past: 0,
            pedals: [0; 2],
        })
    }

    /// The DIP switches: the board's defaults with the menu's settings on them.
    fn dips(&self, config: &DriverConfig) -> u16 {
        let mut dips: u16 = if self.tx1 { 0xF380 } else { 0x0F5F };
        if config.difficulty != Difficulty::Default {
            let hard = config.difficulty.to_index() as u16 - 1;
            dips = if self.tx1 {
                dips & !0x0700 | [0, 1, 3, 5, 7][usize::from(hard)] << 8
            } else {
                dips & !0x00C0 | [0, 0, 1, 2, 3][usize::from(hard)] << 6
            };
        }
        if config.free_play {
            dips = if self.tx1 { dips & 0x1FFF | 0xC000 } else { dips | 0xE000 };
        }
        for (shift, set) in [(0, config.dip_a), (8, config.dip_b)] {
            if set != 0 {
                dips = dips & !(0xFF << shift) | u16::from(set) << shift;
            }
        }
        // Switch 1 is not connected: a line of the sound board is in its place.
        dips & !1
    }

    fn inputs(&mut self, input: &FrameInput) {
        let drive = Drive::read(input, 0);
        self.gear.step(drive);
        let end = WHEEL_END[usize::from(self.tx1)];
        let to = (i32::from(drive.steer) * end / 32767) as i16;
        if to == self.wheel && i32::from(to.abs()) == end {
            self.past = self.past.wrapping_add(to.signum());
        }
        self.wheel = to.clamp(self.wheel - WHEEL_SPEED, self.wheel + WHEEL_SPEED);
        let held = |p: usize, bit| input.pads[p].has(bit);
        let test = input.service_active || held(0, ArcadePad::TEST);
        let bits: [(u8, bool); 5] = if self.tx1 {
            [
                (0x01, held(0, ArcadePad::COIN)),
                (0x02, held(1, ArcadePad::COIN)),
                (0x04, test),
                (0x08, self.gear.high()),
                (0, false),
            ]
        } else {
            [
                (0x01, held(0, ArcadePad::COIN)),
                (0x02, held(1, ArcadePad::COIN)),
                (0x04, held(0, ArcadePad::SERVICE)),
                (0x40, self.gear.high()),
                (0x80, test),
            ]
        };
        self.sound.switches = bits.iter().filter(|b| b.1).fold(0, |v, b| v | b.0);
        let pressed = [drive.gas_in(0, PEDAL_END), drive.brake_in(0, PEDAL_END)];
        for (at, to) in self.pedals.iter_mut().zip(pressed) {
            *at = to.clamp(at.saturating_sub(PEDAL_SPEED), *at + PEDAL_SPEED);
        }
        // The converters have four bits.
        let [gas, brake] = self.pedals;
        self.sound.analog = [self.wheel.wrapping_add(self.past) as u8 & 15, gas & 15, brake & 15];
    }
}

impl Board for Tx1 {
    fn summary(&self) -> String {
        String::from(if self.tx1 {
            "Tatsumi TX-1: 2x 8086 at 5 MHz, SN74S516, Z80, AY-3-8910, three screens"
        } else {
            "Tatsumi Buggy Boy: 2x 8086 at 5 MHz, SN74S516, Z80, 2x YM2149"
        })
    }

    fn run(&mut self, frame: Frame, input: &FrameInput, config: &DriverConfig) {
        self.inputs(input);
        self.sound.frame = frame;
        let dips = self.dips(config);
        self.hungry += 1;
        // The CRT controller's cursor is the interrupt: line 239, 168 pixels on.
        let pixels = WIDTH * lines(self.tx1);
        let fires = frame.part(CLOCK, pixels - (WIDTH - 168), pixels);
        let mut fired = false;
        for slice in 0..SLICES {
            let end = frame.part(CLOCK, slice + 1, SLICES);
            while self.main.cycles() < end {
                if !fired && self.main.cycles() >= fires {
                    (self.irq, fired) = (true, true);
                }
                let until = if fired { end } else { end.min(fires) };
                let at = self.z80_time(self.main.cycles());
                let mut bus = MainBus {
                    tx1: self.tx1,
                    rom: &self.rom,
                    ram: &mut self.ram,
                    shared: &mut self.shared,
                    sound: &mut self.sound,
                    irq: &mut self.irq,
                    hungry: &mut self.hungry,
                    dips,
                    stop: false,
                    at,
                };
                super::trace::run_8086("main_cpu", &mut self.main, &mut bus, until);
                self.follow();
            }
        }
        if !fired {
            self.irq = true;
        }
        self.top = self.shared.regs;
        self.top.slin_val = self.top.slin_val.wrapping_add(self.top.slin_inc);
        self.shared.regs = self.top;
        self.shared.regs.picture(!self.tx1);
        if self.hungry > 32 {
            self.restart();
        }
    }

    fn mix(&mut self, frame: Frame, mixer: &mut AudioMixer) {
        let clock = self.sound.kind.clock();
        self.sound.sound.run(frame.chip_end(clock) * sound::RATE / clock);
        self.sound.sound.mix(mixer);
    }

    fn draw(&mut self, rgba: &mut [[u8; 4]]) {
        let s = &self.shared;
        self.video.draw(&s.vram[..], &s.road[..], &s.objects[..], self.top, rgba);
    }

    fn reset(&mut self) {
        (self.main, self.math) = (I8086::new(), I8086::new());
        self.z80 = crate::z80::power_on();
        let kept = self.kept();
        for (i, w) in self.ram.iter_mut().enumerate() {
            if !kept.contains(&i) {
                *w = 0;
            }
        }
        let s = &mut self.shared;
        s.vram.fill(0);
        s.road.fill(0);
        s.objects.fill(0);
        s.math_ram.fill(0);
        s.math.reset();
        (s.regs, s.resume) = (Registers::default(), false);
        self.sound.ram.fill(0);
        self.sound.sound.reset();
        (self.sound.held, self.sound.irq, self.sound.tick) = (false, false, TICK);
        self.sound.latch = [0; 2];
        (self.irq, self.hungry) = (false, 0);
        self.top = Registers::default();
        self.gear.reset();
        self.wheel = 0;
        self.past = 0;
        self.pedals = [0; 2];
    }

    fn set_speed(&mut self, frame: Frame) {
        let to = frame.part(CLOCK, 0, 1);
        self.main.set_cycles(to);
        self.math.set_cycles(to);
        let z80 = frame.part(self.sound.kind.clock(), 0, 1);
        let left = self.sound.tick.saturating_sub(self.z80.cycles());
        self.z80.set_cycles(z80);
        self.sound.tick = z80 + left;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.main.state(io);
        self.math.state(io);
        self.z80.state(io);
        self.ram.state(io);
        let s = &mut self.shared;
        s.vram.state(io);
        s.road.state(io);
        s.objects.state(io);
        s.math_ram.state(io);
        s.math.state(io);
        s.regs.state(io);
        s.resume.state(io);
        self.sound.ram.state(io);
        self.sound.sound.state(io);
        self.sound.held.state(io);
        self.sound.irq.state(io);
        self.sound.tick.state(io);
        self.sound.latch.state(io);
        self.irq.state(io);
        self.hungry.state(io);
        self.top.state(io);
        self.gear.state(io);
        self.wheel.state(io);
        self.past.state(io);
        self.pedals.state(io);
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        let size = if self.tx1 { RAM } else { 0x4000 };
        Some(&mut self.ram[..size])
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.ram[self.kept()])
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let kept = self.kept();
        if data.len() == kept.len() {
            self.ram[kept].copy_from_slice(data);
        }
    }

    fn monitors(&self) -> (u32, u32) {
        if self.sound.kind == sound::Board::Junior { (1, 1) } else { (3, 1) }
    }

    fn hints(&self) -> Vec<ControlHint> {
        let mut hints = drive::hints(Shifter::LowHigh, true, &[]);
        hints.push(("Select", "coin: the game starts by itself"));
        hints
    }
}

impl Tx1 {
    /// The RAM that a battery keeps.
    fn kept(&self) -> std::ops::Range<usize> {
        if self.tx1 { 0x4000..0x5000 } else { 0..0x4000 }
    }

    /// The Z80's cycle at cycle `at` of the 8086s.
    fn z80_time(&self, at: u64) -> u64 {
        (u128::from(at) * u128::from(self.sound.kind.clock()) / u128::from(CLOCK)) as u64
    }

    /// The other processors catch up with the main one.
    fn follow(&mut self) {
        let at = self.main.cycles();
        let mut bus = MathBus { tx1: self.tx1, rom: &self.math_rom, shared: &mut self.shared };
        super::trace::run_8086("math_cpu", &mut self.math, &mut bus, at);
        let at = self.z80_time(at);
        if self.sound.held {
            // Its interrupt is not lost meanwhile.
            self.z80.set_cycles(at.max(self.z80.cycles()));
        } else {
            crate::trace::run_z80_as("audio_cpu", &mut self.z80, &mut self.sound, at);
        }
    }

    /// The watchdog resets the board.
    fn restart(&mut self) {
        self.main.reset();
        self.math.reset();
        self.shared.math.reset();
        self.z80.reset();
        self.hungry = 0;
    }
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let board = Tx1::new(set)?;
    let rate = rate(board.tx1);
    Ok(Box::new(Machine::new(set.desc, board, config, rate, *b"TTX1")))
}
