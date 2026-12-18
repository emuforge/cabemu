//! Our CPS-3 boot program: the program the cart's boot flash holds, written by us.
//!
//! The board needs no file of Capcom's. This module assembles a 512 KiB image for the
//! boot flash area (`0x0000_0000..=0x0007_FFFF`) as the CPU reads it (after the cart's
//! decryption). The driver stores it encrypted with the set's keys, as the flash would
//! hold it, so the SH-2 DMA path that bypasses decryption sees what hardware would.
//!
//! At load, before the SH-2 starts, a CD set with blank program SIMMs and its CD gets its
//! game installed from the CD (`install_from_cd`): the door in our program where the board's
//! own would copy the CD into the SIMMs, in Rust, leaving the same bytes.
//!
//! What it does at power on:
//! 1. On a CD cart (bit 0 of `0x0001_FECC` clear), it resets the WD33C93A and asks the
//!    CD-ROM drive at SCSI ID 1 TEST UNIT READY (with REQUEST SENSE after a CHECK
//!    CONDITION) until it is ready, at most four times: the drive's first answer after
//!    power on is UNIT ATTENTION, which the games do not expect.
//! 2. If program SIMM 1 holds no game (erased), it shows its "no game" screen and waits.
//! 3. Otherwise it hands off as a power-on reset of the game would: `VBR` at the game's
//!    vector table at `0x0600_0000`, SP and PC from it.
//!
//! What each part rests on:
//! - The SH-2 reset sequence (PC from vector 0, SP from vector 1, `VBR = 0`) and
//!   instruction encodings: Hitachi's public *SH7604 Hardware Manual* and *SH-1/SH-2
//!   Programming Manual*.
//! - The memory map, the SIMMs (program SIMMs 1 and 2 at `0x0600_0000`, SIMMs 3 to 6 for
//!   graphics and sound), the SS
//!   text layer and colour RAM: MAME 0.289 `capcom/cps3.cpp` (BSD-3-Clause), as hardware.
//! - The WD33C93A (Select-And-Transfer, polled Data register): Western Digital's public
//!   data sheet (`forge-wd33c93`); TEST UNIT READY and REQUEST SENSE: SCSI-2.
//! - The CD's layout, from the CDs themselves (game data, `cabemu-dev cps3 cd`): ISO 9660
//!   files named `10`, `20` (program SIMMs 1 and 2, the SIMM's four chips byte by byte,
//!   as the CPU's 32-bit word sees them) and `30`/`31` ... `60`/`61` (SIMMs 3 to 6: chips
//!   0-1, 2-3 in the first file and 4-5, 6-7 in the second, each pair byte by byte, 4 MiB
//!   a pair), compared byte for byte with the SIMM dumps of `jojo.zip` and `redearth.zip`.
//! - The hand-off: every game's program SIMM starts with an SH-2 vector table, power-on
//!   PC at `+0` and SP at `+4` (`cabemu-dev cps3 words GAME 0x06000000`), and the game
//!   sets up its own peripherals, VBR and stack from there (`cabemu-dev cps3 disasm`).
//! - `0x0000_0400`: games fill unused entries of their vector tables with this address,
//!   so an exception they do not handle lands here. Ours stops there.
//!
//! Capcom's boot program was never read or watched: nobody here has a dump of their
//! own cart. `docs/hw/cps3-bios.md` lists what games do at the boundary.

use std::collections::HashMap;

use super::cps3_font;

/// Size of the cart boot flash (Fujitsu 29F400, 512 KiB).
pub const BIOS_SIZE: usize = 0x8_0000;

/// Where our boot code starts (power-on reset vector 0 points here).
pub const BOOT_PC: u32 = 0x0000_0600;

/// Where every unhandled exception of ours, and of games' tables, lands.
pub const STOP_PC: u32 = 0x0000_0400;

/// Our font's SS-layer tiles (`cps3_font`), copied to SS RAM from here.
const TILES_AT: u32 = 0x0000_8000;

/// The "no game" screen's SS tilemap (28 rows of 64 two-byte entries).
const NO_GAME_MAP_AT: u32 = 0x0000_9000;

