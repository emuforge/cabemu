//! Star Wars and The Empire Strikes Back: a 6809 with a matrix processor and a divider, the colour
//! generator with 256 intensities, and a second 6809 with four POKEYs and a speech chip.
//!
//! Ported from MAME's `src/mame/atari/starwars.cpp` (`BSD-3-Clause`, Steve Baines, Frank
//! Palazzolo). The sound processor runs on its own, and catches up with the first at the
//! cycle where one looks at what the other did.

use std::collections::VecDeque;

use cab_board::beam::{BeamScreen, Window};
use cab_board::gun::AIM_ONE;
use cab_board::slapstic::Slapstic;
use cab_board::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use forge_m6809::{Bus, Cpu};
use forge_pokey::{Load, Pokey};
use forge_riot::Riot;
use forge_state::{StateIo, Stateful};
use forge_tms5220::{CLOCKS_PER_SAMPLE, NoVsm, Tms5220, Variant};

use super::avg::{Avg, Model};
use super::discrete::{Coupling, RATE};
use super::matrix::Matrix;
use super::mc6809::{self, Side};
use super::pad::bit;
use super::{HEIGHT, TONE, WIDTH};

/// The driver id of the board.
pub const DRIVER_ID: &str = "atari_starwars";

/// Both processors' clock: the 12.096 MHz crystal divided by 8.
const CLOCK: u32 = 1_512_000;
/// Master clock cycles in a processor's.
const MASTER: u64 = 8;
/// Cycles between interrupts: the 3 kHz clock divided by 12.
const TICK: u64 = 4096 / 8 * 12;
/// Cycles from power on to a processor's first instruction: its reset vector.
const START: u64 = 4;
/// Cycles in a frame of MAME's screen: six of them.
const FRAME: u64 = TICK * 6;
/// Cycles that the watchdog waits: 128 of the 3 kHz clock.
const WATCHDOG: u64 = 4096 / 8 * 128;
/// Cycles that the converter takes: 64 of its clock, half the processor's, and its start.
const CONVERSION: u64 = 2 * 72;
/// POKEY cycles in one of its samples.
const POKEY_STEP: u32 = 28;
/// More cycles than any instruction of the 6809 takes.
const LONGEST: u64 = 24;
/// A POKEY's output, a fifth of the sound.
const LOAD: Load = Load::Linear(744);

/// The sound processor's side.
struct Audio {
    cycle: u64,
    ram: Vec<u8>,
    /// $4000-$7FFF and $C000-$FFFF.
    rom: Vec<u8>,
    riot: Riot,
    riot_at: u64,
    /// The chip's interrupt line, and the cycle before which it stays so. Derived.
    line: bool,
    line_until: u64,
    pokeys: [Pokey; 4],
    pokeys_at: u64,
    speech: Tms5220,
    speech_at: u64,
    spoken: Vec<i16>,
    /// The two strobes as the program last left them.
    strobes: u8,
    /// The byte that the speech chip last gave.
    answer: u8,
    /// The bytes the two processors leave for each other, and whether they were taken.
    to_sound: u8,
    sound_waits: bool,
    to_main: u8,
    main_waits: bool,
    /// The commands that are still to come, and the cycles that the first processor writes them in.
    coming: VecDeque<(u64, u8)>,
    /// The cycle in which the last command was taken.
    taken_at: u64,
    /// The cycle of the last answer, and what the first processor sees before it.
    answered_at: u64,
    before_answer: (u8, bool),
}

impl Audio {
    fn tick_pokeys(&mut self) {
        let cycles = (self.cycle - self.pokeys_at) as u32;
        self.pokeys_at = self.cycle;
        for p in &mut self.pokeys {
            p.tick(cycles);
        }
    }

    /// Runs the speech chip, on 4/9 of the processor's clock, up to now.
    fn speak(&mut self) {
        let clocks = |cycle: u64| cycle * 4 / 9;
        let n = clocks(self.cycle) - clocks(self.speech_at);
        self.speech_at = self.cycle;
        let spoken = &mut self.spoken;
        self.speech.run(n as u32, &mut NoVsm, |s| spoken.push(s));
    }

