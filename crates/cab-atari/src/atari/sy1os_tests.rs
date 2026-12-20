//! What the routines of our System 1 motherboard program do, on a bench of their own.

use super::super::sy1code::program;
use super::super::sy1service::choices;
use super::*;

/// A board with a RAM, characters, an EEPROM, and a cartridge's program.
struct Bench {
    ram: Vec<u8>,
    cart: Vec<u8>,
    cells: Vec<u16>,
    eeprom: Vec<u8>,
    sent: Vec<u8>,
    full: bool,
    switches: u16,
}

impl Host for Bench {
    fn byte(&self, a: u32) -> u8 {
        match a {
            0x1_0000..0x2_0000 => self.cart[a as usize - 0x1_0000],
            0x40_0000..0x40_2000 => self.ram[a as usize - 0x40_0000],
            _ => 0,
        }
    }
    fn set_byte(&mut self, a: u32, v: u8) {
        self.ram[a as usize - 0x40_0000] = v;
    }
    fn cell(&mut self, i: usize) -> &mut u16 {
        &mut self.cells[i]
    }
    fn saved(&self, i: usize) -> u8 {
        self.eeprom[i]
    }
    fn save(&mut self, i: usize, v: u8) {
        self.eeprom[i] = v;
    }
    fn send(&mut self, v: u8) -> bool {
        if !self.full {
            self.sent.push(v);
        }
        !self.full
    }
    fn answer(&mut self) -> u8 {
        0
    }
    fn control(&mut self, _: u8) {}
    fn switches(&mut self) -> u16 {
        self.switches
    }
    fn color(&mut self, _: usize, _: u16) {}
    fn wipe(&mut self) {
        self.ram.fill(0);
    }
    fn clear_picture(&mut self) {}
    fn acknowledge(&mut self) {}
}

const SP: u32 = 0x40_1E00;

impl Bench {
    /// A board that has started, with cartridge number 1 and option word `$E002`.
    fn new() -> (Self, Os) {
        let mut b = Self {
            ram: vec![0; 0x2000],
            cart: vec![0; 0x1_0000],
            cells: vec![0; 0x800],
            eeprom: vec![0xFF; 0x200],
            sent: Vec::new(),
            full: false,
            switches: 0xFFFF,
        };
        b.cart[0x6E] = 1;
        b.cart[0x70..0x72].copy_from_slice(&[0xE0, 0x02]);
        let mut os = Os::default();
        os.start(&mut b);
        (b, os)
    }

    /// Calls the routine at `a` as a cartridge does, and returns its answer.
    fn call(&mut self, os: &mut Os, a: u32, args: &[u32]) -> u32 {
        for (i, &v) in args.iter().enumerate() {
            set_long(self, SP + 4 + i as u32 * 4, v);
        }
        let n = (0..CALLS).find(|&n| address(n) == a).unwrap();
        os.call(n, SP, 0, self);
        let high = os.read(ANSWER, false, u64::MAX);
        u32::from(high) << 16 | u32::from(os.read(ANSWER + 2, false, u64::MAX))
    }

    /// Puts a text's structure at `s` and its letters behind it; `more` and `next` chain it.
    fn text(&mut self, s: u32, column: u8, row: u8, text: &[u8], more: u8, next: u32) {
        self.set_byte(s, column);
        self.set_byte(s + 1, row);
        set_long(self, s + 2, s + 12);
        self.set_byte(s + 6, more);
        set_long(self, s + 8, next);
        for (i, &b) in text.iter().chain(&[0]).enumerate() {
            self.set_byte(s + 12 + i as u32, b);
        }
    }

    fn row(&self, row: usize, from: usize, count: usize) -> String {
        let cells = &self.cells[row * 64 + from..][..count];
        cells.iter().map(|&c| if c == 0 { '.' } else { char::from(c as u8) }).collect()
    }

    fn string(&self, a: u32) -> String {
        (a..).map(|a| self.byte(a)).take_while(|&b| b != 0).map(char::from).collect()
    }
}

