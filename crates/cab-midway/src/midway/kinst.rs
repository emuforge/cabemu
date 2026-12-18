//! Rare / Midway Killer Instinct (`kinst`) and Killer Instinct 2 boards.
//!
//! Hardware (audited MAME `mame0289` `src/mame/rare/kinst.cpp`, BSD-3-Clause):
//! - Main CPU: R4600, little-endian, 100 MHz pipeline clock (`forge-mips3`).
//! - Memory: 512 KiB RAM at `0x0000_0000`, 8 MiB RAM at `0x0800_0000`, the 512 KiB `u98`
//!   boot EPROM at `0x1FC0_0000` (each EPROM read holds the CPU for 128 cycles of `RdRdy`).
//! - Video: a 320 x 240 BGR555 framebuffer read from RAM at `0x30000`, or at `0x58000` when
//!   bit 2 of the video control register is set; `6.25 MHz` pixel clock, 406 x 261 total.
//!   VBLANK drives `Int0`.
//! - Sound: Midway DCS (ADSP-2105, 2K SRAM board), commands through a data latch written on
//!   the rising edge of bit 1 of the sound control register.
//! - Disk: IDE hard disk on `Int1`, task file at `0x1000_0100` (a register every 8 bytes),
//!   device control at `0x1000_0170`. Killer Instinct 2 moves the control registers.

#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_ata::{AtaDrive, Image, put_text};
use forge_disc::HardDisk;
use forge_mips3::{Bus as MipsBus, Config as MipsConfig, Mips3, Model};
use forge_state::{StateIo, Stateful};

use super::dcs::{DCS_CLOCK_HZ, DcsBoard, DcsVariant};
pub use super::kinst_manifest::{DRIVER_ID, FAMILY_NAME, ROM_SETS};
use super::kinst_manifest::{HDD_REGION, REFRESH_HZ, SCREEN_H, SCREEN_W};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Pipeline cycles per scanline: 406 pixel clocks of `50 MHz / 8` at 100 MHz.
const CPU_CYCLES_PER_LINE: u64 = 406 * 16;
const TOTAL_LINES: u32 = 261;
const VBLANK_LINES: u32 = TOTAL_LINES - SCREEN_H;
/// CPU cycles per DCS cycle: 100 MHz and 10 MHz.
const DCS_PER_CPU: u64 = 100_000_000 / DCS_CLOCK_HZ;

const RAM_SIZE: usize = 0x8_0000;
const RAM2_BASE: u32 = 0x0800_0000;
const RAM2_SIZE: usize = 0x80_0000;
const ROM_BASE: u32 = 0x1FC0_0000;
const ROM_SIZE: usize = 0x8_0000;
/// `RdRdy` wait on every EPROM read (`kinst.cpp`, `rom_r`).
const ROM_WAIT: u64 = 128;

/// Which control map the board has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    Kinst,
    Kinst2,
    /// Killer Instinct 2 upgrade kit on a Killer Instinct board: its CPLD sits on the IDE
    /// drive/head register.
    Kinst2Uk,
}

impl Variant {
    fn from_set(desc: &RomSetDesc) -> Self {
        match desc.shortname {
            "kinst2uk" => Self::Kinst2Uk,
            _ if desc.canonical_parent() == "kinst2" => Self::Kinst2,
            _ => Self::Kinst,
        }
    }
}

/// The input and control registers' indices in [`KinstHw::ctrl`] order.
#[derive(Clone, Copy)]
enum Port {
    P1,
    P2,
    Volume,
    Unused,
    Dsw,
}

/// Everything on the main CPU's bus.
struct KinstHw {
    variant: Variant,
    ram: Box<[u8; RAM_SIZE]>,
    ram2: Box<[u8; RAM2_SIZE]>,
    rom: Box<[u8; ROM_SIZE]>,
    dcs: DcsBoard,
    p1: u32,
    p2: u32,
    dsw: u32,
    vram_control: u32,
    sound_reset: u32,
    sound_control: u32,
    sound_data: u32,
    coin_control: u32,
    prot_sel: u8,
    prot_cnt: u8,
    prot_rega: u8,
    prot_regb: u8,
    ide: AtaDrive,
    wait: u64,
}

