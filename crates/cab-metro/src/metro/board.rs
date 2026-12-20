//! The boards with one 68000 and an Imagetek chip: Metro's own, Excellent System's Varia Metal
//! and Human's two with a Konami 053936 behind the picture.
//!
//! Ported from MAME 0.289 (`src/mame/metro/metro.cpp`, `metro.h` and `metro_v.cpp`,
//! BSD-3-Clause, Luca Elia, David Haywood and Angelo Salese).
//!
//! A frame starts with vertical blank and is drawn at its end. Interrupts that come by time are
//! worked out when the processor looks at its interrupt lines, so a frame is one run.

use cab_board::frame::{bounds_rate, index_rate, line_end};
use cab_board::m68k::{self, Irqs};
use cab_board::trace;
use cab_konami::konami::chips::K053936;
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus, Cpu};
use forge_state::{StateIo, Stateful};

use super::games::{Game, Io, Irq, Raster, SoundKind, game};
use super::i4100::{Effect, I4100, Model, gfx_rom};
use super::i4100_draw::Picture;
use super::inputs::Inputs;
use super::sound::Sound;
use crate::{ArcadeDriver, DriverConfig, FrameInput, VideoFrame};

/// Lines of a screen with its blanking.
const LINES: u64 = 263;
/// Interrupt sources of the Imagetek chip that the board drives.
const SRC_LINE: u8 = 1 << 1;
const SRC_TIMER: u8 = 1 << 4;
const SRC_BLANK: u8 = 1 << 5;

/// The interrupts that come by time, as indices of [`MetroBus::due`].
const PERIODIC: usize = 0;
const BLIT: usize = 1;
const BLANK_END: usize = 2;
const LINE: usize = 3;
const TIMER: usize = 4;
const SOUND: usize = 5;
const BLANK: usize = 6;

/// Cycles from an instruction's start to its read of a status register at a long address, the
/// way the programs poll them, and to its write of a constant to one.
const READ_DELAY: u64 = 12;
/// See [`READ_DELAY`].
const WRITE_DELAY: u64 = 16;

/// A frame rate and its place on the main processor's clock.
#[derive(Clone, Copy, Debug)]
struct Clock {
    hz: u64,
    num: u64,
    den: u64,
}

/// Everything on the 68000's bus.
struct MetroBus {
    game: &'static Game,
    rom: Box<[u8]>,
    ram: Box<[u16; 0x8000]>,
    vdp: I4100,
    snd: Sound,
    inputs: Inputs,
    irqs: Irqs,
    /// When each timed source speaks next (`u64::MAX`: never), and the first of them.
    due: [u64; 7],
    next_due: u64,
    /// Ticks of the periodic interrupt so far, and the line whose start comes next.
    ticks: u64,
    line: u64,
    clock: Clock,
    /// Mouja's timer: its tick, and the cycle its register was written.
    timer: (u64, u64),
    oki_bank: u8,
    roz: Option<Box<Roz>>,
    pic: Picture,
    fb: Framebuffer,
    /// Lines of this frame that are drawn, and those whose start has passed.
    drawn: usize,
    started: usize,
    render: bool,
}

/// The 053936 and its map, on Human's boards.
struct Roz {
    chip: K053936,
    ram: Box<[u16]>,
    gfx: Box<[u8]>,
    /// Grand Striker 2: tiles of 16 x 16, and its own order of the map.
    big: bool,
}

impl Roz {
    /// Draws lines `from..to` with the palette's page 14.
    fn draw(&self, pic: &mut Picture, from: usize, to: usize) {
        let shift = if self.big { 4 } else { 3 };
        let size = 1usize << shift;
        let (w, h) = (2048i64, 4096i64);
        for y in from..to {
            let [mut cx, mut cy, dx, dy] = self.chip.line(0, y as i32);
            let row = &mut pic.pens[y * pic.width..][..pic.width];
            let mut last = usize::MAX;
            let mut tile: &[u8] = &[];
            for pen in row {
                let (px, py) = (cx >> 11, cy >> 11);
                cx += dx;
                cy += dy;
                if !(0..w).contains(&px) || !(0..h).contains(&py) {
                    continue;
                }
                let (px, py) = (px as usize, py as usize);
                let (col, line) = (px >> shift, py >> shift);
                let at = if self.big {
                    (line & 0x40) >> 6 | col << 1 | (line & 0x80) << 1 | (line & 0x3F) << 9
                } else {
                    line * 256 + col
                };
                if at != last {
                    last = at;
                    let code = usize::from(self.ram[at & 0x1_FFFF] & 0x7FFF);
                    let code = if self.big { code >> 2 } else { code };
                    tile =
                        self.gfx.get(code * size * size..(code + 1) * size * size).unwrap_or(&[]);
                }
                let (x, y) = (px & (size - 1), py & (size - 1));
                // A tile of 16 x 16 is four of 8 x 8.
                let at = (y & 8) << 4 | (x & 8) << 3 | (y & 7) << 3 | x & 7;
                if let Some(&c) = tile.get(at) {
                    *pen = 0xE00 | u16::from(c);
                }
            }
        }
    }
}

