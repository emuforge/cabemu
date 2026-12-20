//! Asteroids, Asteroids Deluxe and Lunar Lander: a 6502 at 1.512 MHz, the Digital Vector Generator
//! and discrete sounds (with a POKEY in Asteroids Deluxe).
//!
//! Ported from MAME's `src/mame/atari/asteroid.cpp` and `asteroid_m.cpp` (`BSD-3-Clause`, Brad
//! Oliver, Bernd Wiebelt and Allard van der Bas).

use cab_board::beam::{BeamScreen, Sheet, Window};
use cab_board::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_pokey::{Load, Pokey};
use forge_state::{StateIo, Stateful};

use super::asteroid_sound::{AsteroidSound, LanderSound};
use super::discrete::{Coupling, RATE};
use super::dvg::Dvg;
use super::er2055::Er2055;
use super::mos6502::{self, Side, WATCHDOG};
use super::pad::{bit, held, left, right};
use super::{HEIGHT, TONE, WIDTH};

/// The driver id of the three games' boards.
pub const DRIVER_ID: &str = "atari_dvg";

/// Cycles between NMIs: the 3 kHz clock divided by 12.
const NMI_EVERY: u64 = 4096 / 8 * 12;
/// Master clock cycles in a CPU cycle.
const MASTER: u64 = 8;
const CPU_CLOCK: u32 = 1_512_000;
/// POKEY cycles in one of its samples.
const POKEY_STEP: u32 = 28;
/// The POKEY's output on Asteroids Deluxe.
const POKEY_LOAD: Load = Load::PullUp { ohms: 10_000, picofarads: 15_000, full: 32_768 };
/// How long the NMI line is held, long enough for the processor to see its edge.
const NMI_HELD: u64 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Game {
    Asteroids,
    Deluxe,
    Lander,
}

/// Where the boards' dividers stand as the processor comes out of reset, as in MAME.
const START: u64 = 2;
/// Where vector RAM and the two switched pages lie in [`Hw::ram`]. Lunar Lander has only $100 bytes
/// in front, just below vector RAM.
const VECTORS: usize = 0x200;
const PAGES: usize = VECTORS + 0x800;

/// What the processor is connected to.
struct Hw {
    game: Game,
    /// Cycles since the dividers started.
    cycle: u64,
    /// The next NMI, and whether self-test holds them back.
    nmi_at: u64,
    nmi: bool,
    self_test: bool,
    /// When the program last held the watchdog off.
    kicked: u64,
    /// Work RAM, vector RAM, then the pages that the RAM select line swaps.
    ram: Vec<u8>,
    /// The 32 KiB that the 15 address lines reach, with the ROMs in place.
    rom: Vec<u8>,
    /// The bit of the RAM address that the RAM select line turns over.
    swap: u16,
    dvg: Dvg,
    earom: Er2055,
    pokey: Option<Pokey>,
    pokey_at: u64,
    sound: Sound,
    /// The next sample's number since power on.
    sample: u64,
    mono: Vec<i16>,
    silent: bool,
    in0: u8,
    in1: u8,
    thrust: u8,
    dsw1: u8,
    dsw2: u8,
}

enum Sound {
    Ship(Box<AsteroidSound>),
    Lander(Box<LanderSound>),
}

impl Hw {
    /// The number of samples due by `cycle`.
    fn samples(cycle: u64) -> u64 {
        cycle * u64::from(RATE) / u64::from(CPU_CLOCK)
    }

    /// Plays up to now with the sounds as they are.
    fn play(&mut self) {
        let due = Self::samples(self.cycle);
        while self.sample < due {
            let v = match &mut self.sound {
                Sound::Ship(s) => s.step(),
                Sound::Lander(s) => s.step(),
            };
            self.sample += 1;
            if !self.silent {
                self.mono.push((v * 32_767.0).clamp(-32_768.0, 32_767.0) as i16);
            }
        }
    }

    fn pokey_now(&mut self) -> Option<&mut Pokey> {
        let cycles = self.cycle - self.pokey_at;
        self.pokey_at = self.cycle;
        let p = self.pokey.as_mut()?;
        p.tick(cycles as u32);
        Some(p)
    }

