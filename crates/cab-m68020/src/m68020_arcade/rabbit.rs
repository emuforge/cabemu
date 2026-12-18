//! Aorn / Electronic Arts / Metro `rabbit` (Imagetek I5000) arcade board driver.
//!
//! Hardware facts derived from audited MAME `mame0289`:
//! - `src/mame/metro/rabbit.cpp` (BSD-3-Clause, copyright David Haywood)
//! - `src/devices/sound/i5000.cpp` (BSD-3-Clause, copyright David Haywood & Angelo Salese)
//!
//! Architecture:
//! - Main CPU: Motorola MC68EC020 @ 24 MHz (VBlank IRQ 6, Blitter Done IRQ 4).
//! - Video: Imagetek I5000 320x224 @ 60 Hz, 4 tilemap/ROZ layers (3x 16x16 + 1x 8x8,
//!   mixed 4bpp/8bpp per tile), hardware tilemap RLE/copy blitter, zoomed 16x16x4 sprites,
//!   16,384-entry `xGRB_888` palette.
//! - Audio: Imagetek I5000 integrated 16-channel ADPCM synthesizer (`40 MHz / 2048 = 19,531.25 Hz`).
//! - NVRAM: 93C46 16-bit Microwire serial EEPROM (`cab_cps1::cps1::eeprom::Eeprom93c46`).

use cab_board::frame;
use cab_cps1::cps1::eeprom::Eeprom93c46;
use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68020::{self as m020, Model};
use forge_state::{StateIo, Stateful};

use crate::m68020_arcade::shared::{
    read_be16, read_be32, read_u8_from_u32, read_u16_from_u32, read_u32_from_u32, write_u8_to_u32,
    write_u16_to_u32, write_u32_to_u32,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

const MAIN_CLOCK_HZ: u64 = 24_000_000;
const I5000_SND_CLOCK_HZ: u64 = 40_000_000;
const I5000_SND_DIV: u64 = 0x400; // 40 MHz / 1024 = 39062.5 Hz
const BLIT_IRQ_DELAY_CYCLES: u64 = 12_000; // ~500 us @ 24 MHz
const SCREEN_W: u32 = 320;
const SCREEN_H: u32 = 224;
const AUDIO_FRAMES_PER_VIDEO_FRAME: usize = (DEFAULT_SAMPLE_RATE as usize) / 60;

const fn rom_entry(
    name: &'static str,
    size: usize,
    crc32: u32,
    offset: usize,
    flags: RomFlags,
) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags }
}

static RABBIT_MAIN: [RomEntry; 4] = [
    rom_entry("jpr0.0", 0x080000, 0x52bb_18c0, 0x000000, RomFlags::SKIP_3),
    rom_entry("jpr1.1", 0x080000, 0x3829_9d0d, 0x000001, RomFlags::SKIP_3),
    rom_entry("jpr2.2", 0x080000, 0xfa3f_d91a, 0x000002, RomFlags::SKIP_3),
    rom_entry("jpr3.3", 0x080000, 0xd227_27ca, 0x000003, RomFlags::SKIP_3),
];
static RABBITA_MAIN: [RomEntry; 4] = [
    rom_entry("pv00_mst.u82", 0x080000, 0xe23e_738e, 0x000000, RomFlags::SKIP_3),
    rom_entry("pv01_mst.u84", 0x080000, 0x8c7f_f335, 0x000001, RomFlags::SKIP_3),
    rom_entry("pv02_mst.u83", 0x080000, 0xc4be_e278, 0x000002, RomFlags::SKIP_3),
    rom_entry("pv03_mst.u85", 0x080000, 0x062f_524e, 0x000003, RomFlags::SKIP_3),
];
static RABBITJ_MAIN: [RomEntry; 4] = [
    rom_entry("pvo0.u82", 0x080000, 0x56ee_441b, 0x000000, RomFlags::SKIP_3),
    rom_entry("pvo1.u84", 0x080000, 0x7d8a_ddc5, 0x000001, RomFlags::SKIP_3),
    rom_entry("pvo2.u83", 0x080000, 0x4a33_3d89, 0x000002, RomFlags::SKIP_3),
    rom_entry("pvo3.u85", 0x080000, 0x791b_f835, 0x000003, RomFlags::SKIP_3),
];
static RABBITJT_MAIN: [RomEntry; 4] = [
    rom_entry(
        "pvo0_mst_1-28.u82",
        0x080000,
        0xa1c3_0c91,
        0x000000,
        RomFlags::SKIP_3.with(RomFlags::BAD_DUMP),
    ),
    rom_entry("pvo1_mst_1-28.u84", 0x080000, 0x9b76_97e6, 0x000001, RomFlags::SKIP_3),
    rom_entry("pvo2_mst_1-28.u83", 0x080000, 0x9809_b825, 0x000002, RomFlags::SKIP_3),
    rom_entry("pvo3_mst_1-28.u85", 0x080000, 0xce8e_bb82, 0x000003, RomFlags::SKIP_3),
];

static RABBIT_GFX1: [RomEntry; 4] = [
    rom_entry("jfv0.00", 0x400000, 0xb2a4_d3d3, 0x000002, RomFlags::GROUP_2_SKIP_2),
    rom_entry("jfv1.01", 0x400000, 0x83f3_926e, 0x000000, RomFlags::GROUP_2_SKIP_2),
    rom_entry("jfv2.02", 0x400000, 0xb264_bfb5, 0x800002, RomFlags::GROUP_2_SKIP_2),
    rom_entry("jfv3.03", 0x400000, 0x3e1a_9be2, 0x800000, RomFlags::GROUP_2_SKIP_2),
];
static RABBIT_GFX2: [RomEntry; 3] = [
    rom_entry("jbg0.40", 0x200000, 0x8966_2944, 0x000000, RomFlags::NONE),
    rom_entry("jbg1.50", 0x200000, 0x1fc7_f6e0, 0x200000, RomFlags::NONE),
    rom_entry("jbg2.60", 0x200000, 0xaee2_65fc, 0x400000, RomFlags::NONE),
];
static RABBIT_SND: [RomEntry; 1] =
    [rom_entry("jsn0.11", 0x400000, 0xe1f7_26e8, 0x000000, RomFlags::NONE)];
static RABBIT_EEPROM: [RomEntry; 1] =
    [rom_entry("rabbit.nv", 0x000080, 0x73d4_71ed, 0x000000, RomFlags::OPTIONAL)];

macro_rules! rabbit_regions {
    ($name:ident, $main:expr) => {
        static $name: [RomRegionDesc; 5] = [
            RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0, entries: $main },
            RomRegionDesc {
                name: "gfx1",
                total_size: 0x1000000,
                fill_byte: 0,
                entries: &RABBIT_GFX1,
            },
            RomRegionDesc {
                name: "gfx2",
                total_size: 0x600000,
                fill_byte: 0,
                entries: &RABBIT_GFX2,
            },
            RomRegionDesc {
                name: "i5000snd",
                total_size: 0x400000,
                fill_byte: 0,
                entries: &RABBIT_SND,
            },
            RomRegionDesc {
                name: "eeprom",
                total_size: 0x000080,
                fill_byte: 0xFF,
                entries: &RABBIT_EEPROM,
            },
        ];
    };
}

