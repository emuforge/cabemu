//! Pole Position's I/O chips behind the Namco 06XX: the 51XX (coins, credits and switches), the 53XX
//! (steering and switches), the 52XX (speech) and the [54XX](super::namco54).
//!
//! The 06XX is from MAME 0.289's `namco/namco06.cpp` (BSD-3-Clause, Mike Harris and Aaron Giles). The
//! other chips are Fujitsu microcontrollers with Namco's own programs, which are neither needed nor
//! read here: each is written from what MAME's drivers say of it (`namco/namco51.cpp` to
//! `namco53.cpp`, the same authors) and what it does at its pins there.

use forge_state::{StateIo, Stateful};

use super::namco54::Namco54xx;

/// Main CPU cycles of the 06XX's clock (48 kHz).
const CLOCK: u64 = 64;

/// The 51XX: it counts coins and hands out the switches.
#[derive(Clone, Debug)]
struct Namco51xx {
    /// Parameters of a command still to come, and those that came.
    left: u8,
    /// Coins for `[1]` credits, then the same for the second chute.
    coinage: [u8; 4],
    /// It keeps the credits (command 2); otherwise it passes the switches on (command 5).
    counts: bool,
    /// A game was started: its answers have the buttons.
    started: bool,
    credits: u8,
    coins: [u8; 2],
    /// The switches as it last saw them, and those its answers are from.
    seen: u8,
    switches: u8,
    /// Switches that closed at the last blank.
    pressed: u8,
    answer: [u8; 3],
}

forge_state::state_struct!(Namco51xx {
    left,
    coinage,
    counts,
    started,
    credits,
    coins,
    seen,
    switches,
    pressed,
    answer
});

impl Namco51xx {
    const fn new() -> Self {
        Self {
            left: 0,
            coinage: [1; 4],
            counts: false,
            started: false,
            credits: 0,
            coins: [0; 2],
            seen: 0xFF,
            switches: 0xFF,
            pressed: 0,
            answer: [0xFF; 3],
        }
    }

    fn write(&mut self, data: u8) {
        let data = data & 7;
        if self.left > 0 {
            self.coinage[usize::from(4 - self.left)] = data;
            self.left -= 1;
            return;
        }
        match data {
            1 => {
                self.left = 4;
                self.credits = 0;
            }
            2 => {
                (self.counts, self.started) = (true, false);
                self.answer[0] = 0;
            }
            5 => self.counts = false,
            _ => {}
        }
    }

    /// The vertical blank's end: gets its three answers ready from the switches it saw at the last
    /// one, and looks at them again: `sw` (low when closed), and the DIP switches on its joystick
    /// inputs. A button's edge and the first game show one blank after the switch.
    fn blank(&mut self, sw: u8, dips: u8) {
        let sw = std::mem::replace(&mut self.seen, sw);
        let before = self.pressed;
        self.pressed = self.switches & !sw;
        self.switches = sw;
        if !self.counts {
            self.answer = [sw, dips, 0xFF];
            return;
        }
        if sw & 0x80 == 0 {
            self.answer = [0xBB, dips, 0xFF];
            return;
        }
        let button = |bit: u8| {
            (if sw & bit != 0 { 0x20 } else { 0 }) | if before & bit == 0 { 0x10 } else { 0 }
        };
        let [_, one, two] = &mut self.answer;
        (*one, *two) = if self.started {
            (button(1) | dips & 15, button(2) | dips >> 4)
        } else {
            (dips, 0xFF)
        };
        let free = self.coinage[0] == 0;
        for chute in 0..2 {
            if self.pressed & 0x10 << chute != 0 {
                self.coins[chute] += 1;
                if self.coins[chute] >= self.coinage[chute * 2] {
                    self.coins[chute] = 0;
                    self.credits += self.coinage[chute * 2 + 1];
                }
            }
        }
        self.credits += u8::from(self.pressed & 0x40 != 0);
        self.credits = self.credits.min(99);
        if self.pressed & 4 != 0 && (free || self.credits > 0) {
            self.credits = self.credits.saturating_sub(1);
            self.started = true;
        }
        self.answer[0] = if free { 0xA0 } else { ((self.credits / 10) << 4) | (self.credits % 10) };
    }
}

/// The 52XX: it plays 4-bit samples at 4 kHz from its ROMs. Their first 16 bytes are the low
/// halves of the samples' addresses and the next 16 the high ones; each ends at the next one's
/// paragraph, and its bytes play their low nibble first.
#[derive(Clone, Debug)]
pub struct Namco52xx {
    rom: Vec<u8>,
    /// The next nibble, and the end.
    at: u32,
    end: u32,
    part: u32,
    out: u8,
}

impl Namco52xx {
    /// The chip with its sample ROMs.
    #[must_use]
    pub const fn new(rom: Vec<u8>) -> Self {
        Self { rom, at: 0, end: 0, part: 0, out: 8 }
    }

