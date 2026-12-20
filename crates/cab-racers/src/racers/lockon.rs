//! Lock-On, Tatsumi 1986: three V30s, for the game, the ground and the objects, a Z80 with a YM2203,
//! and a frame buffer that turns. From MAME 0.289's `tatsumi/lockon.cpp` and `lockon_v.cpp`
//! (BSD-3-Clause, Philip Bennett).
//!
//! The scenery, the ground and the objects are drawn into a frame buffer; the next frame shows it
//! rolled and shifted, with the text and the head-up display over it. The first V30 holds the buses of
//! the others to reach their memory.

use cab_board::ControlHint;
use cab_rom::LoadedRomSet;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_state::{StateIo, Stateful};
use forge_v30::{Model, V30};
use forge_ym2203::Ym2203;

use super::chunks::planes3;
pub use super::lockon_roms::ROM_SETS as SETS;
use super::machine::{Board, Frame, Machine};
use super::roms::take;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput};

/// The board's name.
pub const DRIVER_ID: &str = "lockon";
const CLOCK: u64 = 8_000_000;
const Z80: u64 = 4_000_000;
/// The frame buffer's clock.
const BUFFER: u64 = 10_000_000;
/// 448 by 280 pixels of 7 MHz.
const PIXELS: u64 = 448 * 280;
const RATE: (u64, u64) = (7_000_000, PIXELS);
/// Turns of the processors in a picture, of five lines each, and the one that starts at line 0.
const TURNS: u64 = 56;
const TOP: u64 = 8;
/// The main V30's interrupt, at the cursor: line 239, pixel 168.
const CURSOR: u64 = 279 * 448 + 168;
/// The frame buffer's part that is drawn.
const WIDE: usize = 431;
const TALL: usize = 416;
/// Clocks of a sample of the YM2203, and of the filter's step.
const SAMPLE: u64 = 72;

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Tatsumi Lock-On", create };

/// The sound board without its Z80.
struct Sound {
    rom: Vec<u8>,
    ram: Box<[u8; 0x800]>,
    chip: Box<Ym2203>,
    /// What the converter's inputs read, and what it last took.
    analog: [u8; 4],
    taken: u8,
    /// The two volumes, four bits each.
    volume: u8,
    made: u64,
    /// The processors' speed in percent: the chip's clock does not follow it.
    speed: u64,
    streams: [Stream; 2],
    out: [Vec<i16>; 2],
}

/// The volume network's gain for four bits, in 65,536ths: each shunts a resistor of a chain to the
/// amplifier.
fn gain(bits: u8) -> i32 {
    let mut chain = 0.0;
    for (n, r) in [5_600.0f64, 10_000.0, 22_000.0, 47_000.0].into_iter().enumerate() {
        chain += if bits >> n & 1 != 0 { 1.0 / (1.0 / 250.0 + 1.0 / r) } else { r };
    }
    (65_536.0 / (1.0 / 100_000.0 + 1.0 / chain) / 100_000.0) as i32
}

impl Sound {
    fn hear(&mut self, until: u64) {
        let until = until * 100 / self.speed;
        if self.made + SAMPLE > until {
            return;
        }
        let gains = [gain(self.volume & 15), gain(self.volume >> 4)];
        // Channel A of the tone part goes past the volume control. The chip's core adds the three up,
        // so the sum is shared out by their levels.
        let level = |n: u8| match self.chip.ssg.read(8 + n) {
            v if v & 0x10 != 0 => 1.0,
            v => 2.0f64.powf((f64::from(v) - 15.0) / 2.0) * f64::from(u8::from(v != 0)),
        };
        let (a, others) = (level(0), level(1) + level(2));
        let share = a / (a + others).max(1e-9);
        let tone = gains.map(|g| (share * 26_214.0 + (1.0 - share) * f64::from(g)) as i32);
        while self.made + SAMPLE <= until {
            self.made += SAMPLE;
            let (fm, ssg) = self.chip.step_sample_parts();
            for (n, out) in self.out.iter_mut().enumerate() {
                let v = ((i32::from(fm) * FM) >> 8) * (gains[n] >> 2)
                    + ((i32::from(ssg) * SSG) >> 8) * (tone[n] >> 2);
                out.push((v >> 14).clamp(-32_768, 32_767) as i16);
            }
        }
    }

    fn peek(&mut self, address: u16) -> u8 {
        match address {
            0x0000..=0x6FFF => self.rom[usize::from(address)],
            0x7400..=0x7407 => self.taken,
            0x7800..=0x7FFF | 0xF800..=0xFFFF => self.ram[usize::from(address & 0x7FF)],
            _ => 0xFF,
        }
    }

