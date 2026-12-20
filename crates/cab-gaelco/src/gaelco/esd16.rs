//! ESD's 68000 boards of 1998 to 2002 (PCBs ESD 11-09-98, 05-28-99, 06-10-1999, 08-26-1999 and
//! later): Multi Champ, Head Panic, Deluxe 5, Tang Tang, SWAT Police, Jumping Pop and Z Soft's
//! Fantasy Story.
//!
//! A port of MAME 0.289's `src/mame/misc/esd16.cpp` (BSD-3-Clause, Luca Elia, David Haywood),
//! with its sprites as `src/mame/shared/decospr.cpp` (BSD-3-Clause, Bryan McPhail, David
//! Haywood) draws them for copies of Data East's chip.
//!
//! The boards differ in where their parts lie in the 68000's space, and in DIP switches or an
//! EEPROM for the settings. Fantasy Story's sound comes from a PIC16F84A that nobody has
//! dumped, so it is silent. The cocktail flip of the picture is not emulated.

use cab_board::m68k::{self, Irqs};
use cab_cps1::cps1::eeprom::Eeprom93c46;
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use super::common::{
    Dips, FrameClock, Layout, Tiles, byte_lane, byte_of, is_empty, merge, pal5, rom_words,
};
use super::esd_sound::EsdSound;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "esd16";

/// The 68000's clock in Hz.
const CLOCK: u64 = 16_000_000;
/// Cycles the 68000 waits at a sound command: 50 us. Some commands follow each other sooner than
/// the Z80 takes them, and without a wait it misses the first. MAME has this wait; what makes
/// it on the boards is not known.
const SEND_WAIT: u64 = CLOCK * 50 / 1_000_000;
/// Size of the picture.
const SIZE: (usize, usize) = (320, 240);
/// The first visible line.
const TOP: usize = 8;

/// Where a board's parts lie in the 68000's space.
#[derive(Clone, Copy, Debug)]
struct Map {
    ram: u32,
    palette: u32,
    sprites: u32,
    vram: u32,
    video: u32,
    io: u32,
    /// Writes one word of the front layer at the place two registers name.
    platform: Option<u32>,
    /// More RAM: first address and words.
    extra: (u32, usize),
}

/// What sets a game's board apart.
#[derive(Clone, Copy, Debug)]
struct Spec {
    map: Map,
    ram_words: usize,
    /// The DIP switches, or `None` for an EEPROM.
    dips: Option<Dips>,
    /// Bits of the switch word that the test mode clears.
    test: u16,
    /// Jumping Pop: 4-bit sprites from the first colours, other layer colours, a slower Z80.
    jumppop: bool,
    /// How far the later boards move their sprites.
    sprite_offset: (u16, u16),
    silent: bool,
}

