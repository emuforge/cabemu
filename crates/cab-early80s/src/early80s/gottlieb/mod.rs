//! Gottlieb's 8088 boards (GG-1 to GG-3): Q*bert, Mad Planets, Krull, The Three Stooges and
//! the others of 1982 to 1984.
//!
//! Port of MAME 0.289's `src/mame/gottlieb/gottlieb.cpp` by Fabrice Frances, Nicola Salmoria
//! and Aaron Giles (BSD-3-Clause). The CPU is `forge-v30`'s 8088 at 5 MHz, the pixel clock too,
//! so that a frame of 318x256 pixels is 81,408 of its clocks. Vertical blank interrupts it
//! (NMI) and starts the frame; a write to the sound board stops it there, so that the board's
//! own CPU is brought up to that moment.

mod bins;
mod controls;
mod games;
mod knocker;
mod roms;
mod sound1;
mod sound2;
mod sp0250;
mod video;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use controls::{HopStick, Knob};
use forge_state::{StateIo, Stateful};
use forge_v30::{Bus, I8088};
use games::{By, Game, Latch, Low, SoundBoard, Special};
use knocker::Knocker;
pub use roms::ROM_SETS;
use sound1::Sound1;
use sound2::Sound2;
use video::{HEIGHT, Video, WIDTH};

use crate::registry::DriverFactory;
use crate::{
    ArcadeDriver, ArcadePad, ControlHint, Difficulty, DriverConfig, FrameInput, VideoFrame,
};

/// Pixels in a line, and lines in a frame.
const LINE: u64 = 318;
const LINES: u64 = 256;
/// Clocks in a frame.
const FRAME: u64 = LINE * LINES;
/// The CPU's and the pixels' clock.
const CLOCK: u64 = 5_000_000;
/// Frames without a write to the watchdog after which it resets the board.
const WATCHDOG: u8 = 16;

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "gottlieb", family_name: "Gottlieb 8088", create };

#[derive(Clone, Debug)]
enum Sound {
    One(Box<Sound1>),
    Two(Box<Sound2>),
}

impl Sound {
    /// The sound CPU's clock when the main CPU's 5 MHz shows `time`.
    fn clock_at(&self, time: u64) -> u64 {
        match self {
            Self::One(_) => time * sound1::CRYSTAL / (4 * CLOCK),
            Self::Two(_) => time * sound2::CLOCK / CLOCK,
        }
    }
}

/// What a write asks of the board between two instructions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ask {
    Sound(u8),
    Control(u8),
}

/// Everything on the main CPU's bus.
struct Board {
    low: Low,
    /// 0x0000..0x3000, the first 4 KiB of it battery backed.
    ram: Box<[u8; 0x3000]>,
    rom: Box<[u8; 0x10000]>,
    video: Video,
    ports: [u8; 5],
    knobs: [Knob; 2],
    ask: Option<Ask>,
    watchdog: u8,
}

impl Board {
    #[cold]
    #[inline(never)]
    fn read_device(&mut self, at: usize) -> u8 {
        match at {
            0x3800..=0x3FFF => self.video.map[at & 0x3FF],
            0x4000..=0x4FFF => self.video.chars[at & 0xFFF],
            0x5800..=0x5FFF => match at & 7 {
                p @ 0..=4 => self.ports[p],
                _ => 0xFF,
            },
            _ => 0xFF,
        }
    }

    #[inline(never)]
    fn write_device(&mut self, at: usize, value: u8) {
        match at {
            0x3000..=0x37FF => self.video.write_sprite(at & 0xFF, value),
            0x3800..=0x3FFF => self.video.map[at & 0x3FF] = value,
            0x4000..=0x4FFF => self.video.write_char(at & 0xFFF, value),
            0x5000..=0x57FF => self.video.write_palette(at & 0x1F, value),
            0x5800..=0x5FFF => match at & 7 {
                0 => self.watchdog = 0,
                1 => {
                    for k in &mut self.knobs {
                        k.clear();
                    }
                }
                2 => self.ask = Some(Ask::Sound(value)),
                3 => self.ask = Some(Ask::Control(value)),
                _ => {}
            },
            _ => {}
        }
    }

