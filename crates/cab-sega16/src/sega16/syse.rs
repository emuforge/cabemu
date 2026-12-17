//! Sega System E arcade board driver.
//!
//! Hardware architecture:
//! - Main CPU: Zilog Z80B at 5.369318 MHz (`10.738635 MHz / 2`), optionally
//!   replaced by an encrypted NEC MC-8123 (`opaopa`, `fantzn2`) or Sega
//!   315-5177 (`astrofl`).
//! - Video: Dual Sega 315-5124 (SMS Mode 4) VDPs at 10.738635 MHz, each with
//!   two 16 KiB VRAM banks and 32-byte CRAM (`00BBGGRR`). VDP2 (front layer)
//!   composites over VDP1 (back layer) using VDP2's Y1 transparency signal.
//! - Audio: Dual Sega SN76489 PSGs (integrated in the two 315-5124 VDPs) at
//!   3.579545 MHz (`10.738635 MHz / 3`).
//! - I/O: Intel 8255 PPI for coin counters and game-specific daughterboards
//!   (ADC0804 analog steering/throttle on *Hang-On Jr.*, NEC uPD4701A rotary
//!   dials on *Riddle of Pythagoras* and *Megumi Rescue*).
//!
//! Reference: MAME `src/mame/sega/segae.cpp` and `src/devices/video/315_5124.cpp`
//! (BSD-3-Clause).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_sn76489::{Kind as PsgKind, Psg};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

use crate::sega16::crypt315::{decode_sega_z80, mc8123_decode_rom};
use crate::sega16::manifests_s1c2::{find_game_meta, find_rom_layout};
use crate::sega16::rom_layout::unpack_set_roms;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

const SCREEN_W: usize = 256;
const SCREEN_H: usize = 192;
const SCANLINES_PER_FRAME: u16 = 262;
/// Z80 runs at 5.3693175 MHz (same as VDP pixel clock): 342 cycles/scanline.
const Z80_CYCLES_PER_LINE: u64 = 342;
/// Each SN76489 runs at 10.738635 MHz / 3 = 3.579545 MHz (2/3 of Z80 clock).
const PSG_CYCLES_PER_LINE: u64 = 228;
const AUDIO_FRAMES_PER_VIDEO_FRAME: usize = 735;

const STATUS_VINT: u8 = 0x80;
const STATUS_SPROVR: u8 = 0x40;
const STATUS_SPRCOL: u8 = 0x20;

/// Hardware I/O daughterboard variant on System E.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SysEIoKind {
    /// Standard 1P or 2P digital joystick cabinet.
    Joystick,
    /// Hang-On Jr. analog steering/throttle board (834-5805 with ADC0804).
    HangOnJr,
    /// Riddle of Pythagoras / Megumi Rescue rotary dial board (834-6193 with uPD4701A).
    Dial4701,
}

/// Sega 315-5124 (SMS1) Video Display Processor state (clean-room).
#[derive(Clone, Debug)]
struct Vdp315_5124 {
    /// 16 control registers (`0..16`).
    regs: [u8; 16],
    /// 32-byte Color RAM (`00BBGGRR`).
    cram: [u8; 32],
    /// 14-bit VRAM/CRAM address register.
    addr: u16,
    /// 2-bit command mode (`0`=VRAM read, `1`=VRAM write, `2`=reg write, `3`=CRAM write).
    code: u8,
    /// Second-byte control write latch flag.
    pending_ctrl: bool,
    /// Prefetched VRAM read buffer.
    read_buf: u8,
    /// Status register (bit 7 = VINT, bit 6 = sprite overflow, bit 5 = sprite collision).
    status: u8,
    /// Latched H-Int flag (cleared on status read).
    hint_pending: bool,
    /// Horizontal interrupt countdown register.
    line_counter: u8,
    /// Latched vertical scroll register (`regs[9]` sampled at line 0).
    reg9_latch: u8,
    /// Active scanline index (`0..262`) for V-counter reads.
    current_line: u16,
}

impl Vdp315_5124 {
    fn new() -> Self {
        Self {
            regs: [0; 16],
            cram: [0; 32],
            addr: 0,
            code: 0,
            pending_ctrl: false,
            read_buf: 0,
            status: 0x1F,
            hint_pending: false,
            line_counter: 0xFF,
            reg9_latch: 0,
            current_line: 0,
        }
    }

    fn reset(&mut self) {
        self.regs = [0; 16];
        self.cram = [0; 32];
        self.addr = 0;
        self.code = 0;
        self.pending_ctrl = false;
        self.read_buf = 0;
        self.status = 0x1F;
        self.hint_pending = false;
        self.line_counter = 0xFF;
        self.reg9_latch = 0;
        self.current_line = 0;
    }

    #[inline]
    fn irq_asserted(&self) -> bool {
        ((self.status & STATUS_VINT) != 0 && (self.regs[1] & 0x20) != 0)
            || (self.hint_pending && (self.regs[0] & 0x10) != 0)
    }

    #[inline]
    fn vcount(&self) -> u8 {
        if self.current_line < 219 {
            self.current_line as u8
        } else {
            self.current_line.wrapping_sub(6) as u8
        }
    }

    fn read_data(&mut self, vram: &[u8]) -> u8 {
        let out = self.read_buf;
        self.pending_ctrl = false;
        self.read_buf = vram[usize::from(self.addr & 0x3FFF)];
        self.addr = self.addr.wrapping_add(1) & 0x3FFF;
        out
    }

    fn write_data(&mut self, data: u8, vram: &mut [u8]) {
        self.pending_ctrl = false;
        if self.code == 3 {
            self.cram[usize::from(self.addr & 0x1F)] = data & 0x3F;
        } else {
            vram[usize::from(self.addr & 0x3FFF)] = data;
        }
        self.read_buf = data;
        self.addr = self.addr.wrapping_add(1) & 0x3FFF;
    }

