//! Escape from the Planet of the Robot Monsters (1989): two 68000s that share 64 KiB, a
//! scrolling playfield, motion objects that shade it, and a JSA I with speech. Guts n' Glory, a
//! prototype, has one 68000 and a JSA II on the same board.
//!
//! Ported from MAME 0.289's `atari/eprom.cpp` (BSD-3-Clause, Aaron Giles).

use cab_board::{m68k, trace};
use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::common::{Cabinet, Common, Machine, Raster, Timing, bus, merge, press};
use super::eprom_roms::{EPROM, GUTS};
use super::motion::{Config, EMPTY, Field, MotionObjects, PRIORITY_SHIFT, stain};
use super::roms::{self, Title};
use super::sound::{Kind, Parts, SoundBoard};
use super::sticks::{self, Converter};
use super::tiles::{Cell, Layout, Tiles, alpha_row, playfield_row};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput};

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_eprom";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari Robot Monsters (two 68000s + 6502, YM2151, TMS5220C)";

const TIMING: Timing = Timing::NTSC;

const fn title(shortname: &'static str, description: &'static str) -> Title {
    Title { shortname, description, year: "1989", players: 2, buttons: 3, analog: true }
}

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[
    title("eprom", "Escape from the Planet of the Robot Monsters (set 1)").on(
        DRIVER_ID,
        TIMING.screen(Orientation::Horizontal),
        EPROM,
    ),
    title("guts", "Guts n' Glory (prototype)").on(
        DRIVER_ID,
        TIMING.screen(Orientation::Horizontal),
        GUTS,
    ),
];

const MOTION: Config = Config {
    reverse: true,
    link: Field::new(0, 0x03FF),
    code: Field::new(1, 0x7FFF),
    color: Field::new(2, 0x000F),
    x: Field::new(2, 0xFF80),
    y: Field::new(3, 0xFF80),
    width: Field::new(3, 0x0070),
    height: Field::new(3, 0x0007),
    hflip: Field::new(3, 0x0008),
    priority: Field::new(2, 0x0070),
    ..Config::BASE
};
const GUTS_MOTION: Config = Config {
    reverse: false,
    height: Field::new(3, 0x000F),
    hflip: Field::new(1, 0x8000),
    ..MOTION
};

/// Where things are in the video memory, in words: the playfield first, and its colours last.
const MOTION_RAM: usize = 0x1000;
const ALPHA_RAM: usize = 0x2000;
const SLIP_RAM: usize = 0x27C0;
const FIELD_COLORS: usize = 0x4000;
const COLORS: usize = 0x800;

/// Cycles in a conversion of the ADC0809: 64 of its clocks, an eighth of the 68000's.
const CONVERSION: u64 = 64 * 8;

struct Board {
    common: Common,
    guts: bool,
    rom: Vec<u16>,
    shared: Box<[u16; 0x8000]>,
    video: Box<[u16; 0x5000]>,
    colors: Box<[u16; COLORS]>,
    rgba: Vec<[u8; 4]>,
    /// The picture's darkness, 0 to 15, and whether it is off.
    dark: u8,
    off: bool,
    /// The second 68000, its program, and whether it runs.
    second: Option<Cpu>,
    second_rom: Vec<u16>,
    second_runs: bool,
    scroll: [u16; 2],
    converter: Converter,
    ports: [u16; 2],
    tiles: Tiles,
    /// The motion objects' own tiles, where they have them.
    sprites: Option<Tiles>,
    characters: Tiles,
    objects: MotionObjects,
    raster: Raster,
}

impl Board {
    /// Where `a` is in the video memory.
    #[inline(always)]
    const fn video_at(&self, a: u32) -> Option<usize> {
        let i = (a >> 1 & 0x7FFF) as usize;
        if self.guts {
            match a >> 12 {
                0xFF8..=0xFFF => Some(i & 0x3FFF),
                0xFF0 | 0xFF1 => Some(FIELD_COLORS | i),
                _ => None,
            }
        } else if a >> 16 == 0x3F && i < 0x5000 {
            Some(i)
        } else {
            None
        }
    }

