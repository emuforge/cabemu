//! Taito's board for Gunbuster: a 68EC020, a TC0480SCP, sprites that are put together from 16x16 tiles by a
//! table in ROM, and the Ensoniq sound board of the F3 System.
//!
//! A port of MAME 0.289's `src/mame/taito/gunbustr.cpp` (BSD-3-Clause, Bryan McPhail, David
//! Graves) and of the I/O chip in `taitoio.cpp` (BSD-3-Clause, Nicola Salmoria).

use cab_gaelco::gaelco::common::{FrameClock, pal5};
use cab_m68020::m68020_arcade::taito_en::{TAITO_EN_CLOCK_HZ, TaitoEn};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use cab_taito::taito::chips::{Tc0480Scp, decode_16x16_4bpp_packed_lsb};
use forge_eeprom::microwire16::Eeprom93c46;
use forge_m68020::{Cpu, Model};
use forge_state::{StateIo, Stateful};

use super::kit::low_bits;
use super::taito_picture::{Picture, Piece, WIDTH};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "gunbustr";

/// The 68EC020's clock in Hz.
const CLOCK: u64 = 16_000_000;
const HEIGHT: usize = 240;
/// Cycles of a conversion: 66 clocks at 500 kHz.
const CONVERSION: u64 = 66 * CLOCK / 500_000;
/// The watchdog resets the board after three seconds without a sign of life, in MAME's reckoning.
const PATIENCE: u64 = 3 * CLOCK;
/// Parts of a frame after which the sound board catches up.
const SLICES: u64 = 16;

/// The board behind the 68EC020's bus.
struct Board {
    rom: Vec<u8>,
    ram: Vec<u8>,
    sprites: Vec<u16>,
    palette: Vec<u16>,
    colours: Vec<[u8; 4]>,
    layers: Tc0480Scp,
    /// The RAM that a second cabinet would see, whose cable is not plugged in.
    link: Vec<u8>,
    eeprom: Eeprom93c46,
    sound: Box<TaitoEn>,
    /// How far the sound board has run, in the 68EC020's cycles, and what is left of its own.
    heard: u64,
    rest: u64,
    clock: u64,
    irqs: u8,
    /// What the I/O chip reads, by its registers.
    ports: [u8; 8],
    coin_control: u8,
    /// Each player's gun across and down, and the converter: its result, and the cycle when it is ready.
    guns: [u8; 4],
    converted: u8,
    ready: u64,
    /// The cycle of the last sign of life.
    alive: u64,
}

