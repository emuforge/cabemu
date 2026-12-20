//! Namco System 1 (`namcos1`) arcade board driver.
//!
//! Hardware architecture:
//! - Main CPU (`maincpu`): Motorola MC6809E @ `1.536 MHz` (`49.152 MHz / 32`)
//! - Sub CPU (`subcpu`): Motorola MC6809E @ `1.536 MHz` (`49.152 MHz / 32`)
//! - Sound CPU (`audiocpu`): Motorola MC6809E @ `1.536 MHz` (`49.152 MHz / 32`)
//! - Sound / I/O MCU (`mcu`): Hitachi HD63701V0 @ `6.144 MHz` (`1.536 MHz` E-clock)
//!   running the real `cus64-64a1.mcu` internal ROM + banked external voice ROMs
//! - MMU: Namco CUS117 dual-CPU 23-bit MMU, reset controller, and interrupt controller
//! - Video: Namco CUS116 8192-entry 24-bit RGB palette + clipping controller,
//!   Namco CUS123/CUS133 6-layer 8bpp tilemaps (3x 64x64 + 1x 64x32 scrolling + 2x 36x28 fixed)
//!   with 1bpp mask ROM, and CUS39 + CUS48 127-sprite generator with shadow sprites
//!   (`288x224 @ 60.6061 Hz`)
//! - Audio: Yamaha YM2151 (OPM) @ `3.579545 MHz` stereo (IRQ -> sound CPU FIRQ),
//!   Namco CUS30 8-voice stereo wavetable PSG @ `12 kHz`, and dual 8-bit R2R DACs
//!   with MCU-controlled 4-step gain and 3.3 kHz low-pass filtering
//! - Protection & I/O: Key custom types 1 (CUS136/143/144), 2 (CUS151..155),
//!   3 (CUS181..185, CUS308..311), plus `quester` paddle, `berabohm` pressure buttons,
//!   `faceoff` twin-stick mux, and `tankfrce4` 4-player mux
//!
//! Hardware details derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/namco/namcos1.h` / `namcos1.cpp` / `namcos1_m.cpp` / `namcos1_v.cpp`
//! - `src/mame/namco/c117.h` / `c117.cpp`
//! - `src/mame/namco/namco_c116.h` / `namco_c116.cpp`
//! - `src/mame/namco/namco_c123tmap.h` / `namco_c123tmap.cpp`
//! - `src/mame/namco/namcos1_sprite.h` / `namcos1_sprite.cpp`
//! - `src/devices/machine/74157.cpp`
//! - `src/devices/sound/namco.cpp`

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{NAMCO_15XX, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m6800::{Bus as M6800Bus, Cpu as M6800Cpu, Variant as M6800Variant};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_namco_wsg::NamcoWsg;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;

use super::namco_sys_common::{
    ClipRect, NamcoSpriteChip, REFRESH_HZ, SCREEN_HEIGHT, SCREEN_PIXELS, SCREEN_WIDTH,
    decode_namco_sprites,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Namco System 1.
pub const DRIVER_ID: &str = "namcos1";

const TOTAL_SCANLINES: u32 = 264;
const VBLANK_END_LINE: u32 = 16;
const VBLANK_START_LINE: u32 = 240;
const CYCLES_PER_LINE: u32 = 96; // 1.536 MHz E-clock / 16 kHz line rate = 96 E-cycles
const QUANTUM_CYCLES: u32 = 8; // Tight sync for bakutotu / multi-CPU shared VRAM
const YM_CLOCK_HZ: u64 = 3_579_545;
const CPU_E_CLOCK_HZ: u64 = 1_536_000;
const YM_DENOM: u64 = 64 * CPU_E_CLOCK_HZ;
const VIS_MIN_X: i32 = 73;
const VIS_MAX_X: i32 = 360;
const VIS_MIN_Y: i32 = 16;
const VIS_MAX_Y: i32 = 239;
const X_EXTENT: i32 = VIS_MIN_X + VIS_MAX_X + 1; // 434
const Y_EXTENT: i32 = VIS_MIN_Y + VIS_MAX_Y + 1; // 256
const BLACK_PEN: u16 = 0x2000;

/// Special I/O sub-board variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InputMode {
    Standard,
    Quester,
    Berabohm,
    FaceOff,
    TankForce4,
}

/// Per-game protection key custom chip configuration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyConfig {
    None,
    Type1 { id: u8 },
    Type2 { id: u8 },
    Type3 { id: u8, reg: i8, rng: i8, swap4_arg: i8, swap4: i8, bottom4: i8, top4: i8 },
}

fn game_hardware_config(shortname: &str) -> (KeyConfig, InputMode, u8) {
    let default_dip = if matches!(shortname, "quester" | "questers") { 0xDF } else { 0xFF };
    match shortname {
        "shadowld" | "youkaidk2" | "youkaidk1" => {
            (KeyConfig::None, InputMode::Standard, default_dip)
        }
        "dspirit" | "dspirit2" | "dspirit1" => {
            (KeyConfig::Type1 { id: 0x36 }, InputMode::Standard, default_dip)
        }
        "wldcourt" => (KeyConfig::Type1 { id: 0x35 }, InputMode::Standard, default_dip),
        "blazer" => (KeyConfig::Type1 { id: 0x13 }, InputMode::Standard, default_dip),
        "puzlclub" => (KeyConfig::Type1 { id: 0x35 }, InputMode::Standard, default_dip),
        "pacmania" | "pacmaniao" | "pacmaniaj" => {
            (KeyConfig::Type2 { id: 0x12 }, InputMode::Standard, default_dip)
        }
        "mmaze" | "mmaze2" => (KeyConfig::Type2 { id: 0x25 }, InputMode::Standard, default_dip),
        "galaga88" | "galaga88a" | "galaga88j" => {
            (KeyConfig::Type2 { id: 0x31 }, InputMode::Standard, default_dip)
        }
        "ws" => (KeyConfig::Type2 { id: 0x07 }, InputMode::Standard, default_dip),
        "bakutotu" => (KeyConfig::Type2 { id: 0x22 }, InputMode::Standard, default_dip),
        "splatter" | "splatter2" | "splatterj" => (
            KeyConfig::Type3 {
                id: 181,
                reg: 3,
                rng: 4,
                swap4_arg: -1,
                swap4: -1,
                bottom4: -1,
                top4: -1,
            },
            InputMode::Standard,
            default_dip,
        ),
        "rompers" | "romperso" => (
            KeyConfig::Type3 {
                id: 182,
                reg: 7,
                rng: -1,
                swap4_arg: -1,
                swap4: -1,
                bottom4: -1,
                top4: -1,
            },
            InputMode::Standard,
            default_dip,
        ),
        "blastoff" => (
            KeyConfig::Type3 {
                id: 183,
                reg: 0,
                rng: 7,
                swap4_arg: 3,
                swap4: 5,
                bottom4: -1,
                top4: -1,
            },
            InputMode::Standard,
            default_dip,
        ),
        "ws89" => (
            KeyConfig::Type3 {
                id: 184,
                reg: 2,
                rng: -1,
                swap4_arg: -1,
                swap4: -1,
                bottom4: -1,
                top4: -1,
            },
            InputMode::Standard,
            default_dip,
        ),
        "tankfrce" | "tankfrcej" => (
            KeyConfig::Type3 {
                id: 185,
                reg: 5,
                rng: -1,
                swap4_arg: 1,
                swap4: -1,
                bottom4: 2,
                top4: -1,
            },
            InputMode::Standard,
            default_dip,
        ),
        "tankfrce4" => (
            KeyConfig::Type3 {
                id: 185,
                reg: 5,
                rng: -1,
                swap4_arg: 1,
                swap4: -1,
                bottom4: 2,
                top4: -1,
            },
            InputMode::TankForce4,
            default_dip,
        ),
        "dangseed" => (
            KeyConfig::Type3 {
                id: 308u16 as u8,
                reg: 6,
                rng: -1,
                swap4_arg: 5,
                swap4: -1,
                bottom4: 0,
                top4: 4,
            },
            InputMode::Standard,
            default_dip,
        ),
        "pistoldm" => (
            KeyConfig::Type3 {
                id: 309u16 as u8,
                reg: 1,
                rng: 2,
                swap4_arg: 0,
                swap4: -1,
                bottom4: 4,
                top4: -1,
            },
            InputMode::Standard,
            default_dip,
        ),
        "ws90" => (
            KeyConfig::Type3 {
                id: 310u16 as u8,
                reg: 4,
                rng: -1,
                swap4_arg: 7,
                swap4: -1,
                bottom4: 3,
                top4: -1,
            },
            InputMode::Standard,
            default_dip,
        ),
        "boxyboy" | "boxyboya" | "soukobdx" => (
            KeyConfig::Type3 {
                id: 311u16 as u8,
                reg: 2,
                rng: 3,
                swap4_arg: 0,
                swap4: -1,
                bottom4: 4,
                top4: -1,
            },
            InputMode::Standard,
            default_dip,
        ),
        "quester" | "questers" => (KeyConfig::None, InputMode::Quester, default_dip),
        "berabohm" | "berabohmb" => (KeyConfig::None, InputMode::Berabohm, default_dip),
        "faceoff" => (KeyConfig::None, InputMode::FaceOff, default_dip),
        _ => (KeyConfig::None, InputMode::Standard, default_dip),
    }
}