/// SCSI command blocks of ours, 12 bytes each: TEST UNIT READY, then REQUEST SENSE.
const CDBS_AT: u32 = 0x0000_B000;

/// Our 1-bit font (`cps3_font::font_1bpp`), for games that take the board's font.
const FONT_AT: u32 = 0x0000_C000;

/// Our text colours for games that take the board's palette list: 8 words, BGR555.
const PALETTES_AT: u32 = 0x0000_C800;

/// Our text colours: white, yellow, green, cyan, red, magenta, light blue, grey.
const PALETTES: [u16; 8] = [0x7FFF, 0x03FF, 0x03E0, 0x7FE0, 0x001F, 0x7C1F, 0x7E10, 0x5294];

/// SS RAM: byte `k` of the layer is the low byte of the halfword at `SS_RAM + 2k`
/// (MAME 0.289 `cps3.cpp`, `ssram` on the odd bytes). Tiles start at byte `0x4000`.
const SS_RAM: u32 = 0x0504_0000;

/// Colour RAM: 15-bit colours, entry `n` at `CRAM + 2n`.
const CRAM: u32 = 0x0408_0000;

/// The WD33C93A's address port (and Auxiliary Status), then its data port.
const SBIC: u32 = 0x0514_0000;

/// Work RAM of ours while we run: what REQUEST SENSE returns.
const BUF: u32 = 0x0204_0000;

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
    /// What the CPU reads at `0x0600_0000` from erased flash with this cart's keys (ours
    /// compares, not read by games).
    pub erased: u32,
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

/// A branch to a label, filled in by [`Asm::finish`].
#[derive(Clone, Copy)]
enum Branch {
    /// `BT`/`BF` (8-bit displacement).
    Short,
    /// `BRA`/`BSR` (12-bit displacement).
    Long,
}

/// A small SH-2 assembler: opcodes by name, labels, and literal pools for
/// `MOV.L @(disp,PC),Rn`.
struct Asm {
    rom: Vec<u8>,
    pc: u32,
    lits: Vec<(u32, u16, u32)>,
    labels: HashMap<&'static str, u32>,
    branches: Vec<(u32, Branch, &'static str)>,
}

impl Asm {
    fn new(rom: Vec<u8>, at: u32) -> Self {
        Self { rom, pc: at, lits: Vec::new(), labels: HashMap::new(), branches: Vec::new() }
    }

    fn op(&mut self, op: u16) {
        let o = self.pc as usize;
        self.rom[o..o + 2].copy_from_slice(&op.to_be_bytes());
        self.pc += 2;
    }

    fn label(&mut self, name: &'static str) {
        assert!(self.labels.insert(name, self.pc).is_none(), "label {name} twice");
    }

    fn branch(&mut self, base: u16, kind: Branch, to: &'static str) {
        self.branches.push((self.pc, kind, to));
        self.op(base);
    }
    /// `BT label`.
    fn bt(&mut self, to: &'static str) {
        self.branch(0x8900, Branch::Short, to);
    }
    /// `BF label`.
    fn bf(&mut self, to: &'static str) {
        self.branch(0x8B00, Branch::Short, to);
    }
    /// `BRA label`, then the delay slot.
    fn bra(&mut self, to: &'static str) {
        self.branch(0xA000, Branch::Long, to);
        self.nop();
    }
    /// `BSR label`, then the delay slot.
    fn bsr(&mut self, to: &'static str) {
        self.branch(0xB000, Branch::Long, to);
        self.nop();
    }

    /// `MOV.L @(disp,PC),Rn` of `value`, resolved by [`Self::pool`].
    fn lit(&mut self, rn: u16, value: u32) {
        self.lits.push((self.pc, rn, value));
        self.op(0);
    }

