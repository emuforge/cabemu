//! Major Havoc: two 6502s, the colour generator with sparkling lines, four POKEYs on the second
//! processor, a roller, and an EEPROM.
//!
//! Ported from MAME's `src/mame/atari/mhavoc.cpp` (`BSD-3-Clause`, Mike Appolo). The processors run
//! each on its own, and the second catches up with the first at the cycle where one looks at
//! what the other did, so a byte between them arrives when it does on the board.

use cab_board::beam::{BeamScreen, Window};
use cab_board::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_pokey::{Load, Pokey};
use forge_state::{StateIo, Stateful};

use super::avg::{Avg, Model, PAGED};
use super::discrete::{Coupling, RATE};
use super::mos6502::{self, Side};
use super::pad::{Dial, DialFeel, bit, held};
use super::{HEIGHT, TONE, WIDTH};

/// The driver id of the board.
pub const DRIVER_ID: &str = "atari_mhavoc";

/// Cycles of the first processor (2.5 MHz) in a frame of MAME's 50 Hz screen.
const FRAME: u64 = 50_000;
/// Those cycles between ticks of the interrupt counters: 10 MHz / 2,048, which MAME rounds to
/// 4,882 Hz.
const TICK: u64 = 512;
/// The second processor's clock, and the POKEYs'.
const GAMMA_CLOCK: u32 = 1_250_000;
/// POKEY cycles in one of its samples.
const POKEY_STEP: u32 = 26;
/// A POKEY's output, a quarter of the sound.
const LOAD: Load = Load::OpAmp { ohms: 1000, picofarads: 1000, full: 8192 };
/// Where the dividers stand as the processors come out of reset, as in MAME.
const START: u64 = 2;

/// The roller turns the ship and walks Rex: a full push runs.
const FEEL: DialFeel = DialFeel { full: 32 * 256, least: 256, tap: 8 * 256, mouse: 4000 };

/// Cycles that the second processor's NMI line is held: long enough for it to see the edge.
const NMI_HELD: u64 = 4;

/// The byte each processor leaves for the other, and whether it was sent and taken.
#[derive(Clone, Copy, Debug, Default)]
struct Mail {
    to_gamma: u8,
    to_alpha: u8,
    alpha_sent: bool,
    alpha_took: bool,
    gamma_sent: bool,
    gamma_took: bool,
}

impl Stateful for Mail {
    fn state(&mut self, io: &mut StateIo) {
        self.to_gamma.state(io);
        self.to_alpha.state(io);
        self.alpha_sent.state(io);
        self.alpha_took.state(io);
        self.gamma_sent.state(io);
        self.gamma_took.state(io);
    }
}

/// The second processor's side: sound, the controls and the saves.
struct Gamma {
    cycle: u64,
    tick_at: u64,
    ticks: u8,
    irq: bool,
    nmi_until: u64,
    ram: Vec<u8>,
    rom: Vec<u8>,
    mail: Mail,
    pokeys: [Pokey; 4],
    pokeys_at: u64,
    eeprom: Vec<u8>,
    buttons: u8,
    dial: u8,
    dsw1: u8,
    dsw2: u8,
}

impl Gamma {
    fn tick_pokeys(&mut self) {
        let cycles = (self.cycle - self.pokeys_at) as u32;
        self.pokeys_at = self.cycle;
        for p in &mut self.pokeys {
            p.tick(cycles);
        }
    }

    /// The POKEY and register of an address: its A3 comes from A5.
    fn pokey(a: u16) -> (usize, u16) {
        (usize::from(a >> 3 & 3), (a & 0x20) >> 2 | a & 7)
    }

    #[cold]
    fn interrupt(&mut self) {
        self.tick_at += TICK / 2;
        self.ticks = self.ticks.wrapping_add(1);
        self.irq = self.ticks & 8 != 0;
    }

