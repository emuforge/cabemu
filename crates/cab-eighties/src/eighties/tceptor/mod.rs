//! Namco's Thunder Ceptor.
//!
//! Port of MAME 0.289's `src/mame/namco/tceptor.cpp` and `tceptor_v.cpp` by BUT (BSD-3-Clause). A 6809
//! runs the game, a 68000 the C45 road and the sprites, and a 63701 the controls and the CUS30; two
//! 65C02s play a YM2151 and an 8-bit DAC.

mod road;
mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_6502::Variant;
use forge_namco_wsg::NamcoWsg;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Layout, Picture, Sheet, Tile, rgb444, steps};
use super::common::roms::fixed;
use super::common::sound::Level;
use super::common::{Board, Bus6809, Frame, Grid, Side6809, create, region};
use crate::m68k::Irqs;
use crate::registry::DriverFactory;
use crate::{ArcadePad, ControlHint};

/// The driver.
pub const DRIVER: DriverFactory = DriverFactory {
    driver_id: "tceptor",
    family_name: "Namco Thunder Ceptor",
    create: create::<ThunderCeptor>,
};

/// The processors' clocks: the 6809's and the 63701's cycles, the 65C02s' and the 68000's.
const CLOCK: u64 = 1_536_000;
const SOUND_CLOCK: u64 = 2_048_000;
const SUB_CLOCK: u64 = 12_288_000;
const FM_CLOCK: u64 = 3_579_545;
/// The processors' turns in a frame.
const TURNS: u64 = 512;
/// The picture's columns start 16 in.
const VIEW: Clip = Clip::new(16, 288, 0, 224);
/// What one step of the CUS30's output is of a 16-bit sample.
const WSG_STEP: i32 = 32;
/// How far a stick leans before it counts, of 32,767.
const STICK_REST: i32 = 1_000;

/// The colours that mean "not drawn" for the characters, the sprites and their cut-outs.
const CHAR_CLEAR: u16 = 7;
const SPRITE_CLEAR: u16 = 0x3FF;
const SPRITE_CUT: u16 = 0x3FE;

/// What the 6809 shares with the others.
struct Shared {
    /// With the 68000.
    link: Box<[u8; 0x2000]>,
    wsg: NamcoWsg,
    /// The CUS30's whole RAM.
    wsg_ram: Box<[u8; 0x400]>,
    /// Between the 63701 and the first 65C02.
    sound: Box<[u8; 0x100]>,
    /// The two 65C02s' page 0.
    zero: Box<[u8; 0x100]>,
}

impl Shared {
    fn wsg_write(&mut self, a: u16, value: u8) {
        self.wsg_ram[usize::from(a & 0x3FF)] = value;
        self.wsg.write_cus30(a & 0x3FF, value);
    }
}

struct Main {
    rom: Box<[u8; 0x8000]>,
    /// `$0000..$4000`: work RAM, the characters at `$1800` and the backgrounds at `$2000`.
    ram: Box<[u8; 0x4000]>,
    scroll: [u8; 8],
    /// The pedal and the stick, and the channel last converted.
    analog: [u8; 8],
    converted: u8,
    irq_open: bool,
    irq: bool,
    shared: Shared,
}

impl forge_m6809::Bus for Main {
    #[inline(always)]
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x8000.. => {
                if addr == 0xFFF8 {
                    self.irq = false;
                }
                self.rom[a & 0x7FFF]
            }
            0..=0x3FFF => self.ram[a],
            0x6000..=0x7FFF => self.shared.link[a & 0x1FFF],
            0x4000..=0x43FF => self.shared.wsg_ram[a & 0x3FF],
            0x4F00..=0x4F07 => self.converted,
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0..=0x3FFF => self.ram[a] = val,
            0x6000..=0x7FFF => self.shared.link[a & 0x1FFF] = val,
            0x4000..=0x43FF => self.shared.wsg_write(addr, val),
            0x4F00..=0x4F07 => self.converted = self.analog[a & 7],
            0x5000..=0x5006 => self.scroll[a & 7] = val,
            0x8000 => self.irq_open = false,
            0x8800 => self.irq_open = true,
            _ => {}
        }
    }

    fn read_is_pure(&self, addr: u16) -> bool {
        matches!(addr, 0..=0x43FF | 0x6000..=0xFFF0)
    }
}

