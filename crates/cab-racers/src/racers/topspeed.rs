//! Top Speed (Full Throttle), Taito 1987: two 68000s, two PC080SN for the road and the scenery, zoomed
//! sprites, and a Z80 with a YM2151 and two MSM5205. From MAME 0.289's `taito/topspeed.cpp`
//! (BSD-3-Clause, David Graves) and `pc080sn.cpp` (BSD-3-Clause, Nicola Salmoria).
//!
//! The first 68000 runs the game and the second reads the controls and drives the cabinet's motors;
//! they talk through shared RAM.

use cab_board::ControlHint;
use cab_board::drive::{self, Drive, LowHigh, Shifter};
use cab_rom::LoadedRomSet;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use cab_taito::taito::chips::{Pc080Sn, Tc0140Syt, decode_8x8_4bpp_packed_msb, pal5bit};
use forge_msm5205::{BitWidth, Msm5205};
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;

use super::chunks::{Canvas, Place, planes};
use super::machine::{Board, Frame, Machine};
use super::roms::take;
pub use super::topspeed_roms::ROM_SETS as SETS;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput};

/// The board's name.
pub const DRIVER_ID: &str = "taito_topspeed";
const CLOCK: u64 = 8_000_000;
const Z80: u64 = 4_000_000;
/// MAME 0.289's measure of the screen.
const RATE: (u64, u64) = (600_532, 10_000);
/// Turns of the processors in a picture.
const TURNS: u64 = 64;
/// Z80 cycles of a sample of the YM2151, which shares its clock, and of the first MSM5205, at 8 kHz.
const SAMPLE: u64 = 64;
const SPEECH: u64 = 500;

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Taito Top Speed", create };

/// An MSM5205 and its place in its ROM.
struct Voice {
    chip: Msm5205,
    rom: Vec<u8>,
    at: u16,
    low: bool,
    stopped: bool,
}

impl Voice {
    fn new(rom: Vec<u8>) -> Self {
        let mut chip = Msm5205::new();
        chip.set_bit_width(BitWidth::Bit4);
        chip.set_reset(true);
        Self { chip, rom, at: 0, low: false, stopped: false }
    }

    fn step(&mut self) {
        if !self.stopped {
            let b = self.rom.get(usize::from(self.at)).copied().unwrap_or(0);
            self.chip.write_data(if self.low { b & 15 } else { b >> 4 });
            if self.low {
                self.at = self.at.wrapping_add(1);
            }
            self.low = !self.low;
        }
        self.chip.step_vck();
    }

    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.at.state(io);
        self.low.state(io);
        self.stopped.state(io);
    }
}

/// The sound board without its Z80.
struct Sound {
    rom: Vec<u8>,
    ram: Box<[u8; 0x1000]>,
    bank: u8,
    link: Tc0140Syt,
    nmi: bool,
    music: Box<Ym2151>,
    voices: [Voice; 2],
    /// The volumes of the voices and of the YM2151's two sides.
    volumes: [u8; 4],
    /// The counter chip's first channel, which paces the second voice: its control word, its count, and
    /// whether a count comes next. The voice plays at every second end.
    control: u8,
    count: u8,
    counts: bool,
    second: bool,
    /// Cycles to the next ends of the two voices' clocks, and those that the sound is made up to.
    due: [u64; 2],
    made: u64,
    /// The processors' speed in percent: the chips' clocks do not follow it.
    speed: u64,
    streams: [Stream; 2],
    out: [Vec<i16>; 2],
}

impl Sound {
    fn new(rom: Vec<u8>, voices: [Vec<u8>; 2]) -> Self {
        let stream = Stream::new(Z80 / SAMPLE, DEFAULT_SAMPLE_RATE);
        Self {
            rom,
            ram: Box::new([0; 0x1000]),
            bank: 0,
            link: Tc0140Syt::new(),
            nmi: false,
            music: Box::new(Ym2151::new()),
            voices: voices.map(Voice::new),
            volumes: [0; 4],
            control: 0,
            count: 0,
            counts: false,
            second: false,
            due: [SPEECH, u64::MAX],
            made: 0,
            speed: 100,
            streams: [stream.clone(), stream],
            out: [Vec::with_capacity(1200), Vec::with_capacity(1200)],
        }
    }

    /// Cycles between two ends of the counter.
    fn period(&self) -> u64 {
        let by = if self.control & 0x20 != 0 { 256 } else { 16 };
        by * if self.count == 0 { 256 } else { u64::from(self.count) }
    }