impl KinstHw {
    fn port(&self, p: Port) -> u32 {
        match p {
            Port::P1 => self.p1,
            Port::P2 => self.p2,
            Port::Volume => {
                // Bit 1: the DCS has taken the last command (`control_r` bit 11).
                let status = u32::from(self.dcs.control_r() >> 11) & 1;
                0xFFFF_FFFD | (status << 1)
            }
            Port::Unused => 0xFFFF_FFFF,
            Port::Dsw => self.dsw,
        }
    }

    /// The port read at control slot `slot` (`0x1000_0080 + 8 * slot`).
    fn read_slot(&self, slot: u32) -> Option<Port> {
        Some(match (self.variant, slot) {
            (Variant::Kinst | Variant::Kinst2Uk, 0) => Port::P1,
            (Variant::Kinst | Variant::Kinst2Uk, 1) => Port::P2,
            (Variant::Kinst | Variant::Kinst2Uk, 2) => Port::Volume,
            (Variant::Kinst | Variant::Kinst2Uk, 3) => Port::Unused,
            (Variant::Kinst | Variant::Kinst2Uk, 4) => Port::Dsw,
            (Variant::Kinst2, 0) => Port::Volume,
            (Variant::Kinst2, 1) => Port::Dsw,
            (Variant::Kinst2, 2) => Port::P2,
            (Variant::Kinst2, 3) => Port::P1,
            (Variant::Kinst2, 4) => Port::Unused,
            _ => return None,
        })
    }

    fn write_slot(&mut self, slot: u32, v: u32) {
        let k2 = self.variant == Variant::Kinst2;
        match (k2, slot) {
            (false, 0) | (true, 3) => self.vram_control = v,
            (false, 1) | (true, 2) => {
                self.sound_reset = v;
                self.dcs.reset_w(v & 1 != 0);
            }
            (false, 2) | (true, 0) => {
                let prev = self.sound_control;
                self.sound_control = v;
                if prev & 2 == 0 && v & 2 != 0 {
                    self.dcs.data_w(self.sound_data as u16);
                }
            }
            (false, 3) | (true, 4) => self.sound_data = v,
            (false, 6) | (true, 7) => self.coin_control = v,
            _ => {}
        }
    }

    /// Video base in RAM bytes.
    fn video_base(&self) -> usize {
        if self.vram_control & 4 != 0 { 0x5_8000 } else { 0x3_0000 }
    }

    #[cold]
    #[inline(never)]
    fn read_slow(&mut self, addr: u32) -> u32 {
        let a = addr & !3;
        if (ROM_BASE..ROM_BASE + ROM_SIZE as u32).contains(&a) {
            self.wait += ROM_WAIT;
            let o = (a - ROM_BASE) as usize;
            return u32::from_le_bytes([
                self.rom[o],
                self.rom[o + 1],
                self.rom[o + 2],
                self.rom[o + 3],
            ]);
        }
        if (0x1000_0080..0x1000_00C0).contains(&a) {
            let slot = (a - 0x1000_0080) >> 3;
            return self.read_slot(slot).map_or(0xFFFF_FFFF, |p| self.port(p));
        }
        if (0x1000_0100..0x1000_0140).contains(&a) {
            let reg = ((a - 0x1000_0100) >> 3) as usize;
            if self.variant == Variant::Kinst2Uk && a == 0x1000_0130 && self.prot_sel != 0 {
                return (u32::from(self.prot_sel) << 4)
                    | u32::from(self.prot_cnt ^ self.prot_rega ^ self.prot_regb);
            }
            return self.ide_read(reg);
        }
        if a == 0x1000_0170 {
            return u32::from(self.ide.read_alt_status());
        }
        0xFFFF_FFFF
    }