/// Namco CUS116 palette RAM (8192 RGB888 entries) and visibility clip registers.
#[derive(Clone, Debug)]
struct Cus116 {
    ram_r: Vec<u8>,
    ram_g: Vec<u8>,
    ram_b: Vec<u8>,
    rgba: Vec<u32>,
    regs: [u16; 8],
}

impl Cus116 {
    fn new() -> Self {
        Self {
            ram_r: vec![0; 0x2000],
            ram_g: vec![0; 0x2000],
            ram_b: vec![0; 0x2000],
            rgba: vec![0xFF00_0000; 0x2000],
            regs: [0; 8],
        }
    }

    fn reset(&mut self) {
        self.ram_r.fill(0);
        self.ram_g.fill(0);
        self.ram_b.fill(0);
        self.rgba.fill(0xFF00_0000);
        self.regs = [0; 8];
    }

    fn rebuild_rgba(&mut self) {
        for (i, slot) in self.rgba.iter_mut().enumerate() {
            *slot = u32::from(self.ram_r[i])
                | (u32::from(self.ram_g[i]) << 8)
                | (u32::from(self.ram_b[i]) << 16)
                | 0xFF00_0000;
        }
    }

    #[inline]
    fn read(&self, offset: usize) -> u8 {
        let off = offset & 0x7FFF;
        let color = ((off & 0x6000) >> 2) | (off & 0x7FF);
        match off & 0x1800 {
            0x0000 => self.ram_r[color],
            0x0800 => self.ram_g[color],
            0x1000 => self.ram_b[color],
            _ => {
                let reg = (off & 0x0F) >> 1;
                if (off & 1) != 0 {
                    (self.regs[reg] & 0xFF) as u8
                } else {
                    (self.regs[reg] >> 8) as u8
                }
            }
        }
    }

    #[inline]
    fn write(&mut self, offset: usize, data: u8) {
        let off = offset & 0x7FFF;
        let color = ((off & 0x6000) >> 2) | (off & 0x7FF);
        match off & 0x1800 {
            0x0000 => self.ram_r[color] = data,
            0x0800 => self.ram_g[color] = data,
            0x1000 => self.ram_b[color] = data,
            _ => {
                let reg = (off & 0x0F) >> 1;
                if (off & 1) != 0 {
                    self.regs[reg] = (self.regs[reg] & 0xFF00) | u16::from(data);
                } else {
                    self.regs[reg] = (self.regs[reg] & 0x00FF) | (u16::from(data) << 8);
                }
                return;
            }
        }
        self.rgba[color] = u32::from(self.ram_r[color])
            | (u32::from(self.ram_g[color]) << 8)
            | (u32::from(self.ram_b[color]) << 16)
            | 0xFF00_0000;
    }

    fn clip_rect(&self) -> ClipRect {
        let min_x = (i32::from(self.regs[0]) - 1).max(VIS_MIN_X) - VIS_MIN_X;
        let max_x = (i32::from(self.regs[1]) - 2).min(VIS_MAX_X) - VIS_MIN_X;
        let min_y = (i32::from(self.regs[2]) - 0x11).max(VIS_MIN_Y) - VIS_MIN_Y;
        let max_y = (i32::from(self.regs[3]) - 0x12).min(VIS_MAX_Y) - VIS_MIN_Y;
        ClipRect { min_x, max_x, min_y, max_y }
    }
}

impl Stateful for Cus116 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"C116", 1, |io, _| {
            self.ram_r.state(io);
            self.ram_g.state(io);
            self.ram_b.state(io);
            self.regs.state(io);
            if io.loading() {
                self.rebuild_rgba();
            }
        });
    }
}

/// Namco CUS123 / CUS133 6-layer tilemap controller (System 1 8-bit interface).
#[derive(Clone, Debug)]
struct Cus123 {
    vram: Vec<u16>, // 0x4000 words (32 KiB)
    control: [u8; 0x20],
}

impl Cus123 {
    fn new() -> Self {
        Self { vram: vec![0; 0x4000], control: [0; 0x20] }
    }

    fn reset(&mut self) {
        self.vram.fill(0);
        self.control.fill(0);
    }

    #[inline]
    fn vram_r(&self, offset: usize) -> u8 {
        let word = self.vram[(offset >> 1) & 0x3FFF];
        if (offset & 1) == 0 { (word >> 8) as u8 } else { (word & 0xFF) as u8 }
    }

    #[inline]
    fn vram_w(&mut self, offset: usize, data: u8) {
        let idx = (offset >> 1) & 0x3FFF;
        if (offset & 1) == 0 {
            self.vram[idx] = (self.vram[idx] & 0x00FF) | (u16::from(data) << 8);
        } else {
            self.vram[idx] = (self.vram[idx] & 0xFF00) | u16::from(data);
        }
    }

    #[inline]
    fn control_r(&self, offset: usize) -> u8 {
        self.control[offset & 0x1F]
    }

    #[inline]
    fn control_w(&mut self, offset: usize, data: u8) {
        self.control[offset & 0x1F] = data;
    }
}

impl Stateful for Cus123 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"C123", 1, |io, _| {
            self.vram.state(io);
            self.control.state(io);
        });
    }
}

/// Namco System 1 shared board state accessed by all four processors.
struct S1Board {
    key_cfg: KeyConfig,
    input_mode: InputMode,
    default_dip: u8,

    // ROMs
    mainrom: Vec<u8>,
    audiocpu_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    voice_rom: Vec<u8>,

    // RAMs
    workram: Vec<u8>,        // 0x8000 bytes (virtual 0x300000..=0x307FFF)
    scratchpad: [u8; 0x800], // virtual 0x2FC000..=0x2FC7FF
    triram: [u8; 0x800],     // shared by all 4 CPUs
    soundram: [u8; 0x2000],  // audiocpu 0x8000..=0x9FFF
    nvram: [u8; 0x800],      // MCU 0xC800..=0xCFFF EEPROM
    cus30_shared_ram: [u8; 0x2C0],

    // CUS117 MMU & IRQ/reset signals
    mmu_offsets: [[u32; 8]; 2],
    subres: u8,
    subres_changed: bool,
    wdog: u8,
    main_irq_ack: bool,
    main_firq_ack: bool,
    sub_irq_ack: bool,
    sub_firq_ack: bool,
    sub_firq_assert: bool,
    sound_irq_ack: bool,
    mcu_irq_ack: bool,

    // Banking & MCU patch
    sound_bank: u8,
    mcu_bank: u8,
    mcu_patch_data: u8,

    // Protection key chip state
    key_regs: [u8; 8],
    key_quotient: u16,
    key_remainder: u16,
    key_num_hi: u16,
    rng_state: u32,

    // Video hardware
    c116: Cus116,
    c123: Cus123,
    spritegen: NamcoSpriteChip,

    // Audio hardware
    ym2151: Ym2151,
    cus30: NamcoWsg,
    dac_val: [u8; 2],
    dac_gain: [u8; 2], // 0..=3 -> (gain + 1) / 4
    dac_lp: i32,

    // Inputs & special sub-boards
    control: [u8; 2],
    coin_port: u8,
    dipsw: u8,
    extra_in: [u8; 4],
    berabohm_pressure: [u8; 4],
    paddle_pos: [f32; 2],
    strobe: u8,
    strobe_count: u8,
    input_count: u8,
    stored_input: [u8; 2],
}

impl S1Board {
    #[inline]
    fn cus30_read(&self, offset: usize) -> u8 {
        let off = offset & 0x3FF;
        if off < 0x140 {
            self.cus30.read_cus30(off as u16)
        } else {
            self.cus30_shared_ram[off - 0x140]
        }
    }

    #[inline]
    fn cus30_write(&mut self, offset: usize, data: u8) {
        let off = offset & 0x3FF;
        if off < 0x140 {
            self.cus30.write_cus30(off as u16, data);
        } else {
            self.cus30_shared_ram[off - 0x140] = data;
        }
    }

    #[inline]
    fn next_rng(&mut self) -> u8 {
        // Deterministic 32-bit xorshift PRNG for Key Type 3 RNG reads.
        let mut x = self.rng_state;
        if x == 0 {
            x = 0x1357_9BDF;
        }
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        (x & 0xFF) as u8
    }

