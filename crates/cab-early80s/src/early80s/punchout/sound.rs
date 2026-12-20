//! The sound half: an RP2A03 that gets two command bytes on its controller ports, and a VLM5030
//! that the main CPU drives itself.
//!
//! From MAME 0.289's `src/mame/nintendo/punchout.cpp` by Nicola Salmoria (BSD-3-Clause).

use forge_6502::{Bus, Cpu, Variant};
use forge_rp2a03::Apu;
use forge_state::{StateIo, Stateful};
use forge_vlm5030::Vlm5030;

/// The crystal: the 2A03 divides it by 12, the speech chip gets a sixth of it.
const CRYSTAL: u64 = 21_477_272;
/// The main CPU's clock.
const MAIN: u64 = super::CLOCK;
/// The speech chip's clocks for a sample.
const SPEECH_SAMPLE: u64 = 440;
/// Cycles averaged in one output sample.
const BIN: u32 = 32;
/// The 2A03 output's full scale.
const APU_LEVEL: f32 = 32_767.0;

/// What is on the 2A03's bus.
#[derive(Clone, Debug)]
struct Chips {
    rom: Box<[u8; 0x2000]>,
    ram: Box<[u8; 0x800]>,
    latches: [u8; 2],
    apu: Apu,
    now: u64,
    apu_at: u64,
    nmi: bool,
    /// The output sample being made.
    sum: f32,
    phase: u32,
    out: Vec<i16>,
}

impl Chips {
    fn sync(&mut self) {
        let n = (self.now - self.apu_at) as u32;
        self.apu_at = self.now;
        let (sum, phase, out) = (&mut self.sum, &mut self.phase, &mut self.out);
        let rom = &self.rom;
        self.apu.run(n, &mut |a| rom[usize::from(a & 0x1FFF)], &mut |level, mut cycles| {
            while cycles > 0 {
                let n = cycles.min(BIN - *phase);
                *sum += level * n as f32;
                *phase += n;
                cycles -= n;
                if *phase == BIN {
                    out.push((*sum / BIN as f32 * APU_LEVEL) as i16);
                    (*sum, *phase) = (0.0, 0);
                }
            }
        });
    }

    fn peek(&self, address: u16) -> Option<u8> {
        match address {
            0..=0x1FFF => Some(self.ram[usize::from(address & 0x7FF)]),
            0x4016 | 0x4017 => Some(self.latches[usize::from(address & 1)]),
            0xE000.. => Some(self.rom[usize::from(address & 0x1FFF)]),
            _ => None,
        }
    }
}

impl Bus for Chips {
    fn read(&mut self, address: u16) -> u8 {
        self.now += 1;
        if address == 0x4015 {
            self.sync();
            return self.apu.read_status();
        }
        self.peek(address).unwrap_or(0)
    }

    fn write(&mut self, address: u16, value: u8) {
        self.now += 1;
        match address {
            0..=0x1FFF => self.ram[usize::from(address & 0x7FF)] = value,
            0x4000..=0x4017 => {
                self.sync();
                let rom = &self.rom;
                self.apu.write(address, value, &mut |a| rom[usize::from(a & 0x1FFF)]);
            }
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        std::mem::take(&mut self.nmi)
    }

    fn irq(&mut self) -> bool {
        if self.apu.irq_enabled() {
            self.sync();
        }
        self.apu.irq()
    }

    fn program(&mut self, address: u16) -> Option<[u8; 3]> {
        let at = usize::from(address & 0x1FFF);
        (address >= 0xE000).then(|| self.rom.get(at..at + 3))?.map(|b| [b[0], b[1], b[2]])
    }

    fn read_known(&mut self, _address: u16, value: u8) -> u8 {
        self.now += 1;
        value
    }
}

/// The speech converter's steps and what smooths them: each sample is held for four, and a
/// low-pass of the fourth order at 4.1 kHz takes most of the images away. The whole is within a
/// decibel of how MAME's output rolls off from 2 to 6 kHz.
#[derive(Clone, Copy, Debug, Default)]
struct Smooth([[f32; 2]; 2]);

impl Smooth {
    /// Gain and the two feedback terms of each half, for four times the chip's 8,135 Hz.
    const HALVES: [[f32; 3]; 2] =
        [[0.089_698, 0.847_958, -0.206_751], [0.116_847, 1.104_602, -0.571_988]];

