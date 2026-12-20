//! Fighter's History, Night Slashers and Tattoo Assassins (boards DE-0380, DE-0395, DE-0396 and
//! DE-0397): an ARM behind Data East's 156 at 7 MHz, the 104 or 146 for inputs and commands, two
//! tilemap chips (56 or 141, and 74) and one or two 52 sprite chips. Night Slashers and Tattoo
//! Assassins have the 99 "ACE" palette, which blends the sprites and a playfield.
//!
//! From MAME 0.289's `fghthist.cpp`, `fghthist_v.cpp`, `deco_ace.cpp`, `deco156.cpp`,
//! `deco16ic.cpp`, `deco104.cpp`, `deco146.cpp` and `decospr.cpp` (BSD-3-Clause, Bryan McPhail,
//! Charles MacDonald, David Haywood, cam900).

use cab_board::{
    ArcadeDriver, ControlHint, CpuMode, DriverConfig, FrameInput, VideoFrame, standard_hints,
};
use cab_dataeast::dataeast::shared::{
    Deco16Ic, Deco16Size, DecoAce, DecoLineStyle, DecoProtChip, DecoSpr, DecodedGfx,
    deco56_decrypt_gfx, deco74_decrypt_gfx,
};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_arm26::{Arm26, Bus};
use forge_eeprom::microwire16::Eeprom93c46;
use forge_state::{StateIo, Stateful};

use super::ace_mix::{self, Layers};
use super::arm::{self, Divider, Ram, merge, merge16, set_word, word};
use super::beam::{Beam, Blank};
use super::bsmt::{self, SerialRam, SoundBoard};
use super::inputs;
use super::sound::{CRYSTAL, Sound, linear};
use super::video::{
    HEIGHT, Line, Picture, ScrollRam, TOP, WIDTH, decode, decode_pairs, steps, wide,
};

/// Driver ID of Fighter's History.
pub const FGHTHIST_ID: &str = "deco32_fghthist";
/// Driver ID of Night Slashers.
pub const NSLASHER_ID: &str = "deco32_nslasher";

/// Driver ID of Tattoo Assassins.
pub const TATTASS_ID: &str = "deco32_tattass";

/// The processor's clock, which is the pixel clock too.
const CLOCK: u64 = 7_000_000;
/// The raster line where vertical blank starts.
const VBLANK: u32 = 248;

/// How a board is wired.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wiring {
    /// The 99 palette and a second sprite chip (Night Slashers).
    ace: bool,
    /// HuC6280 sound (DE-0380 and DE-0395) or a Z80.
    huc: bool,
    /// DE-0380: inputs, EEPROM and sound latch beside the 146.
    plain_io: bool,
    /// Tattoo Assassins: the pinball division's sound board and serial memory.
    tattoo: bool,
}

/// A board's sound.
enum Audio {
    Own(Box<Sound>),
    Pinball(Box<SoundBoard>),
}

impl Audio {
    /// The clock that its times are counted in.
    const fn clock(&self) -> u64 {
        match self {
            Self::Own(_) => CRYSTAL,
            Self::Pinball(_) => bsmt::CRYSTAL,
        }
    }

    fn command(&mut self, val: u8, at: u64) {
        match self {
            Self::Own(s) => s.command(val, at),
            Self::Pinball(s) => s.command(val, at),
        }
    }

    fn reset(&mut self) {
        match self {
            Self::Own(s) => s.reset(),
            Self::Pinball(s) => s.reset(),
        }
    }

    fn set_render(&mut self, render: bool) {
        match self {
            Self::Own(s) => s.set_render(render),
            Self::Pinball(s) => s.set_render(render),
        }
    }

    fn end_frame(&mut self, at: u64, mixer: &mut AudioMixer) {
        match self {
            Self::Own(s) => s.end_frame(at, mixer),
            Self::Pinball(s) => s.end_frame(at, mixer),
        }
    }
}

impl Stateful for Audio {
    fn state(&mut self, io: &mut StateIo) {
        match self {
            Self::Own(s) => s.state(io),
            Self::Pinball(s) => s.state(io),
        }
    }
}

