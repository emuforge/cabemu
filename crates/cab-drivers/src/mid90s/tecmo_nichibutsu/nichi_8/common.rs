//! Shared helpers, chips, and custom audio devices for Nichibutsu 8-bit Z80 boards.
//!
//! Includes:
//! - Resistor network palette weight calculation (`emu/video/resnet.cpp`, `BSD-3-Clause`).
//! - NSC8105 / MS2010-A opcode-swapped MC6802 MCU wrapper (`seicross`, `tubep`, `rjammer`).
//! - 74LS259 8-bit addressable latch and 8-bit sound command latch.
//! - Wiping / Clash-Road 8-channel custom wavetable + oneshot sound chip (`wiping_a.cpp`, `BSD-3-Clause`).
//! - Gomoku Narabe Renju 4-channel custom wavetable + oneshot sound chip (`gomoku_a.cpp`, `BSD-3-Clause`).
//! - Nichibutsu NB1412M2 protection decrypter, timer, and 8-bit DAC controller (`nb1412m2.cpp`, `LGPL-2.1+`).
//! - 2bpp and 4bpp tile/sprite ROM decoders.
#![forbid(unsafe_code)]

use cab_sched::Framebuffer;
use forge_m6800::{Bus as M6800Bus, Cpu as M6800Cpu, Variant as M6800Variant, cc as m6800_cc};
use forge_state::{StateIo, Stateful};

/// Writes a single RGBA8888 pixel into `fb` at `(x, y)` if in bounds.
#[inline]
pub fn set_px(fb: &mut Framebuffer, x: u32, y: u32, color: [u8; 4]) {
    let w = fb.width();
    if x < w && y < fb.height() {
        let off = ((y as usize) * (w as usize) + (x as usize)) * 4;
        fb.rgba_mut()[off..off + 4].copy_from_slice(&color);
    }
}

/// Expands a 4-bit color nibble to an 8-bit RGB channel value (`0x00..=0xFF`).
#[inline]
#[must_use]
pub const fn pal4bit(bits: u8) -> u8 {
    let v = bits & 0x0F;
    (v << 4) | v
}

/// Permutes bits of an 8-bit value from source positions `(b7..=b0)` into output bits `7..=0`.
#[inline]
#[must_use]
#[allow(clippy::too_many_arguments)]
pub const fn bitswap8(v: u8, b7: u8, b6: u8, b5: u8, b4: u8, b3: u8, b2: u8, b1: u8, b0: u8) -> u8 {
    (((v >> b7) & 1) << 7)
        | (((v >> b6) & 1) << 6)
        | (((v >> b5) & 1) << 5)
        | (((v >> b4) & 1) << 4)
        | (((v >> b3) & 1) << 3)
        | (((v >> b2) & 1) << 2)
        | (((v >> b1) & 1) << 1)
        | ((v >> b0) & 1)
}

/// Computes normalized resistor-DAC channel bit weights matching MAME's `compute_resistor_weights`.
///
/// Evaluates up to three parallel resistor networks simultaneously and scales all weights by the
/// network with the largest unscaled sum so its maximum equals `maxval`.
pub fn compute_resistor_weights(
    minval: f64,
    maxval: f64,
    nets: &[(&[i32], i32, i32)],
) -> Vec<Vec<f64>> {
    let mut raw: Vec<Vec<f64>> = Vec::with_capacity(nets.len());
    let mut max_sum = 0.0_f64;

    for &(resistors, pulldown, pullup) in nets {
        let mut weights = Vec::with_capacity(resistors.len());
        let mut sum = 0.0_f64;
        for (n, _) in resistors.iter().enumerate() {
            let mut g0 = if pulldown == 0 { 1.0 / 1e12 } else { 1.0 / f64::from(pulldown) };
            let mut g1 = if pullup == 0 { 1.0 / 1e12 } else { 1.0 / f64::from(pullup) };
            for (j, &r) in resistors.iter().enumerate() {
                if r != 0 {
                    if j == n {
                        g1 += 1.0 / f64::from(r);
                    } else {
                        g0 += 1.0 / f64::from(r);
                    }
                }
            }
            let r0 = 1.0 / g0;
            let r1 = 1.0 / g1;
            let vout = ((maxval - minval) * r0 / (r1 + r0) + minval).clamp(minval, maxval);
            weights.push(vout);
            sum += vout;
        }
        if sum > max_sum {
            max_sum = sum;
        }
        raw.push(weights);
    }

    let scale = if max_sum > 0.0 { maxval / max_sum } else { 1.0 };
    for weights in &mut raw {
        for w in weights.iter_mut() {
            *w *= scale;
        }
    }
    raw
}

/// Combines weighted bit values into a rounded `0..=255` color component.
#[inline]
#[must_use]
pub fn combine_weights(weights: &[f64], bits: &[u8]) -> u8 {
    let mut sum = 0.0_f64;
    for (&w, &b) in weights.iter().zip(bits.iter()) {
        if b != 0 {
            sum += w;
        }
    }
    (sum + 0.5).clamp(0.0, 255.0) as u8
}

