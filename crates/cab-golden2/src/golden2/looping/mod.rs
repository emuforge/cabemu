//! Venture Line's Looping.
//!
//! Port of MAME 0.289's `src/mame/videogames/looping.cpp` by Phil Stroffolino (BSD-3-Clause). A
//! TMS9995 at 12 MHz, 32x28 characters in columns that scroll with a colour each, sixteen sprites, and
//! a COP420 that answers some addresses. A TMS9980A plays an AY-3-8910 and a TMS5220.

mod cop420;
mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use cop420::Pins;
use forge_state::{StateIo, Stateful};
use forge_tms5220::{NoVsm, Tms5220, Variant as Speech};
use forge_tms9900::{Bus, Cpu, NONE, Variant};
pub use roms::ROM_SETS;

use crate::kit::canvas::{Canvas, Piece};
use crate::kit::chips::{Ay, Level};
use crate::kit::gfx::{decode, dots, lines, rgb332};
use crate::kit::{Board, Rgba, Screen, Shell, region, region_in};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ControlHint, DriverConfig, FrameInput, state_all};

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "looping", family_name: "Venture Line Looping", create };

/// Cycles in a frame, 264 lines of 384 dots: of the TMS9995, at 3 MHz, and the TMS9980A, at 2 MHz.
const FRAME: u64 = 49_500;
const SOUND_FRAME: u64 = 33_000;
/// The COP420's instructions a second, against the TMS9995's cycles.
const COP: u64 = 46_875;
const CLOCK: u64 = 3_000_000;
/// The speech chip's clock and the sound board's.
const SPEECH: u64 = 640_000;
const SOUND: u64 = 2_000_000;

struct SoundBoard {
    rom: Box<[u8; 0x3800]>,
    ram: Box<[u8; 0x400]>,
    command: u8,
    waits: bool,
    /// The latches' outputs, with the gates of the music and the speech in the second one.
    latches: [u8; 2],
    ay: Ay,
    tms: Tms5220,
    tms_at: u64,
    voice: Vec<i16>,
    dac: Level,
}

impl SoundBoard {
    fn speak_to(&mut self, at: u64) {
        let until = at * SPEECH / SOUND;
        let on = self.latches[1] & 2 != 0;
        let voice = &mut self.voice;
        self.tms.run((until - self.tms_at) as u32, &mut NoVsm, |v| {
            voice.push(if on { v } else { 0 });
        });
        self.tms_at = until;
    }
}

impl Bus for SoundBoard {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0..0x3800 => self.rom[usize::from(address)],
            0x3800..0x3C00 => self.ram[usize::from(address & 0x3FF)],
            0x3C00..0x3D00 if address & 0xB == 0 => {
                if self.ay.latched() == 14 {
                    self.command
                } else {
                    self.ay.read()
                }
            }
            0x3E00..0x3F00 if address & 0xB == 2 => {
                self.speak_to(at);
                self.tms.read()
            }
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x3800..0x3C00 => self.ram[usize::from(address & 0x3FF)] = value,
            0x3C00..0x3D00 if address & 0xB == 0 => self.ay.address(value),
            0x3C00..0x3D00 if address & 0xB == 2 => {
                // The gate is the mixer's, which is too coarse to follow inside a frame.
                self.ay.write(value, at);
            }
            0x3E00..0x3F00 if address & 0xB == 0 => {
                self.speak_to(at);
                self.tms.write(value);
            }
            _ => {}
        }
    }

    fn bit_in(&mut self, _bit: u16, _at: u64) -> bool {
        false
    }

    fn bit_out(&mut self, bit: u16, value: bool, at: u64) {
        let n = usize::from(bit >> 3);
        let Some(latch) = self.latches.get_mut(n) else { return };
        let (was, mask) = (*latch, 1 << (bit & 7));
        *latch = if value { was | mask } else { was & !mask };
        let now = *latch;
        if n == 0 {
            // Its first output acknowledges the command as it falls.
            self.waits &= was & !now & 1 == 0;
            let low = |bit: u8| i32::from(now >> bit & 1 == 0);
            self.dac.set((low(2) * 2 + low(3)) * low(7) * 8_192, at);
        } else if (was ^ now) & 2 != 0 {
            self.latches[1] = was;
            self.speak_to(at);
            self.latches[1] = now;
        }
    }

    fn level(&mut self, at: u64) -> u8 {
        if self.waits {
            return 2;
        }
        self.speak_to(at);
        if self.tms.irq() { 4 } else { NONE }
    }
}

