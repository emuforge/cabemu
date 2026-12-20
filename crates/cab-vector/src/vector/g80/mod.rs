//! Sega's G80 system with the XY (vector) boards: a Z80 whose writes a security chip moves around,
//! a vector generator that draws a list 40 times a second, and a game's own sound boards.
//!
//! Ported from MAME 0.289's `src/mame/sega/segag80v.cpp` and `segag80v.h` (`BSD-3-Clause`, Aaron
//! Giles).

use cab_board::beam::{self, BeamScreen, Stroke, Window};
use cab_board::{
    ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame, trace,
};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use self::effects::Effects;
use self::security::Chip;
use self::speech::Speech;
use self::usb::Usb;
use super::pad::{Dial, DialFeel, bit, held, left, right};
use crate::circuit::RATE;

mod effects;
pub mod roms;
mod security;
mod speech;
mod usb;
mod video;

/// The driver id of the board.
pub const DRIVER_ID: &str = "sega_g80v";

/// The processor's clock: the video crystal of 15.46848 MHz divided by 4.
pub const CLOCK: u64 = 15_468_480 / 4;
/// Processor cycles between two interrupts: the crystal divided by 3 and by `1F788` hexadecimal.
const FRAME: u64 = CLOCK / 40;
/// Wait states that the memory boards add to a memory cycle, and to an opcode's, whose /MREQ falls
/// twice. How many is not certain: these are MAME's, at which the games have the speed known.
const WAITS: u32 = 2;
const OPCODE_WAITS: u32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Game {
    Eliminator,
    Eliminator4,
    SpaceFury,
    Zektor,
    TacScan,
    StarTrek,
}

/// What the processor is connected to.
struct Hw {
    game: Game,
    rom: Box<[u8; 0xC000]>,
    ram: Box<[u8; 0x800]>,
    vram: Box<[u8; 0x1000]>,
    chip: Chip,
    /// The last access was to the sound board's RAM, which adds no waits.
    quick: bool,
    /// Cycles that the processor is stopped for.
    held: u64,
    /// The address of the `LD (nn),A` that runs, if one does.
    store: Option<u16>,
    /// The inputs as the schematics number them: D7 and D6, D5 and D4, D3 and D2, D1 and D0.
    ports: [u8; 4],
    controls: u8,
    coins: u8,
    /// The flip-flops behind /INT: a coin, and the generator's frame.
    coin: bool,
    edge: bool,
    nmi: bool,
    factors: [u8; 2],
    product: u16,
    select: u8,
    /// The dial's count, and which way it turned last.
    count: u8,
    back: bool,
    /// When the generator is done drawing.
    drawn: u64,
    effects: Option<Effects>,
    speech: Option<Speech>,
    usb: Option<Usb>,
}

impl Hw {
    /// `at` on a board whose clock runs at `hz`.
    fn on(at: u64, hz: u64) -> u64 {
        (u128::from(at) * u128::from(hz) / u128::from(CLOCK)) as u64
    }

    fn port(&self, offset: u16, at: u64) -> u8 {
        let offset = offset & 3;
        let drawing = bit(0x20, at < self.drawn);
        let mut out = 0;
        for (i, port) in self.ports.iter().enumerate() {
            let port = if i == 0 { port & !0x20 | drawing } else { *port };
            let pair = (port >> offset & 1) << 1 | (port >> (offset + 4) & 1);
            out |= pair << (6 - 2 * i);
        }
        out
    }

    fn controls(&self) -> u8 {
        match self.game {
            Game::Eliminator4 => match self.select & 15 {
                14 => !self.controls,
                15 => !self.coins,
                _ => 0xFF,
            },
            Game::Zektor | Game::TacScan | Game::StarTrek if self.select & 1 == 0 => {
                !(self.count << 1 | u8::from(self.back))
            }
            _ => self.controls,
        }
    }

    /// The generator starts on its list, and interrupts.
    fn frame(&mut self, at: u64, sines: &[u8], strokes: &mut Vec<Stroke>) {
        let clocks = video::draw(&self.vram, sines, strokes);
        self.drawn = at + clocks as u64 * 3 / 2;
        self.edge = true;
    }
}

