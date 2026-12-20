//! Namco System FL of 1994 and 1995: Final Lap R and Speed Racer. An i960KA at 20 MHz, the C123's
//! tilemaps, the C169's two layers that turn and zoom, the C355's sprites and the C116's palette,
//! with a C75 (an M37702) that reads the controls and plays the C352. From MAME 0.289's
//! `namco/namcofl.cpp` (BSD-3-Clause, R. Belmont, ElSemi); the video chips are `cab-namco32`'s.
//!
//! The C75's own program is in the chip and is not here: `namcofl_c75` stands in for it where the
//! i960 reads the controls and coins, and the C352 stays silent.

use cab_board::ControlHint;
use cab_board::drive::{self, Shifter};
use cab_namco32::namco32::c116::{C116_BLACK_PEN, ClipRect, NamcoC116};
use cab_namco32::namco32::c123::NamcoC123;
use cab_namco32::namco32::c169::NamcoC169;
use cab_namco32::namco32::c355::NamcoC355;
use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_i960::Cpu;
use forge_state::{StateIo, Stateful};

use super::machine::{Board, Frame, Machine};
use super::namcofl_c75::{C75, Cabinet};
pub use super::namcofl_roms::ROM_SETS as SETS;
use super::roms::{name_in, take};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput};

/// The board's name.
pub const DRIVER_ID: &str = "namcofl";
const CLOCK: u64 = 20_000_000;
/// 384 by 264 pixels of 6.048 MHz.
const RATE: (u64, u64) = (6_048_000, 384 * 264);
const LINES: u64 = 264;
/// The line of the frame (counted from the blank) at which the C75 writes the controls.
const C75_LINE: u64 = 152;
const WIDTH: usize = 288;
const HEIGHT: usize = 224;

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Namco System FL", create };

/// What the i960 reaches.
struct Shared {
    rom: Vec<u8>,
    data: Vec<u8>,
    ram: Vec<u8>,
    /// The RAM at 0 and the ROM at 0x10000000, or (at power on) the other way round.
    ram_low: bool,
    nvram: Vec<u8>,
    share: Vec<u8>,
    comram: Vec<u8>,
    misc: [u8; 16],
    sprite_bank: u32,
    c116: NamcoC116,
    c123: NamcoC123,
    c169: NamcoC169,
    c355: NamcoC355,
    /// The interrupt lines: the network's, the raster's and the blank's.
    lines: [bool; 3],
    /// The line of the raster interrupt, if set.
    raster: Option<u64>,
}

impl Shared {
    /// Plain memory at `a`.
    #[inline]
    fn memory(&self, a: u32) -> Option<(&[u8], usize)> {
        let (rom_at, ram_at) = if self.ram_low { (0x1000_0000, 0) } else { (0, 0x1000_0000) };
        match a >> 20 {
            n if n == ram_at >> 20 => Some((&self.ram, (a & 0xF_FFFF) as usize)),
            n if n == rom_at >> 20 => Some((&self.rom, (a & 0xF_FFFF) as usize)),
            0x200 | 0x201 => Some((&self.data, (a & 0x1F_FFFF) as usize)),
            _ => None,
        }
    }

    fn byte(&mut self, a: u32) -> u8 {
        if let Some((m, i)) = self.memory(a) {
            return m.get(i).copied().unwrap_or(0xFF);
        }
        let i = a as usize;
        let half = |w: u16| w.to_le_bytes()[i & 1];
        match a {
            0x3000_0000..=0x3000_1FFF => self.nvram[i & 0x1FFF],
            0x3028_4000..=0x3028_BFFF => self.share[i - 0x3028_4000],
            0x3030_0000..=0x3030_3FFF => self.comram[i & 0x3FFF],
            0x3038_0000..=0x3038_00FF => {
                if i & 1 == 0 && i >> 1 & 0x7F == 1 {
                    0x7D
                } else {
                    0xFF
                }
            }
            0x3040_0000..=0x3040_7FFF => self.c116.read(i & 0x7FFF),
            0x3080_0000..=0x3080_FFFF => half(self.c123.read_vram_u16(i >> 1 & 0x7FFF)),
            0x30A0_0000..=0x30A0_003F => half(self.c123.read_control_u16(i >> 1 & 0x1F)),
            0x30C0_0000..=0x30C1_FFFF => half(self.c169.read_vram_u16(i >> 1 & 0xFFFF)),
            0x30D0_0000..=0x30D0_001F => half(self.c169.read_control_u16(i >> 1 & 0xF)),
            0x30E0_0000..=0x30E1_FFFF => half(self.c355.read_ram_u16(i >> 1 & 0xFFFF)),
            0x30F0_0000..=0x30F0_000F => self.misc[i & 15],
            0x4000_0000..=0x4000_005F => 0,
            _ => 0xFF,
        }
    }

