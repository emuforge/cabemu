//! Our replacements for the programs of Taito C-Chips (`TC0030CMD`) that hand the 68000 a
//! game's data. Each reads its tables from the game's own C-Chip EPROM (`cchip:cchip_eprom`, in
//! the game's set) at run time; no byte of it is in this source. Where each table lies, and
//! what each request returns, was found by driving MAME 0.289's C-Chip (which runs the EPROM)
//! with each request and finding its answers in the EPROM.
//!
//! The shared RAM is `CChipHle::sram`: eight 1 KiB banks, bank `b` offset `o` at `b * 0x400 + o`.

/// The EPROM sits at `0x2000` in the C-Chip's address space; its pointers are such addresses.
const EPROM_BASE: usize = 0x2000;

const fn at(bank: usize, off: usize) -> usize {
    bank * 0x400 + off
}

fn copy(ram: &mut [u8], to: usize, eprom: &[u8], from: usize, len: usize) {
    if let (Some(src), Some(dst)) = (eprom.get(from..from + len), ram.get_mut(to..to + len)) {
        dst.copy_from_slice(src);
    }
}

fn le16(eprom: &[u8], off: usize) -> Option<usize> {
    eprom.get(off..off + 2).map(|b| usize::from(u16::from_le_bytes([b[0], b[1]])))
}

/// *Rainbow Islands* (`b22-15`, and `b39-05` of the Extra version, which share the layout).
///
/// - After the 68000 starts the chip (ASIC byte 1 bit 1), it fills bank 1 `0x005..=0x0FF` and
///   `0x105..=0x140` and bank 2 `0x000..=0x061` with their start values.
/// - Every frame: the frame count in bank 0 `0x00E` (bank 1 `0x000` one behind it), and bank 1
///   `0x001` the round's word (16 bits, from a table of one a round) for the round in bank 0
///   `0x00D`.
/// - Bank 1 `0x100` = 1: the round's 68000 address (a table of 32-bit words) for the round in
///   bank 1 `0x141`, to `0x142..=0x145`; `0x100` becomes `0xFF`.
/// - Bank 5 `0x000` = 1: the world's data (world = bank 0 `0x00D` / 4) to banks 4, 5 and 7
///   from offset 2 (for each bank a table of ten pointers, then ten lengths), and the fixed
///   bank 6 data; `0x000` becomes `0xFF`.
/// - Bank 1 `0x149` = 1: one of sixteen 12-byte position sets (the goal-in pattern) to
///   `0x14A..=0x155`; `0x149` becomes `0xFF`. The chip picks one at random; this takes the
///   frame count's low four bits.
pub mod rbisland {
    use super::{EPROM_BASE, at, copy, le16};

    const BOOT: [(usize, usize, usize); 3] =
        [(at(1, 0x005), 0x370, 0xFB), (at(1, 0x105), 0x580, 0x3C), (at(2, 0x000), 0x5F8, 0x62)];
    const ROUNDS: usize = 50;
    const ROUND_WORDS: usize = 0x1FC;
    const ROUND_ADDRS: usize = 0x49E;
    const GOAL_IN: usize = 0x299;
    const BANK6: (usize, usize) = (0x714, 0x13E);
    const WORLDS: usize = 10;
    const WORLD_TABLES: [(usize, usize); 3] = [(4, 0xFA5), (5, 0x8C9), (7, 0x854)];

    /// The chip's start: the start values of banks 1 and 2.
    pub fn boot(ram: &mut [u8], eprom: &[u8]) {
        for (to, from, len) in BOOT {
            copy(ram, to, eprom, from, len);
        }
    }

    /// One frame of the chip's work.
    pub fn frame(ram: &mut [u8], eprom: &[u8]) {
        let count = ram[at(0, 0x00E)].wrapping_add(1);
        ram[at(0, 0x00E)] = count;
        ram[at(1, 0x000)] = count.wrapping_sub(1);
        let round = usize::from(ram[at(0, 0x00D)]);
        if round < ROUNDS {
            copy(ram, at(1, 0x001), eprom, ROUND_WORDS + 2 * round, 2);
        }
        if ram[at(1, 0x100)] == 1 {
            let r = usize::from(ram[at(1, 0x141)]);
            if r < ROUNDS {
                copy(ram, at(1, 0x142), eprom, ROUND_ADDRS + 4 * r, 4);
            }
            ram[at(1, 0x100)] = 0xFF;
        }
        if ram[at(5, 0x000)] == 1 {
            world(ram, eprom, round / 4);
            ram[at(5, 0x000)] = 0xFF;
        }
        if ram[at(1, 0x149)] == 1 {
            copy(ram, at(1, 0x14A), eprom, GOAL_IN + 12 * usize::from(count & 15), 12);
            ram[at(1, 0x149)] = 0xFF;
        }
    }