    fn key_read(&mut self, offset: usize) -> u8 {
        match self.key_cfg {
            KeyConfig::None => 0,
            KeyConfig::Type1 { id } => {
                if offset < 3 {
                    let d = u32::from(self.key_regs[0]);
                    let n = (u32::from(self.key_regs[1]) << 8) | u32::from(self.key_regs[2]);
                    let (q, r) = match n.checked_div(d) {
                        Some(q) => (q, n % d),
                        None => (0xFFFF, 0),
                    };
                    match offset {
                        0 => r as u8,
                        1 => (q >> 8) as u8,
                        _ => (q & 0xFF) as u8,
                    }
                } else if offset == 3 {
                    id
                } else {
                    0
                }
            }
            KeyConfig::Type2 { id } => {
                self.key_num_hi = 0;
                match offset {
                    0 => (self.key_remainder >> 8) as u8,
                    1 => (self.key_remainder & 0xFF) as u8,
                    2 => (self.key_quotient >> 8) as u8,
                    3 => (self.key_quotient & 0xFF) as u8,
                    4 => id,
                    _ => 0,
                }
            }
            KeyConfig::Type3 { id, reg, rng, swap4_arg, swap4, bottom4, top4 } => {
                let op = ((offset & 0x70) >> 4) as i8;
                if op == reg {
                    return id;
                }
                if op == rng {
                    return self.next_rng();
                }
                if op == swap4 && swap4_arg >= 0 {
                    let arg = self.key_regs[swap4_arg as usize];
                    return arg.rotate_left(4);
                }
                if op == bottom4 && swap4_arg >= 0 {
                    let arg = self.key_regs[swap4_arg as usize];
                    return ((offset as u8) << 4) | (arg & 0x0F);
                }
                if op == top4 && swap4_arg >= 0 {
                    let arg = self.key_regs[swap4_arg as usize];
                    return ((offset as u8) << 4) | (arg >> 4);
                }
                0
            }
        }
    }

    fn key_write(&mut self, offset: usize, data: u8) {
        match self.key_cfg {
            KeyConfig::None => {}
            KeyConfig::Type1 { .. } => {
                if offset < 4 {
                    self.key_regs[offset] = data;
                }
            }
            KeyConfig::Type2 { .. } => {
                if offset < 5 {
                    self.key_regs[offset] = data;
                    if offset == 3 {
                        let d = (u32::from(self.key_regs[0]) << 8) | u32::from(self.key_regs[1]);
                        let n = (u32::from(self.key_num_hi) << 16)
                            | (u32::from(self.key_regs[2]) << 8)
                            | u32::from(self.key_regs[3]);
                        match n.checked_div(d) {
                            Some(q) => {
                                self.key_quotient = q as u16;
                                self.key_remainder = (n % d) as u16;
                            }
                            None => {
                                self.key_quotient = 0xFFFF;
                                self.key_remainder = 0;
                            }
                        }
                        self.key_num_hi =
                            (u16::from(self.key_regs[2]) << 8) | u16::from(self.key_regs[3]);
                    }
                }
            }
            KeyConfig::Type3 { .. } => {
                self.key_regs[(offset & 0x70) >> 4] = data;
            }
        }
    }

    #[inline]
    fn remap(&self, cpu: usize, addr: u16) -> u32 {
        self.mmu_offsets[cpu][usize::from(addr >> 13)] | u32::from(addr & 0x1FFF)
    }

