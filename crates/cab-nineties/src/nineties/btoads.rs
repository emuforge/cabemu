//! Rare's Battletoads board: a TMS34020, two background planes, a plane of sprites that the TMS34020
//! draws through its video RAM's shift registers, and a Z80 with a BSMT2000.
//!
//! A port of MAME 0.289's `src/mame/rare/btoads.cpp` (BSD-3-Clause, Aaron Giles).

use cab_midway::midway::artmagic::Tlc34076;
use cab_midway::midway::dma2::{
    TmsDisplayParams, tms_begin_scanline, tms_display_params, tms_end_scanline, tms_run,
};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_tms34010::{Bus as TmsBus, Tms34010};

use super::btoads_sound::SoundBoard;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "btoads";

/// Size of the picture.
const SIZE: (usize, usize) = (512, 224);
/// Lines a frame, and the first line of vertical blank, with which a frame here starts.
const LINES: u16 = 257;
const VBLANK: u16 = 248;
/// The TMS34020's cycles a line: 640 pixels at 10 MHz, at 8 MHz.
const LINE_CYCLES: u32 = 512;
/// The board's time is counted in ticks of 24 MHz, the sound's crystal.
const TICKS: u64 = 24_000_000;
const LINE_TICKS: u64 = 64 * TICKS / 1_000_000;
/// Cycles that the TMS34020 runs before the sound board catches up while the two talk to each other,
/// and for how many lines after a latch was used they may still.
const SLICE: u32 = 32;
const TALK: u16 = 4;

/// 16-bit words of work RAM, of each sprite page and background, and of the sprites' own RAM.
const RAM: usize = 0x4_0000;
const PLANE: usize = 0x4_0000;
const SPRITE_RAM: usize = 0x8_0000;
/// The cells of a background's words that exist: 256 a line, the lines 1,024 apart.
const BG_CELLS: usize = 0x3_FCFF;

/// The shift registers and the sprite that is being drawn through them.
struct Sprites {
    /// The video RAM's serial registers.
    shift: Box<[u16; 0x200]>,
    /// Registers: the horizontal steps and the sprite's shape, 32 bits each.
    scale: [u32; 8],
    control: u32,
    /// Where the next pixel comes from, in quarters of a word, and goes to.
    source: u16,
    dest_row: usize,
    dest: u16,
}

/// The board behind the TMS34020's bus.
struct Board {
    rom: Vec<u16>,
    ram: Vec<u16>,
    nvram: Vec<u8>,
    /// The two sprite pages, a pixel a byte.
    pages: [Vec<u8>; 2],
    sprite_ram: Vec<u16>,
    backgrounds: [Vec<u16>; 2],
    sprites: Sprites,
    dac: Tlc34076,
    /// Bits 15..8 of the display register: bit 7 chooses the page that is drawn in, bits 1..0 the
    /// order of the planes.
    display: u8,
    misc: u16,
    scroll: [[u8; 2]; 2],
    sound: SoundBoard,
    /// The sound board's time now.
    now: u64,
    /// Lines for which the two processors run in short turns.
    talk: u16,
    pads: [u8; 3],
    test: bool,
    switches: u8,
}

impl Board {
    fn drawn(&self) -> usize {
        usize::from(self.display >> 7)
    }

    #[cold]
    fn read_port(&mut self, addr: u32) -> u16 {
        let low = addr & 0x10 == 0;
        match addr & 0x780 {
            at @ (0 | 0x80 | 0x100) if low => 0xFF00 | u16::from(self.pads[(at >> 7) as usize]),
            0x200 if low => {
                self.talk = TALK;
                self.sound.run_to(self.now);
                0xFF7C
                    | u16::from(self.sound.answered())
                    | u16::from(!self.test) << 1
                    | u16::from(self.sound.waiting()) << 7
            }
            0x280 if low => 0xFF00 | u16::from(self.switches),
            0x300 if low => u16::from(self.dac.read((addr >> 5 & 3) as usize)),
            0x380 => {
                self.talk = TALK;
                self.sound.run_to(self.now);
                u16::from(self.sound.take_answer())
            }
            0x400.. | 0x300 => 0,
            _ => 0xFFFF,
        }
    }

