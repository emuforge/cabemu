//! Nintendo's two-monitor boxing board: Punch-Out!!, Super Punch-Out!! and Arm Wrestling.
//!
//! Port of MAME 0.289's `src/mame/nintendo/punchout.cpp` by Nicola Salmoria (BSD-3-Clause). A
//! Z80 at 4 MHz runs the game, a 2A03 the music, the crowd and the effects, and a VLM5030 the
//! announcer. The cabinet has one monitor over the other, and so has the picture: 256x224 twice.

mod roms;
mod security;
mod sound;
mod video;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};
pub use roms::ROM_SETS;
use security::Security;
use sound::Sound;
use video::{HEIGHT, Video, WIDTH};

use crate::registry::DriverFactory;
use crate::{
    ArcadeDriver, ArcadePad, ControlHint, Difficulty, DriverConfig, FrameInput, VideoFrame,
};

/// The Z80's clock.
const CLOCK: u64 = 4_000_000;
/// Frames a second.
const RATE: u64 = 60;

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "punchout", family_name: "Nintendo Punch-Out!!", create };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Game {
    PunchOut,
    SuperPunchOut,
    ArmWrestling,
}

/// Everything on the Z80's bus.
struct Board {
    rom: Box<[u8; 0xC000]>,
    /// The battery-backed RAM at 0xC000.
    saved: Box<[u8; 0x400]>,
    /// 0xD000..0x10000: work RAM and all of the video's.
    ram: Box<[u8; 0x3000]>,
    ports: [u8; 4],
    nmi_on: bool,
    security: Option<Security>,
    sound: Sound,
}