// ============================================================================
// 74LS259 8-bit Addressable Latch & 8-bit Sound Command Latch
// ============================================================================

/// 74LS259 8-bit addressable output latch.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ls259 {
    /// Latched output bits `Q0..=Q7`.
    pub q: u8,
}

impl Ls259 {
    /// Resets all 8 latch outputs to `0`.
    pub fn reset(&mut self) {
        self.q = 0;
    }

    /// Writes `bit` (boolean) to output `offset & 7`, returning `(old, new)`.
    #[inline]
    pub fn write_bit(&mut self, offset: u8, bit: bool) -> (bool, bool) {
        let mask = 1u8 << (offset & 7);
        let old = (self.q & mask) != 0;
        if bit {
            self.q |= mask;
        } else {
            self.q &= !mask;
        }
        (old, bit)
    }
}

impl Stateful for Ls259 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"L259", 1, |io, _| {
            self.q.state(io);
        });
    }
}

/// 8-bit inter-CPU sound command latch with separate pending flag.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SoundLatch8 {
    /// Latched command byte.
    pub data: u8,
    /// True when a new command has been written and not yet acknowledged.
    pub pending: bool,
}

impl SoundLatch8 {
    /// Resets the latch data and pending state.
    pub fn reset(&mut self) {
        self.data = 0;
        self.pending = false;
    }

    /// Writes a new command byte and marks the latch pending.
    #[inline]
    pub fn write(&mut self, val: u8) {
        self.data = val;
        self.pending = true;
    }

    /// Reads the latched command byte without clearing `pending`.
    #[inline]
    #[must_use]
    pub const fn read(&self) -> u8 {
        self.data
    }

    /// Clears the pending flag.
    #[inline]
    pub fn acknowledge(&mut self) {
        self.pending = false;
    }
}

impl Stateful for SoundLatch8 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SL8 ", 1, |io, _| {
            self.data.state(io);
            self.pending.state(io);
        });
    }
}

/// One-pole high-pass DC-blocking filter for unipolar AY-3-8910 / DAC audio outputs.
#[derive(Clone, Copy, Debug, Default)]
pub struct DcBlocker {
    prev_x: f32,
    prev_y: f32,
}

impl DcBlocker {
    /// Resets filter history to zero.
    #[inline]
    pub fn reset(&mut self) {
        self.prev_x = 0.0;
        self.prev_y = 0.0;
    }

    /// Filters a single mono sample, removing DC offset while preserving AC energy.
    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let mut y = x - self.prev_x + 0.995 * self.prev_y;
        if y.abs() < 1e-4 && (x - self.prev_x).abs() < 1e-6 {
            y = 0.0;
        }
        self.prev_x = x;
        self.prev_y = y;
        y
    }
}

impl Stateful for DcBlocker {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DCBL", 1, |io, _| {
            self.prev_x.state(io);
            self.prev_y.state(io);
        });
    }
}

// ============================================================================
// NSC8105 / MS2010-A & MC6802 MCU Wrapper
// ============================================================================

/// Wraps [`M6800Cpu`] to support both standard Motorola MC6802 and Nichibutsu's
/// custom NSC8105 / MS2010-A variant (opcode bits 7<->6 and 1<->0 swapped, plus
/// extended index-add opcodes `0xEC` and `0xFC`).
#[derive(Clone, Debug)]
pub struct Nsc8105Mcu {
    /// Underlying MC6802 core.
    pub cpu: M6800Cpu,
    /// True for NSC8105 / MS2010-A; false for standard MC6802.
    pub is_nsc8105: bool,
    /// When true, `step` does not execute instructions (used by `seicross` until released).
    pub halted: bool,
}

impl Nsc8105Mcu {
    /// Creates a new MCU core with optional internal 128-byte RAM (`$0000..=$007F`).
    #[must_use]
    pub fn new(is_nsc8105: bool, internal_ram: bool) -> Self {
        let mut cpu = M6800Cpu::new(M6800Variant::M6802);
        cpu.internal_peripherals = internal_ram;
        Self { cpu, is_nsc8105, halted: false }
    }

    /// Resets the MCU and loads `PC` from `$FFFE..=$FFFF`.
    pub fn reset(&mut self, bus: &mut impl M6800Bus) {
        self.cpu.reset(bus);
    }

    /// Sets the level-sensitive IRQ line.
    #[inline]
    pub fn set_irq(&mut self, asserted: bool) {
        self.cpu.set_irq(asserted);
    }

    /// Sets the edge-sensitive NMI line.
    #[inline]
    pub fn set_nmi(&mut self, asserted: bool) {
        self.cpu.set_nmi(asserted);
    }