    fn virtual_read(&mut self, vaddr: u32) -> u8 {
        let a = (vaddr & 0x007F_FFFF) as usize;
        match a {
            0x2E0000..=0x2E7FFF => self.c116.read(a - 0x2E0000),
            0x2F0000..=0x2F7FFF => self.c123.vram_r(a - 0x2F0000),
            0x2F8000..=0x2F9FFF => self.key_read(a - 0x2F8000),
            0x2FC000..=0x2FC7FF => self.scratchpad[a - 0x2FC000],
            0x2FC800..=0x2FCFFF => self.spritegen.read(a - 0x2FC800),
            0x2FD000..=0x2FDFFF => self.c123.control_r(a - 0x2FD000),
            0x2FE000..=0x2FEFFF => self.cus30_read(a - 0x2FE000),
            0x2FF000..=0x2FFFFF => self.triram[a & 0x7FF],
            0x300000..=0x307FFF => self.workram[a - 0x300000],
            0x400000..=0x7FFFFF => self.mainrom.get(a - 0x400000).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn virtual_write(&mut self, vaddr: u32, data: u8) {
        let a = (vaddr & 0x007F_FFFF) as usize;
        match a {
            0x2C0000..=0x2C1FFF => {} // 3DCS shutter glasses
            0x2E0000..=0x2E7FFF => self.c116.write(a - 0x2E0000, data),
            0x2F0000..=0x2F7FFF => self.c123.vram_w(a - 0x2F0000, data),
            0x2F8000..=0x2F9FFF => self.key_write(a - 0x2F8000, data),
            0x2FC000..=0x2FC7FF => self.scratchpad[a - 0x2FC000] = data,
            0x2FC800..=0x2FCFFF => self.spritegen.write(a - 0x2FC800, data),
            0x2FD000..=0x2FDFFF => self.c123.control_w(a - 0x2FD000, data),
            0x2FE000..=0x2FEFFF => self.cus30_write(a - 0x2FE000, data),
            0x2FF000..=0x2FFFFF => self.triram[a & 0x7FF] = data,
            0x300000..=0x307FFF => self.workram[a - 0x300000] = data,
            _ => {}
        }
    }

    fn c117_register_w(&mut self, cpu: usize, offset: u16, data: u8) {
        let reg = usize::from((offset >> 9) & 0x0F);
        match reg {
            0..=7 => {
                let bank = &mut self.mmu_offsets[cpu][reg];
                if (offset & 1) == 0 {
                    *bank = (*bank & 0x1FE000) | (u32::from(data & 3) * 0x200000);
                } else {
                    *bank = (*bank & 0x600000) | (u32::from(data) * 0x2000);
                }
            }
            8 if cpu == 0 => {
                let new_subres = data & 1;
                if new_subres != self.subres {
                    self.subres = new_subres;
                    self.subres_changed = true;
                    self.mcu_patch_data = 0;
                }
            }
            9 => {
                self.wdog |= 1 << cpu;
                if self.wdog == 7 || self.subres == 0 {
                    self.wdog = 0;
                }
            }
            11 => {
                if cpu == 0 {
                    self.main_irq_ack = true;
                } else {
                    self.sub_irq_ack = true;
                }
            }
            12 => {
                if cpu == 0 {
                    self.main_firq_ack = true;
                } else {
                    self.sub_firq_ack = true;
                }
            }
            13 if cpu == 0 => {
                self.sub_firq_assert = true;
            }
            14 if cpu == 0 => {
                self.mmu_offsets[1][7] = 0x600000 | (u32::from(data) * 0x2000);
            }
            _ => {}
        }
    }

    fn mcu_bankswitch_w(&mut self, mut data: u8) {
        let base = match data & 0xFC {
            0xF8 => {
                data ^= 2; // ROM 0 has A16 inverted
                0
            }
            0xF4 => 4,
            0xEC => 8,
            0xDC => 12,
            0xBC => 16,
            0x7C => 20,
            _ => 0,
        };
        self.mcu_bank = base + (data & 3);
    }

    fn dsw_r(&self, offset: u16) -> u8 {
        let nibble = if (offset & 2) != 0 { self.dipsw >> 4 } else { self.dipsw & 0x0F };
        let swapped =
            ((nibble & 1) << 3) | ((nibble & 2) << 1) | ((nibble & 4) >> 1) | ((nibble & 8) >> 3);
        0xF0 | swapped
    }

    fn mcu_control_r(&mut self, offset: usize) -> u8 {
        match self.input_mode {
            InputMode::Standard => self.control[offset & 1],
            InputMode::Quester => {
                let p0 = (self.paddle_pos[0].rem_euclid(256.0)) as u8;
                let p1 = (self.paddle_pos[1].rem_euclid(256.0)) as u8;
                if offset == 0 {
                    let ret = if (self.strobe & 0x20) == 0 {
                        (self.control[0] & 0x90) | (self.strobe & 0x40) | (p0 & 0x0F)
                    } else {
                        (self.control[0] & 0x90) | (self.strobe & 0x40) | (p1 & 0x0F)
                    };
                    self.strobe ^= 0x40;
                    ret
                } else {
                    let ret = if (self.strobe & 0x20) == 0 {
                        (self.control[1] & 0x90) | (p0 >> 4)
                    } else {
                        (self.control[1] & 0x90) | 0x20 | (p1 >> 4)
                    };
                    if (self.strobe & 0x40) == 0 {
                        self.strobe ^= 0x20;
                    }
                    ret
                }
            }
            InputMode::Berabohm => {
                if offset == 0 {
                    let inp = usize::from(self.input_count);
                    if inp == 4 { self.control[0] } else { self.berabohm_pressure[inp] }
                } else {
                    let mut res = self.control[1] & 0x8F;
                    self.strobe_count = self.strobe_count.wrapping_add(1);
                    if self.strobe_count > 4 {
                        self.strobe_count = 0;
                        self.strobe ^= 0x40;
                        if self.strobe == 0 {
                            self.input_count = (self.input_count + 1) % 5;
                        }
                    }
                    if self.input_count == 3 {
                        res |= 0x10;
                    }
                    res | self.strobe
                }
            }
            InputMode::FaceOff | InputMode::TankForce4 => {
                if offset == 0 {
                    (self.control[0] & 0x80) | self.stored_input[0]
                } else {
                    let mut res = self.control[1] & 0x80;
                    self.strobe_count = self.strobe_count.wrapping_add(1);
                    if self.strobe_count > 8 {
                        self.strobe_count = 0;
                        res |= self.input_count;
                        match self.input_count {
                            0 => {
                                self.stored_input[0] = self.extra_in[0] & 0x1F;
                                self.stored_input[1] = (self.extra_in[3] & 0x07) << 3;
                            }
                            3 => {
                                self.stored_input[0] = self.extra_in[2] & 0x1F;
                            }
                            4 => {
                                self.stored_input[0] = self.extra_in[1] & 0x1F;
                                self.stored_input[1] = self.extra_in[3] & 0x18;
                            }
                            _ => {
                                self.stored_input[0] = 0x1F;
                                self.stored_input[1] = 0x1F;
                            }
                        }
                        self.input_count = (self.input_count + 1) & 7;
                    } else {
                        res |= 0x40 | self.stored_input[1];
                    }
                    res
                }
            }
        }
    }

    fn dac_mixed_sample(&mut self) -> i16 {
        // 2x 8-bit unsigned R2R DACs with 4-step MCU gain (1..=4 / 4), mixed into mono
        // through a 3.3 kHz single-pole LPF (alpha ~= 0.35 at 48 kHz).
        let s0 = (i32::from(self.dac_val[0]) - 128) * i32::from(self.dac_gain[0] + 1) * 32;
        let s1 = (i32::from(self.dac_val[1]) - 128) * i32::from(self.dac_gain[1] + 1) * 32;
        let raw = (s0 + s1).clamp(i32::from(i16::MIN), i32::from(i16::MAX));
        self.dac_lp = (raw * 90 + self.dac_lp * 166) >> 8;
        self.dac_lp.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
    }

    fn update_inputs(&mut self, input: &FrameInput, config: &DriverConfig) {
        let mut dip = if config.dip_a != 0 { config.dip_a } else { self.default_dip };
        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            dip &= !0x01;
        }
        self.dipsw = dip;

        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let p3 = input.pads[2];
        let p4 = input.pads[3];
        let a1 = input.axes[0];
        let a2 = input.axes[1];
        let t1 = input.triggers[0];
        let t2 = input.triggers[1];
        const DEAD: i16 = 8_000;

        // COIN port (MCU P1): bit 3 = COIN2, bit 4 = COIN1, bit 5 = SERVICE2, bit 6 = SERVICE1.
        let mut coin = 0xF8u8;
        if p2.has(ArcadePad::COIN) {
            coin &= !0x08;
        }
        if p1.has(ArcadePad::COIN) {
            coin &= !0x10;
        }
        if input.service_active {
            coin &= !0x20;
        }
        if p1.has(ArcadePad::SERVICE) {
            coin &= !0x40;
        }
        self.coin_port = coin;

        let encode_std = |pad: ArcadePad, ax: [i16; 4], trig: [u8; 2]| -> u8 {
            let mut b = 0xFFu8;
            if pad.has(ArcadePad::RIGHT) || ax[0] > DEAD {
                b &= !0x01;
            }
            if pad.has(ArcadePad::LEFT) || ax[0] < -DEAD {
                b &= !0x02;
            }
            if pad.has(ArcadePad::DOWN) || ax[1] < -DEAD {
                b &= !0x04;
            }
            if pad.has(ArcadePad::UP) || ax[1] > DEAD {
                b &= !0x08;
            }
            if pad.has(ArcadePad::BTN1) || trig[1] > 128 {
                b &= !0x10;
            }
            if pad.has(ArcadePad::BTN2) || trig[0] > 128 {
                b &= !0x20;
            }
            if pad.has(ArcadePad::BTN3) {
                b &= !0x40;
            }
            if pad.has(ArcadePad::START) {
                b &= !0x80;
            }
            b
        };

        self.control[0] = encode_std(p1, a1, t1);
        self.control[1] = encode_std(p2, a2, t2);

        match self.input_mode {
            InputMode::Standard => {}
            InputMode::Quester => {
                let sens = f32::from(config.analog_sensitivity_pct.clamp(25, 300)) / 100.0;
                // Pointer delta + Left/Right analog sticks + D-pad/shoulder fallback.
                let mut d0 = input.pointer.dx * 1.5 * sens;
                if a1[0].abs() > 3_000 {
                    d0 += (f32::from(a1[0]) / 32767.0) * 6.0 * sens;
                }
                if a1[2].abs() > 3_000 {
                    d0 += (f32::from(a1[2]) / 32767.0) * 6.0 * sens;
                }
                if p1.has(ArcadePad::RIGHT) || p1.has(ArcadePad::BTN6) {
                    d0 += 3.5 * sens;
                }
                if p1.has(ArcadePad::LEFT) || p1.has(ArcadePad::BTN5) {
                    d0 -= 3.5 * sens;
                }
                self.paddle_pos[0] = (self.paddle_pos[0] + d0).rem_euclid(256.0);

                let mut d1 = 0.0f32;
                if a2[0].abs() > 3_000 {
                    d1 += (f32::from(a2[0]) / 32767.0) * 6.0 * sens;
                }
                if a2[2].abs() > 3_000 {
                    d1 += (f32::from(a2[2]) / 32767.0) * 6.0 * sens;
                }
                if p2.has(ArcadePad::RIGHT) {
                    d1 += 3.5 * sens;
                }
                if p2.has(ArcadePad::LEFT) {
                    d1 -= 3.5 * sens;
                }
                self.paddle_pos[1] = (self.paddle_pos[1] + d1).rem_euclid(256.0);

                if input.pointer.left {
                    self.control[0] &= !0x10;
                }
            }
            InputMode::Berabohm => {
                // IN0 = P1 Jump (BTN4/5/6 or L2), IN1 = P1 Punch (BTN1/2/3 or R2),
                // IN2 = P2 Jump, IN3 = P2 Punch.
                let pressure = |weak: bool, med: bool, strong: bool, trig: u8| -> u8 {
                    if trig > 16 {
                        // Map analog trigger 17..=255 -> 0x7F (light) down to 0x40 (max).
                        let norm = ((u16::from(trig) - 16) * 63) / 239;
                        (0x7F - norm as u8).clamp(0x40, 0x7F)
                    } else if strong {
                        0x40
                    } else if med {
                        0x48
                    } else if weak {
                        0x7F
                    } else {
                        0x00
                    }
                };
                self.berabohm_pressure[0] = pressure(
                    p1.has(ArcadePad::BTN4),
                    p1.has(ArcadePad::BTN5),
                    p1.has(ArcadePad::BTN6),
                    t1[0],
                );
                self.berabohm_pressure[1] = pressure(
                    p1.has(ArcadePad::BTN1),
                    p1.has(ArcadePad::BTN2),
                    p1.has(ArcadePad::BTN3),
                    t1[1],
                );
                self.berabohm_pressure[2] = pressure(
                    p2.has(ArcadePad::BTN4),
                    p2.has(ArcadePad::BTN5),
                    p2.has(ArcadePad::BTN6),
                    t2[0],
                );
                self.berabohm_pressure[3] = pressure(
                    p2.has(ArcadePad::BTN1),
                    p2.has(ArcadePad::BTN2),
                    p2.has(ArcadePad::BTN3),
                    t2[1],
                );
            }
            InputMode::FaceOff => {
                let pack_stick = |r: bool, l: bool, d: bool, u: bool, btn: bool| -> u8 {
                    let mut v = 0xFFu8;
                    if r {
                        v &= !0x01;
                    }
                    if l {
                        v &= !0x02;
                    }
                    if d {
                        v &= !0x04;
                    }
                    if u {
                        v &= !0x08;
                    }
                    if btn {
                        v &= !0x10;
                    }
                    v
                };
                self.extra_in[0] = pack_stick(
                    p1.has(ArcadePad::RIGHT) || a1[0] > DEAD,
                    p1.has(ArcadePad::LEFT) || a1[0] < -DEAD,
                    p1.has(ArcadePad::DOWN) || a1[1] < -DEAD,
                    p1.has(ArcadePad::UP) || a1[1] > DEAD,
                    p1.has(ArcadePad::BTN1) || t1[1] > 128,
                );
                self.extra_in[1] = pack_stick(
                    a1[2] > DEAD || p3.has(ArcadePad::RIGHT),
                    a1[2] < -DEAD || p3.has(ArcadePad::LEFT),
                    a1[3] < -DEAD || p3.has(ArcadePad::DOWN),
                    a1[3] > DEAD || p3.has(ArcadePad::UP),
                    p1.has(ArcadePad::BTN2) || t1[0] > 128 || p3.has(ArcadePad::BTN1),
                );
                self.extra_in[2] = pack_stick(
                    p2.has(ArcadePad::RIGHT) || a2[0] > DEAD,
                    p2.has(ArcadePad::LEFT) || a2[0] < -DEAD,
                    p2.has(ArcadePad::DOWN) || a2[1] < -DEAD,
                    p2.has(ArcadePad::UP) || a2[1] > DEAD,
                    p2.has(ArcadePad::BTN1) || t2[1] > 128,
                );
                self.extra_in[3] = pack_stick(
                    a2[2] > DEAD || p4.has(ArcadePad::RIGHT),
                    a2[2] < -DEAD || p4.has(ArcadePad::LEFT),
                    a2[3] < -DEAD || p4.has(ArcadePad::DOWN),
                    a2[3] > DEAD || p4.has(ArcadePad::UP),
                    p2.has(ArcadePad::BTN2) || t2[0] > 128 || p4.has(ArcadePad::BTN1),
                );
            }
            InputMode::TankForce4 => {
                let pack_4p = |pad: ArcadePad, ax: [i16; 4], trig: [u8; 2]| -> u8 {
                    let mut v = 0xFFu8;
                    if pad.has(ArcadePad::RIGHT) || ax[0] > DEAD {
                        v &= !0x01;
                    }
                    if pad.has(ArcadePad::LEFT) || ax[0] < -DEAD {
                        v &= !0x02;
                    }
                    if pad.has(ArcadePad::DOWN) || ax[1] < -DEAD {
                        v &= !0x04;
                    }
                    if pad.has(ArcadePad::UP) || ax[1] > DEAD {
                        v &= !0x08;
                    }
                    if pad.has(ArcadePad::BTN1) || pad.has(ArcadePad::START) || trig[1] > 128 {
                        v &= !0x10;
                    }
                    v
                };
                self.extra_in[0] = pack_4p(p1, a1, t1);
                self.extra_in[1] = pack_4p(p3, input.axes[2], input.triggers[2]);
                self.extra_in[2] = pack_4p(p2, a2, t2);
                self.extra_in[3] = pack_4p(p4, input.axes[3], input.triggers[3]);
                self.control[0] = if p3.has(ArcadePad::COIN) { 0x7F } else { 0xFF };
                self.control[1] = if p4.has(ArcadePad::COIN) { 0x7F } else { 0xFF };
            }
        }
    }
}

struct MainSubBus<'a> {
    board: &'a mut S1Board,
    cpu: usize,
}

