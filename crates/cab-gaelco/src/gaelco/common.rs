//! What the Gaelco and ESD boards share: ROM words, tile decoding, DIP switches, the frame
//! clock and an MSM6295 with a banked window.

use cab_board::drive::Drive;
use cab_board::{Difficulty, DriverConfig};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};

/// Declares a [`cab_rom::RomSetDesc`] from a compact table:
/// `NAME, "set", parent, "title", "year", "maker", driver, [width, height, hz, orientation],
/// players, buttons, pointer, analog, { "region" size fill [ [name, size, crc, offset, flag] ... ]; ... }`.
#[macro_export]
macro_rules! romset {
    ($id:ident, $name:literal, $parent:expr, $title:literal, $year:literal, $maker:literal,
     $driver:expr, [$w:literal, $h:literal, $hz:literal, $o:ident], $players:literal,
     $buttons:literal, $pointer:literal, $analog:literal,
     { $( $region:literal, $total:literal, $fill:literal, [ $( [$rom:literal, $size:literal,
        $crc:literal, $off:literal, $flag:ident] )* ]; )* }) => {
        #[doc = $title]
        pub static $id: cab_rom::RomSetDesc = cab_rom::RomSetDesc {
            shortname: $name,
            parent: $parent,
            bios: None,
            description: $title,
            year: $year,
            manufacturer: $maker,
            driver_id: $driver,
            screen: cab_rom::ScreenSpec {
                width: $w,
                height: $h,
                refresh_hz: $hz,
                orientation: cab_rom::Orientation::$o,
            },
            players: $players,
            buttons: $buttons,
            uses_pointer: $pointer,
            uses_analog: $analog,
            regions: &[ $( cab_rom::RomRegionDesc {
                name: $region,
                total_size: $total,
                fill_byte: $fill,
                entries: &[ $( cab_rom::RomEntry {
                    name: $rom,
                    size: $size,
                    crc32: $crc,
                    offset: $off,
                    flags: cab_rom::RomFlags::$flag,
                } ),* ],
            } ),* ],
        };
    };
}
pub use romset;

/// A program ROM as big-endian words, filled to a power of two.
#[must_use]
pub fn rom_words(rom: &[u8]) -> Vec<u16> {
    let mut words: Vec<u16> =
        rom.as_chunks::<2>().0.iter().map(|b| u16::from_be_bytes(*b)).collect();
    words.resize(words.len().next_power_of_two(), 0);
    words
}

/// The byte at `addr` of `word`, the 68000's way: the even address is the high byte.
#[inline(always)]
#[must_use]
pub const fn byte_of(word: u16, addr: u32) -> u8 {
    if addr & 1 == 0 { (word >> 8) as u8 } else { word as u8 }
}

/// Writes the bits of `val` that `mask` selects.
#[inline(always)]
pub fn merge(word: &mut u16, val: u16, mask: u16) {
    *word = (*word & !mask) | (val & mask);
}

/// A byte write as a word write: `(value, mask)` for [`merge`].
#[inline(always)]
#[must_use]
pub const fn byte_lane(addr: u32, val: u8) -> (u16, u16) {
    if addr & 1 == 0 { ((val as u16) << 8, 0xFF00) } else { (val as u16, 0x00FF) }
}

/// A 5-bit colour level on 8 bits.
#[inline]
#[must_use]
pub const fn pal5(v: u16) -> u8 {
    let v = (v & 0x1F) as u8;
    (v << 3) | (v >> 2)
}

/// Opaque RGBA for an `xBGR_555` word.
#[inline]
#[must_use]
pub const fn xbgr555(w: u16) -> [u8; 4] {
    [pal5(w), pal5(w >> 5), pal5(w >> 10), 0xFF]
}

/// Where a tile's bits are in its ROM, as offsets in bits.
pub struct Layout<'a> {
    /// Planes, the highest pen bit first.
    pub planes: &'a [usize],
    /// First bits of the left and the right 8 columns.
    pub halves: [usize; 2],
    /// Bits from one row to the next.
    pub row: usize,
    /// Bits from one tile to the next.
    pub stride: usize,
}

