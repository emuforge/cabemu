//! The arithmetic unit of TX-1 and Buggy Boy: an SN74S516 multiplier and divider that a sequencer
//! steps from PROMs, next to the second 8086. From MAME 0.289's `tatsumi/tx1_m.cpp` (BSD-3-Clause,
//! Philip Bennett), whose names for the signals are kept.

/// The multiplier's next state for each instruction. 4 multiplies and 5 divides.
const STATES: [[u8; 8]; 16] = [
    [4, 4, 4, 4, 5, 1, 1, 0],
    [4, 4, 4, 4, 5, 5, 3, 0],
    [15; 8],
    [4, 4, 4, 4, 5, 5, 11, 0],
    [8; 8],
    [10; 8],
    [15; 8],
    [15; 8],
    [4, 4, 4, 4, 5, 0, 1, 0],
    [15; 8],
    [4, 4, 4, 4, 4, 5, 1, 0],
    [4, 4, 4, 4, 5, 5, 1, 0],
    [15; 8],
    [15; 8],
    [15; 8],
    [15; 8],
];

/// The SN74S516, a 16 by 16 bit multiplier and divider.
#[derive(Clone, Copy, Debug, Default)]
struct Multiplier {
    x: i16,
    y: i16,
    zw: i32,
    /// The instructions since the last result.
    code: u32,
    state: u8,
    /// The next read gives W and not Z.
    low: bool,
}

forge_state::state_struct!(Multiplier { x, y, zw, code, state, low });

impl Multiplier {
    fn set_z(&mut self, v: u16) {
        self.zw = (u32::from(v) << 16 | self.zw as u32 & 0xFFFF) as i32;
    }

    fn set_w(&mut self, v: u16) {
        self.zw = (self.zw as u32 & 0xFFFF_0000 | u32::from(v)) as i32;
    }

    fn multiply(&mut self) {
        let product = i32::from(self.x) * i32::from(self.y);
        let high = self.zw & !0xFFFF;
        self.zw = match self.code {
            0 | 0x60 => product,
            0x61 => -product,
            2 | 0x62 | 0x6660 => self.zw.wrapping_add(product),
            3 | 0x63 => self.zw.wrapping_sub(product),
            0x660 => product.wrapping_add(high),
            0x661 | 0x662 => (-product).wrapping_add(high),
            _ => self.zw,
        };
        self.low = false;
    }

    fn divide(&mut self) {
        self.low = false;
        let x = i32::from(self.x);
        if x == 0 {
            self.zw = -1;
            return;
        }
        let (mut z, w) = match self.code {
            4 | 0x664 => (self.zw.wrapping_div(x), self.zw.wrapping_rem(x)),
            0x6664 => ((self.zw & 0xFFFF) / x, (self.zw & 0xFFFF) % x),
            _ => (0, 0),
        };
        if z > 0xFFFF {
            z |= 0xFF00;
        }
        self.set_z(z as u16);
        self.set_w(w as u16);
    }

    /// Instruction `ins` with `data` on the bus. Returns what the bus holds after it.
    fn step(&mut self, mut data: u16, ins: u8) -> u16 {
        match self.state {
            0 | 8 | 10 => self.code = 0,
            1 if self.code == 0x6666 => self.code = 0,
            1 | 3 | 11 => {}
            _ => return data,
        }
        self.code = self.code << 4 | u32::from(ins);
        match (self.state, ins) {
            (_, 0..=3) => self.y = data as i16,
            (0 | 8 | 10, 6) | (0, 5) => self.x = data as i16,
            (1, 6) => self.set_z(data),
            (3, 4 | 6) => self.set_w(data),
            (0 | 3 | 8 | 10, 7) => {
                data = if self.low { self.zw as u16 } else { (self.zw >> 16) as u16 };
                self.low = !self.low;
            }
            (11, 7) => self.set_z(0),
            _ => {}
        }
        self.state = STATES[usize::from(self.state)][usize::from(ins)];
        if self.state == 4 {
            self.multiply();
            self.state = 8;
        } else if self.state == 5 {
            self.divide();
            self.state = 10;
        }
        data
    }
}

