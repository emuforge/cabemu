//! Konami's Run and Gun (Slam Dunk): a 68000, the K055673's sprites, a K053936 that turns the court and
//! a text plane of its own, for two players on one monitor or four on two.
//!
//! A port of MAME 0.289's `src/mame/konami/rungun.cpp` (BSD-3-Clause, R. Belmont).
//!
//! With two monitors the board draws each in every other frame, and a box behind it gives each
//! monitor its own. Here they stand side by side.

use cab_board::m68k::{self, Irqs};
use cab_gaelco::gaelco::common::{FrameClock, byte_lane, byte_of, merge, rom_words};
use cab_konami::konami::chips::k051316::{K053936, K053936DrawParams};
use cab_konami::konami::chips::k053246::{K053247, K053247Sprite, K055673Layout};
use cab_konami::konami::chips::misc::K053252;
use cab_konami::konami::chips::{GfxBank, KonamiPalFormat, KonamiPalette, KonamiSurface};
use cab_konami::konami::k052109::common::interleave_load64_word;
use cab_konami::konami::k056832::common::Er5911;
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus, Cpu};
use forge_state::{StateIo, Stateful};

use super::kit::{Frames, rams};
use super::konami_pcm::{Board as SoundBoard, KonamiPcm};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "rungun";

/// The 68000's clock in Hz, and its cycles a frame: 512 by 264 pixels at 8 MHz.
const CLOCK: u64 = 16_000_000;
const FRAME: u64 = 512 * 264 * 2;
/// Lines a frame, those of the vertical blank first, and a monitor's size.
const LINES: u32 = 264;
const BLANK: u32 = 40;
const SIZE: (usize, usize) = (416, 224);
/// Where the visible picture starts, as the program sets the K053252.
const ORIGIN: (i32, i32) = (72, 24);

/// The board behind the 68000's bus.
struct Board {
    rom: Vec<u16>,
    ram: Vec<u16>,
    /// What each of the two monitors has: colours, sprites, the court's map and the text.
    palettes: [KonamiPalette; 2],
    sprites: Vec<u16>,
    court: Vec<u16>,
    text: Vec<u16>,
    regs: [u16; 16],
    roz: K053936,
    objects: K053247,
    crt: K053252,
    eeprom: Er5911,
    sound: KonamiPcm,
    clock: u64,
    irqs: Irqs,
    /// The K053936's and the sprites' ROMs, which the self test reads.
    court_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    /// Frames counted as each vertical blank ends, and the cycle it started at.
    frame: u64,
    start: u64,
    pads: [u8; 4],
    system: u16,
    switches: u8,
}

impl Board {
    /// The monitor that the 68000 writes to.
    const fn bank(&self) -> usize {
        (self.regs[4] >> 7 & 1 ^ 1) as usize
    }

    const fn single(&self) -> bool {
        self.regs[4] & 0x1000 != 0
    }

    /// The monitor whose picture the board sends in this frame.
    const fn shown(&self) -> usize {
        if self.single() { 0 } else { (self.frame & 1) as usize }
    }

    fn line(&self, at: u64) -> i32 {
        let frame = FRAME * self.clock / CLOCK;
        let n = at.saturating_sub(self.start) * u64::from(LINES) / frame;
        ((n as i32) + ORIGIN.1 + SIZE.1 as i32) % LINES as i32
    }

    #[inline(always)]
    fn read(&mut self, addr: u32, at: u64) -> u16 {
        let addr = addr & 0xFF_FFFE;
        if addr < 0x30_0000 {
            return self.rom[addr as usize >> 1];
        }
        match self.ram.get((addr as usize).wrapping_sub(0x38_0000) >> 1) {
            Some(&w) => w,
            None => self.read_parts(addr, at),
        }
    }