/// The board of set `name`.
fn spec_for(name: &str) -> Option<Spec> {
    let multchmp = Spec {
        map: Map {
            ram: 0x10_0000,
            palette: 0x20_0000,
            sprites: 0x30_0000,
            vram: 0x40_0000,
            video: 0x50_0000,
            io: 0x60_0000,
            platform: None,
            extra: (0xFF_FFFF, 0),
        },
        ram_words: 0x8000,
        dips: Some(Dips {
            idle: [0xFB, 0xFF],
            free: [0, 0x20],
            difficulty: (1, 0x03, [0x02, 0x03, 0x01, 0x00]),
        }),
        test: 0x0001,
        jumppop: false,
        sprite_offset: (0, 0),
        silent: false,
    };
    let hedpanic = Spec {
        map: Map {
            ram: 0x10_0000,
            palette: 0x80_0000,
            sprites: 0x90_0000,
            vram: 0xA0_0000,
            video: 0xB0_0000,
            io: 0xC0_0000,
            platform: Some(0xD0_0008),
            extra: (0xFF_FFFF, 0),
        },
        dips: None,
        test: 0,
        sprite_offset: (0x1E8, 0x100),
        ..multchmp
    };
    let tangtang = Spec {
        map: Map {
            ram: 0x70_0000,
            palette: 0x10_0000,
            sprites: 0x20_0000,
            vram: 0x30_0000,
            video: 0x40_0000,
            io: 0x50_0000,
            platform: Some(0x60_0008),
            extra: (0xFF_FFFF, 0),
        },
        ..hedpanic
    };
    Some(match name {
        "multchmp" => multchmp,
        "hedpanic" | "swatpolc" => hedpanic,
        "hedpanico" => Spec { sprite_offset: (0, 0), ..hedpanic },
        "mchampdx" => Spec {
            map: Map {
                ram: 0x20_0000,
                palette: 0x40_0000,
                sprites: 0x60_0000,
                vram: 0x30_0000,
                video: 0x70_0000,
                io: 0x50_0000,
                ..hedpanic.map
            },
            ..hedpanic
        },
        "deluxe5" | "tangtang" => tangtang,
        "jumppop" => Spec {
            map: Map {
                ram: 0x1A_0000,
                palette: 0x14_0000,
                sprites: 0x16_0000,
                vram: 0x30_0000,
                video: 0x38_0000,
                io: 0x18_0000,
                platform: None,
                extra: (0x12_0000, 0x2000),
            },
            ram_words: 0x4000,
            dips: Some(Dips {
                idle: [0xFF, 0xFE],
                free: [0, 0],
                difficulty: (1, 0x30, [0x20, 0x30, 0x10, 0x00]),
            }),
            jumppop: true,
            ..multchmp
        },
        "fantstry" => Spec {
            dips: Some(Dips { idle: [0x0E, 0xBE], free: [0, 0x20], difficulty: (0, 0, [0; 4]) }),
            test: 0x8000,
            silent: true,
            ..multchmp
        },
        "fantstrya" => {
            let mut spec = spec_for("fantstry")?;
            spec.map.ram = 0x90_0000;
            spec
        }
        _ => return None,
    })
}

/// The board behind the 68000's bus.
struct Board {
    spec: Spec,
    rom: Vec<u16>,
    ram: Vec<u16>,
    extra: Vec<u16>,
    /// The tile numbers of the back layer, then the front one's.
    vram: Vec<u16>,
    palette_ram: Vec<u16>,
    palette: Vec<[u8; 4]>,
    sprites: Vec<u16>,
    /// x and y scroll of each layer, the two platform registers, one unused, the layer sizes.
    video: [u16; 8],
    /// The 256 colours each layer uses.
    layer_colours: [u16; 2],
    irqs: Irqs,
    sound: Option<EsdSound>,
    eeprom: Eeprom93c46,
    clock: u64,
    switches: [u8; 2],
    sticks: u16,
    system: u16,
    test: bool,
}

impl Board {
    #[cold]
    fn read_io(&mut self, addr: u32, at: u64) -> u16 {
        match addr.wrapping_sub(self.spec.map.io) {
            2 => self.sticks,
            4 => self.system,
            6 if self.spec.dips.is_some() => {
                let word = u16::from_be_bytes([self.switches[1], self.switches[0]]);
                if self.test { word & !self.spec.test } else { word }
            }
            6 => u16::from(self.eeprom.output_at(at)) << 15,
            _ => 0,
        }
    }

    #[inline(always)]
    fn read(&mut self, addr: u32, at: u64) -> u16 {
        let addr = addr & 0xFF_FFFE;
        if addr < 0x8_0000 {
            return self.rom[addr as usize >> 1];
        }
        let map = &self.spec.map;
        if let Some(&w) = self.ram.get(addr.wrapping_sub(map.ram) as usize >> 1) {
            return w;
        }
        if let Some(&w) = self.palette_ram.get(addr.wrapping_sub(map.palette) as usize >> 1) {
            return w;
        }
        if let Some(&w) = self.extra.get(addr.wrapping_sub(map.extra.0) as usize >> 1) {
            return w;
        }
        self.read_io(addr, at)
    }

    #[inline(always)]
    fn write(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let addr = addr & 0xFF_FFFE;
        let place = addr.wrapping_sub(self.spec.map.ram) as usize >> 1;
        match self.ram.get_mut(place) {
            Some(w) => merge(w, val, mask),
            None => self.write_parts(addr, val, mask, at),
        }
    }

