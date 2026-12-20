//! Bally Midway MCR-68k (`xenophob`, `spyhunt2`, `blasted`, `intlaser`, `archrivl`,
//! `trisport`, `pigskin`) and Zwackery (`zwackery`) arcade board drivers.
//!
//! Hardware architecture follows audited BSD-3-Clause MAME `mame0289` sources
//! (`src/mame/bally/mcr68.cpp`, `src/mame/bally/zwackery.cpp`,
//! `src/devices/machine/6840ptm.cpp`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use super::mcr_common::{
    Adc0844, decode_mcr_bg_tiles, decode_mcr_sprites, mcr_rbg333_to_rgba, pal5bit, racing_gas,
    racing_steer, read_49way_stick, spinner_delta, trackball_delta,
};
use super::sound::{
    M68K_SOUND_CPU_HZ, M68kDacBoard, Pia6821, S11BG_CPU_HZ, S11BgSoundBoard, TCS_CPU_HZ,
    TurboChipSqueak,
};
use crate::drive::{Drive, Shifter};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Bally Midway MCR-68k and Zwackery systems.
pub const DRIVER_ID: &str = "bally_mcr68";

const MCR68_CPU_HZ: u64 = 7_723_800;
const ZWACKERY_CPU_HZ: u64 = 7_652_400;
const REFRESH_HZ: f64 = 30.0;
const SCANLINES: usize = 480;
const WIDTH: usize = 512;
const HEIGHT: usize = 480;

// ---------------------------------------------------------------------------
// Motorola MC6840 Programmable Timer Module (PTM)
// ---------------------------------------------------------------------------

/// Motorola MC6840 3-channel Programmable Timer Module clocked by the M68000 E-clock (`clk / 10`).
#[derive(Clone, Debug)]
pub struct Ptm6840 {
    cr: [u8; 3],
    latch: [u16; 3],
    counter: [u16; 3],
    msb_buf: u8,
    lsb_buf: u8,
    status: u8,
    status_read_mask: u8,
    output: [bool; 3],
    single_fired: [bool; 3],
    t3_prescale: u8,
    e_rem: u8,
    ext_clk: [bool; 3],
}

impl Default for Ptm6840 {
    fn default() -> Self {
        Self::new()
    }
}

impl Ptm6840 {
    /// Creates a freshly reset MC6840 PTM (`CR1` bit 0 = 1 holds timers in reset).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            cr: [1, 0, 0],
            latch: [0xFFFF; 3],
            counter: [0xFFFF; 3],
            msb_buf: 0,
            lsb_buf: 0,
            status: 0,
            status_read_mask: 0,
            output: [false; 3],
            single_fired: [false; 3],
            t3_prescale: 0,
            e_rem: 0,
            ext_clk: [false; 3],
        }
    }

    /// Resets the PTM to power-on state.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Returns `true` when the PTM `/IRQ` line is asserted.
    #[inline]
    #[must_use]
    pub const fn irq(&self) -> bool {
        (self.status & 0x80) != 0
    }

    fn update_irq(&mut self) {
        let active = ((self.status & 0x01) != 0 && (self.cr[0] & 0x40) != 0)
            || ((self.status & 0x02) != 0 && (self.cr[1] & 0x40) != 0)
            || ((self.status & 0x04) != 0 && (self.cr[2] & 0x40) != 0);
        if active {
            self.status |= 0x80;
        } else {
            self.status &= !0x80;
        }
    }

    fn reload(&mut self, idx: usize) {
        self.counter[idx] = self.latch[idx];
        self.single_fired[idx] = false;
        if idx == 2 {
            self.t3_prescale = 0;
        }
    }

    /// Reads MC6840 register `offset & 7`.
    pub fn read(&mut self, offset: u8) -> u8 {
        match offset & 7 {
            0 => 0,
            1 => {
                self.status_read_mask |= self.status & 0x07;
                self.status
            }
            2 | 4 | 6 => {
                let idx = usize::from((offset & 7) - 2) / 2;
                if (self.status_read_mask & (1 << idx)) != 0 {
                    self.status &= !(1 << idx);
                    self.status_read_mask &= !(1 << idx);
                    self.update_irq();
                }
                let val = self.counter[idx];
                self.lsb_buf = val as u8;
                (val >> 8) as u8
            }
            3 | 5 | 7 => self.lsb_buf,
            _ => 0,
        }
    }

    /// Writes MC6840 register `offset & 7`.
    pub fn write(&mut self, offset: u8, data: u8) {
        match offset & 7 {
            0 | 1 => {
                let idx = if (offset & 7) == 1 {
                    1
                } else if (self.cr[1] & 0x01) != 0 {
                    0
                } else {
                    2
                };
                let prev = self.cr[idx];
                self.cr[idx] = data;
                if idx == 0 && ((prev ^ data) & 0x01) != 0 {
                    if (data & 0x01) != 0 {
                        self.status = 0;
                        self.status_read_mask = 0;
                        for i in 0..3 {
                            self.reload(i);
                            self.output[i] = false;
                        }
                    } else {
                        for i in 0..3 {
                            self.reload(i);
                        }
                        self.status = 0;
                        self.status_read_mask = 0;
                    }
                }
                self.update_irq();
            }
            2 | 4 | 6 => {
                self.msb_buf = data;
            }
            3 | 5 | 7 => {
                let idx = usize::from((offset & 7) - 3) / 2;
                self.latch[idx] = (u16::from(self.msb_buf) << 8) | u16::from(data);
                self.status &= !(1 << idx);
                self.status_read_mask &= !(1 << idx);
                self.update_irq();
                if (self.cr[idx] & 0x10) == 0 || (self.cr[0] & 0x01) != 0 {
                    self.reload(idx);
                }
            }
            _ => {}
        }
    }

    /// Drives external clock pin `idx` (`0 = C1, 1 = C2, 2 = C3`). Clocks on falling edge (`1 -> 0`)
    /// when the channel selects external clock (`cr[idx] & 0x02 == 0`).
    pub fn set_ext_clock(&mut self, idx: usize, high: bool) {
        let prev = self.ext_clk[idx];
        self.ext_clk[idx] = high;
        if prev && !high && (self.cr[0] & 0x01) == 0 && (self.cr[idx] & 0x02) == 0 {
            if idx == 2 && (self.cr[2] & 0x01) != 0 {
                self.t3_prescale = self.t3_prescale.wrapping_add(1);
                if self.t3_prescale >= 8 {
                    self.t3_prescale = 0;
                    self.tick_timer(idx);
                }
            } else {
                self.tick_timer(idx);
            }
        }
    }

    /// Pulses external clock pin `idx` (`0 -> 1 -> 0` or `1 -> 0` falling edge).
    pub fn pulse_ext_clock(&mut self, idx: usize) {
        self.set_ext_clock(idx, true);
        self.set_ext_clock(idx, false);
    }

    /// Advances internal E-clock timers by `m68k_cycles` (`E = m68k_cycles / 10`).
    pub fn step_m68k_cycles(&mut self, m68k_cycles: u32) {
        let total = u32::from(self.e_rem) + m68k_cycles;
        let e_ticks = total / 10;
        self.e_rem = (total % 10) as u8;
        if e_ticks == 0 || (self.cr[0] & 0x01) != 0 {
            return;
        }
        for idx in 0..3 {
            if (self.cr[idx] & 0x02) == 0 {
                continue;
            }
            let ticks = if idx == 2 && (self.cr[2] & 0x01) != 0 {
                let t = u32::from(self.t3_prescale) + e_ticks;
                self.t3_prescale = (t & 7) as u8;
                t >> 3
            } else {
                e_ticks
            };
            if ticks == 0 {
                continue;
            }
            // Fast-path bulk decrement for 16-bit word mode.
            if (self.cr[idx] & 0x04) == 0 {
                let mut rem = ticks;
                while rem > 0 {
                    let cur = u32::from(self.counter[idx]);
                    if rem <= cur {
                        self.counter[idx] = (cur - rem) as u16;
                        break;
                    }
                    rem -= cur + 1;
                    self.counter[idx] = 0xFFFF;
                    self.timeout(idx);
                }
            } else {
                for _ in 0..ticks {
                    self.tick_timer(idx);
                }
            }
        }
    }

    fn tick_timer(&mut self, idx: usize) {
        if (self.cr[idx] & 0x04) != 0 {
            // Dual 8-bit mode.
            let mut msb = self.counter[idx] >> 8;
            let mut lsb = self.counter[idx] & 0xFF;
            if lsb == 0 {
                lsb = self.latch[idx] & 0xFF;
                if msb == 0 {
                    self.timeout(idx);
                    return;
                }
                msb -= 1;
            } else {
                lsb -= 1;
            }
            self.counter[idx] = (msb << 8) | lsb;
        } else {
            let (next, borrow) = self.counter[idx].overflowing_sub(1);
            self.counter[idx] = next;
            if borrow {
                self.timeout(idx);
            }
        }
    }

    fn timeout(&mut self, idx: usize) {
        let mode = (self.cr[idx] >> 3) & 7;
        let one_shot = mode == 4 || mode == 6;
        if !one_shot || !self.single_fired[idx] {
            self.status |= 1 << idx;
            self.status_read_mask &= !(1 << idx);
            self.update_irq();
            self.output[idx] = !self.output[idx];
            if one_shot {
                self.single_fired[idx] = true;
            }
        }
        self.counter[idx] = self.latch[idx];
    }
}