    fn four(&mut self, sample: i16) -> [i16; 4] {
        // A tail ends instead of falling for ever.
        if sample == 0 && self.0.as_flattened().iter().all(|z| z.abs() < 1e-2) {
            self.0 = Default::default();
            return [0; 4];
        }
        std::array::from_fn(|_| {
            let mut v = f32::from(sample);
            for ([z1, z2], [gain, a1, a2]) in self.0.iter_mut().zip(Self::HALVES) {
                let x = v * gain;
                v = x + *z1;
                *z1 = 2.0 * x + a1 * v + *z2;
                *z2 = x + a2 * v;
            }
            v.clamp(-32_768.0, 32_767.0) as i16
        })
    }
}

/// The sound half.
#[derive(Clone, Debug)]
pub struct Sound {
    cpu: Cpu,
    chips: Chips,
    in_reset: bool,
    speech: Vlm5030,
    speech_rom: Vec<u8>,
    smooth: Smooth,
    /// Samples spoken since power on.
    spoken: u64,
    speech_out: Vec<i16>,
}

impl Sound {
    /// The board with the 2A03's 8 KiB and the speech data.
    #[must_use]
    pub fn new(rom: &[u8], speech_rom: &[u8]) -> Self {
        let mut bytes = Box::new([0xFF; 0x2000]);
        let n = rom.len().min(0x2000);
        bytes[..n].copy_from_slice(&rom[..n]);
        Self {
            cpu: Cpu::new(Variant::Ricoh2A03),
            chips: Chips {
                rom: bytes,
                ram: Box::new([0; 0x800]),
                latches: [0; 2],
                apu: Apu::new(),
                now: 0,
                apu_at: 0,
                nmi: false,
                sum: 0.0,
                phase: 0,
                out: Vec::with_capacity(1024),
            },
            in_reset: false,
            speech: Vlm5030::new((CRYSTAL / 6) as u32),
            speech_rom: speech_rom.to_vec(),
            smooth: Smooth::default(),
            spoken: 0,
            speech_out: Vec::with_capacity(1024),
        }
    }

    /// The main CPU's reset.
    pub fn reset(&mut self) {
        self.set_reset(true);
        self.set_reset(false);
        self.speech.reset();
    }

    /// Starts a frame of sound.
    pub fn begin_frame(&mut self) {
        self.chips.out.clear();
        self.speech_out.clear();
    }

    /// Vertical blank: the 2A03's NMI.
    pub fn vblank(&mut self) {
        self.chips.nmi = !self.in_reset;
    }

    /// Runs the 2A03 to the main CPU's cycle `at`.
    pub fn run_to(&mut self, at: u64) {
        let target = (u128::from(at) * u128::from(CRYSTAL) / u128::from(12 * MAIN)) as u64;
        if self.in_reset {
            self.chips.now = self.chips.now.max(target);
            return;
        }
        // The processor's own count stands still in reset.
        let ahead = self.chips.now - self.cpu.cycles();
        while self.chips.now < target && !self.cpu.halted() {
            let from = self.cpu.pc;
            self.cpu.step(&mut self.chips);
            if self.cpu.branched_back(from) && !self.chips.nmi && !self.chips.apu.irq_enabled() {
                let left = target.saturating_sub(self.chips.now);
                let chips = &self.chips;
                self.chips.now += self.cpu.pass_wait(left, |a| chips.peek(a));
            }
        }
        debug_assert_eq!(ahead, self.chips.now - self.cpu.cycles());
    }

    /// A command byte, 0 or 1, at the main CPU's cycle `at`.
    pub fn latch(&mut self, which: usize, value: u8, at: u64) {
        self.run_to(at);
        self.chips.latches[which & 1] = value;
    }

    /// The 2A03's reset line.
    pub fn hold_reset(&mut self, on: bool, at: u64) {
        self.run_to(at);
        self.set_reset(on);
    }

    fn set_reset(&mut self, on: bool) {
        if on && !self.in_reset {
            self.chips.sync();
            self.chips.apu = Apu::new();
            self.chips.nmi = false;
        } else if !on && self.in_reset {
            self.cpu.reset();
        }
        self.in_reset = on;
    }

    fn speak_to(&mut self, at: u64) {
        let due =
            (u128::from(at) * u128::from(CRYSTAL) / u128::from(6 * SPEECH_SAMPLE * MAIN)) as u64;
        while self.spoken < due {
            self.spoken += 1;
            let s = self.speech.step_sample(&self.speech_rom);
            self.speech_out.extend(self.smooth.four(s));
        }
    }

    /// The speech chip's data pins.
    pub fn speech_data(&mut self, value: u8, at: u64) {
        self.speak_to(at);
        self.speech.write_data(value);
    }

    /// Its pins RST (0), ST (1) and VCU (2).
    pub fn speech_pin(&mut self, pin: u8, on: bool, at: u64) {
        self.speak_to(at);
        match pin {
            0 => self.speech.set_rst(on),
            1 => self.speech.set_st(on, &self.speech_rom),
            _ => self.speech.set_vcu(on),
        }
    }

    /// Its BSY pin.
    pub fn speech_busy(&mut self, at: u64) -> bool {
        self.speak_to(at);
        self.speech.bsy()
    }

    /// Brings both outputs up to the cycle `at`, the end of a frame.
    pub fn end_frame(&mut self, at: u64) {
        self.run_to(at);
        self.chips.sync();
        self.speak_to(at);
    }

    /// The frame's samples: the speech chip's and the 2A03's.
    #[must_use]
    pub fn outputs(&self) -> (&[i16], &[i16]) {
        (&self.speech_out, &self.chips.out)
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PNSN", 2, |io, version| {
            self.cpu.state(io);
            let c = &mut self.chips;
            c.ram.state(io);
            c.latches.state(io);
            c.apu.state(io);
            c.now.state(io);
            c.apu_at.state(io);
            c.nmi.state(io);
            c.sum.state(io);
            c.phase.state(io);
            self.in_reset.state(io);
            self.speech.state(io);
            self.spoken.state(io);
            if version > 1 {
                self.smooth.0.state(io);
            }
        });
        if io.loading() {
            self.chips.phase %= BIN;
        }
    }
}
