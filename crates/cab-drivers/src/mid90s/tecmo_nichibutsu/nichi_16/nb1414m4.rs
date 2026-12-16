//! Nichibutsu NB1414M4 text blitter / protection MCU emulation.
//!
//! Used by Nichibutsu arcade boards including `terraf`, `legion`, `kozure`,
//! `cclimbr2` (`armedf` family) and `ninjemak` / `youma` (`galivan` family).
//!
//! Derived from audited MAME `mame0289` (`src/mame/nichibutsu/nb1414m4.cpp`,
//! `nb1414m4.h`, LGPL-2.1+, Angelo Salese, compatible with GPL-3.0-or-later).
#![forbid(unsafe_code)]

use forge_state::{StateIo, Stateful};

/// Nichibutsu NB1414M4 custom text-layer DMA / blitter device.
#[derive(Clone, Debug)]
pub struct Nb1414m4 {
    /// Internal data ROM (`nb1414m4` region, typically 16 KiB).
    rom: Vec<u8>,
    /// Previous `0x0200`-class command code for single-frame debounce.
    prev_0200_cmd: u16,
    /// Frame counter when `prev_0200_cmd` was executed.
    prev_0200_frame: u64,
    /// Active gameplay flag (suppresses title/insert-coin overlays when true).
    in_game: bool,
}

impl Nb1414m4 {
    /// Creates a new NB1414M4 device backed by `rom`.
    #[must_use]
    pub fn new(rom: Vec<u8>) -> Self {
        Self { rom, prev_0200_cmd: 0xFFFF, prev_0200_frame: 0, in_game: false }
    }

    /// Resets internal state to power-on defaults.
    pub fn reset(&mut self) {
        self.prev_0200_cmd = 0xFFFF;
        self.prev_0200_frame = 0;
        self.in_game = false;
    }

    /// VBlank synchronization pulse from the host board.
    pub fn vblank_trigger(&mut self) {}

    /// Executes an NB1414M4 command against `vram`, updating foreground scroll
    /// registers `scrollx` and `scrolly`.
    pub fn exec(
        &mut self,
        mcu_cmd: u16,
        vram: &mut [u8],
        scrollx: &mut u16,
        scrolly: &mut u16,
        frame_number: u64,
    ) {
        if vram.len() < 0x10 {
            return;
        }
        // Latch foreground scroll values from text VRAM parameter header.
        *scrollx = u16::from(vram[0x0D]) | (u16::from(vram[0x0E]) << 8);
        *scrolly = u16::from(vram[0x0B]) | (u16::from(vram[0x0C]) << 8);

        match mcu_cmd & 0xFF00 {
            // Title screen / continue overlays.
            0x0000 => {
                self.insert_coin_msg(vram, frame_number);
                self.credit_msg(vram, frame_number);
            }
            // Direct DMA / screen fill.
            0x0200 => self.cmd_0200(mcu_cmd & 0x0087, vram, frame_number),
            // Service / test mode status display.
            0x0600 => self.cmd_0600((mcu_cmd & 1) as u8, vram),
            // Gameplay HUD (scores, 1P/2P prompts, game over).
            0x0E00 => self.cmd_0e00(mcu_cmd & 0x00FF, vram, frame_number),
            // Ninja Emaki attract/POST no-op commands.
            0x8000 | 0xFF00 => {}
            _ => {}
        }
    }

    #[inline]
    fn rom_byte(&self, addr: usize) -> u8 {
        if self.rom.is_empty() { 0 } else { self.rom[addr % self.rom.len()] }
    }

    #[inline]
    fn rom_dst(&self, addr: usize) -> usize {
        let hi = usize::from(self.rom_byte(addr));
        let lo = usize::from(self.rom_byte(addr + 1));
        ((hi << 8) | lo) & 0x3FFF
    }

    #[inline]
    fn write_vram(vram: &mut [u8], idx: usize, val: u8) {
        if let Some(slot) = vram.get_mut(idx) {
            *slot = val;
        }
    }

    fn dma(&self, src: usize, dst: usize, size: usize, condition: bool, vram: &mut [u8]) {
        let blank_attr = self.rom_byte(0x13);
        for i in 0..size {
            let pos = i + dst;
            if pos < 18 {
                continue;
            }
            let tile = if condition { self.rom_byte(src + i) } else { 0x20 };
            let attr = if condition { self.rom_byte(src + size + i) } else { blank_attr };
            Self::write_vram(vram, pos, tile);
            Self::write_vram(vram, pos + 0x400, attr);
        }
    }

