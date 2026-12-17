//! Video System Tail to Nose / Super Formula (`vsystem_tail2nos`) arcade board driver.
//!
//! Hardware summary (from audited MAME `mame0289`: `src/mame/vsystem/tail2nos.cpp`,
//! `src/devices/video/k051316.cpp`, both `BSD-3-Clause`):
//! - Main CPU: Motorola 68000 @ 10 MHz (`20 MHz / 2`), VBlank on IPL 6.
//! - Sound CPU: Zilog Z80 @ 5 MHz (`20 MHz / 4`), NMI on sound latch write, `/INT` from YM2608.
//! - Audio: Yamaha YM2608 (OPNA) @ 8 MHz with 128 KiB ADPCM-B ROM (`forge-ym2608`); SSG Port B
//!   switches Z80 sound ROM bank.
//! - Video: `320 x 240` @ 60 Hz (`Rotate90`, `visarea 0..320, 8..248`), Konami K051316 PSAC
//!   RAM-tile ROZ background (`128 KiB` 4bpp tile RAM), 16x32 4bpp sprites, 64x32 8x8 4bpp
//!   text overlay, and 2048-entry `xRGB_555` palette.
//! - Controls: Modern gamepad driving adaptation (Left Stick X / D-pad = steering, R2 / BTN1 /
//!   Up / Right Stick Y+ = gas, L2 / BTN2 / Down / Right Stick Y- = brake).

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};
use forge_ym2608::Ym2608;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{
    ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame, frame, m68k, z80,
};

/// Board driver identifier for Tail to Nose / Super Formula hardware.
pub const DRIVER_ID: &str = "vsystem_tail2nos";

const SCREEN_W: u32 = 320;
const SCREEN_H: u32 = 240;
const VIS_Y0: i32 = 8;

const M68K_CLOCK_HZ: u64 = 10_000_000;
const Z80_CLOCK_HZ: u64 = 5_000_000;
const YM_CLOCK_HZ: u64 = 8_000_000;
const YM_DIVIDER: u64 = 144;
const REFRESH_HZ: u64 = 60;
const M68K_CYCLES_PER_SLICE: u64 = 2_000;
const SAMPLES_PER_FRAME: usize = (DEFAULT_SAMPLE_RATE / REFRESH_HZ as u32) as usize; // 735

const STATE_TAG: [u8; 4] = *b"T2NS";
const STATE_VERSION: u32 = 1;

// ---------------------------------------------------------------------------
// ROM manifests (audited MAME mame0289 src/mame/vsystem/tail2nos.cpp)
// ---------------------------------------------------------------------------

const TAIL2NOS_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: 60.0,
    orientation: Orientation::Rotate90,
};

