//! The tests of our System 1 motherboard, behind the self-test switch: the options, the switches, and
//! the cartridge's own pages.

use super::sy1os::{
    CARTRIDGE, COIN_OPTION, COINS_COUNTED, GAME_OPTION, Host, Os, STARTED, TICK, Text, draw, keep,
    kept, set_word, word,
};

/// Jumps that the tests make: the cartridge's pages, and its options.
const PAGE_SLOTS: [u32; 4] = [0x2A, 0x30, 0x36, 0x3C];
const OPTIONS_SLOT: u32 = CARTRIDGE + 0x48;

impl Os {
    // The tests.

    /// The vertical blank in the tests.
    pub(super) fn blank(&mut self, h: &mut dyn Host) {
        h.acknowledge();
        self.every_frame(h);
        self.animate(h);
        set_word(h, TICK, 1);
    }

    /// One turn of the tests' loop, until the next vertical blank; the cartridge's routine to run
    /// next, if any.
    pub(super) fn tests(&mut self, h: &mut dyn Host) -> u32 {
        if word(h, TICK) == 0 {
            return 0;
        }
        set_word(h, TICK, 0);
        let now = !h.switches() & 3 | self.ways;
        let new = now & !std::mem::replace(&mut self.held, now);
        let mut page = self.page;
        // On the options' page the second button goes down a line.
        if new & 1 != 0 || new & 2 != 0 && page != 1 {
            page += 1;
        }
        let pages = PAGE_SLOTS.map(|s| CARTRIDGE + s).into_iter();
        let pages: Vec<u32> = pages.filter(|&s| jump(h, s)).collect();
        // Page 1 is the options, and 2 the switches; then the cartridge's. 0 asks it for its options.
        if usize::from(page) >= 3 + pages.len() {
            page = 1;
        }
        let turned = page != self.page;
        self.page = page;
        if turned {
            self.texts.clear();
            for i in 0..0x800 {
                *h.cell(i) = 0;
            }
            self.line = 0;
            if page < 3 {
                h.clear_picture();
                colors(h);
            }
        }
        match page {
            0 => {
                self.page = 1;
                if jump(h, OPTIONS_SLOT) { OPTIONS_SLOT } else { 0 }
            }
            1 => {
                self.options_page(h, new);
                0
            }
            2 => {
                self.switches_page(h, now);
                0
            }
            _ if turned => {
                say(h, 2, 29, "START: NEXT PAGE", WHITE);
                pages[usize::from(page) - 3]
            }
            _ => 0,
        }
    }

    /// The options: ours, then the cartridge's. A joystick or ball chooses and changes them.
    fn options_page(&mut self, h: &mut dyn Host, new: u16) {
        let mut all = vec![
            Choice::of(COIN_OPTION, 0, 1, "COINS FOR A CREDIT", &["1", "2", "3", "4"]),
            Choice::of(COIN_OPTION, 5, 7, "FREE PLAY", &["NO", "", "", "", "", "", "", "YES"]),
        ];
        all.extend(choices(h, self.options));
        let last = all.len() as u8 - 1;
        if new & 0x8000 != 0 {
            self.line = self.line.checked_sub(1).unwrap_or(last);
        }
        if new & 0x4002 != 0 {
            self.line = if self.line >= last { 0 } else { self.line + 1 };
        }
        let way = i32::from(new & 0x1000 != 0) - i32::from(new & 0x2000 != 0);
        if way != 0 {
            all[usize::from(self.line)].turn(h, way);
        }
        say(h, 2, 1, "OPTIONS", WHITE);
        for (i, c) in all.iter().enumerate() {
            let attr = if i == usize::from(self.line) { MARKED } else { WHITE };
            let row = 3 + i * 2;
            if row < 28 {
                say(h, 2, row, &format!("{:<38.38}", c.name), attr);
                let now = format!("{:<36.36}", c.now(h));
                say(h, 4, row + 1, &now, attr);
            }
        }
        say(h, 2, 28, "JOYSTICK OR START 2: CHOOSE, CHANGE", WHITE);
        say(h, 2, 29, "START 1: NEXT PAGE", WHITE);
    }