    /// Places the literal pool here (longword aligned) and fills in the loads.
    fn pool(&mut self) {
        if self.pc & 2 != 0 {
            self.nop();
        }
        for (at, rn, value) in std::mem::take(&mut self.lits) {
            let slot = self.pc;
            self.rom[slot as usize..][..4].copy_from_slice(&value.to_be_bytes());
            self.pc += 4;
            let disp = (slot - ((at + 4) & !3)) / 4;
            assert!(disp < 256, "literal out of reach");
            let op = 0xD000 | (rn << 8) | disp as u16;
            self.rom[at as usize..][..2].copy_from_slice(&op.to_be_bytes());
        }
    }

    fn nop(&mut self) {
        self.op(0x0009);
    }
    fn rts(&mut self) {
        self.op(0x000B);
        self.nop();
    }
    /// `MOV #imm,Rn`.
    fn mov_i(&mut self, n: u16, imm: i8) {
        self.op(0xE000 | (n << 8) | u16::from(imm as u8));
    }
    /// `MOV Rm,Rn`.
    fn mov(&mut self, m: u16, n: u16) {
        self.op(0x6003 | (n << 8) | (m << 4));
    }
    /// `MOV.W Rm,@Rn`.
    fn stw(&mut self, m: u16, n: u16) {
        self.op(0x2001 | (n << 8) | (m << 4));
    }
    /// `MOV.B Rm,@Rn`.
    fn stb(&mut self, m: u16, n: u16) {
        self.op(0x2000 | (n << 8) | (m << 4));
    }
    /// `MOV.W @Rm,Rn`.
    fn ldw(&mut self, m: u16, n: u16) {
        self.op(0x6001 | (n << 8) | (m << 4));
    }
    /// `MOV.B @Rm+,Rn`.
    fn ldb_inc(&mut self, m: u16, n: u16) {
        self.op(0x6004 | (n << 8) | (m << 4));
    }
    fn push_pr(&mut self) {
        self.op(0x4F22);
    }
    fn pop_pr(&mut self) {
        self.op(0x4F26);
    }
    /// `ADD #imm,Rn`.
    fn add_i(&mut self, n: u16, imm: i8) {
        self.op(0x7000 | (n << 8) | u16::from(imm as u8));
    }
    /// `EXTU.B Rm,Rn`.
    fn extub(&mut self, m: u16, n: u16) {
        self.op(0x600C | (n << 8) | (m << 4));
    }
    /// `TST #imm,R0`.
    fn tst_i(&mut self, imm: u8) {
        self.op(0xC800 | u16::from(imm));
    }
    /// `TST Rm,Rn`.
    fn tst(&mut self, m: u16, n: u16) {
        self.op(0x2008 | (n << 8) | (m << 4));
    }
    /// `CMP/EQ #imm,R0`.
    fn cmpeq_i(&mut self, imm: i8) {
        self.op(0x8800 | u16::from(imm as u8));
    }
    /// `DT Rn`.
    fn dt(&mut self, n: u16) {
        self.op(0x4010 | (n << 8));
    }
    fn shlr8(&mut self, n: u16) {
        self.op(0x4019 | (n << 8));
    }
    fn shlr16(&mut self, n: u16) {
        self.op(0x4029 | (n << 8));
    }
    /// Branch-to-self loop.
    fn halt(&mut self) {
        self.op(0xAFFE);
        self.nop();
    }