    fn write_parts(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let map = self.spec.map;
        let place = |base: u32| addr.wrapping_sub(base) as usize >> 1;
        // Each layer's 16 KiB shows again in the next 16 KiB.
        let tile = place(map.vram);
        if tile < 0x1_4000 && tile & 0xC000 == 0 {
            let layer = tile >> 16;
            merge(&mut self.vram[layer * 0x2000 + (tile & 0x1FFF)], val, mask);
            return;
        }
        if place(map.sprites) < 0x800 {
            merge(&mut self.sprites[place(map.sprites) & 0x3FF], val, mask);
            return;
        }
        let colour = place(map.palette);
        if let Some(w) = self.palette_ram.get_mut(colour) {
            merge(w, val, mask);
            self.palette[colour] = rgb(*w);
            return;
        }
        if let Some(w) = self.extra.get_mut(place(map.extra.0)) {
            merge(w, val, mask);
            return;
        }
        if let Some(w) = self.video.get_mut(place(map.video)) {
            merge(w, val, mask);
            return;
        }
        if map.platform == Some(addr) {
            let at = usize::from(self.video[4]) + 0x40 * usize::from(self.video[5]);
            self.vram[0x2000 + (at & 0x1FFF)] = val;
            return;
        }
        match addr.wrapping_sub(map.io) {
            8 if self.spec.jumppop => self.layer_colours = [2, 1],
            8 => self.layer_colours[0] = val & 1,
            0xC if mask & 0xFF != 0 => {
                if let Some(sound) = &mut self.sound {
                    sound.run_to(at, self.clock);
                    sound.send(val as u8);
                }
            }
            0xE if self.spec.dips.is_none() => {
                let bits = if mask & 0xFF != 0 { val } else { val >> 8 };
                self.eeprom.wire_at(bits & 1 != 0, bits & 2 != 0, bits & 4 != 0, at);
            }
            _ => {}
        }
    }
}

/// Opaque RGBA for an `xRGB_555` word.
const fn rgb(w: u16) -> [u8; 4] {
    [pal5(w >> 10), pal5(w >> 5), pal5(w), 0xFF]
}

impl M68kBus for Board {
    #[inline(always)]
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        byte_of(self.read(addr, at), addr)
    }

    #[inline(always)]
    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        self.read(addr, at)
    }

    #[inline(always)]
    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        let (val, mask) = byte_lane(addr, val);
        self.write(addr, val, mask, at);
    }

    #[inline(always)]
    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        self.write(addr, val, 0xFFFF, at);
    }

    #[inline(always)]
    fn wait_cycles(&mut self, addr: u32, _at: u64) -> u64 {
        let command = addr & 0xFF_FFFE == self.spec.map.io + 0xC;
        if command && self.sound.is_some() { SEND_WAIT } else { 0 }
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.irqs.ipl(at.saturating_sub(4))
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.irqs.ipl(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.irqs.next(at)
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.irqs.clear(level);
        None
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        let addr = addr & 0xFF_FFFF;
        addr < 0x8_0000 || (addr.wrapping_sub(self.spec.map.ram) as usize) < self.ram.len() * 2
    }
}

/// Draws the two layers and the sprites.
struct Video {
    /// The layers' ROM: a pen a byte, 8x8 tiles of 64 bytes.
    tiles: Vec<u8>,
    sprites: Tiles,
    /// The sprites' pixels of the frame being drawn: colour, 8000 and, behind the front layer,
    /// 4000.
    overlay: Vec<u16>,
}