impl Stateful for Ptm6840 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PTM4", 1, |io, _| {
            self.cr.state(io);
            self.latch.state(io);
            self.counter.state(io);
            self.msb_buf.state(io);
            self.lsb_buf.state(io);
            self.status.state(io);
            self.status_read_mask.state(io);
            self.output.state(io);
            self.single_fired.state(io);
            self.t3_prescale.state(io);
            self.e_rem.state(io);
            self.ext_clk.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// MCR-68k & Zwackery Driver
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mcr68Game {
    Xenophobe,
    SpyHunt2,
    Blasted,
    ArchRivals,
    ArchRivalsBootleg,
    TriSports,
    Pigskin,
    Zwackery,
}

impl Mcr68Game {
    fn from_shortname(name: &str) -> Self {
        match name {
            "xenophob" => Self::Xenophobe,
            "spyhunt2" | "spyhunt2a" => Self::SpyHunt2,
            "blasted" | "intlaser" => Self::Blasted,
            "archrivl" | "archrivla" => Self::ArchRivals,
            "archrivlb" | "basketbal" => Self::ArchRivalsBootleg,
            "trisport" => Self::TriSports,
            "pigskin" | "pigskina" | "pigskinb" => Self::Pigskin,
            "zwackery" => Self::Zwackery,
            _ => Self::Xenophobe,
        }
    }
}

#[derive(Clone)]
enum Mcr68Sound {
    SoundsGood(Box<M68kDacBoard>),
    SpyHunt2(Box<M68kDacBoard>, Box<TurboChipSqueak>),
    S11Bg(Box<S11BgSoundBoard>),
    Csd(Box<M68kDacBoard>),
}

impl Mcr68Sound {
    fn reset(&mut self) {
        match self {
            Self::SoundsGood(b) | Self::Csd(b) => b.reset(),
            Self::SpyHunt2(sg, tcs) => {
                sg.reset();
                tcs.reset();
            }
            Self::S11Bg(bg) => bg.reset(),
        }
    }

    fn begin_frame(&mut self) {
        match self {
            Self::SoundsGood(b) | Self::Csd(b) => b.begin_frame(),
            Self::SpyHunt2(sg, tcs) => {
                sg.begin_frame();
                tcs.begin_frame();
            }
            Self::S11Bg(bg) => bg.begin_frame(),
        }
    }

    fn mix_into(&self, mixer: &mut AudioMixer) {
        match self {
            Self::SoundsGood(b) | Self::Csd(b) => b.mix_into(mixer, 256),
            Self::SpyHunt2(sg, tcs) => {
                sg.mix_into(mixer, 176);
                tcs.mix_into(mixer, 176);
            }
            Self::S11Bg(bg) => bg.mix_into(mixer, 256),
        }
    }
}

impl Stateful for Mcr68Sound {
    fn state(&mut self, io: &mut StateIo) {
        match self {
            Self::SoundsGood(b) | Self::Csd(b) => b.state(io),
            Self::SpyHunt2(sg, tcs) => {
                sg.state(io);
                tcs.state(io);
            }
            Self::S11Bg(bg) => bg.state(io),
        }
    }
}

/// Decodes Zwackery 16x16 background/foreground colorized tiles (`zwackery_layout` + `bg_color`).
fn decode_zwackery_tiles(gfx1_inv: &[u8], bg_color: &[u8]) -> (Vec<u8>, Vec<u8>, usize) {
    let half = gfx1_inv.len() / 2;
    let count = half / 16;
    let mut bg = vec![0u8; count * 256];
    let mut fg = vec![0u8; count * 256];

    // Row byte offsets in zwackery_layout:
    // y=0: h0+0 low nibble (bit 4..7? MAME bit 4 is bit 3 of byte 0; let's follow exact bit offsets!)
    // zwackery_layout:
    // xoffset: { 3, 2, 1, 0, 11, 10, 9, 8, 19, 18, 17, 16, 27, 26, 25, 24 }
    // yoffset: { 4, H+4, 0, H+0, 36, H+36, 32, H+32, 68, H+68, 64, H+64, 100, H+100, 96, H+96 }
    // charincrement: 128 bits = 16 bytes
    const XOFFS: [usize; 16] = [3, 2, 1, 0, 11, 10, 9, 8, 19, 18, 17, 16, 27, 26, 25, 24];
    const YOFFS_BASE: [usize; 16] = [4, 4, 0, 0, 36, 36, 32, 32, 68, 68, 64, 64, 100, 100, 96, 96];

    for code in 0..count {
        let tile_bit_base = code * 128;
        let col_base = code * 32;
        let dst_base = code * 256;
        for y in 0..16usize {
            let plane_half = if (y & 1) != 0 { half } else { 0 };
            for x in 0..16usize {
                let bit_idx = tile_bit_base + YOFFS_BASE[y] + XOFFS[x];
                let byte_idx = plane_half + (bit_idx >> 3);
                let bit_in_byte = 7 - (bit_idx & 7);
                let pix = (gfx1_inv.get(byte_idx).copied().unwrap_or(0) >> bit_in_byte) & 1;

                let coloffs = (y & 0x0C) | ((x >> 2) & 0x03);
                let pen0 = bg_color.get(col_base + coloffs * 2).copied().unwrap_or(0);
                let pen1 = bg_color.get(col_base + coloffs * 2 + 1).copied().unwrap_or(0);
                let b_pen = if pix != 0 { pen1 } else { pen0 };
                let f_pen = if (b_pen & 0x80) != 0 { b_pen } else { 0 };
                bg[dst_base + y * 16 + x] = b_pen;
                fg[dst_base + y * 16 + x] = f_pen;
            }
        }
    }
    (bg, fg, count)
}

/// Bally Midway MCR-68k and Zwackery board driver.
pub struct Mcr68Driver {
    desc: &'static RomSetDesc,
    game: Mcr68Game,
    main_cpu: M68kCpu,
    main_rom: Vec<u8>,
    work_ram: [u8; 0x4000],
    extra_ram: [u8; 0x1000],
    videoram: [u16; 0x800],
    spriteram_16: [u16; 0x800],
    spriteram_8: [u8; 0x800],
    palette_raw: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,
    bg_tiles: Vec<u8>,
    bg_tile_count: usize,
    fg_tiles: Vec<u8>,
    sprites: Vec<u8>,
    sprite_count: usize,
    ptm: Ptm6840,
    pia0: Pia6821,
    pia1: Pia6821,
    pia2: Pia6821,
    adc: Adc0844,
    sound: Mcr68Sound,
    control_word: u16,
    protection_data: [u8; 5],
    irq1_493: bool,
    /// The cycles where the 493 interrupt (level 1) is raised and dropped this frame.
    irq493_window: (u64, u64),
    sprite_clip: i32,
    sprite_xoffset: i32,
    timing_493_eclocks: u32,
    tb_x: f32,
    tb_y: f32,
    dial_pos: f32,
    spyhunt2_gear: [u8; 2],
    spyhunt2_prev_shift: [bool; 2],
    steer: [f32; 2],
    gas: [f32; 2],
    config: DriverConfig,
    mixer: AudioMixer,
    frame_rgba: Vec<u8>,
    pri_buf: Vec<u8>,
}

