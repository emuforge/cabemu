//! Atari G42 (1991 to 1992): a G1 with a JSA III, playfield tiles of 64 colours with a priority
//! for each line, objects with priorities, and an ASIC65.
//!
//! Ported from MAME 0.289's `atari/atarig42.cpp` and `atari/atarig42_v.cpp` (BSD-3-Clause, Aaron
//! Giles).

use cab_board::drive::{self, Drive, Shifter};
use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::asic65::{Asic65, KEY};
use super::atarig42_roms::{DANGEREX, GUARDIAN, ROADRIOT};
use super::common::{Cabinet, Colors, Common, Machine, Raster, Timing, bus, merge, press};
use super::rle::{self, Field, RleObjects};
use super::roms::{self, Title};
use super::sound::{Kind, Parts, SoundBoard};
use super::sticks::Converter;
use super::tiles::{Cell, Layout, Tiles, alpha_row, irgb1555, playfield_row};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput};

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_g42";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari G42 (68000 + 6502, YM2151, MSM6295, ASIC65)";

/// The 68000 has the whole 14.318181 MHz, the pixels half of it.
const TIMING: Timing = Timing { clock8: 14_318_181 * 8, line: 912, ..Timing::NTSC };

const fn title(shortname: &'static str, description: &'static str, year: &'static str) -> Title {
    Title { shortname, description, year, players: 2, buttons: 3, analog: false }
}

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[
    title("dangerex", "Danger Express (prototype)", "1992").on(
        DRIVER_ID,
        TIMING.screen(Orientation::Horizontal),
        DANGEREX,
    ),
    Title { players: 3, buttons: 5, ..title("guardian", "Guardians of the 'Hood", "1992") }.on(
        DRIVER_ID,
        TIMING.screen(Orientation::Horizontal),
        GUARDIAN,
    ),
    Title {
        players: 1,
        buttons: 2,
        analog: true,
        ..title("roadriot", "Road Riot 4WD (04 Dec 1991, conversion kit)", "1991")
    }
    .on(DRIVER_ID, TIMING.screen(Orientation::Horizontal), ROADRIOT),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Game {
    RoadRiot,
    DangerExpress,
    Guardians,
}

/// The objects of Danger Express and Guardians.
const OBJECTS: rle::Config = rle::Config {
    columns: (0, TIMING.width as i32 - 1),
    palette: 0x400,
    code: Field::new(0, 0x7FFF),
    color: Field::new(1, 0x03F0),
    x: Field::new(2, 0xFFC0),
    y: Field::new(3, 0xFFC0),
    scale: Field::new(4, 0xFFFF),
    hflip: Field::new(0, 0x8000),
    order: Field::new(6, 0x00FF),
    priority: Field::new(1, 0x0E00),
    layer: Field::NONE,
};

/// Where things are in the RAM at `$FF0000`, in words.
const OBJECT_RAM: usize = 0x800;
const FIELD_RAM: usize = 0x1000;
const ALPHA_RAM: usize = 0x3000;
const COMMAND: usize = 0x3800;

/// What Road Riot's switch test writes to both copies of its settings once the wheel and the pedal
/// went all the way: how far they go, and the check bytes. The set's EEPROM has never seen that,
/// and the game drives straight ahead at half throttle with it.
const CALIBRATED: [(usize, u8); 4] = [(0x00, 0x27), (0x02, 0x66), (0x21, 0xEE), (0x23, 0xEE)];

/// Cycles in a conversion of the ADC0809: 64 of its clocks, a sixteenth of the 68000's.
const CONVERSION: u64 = 64 * 16;

/// The chip that switches the program's last 32 KiB, of which 8 KiB are seen at a time.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Sloop {
    game: Game,
    bank: u8,
    next: u8,
    offset: u8,
    step: u8,
    /// Guardians: the last eight addresses in the chip's own part.
    last: [u32; 8],
}

impl Sloop {
    const fn new(game: Game) -> Self {
        Self { game, bank: 0, next: 0, offset: 0, step: 0, last: [0; 8] }
    }

    /// Sees an access of the program's ROM, at byte address `a`.
    #[inline(always)]
    fn access(&mut self, a: u32) {
        match self.game {
            Game::Guardians if a >= 0x7_F7C0 => self.guardians(a),
            Game::RoadRiot => self.road_riot(a),
            _ => {}
        }
    }

    /// Eight addresses in the key's order in a group of eight words name a bank.
    #[cold]
    fn guardians(&mut self, a: u32) {
        self.last.rotate_left(1);
        self.last[7] = a;
        for bank in 0..4u8 {
            let first = 0x7_F7C0 + u32::from(bank) * 16;
            if self.last.iter().zip(KEY).all(|(&a, o)| a == first + u32::from(o)) {
                self.bank = bank;
            }
        }
    }

