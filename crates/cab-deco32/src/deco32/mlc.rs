//! Data East's "MLC" boards: Avengers in Galactic Storm, Skull Fang, Hoops '96 and Stadium Hero '96.
//! An ARM behind Data East's 156, or an SH-2, a sprite chip that draws everything in blocks of
//! zoomed tiles, and a YMZ280B.
//!
//! The picture is made line by line from the registers as each line starts, as games move them at
//! raster interrupts. The ARM runs at 14 MHz, as in MAME, where the board's is 7: MAME
//! doubles it against slowdowns that its authors do not expect on the board.
//!
//! From MAME 0.289's `deco_mlc.cpp`, `deco_mlc_v.cpp`, `deco156.cpp` and `deco146.cpp` (BSD-3-Clause,
//! Bryan McPhail).

use cab_board::{ArcadeDriver, CpuMode, DriverConfig, FrameInput, VideoFrame};
use cab_dataeast::dataeast::shared::{DecoProtChip, DecodedGfx};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_arm26::{Arm26, Bus as ArmBus};
use forge_eeprom::microwire16::Eeprom93c46;
use forge_sh2::{Bus as Sh2Bus, Plain, Sh2};
use forge_state::{StateIo, Stateful};

use super::arm::{self, Divider, Ram, merge, merge16};
use super::beam::{Beam, Blank};
use super::deco156::{descramble_sound, from_555, to_555};
use super::fghthist::decrypt_156;
use super::inputs;
use super::mlc_video::{self, Sprites};
use super::sound::Pcm;
use super::video::{HEIGHT, Picture, TOP, decode, steps};

/// Driver ID of the ARM boards.
pub const ARM_ID: &str = "deco32_mlc";
/// Driver ID of the SH-2 board.
pub const SH2_ID: &str = "deco32_mlc_sh2";

/// The crystal, which clocks the sound by a third.
const CRYSTAL: u64 = 42_000_000;
/// The processors' clocks.
const ARM_CLOCK: u64 = 14_000_000;
const SH2_CLOCK: u64 = 21_000_000;
/// Lines a frame, and the raster line where vertical blank starts.
const LINES: u32 = 256;
const VBLANK: u32 = 248;

/// The main processor.
enum Processor {
    Arm(Box<Arm26>),
    Sh2(Box<Sh2>),
}

impl Processor {
    fn cycles(&self) -> u64 {
        match self {
            Self::Arm(cpu) => cpu.cycles(),
            Self::Sh2(cpu) => cpu.cycles(),
        }
    }
}

/// Everything on the processor's bus.
struct Hw {
    /// Words as the processor sees them; memory keeps the processor's byte order within them.
    rom: Box<[u32; 0x4_0000]>,
    ram: Ram<0x2_0000>,
    /// The SH-2's byte order.
    big: bool,
    /// Registers at 200000: interrupts, raster effects and shadows.
    regs: [u32; 32],
    clip: [u32; 32],
    sprites: Box<[u16; 0xC00]>,
    /// The copy made as vertical blank starts, which the chip draws.
    shown: Box<[u16; 0xC00]>,
    /// Blocks and tile lists.
    blocks: Box<[u32; 0x8000]>,
    palette: Box<[u32; 0x800]>,
    /// 200070 reads all ones and zeros in turn.
    toggle: u32,
    /// When the raster interrupt asked for is due, and the interrupt line.
    raster_at: Option<u64>,
    irq: bool,
    prot: Option<DecoProtChip>,
    divider: Divider,
    eeprom: Eeprom93c46,
    pcm: Pcm,
    volume: u8,
    joined: bool,
    beam: Beam,
    ports: [u32; 3],
    /// The cycle from which a change has to wait for the lines the beam has started.
    line_due: u64,
    gfx: DecodedGfx,
    planes: u32,
    /// Block and tile list ROM.
    lists: Vec<u8>,
    picture: Picture,
    marks: Vec<u8>,
    render: bool,
    render_audio: bool,
}

impl Hw {
    /// Draws the lines that have started, before something they depend on changes.
    #[inline(always)]
    fn before_change(&mut self, now: u64) {
        if now >= self.line_due {
            self.catch_up_picture(now);
        }
    }

    #[inline(never)]
    fn catch_up_picture(&mut self, now: u64) {
        if !self.render || self.beam.in_vblank(now) {
            self.line_due = if self.render { self.beam.vblank_end() } else { u64::MAX };
            return;
        }
        let (line, _) = self.beam.position(now);
        let lines = self.picture.due(line, 1000);
        self.draw(lines);
        self.line_due = self.beam.line_start((line + 1) % LINES);
        if self.line_due <= now {
            self.line_due = u64::MAX;
        }
    }