const T2N_USER1: &[RomEntry] = &[RomEntry {
    name: "a23.ic96",
    size: 0x80000,
    crc32: 0xd851cf04,
    offset: 0x00000,
    flags: RomFlags::SWAP_16,
}];
const T2N_USER2: &[RomEntry] = &[
    RomEntry {
        name: "v5.ic119",
        size: 0x10000,
        crc32: 0xa9fe15a1,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "v8.ic120",
        size: 0x10000,
        crc32: 0x4fb6a43e,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
];
const T2N_AUDIO: &[RomEntry] = &[
    RomEntry {
        name: "v2.ic125",
        size: 0x08000,
        crc32: 0x920d8920,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "v1.ic137",
        size: 0x10000,
        crc32: 0xbf35c1a4,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
const T2N_CHARS: &[RomEntry] = &[
    RomEntry {
        name: "a24.ic34",
        size: 0x80000,
        crc32: 0xb1e9de43,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "o1s.ic18",
        size: 0x40000,
        crc32: 0xe27a8eb4,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
const T2N_CHARS_SFORMULAA: &[RomEntry] = &[
    RomEntry {
        name: "a24.ic34",
        size: 0x80000,
        crc32: 0xb1e9de43,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "o1s.ic18",
        size: 0x40000,
        crc32: 0xe27a8eb4,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.ic3",
        size: 0x08000,
        crc32: 0xc76edc0a,
        offset: 0xc0000,
        flags: RomFlags::NONE,
    },
];
const T2N_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "oj1.ic93",
        size: 0x40000,
        crc32: 0x39c36b35,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "oj2.ic79",
        size: 0x40000,
        crc32: 0x77ccaea2,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
const T2N_YMSND: &[RomEntry] = &[RomEntry {
    name: "osb.ic127",
    size: 0x20000,
    crc32: 0xd49ab2f5,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

macro_rules! t2n_regions {
    ($name:ident, $h_name:expr, $h_crc:expr, $l_name:expr, $l_crc:expr, $chars:expr) => {
        static $name: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x40000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: $h_name,
                        size: 0x10000,
                        crc32: $h_crc,
                        offset: 0x00000,
                        flags: RomFlags::SKIP_1,
                    },
                    RomEntry {
                        name: $l_name,
                        size: 0x10000,
                        crc32: $l_crc,
                        offset: 0x00001,
                        flags: RomFlags::SKIP_1,
                    },
                    RomEntry {
                        name: "v3.ic141",
                        size: 0x10000,
                        crc32: 0xe2e0abad,
                        offset: 0x20000,
                        flags: RomFlags::SKIP_1,
                    },
                    RomEntry {
                        name: "v6.ic142",
                        size: 0x10000,
                        crc32: 0x069817a7,
                        offset: 0x20001,
                        flags: RomFlags::SKIP_1,
                    },
                ],
            },
            RomRegionDesc { name: "user1", total_size: 0x80000, fill_byte: 0, entries: T2N_USER1 },
            RomRegionDesc { name: "user2", total_size: 0x20000, fill_byte: 0, entries: T2N_USER2 },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x20000,
                fill_byte: 0,
                entries: T2N_AUDIO,
            },
            RomRegionDesc { name: "chars", total_size: 0x100000, fill_byte: 0, entries: $chars },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x080000,
                fill_byte: 0,
                entries: T2N_SPRITES,
            },
            RomRegionDesc { name: "ymsnd", total_size: 0x20000, fill_byte: 0, entries: T2N_YMSND },
        ];
    };
}

t2n_regions!(REGIONS_TAIL2NOS, "s2-h.ic129", 0x567a55a4, "s2-l.ic130", 0xc630f875, T2N_CHARS);
t2n_regions!(REGIONS_TAIL2NOSA, "v4.ic129", 0x1d4240c2, "v7.ic130", 0x0fb70066, T2N_CHARS);
t2n_regions!(REGIONS_SFORMULA, "4.ic129", 0x672bf690, "7.ic130", 0x73f0c91c, T2N_CHARS);
t2n_regions!(REGIONS_SFORMULAA, "04.ic29", 0xf40e9c3c, "07.ic30", 0xd1cf6dca, T2N_CHARS_SFORMULAA);

/// Static ROM set descriptors for Tail to Nose / Super Formula (`vsystem_tail2nos`).
pub static ROM_SETS: &[&RomSetDesc] = &[
    &RomSetDesc {
        shortname: "tail2nos",
        parent: None,
        bios: None,
        description: "Tail to Nose - Great Championship / Super Formula",
        year: "1989",
        manufacturer: "V-System Co.",
        driver_id: DRIVER_ID,
        screen: TAIL2NOS_SCREEN,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: REGIONS_TAIL2NOS,
    },
    &RomSetDesc {
        shortname: "tail2nosa",
        parent: Some("tail2nos"),
        bios: None,
        description: "Tail to Nose - Great Championship",
        year: "1989",
        manufacturer: "V-System Co.",
        driver_id: DRIVER_ID,
        screen: TAIL2NOS_SCREEN,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: REGIONS_TAIL2NOSA,
    },
    &RomSetDesc {
        shortname: "sformula",
        parent: Some("tail2nos"),
        bios: None,
        description: "Super Formula (Japan, set 1)",
        year: "1989",
        manufacturer: "V-System Co.",
        driver_id: DRIVER_ID,
        screen: TAIL2NOS_SCREEN,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: REGIONS_SFORMULA,
    },
    &RomSetDesc {
        shortname: "sformulaa",
        parent: Some("tail2nos"),
        bios: None,
        description: "Super Formula (Japan, set 2)",
        year: "1989",
        manufacturer: "V-System Co.",
        driver_id: DRIVER_ID,
        screen: TAIL2NOS_SCREEN,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: REGIONS_SFORMULAA,
    },
];

// ---------------------------------------------------------------------------
// Graphics decoding
// ---------------------------------------------------------------------------

/// Decodes `gfx_8x8x4_packed_lsb` (32 bytes -> 64 pixels, low nibble first).
fn decode_chars(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 32;
    let mut out = vec![0u8; tiles * 64];
    for (i, &b) in rom[..tiles * 32].iter().enumerate() {
        out[i * 2] = b & 0x0F;
        out[i * 2 + 1] = (b >> 4) & 0x0F;
    }
    out
}

/// Decodes `tail2nos_spritelayout` (16x32 4bpp split across 2 ROM halves, 512 pixels/sprite).
fn decode_sprites(rom: &[u8]) -> Vec<u8> {
    let half = rom.len() / 2;
    let sprites = half / 128;
    let mut out = vec![0u8; sprites * 512];
    for s in 0..sprites {
        let base_a = s * 128;
        let base_b = half + s * 128;
        let dbase = s * 512;
        for y in 0..32 {
            let a = &rom[base_a + y * 4..base_a + y * 4 + 4];
            let b = &rom[base_b + y * 4..base_b + y * 4 + 4];
            let dr = dbase + y * 16;
            out[dr] = a[0] & 0x0F;
            out[dr + 1] = a[0] >> 4;
            out[dr + 2] = a[1] & 0x0F;
            out[dr + 3] = a[1] >> 4;
            out[dr + 4] = b[0] & 0x0F;
            out[dr + 5] = b[0] >> 4;
            out[dr + 6] = b[1] & 0x0F;
            out[dr + 7] = b[1] >> 4;
            out[dr + 8] = a[2] & 0x0F;
            out[dr + 9] = a[2] >> 4;
            out[dr + 10] = a[3] & 0x0F;
            out[dr + 11] = a[3] >> 4;
            out[dr + 12] = b[2] & 0x0F;
            out[dr + 13] = b[2] >> 4;
            out[dr + 14] = b[3] & 0x0F;
            out[dr + 15] = b[3] >> 4;
        }
    }
    out
}

#[inline]
fn xrgb555_to_rgba(raw: u16) -> [u8; 4] {
    let r5 = ((raw >> 10) & 0x1F) as u8;
    let g5 = ((raw >> 5) & 0x1F) as u8;
    let b5 = (raw & 0x1F) as u8;
    [(r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2), 0xFF]
}

// ---------------------------------------------------------------------------
// Hardware state
// ---------------------------------------------------------------------------

struct Tail2NosState {
    rom_set: &'static RomSetDesc,
    is_domestic: bool,
    config: DriverConfig,

    // ROMs
    main_rom: Vec<u8>,
    user1_rom: Vec<u8>,
    user2_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    adpcm_ram: Vec<u8>,
    chars: Vec<u8>,
    sprites: Vec<u8>,

    // Main RAM & Video RAM
    work_ram: Vec<u8>,   // 0xFF8000..=0xFFBFFF (16 KiB)
    spriteram: Vec<u16>, // 0xFFC000..=0xFFC2FF (384 words)
    extra_ram: Vec<u8>,  // 0xFFC300..=0xFFCFFF (3328 bytes)
    tx_vram: Vec<u16>,   // 0xFFD000..=0xFFDFFF (2048 words)
    pal_ram: Vec<u16>,   // 0xFFE000..=0xFFEFFF (2048 words)
    pal_rgba: Vec<[u8; 4]>,
    zoom_ram: Vec<u8>,    // 0x400000..=0x41FFFF (128 KiB 4bpp RAM tiles)
    k051316_ram: Vec<u8>, // 0x500000..=0x500FFF low byte (2048 bytes)
    k051316_ctrl: [u8; 16],
    k051316_flipx: bool,
    k051316_flipy: bool,

    // Video control
    txbank: u8,
    txpalette: u8,
    video_enable: bool,
    flip_screen: bool,
    gga_addr: u8,
    gga_regs: [u8; 16],

    // Interrupts & sound
    irq6_pending: bool,
    z80_ram: Vec<u8>, // 0x7800..=0x7FFF (2 KiB)
    sound_bank: u8,
    sound_latch: u8,
    sound_latch_pending: bool,
    z80_nmi_pending: bool,
    ym2608: Ym2608,
    ym_cycle_rem: u64,
    ym_stereo_buf: Vec<i16>,
    render_audio: bool,

    input: FrameInput,
    frame_count: u64,
}

impl Tail2NosState {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let is_domestic = rom_set.desc.shortname.starts_with("sformula");
        let main_rom = rom_set.region("maincpu").unwrap_or(&[]).to_vec();
        let user1_rom = rom_set.region("user1").unwrap_or(&[]).to_vec();
        let user2_rom = rom_set.region("user2").unwrap_or(&[]).to_vec();
        let audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
        let ym_src = rom_set.region("ymsnd").unwrap_or(&[]);
        let adpcm_ram = if ym_src.is_empty() { vec![0; 0x20000] } else { ym_src.to_vec() };
        let chars = decode_chars(rom_set.region("chars").unwrap_or(&[]));
        let sprites = decode_sprites(rom_set.region("sprites").unwrap_or(&[]));

        let mut st = Self {
            rom_set: rom_set.desc,
            is_domestic,
            config: *config,
            main_rom,
            user1_rom,
            user2_rom,
            audio_rom,
            adpcm_ram,
            chars,
            sprites,
            work_ram: vec![0; 0x4000],
            spriteram: vec![0; 0x180],
            extra_ram: vec![0; 0xD00],
            tx_vram: vec![0; 0x800],
            pal_ram: vec![0; 0x800],
            pal_rgba: vec![[0, 0, 0, 0xFF]; 2048],
            zoom_ram: vec![0; 0x20000],
            k051316_ram: vec![0; 0x800],
            k051316_ctrl: [0; 16],
            k051316_flipx: false,
            k051316_flipy: false,
            txbank: 0,
            txpalette: 3,
            video_enable: false,
            flip_screen: false,
            gga_addr: 0,
            gga_regs: [0; 16],
            irq6_pending: false,
            z80_ram: vec![0; 0x800],
            sound_bank: 0,
            sound_latch: 0,
            sound_latch_pending: false,
            z80_nmi_pending: false,
            ym2608: Ym2608::new(),
            ym_cycle_rem: 0,
            ym_stereo_buf: Vec::with_capacity(2048),
            render_audio: true,
            input: FrameInput::default(),
            frame_count: 0,
        };
        st.rebuild_palette();
        st
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        self.extra_ram.fill(0);
        self.tx_vram.fill(0);
        self.pal_ram.fill(0);
        self.zoom_ram.fill(0);
        self.k051316_ram.fill(0);
        self.k051316_ctrl = [0; 16];
        self.k051316_flipx = false;
        self.k051316_flipy = false;
        self.txbank = 0;
        self.txpalette = 3;
        self.video_enable = false;
        self.flip_screen = false;
        self.gga_addr = 0;
        self.gga_regs = [0; 16];
        self.irq6_pending = false;
        self.z80_ram.fill(0);
        self.sound_bank = 0;
        self.sound_latch = 0;
        self.sound_latch_pending = false;
        self.z80_nmi_pending = false;
        self.ym2608.reset();
        self.ym_cycle_rem = 0;
        self.frame_count = 0;
        self.rebuild_palette();
    }

    fn rebuild_palette(&mut self) {
        for (i, &w) in self.pal_ram.iter().enumerate() {
            self.pal_rgba[i] = xrgb555_to_rgba(w);
        }
    }

    fn read_dsw(&self) -> u16 {
        let mut dsw: u16 = 0x5000; // Single mode (0x1000) + Standard panel (0x4000)
        if !self.is_domestic {
            dsw |= 0x8000; // Overseas ("Tail to Nose")
        }
        let diff = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x0100,
            Difficulty::Hard => 0x0200,
            Difficulty::Hardest => 0x0300,
            Difficulty::Default | Difficulty::Normal => 0x0000,
        };
        dsw = (dsw & !0x0300) | diff;
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            dsw |= 0x0800;
        }
        dsw ^ (u16::from(self.input.dip_a) | (u16::from(self.input.dip_b) << 8))
    }

    fn read_in0(&self) -> u16 {
        let p0 = self.input.pads[0];
        let p1 = self.input.pads[1];
        let axes = self.input.axes[0];
        let trig = self.input.triggers[0]; // [L2, R2]

        let mut v = 0xFFFFu16;
        // Steering: Left Stick X or D-pad LEFT/RIGHT.
        if p0.has(ArcadePad::LEFT) || axes[0] < -8192 {
            v &= !0x0004;
        }
        if p0.has(ArcadePad::RIGHT) || axes[0] > 8192 {
            v &= !0x0008;
        }
        // Standard control panel (DSW bit 14 == 1): digital brake/accelerate.
        let standard = (self.read_dsw() & 0x4000) != 0;
        let brake_pressed =
            p0.has(ArcadePad::BTN2) || p0.has(ArcadePad::DOWN) || trig[0] > 32 || axes[3] < -8192;
        let gas_pressed =
            p0.has(ArcadePad::BTN1) || p0.has(ArcadePad::UP) || trig[1] > 32 || axes[3] > 8192;

        if standard {
            if brake_pressed {
                v &= !0x0010;
            }
            if gas_pressed {
                v &= !0x0020;
            }
        } else {
            let brake_lvl: u16 = if trig[0] > 0 {
                u16::from(trig[0]) >> 5
            } else if brake_pressed {
                7
            } else {
                0
            };
            v = (v & !0x0070) | ((brake_lvl & 7) << 4);
        }

        if p0.has(ArcadePad::COIN) {
            v &= !0x0100;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x0200;
        }
        if p0.has(ArcadePad::START) {
            v &= !0x0400;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x0800;
        }
        if p0.has(ArcadePad::SERVICE) {
            v &= !0x4000;
        }
        v
    }

    fn read_in1(&self) -> u16 {
        let standard = (self.read_dsw() & 0x4000) != 0;
        if standard {
            return 0xFFFF;
        }
        let p0 = self.input.pads[0];
        let trig = self.input.triggers[0];
        let gas_lvl: u16 = if trig[1] > 0 {
            u16::from(trig[1]) >> 5
        } else if p0.has(ArcadePad::BTN1) || p0.has(ArcadePad::UP) {
            7
        } else {
            0
        };
        !0x0070 | ((gas_lvl & 7) << 4)
    }

    fn advance_audio_m68k_cycles(&mut self, m68k_cycles: u64) {
        // 10 MHz M68k vs 8 MHz / 144 YM2608 = 180 M68k cycles per YM sample exact!
        const M68K_PER_SAMPLE: u64 = (M68K_CLOCK_HZ * YM_DIVIDER) / YM_CLOCK_HZ; // 180
        self.ym_cycle_rem += m68k_cycles;
        while self.ym_cycle_rem >= M68K_PER_SAMPLE {
            self.ym_cycle_rem -= M68K_PER_SAMPLE;
            let (l, r) = self.ym2608.step_sample(&mut self.adpcm_ram);
            if self.render_audio {
                self.ym_stereo_buf.push(l);
                self.ym_stereo_buf.push(r);
            }
        }
    }

    fn render_k051316(&self, fb: &mut Framebuffer) {
        let c = &self.k051316_ctrl;
        let sx_raw = i16::from_be_bytes([c[0], c[1]]) as i32;
        let incxx = i16::from_be_bytes([c[2], c[3]]) as i32;
        let incyx = i16::from_be_bytes([c[4], c[5]]) as i32;
        let sy_raw = i16::from_be_bytes([c[6], c[7]]) as i32;
        let incxy = i16::from_be_bytes([c[8], c[9]]) as i32;
        let incyy = i16::from_be_bytes([c[10], c[11]]) as i32;

        // MAME tail2nos: set_offsets(7, -14) -> (16 + -14) = 2, (-7 + 7) = 0.
        let mut startx = (sx_raw << 8) - 2 * incyx;
        let mut starty = (sy_raw << 8) - 2 * incyy;
        // Shift into 16.16 fixed-point (MAME << 5 on 11-bit frac -> 16-bit frac).
        startx = startx.wrapping_shl(5);
        starty = starty.wrapping_shl(5);
        let dxx = incxx.wrapping_shl(5);
        let dxy = incxy.wrapping_shl(5);
        let dyx = incyx.wrapping_shl(5);
        let dyy = incyy.wrapping_shl(5);

        let w = SCREEN_W as usize;
        let h = SCREEN_H as usize;
        let pixels = fb.rgba_mut().as_chunks_mut::<4>().0;
        let flipx_en = self.k051316_flipx;
        let flipy_en = self.k051316_flipy;
        let zram = &self.zoom_ram;
        let kram = &self.k051316_ram;

        for sy in 0..h {
            let vy = sy as i32 + VIS_Y0;
            let mut cur_x = startx.wrapping_add(vy.wrapping_mul(dyx));
            let mut cur_y = starty.wrapping_add(vy.wrapping_mul(dyy));
            let dst_row = &mut pixels[sy * w..(sy + 1) * w];

            // Axis-aligned 1:1 fast path when there is no rotation and 1:1 X scale.
            if dxy == 0 && dxx == 0x1_0000 {
                let my = ((cur_y >> 16) & 511) as usize;
                let ty = my >> 4;
                let fy = my & 15;
                let row_tile_base = ty * 32;
                let mut sx = 0usize;
                while sx < w {
                    let mx = ((cur_x >> 16) & 511) as usize;
                    let tx = mx >> 4;
                    let fx = mx & 15;
                    let run = (16 - fx).min(w - sx);
                    let ti = row_tile_base + tx;
                    let raw_code = usize::from(kram[ti]);
                    let attr = kram[ti + 0x400];
                    let code = (raw_code | (usize::from(attr & 3) << 8)) & 0x3FF;
                    let pal_idx = (32 + usize::from((attr >> 3) & 7)) * 16;
                    let pal = &self.pal_rgba[pal_idx..pal_idx + 16];
                    let fx_flip = flipx_en && (attr & 0x40) != 0;
                    let fy_flip = flipy_en && (attr & 0x80) != 0;
                    let tile_row_off = code * 128 + (if fy_flip { 15 - fy } else { fy }) * 8;
                    for k in 0..run {
                        let px = if fx_flip { 15 - (fx + k) } else { fx + k };
                        let b = zram[tile_row_off + (px >> 1)];
                        let pen = usize::from(if (px & 1) == 0 { b >> 4 } else { b & 0x0F });
                        dst_row[sx + k] = pal[pen];
                    }
                    cur_x = cur_x.wrapping_add((run as i32) << 16);
                    sx += run;
                }
            } else {
                let mut cached_ti = usize::MAX;
                let mut cached_code = 0usize;
                let mut cached_pal = 0usize;
                let mut cached_fx = false;
                let mut cached_fy = false;
                for dst in dst_row.iter_mut() {
                    let mx = ((cur_x >> 16) & 511) as usize;
                    let my = ((cur_y >> 16) & 511) as usize;
                    let ti = ((my >> 4) << 5) | (mx >> 4);
                    if ti != cached_ti {
                        cached_ti = ti;
                        let attr = kram[ti + 0x400];
                        cached_code =
                            (usize::from(kram[ti]) | (usize::from(attr & 3) << 8)) & 0x3FF;
                        cached_pal = (32 + usize::from((attr >> 3) & 7)) * 16;
                        cached_fx = flipx_en && (attr & 0x40) != 0;
                        cached_fy = flipy_en && (attr & 0x80) != 0;
                    }
                    let px = if cached_fx { 15 - (mx & 15) } else { mx & 15 };
                    let py = if cached_fy { 15 - (my & 15) } else { my & 15 };
                    let b = zram[cached_code * 128 + py * 8 + (px >> 1)];
                    let pen = usize::from(if (px & 1) == 0 { b >> 4 } else { b & 0x0F });
                    *dst = self.pal_rgba[cached_pal + pen];
                    cur_x = cur_x.wrapping_add(dxx);
                    cur_y = cur_y.wrapping_add(dxy);
                }
            }
        }
    }

    fn render_sprites(&self, fb: &mut Framebuffer) {
        let num_sprites = self.sprites.len() / 512;
        if num_sprites == 0 {
            return;
        }
        let mask = if num_sprites.is_power_of_two() { Some(num_sprites - 1) } else { None };
        let w = SCREEN_W as i32;
        let h = SCREEN_H as i32;
        let pixels = fb.rgba_mut().as_chunks_mut::<4>().0;
        let flip_scr = self.flip_screen;

        for offs in (0..self.spriteram.len()).step_by(4) {
            let mut sx = i32::from(self.spriteram[offs + 1] as i16);
            let mut sy = i32::from(0u16.wrapping_sub(self.spriteram[offs]) as i16);
            let attr = self.spriteram[offs + 2];
            let raw_code = usize::from(attr & 0x07FF);
            let color = usize::from((attr >> 13) & 7);
            let mut flipx = (attr & 0x1000) != 0;
            let mut flipy = (attr & 0x0800) != 0;

            if flip_scr {
                flipx = !flipx;
                flipy = !flipy;
                sx = 302 - sx;
                sy = 216 - sy;
            }
            let draw_x = sx + 3;
            let draw_y = sy + 1 - VIS_Y0;
            if draw_x + 16 <= 0 || draw_x >= w || draw_y + 32 <= 0 || draw_y >= h {
                continue;
            }
            let code = match mask {
                Some(m) => raw_code & m,
                None => raw_code % num_sprites,
            };
            let spr = &self.sprites[code * 512..code * 512 + 512];
            let pal_base = (40 + color) * 16;
            let pal = &self.pal_rgba[pal_base..pal_base + 16];

            let y0 = (-draw_y).max(0);
            let y1 = (h - draw_y).min(32);
            let x0 = (-draw_x).max(0);
            let x1 = (w - draw_x).min(16);
            for dy in y0..y1 {
                let ty = if flipy { 31 - dy } else { dy } as usize;
                let src_row = &spr[ty * 16..ty * 16 + 16];
                let dst_row = &mut pixels[((draw_y + dy) as usize) * (w as usize)..];
                if flipx {
                    for dx in x0..x1 {
                        let pen = usize::from(src_row[15 - dx as usize]);
                        if pen != 15 {
                            dst_row[(draw_x + dx) as usize] = pal[pen];
                        }
                    }
                } else {
                    for dx in x0..x1 {
                        let pen = usize::from(src_row[dx as usize]);
                        if pen != 15 {
                            dst_row[(draw_x + dx) as usize] = pal[pen];
                        }
                    }
                }
            }
        }
    }

    fn render_tx(&self, fb: &mut Framebuffer) {
        let num_tiles = self.chars.len() / 64;
        if num_tiles == 0 {
            return;
        }
        let mask = if num_tiles.is_power_of_two() { Some(num_tiles - 1) } else { None };
        let w = SCREEN_W as usize;
        let h = SCREEN_H as usize;
        let pixels = fb.rgba_mut().as_chunks_mut::<4>().0;
        let flip = self.flip_screen;
        let scrolly = if flip { -8i32 } else { 0i32 };
        let txbank = usize::from(self.txbank) << 13;
        let pal_bank = usize::from(self.txpalette) * 16;

        for sy in 0..h {
            let vy = sy as i32 + VIS_Y0;
            let map_y =
                if flip { (255 - vy - scrolly) & 255 } else { (vy + scrolly) & 255 } as usize;
            let ty = map_y >> 3;
            let fy = map_y & 7;
            let row_base = ty * 64;
            let dst_row = &mut pixels[sy * w..(sy + 1) * w];

            let mut sx = 0usize;
            while sx < w {
                let map_x = if flip { (511 - sx as i32) & 511 } else { sx as i32 & 511 } as usize;
                let tx = map_x >> 3;
                let fx = map_x & 7;
                let run = if flip { (fx + 1).min(w - sx) } else { (8 - fx).min(w - sx) };

                let word = self.tx_vram[row_base + tx];
                let raw_code = usize::from(word & 0x1FFF) + txbank;
                let code = match mask {
                    Some(m) => raw_code & m,
                    None => raw_code % num_tiles,
                };
                let color = (usize::from(word >> 13) + pal_bank) & 0x7F;
                let pal = &self.pal_rgba[color * 16..color * 16 + 16];
                let tile_row = &self.chars[code * 64 + fy * 8..code * 64 + fy * 8 + 8];

                if flip {
                    for k in 0..run {
                        let pen = usize::from(tile_row[fx - k]);
                        if pen != 15 {
                            dst_row[sx + k] = pal[pen];
                        }
                    }
                } else {
                    for k in 0..run {
                        let pen = usize::from(tile_row[fx + k]);
                        if pen != 15 {
                            dst_row[sx + k] = pal[pen];
                        }
                    }
                }
                sx += run;
            }
        }
    }

    fn render_frame(&self, fb: &mut Framebuffer) {
        if !self.video_enable {
            fb.rgba_mut().as_chunks_mut::<4>().0.fill(self.pal_rgba[0]);
            return;
        }
        self.render_k051316(fb);
        self.render_sprites(fb);
        self.render_tx(fb);
    }
}