const S: u32 = 0x40_0100;
const T: u32 = 0x40_0140;

#[test]
fn every_jump_of_the_table_leads_to_code_and_the_pointers_are_the_boards() {
    let rom = program();
    for n in 0..CALLS {
        let a = address(n) as usize / 2;
        let to = usize::from(rom[a + 2]);
        assert_eq!((rom[a], rom[a + 1]), (0x4EF9, 0));
        assert!((0x400..0x1000).contains(&to) && rom[to / 2] != 0);
    }
    assert_eq!(rom[0x1D8 / 2..0x1E0 / 2], [0x82, 0, 0x80, 0]);
    assert_eq!(rom[..2], [0x40, 0x1F00]);
    // The converter's interrupt and the timer objects' go to the cartridge.
    assert_eq!(rom[0x68 / 2..0x70 / 2], [1, 0x18, 1, 0x12]);
}

#[test]
fn texts_stand_where_their_structure_says_and_chains_go_on() {
    let (mut b, mut os) = Bench::new();
    b.text(S, 3, 2, b"EASY", 2, T);
    b.text(T, 4, 3, b"HARD", 1, S);
    b.call(&mut os, 0x142, &[S, 0x3400]);
    assert_eq!((b.row(2, 2, 6), b.row(3, 3, 6)), (".EASY.".into(), ".HARD.".into()));
    assert_eq!(b.cells[2 * 64 + 3], 0x3400 | u16::from(b'E'));
    b.call(&mut os, 0x118, &[S]);
    assert!(b.cells.iter().all(|&c| c == 0));
    // A chain with the mark 1 ends there, unless the cartridge asks for all of it.
    b.text(S, 3, 2, b"EASY", 1, T);
    b.call(&mut os, 0x142, &[S, 0]);
    assert_eq!(b.row(3, 4, 4), "....");
    set_word(&mut b, GO_ON, 1);
    b.call(&mut os, 0x142, &[S, 0]);
    assert_eq!(b.row(3, 4, 4), "HARD");
}

#[test]
fn texts_blink_expire_type_and_climb_by_themselves() {
    let (mut b, mut os) = Bench::new();
    b.text(S, 0, 5, b"AB", 0, 0);
    let frames = |b: &mut Bench, os: &mut Os, n: usize| {
        for _ in 0..n {
            b.call(os, 0x148, &[]);
        }
        b.row(5, 0, 2)
    };
    b.call(&mut os, 0x100, &[S, 0, 20]);
    assert_eq!(frames(&mut b, &mut os, 19), "AB");
    assert_eq!(frames(&mut b, &mut os, 1), "..");
    assert_eq!(frames(&mut b, &mut os, 20), "AB");
    b.call(&mut os, 0x12A, &[S, 0, 3]);
    assert_eq!(frames(&mut b, &mut os, 2), "AB");
    assert_eq!(frames(&mut b, &mut os, 1), "..");
    assert!(os.texts.is_empty());
    b.call(&mut os, 0x130, &[S, 0, 2]);
    assert_eq!(frames(&mut b, &mut os, 2), "A.");
    assert_eq!(frames(&mut b, &mut os, 2), "AB");
    b.call(&mut os, 0x118, &[S]);
    b.call(&mut os, 0x136, &[S, 0, 9]);
    assert_eq!(frames(&mut b, &mut os, 9), "..");
    assert_eq!(b.row(4, 0, 2), "AB");
    b.call(&mut os, 0x118, &[S]);
    assert_eq!(b.row(4, 0, 2), "..");
}

#[test]
fn large_texts_are_two_rows_high_and_are_erased_whole() {
    let (mut b, mut os) = Bench::new();
    b.text(S, 2, 4, b"A.B", 0, 0);
    b.call(&mut os, 0x200, &[S, 0]);
    for row in [4, 5] {
        assert!((2..7).all(|c| b.cells[row * 64 + c] != 0) && b.cells[row * 64 + 7] == 0);
    }
    b.call(&mut os, 0x118, &[S]);
    assert!(b.cells.iter().all(|&c| c == 0));
}