    /// Either a start, a key and a bank, or steps that are added to the bank, and an end.
    #[inline(always)]
    fn road_riot(&mut self, a: u32) {
        match a {
            0x6_8000 => self.step = 1,
            0x6_8EEE if self.step == 1 => self.step = 2,
            0x0_0124 => self.choose(0),
            0x0_0678 => self.choose(1),
            0x0_0ABC => self.choose(2),
            0x0_1024 => self.choose(3),
            0x6_9158 | 0x6_A690 | 0x6_E708 | 0x7_1166 => {
                if self.step == 3 {
                    self.bank = self.next;
                }
                self.step = 0;
            }
            0x5_EDB4 => self.add(2),
            0x5_DB0A => self.add(1),
            0x5_F042 if self.step == 10 => {
                self.bank = (self.bank + self.offset) & 3;
                self.offset = 0;
                self.step = 0;
            }
            _ => {}
        }
    }

    fn choose(&mut self, bank: u8) {
        if self.step == 2 {
            self.next = bank;
            self.step = 3;
        }
    }

    fn add(&mut self, n: u8) {
        if self.step == 0 {
            self.step = 10;
            self.offset = 0;
        }
        self.offset = self.offset.wrapping_add(n) & 3;
    }
}

impl Stateful for Sloop {
    fn state(&mut self, io: &mut StateIo) {
        self.bank.state(io);
        self.next.state(io);
        self.offset.state(io);
        self.step.state(io);
        self.last.state(io);
        if io.loading() {
            self.bank &= 3;
        }
    }
}

struct Board {
    common: Common,
    game: Game,
    rom: Vec<u16>,
    sloop: Sloop,
    asic: Asic65,
    ram: Box<[u16; 0x8000]>,
    more: Box<[u16; 0x800]>,
    colors: Colors,
    latch: u16,
    /// The playfield: its scrolling, its bank of tiles, and its colours with its priority.
    scroll: [u16; 2],
    bank: u16,
    shade: u16,
    converter: Converter,
    ports: [u16; 2],
    tiles: Tiles,
    characters: Tiles,
    objects: RleObjects,
    raster: Raster,
}