impl Video {
    /// One layer's pixels of screen line `y`, added to `line` where they are not pen 0, or
    /// everywhere when `solid`.
    fn layer(&self, b: &Board, layer: usize, y: usize, line: &mut [u16; SIZE.0], solid: bool) {
        let big = b.video[7] & (1 << layer) != 0;
        let map = &b.vram[layer * 0x2000..][..0x2000];
        let y = y + TOP + usize::from(b.video[layer * 2 + 1]);
        let start = usize::from(b.video[layer * 2]) + if layer == 0 { 0x5E } else { 0x60 };
        let colour = b.layer_colours[layer] << 8;
        let mark = if solid { 0 } else { 0x8000 };
        let last = self.tiles.len() - 1;
        let mut x = start & 0x3FF;
        let mut at = 0;
        while at < SIZE.0 {
            let code = if big {
                let cell = ((y >> 4) & 0x3F) * 0x40 + (x >> 4);
                let quarter = ((y >> 3) & 1) * 2 + ((x >> 3) & 1);
                usize::from(map[cell]) * 4 + quarter
            } else {
                usize::from(map[((y >> 3) & 0x3F) * 0x80 + (x >> 3)])
            };
            let skip = x & 7;
            let run = (8 - skip).min(SIZE.0 - at);
            let first = (code * 64 + (y & 7) * 8) & last;
            let row: [u8; 8] = self.tiles[first..first + 8].try_into().unwrap_or([0; 8]);
            let span = &mut line[at..at + run];
            at += run;
            x = (x + run) & 0x3FF;
            if solid {
                for (to, &pen) in span.iter_mut().zip(&row[skip..]) {
                    *to = colour | u16::from(pen);
                }
            } else if u64::from_ne_bytes(row) != 0 {
                for (to, &pen) in span.iter_mut().zip(&row[skip..]) {
                    if pen != 0 {
                        *to = mark | colour | u16::from(pen);
                    }
                }
            }
        }
    }

    /// The sprite list, its last entry in front. `odd` hides the flashing ones.
    fn sprite_list(&mut self, b: &Board, odd: bool) {
        let (add_x, add_y) = b.spec.sprite_offset;
        for s in b.sprites.as_chunks::<4>().0.iter().rev() {
            let &[head, number, pos, _] = s;
            if head & 0x1000 != 0 && odd {
                continue;
            }
            let colour = if b.spec.jumppop {
                ((pos >> 9) & 0x1F) << 4
            } else {
                0x200 | ((pos >> 9) & 0x07) << 5
            };
            let value = 0x8000 | colour | if pos & 0x8000 != 0 { 0x4000 } else { 0 };
            let (mirror, flip) = (head & 0x2000 == 0, head & 0x4000 != 0);
            let high = 1i32 << ((head >> 9) & 3);
            let mut x = i32::from(pos.wrapping_add(add_x) & 0x1FF);
            if x >= 320 {
                x -= 512;
            }
            let mut y = i32::from(head.wrapping_add(add_y) & 0x1FF);
            if y >= 256 {
                y -= 512;
            }
            for part in 0..high {
                let top = 240 - y - 16 * part - TOP as i32;
                let code = i32::from(number) + if flip { part } else { high - 1 - part };
                self.square(code, (x, top), (mirror, flip), value);
                if head & 0x0800 != 0 {
                    self.square(code - high, (x - 16, top), (mirror, flip), value);
                }
            }
        }
    }

    fn square(&mut self, code: i32, (x, y): (i32, i32), (mirror, flip): (bool, bool), value: u16) {
        let (w, h) = (SIZE.0 as i32, SIZE.1 as i32);
        if x <= -16 || x >= w || y <= -16 || y >= h {
            return;
        }
        let columns = (-x).max(0) as usize..16.min((w - x) as usize);
        for py in (-y).max(0) as usize..16.min((h - y) as usize) {
            let pens = self.sprites.row(code as usize, if flip { 15 - py } else { py });
            if is_empty(pens) {
                continue;
            }
            let start = (y + py as i32) * w + x;
            let line = &mut self.overlay[(start + columns.start as i32) as usize..];
            for (px, to) in columns.clone().zip(line) {
                let pen = pens[if mirror { 15 - px } else { px }];
                if pen != 0 && *to == 0 {
                    *to = value | u16::from(pen);
                }
            }
        }
    }

