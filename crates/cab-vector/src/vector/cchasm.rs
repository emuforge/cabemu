//! Cosmic Chasm by Cinematronics and GCE: a 68000, a colour vector generator that reads its list from the
//! work RAM, and a Z80 with two AY-3-8910s and the square waves of a Z80 CTC.
//!
//! Ported from MAME 0.289's `src/mame/cinematronics/cchasm.cpp` (`BSD-3-Clause`, Mathis Rosenhauer).

use cab_board::beam::{self, BeamScreen, Stroke, Window};
use cab_board::m68k::{self, Irqs};
use cab_board::{
    ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame, trace,
};
use cab_rom::{LoadedRomSet, RomRegionDesc, RomSetDesc};
use cab_sched::AudioMixer;
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::ctc::Ctc;
use super::pad::{Dial, DialFeel, bit, held};
use super::psg::Psg;
use super::ptm::Ptm;
use super::sets::{even, region, rom, tall, unread};

/// The driver id of the board.
pub const DRIVER_ID: &str = "cchasm";

const RATE: u32 = 48_000;
const CLOCK: u64 = 8_000_000;
/// The second processor's clock, and its timers'.
const SOUND_CLOCK: u64 = 3_584_229;
/// The sound chips' clock.
const PSG_CLOCK: u64 = 1_818_182;
/// Cycles of a picture, 40 a second.
const FRAME: u64 = CLOCK / 40;
/// Cycles between two looks at what the second processor asks of the first.
const SLICE: u64 = 200;
/// The timers' clock is the processor's divided by this.
const TIMER: u64 = 10;
/// A wave of the timers is this much of full scale.
const SQUARE: f64 = 0.375;

static REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            even("chasm.u4", 0x1000, 0x1924_4F25, 0x0),
            even("chasm.u12", 0x1000, 0x5D70_2C7D, 0x1),
            even("chasm.u8", 0x1000, 0x56A7_CE8A, 0x2000),
            even("chasm.u16", 0x1000, 0x2E19_2DB0, 0x2001),
            even("chasm.u3", 0x1000, 0x9C71_C600, 0x4000),
            even("chasm.u11", 0x1000, 0xA4EB_59A5, 0x4001),
            even("chasm.u7", 0x1000, 0x8308_DD6E, 0x6000),
            even("chasm.u15", 0x1000, 0x9D3A_BF97, 0x6001),
            even("u2", 0x1000, 0x4E07_6AE7, 0x8000),
            even("u10", 0x1000, 0xCC9E_19CA, 0x8001),
            even("chasm.u6", 0x1000, 0xA965_25D2, 0xA000),
            even("chasm.u14", 0x1000, 0x8E42_6628, 0xA001),
            even("u1", 0x1000, 0x88B7_1027, 0xC000),
            even("chasm.u9", 0x1000, 0xD90C_9773, 0xC001),
            even("chasm.u5", 0x1000, 0xE4A5_8B7D, 0xE000),
            even("chasm.u13", 0x1000, 0x877E_849C, 0xE001),
        ],
    ),
    region("audiocpu", 0x1000, &[rom("2732.bin", 0x1000, 0x715A_DC4A, 0x0)]),
    region(
        "plds",
        0x200,
        &[
            unread("pal12l6.u76", 0x34, 0xA30E_02B7, 0x0),
            unread("pal12l6.u77", 0x34, 0x458B_9CDB, 0x100),
        ],
    ),
];

/// `cchasm`.
pub static CCHASM: RomSetDesc = RomSetDesc {
    shortname: "cchasm",
    parent: None,
    bios: None,
    description: "Cosmic Chasm (set 1)",
    year: "1983",
    manufacturer: "Cinematronics / GCE",
    driver_id: DRIVER_ID,
    screen: tall(40.0),
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: REGIONS,
};

/// Two square waves, as samples.
#[derive(Default)]
struct Squares {
    levels: [bool; 2],
    /// Samples so far, and the sum of the next one up to `part`.
    at: u64,
    part: f64,
    sum: f64,
    rest: f64,
    out: Vec<i16>,
}

impl Squares {
    fn volume(&self) -> f64 {
        self.levels.iter().filter(|l| **l).count() as f64 * SQUARE * 32_767.0
    }