    #[cold]
    fn write_port(&mut self, addr: u32, val: u16) {
        let high = addr & 0x10 != 0;
        let half = |word: &mut u32| {
            *word = if high {
                *word & 0xFFFF | u32::from(val) << 16
            } else {
                *word & 0xFFFF_0000 | u32::from(val)
            };
        };
        match addr & 0x780 {
            0 | 0x80 => half(&mut self.sprites.scale[(addr >> 5 & 7) as usize]),
            0x100 => half(&mut self.sprites.control),
            0x180 => self.display = (val >> 8) as u8,
            at @ (0x200 | 0x280) => {
                self.scroll[(at >> 7 & 1) as usize] = [val as u8, (val >> 8) as u8];
            }
            0x300 if !high => self.dac.write((addr >> 5 & 3) as usize, val as u8),
            0x380 => {
                self.talk = TALK;
                self.sound.run_to(self.now);
                self.sound.send(val as u8);
            }
            0x400 => {
                self.misc = val;
                self.sound.run_to(self.now);
                self.sound.hold(val & 8 == 0);
            }
            _ => {}
        }
    }

    /// Draws the pixels of the shift register as one line of a sprite.
    fn draw_line(&mut self) {
        let s = &mut self.sprites;
        let flip = if s.control >> 10 & 1 != 0 { 0xFFFF } else { 0 };
        let width = (!s.control & 0x1FF) as i32 + 2;
        let colour = (!s.control >> 8) as u8 & 0xF0;
        let shadow = self.misc & 0x10 != 0;
        let step = |scale: u32| 0x100 - (scale & 0xFFFF) as i32;
        let (source_step, dest_step) = (step(s.scale[0]), step(s.scale[4]));
        let mut from = i32::from(s.source) << 8;
        let mut to = i32::from(s.dest) << 8;
        let end = from + (width << 8);
        let page = &mut self.pages[usize::from(self.display >> 7)];
        // A source step of 0 or less would never end.
        if source_step > 0 {
            let line = &mut page[s.dest_row..];
            while from < end {
                let word = s.shift[(from >> 10) as usize & 0x1FF];
                if word != 0 {
                    let pen = (word >> ((from ^ flip) >> 6 & 0x0C)) as u8 & 0x0F;
                    if pen != 0 {
                        let at = (to >> 8) as usize & 0x1FF;
                        if let Some(pixel) = line.get_mut(at) {
                            *pixel = if shadow { colour } else { pen | colour };
                        }
                    }
                }
                from += source_step;
                to += dest_step;
            }
        }
        s.source = s.source.wrapping_add(width as u16);
        s.dest = (to >> 8) as u16;
    }
}

impl TmsBus for Board {
    #[inline(always)]
    fn has_pure_reads(&self) -> bool {
        true
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        !(0x40_0000..0xFC00_0000).contains(&addr)
    }

    #[inline(always)]
    fn read_u16(&mut self, addr: u32) -> u16 {
        let word = (addr >> 4) as usize;
        if addr >= 0xFC00_0000 {
            return self.rom[word & (self.rom.len() - 1)];
        }
        if addr < 0x40_0000 {
            return self.ram[word & (RAM - 1)];
        }
        self.read_other(addr, word)
    }

    #[inline(always)]
    fn write_u16(&mut self, addr: u32, val: u16) {
        let word = (addr >> 4) as usize;
        if addr < 0x40_0000 {
            self.ram[word & (RAM - 1)] = val;
            return;
        }
        self.write_other(addr, word, val);
    }