    /// The end of the RAM at the bottom.
    #[inline(always)]
    fn ram_end(&self) -> usize {
        match self.low {
            Low::RamRam => 0x3000,
            Low::RamRom => 0x2000,
            Low::RomRom => 0x1000,
        }
    }
}

impl Bus for Board {
    #[inline(always)]
    fn read_u8(&mut self, addr: u32) -> u8 {
        let at = (addr & 0xFFFF) as usize;
        if at < 0x3000 {
            // ROM pages were copied here.
            self.ram[at]
        } else if at >= 0x6000 {
            self.rom[at]
        } else {
            self.read_device(at)
        }
    }

    #[inline(always)]
    fn write_u8(&mut self, addr: u32, val: u8) {
        let at = (addr & 0xFFFF) as usize;
        if at < 0x3000 {
            if at < self.ram_end() {
                self.ram[at] = val;
            }
        } else {
            self.write_device(at, val);
        }
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        !(0x5000..0x6000).contains(&(addr & 0xFFFF))
    }

    #[inline(always)]
    fn stop_run(&self) -> bool {
        self.ask.is_some()
    }
}

struct Gottlieb {
    desc: &'static RomSetDesc,
    game: &'static Game,
    config: DriverConfig,
    cpu: I8088,
    board: Board,
    sound: Sound,
    knocker: Knocker,
    latch: u8,
    hop: HopStick,
    /// Frames started, and the CPU's clock at the start of the next one.
    frames: u64,
    start: i64,
    mixer: AudioMixer,
    sample_rem: u64,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let game = games::find(set.desc.shortname, set.desc.parent)
        .ok_or_else(|| format!("{}: not a game of this board", set.desc.shortname))?;
    let region = |name: &str| {
        set.region(name).ok_or_else(|| format!("{}: no region {name}", set.desc.shortname))
    };
    let main = region("maincpu")?;
    let mut rom = Box::new([0xFF; 0x10000]);
    rom[..main.len().min(0x10000)].copy_from_slice(&main[..main.len().min(0x10000)]);
    let audio = region("audiocpu")?;
    let sound = match game.sound {
        SoundBoard::Two => Sound::Two(Box::new(Sound2::new(
            audio.get(0xC000..0xE000).unwrap_or_default(),
            region("speechcpu")?.get(0xC000..0x10000).unwrap_or_default(),
        ))),
        kind => Sound::One(Box::new(Sound1::new(
            audio.get(0x6000..0x8000).unwrap_or_default(),
            kind == SoundBoard::OneSpeech,
        ))),
    };
    let video =
        Video::new(set.region("bgtiles").unwrap_or_default(), region("sprites")?, game.tiles);
    let mut board = Board {
        low: game.low,
        ram: Box::new([0; 0x3000]),
        rom,
        video,
        ports: [0xFF; 5],
        knobs: [Knob::default(); 2],
        ask: None,
        watchdog: 0,
    };
    // A fresh battery-backed RAM reads as ones.
    board.ram[..0x1000].fill(0xFF);
    let end = board.ram_end();
    let (ram, rom) = (&mut board.ram, &board.rom);
    ram[end..].copy_from_slice(&rom[end..0x3000]);
    Ok(Box::new(Gottlieb {
        desc: set.desc,
        game,
        config: *config,
        cpu: I8088::new(),
        board,
        sound,
        knocker: Knocker::default(),
        latch: 0,
        hop: HopStick::default(),
        frames: 0,
        start: -1,
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        sample_rem: 0,
    }))
}