impl M6809Bus for MainSubBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let vaddr = self.board.remap(self.cpu, addr);
        self.board.virtual_read(vaddr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        if addr < 0xE000 {
            let vaddr = self.board.remap(self.cpu, addr);
            self.board.virtual_write(vaddr, val);
        } else {
            self.board.c117_register_w(self.cpu, addr, val);
        }
    }
}

struct SoundBus<'a>(&'a mut S1Board);

impl M6809Bus for SoundBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x3FFF => {
                let base = usize::from(self.0.sound_bank & 7) * 0x4000;
                self.0.audiocpu_rom.get(base + a).copied().unwrap_or(0xFF)
            }
            0x4000..=0x4001 => self.0.ym2151.read_status(),
            0x5000..=0x5FFF => self.0.cus30_read(a - 0x5000),
            0x7000..=0x7FFF => self.0.triram[a & 0x7FF],
            0x8000..=0x9FFF => self.0.soundram[a - 0x8000],
            0xA000 => 0xFF,
            0xC000..=0xFFFF => self.0.audiocpu_rom.get(a - 0xC000).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x4000..=0x4001 => self.0.ym2151.write_port((addr & 1) as u8, val),
            0x5000..=0x5FFF => self.0.cus30_write(a - 0x5000, val),
            0x7000..=0x7FFF => self.0.triram[a & 0x7FF] = val,
            0x8000..=0x9FFF => self.0.soundram[a - 0x8000] = val,
            0xC000..=0xCFFF => self.0.sound_bank = (val & 0x70) >> 4,
            0xD000..=0xDFFF => {
                self.0.wdog |= 4;
                if self.0.wdog == 7 || self.0.subres == 0 {
                    self.0.wdog = 0;
                }
            }
            0xE000..=0xEFFF => self.0.sound_irq_ack = true,
            _ => {}
        }
    }
}

struct McuBus<'a>(&'a mut S1Board);

impl M6800Bus for McuBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x1000..=0x1003 => self.0.dsw_r(addr - 0x1000),
            0x1400..=0x1401 => self.0.mcu_control_r(a - 0x1400),
            0x4000..=0xBFFF => {
                let base = usize::from(self.0.mcu_bank) * 0x8000;
                self.0.voice_rom.get(base + (a - 0x4000)).copied().unwrap_or(0xFF)
            }
            0xC000..=0xC7FF => self.0.triram[a - 0xC000],
            0xC800..=0xCFFF => self.0.nvram[a - 0xC800],
            0xF000..=0xFFFF => self.0.mcu_rom.get(a - 0xF000).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0xC000 => {
                // Hardware quirk documented in MAME namcos1_m.cpp::mcu_patch_w:
                // preserve the 0xA6 ready signature once written by the MCU.
                if self.0.mcu_patch_data != 0xA6 {
                    self.0.mcu_patch_data = val;
                    self.0.triram[0] = val;
                }
            }
            0xC001..=0xC7FF => self.0.triram[a - 0xC000] = val,
            0xC800..=0xCFFF => self.0.nvram[a - 0xC800] = val,
            0xD000..=0xD3FF => self.0.dac_val[0] = val,
            0xD400..=0xD7FF => self.0.dac_val[1] = val,
            0xD800..=0xDBFF => self.0.mcu_bankswitch_w(val),
            0xF000..=0xFFFF => self.0.mcu_irq_ack = true,
            _ => {}
        }
    }

    fn read_port(&mut self, port: u8) -> u8 {
        match port {
            1 => self.0.coin_port,
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, val: u8) {
        if port == 2 {
            self.0.dac_gain[0] = (((val >> 2) & 1) << 1) | (val & 1);
            self.0.dac_gain[1] = (((val >> 4) & 1) << 1) | ((val >> 3) & 1);
        }
    }
}

/// Namco System 1 (`namcos1`) arcade board driver.
pub struct NamcoS1Driver {
    desc: &'static RomSetDesc,
    config: DriverConfig,

    maincpu: M6809Cpu,
    subcpu: M6809Cpu,
    audiocpu: M6809Cpu,
    mcu: M6800Cpu,
    board: S1Board,

    // Graphics ROMs
    tile_rom: Vec<u8>,
    tile_mask_rom: Vec<u8>,
    sprites: Vec<u8>,
    sprite_count: usize,

    // Sync & audio state
    main_debt: i32,
    sub_debt: i32,
    audio_debt: i32,
    mcu_debt: i32,
    ym_accum: u64,
    cus30_accum: u32,
    dac_accum: u32,
    audio_phase_accum: f64,

    // Scratch buffers
    ym_stereo_buf: Vec<i16>,
    cus30_stereo_buf: Vec<i16>,
    dac_mono_buf: Vec<i16>,
    mixer: AudioMixer,
    pen_buf: Vec<u16>,
    pri_buf: Vec<u8>,
    framebuffer: Vec<u8>,
}

impl NamcoS1Driver {
    /// Instantiates a Namco System 1 driver from a validated ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let mut mainrom = rom_set.require_region("mainrom")?.to_vec();
        // PRG7 (0x380000..0x400000) has address line A16 inverted on the PCB.
        if mainrom.len() >= 0x400000 {
            for i in 0x380000..0x400000usize {
                if (i & 0x010000) == 0 {
                    mainrom.swap(i, i + 0x010000);
                }
            }
        }

        let audiocpu_rom = rom_set.require_region("audiocpu")?.to_vec();
        let mcu_rom = rom_set.require_region("mcu")?.to_vec();
        let voice_rom = rom_set.require_region("voice")?.to_vec();
        let tile_mask_rom = rom_set.require_region("c123tmap:mask")?.to_vec();
        let tile_rom = rom_set.require_region("c123tmap")?.to_vec();
        let sprites_raw = rom_set.require_region("sprite")?;
        let (sprites, sprite_count) = decode_namco_sprites(sprites_raw);

        let (key_cfg, input_mode, default_dip) = game_hardware_config(rom_set.desc.shortname);

        let board = S1Board {
            key_cfg,
            input_mode,
            default_dip,
            mainrom,
            audiocpu_rom,
            mcu_rom,
            voice_rom,
            workram: vec![0; 0x8000],
            scratchpad: [0; 0x800],
            triram: [0; 0x800],
            soundram: [0; 0x2000],
            nvram: [0; 0x800],
            cus30_shared_ram: [0; 0x2C0],
            mmu_offsets: [[0; 8]; 2],
            subres: 0,
            subres_changed: false,
            wdog: 0,
            main_irq_ack: false,
            main_firq_ack: false,
            sub_irq_ack: false,
            sub_firq_ack: false,
            sub_firq_assert: false,
            sound_irq_ack: false,
            mcu_irq_ack: false,
            sound_bank: 0,
            mcu_bank: 0,
            mcu_patch_data: 0,
            key_regs: [0; 8],
            key_quotient: 0,
            key_remainder: 0,
            key_num_hi: 0,
            rng_state: 0x1357_9BDF,
            c116: Cus116::new(),
            c123: Cus123::new(),
            spritegen: NamcoSpriteChip::new(),
            ym2151: Ym2151::new(),
            cus30: NamcoWsg::new_cus30(),
            dac_val: [0x80; 2],
            dac_gain: [3; 2],
            dac_lp: 0,
            control: [0xFF; 2],
            coin_port: 0xF8,
            dipsw: default_dip,
            extra_in: [0xFF; 4],
            berabohm_pressure: [0; 4],
            paddle_pos: [0.0; 2],
            strobe: 0,
            strobe_count: 0,
            input_count: 0,
            stored_input: [0; 2],
        };