/// Everything on the processor's bus.
struct Hw {
    wiring: Wiring,
    rom: Box<[u32; 0x4_0000]>,
    ram: Ram<0x2_0000>,
    /// Each sprite chip's RAM, and the copy it shows.
    sprites: [Box<[u16; 0x800]>; 2],
    shown: [Box<[u16; 0x800]>; 2],
    ace: DecoAce,
    /// Colours as the picture is made with them: 2,048 faded ones, then the same unfaded.
    pens: Vec<u32>,
    tiles: [Deco16Ic; 2],
    scroll: [ScrollRam; 4],
    priority: u8,
    /// Palette index where each sprite chip's colours start.
    sprite_base: [u16; 2],
    vblank_irq: bool,
    prot: DecoProtChip,
    divider: Divider,
    eeprom: Eeprom93c46,
    /// Tattoo Assassins' memory in the EEPROM's place, and its RAM at 162000.
    serial: SerialRam,
    extra: Box<[u32; 0x400]>,
    sound: Audio,
    beam: Beam,
    ports: [u16; 2],
    video: Video,
    render: bool,
}

/// What the picture is made with.
struct Video {
    chars: DecodedGfx,
    tiles: [DecodedGfx; 2],
    sprite_gfx: [DecodedGfx; 2],
    chip: DecoSpr,
    /// Each sprite chip's layer: colour byte and pen of the front sprite at each pixel.
    layers: [Vec<u16>; 2],
    layers_valid: bool,
    picture: Picture,
}

impl Hw {
    fn sound_time(&self, now: u64) -> u64 {
        self.beam.ticks(now, self.sound.clock())
    }

    fn catch_up_picture(&mut self, now: u64) {
        if self.render && !self.beam.in_vblank(now) {
            let (line, along) = self.beam.position(now);
            let lines = self.video.picture.due(line, along);
            self.draw(lines);
        }
    }

    fn draw(&mut self, lines: std::ops::Range<usize>) {
        if lines.is_empty() {
            return;
        }
        let v = &mut self.video;
        if !v.layers_valid {
            let chips = 1 + usize::from(self.wiring.ace);
            for k in 0..chips {
                let (layer, gfx) = (&mut v.layers[k], &v.sprite_gfx[k]);
                v.chip.draw_list(layer, WIDTH, TOP, gfx, &self.shown[k][..], self.beam.odd());
            }
            v.layers_valid = true;
        }
        // Playfields 1 to 4: 1 and 2 of the first chip, 3 and 4 of the second.
        let ace = self.wiring.ace;
        let bank = |pf: usize| {
            let b = u32::from(self.tiles[pf / 2].layers[pf % 2].bankval);
            if ace {
                (b & 0xF0) << 8
            } else {
                ((b & 0x10) | (b & 0x40) >> 1 | (b & 0x20) << 1) << 8
            }
        };
        let style = |pf: usize, priority: u8| DecoLineStyle {
            gfx_8x8: &v.chars,
            gfx_16x16: &v.tiles[pf / 2],
            scroll: self.scroll[pf].words(),
            bank: bank(pf),
            depth: 4,
            base: (if ace { 0x800 } else { 0 }, 0),
            priority,
            opaque: false,
        };
        let field = |pf: usize, y: i32, priority: u8, out: &mut Line| {
            self.tiles[pf / 2].draw_line(pf % 2, y, &style(pf, priority), out.out(), |_, _| {});
        };
        // The two playfields in front of playfield 4, the farther one first.
        let (mid, front) = if self.priority & 1 != 0 { (1, 2) } else { (2, 1) };
        for y in lines {
            let raster = y as i32 + TOP;
            let mut line = Line::new(0x300);
            let at = y * WIDTH..(y + 1) * WIDTH;
            if !ace {
                field(3, raster, 1, &mut line);
                field(mid, raster, 2, &mut line);
                field(front, raster, 4, &mut line);
                field(0, raster, 8, &mut line);
                let out = v.picture.line(y);
                for (((out, &pen), &pri), &s) in
                    out.iter_mut().zip(&line.pens).zip(&line.pri).zip(&v.layers[0][at])
                {
                    // Always under the text; the top colour bit puts a sprite under the front
                    // playfield too.
                    let under = 8 | (s >> 13 & 4) as u8;
                    let sprite = s & 0xF != 0 && pri & under == 0;
                    let pen = if sprite { 0x400 + (s >> 4 & 0x1F0) + (s & 0xF) } else { pen };
                    *out = self.pens[usize::from(pen & 0x7FF)].to_le_bytes();
                }
                continue;
            }
            let mut glass = Line::new(0);
            // MAME's test for a playfield that is blended; "not a conclusive" one, it says.
            let blended = self.ace.ace_ram[0x17] != 0 && self.priority & 3 != 0;
            if self.priority & 2 != 0 {
                // Playfields 3 and 4 make one of 8 bits a pixel.
                self.tiles[1].draw_joined_line(
                    raster,
                    &style(2, 1),
                    (bank(2), bank(3)),
                    line.out(),
                    |p, q| ((p & 0x70F) + (((p & 0x30) | (q & 0xF)) << 4)) & 0x7FF,
                );
                field(1, raster, 4, &mut line);
            } else {
                field(3, raster, 1, &mut line);
                field(mid, raster, 2, &mut line);
                if blended {
                    field(front, raster, 4, &mut glass);
                    line.pri.iter_mut().zip(&glass.pri).for_each(|(p, g)| *p |= g);
                } else {
                    field(front, raster, 4, &mut line);
                }
            }
            let mut text = Line::new(0);
            field(0, raster, 1, &mut text);
            let layers = Layers {
                tiles: &line,
                glass: blended.then_some(&glass),
                sprites: [&v.layers[0][at.clone()], &v.layers[1][at]],
                text: &text,
                base: self.sprite_base,
                control: self.priority,
            };
            let out = v.picture.line(y);
            if self.wiring.tattoo {
                ace_mix::line::<true>(out, &layers, &self.ace, &self.pens);
            } else {
                ace_mix::line::<false>(out, &layers, &self.ace, &self.pens);
            }
        }
    }