impl Bus6809 for Main {
    #[inline(always)]
    fn irq(&self) -> bool {
        self.irq
    }
}

/// The 68000's own.
struct Sub {
    rom: Vec<u8>,
    ram: Vec<u8>,
    sprites: [u16; 0x100],
    /// The sprites of the frame on show.
    shown: [u16; 0x100],
    road: Vec<u16>,
    irqs: Irqs,
    irq_open: bool,
}

struct SubBus<'a> {
    own: &'a mut Sub,
    link: &'a mut [u8; 0x2000],
}

impl SubBus<'_> {
    /// Writes the bytes of a word that `mask` covers.
    fn put(&mut self, a: u32, val: u16, mask: u16) {
        let set = |w: &mut u16| *w = *w & !mask | val & mask;
        let i = a as usize >> 1;
        match a >> 16 {
            0x20 if a & 0xFFFF < 0x4000 => {
                let at = a as usize & 0x3FFE;
                let w = u16::from_be_bytes([self.own.ram[at], self.own.ram[at + 1]]);
                let w = w & !mask | val & mask;
                self.own.ram[at..at + 2].copy_from_slice(&w.to_be_bytes());
            }
            0x40 if a & 0xFFFF < 0x200 => set(&mut self.own.sprites[i & 0xFF]),
            0x50 | 0x51 => set(&mut self.own.road[i & 0xFFFF]),
            0x60 if a & 0xFFFF < 2 && mask & 0xFF != 0 => self.own.irq_open = val & 0xFF != 0,
            0x70 if a & 0xFFFF < 0x4000 && mask & 0xFF != 0 => self.link[i & 0x1FFF] = val as u8,
            _ => {}
        }
    }
}

impl forge_m68000::Bus for SubBus<'_> {
    fn read_byte(&mut self, a: u32, at: u64) -> u8 {
        let w = self.read_word(a & !1, at);
        if a & 1 == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    #[inline(always)]
    fn read_word(&mut self, a: u32, _at: u64) -> u16 {
        let i = a as usize;
        if i < 0x1_0000 {
            return u16::from_be_bytes([self.own.rom[i & 0xFFFE], self.own.rom[i & 0xFFFE | 1]]);
        }
        match a >> 14 {
            0x80 => u16::from_be_bytes([self.own.ram[i & 0x3FFE], self.own.ram[i & 0x3FFE | 1]]),
            0x1C0 => 0xFF00 | u16::from(self.link[i >> 1 & 0x1FFF]),
            _ => 0,
        }
    }

    fn write_byte(&mut self, a: u32, val: u8, _at: u64) {
        let mask = if a & 1 == 0 { 0xFF00 } else { 0x00FF };
        self.put(a & !1, u16::from(val) * 0x101, mask);
    }

    fn write_word(&mut self, a: u32, val: u16, _at: u64) {
        self.put(a, val, 0xFFFF);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.own.irqs.ipl(at.saturating_sub(4))
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.own.irqs.ipl(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.own.irqs.next(at)
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.own.irqs.clear(level);
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }

    fn read_is_pure(&self, a: u32) -> bool {
        a < 0x1_0000 || matches!(a >> 14, 0x80 | 0x1C0)
    }
}

/// The 63701's own.
struct Mcu {
    cpu: forge_m6800::Cpu,
    rom: Box<[u8; 0x1000]>,
    outside: Box<[u8; 0x4000]>,
    /// `$40..$80` of its own RAM.
    low: [u8; 0x40],
    work: Box<[u8; 0x400]>,
    /// `$C000..$E000`, whose upper three quarters have a battery.
    saved: Box<[u8; 0x2000]>,
    ports: [u8; 4],
    irq_open: bool,
}

struct McuBus<'a> {
    rom: &'a [u8; 0x1000],
    outside: &'a [u8; 0x4000],
    low: &'a mut [u8; 0x40],
    work: &'a mut [u8; 0x400],
    saved: &'a mut [u8; 0x2000],
    ports: [u8; 4],
    irq_open: &'a mut bool,
    acknowledged: bool,
    shared: &'a mut Shared,
}

