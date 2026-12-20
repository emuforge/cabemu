//! Midway's Omega Race: a Z80, Atari's Digital Vector Generator, and a second Z80 with two
//! AY-3-8912s for the sound. Its spinner is an encoder of 64 positions in Gray code.
//!
//! Ported from MAME 0.289's `src/mame/bally/omegrace.cpp` (`BSD-3-Clause`, Bernd Wiebelt); the
//! colour of the sheet is its `omegrace.lay`'s (`CC0-1.0`).

use cab_board::beam::{self, BeamScreen, Sheet, Window};
use cab_board::dvg::Dvg;
use cab_board::{
    ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame, trace,
};
use cab_rom::{LoadedRomSet, RomRegionDesc, RomSetDesc};
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::pad::{Dial, DialFeel, bit, held};
use super::psg::Psg;
use super::sets::{region, rom, wide};

/// The driver id of the board.
pub const DRIVER_ID: &str = "omegrace";

const RATE: u32 = 48_000;
/// The crystal of 12 MHz divided by 4.
const CLOCK: u64 = 3_000_000;
/// Crystal cycles in one of the processor's: the vector generator counts them.
const MASTER: u64 = 4;
/// Cycles of a picture, 40 a second.
const FRAME: u64 = CLOCK / 40;
/// Cycles between two interrupts: the crystal divided by 16, 256 and 12.
const TICK: u64 = 16 * 256 * 12 / MASTER;
/// Cycles that the watchdog waits: the crystal divided by 16 and 65,536.
const WATCHDOG: u64 = 16 * 65_536 / MASTER;

static REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x4000,
        &[
            rom("omega.m7", 0x1000, 0x0424_D46E, 0x0),
            rom("omega.l7", 0x1000, 0xEDCD_7A7D, 0x1000),
            rom("omega.k7", 0x1000, 0x6D10_F197, 0x2000),
            rom("omega.j7", 0x1000, 0x8E8D_4B54, 0x3000),
        ],
    ),
    region(
        "vectorrom",
        0x1000,
        &[rom("omega.e1", 0x800, 0x1D0F_DF3A, 0x0), rom("omega.f1", 0x800, 0xD44C_0814, 0x800)],
    ),
    region("audiocpu", 0x800, &[rom("sound.k5", 0x800, 0x7D42_6017, 0x0)]),
    region("dvg:prom", 0x100, &[rom("dvgprom.bin", 0x100, 0xD481_E958, 0x0)]),
];

/// `omegrace`.
pub static OMEGRACE: RomSetDesc = RomSetDesc {
    shortname: "omegrace",
    parent: None,
    bios: None,
    description: "Omega Race (set 1)",
    year: "1981",
    manufacturer: "Midway",
    driver_id: DRIVER_ID,
    screen: wide(40.0),
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: REGIONS,
};

/// The second processor, at half the first one's clock, and its two sound chips.
struct Sound {
    rom: Vec<u8>,
    ram: Box<[u8; 0x400]>,
    latch: u8,
    /// A command waits, which interrupts.
    waits: bool,
    /// When the next NMI is.
    nmi_at: u64,
    psgs: [Psg; 2],
}

impl Bus for Sound {
    #[inline(always)]
    fn read(&mut self, a: u16, _at: u64) -> u8 {
        match a {
            0..=0x0FFF => self.rom[usize::from(a & 0x7FF)],
            0x1000..=0x13FF => self.ram[usize::from(a & 0x3FF)],
            _ => 0,
        }
    }

