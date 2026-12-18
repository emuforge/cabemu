//! Our CPS-3 boot program: the program the cart's boot flash holds, written by us.
//!
//! The board needs no file of Capcom's. This module assembles a 512 KiB image for the
//! boot flash area (`0x0000_0000..=0x0007_FFFF`) as the CPU reads it (after the cart's
//! decryption). The driver stores it encrypted with the set's keys, as the flash would
//! hold it, so the SH-2 DMA path that bypasses decryption sees what hardware would.
//!
//! What each part rests on:
//! - The SS text layer (tilemap, 4 bpp tiles, palette) and colour RAM: MAME 0.289
//!   `capcom/cps3.cpp`, as hardware, as cabemu draws them.
//! - The SH-2 reset sequence (PC from vector 0, SP from vector 1, `VBR = 0`) and
//!   instruction encodings: Hitachi's public *SH7604 Hardware Manual* and *SH-1/SH-2
//!   Programming Manual*.
//! - The memory map (boot flash, main RAM, program SIMMs at `0x0600_0000`): MAME 0.289
//!   `capcom/cps3.cpp` (BSD-3-Clause), as hardware.
//! - The hand-off: every game's program SIMM starts with an SH-2 vector table, power-on
//!   PC at `+0` and SP at `+4` (`cabemu-dev cps3 words GAME 0x06000000`), and the game
//!   sets up its own peripherals, VBR and stack from there (`cabemu-dev cps3 disasm`).
//! - `0x0000_0400`: games fill unused entries of their vector tables with this address,
//!   so an exception they do not handle lands here. Ours stops there.
//!
//! Capcom's boot program was never read or watched: nobody here has a dump of their
//! own cart. `docs/hw/cps3-bios.md` lists what games do at the boundary.

use super::cps3_font;

/// Size of the cart boot flash (Fujitsu 29F400, 512 KiB).
pub const BIOS_SIZE: usize = 0x8_0000;

/// Where our boot code starts (power-on reset vector 0 points here).
pub const BOOT_PC: u32 = 0x0000_0600;

/// Where every unhandled exception of ours, and of games' tables, lands.
pub const STOP_PC: u32 = 0x0000_0400;

/// Where ours shows its "no game" screen and waits, when the program SIMMs are erased.
pub const NO_GAME_PC: u32 = 0x0000_0800;

/// Our font's SS-layer tiles (`cps3_font`), copied to SS RAM from here.
const TILES_AT: u32 = 0x0000_1000;

/// The "no game" screen's SS tilemap (28 rows of 64 two-byte entries), copied from here.
const MAP_AT: u32 = 0x0000_2000;

/// SS RAM: byte `k` of the layer is the low byte of the halfword at `SS_RAM + 2k`
/// (MAME 0.289 `cps3.cpp`, `ssram` on the odd bytes). Tiles start at byte `0x4000`.
const SS_RAM: u32 = 0x0504_0000;

/// Colour RAM: 15-bit colours, entry `n` at `CRAM + 2n`.
const CRAM: u32 = 0x0408_0000;

/// Our 1-bit font (`cps3_font::font_1bpp`), for games that take the board's font.
const FONT_AT: u32 = 0x0000_3000;

/// Our text colours for games that take the board's palette list: 8 words, BGR555.
const PALETTES_AT: u32 = 0x0000_3800;

/// Our text colours: white, yellow, green, cyan, red, magenta, light blue, grey.
const PALETTES: [u16; 8] = [0x7FFF, 0x03FF, 0x03E0, 0x7FE0, 0x001F, 0x7C1F, 0x7E10, 0x5294];

/// What the cart's boot flash tells the game, at the addresses games read (see
/// `docs/hw/cps3-bios.md` for the game and read that shows each).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CartConfig {
    /// `0x0001_FEDB`: region code (1 Japan, 2 Asia, 3 Europe, 4 USA, 5 Hispanic, 6 Brazil,
    /// 7 Oceania, 8 "ASIA (NCD)", Red Earth's NO CD carts).
    pub region: u8,
    /// `0x0001_FECB`.
    pub fecb: u8,
    /// `0x0001_FECC`: bit 0 set on a cart that needs no CD.
    pub fecc: u8,
}

