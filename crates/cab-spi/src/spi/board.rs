//! The boards: the 386's memory map, the frame, inputs and savestates.
//!
//! The map and the registers are those that MAME's `seibu/seibuspi.cpp` (BSD-3-Clause; Ville
//! Linde, hap, Nicola Salmoria) gives.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, Framebuffer};
use forge_i386::{Acknowledge, Bus, Cpu};
use forge_state::{StateIo, Stateful};

use super::flash::Flash;
use super::graphics::{Graphics, SpriteChip};
use super::rtc::Ds2404;
use super::samples::{SampleRom, updated_flash};
use super::sound::{SampleMemory, Sound};
use super::video::{HEIGHT, Video, WIDTH};
use crate::{
    ArcadeDriver, ArcadePad, ControlHint, CpuMode, DriverConfig, FrameInput, VideoFrame, frame,
    standard_hints,
};

const RAM: usize = 0x4_0000;
const ROM: usize = 0x20_0000;

/// The dot clock is a quarter of this crystal.
const VIDEO_HZ: u64 = 28_636_363;
/// Crystal cycles of a line of 448 dots, and lines of a frame.
const LINE: u64 = 4 * 448;
const LINES: u64 = 296;

const STATE_VERSION: u32 = 1;

/// The 386's side of the board.
struct Main {
    ram: Box<[u8; RAM]>,
    rom: Box<[u8; ROM]>,
    video: Video,
    chip: SpriteChip,
    samples: SampleRom,
    rtc: Ds2404,
    sound: Sound,
    /// Bytes of the Z80's program the 386 has sent since it last touched its reset.
    sent: u32,
    /// Player and system switches, 0 when closed.
    inputs: u32,
    system: u32,
}

fn boxed<const N: usize>(mut data: Vec<u8>) -> Box<[u8; N]> {
    data.resize(N, 0);
    let Ok(out) = data.into_boxed_slice().try_into() else { unreachable!("resized to N") };
    out
}

/// `val`'s bytes at `addr` in a doubleword, and their mask.
#[inline]
fn lanes(addr: u32, val: u32, bytes: u32) -> (u32, u32) {
    let shift = (addr & 3) * 8;
    let mask = if bytes == 4 { u32::MAX } else { ((1 << (bytes * 8)) - 1) << shift };
    (val << shift, mask)
}

impl Main {
    /// Offsets of RAM that no register covers: from 800h on.
    const PLAIN: u32 = RAM as u32 - 0x800;

    /// A read that is not of plain RAM or ROM.
    #[cold]
    #[inline(never)]
    fn read_other(&mut self, addr: u32, bytes: u32) -> u32 {
        if (addr & 3) + bytes > 4 {
            // Two bus cycles.
            return (0..bytes)
                .fold(0, |val, n| val | self.read_other(addr.wrapping_add(n), 1) << (8 * n));
        }
        let (_, mask) = lanes(addr, 0, bytes);
        (self.read_doubleword(addr & !3, mask) & mask) >> ((addr & 3) * 8)
    }

    fn read_doubleword(&mut self, addr: u32, mask: u32) -> u32 {
        let at = addr as usize;
        match addr {
            0x400..=0x43f => {
                let word = (at - 0x400) / 2;
                u32::from(self.video.read_crtc(word))
                    | u32::from(self.video.read_crtc(word + 1)) << 16
            }
            // A status that the games wait for: always ready.
            0x600 => 1,
            0x604 => self.inputs,
            0x608 => u32::MAX,
            0x60c => self.system,
            0x680 if mask & 0xff != 0 => u32::from(self.sound.board.to_main.pop()),
            0x684 => {
                let board = &self.sound.board;
                u32::from(!board.to_sound.full()) | u32::from(!board.to_main.empty()) << 1
            }
            0x6dc => u32::from(self.rtc.read()),
            0x0..=0x3_ffff => {
                u32::from_le_bytes(*self.ram[at..].first_chunk().expect("inside the RAM"))
            }
            0x20_0000..=0x3f_ffff | 0xffe0_0000..=0xffff_ffff => {
                let at = at & (ROM - 1);
                u32::from_le_bytes(*self.rom[at..].first_chunk().expect("inside the ROM"))
            }
            0xa0_0000..=0x13f_ffff => {
                let off = addr - 0xa0_0000;
                u32::from_le_bytes([0, 1, 2, 3].map(|n| self.samples.read(off + n)))
            }
            _ => 0,
        }
    }

    /// A write that is not to plain RAM.
    #[cold]
    #[inline(never)]
    fn write_other(&mut self, addr: u32, val: u32, bytes: u32) {
        if (addr & 3) + bytes > 4 {
            for n in 0..bytes {
                self.write_other(addr.wrapping_add(n), val >> (8 * n) & 0xff, 1);
            }
            return;
        }
        let (val, mask) = lanes(addr, val, bytes);
        self.write_doubleword(addr & !3, val, mask);
    }

