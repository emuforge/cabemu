//! SunA's encrypted program ROMs: an address line swap in some 4 KiB, and data lines that depend on
//! the address and on whether an opcode is fetched.

use super::Game;
use crate::eighties::common::roms::wired;

/// The program as it is read, and as its opcodes are fetched.
pub struct Program {
    pub data: Vec<u8>,
    pub opcodes: Vec<u8>,
}

/// Whether bit `n` of `table` is set, the first bit first.
const fn marked<const N: usize>(table: &[u8; N], n: usize) -> bool {
    table[n] != 0
}

fn data_lines(v: u8, lines: &[u32; 8]) -> u8 {
    wired(usize::from(v), lines) as u8
}

const TWO_AND_ONE: [u32; 8] = [7, 6, 5, 3, 4, 2, 1, 0];
const TURNED: [u32; 8] = [5, 6, 7, 4, 3, 2, 1, 0];
const BOTH: [u32; 8] = [5, 6, 7, 3, 4, 2, 1, 0];
const MIDDLE: [u32; 8] = [7, 2, 3, 4, 5, 6, 1, 0];
const LOW: [u32; 8] = [7, 6, 5, 4, 3, 2, 0, 1];

/// Swaps two neighbouring address lines, `low` and the next, in the 4 KiB parts in `parts`.
fn swap_lines(rom: &mut [u8], low: u32, parts: &[usize]) {
    let before = rom.to_vec();
    for &part in parts {
        for i in part << 12..(part + 1) << 12 {
            let swap = (i >> low ^ i >> (low + 1)) & 1;
            rom[i] = before[i ^ swap << low ^ swap << (low + 1)];
        }
    }
}

/// The program of `game`.
pub fn program(game: Game, rom: &[u8]) -> Program {
    let mut data = rom.to_vec();
    data.resize(if game == Game::BrickZone { 0x9_0000 } else { 0x5_0000 }, 0);
    match game {
        Game::HardHead => {
            const TABLE: [u8; 8] = [1, 1, 0, 1, 1, 1, 1, 0];
            for (i, v) in data[..0x8000].iter_mut().enumerate() {
                if marked(&TABLE, i >> 10 & 3 | i >> 12 & 4) {
                    *v = data_lines(*v, &TWO_AND_ONE) ^ 0x58;
                }
            }
            let opcodes = data.clone();
            Program { data, opcodes }
        }
        Game::HardHead2 => {
            swap_lines(&mut data, 6, &[0, 1, 2, 3, 6, 7, 0x10, 0x11, 0x1C, 0x1D]);
            swap_lines(&mut data, 6, &[0x40, 0x41, 0x48, 0x49, 0x4C, 0x4D]);
            const SWAP: [u8; 32] = [
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, //
                1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 0, 0,
            ];
            const XOR: [u8; 32] = [
                4, 4, 0, 4, 0, 4, 0, 0, 4, 0x45, 0, 4, 0, 4, 0, 0, //
                4, 0x45, 0, 4, 0, 4, 0, 0, 4, 4, 0, 4, 0, 4, 0, 0,
            ];
            let mut opcodes = data.clone();
            for (i, v) in opcodes[..0x8000].iter_mut().enumerate() {
                let t = i & 1 | i >> 9 & 2 | i >> 10 & 0x1C;
                *v = data_lines(*v, &TWO_AND_ONE) ^ 0x41 ^ XOR[t];
                if marked(&SWAP, t) {
                    *v = data_lines(*v, &TURNED);
                }
            }
            turn_data(&mut data, &[1, 1, 0, 1, 0, 1, 1, 0], 0x41);
            Program { data, opcodes }
        }
        Game::StarFighter => {
            swap_lines(&mut data, 6, &[0, 1, 2, 3, 4, 5, 0x48, 0x49]);
            let mut swap = [0; 32];
            (swap[9], swap[17]) = (1, 1);
            const XOR: [u8; 32] = [
                0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0x41, 1, 0, 0, 0, 0, //
                1, 1, 0x41, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            ];
            let mut opcodes = opcodes(&data, &swap, &XOR, 0x45);
            turn_data(&mut data, &[1, 1, 0, 1, 0, 1, 1, 0], 0x45);
            // A protection check and two routines that switch the work RAM off, as MAME mends them.
            opcodes[0x07C0] = 0xC9;
            opcodes[0x2696] = 0xC9;
            opcodes[0x4E9A] = 0;
            Program { data, opcodes }
        }
        Game::SparkMan => {
            swap_lines(&mut data, 7, &[0, 1, 2, 3, 6, 7, 0x48, 0x49]);
            let mut swap = [0; 32];
            for i in [12, 13, 15, 25] {
                swap[i] = 1;
            }
            let mut xor = [0; 32];
            xor[26] = 0x40;
            let mut opcodes = opcodes(&data, &swap, &xor, 0x44);
            turn_data(&mut data, &[1, 1, 1, 0, 1, 1, 0, 1], 0x44);
            opcodes[0x0EE0..0x0EE3].fill(0);
            opcodes[0x1AC3..0x1AC6].fill(0);
            Program { data, opcodes }
        }
        Game::BrickZone => brick_zone(data),
    }
}

fn opcodes(data: &[u8], swap: &[u8; 32], xor: &[u8; 32], key: u8) -> Vec<u8> {
    let mut out = data.to_vec();
    for (i, v) in out[..0x8000].iter_mut().enumerate() {
        let t = i >> 10;
        *v = data_lines(*v, &BOTH) ^ key ^ xor[t];
        if marked(swap, t) {
            *v = data_lines(*v, &TURNED) ^ 4;
        }
    }
    out
}

/// The data of the first 32 KiB, changed in some 4 KiB parts.
fn turn_data(data: &mut [u8], parts: &[u8; 8], key: u8) {
    for (i, v) in data[..0x8000].iter_mut().enumerate() {
        if marked(parts, i >> 12) {
            *v = data_lines(*v, &TURNED) ^ key;
        }
    }
}

fn brick_zone(mut data: Vec<u8>) -> Program {
    const OPCODES: [u8; 8] = [1, 1, 1, 0, 0, 1, 1, 0];
    const DATA: [u8; 16] = [1, 1, 1, 0, 0, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1];
    let mut opcodes = data.clone();
    for i in 0..0x5_0000 {
        let opcode = marked(&OPCODES, i >> 2 & 3 | i >> 4 & 4);
        let turned = i < 0x8000 && marked(&DATA, i & 3 | i >> 1 & 4 | i >> 7 & 8);
        let mut x = data[i];
        if turned {
            x = data_lines(x, &LOW);
            data[i] = data_lines(x, &MIDDLE) ^ 0x10;
        }
        if opcode {
            x ^= 0x80;
        }
        if opcode || turned {
            x = data_lines(x, &MIDDLE) ^ 0x10;
        }
        opcodes[i] = x;
        if i >= 0x1_0000 {
            data[i + 0x4_0000] = data[i] ^ 0x44;
        }
    }
    // Writes and stops of the protection, as MAME mends them.
    opcodes[0x11CC..0x11CF].fill(0);
    opcodes[0x335B] = 0xC9;
    opcodes[0x1442] = 0xC9;
    opcodes[0x24C6] = 0;
    opcodes[0x25A4] = 0;
    Program { data, opcodes }
}
