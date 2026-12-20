//! American Speedway, Enerdyne 1987: two Z80s at 3 MHz, one tilemap of 2-bit tiles and sprites, a
//! YM2151, and wheels that report how far they turned. From MAME 0.289's `misc/amspdwy.cpp`
//! (BSD-3-Clause, Luca Elia).

use cab_board::ControlHint;
use cab_board::drive::{self, Drive, Shifter};
use cab_rom::LoadedRomSet;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;

pub use super::amspdwy_roms::ROM_SETS as SETS;
use super::machine::{Board, Frame, Machine};
use super::roms::take;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput};

/// The board's name.
pub const DRIVER_ID: &str = "amspdwy";
const CLOCK: u64 = 3_000_000;
const RATE: (u64, u64) = (60, 1);
/// Turns of the two processors in a picture: MAME runs them in step.
const TURNS: u64 = 256;
/// Cycles of a sample of the YM2151, which shares the processors' clock.
const SAMPLE: u64 = 64;

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Enerdyne American Speedway", create };

/// What both processors reach.
struct Shared {
    rom: Vec<u8>,
    sound_rom: Vec<u8>,
    tracks: Vec<u8>,
    palette: [u8; 32],
    video: [u8; 0x400],
    color: [u8; 0x400],
    spare: [u8; 0x400],
    sprites: [u8; 0x100],
    ram: [u8; 0x800],
    sound_ram: [u8; 0x2000],
    flip: bool,
    music: Box<Ym2151>,
    latch: u8,
    pending: bool,
    nmi: bool,
    /// The main processor's interrupt, at each blank.
    irq: bool,
    /// Each wheel's count, the count at its last read and what that read gave.
    dial: [u16; 2],
    dial_seen: [u16; 2],
    dial_out: [u8; 2],
    /// The coins and the switches.
    coins: [bool; 2],
    pedals: u8,
    dips: [u8; 2],
    made: u64,
    speed: u64,
    streams: [Stream; 2],
    out: [Vec<i16>; 2],
}

impl Shared {
    fn hear(&mut self, at: u64) {
        let at = at * 100 / self.speed;
        while self.made + SAMPLE <= at {
            self.made += SAMPLE;
            let (l, r) = self.music.step_sample();
            // The chip's core gives a quarter of its level.
            for (out, v) in self.out.iter_mut().zip([l, r]) {
                out.push((i32::from(v) * 4).clamp(-32_768, 32_767) as i16);
            }
        }
    }

    /// A wheel: the size of its last turn in the low four bits and its way in bit 4, as long as it
    /// does not turn again.
    fn wheel(&mut self, n: usize) -> u8 {
        let now = self.dial[n];
        if now != self.dial_seen[n] {
            let delta = now.wrapping_sub(self.dial_seen[n]) as i16;
            self.dial_out[n] = if delta > 0 {
                (delta & 15) as u8
            } else {
                (delta.wrapping_neg() & 15) as u8 | 0x10
            };
            self.dial_seen[n] = now;
        }
        self.dial_out[n] | if self.coins[n] { 0x80 } else { 0 }
    }
}

/// The main processor.
struct Main<'a>(&'a mut Shared);

impl forge_z80::Bus for Main<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let s = &mut *self.0;
        let a = usize::from(address);
        match address {
            0x0000..=0x7FFF => s.rom[a],
            0x8000..=0x801F => s.palette[a & 31],
            0x9000..=0x97FF => s.video[a & 0x3FF],
            0x9800..=0x9BFF => s.color[a & 0x3FF],
            0x9C00..=0x9FFF => s.spare[a & 0x3FF],
            0xA000 => s.dips[0],
            0xA400 => s.dips[1],
            0xA800 => s.wheel(0),
            0xAC00 => s.wheel(1),
            0xB400 => {
                s.hear(at);
                s.music.read_port(1) & !0x30 | s.pedals
            }
            0xC000..=0xC0FF => s.sprites[a & 0xFF],
            0xE000..=0xE7FF => s.ram[a & 0x7FF],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let s = &mut *self.0;
        let a = usize::from(address);
        match address {
            0x8000..=0x801F => s.palette[a & 31] = value,
            0x9000..=0x97FF => s.video[a & 0x3FF] = value,
            0x9800..=0x9BFF => s.color[a & 0x3FF] = value,
            0x9C00..=0x9FFF => s.spare[a & 0x3FF] = value,
            0xA400 => s.flip = !s.flip,
            0xB400 => (s.latch, s.pending) = (value, true),
            0xC000..=0xC0FF => s.sprites[a & 0xFF] = value,
            0xE000..=0xE7FF => s.ram[a & 0x7FF] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        self.0.tracks[usize::from(port & 0x7FFF)]
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.irq
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        // Held until taken.
        self.0.irq = false;
        0xFF
    }
}