    fn shiftreg_read(&mut self, addr: u32) -> bool {
        let addr = addr & !0x4000_0000;
        match addr >> 26 {
            0x28 => {
                let page = &self.pages[self.drawn() ^ 1];
                // The game reads from any quarter of a row, having cleared that quarter.
                let at = (addr & 0x3F_FFFF) as usize >> 4;
                for (word, two) in
                    self.sprites.shift.iter_mut().zip(page[at..].as_chunks::<2>().0).take(0x100)
                {
                    *word = u16::from_le_bytes(*two);
                }
            }
            0x29 => {
                self.sprites.dest_row = (addr & 0x3F_C000) as usize >> 4;
                self.sprites.dest = ((addr & 0x3FFF) >> 5) as u16;
            }
            0x2A => {
                let at = (addr & 0x7F_C000) as usize >> 4 & !0x1FF;
                self.sprites.shift.copy_from_slice(&self.sprite_ram[at..at + 0x200]);
                self.sprites.source = ((addr & 0x3FFF) >> 3) as u16;
            }
            _ => return false,
        }
        true
    }

    fn shiftreg_write(&mut self, addr: u32) -> bool {
        let addr = addr & !0x4000_0000;
        match addr >> 26 {
            0x28 => {
                let shown = self.drawn() ^ 1;
                let at = (addr & 0x3F_C000) as usize >> 4;
                let page = self.pages[shown][at..].as_chunks_mut::<2>().0;
                for (two, word) in page.iter_mut().zip(self.sprites.shift.iter()).take(0x100) {
                    *two = word.to_le_bytes();
                }
            }
            0x2A => {
                let at = (addr & 0x7F_C000) as usize >> 4 & !0x1FF;
                self.sprite_ram[at..at + 0x200].copy_from_slice(&self.sprites.shift[..]);
            }
            0x2B => self.draw_line(),
            // Nothing takes these.
            0x29 => {}
            _ => return false,
        }
        true
    }
}

impl Board {
    #[inline(never)]
    fn read_other(&mut self, addr: u32, word: usize) -> u16 {
        match addr >> 24 {
            0xA0 | 0xA4 if addr & 0xC0_0000 == 0 => {
                let drawn = addr >> 24 == 0xA4;
                u16::from(self.pages[self.drawn() ^ usize::from(!drawn)][word & (PLANE - 1)])
            }
            0xA8 if addr & 0x80_0000 == 0 => self.sprite_ram[word & (SPRITE_RAM - 1)],
            at @ (0xB0 | 0xB4) if addr & 0xC0_0000 == 0 => {
                self.backgrounds[usize::from(at == 0xB4)][word & BG_CELLS]
            }
            0x20 if addr & 0xFF_F800 == 0 => self.read_port(addr),
            0x60 if addr & 0x10 == 0 && addr < 0x6004_0000 => {
                u16::from(self.nvram[word >> 1 & 0x1FFF])
            }
            _ => 0,
        }
    }

    #[inline(never)]
    fn write_other(&mut self, addr: u32, word: usize, val: u16) {
        match addr >> 24 {
            0xA0 | 0xA4 if addr & 0xC0_0000 == 0 => {
                let drawn = addr >> 24 == 0xA4;
                let page = self.drawn() ^ usize::from(!drawn);
                self.pages[page][word & (PLANE - 1)] = val as u8;
            }
            0xA8 if addr & 0x80_0000 == 0 => self.sprite_ram[word & (SPRITE_RAM - 1)] = val,
            at @ (0xB0 | 0xB4) if addr & 0xC0_0000 == 0 => {
                self.backgrounds[usize::from(at == 0xB4)][word & BG_CELLS] = val;
            }
            0x20 if addr & 0xFF_F800 == 0 => self.write_port(addr, val),
            0x60 if addr & 0x10 == 0 && addr < 0x6004_0000 => {
                self.nvram[word >> 1 & 0x1FFF] = val as u8;
            }
            _ => {}
        }
    }