    /// Executes one instruction or interrupt on the MCU, returning E-clock cycles elapsed.
    pub fn step(&mut self, bus: &mut impl M6800Bus) -> u32 {
        if self.halted {
            self.cpu.cycles += 2;
            return 2;
        }
        if !self.is_nsc8105 {
            return self.cpu.step(bus);
        }

        // If an interrupt or WAI is pending, delegate directly (interrupts only call `read`, not `fetch`).
        let irq_ready = self.cpu.irq_line && (self.cpu.cc & m6800_cc::I) == 0;
        if self.cpu.nmi_pending || irq_ready || self.cpu.wai || self.cpu.sleeping {
            return self.cpu.step(bus);
        }

        let pc = self.cpu.pc;
        let raw_op = self.peek_raw(bus, pc);
        match raw_op {
            // MS2010-A / NSC8105 custom `ADX #imm8`: X = X + imm8 + C (2 bytes, 4 E-cycles).
            0xEC => {
                let imm = self.peek_raw(bus, pc.wrapping_add(1));
                self.cpu.pc = pc.wrapping_add(2);
                let carry = u32::from(self.cpu.cc & m6800_cc::C);
                let sum = u32::from(self.cpu.x) + u32::from(imm) + carry;
                self.cpu.x = sum as u16;
                self.update_adx_flags(sum);
                self.cpu.cycles += 4;
                4
            }
            // NSC8105 custom `ADX ext16`: X = X + mem16(ext16) + C (3 bytes, 6 E-cycles).
            0xFC => {
                let hi = u16::from(self.peek_raw(bus, pc.wrapping_add(1)));
                let lo = u16::from(self.peek_raw(bus, pc.wrapping_add(2)));
                let ea = (hi << 8) | lo;
                self.cpu.pc = pc.wrapping_add(3);
                let v_hi = u16::from(self.read_raw(bus, ea));
                let v_lo = u16::from(self.read_raw(bus, ea.wrapping_add(1)));
                let val = (v_hi << 8) | v_lo;
                let carry = u32::from(self.cpu.cc & m6800_cc::C);
                let sum = u32::from(self.cpu.x) + u32::from(val) + carry;
                self.cpu.x = sum as u16;
                self.update_adx_flags(sum);
                self.cpu.cycles += 6;
                6
            }
            _ => {
                let mut adapter = NscOpcodeBus { inner: bus, opcode_pc: pc, first_fetch: true };
                self.cpu.step(&mut adapter)
            }
        }
    }

    #[inline]
    fn peek_raw(&self, bus: &mut impl M6800Bus, addr: u16) -> u8 {
        if self.cpu.internal_peripherals && addr < 0x0080 {
            self.cpu.internal_ram[usize::from(addr)]
        } else {
            bus.fetch(addr)
        }
    }

    #[inline]
    fn read_raw(&self, bus: &mut impl M6800Bus, addr: u16) -> u8 {
        if self.cpu.internal_peripherals && addr < 0x0080 {
            self.cpu.internal_ram[usize::from(addr)]
        } else {
            bus.read(addr)
        }
    }

    #[inline]
    fn update_adx_flags(&mut self, sum: u32) {
        if (sum & 0xFFFF) == 0 {
            self.cpu.cc |= m6800_cc::Z;
        } else {
            self.cpu.cc &= !m6800_cc::Z;
        }
        if sum > 0xFFFF {
            self.cpu.cc |= m6800_cc::C;
        } else {
            self.cpu.cc &= !m6800_cc::C;
        }
    }
}

impl Stateful for Nsc8105Mcu {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"N810", 1, |io, _| {
            self.cpu.state(io);
            self.is_nsc8105.state(io);
            self.halted.state(io);
        });
    }
}

struct NscOpcodeBus<'a, B: M6800Bus> {
    inner: &'a mut B,
    opcode_pc: u16,
    first_fetch: bool,
}

impl<B: M6800Bus> M6800Bus for NscOpcodeBus<'_, B> {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        self.inner.read(addr)
    }

    #[inline]
    fn fetch(&mut self, addr: u16) -> u8 {
        let raw = self.inner.fetch(addr);
        if self.first_fetch && addr == self.opcode_pc {
            self.first_fetch = false;
            bitswap8(raw, 6, 7, 5, 4, 3, 2, 0, 1)
        } else {
            raw
        }
    }

    #[inline]
    fn write(&mut self, addr: u16, val: u8) {
        self.inner.write(addr, val);
    }
}

// ============================================================================
// Wiping / Clash-Road 8-Channel Custom Wave Sound (`wiping_a.cpp`)
// ============================================================================

#[derive(Clone, Copy, Debug, Default)]
struct WipingVoice {
    frequency: i32,
    counter: i32,
    volume: i32,
    wave_base: usize,
    oneshot: bool,
    oneshot_playing: bool,
}

impl Stateful for WipingVoice {
    fn state(&mut self, io: &mut StateIo) {
        self.frequency.state(io);
        self.counter.state(io);
        self.volume.state(io);
        let mut wb = self.wave_base as u32;
        wb.state(io);
        if io.loading() {
            self.wave_base = wb as usize;
        }
        self.oneshot.state(io);
        self.oneshot_playing.state(io);
    }
}

