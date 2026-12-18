//! Our CPS-3 boot program: the program the cart's boot flash holds, written by us.
//!
//! The board needs no file of Capcom's. This module assembles a 512 KiB image for the
//! boot flash area (`0x0000_0000..=0x0007_FFFF`) as the CPU reads it (after the cart's
//! decryption). The driver stores it encrypted with the set's keys, as the flash would
//! hold it, so the SH-2 DMA path that bypasses decryption sees what hardware would.
//!
//! What it does at power on:
//! 1. On a CD cart (bit 0 of `0x0001_FECC` clear), it resets the WD33C93A and asks the
//!    CD-ROM drive at SCSI ID 1 TEST UNIT READY (with REQUEST SENSE after a CHECK
//!    CONDITION) until it is ready, at most four times: the drive's first answer after
//!    power on is UNIT ATTENTION, which the games do not expect.
//! 2. If program SIMM 1 is erased (first word `0xFFFF_FFFF`) and the drive is ready, it
//!    installs the game from the CD: it reads the CD's ISO 9660 root directory, and copies
//!    each file named for a SIMM into that SIMM's flash (below), with its own screen up.
//! 3. If SIMM 1 still holds no game, it shows its "no game" screen and waits.
//! 4. Otherwise it hands off as a power-on reset of the game would: `VBR` at the game's
//!    vector table at `0x0600_0000`, SP and PC from it.
//!
//! What each part rests on:
//! - The SH-2 reset sequence (PC from vector 0, SP from vector 1, `VBR = 0`) and
//!   instruction encodings: Hitachi's public *SH7604 Hardware Manual* and *SH-1/SH-2
//!   Programming Manual*.
//! - The memory map, the SIMM flash windows (`0x0600_0000` and `0x0680_0000` for program
//!   SIMMs 1 and 2, `0x0420_0000` banked through `0x040C_0088` for SIMMs 3 to 6), the SS
//!   text layer and colour RAM: MAME 0.289 `capcom/cps3.cpp` (BSD-3-Clause), as hardware.
//! - The flash commands (unlock `AA`/`55` at `555`/`2AA`, program `A0`): Fujitsu's public
//!   MBM29F016A data sheet.
//! - The WD33C93A (Select-And-Transfer, polled Data register): Western Digital's public
//!   data sheet (`forge-wd33c93`); TEST UNIT READY, REQUEST SENSE and READ(10): SCSI-2.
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

/// The install screen's SS tilemap.
const INSTALL_MAP_AT: u32 = 0x0000_A000;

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

/// Work RAM of ours while we run: CD data, a directory sector, a command block.
const BUF: u32 = 0x0204_0000;
const DIR_BUF: u32 = 0x0206_0000;
const CDB_RAM: u32 = 0x0206_1000;

/// Sectors read at a time while installing (128 KiB).
const CHUNK_SECTORS: u32 = 64;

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