    #[inline(always)]
    fn read(&mut self, a: u32, at: u64) -> u16 {
        if a < 0xA_0000 {
            self.rom[(a >> 1) as usize]
        } else if a >> 16 == 0x16 {
            self.shared[(a >> 1) as usize & 0x7FFF]
        } else if let Some(i) = self.video_at(a) {
            self.video[i]
        } else {
            self.io_read(a, at)
        }
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u32, at: u64) -> u16 {
        match (a >> 16, a >> 4 & 0xFFF) {
            (0x0E, 0x00..=0x3F) => u16::from(self.common.eeprom.read((a >> 1) as usize & 0x1FF)),
            (0x26, 0) => self.ports[0],
            (0x26, 1) => {
                let (command, answer) = self.common.waiting(at);
                self.ports[1] & 0xFF00
                    | 0xE0
                    | u16::from(!self.common.vblank(at))
                    | u16::from(!self.common.service) << 1
                    | u16::from(!answer) << 2
                    | u16::from(!command) << 3
                    | u16::from(self.converter.done(at)) << 4
            }
            (0x26, 2) => u16::from(self.converter.read((a >> 1) as usize & 3, at)),
            (0x26, 3) => u16::from(self.common.answer(at)),
            (0x3E, 0x00..=0xFF) => self.colors[(a >> 1) as usize & 0x7FF],
            // Nothing drives the rest, nor the upper half of the byte-wide parts.
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        let w = if a >> 16 == 0x16 {
            &mut self.shared[(a >> 1) as usize & 0x7FFF]
        } else if let Some(i) = self.video_at(a) {
            &mut self.video[i]
        } else {
            return self.io_write(a, v, mask, at);
        };
        *w = merge(*w, v, mask);
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        match (a >> 16, a >> 4 & 0xFFF) {
            (0x0E, 0x00..=0x3F) if mask & 0xFF != 0 => {
                self.common.eeprom.write((a >> 1) as usize & 0x1FF, v as u8);
            }
            (0x1F, _) => self.common.eeprom.unlock(),
            (0x2E, _) => self.common.kick(),
            (0x3E, 0x00..=0xFF) => {
                let i = (a >> 1) as usize & 0x7FF;
                let new = merge(self.colors[i], v, mask);
                if new != self.colors[i] {
                    self.draw_before(at, 1);
                    self.colors[i] = new;
                    self.light(i);
                }
            }
            (0x36, _) => self.control(a, v, mask, at),
            _ => {}
        }
    }

    /// The registers that both 68000s write.
    fn control(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        let low = mask & 0xFF != 0;
        match a >> 4 & 0xFFF {
            0 => self.common.irqs.clear(4),
            1 if low && !self.guts => {
                self.draw_before(at, 1);
                self.off = v & 0x20 != 0;
                let dark = (v >> 1 & 15) as u8;
                if dark != self.dark {
                    self.dark = dark;
                    for i in 0..COLORS {
                        self.light(i);
                    }
                }
                let runs = v & 1 != 0;
                if runs && !self.second_runs {
                    self.start_second(at);
                }
                self.second_runs = runs;
            }
            2 => self.common.reset_sound(at),
            3 if low => self.common.command(v as u8, at),
            _ => {}
        }
    }

    /// Works out colour `i`: each 68000 word has four bits of intensity above the three colours.
    fn light(&mut self, i: usize) {
        let v = u32::from(self.colors[i]);
        let by = (v >> 12 & 15) + 1;
        let by = by * 4u32.saturating_sub(u32::from(self.dark));
        let c = |s: u32| ((v >> s & 15) * by / 4) as u8;
        self.rgba[i] = [c(8), c(4), c(0), 0xFF];
    }

    fn start_second(&mut self, at: u64) {
        if let Some(mut cpu) = self.second.take() {
            cpu.set_cycles(at);
            m68k::reset(&mut cpu, &mut Second(self));
            self.second = Some(cpu);
        }
    }

    const fn quiet(&self, a: u32) -> bool {
        a >> 16 != 0x36 && a >> 16 != 0x26
    }

    #[inline(always)]
    const fn pure(&self, a: u32) -> bool {
        a < 0xA_0000 || a >> 16 == 0x16 || self.video_at(a).is_some()
    }
}

bus!(Board);

/// The board as the second 68000 sees it.
struct Second<'a>(&'a mut Board);