/// Nichibutsu / Woodplace 8-channel custom wavetable + oneshot sample synthesizer.
#[derive(Clone, Debug)]
pub struct WipingSound {
    voices: [WipingVoice; 8],
    regs: Vec<u8>,
    samples_rom: Vec<u8>,
    native_rate: u32,
}

impl WipingSound {
    /// Creates a new [`WipingSound`] instance clocked at `native_rate` Hz.
    #[must_use]
    pub fn new(samples_rom: Vec<u8>, native_rate: u32) -> Self {
        Self {
            voices: [WipingVoice::default(); 8],
            regs: vec![0u8; 0x4000],
            samples_rom,
            native_rate: native_rate.max(8_000),
        }
    }

    /// Returns the native sample clock in Hz.
    #[inline]
    #[must_use]
    pub const fn native_rate(&self) -> u32 {
        self.native_rate
    }

    /// Resets voice registers and counters.
    pub fn reset(&mut self) {
        self.regs.fill(0);
        self.voices = [WipingVoice::default(); 8];
    }

    /// Handles a sound register write at `offset` (`0x0000..=0x3FFF`).
    pub fn write(&mut self, offset: u16, data: u8) {
        let off = usize::from(offset & 0x3FFF);
        self.regs[off] = data;

        if off <= 0x3F {
            for (ch, voice) in self.voices.iter_mut().enumerate() {
                let base = ch * 8;
                let mut freq = i32::from(self.regs[0x02 + base] & 0x0F);
                freq = freq * 16 + i32::from(self.regs[0x01 + base] & 0x0F);
                freq = freq * 16 + i32::from(self.regs[base] & 0x0F);
                voice.frequency = freq;
                voice.volume = i32::from(self.regs[0x07 + base] & 0x0F);
                let hi = usize::from(self.regs[0x05 + base] & 0x0F);
                if hi != 0 {
                    let lo = usize::from(self.regs[0x2005 + base] & 0x0F);
                    voice.wave_base = 128 * (16 * hi + lo);
                    voice.oneshot = true;
                } else {
                    voice.wave_base = 16 * usize::from(self.regs[0x03 + base] & 0x0F);
                    voice.oneshot = false;
                    voice.oneshot_playing = false;
                }
            }
        } else if off >= 0x2000 {
            let ch = (off & 0x3F) / 8;
            let voice = &mut self.voices[ch];
            if voice.oneshot {
                voice.counter = 0;
                voice.oneshot_playing = true;
            }
        }
    }

    /// Generates `count` mono `i16` samples at `native_rate` Hz into `out`.
    pub fn generate(&mut self, count: usize, out: &mut Vec<i16>) {
        let start = out.len();
        out.resize(start + count, 0);
        if self.samples_rom.is_empty() || count == 0 {
            return;
        }
        let rom_len = self.samples_rom.len();
        let mut mix = vec![0i32; count];

        for voice in &mut self.voices {
            let f = voice.frequency.wrapping_mul(16);
            let v = voice.volume;
            if v == 0 || f == 0 {
                continue;
            }
            let mut c = voice.counter;
            let wbase = voice.wave_base;

            for slot in &mut mix {
                c = c.wrapping_add(f);
                if voice.oneshot {
                    if voice.oneshot_playing {
                        let offs = (c >> 15) as usize;
                        let byte_idx = wbase.wrapping_add(offs >> 1);
                        let b = if byte_idx < rom_len { self.samples_rom[byte_idx] } else { 0xFF };
                        if b == 0xFF {
                            voice.oneshot_playing = false;
                        } else {
                            let nib = if (offs & 1) != 0 { b & 0x0F } else { (b >> 4) & 0x0F };
                            *slot += (i32::from(nib) - 8) * v;
                        }
                    }
                } else {
                    let offs = ((c >> 15) & 0x1F) as usize;
                    let byte_idx = wbase.wrapping_add(offs >> 1);
                    let b = if byte_idx < rom_len { self.samples_rom[byte_idx] } else { 0x88 };
                    let nib = if (offs & 1) != 0 { b & 0x0F } else { (b >> 4) & 0x0F };
                    *slot += (i32::from(nib) - 8) * v;
                }
            }
            voice.counter = c;
        }

        // MAME scales `mix` against `128 * MAX_VOICES = 1024` -> full scale `32768` is `* 32`.
        for (dst, &m) in out[start..].iter_mut().zip(mix.iter()) {
            *dst = (m * 32).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
        }
    }
}

impl Stateful for WipingSound {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"WIPS", 1, |io, _| {
            for v in &mut self.voices {
                v.state(io);
            }
            self.regs.state(io);
        });
    }
}

// ============================================================================
// Gomoku Narabe Renju 4-Channel Custom Sound (`gomoku_a.cpp`)
// ============================================================================