/// What the sequencer's latch puts on the bus or loads.
mod mux {
    pub const MULEN: u16 = 0;
    pub const PPSEN: u16 = 1;
    pub const PSSEN: u16 = 2;
    pub const LMSEL: u16 = 3;
    pub const DPROE: u16 = 4;
    pub const PPOE: u16 = 5;
    pub const INSCL: u16 = 6;
    pub const ILDEN: u16 = 7;
}

/// Address bits that load the sequencer's counter, and that step it.
const INSLD: u16 = 0x100;
const CNTST: u16 = 0x80;

/// Which game's board it is: they latch and shift in their own ways.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// TX-1's.
    Tx1,
    /// Buggy Boy's.
    BuggyBoy,
}

/// The arithmetic unit.
#[derive(Clone, Debug)]
pub struct Math {
    kind: Kind,
    /// Data ROMs, and the sequencer's PROMs from word 4000 on.
    rom: Vec<u16>,
    unit: Multiplier,
    promaddr: u16,
    inslatch: u16,
    /// An instruction bit from a word that was read.
    i0: bool,
    ppshift: u16,
    /// TX-1's own latch.
    muxlatch: u16,
    retval: u16,
}

forge_state::state_struct!(Math {
    unit,
    promaddr,
    inslatch,
    i0,
    ppshift,
    muxlatch,
    retval
} skip { kind, rom });

impl Math {
    /// The unit with its data ROMs and PROMs (little-endian words).
    #[must_use]
    pub fn new(kind: Kind, rom: &[u8]) -> Self {
        Self {
            kind,
            rom: rom.as_chunks::<2>().0.iter().map(|w| u16::from_le_bytes(*w)).collect(),
            unit: Multiplier::default(),
            promaddr: 0,
            inslatch: 0,
            i0: false,
            ppshift: 0,
            muxlatch: 0,
            retval: 0,
        }
    }

    /// Reset.
    pub fn reset(&mut self) {
        *self = Self { rom: std::mem::take(&mut self.rom), ..Self::new(self.kind, &[]) };
    }

    #[inline]
    const fn mux(&self) -> u16 {
        self.inslatch >> 3 & 7
    }

    #[inline]
    fn prom(&self) -> u16 {
        self.rom[0x4000 | usize::from(self.promaddr)]
    }

    /// The latched instruction, with the bit from the data.
    #[inline]
    fn instruction(&self) -> u8 {
        let ins = (self.inslatch & 7) as u8;
        ins | u8::from(ins & 4 == 0 && self.i0)
    }

    fn data_rom(&self) -> u16 {
        let page = if self.inslatch & 0x2000 != 0 { self.ppshift } else { self.promaddr << 3 };
        let at = (self.inslatch & 0x1C00) << 1 | page & 0x700 | self.ppshift & 0xFF;
        self.rom[usize::from(at & 0x3FFF)]
    }

    /// TX-1's PAL output that chooses what the shifter's value reads.
    fn o4(&self) -> bool {
        let sd = |bit: u16| self.ppshift >> bit & 1 != 0;
        !sd(9) && !sd(10)
            || sd(7) && sd(10)
            || !sd(8) && sd(9)
            || !sd(7) && sd(8)
            || self.inslatch & 0x200 == 0
            || self.inslatch & 0x1C00 != 0
    }

    /// TX-1's data bus, from its latch or the data ROMs.
    fn selected(&self, o4: bool) -> u16 {
        let dsel = self.inslatch >> 8 & 3;
        match dsel & 2 | dsel & u16::from(o4) ^ 1 {
            0 => self.muxlatch,
            1 => self.data_rom(),
            2 => self.muxlatch.rotate_left(4),
            _ => self.muxlatch.swap_bytes().rotate_left(3),
        }
    }

