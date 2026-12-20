//! The boards built around the Analog Vector Generator and a 6502 at 1.512 MHz: what Tempest,
//! Battlezone, Red Baron, Black Widow, Gravitar and Space Duel share. Their own address decoding,
//! inputs and sound circuits are in `tempest.rs`, `bzone.rs` and `bwidow.rs`.
//!
//! Ported from MAME's `src/mame/atari/tempest.cpp`, `bzone.cpp` and `bwidow.cpp` (`BSD-3-Clause`,
//! Brad Oliver, Bernd Wiebelt, Allard van der Bas and Nicola Salmoria).

use cab_board::beam::{BeamScreen, Sheet, Window};
use cab_board::{ArcadeDriver, ControlHint, DriverConfig, FrameInput, VideoFrame};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_pokey::{Load, Pokey};
use forge_state::{StateIo, Stateful};

use super::avg::{Avg, Model};
use super::discrete::{Coupling, RATE};
use super::er2055::Er2055;
use super::mathbox::Mathbox;
use super::mos6502::{self, Side, WATCHDOG};
use super::pad::Dial;
use super::{HEIGHT, TONE, WIDTH, bwidow, bzone, tempest};

/// Cycles between interrupts: the 3 kHz clock divided by 12.
const TICK: u64 = 4096 / 8 * 12;
/// Master clock cycles in a CPU cycle.
const MASTER: u64 = 8;
/// The processor's clock, and the POKEYs'.
pub const CPU_CLOCK: u32 = 1_512_000;
/// POKEY cycles in one of its samples, and those samples a second.
const POKEY_STEP: u32 = 28;
/// The POKEYs' sample rate.
pub const POKEY_RATE: f64 = CPU_CLOCK as f64 / POKEY_STEP as f64;
/// Where the dividers stand as the processor comes out of reset, as in MAME.
const START: u64 = 2;
/// How long the NMI line is held, long enough for the processor to see its edge.
const NMI_HELD: u64 = 8;

/// The games' boards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Game {
    /// Tempest.
    Tempest,
    /// Battlezone.
    Battlezone,
    /// Bradley Trainer: Battlezone's board with a stick on three analog inputs.
    Bradley,
    /// Red Baron.
    RedBaron,
    /// Black Widow.
    BlackWidow,
    /// Gravitar.
    Gravitar,
    /// Space Duel.
    SpaceDuel,
}

/// What a page of 256 addresses is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Io,
    Ram,
    /// RAM that the vector generator reads too.
    Vectors,
    Rom,
}

/// What differs between the boards besides their decoding.
struct Layout {
    model: Model,
    /// The screen in the generator's units.
    screen: (i32, i32),
    sheets: &'static [Sheet],
    /// Work RAM and vector RAM: the first address and the one past the last, in pages.
    ram: u8,
    vectors: (u8, u8),
    /// Pages of ROM.
    rom: &'static [(u8, u8)],
    /// The address lines that the processor's addresses are decoded on.
    mask: u16,
    /// Interrupts on the NMI pin, which end by themselves, or on IRQ, which the program ends.
    nmi: bool,
    /// Interrupts in a frame, in hundredths.
    ticks: u64,
    pokeys: usize,
    load: Load,
}

impl Game {
    /// Cycles in a frame of MAME's screen.
    const fn frame_cycles(self) -> u64 {
        if matches!(self, Self::Tempest) { 25_200 } else { TICK * self.layout().ticks }
    }