    /// Makes the sound up to cycle `until` of the Z80.
    fn hear(&mut self, until: u64) {
        let until = until * 100 / self.speed;
        while self.made + SAMPLE <= until {
            self.made += SAMPLE;
            while self.due[0] <= self.made {
                self.due[0] += SPEECH;
                self.voices[0].step();
            }
            while self.due[1] <= self.made {
                self.due[1] += self.period();
                self.second = !self.second;
                if self.second {
                    let v = &mut self.voices[1];
                    let was = v.at;
                    v.step();
                    if was >> 8 == 0x0F && v.at >> 8 == 0x10 {
                        // The engine's samples go round.
                        v.at = 0;
                        v.chip.set_reset(true);
                        v.chip.set_reset(false);
                    }
                }
            }
            let (l, r) = self.music.step_sample();
            let of = |v: i16, volume: u8| i32::from(v) * i32::from(volume) / 255;
            // The voices at MAME's level, measured: the first a little and the engine's half as loud as
            // the chip's core.
            let voices = of(self.voices[0].chip.output(), self.volumes[0]) * 3 / 4
                + of(self.voices[1].chip.output(), self.volumes[1]) / 2;
            for (out, (music, volume)) in
                self.out.iter_mut().zip([(l, self.volumes[2]), (r, self.volumes[3])])
            {
                out.push((of(music, volume) * MUSIC + voices).clamp(-32_768, 32_767) as i16);
            }
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        self.ram.state(io);
        self.bank.state(io);
        self.link.state(io);
        self.nmi.state(io);
        self.music.state(io);
        for v in &mut self.voices {
            v.state(io);
        }
        self.volumes.state(io);
        self.control.state(io);
        self.count.state(io);
        self.counts.state(io);
        self.second.state(io);
        self.due.state(io);
        self.made.state(io);
        self.streams.state(io);
        self.out.state(io);
    }
}

/// The YM2151's core gives a quarter of the chip's level.
const MUSIC: i32 = 4;

impl forge_z80::Bus for Sound {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0x0000..=0x3FFF => self.rom[a],
            0x4000..=0x7FFF => {
                let base = if self.bank == 0 { 0 } else { usize::from(self.bank) * 0x4000 };
                self.rom.get(base + a - 0x4000).copied().unwrap_or(0)
            }
            0x8000..=0x8FFF => self.ram[a - 0x8000],
            0x9000 | 0x9001 => {
                self.hear(at);
                self.music.read_port(address as u8 & 1)
            }
            0xA001 => self.link.slave_comm_r(),
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x8000..=0x8FFF => self.ram[usize::from(address - 0x8000)] = value,
            0x9000 | 0x9001 => {
                self.hear(at);
                self.music.write_port(address as u8 & 1, value);
                self.bank = self.music.ct & 3;
            }
            0xA000 => self.link.slave_port_w(value),
            0xA001 => self.link.slave_comm_w(value),
            0xB000..=0xCFFF => {
                self.hear(at);
                let v = &mut self.voices[usize::from(address >= 0xC000)];
                match address >> 8 & 0x0E {
                    0 => v.at = u16::from(value) << 8,
                    4 => {
                        v.stopped = false;
                        v.chip.set_reset(false);
                    }
                    8 => {
                        (v.stopped, v.low) = (true, false);
                        v.chip.set_reset(true);
                    }
                    _ => {}
                }
            }
            0xD000..=0xDFFF if address & 0x1FF == 0 => {
                self.hear(at);
                self.volumes[usize::from(address >> 9 & 3)] = value;
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        if port & 0xFF == 0 {
            self.hear(at);
            if self.counts {
                (self.count, self.counts) = (value, false);
                if self.due[1] == u64::MAX {
                    self.due[1] = at * 100 / self.speed + self.period();
                }
            } else if value & 1 != 0 {
                (self.control, self.counts) = (value, value & 4 != 0);
                if value & 2 != 0 {
                    self.due[1] = u64::MAX;
                }
            }
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.hear(at);
        self.music.irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.hear(at);
        if self.music.irq() {
            return at;
        }
        match self.music.samples_to_irq() {
            u32::MAX => u64::MAX,
            n => ((self.made + u64::from(n) * SAMPLE) * self.speed).div_ceil(100).max(at),
        }
    }

    fn nmi(&mut self, _at: u64) -> bool {
        let was = std::mem::replace(&mut self.nmi, self.link.nmi_asserted());
        self.nmi && !was
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.link.nmi_asserted() == self.nmi { u64::MAX } else { at }
    }
}

/// The memory of the two 68000s.
struct Shared {
    rom: Vec<u8>,
    sub_rom: Vec<u8>,
    ram: Box<[u16; 0x8000]>,
    work: Box<[u16; 0x8000]>,
    palette: Box<[u16; 0x2000]>,
    sprites: Box<[u16; 0x800]>,
    map: Box<[u16; 0x8000]>,
    /// The scenery's tilemaps and the road's.
    tiles: [Pc080Sn; 2],
    sound: Sound,
    sound_reset: bool,
    /// The I/O chip's port, and what its ports read.
    port: u8,
    ports: [u8; 4],
    steer: u16,
    /// A number that the motors' board changes at every look.
    motor: u16,
    irq: [bool; 2],
}

impl Shared {
    fn word(&mut self, n: usize, address: u32) -> u16 {
        let i = (address >> 1) as usize;
        let rom =
            |m: &[u8]| m.get(i * 2..i * 2 + 2).map_or(0, |b| u16::from_be_bytes([b[0], b[1]]));
        match (n, address >> 16 & 0xFF) {
            (0, 0x00..=0x0F) => rom(&self.rom),
            (1, 0x00 | 0x01) => rom(&self.sub_rom),
            (_, 0x40) => self.ram[i & 0x7FFF],
            (0, 0x50) => self.palette[i & 0x1FFF],
            (0, 0x7E) if i & 1 != 0 => u16::from(self.sound.link.master_comm_r()),
            (0, 0x80) => self.work[i & 0x7FFF],
            (0, 0xA0) => self.tiles[0].ram_r(i & 0x7FFF),
            (0, 0xB0) => self.tiles[1].ram_r(i & 0x7FFF),
            (0, 0xD0) => self.sprites[i & 0x7FF],
            (0, 0xE0) => self.map[i & 0x7FFF],
            (1, 0x88) if i & 1 != 0 => u16::from(self.port),
            (1, 0x88) => u16::from(match self.port {
                0x0C => self.steer as u8,
                0x0D => (self.steer >> 8) as u8,
                p @ 0..=3 => self.ports[usize::from(p)],
                _ => 0,
            }),
            (1, 0x90) => match i & 0x1FF {
                0 => {
                    self.motor = self.motor >> 1 ^ if self.motor & 1 != 0 { 0xB400 } else { 0 };
                    self.motor & 0xFF
                }
                0x101 => 0x55,
                _ => 0,
            },
            _ => 0,
        }
    }

