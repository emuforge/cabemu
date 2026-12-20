//! The boards: the 386's memory map, the frame, inputs and savestates.
//!
//! The map and the registers are those that MAME's `seibu/seibuspi.cpp` (BSD-3-Clause; Ville
//! Linde, hap, Nicola Salmoria) gives.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_eeprom::microwire16::Eeprom93c46;
use forge_i386::{Acknowledge, Bus, Cpu};
use forge_state::{StateIo, Stateful};

use super::flash::Flash;
use super::graphics::{Graphics, SpriteChip};
use super::okis::Okis;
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

/// Which board a set is for, told by the ROMs it has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Model {
    /// SXX2C: the main board with a game cartridge on it.
    Cartridge,
    /// SXX2E, SXX2F and SXX2G: the same on one board, with the Z80's program and the samples in
    /// ROM and one output channel.
    Single,
    /// SYS386I: a faster 386, and two OKI MSM6295 for all sound.
    Sys386i,
}

/// The clocks of a board's processors and sound chip.
struct Clocks {
    cpu: u64,
    z80: u64,
    ymf: u64,
}

impl Model {
    fn of(set: &LoadedRomSet) -> Self {
        if set.region("oki1").is_some() {
            Self::Sys386i
        } else if set.region("audiocpu").is_some() {
            Self::Single
        } else {
            Self::Cartridge
        }
    }

    fn clocks(self, chip: SpriteChip) -> Clocks {
        match (self, chip) {
            (Self::Sys386i, _) => Clocks { cpu: 40_000_000, z80: VIDEO_HZ / 4, ymf: 16_934_400 },
            // SXX2G's crystals.
            (Self::Single, SpriteChip::Rise11) => {
                Clocks { cpu: VIDEO_HZ, z80: 4_915_200, ymf: 16_384_000 }
            }
            _ => Clocks { cpu: 25_000_000, z80: VIDEO_HZ / 4, ymf: 16_934_400 },
        }
    }
}

/// What makes the sound.
#[allow(clippy::large_enum_variant)]
enum Audio {
    /// The Z80 and the YMF271.
    Z80(Sound),
    /// The two MSM6295.
    Okis(Okis),
}

/// What keeps the settings and scores.
enum Keeper {
    /// The clock chip with its battery.
    Clock(Ds2404),
    Eeprom(Eeprom93c46),
}

/// The 386's side of the board.
struct Main {
    ram: Box<[u8; RAM]>,
    rom: Box<[u8; ROM]>,
    video: Video,
    chip: SpriteChip,
    model: Model,
    samples: SampleRom,
    keeper: Keeper,
    audio: Audio,
    /// Bytes of the Z80's program the 386 has sent since it last touched its reset.
    sent: u32,
    /// The 386's cycle count as the line began: the EEPROM's time.
    now: u64,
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
            0x60c => match &self.keeper {
                Keeper::Clock(_) => self.system,
                Keeper::Eeprom(e) => self.system & !0x40 | u32::from(e.output_at(self.now)) << 6,
            },
            0x680 if mask & 0xff != 0 => match &mut self.audio {
                Audio::Z80(s) if self.model == Model::Cartridge => u32::from(s.board.to_main.pop()),
                Audio::Z80(s) => u32::from(std::mem::take(&mut s.board.coin_latch)),
                Audio::Okis(_) => 0,
            },
            0x684 => match &self.audio {
                Audio::Z80(s) => {
                    let (out, back) = (&s.board.to_sound, &s.board.to_main);
                    u32::from(!out.full()) | u32::from(!back.empty()) << 1
                }
                Audio::Okis(_) => 0,
            },
            0x6dc => match &self.keeper {
                Keeper::Clock(c) => u32::from(c.read()),
                Keeper::Eeprom(_) => 0,
            },
            0x0..=0x3_ffff => {
                u32::from_le_bytes(*self.ram[at..].first_chunk().expect("inside the RAM"))
            }
            0x20_0000..=0x3f_ffff | 0xffe0_0000..=0xffff_ffff => {
                let at = at & (ROM - 1);
                u32::from_le_bytes(*self.rom[at..].first_chunk().expect("inside the ROM"))
            }
            0x120_0000 | 0x120_0004 if self.model == Model::Sys386i => match &self.audio {
                Audio::Okis(o) => u32::from(o.status(at >> 2 & 1)),
                Audio::Z80(_) => 0,
            },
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
            0x680 if low => {
                if let Audio::Z80(s) = &mut self.audio {
                    s.board.to_sound.push(val as u8);
                }
            }
            0x688 if low && self.model == Model::Cartridge => {
                if let Audio::Z80(s) = &mut self.audio
                    && let Some(slot) = s.board.program.get_mut(self.sent as usize)
                {
                    *slot = val as u8;
                    self.sent += 1;
                }
            }
            0x68c => self.write_banks(val, mask),
            0x6d0 | 0x6d4 | 0x6d8 if low => {
                if let Keeper::Clock(clock) = &mut self.keeper {
                    match addr {
                        0x6d0 => clock.reset_line(),
                        0x6d4 => clock.write(val as u8),
                        _ => clock.clock(),
                    }
                }
            }
            0x120_0000 | 0x120_0004 if low => {
                if let Audio::Okis(o) = &mut self.audio {
                    o.write(addr as usize >> 2 & 1, val as u8);
                }
            }
            0x0..=0x3_ffff => {
                let slot: &mut [u8; 4] =
                    self.ram[addr as usize..].first_chunk_mut().expect("inside the RAM");
                *slot = (u32::from_le_bytes(*slot) & !mask | val & mask).to_le_bytes();
            }
            _ => {}
        }
    }
}

