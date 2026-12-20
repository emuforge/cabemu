//! P&P Marketing's board of Police Trainer and Sharpshooter: an R3041 at 24 MHz wired big-endian, a blitter that
//! copies scaled rectangles of a 4096-pixel-wide ROM into a 512x256 picture by display lists in RAM, a Bt481
//! palette, light guns, a 93C66 and a BSMT2000.
//!
//! A port of MAME 0.289's `src/mame/misc/policetr.cpp` and `policetr_v.cpp` (BSD-3-Clause, Aaron Giles), with
//! the palette of `src/devices/video/bt48x.cpp` (BSD-3-Clause, Dirk Best).

use cab_board::bsmt::Bsmt;
use cab_gaelco::gaelco::common::FrameClock;
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_eeprom::microwire::Eeprom93c66;
use forge_r3000::{Bus, Cpu};
use forge_state::{StateIo, Stateful};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "policetr";

const CLOCK: u64 = 24_000_000;
const LINES: u64 = 262;
/// Lines of vertical blank, at the start of a frame here.
const BLANK: u64 = 22;
const SIZE: (usize, usize) = (394, 240);
const SOURCE_WIDTH: usize = 4096;
/// Ticks of the 24 MHz clock a sample of the BSMT2000, and from its reset until it takes a write.
const SAMPLE: u64 = 1002;
const BOOT: u64 = 120_000;

/// Where each part sits: Sharpshooter moved some.
struct Map {
    video_w: u32,
    bsmt_bank: u32,
    ramdac: u32,
}

/// The Bt481: an address, the three parts of a colour that it takes in turn, and a mask on the pixels.
#[derive(Default)]
struct Ramdac {
    address: u8,
    part: u8,
    parts: [u8; 3],
    mask: u8,
    colours: Vec<[u8; 4]>,
}

/// The board behind the R3041's bus.
struct Board {
    rom: Vec<u32>,
    ram: Vec<u32>,
    source: Vec<u8>,
    /// The rows of the ROM's picture, less one.
    source_rows: usize,
    picture: Vec<u8>,
    map: Map,
    latch: u8,
    clip: [u32; 4],
    source_at: (u16, u16),
    dest_at: (u16, u16),
    ramdac: Ramdac,
    eeprom: Eeprom93c66,
    control: u32,
    bsmt: Bsmt,
    bsmt_rom: Vec<u8>,
    /// The bank of the samples that the CPU reads, which is also the chip's register to write.
    bsmt_bank: u32,
    bsmt_offset: u32,
    bsmt_reg: u16,
    sample_due: u64,
    boot: u64,
    out: Vec<i16>,
    /// IRQ4 and IRQ5 as bits 4 and 5.
    lines: u8,
    /// Each gun's reading across and down, and the inputs.
    guns: [u32; 4],
    ports: [u32; 3],
    now: u64,
}

impl Board {
    fn run_bsmt(&mut self, to: u64) {
        while self.sample_due <= to {
            let (mut l, mut r) = (0, 0);
            if self.sample_due >= self.boot {
                self.bsmt.take();
                (l, r) = self.bsmt.sample(&self.bsmt_rom);
            }
            self.out.extend([l, r]);
            self.sample_due += SAMPLE;
        }
    }