    #[cold]
    #[inline(never)]
    fn write_slow(&mut self, addr: u32, v: u32) {
        let a = addr & !3;
        if (0x1000_0080..0x1000_00C0).contains(&a) {
            self.write_slot((a - 0x1000_0080) >> 3, v);
            return;
        }
        if (0x1000_0100..0x1000_0140).contains(&a) {
            let reg = ((a - 0x1000_0100) >> 3) as usize;
            if self.variant == Variant::Kinst2Uk && a == 0x1000_0130 {
                self.cpld_w(v);
            }
            if reg == 0 {
                self.ide.write_data(v as u16);
            } else {
                self.ide.write(reg as u8, v as u8);
            }
            return;
        }
        if a == 0x1000_0170 {
            self.ide.write_control(v as u8);
        }
    }

    /// A task file register through the 32-bit bus: one 16-bit word from the data register
    /// (`kinst.cpp` hands the ATA interface a 16-bit mask), a byte from the others.
    fn ide_read(&mut self, reg: usize) -> u32 {
        if reg == 0 { u32::from(self.ide.read_data()) } else { u32::from(self.ide.read(reg as u8)) }
    }

    /// The upgrade kit's CPLD, on writes to the drive/head register (`kinst.cpp`, `cpld_w`).
    fn cpld_w(&mut self, data: u32) {
        if data & 0x10 != 0 {
            if data & 0x40 != 0 {
                self.prot_sel = 0x05;
                self.prot_rega = (data & 0x0F) as u8;
            } else {
                self.prot_sel = 0x01;
                self.prot_regb = (data & 0x0F) as u8;
                self.prot_cnt = (self.prot_cnt + 1) & 0x0F;
            }
        } else {
            self.prot_sel = 0;
        }
    }
}

/// A zeroed memory of `N` bytes on the heap.
fn zeroed<const N: usize>() -> Box<[u8; N]> {
    vec![0u8; N].into_boxed_slice().try_into().unwrap_or_else(|_| unreachable!())
}

#[inline(always)]
fn rd32<const N: usize>(m: &[u8; N], o: usize) -> u32 {
    let o = o & (N - 1) & !3;
    let mut w = [0; 4];
    w.copy_from_slice(&m[o..o + 4]);
    u32::from_le_bytes(w)
}

#[inline(always)]
fn rd64<const N: usize>(m: &[u8; N], o: usize) -> u64 {
    let o = o & (N - 1) & !7;
    let mut w = [0; 8];
    w.copy_from_slice(&m[o..o + 8]);
    u64::from_le_bytes(w)
}

#[inline(always)]
fn wr64<const N: usize>(m: &mut [u8; N], o: usize, v: u64) {
    let o = o & (N - 1) & !7;
    m[o..o + 8].copy_from_slice(&v.to_le_bytes());
}

#[inline(always)]
fn wr32<const N: usize>(m: &mut [u8; N], o: usize, v: u32) {
    let o = o & (N - 1) & !3;
    m[o..o + 4].copy_from_slice(&v.to_le_bytes());
}

impl MipsBus for KinstHw {
    #[inline]
    fn read_u8(&mut self, addr: u32) -> u8 {
        if (addr as usize) < RAM_SIZE {
            return self.ram[addr as usize];
        }
        if addr.wrapping_sub(RAM2_BASE) < RAM2_SIZE as u32 {
            return self.ram2[(addr - RAM2_BASE) as usize];
        }
        (self.read_slow(addr) >> ((addr & 3) * 8)) as u8
    }

    #[inline]
    fn read_u16(&mut self, addr: u32) -> u16 {
        if (addr as usize) < RAM_SIZE {
            let o = addr as usize;
            return u16::from_le_bytes([self.ram[o], self.ram[o + 1]]);
        }
        if addr.wrapping_sub(RAM2_BASE) < RAM2_SIZE as u32 {
            let o = (addr - RAM2_BASE) as usize;
            return u16::from_le_bytes([self.ram2[o], self.ram2[o + 1]]);
        }
        (self.read_slow(addr) >> ((addr & 2) * 8)) as u16
    }