    const fn layout(self) -> Layout {
        let base = Layout {
            model: Model::Colour,
            screen: (480, 440),
            sheets: &[],
            ram: 0x08,
            vectors: (0x20, 0x28),
            rom: &[(0x28, 0x5F), (0x90, 0xFF)],
            mask: 0xFFFF,
            nmi: false,
            ticks: 4,
            pokeys: 2,
            load: bwidow::SMOOTH,
        };
        match self {
            Self::Tempest => Layout {
                model: Model::Tempest,
                screen: (580, 570),
                vectors: (0x20, 0x30),
                rom: &[(0x30, 0x3F), (0x90, 0xDF), (0xF0, 0xFF)],
                load: tempest::LOAD,
                ..base
            },
            Self::Battlezone | Self::Bradley | Self::RedBaron => {
                let baron = matches!(self, Self::RedBaron);
                Layout {
                    model: Model::Boxed,
                    screen: (if baron { 520 } else { 580 }, 400),
                    sheets: match self {
                        Self::Battlezone => &bzone::SHEETS,
                        Self::RedBaron => &bzone::BLUE,
                        _ => &[],
                    },
                    ram: if matches!(self, Self::Bradley) { 8 } else { 4 },
                    vectors: (0x20, 0x30),
                    rom: &[(0x30, 0x7F)],
                    mask: 0x7FFF,
                    nmi: true,
                    ticks: if baron { 4 } else { 6 },
                    pokeys: 1,
                    load: if baron { Load::Linear(744) } else { bzone::LOAD },
                }
            }
            Self::BlackWidow => Layout { load: bwidow::CRISP, ..base },
            Self::Gravitar => Layout { screen: (420, 400), ..base },
            Self::SpaceDuel => Layout { screen: (540, 400), ram: 4, rom: &[(0x28, 0xFF)], ..base },
        }
    }
}

/// What the processor is connected to.
pub struct Hw {
    /// The board.
    pub game: Game,
    /// Cycles since the dividers started.
    pub cycle: u64,
    /// The next change of the interrupt line by itself.
    tick_at: u64,
    nmi_pin: bool,
    mask: u16,
    nmi: bool,
    /// The IRQ line, until the program ends it.
    pub irq: bool,
    /// The self-test switch, which holds NMIs back.
    pub self_test: bool,
    /// When the program last held the watchdog off.
    pub kicked: u64,
    /// ROM where the processor has it.
    rom: Vec<u8>,
    /// Work RAM, then vector RAM, and what is added to an address for its place here.
    ram: Vec<u8>,
    vectors: u16,
    pages: [Page; 256],
    /// Where the generator's memory starts.
    vector_base: u16,
    /// The vector generator.
    pub avg: Avg,
    /// The high scores' memory.
    pub earom: Er2055,
    /// The mathbox.
    pub math: Mathbox,
    pokeys: Vec<Pokey>,
    pokeys_at: u64,
    /// The switches, as each board reads them.
    pub ports: [u8; 6],
    /// Which half of a pair of inputs the program selected.
    pub select: u8,
    /// A stick's potentiometers.
    pub stick: [u8; 3],
    /// A button as it was, and what it switches.
    pub latched: (bool, bool),
    /// A dial's counter, and the steps it still turns in this frame.
    pub dial: i32,
    dial_left: i32,
    /// The board's own sound circuits.
    pub sound: Sound,
    /// The next sample's number since power on.
    sample: u64,
    mono: Vec<i16>,
    silent: bool,
}

/// A board's sound circuits beside its POKEYs.
pub enum Sound {
    /// None.
    Plain,
    /// The op-amps of Black Widow, Gravitar and Space Duel, which the POKEYs go through.
    Amps(bwidow::Amps),
    /// Battlezone's engine, shots and explosions.
    Tank(Box<bzone::TankSound>),
    /// Red Baron's dive, gun and crash.
    Plane(Box<bzone::PlaneSound>),
}

impl Hw {
    /// The time on the master clock.
    fn master(&self) -> u64 {
        self.cycle * MASTER
    }

    /// Runs the vector generator up to now.
    #[inline(always)]
    pub fn draw(&mut self) {
        if self.avg.busy() {
            let now = self.master();
            let (rom, ram, pages) = (&self.rom, &self.ram, &self.pages);
            let (base, mask, vectors) = (self.vector_base, self.mask, self.vectors);
            self.avg.run(now, |a| {
                let a = base.wrapping_add(a as u16) & mask;
                if pages[usize::from(a >> 8)] == Page::Vectors {
                    ram[usize::from(a.wrapping_add(vectors))]
                } else {
                    rom[usize::from(a)]
                }
            });
        }
    }

