//! Tehkan Senjyo / Star Force / Mega Force / Baluba-louk no Densetsu arcade board driver
//! (`senjyo`, `starforc`, `starforce`, `starforcb`, `starforca`, `megaforc`, `megaforcu`, `baluba`).
//!
//! Hardware overview (from audited MAME `mame0289` BSD-3-Clause `src/mame/tecmo/senjyo.cpp`,
//! copyright Mirko Buffoni):
//! - Main CPU: Zilog Z80 @ 4.0 MHz (`67,584` T-states per `59.1856 Hz` frame), level-latched
//!   VBlank IRQ cleared by writing `$D002`. Encrypted Star Force variants use Sega 315-5015
//!   (`starforce`, `starforcb`) or Sega 315-5018 (`starforca`) opcode/data decryption.
//! - Sound CPU: Zilog Z80 @ 2.0 MHz (`4 MHz / 2`) with daisy-chained Z80 CTC (ch0 -> ch1 cascade
//!   for tempo IRQ, ch2 -> waveform DAC clock) and Z80 PIO (Port A Mode 1 input strobed by main
//!   CPU sound latch writes at `$D004`).
//! - Audio: 3x TI SN76489A @ 2.0 MHz (`$8000`, `$9000`, `$A000`) + 8-bit R2R waveform DAC driven
//!   by 32-byte PROM `07b.bin` and CTC ch2, resampled and mixed via `cab_sched::AudioMixer`.
//! - Video: `256 x 224` visible (`y = 16..240` of `384 x 264` raster @ 6 MHz pixel clock),
//!   gradient stripe background, 3x 16x16 scrolling 3bpp BG tilemaps, 32x32 8x8 per-column
//!   scrolling 3bpp FG tilemap (opaque right HUD columns on `senjyo`), 32 priority-interleaved
//!   16x16 / 32x32 3bpp sprites, 64x64 two-color radar bitmap (`$B800..$BBFF`), and 512-entry
//!   1-byte `IIBBGGRR` palette RAM (`$9C00..$9DFF`).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_sn76489::{Kind as SnKind, Psg as Sn76489};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    DecodedGfx, X_OFF_8, X_OFF_16_TECMO, Y_OFF_8, Y_OFF_16_TECMO, dip_override, draw_tile, expand4,
    rgn_frac,
};
use crate::sega16::crypt315::decode_sega_z80;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Tehkan Senjyo / Star Force hardware.
pub const DRIVER_ID: &str = "senjyo";

const SCREEN_W: usize = 256;
const SCREEN_H: usize = 224;
const VIS_Y_OFFSET: i32 = 16;

const PIXEL_CLOCK_HZ: u64 = 6_000_000;
const HTOTAL: u64 = 384;
const TOTAL_SCANLINES: usize = 264;
const MAIN_CYCLES_PER_LINE: u64 = 256; // 4 MHz / 6 MHz * 384
const SUB_CYCLES_PER_LINE: u64 = 128; // 2 MHz / 6 MHz * 384
const SUB_CLOCK_HZ: u64 = 2_000_000;

/// 32x32 sprite X bit offsets (`senjyo.cpp` `spritelayout2`).
const X_OFF_32: [usize; 32] = [
    0, 1, 2, 3, 4, 5, 6, 7, 64, 65, 66, 67, 68, 69, 70, 71, 256, 257, 258, 259, 260, 261, 262, 263,
    320, 321, 322, 323, 324, 325, 326, 327,
];

/// 32x32 sprite Y bit offsets (`senjyo.cpp` `spritelayout2`).
const Y_OFF_32: [usize; 32] = [
    0, 8, 16, 24, 32, 40, 48, 56, 128, 136, 144, 152, 160, 168, 176, 184, 512, 520, 528, 536, 544,
    552, 560, 568, 640, 648, 656, 664, 672, 680, 688, 696,
];

/// Constructs a boxed [`SenjyoBoard`] driver instance.
///
/// # Errors
/// Returns an error string if required ROM regions are missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SenjyoBoard::new(roms, config)?))
}

#[inline]
const fn decode_iibbggrr(raw: u8) -> [u8; 4] {
    let i = (raw >> 6) & 0x03;
    let r = (raw << 2) & 0x0C;
    let g = raw & 0x0C;
    let b = (raw >> 2) & 0x0C;
    [
        expand4(if r != 0 { r | i } else { 0 }),
        expand4(if g != 0 { g | i } else { 0 }),
        expand4(if b != 0 { b | i } else { 0 }),
        0xFF,
    ]
}

#[derive(Clone, Debug, Default)]
struct CtcChannel {
    control: u8,
    time_constant: u8,
    down_counter: u8,
    prescaler_count: u16,
    waiting_for_tc: bool,
    running: bool,
    irq_pending: bool,
    last_trg: bool,
}

impl Stateful for CtcChannel {
    fn state(&mut self, io: &mut StateIo) {
        self.control.state(io);
        self.time_constant.state(io);
        self.down_counter.state(io);
        self.prescaler_count.state(io);
        self.waiting_for_tc.state(io);
        self.running.state(io);
        self.irq_pending.state(io);
        self.last_trg.state(io);
    }
}

/// Self-contained Zilog Z80 CTC with ch0 -> ch1 cascade and ch2 zero-count tick reporting.
#[derive(Clone, Debug, Default)]
struct SenjyoCtc {
    channels: [CtcChannel; 4],
    vector_base: u8,
}

impl SenjyoCtc {
    fn reset(&mut self) {
        for ch in &mut self.channels {
            *ch = CtcChannel::default();
        }
        self.vector_base = 0;
    }

    fn read(&self, ch: u8) -> u8 {
        self.channels[usize::from(ch & 3)].down_counter
    }