    /// Steps the sequencer until an instruction says stop.
    fn run(&mut self) {
        let high = |latch: u16| latch & 0x80 == 0;
        let low = |latch: u16| latch & 0x40 == 0;
        let go = |latch: u16| latch & 0x4000 == 0;
        // A PROM without a stop would never end.
        for _ in 0..0x200 {
            let (last, next) = (self.inslatch, self.prom());
            let starts = go(next) && (!go(last) || high(last) && low(next));
            self.inslatch = next & 0x7FFF;
            let mux = self.mux();
            if mux == mux::INSCL {
                self.i0 = false;
            }
            if starts {
                let ins = self.instruction();
                let (high, low) = (high(next), low(next));
                match (self.kind, mux) {
                    (Kind::Tx1, mux::DPROE) => {
                        let data = self.selected(self.o4());
                        self.unit.step(data, ins);
                    }
                    (Kind::BuggyBoy, mux::DPROE) => {
                        let data = self.data_rom();
                        self.unit.step(data, ins);
                    }
                    (Kind::BuggyBoy, mux::PPOE) => {
                        self.ppshift = self.unit.step(self.ppshift, ins);
                    }
                    _ if high || low => {
                        let data = self.unit.step(0, ins);
                        self.load(data, high, low);
                    }
                    (_, mux::PPSEN) => self.ppshift = self.unit.step(self.ppshift, ins),
                    // Pull-ups.
                    _ => {
                        self.unit.step(0xFFFF, ins);
                    }
                }
            }
            if self.kind == Kind::BuggyBoy {
                match self.inslatch >> 8 & 3 {
                    1 => self.ppshift = self.ppshift.rotate_right(4),
                    2 => self.ppshift = self.ppshift.rotate_left(4),
                    _ => {}
                }
            }
            if next & 0x8000 != 0 {
                return;
            }
            self.promaddr = (self.promaddr + 1) & 0x1FF;
        }
    }

    /// Latches the multiplier's result, a part of it or all.
    fn load(&mut self, data: u16, high: bool, low: bool) {
        let takes = if high && low {
            0xFFFF
        } else {
            let lmsel = self.mux() == mux::LMSEL;
            match (self.kind, lmsel, low) {
                (Kind::BuggyBoy, true, true) => 0xFFF0,
                (Kind::BuggyBoy, true, false) => 0x000F,
                (Kind::BuggyBoy, false, true) => 0xF000,
                (Kind::BuggyBoy, false, false) => 0x0FFF,
                (Kind::Tx1, true, true) => 0xFFE0,
                (Kind::Tx1, true, false) => 0x001F,
                (Kind::Tx1, false, low) => match (low, self.o4()) {
                    (true, true) => 0xF000,
                    (true, false) => 0xFFE0,
                    (false, true) => 0x0FFF,
                    (false, false) => 0x001F,
                },
            }
        };
        let latch = match self.kind {
            Kind::Tx1 => &mut self.muxlatch,
            Kind::BuggyBoy => &mut self.ppshift,
        };
        *latch = *latch & !takes | data & takes;
    }

    /// The shifter moves as far as `data` says: right by the bits 11 to 13 in use, or left by bits 7
    /// to 10 (the other way round).
    fn shift(&mut self, data: u16) {
        let length = |v: u16| 16 - v.leading_zeros();
        let right = length(data >> 11 & 7);
        let left = length((data >> 7 & 15).reverse_bits() >> 13);
        self.ppshift = match (self.kind, right) {
            (Kind::BuggyBoy, 0) => self.ppshift.rotate_left(left),
            (Kind::BuggyBoy, _) => self.ppshift.rotate_right(right),
            (Kind::Tx1, 0) => self.ppshift << left,
            (Kind::Tx1, _) => self.ppshift >> right,
        };
    }

    /// The end of an access: it may load or step the sequencer.
    fn after(&mut self, offset: u16) {
        if offset & INSLD != 0 {
            self.promaddr = offset << 2 & 0x1FF;
            self.run();
        } else if offset & CNTST != 0 {
            self.advance();
        }
    }

    fn advance(&mut self) {
        self.promaddr = (self.promaddr + 1) & 0x1FF;
        self.run();
    }

    /// The instruction of an access to the multiplier: the latched one or the address's.
    fn direct(&self, offset: u16) -> u8 {
        if offset & 0x200 != 0 { self.instruction() } else { (offset >> 1 & 7) as u8 }
    }