rabbit_regions!(RABBIT_REGIONS, &RABBIT_MAIN);
rabbit_regions!(RABBITA_REGIONS, &RABBITA_MAIN);
rabbit_regions!(RABBITJ_REGIONS, &RABBITJ_MAIN);
rabbit_regions!(RABBITJT_REGIONS, &RABBITJT_MAIN);

const RABBIT_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: 60.0,
    orientation: Orientation::Horizontal,
};

/// Static ROM set descriptors for the `rabbit` family (1 parent, 3 clones).
pub static ROM_SETS: [RomSetDesc; 4] = [
    RomSetDesc {
        shortname: "rabbit",
        parent: None,
        bios: None,
        description: "Rabbit (Asia 3/6)",
        year: "1997",
        manufacturer: "Aorn / Electronic Arts",
        driver_id: "rabbit",
        screen: RABBIT_SCREEN,
        players: 2,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: &RABBIT_REGIONS,
    },
    RomSetDesc {
        shortname: "rabbita",
        parent: Some("rabbit"),
        bios: None,
        description: "Rabbit (Asia 1/28?)",
        year: "1996",
        manufacturer: "Aorn / Electronic Arts",
        driver_id: "rabbit",
        screen: RABBIT_SCREEN,
        players: 2,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: &RABBITA_REGIONS,
    },
    RomSetDesc {
        shortname: "rabbitj",
        parent: Some("rabbit"),
        bios: None,
        description: "Rabbit (Japan 3/6?)",
        year: "1997",
        manufacturer: "Aorn / Electronic Arts",
        driver_id: "rabbit",
        screen: RABBIT_SCREEN,
        players: 2,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: &RABBITJ_REGIONS,
    },
    RomSetDesc {
        shortname: "rabbitjt",
        parent: Some("rabbit"),
        bios: None,
        description: "Rabbit (Japan 1/28, location test)",
        year: "1996",
        manufacturer: "Aorn / Electronic Arts",
        driver_id: "rabbit",
        screen: RABBIT_SCREEN,
        players: 2,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: &RABBITJT_REGIONS,
    },
];

/// Standard OKI 4-bit ADPCM decoder (`src/devices/sound/okiadpcm.cpp`, BSD-3-Clause).
#[derive(Clone, Copy, Debug, Default)]
struct OkiAdpcm {
    signal: i32,
    step: i32,
}

impl OkiAdpcm {
    const INDEX_SHIFT: [i32; 8] = [-1, -1, -1, -1, 2, 4, 6, 8];
    const STEP_VAL: [i32; 49] = [
        16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118,
        130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658,
        724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552,
    ];

    fn reset(&mut self) {
        self.signal = 0;
        self.step = 0;
    }

    #[inline]
    fn clock(&mut self, nibble: u8) -> i32 {
        let nib = nibble & 0x0F;
        let stepval = Self::STEP_VAL[self.step as usize];
        let mut diff = stepval >> 3;
        if (nib & 1) != 0 {
            diff += stepval >> 2;
        }
        if (nib & 2) != 0 {
            diff += stepval >> 1;
        }
        if (nib & 4) != 0 {
            diff += stepval;
        }
        if (nib & 8) != 0 {
            self.signal -= diff;
        } else {
            self.signal += diff;
        }
        self.signal = self.signal.clamp(-2048, 2047);
        self.step = (self.step + Self::INDEX_SHIFT[(nib & 7) as usize]).clamp(0, 48);
        self.signal
    }
}

/// Imagetek I5000 16-channel ADPCM sound synthesizer (`src/devices/sound/i5000.cpp`, BSD-3-Clause).
#[derive(Clone, Debug)]
struct I5000Snd {
    regs: [u16; 0x80],
    channels: [I5000Channel; 16],
    lut_volume: [i32; 0x100],
}

#[derive(Clone, Copy, Debug, Default)]
struct I5000Channel {
    is_playing: bool,
    adpcm: OkiAdpcm,
    address: u32,
    freq_timer: i32,
    freq_base: i32,
    freq_min: i32,
    sample: u16,
    shift_pos: u8,
    shift_amount: u8,
    shift_mask: u8,
    vol_r: i32,
    vol_l: i32,
    output_r: i32,
    output_l: i32,
}

impl I5000Snd {
    fn new() -> Self {
        let mut lut_volume = [0i32; 0x100];
        let mut vol = 2047.0f64;
        for elem in &mut lut_volume {
            *elem = (vol + 0.5) as i32;
            vol /= 1.032;
        }
        lut_volume[0xFF] = 0;
        Self { regs: [0; 0x80], channels: [I5000Channel::default(); 16], lut_volume }
    }

    fn reset(&mut self) {
        self.regs.fill(0);
        self.channels = [I5000Channel::default(); 16];
        for i in 0..0x40 {
            self.write_u16(i, 0, &[]);
        }
    }

    fn read_u16(&self, offset: usize) -> u16 {
        let idx = offset & 0x7F;
        if idx == 0x42 {
            let mut active = 0u16;
            for (i, ch) in self.channels.iter().enumerate() {
                if ch.is_playing {
                    active |= 1 << i;
                }
            }
            active
        } else {
            0
        }
    }

    fn read_sample(ch: &mut I5000Channel, rom_words: &[u16], rom_mask: u32) -> bool {
        if rom_words.is_empty() {
            return false;
        }
        ch.shift_pos &= 0x0F;
        ch.sample = rom_words[(ch.address & rom_mask) as usize];
        ch.address = (ch.address.wrapping_add(1)) & rom_mask;
        if ch.sample == 0x7F7F {
            // End-of-sample or 0x0007 command marker: consume command word and stop.
            ch.address = (ch.address.wrapping_add(1)) & rom_mask;
            return false;
        }
        true
    }

    fn write_u16(&mut self, offset: usize, data: u16, rom_words: &[u16]) {
        let idx = offset & 0x7F;
        if idx < 0x40 {
            let c = idx >> 2;
            match idx & 3 {
                2 => {
                    let shift = (!data >> 8) & 3;
                    self.channels[c].freq_base = (0x1FF - i32::from(data & 0xFF)) << shift;
                }
                3 => {
                    self.channels[c].vol_r = self.lut_volume[usize::from(data & 0xFF)];
                    self.channels[c].vol_l = self.lut_volume[usize::from((data >> 8) & 0xFF)];
                }
                _ => {}
            }
        } else {
            match idx {
                // Channel key-on (0 bits have no effect; already-playing channels unaffected).
                0x42 if !rom_words.is_empty() => {
                    let rom_mask = (rom_words.len() - 1) as u32;
                    for c in 0..16 {
                        if (data & (1 << c)) != 0 && !self.channels[c].is_playing {
                            let address = (u32::from(self.regs[(c << 2) | 1]) << 16)
                                | u32::from(self.regs[c << 2]);
                            let start = rom_words[(address & rom_mask) as usize];
                            if start != 0x7F7F {
                                continue;
                            }
                            let param = rom_words[(address.wrapping_add(1) & rom_mask) as usize];
                            let ch = &mut self.channels[c];
                            match param {
                                0x0104 | 0x0304 => {
                                    // 3-bit ADPCM
                                    ch.freq_min = 0x140;
                                    ch.shift_amount = 3;
                                    ch.shift_mask = 0x0E;
                                }
                                _ => {
                                    // 4-bit ADPCM (0x0184)
                                    ch.freq_min = 0x100;
                                    ch.shift_amount = 4;
                                    ch.shift_mask = 0x0F;
                                }
                            }
                            ch.address = address.wrapping_add(4) & rom_mask;
                            ch.freq_timer = 0;
                            ch.shift_pos = 0;
                            ch.adpcm.reset();
                            ch.is_playing = Self::read_sample(ch, rom_words, rom_mask);
                        }
                    }
                }
                // Channel key-off (0 bits have no effect).
                0x43 => {
                    for (c, ch) in self.channels.iter_mut().enumerate() {
                        if (data & (1 << c)) != 0 {
                            ch.is_playing = false;
                        }
                    }
                }
                _ => {}
            }
        }
        self.regs[idx] = data;
    }

