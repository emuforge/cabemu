//! Aztarac by Centuri: a 68000 that writes a list of shapes for a colour vector generator, and a Z80
//! with four AY-3-8910s for the sound.
//!
//! Ported from MAME 0.289's `src/mame/alliedleisure/aztarac.cpp` (`BSD-3-Clause`, Mathis
//! Rosenhauer).

use cab_board::beam::{self, BeamScreen, Stroke, Window};
use cab_board::m68k::{self, Irqs};
use cab_board::{
    ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame, trace,
};
use cab_rom::{LoadedRomSet, RomRegionDesc, RomSetDesc};
use cab_sched::AudioMixer;
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::pad::{Dial, DialFeel, bit, held};
use super::psg::Psg;
use super::sets::{even, region, rom, unread, wide};

/// The driver id of the board.
pub const DRIVER_ID: &str = "aztarac";

const RATE: u32 = 48_000;
/// The crystal of 16 MHz divided by 2.
const CLOCK: u64 = 8_000_000;
/// Cycles of a picture, 40 a second.
const FRAME: u64 = CLOCK / 40;
/// Cycles of the first processor in one of the second.
const SLOWER: u64 = 4;
/// Cycles of the second between its own interrupts, 100 a second.
const TICK: u64 = CLOCK / SLOWER / 100;

static REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0xC000,
        &[
            even("6.l8", 0x1000, 0x25F8_DA18, 0x0),
            even("0.n8", 0x1000, 0x04E2_0626, 0x1),
            even("7.l7", 0x1000, 0x230E_244C, 0x2000),
            even("1.n7", 0x1000, 0x37B1_2697, 0x2001),
            even("8.l6", 0x1000, 0x1293_FB9D, 0x4000),
            even("2.n6", 0x1000, 0x712C_206A, 0x4001),
            even("9.l5", 0x1000, 0x743A_6501, 0x6000),
            even("3.n5", 0x1000, 0xA65C_BF99, 0x6001),
            even("a.l4", 0x1000, 0x9CF1_B0A1, 0x8000),
            even("4.n4", 0x1000, 0x5F00_80D5, 0x8001),
            even("b.l3", 0x1000, 0x8CC7_F7FA, 0xA000),
            even("5.n3", 0x1000, 0x4045_2376, 0xA001),
        ],
    ),
    region(
        "audiocpu",
        0x2000,
        &[rom("c.j4", 0x1000, 0xE897_DFCD, 0x0), rom("d.j3", 0x1000, 0x4016_DE77, 0x1000)],
    ),
    region(
        "proms",
        0x3000,
        &[
            unread("l5.l5", 0x20, 0x317F_B438, 0x0),
            unread("k8.k8", 0x1000, 0x596A_D8D9, 0x1000),
            unread("k9.k9", 0x1000, 0xB854_4823, 0x2000),
        ],
    ),
];

/// `aztarac`.
pub static AZTARAC: RomSetDesc = RomSetDesc {
    shortname: "aztarac",
    parent: None,
    bios: None,
    description: "Aztarac",
    year: "1983",
    manufacturer: "Centuri",
    driver_id: DRIVER_ID,
    screen: wide(40.0),
    players: 2,
    buttons: 4,
    uses_pointer: true,
    uses_analog: true,
    regions: REGIONS,
};

/// The second processor and its four sound chips.
struct Sound {
    rom: Vec<u8>,
    ram: Box<[u8; 0x800]>,
    latch: u8,
    /// Bit 0: the last command was read. Bit 4: its own interrupt is on. Bit 5: a command's is.
    status: u8,
    irq: bool,
    /// When its next interrupt is.
    tick_at: u64,
    psgs: [Psg; 4],
}

impl Sound {
    /// Its own interrupts up to the cycle `at`.
    #[inline(always)]
    fn tick(&mut self, at: u64) {
        while at >= self.tick_at {
            self.tick_at += TICK;
            self.status ^= 0x10;
            self.irq |= self.status & 0x10 != 0;
        }
    }
}

impl forge_z80::Bus for Sound {
    #[inline(always)]
    fn read(&mut self, a: u16, at: u64) -> u8 {
        match a {
            0..=0x1FFF => self.rom[usize::from(a)],
            0x8000..=0x87FF => self.ram[usize::from(a & 0x7FF)],
            0x8800 => {
                self.status = self.status & !0x20 | 1;
                self.latch
            }
            0x8C00..=0x8C07 => self.psgs[usize::from(a >> 1 & 3)].read(),
            0x9000 => {
                self.tick(at);
                self.status & !1
            }
            _ => 0,
        }
    }

