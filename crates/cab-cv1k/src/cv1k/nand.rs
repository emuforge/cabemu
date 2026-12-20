//! Samsung K9F1G08U0M, the 128 MiB NAND flash with a game's graphics: 1,024 blocks of 64 pages of
//! 2,048 + 64 bytes.
//!
//! Follows MAME 0.289 `src/devices/machine/nandflash.cpp` (Raphael Nabet, BSD-3-Clause), for this
//! chip's commands. Programming and erasing end at once. The dump is never changed: a block that
//! the game writes is copied first, and only such blocks are kept ([`Nand::changes`]).

use std::collections::BTreeMap;

use forge_state::{StateIo, Stateful};

const PAGE: usize = 2048 + 64;
const PAGES: usize = 64;
const BLOCK: usize = PAGE * PAGES;
const BLOCKS: usize = 1024;
/// Bytes of a whole dump.
pub const SIZE: usize = BLOCK * BLOCKS;
const ID: [u8; 4] = [0xEC, 0xF1, 0x00, 0x15];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Mode {
    #[default]
    Idle,
    Read,
    Program,
    /// A column address comes next, for the page being programmed.
    ProgramAt,
    Erase,
    Status,
    Id,
    /// A column address comes next, for the page being read.
    ReadAt,
}

/// The flash chip.
pub struct Nand {
    dump: Vec<u8>,
    changed: BTreeMap<u16, Vec<u8>>,
    mode: Mode,
    page: u32,
    column: u32,
    cycle: u8,
    register: Vec<u8>,
    taken: u32,
    /// Counts writes to the flash, for who keeps its changes (not saved).
    pub writes: u64,
}

impl Nand {
    /// The chip with a dump of all its pages, spare bytes included.
    pub fn new(mut dump: Vec<u8>) -> Self {
        dump.resize(SIZE, 0xFF);
        Self {
            dump,
            changed: BTreeMap::new(),
            mode: Mode::Idle,
            page: 0,
            column: 0,
            cycle: 0,
            register: vec![0xFF; PAGE],
            taken: 0,
            writes: 0,
        }
    }

    /// Back to the power-on state; what is in the flash stays.
    pub fn reset(&mut self) {
        self.mode = Mode::Idle;
        (self.page, self.column, self.cycle, self.taken) = (0, 0, 0, 0);
        self.register.fill(0xFF);
    }

    fn block(&mut self, n: u16) -> &mut Vec<u8> {
        self.writes += 1;
        let at = usize::from(n) * BLOCK;
        self.changed.entry(n).or_insert_with(|| self.dump[at..at + BLOCK].to_vec())
    }

    /// A write to the command latch.
    pub fn command(&mut self, val: u8) {
        self.mode = match val {
            0x00 => {
                self.cycle = 0;
                Mode::Read
            }
            // The page is read into the chip's register, here at once.
            0x30 if self.mode == Mode::Read && self.cycle >= 4 => Mode::Read,
            0x05 if matches!(self.mode, Mode::Read | Mode::ReadAt) => {
                self.cycle = 0;
                Mode::ReadAt
            }
            0xE0 if self.mode == Mode::ReadAt => Mode::ReadAt,
            0x80 => {
                self.cycle = 0;
                self.taken = 0;
                self.register.fill(0xFF);
                Mode::Program
            }
            0x85 if matches!(self.mode, Mode::Program | Mode::ProgramAt) => {
                self.cycle = 0;
                self.taken = 0;
                Mode::ProgramAt
            }
            0x10 | 0x15 if matches!(self.mode, Mode::Program | Mode::ProgramAt) => {
                let page = self.page as usize;
                if page < PAGES * BLOCKS {
                    let reg = std::mem::take(&mut self.register);
                    let at = page % PAGES * PAGE;
                    let block = self.block((page / PAGES) as u16);
                    for (b, r) in block[at..at + PAGE].iter_mut().zip(&reg) {
                        *b &= r;
                    }
                    self.register = reg;
                }
                Mode::Idle
            }
            0x60 => {
                self.page = 0;
                self.cycle = 0;
                Mode::Erase
            }
            0xD0 if self.mode == Mode::Erase => {
                let n = self.page as usize / PAGES;
                if n < BLOCKS {
                    self.block(n as u16).fill(0xFF);
                }
                Mode::Idle
            }
            0x70 => Mode::Status,
            0x90 => {
                self.cycle = 0;
                Mode::Id
            }
            _ => Mode::Idle,
        };
    }

