//! The Cinematronics and Vectorbeam boards: a processor of TTL chips that draws each line with an
//! instruction, a latch of eight outputs, and a sound board of discrete parts for each game.
//!
//! Ported from MAME 0.289's `src/mame/cinematronics/cinemat.cpp`, `cinemat_v.cpp` and
//! `cinemat_a.cpp` (`BSD-3-Clause`, Aaron Giles).

use cab_board::beam::{self, BeamScreen, Stroke, Window};
use cab_board::drive::{self, Drive};
use cab_board::gun::AIM_ONE;
use cab_board::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};

use self::ccpu::{Bus, Cpu};
use self::games::{Beam, Extra, GAMES, Game, Key};
use super::overlay::Overlay;
use super::pad::{Dial, DialFeel, held, left, right, ways};
use crate::circuit::RATE;
use crate::circuit::player::Player;

mod ccpu;
mod games;
pub mod roms;
mod sheets;

/// The driver id of the boards.
pub const DRIVER_ID: &str = "cinemat";

/// The processor's clock, 19.923 MHz divided by 4.
const CLOCK: u64 = 19_923_000 / 4;
/// Its cycles in a frame: the clock goes through 17 stages of a counter.
const FRAME: u64 = 1 << 17;
/// Frames a second.
pub const REFRESH: f64 = CLOCK as f64 / FRAME as f64;

/// Which of the option switches each of the inputs 16 to 22 reads.
const SHUFFLE: [u8; 7] = [2, 5, 4, 3, 0, 1, 6];
/// Strokes in a frame at most.
const MOST: usize = 20_000;
/// The wheel's pattern for each of its seven places.
const WHEEL: [u8; 7] = [0xE, 0x6, 0x2, 0x0, 0x3, 0x7, 0xF];

/// What the processor is connected to.
struct Hw {
    game: &'static Game,
    /// The program at each of the processor's addresses.
    rom: Box<[u8; 0x1_0000]>,
    /// The inputs and switches; pressed is low.
    inputs: u16,
    switches: u8,
    coin: bool,
    /// The latch at 7J.
    latch: u8,
    /// The lines' colour and brightness.
    rgb: [u8; 3],
    level: u8,
    strokes: Vec<Stroke>,
    /// Tail Gunner's stick, or Boxing Bugs' dial in the first.
    stick: [u16; 2],
    sound: Player,
    heard: [Option<usize>; 8],
}

impl Bus for Hw {
    #[inline(always)]
    fn program(&self, address: u16) -> u8 {
        self.rom[usize::from(address)]
    }

    fn input(&mut self, port: u8, _at: u64) -> bool {
        match port {
            0..12 => self.inputs >> port & 1 != 0,
            12..16 if self.game.extra == Extra::Dial => {
                let half = if self.latch & 0x80 == 0 { 4 } else { 0 };
                self.stick[0] >> (port - 12 + half) & 1 != 0
            }
            12..16 => self.inputs >> port & 1 != 0,
            23 => !self.coin,
            _ => self.switches >> SHUFFLE[usize::from(port - 16)] & 1 != 0,
        }
    }

    fn output(&mut self, port: u8, level: bool, x: i16, at: u64) {
        let bit = 1 << port;
        let was = self.latch;
        self.latch = was & !bit | if level { bit } else { 0 };
        if self.latch == was {
            return;
        }
        match port {
            5 => self.coin &= !level,
            6 => self.set_beam(level, x),
            _ => {}
        }
        if self.game.sound.2 & bit != 0 {
            // Any change sets all of the board's inputs.
            for (i, input) in self.heard.iter().enumerate() {
                if let Some(input) = input {
                    self.sound.set(*input, self.latch >> i & 1 != 0, at);
                }
            }
        }
    }

    fn outside(&mut self, x: i16) -> bool {
        let axis = usize::from(self.latch & 0x80 == 0);
        self.stick[axis].wrapping_sub(x as u16) < 0x800
    }

    fn line(&mut self, from: (i16, i16), to: (i16, i16), shift: u8) {
        if self.strokes.len() >= MOST {
            return;
        }
        // How often NV doubled a dot says how long the beam rests on it.
        let dot = from == to;
        let light = if dot { (0x1FF * u32::from(shift) / 8).min(255) } else { 255 };
        let level = (u32::from(self.level) * light / 255) as u8;
        let dwell = if dot { (shift * 12).min(96) } else { 0 };
        let (w, h) = self.game.screen;
        let place = |(x, y): (i16, i16)| {
            let x = i32::from(x);
            (if self.game.mirrored { w - x } else { x } << 16, (h - i32::from(y)) << 16)
        };
        self.strokes.push(Stroke { from: place(from), to: place(to), rgb: self.rgb, level, dwell });
    }
}