impl forge_m6800::Bus for McuBus<'_> {
    #[inline(always)]
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0xF000.. => {
                self.acknowledged |= addr == forge_m6800::vector::IRQ;
                self.rom[a & 0xFFF]
            }
            0x8000..=0xBFFF => self.outside[a & 0x3FFF],
            0x40..=0x7F => self.low[a & 0x3F],
            0x1000..=0x13FF => self.shared.wsg_ram[a & 0x3FF],
            0x1400..=0x17FF => self.work[a & 0x3FF],
            0x2000..=0x20FF => self.shared.sound[a & 0xFF],
            0x2100..=0x2101 => self.ports[a & 1],
            0x2200..=0x2201 => self.ports[2 + (a & 1)],
            0xC000..=0xDFFF => self.saved[a & 0x1FFF],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x40..=0x7F => self.low[a & 0x3F] = val,
            0x1000..=0x13FF => self.shared.wsg_write(addr, val),
            0x1400..=0x17FF => self.work[a & 0x3FF] = val,
            0x2000..=0x20FF => self.shared.sound[a & 0xFF] = val,
            0x8000 => *self.irq_open = false,
            0x8800 => *self.irq_open = true,
            0xC000..=0xDFFF => self.saved[a & 0x1FFF] = val,
            _ => {}
        }
    }
}

/// A 65C02 of the sound half: the first has the YM2151, the second the DAC.
struct Voice {
    cpu: forge_6502::Cpu,
    rom: Box<[u8; 0x8000]>,
    ram: Box<[u8; 0x300]>,
    first: bool,
}

struct Chips {
    fm: Ym2151,
    fm_done: u64,
    sides: [Stream; 2],
    dac: Level,
}

impl Chips {
    /// Runs the YM2151 to the 65C02s' cycle `at`.
    fn fm_to(&mut self, at: u64) {
        let due = super::common::convert(at, SOUND_CLOCK * 64, FM_CLOCK);
        while self.fm_done < due {
            self.fm_done += 1;
            let (l, r) = self.fm.step_sample();
            self.sides[0].push([l]);
            self.sides[1].push([r]);
        }
    }
}

struct VoiceBus<'a> {
    rom: &'a [u8; 0x8000],
    ram: &'a mut [u8; 0x300],
    first: bool,
    now: u64,
    chips: &'a mut Chips,
    shared: &'a mut Shared,
}

impl VoiceBus<'_> {
    fn peek(&self, a: u16) -> Option<u8> {
        let i = usize::from(a);
        match a {
            0x8000.. => Some(self.rom[i & 0x7FFF]),
            0..=0xFF => Some(self.shared.zero[i]),
            0x100..=0x3FF => Some(self.ram[i - 0x100]),
            0x3000..=0x30FF if self.first => Some(self.shared.sound[i & 0xFF]),
            _ => None,
        }
    }
}

impl forge_6502::Bus for VoiceBus<'_> {
    #[inline(always)]
    fn read(&mut self, address: u16) -> u8 {
        self.now += 1;
        if let Some(v) = self.peek(address) {
            return v;
        }
        if self.first && address & !1 == 0x2000 {
            self.chips.fm_to(self.now);
            return self.chips.fm.read_status();
        }
        0
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8) {
        self.now += 1;
        let i = usize::from(address);
        match address {
            0..=0xFF => self.shared.zero[i] = value,
            0x100..=0x3FF => self.ram[i - 0x100] = value,
            0x2000..=0x2001 if self.first => {
                self.chips.fm_to(self.now);
                self.chips.fm.write_port(address as u8 & 1, value);
            }
            0x3000..=0x30FF if self.first => self.shared.sound[i & 0xFF] = value,
            0x4000 if !self.first => self.chips.dac.set((i32::from(value) - 128) * 256, self.now),
            _ => {}
        }
    }

    #[inline(always)]
    fn program(&mut self, address: u16) -> Option<[u8; 3]> {
        let i = usize::from(address & 0x7FFF);
        let b = (address >= 0x8000).then(|| self.rom.get(i..i + 3))??;
        Some([b[0], b[1], b[2]])
    }

    #[inline(always)]
    fn read_known(&mut self, _address: u16, value: u8) -> u8 {
        self.now += 1;
        value
    }
}