    fn write(&mut self, a: u16, value: u8, at: u64) {
        match a {
            0x8000..=0x87FF => self.ram[usize::from(a & 0x7FF)] = value,
            0x8C00..=0x8C07 => {
                let psg = &mut self.psgs[usize::from(a >> 1 & 3)];
                if a & 1 != 0 { psg.select(value) } else { psg.write(value, at) }
            }
            0x9000 => {
                self.tick(at);
                self.status &= !0x10;
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    #[inline(always)]
    fn int(&mut self, at: u64) -> bool {
        self.tick(at);
        self.irq
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.irq { at } else { self.tick_at }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq = false;
        0xFF
    }
}

/// What the first processor is connected to.
struct Hw {
    rom: Vec<u8>,
    ram: Box<[u8; 0x2000]>,
    vram: Box<[u16; 0x1800]>,
    irqs: Irqs,
    /// An X2212: 256 nibbles of RAM, and the copy that it keeps without power.
    nibbles: Box<[u8; 0x100]>,
    kept: Box<[u8; 0x100]>,
    stick: [i8; 2],
    buttons: u8,
    dial: u8,
    strokes: Vec<Stroke>,
    sound_cpu: forge_z80::Cpu,
    sound: Sound,
}

impl Hw {
    fn sound_to(&mut self, at: u64) {
        trace::run_z80_as("audiocpu", &mut self.sound_cpu, &mut self.sound, at / SLOWER);
    }

    /// A row of the generator's RAM: how an item is drawn, and its place.
    fn item(&self, at: usize) -> (u16, i32, i32) {
        let word = |from: usize| self.vram.get(at + from).copied().unwrap_or(0);
        let place = |v: u16| i32::from((v << 6) as i16) >> 6;
        (word(0), place(word(0x800)), place(word(0x1000)))
    }

    /// The generator draws the list.
    fn draw(&mut self) {
        let mut strokes = std::mem::take(&mut self.strokes);
        strokes.clear();
        for object in 0..0x800 {
            let (how, x0, y0) = self.item(object);
            if how & 0x4000 != 0 {
                break;
            }
            if how & 0x2000 != 0 {
                continue;
            }
            let shape = usize::from(how >> 1 & 0x7FF);
            let (whole, _, count) = self.item(shape);
            let mut at = (x0, y0);
            // A shape has one colour, or one for each line.
            let one = whole & 0xFF00 != 0;
            for i in 1..=(count & 0x3FF) as usize + 1 {
                let (own, x, y) = self.item(shape + i);
                let to = (x + x0, y + y0);
                let paint = if one && own & 0xFF00 != 0 { whole } else { own };
                let level = (paint >> 8) as u8;
                if level != 0 {
                    let place = |(x, y): (i32, i32)| ((511 + x) << 16, (383 - y) << 16);
                    let part = |at: u16| (paint >> at & 3) as u8 * 0x55;
                    strokes.push(Stroke {
                        from: place(at),
                        to: place(to),
                        rgb: [part(4), part(2), part(0)],
                        level,
                        dwell: 0,
                    });
                }
                at = to;
            }
        }
        self.strokes = strokes;
    }

    fn read(&mut self, a: u32, at: u64) -> u16 {
        match a & 0xFF_FFFE {
            a @ 0..=0xBFFF => {
                let a = a as usize;
                u16::from_be_bytes([self.rom[a], self.rom[a + 1]])
            }
            a @ 0x2_2000..=0x2_21FF => u16::from(self.nibbles[(a as usize & 0x1FF) >> 1]),
            0x2_7000 => u16::from_be_bytes(self.stick.map(|v| v as u8)),
            0x2_7004 => u16::from(self.buttons),
            0x2_7008 => {
                self.sound_to(at);
                u16::from(self.sound.status & 1)
            }
            0x2_700C => u16::from(self.dial),
            a @ 0xFF_8000..=0xFF_AFFF => self.vram[(a as usize - 0xFF_8000) >> 1],
            a @ 0xFF_E000.. => {
                let a = a as usize & 0x1FFF;
                u16::from_be_bytes([self.ram[a], self.ram[a + 1]])
            }
            _ => 0,
        }
    }

    /// Writes the bytes of a word that `mask` has.
    fn write(&mut self, a: u32, value: u16, mask: u16, at: u64) {
        match a & 0xFF_FFFE {
            0x2_1000 => *self.kept = *self.nibbles,
            a @ 0x2_2000..=0x2_21FF if mask & 0xFF != 0 => {
                self.nibbles[(a as usize & 0x1FF) >> 1] = value as u8 & 15;
            }
            0x2_7008 if mask & 0xFF != 0 => {
                self.sound_to(at);
                let s = &mut self.sound;
                s.latch = value as u8;
                s.status ^= 0x21;
                s.irq |= s.status & 0x20 != 0;
            }
            a @ 0xFF_8000..=0xFF_AFFF => {
                let word = &mut self.vram[(a as usize - 0xFF_8000) >> 1];
                *word = *word & !mask | value & mask;
            }
            0xFF_B000 if mask & 0xFF != 0 => {
                // The level of all light, which the game has at its greatest.
                self.irqs.clear(4);
                if value as u8 != 0 {
                    self.draw();
                }
            }
            a @ 0xFF_E000.. => {
                let a = a as usize & 0x1FFF;
                for (i, byte) in value.to_be_bytes().into_iter().enumerate() {
                    if mask.to_be_bytes()[i] != 0 {
                        self.ram[a + i] = byte;
                    }
                }
            }
            _ => {}
        }
    }
}

impl forge_m68000::Bus for Hw {
    #[inline(always)]
    fn read_byte(&mut self, a: u32, at: u64) -> u8 {
        let w = self.read(a, at);
        if a & 1 == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    #[inline(always)]
    fn read_word(&mut self, a: u32, at: u64) -> u16 {
        self.read(a, at)
    }

    #[inline(always)]
    fn write_byte(&mut self, a: u32, value: u8, at: u64) {
        let mask = if a & 1 == 0 { 0xFF00 } else { 0x00FF };
        self.write(a, u16::from(value) * 0x101, mask, at);
    }

    #[inline(always)]
    fn write_word(&mut self, a: u32, value: u16, at: u64) {
        self.write(a, value, 0xFFFF, at);
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.irqs.ipl(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.irqs.next(at)
    }

    /// Nothing answers an acknowledge but the RAM, which is at the address that the cycle has: the
    /// game keeps its vectors' numbers there.
    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        Some(self.ram[0x1FF1 | usize::from(level) << 1])
    }

    fn write_may_affect_ipl(&self, a: u32) -> bool {
        a & 0xFF_FFFE == 0xFF_B000
    }
}

/// The monitor's brightness: the generator's level is the light.
const TONE: [u8; 256] =
    beam::tone(&[0, 17, 34, 51, 68, 85, 102, 119, 136, 153, 170, 187, 204, 221, 238, 255]);

/// The board.
pub struct Aztarac {
    set: &'static RomSetDesc,
    cpu: Cpu,
    hw: Hw,
    screen: BeamScreen,
    mixer: AudioMixer,
    dial: Dial,
}

impl Aztarac {
    /// Builds the board.
    ///
    /// # Errors
    /// When a ROM region is missing.
    pub fn new(roms: &LoadedRomSet) -> Result<Self, String> {
        let region = |name: &str, size: usize| {
            let mut v = roms.require_region(name)?.to_vec();
            v.resize(size, 0);
            Ok::<_, String>(v)
        };
        let spec = roms.desc.screen;
        let mut board = Self {
            set: roms.desc,
            cpu: Cpu::new(),
            hw: Hw {
                rom: region("maincpu", 0xC000)?,
                ram: Box::new([0; 0x2000]),
                vram: Box::new([0; 0x1800]),
                irqs: Irqs::default(),
                nibbles: Box::new([15; 0x100]),
                kept: Box::new([15; 0x100]),
                stick: [0; 2],
                buttons: 0xFF,
                dial: 0xFF,
                strokes: Vec::new(),
                sound_cpu: cab_board::z80::power_on(),
                sound: Sound {
                    rom: region("audiocpu", 0x2000)?,
                    ram: Box::new([0; 0x800]),
                    latch: 0,
                    status: 0,
                    irq: false,
                    tick_at: TICK - 1,
                    psgs: [(); 4].map(|()| Psg::new((1, 1), 0.15)),
                },
            },
            screen: BeamScreen::new(
                spec.width as usize,
                spec.height as usize,
                Window { x: 0, y: 0, w: 1024, h: 768 },
                &[],
                TONE,
            ),
            mixer: AudioMixer::new(RATE),
            dial: Dial::default(),
        };
        board.reset();
        Ok(board)
    }

    fn set_inputs(&mut self, input: &FrameInput) {
        // Two players take turns: the second player's pad plays too.
        let any = |b: u16| held(input, 0, b) || held(input, 1, b);
        let p = usize::from(
            input.pads[0].0 == 0
                && input.axes[0].iter().all(|a| a.unsigned_abs() < 4_000)
                && (input.pads[1].0 != 0 || input.axes[1].iter().any(|a| a.unsigned_abs() > 4_000)),
        );
        let axis = |stick: i16, less: u16, more: u16| {
            let way = i32::from(held(input, p, more)) - i32::from(held(input, p, less));
            let v = i32::from(stick);
            let push = if v.abs() < 5_000 { 0 } else { (v * 17 / 32_768).clamp(-15, 15) };
            if way == 0 { push as i8 } else { (way * 15) as i8 }
        };
        let hw = &mut self.hw;
        hw.stick = [
            axis(input.axes[p][0], ArcadePad::LEFT, ArcadePad::RIGHT),
            axis(input.axes[p][1], ArcadePad::DOWN, ArcadePad::UP),
        ];
        hw.buttons = !(bit(0x02, any(ArcadePad::BTN1) || input.triggers[p][1] > 40)
            | bit(0x01, any(ArcadePad::BTN2) || input.triggers[p][0] > 40)
            | bit(0x04, input.pads[0].has(ArcadePad::START))
            | bit(0x08, input.pads[1].has(ArcadePad::START))
            | bit(0x10, input.pads.iter().any(|p| p.has(ArcadePad::COIN)))
            | bit(0x80, input.service_active));
        // The turret turns with the right stick, or the buttons on the shoulders.
        let mut turret = FrameInput { pointer: input.pointer, ..FrameInput::default() };
        turret.axes[0][0] = input.axes[p][2];
        for (from, to) in [(ArcadePad::BTN5, ArcadePad::LEFT), (ArcadePad::BTN6, ArcadePad::RIGHT)]
        {
            if any(from) {
                turret.pads[0].0 |= to;
            }
        }
        let feel = DialFeel { full: 10 * 256, least: 64, tap: 2 * 256, mouse: 512 };
        hw.dial = hw.dial.wrapping_sub(self.dial.turn(&turret, 0, feel) as u8);
    }
}

/// Registry constructor for [`Aztarac`].
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    _config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Aztarac::new(roms)?))
}

impl ArcadeDriver for Aztarac {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.set
    }