    #[inline]
    fn read_u32(&mut self, addr: u32) -> u32 {
        if (addr as usize) < RAM_SIZE {
            return rd32(&self.ram, addr as usize);
        }
        if addr.wrapping_sub(RAM2_BASE) < RAM2_SIZE as u32 {
            return rd32(&self.ram2, (addr - RAM2_BASE) as usize);
        }
        self.read_slow(addr)
    }

    #[inline(always)]
    fn fetch_u32(&mut self, addr: u32) -> u32 {
        if addr.wrapping_sub(RAM2_BASE) < RAM2_SIZE as u32 {
            return rd32(&self.ram2, (addr - RAM2_BASE) as usize);
        }
        if (addr as usize) < RAM_SIZE {
            return rd32(&self.ram, addr as usize);
        }
        if addr.wrapping_sub(ROM_BASE) < ROM_SIZE as u32 {
            return rd32(&self.rom, (addr - ROM_BASE) as usize);
        }
        self.read_slow(addr)
    }

    #[inline]
    fn read_u64(&mut self, addr: u32) -> u64 {
        if addr.wrapping_sub(RAM2_BASE) < RAM2_SIZE as u32 {
            return rd64(&self.ram2, (addr - RAM2_BASE) as usize);
        }
        if (addr as usize) < RAM_SIZE {
            return rd64(&self.ram, addr as usize);
        }
        u64::from(self.read_u32(addr)) | (u64::from(self.read_u32(addr.wrapping_add(4))) << 32)
    }

    #[inline]
    fn write_u64(&mut self, addr: u32, val: u64) {
        if addr.wrapping_sub(RAM2_BASE) < RAM2_SIZE as u32 {
            wr64(&mut self.ram2, (addr - RAM2_BASE) as usize, val);
        } else if (addr as usize) < RAM_SIZE {
            wr64(&mut self.ram, addr as usize, val);
        } else {
            self.write_u32(addr, val as u32);
            self.write_u32(addr.wrapping_add(4), (val >> 32) as u32);
        }
    }

    #[inline]
    fn write_u8(&mut self, addr: u32, val: u8) {
        if (addr as usize) < RAM_SIZE {
            self.ram[addr as usize] = val;
        } else if addr.wrapping_sub(RAM2_BASE) < RAM2_SIZE as u32 {
            self.ram2[(addr - RAM2_BASE) as usize] = val;
        } else {
            self.write_slow(addr, u32::from(val) << ((addr & 3) * 8));
        }
    }

    #[inline]
    fn write_u16(&mut self, addr: u32, val: u16) {
        if (addr as usize) < RAM_SIZE {
            let o = addr as usize;
            self.ram[o..o + 2].copy_from_slice(&val.to_le_bytes());
        } else if addr.wrapping_sub(RAM2_BASE) < RAM2_SIZE as u32 {
            let o = (addr - RAM2_BASE) as usize;
            self.ram2[o..o + 2].copy_from_slice(&val.to_le_bytes());
        } else {
            self.write_slow(addr, u32::from(val) << ((addr & 2) * 8));
        }
    }

    #[inline]
    fn write_u32(&mut self, addr: u32, val: u32) {
        if (addr as usize) < RAM_SIZE {
            wr32(&mut self.ram, addr as usize, val);
        } else if addr.wrapping_sub(RAM2_BASE) < RAM2_SIZE as u32 {
            wr32(&mut self.ram2, (addr - RAM2_BASE) as usize, val);
        } else {
            self.write_slow(addr, val);
        }
    }

    #[inline(always)]
    fn take_wait_cycles(&mut self) -> u64 {
        let wait = self.wait;
        if wait != 0 {
            self.wait = 0;
        }
        wait
    }
}