/// Where the cart's settings are read (`CartConfig`).
pub const REGION_AT: u32 = 0x0001_FEDB;
/// See [`CartConfig::fecb`].
pub const FECB_AT: u32 = 0x0001_FECB;
/// See [`CartConfig::fecc`].
pub const FECC_AT: u32 = 0x0001_FECC;
/// Pointer to the palette list games take for their text.
pub const PALETTE_PTR_AT: u32 = 0x0001_FEB0;
/// Pointer to the 1-bit font games take for their text.
pub const FONT_PTR_AT: u32 = 0x0001_FEB4;

/// Text lines of the "no game" screen, by tilemap row.
const NO_GAME_TEXT: [(usize, &str); 2] =
    [(11, "EMUFORGE CPS-3 BOOT"), (14, "NO GAME IN THE PROGRAM SIMMS")];

/// Visible columns of the 384-pixel screen.
const COLUMNS: usize = 48;

/// Program SIMM 1: the game's vector table and code.
pub const GAME_BASE: u32 = 0x0600_0000;

/// Stack for our own code: the top of main RAM (`0x0200_0000..=0x0207_FFFF`).
const BOOT_SP: u32 = 0x0208_0000;

/// Our name, readable at `0x0000_0500` (`EMUFORGE CPS3 BOOT`).
pub const BIOS_ID: &[u8; 18] = b"EMUFORGE CPS3 BOOT";

/// A tiny SH-2 code emitter with a literal pool for `MOV.L @(disp,PC),Rn`.
struct Asm {
    rom: Vec<u8>,
    pc: u32,
    /// `(instruction address, register, value)` loads to place in the pool.
    lits: Vec<(u32, u16, u32)>,
}

impl Asm {
    fn new(rom: Vec<u8>, at: u32) -> Self {
        Self { rom, pc: at, lits: Vec::new() }
    }

    fn op(&mut self, op: u16) {
        let o = self.pc as usize;
        self.rom[o..o + 2].copy_from_slice(&op.to_be_bytes());
        self.pc += 2;
    }

    /// `MOV.L @(disp,PC),Rn` of `value`, resolved by [`Self::pool`].
    fn lit(&mut self, rn: u16, value: u32) {
        self.lits.push((self.pc, rn, value));
        self.op(0);
    }

    /// Places the literal pool here (longword aligned) and fills in the loads.
    fn pool(&mut self) {
        if self.pc & 2 != 0 {
            self.op(0x0009);
        }
        let lits = std::mem::take(&mut self.lits);
        for (at, rn, value) in lits {
            let slot = self.pc;
            let o = slot as usize;
            self.rom[o..o + 4].copy_from_slice(&value.to_be_bytes());
            self.pc += 4;
            let disp = (slot - ((at + 4) & !3)) / 4;
            assert!(disp < 256, "literal out of reach");
            let op = 0xD000 | (rn << 8) | disp as u16;
            self.rom[at as usize..at as usize + 2].copy_from_slice(&op.to_be_bytes());
        }
    }

    /// Copies R3 bytes from  to the SS layer, one byte per halfword at .
    fn copy_to_ss(&mut self) {
        self.op(0x6014); // MOV.B @R1+,R0
        self.op(0x2201); // MOV.W R0,@R2
        self.op(0x7202); // ADD #2,R2
        self.op(0x4310); // DT R3
        self.op(0x8BFA); // BF back to the MOV.B
    }

    /// Branch-to-self loop: `BRA .` with a `NOP` in its delay slot.
    fn halt(&mut self) {
        self.op(0xAFFE);
        self.op(0x0009);
    }

    fn into_rom(self) -> Vec<u8> {
        assert!(self.lits.is_empty(), "literal pool not placed");
        self.rom
    }
}

/// An SS tilemap (28 rows of 64 little-endian entries: tile in bits 0..8, palette 0) with
/// `lines` centred on the screen.
fn text_map(lines: &[(usize, &str)]) -> Vec<u8> {
    let mut map = vec![0u8; 28 * 128];
    for &(row, text) in lines {
        let col0 = (COLUMNS - text.len()) / 2;
        for (i, c) in text.chars().enumerate() {
            let o = row * 128 + (col0 + i) * 2;
            map[o..o + 2].copy_from_slice(&cps3_font::tile_of(c).to_le_bytes());
        }
    }
    map
}