    fn draw(&mut self, lines: std::ops::Range<usize>) {
        if lines.is_empty() {
            return;
        }
        mlc_video::draw(
            &Sprites {
                list: &self.shown,
                blocks: &self.blocks,
                lists: &self.lists,
                gfx: &self.gfx,
                planes: self.planes,
                clip: &self.clip,
                regs: &self.regs,
                palette: &self.palette,
                odd: self.beam.odd(),
            },
            lines,
            &mut self.picture,
            &mut self.marks,
        );
    }

    fn run_sound(&mut self, now: u64) {
        let to = self.beam.ticks(now, CRYSTAL);
        self.pcm.run_to(to, self.volume, self.joined, self.render_audio);
    }

    /// A register write; interrupts are asked for and answered here.
    fn reg_w(&mut self, at: usize, data: u32, mask: u32, now: u64) {
        let new = merge(self.regs[at], data, mask);
        if at > 5 && new != self.regs[at] || at == 1 {
            self.before_change(now);
        }
        self.regs[at] = new;
        match at {
            4 => self.irq = false,
            5 => {
                // MAME takes -1 to mean none.
                self.raster_at = (new != u32::MAX).then(|| {
                    let line = self.beam.line_start(new % LINES);
                    if line > now { line } else { line + self.beam.length() }
                });
            }
            _ => {}
        }
    }

    #[inline(never)]
    fn read_io(&mut self, addr: u32, now: u64) -> u32 {
        let at = addr as usize >> 2;
        match addr {
            0x20_0070..=0x20_0073 => {
                self.toggle = !self.toggle;
                self.toggle
            }
            0x20_0074..=0x20_0077 => self.beam.position(now).0,
            0x20_0000..=0x20_0007 | 0x20_007C..=0x20_007F => u32::MAX,
            0x20_0080..=0x20_00FF => self.clip[at & 31],
            0x20_4000..=0x20_6FFF => 0xFFFF_0000 | u32::from(self.sprites[at & 0xFFF]),
            0x28_0000..=0x29_FFFF => self.blocks[at & 0x7FFF],
            0x30_0000..=0x30_7FFF => u32::from(to_555(self.palette[at & 0x7FF])),
            0x40_0000..=0x40_0003 => self.ports[0] | u32::from(self.eeprom.output_at(now)) << 23,
            0x44_0000..=0x44_0003 => self.ports[1],
            0x44_0004..=0x44_0007 => self.ports[2],
            0x44_0008..=0x44_000B | 0x44_001C..=0x44_001F => u32::MAX,
            0x60_0000..=0x60_0007 => {
                self.run_sound(now);
                u32::from(self.pcm.read(at as u8 & 1)) << 24
            }
            0x70_F000..=0x70_FFFF => {
                let Some(prot) = &mut self.prot else { return 0 };
                let word = prot.read_data((at as u16 & 0x3FF) << 1, 0xFFFF, 0xFFFF, 0xFFFF).0;
                u32::from(word) << 16
            }
            _ => 0,
        }
    }

    #[inline(never)]
    fn write_io(&mut self, addr: u32, data: u32, mask: u32, now: u64) {
        let at = addr as usize >> 2;
        match addr {
            0x20_0000..=0x20_007F => self.reg_w(at & 31, data, mask, now),
            0x20_0080..=0x20_00FF => {
                self.before_change(now);
                let cell = &mut self.clip[at & 31];
                *cell = merge(*cell, data, mask);
            }
            0x20_4000..=0x20_6FFF => merge16(&mut self.sprites[at & 0xFFF], data, mask),
            0x28_0000..=0x29_FFFF => {
                self.before_change(now);
                let cell = &mut self.blocks[at & 0x7FFF];
                *cell = merge(*cell, data, mask);
            }
            0x30_0000..=0x30_7FFF => {
                self.before_change(now);
                let cell = &mut self.palette[at & 0x7FF];
                let mut raw = to_555(*cell);
                merge16(&mut raw, data, mask);
                *cell = from_555(raw);
            }
            0x50_0000..=0x50_0003 => {
                if mask & 0xFF00 != 0 {
                    let lines = data >> 8;
                    self.eeprom.wire_at(lines & 4 != 0, lines & 2 != 0, lines & 1 != 0, now);
                } else if mask & 0xFF != 0 {
                    self.run_sound(now);
                    self.volume = !(data as u8);
                }
            }
            0x60_0000..=0x60_0007 if mask >> 24 != 0 => {
                self.run_sound(now);
                self.pcm.write(at as u8 & 1, (data >> 24) as u8);
            }
            0x70_F000..=0x70_FFFF if mask >> 16 != 0 => {
                if let Some(prot) = &mut self.prot {
                    let at = (at as u16 & 0x3FF) << 1;
                    prot.write_data(at, (data >> 16) as u16, (mask >> 16) as u16);
                }
            }
            _ => {}
        }
    }