    fn world(ram: &mut [u8], eprom: &[u8], world: usize) {
        if world >= WORLDS {
            return;
        }
        for (bank, table) in WORLD_TABLES {
            let ptr = le16(eprom, table + 2 * world);
            let len = le16(eprom, table + 2 * WORLDS + 2 * world);
            if let (Some(ptr), Some(len)) = (ptr, len)
                && ptr >= EPROM_BASE
                && len <= 0x3FE
            {
                copy(ram, at(bank, 2), eprom, ptr - EPROM_BASE, len);
            }
        }
        copy(ram, at(6, 2), eprom, BANK6.0, BANK6.1);
    }
}

/// *Volfied* (`c04-23`). Every frame it answers what the 68000 left in its mailboxes:
///
/// - `0/3FE` = `n` (1..=0x11): round `n`'s palette, 0x50 colours, to `0/010..=0AF`;
///   `0/3FE` = `0x80`. Rounds 1-16 are five 32-byte blocks: one shared by all (`0x378`), the
///   round's first, the shared one again, the round's second and third (from `0x398`, 0x60
///   bytes a round); round 0x11's palette is 0xA0 bytes in a row after round 16's blocks.
/// - `0/3FE` = `0x80 + n`: the round's byte (one a round at `0x368`) to `0/023`; `0/3FE` = 0.
/// - `2/004` = `0x65`: `2/005` becomes `0xD0 - 2/005 - 2 * 2/006`, and `2/004` is cleared. This
///   fits the chip's answers to every pair of values we tried but `(0xFF, 0xFF)` (one less);
///   the game sends `(0xAA, 0x55)`, answered `0x7C`, and without it no enemy appears in round 1.
///   Other values of `2/004` are cleared and leave `2/005` as it is.
pub mod volfied {
    use super::{at, copy};

    const PAL_SHARED: usize = 0x378;
    const PAL_ROUNDS: usize = 0x398;
    const PAL_STRIDE: usize = 0x60;
    const ROUND_BYTES: usize = 0x368;

    /// One frame of the chip's work.
    pub fn frame(ram: &mut [u8], eprom: &[u8]) {
        let cmd = ram[at(0, 0x3FE)];
        match cmd {
            0x01..=0x10 => {
                let round = PAL_ROUNDS + PAL_STRIDE * usize::from(cmd - 1);
                for (i, from) in [PAL_SHARED, round, PAL_SHARED, round + 0x20, round + 0x40]
                    .into_iter()
                    .enumerate()
                {
                    copy(ram, at(0, 0x010 + 0x20 * i), eprom, from, 0x20);
                }
                ram[at(0, 0x3FE)] = 0x80;
            }
            0x11 => {
                copy(ram, at(0, 0x010), eprom, PAL_ROUNDS + PAL_STRIDE * 16, 0xA0);
                ram[at(0, 0x3FE)] = 0x80;
            }
            0x81..=0x91 => {
                if let Some(&b) = eprom.get(ROUND_BYTES + usize::from(cmd - 0x81)) {
                    ram[at(0, 0x023)] = b;
                }
                ram[at(0, 0x3FE)] = 0;
            }
            _ => {}
        }
        match ram[at(2, 0x004)] {
            0 => {}
            0x65 => {
                let (a, b) = (ram[at(2, 0x005)], ram[at(2, 0x006)]);
                ram[at(2, 0x005)] = 0xD0u8.wrapping_sub(a).wrapping_sub(b.wrapping_mul(2));
                ram[at(2, 0x004)] = 0;
            }
            _ => ram[at(2, 0x004)] = 0,
        }
    }
}