#[test]
fn numbers_are_written_as_each_routine_writes_them() {
    let (mut b, mut os) = Bench::new();
    let mut number = |a: u32, args: &[u32]| {
        b.call(&mut os, a, args);
        b.string(T)
    };
    assert_eq!(number(0x106, &[0x112, T, 2, 1]), "18");
    assert_eq!(number(0x10C, &[0x2000, T, 5, 1]), " 2000");
    assert_eq!(number(0x112, &[14_500, T, 100, 0, 7]), " 14,500");
    assert_eq!(number(0x112, &[7, T, 100, 1, 2]), "07");
    assert_eq!(number(0x112, &[3, T, 100, 2, 3]), "3  ");
    assert_eq!(number(0x112, &[112_300, T, 100, 2, 6]), "112,300");
}

#[test]
fn a_coin_is_a_credit_until_a_game_takes_it() {
    let (mut b, mut os) = Bench::new();
    assert_eq!(b.call(&mut os, 0x1CC, &[1]), 0);
    b.call(&mut os, 0x15A, &[]);
    assert_eq!(b.sent, [COINS]);
    os.take_answer(&mut b, 0);
    b.call(&mut os, 0x15A, &[]);
    os.take_answer(&mut b, 0x01);
    assert_eq!(b.call(&mut os, 0x160, &[]), 12);
    assert_eq!(b.call(&mut os, 0x1CC, &[1]), 1);
    assert_eq!(b.call(&mut os, 0x160, &[]), 0);
    // Two coins for a credit: the counters go round after 3.
    keep(&mut b, COIN_OPTION, 1);
    for v in [2, 3, 0] {
        b.call(&mut os, 0x15A, &[]);
        os.take_answer(&mut b, v);
    }
    assert_eq!(b.call(&mut os, 0x160, &[]), 18);
    assert_eq!((b.call(&mut os, 0x236, &[]), b.call(&mut os, 0x230, &[2])), (2, 1));
    keep(&mut b, COIN_OPTION, 0xE0);
    assert_eq!((b.call(&mut os, 0x160, &[]), b.call(&mut os, 0x236, &[])), (u32::MAX, 0));
    assert_eq!(b.call(&mut os, 0x1CC, &[2]), 1);
}

#[test]
fn answers_that_are_not_the_coins_wait_for_the_cartridge() {
    let (mut b, mut os) = Bench::new();
    os.take_answer(&mut b, 0xFF);
    b.call(&mut os, 0x15A, &[]);
    os.take_answer(&mut b, 0x80);
    assert_eq!(b.call(&mut os, 0x178, &[]), 0xFF);
    assert_eq!(b.call(&mut os, 0x178, &[]), 0x80);
    assert_eq!(b.call(&mut os, 0x178, &[]), u32::MAX);
    // Commands wait while the last one does.
    b.full = true;
    assert_eq!(b.call(&mut os, 0x23C, &[0x20]), 1);
    assert_eq!(b.call(&mut os, 0x242, &[0x21]), 0);
    b.full = false;
    b.call(&mut os, 0x15A, &[]);
    assert_eq!(b.sent[1], 0x20);
}