    /// A display list from `offset` in RAM: each entry copies a rectangle of the ROM's picture, stepped in
    /// 16.16, into the picture, or fills it with one pixel, and names the next.
    fn render(&mut self, mut offset: u32) {
        let [min_x, min_y, max_x, max_y] = self.clip.map(|v| v as i32);
        offset &= 0x1FFF_FFFF;
        let mut guard = 0;
        while offset != 0x1FFF_FFFF && guard < 0x1_0000 {
            guard += 1;
            let at = (offset as usize / 4) & (self.ram.len() - 1);
            let e: [u32; 8] = std::array::from_fn(|n| self.ram[(at + n) & (self.ram.len() - 1)]);
            let mut src_x = e[0] & 0x0FFF_FFFF;
            let mut src_y = e[1] & ((self.source_rows as u32) << 16 | 0xFFFF);
            let (step_x, step_y) = (e[2], e[3]);
            let mut w = (e[4] & 0x1FF) as i32 + 1;
            let mut h = (e[4] >> 12 & 0x1FF) as i32 + 1;
            let mut x = (e[5] & 0x1FF) as i32;
            let mut y = (e[5] >> 12 & 0x1FF) as i32;
            let mask = !(e[6] >> 16) as u8;
            let colour = (e[6] >> 24) as u8 & !mask;
            if x > max_x {
                w -= 512 - x;
                x = 0;
            }
            if x < min_x {
                src_x = src_x.wrapping_add(step_x.wrapping_mul((min_x - x) as u32));
                w -= min_x - x;
                x = min_x;
            }
            if x + w > max_x {
                w = max_x - x + 1;
            }
            if y < min_y {
                src_y = src_y.wrapping_add(step_y.wrapping_mul((min_y - y) as u32));
                h -= min_y - y;
                y = min_y;
            }
            if y + h > max_y {
                h = max_y - y + 1;
            }
            let row = |sy: u32| ((sy >> 16) as usize & self.source_rows) * SOURCE_WIDTH;
            if step_x == 0 && step_y == 0 {
                let pixel = self.source[row(src_y) | ((src_x >> 16) as usize & (SOURCE_WIDTH - 1))];
                let pixel = colour | (pixel & mask);
                if w > 0 {
                    for dy in 0..h.max(0) {
                        let line = ((y + dy) as usize & 255) * 512;
                        let start = line + (x as usize).min(511);
                        let end = (start + w as usize).min(line + 512);
                        self.picture[start..end].fill(pixel);
                    }
                }
            } else {
                let mut sy = src_y;
                for dy in 0..h.max(0) {
                    let from = row(sy);
                    let line = ((y + dy) as usize & 255) * 512;
                    let mut sx = src_x;
                    for dx in 0..w.max(0) {
                        let pixel = self.source[from + ((sx >> 16) as usize & (SOURCE_WIDTH - 1))];
                        if pixel != 0 {
                            self.picture[line + ((x + dx) as usize & 511)] =
                                colour | (pixel & mask);
                        }
                        sx = sx.wrapping_add(step_x);
                    }
                    sy = sy.wrapping_add(step_y);
                }
            }
            offset = e[7] & 0x1FFF_FFFF;
        }
    }

    fn video_w(&mut self, reg: u32, data: u32, mask: u32) {
        match reg {
            0 => self.render(data),
            1 => self.latch = (data >> 24) as u8,
            2 => match self.latch {
                0x04 => self.source_at.0 = (data >> 16) as u16,
                0x14 => self.source_at.1 = (data >> 16) as u16,
                0x20 => (self.clip[1], self.clip[0]) = (data >> 12 & 0xFFF, data & 0xFFF),
                0x30 => (self.clip[3], self.clip[2]) = (data >> 12 & 0xFFF, data & 0xFFF),
                0x50 if mask & 0xFF00_0000 != 0 => {
                    let (x, y) = (usize::from(self.dest_at.0), usize::from(self.dest_at.1));
                    if x < 512 && y < 256 {
                        self.picture[y * 512 + x] = (data >> 24) as u8;
                    }
                }
                _ => {}
            },
            3 => match self.latch {
                0x10 => self.dest_at = ((data & 0xFFF) as u16, (data >> 12 & 0xFFF) as u16),
                0x50 => self.lines &= !0x10,
                0x60 => self.lines &= !0x20,
                _ => {}
            },
            _ => {}
        }
    }

    fn video_r(&self) -> u32 {
        match self.latch {
            0 | 2 => ((self.guns[usize::from(self.latch)] + 0x50) << 20) | 0x2000_0000,
            1 | 3 => (self.guns[usize::from(self.latch)] + 0x17) << 20,
            4 => {
                let (x, y) = (
                    usize::from(self.source_at.0) & 0xFFF,
                    usize::from(self.source_at.1) & self.source_rows,
                );
                u32::from(self.source[y << 12 | x]) << 24
            }
            _ => 0,
        }
    }

