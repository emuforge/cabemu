//! Atari's Rampart board (1990): a 68000, a bitmap of 256 colours with motion objects over it,
//! an MSM6295 and a YM2413 that the 68000 plays itself, and a slapstic. Three players, with
//! joysticks or trackballs.
//!
//! Ported from MAME 0.289's `atari/rampart.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use cab_sched::AudioMixer;
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};
use forge_ym2413::Opll;

use super::common::{Cabinet, Colors, Common, Machine, Raster, Timing, bus, merge, press};
use super::dial::{Dial, Feel};
use super::motion::{Config, EMPTY, Field, MotionObjects};
use super::rampart_roms::{RAMPART, RAMPART2P};
use super::roms::{self, Title};
use super::sound::Voice;
use super::tiles::{Tiles, irgb1555};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput};
use cab_board::slapstic::Slapstic;

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_rampart";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari Rampart (68000, MSM6295, YM2413)";

const TIMING: Timing = Timing::NTSC;

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[
    RomSetDesc {
        uses_pointer: true,
        ..Title {
            shortname: "rampart",
            description: "Rampart (Trackball)",
            year: "1990",
            players: 3,
            buttons: 2,
            analog: true,
        }
        .on(DRIVER_ID, TIMING.screen(Orientation::Horizontal), RAMPART)
    },
    RomSetDesc {
        parent: Some("rampart"),
        ..Title {
            shortname: "rampart2p",
            description: "Rampart (Joystick, bigger ROMs)",
            year: "1990",
            players: 3,
            buttons: 2,
            analog: false,
        }
        .on(DRIVER_ID, TIMING.screen(Orientation::Horizontal), RAMPART2P)
    },
];

const MOTION: Config = Config {
    count: 256,
    link: Field::new(0, 0x00FF),
    code: Field::new(1, 0x7FFF),
    hflip: Field::new(1, 0x8000),
    color: Field::new(2, 0x000F),
    x: Field::new(2, 0xFF80),
    y: Field::new(3, 0xFF80),
    width: Field::new(3, 0x0070),
    height: Field::new(3, 0x0007),
    ..Config::BASE
};

/// The slip RAM's place in the RAM at `$3E0000`, in words.
const SLIP_RAM: usize = 0x1FA0;
/// How a trackball answers.
const FEEL: Feel = Feel { full: 1536, least: 64, tap: 256, mouse: 400 };

/// The YM2413 and its volume. Its clock is half of the 68000's.
struct Music {
    chip: Opll,
    volume: i32,
    out: Vec<i16>,
}

impl Music {
    /// Runs the chip to the 68000's cycle `at`.
    fn run(&mut self, at: u64) {
        self.chip.run_to(at / 2);
        let gain = self.volume * MUSIC_LEVEL;
        self.out.extend(
            self.chip
                .samples()
                .iter()
                .map(|&s| ((i32::from(s) * gain) >> 8).clamp(-32_768, 32_767) as i16),
        );
        self.chip.clear();
    }
}

/// The YM2413's level for a step of its eight volumes, 256 for forge's. MAME's chip is 4.8 times as
/// loud, and the board's mixer was set with it.
const MUSIC_LEVEL: i32 = 1229 / 7;

struct Board {
    common: Common,
    rom: Vec<u16>,
    slapstic: Slapstic,
    bitmap: Vec<u16>,
    ram: Box<[u16; 0x8000]>,
    colors: Colors,
    sprites: Tiles,
    objects: MotionObjects,
    raster: Raster,
    voice: Voice,
    music: Music,
    /// The joystick set: the switches are where the trackballs' first counters are.
    joysticks: bool,
    ports: [u16; 2],
    /// Each player's trackball, across and down, and the counters.
    balls: [[Dial; 2]; 3],
    counters: [[u8; 2]; 3],
    switches: u16,
}

impl Board {
    /// The chip that guards the protected ROM sees every address; the access that changes the bank
    /// still reads the old one.
    #[inline(always)]
    fn guard(&mut self, a: u32) {
        let inside = a & 0x3C_0000 == 0x14_0000;
        if inside || self.slapstic.listens() {
            self.slapstic.access(a >> 1, inside);
        }
    }