impl Main {
    /// The doubleword at 68Ch: the Z80's reset on a cartridge board, then a byte of tile banks, in
    /// which the boards with an EEPROM have its lines too, and the MSM6295 bank.
    fn write_banks(&mut self, val: u32, mask: u32) {
        if mask & 0xff != 0
            && self.model == Model::Cartridge
            && let Audio::Z80(s) = &mut self.audio
        {
            self.sent = 0;
            s.hold(val & 1 == 0);
        }
        if mask & 0xff_0000 != 0 {
            let byte = (val >> 16) as u8;
            if self.model == Model::Cartridge || self.chip != SpriteChip::Sei252 {
                self.video.set_tile_banks(byte);
            }
            if let Keeper::Eeprom(e) = &mut self.keeper {
                let on = |bit: u8| byte >> bit & 1 != 0;
                e.wire_at(on(5), on(6), on(7), self.now);
            }
        }
        if mask >> 24 != 0
            && let Audio::Okis(o) = &mut self.audio
        {
            o.set_bank(val >> 26 & 1);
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
    clocks: Clocks,
    main: Main,
    graphics: Graphics,
    picture: Framebuffer,
    mixer: AudioMixer,
    samples: Vec<i16>,
    /// The fraction of an output sample that frames have left over, for a sound chip that does not
    /// run at the output's rate.
    owed: u64,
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
    let model = Model::of(set);
    let clocks = model.clocks(chip);
    let region = |name| set.region(name).unwrap_or(&[]).to_vec();
    let audio = match model {
        Model::Cartridge => {
            let flash = SampleMemory::Flash(Flash::new(updated_flash(set, program)));
            Audio::Z80(Sound::new(Vec::new(), flash, true, clocks.z80, clocks.ymf))
        }
        Model::Single => {
            let rom = SampleMemory::Rom(region("ymf"));
            Audio::Z80(Sound::new(region("audiocpu"), rom, false, clocks.z80, clocks.ymf))
        }
        Model::Sys386i => Audio::Okis(Okis::new([region("oki1"), region("oki2")], clocks.cpu)),
    };
    let keeper = match (model, chip) {
        (Model::Cartridge, _) | (Model::Single, SpriteChip::Sei252) => {
            Keeper::Clock(Ds2404::default())
        }
        _ => {
            // The games wait to see the chip busy after a write.
            let mut e = Eeprom93c46::new();
            e.set_write_time(clocks.cpu / 500);
            e.load(set.region("eeprom").unwrap_or(&[]));
            Keeper::Eeprom(e)
        }
    };
    let main = Main {
        ram: boxed(Vec::new()),
        rom: boxed(program.to_vec()),
        video: Video::new(graphics.tiles.len()),
        chip,
        model,
        samples: SampleRom::new(set),
        keeper,
        audio,
        sent: 0,
        now: 0,
        // Bit 15 is the flip screen switch, which is closed in the normal position.
        inputs: !0x8000,
        system: u32::MAX,
    };
    let mut driver = SpiDriver {
        desc: set.desc,
        cpu: Cpu::new(),
        clocks,
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        main,
        graphics,
        picture: Framebuffer::new(WIDTH as u32, HEIGHT as u32),
        samples: Vec::with_capacity(2048),
        owed: 0,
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
        match &mut self.main.audio {
            Audio::Z80(s) => s.board.coins = !coins,
            // The SYS386I's coins are the 386's own.
            Audio::Okis(_) => self.main.system &= !(u32::from(coins) << 4),
        }
    }
}

impl SpiDriver {
    /// Mixes the frame's sound for the output: as it is made where the chip runs at the output's
    /// rate, else resampled.
    fn mix(&mut self, render: bool) {
        self.samples.clear();
        let native = match &mut self.main.audio {
            Audio::Z80(s) => {
                s.drain(&mut self.samples);
                s.sample_rate() == DEFAULT_SAMPLE_RATE
            }
            Audio::Okis(_) => false,
        };
        let frames = if native {
            self.samples.len() / 2
        } else {
            self.owed += u64::from(DEFAULT_SAMPLE_RATE) * LINE * LINES;
            let n = self.owed / VIDEO_HZ;
            self.owed %= VIDEO_HZ;
            n as usize
        };
        self.mixer.begin_frame(frames);
        if render {
            self.mixer.mix_resampled_stereo(&self.samples, 256);
        }
        if let Audio::Okis(o) = &mut self.main.audio {
            o.mix(&mut self.mixer, render);
        }
        self.mixer.finish_frame(false);
    }
}

impl ArcadeDriver for SpiDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let chip = match self.main.chip {
            SpriteChip::Sei252 => "SEI252",
            SpriteChip::Rise10 => "RISE10",
            SpriteChip::Rise11 => "RISE11",
        };
        let mhz = |hz: u64| hz as f64 / 1e6;
        match self.main.audio {
            Audio::Z80(_) => format!(
                "386DX ({:.0} MHz) + Z80 ({:.2} MHz) + YMF271 + {chip}",
                mhz(self.clocks.cpu),
                mhz(self.clocks.z80)
            ),
            Audio::Okis(_) => {
                format!("386DX ({:.0} MHz) + 2 x MSM6295 + {chip}", mhz(self.clocks.cpu))
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.read_inputs(input);
        let clock = self.clocks.cpu;
        let (start, end) = frame::bounds_rate(self.cpu.cycles(), clock, VIDEO_HZ, LINE * LINES);
        if start >= 0 {
            self.cpu.set_irq(true);
        }
        let first = frame::index_rate(end, clock, VIDEO_HZ, LINE * LINES) - 1;
        for line in 1..=LINES {
            let n = first * LINES + line;
            let before = self.cpu.cycles();
            self.main.now = before;
            self.cpu.run(&mut self.main, frame::line_end(n, clock, VIDEO_HZ, LINE));
            let ran = self.cpu.cycles() - before;
            if let Keeper::Clock(c) = &mut self.main.keeper {
                c.advance(ran, clock);
            }
            match &mut self.main.audio {
                Audio::Z80(s) => s.run(frame::line_end(n, self.clocks.z80, VIDEO_HZ, LINE)),
                Audio::Okis(o) => o.run(ran),
            }
        }
        if render_video {
            self.main.video.render(&self.graphics, &mut self.picture);
        }
        self.mix(render_audio);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.cpu.set_irq(false);
        match &mut self.main.audio {
            Audio::Z80(s) => s.reset(),
            Audio::Okis(o) => o.reset(),
        }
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
        self.cpu.set_idle_skip(config.cpu != CpuMode::Plain);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SSPI", STATE_VERSION, |io, _| {
            self.cpu.state(io);
            self.main.ram.state(io);
            self.main.video.state(io);
            match &mut self.main.keeper {
                Keeper::Clock(c) => c.state(io),
                Keeper::Eeprom(e) => e.state(io),
            }
            match &mut self.main.audio {
                Audio::Z80(s) => s.state(io),
                Audio::Okis(o) => o.state(io),
            }
            self.main.sent.state(io);
            self.owed.state(io);
            self.mixer.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(match &self.main.keeper {
            Keeper::Clock(c) => c.ram(),
            Keeper::Eeprom(e) => e.data(),
        })
    }

    fn load_nvram(&mut self, data: &[u8]) {
        match &mut self.main.keeper {
            Keeper::Clock(c) => c.load(data),
            Keeper::Eeprom(e) => {
                e.load(data);
            }
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        standard_hints(self.desc.buttons)
    }
}