    fn set_word(&mut self, a: u32, value: u16, mask: u16) {
        let i = a as usize;
        match a {
            0x3080_0000..=0x3080_FFFF => self.c123.write_vram_u16(i >> 1 & 0x7FFF, value, mask),
            0x30A0_0000..=0x30A0_003F => self.c123.write_control_u16(i >> 1 & 0x1F, value, mask),
            0x30C0_0000..=0x30C1_FFFF => self.c169.write_vram_u16(i >> 1 & 0xFFFF, value, mask),
            0x30D0_0000..=0x30D0_001F => self.c169.write_control_u16(i >> 1 & 0xF, value, mask),
            0x30E0_0000..=0x30E1_FFFF => self.c355.write_ram_u16(i >> 1 & 0xFFFF, value, mask),
            _ => {
                for n in 0..2u32 {
                    if mask >> (n * 8) & 0xFF != 0 {
                        self.set_byte(a | n, (value >> (n * 8)) as u8);
                    }
                }
            }
        }
    }

    fn set_byte(&mut self, a: u32, value: u8) {
        let i = a as usize;
        let ram_at = if self.ram_low { 0 } else { 0x1000_0000 };
        match a {
            _ if a >> 20 == ram_at >> 20 => self.ram[i & 0xF_FFFF] = value,
            0x3000_0000..=0x3000_1FFF => self.nvram[i & 0x1FFF] = value,
            0x3010_0000..=0x3010_0003 => {
                let shift = (i & 3) * 8;
                self.sprite_bank = self.sprite_bank & !(0xFF << shift) | u32::from(value) << shift;
            }
            0x3028_4000..=0x3028_BFFF => self.share[i - 0x3028_4000] = value,
            0x3030_0000..=0x3030_3FFF => self.comram[i & 0x3FFF] = value,
            0x3040_0000..=0x3040_7FFF => {
                let offset = i & 0x7FFF;
                self.c116.write(offset, value);
                if offset & 0x180E == 0x180A {
                    self.raster = Some(u64::from(self.c116.get_reg(5)).wrapping_sub(33) % LINES);
                }
            }
            0x3080_0000..=0x30E1_FFFF => {
                let (word, mask) = if i & 1 == 0 {
                    (u16::from(value), 0x00FF)
                } else {
                    (u16::from(value) << 8, 0xFF00)
                };
                self.set_word(a & !1, word, mask);
            }
            0x30F0_0000..=0x30F0_000F => self.misc[i & 15] = value,
            0x4000_0008 => self.ram_low = value & 1 == 0,
            0x4000_0040..=0x4000_004F => self.lines[(i >> 2 & 3).min(2)] = false,
            _ => {}
        }
    }
}

impl forge_i960::Bus for Shared {
    #[inline]
    fn read_u8(&mut self, addr: u32) -> u8 {
        self.byte(addr)
    }

    #[inline]
    fn read_u16(&mut self, addr: u32) -> u16 {
        if let Some((m, i)) = self.memory(addr)
            && let Some(b) = m.get(i..i + 2)
        {
            return u16::from_le_bytes([b[0], b[1]]);
        }
        if addr & 1 == 0 && (0x3080_0000..=0x30E1_FFFF).contains(&addr) {
            return u16::from_le_bytes([self.byte(addr), self.byte(addr | 1)]);
        }
        u16::from_le_bytes([self.byte(addr), self.byte(addr.wrapping_add(1))])
    }