impl Hw {
    /// Output 6: bright or dim, or (as it rises) the brightness or colour that X holds.
    fn set_beam(&mut self, level: bool, x: i16) {
        let x = x as u16;
        match self.game.beam {
            Beam::Two => self.level = if level { 0x80 } else { 0xFF },
            _ if !level => {}
            Beam::Sixteen => self.level = ((x & 15) * 16 + 15) as u8,
            Beam::SixtyFour => {
                self.level = ((u32::from(!x >> 2 & 0x3F) + 1) * 255 / 64) as u8;
            }
            Beam::Colour => self.rgb = [0, 4, 8].map(|s| (!x >> s & 15) as u8 * 17),
        }
    }
}

/// A linear tone: the boards' levels are the monitor's.
const TONE: [u8; 256] =
    beam::tone(&[0, 17, 34, 51, 68, 85, 102, 119, 136, 153, 170, 187, 204, 221, 238, 255]);

/// A board.
pub struct Cinematronics {
    set: &'static RomSetDesc,
    cpu: Cpu,
    hw: Hw,
    screen: BeamScreen,
    overlay: Overlay,
    mixer: AudioMixer,
    /// The strokes shown.
    shown: Vec<Stroke>,
    coined: bool,
    /// Speed Freak's gear, Space Wars' option, and what was pressed to change them.
    choice: u8,
    changing: u16,
    /// How far the D-pad pushes Tail Gunner's stick.
    pushed: [i32; 2],
    dial: Dial,
}

impl Cinematronics {
    /// Builds the board of `roms`' game.
    ///
    /// # Errors
    /// When a ROM region is missing or the game is not one of these.
    pub fn new(roms: &LoadedRomSet) -> Result<Self, String> {
        let name = roms.desc.canonical_parent();
        let game =
            GAMES.iter().find(|g| g.name == name).ok_or_else(|| format!("{name}: no game"))?;
        let mut rom = roms.require_region("maincpu")?.to_vec();
        rom.resize(0x8000, 0xFF);
        let prom = roms.region("sound:prom").unwrap_or(&[]);
        let (net, gain, _) = game.sound;
        let sound = Player::new(net, &[prom], gain, (19_923_000, 4));
        let heard = std::array::from_fn(|i| sound.circuit.input(&format!("I_OUT_{i}")));
        let spec = roms.desc.screen;
        let pixels = (spec.width as usize, spec.height as usize);
        let (w, h) = game.screen;
        Ok(Self {
            set: roms.desc,
            cpu: Cpu::new(game.jumper),
            hw: Hw {
                game,
                rom: {
                    let mut at = Box::new([0; 0x1_0000]);
                    for (address, byte) in at.iter_mut().enumerate() {
                        let a = address & usize::from(game.mask);
                        *byte = rom[if game.halves { a & 0xFFF | (a & 0x2000) >> 1 } else { a }];
                    }
                    at
                },
                inputs: 0xFFFF,
                switches: game.options,
                coin: false,
                latch: 0,
                rgb: [255; 3],
                level: 0xFF,
                strokes: Vec::new(),
                stick: [0x800; 2],
                sound,
                heard,
            },
            screen: BeamScreen::new(pixels.0, pixels.1, Window { x: 0, y: 0, w, h }, &[], TONE),
            overlay: Overlay::new(game.sheet, game.screen, pixels),
            mixer: AudioMixer::new(RATE),
            shown: Vec::new(),
            coined: false,
            choice: 1,
            changing: 0,
            pushed: [0; 2],
            dial: Dial::default(),
        })
    }