impl Voice {
    fn new(rom: &[u8], first: bool) -> Self {
        Self {
            cpu: forge_6502::Cpu::new(Variant::Cmos65sc02),
            rom: fixed(rom.get(0x8000..).unwrap_or_default()),
            ram: Box::new([0; 0x300]),
            first,
        }
    }

    fn run(&mut self, chips: &mut Chips, shared: &mut Shared, until: u64) {
        let mut bus = VoiceBus {
            rom: &self.rom,
            ram: &mut self.ram,
            first: self.first,
            now: self.cpu.cycles(),
            chips,
            shared,
        };
        while self.cpu.cycles() < until && !self.cpu.halted() {
            let from = self.cpu.pc;
            self.cpu.step(&mut bus);
            if self.cpu.branched_back(from) {
                let left = until.saturating_sub(self.cpu.cycles());
                bus.now += self.cpu.pass_wait(left, |a| bus.peek(a));
            }
        }
    }
}

/// The colours and which of them are not drawn.
struct Colours {
    /// Each pen's colour number, as its PROMs give it: 1,024 of characters, 1,024 of sprites, then
    /// 512 of the backgrounds from `$A00` and 256 of the road from `$F00`.
    number: Vec<u16>,
    shown: Vec<[u8; 4]>,
    char_clear: Vec<u32>,
    sprite_clear: [u32; 64],
    /// The sprite colours that cut a hole.
    cuts: [bool; 64],
    road_clear: [u64; 4],
}

impl Colours {
    fn new(proms: &[u8]) -> Self {
        let table = &proms[0xC00..];
        let number: Vec<u16> = (0..0x1000u16)
            .map(|i| {
                let from = |at: u16, high| u16::from(table[usize::from(at)]) | high;
                match i {
                    0..=0x3FF => from(i, 0),
                    0x400..=0x7FF => from(i, 0x300),
                    0xA00..=0xBFF => i & 0x1FF,
                    0xF00.. => from(i - 0x700, 0x200),
                    _ => 0,
                }
            })
            .collect();
        let colour = |n: u16| {
            let n = usize::from(n);
            rgb444(proms[n], proms[n + 0x400], proms[n + 0x800])
        };
        let mask = |from: usize, dots: usize, clear: u16| {
            (0..dots).fold(0, |m, d| m | u32::from(number[from + d] == clear) << d)
        };
        let road = number[0xFFF];
        Self {
            shown: number.iter().map(|&n| colour(n)).collect(),
            char_clear: (0..256).map(|c| mask(c * 4, 4, CHAR_CLEAR)).collect(),
            sprite_clear: std::array::from_fn(|c| mask(0x400 + c * 16, 16, SPRITE_CLEAR)),
            cuts: std::array::from_fn(|c| mask(0x400 + c * 16, 16, SPRITE_CUT) != 0),
            road_clear: std::array::from_fn(|i| {
                (0..64).fold(0, |m, b| m | u64::from(number[0xF00 + i * 64 + b] == road) << b)
            }),
            number,
        }
    }
}

/// The board.
pub struct ThunderCeptor {
    cpu: Side6809,
    main: Main,
    sub_cpu: forge_m68000::Cpu,
    sub: Sub,
    mcu: Mcu,
    mcu_irq: bool,
    voices: [Voice; 2],
    chips: Chips,
    wsg_sides: [Stream; 2],
    chars: Sheet,
    backs: Sheet,
    small: Sheet,
    large: Sheet,
    colours: Colours,
    picture: Picture,
    /// The picture before a group of sprites with a hole in it.
    behind: Vec<u16>,
}

/// The background's tiles, of three bits a dot, one of which has its ROM packed two to a byte.
fn backgrounds(rom: &[u8]) -> Sheet {
    let mut gfx = rom.to_vec();
    for i in (0..0x4000).rev() {
        let b = rom[0x8000 + i];
        gfx[0x8000 + i * 2] = b >> 4;
        gfx[0x8001 + i * 2] = b & 15;
    }
    let x = [0, 1, 2, 3, 8, 9, 10, 11];
    Sheet::decode(
        &gfx,
        2048,
        &Layout { planes: &[0x4_0004, 0, 4], x: &x, y: &steps::<8>(0, 16), step: 128 },
    )
}