impl MetroBus {
    /// Raises or drops the interrupt lines as the sources stand at cycle `at`.
    fn update_irqs(&mut self, at: u64) {
        let mut on = 0u8;
        if self.vdp.cfg.model == Model::I4300 {
            on |= 1 << self.vdp.irq_level();
        } else if self.vdp.irq() {
            on |= 1 << self.game.vdp_level;
        }
        if self.game.snd_level != 0 && self.snd.irq() {
            on |= 1 << self.game.snd_level;
        }
        for level in 1..8 {
            if on >> level & 1 != 0 {
                self.irqs.raise(level, at);
            } else {
                self.irqs.clear(level);
            }
        }
    }

    fn set_due(&mut self, i: usize, at: u64) {
        self.due[i] = at;
        self.next_due = self.due.iter().copied().min().unwrap_or(u64::MAX);
    }

    /// Lets every timed source speak that is due by cycle `at`.
    #[inline(always)]
    fn catch_up(&mut self, at: u64) {
        if at >= self.next_due {
            self.events(at);
        }
    }

    #[cold]
    #[inline(never)]
    fn events(&mut self, at: u64) {
        while self.next_due <= at {
            let now = self.next_due;
            let Some(i) = self.due.iter().position(|&d| d == now) else { return };
            let next = match i {
                PERIODIC => {
                    self.vdp.requested |= SRC_TIMER;
                    self.ticks += 1;
                    line_end(self.ticks + 1, self.clock.hz, self.game.periodic_hz, 1)
                }
                BLIT => {
                    self.vdp.blit_done();
                    u64::MAX
                }
                BLANK_END => {
                    self.vdp.requested &= !SRC_BLANK;
                    u64::MAX
                }
                LINE => self.start_line(now),
                TIMER => {
                    self.vdp.requested |= 1;
                    now + self.timer.0
                }
                BLANK => {
                    self.vblank(now);
                    u64::MAX
                }
                _ => {
                    self.snd.run_to(now + 1);
                    self.snd.next_irq()
                }
            };
            self.set_due(i, next);
            self.update_irqs(now);
        }
    }

    /// The picture ends and vertical blank starts.
    fn vblank(&mut self, now: u64) {
        self.started = self.pic.height;
        self.draw();
        self.vdp.vblank();
        match self.game.irq {
            Irq::Blank if self.vdp.ext_ctrl() & 1 != 0 => {
                self.vdp.requested |= SRC_BLANK;
                self.set_due(BLANK_END, now + self.clock.hz * 3 / 2000);
            }
            Irq::Line => self.vdp.requested |= SRC_TIMER,
            _ => {}
        }
    }

    /// A line starts, on boards whose program counts them: the cycle of the next one.
    fn start_line(&mut self, _now: u64) -> u64 {
        let line = (self.line + self.pic.height as u64) % LINES;
        if line < self.pic.height as u64 {
            if self.game.raster == Raster::Line {
                self.started = line as usize + 1;
            }
            if line < 224 && self.vdp.disabled & SRC_LINE == 0 {
                self.vdp.requested |= SRC_LINE;
            }
        }
        self.line += 1;
        self.line_at(self.line)
    }

    fn line_at(&self, n: u64) -> u64 {
        line_end(n, self.clock.hz, self.clock.num, self.clock.den * LINES).max(1)
    }

    /// Draws the lines that have started with the chip as it was then.
    #[inline(always)]
    fn before_write(&mut self, offs: u32, val: u16, mask: u16) {
        if self.drawn < self.started && self.vdp.shows(offs, val, mask) {
            self.draw();
        }
    }