    fn write(&mut self, ch: u8, val: u8) {
        let c = &mut self.channels[usize::from(ch & 3)];
        if c.waiting_for_tc {
            c.time_constant = val;
            c.waiting_for_tc = false;
            let reset_pending = (c.control & 0x02) != 0 || !c.running;
            c.control &= !0x02;
            if reset_pending {
                c.down_counter = val;
                c.prescaler_count = 0;
                c.running = (c.control & 0x40) != 0 || (c.control & 0x08) == 0;
            }
            return;
        }

        if (val & 0x01) == 0 {
            self.vector_base = val & 0xF8;
            return;
        }

        c.control = val;
        if (val & 0x80) == 0 {
            c.irq_pending = false;
        }
        if (val & 0x02) != 0 {
            c.running = false;
            c.irq_pending = false;
            c.prescaler_count = 0;
        }
        if (val & 0x04) != 0 {
            c.waiting_for_tc = true;
        }
    }

    fn trigger(&mut self, ch: u8, high: bool) -> u32 {
        let idx = usize::from(ch & 3);
        let rising_edge = (self.channels[idx].control & 0x10) != 0;
        let prev = self.channels[idx].last_trg;
        self.channels[idx].last_trg = high;

        if high == prev || high != rising_edge {
            return 0;
        }

        let is_counter = (self.channels[idx].control & 0x40) != 0;
        if !is_counter {
            if !self.channels[idx].running
                && (self.channels[idx].control & 0x08) != 0
                && !self.channels[idx].waiting_for_tc
                && (self.channels[idx].control & 0x02) == 0
            {
                self.channels[idx].running = true;
                self.channels[idx].prescaler_count = 0;
            }
            return 0;
        }

        if self.channels[idx].running { self.decrement_channel(idx) } else { 0 }
    }

    /// Advances all timer-mode channels by `cycles` clocks and returns the number of
    /// channel-2 zero-count pulses (used to clock the waveform DAC).
    fn step(&mut self, cycles: u32) -> u32 {
        if cycles == 0 {
            return 0;
        }
        let mut ch2_pulses = 0u32;
        for idx in 0..4 {
            let c = &self.channels[idx];
            if !c.running || (c.control & 0x40) != 0 {
                continue;
            }
            let prescale = if (c.control & 0x20) != 0 { 256u32 } else { 16u32 };
            let total = u32::from(c.prescaler_count) + cycles;
            let ticks = total / prescale;
            self.channels[idx].prescaler_count = (total % prescale) as u16;
            for _ in 0..ticks {
                ch2_pulses += self.decrement_channel(idx);
            }
        }
        ch2_pulses
    }

    fn decrement_channel(&mut self, idx: usize) -> u32 {
        let c = &mut self.channels[idx];
        c.down_counter = c.down_counter.wrapping_sub(1);
        if c.down_counter == 0 {
            c.down_counter = c.time_constant;
            if (c.control & 0x80) != 0 {
                c.irq_pending = true;
            }
            if idx == 0 {
                // Cascade ZC/TO0 -> TRG1.
                let _ = self.trigger(1, true);
                let _ = self.trigger(1, false);
            } else if idx == 2 {
                return 1;
            }
        }
        0
    }

    fn irq_pending(&self) -> bool {
        self.channels.iter().any(|c| c.irq_pending)
    }

    fn acknowledge(&mut self) -> u8 {
        for (idx, ch) in self.channels.iter_mut().enumerate() {
            if ch.irq_pending {
                ch.irq_pending = false;
                return self.vector_base | ((idx as u8) << 1);
            }
        }
        self.vector_base
    }
}

impl Stateful for SenjyoCtc {
    fn state(&mut self, io: &mut StateIo) {
        for ch in &mut self.channels {
            ch.state(io);
        }
        self.vector_base.state(io);
    }
}

#[derive(Clone, Debug, Default)]
struct PioPort {
    mode: u8,
    vector: u8,
    int_enabled: bool,
    expect_dir: bool,
    expect_mask: bool,
    dir_mask: u8,
    int_mask: u8,
    input_latch: u8,
    output_latch: u8,
    irq_pending: bool,
}

impl Stateful for PioPort {
    fn state(&mut self, io: &mut StateIo) {
        self.mode.state(io);
        self.vector.state(io);
        self.int_enabled.state(io);
        self.expect_dir.state(io);
        self.expect_mask.state(io);
        self.dir_mask.state(io);
        self.int_mask.state(io);
        self.input_latch.state(io);
        self.output_latch.state(io);
        self.irq_pending.state(io);
    }
}

/// Self-contained Zilog Z80 PIO (alt register mapping: 0=A data, 1=A ctrl, 2=B data, 3=B ctrl).
#[derive(Clone, Debug, Default)]
struct SenjyoPio {
    ports: [PioPort; 2],
}

impl SenjyoPio {
    fn reset(&mut self) {
        for p in &mut self.ports {
            *p = PioPort::default();
            p.mode = 1; // Mode 1 input after reset.
        }
    }

    fn read_alt(&self, reg: u8) -> u8 {
        match reg & 3 {
            0 => self.ports[0].input_latch,
            2 => {
                let p = &self.ports[1];
                (p.output_latch & !p.dir_mask) | (p.input_latch & p.dir_mask)
            }
            _ => 0xFF,
        }
    }

    fn write_alt(&mut self, reg: u8, val: u8) {
        match reg & 3 {
            0 => self.ports[0].output_latch = val,
            1 => self.write_ctrl(0, val),
            2 => self.ports[1].output_latch = val,
            3 => self.write_ctrl(1, val),
            _ => {}
        }
    }

    fn write_ctrl(&mut self, idx: usize, val: u8) {
        let p = &mut self.ports[idx];
        if p.expect_dir {
            p.dir_mask = val;
            p.expect_dir = false;
            return;
        }
        if p.expect_mask {
            p.int_mask = val;
            p.expect_mask = false;
            return;
        }
        if (val & 0x01) == 0 {
            p.vector = val & 0xFE;
            return;
        }
        match val & 0x0F {
            0x0F => {
                p.mode = val >> 6;
                if p.mode == 3 {
                    p.expect_dir = true;
                }
            }
            0x07 => {
                p.int_enabled = (val & 0x80) != 0;
                p.expect_mask = (val & 0x10) != 0;
                if !p.int_enabled {
                    p.irq_pending = false;
                }
            }
            0x03 => {
                p.int_enabled = (val & 0x80) != 0;
                if !p.int_enabled {
                    p.irq_pending = false;
                }
            }
            _ => {}
        }
    }