    /// A write to the address latch: two cycles of column, two of page, low byte first.
    pub fn address(&mut self, val: u8) {
        let put = |v: &mut u32, n: u8| {
            let s = u32::from(n) * 8;
            *v = *v & !(0xFF << s) | u32::from(val) << s;
        };
        match (self.mode, self.cycle) {
            (Mode::Read | Mode::Program, c) => {
                if c == 0 {
                    self.page = 0;
                }
                match c {
                    0 | 1 => put(&mut self.column, c),
                    2 | 3 => put(&mut self.page, c - 2),
                    _ => {}
                }
            }
            (Mode::ReadAt | Mode::ProgramAt, c @ (0 | 1)) => put(&mut self.column, c),
            (Mode::Erase, c @ (0 | 1)) => put(&mut self.page, c),
            (Mode::Id, 0) => self.column = u32::from(val),
            _ => {}
        }
        self.cycle = self.cycle.saturating_add(1);
    }

    /// Reads the data port.
    pub fn read(&mut self) -> u8 {
        let col = self.column as usize;
        match self.mode {
            Mode::Read | Mode::ReadAt => {
                self.column = self.column.wrapping_add(1);
                let page = self.page as usize;
                if col >= PAGE || page >= PAGES * BLOCKS {
                    return 0xFF;
                }
                match self.changed.get(&((page / PAGES) as u16)) {
                    Some(b) => b[page % PAGES * PAGE + col],
                    None => self.dump[page * PAGE + col],
                }
            }
            // Ready, and not protected.
            Mode::Status => 0xC0,
            Mode::Id => {
                self.column = self.column.wrapping_add(1);
                ID.get(col).copied().unwrap_or(0)
            }
            _ => 0,
        }
    }

    /// Writes the data port.
    pub fn write(&mut self, val: u8) {
        if matches!(self.mode, Mode::Program | Mode::ProgramAt) {
            if (self.taken as usize) < PAGE
                && let Some(b) = self.register.get_mut(self.column as usize)
            {
                *b = val;
            }
            self.taken += 1;
            self.column += 1;
            if self.column as usize == PAGE {
                self.column = 0;
            }
        }
    }

    /// The blocks that are not as in the dump, each its number (two bytes, low first) and its
    /// bytes, after one another.
    pub fn changes(&self, out: &mut Vec<u8>) {
        for (n, data) in &self.changed {
            let at = usize::from(*n) * BLOCK;
            if data[..] != self.dump[at..at + BLOCK] {
                out.extend_from_slice(&n.to_le_bytes());
                out.extend_from_slice(data);
            }
        }
    }

    /// Takes back what [`Nand::changes`] gave.
    pub fn load_changes(&mut self, bytes: &[u8]) {
        self.changed.clear();
        for c in bytes.as_chunks::<{ 2 + BLOCK }>().0 {
            let n = u16::from_le_bytes([c[0], c[1]]);
            if usize::from(n) < BLOCKS {
                self.changed.insert(n, c[2..].to_vec());
            }
        }
        self.writes += 1;
    }
}

impl Stateful for Nand {
    fn state(&mut self, io: &mut StateIo) {
        let mut mode = self.mode as u8;
        mode.state(io);
        if io.loading() {
            use Mode::*;
            self.mode =
                [Idle, Read, Program, ProgramAt, Erase, Status, Id, ReadAt][usize::from(mode & 7)];
        }
        self.page.state(io);
        self.column.state(io);
        self.cycle.state(io);
        self.taken.state(io);
        io.bytes(&mut self.register);
        let mut changes = Vec::new();
        if !io.loading() {
            self.changes(&mut changes);
        }
        io.blob(&mut changes);
        if io.loading() {
            self.load_changes(&changes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(n: &mut Nand, page: u16, column: u16, len: usize) -> Vec<u8> {
        n.command(0);
        for b in column.to_le_bytes().into_iter().chain(page.to_le_bytes()) {
            n.address(b);
        }
        n.command(0x30);
        (0..len).map(|_| n.read()).collect()
    }

    #[test]
    fn programming_clears_bits_and_only_changed_blocks_are_kept() {
        let mut n = Nand::new(vec![0xF0; SIZE]);
        n.command(0x90);
        n.address(0);
        assert_eq!([n.read(), n.read()], [0xEC, 0xF1]);
        assert_eq!(read(&mut n, 65, 2110, 3), [0xF0, 0xF0, 0xFF]);

        n.command(0x80);
        for b in [4, 0, 65, 0] {
            n.address(b);
        }
        n.write(0x9A);
        n.command(0x10);
        assert_eq!(read(&mut n, 65, 3, 3), [0xF0, 0x90, 0xF0]);

        let mut kept = Vec::new();
        n.changes(&mut kept);
        assert_eq!(kept.len(), 2 + BLOCK);
        let mut m = Nand::new(vec![0xF0; SIZE]);
        m.load_changes(&kept);
        assert_eq!(read(&mut m, 65, 4, 1), [0x90]);

        n.command(0x60);
        n.address(65);
        n.address(0);
        n.command(0xD0);
        assert_eq!(read(&mut n, 64, 0, 1), [0xFF]);
        assert_eq!(read(&mut n, 128, 0, 1), [0xF0]);
    }
}