/// The sound processor.
struct Sound<'a>(&'a mut Shared);

impl forge_z80::Bus for Sound<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let s = &mut *self.0;
        match address {
            0x0000..=0x7FFF => s.sound_rom[usize::from(address)],
            0x9000 => {
                s.pending = false;
                s.latch
            }
            0xA000 | 0xA001 => {
                s.hear(at);
                s.music.read_port(address as u8 & 1)
            }
            0xC000..=0xDFFF => s.sound_ram[usize::from(address & 0x1FFF)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        let s = &mut *self.0;
        match address {
            0xA000 | 0xA001 => {
                s.hear(at);
                s.music.write_port(address as u8 & 1, value);
            }
            0xC000..=0xDFFF => s.sound_ram[usize::from(address & 0x1FFF)] = value,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.0.hear(at);
        self.0.music.irq()
    }

    fn nmi(&mut self, _at: u64) -> bool {
        let s = &mut *self.0;
        let fell = s.pending && !s.nmi;
        s.nmi = s.pending;
        fell
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.pending != self.0.nmi { at } else { u64::MAX }
    }
}

struct Speedway {
    cpus: [forge_z80::Cpu; 2],
    shared: Shared,
    /// The 2-bit pixels of the 512 tiles.
    tiles: Vec<u8>,
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let gfx = take(set, "gfx1")?;
    let half = gfx.len() / 2;
    let mut tiles = vec![0; half * 8];
    for (i, px) in tiles.iter_mut().enumerate() {
        let (byte, bit) = (i / 8, 7 - i % 8);
        *px = (gfx[byte] >> bit & 1) << 1 | gfx[half + byte] >> bit & 1;
    }
    let stream = Stream::new(CLOCK / SAMPLE, DEFAULT_SAMPLE_RATE);
    let mut b = Speedway {
        cpus: [crate::z80::power_on(), crate::z80::power_on()],
        shared: Shared {
            rom: take(set, "maincpu")?,
            sound_rom: take(set, "audiocpu")?,
            tracks: take(set, "tracks")?,
            palette: [0; 32],
            video: [0; 0x400],
            color: [0; 0x400],
            spare: [0; 0x400],
            sprites: [0; 0x100],
            ram: [0; 0x800],
            sound_ram: [0; 0x2000],
            flip: false,
            music: Box::new(Ym2151::new()),
            latch: 0,
            pending: false,
            nmi: false,
            irq: false,
            dial: [0; 2],
            dial_seen: [0; 2],
            dial_out: [0; 2],
            coins: [false; 2],
            pedals: 0x30,
            dips: [0x04, 0],
            made: 0,
            speed: 100,
            streams: [stream.clone(), stream],
            out: [Vec::with_capacity(1024), Vec::with_capacity(1024)],
        },
        tiles,
    };
    b.reset();
    Ok(Box::new(Machine::new(set.desc, b, config, RATE, *b"AMSP")))
}

/// The palette's byte, inverted: blue in the top two bits, then green, then red.
fn color(byte: u8) -> [u8; 4] {
    let v = !byte;
    let three = |x: u8| (x << 5) | (x << 2) | (x >> 1);
    [three(v & 7), three(v >> 3 & 7), (v >> 6) * 0x55, 0xFF]
}

impl Board for Speedway {
    fn summary(&self) -> String {
        "Enerdyne American Speedway: 2x Z80 at 3 MHz, YM2151".to_string()
    }

    fn run(&mut self, frame: Frame, input: &FrameInput, config: &DriverConfig) {
        let s = &mut self.shared;
        let mut pedals = 0x30;
        for p in 0..2 {
            let d = Drive::read(input, p);
            // A wheel that turns by its stick's lean, a count of 16 a frame at full lock.
            s.dial[p] = s.dial[p].wrapping_add((i32::from(d.steer) * 16 / 32_767) as u16);
            s.coins[p] = input.pads[p].has(ArcadePad::COIN);
            if d.gas_on() {
                pedals &= !(0x20 >> p);
            }
        }
        s.pedals = pedals;
        let mut dips = [0x04, 0];
        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            dips[0] |= 0x08;
        }
        if config.difficulty != Difficulty::Default {
            dips[1] |= [0, 0, 4, 8, 12][config.difficulty.to_index().min(5) - 1];
        }
        for (dip, set) in dips.iter_mut().zip([config.dip_a, config.dip_b]) {
            if set != 0 {
                *dip = set;
            }
        }
        s.dips = dips;
        if frame.index > 0 {
            s.irq = true;
        }
        for turn in 1..=TURNS {
            let end = frame.part(CLOCK, turn, TURNS);
            crate::trace::run_z80_as(
                crate::trace::MAIN,
                &mut self.cpus[0],
                &mut Main(&mut self.shared),
                end,
            );
            crate::trace::run_z80_as(
                "audiocpu",
                &mut self.cpus[1],
                &mut Sound(&mut self.shared),
                end,
            );
        }
    }

    fn mix(&mut self, frame: Frame, mixer: &mut AudioMixer) {
        let s = &mut self.shared;
        s.hear(frame.part(CLOCK, 1, 1));
        for (stream, out) in s.streams.iter_mut().zip(&mut s.out) {
            stream.push(out.drain(..));
        }
        mixer.mix_stereo_streams(&mut s.streams, 1 << 16);
    }

    fn draw(&mut self, rgba: &mut [[u8; 4]]) {
        let s = &self.shared;
        let mut pens = [[0u8; 256]; 256];
        for col in 0..32 {
            for row in 0..32 {
                let at = col * 32 + (31 - row);
                let attr = s.color[at];
                let code = usize::from(s.video[at]) + (usize::from(attr & 0x18) << 5);
                let base = (attr & 7) << 2;
                for y in 0..8 {
                    for x in 0..8 {
                        pens[row * 8 + y][col * 8 + x] = base | self.tiles[code * 64 + y * 8 + x];
                    }
                }
            }
        }
        for entry in s.sprites.as_chunks::<4>().0 {
            let (y, x, attr) = (usize::from(entry[0]), usize::from(entry[1]), entry[3]);
            let code = usize::from(entry[2]) + (usize::from(attr & 8) << 5);
            let base = (attr & 7) << 2;
            for j in 0..8 {
                for i in 0..8 {
                    let px = if attr & 0x80 != 0 { 7 - i } else { i };
                    let py = if attr & 0x40 != 0 { 7 - j } else { j };
                    let pen = self.tiles[code * 64 + py * 8 + px];
                    let (tx, ty) = (x + i, y + j);
                    if pen != 0 && tx < 256 && ty < 256 {
                        pens[ty][tx] = base | pen;
                    }
                }
            }
        }
        let flip = s.flip;
        for (n, px) in rgba.iter_mut().enumerate() {
            let (x, y) = (n % 256, n / 256 + 16);
            let (x, y) = if flip { (255 - x, 255 - y) } else { (x, y) };
            *px = color(s.palette[usize::from(pens[y][x])]);
        }
    }

    fn reset(&mut self) {
        let s = &mut self.shared;
        s.palette = [0; 32];
        s.video = [0; 0x400];
        s.color = [0; 0x400];
        s.spare = [0; 0x400];
        s.sprites = [0; 0x100];
        s.ram = [0; 0x800];
        s.sound_ram = [0; 0x2000];
        s.flip = false;
        s.music.reset();
        (s.latch, s.pending, s.nmi, s.made) = (0, false, false, 0);
        (s.dial, s.dial_seen, s.dial_out) = ([0; 2], [0; 2], [0; 2]);
        s.irq = false;
        self.cpus = [crate::z80::power_on(), crate::z80::power_on()];
    }

    fn set_speed(&mut self, frame: Frame) {
        for cpu in &mut self.cpus {
            cpu.set_cycles(frame.part(CLOCK, 0, 1));
        }
        self.shared.speed = frame.speed;
    }

    fn state(&mut self, io: &mut StateIo) {
        for cpu in &mut self.cpus {
            cpu.state(io);
        }
        let s = &mut self.shared;
        s.palette.state(io);
        io.bytes(&mut s.video);
        io.bytes(&mut s.color);
        io.bytes(&mut s.spare);
        io.bytes(&mut s.sprites);
        io.bytes(&mut s.ram);
        io.bytes(&mut s.sound_ram);
        s.flip.state(io);
        s.music.state(io);
        s.latch.state(io);
        s.pending.state(io);
        s.nmi.state(io);
        s.dial.state(io);
        s.dial_seen.state(io);
        s.dial_out.state(io);
        s.made.state(io);
        s.streams.state(io);
        s.out.state(io);
        s.irq.state(io);
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.ram)
    }

    fn hints(&self) -> Vec<ControlHint> {
        drive::hints(Shifter::None, false, &[])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_palette_byte_is_inverted_with_blue_on_top() {
        assert_eq!(color(0xFF), [0, 0, 0, 0xFF]);
        assert_eq!(color(0x3F), [0, 0, 0xFF, 0xFF]);
        assert_eq!(color(0xF8), [0xFF, 0, 0, 0xFF]);
    }
}