    fn step_sample(&mut self, rom_words: &[u16]) -> (i16, i16) {
        if rom_words.is_empty() {
            return (0, 0);
        }
        let rom_mask = (rom_words.len() - 1) as u32;
        let mut mix_l = 0i32;
        let mut mix_r = 0i32;
        for ch in &mut self.channels {
            if !ch.is_playing {
                continue;
            }
            ch.freq_timer -= ch.freq_min;
            if ch.freq_timer > 0 {
                mix_r += ch.output_r;
                mix_l += ch.output_l;
                continue;
            }
            ch.freq_timer += ch.freq_base;

            let mut adpcm_data = u32::from(ch.sample >> ch.shift_pos);
            ch.shift_pos += ch.shift_amount;
            if (ch.shift_pos & 0x10) != 0 {
                if !Self::read_sample(ch, rom_words, rom_mask) {
                    ch.is_playing = false;
                    continue;
                }
                adpcm_data |= u32::from(ch.sample) << (ch.shift_amount - ch.shift_pos);
            }

            let decoded = ch.adpcm.clock((adpcm_data as u8) & ch.shift_mask);
            ch.output_r = (decoded * ch.vol_r) / 128;
            ch.output_l = (decoded * ch.vol_l) / 128;
            mix_r += ch.output_r;
            mix_l += ch.output_l;
        }
        // MAME scales by 1 / (32768 * 16) -> >> 4 into signed 16-bit PCM.
        let left = (mix_l >> 4).clamp(-32768, 32767) as i16;
        let right = (mix_r >> 4).clamp(-32768, 32767) as i16;
        (left, right)
    }
}

impl Stateful for I5000Snd {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"I5KS", 2, |io, _| {
            self.regs.state(io);
            for ch in &mut self.channels {
                ch.is_playing.state(io);
                ch.adpcm.signal.state(io);
                ch.adpcm.step.state(io);
                ch.address.state(io);
                ch.freq_timer.state(io);
                ch.freq_base.state(io);
                ch.freq_min.state(io);
                ch.sample.state(io);
                ch.shift_pos.state(io);
                ch.shift_amount.state(io);
                ch.shift_mask.state(io);
                ch.vol_r.state(io);
                ch.vol_l.state(io);
                ch.output_r.state(io);
                ch.output_l.state(io);
            }
        });
    }
}

struct RabbitBus {
    main_rom: Vec<u8>,
    gfx1_rom: Vec<u8>,
    snd_rom: Vec<u16>,
    main_ram: Vec<u32>,
    tilemap_ram: [Vec<u32>; 4],
    tilemap_regs: [[u32; 6]; 4],
    spriteram: Vec<u32>,
    spriteregs: [u32; 7],
    blitterregs: [u32; 4],
    viewregs0: [u32; 1],
    viewregs6: [u32; 5],
    viewregs7: [u32; 1],
    viewregs9: [u32; 4],
    viewregs10: [u32; 5],
    pal_raw: Vec<u32>,
    palette: Vec<[u8; 4]>,
    eeprom: Eeprom93c46,
    i5000snd: I5000Snd,
    inputs_word: u32,
    rom_bank: usize,
    vbl_irq: bool,
    blt_irq: bool,
    blt_irq_at: u64,
    rng_state: u32,
}

impl RabbitBus {
    fn new(main_rom: Vec<u8>, gfx1_rom: Vec<u8>, snd_rom: Vec<u16>, eeprom_init: &[u8]) -> Self {
        let mut eeprom = Eeprom93c46::new(true);
        if !eeprom_init.is_empty() {
            eeprom.load(eeprom_init);
        }
        Self {
            main_rom,
            gfx1_rom,
            snd_rom,
            main_ram: vec![0; 0x10000 / 4],
            tilemap_ram: [
                vec![0; 0x20000 / 4],
                vec![0; 0x20000 / 4],
                vec![0; 0x20000 / 4],
                vec![0; 0x20000 / 4],
            ],
            tilemap_regs: [[0; 6]; 4],
            spriteram: vec![0; 0x4000 / 4],
            spriteregs: [0; 7],
            blitterregs: [0; 4],
            viewregs0: [0; 1],
            viewregs6: [0; 5],
            viewregs7: [0; 1],
            viewregs9: [0; 4],
            viewregs10: [0; 5],
            pal_raw: vec![0; 0x4000],
            palette: vec![[0, 0, 0, 0xFF]; 0x4000],
            eeprom,
            i5000snd: I5000Snd::new(),
            inputs_word: 0xFFFF_FFFE,
            rom_bank: 0,
            vbl_irq: false,
            blt_irq: false,
            blt_irq_at: u64::MAX,
            rng_state: 0x5241_4242,
        }
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        for t in &mut self.tilemap_ram {
            t.fill(0);
        }
        self.tilemap_regs = [[0; 6]; 4];
        self.spriteram.fill(0);
        self.spriteregs = [0; 7];
        self.blitterregs = [0; 4];
        self.viewregs0 = [0; 1];
        self.viewregs6 = [0; 5];
        self.viewregs7 = [0; 1];
        self.viewregs9 = [0; 4];
        self.viewregs10 = [0; 5];
        self.pal_raw.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.eeprom.reset_bus();
        self.i5000snd.reset();
        self.rom_bank = 0;
        self.vbl_irq = false;
        self.blt_irq = false;
        self.blt_irq_at = u64::MAX;
        self.rng_state = 0x5241_4242;
    }

    #[inline]
    fn rebuild_pal(&mut self, idx: usize) {
        let w = self.pal_raw[idx];
        // xGRB_888
        let g = ((w >> 16) & 0xFF) as u8;
        let r = ((w >> 8) & 0xFF) as u8;
        let b = (w & 0xFF) as u8;
        self.palette[idx] = [r, g, b, 0xFF];
    }

    fn rebuild_all_pal(&mut self) {
        for i in 0..self.pal_raw.len() {
            self.rebuild_pal(i);
        }
    }