    fn set_word(&mut self, n: usize, address: u32, value: u16, mask: u16) {
        let i = (address >> 1) as usize;
        let put = |m: &mut u16| *m = *m & !mask | value & mask;
        match (n, address >> 16 & 0xFF) {
            (_, 0x40) => put(&mut self.ram[i & 0x7FFF]),
            (0, 0x50) => put(&mut self.palette[i & 0x1FFF]),
            (0, 0x7E) if mask & 0xFF != 0 => {
                if i & 1 == 0 {
                    self.sound.link.master_port_w(value as u8);
                } else if self.sound.link.master_comm_w(value as u8) {
                    self.sound_reset = true;
                }
            }
            (0, 0x80) => put(&mut self.work[i & 0x7FFF]),
            (0, 0xA0) => self.tiles[0].ram_w(i & 0x7FFF, value, mask),
            (0, 0xB0) => self.tiles[1].ram_w(i & 0x7FFF, value, mask),
            (0, high @ (0xA2 | 0xA4 | 0xA5 | 0xB2 | 0xB4 | 0xB5)) => {
                let t = &mut self.tiles[usize::from(high >= 0xB0)];
                match high & 15 {
                    2 => t.yscroll_w(i & 1, value, mask),
                    4 => t.xscroll_w(i & 1, value, mask),
                    _ => t.ctrl_w(i & 1, value, mask),
                }
            }
            (0, 0xD0) => put(&mut self.sprites[i & 0x7FF]),
            (0, 0xE0) => put(&mut self.map[i & 0x7FFF]),
            (1, 0x88) if i & 1 != 0 && mask & 0xFF != 0 => self.port = value as u8,
            _ => {}
        }
    }
}

/// The bus of the first or the second 68000.
struct Wires<'a>(usize, &'a mut Shared);

impl forge_m68000::Bus for Wires<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.1.word(self.0, addr & 0xFF_FFFE).to_be_bytes()[(addr & 1) as usize]
    }

    #[inline]
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.1.word(self.0, addr & 0xFF_FFFE)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let mask = if addr & 1 == 0 { 0xFF00 } else { 0xFF };
        self.1.set_word(self.0, addr & 0xFF_FFFE, u16::from_be_bytes([val; 2]), mask);
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.1.set_word(self.0, addr & 0xFF_FFFE, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.1.irq[self.0] { 6 - self.0 as u8 } else { 0 }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.1.irq[self.0] = false;
        None
    }
}