/// Creates a Bally Midway MCR-68k or Zwackery driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if the main CPU ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = rom_set
        .region("maincpu")
        .ok_or_else(|| format!("MCR68 set '{}' missing 'maincpu' region", rom_set.desc.shortname))?
        .to_vec();
    let game = Mcr68Game::from_shortname(rom_set.desc.shortname);

    // MCR68 and Zwackery gfx1 regions use ROMREGION_INVERT.
    let gfx1_inv: Vec<u8> = rom_set.region("gfx1").unwrap_or(&[]).iter().map(|&b| !b).collect();

    let (bg_tiles, fg_tiles, bg_tile_count, sprites, sprite_count, pal_len) =
        if game == Mcr68Game::Zwackery {
            let bg_color = rom_set.region("bg_color").unwrap_or(&[]);
            let (bg, fg, cnt) = decode_zwackery_tiles(&gfx1_inv, bg_color);
            let (spr, scnt) = decode_mcr_sprites(rom_set.region("sprites").unwrap_or(&[]));
            (bg, fg, cnt, spr, scnt, 4096usize)
        } else {
            let (bg, cnt) = decode_mcr_bg_tiles(&gfx1_inv);
            let (spr, scnt) = decode_mcr_sprites(rom_set.region("gfx2").unwrap_or(&[]));
            (bg, Vec::new(), cnt, spr, scnt, 64usize)
        };

    let sound = match game {
        Mcr68Game::Xenophobe | Mcr68Game::Blasted => {
            let sg_rom = rom_set.region("sg:cpu").unwrap_or(&[]).to_vec();
            Mcr68Sound::SoundsGood(Box::new(M68kDacBoard::new_sounds_good(sg_rom)))
        }
        Mcr68Game::SpyHunt2 => {
            let sg_rom = rom_set.region("sg:cpu").unwrap_or(&[]).to_vec();
            let tcs_rom = rom_set.region("tcs:cpu").unwrap_or(&[]).to_vec();
            Mcr68Sound::SpyHunt2(
                Box::new(M68kDacBoard::new_sounds_good(sg_rom)),
                Box::new(TurboChipSqueak::new(tcs_rom)),
            )
        }
        Mcr68Game::ArchRivals
        | Mcr68Game::ArchRivalsBootleg
        | Mcr68Game::TriSports
        | Mcr68Game::Pigskin => {
            let bg_rom = rom_set.region("bg:cpu").unwrap_or(&[]).to_vec();
            Mcr68Sound::S11Bg(Box::new(S11BgSoundBoard::new(bg_rom)))
        }
        Mcr68Game::Zwackery => {
            let csd_rom = rom_set.region("csd:cpu").unwrap_or(&[]).to_vec();
            Mcr68Sound::Csd(Box::new(M68kDacBoard::new_csd(csd_rom, false)))
        }
    };

    let (sprite_clip, sprite_xoffset, timing_493_eclocks) = match game {
        Mcr68Game::Xenophobe => (0, -4, 272),
        Mcr68Game::SpyHunt2 => (0, -6, 272),
        Mcr68Game::Blasted => (0, 0, 272),
        Mcr68Game::ArchRivals | Mcr68Game::ArchRivalsBootleg => (16, 0, 272),
        Mcr68Game::Pigskin => (16, 0, 115),
        Mcr68Game::TriSports => (0, 0, 115),
        Mcr68Game::Zwackery => (0, 0, 0),
    };

    let mut drv = Mcr68Driver {
        desc: rom_set.desc,
        game,
        main_cpu: M68kCpu::new(),
        main_rom,
        work_ram: [0; 0x4000],
        extra_ram: [0; 0x1000],
        videoram: [0; 0x800],
        spriteram_16: [0; 0x800],
        spriteram_8: [0; 0x800],
        palette_raw: vec![0; pal_len],
        palette_rgba: vec![[0, 0, 0, 0xFF]; pal_len],
        bg_tiles,
        bg_tile_count,
        fg_tiles,
        sprites,
        sprite_count,
        ptm: Ptm6840::new(),
        pia0: Pia6821::new(),
        pia1: Pia6821::new(),
        pia2: Pia6821::new(),
        adc: Adc0844::default(),
        sound,
        control_word: 0,
        protection_data: [0; 5],
        irq1_493: false,
        irq493_window: (u64::MAX, u64::MAX),
        sprite_clip,
        sprite_xoffset,
        timing_493_eclocks,
        tb_x: 0.0,
        tb_y: 0.0,
        dial_pos: 0.0,
        spyhunt2_gear: [0; 2],
        spyhunt2_prev_shift: [false; 2],
        steer: [0.0; 2],
        gas: [0.0; 2],
        config: *config,
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        frame_rgba: vec![0; WIDTH * HEIGHT * 4],
        pri_buf: vec![0; WIDTH * HEIGHT],
    };
    drv.reset();
    Ok(Box::new(drv))
}

impl Mcr68Driver {
    fn set_palette_entry(&mut self, idx: usize, val: u16) {
        if idx >= self.palette_raw.len() {
            return;
        }
        self.palette_raw[idx] = val;
        if self.game == Mcr68Game::Zwackery {
            // xRBG_555_inverted: ~val with R=14..10, B=9..5, G=4..0
            let inv = !val;
            self.palette_rgba[idx] = [pal5bit(inv >> 10), pal5bit(inv), pal5bit(inv >> 5), 0xFF];
        } else {
            self.palette_rgba[idx] = mcr_rbg333_to_rgba(val);
        }
    }

    fn update_analog(&mut self, input: &FrameInput) {
        let sens = f32::from(self.config.analog_sensitivity_pct).clamp(25.0, 300.0) / 100.0;
        match self.game {
            Mcr68Game::TriSports => {
                let (dx, dy) = trackball_delta(input, 0, true);
                self.tb_x = (self.tb_x + dx * sens * 2.0).rem_euclid(256.0);
                self.tb_y = (self.tb_y + dy * sens * 2.0).rem_euclid(256.0);
            }
            Mcr68Game::Zwackery => {
                let d = spinner_delta(input, 0, false, sens * 1.4);
                self.dial_pos = (self.dial_pos - d).rem_euclid(256.0);
            }
            Mcr68Game::SpyHunt2 => {
                // The driving layout: no brake; R1 and L1 move through the three gears.
                for p in 0..2 {
                    let drive = Drive::read(input, p);
                    self.steer[p] = racing_steer(input, p);
                    self.gas[p] = racing_gas(input, p);
                    let held = drive.gear_up || drive.gear_down;
                    if held && !self.spyhunt2_prev_shift[p] {
                        let gear = &mut self.spyhunt2_gear[p];
                        *gear =
                            if drive.gear_up { (*gear + 1).min(2) } else { gear.saturating_sub(1) };
                    }
                    self.spyhunt2_prev_shift[p] = held;
                }
            }
            _ => {}
        }
    }

    fn build_mcr68_inputs(&self, input: &FrameInput) -> ([u16; 3], [u8; 4]) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let p3 = input.pads[2];
        let free = self.config.free_play;
        let service = input.service_active || p1.has(ArcadePad::TEST);

        let mut ports = [0xFFFFu16; 3];
        let mut adc_in = [0x80u8; 4];