/// *Bonze Adventure* (`b41-05`), rounds 0 to 10 (the round in `0/010`):
///
/// - At its start, `0/00D` = `0xFF`.
/// - `0/00F` set: the round's start data to `0/011..=02A`: 8 bytes (one record a round at
///   `0x339`), 16 bytes (`0x289`) and 2 bytes (`0x391`); `0/00F` = 0.
/// - `0/00E` set (the game writes `0x55`): a restart point for the position in
///   `0/011..=018` (scroll x, scroll y, player x, player y; 16-bit words). The round's table
///   (a pointer a round at `0x271`) is a 16-bit count and then 16-byte records `x0, y0, x1, y1, sx,
///   sy, px, py`; the first with `x0 <= scroll x + player x < x1` and `y0 <= y < y1` gives the
///   new four words. `0/00E` = 0, or `0xFF` with none (the game then shows START POSITION
///   ERROR). `0/02D` and `0/02F` get the position's y and x either way.
pub mod bonzeadv {
    use super::{EPROM_BASE, at, copy, le16};

    const ROUNDS: usize = 11;
    const START_A: usize = 0x339;
    const START_B: usize = 0x289;
    const START_C: usize = 0x391;
    const RESTART_TABLES: usize = 0x271;

    /// The chip's start.
    pub fn boot(ram: &mut [u8]) {
        ram[at(0, 0x00D)] = 0xFF;
    }

    /// One frame of the chip's work.
    pub fn frame(ram: &mut [u8], eprom: &[u8]) {
        let round = usize::from(ram[at(0, 0x010)]);
        if ram[at(0, 0x00F)] != 0 {
            if round < ROUNDS {
                copy(ram, at(0, 0x011), eprom, START_A + 8 * round, 8);
                copy(ram, at(0, 0x019), eprom, START_B + 16 * round, 16);
                copy(ram, at(0, 0x029), eprom, START_C + 2 * round, 2);
            }
            ram[at(0, 0x00F)] = 0;
        }
        if !matches!(ram[at(0, 0x00E)], 0 | 0xFF) {
            ram[at(0, 0x00E)] = restart(ram, eprom, round);
        }
    }

    fn word(ram: &[u8], off: usize) -> u16 {
        u16::from_le_bytes([ram[at(0, off)], ram[at(0, off + 1)]])
    }

    fn restart(ram: &mut [u8], eprom: &[u8], round: usize) -> u8 {
        let x = word(ram, 0x011).wrapping_add(word(ram, 0x015));
        let y = word(ram, 0x013).wrapping_add(word(ram, 0x017));
        ram[at(0, 0x02D)..at(0, 0x02F)].copy_from_slice(&y.to_le_bytes());
        ram[at(0, 0x02F)..at(0, 0x031)].copy_from_slice(&x.to_le_bytes());
        let Some(table) = le16(eprom, RESTART_TABLES + 2 * round)
            .filter(|&p| round < ROUNDS && p >= EPROM_BASE)
            .map(|p| p - EPROM_BASE)
        else {
            return 0xFF;
        };
        let count = le16(eprom, table).unwrap_or(0);
        for rec in (0..count).map(|i| table + 2 + 16 * i) {
            let w = |i: usize| le16(eprom, rec + 2 * i).map(|v| v as u16);
            let (Some(x0), Some(y0), Some(x1), Some(y1)) = (w(0), w(1), w(2), w(3)) else {
                break;
            };
            if (x0..x1).contains(&x) && (y0..y1).contains(&y) {
                copy(ram, at(0, 0x011), eprom, rec + 8, 8);
                return 0;
            }
        }
        0xFF
    }
}

#[cfg(test)]
mod tests {
    use super::at;

    #[test]
    fn rbisland_answers_round_world_and_goal_in_requests_from_its_tables() {
        let mut eprom = vec![0u8; 0x2000];
        eprom[0x370] = 0x11;
        eprom[0x1FC + 2 * 5..0x1FC + 2 * 5 + 2].copy_from_slice(&[0x44, 0x04]);
        eprom[0x49E + 4 * 3..0x49E + 4 * 3 + 4].copy_from_slice(&[0, 3, 0x0C, 0xA8]);
        // World 1's bank 4 data: 3 bytes at EPROM 0x1800 (chip address 0x3800).
        eprom[0xFA5 + 2..0xFA5 + 4].copy_from_slice(&0x3800u16.to_le_bytes());
        eprom[0xFA5 + 22..0xFA5 + 24].copy_from_slice(&3u16.to_le_bytes());
        eprom[0x1800..0x1803].copy_from_slice(&[7, 8, 9]);
        eprom[0x714] = 0x05;
        let mut ram = vec![0u8; 0x2000];
        super::rbisland::boot(&mut ram, &eprom);
        assert_eq!(ram[at(1, 0x005)], 0x11);

        ram[at(0, 0x00D)] = 5;
        ram[at(1, 0x141)] = 3;
        ram[at(1, 0x100)] = 1;
        ram[at(5, 0x000)] = 1;
        ram[at(1, 0x149)] = 1;
        super::rbisland::frame(&mut ram, &eprom);
        assert_eq!(ram[at(0, 0x00E)], 1);
        assert_eq!(&ram[at(1, 0x001)..at(1, 0x003)], &[0x44, 0x04]);
        assert_eq!(&ram[at(1, 0x142)..at(1, 0x146)], &[0, 3, 0x0C, 0xA8]);
        assert_eq!(ram[at(1, 0x100)], 0xFF);
        assert_eq!(&ram[at(4, 0x002)..at(4, 0x005)], &[7, 8, 9]);
        assert_eq!(ram[at(6, 0x002)], 0x05);
        assert_eq!(ram[at(5, 0x000)], 0xFF);
        assert_eq!(ram[at(1, 0x149)], 0xFF);
    }