    /// The processor reads the word at `offset` of the unit's 4 KiB.
    pub fn read(&mut self, offset: u16) -> u16 {
        match offset >> 10 & 3 {
            0 => {
                let ins = self.direct(offset);
                self.retval = self.unit.step(self.retval, ins);
            }
            1 => {
                self.retval = if self.kind == Kind::Tx1 { 0xFFFF } else { self.ppshift };
            }
            2 => {
                let mask = if self.kind == Kind::Tx1 { 0x3FFF } else { 0xFFFF };
                self.retval = if self.mux() == mux::PPSEN { self.ppshift & mask } else { 0xFFFF };
            }
            _ => {
                let mux = self.mux();
                self.retval = match self.kind {
                    Kind::Tx1 => self.selected(mux != mux::LMSEL && self.o4()),
                    Kind::BuggyBoy => self.data_rom(),
                };
                let steps = offset & 0x200 == 0;
                match (self.kind, mux) {
                    (Kind::BuggyBoy, mux::PPSEN) => self.ppshift = self.retval,
                    (Kind::Tx1, mux::PPSEN) if steps => self.ppshift = self.retval & 0x3FFF,
                    (Kind::Tx1, mux::PSSEN) if steps => self.ppshift = self.retval,
                    _ => {}
                }
                if steps && mux != mux::ILDEN {
                    self.advance();
                    if self.kind == Kind::Tx1 {
                        return self.retval;
                    }
                }
            }
        }
        self.after(offset);
        self.retval
    }

    /// The processor writes the word at `offset` of the unit's 4 KiB.
    pub fn write(&mut self, offset: u16, data: u16) {
        match (offset >> 10 & 3, self.kind) {
            (0, _) => {
                let ins = self.direct(offset);
                self.unit.step(data, ins);
            }
            (1, Kind::Tx1) => self.ppshift = data & 0x3FFF,
            (1, Kind::BuggyBoy) => self.ppshift = data,
            (2, Kind::Tx1) => self.shift(data),
            (2, Kind::BuggyBoy) if self.inslatch >> 8 & 3 == 3 => self.shift(data),
            (3, Kind::Tx1) => self.muxlatch = data,
            _ => {}
        }
        self.after(offset);
    }

    /// The processor read `data` from its RAM's or ROM's upper part, which the unit listens to.
    pub fn listen(&mut self, data: u16) {
        match self.mux() {
            mux::ILDEN => {
                self.i0 = data & 0x4000 != 0;
                return;
            }
            mux::MULEN => {
                let ins = self.instruction();
                self.unit.step(data, ins);
            }
            mux::PPSEN => self.ppshift = data,
            mux::PSSEN if self.kind == Kind::Tx1 => {
                self.shift(data);
                self.ppshift &= 0x7FF;
            }
            mux::PSSEN if self.inslatch >> 8 & 3 == 3 => self.shift(data),
            _ => {}
        }
        self.advance();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_multiplier_multiplies_adds_and_divides() {
        let mut m = Multiplier::default();
        // Load X, load Y and multiply; then read Z and W.
        m.step((-300i16) as u16, 6);
        m.step(200, 0);
        assert_eq!(m.zw, -60_000);
        assert_eq!((m.step(0, 7), m.step(0, 7)), ((-60_000 >> 16) as u16, (-60_000i32) as u16));
        // Load X, Z and W, then divide.
        m.step(7, 6);
        m.step(0, 6);
        m.step(100, 4);
        assert_eq!((m.zw >> 16, m.zw & 0xFFFF), (14, 2));
        let mut m = Multiplier { state: 8, zw: 100, x: 7, ..Multiplier::default() };
        m.step(0, 4);
        assert_eq!((m.zw >> 16, m.zw & 0xFFFF), (14, 2));
    }

    #[test]
    fn the_shifter_goes_right_or_left_by_the_bits_in_use() {
        let mut m = Math::new(Kind::BuggyBoy, &[]);
        m.ppshift = 0x1234;
        m.shift(0x1000);
        assert_eq!(m.ppshift, 0x048D);
        m.ppshift = 0x1234;
        m.shift(0x0200);
        assert_eq!(m.ppshift, 0x2468);
    }
}