impl Second<'_> {
    #[inline(always)]
    fn word(&mut self, a: u32, at: u64) -> u16 {
        match a >> 16 {
            0x00..=0x07 => self.0.second_rom[(a >> 1) as usize],
            0x16 => self.0.shared[(a >> 1) as usize & 0x7FFF],
            0x26 => self.0.io_read(a, at),
            _ => 0,
        }
    }

    #[inline(always)]
    fn put(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        match a >> 16 {
            0x16 => {
                let w = &mut self.0.shared[(a >> 1) as usize & 0x7FFF];
                *w = merge(*w, v, mask);
            }
            0x36 => self.0.control(a, v, mask, at),
            _ => {}
        }
    }

    /// The vertical blank is the only interrupt here.
    #[inline(always)]
    fn level(&self, sample: u64) -> u8 {
        let irqs = &self.0.common.irqs;
        if irqs.held & 0x10 != 0 && sample > irqs.at[4] { 4 } else { 0 }
    }
}

impl forge_m68000::Bus for Second<'_> {
    #[inline(always)]
    fn read_byte(&mut self, a: u32, at: u64) -> u8 {
        let v = self.word(a & !1, at);
        if a & 1 == 0 { (v >> 8) as u8 } else { v as u8 }
    }

    #[inline(always)]
    fn read_word(&mut self, a: u32, at: u64) -> u16 {
        self.word(a, at)
    }

    #[inline(always)]
    fn write_byte(&mut self, a: u32, v: u8, at: u64) {
        let mask = if a & 1 == 0 { 0xFF00 } else { 0x00FF };
        self.put(a & !1, u16::from(v) * 0x101, mask, at);
    }

    #[inline(always)]
    fn write_word(&mut self, a: u32, v: u16, at: u64) {
        self.put(a, v, 0xFFFF, at);
    }

    #[inline(always)]
    fn ipl(&mut self, at: u64) -> u8 {
        self.level(at)
    }

    #[inline(always)]
    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.level(sample)
    }
}

impl Machine for Board {
    const STATE: ([u8; 4], u32) = (*b"EPRM", 1);
    const SLICES: u64 = 4;

    fn run_second(&mut self, until: u64) {
        let Some(mut cpu) = self.second.take() else { return };
        if self.second_runs {
            cpu.invalidate_irq_cache();
            trace::run_m68k_as("extra", &mut cpu, &mut Second(self), until, |_| true);
        }
        self.second = Some(cpu);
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
        let buttons = [
            (0x100, ArcadePad::BTN2),
            (0x200, ArcadePad::BTN1),
            (0x200, ArcadePad::START),
            (0x800, ArcadePad::BTN3),
        ];
        self.ports = [press(input, 0, 0xFFFF, &buttons), press(input, 1, 0xFFFF, &buttons)];
        // The sideways potentiometers are the other way round.
        let ((ax, ay), (bx, by)) = (sticks::volts(input, 0), sticks::volts(input, 1));
        self.converter.inputs = [ay, ax.wrapping_neg(), by, bx.wrapping_neg()];
        self.common.coins(input, [0, 1]);
    }

    fn line(&mut self, y: i32, at: u64) {
        if y == TIMING.height as i32 {
            self.common.irqs.raise(4, at);
        }
        if y == 0 {
            self.scroll = [0, 1].map(|i| self.video[ALPHA_RAM + 0x780 + i] >> 7);
        }
        if y & 63 == 0 {
            self.draw_to(y - 1);
        }
    }

