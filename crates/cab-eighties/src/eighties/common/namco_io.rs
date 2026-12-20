//! Namco's 56XX and 58XX input chips: four-bit microcontrollers that read the controls, count the
//! coins and leave the results in 16 nibbles of RAM, in a mode that the main processor sets.
//!
//! Port of MAME 0.289's `src/mame/namco/namcoio.cpp` by Nicola Salmoria (BSD-3-Clause).

use forge_state::{StateIo, Stateful};

/// Which chip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// 56XX.
    Io56,
    /// 58XX.
    Io58,
}

/// One chip.
#[derive(Clone, Debug)]
pub struct NamcoIo {
    kind: Kind,
    ram: [u8; 16],
    credits: u8,
    coins: [u8; 2],
    coins_per_credit: [u8; 2],
    credits_per_coin: [u8; 2],
    last_coins: u8,
    last_buttons: u8,
}

/// The next state of the 58XX's check, a 7-bit shift register.
const fn next(n: u8) -> u8 {
    (if n & 1 != 0 { n ^ 0x90 } else { n }) >> 1
}

impl NamcoIo {
    /// A chip at power on.
    #[must_use]
    pub const fn new(kind: Kind) -> Self {
        Self {
            kind,
            ram: [0; 16],
            credits: 0,
            coins: [0; 2],
            coins_per_credit: [1; 2],
            credits_per_coin: [1; 2],
            last_coins: 0,
            last_buttons: 0,
        }
    }

    /// A nibble of its RAM.
    #[must_use]
    pub const fn read(&self, at: u16) -> u8 {
        0xF0 | self.ram[at as usize & 15]
    }

    /// Writes a nibble of its RAM.
    pub const fn write(&mut self, at: u16, value: u8) {
        self.ram[at as usize & 15] = value & 15;
    }

    /// Does what the mode in nibble 8 asks, once a frame. `pins` gives the four input ports (0 is
    /// held down) with output pin 13 low and high. Returns what it puts on its output pins 13 to 16.
    pub fn run(&mut self, pins: impl Fn(bool) -> [u8; 4]) -> Option<u8> {
        let r = self.ram;
        match (self.kind, r[8]) {
            (kind, 1) => {
                let at = if kind == Kind::Io56 { 0 } else { 4 };
                for (i, p) in pins(false).into_iter().enumerate() {
                    self.ram[at + i] = !p & 15;
                }
                return Some(r[9]);
            }
            (_, 2) => {
                self.coins_per_credit = [r[9], r[11]];
                self.credits_per_coin = [r[10], r[12]];
            }
            (Kind::Io56, 4) => self.count_coins(0, pins(false)),
            (Kind::Io58, 3) => self.count_coins(2, pins(false)),
            (Kind::Io56, 7) => (self.ram[2], self.ram[7]) = (0xE, 0x6),
            (Kind::Io56, 8) => {
                let sum: u8 = r[9..].iter().sum();
                (self.ram[0], self.ram[1]) = (sum >> 4, sum & 15);
            }
            (Kind::Io56, 9) | (Kind::Io58, 4) => {
                for (high, at) in [(false, 0), (true, 1)] {
                    for (i, p) in pins(high).into_iter().enumerate() {
                        self.ram[at + i * 2] = !p & 15;
                    }
                }
                return Some(1);
            }
            (Kind::Io58, 5) => self.check(),
            _ => {}
        }
        None
    }

    /// The answer that the games look for at power on.
    fn check(&mut self) {
        let r = self.ram;
        let mut seed = (0..(r[9] << 4 | r[10]) & 0x7F).fold(0x22, |s, _| next(s));
        for answer in &mut self.ram[1..8] {
            let mut n = 0;
            let mut bits = seed;
            for (k, from) in [11, 10, 9, 15, 14, 13, 12].into_iter().enumerate() {
                if bits & 1 != 0 {
                    n ^= !r[from];
                }
                bits = next(bits);
                if k == 0 {
                    seed = bits;
                }
            }
            *answer = !n & 15;
        }
        self.ram[0] = if r[9] == 15 { 15 } else { 0 };
    }