    fn read_control(&mut self) -> u8 {
        let res = self.status;
        self.pending_ctrl = false;
        self.hint_pending = false;
        self.status = 0x1F;
        res
    }

    fn write_control(&mut self, data: u8, vram: &[u8]) {
        if !self.pending_ctrl {
            self.pending_ctrl = true;
            self.addr = (self.addr & 0x3F00) | u16::from(data);
        } else {
            self.pending_ctrl = false;
            self.code = (data >> 6) & 0x03;
            self.addr = ((u16::from(data) & 0x3F) << 8) | (self.addr & 0x00FF);
            match self.code {
                0 => {
                    self.read_buf = vram[usize::from(self.addr & 0x3FFF)];
                    self.addr = self.addr.wrapping_add(1) & 0x3FFF;
                }
                2 => {
                    let reg = usize::from(data & 0x0F);
                    self.regs[reg] = (self.addr & 0xFF) as u8;
                    self.code = 0;
                }
                _ => {}
            }
        }
    }

    /// The line timer at pixel 2 of `line` (0 is the first active line): the line counter
    /// counts down on the active lines and the first of the bottom border and reloads below
    /// them. Returns whether a line interrupt falls on this line (MAME 315_5124.cpp,
    /// `process_line_timer`).
    fn line_timer(&mut self, line: u16) -> bool {
        if line == 0 {
            self.reg9_latch = self.regs[9];
        }
        if line <= 192 {
            if self.line_counter == 0 {
                self.line_counter = self.regs[10];
                return true;
            }
            self.line_counter = self.line_counter.wrapping_sub(1);
        } else {
            self.line_counter = self.regs[10];
        }
        false
    }

    #[inline]
    fn cram_rgba(&self, pen: usize) -> [u8; 4] {
        // 315-5124 measured output levels (blue channel non-linear).
        const LEVEL: [u8; 4] = [0, 78, 160, 238];
        const BLUE_LEVEL: [u8; 4] = [0, 98, 160, 238];
        let v = usize::from(self.cram[pen & 0x1F]);
        let r = LEVEL[v & 3];
        let g = LEVEL[(v >> 2) & 3];
        let b = BLUE_LEVEL[(v >> 4) & 3];
        [r, g, b, 255]
    }