impl Board {
    #[inline(always)]
    fn read(&mut self, a: u32, at: u64) -> u16 {
        if a < 0x8_0000 {
            self.sloop.access(a);
            let a = if a < 0x7_8000 || self.game == Game::DangerExpress {
                a
            } else {
                0x7_8000 | u32::from(self.sloop.bank) << 13 | a & 0x1FFF
            };
            self.rom[(a >> 1) as usize]
        } else if a >> 16 == 0xFF {
            self.ram[(a >> 1) as usize & 0x7FFF]
        } else {
            self.io_read(a, at)
        }
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u32, at: u64) -> u16 {
        match a {
            // Guardians calls this address, where its protection was: it returns.
            0x08_0000 => 0x4E75,
            0xE0_0000 => self.ports[0],
            0xE0_0002 => self.ports[1],
            0xE0_0010 => {
                let (command, answer) = self.common.waiting(at);
                let road_riot = self.game == Game::RoadRiot;
                0xFF07
                    | u16::from(!road_riot || self.converter.done(at)) << 3
                    | u16::from(!answer) << 4
                    | u16::from(!command) << 5
                    | u16::from(!self.common.service) << 6
                    | u16::from(!self.common.vblank(at)) << 7
            }
            0xE0_0012 => {
                let (command, answer) = self.common.waiting(at);
                u16::from(answer) << 5 | u16::from(!command) << 6
            }
            0xE0_0020..=0xE0_002F => {
                let v = if self.game == Game::RoadRiot {
                    self.converter.read((a >> 1) as usize & 7, at)
                } else {
                    0xFF
                };
                u16::from(v) << 8
            }
            0xE0_0030 => u16::from(self.common.answer(at)),
            0xE8_0000..=0xE8_0FFF => self.more[(a >> 1) as usize & 0x7FF],
            0xF4_0000 => self.asic.status(at),
            0xF6_0000 => self.asic.read(at),
            0xFA_0000..=0xFA_0FFF => u16::from(self.common.eeprom.read((a >> 1) as usize & 0x7FF)),
            0xFC_0000..=0xFC_0FFF => self.colors.ram[(a >> 1) as usize & 0x7FF],
            // Nothing drives the rest.
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        if a >> 16 == 0xFF {
            let i = (a >> 1) as usize & 0x7FFF;
            self.ram[i] = merge(self.ram[i], v, mask);
            if i == COMMAND {
                self.objects.command(v == 0);
            }
        } else {
            self.io_write(a, v, mask, at);
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        let low = mask & 0xFF != 0;
        match a {
            0..0x08_0000 => self.sloop.access(a),
            0xE0_0020..=0xE0_002F if mask >> 8 != 0 => {
                self.converter.start((a >> 1) as usize & 7, at);
            }
            0xE0_0040 if low => self.common.command(v as u8, at),
            0xE0_0050 => self.set_latch(v, mask, at),
            0xE0_0060 => self.common.eeprom.unlock(),
            0xE0_3000 => self.common.irqs.clear(4),
            0xE0_3800 => self.common.kick(),
            0xE8_0000..=0xE8_0FFF => {
                let w = &mut self.more[(a >> 1) as usize & 0x7FF];
                *w = merge(*w, v, mask);
            }
            0xF8_0000 | 0xF8_0002 => self.asic.write(a & 2 != 0, v, at),
            0xFA_0000..=0xFA_0FFF if low => {
                self.common.eeprom.write((a >> 1) as usize & 0x7FF, v as u8);
            }
            0xFC_0000..=0xFC_0FFF => {
                let i = (a >> 1) as usize & 0x7FF;
                let new = merge(self.colors.ram[i], v, mask);
                if new != self.colors.ram[i] {
                    self.draw_before(at, 1);
                    self.colors.set(i, new);
                }
            }
            _ => {}
        }
    }

    /// The latch: the ASIC65's reset, the objects' control, and the sound computer's reset.
    fn set_latch(&mut self, v: u16, mask: u16, at: u64) {
        self.latch = merge(self.latch, v, mask);
        if mask >> 8 != 0 {
            self.asic.hold(self.latch & 0x4000 == 0, at);
            let control = (self.latch >> 11 & 7) as u8;
            if self.objects.changes(control) {
                self.draw_before(at, 0);
                let line = self.common.line(at).min(TIMING.height as i32);
                self.objects.control(control, &mut self.ram[..OBJECT_RAM], line);
            }
        }
        if mask & 0xFF != 0 {
            let held = self.latch & 0x10 == 0;
            self.common.catch_up(at);
            if held {
                self.common.irqs.clear(5);
            }
            if let Some(s) = &mut self.common.sound {
                s.hold(held);
            }
        }
    }

    const fn quiet(&self, a: u32) -> bool {
        a >> 16 == 0xFF
    }

    #[inline(always)]
    const fn pure(&self, a: u32) -> bool {
        // The program's bank chip has to see what is read.
        a >> 16 == 0xFF || a < 0x5_0000 && a > 0x1024
    }

    /// Takes the scrolling of the eight lines from `y` on, which the characters' hidden columns
    /// hold.
    fn steer(&mut self, y: i32) {
        let from = ALPHA_RAM + (y as usize / 8) * 64 + 48;
        for i in 0..8 {
            let line = y + i;
            let across = self.ram[from + i as usize * 2];
            let down = self.ram[from + i as usize * 2 + 1];
            let mut new = (self.scroll, self.bank, self.shade);
            if across & 0x8000 != 0 {
                new.0[0] = across >> 5 & 0x3FF;
                new.2 = across & 0x1F;
            }
            if down & 0x8000 != 0 {
                new.0[1] = (down >> 6).wrapping_sub(line as u16) & 0x1FF;
                new.1 = down & 7;
            }
            if new != (self.scroll, self.bank, self.shade) {
                self.draw_to(line - 1);
                (self.scroll, self.bank, self.shade) = new;
            }
        }
    }
}

bus!(Board);

impl Machine for Board {
    const STATE: ([u8; 4], u32) = (*b"AG42", 1);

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
        let ways = [
            (0x10, ArcadePad::RIGHT),
            (0x20, ArcadePad::LEFT),
            (0x40, ArcadePad::DOWN),
            (0x80, ArcadePad::UP),
        ];
        let half = |p: usize, buttons: [(u16, u16); 3]| {
            press(input, p, press(input, p, 0xFF, &ways), &buttons)
        };
        self.ports = match self.game {
            Game::RoadRiot => {
                let drive = Drive::read(input, 0);
                let (wheel, pedal) = (drive.steer_in(0x11, 0xFE), drive.gas_in(0x11, 0xFE));
                self.converter.inputs = [wheel, pedal, 0xFF, 0xFF];
                let [x, y, b, l2] = drive.extra;
                let mut port = press(input, 0, 0xFFFF, &[(0x100, ArcadePad::START)]);
                if x || b {
                    port &= !0x400;
                }
                if y || l2 {
                    port &= !0x200;
                }
                [port, 0xFFFF]
            }
            Game::DangerExpress => {
                let player = |p| {
                    let three = [(2, ArcadePad::BTN3), (4, ArcadePad::BTN1), (8, ArcadePad::BTN2)];
                    half(p, three) << 8 | 0xFF
                };
                [player(0), player(1)]
            }
            Game::Guardians => {
                let three = [(2, ArcadePad::BTN5), (4, ArcadePad::BTN1), (8, ArcadePad::BTN4)];
                let more = (0..3).fold(0xFF, |port, p| {
                    let two = [
                        (1 << (p * 2), ArcadePad::BTN3),
                        (2 << (p * 2), ArcadePad::BTN2),
                        (2 << (p * 2), ArcadePad::START),
                    ];
                    press(input, p, port, &two)
                });
                [half(0, three) << 8 | half(2, three), half(1, three) << 8 | more]
            }
        };
        // A JSA III has its two slots the other way round.
        self.common.coins(input, [1, 0, 1]);
    }

    fn line(&mut self, y: i32, at: u64) {
        if y == TIMING.height as i32 {
            self.objects.vblank();
            self.common.irqs.raise(4, at);
        }
        if y & 7 == 0 && y < 256 {
            self.draw_to(y - 1);
            self.steer(y);
        }
    }

    fn draw_to(&mut self, last: i32) {
        let Some((first, last)) = self.raster.take(last) else { return };
        let mut line = [0u16; TIMING.width];
        let ram = &self.ram;
        let bank = u32::from(self.bank) << 12;
        let base = if self.game == Game::RoadRiot { 32 } else { 0 };
        let shade = base + (self.shade << 3 & 0x18);
        let front = self.shade >> 2 & 7;
        let [x, down] = self.scroll.map(usize::from);
        for y in first..=last {
            let row = (y as usize + down) & 0x1FF;
            playfield_row(&mut line, &self.tiles, x, row & 7, |column| {
                // The left half of the map is the second half of its RAM.
                let half = !column << 6 & 0x1000;
                let v = ram[FIELD_RAM + (half | row >> 3 << 6 | column & 63)];
                Cell {
                    tile: bank | u32::from(v & 0xFFF),
                    color: (shade + (v >> 12 & 7)) * 32,
                    flip: v & 0x8000 != 0,
                }
            });
            for (p, &o) in line.iter_mut().zip(self.objects.row(0, y as usize)) {
                if o != 0 && o >> rle::PRIORITY_SHIFT >= front {
                    *p = o & 0xFFF;
                }
            }
            let characters = &ram[ALPHA_RAM + (y as usize >> 3 << 6)..][..64];
            alpha_row(&mut line, &self.characters, y as usize & 7, |n| {
                let v = characters[n];
                (u32::from(v & 0xFFF), (v >> 12) * 16, v & 0x8000 != 0)
            });
            self.raster.put(y, &line, &self.colors.rgba);
        }
    }

    fn end_sound(&mut self, at: u64, mixer: &mut cab_sched::AudioMixer, render: bool) {
        self.asic.run(at);
        if let Some(s) = &mut self.common.sound {
            s.end_frame(TIMING.sound(at), mixer, render);
        }
    }

    fn restart(&mut self) {
        self.sloop = Sloop::new(self.game);
    }

    fn clear(&mut self) {
        self.ram.fill(0);
        self.more.fill(0);
    }

    fn state(&mut self, io: &mut StateIo) {
        for v in self.ram.iter_mut().chain(self.more.iter_mut()) {
            v.state(io);
        }
        self.sloop.state(io);
        self.asic.state(io);
        self.colors.state(io);
        self.latch.state(io);
        self.scroll.state(io);
        self.bank.state(io);
        self.shade.state(io);
        self.converter.state(io);
        self.objects.state(io);
    }

    fn ram(&self) -> &[u16] {
        &self.ram[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        match self.game {
            Game::RoadRiot => drive::hints(Shifter::None, false, &["shoot", "shoot"]),
            Game::DangerExpress => {
                vec![("D-pad", "move"), ("A, B, X", "attack"), ("Select", "coin")]
            }
            Game::Guardians => vec![
                ("D-pad", "move"),
                ("A, B, X, Y, L1", "the five buttons"),
                ("Start", "start (as B)"),
                ("Select", "coin"),
            ],
        }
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
    let game = match set.desc.parent.unwrap_or(set.desc.shortname) {
        "roadriot" => Game::RoadRiot,
        "dangerex" => Game::DangerExpress,
        _ => Game::Guardians,
    };
    let words = |region: &str| -> Result<Vec<u16>, String> {
        let bytes = set.require_region(region)?;
        Ok(bytes.as_chunks::<2>().0.iter().map(|b| u16::from_be_bytes(*b)).collect())
    };
    let sound = SoundBoard::new(Parts {
        kind: Kind::Jsa3,
        program: set.require_region("jsa:cpu")?.to_vec(),
        pokey: false,
        speech: false,
        samples: set.require_region("jsa:oki1")?.to_vec(),
        swapped: false,
        mono: true,
        level: 205,
    });
    let road_riot = game == Game::RoadRiot;
    let objects = if road_riot {
        rle::Config { palette: 0x200, color: Field::new(1, 0x01F0), ..OBJECTS }
    } else {
        OBJECTS
    };
    let asic = if road_riot {
        Asic65::with_program(&words("asic65:asic65cpu")?, TIMING.clock8)
    } else {
        Asic65::guardians(TIMING.clock8)
    };
    let mut common = Common::new(TIMING, Some(sound), 5, 0x800, 180).idle_low();
    if let Ok(kept) = set.require_region("eeprom") {
        let mut kept = kept.to_vec();
        if road_riot {
            for (i, v) in CALIBRATED {
                kept[i] = v;
                kept[i + 0x2A] = v;
            }
        }
        common.eeprom.load(&kept);
    }
    let board = Board {
        common,
        game,
        rom: roms::program(set, &[])?,
        sloop: Sloop::new(game),
        asic,
        ram: Box::new([0; 0x8000]),
        more: Box::new([0; 0x800]),
        colors: Colors::new(0x800, irgb1555),
        latch: 0,
        scroll: [0; 2],
        bank: 0,
        shade: 0,
        converter: Converter::new(CONVERSION),
        ports: [0xFFFF; 2],
        tiles: playfield_tiles(set.require_region("tiles")?),
        characters: Tiles::packed4(set.require_region("chars")?),
        objects: RleObjects::new(objects, words("rle")?, TIMING.width, TIMING.height, 1),
        raster: Raster::new(&TIMING),
    };
    Ok(Box::new(Cabinet::new(set.desc, FAMILY_NAME, Cpu::new(), board)))
}

/// The playfield's tiles have six planes: four packed in two thirds of the ROMs, and two in the
/// last third.
pub(super) fn playfield_tiles(rom: &[u8]) -> Tiles {
    let third = rom.len() / 3;
    let f = third * 8;
    let count = third / 16;
    let y: [usize; 8] = std::array::from_fn(|i| i * 16);
    let packed = Layout {
        planes: &[0, 1, 2, 3],
        x: &[f, f + 4, 0, 4, f + 8, f + 12, 8, 12],
        y: &y,
        step: 128,
    };
    let tiles = Tiles::decode(rom, count, &packed);
    let mut pixels = Vec::with_capacity(count * 64);
    for tile in 0..count {
        for y in 0..8 {
            let bits = &rom[third * 2 + tile * 16 + y * 2..][..2];
            let row = tiles.row(tile as u32, y);
            pixels.extend(row.iter().enumerate().map(|(x, &p)| {
                // The leftmost pixel of each four is the lowest bit.
                let b = bits[x / 4] >> (x & 3);
                p | (b >> 4 & 1) << 5 | (b & 1) << 4
            }));
        }
    }
    Tiles::from_pixels(8, 8, 64, pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guardians_bank_chip_wants_eight_addresses_in_order() {
        let mut s = Sloop::new(Game::Guardians);
        for o in [0, 14, 2, 12, 4, 10, 6] {
            s.access(0x7_F7E0 + o);
        }
        assert_eq!(s.bank, 0);
        s.access(0x7_F7E8);
        assert_eq!(s.bank, 2);
    }

    #[test]
    fn road_riots_bank_chip_takes_a_bank_or_steps() {
        let mut s = Sloop::new(Game::RoadRiot);
        for a in [0x6_8000, 0x6_8EEE, 0x0_0ABC, 0x6_E708] {
            s.access(a);
        }
        assert_eq!(s.bank, 2);
        for a in [0x5_EDB4, 0x5_DB0A, 0x5_F042] {
            s.access(a);
        }
        assert_eq!(s.bank, 1);
    }

    #[test]
    fn a_playfield_tile_has_its_upper_planes_in_the_last_third() {
        let mut rom = vec![0; 48];
        (rom[0], rom[16]) = (0x3F, 0x12);
        rom[32] = 0x18;
        let t = playfield_tiles(&rom);
        assert_eq!(&t.row(0, 0)[..4], &[0x21, 2, 3, 0x1F]);
    }
}