/// What the COP420 is connected to.
struct Answers {
    /// The last address that was read, inverted, and the answer.
    asked: u16,
    answer: u8,
    l: u8,
    d: u8,
}

impl Pins for Answers {
    fn g(&mut self) -> u8 {
        (self.asked >> 3 & 1) as u8
    }

    fn inputs(&mut self) -> u8 {
        let a = self.asked as u8;
        (a >> 4 & 1) << 3 | (a >> 2 & 1) << 2 | (a >> 1 & 1) << 1
    }

    fn d(&mut self, value: u8) {
        if value & !self.d & 2 != 0 {
            self.answer = self.l;
        }
        self.d = value;
    }

    fn l(&mut self, value: u8) {
        self.l = value;
    }
}

struct Main {
    rom: Box<[u8; 0x8000]>,
    ram: Box<[u8; 0x1000]>,
    video: Box<[u8; 0x400]>,
    /// Columns at 0, sprites at 0x40.
    objects: [u8; 0x100],
    ports: [u8; 3],
    latches: [bool; 8],
    turned: (bool, bool),
    irqs: bool,
    irq: bool,
    cop: cop420::Cpu,
    answers: Answers,
    sound_cpu: Cpu,
    sound: SoundBoard,
}

impl Main {
    fn sound_to(&mut self, at: u64) {
        let at = at * SOUND / CLOCK;
        self.sound_cpu.run(&mut self.sound, at);
    }
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match a {
            0..0x7000 => self.rom[a],
            0x7000..0x8000 => {
                self.cop.run(&mut self.answers, at * COP / CLOCK);
                self.answers.asked = !(address & 0xFFF);
                self.answers.answer
            }
            0x9000..0x9400 => self.video[a & 0x3FF],
            0x9800..0xA000 => self.objects[a & 0xFF],
            0xE000..0xF000 => self.ram[a & 0xFFF],
            0xF800..0xFC00 => self.ports.get(a & 3).copied().unwrap_or(0xFF),
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match a {
            0x9000..0x9400 => self.video[a & 0x3FF] = value,
            0x9800..0xA000 => self.objects[a & 0xFF] = value,
            0xB000..0xB800 => match a & 7 {
                1 => self.irqs = value & 1 == 0,
                6 => self.turned.0 = value & 1 == 0,
                7 => self.turned.1 = value & 1 == 0,
                _ => {}
            },
            0xE000..0xF000 => self.ram[a & 0xFFF] = value,
            0xF800..0xFC00 if a & 3 == 1 => {
                self.sound_to(at);
                (self.sound.command, self.sound.waits) = (value, true);
            }
            _ => {}
        }
    }

    fn bit_in(&mut self, _bit: u16, _at: u64) -> bool {
        false
    }

    fn bit_out(&mut self, bit: u16, value: bool, _at: u64) {
        if let 0x400..0x408 = bit {
            let n = usize::from(bit & 7);
            let was = std::mem::replace(&mut self.latches[n], value);
            self.irq &= !(n == 6 && was && !value);
        }
    }

    fn level(&mut self, _at: u64) -> u8 {
        if self.irq { 1 } else { NONE }
    }

    fn next_level(&mut self, _at: u64) -> u64 {
        u64::MAX
    }
}

struct Looping {
    cpu: Cpu,
    main: Main,
    characters: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    colours: Vec<Rgba>,
    speed: u64,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut rom: Box<[u8; 0x8000]> = region_in(set, "maincpu")?;
    // The processor's lines go to the ROMs the other way round.
    rom.iter_mut().for_each(|v| *v = v.reverse_bits());
    let gfx = region(set, "gfx")?;
    let planes = [0x4000, 0];
    let mut board = Looping {
        cpu: Cpu::new(Variant::Tms9995),
        main: Main {
            rom,
            ram: Box::new([0; 0x1000]),
            video: Box::new([0; 0x400]),
            objects: [0; 0x100],
            ports: [0xFF; 3],
            latches: [false; 8],
            turned: (false, false),
            irqs: true,
            irq: false,
            cop: cop420::Cpu::new(region_in(set, "mcu")?),
            answers: Answers { asked: 0xFFFF, answer: 0xFF, l: 0xFF, d: 0 },
            sound_cpu: Cpu::new(Variant::Tms9980a),
            sound: SoundBoard {
                rom: region_in(set, "audiocpu")?,
                ram: Box::new([0; 0x400]),
                command: 0,
                waits: false,
                latches: [0; 2],
                ay: Ay::ay38910(),
                tms: Tms5220::new(Speech::Tms5220),
                tms_at: 0,
                voice: Vec::new(),
                dac: Level::new(41),
            },
        },
        characters: decode(gfx, 256, &planes, &dots(&[0], 8), &lines(&[0], 8), 64),
        sprites: decode(gfx, 64, &planes, &dots(&[0, 8], 8), &lines(&[0, 16], 8), 256),
        colours: region(set, "proms")?.iter().map(|&v| rgb332(v, [79, 168])).collect(),
        speed: 100,
    };
    board.reset();
    let tags = ["P1", "P2", "DSW"];
    Shell::boxed(set, config, include_str!("ports.tsv"), &tags, board)
}

