//! Atari Tetris (1988): a 6502, a playfield of tiles, two POKEYs that also read the controls,
//! and a slapstic in front of half of the program.
//!
//! Ported from MAME 0.289's `atari/atetris.cpp` (BSD-3-Clause, Zsolt Vasvari and Aaron Giles).

use cab_board::frame;
use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_pokey::{Load, Pokey};
use forge_state::{StateIo, Stateful};

use super::atetris_roms::ATETRIS;
use super::common::{Raster, Timing};
use super::eeprom::Eeprom;
use super::roms::Title;
use super::slapstic::Slapstic;
use super::tiles::{Cell, Tiles, playfield_row};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_tetris";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari Tetris (6502, two POKEYs)";

/// The 6502 at an eighth of the 14.318181 MHz crystal, the pixels at half of it.
const TIMING: Timing =
    Timing { clock8: 14_318_181, line: 114, lines: 262, width: 336, height: 240 };
/// 6502 cycles in one of the POKEYs' samples.
const SAMPLE: u32 = 32;
/// Frames that the watchdog waits for.
const WATCHDOG: u8 = 180;

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[Title {
    shortname: "atetris",
    description: "Tetris (set 1)",
    year: "1988",
    players: 2,
    buttons: 1,
    analog: false,
}
.on(DRIVER_ID, TIMING.screen(Orientation::Horizontal), ATETRIS)];

struct Board {
    rom: Vec<u8>,
    /// `$0000` to `$1FFF`: four kilobytes of its own, then the tiles'.
    ram: Box<[u8; 0x2000]>,
    colors: Box<[u8; 0x100]>,
    eeprom: Eeprom,
    slapstic: Slapstic,
    pokeys: [Pokey; 2],
    /// The cycle that each POKEY has reached.
    heard: [u64; 2],
    irq: bool,
    watchdog: u8,
    ports: [u8; 2],
    /// The cycle the picture ends at, when the vertical blank starts, and the one it begins at.
    picture: (u64, u64),
    now: u64,
}

impl Board {
    fn run_pokey(&mut self, i: usize) {
        let cycles = self.now - self.heard[i];
        self.heard[i] = self.now;
        self.pokeys[i].tick(cycles as u32);
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u16) -> u8 {
        match a >> 10 {
            0x8 => self.colors[usize::from(a & 0xFF)],
            0x9 if a & 0x200 == 0 => self.eeprom.read(usize::from(a & 0x1FF)),
            0xA => {
                let i = usize::from(a >> 4 & 1);
                if a & 15 == 8 {
                    // The controls are on the POKEYs' pot inputs.
                    let blank = !(self.picture.0..self.picture.1).contains(&self.now);
                    return self.ports[i] | if i == 0 && !blank { 0x40 } else { 0 };
                }
                self.run_pokey(i);
                self.pokeys[i].read(a & 15)
            }
            _ => 0,
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u16, v: u8) {
        match a >> 10 {
            0x8 => self.colors[usize::from(a & 0xFF)] = v,
            0x9 if a & 0x200 == 0 => self.eeprom.write(usize::from(a & 0x1FF), v),
            0xA => {
                let i = usize::from(a >> 4 & 1);
                self.run_pokey(i);
                self.pokeys[i].write(a & 15, v);
            }
            0xC => self.watchdog = 0,
            0xD => self.eeprom.unlock(),
            0xE => self.irq = false,
            _ => {}
        }
    }

    /// The slapstic sees every address.
    #[inline(always)]
    fn guard(&mut self, a: u16) {
        let inside = a & 0xE000 == 0x6000;
        if inside || self.slapstic.listens() {
            self.slapstic.access(u32::from(a), inside);
        }
    }
}

impl Bus for Board {
    #[inline(always)]
    fn read(&mut self, a: u16) -> u8 {
        self.now += 1;
        let v = if a >= 0x8000 {
            self.rom[usize::from(a)]
        } else if a < 0x2000 {
            self.ram[usize::from(a)]
        } else if a >= 0x4000 {
            self.rom[(self.slapstic.bank() & 1) << 14 | usize::from(a & 0x3FFF)]
        } else {
            self.io_read(a)
        };
        self.guard(a);
        v
    }

    #[inline(always)]
    fn write(&mut self, a: u16, v: u8) {
        self.now += 1;
        if a < 0x2000 {
            self.ram[usize::from(a)] = v;
        } else if a < 0x4000 {
            self.io_write(a, v);
        }
        self.guard(a);
    }

    #[inline(always)]
    fn irq(&mut self) -> bool {
        self.irq
    }
}

/// An Atari Tetris board.
pub struct Tetris {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    tiles: Tiles,
    raster: Raster,
    mixer: AudioMixer,
    audio: Vec<i16>,
    both: Vec<i16>,
    rest: u64,
}

impl Tetris {
    fn restart(&mut self) {
        let b = &mut self.board;
        b.slapstic.reset();
        b.eeprom.reset();
        b.irq = false;
        b.watchdog = 0;
        self.cpu.reset();
    }

    fn inputs(&mut self, input: &FrameInput) {
        let held = |p: usize, b| input.pads[p].has(b);
        let set =
            |bits: &[(u8, bool)]| bits.iter().fold(0, |v, &(b, on)| v | if on { b } else { 0 });
        self.board.ports[0] = set(&[
            (0x01, held(1, ArcadePad::COIN)),
            (0x02, held(0, ArcadePad::COIN)),
            (0x80, input.service_active),
        ]);
        let player = |p| {
            set(&[
                (1, held(p, ArcadePad::BTN1) || held(p, ArcadePad::BTN2)),
                (1, held(p, ArcadePad::START)),
                (2, held(p, ArcadePad::DOWN)),
                (4, held(p, ArcadePad::RIGHT)),
                (8, held(p, ArcadePad::LEFT)),
            ])
        };
        self.board.ports[1] = player(0) | player(1) << 4;
    }