    /// Latches a sound command byte on Port A and raises a Mode 1 input interrupt when enabled.
    fn strobe_a(&mut self, val: u8) {
        let p = &mut self.ports[0];
        p.input_latch = val;
        if p.int_enabled {
            p.irq_pending = true;
        }
    }

    fn irq_pending(&self) -> bool {
        self.ports[0].irq_pending || self.ports[1].irq_pending
    }

    fn acknowledge(&mut self) -> u8 {
        for p in &mut self.ports {
            if p.irq_pending {
                p.irq_pending = false;
                return p.vector;
            }
        }
        self.ports[0].vector
    }
}

impl Stateful for SenjyoPio {
    fn state(&mut self, io: &mut StateIo) {
        for p in &mut self.ports {
            p.state(io);
        }
    }
}

struct MainBus<'a> {
    is_starforcb: bool,
    opcodes: &'a [u8],
    data_rom: &'a [u8],
    work_ram: &'a mut [u8; 0x1000],
    fg_videoram: &'a mut [u8; 0x400],
    fg_colorram: &'a mut [u8; 0x400],
    spriteram: &'a mut [u8; 0x80],
    palette_ram: &'a mut [u8; 0x200],
    palette: &'a mut [[u8; 4]; 512],
    attr_ram: &'a mut [u8; 0x40],
    fgscroll: &'a mut [u8; 0x20],
    bgstripes: &'a mut u8,
    scrollx: &'a mut [u8; 3],
    scrolly: &'a mut [[u8; 2]; 3],
    bg_videoram: &'a mut [[u8; 0x800]; 3],
    radarram: &'a mut [u8; 0x400],
    flip_screen: &'a mut bool,
    irq_pending: &'a mut bool,
    pio: &'a mut SenjyoPio,
    in_p1: u8,
    in_p2: u8,
    in_system: u8,
    dsw1: u8,
    dsw2: u8,
}

impl Z80Bus for MainBus<'_> {
    fn fetch(&mut self, addr: u16, at: u64) -> u8 {
        if addr < 0x8000 {
            self.opcodes.get(usize::from(addr)).copied().unwrap_or(0xFF)
        } else {
            self.read(addr, at)
        }
    }

    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.data_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x8FFF => self.work_ram[usize::from(addr - 0x8000)],
            0x9000..=0x93FF => self.fg_videoram[usize::from(addr - 0x9000)],
            0x9400..=0x97FF => self.fg_colorram[usize::from(addr - 0x9400)],
            0x9800..=0x987F => self.spriteram[usize::from(addr - 0x9800)],
            0x9C00..=0x9DFF => self.palette_ram[usize::from(addr - 0x9C00)],
            0x9E00..=0x9E3F => self.attr_ram[usize::from(addr - 0x9E00)],
            0xA000..=0xA7FF => self.bg_videoram[2][usize::from(addr - 0xA000)],
            0xA800..=0xAFFF => self.bg_videoram[1][usize::from(addr - 0xA800)],
            0xB000..=0xB7FF => self.bg_videoram[0][usize::from(addr - 0xB000)],
            0xB800..=0xBBFF => self.radarram[usize::from(addr - 0xB800)],
            0xD000 => self.in_p1,
            0xD001 => self.in_p2,
            0xD002 => self.in_system,
            0xD003 => 0x00,
            0xD004 => self.dsw1,
            0xD005 => self.dsw2,
            0xFE00..=0xFE1F if self.is_starforcb => self.fgscroll[usize::from(addr - 0xFE00)],
            0xFE27 if self.is_starforcb => *self.bgstripes,
            0xFE28..=0xFE29 if self.is_starforcb => self.scrolly[0][usize::from(addr - 0xFE28)],
            0xFE2D if self.is_starforcb => self.scrollx[0],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x8FFF => self.work_ram[usize::from(addr - 0x8000)] = val,
            0x9000..=0x93FF => self.fg_videoram[usize::from(addr - 0x9000)] = val,
            0x9400..=0x97FF => self.fg_colorram[usize::from(addr - 0x9400)] = val,
            0x9800..=0x987F => self.spriteram[usize::from(addr - 0x9800)] = val,
            0x9C00..=0x9DFF => {
                let off = usize::from(addr - 0x9C00);
                self.palette_ram[off] = val;
                self.palette[off] = decode_iibbggrr(val);
            }
            0x9E00..=0x9E3F => {
                let off = usize::from(addr - 0x9E00);
                self.attr_ram[off] = val;
                if self.is_starforcb {
                    match off {
                        0x20..=0x21 => self.scrolly[2][off - 0x20] = val,
                        0x25 => self.scrollx[2] = val,
                        0x30..=0x31 => {
                            self.scrolly[1][off - 0x30] = val;
                            self.scrolly[0][off - 0x30] = val;
                        }
                        0x35 => {
                            self.scrollx[1] = val;
                            self.scrollx[0] = val;
                        }
                        _ => {}
                    }
                } else {
                    match off {
                        0x00..=0x1F => self.fgscroll[off] = val,
                        0x20..=0x21 => self.scrolly[2][off - 0x20] = val,
                        0x25 => self.scrollx[2] = val,
                        0x27 => *self.bgstripes = val,
                        0x28..=0x29 => self.scrolly[1][off - 0x28] = val,
                        0x2D => self.scrollx[1] = val,
                        0x30..=0x31 => self.scrolly[0][off - 0x30] = val,
                        0x35 => self.scrollx[0] = val,
                        _ => {}
                    }
                }
            }
            0xA000..=0xA7FF => self.bg_videoram[2][usize::from(addr - 0xA000)] = val,
            0xA800..=0xAFFF => self.bg_videoram[1][usize::from(addr - 0xA800)] = val,
            0xB000..=0xB7FF => self.bg_videoram[0][usize::from(addr - 0xB000)] = val,
            0xB800..=0xBBFF => self.radarram[usize::from(addr - 0xB800)] = val,
            0xD000 => *self.flip_screen = val != 0,
            0xD002 => *self.irq_pending = false,
            0xD004 => self.pio.strobe_a(val),
            0xFE00..=0xFE1F if self.is_starforcb => self.fgscroll[usize::from(addr - 0xFE00)] = val,
            0xFE27 if self.is_starforcb => *self.bgstripes = val,
            0xFE28..=0xFE29 if self.is_starforcb => {
                self.scrolly[0][usize::from(addr - 0xFE28)] = val;
            }
            0xFE2D if self.is_starforcb => self.scrollx[0] = val,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        // Level-latched IRQ: cleared only by irq_ctrl_w ($D002).
        0xFF
    }
}