    #[inline(never)]
    fn draw(&mut self) {
        let (from, to) = (self.drawn, self.started);
        self.drawn = to;
        if !self.render {
            return;
        }
        self.pic.clear(&self.vdp, from, to);
        if let Some(roz) = &self.roz {
            roz.draw(&mut self.pic, from, to);
        }
        self.pic.draw(&self.vdp, from, to);
        self.pic.colors(&self.vdp, self.fb.rgba_mut(), from, to);
    }

    #[inline(always)]
    fn vdp_write(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let offs = addr & 0x7_FFFF;
        if offs < 0x7_8000 {
            self.before_write(offs, val, mask);
            self.vdp.write(offs, val, mask);
        } else {
            self.vdp_register(offs, val, mask, at);
        }
    }

    #[inline(never)]
    fn vdp_register(&mut self, offs: u32, val: u16, mask: u16, at: u64) {
        self.catch_up(at);
        self.before_write(offs, val, mask);
        if mask & 0xFF != 0 && offs & !1 == 0x7_88A8 && self.game.sound.is_upd() {
            self.snd.command(val as u8, at);
            return;
        }
        if self.game.io == Io::Mouja && offs & !1 == 0x7_8834 {
            // The counter's step and base are a guess of MAME's.
            let hz = 58.0 + f64::from(0xFF - (val & 0xFF)) / 2.2;
            self.timer = ((self.clock.hz as f64 / hz) as u64, at);
            self.set_due(TIMER, at);
            return;
        }
        if self.vdp.write(offs, val, mask) == Effect::Blit {
            self.set_due(BLIT, at + WRITE_DELAY + self.clock.hz / 2000);
        }
        self.update_irqs(at);
    }

    #[inline(never)]
    fn io_read(&mut self, addr: u32, at: u64) -> u16 {
        let w = (addr >> 1 & 7) as usize;
        let p = self.inputs.ports;
        let status = |bus: &mut Self| u16::from(!bus.snd.busy(at));
        match self.game.io {
            Io::Karatour => match w {
                0 => status(self),
                1 => p.p2,
                2 => p.coins,
                3 => p.dsw[0],
                5 => p.dsw[1],
                6 => p.p1,
                _ => 0,
            },
            Io::Lastfort => match w {
                0 => status(self),
                2 => p.coins,
                3 => p.p1,
                4 => p.p2,
                5 => p.dsw[0],
                6 => p.dsw[1],
                7 => 0xFFFF,
                _ => 0,
            },
            Io::Daitorid => match w {
                0 => p.coins | u16::from(self.snd.busy(at)) << 7,
                1 => p.p1 & 0xFF | p.p2 << 8,
                2 => p.dsw[0],
                3 => 0xFFFF,
                _ => 0,
            },
            Io::Balcube => match w {
                0 => p.coins,
                1 => p.p1 & 0xFF | p.p2 << 8,
                _ => 0,
            },
            Io::Batlbubl => match w {
                0 => p.p1 & 0xFF | p.p2 << 8,
                1 => p.dsw[0],
                2 => p.coins,
                3 => p.dsw[1],
                _ => 0,
            },
            Io::Vmetal => match w {
                0 => p.p1 << 8 | p.p2 & 0xFF,
                1 => p.coins,
                _ => 0,
            },
            Io::Blzntrnd => match w {
                0 => p.dsw[0],
                1 => p.dsw[1],
                2 => p.p1 & 0xFF | p.p2 << 8,
                3 => p.p3 & 0xFF | p.p4 << 8,
                4 => p.coins,
                _ => 0,
            },
            Io::Mouja | Io::Hyprduel => 0,
        }
    }

    /// The DIP switches and a second port as a matrix: each address line held low adds a switch.
    #[inline(never)]
    fn matrix_read(&self, addr: u32) -> u16 {
        let (dsw, more) = (self.inputs.ports.dsw[0], self.inputs.ports.dsw[1]);
        let open = !(addr >> 1) as u16;
        let all = |port: u16| port | !open == 0xFFFF;
        let mut out = 0xFFFF;
        // The switches answer on bit 6, the second port on bit 7; each open line pulls the others.
        if open != 0 {
            out = u16::from(all(dsw)) << 6 | u16::from(all(more)) << 7;
        }
        out
    }

