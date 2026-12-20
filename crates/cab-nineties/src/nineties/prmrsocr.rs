//! Konami's Premier Soccer: a 68000 with the K052109's three layers, the K053245's sprites and a K053936
//! that turns the field, ordered by a K053251.
//!
//! A port of the board's part of MAME 0.289's `src/mame/konami/tmnt2.cpp` (BSD-3-Clause, Nicola
//! Salmoria).

use cab_board::m68k::{self, Irqs};
use cab_gaelco::gaelco::common::{FrameClock, byte_lane, byte_of, merge, rom_words};
use cab_konami::konami::chips::k051316::{K053936, K053936DrawParams};
use cab_konami::konami::chips::k052109::{K052109, K052109Tile};
use cab_konami::konami::chips::k053244::{K053244, K053244Sprite};
use cab_konami::konami::chips::misc::K053251;
use cab_konami::konami::chips::{GfxBank, KonamiPalFormat, KonamiPalette, KonamiSurface};
use cab_konami::konami::k052109::common::{k053251_sort_3, k053251_sprite_mask, new_k052109};
use cab_konami::konami::k056832::common::Er5911;
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus, Cpu};
use forge_state::{StateIo, Stateful};

use super::kit::{Frames, rams};
use super::konami_pcm::{Board as SoundBoard, KonamiPcm};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "prmrsocr";

/// The 68000's clock in Hz, and its cycles a frame: 384 by 264 pixels at 6 MHz.
const CLOCK: u64 = 16_000_000;
const FRAME: u64 = 384 * 264 * 16 / 6;
const SIZE: (u32, u32) = (288, 224);

/// The board behind the 68000's bus.
struct Board {
    rom: Vec<u16>,
    ram: Vec<u16>,
    /// The sprites' 16 KiB, of which the K053245 sees an eighth.
    scattered: Vec<u16>,
    palette: KonamiPalette,
    tiles: K052109,
    sprites: K053244,
    field: K053936,
    order: K053251,
    eeprom: Er5911,
    sound: KonamiPcm,
    clock: u64,
    irqs: Irqs,
    tile_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    field_rom: Vec<u8>,
    field_map: Vec<u8>,
    /// Bit 6 chooses the sprites' ROM bank, bit 7 what the self test reads of the field's ROMs.
    control: u8,
    /// Colours of the three layers and of the sprites, as the K053251 gives them.
    colours: [usize; 4],
    ports: [u16; 2],
}

/// A tile of the K052109 in layer `layer`.
fn tile(colours: &[usize; 4], layer: usize, bank: u8, code: usize, attr: u8) -> K052109Tile {
    let a = usize::from(attr);
    K052109Tile {
        code: code | (a & 3) << 8 | (a & 0x10) << 6 | (a & 0x0C) << 9 | usize::from(bank) << 13,
        color: colours[layer] + (a >> 5),
        flip_x: false,
        category: 0,
    }
}

/// Where a word of the sprites' RAM is in the K053245, which has no address lines 1, 5 and 6.
const fn gathered(word: usize) -> Option<usize> {
    if word & 0x31 == 0 { Some((word & 0x0E) >> 1 | (word & 0x1FC0) >> 3) } else { None }
}

impl Board {
    /// A byte of the K052109, whose address line 12 is not connected.
    const fn tile_place(addr: u32) -> usize {
        let word = addr as usize >> 1;
        ((word & 0x3000) >> 1 | word & 0x7FF) + if addr & 1 == 0 { 0 } else { 0x2000 }
    }

    #[inline(always)]
    fn read(&mut self, addr: u32, at: u64) -> u16 {
        let addr = addr & 0xFF_FFFE;
        if addr < 0x8_0000 {
            return self.rom[addr as usize >> 1];
        }
        match self.ram.get((addr as usize).wrapping_sub(0x10_0000) >> 1) {
            Some(&w) => w,
            None => self.read_parts(addr, at),
        }
    }