    /// What the RIOT's pins read: the speech chip's READY (low), and the two latches' flags.
    fn set_pins(&mut self) {
        self.line_until = 0;
        self.riot.set_port_a_in(
            0x3B | bit(0x04, !self.speech.ready())
                | bit(0x40, self.main_waits)
                | bit(0x80, self.sound_waits),
        );
        self.riot.set_port_b_in(self.answer);
    }

    /// Takes the commands that were written by now.
    #[inline(always)]
    fn arrive(&mut self) {
        while let Some(&(at, v)) = self.coming.front() {
            if at >= self.cycle {
                break;
            }
            self.coming.pop_front();
            self.tick_riot();
            (self.to_sound, self.sound_waits) = (v, true);
            self.set_pins();
        }
    }

    fn forget_messages(&mut self) {
        (self.sound_waits, self.main_waits) = (false, false);
        (self.taken_at, self.answered_at) = (0, 0);
        self.coming.clear();
        self.set_pins();
    }

    /// Whether the last command still waits for the first processor in its cycle `now`: this
    /// processor may have run on to the end of an instruction.
    fn waits(&self, now: u64) -> bool {
        self.sound_waits || self.taken_at > now
    }

    /// The last answer and whether it waits, for the first processor in its cycle `now`.
    fn answer_at(&self, now: u64) -> (u8, bool) {
        if self.answered_at > now { self.before_answer } else { (self.to_main, self.main_waits) }
    }

    fn tick_riot(&mut self) {
        self.riot.tick((self.cycle - self.riot_at) as u32);
        self.riot_at = self.cycle;
    }

    fn read_riot(&mut self, a: u16) -> u8 {
        if a & 0x80 == 0 {
            return self.riot.read_ram(a);
        }
        self.arrive();
        self.speak();
        self.set_pins();
        self.tick_riot();
        self.riot.read_reg(a & 0x1F)
    }

    fn write_riot(&mut self, a: u16, v: u8) {
        if a & 0x80 == 0 {
            self.riot.write_ram(a, v);
            return;
        }
        self.line_until = 0;
        self.tick_riot();
        self.riot.write_reg(a & 0x1F, v);
        let strobes = self.riot.port_a_pins() & 3;
        let fell = self.strobes & !strobes;
        self.strobes = strobes;
        if fell != 0 {
            self.speak();
            if fell & 1 != 0 {
                self.speech.write(self.riot.port_b_pins());
            }
            if fell & 2 != 0 {
                self.answer = self.speech.read();
            }
        }
    }

    fn at(&self, a: u16) -> Option<u8> {
        Some(match a {
            0x2000..0x2800 => self.ram[usize::from(a & 0x7FF)],
            0x4000..0x8000 => self.rom[usize::from(a & 0x3FFF)],
            0xC000.. => self.rom[0x4000 | usize::from(a & 0x3FFF)],
            _ => return None,
        })
    }
}

impl Bus for Audio {
    #[inline(always)]
    fn read(&mut self, a: u16) -> u8 {
        let v = match self.at(a) {
            Some(v) => v,
            None => match a {
                0x0800..0x1000 => {
                    self.arrive();
                    if self.sound_waits {
                        (self.sound_waits, self.taken_at) = (false, self.cycle);
                    }
                    self.set_pins();
                    self.to_sound
                }
                0x1000..0x10A0 => self.read_riot(a),
                _ => 0,
            },
        };
        self.cycle += 1;
        v
    }

    #[inline(always)]
    fn write(&mut self, a: u16, v: u8) {
        match a {
            0x2000..0x2800 => self.ram[usize::from(a & 0x7FF)] = v,
            0x0000..0x0800 => {
                self.before_answer = (self.to_main, self.main_waits);
                (self.to_main, self.main_waits, self.answered_at) = (v, true, self.cycle);
                self.set_pins();
            }
            0x1000..0x10A0 => self.write_riot(a, v),
            0x1800..0x1840 => {
                self.tick_pokeys();
                let register = (a & 0x20) >> 2 | a & 7;
                self.pokeys[usize::from(a >> 3 & 3)].write(register, v);
            }
            _ => {}
        }
        self.cycle += 1;
    }