struct MainM68kBus<'a>(&'a mut Tail2NosState);

impl M68kBus for MainM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if a < 0x040000 {
            return self.0.main_rom.get(a as usize).copied().unwrap_or(0xFF);
        }
        if (0xFF8000..=0xFFBFFF).contains(&a) {
            return self.0.work_ram[(a - 0xFF8000) as usize];
        }
        match a {
            0x200000..=0x27FFFF => {
                self.0.user1_rom.get((a - 0x200000) as usize).copied().unwrap_or(0xFF)
            }
            0x2C0000..=0x2DFFFF => {
                self.0.user2_rom.get((a - 0x2C0000) as usize).copied().unwrap_or(0xFF)
            }
            0x400000..=0x41FFFF => self.0.zoom_ram[(a - 0x400000) as usize],
            0x500000..=0x500FFF => {
                if (a & 1) != 0 {
                    self.0.k051316_ram[((a - 0x500000) >> 1) as usize]
                } else {
                    0
                }
            }
            0xFFC000..=0xFFC2FF => {
                let w = self.0.spriteram[((a - 0xFFC000) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0xFFC300..=0xFFCFFF => self.0.extra_ram[(a - 0xFFC300) as usize],
            0xFFD000..=0xFFDFFF => {
                let w = self.0.tx_vram[((a - 0xFFD000) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0xFFE000..=0xFFEFFF => {
                let w = self.0.pal_ram[((a - 0xFFE000) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0xFFF000..=0xFFF001 => {
                let w = self.0.read_in0();
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0xFFF002..=0xFFF003 => {
                let w = self.0.read_in1();
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0xFFF004..=0xFFF005 => {
                let w = self.0.read_dsw();
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0xFFF009 => u8::from(self.0.sound_latch_pending),
            0xFFF031 => 0x02, // ACIA 6850 TDRE ready
            0xFFF033 => 0x00,
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if a < 0x040000 {
            let i = a as usize;
            if i + 1 < self.0.main_rom.len() {
                return u16::from_be_bytes([self.0.main_rom[i], self.0.main_rom[i + 1]]);
            }
            return 0xFFFF;
        }
        if (0xFF8000..=0xFFBFFE).contains(&a) {
            let i = (a - 0xFF8000) as usize;
            return u16::from_be_bytes([self.0.work_ram[i], self.0.work_ram[i + 1]]);
        }
        match a {
            0x200000..=0x27FFFE => {
                let i = (a - 0x200000) as usize;
                if i + 1 < self.0.user1_rom.len() {
                    u16::from_be_bytes([self.0.user1_rom[i], self.0.user1_rom[i + 1]])
                } else {
                    0xFFFF
                }
            }
            0x2C0000..=0x2DFFFE => {
                let i = (a - 0x2C0000) as usize;
                if i + 1 < self.0.user2_rom.len() {
                    u16::from_be_bytes([self.0.user2_rom[i], self.0.user2_rom[i + 1]])
                } else {
                    0xFFFF
                }
            }
            0x400000..=0x41FFFE => {
                let i = (a - 0x400000) as usize;
                u16::from_be_bytes([self.0.zoom_ram[i], self.0.zoom_ram[i + 1]])
            }
            0x500000..=0x500FFE => u16::from(self.0.k051316_ram[((a - 0x500000) >> 1) as usize]),
            0xFFC000..=0xFFC2FE => self.0.spriteram[((a - 0xFFC000) >> 1) as usize],
            0xFFD000..=0xFFDFFE => self.0.tx_vram[((a - 0xFFD000) >> 1) as usize],
            0xFFE000..=0xFFEFFE => self.0.pal_ram[((a - 0xFFE000) >> 1) as usize],
            0xFFF000 => self.0.read_in0(),
            0xFFF002 => self.0.read_in1(),
            0xFFF004 => self.0.read_dsw(),
            _ => {
                let hi = self.read_byte(a, at);
                let lo = self.read_byte(a + 1, at);
                u16::from_be_bytes([hi, lo])
            }
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x00FF_FFFF;
        if (0xFF8000..=0xFFBFFF).contains(&a) {
            self.0.work_ram[(a - 0xFF8000) as usize] = val;
            return;
        }
        match a {
            0x400000..=0x41FFFF => self.0.zoom_ram[(a - 0x400000) as usize] = val,
            0x500000..=0x500FFF if (a & 1) != 0 => {
                self.0.k051316_ram[((a - 0x500000) >> 1) as usize] = val;
            }
            0x510000..=0x51001F if (a & 1) != 0 => {
                let reg = ((a - 0x510000) >> 1) as usize;
                if reg == 0x0E {
                    self.0.k051316_flipx = (val & 0x02) != 0;
                    self.0.k051316_flipy = (val & 0x04) != 0;
                } else if reg < 0x0E {
                    self.0.k051316_ctrl[reg] = val;
                }
            }
            0xFFC000..=0xFFC2FF => {
                let idx = ((a - 0xFFC000) >> 1) as usize;
                if (a & 1) == 0 {
                    self.0.spriteram[idx] =
                        (self.0.spriteram[idx] & 0x00FF) | (u16::from(val) << 8);
                } else {
                    self.0.spriteram[idx] = (self.0.spriteram[idx] & 0xFF00) | u16::from(val);
                }
            }
            0xFFC300..=0xFFCFFF => self.0.extra_ram[(a - 0xFFC300) as usize] = val,
            0xFFD000..=0xFFDFFF => {
                let idx = ((a - 0xFFD000) >> 1) as usize;
                if (a & 1) == 0 {
                    self.0.tx_vram[idx] = (self.0.tx_vram[idx] & 0x00FF) | (u16::from(val) << 8);
                } else {
                    self.0.tx_vram[idx] = (self.0.tx_vram[idx] & 0xFF00) | u16::from(val);
                }
            }
            0xFFE000..=0xFFEFFF => {
                let idx = ((a - 0xFFE000) >> 1) as usize;
                if (a & 1) == 0 {
                    self.0.pal_ram[idx] = (self.0.pal_ram[idx] & 0x00FF) | (u16::from(val) << 8);
                } else {
                    self.0.pal_ram[idx] = (self.0.pal_ram[idx] & 0xFF00) | u16::from(val);
                }
                self.0.pal_rgba[idx] = xrgb555_to_rgba(self.0.pal_ram[idx]);
            }
            0xFFF001 => {
                let mut bank = 0u8;
                if (val & 0x04) != 0 {
                    bank |= 2;
                }
                if (val & 0x01) != 0 {
                    bank |= 1;
                }
                self.0.txbank = bank;
                self.0.txpalette = if (val & 0x20) != 0 { 7 } else { 3 };
                self.0.video_enable = (val & 0x10) != 0;
                self.0.flip_screen = (val & 0x80) != 0;
            }
            0xFFF009 => {
                self.0.sound_latch = val;
                self.0.sound_latch_pending = true;
                self.0.z80_nmi_pending = true;
            }
            0xFFF021 => self.0.gga_addr = val & 0x0F,
            0xFFF023 => self.0.gga_regs[usize::from(self.0.gga_addr & 0x0F)] = val,
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        let a = addr & 0x00FF_FFFE;
        if (0xFF8000..=0xFFBFFE).contains(&a) {
            let i = (a - 0xFF8000) as usize;
            let [hi, lo] = val.to_be_bytes();
            self.0.work_ram[i] = hi;
            self.0.work_ram[i + 1] = lo;
            return;
        }
        match a {
            0x400000..=0x41FFFE => {
                let i = (a - 0x400000) as usize;
                let [hi, lo] = val.to_be_bytes();
                self.0.zoom_ram[i] = hi;
                self.0.zoom_ram[i + 1] = lo;
            }
            0xFFC000..=0xFFC2FE => self.0.spriteram[((a - 0xFFC000) >> 1) as usize] = val,
            0xFFD000..=0xFFDFFE => self.0.tx_vram[((a - 0xFFD000) >> 1) as usize] = val,
            0xFFE000..=0xFFEFFE => {
                let idx = ((a - 0xFFE000) >> 1) as usize;
                self.0.pal_ram[idx] = val;
                self.0.pal_rgba[idx] = xrgb555_to_rgba(val);
            }
            _ => {
                self.write_byte(a, (val >> 8) as u8, at);
                self.write_byte(a + 1, val as u8, at);
            }
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.irq6_pending { 6 } else { 0 }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 6 {
            self.0.irq6_pending = false;
        }
        None
    }
}

struct SoundZ80Bus<'a>(&'a mut Tail2NosState);

impl Z80Bus for SoundZ80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x77FF => self.0.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x7800..=0x7FFF => self.0.z80_ram[usize::from(addr - 0x7800)],
            0x8000..=0xFFFF => {
                let off = 0x10000
                    + usize::from(self.0.sound_bank & 1) * 0x8000
                    + usize::from(addr - 0x8000);
                self.0.audio_rom.get(off).copied().unwrap_or(0xFF)
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        if (0x7800..=0x7FFF).contains(&addr) {
            self.0.z80_ram[usize::from(addr - 0x7800)] = val;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x07 => self.0.sound_latch,
            0x18..=0x1B => self.0.ym2608.read_with_ram((port & 3) as u8, &self.0.adpcm_ram),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x07 => self.0.sound_latch_pending = false,
            0x08..=0x0B => {
                let p = (port & 3) as u8;
                if p == 1 && self.0.ym2608.addr_a == 0x0F {
                    // SSG Port B controls Z80 sound ROM bank.
                    self.0.sound_bank = val & 1;
                }
                self.0.ym2608.write_with_ram(p, val, &mut self.0.adpcm_ram);
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.ym2608.irq()
    }
}

/// Tail to Nose / Super Formula arcade driver.
pub struct Tail2NosDriver {
    main_cpu: M68kCpu,
    sound_cpu: Z80Cpu,
    z80_cycle_rem: u64,
    state: Tail2NosState,
    fb: Framebuffer,
    mixer: AudioMixer,
}

/// Constructs a [`Tail2NosDriver`] for Tail to Nose / Super Formula ROM sets.
///
/// # Errors
/// Returns an error if the ROM set has no `"maincpu"` region.
pub fn create(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    if rom_set.region("maincpu").is_none() {
        return Err(format!("'{}' missing 'maincpu' region", rom_set.desc.shortname));
    }
    let mut state = Tail2NosState::new(rom_set, config);
    let mut main_cpu = M68kCpu::new();
    {
        let mut bus = MainM68kBus(&mut state);
        m68k::reset(&mut main_cpu, &mut bus);
    }
    Ok(Box::new(Tail2NosDriver {
        main_cpu,
        sound_cpu: z80::power_on(),
        z80_cycle_rem: 0,
        state,
        fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    }))
}

impl ArcadeDriver for Tail2NosDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.state.rom_set
    }

    fn hardware_summary(&self) -> String {
        "M68000 (10 MHz) + Z80 (5 MHz) + YM2608 (OPNA) + K051316 PSAC".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio = render_audio;
        self.state.ym_stereo_buf.clear();

        let (start, end) = frame::bounds_rate(self.main_cpu.cycles(), M68K_CLOCK_HZ, REFRESH_HZ, 1);
        if start >= 0 {
            self.state.irq6_pending = true;
            self.main_cpu.invalidate_irq_cache();
        }

        while self.main_cpu.cycles() < end {
            let target = (self.main_cpu.cycles() + M68K_CYCLES_PER_SLICE).min(end);
            let before = self.main_cpu.cycles();
            {
                let mut bus = MainM68kBus(&mut self.state);
                while self.main_cpu.cycles() < target {
                    self.main_cpu.step(&mut bus);
                }
            }
            let ran = self.main_cpu.cycles() - before;

            // Z80 runs at exactly M68k / 2 (5 MHz vs 10 MHz).
            let z_num = ran * Z80_CLOCK_HZ + self.z80_cycle_rem;
            let z_budget = z_num / M68K_CLOCK_HZ;
            self.z80_cycle_rem = z_num % M68K_CLOCK_HZ;
            if z_budget > 0 {
                let z_target = self.sound_cpu.cycles() + z_budget;
                if self.state.z80_nmi_pending {
                    self.state.z80_nmi_pending = false;
                    self.sound_cpu.nmi();
                }
                let mut sbus = SoundZ80Bus(&mut self.state);
                while self.sound_cpu.cycles() < z_target {
                    self.sound_cpu.step(&mut sbus);
                }
            }

            self.state.advance_audio_m68k_cycles(ran);
        }

        if render_video {
            self.state.render_frame(&mut self.fb);
        }

        self.mixer.begin_frame(SAMPLES_PER_FRAME);
        if render_audio && !self.state.ym_stereo_buf.is_empty() {
            self.mixer.mix_resampled_stereo(&self.state.ym_stereo_buf, 256);
        }
        self.mixer.finish_frame(false);
        self.state.frame_count = self.state.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.state.reset();
        self.main_cpu = M68kCpu::new();
        {
            let mut bus = MainM68kBus(&mut self.state);
            m68k::reset(&mut self.main_cpu, &mut bus);
        }
        self.sound_cpu = z80::power_on();
        self.z80_cycle_rem = 0;
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.config = *config;
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(STATE_TAG, STATE_VERSION, |io, _v| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            self.z80_cycle_rem.state(io);
            self.state.work_ram.state(io);
            self.state.spriteram.state(io);
            self.state.extra_ram.state(io);
            self.state.tx_vram.state(io);
            self.state.pal_ram.state(io);
            self.state.zoom_ram.state(io);
            self.state.k051316_ram.state(io);
            self.state.k051316_ctrl.state(io);
            self.state.k051316_flipx.state(io);
            self.state.k051316_flipy.state(io);
            self.state.txbank.state(io);
            self.state.txpalette.state(io);
            self.state.video_enable.state(io);
            self.state.flip_screen.state(io);
            self.state.gga_addr.state(io);
            self.state.gga_regs.state(io);
            self.state.irq6_pending.state(io);
            self.state.z80_ram.state(io);
            self.state.sound_bank.state(io);
            self.state.sound_latch.state(io);
            self.state.sound_latch_pending.state(io);
            self.state.z80_nmi_pending.state(io);
            self.state.ym2608.state(io);
            self.state.ym_cycle_rem.state(io);
            self.state.frame_count.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            self.state.rebuild_palette();
        }
    }
}
