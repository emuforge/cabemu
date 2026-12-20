//! Taito's boards with a 68EC020 of 1992 to 1994: Super Chase, Chase Bombers, Ground Effects and Under
//! Fire. From MAME 0.289's `taito/undrfire.cpp`, `undrfire_v.cpp`, `superchs.cpp`, `superchs_v.cpp` and
//! `groundfx.cpp` (BSD-3-Clause, Bryan McPhail and David Graves).
//!
//! A TC0480SCP draws the road and the scenery, a TC0620SCC (a TC0100SCN of 6 bits a pixel) lies under
//! it, and zoomed sprites are put together by a map in ROM. Two games have a 68000 that works out the
//! road in RAM that it shares with the 68020. The sound is Taito's Ensoniq board.

use cab_board::ControlHint;
use cab_board::drive::{self, Drive, LowHigh, Shifter};
use cab_board::gun::AIM_ONE;
use cab_m68020::m68020_arcade::shared::run_m68020_traced;
use cab_m68020::m68020_arcade::taito_en::{TAITO_EN_CLOCK_HZ, TaitoEn};
use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use cab_taito::taito::chips::{
    Tc0100Scn, Tc0480Scp, decode_8x8_4bpp_packed_msb, decode_16x16_4bpp_packed_lsb,
};
use forge_eeprom::microwire16::Eeprom93c46;
use forge_state::{StateIo, Stateful};

use super::chunks::{Canvas, Place, planes};
use super::machine::{Board, Frame, Machine};
use super::roms::{name_in, take};
pub use super::taito020_roms::ROM_SETS as SETS;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput};

/// The board's name.
pub const DRIVER_ID: &str = "taito_68020";
/// The 68EC020's and the 68000's clock.
const MAIN: u64 = 20_000_000;
const SUB: u64 = 16_000_000;
/// Turns of the processors in a picture.
const TURNS: u64 = 32;
const RATE: (u64, u64) = (60, 1);
/// Cycles from the start of a conversion to its end: 64 of the converter's, whose clock of 500 kHz is
/// MAME's guess.
const CONVERSION: u64 = MAIN * 64 / 500_000;

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Taito 68020", create };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Game {
    SuperChase,
    ChaseBombers,
    GroundEffects,
    UnderFire,
}

impl Game {
    /// Whether a 68000 works out the road.
    const fn has_sub(self) -> bool {
        matches!(self, Self::SuperChase | Self::ChaseBombers)
    }
}

/// What the 68020 reaches.
struct Main {
    game: Game,
    rom: Vec<u8>,
    ram: Vec<u8>,
    sprites: Vec<u8>,
    palette: Vec<u8>,
    /// Words of no known use, in Under Fire's place for the mixer.
    blend: Vec<u8>,
    shared: Vec<u8>,
    scp: Tc0480Scp,
    scc: Tc0100Scn,
    /// The TC0360PRI's priorities.
    mixer: [u8; 16],
    sound: TaitoEn,
    eeprom: Eeprom93c46,
    /// Bytes of the I/O chip's eight ports.
    ports: [u8; 8],
    /// The converter's inputs, the one it took and the cycle at which it is done.
    analog: [u8; 8],
    channel: u8,
    done: u64,
    read: bool,
    guns: [[u16; 2]; 2],
    /// The blank's interrupt, and the bit that turns over at every one.
    blank: bool,
    odd: bool,
    /// The 68000 is out of its reset.
    sub_runs: bool,
}

/// Where a byte lies, by Chase Bombers' map.
fn place(game: Game, address: u32) -> u32 {
    let a = address & 0xFF_FFFF;
    if game != Game::SuperChase || a < 0x10_0000 {
        return a;
    }
    let low = a & 0x3_FFFF;
    match a >> 18 {
        0x04 => 0x20_0000 | low,
        0x05 => 0x30_0000 | low,
        0x06 if low < 0x3_0000 => 0x80_0000 | low,
        0x06 => 0x83_0000 | low & 0xFFFF,
        0x08 => 0xE0_0000 | low,
        0x09 => 0x40_0000 | low,
        0x0A => 0xA0_0000 | low,
        0x0B => 0x70_0000 | low,
        0x0C => 0x50_0000 | low,
        0x0D => 0x60_0000 | low,
        _ => 0xFF_0000,
    }
}

impl Main {
    fn port(&self, n: usize) -> u8 {
        if n == 3 {
            u8::from(self.eeprom.output()) << 7 | u8::from(self.odd)
        } else {
            self.ports[n]
        }
    }