    #[inline(always)]
    fn draw(&mut self) {
        let now = self.cycle * MASTER;
        if self.dvg.busy() {
            let (vram, rom) = (&self.ram[VECTORS..], &self.rom);
            self.dvg.run(now, |a| {
                let at = usize::from(a & 0x1FFF);
                if at < 0x800 { vram[at] } else { rom[0x4000 + at] }
            });
        }
    }

    #[inline(always)]
    fn ram_at(&self, a: u16) -> usize {
        match self.game {
            Game::Lander => 0x100 + usize::from(a & 0xFF),
            _ if a & 0x200 != 0 => PAGES + usize::from(a & 0x1FF ^ self.swap),
            _ => usize::from(a & 0x1FF),
        }
    }

    /// The 3 kHz clock, and whether the generator draws.
    fn timed(&mut self) -> (bool, bool) {
        self.draw();
        ((self.cycle - START) & 0x100 != 0, !self.dvg.done(self.cycle * MASTER))
    }

    fn read_io(&mut self, a: u16) -> u8 {
        let one = |on: bool| if on { 0x80 } else { 0x7F };
        match (a, self.game) {
            (0x2000, Game::Lander) => {
                let (clock, busy) = self.timed();
                self.in0 | bit(0x40, clock) | bit(0x01, !busy)
            }
            (0x2000..=0x2007, Game::Asteroids | Game::Deluxe) => {
                let (clock, busy) = self.timed();
                let v = self.in0 | bit(2, clock) | bit(4, busy);
                one(v >> (a & 7) & 1 != 0)
            }
            (0x2400..=0x2407, _) => one(self.in1 >> (a & 7) & 1 != 0),
            // A 74153 gives two switches at a time, the last two first.
            (0x2800..=0x2803, _) => 0xFC | (self.dsw1 >> (6 - 2 * (a & 3)) & 3),
            (0x2C00, Game::Lander) => self.thrust,
            (0x2C08, Game::Deluxe) => {
                let switches = self.dsw2;
                self.pokey_now().map_or(0, |p| p.read_pins(switches))
            }
            (0x2C00..=0x2C0F, Game::Deluxe) => {
                let random = if a == 0x2C0A {
                    cab_board::trace::number(self.cycle, NMI_EVERY * 4)
                } else {
                    None
                };
                random.unwrap_or_else(|| self.pokey_now().map_or(0, |p| p.read(a)))
            }
            (0x2C40..=0x2C7F, Game::Deluxe) => self.earom.read(),
            _ => 0,
        }
    }

    fn write_io(&mut self, a: u16, v: u8) {
        match (a, self.game) {
            (0x2C00..=0x2C0F, Game::Deluxe) => {
                if let Some(p) = self.pokey_now() {
                    p.write(a, v);
                }
            }
            (0x3000, _) => {
                self.draw();
                self.dvg.go(self.cycle * MASTER);
            }
            (0x3200..=0x323F, Game::Deluxe) => self.earom.write(a, v),
            (0x3200, Game::Asteroids) => self.swap = u16::from(v & 4 != 0) << 8,
            (0x3A00, Game::Deluxe) => self.earom.control(v),
            (0x3400, _) => self.kicked = self.cycle,
            (0x3600 | 0x3A00 | 0x3C00..=0x3C07 | 0x3E00, _) => self.write_sound(a, v),
            _ => {}
        }
    }

    fn write_sound(&mut self, a: u16, v: u8) {
        self.play();
        match &mut self.sound {
            Sound::Lander(s) => match a {
                0x3C00 => {
                    s.thrust = v & 7;
                    s.explode = v & 8 != 0;
                    s.tone_3k = v & 0x10 != 0;
                    s.tone_6k = v & 0x20 != 0;
                }
                0x3E00 => s.reset_noise(),
                _ => {}
            },
            Sound::Ship(s) => {
                let c = &mut s.controls;
                let on = v & 0x80 != 0;
                match a {
                    0x3600 => {
                        c.explode = v >> 2 & 15;
                        c.explode_divider = [12, 6, 3, 5][usize::from(v >> 6)];
                    }
                    0x3A00 => (c.thump, c.thump_pitch) = (v & 0x10 != 0, v & 15),
                    0x3C03 => c.thrust = on,
                    0x3C04 if self.game == Game::Deluxe => self.swap = u16::from(on) << 8,
                    0x3C00 if self.game == Game::Asteroids => c.saucer = on,
                    0x3C01 if self.game == Game::Asteroids => c.saucer_fire = on,
                    0x3C02 if self.game == Game::Asteroids => c.large = on,
                    0x3C04 => c.ship_fire = on,
                    0x3C05 if self.game == Game::Asteroids => c.life = on,
                    0x3E00 => s.reset_noise(),
                    _ => {}
                }
            }
        }
    }