#[derive(Clone, Copy, Debug, Default)]
struct GomokuVoice {
    frequency: i32,
    counter: i32,
    volume: i32,
    oneshot_playing: bool,
}

impl Stateful for GomokuVoice {
    fn state(&mut self, io: &mut StateIo) {
        self.frequency.state(io);
        self.counter.state(io);
        self.volume.state(io);
        self.oneshot_playing.state(io);
    }
}

/// Gomoku Narabe Renju 4-channel custom wavetable + oneshot synthesizer (48 kHz native).
#[derive(Clone, Debug)]
pub struct GomokuSound {
    voices: [GomokuVoice; 4],
    regs1: [u8; 0x20],
    regs2: [u8; 0x20],
    sound_rom: Vec<u8>,
}

impl GomokuSound {
    /// Native sample rate in Hz (`48_000`).
    pub const NATIVE_RATE: u32 = 48_000;

    /// Creates a new [`GomokuSound`] device backed by the 4 KiB sound ROM.
    #[must_use]
    pub fn new(sound_rom: Vec<u8>) -> Self {
        Self { voices: [GomokuVoice::default(); 4], regs1: [0; 0x20], regs2: [0; 0x20], sound_rom }
    }

    /// Resets sound registers and voice counters.
    pub fn reset(&mut self) {
        self.regs1 = [0; 0x20];
        self.regs2 = [0; 0x20];
        self.voices = [GomokuVoice::default(); 4];
    }

    /// Writes frequency/wave register block 1 (`0x6000..=0x601F`).
    pub fn sound1_w(&mut self, offset: u8, data: u8) {
        self.regs1[usize::from(offset & 0x1F)] = data;
        for ch in 0..3 {
            let base = ch * 8;
            let mut freq = i32::from(self.regs1[0x02 + base] & 0x0F);
            freq = freq * 16 + i32::from(self.regs1[0x01 + base] & 0x0F);
            freq = freq * 16 + i32::from(self.regs1[base] & 0x0F);
            self.voices[ch].frequency = freq;
        }
    }

    /// Writes volume/oneshot register block 2 (`0x6800..=0x681F`).
    pub fn sound2_w(&mut self, offset: u8, data: u8) {
        let off = usize::from(offset & 0x1F);
        self.regs2[off] = data;
        for ch in 0..3 {
            let base = ch * 8;
            self.voices[ch].volume = i32::from(self.regs2[0x06 + base] & 0x0F);
            self.voices[ch].oneshot_playing = false;
        }
        if off == 0x1D {
            let sel = self.regs2[0x1D] & 0x0F;
            let v = &mut self.voices[3];
            v.frequency = if sel < 0x0C { 18_432_000 / 96_000 } else { 18_432_000 / 48_000 };
            v.volume = 8;
            v.counter = 0;
            v.oneshot_playing = sel != 0;
        }
    }

    /// Generates `count` mono `i16` samples at 48 kHz into `out`.
    pub fn generate(&mut self, count: usize, out: &mut Vec<i16>) {
        let start = out.len();
        out.resize(start + count, 0);
        if self.sound_rom.is_empty() || count == 0 {
            return;
        }
        let rom_mask = self.sound_rom.len() - 1;
        let mut mix = vec![0i32; count];

        for (ch, voice) in self.voices.iter_mut().enumerate() {
            let f = voice.frequency.wrapping_mul(16);
            let v = voice.volume;
            if v == 0 || f == 0 {
                continue;
            }
            let w_base = if ch < 3 {
                0x20 * usize::from(self.regs1[0x06 + ch * 8] & 0x0F)
            } else {
                0x100 * usize::from(self.regs2[0x1D] & 0x0F)
            };
            let mut c = voice.counter;
            for slot in &mut mix {
                c = c.wrapping_add(f);
                if ch < 3 {
                    let offs = (w_base | (((c >> 16) as usize) & 0x1F)) & rom_mask;
                    let b = self.sound_rom[offs];
                    let nib = if (c & 0x8000) != 0 { b & 0x0F } else { (b >> 4) & 0x0F };
                    *slot += (i32::from(nib) - 8) * v;
                } else {
                    let offs = (w_base.wrapping_add((c >> 16) as usize)) & 0x0FFF & rom_mask;
                    let b = self.sound_rom[offs];
                    if b == 0xFF {
                        voice.oneshot_playing = false;
                    }
                    if voice.oneshot_playing {
                        let nib = if (c & 0x8000) != 0 { b & 0x0F } else { (b >> 4) & 0x0F };
                        *slot += (i32::from(nib) - 8) * v;
                    }
                }
            }
            voice.counter = c;
        }

        // MAME scales against `128 * 4 = 512` -> full scale `32768` is `* 64`.
        for (dst, &m) in out[start..].iter_mut().zip(mix.iter()) {
            *dst = (m * 64).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
        }
    }
}

