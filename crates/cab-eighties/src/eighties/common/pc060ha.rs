//! Taito's PC060HA: two bytes each way between a main and a sound processor, a nibble at a time.
//!
//! Port of MAME 0.289's `src/mame/shared/taitosnd.cpp` by Philip Bennett (BSD-3-Clause).

use forge_state::{StateIo, Stateful};

/// The chip.
#[derive(Clone, Debug, Default)]
pub struct Pc060ha {
    to_sound: [u8; 4],
    to_main: [u8; 4],
    main_mode: u8,
    sound_mode: u8,
    /// A bit for each byte that waits: the two for the sound half, then the two for the main one.
    waiting: u8,
    nmi_open: bool,
    /// The sound processor's reset line.
    pub reset: bool,
}

impl Pc060ha {
    /// The level of the sound processor's NMI.
    #[must_use]
    pub const fn nmi(&self) -> bool {
        self.nmi_open && self.waiting & 3 != 0
    }

    /// The main processor sets its mode.
    pub const fn main_port(&mut self, value: u8) {
        self.main_mode = value & 15;
    }

    /// The main processor writes.
    pub const fn main_write(&mut self, value: u8) {
        let m = self.main_mode;
        match m {
            0..=3 => {
                self.to_sound[m as usize] = value & 15;
                self.waiting |= [0, 1, 0, 2][m as usize];
                self.main_mode += 1;
            }
            4 => self.reset = value & 15 != 0,
            _ => {}
        }
    }

    /// The main processor reads.
    pub const fn main_read(&mut self) -> u8 {
        let m = self.main_mode;
        match m {
            0..=3 => {
                self.waiting &= ![0, 4, 0, 8][m as usize];
                self.main_mode += 1;
                self.to_main[m as usize]
            }
            4 => self.waiting,
            _ => 0,
        }
    }

    /// The sound processor sets its mode.
    pub const fn sound_port(&mut self, value: u8) {
        self.sound_mode = value & 15;
    }

    /// The sound processor writes.
    pub const fn sound_write(&mut self, value: u8) {
        let m = self.sound_mode;
        match m {
            0..=3 => {
                self.to_main[m as usize] = value & 15;
                self.waiting |= [0, 4, 0, 8][m as usize];
                self.sound_mode += 1;
            }
            5 => self.nmi_open = false,
            6 => self.nmi_open = true,
            _ => {}
        }
    }

    /// The sound processor reads.
    pub const fn sound_read(&mut self) -> u8 {
        let m = self.sound_mode;
        match m {
            0..=3 => {
                self.waiting &= ![0, 1, 0, 2][m as usize];
                self.sound_mode += 1;
                self.to_sound[m as usize]
            }
            4 => self.waiting,
            _ => 0,
        }
    }
}

impl Stateful for Pc060ha {
    fn state(&mut self, io: &mut StateIo) {
        self.to_sound.state(io);
        self.to_main.state(io);
        self.main_mode.state(io);
        self.sound_mode.state(io);
        self.waiting.state(io);
        self.nmi_open.state(io);
        self.reset.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_byte_waits_until_its_second_half_is_read() {
        let mut c = Pc060ha::default();
        c.sound_port(6);
        c.sound_write(0);
        c.main_port(0);
        c.main_write(0x5);
        assert!(!c.nmi());
        c.main_write(0xA);
        assert!(c.nmi());
        c.sound_port(0);
        assert_eq!([c.sound_read(), c.sound_read()], [5, 10]);
        assert!(!c.nmi());
    }
}