impl Bus for Hw {
    #[inline(always)]
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        let op = self.read(address, at);
        self.store = (op == 0x32).then_some(address);
        op
    }

    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if let Some(v) = self.rom.get(usize::from(address)) {
            return *v;
        }
        match address {
            0xC800..=0xCFFF => self.ram[usize::from(address & 0x7FF)],
            0xE000..=0xEFFF => self.vram[usize::from(address & 0xFFF)],
            0xD000..=0xDFFF => {
                self.quick = self.usb.is_some();
                self.usb.as_ref().map_or(0, |u| u.read(address))
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let address = match self.store.take() {
            Some(pc) => address & 0xFF00 | u16::from(self.chip.low(pc, address as u8)),
            None => address,
        };
        match address {
            0xC800..=0xCFFF => self.ram[usize::from(address & 0x7FF)] = value,
            0xE000..=0xEFFF => self.vram[usize::from(address & 0xFFF)] = value,
            0xD000..=0xDFFF => {
                if let Some(u) = &mut self.usb {
                    self.quick = true;
                    u.write(address, value);
                }
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port as u8 {
            0x3F => {
                // MAME stops the processor for 200 cycles here, to keep its two in step. The board
                // does not, so this one does it only to be compared.
                self.held = if trace::comparing() { 200 } else { 0 };
                self.usb.as_mut().map_or(0, |u| u.status(Self::on(at, usb::CLOCK)))
            }
            0xBE => {
                let low = self.product as u8;
                self.product >>= 8;
                low
            }
            p @ 0xF8..=0xFB => self.port(u16::from(p), at),
            0xFC => self.controls(),
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port as u8 {
            0x38 => {
                if let Some(s) = &mut self.speech {
                    s.command(value, Self::on(at, speech::CLOCK));
                }
            }
            0x3B => {
                if let Some(s) = &mut self.speech {
                    s.control(value);
                }
            }
            p @ 0x3C..=0x3F => {
                if let Some(e) = &mut self.effects {
                    if p >= 0x3E {
                        e.write(usize::from(p & 1), value, at);
                    } else {
                        e.write_psg(p & 1 != 0, value, at);
                    }
                } else if let (Some(u), 0x3F) = (&mut self.usb, p) {
                    u.command(value, Self::on(at, usb::CLOCK));
                }
            }
            p @ (0xBD | 0xBE) => {
                self.factors[usize::from(p - 0xBD)] = value;
                if p == 0xBE {
                    self.product = u16::from(self.factors[0]) * u16::from(value);
                }
            }
            0xF8 => self.select = value,
            _ => {}
        }
        0
    }

    #[inline(always)]
    fn int(&mut self, _at: u64) -> bool {
        self.coin || self.edge
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        // Both flip-flops are set between two runs only.
        if self.coin || self.edge { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.coin = false;
        self.edge = false;
        0xFF
    }

    fn bus_request(&mut self, _at: u64) -> u64 {
        std::mem::take(&mut self.held)
    }

    fn nmi(&mut self, _at: u64) -> bool {
        std::mem::take(&mut self.nmi)
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.nmi { at } else { u64::MAX }
    }

    #[inline(always)]
    fn refresh(&mut self, _at: u64) -> u32 {
        OPCODE_WAITS
    }

    #[inline(always)]
    fn memory_waits(&mut self) -> u32 {
        if std::mem::take(&mut self.quick) { 0 } else { WAITS }
    }

    fn has_waits(&self) -> bool {
        true
    }
}

/// The colour monitor's brightness: the generator's beam is on or off.
const TONE: [u8; 256] =
    beam::tone(&[0, 17, 34, 51, 68, 85, 102, 119, 136, 153, 170, 187, 204, 221, 238, 255]);

/// The board.
pub struct G80Vector {
    set: &'static RomSetDesc,
    cpu: Cpu,
    hw: Hw,
    sines: Vec<u8>,
    strokes: Vec<Stroke>,
    screen: BeamScreen,
    mixer: AudioMixer,
    dials: [Dial; 2],
    service: bool,
    /// The four players' coins in the last frame.
    coined: [bool; 4],
}

impl G80Vector {
    /// Builds the board of `roms`' game.
    ///
    /// # Errors
    /// When a ROM region is missing.
    pub fn new(roms: &LoadedRomSet) -> Result<Self, String> {
        let game = match roms.desc.shortname {
            "elim4" | "elim4p" => Game::Eliminator4,
            _ => match roms.desc.canonical_parent() {
                "elim2" => Game::Eliminator,
                "zektor" => Game::Zektor,
                "tacscan" => Game::TacScan,
                "startrek" => Game::StarTrek,
                _ => Game::SpaceFury,
            },
        };
        let mut rom = Box::new([0; 0xC000]);
        for (to, from) in rom.iter_mut().zip(roms.require_region("maincpu")?) {
            *to = *from;
        }
        let speech = match game {
            Game::SpaceFury | Game::Zektor | Game::StarTrek => Some(Speech::new(
                roms.require_region("speech:cpu")?,
                roms.require_region("speech:data")?,
            )),
            _ => None,
        };
        let effects = match game {
            Game::SpaceFury => Some((include_str!("../../netlists/spacfury.net"), 1.0)),
            Game::Eliminator | Game::Eliminator4 => {
                Some((include_str!("../../netlists/elim.net"), 0.15))
            }
            Game::Zektor => Some((include_str!("../../netlists/zektor.net"), 0.15 * 0.7)),
            _ => None,
        };
        let screen = roms.desc.screen;
        let (w, h) = (screen.width as usize, screen.height as usize);
        Ok(Self {
            set: roms.desc,
            cpu: cab_board::z80::power_on(),
            hw: Hw {
                game,
                rom,
                ram: Box::new([0; 0x800]),
                vram: Box::new([0; 0x1000]),
                chip: match game {
                    Game::Eliminator => Chip::S70,
                    Game::SpaceFury | Game::StarTrek => Chip::S64,
                    Game::Eliminator4 | Game::TacScan => Chip::S76,
                    Game::Zektor => Chip::S82,
                },
                quick: false,
                held: 0,
                store: None,
                ports: [0xFF; 4],
                controls: 0,
                coins: 0xFF,
                coin: false,
                edge: false,
                nmi: false,
                factors: [0; 2],
                product: 0,
                select: 0,
                count: 0,
                back: false,
                drawn: 0,
                effects: effects.map(|(net, gain)| Effects::new(net, gain)),
                speech,
                usb: matches!(game, Game::TacScan | Game::StarTrek).then(Usb::new),
            },
            sines: roms.require_region("proms")?.to_vec(),
            strokes: Vec::new(),
            screen: BeamScreen::new(
                w,
                h,
                Window { x: 0, y: 0, w: video::WIDE, h: video::HIGH },
                &[],
                TONE,
            ),
            mixer: AudioMixer::new(RATE),
            dials: Default::default(),
            service: false,
            coined: [false; 4],
        })
    }

    fn set_inputs(&mut self, input: &FrameInput) {
        let hw = &mut self.hw;
        let any = |b: u16| held(input, 0, b) || held(input, 1, b);
        let coin = [0, 1, 2, 3].map(|p| input.pads[p].has(ArcadePad::COIN));
        let start = [0, 1].map(|p| input.pads[p].has(ArcadePad::START));
        // Pressed is low on the first two ports, and high on the one with the controls, unless
        // noted.
        let mut d7d6 = bit(0x01, coin[0]) | bit(0x10, coin[1]);
        let mut d5d4 = bit(0x02, start[0]) | bit(0x20, start[1]);
        let mut d3d2;
        let mut d1d0 = 0x33;
        // A turn of the ship takes 128 steps in Zektor, and about 500 and 1,000 in the others.
        let (full, mouse) = match hw.game {
            Game::Zektor => (4, 400),
            Game::TacScan => (12, 1200),
            _ => (18, 2000),
        };
        let turns = DialFeel { full: full * 256, least: 64, tap: full * 48, mouse };
        let controls;
        match hw.game {
            Game::Eliminator => {
                d7d6 |= bit(0x40, left(input, 0));
                d5d4 |= bit(0x04, right(input, 0))
                    | bit(0x08, held(input, 0, ArcadePad::BTN1))
                    | bit(0x40, thrust(input, 0))
                    | bit(0x80, left(input, 1));
                d3d2 = 0x47;
                controls = bit(0x01, held(input, 1, ArcadePad::BTN1))
                    | bit(0x02, thrust(input, 1))
                    | bit(0x04, right(input, 1));
            }
            Game::Eliminator4 => {
                // A coin is seen for one frame, on its own line and on one for all four.
                let mut new = [false; 4];
                for (p, new) in new.iter_mut().enumerate() {
                    *new = coin[p] && !self.coined[p];
                }
                self.coined = coin;
                let any = new != [false; 4];
                let buttons = |p: usize| {
                    bit(0x01, held(input, p, ArcadePad::BTN1))
                        | bit(0x02, thrust(input, p))
                        | bit(0x04, right(input, p))
                        | bit(0x08, left(input, p))
                };
                let two = buttons(1);
                d7d6 = bit(0x01, any) | bit(0x40, two & 1 != 0);
                d5d4 = two & 0x0E | buttons(0) << 4;
                d3d2 = 0x47;
                d1d0 = 0x1F;
                controls = !(buttons(3) | buttons(2) << 4);
                hw.coins = 0xFF;
                for (i, c) in new.iter().enumerate() {
                    hw.coins &= !bit(1 << i, *c);
                }
            }
            Game::SpaceFury => {
                // Two players take turns: the second player's pad plays too.
                d5d4 |= bit(0x04, left(input, 0) || left(input, 1))
                    | bit(0x08, any(ArcadePad::BTN1))
                    | bit(0x40, right(input, 0) || right(input, 1))
                    | bit(0x80, thrust(input, 0) || thrust(input, 1));
                d3d2 = 0x8D;
                controls = 0xE0;
            }
            Game::Zektor | Game::TacScan | Game::StarTrek => {
                d5d4 = 0;
                d3d2 = 0x8D;
                let trek = hw.game == Game::StarTrek;
                let gas = any(ArcadePad::BTN2) || input.triggers[..2].iter().any(|t| t[1] > 40);
                let mut pressed = bit(0x01, start[0])
                    | bit(0x02, start[1])
                    | bit(if trek { 0x08 } else { 0x04 }, any(ArcadePad::BTN1))
                    | bit(if trek { 0x04 } else { 0x08 }, gas);
                if trek {
                    pressed |= bit(0x10, any(ArcadePad::BTN3) || any(ArcadePad::BTN6))
                        | bit(0x20, any(ArcadePad::BTN4) || any(ArcadePad::BTN5));
                }
                controls = pressed;
                let by = self.dials[0].turn(input, 0, turns) + self.dials[1].turn(input, 1, turns);
                if by != 0 {
                    hw.back = by < 0;
                    hw.count = hw.count.wrapping_add(by.unsigned_abs().min(127) as u8);
                }
            }
        }
        if input.dip_a != 0 {
            d3d2 = input.dip_a;
        }
        if input.dip_b != 0 {
            d1d0 = input.dip_b;
        }
        let was = hw.ports[0];
        hw.ports = [!d7d6, !d5d4, d3d2, d1d0];
        hw.controls = controls;
        // A coin that drops sets the interrupt.
        hw.coin |= hw.game != Game::Eliminator4 && was & !hw.ports[0] & 0x11 != 0;
        hw.nmi |= input.service_active && !self.service;
        self.service = input.service_active;
    }
}

/// Thrust: the second button, or the right trigger, or up.
fn thrust(input: &FrameInput, p: usize) -> bool {
    held(input, p, ArcadePad::BTN2) || held(input, p, ArcadePad::UP) || input.triggers[p][1] > 40
}

/// Registry constructor for [`G80Vector`].
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    _config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(G80Vector::new(roms)?))
}

impl ArcadeDriver for G80Vector {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.set
    }

    fn hardware_summary(&self) -> String {
        let sound = match self.hw.game {
            Game::Eliminator | Game::Eliminator4 => "discrete sound",
            Game::SpaceFury => "discrete sound and SP0250 speech",
            Game::Zektor => "discrete sound, AY-3-8912 and SP0250 speech",
            Game::TacScan => "Universal Sound Board",
            Game::StarTrek => "Universal Sound Board and SP0250 speech",
        };
        format!("Sega G80 vector: Z80 at 3.867 MHz, {sound}")
    }

    fn reset(&mut self) {
        // The sound boards and the RAM keep nothing over a power cycle.
        let hw = &mut self.hw;
        self.cpu = cab_board::z80::power_on();
        hw.ram.fill(0);
        hw.vram.fill(0);
        (hw.coin, hw.edge, hw.nmi, hw.store) = (false, false, false, None);
        (hw.factors, hw.product, hw.select) = ([0; 2], 0, 0);
        (hw.count, hw.back, hw.drawn) = (0, false, 0);
        if let Some(e) = &mut hw.effects {
            e.reset();
        }
        if let Some(s) = &mut hw.speech {
            s.reset();
        }
        if hw.usb.is_some() {
            hw.usb = Some(Usb::new());
        }
        self.mixer.reset();
        self.strokes.clear();
        self.screen.show(&[]);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.set_inputs(input);
        // Frame `k` ends at cycle `k * FRAME`: 25 ms are a whole number of MAME's time units, and no
        // interrupt is raised at power on.
        let end = (self.cpu.cycles() / FRAME + 1) * FRAME;
        let hw = &mut self.hw;
        if let Some(e) = &mut hw.effects {
            e.begin_frame();
        }
        if let Some(s) = &mut hw.speech {
            s.begin_frame();
        }
        if let Some(u) = &mut hw.usb {
            u.begin_frame();
        }
        trace::run_z80(&mut self.cpu, hw, end);
        // The generator starts on its next list with the interrupt: that is the picture.
        hw.frame(end, &self.sines, &mut self.strokes);
        let at = self.cpu.cycles();
        self.mixer.begin_frame((RATE / 40) as usize);
        let (mut own, mut other) = (true, true);
        if let Some(s) = &mut hw.speech {
            s.run_to(Hw::on(at, speech::CLOCK));
            (own, other) = (s.speech_on(), s.other_on());
        }
        if let Some(e) = &mut hw.effects {
            e.run_to(at);
        }
        if let Some(u) = &mut hw.usb {
            u.run_to(Hw::on(at, usb::CLOCK));
        }
        if render_audio {
            if let Some(s) = &mut hw.speech {
                self.mixer.mix_resampled_mono(s.samples(), if own { 256 } else { 0 });
            }
            let gain = if other { 256 } else { 0 };
            if let Some(e) = &hw.effects {
                self.mixer.mix_resampled_mono(e.samples(), gain);
            }
            if let Some(u) = &mut hw.usb {
                self.mixer.mix_resampled_mono(u.samples(), gain);
            }
            self.mixer.finish_frame(false);
        }
        if render_video {
            self.screen.show(&self.strokes);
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

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.ram[..])
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        let mut hints = match self.hw.game {
            Game::Eliminator | Game::Eliminator4 | Game::SpaceFury => {
                vec![("Left stick, D-pad", "turn"), ("A", "fire"), ("B, R2 or up", "thrust")]
            }
            Game::Zektor => {
                vec![("Stick, D-pad, mouse", "turn"), ("A", "fire"), ("B or R2", "thrust")]
            }
            Game::TacScan => vec![
                ("Stick, D-pad, mouse", "turn the ships"),
                ("A", "fire"),
                ("B or R2", "add a ship"),
            ],
            Game::StarTrek => vec![
                ("Stick, D-pad, mouse", "turn"),
                ("A", "phaser"),
                ("B or R2", "impulse"),
                ("X or R1", "photon torpedo"),
                ("Y or L1", "warp"),
            ],
        };
        hints.extend(cab_board::COIN_START_HINTS);
        hints
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SG80", 1, |io, _| {
            let hw = &mut self.hw;
            self.cpu.state(io);
            hw.ram.state(io);
            hw.vram.state(io);
            let mut store = hw.store.map_or(0x1_0000, u32::from);
            store.state(io);
            hw.store = u16::try_from(store).ok();
            hw.ports.state(io);
            hw.controls.state(io);
            hw.coins.state(io);
            hw.coin.state(io);
            hw.edge.state(io);
            hw.nmi.state(io);
            hw.factors.state(io);
            hw.product.state(io);
            hw.select.state(io);
            hw.count.state(io);
            hw.back.state(io);
            hw.drawn.state(io);
            if let Some(e) = &mut hw.effects {
                e.state(io);
            }
            if let Some(s) = &mut hw.speech {
                s.state(io);
            }
            if let Some(u) = &mut hw.usb {
                u.state(io);
            }
            self.strokes.state(io);
            self.dials.state(io);
            self.service.state(io);
            self.coined.state(io);
            self.mixer.state(io);
            self.screen.state(io);
        });
    }
}