    fn draw_to(&mut self, last: i32) {
        let Some((first, last)) = self.raster.take(last) else { return };
        let mut line = [0u16; TIMING.width];
        if self.off {
            for y in first..=last {
                self.raster.put(y, &line, &[[0, 0, 0, 0xFF]]);
            }
            return;
        }
        let [x, down] = self.scroll.map(usize::from);
        self.objects.scroll = (x as i32, down as i32);
        self.objects.draw(
            &self.video[MOTION_RAM..MOTION_RAM + 0x1000],
            &self.video[SLIP_RAM..SLIP_RAM + 0x40],
            self.sprites.as_ref().unwrap_or(&self.tiles),
            (first, last),
        );
        let video = &self.video;
        for y in first..=last {
            let row = (y as usize + down) & 0x1FF;
            playfield_row(&mut line, &self.tiles, x, row & 7, |column| {
                let i = (column & 63) << 6 | row >> 3;
                let v = video[i];
                Cell {
                    tile: u32::from(v & 0x7FFF),
                    color: 0x200 | (video[FIELD_COLORS + i] >> 8 & 15) << 4,
                    flip: v & 0x8000 != 0,
                }
            });
            let objects = self.objects.row(y as usize);
            let mut stains = false;
            if let Some(objects) = objects {
                for (p, &o) in line.iter_mut().zip(objects) {
                    if o == EMPTY {
                        continue;
                    }
                    if o >> PRIORITY_SHIFT & 4 != 0 {
                        stains |= o & 2 != 0;
                    } else if self.guts {
                        if *p & 8 == 0 || o >> PRIORITY_SHIFT >= *p >> 5 & 3 {
                            *p = o & 0xFFF;
                        }
                    } else {
                        *p = over(*p, o);
                    }
                }
            }
            let characters = &video[ALPHA_RAM + (y as usize >> 3 << 6)..][..64];
            alpha_row(&mut line, &self.characters, y as usize & 7, |n| {
                let v = characters[n];
                let color = (v >> 10 & 0x0F | v >> 9 & 0x20) << 2;
                (u32::from(v & 0x3FF), color, v & 0x8000 != 0)
            });
            if stains && let Some(objects) = objects {
                for x in 0..line.len() {
                    if objects[x] != EMPTY
                        && objects[x] & (4 << PRIORITY_SHIFT | 2) == 4 << PRIORITY_SHIFT | 2
                    {
                        stain(&mut line[x..], &objects[x..]);
                    }
                }
            }
            self.raster.put(y, &line, &self.rgba);
        }
    }

    fn restart(&mut self) {
        self.second_runs = false;
        self.shared[0x6600] = 0;
    }

    fn clear(&mut self) {
        self.shared.fill(0);
        self.video.fill(0);
    }

    fn state(&mut self, io: &mut StateIo) {
        for v in self.shared.iter_mut().chain(self.video.iter_mut()).chain(self.colors.iter_mut()) {
            v.state(io);
        }
        self.dark.state(io);
        self.off.state(io);
        if let Some(cpu) = &mut self.second {
            cpu.state(io);
        }
        self.second_runs.state(io);
        self.scroll.state(io);
        self.converter.state(io);
        if io.loading() {
            for i in 0..COLORS {
                self.light(i);
            }
        }
    }