    fn read_io(&mut self, a: u16) -> u8 {
        match a >> 11 {
            4 => {
                let (n, r) = Self::pokey(a);
                if r == 10
                    && a & 0x7C0 == 0
                    && let Some(v) = cab_board::trace::number(self.cycle, FRAME / 2)
                {
                    return v;
                }
                self.tick_pokeys();
                if n == 0 && r == 8 {
                    self.pokeys[0].read_pins(self.dsw1)
                } else {
                    self.pokeys[n].read(r)
                }
            }
            5 => self.buttons | bit(1, self.mail.alpha_sent) | bit(2, self.mail.alpha_took),
            6 => {
                self.mail.gamma_took = true;
                self.mail.alpha_sent = false;
                self.mail.to_gamma
            }
            7 => self.dial,
            8 => self.dsw2,
            12..=15 => self.eeprom[usize::from(a & 0x1FF)],
            _ => 0,
        }
    }

    fn write_io(&mut self, a: u16, v: u8) {
        match a >> 11 {
            4 => {
                let (n, r) = Self::pokey(a);
                self.tick_pokeys();
                self.pokeys[n].write(r, v);
            }
            8 => {
                self.irq = false;
                self.ticks = 0;
            }
            10 => {
                self.mail.alpha_took = false;
                self.mail.gamma_sent = true;
                self.mail.to_alpha = v;
            }
            12..=15 => self.eeprom[usize::from(a & 0x1FF)] = v,
            _ => {}
        }
    }

    #[inline(always)]
    fn tick(&mut self) {
        self.cycle += 1;
        if self.cycle >= self.tick_at {
            self.interrupt();
        }
    }
}

impl Bus for Gamma {
    #[inline(always)]
    fn read(&mut self, a: u16) -> u8 {
        let v = if a >= 0x8000 {
            self.rom[usize::from(a & 0x3FFF)]
        } else if a < 0x2000 {
            self.ram[usize::from(a & 0x7FF)]
        } else {
            self.read_io(a)
        };
        self.tick();
        v
    }

    #[inline(always)]
    fn write(&mut self, a: u16, v: u8) {
        if a < 0x2000 {
            self.ram[usize::from(a & 0x7FF)] = v;
        } else if a < 0x8000 {
            self.write_io(a, v);
        }
        self.tick();
    }

    #[inline(always)]
    fn nmi(&mut self) -> bool {
        (self.nmi_until.saturating_sub(NMI_HELD)..self.nmi_until).contains(&self.cycle)
    }

    #[inline(always)]
    fn irq(&mut self) -> bool {
        self.irq
    }

    #[inline(always)]
    fn program(&mut self, a: u16) -> Option<[u8; 3]> {
        if a < 0x8000 {
            return None;
        }
        let at = usize::from(a & 0x3FFF);
        self.rom.get(at..at + 3).map(|b| [b[0], b[1], b[2]])
    }

    #[inline(always)]
    fn read_known(&mut self, _a: u16, v: u8) -> u8 {
        self.tick();
        v
    }
}

impl Side for Gamma {
    fn now(&self) -> u64 {
        self.cycle
    }

    fn quiet_until(&self, until: u64) -> u64 {
        if self.cycle < self.nmi_until { self.cycle } else { self.tick_at.min(until) }
    }

    fn peek(&self, a: u16) -> Option<u8> {
        match a {
            0x8000.. => Some(self.rom[usize::from(a & 0x3FFF)]),
            0..0x2000 => Some(self.ram[usize::from(a & 0x7FF)]),
            // The first processor changes these only where this one has caught up.
            0x2800..0x3000 => {
                Some(self.buttons | bit(1, self.mail.alpha_sent) | bit(2, self.mail.alpha_took))
            }
            _ => None,
        }
    }

    fn pass(&mut self, cycles: u64) {
        self.cycle += cycles;
        if self.cycle >= self.tick_at {
            self.interrupt();
        }
    }
}