    fn fill(dst: usize, tile: u8, pal: u8, vram: &mut [u8]) {
        for i in 0..0x400 {
            let pos = i + dst;
            if pos < 18 {
                continue;
            }
            Self::write_vram(vram, pos, tile);
            Self::write_vram(vram, pos + 0x400, pal);
        }
    }

    fn insert_coin_msg(&self, vram: &mut [u8], frame_number: u64) {
        if self.in_game {
            return;
        }
        let credit_count = vram[0x0F];
        let blink = (frame_number & 0x10) != 0;
        if credit_count == 0 {
            let dst = self.rom_dst(0x0001);
            self.dma(0x0003, dst, 0x10, blink, vram);
        } else {
            let dst = self.rom_dst(0x0049);
            self.dma(0x004B, dst, 0x18, true, vram);
        }
    }

    fn credit_msg(&self, vram: &mut [u8], frame_number: u64) {
        let credit_count = vram[0x0F];
        let blink = (frame_number & 0x10) != 0;

        let dst = self.rom_dst(0x0023);
        self.dma(0x0025, dst, 0x10, true, vram);

        // Credit digits (BCD).
        let dst = self.rom_dst(0x0045);
        let tens =
            if (credit_count & 0xF0) != 0 { ((credit_count & 0xF0) >> 4) + 0x30 } else { 0x20 };
        let ones = (credit_count & 0x0F) + 0x30;
        Self::write_vram(vram, dst, tens);
        Self::write_vram(vram, dst + 0x400, self.rom_byte(0x0047));
        Self::write_vram(vram, dst + 1, ones);
        Self::write_vram(vram, dst + 0x401, self.rom_byte(0x0048));

        if self.in_game {
            return;
        }

        if credit_count == 1 {
            let dst = self.rom_dst(0x007B);
            self.dma(0x007D, dst, 0x18, blink, vram);
        } else if credit_count > 1 {
            let dst = self.rom_dst(0x00AD);
            self.dma(0x00AF, dst, 0x18, blink, vram);
        }
    }

    fn kozure_score_msg(&self, dst: usize, src_base: usize, vram: &mut [u8]) {
        let mut first_digit = false;
        for i in 0..6 {
            let byte = vram[(i / 2) + 5 + src_base * 3];
            let shift = if (i & 1) == 0 { 4 } else { 0 };
            let digit = (byte >> shift) & 0x0F;
            let ch = if first_digit || digit != 0 {
                first_digit = true;
                digit + 0x30
            } else {
                0x20
            };
            Self::write_vram(vram, dst + i, ch);
            Self::write_vram(vram, dst + i + 0x400, self.rom_byte(0x010F + src_base * 0x1C + i));
        }

        let fifth = vram.get(dst + 5).copied().unwrap_or(0x20);
        Self::write_vram(vram, dst + 6, if fifth == 0x20 { 0x20 } else { 0x30 });
        Self::write_vram(vram, dst + 6 + 0x400, self.rom_byte(0x010F + src_base * 0x1C + 6));
        Self::write_vram(vram, dst + 7, 0x30);
        Self::write_vram(vram, dst + 7 + 0x400, self.rom_byte(0x010F + src_base * 0x1C + 7));
    }

    fn cmd_0200(&mut self, mcu_cmd: u16, vram: &mut [u8], frame_number: u64) {
        self.in_game = (mcu_cmd & 0x80) != 0;

        if self.prev_0200_cmd == mcu_cmd && frame_number.saturating_sub(self.prev_0200_frame) <= 1 {
            return;
        }

        let tbl_off = 0x0330 + usize::from(mcu_cmd & 0x0F) * 2;
        let dst = self.rom_dst(tbl_off);

        if (dst & 0x07FF) != 0 {
            Self::fill(0x0000, self.rom_byte(dst), self.rom_byte(dst + 1), vram);
        } else {
            self.dma(dst, 0x0000, 0x0400, true, vram);
        }

        self.prev_0200_cmd = mcu_cmd;
        self.prev_0200_frame = frame_number;
    }