    /// Runs up to the second processor's cycle `cycle`.
    fn run_to(&mut self, cycle: u64) {
        let time = u128::from(cycle) * u128::from(RATE);
        let whole = (time / u128::from(SOUND_CLOCK)) as u64;
        let level = self.volume();
        while self.at < whole {
            let v = self.sum + level * (1.0 - self.part);
            // No loudspeaker gives a wave that stands still.
            self.rest += (v - self.rest) * std::f64::consts::TAU * 5.0 / f64::from(RATE);
            self.out.push((v - self.rest).clamp(-32_768.0, 32_767.0) as i16);
            (self.part, self.sum) = (0.0, 0.0);
            self.at += 1;
        }
        let part = (time % u128::from(SOUND_CLOCK)) as f64 / SOUND_CLOCK as f64;
        if part > self.part {
            self.sum += level * (part - self.part);
            self.part = part;
        }
    }

    fn toggle(&mut self, which: usize, cycle: u64) {
        self.run_to(cycle);
        self.levels[which] = !self.levels[which];
    }
}

/// The second processor, its timers and its sound chips.
struct Sound {
    rom: Vec<u8>,
    ram: [Box<[u8; 0x400]>; 2],
    ctc: Ctc,
    /// What it hears from the first, and what it answers.
    heard: [u8; 2],
    told: [u8; 2],
    /// Bit 7: the second byte heard is new. Bit 6: the second one told is.
    flags: u8,
    /// A coin was dropped, and the switches of the three coin slots.
    coin: bool,
    slots: u8,
    nmi: bool,
    /// It asked for the first processor, at this cycle.
    asks: Option<u64>,
    /// The last opcode byte was `ED`.
    prefixed: bool,
    psgs: [Psg; 2],
    squares: Squares,
}

impl Sound {
    /// Passes the timers' zero counts up to `at`.
    #[inline(always)]
    fn time(&mut self, at: u64) {
        loop {
            let (next, which) = self.ctc.next();
            if next > at {
                break;
            }
            self.ctc.pass(which);
            if let 1 | 2 = which {
                self.squares.toggle(which - 1, next);
            }
        }
    }

    fn trigger(&mut self, which: usize, level: bool, at: u64) {
        self.time(at);
        if self.ctc.trigger(which, level, at) && which == 2 {
            self.squares.toggle(1, at);
        }
    }
}

impl forge_z80::Bus for Sound {
    #[inline(always)]
    fn fetch(&mut self, a: u16, at: u64) -> u8 {
        let op = self.read(a, at);
        // The timers watch for `RETI`.
        if self.prefixed && op == 0x4D {
            self.ctc.ended();
        }
        self.prefixed = op == 0xED;
        op
    }