    fn next_rng(&mut self) -> u32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        x
    }

    fn do_blit(&mut self, at: u64) {
        let mut blt_source = ((self.blitterregs[0] & 0x000F_FFFF) as usize) << 1;
        let mut blt_column = ((self.blitterregs[1] >> 16) & 0xFF) as usize;
        let blt_line = (self.blitterregs[1] & 0xFF) as usize;
        let blt_tilemp = ((self.blitterregs[2] >> 13) & 0x07) as usize;
        let blt_oddflg_raw = (self.blitterregs[2] & 1) as usize;
        let (mask, shift) = if (blt_oddflg_raw & 1) != 0 {
            (0xFFFF_0000u32, 0u32)
        } else {
            (0x0000_FFFFu32, 16u32)
        };
        let mut row_base = blt_line * 0x80;
        let data = &self.gfx1_rom;
        if blt_tilemp >= 4 || data.is_empty() {
            self.blt_irq_at = at.saturating_add(BLIT_IRQ_DELAY_CYCLES);
            return;
        }
        let tm = &mut self.tilemap_ram[blt_tilemp];
        let tm_len = tm.len();
        // Bound iterations to prevent runaway on corrupt/synthetic ROM data.
        let mut guard = 0usize;
        while blt_source + 1 < data.len() && guard < 0x10000 {
            guard += 1;
            let cmd = data[blt_source + 1];
            let amount = usize::from(data[blt_source]);
            blt_source += 2;
            match cmd {
                0x00 => {
                    if amount == 0 {
                        self.blt_irq_at = at.saturating_add(BLIT_IRQ_DELAY_CYCLES);
                        return;
                    }
                    for _ in 0..amount {
                        if blt_source + 1 >= data.len() {
                            break;
                        }
                        let val =
                            u32::from(data[blt_source]) | (u32::from(data[blt_source + 1]) << 8);
                        blt_source += 2;
                        let off = row_base + blt_column;
                        if off < tm_len {
                            tm[off] = (tm[off] & mask) | (val << shift);
                        }
                        blt_column = (blt_column + 1) & 0x7F;
                    }
                }
                0x02 => {
                    if blt_source + 1 >= data.len() {
                        break;
                    }
                    let val = u32::from(data[blt_source]) | (u32::from(data[blt_source + 1]) << 8);
                    blt_source += 2;
                    for _ in 0..amount {
                        let off = row_base + blt_column;
                        if off < tm_len {
                            tm[off] = (tm[off] & mask) | (val << shift);
                        }
                        blt_column = (blt_column + 1) & 0x7F;
                    }
                }
                0x03 => {
                    blt_column = ((self.blitterregs[1] >> 16) & 0xFF) as usize;
                    row_base += 128;
                }
                _ => {}
            }
        }
        self.blt_irq_at = at.saturating_add(BLIT_IRQ_DELAY_CYCLES);
    }

    #[inline]
    fn inputs_with_eeprom(&self) -> u32 {
        (self.inputs_word & !1) | u32::from(self.eeprom.output())
    }
}