struct SoundBus<'a> {
    is_starforcb: bool,
    render_audio: bool,
    rom: &'a [u8],
    ram: &'a mut [u8; 0x400],
    extra_ram: &'a mut [u8; 0x1000],
    dac_prom: &'a [u8; 0x20],
    ctc: &'a mut SenjyoCtc,
    pio: &'a mut SenjyoPio,
    sn: &'a mut [Sn76489; 3],
    ctc_cycle: &'a mut u64,
    dac_clock: &'a mut u8,
    dac_sample: &'a mut u8,
    dac_volume: &'a mut u8,
    dac_enable: &'a mut bool,
    dac_sample_accum: &'a mut u64,
    dac_buf: &'a mut Vec<i16>,
}

impl SoundBus<'_> {
    fn catch_up_ctc_dac(&mut self, target: u64) {
        let rate = u64::from(DEFAULT_SAMPLE_RATE);
        while *self.ctc_cycle < target {
            let rem_num = SUB_CLOCK_HZ.saturating_sub(*self.dac_sample_accum);
            let to_sample = rem_num.div_ceil(rate).max(1);
            let step = (target - *self.ctc_cycle).min(to_sample);
            let pulses = self.ctc.step(step.min(u64::from(u32::MAX)) as u32);
            if pulses > 0 {
                let mut clk = *self.dac_clock;
                let mut smp = *self.dac_sample;
                for _ in 0..pulses {
                    smp = self.dac_prom[usize::from(clk & 0x0F)];
                    clk = clk.wrapping_add(1);
                }
                *self.dac_clock = clk;
                *self.dac_sample = smp;
            }
            *self.ctc_cycle += step;
            *self.dac_sample_accum += step * rate;
            if *self.dac_sample_accum >= SUB_CLOCK_HZ {
                *self.dac_sample_accum -= SUB_CLOCK_HZ;
                if self.render_audio {
                    let s = if *self.dac_enable && *self.dac_volume > 0 {
                        let centered = i32::from(*self.dac_sample) - 128;
                        ((centered * i32::from(*self.dac_volume) * 16) / 15)
                            .clamp(i32::from(i16::MIN), i32::from(i16::MAX))
                            as i16
                    } else {
                        0
                    };
                    self.dac_buf.push(s);
                }
            }
        }
    }
}