    /// Takes the palette as the 99 or the palette DMA has just made it.
    fn update_pens(&mut self) {
        for (i, pen) in self.pens.iter_mut().enumerate() {
            *pen = u32::from_le_bytes(self.ace.palette.get(i));
        }
    }

    /// The 146's or 104's word at `at`, with its input ports as they are at `now`.
    fn read_prot(&mut self, at: usize, now: u64) -> u32 {
        let [a, mut c] = self.ports;
        if self.beam.in_vblank(now) {
            c |= 0x10;
        }
        let data = if self.wiring.tattoo { self.serial.out } else { self.eeprom.output_at(now) };
        let b = u16::from(data);
        u32::from(self.prot.read_data(prot_address(at), a, b, c).0)
    }

    #[cold]
    fn read_io(&mut self, addr: u32, now: u64) -> u32 {
        let at = (addr as usize) >> 2;
        let half = |v: u16| u32::from(v) | 0xFFFF_0000;
        match addr {
            0x12_0020..=0x12_002F if self.wiring.plain_io => {
                let [a, mut c] = self.ports;
                c |= u16::from(self.beam.in_vblank(now)) << 4;
                match at & 3 {
                    0 => half(a),
                    1 => half(c),
                    2 => 0xFFFF_FFFE | u32::from(self.eeprom.output_at(now)),
                    _ => 0xFFFF_FFFF,
                }
            }
            0x16_2000..=0x16_2FFF if self.wiring.tattoo => self.extra[at & 0x3FF],
            0x16_3000..=0x16_309F if self.wiring.ace => u32::from(self.ace.ace_r(at & 0x3F)),
            0x16_8000..=0x16_9FFF => self.ace.paletteram[at & 0x7FF],
            // Bit 3 is a wait for the palette and sprite copies, which are done at once.
            0x16_C010..=0x16_C013 | 0x17_C020..=0x17_C023 if !self.wiring.ace => 0xFFFF_FFF7,
            0x17_0000..=0x17_1FFF if self.wiring.ace => half(self.sprites[0][at & 0x7FF]),
            0x17_8000..=0x17_9FFF => half(self.sprites[usize::from(self.wiring.ace)][at & 0x7FF]),
            0x18_0000..=0x1E_FFFF => {
                let chip = addr as usize >> 18 & 1;
                match addr & 0x3_F000 {
                    0x0_2000 | 0x0_3000 => half(self.tiles[chip].vram_r(0, at & 0x7FF)),
                    0x0_4000 | 0x0_5000 => half(self.tiles[chip].vram_r(1, at & 0x7FF)),
                    0x1_2000 | 0x1_3000 => self.scroll[chip * 2].read(at),
                    0x1_4000 | 0x1_5000 => self.scroll[chip * 2 + 1].read(at),
                    0x2_0000 if addr & 0xFFF < 0x20 => half(self.tiles[chip].control_r(at & 7)),
                    _ => self.open_bus(),
                }
            }
            // The low half has Night Slashers' debug switches.
            0x20_0000..=0x20_7FFF => {
                let low = if self.wiring.ace { 0xFFFF } else { self.open_bus() & 0xFFFF };
                self.read_prot(at, now) << 16 | low
            }
            _ => self.open_bus(),
        }
    }