/// Sprites of `size` dots, of two ROMs' halves `half` bits apart, whose rows are 64 bits.
fn sprite_tiles(rom: &[u8], count: usize, half: u32) -> Sheet {
    let x: [u32; 32] = std::array::from_fn(|i| i as u32 + (i as u32 >> 2) * 4);
    Sheet::decode(
        rom,
        count,
        &Layout { planes: &[0, 4, half, half + 4], x: &x, y: &steps::<32>(0, 64), step: 2048 },
    )
}

impl ThunderCeptor {
    fn draw_backgrounds(&mut self) {
        let m = &self.main;
        let s = &m.scroll;
        let x = [0, 4].map(|i| i32::from(s[i]) << 8 | i32::from(s[i + 1]));
        let y = [2, 6].map(|i| i32::from(s[i]) + 20);
        let centre = 144 - (((x[0] + x[1]) & 0x1FF) - 288) / 2;
        let halves = [
            (Clip { x1: (centre + 1).min(VIEW.x1), ..VIEW }, x[0] + 12),
            (Clip { x0: centre.max(VIEW.x0), ..VIEW }, x[1] + 20),
        ];
        for (n, (clip, x)) in halves.into_iter().enumerate() {
            if clip.x0 >= clip.x1 {
                continue;
            }
            let map = &m.ram[0x2000 + n * 0x1000..][..0x1000];
            self.picture.map(clip, &self.backs, (64, 32), &[x], &[y[n]], |col, row| {
                let i = (row * 64 + col) * 2;
                let w = u16::from_le_bytes([map[i], map[i + 1]]);
                Tile {
                    code: usize::from(w & 0x3FF) | n << 10,
                    pen: 0xA00 + (w >> 10) * 8,
                    ..Tile::default()
                }
            });
        }
    }

    fn draw_sprites(&mut self, priority: u16) {
        let (one, two) = self.sub.shown.split_at(0x80);
        let mut cut = false;
        for (a, b) in one.as_chunks::<2>().0.iter().zip(two.as_chunks::<2>().0) {
            if 7u16.wrapping_sub(a[1] >> 6 & 15) != priority {
                continue;
            }
            let (wide, high) = (u32::from(a[1] >> 10) << 11, u32::from(a[0] >> 10) << 11);
            if wide == 0 || high == 0 {
                continue;
            }
            let colour = usize::from(a[1] & 63);
            if self.colours.cuts[colour] && !cut {
                self.behind.copy_from_slice(&self.picture.pens);
                cut = true;
            }
            let large = b[0] & 0x2000 != 0;
            let t = Tile {
                code: usize::from(a[0] & if large { 0x3FF } else { 0x1FF }),
                pen: 0x400 + colour as u16 * 16,
                clear: self.colours.sprite_clear[colour],
                fx: b[0] & 0x4000 != 0,
                fy: b[0] & 0x8000 != 0,
                mark: 0,
            };
            let sheet = if large { &self.large } else { &self.small };
            let high = if large { high } else { high * 2 };
            let (x, y) = (i32::from(b[1] & 0x3FF) - 64, 434 - i32::from(b[0] & 0x3FF));
            self.picture.zoomed(VIEW, sheet, t, (x, y), (wide + 0x800, high + 0x800));
        }
        if cut {
            let number = &self.colours.number;
            for (p, b) in self.picture.pens.iter_mut().zip(&self.behind) {
                if number[usize::from(*p)] == SPRITE_CUT {
                    *p = *b;
                }
            }
        }
    }