impl Board {
    /// Runs the sound board up to cycle `at`.
    fn sync(&mut self, at: u64) {
        if at > self.heard {
            let due = (at - self.heard) * TAITO_EN_CLOCK_HZ as u64 + self.rest;
            self.heard = at;
            self.rest = due % self.clock;
            self.sound.step_cycles((due / self.clock) as u32);
        }
    }

    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let place = addr as usize;
        match addr >> 12 {
            0x390 if addr & 0xFFF < 0x800 => {
                self.sync(at);
                self.sound.dpram_left_r(place & 0x7FF)
            }
            0x400 if addr & 0xFFF < 8 => match addr & 7 {
                3 => self.ports[3] & 0x7F | u8::from(self.eeprom.output()) << 7,
                4 => self.coin_control,
                n => self.ports[n as usize],
            },
            0x500 if addr & 0xFFF < 8 => {
                self.irqs &= !(1 << 5);
                self.converted
            }
            0xC00..=0xC03 => self.link[place & 0x7FF],
            _ => 0xFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        let place = addr as usize;
        match addr >> 12 {
            0x390 if addr & 0xFFF < 0x800 => {
                self.sync(at);
                self.sound.dpram_left_w(place & 0x7FF, val);
            }
            0x400 if addr & 0xFFF < 8 => match addr & 7 {
                0 => self.alive = at,
                3 => self.eeprom.wire(val & 0x10 != 0, val & 0x20 != 0, val & 0x40 != 0),
                4 => self.coin_control = val,
                _ => {}
            },
            0x500 if addr & 0xFFF < 8 => {
                self.converted = self.guns.get(place & 7).copied().unwrap_or(0xFF);
                self.ready = at + CONVERSION * self.clock / CLOCK;
            }
            0xC00..=0xC03 => self.link[place & 0x7FF] = val,
            _ => {}
        }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        let word = addr as usize >> 1;
        match addr >> 12 {
            0x300 | 0x301 => self.sprites[word & 0xFFF],
            0x800..=0x80F => self.layers.ram_r(word & 0x7FFF),
            0x830 => self.layers.ctrl_r(word & 0x7FF),
            0x900 | 0x901 => self.palette[word & 0xFFF],
            _ => u16::from_be_bytes([self.read_byte(addr, at), self.read_byte(addr + 1, at)]),
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let word = addr as usize >> 1;
        let put = |to: &mut u16| *to = *to & !mask | val & mask;
        match addr >> 12 {
            0x300 | 0x301 => put(&mut self.sprites[word & 0xFFF]),
            0x800..=0x80F => self.layers.ram_w(word & 0x7FFF, val, mask),
            0x830 => self.layers.ctrl_w(word & 0x7FF, val, mask),
            0x900 | 0x901 => {
                let place = word & 0xFFF;
                put(&mut self.palette[place]);
                self.colours[place] = rgb555(self.palette[place]);
            }
            _ => {
                let [high, low] = val.to_be_bytes();
                if mask & 0xFF00 != 0 {
                    self.write_byte(addr, high, at);
                }
                if mask & 0xFF != 0 {
                    self.write_byte(addr + 1, low, at);
                }
            }
        }
    }
}

const fn rgb555(w: u16) -> [u8; 4] {
    [pal5(w >> 10), pal5(w >> 5), pal5(w), 255]
}

super::kit::bus_020!(Board, 0x10_0000, 0x20_0000, 0x2_0000);

/// The board.
struct GunbusterDriver {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    /// The table of the sprites' tiles: 4 or 16 to each sprite.
    map: Vec<u16>,
    tiles: Vec<u8>,
    pieces: Vec<Piece>,
    clock: FrameClock,
    /// What is left of a frame's samples of the sound board.
    sample: u64,
    samples: Vec<i16>,
    picture: Picture,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl GunbusterDriver {
    fn raise(&mut self, level: u8) {
        self.board.irqs |= 1 << level;
        self.cpu.invalidate_irq_cache();
    }

    /// The reset line, which the watchdog pulls too: RAM keeps what it holds.
    fn reset_line(&mut self) {
        let b = &mut self.board;
        // The F3 System's program lets its sound board go; here nothing holds it.
        b.sound.reset();
        b.sound.set_reset_line(false);
        b.eeprom.power_on();
        (b.irqs, b.coin_control, b.converted, b.ready) = (0, 0, 0, u64::MAX);
        let now = self.cpu.cycles();
        self.cpu.reset(b);
        self.cpu.set_cycles(now);
        (b.alive, b.heard) = (now, now);
    }

    /// Runs the 68EC020 to `until`, with the converter's interrupt on time.
    fn run_to(&mut self, until: u64) {
        while self.cpu.cycles() < until {
            let stop = until.min(self.board.ready).min(self.board.alive + PATIENCE);
            super::kit::run_020("maincpu", &mut self.cpu, &mut self.board, stop);
            let now = self.cpu.cycles();
            if now >= self.board.ready {
                self.board.ready = u64::MAX;
                self.raise(5);
            }
            if now >= self.board.alive + PATIENCE {
                self.reset_line();
            }
        }
    }

    /// Puts the sprites together, the last in RAM behind the others.
    fn read_sprites(&mut self) {
        /// The layers that hide a sprite of each priority: those above the second, third or fourth
        /// layer, or none.
        const HIDDEN: [u16; 4] = [0xFFFC, 0xFFF0, 0xFF00, 0];
        self.pieces.clear();
        for e in self.board.sprites.as_chunks::<8>().0.iter().rev() {
            let tile = usize::from(e[1] & 0x7FFF);
            if tile == 0 {
                continue;
            }
            let mirrored = e[0] & 0x80 != 0;
            let upside = e[6] & 2 == 0;
            let wide = i32::from(e[0] & 0x7F) + 1;
            let tall = i32::from((e[6] & 1) << 6 | e[7] >> 10) + 1;
            let colour = (e[4] & 3) << 6 | e[5] >> 10 | 0x80;
            let around = |v: i32| if v > 0x340 { v - 0x400 } else { v };
            let x = around(i32::from(e[5] & 0x3FF)) - 48;
            let down = i32::from(e[7] & 0x3FF) - 116 + if upside { 0x80 - tall } else { 0 };
            let y = around(down);
            let side = if e[6] & 4 != 0 { 4 } else { 2 };
            for n in 0..side * side {
                let (line, column) = (n / side, n % side);
                let from_x = if mirrored { side - 1 - column } else { column };
                let from_y = if upside { side - 1 - line } else { line };
                let code = self.map[(tile << 2) + (from_y * side + from_x) as usize];
                if code == 0xFFFF {
                    continue;
                }
                let (left, top) = (column * wide / side, line * tall / side);
                self.pieces.push(Piece {
                    code: usize::from(code),
                    pens: colour << 4,
                    flip: (!mirrored, upside),
                    place: (x + left, y + top),
                    size: ((column + 1) * wide / side - left, (line + 1) * tall / side - top),
                    hidden: HIDDEN[usize::from(e[4] >> 2 & 3)],
                });
            }
        }
    }

    fn render(&mut self) {
        self.read_sprites();
        self.picture.clear();
        let order = self.board.layers.layer_order();
        for (n, &layer) in order.iter().enumerate() {
            self.picture.layer(&self.board.layers, layer, n == 0, (1 << n) >> 1);
        }
        self.picture.layer(&self.board.layers, 4, false, 8);
        self.picture.sprites(&self.tiles, &self.pieces);
        self.picture.show(&self.board.colours, &mut self.fb);
        // The cabinet shows its monitor in a mirror.
        for row in self.fb.rgba_mut().as_chunks_mut::<4>().0.as_chunks_mut::<WIDTH>().0 {
            row.reverse();
        }
    }
}

impl ArcadeDriver for GunbusterDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Taito Gunbuster (MC68EC020 @ 16 MHz + TC0480SCP + MC68000 + ES5505)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        const STICK: [(u16, u16); 4] =
            [(ArcadePad::UP, 1), (ArcadePad::DOWN, 2), (ArcadePad::LEFT, 4), (ArcadePad::RIGHT, 8)];
        let b = &mut self.board;
        let [p1, p2] = [input.pads[0], input.pads[1]];
        let fire = |n: usize| {
            let gun = input.guns[n];
            u8::from(gun.fire) | u8::from(gun.second) << 1
        };
        let mut system = low_bits(
            p1,
            &[(ArcadePad::SERVICE, 2), (ArcadePad::COIN, 4), (ArcadePad::START, 0x10)],
        ) & low_bits(p2, &[(ArcadePad::COIN, 8), (ArcadePad::START, 0x20)]);
        if input.service_active || p1.has(ArcadePad::TEST) {
            system &= !1;
        }
        // Bit 0 of the fourth register stops the game while it is set.
        b.ports = [
            low_bits(p2, &STICK) as u8,
            0xFF,
            low_bits(p1, &STICK) as u8 & !(fire(0) << 4 | fire(1) << 6),
            0x7E,
            0xFF,
            0xFF,
            0xFF,
            system as u8,
        ];
        for n in 0..2 {
            let gun = input.guns[n];
            b.guns[n * 2] = gun.scale_x(0, 0xFF) as u8;
            b.guns[n * 2 + 1] = gun.scale_y(0xFF, 0) as u8;
        }