    fn control_w(&mut self, data: u32, mask: u32) {
        let old = self.control;
        self.control = (self.control & !mask) | (data & mask);
        if mask & 0x00FF_0000 != 0 {
            self.eeprom.wire(data >> 21 & 1 != 0, data >> 22 & 1 != 0, data >> 23 & 1 != 0);
        }
        // Turning the BSMT2000 off and on resets it.
        if mask & 0xFF00_0000 != 0 && old & 0x8000_0000 == 0 && self.control & 0x8000_0000 != 0 {
            self.run_bsmt(self.now);
            self.bsmt.reset();
            self.boot = self.now + BOOT;
        }
    }

    fn mmio_read(&mut self, addr: u32) -> u32 {
        let a = addr & 0x3FFF_FFFC;
        match a {
            0x40_0000 => self.video_r(),
            0x60_0000 => {
                let at = ((self.bsmt_bank << 16).wrapping_add(self.bsmt_offset)) as usize;
                u32::from(self.bsmt_rom.get(at).copied().unwrap_or(0)) << 8
            }
            0xA0_0000 => self.ports[0],
            0xA2_0000 => {
                self.run_bsmt(self.now);
                let mut v = self.ports[1] & !0x2080_0000;
                if self.bsmt.pending.is_none() {
                    v |= 0x0080_0000;
                }
                v | u32::from(self.eeprom.output()) << 29
            }
            0xA4_0000 => self.ports[2],
            _ => 0,
        }
    }

    fn mmio_write(&mut self, addr: u32, data: u32, mask: u32) {
        let a = addr & 0x3FFF_FFFC;
        let m = &self.map;
        if a & !0xF == m.video_w {
            self.video_w((a >> 2) & 3, data, mask);
            return;
        }
        if a == m.bsmt_bank {
            self.run_bsmt(self.now);
            self.bsmt_reg = data as u16;
            self.bsmt_bank = data;
            return;
        }
        if a >= m.ramdac && a < m.ramdac + 0x6_0000 && mask & 0x00FF_0000 != 0 {
            let byte = (data >> 16) as u8;
            let r = &mut self.ramdac;
            match (a - m.ramdac) >> 17 {
                0 => (r.address, r.part) = (byte, 0),
                1 => {
                    r.parts[usize::from(r.part)] = byte;
                    if r.part == 2 {
                        let [cr, cg, cb] = r.parts;
                        r.colours[usize::from(r.address)] = [cr, cg, cb, 255];
                        r.address = r.address.wrapping_add(1);
                    }
                    r.part = (r.part + 1) % 3;
                }
                _ => r.mask = byte,
            }
            return;
        }
        match a {
            0x70_0000 => {
                self.run_bsmt(self.now);
                if self.control & 0x8000_0000 != 0 {
                    self.bsmt.pending = Some((self.bsmt_reg as u8, data as u16));
                } else {
                    self.bsmt_offset = (self.bsmt_offset & !mask) | (data & mask);
                }
            }
            0xA0_0000 => self.control_w(data, mask),
            _ => {}
        }
    }
}

impl Bus for Board {
    #[inline(always)]
    fn ram_mask(&self) -> u32 {
        0x1_FFFF
    }

    #[inline(always)]
    fn ram_region_end(&self) -> u32 {
        0x2_0000
    }

    #[inline(always)]
    fn is_scratchpad(&self, _phys_addr: u32) -> bool {
        false
    }

    #[inline(always)]
    fn is_bios_rom(&self, phys_addr: u32) -> bool {
        phys_addr.wrapping_sub(0x1FC0_0000) < (self.rom.len() * 4) as u32
    }

    #[inline(always)]
    fn is_mmio(&self, phys_addr: u32) -> bool {
        phys_addr >= 0x2_0000 && !self.is_bios_rom(phys_addr)
    }

    fn set_cycle(&mut self, cycle: u64) {
        self.now = cycle;
    }

    #[inline(always)]
    fn read8(&mut self, phys_addr: u32) -> u8 {
        (self.read32(phys_addr & !3) >> (24 - 8 * (phys_addr & 3))) as u8
    }

    #[inline(always)]
    fn read16(&mut self, phys_addr: u32) -> u16 {
        (self.read32(phys_addr & !3) >> (16 - 8 * (phys_addr & 2))) as u16
    }