impl m020::Bus for RabbitBus {
    #[inline]
    fn read_u8(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr as usize;
        match addr {
            0x00_0000..=0x1F_FFFF => self.main_rom.get(a).copied().unwrap_or(0),
            0x20_0000..=0x20_0003 => {
                let w = self.inputs_with_eeprom();
                (w >> ((3 - (addr & 3)) * 8)) as u8
            }
            0x40_0010..=0x40_0013 => {
                let w = self.next_rng();
                (w >> ((3 - (addr & 3)) * 8)) as u8
            }
            0x40_0900..=0x40_09FF => {
                let off = (a - 0x40_0900) >> 1;
                let w = self.i5000snd.read_u16(off);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x44_0000..=0x47_FFFF => {
                let idx = self.rom_bank + (a - 0x44_0000);
                self.gfx1_rom.get(idx).copied().unwrap_or(0)
            }
            0x48_0000..=0x48_3FFF => read_u8_from_u32(&self.tilemap_ram[0], a - 0x48_0000),
            0x48_4000..=0x48_7FFF => read_u8_from_u32(&self.tilemap_ram[1], a - 0x48_4000),
            0x48_8000..=0x48_BFFF => read_u8_from_u32(&self.tilemap_ram[2], a - 0x48_8000),
            0x48_C000..=0x48_FFFF => read_u8_from_u32(&self.tilemap_ram[3], a - 0x48_C000),
            0x49_4000..=0x49_7FFF => read_u8_from_u32(&self.spriteram, a - 0x49_4000),
            0x4A_0000..=0x4A_FFFF => read_u8_from_u32(&self.pal_raw, a - 0x4A_0000),
            0xFF_0000..=0xFF_FFFF => read_u8_from_u32(&self.main_ram, a - 0xFF_0000),
            _ => 0,
        }
    }

    #[inline]
    fn read_u16(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr as usize;
        match addr {
            0x00_0000..=0x1F_FFFE => read_be16(&self.main_rom, a),
            0xFF_0000..=0xFF_FFFE => read_u16_from_u32(&self.main_ram, a - 0xFF_0000),
            0x40_0900..=0x40_09FE if (addr & 1) == 0 => {
                self.i5000snd.read_u16((a - 0x40_0900) >> 1)
            }
            0x49_4000..=0x49_7FFE => read_u16_from_u32(&self.spriteram, a - 0x49_4000),
            0x4A_0000..=0x4A_FFFE => read_u16_from_u32(&self.pal_raw, a - 0x4A_0000),
            _ => {
                u16::from_be_bytes([self.read_u8(addr, at), self.read_u8(addr.wrapping_add(1), at)])
            }
        }
    }

    #[inline]
    fn read_u32(&mut self, addr: u32, at: u64) -> u32 {
        let a = addr as usize;
        match addr {
            0x00_0000..=0x1F_FFFC => read_be32(&self.main_rom, a),
            0x20_0000 => self.inputs_with_eeprom(),
            0x40_0010 => self.next_rng(),
            0xFF_0000..=0xFF_FFFC => read_u32_from_u32(&self.main_ram, a - 0xFF_0000),
            0x48_0000..=0x48_3FFC => read_u32_from_u32(&self.tilemap_ram[0], a - 0x48_0000),
            0x48_4000..=0x48_7FFC => read_u32_from_u32(&self.tilemap_ram[1], a - 0x48_4000),
            0x48_8000..=0x48_BFFC => read_u32_from_u32(&self.tilemap_ram[2], a - 0x48_8000),
            0x48_C000..=0x48_FFFC => read_u32_from_u32(&self.tilemap_ram[3], a - 0x48_C000),
            0x49_4000..=0x49_7FFC => read_u32_from_u32(&self.spriteram, a - 0x49_4000),
            0x4A_0000..=0x4A_FFFC => read_u32_from_u32(&self.pal_raw, a - 0x4A_0000),
            _ => {
                (u32::from(self.read_u16(addr, at)) << 16)
                    | u32::from(self.read_u16(addr.wrapping_add(2), at))
            }
        }
    }

    #[inline]
    fn fetch_u16(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr as usize;
        if a + 1 < self.main_rom.len() {
            read_be16(&self.main_rom, a)
        } else {
            self.read_u16(addr, at)
        }
    }

    #[inline]
    fn fetch_u32(&mut self, addr: u32, at: u64) -> u32 {
        let a = addr as usize;
        if a + 3 < self.main_rom.len() {
            read_be32(&self.main_rom, a)
        } else {
            self.read_u32(addr, at)
        }
    }

    #[inline]
    fn write_u8(&mut self, addr: u32, val: u8, at: u64) {
        let a = addr as usize;
        match addr {
            0x20_0000 => {
                // Byte write to 0x200000 (mem_mask == 0xFF00_0000) drives 93C46 EEPROM.
                let di = (val & 0x01) != 0;
                let clk = (val & 0x02) != 0;
                let cs = (val & 0x04) != 0;
                self.eeprom.wire(cs, clk, di);
            }
            0x40_0010..=0x40_0013 => write_u8_to_u32(&mut self.viewregs0, a - 0x40_0010, val),
            0x40_0100..=0x40_0117 => write_u8_to_u32(&mut self.tilemap_regs[0], a - 0x40_0100, val),
            0x40_0120..=0x40_0137 => write_u8_to_u32(&mut self.tilemap_regs[1], a - 0x40_0120, val),
            0x40_0140..=0x40_0157 => write_u8_to_u32(&mut self.tilemap_regs[2], a - 0x40_0140, val),
            0x40_0160..=0x40_0177 => write_u8_to_u32(&mut self.tilemap_regs[3], a - 0x40_0160, val),
            0x40_0200..=0x40_021B => write_u8_to_u32(&mut self.spriteregs, a - 0x40_0200, val),
            0x40_0300..=0x40_0303 => self.rom_bank = 0,
            0x40_0400..=0x40_0413 => write_u8_to_u32(&mut self.viewregs6, a - 0x40_0400, val),
            0x40_0500..=0x40_0503 => write_u8_to_u32(&mut self.viewregs7, a - 0x40_0500, val),
            0x40_0700..=0x40_070F => {
                let off = a - 0x40_0700;
                write_u8_to_u32(&mut self.blitterregs, off, val);
                if off == 0x0F {
                    self.do_blit(at);
                }
            }
            0x40_0800..=0x40_080F => write_u8_to_u32(&mut self.viewregs9, a - 0x40_0800, val),
            0x40_0900..=0x40_09FF => {
                // MAME i5000snd ignores non-16-bit writes (mem_mask != 0xFFFF).
            }
            0x47_9700..=0x47_9713 => write_u8_to_u32(&mut self.viewregs10, a - 0x47_9700, val),
            0x48_0000..=0x48_3FFF => write_u8_to_u32(&mut self.tilemap_ram[0], a - 0x48_0000, val),
            0x48_4000..=0x48_7FFF => write_u8_to_u32(&mut self.tilemap_ram[1], a - 0x48_4000, val),
            0x48_8000..=0x48_BFFF => write_u8_to_u32(&mut self.tilemap_ram[2], a - 0x48_8000, val),
            0x48_C000..=0x48_FFFF => write_u8_to_u32(&mut self.tilemap_ram[3], a - 0x48_C000, val),
            0x49_4000..=0x49_7FFF => write_u8_to_u32(&mut self.spriteram, a - 0x49_4000, val),
            0x4A_0000..=0x4A_FFFF => {
                let off = a - 0x4A_0000;
                write_u8_to_u32(&mut self.pal_raw, off, val);
                self.rebuild_pal(off >> 2);
            }
            0xFF_0000..=0xFF_FFFF => write_u8_to_u32(&mut self.main_ram, a - 0xFF_0000, val),
            _ => {}
        }
    }

    #[inline]
    fn write_u16(&mut self, addr: u32, val: u16, at: u64) {
        let a = addr as usize;
        match addr {
            0x20_0000..=0x20_0002 => {
                // Only byte write at 0x200000 (mem_mask == 0xFF00_0000) drives EEPROM.
            }
            0xFF_0000..=0xFF_FFFE => write_u16_to_u32(&mut self.main_ram, a - 0xFF_0000, val),
            0x40_0900..=0x40_09FE if (addr & 1) == 0 => {
                self.i5000snd.write_u16((a - 0x40_0900) >> 1, val, &self.snd_rom);
            }
            0x49_4000..=0x49_7FFE => write_u16_to_u32(&mut self.spriteram, a - 0x49_4000, val),
            0x4A_0000..=0x4A_FFFE => {
                let off = a - 0x4A_0000;
                write_u16_to_u32(&mut self.pal_raw, off, val);
                self.rebuild_pal(off >> 2);
            }
            _ => {
                self.write_u8(addr, (val >> 8) as u8, at);
                self.write_u8(addr.wrapping_add(1), val as u8, at);
            }
        }
    }

    #[inline]
    fn write_u32(&mut self, addr: u32, val: u32, at: u64) {
        let a = addr as usize;
        match addr {
            0x20_0000 => {
                // Only byte write at 0x200000 (mem_mask == 0xFF00_0000) drives EEPROM;
                // wider writes here include watchdog pokes.
            }
            0xFF_0000..=0xFF_FFFC => write_u32_to_u32(&mut self.main_ram, a - 0xFF_0000, val),
            0x40_0100..=0x40_0114 => {
                write_u32_to_u32(&mut self.tilemap_regs[0], a - 0x40_0100, val)
            }
            0x40_0120..=0x40_0134 => {
                write_u32_to_u32(&mut self.tilemap_regs[1], a - 0x40_0120, val)
            }
            0x40_0140..=0x40_0154 => {
                write_u32_to_u32(&mut self.tilemap_regs[2], a - 0x40_0140, val)
            }
            0x40_0160..=0x40_0174 => {
                write_u32_to_u32(&mut self.tilemap_regs[3], a - 0x40_0160, val)
            }
            0x40_0200..=0x40_0218 => write_u32_to_u32(&mut self.spriteregs, a - 0x40_0200, val),
            0x40_0700..=0x40_070C if (addr & 3) == 0 => {
                let idx = (a - 0x40_0700) >> 2;
                self.blitterregs[idx] = val;
                if idx == 3 {
                    self.do_blit(at);
                }
            }
            0x48_0000..=0x48_3FFC => write_u32_to_u32(&mut self.tilemap_ram[0], a - 0x48_0000, val),
            0x48_4000..=0x48_7FFC => write_u32_to_u32(&mut self.tilemap_ram[1], a - 0x48_4000, val),
            0x48_8000..=0x48_BFFC => write_u32_to_u32(&mut self.tilemap_ram[2], a - 0x48_8000, val),
            0x48_C000..=0x48_FFFC => write_u32_to_u32(&mut self.tilemap_ram[3], a - 0x48_C000, val),
            0x49_4000..=0x49_7FFC => write_u32_to_u32(&mut self.spriteram, a - 0x49_4000, val),
            0x4A_0000..=0x4A_FFFC if (addr & 3) == 0 => {
                let idx = (a - 0x4A_0000) >> 2;
                self.pal_raw[idx] = val;
                self.rebuild_pal(idx);
            }
            _ => {
                self.write_u16(addr, (val >> 16) as u16, at);
                self.write_u16(addr.wrapping_add(2), val as u16, at);
            }
        }
    }

    #[inline]
    fn ipl(&mut self, at: u64) -> u8 {
        if at >= self.blt_irq_at {
            self.blt_irq = true;
            self.blt_irq_at = u64::MAX;
        }
        if self.vbl_irq {
            6
        } else if self.blt_irq {
            4
        } else {
            0
        }
    }

    #[inline]
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.vbl_irq || self.blt_irq { at } else { self.blt_irq_at }
    }

    #[inline]
    fn acknowledge_irq(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 6 {
            self.vbl_irq = false;
        } else if level == 4 {
            self.blt_irq = false;
        }
        None
    }

