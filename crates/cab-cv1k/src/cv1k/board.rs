//! The CV1000 board: an SH-3 with 8 or 16 MiB of main RAM, the blitter, the sound chip, and flash
//! and settings behind two serial and byte-wide ports.
//!
//! Follows MAME 0.289 `src/mame/cave/cv1k.cpp` (David Haywood, Luca Elia and MetalliC,
//! BSD-3-Clause).

use cab_board::{ArcadeDriver, ArcadePad, CpuMode, DriverConfig, FrameInput, VideoFrame, frame};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_sh3::{Bus, Sh3};
use forge_state::{StateIo, Stateful};

use super::{
    blitter::{Blitter, SCREEN},
    manifest::{has_test_switch, is_type_d},
    nand::Nand,
    rtc::Rtc,
    ymz770::Ymz770,
};

/// The CPU runs at 102.4 MHz, eight times the 12.8 MHz crystal.
const CLOCK: u64 = 102_400_000;
/// Frames a thousand seconds: 60.024 Hz, measured on the board.
const FRAMES: (u64, u64) = (60_024, 1000);
const RAM_BASE: u32 = 0x0C00_0000;
const ROM_LEN: usize = 0x40_0000;
/// Two sound flashes of 4 MiB.
const SOUND_LEN: usize = 0x80_0000;
/// The program flash (a 29LV160 or 29LV320) is 16 bits wide.
const ROM_WIDTH: u32 = 2;
/// The external interrupt pin of the vertical sync.
const IRQ_VSYNC: usize = 2;
/// Analog stick travel that counts as the lever's.
const STICK: i16 = 8_192;
/// What a saved file starts with.
const MAGIC: &[u8; 8] = b"CV1KNV01";

struct Board {
    rom: Vec<u8>,
    ram: Vec<u8>,
    blitter: Blitter,
    nand: Nand,
    rtc: Rtc,
    sound: Ymz770,
    /// The CPU's rate with the speed setting.
    clock: u64,
    dsw: u8,
    /// Port pins C, D, F and L, low when pressed.
    pins: [u8; 4],
}

/// The physical address ranges outside main RAM.
const NAND: u32 = 0x1000_0000;
const YMZ: u32 = 0x1040_0000;
const SERIAL: u32 = 0x10C0_0000;
const BLITTER: u32 = 0x1800_0000;

impl Bus for Board {
    #[inline(always)]
    fn ram_base(&self) -> u32 {
        RAM_BASE
    }

    #[inline(always)]
    fn ram(&self) -> &[u8] {
        &self.ram
    }

    #[inline(always)]
    fn ram_mut(&mut self) -> &mut [u8] {
        &mut self.ram
    }

    fn read(&mut self, addr: u32, size: u32, at: u64) -> u32 {
        let a = addr as usize;
        if a < ROM_LEN {
            return self.rom[a..a + size as usize].iter().fold(0, |v, &b| v << 8 | u32::from(b));
        }
        match addr & !7 {
            NAND | SERIAL => (0..size).fold(0, |v, i| v << 8 | u32::from(self.port(addr + i))),
            BLITTER.. if addr < BLITTER + 0x58 => {
                let v = self.blitter.read(addr - BLITTER, self.dsw, at);
                v >> ((4 - size) * 8 - (addr & 3) * 8) & (u32::MAX >> (32 - size * 8))
            }
            _ => 0,
        }
    }

    fn write(&mut self, addr: u32, size: u32, val: u32, at: u64) {
        match addr & !7 {
            NAND | SERIAL | YMZ => {
                for i in 0..size {
                    self.port_out(addr + i, (val >> ((size - 1 - i) * 8)) as u8, at);
                }
            }
            BLITTER.. if addr < BLITTER + 0x58 => {
                self.blitter.write(addr - BLITTER, val, &self.ram, at, self.clock);
            }
            _ => {}
        }
    }

    #[inline]
    fn is_rom(&self, addr: u32) -> bool {
        (addr as usize) < ROM_LEN
    }

    fn stable_until(&self, addr: u32, at: u64) -> u64 {
        if (BLITTER..BLITTER + 0x58).contains(&addr) {
            self.blitter.stable_until(addr - BLITTER, at)
        } else {
            0
        }
    }