    #[inline(always)]
    fn read32(&mut self, phys_addr: u32) -> u32 {
        if phys_addr < 0x2_0000 {
            self.ram[(phys_addr as usize >> 2) & 0x7FFF]
        } else if self.is_bios_rom(phys_addr) {
            self.rom[(phys_addr - 0x1FC0_0000) as usize >> 2]
        } else {
            self.mmio_read(phys_addr)
        }
    }

    #[inline(always)]
    fn write8(&mut self, phys_addr: u32, value: u8) {
        let shift = 24 - 8 * (phys_addr & 3);
        self.write_masked(phys_addr & !3, u32::from(value) << shift, 0xFF << shift);
    }

    #[inline(always)]
    fn write16(&mut self, phys_addr: u32, value: u16) {
        let shift = 16 - 8 * (phys_addr & 2);
        self.write_masked(phys_addr & !3, u32::from(value) << shift, 0xFFFF << shift);
    }

    #[inline(always)]
    fn write32(&mut self, phys_addr: u32, value: u32) {
        self.write_masked(phys_addr, value, u32::MAX);
    }

    #[inline(always)]
    fn irq_lines(&self) -> u8 {
        self.lines
    }

    #[inline(always)]
    fn big_endian(&self) -> bool {
        true
    }
}

impl Board {
    #[inline(always)]
    fn write_masked(&mut self, addr: u32, value: u32, mask: u32) {
        if addr < 0x2_0000 {
            let w = &mut self.ram[(addr as usize >> 2) & 0x7FFF];
            *w = (*w & !mask) | (value & mask);
        } else if !self.is_bios_rom(addr) {
            self.mmio_write(addr, value, mask);
        }
    }
}

/// The board.
struct TrainerDriver {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    clock: FrameClock,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl TrainerDriver {
    fn show(&mut self) {
        let b = &self.board;
        let r = &b.ramdac;
        let rows = self.fb.rgba_mut().as_chunks_mut::<4>().0.as_chunks_mut::<{ SIZE.0 }>().0;
        for (y, row) in rows.iter_mut().enumerate() {
            for (to, &pen) in row.iter_mut().zip(&b.picture[y * 512..]) {
                *to = r.colours[usize::from(pen & r.mask)];
            }
        }
    }
}

impl ArcadeDriver for TrainerDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "P&P Marketing (R3041 @ 24 MHz + Bt481 + BSMT2000)".to_string()
    }

    fn light_guns(&self) -> usize {
        2
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        let [p1, p2] = [input.pads[0], input.pads[1]];
        let b = &mut self.board;
        let mut ports1 = 0xFFFF_0000u32;
        for (bit, pressed) in [
            (0x0001_0000, p2.has(ArcadePad::START)),
            (0x0002_0000, p1.has(ArcadePad::START)),
            (0x0004_0000, p2.has(ArcadePad::COIN)),
            (0x0008_0000, p1.has(ArcadePad::COIN)),
            (0x0020_0000, p1.has(ArcadePad::SERVICE)),
            (0x0100_0000, input.guns[0].fire),
            (0x0400_0000, input.guns[1].fire),
        ] {
            if pressed {
                ports1 &= !bit;
            }
        }
        b.ports[1] = ports1;
        for (n, gun) in input.guns.iter().take(2).enumerate() {
            b.guns[n * 2] = gun.scale_x(0, SIZE.0 as i32 - 1) as u32;
            b.guns[n * 2 + 1] = gun.scale_y(0, SIZE.1 as i32 - 1) as u32;
        }

        // A frame starts at vertical blank, with IRQ4, and IRQ5 comes as it ends.
        let (start, end) = self.clock.bounds(self.cpu.cycles);
        let first = start.unwrap_or(0);
        if start.is_some() {
            b.lines |= 0x10;
        }
        let blank_end = first + (end - first) * BLANK / LINES;
        self.cpu.run_until(&mut self.board, blank_end);
        self.board.lines |= 0x20;
        self.cpu.run_until(&mut self.board, end);
        let b = &mut self.board;
        b.run_bsmt(end);
        self.mixer.begin_frame(self.clock.out_samples());
        self.mixer.mix_resampled_stereo(&b.out, 256);
        b.out.clear();
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.show();
        }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        b.ram.fill(0);
        b.picture.fill(0);
        (b.latch, b.clip, b.source_at, b.dest_at) = (0, [0; 4], (0, 0), (0, 0));
        b.ramdac = Ramdac { mask: 0xFF, colours: vec![[0, 0, 0, 255]; 256], ..Ramdac::default() };
        (b.control, b.bsmt_bank, b.bsmt_offset, b.bsmt_reg, b.lines) = (0, 0, 0, 0, 0);
        b.bsmt = Bsmt::new(11);
        let now = self.cpu.cycles;
        self.cpu = Cpu::new();
        self.cpu.cycles = now;
        b.sample_due = now;
        b.boot = now + BOOT;
        b.out.clear();
        self.clock.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SIZE.0 as u32, height: SIZE.1 as u32, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.clock.set_speed(config.cpu_speed_percent);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PTRN", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            for w in b.ram.iter_mut() {
                w.state(io);
            }
            io.bytes(&mut b.picture);
            b.latch.state(io);
            b.clip.state(io);
            b.source_at.0.state(io);
            b.source_at.1.state(io);
            b.dest_at.0.state(io);
            b.dest_at.1.state(io);
            let r = &mut b.ramdac;
            r.address.state(io);
            r.part.state(io);
            r.parts.state(io);
            r.mask.state(io);
            for c in r.colours.iter_mut() {
                c.state(io);
            }
            b.eeprom.state(io);
            b.control.state(io);
            b.bsmt.state(io);
            b.bsmt_bank.state(io);
            b.bsmt_offset.state(io);
            b.bsmt_reg.state(io);
            b.sample_due.state(io);
            b.boot.state(io);
            b.lines.state(io);
            self.clock.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.board.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.board.eeprom.load(data);
    }
}