    /// Renders Mode 4 scanline `y` (`0..192`) into `rgba_out` (256 pixels) and `y1_out`.
    fn render_scanline(
        &mut self,
        y: usize,
        vram: &[u8],
        rgba_out: &mut [[u8; 4]; SCREEN_W],
        y1_out: &mut [u8; SCREEN_W],
    ) {
        let backdrop_idx = 0x10 + usize::from(self.regs[7] & 0x0F);
        let backdrop_rgba = self.cram_rgba(backdrop_idx);
        let backdrop_y1 = u8::from((self.regs[7] & 0x0F) != 0);

        if (self.regs[1] & 0x40) == 0 {
            rgba_out.fill(backdrop_rgba);
            y1_out.fill(backdrop_y1);
            return;
        }

        let mut line_pen = [0u8; SCREEN_W];
        let mut prio = [0u16; SCREEN_W];

        // Mode 4 background tilemap (32x28 tiles, 8x8 4bpp planar).
        let x_scroll =
            if (self.regs[0] & 0x40) != 0 && y < 16 { 0 } else { usize::from(self.regs[8]) };
        let start_col = (32 - (x_scroll >> 3)) & 0x1F;
        let fine_x = x_scroll & 7;
        let name_base = usize::from(self.regs[2] & 0x0E) << 10;
        let name_row_mask = (usize::from(self.regs[2] & 0x01) << 10) | 0x3BFF;
        let tile1_mask = (usize::from(self.regs[3]) << 1) | 1;
        let tile2_mask = (usize::from(self.regs[4] & 0x07) << 6) | 0x3F;

        for col in 0..32usize {
            let table_col = ((col + start_col) & 0x1F) << 1;
            let y_scroll = if (self.regs[0] & 0x80) != 0 && col > 23 {
                0
            } else {
                usize::from(self.reg9_latch)
            };
            let sy = (y + y_scroll) % 224;
            let name_row = ((sy >> 3) << 6) & name_row_mask;
            let naddr = (name_base + name_row + table_col) & 0x3FFE;
            let entry = u16::from_le_bytes([vram[naddr], vram[naddr + 1]]);

            let tile_num = usize::from(entry & 0x01FF);
            let hflip = (entry & 0x0200) != 0;
            let vflip = (entry & 0x0400) != 0;
            let pal = if (entry & 0x0800) != 0 { 0x10u8 } else { 0x00u8 };
            let hi_prio = (entry & 0x1000) != 0;

            let row_in_tile = if vflip { 7 - (sy & 7) } else { sy & 7 };
            let t1 = tile_num & tile1_mask;
            let t2 = tile_num & tile2_mask;
            let p0 = vram[((t1 << 5) + (row_in_tile << 2)) & 0x3FFF];
            let p1 = vram[((t1 << 5) + (row_in_tile << 2) + 1) & 0x3FFF];
            let p2 = vram[((t2 << 5) + (row_in_tile << 2) + 2) & 0x3FFF];
            let p3 = vram[((t2 << 5) + (row_in_tile << 2) + 3) & 0x3FFF];

            if col == 0 && fine_x > 0 {
                for px in 0..fine_x {
                    line_pen[px] = pal;
                    prio[px] = 0;
                }
            }

            for px in 0..8usize {
                let bit_idx = 7 - px;
                let c = ((p0 >> bit_idx) & 1)
                    | (((p1 >> bit_idx) & 1) << 1)
                    | (((p2 >> bit_idx) & 1) << 2)
                    | (((p3 >> bit_idx) & 1) << 3);
                let plot_x = fine_x + (col << 3) + if hflip { 7 - px } else { px };
                if plot_x < SCREEN_W {
                    line_pen[plot_x] = pal | c;
                    prio[plot_x] = u16::from(c) | if hi_prio { 0x1000 } else { 0 };
                }
            }
        }

        // Mode 4 sprites (up to 64 in SAT, 8 per scanline).
        let spr_h = if (self.regs[1] & 0x02) != 0 { 16i32 } else { 8i32 };
        let zoom_scale = if (self.regs[1] & 0x01) != 0 { 2 } else { 1 };
        let sat_base = (usize::from(self.regs[5]) << 7) & 0x3F00;
        let extra_off = 0x80 & ((usize::from(self.regs[5] & 1) << 7) | 0x7F);
        let extra_base = sat_base + extra_off;
        let spr_tile_mask = ((self.regs[6] & 0x03) << 6) | 0x3F;
        let spr_pat_hi = if (self.regs[6] & 0x04) != 0 { 256usize } else { 0 };
        let spr_shift = if (self.regs[0] & 0x08) != 0 { 8i32 } else { 0 };
        let mask_col0 = (self.regs[0] & 0x20) != 0;

        let mut selected: [(i32, usize, usize); 8] = [(0, 0, 0); 8];
        let mut sel_count = 0usize;

        for idx in 0..64usize {
            let mut sy = i32::from(vram[(sat_base + idx) & 0x3FFF]);
            if sy == 0xD0 {
                break;
            }
            if sy >= 240 {
                sy -= 256;
            }
            let mut parse_line = y as i32 - 1;
            let mut cmp_sy = sy;
            if zoom_scale > 1 {
                parse_line >>= 1;
                cmp_sy >>= 1;
            }
            if parse_line >= cmp_sy && parse_line < cmp_sy + spr_h {
                if sel_count < 8 {
                    let sline = (parse_line - cmp_sy) as usize;
                    let sx = i32::from(vram[(extra_base + idx * 2) & 0x3FFF]) - spr_shift;
                    let raw_tile = vram[(extra_base + idx * 2 + 1) & 0x3FFF] & spr_tile_mask;
                    let mut tile = usize::from(raw_tile) + spr_pat_hi;
                    if spr_h == 16 {
                        tile &= 0x1FE;
                    }
                    if sline >= 8 {
                        tile += 1;
                    }
                    selected[sel_count] = (sx, tile, (sline & 7) << 2);
                    sel_count += 1;
                } else {
                    self.status |= STATUS_SPROVR;
                    break;
                }
            }
        }

        let mut spr_hit = [false; SCREEN_W];
        for i in (0..sel_count).rev() {
            let (sx, tile, row_off) = selected[i];
            let z = if i < 4 { zoom_scale } else { 1 };
            let base = (tile << 5) + row_off;
            let p0 = vram[base & 0x3FFF];
            let p1 = vram[(base + 1) & 0x3FFF];
            let p2 = vram[(base + 2) & 0x3FFF];
            let p3 = vram[(base + 3) & 0x3FFF];

            for px in 0..8usize {
                let bit_idx = 7 - px;
                let c = ((p0 >> bit_idx) & 1)
                    | (((p1 >> bit_idx) & 1) << 1)
                    | (((p2 >> bit_idx) & 1) << 2)
                    | (((p3 >> bit_idx) & 1) << 3);
                if c == 0 {
                    continue;
                }
                let pen = 0x10 | c;
                let base_x = sx + (px as i32) * z;
                for dz in 0..z {
                    let plot_x = base_x + dz;
                    if !(0..SCREEN_W as i32).contains(&plot_x) {
                        continue;
                    }
                    let ux = plot_x as usize;
                    if (prio[ux] & 0x1000) == 0 || prio[ux] == 0x1000 {
                        line_pen[ux] = pen;
                        prio[ux] = u16::from(pen);
                    }
                    if spr_hit[ux] {
                        if !(mask_col0 && ux < 8) {
                            self.status |= STATUS_SPRCOL;
                        }
                    } else {
                        spr_hit[ux] = true;
                    }
                }
            }
        }

        let start_x = if mask_col0 {
            for x in 0..8 {
                rgba_out[x] = backdrop_rgba;
                y1_out[x] = backdrop_y1;
            }
            8
        } else {
            0
        };
        for x in start_x..SCREEN_W {
            rgba_out[x] = self.cram_rgba(usize::from(line_pen[x]));
            y1_out[x] = u8::from((prio[x] & 0x0F) != 0);
        }
    }
}

impl Stateful for Vdp315_5124 {
    fn state(&mut self, io: &mut StateIo) {
        self.regs.state(io);
        self.cram.state(io);
        self.addr.state(io);
        self.code.state(io);
        self.pending_ctrl.state(io);
        self.read_buf.state(io);
        self.status.state(io);
        self.hint_pending.state(io);
        self.line_counter.state(io);
        self.reg9_latch.state(io);
        self.current_line.state(io);
    }
}

/// Sega System E board state (without the CPU, so it implements [`Z80Bus`]).
struct SysEBoard {
    rom_opcodes: Vec<u8>,
    rom_data: Vec<u8>,
    /// Whether banked ROM (`0x10000..`) uses separate decrypted opcode bytes (`opaopa`).
    banked_encrypted: bool,
    io_kind: SysEIoKind,
    free_play_supported: bool,
    default_dsw_b: u8,
    /// Ports E1 and E2 with nothing pressed.
    joy_idle: [u8; 2],

    /// 16 KiB main work RAM (`0xC000..=0xFFFF`).
    ram: Vec<u8>,
    /// Four 16 KiB VRAM banks: `[vdp0_b0, vdp0_b1, vdp1_b0, vdp1_b1]`.
    vram: Vec<u8>,
    /// Port `0xF7` banking control latch.
    bank_reg: u8,