    fn write(&mut self, a: u16, value: u8, _at: u64) {
        if let 0x1000..=0x13FF = a {
            self.ram[usize::from(a & 0x3FF)] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if port as u8 == 0 {
            self.waits = false;
            return self.latch;
        }
        0
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        if let p @ 0..=3 = port as u8 {
            let psg = &mut self.psgs[usize::from(p >> 1)];
            if p & 1 == 0 { psg.select(value) } else { psg.write(value, at) }
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.waits
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.waits { at } else { u64::MAX }
    }

    fn nmi(&mut self, at: u64) -> bool {
        let due = at >= self.nmi_at;
        if due {
            self.nmi_at = after(at, TICK / 2);
        }
        due
    }

    fn next_nmi(&mut self, _at: u64) -> u64 {
        self.nmi_at
    }
}

/// What the first processor is connected to.
struct Hw {
    rom: Vec<u8>,
    vrom: Vec<u8>,
    ram: Box<[u8; 0xC00]>,
    nvram: Box<[u8; 0x100]>,
    vram: Box<[u8; 0x1000]>,
    dvg: Dvg,
    /// When it was started last, as the processor's cycle and the generator's time.
    went: (u64, u64),
    /// Coins, buttons and starts, and the switches.
    ports: [u8; 4],
    /// The encoder's position, in 1/256 of its 64 steps.
    angle: i32,
    /// When the next interrupt is, until it is taken.
    irq_at: u64,
    kicked: u64,
    sound_cpu: Cpu,
    sound: Sound,
}

impl Hw {
    /// The generator's time at the processor's cycle `at`. MAME runs all of Atari's generators at
    /// 12.096 MHz; this one hangs on the board's only crystal, and does that only to be compared.
    fn drawn(&self, at: u64) -> u64 {
        let (cycle, time) = self.went;
        time + if trace::comparing() { (at - cycle) * 4_032 / 1_000 } else { (at - cycle) * MASTER }
    }

    #[inline(always)]
    fn draw(&mut self, at: u64) {
        if self.dvg.busy() {
            let now = self.drawn(at);
            let (vram, vrom) = (&self.vram, &self.vrom);
            self.dvg.run(now, |a| {
                let at = usize::from(a & 0xFFF);
                if a & 0x1000 == 0 { vram[at] } else { vrom[at] }
            });
        }
    }

    fn sound_to(&mut self, at: u64) {
        trace::run_z80_as("audiocpu", &mut self.sound_cpu, &mut self.sound, at / 2);
    }
}

/// The first cycle after `at` at which a processor sees the next of events `every` cycles apart: one
/// before it, as [`cab_board::frame`] says.
fn after(at: u64, every: u64) -> u64 {
    ((at + 1) / every + 1) * every - 1
}

/// An encoder's position as its six tracks give it.
fn gray(position: i32) -> u8 {
    let p = (position >> 8 & 63) as u8;
    p ^ p >> 1 ^ 0x3F
}

impl Bus for Hw {
    #[inline(always)]
    fn read(&mut self, a: u16, _at: u64) -> u8 {
        match a {
            0..=0x3FFF => self.rom[usize::from(a)],
            0x4000..=0x4BFF => self.ram[usize::from(a & 0xFFF)],
            0x5C00..=0x5CFF => self.nvram[usize::from(a & 0xFF)],
            0x8000..=0x8FFF => self.vram[usize::from(a & 0xFFF)],
            0x9000..=0x9FFF => self.vrom[usize::from(a & 0xFFF)],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u16, value: u8, at: u64) {
        match a {
            0x4000..=0x4BFF => self.ram[usize::from(a & 0xFFF)] = value,
            0x5C00..=0x5CFF => self.nvram[usize::from(a & 0xFF)] = value,
            0x8000..=0x8FFF => {
                self.draw(at);
                self.vram[usize::from(a & 0xFFF)] = value;
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port as u8 {
            0x08 => {
                self.draw(at);
                self.went = (at, self.drawn(at));
                self.dvg.go(self.went.1);
                0
            }
            0x09 => {
                self.kicked = at;
                0
            }
            0x0B => {
                // MAME's processors see an event a cycle early.
                let at = at + u64::from(trace::comparing());
                self.draw(at);
                bit(0x80, !self.dvg.done(self.drawn(at)))
            }
            p @ 0x10..=0x12 => self.ports[usize::from(p & 3)],
            0x15 => gray(self.angle) << 2,
            0x16 => gray(0),
            0x17 => self.ports[3],
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port as u8 {
            0x0A => {
                self.draw(at);
                self.dvg.reset();
            }
            0x14 => {
                self.sound_to(at);
                self.sound.latch = value;
                self.sound.waits = true;
            }
            _ => {}
        }
        0
    }

    #[inline(always)]
    fn int(&mut self, at: u64) -> bool {
        at >= self.irq_at
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        self.irq_at
    }

    fn acknowledge(&mut self, at: u64) -> u8 {
        self.irq_at = after(at, TICK);
        0xFF
    }
}

/// The state PROM's outputs as the generator's decoder takes them: the board has two pairs of them
/// the other way around.
fn crossed(prom: &[u8]) -> Vec<u8> {
    prom.iter().map(|p| p >> 2 & 3 | (p & 3) << 2).collect()
}

/// The monitor's brightness for each of the generator's sixteen levels.
const TONE: [u8; 256] =
    beam::tone(&[0, 17, 34, 51, 68, 85, 102, 119, 136, 153, 170, 187, 204, 221, 238, 255]);

/// The sheet in front of the black and white tube.
static AMBER: [Sheet; 1] = [Sheet { bottom: 1000, rgb: [255, 228, 87] }];

/// The board.
pub struct OmegaRace {
    set: &'static RomSetDesc,
    cpu: Cpu,
    hw: Hw,
    screen: BeamScreen,
    mixer: AudioMixer,
    dials: [Dial; 2],
    free_play: bool,
}

impl OmegaRace {
    /// Builds the board.
    ///
    /// # Errors
    /// When a ROM region is missing.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let region = |name: &str, size: usize| {
            let mut v = roms.require_region(name)?.to_vec();
            v.resize(size, 0);
            Ok::<_, String>(v)
        };
        let spec = roms.desc.screen;
        Ok(Self {
            set: roms.desc,
            cpu: cab_board::z80::power_on(),
            hw: Hw {
                rom: region("maincpu", 0x4000)?,
                vrom: region("vectorrom", 0x1000)?,
                ram: Box::new([0; 0xC00]),
                nvram: Box::new([0; 0x100]),
                vram: Box::new([0; 0x1000]),
                dvg: Dvg::new(&crossed(roms.require_region("dvg:prom")?)),
                went: (0, 0),
                ports: [0xFF; 4],
                angle: 0,
                irq_at: TICK - 1,
                kicked: 0,
                sound_cpu: cab_board::z80::power_on(),
                sound: Sound {
                    rom: region("audiocpu", 0x800)?,
                    ram: Box::new([0; 0x400]),
                    latch: 0,
                    waits: false,
                    nmi_at: TICK / 2 - 1,
                    psgs: [(); 2].map(|()| Psg::new((2, 3), 0.25)),
                },
            },
            screen: BeamScreen::new(
                spec.width as usize,
                spec.height as usize,
                Window { x: 0, y: 0, w: 1024, h: 1024 },
                &AMBER,
                TONE,
            ),
            mixer: AudioMixer::new(RATE),
            dials: Default::default(),
            free_play: config.free_play,
        })
    }

    fn set_inputs(&mut self, input: &FrameInput) {
        // Two players take turns: the second player's pad plays too.
        let any = |b: u16| held(input, 0, b) || held(input, 1, b);
        let pad = |p: usize, b: u16| input.pads[p].has(b);
        let thrust = any(ArcadePad::BTN2)
            || any(ArcadePad::UP)
            || input.triggers[..2].iter().any(|t| t[1] > 40);
        // With X, a start takes two credits, for a ship more than two games of one have.
        let two = any(ArcadePad::BTN3);
        let start = |p: usize| pad(p, ArcadePad::START);
        let over = |given: u8, own: u8| if given == 0 { own } else { given };
        self.hw.ports = [
            over(input.dip_a, 0xFF),
            !(bit(0x01, pad(0, ArcadePad::COIN))
                | bit(0x02, pad(1, ArcadePad::COIN))
                | bit(0x20, thrust)
                | bit(0x40, any(ArcadePad::BTN1))
                | bit(0x80, input.service_active)),
            0x33 | bit(0x40, start(0) && !two)
                | bit(0x80, start(0) && two)
                | bit(0x04, start(1) && !two)
                | bit(0x08, start(1) && two),
            over(input.dip_b, 0x3F | bit(0x40, self.free_play)),
        ];
        let feel = DialFeel { full: 2 * 256, least: 20, tap: 96, mouse: 128 };
        let by = self.dials[0].turn(input, 0, feel) + self.dials[1].turn(input, 1, feel);
        self.hw.angle += by * 256;
    }
}

/// Registry constructor for [`OmegaRace`].
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(OmegaRace::new(roms, config)?))
}

impl ArcadeDriver for OmegaRace {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.set
    }

    fn hardware_summary(&self) -> String {
        "Omega Race: two Z80s at 3 and 1.5 MHz, Digital Vector Generator, two AY-3-8912".into()
    }

    fn reset(&mut self) {
        let hw = &mut self.hw;
        self.cpu = cab_board::z80::power_on();
        hw.ram.fill(0);
        hw.vram.fill(0);
        hw.dvg.reset();
        hw.went = (0, 0);
        (hw.irq_at, hw.kicked) = (TICK - 1, 0);
        hw.sound_cpu = cab_board::z80::power_on();
        let s = &mut hw.sound;
        s.ram.fill(0);
        (s.latch, s.waits, s.nmi_at) = (0, false, TICK / 2 - 1);
        s.psgs.iter_mut().for_each(Psg::reset);
        self.mixer.reset();
        self.screen.show(&[]);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.set_inputs(input);
        let (_, end) = cab_board::frame::bounds(self.cpu.cycles(), FRAME);
        let hw = &mut self.hw;
        hw.sound.psgs.iter_mut().for_each(Psg::begin_frame);
        trace::run_z80(&mut self.cpu, hw, end);
        hw.draw(end);
        hw.sound_to(end);
        if end - hw.kicked.min(end) > WATCHDOG {
            hw.kicked = end;
            self.cpu.reset();
            hw.sound_cpu.reset();
            hw.dvg.reset();
        }
        self.mixer.begin_frame((RATE / 40) as usize);
        if render_audio {
            for p in &mut hw.sound.psgs {
                p.mix(end / 2, &mut self.mixer);
            }
            self.mixer.finish_frame(false);
        }
        if render_video {
            self.screen.show(hw.dvg.strokes.whole());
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

    fn apply_config(&mut self, config: &DriverConfig) {
        self.free_play = config.free_play;
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.ram[..])
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.hw.nvram[..])
    }

    fn load_nvram(&mut self, data: &[u8]) {
        for (to, from) in self.hw.nvram.iter_mut().zip(data) {
            *to = *from;
        }
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        vec![
            ("Stick, D-pad, mouse", "turn"),
            ("A", "fire"),
            ("B, R2 or up", "thrust"),
            ("X and Start", "start with two credits"),
        ]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"OMRC", 1, |io, _| {
            let hw = &mut self.hw;
            self.cpu.state(io);
            hw.ram.state(io);
            hw.nvram.state(io);
            hw.vram.state(io);
            hw.dvg.state(io);
            hw.went.state(io);
            hw.ports.state(io);
            hw.angle.state(io);
            hw.irq_at.state(io);
            hw.kicked.state(io);
            hw.sound_cpu.state(io);
            let s = &mut hw.sound;
            s.ram.state(io);
            s.latch.state(io);
            s.waits.state(io);
            s.nmi_at.state(io);
            s.psgs.iter_mut().for_each(|p| p.state(io));
            self.dials.state(io);
            self.mixer.state(io);
            self.screen.state(io);
        });
    }
}