    /// The word at `addr`, as its value on the bus.
    #[inline(always)]
    fn read(&mut self, addr: u32, now: u64) -> u32 {
        if addr < 0x10_0000 {
            return self.rom[addr as usize >> 2];
        }
        if addr >> 17 == 8 {
            let word = arm::word(&self.ram, addr);
            return if self.big { word.swap_bytes() } else { word };
        }
        self.read_io(addr, now)
    }
}

impl ArmBus for Hw {
    fn coprocessor(&mut self, op: u32, val: u32) -> Option<(u32, u8)> {
        self.divider.run(op, val)
    }

    #[inline(always)]
    fn read32(&mut self, addr: u32, now: u64) -> u32 {
        self.read(addr, now)
    }

    #[inline(always)]
    fn read8(&mut self, addr: u32, now: u64) -> u8 {
        (self.read(addr & !3, now) >> ((addr & 3) * 8)) as u8
    }

    #[inline(always)]
    fn write32(&mut self, addr: u32, val: u32, now: u64) {
        if addr >> 17 == 8 {
            arm::set_word(&mut self.ram, addr, val);
        } else {
            self.write_io(addr, val, u32::MAX, now);
        }
    }

    #[inline(always)]
    fn write8(&mut self, addr: u32, val: u8, now: u64) {
        if addr >> 17 == 8 {
            self.ram[addr as usize & 0x1_FFFF] = val;
        } else {
            let all = u32::from(val) * 0x0101_0101;
            self.write_io(addr & !3, all, 0xFF << ((addr & 3) * 8), now);
        }
    }

    #[inline(always)]
    fn fetch(&mut self, addr: u32) -> u32 {
        if addr < 0x10_0000 { self.rom[addr as usize >> 2] } else { self.read(addr, 0) }
    }

    #[inline(always)]
    fn irq(&self) -> bool {
        self.irq
    }

    /// A raster interrupt holds the line only until it is answered.
    #[inline(always)]
    fn irq_taken(&mut self) {
        self.irq = false;
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        addr < 0x12_0000
    }
}

impl Sh2Bus for Hw {
    #[inline(always)]
    fn read_u8(&mut self, addr: u32, at: u64) -> u8 {
        (self.read(addr & 0xFF_FFFC, at) >> ((!addr & 3) * 8)) as u8
    }

    #[inline(always)]
    fn read_u16(&mut self, addr: u32, at: u64) -> u16 {
        (self.read(addr & 0xFF_FFFC, at) >> ((!addr & 2) * 8)) as u16
    }

    #[inline(always)]
    fn read_u32(&mut self, addr: u32, at: u64) -> u32 {
        self.read(addr & 0xFF_FFFC, at)
    }

    #[inline(always)]
    fn write_u8(&mut self, addr: u32, val: u8, at: u64) {
        let addr = addr & 0xFF_FFFF;
        if addr >> 17 == 8 {
            self.ram[addr as usize & 0x1_FFFF] = val;
        } else {
            let all = u32::from(val) * 0x0101_0101;
            self.write_io(addr & !3, all, 0xFF << ((!addr & 3) * 8), at);
        }
    }

    #[inline(always)]
    fn write_u16(&mut self, addr: u32, val: u16, at: u64) {
        let addr = addr & 0xFF_FFFE;
        if addr >> 17 == 8 {
            let [hi, lo] = val.to_be_bytes();
            self.ram[addr as usize & 0x1_FFFF] = hi;
            self.ram[addr as usize & 0x1_FFFF | 1] = lo;
        } else {
            let all = u32::from(val) * 0x1_0001;
            self.write_io(addr & !3, all, 0xFFFF << ((!addr & 2) * 8), at);
        }
    }

    #[inline(always)]
    fn write_u32(&mut self, addr: u32, val: u32, at: u64) {
        let addr = addr & 0xFF_FFFC;
        if addr >> 17 == 8 {
            arm::set_word(&mut self.ram, addr, val.swap_bytes());
        } else {
            self.write_io(addr, val, u32::MAX, at);
        }
    }