    fn ram(&self) -> &[u16] {
        &self.shared[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![
            ("Left stick, D-pad", "walk"),
            ("A, Start", "fire, start"),
            ("B", "bomb"),
            ("X", "duck"),
            ("Select", "coin"),
        ]
    }
}

/// What is seen of playfield pen `p` under pen `o` of a motion object, as the board's logic
/// chips decide.
#[inline(always)]
fn over(p: u16, o: u16) -> u16 {
    let (object, field) = (o >> PRIORITY_SHIFT & 3, p >> 4 & 3);
    let low = p & 8 == 0;
    // The object's colour loses its upper bits.
    let plain = low
        && (field == 3 && object & 1 == 0
            || field & 2 != 0 && object & 2 == 0
            || field & 1 != 0 && object == 0);
    let front = object == 3
        || !low
        || field != 3 && object & 2 != 0
        || field & 2 == 0 && object & 1 != 0
        || field == 0 && object == 0;
    // Pen 1 is a shadow.
    let shadow = o & 15 == 1;
    if front && !shadow {
        return if plain { o & 0xF8F } else { o & 0xFFF };
    }
    let mut p = p;
    if shadow && o & 0xF0 != 0 && !plain {
        p |= 0x100;
    }
    if shadow {
        p |= 0x80;
    }
    p
}

/// Makes the board for a loaded set.
///
/// # Errors
/// When a region is missing.
pub fn create_driver(
    set: &LoadedRomSet,
    _config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let guts = set.region("extra").is_none();
    let tiles = |region: &str| -> Result<Tiles, String> {
        let rom: Vec<u8> = set.require_region(region)?.iter().map(|b| !b).collect();
        let q = rom.len() / 4 * 8;
        let layout = Layout {
            planes: &[0, q, q * 2, q * 3],
            x: &[0, 1, 2, 3, 4, 5, 6, 7],
            y: &[0, 8, 16, 24, 32, 40, 48, 56],
            step: 64,
        };
        Ok(Tiles::decode(&rom, rom.len() / 32, &layout))
    };
    let rom = roms::program(set, &[])?;
    let mut second_rom = Vec::new();
    if let Some(extra) = set.region("extra") {
        second_rom.extend(extra.as_chunks::<2>().0.iter().map(|b| u16::from_be_bytes(*b)));
        // The last chips are on both processors' buses.
        second_rom[0x3_0000..].copy_from_slice(&rom[0x3_0000..0x4_0000]);
    }
    let sound = SoundBoard::new(Parts {
        kind: if guts { Kind::Jsa2 } else { Kind::Jsa1 },
        program: set.require_region("jsa:cpu")?.to_vec(),
        pokey: false,
        speech: !guts,
        samples: set.region("jsa:oki1").map_or_else(Vec::new, <[u8]>::to_vec),
        swapped: false,
        mono: true,
        level: if guts { 256 } else { 102 },
    });
    let board = Board {
        common: Common::new(TIMING, Some(sound), 6, 0x200, 180).idle_low(),
        guts,
        rom,
        shared: Box::new([0; 0x8000]),
        video: Box::new([0; 0x5000]),
        colors: Box::new([0; COLORS]),
        rgba: vec![[0, 0, 0, 0xFF]; COLORS],
        dark: 0,
        off: false,
        second: (!guts).then(Cpu::new),
        second_rom,
        second_runs: false,
        scroll: [0; 2],
        converter: Converter::new(CONVERSION),
        ports: [0xFFFF; 2],
        tiles: tiles(if guts { "tiles" } else { "spr_tiles" })?,
        sprites: if guts { Some(tiles("sprites")?) } else { None },
        characters: Tiles::alpha(set.require_region("chars")?),
        objects: MotionObjects::new(
            if guts { GUTS_MOTION } else { MOTION },
            TIMING.width,
            TIMING.height,
        ),
        raster: Raster::new(&TIMING),
    };
    Ok(Box::new(Cabinet::new(set.desc, FAMILY_NAME, Cpu::new(), board)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object(priority: u16, color: u16, pen: u16) -> u16 {
        priority << PRIORITY_SHIFT | 0x100 | color << 4 | pen
    }

    #[test]
    fn an_object_of_the_highest_priority_is_always_in_front() {
        for field in 0..4 {
            assert_eq!(over(0x200 | field << 4, object(3, 5, 2)), 0x152);
        }
        assert_eq!(over(0x220, object(0, 5, 2)), 0x220, "behind priority 2");
        assert_eq!(over(0x228, object(0, 5, 2)), 0x152, "but not behind its upper pens");
    }

    #[test]
    fn pen_1_is_a_shadow() {
        assert_eq!(over(0x200, object(3, 5, 1)), 0x380);
        assert_eq!(over(0x200, object(3, 0, 1)), 0x280);
    }
}