    fn byte(&mut self, address: u32, at: u64) -> u8 {
        let a = place(self.game, address);
        let i = a as usize;
        let of = |w: u16| w.to_be_bytes()[i & 1];
        match a >> 16 {
            0x00..=0x1F => self.rom.get(i).copied().unwrap_or(0),
            0x20 | 0x21 => self.ram[i & 0x1_FFFF],
            0x30 => self.sprites[i & 0x3FFF],
            0x50 => self.port(i & 7),
            0x60 => {
                if at >= self.done {
                    self.read = true;
                }
                self.analog[usize::from(self.channel)]
            }
            0x70 => self.sound.dpram_left_r(i & 0x7FF),
            0x80 => of(self.scp.ram_r(i >> 1 & 0x7FFF)),
            0x83 => of(self.scp.ctrl_r(i >> 1 & 0x1F)),
            0x90 => of(self.scc.ram_r(i >> 1 & 0x7FFF)),
            0x92 => of(self.scc.ctrl_r(i >> 1 & 7)),
            0xA0 => self.palette[i & 0xFFFF],
            0xB0 if self.game == Game::ChaseBombers => self.mixer[i & 15],
            0xB0 => self.blend[i & 0x3FF],
            0xE0 if self.game.has_sub() => self.shared[i & 0xFFFF],
            0xF0 if self.game == Game::UnderFire => {
                // Each gun's two coordinates, the low byte of each first.
                let [x, y] = self.guns[i >> 2 & 1];
                [x as u8, (x >> 8) as u8, y as u8, (y >> 8) as u8][i & 3]
            }
            _ => 0,
        }
    }

    fn set_byte(&mut self, address: u32, value: u8, at: u64) {
        let a = place(self.game, address);
        let i = a as usize;
        let (word, mask) =
            if i & 1 == 0 { (u16::from(value) << 8, 0xFF00) } else { (u16::from(value), 0x00FF) };
        match a >> 16 {
            0x20 | 0x21 => self.ram[i & 0x1_FFFF] = value,
            0x30 => self.sprites[i & 0x3FFF] = value,
            0x40 => match (self.game, i & 3) {
                // Bit 9 of Super Chase's word and bit 12 of Chase Bombers'.
                (Game::SuperChase, 2) => self.sub_runs = value & 0x02 != 0,
                (Game::ChaseBombers, 2) => self.sub_runs = value & 0x10 != 0,
                _ => {}
            },
            0x50 if i & 7 == 3 => {
                self.eeprom.wire(value & 0x10 != 0, value & 0x20 != 0, value & 0x40 != 0);
            }
            0x60 => {
                self.channel = (i & 7) as u8;
                (self.done, self.read) = (at + CONVERSION, false);
            }
            0x70 => self.sound.dpram_left_w(i & 0x7FF, value),
            0x80 => self.scp.ram_w(i >> 1 & 0x7FFF, word, mask),
            0x83 => self.scp.ctrl_w(i >> 1 & 0x1F, word, mask),
            0x90 => self.scc.ram_w(i >> 1 & 0x7FFF, word, mask),
            0x92 => self.scc.ctrl_w(i >> 1 & 7, word, mask),
            0xA0 => self.palette[i & 0xFFFF] = value,
            0xB0 if self.game == Game::ChaseBombers => self.mixer[i & 15] = value,
            0xB0 => self.blend[i & 0x3FF] = value,
            0xE0 if self.game.has_sub() => self.shared[i & 0xFFFF] = value,
            _ => {}
        }
    }

    /// A run of plain memory for reading, when `address` is in one.
    #[inline]
    fn memory(&self, address: u32) -> Option<(&[u8], usize)> {
        let a = address & 0xFF_FFFF;
        let ram = if self.game == Game::SuperChase { 0x10_0000 } else { 0x20_0000 };
        if a < ram {
            Some((&self.rom, a as usize))
        } else if a < ram + 0x2_0000 {
            Some((&self.ram, (a - ram) as usize))
        } else {
            None
        }
    }
}

impl forge_m68020::Bus for Main {
    #[inline]
    fn read_u8(&mut self, addr: u32, at: u64) -> u8 {
        match self.memory(addr) {
            Some((m, i)) => m.get(i).copied().unwrap_or(0),
            None => self.byte(addr, at),
        }
    }