    /// Starts the vector generator.
    pub fn go(&mut self) {
        self.draw();
        self.avg.go(self.cycle * MASTER);
    }

    /// Resets the vector generator.
    pub fn halt(&mut self) {
        self.draw();
        self.avg.reset();
    }

    /// The generator's halt flag on bit 6 and the 3 kHz clock on bit 7, as every board has them.
    pub fn halt_and_clock(&mut self) -> u8 {
        self.draw();
        u8::from(self.avg.done(self.master())) << 6
            | u8::from((self.cycle - START) & 0x100 != 0) << 7
    }

    /// POKEY `n`, up to date.
    pub fn pokey(&mut self, n: usize) -> &mut Pokey {
        self.tick_pokeys();
        &mut self.pokeys[n]
    }

    /// A read of a POKEY's register; 10 is its random number.
    pub fn read_pokey(&mut self, n: usize, a: u16) -> u8 {
        if a & 15 == 10
            && let Some(v) = cab_board::trace::number(self.cycle, self.game.frame_cycles())
        {
            return v;
        }
        self.pokey(n).read(a)
    }

    /// A read of a POKEY whose pot pins have switches on them, which `ALLPOT` gives.
    pub fn read_switched(&mut self, n: usize, a: u16, switches: u8) -> u8 {
        if a & 15 == 8 { self.pokey(n).read_pins(switches) } else { self.read_pokey(n, a) }
    }

    fn tick_pokeys(&mut self) {
        let cycles = (self.cycle - self.pokeys_at) as u32;
        self.pokeys_at = self.cycle;
        for p in &mut self.pokeys {
            p.tick(cycles);
        }
    }

    /// Plays the board's own circuits up to now.
    pub fn play(&mut self) {
        let due = self.cycle * u64::from(RATE) / u64::from(CPU_CLOCK);
        while self.sample < due {
            let v = match &mut self.sound {
                Sound::Tank(s) => s.step(),
                Sound::Plane(s) => s.step(),
                _ => 0.0,
            };
            self.sample += 1;
            if !self.silent {
                self.mono.push((v * 32_767.0).clamp(-32_768.0, 32_767.0) as i16);
            }
        }
    }

    /// What a read of memory gives.
    #[inline(always)]
    fn memory(&self, page: Page, a: u16) -> u8 {
        match page {
            Page::Rom => self.rom[usize::from(a)],
            Page::Ram => self.ram[usize::from(a)],
            _ => self.ram[usize::from(a.wrapping_add(self.vectors))],
        }
    }

    fn read_io(&mut self, a: u16) -> u8 {
        match self.game {
            Game::Tempest => tempest::read(self, a),
            Game::Battlezone | Game::Bradley => bzone::read_tank(self, a),
            Game::RedBaron => bzone::read_plane(self, a),
            Game::BlackWidow | Game::Gravitar => bwidow::read(self, a),
            Game::SpaceDuel => bwidow::read_duel(self, a),
        }
    }