    #[inline]
    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        (0x40_0700..=0x40_070F).contains(&addr)
    }

    /// The program ROM and the main RAM (MAME `rabbit.cpp` `rabbit_map`).
    fn read_is_pure(&self, addr: u32) -> bool {
        matches!(addr, 0x00_0000..=0x1F_FFFF | 0xFF_0000..=0xFF_FFFF)
    }

    fn write_is_plain(&self, addr: u32) -> bool {
        matches!(addr, 0xFF_0000..=0xFF_FFFF)
    }
}

/// Metro / Aorn `rabbit` arcade board driver.
pub struct RabbitDriver {
    desc: &'static RomSetDesc,
    cpu: m020::Cpu,
    bus: RabbitBus,
    gfx2_rom: Vec<u8>,
    fb: Framebuffer,
    mixer: AudioMixer,
    raw_audio: Vec<i16>,
    cpu_speed_pct: u32,
    audio_frac: u64,
}

impl RabbitDriver {
    /// Creates a new `rabbit` driver instance from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let gfx1_rom = rom_set.region("gfx1").unwrap_or(&[]).to_vec();
        let gfx2_rom = rom_set.region("gfx2").unwrap_or(&[]).to_vec();
        let raw_snd = rom_set.region("i5000snd").unwrap_or(&[]);
        // Skip the 0x18-byte "VCDT i5000" header as in MAME ROM_CONTINUE(0, 0x3fffe8),
        // zero-padded to a power-of-two 0x400000-byte (0x200000-word) LE 16-bit table.
        let snd_rom = if raw_snd.len() > 0x18 {
            let mut bytes = vec![0u8; 0x400000];
            let payload = &raw_snd[0x18..];
            let copy_len = payload.len().min(bytes.len());
            bytes[..copy_len].copy_from_slice(&payload[..copy_len]);
            bytes.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect()
        } else {
            Vec::new()
        };
        let eeprom_init = rom_set.region("eeprom").unwrap_or(&[]);