impl Z80Bus for SoundBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x4000..=0x43FF => self.ram[usize::from(addr - 0x4000)],
            0xF000..=0xFFFF if self.is_starforcb => self.extra_ram[usize::from(addr - 0xF000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, at: u64) {
        match addr {
            0x4000..=0x43FF => self.ram[usize::from(addr - 0x4000)] = val,
            0x8000 => {
                let _ = self.sn[0].write(val, at);
            }
            0x9000 => {
                let _ = self.sn[1].write(val, at);
            }
            0xA000 => {
                let _ = self.sn[2].write(val, at);
            }
            0xD000 => {
                self.catch_up_ctc_dac(at);
                *self.dac_volume = val & 0x0F;
            }
            0xE000 => {
                self.catch_up_ctc_dac(at);
                *self.dac_enable = (val & 0x01) != 0;
            }
            0xF000..=0xFFFF if self.is_starforcb => {
                self.extra_ram[usize::from(addr - 0xF000)] = val;
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        match p {
            0x00..=0x03 => self.pio.read_alt(p),
            0x08..=0x0B => {
                self.catch_up_ctc_dac(at);
                self.ctc.read(p - 0x08)
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        match p {
            0x00..=0x03 => self.pio.write_alt(p, value),
            0x08..=0x0B => {
                self.catch_up_ctc_dac(at);
                self.ctc.write(p - 0x08, value);
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.catch_up_ctc_dac(at);
        self.ctc.irq_pending() || self.pio.irq_pending()
    }

    fn acknowledge(&mut self, at: u64) -> u8 {
        self.catch_up_ctc_dac(at);
        // Daisy chain order: Z80CTC first, then Z80PIO.
        if self.ctc.irq_pending() { self.ctc.acknowledge() } else { self.pio.acknowledge() }
    }
}

/// Tehkan Senjyo / Star Force / Mega Force / Baluba-louk arcade board implementation.
pub struct SenjyoBoard {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,
    is_senjyo: bool,
    is_baluba: bool,
    is_starforcb: bool,
    scrollhack: bool,

    // Immutable ROM and decoded graphics.
    opcodes: Vec<u8>,
    data_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    dac_prom: [u8; 0x20],
    fgtiles: DecodedGfx,
    bgtiles: [DecodedGfx; 3],
    sprites_16: DecodedGfx,
    sprites_32: DecodedGfx,

    // Main CPU state and memory.
    main_cpu: Z80Cpu,
    work_ram: [u8; 0x1000],
    fg_videoram: [u8; 0x400],
    fg_colorram: [u8; 0x400],
    spriteram: [u8; 0x80],
    palette_ram: [u8; 0x200],
    palette: [[u8; 4]; 512],
    attr_ram: [u8; 0x40],
    fgscroll: [u8; 0x20],
    bgstripes: u8,
    scrollx: [u8; 3],
    scrolly: [[u8; 2]; 3],
    bg_videoram: [[u8; 0x800]; 3],
    radarram: [u8; 0x400],
    flip_screen: bool,
    main_irq_pending: bool,
    coin1_prev: bool,
    coin1_pulse: u8,
    coin2_prev: bool,
    coin2_pulse: u8,

    // Sound CPU, CTC, PIO, 3x SN76489A, and waveform DAC.
    sub_cpu: Z80Cpu,
    sub_ram: [u8; 0x400],
    sub_extra_ram: [u8; 0x1000],
    ctc: SenjyoCtc,
    pio: SenjyoPio,
    sn: [Sn76489; 3],
    ctc_cycle: u64,
    dac_clock: u8,
    dac_sample: u8,
    dac_volume: u8,
    dac_enable: bool,
    dac_sample_accum: u64,
    sample_frac: u64,
    dac_buf: Vec<i16>,
    mixer: AudioMixer,

    fb: Framebuffer,
}

impl SenjyoBoard {
    /// Creates a new [`SenjyoBoard`] from the loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let shortname = roms.desc.shortname;
        let is_senjyo = shortname == "senjyo";
        let is_baluba = shortname == "baluba";
        let is_starforcb = shortname == "starforcb";
        let scrollhack =
            matches!(shortname, "starforc" | "starforca" | "megaforc" | "megaforcu" | "baluba");

        let raw_main = roms.require_region("maincpu")?;
        let (opcodes, data_rom) = match shortname {
            "starforce" | "starforcb" => decode_sega_z80("sega_315_5015", raw_main, 0x8000, 0, 0),
            "starforca" => decode_sega_z80("sega_315_5018", raw_main, 0x8000, 0, 0),
            _ => (raw_main.to_vec(), raw_main.to_vec()),
        };

        let sub_rom = roms.require_region("sub")?.to_vec();
        let fg_rom = roms.require_region("fgtiles")?;
        let mut bg1_rom = roms.require_region("bgtiles1")?.to_vec();
        let mut bg2_rom = roms.require_region("bgtiles2")?.to_vec();
        let bg3_rom = roms.require_region("bgtiles3")?;
        let spr_rom = roms.require_region("sprites")?;
        let dac_slice = roms.require_region("dac")?;

        // Unpack Senjyo bgtiles1/bgtiles2 ROM_CONTINUE(0x4000, 0x1000) layout.
        if is_senjyo {
            if bg1_rom.len() >= 0x5000 {
                bg1_rom.copy_within(0x3000..0x4000, 0x4000);
                bg1_rom[0x3000..0x4000].fill(0);
            }
            if bg2_rom.len() >= 0x5000 {
                bg2_rom.copy_within(0x3000..0x4000, 0x4000);
                bg2_rom[0x3000..0x4000].fill(0);
            }
        }

        let mut dac_prom = [0u8; 0x20];
        let dac_len = dac_slice.len().min(0x20);
        dac_prom[..dac_len].copy_from_slice(&dac_slice[..dac_len]);

        let decode_3bpp_8 = |rom: &[u8]| -> DecodedGfx {
            let planes =
                [rgn_frac(rom.len(), 0, 3), rgn_frac(rom.len(), 1, 3), rgn_frac(rom.len(), 2, 3)];
            let count = (rom.len() / 3) / 8;
            DecodedGfx::decode(rom, &planes, &X_OFF_8, &Y_OFF_8, 64, count)
        };
        let decode_3bpp_16 = |rom: &[u8]| -> DecodedGfx {
            let planes =
                [rgn_frac(rom.len(), 0, 3), rgn_frac(rom.len(), 1, 3), rgn_frac(rom.len(), 2, 3)];
            let count = (rom.len() / 3) / 32;
            DecodedGfx::decode(rom, &planes, &X_OFF_16_TECMO, &Y_OFF_16_TECMO, 32 * 8, count)
        };

        let fgtiles = decode_3bpp_8(fg_rom);
        let bgtiles = [decode_3bpp_16(&bg1_rom), decode_3bpp_16(&bg2_rom), decode_3bpp_16(bg3_rom)];
        let sprites_16 = decode_3bpp_16(spr_rom);

        let spr32_planes = [
            rgn_frac(spr_rom.len(), 0, 3),
            rgn_frac(spr_rom.len(), 1, 3),
            rgn_frac(spr_rom.len(), 2, 3),
        ];
        let spr32_count = (spr_rom.len() / 3) / 128;
        let sprites_32 =
            DecodedGfx::decode(spr_rom, &spr32_planes, &X_OFF_32, &Y_OFF_32, 128 * 8, spr32_count);

        let mut board = Self {
            rom_set: roms.desc,
            config: *config,
            is_senjyo,
            is_baluba,
            is_starforcb,
            scrollhack,
            opcodes,
            data_rom,
            sub_rom,
            dac_prom,
            fgtiles,
            bgtiles,
            sprites_16,
            sprites_32,
            main_cpu: crate::z80::power_on(),
            work_ram: [0; 0x1000],
            fg_videoram: [0; 0x400],
            fg_colorram: [0; 0x400],
            spriteram: [0; 0x80],
            palette_ram: [0; 0x200],
            palette: [[0, 0, 0, 0xFF]; 512],
            attr_ram: [0; 0x40],
            fgscroll: [0; 0x20],
            bgstripes: 0,
            scrollx: [0; 3],
            scrolly: [[0; 2]; 3],
            bg_videoram: [[0; 0x800]; 3],
            radarram: [0; 0x400],
            flip_screen: false,
            main_irq_pending: false,
            coin1_prev: false,
            coin1_pulse: 0,
            coin2_prev: false,
            coin2_pulse: 0,
            sub_cpu: crate::z80::power_on(),
            sub_ram: [0; 0x400],
            sub_extra_ram: [0; 0x1000],
            ctc: SenjyoCtc::default(),
            pio: SenjyoPio::default(),
            sn: [Sn76489::new(SnKind::Ti), Sn76489::new(SnKind::Ti), Sn76489::new(SnKind::Ti)],
            ctc_cycle: 0,
            dac_clock: 0,
            dac_sample: 0,
            dac_volume: 0,
            dac_enable: false,
            dac_sample_accum: 0,
            sample_frac: 0,
            dac_buf: Vec::with_capacity(1024),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            fb: Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32),
        };
        board.reset();
        Ok(board)
    }

    fn rebuild_palette(&mut self) {
        for (slot, &raw) in self.palette.iter_mut().zip(self.palette_ram.iter()) {
            *slot = decode_iibbggrr(raw);
        }
    }

    fn read_ports(&mut self, input: &FrameInput) -> (u8, u8, u8, u8, u8) {
        let map_stick = |player: usize| -> u8 {
            let pad = input.pads[player];
            let lx = input.axes[player][0];
            let ly = input.axes[player][1];
            const DEADZONE: i16 = 8192;

            let mut v = 0u8;
            if pad.has(ArcadePad::RIGHT) || lx > DEADZONE {
                v |= 0x01;
            }
            if pad.has(ArcadePad::LEFT) || lx < -DEADZONE {
                v |= 0x02;
            }
            if pad.has(ArcadePad::UP) || ly > DEADZONE {
                v |= 0x04;
            }
            if pad.has(ArcadePad::DOWN) || ly < -DEADZONE {
                v |= 0x08;
            }
            if pad.has(ArcadePad::BTN1) {
                v |= 0x10;
            }
            v
        };

        let in_p1 = map_stick(0);
        let in_p2 = map_stick(1);

        // Coin input must remain active for 2..9 frames to register reliably.
        let coin1_now = input.pads[0].has(ArcadePad::COIN);
        if coin1_now && !self.coin1_prev {
            self.coin1_pulse = 4;
        }
        self.coin1_prev = coin1_now;
        let coin1_active = self.coin1_pulse > 0;
        if self.coin1_pulse > 0 {
            self.coin1_pulse -= 1;
        }

        let coin2_now = input.pads[1].has(ArcadePad::COIN);
        if coin2_now && !self.coin2_prev {
            self.coin2_pulse = 4;
        }
        self.coin2_prev = coin2_now;
        let coin2_active = self.coin2_pulse > 0;
        if self.coin2_pulse > 0 {
            self.coin2_pulse -= 1;
        }

        let mut in_system = 0u8;
        if coin1_active {
            in_system |= 0x01;
        }
        if coin2_active {
            in_system |= 0x02;
        }
        if input.pads[0].has(ArcadePad::START) {
            in_system |= 0x04;
        }
        if input.pads[1].has(ArcadePad::START) {
            in_system |= 0x08;
        }

        // DSW1 default: Upright cabinet (0x40), Demo Sounds On (0x80), 3 lives, 1C/1C.
        let default_dsw1 = 0xC0u8;
        let default_dsw2 = if self.is_senjyo {
            let diff = match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x80,
                Difficulty::Default | Difficulty::Normal => 0x40,
                Difficulty::Hard => 0x00,
                Difficulty::Hardest => 0xC0,
            };
            0x03 | diff
        } else if self.is_baluba {
            match self.config.difficulty {
                Difficulty::Default | Difficulty::Easiest => 0x00,
                Difficulty::Easy => 0x08,
                Difficulty::Normal => 0x18,
                Difficulty::Hard => 0x28,
                Difficulty::Hardest => 0x38,
            }
        } else {
            match self.config.difficulty {
                Difficulty::Default | Difficulty::Easiest => 0x00,
                Difficulty::Easy => 0x08,
                Difficulty::Normal => 0x10,
                Difficulty::Hard => 0x20,
                Difficulty::Hardest => 0x28,
            }
        };

        let dsw1 = dip_override(input.dip_a, self.config.dip_a, default_dsw1);
        let dsw2 = dip_override(input.dip_b, self.config.dip_b, default_dsw2);
        (in_p1, in_p2, in_system, dsw1, dsw2)
    }

    fn draw_bgbitmap(&mut self) {
        let rgba = self.fb.rgba_mut();
        let stripe_width = self.bgstripes.wrapping_add(1);
        if stripe_width == 0 {
            let bg = self.palette[0];
            for px in rgba.as_chunks_mut::<4>().0 {
                *px = bg;
            }
            return;
        }

        let flip = self.flip_screen;
        let mut pen = 0usize;
        let mut count = 0i32;
        let mut strwid = i32::from(stripe_width);
        if flip {
            strwid ^= 0xFF;
        }

        for x in 0..SCREEN_W {
            let dst_x = if flip { 255 - x } else { x };
            let color = self.palette[384 + pen];
            for y in 0..SCREEN_H {
                let off = (y * SCREEN_W + dst_x) * 4;
                rgba[off..off + 4].copy_from_slice(&color);
            }
            count += 0x10;
            if count >= strwid {
                pen = (pen + 1) & 0x0F;
                count -= strwid;
            }
        }
    }

    fn draw_bg_tilemap(&mut self, layer: usize) {
        let rgba = self.fb.rgba_mut();
        let flip = self.flip_screen;

        let rows = if self.is_senjyo {
            match layer {
                0 => 32usize,
                1 => 48usize,
                _ => 56usize,
            }
        } else {
            32usize
        };
        let tm_h = (rows * 16) as i32;
        let pal_base_layer = 64 + layer * 64;

        let scroll_src = if layer == 1 && self.scrollhack { 0 } else { layer };
        let raw_scrollx = i32::from(self.scrollx[scroll_src]);
        let scrollx = if flip { -raw_scrollx } else { raw_scrollx };
        let scrolly =
            i32::from(self.scrolly[scroll_src][0]) + 256 * i32::from(self.scrolly[scroll_src][1]);

        let vram = &self.bg_videoram[layer];
        let gfx = &self.bgtiles[layer];

        for vis_y in 0..SCREEN_H {
            let screen_y = vis_y as i32 + VIS_Y_OFFSET;
            let tm_y = if flip {
                (255 - screen_y - scrolly).rem_euclid(tm_h)
            } else {
                (screen_y + scrolly).rem_euclid(tm_h)
            } as usize;
            let tile_row = (tm_y >> 4) * 16;
            let py_in_tile = tm_y & 15;
            let dst_row = vis_y * SCREEN_W;

            for sx in 0..SCREEN_W {
                let tm_x = if flip {
                    (255 - sx as i32 + scrollx).rem_euclid(256)
                } else {
                    (sx as i32 + scrollx).rem_euclid(256)
                } as usize;
                let idx = (tile_row + (tm_x >> 4)) & 0x7FF;
                let code = vram[idx];
                let tile = gfx.tile(usize::from(code));
                let pen = tile.get(py_in_tile * 16 + (tm_x & 15)).copied().unwrap_or(0);
                if pen == 0 {
                    continue;
                }
                let color_idx = if layer == 0 {
                    if self.is_senjyo {
                        usize::from((code & 0x70) >> 4)
                    } else {
                        // bitswap<3>((code & 0xe0) >> 5, 1, 0, 2)
                        let b2 = usize::from((code >> 6) & 1);
                        let b1 = usize::from((code >> 5) & 1);
                        let b0 = usize::from((code >> 7) & 1);
                        (b2 << 2) | (b1 << 1) | b0
                    }
                } else {
                    usize::from((code & 0xE0) >> 5)
                };
                let color = self.palette[pal_base_layer + color_idx * 8 + usize::from(pen)];
                let off = (dst_row + sx) * 4;
                rgba[off..off + 4].copy_from_slice(&color);
            }
        }
    }

    fn draw_fg_tilemap(&mut self) {
        let rgba = self.fb.rgba_mut();
        let flip = self.flip_screen;

        for vis_y in 0..SCREEN_H {
            let screen_y = vis_y as i32 + VIS_Y_OFFSET;
            let dst_row = vis_y * SCREEN_W;

            for sx in 0..SCREEN_W {
                let tm_x = if flip { 255 - sx } else { sx };
                let col = tm_x >> 3;
                let col_scroll = i32::from(self.fgscroll[col]);
                let tm_y = if flip {
                    (255 - screen_y - col_scroll).rem_euclid(256)
                } else {
                    (screen_y + col_scroll).rem_euclid(256)
                } as usize;

                let idx = (tm_y >> 3) * 32 + col;
                let attr = self.fg_colorram[idx];
                let code = usize::from(self.fg_videoram[idx]) + (usize::from(attr & 0x10) << 4);
                let color_base = usize::from(attr & 0x07) * 8;
                let flip_y = (attr & 0x80) != 0;
                let force_opaque = self.is_senjyo && col >= 24;

                let py = if flip_y { 7 - (tm_y & 7) } else { tm_y & 7 };
                let px = tm_x & 7;
                let tile = self.fgtiles.tile(code);
                let pen = tile.get(py * 8 + px).copied().unwrap_or(0);
                if pen == 0 && !force_opaque {
                    continue;
                }
                let color = self.palette[color_base + usize::from(pen)];
                let off = (dst_row + sx) * 4;
                rgba[off..off + 4].copy_from_slice(&color);
            }
        }
    }

    fn draw_sprites(&mut self, priority: u8) {
        let rgba = self.fb.rgba_mut();
        let flip = self.flip_screen;

        let mut offs = self.spriteram.len() - 4;
        loop {
            let attr = self.spriteram[offs + 1];
            if ((attr & 0x30) >> 4) == priority {
                let code = self.spriteram[offs];
                let big = if self.is_senjyo { (code & 0x80) != 0 } else { (code & 0xC0) == 0xC0 };

                let mut sy = if big {
                    224 - i32::from(self.spriteram[offs + 2])
                } else {
                    240 - i32::from(self.spriteram[offs + 2])
                };
                let mut sx = i32::from(self.spriteram[offs + 3]);
                let mut flip_x = (attr & 0x40) != 0;
                let mut flip_y = (attr & 0x80) != 0;

                if flip {
                    flip_x = !flip_x;
                    flip_y = !flip_y;
                    if big {
                        sx = 224 - sx;
                        sy = 226 - sy;
                    } else {
                        sx = 240 - sx;
                        sy = 242 - sy;
                    }
                }

                let gfx = if big { &self.sprites_32 } else { &self.sprites_16 };
                let color_base = 320 + usize::from(attr & 0x07) * 8;
                draw_tile(
                    rgba,
                    SCREEN_W,
                    SCREEN_H,
                    gfx,
                    usize::from(code),
                    &self.palette,
                    color_base,
                    sx,
                    sy - VIS_Y_OFFSET,
                    flip_x,
                    flip_y,
                    Some(0),
                );
            }

            if offs == 0 {
                break;
            }
            offs -= 4;
        }
    }

    fn draw_radar(&mut self) {
        let rgba = self.fb.rgba_mut();
        let flip = self.flip_screen;

        for (offs, &byte) in self.radarram.iter().enumerate() {
            if byte == 0 {
                continue;
            }
            let color = if offs < 0x200 {
                [0xFFu8, 0x00, 0x00, 0xFF] // red for enemies
            } else {
                [0xFFu8, 0xFF, 0x00, 0xFF] // yellow for player
            };
            for bit in 0..8usize {
                if (byte & (1u8 << bit)) == 0 {
                    continue;
                }
                let mut sx = (8 * (offs % 8) + bit) + 256 - 64;
                let mut sy = ((offs & 0x1FF) / 8) + 96;
                if flip {
                    sx = 255 - sx;
                    sy = 255 - sy;
                }
                if sx < SCREEN_W && (16..240).contains(&sy) {
                    let off = ((sy - 16) * SCREEN_W + sx) * 4;
                    rgba[off..off + 4].copy_from_slice(&color);
                }
            }
        }
    }

    fn render_frame(&mut self) {
        self.draw_bgbitmap();
        self.draw_sprites(0);
        self.draw_bg_tilemap(2);
        self.draw_sprites(1);
        self.draw_bg_tilemap(1);
        self.draw_sprites(2);
        self.draw_bg_tilemap(0);
        self.draw_sprites(3);
        self.draw_fg_tilemap();
        self.draw_radar();
    }
}

impl ArcadeDriver for SenjyoBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Tehkan {} ({}): 2x Z80 (4 MHz / 2 MHz), Z80 CTC/PIO, 3x SN76489A + DAC, 256x224 @ 59.19 Hz",
            self.rom_set.description, self.rom_set.shortname
        )
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.work_ram.fill(0);
        self.fg_videoram.fill(0);
        self.fg_colorram.fill(0);
        self.spriteram.fill(0);
        self.palette_ram.fill(0);
        self.palette = [[0, 0, 0, 0xFF]; 512];
        self.attr_ram.fill(0);
        self.fgscroll.fill(0);
        self.bgstripes = 0;
        self.scrollx = [0; 3];
        self.scrolly = [[0; 2]; 3];
        for bg in &mut self.bg_videoram {
            bg.fill(0);
        }
        self.radarram.fill(0);
        self.flip_screen = false;
        self.main_irq_pending = false;
        self.coin1_prev = false;
        self.coin1_pulse = 0;
        self.coin2_prev = false;
        self.coin2_pulse = 0;

        self.sub_cpu = crate::z80::power_on();
        self.sub_ram.fill(0);
        self.sub_extra_ram.fill(0);
        self.ctc.reset();
        self.pio.reset();
        self.sn = [Sn76489::new(SnKind::Ti), Sn76489::new(SnKind::Ti), Sn76489::new(SnKind::Ti)];
        self.ctc_cycle = 0;
        self.dac_clock = 0;
        self.dac_sample = 0;
        self.dac_volume = 0;
        self.dac_enable = false;
        self.dac_sample_accum = 0;
        self.sample_frac = 0;
        self.dac_buf.clear();
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in_p1, in_p2, in_system, dsw1, dsw2) = self.read_ports(input);

        self.sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * HTOTAL * (TOTAL_SCANLINES as u64);
        let out_frames = ((self.sample_frac / PIXEL_CLOCK_HZ) as usize).max(1);
        self.sample_frac %= PIXEL_CLOCK_HZ;

        self.mixer.begin_frame(out_frames);
        self.dac_buf.clear();

        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let main_line_cycles = ((MAIN_CYCLES_PER_LINE * speed) / 100).max(1);

        for sl in 0..TOTAL_SCANLINES {
            if sl == 240 {
                self.main_irq_pending = true;
            }

            let main_target = self.main_cpu.cycles().saturating_add(main_line_cycles);
            {
                let mut bus = MainBus {
                    is_starforcb: self.is_starforcb,
                    opcodes: &self.opcodes,
                    data_rom: &self.data_rom,
                    work_ram: &mut self.work_ram,
                    fg_videoram: &mut self.fg_videoram,
                    fg_colorram: &mut self.fg_colorram,
                    spriteram: &mut self.spriteram,
                    palette_ram: &mut self.palette_ram,
                    palette: &mut self.palette,
                    attr_ram: &mut self.attr_ram,
                    fgscroll: &mut self.fgscroll,
                    bgstripes: &mut self.bgstripes,
                    scrollx: &mut self.scrollx,
                    scrolly: &mut self.scrolly,
                    bg_videoram: &mut self.bg_videoram,
                    radarram: &mut self.radarram,
                    flip_screen: &mut self.flip_screen,
                    irq_pending: &mut self.main_irq_pending,
                    pio: &mut self.pio,
                    in_p1,
                    in_p2,
                    in_system,
                    dsw1,
                    dsw2,
                };
                self.main_cpu.run(&mut bus, main_target);
            }

            let sub_target = self.sub_cpu.cycles().saturating_add(SUB_CYCLES_PER_LINE);
            {
                let mut bus = SoundBus {
                    is_starforcb: self.is_starforcb,
                    render_audio,
                    rom: &self.sub_rom,
                    ram: &mut self.sub_ram,
                    extra_ram: &mut self.sub_extra_ram,
                    dac_prom: &self.dac_prom,
                    ctc: &mut self.ctc,
                    pio: &mut self.pio,
                    sn: &mut self.sn,
                    ctc_cycle: &mut self.ctc_cycle,
                    dac_clock: &mut self.dac_clock,
                    dac_sample: &mut self.dac_sample,
                    dac_volume: &mut self.dac_volume,
                    dac_enable: &mut self.dac_enable,
                    dac_sample_accum: &mut self.dac_sample_accum,
                    dac_buf: &mut self.dac_buf,
                };
                self.sub_cpu.run(&mut bus, sub_target);
                bus.catch_up_ctc_dac(self.sub_cpu.cycles());
            }
        }

        let sub_now = self.sub_cpu.cycles();
        for chip in &mut self.sn {
            chip.run_to(sub_now);
            if render_audio {
                self.mixer.mix_resampled_stereo(chip.samples(), 136);
            }
            chip.clear();
        }
        if render_audio && !self.dac_buf.is_empty() {
            self.mixer.mix_resampled_mono(&self.dac_buf, 224);
        }
        let _ = self.mixer.finish_frame(false);

        if render_video {
            self.render_frame();
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SNJY", 1, |io, _| {
            self.main_cpu.state(io);
            self.work_ram.state(io);
            self.fg_videoram.state(io);
            self.fg_colorram.state(io);
            self.spriteram.state(io);
            self.palette_ram.state(io);
            self.attr_ram.state(io);
            self.fgscroll.state(io);
            self.bgstripes.state(io);
            self.scrollx.state(io);
            for s in &mut self.scrolly {
                s.state(io);
            }
            for bg in &mut self.bg_videoram {
                bg.state(io);
            }
            self.radarram.state(io);
            self.flip_screen.state(io);
            self.main_irq_pending.state(io);
            self.coin1_prev.state(io);
            self.coin1_pulse.state(io);
            self.coin2_prev.state(io);
            self.coin2_pulse.state(io);

            self.sub_cpu.state(io);
            self.sub_ram.state(io);
            self.sub_extra_ram.state(io);
            self.ctc.state(io);
            self.pio.state(io);
            for chip in &mut self.sn {
                chip.state(io);
            }
            self.ctc_cycle.state(io);
            self.dac_clock.state(io);
            self.dac_sample.state(io);
            self.dac_volume.state(io);
            self.dac_enable.state(io);
            self.dac_sample_accum.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            self.rebuild_palette();
        }
    }
}