    const fn open_bus(&self) -> u32 {
        if self.wiring.plain_io { 0xFFFF_FFFF } else { 0 }
    }

    /// The EEPROM's lines and the layer control.
    fn control_w(&mut self, data: u8, now: u64) {
        let (cs, clk, di) = (data & 0x40 != 0, data & 0x20 != 0, data & 0x10 != 0);
        let at = self.sound_time(now);
        if let Audio::Pinball(sound) = &mut self.sound {
            self.serial.wire(cs, clk, di);
            sound.hold(data & 0x80 == 0, at);
        } else {
            self.eeprom.wire_at(cs, clk, di, now);
        }
        if self.priority != data & 7 {
            self.catch_up_picture(now);
            self.priority = data & 7;
        }
    }

    #[inline(never)]
    fn write_io(&mut self, addr: u32, data: u32, mask: u32, now: u64) {
        let at = (addr as usize) >> 2;
        let (half, half_mask) = (data as u16, mask as u16);
        match addr {
            0x12_002C..=0x12_002F | 0x15_0000..=0x15_0003
                if self.wiring.plain_io == (addr < 0x15_0000) =>
            {
                if mask & 0xFF != 0 {
                    self.control_w(data as u8, now);
                }
                if mask & 0xFF00 != 0 {
                    // 0 is the loudest; taken as linear, as MAME does.
                    let volume = !(data >> 8) as u8;
                    let at = self.sound_time(now);
                    if let Audio::Own(sound) = &mut self.sound {
                        sound.set_volume(linear(volume), at);
                    }
                }
            }
            0x12_01FC..=0x12_01FF if self.wiring.plain_io && mask & 0xFF != 0 => {
                let at = self.sound_time(now);
                self.sound.command(data as u8, at);
            }
            0x14_0000..=0x14_0003 => self.vblank_irq = false,
            0x16_2000..=0x16_2FFF if self.wiring.tattoo => {
                let cell = &mut self.extra[at & 0x3FF];
                *cell = merge(*cell, data, mask);
            }
            0x16_3000..=0x16_309F if self.wiring.ace && half_mask != 0 => {
                let at = at & 0x3F;
                if self.ace.ace_r(at) != half {
                    self.catch_up_picture(now);
                    self.ace.ace_w(at, half, half_mask);
                    if at >= 0x20 {
                        self.update_pens();
                    }
                }
            }
            0x16_4000..=0x16_400B if self.wiring.ace && mask & 0xFF != 0 => {
                self.catch_up_picture(now);
                match at & 3 {
                    0 => {
                        self.tiles[1].layers[0].colour_bank = (data & 7) << 4;
                        self.tiles[1].layers[1].colour_bank = (data >> 3 & 7) << 4;
                    }
                    k => self.sprite_base[k - 1] = (half & 7) << 8,
                }
            }
            0x16_8000..=0x16_9FFF => {
                let cell = &mut self.ace.paletteram[at & 0x7FF];
                *cell = merge(*cell, data, mask);
            }
            0x16_C008..=0x16_C00B => {
                self.catch_up_picture(now);
                self.ace.palette_dma_w();
                self.update_pens();
            }
            0x17_0000..=0x17_1FFF if self.wiring.ace => {
                merge16(&mut self.sprites[0][at & 0x7FF], data, mask);
            }
            0x17_8000..=0x17_9FFF => {
                let chip = usize::from(self.wiring.ace);
                merge16(&mut self.sprites[chip][at & 0x7FF], data, mask);
            }
            0x17_4010..=0x17_4013 if self.wiring.ace => self.show_sprites(0),
            0x17_C010..=0x17_C013 => self.show_sprites(usize::from(self.wiring.ace)),
            0x18_0000..=0x1E_FFFF => {
                let chip = addr as usize >> 18 & 1;
                match addr & 0x3_F000 {
                    0x0_2000 | 0x0_3000 => {
                        self.tiles[chip].vram_w(0, at & 0x7FF, half, half_mask);
                    }
                    0x0_4000 | 0x0_5000 => {
                        self.tiles[chip].vram_w(1, at & 0x7FF, half, half_mask);
                    }
                    0x1_2000 | 0x1_3000 => self.scroll[chip * 2].write(at, data, mask),
                    0x1_4000 | 0x1_5000 => self.scroll[chip * 2 + 1].write(at, data, mask),
                    0x2_0000 if addr & 0xFFF < 0x20 => {
                        self.catch_up_picture(now);
                        self.tiles[chip].control_w(at & 7, half, half_mask);
                    }
                    _ => {}
                }
            }
            0x20_0000..=0x20_7FFF if mask >> 16 != 0 => {
                let (word, mask) = ((data >> 16) as u16, (mask >> 16) as u16);
                let (_, command) = self.prot.write_data(prot_address(at), word, mask);
                if let Some(command) = command.filter(|_| !self.wiring.plain_io) {
                    let at = self.sound_time(now);
                    self.sound.command(command, at);
                }
            }
            _ => {}
        }
    }