    #[inline(always)]
    fn tick(&mut self) {
        self.cycle += 1;
        if self.cycle >= self.nmi_at {
            self.clock_nmi();
        }
    }

    #[cold]
    fn clock_nmi(&mut self) {
        if self.nmi {
            self.nmi = false;
            self.nmi_at += NMI_EVERY - NMI_HELD;
        } else {
            self.nmi = !self.self_test;
            self.nmi_at += if self.nmi { NMI_HELD } else { NMI_EVERY };
        }
    }
}

impl Bus for Hw {
    #[inline(always)]
    fn read(&mut self, address: u16) -> u8 {
        let a = address & 0x7FFF;
        let v = if a >= 0x4800 {
            self.rom[usize::from(a)]
        } else if a < 0x2000 {
            if a < 0x400 || self.game == Game::Lander { self.ram[self.ram_at(a)] } else { 0 }
        } else if a >= 0x4000 {
            self.ram[VECTORS + usize::from(a - 0x4000)]
        } else {
            self.read_io(a)
        };
        self.tick();
        v
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8) {
        let a = address & 0x7FFF;
        if a < 0x2000 {
            if a < 0x400 || self.game == Game::Lander {
                let at = self.ram_at(a);
                self.ram[at] = value;
            }
        } else if (0x4000..0x4800).contains(&a) {
            self.draw();
            self.ram[VECTORS + usize::from(a - 0x4000)] = value;
        } else if a < 0x4000 {
            self.write_io(a, value);
        }
        self.tick();
    }

    #[inline(always)]
    fn nmi(&mut self) -> bool {
        self.nmi
    }

    #[inline(always)]
    fn program(&mut self, address: u16) -> Option<[u8; 3]> {
        let a = usize::from(address & 0x7FFF);
        if a < 0x4800 {
            return None;
        }
        self.rom.get(a..a + 3).map(|b| [b[0], b[1], b[2]])
    }

    #[inline(always)]
    fn read_known(&mut self, _address: u16, value: u8) -> u8 {
        self.tick();
        value
    }
}

impl Side for Hw {
    fn now(&self) -> u64 {
        self.cycle
    }

    fn quiet_until(&self, until: u64) -> u64 {
        self.nmi_at.min(until)
    }

    fn peek(&self, address: u16) -> Option<u8> {
        let a = address & 0x7FFF;
        match a {
            0x4800.. => Some(self.rom[usize::from(a)]),
            0x4000..0x4800 => Some(self.ram[VECTORS + usize::from(a - 0x4000)]),
            0..0x400 => Some(self.ram[self.ram_at(a)]),
            _ => None,
        }
    }

    fn pass(&mut self, cycles: u64) {
        self.cycle += cycles;
        if self.cycle >= self.nmi_at {
            self.clock_nmi();
        }
    }
}

/// The board.
pub struct AsteroidBoard {
    set: &'static RomSetDesc,
    config: DriverConfig,
    cpu: Cpu,
    hw: Hw,
    screen: BeamScreen,
    mixer: AudioMixer,
    coupling: Coupling,
    frame_cycles: u64,
}

/// Asteroids Deluxe's blue sheet, as in MAME's `src/mame/layout/astdelux.lay` (`CC0-1.0`).
static BLUE: [Sheet; 1] = [Sheet { bottom: 1000, rgb: [136, 255, 255] }];