        match self.game {
            Mcr68Game::Xenophobe => {
                if p1.has(ArcadePad::COIN) {
                    ports[0] &= !0x0001;
                }
                if p2.has(ArcadePad::COIN) {
                    ports[0] &= !0x0002;
                }
                if p3.has(ArcadePad::COIN) {
                    ports[0] &= !0x0004;
                }
                if p1.has(ArcadePad::SERVICE) {
                    ports[0] &= !0x0040;
                }
                if service {
                    ports[0] &= !0x0080;
                }
                // P1 joystick + buttons (also let START pulse BTN1 to join easily on gamepad)
                if p1.has(ArcadePad::UP) {
                    ports[0] &= !0x0100;
                }
                if p1.has(ArcadePad::DOWN) {
                    ports[0] &= !0x0200;
                }
                if p1.has(ArcadePad::LEFT) {
                    ports[0] &= !0x0400;
                }
                if p1.has(ArcadePad::RIGHT) {
                    ports[0] &= !0x0800;
                }
                if p1.has(ArcadePad::BTN1) || p1.has(ArcadePad::START) {
                    ports[0] &= !0x1000;
                }
                if p1.has(ArcadePad::BTN3) {
                    ports[0] &= !0x2000;
                }
                if p1.has(ArcadePad::BTN2) {
                    ports[0] &= !0x4000;
                }

                if p2.has(ArcadePad::UP) {
                    ports[1] &= !0x0001;
                }
                if p2.has(ArcadePad::DOWN) {
                    ports[1] &= !0x0002;
                }
                if p2.has(ArcadePad::LEFT) {
                    ports[1] &= !0x0004;
                }
                if p2.has(ArcadePad::RIGHT) {
                    ports[1] &= !0x0008;
                }
                if p2.has(ArcadePad::BTN1) || p2.has(ArcadePad::START) {
                    ports[1] &= !0x0010;
                }
                if p2.has(ArcadePad::BTN3) {
                    ports[1] &= !0x0020;
                }
                if p2.has(ArcadePad::BTN2) {
                    ports[1] &= !0x0040;
                }

                if p3.has(ArcadePad::UP) {
                    ports[1] &= !0x0100;
                }
                if p3.has(ArcadePad::DOWN) {
                    ports[1] &= !0x0200;
                }
                if p3.has(ArcadePad::LEFT) {
                    ports[1] &= !0x0400;
                }
                if p3.has(ArcadePad::RIGHT) {
                    ports[1] &= !0x0800;
                }
                if p3.has(ArcadePad::BTN1) || p3.has(ArcadePad::START) {
                    ports[1] &= !0x1000;
                }
                if p3.has(ArcadePad::BTN3) {
                    ports[1] &= !0x2000;
                }
                if p3.has(ArcadePad::BTN2) {
                    ports[1] &= !0x4000;
                }

                // DSW: demo sounds ON (0x20), medium difficulty (0x00), free play bit 2 active low
                ports[2] = if free { 0xFF3B } else { 0xFF3F };
            }
            Mcr68Game::SpyHunt2 => {
                ports[0] = 0x00DF;
                if p1.has(ArcadePad::COIN) {
                    ports[0] &= !0x0001;
                }
                if p2.has(ArcadePad::COIN) {
                    ports[0] &= !0x0002;
                }
                if p1.has(ArcadePad::START) {
                    ports[0] &= !0x0004;
                }
                if p2.has(ArcadePad::START) {
                    ports[0] &= !0x0008;
                }
                if p1.has(ArcadePad::SERVICE) {
                    ports[0] &= !0x0040;
                }
                if service {
                    ports[0] &= !0x0080;
                }

                ports[1] = 0xFF7F;
                ports[1] &= !(1u16 << self.spyhunt2_gear[1].min(2));
                ports[1] &= !(1u16 << (4 + self.spyhunt2_gear[0].min(2)));
                // X right trigger, Y left trigger, B left button, L2 right button (`mcr68.cpp`
                // names); P2 in the low byte, P1 in the high one.
                for (p, shift) in [(1usize, 8u32), (0, 12)] {
                    let [right_trigger, left_trigger, left_button, right_button] =
                        Drive::read(input, p).extra;
                    for (held, bit) in
                        [(left_trigger, 0), (left_button, 1), (right_trigger, 2), (right_button, 3)]
                    {
                        if held {
                            ports[1] &= !(1u16 << (shift + bit));
                        }
                    }
                }

                ports[2] = if free { 0xFFEB } else { 0xFFEF };
                adc_in = [
                    0xFFu8.saturating_sub((self.gas[1] * 207.0) as u8).max(0x30),
                    0xFFu8.saturating_sub((self.gas[0] * 207.0) as u8).max(0x30),
                    (128.0 - self.steer[1] * 112.0).clamp(16.0, 240.0) as u8,
                    (128.0 - self.steer[0] * 112.0).clamp(16.0, 240.0) as u8,
                ];
            }
            Mcr68Game::Blasted => {
                if p1.has(ArcadePad::COIN) {
                    ports[0] &= !0x0001;
                }
                if p2.has(ArcadePad::COIN) {
                    ports[0] &= !0x0002;
                }
                if p1.has(ArcadePad::SERVICE) {
                    ports[0] &= !0x0040;
                }
                if service {
                    ports[0] &= !0x0080;
                }
                if p1.has(ArcadePad::BTN1) || p1.has(ArcadePad::START) {
                    ports[0] &= !0x0100;
                }
                if p2.has(ArcadePad::BTN1) || p2.has(ArcadePad::START) {
                    ports[0] &= !0x0200;
                }

                if p1.has(ArcadePad::UP) {
                    ports[1] &= !0x0001;
                }
                if p1.has(ArcadePad::RIGHT) {
                    ports[1] &= !0x0002;
                }
                if p1.has(ArcadePad::DOWN) {
                    ports[1] &= !0x0004;
                }
                if p1.has(ArcadePad::LEFT) {
                    ports[1] &= !0x0008;
                }
                if p2.has(ArcadePad::UP) {
                    ports[1] &= !0x0010;
                }
                if p2.has(ArcadePad::RIGHT) {
                    ports[1] &= !0x0020;
                }
                if p2.has(ArcadePad::DOWN) {
                    ports[1] &= !0x0040;
                }
                if p2.has(ArcadePad::LEFT) {
                    ports[1] &= !0x0080;
                }

                ports[2] = 0xFFF3;
            }
            Mcr68Game::ArchRivals => {
                if p1.has(ArcadePad::COIN) {
                    ports[0] &= !0x0001;
                }
                if p2.has(ArcadePad::COIN) {
                    ports[0] &= !0x0002;
                }
                if p1.has(ArcadePad::SERVICE) {
                    ports[0] &= !0x0040;
                }
                if service {
                    ports[0] &= !0x0080;
                }
                if p1.has(ArcadePad::START) {
                    ports[0] &= !0x0100;
                }
                if p2.has(ArcadePad::START) {
                    ports[0] &= !0x0200;
                }
                if p1.has(ArcadePad::BTN1) {
                    ports[0] &= !0x1000;
                }
                if p1.has(ArcadePad::BTN2) {
                    ports[0] &= !0x2000;
                }
                if p2.has(ArcadePad::BTN1) {
                    ports[0] &= !0x4000;
                }
                if p2.has(ArcadePad::BTN2) {
                    ports[0] &= !0x8000;
                }

                let (x1, y1) = read_49way_stick(input, 0);
                let (x2, y2) = read_49way_stick(input, 1);
                ports[1] = (u16::from(y2) << 12)
                    | (u16::from(x2) << 8)
                    | (u16::from(y1) << 4)
                    | u16::from(x1);
                ports[2] = if free { 0xFF7F } else { 0xFFFF };
            }
            Mcr68Game::ArchRivalsBootleg => {
                if p1.has(ArcadePad::COIN) {
                    ports[0] &= !0x0001;
                }
                if p2.has(ArcadePad::COIN) {
                    ports[0] &= !0x0002;
                }
                if p1.has(ArcadePad::SERVICE) {
                    ports[0] &= !0x0040;
                }
                if service {
                    ports[0] &= !0x0080;
                }
                if p1.has(ArcadePad::START) {
                    ports[0] &= !0x0100;
                }
                if p2.has(ArcadePad::START) {
                    ports[0] &= !0x0200;
                }
                if p1.has(ArcadePad::BTN1) {
                    ports[0] &= !0x1000;
                }
                if p1.has(ArcadePad::BTN2) {
                    ports[0] &= !0x2000;
                }
                if p2.has(ArcadePad::BTN1) {
                    ports[0] &= !0x4000;
                }
                if p2.has(ArcadePad::BTN2) {
                    ports[0] &= !0x8000;
                }

                if p2.has(ArcadePad::RIGHT) {
                    ports[1] &= !0x0100;
                }
                if p2.has(ArcadePad::LEFT) {
                    ports[1] &= !0x0200;
                }
                if p2.has(ArcadePad::DOWN) {
                    ports[1] &= !0x0400;
                }
                if p2.has(ArcadePad::UP) {
                    ports[1] &= !0x0800;
                }
                if p1.has(ArcadePad::RIGHT) {
                    ports[1] &= !0x1000;
                }
                if p1.has(ArcadePad::LEFT) {
                    ports[1] &= !0x2000;
                }
                if p1.has(ArcadePad::DOWN) {
                    ports[1] &= !0x4000;
                }
                if p1.has(ArcadePad::UP) {
                    ports[1] &= !0x8000;
                }
                // archrivlb_port_1_r returns (0xf000 ^ ioport("IN1"))
                ports[1] ^= 0xF000;
                ports[2] = if free { 0xFF7F } else { 0xFFFF };
            }
            Mcr68Game::Pigskin => {
                if p1.has(ArcadePad::COIN) {
                    ports[0] &= !0x0001;
                }
                if p2.has(ArcadePad::COIN) {
                    ports[0] &= !0x0002;
                }
                if p1.has(ArcadePad::START) {
                    ports[0] &= !0x0004;
                }
                if p2.has(ArcadePad::START) {
                    ports[0] &= !0x0008;
                }
                if service {
                    ports[0] &= !0x0020;
                }
                if p1.has(ArcadePad::SERVICE) {
                    ports[0] &= !0x0040;
                }
                if p1.has(ArcadePad::UP) {
                    ports[0] &= !0x0100;
                }
                if p1.has(ArcadePad::DOWN) {
                    ports[0] &= !0x0200;
                }
                if p1.has(ArcadePad::LEFT) {
                    ports[0] &= !0x0400;
                }
                if p1.has(ArcadePad::RIGHT) {
                    ports[0] &= !0x0800;
                }
                if p1.has(ArcadePad::BTN1) {
                    ports[0] &= !0x1000;
                }
                if p1.has(ArcadePad::BTN2) {
                    ports[0] &= !0x2000;
                }
                if p1.has(ArcadePad::BTN3) {
                    ports[0] &= !0x4000;
                }

                // Pigskin: X is reversed on 49-way inputs.
                let (x1_raw, y1) = read_49way_stick(input, 0);
                let (x2_raw, y2) = read_49way_stick(input, 1);
                let rev49 = |c: u8| -> u8 {
                    match c {
                        0x7 => 0xF,
                        0x3 => 0xE,
                        0x1 => 0xC,
                        0xC => 0x1,
                        0xE => 0x3,
                        0xF => 0x7,
                        _ => 0x0,
                    }
                };
                let mut in1 = 0x00FFu16;
                if p2.has(ArcadePad::BTN1) {
                    in1 &= !0x0010;
                }
                if p2.has(ArcadePad::BTN2) {
                    in1 &= !0x0020;
                }
                if p2.has(ArcadePad::BTN3) {
                    in1 &= !0x0040;
                }
                ports[1] = in1 | (u16::from(rev49(x1_raw)) << 12) | (u16::from(y1) << 8);

                let dsw_lo: u16 = if free { 0x00F3 } else { 0x00FF };
                ports[2] = dsw_lo | (u16::from(rev49(x2_raw)) << 12) | (u16::from(y2) << 8);
            }
            Mcr68Game::TriSports => {
                if p1.has(ArcadePad::COIN) {
                    ports[0] &= !0x0001;
                }
                if p2.has(ArcadePad::COIN) {
                    ports[0] &= !0x0002;
                }
                if service {
                    ports[0] &= !0x0020;
                }
                if p1.has(ArcadePad::SERVICE) {
                    ports[0] &= !0x0040;
                }
                if p1.has(ArcadePad::BTN1) || p1.has(ArcadePad::START) {
                    ports[0] &= !0x1000;
                }
                if p1.has(ArcadePad::BTN2) {
                    ports[0] &= !0x2000;
                }

                let xa = (self.tb_x as u8) & 0x3C;
                let ya = ((256.0 - self.tb_y) as u8) & 0x3C;
                ports[1] = 0x00FF | (u16::from(xa) << 6) | (u16::from(ya) << 10);
                ports[2] = if free { 0xFFF9 } else { 0xFFFF };
            }
            Mcr68Game::Zwackery => {}
        }