    /// Command `data`: sample 1 to 15, or 0 for none. It does not listen while it plays.
    fn write(&mut self, data: u8) {
        let n = usize::from(data & 15);
        if n == 0 || self.at < self.end {
            return;
        }
        let address = |i: usize| {
            u32::from(self.rom.get(i).copied().unwrap_or(0))
                | u32::from(self.rom.get(i + 16).copied().unwrap_or(0)) << 8
        };
        (self.at, self.end) = (address(n - 1) * 2, (address(n) & !15) * 2);
        self.part = 0;
    }

    /// Whether it plays nothing.
    #[must_use]
    pub const fn silent(&self) -> bool {
        self.at >= self.end
    }

    /// The 4-bit output for the next sample of `hz`.
    pub fn sample(&mut self, hz: u32) -> u8 {
        if self.silent() {
            return self.out;
        }
        let byte = self.rom.get((self.at >> 1) as usize).copied().unwrap_or(0x88);
        self.out = if self.at & 1 == 0 { byte & 15 } else { byte >> 4 };
        self.part += 4000;
        if self.part >= hz {
            self.part -= hz;
            self.at += 1;
        }
        self.out
    }
}

impl Stateful for Namco52xx {
    fn state(&mut self, io: &mut StateIo) {
        self.at.state(io);
        self.end.state(io);
        self.part.state(io);
        self.out.state(io);
    }
}

/// What the chips read from the board.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pins {
    /// Switches, low when closed: gear lever, start, coins, service and test.
    pub switches: u8,
    /// DIP switch banks A and B.
    pub dips: [u8; 2],
    /// Where the steering wheel stands.
    pub wheel: u8,
}

/// The 06XX and the chips on it.
#[derive(Clone, Debug)]
pub struct NamcoIo {
    control: u8,
    /// The clock's phase, and a read's first pulse that gives no NMI.
    low: bool,
    stretch: bool,
    /// The cycle of the clock's next edge and the cycles between two.
    edge: u64,
    half: u64,
    nmi: bool,
    /// The chips run.
    running: bool,
    coins: Namco51xx,
    /// The 53XX's count of the wheel's steps, when it last looked.
    wheel: (u8, u64),
    answer: [u8; 8],
    read: u8,
    /// The speech chip.
    pub speech: Namco52xx,
    /// The noise chip.
    pub noise: Namco54xx,
    /// Pole Position's switches and wheel.
    pub pins: Pins,
}

impl NamcoIo {
    /// The chips at power on, with the speech chip's ROMs.
    #[must_use]
    pub const fn new(speech: Vec<u8>) -> Self {
        Self {
            control: 0,
            low: false,
            stretch: false,
            edge: u64::MAX,
            half: 0,
            nmi: false,
            running: false,
            coins: Namco51xx::new(),
            wheel: (0, 0),
            answer: [0xFF; 8],
            read: 0,
            speech: Namco52xx::new(speech),
            noise: Namco54xx::new(),
            pins: Pins { switches: 0xFF, dips: [0xFF; 2], wheel: 0 },
        }
    }

    /// Power on.
    pub fn reset(&mut self) {
        *self = Self::new(std::mem::take(&mut self.speech.rom));
    }

    /// The reset line of the four chips (high lets them run).
    pub fn set_running(&mut self, on: bool) {
        if !on {
            self.coins = Namco51xx::new();
            self.wheel = (self.pins.wheel, 0);
            (self.speech.at, self.speech.end) = (0, 0);
            self.noise = Namco54xx::new();
        }
        self.running = on;
    }

    /// The end of the vertical blank, on the 51XX's timer pin.
    pub fn blank(&mut self) {
        if self.running {
            self.coins.blank(self.pins.switches, self.pins.dips[1]);
        }
    }

    /// The cycle at which an NMI may come.
    #[inline]
    #[must_use]
    pub const fn next(&self) -> u64 {
        if self.nmi { 0 } else { self.edge }
    }

    /// Whether the NMI line fell up to cycle `at`.
    #[inline]
    pub fn take_nmi(&mut self, at: u64) -> bool {
        while self.edge <= at {
            self.low = !self.low;
            if self.low {
                if self.stretch {
                    self.listen(at);
                } else {
                    self.nmi = true;
                }
            }
            self.stretch = false;
            self.edge += self.half;
        }
        std::mem::take(&mut self.nmi)
    }

    /// The chips that a read selects get their answers ready.
    fn listen(&mut self, at: u64) {
        self.read = 0;
        self.answer = [0xFF; 8];
        if !self.running {
            return;
        }
        let Pins { dips, wheel, .. } = self.pins;
        if self.control & 1 != 0 {
            self.coins.left = 0;
            self.answer[..3].copy_from_slice(&self.coins.answer);
        }
        if self.control & 2 != 0 {
            // It follows the wheel's pulses, two in a millisecond at the most.
            let most = ((at - self.wheel.1.min(at)) / 1536).min(127) as i8;
            let by = (wheel.wrapping_sub(self.wheel.0) as i8).clamp(-most, most);
            self.wheel = (self.wheel.0.wrapping_add(by as u8), at);
            let a = dips[0];
            self.answer = [self.wheel.0, 0, 0, 0, a, a, a << 4, a];
        }
    }