        // A frame starts at vertical blank.
        let (start, end) = self.clock.bounds(self.cpu.cycles());
        let first = self.cpu.cycles();
        if start.is_some() {
            self.raise(4);
        }
        for n in 1..=SLICES {
            let at = first + (end - first) * n / SLICES;
            self.run_to(at);
            self.board.sync(at);
        }

        let b = &mut self.board;
        let due = (end - first) * b.sound.sample_rate_hz() as u64 + self.sample;
        self.sample = due % b.clock;
        self.samples.clear();
        for _ in 0..due / b.clock {
            let (l, r) = b.sound.step_sample();
            self.samples.extend([l, r]);
        }
        self.mixer.begin_frame(self.clock.out_samples());
        if render_audio {
            self.mixer.mix_resampled_stereo(&self.samples, 376);
        }
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.render();
        }
    }

    fn light_guns(&self) -> usize {
        2
    }

    fn game_draws_sights(&self) -> bool {
        true
    }

    /// The left stick walks.
    fn gun_right_stick_only(&self, _player: usize) -> bool {
        true
    }

    fn left_stick_is_pad(&self) -> bool {
        true
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        b.ram.fill(0);
        b.sprites.fill(0);
        b.palette.fill(0);
        b.colours.fill([0, 0, 0, 255]);
        b.layers.reset();
        b.link.fill(0);
        b.rest = 0;
        self.reset_line();
        self.clock.reset();
        self.sample = 0;
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: WIDTH as u32, height: HEIGHT as u32, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.clock.set_speed(config.cpu_speed_percent);
        self.board.clock = self.clock.now();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GUNB", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            io.bytes(&mut b.ram);
            if !super::kit::rams(io, &mut [&mut b.sprites, &mut b.palette]) {
                return;
            }
            b.layers.state(io);
            io.bytes(&mut b.link);
            b.eeprom.state(io);
            b.sound.state(io);
            b.heard.state(io);
            b.rest.state(io);
            b.irqs.state(io);
            b.coin_control.state(io);
            b.converted.state(io);
            b.ready.state(io);
            b.alive.state(io);
            self.clock.state(io);
            self.sample.state(io);
            if io.loading() {
                for (to, &word) in b.colours.iter_mut().zip(&b.palette) {
                    *to = rgb555(word);
                }
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.board.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.board.eeprom.load(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.ram)
    }
}