    #[inline]
    fn read_u16(&mut self, addr: u32, at: u64) -> u16 {
        if let Some((m, i)) = self.memory(addr)
            && let Some(b) = m.get(i..i + 2)
        {
            return u16::from_be_bytes([b[0], b[1]]);
        }
        u16::from_be_bytes([0, 1].map(|n| self.byte(addr.wrapping_add(n), at)))
    }

    #[inline]
    fn read_u32(&mut self, addr: u32, at: u64) -> u32 {
        if let Some((m, i)) = self.memory(addr)
            && let Some(b) = m.get(i..i + 4)
        {
            return u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
        }
        u32::from_be_bytes([0, 1, 2, 3].map(|n| self.byte(addr.wrapping_add(n), at)))
    }

    #[inline]
    fn write_u8(&mut self, addr: u32, val: u8, at: u64) {
        self.set_byte(addr, val, at);
    }

    fn write_u16(&mut self, addr: u32, val: u16, at: u64) {
        for (n, b) in (0..).zip(val.to_be_bytes()) {
            self.set_byte(addr.wrapping_add(n), b, at);
        }
    }

    fn write_u32(&mut self, addr: u32, val: u32, at: u64) {
        let ram = if self.game == Game::SuperChase { 0x10_0000 } else { 0x20_0000 };
        let i = (addr & 0xFF_FFFF).wrapping_sub(ram) as usize;
        if let Some(b) = self.ram.get_mut(i..i.wrapping_add(4)) {
            b.copy_from_slice(&val.to_be_bytes());
            return;
        }
        for (n, b) in (0..).zip(val.to_be_bytes()) {
            self.set_byte(addr.wrapping_add(n), b, at);
        }
    }

    fn ipl(&mut self, at: u64) -> u8 {
        let (blank, converter) = if self.game == Game::SuperChase { (2, 3) } else { (4, 5) };
        if !self.read && at >= self.done {
            converter
        } else if self.blank {
            blank
        } else {
            0
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.blank {
            at
        } else if self.read {
            u64::MAX
        } else {
            self.done.max(at)
        }
    }

    fn acknowledge_irq(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == if self.game == Game::SuperChase { 2 } else { 4 } {
            self.blank = false;
        }
        None
    }

    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        place(self.game, addr) >> 16 == 0x60
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        self.memory(addr).is_some()
    }

    fn write_is_plain(&self, addr: u32) -> bool {
        place(self.game, addr) >> 17 == 0x10
    }
}

/// What the 68000 reaches.
struct Road<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8],
    shared: &'a mut [u8],
    irq: &'a mut bool,
}

impl Road<'_> {
    fn memory(&self, address: u32) -> Option<(&[u8], usize)> {
        let i = address as usize & 0xFFFF;
        match address >> 16 & 0xFF {
            0x00..=0x03 => Some((self.rom, address as usize & 0x3_FFFF)),
            // The two games have it at different places.
            0x20 | 0x40 => Some((self.ram, i)),
            0x80 => Some((self.shared, i)),
            _ => None,
        }
    }

    fn writable(&mut self, address: u32) -> Option<&mut [u8]> {
        let i = address as usize & 0xFFFF;
        match address >> 16 & 0xFF {
            0x20 | 0x40 => Some(&mut self.ram[i..]),
            0x80 => Some(&mut self.shared[i..]),
            _ => None,
        }
    }
}

impl forge_m68000::Bus for Road<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.memory(addr).map_or(0xFF, |(m, i)| m[i])
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.memory(addr).map_or(0xFFFF, |(m, i)| u16::from_be_bytes([m[i & !1], m[i | 1]]))
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if let Some(m) = self.writable(addr) {
            m[0] = val;
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        if let Some(m) = self.writable(addr & !1) {
            m[..2].copy_from_slice(&val.to_be_bytes());
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if *self.irq { 4 } else { 0 }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        *self.irq = false;
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }

    /// The 68020 writes the shared RAM only in its own turns.
    fn read_is_pure(&self, addr: u32) -> bool {
        self.memory(addr).is_some()
    }
}

struct Taito020 {
    cpu: forge_m68020::Cpu,
    main: Main,
    sub: forge_m68000::Cpu,
    sub_rom: Vec<u8>,
    sub_ram: Vec<u8>,
    sub_irq: bool,
    /// The 68000 was held in reset at its last turn.
    held: bool,
    sprite_rom: Vec<u8>,
    map: Vec<u8>,
    map_high: Vec<u8>,
    canvas: Canvas,
    gear: LowHigh,
    /// Cycles of the sound board's 68000, and samples of its chip, that are still due.
    due: [u64; 2],
    samples: Vec<i16>,
}