impl Gottlieb {
    fn switches(&self, input: &FrameInput) -> u8 {
        if input.dip_a != 0 {
            return input.dip_a;
        }
        let mut s = self.game.switches;
        let mut set = |(mask, value): (u8, u8)| s = (s & !mask) | value;
        let levels = self.game.difficulty;
        let pick = match self.config.difficulty {
            Difficulty::Default => None,
            Difficulty::Easiest | Difficulty::Easy => levels.first(),
            Difficulty::Normal => levels.get(levels.len().saturating_sub(1) / 2),
            Difficulty::Hard => levels.get(levels.len().saturating_sub(2).max(1)),
            Difficulty::Hardest => levels.last(),
        };
        if let Some(&p) = pick {
            set(p);
        }
        if self.config.free_play
            && let Some(p) = self.game.free_play
        {
            set(p);
        }
        s
    }

    fn read_inputs(&mut self, input: &FrameInput) {
        // A stick is a D-pad too, but for what reads its angle.
        let mut sticks = *input;
        for p in 0..sticks.pads.len() {
            sticks.pads[p].0 |= controls::left_stick(input, p);
        }
        let mut one = self.game.idle[0];
        let mut four = self.game.idle[1];
        let second = controls::second_stick(input, 0);
        let pad = |p: usize, button: u16| {
            // R2 is the trigger of games whose right stick is busy.
            sticks.pads[p].has(button)
                || button == ArcadePad::BTN1
                    && matches!(self.game.special, Special::Knob(_))
                    && input.triggers[p][1] >= 64
        };
        for &(port, mask, low, by) in self.game.inputs {
            let held = match by {
                By::Pad(p, b) => pad(usize::from(p), b),
                By::Any(b) => pad(0, b) || pad(1, b),
                By::Second(i) => second[usize::from(i)],
                By::Test => input.service_active,
                By::TestSelect => input.pads[0].has(ArcadePad::SERVICE),
            };
            let bits = if port == 1 { &mut one } else { &mut four };
            if low && !held || !low && held {
                *bits |= mask;
            }
        }
        match self.game.special {
            Special::None => {}
            Special::Hop(bits, face) => {
                let mut hop = self.hop.read(input, 0, face);
                if hop == 0 {
                    // A second player at one panel can use a pad of their own.
                    hop = HopStick::default().read(input, 1, face);
                }
                for (i, bit) in bits.into_iter().enumerate() {
                    four |= if hop >> i & 1 != 0 { bit } else { 0 };
                }
            }
            Special::Wall(speed) => self.board.knobs[1].walk(input, speed),
            Special::Knob(speed) => self.board.knobs[1].turn(input, speed),
            Special::Ball(speed) => {
                for (axis, knob) in self.board.knobs.iter_mut().enumerate() {
                    knob.roll(input, axis, speed);
                }
            }
            Special::Stooges => {
                let player = match (self.latch >> 5) & 3 {
                    0 => Some(1),
                    1 => Some(2),
                    2 => Some(0),
                    _ => None,
                };
                four |= player.map_or(0x0F, |p: usize| {
                    [ArcadePad::UP, ArcadePad::RIGHT, ArcadePad::DOWN, ArcadePad::LEFT]
                        .iter()
                        .enumerate()
                        .fold(0, |v, (i, &b)| v | u8::from(sticks.pads[p].has(b)) << i)
                });
            }
        }
        let knob = |k: usize| match self.game.special {
            Special::Knob(_) | Special::Wall(_) if k == 1 => self.board.knobs[1].value(),
            Special::Ball(_) => self.board.knobs[k].value(),
            _ => 0xFF,
        };
        let (x, y) = (knob(0), knob(1));
        self.board.ports = [self.switches(input), one, x, y, four];
    }

    /// The 5 MHz clock at the CPU's present cycle, `from` being this frame's first.
    fn time(&self, from: i64, percent: u64) -> u64 {
        let ran = (self.cpu.cycles() as i64 - from).max(0) as u64 * 100 / percent;
        self.frames * FRAME + ran
    }