    fn poke(&mut self, address: u16, value: u8) {
        match address {
            0x7000 => self.volume = value,
            0x7400..=0x7407 => {
                self.taken = self.analog.get(usize::from(address & 7)).copied().unwrap_or(0);
            }
            0x7800..=0x7FFF | 0xF800..=0xFFFF => self.ram[usize::from(address & 0x7FF)] = value,
            _ => {}
        }
    }
}

/// The levels of the YM2203's core against MAME's, in 256ths.
const FM: i32 = 512;
const SSG: i32 = 1280;

impl forge_z80::Bus for Sound {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.peek(address)
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        if address == 0x7000 {
            self.hear(at);
        }
        self.poke(address, value);
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port & 0xFF {
            p @ 0..=1 => {
                self.hear(at);
                self.chip.read_port(p as u8)
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        if port & 0xFF < 2 {
            self.hear(at);
            self.chip.write_port(port as u8 & 1, value);
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.hear(at);
        self.chip.irq()
    }
}

/// The memory of the three V30s and the video's registers.
struct Shared {
    roms: [Vec<u8>; 3],
    rams: [Box<[u8; 0x4000]>; 3],
    hud: Box<[u8; 0x200]>,
    text: Box<[u8; 0x1000]>,
    scene: Box<[u8; 0x1000]>,
    ground: Box<[u8; 0x1000]>,
    objects: Box<[u8; 0x200]>,
    /// The four-bit colours of each object palette.
    colors: Box<[u8; 0x800]>,
    /// Bits 0 to 1 and 3 to 4 are banks, 2, 5 and 6 hold the buses, 7 turns the picture on.
    control: u8,
    inten: bool,
    /// The objects' memory takes colours instead of drawing.
    coloring: bool,
    scroll: [u16; 2],
    ground_control: u8,
    rotation: [u16; 8],
    /// Colours from 0x400 on are copies of the 256 at 0x300.
    palette: Vec<[u8; 4]>,
    dips: u16,
    /// Interrupts of the three, and the objects' wait for the end of the frame buffer.
    irq: [bool; 3],
    ready: bool,
    sound: Sound,
}

impl Shared {
    fn banks(&self) -> [u32; 2] {
        [u32::from(self.control & 3) << 16, u32::from(self.control & 0x18) << 13]
    }

    /// Plain memory of processor `n` at `address`.
    #[inline]
    fn memory(&self, n: usize, address: u32) -> Option<&[u8]> {
        let a = address as usize & 0xF_FFFF;
        if a < 0x4000 {
            return self.rams[n].get(a..);
        }
        match (n, a >> 12) {
            (0, 0x08) if a < 0x8200 => self.hud.get(a - 0x8000..),
            (0, 0x09) => self.text.get(a & 0xFFF..),
            (0, _) if matches!(a >> 16 & 7, 5..=7) => self.roms[0].get(a & 0x7_FFFF..),
            (1, 0x04) => self.scene.get(a & 0xFFF..),
            (1, 0x08) => self.ground.get(a & 0xFFF..),
            (1, _) if a & 0x2_0000 != 0 => self.roms[1].get(a & 0x3_FFFF..),
            (2, 0x0C) if a < 0xC200 => self.objects.get(a - 0xC000..),
            (2, _) if a & 0x3_0000 == 0x3_0000 => self.roms[2].get(a & 0x3_FFFF..),
            _ => None,
        }
    }

    fn word(&mut self, n: usize, address: u32) -> u16 {
        let a = address & 0xF_FFFF;
        if let Some(&[l, h, ..]) = self.memory(n, a) {
            return u16::from_le_bytes([l, h]);
        }
        match (n, a) {
            (0, 0x0_6000) => self.dips,
            (0, 0x2_0000..=0x2_FFFF) => {
                0xFF00 | u16::from(self.sound.peek((a >> 1) as u16 & 0x7FFF))
            }
            (0, 0x3_0000..=0x4_FFFF) => {
                let side = (a >> 16) as usize - 3;
                let to = self.banks()[side] | a & 0xFFFF;
                self.word(1 + side, to)
            }
            (2, 0x0_4000) => {
                self.ready = false;
                0xFFFF
            }
            _ => 0xFFFF,
        }
    }

    fn set_byte(&mut self, n: usize, address: u32, value: u8) {
        let a = address as usize & 0xF_FFFF;
        if a < 0x4000 {
            self.rams[n][a] = value;
            return;
        }
        match (n, a) {
            (0, 0x0_8000..=0x0_81FF) => self.hud[a & 0x1FF] = value,
            (0, 0x0_9000..=0x0_9FFF) => self.text[a & 0xFFF] = value,
            (0, 0x1_0000..=0x1_0FFF) => {
                for (side, bank) in self.banks().into_iter().enumerate() {
                    self.set_byte(1 + side, bank | a as u32 & 0xFFFF, value);
                }
            }
            (0, 0x3_0000..=0x4_FFFF) => {
                let side = (a >> 16) - 3;
                self.set_byte(1 + side, self.banks()[side] | a as u32 & 0xFFFF, value);
            }
            (1, 0x0_4000..=0x0_4FFF) => self.scene[a & 0xFFF] = value,
            (1, 0x0_8000..=0x0_8FFF) => self.ground[a & 0xFFF] = value,
            (2, 0x0_C000..=0x0_C1FF) => self.objects[a & 0x1FF] = value,
            _ if a & 1 == 0 => self.register(n, a, u16::from(value)),
            _ => {}
        }
    }

    /// A write of a word to a register.
    fn register(&mut self, n: usize, a: usize, value: u16) {
        match (n, a) {
            (0, 0x0_A000) => self.control = value as u8,
            (0, 0x0_B000..=0x0_BFFF) => {
                self.rotation[a >> 1 & 7] =
                    value & [0x1FF, 0xFF, 0x1FF, 0x1FF, 0x1FF, 0xFF, 0x1FF, 0x3FF][a >> 1 & 7];
            }
            (0, 0x0_C000..=0x0_CFFF) => {
                self.palette[0x400 + (a >> 1 & 0x7FF)] =
                    self.palette[0x300 + usize::from(value & 0xFF)];
            }
            (0, 0x0_E000) => self.inten = true,
            (0, 0x0_F000) => self.inten = false,
            (0, 0x2_0000..=0x2_FFFF) => self.sound.poke((a >> 1) as u16 & 0x7FFF, value as u8),
            (1, 0x0_C000) => self.scroll[0] = value & 0x1FF,
            (1, 0x0_C002) => self.scroll[1] = value & 0x81FF,
            (1, 0x0_C004) => self.ground_control = value as u8,
            (2, 0x0_4000) => self.coloring = value & 1 != 0,
            (2, 0x0_8000..=0x0_8FFF) if self.coloring => {
                // The first object in the list names the palette.
                let palette = usize::from(self.objects[3] & 0x7F) << 4;
                self.colors[palette | a >> 1 & 15] = value as u8;
            }
            _ => {}
        }
    }
}

/// The bus of one of the V30s.
struct Wires<'a>(usize, &'a mut Shared);

impl forge_v30::Bus for Wires<'_> {
    #[inline]
    fn read_u8(&mut self, addr: u32) -> u8 {
        match self.1.memory(self.0, addr) {
            Some(m) => m[0],
            None => self.1.word(self.0, addr & !1).to_le_bytes()[(addr & 1) as usize],
        }
    }