/// The TC0620SCC's characters: four bits a pixel from one ROM and two more from another.
fn deep_characters(low: &[u8], high: &[u8]) -> Vec<u8> {
    let mut out = decode_8x8_4bpp_packed_msb(low);
    for (i, p) in out.iter_mut().enumerate() {
        let two = high.get(i / 4).map_or(0, |b| b >> (6 - i % 4 * 2) & 3);
        *p |= two << 4;
    }
    out
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let game = match name_in(set, SETS) {
        "superchs" => Game::SuperChase,
        "cbombers" => Game::ChaseBombers,
        "groundfx" => Game::GroundEffects,
        _ => Game::UnderFire,
    };
    let mut scp = Tc0480Scp::new(decode_16x16_4bpp_packed_lsb(&take(set, "tc0480scp")?));
    scp.text_xoffs = -1;
    (scp.x_offset, scp.y_offset) = if game == Game::SuperChase { (0x20, 8) } else { (0x24, 0) };
    if game == Game::ChaseBombers {
        scp.col_base = 4096 / 16;
    }
    let characters = if game == Game::SuperChase {
        vec![0; 64]
    } else {
        deep_characters(&take(set, "tc0620scc")?, &take(set, "tc0620scc:hi_gfx")?)
    };
    let mut scc = Tc0100Scn::new(characters);
    (scc.x_offset, scc.y_offset, scc.color_shift) = (50, 8, 6);
    let mut eeprom = Eeprom93c46::new();
    eeprom.load(&take(set, "eeprom")?);
    let optional = |name: &str| set.region(name).map(<[u8]>::to_vec).unwrap_or_default();
    let sound = TaitoEn::new(take(set, "taito_en:audiocpu")?, take(set, "taito_en:ensoniq")?);
    let height = set.desc.screen.height as usize;
    let mut b = Taito020 {
        cpu: forge_m68020::Cpu::new(forge_m68020::Model::Mc68ec020),
        main: Main {
            game,
            rom: take(set, "maincpu")?,
            ram: vec![0; 0x2_0000],
            sprites: vec![0; 0x4000],
            palette: vec![0; 0x1_0000],
            blend: vec![0; 0x400],
            shared: vec![0; 0x1_0000],
            scp,
            scc,
            mixer: [0; 16],
            sound,
            eeprom,
            ports: [0xFF; 8],
            analog: [0; 8],
            channel: 0,
            done: 0,
            read: true,
            guns: [[0; 2]; 2],
            blank: false,
            odd: false,
            sub_runs: true,
        },
        sub: forge_m68000::Cpu::new(),
        sub_rom: optional("sub"),
        sub_ram: vec![0; 0x1_0000],
        sub_irq: false,
        held: false,
        sprite_rom: take(set, "sprites")?,
        map: take(set, "spritemap")?,
        map_high: optional("spritemaphi"),
        canvas: Canvas::new(320, height, 256 - height as i32),
        gear: LowHigh::default(),
        due: [0; 2],
        samples: Vec::with_capacity(2048),
    };
    b.reset();
    Ok(Box::new(Machine::new(set.desc, b, config, RATE, *b"T020")))
}

