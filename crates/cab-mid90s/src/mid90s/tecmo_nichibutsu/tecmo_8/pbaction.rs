//! Tehkan Pinball Action arcade board driver
//! (`pbaction`, `pbaction2`, `pbaction3`, `pbaction4`, `pbactiont`, `pbactiont2`).
//!
//! Hardware overview (from audited MAME `mame0289` BSD-3-Clause `src/mame/tecmo/pbaction.cpp`,
//! copyright Nicola Salmoria):
//! - Main CPU: Zilog Z80 @ 4.0 MHz (`66,667` T-states per 60 Hz frame), VBlank NMI gated by `$E600`.
//!   Encrypted sets (`pbaction2`, `pbaction3`, `pbaction4`) use Sega 315-5128 opcode/data
//!   decryption over `$0000..$8000` (with an additional pre-bitswap and `$C000` startup check on
//!   `pbaction2`).
//! - Sound CPU: Zilog Z80 @ 3.0 MHz (`12 MHz / 4`) with Z80 CTC daisy-chained IM2 interrupts
//!   (channel 0 triggered by main CPU sound latch writes at `$E800`).
//! - Audio: 3x AY-3-8910 @ 1.5 MHz (`12 MHz / 8`) on I/O ports `$10/$11`, `$20/$21`, `$30/$31`,
//!   DC-blocked and mixed via `cab_sched::AudioMixer`.
//! - Video: `256 x 224` visible (`y = 16..240` of `32 x 32` 8x8 tilemaps), 4bpp opaque BG layer,
//!   3bpp 16x16 and 32x32 sprites, 3bpp transparent FG layer, shared horizontal scroll, and
//!   256-entry `xBGR_444` little-endian palette RAM (`$E400..$E5FF`).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    DcBlocker, DecodedGfx, SoundLatch, X_OFF_8, X_OFF_16_TECMO, Y_OFF_8, Y_OFF_16_TECMO,
    dip_override, draw_tile, rgb444_xbgr, rgn_frac,
};
use crate::sega16::crypt315::decode_sega_z80;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Tehkan Pinball Action hardware.
pub const DRIVER_ID: &str = "pbaction";

const SCREEN_W: usize = 256;
const SCREEN_H: usize = 224;
const VIS_Y_OFFSET: i32 = 16;

const MAIN_CLOCK_HZ: u64 = 4_000_000;
const SOUND_CLOCK_HZ: u64 = 12_000_000 / 4; // 3.0 MHz
const AY_CLOCK_HZ: u64 = 12_000_000 / 8; // 1.5 MHz
const REFRESH_HZ: u64 = 60;
const MAIN_CYCLES_PER_FRAME: u64 = MAIN_CLOCK_HZ / REFRESH_HZ; // 66,666
const SOUND_CYCLES_PER_FRAME: u64 = SOUND_CLOCK_HZ / REFRESH_HZ; // 50,000
const SAMPLES_PER_FRAME: usize = (DEFAULT_SAMPLE_RATE as u64 / REFRESH_HZ) as usize; // 735
const SLICES_PER_FRAME: usize = 30;

/// 32x32 sprite X bit offsets (`STEP8(0,1), STEP8(64,1), STEP8(256,1), STEP8(320,1)`).
const X_OFF_32: [usize; 32] = [
    0, 1, 2, 3, 4, 5, 6, 7, 64, 65, 66, 67, 68, 69, 70, 71, 256, 257, 258, 259, 260, 261, 262, 263,
    320, 321, 322, 323, 324, 325, 326, 327,
];

/// 32x32 sprite Y bit offsets (`STEP8(0,8), STEP8(128,8), STEP8(512,8), STEP8(640,8)`).
const Y_OFF_32: [usize; 32] = [
    0, 8, 16, 24, 32, 40, 48, 56, 128, 136, 144, 152, 160, 168, 176, 184, 512, 520, 528, 536, 544,
    552, 560, 568, 640, 648, 656, 664, 672, 680, 688, 696,
];