    fn show_sprites(&mut self, chip: usize) {
        self.shown[chip].copy_from_slice(&*self.sprites[chip]);
        self.video.layers_valid = false;
    }
}

/// The address that the 104 or 146 sees for word `at` of its window: the board leaves out three of
/// the lines, and only the lowest 11 reach it in the window's 32 KiB.
const fn prot_address(at: usize) -> u16 {
    (at << 1 & 0x7FF) as u16
}

impl Bus for Hw {
    fn coprocessor(&mut self, op: u32, val: u32) -> Option<(u32, u8)> {
        self.divider.run(op, val)
    }

    #[inline(always)]
    fn read32(&mut self, addr: u32, now: u64) -> u32 {
        match addr >> 17 {
            0..=7 => self.rom[addr as usize >> 2 & 0x3_FFFF],
            8 => word(&self.ram, addr),
            _ => self.read_io(addr, now),
        }
    }

    #[inline(always)]
    fn read8(&mut self, addr: u32, now: u64) -> u8 {
        (self.read32(addr & !3, now) >> ((addr & 3) * 8)) as u8
    }

    #[inline(always)]
    fn write32(&mut self, addr: u32, val: u32, now: u64) {
        if addr >> 17 == 8 {
            set_word(&mut self.ram, addr, val);
        } else {
            self.write_io(addr, val, u32::MAX, now);
        }
    }

    #[inline(always)]
    fn write8(&mut self, addr: u32, val: u8, now: u64) {
        if addr >> 17 == 8 {
            self.ram[addr as usize & 0x1_FFFF] = val;
        } else {
            let all = u32::from(val) * 0x0101_0101;
            self.write_io(addr & !3, all, 0xFF << ((addr & 3) * 8), now);
        }
    }

    #[inline(always)]
    fn fetch(&mut self, addr: u32) -> u32 {
        if addr < 0x10_0000 {
            self.rom[addr as usize >> 2 & 0x3_FFFF]
        } else {
            self.read32(addr, 0)
        }
    }

    #[inline(always)]
    fn irq(&self) -> bool {
        self.vblank_irq
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        addr < 0x12_0000
    }
}

/// The board.
pub struct Fghthist {
    desc: &'static RomSetDesc,
    cpu: Arm26,
    hw: Hw,
    mixer: AudioMixer,
    config: DriverConfig,
}

/// Puts Night Slashers' 5 planes of sprites together from its ROMs in order: each 40 bits have a
/// byte of the ones at 1 MiB and 256 KiB, then a swapped word of each pair of the others.
fn slasher_sprites(flat: &[u8]) -> Vec<u8> {
    let mut out = vec![0; 0x64_0000];
    let (mut from, parts) = (0, [(0usize, 0x10_0000usize), (0x50_0000, 0x4_0000)]);
    for (to, rows) in parts {
        let (a, rest) = flat[from..].split_at(rows * 2);
        let (b, rest) = rest.split_at(rows * 2);
        for (i, row) in out[to..].as_chunks_mut::<5>().0.iter_mut().take(rows).enumerate() {
            row.copy_from_slice(&[rest[i], b[i * 2 + 1], b[i * 2], a[i * 2 + 1], a[i * 2]]);
        }
        from += rows * 5;
    }
    out
}

/// The same for Tattoo Assassins, whose ROMs hold a plane each: four sets of five, the lowest plane
/// first.
fn tattoo_sprites(flat: &[u8]) -> Vec<u8> {
    const ROM: usize = 0x8_0000;
    let mut out = vec![0; flat.len()];
    for (set, out) in
        flat.as_chunks::<{ ROM * 5 }>().0.iter().zip(out.as_chunks_mut::<{ ROM * 5 }>().0)
    {
        for (i, row) in out.as_chunks_mut::<5>().0.iter_mut().enumerate() {
            row.copy_from_slice(&[4, 3, 2, 1, 0].map(|rom| set[rom * ROM + i]));
        }
    }
    out
}