    fn write_doubleword(&mut self, addr: u32, val: u32, mask: u32) {
        let low = mask & 0xff != 0;
        match addr {
            0x400..=0x43f => {
                let word = (addr as usize - 0x400) / 2;
                self.video.write_crtc(word, val as u16, mask as u16);
                self.video.write_crtc(word + 1, (val >> 16) as u16, (mask >> 16) as u16);
            }
            0x480 => self.video.tile_dma(&self.ram[..]),
            0x484 => self.video.palette_dma(&self.ram[..]),
            0x490 => self.video.set_dma_length(val, mask),
            0x494 => self.video.set_dma_address(val, mask),
            0x498 | 0x600 => {}
            // The sprite chips' registers: a write to the upper word of one starts the DMA; the
            // others take the cipher's keys.
            0x50c if self.chip == SpriteChip::Sei252 && mask >> 16 != 0 => {
                self.video.sprite_dma(&self.ram[..]);
            }
            0x560 if self.chip != SpriteChip::Sei252 && mask >> 16 != 0 => {
                self.video.sprite_dma(&self.ram[..]);
            }
            0x524 | 0x528 | 0x530 | 0x534 | 0x53c | 0x54c => {}
            0x680 if low => self.sound.board.to_sound.push(val as u8),
            0x688 if low => {
                if let Some(slot) = self.sound.board.program.get_mut(self.sent as usize) {
                    *slot = val as u8;
                    self.sent += 1;
                }
            }
            0x68c => {
                if low {
                    self.sent = 0;
                    self.sound.hold(val & 1 == 0);
                }
                if mask & 0xff_0000 != 0 {
                    self.video.set_tile_banks((val >> 16) as u8);
                }
            }
            0x6d0 if low => self.rtc.reset_line(),
            0x6d4 if low => self.rtc.write(val as u8),
            0x6d8 if low => self.rtc.clock(),
            0x0..=0x3_ffff => {
                let slot: &mut [u8; 4] =
                    self.ram[addr as usize..].first_chunk_mut().expect("inside the RAM");
                *slot = (u32::from_le_bytes(*slot) & !mask | val & mask).to_le_bytes();
            }
            _ => {}
        }
    }
}

/// A read of plain RAM or ROM, or of something else.
macro_rules! read_fast {
    ($self:ident, $addr:ident, $ty:ty, $bytes:literal) => {{
        if $addr.wrapping_sub(0x800) < Self::PLAIN + 1 - $bytes {
            <$ty>::from_le_bytes(*$self.ram[$addr as usize..].first_chunk().expect("in RAM"))
        } else if $addr >> 21 == 1 && $addr as usize & (ROM - 1) < ROM + 1 - $bytes {
            let at = $addr as usize & (ROM - 1);
            <$ty>::from_le_bytes(*$self.rom[at..].first_chunk().expect("in ROM"))
        } else {
            $self.read_other($addr, $bytes) as $ty
        }
    }};
}

macro_rules! write_fast {
    ($self:ident, $addr:ident, $val:ident, $bytes:literal) => {
        if $addr.wrapping_sub(0x800) < Self::PLAIN + 1 - $bytes {
            *$self.ram[$addr as usize..].first_chunk_mut().expect("in RAM") = $val.to_le_bytes();
        } else {
            $self.write_other($addr, u32::from($val), $bytes);
        }
    };
}

impl Bus for Main {
    #[inline(always)]
    fn read_u8(&mut self, addr: u32, _at: u64) -> u8 {
        read_fast!(self, addr, u8, 1)
    }

    #[inline(always)]
    fn read_u16(&mut self, addr: u32, _at: u64) -> u16 {
        read_fast!(self, addr, u16, 2)
    }

    #[inline(always)]
    fn read_u32(&mut self, addr: u32, _at: u64) -> u32 {
        read_fast!(self, addr, u32, 4)
    }

    #[inline(always)]
    fn write_u8(&mut self, addr: u32, val: u8, _at: u64) {
        write_fast!(self, addr, val, 1);
    }

    #[inline(always)]
    fn write_u16(&mut self, addr: u32, val: u16, _at: u64) {
        write_fast!(self, addr, val, 2);
    }

    #[inline(always)]
    fn write_u32(&mut self, addr: u32, val: u32, _at: u64) {
        write_fast!(self, addr, val, 4);
    }

    #[inline(always)]
    fn code_is_constant(&self, addr: u32) -> bool {
        addr >> 21 == 1 || addr >> 21 == 0x7ff
    }

    fn acknowledge_irq(&mut self, _at: u64) -> Acknowledge {
        Acknowledge { vector: 0x20, still_asserted: false }
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        addr < 0x400 || addr.wrapping_sub(0x800) < Self::PLAIN || self.code_is_constant(addr)
    }

    #[inline(always)]
    fn write_is_plain(&self, addr: u32) -> bool {
        addr < 0x400 || addr.wrapping_sub(0x800) < Self::PLAIN
    }
}

/// A Seibu SPI board with its game.
pub struct SpiDriver {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    cpu_hz: u64,
    z80_hz: u64,
    main: Main,
    graphics: Graphics,
    picture: Framebuffer,
    mixer: AudioMixer,
    samples: Vec<i16>,
    config: DriverConfig,
}

