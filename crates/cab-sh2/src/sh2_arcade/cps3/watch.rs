//! What a game does at the boundary with the boot program, for `cabemu-dev cps3 watch`.
//!
//! The CPU is stepped one instruction at a time through a bus that notes, while the game's
//! code runs: its reads of the boot flash area (data a game takes from the boot program),
//! its jumps into that area, its reads of main RAM it never wrote (state it expects the
//! boot program to leave), and its reads of addresses no hardware answers. The boot
//! program in the flash area is ours; Capcom's is never loaded.

use std::collections::BTreeMap;

use cab_board::FrameInput;
use forge_sh2::{Bus as Sh2Bus, Sh2};

use super::{BIOS_SIZE, Cps3Driver, Cps3Hardware, MAIN_RAM_SIZE};

/// One kind of boundary event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// A data read of the boot flash area by the game's code.
    BiosRead,
    /// The game's code went on into the boot flash area (a call, jump or exception).
    BiosEntry,
    /// A read of main RAM the game had not written since reset.
    RamUnwritten,
    /// A read of an address no hardware of the board answers.
    Unmapped,
    /// A read of the WD33C93 SCSI controller (`0x0514_0000`).
    ScsiRead,
    /// A write to the WD33C93 SCSI controller (value written).
    ScsiWrite,
}

/// A boundary event, counted per `(kind, pc, addr)`.
#[derive(Clone, Debug)]
pub struct Event {
    /// Frame of the first time it happened.
    pub frame: usize,
    /// Times it happened.
    pub count: u64,
    /// Width of the access in bytes (0 for an entry).
    pub size: u8,
    /// Value read the first time (or, for an entry, `R0`).
    pub value: u32,
    /// For an entry: `R4..R7`, `PR`, `R15` the first time.
    pub regs: [u32; 6],
}

/// Everything one watched run noted.
#[derive(Debug, Default)]
pub struct Report {
    /// Events by `(kind, pc, addr)`.
    pub events: BTreeMap<(Kind, u32, u32), Event>,
    /// PC at the end of each frame.
    pub frame_pc: Vec<u32>,
    /// The first SCSI controller accesses in order: `(frame, pc, write, addr, value)`.
    pub scsi_log: Vec<(usize, u32, bool, u32, u32)>,
    /// Pictures taken at the frames asked for: `(frame, width, height, rgba)`.
    pub shots: Vec<(usize, u32, u32, Vec<u8>)>,
    /// Instructions executed, by 4-byte block of their address.
    pub pc_blocks: BTreeMap<u32, u64>,
}

struct WatchBus<'a> {
    hw: &'a mut Cps3Hardware,
    /// Address of the instruction being executed.
    pc: u32,
    frame: usize,
    ram_written: &'a mut [u64],
    report: &'a mut Report,
}

const fn in_bios(a: u32) -> bool {
    (a & 0x1FFF_FFFF) < BIOS_SIZE as u32
}

impl WatchBus<'_> {
    fn log_scsi(&mut self, write: bool, addr: u32, value: u32) {
        if self.report.scsi_log.len() < 40_000 {
            self.report.scsi_log.push((self.frame, self.pc, write, addr, value));
        }
    }

    fn note(&mut self, kind: Kind, addr: u32, size: u8, value: u32) {
        let frame = self.frame;
        self.report
            .events
            .entry((kind, self.pc, addr))
            .and_modify(|e| e.count += 1)
            .or_insert(Event { frame, count: 1, size, value, regs: [0; 6] });
    }

    fn on_read(&mut self, addr: u32, size: u8, value: u32) {
        if in_bios(self.pc) {
            return;
        }
        let a = addr & 0x1FFF_FFFF;
        if (0x0514_0000..0x0514_0004).contains(&a) {
            self.note(Kind::ScsiRead, a, size, value);
            self.log_scsi(false, a, value);
        }
        if in_bios(a) {
            self.note(Kind::BiosRead, a, size, value);
        } else if (0x0200_0000..0x0200_0000 + MAIN_RAM_SIZE as u32).contains(&a) {
            let off = (a - 0x0200_0000) as usize;
            let unwritten = (off..off + size as usize).any(|o| {
                let o = o.min(MAIN_RAM_SIZE - 1);
                self.ram_written[o / 64] & (1 << (o % 64)) == 0
            });
            if unwritten {
                self.note(Kind::RamUnwritten, a, size, value);
            }
        } else if !mapped(a) {
            self.note(Kind::Unmapped, a, size, value);
        }
    }

    fn on_write(&mut self, addr: u32, size: u8, value: u32) {
        let a = addr & 0x1FFF_FFFF;
        if (0x0514_0000..0x0514_0004).contains(&a) && !in_bios(self.pc) {
            self.note(Kind::ScsiWrite, a, size, value);
            self.log_scsi(true, a, value);
        }
        if (0x0200_0000..0x0200_0000 + MAIN_RAM_SIZE as u32).contains(&a) {
            let off = (a - 0x0200_0000) as usize;
            for o in off..(off + size as usize).min(MAIN_RAM_SIZE) {
                self.ram_written[o / 64] |= 1 << (o % 64);
            }
        }
    }
}