impl Taito020 {
    fn inputs(&mut self, input: &FrameInput) {
        let held = |p: usize, bits: &[(u8, u16)]| {
            bits.iter().filter(|b| input.pads[p].has(b.1)).fold(0u8, |v, b| v | b.0)
        };
        let test = u8::from(input.service_active || input.pads[0].has(ArcadePad::TEST));
        let d = Drive::read(input, 0);
        self.gear.step(d);
        let high = u8::from(self.gear.high());
        let on = u8::from;
        let coins = held(0, &[(4, ArcadePad::COIN), (2, ArcadePad::SERVICE)])
            | held(1, &[(8, ArcadePad::COIN)])
            | test;
        let starts = held(0, &[(0x10, ArcadePad::START)]) | held(1, &[(0x20, ArcadePad::START)]);
        let m = &mut self.main;
        m.ports = [0xFF; 8];
        // The wheel's converter counts down to the right.
        let wheel = d.steer_in(0xFF, 0x00);
        match m.game {
            Game::SuperChase => {
                // Bit 3 stops the picture when it is high.
                m.ports[1] = !(8
                    | test << 4
                    | held(0, &[(0x80, ArcadePad::COIN), (0x20, ArcadePad::SERVICE)])
                    | held(1, &[(0x40, ArcadePad::COIN)]));
                m.ports[2] = !(on(d.extra[0]) << 4
                    | high << 5
                    | on(d.brake_on()) << 6
                    | held(0, &[(0x80, ArcadePad::START)]));
                m.analog[0] = wheel;
                m.analog[1] = d.gas_in(0xFF, 0x00);
                // The board's volume knob, at three quarters.
                m.analog[2] = !191;
            }
            Game::ChaseBombers => {
                m.ports[0] =
                    !(high | on(d.extra[0]) << 1 | on(d.gas_on()) << 2 | on(d.brake_on()) << 3);
                m.ports[1] = !8;
                m.ports[2] = !starts;
                m.ports[7] = !coins;
                m.analog[0] = wheel;
            }
            Game::GroundEffects => {
                m.ports[2] = !(high | on(d.brake_on()) << 1 | (high ^ 1) << 4);
                m.ports[7] = !coins;
                m.analog[2] = wheel;
                // The pedal rests at the top, whatever MAME says: the car goes at 0.
                m.analog[3] = d.gas_in(0xFF, 0);
            }
            Game::UnderFire => {
                let trigger = |p: usize| {
                    let g = &input.guns[p];
                    on(g.trigger(false)) | on(g.second) << 1
                };
                m.ports[1] = !(8 | trigger(0) << 4 | trigger(1) << 6);
                m.ports[2] = !starts;
                m.ports[7] = !coins;
                for (p, gun) in m.guns.iter_mut().enumerate() {
                    let g = &input.guns[p];
                    let across = |v: i32| ((v.clamp(0, AIM_ONE - 1) as u32 * 0x100) >> 16) as u16;
                    // The game reloads when the gun points past its calibrated edges.
                    *gun = if g.shoots_off_screen(false) {
                        [255 << 6, 0]
                    } else {
                        [(255 - across(g.x)) << 6, across(g.y) << 6]
                    };
                }
            }
        }
    }

    /// Runs the 68000 to cycle `end`, or holds it in reset.
    fn follow(&mut self, end: u64) {
        if !self.main.game.has_sub() {
            return;
        }
        let mut bus = Road {
            rom: &self.sub_rom,
            ram: &mut self.sub_ram,
            shared: &mut self.main.shared,
            irq: &mut self.sub_irq,
        };
        if !self.main.sub_runs {
            self.held = true;
            self.sub.set_cycles(end);
            return;
        }
        if std::mem::take(&mut self.held) {
            let now = self.sub.cycles();
            self.sub.reset(&mut bus);
            self.sub.set_cycles(now);
        }
        self.sub.invalidate_irq_cache();
        crate::trace::run_m68k_as("sub", &mut self.sub, &mut bus, end, |_| true);
    }

    /// The sprites, the first in the list in front; `behind` gives the priorities that hide each of the
    /// four kinds.
    fn sprites(&mut self, behind: [u32; 4], left: i32, down: i32, mirror: bool) {
        let game = self.main.game;
        let list = self.main.sprites.clone();
        for entry in list.as_chunks::<16>().0 {
            let long = |n: usize| u32::from_be_bytes([0, 1, 2, 3].map(|i| entry[n * 4 + i]));
            let (a, b, c) = (long(0), long(2), long(3));
            let tile = a & if game == Game::ChaseBombers { 0xFFFF } else { 0x7FFF };
            if tile == 0 {
                continue;
            }
            let kind = (b >> 18 & 3) as usize;
            let color = (b >> 10 & 0xFF) as u16;
            let color = match game {
                Game::SuperChase => 4096 + (color << 4),
                Game::ChaseBombers => (color | (kind as u16) << 6) >> 1 << 5,
                Game::GroundEffects => 4096 + (color >> 1 << 5),
                Game::UnderFire => (color | 0x100 | (kind as u16) << 6) >> 1 << 5,
            };
            let flip_x = a >> 23 & 1 != 0;
            let turned = matches!(game, Game::SuperChase | Game::ChaseBombers);
            let flip_y = (c >> 17 & 1 != 0) != turned;
            let y = (c & 0x3FF) as i32;
            let y = if turned { y } else { -y & 0x3FF };
            let signed = |v: i32| if v > 0x340 { v - 0x400 } else { v };
            let (x, y) = (signed((b & 0x3FF) as i32) - left, signed(y + down));
            let (wide, tall) = ((a >> 16 & 0x7F) as i32 + 1, (c >> 10 & 0x7F) as i32 + 1);
            let side = if c >> 18 & 1 != 0 { 4 } else { 2 };
            // The last tile of a sprite is in front.
            for n in (0..side * side).rev() {
                let (j, k) = (n / side, n % side);
                let px = if flip_x { side - 1 - k } else { k };
                let py = if flip_y { side - 1 - j } else { j };
                let at = tile as usize * 4 + (px + py * side) as usize;
                let word = |m: &[u8]| {
                    m.get(at * 2..at * 2 + 2).map_or(0xFFFF, |b| u16::from_le_bytes([b[0], b[1]]))
                };
                let mut code = usize::from(word(&self.map));
                if game == Game::ChaseBombers {
                    code |= usize::from(self.map_high.get(at).copied().unwrap_or(0)) << 16;
                } else if code == 0xFFFF {
                    continue;
                }
                let (x0, x1) = (k * wide / side, (k + 1) * wide / side);
                let (y0, y1) = (j * tall / side, (j + 1) * tall / side);
                let place = Place {
                    x: x + x0,
                    y: y + y0,
                    width: x1 - x0,
                    height: y1 - y0,
                    color,
                    flip: (!flip_x, flip_y),
                    behind: behind[kind],
                };
                // Ground Effects' mirror shows one kind of sprite, and only inside it.
                if mirror && kind == 1 && place.y < 100 {
                    if place.y + place.height <= 29 || place.y > 68 {
                        continue;
                    }
                    self.tile_in_mirror(place, code);
                    continue;
                }
                let rom = &self.sprite_rom;
                self.canvas.tile(place, 16, |row| sprite_row(game, rom, code, row));
            }
        }
    }