impl Stateful for GomokuSound {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GOMS", 1, |io, _| {
            self.regs1.state(io);
            self.regs2.state(io);
            for v in &mut self.voices {
                v.state(io);
            }
        });
    }
}

// ============================================================================
// Nichibutsu NB1412M2 Protection / Timer / DAC Chip (`nb1412m2.cpp`)
// ============================================================================

/// Nichibutsu NB1412M2 sound/protection custom IC (used by `mightguy`).
#[derive(Clone, Debug)]
pub struct Nb1412m2 {
    data_rom: Vec<u8>,
    clock_hz: u32,
    command: u8,
    rom_address: u16,
    adj_address: u16,
    dac_start_address: u16,
    dac_current_address: u16,
    timer_rate: u8,
    rom_op: u8,
    const90: u8,
    timer_reg: bool,
    timer_active: bool,
    timer_accum: f64,
    dac_playback: bool,
    dac_accum: f64,
    dac_level: i16,
    latches: [u8; 6], // 0x92, 0x94, 0xa0, 0xa1, 0xa2, 0xa3
}

impl Nb1412m2 {
    /// Creates a new [`Nb1412m2`] clocked at `clock_hz` (4 MHz in `mightguy`).
    #[must_use]
    pub fn new(data_rom: Vec<u8>, clock_hz: u32) -> Self {
        let mut dev = Self {
            data_rom,
            clock_hz: clock_hz.max(1),
            command: 0xFF,
            rom_address: 0,
            adj_address: 0,
            dac_start_address: 0,
            dac_current_address: 0,
            timer_rate: 2,
            rom_op: 0,
            const90: 0x18,
            timer_reg: false,
            timer_active: false,
            timer_accum: 0.0,
            dac_playback: false,
            dac_accum: 0.0,
            dac_level: 0,
            latches: [0; 6],
        };
        dev.reset();
        dev
    }

    /// Resets internal registers, timer, and DAC playback.
    pub fn reset(&mut self) {
        self.command = 0xFF;
        self.rom_address = 0;
        self.adj_address = 0;
        self.rom_op = 0;
        self.const90 = 0x18;
        self.dac_current_address = 0;
        self.dac_start_address = 0;
        self.timer_reg = false;
        self.timer_active = false;
        self.timer_accum = 0.0;
        self.dac_playback = false;
        self.dac_accum = 0.0;
        self.dac_level = 0;
        self.dac_timer_w(0xD0);
        self.latches = [0; 6];
    }

    /// Selects the active internal register index.
    #[inline]
    pub fn command_w(&mut self, data: u8) {
        self.command = data;
    }

    /// Reads from the currently selected register.
    pub fn data_r(&self) -> u8 {
        match self.command {
            0x37 => self.rom_decrypt_r(),
            0x41 => u8::from(self.timer_reg),
            0x90 => self.const90,
            0x92 => self.latches[0],
            0x94 => self.latches[1],
            0xA0 => self.latches[2],
            0xA1 => self.latches[3],
            0xA2 => self.latches[4],
            0xA3 => self.latches[5],
            _ => 0xFF,
        }
    }

    /// Writes to the currently selected register.
    pub fn data_w(&mut self, data: u8) {
        match self.command {
            0x11 => {
                if data == 0 {
                    self.dac_playback = false;
                }
            }
            0x18 => self.dac_timer_w(data),
            0x19 | 0x42 | 0x43 => {}
            0x32 => {
                if data == 2 {
                    self.dac_current_address = self.dac_start_address;
                    self.dac_accum = 0.0;
                    self.dac_playback = true;
                }
                self.rom_op = data;
            }
            0x33 => self.rom_address = (self.rom_address & 0x00FF) | (u16::from(data) << 8),
            0x34 => self.rom_address = (self.rom_address & 0xFF00) | u16::from(data),
            0x35 => self.adj_address = (self.adj_address & 0x00FF) | (u16::from(data) << 8),
            0x36 => self.adj_address = (self.adj_address & 0xFF00) | u16::from(data),
            0x40 => {
                self.timer_active = true;
                self.timer_accum = 0.0;
            }
            0x41 => {
                self.timer_reg = false;
                self.timer_active = false;
                self.timer_accum = 0.0;
            }
            0x51 => {
                self.dac_start_address = (self.dac_start_address & 0x00FF) | (u16::from(data) << 8);
            }
            0x52 => {
                self.dac_start_address = (self.dac_start_address & 0xFF00) | u16::from(data);
            }
            0x90 => self.const90 = data,
            0x92 => self.latches[0] = data,
            0x94 => self.latches[1] = data,
            0xA0 => self.latches[2] = data,
            0xA1 => self.latches[3] = data,
            0xA2 => self.latches[4] = data,
            0xA3 => self.latches[5] = data,
            _ => {}
        }
    }

    fn dac_timer_w(&mut self, data: u8) {
        self.timer_rate = ((data & 0x30) >> 4) + 1;
    }