    #[inline(never)]
    fn other_read(&mut self, addr: u32, at: u64) -> u16 {
        use super::games::Page as P;
        match self.game.pages[(addr >> 20 & 15) as usize] {
            P::Io => self.io_read(addr, at),
            P::Matrix => self.matrix_read(addr),
            P::Ymf => {
                if addr & 0xF_FFFF < 2 {
                    u16::from(self.snd.read(0, at))
                } else {
                    0
                }
            }
            // Mouja's MSM6295 is on both bytes.
            P::Oki if self.game.io == Io::Mouja => u16::from(self.snd.read(0x10, at)) * 0x101,
            P::Oki => u16::from(self.snd.read(0x10, at)),
            P::RozRam => self.roz.as_ref().map_or(0, |r| r.ram[(addr >> 1 & 0x1_FFFF) as usize]),
            _ => 0,
        }
    }

    #[inline(never)]
    fn other_write(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        use super::games::Page as P;
        let low = mask & 0xFF != 0;
        let reg = (addr >> 1 & 7) as u8;
        match self.game.pages[(addr >> 20 & 15) as usize] {
            P::Io => match self.game.io {
                Io::Blzntrnd if reg == 1 && mask & 0xFF00 != 0 => {
                    self.snd.command((val >> 8) as u8, at);
                }
                Io::Vmetal if reg == 0 && low => {
                    self.snd.es_control(val as u8, at);
                    self.sound_changed(at);
                }
                _ => {}
            },
            P::Ymf if low && reg < 6 => {
                self.snd.write(reg, val as u8, at);
                self.sound_changed(at);
            }
            P::Oki => {
                if self.game.io == Io::Mouja && mask & 0xFF00 != 0 {
                    self.snd.write(0x10, (val >> 8) as u8, at);
                }
                if low {
                    self.snd.write(0x10, val as u8, at);
                }
            }
            P::Es => {
                if mask & 0xFF00 != 0 && reg == 0 {
                    self.snd.write(0x11, 0, at);
                }
                if low && reg < 7 {
                    self.snd.write(reg, val as u8, at);
                }
                self.sound_changed(at);
            }
            P::OkiBank if low => {
                self.oki_bank = val as u8 >> 3 & 7;
                self.snd.set_oki_bank(usize::from(self.oki_bank), at);
            }
            P::Opll if low => self.snd.write(reg & 1, val as u8, at),
            page @ (P::RozRam | P::RozLine | P::RozCtrl) => {
                if let Some(roz) = &mut self.roz {
                    match page {
                        P::RozRam => {
                            let w = &mut roz.ram[(addr >> 1 & 0x1_FFFF) as usize];
                            *w = *w & !mask | val & mask;
                        }
                        P::RozLine => {
                            roz.chip.linectrl_w((addr >> 1 & 0x7FF) as usize, val, mask);
                        }
                        _ => roz.chip.ctrl_w((addr >> 1 & 15) as usize, val, mask),
                    }
                }
            }
            _ => {}
        }
    }

    /// The main processor wrote to a chip that can interrupt it.
    fn sound_changed(&mut self, at: u64) {
        let next = self.snd.next_irq();
        self.set_due(SOUND, next);
        self.update_irqs(at);
    }

    #[inline(always)]
    fn read(&mut self, addr: u32, at: u64) -> u16 {
        use super::games::Page as P;
        let a = (addr & 0xFF_FFFE) as usize;
        if let Some(b) = self.rom.get(a..a + 2) {
            return u16::from_be_bytes([b[0], b[1]]);
        }
        match self.game.pages[a >> 20] {
            P::Ram => self.ram[a >> 1 & 0x7FFF],
            P::Vdp => {
                let offs = addr & 0x7_FFFF;
                if offs < 0x7_8800 { self.vdp.read(offs) } else { self.vdp_status(offs, at) }
            }
            _ => self.other_read(addr, at),
        }
    }

    #[inline(never)]
    fn vdp_status(&mut self, offs: u32, at: u64) -> u16 {
        self.catch_up(at + READ_DELAY);
        if self.game.io == Io::Mouja {
            let p = self.inputs.ports;
            match offs & !1 {
                0x7_8880 => return p.p1 & 0xFF | p.p2 << 8,
                0x7_8882 => return p.coins,
                0x7_8884 => return p.dsw[0],
                0x7_8886 => return 0xFFFF,
                _ => {}
            }
        }
        self.vdp.read(offs)
    }

    #[inline(always)]
    fn write(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        use super::games::Page as P;
        match self.game.pages[(addr >> 20 & 15) as usize] {
            P::Ram => {
                let w = &mut self.ram[(addr >> 1 & 0x7FFF) as usize];
                *w = *w & !mask | val & mask;
            }
            P::Vdp => self.vdp_write(addr, val, mask, at),
            _ => self.other_write(addr, val, mask, at),
        }
    }
}

