//! The 68010 code of our System 1 motherboard: the vectors, the start, and an entry for each routine
//! that hands over to [`super::sy1os::Os`].

use super::sy1os::{
    ANSWER, ANSWERED, BLANK, BUSY, CALLS, CARTRIDGE, CONTROLS, PAGES, PORT, STACK, START, SWITCH,
    TESTING, TICK, WAYS, address,
};

/// The 68010's code and its vectors, as the first 32 KiB of words.
#[must_use]
pub fn program() -> Vec<u16> {
    let mut rom = vec![0u16; 0x4000];
    let mut at = 0x400u32;
    let mut code = |words: &[u16]| {
        let here = at;
        rom[at as usize / 2..][..words.len()].copy_from_slice(words);
        at += words.len() as u32 * 2;
        here
    };
    let port = |n: u32| [((PORT + n * 4) >> 16) as u16, (PORT + n * 4) as u16];
    let word = |a: u32| [((PORT + a) >> 16) as u16, (PORT + a) as u16];
    let to = |a: u32| [(a >> 16) as u16, a as u16];
    // MOVE.L SP,port; TST.W BUSY; BNE back; MOVE.L ANSWER,D0.
    let call = |n: u32| {
        let (p, b, d) = (port(n), word(BUSY), word(ANSWER));
        vec![0x23CF, p[0], p[1], 0x4A79, b[0], b[1], 0x66F2, 0x2039, d[0], d[1]]
    };
    let rts = 0x4E75;
    let rte = code(&[0x4E73]);
    let mut stubs = Vec::new();
    for n in 0..CALLS {
        let mut c = call(n);
        c.push(rts);
        stubs.push(code(&c));
    }
    // The tests: MOVE #$2300,SR; then each page, which is ours (0) or a routine of the cartridge's.
    // MOVEA.L D0,A0; BEQ back; JSR (A0); BRA back.
    let mut c = vec![0x46FC, 0x2700, 0x4FF9, 0x0040, 0x1F00];
    c.extend(&call(START)[..6]);
    c.extend([0x46FC, 0x2300]);
    c.extend(call(PAGES));
    c.extend([0x4A80, 0x67E8, 0x2040, 0x4E90, 0x60E2]);
    let tests = code(&c);
    // The start: the stack, the board as a cartridge expects it, and the cartridge or the tests.
    // MOVE #$2700,SR; LEA STACK,SP; START; TST.W SWITCH; BEQ on; JMP tests; MOVEQ #1,D0; JMP $10000.
    let mut c = vec![0x46FC, 0x2700, 0x4FF9, 0x0040, 0x1F00];
    c.extend(&call(START)[..6]);
    let s = word(SWITCH);
    c.extend([0x4A79, s[0], s[1], 0x6700, 8, 0x4EF9]);
    c.extend(to(tests));
    c.extend([0x7001, 0x4EF9, 0x0001, 0x0000]);
    let start = code(&c);
    // After an exception: LEA STACK,SP; MOVEQ #0,D0; JMP $10024.
    let fault = code(&[0x4FF9, 0x0040, 0x1F00, 0x7000, 0x4EF9, 0x0001, 0x0024]);
    // The vertical blank: TST.W TESTING; BNE ours; JMP $10006. Ours, in the tests: the registers
    // go on the stack, BLANK, and back to the start when the switch is off. Then TST.W CONTROLS; BEQ
    // on; JSR $10042; MOVE.W D0,CONTROLS.
    let (t, p, s, c) = (word(TESTING), port(BLANK), word(SWITCH), word(CONTROLS));
    let mut v = vec![0x4A79, t[0], t[1], 0x6606, 0x4EF9, 0x0001, 0x0006];
    v.extend([0x48E7, 0xFFFE, 0x23CF, p[0], p[1], 0x4A79, s[0], s[1], 0x6606, 0x4EF9]);
    v.extend(to(start));
    v.extend([0x4A79, c[0], c[1], 0x670C, 0x4EB9, 0x0001, 0x0042, 0x33C0, c[0], c[1]]);
    v.extend([0x4CDF, 0x7FFF, 0x4E73]);
    let blank = code(&v);
    // The sound computer's answer.
    let p = port(ANSWERED);
    let answer = code(&[0x23CF, p[0], p[1], 0x4E73]);

    let mut long = |a: u32, v: u32| {
        rom[a as usize / 2] = (v >> 16) as u16;
        rom[a as usize / 2 + 1] = v as u16;
    };
    for v in 2..64 {
        long(v * 4, if v < 16 { fault } else { rte });
    }
    long(0, STACK);
    long(4, start);
    for (level, slot) in [(2, 0x18), (3, 0x12), (6, 0x1E)] {
        long((24 + level) * 4, CARTRIDGE + slot);
    }
    long(28 * 4, blank);
    for (n, &stub) in stubs.iter().enumerate() {
        let a = address(n as u32);
        let target = match a {
            0x17E => answer,
            0x22A => tests,
            _ => stub,
        };
        rom[a as usize / 2..][..3].copy_from_slice(&[0x4EF9, (target >> 16) as u16, target as u16]);
    }
    // The registers and words that a cartridge finds by their addresses.
    for (a, v) in [(0x1D8, 0x82_0000), (0x1DC, 0x80_0000), (0x1E0, WAYS), (0x1E4, TICK)] {
        rom[a as usize / 2] = (v >> 16) as u16;
        rom[a as usize / 2 + 1] = v as u16;
    }
    rom
}