    fn write_u8(&mut self, addr: u32, val: u8) {
        self.1.set_byte(self.0, addr, val);
    }

    #[inline]
    fn read_u16(&mut self, addr: u32) -> u16 {
        if addr & 1 == 0 {
            return self.1.word(self.0, addr);
        }
        u16::from_le_bytes([self.read_u8(addr), self.read_u8(addr.wrapping_add(1))])
    }

    fn write_u16(&mut self, addr: u32, val: u16) {
        let a = addr as usize & 0xF_FFFF;
        let register = match self.0 {
            0 => matches!(a >> 12, 0x0A..=0x0F | 0x20..=0x2F),
            1 => a >> 12 == 0x0C,
            _ => matches!(a >> 12, 0x04 | 0x08),
        };
        if a & 1 == 0 && register {
            self.1.register(self.0, a, val);
            return;
        }
        for (n, b) in (0..).zip(val.to_le_bytes()) {
            self.1.set_byte(self.0, addr.wrapping_add(n), b);
        }
    }

    fn poll_irq(&mut self) -> Option<u8> {
        self.1.irq[self.0].then_some(0xFF)
    }

    fn ack_irq(&mut self, _vec: u8) {
        self.1.irq[self.0] = false;
    }

    fn test_pin(&mut self) -> bool {
        self.0 != 2 || self.1.ready
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        // Each V30 runs alone between the moments that change the others' inputs.
        self.1.memory(self.0, addr).is_some()
    }
}

struct LockOn {
    cpus: [V30; 3],
    /// The cycle that each V30 has come to.
    at: [u64; 3],
    z80: forge_z80::Cpu,
    shared: Shared,
    /// The cycle at which the frame buffer is full.
    full: u64,
    gfx: Gfx,
    /// The frame buffer that is drawn and the one that is shown.
    buffers: [Vec<u16>; 2],
    rgba: Vec<[u8; 4]>,
}

