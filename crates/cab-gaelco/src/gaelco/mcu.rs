//! The boxed DS5002FP of Gaelco's boards: the game's own program in the chip's battery-backed
//! RAM, and the window it has into the 68000's work RAM.
//!
//! The wiring follows MAME 0.289's `src/mame/gaelco/gaelco_ds5002fp.cpp` (BSD-3-Clause, David
//! Haywood). The chip itself is `forge-mcs51`'s.

use forge_mcs51::{Bus, CLOCKS_PER_CYCLE, Cpu};
use forge_state::{StateIo, Stateful};

/// Size of the chip's battery-backed RAM.
const SRAM: usize = 0x8000;
/// Size of its scratch RAM, which the battery keeps too.
const SCRATCH: usize = 0x80;

/// How a board wires the chip.
#[derive(Clone, Copy, Debug)]
pub struct McuSpec {
    /// The memory control register as the battery keeps it.
    pub mcon: u8,
    /// Address lines of the expanded bus that reach the shared RAM, in bytes.
    pub mask: u16,
    /// First address of the expanded bus that reaches it.
    pub from: u16,
    /// First word of the shared part in the 68000's work RAM.
    pub shared: usize,
}

/// The chip, its RAM and its wiring. It runs on the 68000's clock, 12 clocks a machine cycle.
pub struct Mcu {
    spec: McuSpec,
    cpu: Cpu,
    sram: Vec<u8>,
    /// The program and scratch RAM of the game's set.
    battery: (Vec<u8>, Vec<u8>),
    /// What the battery keeps, as the difference from the set's: the RAM, then the scratch RAM.
    /// The save file thus has none of the program.
    kept: Vec<u8>,
    /// The 68000's cycle at which this chip's cycle 0 was.
    start: u64,
}

struct McuBus<'a> {
    spec: McuSpec,
    sram: &'a mut [u8; SRAM],
    original: &'a [u8],
    kept: &'a mut [u8],
    ram: &'a mut [u16],
}

impl McuBus<'_> {
    /// The word of shared RAM behind `address`.
    #[inline(always)]
    fn shared(&self, address: u16) -> Option<usize> {
        (address >= self.spec.from)
            .then(|| self.spec.shared + usize::from((address & self.spec.mask) >> 1))
    }
}

impl Bus for McuBus<'_> {
    #[inline(always)]
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.sram[usize::from(address) & (SRAM - 1)]
    }

    fn read_external(&mut self, address: u16, _at: u64) -> u8 {
        let word = self.shared(address).and_then(|i| self.ram.get(i));
        word.map_or(0xFF, |&w| super::common::byte_of(w, u32::from(address)))
    }

    fn write_external(&mut self, address: u16, value: u8, _at: u64) {
        if let Some(word) = self.shared(address).and_then(|i| self.ram.get_mut(i)) {
            let (val, mask) = super::common::byte_lane(u32::from(address), value);
            super::common::merge(word, val, mask);
        }
    }

    #[inline(always)]
    fn read_byte_wide(&mut self, address: u16, _at: u64) -> u8 {
        self.sram[usize::from(address) & (SRAM - 1)]
    }

    #[inline(always)]
    fn write_byte_wide(&mut self, address: u16, value: u8, _at: u64) {
        let i = usize::from(address) & (SRAM - 1);
        self.sram[i] = value;
        self.kept[i] = value ^ self.original[i];
    }

    #[inline(always)]
    fn pins_unused(&self) -> bool {
        true
    }
}

impl Mcu {
    /// The chip with its RAM's content, and its scratch RAM's where a game needs it.
    #[must_use]
    pub fn new(spec: McuSpec, sram: &[u8], scratch: &[u8]) -> Self {
        let mut full = sram.to_vec();
        full.resize(SRAM, 0);
        let mut scratch = scratch.to_vec();
        scratch.resize(SCRATCH, 0);
        let mut mcu = Self {
            spec,
            cpu: Cpu::new_ds5002(spec.mcon, 0x00, 0x80),
            sram: full.clone(),
            battery: (full, scratch),
            kept: vec![0; SRAM + SCRATCH],
            start: 0,
        };
        mcu.reset(0);
        mcu
    }

