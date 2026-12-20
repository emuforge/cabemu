//! Cyberball (1988) and Tournament Cyberball 2072 (1989): four players at two monitors, which
//! stand side by side in the picture. Two 68000s share their memory, and the sound is a SAC's.
//!
//! Ported from MAME 0.289's `atari/cyberbal.cpp` (BSD-3-Clause, Aaron Giles).

use cab_board::{m68k, trace};
use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use cab_sched::AudioMixer;
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::common::{
    Cabinet, Colors, Common, Machine, Raster, Timing, bus, merge, press, second_bus,
};
use super::cyberbal::{self, Graphics, Screen};
use super::cyberbal_roms::{CYBERBAL, CYBERBALT};
use super::roms::{self, Title};
use super::sac::Sac;
use super::tiles::{Tiles, irgb1555};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput};
use cab_board::slapstic::Slapstic;

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_cyberbal";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari Cyberball (two 68000s, two monitors, SAC sound)";

/// One monitor's width.
const ONE: usize = cyberbal::TIMING.width;
const TIMING: Timing = Timing { width: ONE * 2, ..cyberbal::TIMING };

const fn title(shortname: &'static str, description: &'static str, year: &'static str) -> Title {
    Title { shortname, description, year, players: 4, buttons: 1, analog: false }
}

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[
    title("cyberbal", "Cyberball (rev 4)", "1988").on(
        DRIVER_ID,
        TIMING.screen(Orientation::Horizontal),
        CYBERBAL,
    ),
    RomSetDesc {
        parent: Some("cyberbal"),
        ..title("cyberbalt", "Tournament Cyberball 2072 (rev 2)", "1989").on(
            DRIVER_ID,
            TIMING.screen(Orientation::Horizontal),
            CYBERBALT,
        )
    },
];

/// Where the RAM that only one 68000 writes starts, in words: the second's, and the first's.
const SECONDS: usize = 0x5000;
const FIRSTS: usize = 0x6000;

struct Board {
    common: Common,
    sac: Sac,
    rom: Vec<u16>,
    second_rom: Vec<u16>,
    /// Tournament Cyberball's guard of `$18000` to `$1FFFF`.
    slapstic: Option<Slapstic>,
    ram: Box<[u16; 0x8000]>,
    /// The left monitor's colours, then the right one's.
    colors: Colors,
    second: Cpu,
    second_runs: bool,
    /// The cycle at which the vertical blank interrupted the second 68000, which has not
    /// acknowledged it yet.
    blank: Option<u64>,
    ports: [u16; 2],
    graphics: Graphics,
    screens: [Screen; 2],
    raster: Raster,
}

impl Board {
    #[inline(always)]
    fn read(&mut self, a: u32, at: u64) -> u16 {
        if a < 0x4_0000 {
            let Some(slapstic) = &mut self.slapstic else {
                return self.rom[(a >> 1) as usize];
            };
            let inside = a & !0x7FFF == 0x1_8000;
            let i = if inside {
                0xC000 | slapstic.bank() << 12 | (a >> 1 & 0xFFF) as usize
            } else {
                (a >> 1) as usize
            };
            if inside || slapstic.listens() {
                slapstic.access(a >> 1, inside);
            }
            return self.rom[i];
        }
        self.pass(a);
        if a >> 16 == 0xFF { self.ram[(a >> 1) as usize & 0x7FFF] } else { self.io_read(a, at) }
    }

    /// The slapstic sees the accesses outside its ROM too.
    #[inline(always)]
    fn pass(&mut self, a: u32) {
        if let Some(slapstic) = &mut self.slapstic
            && slapstic.listens()
        {
            slapstic.access(a >> 1, false);
        }
    }