    fn rom_decrypt_r(&self) -> u8 {
        if self.data_rom.is_empty() {
            return 0;
        }
        let mask = self.data_rom.len() - 1;
        let adj_byte = self.data_rom[usize::from(self.adj_address) & mask];
        let prot_adj = 0x43u8.wrapping_sub(adj_byte);
        let rom_byte = self.data_rom[usize::from(self.rom_address & 0x1FFF) & mask];
        rom_byte.wrapping_sub(prot_adj)
    }

    /// Advances the internal timer and DAC sample playback by `dt_secs`, returning the current
    /// signed 16-bit DAC output sample.
    pub fn step_seconds(&mut self, dt_secs: f64) -> i16 {
        let rate = f64::from(self.timer_rate.max(1));
        if self.timer_active {
            let hz = f64::from(self.clock_hz) / (256.0 * 35.0) * rate;
            self.timer_accum += dt_secs * hz;
            if self.timer_accum >= 1.0 {
                self.timer_reg = true;
                self.timer_active = false;
                self.timer_accum = 0.0;
            }
        }
        if self.dac_playback && !self.data_rom.is_empty() {
            let dac_hz = f64::from(self.clock_hz) / (256.0 * 12.0) * rate;
            self.dac_accum += dt_secs * dac_hz;
            let mask = self.data_rom.len() - 1;
            while self.dac_accum >= 1.0 && self.dac_playback {
                self.dac_accum -= 1.0;
                let v = self.data_rom[usize::from(self.dac_current_address) & mask];
                self.dac_level = (i16::from(v) - 128) * 128;
                self.dac_current_address = self.dac_current_address.wrapping_add(1) & (mask as u16);
                if v == 0x80 {
                    self.dac_playback = false;
                }
            }
        }
        self.dac_level
    }
}

impl Stateful for Nb1412m2 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"1412", 1, |io, _| {
            self.command.state(io);
            self.rom_address.state(io);
            self.adj_address.state(io);
            self.dac_start_address.state(io);
            self.dac_current_address.state(io);
            self.timer_rate.state(io);
            self.rom_op.state(io);
            self.const90.state(io);
            self.timer_reg.state(io);
            self.timer_active.state(io);
            self.timer_accum.state(io);
            self.dac_playback.state(io);
            self.dac_accum.state(io);
            self.dac_level.state(io);
            self.latches.state(io);
        });
    }
}

// ============================================================================
// Graphics ROM Decoders
// ============================================================================

/// Decodes 8x8 2bpp characters packed with planes `{0, 4}` (16 bytes/tile -> 64 bytes/tile).
///
/// Used by `seicross`, `gomoku`, `wiping`, and `firebatl` layer 1.
#[must_use]
pub fn decode_8x8_2bpp_packed(rom: &[u8]) -> Vec<u8> {
    let count = rom.len() / 16;
    let mut out = vec![0u8; count * 64];
    for t in 0..count {
        let src = &rom[t * 16..(t + 1) * 16];
        let dst = &mut out[t * 64..(t + 1) * 64];
        for y in 0..8 {
            let b0 = src[y * 2];
            let b1 = src[y * 2 + 1];
            for x in 0..4 {
                let shift = 3 - x;
                let p0 = (b0 >> (shift + 4)) & 1;
                let p1 = (b0 >> shift) & 1;
                dst[y * 8 + x] = (p0 << 1) | p1;
                let q0 = (b1 >> (shift + 4)) & 1;
                let q1 = (b1 >> shift) & 1;
                dst[y * 8 + 4 + x] = (q0 << 1) | q1;
            }
        }
    }
    out
}

/// Decodes 16x16 2bpp sprites packed with planes `{0, 4}` (64 bytes/sprite -> 256 bytes/sprite).
///
/// Used by `seicross` and `wiping`.
#[must_use]
pub fn decode_16x16_2bpp_packed(rom: &[u8]) -> Vec<u8> {
    let count = rom.len() / 64;
    let mut out = vec![0u8; count * 256];
    for t in 0..count {
        let src = &rom[t * 64..(t + 1) * 64];
        let dst = &mut out[t * 256..(t + 1) * 256];
        for qy in 0..2 {
            for qx in 0..2 {
                let q_off = qy * 32 + qx * 16;
                for y in 0..8 {
                    let b0 = src[q_off + y * 2];
                    let b1 = src[q_off + y * 2 + 1];
                    let dy = qy * 8 + y;
                    let dx = qx * 8;
                    for x in 0..4 {
                        let shift = 3 - x;
                        let p0 = (b0 >> (shift + 4)) & 1;
                        let p1 = (b0 >> shift) & 1;
                        dst[dy * 16 + dx + x] = (p0 << 1) | p1;
                        let q0 = (b1 >> (shift + 4)) & 1;
                        let q1 = (b1 >> shift) & 1;
                        dst[dy * 16 + dx + 4 + x] = (q0 << 1) | q1;
                    }
                }
            }
        }
    }
    out
}