struct TopSpeed {
    cpus: [forge_m68000::Cpu; 2],
    z80: forge_z80::Cpu,
    shared: Shared,
    sprite_rom: Vec<u8>,
    canvas: Canvas,
    gear: LowHigh,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let tiles = decode_8x8_4bpp_packed_msb(&take(set, "pc080sn")?);
    let mut chip = Pc080Sn::new(tiles, false);
    chip.y_offset = 8;
    fn zeroed<const N: usize>() -> Box<[u16; N]> {
        vec![0; N].into_boxed_slice().try_into().expect("its size")
    }
    let sound = Sound::new(take(set, "audiocpu")?, [take(set, "adpcm_0")?, take(set, "adpcm_1")?]);
    let mut b = TopSpeed {
        cpus: [forge_m68000::Cpu::new(), forge_m68000::Cpu::new()],
        z80: crate::z80::power_on(),
        shared: Shared {
            rom: take(set, "maincpu")?,
            sub_rom: take(set, "subcpu")?,
            ram: zeroed(),
            work: zeroed(),
            palette: zeroed(),
            sprites: zeroed(),
            map: zeroed(),
            tiles: [chip.clone(), chip],
            sound,
            sound_reset: false,
            port: 0,
            ports: [0xFF; 4],
            steer: 0,
            motor: 1,
            irq: [false; 2],
        },
        sprite_rom: take(set, "sprites")?,
        canvas: Canvas::new(320, 240, 16),
        gear: LowHigh::default(),
    };
    b.reset();
    Ok(Box::new(Machine::new(set.desc, b, config, RATE, *b"TTOP")))
}

/// A pixel of the road in the colours that its line's control word chooses: it makes the lines and the
/// ground move.
fn road_pen(pen: u16, control: u16) -> u16 {
    let mut body = (pen & 0x7FF0) + 4;
    let mut ground = body + 1;
    let mut pen = pen;
    let kind = pen & 15;
    if control & 0xFFE0 == 0xFFE0 {
        // In a tunnel.
        pen += 10;
        body += 10;
        ground += 10;
    } else {
        if control & 0x10 != 0 {
            body += 5;
        }
        if control & 0x02 != 0 {
            ground += 5;
        }
    }
    match kind {
        1 | 2 if control & 0x08 != 0 => body,
        3 if control & 0x04 != 0 => body,
        4 => body,
        5 => ground,
        _ => pen,
    }
}

impl TopSpeed {
    fn inputs(&mut self, input: &FrameInput, config: &DriverConfig) {
        // The pedals' three bits are a Gray code.
        const GRAY: [u8; 8] = [0, 1, 3, 2, 6, 7, 5, 4];
        let has = |b: u16| input.pads[0].has(b);
        let d = Drive::read(input, 0);
        self.gear.step(d);
        let low = |on: bool, bit: u8| if on { 0 } else { 1 << bit };
        let high = |on: bool, bit: u8| if on { 1 << bit } else { 0 };
        let test = input.service_active || has(ArcadePad::TEST);
        let mut dips = [0xFFu8; 2];
        if test {
            dips[0] &= !4;
        }
        if config.difficulty != Difficulty::Default {
            // Easy, medium, hard and hardest are 2, 3, 1 and 0.
            let hard = [2, 2, 3, 1, 0][config.difficulty.to_index().min(5) - 1];
            dips[1] = dips[1] & !3 | hard;
        }
        for (dip, set) in dips.iter_mut().zip([config.dip_a, config.dip_b]) {
            if set != 0 {
                *dip = set;
            }
        }
        let s = &mut self.shared;
        s.ports[..2].copy_from_slice(&dips);
        s.ports[2] = 3
            | high(input.pads[1].has(ArcadePad::COIN), 2)
            | high(has(ArcadePad::COIN), 3)
            | low(has(ArcadePad::SERVICE), 4)
            | GRAY[usize::from(d.brake_in(0, 7))] << 5;
        s.ports[3] = 6
            | low(d.extra[0], 0)
            | low(has(ArcadePad::START), 3)
            | low(self.gear.high(), 4)
            | GRAY[usize::from(d.gas_in(0, 7))] << 5;
        s.steer = 0xFF80u16.wrapping_add(u16::from(d.steer_in(0, 0xFF)));
    }

