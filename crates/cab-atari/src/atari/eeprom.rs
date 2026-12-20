//! The parallel EEPROM (2804, 2816) of Atari's boards, locked again after every write.
//!
//! Follows MAME 0.289's `machine/eeprompar.cpp` (BSD-3-Clause, Aaron Giles).

use forge_state::{StateIo, Stateful};

/// A byte-wide EEPROM behind a flip-flop that lets one write through.
#[derive(Clone, Debug)]
pub struct Eeprom {
    data: Vec<u8>,
    open: bool,
    /// What a read finds while a write may come: nothing drives the bus then.
    idle: u8,
}

impl Eeprom {
    /// An erased EEPROM of `size` bytes, on a bus that reads `idle` when nothing drives it.
    #[must_use]
    pub fn new(size: usize, idle: u8) -> Self {
        Self { data: vec![0xFF; size], open: false, idle }
    }

    /// Locks it, as a reset does.
    pub fn reset(&mut self) {
        self.open = false;
    }

    /// The byte at `at`.
    #[inline]
    #[must_use]
    pub fn read(&self, at: usize) -> u8 {
        if self.open { self.idle } else { self.data.get(at).copied().unwrap_or(0xFF) }
    }

    /// Lets the next write through.
    pub fn unlock(&mut self) {
        self.open = true;
    }

    /// Writes `v` at `at`, if it is unlocked, and locks it.
    pub fn write(&mut self, at: usize, v: u8) {
        if std::mem::take(&mut self.open)
            && let Some(d) = self.data.get_mut(at)
        {
            *d = v;
        }
    }

    /// Everything in it.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Puts back what was kept.
    pub fn load(&mut self, kept: &[u8]) {
        let n = kept.len().min(self.data.len());
        self.data[..n].copy_from_slice(&kept[..n]);
    }
}

impl Stateful for Eeprom {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.data);
        self.open.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_write_goes_through_after_each_unlock() {
        let mut e = Eeprom::new(4, 0);
        e.write(1, 5);
        assert_eq!(e.read(1), 0xFF);
        e.unlock();
        assert_eq!(e.read(1), 0);
        e.write(1, 5);
        e.write(2, 6);
        assert_eq!(e.data(), [0xFF, 5, 0xFF, 0xFF]);
    }
}