/// Creates the board of `rom_set`.
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let region = |name: &str| rom_set.require_region(name);
    let sharp = rom_set.desc.canonical_parent() == "sshooter"
        || matches!(rom_set.desc.shortname, "policetr13a" | "policetr13b");
    let map = if sharp {
        Map { video_w: 0x80_0000, bsmt_bank: 0x20_0000, ramdac: 0x30_0000 }
    } else {
        Map { video_w: 0x20_0000, bsmt_bank: 0x80_0000, ramdac: 0x90_0000 }
    };
    let rom: Vec<u32> =
        region("maincpu")?.as_chunks::<4>().0.iter().map(|b| u32::from_be_bytes(*b)).collect();
    let source = region("gfx")?.to_vec();
    let source_rows = source.len() / SOURCE_WIDTH - 1;
    // The samples: the first ROM, the second, and both again from 3f8000 as the set reloads them.
    let file = region("bsmt")?;
    let mut bsmt_rom = vec![0; 0x100_0000];
    let len = file.len().min(0x20_0000);
    bsmt_rom[..len].copy_from_slice(&file[..len]);
    bsmt_rom.copy_within(..len, 0x3F_8000);
    let mut driver = TrainerDriver {
        desc: rom_set.desc,
        cpu: Cpu::new(),
        board: Board {
            rom,
            ram: vec![0; 0x8000],
            source,
            source_rows,
            picture: vec![0; 512 * 256],
            map,
            latch: 0,
            clip: [0; 4],
            source_at: (0, 0),
            dest_at: (0, 0),
            ramdac: Ramdac::default(),
            eeprom: Eeprom93c66::new_x16(),
            control: 0,
            bsmt: Bsmt::new(11),
            bsmt_rom,
            bsmt_bank: 0,
            bsmt_offset: 0,
            bsmt_reg: 0,
            sample_due: 0,
            boot: BOOT,
            out: Vec::new(),
            lines: 0,
            guns: [0; 4],
            ports: [0xFFFF_0000, 0xFFFF_0000, 0xFFFF_0000],
            now: 0,
        },
        clock: FrameClock::new(CLOCK, 6_000),
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
