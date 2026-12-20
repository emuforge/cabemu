//! Return of the Jedi (1984): a 6502 with a smoothed playfield, 48 motion objects and
//! characters, whose colours are chosen together, and a second 6502 with four POKEYs and a
//! TMS5220.
//!
//! Ported from MAME 0.289's `atari/jedi.cpp` (BSD-3-Clause, Dan Boris and Aaron Giles).

use cab_board::drive::PEDAL_DOWN;
use cab_board::trace;
use cab_rom::{LoadedRomSet, Orientation, RomSetDesc, ScreenSpec};
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_pokey::{Load, Pokey};
use forge_state::{StateIo, Stateful};
use forge_tms5220::{NoVsm, Tms5220, Variant as Speech};

use super::common::{Raster, Timing};
use super::jedi_roms::JEDI;
use super::roms::Title;
use super::sound::LowPass;
use super::sticks::{self, Converter};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_jedi";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari Return of the Jedi (two 6502s, four POKEYs, TMS5220)";

/// The main 6502's clock and the sound computer's, in Hz.
const CLOCK: u64 = 2_500_000;
const SOUND_CLOCK: u64 = 1_512_000;
/// Lines in a frame, of which there are 60 a second.
const LINES: i64 = 262;
const WIDTH: usize = 296;
const HEIGHT: usize = 240;
/// Cycles in a conversion of the ADC0809: 64 of its 672 kHz clocks.
const CONVERSION: u64 = 64 * CLOCK / 672_000;
/// Frames that the watchdog waits for.
const WATCHDOG: u8 = 180;