/// Swaps the middle quarters of a 2 MiB tile ROM, which puts its planes as the other boards' are.
pub fn swap_middle(rom: &mut [u8]) {
    let quarter = rom.len() / 4;
    let (low, high) = rom.split_at_mut(quarter * 2);
    low[quarter..].swap_with_slice(&mut high[..quarter]);
}

/// The 156's program encryption undone (MAME's `deco156.cpp`): words change places and bits.
#[must_use]
pub fn decrypt_156(rom: &[u32]) -> Vec<u32> {
    const LINES: [usize; 16] = [
        0xCE4A, 0x4DB2, 0xEF60, 0x5737, 0x13DC, 0x4BD9, 0xA209, 0xD996, 0xA700, 0xECA0, 0x7529,
        0x3100, 0x33B4, 0x6161, 0x1EEF, 0xF5A5,
    ];
    const PAIRS: [u32; 16] = [
        0x0440_0000,
        0x4000_0004,
        0x0004_8000,
        0x0000_0280,
        0x0020_0040,
        0x0900_0000,
        0x0000_1100,
        0x2000_2000,
        0x0000_0022,
        0x000A_0000,
        0x1000_4000,
        0x0001_0400,
        0x8000_0010,
        0x0000_0009,
        0x0210_0000,
        0x0080_0800,
    ];
    const KEYS: [u32; 4] = [0xEC63_197A, 0x58A5_A55F, 0xE3A6_5F16, 0x28D9_3783];
    const BITS: [[u8; 32]; 4] = [
        [
            1, 4, 7, 28, 22, 18, 20, 9, 16, 10, 30, 2, 31, 24, 19, 29, 6, 21, 23, 11, 12, 13, 5, 0,
            8, 26, 27, 15, 14, 17, 25, 3,
        ],
        [
            14, 23, 28, 29, 6, 24, 10, 1, 5, 16, 7, 2, 30, 8, 18, 3, 31, 22, 25, 20, 17, 0, 19, 27,
            9, 12, 21, 15, 26, 13, 4, 11,
        ],
        [
            19, 30, 21, 4, 2, 18, 15, 1, 12, 25, 8, 0, 24, 20, 17, 23, 22, 26, 28, 16, 9, 27, 6,
            11, 31, 10, 3, 13, 14, 7, 29, 5,
        ],
        [
            30, 6, 15, 0, 31, 18, 26, 22, 14, 23, 19, 17, 10, 8, 11, 20, 1, 28, 2, 4, 9, 24, 25,
            27, 7, 21, 13, 29, 5, 3, 16, 12,
        ],
    ];
    (0..rom.len())
        .map(|a| {
            let set = |i: &usize| a >> i & 1 != 0;
            let from = (0..16).filter(set).fold((a & 0xFF_0000) | 0x92C6, |v, i| v ^ LINES[i]);
            let word = (0..16).filter(|i| set(&(i + 2))).fold(rom[from], |v, i| v ^ PAIRS[i]);
            let word = word ^ KEYS[a & 3];
            BITS[a & 3].iter().fold(0, |v, &b| v << 1 | (word >> b & 1))
        })
        .collect()
}