    #[inline(never)]
    fn read_parts(&mut self, addr: u32, at: u64) -> u16 {
        let word = addr as usize >> 1;
        match addr >> 18 {
            0x0C if addr < 0x30_0800 => self.palettes[self.bank()].read_u16(word & 0x3FF),
            0x10 => {
                let bank = usize::from(self.regs[6] >> 4 & 15);
                let place = (bank * 0x2_0000 + (word & 0x1_FFFF)) & (self.court_rom.len() - 1);
                u16::from(self.court_rom[place])
            }
            0x12 => match word & 15 {
                0 => u16::from_be_bytes([self.pads[2], self.pads[0]]),
                1 => u16::from_be_bytes([self.pads[3], self.pads[1]]),
                2 => {
                    let field = self.single() || self.frame & 1 == 0;
                    self.system & 0xFDFF | u16::from(field) << 9
                }
                3 => {
                    let lines =
                        u16::from(self.eeprom.do_read()) | u16::from(self.eeprom.ready_read()) << 1;
                    self.regs[3] & 0xFF00 | u16::from(self.switches & 0xFC) | lines
                }
                n => self.regs[n],
            },
            0x13 => u16::from(self.crt.read(word & 15, self.line(at))),
            0x16 => {
                self.sound.run_to(at, self.clock);
                u16::from(self.sound.read(word & 15)) << 8
            }
            0x17 if addr & 0x10 == 0 => self.objects.k055673_rom_word_r(word & 7, &self.sprite_rom),
            0x18 => self.sprites[(self.bank() ^ 1) * 0x1000 + (word & 0xFFF)],
            0x1B => self.court[self.bank() * 0x8000 + (word & 0x7FFF)],
            0x1C => self.roz.linectrl_r(word & 0x3FF),
            0x1D => self.text[self.bank() * 0x1000 + (word & 0xFFF)],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let addr = addr & 0xFF_FFFE;
        match self.ram.get_mut((addr as usize).wrapping_sub(0x38_0000) >> 1) {
            Some(w) => merge(w, val, mask),
            None => self.write_parts(addr, val, mask, at),
        }
    }

    #[inline(never)]
    fn write_parts(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let word = addr as usize >> 1;
        let bank = self.bank();
        match addr >> 18 {
            0x0C if addr < 0x30_0800 => self.palettes[bank].write_u16(word & 0x3FF, val, mask),
            0x12 => self.write_reg(word & 15, val, mask),
            0x13 if mask & 0xFF != 0 => self.crt.write(word & 15, val as u8),
            0x15 if mask & 0xFF00 != 0 => {
                self.sound.run_to(at, self.clock);
                self.sound.interrupt();
            }
            0x16 if mask & 0xFF00 != 0 => {
                self.sound.run_to(at, self.clock);
                self.sound.write(word & 15, (val >> 8) as u8);
            }
            0x17 if addr & 0x10 != 0 => self.objects.k055673_reg_w(word & 7, val, mask),
            0x18 => merge(&mut self.sprites[(bank ^ 1) * 0x1000 + (word & 0xFFF)], val, mask),
            0x19 => {
                for (byte, lane) in [(0, 0xFF00), (1, 0x00FF)] {
                    if mask & lane != 0 {
                        let val = val.to_be_bytes()[byte];
                        self.objects.k053246_w((addr as usize & 6) + byte, val);
                    }
                }
            }
            0x1A => self.roz.ctrl_w(word & 15, val, mask),
            0x1B => merge(&mut self.court[bank * 0x8000 + (word & 0x7FFF)], val, mask),
            0x1C => self.roz.linectrl_w(word & 0x3FF, val, mask),
            0x1D => merge(&mut self.text[bank * 0x1000 + (word & 0xFFF)], val, mask),
            _ => {}
        }
    }

    fn write_reg(&mut self, reg: usize, val: u16, mask: u16) {
        merge(&mut self.regs[reg], val, mask);
        match reg {
            4 => {
                if mask & 0xFF != 0 {
                    self.eeprom.write_lines(val & 2 != 0, val & 4 != 0, val & 1 != 0);
                }
                if mask & 0xFF00 != 0 && val & 0x400 == 0 {
                    self.irqs.clear(5);
                }
            }
            6 => self.objects.set_objcha(val & 4 != 0),
            _ => {}
        }
    }

    /// Vertical blank: the sprites of the picture that has ended go to the K055673.
    fn copy_sprites(&mut self) {
        let from = if self.single() { 1 } else { self.shown() };
        self.objects.ram.copy_from_slice(&self.sprites[from * 0x1000..][..0x800]);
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

    /// The line stays low until the program switches the interrupt off.
    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        None
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        addr & 0xFF_FFE0 == 0x48_0000
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        let addr = addr & 0xFF_FFFF;
        addr < 0x30_0000 || addr.wrapping_sub(0x38_0000) < 0x2_0000
    }
}

/// The decoded tiles.
struct Graphics {
    court: GfxBank,
    sprites: GfxBank,
    text: GfxBank,
}

/// The board.
struct RunGunDriver {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    graphics: Graphics,
    clock: Frames,
    surface: KonamiSurface,
    /// Both monitors, when the set has two.
    both: Option<Framebuffer>,
    mixer: AudioMixer,
}

impl RunGunDriver {
    fn render(&mut self) {
        let b = &self.board;
        let shown = b.shown();
        let palette = &b.palettes[shown];
        self.surface.clear([0, 0, 0, 0xFF]);
        let sprites_first = b.regs[4] & 0x4000 != 0;
        for court in [!sprites_first, sprites_first] {
            if court {
                let map = &b.court[shown * 0x8000..][..0x8000];
                let params = K053936DrawParams {
                    clip: self.surface.full_clip(),
                    map_w: 2048,
                    map_h: 2048,
                    map_clip: None,
                    opaque: false,
                    prio_val: 0,
                    prio_mask: 0xFF,
                    alpha: 255,
                    additive: false,
                };
                let tile = |x: usize, y: usize| {
                    let place = (y * 128 + x) * 2;
                    let [colour, code] = [map[place], map[place + 1]];
                    let base = 0x100 + usize::from(colour & 15) * 16;
                    (usize::from(code & 0x3FFF), base, code & 0x4000 != 0, code & 0x8000 != 0)
                };
                b.roz.zoom_draw_tiled(
                    &mut self.surface,
                    &self.graphics.court,
                    palette,
                    params,
                    tile,
                );
            } else {
                b.objects.draw_sprites(
                    &mut self.surface,
                    &self.graphics.sprites,
                    palette,
                    |code, attr, _| {
                        let shadow = u8::from(attr & 0x0C00 != 0);
                        K053247Sprite::normal(code, 0x20 | usize::from(attr & 0x1F), 0, shadow)
                    },
                );
            }
        }
        draw_text(
            &mut self.surface.fb,
            &b.text[shown * 0x1000..][..0x1000],
            &self.graphics.text,
            palette,
        );
        if let Some(both) = &mut self.both {
            let from = self.surface.fb.rgba().as_chunks::<{ SIZE.0 * 4 }>().0;
            let to = both.rgba_mut().as_chunks_mut::<{ SIZE.0 * 4 }>().0;
            for (line, from) in from.iter().enumerate() {
                to[line * 2 + shown].copy_from_slice(from);
                if b.single() {
                    to[line * 2 + 1].as_chunks_mut::<4>().0.fill([0, 0, 0, 0xFF]);
                }
            }
        }
    }
}

/// The text plane of 64 by 32 tiles, which does not scroll.
fn draw_text(fb: &mut Framebuffer, map: &[u16], tiles: &GfxBank, palette: &KonamiPalette) {
    let left = ORIGIN.0 as usize / 8;
    for (y, line) in fb.rgba_mut().as_chunks_mut::<{ SIZE.0 * 4 }>().0.iter_mut().enumerate() {
        let y = y + ORIGIN.1 as usize;
        let row = &map[(y / 8) * 128..][..128];
        for (column, pixels) in line.as_chunks_mut::<32>().0.iter_mut().enumerate() {
            let cell = (left + column) * 2;
            // Each word is two bytes, the low one first, of which the chip takes every second.
            let [head, code] = [row[cell], row[cell + 1]];
            let code = usize::from(head & 0x0F) << 8 | usize::from(code & 0xFF);
            let tile = tiles.tile(code);
            let Some(pens) = tile.get((y & 7) * 8..).and_then(|t| t.first_chunk::<8>()) else {
                return;
            };
            if u64::from_ne_bytes(*pens) == 0 {
                continue;
            }
            let Some(colours) = palette.bank16(usize::from(head >> 4 & 15) * 16) else { return };
            for (to, &pen) in pixels.as_chunks_mut::<4>().0.iter_mut().zip(pens) {
                if pen != 0 {
                    *to = colours[usize::from(pen & 15)];
                }
            }
        }
    }
}

impl ArcadeDriver for RunGunDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami Run and Gun (MC68000 @ 16 MHz + Z80 + 2x K054539)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        const KEYS: [u16; 8] = [
            ArcadePad::LEFT,
            ArcadePad::RIGHT,
            ArcadePad::UP,
            ArcadePad::DOWN,
            ArcadePad::BTN1,
            ArcadePad::BTN2,
            ArcadePad::BTN3,
            ArcadePad::START,
        ];
        let b = &mut self.board;
        let mut system = 0x0CFF;
        for (p, pad) in input.pads.iter().enumerate() {
            b.pads[p] = KEYS.iter().enumerate().fold(0xFF, |held, (bit, &key)| {
                if pad.has(key) { held & !(1 << bit) } else { held }
            });
            system &= !(u16::from(pad.has(ArcadePad::COIN)) << p);
            system &= !(u16::from(pad.has(ArcadePad::SERVICE)) << (p + 4));
        }
        b.system = system;
        let switches = b.switches;
        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            b.switches &= !8;
        }

        // A frame starts at vertical blank, as the picture ends.
        let (start, end) = self.clock.bounds(self.cpu.cycles());
        let first = start.unwrap_or(0);
        b.start = first;
        if start.is_some() {
            b.copy_sprites();
            if b.regs[4] & 0x400 != 0 {
                b.irqs.raise_on(&mut self.cpu, 5, FrameClock::irq_at(first));
            }
        }
        let blank = self.clock.line(first, BLANK, LINES);
        crate::trace::run_m68k(&mut self.cpu, &mut self.board, blank, |_| true);
        self.board.frame += 1;
        crate::trace::run_m68k(&mut self.cpu, &mut self.board, end, |_| true);

        let b = &mut self.board;
        b.switches = switches;
        self.mixer.begin_frame(self.clock.out_samples());
        b.sound.run_to(end, b.clock);
        let on = b.regs[6] & 8 != 0;
        b.sound.mix(&mut self.mixer, on);
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        for words in [&mut b.ram, &mut b.sprites, &mut b.court, &mut b.text] {
            words.fill(0);
        }
        b.palettes.iter_mut().for_each(KonamiPalette::reset);
        b.regs = [0; 16];
        b.roz.reset();
        b.objects.reset();
        b.crt.reset();
        b.eeprom.reset_bus();
        b.sound.reset();
        b.irqs = Irqs::default();
        (b.frame, b.start) = (0, 0);
        m68k::reset(&mut self.cpu, b);
        self.clock.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        let (fb, width) = match &self.both {
            Some(both) => (both, SIZE.0 * 2),
            None => (&self.surface.fb, SIZE.0),
        };
        VideoFrame { width: width as u32, height: SIZE.1 as u32, rgba: fb.rgba() }
    }

    fn monitors(&self) -> (u32, u32) {
        (if self.both.is_some() { 2 } else { 1 }, 1)
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.clock.set_speed(config.cpu_speed_percent);
        self.board.clock = self.clock.clock();
        // Stereo, and one monitor for two players or two for four.
        let idle = if self.both.is_some() { 0xBC } else { 0x8C };
        self.board.switches = if config.dip_a != 0 { config.dip_a } else { idle };
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"RNGN", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            let parts = &mut [&mut b.ram, &mut b.sprites, &mut b.court, &mut b.text];
            if !rams(io, parts) {
                return;
            }
            for palette in &mut b.palettes {
                palette.state(io);
            }
            b.regs.state(io);
            b.roz.state(io);
            b.objects.state(io);
            b.crt.state(io);
            b.eeprom.state(io);
            b.sound.state(io);
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            b.frame.state(io);
            self.clock.state(io);
            // A monitor shows its last picture until its next one.
            if let Some(both) = &mut self.both {
                io.bytes(both.rgba_mut());
            }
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
    let region = |name: &str| rom_set.require_region(name);
    let mut rom = rom_words(region("maincpu")?);
    // Each data ROM's first half is at 200000 and its second at 100000.
    rom.resize(0x18_0000, 0);
    let (low, high) = rom.split_at_mut(0x10_0000);
    low[0x8_0000..].swap_with_slice(high);
    let sprite_rom = interleave_load64_word(region("k055673")?);
    let mut court_rom = region("gfx1")?.to_vec();
    court_rom.resize(court_rom.len().next_power_of_two(), 0);
    let graphics = Graphics {
        court: GfxBank::decode_layout(
            &court_rom,
            16,
            16,
            &[0, 1, 2, 3],
            &std::array::from_fn::<usize, 16, _>(|x| x * 4),
            &std::array::from_fn::<usize, 16, _>(|y| y * 64),
            1024,
        ),
        sprites: GfxBank::decode_k055673(&sprite_rom, K055673Layout::Rng4Bpp),
        text: GfxBank::decode_packed_4bpp_8x8(region("gfx3")?),
    };
    let mut eeprom = Er5911::new();
    if let Some(factory) = rom_set.region("eeprom") {
        eeprom.load(factory);
    }
    let dual = rom_set.desc.screen.width as usize == SIZE.0 * 2;
    let palette = || KonamiPalette::new(0x400, KonamiPalFormat::Xbgr555Be);
    let mut driver = RunGunDriver {
        desc: rom_set.desc,
        cpu: Cpu::new(),
        board: Board {
            rom,
            ram: vec![0; 0x1_0000],
            palettes: [palette(), palette()],
            sprites: vec![0; 0x2000],
            court: vec![0; 0x1_0000],
            text: vec![0; 0x2000],
            regs: [0; 16],
            roz: K053936::new(34, 9),
            objects: K053247::new(4, -8, 15),
            crt: K053252::new(),
            eeprom,
            sound: KonamiPcm::new(SoundBoard::RunAndGun, region("soundcpu")?, region("k054539")?),
            clock: CLOCK,
            irqs: Irqs::default(),
            court_rom,
            sprite_rom,
            frame: 0,
            start: 0,
            pads: [0xFF; 4],
            system: 0x0CFF,
            switches: 0x8C,
        },
        graphics,
        clock: Frames::new(CLOCK, FRAME),
        surface: KonamiSurface::new(SIZE.0 as u32, SIZE.1 as u32, ORIGIN.0, ORIGIN.1),
        both: dual.then(|| Framebuffer::new(SIZE.0 as u32 * 2, SIZE.1 as u32)),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