/// Assembles our boot program image (the CPU's decrypted view of the boot flash).
#[must_use]
pub fn build(cart: CartConfig) -> Vec<u8> {
    let mut rom = vec![0u8; BIOS_SIZE];
    rom[REGION_AT as usize] = cart.region;
    rom[FECB_AT as usize] = cart.fecb;
    rom[FECC_AT as usize] = cart.fecc;
    rom[PALETTE_PTR_AT as usize..][..4].copy_from_slice(&PALETTES_AT.to_be_bytes());
    rom[FONT_PTR_AT as usize..][..4].copy_from_slice(&FONT_AT.to_be_bytes());
    let font = cps3_font::font_1bpp();
    rom[FONT_AT as usize..][..font.len()].copy_from_slice(&font);
    for (i, c) in PALETTES.iter().enumerate() {
        rom[PALETTES_AT as usize + i * 2..][..2].copy_from_slice(&c.to_be_bytes());
    }

    // Vector table at 0: power-on and manual reset enter our boot code with our stack;
    // every other vector stops.
    for v in 0..256usize {
        let target = match v {
            0 | 2 => BOOT_PC,
            1 | 3 => BOOT_SP,
            _ => STOP_PC,
        };
        rom[v * 4..v * 4 + 4].copy_from_slice(&target.to_be_bytes());
    }
    rom[0x500..0x500 + BIOS_ID.len()].copy_from_slice(BIOS_ID);

    let mut a = Asm::new(rom, BOOT_PC);
    // R1 = the game's vector table; R0 = its power-on PC. Erased flash reads 0xFFFF_FFFF.
    a.lit(1, GAME_BASE);
    a.op(0x6012); // MOV.L @R1,R0
    a.op(0x88FF); // CMP/EQ #-1,R0
    a.op(0x8B01); // BF over the next two
    let bra_at = a.pc;
    a.op(0xA000); // BRA no_game (patched below)
    a.op(0x0009); // NOP
    // Hand off as a power-on reset of the game would: VBR at its table, SP and PC from it.
    a.op(0x412E); // LDC R1,VBR
    a.op(0x5F11); // MOV.L @(4,R1),R15
    a.op(0x402B); // JMP @R0
    a.op(0x0009); // NOP
    a.pool();

    a.pc = STOP_PC;
    a.halt();

    // The "no game" screen: pen 1 white, our font, the text, then wait.
    a.pc = NO_GAME_PC;
    a.lit(1, CRAM + 2);
    a.lit(0, 0x7FFF);
    a.op(0x2101); // MOV.W R0,@R1
    let tiles = cps3_font::tiles(1);
    a.lit(1, TILES_AT);
    a.lit(2, SS_RAM + 2 * (0x4000 + 32));
    a.lit(3, tiles.len() as u32);
    a.copy_to_ss();
    let map = text_map(&NO_GAME_TEXT);
    a.lit(1, MAP_AT);
    a.lit(2, SS_RAM);
    a.lit(3, map.len() as u32);
    a.copy_to_ss();
    a.halt();
    a.pool();
    let mut rom = a.into_rom();
    rom[TILES_AT as usize..TILES_AT as usize + tiles.len()].copy_from_slice(&tiles);
    rom[MAP_AT as usize..MAP_AT as usize + map.len()].copy_from_slice(&map);
    let disp = (NO_GAME_PC - (bra_at + 4)) / 2;
    let op = 0xA000 | disp as u16;
    rom[bra_at as usize..bra_at as usize + 2].copy_from_slice(&op.to_be_bytes());
    rom
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors_and_entry() {
        let rom = build(CartConfig { region: 1, fecb: 0, fecc: 0 });
        let w = |a: usize| u32::from_be_bytes([rom[a], rom[a + 1], rom[a + 2], rom[a + 3]]);
        assert_eq!(w(0), BOOT_PC);
        assert_eq!(w(4), BOOT_SP);
        assert_eq!(w(4 * 64), STOP_PC);
        assert_eq!(&rom[0x500..0x512], BIOS_ID);
        // MOV.L @(disp,PC),R1 first.
        assert_eq!(rom[BOOT_PC as usize] & 0xFF, 0xD1);
    }
}