impl Fghthist {
    /// Puts the board together from `set`'s ROMs.
    ///
    /// # Errors
    /// When a region is missing.
    pub fn new(set: &LoadedRomSet, config: &DriverConfig, wiring: Wiring) -> Result<Self, String> {
        let mut tiles1 = set.require_region("tiles1")?.to_vec();
        let mut tiles2 = set.require_region("tiles2")?.to_vec();
        let mut rom = arm::program(set.require_region("maincpu")?);
        if wiring.ace {
            swap_middle(&mut tiles1);
            swap_middle(&mut tiles2);
        }
        deco56_decrypt_gfx(&mut tiles1);
        if wiring.tattoo {
            deco56_decrypt_gfx(&mut tiles2);
        } else {
            deco74_decrypt_gfx(&mut tiles2);
            if wiring.ace {
                let plain = decrypt_156(&rom[..]);
                rom.copy_from_slice(&plain);
            }
        }
        let sprites1 = set.require_region("sprites1")?;
        let sprite_gfx = if wiring.ace {
            let five =
                if wiring.tattoo { tattoo_sprites(sprites1) } else { slasher_sprites(sprites1) };
            let planes = [0, 8, 16, 24, 32];
            [
                decode(&five, five.len() / 160, &planes, &wide(5), &steps::<16>(0, 40), 1280),
                decode_pairs(set.require_region("sprites2")?, 2, 16),
            ]
        } else {
            [decode_pairs(sprites1, 2, 16), DecodedGfx::default()]
        };
        let mut chip = DecoSpr::new();
        // The sprites are flipped against the playfields.
        (chip.raw_shift, chip.flip_screen) = (8, true);
        let mut prot =
            if wiring.ace { DecoProtChip::new_deco104() } else { DecoProtChip::new_deco146() };
        prot.set_interface_scramble_interleave();
        prot.set_use_magic_read_address_xor(!wiring.ace);
        let levels = match (wiring.ace, wiring.huc) {
            (true, _) => [0.40, 0.80, 0.10],
            (false, true) => [0.42, 1.0, 0.35],
            (false, false) => [0.40, 1.0, 0.35],
        };
        let sound = if wiring.tattoo {
            let program = set.require_region("decobsmt:soundcpu")?;
            let samples = set.require_region("decobsmt:bsmt")?;
            Audio::Pinball(Box::new(SoundBoard::new(program, samples)))
        } else {
            let samples = [set.require_region("oki1")?, set.require_region("oki2")?];
            let program = set.require_region("audiocpu")?;
            Audio::Own(Box::new(Sound::new(wiring.huc, program, samples, levels)))
        };
        let wide_map = |a, b| Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, a, b);
        let list = || Box::new([0; 0x800]);
        let mut board = Self {
            desc: set.desc,
            cpu: arm::cpu(),
            hw: Hw {
                wiring,
                rom,
                ram: arm::ram(),
                sprites: [list(), list()],
                shown: [list(), list()],
                ace: DecoAce::new(),
                pens: vec![0xFF00_0000; 4096],
                tiles: [wide_map(0x00, 0x10), wide_map(0x20, 0x30)],
                scroll: [0; 4].map(|_| ScrollRam::new(0x800)),
                priority: 0,
                sprite_base: [0; 2],
                vblank_irq: false,
                prot,
                divider: Divider::default(),
                eeprom: arm::eeprom(CLOCK),
                serial: SerialRam::new(set.region("eeprom")),
                extra: Box::new([0; 0x400]),
                sound,
                beam: Beam::new(CLOCK, (CLOCK, 442 * 274), 274, VBLANK, Blank::Lines(34)),
                ports: [0xFFFF, 0xFFEF],
                video: Video {
                    chars: decode_pairs(&tiles1, 2, 8),
                    tiles: [decode_pairs(&tiles1, 2, 16), decode_pairs(&tiles2, 2, 16)],
                    sprite_gfx,
                    chip,
                    layers: [vec![0; WIDTH * HEIGHT], vec![0; WIDTH * HEIGHT]],
                    layers_valid: false,
                    picture: Picture::default(),
                },
                render: true,
            },
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            config: *config,
        };
        board.apply_config(config);
        board.reset();
        Ok(board)
    }

    fn set_inputs(&mut self, input: &FrameInput) {
        let mut c = inputs::coins(input, 2) & 0xFFEF;
        c = inputs::low(c, 2, inputs::service(input));
        c = inputs::low(c, 3, inputs::test(input));
        if self.hw.wiring.ace && !self.hw.wiring.tattoo {
            c &= inputs::stick(input.pads[2], 3, true) << 8 | 0xFF;
        } else {
            for (player, pad) in input.pads.iter().enumerate().take(2) {
                for (i, b) in inputs::KICKS.iter().enumerate() {
                    c = inputs::low(c, (8 + player * 4 + i) as u32, pad.has(*b));
                }
            }
        }
        self.hw.ports = [inputs::sticks(input, 0, 3, true), c];
    }
}