    #[inline(always)]
    fn read(&mut self, a: u32, at: u64) -> u16 {
        let a = a & 0x7F_FFFF;
        let v = match a >> 16 {
            0x00..=0x0F => self.rom[(a >> 1) as usize],
            0x20 | 0x21 => self.bitmap[(a >> 1) as usize & 0xFFFF],
            0x3E | 0x3F => self.ram[(a >> 1) as usize & 0x7FFF],
            _ => self.io_read(a, at),
        };
        self.guard(a);
        v
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u32, at: u64) -> u16 {
        if a & 0x3C_0000 == 0x14_0000 {
            let i = self.slapstic.bank() << 12 | (a >> 1) as usize & 0xFFF;
            return self.rom[0x2_0000 | i];
        }
        match a & 0x7E_0000 {
            0x3C_0000 => {
                let i = (a >> 1) as usize & 0x3FF;
                let word = self.colors.ram[i >> 1];
                if i & 1 == 0 { word & 0xFF00 } else { word << 8 }
            }
            0x46_0000 => u16::from(self.voice.status(at)) << 8,
            0x50_0000 => u16::from(self.common.eeprom.read((a >> 1) as usize & 0x7FF)),
            0x64_0000 if a & 2 == 0 => {
                self.ports[0] & !0x0800 | u16::from(self.common.vblank(at)) << 11
            }
            0x64_0000 => self.ports[1] & !(u16::from(self.common.service) << 11),
            0x6C_0000 if self.joysticks => {
                if a & 6 == 0 {
                    self.switches
                } else {
                    0xFFFF
                }
            }
            0x6C_0000 => {
                let axis = usize::from(a & 2 == 0);
                if a & 4 == 0 {
                    u16::from(self.counters[2][axis]) << 8 | u16::from(self.counters[1][axis])
                } else {
                    0xFF00 | u16::from(self.counters[0][axis])
                }
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        let a = a & 0x7F_FFFF;
        match a >> 16 {
            0x20 | 0x21 => {
                let w = &mut self.bitmap[(a >> 1) as usize & 0xFFFF];
                *w = merge(*w, v, mask);
            }
            0x3E | 0x3F => {
                let w = &mut self.ram[(a >> 1) as usize & 0x7FFF];
                *w = merge(*w, v, mask);
            }
            _ => self.io_write(a, v, mask, at),
        }
        self.guard(a);
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        let (high, low) = (mask & 0xFF00 != 0, mask & 0xFF != 0);
        match a & 0x7E_0000 {
            0x3C_0000 if high => {
                let i = (a >> 1) as usize & 0x3FF;
                let old = self.colors.ram[i >> 1];
                let new = if i & 1 == 0 { old & 0xFF | v & 0xFF00 } else { old & 0xFF00 | v >> 8 };
                if new != old {
                    self.draw_before(at, 1);
                    self.colors.set(i >> 1, new);
                }
            }
            0x46_0000 if high => self.voice.write((v >> 8) as u8, at),
            0x48_0000 if high => {
                self.music.run(at);
                let byte = (v >> 8) as u8;
                if a & 2 == 0 {
                    self.music.chip.write_address(byte, at / 2);
                } else {
                    self.music.chip.write_data(byte, at / 2);
                }
            }
            0x50_0000 if low => self.common.eeprom.write((a >> 1) as usize & 0x7FF, v as u8),
            0x5A_0000 => self.common.eeprom.unlock(),
            0x64_0000 if low => {
                self.voice.set_volume(if v & 0x20 != 0 { VOICE_LEVEL } else { 0 }, at);
                if v & 0x10 == 0 {
                    self.voice.reset();
                }
                self.music.run(at);
                self.music.volume = i32::from(v >> 1 & 7);
                if v & 1 == 0 {
                    self.music.chip.clear_registers(at / 2);
                }
            }
            0x72_0000 => self.common.kick(),
            0x7E_0000 => self.common.irqs.clear(4),
            _ => {}
        }
    }

    const fn quiet(&self, a: u32) -> bool {
        a & 0x7E_0000 != 0x7E_0000
    }

    #[inline(always)]
    fn pure(&self, a: u32) -> bool {
        let page = (a & 0x7F_FFFF) >> 16;
        !self.slapstic.listens() && matches!(page, 0x00..=0x0F | 0x20 | 0x21 | 0x3E | 0x3F)
    }
}

/// The MSM6295's level, 256 for all of it.
const VOICE_LEVEL: i64 = 154;

bus!(Board);

impl Machine for Board {
    const STATE: ([u8; 4], u32) = (*b"RAMP", 1);

    fn common(&mut self) -> &mut Common {
        &mut self.common
    }

    fn eeprom(&self) -> &[u8] {
        self.common.eeprom.data()
    }

    fn raster(&self) -> &Raster {
        &self.raster
    }

    fn raster_mut(&mut self) -> &mut Raster {
        &mut self.raster
    }

    fn input(&mut self, input: &FrameInput) {
        use ArcadePad as P;
        // The third player's buttons are wired to two places each.
        let zero = press(input, 1, 0xFFFF, &[(0x100, P::BTN1), (0x200, P::BTN2)]);
        self.ports[0] = press(input, 2, zero, &[(0x401, P::BTN1), (0x002, P::BTN2)]);
        let one = [(0x100, P::BTN1), (0x200, P::BTN2), (0x004, P::COIN)];
        let one = press(input, 1, press(input, 0, 0xFFFF, &one), &[(0x002, P::COIN)]);
        self.ports[1] = press(input, 2, one, &[(0x400, P::BTN2)]);
        // Start is the first button.
        self.ports[1] = press(input, 0, self.ports[1], &[(0x100, P::START)]);
        self.ports[0] = press(input, 1, self.ports[0], &[(0x100, P::START)]);
        self.ports[0] = press(input, 2, self.ports[0], &[(0x401, P::START)]);
        self.switches = [(0, 4), (1, 0), (2, 8)].iter().fold(0, |v, &(p, shift)| {
            let ways = [(1, P::LEFT), (2, P::RIGHT), (4, P::UP), (8, P::DOWN)];
            v | (!press(input, p, 0xFFFF, &ways) & 15) << shift
        });
        for p in 0..3 {
            let [x, y, ..] = input.axes[p].map(i32::from);
            let way = |a, b| i32::from(input.pads[p].has(a)) - i32::from(input.pads[p].has(b));
            let mouse = if p == 0 { (input.pointer.dx, input.pointer.dy) } else { (0.0, 0.0) };
            let [ball_x, ball_y] = &mut self.balls[p];
            let across = ball_x.roll(x, way(P::RIGHT, P::LEFT), mouse.0, FEEL);
            let down = ball_y.roll(-y, way(P::DOWN, P::UP), mouse.1, FEEL);
            let [cx, cy] = &mut self.counters[p];
            *cx = cx.wrapping_sub(across as u8);
            *cy = cy.wrapping_sub(down as u8);
        }
    }

    fn line(&mut self, y: i32, at: u64) {
        if y & 63 == 0 {
            self.draw_to(y - 1);
            self.common.irqs.raise(4, at);
        }
    }

    fn draw_to(&mut self, last: i32) {
        let Some((first, last)) = self.raster.take(last) else { return };
        self.objects.draw(
            &self.ram[..0x400],
            &self.ram[SLIP_RAM..SLIP_RAM + 0x20],
            &self.sprites,
            (first, last),
        );
        let mut line = [0u16; TIMING.width];
        for y in first..=last {
            // The picture starts at the bitmap's fourth pixel.
            let row = &self.bitmap[y as usize * 256 + 2..][..TIMING.width / 2];
            for (pair, &v) in line.as_chunks_mut::<2>().0.iter_mut().zip(row) {
                *pair = [v >> 8, v & 0xFF];
            }
            if let Some(objects) = self.objects.row(y as usize) {
                for (p, &o) in line.iter_mut().zip(objects) {
                    if o != EMPTY {
                        *p = o;
                    }
                }
            }
            self.raster.put(y, &line, &self.colors.rgba);
        }
    }

    fn end_sound(&mut self, at: u64, mixer: &mut AudioMixer, render: bool) {
        self.voice.end_frame(at, mixer, render);
        self.music.run(at);
        if render {
            mixer.mix_resampled_mono(&self.music.out, 256);
        }
        self.music.out.clear();
    }

    fn restart(&mut self) {
        self.slapstic.reset();
        self.voice.reset();
    }

    fn clear(&mut self) {
        self.ram.fill(0);
        self.bitmap.fill(0);
    }

    fn state(&mut self, io: &mut StateIo) {
        self.slapstic.state(io);
        for w in &mut self.bitmap {
            w.state(io);
        }
        self.ram.state(io);
        self.colors.state(io);
        self.voice.state(io);
        self.music.chip.state(io);
        self.music.volume.state(io);
        self.balls.state(io);
        self.counters.state(io);
        if io.loading() {
            self.music.out.clear();
            self.music.chip.clear();
        }
    }

    fn ram(&self) -> &[u16] {
        &self.ram[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        let way = if self.joysticks { "Left stick, D-pad" } else { "Left stick, D-pad, mouse" };
        vec![
            (way, "aim, and move the wall piece"),
            ("A", "fire, put down, start"),
            ("B", "turn the wall piece"),
            ("Select", "coin"),
            ("Start", "start"),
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
    let sprites: Vec<u8> = roms.require_region("gfx")?.iter().map(|b| !b).collect();
    let voice = Voice::new(roms.require_region("oki")?.to_vec(), 6, false, VOICE_LEVEL);
    let mut board = Board {
        common: Common::new(TIMING, None, 0, 0x800, 8).idle_low(),
        rom: roms::program(roms, &[])?,
        slapstic: Slapstic::new(118),
        bitmap: vec![0; 0x1_0000],
        ram: Box::new([0; 0x8000]),
        colors: Colors::new(0x200, irgb1555),
        sprites: Tiles::packed4(&sprites),
        objects: MotionObjects::new(MOTION, TIMING.width, TIMING.height),
        raster: Raster::new(&TIMING),
        voice,
        music: Music {
            chip: Opll::new(&forge_opll_patches::YM2413),
            volume: 7,
            out: Vec::with_capacity(1024),
        },
        joysticks: roms.desc.shortname != "rampart",
        ports: [0xFFFF; 2],
        balls: std::array::from_fn(|_| [Dial::default(), Dial::default()]),
        counters: [[0; 2]; 3],
        switches: 0,
    };
    board.common.eeprom.load(roms.require_region("eeprom")?);
    Ok(Box::new(Cabinet::new(roms.desc, FAMILY_NAME, Cpu::new(), board)))
}