#[test]
fn high_scores_and_options_stay_and_another_cartridge_starts_afresh() {
    let (mut b, mut os) = Bench::new();
    assert_eq!(b.call(&mut os, 0x1A8, &[0xC]), 0xE002);
    for (i, &c) in b"\0\0\x01\0ABC\0\0\0\x02\0DEF\0".iter().enumerate() {
        b.set_byte(S + i as u32, c);
    }
    b.call(&mut os, 0x1B4, &[0, S]);
    assert_eq!((b.call(&mut os, 0x1C6, &[0x200]), b.call(&mut os, 0x1C6, &[0x100])), (0, 1));
    assert_eq!(b.call(&mut os, 0x1C6, &[0]), 10);
    b.call(&mut os, 0x1B4, &[0, S + 8]);
    b.call(&mut os, 0x1C0, &[0xC, 0x6002]);
    b.call(&mut os, 0x24E, &[S, 1, 1]);
    os.start(&mut b);
    let (first, second) = (b.call(&mut os, 0x1AE, &[0]), b.call(&mut os, 0x1AE, &[1]));
    assert_eq!((long(&b, first), b.string(first + 4)), (0x200, "DEF".into()));
    assert_eq!((long(&b, second), b.string(second + 4)), (0x100, "ABC".into()));
    assert_eq!(b.call(&mut os, 0x1A8, &[0xC]), 0x6002);
    b.call(&mut os, 0x24E, &[T, 1, 0]);
    assert_eq!(b.string(T + 4), "ABC");
    b.cart[0x6E] = 2;
    os.start(&mut b);
    assert_eq!(b.call(&mut os, 0x1A8, &[0xC]), 0xE002);
    assert_eq!(b.call(&mut os, 0x1C6, &[1]), 0);
}

#[test]
fn an_interrupts_call_does_not_take_the_answer_of_the_one_it_interrupts() {
    let (mut b, mut os) = Bench::new();
    os.credit = 5;
    os.call((0x160 - 0x100) / 6, SP, 1_000, &mut b);
    assert_eq!(os.read(BUSY, false, 1_050), 1);
    os.call((0x178 - 0x100) / 6, SP - 100, 1_060, &mut b);
    assert_eq!(os.read(BUSY, false, 1_100), 1);
    assert_eq!(
        (os.read(ANSWER, false, 1_200), os.read(ANSWER + 2, false, 1_200)),
        (0xFFFF, 0xFFFF)
    );
    assert_eq!(os.read(BUSY, false, 1_200), 0);
    assert_eq!((os.read(ANSWER, false, 1_200), os.read(ANSWER + 2, false, 1_200)), (0, 5));
}

#[test]
fn a_cartridges_options_have_a_name_for_each_value() {
    let (mut b, mut os) = Bench::new();
    let list = b"\x21LEVEL\0EASY\0HARD\0\0\0\xFFCLEAR\0NO\0YES\0\0\0";
    b.cart[0x100..0x100 + list.len()].copy_from_slice(list);
    b.call(&mut os, 0x248, &[0x1_0100]);
    let all = choices(&b, os.options);
    assert_eq!(all.len(), 2);
    assert_eq!((all[0].now(&b), all[1].now(&b)), ("HARD", "YES"));
    all[0].turn(&mut b, 1);
    all[1].turn(&mut b, -1);
    assert_eq!(kept(&b, GAME_OPTION), 0x6000);
}

#[test]
fn the_tests_show_the_options_first_and_go_on_with_start() {
    let (mut b, mut os) = Bench::new();
    b.switches = 0xFFBF;
    os.start(&mut b);
    assert_eq!(os.read(TESTING, true, 0), 1);
    for switches in [0xFFBF, 0xFFBF, 0xFFBE] {
        b.switches = switches;
        os.blank(&mut b);
        assert_eq!(os.tests(&mut b), 0);
    }
    assert_eq!(b.row(1, 2, 8), "SWITCHES");
}

#[test]
fn the_saved_layout_is_the_first_one() {
    let mut os = Os { running: vec![(1, 2, (3, 4))], ..Os::default() };
    os.texts.push(Timed::default());
    let mut probe = StateIo::probe();
    os.state(&mut probe);
    let texts = "seq(4,2,1,4,4,4,)seq(4,)";
    let rest = "seq(1,)seq(1,)1,1,opt(1,)opt(1,)4,1,1,1,2,2,1,1,4,}";
    assert_eq!(probe.shape(), format!("S1OSv1{{seq(1,4,8,4,)4,{texts}{rest}"));
}