    /// A road layer, whose colours `control` chooses line by line.
    fn road(&mut self, chip: usize, layer: usize, control: usize, priority: u8) {
        let t = &self.shared.tiles[chip];
        let (scroll_x, scroll_y) = (t.ctrl[layer], t.ctrl[2 + layer]);
        let base = layer * 0x4000;
        for y in 0..240usize {
            let row = y as i32 + 16 - i32::from(scroll_y as i16) - 8;
            let source = (row & 0x1FF) as usize;
            let line = (source as i32 + i32::from(scroll_y as i16)) as usize & 0x1FF;
            let control = self.shared.work[control + ((line + 8 - 2) & 0xFF)];
            let shift = i32::from(scroll_x as i16) + i32::from(t.ram[base + 0x2000 + line] as i16);
            for x in 0..320usize {
                let sx = ((x as i32 + 16 - shift) & 0x1FF) as usize;
                let at = base + ((source >> 3) * 64 + (sx >> 3)) * 2;
                let (attribute, code) = (t.ram[at], usize::from(t.ram[at + 1] & 0x3FFF));
                let px = if attribute & 0x4000 != 0 { 7 - (sx & 7) } else { sx & 7 };
                let py = if attribute & 0x8000 != 0 { 7 - (source & 7) } else { source & 7 };
                let pen = t.gfx[code % t.tile_count * 64 + py * 8 + px];
                if pen != 0 {
                    let pen = (attribute & 0x1FF) << 4 | u16::from(pen);
                    let to = y * 320 + x;
                    self.canvas.pens[to] = road_pen(pen, control);
                    self.canvas.priority[to] |= priority;
                }
            }
        }
    }

    fn tiles(&mut self, chip: usize, layer: usize, opaque: bool, priority: u8) {
        let c = &mut self.canvas;
        self.shared.tiles[chip].draw_layer(
            &mut c.pens,
            &mut c.priority,
            320,
            240,
            0,
            16,
            layer,
            opaque,
            priority,
            0xFF,
        );
    }

    fn sprites(&mut self) {
        for entry in self.shared.sprites.as_chunks::<4>().0 {
            let [first, second, third, fourth] = *entry;
            let y = i32::from(first & 0x1FF);
            if y == 0x180 {
                break;
            }
            let (wide, tall) = (i32::from(second & 0x7F) + 1, i32::from(first >> 9) + 1);
            let signed = |v: i32| if v > 0x140 { v - 0x200 } else { v };
            let (x, y) = (signed(i32::from(third & 0x1FF)), signed(y + 3 + (128 - tall)));
            let flip = (third & 0x4000 != 0, second & 0x8000 != 0);
            let behind = if third & 0x8000 != 0 { 0xFFFC } else { 0xFF00 };
            let map = usize::from(fourth & 0xFF) << 7;
            for n in 0..128 {
                let (k, j) = (n % 8, n / 8);
                let px = if flip.0 { 7 - k } else { k };
                let py = if flip.1 { 15 - j } else { j };
                let code = self.shared.map[map + (py * 8 + px) as usize];
                if code & 0x8000 != 0 {
                    continue;
                }
                let (x0, x1) = (k * wide / 8, (k + 1) * wide / 8);
                let (y0, y1) = (j * tall / 16, (j + 1) * tall / 16);
                let place = Place {
                    x: x + x0,
                    y: y + y0,
                    width: x1 - x0,
                    height: y1 - y0,
                    color: fourth >> 8 << 4,
                    flip,
                    behind,
                };
                let rom = &self.sprite_rom;
                self.canvas.tile(place, 8, |row| {
                    let lane = rom.len() / 8;
                    let at = (usize::from(code) * 8 + row) % lane;
                    // The first two ROMs have the highest plane.
                    planes((0..4).map(|p| {
                        let plane = (3 - p) * 2;
                        [rom[plane * lane + at], rom[(plane + 1) * lane + at]]
                    }))
                });
            }
        }
    }
}

impl Board for TopSpeed {
    fn summary(&self) -> String {
        "Taito Top Speed: 2x 68000 at 8 MHz, 2x PC080SN, Z80, YM2151, 2x MSM5205".to_string()
    }