/// 16x16 tiles, a ROM to each bit of a pixel, the highest first.
fn decode(rom: &[u8]) -> Vec<u8> {
    let plane = rom.len() / 4;
    let mut out = vec![0; plane / 32 * 256];
    for (n, pixel) in out.iter_mut().enumerate() {
        let (place, bit) = (n / 8, 7 - n % 8);
        *pixel = (0..4).fold(0, |pen, p| pen << 1 | rom[p * plane + place] >> bit & 1);
    }
    out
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
    let mut layers = Tc0480Scp::new(decode_16x16_4bpp_packed_lsb(region("tc0480scp")?));
    (layers.x_offset, layers.y_offset, layers.text_xoffs, layers.text_yoffs) = (0x20, 8, -1, -1);
    let mut samples = region("taito_en:ensoniq")?.to_vec();
    samples.resize(0x80_0000, 0);
    // The first ROM is at the third one's place too.
    samples.copy_within(..0x20_0000, 0x40_0000);
    let mut eeprom = Eeprom93c46::new();
    if let Some(factory) = rom_set.region("eeprom") {
        eeprom.load(factory);
    }
    let table = region("spritemap")?.as_chunks::<2>().0;
    let mut map: Vec<u16> = table.iter().map(|&b| u16::from_le_bytes(b)).collect();
    map.resize(0x4_0000, 0xFFFF);
    let mut rom = region("maincpu")?.to_vec();
    rom.resize(0x10_0000, 0xFF);
    let mut driver = GunbusterDriver {
        desc: rom_set.desc,
        cpu: Cpu::new(Model::Mc68ec020),
        board: Board {
            rom,
            ram: vec![0; 0x2_0000],
            sprites: vec![0; 0x1000],
            palette: vec![0; 0x1000],
            colours: vec![[0, 0, 0, 255]; 0x1000],
            layers,
            link: vec![0; 0x800],
            eeprom,
            sound: Box::new(TaitoEn::new(region("taito_en:audiocpu")?.to_vec(), samples)),
            heard: 0,
            rest: 0,
            clock: CLOCK,
            irqs: 0,
            ports: [0xFF; 8],
            coin_control: 0,
            guns: [0x80; 4],
            converted: 0,
            ready: u64::MAX,
            alive: 0,
        },
        map,
        tiles: decode(region("sprites")?),
        pieces: Vec::with_capacity(0x1000),
        clock: FrameClock::new(CLOCK, 6_000),
        sample: 0,
        samples: Vec::with_capacity(2048),
        picture: Picture::new(HEIGHT),
        fb: Framebuffer::new(WIDTH as u32, HEIGHT as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