    #[inline(never)]
    fn read_parts(&mut self, addr: u32, at: u64) -> u16 {
        let word = addr as usize >> 1;
        match addr >> 12 {
            0x104..=0x107 => match gathered(word & 0x1FFF) {
                Some(place) => self.sprites.ram_word_r(place),
                None => self.scattered[word & 0x1FFF],
            },
            0x108 => self.palette.read_u16(word & 0x7FF),
            0x10C => self.field.linectrl_r(word & 0x7FF),
            0x114 => u16::from(self.sprites.reg_r(word & 15, &self.sprite_rom)),
            0x120 if addr & 2 == 0 => self.ports[0],
            0x120 => {
                let lines =
                    u16::from(self.eeprom.do_read()) | u16::from(self.eeprom.ready_read()) << 1;
                self.ports[1] & !0x300 | lines << 8
            }
            0x121 => {
                self.sound.run_to(at, self.clock);
                u16::from(self.sound.read(word & 15))
            }
            0x200..=0x207 => {
                let colours = self.colours;
                let read = |at: u32| {
                    self.tiles.read(Self::tile_place(at), &self.tile_rom, |l, b, c, a| {
                        tile(&colours, l, b, c, a)
                    })
                };
                u16::from_be_bytes([read(addr), read(addr + 1)])
            }
            0x300..=0x33F if self.control & 0x80 != 0 => u16::from(self.field_rom[word & 0x1_FFFF]),
            0x300..=0x33F => {
                let place = word & 0x1_FFFF;
                u16::from_be_bytes([self.field_map[place], self.field_map[place + 0x2_0000]])
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let addr = addr & 0xFF_FFFE;
        match self.ram.get_mut((addr as usize).wrapping_sub(0x10_0000) >> 1) {
            Some(w) => merge(w, val, mask),
            None => self.write_parts(addr, val, mask, at),
        }
    }

    #[inline(never)]
    fn write_parts(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let word = addr as usize >> 1;
        let [high, low] = val.to_be_bytes();
        let (has_high, has_low) = (mask & 0xFF00 != 0, mask & 0xFF != 0);
        match addr >> 12 {
            0x104..=0x107 => {
                merge(&mut self.scattered[word & 0x1FFF], val, mask);
                if let Some(place) = gathered(word & 0x1FFF) {
                    self.sprites.ram_word_w(place, val, mask);
                }
            }
            0x108 => self.palette.write_u16(word & 0x7FF, val, mask),
            0x10C => self.field.linectrl_w(word & 0x7FF, val, mask),
            0x110 => {
                let reg = word & 0x0E;
                if has_high {
                    self.sprites.reg_w(reg, high);
                }
                if has_low {
                    self.sprites.reg_w(reg + 1, low);
                }
            }
            0x114 if has_low => self.sprites.reg_w(word & 15, low),
            0x118 => self.field.ctrl_w(word & 15, val, mask),
            0x11C if has_high => self.order.write(word & 15, high),
            0x121 if has_low => {
                self.sound.run_to(at, self.clock);
                self.sound.write(word & 15, low);
            }
            0x122 => {
                if has_low {
                    self.control = low;
                    self.tiles.set_rmrd(low & 0x10 != 0);
                    self.sprites.set_rombank(usize::from(low >> 6 & 1) << 2);
                }
                if has_high {
                    self.eeprom.write_lines(high & 2 != 0, high & 4 != 0, high & 1 != 0);
                }
            }
            0x123 => {
                self.sound.run_to(at, self.clock);
                self.sound.interrupt();
            }
            0x200..=0x207 => {
                // Both strobes together reach only the even byte.
                let clear = if has_high {
                    self.tiles.write(Self::tile_place(addr), high).2
                } else {
                    self.tiles.write(Self::tile_place(addr + 1), low).2
                };
                if clear {
                    self.irqs.clear(5);
                }
            }
            _ => {}
        }
    }
}

impl Bus for Board {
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

    fn ipl(&mut self, at: u64) -> u8 {
        self.irqs.ipl(at.saturating_sub(4))
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.irqs.ipl(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.irqs.next(at)
    }

    /// The K052109 holds the line until the program switches its interrupt off.
    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        None
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        addr & 0xFF_8000 == 0x20_0000
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        let addr = addr & 0xFF_FFFF;
        addr < 0x8_0000 || addr.wrapping_sub(0x10_0000) < 0x4000
    }
}

/// The board.
struct SoccerDriver {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    tiles: GfxBank,
    sprites: GfxBank,
    field: GfxBank,
    clock: Frames,
    surface: KonamiSurface,
    mixer: AudioMixer,
}

impl SoccerDriver {
    fn render(&mut self) {
        const LAYERS: [usize; 3] = [K053251::CI2, K053251::CI3, K053251::CI4];
        let order = &self.board.order;
        let mut colours = [0; 4];
        for (to, chip) in colours.iter_mut().zip([LAYERS[0], LAYERS[1], LAYERS[2], K053251::CI1]) {
            *to = order.get_palette_index(chip);
        }
        // Why the second layer's colours are half a bank on is not known.
        colours[1] += 8;
        let (layers, priorities) = k053251_sort_3(LAYERS.map(|chip| order.get_priority(chip)));
        self.board.colours = colours;
        let b = &self.board;
        self.surface.clear(b.palette.get(order.get_palette_index(K053251::CI0) * 16));
        for (n, &layer) in layers.iter().enumerate() {
            b.tiles.draw_layer(
                &mut self.surface,
                layer,
                &self.tiles,
                &b.palette,
                false,
                None,
                1 << n,
                0xFF,
                |l, bank, code, attr| tile(&colours, l, bank, code, attr),
            );
            // The field is in front of the layers with a priority from 30 on.
            if priorities[n] >= 0x30 && priorities.get(n + 1).is_none_or(|&p| p < 0x30) {
                let params = K053936DrawParams {
                    clip: self.surface.full_clip(),
                    map_w: 512 * 16,
                    map_h: 256 * 16,
                    map_clip: None,
                    opaque: false,
                    prio_val: 1,
                    prio_mask: 0xFF,
                    alpha: 255,
                    additive: false,
                };
                let map = &b.field_map;
                let cell = |x: usize, y: usize| {
                    let place = y * 512 + x;
                    let code = usize::from(map[place]) << 8 | usize::from(map[place + 0x2_0000]);
                    (code & 0x1FFF, FIELD_COLOURS + (code >> 13) * 16, false, false)
                };
                b.field.zoom_draw_tiled(&mut self.surface, &self.field, &b.palette, params, cell);
            }
        }
        let bank = usize::from(b.control >> 6 & 1) << 14;
        b.sprites.draw_sprites(&mut self.surface, &self.sprites, &b.palette, |code, attr| {
            K053244Sprite {
                code: code | bank,
                color: colours[3] + usize::from(attr & 0x1F),
                prio_mask: k053251_sprite_mask(0x20 | (attr & 0x60) >> 2, priorities, true),
            }
        });
    }
}

/// Where the field's colours begin.
const FIELD_COLOURS: usize = 0x400;

impl ArcadeDriver for SoccerDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami Premier Soccer (MC68000 @ 16 MHz + Z80 + K054539)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        const KEYS: [(u16, u16); 9] = [
            (ArcadePad::LEFT, 0x01),
            (ArcadePad::RIGHT, 0x02),
            (ArcadePad::UP, 0x04),
            (ArcadePad::DOWN, 0x08),
            (ArcadePad::BTN1, 0x10),
            (ArcadePad::BTN2, 0x20),
            (ArcadePad::BTN3, 0x40),
            (ArcadePad::START, 0x80),
            (ArcadePad::COIN, 0x400),
        ];
        let b = &mut self.board;
        for (port, pad) in b.ports.iter_mut().zip(&input.pads) {
            *port = KEYS.iter().fold(
                0xFFFF,
                |held, &(key, bit)| {
                    if pad.has(key) { held & !bit } else { held }
                },
            );
        }
        // Stereo.
        b.ports[0] &= !0x1000;
        if input.pads[0].has(ArcadePad::SERVICE) {
            b.ports[0] &= !0x100;
        }
        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            b.ports[0] &= !0x200;
        }