    fn render(&mut self, b: &Board, odd: bool, rgba: &mut [u8]) {
        self.overlay.fill(0);
        self.sprite_list(b, odd);
        let Some(palette) = b.palette.first_chunk::<0x800>() else { return };
        let out = rgba.as_chunks_mut::<4>().0.as_chunks_mut::<{ SIZE.0 }>().0;
        let mut line = [0u16; SIZE.0];
        for (y, (out, sprites)) in
            out.iter_mut().zip(self.overlay.as_chunks::<{ SIZE.0 }>().0).enumerate()
        {
            self.layer(b, 0, y, &mut line, true);
            self.layer(b, 1, y, &mut line, false);
            for ((to, &s), &under) in out.iter_mut().zip(sprites).zip(&line) {
                // A sprite behind the front layer shows where that layer has nothing.
                let pen = if s == 0 || s & 0x4000 & (under >> 1) != 0 { under } else { s };
                *to = palette[usize::from(pen & 0x7FF)];
            }
        }
    }
}

/// One of the boards.
struct EsdDriver {
    desc: &'static RomSetDesc,
    cpu: M68kCpu,
    board: Board,
    video: Video,
    clock: FrameClock,
    fb: Framebuffer,
    mixer: AudioMixer,
    frame: u64,
}

impl EsdDriver {
    fn read_controls(&mut self, input: &FrameInput) {
        let held = |on: bool, bits: u16| if on { bits } else { 0 };
        let stick = |pad: ArcadePad| {
            [
                ArcadePad::UP,
                ArcadePad::DOWN,
                ArcadePad::LEFT,
                ArcadePad::RIGHT,
                ArcadePad::BTN1,
                ArcadePad::BTN2,
                ArcadePad::BTN3,
            ]
            .iter()
            .take(4 + usize::from(self.desc.buttons))
            .enumerate()
            .fold(0u16, |held, (bit, &button)| held | (u16::from(pad.has(button)) << bit))
        };
        let [p1, p2] = [input.pads[0], input.pads[1]];
        let b = &mut self.board;
        b.sticks = !(stick(p1) | stick(p2) << 8);
        b.test = input.service_active || p1.has(ArcadePad::TEST);
        let mut system = held(p1.has(ArcadePad::COIN), 0x01)
            | held(p2.has(ArcadePad::COIN), 0x02)
            | held(p1.has(ArcadePad::START), 0x04)
            | held(p2.has(ArcadePad::START), 0x08);
        if b.spec.dips.is_none() {
            // Bit 7 rests low, as in MAME.
            system |= 0x80 | held(p1.has(ArcadePad::SERVICE), 0x10) | held(b.test, 0x40);
        }
        b.system = !system;
    }
}

impl ArcadeDriver for EsdDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let sound = if self.board.sound.is_some() { "Z80 + YM3812 + MSM6295" } else { "no sound" };
        format!("ESD 16-bit (MC68000 @ 16 MHz + {sound})")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        self.read_controls(input);
        // A frame starts at vertical blank, with its interrupt (`cab_board::frame`).
        let (start, end) = self.clock.bounds(self.cpu.cycles());
        if let Some(start) = start {
            self.board.irqs.raise_on(&mut self.cpu, 6, FrameClock::irq_at(start));
        }
        crate::trace::run_m68k(&mut self.cpu, &mut self.board, end, |_| true);

        self.mixer.begin_frame(self.clock.out_samples());
        if let Some(sound) = &mut self.board.sound {
            sound.run_to(end, self.board.clock);
            sound.mix(&mut self.mixer);
        }
        let _ = self.mixer.finish_frame(false);

        if render_video {
            self.video.render(&self.board, self.frame & 1 != 0, self.fb.rgba_mut());
        }
        self.frame += 1;
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        for words in [&mut b.ram, &mut b.extra, &mut b.vram, &mut b.palette_ram, &mut b.sprites] {
            words.fill(0);
        }
        b.palette.fill([0, 0, 0, 0xFF]);
        b.video = [0; 8];
        b.layer_colours = [0; 2];
        b.irqs = Irqs::default();
        b.eeprom.reset_bus();
        if let Some(sound) = &mut b.sound {
            sound.reset();
        }
        m68k::reset(&mut self.cpu, b);
        self.frame = 0;
        self.clock.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SIZE.0 as u32, height: SIZE.1 as u32, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.clock.set_speed(config.cpu_speed_percent);
        self.board.clock = self.clock.now();
        if let Some(dips) = &self.board.spec.dips {
            self.board.switches = dips.apply(config);
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ESD6", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            for words in [&mut b.ram, &mut b.extra, &mut b.vram, &mut b.palette_ram, &mut b.sprites]
            {
                let size = words.len();
                words.state(io);
                if io.loading() && words.len() != size {
                    words.resize(size, 0);
                    io.fail("an ESD board's RAM has another size");
                    return;
                }
            }
            b.video.state(io);
            b.layer_colours.state(io);
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            b.eeprom.state(io);
            if let Some(sound) = &mut b.sound {
                sound.state(io);
            }
            self.frame.state(io);
            self.clock.state(io);
            if io.loading() {
                b.layer_colours = b.layer_colours.map(|c| c & 3);
                for (to, &w) in b.palette.iter_mut().zip(&b.palette_ram) {
                    *to = rgb(w);
                }
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        self.board.spec.dips.is_none().then(|| &self.board.eeprom.data[..])
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.board.eeprom.load(data);
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.ram)
    }
}

