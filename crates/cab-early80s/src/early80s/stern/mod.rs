//! Stern's Berzerk board: Berzerk, Frenzy and the first Moon War.
//!
//! Port of MAME 0.289's `src/mame/stern/berzerk.cpp` by Zsolt Vasvari, Aaron Giles, R. Belmont and
//! Jonathan Gevaryahu (BSD-3-Clause). A Z80 at 2.5 MHz draws a 256x224 picture of one bit a dot
//! through a shifter and an ALU that also note collisions ("magic RAM"); a second RAM gives each
//! 4x4 block its colour. Speech is an S14001A, and a 6840 and a shift register make the effects.

pub mod effects;
mod roms;
mod speech;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use effects::{E_CLOCK_X4, Effects};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};
pub use roms::ROM_SETS;
use speech::Speech;

use crate::registry::DriverFactory;
use crate::{
    ArcadeDriver, ArcadePad, ControlHint, Difficulty, DriverConfig, FrameInput, VideoFrame,
};

/// The Z80's clock.
const CLOCK: u64 = 2_500_000;
/// Z80 cycles in a line, and lines in a frame.
const LINE: u64 = 160;
const LINES: u64 = 262;
const FRAME: u64 = LINE * LINES;
const WIDTH: usize = 256;
const HEIGHT: usize = 224;
/// Lines of vertical blank, which each frame starts with, and the lines above the picture.
const BLANK: u64 = 38;
const TOP: usize = 32;

/// What happens on a line of the frame: the line, and whether it is the interrupt or the NMI.
const EVENTS: [(u64, bool); 10] = [
    (0, true),
    (22, false),
    (54, false),
    (86, false),
    (118, false),
    (134, true),
    (150, false),
    (182, false),
    (214, false),
    (246, false),
];

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "berzerk", family_name: "Stern Berzerk", create };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Game {
    Berzerk,
    Frenzy,
    MoonWar,
}

/// Moon War's dial: four bits that count its bars whichever way it turns, and the way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Dial {
    /// 256ths of a bar, and bars turned that the game has not read.
    part: i32,
    bars: i32,
    count: u8,
    right: bool,
}

impl Dial {
    fn turn(&mut self, by: i32) {
        self.part += by;
        self.bars += self.part >> 8;
        self.part &= 0xFF;
    }

    fn read(&mut self) -> u8 {
        if self.bars != 0 {
            self.right = self.bars > 0;
        }
        self.count = (i32::from(self.count) + self.bars.abs()) as u8 & 15;
        self.bars = 0;
        self.count | u8::from(self.right) << 4
    }
}

/// Everything on the Z80's bus.
struct Board {
    game: Game,
    rom: Box<[u8; 0x10000]>,
    saved: Box<[u8; 0x400]>,
    /// 0x4000: the picture, which is work RAM too where it does not show.
    ram: Box<[u8; 0x2000]>,
    colour: Box<[u8; 0x800]>,
    /// The shifter's and ALU's control, the bits left from the last byte, and whether dots met.
    magic: u8,
    shifted: u8,
    met: bool,
    irq_on: bool,
    nmi_on: bool,
    irq: bool,
    /// The next event's cycle, and whether its gate was open then, if an instruction that runs
    /// past it has moved the gate since.
    due: u64,
    due_irq: bool,
    was_open: Option<bool>,
    /// Ports 0x48 to 0x4A and 0x60 to 0x65.
    players: [u8; 3],
    switches: [u8; 6],
    dial: Dial,
    speech: Speech,
    effects: Effects,
}

impl Board {
    /// What the shifter and the 74181s, in their logic mode, make of a written byte.
    fn magic_write(&mut self, at: usize, value: u8) {
        let old = self.ram[at];
        let mut new = (u16::from_be_bytes([self.shifted, value]) >> (self.magic & 7)) as u8;
        if self.magic & 8 != 0 {
            new = new.reverse_bits();
        }
        self.met |= new & old != 0;
        self.ram[at] = alu_inverted(self.magic >> 4, new, old);
        self.shifted = value & 0x7F;
    }

    /// The gates of the interrupt and the NMI, set at the cycle `at`.
    fn set_gates(&mut self, irq: bool, nmi: bool, at: u64) {
        if at >= self.due && self.was_open.is_none() {
            self.was_open = Some(if self.due_irq { self.irq_on } else { self.nmi_on });
        }
        (self.irq_on, self.nmi_on) = (irq, nmi);
    }