/// The sound computer's cycles in one sample of a POKEY, with which speech is brought out too.
const SAMPLE: u64 = 32;
const RATE: f64 = SOUND_CLOCK as f64 / SAMPLE as f64;
/// A POKEY through its op-amp, at three tenths of the sound.
const LOAD: Load = Load::OpAmp { ohms: 1000, picofarads: 0, full: 9830 };

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[Title {
    shortname: "jedi",
    description: "Return of the Jedi",
    year: "1984",
    players: 1,
    buttons: 3,
    analog: true,
}
.on(
    DRIVER_ID,
    ScreenSpec {
        width: WIDTH as u32,
        height: HEIGHT as u32,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    JEDI,
)];

/// The main 6502's cycle at which line `n` starts, counted from power on.
const fn line_at(n: i64) -> u64 {
    (n * CLOCK as i64 / (60 * LINES)) as u64
}

/// The sound computer's cycle at the main 6502's cycle `at`.
const fn sound_at(at: u64) -> u64 {
    at * (SOUND_CLOCK / 4000) / (CLOCK / 4000)
}

/// A byte on its way from one processor to the other.
#[derive(Clone, Copy, Debug, Default)]
struct Latch {
    value: u8,
    waits: bool,
}

impl Latch {
    fn put(&mut self, v: u8) {
        *self = Self { value: v, waits: true };
    }

    fn take(&mut self) -> u8 {
        self.waits = false;
        self.value
    }
}

impl Stateful for Latch {
    fn state(&mut self, io: &mut StateIo) {
        self.value.state(io);
        self.waits.state(io);
    }
}

/// What the sound computer's 6502 sees.
struct Sound {
    program: Vec<u8>,
    ram: Box<[u8; 0x800]>,
    pokeys: [Pokey; 4],
    tms: Tms5220,
    command: Latch,
    answer: Latch,
    irq: bool,
    speech: u8,
    /// The speech chip's write strobe is up, and its power is on.
    strobe: bool,
    power: bool,
    /// The next sample, and what is left over of the speech chip's clocks.
    sample_at: u64,
    speech_rest: u32,
    filter: LowPass,
    pokey_at: u64,
    voices: Vec<i16>,
    now: u64,
}

impl Sound {
    fn listen(&mut self) {
        while self.sample_at <= self.now {
            self.sample_at += SAMPLE;
            // The speech chip's clock is four ninths of the 6502's.
            self.speech_rest += SAMPLE as u32 * 4;
            self.tms.run(self.speech_rest / 9, &mut NoVsm, |_| {});
            self.speech_rest %= 9;
            let said = self.filter.run(i32::from(self.tms.level()));
            self.voices.push(if self.power { said.clamp(-32768, 32767) as i16 } else { 0 });
        }
        let cycles = (self.now - self.pokey_at) as u32;
        if cycles > 0 {
            self.pokey_at = self.now;
            for p in &mut self.pokeys {
                p.tick(cycles);
            }
        }
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u16) -> u8 {
        match a >> 8 {
            0x08..=0x0F => {
                self.listen();
                self.pokeys[usize::from(a >> 4 & 3)].read(a & 15)
            }
            0x18..=0x1B => self.command.take(),
            0x1C..=0x1F if a & 1 == 0 => {
                self.listen();
                u8::from(!self.tms.ready()) << 7
            }
            0x1C..=0x1F => u8::from(self.command.waits) << 7 | u8::from(self.answer.waits) << 6,
            _ => 0,
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u16, v: u8) {
        self.listen();
        match a >> 8 {
            0x08..=0x0F => self.pokeys[usize::from(a >> 4 & 3)].write(a & 15, v),
            0x10 => self.irq = false,
            0x11 => self.speech = v,
            0x12 => {
                if std::mem::take(&mut self.strobe) {
                    self.tms.write(self.speech);
                }
            }
            0x13 => self.strobe = true,
            0x14 => self.answer.put(v),
            0x15 => self.power = v & 1 != 0,
            _ => {}
        }
    }
}

impl Bus for Sound {
    #[inline(always)]
    fn read(&mut self, a: u16) -> u8 {
        self.now += 1;
        if a >= 0x8000 {
            self.program[usize::from(a)]
        } else if a < 0x800 {
            self.ram[usize::from(a)]
        } else {
            self.io_read(a)
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u16, v: u8) {
        self.now += 1;
        if a < 0x800 {
            self.ram[usize::from(a)] = v;
        } else if a < 0x2000 {
            self.io_write(a, v);
        }
    }

    #[inline(always)]
    fn irq(&mut self) -> bool {
        self.irq
    }
}

/// The sound computer.
struct SoundBoard {
    cpu: Cpu,
    board: Sound,
    held: bool,
}

impl SoundBoard {
    fn hold(&mut self, held: bool) {
        if self.held && !held {
            self.cpu.reset();
        }
        if held {
            self.board.listen();
            self.board.power = false;
        }
        self.held = held;
    }

    /// Runs it to its cycle `until`.
    fn run(&mut self, until: u64) {
        let b = &mut self.board;
        if self.held {
            b.now = b.now.max(until);
            return;
        }
        let tracing = trace::active_for("audiocpu");
        while b.now < until {
            if tracing {
                write_trace(&self.cpu, b.now);
            }
            let from = self.cpu.pc;
            self.cpu.step(b);
            if !tracing && self.cpu.branched_back(from) && b.now < until {
                let board = &*b;
                let skipped = self.cpu.pass_wait(until - board.now, |a| match a {
                    0x8000.. => Some(board.program[usize::from(a)]),
                    0..0x800 => Some(board.ram[usize::from(a)]),
                    _ => None,
                });
                b.now += skipped;
            }
        }
    }
}

/// Writes a 6502's registers and cycle before an instruction.
pub(super) fn write_trace(c: &Cpu, now: u64) {
    trace::write_lines(&format!(
        "{:04X} {:02X} {:02X} {:02X} {:02X} {:02X} {now}\n",
        c.pc, c.a, c.x, c.y, c.p, c.s
    ));
}

/// The registers that the picture depends on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct View {
    across: u16,
    down: u16,
    /// The bank of characters, and which of four curves the playfield is smoothed with.
    bank: bool,
    smoothing: u8,
    off: bool,
}

struct Board {
    program: Vec<u8>,
    ram: Box<[u8; 0x800]>,
    /// `$2000` to `$3BFF`: the playfield, the colours, the characters and the motion objects.
    video: Box<[u8; 0x2000]>,
    colors: Box<[[u8; 4]; 0x400]>,
    novram: Box<[u8; 0x100]>,
    kept: Vec<u8>,
    recalled: bool,
    bank: usize,
    view: View,
    converter: Converter,
    irq: bool,
    watchdog: u8,
    switches: u8,
    sound: SoundBoard,
    /// The line from power on, whose low part says where the beam is.
    line: i64,
    characters: Vec<u8>,
    field: Vec<u8>,
    objects: Vec<u8>,
    proms: Vec<u8>,
    raster: Raster,
    /// The playfield's line above, as it was smoothed.
    above: [u8; WIDTH],
    now: u64,
}

impl Board {
    fn hear(&mut self) {
        self.sound.run(sound_at(self.now));
    }

    fn y(&self) -> i32 {
        self.line.rem_euclid(LINES) as i32
    }

    /// Draws what the beam has passed, before something changes.
    fn draw_before(&mut self) {
        self.draw_to(self.y() - 1);
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u16) -> u8 {
        match a >> 10 {
            2 => self.novram[usize::from(a & 0xFF)],
            3 if a & 1 == 0 => self.switches,
            3 => {
                self.hear();
                let s = &self.sound.board;
                0x1B | u8::from(s.answer.waits) << 5
                    | u8::from(s.command.waits) << 6
                    | u8::from(self.y() >= HEIGHT as i32) << 7
            }
            5 => {
                self.hear();
                self.sound.board.answer.take()
            }
            6 => self.converter.result(self.now),
            _ => 0,
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u16, v: u8) {
        match a {
            0x0800..=0x0BFF => self.novram[usize::from(a & 0xFF)] = v,
            0x1C00..=0x1C7F => {
                let up = a & 1 != 0;
                if up && !self.recalled {
                    self.novram.copy_from_slice(&self.kept);
                }
                self.recalled = up;
            }
            // Up and down are on input 0, left and right on 2.
            0x1C80..=0x1CFF => self.converter.start(usize::from(a & 7), self.now),
            0x1D00..=0x1D7F => self.kept.copy_from_slice(&self.novram[..]),
            0x1D80..=0x1DFF => self.watchdog = 0,
            0x1E00..=0x1E7F => self.irq = false,
            0x1E80..=0x1EFF => {
                let on = v & 0x80 != 0;
                match a & 7 {
                    4 => self.look(View { bank: on, ..self.view }),
                    6 => {
                        self.hear();
                        self.sound.hold(!on);
                    }
                    7 => self.look(View { off: on, ..self.view }),
                    _ => {}
                }
            }
            0x1F00..=0x1F7F => {
                self.hear();
                self.sound.board.command.put(v);
            }
            0x1F80..=0x1FFF => {
                // Each bank has a bit; the highest wins.
                if v & 7 != 0 {
                    self.bank = 7 - (v & 7).leading_zeros() as usize;
                }
            }
            0x2800..=0x2FFF => {
                let i = usize::from(a & 0x3FF);
                if self.video[usize::from(a - 0x2000)] != v {
                    self.draw_before();
                    self.video[usize::from(a - 0x2000)] = v;
                    self.colors[i] = color(self.video[0x800 + i], self.video[0xC00 + i]);
                }
            }
            0x2000..=0x3BFF => self.video[usize::from(a - 0x2000)] = v,
            0x3C00..=0x3CFF => self.look(View { down: (a & 1) << 8 | u16::from(v), ..self.view }),
            0x3D00..=0x3DFF => self.look(View { across: (a & 1) << 8 | u16::from(v), ..self.view }),
            0x3E00..=0x3FFF => self.look(View { smoothing: v & 3, ..self.view }),
            _ => {}
        }
    }

    fn look(&mut self, view: View) {
        if view != self.view {
            self.draw_before();
            self.view = view;
        }
    }

    /// A line starts.
    fn start_line(&mut self) {
        let y = self.y();
        // Both 6502s are interrupted by the line counter's bit for 32 lines.
        if y & 31 == 0 && (32..=256).contains(&y) {
            self.hear();
            let up = y & 32 == 0;
            self.irq = up;
            self.sound.board.irq = up;
        }
        self.raster.blank = y >= HEIGHT as i32;
    }

    fn draw_to(&mut self, last: i32) {
        let Some((first, last)) = self.raster.take(last) else { return };
        if first == 0 {
            self.above = [0; WIDTH];
        }
        let mut line = [0u16; WIDTH];
        for y in first..=last {
            if self.view.off {
                self.raster.line(y).fill([0, 0, 0, 0xFF]);
                continue;
            }
            self.field_row(&mut line, y as usize);
            self.object_row(&mut line, y as u8);
            self.raster.put(y, &line, &self.colors[..]);
        }
    }

    /// The characters, which give a colour's highest two bits, and the playfield, which gives the
    /// lowest four. The playfield has half the resolution both ways: each second pixel is made of
    /// its neighbours, and so is each line with the one above.
    fn field_row(&mut self, line: &mut [u16; WIDTH], y: usize) {
        let curve = usize::from(self.view.smoothing) << 8;
        let (across, down) = (&self.proms[curve..][..0x100], &self.proms[0x800 | curve..][..0x100]);
        let sy = y + usize::from(self.view.down);
        let bank = usize::from(self.view.bank) << 8;
        let mut left = 0u8;
        for x in (0..WIDTH).step_by(2) {
            let code = bank | usize::from(self.video[0x1000 + ((y & 0xF8) << 3 | x >> 3)]);
            let text = self.characters[code << 4 | (y & 7) << 1 | x >> 2 & 1];
            let text = text >> (if x & 2 == 0 { 4 } else { 0 });

            let sx = x + usize::from(self.view.across);
            let at = (sy & 0x1F0) << 1 | (sx & 0x1F0) >> 4;
            let more = usize::from(self.video[0x400 | at]);
            let code =
                usize::from(self.video[at]) | (more & 1) << 8 | (more & 8) << 6 | (more & 2) << 9;
            let sx = if more & 4 != 0 { sx ^ 15 } else { sx };
            let at = code << 4 | sy & 14 | sx >> 3 & 1;
            let bit = 7 - (sx >> 1 & 3);
            let (a, b) = (self.field[at] >> (bit - 4), self.field[0x8000 | at] >> (bit - 4));
            let pen = (a >> 4 & 1) << 3 | (a & 1) << 2 | (b >> 4 & 1) << 1 | b & 1;

            let between = across[usize::from(left << 4 | pen)] & 15;
            for (n, p) in [between, pen].into_iter().enumerate() {
                let smooth = down[usize::from(self.above[x + n] << 4 | p)] & 15;
                line[x + n] = u16::from(text >> (2 - n * 2) & 3) << 8 | u16::from(smooth);
                self.above[x + n] = p;
            }
            left = pen;
        }
    }

    /// The motion objects, which give a colour's middle four bits. The last is in front.
    fn object_row(&self, line: &mut [u16; WIDTH], y: u8) {
        let ram = &self.video[0x17C0..0x1900];
        for n in 0..0x30 {
            let flags = ram[n + 0x40];
            let tall = flags & 8 != 0;
            let rows = if tall { 32 } else { 16 };
            let top = 241u8.wrapping_sub(ram[n + 0x80]).wrapping_sub(if tall { 16 } else { 0 });
            let mut row = y.wrapping_sub(top);
            if row >= rows {
                continue;
            }
            if flags & 0x20 != 0 {
                row = rows - 1 - row;
            }
            let mut code = usize::from(ram[n])
                | usize::from(flags & 4) << 8
                | usize::from(flags & 0x40) << 3
                | usize::from(flags & 2) << 7;
            if tall {
                code &= !1;
            }
            let at = (code << 5) + usize::from(row) * 2;
            let left = usize::from(ram[n + 0x100]) + (usize::from(flags & 1) << 8) + 0x200 - 2;
            for i in 0..8 {
                let (a, b) = (self.objects[at + i / 4], self.objects[0x1_0000 | (at + i / 4)]);
                let bit = 3 - (i & 3);
                let pen = (a >> (bit + 4) & 1) << 3
                    | (a >> bit & 1) << 2
                    | (b >> (bit + 4) & 1) << 1
                    | b >> bit & 1;
                let x = (left + if flags & 0x10 != 0 { 7 - i } else { i }) & 0x1FF;
                if pen != 0 && x < WIDTH {
                    line[x] = line[x] & 0x30F | u16::from(pen) << 4;
                }
            }
        }
    }
}

/// A colour: three bits each of intensity, red, green and blue.
fn color(low: u8, high: u8) -> [u8; 4] {
    let v = u16::from(high & 15) << 8 | u16::from(low);
    let part = |shift: u16| (5 * (v >> shift & 7) * (v >> 9)) as u8;
    [part(6), part(3), part(0), 0xFF]
}

impl Bus for Board {
    #[inline(always)]
    fn read(&mut self, a: u16) -> u8 {
        self.now += 1;
        match a >> 13 {
            4.. => self.program[usize::from(a)],
            2 | 3 => self.program[0x1_0000 + (self.bank << 14 | usize::from(a & 0x3FFF))],
            1 => self.video[usize::from(a & 0x1FFF)],
            _ if a < 0x800 => self.ram[usize::from(a)],
            _ => self.io_read(a),
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u16, v: u8) {
        self.now += 1;
        if a < 0x800 {
            self.ram[usize::from(a)] = v;
        } else if a < 0x4000 {
            self.io_write(a, v);
        }
    }

    #[inline(always)]
    fn irq(&mut self) -> bool {
        self.irq
    }
}

/// The board with its processor.
pub struct Jedi {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    mixer: AudioMixer,
    audio: Vec<i16>,
    both: Vec<i16>,
}

impl Jedi {
    fn run(&mut self, until: u64) {
        let b = &mut self.board;
        let tracing = trace::active();
        while b.now < until {
            if tracing {
                write_trace(&self.cpu, b.now);
            }
            let from = self.cpu.pc;
            self.cpu.step(b);
            if !tracing && self.cpu.branched_back(from) && b.now < until {
                let board = &*b;
                let skipped = self.cpu.pass_wait(until - board.now, |a| match a {
                    0x8000.. => Some(board.program[usize::from(a)]),
                    0..0x800 => Some(board.ram[usize::from(a)]),
                    _ => None,
                });
                b.now += skipped;
            }
        }
    }

    fn restart(&mut self) {
        let b = &mut self.board;
        b.novram.copy_from_slice(&b.kept);
        b.recalled = true;
        b.irq = false;
        b.watchdog = 0;
        b.view = View::default();
        b.sound.hold(true);
        b.sound.board.irq = false;
        self.cpu.reset();
    }

    fn mix(&mut self, render: bool) {
        self.board.hear();
        let s = &mut self.board.sound.board;
        s.listen();
        // 735 samples to a sixtieth of a second.
        self.mixer.begin_frame((cab_sched::DEFAULT_SAMPLE_RATE / 60) as usize);
        if render {
            self.both.clear();
            let [a, b, c, d] = &s.pokeys;
            let heard = a.audio().iter().zip(b.audio()).zip(c.audio().iter().zip(d.audio()));
            for (((&a, &b), (&c, &d)), &voice) in heard.zip(&s.voices) {
                let middle = i32::from(a) + i32::from(b) + i32::from(voice);
                let side = |v: i16| (middle + i32::from(v)).clamp(-32768, 32767) as i16;
                self.both.extend([side(c), side(d)]);
            }
            self.mixer.mix_resampled_stereo(&self.both, 256);
        }
        for p in &mut s.pokeys {
            p.clear_audio();
        }
        s.voices.clear();
        self.audio.clear();
        self.audio.extend_from_slice(self.mixer.finish_frame(false));
    }
}

impl ArcadeDriver for Jedi {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        FAMILY_NAME.into()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let b = &mut self.board;
        let held = |p: usize, buttons: &[u16]| buttons.iter().any(|&x| input.pads[p].has(x));
        let fire =
            held(0, &[ArcadePad::BTN1, ArcadePad::START]) || input.triggers[0][1] >= PEDAL_DOWN;
        b.switches = [
            (0x01, held(0, &[ArcadePad::BTN3])),
            (0x02, fire),
            (0x04, held(0, &[ArcadePad::BTN2])),
            (0x10, input.service_active),
            (0x40, held(1, &[ArcadePad::COIN])),
            (0x80, held(0, &[ArcadePad::COIN])),
        ]
        .into_iter()
        .fold(0xF7, |v, (bit, on)| if on { v & !bit } else { v });
        let (x, y) = sticks::volts(input, 0);
        b.converter.inputs = [y, 0, x, 0];
        b.raster.begin(render_video);
        b.watchdog += 1;
        if b.watchdog >= WATCHDOG {
            self.restart();
        }
        for _ in 0..LINES {
            // The lines of the vertical blank before power on.
            if self.board.line >= 0 {
                self.board.start_line();
                self.run(line_at(self.board.line + 1));
            }
            self.board.line += 1;
        }
        self.board.draw_to(HEIGHT as i32 - 1);
        self.mix(render_audio);
    }

    fn reset(&mut self) {
        self.board.ram.fill(0);
        self.board.video.fill(0);
        self.board.colors.fill([0, 0, 0, 0xFF]);
        self.restart();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.board.raster.frame()
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"JEDI", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            b.ram.state(io);
            for v in b.video.iter_mut() {
                v.state(io);
            }
            b.novram.state(io);
            io.bytes(&mut b.kept);
            b.recalled.state(io);
            b.bank.state(io);
            b.view.across.state(io);
            b.view.down.state(io);
            b.view.bank.state(io);
            b.view.smoothing.state(io);
            b.view.off.state(io);
            b.converter.state(io);
            b.irq.state(io);
            b.watchdog.state(io);
            b.line.state(io);
            b.now.state(io);
            b.sound.cpu.state(io);
            b.sound.held.state(io);
            let s = &mut b.sound.board;
            s.ram.state(io);
            for p in &mut s.pokeys {
                p.state(io);
            }
            s.tms.state(io);
            s.command.state(io);
            s.answer.state(io);
            s.irq.state(io);
            s.speech.state(io);
            s.strobe.state(io);
            s.power.state(io);
            s.sample_at.state(io);
            s.speech_rest.state(io);
            s.filter.state.state(io);
            s.pokey_at.state(io);
            s.now.state(io);
            self.mixer.state(io);
            if io.loading() {
                b.bank = b.bank.min(2);
                b.view.smoothing &= 3;
                for i in 0..0x400 {
                    b.colors[i] = color(b.video[0x800 + i], b.video[0xC00 + i]);
                }
                b.sound.board.voices.clear();
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.board.kept)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        for (k, &d) in self.board.kept.iter_mut().zip(data) {
            *k = d;
        }
        self.board.novram.copy_from_slice(&self.board.kept);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.ram[..])
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        vec![
            ("Left stick, D-pad", "fly"),
            ("A, R2", "fire, start"),
            ("B, X", "thumb buttons"),
            ("Select", "coin"),
        ]
    }
}

/// Makes the board for a loaded set.
///
/// # Errors
/// When a region is missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    _config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let pokey = || {
        let mut p = Pokey::new();
        p.set_output(SOUND_CLOCK as u32, SAMPLE as u32, LOAD);
        p
    };
    // An erased chip but for 16 bytes, so that its sum is wrong and the game sets it up.
    let mut kept = vec![0xFF; 0x100];
    kept[0x50..0x60].fill(0);
    let region = |name: &str| roms.require_region(name).map(<[u8]>::to_vec);
    let sound = Sound {
        program: region("audiocpu")?,
        ram: Box::new([0; 0x800]),
        pokeys: [pokey(), pokey(), pokey(), pokey()],
        tms: Tms5220::new(Speech::Tms5220),
        command: Latch::default(),
        answer: Latch::default(),
        irq: false,
        speech: 0,
        strobe: true,
        power: false,
        sample_at: SAMPLE,
        speech_rest: 0,
        filter: LowPass::new(4000.0 / RATE),
        pokey_at: 0,
        voices: Vec::with_capacity(1024),
        now: 0,
    };
    let timing = Timing { width: WIDTH, height: HEIGHT, ..Timing::NTSC };
    let board = Board {
        program: region("maincpu")?,
        ram: Box::new([0; 0x800]),
        video: Box::new([0; 0x2000]),
        colors: Box::new([[0, 0, 0, 0xFF]; 0x400]),
        novram: Box::new(std::array::from_fn(|i| kept[i])),
        kept,
        recalled: true,
        bank: 0,
        view: View::default(),
        converter: Converter::new(CONVERSION),
        irq: false,
        watchdog: 0,
        switches: 0xF7,
        sound: SoundBoard { cpu: Cpu::new(Variant::Nmos), board: sound, held: true },
        line: HEIGHT as i64 - LINES,
        characters: region("tx_gfx")?,
        field: region("bg_gfx")?,
        objects: region("spr_gfx")?,
        proms: region("proms")?,
        raster: Raster::new(&timing),
        above: [0; WIDTH],
        // MAME's 6502 starts its first instruction in cycle 8, forge's in cycle 7.
        now: 1,
    };
    Ok(Box::new(Jedi {
        desc: roms.desc,
        cpu: Cpu::new(Variant::Nmos),
        board,
        mixer: AudioMixer::default(),
        audio: Vec::with_capacity(2048),
        both: Vec::with_capacity(2048),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_is_a_sixtieth_of_a_second() {
        assert_eq!(line_at(LINES * 60), CLOCK);
        assert_eq!(sound_at(CLOCK), SOUND_CLOCK);
    }

    #[test]
    fn a_colour_is_its_intensity_times_each_part() {
        assert_eq!(color(0xFF, 0x0F), [245, 245, 245, 0xFF]);
        // Red's highest bit is in the second byte.
        assert_eq!(color(0x00, 0x03), [5 * 4, 0, 0, 0xFF]);
        assert_eq!(color(0x38, 0x00), [0, 0, 0, 0xFF]);
    }
}