/// 16x16 tiles decoded to a pen a byte, repeated to a power of two.
pub struct Tiles {
    pens: Vec<[u8; 16]>,
    mask: usize,
}

impl Tiles {
    /// Decodes `count` tiles of `rom`.
    #[must_use]
    pub fn new(rom: &[u8], count: usize, layout: &Layout) -> Self {
        let mut pens = vec![[0u8; 16]; count.next_power_of_two().max(1) * 16];
        for (i, row) in pens.iter_mut().take(count * 16).enumerate() {
            let base = (i / 16) * layout.stride + (i % 16) * layout.row;
            for (half, columns) in layout.halves.iter().enumerate() {
                for &plane in layout.planes {
                    let byte = rom.get((base + columns + plane) >> 3).copied();
                    let bits = byte.unwrap_or(0);
                    for (x, pen) in row[half * 8..half * 8 + 8].iter_mut().enumerate() {
                        *pen = (*pen << 1) | ((bits >> (7 - x)) & 1);
                    }
                }
            }
        }
        // A code past the end starts again at the first tile.
        if count > 0 {
            for i in count * 16..pens.len() {
                pens[i] = pens[i - count * 16];
            }
        }
        let mask = pens.len() / 16 - 1;
        Self { pens, mask }
    }

    /// Row `y` (0 to 15) of tile `code`.
    #[inline(always)]
    #[must_use]
    pub fn row(&self, code: usize, y: usize) -> &[u8; 16] {
        &self.pens[(code & self.mask) * 16 + (y & 15)]
    }
}

/// Whether a row has no pixel but pen 0.
#[inline(always)]
#[must_use]
pub fn is_empty(row: &[u8; 16]) -> bool {
    u128::from_ne_bytes(*row) == 0
}

/// A board's two DIP switch banks: what the factory set, and where the menu's settings go.
#[derive(Clone, Copy, Debug)]
pub struct Dips {
    /// Factory settings of the first and second bank.
    pub idle: [u8; 2],
    /// Bits cleared for free play, in each bank.
    pub free: [u8; 2],
    /// Difficulty: its bank, its bits, and their values from easy to hardest.
    pub difficulty: (usize, u8, [u8; 4]),
}

impl Dips {
    /// Both banks with `config` applied.
    #[must_use]
    pub fn apply(&self, config: &DriverConfig) -> [u8; 2] {
        let mut sw = self.idle;
        let (bank, mask, levels) = self.difficulty;
        let level = match config.difficulty {
            Difficulty::Default => None,
            Difficulty::Easiest | Difficulty::Easy => Some(levels[0]),
            Difficulty::Normal => Some(levels[1]),
            Difficulty::Hard => Some(levels[2]),
            Difficulty::Hardest => Some(levels[3]),
        };
        if let Some(level) = level {
            sw[bank] = (sw[bank] & !mask) | level;
        }
        if config.free_play {
            sw[0] &= !self.free[0];
            sw[1] &= !self.free[1];
        }
        if config.dip_a != 0 {
            sw[0] = config.dip_a;
        }
        if config.dip_b != 0 {
            sw[1] = config.dip_b;
        }
        sw
    }
}

/// A potentiometer wheel's reading: straight ahead is `8A`, as MAME rests it, and the left is
/// above.
#[must_use]
pub fn wheel_position(drive: Drive) -> u8 {
    (0x8A - i32::from(drive.steer) * 0x75 / 32767) as u8
}

/// The main processor's clock against the screen's refresh rate.
#[derive(Clone, Copy, Debug)]
pub struct FrameClock {
    /// The processor's clock at stock speed, in Hz.
    pub hz: u64,
    /// Hundredths of a frame a second.
    pub refresh_x100: u64,
    /// What the refresh rate is counted in: hundredths, if not told otherwise.
    unit: u64,
    /// The clock with the speed setting applied.
    now: u64,
    /// What is left of a frame's 44.1 kHz samples, in samples a hundredth of a frame rate.
    rem: u64,
}