/// Creates the board of `rom_set`.
///
/// # Errors
/// When a ROM region is missing or the set has no board here.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let desc = rom_set.desc;
    let spec = spec_for(desc.shortname)
        .or_else(|| spec_for(desc.parent?))
        .ok_or_else(|| format!("no ESD board for '{}'", desc.shortname))?;

    let gfx = rom_set.require_region("spr")?;
    let bits = gfx.len() * 8;
    let halves = [256, 0];
    let sprites = if spec.jumppop {
        let planes = [bits / 2 + 8, bits / 2, 8, 0];
        Tiles::new(gfx, bits / 2 / 512, &Layout { planes: &planes, halves, row: 16, stride: 512 })
    } else {
        let third = bits / 3;
        let planes = [third * 2, 0, 8, third, third + 8];
        Tiles::new(gfx, third / 512, &Layout { planes: &planes, halves, row: 16, stride: 512 })
    };
    let mut tiles = rom_set.require_region("bgs")?.to_vec();
    tiles.resize(tiles.len().next_power_of_two(), 0);

    let sound = if spec.silent {
        None
    } else {
        let clock = if spec.jumppop { 3_500_000 } else { 4_000_000 };
        let program = rom_set.require_region("audiocpu")?;
        Some(EsdSound::new(program, rom_set.require_region("oki")?, clock))
    };
    // Programming times as MAME has them, which are within the 93C46's data sheet.
    let mut eeprom = Eeprom93c46::new(true);
    if let Some(factory) = rom_set.region("eeprom") {
        eeprom.load(factory);
    }
    eeprom.set_timing(CLOCK * 1_750 / 1_000_000, CLOCK / 1_000, CLOCK * 8 / 1_000);

    let mut rom = rom_words(rom_set.require_region("maincpu")?);
    rom.resize(0x4_0000, 0);
    let mut driver = EsdDriver {
        desc,
        cpu: M68kCpu::new(),
        board: Board {
            spec,
            rom,
            ram: vec![0; spec.ram_words],
            extra: vec![0; spec.map.extra.1],
            vram: vec![0; 0x4000],
            palette_ram: vec![0; 0x800],
            palette: vec![[0, 0, 0, 0xFF]; 0x800],
            sprites: vec![0; 0x400],
            video: [0; 8],
            layer_colours: [0; 2],
            irqs: Irqs::default(),
            sound,
            eeprom,
            clock: CLOCK,
            switches: [0xFF; 2],
            sticks: 0xFFFF,
            system: 0xFFFF,
            test: false,
        },
        video: Video { tiles, sprites, overlay: vec![0; SIZE.0 * SIZE.1] },
        clock: FrameClock::new(CLOCK, 6_000),
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        frame: 0,
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