/// The video's ROMs.
struct Gfx {
    text: Vec<u8>,
    scene: Vec<u8>,
    hud: Vec<u8>,
    ground: Vec<u8>,
    objects: Vec<u8>,
    /// Lines of scaled objects.
    lines: Vec<u8>,
    /// Pieces of objects.
    pieces: Vec<u8>,
    /// Which pixels of eight are drawn, or doubled, at each scale.
    scale: Vec<u8>,
}

/// A colour's level from five bits through resistors to a biased output, as MAME's `resnet.cpp` has it
/// (BSD-3-Clause, Couriersud): `dim` pulls it to ground.
fn level(bits: u8, dim: bool) -> u8 {
    const R: [f64; 5] = [4_700.0, 2_200.0, 1_000.0, 470.0, 220.0];
    let (mut siemens, mut v) = (1.0 / 560.0, 5.0 / 560.0);
    if dim {
        siemens += 1.0 / 580.0;
    }
    for (_, r) in R.iter().enumerate().filter(|(n, _)| bits >> n & 1 == 0) {
        siemens += 1.0 / r;
        v += 0.05 / r;
    }
    if v / siemens <= 4.0 {
        for (_, r) in R.iter().enumerate().filter(|(n, _)| bits >> n & 1 != 0) {
            siemens += 1.0 / (r + 50.0);
            v += 4.0 / (r + 50.0);
        }
    }
    (v / siemens * 255.0 / 5.0 + 0.4) as u8
}

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    fn zeroed<const N: usize>() -> Box<[u8; N]> {
        vec![0; N].into_boxed_slice().try_into().expect("its size")
    }
    let proms = take(set, "proms")?;
    let mut palette = vec![[0, 0, 0, 0xFF]; 1024 + 2048];
    for (i, c) in palette.iter_mut().take(1024).enumerate() {
        let (low, high) = (proms[i], proms[i + 0x400]);
        let of = |bits| level(bits, high & 0x80 == 0);
        *c = [of(high >> 2 & 31), of(low >> 5 | (high & 3) << 3), of(low & 31), 0xFF];
    }
    let stream = Stream::new(Z80 / SAMPLE, DEFAULT_SAMPLE_RATE);
    let mut b = LockOn {
        cpus: [0; 3].map(|_| processor()),
        at: [0; 3],
        z80: crate::z80::power_on(),
        shared: Shared {
            roms: [take(set, "maincpu")?, take(set, "ground")?, take(set, "object")?],
            rams: [zeroed(), zeroed(), zeroed()],
            hud: zeroed(),
            text: zeroed(),
            scene: zeroed(),
            ground: zeroed(),
            objects: zeroed(),
            colors: zeroed(),
            control: 0,
            inten: false,
            coloring: false,
            scroll: [0; 2],
            ground_control: 0,
            rotation: [0; 8],
            palette,
            dips: 0,
            irq: [false; 3],
            ready: false,
            sound: Sound {
                rom: take(set, "audiocpu")?,
                ram: zeroed(),
                chip: Box::new(Ym2203::new()),
                analog: [0x7F, 0x7F, 0xFF, 0xFF],
                taken: 0,
                volume: 0,
                made: 0,
                speed: 100,
                streams: [stream.clone(), stream],
                out: [Vec::with_capacity(1200), Vec::with_capacity(1200)],
            },
        },
        full: u64::MAX,
        gfx: Gfx {
            text: take(set, "gfx1")?,
            scene: take(set, "gfx2")?,
            hud: take(set, "gfx3")?,
            ground: take(set, "gfx4")?,
            objects: take(set, "gfx5")?,
            lines: take(set, "user1")?,
            pieces: take(set, "user2")?,
            scale: (0x800..0x1000).map(|n| proms[n] & 15 | proms[n + 0x800] << 4).collect(),
        },
        buffers: [vec![0; 512 * 512], vec![0; 512 * 512]],
        rgba: vec![[0, 0, 0, 0xFF]; 320 * 240],
    };
    b.reset();
    Ok(Box::new(Machine::new(set.desc, b, config, RATE, *b"LOCK")))
}

/// A little-endian word of `memory`.
#[inline]
fn word(memory: &[u8], n: usize) -> u16 {
    u16::from_le_bytes([memory[n * 2], memory[n * 2 + 1]])
}

fn processor() -> V30 {
    let mut cpu = V30::new();
    cpu.set_model(Model::V30);
    cpu
}