    /// Back-layer VDP (VDP1, ports `0xBA..=0xBB`).
    vdp1: Vdp315_5124,
    /// Front-layer VDP (VDP2, ports `0xBE..=0xBF`, drives Z80 `/INT`).
    vdp2: Vdp315_5124,

    /// VDP1 integrated SN76489 PSG (port `0x7B`).
    psg1: Psg,
    /// VDP2 integrated SN76489 PSG (ports `0x7E..=0x7F`).
    psg2: Psg,
    /// Z80 cycle base at the start of the current scanline.
    line_z80_start: u64,
    /// PSG cycle base at the start of the current scanline.
    line_psg_start: u64,

    /// i8255 PPI output latches (ports A, B, C) and control word.
    ppi_out: [u8; 3],
    ppi_ctrl: u8,

    /// Hang-On Jr. ADC0804 state.
    adc_select: u8,
    adc_value: u8,
    adc_intr_high: bool,
    adc_prev_wr: bool,

    /// uPD4701A rotary dial state for Riddle of Pythagoras / Megumi Rescue.
    dial_x: u16,
    dial_y: u16,
    dial_prev_cs: bool,
    dial_xy: bool,
    dial_ul: bool,

    /// Live inputs & DIP settings.
    config: DriverConfig,
    input: FrameInput,
    dsw_a: u8,
    dsw_b: u8,
}

impl SysEBoard {
    #[inline]
    fn vram_write_base(&self) -> usize {
        let sel = self.bank_reg >> 5;
        if (sel & 1) != 0 {
            // VDP1 opposite bank
            let bank = usize::from((sel & 4) == 0);
            bank * 0x4000
        } else {
            // VDP2 opposite bank
            let bank = usize::from((sel & 2) == 0);
            (2 + bank) * 0x4000
        }
    }

    #[inline]
    fn psg_cycle_at(&self, z80_at: u64) -> u64 {
        let delta = z80_at.saturating_sub(self.line_z80_start);
        self.line_psg_start + (delta * 2) / 3
    }

    fn compute_dips(&mut self) {
        let mut a = if self.config.dip_a != 0 { !self.config.dip_a } else { 0xFF };
        if self.config.free_play && self.free_play_supported {
            a = 0x0F;
        }
        let b = if self.config.dip_b != 0 { !self.config.dip_b } else { self.default_dsw_b };
        self.dsw_a = a;
        self.dsw_b = b;
    }