    #[inline]
    fn read_u32(&mut self, addr: u32) -> u32 {
        if let Some((m, i)) = self.memory(addr)
            && let Some(b) = m.get(i..i + 4)
        {
            return u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        }
        if addr >= 0xFFFF_FFFC {
            return u32::MAX;
        }
        u32::from(self.read_u16(addr)) | u32::from(self.read_u16(addr.wrapping_add(2))) << 16
    }

    fn write_u8(&mut self, addr: u32, val: u8) {
        self.set_byte(addr, val);
    }

    fn write_u16(&mut self, addr: u32, val: u16) {
        if addr & 1 == 0 && (0x3080_0000..=0x30E1_FFFF).contains(&addr) {
            self.set_word(addr, val, 0xFFFF);
        } else {
            self.set_byte(addr, val as u8);
            self.set_byte(addr.wrapping_add(1), (val >> 8) as u8);
        }
    }

    #[inline]
    fn write_u32(&mut self, addr: u32, val: u32) {
        let ram_at = if self.ram_low { 0 } else { 0x1000_0000 };
        let i = (addr & 0xF_FFFF) as usize;
        if addr >> 20 == ram_at >> 20 && i + 4 <= self.ram.len() {
            self.ram[i..i + 4].copy_from_slice(&val.to_le_bytes());
            return;
        }
        self.write_u16(addr, val as u16);
        self.write_u16(addr.wrapping_add(2), (val >> 16) as u16);
    }
}

struct NamcoFl {
    cpu: Cpu,
    shared: Shared,
    tiles: Vec<u8>,
    tile_masks: Vec<u8>,
    roz: Vec<u8>,
    roz_masks: Vec<u8>,
    sprites: Vec<u8>,
    pens: Vec<u16>,
    priority: Vec<u8>,
    rgba: Vec<u8>,
    nvram_default: Vec<u8>,
    c75: C75,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut c169 = NamcoC169::new(0x10000, 0x1800);
    c169.namcofl = true;
    let nvram = take(set, "nvram")?;
    let mut b = NamcoFl {
        cpu: Cpu::new(),
        shared: Shared {
            rom: take(set, "maincpu")?,
            data: set.region("data").map_or_else(|| vec![0xFF; 0x20_0000], <[u8]>::to_vec),
            ram: vec![0; 0x10_0000],
            ram_low: false,
            nvram: nvram.clone(),
            share: vec![0; 0x8000],
            comram: vec![0; 0x4000],
            misc: [0; 16],
            sprite_bank: 0,
            c116: NamcoC116::new(),
            c123: NamcoC123::new(0x1000, 0, 0, false),
            c169,
            c355: NamcoC355::new(WIDTH, HEIGHT, 0, [0, 0], 1, false),
            lines: [false; 3],
            raster: None,
        },
        tiles: take(set, "c123tmap")?,
        tile_masks: take(set, "c123tmap:mask")?,
        roz: take(set, "c169roz")?,
        roz_masks: take(set, "c169roz:mask")?,
        sprites: take(set, "c355spr")?,
        pens: vec![0; WIDTH * HEIGHT],
        priority: vec![0; WIDTH * HEIGHT],
        rgba: vec![0; WIDTH * HEIGHT * 4],
        nvram_default: nvram,
        c75: C75::new(match name_in(set, SETS) {
            "speedrcr" => Cabinet::SpeedRacer,
            _ => Cabinet::FinalLap,
        }),
    };
    b.reset();
    Ok(Box::new(Machine::new(set.desc, b, config, RATE, *b"NMFL")))
}

impl NamcoFl {
    fn picture(&mut self) {
        let s = &mut self.shared;
        let full = ClipRect::full(WIDTH, HEIGHT);
        let clip = s.c116.clip_rect(0x4B, 0x21, full);
        self.pens.fill(C116_BLACK_PEN);
        self.priority.fill(0);
        let bank = s.sprite_bank;
        s.c355.prepare_frame(
            &self.sprites,
            full,
            |palette| Some((palette >> 4 & 15) as u8),
            |code| {
                let code = usize::from(code);
                if code & 0x2000 != 0 { (bank as usize) << 13 | code & 0x1FFF } else { code }
            },
        );
        if clip.is_empty() {
            return;
        }
        for pri in 0..16u8 {
            s.c169.draw_priority(
                &self.roz,
                &self.roz_masks,
                WIDTH,
                clip,
                pri,
                pri,
                &mut self.pens,
                &mut self.priority,
                |code, _| (usize::from(code), usize::from(code)),
            );
            if pri & 1 == 0 {
                s.c123.draw_priority(
                    &self.tiles,
                    &self.tile_masks,
                    WIDTH,
                    clip,
                    pri >> 1,
                    pri,
                    &mut self.pens,
                    &mut self.priority,
                    |code| (usize::from(code), usize::from(code)),
                );
            }
        }
        s.c355.composite_s2(clip, &mut self.pens, &mut self.priority);
    }