impl Bus for Board {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        if a < 0xC000 {
            self.rom[a]
        } else if a >= 0xD000 {
            self.ram[a - 0xD000]
        } else if a < 0xC400 {
            self.saved[a - 0xC000]
        } else {
            0
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        if a >= 0xD000 {
            self.ram[a - 0xD000] = value;
        } else if (0xC000..0xC400).contains(&a) {
            self.saved[a - 0xC000] = value;
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        let register = (port >> 4) as u8 & 15;
        match (port as u8 & 15, register) {
            (7, r) if self.security.is_some() => self.security.as_ref().map_or(0, |s| s.read(r)),
            (3, 0) => self.ports[3] | if self.sound.speech_busy(at) { 0 } else { 0x10 },
            (p @ 0..=2, 0) => self.ports[usize::from(p)],
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let register = (port >> 4) as u8 & 15;
        let on = value & 1 != 0;
        match (port as u8 & 15, register) {
            (2, 0) => self.sound.latch(0, value, at),
            (3, 0) => self.sound.latch(1, value, at),
            (4, 0) => self.sound.speech_data(value, at),
            (p @ 5..=7, r) => {
                if let Some(s) = &mut self.security {
                    match p {
                        5 => s.set_reset(value),
                        6 => s.set_clock(value),
                        _ => s.write(r, value),
                    }
                }
            }
            (8, 0) => self.nmi_on = on,
            (11, 0) => self.sound.hold_reset(on, at),
            (p @ 12..=14, 0) => self.sound.speech_pin(p - 12, on, at),
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }
}

struct PunchOut {
    desc: &'static RomSetDesc,
    game: Game,
    config: DriverConfig,
    cpu: Cpu,
    board: Board,
    video: Video,
    /// Frames run, and the Z80's clock at the start of this one at its own speed.
    frames: u64,
    start: u64,
    mixer: AudioMixer,
    stereo: Vec<i16>,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let region = |name: &str| {
        set.region(name).ok_or_else(|| format!("{}: no region {name}", set.desc.shortname))
    };
    let game = match set.desc.canonical_parent() {
        "spnchout" => Game::SuperPunchOut,
        "armwrest" => Game::ArmWrestling,
        _ => Game::PunchOut,
    };
    let gfx = [region("gfx1")?, region("gfx2")?, region("gfx3")?, region("gfx4")?];
    let video = Video::new(gfx.map(<[u8]>::to_vec), region("proms")?, game == Game::ArmWrestling);
    let sound =
        Sound::new(region("audiocpu")?.get(0xE000..0x10000).unwrap_or_default(), region("vlm")?);
    Ok(Box::new(PunchOut::new(set.desc, game, *config, region("maincpu")?, video, sound)))
}

impl PunchOut {
    fn new(
        desc: &'static RomSetDesc,
        game: Game,
        config: DriverConfig,
        program: &[u8],
        video: Video,
        sound: Sound,
    ) -> Self {
        let mut rom = Box::new([0xFF; 0xC000]);
        let n = program.len().min(0xC000);
        rom[..n].copy_from_slice(&program[..n]);
        Self {
            desc,
            game,
            config,
            cpu: crate::z80::power_on(),
            board: Board {
                rom,
                saved: Box::new([0; 0x400]),
                ram: Box::new([0; 0x3000]),
                ports: [0; 4],
                nmi_on: false,
                security: (game == Game::SuperPunchOut).then(Security::default),
                sound,
            },
            video,
            frames: 0,
            start: 0,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            stereo: Vec::new(),
        }
    }

    fn read_inputs(&mut self, input: &FrameInput) {
        let pad = input.pads[0];
        let [x, y] = [input.axes[0][0], input.axes[0][1]].map(i32::from);
        // A four-way stick: the longer way of a diagonal counts.
        let far = x.abs().max(y.abs()) > 12_000;
        let (across, along) = (far && x.abs() >= y.abs(), far && y.abs() > x.abs());
        let up = pad.has(ArcadePad::UP) && !across || along && y > 0;
        let down = pad.has(ArcadePad::DOWN) && !across || along && y < 0;
        let left = pad.has(ArcadePad::LEFT) && !along || across && x < 0;
        let right = pad.has(ArcadePad::RIGHT) && !along || across && x > 0;
        let bits =
            |list: &[(bool, u8)]| list.iter().fold(0, |v, &(on, bit)| if on { v | bit } else { v });
        let coins = bits(&[
            (pad.has(ArcadePad::SERVICE), 0x40),
            (pad.has(ArcadePad::COIN), 0x80),
            (right, 0x01),
            (left, 0x02),
        ]);
        let second = input.pads[1].has(ArcadePad::COIN);
        let triggers = input.triggers[0].map(|t| t >= 64);
        let (in0, in1) = if self.game == Game::ArmWrestling {
            let go = pad.has(ArcadePad::BTN1) || pad.has(ArcadePad::START);
            (bits(&[(go, 0x20), (!up, 0x40)]), coins | bits(&[(second, 0x20)]))
        } else {
            let uppercut =
                pad.has(ArcadePad::BTN3) || pad.has(ArcadePad::BTN4) || pad.has(ArcadePad::START);
            let duck = pad.has(ArcadePad::BTN5) || pad.has(ArcadePad::BTN6);
            (
                bits(&[
                    (pad.has(ArcadePad::BTN1) || triggers[0], 0x01),
                    (pad.has(ArcadePad::BTN2) || triggers[1], 0x04),
                    (uppercut, 0x08),
                    (self.game == Game::SuperPunchOut && !duck, 0x40),
                ]),
                coins
                    | bits(&[
                        (up, 0x04),
                        (down, 0x08),
                        (self.game == Game::SuperPunchOut && second, 0x20),
                    ]),
            )
        };
        // Sounds in the demo; on Arm Wrestling the bit is one of the coinage's.
        let factory = if self.game == Game::ArmWrestling { 0x00 } else { 0x10 };
        let mut two = if input.dip_b != 0 { input.dip_b } else { factory };
        if input.dip_b == 0 {
            two |= match self.config.difficulty {
                Difficulty::Default | Difficulty::Easiest | Difficulty::Easy => 0,
                Difficulty::Normal => 1,
                Difficulty::Hard => 2,
                Difficulty::Hardest => 3,
            };
        }
        if input.service_active {
            two |= 0x80;
        }
        let one = if self.config.free_play { 0x0F } else { input.dip_a & 0xEF };
        self.board.ports = [in0, in1, two, one];
    }

    fn mix(&mut self) {
        let n = DEFAULT_SAMPLE_RATE as usize / RATE as usize;
        self.mixer.begin_frame(n);
        let (speech, apu) = self.board.sound.outputs();
        // The announcer has the left amplifier, the 2A03 the right one.
        for (samples, side) in [(speech, 0), (apu, 1)] {
            self.stereo.clear();
            for &s in samples {
                self.stereo.extend(if side == 0 { [s, 0] } else { [0, s] });
            }
            self.mixer.mix_resampled_stereo(&self.stereo, 128);
        }
        let _ = self.mixer.finish_frame(false);
    }
}

impl ArcadeDriver for PunchOut {
    /// One monitor above another.
    fn monitors(&self) -> (u32, u32) {
        (1, 2)
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Nintendo CHP1 (Z80 at 4 MHz, RP2A03, VLM5030; two monitors)".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.read_inputs(input);
        self.board.sound.begin_frame();
        if self.frames > 0 {
            if self.board.nmi_on {
                self.cpu.nmi();
            }
            self.board.sound.vblank();
        }
        self.frames += 1;
        let percent = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let (_, end) = crate::frame::bounds_rate(self.start, CLOCK, RATE, 1);
        self.start = end;
        if percent == 100 {
            crate::trace::run_z80(&mut self.cpu, &mut self.board, end);
        } else {
            // At another speed the sound half still follows the frames.
            let budget = CLOCK * percent / 100 / RATE;
            let until = self.cpu.cycles() + budget;
            self.cpu.run(&mut self.board, until);
            self.cpu.set_cycles(end);
        }
        self.board.sound.end_frame(end);
        if render_video {
            self.video.draw(&self.board.ram);
        }
        if render_audio {
            self.mix();
        }
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.board.nmi_on = false;
        self.board.sound.reset();
        if let Some(s) = &mut self.board.security {
            *s = Security::default();
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: WIDTH as u32, height: 2 * HEIGHT as u32, rgba: self.video.frame() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PNCH", 1, |io, _| {
            self.cpu.state(io);
            self.board.saved.state(io);
            self.board.ram.state(io);
            self.board.nmi_on.state(io);
            self.frames.state(io);
            self.start.state(io);
        });
        if let Some(s) = &mut self.board.security {
            s.state(io);
        }
        self.board.sound.state(io);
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
        match self.game {
            Game::ArmWrestling => vec![
                ("Left stick, D-pad", "left and right bend the arm, up strains"),
                ("A", "button"),
            ],
            _ => {
                let mut h = vec![
                    ("Left stick, D-pad", "dodge left and right, guard up and down"),
                    ("A or L2", "left punch"),
                    ("B or R2", "right punch"),
                    ("X or Y", "knock-out punch"),
                ];
                if self.game == Game::SuperPunchOut {
                    h.push(("L1 or R1", "duck"));
                }
                h
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A board whose program turns the NMI on and counts them at 0xD000, and tells the 2A03.
    fn board() -> PunchOut {
        let mut z80 = vec![0; 0xC000];
        // LD SP,D800h; LD A,1; OUT (8),A; JR $
        z80[..9].copy_from_slice(&[0x31, 0x00, 0xD8, 0x3E, 0x01, 0xD3, 0x08, 0x18, 0xFE]);
        // LD HL,D000h; INC (HL); LD A,(HL); OUT (2),A; RETN
        z80[0x66..0x6F].copy_from_slice(&[0x21, 0x00, 0xD0, 0x34, 0x7E, 0xD3, 0x02, 0xED, 0x45]);
        let mut apu = vec![0xEA; 0x2000];
        // LDA $4016; STA $4011; JMP $E000
        apu[..9].copy_from_slice(&[0xAD, 0x16, 0x40, 0x8D, 0x11, 0x40, 0x4C, 0x00, 0xE0]);
        apu[0x100] = 0x40;
        apu[0x1FFA..].copy_from_slice(&[0x00, 0xE1, 0x00, 0xE0, 0x00, 0xE1]);
        let gfx = [0x4000, 0x4000, 0x30000, 0x10000].map(|n| vec![0xFF; n]);
        PunchOut::new(
            ROM_SETS[1],
            Game::SuperPunchOut,
            DriverConfig::default(),
            &z80,
            Video::new(gfx, &[0; 0x2100], false),
            Sound::new(&apu, &[0xFF; 0x4000]),
        )
    }

    #[test]
    fn vertical_blank_interrupts_the_z80_and_a_latch_reaches_the_2a03() {
        let mut p = board();
        for _ in 0..21 {
            p.step_frame(&FrameInput::default(), true, true);
        }
        assert_eq!(p.board.ram[0], 20);
        // The 2A03 plays the count as a level on the right.
        let s = p.audio_samples();
        assert!(s.iter().skip(1).step_by(2).any(|&v| v > 500));
        assert!(s.iter().step_by(2).all(|&v| v == 0));
    }

    #[test]
    fn a_stick_is_four_ways_and_a_button_is_its_glove() {
        let mut p = board();
        let mut i = FrameInput::default();
        p.read_inputs(&i);
        assert_eq!(p.board.ports, [0x40, 0x00, 0x10, 0x00]);
        i.axes[0] = [-30_000, 20_000, 0, 0];
        i.pads[0] = ArcadePad(ArcadePad::BTN1 | ArcadePad::LEFT | ArcadePad::UP);
        p.read_inputs(&i);
        assert_eq!(p.board.ports[..2], [0x41, 0x02]);
        i.axes[0] = [0; 4];
        i.pads[0] = ArcadePad(ArcadePad::BTN2 | ArcadePad::BTN5 | ArcadePad::UP);
        p.read_inputs(&i);
        assert_eq!(p.board.ports[..2], [0x04, 0x04]);
    }

    #[test]
    fn a_saved_board_goes_on_the_same() {
        let mut a = board();
        for _ in 0..9 {
            a.step_frame(&FrameInput::default(), true, true);
        }
        let mut io = StateIo::save();
        a.state(&mut io);
        let mut b = board();
        let mut io = StateIo::load(io.into_bytes());
        b.state(&mut io);
        assert_eq!(io.failed(), None);
        for _ in 0..5 {
            a.step_frame(&FrameInput::default(), true, true);
            b.step_frame(&FrameInput::default(), true, true);
            assert_eq!(a.board.ram, b.board.ram);
            assert_eq!(a.audio_samples(), b.audio_samples());
        }
    }
}