    /// Whether the beam is in vertical blank.
    fn blank(at: u64) -> bool {
        at % FRAME < BLANK * LINE
    }

    fn sound_to(&mut self, at: u64) {
        self.effects.run_to(e_clocks(at));
    }
}

/// E clocks that end by the Z80's cycle `at`.
fn e_clocks(at: u64) -> u64 {
    (u128::from(at) * u128::from(E_CLOCK_X4) / u128::from(4 * CLOCK)) as u64
}

/// The complement of a 74181's logic function `select` of `a` and `b`.
fn alu_inverted(select: u8, a: u8, b: u8) -> u8 {
    match select & 15 {
        0 => a,
        1 => a | b,
        2 => a | !b,
        3 => 0xFF,
        4 => a & b,
        5 => b,
        6 => !(a ^ b),
        7 => !a | b,
        8 => a & !b,
        9 => a ^ b,
        10 => !b,
        11 => !(a & b),
        12 => 0,
        13 => !a & b,
        14 => !(a | b),
        _ => !a,
    }
}

impl Bus for Board {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address >> 12 {
            4..=7 => self.ram[a & 0x1FFF],
            8..=0xB => self.colour[a & 0x7FF],
            0 if self.game == Game::Berzerk && a >= 0x800 => self.saved[a & 0x3FF],
            0xF if self.game != Game::Berzerk && a >= 0xF800 => self.saved[a & 0x3FF],
            _ => self.rom[a],
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        match address >> 12 {
            4 | 5 => self.ram[a & 0x1FFF] = value,
            6 | 7 => self.magic_write(a & 0x1FFF, value),
            8..=0xB => self.colour[a & 0x7FF] = value,
            0 if self.game == Game::Berzerk && a >= 0x800 => self.saved[a & 0x3FF] = value,
            0xF if self.game != Game::Berzerk && a >= 0xF800 => self.saved[a & 0x3FF] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port as u8 {
            0x44 => u8::from(!self.speech.busy(at)) << 6,
            0x46 => 0,
            p @ 0x40..=0x47 => {
                self.sound_to(at);
                self.effects.read(p)
            }
            0x48 if self.game == Game::MoonWar => self.players[0] & 0xE0 | self.dial.read(),
            p @ 0x48..=0x4A => self.players[usize::from(p - 0x48)],
            0x4C | 0x4D => {
                self.set_gates(self.irq_on, port & 1 == 0, at);
                0
            }
            0x4E => u8::from(self.met) << 7 | u8::from(Self::blank(at)),
            p @ 0x60..=0x7F => self.switches.get(usize::from(p & 7)).copied().unwrap_or(0),
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port as u8 {
            0x44 => self.speech.write(value, at),
            0x46 => {
                self.sound_to(at);
                self.effects.write_latch(value);
            }
            p @ 0x40..=0x47 => {
                self.sound_to(at);
                self.effects.write(p, value);
            }
            0x4B => {
                self.magic = value;
                self.shifted = 0;
                self.met = false;
            }
            0x4C | 0x4D => self.set_gates(self.irq_on, port & 1 == 0, at),
            0x4F => self.set_gates(value & 1 != 0, self.nmi_on, at),
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq = false;
        0xFC
    }
}

struct Berzerk {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    cpu: Cpu,
    board: Board,
    rgba: Vec<u8>,
    /// Each pair of colours' four dots for each half byte of the picture.
    dots: Box<[[[u8; 4]; 4]; 256]>,
    frames: u64,
    mixer: AudioMixer,
    sample_rem: u64,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let region = |name: &str| {
        set.region(name).ok_or_else(|| format!("{}: no region {name}", set.desc.shortname))
    };
    let game = match set.desc.canonical_parent() {
        "frenzy" => Game::Frenzy,
        "moonwarp" => Game::MoonWar,
        _ => Game::Berzerk,
    };
    Ok(Box::new(Berzerk::new(set.desc, game, *config, region("maincpu")?, region("speech")?)))
}

impl Berzerk {
    fn new(
        desc: &'static RomSetDesc,
        game: Game,
        config: DriverConfig,
        program: &[u8],
        speech: &[u8],
    ) -> Self {
        // Nothing drives the bus where there is no ROM.
        let mut rom = Box::new([0; 0x10000]);
        let n = program.len().min(0x10000);
        rom[..n].copy_from_slice(&program[..n]);
        rom[0x4000..0xC000].fill(0);
        rom[if game == Game::Berzerk { 0xC000 } else { 0xD000 }..].fill(0);
        Self {
            desc,
            config,
            cpu: crate::z80::power_on(),
            board: Board {
                game,
                rom,
                saved: Box::new([0; 0x400]),
                ram: Box::new([0; 0x2000]),
                colour: Box::new([0; 0x800]),
                magic: 0,
                shifted: 0,
                met: false,
                irq_on: false,
                nmi_on: false,
                irq: false,
                due: u64::MAX,
                due_irq: false,
                was_open: None,
                players: [0xFF; 3],
                switches: [0; 6],
                dial: Dial::default(),
                speech: Speech::new(speech),
                effects: Effects::default(),
            },
            rgba: [0, 0, 0, 255].repeat(WIDTH * HEIGHT),
            dots: Box::new(std::array::from_fn(|half| {
                // Red, green, blue and intensity, as the Wells-Gardner monitor takes them.
                let c = half as u8 >> 4;
                let full = if c & 8 != 0 { 0xFF } else { 0x6C };
                let on = |bit: u8| if c >> bit & 1 != 0 { full } else { 0 };
                let lit = [on(0), on(1), on(2), 255];
                std::array::from_fn(|x| if half << x & 8 != 0 { lit } else { [0, 0, 0, 255] })
            })),
            frames: 0,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            sample_rem: 0,
        }
    }

    /// Runs the Z80 to the cycle `until`.
    fn run(&mut self, until: u64) {
        let percent = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        if percent == 100 {
            crate::trace::run_z80(&mut self.cpu, &mut self.board, until);
            return;
        }
        // At another speed the sound still follows the frames.
        let budget = until.saturating_sub(self.cpu.cycles()) * percent / 100;
        let end = self.cpu.cycles() + budget;
        self.cpu.run(&mut self.board, end);
        self.cpu.set_cycles(until);
    }

    fn read_inputs(&mut self, input: &FrameInput) {
        let b = &mut self.board;
        let bits =
            |l: &[(bool, u8)]| l.iter().fold(0, |p, &(on, bit)| p | if on { bit } else { 0 });
        let pads = [input.pads[0], input.pads[1]];
        let any = |button: u16| pads.iter().any(|p| p.has(button));
        let system = bits(&[
            (pads[0].has(ArcadePad::START), 0x01),
            (pads[1].has(ArcadePad::START), 0x02),
            (pads[1].has(ArcadePad::COIN), 0x40),
            (pads[0].has(ArcadePad::COIN), 0x80),
        ]);
        if b.game == Game::MoonWar {
            let ship = bits(&[
                (pads[0].has(ArcadePad::BTN3), 0x20),
                (pads[0].has(ArcadePad::BTN2), 0x40),
                (pads[0].has(ArcadePad::BTN1) || input.triggers[0][1] >= 64, 0x80),
            ]);
            let flip = bits(&[(pads[0].has(ArcadePad::BTN4), 0x08)]);
            // Bit 2 low: the cabinet's switch counts.
            b.players = [!ship, !(system | flip | 0x04), 0xE0];
            b.dial.turn(turn(input));
        } else {
            // Players take turns at one panel, so either pad works it.
            let mut p = [0; 2];
            for (i, pad) in pads.iter().enumerate() {
                let (x, y) = eight_ways(input.axes[i]);
                p[i] = bits(&[
                    (x < 0 || x == 0 && y == 0 && pad.has(ArcadePad::LEFT), 0x01),
                    (x > 0 || x == 0 && y == 0 && pad.has(ArcadePad::RIGHT), 0x02),
                    (y > 0 || x == 0 && y == 0 && pad.has(ArcadePad::UP), 0x04),
                    (y < 0 || x == 0 && y == 0 && pad.has(ArcadePad::DOWN), 0x08),
                ]);
            }
            let fire = [ArcadePad::BTN1, ArcadePad::BTN2, ArcadePad::BTN3, ArcadePad::BTN4];
            let fire = fire.into_iter().any(any) || input.triggers[..2].iter().any(|t| t[1] >= 64);
            b.players = [!(p[0] | p[1] | u8::from(fire) << 4), !system, 0xFF];
        }
        let pick = |own: u8, factory: u8| if own != 0 { own } else { factory };
        let free = self.config.free_play;
        // F3, F2, F6, F5, F4 and the two buttons on the board.
        b.switches = match b.game {
            Game::Berzerk => {
                [0x3C | input.dip_a, 0x3C | pick(input.dip_b, 0xC0), 0xF0, 0xF0, 0xF0, 0x7E]
            }
            Game::Frenzy => {
                let coin = u8::from(!free);
                [pick(input.dip_a, 0x03), input.dip_b, 1, 1, coin, 0x7E]
            }
            Game::MoonWar => {
                let hard = match self.config.difficulty {
                    Difficulty::Default | Difficulty::Easiest => 0x00,
                    Difficulty::Easy => 0x40,
                    Difficulty::Normal => 0x80,
                    Difficulty::Hard | Difficulty::Hardest => 0xC0,
                };
                [input.dip_a, input.dip_b, hard, 0, 0, 0x7E]
            }
        };
        if input.service_active {
            b.switches[5] |= 0x80;
        }
    }

    fn draw(&mut self) {
        let b = &self.board;
        let lines = b.ram.as_chunks::<{ WIDTH / 8 }>().0.iter().skip(TOP);
        let (rows, _) = self.rgba.as_chunks_mut::<{ WIDTH * 4 }>();
        for (y, (bytes, out)) in lines.zip(rows).enumerate() {
            let row = (y + TOP) / 4 * 32;
            let colours = &b.colour[row..row + 32];
            let (cells, _) = out.as_chunks_mut::<32>();
            for ((&byte, &colour), out) in bytes.iter().zip(colours).zip(cells) {
                let (left, right) = out.split_at_mut(16);
                let half = |dots: u8, colour: u8| {
                    self.dots[usize::from(colour << 4 | dots)].as_flattened()
                };
                left.copy_from_slice(half(byte >> 4, colour >> 4));
                right.copy_from_slice(half(byte & 15, colour & 15));
            }
        }
    }

    fn mix(&mut self) {
        // The output rate over the frame rate, kept exact.
        let num = u64::from(DEFAULT_SAMPLE_RATE) * FRAME + self.sample_rem;
        self.sample_rem = num % CLOCK;
        self.mixer.begin_frame((num / CLOCK) as usize);
        self.mixer.mix_resampled_mono(self.board.speech.output(), 256);
        self.mixer.mix_resampled_mono(self.board.effects.output(), 84);
        let _ = self.mixer.finish_frame(false);
    }
}

/// A stick as -1, 0 or 1 across and up, in eight equal ways.
fn eight_ways(axes: [i16; 4]) -> (i32, i32) {
    const TAN_22: f32 = 0.414;
    let [x, y] = [axes[0], axes[1]].map(f32::from);
    if x * x + y * y < 11_000.0 * 11_000.0 {
        return (0, 0);
    }
    let way = |v: f32, other: f32| {
        if v.abs() > TAN_22 * other.abs() { if v > 0.0 { 1 } else { -1 } } else { 0 }
    };
    (way(x, y), way(y, x))
}

/// How far the pad turns Moon War's dial in a frame, in 256ths of a bar.
fn turn(input: &FrameInput) -> i32 {
    /// Bars a frame with the stick all the way over.
    const FASTEST: i32 = 2 * 256;
    let x = i32::from(input.axes[0][0]);
    let pad = input.pads[0];
    let by = if x.abs() > 4_000 {
        let t = i64::from(x.abs() - 4_000);
        let full = i64::from(32_767 - 4_000);
        (i64::from(FASTEST) * t * (t + full) / (2 * full * full)) as i32 * x.signum()
    } else {
        let left = pad.has(ArcadePad::LEFT) || pad.has(ArcadePad::BTN5);
        let right = pad.has(ArcadePad::RIGHT) || pad.has(ArcadePad::BTN6);
        FASTEST / 2 * (i32::from(right) - i32::from(left))
    };
    by + (input.pointer.dx.clamp(-1.0, 1.0) * 96.0 * 256.0) as i32
}

impl ArcadeDriver for Berzerk {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Stern Berzerk (Z80 at 2.5 MHz, MC6840 and noise, S14001A)".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.read_inputs(input);
        self.board.speech.begin_frame();
        self.board.effects.begin_frame();
        // Lines are whole cycles, so events fall on them and not just before.
        let start = self.frames * FRAME;
        // Nothing is due at power on.
        let first = usize::from(self.frames == 0);
        self.frames += 1;
        for &(line, irq) in &EVENTS[first..] {
            let due = start + line * LINE;
            (self.board.due, self.board.due_irq) = (due, irq);
            self.run(due);
            let b = &mut self.board;
            let open = b.was_open.take().unwrap_or(if irq { b.irq_on } else { b.nmi_on });
            if irq {
                b.irq |= open;
            } else if open {
                self.cpu.nmi();
            }
        }
        self.board.due = u64::MAX;
        let end = start + FRAME;
        self.run(end);
        self.board.speech.run_to(end);
        self.board.sound_to(end);
        if render_video {
            self.draw();
        }
        if render_audio {
            self.mix();
        }
    }

    fn reset(&mut self) {
        self.cpu.reset();
        let b = &mut self.board;
        (b.irq_on, b.nmi_on, b.irq, b.magic) = (false, false, false, 0);
        b.effects.reset();
        b.speech.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: WIDTH as u32, height: HEIGHT as u32, rgba: &self.rgba }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BZRK", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            b.saved.state(io);
            b.ram.state(io);
            b.colour.state(io);
            b.magic.state(io);
            b.shifted.state(io);
            b.met.state(io);
            b.irq_on.state(io);
            b.nmi_on.state(io);
            b.irq.state(io);
            b.dial.part.state(io);
            b.dial.bars.state(io);
            b.dial.count.state(io);
            b.dial.right.state(io);
            self.frames.state(io);
            self.sample_rem.state(io);
        });
        self.board.speech.state(io);
        self.board.effects.state(io);
        self.mixer.state(io);
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.board.saved[..])
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(0x400);
        self.board.saved[..n].copy_from_slice(&data[..n]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.ram[..])
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        if self.board.game == Game::MoonWar {
            return vec![
                ("Left stick, D-pad or mouse", "turn the ship"),
                ("A or R2", "fire bolts"),
                ("B", "thrust"),
                ("X", "drop a mine"),
                ("Y", "hyper flip"),
            ];
        }
        vec![
            ("Left stick, D-pad", "walk eight ways, or aim while firing"),
            ("Any face button or R2", "fire; hold it to aim without walking"),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Frenzy's board, whose program counts NMIs at 0x4000 and interrupts at 0x4001.
    fn board(game: Game) -> Berzerk {
        let mut z80 = vec![0; 0x10000];
        // LD SP,5000h; LD A,10h; LD I,A; IM 2; LD A,1; OUT (4Fh),A; OUT (4Ch),A; EI; JR $
        z80[..18].copy_from_slice(&[
            0x31, 0x00, 0x50, 0x3E, 0x10, 0xED, 0x47, 0xED, 0x5E, 0x3E, 0x01, 0xD3, 0x4F, 0xD3,
            0x4C, 0xFB, 0x18, 0xFE,
        ]);
        // LD HL,4000h; INC (HL); RETN
        z80[0x66..0x6C].copy_from_slice(&[0x21, 0x00, 0x40, 0x34, 0xED, 0x45]);
        // The vector at 10FCh is 2000h: LD HL,4001h; INC (HL); EI; RET
        z80[0x10FD] = 0x20;
        z80[0x2000..0x2006].copy_from_slice(&[0x21, 0x01, 0x40, 0x34, 0xFB, 0xC9]);
        let mut words = vec![0x1B; 0x1000];
        words[..2].copy_from_slice(&[0x08, 0x00]);
        words[0x80..0x82].copy_from_slice(&[0x20, 0xD5]);
        Berzerk::new(ROM_SETS[1], game, DriverConfig::default(), &z80, &words)
    }

    #[test]
    fn a_frame_has_two_interrupts_and_eight_nmis() {
        let mut g = board(Game::Frenzy);
        g.step_frame(&FrameInput::default(), true, true);
        // The interrupt at the start of vertical blank is not due at power on.
        assert_eq!(g.board.ram[..2], [8, 1]);
        g.step_frame(&FrameInput::default(), true, true);
        assert_eq!(g.board.ram[..2], [16, 3]);
    }

    #[test]
    fn the_74181s_are_complemented_again_on_their_way_to_the_picture() {
        // The functions as the data sheet's table has them for active-high data.
        let (a, b) = (0b0011u8, 0b0101u8);
        let table = [
            !a,
            !(a | b),
            !a & b,
            0,
            !(a & b),
            !b,
            a ^ b,
            a & !b,
            !a | b,
            !(a ^ b),
            b,
            a & b,
            0xFF,
            a | !b,
            a | b,
            a,
        ];
        for (select, f) in table.into_iter().enumerate() {
            assert_eq!(alu_inverted(select as u8, a, b), !f, "{select}");
        }
    }

    #[test]
    fn a_written_byte_is_shifted_mirrored_and_notes_what_it_meets() {
        let b = &mut board(Game::Frenzy).board;
        // Shift by three, OR.
        b.output(0x4B, 0x13, 0);
        b.write(0x6000, 0xFF, 0);
        b.write(0x6001, 0x00, 0);
        assert_eq!(b.ram[..2], [0x1F, 0xE0]);
        assert_eq!(b.input(0x4E, BLANK * LINE), 0x00);
        // Mirrored, XOR: the same byte the other way round meets itself.
        b.output(0x4B, 0x98, 0);
        b.write(0x6000, 0xF8, 0);
        assert_eq!(b.ram[0], 0);
        assert_eq!(b.input(0x4E, BLANK * LINE), 0x80);
        assert_eq!(b.input(0x4E, BLANK * LINE - 1), 0x81);
    }

    #[test]
    fn a_gate_closed_after_the_event_does_not_undo_it() {
        let b = &mut board(Game::Frenzy).board;
        (b.due, b.due_irq, b.nmi_on) = (1000, false, true);
        b.output(0x4D, 0, 1003);
        assert!(!b.nmi_on);
        assert_eq!(b.was_open, Some(true));
    }

    #[test]
    fn each_half_byte_has_its_own_colour_with_or_without_intensity() {
        let mut g = board(Game::Frenzy);
        g.board.ram[TOP * 32] = 0xFF;
        g.board.colour[TOP / 4 * 32] = 0x9C;
        g.draw();
        assert_eq!(g.rgba[..4], [0xFF, 0, 0, 0xFF]);
        assert_eq!(g.rgba[16..20], [0, 0, 0xFF, 0xFF]);
        g.board.colour[TOP / 4 * 32] = 0x7C;
        g.draw();
        assert_eq!(g.rgba[..4], [0x6C, 0x6C, 0x6C, 0xFF]);
        assert_eq!(g.rgba[32..36], [0, 0, 0, 0xFF]);
    }

    #[test]
    fn the_dial_counts_its_bars_both_ways_and_says_which_way_it_went() {
        let mut d = Dial::default();
        d.turn(3 * 256 + 128);
        assert_eq!(d.read(), 0x13);
        d.turn(128);
        assert_eq!(d.read(), 0x14);
        assert_eq!(d.read(), 0x14);
        d.turn(-2 * 256);
        assert_eq!(d.read(), 0x06);
    }

    #[test]
    fn either_pad_walks_and_fires() {
        let mut g = board(Game::Berzerk);
        let mut i = FrameInput::default();
        g.read_inputs(&i);
        assert_eq!(g.board.players, [0xFF; 3]);
        i.pads[1] = ArcadePad(ArcadePad::UP | ArcadePad::LEFT | ArcadePad::BTN1);
        g.read_inputs(&i);
        assert_eq!(g.board.players[0], !0x15);
        i = FrameInput::default();
        i.axes[0] = [20_000, -18_000, 0, 0];
        g.read_inputs(&i);
        assert_eq!(g.board.players[0], !0x0A);
    }

    #[test]
    fn a_saved_board_goes_on_the_same_in_the_middle_of_a_word() {
        let mut a = board(Game::MoonWar);
        a.board.output(0x44, 0x7B, 0);
        a.board.output(0x44, 0x00, 0);
        for (port, value) in [(0x41, 3), (0x42, 1), (0x43, 0x55), (0x40, 0x82), (0x41, 2)] {
            a.board.output(port, value, 0);
        }
        a.board.output(0x40, 0x80, 0);
        a.board.output(0x46, 0x47, 0);
        for _ in 0..3 {
            a.step_frame(&FrameInput::default(), true, true);
        }
        assert!(a.board.speech.busy(0));
        let mut io = StateIo::save();
        a.state(&mut io);
        let mut b = board(Game::MoonWar);
        let mut io = StateIo::load(io.into_bytes());
        b.state(&mut io);
        assert_eq!(io.failed(), None);
        for _ in 0..40 {
            a.step_frame(&FrameInput::default(), true, true);
            b.step_frame(&FrameInput::default(), true, true);
            assert_eq!(a.board.ram, b.board.ram);
            assert_eq!(a.audio_samples(), b.audio_samples());
        }
    }
}