    #[inline(always)]
    fn fetch_u16(&mut self, addr: u32, at: u64) -> u16 {
        let addr = addr & 0xFF_FFFF;
        if addr < 0x10_0000 {
            (self.rom[addr as usize >> 2] >> ((!addr & 2) * 8)) as u16
        } else {
            self.read_u16(addr, at)
        }
    }

    #[inline(always)]
    fn irq_level(&self) -> u8 {
        self.irq.into()
    }

    fn ack_irq(&mut self, _level: u8, _vector: u8, _at: u64) {
        self.irq = false;
    }

    #[inline(always)]
    fn plain(&self, addr: u32) -> Plain {
        match (addr & 0xFF_FFFF) >> 17 {
            0..=7 => Plain::Read,
            8 => Plain::ReadWrite,
            _ => Plain::No,
        }
    }
}

/// The board.
pub struct Mlc {
    desc: &'static RomSetDesc,
    cpu: Processor,
    hw: Hw,
    mixer: AudioMixer,
    config: DriverConfig,
}

/// The sprite tiles of `planes` planes: 16 lines of 32 bits, the columns from the right, and a pair
/// of planes in each part of `rom` (5 planes have half a pair in the last).
fn decode_tiles(rom: &[u8], planes: usize) -> DecodedGfx {
    let parts = planes.div_ceil(2);
    let part = rom.len() * 8 / parts;
    let mut at: Vec<usize> = (0..parts).rev().flat_map(|p| [p * part + 16, p * part]).collect();
    if planes % 2 == 1 {
        at.remove(0);
    }
    let mut xs = steps::<16>(0, 1);
    xs.reverse();
    decode(rom, part / 512, &at, &xs, &steps::<16>(0, 32), 512)
}

impl Mlc {
    /// Puts the board together from `set`'s ROMs.
    ///
    /// # Errors
    /// When a region is missing.
    pub fn new(set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let big = set.desc.driver_id == SH2_ID;
        let mut rom = arm::program::<0x4_0000>(set.require_region("maincpu")?);
        if big {
            rom.iter_mut().for_each(|w| *w = w.swap_bytes());
        } else {
            let plain = decrypt_156(&rom[..]);
            rom.copy_from_slice(&plain);
        }
        let (planes, joined, prot) = match set.desc.canonical_parent() {
            "avengrgs" => (4, false, None),
            "hoops96" => (5, true, None),
            "stadhr96" => {
                let mut prot = DecoProtChip::new_deco146();
                prot.set_use_magic_read_address_xor(true);
                (6, false, Some(prot))
            }
            _ => (6, false, None),
        };
        let clock = if big { SH2_CLOCK } else { ARM_CLOCK };
        let mut eeprom = arm::eeprom(clock);
        if let Some(kept) = set.region("eeprom") {
            eeprom.load(kept);
        }
        let mut board = Self {
            desc: set.desc,
            cpu: if big {
                Processor::Sh2(Box::new(Sh2::new()))
            } else {
                Processor::Arm(Box::new(arm::cpu()))
            },
            hw: Hw {
                rom,
                ram: arm::ram(),
                big,
                regs: [0; 32],
                clip: [0; 32],
                sprites: Box::new([0; 0xC00]),
                shown: Box::new([0; 0xC00]),
                blocks: vec![0; 0x8000].into_boxed_slice().try_into().expect("32 Ki words"),
                palette: Box::new([0; 0x800]),
                toggle: u32::MAX,
                raster_at: None,
                irq: false,
                prot,
                divider: Divider::default(),
                eeprom,
                pcm: Pcm::new(descramble_sound(set.require_region("ymz")?), 3),
                volume: 255,
                joined,
                beam: Beam::new(clock, (58, 1), LINES, VBLANK, Blank::Lines(16)),
                ports: [u32::MAX; 3],
                line_due: 0,
                gfx: decode_tiles(set.require_region("gfx1")?, planes),
                planes: planes as u32,
                lists: set.require_region("gfx2")?.to_vec(),
                picture: Picture::default(),
                marks: Vec::new(),
                render: true,
                render_audio: true,
            },
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            config: *config,
        };
        board.apply_config(config);
        board.reset();
        Ok(board)
    }