        (ports, adc_in)
    }

    fn update_zwackery_pias(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::START) {
            in0 &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            in0 &= !0x02;
        }
        if p1.has(ArcadePad::COIN) {
            in0 &= !0x04;
        }
        if p2.has(ArcadePad::COIN) {
            in0 &= !0x08;
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            in0 &= !0x10;
        }
        if p1.has(ArcadePad::SERVICE) {
            in0 &= !0x20;
        }
        if p1.has(ArcadePad::BTN1) {
            in0 &= !0x80;
        }
        self.pia0.set_port_b_in(in0);

        let mut in1 = 0x0Fu8;
        if p1.has(ArcadePad::LEFT) {
            in1 &= !0x01;
        }
        if p1.has(ArcadePad::RIGHT) {
            in1 &= !0x02;
        }
        if p1.has(ArcadePad::DOWN) {
            in1 &= !0x04;
        }
        if p1.has(ArcadePad::UP) {
            in1 &= !0x08;
        }
        self.pia1.set_port_a_in(in1);

        let mut in2 = 0xC1u8;
        if p1.has(ArcadePad::BTN3) {
            in2 &= !0x01;
        }
        if p1.has(ArcadePad::BTN2) {
            in2 &= !0x40;
        }
        if p1.has(ArcadePad::BTN4) {
            in2 &= !0x80;
        }
        let wheel = self.dial_pos as u8;
        self.pia1.set_port_b_in(in2 | ((wheel >> 2) & 0x3E));

        self.pia2.set_port_a_in(0xFF);
        let dsw = if self.config.free_play { 0x07 } else { 0x00 };
        self.pia2.set_port_b_in(dsw);
    }

    fn render_frame(&mut self) {
        if self.game == Mcr68Game::Zwackery {
            self.render_zwackery_frame();
        } else {
            self.render_mcr68_frame();
        }
    }

    fn render_mcr68_frame(&mut self) {
        let has_pri_cat = self.bg_tile_count < 0x1000;

        // 1. Opaque background tilemap (32x30 visible out of 32x32).
        self.draw_mcr68_tilemap(false, has_pri_cat);

        // 2. Low-priority sprites (priority bit == 0).
        self.draw_mcr68_sprites(0);

        // 3. Foreground category-1 tiles (non-zero pens) over low-priority sprites.
        if has_pri_cat {
            self.draw_mcr68_tilemap(true, true);
        }

        // 4. High-priority sprites (priority bit == 1).
        self.draw_mcr68_sprites(1);
    }

    fn draw_mcr68_tilemap(&mut self, fg_only: bool, has_pri_cat: bool) {
        if self.bg_tile_count == 0 {
            return;
        }
        for row in 0..30usize {
            for col in 0..32usize {
                let tile_idx = row * 32 + col;
                let data = (self.videoram[tile_idx * 2] & 0xFF)
                    | ((self.videoram[tile_idx * 2 + 1] & 0xFF) << 8);
                let cat = if has_pri_cat { (data >> 15) & 1 } else { 0 };
                if fg_only && cat == 0 {
                    continue;
                }
                let code = usize::from((data & 0x3FF) | ((data >> 4) & 0xC00)) % self.bg_tile_count;
                let color = usize::from((!data >> 12) & 3);
                let fx = (data & 0x0400) != 0;
                let fy = (data & 0x0800) != 0;
                let pal_base = color * 16;
                let tile_base = code * 64;

                for ty in 0..8usize {
                    let sy = if fy { 7 - ty } else { ty };
                    for tx in 0..8usize {
                        let sx = if fx { 7 - tx } else { tx };
                        let pen = usize::from(self.bg_tiles[tile_base + sy * 8 + sx]);
                        if fg_only && pen == 0 {
                            continue;
                        }
                        let rgba = self.palette_rgba[(pal_base + pen) & 0x3F];
                        let px = col * 16 + tx * 2;
                        let py = row * 16 + ty * 2;
                        for dy in 0..2usize {
                            let y = py + dy;
                            for dx in 0..2usize {
                                let p_idx = y * WIDTH + (px + dx);
                                self.frame_rgba[p_idx * 4..p_idx * 4 + 4].copy_from_slice(&rgba);
                            }
                        }
                    }
                }
            }
        }
    }

    fn draw_mcr68_sprites(&mut self, priority: u16) {
        if self.sprite_count == 0 {
            return;
        }
        self.pri_buf.fill(0);
        let min_x = self.sprite_clip;
        let max_x = WIDTH as i32 - 1 - self.sprite_clip;

        for offs in (0..0x400).step_by(4).rev() {
            let flags = self.spriteram_16[offs + 1] & 0xFF;
            let code = usize::from(self.spriteram_16[offs + 2] & 0xFF)
                + 256 * usize::from((flags >> 3) & 1)
                + 512 * usize::from((flags >> 6) & 3);
            if code == 0 {
                continue;
            }
            if ((flags >> 2) & 1) != priority {
                continue;
            }
            let code = code % self.sprite_count;
            let color = usize::from(!flags & 3);
            let hflip = if (flags & 0x10) != 0 { 31 } else { 0 };
            let vflip = if (flags & 0x20) != 0 { 31 } else { 0 };
            let mut sx = i32::from(self.spriteram_16[offs + 3] & 0xFF) * 2 + self.sprite_xoffset;
            let sy = (241 - i32::from(self.spriteram_16[offs] & 0xFF)) * 2;
            if sx > 0x1F0 {
                sx -= 0x200;
            }
            let spr_base = code * 1024;
            let pal_base = color * 16;

            for y in 0..32usize {
                let py = sy + y as i32;
                if py < 0 || py >= HEIGHT as i32 {
                    continue;
                }
                let py_u = py as usize;
                let row_off = spr_base + (y ^ vflip) * 32;
                for x in 0..32usize {
                    let px = sx + x as i32;
                    if px < min_x || px > max_x {
                        continue;
                    }
                    let p_idx = py_u * WIDTH + px as usize;
                    if self.pri_buf[p_idx] != 0 {
                        continue;
                    }
                    let pen = self.sprites[row_off + (x ^ hflip)];
                    if pen == 0 {
                        continue;
                    }
                    self.pri_buf[p_idx] = 1;
                    if pen != 8 {
                        let rgba = self.palette_rgba[(pal_base + usize::from(pen)) & 0x3F];
                        self.frame_rgba[p_idx * 4..p_idx * 4 + 4].copy_from_slice(&rgba);
                    }
                }
            }
        }
    }

    fn render_zwackery_frame(&mut self) {
        // 1. Background tiles.
        self.draw_zwackery_tilemap(false);
        // 2. Low-priority sprites (color != 7).
        self.draw_zwackery_sprites(false);
        // 3. Foreground high-priority tile pens.
        self.draw_zwackery_tilemap(true);
        // 4. High-priority sprites (color == 7).
        self.draw_zwackery_sprites(true);
    }

    fn draw_zwackery_tilemap(&mut self, fg_only: bool) {
        if self.bg_tile_count == 0 {
            return;
        }
        let tiles = if fg_only { &self.fg_tiles } else { &self.bg_tiles };
        for row in 0..30usize {
            for col in 0..32usize {
                let data = self.videoram[row * 32 + col];
                let color = usize::from((data >> 13) & 7);
                if fg_only && color == 0 {
                    continue;
                }
                let code = usize::from(data & 0x3FF) % self.bg_tile_count;
                let fx = (data & 0x0800) != 0;
                let fy = (data & 0x1000) != 0;
                let pal_base = color * 256;
                let tile_base = code * 256;
                for y in 0..16usize {
                    let sy = if fy { 15 - y } else { y };
                    let py = row * 16 + y;
                    for x in 0..16usize {
                        let sx = if fx { 15 - x } else { x };
                        let pen = usize::from(tiles[tile_base + sy * 16 + sx]);
                        if fg_only && pen == 0 {
                            continue;
                        }
                        let rgba = self.palette_rgba[(pal_base + pen) & 0xFFF];
                        let p_idx = py * WIDTH + (col * 16 + x);
                        self.frame_rgba[p_idx * 4..p_idx * 4 + 4].copy_from_slice(&rgba);
                    }
                }
            }
        }
    }

    fn draw_zwackery_sprites(&mut self, high_pri: bool) {
        if self.sprite_count == 0 {
            return;
        }
        self.pri_buf.fill(0);
        for offs in (0..0x800).step_by(4).rev() {
            let code = usize::from(self.spriteram_8[offs + 2]);
            if code == 0 {
                continue;
            }
            let flags = self.spriteram_8[offs + 1];
            let color = usize::from(((!flags >> 2) & 0x0F) | ((flags & 0x02) << 3));
            if high_pri != (color == 7) {
                continue;
            }
            let code = code % self.sprite_count;
            let hflip = if (flags & 0x40) == 0 { 31 } else { 0 };
            let vflip = if (flags & 0x80) != 0 { 31 } else { 0 };
            let mut sx = (231 - i32::from(self.spriteram_8[offs + 3])) * 2;
            let sy = (241 - i32::from(self.spriteram_8[offs])) * 2;
            if sx <= -32 {
                sx += 512;
            }
            let spr_base = code * 1024;
            let pal_base = 0x800 + color * 16;

            for y in 0..32usize {
                let py = sy + y as i32;
                if py < 0 || py >= HEIGHT as i32 {
                    continue;
                }
                let py_u = py as usize;
                let row_off = spr_base + (y ^ vflip) * 32;
                for x in 0..32usize {
                    let px = sx + x as i32;
                    if px < 0 || px >= WIDTH as i32 {
                        continue;
                    }
                    let p_idx = py_u * WIDTH + px as usize;
                    if self.pri_buf[p_idx] != 0 {
                        continue;
                    }
                    let pen = self.sprites[row_off + (x ^ hflip)];
                    if pen == 0 {
                        continue;
                    }
                    self.pri_buf[p_idx] = 1;
                    if pen != 8 {
                        let rgba = self.palette_rgba[(pal_base + usize::from(pen)) & 0xFFF];
                        self.frame_rgba[p_idx * 4..p_idx * 4 + 4].copy_from_slice(&rgba);
                    }
                }
            }
        }
    }
}