    fn write_io(&mut self, a: u16, v: u8) {
        match self.game {
            Game::Tempest => tempest::write(self, a, v),
            Game::Battlezone | Game::Bradley => bzone::write_tank(self, a, v),
            Game::RedBaron => bzone::write_plane(self, a, v),
            Game::BlackWidow | Game::Gravitar => bwidow::write(self, a, v),
            Game::SpaceDuel => bwidow::write_duel(self, a, v),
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
        if self.nmi {
            self.nmi = false;
            self.tick_at += TICK - NMI_HELD;
            return;
        }
        // The programs read a dial at each interrupt by its low bits: more than 7 steps at once would
        // look like a turn the other way.
        let step = self.dial_left.clamp(-7, 7);
        self.dial += step;
        self.dial_left -= step;
        if self.game == Game::Tempest {
            tempest::turn(self);
        }
        if self.nmi_pin {
            self.nmi = !self.self_test;
            self.tick_at += if self.nmi { NMI_HELD } else { TICK };
        } else {
            self.irq = true;
            self.tick_at += TICK;
        }
    }
}

impl Bus for Hw {
    #[inline(always)]
    fn read(&mut self, address: u16) -> u8 {
        let a = address & self.mask;
        let page = self.pages[usize::from(a >> 8)];
        let v = if page == Page::Io { self.read_io(a) } else { self.memory(page, a) };
        self.tick();
        v
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8) {
        let a = address & self.mask;
        match self.pages[usize::from(a >> 8)] {
            Page::Ram => self.ram[usize::from(a)] = value,
            Page::Vectors => {
                self.draw();
                self.ram[usize::from(a.wrapping_add(self.vectors))] = value;
            }
            Page::Io => self.write_io(a, value),
            Page::Rom => {}
        }
        self.tick();
    }

    #[inline(always)]
    fn nmi(&mut self) -> bool {
        self.nmi
    }

    #[inline(always)]
    fn irq(&mut self) -> bool {
        self.irq
    }

    #[inline(always)]
    fn program(&mut self, address: u16) -> Option<[u8; 3]> {
        let a = address & self.mask;
        if self.pages[usize::from(a >> 8)] != Page::Rom {
            return None;
        }
        self.rom.get(usize::from(a)..usize::from(a) + 3).map(|b| [b[0], b[1], b[2]])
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
        self.tick_at.min(until)
    }

    fn peek(&self, address: u16) -> Option<u8> {
        let a = address & self.mask;
        let page = self.pages[usize::from(a >> 8)];
        (page != Page::Io).then(|| self.memory(page, a))
    }