impl AsteroidBoard {
    /// Builds the board of `roms`' game.
    ///
    /// # Errors
    /// When a ROM region is missing.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let game = match roms.desc.canonical_parent() {
            "astdelux" => Game::Deluxe,
            "llander" => Game::Lander,
            _ => Game::Asteroids,
        };
        let mut rom = roms.require_region("maincpu")?.to_vec();
        rom.resize(0x8000, 0);
        let prom = roms.require_region("dvg")?;
        // The counters draw 0 to 1023 across and blank the beam outside: the picture is as wide, so
        // that what leaves the screen is cut at its edge. Down, it holds the text that the games put
        // just above and below their 768 units of playfield.
        let window = if game == Game::Lander {
            Window { x: 0, y: 242, w: 1024, h: 782 }
        } else {
            Window { x: 0, y: 122, w: 1024, h: 780 }
        };
        let sheets: &'static [Sheet] = if game == Game::Deluxe { &BLUE } else { &[] };
        let mut board = Self {
            set: roms.desc,
            config: *config,
            cpu: Cpu::new(Variant::Nmos),
            hw: Hw {
                game,
                cycle: START,
                nmi_at: NMI_EVERY,
                nmi: false,
                self_test: false,
                kicked: 0,
                ram: vec![0; PAGES + 0x200],
                rom,
                swap: 0,
                dvg: Dvg::new(prom),
                earom: Er2055::new(0),
                pokey: (game == Game::Deluxe).then(|| {
                    let mut p = Pokey::new();
                    p.set_output(CPU_CLOCK, POKEY_STEP, POKEY_LOAD);
                    p
                }),
                pokey_at: 0,
                sound: if game == Game::Lander {
                    Sound::Lander(Box::new(LanderSound::new()))
                } else {
                    Sound::Ship(Box::new(AsteroidSound::new(game == Game::Deluxe)))
                },
                sample: 0,
                mono: Vec::with_capacity(2048),
                silent: false,
                in0: 0,
                in1: 0,
                thrust: 0,
                dsw1: 0,
                dsw2: 0,
            },
            screen: BeamScreen::new(WIDTH, HEIGHT, window, sheets, TONE),
            mixer: AudioMixer::new(RATE),
            coupling: Coupling::default(),
            frame_cycles: NMI_EVERY * if game == Game::Lander { 6 } else { 4 },
        };
        board.reset();
        Ok(board)
    }

    fn set_inputs(&mut self, input: &FrameInput) {
        let hw = &mut self.hw;
        let (pads, free) = (&input.pads, self.config.free_play);
        let service = input.service_active;
        let over = |chosen: u8, set: u8| if chosen != 0 { chosen } else { set };
        let coin = pads[0].has(ArcadePad::COIN);
        let coin2 = pads[1].has(ArcadePad::COIN);
        if hw.game == Game::Lander {
            // Coins 1 and 3 are active low, and all that is not a switch here is pulled up.
            hw.in0 = 0x3C | 0x80 | bit(2, !service);
            hw.in1 = bit(0x01, pads[0].has(ArcadePad::START))
                | bit(0x02, !coin)
                | bit(0x04, coin2)
                | 0x08
                | bit(0x10, pads[0].has(ArcadePad::BTN4) || pads[1].has(ArcadePad::START))
                | bit(0x20, pads[0].has(ArcadePad::BTN3))
                | bit(0x40, right(input, 0))
                | bit(0x80, left(input, 0));
            hw.dsw1 = over(input.dip_a, if free { 0xA0 } else { 0x80 });
            let full = pads[0].has(ArcadePad::BTN1)
                || pads[0].has(ArcadePad::UP)
                || pads[0].has(ArcadePad::BTN6);
            let pulled = if full { 255 } else { u32::from(input.triggers[0][1]) };
            hw.thrust = (pulled * 254 / 255) as u8;
            hw.self_test = service;
            return;
        }
        // Two players take turns: the second player's pad plays too.
        let any = |b: u16| held(input, 0, b) || held(input, 1, b);
        let thrust = any(ArcadePad::BTN2)
            || any(ArcadePad::UP)
            || input.triggers[..2].iter().any(|t| t[1] > 40);
        hw.in0 = bit(0x08, any(ArcadePad::BTN3) || any(ArcadePad::DOWN))
            | bit(0x10, any(ArcadePad::BTN1))
            | bit(0x80, service);
        hw.in1 = bit(0x01, coin)
            | bit(0x02, coin2)
            | bit(0x08, pads[0].has(ArcadePad::START))
            | bit(0x10, pads[1].has(ArcadePad::START))
            | bit(0x20, thrust)
            | bit(0x40, right(input, 0) || right(input, 1))
            | bit(0x80, left(input, 0) || left(input, 1));
        hw.self_test = service;
        if hw.game == Game::Deluxe {
            hw.dsw1 = input.dip_a;
            hw.dsw2 = over(input.dip_b, if free { 0xFF } else { 0xFD });
        } else {
            hw.dsw1 = over(input.dip_a, if free { 0x04 } else { 0x84 });
        }
    }
}