    /// Runs the sound board to cycle `at`, and takes its answer's interrupt.
    fn listen(&mut self, at: u64) {
        self.sac.run(TIMING.sound(at));
        if self.sac.waiting().1 {
            self.common.irqs.raise(1, at);
        }
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u32, at: u64) -> u16 {
        match a >> 12 {
            0xFC0 => u16::from(self.common.eeprom.read((a >> 1) as usize & 0x7FF)),
            0xFC8..=0xFCF => {
                self.listen(at);
                self.common.irqs.clear(1);
                u16::from(self.sac.take_answer()) << 8
            }
            0xFE0 => {
                self.listen(at);
                let (command, _) = self.sac.waiting();
                self.ports[0] & 0x7F7F
                    | u16::from(!command) << 7
                    | u16::from(!self.common.service) << 15
            }
            0xFE1 => self.ports[1] & 0x7FFF | u16::from(!self.common.vblank(at)) << 15,
            0xFE8 => self.colors.ram[0x800 | (a >> 1) as usize & 0x7FF],
            0xFEC => self.colors.ram[(a >> 1) as usize & 0x7FF],
            // Nothing drives the rest.
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        self.pass(a);
        if a >> 16 == 0xFF {
            let i = (a >> 1) as usize & 0x7FFF;
            if !(SECONDS..FIRSTS).contains(&i) {
                self.ram[i] = merge(self.ram[i], v, mask);
            }
        } else {
            self.io_write(a, v, mask, at);
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        match a >> 12 {
            0xFC0 if mask & 0xFF != 0 => {
                self.common.eeprom.write((a >> 1) as usize & 0x7FF, v as u8)
            }
            0xFD0 | 0xFD1 => self.common.eeprom.unlock(),
            0xFD2 | 0xFD3 => {
                self.listen(at);
                self.common.irqs.clear(1);
                self.sac.pulse_reset();
            }
            0xFD4 | 0xFD5 => self.common.kick(),
            0xFD6 | 0xFD7 if !self.second_runs => {
                self.second_runs = true;
                let mut cpu = std::mem::replace(&mut self.second, Cpu::new());
                cpu.set_cycles(at);
                m68k::reset(&mut cpu, &mut Second(self));
                self.second = cpu;
            }
            0xFD8 | 0xFD9 if mask >> 8 != 0 => {
                self.listen(at);
                self.sac.command((v >> 8) as u8);
            }
            0xFE8 => self.set_color(0x800 | (a >> 1) as usize & 0x7FF, v, mask, at),
            0xFEC => self.set_color((a >> 1) as usize & 0x7FF, v, mask, at),
            _ => {}
        }
    }

    fn set_color(&mut self, i: usize, v: u16, mask: u16, at: u64) {
        let new = merge(self.colors.ram[i], v, mask);
        if new != self.colors.ram[i] {
            self.draw_before(at, 1);
            self.colors.set(i, new);
        }
    }

    #[inline(always)]
    fn second_read(&mut self, a: u32, at: u64) -> u16 {
        match a >> 16 {
            0x00..=0x03 => self.second_rom[(a >> 1) as usize],
            0xFF => self.ram[(a >> 1) as usize & 0x7FFF],
            0xFE => self.io_read(a, at),
            _ => 0,
        }
    }

    #[inline(always)]
    fn second_write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        match a >> 16 {
            0xFC | 0xFD => self.blank = None,
            0xFE => self.io_write(a, v, mask, at),
            0xFF => {
                let i = (a >> 1) as usize & 0x7FFF;
                if i < FIRSTS {
                    self.ram[i] = merge(self.ram[i], v, mask);
                }
            }
            _ => {}
        }
    }

    #[inline(always)]
    fn second_level(&self, sample: u64) -> u8 {
        u8::from(self.blank.is_some_and(|at| sample > at))
    }

    const fn quiet(&self, a: u32) -> bool {
        a >> 16 == 0xFF
    }

    #[inline(always)]
    const fn pure(&self, a: u32) -> bool {
        self.slapstic.is_none() && (a < 0x4_0000 || a >> 16 == 0xFF)
    }
}

bus!(Board);
second_bus!(Board);

impl Machine for Board {
    const STATE: ([u8; 4], u32) = (*b"CYB4", 1);
    const SLICES: u64 = 4;

    fn run_second(&mut self, until: u64) {
        if self.second_runs {
            let mut cpu = std::mem::replace(&mut self.second, Cpu::new());
            cpu.invalidate_irq_cache();
            trace::run_m68k_as("extra", &mut cpu, &mut Second(self), until, |_| true);
            self.second = cpu;
        }
        self.listen(until);
    }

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
        let bits = [
            (0x01, ArcadePad::UP),
            (0x02, ArcadePad::DOWN),
            (0x04, ArcadePad::RIGHT),
            (0x08, ArcadePad::LEFT),
            (0x20, ArcadePad::BTN1),
            (0x20, ArcadePad::START),
        ];
        let [a, b, c, d] = [0, 1, 2, 3].map(|p| press(input, p, 0xFFFF, &bits));
        self.ports = [c << 8 | d & 0xFF, a << 8 | b & 0xFF];
        // The slots of each monitor's players are the other way round.
        let coin = |p: usize, bit: u8| if input.pads[p].has(ArcadePad::COIN) { bit } else { 0 };
        self.sac.set_switches(coin(0, 2) | coin(1, 1) | coin(2, 8) | coin(3, 4));
    }