    /// Resolves the branches; the image.
    fn finish(mut self) -> Vec<u8> {
        assert!(self.lits.is_empty(), "literal pool not placed");
        for (at, kind, to) in std::mem::take(&mut self.branches) {
            let target = *self.labels.get(to).unwrap_or_else(|| panic!("no label {to}"));
            let disp = (i64::from(target) - i64::from(at) - 4) / 2;
            let o = at as usize;
            let base = u16::from_be_bytes([self.rom[o], self.rom[o + 1]]);
            let op = match kind {
                Branch::Short => {
                    assert!((-128..128).contains(&disp), "branch to {to} out of reach");
                    base | (disp as u16 & 0xFF)
                }
                Branch::Long => {
                    assert!((-2048..2048).contains(&disp), "branch to {to} out of reach");
                    base | (disp as u16 & 0x0FFF)
                }
            };
            self.rom[o..o + 2].copy_from_slice(&op.to_be_bytes());
        }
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

// Registers kept across our routines: R8 the WD33C93A's address port, R9 its data port.
const R0: u16 = 0;
const R1: u16 = 1;
const R2: u16 = 2;
const R3: u16 = 3;
const R4: u16 = 4;
const R5: u16 = 5;
const R6: u16 = 6;
const R7: u16 = 7;
const R8: u16 = 8;
const R9: u16 = 9;
const R12: u16 = 12;
const R13: u16 = 13;

/// The power-on path: the drive, then the hand-off or "no game".
fn emit_boot(a: &mut Asm, erased: u32) {
    a.label("boot");
    a.lit(R8, SBIC);
    a.lit(R9, SBIC + 2);
    // R12 = 0 when a CD cart's drive is ready, else not 0 (kept for the hand-off).
    a.mov_i(R12, -1);
    a.lit(R1, FECC_AT);
    a.op(0x6010); // MOV.B @R1,R0
    a.tst_i(1);
    a.bf("simms"); // NO CD cart: no drive
    a.bsr("sbic_reset");
    a.bsr("drive_ready");
    a.mov(R0, R12);
    a.label("simms");
    a.lit(R1, GAME_BASE);
    a.op(0x6012); // MOV.L @R1,R0
    a.lit(R2, erased);
    a.op(0x3020); // CMP/EQ R2,R0
    a.bf("handoff");
    a.bra("no_game");
    a.label("handoff");
    a.op(0x412E); // LDC R1,VBR
    a.op(0x5F11); // MOV.L @(4,R1),R15
    a.op(0x402B); // JMP @R0
    a.nop();
    a.label("no_game");
    a.lit(R1, NO_GAME_MAP_AT);
    a.bsr("screen");
    a.halt();
    a.pool();
}

/// `screen`: colour 1 white, our font into the SS tiles, the tilemap at R1 into the layer.
fn emit_screen(a: &mut Asm) {
    a.label("screen");
    a.mov(R1, R7);
    a.lit(R1, CRAM + 2);
    a.lit(R0, 0x7FFF);
    a.stw(R0, R1);
    a.lit(R1, TILES_AT);
    a.lit(R2, SS_RAM + 2 * (0x4000 + 32));
    a.lit(R3, cps3_font::tiles(1).len() as u32);
    a.label("screen_tiles");
    a.ldb_inc(R1, R0);
    a.stw(R0, R2);
    a.add_i(R2, 2);
    a.dt(R3);
    a.bf("screen_tiles");
    a.mov(R7, R1);
    a.lit(R2, SS_RAM);
    a.lit(R3, 28 * 128);
    a.label("screen_map");
    a.ldb_inc(R1, R0);
    a.stw(R0, R2);
    a.add_i(R2, 2);
    a.dt(R3);
    a.bf("screen_map");
    a.rts();
    a.pool();
}

/// WD33C93A routines: `sbic_ack` waits for the interrupt and returns the SCSI Status;
/// `sbic_reset` resets it with own ID 7; `scsi_cmd` runs Select-And-Transfer (without ATN)
/// to ID 1 with the 12-byte CDB at R4, the data in (if any) to R5, transfer count R6, and
/// returns the target's status byte, or `0xFF` when the command did not complete.
fn emit_sbic(a: &mut Asm) {
    a.label("sbic_ack");
    a.ldw(R8, R0);
    a.tst_i(0x80);
    a.bt("sbic_ack");
    a.mov_i(R0, 0x17);
    a.stw(R0, R8);
    a.ldw(R9, R0);
    a.op(0x000B); // RTS
    a.extub(R0, R0);

    a.label("sbic_reset");
    a.push_pr();
    a.bsr("sbic_ack"); // the power-on interrupt
    a.mov_i(R0, 0x00);
    a.stw(R0, R8);
    a.mov_i(R0, 7);
    a.stw(R0, R9);
    a.mov_i(R0, 0x18);
    a.stw(R0, R8);
    a.mov_i(R0, 0x00);
    a.stw(R0, R9);
    a.bsr("sbic_ack");
    a.pop_pr();
    a.rts();

    a.label("scsi_cmd");
    a.push_pr();
    a.mov_i(R0, 0x03);
    a.stw(R0, R8);
    a.mov_i(R3, 12);
    a.label("scsi_cdb");
    a.ldb_inc(R4, R0);
    a.stw(R0, R9);
    a.dt(R3);
    a.bf("scsi_cdb");
    a.mov_i(R0, 0);
    a.stw(R0, R9); // 0F target LUN
    a.stw(R0, R9); // 10 command phase
    a.stw(R0, R9); // 11 synchronous transfer
    a.mov(R6, R0);
    a.shlr16(R0);
    a.stw(R0, R9); // 12-14 transfer count
    a.mov(R6, R0);
    a.shlr8(R0);
    a.stw(R0, R9);
    a.mov(R6, R0);
    a.stw(R0, R9);
    a.mov_i(R0, 1);
    a.stw(R0, R9); // 15 destination ID 1
    a.mov_i(R0, 0x18);
    a.stw(R0, R8);
    a.mov_i(R0, 0x09); // Select-without-ATN-And-Transfer
    a.stw(R0, R9);
    a.mov_i(R0, 0x19);
    a.stw(R0, R8);
    a.label("scsi_poll");
    a.ldw(R8, R0);
    a.tst_i(0x01); // DBR
    a.bt("scsi_nodata");
    a.ldw(R9, R1);
    a.stb(R1, R5);
    a.add_i(R5, 1);
    a.bra("scsi_poll");
    a.label("scsi_nodata");
    a.tst_i(0x80); // INT
    a.bt("scsi_poll");
    a.bsr("sbic_ack");
    a.cmpeq_i(0x16);
    a.bf("scsi_fail");
    a.bsr("sbic_ack"); // the target frees the bus (85 hex)
    a.mov_i(R0, 0x0F);
    a.stw(R0, R8);
    a.ldw(R9, R0);
    a.extub(R0, R0);
    a.bra("scsi_out");
    a.label("scsi_fail");
    a.mov_i(R0, 0x18);
    a.stw(R0, R8);
    a.mov_i(R0, 0x04); // Disconnect
    a.stw(R0, R9);
    a.mov_i(R0, -1);
    a.extub(R0, R0);
    a.label("scsi_out");
    a.pop_pr();
    a.rts();
    a.pool();

    // drive_ready: TEST UNIT READY, REQUEST SENSE after each CHECK CONDITION, at most
    // four times; R0 = 0 when the drive is ready.
    a.label("drive_ready");
    a.push_pr();
    a.mov_i(R13, 4);
    a.label("ready_try");
    a.lit(R4, CDBS_AT);
    a.lit(R5, BUF);
    a.mov_i(R6, 0);
    a.bsr("scsi_cmd");
    a.tst(R0, R0);
    a.bt("ready_out");
    a.lit(R4, CDBS_AT + 12);
    a.lit(R5, BUF);
    a.mov_i(R6, 18);
    a.bsr("scsi_cmd");
    a.dt(R13);
    a.bf("ready_try");
    a.mov_i(R0, -1);
    a.label("ready_out");
    a.pop_pr();
    a.rts();
    a.pool();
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
    let tiles = cps3_font::tiles(1);
    rom[TILES_AT as usize..][..tiles.len()].copy_from_slice(&tiles);
    rom[NO_GAME_MAP_AT as usize..][..28 * 128].copy_from_slice(&text_map(&NO_GAME_TEXT));
    // TEST UNIT READY, then REQUEST SENSE of 18 bytes.
    rom[CDBS_AT as usize + 12..][..6].copy_from_slice(&[0x03, 0, 0, 0, 18, 0]);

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

    let mut a = Asm::new(rom, STOP_PC);
    a.halt();
    a.pc = BOOT_PC;
    emit_boot(&mut a, cart.erased);
    emit_screen(&mut a);
    emit_sbic(&mut a);
    assert!(a.pc <= TILES_AT, "boot code runs into its data");
    a.finish()
}

/// Bytes a SIMM file of the CD fills, per chip pair of SIMMs 3 to 6.
const PAIR_BYTES: usize = 0x40_0000;

/// The install, at load: the door in our boot program where the board's own program
/// would copy the CD into the SIMMs. Into the erased images (`user4`: program SIMMs as
/// the driver keeps them, four chips byte by byte; `user5`: SIMMs 3 to 6, each pair's
/// bytes swapped by halfword), it copies each file of the CD's ISO 9660 root directory
/// named for a SIMM (`10`, `20`, `30`/`31` ... `60`/`61`), into the chips `chips` says the
/// set has. The bytes are those a CPU writing the flash with the program command leaves
/// (checked against SIMM dumps by `cabemu-dev cps3 install`).
///
/// # Errors
/// Returns an error if the CD cannot be read or holds no ISO 9660 volume.
pub fn install_from_cd(
    disc: &mut forge_disc::Disc,
    chips: &[u8; 6],
    user4: &mut [u8],
    user5: &mut [u8],
) -> Result<(), String> {
    let mut sector = [0u8; 2048];
    let mut read = |lba: u32, buf: &mut [u8; 2048]| {
        disc.read_user_sector(lba, buf).map_err(|e| format!("cps3: CD sector {lba}: {e}"))
    };
    let le32 = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    read(16, &mut sector)?;
    if &sector[1..6] != b"CD001" {
        return Err("cps3: the CD has no ISO 9660 volume".into());
    }
    let (root, root_size) = (le32(&sector[158..]), le32(&sector[166..]));
    let mut files = Vec::new();
    for s in 0..root_size.div_ceil(2048) {
        read(root + s, &mut sector)?;
        let mut o = 0usize;
        while o < 2048 && sector[o] != 0 {
            let len = usize::from(sector[o]);
            let rec = &sector[o..(o + len).min(2048)];
            o += len;
            if rec.len() < 35 || rec[32] < 2 {
                continue;
            }
            let (x, h) = (rec[33].wrapping_sub(b'0'), rec[34].wrapping_sub(b'0'));
            if (1..=6).contains(&x) && h <= 1 && (x > 2 || h == 0) {
                files.push((x, h, le32(&rec[2..]), le32(&rec[10..]) as usize));
            }
        }
    }
    let mut data = [0u8; 2048];
    for (x, h, lba, size) in files {
        let mut off = 0usize;
        while off < size {
            read(lba + (off / 2048) as u32, &mut data)?;
            let n = (size - off).min(2048);
            if x <= 2 {
                // Program SIMMs: four chips present, the file as the image is laid out.
                if chips[usize::from(x) - 1] >= 4 {
                    let base = usize::from(x - 1) * 0x80_0000 + off;
                    if let Some(dst) = user4.get_mut(base..base + n) {
                        dst.copy_from_slice(&data[..n]);
                    }
                }
            } else {
                let pair = usize::from(h) * 2 + off / PAIR_BYTES;
                if pair < usize::from(chips[usize::from(x) - 1]) / 2 {
                    let base = (usize::from(x - 3) * 4 + pair) * PAIR_BYTES + off % PAIR_BYTES;
                    if let Some(dst) = user5.get_mut(base..base + n) {
                        for (d, s) in
                            dst.as_chunks_mut::<2>().0.iter_mut().zip(data[..n].as_chunks::<2>().0)
                        {
                            *d = [s[1], s[0]];
                        }
                    }
                }
            }
            off += 2048;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors_and_entry() {
        let rom = build(CartConfig { region: 1, fecb: 0, fecc: 0, erased: !0 });
        let w = |a: usize| u32::from_be_bytes([rom[a], rom[a + 1], rom[a + 2], rom[a + 3]]);
        assert_eq!(w(0), BOOT_PC);
        assert_eq!(w(4), BOOT_SP);
        assert_eq!(w(4 * 64), STOP_PC);
        assert_eq!(&rom[0x500..0x512], BIOS_ID);
        assert_eq!(w(PALETTE_PTR_AT as usize), PALETTES_AT);
        assert_eq!(w(FONT_PTR_AT as usize), FONT_AT);
    }
}