    /// A tile that shows only in Ground Effects' mirror, columns 69 to 250 and lines 29 to 68.
    fn tile_in_mirror(&mut self, place: Place, code: usize) {
        let (game, rom) = (self.main.game, &self.sprite_rom);
        let mut part = Canvas::new(182, 40, 29);
        for (y, line) in part.priority.chunks_mut(182).enumerate() {
            let from = (29 + y - self.canvas.top as usize) * 320 + 69;
            line.copy_from_slice(&self.canvas.priority[from..from + 182]);
        }
        part.tile(Place { x: place.x - 69, ..place }, 16, |row| sprite_row(game, rom, code, row));
        for y in 0..40 {
            let from = (29 + y - self.canvas.top as usize) * 320 + 69;
            for x in 0..182 {
                let pen = part.pens[y * 182 + x];
                if pen != 0 {
                    self.canvas.pens[from + x] = pen;
                }
            }
            self.canvas.priority[from..from + 182]
                .copy_from_slice(&part.priority[y * 182..(y + 1) * 182]);
        }
    }

    fn scp(&mut self, layer: usize, opaque: bool, priority: u8, keep: u8) {
        let c = &mut self.canvas;
        self.main.scp.draw_layer(
            &mut c.pens,
            &mut c.priority,
            c.width,
            c.height,
            0,
            c.top,
            layer,
            opaque,
            priority,
            keep,
        );
    }

    fn scc(&mut self, layer: usize, opaque: bool, priority: u8, keep: u8) {
        let c = &mut self.canvas;
        self.main.scc.draw_layer(
            &mut c.pens,
            &mut c.priority,
            c.width,
            c.height,
            0,
            c.top,
            layer,
            opaque,
            priority,
            keep,
        );
    }

    fn picture(&mut self) {
        self.canvas.clear();
        let order = self.main.scp.layer_order();
        let bottom = self.main.scc.bottom_layer();
        match self.main.game {
            Game::SuperChase => {
                self.scp(order[0], true, 0, 0xFF);
                for (n, bit) in [(1, 1), (2, 2), (3, 4)] {
                    self.scp(order[n], false, bit, 0xFF);
                }
                self.scp(4, false, 8, 0xFF);
                self.sprites([0xFFFC, 0xFFF0, 0xFF00, 0], 48, -116, false);
            }
            Game::UnderFire => {
                self.scc(bottom, true, 0, 0xFF);
                self.scc(bottom ^ 1, false, 0, 0xFF);
                for (n, bit) in [1, 2, 4, 8].into_iter().enumerate() {
                    self.scp(order[n], false, bit, 0xFF);
                }
                // On roads the sprites stand a layer higher.
                let behind = if self.main.scp.pri_reg & 3 == 3 {
                    [0xFFF0, 0xFF00, 0, 0]
                } else {
                    [0xFFFC, 0xFFF0, 0xFF00, 0]
                };
                self.sprites(behind, 44, -574, false);
                self.scc(2, false, 0, 0xFF);
                self.scp(4, false, 0, 0xFF);
            }
            Game::ChaseBombers => {
                let m = self.main.mixer;
                let (low, high) = (|n: usize| m[n] & 15, |n: usize| m[n] >> 4);
                let roads = [low(5), high(5), low(4), high(4)];
                for p in 0..16u8 {
                    for (layer, opaque, at) in
                        [(bottom, true, high(7)), (bottom ^ 1, false, low(7))]
                    {
                        if at == p {
                            self.scc(layer, opaque, p + 1, 0);
                        }
                    }
                    for (layer, at) in order.into_iter().zip(roads) {
                        if at == p {
                            self.scp(layer, false, p + 1, 0);
                        }
                    }
                    if high(6) == p {
                        self.scp(4, false, p + 1, 0);
                    }
                }
                let behind = [low(8), high(8), low(9), high(9)].map(|p| !1u32 << p);
                self.sprites(behind, 80, -208, false);
                self.scc(2, false, 0, 0xFF);
            }
            Game::GroundEffects => self.ground_effects(order, bottom),
        }
    }

