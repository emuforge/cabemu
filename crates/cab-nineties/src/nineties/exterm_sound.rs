//! Gottlieb's pinball sound board with a YM2151, as Exterminator has it: a 6502 for a DAC whose volume
//! is a second DAC, and a 6502 for the YM2151 and two AY-3-8913, which a timer interrupts.
//!
//! A port of MAME 0.289's `src/mame/shared/gottlieb_a.cpp` (BSD-3-Clause, Aaron Giles).

use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_ym2151::Ym2151;

use super::kit::Clocked;

/// Both 6502s' clock in Hz.
pub const CLOCK: u64 = 2_000_000;
/// Clocks for which the timer holds its interrupt line.
const NMI_WIDTH: u64 = 8;
/// Clocks of one sample of the DAC and the AYs.
const BIN: u64 = 32;
/// The loudest level of one AY channel.
const AY_LEVEL: f32 = 6_900.0;

/// A level that changes at any clock, as samples that are each the mean over [`BIN`] clocks.
#[derive(Default)]
struct Level {
    now: i32,
    at: u64,
    sum: i64,
    out: Vec<i16>,
}

impl Level {
    /// Holds the level up to clock `to`.
    fn run_to(&mut self, to: u64) {
        while self.at < to {
            let end = (self.at / BIN + 1) * BIN;
            let until = end.min(to);
            self.sum += i64::from(self.now) * (until - self.at) as i64;
            self.at = until;
            if until == end {
                self.out.push((self.sum / BIN as i64) as i16);
                self.sum = 0;
            }
        }
    }
}

impl Stateful for Level {
    fn state(&mut self, io: &mut StateIo) {
        self.now.state(io);
        self.at.state(io);
        self.sum.state(io);
        if io.loading() {
            self.out.clear();
        }
    }
}

/// The 6502 with the DACs.
struct DacSide {
    rom: Box<[u8; 0x8000]>,
    ram: Box<[u8; 0x800]>,
    now: u64,
    latch: u8,
    irq: bool,
    nmi: bool,
    volume: u8,
    value: u8,
    level: Level,
}

impl DacSide {
    fn peek(&self, address: u16) -> Option<u8> {
        match address >> 14 {
            0 => Some(self.ram[usize::from(address & 0x7FF)]),
            1 => None,
            _ => Some(self.rom[usize::from(address & 0x7FFF)]),
        }
    }
}

impl Bus for DacSide {
    fn read(&mut self, address: u16) -> u8 {
        self.now += 1;
        self.peek(address).unwrap_or_else(|| {
            self.irq = false;
            self.latch
        })
    }

    fn write(&mut self, address: u16, value: u8) {
        self.now += 1;
        match address >> 14 {
            0 => self.ram[usize::from(address & 0x7FF)] = value,
            2 => {
                self.level.run_to(self.now);
                if address & 1 == 0 {
                    self.volume = value;
                } else {
                    self.value = value;
                }
                // Half of full scale is the board's share for the DAC.
                self.level.now =
                    (i32::from(self.value) * 2 - 255) * i32::from(self.volume) * 16_384 / 65_025;
            }
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        std::mem::take(&mut self.nmi)
    }

    fn irq(&mut self) -> bool {
        self.irq
    }
}

/// The 6502 with the sound generators.
struct FmSide {
    rom: Box<[u8; 0x8000]>,
    ram: Box<[u8; 0x800]>,
    now: u64,
    latch: u8,
    irq: bool,
    /// The timer's next interrupt, and the end of the last one.
    timer_at: u64,
    timer_off: u64,
    rate: u8,
    control: u8,
    /// Set when this side signals the DAC side.
    signal: bool,
    fm: Clocked<Ym2151>,
    ay: [Ym2149; 2],
    address: [u8; 2],
    ay_latch: u8,
    ay_at: u64,
    ay_out: Vec<i16>,
}

impl FmSide {
    #[inline(always)]
    fn tick(&mut self) {
        self.now += 1;
        if self.now >= self.timer_at {
            self.timer_off = self.timer_at + NMI_WIDTH;
            self.timer_at += 8 * 256 * (256 - u64::from(self.rate));
        }
    }

    fn run_ay(&mut self) {
        while self.ay_at + BIN <= self.now {
            let level: f32 = self.ay.iter().map(Ym2149::output).sum();
            self.ay_out.push((level * AY_LEVEL) as i16);
            for chip in &mut self.ay {
                chip.clock_many(BIN as u32);
            }
            self.ay_at += BIN;
        }
    }

    fn set_control(&mut self, value: u8) {
        let was = std::mem::replace(&mut self.control, value);
        if was & 4 != 0 && value & 4 == 0 {
            // BDIR falls: bit 3 chooses the chip, bit 4 is BC1.
            let chip = usize::from(value & 8 == 0);
            self.run_ay();
            if value & 0x10 != 0 {
                self.address[chip] = self.ay_latch;
            } else if self.address[chip] < 16 {
                self.ay[chip].write(self.address[chip], self.ay_latch);
            }
        }
    }