/// Constructs a boxed [`PbActionBoard`] driver instance.
///
/// # Errors
/// Returns an error string if required ROM regions are missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(PbActionBoard::new(roms, config)?))
}

#[inline]
#[allow(clippy::too_many_arguments)]
const fn bitswap8(v: u8, b7: u8, b6: u8, b5: u8, b4: u8, b3: u8, b2: u8, b1: u8, b0: u8) -> u8 {
    (((v >> b7) & 1) << 7)
        | (((v >> b6) & 1) << 6)
        | (((v >> b5) & 1) << 5)
        | (((v >> b4) & 1) << 4)
        | (((v >> b3) & 1) << 3)
        | (((v >> b2) & 1) << 2)
        | (((v >> b1) & 1) << 1)
        | ((v >> b0) & 1)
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

/// Self-contained Zilog Z80 CTC (4-channel counter/timer with IM2 interrupt vectoring).
#[derive(Clone, Debug, Default)]
struct Z80Ctc {
    channels: [CtcChannel; 4],
    vector_base: u8,
}

impl Z80Ctc {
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
                // Counter mode (bit 6 = 1) or timer auto-start (bit 3 = 0).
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

    fn trigger(&mut self, ch: u8, high: bool) {
        let idx = usize::from(ch & 3);
        let rising_edge = (self.channels[idx].control & 0x10) != 0;
        let prev = self.channels[idx].last_trg;
        self.channels[idx].last_trg = high;

        if high == prev || high != rising_edge {
            return;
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
            return;
        }

        if self.channels[idx].running {
            self.decrement_channel(idx);
        }
    }

    fn step(&mut self, cycles: u32) {
        if cycles == 0 {
            return;
        }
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
                self.decrement_channel(idx);
            }
        }
    }

    fn decrement_channel(&mut self, idx: usize) {
        let c = &mut self.channels[idx];
        c.down_counter = c.down_counter.wrapping_sub(1);
        if c.down_counter == 0 {
            c.down_counter = c.time_constant;
            if (c.control & 0x80) != 0 {
                c.irq_pending = true;
            }
        }
    }

    fn irq_pending(&self) -> bool {
        self.channels.iter().any(|c| c.irq_pending)
    }

    fn clear_all_irqs(&mut self) {
        for c in &mut self.channels {
            c.irq_pending = false;
        }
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

impl Stateful for Z80Ctc {
    fn state(&mut self, io: &mut StateIo) {
        for ch in &mut self.channels {
            ch.state(io);
        }
        self.vector_base.state(io);
    }
}

struct MainBus<'a> {
    is_pbaction2: bool,
    has_tecfri_io: bool,
    opcodes: &'a [u8],
    data_rom: &'a [u8],
    work_ram: &'a mut [u8; 0x1000],
    fg_videoram: &'a mut [u8; 0x400],
    fg_colorram: &'a mut [u8; 0x400],
    bg_videoram: &'a mut [u8; 0x400],
    bg_colorram: &'a mut [u8; 0x400],
    spriteram: &'a mut [u8; 0x80],
    palette_ram: &'a mut [u8; 0x200],
    palette: &'a mut [[u8; 4]; 256],
    nmi_mask: &'a mut bool,
    nmi_pending: &'a mut bool,
    flip_screen: &'a mut bool,
    scroll: &'a mut i16,
    sound_latch: &'a mut SoundLatch,
    ctc: &'a mut Z80Ctc,
    pc_est: &'a mut u16,
    in_p1: u8,
    in_p2: u8,
    in_system: u8,
    dsw1: u8,
    dsw2: u8,
}