impl FrameClock {
    /// A clock of `hz` with `refresh_x100 / 100` frames a second.
    #[must_use]
    pub const fn new(hz: u64, refresh_x100: u64) -> Self {
        Self { hz, refresh_x100, unit: 100, now: hz, rem: 0 }
    }

    /// A clock of `hz` with `refresh / unit` frames a second, for a rate with more places.
    #[must_use]
    pub const fn with_unit(hz: u64, refresh: u64, unit: u64) -> Self {
        Self { hz, refresh_x100: refresh, unit, now: hz, rem: 0 }
    }

    /// Applies the processor speed setting.
    pub fn set_speed(&mut self, percent: u32) {
        self.now = self.hz * u64::from(percent.clamp(25, 400)) / 100;
    }

    /// The clock with the speed setting applied, in Hz.
    #[must_use]
    pub const fn now(&self) -> u64 {
        self.now
    }

    /// The frame a processor at `cycles` runs next: the cycles it starts and ends at, `None`
    /// for the start of the first, which no vertical blank begins.
    ///
    /// Frame `k` starts at the cycle that `k` refresh periods fall in. The periods and cycles
    /// are whole attoseconds as in MAME, whose 68000 then takes the vertical blank's interrupt
    /// at the same instruction (its traces of Thunder Hoop, Squash and Water Balls).
    #[must_use]
    pub fn bounds(&self, cycles: u64) -> (Option<u64>, u64) {
        const SECOND: u128 = 1_000_000_000_000_000_000;
        let period = SECOND * u128::from(self.unit) / u128::from(self.refresh_x100);
        let cycle = SECOND / u128::from(self.now);
        let edge = |k: u64| (u128::from(k) * period / cycle) as u64;
        let mut k = (u128::from(cycles) * cycle / period) as u64;
        while edge(k + 1) <= cycles {
            k += 1;
        }
        while k > 0 && edge(k) > cycles {
            k -= 1;
        }
        ((k > 0).then(|| edge(k)), edge(k + 1))
    }

    /// When a level that the 68000 sees from cycle `at` on is raised, for
    /// [`cab_board::m68k::Irqs`], which shows it from the cycle after.
    #[must_use]
    pub const fn irq_at(at: u64) -> u64 {
        at.saturating_sub(1)
    }

    /// How many 44.1 kHz sample pairs this frame gets.
    pub fn out_samples(&mut self) -> usize {
        let num = u64::from(DEFAULT_SAMPLE_RATE) * self.unit + self.rem;
        self.rem = num % self.refresh_x100;
        (num / self.refresh_x100) as usize
    }

    /// Forgets the part sample left over.
    pub fn reset(&mut self) {
        self.rem = 0;
    }
}

impl Stateful for FrameClock {
    fn state(&mut self, io: &mut StateIo) {
        self.rem.state(io);
    }
}

/// The level of an MSM6295 in a board's mix: one voice at full volume is full scale.
pub const OKI_GAIN: i32 = 1024;

/// An MSM6295 at 1 MHz, if not told otherwise, with pin 7 high, its sample ROM seen through a fixed part and a window
/// that a latch moves over the whole ROM.
pub struct BankedOki {
    chip: Oki6295,
    rom: Vec<u8>,
    /// The 256 KiB that the chip addresses.
    view: Vec<u8>,
    /// Size of the window at the top of the chip's space (0: no banking).
    window: usize,
    bank: u8,
    /// The chip's clock in Hz.
    hz: u64,
    /// Samples made since power on.
    made: u64,
    buf: Vec<i16>,
}

impl BankedOki {
    /// Chip clocks a sample, with pin 7 high.
    const DIVIDER: u64 = 132;

    /// A chip reading `rom`, the top `window` bytes of its 256 KiB space being banked.
    #[must_use]
    pub fn new(rom: &[u8], window: usize) -> Self {
        let mut view = rom[..rom.len().min(0x4_0000)].to_vec();
        view.resize(0x4_0000, 0);
        let mut oki = Self {
            chip: Oki6295::new(true),
            rom: rom.to_vec(),
            view,
            window,
            bank: 0,
            hz: 1_000_000,
            made: 0,
            buf: Vec::with_capacity(256),
        };
        oki.map();
        oki
    }