    fn port_read(&mut self, port: usize, _at: u64) -> u8 {
        match port {
            2 => self.pins[0],
            3 => self.pins[1],
            5 => self.pins[2],
            10 => self.pins[3],
            // E has the flash's ready line (bit 5), J the FPGA's configuration: both ready.
            _ => 0xFF,
        }
    }
}

impl Board {
    fn port(&mut self, addr: u32) -> u8 {
        match addr {
            NAND => self.nand.read(),
            0x10C0_0001 => 0xFE | u8::from(self.rtc.output()),
            SERIAL.. => 0,
            _ => 0xFF,
        }
    }

    fn port_out(&mut self, addr: u32, val: u8, at: u64) {
        match addr {
            NAND => self.nand.write(val),
            0x1000_0001 => self.nand.command(val),
            0x1000_0002 => self.nand.address(val),
            YMZ..0x1040_0008 => {
                self.sound.run(at, self.clock);
                self.sound.write(addr, val);
            }
            0x10C0_0001 => self.rtc.pins(val & 1 != 0, val & 2 != 0, val & 4 != 0),
            // Chip enables of the flash.
            _ => {}
        }
    }

    fn set_inputs(&mut self, input: &FrameInput, test_switch: bool) {
        let pressed = |p: usize| {
            let (pad, axes) = (input.pads[p], input.axes[p]);
            let mut v = 0u8;
            let on = [
                pad.has(ArcadePad::UP) || axes[1] >= STICK,
                pad.has(ArcadePad::DOWN) || axes[1] <= -STICK,
                pad.has(ArcadePad::LEFT) || axes[0] <= -STICK,
                pad.has(ArcadePad::RIGHT) || axes[0] >= STICK,
                pad.has(ArcadePad::BTN1),
                pad.has(ArcadePad::BTN2),
                pad.has(ArcadePad::BTN3),
                pad.has(ArcadePad::BTN4),
            ];
            for (i, &on) in on.iter().enumerate() {
                v |= u8::from(on) << i;
            }
            !v
        };
        let any = |bit: u16| input.pads[0].has(bit) || input.pads[1].has(bit);
        let test = input.service_active || any(ArcadePad::TEST);
        let system = [
            any(ArcadePad::SERVICE),
            test,
            input.pads[0].has(ArcadePad::COIN),
            input.pads[1].has(ArcadePad::COIN),
            input.pads[0].has(ArcadePad::START),
            input.pads[1].has(ArcadePad::START),
        ];
        let mut c = 0u8;
        for (i, &on) in system.iter().enumerate() {
            c |= u8::from(on) << i;
        }
        self.pins = [!c, pressed(0), !(u8::from(test) << 1), pressed(1)];
        self.dsw = input.dip_a & 0x0F | u8::from(test_switch && input.service_active);
    }
}

fn cpu() -> Sh3 {
    let mut cpu = Sh3::new();
    cpu.set_boot_width(ROM_WIDTH);
    cpu
}

/// A CV1000-B or -D with its game.
pub struct Cv1kDriver {
    desc: &'static RomSetDesc,
    cpu: Sh3,
    hw: Board,
    config: DriverConfig,
    fb: Vec<u8>,
    mixer: AudioMixer,
    /// Frames since power-on, and the parts of an output sample and of a second left over.
    frames: u64,
    out_part: u64,
    second: u64,
    nvram: Vec<u8>,
    nvram_at: (u64, u64),
}

impl Cv1kDriver {
    /// The board with the set's chips.
    ///
    /// # Errors
    /// When the set lacks one of its regions.
    pub fn new(set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let mut rom = set.require_region("maincpu")?.to_vec();
        rom.resize(ROM_LEN, 0xFF);
        let nand = Nand::new(set.require_region("nand")?.to_vec());
        let mut sound = set.require_region("ymz770")?.to_vec();
        sound.truncate(SOUND_LEN);
        let sound = Ymz770::new(sound);
        let ram = if is_type_d(set.desc.shortname) { 0x100_0000 } else { 0x80_0000 };
        let mut s = Self {
            desc: set.desc,
            cpu: cpu(),
            hw: Board {
                rom,
                ram: vec![0; ram],
                blitter: Blitter::new(),
                nand,
                rtc: Rtc::new(),
                sound,
                clock: CLOCK,
                dsw: 0,
                pins: [0xFF; 4],
            },
            config: *config,
            fb: vec![0; SCREEN.0 * SCREEN.1 * 4],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frames: 0,
            out_part: 0,
            second: 0,
            nvram: Vec::new(),
            nvram_at: (0, 0),
        };
        s.apply_config(config);
        s.keep();
        Ok(s)
    }