    fn pass(&mut self, cycles: u64) {
        self.cycle += cycles;
        if self.cycle >= self.tick_at {
            self.interrupt();
        }
    }
}

/// A board.
pub struct AvgBoard {
    set: &'static RomSetDesc,
    config: DriverConfig,
    cpu: Cpu,
    hw: Hw,
    dials: [Dial; 2],
    screen: BeamScreen,
    mixer: AudioMixer,
    coupling: [Coupling; 2],
    frame_cycles: u64,
}

impl AvgBoard {
    /// Builds the board of `roms`' game.
    ///
    /// # Errors
    /// When a ROM region is missing.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let game = match roms.desc.canonical_parent() {
            "tempest" => Game::Tempest,
            "bzone" => Game::Battlezone,
            "bradley" => Game::Bradley,
            "redbaron" => Game::RedBaron,
            "bwidow" => Game::BlackWidow,
            "gravitar" => Game::Gravitar,
            "spacduel" => Game::SpaceDuel,
            other => return Err(format!("no board for {other}")),
        };
        let l = game.layout();
        let mut rom = vec![0; 0x1_0000];
        let main = roms.require_region("maincpu")?;
        let n = main.len().min(rom.len());
        rom[..n].copy_from_slice(&main[..n]);
        match game {
            Game::Tempest => {
                let vectors = roms.require_region("vectorrom")?;
                rom[0x3000..0x3000 + vectors.len()].copy_from_slice(vectors);
                // The last ROM is also where the processor finds its vectors.
                rom.copy_within(0xD000..0xE000, 0xF000);
            }
            Game::RedBaron => {
                if let Some(halves) = roms.region("split") {
                    rom[0x4800..0x5000].copy_from_slice(&halves[..0x800]);
                    rom[0x5800..0x6000].copy_from_slice(&halves[0x800..0x1000]);
                }
            }
            Game::BlackWidow | Game::Gravitar => rom.copy_within(0xE000..0xF000, 0xF000),
            Game::SpaceDuel => {
                for page in 9..16 {
                    rom.copy_within(0x8000..0x9000, page * 0x1000);
                }
            }
            _ => {}
        }
        let mut pages = [Page::Io; 256];
        pages[..usize::from(l.ram)].fill(Page::Ram);
        pages[usize::from(l.vectors.0)..usize::from(l.vectors.1)].fill(Page::Vectors);
        for &(first, last) in l.rom {
            pages[usize::from(first)..=usize::from(last)].fill(Page::Rom);
        }
        let (w, h) = l.screen;
        let (width, height) =
            if game == Game::Tempest { (HEIGHT, HEIGHT * 3 / 4) } else { (WIDTH, HEIGHT) };
        let window = Window { x: 0, y: 0, w: w + 1, h: h + 1 };
        let pokeys = (0..l.pokeys)
            .map(|_| {
                let mut p = Pokey::new();
                p.set_output(CPU_CLOCK, POKEY_STEP, l.load);
                p
            })
            .collect();
        let mut board = Self {
            set: roms.desc,
            config: *config,
            cpu: Cpu::new(Variant::Nmos),
            hw: Hw {
                game,
                cycle: START,
                tick_at: TICK,
                nmi_pin: l.nmi,
                mask: l.mask,
                nmi: false,
                irq: false,
                self_test: false,
                kicked: 0,
                rom,
                ram: vec![0; usize::from(l.ram + l.vectors.1 - l.vectors.0) << 8],
                vectors: (u16::from(l.ram) << 8).wrapping_sub(u16::from(l.vectors.0) << 8),
                pages,
                vector_base: u16::from(l.vectors.0) << 8,
                avg: Avg::new(l.model, roms.require_region("avg_prom")?, w, h),
                earom: Er2055::new(0xFF),
                math: Mathbox::default(),
                pokeys,
                pokeys_at: START,
                ports: [0; 6],
                select: 0,
                stick: [0x80; 3],
                latched: (false, false),
                dial: 0,
                dial_left: 0,
                sound: Sound::Plain,
                sample: 0,
                mono: Vec::with_capacity(2048),
                silent: false,
            },
            dials: Default::default(),
            screen: BeamScreen::new(width, height, window, l.sheets, TONE),
            mixer: AudioMixer::new(RATE),
            coupling: Default::default(),
            frame_cycles: game.frame_cycles(),
        };
        board.reset();
        Ok(board)
    }
}

/// Registry constructor for [`AvgBoard`].
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(AvgBoard::new(roms, config)?))
}