    fn read_port_e0(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut val = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            val &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            val &= !0x02;
        }
        if p1.has(ArcadePad::TEST) || self.input.service_active {
            val &= !0x04;
        }
        if p1.has(ArcadePad::SERVICE) {
            val &= !0x08;
        }
        if self.io_kind == SysEIoKind::HangOnJr {
            if p1.has(ArcadePad::START) {
                val &= !0x10;
            }
        } else {
            if p1.has(ArcadePad::START) {
                val &= !0x40;
            }
            if p2.has(ArcadePad::START) {
                val &= !0x80;
            }
        }
        val
    }

    fn read_joy_port(pad: ArcadePad) -> u8 {
        let mut val = 0xFFu8;
        if pad.has(ArcadePad::UP) {
            val &= !0x01;
        }
        if pad.has(ArcadePad::DOWN) {
            val &= !0x02;
        }
        if pad.has(ArcadePad::LEFT) {
            val &= !0x04;
        }
        if pad.has(ArcadePad::RIGHT) {
            val &= !0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            val &= !0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            val &= !0x20;
        }
        val
    }

    fn sample_hangonjr_analog(&self, channel: u8) -> u8 {
        if (channel & 1) == 0 {
            // Steering paddle: 0x20 (left) .. 0x80 (center) .. 0xE0 (right)
            let axis = self.input.axes[0][0];
            if axis != 0 {
                let scaled = 0x80i32 + ((i32::from(axis) * 0x60) / 32767);
                scaled.clamp(0x20, 0xE0) as u8
            } else if self.input.pads[0].has(ArcadePad::LEFT) {
                0x20
            } else if self.input.pads[0].has(ArcadePad::RIGHT) {
                0xE0
            } else {
                0x80
            }
        } else {
            // Accelerator pedal: 0x00 .. 0xFF (R2 trigger, BTN1, UP, Right Stick Y+, or Left Stick Y+)
            let trig_r2 = self.input.triggers[0][1];
            let axis_ry = self.input.axes[0][3];
            let axis_ly = self.input.axes[0][1];
            if self.input.pads[0].has(ArcadePad::BTN1) || self.input.pads[0].has(ArcadePad::UP) {
                0xFF
            } else if trig_r2 > 0 {
                trig_r2
            } else if axis_ry > 512 {
                ((i32::from(axis_ry) * 0xFF) / 32767).clamp(0, 0xFF) as u8
            } else if axis_ly > 512 {
                ((i32::from(axis_ly) * 0xFF) / 32767).clamp(0, 0xFF) as u8
            } else {
                0x00
            }
        }
    }

    fn read_ppi(&mut self, offset: u8) -> u8 {
        match offset & 3 {
            0 => match self.io_kind {
                SysEIoKind::HangOnJr => self.adc_value,
                SysEIoKind::Dial4701 => {
                    let count = if self.dial_xy { self.dial_y } else { self.dial_x };
                    if self.dial_ul {
                        let mut hi = ((count >> 8) & 0x0F) as u8;
                        let p1 = self.input.pads[0];
                        if !p1.has(ArcadePad::BTN1) && !self.input.pointer.left {
                            hi |= 0x80;
                        }
                        hi |= 0x40; // right button inactive high
                        if !p1.has(ArcadePad::BTN2) && !self.input.pointer.right {
                            hi |= 0x20;
                        }
                        hi
                    } else {
                        (count & 0xFF) as u8
                    }
                }
                SysEIoKind::Joystick => self.ppi_out[0],
            },
            1 => self.ppi_out[1],
            2 => match self.io_kind {
                SysEIoKind::HangOnJr => {
                    let lo = self.ppi_out[2] & 0x0F;
                    let intr_bit = if self.adc_intr_high { 0x10 } else { 0x00 };
                    0xE0 | intr_bit | lo
                }
                _ => self.ppi_out[2],
            },
            _ => self.ppi_ctrl,
        }
    }

    fn write_ppi(&mut self, offset: u8, val: u8) {
        match offset & 3 {
            0 => self.ppi_out[0] = val,
            1 => self.ppi_out[1] = val,
            2 => {
                self.ppi_out[2] = val;
                self.handle_ppi_port_c(val);
            }
            _ => {
                if (val & 0x80) == 0 {
                    // i8255 BSR (bit set/reset on Port C)
                    let bit = (val >> 1) & 7;
                    if (val & 1) != 0 {
                        self.ppi_out[2] |= 1 << bit;
                    } else {
                        self.ppi_out[2] &= !(1 << bit);
                    }
                    let pc = self.ppi_out[2];
                    self.handle_ppi_port_c(pc);
                } else {
                    self.ppi_ctrl = val;
                }
            }
        }
    }

    fn handle_ppi_port_c(&mut self, val: u8) {
        match self.io_kind {
            SysEIoKind::HangOnJr => {
                self.adc_select = val & 0x03;
                let rd_low = (val & 0x04) == 0;
                let wr_low = (val & 0x08) == 0;
                if rd_low {
                    self.adc_intr_high = true;
                }
                if wr_low || (self.adc_prev_wr && !wr_low) {
                    self.adc_value = self.sample_hangonjr_analog(self.adc_select);
                    self.adc_intr_high = false;
                }
                self.adc_prev_wr = wr_low;
            }
            SysEIoKind::Dial4701 => {
                let cs_low = (val & 0x10) == 0;
                self.dial_xy = (val & 0x08) != 0;
                self.dial_ul = (val & 0x04) != 0;
                if (val & 0x02) != 0 {
                    self.dial_x = 0;
                }
                if (val & 0x01) != 0 {
                    self.dial_y = 0;
                }
                self.dial_prev_cs = cs_low;
            }
            SysEIoKind::Joystick => {}
        }
    }

    fn update_dials(&mut self) {
        if self.io_kind != SysEIoKind::Dial4701 {
            return;
        }
        let mut dx = self.input.pointer.dx.round() as i32;
        if dx == 0 {
            if self.input.pads[0].has(ArcadePad::LEFT) {
                dx = -4;
            } else if self.input.pads[0].has(ArcadePad::RIGHT) {
                dx = 4;
            }
        }
        self.dial_x = self.dial_x.wrapping_add(dx as u16) & 0x0FFF;

        let mut dy = 0i32;
        if self.input.pads[1].has(ArcadePad::LEFT) {
            dy = -4;
        } else if self.input.pads[1].has(ArcadePad::RIGHT) {
            dy = 4;
        }
        self.dial_y = self.dial_y.wrapping_add(dy as u16) & 0x0FFF;
    }

    #[inline]
    fn rom_byte(buf: &[u8], off: usize) -> u8 {
        buf.get(off).copied().unwrap_or(0xFF)
    }
}

impl Z80Bus for SysEBoard {
    fn fetch(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => Self::rom_byte(&self.rom_opcodes, usize::from(address)),
            0x8000..=0xBFFF => {
                let bank = usize::from(self.bank_reg & 0x0F);
                let off = 0x10000 + bank * 0x4000 + usize::from(address & 0x3FFF);
                if self.banked_encrypted {
                    Self::rom_byte(&self.rom_opcodes, off)
                } else {
                    Self::rom_byte(&self.rom_data, off)
                }
            }
            0xC000..=0xFFFF => self.ram[usize::from(address & 0x3FFF)],
        }
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => Self::rom_byte(&self.rom_data, usize::from(address)),
            0x8000..=0xBFFF => {
                let bank = usize::from(self.bank_reg & 0x0F);
                let off = 0x10000 + bank * 0x4000 + usize::from(address & 0x3FFF);
                Self::rom_byte(&self.rom_data, off)
            }
            0xC000..=0xFFFF => self.ram[usize::from(address & 0x3FFF)],
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x0000..=0x7FFF => {}
            0x8000..=0xBFFF => {
                let base = self.vram_write_base();
                self.vram[base + usize::from(address & 0x3FFF)] = value;
            }
            0xC000..=0xFFFF => {
                self.ram[usize::from(address & 0x3FFF)] = value;
            }
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match (port & 0xFF) as u8 {
            0x7E => self.vdp1.vcount(),
            0x7F => {
                let h = at.saturating_sub(self.line_z80_start).min(341);
                ((h >> 1) & 0xFF) as u8
            }
            0xBA => {
                let bank = usize::from((self.bank_reg >> 7) & 1) * 0x4000;
                self.vdp1.read_data(&self.vram[bank..bank + 0x4000])
            }
            0xBB => self.vdp1.read_control(),
            0xBE => {
                let bank = (2 + usize::from((self.bank_reg >> 6) & 1)) * 0x4000;
                self.vdp2.read_data(&self.vram[bank..bank + 0x4000])
            }
            0xBF => self.vdp2.read_control(),
            0xE0 => self.read_port_e0(),
            0xE1 => Self::read_joy_port(self.input.pads[0]) & self.joy_idle[0],
            0xE2 => Self::read_joy_port(self.input.pads[1]) & self.joy_idle[1],
            0xF2 => self.dsw_a,
            0xF3 => self.dsw_b,
            p @ 0xF8..=0xFB => self.read_ppi(p - 0xF8),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match (port & 0xFF) as u8 {
            0x7B => {
                let t = self.psg_cycle_at(at);
                self.psg1.write(value, t)
            }
            0x7E | 0x7F => {
                let t = self.psg_cycle_at(at);
                self.psg2.write(value, t)
            }
            0xBA => {
                let bank = usize::from((self.bank_reg >> 7) & 1) * 0x4000;
                self.vdp1.write_data(value, &mut self.vram[bank..bank + 0x4000]);
                0
            }
            0xBB => {
                let bank = usize::from((self.bank_reg >> 7) & 1) * 0x4000;
                self.vdp1.write_control(value, &self.vram[bank..bank + 0x4000]);
                0
            }
            0xBE => {
                let bank = (2 + usize::from((self.bank_reg >> 6) & 1)) * 0x4000;
                self.vdp2.write_data(value, &mut self.vram[bank..bank + 0x4000]);
                0
            }
            0xBF => {
                let bank = (2 + usize::from((self.bank_reg >> 6) & 1)) * 0x4000;
                self.vdp2.write_control(value, &self.vram[bank..bank + 0x4000]);
                0
            }
            0xF7 => {
                self.bank_reg = value;
                0
            }
            p @ 0xF8..=0xFB => {
                self.write_ppi(p - 0xF8, value);
                0
            }
            _ => 0,
        }
    }