        // A frame starts at vertical blank, as the picture ends.
        let (start, end) = self.clock.bounds(self.cpu.cycles());
        if let Some(start) = start
            && b.tiles.irq_enabled()
        {
            b.irqs.raise_on(&mut self.cpu, 5, FrameClock::irq_at(start));
        }
        crate::trace::run_m68k(&mut self.cpu, &mut self.board, end, |_| true);

        let b = &mut self.board;
        self.mixer.begin_frame(self.clock.out_samples());
        b.sound.run_to(end, b.clock);
        b.sound.mix(&mut self.mixer, true);
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        b.ram.fill(0);
        b.scattered.fill(0);
        b.palette.reset();
        b.tiles.reset();
        b.sprites.reset();
        b.field.reset();
        b.order.reset();
        b.eeprom.reset_bus();
        b.sound.reset();
        b.irqs = Irqs::default();
        (b.control, b.colours) = (0, [0; 4]);
        m68k::reset(&mut self.cpu, b);
        self.clock.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.clock.set_speed(config.cpu_speed_percent);
        self.board.clock = self.clock.clock();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PSOC", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            if !rams(io, &mut [&mut b.ram, &mut b.scattered]) {
                return;
            }
            b.palette.state(io);
            b.tiles.state(io);
            b.sprites.state(io);
            b.field.state(io);
            b.order.state(io);
            b.eeprom.state(io);
            b.sound.state(io);
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            b.control.state(io);
            for colour in &mut b.colours {
                let mut c = *colour as u16;
                c.state(io);
                *colour = usize::from(c);
            }
            self.clock.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.board.eeprom.data())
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
/// When a ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let region = |name: &str, size: usize| {
        let mut rom = rom_set.require_region(name)?.to_vec();
        rom.resize(size, 0);
        Ok::<_, String>(rom)
    };
    let tile_rom = region("k052109", 0x8_0000)?;
    let sprite_rom = region("k053245", 0x40_0000)?;
    let field_rom = region("zoom", 0x8_0000)?;
    let mut eeprom = Er5911::new();
    if let Some(factory) = rom_set.region("eeprom") {
        eeprom.load(factory);
    }
    let mut driver = SoccerDriver {
        desc: rom_set.desc,
        cpu: Cpu::new(),
        tiles: GfxBank::decode_k052109(&tile_rom),
        sprites: GfxBank::decode_k051960_or_244(&sprite_rom, true),
        field: GfxBank::decode_layout(
            &field_rom,
            16,
            16,
            &[0, 1, 2, 3],
            &std::array::from_fn::<usize, 16, _>(|x| (x ^ 1) * 4),
            &std::array::from_fn::<usize, 16, _>(|y| y * 64),
            1024,
        ),
        board: Board {
            rom: rom_words(&region("maincpu", 0x8_0000)?),
            ram: vec![0; 0x2000],
            scattered: vec![0; 0x2000],
            palette: KonamiPalette::new(0x800, KonamiPalFormat::Xbgr555Be),
            tiles: new_k052109(),
            sprites: K053244::new(0, 0),
            field: K053936::new(-11, 1),
            order: K053251::new(),
            eeprom,
            sound: KonamiPcm::new(
                SoundBoard::PremierSoccer,
                rom_set.require_region("audiocpu")?,
                rom_set.require_region("k054539")?,
            ),
            clock: CLOCK,
            irqs: Irqs::default(),
            tile_rom,
            sprite_rom,
            field_rom,
            field_map: region("zoomtmap", 0x4_0000)?,
            control: 0,
            colours: [0; 4],
            ports: [0xFFFF; 2],
        },
        clock: Frames::new(CLOCK, FRAME),
        surface: KonamiSurface::new(SIZE.0, SIZE.1, 16, 16),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