impl LockOn {
    fn inputs(&mut self, input: &FrameInput, config: &DriverConfig) {
        let pad = input.pads[0];
        let s = &mut self.shared;
        let pulled = |n: usize| input.triggers[0][n] >= cab_board::drive::PEDAL_DOWN;
        let on = |b: bool, bit: u8| u8::from(b) << bit;
        s.sound.chip.set_port_a(
            on(pad.has(ArcadePad::COIN), 0)
                | on(input.pads[1].has(ArcadePad::COIN), 1)
                | on(pad.has(ArcadePad::SERVICE), 2)
                | on(input.service_active || pad.has(ArcadePad::TEST), 3)
                | on(pad.has(ArcadePad::BTN1) || pulled(1), 4),
        );
        let stick = |axis: usize, less: u16, more: u16| {
            let way = i32::from(pad.has(more)) - i32::from(pad.has(less));
            let v = if way != 0 { way * 32_767 } else { i32::from(input.axes[0][axis]) };
            ((v + 32_768) * 255 / 65_535) as u8
        };
        // MAME names the third input the missile's and the fourth the hover's; the game fires missiles
        // with the fourth.
        let held = |b: bool| if b { 0 } else { 0xFF };
        s.sound.analog = [
            stick(0, ArcadePad::LEFT, ArcadePad::RIGHT),
            255 - stick(1, ArcadePad::DOWN, ArcadePad::UP),
            held(pad.has(ArcadePad::BTN2) || pulled(0)),
            held(pad.has(ArcadePad::BTN3)),
        ];
        let hard = match config.difficulty {
            Difficulty::Default => 0,
            d => [4, 4, 0, 8, 12][d.to_index().min(5) - 1],
        };
        let mut dips = [0xD0 | hard, 0x40];
        for (dip, set) in dips.iter_mut().zip([config.dip_a, config.dip_b]) {
            if set != 0 {
                *dip = set;
            }
        }
        s.dips = u16::from_le_bytes(dips);
    }

    /// Runs all processors to cycle `end` of the V30s'.
    fn turn(&mut self, end: u64) {
        for n in 0..3 {
            let held = match n {
                0 => false,
                1 => self.shared.control & 0x04 != 0,
                _ => self.shared.control & 0x20 != 0,
            };
            if held {
                self.at[n] = self.at[n].max(end);
                continue;
            }
            while self.at[n] < end {
                let left = (end - self.at[n]) as u32;
                self.at[n] += u64::from(self.cpus[n].run(&mut Wires(n, &mut self.shared), left));
            }
        }
        let s = &mut self.shared;
        if s.control & 0x40 == 0 {
            self.z80.set_cycles(end / 2);
        } else {
            crate::trace::run_z80_as("audiocpu", &mut self.z80, &mut s.sound, end / 2);
        }
    }

    /// Draws the scenery, the ground and the objects into the frame buffer, and returns the cycles that
    /// it takes until the end of the ground's list.
    fn fill(&mut self) -> Option<u64> {
        let s = &self.shared;
        let buffer = &mut self.buffers[0];
        for (y, line) in buffer.as_chunks_mut::<512>().0.iter_mut().take(TALL).enumerate() {
            scenery(&self.gfx, s, y, &mut line[..WIDE]);
        }
        let mut end = None;
        for (y, line) in buffer.as_chunks_mut::<512>().0.iter_mut().take(TALL).enumerate() {
            ground(&self.gfx, s, y, &mut line[..WIDE]);
            if word(&s.ground[..], (3 + (y + 1) * 3 + 2) & 0x7FF) & 0x8000 != 0 {
                end = Some((WIDE * y) as u64 * CLOCK / BUFFER);
            }
        }
        objects(&self.gfx, s, buffer);
        end
    }

    /// The picture: the shown frame buffer, rolled, under the text and the head-up display.
    fn show(&mut self) {
        let s = &self.shared;
        if s.control & 0x80 == 0 {
            self.rgba.fill([0, 0, 0, 0xFF]);
            return;
        }
        let r = s.rotation;
        let [mut column, mut sum_x] = [u32::from(r[0]), u32::from(r[1])];
        let [mut line, mut sum_y] = [u32::from(r[4]), u32::from(r[5])];
        // One step of a counter that the overflow of a sum moves, or every step when the sum is off.
        let step = |count: &mut u32, sum: &mut u32, register: u16, up: bool| {
            let delta = u32::from(register & 0xFF);
            let moves = if register & 0x100 != 0 {
                true
            } else if up {
                *sum += delta;
                std::mem::replace(sum, *sum & 0xFF) > 0xFF
            } else {
                let under = delta > *sum;
                *sum = sum.wrapping_sub(delta) & 0xFF;
                under
            };
            if moves {
                *count = if up { count.wrapping_add(1) } else { count.wrapping_sub(1) };
            }
        };
        column &= 0xFF;
        let mut pens = [0u16; 320];
        for (y, out) in self.rgba.as_chunks_mut::<320>().0.iter_mut().enumerate() {
            let (mut cx, mut ax, mut cy, mut ay) = (column, sum_x, line, sum_y);
            for pen in &mut pens {
                *pen = self.buffers[1][(cy & 0x1FF) as usize * 512 + (cx & 0x1FF) as usize];
                step(&mut cx, &mut ax, r[3], true);
                step(&mut cy, &mut ay, r[7], r[7] & 0x200 != 0);
            }
            step(&mut column, &mut sum_x, r[2], r[0] & 0x100 != 0);
            step(&mut line, &mut sum_y, r[6], true);
            column &= 0xFF;
            line &= 0x1FF;
            text(&self.gfx, s, y, &mut pens);
            hud(&self.gfx, s, y, &mut pens);
            for (px, &pen) in out.iter_mut().zip(&pens) {
                *px = s.palette[usize::from(pen)];
            }
        }
    }
}