    /// The same chip with a clock of `hz`.
    #[must_use]
    pub fn at(mut self, hz: u64) -> Self {
        self.hz = hz;
        self
    }

    fn map(&mut self) {
        if self.window == 0 {
            return;
        }
        let to = &mut self.view[0x4_0000 - self.window..];
        let from = usize::from(self.bank) * self.window;
        match self.rom.get(from..from + self.window) {
            Some(part) => to.copy_from_slice(part),
            None => to.fill(0),
        }
    }

    /// Makes the samples due up to `cycles` of a processor at `clock` Hz.
    pub fn run_to(&mut self, cycles: u64, clock: u64) {
        let due = cycles * self.hz / (clock * Self::DIVIDER);
        while self.made < due {
            self.made += 1;
            self.buf.push(self.chip.step_sample(&self.view));
        }
    }

    /// Moves the window.
    pub fn set_bank(&mut self, bank: u8) {
        if bank != self.bank {
            self.bank = bank;
            self.map();
        }
    }

    /// The status register.
    #[must_use]
    pub fn read(&self) -> u8 {
        self.chip.read_status()
    }

    /// A command byte.
    pub fn write(&mut self, val: u8) {
        self.chip.write(val, &self.view);
    }

    /// Adds this frame's samples to `mixer` and starts the next frame's.
    pub fn mix(&mut self, mixer: &mut AudioMixer, gain_q8: i32) {
        mixer.mix_resampled_mono(&self.buf, gain_q8);
        self.buf.clear();
    }

    /// Back to power on, at `cycles` of a processor at `clock` Hz.
    pub fn reset(&mut self, cycles: u64, clock: u64) {
        self.chip.reset();
        self.bank = 0;
        self.map();
        self.made = cycles * self.hz / (clock * Self::DIVIDER);
        self.buf.clear();
    }
}

impl Stateful for BankedOki {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.bank.state(io);
        self.made.state(io);
        if io.loading() {
            self.map();
            self.buf.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tile_past_the_end_is_the_first_again() {
        let mut rom = vec![0u8; 3 * 32];
        rom[0] = 0x80;
        let layout = Layout { planes: &[0], halves: [0, 128], row: 8, stride: 256 };
        let tiles = Tiles::new(&rom, 3, &layout);
        assert_eq!(tiles.row(0, 0)[0], 1);
        assert_eq!(tiles.row(3, 0), tiles.row(0, 0));
        assert!(is_empty(tiles.row(1, 0)));
    }

    #[test]
    fn menu_settings_change_only_their_switches() {
        let dips = Dips {
            idle: [0xFF, 0xCE],
            free: [0x80, 0],
            difficulty: (1, 0x07, [0x07, 0x06, 0x03, 0x00]),
        };
        let mut config = DriverConfig::default();
        assert_eq!(dips.apply(&config), [0xFF, 0xCE]);
        config.free_play = true;
        config.difficulty = Difficulty::Hardest;
        assert_eq!(dips.apply(&config), [0x7F, 0xC8]);
        config.dip_b = 0x12;
        assert_eq!(dips.apply(&config), [0x7F, 0x12]);
    }

    #[test]
    fn frames_follow_each_other_at_the_refresh_rate() {
        let clock = FrameClock::new(12_000_000, 5_742);
        assert_eq!(clock.bounds(0), (None, 208_986));
        assert_eq!(clock.bounds(208_990), (Some(208_986), 417_972));
        assert_eq!(clock.bounds(106_374_090), (Some(106_374_085), 106_583_072));
        let whole = FrameClock::new(12_000_000, 6_000);
        assert_eq!(whole.bounds(211_799_987), (Some(211_600_000), 211_800_000));
    }

    #[test]
    fn samples_of_a_hundred_frames_add_up() {
        let mut clock = FrameClock::new(12_000_000, 5_742);
        let total: usize = (0..5_742).map(|_| clock.out_samples()).sum();
        assert_eq!(total, 4_410_000);
    }
}
