//! The Signetics 2650 conversions of the Donkey Kong board (`nintendo/dkong.cpp` `s2650`,
//! `herbiedk`): the 2650's memory map onto the board's, its interrupt, SENSE and FLAG lines,
//! the protection read through its extended ports, and the 8257's addresses through the
//! conversion's PROM.

use forge_s2650::Bus as S2650Bus;
use forge_state::{StateIo, Stateful};

use super::DkongExtBoard;

/// Processor cycles of the 2650 a scan line: `61.44 MHz / 5 / 4 / 2` is 1.536 MHz, three
/// clocks a cycle, and a line is 384 pixels of `61.44 MHz / 10`.
pub(super) const LINE: u64 = 32;
/// Lines of VBLANK from the frame's start: lines 240 to 263 and 0 to 15 (`dkong.h`).
pub(super) const VBLANK_LINES: u64 = 40;
/// Work RAM as MAME maps it: 0x1600-0x17FF, then 0x1C00-0x1F7F.
pub(super) const RAM_LEN: usize = 0x200 + 0x380;

/// The protection each set's 2650 reads through its extended ports (`dkong.cpp`
/// `s2650_port0_r`, `s2650_port1_r`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Protection {
    /// Hunchback, Super Bike DK, Hero in the Castle of Doom.
    Hunchbkd,
    /// Eight Ball Action.
    EightAct,
    /// Herbie at the Olympics.
    Herbiedk,
    /// Shooting Gallery.
    Shootgal,
    /// Special Forces.
    Spclforc,
}

/// The 2650 state a conversion adds to the board.
#[derive(Clone, Debug)]
pub(super) struct S2650Conv {
    pub protection: Protection,
    /// SENSE reads VBLANK inverted (`herbiedk` machines).
    pub sense_inverted: bool,
    /// The 2650's `INTREQ`, raised as VBLANK starts and cleared by its acknowledge.
    pub irq: bool,
    /// The cycle where this frame's VBLANK ends.
    pub vblank_end: u64,
    pub loopback: u8,
    pub prot_cnt: u8,
    pub flag: bool,
    /// The PROM's inverse: the 2650 address bucket for each 1 KiB of the 8257's addresses.
    pub rev_map: Vec<i16>,
}

impl S2650Conv {
    /// The conversion for `shortname`, or `None` for a Z80 board.
    pub fn for_set(shortname: &str, user1: &[u8]) -> Option<Self> {
        let (protection, sense_inverted) = match shortname {
            "hunchbkd" | "sbdk" | "herodk" | "herodku" => (Protection::Hunchbkd, false),
            "8ballact" | "8ballact2" => (Protection::EightAct, true),
            "herbiedk" => (Protection::Herbiedk, true),
            "shootgal" => (Protection::Shootgal, false),
            "spclforc" | "spcfrcii" => (Protection::Spclforc, true),
            _ => return None,
        };
        let mut rev_map = vec![-1i16; 0x200];
        for (i, &p) in user1.iter().take(0x200).enumerate() {
            rev_map[usize::from(p)] = i as i16;
        }
        Some(Self {
            protection,
            sense_inverted,
            irq: false,
            vblank_end: 0,
            loopback: 0,
            prot_cnt: 0,
            flag: false,
            rev_map,
        })
    }

    /// The 2650 address the 8257 reaches at `offset` (`hb_dma_read_byte`).
    pub fn dma_address(&self, offset: u16) -> Option<u16> {
        let bucket = self.rev_map[usize::from(offset >> 10) & 0x1FF];
        (bucket >= 0).then_some(((bucket as u16) << 7 & 0x7C00) | (offset & 0x3FF))
    }

    pub fn reset(&mut self) {
        self.irq = false;
        self.vblank_end = 0;
        self.loopback = 0;
        self.prot_cnt = 0;
        self.flag = false;
    }
}

impl Stateful for S2650Conv {
    fn state(&mut self, io: &mut StateIo) {
        self.irq.state(io);
        self.vblank_end.state(io);
        self.loopback.state(io);
        self.prot_cnt.state(io);
        self.flag.state(io);
    }
}

