//! Epos's conversions of the Donkey Kong board (Drakton, Street Heat): the program ROM at
//! 0x0000-0x3FFF goes through one of four decodings, which a counter that every I/O read steps
//! selects (`nintendo/dkong.cpp` init_drakton, init_strtheat, epos_decrypt_rom).

use forge_state::{StateIo, Stateful};

/// The four decoded copies of the program ROM's first 16 KiB and the counter that picks one.
#[derive(Clone, Debug)]
pub(super) struct Epos {
    banks: [Vec<u8>; 4],
    counter: u8,
    reset_counter: u8,
    bank: usize,
}

impl Epos {
    /// The decoder for `shortname`, from the program ROM `rom`, or `None` for other boards.
    pub fn for_set(shortname: &str, rom: &[u8]) -> Option<Self> {
        // Each decoding: the data bits kept as read (the rest inverted), then the bit order.
        let (mods, bs, counter): ([u8; 4], [[u8; 8]; 4], u8) = match shortname {
            "drakton" | "drktnjr" => (
                [0x02, 0x40, 0x8A, 0xC8],
                [
                    [7, 6, 1, 3, 0, 4, 2, 5],
                    [7, 1, 4, 3, 0, 6, 2, 5],
                    [7, 6, 1, 0, 3, 4, 2, 5],
                    [7, 1, 4, 0, 3, 6, 2, 5],
                ],
                0x09,
            ),
            "strtheat" | "strtheata" => (
                [0x03, 0x81, 0x0A, 0x88],
                [
                    [0, 6, 1, 7, 3, 4, 2, 5],
                    [0, 6, 4, 1, 3, 7, 2, 5],
                    [6, 3, 1, 7, 0, 4, 2, 5],
                    [6, 3, 4, 1, 0, 7, 2, 5],
                ],
                0x08,
            ),
            _ => return None,
        };
        let banks = core::array::from_fn(|k| {
            (0..0x4000)
                .map(|a| {
                    let old = rom.get(a).copied().unwrap_or(0);
                    let v = (old & mods[k]) | (!old & !mods[k]);
                    // bitswap<8>(v, b7..b0): output bit 7 takes input bit bs[0], and so on.
                    (0..8).fold(0u8, |acc, i| acc | (((v >> bs[k][i]) & 1) << (7 - i)))
                })
                .collect()
        });
        let mut e = Self { banks, counter, reset_counter: counter, bank: 0 };
        e.reset();
        Some(e)
    }

    /// The counter as the board powers on: 0x09 on Drakton, 0x08 on Street Heat.
    pub fn reset(&mut self) {
        self.counter = self.reset_counter;
        self.bank = usize::from(self.counter & 3);
    }

    /// A program read at `addr` (below 0x4000).
    pub fn read(&self, addr: u16) -> u8 {
        self.banks[self.bank][usize::from(addr & 0x3FFF)]
    }

    /// An I/O read at `port`: an odd port counts down, an even one up, and counts 8 to 0x0B
    /// pick a decoding.
    pub fn io_read(&mut self, port: u8) -> u8 {
        self.counter = if port & 1 != 0 {
            self.counter.wrapping_sub(1) & 0x0F
        } else {
            (self.counter + 1) & 0x0F
        };
        if (0x08..=0x0B).contains(&self.counter) {
            self.bank = usize::from(self.counter & 3);
        }
        0
    }
}

impl Stateful for Epos {
    fn state(&mut self, io: &mut StateIo) {
        self.counter.state(io);
        let mut bank = self.bank as u8;
        bank.state(io);
        self.bank = usize::from(bank & 3);
    }
}