    #[inline(always)]
    fn idle(&mut self, cycles: u32) {
        self.cycle += u64::from(cycles);
    }
}

impl Side for Audio {
    fn now(&self) -> u64 {
        self.cycle
    }

    #[inline(always)]
    fn irq(&mut self) -> bool {
        if self.cycle >= self.line_until {
            self.arrive();
            self.tick_riot();
            self.line = self.riot.irq();
            let command = self.coming.front().map_or(u64::MAX, |c| c.0 + 1);
            self.line_until = command.min(self.cycle + u64::from(self.riot.clocks_to_underflow()));
        }
        self.line
    }

    fn quiet_until(&self, _until: u64) -> u64 {
        self.cycle
    }

    fn pass(&mut self, cycles: u64) {
        self.cycle += cycles;
    }
}

/// The first processor's side.
struct Main {
    cycle: u64,
    tick_at: u64,
    irq: bool,
    kicked: u64,
    /// $0000-$2FFF (lists for the generator first), $4800-$4FFF, then the matrix processor's
    /// $5000-$5FFF.
    ram: Vec<u8>,
    /// $6000-$FFFF twice: with each of the banks.
    rom: Vec<u8>,
    bank: usize,
    vector_rom: Vec<u8>,
    /// The Empire Strikes Back's $8000-$9FFF: the four banks, and the chip that chooses.
    guarded: Option<(Vec<u8>, Slapstic)>,
    /// The address after the program's last byte, until the next access.
    next: Option<u16>,
    avg: Avg,
    matrix: Matrix,
    /// The generator's time when the matrix processor is done.
    matrix_until: u64,
    /// The yoke's two potentiometers, and the conversion that runs: what it gives, and when.
    yoke: [u8; 2],
    converted: u8,
    converting: u8,
    converted_at: u64,
    nvram: Vec<u8>,
    stored: Vec<u8>,
    audio_cpu: Cpu,
    audio: Audio,
    /// IN0, IN1 and the two switch banks.
    ports: [u8; 4],
}

/// Where the parts of [`Main::ram`] start.
const HIGH: usize = 0x3000;
const MATRIX: usize = HIGH + 0x800;

impl Main {
    #[inline(always)]
    fn draw(&mut self) {
        if self.avg.busy() {
            let (ram, rom) = (&self.ram, &self.vector_rom);
            self.avg.run(self.cycle * MASTER, |a| {
                let a = a as usize & 0x3FFF;
                if a < HIGH { ram[a] } else { rom[a & 0xFFF] }
            });
        }
    }

    /// Runs the sound processor up to now, and to the end of its instruction.
    fn catch_up(&mut self) {
        mc6809::run("audiocpu", &mut self.audio_cpu, &mut self.audio, self.cycle);
        self.audio.arrive();
    }

    /// Runs the sound processor to within an instruction of now: never past a command that is
    /// written now.
    fn catch_up_nearly(&mut self) {
        let until = self.cycle.saturating_sub(LONGEST);
        mc6809::run("audiocpu", &mut self.audio_cpu, &mut self.audio, until);
    }

    #[inline(always)]
    fn at(&self, a: u16) -> Option<u8> {
        let at = usize::from(a);
        Some(match a {
            0x6000.. => match &self.guarded {
                Some((rom, chip)) if a & 0xE000 == 0x8000 => rom[chip.bank() << 13 | at & 0x1FFF],
                _ => self.rom[self.bank | at],
            },
            0x0000..0x3000 => self.ram[at],
            0x4800..0x6000 => self.ram[at - 0x1800],
            0x3000..0x4000 => self.vector_rom[at & 0xFFF],
            _ => return None,
        })
    }

    /// Shows the slapstic an access.
    #[inline(always)]
    fn guard(&mut self, a: u16) {
        if let Some((_, chip)) = &mut self.guarded {
            self.next = None;
            // At rest, it only wakes on the first address of its ROM.
            if chip.listens() || a == 0x8000 {
                chip.access(u32::from(a & 0x1FFF), a & 0xE000 == 0x8000);
            }
        }
    }