/// Registry constructor for [`AsteroidBoard`].
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(AsteroidBoard::new(roms, config)?))
}

impl ArcadeDriver for AsteroidBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.set
    }

    fn hardware_summary(&self) -> String {
        let sound = if self.hw.game == Game::Deluxe { "POKEY and discrete" } else { "discrete" };
        format!("Atari Digital Vector Generator: 6502 at 1.512 MHz, {sound} sound")
    }

    fn reset(&mut self) {
        let hw = &mut self.hw;
        hw.ram.fill(0);
        hw.swap = 0;
        hw.cycle = START;
        hw.kicked = 0;
        (hw.nmi_at, hw.nmi) = (NMI_EVERY, false);
        hw.dvg.reset();
        hw.earom.control(0);
        if let Some(p) = &mut hw.pokey {
            p.reset();
            // It starts held in init mode.
            p.write(15, 0);
        }
        hw.pokey_at = START;
        hw.sample = 0;
        hw.sound = match hw.game {
            Game::Lander => Sound::Lander(Box::new(LanderSound::new())),
            g => Sound::Ship(Box::new(AsteroidSound::new(g == Game::Deluxe))),
        };
        self.cpu = Cpu::new(Variant::Nmos);
        self.mixer.reset();
        self.screen.show(&[]);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.set_inputs(input);
        let (_, end) = cab_board::frame::bounds(self.cpu.cycles(), self.frame_cycles);
        let hw = &mut self.hw;
        hw.mono.clear();
        hw.silent = !render_audio;
        if let Some(p) = &mut hw.pokey {
            p.clear_audio();
        }
        mos6502::run("maincpu", &mut self.cpu, hw, end + START);
        hw.draw();
        hw.play();
        if hw.cycle - hw.kicked > WATCHDOG {
            // The self-test switch stops the NMIs, and this starts the test.
            hw.kicked = hw.cycle;
            hw.swap = 0;
            hw.dvg.reset();
            self.cpu.reset();
        }
        hw.pokey_now();
        if render_audio {
            self.mixer.begin_frame(hw.mono.len());
            self.mixer.mix_mono(&hw.mono, 256);
            if let Some(p) = &hw.pokey {
                let rate = f64::from(CPU_CLOCK) / f64::from(POKEY_STEP);
                self.mixer.mix_resampled_mono(self.coupling.pass(p.audio(), rate), 256);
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
        self.config = *config;
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        let from = if self.hw.game == Game::Lander { 0x100 } else { 0 };
        Some(&mut self.hw.ram[from..PAGES])
    }

    fn nvram(&self) -> Option<&[u8]> {
        (self.hw.game == Game::Deluxe).then(|| self.hw.earom.bytes())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.hw.earom.load(data);
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        if self.hw.game == Game::Lander {
            return vec![
                ("Left stick, D-pad", "turn"),
                ("R2", "thrust"),
                ("A or R1", "full thrust"),
                ("X", "abort"),
                ("Y", "choose the mission"),
            ];
        }
        let hyper = if self.hw.game == Game::Deluxe { "shields" } else { "hyperspace" };
        vec![("Left stick, D-pad", "turn"), ("A", "fire"), ("B or R2", "thrust"), ("X", hyper)]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ADVB", 1, |io, _| {
            let hw = &mut self.hw;
            self.cpu.state(io);
            hw.cycle.state(io);
            hw.nmi_at.state(io);
            hw.nmi.state(io);
            hw.self_test.state(io);
            hw.kicked.state(io);
            hw.ram.state(io);
            hw.swap.state(io);
            hw.dvg.state(io);
            hw.earom.state(io);
            if let Some(p) = &mut hw.pokey {
                p.state(io);
            }
            hw.pokey_at.state(io);
            match &mut hw.sound {
                Sound::Ship(s) => s.state(io),
                Sound::Lander(s) => s.state(io),
            }
            hw.sample.state(io);
            hw.thrust.state(io);
            self.mixer.state(io);
            self.coupling.state(io);
            self.screen.state(io);
        });
    }
}