    /// The pedal and the stick as the converter reads them.
    fn read_analog(&mut self, io: &Frame<'_>) {
        let (pad, axes) = (io.input.pads[0], io.input.axes[0]);
        let way = |less: u16, more: u16, axis: i32| {
            let pushed = i32::from(pad.has(more)) - i32::from(pad.has(less));
            let axis = if axis.abs() < STICK_REST { 0 } else { axis };
            let v = if pushed == 0 { axis } else { pushed * 32_767 };
            (0x7F + v * 0x7F / 32_767) as u8
        };
        let pedal = if pad.has(ArcadePad::BTN3) { 255 } else { io.input.triggers[0][1] };
        self.main.analog = [
            0,
            (u32::from(pedal) * 0xD6 / 255) as u8,
            way(ArcadePad::LEFT, ArcadePad::RIGHT, i32::from(axes[0])),
            way(ArcadePad::UP, ArcadePad::DOWN, -i32::from(axes[1])),
            0,
            0,
            0,
            0,
        ];
    }
}

/// Four bits of each of two ports, as the board wires them to one address: the odd ones or the even.
const fn wired(one: u8, two: u8, odd: bool) -> u8 {
    const fn half(v: u8, odd: bool) -> u8 {
        let v = if odd { v >> 1 } else { v };
        (v & 1) << 3 | (v >> 2 & 1) << 2 | (v >> 4 & 1) << 1 | v >> 6 & 1
    }
    half(one, odd) | half(two, odd) << 4
}