/// Killer Instinct board driver.
pub struct KinstDriver {
    rom_set: &'static RomSetDesc,
    cpu: Mips3,
    hw: KinstHw,
    fb: Framebuffer,
    mixer: AudioMixer,
    config: DriverConfig,
    audio_phase: f64,
    /// DCS cycles owed, in tenths (`DCS_PER_CPU`), carried between frames.
    dcs_debt: u64,
}

/// Creates the driver for a Killer Instinct set.
///
/// # Errors
/// Returns an error when the boot ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let boot =
        rom_set.region("maincpu").ok_or_else(|| "kinst: missing 'maincpu' region".to_string())?;
    let dcs_rom = rom_set.region("dcs").map(ToOwned::to_owned).unwrap_or_default();
    let image: Option<Box<dyn Image>> = match rom_set.take_disk(HDD_REGION) {
        Some(file) => Some(Box::new(HardDisk::from_chd(file)?)),
        None => None,
    };
    let drive = AtaDrive::new(image, 0);
    Ok(Box::new(KinstDriver::new(rom_set.desc, boot, dcs_rom, drive, config)))
}

impl KinstDriver {
    fn new(
        desc: &'static RomSetDesc,
        boot: &[u8],
        dcs_rom: Vec<u8>,
        mut drive: AtaDrive,
        config: &DriverConfig,
    ) -> Self {
        let mut rom = zeroed::<ROM_SIZE>();
        rom.fill(0xFF);
        let n = boot.len().min(ROM_SIZE);
        rom[..n].copy_from_slice(&boot[..n]);
        let variant = Variant::from_set(desc);
        let hw = KinstHw {
            variant,
            ram: zeroed(),
            ram2: zeroed(),
            rom,
            dcs: DcsBoard::new(DcsVariant::Dcs2k, dcs_rom),
            p1: 0xFFFF_FFFF,
            p2: 0xFFFF_FFFF,
            dsw: 0xFFFF_FFFF,
            vram_control: 0,
            sound_reset: 0,
            sound_control: 0,
            sound_data: 0,
            coin_control: 0,
            prot_sel: 0,
            prot_cnt: 0,
            prot_rega: 0,
            prot_regb: 0,
            ide: {
                set_drive_model(&mut drive, variant);
                drive
            },
            wait: 0,
        };
        let mut drv = KinstDriver {
            rom_set: desc,
            cpu: Mips3::new(MipsConfig { model: Model::R4600, big_endian: false, ec: 0 }),
            hw,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            config: *config,
            audio_phase: 0.0,
            dcs_debt: 0,
        };
        drv.reset();
        drv
    }
}

/// The drive model the boot ROM checks: `kinst.cpp` blanks the serial number and model fields
/// and writes `ST9150AG` at word 27 (Killer Instinct) or word 11 (Killer Instinct 2).
fn set_drive_model(drive: &mut AtaDrive, variant: Variant) {
    let mut w = drive.identify();
    w[10..20].fill(u16::from_be_bytes(*b"00"));
    w[27..47].fill(u16::from_be_bytes(*b"  "));
    let at = if variant == Variant::Kinst { 27 } else { 11 };
    put_text(&mut w[at..at + 4], "ST9150AG");
    drive.set_identify(w);
}

/// Active-low player word: buttons in bits 0..=5, stick in 6..=9, start 10, coin 11.
fn player_bits(pad: ArcadePad) -> u32 {
    let mut v = 0xFFFF_FFFFu32;
    let map = [
        (ArcadePad::BTN1, 0),
        (ArcadePad::BTN2, 1),
        (ArcadePad::BTN3, 2),
        (ArcadePad::BTN4, 3),
        (ArcadePad::BTN5, 4),
        (ArcadePad::BTN6, 5),
        (ArcadePad::UP, 6),
        (ArcadePad::DOWN, 7),
        (ArcadePad::LEFT, 8),
        (ArcadePad::RIGHT, 9),
        (ArcadePad::START, 10),
        (ArcadePad::COIN, 11),
    ];
    for (mask, bit) in map {
        if pad.has(mask) {
            v &= !(1 << bit);
        }
    }
    v
}