    fn hardware_summary(&self) -> String {
        "Aztarac: 68000 at 8 MHz, colour vector generator, Z80 at 2 MHz, four AY-3-8910".into()
    }

    fn reset(&mut self) {
        let hw = &mut self.hw;
        hw.ram.fill(0);
        hw.vram.fill(0);
        hw.irqs = Irqs::default();
        *hw.nibbles = *hw.kept;
        hw.strokes.clear();
        hw.sound_cpu = cab_board::z80::power_on();
        let s = &mut hw.sound;
        s.ram.fill(0);
        (s.latch, s.status, s.irq, s.tick_at) = (0, 0, false, TICK - 1);
        s.psgs.iter_mut().for_each(Psg::reset);
        self.cpu = Cpu::new();
        m68k::reset(&mut self.cpu, hw);
        self.mixer.reset();
        self.screen.show(&[]);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.set_inputs(input);
        let (start, end) = cab_board::frame::bounds(self.cpu.cycles(), FRAME);
        let hw = &mut self.hw;
        hw.sound.psgs.iter_mut().for_each(Psg::begin_frame);
        if start > 0 {
            hw.irqs.raise_on(&mut self.cpu, 4, start as u64);
        }
        trace::run_m68k(&mut self.cpu, hw, end, |_| true);
        hw.sound_to(end);
        self.mixer.begin_frame((RATE / 40) as usize);
        if render_audio {
            for p in &mut hw.sound.psgs {
                p.mix(end / SLOWER, &mut self.mixer);
            }
            self.mixer.finish_frame(false);
        }
        if render_video {
            self.screen.show(&hw.strokes);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.screen.width(),
            height: self.screen.height(),
            rgba: self.screen.rgba(),
        }
    }