    fn peek(&self, address: u16) -> Option<u8> {
        match address >> 13 {
            0 => Some(self.ram[usize::from(address & 0x7FF)]),
            4.. => Some(self.rom[usize::from(address & 0x7FFF)]),
            _ => None,
        }
    }
}

impl Bus for FmSide {
    fn read(&mut self, address: u16) -> u8 {
        self.tick();
        match address >> 11 {
            0x0D => {
                self.irq = false;
                self.latch
            }
            0x0E => {
                self.signal = true;
                0xFF
            }
            _ => self.peek(address).unwrap_or(0xFF),
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        self.tick();
        match address >> 11 {
            0x00..=0x03 => self.ram[usize::from(address & 0x7FF)] = value,
            0x08..=0x0B => self.fm.write(self.control >> 7, value, self.now),
            0x0C => self.rate = value,
            0x0E => self.signal = true,
            0x10..=0x13 => self.ay_latch = value,
            0x14..=0x17 => self.set_control(value),
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        self.now < self.timer_off && self.control & 1 != 0
    }

    fn irq(&mut self) -> bool {
        self.irq
    }
}

/// The board.
pub struct Sound {
    dac_cpu: Cpu,
    dac: DacSide,
    fm_cpu: Cpu,
    fm: FmSide,
    last: u8,
}

fn half(region: &[u8]) -> Box<[u8; 0x8000]> {
    let mut rom = Box::new([0xFF; 0x8000]);
    for (to, &from) in rom.iter_mut().zip(region.iter().skip(0x8000)) {
        *to = from;
    }
    rom
}

impl Sound {
    /// The board with the 64 KiB of each 6502, whose upper halves are ROM.
    #[must_use]
    pub fn new(dac_rom: &[u8], fm_rom: &[u8]) -> Self {
        Self {
            dac_cpu: Cpu::new(Variant::Nmos),
            dac: DacSide {
                rom: half(dac_rom),
                ram: Box::new([0; 0x800]),
                now: 0,
                latch: 0,
                irq: false,
                nmi: false,
                volume: 0,
                value: 0,
                level: Level::default(),
            },
            fm_cpu: Cpu::new(Variant::Nmos),
            fm: FmSide {
                rom: half(fm_rom),
                ram: Box::new([0; 0x800]),
                now: 0,
                latch: 0,
                irq: false,
                timer_at: 8 * 256 * 256,
                timer_off: 0,
                rate: 0,
                control: 0,
                signal: false,
                fm: Clocked::new(Ym2151::new(), 4_000_000, 64, CLOCK, 768).mono(),
                ay: [Ym2149::ay38910(), Ym2149::ay38910()],
                address: [0; 2],
                ay_latch: 0,
                ay_at: 0,
                ay_out: Vec::with_capacity(2048),
            },
            last: 0,
        }
    }

    /// A command from the main board: 0xFF is none, and a command after it interrupts both 6502s.
    pub fn command(&mut self, value: u8) {
        if value != 0xFF {
            (self.dac.latch, self.fm.latch) = (value, value);
            if self.last == 0xFF {
                (self.dac.irq, self.fm.irq) = (true, true);
            }
        }
        self.last = value;
    }

    /// Runs both 6502s to the clock `target`. Only the FM side signals the other, so the DAC side follows
    /// it.
    pub fn run_to(&mut self, target: u64) {
        while self.fm_cpu.cycles() < target && !self.fm_cpu.halted() {
            let from = self.fm_cpu.pc;
            self.fm_cpu.step(&mut self.fm);
            if std::mem::take(&mut self.fm.signal) {
                self.run_dac(self.fm.now);
                self.dac.nmi = true;
            }
            if self.fm_cpu.branched_back(from) && self.fm.now >= self.fm.timer_off {
                let left = target.min(self.fm.timer_at - 1).saturating_sub(self.fm.now);
                let fm = &self.fm;
                self.fm.now += self.fm_cpu.pass_wait(left, |a| fm.peek(a));
            }
        }
        self.run_dac(target);
    }

    fn run_dac(&mut self, target: u64) {
        while self.dac_cpu.cycles() < target && !self.dac_cpu.halted() {
            let from = self.dac_cpu.pc;
            self.dac_cpu.step(&mut self.dac);
            if self.dac_cpu.branched_back(from) && !self.dac.nmi {
                let left = target.saturating_sub(self.dac.now);
                let dac = &self.dac;
                self.dac.now += self.dac_cpu.pass_wait(left, |a| dac.peek(a));
            }
        }
    }

    /// Adds this frame's sound to `mixer`.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        self.dac.level.run_to(self.dac.now);
        mixer.mix_resampled_mono(&self.dac.level.out, 256);
        self.dac.level.out.clear();
        self.fm.run_ay();
        mixer.mix_resampled_mono(&self.fm.ay_out, 256);
        self.fm.ay_out.clear();
        self.fm.fm.mix(mixer, self.fm.now);
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        self.dac_cpu.state(io);
        self.fm_cpu.state(io);
        self.last.state(io);
        let d = &mut self.dac;
        io.bytes(&mut d.ram[..]);
        d.now.state(io);
        d.latch.state(io);
        d.irq.state(io);
        d.nmi.state(io);
        d.volume.state(io);
        d.value.state(io);
        d.level.state(io);
        let f = &mut self.fm;
        io.bytes(&mut f.ram[..]);
        f.now.state(io);
        f.latch.state(io);
        f.irq.state(io);
        f.timer_at.state(io);
        f.timer_off.state(io);
        f.rate.state(io);
        f.control.state(io);
        f.fm.state(io);
        for chip in &mut f.ay {
            chip.state(io);
        }
        f.address.state(io);
        f.ay_latch.state(io);
        f.ay_at.state(io);
        if io.loading() {
            f.ay_out.clear();
        }
    }
}