impl KinstDriver {
    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut w1 = player_bits(p1);
        let mut w2 = player_bits(p2);
        if input.service_active || p1.has(ArcadePad::TEST) {
            w1 &= !(1 << 12);
        }
        if p1.has(ArcadePad::SERVICE) {
            w2 &= !(1 << 13);
        }
        self.hw.p1 = w1;
        self.hw.p2 = w2;
        // All DIP switches off is the factory setting; free play is coinage `USA-Free Play`.
        let mut dsw = 0xFFFF_FFFFu32;
        if self.config.free_play {
            dsw = (dsw & !0x3E00) | 0x3000;
        }
        self.hw.dsw = dsw;
    }

    fn render(&mut self) {
        let base = self.hw.video_base();
        let ram = &self.hw.ram;
        let out = self.fb.rgba_mut();
        let w = SCREEN_W as usize;
        for y in 0..SCREEN_H as usize {
            let src = &ram[base + y * 640..base + y * 640 + w * 2];
            let dst = &mut out[y * w * 4..(y + 1) * w * 4];
            for (px, d) in src.as_chunks::<2>().0.iter().zip(dst.as_chunks_mut::<4>().0.iter_mut())
            {
                let c = u16::from_le_bytes([px[0], px[1]]);
                let r = (c & 0x1F) as u8;
                let g = ((c >> 5) & 0x1F) as u8;
                let b = ((c >> 10) & 0x1F) as u8;
                d[0] = (r << 3) | (r >> 2);
                d[1] = (g << 3) | (g >> 2);
                d[2] = (b << 3) | (b >> 2);
                d[3] = 0xFF;
            }
        }
    }

    /// Runs the CPU to `target` cycles, the DCS keeping pace, stopping early when a command
    /// went to the DCS.
    fn run_cpu_to(&mut self, target: u64, collect_audio: bool) {
        while self.cpu.cycles() < target {
            let chunk_end = if self.hw.dcs.is_input_full() {
                (self.cpu.cycles() + 64).min(target)
            } else {
                (self.cpu.cycles() + 1024).min(target)
            };
            let start = self.cpu.cycles();
            self.cpu.run(&mut self.hw, chunk_end);
            let ran = self.cpu.cycles() - start;
            self.dcs_debt += ran;
            let dcs_cycles = self.dcs_debt / DCS_PER_CPU;
            self.dcs_debt %= DCS_PER_CPU;
            if dcs_cycles > 0 {
                self.hw.dcs.run_cycles(dcs_cycles as u32, collect_audio);
            }
            self.cpu.set_irq_line(1, self.hw.ide.irq());
        }
    }
}