    #[test]
    fn volfied_answers_palette_round_byte_and_check_requests() {
        let mut eprom = vec![0u8; 0x2000];
        eprom[0x378] = 0x11;
        eprom[0x398 + 0x60] = 0x22;
        eprom[0x398 + 0x60 + 0x40] = 0x33;
        eprom[0x368 + 1] = 0x01;
        let mut ram = vec![0u8; 0x2000];
        ram[at(0, 0x3FE)] = 2;
        super::volfied::frame(&mut ram, &eprom);
        assert_eq!([ram[0x010], ram[0x030], ram[0x050], ram[0x090]], [0x11, 0x22, 0x11, 0x33]);
        assert_eq!(ram[at(0, 0x3FE)], 0x80);
        ram[at(0, 0x3FE)] = 0x82;
        ram[at(2, 0x005)] = 0xAA;
        ram[at(2, 0x006)] = 0x55;
        ram[at(2, 0x004)] = 0x65;
        super::volfied::frame(&mut ram, &eprom);
        assert_eq!((ram[at(0, 0x023)], ram[at(0, 0x3FE)]), (0x01, 0));
        assert_eq!((ram[at(2, 0x005)], ram[at(2, 0x004)]), (0x7C, 0));
    }

    #[test]
    fn bonzeadv_answers_start_data_and_restart_points() {
        let mut eprom = vec![0u8; 0x2000];
        eprom[0x339 + 8] = 0x44;
        eprom[0x289 + 16] = 0x28;
        eprom[0x391 + 2..0x391 + 4].copy_from_slice(&[0x00, 0x30]);
        // Round 1's restart table at EPROM 0x400: one record, x 0x200..0x380, y 0..0x100.
        eprom[0x271 + 2..0x271 + 4].copy_from_slice(&0x2400u16.to_le_bytes());
        eprom[0x400] = 1;
        let rec = [0x00, 0x02, 0, 0, 0x80, 0x03, 0, 0x01, 0xE0, 0x01, 0x18, 0, 0x70, 0, 0x98, 0];
        eprom[0x402..0x412].copy_from_slice(&rec);
        let mut ram = vec![0u8; 0x2000];
        super::bonzeadv::boot(&mut ram);
        assert_eq!(ram[0x00D], 0xFF);
        ram[0x010] = 1;
        ram[0x00F] = 0x55;
        super::bonzeadv::frame(&mut ram, &eprom);
        assert_eq!([ram[0x00F], ram[0x011], ram[0x019], ram[0x02A]], [0, 0x44, 0x28, 0x30]);

        ram[0x011..0x019].copy_from_slice(&[0x00, 0x02, 0, 0, 0x50, 0, 0x50, 0]);
        ram[0x00E] = 0x55;
        super::bonzeadv::frame(&mut ram, &eprom);
        assert_eq!(ram[0x00E], 0);
        assert_eq!(&ram[0x011..0x019], &rec[8..]);
        assert_eq!(&ram[0x02D..0x031], &[0x50, 0, 0x50, 0x02]);

        ram[0x011..0x019].copy_from_slice(&[0, 0, 0, 0, 0x10, 0, 0x10, 0]);
        ram[0x00E] = 0x55;
        super::bonzeadv::frame(&mut ram, &eprom);
        assert_eq!(ram[0x00E], 0xFF);
    }
}