    fn read_io(&mut self, a: u16) -> u8 {
        match a {
            0x4300..=0x431F => self.ports[0],
            0x4320..=0x433F => {
                self.draw();
                let now = self.cycle * MASTER;
                // A run that ends with the read's own cycle is still seen: data has to stand
                // before the cycle's end (MC6809E data sheet, read data setup time).
                self.ports[1] | bit(0x40, self.avg.done(now)) | bit(0x80, now <= self.matrix_until)
            }
            0x4340..=0x435F => self.ports[2],
            0x4360..=0x437F => self.ports[3],
            0x4380..=0x439F => {
                if self.cycle >= self.converted_at {
                    self.converted = self.converting;
                }
                self.converted
            }
            0x4400 => {
                self.catch_up();
                let (answer, _) = self.audio.answer_at(self.cycle);
                if self.audio.answered_at <= self.cycle {
                    self.audio.main_waits = false;
                    self.audio.set_pins();
                }
                answer
            }
            0x4401 => {
                self.catch_up();
                let (_, answered) = self.audio.answer_at(self.cycle);
                bit(0x80, self.audio.waits(self.cycle)) | bit(0x40, answered)
            }
            0x4500..=0x45FF => self.nvram[usize::from(a & 0xFF)],
            0x4700 => (self.matrix.quotient() >> 8) as u8,
            0x4701 => self.matrix.quotient() as u8,
            0x4703 => cab_board::trace::number(self.cycle, FRAME)
                .unwrap_or_else(|| self.matrix.random(self.cycle)),
            _ => 0,
        }
    }

    fn write_io(&mut self, a: u16, v: u8) {
        match a {
            0x4400 => {
                self.catch_up_nearly();
                self.audio.coming.push_back((self.cycle, v));
                self.audio.line_until = 0;
            }
            0x4500..=0x45FF => self.nvram[usize::from(a & 0xFF)] = v & 0xF,
            0x4600..=0x461F => {
                self.draw();
                self.avg.go(self.cycle * MASTER);
            }
            0x4620..=0x463F => {
                self.draw();
                self.avg.reset();
            }
            0x4640..=0x465F => self.kicked = self.cycle,
            0x4660..=0x467F => self.irq = false,
            0x4680..=0x469F => match a & 7 {
                4 => self.bank = usize::from(v >> 7) << 16,
                5 if v & 0x80 == 0 => self.matrix.clear_random(self.cycle),
                7 if v & 0x80 == 0 => self.nvram.copy_from_slice(&self.stored),
                _ => {}
            },
            0x46A0..=0x46BF => self.stored.copy_from_slice(&self.nvram),
            0x46C0..=0x46C3 => {
                if self.cycle >= self.converted_at {
                    self.converted = self.converting;
                }
                self.converting = self.yoke.get(usize::from(a & 3)).copied().unwrap_or(0);
                self.converted_at = self.cycle + CONVERSION;
            }
            0x46E0 => {
                self.catch_up();
                self.audio.forget_messages();
                self.audio_cpu.reset(&mut self.audio);
            }
            0x4700 => {
                let cycles = self.matrix.run(v, &mut self.ram[MATRIX..]);
                self.matrix_until = self.cycle * MASTER + cycles;
            }
            0x4701..=0x4707 => self.matrix.write(a & 7, v),
            _ => {}
        }
    }

    #[inline(always)]
    fn tick(&mut self, cycles: u64) {
        self.cycle += cycles;
        if self.cycle >= self.tick_at {
            self.tick_at += TICK;
            self.irq = true;
        }
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, a: u16) -> u8 {
        let v = match self.at(a) {
            Some(v) => v,
            None => self.read_io(a),
        };
        self.guard(a);
        self.tick(1);
        v
    }

    #[inline(always)]
    fn write(&mut self, a: u16, v: u8) {
        match a {
            0x0000..0x3000 => {
                self.draw();
                self.ram[usize::from(a)] = v;
            }
            0x4800..0x6000 => self.ram[usize::from(a) - 0x1800] = v,
            0x4000..0x4800 => self.write_io(a, v),
            _ => {}
        }
        self.guard(a);
        self.tick(1);
    }