impl Z80Bus for MainBus<'_> {
    fn fetch(&mut self, addr: u16, at: u64) -> u8 {
        *self.pc_est = addr.wrapping_add(1);
        if addr < 0xC000 {
            self.opcodes.get(usize::from(addr)).copied().unwrap_or(0xFF)
        } else {
            self.read(addr, at)
        }
    }

    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        if addr < 0xC000 && addr == *self.pc_est {
            *self.pc_est = addr.wrapping_add(1);
        }
        match addr {
            0x0000..=0xBFFF => self.data_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0xC000 if self.is_pbaction2 && *self.pc_est == 0xAB80 => 0,
            0xC000..=0xCFFF => self.work_ram[usize::from(addr - 0xC000)],
            0xD000..=0xD3FF => self.fg_videoram[usize::from(addr - 0xD000)],
            0xD400..=0xD7FF => self.fg_colorram[usize::from(addr - 0xD400)],
            0xD800..=0xDBFF => self.bg_videoram[usize::from(addr - 0xD800)],
            0xDC00..=0xDFFF => self.bg_colorram[usize::from(addr - 0xDC00)],
            0xE000..=0xE07F => self.spriteram[usize::from(addr - 0xE000)],
            0xE400..=0xE5FF => self.palette_ram[usize::from(addr - 0xE400)],
            0xE600 => self.in_p1,
            0xE601 => self.in_p2,
            0xE602 => self.in_system,
            0xE604 => self.dsw1,
            0xE605 => self.dsw2,
            0xE606 => 0x00,
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC000..=0xCFFF => self.work_ram[usize::from(addr - 0xC000)] = val,
            0xD000..=0xD3FF => self.fg_videoram[usize::from(addr - 0xD000)] = val,
            0xD400..=0xD7FF => self.fg_colorram[usize::from(addr - 0xD400)] = val,
            0xD800..=0xDBFF => self.bg_videoram[usize::from(addr - 0xD800)] = val,
            0xDC00..=0xDFFF => self.bg_colorram[usize::from(addr - 0xDC00)] = val,
            0xE000..=0xE07F => self.spriteram[usize::from(addr - 0xE000)] = val,
            0xE400..=0xE5FF => {
                let off = usize::from(addr - 0xE400);
                self.palette_ram[off] = val;
                let entry = off >> 1;
                self.palette[entry] =
                    rgb444_xbgr(self.palette_ram[entry * 2 + 1], self.palette_ram[entry * 2]);
            }
            0xE600 => {
                *self.nmi_mask = (val & 1) != 0;
                if !*self.nmi_mask {
                    *self.nmi_pending = false;
                }
            }
            0xE604 => {
                *self.flip_screen = (val & 1) != 0;
            }
            0xE606 => {
                let mut s = i16::from(val) - 3;
                if *self.flip_screen {
                    s = -s;
                }
                *self.scroll = s;
            }
            0xE800 => {
                self.sound_latch.write(val);
                self.ctc.trigger(0, false);
                self.ctc.trigger(0, true);
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if self.has_tecfri_io && (port & 0xFF) == 0x00 { 0x00 } else { 0xFF }
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if *self.nmi_pending {
            *self.nmi_pending = false;
            true
        } else {
            false
        }
    }
}

struct SoundBus<'a> {
    alt_sound: bool,
    rom: &'a [u8],
    ram: &'a mut [u8; 0x800],
    sound_latch: &'a mut SoundLatch,
    ctc: &'a mut Z80Ctc,
    ctc_cycle: &'a mut u64,
    ay: &'a mut [Ym2149; 3],
    ay_addr: &'a mut [u8; 3],
}

impl SoundBus<'_> {
    fn catch_up_ctc(&mut self, at: u64) {
        if at > *self.ctc_cycle {
            let delta = (at - *self.ctc_cycle).min(u64::from(u32::MAX)) as u32;
            self.ctc.step(delta);
            *self.ctc_cycle = at;
        }
    }
}

