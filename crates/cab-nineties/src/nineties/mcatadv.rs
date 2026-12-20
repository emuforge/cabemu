//! Wintechno's board for Magical Cat Adventure and Face's Nostradamus: a 68000 with two 038 tilemap
//! chips and sprites of any size up to 240x240.
//!
//! A port of MAME 0.289's `src/mame/misc/mcatadv.cpp` (BSD-3-Clause, Paul Priest, David
//! Haywood) and of the registers of `src/devices/video/tmap038.cpp` (BSD-3-Clause, Luca Elia, Paul
//! Priest, David Haywood).

use cab_board::m68k::{self, Irqs};
use cab_gaelco::gaelco::common::{Dips, FrameClock, byte_lane, byte_of, merge, pal5, rom_words};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus, Cpu};
use forge_state::{StateIo, Stateful};

use super::kit::{Clocked, Opnb, low_bits, rams};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "mcatadv";

/// The 68000's and the Z80's clock in Hz.
const CLOCK: u64 = 16_000_000;
const SOUND_CLOCK: u64 = 4_000_000;
const SIZE: (usize, usize) = (320, 224);
/// The watchdog resets the board after three seconds without a sign of life. The time is a guess
/// of MAME's.
const PATIENCE: u64 = 3 * CLOCK;

/// The Z80's side of the board.
struct SoundParts {
    rom: Vec<u8>,
    ram: Box<[u8; 0x2000]>,
    bank: u8,
    opnb: Clocked<Opnb>,
    /// Nostradamus has the YM2610 and the bank behind ports and more ROM in the fixed part.
    nost: bool,
    command: u8,
    /// A command is waiting: the NMI line is low until the Z80 reads it.
    waiting: bool,
    nmi: bool,
    answer: u8,
}