/// Makes the board that `set` runs on.
///
/// # Errors
/// When the set has no program.
pub fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let program =
        set.region("maincpu").ok_or_else(|| format!("'{}' has no program", set.desc.shortname))?;
    let chip = SpriteChip::of(set.region("sprites").map_or(0, <[u8]>::len));
    let graphics = Graphics::new(set, chip);
    let cpu_hz = 25_000_000;
    let z80_hz = VIDEO_HZ / 4;
    let flash = SampleMemory::Flash(Flash::new(updated_flash(set, program)));
    let main = Main {
        ram: boxed(Vec::new()),
        rom: boxed(program.to_vec()),
        video: Video::new(graphics.tiles.len()),
        chip,
        samples: SampleRom::new(set),
        rtc: Ds2404::default(),
        sound: Sound::new(Vec::new(), flash, true, z80_hz, 16_934_400),
        sent: 0,
        inputs: !0x8000,
        system: u32::MAX,
    };
    let mut driver = SpiDriver {
        desc: set.desc,
        cpu: Cpu::new(),
        cpu_hz,
        z80_hz,
        mixer: AudioMixer::new(main.sound.sample_rate()),
        main,
        graphics,
        picture: Framebuffer::new(WIDTH as u32, HEIGHT as u32),
        samples: Vec::with_capacity(2048),
        config: *config,
    };
    driver.apply_config(config);
    Ok(Box::new(driver))
}

impl SpiDriver {
    /// Puts the switches on the ports.
    fn read_inputs(&mut self, input: &FrameInput) {
        const STICK: [u16; 4] = [ArcadePad::UP, ArcadePad::DOWN, ArcadePad::LEFT, ArcadePad::RIGHT];
        const BUTTONS: [u16; 3] = [ArcadePad::BTN1, ArcadePad::BTN2, ArcadePad::BTN3];
        let mut inputs = 0u32;
        let (mut system, mut coins) = (0u32, 0u8);
        for (p, pad) in input.pads.iter().take(2).enumerate() {
            let pads = STICK.iter().chain(&BUTTONS[..usize::from(self.desc.buttons).min(3)]);
            for (bit, &button) in pads.enumerate() {
                inputs |= u32::from(pad.has(button)) << (bit + 8 * p);
            }
            system |= u32::from(pad.has(ArcadePad::START)) << p;
            system |= u32::from(pad.has(ArcadePad::SERVICE)) << 3;
            system |= u32::from(pad.has(ArcadePad::TEST)) << 2;
            coins |= u8::from(pad.has(ArcadePad::COIN)) << p;
        }
        system |= u32::from(input.service_active) << 2;
        // Bit 15 is the flip screen switch, which is closed in the normal position.
        self.main.inputs = !(inputs | 0x8000);
        self.main.system = !system;
        self.main.sound.board.coins = !coins;
    }
}

impl ArcadeDriver for SpiDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "386DX ({} MHz) + Z80 ({:.2} MHz) + YMF271 + {}",
            self.cpu_hz / 1_000_000,
            self.z80_hz as f64 / 1e6,
            match self.main.chip {
                SpriteChip::Sei252 => "SEI252",
                SpriteChip::Rise10 => "RISE10",
                SpriteChip::Rise11 => "RISE11",
            }
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.read_inputs(input);
        let (start, end) =
            frame::bounds_rate(self.cpu.cycles(), self.cpu_hz, VIDEO_HZ, LINE * LINES);
        if start >= 0 {
            self.cpu.set_irq(true);
        }
        self.samples.clear();
        let first = frame::index_rate(end, self.cpu_hz, VIDEO_HZ, LINE * LINES) - 1;
        for line in 1..=LINES {
            let n = first * LINES + line;
            let until = frame::line_end(n, self.cpu_hz, VIDEO_HZ, LINE);
            let before = self.cpu.cycles();
            self.cpu.run(&mut self.main, until);
            self.main.rtc.advance(self.cpu.cycles() - before, self.cpu_hz);
            let until = frame::line_end(n, self.z80_hz, VIDEO_HZ, LINE);
            self.main.sound.run(until);
        }
        self.main.sound.drain(&mut self.samples);
        if render_video {
            self.main.video.render(&self.graphics, &mut self.picture);
        }
        self.mixer.begin_frame(self.samples.len() / 2);
        if render_audio {
            self.mixer.mix_stereo(&self.samples, 256);
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.cpu.set_irq(false);
        self.main.sound.reset();
        self.main.sent = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: WIDTH as u32, height: HEIGHT as u32, rgba: self.picture.rgba() }
    }

    fn audio_sample_rate(&self) -> u32 {
        self.mixer.sample_rate()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.cpu.set_idle_skip(config.cpu != CpuMode::Plain);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SSPI", STATE_VERSION, |io, _| {
            self.cpu.state(io);
            self.main.ram.state(io);
            self.main.video.state(io);
            self.main.rtc.state(io);
            self.main.sound.state(io);
            self.main.sent.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.main.rtc.ram())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.main.rtc.load(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        standard_hints(self.desc.buttons)
    }
}