    #[inline(always)]
    fn fetch(&mut self, a: u16) -> u8 {
        let v = self.read(a);
        if self.guarded.is_some() {
            self.next = Some(a.wrapping_add(1));
        }
        v
    }

    #[inline(always)]
    fn idle(&mut self, cycles: u32) {
        if self.guarded.is_some() {
            // A cycle in which the processor has nothing to fetch yet still reads the next byte
            // of the program, and those after it put $FFFF on the bus (the data sheet's cycle by
            // cycle tables). The program chooses banks with both.
            let next = self.next.unwrap_or(0xFFFF);
            self.guard(next);
            if cycles > 1 {
                self.guard(0xFFFF);
            }
        }
        self.tick(u64::from(cycles));
    }

    fn read_is_pure(&self, a: u16) -> bool {
        !(0x4000..0x4800).contains(&a)
            && self.guarded.as_ref().is_none_or(|(_, c)| a & 0xE000 != 0x8000 && !c.listens())
    }
}

impl Side for Main {
    fn now(&self) -> u64 {
        self.cycle
    }

    #[inline(always)]
    fn irq(&mut self) -> bool {
        self.irq
    }

    fn quiet_until(&self, until: u64) -> u64 {
        self.tick_at.min(until)
    }

    fn pass(&mut self, cycles: u64) {
        self.tick(cycles);
    }
}

/// The yoke as its operator would move it after power on. The programs learn how far the
/// potentiometers go from what they have seen, and until then the sight is off the middle.
fn tried(frame: u64) -> u8 {
    match frame {
        150..225 => 0x00,
        225..305 => 0xFF,
        _ => 0x80,
    }
}

/// Where the yoke is when the mouse or a finger aims, so that the sight is drawn under it: the
/// programs put it a little below the middle for a yoke at rest, and spread it differently
/// across and down. `None` when a stick aims.
fn under_pointer(input: &FrameInput) -> Option<(i32, i32)> {
    let (p, gun) = (&input.pointer, &input.guns[0]);
    let one = |v: f32| (f64::from(v.clamp(0.0, 1.0)) * f64::from(AIM_ONE)).round() as i32;
    let pointed = p.on_screen && (one(p.x), one(p.y)) == (gun.x, gun.y);
    let yoke = |v: i32, from: i64, whole: i64| {
        ((i64::from(v) * 1000 - i64::from(AIM_ONE) * from) / whole) as i32
    };
    pointed.then(|| (yoke(gun.x, -16, 1046), yoke(gun.y, 116, 930)))
}

/// The board.
pub struct StarWarsBoard {
    set: &'static RomSetDesc,
    config: DriverConfig,
    cpu: Cpu,
    main: Main,
    /// How far the D-pad holds the yoke from its middle, across and down.
    held: [i32; 2],
    /// Whether the yoke was moved since power on.
    moved: bool,
    screen: BeamScreen,
    mixer: AudioMixer,
    coupling: [Coupling; 5],
    frames: u64,
}