    /// One line of the picture. A word of a background is two pixels, and a sprite's pixel is two wide.
    fn render_line(&self, params: &TmsDisplayParams, scroll: [[u8; 2]; 2], out: &mut [[u8; 4]]) {
        let start = (usize::from(params.rowaddr) << 16 | usize::from(params.coladdr)) >> 4;
        let row = |y: u8| {
            let at = (start + (usize::from(y) << 10)) & 0x3_FC00;
            at..at + 0x100
        };
        let back = &self.backgrounds[0][row(scroll[0][1])];
        let front = &self.backgrounds[1][row(scroll[1][1])];
        let sprites = &self.pages[self.drawn() ^ 1][row(0)];
        let colours = self.dac.colours();
        let order = self.display & 3;
        let width = (params.hsblnk.saturating_sub(params.heblnk) / 2).min(out.len() / 2);
        let words = out[..width * 2].as_chunks_mut::<2>().0;
        for (x, two) in words.iter_mut().enumerate() {
            let x = x + start;
            let s = sprites[x & 0xFF];
            let b = back[(x + usize::from(scroll[0][0])) & 0xFF].to_le_bytes();
            let f = front[(x + usize::from(scroll[1][0])) & 0xFF].to_le_bytes();
            for (to, (b, f)) in two.iter_mut().zip(b.into_iter().zip(f)) {
                let under = if f != 0 { f } else { b };
                let pen = match order {
                    // A sprite's pen below 80 is in front of everything, but in the order 3.
                    0 | 1 if s != 0 && s & 0x80 == 0 => s,
                    0 if f & 0x80 != 0 => f,
                    1 if b != 0 => b,
                    1 if f & 0x80 != 0 => f,
                    1 if s != 0 => s,
                    1 => f,
                    0 | 2 if s != 0 => s,
                    0 | 2 => under,
                    _ if f & 0x80 != 0 => f,
                    _ if s & 0x80 != 0 => s,
                    _ if f != 0 => f,
                    _ if s != 0 => s,
                    _ => b,
                };
                *to = colours[usize::from(pen)];
            }
        }
        out[width * 2..].fill([0, 0, 0, 0xFF]);
    }
}

/// The board.
struct BtoadsDriver {
    desc: &'static RomSetDesc,
    cpu: Tms34010,
    board: Board,
    speed: u32,
    /// Cycles the TMS34020 ran past the end of its line.
    ahead: u32,
    /// What is left of a frame's samples, in ticks times the sample rate.
    samples: u64,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl ArcadeDriver for BtoadsDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Rare Battletoads (TMS34020 @ 32 MHz + Z80 + BSMT2000)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        const KEYS: [u16; 8] = [
            ArcadePad::UP,
            ArcadePad::RIGHT,
            ArcadePad::DOWN,
            ArcadePad::LEFT,
            ArcadePad::BTN1,
            ArcadePad::BTN2,
            ArcadePad::COIN,
            ArcadePad::START,
        ];
        for (port, pad) in self.board.pads.iter_mut().zip(&input.pads) {
            *port = KEYS
                .iter()
                .enumerate()
                .fold(0xFF, |p, (bit, &k)| if pad.has(k) { p & !(1 << bit) } else { p });
        }
        self.board.test = input.service_active || input.pads[0].has(ArcadePad::TEST);
        self.board.sound.set_render(render_audio);

        let cycles = (LINE_CYCLES * self.speed / 100).max(1);
        for n in 0..LINES {
            let line = (VBLANK + n) % LINES;
            tms_begin_scanline(&mut self.cpu, line);
            let params = tms_display_params(&self.cpu, 1);
            let scroll = self.board.scroll;
            let start = self.board.now;
            let mut done = self.ahead;
            while done < cycles {
                let slice = if self.board.talk > 0 { SLICE } else { cycles };
                done +=
                    tms_run("maincpu", &mut self.cpu, &mut self.board, slice.min(cycles - done));
                self.board.now =
                    start + LINE_TICKS * u64::from(done.min(cycles)) / u64::from(cycles);
            }
            self.ahead = done - cycles;
            self.board.talk = self.board.talk.saturating_sub(1);
            self.board.now = start + LINE_TICKS;
            self.board.sound.run_to(self.board.now);

            if render_video && (params.veblnk..params.vsblnk).contains(&line) {
                let y = usize::from(line - params.veblnk);
                let rows = self.fb.rgba_mut().as_chunks_mut::<4>().0;
                if let Some(row) = rows.as_chunks_mut::<{ SIZE.0 }>().0.get_mut(y) {
                    if params.enabled {
                        self.board.render_line(&params, scroll, row);
                    } else {
                        row.fill([0, 0, 0, 0xFF]);
                    }
                }
            }
            tms_end_scanline(&mut self.cpu, line);
        }