/// The first processor's side: the game and the picture, with the second processor behind its
/// mail box.
struct Alpha {
    cycle: u64,
    tick_at: u64,
    /// The interrupt counter, and whether it runs: an interrupt stops it until it is ended.
    ticks: u8,
    counting: bool,
    irq: bool,
    /// $0000-$01FF, $0800-$09FF, a copy of the generator's colours, $1800-$1FFF, vector RAM, then
    /// the two pages of $0200-$07FF and $0A00-$0FFF.
    ram: Vec<u8>,
    ram_page: usize,
    rom: Vec<u8>,
    rom_page: usize,
    vector_rom: Vec<u8>,
    paged: Vec<u8>,
    avg: Avg,
    gamma_cpu: Cpu,
    gamma: Gamma,
    gamma_held: bool,
    player_1: bool,
    coins: u8,
    service: u8,
}

/// Where each part of work RAM starts in [`Alpha::ram`].
const LOW: usize = 0;
const MIDDLE: usize = 0x200;
const SHARED: usize = 0x420;
const VECTORS: usize = SHARED + 0x800;
const PAGES: usize = VECTORS + 0x1000;
const RAM: usize = PAGES + 2 * 0x600;

impl Alpha {
    /// The time on the generator's 12.096 MHz clock.
    fn now_drawn(&self) -> u64 {
        self.cycle * 12_096 / 2500
    }

    #[inline(always)]
    fn draw(&mut self) {
        if self.avg.busy() {
            let now = self.now_drawn();
            let (ram, rom, paged) = (&self.ram, &self.vector_rom, &self.paged);
            self.avg.run(now, |a| {
                if a >= PAGED {
                    paged[(a & 0x7FFF) as usize]
                } else if a & 0x1000 != 0 {
                    rom[(a & 0xFFF) as usize]
                } else {
                    ram[VECTORS + (a & 0xFFF) as usize]
                }
            });
        }
    }

    /// Runs the second processor up to now, as far as it has whole instructions.
    fn catch_up(&mut self) {
        let until = self.cycle / 2;
        if self.gamma_held {
            self.gamma.cycle = self.gamma.cycle.max(until);
            while self.gamma.tick_at <= self.gamma.cycle {
                self.gamma.interrupt();
            }
            return;
        }
        mos6502::run_within("gamma", &mut self.gamma_cpu, &mut self.gamma, until);
    }

    /// Where an address of work RAM lies in [`Self::ram`].
    #[inline(always)]
    fn ram_at(&self, a: u16) -> Option<usize> {
        let at = usize::from(a & 0x7FF);
        Some(match a >> 8 {
            0x00..=0x01 => LOW + at,
            0x08..=0x09 => MIDDLE + at,
            0x02..=0x07 | 0x0A..=0x0F => PAGES + self.ram_page * 0x600 + at - 0x200,
            0x18..=0x1F => SHARED + at,
            _ => return None,
        })
    }

    fn read_io(&mut self, a: u16) -> u8 {
        match a {
            0x1000 => {
                self.catch_up();
                let m = &mut self.gamma.mail;
                m.alpha_took = true;
                m.gamma_sent = false;
                m.to_alpha
            }
            0x1200 => {
                self.draw();
                self.catch_up();
                let m = &self.gamma.mail;
                0x30 | bit(1, self.avg.done(self.now_drawn()))
                    | bit(2, (self.cycle - START) & 0x400 == 0)
                    | bit(4, m.gamma_sent)
                    | bit(8, m.gamma_took)
                    | if self.player_1 { self.service } else { self.coins }
            }
            0x1400..=0x141F => self.avg.colours[usize::from(a & 31)],
            _ => 0,
        }
    }