        let mut driver = Self {
            desc: rom_set.desc,
            config: *config,
            maincpu: M6809Cpu::new(),
            subcpu: M6809Cpu::new(),
            audiocpu: M6809Cpu::new(),
            mcu: M6800Cpu::new(M6800Variant::Hd63701),
            board,
            tile_rom,
            tile_mask_rom,
            sprites,
            sprite_count,
            main_debt: 0,
            sub_debt: 0,
            audio_debt: 0,
            mcu_debt: 0,
            ym_accum: 0,
            cus30_accum: 0,
            dac_accum: 0,
            audio_phase_accum: 0.0,
            ym_stereo_buf: Vec::with_capacity(2048),
            cus30_stereo_buf: Vec::with_capacity(512),
            dac_mono_buf: Vec::with_capacity(1024),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            pen_buf: vec![BLACK_PEN; SCREEN_PIXELS],
            pri_buf: vec![0; SCREEN_PIXELS],
            framebuffer: vec![0; SCREEN_PIXELS * 4],
        };
        // Default NVRAM shipped with the set (MAME: mmaze.nv avoids TEST PROGRAM INITIALIZE ERROR).
        if let Some(nv) = rom_set.region("nvram") {
            driver.load_nvram(nv);
        }
        driver.reset();
        Ok(driver)
    }

    fn reset_sub_processors(&mut self) {
        self.sub_debt = 0;
        self.audio_debt = 0;
        self.mcu_debt = 0;
        self.board.sub_irq_ack = false;
        self.board.sub_firq_ack = false;
        self.board.sub_firq_assert = false;
        self.board.sound_irq_ack = false;
        self.board.mcu_irq_ack = false;
        {
            let mut bus = MainSubBus { board: &mut self.board, cpu: 1 };
            self.subcpu.reset(&mut bus);
        }
        {
            let mut bus = SoundBus(&mut self.board);
            self.audiocpu.reset(&mut bus);
        }
        {
            let mut bus = McuBus(&mut self.board);
            self.mcu.reset(&mut bus);
        }
        self.subcpu.set_irq(false);
        self.subcpu.set_firq(false);
        self.audiocpu.set_irq(false);
        self.audiocpu.set_firq(self.board.ym2151.irq());
        self.mcu.set_irq(false);
    }

    fn step_quantum(&mut self, cycles: u32, render_audio: bool) {
        // 1. Main CPU always runs.
        self.main_debt += cycles as i32;
        while self.main_debt > 0 {
            let mut bus = MainSubBus { board: &mut self.board, cpu: 0 };
            let used = self.maincpu.step(&mut bus);
            self.main_debt -= used as i32;
            if self.board.main_irq_ack {
                self.board.main_irq_ack = false;
                self.maincpu.set_irq(false);
            }
            if self.board.main_firq_ack {
                self.board.main_firq_ack = false;
                self.maincpu.set_firq(false);
            }
            if self.board.sub_firq_assert {
                self.board.sub_firq_assert = false;
                self.subcpu.set_firq(true);
            }
            if self.board.subres_changed {
                self.board.subres_changed = false;
                if self.board.subres != 0 {
                    self.reset_sub_processors();
                }
            }
        }

        // 2. Sub CPU, Sound CPU, and MCU run when CUS117 SUBRES is released (1).
        if self.board.subres != 0 {
            self.sub_debt += cycles as i32;
            while self.sub_debt > 0 {
                let mut bus = MainSubBus { board: &mut self.board, cpu: 1 };
                let used = self.subcpu.step(&mut bus);
                self.sub_debt -= used as i32;
                if self.board.sub_irq_ack {
                    self.board.sub_irq_ack = false;
                    self.subcpu.set_irq(false);
                }
                if self.board.sub_firq_ack {
                    self.board.sub_firq_ack = false;
                    self.subcpu.set_firq(false);
                }
            }

            self.audio_debt += cycles as i32;
            while self.audio_debt > 0 {
                let mut bus = SoundBus(&mut self.board);
                let used = self.audiocpu.step(&mut bus);
                self.audio_debt -= used as i32;
                if self.board.sound_irq_ack {
                    self.board.sound_irq_ack = false;
                    self.audiocpu.set_irq(false);
                }
                self.audiocpu.set_firq(self.board.ym2151.irq());
            }

            self.mcu_debt += cycles as i32;
            while self.mcu_debt > 0 {
                let mut bus = McuBus(&mut self.board);
                let used = self.mcu.step(&mut bus);
                self.mcu_debt -= used as i32;
                if self.board.mcu_irq_ack {
                    self.board.mcu_irq_ack = false;
                    self.mcu.set_irq(false);
                }
            }
        }

        // 3. YM2151 at native 3.579545 MHz / 64 stereo rate.
        self.ym_accum += u64::from(cycles) * YM_CLOCK_HZ;
        while self.ym_accum >= YM_DENOM {
            self.ym_accum -= YM_DENOM;
            let (l, r) = self.board.ym2151.step_sample();
            if self.board.subres != 0 {
                self.audiocpu.set_firq(self.board.ym2151.irq());
            }
            if render_audio {
                self.ym_stereo_buf.push(l);
                self.ym_stereo_buf.push(r);
            }
        }

        // 4. CUS30 stereo WSG at 12 kHz (1 tick per 128 E-cycles).
        self.cus30_accum += cycles;
        while self.cus30_accum >= 128 {
            self.cus30_accum -= 128;
            let (l, r) = self.board.cus30.tick_stereo();
            if render_audio {
                let sl = (l * 28).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
                let sr = (r * 28).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
                self.cus30_stereo_buf.push(sl);
                self.cus30_stereo_buf.push(sr);
            }
        }

        // 5. Dual 8-bit R2R DAC sampled at 48 kHz (1 sample per 32 E-cycles).
        self.dac_accum += cycles;
        while self.dac_accum >= 32 {
            self.dac_accum -= 32;
            let s = self.board.dac_mixed_sample();
            if render_audio {
                self.dac_mono_buf.push(s);
            }
        }
    }

    fn draw_tilemap_layer(&mut self, layer: usize, priority: u8, clip: ClipRect) {
        let ctrl_pri = self.board.c123.control[0x10 + layer];
        if (ctrl_pri & 0x08) != 0 || (ctrl_pri & 0x07) != priority {
            return;
        }
        let pal_base = 0x0800 + (usize::from(self.board.c123.control[0x18 + layer] & 0x07) << 8);
        let flip = self.board.spritegen.flip_screen;
        let tile_rom_len = self.tile_rom.len();
        let mask_rom_len = self.tile_mask_rom.len();
        if tile_rom_len < 64 || mask_rom_len < 8 {
            return;
        }

        if layer < 4 {
            const ADJ: [i32; 4] = [4, 2, 1, 0];
            let dx = VIS_MIN_X - (44 + ADJ[layer]);
            let dx_flipped = VIS_MIN_X + 288 + (44 + ADJ[layer]);
            let dy = VIS_MIN_Y - 24;
            let dy_flipped = VIS_MIN_Y + 224 + 24;
            let offs = layer * 4;
            let raw_sx = i32::from(u16::from_be_bytes([
                self.board.c123.control[offs],
                self.board.c123.control[offs + 1],
            ]));
            let raw_sy = i32::from(u16::from_be_bytes([
                self.board.c123.control[offs + 2],
                self.board.c123.control[offs + 3],
            ]));
            let map_h: i32 = if layer == 3 { 256 } else { 512 };
            let vram_base = layer * 0x1000;

            for py in clip.min_y..=clip.max_y {
                let screen_y = py + VIS_MIN_Y;
                let map_y = if !flip {
                    (screen_y + raw_sy - dy).rem_euclid(map_h) as usize
                } else {
                    (Y_EXTENT - 1 - screen_y - dy_flipped - raw_sy).rem_euclid(map_h) as usize
                };
                let tile_row = (map_y >> 3) * 64;
                let fine_y = map_y & 7;
                let dst_row = (py as usize) * SCREEN_WIDTH;

                for px in clip.min_x..=clip.max_x {
                    let screen_x = px + VIS_MIN_X;
                    let map_x = if !flip {
                        (screen_x + raw_sx - dx).rem_euclid(512) as usize
                    } else {
                        (X_EXTENT - 1 - screen_x - dx_flipped - raw_sx).rem_euclid(512) as usize
                    };
                    let tile_col = map_x >> 3;
                    let fine_x = map_x & 7;
                    let code =
                        usize::from(self.board.c123.vram[vram_base + tile_row + tile_col] & 0x3FFF);
                    let mask_off = code * 8 + fine_y;
                    if mask_off >= mask_rom_len {
                        continue;
                    }
                    if (self.tile_mask_rom[mask_off] & (0x80 >> fine_x)) == 0 {
                        continue;
                    }
                    let pix_off = code * 64 + fine_y * 8 + fine_x;
                    if pix_off >= tile_rom_len {
                        continue;
                    }
                    let pen = usize::from(self.tile_rom[pix_off]);
                    let dst_idx = dst_row + (px as usize);
                    self.pen_buf[dst_idx] = (pal_base + pen) as u16;
                    self.pri_buf[dst_idx] = priority;
                }
            }
        } else {
            // Fixed 36x28 layers 4 (0x3808) and 5 (0x3C08).
            let vram_base = if layer == 4 { 0x3808 } else { 0x3C08 };
            for py in clip.min_y..=clip.max_y {
                let map_y = if !flip { py as usize } else { (SCREEN_HEIGHT - 1) - (py as usize) };
                let tile_row = (map_y >> 3) * 36;
                let fine_y = map_y & 7;
                let dst_row = (py as usize) * SCREEN_WIDTH;

                for px in clip.min_x..=clip.max_x {
                    let map_x =
                        if !flip { px as usize } else { (SCREEN_WIDTH - 1) - (px as usize) };
                    let tile_col = map_x >> 3;
                    let fine_x = map_x & 7;
                    let code =
                        usize::from(self.board.c123.vram[vram_base + tile_row + tile_col] & 0x3FFF);
                    let mask_off = code * 8 + fine_y;
                    if mask_off >= mask_rom_len {
                        continue;
                    }
                    if (self.tile_mask_rom[mask_off] & (0x80 >> fine_x)) == 0 {
                        continue;
                    }
                    let pix_off = code * 64 + fine_y * 8 + fine_x;
                    if pix_off >= tile_rom_len {
                        continue;
                    }
                    let pen = usize::from(self.tile_rom[pix_off]);
                    let dst_idx = dst_row + (px as usize);
                    self.pen_buf[dst_idx] = (pal_base + pen) as u16;
                    self.pri_buf[dst_idx] = priority;
                }
            }
        }
    }

    fn render_frame(&mut self) {
        self.pen_buf.fill(BLACK_PEN);
        let clip = self.board.c116.clip_rect();
        if !clip.is_empty() {
            self.pri_buf.fill(0);
            for pri in 0..8u8 {
                for layer in 0..6usize {
                    self.draw_tilemap_layer(layer, pri, clip);
                }
            }

            self.board.spritegen.draw_sprites(
                &self.sprites,
                self.sprite_count,
                VIS_MIN_X,
                VIS_MIN_Y,
                clip,
                0,
                true,
                &mut self.pen_buf,
                &mut self.pri_buf,
                |code, bank| (code & 0xFF) + (bank << 8),
            );
        }

        for (i, &pen) in self.pen_buf.iter().enumerate() {
            let rgba = if pen >= 0x2000 {
                0xFF00_0000u32.to_le_bytes()
            } else {
                self.board.c116.rgba[usize::from(pen)].to_le_bytes()
            };
            let o = i * 4;
            self.framebuffer[o..o + 4].copy_from_slice(&rgba);
        }
    }
}