struct Mcr68MainBus<'a> {
    drv: &'a mut Mcr68Driver,
    ports: [u16; 3],
    adc_inputs: [u8; 4],
    render_audio: bool,
    cpu_hz: u64,
    last_ptm_cycle: u64,
    last_snd_cycle: u64,
    snd_rem1: u64,
    snd_rem2: u64,
}

impl Mcr68MainBus<'_> {
    fn sync_ptm(&mut self, at: u64) {
        if at > self.last_ptm_cycle {
            let delta = (at - self.last_ptm_cycle) as u32;
            self.last_ptm_cycle = at;
            self.drv.ptm.step_m68k_cycles(delta);
        }
    }

    fn sync_audio(&mut self, at: u64) {
        if at <= self.last_snd_cycle {
            return;
        }
        let delta = at - self.last_snd_cycle;
        self.last_snd_cycle = at;
        match &mut self.drv.sound {
            Mcr68Sound::SoundsGood(b) | Mcr68Sound::Csd(b) => {
                let num = delta * M68K_SOUND_CPU_HZ + self.snd_rem1;
                let cyc = (num / self.cpu_hz) as u32;
                self.snd_rem1 = num % self.cpu_hz;
                if cyc > 0 {
                    b.step_cycles(cyc, self.render_audio);
                }
            }
            Mcr68Sound::SpyHunt2(sg, tcs) => {
                let n1 = delta * M68K_SOUND_CPU_HZ + self.snd_rem1;
                let c1 = (n1 / self.cpu_hz) as u32;
                self.snd_rem1 = n1 % self.cpu_hz;
                if c1 > 0 {
                    sg.step_cycles(c1, self.render_audio);
                }
                let n2 = delta * TCS_CPU_HZ + self.snd_rem2;
                let c2 = (n2 / self.cpu_hz) as u32;
                self.snd_rem2 = n2 % self.cpu_hz;
                if c2 > 0 {
                    tcs.step_cycles(c2, self.render_audio);
                }
            }
            Mcr68Sound::S11Bg(bg) => {
                let num = delta * S11BG_CPU_HZ + self.snd_rem1;
                let cyc = (num / self.cpu_hz) as u32;
                self.snd_rem1 = num % self.cpu_hz;
                if cyc > 0 {
                    bg.step_cycles(cyc, self.render_audio);
                }
            }
        }
    }

    fn write_control_word(&mut self, val: u16, mask: u16, at: u64) {
        self.sync_audio(at);
        self.drv.control_word = (self.drv.control_word & !mask) | (val & mask);
        let cw = self.drv.control_word;
        match self.drv.game {
            Mcr68Game::Xenophobe => {
                if let Mcr68Sound::SoundsGood(sg) = &mut self.drv.sound {
                    let cmd = (((cw & 0x000F) << 1) | ((cw & 0x0010) >> 4)) as u8;
                    sg.write_sounds_good(cmd);
                }
            }
            Mcr68Game::Blasted => {
                if let Mcr68Sound::SoundsGood(sg) = &mut self.drv.sound {
                    sg.write_sounds_good(((cw >> 8) & 0x1F) as u8);
                }
            }
            Mcr68Game::SpyHunt2 => {
                if let Mcr68Sound::SpyHunt2(sg, tcs) = &mut self.drv.sound {
                    let cmd = ((cw >> 8) & 0x1F) as u8;
                    tcs.write(cmd);
                    sg.set_reset((cw & 0x2000) == 0);
                    sg.write_sounds_good(cmd);
                }
                self.drv.adc.write(((cw >> 3) & 0x0F) as u8, self.adc_inputs);
            }
            Mcr68Game::ArchRivals
            | Mcr68Game::ArchRivalsBootleg
            | Mcr68Game::Pigskin
            | Mcr68Game::TriSports => {
                if let Mcr68Sound::S11Bg(bg) = &mut self.drv.sound {
                    bg.resetq_w((cw & 0x0400) != 0);
                    bg.data_w((cw & 0xFF) as u8);
                    bg.ctrl_w((cw & 0x0100) != 0);
                    bg.extra_w((cw & 0x0200) != 0);
                }
            }
            Mcr68Game::Zwackery => {}
        }
    }

    fn read_word_mcr68(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x1F_FFFF;
        match self.drv.game {
            Mcr68Game::Pigskin => match a {
                0x000000..=0x03FFFF => {
                    let idx = a as usize;
                    let hi = self.drv.main_rom.get(idx).copied().unwrap_or(0xFF);
                    let lo = self.drv.main_rom.get(idx + 1).copied().unwrap_or(0xFF);
                    u16::from_be_bytes([hi, lo])
                }
                0x080000..=0x08FFFF => self.ports[1],
                0x0A0000..=0x0AFFFF => self.ports[2],
                0x100000..=0x100FFF => self.drv.videoram[((a & 0xFFF) >> 1) as usize],
                0x120000..=0x120001 => {
                    let p = self.drv.protection_data;
                    if p[4] == 0xC7 && p[3] == 0x7B && p[2] != 0x36 { 0x07 } else { 0x00 }
                }
                0x140000..=0x143FFF => {
                    let idx = (a & 0x3FFF) as usize;
                    u16::from_be_bytes([self.drv.work_ram[idx], self.drv.work_ram[idx + 1]])
                }
                0x160000..=0x1607FF => self.drv.spriteram_16[((a & 0x7FF) >> 1) as usize],
                0x180000..=0x18000F => {
                    self.sync_ptm(at);
                    (u16::from(self.drv.ptm.read(((a >> 1) & 7) as u8)) << 8) | 0x00FF
                }
                0x1E0000..=0x1EFFFF => self.ports[0],
                _ => 0xFFFF,
            },
            Mcr68Game::TriSports => match a {
                0x000000..=0x03FFFF => {
                    let idx = a as usize;
                    let hi = self.drv.main_rom.get(idx).copied().unwrap_or(0xFF);
                    let lo = self.drv.main_rom.get(idx + 1).copied().unwrap_or(0xFF);
                    u16::from_be_bytes([hi, lo])
                }
                0x080000..=0x08FFFF => self.ports[1],
                0x0A0000..=0x0AFFFF => self.ports[2],
                0x100000..=0x103FFF => {
                    let idx = (a & 0x3FFF) as usize;
                    u16::from_be_bytes([self.drv.work_ram[idx], self.drv.work_ram[idx + 1]])
                }
                0x140000..=0x1407FF => self.drv.spriteram_16[((a & 0x7FF) >> 1) as usize],
                0x160000..=0x160FFF => self.drv.videoram[((a & 0xFFF) >> 1) as usize],
                0x180000..=0x18000F => {
                    self.sync_ptm(at);
                    (u16::from(self.drv.ptm.read(((a >> 1) & 7) as u8)) << 8) | 0x00FF
                }
                0x1E0000..=0x1EFFFF => self.ports[0],
                _ => 0xFFFF,
            },
            _ => match a {
                0x000000..=0x03FFFF => {
                    let idx = a as usize;
                    let hi = self.drv.main_rom.get(idx).copied().unwrap_or(0xFF);
                    let lo = self.drv.main_rom.get(idx + 1).copied().unwrap_or(0xFF);
                    u16::from_be_bytes([hi, lo])
                }
                0x060000..=0x063FFF => {
                    let idx = (a & 0x3FFF) as usize;
                    u16::from_be_bytes([self.drv.work_ram[idx], self.drv.work_ram[idx + 1]])
                }
                0x070000..=0x070FFF => self.drv.videoram[((a & 0xFFF) >> 1) as usize],
                0x071000..=0x071FFF => {
                    let idx = (a & 0xFFF) as usize;
                    u16::from_be_bytes([self.drv.extra_ram[idx], self.drv.extra_ram[idx + 1]])
                }
                0x080000..=0x080FFF => self.drv.spriteram_16[((a & 0xFFF) >> 1) as usize],
                0x0A0000..=0x0A000F => {
                    self.sync_ptm(at);
                    0xFF00 | u16::from(self.drv.ptm.read(((a >> 1) & 7) as u8))
                }
                0x0D0000..=0x0DFFFF => {
                    if self.drv.game == Mcr68Game::SpyHunt2 {
                        self.sync_audio(at);
                        let sg_st = if let Mcr68Sound::SpyHunt2(sg, _) = &self.drv.sound {
                            u16::from(sg.read_status() & 1) << 5
                        } else {
                            0
                        };
                        (self.ports[0] & 0x00FF) | sg_st | (u16::from(self.drv.adc.read()) << 8)
                    } else {
                        self.ports[0]
                    }
                }
                0x0E0000..=0x0EFFFF => {
                    if self.drv.game == Mcr68Game::SpyHunt2 {
                        self.sync_audio(at);
                        let tcs_st = if let Mcr68Sound::SpyHunt2(_, tcs) = &self.drv.sound {
                            u16::from(tcs.read_status() & 1) << 7
                        } else {
                            0
                        };
                        self.ports[1] | tcs_st
                    } else {
                        self.ports[1]
                    }
                }
                0x0F0000..=0x0FFFFF => self.ports[2],
                _ => 0xFFFF,
            },
        }
    }

    fn write_word_mcr68(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let a = addr & 0x1F_FFFF;
        match self.drv.game {
            Mcr68Game::Pigskin => match a {
                0x0C0000..=0x0C007F => {
                    let idx = ((a & 0x7F) >> 1) as usize;
                    let cur = (self.drv.palette_raw[idx] & !mask) | (val & mask);
                    self.drv.set_palette_entry(idx, cur);
                }
                0x100000..=0x100FFF => {
                    let idx = ((a & 0xFFF) >> 1) as usize;
                    self.drv.videoram[idx] = (self.drv.videoram[idx] & !mask) | (val & mask);
                }
                0x120000..=0x120001 if (mask & 0x00FF) != 0 => {
                    self.drv.protection_data.copy_within(1..5, 0);
                    self.drv.protection_data[4] = val as u8;
                }
                0x140000..=0x143FFF => {
                    let idx = (a & 0x3FFF) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.drv.work_ram[idx] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.drv.work_ram[idx + 1] = val as u8;
                    }
                }
                0x160000..=0x1607FF => {
                    let idx = ((a & 0x7FF) >> 1) as usize;
                    self.drv.spriteram_16[idx] =
                        (self.drv.spriteram_16[idx] & !mask) | (val & mask);
                }
                0x180000..=0x18000F if (mask & 0xFF00) != 0 => {
                    self.sync_ptm(at);
                    self.drv.ptm.write(((a >> 1) & 7) as u8, (val >> 8) as u8);
                }
                0x1A0000..=0x1AFFFF => self.write_control_word(val, mask, at),
                _ => {}
            },
            Mcr68Game::TriSports => match a {
                0x100000..=0x103FFF => {
                    let idx = (a & 0x3FFF) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.drv.work_ram[idx] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.drv.work_ram[idx + 1] = val as u8;
                    }
                }
                0x120000..=0x12007F => {
                    let idx = ((a & 0x7F) >> 1) as usize;
                    let cur = (self.drv.palette_raw[idx] & !mask) | (val & mask);
                    self.drv.set_palette_entry(idx, cur);
                }
                0x140000..=0x1407FF => {
                    let idx = ((a & 0x7FF) >> 1) as usize;
                    self.drv.spriteram_16[idx] =
                        (self.drv.spriteram_16[idx] & !mask) | (val & mask);
                }
                0x160000..=0x160FFF => {
                    let idx = ((a & 0xFFF) >> 1) as usize;
                    self.drv.videoram[idx] = (self.drv.videoram[idx] & !mask) | (val & mask);
                }
                0x180000..=0x18000F if (mask & 0xFF00) != 0 => {
                    self.sync_ptm(at);
                    self.drv.ptm.write(((a >> 1) & 7) as u8, (val >> 8) as u8);
                }
                0x1A0000..=0x1AFFFF => self.write_control_word(val, mask, at),
                _ => {}
            },
            _ => match a {
                0x060000..=0x063FFF => {
                    let idx = (a & 0x3FFF) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.drv.work_ram[idx] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.drv.work_ram[idx + 1] = val as u8;
                    }
                }
                0x070000..=0x070FFF => {
                    let idx = ((a & 0xFFF) >> 1) as usize;
                    self.drv.videoram[idx] = (self.drv.videoram[idx] & !mask) | (val & mask);
                }
                0x071000..=0x071FFF => {
                    let idx = (a & 0xFFF) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.drv.extra_ram[idx] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.drv.extra_ram[idx + 1] = val as u8;
                    }
                }
                0x080000..=0x080FFF => {
                    let idx = ((a & 0xFFF) >> 1) as usize;
                    self.drv.spriteram_16[idx] =
                        (self.drv.spriteram_16[idx] & !mask) | (val & mask);
                }
                0x090000..=0x09007F => {
                    let idx = ((a & 0x7F) >> 1) as usize;
                    let cur = (self.drv.palette_raw[idx] & !mask) | (val & mask);
                    self.drv.set_palette_entry(idx, cur);
                }
                0x0A0000..=0x0A000F => {
                    // MCR-68k decodes PTM with 16-bit chip-select (cswidth(16)) and D0..D7 data bus,
                    // so both odd-byte, even-byte (68k duplicates byte onto both bus halves), and word
                    // writes reach the 6840.
                    self.sync_ptm(at);
                    self.drv.ptm.write(((a >> 1) & 7) as u8, val as u8);
                }
                0x0C0000..=0x0CFFFF => self.write_control_word(val, mask, at),
                _ => {}
            },
        }
    }

    fn read_word_zwackery(&mut self, addr: u32, at: u64) -> u16 {
        match addr & 0xFF_FFFF {
            0x000000..=0x037FFF => {
                let idx = (addr & 0x3FFFF) as usize;
                let hi = self.drv.main_rom.get(idx).copied().unwrap_or(0xFF);
                let lo = self.drv.main_rom.get(idx + 1).copied().unwrap_or(0xFF);
                u16::from_be_bytes([hi, lo])
            }
            0x080000..=0x080FFF => {
                let idx = (addr & 0xFFF) as usize;
                u16::from_be_bytes([self.drv.work_ram[idx], self.drv.work_ram[idx + 1]])
            }
            0x084000..=0x084FFF => {
                let idx = (addr & 0xFFF) as usize;
                u16::from_be_bytes([self.drv.extra_ram[idx], self.drv.extra_ram[idx + 1]])
            }
            0x100000..=0x10000F => {
                self.sync_ptm(at);
                (u16::from(self.drv.ptm.read(((addr >> 1) & 7) as u8)) << 8) | 0x00FF
            }
            0x104000..=0x104007 => {
                (u16::from(self.drv.pia0.read(((addr >> 1) & 3) as u8)) << 8) | 0x00FF
            }
            0x108000..=0x108007 => 0xFF00 | u16::from(self.drv.pia1.read(((addr >> 1) & 3) as u8)),
            0x10C000..=0x10C007 => 0xFF00 | u16::from(self.drv.pia2.read(((addr >> 1) & 3) as u8)),
            0x800000..=0x800FFF => self.drv.videoram[((addr & 0xFFF) >> 1) as usize],
            0x802000..=0x803FFF => {
                let idx = ((addr & 0x1FFF) >> 1) as usize;
                self.drv.palette_raw.get(idx).copied().unwrap_or(0)
            }
            0xC00000..=0xC00FFF => {
                0xFF00 | u16::from(self.drv.spriteram_8[((addr & 0xFFF) >> 1) as usize])
            }
            _ => 0xFFFF,
        }
    }

    fn write_word_zwackery(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        match addr & 0xFF_FFFF {
            0x080000..=0x080FFF => {
                let idx = (addr & 0xFFF) as usize;
                if (mask & 0xFF00) != 0 {
                    self.drv.work_ram[idx] = (val >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.drv.work_ram[idx + 1] = val as u8;
                }
            }
            0x084000..=0x084FFF => {
                let idx = (addr & 0xFFF) as usize;
                if (mask & 0xFF00) != 0 {
                    self.drv.extra_ram[idx] = (val >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.drv.extra_ram[idx + 1] = val as u8;
                }
            }
            0x100000..=0x10000F if (mask & 0xFF00) != 0 => {
                self.sync_ptm(at);
                self.drv.ptm.write(((addr >> 1) & 7) as u8, (val >> 8) as u8);
            }
            0x104000..=0x104007 if (mask & 0xFF00) != 0 => {
                let _ = self.drv.pia0.write(((addr >> 1) & 3) as u8, (val >> 8) as u8);
            }
            0x108000..=0x108007 if (mask & 0x00FF) != 0 => {
                self.sync_audio(at);
                let prev_ca2 = self.drv.pia1.ca2_out();
                let (wrote_pa, _) = self.drv.pia1.write(((addr >> 1) & 3) as u8, val as u8);
                let new_ca2 = self.drv.pia1.ca2_out();
                if let Mcr68Sound::Csd(csd) = &mut self.drv.sound {
                    if wrote_pa {
                        csd.write_csd_data(self.drv.pia1.port_a_out() >> 4);
                    }
                    if new_ca2 != prev_ca2 {
                        csd.write_csd_sirq(new_ca2);
                    }
                }
            }
            0x10C000..=0x10C007 if (mask & 0x00FF) != 0 => {
                let _ = self.drv.pia2.write(((addr >> 1) & 3) as u8, val as u8);
            }
            0x800000..=0x800FFF => {
                let idx = ((addr & 0xFFF) >> 1) as usize;
                self.drv.videoram[idx] = (self.drv.videoram[idx] & !mask) | (val & mask);
            }
            0x802000..=0x803FFF => {
                let idx = ((addr & 0x1FFF) >> 1) as usize;
                if idx < self.drv.palette_raw.len() {
                    let cur = (self.drv.palette_raw[idx] & !mask) | (val & mask);
                    self.drv.set_palette_entry(idx, cur);
                }
            }
            0xC00000..=0xC00FFF if (mask & 0x00FF) != 0 => {
                self.drv.spriteram_8[((addr & 0xFFF) >> 1) as usize] = val as u8;
            }
            _ => {}
        }
    }
}

impl M68kBus for Mcr68MainBus<'_> {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let w = self.read_word(addr & !1, at);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        if self.drv.game == Mcr68Game::Zwackery {
            self.read_word_zwackery(addr, at)
        } else {
            self.read_word_mcr68(addr, at)
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        let even = addr & !1;
        // On a real MC68000, byte writes drive the byte onto both D15..D8 and D7..D0.
        let w = (u16::from(val) << 8) | u16::from(val);
        let mask = if (addr & 1) == 0 { 0xFF00 } else { 0x00FF };
        if self.drv.game == Mcr68Game::Zwackery {
            self.write_word_zwackery(even, w, mask, at);
        } else {
            self.write_word_mcr68(even, w, mask, at);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        if self.drv.game == Mcr68Game::Zwackery {
            self.write_word_zwackery(addr, val, 0xFFFF, at);
        } else {
            self.write_word_mcr68(addr, val, 0xFFFF, at);
        }
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.level_at(at)
    }

    // MAME's 68000 latches the level at the start of the instruction's last bus cycle.
    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.level_at(sample)
    }

    fn wait_cycles(&mut self, addr: u32, _at: u64) -> u64 {
        // Zwackery PTM read timing calibration (bally/zwackery.cpp ptm_r).
        if self.drv.game == Mcr68Game::Zwackery
            && (0x100000..=0x10000F).contains(&(addr & 0xFF_FFFF))
        {
            14
        } else {
            0
        }
    }
}