        let due = u64::from(LINES) * LINE_TICKS * u64::from(DEFAULT_SAMPLE_RATE) + self.samples;
        self.samples = due % TICKS;
        self.mixer.begin_frame((due / TICKS) as usize);
        self.board.sound.mix(&mut self.mixer);
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        b.ram.fill(0);
        b.pages.iter_mut().for_each(|p| p.fill(0));
        b.sprite_ram.fill(0);
        b.backgrounds.iter_mut().for_each(|p| p.fill(0));
        b.sprites = Sprites::new();
        b.dac.reset();
        (b.display, b.misc, b.scroll, b.now, b.talk) = (0, 0, [[0; 2]; 2], 0, 0);
        b.sound.reset();
        self.cpu.reset(b);
        (self.ahead, self.samples) = (0, 0);
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SIZE.0 as u32, height: SIZE.1 as u32, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.speed = config.cpu_speed_percent.clamp(25, 400);
        // Demo sounds, stereo, one coin mechanism for all, three players.
        let mut switches = 0xF0;
        if config.free_play {
            switches &= !0x10;
        }
        self.board.switches = if config.dip_a != 0 { config.dip_a } else { switches };
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BTOD", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            let [page0, page1] = &mut b.pages;
            let [back, front] = &mut b.backgrounds;
            for words in [&mut b.ram, &mut b.sprite_ram, back, front] {
                let size = words.len();
                words.state(io);
                if io.loading() && words.len() != size {
                    words.resize(size, 0);
                    io.fail("Battletoads' RAM has another size");
                    return;
                }
            }
            for bytes in [&mut b.nvram, page0, page1] {
                io.bytes(bytes);
            }
            let s = &mut b.sprites;
            s.shift.state(io);
            s.scale.state(io);
            s.control.state(io);
            s.source.state(io);
            let mut row = s.dest_row as u32;
            row.state(io);
            s.dest_row = row as usize & (PLANE - 1) & !0x3FF;
            s.dest.state(io);
            b.dac.state(io);
            b.display.state(io);
            b.misc.state(io);
            b.scroll.state(io);
            b.sound.state(io);
            b.now.state(io);
            b.talk.state(io);
            self.ahead.state(io);
            self.samples.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.board.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if data.len() == self.board.nvram.len() {
            self.board.nvram.copy_from_slice(data);
        }
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.ram)
    }
}

impl Sprites {
    fn new() -> Self {
        Self {
            shift: Box::new([0; 0x200]),
            scale: [0; 8],
            control: 0,
            source: 0,
            dest_row: 0,
            dest: 0,
        }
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
    let mut rom: Vec<u16> = rom_set
        .require_region("maincpu")?
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| u16::from_le_bytes(*b))
        .collect();
    rom.resize(0x40_0000, 0);
    let sound =
        SoundBoard::new(rom_set.require_region("audiocpu")?, rom_set.require_region("bsmt")?);
    let mut driver = BtoadsDriver {
        desc: rom_set.desc,
        cpu: Tms34010::tms34020(),
        board: Board {
            rom,
            ram: vec![0; RAM],
            nvram: vec![0xFF; 0x2000],
            pages: [vec![0; PLANE], vec![0; PLANE]],
            sprite_ram: vec![0; SPRITE_RAM],
            backgrounds: [vec![0; PLANE], vec![0; PLANE]],
            sprites: Sprites::new(),
            dac: Tlc34076::default(),
            display: 0,
            misc: 0,
            scroll: [[0; 2]; 2],
            sound,
            now: 0,
            talk: 0,
            pads: [0xFF; 3],
            test: false,
            switches: 0xF0,
        },
        speed: 100,
        ahead: 0,
        samples: 0,
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
