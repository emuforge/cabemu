//! The PS4: an MC6801U4 with the game's coins, buttons and half of its rules, which reaches the main
//! processor's memory at `$E800` through its ports 2 (strobes), 3 (data) and 4 (address).
//!
//! From MAME 0.289's `src/mame/taito/kikikai.cpp` by Ernesto Corvi (BSD-3-Clause).

use forge_m6800::{Bus, Cpu, Variant};
use forge_state::{StateIo, Stateful};

use crate::eighties::common::roms::fixed;

/// The 6801's crystal over its cycle, and the main processor's clock over that.
const MAIN_CYCLES: u64 = 8;
/// Port 3's status register: the flag of its strobe.
const IS3_FLAG: u8 = 0x80;

struct Pins<'a> {
    rom: &'a [u8; 0x1000],
    ram: &'a mut [u8; 0x40],
    ports: &'a mut Ports,
    shared: &'a mut [u8; 0x100],
    inputs: [u8; 3],
}

#[derive(Clone, Copy, Debug, Default)]
struct Ports {
    two: u8,
    data_in: u8,
    data_out: u8,
    address: u8,
    strobed: bool,
    taken: bool,
}

impl Bus for Pins<'_> {
    #[inline(always)]
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0xF000.. => self.rom[usize::from(addr & 0xFFF)],
            0x40..=0x7F => self.ram[usize::from(addr & 0x3F)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        if let 0x40..=0x7F = addr {
            self.ram[usize::from(addr & 0x3F)] = val;
        }
    }

    fn read_port(&mut self, port: u8) -> u8 {
        match port {
            1 => !self.inputs[0],
            3 => {
                self.ports.taken = true;
                self.ports.data_in
            }
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, val: u8) {
        let p = &mut *self.ports;
        match port {
            2 => {
                if p.two & !val & 4 != 0 {
                    let at = usize::from(p.address);
                    if val & 0x10 == 0 {
                        self.shared[at] = p.data_out;
                    } else {
                        p.data_in =
                            if val & 1 != 0 { self.shared[at] } else { self.inputs[1 + (at & 1)] };
                        p.strobed = true;
                    }
                }
                p.two = val;
            }
            3 => p.data_out = val,
            4 => p.address = val,
            _ => {}
        }
    }
}

/// The microcontroller.
#[derive(Clone, Debug)]
pub struct Mcu {
    cpu: Cpu,
    rom: Box<[u8; 0x1000]>,
    ram: [u8; 0x40],
    ports: Ports,
    /// The coins and the two players' controls.
    pub inputs: [u8; 3],
    in_reset: bool,
}

impl Mcu {
    /// The microcontroller with its program.
    pub fn new(rom: &[u8]) -> Self {
        let mut m = Self {
            cpu: Cpu::new(Variant::M6801),
            rom: fixed(rom),
            ram: [0; 0x40],
            ports: Ports::default(),
            inputs: [0xFF; 3],
            in_reset: false,
        };
        m.restart();
        m
    }

    fn restart(&mut self) {
        let cycles = self.cpu.cycles;
        let mut pins = Pins {
            rom: &self.rom,
            ram: &mut self.ram,
            ports: &mut self.ports,
            shared: &mut [0; 0x100],
            inputs: self.inputs,
        };
        self.cpu.reset(&mut pins);
        self.cpu.cycles = cycles;
    }

    /// Runs it to the main processor's cycle `at`.
    #[inline]
    pub fn run_to(&mut self, shared: &mut [u8; 0x100], at: u64) {
        let until = at / MAIN_CYCLES;
        if self.in_reset {
            self.cpu.cycles = self.cpu.cycles.max(until);
            return;
        }
        let mut pins = Pins {
            rom: &self.rom,
            ram: &mut self.ram,
            ports: &mut self.ports,
            shared,
            inputs: self.inputs,
        };
        let traced = crate::trace::active_for("mcu");
        while self.cpu.cycles < until {
            if traced {
                crate::eighties::common::trace_m6800(&mut self.cpu, &mut pins);
            } else {
                self.cpu.step(&mut pins);
            }
            if std::mem::take(&mut pins.ports.taken) {
                self.cpu.p3csr &= !IS3_FLAG;
            }
            if std::mem::take(&mut pins.ports.strobed) {
                self.cpu.p3csr |= IS3_FLAG;
            }
        }
    }

    /// Its interrupt line: the vertical blank.
    pub fn set_irq(&mut self, on: bool) {
        self.cpu.set_irq(on);
    }

    /// Its reset line.
    pub fn hold(&mut self, on: bool) {
        if on && !self.in_reset {
            self.restart();
        }
        self.in_reset = on;
    }
}

impl Stateful for Mcu {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram.state(io);
        let p = &mut self.ports;
        p.two.state(io);
        p.data_in.state(io);
        p.data_out.state(io);
        p.address.state(io);
        self.in_reset.state(io);
    }
}