    fn int(&mut self, _at: u64) -> bool {
        self.vdp2.irq_asserted()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.vdp2.irq_asserted() { at } else { u64::MAX }
    }
}

/// Sega System E arcade driver implementation.
pub struct SysEDriver {
    rom_desc: &'static RomSetDesc,
    cpu: Z80,
    board: SysEBoard,
    framebuffer: Vec<u8>,
    mixer: AudioMixer,
    psg_total_cycles: u64,
}

impl SysEDriver {
    fn reset_inner(&mut self) {
        self.cpu = crate::z80::power_on();
        self.board.ram.fill(0);
        self.board.vram.fill(0);
        self.board.bank_reg = 0;
        self.board.vdp1.reset();
        self.board.vdp2.reset();
        self.board.psg1 = Psg::new(PsgKind::Sega);
        self.board.psg2 = Psg::new(PsgKind::Sega);
        self.board.line_z80_start = 0;
        self.board.line_psg_start = 0;
        self.board.ppi_out = [0; 3];
        self.board.ppi_ctrl = 0;
        self.board.adc_select = 0;
        self.board.adc_value = 0x80;
        self.board.adc_intr_high = true;
        self.board.adc_prev_wr = false;
        self.board.dial_x = 0;
        self.board.dial_y = 0;
        self.board.dial_prev_cs = false;
        self.board.dial_xy = false;
        self.board.dial_ul = false;
        self.board.compute_dips();
        self.framebuffer.fill(0);
        self.mixer.reset();
        self.psg_total_cycles = 0;
    }

    fn render_scanline(&mut self, y: usize) {
        let mut rgba1 = [[0u8; 4]; SCREEN_W];
        let mut y1_1 = [0u8; SCREEN_W];
        let mut rgba2 = [[0u8; 4]; SCREEN_W];
        let mut y1_2 = [0u8; SCREEN_W];

        let b1 = usize::from((self.board.bank_reg >> 7) & 1) * 0x4000;
        self.board.vdp1.render_scanline(
            y,
            &self.board.vram[b1..b1 + 0x4000],
            &mut rgba1,
            &mut y1_1,
        );
        let b2 = (2 + usize::from((self.board.bank_reg >> 6) & 1)) * 0x4000;
        self.board.vdp2.render_scanline(
            y,
            &self.board.vram[b2..b2 + 0x4000],
            &mut rgba2,
            &mut y1_2,
        );

        let row_off = y * SCREEN_W * 4;
        for x in 0..SCREEN_W {
            let px = if y1_2[x] != 0 { rgba2[x] } else { rgba1[x] };
            let o = row_off + x * 4;
            self.framebuffer[o..o + 4].copy_from_slice(&px);
        }
    }
}