    fn write_io(&mut self, a: u16, v: u8) {
        match a {
            0x1400..=0x141F => {
                self.draw();
                self.avg.colours[usize::from(a & 31)] = v;
            }
            0x1600 => {
                self.player_1 = v & 0x20 != 0;
                self.catch_up();
                let held = v & 8 == 0;
                if held {
                    let m = &mut self.gamma.mail;
                    (m.alpha_sent, m.alpha_took) = (false, false);
                    (m.gamma_sent, m.gamma_took) = (false, false);
                } else if self.gamma_held {
                    self.gamma_cpu.reset();
                }
                self.gamma_held = held;
            }
            0x1640 => {
                self.draw();
                self.avg.go(self.now_drawn());
            }
            0x16C0 => {
                self.draw();
                self.avg.reset();
            }
            0x1700 => {
                self.irq = false;
                self.ticks = 0;
                self.counting = true;
            }
            0x1740 => self.rom_page = usize::from(v & 3),
            0x1780 => self.ram_page = usize::from(v & 1),
            0x17C0 => {
                self.catch_up();
                let g = &mut self.gamma;
                g.mail.gamma_took = false;
                g.mail.alpha_sent = true;
                g.mail.to_gamma = v;
                // It may stand a little later already, when it began with an interrupt.
                g.nmi_until = g.cycle.max(self.cycle / 2) + NMI_HELD;
            }
            _ => {}
        }
    }

    #[inline(always)]
    fn tick(&mut self) {
        self.cycle += 1;
        if self.cycle >= self.tick_at {
            self.interrupt();
        }
    }

    #[cold]
    fn interrupt(&mut self) {
        self.tick_at += TICK;
        if self.counting {
            self.ticks += 1;
            if self.ticks & 0xC == 0xC {
                self.irq = true;
                self.counting = false;
            }
        }
    }

    #[inline(always)]
    fn memory(&self, a: u16) -> Option<u8> {
        Some(match a {
            0x8000.. => self.rom[usize::from(a)],
            0x0000..0x2000 => self.ram[self.ram_at(a)?],
            0x2000..0x4000 => self.rom[0x1_0000 + self.rom_page * 0x2000 + usize::from(a & 0x1FFF)],
            0x4000..0x5000 => self.ram[VECTORS + usize::from(a & 0xFFF)],
            0x5000..0x6000 => self.vector_rom[usize::from(a & 0xFFF)],
            _ => self.vector_rom[0x1000 + usize::from(a & 0xFFF)],
        })
    }
}

impl Bus for Alpha {
    #[inline(always)]
    fn read(&mut self, a: u16) -> u8 {
        let v = self.memory(a).unwrap_or_else(|| self.read_io(a));
        self.tick();
        v
    }

    #[inline(always)]
    fn write(&mut self, a: u16, v: u8) {
        if a < 0x2000 {
            match self.ram_at(a) {
                Some(at) => self.ram[at] = v,
                None => self.write_io(a, v),
            }
        } else if (0x4000..0x5000).contains(&a) {
            self.draw();
            self.ram[VECTORS + usize::from(a & 0xFFF)] = v;
        }
        self.tick();
    }

    #[inline(always)]
    fn irq(&mut self) -> bool {
        self.irq
    }

    #[inline(always)]
    fn program(&mut self, a: u16) -> Option<[u8; 3]> {
        if a < 0x8000 {
            return None;
        }
        let at = usize::from(a);
        self.rom.get(at..at + 3).map(|b| [b[0], b[1], b[2]])
    }

    #[inline(always)]
    fn read_known(&mut self, _a: u16, v: u8) -> u8 {
        self.tick();
        v
    }
}

impl Side for Alpha {
    fn now(&self) -> u64 {
        self.cycle
    }

    fn quiet_until(&self, until: u64) -> u64 {
        self.tick_at.min(until)
    }

    fn peek(&self, a: u16) -> Option<u8> {
        self.memory(a)
    }

    fn pass(&mut self, cycles: u64) {
        self.cycle += cycles;
        if self.cycle >= self.tick_at {
            self.interrupt();
        }
    }
}