    fn run(&mut self, frame: Frame, input: &FrameInput, config: &DriverConfig) {
        self.inputs(input, config);
        if frame.index > 0 {
            self.shared.irq = [true; 2];
        }
        for turn in 1..=TURNS {
            let end = frame.part(CLOCK, turn, TURNS);
            for (n, tag) in [crate::trace::MAIN, "subcpu"].into_iter().enumerate() {
                let cpu = &mut self.cpus[n];
                cpu.invalidate_irq_cache();
                crate::trace::run_m68k_as(tag, cpu, &mut Wires(n, &mut self.shared), end, |_| true);
            }
            let end = frame.part(Z80, turn, TURNS);
            let s = &mut self.shared;
            if std::mem::take(&mut s.sound_reset) {
                let now = self.z80.cycles();
                self.z80.reset();
                self.z80.set_cycles(now);
            }
            if s.sound.link.sound_reset {
                self.z80.set_cycles(end);
            } else {
                crate::trace::run_z80_as("audiocpu", &mut self.z80, &mut s.sound, end);
            }
        }
    }

    fn mix(&mut self, frame: Frame, mixer: &mut AudioMixer) {
        let s = &mut self.shared.sound;
        s.hear(frame.part(Z80, 1, 1));
        for (stream, out) in s.streams.iter_mut().zip(&mut s.out) {
            stream.push(out.drain(..));
        }
        mixer.mix_stereo_streams(&mut s.streams, 1 << 16);
    }

    fn draw(&mut self, rgba: &mut [[u8; 4]]) {
        self.canvas.clear();
        self.tiles(1, 1, true, 1);
        self.road(1, 0, 0, 2);
        self.road(0, 1, 0x100, 4);
        self.tiles(0, 0, false, 8);
        self.sprites();
        for (px, &pen) in rgba.iter_mut().zip(&self.canvas.pens) {
            let v = self.shared.palette[usize::from(pen & 0x1FFF)];
            *px = [pal5bit(v), pal5bit(v >> 5), pal5bit(v >> 10), 0xFF];
        }
    }

    fn reset(&mut self) {
        let s = &mut self.shared;
        for memory in [&mut s.ram, &mut s.work, &mut s.map] {
            memory.fill(0);
        }
        s.palette.fill(0);
        s.sprites.fill(0);
        s.tiles.iter_mut().for_each(Pc080Sn::reset);
        let voices = s.sound.voices.each_mut().map(|v| std::mem::take(&mut v.rom));
        let speed = s.sound.speed;
        s.sound = Sound { speed, ..Sound::new(std::mem::take(&mut s.sound.rom), voices) };
        (s.port, s.motor, s.irq, s.sound_reset) = (0, 1, [false; 2], false);
        for (n, cpu) in self.cpus.iter_mut().enumerate() {
            *cpu = forge_m68000::Cpu::new();
            cpu.reset(&mut Wires(n, s));
        }
        self.z80 = crate::z80::power_on();
        self.gear.reset();
    }

    fn set_speed(&mut self, frame: Frame) {
        for cpu in &mut self.cpus {
            cpu.set_cycles(frame.part(CLOCK, 0, 1));
        }
        self.z80.set_cycles(frame.part(Z80, 0, 1));
        self.shared.sound.speed = frame.speed;
    }

    fn state(&mut self, io: &mut StateIo) {
        for cpu in &mut self.cpus {
            cpu.state(io);
        }
        self.z80.state(io);
        let s = &mut self.shared;
        s.ram.state(io);
        s.work.state(io);
        s.palette.state(io);
        s.sprites.state(io);
        s.map.state(io);
        for t in &mut s.tiles {
            t.state(io);
        }
        s.sound.state(io);
        s.sound_reset.state(io);
        s.port.state(io);
        s.ports.state(io);
        s.steer.state(io);
        s.motor.state(io);
        s.irq.state(io);
        self.gear.state(io);
    }

    fn ram_words(&self) -> Option<&[u16]> {
        Some(&self.shared.ram[..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        drive::hints(Shifter::LowHigh, true, &["nitro"])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_road_takes_its_body_colour_where_its_line_says_and_its_ground_colour_always() {
        assert_eq!(road_pen(0x0123, 0), 0x0123);
        assert_eq!(road_pen(0x0121, 0x08), 0x0124);
        assert_eq!(road_pen(0x0125, 0), 0x0125);
        assert_eq!(road_pen(0x0125, 0x02), 0x012A);
        assert_eq!(road_pen(0x0124, 0xFFE0), 0x012E);
    }
}