/// A line of the scenery.
fn scenery(gfx: &Gfx, s: &Shared, y: usize, line: &mut [u16]) {
    let row = (y + usize::from(s.scroll[1])) & 0x1FF;
    // With this bit the map does not go round, which shows when the picture rolls.
    let mask = if s.scroll[1] & 0x8000 != 0 && row & 0x100 != 0 { 7 } else { 0x7FF };
    let mut column = usize::from(s.scroll[0]).wrapping_sub(8) & 0x1FF;
    let mut x = 0;
    while x < line.len() {
        let tile = word(&s.scene[..], (((row & !7) << 3) + (column >> 3)) & mask);
        let color = u16::from(gfx.scene[0x3_0000 + usize::from(tile & 0x7FFF)] & 0x3F) << 3;
        let at = usize::from(tile & 0xFFF) << 3 | row & 7;
        let pens = planes3([gfx.scene[at], gfx.scene[0x1_0000 + at], gfx.scene[0x2_0000 + at]]);
        let from = column & 7;
        let n = (8 - from).min(line.len() - x);
        for (px, &pen) in line[x..x + n].iter_mut().zip(&pens[from..]) {
            *px = 0xA00 + color + u16::from(pen);
        }
        x += n;
        column = (column + n) & 0x1FF;
    }
}

/// A line of the ground: three words say which line of which tiles it is, where it starts and how fast it
/// goes through them.
fn ground(gfx: &Gfx, s: &Shared, y: usize, line: &mut [u16]) {
    let at = 3 + y * 3;
    let [first, start, pace] =
        [0, 1, 2].map(|n| usize::from(word(&s.ground[..], (at + n) & 0x7FF)));
    if first & 0x8000 != 0 {
        return;
    }
    let control = usize::from(s.ground_control);
    let table = 0x3_0000 + if control & 0x0C != 0 { 0x1_0000 } else { 0 };
    let table = table + ((control & 3) << 14) + ((first & 0x7FE0) >> 1);
    let of = |column: usize| -> (u16, [u8; 3]) {
        let tile = usize::from(gfx.ground[table + (column >> 4 & 15)]);
        let color = tile << 4 | (control & 0x70) << 8 | (first & 0x18) >> 1 | (column & 0x0C) >> 2;
        let low = first & 7 | (first & 0x18) << 2 | (column & 0x0C) << 1;
        let at = (control & 0x40) << 9 | tile << 7 | low;
        (
            u16::from(gfx.ground[0x5_0000 + color]) << 3,
            [0, 0x1_0000, 0x2_0000].map(|plane| gfx.ground[plane + at]),
        )
    };
    let (mut column, mut sum) = (start >> 8, start & 0xFF);
    let mut before = (column & 3) << 1 | sum >> 7;
    let mut tile = if before != 0 { of(column) } else { (0, [0; 3]) };
    for px in line {
        let bit = (column & 3) << 1 | sum >> 7;
        if bit < before {
            tile = of(column);
        }
        before = bit;
        let [a, b, c] = tile.1.map(|plane| u16::from(plane >> bit & 1));
        *px = 0x800 + tile.0 + (a | b << 1 | c << 2);
        sum += pace & 0xFF;
        if sum > 0xFF || pace & 0x100 != 0 {
            column = (column + 1) & 0xFF;
        }
        sum &= 0xFF;
    }
}