impl ArcadeDriver for SysEDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Sega System E (Z80 @ 5.37 MHz, 2x 315-5124 VDP, 2x SN76489) - {}",
            self.rom_desc.shortname
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.input = *input;
        self.board.update_dials();
        self.board.psg1.clear();
        self.board.psg2.clear();

        let speed_pct = u64::from(self.board.config.cpu_speed_percent.clamp(25, 400));
        let cycles_per_line = (Z80_CYCLES_PER_LINE * speed_pct / 100).max(64);
        let lines = u64::from(SCANLINES_PER_FRAME);
        let (start, end) = crate::frame::bounds(self.cpu.cycles(), cycles_per_line * lines);
        // Pixel offsets in a line at which the VDPs act, in CPU cycles (pixel clock = CPU clock):
        // the line timer (2), the V counter (23), VINT (24) and the line interrupt (26), from
        // MAME 315_5124.cpp's `line_315_5124` and `DISPLAY_CB_HPOS`.
        const LINE_TIMER: u64 = 2;
        const VCOUNT: u64 = 23;
        const VINT: u64 = 24;
        const HINT: u64 = 26;

        // A frame starts at VBLANK: line 192, the first below the active display (`crate::frame`).
        for i in 0..SCANLINES_PER_FRAME {
            let line = (192 + i) % SCANLINES_PER_FRAME;
            let base = u64::from(i) * cycles_per_line;
            let at = |off: u64| crate::frame::at(start, base + off);
            self.board.line_z80_start = at(0);
            self.board.line_psg_start = self.psg_total_cycles;

            self.cpu.run(&mut self.board, at(LINE_TIMER));
            let hint1 = self.board.vdp1.line_timer(line);
            let hint2 = self.board.vdp2.line_timer(line);
            self.cpu.run(&mut self.board, at(VCOUNT));
            self.board.vdp1.current_line = line;
            self.board.vdp2.current_line = line;
            self.cpu.run(&mut self.board, at(VINT));
            if line == 193 {
                self.board.vdp1.status |= STATUS_VINT;
                self.board.vdp2.status |= STATUS_VINT;
            }
            self.cpu.run(&mut self.board, at(HINT));
            self.board.vdp1.hint_pending |= hint1;
            self.board.vdp2.hint_pending |= hint2;
            let line_end = if i + 1 == SCANLINES_PER_FRAME { end } else { at(cycles_per_line) };
            self.cpu.run(&mut self.board, line_end);

            if render_video && (line as usize) < SCREEN_H {
                self.render_scanline(line as usize);
            }

            self.psg_total_cycles += PSG_CYCLES_PER_LINE;
        }

        self.board.psg1.run_to(self.psg_total_cycles);
        self.board.psg2.run_to(self.psg_total_cycles);

        if render_audio {
            self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO_FRAME);
            self.mixer.mix_resampled_stereo(self.board.psg1.samples(), 128);
            self.mixer.mix_resampled_stereo(self.board.psg2.samples(), 128);
            self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.reset_inner();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.framebuffer }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.board.config = *config;
        self.board.compute_dips();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SYSE", 1, |io, _| {
            self.cpu.state(io);
            self.board.ram.state(io);
            self.board.vram.state(io);
            self.board.bank_reg.state(io);
            self.board.vdp1.state(io);
            self.board.vdp2.state(io);
            self.board.psg1.state(io);
            self.board.psg2.state(io);
            self.board.line_z80_start.state(io);
            self.board.line_psg_start.state(io);
            self.board.ppi_out.state(io);
            self.board.ppi_ctrl.state(io);
            self.board.adc_select.state(io);
            self.board.adc_value.state(io);
            self.board.adc_intr_high.state(io);
            self.board.adc_prev_wr.state(io);
            self.board.dial_x.state(io);
            self.board.dial_y.state(io);
            self.board.dial_prev_cs.state(io);
            self.board.dial_xy.state(io);
            self.board.dial_ul.state(io);
            self.psg_total_cycles.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.ram)
    }
}

/// Creates a Sega System E board driver from pre-unpacked ROM regions.
fn create_syse_from_regions(
    desc: &'static RomSetDesc,
    regions: &std::collections::BTreeMap<String, Vec<u8>>,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let shortname = desc.shortname;
    let meta = find_game_meta(shortname);

    let raw_rom = regions
        .get("maincpu")
        .cloned()
        .ok_or_else(|| format!("sega_syse: missing maincpu region for '{shortname}'"))?;

    let machine = meta.map_or("systeme", |m| m.machine);
    let init = meta.map_or("empty_init", |m| m.init);

    let (rom_opcodes, rom_data, banked_encrypted) = match (machine, init) {
        ("systemex_315_5177", _) => {
            let (op, dt) = decode_sega_z80("sega_315_5177", &raw_rom, 0x8000, 0, 0);
            (op, dt, false)
        }
        (_, "init_fantzn2") => {
            let key = regions.get("maincpu:key").map_or(&[][..], Vec::as_slice);
            let mut op = raw_rom.clone();
            let mut dt = raw_rom.clone();
            let fixed_len = raw_rom.len().min(0x8000);
            let (dec_op, dec_dt) = mc8123_decode_rom(&raw_rom[..fixed_len], key);
            op[..fixed_len].copy_from_slice(&dec_op);
            dt[..fixed_len].copy_from_slice(&dec_dt);
            (op, dt, false)
        }
        (_, "init_opaopa") => {
            let key = regions.get("maincpu:key").map_or(&[][..], Vec::as_slice);
            let (op, dt) = mc8123_decode_rom(&raw_rom, key);
            (op, dt, true)
        }
        _ => (raw_rom.clone(), raw_rom, false),
    };

    let io_kind = match machine {
        "hangonjr" => SysEIoKind::HangOnJr,
        "ridleofp" => SysEIoKind::Dial4701,
        _ => SysEIoKind::Joystick,
    };
    let free_play_supported = io_kind == SysEIoKind::Dial4701;
    let default_dsw_b = match shortname {
        "transfrm" | "astrofl" => 0xFC, // "1 Player Only" on, demo sound on
        "fantzn2" | "opaopa" | "opaopan" | "tetrisse" => 0xFD, // demo sound ON
        "megrescu" => 0xEF,             // upright cabinet
        "ridleofp" => 0xFE,             // 4 lives
        _ => 0xFF,
    };
    // Ports E1 and E2 with nothing pressed (MAME segae.cpp): 0 where no joystick is wired.
    let joy_idle = match shortname {
        "hangonjr" | "ridleofp" | "megrescu" => [0x00, 0x00],
        "fantzn2" | "slapshtr" | "transfrm" | "astrofl" => [0xFF, 0x00],
        _ => [0xFF, 0xFF],
    };

    let mut board = SysEBoard {
        rom_opcodes,
        rom_data,
        banked_encrypted,
        io_kind,
        free_play_supported,
        default_dsw_b,
        joy_idle,
        ram: vec![0; 0x4000],
        vram: vec![0; 0x10000],
        bank_reg: 0,
        vdp1: Vdp315_5124::new(),
        vdp2: Vdp315_5124::new(),
        psg1: Psg::new(PsgKind::Sega),
        psg2: Psg::new(PsgKind::Sega),
        line_z80_start: 0,
        line_psg_start: 0,
        ppi_out: [0; 3],
        ppi_ctrl: 0,
        adc_select: 0,
        adc_value: 0x80,
        adc_intr_high: true,
        adc_prev_wr: false,
        dial_x: 0,
        dial_y: 0,
        dial_prev_cs: false,
        dial_xy: false,
        dial_ul: false,
        config: *config,
        input: FrameInput::default(),
        dsw_a: 0xFF,
        dsw_b: default_dsw_b,
    };
    board.compute_dips();

    let mut drv = SysEDriver {
        rom_desc: desc,
        cpu: crate::z80::power_on(),
        board,
        framebuffer: vec![0; SCREEN_W * SCREEN_H * 4],
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        psg_total_cycles: 0,
    };
    drv.reset_inner();
    Ok(Box::new(drv))
}