    fn set_inputs(&mut self, input: &FrameInput) {
        let mut system = inputs::coins(input, 2);
        system = inputs::low(system, 2, inputs::service(input));
        system = inputs::low(system, 3, inputs::test(input));
        for player in 2..4 {
            let coin = input.pads[player].has(cab_board::ArcadePad::COIN);
            system = inputs::low(system, player as u32 + 2, coin);
        }
        for (player, bit) in [(0, 8), (1, 11)] {
            let fourth = input.pads[player].has(cab_board::ArcadePad::BTN4);
            system = inputs::low(system, bit, fourth);
        }
        let sticks = u32::from(inputs::sticks(input, 0, 3, true));
        let late =
            |p: usize| 0xFF00_FFFF | u32::from(inputs::stick(input.pads[p], 3, true) & 0xFF) << 16;
        // Bit 23 is the EEPROM's.
        self.hw.ports = [u32::from(system & 0xFF7F) << 16 | sticks, late(2), late(3)];
    }
}

impl ArcadeDriver for Mlc {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let cpu = if self.hw.big { "SH-2 (21 MHz)" } else { "Data East 156 (ARM, 14 MHz)" };
        format!("{cpu}, YMZ280B, MLC sprite blocks")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.set_inputs(input);
        let hw = &mut self.hw;
        (hw.render, hw.render_audio) = (render_video, render_audio);
        hw.beam.begin();
        hw.shown.copy_from_slice(&*hw.sprites);
        hw.line_due = if render_video { hw.beam.vblank_end() } else { u64::MAX };
        // An interrupt comes as a line starts, and a program may ask for the next line's.
        for i in 1..=LINES {
            let end =
                if i == LINES { hw.beam.end() } else { hw.beam.line_start((VBLANK + i) % LINES) };
            if hw.raster_at.is_some_and(|at| at <= self.cpu.cycles()) {
                (hw.raster_at, hw.irq) = (None, true);
            }
            match &mut self.cpu {
                Processor::Arm(cpu) => arm::run(cpu, hw, end),
                Processor::Sh2(cpu) => cpu.run(hw, end),
            }
        }
        if render_video {
            let rest = hw.picture.rest();
            hw.draw(rest);
        }
        hw.run_sound(hw.beam.end());
        self.mixer.begin_frame(hw.beam.samples(DEFAULT_SAMPLE_RATE));
        hw.pcm.mix(&mut self.mixer, 256);
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        let hw = &mut self.hw;
        hw.ram.fill(0);
        (hw.regs, hw.clip) = ([0; 32], [0; 32]);
        hw.sprites.fill(0);
        hw.shown.fill(0);
        hw.blocks.fill(0);
        hw.palette.fill(0);
        (hw.toggle, hw.raster_at, hw.irq, hw.volume) = (u32::MAX, None, false, 255);
        if let Some(prot) = &mut hw.prot {
            prot.reset();
        }
        hw.eeprom.power_on();
        hw.divider = Divider::default();
        hw.pcm.reset();
        hw.beam.reset();
        match &mut self.cpu {
            Processor::Arm(cpu) => **cpu = arm::cpu(),
            Processor::Sh2(cpu) => {
                **cpu = Sh2::new();
                cpu.reset(hw);
            }
        }
        self.mixer.reset();
        let config = self.config;
        self.apply_config(&config);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.hw.picture.frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.hw.beam.percent = config.cpu_speed_percent.clamp(25, 400);
        let skip = config.cpu != CpuMode::Plain;
        match &mut self.cpu {
            Processor::Arm(cpu) => cpu.set_idle_skip(skip),
            Processor::Sh2(cpu) => cpu.set_idle_skip(skip),
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DMLC", 1, |io, _| {
            match &mut self.cpu {
                Processor::Arm(cpu) => cpu.state(io),
                Processor::Sh2(cpu) => cpu.state(io),
            }
            let hw = &mut self.hw;
            io.bytes(&mut hw.ram[..]);
            hw.regs.state(io);
            hw.clip.state(io);
            u16::states(&mut hw.sprites[..], io);
            u16::states(&mut hw.shown[..], io);
            u32::states(&mut hw.blocks[..], io);
            u32::states(&mut hw.palette[..], io);
            hw.toggle.state(io);
            hw.raster_at.state(io);
            hw.irq.state(io);
            if let Some(prot) = &mut hw.prot {
                prot.state(io);
            }
            hw.divider.state(io);
            hw.eeprom.state(io);
            hw.pcm.state(io);
            hw.volume.state(io);
            hw.beam.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.hw.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.hw.eeprom.load(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.ram[..])
    }
}

/// Creates the board.
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Mlc::new(set, config)?))
}

const _: () = assert!(HEIGHT + TOP as usize == VBLANK as usize);