/// Text lines of the install screen.
const INSTALL_TEXT: [(usize, &str); 3] =
    [(11, "EMUFORGE CPS-3 BOOT"), (14, "INSTALLING THE GAME FROM ITS CD"), (16, "INTO THE SIMMS")];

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
    /// `MOV.L Rm,@Rn`.
    fn stl(&mut self, m: u16, n: u16) {
        self.op(0x2002 | (n << 8) | (m << 4));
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
    /// `MOV.W @Rm+,Rn`.
    fn ldw_inc(&mut self, m: u16, n: u16) {
        self.op(0x6005 | (n << 8) | (m << 4));
    }
    /// `MOV.L @Rm+,Rn`.
    fn ldl_inc(&mut self, m: u16, n: u16) {
        self.op(0x6006 | (n << 8) | (m << 4));
    }
    /// `MOV.L Rm,@-R15`.
    fn push(&mut self, m: u16) {
        self.op(0x2F06 | (m << 4));
    }
    /// `MOV.L @R15+,Rn`.
    fn pop(&mut self, n: u16) {
        self.op(0x60F6 | (n << 8));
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
    /// `ADD Rm,Rn`.
    fn add(&mut self, m: u16, n: u16) {
        self.op(0x300C | (n << 8) | (m << 4));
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
    /// `CMP/HS Rm,Rn`: T when `Rn >= Rm`, unsigned.
    fn cmphs(&mut self, m: u16, n: u16) {
        self.op(0x3002 | (n << 8) | (m << 4));
    }
    /// `OR Rm,Rn`.
    fn or(&mut self, m: u16, n: u16) {
        self.op(0x200B | (n << 8) | (m << 4));
    }
    /// `DT Rn`.
    fn dt(&mut self, n: u16) {
        self.op(0x4010 | (n << 8));
    }
    fn shll8(&mut self, n: u16) {
        self.op(0x4018 | (n << 8));
    }
    fn shll16(&mut self, n: u16) {
        self.op(0x4028 | (n << 8));
    }
    fn shlr8(&mut self, n: u16) {
        self.op(0x4019 | (n << 8));
    }
    fn shlr16(&mut self, n: u16) {
        self.op(0x4029 | (n << 8));
    }
    fn shll2(&mut self, n: u16) {
        self.op(0x4008 | (n << 8));
    }
    fn shll(&mut self, n: u16) {
        self.op(0x4000 | (n << 8));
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
const R10: u16 = 10;
const R11: u16 = 11;
const R12: u16 = 12;
const R13: u16 = 13;
const R14: u16 = 14;

/// The power-on path: drive, install, hand-off or "no game".
fn emit_boot(a: &mut Asm, erased: u32) {
    a.label("boot");
    a.lit(R8, SBIC);
    a.lit(R9, SBIC + 2);
    // R12 = 0 when a CD cart's drive is ready, else not 0.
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
    a.tst(R12, R12);
    a.bf("no_game"); // erased, and no ready drive
    a.bsr("install");
    a.mov_i(R12, -1); // installed once: do not install again
    a.bra("simms");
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

    // read_sectors: READ(10) of R6 sectors from LBA R4 into R5; R0 = the status byte.
    a.label("read_sectors");
    a.push_pr();
    a.lit(R7, CDB_RAM);
    a.mov_i(R0, 0x28);
    a.stb(R0, R7);
    a.add_i(R7, 1);
    a.mov_i(R0, 0);
    a.stb(R0, R7);
    a.add_i(R7, 1);
    for shift in [24u8, 16, 8, 0] {
        a.mov(R4, R0);
        match shift {
            24 => {
                a.shlr16(R0);
                a.shlr8(R0);
            }
            16 => a.shlr16(R0),
            8 => a.shlr8(R0),
            _ => {}
        }
        a.stb(R0, R7);
        a.add_i(R7, 1);
    }
    a.mov_i(R0, 0);
    a.stb(R0, R7);
    a.add_i(R7, 1);
    a.mov(R6, R0);
    a.shlr8(R0);
    a.stb(R0, R7);
    a.add_i(R7, 1);
    a.mov(R6, R0);
    a.stb(R0, R7);
    a.lit(R4, CDB_RAM);
    // Transfer count: sectors x 2048.
    a.shll8(R6);
    a.shll2(R6);
    a.shll(R6);
    a.bsr("scsi_cmd");
    a.pop_pr();
    a.rts();
    a.pool();

    // le32: the little-endian word at R4 (any alignment) in R0.
    a.label("le32");
    a.ldb_inc(R4, R0);
    a.extub(R0, R0);
    for shift in [8u8, 16, 24] {
        a.ldb_inc(R4, R1);
        a.extub(R1, R1);
        match shift {
            8 => a.shll8(R1),
            16 => a.shll16(R1),
            _ => {
                a.shll16(R1);
                a.shll8(R1);
            }
        }
        a.or(R1, R0);
    }
    a.rts();
}

/// `install`: the install screen, then every SIMM file of the CD's root directory into
/// its SIMM's flash.
fn emit_install(a: &mut Asm) {
    a.label("install");
    a.push_pr();
    a.lit(R1, INSTALL_MAP_AT);
    a.bsr("screen");
    // The primary volume descriptor (sector 16): the root directory's LBA at byte 158.
    a.mov_i(R4, 16);
    a.lit(R5, DIR_BUF);
    a.mov_i(R6, 1);
    a.bsr("read_sectors");
    a.lit(R4, DIR_BUF + 158);
    a.bsr("le32");
    a.mov(R0, R4);
    a.lit(R5, DIR_BUF);
    a.mov_i(R6, 1);
    a.bsr("read_sectors");
    a.lit(R13, DIR_BUF);
    a.label("dir_record");
    a.op(0x60D0); // MOV.B @R13,R0
    a.extub(R0, R0);
    a.tst(R0, R0);
    a.bt("dir_done");
    a.push(R0);
    a.mov(R13, R4);
    a.add_i(R4, 32);
    a.ldb_inc(R4, R0); // name length
    a.mov_i(R1, 2);
    a.op(0x3013); // CMP/GE R1,R0
    a.bf("dir_next");
    a.ldb_inc(R4, R10);
    a.extub(R10, R10);
    a.add_i(R10, -48); // SIMM digit
    a.ldb_inc(R4, R11);
    a.extub(R11, R11);
    a.add_i(R11, -48); // half: 0 or 1
    a.mov_i(R1, 1);
    a.cmphs(R1, R10); // x >= 1
    a.bf("dir_next");
    a.mov_i(R1, 6);
    a.cmphs(R10, R1); // 6 >= x
    a.bf("dir_next");
    a.mov_i(R1, 1);
    a.cmphs(R11, R1); // 1 >= h
    a.bf("dir_next");
    a.mov(R13, R4);
    a.add_i(R4, 2);
    a.bsr("le32");
    a.mov(R0, R12); // LBA
    a.mov(R13, R4);
    a.add_i(R4, 10);
    a.bsr("le32");
    a.mov(R0, R14); // size
    a.bsr("install_file");
    a.label("dir_next");
    a.pop(R0);
    a.add(R0, R13);
    a.bra("dir_record");
    a.label("dir_done");
    a.pop_pr();
    a.rts();
    a.pool();

    // install_file: SIMM R10, half R11, from LBA R12, R14 bytes, 128 KiB at a time.
    a.label("install_file");
    a.push_pr();
    a.push(R13);
    a.mov_i(R13, 0);
    a.label("file_chunk");
    a.cmphs(R14, R13); // offset >= size
    a.bt("file_done");
    a.mov(R12, R4);
    a.lit(R5, BUF);
    a.mov_i(R6, CHUNK_SECTORS as i8);
    a.bsr("read_sectors");
    a.bsr("program_chunk");
    a.add_i(R12, CHUNK_SECTORS as i8);
    a.lit(R0, CHUNK_SECTORS * 2048);
    a.add(R0, R13);
    a.bra("file_chunk");
    a.label("file_done");
    a.pop(R13);
    a.pop_pr();
    a.rts();
    a.pool();

    // program_chunk: 128 KiB from BUF into SIMM R10, half R11, at file offset R13.
    a.label("program_chunk");
    a.push(R10);
    a.push(R11);
    a.lit(R1, BUF);
    a.mov(R10, R0);
    a.cmpeq_i(1);
    a.bt("prog_main");
    a.cmpeq_i(2);
    a.bt("prog_main");
    // SIMMs 3-6: bank (x-3)*8 + h*4 + offset/2 MiB, written to 0x040C_0088 as (bank+2)<<16.
    a.add_i(R0, -3);
    a.shll2(R0);
    a.shll(R0);
    a.mov(R11, R2);
    a.shll2(R2);
    a.add(R2, R0);
    a.mov(R13, R2);
    a.shlr16(R2);
    a.op(0x4209); // SHLR2 R2
    a.op(0x4209); // SHLR2 R2
    a.op(0x4201); // SHLR R2: offset >> 21
    a.add(R2, R0);
    a.add_i(R0, 2);
    a.shll16(R0);
    a.lit(R2, 0x040C_0088);
    a.stl(R0, R2);
    // Window address: 0x0420_0000 + offset & 0x1F_FFFF.
    a.lit(R0, 0x001F_FFFF);
    a.mov(R13, R2);
    a.op(0x2209); // AND R0,R2
    a.lit(R0, 0x0420_0000);
    a.add(R0, R2);
    a.lit(R7, 0x0420_0AAA); // chip address 555 (odd byte lanes)
    a.lit(R10, 0x0420_0554); // chip address 2AA (even byte lanes)
    a.lit(R4, 0xAAAA);
    a.lit(R5, 0x5555);
    a.lit(R6, 0xA0A0);
    a.lit(R3, CHUNK_SECTORS * 1024);
    a.label("prog_gfx");
    a.stw(R4, R7);
    a.stw(R5, R10);
    a.stw(R6, R7);
    a.ldw_inc(R1, R0);
    a.stw(R0, R2);
    a.add_i(R2, 2);
    a.dt(R3);
    a.bf("prog_gfx");
    a.bra("prog_done");
    // SIMMs 1-2: 0x0600_0000 / 0x0680_0000 + offset, four chips in each 32-bit word.
    a.label("prog_main");
    // R2 = SIMM base: 0x0600_0000 + (x - 1) << 23.
    a.add_i(R0, -1);
    a.shll16(R0);
    a.shll8(R0);
    a.op(0x4001); // SHLR R0
    a.lit(R2, GAME_BASE);
    a.add(R0, R2);
    a.lit(R0, 0x1554);
    a.mov(R2, R7);
    a.add(R0, R7); // chip address 555
    a.lit(R0, 0x0AA8);
    a.mov(R2, R10);
    a.add(R0, R10); // chip address 2AA
    a.add(R13, R2);
    a.lit(R4, 0xAAAA_AAAA);
    a.lit(R5, 0x5555_5555);
    a.lit(R6, 0xA0A0_A0A0);
    a.lit(R3, CHUNK_SECTORS * 512);
    a.label("prog_word");
    a.stl(R4, R7);
    a.stl(R5, R10);
    a.stl(R6, R7);
    a.ldl_inc(R1, R0);
    a.stl(R0, R2);
    a.add_i(R2, 4);
    a.dt(R3);
    a.bf("prog_word");
    a.label("prog_done");
    a.pop(R11);
    a.pop(R10);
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
    rom[INSTALL_MAP_AT as usize..][..28 * 128].copy_from_slice(&text_map(&INSTALL_TEXT));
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
    emit_install(&mut a);
    assert!(a.pc <= TILES_AT, "boot code runs into its data");
    a.finish()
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