impl StarWarsBoard {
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
        let empire = roms.desc.shortname.starts_with("esb");
        let paged = sized("paged", 0x4000)?;
        let fixed = sized("maincpu", 0xC000)?;
        let mut rom = vec![0; 0x2_0000];
        for bank in 0..2 {
            let to = &mut rom[bank << 16..(bank + 1) << 16];
            to[0x6000..0x8000].copy_from_slice(&paged[bank * 0x2000..(bank + 1) * 0x2000]);
            if empire {
                for chip in 0..3 {
                    let from = chip * 0x4000 + bank * 0x2000;
                    to[0xA000 + chip * 0x2000..0xC000 + chip * 0x2000]
                        .copy_from_slice(&fixed[from..from + 0x2000]);
                }
            } else {
                to[0x8000..].copy_from_slice(&fixed[..0x8000]);
            }
        }
        let sound = sized("audiocpu", 0x8000)?;
        let chips = if empire { [0, 0x4000, 0x2000, 0x6000] } else { [0, 0x2000, 0, 0x2000] };
        let audio = Audio {
            cycle: 0,
            ram: vec![0; 0x800],
            rom: chips.iter().flat_map(|&c| sound[c..c + 0x2000].iter().copied()).collect(),
            riot: Riot::new(),
            riot_at: 0,
            line: false,
            line_until: 0,
            pokeys: std::array::from_fn(|_| {
                let mut p = Pokey::new();
                p.set_output(CLOCK, POKEY_STEP, LOAD);
                p
            }),
            pokeys_at: 0,
            speech: Tms5220::new(Variant::Tms5220),
            speech_at: 0,
            spoken: Vec::new(),
            strobes: 3,
            answer: 0xFF,
            to_sound: 0,
            sound_waits: false,
            to_main: 0,
            main_waits: false,
            coming: VecDeque::new(),
            taken_at: 0,
            answered_at: 0,
            before_answer: (0, false),
        };
        let main = Main {
            cycle: 0,
            tick_at: TICK,
            irq: false,
            kicked: 0,
            ram: vec![0; MATRIX + 0x1000],
            rom,
            bank: 0,
            vector_rom: sized("vectorrom", 0x1000)?,
            guarded: if empire {
                Some((sized("slapstic", 0x8000)?, Slapstic::new(101)))
            } else {
                None
            },
            next: None,
            avg: Avg::new(Model::StarWars, roms.require_region("avg_prom")?, 250, 280),
            matrix: Matrix::new(roms.require_region("matrix")?),
            matrix_until: 0,
            yoke: [0x80; 2],
            converted: 0,
            converting: 0,
            converted_at: 0,
            nvram: vec![0xF; 0x100],
            stored: vec![0xF; 0x100],
            audio_cpu: Cpu::new(),
            audio,
            ports: [0; 4],
        };
        let window = Window { x: 0, y: 0, w: 251, h: 281 };
        let mut board = Self {
            set: roms.desc,
            config: *config,
            cpu: Cpu::new(),
            main,
            held: [0; 2],
            moved: false,
            screen: BeamScreen::new(WIDTH, HEIGHT, window, &[], TONE),
            mixer: AudioMixer::new(RATE),
            coupling: Default::default(),
            frames: 0,
        };
        board.reset();
        Ok(board)
    }

    fn set_inputs(&mut self, input: &FrameInput) {
        let pad = &input.pads[0];
        let has = |b: u16| pad.has(b);
        let gun = &input.guns[0];
        // The yoke's handles have a trigger and a thumb button each, which all fire.
        let right = gun.fire || has(ArcadePad::START);
        let left = gun.second;
        let (thumb, other) = (
            has(ArcadePad::BTN3) || has(ArcadePad::BTN5),
            has(ArcadePad::BTN4) || has(ArcadePad::BTN6),
        );
        let m = &mut self.main;
        m.ports[0] = 0x0C
            | bit(0x01, !input.pads[1].has(ArcadePad::COIN))
            | bit(0x02, !has(ArcadePad::COIN))
            | bit(0x10, !input.service_active)
            | bit(0x40, !thumb)
            | bit(0x80, !left);
        m.ports[1] = 0x04 | bit(0x10, !other) | bit(0x20, !right);
        let empire = m.guarded.is_some();
        m.ports[2] = match input.dip_a {
            0 if empire => 0xF3,
            0 => 0x98,
            v => v,
        };
        m.ports[3] = match input.dip_b {
            0 if self.config.free_play => 0x00,
            0 => 0x02,
            v => v,
        };
        // The D-pad pushes the yoke at a hand's speed, and it springs back.
        let aim = under_pointer(input).unwrap_or((gun.x, gun.y));
        let ways =
            [(ArcadePad::LEFT, ArcadePad::RIGHT, aim.0), (ArcadePad::UP, ArcadePad::DOWN, aim.1)];
        for (held, (less, more, aim), pin) in
            self.held.iter_mut().zip(ways).zip([1, 0]).map(|((h, w), p)| (h, w, p))
        {
            let goal = (i32::from(has(more)) - i32::from(has(less))) * (AIM_ONE / 2);
            let step = if goal == 0 { AIM_ONE / 8 } else { AIM_ONE / 24 };
            *held += (goal - *held).clamp(-step, step);
            let at = (aim + *held).clamp(0, AIM_ONE);
            // Pushed forward, the yoke gives 255 and the sight rises.
            let at = if pin == 0 { AIM_ONE - at } else { at };
            m.yoke[pin] = (at * 256 / AIM_ONE).min(255) as u8;
        }
        self.moved |= m.yoke != [0x80; 2] || cab_board::trace::comparing();
        if !self.moved {
            m.yoke = [tried(self.frames); 2];
        }
    }
}