        let mut drv = Self {
            desc: rom_set.desc,
            cpu: m020::Cpu::new(Model::Mc68ec020),
            bus: RabbitBus::new(main_rom, gfx1_rom, snd_rom, eeprom_init),
            gfx2_rom,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            raw_audio: Vec::with_capacity((I5000_SND_CLOCK_HZ / I5000_SND_DIV / 30 * 2) as usize),
            cpu_speed_pct: config.cpu_speed_percent.clamp(25, 400),
            audio_frac: 0,
        };
        drv.reset();
        Ok(drv)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut w = 0xFFFF_FFFEu32;
        if p1.has(ArcadePad::START) {
            w &= !0x0000_0004;
        }
        if p2.has(ArcadePad::START) {
            w &= !0x0000_0008;
        }
        if p1.has(ArcadePad::SERVICE) || input.service_active {
            w &= !0x0000_0010;
        }
        if p1.has(ArcadePad::TEST) {
            w &= !0x0000_0020;
        }
        if p1.has(ArcadePad::COIN) {
            w &= !0x0000_0040;
        }
        if p2.has(ArcadePad::COIN) {
            w &= !0x0000_0080;
        }
        if p1.has(ArcadePad::UP) {
            w &= !0x0000_0100;
        }
        if p1.has(ArcadePad::DOWN) {
            w &= !0x0000_0200;
        }
        if p1.has(ArcadePad::LEFT) {
            w &= !0x0000_0400;
        }
        if p1.has(ArcadePad::RIGHT) {
            w &= !0x0000_0800;
        }
        if p1.has(ArcadePad::BTN1) {
            w &= !0x0000_1000;
        }
        if p1.has(ArcadePad::BTN2) {
            w &= !0x0000_2000;
        }
        if p1.has(ArcadePad::BTN3) {
            w &= !0x0000_4000;
        }
        if p1.has(ArcadePad::BTN4) {
            w &= !0x0000_8000;
        }
        if p2.has(ArcadePad::UP) {
            w &= !0x0001_0000;
        }
        if p2.has(ArcadePad::DOWN) {
            w &= !0x0002_0000;
        }
        if p2.has(ArcadePad::LEFT) {
            w &= !0x0004_0000;
        }
        if p2.has(ArcadePad::RIGHT) {
            w &= !0x0008_0000;
        }
        if p2.has(ArcadePad::BTN1) {
            w &= !0x0010_0000;
        }
        if p2.has(ArcadePad::BTN2) {
            w &= !0x0020_0000;
        }
        if p2.has(ArcadePad::BTN3) {
            w &= !0x0040_0000;
        }
        if p2.has(ArcadePad::BTN4) {
            w &= !0x0080_0000;
        }
        self.bus.inputs_word = w;
    }

    fn render_tilemap(&mut self, which: usize) {
        if self.gfx2_rom.is_empty() {
            return;
        }
        let regs = self.bus.tilemap_regs[which];
        let startx = ((regs[1] & 0xFFFF) as i32) << 12;
        let starty = (((regs[1] >> 16) & 0xFFFF) as i32) << 12;
        let incx = ((regs[3] & 0x0FFF) as i32) << 5;
        let incy = (((regs[4] >> 16) & 0x0FFF) as i32) << 5;
        let incx = if incx == 0 { 0x1_0000 } else { incx };
        let incy = if incy == 0 { 0x1_0000 } else { incy };

        let is16 = which != 3;
        let tile_dim = if is16 { 16usize } else { 8usize };
        let map_w_mask = if is16 { 2047usize } else { 1023usize };
        let map_h_mask = if is16 { 511usize } else { 255usize };
        let shift = if is16 { 4 } else { 3 };
        let pix_mask = if is16 { 15 } else { 7 };

        let w = SCREEN_W as usize;
        let h = SCREEN_H as usize;
        let gfx = &self.gfx2_rom;
        let gfx_len = gfx.len();
        let tmap = &self.bus.tilemap_ram[which];
        let pal = &self.bus.palette;
        let rgba = self.fb.rgba_mut().as_chunks_mut::<4>().0;
        let mut sy_fp = starty;

        if incx == 0x1_0000 {
            // Fast 16px/8px horizontal tile-span path for 1:1 unzoomed tilemaps.
            let sx0 = ((startx >> 16) as usize) & map_w_mask;
            for y in 0..h {
                let sy = ((sy_fp >> 16) as usize) & map_h_mask;
                sy_fp = sy_fp.wrapping_add(incy);
                let ty_row = (sy >> shift) << 7;
                let py_in = sy & pix_mask;
                let dst_row = &mut rgba[y * w..(y + 1) * w];

                let mut sx = sx0;
                let mut x = 0usize;
                while x < w {
                    let sub = sx & pix_mask;
                    let span = (tile_dim - sub).min(w - x);
                    let entry = tmap[ty_row | (sx >> shift)];
                    let bank = (entry >> 16) & 0x0F;
                    let mut tileno = (entry & 0xFFFF) as usize;
                    match bank {
                        0x8 => tileno += 0x10000,
                        0xC => tileno += 0x20000,
                        _ => {}
                    }
                    let flipx = ((entry >> 29) & 1) != 0;
                    let flipy = ((entry >> 30) & 1) != 0;
                    let py = if flipy { tile_dim - 1 - py_in } else { py_in };

                    if ((entry >> 28) & 1) != 0 {
                        // 8bpp tile: transparent pen = 255
                        let row_off = if is16 {
                            (tileno >> 3) * 256 + py * 16
                        } else {
                            (tileno >> 1) * 64 + py * 8
                        };
                        if row_off + tile_dim <= gfx_len {
                            let src_row = &gfx[row_off..row_off + tile_dim];
                            let col_base = ((((entry >> 20) & 0x0F) + 0x20) as usize) * 256;
                            if !flipx {
                                for (dst, &pen) in
                                    dst_row[x..x + span].iter_mut().zip(&src_row[sub..sub + span])
                                {
                                    if pen != 0xFF {
                                        *dst = pal[(col_base + usize::from(pen)) & 0x3FFF];
                                    }
                                }
                            } else {
                                for (i, dst) in dst_row[x..x + span].iter_mut().enumerate() {
                                    let pen = src_row[tile_dim - 1 - (sub + i)];
                                    if pen != 0xFF {
                                        *dst = pal[(col_base + usize::from(pen)) & 0x3FFF];
                                    }
                                }
                            }
                        }
                    } else {
                        // 4bpp tile: transparent pen = 15 (0xFF byte = both pixels transparent)
                        let row_bytes = tile_dim >> 1;
                        let row_off =
                            if is16 { (tileno >> 2) * 128 + py * 8 } else { tileno * 32 + py * 4 };
                        if row_off + row_bytes <= gfx_len {
                            let src_row = &gfx[row_off..row_off + row_bytes];
                            if src_row.iter().any(|&b| b != 0xFF) {
                                let mut col = ((entry >> 20) & 0xFF) as usize;
                                if (entry >> 31) != 0 {
                                    col &= 0x3F;
                                }
                                let col_base = (col + 0x200) * 16;
                                if !flipx {
                                    for (i, dst) in dst_row[x..x + span].iter_mut().enumerate() {
                                        let px = sub + i;
                                        let packed = src_row[px >> 1];
                                        let pen =
                                            if (px & 1) == 0 { packed & 0x0F } else { packed >> 4 };
                                        if pen != 0x0F {
                                            *dst = pal[(col_base + usize::from(pen)) & 0x3FFF];
                                        }
                                    }
                                } else {
                                    for (i, dst) in dst_row[x..x + span].iter_mut().enumerate() {
                                        let px = tile_dim - 1 - (sub + i);
                                        let packed = src_row[px >> 1];
                                        let pen =
                                            if (px & 1) == 0 { packed & 0x0F } else { packed >> 4 };
                                        if pen != 0x0F {
                                            *dst = pal[(col_base + usize::from(pen)) & 0x3FFF];
                                        }
                                    }
                                }
                            }
                        }
                    }

                    x += span;
                    sx = (sx + span) & map_w_mask;
                }
            }
            return;
        }

        // General zoomed path with per-tile entry caching across adjacent pixels.
        for y in 0..h {
            let sy = ((sy_fp >> 16) as usize) & map_h_mask;
            sy_fp = sy_fp.wrapping_add(incy);
            let ty = sy >> shift;
            let py_in = sy & pix_mask;
            let ty_row = ty << 7;
            let dst_row = &mut rgba[y * w..(y + 1) * w];
            let mut sx_fp = startx;
            let mut cached_tx = usize::MAX;
            let mut cached_depth = false;
            let mut cached_flipx = false;
            let mut cached_row_off = usize::MAX;
            let mut cached_col_base = 0usize;
            let mut cached_empty = true;

            for dst in dst_row.iter_mut() {
                let sx = ((sx_fp >> 16) as usize) & map_w_mask;
                sx_fp = sx_fp.wrapping_add(incx);
                let tx = sx >> shift;
                if tx != cached_tx {
                    cached_tx = tx;
                    let entry = tmap[ty_row | tx];
                    cached_depth = ((entry >> 28) & 1) != 0;
                    let bank = (entry >> 16) & 0x0F;
                    let mut tileno = (entry & 0xFFFF) as usize;
                    match bank {
                        0x8 => tileno += 0x10000,
                        0xC => tileno += 0x20000,
                        _ => {}
                    }
                    cached_flipx = ((entry >> 29) & 1) != 0;
                    let flipy = ((entry >> 30) & 1) != 0;
                    let py = if flipy { tile_dim - 1 - py_in } else { py_in };
                    if cached_depth {
                        let row_off = if is16 {
                            (tileno >> 3) * 256 + py * 16
                        } else {
                            (tileno >> 1) * 64 + py * 8
                        };
                        cached_empty = row_off + tile_dim > gfx_len;
                        cached_row_off = row_off;
                        cached_col_base = ((((entry >> 20) & 0x0F) + 0x20) as usize) * 256;
                    } else {
                        let row_bytes = tile_dim >> 1;
                        let row_off =
                            if is16 { (tileno >> 2) * 128 + py * 8 } else { tileno * 32 + py * 4 };
                        cached_empty = row_off + row_bytes > gfx_len
                            || !gfx[row_off..row_off + row_bytes].iter().any(|&b| b != 0xFF);
                        cached_row_off = row_off;
                        let mut col = ((entry >> 20) & 0xFF) as usize;
                        if (entry >> 31) != 0 {
                            col &= 0x3F;
                        }
                        cached_col_base = (col + 0x200) * 16;
                    }
                }
                if cached_empty {
                    continue;
                }
                let px_in = sx & pix_mask;
                let px = if cached_flipx { tile_dim - 1 - px_in } else { px_in };
                if cached_depth {
                    let pen = gfx[cached_row_off + px];
                    if pen != 0xFF {
                        *dst = pal[(cached_col_base + usize::from(pen)) & 0x3FFF];
                    }
                } else {
                    let packed = gfx[cached_row_off + (px >> 1)];
                    let pen = if (px & 1) == 0 { packed & 0x0F } else { packed >> 4 };
                    if pen != 0x0F {
                        *dst = pal[(cached_col_base + usize::from(pen)) & 0x3FFF];
                    }
                }
            }
        }
    }

    fn render_sprites(&mut self) {
        let rom = &self.bus.gfx1_rom;
        if rom.is_empty() {
            return;
        }
        let half = rom.len() / 2;
        if half < 64 {
            return;
        }
        let todraw =
            (((self.bus.spriteregs[5] >> 16) & 0x0FFF) as usize).min(self.bus.spriteram.len() / 2);
        if todraw == 0 {
            return;
        }

        // Global sprite plane viewport & zoom parameters (MAME `draw_sprite_bitmap`).
        let mut view_x = (self.bus.spriteregs[0] & 0x0FFF) as i32;
        let mut view_y = ((self.bus.spriteregs[1] >> 16) & 0x0FFF) as i32;
        let zoom_comp = ((self.bus.spriteregs[1] & 0x01FF) >> 1) as i32;
        view_x -= zoom_comp;
        view_y -= zoom_comp;
        let xsize = (self.bus.spriteregs[2] & 0xFFFF) + 0x80;
        let ysize = (self.bus.spriteregs[3] & 0xFFFF) + 0x80;
        // Scale factor from sprite-plane pixels to screen pixels (16.16 fixed point).
        let xstep = ((320u64 * 128) << 16) / u64::from(xsize.max(1));
        let ystep = ((224u64 * 128) << 16) / u64::from(ysize.max(1));

        let w = SCREEN_W as i32;
        let h = SCREEN_H as i32;
        let rgba = self.fb.rgba_mut();
        let pal = &self.bus.palette;
        // MAME sprite_16x16x4_layout x-bit-offsets within each 8px half:
        // {8,12,0,4, 24,28,16,20} -> byte/nibble within 32-bit word per row.
        const NIB_OFFS: [(usize, u8); 8] =
            [(1, 4), (1, 0), (0, 4), (0, 0), (3, 4), (3, 0), (2, 4), (2, 0)];
        let mut tx_lut = [0u8; 320];

        for i in (0..todraw).rev() {
            let s0 = self.bus.spriteram[i * 2];
            let s1 = self.bus.spriteram[i * 2 + 1];
            let mut xpos = (s0 & 0x0FFF) as i32;
            if (xpos & 0x800) != 0 {
                xpos -= 0x1000;
            }
            let ypos = ((s0 >> 16) & 0x0FFF) as i32;
            let flipx = ((s0 >> 15) & 1) == 0; // !xflip per MAME rabbit.cpp
            let flipy = ((s0 >> 14) & 1) != 0;
            let tileno = (s1 & 0x0001_FFFF) as usize;
            let colr = ((s1 >> 20) & 0xFF) as usize;

            let plane_x = xpos + 0x20 - 8;
            let plane_y = ypos - 24;
            // Signed 12-bit modular offset matching MAME 4096x4096 sprite bitmap wraparound.
            let rel_plane_x = ((plane_x - view_x + 0x800) & 0xFFF) - 0x800;
            let rel_plane_y = ((plane_y - view_y + 0x800) & 0xFFF) - 0x800;
            let sx0 = (((rel_plane_x as i64) * (xstep as i64)) >> 16) as i32;
            let sy0 = (((rel_plane_y as i64) * (ystep as i64)) >> 16) as i32;
            let sx1 = ((((rel_plane_x + 16) as i64) * (xstep as i64)) >> 16) as i32;
            let sy1 = ((((rel_plane_y + 16) as i64) * (ystep as i64)) >> 16) as i32;
            let tile_w = (sx1 - sx0).max(1);
            let tile_h = (sy1 - sy0).max(1);
            if sx0 >= w || sx0 + tile_w <= 0 || sy0 >= h || sy0 + tile_h <= 0 {
                continue;
            }

            let tile_off = tileno * 64;
            if tile_off + 64 > half {
                continue;
            }

            let x0 = sx0.max(0);
            let x1 = (sx0 + tile_w).min(w);
            let y0 = sy0.max(0);
            let y1 = (sy0 + tile_h).min(h);
            let span = (x1 - x0) as usize;
            for (dx, slot) in tx_lut.iter_mut().enumerate().take(span) {
                let rel = x0 + dx as i32 - sx0;
                let mut tx = ((rel * 16) / tile_w).clamp(0, 15) as u8;
                if flipx {
                    tx = 15 - tx;
                }
                *slot = tx;
            }
            let pal_base = colr * 16;
            for py_s in y0..y1 {
                let rel_y = py_s - sy0;
                let mut ty = ((rel_y * 16) / tile_h).clamp(0, 15) as usize;
                if flipy {
                    ty = 15 - ty;
                }
                let row_a = tile_off + ty * 4;
                let row_b = half + tile_off + ty * 4;
                let dst_row = (py_s as usize) * (w as usize) + (x0 as usize);
                for (dx, &tx_u8) in tx_lut.iter().enumerate().take(span) {
                    let tx = usize::from(tx_u8);
                    let (b_off, shift) = NIB_OFFS[tx & 7];
                    let base = if tx < 8 { row_b } else { row_a };
                    let pen = (rom[base + b_off] >> shift) & 0x0F;
                    if pen == 0x0F {
                        continue;
                    }
                    let c = pal[(pal_base + usize::from(pen)) & 0x3FFF];
                    let o = (dst_row + dx) * 4;
                    rgba[o..o + 4].copy_from_slice(&c);
                }
            }
        }
    }

    fn render_frame(&mut self) {
        for px in self.fb.rgba_mut().as_chunks_mut::<4>().0 {
            *px = [0, 0, 0, 0xFF];
        }
        for pri in (1..=0x0Fu32).rev() {
            for tm in (0..4).rev() {
                if ((self.bus.tilemap_regs[tm][0] >> 24) & 0x0F) == pri {
                    self.render_tilemap(tm);
                }
            }
            if pri == 0x09 {
                self.render_sprites();
            }
        }
    }

    fn step_audio(&mut self, main_cycles: u64, render_audio: bool) {
        let denom = MAIN_CLOCK_HZ * I5000_SND_DIV;
        let num = main_cycles * I5000_SND_CLOCK_HZ + self.audio_frac;
        let samples = (num / denom) as usize;
        self.audio_frac = num % denom;

        if render_audio {
            self.raw_audio.clear();
            for _ in 0..samples {
                let (l, r) = self.bus.i5000snd.step_sample(&self.bus.snd_rom);
                self.raw_audio.push(l);
                self.raw_audio.push(r);
            }
            self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO_FRAME);
            self.mixer.mix_resampled_stereo(&self.raw_audio, 256);
            self.mixer.finish_frame(false);
        } else {
            for _ in 0..samples {
                let _ = self.bus.i5000snd.step_sample(&self.bus.snd_rom);
            }
        }
    }
}