/// The objects, until the one that ends the list.
fn objects(gfx: &Gfx, s: &Shared, buffer: &mut [u16]) {
    if s.coloring {
        return;
    }
    for entry in s.objects.as_chunks::<8>().0 {
        let [shape, look, piece, x] = [0, 1, 2, 3].map(|n| word(entry, n));
        let (tall, wide) = (u32::from(shape >> 10 & 3), usize::from(shape >> 12 & 3));
        let (turned, mirrored) = (shape & 0x4000 != 0, shape & 0x8000 != 0);
        let scale = usize::from(look & 0xFF);
        let colors: &[u8] = &s.colors[usize::from(look >> 8 & 0x7F) << 4..][..16];
        let lines = scale >> (3 - tall);
        // The line buffer is a line late.
        let from = usize::from(shape & 0x3FF).wrapping_sub(1);
        for y in 0..TALL {
            let row = y.wrapping_add(from) & 0x3FF;
            if row & 0x300 != 0 {
                continue;
            }
            if row >= lines {
                break;
            }
            let mut place = usize::from(gfx.lines[scale << 8 | row] & 0x7F);
            if turned {
                place ^= 7;
            }
            let mut count = (place >> 3) << wide;
            if mirrored {
                count ^= 7 >> (3 - wide);
            }
            if turned {
                count ^= (15 >> (3 - tall)) << wide;
            }
            let mut count = (count + usize::from(piece & 0xFF)) & 0xFF;
            let line = &mut buffer[y * 512..][..WIDE];
            let mut px = usize::from(x & 0x7FF);
            for tile in 0..1 << wide {
                let name =
                    usize::from(word(&gfx.pieces, usize::from(piece & 0xFF00) + count) & 0x7FFF);
                let at = (name >> 12 & 3) * 0x4_0000 + ((name & 0xFFF) << 3) + (place & 7);
                count = if mirrored { count.wrapping_sub(1) } else { count + 1 } & 0xFF;
                for half in 0..2 {
                    let at = at + if (half != 0) != mirrored { 0x2_0000 } else { 0 };
                    let drawn = gfx.scale[((scale & 0x7F) << 4) | (tile * 2 + half)];
                    let planes =
                        [0x1_8000, 0x1_0000, 0x8000, 0].map(|plane| !gfx.objects[at + plane]);
                    for n in 0..8 {
                        let on = drawn >> n & 1 != 0;
                        let times =
                            if scale & 0x80 != 0 { 1 + usize::from(on) } else { usize::from(on) };
                        let bit = if mirrored { n } else { 7 - n };
                        let pen = (0..4).fold(0, |v, p| v | usize::from(planes[p] >> bit & 1) << p);
                        for _ in 0..times {
                            if pen != 15 && px < WIDE {
                                let color = colors[pen];
                                // A shadow does not fall on the sky.
                                if color != 0xFF || line[px] & 0xE00 != 0xA00 {
                                    line[px] = 0x400 + u16::from(color);
                                }
                            }
                            px = (px + 1) & 0x7FF;
                        }
                    }
                }
            }
        }
        if look & 0x8000 != 0 {
            return;
        }
    }
}

/// A line of the text.
fn text(gfx: &Gfx, s: &Shared, y: usize, line: &mut [u16; 320]) {
    for (column, cell) in line.as_chunks_mut::<8>().0.iter_mut().enumerate() {
        let tile = word(&s.text[..], y / 8 * 64 + column);
        let at = usize::from(tile & 0x3FF) * 8 + y % 8;
        // The second plane is the low one.
        let (high, low) = (gfx.text[at], gfx.text[0x2000 + at]);
        if high | low == 0 {
            continue;
        }
        let color = tile >> 10 & 0x1F | if tile & 0x8000 != 0 { 64 } else { 0 };
        for (n, px) in cell.iter_mut().enumerate() {
            let pen = (high >> (7 - n) & 1) << 1 | low >> (7 - n) & 1;
            if pen != 0 {
                *px = color << 2 | u16::from(pen);
            }
        }
    }
}

/// A line of the head-up display.
fn hud(gfx: &Gfx, s: &Shared, y: usize, line: &mut [u16; 320]) {
    for entry in s.hud.as_chunks::<4>().0 {
        let (first, second) = (usize::from(word(entry, 0)), usize::from(word(entry, 1)));
        if second & 0x8000 != 0 {
            break;
        }
        let code = first >> 9 & 0x7F;
        let tall = [8, 8, 16, 32][code >> 5];
        let row = (first & 0x1FF) + y;
        if row < 0x201 || (row - 1) & 0xFF >= tall {
            continue;
        }
        let row = row - 1;
        let color = 0x200 + (second >> 9 & 7) as u16;
        for tile in 0..=(second >> 12 & 7) {
            let bit = |v: usize, n: usize| v >> n & 1;
            let part = match code >> 5 {
                3 => bit(row, 4) << 3 | bit(row, 3) << 2 | bit(tile, 1) << 1 | bit(tile, 0),
                2 => bit(code, 0) << 3 | bit(tile, 1) << 2 | bit(row, 3) << 1 | bit(tile, 0),
                _ => bit(code, 0) << 3 | tile,
            };
            let strip = gfx.hud[(code & 0x7E) << 6 | part << 3 | row & 7];
            for n in (0..8).filter(|n| strip >> (7 - n) & 1 != 0) {
                if let Some(px) = line.get_mut((second & 0x1FF) + tile * 8 + n)
                    && *px > 255
                {
                    *px = color;
                }
            }
        }
    }
}