impl Mcr68MainBus<'_> {
    /// The interrupt level the board drives at cycle `at`.
    fn level_at(&mut self, at: u64) -> u8 {
        self.sync_ptm(at);
        let (on, off) = self.drv.irq493_window;
        self.drv.irq1_493 = (on..off).contains(&at);
        if self.drv.game == Mcr68Game::Zwackery {
            if self.drv.ptm.irq() {
                6
            } else if self.drv.pia0.irq_a() || self.drv.pia0.irq_b() {
                5
            } else {
                0
            }
        } else if self.drv.ptm.irq() {
            2
        } else if self.drv.irq1_493 {
            1
        } else {
            0
        }
    }
}

impl ArcadeDriver for Mcr68Driver {
    /// Zwackery has a joystick beside the dial.
    fn left_stick_is_pad(&self) -> bool {
        matches!(self.rom_set().canonical_parent(), "zwackery")
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        if self.game == Mcr68Game::SpyHunt2 {
            crate::drive::hints(
                Shifter::UpDown,
                false,
                &["right trigger", "left trigger", "left button", "right button"],
            )
        } else {
            Vec::new()
        }
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.game == Mcr68Game::Zwackery {
            "Bally Midway Zwackery (MC68000 + MC6840 + 3x PIA + CSD)".to_owned()
        } else {
            "Bally Midway MCR-68k (MC68000 + MC6840 + SG/TCS/S11BG)".to_owned()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_analog(input);
        let (ports, adc_inputs) = if self.game == Mcr68Game::Zwackery {
            self.update_zwackery_pias(input);
            ([0xFFFF; 3], [0x80; 4])
        } else {
            self.build_mcr68_inputs(input)
        };

        self.sound.begin_frame();

        let base_hz = if self.game == Mcr68Game::Zwackery { ZWACKERY_CPU_HZ } else { MCR68_CPU_HZ };
        let scaled_hz = (base_hz * u64::from(self.config.cpu_speed_percent.clamp(25, 400))) / 100;
        let frame_cycles = (scaled_hz as f64 / REFRESH_HZ).round() as u64;
        // Frames lie on the clock's grid and start with the beam at line 0, where VSYNC clocks
        // the PTM (`mcr68.cpp`: 480 lines, all shown, at 30 Hz).
        let start_cycle = self.main_cpu.cycles();
        let (fstart, fend) = crate::frame::bounds(start_cycle, frame_cycles);

        // The 493 interrupt (level 1) rises a set time before the next frame and lasts a line
        // (`mcr68_493_callback`, `mcr68_493_off_callback`).
        let irq493_offset = u64::from(self.timing_493_eclocks) * 10;
        let scan_cycles = (frame_cycles / SCANLINES as u64).max(1);
        let (irq493_on, irq493_off) = if self.game != Mcr68Game::Zwackery
            && self.timing_493_eclocks > 0
            && frame_cycles > irq493_offset
        {
            let on = crate::frame::at(fstart, frame_cycles - irq493_offset);
            (on, on + scan_cycles)
        } else {
            (u64::MAX, u64::MAX)
        };
        self.irq493_window = (irq493_on, irq493_off);

        let mut bus = Mcr68MainBus {
            drv: self,
            ports,
            adc_inputs,
            render_audio,
            cpu_hz: scaled_hz.max(1),
            last_ptm_cycle: start_cycle,
            last_snd_cycle: start_cycle,
            snd_rem1: 0,
            snd_rem2: 0,
        };

        for scanline in 0..SCANLINES {
            if scanline == 0 {
                bus.drv.ptm.pulse_ext_clock(0); // C1 = VSYNC
            }
            if bus.drv.game == Mcr68Game::Zwackery {
                if scanline == 474 {
                    bus.drv.pia0.set_ca1(true);
                } else if scanline == 475 {
                    bus.drv.pia0.set_ca1(false);
                }
            }
            bus.drv.ptm.pulse_ext_clock(2); // C3 = HSYNC

            let sl_start = bus.drv.main_cpu.cycles();
            let sl_end = if scanline + 1 == SCANLINES {
                fend
            } else {
                crate::frame::at(fstart, (scanline as u64 + 1) * frame_cycles / SCANLINES as u64)
            };

            let mut cur = sl_start;
            while cur < sl_end {
                let mut next = sl_end;
                if irq493_on > cur && irq493_on < next {
                    next = irq493_on;
                }
                if irq493_off > cur && irq493_off < next {
                    next = irq493_off;
                }
                if bus.drv.game != Mcr68Game::Zwackery {
                    bus.drv.irq1_493 = cur >= irq493_on && cur < irq493_off;
                }
                let mut cpu = core::mem::replace(&mut bus.drv.main_cpu, M68kCpu::new());
                cpu.invalidate_irq_cache();
                cpu.run(&mut bus, next);
                bus.drv.main_cpu = cpu;
                bus.sync_ptm(next);
                bus.sync_audio(next);
                cur = next;
            }
        }

        // The next frame counts from where the CPU stopped: the PTM and sound catch up to it.
        let end_cycle = fend.max(bus.drv.main_cpu.cycles());
        bus.drv.irq1_493 = false;
        bus.sync_ptm(end_cycle);
        bus.sync_audio(end_cycle);

        if render_video {
            self.render_frame();
        }

        let stereo_frames = (f64::from(self.mixer.sample_rate()) / REFRESH_HZ).round() as usize;
        self.mixer.begin_frame(stereo_frames);
        if render_audio {
            self.sound.mix_into(&mut self.mixer);
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.extra_ram.fill(0);
        self.videoram.fill(0);
        self.spriteram_16.fill(0);
        self.spriteram_8.fill(0);
        self.palette_raw.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.ptm.reset();
        self.pia0.reset();
        self.pia1.reset();
        self.pia2.reset();
        self.adc.reset();
        self.sound.reset();
        self.control_word = 0;
        self.protection_data = [0; 5];
        self.irq1_493 = false;
        self.tb_x = 0.0;
        self.tb_y = 0.0;
        self.dial_pos = 0.0;
        self.spyhunt2_gear = [0; 2];
        self.spyhunt2_prev_shift = [false; 2];
        self.steer = [0.0; 2];
        self.gas = [0.0; 2];
        self.mixer.reset();
        self.frame_rgba.fill(0);

        let mut cpu = core::mem::replace(&mut self.main_cpu, M68kCpu::new());
        let mut bus = Mcr68MainBus {
            drv: self,
            ports: [0xFFFF; 3],
            adc_inputs: [0x80; 4],
            render_audio: false,
            cpu_hz: MCR68_CPU_HZ,
            last_ptm_cycle: 0,
            last_snd_cycle: 0,
            snd_rem1: 0,
            snd_rem2: 0,
        };
        crate::m68k::reset(&mut cpu, &mut bus);
        self.main_cpu = cpu;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: WIDTH as u32, height: HEIGHT as u32, rgba: &self.frame_rgba }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        30
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"M68B", 1, |io, _| {
            self.main_cpu.state(io);
            self.work_ram.state(io);
            self.extra_ram.state(io);
            self.videoram.state(io);
            self.spriteram_16.state(io);
            self.spriteram_8.state(io);
            for p in &mut self.palette_raw {
                p.state(io);
            }
            self.ptm.state(io);
            self.pia0.state(io);
            self.pia1.state(io);
            self.pia2.state(io);
            self.adc.state(io);
            self.sound.state(io);
            self.control_word.state(io);
            self.protection_data.state(io);
            self.irq1_493.state(io);
            for f in [&mut self.tb_x, &mut self.tb_y, &mut self.dial_pos] {
                let mut bits = f.to_bits();
                bits.state(io);
                if io.loading() {
                    *f = f32::from_bits(bits);
                }
            }
            self.spyhunt2_gear.state(io);
            self.spyhunt2_prev_shift.state(io);
            for f in self.steer.iter_mut().chain(self.gas.iter_mut()) {
                let mut bits = f.to_bits();
                bits.state(io);
                if io.loading() {
                    *f = f32::from_bits(bits);
                }
            }
            self.mixer.state(io);
            if io.loading() {
                for i in 0..self.palette_raw.len() {
                    let raw = self.palette_raw[i];
                    self.set_palette_entry(i, raw);
                }
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        if self.game == Mcr68Game::TriSports { Some(&self.work_ram) } else { None }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if self.game == Mcr68Game::TriSports {
            let len = data.len().min(self.work_ram.len());
            self.work_ram[..len].copy_from_slice(&data[..len]);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}