impl Board for ThunderCeptor {
    const PORTS: &'static [&'static str] = &["DSW1", "DSW2", "IN0", "IN1"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let x = [64, 65, 66, 67, 0, 1, 2, 3];
        let chars = Layout { planes: &[0, 4], x: &x, y: &steps::<8>(0, 8), step: 128 };
        let whole = sprite_tiles(region(set, "spr16tiles")?, 128, 0x4_0000);
        // Four small sprites are kept as one large one.
        let mut small = Vec::with_capacity(512 * 256);
        for i in 0..512 {
            for row in 0..16 {
                let at = (i >> 1 & 1) * 16 * 32 + row * 32 + (i & 1) * 16;
                small.extend_from_slice(&whole.tile(i >> 2)[at..at + 16]);
            }
        }
        let large = roms::TCEPTOR_SPR32TILES.place(region(set, "spr32tiles")?);
        let whole = sprite_tiles(&large, 1024, 0x20_0000);
        let mut large = Vec::with_capacity(1024 * 1024);
        for i in 0..1024 {
            let code = (i & 0x7F | (i & 0x180) << 1 | 0x80) & !((i & 0x200) >> 2);
            large.extend_from_slice(whole.tile(code));
        }
        let rom = |name: &str, at: usize| {
            region(set, name).map(|r| r.get(at..).unwrap_or_default().to_vec())
        };
        let mut main = Main {
            rom: fixed(&rom("maincpu", 0x8000)?),
            ram: Box::new([0; 0x4000]),
            scroll: [0; 8],
            analog: [0, 0, 0x7F, 0x7F, 0, 0, 0, 0],
            converted: 0,
            irq_open: false,
            irq: false,
            shared: Shared {
                link: Box::new([0; 0x2000]),
                wsg: NamcoWsg::new_cus30(),
                wsg_ram: Box::new([0; 0x400]),
                sound: Box::new([0; 0x100]),
                zero: Box::new([0; 0x100]),
            },
        };
        let mut cpu = Side6809::default();
        cpu.restart(&mut main);
        let fm = || Stream::new(FM_CLOCK / 64, DEFAULT_SAMPLE_RATE);
        let wsg = || Stream::new(24_000, DEFAULT_SAMPLE_RATE);
        let mut board = Self {
            cpu,
            main,
            sub_cpu: forge_m68000::Cpu::new(),
            sub: Sub {
                rom: rom("sub", 0)?,
                ram: vec![0; 0x4000],
                sprites: [0; 0x100],
                shown: [0; 0x100],
                road: vec![0; road::WORDS],
                irqs: Irqs::default(),
                irq_open: false,
            },
            mcu: Mcu {
                cpu: forge_m6800::Cpu::new(forge_m6800::Variant::Hd63701),
                rom: fixed(region(set, "mcu")?),
                outside: fixed(region(set, "mcusub")?),
                low: [0; 0x40],
                work: Box::new([0; 0x400]),
                saved: Box::new([0xFF; 0x2000]),
                ports: [0xFF; 4],
                irq_open: false,
            },
            mcu_irq: false,
            voices: [
                Voice::new(region(set, "audiocpu1")?, true),
                Voice::new(region(set, "audiocpu2")?, false),
            ],
            chips: Chips {
                fm: Ym2151::new(),
                fm_done: 0,
                sides: [fm(), fm()],
                dac: Level::new(SOUND_CLOCK, 32),
            },
            wsg_sides: [wsg(), wsg()],
            chars: Sheet::decode(region(set, "txtiles")?, 512, &chars),
            backs: backgrounds(region(set, "bgtiles")?),
            small: Sheet::from_dots(small, 16, 16),
            large: Sheet::from_dots(large, 32, 32),
            colours: Colours::new(region(set, "proms")?),
            picture: Picture::new(304, 224),
            behind: vec![0; 304 * 224],
        };
        board.mcu.saved[..0x800].fill(0);
        board.start();
        Ok(board)
    }

    fn grid(&self) -> Grid {
        Grid { num: 60_606_060, den: 1_000_000 }
    }

    fn summary(&self) -> &'static str {
        "Namco Thunder Ceptor (MC6809E, M68000, HD63701, 2x 65C02, YM2151, CUS30, DAC, C45 road)"
    }

    fn reset(&mut self) {
        self.cpu.restart(&mut self.main);
        (self.main.irq_open, self.main.irq) = (false, false);
        (self.mcu.irq_open, self.mcu_irq, self.sub.irq_open) = (false, false, false);
        self.sub.irqs = Irqs::default();
        self.chips.fm.reset();
        for v in &mut self.voices {
            v.cpu.reset();
        }
        self.start();
    }

    fn frame(&mut self, io: &Frame<'_>) {
        self.read_analog(io);
        let p: [u8; 4] = std::array::from_fn(|i| io.ports[i] as u8);
        self.mcu.ports = [
            wired(p[0], p[1], true),
            wired(p[0], p[1], false),
            wired(p[2], p[3], true),
            wired(p[2], p[3], false),
        ];
        let grid = self.grid();
        if io.vblank() {
            self.sub.shown = self.sub.sprites;
            // A gate that a program shut lets the next blank but one through.
            self.main.irq |= std::mem::replace(&mut self.main.irq_open, true);
            self.mcu_irq |= std::mem::replace(&mut self.mcu.irq_open, true);
            if self.sub.irq_open {
                let at = grid.at(SUB_CLOCK, io.index, 0, 1);
                self.sub.irqs.raise_on(&mut self.sub_cpu, 1, at);
            }
        }
        for turn in 0..TURNS {
            let until = |clock| grid.at(clock, io.index, turn + 1, TURNS);
            self.cpu.run_at("maincpu", &mut self.main, until(CLOCK), io.percent);
            let shared = &mut self.main.shared;
            let mut bus = SubBus { own: &mut self.sub, link: &mut shared.link };
            let end = until(SUB_CLOCK);
            crate::trace::run_m68k_as("sub", &mut self.sub_cpu, &mut bus, end, |_| true);
            self.mcu.run(&mut self.mcu_irq, shared, until(CLOCK));
            for v in &mut self.voices {
                v.run(&mut self.chips, shared, until(SOUND_CLOCK));
            }
            let due = until(CLOCK) / 64 - grid.at(CLOCK, io.index, turn, TURNS) / 64;
            for _ in 0..due {
                let (l, r) = shared.wsg.tick_stereo();
                for (side, s) in self.wsg_sides.iter_mut().zip([l, r]) {
                    side.push([(s * WSG_STEP).clamp(-32_768, 32_767) as i16]);
                }
            }
        }
        let end = grid.at(SOUND_CLOCK, io.index + 1, 0, 1);
        self.chips.fm_to(end);
        self.chips.dac.run_to(end);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        self.picture.fill(0);
        self.draw_backgrounds();
        for group in 0..8 {
            for half in 0..2 {
                for y in 0..224 {
                    if road::priority(&self.sub.road, y) == group * 2 + half {
                        let (ram, clear) = (&self.sub.road, &self.colours.road_clear);
                        road::draw_line(ram, &mut self.picture, VIEW, y, 0xF00, clear);
                    }
                }
            }
            self.draw_sprites(u16::from(group));
        }
        let ram = &self.main.ram;
        let clear = &self.colours.char_clear;
        // The first and the last column are kept apart from the 32 between them.
        self.picture.map(VIEW, &self.chars, (38, 28), &[0], &[0], |col, row| {
            let i = match col {
                2 => 994 + row,
                35 => 2 + row,
                _ => 64 + (col + 29) % 32 + row * 32,
            };
            let colour = ram[0x1C00 + i];
            Tile {
                code: usize::from(ram[0x1800 + i]),
                pen: u16::from(colour) * 4,
                clear: clear[usize::from(colour)],
                ..Tile::default()
            }
        });
        self.picture.show(VIEW, &self.colours.shown, false, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        let (fm, wsg) = (&mut self.chips.sides, &mut self.wsg_sides);
        mixer.mix_stereo_streams(fm, 4 * 65_536);
        mixer.mix_stereo_streams(wsg, 26_214);
        self.chips.dac.mix(mixer, 0.4);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.main.ram[..]
    }

    fn saved(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.mcu.saved[0x800..])
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TCEP", 1, |io, _| {
            self.cpu.state(io);
            let m = &mut self.main;
            m.ram.state(io);
            m.scroll.state(io);
            m.converted.state(io);
            m.irq_open.state(io);
            m.irq.state(io);
            let s = &mut m.shared;
            s.link.state(io);
            s.wsg.state(io);
            s.wsg_ram.state(io);
            s.sound.state(io);
            s.zero.state(io);
            self.sub_cpu.state(io);
            let s = &mut self.sub;
            s.ram.state(io);
            for w in s.sprites.iter_mut().chain(&mut s.shown) {
                w.state(io);
            }
            s.road.state(io);
            s.irqs.held.state(io);
            s.irqs.at.state(io);
            s.irq_open.state(io);
            let m = &mut self.mcu;
            m.cpu.state(io);
            m.low.state(io);
            m.work.state(io);
            m.saved.state(io);
            m.irq_open.state(io);
            self.mcu_irq.state(io);
            for v in &mut self.voices {
                v.cpu.state(io);
                v.ram.state(io);
            }
            self.chips.fm.state(io);
            self.chips.fm_done.state(io);
            self.chips.dac.state(io);
            for s in self.chips.sides.iter_mut().chain(&mut self.wsg_sides) {
                s.state(io);
            }
        });
        if io.loading() {
            self.sub.ram.resize(0x4000, 0);
            self.sub.road.resize(road::WORDS, 0);
        }
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![("Left stick, D-pad", "fly"), ("R2 or X", "speed"), ("A", "shot"), ("B", "bomb")]
    }
}