    fn set_inputs(&mut self, input: &FrameInput) {
        let game = self.hw.game;
        let mut low = 0u32;
        let thrust = |p: usize| {
            held(input, p, ArcadePad::BTN2)
                || held(input, p, ArcadePad::UP)
                || input.triggers[p][1] > 40
        };
        for &(at, p, key) in game.switches {
            let [up, down, ..] = ways(input.axes[p][0], input.axes[p][1]);
            let on = match key {
                Key::Left => left(input, p),
                Key::Right => right(input, p),
                Key::Up => up || held(input, p, ArcadePad::UP),
                Key::Down => down || held(input, p, ArcadePad::DOWN),
                Key::Button(n) => held(input, p, ArcadePad::BTN1 << (n - 1)),
                Key::Thrust => thrust(p),
                Key::Start => input.pads[p].has(ArcadePad::START),
            };
            low |= u32::from(on) << at;
        }
        let pad = input.pads[0].0;
        let pressed = pad & !std::mem::replace(&mut self.changing, pad);
        match game.extra {
            Extra::None => {}
            Extra::Options => {
                // L1 and R1 step through the ten buttons and press the one that they come to; start
                // presses it again.
                if pressed & ArcadePad::BTN6 != 0 {
                    self.choice = (self.choice + 1) % 10;
                }
                if pressed & ArcadePad::BTN5 != 0 {
                    self.choice = (self.choice + 9) % 10;
                }
                if pad & (ArcadePad::BTN5 | ArcadePad::BTN6 | ArcadePad::START) != 0 {
                    const AT: [u8; 10] = [11, 4, 6, 0, 2, 10, 5, 7, 1, 3];
                    low |= 1 << AT[usize::from(self.choice)];
                }
                low |= u32::from(pad & ArcadePad::BTN4 != 0) << 22;
            }
            Extra::Speeds => {
                // How far the stick is pushed chooses the sight's speed, when no button does.
                for (p, at) in [(0, [14, 12, 9]), (1, [8, 13, 15])] {
                    let buttons = ArcadePad::BTN2 | ArcadePad::BTN3 | ArcadePad::BTN4;
                    let [x, y, ..] = input.axes[p].map(|a| i32::from(a).abs());
                    let speed = match x.max(y) {
                        0..8_000 => continue,
                        8_000..18_000 => 0,
                        18_000..29_000 => 1,
                        _ => 2,
                    };
                    if input.pads[p].0 & buttons == 0 {
                        low |= 1 << at[speed];
                    }
                }
            }
            Extra::Skill => {
                for (button, at) in
                    [(ArcadePad::BTN1, 0), (ArcadePad::BTN2, 2), (ArcadePad::BTN3, 6)]
                {
                    low |= u32::from(pad & button != 0) << at;
                }
            }
            Extra::Wheel => {
                let d = Drive::read(input, 0);
                if pressed & ArcadePad::BTN6 != 0 {
                    self.choice = (self.choice + 1).min(4);
                }
                if pressed & ArcadePad::BTN5 != 0 {
                    self.choice = (self.choice - 1).max(1);
                }
                let turn = ((i32::from(d.steer) * 7 / 0x8000) + 3).clamp(0, 6);
                let wheel = u32::from(WHEEL[turn as usize]);
                // The lever closes one of three switches; in the fourth gear none.
                let lever = if self.choice <= 3 { 1 << (3 + self.choice) } else { 0 };
                low |= !wheel & 15 | lever | u32::from(d.gas_on()) << 8;
            }
            Extra::Pads => {
                for p in 0..2 {
                    let key = pad_key(input, p);
                    let sets: [(u16, u8); 4] = if p == 0 {
                        [(0x155, 0), (0x1A1, 9), (0x093, 12), (0x048, 14)]
                    } else {
                        [(0x1A1, 8), (0x155, 10), (0x093, 13), (0x048, 15)]
                    };
                    for (keys, at) in sets {
                        low |= u32::from(key & keys != 0) << at;
                    }
                    for (button, at) in [
                        (ArcadePad::BTN5, 11),
                        (ArcadePad::BTN6, 4),
                        (ArcadePad::BTN3, 6),
                        (ArcadePad::BTN4, 5),
                    ] {
                        low |= u32::from(held(input, p, button)) << at;
                    }
                }
            }
            Extra::Stick => {
                low |= u32::from(input.guns[0].fire) << 5;
                low |= u32::from(input.guns[0].second || input.triggers[0][0] > 40) << 6;
                self.aim(input);
            }
            Extra::Dial => {
                let feel = DialFeel { full: 6 * 256, least: 48, tap: 256, mouse: 400 };
                let by = self.dial.turn(input, 0, feel);
                self.hw.stick[0] = self.hw.stick[0].wrapping_sub(by as u16) & 0xFF;
            }
        }
        self.hw.inputs = !(low as u16);
        self.hw.switches = (game.options | 0x80) & !((low >> 16) as u8);
        let coin = input.pads[0].has(ArcadePad::COIN) || input.pads[1].has(ArcadePad::COIN);
        if coin {
            self.hw.switches &= 0x7F;
            self.hw.coin |= !self.coined;
        }
        self.coined = coin;
    }