/// Whether some hardware answers a read of `a` (MAME 0.289 `cps3_map`).
const fn mapped(a: u32) -> bool {
    matches!(a,
        0x0000_0000..=0x0007_FFFF
        | 0x0200_0000..=0x0207_FFFF
        | 0x0300_0000..=0x0300_03FF
        | 0x0400_0000..=0x040B_FFFF
        | 0x040C_0000..=0x040C_000F
        | 0x040E_0000..=0x040E_02FF
        | 0x0410_0000..=0x043F_FFFF
        | 0x0500_0000..=0x0500_0007
        | 0x0500_0A00..=0x0500_0A1F
        | 0x0500_1000..=0x0500_1203
        | 0x0504_0000..=0x0504_FFFF
        | 0x0514_0000..=0x0514_0003
        | 0x0600_0000..=0x06FF_FFFF)
}

impl Sh2Bus for WatchBus<'_> {
    fn read_u8(&mut self, addr: u32, at: u64) -> u8 {
        let v = self.hw.read_u8(addr, at);
        self.on_read(addr, 1, u32::from(v));
        v
    }
    fn read_u16(&mut self, addr: u32, at: u64) -> u16 {
        let v = self.hw.read_u16(addr, at);
        self.on_read(addr, 2, u32::from(v));
        v
    }
    fn read_u32(&mut self, addr: u32, at: u64) -> u32 {
        let v = self.hw.read_u32(addr, at);
        self.on_read(addr, 4, v);
        v
    }
    fn write_u8(&mut self, addr: u32, val: u8, at: u64) {
        self.on_write(addr, 1, u32::from(val));
        self.hw.write_u8(addr, val, at);
    }
    fn write_u16(&mut self, addr: u32, val: u16, at: u64) {
        self.on_write(addr, 2, u32::from(val));
        self.hw.write_u16(addr, val, at);
    }
    fn write_u32(&mut self, addr: u32, val: u32, at: u64) {
        self.on_write(addr, 4, val);
        self.hw.write_u32(addr, val, at);
    }
    fn fetch_u16(&mut self, addr: u32, at: u64) -> u16 {
        self.hw.fetch_u16(addr, at)
    }
    fn fetch_internal_ram(&mut self, addr: u32, ram: &[u8; 4096], at: u64) -> Option<u16> {
        self.hw.fetch_internal_ram(addr, ram, at)
    }
    fn dma_read_u8(&mut self, addr: u32, at: u64) -> u8 {
        let v = self.hw.dma_read_u8(addr, at);
        self.on_read(addr, 1, u32::from(v));
        v
    }
    fn dma_read_u16(&mut self, addr: u32, at: u64) -> u16 {
        let v = self.hw.dma_read_u16(addr, at);
        self.on_read(addr, 2, u32::from(v));
        v
    }
    fn dma_read_u32(&mut self, addr: u32, at: u64) -> u32 {
        let v = self.hw.dma_read_u32(addr, at);
        self.on_read(addr, 4, v);
        v
    }
    fn irq_level(&self) -> u8 {
        self.hw.irq_level()
    }
}

/// Runs `frames` frames of `driver`, input from `input_for(frame)`, and notes the boundary.
pub fn run(
    driver: &mut Cps3Driver,
    frames: usize,
    input_for: &dyn Fn(usize) -> FrameInput,
    shots_at: &[usize],
) -> Report {
    let mut report = Report::default();
    let mut ram_written = vec![0u64; MAIN_RAM_SIZE / 64];
    for frame in 0..frames {
        let input = input_for(frame);
        let report_ref = &mut report;
        let ram_ref = &mut ram_written;
        driver.run_frame(&input, true, true, |cpu: &mut Sh2, hw, until| {
            while cpu.cycles() < until {
                let pc = cpu.pc;
                *report_ref.pc_blocks.entry(pc & !0x3).or_default() += 1;
                let mut bus = WatchBus {
                    hw,
                    pc,
                    frame,
                    ram_written: &mut *ram_ref,
                    report: &mut *report_ref,
                };
                cpu.step(&mut bus);
                if in_bios(cpu.pc) && !in_bios(pc) {
                    let r = cpu.r;
                    report_ref
                        .events
                        .entry((Kind::BiosEntry, pc, cpu.pc))
                        .and_modify(|e| e.count += 1)
                        .or_insert(Event {
                            frame,
                            count: 1,
                            size: 0,
                            value: r[0],
                            regs: [r[4], r[5], r[6], r[7], cpu.pr, r[15]],
                        });
                }
            }
        });
        report.frame_pc.push(driver.cpu.pc);
        if shots_at.contains(&frame) {
            let v = cab_board::ArcadeDriver::video_frame(driver);
            report.shots.push((frame, v.width, v.height, v.rgba.to_vec()));
        }
    }
    report
}