impl ArcadeDriver for Fghthist {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let w = self.hw.wiring;
        format!(
            "Data East 156 (ARM, 7 MHz), {}, YM2151, 2x MSM6295, DECO {}, 2x tilemap chips, {}",
            if w.huc { "HuC6280" } else { "Z80" },
            if w.ace { "104" } else { "146" },
            if w.ace { "2x 52, 99" } else { "52" },
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.set_inputs(input);
        let hw = &mut self.hw;
        hw.render = render_video;
        hw.video.layers_valid = false;
        hw.sound.set_render(render_audio);
        if hw.beam.begin() {
            hw.vblank_irq = true;
        }
        arm::run(&mut self.cpu, hw, hw.beam.vblank_end());
        arm::run(&mut self.cpu, hw, hw.beam.end());
        if render_video {
            let rest = hw.video.picture.rest();
            hw.draw(rest);
        }
        self.mixer.begin_frame(hw.beam.samples(DEFAULT_SAMPLE_RATE));
        let end = hw.sound_time(hw.beam.end());
        hw.sound.end_frame(end, &mut self.mixer);
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        let hw = &mut self.hw;
        hw.ram.fill(0);
        hw.sprites.iter_mut().chain(&mut hw.shown).for_each(|s| s.fill(0));
        hw.ace.reset();
        hw.update_pens();
        hw.tiles.iter_mut().for_each(Deco16Ic::reset);
        for (layer, bank) in [(0, 0x20), (1, 0x30)] {
            hw.tiles[1].layers[layer].colour_bank = bank;
        }
        hw.scroll.iter_mut().for_each(ScrollRam::reset);
        (hw.priority, hw.sprite_base, hw.vblank_irq) = (0, [0; 2], false);
        hw.prot.reset();
        hw.eeprom.power_on();
        hw.serial.power_on();
        hw.extra.fill(0);
        hw.divider = Divider::default();
        hw.sound.reset();
        hw.beam.reset();
        self.cpu = arm::cpu();
        self.cpu.set_idle_skip(self.config.cpu != CpuMode::Plain);
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.hw.video.picture.frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.hw.beam.percent = config.cpu_speed_percent.clamp(25, 400);
        self.cpu.set_idle_skip(config.cpu != CpuMode::Plain);
    }

    fn state(&mut self, io: &mut StateIo) {
        let ace = self.hw.wiring.ace;
        io.section(*b"FGHH", 1, |io, _| {
            self.cpu.state(io);
            let hw = &mut self.hw;
            io.bytes(&mut hw.ram[..]);
            for k in 0..1 + usize::from(ace) {
                u16::states(&mut hw.sprites[k][..], io);
                u16::states(&mut hw.shown[k][..], io);
            }
            hw.ace.state(io);
            hw.tiles.iter_mut().for_each(|t| t.state(io));
            hw.scroll.iter_mut().for_each(|s| s.state(io));
            hw.priority.state(io);
            hw.sprite_base.state(io);
            hw.vblank_irq.state(io);
            hw.prot.state(io);
            hw.divider.state(io);
            hw.eeprom.state(io);
            if hw.wiring.tattoo {
                hw.serial.state(io);
                u32::states(&mut hw.extra[..], io);
            }
            hw.sound.state(io);
            hw.beam.state(io);
        });
        if io.loading() {
            self.hw.update_pens();
        }
    }

    fn nvram(&self) -> Option<&[u8]> {
        if self.hw.wiring.tattoo {
            return Some(self.hw.serial.data());
        }
        Some(self.hw.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if self.hw.wiring.tattoo {
            self.hw.serial.load(data);
        } else {
            self.hw.eeprom.load(data);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.ram[..])
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        if self.hw.wiring.ace && !self.hw.wiring.tattoo {
            return vec![
                ("Left stick, D-pad", "move"),
                ("A", "attack"),
                ("B", "jump"),
                ("X", "special attack"),
            ];
        }
        let mut hints = standard_hints(0);
        hints.push(("A, B, X", "light, medium, heavy punch"));
        hints.push(("Y, L1, R1", "light, medium, heavy kick"));
        hints
    }
}

/// Creates a Fighter's History board.
///
/// # Errors
/// When a ROM region is missing.
pub fn create_fghthist(
    set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let plain_io = matches!(
        set.desc.shortname,
        "fghthista" | "fghthistb" | "fghthistuc" | "fghthistja" | "fghthistjb"
    );
    let huc = set.desc.shortname != "fghthistu";
    Ok(Box::new(Fghthist::new(set, config, Wiring { ace: false, huc, plain_io, tattoo: false })?))
}

/// Creates a Tattoo Assassins board.
///
/// # Errors
/// When a ROM region is missing.
pub fn create_tattass(
    set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let wiring = Wiring { ace: true, huc: false, plain_io: false, tattoo: true };
    Ok(Box::new(Fghthist::new(set, config, wiring)?))
}

/// Creates a Night Slashers board.
///
/// # Errors
/// When a ROM region is missing.
pub fn create_nslasher(
    set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let huc = set.desc.shortname == "nslasheru";
    Ok(Box::new(Fghthist::new(
        set,
        config,
        Wiring { ace: true, huc, plain_io: false, tattoo: false },
    )?))
}