    #[inline(always)]
    fn read(&mut self, a: u16, at: u64) -> u8 {
        match a {
            0..=0x0FFF => self.rom[usize::from(a)],
            0x4000..=0x43FF => self.ram[0][usize::from(a & 0x3FF)],
            0x5000..=0x53FF => self.ram[1][usize::from(a & 0x3FF)],
            0x6000..=0x6FFF => match a & 0x61 {
                0x00 => self.flags | u8::from(self.coin) << 3 | self.slots,
                0x01 => self.psgs[0].read(),
                0x21 => self.psgs[1].read(),
                0x40 => self.heard[0],
                0x41 => {
                    self.flags &= !0x80;
                    self.trigger(2, false, at);
                    self.heard[1]
                }
                _ => 0,
            },
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u16, value: u8, at: u64) {
        match a {
            0x4000..=0x43FF => self.ram[0][usize::from(a & 0x3FF)] = value,
            0x5000..=0x53FF => self.ram[1][usize::from(a & 0x3FF)] = value,
            0x6000..=0x6FFF => match a & 0x61 {
                0x00 => self.psgs[0].select(value),
                0x01 => self.psgs[0].write(value, at),
                0x20 => self.psgs[1].select(value),
                0x21 => self.psgs[1].write(value, at),
                0x40 => self.told[0] = value,
                0x41 => {
                    self.flags |= 0x40;
                    self.told[1] = value;
                    self.asks.get_or_insert(at);
                }
                0x61 => {
                    self.coin = false;
                    self.trigger(0, false, at);
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port as u8 {
            p @ 0..=3 => {
                self.time(at);
                self.ctc.read(usize::from(p), at)
            }
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        if let p @ 0..=3 = port as u8 {
            self.time(at);
            self.ctc.write(usize::from(p), value, at);
        }
        0
    }

    #[inline(always)]
    fn int(&mut self, at: u64) -> bool {
        // MAME's processors see an event a cycle early.
        self.time(at + u64::from(trace::comparing()));
        self.ctc.interrupts()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.ctc.interrupts() { at } else { self.ctc.next().0.saturating_sub(1) }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.ctc.acknowledge()
    }

    fn nmi(&mut self, _at: u64) -> bool {
        std::mem::take(&mut self.nmi)
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.nmi { at } else { u64::MAX }
    }
}

/// What the first processor is connected to.
struct Hw {
    rom: Vec<u8>,
    ram: Box<[u8; 0x5000]>,
    irqs: Irqs,
    ptm: Ptm,
    switches: u8,
    buttons: u8,
    tests: u8,
    dial: u8,
    strokes: Vec<Stroke>,
    /// When the generator is done with its list.
    drawn: u64,
    sound_cpu: forge_z80::Cpu,
    sound: Sound,
}

fn sound_cycle(at: u64) -> u64 {
    (u128::from(at) * u128::from(SOUND_CLOCK) / u128::from(CLOCK)) as u64
}

impl Hw {
    /// Runs the second processor up to the first one's cycle `at`.
    fn sound_to(&mut self, at: u64) {
        trace::run_z80_as("audiocpu", &mut self.sound_cpu, &mut self.sound, sound_cycle(at));
    }

    /// The levels of the interrupts up to `at`.
    fn time(&mut self, at: u64) {
        self.ptm.run_to(at / TIMER);
        if self.ptm.interrupts() {
            self.irqs.raise(4, at);
        } else {
            self.irqs.clear(4);
        }
        if at >= self.drawn {
            self.irqs.raise(2, self.drawn);
            self.drawn = u64::MAX;
        }
    }

    /// The generator draws the list in the RAM; the clocks of 6 MHz it takes.
    fn draw(&mut self) -> u64 {
        const CENTRE: (i32, i32) = (511 << 16, 383 << 16);
        self.strokes.clear();
        let (mut pc, mut length) = (0usize, 1u64);
        let mut at = CENTRE;
        let (mut scale, mut rgb) = ((0i32, 0i32), [0u8; 3]);
        // A list that jumps in a circle is left after as many words as the RAM has.
        for _ in 0..self.ram.len() / 2 {
            let Some(word) = self.ram.get(pc * 2..pc * 2 + 2) else { break };
            let word = u16::from_be_bytes([word[0], word[1]]);
            let data = i32::from((word << 4) as i16) >> 4;
            pc += 1;
            match word >> 12 {
                1 => pc = usize::from(word & 0xFFF).wrapping_sub(0xB00),
                2 => rgb = [8, 4, 0].map(|s| (!word >> s & 15) as u8 * 0x11),
                3 => scale.1 = data << 5,
                4 => at.1 = CENTRE.1 + (data << 16),
                5 => scale.0 = data << 5,
                6 => at.0 = CENTRE.0 - (data << 16),
                7 => {
                    let to = (
                        at.0.wrapping_sub(data.wrapping_mul(scale.0)),
                        at.1.wrapping_add(data.wrapping_mul(scale.1)),
                    );
                    length += u64::from(data.unsigned_abs());
                    if rgb != [0; 3] {
                        self.strokes.push(Stroke { from: at, to, rgb, level: 0xFF, dwell: 0 });
                    }
                    at = to;
                }
                _ => break,
            }
        }
        length
    }

    fn read(&mut self, a: u32, at: u64) -> u16 {
        match a & 0xFF_FFFE {
            a @ 0..=0xFFFF => {
                let a = a as usize;
                u16::from_be_bytes([self.rom[a], self.rom[a + 1]])
            }
            a @ 0x4_0000..=0x4_000F => {
                let v = u16::from(self.ptm.read((a >> 1 & 7) as u16, at / TIMER));
                self.time(at);
                v
            }
            0x6_0000 => u16::from(self.switches),
            a @ 0xF8_0000..=0xF8_00FF => {
                self.sound_to(at);
                let v = match a >> 1 & 15 {
                    0 => self.sound.told[0],
                    1 => {
                        self.sound.flags &= !0x40;
                        self.sound.told[1]
                    }
                    2 => self.sound.flags | self.tests | 8,
                    5 => self.buttons,
                    8 => self.dial,
                    _ => 0xFF,
                };
                u16::from(v) << 8
            }
            a @ 0xFF_B000.. => {
                let a = a as usize - 0xFF_B000;
                u16::from_be_bytes([self.ram[a], self.ram[a + 1]])
            }
            _ => 0,
        }
    }

    /// Writes the bytes of a word that `mask` has.
    fn write(&mut self, a: u32, value: u16, mask: u16, at: u64) {
        match a & 0xFF_FFFE {
            a @ 0xFF_B000.. => {
                let a = a as usize - 0xFF_B000;
                if mask & 0xFF00 != 0 {
                    self.ram[a] = (value >> 8) as u8;
                }
                if mask & 0xFF != 0 {
                    self.ram[a + 1] = value as u8;
                }
            }
            a @ 0x4_0000..=0x4_000F if mask & 0xFF != 0 => {
                self.ptm.write((a >> 1 & 7) as u16, value as u8, at / TIMER);
                self.time(at);
            }
            0x5_0000 if mask & 0xFF00 != 0 => match value >> 8 {
                0x37 => self.drawn = at + self.draw() * CLOCK / 6_000_000,
                0xF7 => self.irqs.clear(2),
                _ => {}
            },
            a @ 0xF8_0000..=0xF8_00FF if mask & 0xFF00 != 0 => {
                let value = (value >> 8) as u8;
                match a >> 1 & 15 {
                    0 => {
                        self.sound_to(at);
                        self.sound.heard[0] = value;
                    }
                    1 => {
                        self.sound_to(at);
                        self.sound.flags |= 0x80;
                        self.sound.heard[1] = value;
                        self.sound.trigger(2, true, sound_cycle(at));
                        self.sound.nmi = true;
                    }
                    _ => {}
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
        self.time(sample);
        self.irqs.ipl(sample + 1)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        let timers = self.ptm.next().saturating_mul(TIMER);
        self.irqs.next(at).min(timers.min(self.drawn).max(at))
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 1 {
            self.irqs.clear(1);
        }
        None
    }

    fn write_may_affect_ipl(&self, a: u32) -> bool {
        matches!(a >> 16, 4 | 5)
    }
}

/// The colour monitor's brightness: the generator's beam is on or off.
const TONE: [u8; 256] =
    beam::tone(&[0, 17, 34, 51, 68, 85, 102, 119, 136, 153, 170, 187, 204, 221, 238, 255]);

/// The board.
pub struct CosmicChasm {
    set: &'static RomSetDesc,
    cpu: Cpu,
    hw: Hw,
    screen: BeamScreen,
    mixer: AudioMixer,
    dials: [Dial; 2],
    /// Frames that each coin button has been held.
    coined: [u8; 3],
}

impl CosmicChasm {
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
                rom: region("maincpu", 0x1_0000)?,
                ram: Box::new([0; 0x5000]),
                irqs: Irqs::default(),
                ptm: Ptm::new([true, false, false]),
                switches: 0xDF,
                buttons: 0xFF,
                tests: 7,
                dial: 0,
                strokes: Vec::new(),
                drawn: u64::MAX,
                sound_cpu: cab_board::z80::power_on(),
                sound: Sound {
                    rom: region("audiocpu", 0x1000)?,
                    ram: [(); 2].map(|()| Box::new([0; 0x400])),
                    ctc: Ctc::default(),
                    heard: [0; 2],
                    told: [0; 2],
                    flags: 0,
                    coin: false,
                    slots: 7,
                    nmi: false,
                    asks: None,
                    prefixed: false,
                    psgs: [(); 2].map(|()| Psg::new((PSG_CLOCK, SOUND_CLOCK), 0.15)),
                    squares: Squares::default(),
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
            dials: Default::default(),
            coined: [0; 3],
        };
        board.reset();
        Ok(board)
    }

    fn set_inputs(&mut self, input: &FrameInput) {
        // Two players take turns: the second player's pad plays too.
        let any = |b: u16| held(input, 0, b) || held(input, 1, b);
        let coin = [0, 1, 2].map(|p| input.pads[p].has(ArcadePad::COIN));
        let hw = &mut self.hw;
        hw.buttons = !(bit(0x04, any(ArcadePad::BTN1))
            | bit(
                0x08,
                any(ArcadePad::BTN2)
                    || any(ArcadePad::UP)
                    || input.triggers[..2].iter().any(|t| t[1] > 40),
            )
            | bit(0x02, any(ArcadePad::BTN3))
            | bit(0x40, input.pads[0].has(ArcadePad::START))
            | bit(0x80, input.pads[1].has(ArcadePad::START)));
        hw.switches =
            if input.dip_a == 0 { 0xDF } else { input.dip_a } & !bit(0x80, input.service_active);
        // A coin passes its switch in a tenth of a second, however long the button is held: the
        // program does not count one that takes a fifth.
        let long = if trace::comparing() { u8::MAX } else { 4 };
        let passing = |p: usize| coin[p] && self.coined[p] < long;
        hw.sound.slots = !(bit(1, passing(0)) | bit(2, passing(1)) | bit(4, passing(2))) & 7;
        if (0..3).any(|p| coin[p] && self.coined[p] == 0) && !hw.sound.coin {
            let at = hw.sound_cpu.cycles();
            hw.sound.coin = true;
            hw.sound.trigger(0, true, at);
        }
        for (held, coin) in self.coined.iter_mut().zip(coin) {
            *held = if coin { held.saturating_add(1) } else { 0 };
        }
        let feel = DialFeel { full: 6 * 256, least: 48, tap: 256, mouse: 400 };
        let by = self.dials[0].turn(input, 0, feel) + self.dials[1].turn(input, 1, feel);
        hw.dial = hw.dial.wrapping_add(by as u8);
    }
}

/// Registry constructor for [`CosmicChasm`].
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    _config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(CosmicChasm::new(roms)?))
}

impl ArcadeDriver for CosmicChasm {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.set
    }

    fn hardware_summary(&self) -> String {
        "Cosmic Chasm: 68000 at 8 MHz, colour vector generator, Z80 at 3.58 MHz, two AY-3-8910"
            .into()
    }

    fn reset(&mut self) {
        let hw = &mut self.hw;
        hw.ram.fill(0);
        hw.irqs = Irqs::default();
        hw.ptm = Ptm::new([true, false, false]);
        hw.strokes.clear();
        hw.drawn = u64::MAX;
        hw.sound_cpu = cab_board::z80::power_on();
        let s = &mut hw.sound;
        s.ram.iter_mut().for_each(|r| r.fill(0));
        s.ctc = Ctc::default();
        (s.heard, s.told, s.flags, s.coin) = ([0; 2], [0; 2], 0, false);
        (s.nmi, s.asks, s.prefixed) = (false, None, false);
        s.psgs.iter_mut().for_each(Psg::reset);
        s.squares = Squares::default();
        self.cpu = Cpu::new();
        m68k::reset(&mut self.cpu, hw);
        self.mixer.reset();
        self.screen.show(&[]);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.set_inputs(input);
        let (_, end) = cab_board::frame::bounds(self.cpu.cycles(), FRAME);
        let hw = &mut self.hw;
        hw.sound.psgs.iter_mut().for_each(Psg::begin_frame);
        hw.sound.squares.out.clear();
        while self.cpu.cycles() < end {
            let until = ((self.cpu.cycles() / SLICE + 1) * SLICE).min(end);
            trace::run_m68k(&mut self.cpu, hw, until, |_| true);
            hw.sound_to(until);
            if hw.sound.asks.take().is_some() {
                hw.irqs.raise_on(&mut self.cpu, 1, until);
            }
        }
        let at = sound_cycle(end);
        hw.sound.time(at);
        hw.sound.squares.run_to(at);
        self.mixer.begin_frame((RATE / 40) as usize);
        if render_audio {
            for p in &mut hw.sound.psgs {
                p.mix(at, &mut self.mixer);
            }
            self.mixer.mix_resampled_mono(&hw.sound.squares.out, 256);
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

    fn control_hints(&self) -> Vec<ControlHint> {
        vec![
            ("Stick, D-pad, mouse", "turn"),
            ("A", "fire"),
            ("B, R2 or up", "thrust"),
            ("X", "shield"),
        ]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CCHM", 1, |io, _| {
            let hw = &mut self.hw;
            self.cpu.state(io);
            hw.ram.state(io);
            hw.irqs.held.state(io);
            hw.irqs.at.state(io);
            hw.ptm.state(io);
            hw.switches.state(io);
            hw.buttons.state(io);
            hw.tests.state(io);
            hw.dial.state(io);
            hw.strokes.state(io);
            hw.drawn.state(io);
            hw.sound_cpu.state(io);
            let s = &mut hw.sound;
            s.ram.iter_mut().for_each(|r| r.state(io));
            s.ctc.state(io);
            s.heard.state(io);
            s.told.state(io);
            s.flags.state(io);
            s.coin.state(io);
            s.slots.state(io);
            s.nmi.state(io);
            let mut asks = s.asks.unwrap_or(u64::MAX);
            asks.state(io);
            s.asks = (asks != u64::MAX).then_some(asks);
            s.prefixed.state(io);
            s.psgs.iter_mut().for_each(|p| p.state(io));
            s.squares.levels.state(io);
            s.squares.at.state(io);
            s.squares.part.state(io);
            s.squares.sum.state(io);
            s.squares.rest.state(io);
            self.dials.state(io);
            self.coined.state(io);
            self.mixer.state(io);
            self.screen.state(io);
            if io.loading() {
                self.cpu.invalidate_irq_cache();
            }
        });
    }
}