/// Creates a Sega System E board driver for the loaded ROM set.
pub fn create_syse(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let desc = rom_set.desc;
    let layout = find_rom_layout(desc.shortname);
    let regions = unpack_set_roms(rom_set, layout);
    create_syse_from_regions(desc, &regions, config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sega16::manifests_s1c2::ROM_SETS;
    use std::collections::BTreeMap;

    fn synthetic_syse_driver(program: &[u8]) -> Box<dyn ArcadeDriver> {
        let desc = ROM_SETS
            .iter()
            .copied()
            .find(|s| s.shortname == "hangonjr")
            .expect("hangonjr manifest present");
        let mut rom = vec![0u8; 0x30000];
        rom[..program.len()].copy_from_slice(program);
        let mut regions = BTreeMap::new();
        regions.insert("maincpu".to_string(), rom);
        create_syse_from_regions(desc, &regions, &DriverConfig::default()).expect("create_syse")
    }

    #[test]
    fn vdp_315_5124_dual_layer_compositing_and_y1_transparency() {
        let mut vdp1 = Vdp315_5124::new();
        let mut vdp2 = Vdp315_5124::new();
        let mut vram1 = vec![0u8; 0x4000];
        let mut vram2 = vec![0u8; 0x4000];

        // Enable display on both VDPs, name table at 0x3800 (reg 2 = 0xFF)
        vdp1.regs[1] = 0x40;
        vdp1.regs[2] = 0xFF;
        vdp1.regs[3] = 0xFF;
        vdp1.regs[4] = 0xFF;
        vdp1.cram[1] = 0x03; // red
        // Tile 1 row 0 = all pen 1
        vram1[32] = 0xFF;
        // Name table tile (0,0) = tile 1
        vram1[0x3800] = 0x01;

        vdp2.regs[1] = 0x40;
        vdp2.regs[2] = 0xFF;
        vdp2.regs[3] = 0xFF;
        vdp2.regs[4] = 0xFF;
        vdp2.cram[2] = 0x0C; // green
        // Tile 1 row 0 = left 4 pixels pen 2, right 4 pixels pen 0 (transparent!)
        vram2[32 + 1] = 0xF0;
        vram2[0x3800] = 0x01;

        let mut rgba1 = [[0u8; 4]; SCREEN_W];
        let mut y1_1 = [0u8; SCREEN_W];
        let mut rgba2 = [[0u8; 4]; SCREEN_W];
        let mut y1_2 = [0u8; SCREEN_W];
        vdp1.render_scanline(0, &vram1, &mut rgba1, &mut y1_1);
        vdp2.render_scanline(0, &vram2, &mut rgba2, &mut y1_2);

        // Left 4 pixels: VDP2 opaque (green, y1=1); right 4 pixels: VDP2 transparent (y1=0) -> VDP1 red
        assert_eq!(y1_2[0], 1);
        assert_eq!(rgba2[0], [0, 238, 0, 255]);
        assert_eq!(y1_2[4], 0);
        assert_eq!(rgba1[4], [238, 0, 0, 255]);
    }

    #[test]
    fn syse_runs_z80_vram_banking_and_deterministic_savestate() {
        // Z80 program: write 0x01 to port 0xF7 (bank 1), write 0x5A to 0xC000,
        // write tone to PSG2 (port 0x7F), then HALT loop.
        let prog = [
            0x3E, 0x01, // LD A, 0x01
            0xD3, 0xF7, // OUT (0xF7), A
            0x3E, 0x5A, // LD A, 0x5A
            0x32, 0x00, 0xC0, // LD (0xC000), A
            0x3E, 0x80, // LD A, 0x80 (PSG2 tone 0 lo)
            0xD3, 0x7F, // OUT (0x7F), A
            0x3E, 0x04, // LD A, 0x04 (PSG2 tone 0 hi)
            0xD3, 0x7F, // OUT (0x7F), A
            0x3E, 0x90, // LD A, 0x90 (PSG2 ch0 max vol)
            0xD3, 0x7F, // OUT (0x7F), A
            0x18, 0xFE, // JR -2
        ];
        let mut drv = synthetic_syse_driver(&prog);
        let input = FrameInput::default();
        drv.step_frame(&input, true, true);
        assert_eq!(drv.system_ram().expect("ram")[0], 0x5A);
        assert!(drv.audio_samples().iter().any(|&s| s != 0), "PSG should produce audio");

        // Save state, advance 2 frames, reload, advance 2 frames -> identical video & audio
        let mut saver = StateIo::save();
        drv.state(&mut saver);
        let snap = saver.into_bytes();

        drv.step_frame(&input, true, true);
        let v1 = drv.video_frame().rgba.to_vec();
        let a1 = drv.audio_samples().to_vec();

        let mut loader = StateIo::load(snap);
        drv.state(&mut loader);
        assert!(loader.failed().is_none());

        drv.step_frame(&input, true, true);
        assert_eq!(drv.video_frame().rgba, v1.as_slice());
        assert_eq!(drv.audio_samples(), a1.as_slice());
    }
}