impl Z80Bus for SoundBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x4000..=0x47FF => self.ram[usize::from(addr - 0x4000)],
            0x8000 => {
                if !self.alt_sound {
                    self.ctc.clear_all_irqs();
                }
                self.sound_latch.read()
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x4000..=0x47FF => self.ram[usize::from(addr - 0x4000)] = val,
            0xFFFF if !self.alt_sound => self.ctc.clear_all_irqs(),
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        if p <= 0x03 {
            self.catch_up_ctc(at);
            self.ctc.read(p)
        } else {
            0xFF
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        match p {
            0x00..=0x03 => {
                self.catch_up_ctc(at);
                self.ctc.write(p, value);
            }
            0x10 => self.ay_addr[0] = value & 0x0F,
            0x11 => self.ay[0].write(self.ay_addr[0], value),
            0x20 => self.ay_addr[1] = value & 0x0F,
            0x21 => self.ay[1].write(self.ay_addr[1], value),
            0x30 => self.ay_addr[2] = value & 0x0F,
            0x31 => self.ay[2].write(self.ay_addr[2], value),
            _ => {}
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.catch_up_ctc(at);
        self.ctc.irq_pending()
    }

    fn acknowledge(&mut self, at: u64) -> u8 {
        self.catch_up_ctc(at);
        self.ctc.acknowledge()
    }
}

/// Tehkan Pinball Action arcade board implementation.
pub struct PbActionBoard {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,
    is_pbaction2: bool,
    alt_sound: bool,
    has_tecfri_io: bool,

    // Immutable ROM and decoded graphics.
    opcodes: Vec<u8>,
    data_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    fgchars: DecodedGfx,
    bgchars: DecodedGfx,
    sprites_16: DecodedGfx,
    sprites_32: DecodedGfx,

    // Main CPU state and memory.
    main_cpu: Z80Cpu,
    work_ram: [u8; 0x1000],
    fg_videoram: [u8; 0x400],
    fg_colorram: [u8; 0x400],
    bg_videoram: [u8; 0x400],
    bg_colorram: [u8; 0x400],
    spriteram: [u8; 0x80],
    palette_ram: [u8; 0x200],
    palette: [[u8; 4]; 256],
    nmi_mask: bool,
    nmi_pending: bool,
    flip_screen: bool,
    scroll: i16,
    pc_est: u16,

    // Sound CPU, CTC, and 3x AY-3-8910 state.
    sound_cpu: Z80Cpu,
    audio_ram: [u8; 0x800],
    sound_latch: SoundLatch,
    ctc: Z80Ctc,
    ctc_cycle: u64,
    ay: [Ym2149; 3],
    ay_addr: [u8; 3],
    ay_clock_accum: u64,
    dc_blocker: DcBlocker,
    ay_buf: Vec<i16>,
    mixer: AudioMixer,

    fb: Framebuffer,
}

impl PbActionBoard {
    /// Creates a new [`PbActionBoard`] from the loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let shortname = roms.desc.shortname;
        let encrypted = matches!(shortname, "pbaction2" | "pbaction3" | "pbaction4");
        let is_pbaction2 = shortname == "pbaction2";
        let alt_sound = matches!(shortname, "pbaction2" | "pbaction3" | "pbaction4" | "pbactiont");
        let has_tecfri_io = shortname == "pbactiont";

        let mut raw_main = roms.require_region("maincpu")?.to_vec();
        if is_pbaction2 {
            let limit = raw_main.len().min(0xC000);
            for byte in &mut raw_main[..limit] {
                *byte = bitswap8(*byte, 7, 6, 5, 4, 1, 2, 3, 0);
            }
        }
        let (opcodes, data_rom) = if encrypted {
            decode_sega_z80("sega_315_5128", &raw_main, 0x8000, 0, 0)
        } else {
            (raw_main.clone(), raw_main)
        };

        let audio_rom = roms.require_region("audiocpu")?.to_vec();
        let fg_rom = roms.require_region("fgchars")?;
        let bg_rom = roms.require_region("bgchars")?;
        let spr_rom = roms.require_region("sprites")?;

        let fg_planes = [
            rgn_frac(fg_rom.len(), 0, 3),
            rgn_frac(fg_rom.len(), 1, 3),
            rgn_frac(fg_rom.len(), 2, 3),
        ];
        let fgchars = DecodedGfx::decode(fg_rom, &fg_planes, &X_OFF_8, &Y_OFF_8, 64, 0);

        let bg_planes = [
            rgn_frac(bg_rom.len(), 0, 4),
            rgn_frac(bg_rom.len(), 1, 4),
            rgn_frac(bg_rom.len(), 2, 4),
            rgn_frac(bg_rom.len(), 3, 4),
        ];
        let bgchars = DecodedGfx::decode(bg_rom, &bg_planes, &X_OFF_8, &Y_OFF_8, 64, 0);

        let spr_planes_16 = [
            rgn_frac(spr_rom.len(), 0, 3),
            rgn_frac(spr_rom.len(), 1, 3),
            rgn_frac(spr_rom.len(), 2, 3),
        ];
        let spr16_count = (spr_rom.len() / 3) / 32;
        let sprites_16 = DecodedGfx::decode(
            spr_rom,
            &spr_planes_16,
            &X_OFF_16_TECMO,
            &Y_OFF_16_TECMO,
            32 * 8,
            spr16_count,
        );

        // Large 32x32 sprites start at byte offset 0x1000 into each 1/3 bitplane of "sprites".
        let base_bit = 0x1000 * 8;
        let spr_planes_32 = [
            base_bit + rgn_frac(spr_rom.len(), 0, 3),
            base_bit + rgn_frac(spr_rom.len(), 1, 3),
            base_bit + rgn_frac(spr_rom.len(), 2, 3),
        ];
        let spr32_count = (spr_rom.len() / 6) / 128;
        let sprites_32 =
            DecodedGfx::decode(spr_rom, &spr_planes_32, &X_OFF_32, &Y_OFF_32, 128 * 8, spr32_count);

        let mut board = Self {
            rom_set: roms.desc,
            config: *config,
            is_pbaction2,
            alt_sound,
            has_tecfri_io,
            opcodes,
            data_rom,
            audio_rom,
            fgchars,
            bgchars,
            sprites_16,
            sprites_32,
            main_cpu: crate::z80::power_on(),
            work_ram: [0; 0x1000],
            fg_videoram: [0; 0x400],
            fg_colorram: [0; 0x400],
            bg_videoram: [0; 0x400],
            bg_colorram: [0; 0x400],
            spriteram: [0; 0x80],
            palette_ram: [0; 0x200],
            palette: [[0, 0, 0, 0xFF]; 256],
            nmi_mask: false,
            nmi_pending: false,
            flip_screen: false,
            scroll: 0,
            pc_est: 0,
            sound_cpu: crate::z80::power_on(),
            audio_ram: [0; 0x800],
            sound_latch: SoundLatch::default(),
            ctc: Z80Ctc::default(),
            ctc_cycle: 0,
            ay: [Ym2149::ay38910(), Ym2149::ay38910(), Ym2149::ay38910()],
            ay_addr: [0; 3],
            ay_clock_accum: 0,
            dc_blocker: DcBlocker::default(),
            ay_buf: Vec::with_capacity(SAMPLES_PER_FRAME),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            fb: Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32),
        };
        board.reset();
        Ok(board)
    }

    fn rebuild_palette(&mut self) {
        for (i, slot) in self.palette.iter_mut().enumerate() {
            *slot = rgb444_xbgr(self.palette_ram[i * 2 + 1], self.palette_ram[i * 2]);
        }
    }

    fn read_ports(&self, input: &FrameInput) -> (u8, u8, u8, u8, u8) {
        let map_player = |pad: ArcadePad| -> u8 {
            let mut v = 0u8;
            if pad.has(ArcadePad::BTN3) || pad.has(ArcadePad::UP) {
                v |= 0x01;
            }
            if pad.has(ArcadePad::BTN4) || pad.has(ArcadePad::DOWN) {
                v |= 0x04;
            }
            if pad.has(ArcadePad::BTN1) || pad.has(ArcadePad::LEFT) {
                v |= 0x08;
            }
            if pad.has(ArcadePad::BTN2) || pad.has(ArcadePad::RIGHT) {
                v |= 0x10;
            }
            v
        };

        let in_p1 = map_player(input.pads[0]);
        let in_p2 = map_player(input.pads[1]);

        let mut in_system = 0u8;
        if input.pads[0].has(ArcadePad::COIN) {
            in_system |= 0x01;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            in_system |= 0x02;
        }
        if input.pads[0].has(ArcadePad::START) {
            in_system |= 0x04;
        }
        if input.pads[1].has(ArcadePad::START) {
            in_system |= 0x08;
        }

        // DSW1 default: Upright cabinet (0x40), 3 lives, 1C/1C, Demo Sounds On.
        let default_dsw1 = 0x40u8;
        let diff_bits = match self.config.difficulty {
            Difficulty::Default | Difficulty::Easiest | Difficulty::Easy => 0x00,
            Difficulty::Normal => 0x50,
            Difficulty::Hard => 0xA0,
            Difficulty::Hardest => 0xF0,
        };
        let dsw1 = dip_override(input.dip_a, self.config.dip_a, default_dsw1);
        let dsw2 = dip_override(input.dip_b, self.config.dip_b, diff_bits);
        (in_p1, in_p2, in_system, dsw1, dsw2)
    }

    fn draw_bg_layer(&mut self) {
        let rgba = self.fb.rgba_mut();
        let scroll = i32::from(self.scroll);
        let flip = self.flip_screen;

        for vis_y in 0..SCREEN_H {
            let screen_y = vis_y as i32 + VIS_Y_OFFSET;
            let tm_y = if flip { (255 - screen_y) & 0xFF } else { screen_y & 0xFF } as usize;
            let tile_row = (tm_y >> 3) * 32;
            let py_in_tile = tm_y & 7;
            let dst_row = vis_y * SCREEN_W;

            for sx in 0..SCREEN_W {
                let tm_x = if flip {
                    (255 - sx as i32 + scroll).rem_euclid(256)
                } else {
                    (sx as i32 + scroll).rem_euclid(256)
                } as usize;
                let idx = tile_row + (tm_x >> 3);
                let attr = self.bg_colorram[idx];
                let code = usize::from(self.bg_videoram[idx]) + (usize::from(attr & 0x70) << 4);
                let color_base = 128 + usize::from(attr & 0x07) * 16;
                let tile_flip_y = (attr & 0x80) != 0;

                let src_y = if tile_flip_y { 7 - py_in_tile } else { py_in_tile };
                let src_x = tm_x & 7;
                let tile = self.bgchars.tile(code);
                let pen = tile.get(src_y * 8 + src_x).copied().unwrap_or(0);
                let color = self.palette[color_base + usize::from(pen)];
                let off = (dst_row + sx) * 4;
                rgba[off..off + 4].copy_from_slice(&color);
            }
        }
    }

    fn draw_sprites(&mut self) {
        let rgba = self.fb.rgba_mut();
        let scroll = i32::from(self.scroll);
        let flip = self.flip_screen;

        let mut offs = self.spriteram.len() - 4;
        loop {
            let skip = offs > 0 && (self.spriteram[offs - 4] & 0x80) != 0;
            if !skip {
                let code = self.spriteram[offs];
                let attr = self.spriteram[offs + 1];
                let double_size = (code & 0x80) != 0;

                let mut sx = i32::from(self.spriteram[offs + 3]);
                let mut sy = if double_size {
                    225 - i32::from(self.spriteram[offs + 2])
                } else {
                    241 - i32::from(self.spriteram[offs + 2])
                };
                let mut flip_x = (attr & 0x40) != 0;
                let mut flip_y = (attr & 0x80) != 0;

                if flip {
                    if double_size {
                        sx = 224 - sx;
                        sy = 225 - sy;
                    } else {
                        sx = 240 - sx;
                        sy = 241 - sy;
                    }
                    flip_x = !flip_x;
                    flip_y = !flip_y;
                }

                let draw_x = sx + if flip { scroll } else { -scroll };
                let draw_y = sy - VIS_Y_OFFSET;
                let color_base = usize::from(attr & 0x0F) * 8;
                let gfx = if double_size { &self.sprites_32 } else { &self.sprites_16 };

                draw_tile(
                    rgba,
                    SCREEN_W,
                    SCREEN_H,
                    gfx,
                    usize::from(code),
                    &self.palette,
                    color_base,
                    draw_x,
                    draw_y,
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

    fn draw_fg_layer(&mut self) {
        let rgba = self.fb.rgba_mut();
        let scroll = i32::from(self.scroll);
        let flip = self.flip_screen;

        for vis_y in 0..SCREEN_H {
            let screen_y = vis_y as i32 + VIS_Y_OFFSET;
            let tm_y = if flip { (255 - screen_y) & 0xFF } else { screen_y & 0xFF } as usize;
            let tile_row = (tm_y >> 3) * 32;
            let py_in_tile = tm_y & 7;
            let dst_row = vis_y * SCREEN_W;

            for sx in 0..SCREEN_W {
                let tm_x = if flip {
                    (255 - sx as i32 + scroll).rem_euclid(256)
                } else {
                    (sx as i32 + scroll).rem_euclid(256)
                } as usize;
                let idx = tile_row + (tm_x >> 3);
                let attr = self.fg_colorram[idx];
                let code = usize::from(self.fg_videoram[idx]) + (usize::from(attr & 0x30) << 4);
                let color_base = usize::from(attr & 0x0F) * 8;
                let tile_flip_x = (attr & 0x40) != 0;
                let tile_flip_y = (attr & 0x80) != 0;

                let src_y = if tile_flip_y { 7 - py_in_tile } else { py_in_tile };
                let src_x = if tile_flip_x { 7 - (tm_x & 7) } else { tm_x & 7 };
                let tile = self.fgchars.tile(code);
                let pen = tile.get(src_y * 8 + src_x).copied().unwrap_or(0);
                if pen == 0 {
                    continue;
                }
                let color = self.palette[color_base + usize::from(pen)];
                let off = (dst_row + sx) * 4;
                rgba[off..off + 4].copy_from_slice(&color);
            }
        }
    }

    fn render_frame(&mut self) {
        self.draw_bg_layer();
        self.draw_sprites();
        self.draw_fg_layer();
    }
}

impl ArcadeDriver for PbActionBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Tehkan Pinball Action ({}): 2x Z80 (4 MHz / 3 MHz), Z80 CTC, 3x AY-3-8910, 256x224 @ 60 Hz",
            self.rom_set.shortname
        )
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.work_ram.fill(0);
        self.fg_videoram.fill(0);
        self.fg_colorram.fill(0);
        self.bg_videoram.fill(0);
        self.bg_colorram.fill(0);
        self.spriteram.fill(0);
        self.palette_ram.fill(0);
        self.palette = [[0, 0, 0, 0xFF]; 256];
        self.nmi_mask = false;
        self.nmi_pending = false;
        self.flip_screen = false;
        self.scroll = 0;
        self.pc_est = 0;

        self.sound_cpu = crate::z80::power_on();
        self.audio_ram.fill(0);
        self.sound_latch.clear();
        self.ctc.reset();
        self.ctc_cycle = 0;
        self.ay = [Ym2149::ay38910(), Ym2149::ay38910(), Ym2149::ay38910()];
        self.ay_addr = [0; 3];
        self.ay_clock_accum = 0;
        self.dc_blocker.reset();
        self.ay_buf.clear();
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in_p1, in_p2, in_system, dsw1, dsw2) = self.read_ports(input);

        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let main_frame_cycles =
            ((MAIN_CYCLES_PER_FRAME * speed) / 100).max(SLICES_PER_FRAME as u64);

        self.mixer.begin_frame(SAMPLES_PER_FRAME);
        self.ay_buf.clear();

        let mut prev_main = 0u64;
        let mut prev_sound = 0u64;

        for slice in 0..SLICES_PER_FRAME {
            // VBlank NMI near end of frame when enabled via $E600.
            if slice == SLICES_PER_FRAME - 2 && self.nmi_mask {
                self.nmi_pending = true;
            }

            let next_main = (main_frame_cycles * (slice as u64 + 1)) / SLICES_PER_FRAME as u64;
            let main_delta = next_main - prev_main;
            prev_main = next_main;

            let main_target = self.main_cpu.cycles().saturating_add(main_delta);
            {
                let mut bus = MainBus {
                    is_pbaction2: self.is_pbaction2,
                    has_tecfri_io: self.has_tecfri_io,
                    opcodes: &self.opcodes,
                    data_rom: &self.data_rom,
                    work_ram: &mut self.work_ram,
                    fg_videoram: &mut self.fg_videoram,
                    fg_colorram: &mut self.fg_colorram,
                    bg_videoram: &mut self.bg_videoram,
                    bg_colorram: &mut self.bg_colorram,
                    spriteram: &mut self.spriteram,
                    palette_ram: &mut self.palette_ram,
                    palette: &mut self.palette,
                    nmi_mask: &mut self.nmi_mask,
                    nmi_pending: &mut self.nmi_pending,
                    flip_screen: &mut self.flip_screen,
                    scroll: &mut self.scroll,
                    sound_latch: &mut self.sound_latch,
                    ctc: &mut self.ctc,
                    pc_est: &mut self.pc_est,
                    in_p1,
                    in_p2,
                    in_system,
                    dsw1,
                    dsw2,
                };
                self.main_cpu.run(&mut bus, main_target);
            }

            let next_sound =
                (SOUND_CYCLES_PER_FRAME * (slice as u64 + 1)) / SLICES_PER_FRAME as u64;
            let sound_delta = next_sound - prev_sound;
            prev_sound = next_sound;

            let sound_target = self.sound_cpu.cycles().saturating_add(sound_delta);
            {
                let mut bus = SoundBus {
                    alt_sound: self.alt_sound,
                    rom: &self.audio_rom,
                    ram: &mut self.audio_ram,
                    sound_latch: &mut self.sound_latch,
                    ctc: &mut self.ctc,
                    ctc_cycle: &mut self.ctc_cycle,
                    ay: &mut self.ay,
                    ay_addr: &mut self.ay_addr,
                };
                self.sound_cpu.run(&mut bus, sound_target);
                bus.catch_up_ctc(self.sound_cpu.cycles());
            }

            let slice_samples = ((SAMPLES_PER_FRAME * (slice + 1)) / SLICES_PER_FRAME)
                - ((SAMPLES_PER_FRAME * slice) / SLICES_PER_FRAME);
            for _ in 0..slice_samples {
                self.ay_clock_accum += AY_CLOCK_HZ;
                let clocks = (self.ay_clock_accum / u64::from(DEFAULT_SAMPLE_RATE)) as u32;
                self.ay_clock_accum %= u64::from(DEFAULT_SAMPLE_RATE);
                let mut sum = 0.0f32;
                for chip in &mut self.ay {
                    chip.clock_many(clocks);
                    sum += chip.output();
                }
                let raw = (sum * 7_000.0).clamp(-32_768.0, 32_767.0) as i16;
                let filtered = self.dc_blocker.process(raw);
                if render_audio {
                    self.ay_buf.push(filtered);
                }
            }
        }

        if render_audio && !self.ay_buf.is_empty() {
            self.mixer.mix_resampled_mono(&self.ay_buf, route(0.25, ssg(7_000.0)));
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

    fn fast_boot_frames(&self) -> usize {
        560
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PBAC", 1, |io, _| {
            self.main_cpu.state(io);
            self.work_ram.state(io);
            self.fg_videoram.state(io);
            self.fg_colorram.state(io);
            self.bg_videoram.state(io);
            self.bg_colorram.state(io);
            self.spriteram.state(io);
            self.palette_ram.state(io);
            self.nmi_mask.state(io);
            self.nmi_pending.state(io);
            self.flip_screen.state(io);
            self.scroll.state(io);
            self.pc_est.state(io);

            self.sound_cpu.state(io);
            self.audio_ram.state(io);
            self.sound_latch.state(io);
            self.ctc.state(io);
            self.ctc_cycle.state(io);
            for chip in &mut self.ay {
                chip.state(io);
            }
            self.ay_addr.state(io);
            self.ay_clock_accum.state(io);
            self.dc_blocker.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            self.rebuild_palette();
        }
    }
}