impl Bus for MetroBus {
    #[inline(always)]
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let w = self.read(addr, at);
        if addr & 1 == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    #[inline(always)]
    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        self.read(addr, at)
    }

    #[inline(always)]
    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        let mask = if addr & 1 == 0 { 0xFF00 } else { 0x00FF };
        self.write(addr, u16::from(val) * 0x101, mask, at);
    }

    #[inline(always)]
    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        self.write(addr, val, 0xFFFF, at);
    }

    fn ipl_sampled(&mut self, sample: u64, at: u64) -> u8 {
        self.catch_up(at);
        self.irqs.ipl(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.irqs.next(at).min(self.next_due.max(at))
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        (self.vdp.cfg.model == Model::I4300).then(|| self.vdp.irq_vector(level))
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        use super::games::Page as P;
        match self.game.pages[(addr >> 20 & 15) as usize] {
            P::Ram => false,
            P::Vdp => addr & 0x7_FFFF >= 0x7_8000,
            _ => true,
        }
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        (addr as usize) < self.rom.len()
            || self.game.pages[(addr >> 20 & 15) as usize] == super::games::Page::Ram
    }
}

/// A board with one 68000.
pub struct Metro {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    bus: MetroBus,
    mixer: AudioMixer,
    frames: u64,
}

impl Metro {
    /// The board `rom_set` runs on.
    ///
    /// # Errors
    /// When a ROM region is missing or no board here is known for the set.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let game = game(desc).ok_or_else(|| format!("no Metro board for '{}'", desc.shortname))?;
        let region = |name: &str| -> Box<[u8]> { rom_set.region(name).unwrap_or(&[]).into() };
        let raw = ["vdp", "vdp2", "vdp3"]
            .iter()
            .find_map(|n| rom_set.region(n))
            .ok_or("the graphics ROMs are missing")?;
        let chip_bytes = desc
            .regions
            .iter()
            .find(|r| r.name.starts_with("vdp"))
            .and_then(|r| r.entries.first())
            .map_or(raw.len() / 4, |e| e.size);
        let mut gfx = gfx_rom(raw, chip_bytes, game.gfx_bytes);
        (game.unscramble)(&mut gfx);
        let hz = game.main_hz;
        let snd = match game.sound {
            SoundKind::Upd { opm, pin7 } => Sound::upd(&region, hz, opm, pin7),
            SoundKind::Opl4 => Sound::opl4(&region, hz),
            SoundKind::Es8712 => Sound::es8712(&region, hz),
            SoundKind::Z80 => Sound::z80(&region, hz, game.roz.is_some_and(|(_, _, big)| big)),
            SoundKind::Direct => Sound::direct(&region, hz),
        };
        let (w, h) = (desc.screen.width, desc.screen.height);
        let num = (desc.screen.refresh_hz * 10_000.0).round() as u64;
        let roz = game.roz.map(|(x, y, big)| {
            Box::new(Roz {
                chip: K053936::new(x, y),
                ram: vec![0; 0x2_0000].into_boxed_slice(),
                gfx: region("gfx2"),
                big,
            })
        });
        let mut board = Self {
            desc,
            cpu: Cpu::new(),
            bus: MetroBus {
                game,
                rom: rom_set.require_region("maincpu")?.into(),
                ram: vec![0; 0x8000]
                    .into_boxed_slice()
                    .try_into()
                    .map_err(|_| "work RAM".to_string())?,
                vdp: I4100::new(game.video, gfx),
                snd,
                inputs: Inputs::new(game, config),
                irqs: Irqs::default(),
                due: [u64::MAX; 7],
                next_due: u64::MAX,
                ticks: 0,
                line: 0,
                clock: Clock { hz, num, den: 10_000 },
                timer: (0, 0),
                oki_bank: 0,
                roz,
                pic: Picture::new(w as usize, h as usize, [392, LINES as i32]),
                fb: Framebuffer::new(w, h),
                drawn: 0,
                started: 0,
                render: true,
            },
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frames: 0,
        };
        board.reset();
        Ok(board)
    }
}