    fn line(&mut self, y: i32, at: u64) {
        if y == TIMING.height as i32 {
            self.blank = Some(self.blank.unwrap_or(at));
        }
        if y & 63 == 0 {
            self.draw_to(y - 1);
        }
        if y & 7 == 0 {
            for n in 0..2 {
                let new = self.screens[n].steered(&self.ram[..], y);
                if new != self.screens[n].registers {
                    self.draw_to(y - 1);
                    self.screens[n].registers = new;
                }
            }
        }
    }

    fn draw_to(&mut self, last: i32) {
        let Some(lines) = self.raster.take(last) else { return };
        let mut line = [0u16; TIMING.width];
        for s in &mut self.screens {
            s.prepare(&self.ram[..], &self.graphics, lines);
        }
        for y in lines.0..=lines.1 {
            for (s, half) in self.screens.iter().zip(line.chunks_mut(ONE)) {
                s.row(half, &self.ram[..], &self.graphics, y);
            }
            self.raster.put(y, &line, &self.colors.rgba);
        }
    }

    fn end_sound(&mut self, at: u64, mixer: &mut AudioMixer, render: bool) {
        self.sac.end_frame(TIMING.sound(at), mixer, render);
    }

    fn restart(&mut self) {
        self.second_runs = false;
        self.blank = None;
        self.sac.reset();
        if let Some(s) = &mut self.slapstic {
            s.reset();
        }
    }

    fn clear(&mut self) {
        self.ram.fill(0);
    }

    fn state(&mut self, io: &mut StateIo) {
        for v in self.ram.iter_mut() {
            v.state(io);
        }
        self.colors.state(io);
        self.sac.state(io);
        if let Some(s) = &mut self.slapstic {
            s.state(io);
        }
        self.second.state(io);
        self.second_runs.state(io);
        self.blank.state(io);
        for s in &mut self.screens {
            s.registers.state(io);
        }
    }

    fn ram(&self) -> &[u16] {
        &self.ram[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![
            ("D-pad", "run, choose a play"),
            ("A, Start", "throw, pass, start"),
            ("Select", "coin"),
        ]
    }
}

/// Makes the board for a loaded set.
///
/// # Errors
/// When a region is missing.
pub fn create_driver(
    set: &LoadedRomSet,
    _config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let words = |region: &str| -> Result<Vec<u16>, String> {
        let bytes = set.require_region(region)?;
        Ok(bytes.as_chunks::<2>().0.iter().map(|b| u16::from_be_bytes(*b)).collect())
    };
    let kept = set.require_region("eeprom")?;
    let mut common = Common::new(TIMING, None, 1, kept.len(), 180).idle_low();
    common.eeprom.load(kept);
    // Tournament Cyberball has the larger EEPROM, and a slapstic.
    let tournament = kept.len() > 0x200;
    let tiles = |region: &str| set.require_region(region).map(Tiles::halves4);
    let board = Board {
        common,
        sac: Sac::new(set.require_region("sac:cpu")?.to_vec(), words("sac:dac")?),
        rom: roms::program(set, &[])?,
        second_rom: words("extra")?,
        slapstic: tournament.then(|| Slapstic::new(116)),
        ram: Box::new([0; 0x8000]),
        colors: Colors::new(0x1000, irgb1555),
        second: Cpu::new(),
        second_runs: false,
        blank: None,
        ports: [0xFFFF; 2],
        graphics: Graphics {
            field: tiles("tiles")?,
            characters: tiles("chars")?,
            objects: cyberbal::object_tiles(set.require_region("sprites")?),
        },
        screens: [Screen::new(0x2000, 0, 4), Screen::new(0, 0x800, 4)],
        raster: Raster::new(&TIMING),
    };
    Ok(Box::new(Cabinet::new(set.desc, FAMILY_NAME, Cpu::new(), board)))
}