impl ArcadeDriver for KinstDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        "Killer Instinct: R4600 @ 100 MHz, 320x240 BGR555 framebuffer, DCS 2K ADSP-2105, IDE disk"
            .to_string()
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.hw.ram.fill(0);
        self.hw.ram2.fill(0);
        self.hw.vram_control = 0;
        self.hw.sound_reset = 0;
        self.hw.sound_control = 0;
        self.hw.sound_data = 0;
        self.hw.coin_control = 0;
        self.hw.prot_sel = 0;
        self.hw.prot_cnt = 0;
        self.hw.prot_rega = 0;
        self.hw.prot_regb = 0;
        self.hw.ide.reset();
        self.hw.wait = 0;
        self.hw.dcs.hard_reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
        self.audio_phase = 0.0;
        self.dcs_debt = 0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let sample_rate = self.mixer.sample_rate();
        let exact = f64::from(sample_rate) / REFRESH_HZ + self.audio_phase;
        let stereo_frames = exact.floor() as usize;
        self.audio_phase = exact - stereo_frames as f64;
        self.hw.dcs.begin_frame();

        // The frame starts at VBLANK (MAME's screen starts there at power-on).
        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let line_cycles = CPU_CYCLES_PER_LINE * speed / 100;
        let frame_start = self.cpu.cycles();
        self.cpu.set_irq_line(0, true);
        for line in 0..TOTAL_LINES {
            if line == VBLANK_LINES {
                self.cpu.set_irq_line(0, false);
            }
            let target = frame_start + line_cycles * u64::from(line + 1);
            self.run_cpu_to(target, render_audio);
        }
        if render_video {
            self.render();
        }
        if render_audio {
            self.mixer.begin_frame(stereo_frames);
            self.hw.dcs.mix_into(&mut self.mixer, 256);
            self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.ram[..])
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KINS", 1, |io, _| {
            self.cpu.state(io);
            self.hw.ram.state(io);
            self.hw.ram2.state(io);
            self.hw.dcs.state(io);
            self.hw.vram_control.state(io);
            self.hw.sound_reset.state(io);
            self.hw.sound_control.state(io);
            self.hw.sound_data.state(io);
            self.hw.coin_control.state(io);
            self.hw.prot_sel.state(io);
            self.hw.prot_cnt.state(io);
            self.hw.prot_rega.state(io);
            self.hw.prot_regb.state(io);
            self.hw.ide.state(io);
            self.mixer.state(io);
            self.audio_phase.state(io);
            self.dcs_debt.state(io);
            if io.loading() {
                self.hw.wait = 0;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dcs_clock_is_a_tenth_of_the_cpu() {
        assert_eq!(DCS_CLOCK_HZ * DCS_PER_CPU, 100_000_000);
    }

    /// A boot ROM that fills the framebuffer with a counting pattern, forever.
    fn pattern_rom() -> Vec<u8> {
        let prog: [u32; 9] = [
            0x3C01_A003, // lui r1, 0xA003 (the framebuffer, uncached)
            0x3403_9600, // ori r3, r0, 0x9600 (words in a frame)
            0xAC22_0000, // sw r2, 0(r1)
            0x2421_0004, // addiu r1, r1, 4
            0x2463_FFFF, // addiu r3, r3, -1
            0x1460_FFFC, // bne r3, r0, -4
            0x2442_0001, // addiu r2, r2, 1 (delay slot)
            0x0BF0_0000, // j 0xBFC00000
            0x0000_0000, // nop
        ];
        prog.iter().flat_map(|w| w.to_le_bytes()).collect()
    }

    fn save(drv: &mut KinstDriver) -> Vec<u8> {
        let mut io = StateIo::save();
        drv.state(&mut io);
        assert!(io.failed().is_none());
        io.into_bytes()
    }

    #[test]
    fn the_cpu_draws_into_the_ram_framebuffer() {
        let cfg = DriverConfig::default();
        let mut drv =
            KinstDriver::new(ROM_SETS[0], &pattern_rom(), Vec::new(), AtaDrive::new(None, 0), &cfg);
        drv.step_frame(&FrameInput::default(), true, true);
        let fb = drv.video_frame();
        assert!(fb.rgba.as_chunks::<4>().0.iter().any(|p| p[..3] != [0, 0, 0]));
    }

    #[test]
    fn a_savestate_replays_the_same_frames() {
        let cfg = DriverConfig::default();
        let input = FrameInput::default();
        let mut drv =
            KinstDriver::new(ROM_SETS[5], &pattern_rom(), Vec::new(), AtaDrive::new(None, 0), &cfg);
        drv.step_frame(&input, true, true);
        let snap = save(&mut drv);
        drv.step_frame(&input, true, true);
        drv.step_frame(&input, true, true);
        let a = (drv.fb.rgba().to_vec(), save(&mut drv));
        let mut io = StateIo::load(snap);
        drv.state(&mut io);
        assert!(io.failed().is_none());
        drv.step_frame(&input, true, true);
        drv.step_frame(&input, true, true);
        assert_eq!(a, (drv.fb.rgba().to_vec(), save(&mut drv)));
    }
}