    /// Does what the last write asked for.
    fn answer(&mut self, time: u64) {
        match self.board.ask.take() {
            Some(Ask::Sound(value)) => {
                let at = self.sound.clock_at(time);
                match &mut self.sound {
                    Sound::One(s) => s.command(value, at),
                    Sound::Two(s) => s.command(value, at),
                }
            }
            Some(Ask::Control(value)) => {
                let video = &mut self.board.video;
                if video.control_changes_order(value) {
                    // The frame starts with the blanked lines 240 to 255.
                    let line = (time % FRAME) / LINE;
                    if let Some(shown) = line.checked_sub(LINES - HEIGHT as u64) {
                        video.draw_to(shown as usize + 1);
                    }
                }
                video.set_control(value);
                match self.game.latch {
                    Latch::Plain | Latch::Sticks => {}
                    Latch::Knocker => self.knocker.drive(value & 0x20 != 0),
                    Latch::SpriteBank => video.set_sprite_bank(value >> 4),
                }
                self.latch = value;
            }
            None => {}
        }
    }

    fn mix(&mut self) {
        // The output rate over the frame rate, kept exact.
        let num = u64::from(DEFAULT_SAMPLE_RATE) * FRAME + self.sample_rem;
        let n = (num / CLOCK) as usize;
        self.sample_rem = num % CLOCK;
        self.mixer.begin_frame(n);
        match &self.sound {
            Sound::One(s) => {
                let (dac, speech) = s.outputs();
                // The speech board's resistors give the chip four times the DAC's share.
                self.mixer.mix_resampled_mono(dac, if speech.is_some() { 51 } else { 64 });
                if let Some(speech) = speech {
                    self.mixer.mix_resampled_mono(speech, 205);
                }
            }
            Sound::Two(s) => {
                let [dac, psg, speech] = s.outputs();
                self.mixer.mix_resampled_mono(dac, 64);
                self.mixer.mix_resampled_mono(psg, 256);
                self.mixer.mix_resampled_mono(speech, 256);
            }
        }
        if self.game.latch == Latch::Knocker {
            let knock = self.knocker.render(n);
            if !knock.is_empty() {
                self.mixer.mix_mono(knock, 256);
            }
        }
        let _ = self.mixer.finish_frame(false);
    }
}