impl Looping {
    fn draw(&self, screen: &mut Screen<'_>) {
        let m = &self.main;
        let mut c = Canvas::new(0);
        for at in 0..0x400 {
            let x = at % 32;
            let p = Piece {
                dots: &self.characters[usize::from(m.video[at])],
                width: 8,
                pens: u16::from(m.objects[x * 2 + 1] & 7) << 2,
                turned: (false, false),
            };
            let y = (at / 32) as i32 * 8 - i32::from(m.objects[x * 2]);
            c.tile(&p, (x as i32 * 8, y), m.turned, |_| false);
        }
        for s in m.objects[0x40..0x80].as_chunks::<4>().0 {
            let [y, code, colour, x] = *s;
            let p = Piece {
                dots: &self.sprites[usize::from(code & 0x3F)],
                width: 16,
                pens: u16::from(colour & 7) << 2,
                turned: ((code & 0x40 != 0) != m.turned.0, (code & 0x80 != 0) != m.turned.1),
            };
            let (x, y) = (i32::from(x), i32::from(y));
            let at = (if m.turned.0 { 240 - x } else { x }, if m.turned.1 { y } else { 240 - y });
            c.sprite(&p, at, |dot| dot == 0);
        }
        c.show(screen, 0, 16, 224, &self.colours);
    }
}

impl Board for Looping {
    fn summary(&self) -> String {
        "Venture Line Looping (TMS9995 at 12 MHz, TMS9980A, COP420, AY-3-8910, TMS5220)".to_owned()
    }

    fn rate(&self) -> (u64, u64) {
        (CLOCK, FRAME)
    }

    fn frame(&mut self, n: u64, _: &FrameInput, ports: &[u8], screen: Option<Screen<'_>>) {
        let m = &mut self.main;
        m.ports.copy_from_slice(ports);
        m.irq |= n > 0 && m.irqs;
        let end = (n + 1) * FRAME;
        let now = self.cpu.cycles();
        self.cpu.run(m, now + end.saturating_sub(now) * self.speed / 100);
        if self.speed != 100 {
            self.cpu.set_cycles(end);
        }
        m.cop.run(&mut m.answers, end * COP / CLOCK);
        m.sound_to(end);
        let at = (n + 1) * SOUND_FRAME;
        m.sound.speak_to(at.max(m.sound.tms_at * SOUND / SPEECH));
        m.sound.ay.run_to(at);
        m.sound.dac.run_to(at);
        if let Some(mut s) = screen {
            self.draw(&mut s);
        }
    }

    fn sound(&mut self, mixer: &mut AudioMixer) {
        let s = &mut self.main.sound;
        s.ay.mix(mixer, if s.latches[1] & 1 != 0 { 73 } else { 0 });
        s.dac.mix(mixer, 77);
        mixer.mix_resampled_mono(&s.voice, 128);
        s.voice.clear();
    }

    fn reset(&mut self) {
        let m = &mut self.main;
        (m.irqs, m.irq, m.latches) = (true, false, [false; 8]);
        (m.answers.asked, m.answers.answer) = (0xFFFF, 0xFF);
        m.cop.reset(&mut m.answers);
        (m.sound.waits, m.sound.latches) = (false, [0; 2]);
        m.sound.ay.reset();
        m.sound.tms.reset();
        m.sound_cpu.reset(&mut m.sound);
        self.cpu.reset(m);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"LOOP", 1, |io, _| {
            let m = &mut self.main;
            state_all!(io, self.cpu, m.ram, m.video, m.objects, m.ports, m.latches, m.turned.0);
            state_all!(io, m.turned.1, m.irqs, m.irq, m.cop, m.answers.asked, m.answers.answer);
            let s = &mut m.sound;
            state_all!(io, m.answers.l, m.answers.d, m.sound_cpu, s.ram, s.command, s.waits);
            state_all!(io, s.latches, s.ay, s.tms, s.tms_at, s.dac);
        });
    }

    fn set_speed(&mut self, percent: u64) {
        self.speed = percent;
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![("Left stick, D-pad", "up and down")]
    }
}