impl ArcadeDriver for Metro {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let g = self.bus.game;
        let mhz = |hz: u64| hz as f64 / 1e6;
        let chip = match g.video.model {
            Model::I4100 => "I4100",
            Model::I4220 => "I4220",
            Model::I4300 => "I4300",
        };
        let sound = match g.sound {
            SoundKind::Upd { opm: false, .. } => "uPD78C10 @ 12 MHz, YM2413, MSM6295",
            SoundKind::Upd { opm: true, .. } => "uPD78C10 @ 12 MHz, YM2151, MSM6295",
            SoundKind::Opl4 => "YMF278B",
            SoundKind::Es8712 => "ES8712, MSM6585, MSM6295",
            SoundKind::Z80 => "053936, Z80 @ 8 MHz, YM2610",
            SoundKind::Direct => "YM2413, MSM6295",
        };
        format!("68000 @ {} MHz, Imagetek {chip}, {sound}", mhz(g.main_hz))
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let bus = &mut self.bus;
        bus.inputs.latch(input);
        bus.render = render_video;
        let c = bus.clock;
        let (_, end) = bounds_rate(self.cpu.cycles(), c.hz, c.num, c.den);
        bus.drawn = 0;
        bus.started = 0;
        bus.set_due(BLANK, end);
        trace::run_m68k(&mut self.cpu, bus, end, |_| true);
        bus.catch_up(end);
        self.cpu.invalidate_irq_cache();

        let rate = u128::from(self.mixer.sample_rate()) * u128::from(c.den);
        let k = u128::from(index_rate(end, c.hz, c.num, c.den));
        let samples = k * rate / u128::from(c.num) - (k - 1) * rate / u128::from(c.num);
        if render_audio {
            self.mixer.begin_frame(samples as usize);
        }
        bus.snd.mix(&mut self.mixer, end, render_audio);
        if render_audio {
            self.mixer.finish_frame(false);
        }
        if bus.game.snd_level != 0 {
            let next = bus.snd.next_irq();
            bus.set_due(SOUND, next);
            bus.update_irqs(end);
        }
        self.frames += 1;
    }

    fn reset(&mut self) {
        let at = self.cpu.cycles();
        let bus = &mut self.bus;
        bus.vdp.reset();
        bus.snd.reset(at);
        bus.irqs = Irqs::default();
        bus.due = [u64::MAX; 7];
        bus.timer = (0, 0);
        bus.oki_bank = 0;
        let c = bus.clock;
        if bus.game.periodic_hz != 0 {
            bus.ticks = u64::try_from(
                (u128::from(at) + 1) * u128::from(bus.game.periodic_hz) / u128::from(c.hz),
            )
            .unwrap_or(0);
            let next = line_end(bus.ticks + 1, c.hz, bus.game.periodic_hz, 1);
            bus.set_due(PERIODIC, next);
        }
        if bus.game.irq == Irq::Line {
            bus.line = ((u128::from(at) + 1) * u128::from(c.num * LINES)
                / (u128::from(c.hz) * u128::from(c.den))) as u64
                + 1;
            let next = bus.line_at(bus.line);
            bus.set_due(LINE, next);
        }
        bus.set_due(SOUND, u64::MAX);
        if let Some(roz) = &mut bus.roz {
            roz.chip.ctrl = [0; 0x20];
        }
        m68k::reset(&mut self.cpu, bus);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        let fb = &self.bus.fb;
        VideoFrame { width: fb.width(), height: fb.height(), rgba: fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.bus.inputs.configure(config);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MTRO", 1, |io, _| {
            self.cpu.state(io);
            let bus = &mut self.bus;
            bus.ram.iter_mut().for_each(|w| w.state(io));
            bus.vdp.state(io);
            bus.inputs.state(io);
            bus.irqs.held.state(io);
            for t in &mut bus.irqs.at {
                t.state(io);
            }
            for t in &mut bus.due {
                t.state(io);
            }
            bus.ticks.state(io);
            bus.line.state(io);
            bus.timer.state(io);
            bus.oki_bank.state(io);
            if let Some(roz) = &mut bus.roz {
                roz.chip.state(io);
                roz.ram.iter_mut().for_each(|w| w.state(io));
            }
            self.mixer.state(io);
            self.frames.state(io);
            bus.oki_bank &= 7;
            bus.snd.state(io, usize::from(bus.oki_bank));
        });
        if io.loading() {
            let bus = &mut self.bus;
            bus.next_due = bus.due.iter().copied().min().unwrap_or(u64::MAX);
            self.cpu.invalidate_irq_cache();
        }
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.bus.ram[..])
    }
}