impl ArcadeDriver for AvgBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.set
    }

    fn hardware_summary(&self) -> String {
        let rest = match self.hw.game {
            Game::Tempest => "mathbox and two POKEYs",
            Game::Battlezone | Game::Bradley | Game::RedBaron => {
                "mathbox, POKEY and discrete sound"
            }
            _ => "two POKEYs",
        };
        format!("Atari Analog Vector Generator: 6502 at 1.512 MHz, {rest}")
    }

    fn reset(&mut self) {
        let hw = &mut self.hw;
        hw.ram.fill(0);
        (hw.cycle, hw.tick_at, hw.pokeys_at, hw.sample) = (START, TICK, START, 0);
        (hw.nmi, hw.irq, hw.kicked) = (false, false, 0);
        (hw.select, hw.dial, hw.dial_left) = (0, 0, 0);
        (hw.stick, hw.latched) = ([0x80; 3], (false, false));
        hw.avg.reset();
        hw.avg.set_flip(false, false);
        hw.earom.control(0);
        hw.math = Mathbox::default();
        for p in &mut hw.pokeys {
            p.reset();
            // It starts held in init mode.
            p.write(15, 0);
        }
        hw.sound = match hw.game {
            Game::Tempest => Sound::Plain,
            Game::Battlezone | Game::Bradley => Sound::Tank(Box::new(bzone::TankSound::new())),
            Game::RedBaron => Sound::Plane(Box::new(bzone::PlaneSound::new())),
            g => Sound::Amps(bwidow::Amps::new(g == Game::BlackWidow)),
        };
        self.cpu = Cpu::new(Variant::Nmos);
        self.dials = Default::default();
        self.mixer.reset();
        self.coupling = Default::default();
        self.screen.show(&[]);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let hw = &mut self.hw;
        hw.self_test = input.service_active;
        match hw.game {
            Game::Tempest => {
                hw.dial_left += tempest::set_inputs(hw, &mut self.dials, input, &self.config);
            }
            Game::Battlezone | Game::Bradley | Game::RedBaron => {
                bzone::set_inputs(hw, input, &self.config);
            }
            _ => bwidow::set_inputs(hw, input, &self.config),
        }
        let (_, end) = cab_board::frame::bounds(self.cpu.cycles(), self.frame_cycles);
        hw.mono.clear();
        hw.silent = !render_audio;
        for p in &mut hw.pokeys {
            p.clear_audio();
        }
        mos6502::run("maincpu", &mut self.cpu, hw, end + START);
        hw.draw();
        hw.play();
        hw.tick_pokeys();
        let watched = !matches!(hw.game, Game::BlackWidow | Game::Gravitar | Game::SpaceDuel);
        if watched && hw.cycle - hw.kicked > WATCHDOG {
            hw.kicked = hw.cycle;
            hw.irq = false;
            hw.avg.reset();
            self.cpu.reset();
        }
        if render_audio {
            self.mixer.begin_frame(hw.mono.len());
            match &mut hw.sound {
                Sound::Amps(amps) => {
                    let out = amps.mix(hw.pokeys[0].audio(), hw.pokeys[1].audio());
                    self.mixer.mix_resampled_mono(out, 256);
                }
                sound => {
                    self.mixer.mix_mono(&hw.mono, 256);
                    let heard = match sound {
                        Sound::Tank(s) => s.heard(),
                        _ => true,
                    };
                    for (p, c) in hw.pokeys.iter().zip(&mut self.coupling) {
                        let out = c.pass(p.audio(), POKEY_RATE);
                        self.mixer.mix_resampled_mono(out, if heard { 256 } else { 0 });
                    }
                }
            }
            self.mixer.finish_frame(false);
        }
        if render_video {
            self.screen.show(hw.avg.strokes.whole());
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
        Some(&mut self.hw.ram)
    }

    fn nvram(&self) -> Option<&[u8]> {
        let has = !matches!(self.hw.game, Game::Battlezone | Game::Bradley);
        has.then(|| self.hw.earom.bytes())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.hw.earom.load(data);
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        match self.hw.game {
            Game::Tempest => tempest::hints(),
            g @ (Game::Battlezone | Game::Bradley | Game::RedBaron) => bzone::hints(g),
            g => bwidow::hints(g),
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"AAVB", 1, |io, _| {
            let hw = &mut self.hw;
            self.cpu.state(io);
            hw.cycle.state(io);
            hw.tick_at.state(io);
            hw.nmi.state(io);
            hw.irq.state(io);
            hw.self_test.state(io);
            hw.kicked.state(io);
            hw.ram.state(io);
            hw.avg.state(io);
            hw.earom.state(io);
            hw.math.state(io);
            for p in &mut hw.pokeys {
                p.state(io);
            }
            hw.pokeys_at.state(io);
            hw.select.state(io);
            hw.stick.state(io);
            hw.latched.state(io);
            hw.dial.state(io);
            hw.dial_left.state(io);
            match &mut hw.sound {
                Sound::Plain => {}
                Sound::Amps(s) => s.state(io),
                Sound::Tank(s) => s.state(io),
                Sound::Plane(s) => s.state(io),
            }
            hw.sample.state(io);
            self.dials.state(io);
            self.mixer.state(io);
            self.coupling.state(io);
            self.screen.state(io);
        });
    }
}