    fn audio_sample_rate(&self) -> u32 {
        RATE
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.ram[..])
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.hw.kept[..])
    }

    fn load_nvram(&mut self, data: &[u8]) {
        for (to, from) in self.hw.kept.iter_mut().zip(data) {
            *to = from & 15;
        }
        *self.hw.nibbles = *self.hw.kept;
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        vec![
            ("Left stick, D-pad", "fly"),
            ("Right stick, L1, R1, mouse", "turn the turret"),
            ("A or R2", "fire"),
            ("B or L2", "the second button"),
        ]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"AZTR", 1, |io, _| {
            let hw = &mut self.hw;
            self.cpu.state(io);
            hw.ram.state(io);
            hw.vram.state(io);
            hw.irqs.held.state(io);
            hw.irqs.at.state(io);
            hw.nibbles.state(io);
            hw.kept.state(io);
            hw.stick.state(io);
            hw.buttons.state(io);
            hw.dial.state(io);
            hw.strokes.state(io);
            hw.sound_cpu.state(io);
            let s = &mut hw.sound;
            s.ram.state(io);
            s.latch.state(io);
            s.status.state(io);
            s.irq.state(io);
            s.tick_at.state(io);
            s.psgs.iter_mut().for_each(|p| p.state(io));
            self.dial.state(io);
            self.mixer.state(io);
            self.screen.state(io);
            if io.loading() {
                self.cpu.invalidate_irq_cache();
            }
        });
    }
}