    /// Ground Effects. Its text layer is a stencil for the mirror, through which the lowest layer and one
    /// kind of sprite show; here, as in MAME, the mirror is a rectangle.
    fn ground_effects(&mut self, order: [usize; 4], bottom: usize) {
        self.scc(bottom, true, 0, 0xFF);
        self.scc(bottom ^ 1, false, 0, 0xFF);
        let mark = [self.main.scp.ram_r(0x10), self.main.scp.ram_r(0x11)];
        let text = self.main.scc.ram_r(0x2048) | self.main.scc.ram_r(0x2049);
        let mirror = text != 0 || mark == [0x24, 0x866];
        if !mirror {
            self.scp(order[0], false, 1, 0xFF);
        }
        for (n, bit) in [(1, 2), (2, 4), (3, 8)] {
            self.scp(order[n], false, bit, 0xFF);
        }
        if !mirror {
            self.scc(2, false, 0, 0xFF);
        } else if mark[0] != 0x24 && mark[1] != 0x866 {
            let mut behind = Canvas::new(320, 40, 29);
            behind.pens.fill(0xFFFF);
            self.main.scp.draw_layer(
                &mut behind.pens,
                &mut behind.priority,
                320,
                40,
                0,
                29,
                order[0],
                false,
                0,
                0xFF,
            );
            for (y, line) in behind.pens.chunks(320).enumerate() {
                let to = (29 + y - self.canvas.top as usize) * 320;
                for x in 69..=250 {
                    if line[x] != 0xFFFF {
                        self.canvas.pens[to + x] = line[x];
                    }
                }
            }
        }
        self.sprites([0xFFFF, 0xFFFC, 0xFFF0, 0xFF00], 44, -574, mirror);
        self.scp(4, false, 0, 0xFF);
    }
}

/// A row of a sprite's tile of 16 by 16 pixels.
#[inline]
fn sprite_row(game: Game, rom: &[u8], code: usize, row: usize) -> [u8; 16] {
    let count = if game == Game::SuperChase { 4 } else { 5 };
    let size = rom.len() / count;
    let at = (code * 32 + row * 2) % size;
    planes((0..count).map(|n| {
        // These two have their highest plane first.
        let last = matches!(game, Game::SuperChase | Game::GroundEffects);
        let plane = if last { count - 1 - n } else { n };
        [rom[plane * size + at], rom[plane * size + at + 1]]
    }))
}

impl Board for Taito020 {
    fn summary(&self) -> String {
        let sub = if self.main.game.has_sub() { ", 68000 at 16 MHz" } else { "" };
        format!("Taito: 68EC020 at 20 MHz{sub}, TC0480SCP, 68000 and ES5505 for the sound")
    }

    fn run(&mut self, frame: Frame, input: &FrameInput, _config: &DriverConfig) {
        self.inputs(input);
        if frame.index > 0 {
            (self.main.blank, self.sub_irq) = (true, true);
            if matches!(self.main.game, Game::GroundEffects | Game::UnderFire) {
                self.main.odd ^= true;
            }
        }
        for turn in 1..=TURNS {
            let end = frame.part(MAIN, turn, TURNS);
            let start = self.cpu.cycles();
            self.cpu.invalidate_irq_cache();
            run_m68020_traced(crate::trace::MAIN, &mut self.cpu, &mut self.main, end);
            self.follow(frame.part(SUB, turn, TURNS));
            let passed = self.cpu.cycles() - start;
            self.due[0] += passed * TAITO_EN_CLOCK_HZ as u64 * 100;
            let per = MAIN * frame.speed;
            self.main.sound.step_cycles((self.due[0] / per) as u32);
            self.due[0] %= per;
        }
    }