    fn cmd_0600(&self, is2p: u8, vram: &mut [u8]) {
        if vram.len() < 0x12 {
            return;
        }
        let v7 = vram[0x07];
        let v0f = vram[0x0F];
        let v10 = vram[0x10];
        let v11 = vram[0x11];
        let v04 = vram[0x04];
        let v05 = vram[0x05];
        let v06 = vram[0x06];
        let vp = vram[0x02 + usize::from(is2p)];

        let dst = self.rom_dst(0x01F5);
        Self::write_vram(vram, dst, (v7 & 0x07) + 0x30);

        let dst = self.rom_dst(0x01F8);
        self.dma(0x01FA + usize::from((v7 & 0x30) >> 4) * 0x18, dst, 12, true, vram);

        let dst = self.rom_dst(0x0262);
        self.dma(0x0264 + usize::from((v7 & 0x80) >> 7) * 0x18, dst, 12, true, vram);

        let dst = self.rom_dst(0x0294);
        self.dma(0x0296 + usize::from((v7 & 0x40) >> 6) * 0x18, dst, 12, true, vram);

        let dst = self.rom_dst(0x02C6);
        Self::write_vram(vram, dst, ((v0f & 0xF0) >> 4) + 0x30);

        let dst = self.rom_dst(0x02C9);
        Self::write_vram(vram, dst, (v0f & 0x0F) + 0x30);

        let dst = self.rom_dst(0x02CC);
        Self::write_vram(vram, dst, ((v10 & 0xF0) >> 4) + 0x30);

        let dst = self.rom_dst(0x02CF);
        Self::write_vram(vram, dst, (v10 & 0x0F) + 0x30);

        let dst = self.rom_dst(0x02D2);
        Self::write_vram(vram, dst, ((v11 & 0xF0) >> 4) + 0x30);
        Self::write_vram(vram, dst + 1, (v11 & 0x0F) + 0x30);

        let dst = self.rom_dst(0x02D6);
        self.dma(0x02D8 + usize::from(is2p) * 0x18, dst, 12, true, vram);

        let dst = self.rom_dst(0x0308);
        for i in 0..5 {
            let bit = usize::from((v04 >> (4 - i)) & 1);
            self.dma(0x0310 + bit * 6, dst + i * 0x20, 3, true, vram);
        }

        let dst = self.rom_dst(0x030A);
        for i in 0..7 {
            let bit = usize::from((vp >> (6 - i)) & 1);
            self.dma(0x0310 + bit * 6, dst + i * 0x20, 3, true, vram);
        }

        let dst = self.rom_dst(0x030C);
        for i in 0..8 {
            let bit = usize::from((v05 >> (7 - i)) & 1);
            self.dma(0x0310 + bit * 6, dst + i * 0x20, 3, true, vram);
        }

        let dst = self.rom_dst(0x030E);
        for i in 0..8 {
            let bit = usize::from((v06 >> (7 - i)) & 1);
            self.dma(0x0310 + bit * 6, dst + i * 0x20, 3, true, vram);
        }
    }

    fn cmd_0e00(&self, mcu_cmd: u16, vram: &mut [u8], frame_number: u64) {
        let dst = self.rom_dst(0x00DF);
        self.dma(0x00E1, dst, 8, true, vram);

        let dst = self.rom_dst(0x00FB);
        self.dma(0x00FD, dst, 8, (mcu_cmd & 0x01) == 0, vram);
        let dst = self.rom_dst(0x010D);
        self.kozure_score_msg(dst, 0, vram);

        if (mcu_cmd & 0x80) != 0 {
            let dst = self.rom_dst(0x0117);
            self.dma(0x0119, dst, 8, (mcu_cmd & 0x02) == 0, vram);
            let dst = self.rom_dst(0x0129);
            self.kozure_score_msg(dst, 1, vram);
        }

        if (mcu_cmd & 0x04) == 0 {
            let dst = self.rom_dst(0x0133);
            self.dma(0x0135, dst, 0x10, true, vram);
            self.insert_coin_msg(vram, frame_number);
            if (mcu_cmd & 0x18) == 0 {
                self.credit_msg(vram, frame_number);
            }
        }
    }
}

impl Stateful for Nb1414m4 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"14M4", 1, |io, _| {
            self.prev_0200_cmd.state(io);
            self.prev_0200_frame.state(io);
            self.in_game.state(io);
        });
    }
}