/// The board.
pub struct HavocBoard {
    set: &'static RomSetDesc,
    config: DriverConfig,
    cpu: Cpu,
    alpha: Alpha,
    dial: Dial,
    screen: BeamScreen,
    mixer: AudioMixer,
    coupling: [Coupling; 4],
    frames: u64,
}

impl HavocBoard {
    /// Builds the board.
    ///
    /// # Errors
    /// When a ROM region is missing.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let sized = |name: &str, size: usize| -> Result<Vec<u8>, String> {
            let mut v = roms.require_region(name)?.to_vec();
            v.resize(size, 0);
            Ok(v)
        };
        let gamma = Gamma {
            cycle: START,
            tick_at: TICK / 2,
            ticks: 0,
            irq: false,
            nmi_until: 0,
            ram: vec![0; 0x800],
            rom: sized("gamma", 0x4000)?,
            mail: Mail::default(),
            pokeys: std::array::from_fn(|_| {
                let mut p = Pokey::new();
                p.set_output(GAMMA_CLOCK, POKEY_STEP, LOAD);
                p
            }),
            pokeys_at: START,
            eeprom: vec![0xFF; 0x200],
            buttons: 0xFC,
            dial: 0xFF,
            dsw1: 0,
            dsw2: 0xFF,
        };
        let alpha = Alpha {
            cycle: START,
            tick_at: TICK,
            ticks: 0,
            counting: true,
            irq: false,
            ram: vec![0; RAM],
            ram_page: 0,
            rom: sized("alpha", 0x1_8000)?,
            rom_page: 0,
            vector_rom: sized("vectorrom", 0x2000)?,
            paged: sized("avg", 0x8000)?,
            avg: Avg::new(Model::Havoc, roms.require_region("avg_prom")?, 300, 260),
            gamma_cpu: Cpu::new(Variant::Nmos),
            gamma,
            gamma_held: false,
            player_1: false,
            coins: 0xC0,
            service: 0xC0,
        };
        let window = Window { x: 0, y: 0, w: 301, h: 261 };
        let mut board = Self {
            set: roms.desc,
            config: *config,
            cpu: Cpu::new(Variant::Nmos),
            alpha,
            dial: Dial::default(),
            screen: BeamScreen::new(WIDTH, HEIGHT, window, &[], TONE),
            mixer: AudioMixer::new(RATE),
            coupling: Default::default(),
            frames: 0,
        };
        board.reset();
        Ok(board)
    }

    fn set_inputs(&mut self, input: &FrameInput) {
        let a = &mut self.alpha;
        // The players take turns: either pad plays.
        let any = |b: u16| held(input, 0, b) || held(input, 1, b);
        let pulled = |t: usize| input.triggers[..2].iter().any(|x| x[t] > 40);
        let fire = any(ArcadePad::BTN1)
            || any(ArcadePad::BTN6)
            || any(ArcadePad::START)
            || pulled(1)
            || input.pointer.left;
        let shield = any(ArcadePad::BTN2)
            || any(ArcadePad::BTN3)
            || any(ArcadePad::BTN5)
            || pulled(0)
            || input.pointer.right;
        a.gamma.buttons = 0x3C | bit(0x40, !shield) | bit(0x80, !fire);
        let turned = self.dial.turn(input, 0, FEEL);
        a.gamma.dial = a.gamma.dial.wrapping_sub(turned as u8);
        a.coins = bit(0x40, !input.pads[0].has(ArcadePad::COIN))
            | bit(0x80, !input.pads[1].has(ArcadePad::COIN));
        a.service = 0x40 | bit(0x80, !input.service_active);
        a.gamma.dsw1 = input.dip_a;
        a.gamma.dsw2 = match input.dip_b {
            0 if self.config.free_play => 0xFD,
            0 => 0xFF,
            v => v,
        };
    }
}