/// Decodes `gfx_8x8x4_packed_lsb` (32 bytes/tile -> 64 bytes/tile, low nibble first).
#[must_use]
pub fn decode_8x8_4bpp_packed_lsb(rom: &[u8]) -> Vec<u8> {
    let count = rom.len() / 32;
    let mut out = vec![0u8; count * 64];
    for (i, &b) in rom[..count * 32].iter().enumerate() {
        out[i * 2] = b & 0x0F;
        out[i * 2 + 1] = (b >> 4) & 0x0F;
    }
    out
}

/// Decodes `gfx_16x16x4_packed_lsb` (128 bytes/tile -> 256 bytes/tile, low nibble first).
#[must_use]
pub fn decode_16x16_4bpp_packed_lsb(rom: &[u8]) -> Vec<u8> {
    let count = rom.len() / 128;
    let mut out = vec![0u8; count * 256];
    for (i, &b) in rom[..count * 128].iter().enumerate() {
        out[i * 2] = b & 0x0F;
        out[i * 2 + 1] = (b >> 4) & 0x0F;
    }
    out
}

/// Decodes `clshroad` 8x8 4bpp split-half planar-packed tiles (`RGN_FRAC(1,2) + {0,4}, {0,4}`).
#[must_use]
pub fn decode_8x8_4bpp_split_halves(rom: &[u8]) -> Vec<u8> {
    let half = rom.len() / 2;
    let count = half / 16;
    let mut out = vec![0u8; count * 64];
    for t in 0..count {
        let hi_src = &rom[half + t * 16..half + (t + 1) * 16];
        let lo_src = &rom[t * 16..(t + 1) * 16];
        let dst = &mut out[t * 64..(t + 1) * 64];
        for y in 0..8 {
            for col_pair in 0..2 {
                let hb = hi_src[y * 2 + col_pair];
                let lb = lo_src[y * 2 + col_pair];
                for x in 0..4 {
                    let shift = 3 - x;
                    let p3 = (hb >> (shift + 4)) & 1;
                    let p2 = (hb >> shift) & 1;
                    let p1 = (lb >> (shift + 4)) & 1;
                    let p0 = (lb >> shift) & 1;
                    dst[y * 8 + col_pair * 4 + x] = (p3 << 3) | (p2 << 2) | (p1 << 1) | p0;
                }
            }
        }
    }
    out
}

/// Decodes `clshroad` / `firebatl` 16x16 4bpp split-half tiles (`RGN_FRAC(1,2) + {0,4}, {0,4}`).
#[must_use]
pub fn decode_16x16_4bpp_split_halves(rom: &[u8]) -> Vec<u8> {
    let half = rom.len() / 2;
    let count = half / 64;
    let mut out = vec![0u8; count * 256];
    for t in 0..count {
        let hi_src = &rom[half + t * 64..half + (t + 1) * 64];
        let lo_src = &rom[t * 64..(t + 1) * 64];
        let dst = &mut out[t * 256..(t + 1) * 256];
        for qy in 0..2 {
            for qx in 0..2 {
                let q_off = qy * 32 + qx * 16;
                for y in 0..8 {
                    let dy = qy * 8 + y;
                    let dx = qx * 8;
                    for col_pair in 0..2 {
                        let hb = hi_src[q_off + y * 2 + col_pair];
                        let lb = lo_src[q_off + y * 2 + col_pair];
                        for x in 0..4 {
                            let shift = 3 - x;
                            let p3 = (hb >> (shift + 4)) & 1;
                            let p2 = (hb >> shift) & 1;
                            let p1 = (lb >> (shift + 4)) & 1;
                            let p0 = (lb >> shift) & 1;
                            dst[dy * 16 + dx + col_pair * 4 + x] =
                                (p3 << 3) | (p2 << 2) | (p1 << 1) | p0;
                        }
                    }
                }
            }
        }
    }
    out
}

/// Decodes `cop01` / `mightguy` 16x16 4bpp split-half sprites.
#[must_use]
pub fn decode_cop01_sprites(rom: &[u8]) -> Vec<u8> {
    let half = rom.len() / 2;
    let count = half / 64;
    let mut out = vec![0u8; count * 256];
    for t in 0..count {
        let lo_src = &rom[t * 64..(t + 1) * 64];
        let hi_src = &rom[half + t * 64..half + (t + 1) * 64];
        let dst = &mut out[t * 256..(t + 1) * 256];
        for y in 0..16 {
            for g in 0..4 {
                let b_hi = hi_src[y * 4 + g];
                let b_lo = lo_src[y * 4 + g];
                let base = y * 16 + g * 4;
                dst[base] = b_hi & 0x0F;
                dst[base + 1] = (b_hi >> 4) & 0x0F;
                dst[base + 2] = b_lo & 0x0F;
                dst[base + 3] = (b_lo >> 4) & 0x0F;
            }
        }
    }
    out
}