impl ArcadeDriver for NamcoS1Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Namco System 1 (3x MC6809E + HD63701V0, CUS117/116/123 + Sprites, YM2151 + CUS30 + 2x DAC)"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.update_inputs(input, &self.config);
        self.ym_stereo_buf.clear();
        self.cus30_stereo_buf.clear();
        self.dac_mono_buf.clear();

        let speed_pct = self.config.cpu_speed_percent.clamp(25, 400);
        let line_cycles = ((CYCLES_PER_LINE * speed_pct) / 100).max(QUANTUM_CYCLES);

        for line in 0..TOTAL_SCANLINES {
            if line == VBLANK_END_LINE && self.board.subres != 0 {
                // VBLANK falling edge: audiocpu + MCU IRQs (staggered from main/sub for splatter).
                self.audiocpu.set_irq(true);
                self.mcu.set_irq(true);
            }
            if line == VBLANK_START_LINE {
                // VBLANK rising edge: copy sprites + assert main/sub CPU IRQs.
                self.board.spritegen.copy_sprites_on_vblank();
                self.maincpu.set_irq(true);
                if self.board.subres != 0 {
                    self.subcpu.set_irq(true);
                }
            }

            let mut rem = line_cycles;
            while rem > 0 {
                let chunk = rem.min(QUANTUM_CYCLES);
                self.step_quantum(chunk, render_audio);
                rem -= chunk;
            }
        }

        if render_video {
            self.render_frame();
        }

        self.audio_phase_accum += f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ;
        let stereo_frames = self.audio_phase_accum as usize;
        self.audio_phase_accum -= stereo_frames as f64;

        self.mixer.begin_frame(stereo_frames);
        if render_audio {
            self.mixer.mix_resampled_stereo(&self.ym_stereo_buf, route(0.50, YM2151));
            self.mixer.mix_resampled_stereo(&self.cus30_stereo_buf, route(0.50, NAMCO_15XX));
            self.mixer.mix_resampled_mono(&self.dac_mono_buf, 256);
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.board.workram.fill(0);
        self.board.scratchpad.fill(0);
        self.board.triram.fill(0);
        self.board.soundram.fill(0);
        self.board.cus30_shared_ram.fill(0);

        // CUS117 power-on bank defaults (c117.cpp::device_reset).
        self.board.mmu_offsets = [[0; 8]; 2];
        self.board.mmu_offsets[0][0] = 0x0180 * 0x2000;
        self.board.mmu_offsets[0][1] = 0x0180 * 0x2000;
        self.board.mmu_offsets[0][7] = 0x03FF * 0x2000;
        self.board.mmu_offsets[1][0] = 0x0180 * 0x2000;
        self.board.mmu_offsets[1][7] = 0x03FF * 0x2000;

        self.board.subres = 0;
        self.board.subres_changed = false;
        self.board.wdog = 0;
        self.board.main_irq_ack = false;
        self.board.main_firq_ack = false;
        self.board.sub_irq_ack = false;
        self.board.sub_firq_ack = false;
        self.board.sub_firq_assert = false;
        self.board.sound_irq_ack = false;
        self.board.mcu_irq_ack = false;
        self.board.sound_bank = 0;
        self.board.mcu_bank = 0;
        self.board.mcu_patch_data = 0;

        self.board.key_regs = [0; 8];
        self.board.key_quotient = 0;
        self.board.key_remainder = 0;
        self.board.key_num_hi = 0;
        self.board.rng_state = 0x1357_9BDF;

        self.board.c116.reset();
        self.board.c123.reset();
        self.board.spritegen.reset();
        self.board.ym2151.reset();
        self.board.cus30.reset(true);
        self.board.dac_val = [0x80; 2];
        self.board.dac_gain = [3; 2];
        self.board.dac_lp = 0;
        self.board.strobe = 0;
        self.board.strobe_count = 0;
        self.board.input_count = 0;
        self.board.stored_input = [0; 2];

        self.main_debt = 0;
        self.sub_debt = 0;
        self.audio_debt = 0;
        self.mcu_debt = 0;
        self.ym_accum = 0;
        self.cus30_accum = 0;
        self.dac_accum = 0;
        self.audio_phase_accum = 0.0;
        self.mixer.reset();

        {
            let mut bus = MainSubBus { board: &mut self.board, cpu: 0 };
            self.maincpu.reset(&mut bus);
        }
        self.maincpu.set_irq(false);
        self.maincpu.set_firq(false);
        self.reset_sub_processors();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: SCREEN_WIDTH as u32,
            height: SCREEN_HEIGHT as u32,
            rgba: &self.framebuffer,
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.board.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(self.board.nvram.len());
        self.board.nvram[..n].copy_from_slice(&data[..n]);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"NS01", 1, |io, _| {
            self.maincpu.state(io);
            self.subcpu.state(io);
            self.audiocpu.state(io);
            self.mcu.state(io);

            self.board.workram.state(io);
            self.board.scratchpad.state(io);
            self.board.triram.state(io);
            self.board.soundram.state(io);
            self.board.nvram.state(io);
            self.board.cus30_shared_ram.state(io);

            self.board.mmu_offsets[0].state(io);
            self.board.mmu_offsets[1].state(io);
            self.board.subres.state(io);
            self.board.subres_changed.state(io);
            self.board.wdog.state(io);
            self.board.main_irq_ack.state(io);
            self.board.main_firq_ack.state(io);
            self.board.sub_irq_ack.state(io);
            self.board.sub_firq_ack.state(io);
            self.board.sub_firq_assert.state(io);
            self.board.sound_irq_ack.state(io);
            self.board.mcu_irq_ack.state(io);

            self.board.sound_bank.state(io);
            self.board.mcu_bank.state(io);
            self.board.mcu_patch_data.state(io);

            self.board.key_regs.state(io);
            self.board.key_quotient.state(io);
            self.board.key_remainder.state(io);
            self.board.key_num_hi.state(io);
            self.board.rng_state.state(io);

            self.board.c116.state(io);
            self.board.c123.state(io);
            self.board.spritegen.state(io);
            self.board.ym2151.state(io);
            self.board.cus30.state(io);
            self.board.dac_val.state(io);
            self.board.dac_gain.state(io);
            self.board.dac_lp.state(io);

            self.board.paddle_pos[0].state(io);
            self.board.paddle_pos[1].state(io);
            self.board.strobe.state(io);
            self.board.strobe_count.state(io);
            self.board.input_count.state(io);
            self.board.stored_input.state(io);

            self.main_debt.state(io);
            self.sub_debt.state(io);
            self.audio_debt.state(io);
            self.mcu_debt.state(io);
            self.ym_accum.state(io);
            self.cus30_accum.state(io);
            self.dac_accum.state(io);
            self.audio_phase_accum.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.workram)
    }
}