/// Registry constructor for [`HavocBoard`].
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(HavocBoard::new(roms, config)?))
}

impl ArcadeDriver for HavocBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.set
    }

    fn hardware_summary(&self) -> String {
        "Atari Analog Vector Generator: 6502s at 2.5 and 1.25 MHz, four POKEYs".to_owned()
    }

    fn reset(&mut self) {
        let a = &mut self.alpha;
        (a.cycle, a.tick_at, a.ticks, a.counting, a.irq) = (START, TICK, 0, true, false);
        a.ram.fill(0);
        (a.ram_page, a.rom_page, a.gamma_held, a.player_1) = (0, 0, false, false);
        a.avg.reset();
        a.gamma_cpu = Cpu::new(Variant::Nmos);
        let g = &mut a.gamma;
        (g.cycle, g.tick_at, g.ticks, g.irq, g.nmi_until) = (START, TICK / 2, 0, false, 0);
        g.ram.fill(0);
        g.mail = Mail::default();
        for p in &mut g.pokeys {
            p.reset();
            // It starts held in init mode.
            p.write(15, 0);
        }
        g.pokeys_at = START;
        g.dial = 0xFF;
        self.cpu = Cpu::new(Variant::Nmos);
        self.dial = Dial::default();
        self.mixer.reset();
        self.coupling = Default::default();
        self.screen.show(&[]);
        self.frames = 0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.set_inputs(input);
        self.frames += 1;
        let a = &mut self.alpha;
        for p in &mut a.gamma.pokeys {
            p.clear_audio();
        }
        mos6502::run("alpha", &mut self.cpu, a, self.frames * FRAME + START - 1);
        a.draw();
        a.catch_up();
        a.gamma.tick_pokeys();
        if render_audio {
            let samples = |frame: u64| frame * u64::from(RATE) / 50;
            self.mixer.begin_frame((samples(self.frames) - samples(self.frames - 1)) as usize);
            let rate = f64::from(GAMMA_CLOCK) / f64::from(POKEY_STEP);
            for (p, c) in a.gamma.pokeys.iter().zip(&mut self.coupling) {
                self.mixer.mix_resampled_mono(c.pass(p.audio(), rate), 256);
            }
            self.mixer.finish_frame(false);
        }
        if render_video {
            self.screen.show(a.avg.strokes.whole());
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
        let a = &mut self.alpha;
        a.ram[0x400..0x420].copy_from_slice(&a.avg.colours[..32]);
        Some(&mut a.ram[..PAGES])
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.alpha.gamma.eeprom)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(0x200);
        self.alpha.gamma.eeprom[..n].copy_from_slice(&data[..n]);
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        vec![
            ("Left stick, D-pad, mouse", "move"),
            ("A or R2", "fire, jump, start"),
            ("B or L2", "shield"),
        ]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"AMHB", 1, |io, _| {
            let a = &mut self.alpha;
            self.cpu.state(io);
            a.cycle.state(io);
            a.tick_at.state(io);
            a.ticks.state(io);
            a.counting.state(io);
            a.irq.state(io);
            a.ram.state(io);
            a.ram_page.state(io);
            a.rom_page.state(io);
            a.avg.state(io);
            a.gamma_cpu.state(io);
            a.gamma_held.state(io);
            a.player_1.state(io);
            let g = &mut a.gamma;
            g.cycle.state(io);
            g.tick_at.state(io);
            g.ticks.state(io);
            g.irq.state(io);
            g.nmi_until.state(io);
            g.ram.state(io);
            g.mail.state(io);
            g.pokeys.state(io);
            g.pokeys_at.state(io);
            g.eeprom.state(io);
            g.dial.state(io);
            self.dial.state(io);
            self.mixer.state(io);
            self.coupling.state(io);
            self.screen.state(io);
            self.frames.state(io);
            if io.loading() {
                a.ram_page &= 1;
                a.rom_page &= 3;
            }
        });
    }
}