    /// The switches, and the coins that were counted.
    fn switches_page(&mut self, h: &mut dyn Host, now: u16) {
        say(h, 2, 1, "SWITCHES", WHITE);
        let names = ["START 1", "START 2"].into_iter().zip([1, 2]);
        let ways =
            ["UP", "DOWN", "LEFT", "RIGHT"].into_iter().zip([0x8000, 0x4000, 0x2000, 0x1000]);
        for (i, (name, bit)) in names.chain(ways).enumerate() {
            let state = if now & bit != 0 { "ON " } else { "OFF" };
            say(h, 2, 3 + i, &format!("{name:<10}{state}"), WHITE);
        }
        for slot in 0..3 {
            let n = kept(h, COINS_COUNTED + slot);
            say(h, 2, 11 + slot as usize, &format!("COINS {}   {n:<10}", slot + 1), WHITE);
        }
        for (i, name) in ["GAMES, 1 PLAYER", "GAMES, 2 PLAYERS"].into_iter().enumerate() {
            let n = kept(h, STARTED + 1 + i as u32);
            say(h, 2, 15 + i, &format!("{name:<18}{n:<10}"), WHITE);
        }
        say(h, 2, 29, "START: NEXT PAGE", WHITE);
    }
}

/// White, and yellow for the second set, on black, until a cartridge sets its own.
pub(super) fn colors(h: &mut dyn Host) {
    for i in 0..0x20 {
        h.color(
            i,
            if i % 4 == 0 {
                0
            } else if i / 4 == 1 {
                0xFFF0
            } else {
                0xFFFF
            },
        );
    }
}

/// The tests' colours: the first set of the characters', and the same on its own ground.
const WHITE: u16 = 0x0000;
const MARKED: u16 = 0x0400;

fn say(h: &mut dyn Host, column: usize, row: usize, text: &str, attr: u16) {
    let text = Text { column, row, letters: text.as_bytes().to_vec() };
    draw(h, &text, Some(attr), false, usize::MAX);
}

/// Whether the cartridge has a routine in this slot of its table.
pub(super) fn jump(h: &dyn Host, slot: u32) -> bool {
    word(h, slot) == 0x4EF9
}

/// An option: where its bits are, and what their values are called. A value without a name is none.
pub(super) struct Choice {
    number: u32,
    first: u8,
    last: u8,
    name: String,
    values: Vec<String>,
}

impl Choice {
    fn of(number: u32, first: u8, last: u8, name: &str, values: &[&str]) -> Self {
        let values = values.iter().map(|&v| v.into()).collect();
        Self { number, first, last, name: name.into(), values }
    }

    fn mask(&self) -> u32 {
        (1 << (self.last - self.first + 1)) - 1
    }

    fn value(&self, h: &dyn Host) -> usize {
        (kept(h, self.number) >> self.first & self.mask()) as usize
    }

    pub(super) fn now(&self, h: &dyn Host) -> &str {
        self.values.get(self.value(h)).map_or("", String::as_str)
    }

    /// The next value that has a name, forwards or backwards.
    pub(super) fn turn(&self, h: &mut dyn Host, way: i32) {
        let count = self.values.len() as i32;
        let mut v = self.value(h) as i32;
        for _ in 0..count {
            v = (v + way).rem_euclid(count);
            if !self.values[v as usize].is_empty() {
                let others = kept(h, self.number) & !(self.mask() << self.first);
                keep(h, self.number, others | (v as u32) << self.first);
                return;
            }
        }
    }
}

/// A cartridge's options at `a`: a byte with the last and the first of its bits, its name, and a name
/// for each value they can have; an option without a name ends them.
pub(super) fn choices(h: &dyn Host, mut a: u32) -> Vec<Choice> {
    let text = |a: &mut u32| {
        let mut s = String::new();
        while h.byte(*a) != 0 && s.len() < 64 {
            s.push(char::from(h.byte(*a) & 0x7F));
            *a += 1;
        }
        *a += 1;
        s
    };
    let mut out = Vec::new();
    while a != 0 && out.len() < 16 {
        let bits = h.byte(a);
        let (first, last) = (bits & 15, bits >> 4);
        a += 1;
        let name = text(&mut a);
        if name.is_empty() || first > last || last - first > 3 {
            break;
        }
        let values = (0..1 << (last - first + 1)).map(|_| text(&mut a)).collect();
        out.push(Choice { number: GAME_OPTION, first, last, name, values });
    }
    out
}