    /// The data port, read.
    pub fn data(&mut self) -> u8 {
        if self.control & 0x10 == 0 {
            return 0;
        }
        if self.control & 15 == 0 {
            return 0xFF;
        }
        let v = self.answer[usize::from(self.read & 7)];
        self.read = self.read.wrapping_add(1);
        v
    }

    /// The data port, written.
    pub fn set_data(&mut self, data: u8) {
        if self.control & 0x10 != 0 || !self.running {
            return;
        }
        if self.control & 1 != 0 {
            self.coins.write(data);
        }
        if self.control & 4 != 0 {
            self.speech.write(data);
        }
        if self.control & 8 != 0 {
            self.noise.write(data);
        }
    }

    /// The control port, read.
    #[must_use]
    pub const fn control(&self) -> u8 {
        self.control
    }

    /// The control port, written at cycle `at`.
    pub fn set_control(&mut self, data: u8, at: u64) {
        self.control = data;
        let divide = data >> 5;
        if divide == 0 {
            (self.edge, self.low) = (u64::MAX, false);
        } else {
            self.stretch = data & 0x10 != 0;
            self.half = (CLOCK / 2) << divide;
            self.edge = (at / CLOCK + 1) * CLOCK;
        }
    }

    /// The main CPU's clock goes from cycle `from` to `to`.
    pub fn set_cycles(&mut self, from: u64, to: u64) {
        if self.edge != u64::MAX {
            self.edge = to + self.edge.saturating_sub(from);
        }
        self.wheel.1 = to;
    }
}

impl Stateful for NamcoIo {
    fn state(&mut self, io: &mut StateIo) {
        self.control.state(io);
        self.low.state(io);
        self.stretch.state(io);
        self.edge.state(io);
        self.half.state(io);
        self.nmi.state(io);
        self.running.state(io);
        self.coins.state(io);
        self.wheel.state(io);
        self.answer.state(io);
        self.read.state(io);
        self.speech.state(io);
        self.noise.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Selects with `control`, then gives the cycles of the first NMIs.
    fn pulses(io: &mut NamcoIo, control: u8, at: u64, count: usize) -> Vec<u64> {
        io.set_control(control, at);
        let mut out = Vec::new();
        let mut now = at;
        while out.len() < count {
            now = now.max(io.next());
            if io.take_nmi(now) {
                out.push(now);
            }
        }
        out
    }

    fn chips() -> NamcoIo {
        let mut io = NamcoIo::new(vec![0; 0x40]);
        io.set_running(true);
        io
    }

    #[test]
    fn a_write_starts_at_the_next_clock_and_a_read_one_pulse_later() {
        let mut io = chips();
        assert_eq!(pulses(&mut io, 0x88, 100, 3), [128, 128 + 1024, 128 + 2048]);
        io.set_control(0x10, 100);
        assert_eq!(pulses(&mut io, 0x71, 100, 2), [128 + 512, 128 + 1024]);
    }

    #[test]
    fn a_coin_gives_a_credit_that_the_start_line_takes() {
        let mut io = chips();
        for b in [1, 1, 1, 1, 1, 2, 3, 3] {
            io.coins.write(b);
        }
        let mut answers = |sw: u8| {
            io.coins.seen = sw;
            io.coins.blank(sw, 0x74);
            io.coins.answer
        };
        assert_eq!(answers(0xFF), [0x00, 0x74, 0xFF]);
        assert_eq!(answers(0xEF), [0x01, 0x74, 0xFF]);
        assert_eq!(answers(0xFB), [0x00, 0x74, 0xFF]);
        assert_eq!(answers(0xFB), [0x00, 0x34, 0x37]);
        // The gear lever: held, then its edge.
        assert_eq!(answers(0xF9), [0x00, 0x34, 0x17]);
        assert_eq!(answers(0xF9), [0x00, 0x34, 0x07]);
        assert_eq!(answers(0xF9), [0x00, 0x34, 0x17]);
    }

    #[test]
    fn speech_plays_from_its_table_to_the_next_entry() {
        let mut rom = vec![0x21; 0x80];
        rom[..32].fill(0);
        (rom[0], rom[1]) = (0x20, 0x45);
        let mut s = Namco52xx::new(rom);
        s.write(1);
        assert_eq!((s.at, s.end), (0x40, 0x80));
        let out: Vec<u8> = (0..4).map(|_| s.sample(4000)).collect();
        assert_eq!(out, [1, 2, 1, 2]);
    }
}