impl ArcadeDriver for Gottlieb {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let sound = match self.game.sound {
            SoundBoard::One => "6502, DAC",
            SoundBoard::OneSpeech => "6502, DAC, Votrax SC-01",
            SoundBoard::Two => "2x 6502, DAC, 2x AY-3-8913, SP0250",
        };
        format!("Gottlieb GG (8088 at 5 MHz; {sound})")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.read_inputs(input);
        self.board.video.begin_frame();
        match &mut self.sound {
            Sound::One(s) => s.begin_frame(render_audio),
            Sound::Two(s) => s.begin_frame(),
        }
        let percent = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let from = self.start;
        let end = from + (FRAME * percent / 100) as i64;
        if self.frames > 0 {
            self.cpu.raise_nmi();
            self.board.watchdog += 1;
            if self.board.watchdog > WATCHDOG {
                self.reset();
            }
        }
        while (self.cpu.cycles() as i64) < end {
            self.cpu.run(&mut self.board, end as u64);
            if self.board.ask.is_some() {
                let time = self.time(from, percent);
                self.answer(time);
            }
        }
        self.start = end;
        self.frames += 1;
        let until = self.sound.clock_at(self.frames * FRAME);
        match &mut self.sound {
            Sound::One(s) => {
                s.run_to(until);
                s.end_frame();
            }
            Sound::Two(s) => {
                s.run_to(until);
                s.end_frame();
            }
        }
        if render_video {
            self.board.video.draw_to(HEIGHT);
        }
        if render_audio {
            self.mix();
        }
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.board.watchdog = 0;
        self.board.ask = None;
        match &mut self.sound {
            Sound::One(s) => s.reset(),
            Sound::Two(s) => s.reset(),
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: WIDTH as u32, height: HEIGHT as u32, rgba: self.board.video.frame() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GTLB", 1, |io, _| {
            self.cpu.state(io);
            let end = self.board.ram_end();
            io.bytes(&mut self.board.ram[..end]);
            self.board.knobs.state(io);
            self.board.watchdog.state(io);
            self.latch.state(io);
            self.hop.state(io);
            self.frames.state(io);
            let mut start = self.start as u64;
            start.state(io);
            self.start = start as i64;
            self.sample_rem.state(io);
        });
        self.board.video.state(io);
        match &mut self.sound {
            Sound::One(s) => s.state(io),
            Sound::Two(s) => s.state(io),
        }
        self.knocker.state(io);
        self.mixer.state(io);
        if io.loading() {
            self.board.ask = None;
        }
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.board.ram[..0x1000])
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(0x1000);
        self.board.ram[..n].copy_from_slice(&data[..n]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        let end = self.board.ram_end();
        Some(&mut self.board.ram[..end])
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        self.game.hints.to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Q*bert's board with a program of ours: after its stack is set it counts NMIs at 0x80.
    fn board() -> Gottlieb {
        let mut board = Board {
            low: Low::RamRam,
            ram: Box::new([0; 0x3000]),
            rom: Box::new([0xFF; 0x10000]),
            video: Video::new(&[0; 0x2000], &[0; 0x8000], video::TileSource::Rom),
            ports: [0; 5],
            knobs: [Knob::default(); 2],
            ask: None,
            watchdog: 0,
        };
        // FFFF0: JMP 0000:A000. A000: MOV SP,1000h; MOV WORD [8],B000h; JMP $.
        board.rom[0xFFF0..0xFFF5].copy_from_slice(&[0xEA, 0x00, 0xA0, 0x00, 0x00]);
        let code = [0xBC, 0x00, 0x10, 0xC7, 0x06, 0x08, 0x00, 0x00, 0xB0, 0xEB, 0xFE];
        board.rom[0xA000..0xA000 + code.len()].copy_from_slice(&code);
        // B000: INC BYTE [80h]; MOV [5800h],AL; IRET.
        let nmi = [0xFE, 0x06, 0x80, 0x00, 0xA2, 0x00, 0x58, 0xCF];
        board.rom[0xB000..0xB000 + nmi.len()].copy_from_slice(&nmi);
        Gottlieb {
            desc: ROM_SETS[0],
            game: games::find("qbert", None).unwrap(),
            config: DriverConfig::default(),
            cpu: I8088::new(),
            board,
            sound: Sound::One(Box::new(Sound1::new(&[0xEA; 0x2000], true))),
            knocker: Knocker::default(),
            latch: 0,
            hop: HopStick::default(),
            frames: 0,
            start: -1,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            sample_rem: 0,
        }
    }

    #[test]
    fn each_frame_after_the_first_starts_with_one_nmi() {
        let mut g = board();
        for _ in 0..40 {
            g.step_frame(&FrameInput::default(), true, true);
        }
        assert_eq!(g.board.ram[0x80], 39);
        assert_eq!(g.cpu.cycles().div_ceil(FRAME), 40);
    }

    #[test]
    fn a_program_that_stops_feeding_the_watchdog_is_reset() {
        let mut g = board();
        g.board.rom[0xB004..0xB007].fill(0x90);
        for _ in 0..40 {
            g.step_frame(&FrameInput::default(), false, false);
        }
        // Reset by the 17th unanswered frame, twice; the count stays in RAM.
        assert!(g.board.ram[0x80] >= 36 && g.board.ram[0x80] < 39);
    }

    #[test]
    fn a_saved_board_goes_on_the_same() {
        let mut a = board();
        let mut held = FrameInput::default();
        held.pads[0] = ArcadePad(ArcadePad::UP);
        for _ in 0..7 {
            a.step_frame(&held, true, true);
        }
        let mut io = StateIo::save();
        a.state(&mut io);
        let bytes = io.into_bytes();
        let mut b = board();
        let mut io = StateIo::load(bytes);
        b.state(&mut io);
        assert_eq!(io.failed(), None);
        for _ in 0..5 {
            a.step_frame(&held, true, true);
            b.step_frame(&held, true, true);
            assert_eq!(a.board.ram, b.board.ram);
            assert_eq!(a.audio_samples(), b.audio_samples());
        }
    }
}