    /// Coins, starts and the controls. The 58XX swaps its first two pairs of results.
    fn count_coins(&mut self, swap: usize, pins: [u8; 4]) {
        let (mut add, mut take) = (0u8, 0u8);
        let held = !pins[0] & 15;
        let new = held & !self.last_coins;
        self.last_coins = held;
        for i in 0..2 {
            if new >> i & 1 == 0 {
                continue;
            }
            self.coins[i] += 1;
            let need = self.coins_per_credit[i];
            if self.coins[i] >= need & 7 {
                add = self.credits_per_coin[i].wrapping_sub(need >> 3);
                self.coins[i] -= need & 7;
            } else if need & 8 != 0 {
                add = 1;
            }
        }
        if new & 8 != 0 {
            add = 1;
        }
        let held = !pins[3] & 15;
        let new = held & !self.last_buttons;
        self.last_buttons = held;
        if self.ram[9] == 0 {
            if new & 4 != 0 {
                take = u8::from(self.credits >= 1);
            } else if new & 8 != 0 && self.credits >= 2 {
                take = 2;
            }
        }
        self.credits = self.credits.wrapping_add(add).wrapping_sub(take);
        self.ram[swap] = (self.credits / 10) & 15;
        self.ram[1 ^ swap] = self.credits % 10;
        // The game clears these two when it has seen them.
        if add != 0 {
            self.ram[2 ^ swap] = add & 15;
        }
        if take != 0 {
            self.ram[3 ^ swap] = take;
        }
        self.ram[4] = !pins[1] & 15;
        self.ram[5] = (held & 5) << 1 | new & 5;
        self.ram[6] = !pins[2] & 15;
        self.ram[7] = held & 10 | (new & 10) >> 1;
    }
}

impl Stateful for NamcoIo {
    fn state(&mut self, io: &mut StateIo) {
        self.ram.state(io);
        self.credits.state(io);
        self.coins.state(io);
        self.coins_per_credit.state(io);
        self.credits_per_coin.state(io);
        self.last_coins.state(io);
        self.last_buttons.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(kind: Kind, mode: u8, rest: [u8; 7]) -> NamcoIo {
        let mut n = NamcoIo::new(kind);
        n.write(8, mode);
        for (i, v) in (9..).zip(rest) {
            n.write(i, v);
        }
        n
    }

    #[test]
    fn the_checks_give_what_the_games_look_for() {
        let answers = |n: &NamcoIo| -> Vec<u8> { (0..8).map(|i| n.read(i) & 15).collect() };
        // Mappy's, Phozon's and Super Pac-Man's questions (`namcoio.cpp`).
        let mut n = with(Kind::Io58, 5, [3, 6, 5, 15, 10, 12, 14]);
        n.run(|_| [15; 4]);
        assert_eq!(answers(&n)[1..], [8, 4, 6, 14, 13, 9, 13]);
        let mut n = with(Kind::Io58, 5, [0, 1, 2, 3, 4, 5, 6]);
        n.run(|_| [15; 4]);
        assert_eq!(answers(&n), [0, 2, 3, 4, 5, 6, 12, 10]);
        let mut n = with(Kind::Io56, 8, [15; 7]);
        n.run(|_| [15; 4]);
        assert_eq!(answers(&n)[..2], [6, 9]);
    }

    #[test]
    fn a_coin_gives_a_credit_and_a_start_takes_it() {
        let mut n = with(Kind::Io58, 3, [0, 1, 0, 0, 0, 0, 0]);
        n.run(|_| [14, 13, 15, 15]);
        // Credits 01 with the increment, and the first stick held to the right.
        assert_eq!([0, 2, 3, 4].map(|i| n.read(i) & 15), [1, 0, 1, 2]);
        n.run(|_| [14, 15, 15, 11]);
        assert_eq!([1, 2, 3].map(|i| n.read(i) & 15), [1, 0, 0]);
    }
}