/// Factory constructor registered in [`crate::registry`].
///
/// # Errors
/// Returns an error if the ROM set cannot be instantiated on Namco System 1 hardware.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(NamcoS1Driver::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use super::super::namcos1_roms;
    use super::*;

    #[test]
    fn namcos1_manifest_contains_all_20_parents_and_20_clones() {
        assert_eq!(namcos1_roms::ALL_SETS.len(), 40);
        let parents = namcos1_roms::ALL_SETS.iter().filter(|d| d.parent.is_none()).count();
        let clones = namcos1_roms::ALL_SETS.iter().filter(|d| d.parent.is_some()).count();
        assert_eq!(parents, 20);
        assert_eq!(clones, 20);
    }

    #[test]
    fn namcos1_all_rom_entries_fit_within_declared_regions_and_have_unique_shortnames() {
        let mut names = std::collections::BTreeSet::new();
        for desc in namcos1_roms::ALL_SETS {
            assert!(names.insert(desc.shortname), "duplicate shortname {}", desc.shortname);
            assert_eq!(desc.driver_id, DRIVER_ID);
            for reg in desc.regions {
                for entry in reg.entries {
                    let end = entry.offset + entry.size;
                    assert!(
                        end <= reg.total_size,
                        "{}/{}/{} overflows {:#X} > {:#X}",
                        desc.shortname,
                        reg.name,
                        entry.name,
                        end,
                        reg.total_size
                    );
                }
            }
        }
    }

    #[test]
    fn namcos1_synthetic_board_runs_and_savestate_roundtrips_deterministically() {
        use cab_rom::{
            EmptyRomSource, RomEntry, RomFlags, RomRegionDesc, ScreenSpec, build_stored_zip,
            load_rom_set,
        };

        let mut mainrom = vec![0x12u8; 0x400000];
        // Note: PRG7 A16 is inverted at load time, so write vectors in both halves of 0x3E0000..0x400000.
        for base in [0x3E0000usize, 0x3F0000usize] {
            mainrom[base + 0xFFFE] = 0xE0;
            mainrom[base + 0xFFFF] = 0x00;
            mainrom[base + 0xE000] = 0x20; // BRA -2
            mainrom[base + 0xE001] = 0xFE;
        }
        let mut audiorom = vec![0x12u8; 0x20000];
        audiorom[0x3FFE] = 0xC0;
        audiorom[0x3FFF] = 0x00;
        audiorom[0x0000] = 0x20;
        audiorom[0x0001] = 0xFE;

        let mut mcu_rom = vec![0x01u8; 0x1000];
        mcu_rom[0x0FFE] = 0xF0;
        mcu_rom[0x0FFF] = 0x00;
        mcu_rom[0x0000] = 0x20;
        mcu_rom[0x0001] = 0xFE;

        let voice = vec![0u8; 0x8000];
        let mask = vec![0u8; 0x100];
        let chr = vec![0u8; 0x400];
        let spr = vec![0xFFu8; 0x200];

        static TEST_REGIONS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "mainrom",
                total_size: 0x400000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "main.bin",
                    size: 0x400000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x20000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "snd.bin",
                    size: 0x20000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "mcu",
                total_size: 0x1000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "mcu.bin",
                    size: 0x1000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "voice",
                total_size: 0x8000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "voi.bin",
                    size: 0x8000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "c123tmap:mask",
                total_size: 0x100,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "mask.bin",
                    size: 0x100,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "c123tmap",
                total_size: 0x400,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "chr.bin",
                    size: 0x400,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "sprite",
                total_size: 0x200,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "spr.bin",
                    size: 0x200,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
        ];
        static TEST_DESC: RomSetDesc = RomSetDesc {
            shortname: "splatter",
            parent: None,
            bios: None,
            description: "Synthetic S1",
            year: "1988",
            manufacturer: "Namco",
            driver_id: DRIVER_ID,
            screen: ScreenSpec {
                width: 288,
                height: 224,
                refresh_hz: REFRESH_HZ,
                orientation: cab_rom::Orientation::Rotate180,
            },
            players: 2,
            buttons: 3,
            uses_pointer: false,
            uses_analog: false,
            regions: TEST_REGIONS,
        };

        let zip = build_stored_zip(&[
            ("main.bin", &mainrom),
            ("snd.bin", &audiorom),
            ("mcu.bin", &mcu_rom),
            ("voi.bin", &voice),
            ("mask.bin", &mask),
            ("chr.bin", &chr),
            ("spr.bin", &spr),
        ]);
        let loaded = load_rom_set(&TEST_DESC, &zip, &EmptyRomSource).unwrap();
        let mut drv = NamcoS1Driver::new(&loaded, &DriverConfig::default()).unwrap();
        let input = FrameInput::default();
        for _ in 0..4 {
            drv.step_frame(&input, true, true);
        }
        let mut save_io = StateIo::save();
        drv.state(&mut save_io);
        assert!(save_io.failed().is_none());
        let snap = save_io.into_bytes();
        for _ in 0..4 {
            drv.step_frame(&input, true, true);
        }
        let video_a = drv.video_frame().rgba.to_vec();
        let audio_a = drv.audio_samples().to_vec();

        let mut load_io = StateIo::load(snap);
        drv.state(&mut load_io);
        assert!(load_io.failed().is_none());
        for _ in 0..4 {
            drv.step_frame(&input, true, true);
        }
        assert_eq!(video_a, drv.video_frame().rgba);
        assert_eq!(audio_a, drv.audio_samples());
    }

    #[test]
    fn namcos1_key_chips_compute_division_and_nibble_transforms_accurately() {
        let make_board = |key_cfg: KeyConfig| S1Board {
            key_cfg,
            input_mode: InputMode::Standard,
            default_dip: 0xFF,
            mainrom: Vec::new(),
            audiocpu_rom: Vec::new(),
            mcu_rom: Vec::new(),
            voice_rom: Vec::new(),
            workram: Vec::new(),
            scratchpad: [0; 0x800],
            triram: [0; 0x800],
            soundram: [0; 0x2000],
            nvram: [0; 0x800],
            cus30_shared_ram: [0; 0x2C0],
            mmu_offsets: [[0; 8]; 2],
            subres: 0,
            subres_changed: false,
            wdog: 0,
            main_irq_ack: false,
            main_firq_ack: false,
            sub_irq_ack: false,
            sub_firq_ack: false,
            sub_firq_assert: false,
            sound_irq_ack: false,
            mcu_irq_ack: false,
            sound_bank: 0,
            mcu_bank: 0,
            mcu_patch_data: 0,
            key_regs: [0; 8],
            key_quotient: 0,
            key_remainder: 0,
            key_num_hi: 0,
            rng_state: 0x1357_9BDF,
            c116: Cus116::new(),
            c123: Cus123::new(),
            spritegen: NamcoSpriteChip::new(),
            ym2151: Ym2151::new(),
            cus30: NamcoWsg::new_cus30(),
            dac_val: [0x80; 2],
            dac_gain: [3; 2],
            dac_lp: 0,
            control: [0xFF; 2],
            coin_port: 0xF8,
            dipsw: 0xFF,
            extra_in: [0xFF; 4],
            berabohm_pressure: [0; 4],
            paddle_pos: [0.0; 2],
            strobe: 0,
            strobe_count: 0,
            input_count: 0,
            stored_input: [0; 2],
        };

        // Type 1: 16/8 division (0x0A95 / 0x12 = 0x0096 rem 0x09)
        let mut b1 = make_board(KeyConfig::Type1 { id: 0x36 });
        b1.key_write(0, 0x12);
        b1.key_write(1, 0x0A);
        b1.key_write(2, 0x95);
        assert_eq!(b1.key_read(3), 0x36);
        assert_eq!(b1.key_read(0), (0x0A95 % 0x12) as u8);
        assert_eq!(
            (u16::from(b1.key_read(1)) << 8) | u16::from(b1.key_read(2)),
            (0x0A95 / 0x12) as u16
        );

        // Type 2: 32/16 division (galaga88 hit ratio: 0x0003B150 / 0x0137)
        let mut b2 = make_board(KeyConfig::Type2 { id: 0x31 });
        b2.key_write(0, 0x01);
        b2.key_write(1, 0x37);
        b2.key_write(2, 0x00);
        b2.key_write(3, 0x03);
        b2.key_write(2, 0xB1);
        b2.key_write(3, 0x50);
        assert_eq!(b2.key_read(4), 0x31);
        let q = (u16::from(b2.key_read(2)) << 8) | u16::from(b2.key_read(3));
        assert_eq!(q, (0x0003_B150u32 / 0x0137u32) as u16);

        // Type 3: dangseed (CUS308) key id + top4/bottom4
        let (cfg, _, _) = game_hardware_config("dangseed");
        let mut b3 = make_board(cfg);
        assert_eq!(b3.key_read(0x67), 0x34);
        b3.key_write(0x50, 0xAB);
        assert_eq!(b3.key_read(0x41), 0x1A);
        assert_eq!(b3.key_read(0x01), 0x1B);
    }
}