/// Registry constructor for [`StarWarsBoard`].
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(StarWarsBoard::new(roms, config)?))
}

impl ArcadeDriver for StarWarsBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.set
    }

    fn hardware_summary(&self) -> String {
        "Atari Analog Vector Generator: two 6809s at 1.512 MHz, matrix processor, four POKEYs, \
         TMS5220"
            .to_owned()
    }

    fn reset(&mut self) {
        let m = &mut self.main;
        (m.tick_at, m.irq, m.kicked) = (TICK, false, 0);
        m.ram.fill(0);
        (m.bank, m.matrix_until) = (0, 0);
        (m.converted, m.converting, m.converted_at) = (0xFF, 0xFF, 0);
        if let Some((_, chip)) = &mut m.guarded {
            chip.reset();
        }
        m.avg.reset();
        m.matrix.reset();
        m.nvram.copy_from_slice(&m.stored);
        let a = &mut m.audio;
        (a.riot_at, a.pokeys_at, a.speech_at) = (START, START, START);
        a.ram.fill(0);
        a.riot = Riot::new();
        a.speech.reset();
        a.spoken.clear();
        (a.strobes, a.answer) = (3, 0xFF);
        (a.to_sound, a.to_main) = (0, 0);
        a.forget_messages();
        for p in &mut a.pokeys {
            p.reset();
            // It starts held in init mode.
            p.write(15, 0);
        }
        a.set_pins();
        m.audio_cpu = Cpu::new();
        m.audio_cpu.reset(&mut m.audio);
        m.audio.cycle = START;
        self.cpu = Cpu::new();
        self.cpu.reset(m);
        m.cycle = START;
        self.held = [0; 2];
        self.moved = false;
        self.mixer.reset();
        self.coupling = Default::default();
        self.screen.show(&[]);
        self.frames = 0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let m = &mut self.main;
        for p in &mut m.audio.pokeys {
            p.clear_audio();
        }
        m.audio.spoken.clear();
        self.set_inputs(input);
        let m = &mut self.main;
        self.frames += 1;
        mc6809::run("maincpu", &mut self.cpu, m, self.frames * FRAME);
        m.draw();
        m.catch_up();
        m.audio.tick_pokeys();
        m.audio.speak();
        if m.cycle - m.kicked > WATCHDOG {
            m.kicked = m.cycle;
            m.irq = false;
            m.bank = 0;
            m.avg.reset();
            self.cpu.reset(m);
        }
        if render_audio {
            let samples = |frame: u64| frame * FRAME * u64::from(RATE) / u64::from(CLOCK);
            self.mixer.begin_frame((samples(self.frames) - samples(self.frames - 1)) as usize);
            let [c0, c1, c2, c3, voice] = &mut self.coupling;
            let rate = f64::from(CLOCK) / f64::from(POKEY_STEP);
            for (p, c) in m.audio.pokeys.iter().zip([c0, c1, c2, c3]) {
                self.mixer.mix_resampled_mono(c.pass(p.audio(), rate), 51);
            }
            let rate = f64::from(CLOCK) * 4.0 / 9.0 / f64::from(CLOCKS_PER_SAMPLE);
            self.mixer.mix_resampled_mono(voice.pass(&m.audio.spoken, rate), 128);
            self.mixer.finish_frame(false);
        }
        if render_video {
            self.screen.show(m.avg.strokes.whole());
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
        Some(&mut self.main.ram)
    }

    /// The chip's RAM, which it stores as the power goes.
    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.main.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let m = &mut self.main;
        for (to, from) in m.stored.iter_mut().zip(data) {
            *to = from & 0xF;
        }
        m.nvram.copy_from_slice(&m.stored);
    }

    /// The yoke is aimed as a gun is: where the stick, the mouse or a finger points.
    fn light_guns(&self) -> usize {
        1
    }

    fn game_draws_sights(&self) -> bool {
        true
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        vec![
            ("Left stick, D-pad, mouse", "aim (where it points)"),
            ("A or R2", "fire, start"),
            ("B or L2", "fire"),
        ]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ASWB", 2, |io, version| {
            let m = &mut self.main;
            self.cpu.state(io);
            m.cycle.state(io);
            m.tick_at.state(io);
            m.irq.state(io);
            m.kicked.state(io);
            m.ram.state(io);
            m.bank.state(io);
            if let Some((_, chip)) = &mut m.guarded {
                chip.state(io);
            }
            m.avg.state(io);
            m.matrix.state(io);
            m.matrix_until.state(io);
            m.next.state(io);
            m.yoke.state(io);
            m.ports.state(io);
            m.converted.state(io);
            m.converting.state(io);
            m.converted_at.state(io);
            m.nvram.state(io);
            m.stored.state(io);
            m.audio_cpu.state(io);
            let a = &mut m.audio;
            a.cycle.state(io);
            a.ram.state(io);
            a.riot.state(io);
            a.riot_at.state(io);
            a.pokeys.state(io);
            a.pokeys_at.state(io);
            a.speech.state(io);
            a.speech_at.state(io);
            a.strobes.state(io);
            a.answer.state(io);
            a.to_sound.state(io);
            a.sound_waits.state(io);
            a.to_main.state(io);
            a.main_waits.state(io);
            if version >= 2 {
                a.coming.state(io);
                a.taken_at.state(io);
                a.answered_at.state(io);
                a.before_answer.state(io);
            }
            self.held.state(io);
            self.moved.state(io);
            self.mixer.state(io);
            self.coupling.state(io);
            self.screen.state(io);
            self.frames.state(io);
            if io.loading() {
                m.bank &= 0x1_0000;
                m.audio.line_until = 0;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::empty_set;
    use super::*;

    #[test]
    fn the_first_processor_never_sees_what_the_sound_processor_does_later() {
        let mut board =
            StarWarsBoard::new(&empty_set("starwars"), &DriverConfig::default()).expect("a board");
        // LDA $0800, STA $0000, BRA to itself.
        let program = [0xB6, 0x08, 0x00, 0xB7, 0x00, 0x00, 0x20, 0xFE];
        let rom = &mut board.main.audio.rom;
        rom[0x4000..0x4008].copy_from_slice(&program);
        rom[0x7FFE..].copy_from_slice(&[0xC0, 0x00]);
        board.reset();
        let m = &mut board.main;
        m.cycle = 6;
        m.write_io(0x4400, 0x55);
        // The load reads in its fifth cycle, 8, and the store writes in its own, 13.
        for (cycle, flags) in [(7, 0x80), (8, 0x00), (12, 0x00), (13, 0x40)] {
            m.cycle = cycle;
            assert_eq!(m.read_io(0x4401), flags, "cycle {cycle}");
        }
        assert_eq!(m.read_io(0x4400), 0x55);
        assert_eq!(m.read_io(0x4401), 0x00);
    }

    #[test]
    fn a_command_written_after_the_sound_processor_looked_stays() {
        let mut board =
            StarWarsBoard::new(&empty_set("starwars"), &DriverConfig::default()).expect("a board");
        let rom = &mut board.main.audio.rom;
        rom[0x4000..0x4005].copy_from_slice(&[0xB6, 0x08, 0x00, 0x20, 0xFE]);
        rom[0x7FFE..].copy_from_slice(&[0xC0, 0x00]);
        board.reset();
        let m = &mut board.main;
        m.cycle = 9;
        m.write_io(0x4400, 0x55);
        m.cycle = 60;
        assert_eq!(m.read_io(0x4401), 0x80);
    }
}