impl ThunderCeptor {
    /// Starts the 68000 and the 63701 from their vectors.
    fn start(&mut self) {
        let shared = &mut self.main.shared;
        let mut bus = SubBus { own: &mut self.sub, link: &mut shared.link };
        crate::m68k::reset(&mut self.sub_cpu, &mut bus);
        let cycles = self.mcu.cpu.cycles;
        let (cpu, mut bus) = self.mcu.split(shared);
        cpu.reset(&mut bus);
        cpu.cycles = cycles;
    }
}

impl Mcu {
    fn split<'a>(&'a mut self, shared: &'a mut Shared) -> (&'a mut forge_m6800::Cpu, McuBus<'a>) {
        let bus = McuBus {
            rom: &self.rom,
            outside: &self.outside,
            low: &mut self.low,
            work: &mut self.work,
            saved: &mut self.saved,
            ports: self.ports,
            irq_open: &mut self.irq_open,
            acknowledged: false,
            shared,
        };
        (&mut self.cpu, bus)
    }

    fn run(&mut self, irq: &mut bool, shared: &mut Shared, until: u64) {
        let (cpu, mut bus) = self.split(shared);
        while cpu.cycles < until {
            cpu.set_irq(*irq);
            cpu.step(&mut bus);
            if std::mem::take(&mut bus.acknowledged) {
                *irq = false;
            }
        }
    }
}