    /// Brings the saved file up to date when the EEPROM or the flash was written.
    fn keep(&mut self) {
        let at = (self.hw.rtc.writes, self.hw.nand.writes);
        if self.nvram.is_empty() || at != self.nvram_at {
            self.nvram_at = at;
            self.nvram.clear();
            self.nvram.extend_from_slice(MAGIC);
            self.nvram.extend_from_slice(&self.hw.rtc.eeprom);
            self.hw.nand.changes(&mut self.nvram);
        }
    }

    fn run_cpu(&mut self, until: u64) {
        use cab_board::trace;
        if !trace::active() {
            self.cpu.run(&mut self.hw, until);
            return;
        }
        use std::fmt::Write as _;
        let mut lines = String::new();
        self.cpu.run_traced(&mut self.hw, until, &mut |t| {
            let _ = write!(lines, "{:08X} {:08X}", t.pc, t.sr);
            for r in t.r {
                let _ = write!(lines, " {r:08X}");
            }
            let _ = writeln!(lines, " {}", t.cycles);
            if lines.len() > 1 << 20 {
                trace::write_lines(&lines);
                lines.clear();
            }
        });
        trace::write_lines(&lines);
    }
}

impl ArcadeDriver for Cv1kDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let kind = if self.hw.ram.len() > 0x80_0000 { "D" } else { "B" };
        format!("Cave CV1000-{kind}: SH-3 @ 102.4 MHz, FPGA blitter, YMZ770C (320x240 @ 60.02 Hz)")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.cpu.set_idle_skip(self.config.cpu != CpuMode::Plain);
        self.hw.set_inputs(input, has_test_switch(self.desc.shortname));
        let clock = self.hw.clock;
        let (start, end) = frame::bounds_rate(self.cpu.cycles(), clock, FRAMES.0, FRAMES.1);
        if start >= 0 {
            self.cpu.raise_irq(IRQ_VSYNC);
        }
        self.run_cpu(end);

        self.second += 1000;
        if self.second >= FRAMES.0 {
            self.second -= FRAMES.0;
            self.hw.rtc.tick();
        }

        self.hw.sound.run(end, clock);
        self.out_part += u64::from(DEFAULT_SAMPLE_RATE) * FRAMES.1;
        self.mixer.begin_frame((self.out_part / FRAMES.0) as usize);
        self.out_part %= FRAMES.0;
        if render_audio {
            self.mixer.mix_resampled_mono(&self.hw.sound.samples, 256);
        }
        self.hw.sound.samples.clear();
        self.mixer.finish_frame(false);

        if render_video {
            self.hw.blitter.render(&mut self.fb);
        }
        self.frames += 1;
        self.keep();
    }

    fn reset(&mut self) {
        self.cpu = cpu();
        self.hw.ram.fill(0);
        self.hw.blitter = Blitter::new();
        self.hw.nand.reset();
        self.hw.rtc.pins(false, false, false);
        self.hw.sound.reset();
        self.mixer.reset();
        (self.frames, self.out_part, self.second) = (0, 0, 0);
    }

    fn fast_boot_frames(&self) -> usize {
        // The memory check, up to the check of the settings.
        1_200
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN.0 as u32, height: SCREEN.1 as u32, rgba: &self.fb }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.hw.clock = CLOCK * u64::from(config.cpu_speed_percent.clamp(25, 400)) / 100;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CV1K", 1, |io, _| {
            self.cpu.state(io);
            io.bytes(&mut self.hw.ram);
            self.hw.blitter.state(io);
            self.hw.nand.state(io);
            self.hw.rtc.state(io);
            self.hw.sound.state(io);
            self.frames.state(io);
            self.out_part.state(io);
            self.second.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            self.keep();
        }
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let Some((eeprom, flash)) =
            data.strip_prefix(MAGIC).and_then(|d| d.split_first_chunk::<512>())
        else {
            return;
        };
        self.hw.rtc.eeprom = *eeprom;
        self.hw.rtc.writes += 1;
        self.hw.nand.load_changes(flash);
        self.keep();
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.ram)
    }
}

/// Makes the board for `drivers()`.
///
/// # Errors
/// As [`Cv1kDriver::new`].
pub fn create_driver(
    set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Cv1kDriver::new(set, config)?))
}