    /// Tail Gunner's sight is where its stick is: the pad's stick, or the mouse or a finger, whose
    /// place the sight goes to. The D-pad moves the stick at a hand's speed, and it springs back.
    fn aim(&mut self, input: &FrameInput) {
        let (p, gun) = (&input.pointer, &input.guns[0]);
        let one = |v: f32| (f64::from(v.clamp(0.0, 1.0)) * f64::from(AIM_ONE)).round() as i32;
        let pointed = p.on_screen && (one(p.x), one(p.y)) == (gun.x, gun.y);
        // The stick's travel, and what of it the picture's width and height are.
        let (wide, tall) = if pointed { (4_100, 3_076) } else { (2 * REACH, 2 * REACH) };
        let from = |v: i32, size: i32| {
            (i64::from(v - AIM_ONE / 2) * i64::from(size) / i64::from(AIM_ONE)) as i32
        };
        let ways = [
            (ArcadePad::LEFT, ArcadePad::RIGHT, from(gun.x, wide)),
            (ArcadePad::DOWN, ArcadePad::UP, -from(gun.y, tall)),
        ];
        for (i, (low, high, at)) in ways.into_iter().enumerate() {
            let way = i32::from(held(input, 0, high)) - i32::from(held(input, 0, low));
            self.pushed[i] += (way * REACH - self.pushed[i]).clamp(-0x80, 0x80);
            self.hw.stick[i] = (0x800 + (at + self.pushed[i]).clamp(-REACH, REACH)) as u16;
        }
    }
}

/// How far Tail Gunner's stick goes from its middle.
const REACH: i32 = 0x600;

/// The keys that player `p` holds on one of Sundance's pads of nine: the one that the stick points at,
/// or the middle one.
fn pad_key(input: &FrameInput, p: usize) -> u16 {
    let [up, down, left, right] = ways(input.axes[p][0], input.axes[p][1]);
    let on = |way: bool, button: u16| i32::from(way || held(input, p, button));
    let x = on(right, ArcadePad::RIGHT) - on(left, ArcadePad::LEFT);
    let y = on(down, ArcadePad::DOWN) - on(up, ArcadePad::UP);
    if x == 0 && y == 0 && !held(input, p, ArcadePad::BTN2) {
        return 0;
    }
    1 << ((y + 1) * 3 + x + 1)
}

/// Registry constructor for [`Cinematronics`].
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    _config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Cinematronics::new(roms)?))
}

impl ArcadeDriver for Cinematronics {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.set
    }

    fn hardware_summary(&self) -> String {
        "Cinematronics vector: CCPU at 4.98 MHz, discrete sound".into()
    }

    fn reset(&mut self) {
        let hw = &mut self.hw;
        self.cpu = Cpu::new(hw.game.jumper);
        (hw.coin, hw.latch, hw.rgb, hw.level) = (false, 0, [255; 3], 0xFF);
        hw.strokes.clear();
        hw.stick = [if hw.game.extra == Extra::Dial { 0 } else { 0x800 }; 2];
        hw.sound.reset();
        self.shown.clear();
        self.mixer.reset();
        (self.choice, self.changing, self.coined) = (1, 0, false);
        self.pushed = [0; 2];
        self.screen.show(&[]);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.set_inputs(input);
        let end = (self.cpu.cycles() / FRAME + 1) * FRAME;
        let hw = &mut self.hw;
        hw.sound.begin_frame();
        hw.strokes.clear();
        self.cpu.frame();
        self.cpu.run(hw, end);
        hw.sound.run_to(end);
        std::mem::swap(&mut hw.strokes, &mut self.shown);
        if render_audio {
            let samples = hw.sound.samples();
            self.mixer.begin_frame(samples.len());
            self.mixer.mix_mono(samples, 256);
            self.mixer.finish_frame(false);
        }
        if render_video {
            self.screen.show(self.overlay.tint(&self.shown));
            self.overlay.lit(self.screen.rgba(), &self.shown);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.screen.width(),
            height: self.screen.height(),
            rgba: self.overlay.picture(self.screen.rgba()),
        }
    }

    fn audio_sample_rate(&self) -> u32 {
        RATE
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.cpu.ram)
    }

    fn light_guns(&self) -> usize {
        usize::from(self.hw.game.extra == Extra::Stick)
    }

    fn game_draws_sights(&self) -> bool {
        true
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        match self.hw.game.extra {
            Extra::Wheel => drive::hints(drive::Shifter::UpDown, false, &[]),
            _ => self.hw.game.hints.to_vec(),
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CINE", 2, |io, _| {
            let hw = &mut self.hw;
            self.cpu.state(io);
            hw.inputs.state(io);
            hw.switches.state(io);
            hw.coin.state(io);
            hw.latch.state(io);
            hw.rgb.state(io);
            hw.level.state(io);
            hw.stick.state(io);
            hw.sound.state(io);
            self.shown.state(io);
            self.coined.state(io);
            self.choice.state(io);
            self.changing.state(io);
            self.pushed.state(io);
            self.dial.state(io);
            self.mixer.state(io);
            self.screen.state(io);
            if io.loading() {
                self.choice = self.choice.min(9);
                self.overlay.relight(self.screen.rgba());
            }
        });
    }
}