impl ArcadeDriver for RabbitDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "MC68EC020 @ 24 MHz, Imagetek I5000 Video/Blitter + 16-ch PCM, 93C46 EEPROM, 320x224 @ 60 Hz"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let eff_clock = (MAIN_CLOCK_HZ * u64::from(self.cpu_speed_pct)) / 100;
        let (start, end) = frame::bounds_rate(self.cpu.cycles(), eff_clock, 60, 1);
        if start >= 0 {
            self.bus.vbl_irq = true;
            self.cpu.invalidate_irq_cache();
        }
        let start_cyc = self.cpu.cycles();
        self.cpu.run(&mut self.bus, end);
        let ran = self.cpu.cycles().saturating_sub(start_cyc);
        self.step_audio(ran.max(1), render_audio);
        if render_video {
            self.render_frame();
        }
    }

    fn reset(&mut self) {
        self.bus.reset();
        self.cpu.reset(&mut self.bus);
        self.mixer.reset();
        self.audio_frac = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_pct = config.cpu_speed_percent.clamp(25, 400);
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.bus.eeprom.data)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.bus.eeprom.load(data);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"RABB", 1, |io, _| {
            self.cpu.state(io);
            self.bus.main_ram.state(io);
            for t in &mut self.bus.tilemap_ram {
                t.state(io);
            }
            for r in &mut self.bus.tilemap_regs {
                r.state(io);
            }
            self.bus.spriteram.state(io);
            self.bus.spriteregs.state(io);
            self.bus.blitterregs.state(io);
            self.bus.viewregs0.state(io);
            self.bus.viewregs6.state(io);
            self.bus.viewregs7.state(io);
            self.bus.viewregs9.state(io);
            self.bus.viewregs10.state(io);
            self.bus.pal_raw.state(io);
            self.bus.eeprom.state(io);
            self.bus.i5000snd.state(io);
            self.bus.rom_bank.state(io);
            self.bus.vbl_irq.state(io);
            self.bus.blt_irq.state(io);
            self.bus.blt_irq_at.state(io);
            self.bus.rng_state.state(io);
            self.audio_frac.state(io);
            if io.loading() {
                self.bus.rebuild_all_pal();
            }
        });
    }
}
