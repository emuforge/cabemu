//! The main board's sound memory: two Intel E28F008SA flash chips of 1 MiB, with the commands of
//! its data sheet. Programming and erasing take no time.

use forge_state::{StateIo, Stateful};

const CHIP: usize = 1 << 20;
const BLOCK: usize = 1 << 16;
/// The status register's ready bit.
const READY: u8 = 0x80;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Mode {
    #[default]
    Array,
    Status,
    Identity,
    /// The next write is the byte to program.
    Program,
    /// The next write confirms an erase.
    Erase,
}

impl Mode {
    const ALL: [Self; 5] = [Self::Array, Self::Status, Self::Identity, Self::Program, Self::Erase];
}

/// The two chips, one after the other.
pub struct Flash {
    data: Vec<u8>,
    /// What the chips held at power on, once they hold something else: a savestate keeps their
    /// contents only then.
    original: Option<Vec<u8>>,
    modes: [Mode; 2],
}

impl Flash {
    /// Chips that hold `data`.
    #[must_use]
    pub fn new(mut data: Vec<u8>) -> Self {
        data.resize(2 * CHIP, 0xff);
        Self { data, original: None, modes: [Mode::Array; 2] }
    }

    /// The cells, as the sound chip plays them.
    #[inline(always)]
    #[must_use]
    pub fn cells(&self) -> &[u8] {
        &self.data
    }

    /// Reads a byte.
    #[must_use]
    pub fn read(&self, addr: u32) -> u8 {
        let at = addr as usize % (2 * CHIP);
        match self.modes[at / CHIP] {
            Mode::Array => self.data[at],
            Mode::Identity => [0x89, 0xa2][at & 1],
            _ => READY,
        }
    }

    /// About to change a cell.
    fn keep_original(&mut self) {
        if self.original.is_none() {
            self.original = Some(self.data.clone());
        }
    }

    /// Writes a byte: a command or its data.
    pub fn write(&mut self, addr: u32, val: u8) {
        let at = addr as usize % (2 * CHIP);
        let mode = self.modes[at / CHIP];
        self.modes[at / CHIP] = match (mode, val) {
            (Mode::Program, _) => {
                if self.data[at] & !val != 0 {
                    self.keep_original();
                    self.data[at] &= val;
                }
                Mode::Status
            }
            (Mode::Erase, 0xd0) => {
                self.keep_original();
                self.data[at & !(BLOCK - 1)..][..BLOCK].fill(0xff);
                Mode::Status
            }
            (_, 0x10 | 0x40) => Mode::Program,
            (_, 0x20) => Mode::Erase,
            (_, 0x90) => Mode::Identity,
            (_, 0x70) | (Mode::Erase, _) => Mode::Status,
            (_, 0xff) => Mode::Array,
            (mode, _) => mode,
        };
    }
}

impl Stateful for Flash {
    fn state(&mut self, io: &mut StateIo) {
        for mode in &mut self.modes {
            let mut n = Mode::ALL.iter().position(|m| m == mode).unwrap_or(0) as u8;
            n.state(io);
            *mode = Mode::ALL[usize::from(n) % Mode::ALL.len()];
        }
        let mut changed = self.original.is_some();
        changed.state(io);
        if changed {
            self.keep_original();
            self.data.state(io);
        } else if let Some(original) = self.original.take() {
            self.data = original;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_byte_is_programmed_after_its_command_and_only_clears_bits() {
        let mut f = Flash::new(vec![0xff; 16]);
        for val in [0x40, 0x5a, 0xff] {
            f.write(3, val);
        }
        assert_eq!((f.read(3), f.read(4)), (0x5a, 0xff));
        for val in [0x10, 0x0f, 0x70] {
            f.write(3, val);
        }
        assert_eq!(f.read(3), READY);
        f.write(3, 0xff);
        assert_eq!(f.read(3), 0x0a);
    }

    #[test]
    fn an_erase_clears_one_block_after_its_confirmation() {
        let mut f = Flash::new(vec![0; 2 << 20]);
        f.write(0x11_2345, 0x20);
        f.write(0x11_2345, 0xd0);
        f.write(0x11_2345, 0xff);
        assert_eq!((f.read(0x10_ffff), f.read(0x11_0000)), (0, 0xff));
        assert_eq!((f.read(0x11_ffff), f.read(0x12_0000)), (0xff, 0));
    }

    #[test]
    fn a_state_from_before_a_write_takes_it_back() {
        let mut f = Flash::new(vec![0x55; 2 << 20]);
        let mut io = StateIo::save_into(Vec::new());
        f.state(&mut io);
        let before = io.into_bytes();
        assert!(before.len() < 64);
        for val in [0x40, 0x11, 0xff] {
            f.write(9, val);
        }
        let mut io = StateIo::save_into(Vec::new());
        f.state(&mut io);
        let after = io.into_bytes();
        f.state(&mut StateIo::load(before));
        assert_eq!(f.read(9), 0x55);
        f.state(&mut StateIo::load(after));
        assert_eq!((f.read(9), f.read(8)), (0x11, 0x55));
    }

    #[test]
    fn each_chip_tells_its_own_identity() {
        let mut f = Flash::new(Vec::new());
        f.write(0x10_0000, 0x90);
        assert_eq!((f.read(0x10_0000), f.read(0x10_0001)), (0x89, 0xa2));
        assert_eq!(f.read(0), 0xff);
    }
}