impl forge_z80::Bus for SoundParts {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        let fixed = if self.nost { 0x8000 } else { 0x4000 };
        match address {
            0xC000..=0xDFFF => self.ram[a & 0x1FFF],
            0xE000..=0xE003 if !self.nost => self.opnb.read(address as u8 & 3, at),
            0xE000.. => 0xFF,
            _ if a < fixed => self.rom[a],
            _ => self.rom[(usize::from(self.bank) * 0x4000 + a - fixed) & (self.rom.len() - 1)],
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0xC000..=0xDFFF => self.ram[usize::from(address) & 0x1FFF] = value,
            0xE000..=0xE003 if !self.nost => self.opnb.write(address as u8 & 3, value, at),
            0xF000 if !self.nost => self.bank = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port & 0xFF {
            0x80 => {
                self.waiting = false;
                self.command
            }
            p @ 4..=7 if self.nost => self.opnb.read(p as u8 & 3, at),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port & 0xFF {
            0x80 => self.answer = value,
            p @ 0..=3 if self.nost => self.opnb.write(p as u8, value, at),
            0x40 if self.nost => self.bank = value,
            _ => {}
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.opnb.irq(at)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.opnb.next_irq(at)
    }

    fn nmi(&mut self, _at: u64) -> bool {
        std::mem::take(&mut self.nmi)
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.nmi { at } else { u64::MAX }
    }
}

/// The sound board.
struct Sound {
    cpu: forge_z80::Cpu,
    parts: SoundParts,
}

impl Sound {
    fn run_to(&mut self, cycles: u64, clock: u64) {
        let until = (u128::from(cycles) * u128::from(SOUND_CLOCK) / u128::from(clock)) as u64;
        if self.cpu.cycles() < until {
            crate::trace::run_z80_as("soundcpu", &mut self.cpu, &mut self.parts, until);
        }
    }

    /// The reset line. The board's time goes on, and RAM keeps what it holds.
    fn reset(&mut self) {
        let now = self.cpu.cycles();
        self.cpu = cab_board::z80::power_on();
        self.cpu.reset();
        self.cpu.set_cycles(now);
        let p = &mut self.parts;
        (p.waiting, p.nmi) = (false, false);
        p.opnb.reset(now);
    }

    fn send(&mut self, value: u8) {
        let p = &mut self.parts;
        p.command = value;
        p.nmi |= !p.waiting;
        p.waiting = true;
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        let p = &mut self.parts;
        io.bytes(&mut p.ram[..]);
        p.bank.state(io);
        p.opnb.state(io);
        p.command.state(io);
        p.waiting.state(io);
        p.nmi.state(io);
        p.answer.state(io);
    }
}

/// A 038 with its RAM: 32x32 tiles of 16x16, then a scroll and a row for each line.
struct Layer {
    /// 8x8 tiles of 4 bits a pixel, the high half first, four to each 16x16 tile.
    rom: Vec<u8>,
    ram: Vec<u16>,
    regs: [u16; 3],
}

impl Layer {
    /// Writes the pens of line `y` to `pens`, and 8 plus each tile's priority to `priority`, 0 where a
    /// tile is clear.
    fn line(&self, y: usize, pens: &mut [u16; SIZE.0], priority: &mut [u8; SIZE.0]) {
        let [across, down, control] = self.regs;
        if control & 0x10 != 0 {
            priority.fill(0);
            return;
        }
        let (flip_x, flip_y) = (across & 0x8000 == 0, down & 0x8000 == 0);
        let mut scroll_x = i32::from(across & 0x1FF) - 0x194;
        let mut scroll_y = i32::from(down & 0x1FF) - 0x1DF;
        let line_word =
            |line: i32, n: usize| i32::from(self.ram[0x800 + (line & 0x1FF) as usize * 2 + n]);
        let y = y as i32;
        if down & 0x4000 != 0 {
            scroll_y = line_word(y + scroll_y, 1) - y;
        }
        if across & 0x4000 != 0 {
            scroll_x += line_word(y + scroll_y, 0);
        }
        let row = if flip_y { 255 - y + scroll_y - 0x141 } else { y + scroll_y };
        let row = (row & 0x1FF) as usize;
        let first = if flip_x { SIZE.0 as i32 - 1 + scroll_x - 0x19 } else { scroll_x };
        let bank = (control & 3) << 10;
        let mut x = 0;
        while x < SIZE.0 {
            let column = if flip_x { first - x as i32 } else { first + x as i32 };
            let column = (column & 0x1FF) as usize;
            let cell = (row >> 4) * 32 + (column >> 4);
            let (attr, code) = (self.ram[cell * 2], usize::from(self.ram[cell * 2 + 1]));
            let place = ((code * 4 + (row >> 3 & 1) * 2 + (column >> 3 & 1)) * 32 + (row & 7) * 4)
                % self.rom.len();
            let tile = super::kit::nibbles([
                self.rom[place],
                self.rom[place + 1],
                self.rom[place + 2],
                self.rom[place + 3],
            ]);
            let colour = (attr >> 8 & 0x3F) << 4 | bank;
            let level = 8 | (attr >> 14) as u8;
            let fine = column & 7;
            let run = if flip_x { fine + 1 } else { 8 - fine }.min(SIZE.0 - x);
            for n in 0..run {
                let pen = tile[if flip_x { fine - n } else { fine + n }];
                pens[x + n] = colour | u16::from(pen);
                priority[x + n] = if pen == 0 { 0 } else { level };
            }
            x += run;
        }
    }
}

/// The board behind the 68000's bus.
struct Board {
    rom: Vec<u16>,
    ram: Vec<u16>,
    layers: [Layer; 2],
    palette: Vec<u16>,
    colours: Vec<[u8; 4]>,
    /// More RAM behind the palette and behind the sprites.
    spare: Vec<u16>,
    sprites: Vec<u16>,
    regs: [u16; 8],
    /// The sprites and their registers as the last vertical blank left them.
    shown: Vec<u16>,
    shown_regs: [u16; 8],
    sprite_rom: Vec<u8>,
    sound: Sound,
    clock: u64,
    irqs: Irqs,
    ports: [u16; 2],
    switches: [u8; 2],
    /// The cycle of the last sign of life.
    alive: u64,
}

impl Board {
    #[inline(always)]
    fn read(&mut self, addr: u32, at: u64) -> u16 {
        let addr = addr & 0xFF_FFFE;
        if addr < 0x10_0000 {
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
            0x200 | 0x300 if addr & 0xFFF < 6 => {
                self.layers[(addr >> 20) as usize - 2].regs[word & 3]
            }
            0x400 | 0x401 | 0x500 | 0x501 => {
                self.layers[(addr >> 20) as usize - 4].ram[word & 0xFFF]
            }
            0x600 | 0x601 => self.palette[word & 0xFFF],
            0x602 => self.spare[word & 0x7FF],
            0x700..=0x707 => self.sprites[word & 0x3FFF],
            0x708..=0x70F => self.spare[0x800 + (word & 0x3FFF)],
            0x800 => self.ports[word & 1],
            0xA00 => u16::from(self.switches[word & 1]) << 8 | 0xFF,
            0xB00 if addr & 0xFFF < 0x10 => self.regs[word & 7],
            0xB00 if addr & 0xFFF == 0x1E => {
                self.alive = at;
                0xC00
            }
            0xC00 => {
                self.sound.run_to(at, self.clock);
                u16::from(self.sound.parts.answer)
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
        match addr >> 12 {
            0x200 | 0x300 if addr & 0xFFF < 6 => {
                merge(&mut self.layers[(addr >> 20) as usize - 2].regs[word & 3], val, mask);
            }
            0x400 | 0x401 | 0x500 | 0x501 => {
                merge(&mut self.layers[(addr >> 20) as usize - 4].ram[word & 0xFFF], val, mask);
            }
            0x600 | 0x601 => {
                let place = word & 0xFFF;
                merge(&mut self.palette[place], val, mask);
                self.colours[place] = grb555(self.palette[place]);
            }
            0x602 => merge(&mut self.spare[word & 0x7FF], val, mask),
            0x700..=0x707 => merge(&mut self.sprites[word & 0x3FFF], val, mask),
            0x708..=0x70F => merge(&mut self.spare[0x800 + (word & 0x3FFF)], val, mask),
            0xB00 if addr & 0xFFF < 0x10 => merge(&mut self.regs[word & 7], val, mask),
            0xB00 if addr & 0xFFF == 0x18 => self.alive = at,
            0xC00 => {
                self.sound.run_to(at, self.clock);
                self.sound.send(val as u8);
            }
            _ => {}
        }
    }

    /// Draws the sprites over the layers: the last in the list is in front, and hides those behind it
    /// even where a layer hides it.
    fn draw_sprites(&self, pens: &mut [u16], priority: &mut [u8]) {
        /// Where a sprite's pixel has been.
        const TAKEN: u8 = 0x10;
        let (width, height) = (SIZE.0 as i32, SIZE.1 as i32);
        let left = i32::from(self.regs[0]) - 0x184;
        let top = i32::from(self.regs[1]) - 0x1F1;
        let half = if self.shown_regs[2] == 1 { 0x2000 } else { 0 };
        let signed = |v: u16| i32::from((v << 6) as i16 >> 6);
        for &[attr, code, across, down] in
            self.shown[half..half + 0x2000].as_chunks::<4>().0.iter().rev()
        {
            // The memory test leaves the same word everywhere.
            if down == attr {
                continue;
            }
            let (w, h) = (i32::from(across >> 12) * 16, i32::from(down >> 12) * 16);
            let (x0, y0) = (signed(across) - left, signed(down) - top);
            if w == 0 || h == 0 || x0 >= width || y0 >= height || x0 + w <= 0 || y0 + h <= 0 {
                continue;
            }
            let colour = (attr >> 8 & 0x3F) << 4;
            let level = 8 | (attr >> 14) as u8;
            let (flip_x, flip_y) = (attr & 0x80 != 0, attr & 0x40 != 0);
            for y in y0.max(0)..(y0 + h).min(height) {
                let v = if flip_y { h - 1 - (y - y0) } else { y - y0 };
                let line = usize::from(code) * 256 + (v * w) as usize;
                let row = y as usize * SIZE.0;
                for x in x0.max(0)..(x0 + w).min(width) {
                    let u = if flip_x { w - 1 - (x - x0) } else { x - x0 };
                    let place = line + u as usize;
                    let pair = self.sprite_rom[place >> 1 & (self.sprite_rom.len() - 1)];
                    let pen = if place & 1 == 0 { pair & 15 } else { pair >> 4 };
                    let at = row + x as usize;
                    if pen != 0 && priority[at] & TAKEN == 0 {
                        if priority[at] < level {
                            pens[at] = colour | u16::from(pen);
                        }
                        priority[at] |= TAKEN;
                    }
                }
            }
        }
    }
}

/// A colour word: green, red and blue from the top down.
const fn grb555(w: u16) -> [u8; 4] {
    [pal5(w >> 5), pal5(w >> 10), pal5(w), 255]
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
        addr < 0x11_0000
    }
}

/// The board.
struct CatDriver {
    desc: &'static RomSetDesc,
    dips: Dips,
    cpu: Cpu,
    board: Board,
    clock: FrameClock,
    /// Pens and priorities of the picture.
    pens: Vec<u16>,
    priority: Vec<u8>,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl CatDriver {
    /// The reset line, which the watchdog pulls too: RAM keeps what it holds.
    fn reset_line(&mut self) {
        let b = &mut self.board;
        b.sound.reset();
        b.irqs = Irqs::default();
        b.alive = self.cpu.cycles();
        m68k::reset(&mut self.cpu, b);
    }

    fn render(&mut self) {
        let b = &self.board;
        let mut line = [([0u16; SIZE.0], [0u8; SIZE.0]); 2];
        for y in 0..SIZE.1 {
            for (layer, (pens, priority)) in b.layers.iter().zip(&mut line) {
                layer.line(y, pens, priority);
            }
            let row = y * SIZE.0..(y + 1) * SIZE.0;
            let to = self.pens[row.clone()].iter_mut().zip(&mut self.priority[row]);
            for (x, (pen, priority)) in to.enumerate() {
                let (first, second) = (line[0].1[x], line[1].1[x]);
                // Of two tiles with the same priority the second chip's is in front.
                *pen = match (first | second, second >= first) {
                    (0, _) => 0x3F0,
                    (_, true) => line[1].0[x],
                    (_, false) => line[0].0[x],
                };
                *priority = first | second;
            }
        }
        b.draw_sprites(&mut self.pens, &mut self.priority);
        for (to, &pen) in self.fb.rgba_mut().as_chunks_mut::<4>().0.iter_mut().zip(&self.pens) {
            *to = b.colours[usize::from(pen)];
        }
    }
}

impl ArcadeDriver for CatDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Wintechno (MC68000 @ 16 MHz + 2x 038 + Z80 + YM2610)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        const KEYS: [(u16, u16); 9] = [
            (ArcadePad::UP, 0x01),
            (ArcadePad::DOWN, 0x02),
            (ArcadePad::LEFT, 0x04),
            (ArcadePad::RIGHT, 0x08),
            (ArcadePad::BTN1, 0x10),
            (ArcadePad::BTN2, 0x20),
            (ArcadePad::BTN3, 0x40),
            (ArcadePad::START, 0x80),
            (ArcadePad::COIN, 0x100),
        ];
        let b = &mut self.board;
        for (port, &pad) in b.ports.iter_mut().zip(&input.pads) {
            *port = low_bits(pad, &KEYS);
        }
        let nost = b.sound.parts.nost;
        if nost {
            // The program waits while this bit is high.
            b.ports[0] &= !0x800;
        }
        if input.pads[0].has(ArcadePad::SERVICE) {
            b.ports[1] &= !0x200;
        }
        let switches = b.switches;
        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            let (bank, bit) = if nost { (1, 0x80) } else { (0, 0x04) };
            b.switches[bank] &= !bit;
        }

        // A frame starts at vertical blank.
        let (start, end) = self.clock.bounds(self.cpu.cycles());
        if let Some(start) = start {
            b.irqs.raise_on(&mut self.cpu, 1, FrameClock::irq_at(start));
            b.shown.copy_from_slice(&b.sprites);
            b.shown_regs = b.regs;
        }
        loop {
            let due = self.board.alive + PATIENCE;
            crate::trace::run_m68k(&mut self.cpu, &mut self.board, end.min(due), |_| true);
            if self.cpu.cycles() >= self.board.alive + PATIENCE {
                self.reset_line();
            }
            if self.cpu.cycles() >= end {
                break;
            }
        }

        let b = &mut self.board;
        b.switches = switches;
        self.mixer.begin_frame(self.clock.out_samples());
        b.sound.run_to(end, b.clock);
        let now = b.sound.cpu.cycles();
        b.sound.parts.opnb.mix(&mut self.mixer, now);
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        for ram in [&mut b.ram, &mut b.palette, &mut b.spare, &mut b.sprites, &mut b.shown] {
            ram.fill(0);
        }
        b.colours.fill([0, 0, 0, 255]);
        for layer in &mut b.layers {
            layer.ram.fill(0);
            layer.regs = [0; 3];
        }
        (b.regs, b.shown_regs) = ([0; 8], [0; 8]);
        let p = &mut b.sound.parts;
        p.ram.fill(0);
        (p.bank, p.command, p.answer) = (1, 0, 0);
        self.reset_line();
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
        self.board.switches = self.dips.apply(config);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MCAT", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            let [first, second] = &mut b.layers;
            if !rams(
                io,
                &mut [
                    &mut b.ram,
                    &mut first.ram,
                    &mut second.ram,
                    &mut b.palette,
                    &mut b.spare,
                    &mut b.sprites,
                    &mut b.shown,
                ],
            ) {
                return;
            }
            first.regs.state(io);
            second.regs.state(io);
            b.regs.state(io);
            b.shown_regs.state(io);
            b.sound.state(io);
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            b.alive.state(io);
            self.clock.state(io);
            if io.loading() {
                for (colour, &word) in b.colours.iter_mut().zip(&b.palette) {
                    *colour = grb555(word);
                }
            }
        });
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
    let nost = rom_set.desc.canonical_parent() == "nost";
    let region = |name: &str| rom_set.require_region(name).map(<[u8]>::to_vec);
    let layer = |name: &str| {
        Ok::<_, String>(Layer { rom: region(name)?, ram: vec![0; 0x1000], regs: [0; 3] })
    };
    let mut rom = rom_words(&region("maincpu")?);
    rom.resize(0x8_0000, 0);
    let mut program = region("soundcpu")?;
    program.resize(program.len().next_power_of_two(), 0xFF);
    let mut sprite_rom = region("sprdata")?;
    sprite_rom.resize(0x80_0000, 0xFF);
    let mut driver = CatDriver {
        desc: rom_set.desc,
        dips: if nost {
            Dips {
                idle: [0xFF, 0xFF],
                free: [1, 0x07],
                difficulty: (0, 0x0C, [0x08, 0x0C, 0x04, 0x00]),
            }
        } else {
            Dips {
                idle: [0xFF, 0xFF],
                free: [0, 0],
                difficulty: (1, 0x03, [0x02, 0x03, 0x01, 0x00]),
            }
        },
        cpu: Cpu::new(),
        board: Board {
            rom,
            ram: vec![0; 0x8000],
            layers: [layer("bg0")?, layer("bg1")?],
            palette: vec![0; 0x1000],
            colours: vec![[0, 0, 0, 255]; 0x1000],
            spare: vec![0; 0x4800],
            sprites: vec![0; 0x4000],
            regs: [0; 8],
            shown: vec![0; 0x4000],
            shown_regs: [0; 8],
            sprite_rom,
            sound: Sound {
                cpu: cab_board::z80::power_on(),
                parts: SoundParts {
                    rom: program,
                    ram: Box::new([0; 0x2000]),
                    bank: 1,
                    opnb: Clocked::new(
                        Opnb::new(&region("ymsnd:adpcma")?),
                        8_000_000,
                        144,
                        SOUND_CLOCK,
                        128,
                    )
                    .mono(),
                    nost,
                    command: 0,
                    waiting: false,
                    nmi: false,
                    answer: 0,
                },
            },
            clock: CLOCK,
            irqs: Irqs::default(),
            ports: [0xFFFF; 2],
            switches: [0xFF; 2],
            alive: 0,
        },
        clock: FrameClock::new(CLOCK, 6_000),
        pens: vec![0; SIZE.0 * SIZE.1],
        priority: vec![0; SIZE.0 * SIZE.1],
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