    fn mix(&mut self, _frame: Frame, mixer: &mut AudioMixer) {
        let sound = &mut self.main.sound;
        self.due[1] += sound.sample_rate_hz().round() as u64;
        self.samples.clear();
        for _ in 0..self.due[1] / RATE.0 {
            let (l, r) = sound.step_sample();
            self.samples.extend([l, r]);
        }
        self.due[1] %= RATE.0;
        mixer.mix_resampled_stereo(&self.samples, 256);
    }

    fn draw(&mut self, rgba: &mut [[u8; 4]]) {
        self.picture();
        for (px, &pen) in rgba.iter_mut().zip(&self.canvas.pens) {
            let at = usize::from(pen & 0x3FFF) * 4;
            *px = match self.main.palette.get(at..at + 4) {
                Some(&[_, r, g, b]) => [r, g, b, 0xFF],
                _ => [0, 0, 0, 0xFF],
            };
        }
    }

    fn reset(&mut self) {
        let m = &mut self.main;
        for memory in [&mut m.ram, &mut m.sprites, &mut m.palette, &mut m.blend, &mut m.shared] {
            memory.fill(0);
        }
        m.scp.reset();
        m.scc.reset();
        m.mixer = [0; 16];
        m.sound.reset();
        m.sound.set_reset_line(false);
        (m.channel, m.done, m.read) = (0, 0, true);
        (m.blank, m.odd, m.sub_runs) = (false, false, true);
        self.cpu = forge_m68020::Cpu::new(forge_m68020::Model::Mc68ec020);
        self.cpu.reset(&mut self.main);
        self.sub_ram.fill(0);
        self.sub = forge_m68000::Cpu::new();
        (self.sub_irq, self.held) = (false, self.main.game.has_sub());
        self.gear.reset();
        self.due = [0; 2];
    }

    fn set_speed(&mut self, frame: Frame) {
        let to = frame.part(MAIN, 0, 1);
        let late = self.main.done.saturating_sub(self.cpu.cycles());
        self.main.done = to + late;
        self.cpu.set_cycles(to);
        self.sub.set_cycles(frame.part(SUB, 0, 1));
        self.due[0] = 0;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.sub.state(io);
        let m = &mut self.main;
        io.bytes(&mut m.ram);
        io.bytes(&mut m.sprites);
        io.bytes(&mut m.palette);
        io.bytes(&mut m.blend);
        io.bytes(&mut m.shared);
        m.scp.state(io);
        m.scc.state(io);
        m.mixer.state(io);
        m.sound.state(io);
        m.eeprom.state(io);
        m.ports.state(io);
        m.analog.state(io);
        m.channel.state(io);
        m.channel &= 7;
        m.done.state(io);
        m.read.state(io);
        m.guns[0].state(io);
        m.guns[1].state(io);
        m.blank.state(io);
        m.odd.state(io);
        m.sub_runs.state(io);
        io.bytes(&mut self.sub_ram);
        self.sub_irq.state(io);
        self.held.state(io);
        self.gear.state(io);
        self.due.state(io);
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram)
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.main.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.main.eeprom.load(data);
    }

    fn hints(&self) -> Vec<ControlHint> {
        match self.main.game {
            Game::UnderFire => {
                vec![
                    ("Either stick", "aim"),
                    ("R2 or A", "shoot"),
                    ("L2 or B", "shotgun"),
                    ("X", "reload"),
                ]
            }
            Game::GroundEffects => drive::hints(Shifter::LowHigh, true, &[]),
            _ => drive::hints(Shifter::LowHigh, true, &["nitro"]),
        }
    }

    fn guns(&self) -> usize {
        if self.main.game == Game::UnderFire { 2 } else { 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn super_chase_reaches_the_devices_at_the_places_of_the_other_boards() {
        assert_eq!(place(Game::SuperChase, 0x14_0010), 0x30_0010);
        assert_eq!(place(Game::SuperChase, 0x1B_0004), 0x83_0004);
        assert_eq!(place(Game::SuperChase, 0x28_1234), 0xA0_1234);
        assert_eq!(place(Game::SuperChase, 0x34_0003), 0x60_0003);
        assert_eq!(place(Game::UnderFire, 0x14_0010), 0x14_0010);
    }
}