impl Board for LockOn {
    fn summary(&self) -> String {
        "Tatsumi Lock-On: 3x V30 at 8 MHz, Z80, YM2203, rotating frame buffer".to_string()
    }

    fn run(&mut self, frame: Frame, input: &FrameInput, config: &DriverConfig) {
        self.inputs(input, config);
        let cursor = frame.part(CLOCK, CURSOR, PIXELS);
        let mut now = frame.part(CLOCK, 0, 1);
        for turn in 1..=TURNS {
            let end = frame.part(CLOCK, turn, TURNS);
            while now < end {
                // Stop at the moments of the interrupts.
                let next = [self.full, cursor].into_iter().filter(|&t| t > now).min();
                now = next.map_or(end, |t| t.min(end));
                self.turn(now);
                if now == self.full {
                    self.full = u64::MAX;
                    self.shared.irq[1] = true;
                    self.shared.ready = true;
                }
                if now == cursor && self.shared.inten {
                    self.shared.irq[0] = true;
                }
            }
            if turn == TOP {
                self.buffers.swap(0, 1);
                self.show();
                if let Some(after) = self.fill() {
                    self.full = now + (after * frame.speed / 100).max(1);
                }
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
        rgba.copy_from_slice(&self.rgba);
    }

    fn reset(&mut self) {
        let s = &mut self.shared;
        s.rams.iter_mut().for_each(|r| r.fill(0));
        s.hud.fill(0);
        s.text.fill(0);
        s.scene.fill(0);
        s.ground.fill(0);
        s.objects.fill(0);
        s.colors.fill(0);
        s.palette[1024..].fill([0, 0, 0, 0xFF]);
        (s.control, s.inten, s.coloring) = (0, false, false);
        (s.scroll, s.ground_control, s.rotation) = ([0; 2], 0, [0; 8]);
        (s.irq, s.ready) = ([false; 3], false);
        s.sound.ram.fill(0);
        s.sound.chip.reset();
        (s.sound.volume, s.sound.taken, s.sound.made) = (0, 0, 0);
        self.cpus = [0; 3].map(|_| processor());
        self.at = [0; 3];
        self.z80 = crate::z80::power_on();
        self.full = u64::MAX;
        self.buffers.iter_mut().for_each(|b| b.fill(0));
        self.rgba.fill([0, 0, 0, 0xFF]);
    }

    fn set_speed(&mut self, frame: Frame) {
        let to = frame.part(CLOCK, 0, 1);
        if self.full != u64::MAX {
            self.full = to + self.full.saturating_sub(self.at[0]).max(1);
        }
        self.at = [to; 3];
        self.z80.set_cycles(frame.part(Z80, 0, 1));
        self.shared.sound.speed = frame.speed;
    }

    fn state(&mut self, io: &mut StateIo) {
        for cpu in &mut self.cpus {
            cpu.state(io);
        }
        self.at.state(io);
        self.z80.state(io);
        self.full.state(io);
        let s = &mut self.shared;
        for ram in &mut s.rams {
            ram.state(io);
        }
        s.hud.state(io);
        s.text.state(io);
        s.scene.state(io);
        s.ground.state(io);
        s.objects.state(io);
        s.colors.state(io);
        s.control.state(io);
        s.inten.state(io);
        s.coloring.state(io);
        s.scroll.state(io);
        s.ground_control.state(io);
        s.rotation.state(io);
        for c in &mut s.palette[1024..] {
            c.state(io);
        }
        s.dips.state(io);
        s.irq.state(io);
        s.ready.state(io);
        let s = &mut s.sound;
        s.ram.state(io);
        s.chip.state(io);
        s.analog.state(io);
        s.taken.state(io);
        s.volume.state(io);
        s.made.state(io);
        s.streams.state(io);
        s.out.state(io);
        for b in &mut self.buffers {
            b.state(io);
        }
    }

    fn ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.rams[0][..])
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![
            ("Left stick, D-pad", "fly"),
            ("A or R2", "cannon"),
            ("X", "missile"),
            ("B or L2", "hover"),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_volume_grows_as_fewer_resistors_are_shunted_and_never_reaches_half() {
        let all: Vec<i32> = (0..16).map(gain).collect();
        assert!(all[0] > all[15] * 20);
        assert!(all[0] < 32_768);
        assert!(all[1] < all[0] && all[8] < all[1]);
    }

    #[test]
    fn a_colour_with_all_bits_set_is_brighter_than_with_none_and_the_pull_down_dims_it() {
        assert!(level(31, false) > 240);
        // The bias resistor keeps black above zero.
        assert!((20..80).contains(&level(0, false)));
        assert!(level(31, true) < level(31, false));
    }
}