    /// Power on at the 68000's cycle `at`, with what the battery kept.
    pub fn reset(&mut self, at: u64) {
        self.cpu = Cpu::new_ds5002(self.spec.mcon, 0x00, 0x80);
        let (sram, scratch) = self.kept.split_at(SRAM);
        for (to, (a, b)) in self.sram.iter_mut().zip(self.battery.0.iter().zip(sram)) {
            *to = a ^ b;
        }
        for (to, (a, b)) in self.cpu.ram.iter_mut().zip(self.battery.1.iter().zip(scratch)) {
            *to = a ^ b;
        }
        self.start = at;
    }

    /// What the battery keeps.
    #[must_use]
    pub fn kept(&self) -> &[u8] {
        &self.kept
    }

    /// Notes the scratch RAM in what the battery keeps: once a frame.
    pub fn keep_scratch(&mut self) {
        let scratch = self.cpu.ram.iter().zip(&self.battery.1);
        for (to, (a, b)) in self.kept[SRAM..].iter_mut().zip(scratch) {
            *to = a ^ b;
        }
    }

    /// Puts back what the battery kept and starts the chip again, at the 68000's cycle `at`.
    pub fn load_kept(&mut self, data: &[u8], at: u64) {
        if data.len() == self.kept.len() {
            self.kept.copy_from_slice(data);
            self.reset(at);
        }
    }

    fn wiring<'a>(
        spec: McuSpec,
        sram: &'a mut [u8],
        original: &'a [u8],
        kept: &'a mut [u8],
        ram: &'a mut [u16],
    ) -> Option<McuBus<'a>> {
        Some(McuBus { spec, sram: sram.try_into().ok()?, original, kept, ram })
    }

    /// Runs the chip towards the 68000's cycle `until`, but stops before an access to the
    /// shared RAM, which needs the 68000 to be there too. Returns the 68000's cycle reached.
    pub fn run_ahead(&mut self, ram: &mut [u16], until: u64) -> u64 {
        let end = (until - self.start).div_ceil(CLOCKS_PER_CYCLE);
        let (sram, kept) = (&mut self.sram, &mut self.kept);
        let Some(mut bus) = Self::wiring(self.spec, sram, &self.battery.0, kept, ram) else {
            return until;
        };
        while self.cpu.cycles() < end {
            let op = bus.sram[usize::from(self.cpu.pc) & (SRAM - 1)];
            if self.cpu.is_external_movx(op) {
                break;
            }
            self.cpu.step(&mut bus);
        }
        self.start + self.cpu.cycles() * CLOCKS_PER_CYCLE
    }

    /// Runs the instruction that [`Mcu::run_ahead`] stopped at.
    pub fn access(&mut self, ram: &mut [u16]) {
        let (sram, kept) = (&mut self.sram, &mut self.kept);
        if let Some(mut bus) = Self::wiring(self.spec, sram, &self.battery.0, kept, ram) {
            self.cpu.step(&mut bus);
        }
    }
}

/// A board whose work RAM a [`Mcu`] shares.
pub trait WorkRam: forge_m68000::Bus {
    /// The work RAM, a word per even address.
    fn work_ram(&mut self) -> &mut [u16];
}

/// Runs a board's 68000 to `until`, its DS5002FP, if it has one, keeping up with it. Each of the
/// chip's accesses to the shared RAM comes when the 68000 has reached it.
pub fn run_together<B: WorkRam>(
    cpu: &mut forge_m68000::Cpu,
    board: &mut B,
    mcu: &mut Option<Mcu>,
    until: u64,
) {
    let Some(mcu) = mcu else {
        crate::trace::run_m68k(cpu, board, until, |_| true);
        return;
    };
    while cpu.cycles() < until {
        let next = mcu.run_ahead(board.work_ram(), until);
        crate::trace::run_m68k(cpu, board, next.min(until), |_| true);
        if next < until {
            mcu.access(board.work_ram());
        }
    }
}

impl Stateful for Mcu {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        io.bytes(&mut self.sram);
        self.start.state(io);
        if io.loading() {
            let both = self.sram.iter().zip(&self.battery.0);
            for (to, (a, b)) in self.kept.iter_mut().zip(both) {
                *to = a ^ b;
            }
            self.keep_scratch();
        }
    }
}