    fn run(&mut self, until: u64) {
        let b = &mut self.board;
        while b.now < until {
            let from = self.cpu.pc;
            self.cpu.step(b);
            if self.cpu.branched_back(from) && b.now < until && !b.slapstic.listens() {
                let board = &*b;
                let skipped = self.cpu.pass_wait(until - board.now, |a| {
                    if a >= 0x8000 {
                        Some(board.rom[usize::from(a)])
                    } else if a < 0x2000 {
                        Some(board.ram[usize::from(a)])
                    } else {
                        None
                    }
                });
                b.now += skipped;
            }
        }
    }

    fn draw(&mut self) {
        let Some((first, last)) = self.raster.take(TIMING.height as i32 - 1) else { return };
        let rgba: [[u8; 4]; 0x100] = std::array::from_fn(|i| rgb332(self.board.colors[i]));
        let mut line = [0u16; TIMING.width];
        for y in first..=last {
            let row = &self.board.ram[0x1000 + (y as usize >> 3 << 7)..][..0x80];
            playfield_row(&mut line, &self.tiles, 0, y as usize & 7, |n| {
                let (low, high) = (u16::from(row[n * 2]), u16::from(row[n * 2 + 1]));
                Cell { tile: u32::from(low | (high & 7) << 8), color: high & 0xF0, flip: false }
            });
            self.raster.put(y, &line, &rgba);
        }
    }

    fn mix(&mut self, render: bool) {
        self.rest += u64::from(cab_sched::DEFAULT_SAMPLE_RATE) * 8 * TIMING.frame();
        let count = (self.rest / TIMING.clock8) as usize;
        self.rest %= TIMING.clock8;
        self.mixer.begin_frame(count);
        for i in 0..2 {
            self.board.run_pokey(i);
        }
        let [a, b] = &mut self.board.pokeys;
        if render {
            self.both.clear();
            // Each is half of what is heard.
            self.both.extend(
                a.audio()
                    .iter()
                    .zip(b.audio())
                    .map(|(&a, &b)| ((i32::from(a) + i32::from(b)) / 2) as i16),
            );
            self.mixer.mix_resampled_mono(&self.both, 256);
        }
        a.clear_audio();
        b.clear_audio();
        self.audio.clear();
        self.audio.extend_from_slice(self.mixer.finish_frame(false));
    }
}

/// A colour byte with three bits of red and green and two of blue.
fn rgb332(v: u8) -> [u8; 4] {
    let three = |v: u8| v << 5 | v << 2 | v >> 1;
    let blue = v & 3;
    [three(v >> 5), three(v >> 2 & 7), blue << 6 | blue << 4 | blue << 2 | blue, 0xFF]
}

impl ArcadeDriver for Tetris {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        FAMILY_NAME.into()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.inputs(input);
        let (start, end) = frame::bounds(self.board.now, TIMING.frame());
        self.raster.begin(render_video);
        self.board.watchdog += 1;
        if self.board.watchdog >= WATCHDOG {
            self.restart();
        }
        let blank = TIMING.lines - TIMING.height as u64;
        self.board.picture = (frame::at(start, blank * TIMING.line), end);
        for n in 0..TIMING.lines {
            let y = (n + TIMING.height as u64) % TIMING.lines;
            // Line 48 of every 64 raises the interrupt, and line 16 takes it back.
            if y & 31 == 16 && (n > 0 || start >= 0) {
                self.board.irq = y & 32 != 0;
            }
            self.run(frame::at(start, (n + 1) * TIMING.line).min(end));
        }
        self.draw();
        self.mix(render_audio);
    }

    fn reset(&mut self) {
        self.board.ram.fill(0);
        self.restart();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.raster.frame()
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ATET", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            b.ram.state(io);
            b.colors.state(io);
            b.eeprom.state(io);
            b.slapstic.state(io);
            b.pokeys.state(io);
            b.heard.state(io);
            b.irq.state(io);
            b.watchdog.state(io);
            b.now.state(io);
            self.mixer.state(io);
            self.rest.state(io);
            if io.loading() {
                b.heard = b.heard.map(|h| h.min(b.now));
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.board.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.board.eeprom.load(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.ram[..])
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        vec![
            ("Left stick, D-pad", "move the piece, down drops it"),
            ("A, B", "turn the piece"),
            ("Select", "coin"),
            ("Start, A", "start"),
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
        p.set_output(1_789_773, SAMPLE, Load::Linear(745));
        p
    };
    let board = Board {
        rom: roms.require_region("maincpu")?.to_vec(),
        ram: Box::new([0; 0x2000]),
        colors: Box::new([0; 0x100]),
        eeprom: Eeprom::new(0x200),
        slapstic: Slapstic::new(101),
        pokeys: [pokey(), pokey()],
        heard: [0; 2],
        irq: false,
        watchdog: 0,
        ports: [0; 2],
        picture: (0, 0),
        now: 0,
    };
    Ok(Box::new(Tetris {
        desc: roms.desc,
        cpu: Cpu::new(Variant::Nmos),
        board,
        tiles: Tiles::packed4(roms.require_region("tiles")?),
        raster: Raster::new(&TIMING),
        mixer: AudioMixer::default(),
        audio: Vec::with_capacity(2048),
        both: Vec::with_capacity(1024),
        rest: 0,
    }))
}