impl DkongExtBoard {
    /// A 2650 read: ROM at 0x0000, 0x2000, 0x4000 and 0x6000; the board's RAM and I/O at
    /// 0x1000-0x1FFF, mirrored at 0x3000, 0x5000 and 0x7000 (`dkong.cpp` `s2650_map`).
    pub(super) fn s2650_read(&mut self, address: u16) -> u8 {
        let a = address & 0x7FFF;
        if a & 0x1000 == 0 {
            return self.main_rom.get(usize::from(a)).copied().unwrap_or(0);
        }
        match a & 0x0FFF {
            o @ 0x000..=0x3FF => self.sprite_ram[usize::from(o)],
            0x400..=0x47F => self.read_mem(0x7C00),
            0x480 => self.read_mem(0x7C80),
            0x500..=0x57F => self.read_mem(0x7D00),
            0x580 => self.read_mem(0x7D80),
            o @ 0x600..=0x7FF => self.ram[usize::from(o - 0x600)],
            o @ 0x800..=0xBFF => self.video_ram[usize::from(o - 0x800)],
            o @ 0xC00..=0xF7F => self.ram[0x200 + usize::from(o - 0xC00)],
            o @ 0xF80..=0xF8F => self.read_mem(0x7800 | (o & 0x0F)),
            _ => 0,
        }
    }

    /// A 2650 write, mapped as [`Self::s2650_read`].
    pub(super) fn s2650_write(&mut self, address: u16, value: u8) {
        let a = address & 0x7FFF;
        if a & 0x1000 == 0 {
            return;
        }
        match a & 0x0FFF {
            o @ 0x000..=0x3FF => self.sprite_ram[usize::from(o)] = value,
            0x400..=0x47F => self.write_mem(0x7C00, value),
            o @ 0x500..=0x507 => self.write_mem(0x7D00 | (o & 7), value),
            // 0x584 is not connected.
            o @ (0x580..=0x583 | 0x585..=0x587) => self.write_mem(0x7D80 | (o & 7), value),
            o @ 0x600..=0x7FF => self.ram[usize::from(o - 0x600)] = value,
            o @ 0x800..=0xBFF => self.video_ram[usize::from(o - 0x800)] = value,
            o @ 0xC00..=0xF7F => self.ram[0x200 + usize::from(o - 0xC00)] = value,
            o @ 0xF80..=0xF8F => self.write_mem(0x7800 | (o & 0x0F), value),
            _ => {}
        }
    }
}

/// The 2650's bus on a conversion board.
pub(super) struct DkongExtS2650Bus<'a> {
    pub board: &'a mut DkongExtBoard,
}

impl DkongExtS2650Bus<'_> {
    fn conv(&mut self) -> &mut S2650Conv {
        self.board.s2650_conv.as_mut().expect("a 2650 board has its conversion")
    }
}

impl S2650Bus for DkongExtS2650Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.board.s2650_read(address)
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.board.s2650_write(address, value);
    }

    fn write_data(&mut self, value: u8, _at: u64) {
        self.conv().loopback = value;
    }

    fn read_ext(&mut self, port: u8, _at: u64) -> u8 {
        let c = self.conv();
        let post_dec = |c: &mut S2650Conv| {
            let v = c.loopback;
            c.loopback = v.wrapping_sub(1);
            v
        };
        match (port, c.protection) {
            (0, Protection::Hunchbkd | Protection::Shootgal) if c.flag => c.loopback,
            (0, Protection::Hunchbkd | Protection::Shootgal) => post_dec(c),
            (0, Protection::Spclforc) if !c.flag => c.loopback,
            (0, Protection::Spclforc) => post_dec(c),
            (1, Protection::Hunchbkd) => post_dec(c),
            (1, Protection::EightAct | Protection::Herbiedk) => {
                if c.loopback & 0x80 == 0 {
                    c.prot_cnt = c.prot_cnt.wrapping_add(1);
                }
                c.prot_cnt
            }
            _ => 0,
        }
    }

    fn sense(&mut self, at: u64) -> bool {
        let c = self.conv();
        (at < c.vblank_end) != c.sense_inverted
    }

    fn set_flag(&mut self, flag: bool, _at: u64) {
        let c = self.conv();
        if flag != c.flag {
            c.flag = flag;
            if flag {
                c.loopback = 0xFB;
            }
        }
    }

    fn int(&mut self, _at: u64) -> bool {
        self.conv().irq
    }

    fn int_vector(&mut self, _at: u64) -> u8 {
        self.conv().irq = false;
        0x03
    }
}