    fn pins(&mut self) {
        for (n, &on) in self.shared.lines.iter().enumerate() {
            self.cpu.set_pin(n, on);
        }
    }
}

impl Board for NamcoFl {
    fn summary(&self) -> String {
        "Namco System FL: i960KA at 20 MHz, C123, C169, C355, C116, C75 stand-in (C352 silent)"
            .to_string()
    }

    fn run(&mut self, frame: Frame, input: &FrameInput, _config: &DriverConfig) {
        // The frame starts at the blank, line 224.
        for line in 0..LINES {
            let screen_line = (line + 224) % LINES;
            if line == 0 && frame.index > 0 {
                self.shared.lines[2] = true;
            }
            if screen_line == 226 {
                self.shared.lines[0] = true;
            }
            if line == C75_LINE {
                self.c75.update(&mut self.shared.share, input);
            } else if line == C75_LINE + 1 {
                C75::done(&mut self.shared.share);
            }
            if self.shared.raster == Some(screen_line) {
                self.shared.lines[1] = true;
            }
            self.pins();
            let end = frame.part(CLOCK, line + 1, LINES);
            super::trace::run_i960(crate::trace::MAIN, &mut self.cpu, &mut self.shared, end);
            self.pins();
        }
    }

    fn mix(&mut self, _frame: Frame, _mixer: &mut AudioMixer) {}

    fn draw(&mut self, rgba: &mut [[u8; 4]]) {
        self.picture();
        self.shared.c116.resolve_rgba(&self.pens, &mut self.rgba);
        for (px, c) in rgba.iter_mut().zip(self.rgba.as_chunks::<4>().0) {
            *px = *c;
        }
    }

    fn reset(&mut self) {
        let s = &mut self.shared;
        s.ram.fill(0);
        s.share.fill(0);
        s.comram.fill(0);
        s.misc = [0; 16];
        s.ram_low = false;
        s.sprite_bank = 0;
        s.c116.reset();
        s.c123.reset();
        s.c169.reset();
        s.c355.reset();
        s.lines = [false; 3];
        s.raster = None;
        self.cpu = Cpu::new();
        // The pins' vectors as the games find them: 0xF0, 0xE8, 0xE0 and 0xD8.
        self.cpu.pin_vectors = 0xD8E0_E8F0;
        self.cpu.reset(&mut self.shared);
        self.c75.reset();
    }

    fn set_speed(&mut self, frame: Frame) {
        self.cpu.set_cycles(frame.part(CLOCK, 0, 1));
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        let s = &mut self.shared;
        io.bytes(&mut s.ram);
        s.ram_low.state(io);
        io.bytes(&mut s.nvram);
        io.bytes(&mut s.share);
        io.bytes(&mut s.comram);
        s.misc.state(io);
        s.sprite_bank.state(io);
        s.c116.state(io);
        s.c123.state(io);
        s.c169.state(io);
        s.c355.state(io);
        s.lines.state(io);
        let mut raster = s.raster.unwrap_or(u64::MAX);
        raster.state(io);
        s.raster = (raster != u64::MAX).then_some(raster);
        self.c75.state(io);
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.ram)
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.shared.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(self.shared.nvram.len());
        self.shared.nvram[..n].copy_from_slice(&data[..n]);
        let _ = &self.nvram_default;
    }

    fn hints(&self) -> Vec<ControlHint> {
        match self.c75.cabinet() {
            Cabinet::FinalLap => drive::hints(Shifter::LowHigh, true, &[]),
            Cabinet::SpeedRacer => {
                drive::hints(Shifter::None, false, &["jump", "gizmo", "cutter", "defense"])
            }
        }
    }
}
